//! Registration completeness: every check type on disk is one the binary runs.
//!
//! The roster is a hand list (`Box::new(module::Type)`), and a check left out
//! of it compiles cleanly and never runs. This test discovers the crates from
//! the filesystem, not from a list: every `tools/ui-verify*` directory with a
//! `Cargo.toml`. In each it finds every `impl Check for T`, including those a
//! `macro_rules!` writes, and compares them with what the built binary reports
//! through `--list-types`. It also fails on a crate that declares no
//! `[package.metadata.ui-verify] role`, on a `family` crate the bin does not
//! depend on, on a check name registered twice, and on a crate the staleness
//! guard does not walk.
//!
//! `the_audit_names_every_planted_defect` is the falsification: it plants one
//! of each defect in a scratch tree and requires exactly those findings.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const ROLES: [&str; 4] = ["bin", "family", "core", "pixels"];

struct Crate {
    dir: PathBuf,
    ident: String,
    role: Option<String>,
    manifest: String,
}

/// The value of `key = "…"` inside `[section]` of a manifest, read as text.
fn manifest_value(manifest: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == format!("[{section}]");
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if inside && k.trim() == key {
            return Some(v.trim().trim_matches('"').to_owned());
        }
    }
    None
}

/// Every `ui-verify*` crate directly under `tools`.
fn discover(tools: &Path) -> Vec<Crate> {
    let mut found = Vec::new();
    let entries = std::fs::read_dir(tools).expect("cannot read the tools directory");
    for entry in entries.flatten() {
        let dir = entry.path();
        let named = dir
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("ui-verify"));
        let Ok(manifest) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        if !named {
            continue;
        }
        let package = manifest_value(&manifest, "package", "name").unwrap_or_default();
        let ident = manifest_value(&manifest, "lib", "name").unwrap_or(package.replace('-', "_"));
        let role = manifest_value(&manifest, "package.metadata.ui-verify", "role");
        found.push(Crate {
            dir,
            ident,
            role,
            manifest,
        });
    }
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    found
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// `src/checks/signing/archive.rs` → `checks::signing::archive`.
fn module_path(src: &Path, file: &Path) -> String {
    let rel = file.strip_prefix(src).expect("a source file outside src");
    let mut parts: Vec<String> = rel
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let last = parts.pop().unwrap_or_default();
    let stem = last.trim_end_matches(".rs");
    if !matches!(stem, "lib" | "main" | "mod") {
        parts.push(stem.to_owned());
    }
    parts.join("::")
}

/// The identifier at the start of `text`.
fn leading_ident(text: &str) -> &str {
    let end = text
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(text.len());
    &text[..end]
}

/// The type names `text` implements `Check` for: written out, or as the
/// first argument of every invocation of a macro whose body writes the impl
/// for its first parameter.
fn check_impls(text: &str) -> Vec<String> {
    const IMPL: &str = "impl Check for ";
    let mut types = Vec::new();
    let mut macros = Vec::new();
    for (at, _) in text.match_indices(IMPL) {
        let ty = leading_ident(&text[at + IMPL.len()..]);
        if let Some(param) = ty.strip_prefix('$') {
            let head = text[..at].rfind("macro_rules!").map(|m| &text[m..at]);
            let name = head.map(|h| leading_ident(h["macro_rules!".len()..].trim_start()));
            let first = head.and_then(|h| h.find('$').map(|d| leading_ident(&h[d + 1..])));
            match (name, first) {
                (Some(name), Some(first)) if first == param => macros.push(name.to_owned()),
                _ => types.push(format!("<unreadable macro impl for ${param}>")),
            }
        } else {
            types.push(ty.to_owned());
        }
    }
    for name in macros {
        let call = format!("{name}!(");
        for (at, _) in text.match_indices(&call) {
            let arg = leading_ident(text[at + call.len()..].trim_start());
            types.push(arg.to_owned());
        }
    }
    types
}

/// Every check type in the crate's `src/`, as `type_name` spells it, with the
/// file it was found in.
fn source_types(krate: &Crate) -> BTreeMap<String, PathBuf> {
    let src = krate.dir.join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut out = BTreeMap::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let module = module_path(&src, &file);
        for ty in check_impls(&text) {
            let path = [krate.ident.as_str(), module.as_str(), ty.as_str()]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join("::");
            out.insert(path, file.clone());
        }
    }
    out
}

/// Role and dependency findings: a crate with no or an unknown role, other
/// than one bin, and a family the bin does not depend on.
fn role_problems(crates: &[Crate]) -> Vec<String> {
    let mut problems = Vec::new();
    let name = |c: &Crate| c.dir.file_name().unwrap().to_string_lossy().into_owned();
    for c in crates {
        match c.role.as_deref() {
            None => problems.push(format!("{}: declares no ui-verify role", name(c))),
            Some(r) if !ROLES.contains(&r) => {
                problems.push(format!("{}: unknown role `{r}`", name(c)));
            }
            Some(_) => {}
        }
    }
    let bins: Vec<&Crate> = crates
        .iter()
        .filter(|c| c.role.as_deref() == Some("bin"))
        .collect();
    let [bin] = bins.as_slice() else {
        problems.push(format!("{} crates have the bin role, not one", bins.len()));
        return problems;
    };
    for family in crates
        .iter()
        .filter(|c| c.role.as_deref() == Some("family"))
    {
        let dep = format!("path = \"../{}\"", name(family));
        if !bin.manifest.contains(&dep) {
            problems.push(format!(
                "{}: a family the bin does not depend on",
                name(family)
            ));
        }
    }
    problems
}

/// Every finding for the crates under `tools`, against the `(name, type)`
/// pairs the binary lists.
fn audit(tools: &Path, listed: &[(String, String)]) -> Vec<String> {
    let crates = discover(tools);
    let mut problems = role_problems(&crates);
    let on_disk: BTreeMap<String, PathBuf> = crates.iter().flat_map(source_types).collect();
    let registered: BTreeSet<&str> = listed.iter().map(|(_, t)| t.as_str()).collect();
    for (ty, file) in &on_disk {
        if !registered.contains(ty.as_str()) {
            let file = file.strip_prefix(tools).unwrap_or(file).display();
            problems.push(format!("{ty}: in {file} but never registered"));
        }
    }
    for ty in registered {
        if !on_disk.contains_key(ty) {
            problems.push(format!("{ty}: listed but no `impl Check for` on disk"));
        }
    }
    let mut names = BTreeSet::new();
    for (name, _) in listed {
        if !names.insert(name) {
            problems.push(format!("{name}: registered twice"));
        }
    }
    problems
}

fn tools_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits under tools/")
        .to_path_buf()
}

fn harness(args: &[&str]) -> String {
    let exe = env!("CARGO_BIN_EXE_ui-verify");
    let out = Command::new(exe)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("cannot run {exe} {args:?}: {e}"));
    assert!(
        out.status.success(),
        "ui-verify {args:?} exited {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn every_check_on_disk_is_registered_once() {
    let listed: Vec<(String, String)> = harness(&["--list-types"])
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(n, t)| (n.to_owned(), t.to_owned()))
        .collect();
    let problems = audit(&tools_dir(), &listed);
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    let list = harness(&["--list"]);
    let names: Vec<&str> = list
        .lines()
        .skip_while(|l| *l != "Checks:")
        .skip(1)
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.strip_prefix("  "))
        .filter(|l| !l.starts_with(' '))
        .collect();
    let typed: Vec<&str> = listed.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names, typed,
        "--list and --list-types disagree on the roster"
    );
}

#[test]
fn every_ui_verify_crate_is_behind_the_staleness_guard() {
    let walked: BTreeSet<PathBuf> = harness(&["--list-sources"])
        .lines()
        .filter_map(|l| std::fs::canonicalize(l).ok())
        .collect();
    let missing: Vec<String> = discover(&tools_dir())
        .iter()
        .filter_map(|c| std::fs::canonicalize(&c.dir).ok())
        .filter(|dir| !walked.contains(dir))
        .map(|dir| dir.display().to_string())
        .collect();
    assert!(
        missing.is_empty(),
        "a stale binary would pass after an edit under: {}",
        missing.join(", ")
    );
}

fn plant(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn the_audit_names_every_planted_defect() {
    let root = std::env::temp_dir().join(format!("ui-verify-registration-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let role = |name: &str, r: &str| {
        format!("[package]\nname = \"{name}\"\n[package.metadata.ui-verify]\nrole = \"{r}\"\n")
    };
    let made = "macro_rules! made {\n    ($ty:ident, $n:literal) => {\n        pub struct $ty;\n        impl Check for $ty {}\n    };\n}\n"; // string-gap-exempt: planted Rust source keeps its indentation
    plant(
        &root,
        "ui-verify/Cargo.toml",
        &(role("ui-verify", "bin")
            + "[dependencies]\nui-verify-good = { path = \"../ui-verify-good\" }\n"),
    );
    plant(
        &root,
        "ui-verify/src/lib.rs",
        "pub struct Listed;\nimpl Check for Listed {}\n",
    );
    plant(
        &root,
        "ui-verify-good/Cargo.toml",
        &role("ui-verify-good", "family"),
    );
    plant(
        &root,
        "ui-verify-good/src/lib.rs",
        "mod a;\nmod b;\npub struct Good;\nimpl Check for Good {}\n",
    );
    plant(
        &root,
        "ui-verify-good/src/a.rs",
        &format!("{made}made!(Made, \"made\");\n"),
    );
    plant(
        &root,
        "ui-verify-good/src/b.rs",
        &format!("{made}made!(\n    MadeUnboxed,\n    \"made_unboxed\"\n);\n"), // string-gap-exempt: planted Rust source keeps its indentation
    );
    plant(
        &root,
        "ui-verify-orphan/Cargo.toml",
        &role("ui-verify-orphan", "family"),
    );
    plant(
        &root,
        "ui-verify-orphan/src/lib.rs",
        "pub struct Unboxed;\nimpl Check for Unboxed {}\n",
    );
    plant(
        &root,
        "ui-verify-norole/Cargo.toml",
        "[package]\nname = \"ui-verify-norole\"\n",
    );
    plant(&root, "unrelated/Cargo.toml", &role("unrelated", "family"));

    let listed: Vec<(String, String)> = [
        ("listed", "ui_verify::Listed"),
        ("good", "ui_verify_good::Good"),
        ("made", "ui_verify_good::a::Made"),
        ("ghost", "ui_verify_good::Ghost"),
        ("made", "ui_verify_good::a::Made"),
    ]
    .into_iter()
    .map(|(n, t)| (n.to_owned(), t.to_owned()))
    .collect();
    let mut found = audit(&root, &listed);
    let _ = std::fs::remove_dir_all(&root);
    found.sort();
    let sep = std::path::MAIN_SEPARATOR;
    let mut want = vec![
        "made: registered twice".to_owned(),
        "ui-verify-norole: declares no ui-verify role".to_owned(),
        "ui-verify-orphan: a family the bin does not depend on".to_owned(),
        format!(
            "ui_verify_orphan::Unboxed: in ui-verify-orphan{sep}src{sep}lib.rs but never registered"
        ),
        format!(
            "ui_verify_good::b::MadeUnboxed: in ui-verify-good{sep}src{sep}b.rs but never registered"
        ),
        "ui_verify_good::Ghost: listed but no `impl Check for` on disk".to_owned(),
    ];
    want.sort();
    assert_eq!(found, want);
}

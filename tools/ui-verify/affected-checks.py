#!/usr/bin/env python3
"""affected-checks.py — the ui-verify checks a change since a git ref can affect.

Between releases only these are driven (OPERATOR_REQUESTS O305); the full
sweep is for framework-wide changes or when asked.

A check is selected when any of these holds:

1. its own source file changed;
2. its source quotes, as a string literal, an identifier that a changed
   source file also quotes: a trace event (`canvas-form-shade`), a region
   (`ribbon.item.edit.insert_3d`), a command id (`edit.attachments`) or an
   environment variable (`PDFCER_DIAG_VIEWPORT`). Those literals are the only
   contract between a check and the program, so sharing one is what "this
   change can reach this check" means here;
3. it is in SMOKE, which is always driven.

An engine pin moved since REF counts as change too: every engine crate with a
source file changed between the two pins (`pdfcer-3d/src/raster.rs` is
`pdfcer_3d`) makes every program file naming that crate changed, so rule 2
reaches the checks of whatever calls it. The crate, not the module, because
engine crates re-export their modules' types at the root (`pdfcer_3d::Bounds`
is `bounds::Bounds`), so a caller need not name the module it reaches. A crate
the program never names (`pdfcer_cli`) reaches nothing. A pin this cannot read
selects every check, as `--all` does.

The roster comes from the built harness, not from parsing source:
`ui-verify --list-types` gives each check's name and type path, and the type
path names its module, so a check whose name is a constant or a built string
is seen too. A check's files are its module's file and every file of the
module's submodules, in any `tools/ui-verify*` crate whose role is `bin` or
`family`. Any other source or manifest of a `tools/ui-verify*` crate is
harness plumbing, and its reach is its crate's role
(`[package.metadata.ui-verify] role`):

- `core`, `pixels`, `bin` (the roster and wiring): every check;
- `family`: every check of that family;
- a file under a crate's `tests/`: no check (`cargo test` runs it).

A `tools/ui-verify*` file no crate with a role owns is exit 1, as is a listed
check no source file reaches or a SMOKE name the harness does not list: a
selection that cannot see a check would run without it and say nothing.

Usage:
    python tools/ui-verify/affected-checks.py [--since REF] [--why] [--all] [--exe PATH]
    python tools/ui-verify/affected-checks.py --self-test [--exe PATH]

`--self-test` feeds the selection planted change sets (a core file, a bin
roster file, a family check, a family's plumbing, a harness test, an unowned
crate) and exits 1 when any selects the wrong set.

REF defaults to the newest release tag (`git describe --tags --abbrev=0`).
Uncommitted changes count. Prints one check name per line; `--why` prints the
reason for each to stderr. `--exe` is the harness to ask (default
`target/release/ui-verify.exe`); it must be built from the current tree, or it
refuses. Exit 0 on a selection, 1 when the roster and the source disagree, 2
when git or the harness does not answer.
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EXE = ROOT / "target" / "release" / ("ui-verify.exe" if sys.platform == "win32" else "ui-verify")
CHECK_ROLES = {"bin", "family"}
# Plumbing of these reaches every check: the harness itself, the pixel oracle,
# and the bin's roster and wiring.
EVERY_CHECK_ROLES = {"core", "pixels", "bin"}
# Launch, title, open and the off-screen pointer: what every release must do.
SMOKE = [
    "the_title_bar_carries_the_build_time",
    "read_mode_says_how_to_get_back_out",
    "fillable_fields_are_shaded_on_the_page",
]
# An identifier is lowercase words joined by `.`, `-` or `_` with at least one
# joiner, or an upper-case env var; bare words match too much to mean anything.
IDENT = re.compile(r'"([a-z][a-z0-9]*(?:[.\-][a-z0-9_]+)+|PDFCER_[A-Z0-9_]+)"')
# Literals so common that sharing one says nothing about reach.
COMMON = {"ui-rect", "ui-rect-visible", "frame-phase", "PDFCER_DIAG",
          "PDFCER_DIAG_VIEWPORT", "PDFCER_DIAG_INVOKE", "pdfcer-diag"}


def git(*args):
    out = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)
    if out.returncode != 0:
        sys.exit(f"affected-checks: git {' '.join(args)} failed: {out.stderr.strip()}")
    return out.stdout


# `source = "git+file:///D:/Dev/pdfcer?branch=main#<commit>"` in Cargo.lock.
PIN = re.compile(r'source = "git\+file:///([^?"]+)\?[^#"]*#([0-9a-f]{40})"')
ENGINE_SRC = re.compile(r"^crates/([a-z0-9\-]+)/src/(.+)\.rs$")


def engine_pin(lock_text):
    pins = set(PIN.findall(lock_text))
    return pins.pop() if len(pins) == 1 else None


def engine_touched(since):
    """Engine crates changed between the pins, `None` when every check must
    run, `[]` when the pin did not move."""
    old = subprocess.run(["git", "show", f"{since}:Cargo.lock"], cwd=ROOT,
                         capture_output=True, text=True)
    new = engine_pin((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    if old.returncode != 0 or new is None:
        return None
    old = engine_pin(old.stdout)
    if old is None:
        return None
    if old == new:
        return []
    repo = new[0] if new[0][1:2] == ":" else new[0].lstrip("/")
    diff = subprocess.run(["git", "-C", repo, "diff", "--name-only", f"{old[1]}..{new[1]}"],
                          capture_output=True, text=True)
    if diff.returncode != 0:
        return None
    crates = set()
    for name in diff.stdout.split():
        m = ENGINE_SRC.match(name)
        if m and "/tests" not in name and not name.endswith("tests.rs"):
            crates.add(m.group(1).replace("-", "_"))
    return sorted(crates)


def engine_callers(crates):
    """Program files (not the harness) naming a changed engine crate."""
    hits = {}
    for path in (ROOT / "crates").rglob("*.rs"):
        text = path.read_text(encoding="utf-8", errors="replace")
        for crate in crates:
            if re.search(rf"\b{crate}\b", text):
                hits[path.relative_to(ROOT).as_posix()] = crate
                break
    return hits


def changed_files(since):
    names = set(git("diff", "--name-only", f"{since}..HEAD").split())
    names |= set(git("diff", "--name-only", "HEAD").split())
    names |= set(git("ls-files", "--others", "--exclude-standard").split())
    return sorted(n for n in names if n.endswith(".rs") or HARNESS_MANIFEST.match(n))


# A harness crate's manifest: its dependencies reach what its sources do.
HARNESS_MANIFEST = re.compile(r"^tools/ui-verify[a-z0-9\-]*/Cargo\.toml$")


# A file name is a fixture, shared by checks of unrelated subjects.
FILE = re.compile(r"\.(pdf|prc|u3d|png|jpe?g|txt|toml|json|ron|exe|dxf|svg|zip|md)$")


def idents(text):
    return {m for m in IDENT.findall(text) if m not in COMMON and not FILE.search(m)}


def listed(exe):
    """`(name, type path)` per check, in roster order, from the harness."""
    try:
        out = subprocess.run([str(exe), "--list-types"], cwd=ROOT, capture_output=True,
                             text=True, encoding="utf-8")
    except OSError as e:
        print(f"affected-checks: cannot run {exe}: {e}", file=sys.stderr)
        sys.exit(2)
    if out.returncode != 0:
        print(f"affected-checks: {exe} --list-types exited {out.returncode}:\n"
              f"{out.stderr.strip()}", file=sys.stderr)
        sys.exit(2)
    return [tuple(line.split("\t", 1)) for line in out.stdout.splitlines() if "\t" in line]


def harness_crates():
    """`(lib ident, crate dir, role)` of every `tools/ui-verify*` crate. Exit 1
    on one without a role: its files could be given no reach."""
    found = []
    for manifest in sorted((ROOT / "tools").glob("ui-verify*/Cargo.toml")):
        meta = tomllib.loads(manifest.read_text(encoding="utf-8"))
        package = meta.get("package", {})
        role = package.get("metadata", {}).get("ui-verify", {}).get("role")
        if role not in CHECK_ROLES | EVERY_CHECK_ROLES:
            sys.exit(f"affected-checks: {manifest.relative_to(ROOT).as_posix()} has role "
                     f"{role!r}; expected one of "
                     f"{sorted(CHECK_ROLES | EVERY_CHECK_ROLES)}")
        ident = meta.get("lib", {}).get("name") or package["name"].replace("-", "_")
        found.append((ident, manifest.parent, role))
    return found


def check_crates():
    """`(lib ident, src dir)` of every `tools/ui-verify*` crate holding checks."""
    return [(i, d / "src") for i, d, role in harness_crates() if role in CHECK_ROLES]


def owner(rel, crates):
    """`(ident, crate dir, role)` of the harness crate holding `rel`, `None`
    outside `tools/ui-verify*`. Exit 1 on a harness path no crate owns."""
    if not rel.startswith("tools/ui-verify"):
        return None
    path = ROOT / rel
    for crate in crates:
        if path.is_relative_to(crate[1]):
            return crate
    sys.exit(f"affected-checks: {rel} is under tools/ui-verify* but in no crate with a "
             "role; give its crate `[package.metadata.ui-verify] role`")


def module_of(src, path):
    """`src/checks/signing/archive.rs` -> `checks::signing::archive`."""
    parts = list(path.relative_to(src).with_suffix("").parts)
    if parts and parts[-1] in ("lib", "main", "mod"):
        parts.pop()
    return "::".join(parts)


def check_files(roster):
    """path -> names of the checks whose module is that file's or an ancestor's.
    Exit 1 when a listed check has no file."""
    modules = {}  # (ident, module) -> [path]
    for ident, src in check_crates():
        for path in sorted(src.rglob("*.rs")):
            modules.setdefault((ident, module_of(src, path)), []).append(path)
    files = {}
    for name, ty in roster:
        ident, *module, _ = ty.split("::")
        prefix = "::".join(module)
        paths = [p for (i, m), ps in modules.items() if i == ident
                 and (m == prefix or m.startswith(prefix + "::")) for p in ps]
        if not paths:
            sys.exit(f"affected-checks: `{name}` ({ty}) has no source file under any "
                     "tools/ui-verify* crate with a check role")
        for path in paths:
            files.setdefault(path, []).append(name)
    return files


def select(changed, roster, by_file):
    """name -> reason for every check `changed` (repo-relative paths) reaches."""
    crates = harness_crates()
    checks = {}  # path -> (names, idents)
    for path, names in by_file.items():
        checks[path] = (names, idents(path.read_text(encoding="utf-8", errors="replace")))
    family = {}  # lib ident -> its checks' names
    for name, ty in roster:
        family.setdefault(ty.split("::", 1)[0], []).append(name)

    picked = {name: "always driven" for name in SMOKE}
    reach = {}  # ident -> changed file that quotes it
    own = set()
    for rel in changed:
        path = ROOT / rel
        if path in checks:
            own.add(path)
            continue
        crate = owner(rel, crates)  # a deleted harness file still has a reach
        if crate is None:
            if path.is_file():
                for ident in idents(path.read_text(encoding="utf-8", errors="replace")):
                    reach.setdefault(ident, rel)
            continue
        ident, root, role = crate
        if path.is_relative_to(root / "tests"):
            continue  # a harness test: `cargo test` runs it, no check drives it
        if role in EVERY_CHECK_ROLES:
            for name, _ in roster:
                picked.setdefault(name, f"{rel} is {role} plumbing, which every check runs")
        else:
            names = family.get(ident)
            if not names:
                sys.exit(f"affected-checks: {rel} is plumbing of family {ident}, which the "
                         "harness lists no check of")
            for name in names:
                picked.setdefault(name, f"{rel} is plumbing of family {ident}")

    for path, (names, ids) in checks.items():
        rel = path.relative_to(ROOT).as_posix()
        reason = None
        if path in own:
            reason = f"its source {rel} changed"
        else:
            shared = sorted(ids & reach.keys())
            if shared:
                reason = f'quotes "{shared[0]}", as {reach[shared[0]]} does'
        if reason:
            for name in names:
                picked.setdefault(name, reason)
    return picked


def family_cases(ident, root, roster, by_file):
    """One family's cases: its plumbing selects all of it, one check file only its own."""
    rel = lambda p: p.relative_to(ROOT).as_posix()
    names = {n for n, ty in roster if ty.split("::", 1)[0] == ident}
    path, own = next((p, set(ns)) for p, ns in sorted(by_file.items())
                     if p.is_relative_to(root))
    whole = names | set(SMOKE)
    return [
        (f"{ident}'s plumbing", [rel(root / "src" / "lib.rs")],
         lambda s: bool(names) and s == whole),
        (f"one check file ({rel(path)})", [rel(path)], lambda s: own <= s and s < whole),
    ]


def self_test(roster, by_file):
    """Plant change sets on the real crates; exit 1 when one selects wrongly."""
    crates = harness_crates()
    total = {name for name, _ in roster}
    smoke = set(SMOKE)
    by_role = {}
    for ident, root, role in crates:
        by_role.setdefault(role, []).append((ident, root))
    first_rs = lambda root: next(p for p in sorted((root / "src").rglob("*.rs"))
                                 if p not in by_file)
    rel = lambda p: p.relative_to(ROOT).as_posix()
    core = rel(first_rs(by_role["core"][0][1]))
    bin_root = by_role["bin"][0][1]
    roster_file = rel(bin_root / "src" / "checks" / "roster.rs")
    cases = [
        ("a core file", [core], lambda s: s == total),
        ("the core manifest", [rel(by_role["core"][0][1] / "Cargo.toml")],
         lambda s: s == total),
        ("the bin's roster", [roster_file], lambda s: s == total),
        ("the bin's wiring", [rel(bin_root / "src" / "main.rs")], lambda s: s == total),
        ("a pixels file", [rel(first_rs(by_role["pixels"][0][1]))], lambda s: s == total),
        ("a harness test", [rel(bin_root / "tests" / "every_check_is_registered.rs")],
         lambda s: s == smoke),
        ("nothing", [], lambda s: s == smoke),
    ]
    for ident, root in by_role["family"]:
        cases += family_cases(ident, root, roster, by_file)
    failed = 0
    for label, changed, ok in cases:
        got = set(select(changed, roster, by_file))
        good = ok(got)
        failed += not good
        print(f"{'ok  ' if good else 'FAIL'} {label}: {len(got)} of {len(total)}")
    try:
        select(["tools/ui-verify-unowned/src/lib.rs"], roster, by_file)
        print("FAIL an unowned harness path selected instead of refusing")
        failed += 1
    except SystemExit as e:
        good = e.code not in (0, None)
        print(f"{'ok  ' if good else 'FAIL'} an unowned harness path refuses")
        failed += not good
    print(f"affected-checks: self-test {'FAILED' if failed else 'passed'}, "
          f"{failed} wrong", file=sys.stderr)
    sys.exit(1 if failed else 0)


def main():
    argv = sys.argv[1:]
    why = "--why" in argv
    exe = Path(argv[argv.index("--exe") + 1]) if "--exe" in argv else EXE
    roster = listed(exe)
    missing = [n for n in SMOKE if n not in {name for name, _ in roster}]
    if missing:
        sys.exit(f"affected-checks: SMOKE names {', '.join(missing)}, which the harness "
                 "does not list")
    by_file = check_files(roster)
    if "--self-test" in argv:
        self_test(roster, by_file)
    since = argv[argv.index("--since") + 1] if "--since" in argv else \
        git("describe", "--tags", "--abbrev=0").strip()
    changed = changed_files(since)
    touched = engine_touched(since)
    if touched is None or "--all" in argv:
        for name, _ in roster:
            print(name)
        print(f"affected-checks: every check, {len(roster)} (the engine's reach cannot be "
              "bounded, or --all)", file=sys.stderr)
        return
    via_engine = engine_callers(touched)
    changed = sorted(set(changed) | via_engine.keys())
    picked = select(changed, roster, by_file)
    for name in sorted(picked):
        print(name)
        if why:
            print(f"{name}: {picked[name]}", file=sys.stderr)
    print(f"affected-checks: {len(picked)} of {len(roster)} "
          f"checks, {len(changed)} changed files since {since} "
          f"({len(via_engine)} calling the changed engine crates {', '.join(touched) or 'none'})",
          file=sys.stderr)


if __name__ == "__main__":
    main()

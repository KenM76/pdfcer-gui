#!/usr/bin/env python3
"""Structure gate: long functions, long files, copy-pasted helpers.

Measures production Rust under `crates/` and every `tools/<crate>/` (a file's
text outside its test items, as `rustlines.test_item_spans` scopes them: a
`#[cfg(test)]` hides the one item it annotates, never the rest of the file; `tests/`, `benches/`, `fuzz/`,
`examples/` and `target/` are skipped, as is a `tests.rs` or `*_tests.rs`
file, which this repository only ever includes under `#[cfg(test)]`) for:

* a function longer than MAX_FN_LINES lines;
* a file whose production part is longer than MAX_FILE_LINES lines;
* a private free `fn` with the same name AND body (whitespace ignored) in two
  or more files of one crate -- the copy-paste signature. A crate GROUP counts
  as one crate here: every `tools/ui-verify*` crate is `tools/ui-verify`, so a
  helper copied between the harness's crates is still found;
* a workspace member not under `crates/` or directly under `tools/`, which this
  gate would never read.

`code-structure-baseline.txt` beside this script is DEBT, not an allowlist: a
new violation fails, and so does a baseline line that no longer occurs
(delete it), so the list only shrinks. Never regenerate it to admit a new one.

Usage: check-code-structure.py [--write-baseline | --self-test]
Exit 0 clean, 1 on any new or stale entry.
"""

import argparse
import re
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rustlines import FN_HEAD, blank_spans, covered_lines, test_item_spans  # noqa: E402
from workspace import members  # noqa: E402

MAX_FN_LINES = 80
MAX_FILE_LINES = 800
SKIP_DIRS = {"tests", "benches", "fuzz", "examples", "target", ".git", ".claude"}
FN_RE = re.compile(FN_HEAD + r"(\w+)")
TEST_FILE = re.compile(r"(^|_)tests?\.rs$")
BASELINE = Path(__file__).resolve().parent / "code-structure-baseline.txt"


def production_lines(text: str) -> tuple[list[str], int]:
    """The lines of `text` with test items blanked (indices kept), and the
    file's production length: its lines not wholly inside a test item."""
    spans = test_item_spans(text)
    lines = blank_spans(text, spans).split("\n")
    return lines, len(lines) - covered_lines(text, spans)


def functions(lines: list[str]):
    """Yield (name, first_line_index, length, body_text) per outermost fn."""
    i = 0
    while i < len(lines):
        m = FN_RE.match(lines[i])
        if not m:
            i += 1
            continue
        depth, started, j = 0, False, i
        while j < len(lines):
            code = lines[j].split("//", 1)[0]
            if not started and ";" in code and "{" not in code:
                break  # a trait method declaration has no body
            depth += code.count("{") - code.count("}")
            if "{" in code:
                started = True
            if started and depth <= 0:
                break
            j += 1
        if started:
            body = "".join("".join(l.split()) for l in lines[i + 1 : j + 1])
            yield m.group(1), i, j - i + 1, body
        i = j + 1


# Crates whose private helpers are one duplicate scope: pattern -> scope name.
DUP_GROUPS = {re.compile(r"^tools/ui-verify(-[\w-]+)?$"): "tools/ui-verify"}


def crate_of(path: Path, root: Path) -> str:
    for parent in path.parents:
        if (parent / "Cargo.toml").exists():
            crate = parent.relative_to(root).as_posix() or "."
            return next((g for p, g in DUP_GROUPS.items() if p.match(crate)), crate)
    return "."


def unscanned(root: Path) -> list[str]:
    """Workspace members `sources` never reads."""
    return [m for m in members(root)
            if not (m.startswith("crates/") or Path(m).parent.as_posix() == "tools")]


def sources(root: Path):
    """Every production `.rs` under the crates this repository owns."""
    tops = [root / "crates"] + [
        d for d in sorted((root / "tools").glob("*")) if (d / "Cargo.toml").is_file()
    ]
    for top in tops:
        if not top.is_dir():
            continue
        for path in sorted(top.rglob("*.rs")):
            if TEST_FILE.search(path.name):
                continue
            if not any(p in SKIP_DIRS for p in path.relative_to(root).parts):
                yield path


def measure(root: Path) -> set[str]:
    found: set[str] = set()
    helpers: dict[tuple[str, str, str], set[str]] = defaultdict(set)
    for path in sources(root):
        name = path.relative_to(root).as_posix()
        lines, length = production_lines(path.read_text(encoding="utf-8", errors="replace"))
        if length > MAX_FILE_LINES:
            found.add(f"file {name}")
        for fn, start, length, body in functions(lines):
            if length > MAX_FN_LINES:
                found.add(f"fn {name}::{fn}")
            if lines[start].startswith("fn "):  # impl methods may legitimately repeat
                helpers[(crate_of(path, root), fn, body)].add(name)
    for (crate, fn, _), files in helpers.items():
        if len(files) > 1:
            found.add(f"dup {crate}::{fn} in {', '.join(sorted(files))}")
    return found


def self_test() -> int:
    """Plants one of each violation, the same fn and file violations behind an
    early test-only helper, a long fn under each declaration head `FN_HEAD`
    reads, and a clean file; exactly those are found."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        src = root / "crates" / "c" / "src"
        src.mkdir(parents=True)
        (root / "crates" / "c" / "Cargo.toml").write_text("[package]\n")
        helper = "fn twin(a: u8) -> u8 {\n    a + 1\n}\n"
        long_fn = "fn long() {\n" + "    let _ = 1;\n" * MAX_FN_LINES + "}\n"
        (src / "a.rs").write_text(helper + long_fn, newline="")
        (src / "b.rs").write_text(helper, newline="")
        (src / "big.rs").write_text("const X: u8 = 1;\n" * (MAX_FILE_LINES + 1), newline="")
        (src / "x_tests.rs").write_text(long_fn, newline="")
        tested = "fn ok() {}\n#[cfg(test)]\nmod t {\n" + "    fn f() {}\n" * 900 + "}\n"
        (src / "clean.rs").write_text(tested, newline="")
        early = "#[cfg(test)]\nfn helper() {}\n\n"
        (src / "early.rs").write_text(early + long_fn.replace("long", "late"), newline="")
        early_file = early + "const X: u8 = 1;\n" * (MAX_FILE_LINES + 1)
        (src / "earlybig.rs").write_text(early_file, newline="")
        heads = {
            "inpath": "pub(in crate::x) fn ",
            "externc": 'extern "C" fn ',
            "constunsafe": "pub(crate) const unsafe fn ",
            "special": "    default fn ",
            "attributed": "#[inline] #[must_use] pub fn ",
            "raw": "pub(super) async unsafe extern fn r#",
        }
        forms = "".join(long_fn.replace("fn long", f"{h}{n}") for n, h in heads.items())
        (src / "forms.rs").write_text(forms, newline="")
        for tool in ("ui-verify", "ui-verify-x", "other"):
            (root / "tools" / tool / "src").mkdir(parents=True)
            (root / "tools" / tool / "Cargo.toml").write_text("[package]\n")
            (root / "tools" / tool / "src" / "h.rs").write_text(helper.replace("twin", "kin"))
        (root / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["crates/c", "tools/other", "tools/a/crates/deep"]\n')
        found = measure(root) | {f"unscanned {m}" for m in unscanned(root)}
    want = {f"fn crates/c/src/forms.rs::{n}" for n in heads} | {
        "fn crates/c/src/a.rs::long",
        "fn crates/c/src/early.rs::late",
        "file crates/c/src/earlybig.rs",
        "file crates/c/src/big.rs",
        "dup crates/c::twin in crates/c/src/a.rs, crates/c/src/b.rs",
        "dup tools/ui-verify::kin in tools/ui-verify-x/src/h.rs, tools/ui-verify/src/h.rs",
        "unscanned tools/a/crates/deep",
    }
    ok = found == want
    if not ok:
        print(f"self-test: wanted {sorted(want)}, found {sorted(found)}")
    print("self-test:", "PASS" if ok else "FAIL")
    return 0 if ok else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--write-baseline", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    root = Path(__file__).resolve().parents[2]
    hidden = unscanned(root)
    for m in hidden:
        print(f"UNSCANNED {m}  (a workspace member this gate never reads)")
    if hidden:
        return 1
    found = measure(root)
    if args.write_baseline:
        BASELINE.write_bytes(("\n".join(sorted(found)) + "\n").encode())
        print(f"code-structure: baseline written, {len(found)} entr(ies)")
        return 0
    baseline = {
        l.strip()
        for l in BASELINE.read_text(encoding="utf-8").splitlines()
        if l.strip() and not l.startswith("#")
    } if BASELINE.exists() else set()
    new, stale = sorted(found - baseline), sorted(baseline - found)
    for entry in new:
        print(f"NEW   {entry}")
    for entry in stale:
        print(f"STALE {entry}  (fixed -- delete this baseline line)")
    if new or stale:
        print(f"code-structure: FAIL -- {len(new)} new, {len(stale)} stale; limits fn "
              f"{MAX_FN_LINES} lines, file {MAX_FILE_LINES} production lines, no "
              "duplicated private helpers")
        return 1
    print(f"code-structure: clean -- {len(found)} baseline entr(ies) of debt, none new")
    return 0


if __name__ == "__main__":
    sys.exit(main())

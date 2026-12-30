#!/usr/bin/env python3
"""check-design-pointers.py — every `Design and rationale:` pointer resolves.

A module header in a `crates/<crate>/` or `tools/<crate>/` crate names its design document as
``Design and rationale: `docs/modules/<crate>/<module>.md` ``. Moving a module
to another crate, or renaming it, leaves the pointer naming a file that does
not exist, and nothing else reads these lines: the header goes on citing a
document nobody can open. This gate fails on any pointer whose path, taken
from the repository root, is not a file. A pointer wrapped onto the next
comment line is read there.

Scope: production and test `.rs` under every crate with a manifest directly
under `crates/` or `tools/` (the application crates, the ui-verify harness and
theirs), found by glob so a new crate cannot be skipped.

Usage: check-design-pointers.py [--root DIR] [--self-test]
Exit 0 clean, 1 on a dangling pointer.
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

POINTER = re.compile(r"Design and rationale:[ \t]*(?:\r?\n\s*//[/!]?\s*)?`?([^`\s]+?)`?[.,;)]*(?:\s|$)")
SKIP = {"target", ".git", ".claude", "__pycache__"}


def pointers(root: Path):
    """`(file, line, path)` for every pointer under `crates/*/` and `tools/*/` crates."""
    manifests = [m for d in ("crates", "tools") for m in (root / d).glob("*/Cargo.toml")]
    for manifest in sorted(manifests):
        for path in sorted(manifest.parent.rglob("*.rs")):
            if any(p in SKIP for p in path.relative_to(root).parts):
                continue
            text = path.read_text(encoding="utf-8", errors="replace")
            for m in POINTER.finditer(text):
                yield path.relative_to(root).as_posix(), text.count("\n", 0, m.start()) + 1, m.group(1)


def dangling(root: Path) -> list[str]:
    return [f"{f}:{n}: names {p}, which is not a file"
            for f, n, p in pointers(root) if not (root / p).is_file()]


def self_test() -> int:
    """A resolving pointer, a wrapped one, a dangling one, a dangling wrapped
    one, one outside any crate, and a dangling one in a `crates/` crate:
    exactly the three dangling are found."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "docs").mkdir()
        (root / "docs" / "a.md").write_text("a\n")
        src = root / "tools" / "t" / "src"
        src.mkdir(parents=True)
        (root / "tools" / "t" / "Cargo.toml").write_text("[package]\n")
        (src / "ok.rs").write_text("//! Design and rationale: `docs/a.md`.\n")
        (src / "wrapped.rs").write_text("//! more. Design and rationale:\n//! `docs/a.md`.\n")
        (src / "gone.rs").write_text("//! Design and rationale: `docs/gone.md`.\n")
        (src / "gonewrap.rs").write_text("/// x Design and rationale:\n/// docs/gw.md\n")
        (root / "tools" / "loose.rs").write_text("//! Design and rationale: `docs/x.md`.\n")
        app = root / "crates" / "c" / "src"
        app.mkdir(parents=True)
        (root / "crates" / "c" / "Cargo.toml").write_text("[package]\n")
        (app / "gone.rs").write_text("//! Design and rationale: `docs/c.md`.\n")
        found = sorted(d.split(":")[0] for d in dangling(root))
    want = ["crates/c/src/gone.rs", "tools/t/src/gone.rs", "tools/t/src/gonewrap.rs"]
    ok = found == want
    if not ok:
        print(f"self-test: wanted {want}, found {found}")
    print("check-design-pointers self-test:", "PASS" if ok else "FAIL")
    return 0 if ok else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    bad = dangling(args.root)
    for b in bad:
        print(f"  {b}")
    if bad:
        print(f"check-design-pointers: FAIL -- {len(bad)} dangling pointer(s)")
        return 1
    count = sum(1 for _ in pointers(args.root))
    print(f"check-design-pointers: clean -- {count} pointer(s), all resolve")
    return 0


if __name__ == "__main__":
    sys.exit(main())

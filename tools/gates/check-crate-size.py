#!/usr/bin/env python3
"""Crate-size gate: no workspace crate grows past MAX_CRATE_LINES.

The same rule and numbers as pdfcer's `tools/check-crate-size.py`, so the two
workspaces split to one standard.

Counts PRODUCTION Rust lines per crate (every `crates/*` and `tools/*` with a
`Cargo.toml`): each `src/` file up to its first `#[cfg(test)]`, skipping
`tests.rs`, `*_tests.rs` and anything under a `tests/`, `benches/` or
`examples/` directory.

A crate over the cap is listed in tools/gates/crate-size-baseline.txt with its
ceiling. The baseline is DEBT, not an allowlist:
* a crate over its ceiling (or over the cap with no entry) fails: new
  capability code belongs in a feature crate;
* a crate more than SLACK lines under its ceiling fails until the ceiling is
  lowered (`--write-baseline`), so every split ratchets the ceiling down;
* an entry for a crate now under the cap, or for no crate, fails until deleted.

Usage: check-crate-size.py [--root DIR] [--write-baseline | --self-test]
Exit 0 clean, 1 otherwise.
"""

import argparse
import sys
import tempfile
from pathlib import Path

MAX_CRATE_LINES = 40_000
SLACK = 2_000
BASELINE = Path("tools/gates/crate-size-baseline.txt")
SKIP_DIRS = {"tests", "benches", "examples"}
CRATE_PARENTS = ("crates", "tools")


def production_line_count(text: str) -> int:
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if line.strip().startswith("#[cfg(test)]"):
            return i
    return len(lines)


def measure(root: Path) -> dict[str, int]:
    sizes: dict[str, int] = {}
    for parent in CRATE_PARENTS:
        for manifest in sorted((root / parent).glob("*/Cargo.toml")):
            crate = manifest.parent
            total = 0
            for path in sorted((crate / "src").rglob("*.rs")):
                rel = path.relative_to(crate / "src")
                if any(part in SKIP_DIRS for part in rel.parts[:-1]):
                    continue
                if path.name == "tests.rs" or path.name.endswith("_tests.rs"):
                    continue
                total += production_line_count(path.read_text(encoding="utf-8"))
            sizes[crate.name] = total
    return sizes


def read_baseline(path: Path) -> dict[str, int]:
    out: dict[str, int] = {}
    if not path.exists():
        return out
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, ceiling = line.split("|")
        out[name.strip()] = int(ceiling.strip())
    return out


def write_baseline(path: Path, sizes: dict[str, int], cap: int) -> None:
    rows = [
        "# crate | production-line ceiling. DEBT: only ever lowered.",
        "# See tools/gates/check-crate-size.py.",
    ]
    rows += [f"{n} | {s}" for n, s in sorted(sizes.items()) if s > cap]
    path.write_bytes(("\n".join(rows) + "\n").encode("utf-8"))


def violations(sizes: dict[str, int], baseline: dict[str, int], cap: int, slack: int) -> list[str]:
    bad = []
    for name, size in sorted(sizes.items()):
        ceiling = baseline.get(name)
        if ceiling is None:
            if size > cap:
                bad.append(f"{name}: {size} production lines, over the {cap} cap; "
                           "move a capability into its own crate")
        elif size > ceiling:
            bad.append(f"{name}: {size} production lines, over its ceiling {ceiling}; "
                       "new capability code belongs in a feature crate, not here")
        elif size <= cap:
            bad.append(f"{name}: now {size}, under the cap; delete its baseline line")
        elif ceiling - size > slack:
            bad.append(f"{name}: {size}, {ceiling - size} under its ceiling {ceiling}; "
                       "lower it with --write-baseline")
    for name in sorted(set(baseline) - set(sizes)):
        bad.append(f"{name}: in the baseline but no such crate; delete the line")
    return bad


def self_test() -> int:
    """Plant one crate per failure mode in a scratch tree; each must be named."""
    cap, slack = 10, 2
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        plan = {"grown": 20, "shrunk": 15, "under": 5, "fine": 18, "nocap": 12, "small": 3}
        for name, n in plan.items():
            src = root / "crates" / name / "src"
            src.mkdir(parents=True)
            (root / "crates" / name / "Cargo.toml").write_text("[package]\n")
            body = "fn f() {}\n" * n + "#[cfg(test)]\nmod tests {\n" + "fn t() {}\n" * 50 + "}"
            (src / "lib.rs").write_text(body.rstrip("\n"), encoding="utf-8")
            (src / "tests.rs").write_text("fn t() {}\n" * 99, encoding="utf-8")
        sizes = measure(root)
        baseline = {"grown": 18, "shrunk": 19, "under": 12, "fine": 19, "gone": 30}
        found = {b.split(":")[0] for b in violations(sizes, baseline, cap, slack)}
    want = {"grown", "shrunk", "under", "nocap", "gone"}
    ok = found == want and sizes["fine"] == 18
    if not ok:
        print(f"self-test: wanted {sorted(want)}, found {sorted(found)}; fine={sizes['fine']}")
    print("crate-size self-test:", "PASS" if ok else "FAIL")
    return 0 if ok else 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    ap.add_argument("--write-baseline", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    sizes = measure(args.root)
    base_path = args.root / BASELINE
    if args.write_baseline:
        write_baseline(base_path, sizes, MAX_CRATE_LINES)
        print(f"crate-size: baseline written to {BASELINE}")
        return 0
    baseline = read_baseline(base_path)
    bad = violations(sizes, baseline, MAX_CRATE_LINES, SLACK)
    if bad:
        print("crate-size: FAIL")
        for b in bad:
            print(f"  {b}")
        return 1
    over = sum(1 for n in sizes if n in baseline)
    print(f"crate-size: clean -- {len(sizes)} crate(s), {over} over the cap carried as DEBT")
    return 0


if __name__ == "__main__":
    sys.exit(main())

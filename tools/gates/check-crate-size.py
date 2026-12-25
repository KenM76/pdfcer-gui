#!/usr/bin/env python3
"""Crate-size gate: no workspace crate grows past MAX_CRATE_LINES.

The same rule and numbers as pdfcer's `tools/check-crate-size.py`, so the two
workspaces split to one standard.

Counts production CODE lines per crate (every `crates/*` and `tools/*` with a
`Cargo.toml`): each `src/` file minus every `#[cfg(test)]` item, skipping
`tests.rs`, `*_tests.rs` and anything under a `tests/`, `benches/` or
`examples/` directory. Comment and blank lines never count (`rustlines.py`),
so trimming comments buys no room. Where a feature lands is
`check-core-placement.py`'s question, not this one's.

A crate over the cap is listed in tools/gates/crate-size-baseline.txt with its
ceiling. The baseline is DEBT, not an allowlist:
* a crate over its ceiling (or over the cap with no entry) fails: new
  capability code belongs in a feature crate;
* a crate more than SLACK lines under its ceiling fails until the ceiling is
  lowered (`--write-baseline`), so every split ratchets the ceiling down;
* `--write-baseline` only lowers a ceiling or drops an entry; it never adds
  one or raises one;
* an entry for a crate now under the cap, or for no crate, fails until deleted;
* a workspace member not directly under `crates/` or `tools/` fails: this gate
  would never measure it.

Usage: check-crate-size.py [--root DIR] [--write-baseline | --self-test]
Exit 0 clean, 1 otherwise.
"""

import argparse
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rustlines import code_line_count  # noqa: E402
from rustlines import self_test as counter_self_test  # noqa: E402
from workspace import outside  # noqa: E402

MAX_CRATE_LINES = 40_000
SLACK = 2_000
BASELINE = Path("tools/gates/crate-size-baseline.txt")
SKIP_DIRS = {"tests", "benches", "examples"}
CRATE_PARENTS = ("crates", "tools")


def is_production(rel: Path) -> bool:
    """Whether a path relative to a crate's `src/` holds production code."""
    if any(part in SKIP_DIRS for part in rel.parts[:-1]):
        return False
    return rel.suffix == ".rs" and rel.name != "tests.rs" and not rel.name.endswith("_tests.rs")


def measure(root: Path) -> dict[str, int]:
    sizes: dict[str, int] = {}
    for parent in CRATE_PARENTS:
        for manifest in sorted((root / parent).glob("*/Cargo.toml")):
            src = manifest.parent / "src"
            sizes[manifest.parent.name] = sum(
                code_line_count(p.read_text(encoding="utf-8"))
                for p in sorted(src.rglob("*.rs"))
                if is_production(p.relative_to(src))
            )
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
    """Lower each ceiling to its crate's size; drop entries now under the cap."""
    old = read_baseline(path)
    rows = [
        "# crate | production CODE-line ceiling. DEBT: only ever lowered.",
        "# See tools/gates/check-crate-size.py.",
    ]
    rows += [
        f"{n} | {min(c, sizes[n])}"
        for n, c in sorted(old.items())
        if n in sizes and sizes[n] > cap
    ]
    path.write_bytes(("\n".join(rows) + "\n").encode("utf-8"))


def violations(sizes: dict[str, int], baseline: dict[str, int], cap: int, slack: int) -> list[str]:
    bad = []
    for name, size in sorted(sizes.items()):
        ceiling = baseline.get(name)
        if ceiling is None:
            if size > cap:
                bad.append(f"{name}: {size} production code lines, over the {cap} cap; "
                           "move a capability into its own crate")
        elif size > ceiling:
            bad.append(f"{name}: {size} production code lines, over its ceiling {ceiling}; "
                       "new capability code belongs in a feature crate, not here")
        elif size <= cap:
            bad.append(f"{name}: now {size}, under the cap; delete its baseline line")
        elif ceiling - size > slack:
            bad.append(f"{name}: {size}, {ceiling - size} under its ceiling {ceiling}; "
                       "lower it with --write-baseline")
    for name in sorted(set(baseline) - set(sizes)):
        bad.append(f"{name}: in the baseline but no such crate; delete the line")
    return bad


def unmeasured(root: Path) -> list[str]:
    return [f"{m}: a workspace member this gate never measures; put the crate directly "
            f"under {' or '.join(CRATE_PARENTS)}" for m in outside(root, CRATE_PARENTS)]


def self_test() -> int:
    """Plant one crate per failure mode in a scratch tree; each must be named.

    Every planted line of code carries comment and blank lines that must not
    count, and the baseline writer must lower without adding or raising.
    """
    cap, slack = 10, 2
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        plan = {"grown": 20, "shrunk": 15, "under": 5, "fine": 18, "nocap": 12, "small": 3}
        for name, n in plan.items():
            src = root / "crates" / name / "src"
            src.mkdir(parents=True)
            (root / "crates" / name / "Cargo.toml").write_text("[package]\n")
            body = "fn f() {}\n// note\n\n/* a\n b */\n" * n
            body += "#[cfg(test)]\nmod tests {\n" + "fn t() {}\n" * 50 + "}"
            (src / "lib.rs").write_text(body, encoding="utf-8")
            (src / "tests.rs").write_text("fn t() {}\n" * 99, encoding="utf-8")
        sizes = measure(root)
        baseline = {"grown": 18, "shrunk": 19, "under": 12, "fine": 19, "gone": 30}
        found = {b.split(":")[0] for b in violations(sizes, baseline, cap, slack)}
        written = root / "baseline.txt"
        written.write_text("grown | 18\nshrunk | 19\nunder | 12\ngone | 30\n", encoding="utf-8")
        write_baseline(written, sizes, cap)
        rewritten = read_baseline(written)
        (root / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["crates/fine", "tools/fine", "tools/x/crates/deep"]\n')
        hidden = unmeasured(root)
    want = {"grown", "shrunk", "under", "nocap", "gone"}
    want_written = {"grown": 18, "shrunk": 15}
    counter = counter_self_test()
    deep = [h.split(":")[0] for h in hidden] == ["tools/x/crates/deep"]
    ok = (found == want and sizes["fine"] == 18 and rewritten == want_written
          and not counter and deep)
    if not ok:
        print(f"self-test: wanted {sorted(want)}, found {sorted(found)}; "
              f"fine={sizes['fine']}; written {rewritten}; counter {counter}; "
              f"unmeasured {hidden}")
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
    bad = violations(sizes, baseline, MAX_CRATE_LINES, SLACK) + unmeasured(args.root)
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

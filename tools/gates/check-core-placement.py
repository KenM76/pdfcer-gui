#!/usr/bin/env python3
"""Core-placement gate: new capability code goes in a feature crate (O482).

A change that adds net production CODE lines to `pdfcer-gui` or
`pdfcer-gui-base` fails, except in the wiring layer listed in
`core-placement-wiring.txt` (command registration, dispatch, the module tree).
Lines are counted by `rustlines.py`: comments and blanks never count, and a
file stops at its first `#[cfg(test)]`; test files never count. The net is per
crate over its non-wiring files, so deletions always pass and code moved
between two core files is neutral.

The change measured is the working tree (staged, unstaged and untracked)
against a base:
* default: `HEAD`, the commit about to be made;
* `--since-release`: the merge-base of `HEAD` and the newest `v*` tag, so a
  violation already committed stays red until it is undone. Exit 2 (SKIPPED)
  when no such tag is reachable;
* `--base REF`: any ref.

Usage: check-core-placement.py [--root DIR] [--base REF | --since-release | --self-test]
Exit 0 clean, 1 a violation or a stale wiring entry, 2 skipped.
"""

import argparse
import importlib.util
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from rustlines import code_line_count  # noqa: E402

_spec = importlib.util.spec_from_file_location("crate_size", HERE / "check-crate-size.py")
_crate_size = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_crate_size)
is_production = _crate_size.is_production

CORE = ("crates/pdfcer-gui", "crates/pdfcer-gui-base")
WIRING = Path("tools/gates/core-placement-wiring.txt")


def git(root: Path, *args: str) -> str:
    done = subprocess.run(
        ["git", "-C", str(root), *args], capture_output=True, text=True, encoding="utf-8"
    )
    if done.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout


def read_wiring(path: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            where, why = (part.strip() for part in line.split("|", 1))
            out[where] = why
    return out


def is_wiring(path: str, wiring: dict[str, str]) -> bool:
    return any(path == w or (w.endswith("/") and path.startswith(w)) for w in wiring)


def crate_of(path: str) -> str | None:
    """The core crate a production file belongs to, or `None`."""
    for crate in CORE:
        prefix = f"{crate}/src/"
        if path.startswith(prefix) and is_production(Path(path[len(prefix):])):
            return crate.split("/")[-1]
    return None


def changed_files(root: Path, base: str) -> list[str]:
    # The working tree, not the index: `git diff <ref>` without `--cached`
    # compares the files on disk, and `--others` adds the untracked ones.
    roots = [f"{c}/src" for c in CORE]
    tracked = git(root, "diff", "--name-only", "--no-renames", base, "--", *roots)
    fresh = git(root, "ls-files", "--others", "--exclude-standard", "--", *roots)
    return sorted(set(tracked.split()) | set(fresh.split()))


def code_lines_at(root: Path, base: str, path: str) -> int:
    done = subprocess.run(
        ["git", "-C", str(root), "show", f"{base}:{path}"],
        capture_output=True, text=True, encoding="utf-8",
    )
    return code_line_count(done.stdout) if done.returncode == 0 else 0


def deltas(root: Path, base: str) -> list[tuple[str, str, int]]:
    """(crate, path, code-line delta) for every changed core production file."""
    out = []
    for path in changed_files(root, base):
        crate = crate_of(path)
        if crate is None:
            continue
        disk = root / path
        after = code_line_count(disk.read_text(encoding="utf-8")) if disk.exists() else 0
        delta = after - code_lines_at(root, base, path)
        if delta:
            out.append((crate, path, delta))
    return out


def judge(root: Path, base: str, wiring: dict[str, str]) -> list[str]:
    bad = [f"{w}: in {WIRING} but no such path; delete the line"
           for w in wiring if not (root / w.rstrip("/")).exists()]
    net: dict[str, int] = {}
    grew: dict[str, list[str]] = {}
    for crate, path, delta in deltas(root, base):
        if is_wiring(path, wiring):
            print(f"  wiring {path}: {delta:+d}")
            continue
        net[crate] = net.get(crate, 0) + delta
        if delta > 0:
            grew.setdefault(crate, []).append(f"{path} {delta:+d}")
    for crate, n in sorted(net.items()):
        if n > 0:
            bad.append(f"{crate}: {n:+d} production code lines outside the wiring layer "
                       f"against {base} ({', '.join(grew[crate])}); new capability goes in "
                       "a feature crate, wired here by a call")
    return bad


def release_base(root: Path) -> str | None:
    try:
        tag = git(root, "describe", "--tags", "--abbrev=0", "--match", "v*", "HEAD").strip()
        return git(root, "merge-base", "HEAD", tag).strip()
    except RuntimeError:
        return None


def self_test() -> int:
    """Plant each rule in a scratch repository; each verdict must come out."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        files = {
            "crates/pdfcer-gui/src/a.rs": "fn a() {}\n",
            "crates/pdfcer-gui/src/wire.rs": "fn w() {}\n",
            "crates/pdfcer-gui-base/src/b.rs": "fn b() {}\nfn c() {}\n",
            "crates/pdfcer-gui/src/a_tests.rs": "fn t() {}\n",
        }
        for rel, body in files.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(body, encoding="utf-8")
        wiring = {"crates/pdfcer-gui/src/wire.rs": "w"}
        g = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]
        git(root, "init", "-q")
        git(root, "add", "-A")
        git(root, *g, "commit", "-qm", "base")
        git(root, *g, "tag", "v1")

        def verdict(edits: dict[str, str | None], base: str = "HEAD") -> bool:
            saved = {r: (root / r).read_text(encoding="utf-8") if (root / r).exists() else None
                     for r in edits}
            for rel, body in edits.items():
                if body is None:
                    (root / rel).unlink()
                else:
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    (root / rel).write_text(body, encoding="utf-8")
            failed = bool(judge(root, base, wiring))
            for rel, body in saved.items():
                if body is None:
                    (root / rel).unlink(missing_ok=True)
                else:
                    (root / rel).write_text(body, encoding="utf-8")
            return failed

        a, b = "crates/pdfcer-gui/src/a.rs", "crates/pdfcer-gui-base/src/b.rs"
        cases = {
            "feature in a core file fails": (verdict({a: "fn a() {}\nfn x() {}\n"}), True),
            "feature in base fails": (verdict({b: "fn b() {}\nfn c() {}\nfn x() {}\n"}), True),
            "new untracked core file fails": (verdict({"crates/pdfcer-gui/src/n.rs": "fn n() {}\n"}), True),
            "wiring passes": (verdict({"crates/pdfcer-gui/src/wire.rs": "fn w() {}\nfn v() {}\n"}), False),
            "comments pass": (verdict({a: "fn a() {}\n// c\n/* d */\n\n"}), False),
            "deletion passes": (verdict({b: "fn b() {}\n"}), False),
            "a move inside the core passes": (verdict({a: "", "crates/pdfcer-gui/src/m.rs": "fn a() {}\n"}), False),
            "test code passes": (verdict({a: "fn a() {}\n#[cfg(test)]\nmod t { fn x() {} }\n",
                                          "crates/pdfcer-gui/src/a_tests.rs": "fn t() {}\nfn u() {}\n"}), False),
        }
        (root / a).write_text("fn a() {}\nfn x() {}\n", encoding="utf-8")
        git(root, *g, "commit", "-qam", "feature")
        cases["a committed feature passes against HEAD"] = (verdict({}), False)
        cases["a committed feature fails since the release"] = (verdict({}, release_base(root) or "?"), True)
        wiring["crates/pdfcer-gui/src/gone.rs"] = "stale"
        cases["a stale wiring entry fails"] = (verdict({}), True)
    wrong = [name for name, (got, want) in cases.items() if got != want]
    for name in wrong:
        print(f"self-test: {name}: wrong verdict")
    print("core-placement self-test:", "FAIL" if wrong else "PASS")
    return 1 if wrong else 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", type=Path, default=HERE.parents[1])
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--base")
    mode.add_argument("--since-release", action="store_true")
    mode.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    base = args.base or "HEAD"
    if args.since_release:
        base = release_base(args.root)
        if base is None:
            print("core-placement: SKIPPED -- no `v*` tag reachable from HEAD; fetch the tags")
            return 2
    bad = judge(args.root, base, read_wiring(args.root / WIRING))
    if bad:
        print("core-placement: FAIL")
        for b in bad:
            print(f"  {b}")
        return 1
    print(f"core-placement: clean -- no net feature code in the core against {base[:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

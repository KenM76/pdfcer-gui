"""The workspace's member crates, for gates that must not miss one.

`product_crates` is the list a gate scans. It is every `crates/*` member of the
root manifest, so a new crate is scanned from the commit that adds it. `tools/*`
members are the test harness, not the product, and are never in it.

Every way of ending up with too short a list raises `WorkspaceError`, which
exits 1: a gate that scans nothing prints the same words as one that finds
nothing.

As a command, for the shell gates (see `workspace.sh`):

    python workspace.py list [--names] [--root DIR] [--exclude NAME=REASON]...
    python workspace.py --self-test

`list` prints `<crate>/src` directories, one per line, or package directory
names with `--names`.
"""

import argparse
import contextlib
import sys
import tempfile
import tomllib
from collections.abc import Mapping
from pathlib import Path

#: Where a member may live. A third parent is an error until someone decides
#: whether the gates scan it.
PRODUCT, HARNESS = "crates", "tools"

#: The shortest exclusion reason accepted.
MIN_REASON = 20


class WorkspaceError(SystemExit):
    """The crate list cannot be trusted. Uncaught, prints the reason and exits 1."""

    def __init__(self, why: str):
        super().__init__(f"FAIL: workspace crate list: {why}")


def members(root: Path) -> list[str]:
    """`[workspace] members` of `root/Cargo.toml`, as written (no globs here)."""
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    return tomllib.loads(text).get("workspace", {}).get("members", [])


def outside(root: Path, parents: tuple[str, ...]) -> list[str]:
    """Members a gate scanning `<parent>/<crate>/` for each of `parents` cannot see."""
    return [m for m in members(root) if Path(m).parent.as_posix() not in parents]


def _read_members(root: Path) -> list[str]:
    try:
        found = members(root)
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as exc:
        raise WorkspaceError(f"cannot read {root / 'Cargo.toml'}: {exc}") from exc
    if not isinstance(found, list) or not found:
        raise WorkspaceError(f"{root / 'Cargo.toml'} lists no workspace members")
    return found


def product_crates(root: Path, exclude: Mapping[str, str] | None = None) -> list[Path]:
    """`root/crates/<name>` for every product crate, less `exclude`.

    `exclude` maps a crate's directory name to the written reason the caller
    does not scan it. A name that is not a member is an error, so an exclusion
    cannot outlive its crate or hide a typo.
    """
    exclude = exclude or {}
    listed = _read_members(root)
    if stray := outside(root, (PRODUCT, HARNESS)):
        raise WorkspaceError(f"member(s) outside {PRODUCT}/ and {HARNESS}/: {', '.join(stray)}")
    names = [Path(m).name for m in listed if Path(m).parent.as_posix() == PRODUCT]
    for name, reason in exclude.items():
        if name not in names:
            raise WorkspaceError(f"exclusion of {name}, which is not a {PRODUCT}/ member")
        if len(reason.strip()) < MIN_REASON:
            raise WorkspaceError(f"exclusion of {name} gives no reason")
    kept = [root / PRODUCT / n for n in names if n not in exclude]
    if not kept:
        raise WorkspaceError(f"no {PRODUCT}/ member is left to scan")
    if absent := [c.name for c in kept if not (c / "src").is_dir()]:
        raise WorkspaceError(f"member(s) with no src/ in this checkout: {', '.join(absent)}")
    return kept


def source_dirs(root: Path, exclude: Mapping[str, str] | None = None) -> list[Path]:
    """The `src` directory of each of `product_crates`."""
    return [c / "src" for c in product_crates(root, exclude)]


def plant(root: Path, crates: Mapping[str, str]) -> Path:
    """A fixture workspace at `root` for a gate's self-test: one member per
    entry, its `src/lib.rs` holding the given text."""
    for name, text in crates.items():
        src = root / PRODUCT / name / "src"
        src.mkdir(parents=True, exist_ok=True)
        (src / "lib.rs").write_text(text, encoding="utf-8", newline="")
        (src.parent / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\n', encoding="utf-8", newline="")
    listed = ", ".join(f'"{PRODUCT}/{n}"' for n in crates)
    (root / "Cargo.toml").write_text(
        f"[workspace]\nmembers = [{listed}]\n", encoding="utf-8", newline="")
    return root


def _refusals(root: Path) -> list[tuple[str, bool]]:
    """Each way the list could come out short, and whether it is refused."""

    def refused(manifest: str | None, exclude: Mapping[str, str] | None = None) -> bool:
        path = root / "Cargo.toml"
        if manifest is None:
            path.unlink()
        else:
            path.write_text(manifest, encoding="utf-8", newline="")
        try:
            product_crates(root, exclude)
        except WorkspaceError as exc:
            return bool(exc.code)
        return False

    one = '[workspace]\nmembers = ["crates/old"]\n'
    why = "a reason long enough to be read"
    return [
        ("an empty member list", refused("[workspace]\nmembers = []\n")),
        ("a manifest with no workspace", refused('[package]\nname = "x"\n')),
        ("a manifest that does not parse", refused("[workspace\n")),
        ("a workspace of tools only", refused('[workspace]\nmembers = ["tools/x"]\n')),
        ("a member in a third place",
         refused('[workspace]\nmembers = ["crates/old", "vendor/x"]\n')),
        ("a member with no src", refused(one.replace("old", "gone"))),
        ("an exclusion of a non-member", refused(one, {"typo": why})),
        ("an exclusion with no reason", refused(one, {"old": ""})),
        ("excluding every crate", refused(one, {"old": why})),
        ("a missing manifest", refused(None)),
    ]


def self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = plant(Path(tmp), {"old": "", "added": ""})
        seen = [c.name for c in product_crates(root)]
        less = [c.name for c in product_crates(root, {"old": "a reason long enough to be read"})]
        checks = [
            ("a newly added member is listed", seen == ["old", "added"]),
            ("an exclusion removes only its crate", less == ["added"]),
            *((f"{what} is refused", ok) for what, ok in _refusals(root)),
        ]
    for what, ok in checks:
        print(f"  {'ok  ' if ok else 'FAIL'} {what}")
    bad = sum(not ok for _, ok in checks)
    print(f"workspace --self-test: {'FAIL' if bad else 'PASS'}")
    return 1 if bad else 0


def _exclusion(text: str) -> tuple[str, str]:
    name, _, reason = text.partition("=")
    return name, reason


def main() -> int:
    ap = argparse.ArgumentParser(description="List the product crates of the workspace.")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("command", nargs="?", choices=["list"])
    ap.add_argument("--names", action="store_true")
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--exclude", type=_exclusion, action="append", default=[])
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if args.command is None:
        ap.error("nothing to do")
    # Read by bash, where a carriage return would become part of the path.
    with contextlib.suppress(AttributeError):
        sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    for crate in product_crates(args.root, dict(args.exclude)):
        print(crate.name if args.names else (crate / "src").as_posix())
    return 0


if __name__ == "__main__":
    sys.exit(main())

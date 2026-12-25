"""The workspace's member crates, for gates that must not miss one."""

import tomllib
from pathlib import Path


def members(root: Path) -> list[str]:
    """`[workspace] members` of `root/Cargo.toml`, as written (no globs here)."""
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    return tomllib.loads(text).get("workspace", {}).get("members", [])


def outside(root: Path, parents: tuple[str, ...]) -> list[str]:
    """Members a gate scanning `<parent>/<crate>/` for each of `parents` cannot see."""
    return [m for m in members(root) if Path(m).parent.as_posix() not in parents]

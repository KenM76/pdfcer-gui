#!/usr/bin/env python3
"""check-core-reexports.py — no source names an engine module through pdfcer-core's re-exports.

The engine split `pdfcer-core` into feature crates and left each moved module
re-exported at its old `pdfcer_core::<name>` path. This shell names the owning
crate instead (`pdfcer_forms::forms`, not `pdfcer_core::forms`), so each GUI
crate depends only on the engine crates it uses and the engine can delete the
re-exports.

The re-export list is read from `crates/pdfcer-core/src/lib.rs` AT THE REVISION
`Cargo.lock` PINS (never the engine's working tree, which moves on its own):
every `pub use pdfcer_<crate>…;` statement, aliases and brace groups included.
Every `.rs` file of every workspace member is scanned, comments included, for
`pdfcer_core::<name>` where `<name>` is one of them, either directly or as a
top-level entry of a `pdfcer_core::{…}` group.

The engine has since removed every re-export (reply G356); a `lib.rs` with
no `pub use pdfcer_` text and its `pub mod` facades intact passes, because
the compiler now refuses any such use.

It also refuses every path listed in `core-facades-going.txt`: the
`pdfcer_core::vector`, `::pageops` and `::formclip` facades, the
`pdfcer_core::edit` re-exports of other crates' items that the engine deletes
(note X166), and any other path the engine has announced as going. A source
path that equals or extends a listed path fails, brace groups expanded, with
the replacement the list names. This half needs no engine clone.

Usage: check-core-reexports.py [--root DIR] [--self-test]
Exit 0 clean, 1 a use found (listed), 2 skipped (no engine clone or no pin).
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys
import tempfile

# The report carries non-ASCII marks; a cp1252 console would raise on them.
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE))
import engine_path  # noqa: E402
from workspace import members  # noqa: E402

_PUB_USE = re.compile(r"pub\s+use\s+(pdfcer_\w+)\s*(.*?);", re.S)
_HEAD = re.compile(r"pdfcer_core\s*::\s*(\{|\w+)")


def pinned(root: pathlib.Path) -> str | None:
    """The engine commit `Cargo.lock` pins, from the source URL's fragment."""
    lock = root / "Cargo.lock"
    if not lock.is_file():
        return None
    for line in lock.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith('source = "git+file:') and "#" in line:
            return line.rsplit("#", 1)[1].rstrip('"')
    return None


def _split_top(body: str) -> list[str]:
    """`a, b::{c, d}, e as f` → its top-level comma-separated entries."""
    out, depth, cur = [], 0, []
    for ch in body:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    tail = "".join(cur).strip()
    if tail:
        out.append(tail)
    return out


def reexports(lib_rs: str) -> dict[str, str]:
    """`{name at pdfcer_core::, owning path}` for every `pub use pdfcer_…;`."""
    text = re.sub(r"//[^\n]*", "", lib_rs)
    found: dict[str, str] = {}
    for m in _PUB_USE.finditer(text):
        krate, rest = m.group(1), " ".join(m.group(2).split())
        alias = re.fullmatch(r"as\s+(\w+)", rest)
        if alias:
            found[alias.group(1)] = krate
            continue
        if not rest.startswith("::"):
            continue
        rest = rest[2:].strip()
        if rest.startswith("{") and rest.endswith("}"):
            entries = _split_top(rest[1:-1])
        else:
            entries = [rest]
        for e in entries:
            a = re.fullmatch(r"([\w:]+?)\s+as\s+(\w+)", e)
            if a:
                found[a.group(2)] = f"{krate}::{a.group(1)}"
            elif re.fullmatch(r"[\w:]+", e):
                found[e.rsplit("::", 1)[-1]] = f"{krate}::{e}"
    return found


def engine_lib(repo: pathlib.Path, rev: str) -> str | None:
    proc = subprocess.run(
        ["git", "-C", str(repo), "show", f"{rev}:crates/{engine_path.crate_name()}/src/lib.rs"],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    return proc.stdout if proc.returncode == 0 else None


def uses(text: str, names: set[str]) -> list[tuple[int, str]]:
    """`(line, name)` for each re-export named through `pdfcer_core::`."""
    hits = []
    for m in _HEAD.finditer(text):
        line = text.count("\n", 0, m.start()) + 1
        if m.group(1) != "{":
            if m.group(1) in names:
                hits.append((line, m.group(1)))
            continue
        depth, i = 1, m.end()
        while i < len(text) and depth:
            depth += {"{": 1, "}": -1}.get(text[i], 0)
            i += 1
        for e in _split_top(text[m.end():i - 1]):
            head = re.match(r"\w+", e)
            if head and head.group(0) in names:
                hits.append((line, head.group(0)))
    return hits


def removed(lib: str) -> bool:
    """The engine deleted every re-export: no `pub use pdfcer_` text at all,
    while the `pub mod` facades that remain are still there to be read."""
    return "pub use pdfcer_" not in lib and "pub mod " in lib


def scan(root: pathlib.Path, names: set[str]) -> list[str]:
    out = []
    for member in members(root):
        for f in sorted((root / member).rglob("*.rs")):
            text = f.read_text(encoding="utf-8", errors="replace")
            for line, name in uses(text, names):
                out.append(f"{f.relative_to(root).as_posix()}:{line}: pdfcer_core::{name}")
    return out


GOING = HERE / "core-facades-going.txt"
_WORD = re.compile(r"\s*(\w+|\*)")
_SEP = re.compile(r"\s*::\s*")
_OPEN = re.compile(r"\s*\{")
_ROOT = re.compile(r"(?<![\w:])(pdfcer_\w+)")


def going(text: str) -> dict[tuple[str, ...], str]:
    """`{old path segments: replacement}` from the list's `old -> new` lines."""
    out = {}
    for line in text.splitlines():
        if "->" not in line or line.lstrip().startswith("#"):
            continue
        old, new = (p.strip().strip("`") for p in line.split("->", 1))
        segs = tuple(old.split("::"))
        out[segs[:-1] if segs[-1] == "*" else segs] = new
    return out


def _tree(s: str, i: int) -> tuple[list[list[str]], int]:
    """Flat paths of the path tree at `s[i:]` (`a::b::{c, d::{e}}`)."""
    g = _OPEN.match(s, i)
    if g:
        return _group(s, g.end())
    m = _WORD.match(s, i)
    if not m:
        return [], i
    segs, i = [m.group(1)], m.end()
    while True:
        sep = _SEP.match(s, i)
        if not sep:
            return [segs], i
        g = _OPEN.match(s, sep.end())
        if g:
            subs, i = _group(s, g.end())
            return [segs + sub for sub in subs] or [segs], i
        m = _WORD.match(s, sep.end())
        if not m:
            return [segs], i
        segs.append(m.group(1))
        i = m.end()


def _group(s: str, i: int) -> tuple[list[list[str]], int]:
    out: list[list[str]] = []
    while True:
        subs, i = _tree(s, i)
        out += [p[:-1] if p and p[-1] == "self" else p for p in subs]
        alias = re.compile(r"\s+as\s+\w+").match(s, i)
        i = alias.end() if alias else i
        comma = re.compile(r"\s*,").match(s, i)
        if comma:
            i = comma.end()
            continue
        close = re.compile(r"\s*\}").match(s, i)
        return out, close.end() if close else i


def facade_uses(text: str, gone: dict[tuple[str, ...], str]) -> list[tuple[int, str, str]]:
    """`(line, path, replacement)` for each source path on or under a going path."""
    roots = {k[0] for k in gone}
    hits = []
    for m in _ROOT.finditer(text):
        if m.group(1) not in roots:
            continue
        paths, _ = _tree(text, m.start())
        line = text.count("\n", 0, m.start()) + 1
        for p in paths:
            for n in range(len(p), 1, -1):
                if tuple(p[:n]) in gone:
                    hits.append((line, "::".join(p), gone[tuple(p[:n])]))
                    break
    return hits


def facade_scan(root: pathlib.Path, gone: dict[tuple[str, ...], str]) -> list[str]:
    out = []
    for member in members(root):
        for f in sorted((root / member).rglob("*.rs")):
            text = f.read_text(encoding="utf-8", errors="replace")
            for line, path, new in facade_uses(text, gone):
                out.append(f"{f.relative_to(root).as_posix()}:{line}: {path} -> use {new}")
    return out


def facade_self_test() -> str | None:
    """None when the list parser and path expander see planted uses; else why not."""
    gone = going("# c\npdfcer_core::vector::* -> pdfcer_vector::*\n"
                 "| `pdfcer_core::edit::PageBox` | `pdfcer_pageops::page_box::PageBox` |\n"
                 "pdfcer_core::edit::PageBox -> pdfcer_pageops::page_box::PageBox\n")
    if set(gone) != {("pdfcer_core", "vector"), ("pdfcer_core", "edit", "PageBox")}:
        return f"list parsed as {gone}"
    clean = ("use pdfcer_core::edit::{EditSession, PageBoxChange, region::x};\n"
             "use pdfcer_vector::hit;\nfn f() { my::pdfcer_core::vector::x(); }\n")
    if facade_uses(clean, gone):
        return f"a clean text was flagged: {facade_uses(clean, gone)}"
    bad = ("use pdfcer_core::edit::{\n    EditSession,\n    PageBox as B,\n};\n"
           "use pdfcer_core::{edit::{self, PageBox}, vector::geometry::{Vec2}};\n"
           "// see `pdfcer_core::vector`\nlet b = pdfcer_core :: edit :: PageBox::Media;\n")
    got = [(ln, p) for ln, p, _ in facade_uses(bad, gone)]
    want = [(1, "pdfcer_core::edit::PageBox"), (5, "pdfcer_core::edit::PageBox"),
            (5, "pdfcer_core::vector::geometry::Vec2"), (6, "pdfcer_core::vector"),
            (7, "pdfcer_core::edit::PageBox::Media")]
    return None if got == want else f"planted uses read as {got}"


def self_test() -> int:
    lib = (
        "pub use pdfcer_annot::annot;\npub use pdfcer_attach as attachments;\n"
        "// pub use pdfcer_gone::commented;\n"
        "pub use pdfcer_model::{\n    object, page_tree,\n};\npub mod edit;\n"
    )
    if not removed("pub mod edit;\n") or removed(lib) or removed(""):
        print("FAIL self-test: removal read wrong")
        return 1
    names = reexports(lib)
    want = {"annot": "pdfcer_annot::annot", "attachments": "pdfcer_attach",
            "object": "pdfcer_model::object", "page_tree": "pdfcer_model::page_tree"}
    if names != want:
        print(f"FAIL self-test: parsed {names}")
        return 1
    with tempfile.TemporaryDirectory() as d:
        root = pathlib.Path(d)
        (root / "Cargo.toml").write_text('[workspace]\nmembers = ["a"]\n', encoding="utf-8")
        src = root / "a" / "src"
        src.mkdir(parents=True)
        (src / "lib.rs").write_text(
            "use pdfcer_core::edit::EditSession;\nuse pdfcer_model::object::ObjId;\n", encoding="utf-8")
        if scan(root, set(names)):
            print("FAIL self-test: a clean tree was flagged")
            return 1
        (src / "bad.rs").write_text(
            "use pdfcer_core::{edit::X,\n    object::ObjId};\nfn f() { pdfcer_core::annot::y(); }\n",
            encoding="utf-8")
        hits = scan(root, set(names))
        if [h.split(": ", 1)[1] for h in hits] != ["pdfcer_core::object", "pdfcer_core::annot"]:
            print(f"FAIL self-test: planted uses read as {hits}")
            return 1
    why = facade_self_test()
    if why:
        print(f"FAIL self-test: facades: {why}")
        return 1
    print("PASS self-test: parser and scanner see planted uses, pass a clean tree")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", type=pathlib.Path, default=HERE.parent.parent)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    root = args.root.resolve()
    if not GOING.is_file():
        print(f"FAIL: {GOING.name} is missing; the facade half went blind")
        return 1
    gone = going(GOING.read_text(encoding="utf-8"))
    hits = facade_scan(root, gone)
    if hits:
        print(f"FAIL: {len(hits)} use(s) of engine paths that are going:")
        print("\n".join(hits))
        return 1
    print(f"PASS: 0 uses of {len(gone)} going engine paths ({GOING.name})")
    rev = pinned(root)
    repo = engine_path.locate(root)
    if not rev or not repo or not repo.is_dir():
        print(f"SKIP: no engine pin ({rev}) or clone ({repo})")
        return 2
    lib = engine_lib(repo, rev)
    if lib is None:
        print(f"FAIL: cannot read pdfcer-core's lib.rs at {rev[:8]} in {repo}")
        return 1
    names = reexports(lib)
    if not names and removed(lib):
        print(f"PASS: pdfcer-core at {rev[:8]} re-exports no engine crate (G356); "
              "a use of a moved path is a compile error now")
        return 0
    if not names:
        print(f"FAIL: no `pub use pdfcer_` re-exports parsed at {rev[:8]}; the parser went blind")
        return 1
    hits = scan(root, set(names))
    if hits:
        print(f"FAIL: {len(hits)} use(s) of pdfcer-core re-exports; name the owning crate:")
        print("\n".join(hits))
        return 1
    print(f"PASS: 0 uses of {len(names)} pdfcer-core re-exports at {rev[:8]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

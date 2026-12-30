#!/usr/bin/env python3
"""verb-coverage.py — which of `EditSession`'s verbs this shell actually calls.

WHY THIS EXISTS
===============

On 2026-08-28 the operator asked a question this project could not answer from
its own documents:

    "confirm that you have built every editable surface into the GUI that has
     been implemented in pdfcer"

`FEATURES.md` describes what the GUI does. `NO_SURFACE.md` lists tunables with
no control. Neither is keyed on the ENGINE's verb list, so neither could answer
*"is there a verb pdfcer-core implements that nothing here calls?"* — and the
answer turned out to be yes, repeatedly, including for capabilities the engine
had shipped IN ANSWER TO THIS SHELL'S OWN REQUESTS and this shell had then not
consumed.

★★★ The failure mode this closes is specific and this project has now recorded
**seven** instances of it: a blocker written into a doc comment or a backlog
row, true on the day it was written, false within days, and re-read by nobody.
A blocker's reason is prose, and no test can check prose. This is the
instrument that makes the question mechanical instead.

WHAT IT MEASURES, AND WHAT THAT MEASUREMENT IS WORTH
====================================================

For every `pub fn` declared inside an `impl EditSession` block, or inside an
inherent impl of a handle type an `EditSession` method returns (`Name<'_>`), in
any engine crate's source at the locked revision, whether the identifier appears anywhere in
any `crates/pdfcer-gui*/src`.

★★ It is a **grep**, and its limits are worth stating plainly because a number
from a tool reads as authoritative:

  - A hit means the NAME appears, not that a reachable operator route calls it.
    A call site behind a condition nothing sets is a hit here and dead in the
    running program. `tools/ui-verify` is the instrument for that question and
    this one cannot answer it.
  - A miss is stronger: no occurrence of the identifier means nothing here
    calls it, full stop. **The miss list is the useful output.**
  - A miss is not automatically a gap. Roughly a third of the misses are
    builder methods on other types that happen to sit in the same file, or
    `*_with` variants of a verb this shell calls in its plain form. The
    register at `EDITABLE_SURFACES.md` carries a hand-written reason per miss;
    this tool produces the list that register must account for.

★★★ IT MEASURES THE LOCKED REVISION, NOT THE ENGINE'S WORKING TREE
==================================================================

The first cut read `D:/Dev/pdfcer/crates/pdfcer-core/src/edit.rs` off disk, and on
2026-08-29 it reported `move_outline_item` and `set_outline_open` as gaps. They
are not gaps. They were **uncommitted work in the engine session's worktree** —
that project runs in parallel and edits its own tree continuously — and the
revision this shell links is whatever `Cargo.lock` pins.

⇒ **A verb in the worktree and not in the lock is not callable**, and a register
that listed it would send the next session to write a call that does not
compile. Worse, it would look like a capability we were behind on.

So the scan reads the locked revision through git (`git grep` finds every file
holding an `impl EditSession`, wherever the engine has moved them; `git
cat-file --batch` reads them), and it reports the difference rather than hiding it: verbs the worktree has and the
lock does not are printed under COMING, so the two facts stay separate —
*"nothing here calls it"* and *"we could not call it if we wanted to."*

USAGE
=====

    python tools/verb-coverage.py                 # the miss list, one per line
    python tools/verb-coverage.py --all           # every verb with its count
    python tools/verb-coverage.py --markdown      # a table for the register

Exit code is 0 always: this is an instrument, not a gate. Making it a gate
would require a checked-in allow-list of "misses that are fine", which is
another prose blocker list, which is the thing it exists to replace.
"""

from __future__ import annotations

import argparse
import collections
import pathlib
import re
import subprocess
import sys

# The report carries non-ASCII marks; a cp1252 console would raise on them.
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

# ★★★ DERIVED, NOT ASSUMED — see `tools/engine_path.py`.
#
# This was a hard-coded literal until 2026-09-03, when the project's rename
# pointed it at a directory the engine had not created yet and this instrument
# went silently blind. `engine_path.locate` reads the git URL out of the
# manifest Cargo actually builds from, so it follows the temporary
# `package = ...` shim and will follow the engine's rename without anybody
# remembering that this line exists.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import engine_path  # noqa: E402

ENGINE_REPO = engine_path.locate() or pathlib.Path("D:/Dev/pdfcer")
# Where the verbs live is discovered, never named: they moved from one
# `edit.rs` into per-handle submodules, and a hard-coded file scored 0 verbs.
IMPL_GREP = r"^impl(<[^>]*>)? +EditSession"
LOCK = pathlib.Path("Cargo.lock")
# Every GUI crate, by glob: an omitted root never announces itself — the scan simply finds
# nothing there and the verb scores zero, which reads as "not surfaced yet".
GUI_ROOTS = sorted(pathlib.Path("crates").glob("pdfcer-gui*/src"))


def locked_revision() -> str | None:
    """The `pdfcer-core` commit this workspace's `Cargo.lock` pins.

    The lock names it in the source URL's fragment:

        source = "git+file:///D:/Dev/pdfcer?branch=main#97d445f85f…"

    Read from the lock rather than from `cargo metadata`, which is a process
    spawn and a JSON parse for one hex string that is right there.
    """
    if not LOCK.exists():
        return None
    for line in LOCK.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith('source = "git+file:') and "#" in line:
            return line.rsplit("#", 1)[1].rstrip('"')
    return None


def _git(*args: str, stdin: bytes | None = None) -> bytes:
    return subprocess.run(
        ["git", "-C", str(ENGINE_REPO), *args], input=stdin,
        capture_output=True, check=True,
    ).stdout


def grep_files(rev: str | None, pattern: str) -> list[str]:
    """Engine source files under `crates/` whose lines match the ERE `pattern`,
    at `rev` (or the working tree when `rev` is None), as `git grep -l` names them."""
    spec = [rev] if rev else []
    try:
        out = _git("grep", "-l", "-E", pattern, *spec, "--", "crates/")
    except subprocess.CalledProcessError as e:
        if e.returncode == 1:  # git grep: no match
            return []
        raise
    return out.decode("utf-8", errors="replace").split()


def engine_sources(rev: str | None, pattern: str = IMPL_GREP) -> list[str]:
    """The text of every `grep_files(rev, pattern)` entry, in one git spawn."""
    names = grep_files(rev, pattern)
    if not rev:
        return [(ENGINE_REPO / n).read_text(encoding="utf-8", errors="replace") for n in names]
    raw = _git("cat-file", "--batch", stdin="".join(n + "\n" for n in names).encode())
    texts, pos = [], 0
    while pos < len(raw):
        eol = raw.index(b"\n", pos)
        size = int(raw[pos:eol].split()[2])
        texts.append(raw[eol + 1:eol + 1 + size].decode("utf-8", errors="replace"))
        pos = eol + 1 + size + 1
    return texts


def engine_source(rev: str | None) -> tuple[list[str], str]:
    """The verbs as of `rev`, and where they came from.

    Falls back to the working tree when there is no revision or git will not
    answer, and says so: that fallback is what this function exists to avoid.
    """
    if rev:
        try:
            return all_verbs(rev), f"lock {rev[:7]}"
        except (OSError, subprocess.CalledProcessError, ValueError, IndexError):
            pass
    return all_verbs(None), "WORKTREE"


# A handle accessor: an `EditSession` method returning a borrowed view type,
# `fn outline_mut(&mut self) -> OutlineItemsMut<'_>`. Most verbs are methods of
# those handle types (`session.outline_mut().move_outline_item(..)`), declared
# in the engine's feature crates, so the verb list is the inherent methods plus
# every handle type's.
HANDLE_RETURN = re.compile(r"->\s*([A-Z][A-Za-z0-9_]*)<'_")


def handle_types(texts: list[str]) -> set[str]:
    """The types `impl EditSession`'s `pub fn`s hand out as `Name<'_ ..>`."""
    out: set[str] = set()
    for text in texts:
        lines = text.splitlines()
        current = None
        for i, line in enumerate(lines):
            m = IMPL.match(line)
            if m:
                current = m.group(1)
            elif current == "EditSession" and METHOD.match(line):
                sig = " ".join(lines[i:i + 8]).split("{")[0]
                r = HANDLE_RETURN.search(sig)
                if r:
                    out.add(r.group(1))
    return out


def self_type(line: str) -> str | None:
    """The last path segment of an inherent `impl` header's self type when it
    carries a lifetime; None otherwise and for a trait impl (`impl X for Y`)."""
    rest = line[4:]
    if rest.startswith("<"):
        depth = 0
        for i, ch in enumerate(rest):
            depth += (ch == "<") - (ch == ">")
            if depth == 0:
                rest = rest[i + 1:]
                break
    if " for " in rest:
        return None
    # A handle borrows the session, so its self type carries a lifetime; this
    # keeps out a same-named owned type elsewhere (`pdfcer_preflight`'s
    # `Preflight` profile builder is not the `Preflight<'_>` handle).
    m = re.match(r"\s*([A-Za-z0-9_:]+)<'", rest)
    return m.group(1).split("::")[-1] if m else None


def methods_of(texts: list[str], types: set[str]) -> set[str]:
    """Every one-indent `pub fn` inside an inherent impl of one of `types`."""
    out: set[str] = set()
    for text in texts:
        inside = False
        for line in text.splitlines():
            if line.startswith("impl"):
                inside = self_type(line) in types
            elif line.startswith("}"):
                inside = False
            elif inside and (m := METHOD.match(line)):
                out.add(m.group(1))
    return out


def all_verbs(rev: str | None) -> list[str]:
    """`EditSession`'s inherent `pub fn`s and its handle types', at `rev`."""
    texts = engine_sources(rev)
    verbs = {v for t in texts for v in engine_verbs_from(t)}
    types = handle_types(texts)
    if types:
        pattern = r"^impl.*[ :](" + "|".join(sorted(types)) + ")<"
        verbs |= methods_of(engine_sources(rev, pattern), types)
    return sorted(verbs)

IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+([A-Za-z0-9_]+)")
# Four-space indent only: a `pub fn` nested deeper is inside a nested item or a
# test module, and `EditSession`'s own verbs are all at one level.
METHOD = re.compile(r"^    pub (?:const )?(?:unsafe )?fn ([a-z0-9_]+)")


def engine_verbs_from(text: str) -> list[str]:
    """Every `pub fn` declared at one indent inside an `impl EditSession`.

    The scan is a state machine over `impl` headers rather than a parse: the
    file is 34,000 lines and holds dozens of impls, so "every `pub fn` in the
    file" — which is what the first cut of this measurement did — sweeps in
    `MarkupNote::new`, `NewTextField::with_value` and forty other builders and
    reports them as uncalled engine verbs.
    """
    current = None
    out: list[str] = []
    for line in text.splitlines():
        m = IMPL.match(line)
        if m:
            current = m.group(1)
            continue
        if current != "EditSession":
            continue
        m = METHOD.match(line)
        if m:
            out.append(m.group(1))
    return sorted(set(out))


# A `//` line comment, to end of line, and a `/* */` block comment.
#
# ⚠ Deliberately naive about `//` inside a string literal — a URL in a `&str`
# swallows the rest of that line. **That direction of error is the safe one:**
# swallowing code can only make a verb look UNCALLED, which turns this gate red
# and sends someone to look. The opposite error — counting prose as a call — is
# the one that hides a capability for days, and it is what this function was
# changed to stop.
LINE_COMMENT = re.compile(r"//[^\n]*")
BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.S)


def strip_comments(text: str) -> str:
    """Blank out comments, preserving length and line structure.

    Each comment becomes the same number of spaces rather than being deleted,
    so the regex that runs next cannot accidentally join two identifiers that
    sat on either side of one.
    """
    text = BLOCK_COMMENT.sub(lambda m: " " * len(m.group(0)), text)
    return LINE_COMMENT.sub(lambda m: " " * len(m.group(0)), text)


CALL = re.compile(r"(?<![A-Za-z0-9_])([A-Za-z0-9_]+)\s*\(")


def gui_hits(names: list[str], roots: list[pathlib.Path]) -> dict[str, int]:
    """How many times each verb is CALLED across the shell's sources.

    One pass over the tree holding every file in memory once, rather than a
    grep per name: 177 names over ~400 files is 70,000 file reads the naive
    way, which took long enough that the first version of this script was
    unusable on Windows.

    ## ★★★ Why this is no longer "the name appears anywhere" — 2026-09-05

    It was, and on 2026-09-05 the new `tools/gates/check-engine-api-drift.py`
    caught what that cost. `pdfcer-core` had shipped **`pdfcer_core::sign`** —
    101 public items, an entire digital-signing subsystem, written in answer to
    *this shell's own* 2026-09-03 request. This gate scored `EditSession::sign`
    **consumed**, because the word `sign` occurs 42 times under
    `crates/pdfcer-gui/src` and the first two are in `app/actions/bookmarks.rs`,
    in a doc table about **the arithmetic sign of `/Count`**.

    ⇒ A capability the operator asked for was discharged by a comment about
    positive and negative numbers.

    This is the shape the project keeps meeting: **a proxy condition that
    survives one correction.** Name-appears-anywhere was chosen because it is
    cheap and it *reads* like "does the shell know this verb exists". What it
    measures is "does this English word occur", so every verb whose name is
    also an ordinary word — `sign`, `merge`, `split`, `count`, `set`, `move`,
    `insert`, `close`, `open` — was permanently and silently exempt.

    ## What counts as a hit now

    The name must be **call-shaped**: followed by `(`, with no identifier
    character before it. That admits `session.sign(`, `EditSession::sign(` and
    a bare `sign(`; it rejects the word `sign` in a sentence.

    And comments are blanked first, so a doc comment that *mentions*
    `session.sign(…)` while describing work not yet done cannot discharge the
    verb either. Both filters are needed and neither subsumes the other: the
    first kills prose, the second kills aspirational examples, and this project
    has been fooled by both.

    ⚠ A hit remains WEAK evidence. A name being called somewhere is not a live
    route to the operator — that is `ui-verify`'s question, not this gate's.
    All this measurement now refuses to do is call prose a call.
    """
    blobs = [
        strip_comments(p.read_text(encoding="utf-8", errors="replace"))
        for root in roots
        if root.is_dir()
        for p in root.rglob("*.rs")
    ]
    # One pass per file: every whole identifier directly followed by `(`.
    # `(?<![A-Za-z0-9_])` anchors the start, so a capture is a complete
    # identifier and `set` never scores from `set_x(`.
    calls = collections.Counter(
        m for b in blobs for m in CALL.findall(b)
    )
    return {name: calls[name] for name in names}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--all", action="store_true", help="every verb, with counts")
    ap.add_argument("--markdown", action="store_true", help="a table for the register")
    args = ap.parse_args()

    if not (ENGINE_REPO / "crates").is_dir():
        # * EXIT NON-ZERO. This printed to stderr and carried on until
        # 2026-09-03, which let `check-verb-coverage.sh` report
        # "PASS: all 0 uncalled verb(s)" having read nothing at all.
        print(
            f"verb-coverage: FAIL - engine not found at "
            f"{ENGINE_REPO / 'crates'}. Nothing was examined, so this exits "
            f"non-zero rather than reporting an empty miss list - a check that "
            f"cannot fail is not evidence.",
            file=sys.stderr,
        )
        return 2
    rev = locked_revision()
    verbs, origin = engine_source(rev)
    if not verbs:
        print(
            f"verb-coverage: FAIL - 0 EditSession verbs found ({origin}). "
            f"The engine moved "
            f"them somewhere this scan does not look; nothing was measured.",
            file=sys.stderr,
        )
        return 1
    counts = gui_hits(verbs, GUI_ROOTS)
    missing = [v for v in verbs if counts[v] == 0]

    # ★ What the engine's worktree has that the lock does not. Reported
    # separately and never mixed into the miss list: those verbs cannot be
    # called from this workspace at all until `cargo update` moves the pin.
    coming: list[str] = []
    if origin != "WORKTREE":
        live = set(all_verbs(None))
        coming = sorted(live - set(verbs))

    if args.markdown:
        print(f"| verb | occurrences in `crates/pdfcer-gui/src` |")
        print("|---|---|")
        for v in verbs:
            print(f"| `{v}` | {counts[v]} |")
    elif args.all:
        for v in verbs:
            print(f"{counts[v]:5d}  {v}")
    else:
        for v in missing:
            print(v)

    if coming:
        print(
            f"\nCOMING ({len(coming)}): in the engine's WORKING TREE and not in the "
            f"locked revision, so not callable from here yet — "
            + ", ".join(coming),
            file=sys.stderr,
        )
    if origin == "WORKTREE":
        print(
            "\n⚠ read the engine's WORKING TREE, not the locked revision. The engine "
            "session edits that tree continuously, so this list may name verbs this "
            "workspace cannot call.",
            file=sys.stderr,
        )
    print(
        f"\n{len(verbs)} EditSession verbs ({origin}), {len(verbs) - len(missing)} named "
        f"somewhere in the shell, {len(missing)} named nowhere.",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

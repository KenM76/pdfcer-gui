"""Production CODE lines of a Rust source, shared by the crate-size gates.

A line counts when it holds a character outside every comment and outside every
test item. A test item is what a `#[cfg(test)]` at the start of a code line
annotates, and nothing more: the next item, brace-matched to its end (see
`test_item_spans`). A `#![cfg(test)]` at file level makes the whole file a test
item. A test helper above production code therefore hides none of it. Comment lines (`//`,
`///`, `//!`, `/* */` at any nesting depth) and blank lines never count, so
trimming comments buys no room. String, raw-string and char literals are read
as code, so a `"//"` or `"/*"` inside one opens nothing.
"""

import re

# The next token that changes lexer state. Raw strings first: `r"…"` would
# otherwise read as an identifier followed by a plain string.
_TOKEN = re.compile(
    r"""(?P<line>//)
    |(?P<block>/\*)
    |(?P<raw>(?<![A-Za-z0-9_])b?r(?P<hashes>\#*)")
    |(?P<str>")
    |(?P<chr>'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|[^\n])|[^\\'\n])')
    """,
    re.X,
)
_STR_END = re.compile(r'(?:\\.|[^"\\])*"', re.S)


def code_mask(text: str, literals: bool = False) -> str:
    """`text` with every comment character replaced by a space, newlines kept.
    With `literals`, the insides of string and char literals are blanked too,
    so a `{` or `;` in a format string cannot move a brace match."""
    out = []
    pos, n = 0, len(text)
    while pos < n:
        m = _TOKEN.search(text, pos)
        if m is None:
            out.append(text[pos:])
            break
        out.append(text[pos : m.start()])
        if m.group("line"):
            end = text.find("\n", m.start())
            end = n if end < 0 else end
            out.append(" " * (end - m.start()))
            pos = end
        elif m.group("block"):
            end = _block_end(text, m.start())
            out.append(re.sub(r"[^\n]", " ", text[m.start() : end]))
            pos = end
        elif m.group("raw") is not None:
            close = '"' + m.group("hashes")
            end = text.find(close, m.end())
            end = n if end < 0 else end + len(close)
            out.append(_literal(text, m.start(), m.end(), end - len(close), end, literals))
            pos = end
        elif m.group("str"):
            s = _STR_END.match(text, m.end())
            end = n if s is None else s.end()
            out.append(_literal(text, m.start(), m.end(), end - 1, end, literals))
            pos = end
        else:
            out.append(_literal(text, m.start(), m.start() + 1, m.end() - 1, m.end(), literals))
            pos = m.end()
    return "".join(out)


def _literal(text: str, start: int, open_end: int, close: int, end: int, blank: bool) -> str:
    """The literal `text[start:end]`, its interior `[open_end:close]` blanked
    (newlines kept) when `blank`."""
    if not blank or close < open_end:
        return text[start:end]
    inner = re.sub(r"[^\n]", " ", text[open_end:close])
    return text[start:open_end] + inner + text[close:end]


def _block_end(text: str, start: int) -> int:
    """The index just past the `*/` closing the (nested) block at `start`."""
    depth, i, n = 0, start, len(text)
    while i < n:
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return n


# The start of a line declaring a function, up to its name: any same-line
# attributes, any visibility (`pub(in a::b)` included), then the qualifiers in
# any order (`default const async unsafe safe extern "abi"`), then `fn`.
FN_HEAD = (
    r"^[ \t]*(?:\#!?\[[^\]]*\]\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?"
    r'(?:(?:default|const|async|unsafe|safe|extern(?:\s*"[^"]*")?)\s+)*fn\s+(?:r\#)?'
)

_ATTR = re.compile(r"^[ \t]*#\[cfg\(test\)\]", re.M)
_INNER_ATTR = re.compile(r"^[ \t]*#!\[cfg\(test\)\]", re.M)
# An item that ends at its closing brace (or at a `;` when it has no body).
# Anything else (`use`, `const`, `static`, `type`, a statement, a field, an
# arm) ends at a `;` or `,` at its own nesting depth.
_BLOCK_ITEM = re.compile(
    r"""\s*(?:\#!?\[[^\]]*\]\s*)*
    (?:pub(?:\s*\([^)]*\))?\s+)?
    (?:(?:const|async|unsafe|default|extern(?:\s*"[^"]*")?)\s+)*
    (?:(?:fn|mod|impl|trait|struct|enum|union)\b|macro_rules!|\{)""",
    re.X,
)


def test_item_spans(text: str) -> list[tuple[int, int]]:
    """`(start, end)` offsets into `text` of every test item, in order.

    A span starts at a `#[cfg(test)]` that begins a code line and runs to the
    end of the item it annotates. Nesting counts `(`, `[` and `{` outside
    comments and literals. The item ends at a `;` at its own depth, at the
    `}` closing its body if it is a block item (`_BLOCK_ITEM`), at a `,` at
    its own depth otherwise, or just before a closer of the enclosing scope.
    When only comments and whitespace follow the last span, it runs to the end
    of the text. A `#![cfg(test)]` outside every brace spans the whole text.
    """
    masked = code_mask(text, literals=True)
    n = len(masked)
    for m in _INNER_ATTR.finditer(masked):
        if _depth_at(masked, m.start()) == 0:
            return [(0, n)]
    spans: list[tuple[int, int]] = []
    at = 0
    while True:
        m = _ATTR.search(masked, at)
        if m is None:
            break
        end = _item_end(masked, m.end(), bool(_BLOCK_ITEM.match(masked, m.end())))
        spans.append((m.start(), end))
        at = max(end, m.end())
    if spans and not masked[spans[-1][1] :].strip():
        spans[-1] = (spans[-1][0], n)
    return spans


def _depth_at(masked: str, pos: int) -> int:
    depth = 0
    for c in masked[:pos]:
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
    return depth


def _item_end(masked: str, pos: int, block: bool) -> int:
    depth = 0
    for i in range(pos, len(masked)):
        c = masked[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return i
            depth -= 1
            if depth == 0 and c == "}" and block:
                return i + 1
        elif depth == 0 and (c == ";" or (c == "," and not block)):
            return i + 1
    return len(masked)


def blank_spans(text: str, spans: list[tuple[int, int]]) -> str:
    """`text` with every character inside `spans` blanked, newlines kept."""
    out, prev = [], 0
    for start, end in spans:
        out.append(text[prev:start])
        out.append(re.sub(r"[^\n]", " ", text[start:end]))
        prev = end
    out.append(text[prev:])
    return "".join(out)


def covered_lines(text: str, spans: list[tuple[int, int]]) -> int:
    """How many lines of `text` lie wholly inside `spans`."""
    covered = 0
    starts = [0] + [i + 1 for i, c in enumerate(text) if c == "\n"]
    for k, line_start in enumerate(starts):
        line_end = starts[k + 1] - 1 if k + 1 < len(starts) else len(text)
        if any(s <= line_start and line_end <= e for s, e in spans):
            covered += 1
    return covered


def code_line_count(text: str) -> int:
    """Lines holding code outside every test item."""
    masked = blank_spans(code_mask(text), test_item_spans(text))
    return sum(1 for line in masked.split("\n") if line.strip())


def self_test() -> list[str]:
    """Each case's expected count; returns the failures."""
    cases = {
        "fn a() {}\n// c\n/// d\n//! e\n\n   \nfn b() {}\n": 2,
        "/* one\n two /* nested\n */ still\n */\nfn a() {}\n": 1,
        'let s = "// not a comment";\nlet t = "/* nor this";\n': 2,
        'let r = r#"\n/* raw\n"#;\n': 3,
        "let c = '\"'; // x\nlet q = \"a\\\"b\";\n": 2,
        "fn a<'x>(v: &'x str) {}\n/* c */\n": 1,
        "fn a() {}\n#[cfg(test)]\nmod t { fn b() {} }\n": 1,
        "// #[cfg(test)]\nfn a() {}\n": 1,
        "x(); /* trailing\n */\n": 1,
        "#[cfg(test)]\nfn h() {\n    1;\n}\nfn a() {\n}\n": 2,
        "#[cfg(test)]\nuse x::{a, b};\nfn a() {}\n": 1,
        "#[cfg(test)]\nconst N: [u8; 2] = [1, 2];\nfn a() {}\n": 1,
        "#[cfg(test)]\nfn h() { let _ = \"}\"; }\nfn a() {}\n": 1,
        "struct S {\n    #[cfg(test)]\n    f: u8,\n    g: u8,\n}\n": 3,
        "#![cfg(test)]\nfn a() {}\nfn b() {}\n": 0,
        "#[cfg(test)]\nmod t;\nfn a() {}\n": 1,
    }
    bad = []
    for src, want in cases.items():
        got = code_line_count(src)
        if got != want:
            bad.append(f"{src!r}: wanted {want}, counted {got}")
    return bad

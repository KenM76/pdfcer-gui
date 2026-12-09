"""Production CODE lines of a Rust source, shared by the crate-size gates.

A line counts when it holds a character outside every comment, and the count
stops at the first `#[cfg(test)]` that is itself code. Comment lines (`//`,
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


def code_mask(text: str) -> str:
    """`text` with every comment character replaced by a space, newlines kept."""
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
            out.append(text[m.start() : end])
            pos = end
        elif m.group("str"):
            s = _STR_END.match(text, m.end())
            end = n if s is None else s.end()
            out.append(text[m.start() : end])
            pos = end
        else:
            out.append(m.group(0))
            pos = m.end()
    return "".join(out)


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


def code_line_count(text: str) -> int:
    """Lines holding code, up to the first `#[cfg(test)]` line."""
    count = 0
    for line in code_mask(text).split("\n"):
        stripped = line.strip()
        if stripped.startswith("#[cfg(test)]"):
            break
        if stripped:
            count += 1
    return count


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
    }
    bad = []
    for src, want in cases.items():
        got = code_line_count(src)
        if got != want:
            bad.append(f"{src!r}: wanted {want}, counted {got}")
    return bad

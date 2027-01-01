"""Author `layer-config-stream.pdf` - one page, one layer, and a layer
configuration (`/OCProperties /D`) stored as a stream instead of a dictionary.

    python fixtures/layer-config-stream.PROVENANCE.py

Deterministic: no timestamps, no randomness, no producer string.

Driven by `tools/ui-verify-navigation/src/checks/layer_refused.rs` and read by
the tests in `crates/pdfcer-gui-layers/src/actions.rs`.

    page 0  /MediaBox [0 0 400 300]
            a 2 pt black square on the layer "Drawing"

Writing a layer into `/D` would replace the stream, so every layer edit on
this file is refused.
"""

import io
import os

NL = b"\n"
BODY = b"/OC /L1 BDC 2 w 100 100 150 100 re S EMC" + NL


def stream(dictionary, body):
    return (
        b"<< " + dictionary + b" /Length " + str(len(body)).encode() + b" >>" + NL
        + b"stream" + NL + body + b"endstream"
    )


OBJECTS = [
    b"<< /Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [5 0 R] /D 6 0 R >> >>",
    b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 300] /Contents 4 0 R"
    b" /Resources << /Properties << /L1 5 0 R >> >> >>",
    stream(b"", BODY),
    b"<< /Type /OCG /Name (Drawing) >>",
    stream(b"/Order [5 0 R] /BaseState /ON", b"configuration" + NL),
]

buf = io.BytesIO()
buf.write(b"%PDF-1.7" + NL + b"%\xe2\xe3\xcf\xd3" + NL)
offsets = []
for n, body in enumerate(OBJECTS, start=1):
    offsets.append(buf.tell())
    buf.write(str(n).encode() + b" 0 obj" + NL + body + NL + b"endobj" + NL)
startxref = buf.tell()
size = str(len(OBJECTS) + 1).encode()
buf.write(b"xref" + NL + b"0 " + size + NL + b"0000000000 65535 f " + NL)
for off in offsets:
    buf.write(str(off).zfill(10).encode() + b" 00000 n " + NL)
buf.write(b"trailer" + NL + b"<< /Size " + size + b" /Root 1 0 R >>" + NL)
buf.write(b"startxref" + NL + str(startxref).encode() + NL + b"%%EOF" + NL)

target = os.path.join(os.path.dirname(os.path.abspath(__file__)), "layer-config-stream.pdf")
with open(target, "wb") as out:
    out.write(buf.getvalue())
print(target, len(buf.getvalue()))

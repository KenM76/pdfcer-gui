# -*- coding: utf-8 -*-
"""Build `fixtures/page-number-xfa.pdf`: a dynamic XFA form whose page area
`Page` carries a page-number box, laid over three pages.

The page area is 4in by 2.5in with a 1.5in content area; the body is three
1.2in subforms, so each takes a page of its own and `Page` is laid three
times. The box `pageNumber` (template path 0.0.0.1, under the page area 0.0.0) binds
by name, so under the default per-page reading it keeps one value per page
instance at `form1/Page[n]/pageNumber`. The data starts empty, so a first fill
creates the value. The PDF page is a stand-in, as in `dynamic-xfa.pdf`.

Run: python fixtures/page-number-xfa.PROVENANCE.py
"""
import pathlib

XDP = (
    '<xdp:xdp xmlns:xdp="http://ns.adobe.com/xdp/"><template xmlns="http://www.xfa.org/schema/xfa-template/3.3/">'
    '<subform name="form1" layout="tb"><pageSet><pageArea name="Page">'
    '<contentArea x="0.25in" y="0.75in" w="3.5in" h="1.5in"/>'
    '<field name="pageNumber" x="0.25in" y="0.15in" w="2in" h="0.4in"><caption reserve="1in"><value><text>Page</text></value></caption>'
    '<ui><textEdit/></ui><border><edge/></border></field>'
    '<medium stock="custom" short="2.5in" long="4in" orientation="landscape"/></pageArea></pageSet>\n'
    '<subform name="b1" w="3.5in" h="1.2in"><draw name="t1" w="3in" h="0.3in"><value><text>First</text></value></draw></subform>\n'
    '<subform name="b2" w="3.5in" h="1.2in"><draw name="t2" w="3in" h="0.3in"><value><text>Second</text></value></draw></subform>\n'
    '<subform name="b3" w="3.5in" h="1.2in"><draw name="t3" w="3in" h="0.3in"><value><text>Third</text></value></draw></subform>\n'
    '</subform></template>'
    '<xfa:datasets xmlns:xfa="http://www.xfa.org/schema/xfa-data/1.0/"><xfa:data><form1/></xfa:data></xfa:datasets></xdp:xdp>'
).encode()
STAND_IN = b"BT /F1 14 Tf 72 700 Td (Please wait... this is the stand-in page.) Tj ET"

objects = [
    b"<< /Type /Catalog /Pages 2 0 R /NeedsRendering true /AcroForm << /Fields [] /XFA 4 0 R >> >>",
    b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 5 0 R /Resources << /Font << /F1 6 0 R >> >> >>",
    b"<< /Length %d >>\nstream\n" % len(XDP) + XDP + b"\nendstream",
    b"<< /Length %d >>\nstream\n" % len(STAND_IN) + STAND_IN + b"\nendstream",
    b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
]
out = bytearray(b"%PDF-1.7\n")
offsets = []
for n, body in enumerate(objects, 1):
    offsets.append(len(out))
    out += b"%d 0 obj\n" % n + body + b"\nendobj\n"
xref = len(out)
out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1)
for o in offsets:
    out += b"%010d 00000 n \n" % o
out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objects) + 1, xref)
pathlib.Path(__file__).with_name("page-number-xfa.pdf").write_bytes(bytes(out))

# -*- coding: utf-8 -*-
"""Build fixtures/static-xfa.pdf: a static XFA hybrid, the kind LiveCycle
saves when the file's own pages are the form and an XFA copy of the fields
travels beside them (no /NeedsRendering).

One page, two text fields under form1[0].#subform[0]:

- `Name`, bound by name to the XFA data node form1/Name, which holds "old".
- `Other`, which has no field in the XFA template, so a fill of it cannot be
  written to the XFA copy and the engine reports `NoTemplateField`.

Shape follows password-field.PROVENANCE.py; the XDP follows the engine's own
static-sync test.

Run: python fixtures/static-xfa.PROVENANCE.py
"""
import io

NL = chr(10).encode('ascii')

XDP = (
    '<xdp:xdp xmlns:xdp="http://ns.adobe.com/xdp/">'
    '<template xmlns="http://www.xfa.org/schema/xfa-template/3.3/">'
    '<subform name="form1"><subform><field name="Name"/></subform></subform>'
    '</template>'
    '<xfa:datasets xmlns:xfa="http://www.xfa.org/schema/xfa-data/1.0/">'
    '<xfa:data><form1><Name>old</Name></form1></xfa:data></xfa:datasets>'
    '</xdp:xdp>'
).encode('ascii')


def widget(name, value, y, ap_ref):
    return (
        '<< /Type /Annot /Subtype /Widget /FT /Tx /T (%s[0]) /TU (%s) /Parent 10 0 R '
        '/V (%s) /Rect [70 %d 260 %d] /F 4 /P 3 0 R /DA (/Helv 10 Tf 0 g) '
        '/AP << /N %d 0 R >> >>' % (name, name, value, y, y + 25, ap_ref)
    ).encode('ascii')


def appearance(value):
    body = ('/Tx BMC q BT /Helv 10 Tf 0 g 2 7 Td (%s) Tj ET Q EMC' % value).encode('ascii')
    head = (
        '<< /Type /XObject /Subtype /Form /BBox [0 0 190 25] '
        '/Resources << /Font << /Helv 7 0 R >> >> /Length %d >>' % len(body)
    ).encode('ascii')
    return head + NL + b'stream' + NL + body + NL + b'endstream'


def stream(body):
    return ('<< /Length %d >>' % len(body)).encode('ascii') + NL + b'stream' + NL + body + NL + b'endstream'


CONTENT = b'BT /Helv 10 Tf 20 182 Td (Name:) Tj 0 -80 Td (Other:) Tj ET'

objects = {
    1: b'<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [9 0 R] '
       b'/DA (/Helv 0 Tf 0 g) /DR << /Font << /Helv 7 0 R >> >> /XFA 8 0 R >> >>',
    2: b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
    3: b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 260] '
       b'/Resources << /Font << /Helv 7 0 R >> >> /Contents 4 0 R '
       b'/Annots [5 0 R 11 0 R] >>',
    4: stream(CONTENT),
    5: widget('Name', 'old', 175, 6),
    6: appearance('old'),
    7: b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica '
        b'/Encoding /WinAnsiEncoding >>',
    8: stream(XDP),
    9: b'<< /T (form1[0]) /Kids [10 0 R] >>',
    10: b'<< /T (#subform[0]) /Parent 9 0 R /Kids [5 0 R 11 0 R] >>',
    11: widget('Other', '', 95, 12),
    12: appearance(''),
}

out = bytearray()
out += b'%PDF-1.7' + NL
out += b'%' + bytes(bytearray([0xE2, 0xE3, 0xCF, 0xD3])) + NL

offsets = {}
for num in sorted(objects):
    offsets[num] = len(out)
    out += ('%d 0 obj' % num).encode('ascii') + NL
    out += objects[num] + NL
    out += b'endobj' + NL

startxref = len(out)
out += ('xref' + chr(10) + '0 %d' % (len(objects) + 1)).encode('ascii') + NL
out += b'0000000000 65535 f ' + NL
for num in sorted(objects):
    out += ('%010d 00000 n ' % offsets[num]).encode('ascii') + NL
out += b'trailer' + NL
out += ('<< /Size %d /Root 1 0 R >>' % (len(objects) + 1)).encode('ascii') + NL
out += b'startxref' + NL
out += ('%d' % startxref).encode('ascii') + NL
out += b'%%EOF' + NL

dst = 'fixtures/static-xfa.pdf'
io.open(dst, 'wb').write(bytes(out))
print('wrote', dst, len(out), 'bytes')

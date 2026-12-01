# -*- coding: utf-8 -*-
"""Build fixtures/image-alpha.pdf: a picture and a shape, both red, both under
the same 50 %% fill opacity (/ca 0.5), side by side on white.

The shape is the control: the renderer already fades a path under /ca, so the
picture must draw the same colour as the shape (about 255,127,127). A
renderer that ignores /ca for images draws the picture solid red.

Page 400 x 200. Shape: x 20..180, y 40..160. Picture: x 220..380, y 40..160,
a 1 x 1 RGB red image XObject scaled to fill it.

Run: python fixtures/image-alpha.PROVENANCE.py
"""
import io

NL = chr(10).encode('ascii')


def stream(dict_body, body):
    return ('<< %s /Length %d >>' % (dict_body, len(body))).encode('ascii') + NL + b'stream' + NL + body + NL + b'endstream'


CONTENT = (b'q /G0 gs 1 0 0 rg 20 40 160 120 re f Q' + NL +
           b'q /G0 gs 160 0 0 120 220 40 cm /Im0 Do Q')

objects = {
    1: b'<< /Type /Catalog /Pages 2 0 R >>',
    2: b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
    3: b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 200] '
       b'/Resources << /ExtGState << /G0 5 0 R >> /XObject << /Im0 6 0 R >> >> '
       b'/Contents 4 0 R >>',
    4: stream('', CONTENT),
    5: b'<< /Type /ExtGState /ca 0.5 /CA 0.5 >>',
    6: stream('/Type /XObject /Subtype /Image /Width 1 /Height 1 '
              '/ColorSpace /DeviceRGB /BitsPerComponent 8', bytes(bytearray([255, 0, 0]))),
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

dst = 'fixtures/image-alpha.pdf'
io.open(dst, 'wb').write(bytes(out))
print('wrote', dst, len(out), 'bytes')

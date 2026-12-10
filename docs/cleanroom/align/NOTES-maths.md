# Maths notes: readings of SPEC.md

Choices made in `pdfcer-align` where the spec leaves room.

- **Clockwise exchange:** an offset from the middle under 1e-9 counts as 0, so rounding cannot flip an angle between pi and -pi.
- **Overflow:** if a result would not be finite, the whole call returns zero moves.
- **`Ellipse::point_at`:** a non-finite result falls back to the centre, then to the origin.
- **`handle_box`:** an invalid box comes back unchanged.
- **Shift on the centre handle:** the reference is kept, because nothing is placed beside anything.
- **`separate` gaps:** a non-finite gap gives zero moves; a negative gap counts as 0.

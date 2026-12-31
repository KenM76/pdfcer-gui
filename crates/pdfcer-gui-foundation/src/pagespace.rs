//! # `pagespace` — points, displacements and boxes on a page, in `f64`
//!
//! Page space is default user space units measured from the crop box's
//! top-left corner, y down, `/Rotate` applied. An `egui` `Pos2` is always a
//! position in the window; a [`PagePt`] is never one, so the compiler keeps
//! the two apart. The crossing is a page mapping, which narrows to `f32` last,
//! relative to the viewport. [`PageRect::narrowed`] is the exception, for
//! drawing a page into something that has no viewport.

use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A position on a page.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct PagePt {
    pub x: f64,
    pub y: f64,
}

/// A displacement on a page.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct PageVec {
    pub x: f64,
    pub y: f64,
}

/// An axis-aligned box on a page. `min` is the top-left corner.
#[derive(Clone, Copy, PartialEq)]
pub struct PageRect {
    pub min: PagePt,
    pub max: PagePt,
}

// The three print in egui's own shape, in full, `[x y]` and `[[x y] - [x y]]`, which is
// what readers of the diagnostic trace parse.
impl fmt::Debug for PagePt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pair(self.x, self.y, f)
    }
}

impl fmt::Debug for PageVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pair(self.x, self.y, f)
    }
}

impl fmt::Debug for PageRect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        self.min.fmt(f)?;
        f.write_str(" - ")?; // ui-text-exempt: diagnostic trace
        self.max.fmt(f)?;
        f.write_str("]")
    }
}

/// `[x y]`, each number at the caller's precision.
fn pair(x: f64, y: f64, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("[")?;
    fmt::Debug::fmt(&x, f)?;
    f.write_str(" ")?; // ui-text-exempt: diagnostic trace
    fmt::Debug::fmt(&y, f)?;
    f.write_str("]")
}

/// Shorthand for [`PagePt::new`].
#[must_use]
pub const fn page_pt(x: f64, y: f64) -> PagePt {
    PagePt { x, y }
}

/// Shorthand for [`PageVec::new`].
#[must_use]
pub const fn page_vec(x: f64, y: f64) -> PageVec {
    PageVec { x, y }
}

impl PagePt {
    /// The point as an `egui` position of page units; see [`PageRect::narrowed`].
    #[must_use]
    pub const fn narrowed(self) -> egui::Pos2 {
        egui::pos2(self.x as f32, self.y as f32)
    }

    pub const ZERO: Self = page_pt(0.0, 0.0);

    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn to_vec(self) -> PageVec {
        page_vec(self.x, self.y)
    }

    #[must_use]
    pub const fn tuple(self) -> (f64, f64) {
        (self.x, self.y)
    }

    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        (self - other).length()
    }

    #[must_use]
    pub fn distance_sq(self, other: Self) -> f64 {
        (self - other).length_sq()
    }

    #[must_use]
    pub fn min(self, other: Self) -> Self {
        page_pt(self.x.min(other.x), self.y.min(other.y))
    }

    #[must_use]
    pub fn max(self, other: Self) -> Self {
        page_pt(self.x.max(other.x), self.y.max(other.y))
    }

    /// The point `t` of the way to `other`.
    #[must_use]
    pub fn lerp(self, other: Self, t: f64) -> Self {
        self + (other - self) * t
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl From<(f64, f64)> for PagePt {
    fn from((x, y): (f64, f64)) -> Self {
        page_pt(x, y)
    }
}

/// Widening only: a displacement in strip space, which is logical points.
impl From<egui::Vec2> for PageVec {
    fn from(v: egui::Vec2) -> Self {
        page_vec(v.x.into(), v.y.into())
    }
}

/// Widening only: a rect built from page units held in `f32`.
impl From<egui::Rect> for PageRect {
    fn from(r: egui::Rect) -> Self {
        Self::from_min_max(
            page_pt(r.min.x.into(), r.min.y.into()),
            page_pt(r.max.x.into(), r.max.y.into()),
        )
    }
}

impl PageVec {
    pub const ZERO: Self = page_vec(0.0, 0.0);

    /// The displacement as an `egui` vector, for a consumer that works close
    /// to an origin of its own.
    #[must_use]
    pub const fn narrowed(self) -> egui::Vec2 {
        egui::vec2(self.x as f32, self.y as f32)
    }

    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn splat(v: f64) -> Self {
        page_vec(v, v)
    }

    #[must_use]
    pub const fn to_pt(self) -> PagePt {
        page_pt(self.x, self.y)
    }

    #[must_use]
    pub const fn tuple(self) -> (f64, f64) {
        (self.x, self.y)
    }

    #[must_use]
    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    #[must_use]
    pub fn length_sq(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    #[must_use]
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Clockwise as seen on the page (y is down), from the x axis.
    #[must_use]
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }

    /// The unit vector at `angle` radians from +x towards +y.
    #[must_use]
    pub fn angled(angle: f64) -> Self {
        page_vec(angle.cos(), angle.sin())
    }

    /// The unit vector, or zero for a zero vector.
    #[must_use]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 0.0 { self / len } else { Self::ZERO }
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl From<(f64, f64)> for PageVec {
    fn from((x, y): (f64, f64)) -> Self {
        page_vec(x, y)
    }
}

impl Sub for PagePt {
    type Output = PageVec;
    fn sub(self, o: Self) -> PageVec {
        page_vec(self.x - o.x, self.y - o.y)
    }
}

impl Add<PageVec> for PagePt {
    type Output = Self;
    fn add(self, v: PageVec) -> Self {
        page_pt(self.x + v.x, self.y + v.y)
    }
}

impl Sub<PageVec> for PagePt {
    type Output = Self;
    fn sub(self, v: PageVec) -> Self {
        page_pt(self.x - v.x, self.y - v.y)
    }
}

impl AddAssign<PageVec> for PagePt {
    fn add_assign(&mut self, v: PageVec) {
        *self = *self + v;
    }
}

impl SubAssign<PageVec> for PagePt {
    fn sub_assign(&mut self, v: PageVec) {
        *self = *self - v;
    }
}

impl Add for PageVec {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        page_vec(self.x + o.x, self.y + o.y)
    }
}

impl AddAssign for PageVec {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl Sub for PageVec {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        page_vec(self.x - o.x, self.y - o.y)
    }
}

impl Neg for PageVec {
    type Output = Self;
    fn neg(self) -> Self {
        page_vec(-self.x, -self.y)
    }
}

impl Mul<f64> for PageVec {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        page_vec(self.x * k, self.y * k)
    }
}

impl Div<f64> for PageVec {
    type Output = Self;
    fn div(self, k: f64) -> Self {
        page_vec(self.x / k, self.y / k)
    }
}

impl PageRect {
    /// The empty box [`Self::extend_with`] and [`Self::union`] grow from.
    pub const NOTHING: Self = Self {
        min: page_pt(f64::INFINITY, f64::INFINITY),
        max: page_pt(f64::NEG_INFINITY, f64::NEG_INFINITY),
    };

    pub const ZERO: Self = Self {
        min: PagePt::ZERO,
        max: PagePt::ZERO,
    };

    #[must_use]
    pub const fn from_min_max(min: PagePt, max: PagePt) -> Self {
        Self { min, max }
    }

    #[must_use]
    pub fn from_min_size(min: PagePt, size: PageVec) -> Self {
        Self::from_min_max(min, min + size)
    }

    #[must_use]
    pub fn from_center_size(center: PagePt, size: PageVec) -> Self {
        Self::from_min_max(center - size * 0.5, center + size * 0.5)
    }

    /// The box with these opposite corners, in either order.
    #[must_use]
    pub fn from_two_pos(a: PagePt, b: PagePt) -> Self {
        Self::from_min_max(a.min(b), a.max(b))
    }

    /// The smallest box holding every point; [`Self::NOTHING`] for none.
    #[must_use]
    pub fn from_points(points: &[PagePt]) -> Self {
        let mut out = Self::NOTHING;
        for &p in points {
            out.extend_with(p);
        }
        out
    }

    #[must_use]
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    #[must_use]
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    #[must_use]
    pub fn size(&self) -> PageVec {
        self.max - self.min
    }

    #[must_use]
    pub fn center(&self) -> PagePt {
        page_pt(
            (self.min.x + self.max.x) / 2.0,
            (self.min.y + self.max.y) / 2.0,
        )
    }

    #[must_use]
    pub const fn left_top(&self) -> PagePt {
        self.min
    }

    #[must_use]
    pub const fn right_top(&self) -> PagePt {
        page_pt(self.max.x, self.min.y)
    }

    #[must_use]
    pub const fn left_bottom(&self) -> PagePt {
        page_pt(self.min.x, self.max.y)
    }

    #[must_use]
    pub const fn right_bottom(&self) -> PagePt {
        self.max
    }

    #[must_use]
    pub const fn left(&self) -> f64 {
        self.min.x
    }

    #[must_use]
    pub const fn right(&self) -> f64 {
        self.max.x
    }

    #[must_use]
    pub const fn top(&self) -> f64 {
        self.min.y
    }

    #[must_use]
    pub const fn bottom(&self) -> f64 {
        self.max.y
    }

    #[must_use]
    pub fn contains(&self, p: PagePt) -> bool {
        self.min.x <= p.x && p.x <= self.max.x && self.min.y <= p.y && p.y <= self.max.y
    }

    #[must_use]
    pub fn contains_rect(&self, other: Self) -> bool {
        self.contains(other.min) && self.contains(other.max)
    }

    #[must_use]
    pub fn intersects(&self, other: Self) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
    }

    /// The overlap; negative in size when the boxes do not touch.
    #[must_use]
    pub fn intersect(&self, other: Self) -> Self {
        Self::from_min_max(self.min.max(other.min), self.max.min(other.max))
    }

    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self::from_min_max(self.min.min(other.min), self.max.max(other.max))
    }

    pub fn extend_with(&mut self, p: PagePt) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    #[must_use]
    pub fn expand(self, by: f64) -> Self {
        self.expand2(PageVec::splat(by))
    }

    #[must_use]
    pub fn expand2(self, by: PageVec) -> Self {
        Self::from_min_max(self.min - by, self.max + by)
    }

    #[must_use]
    pub fn translate(self, by: PageVec) -> Self {
        Self::from_min_max(self.min + by, self.max + by)
    }

    #[must_use]
    pub fn is_positive(&self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.min.is_finite() && self.max.is_finite()
    }

    /// The box as an `egui` rect of page units, for a consumer that lays a
    /// page out somewhere other than the canvas. Good to about 1/8000 pt.
    #[must_use]
    pub fn narrowed(&self) -> egui::Rect {
        egui::Rect::from_min_max(
            egui::pos2(self.min.x as f32, self.min.y as f32),
            egui::pos2(self.max.x as f32, self.max.y as f32),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_from_either_pair_of_corners_is_the_same_box() {
        let a = page_pt(30.0, 5.0);
        let b = page_pt(10.0, 25.0);
        let r = PageRect::from_two_pos(a, b);
        assert_eq!(r, PageRect::from_two_pos(b, a));
        assert_eq!(r.size(), page_vec(20.0, 20.0));
        assert_eq!(r.center(), page_pt(20.0, 15.0));
        assert_eq!(PageRect::from_points(&[a, b]), r);
    }

    #[test]
    fn growing_from_nothing_gives_exactly_the_points() {
        let mut r = PageRect::NOTHING;
        r.extend_with(page_pt(1.0, 2.0));
        assert_eq!(
            r,
            PageRect::from_min_max(page_pt(1.0, 2.0), page_pt(1.0, 2.0))
        );
        assert_eq!(PageRect::NOTHING.union(r), r);
    }

    #[test]
    fn boxes_that_do_not_touch_have_a_negative_overlap() {
        let a = PageRect::from_min_size(PagePt::ZERO, page_vec(1.0, 1.0));
        let b = a.translate(page_vec(3.0, 0.0));
        assert!(!a.intersects(b));
        assert!(!a.intersect(b).is_positive());
    }

    /// Diagnostics print these where they printed egui's types.
    #[test]
    fn they_print_in_eguis_shape() {
        let (x, y) = (12.5, -3.5);
        assert_eq!(
            format!("{:?} {:.1?}", page_pt(x, y), page_vec(x, y)),
            format!(
                "{:?} {:.1?}",
                egui::pos2(12.5, -3.5),
                egui::vec2(12.5, -3.5)
            )
        );
        let ours = PageRect::from_min_size(page_pt(x, y), page_vec(2.0, 3.0));
        let theirs = egui::Rect::from_min_size(egui::pos2(12.5, -3.5), egui::vec2(2.0, 3.0));
        assert_eq!(format!("{ours:?}"), format!("{theirs:?}"));
    }
}

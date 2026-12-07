//! The card a panel is drawn on: see-through and dark, with round corners, as ROCI's overlay and
//! Tycho's panel were before this was shared.
//!
//! It's a bitmap in memory, put on the screen by `UpdateLayeredWindow`. GDI knows nothing about
//! transparency, so it only draws the shapes of letters. They're colored and put together with
//! the rest here. Everything an app gives is in units, which are pixels at 100%.

use std::{mem::size_of, ptr::null_mut};

use windows_sys::{
    Win32::{
        Foundation::RECT,
        Graphics::Gdi::{
            ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC,
            CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_CALCRECT, DT_END_ELLIPSIS,
            DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW,
            GdiFlush, HBITMAP, HDC, HFONT, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
        },
    },
    w,
};

use super::{png, window::Content};

/// How wide every panel is, in units.
pub const WIDTH: f32 = 236.0;
/// Between the edge of the card and what's on it.
pub const PADDING: f32 = 14.0;
/// The radius of the card's corners.
pub const CORNER: f32 = 12.0;
/// The size of the letters.
const FONT: f32 = 13.0;

/// Red, green and blue.
pub type Color = [u8; 3];
/// The card: the theme's dark background, and how much of it covers the desktop.
pub const CARD: Color = [0x0b, 0x0d, 0x1a];
pub const CARD_ALPHA: f32 = 0.72;
/// Text that says what something is.
pub const LABEL: Color = [0xa8, 0xac, 0xc6];
/// Text that says what it is now, the theme's dark foreground.
pub const VALUE: Color = [0xe8, 0xea, 0xf5];
/// The theme's dark colors of the same names.
pub const MUTED: Color = [0x8c, 0x90, 0xaa];
pub const DATA: Color = [0x7c, 0xdc, 0xf7];
pub const SUCCESS: Color = [0x4f, 0xd6, 0xa0];
pub const WARNING: Color = [0xff, 0xb8, 0x6b];
pub const DESTRUCTIVE: Color = [0xff, 0x6b, 0x5e];

/// How a line of text looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text {
    pub color: Color,
    pub bold: bool,
    /// Against the right side of its area, rather than the left.
    pub right: bool,
}

impl Default for Text {
    fn default() -> Self {
        Self { color: VALUE, bold: false, right: false }
    }
}

/// What a panel is drawn on. An app's [`Content`] paints it, on top of the empty card.
pub struct Card {
    card: Surface,
    /// White letters on black, before they're colored.
    letters: Surface,
    plain: HFONT,
    bold: HFONT,
    scale: f32,
}

impl Drop for Card {
    fn drop(&mut self) {
        // SAFETY: the surface that used them goes after this, and they're deleted once. Until
        // then Windows keeps the one in use.
        unsafe {
            DeleteObject(self.plain);
            DeleteObject(self.bold);
        }
    }
}

/// Paints `content` as its panel would show it, without a window: for tests, and to look at it
/// as a PNG. `height` is in units, as in `Options`.
pub fn render<C: Content>(
    content: &mut C,
    height: f32,
    scale: f32,
    pointed: Option<C::Spot>,
) -> Option<Card> {
    let mut card = Card::new(height, scale)?;
    card.clear();
    content.paint(&mut card, pointed);
    Some(card)
}

impl Card {
    pub(super) fn new(height: f32, scale: f32) -> Option<Self> {
        let px = |units: f32| (units * scale).round() as i32;
        let card = Surface::new(px(WIDTH), px(height))?;
        let letters = Surface::new(px(WIDTH), px(height))?;
        let font = |weight| {
            // Negative for the height of the letters, without the space above them.
            let size = -px(FONT);
            let quality = ANTIALIASED_QUALITY.into();
            let name = w!("Segoe UI");
            // SAFETY: the name ends with a 0.
            unsafe { CreateFontW(size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, quality, 0, name) }
        };
        // SAFETY: plain values.
        unsafe {
            SetBkMode(letters.dc, TRANSPARENT as i32);
            SetTextColor(letters.dc, 0x00FF_FFFF);
        }
        Some(Self { card, letters, plain: font(500), bold: font(600), scale })
    }

    /// Whether it's the size a panel of `height` units has at `scale`.
    pub(super) fn fits(&self, height: f32, scale: f32) -> bool {
        let px = |units: f32| (units * scale).round() as i32;
        self.scale == scale && (self.card.width, self.card.height) == (px(WIDTH), px(height))
    }

    pub(super) fn dc(&self) -> HDC {
        self.card.dc
    }

    /// In pixels.
    pub(super) fn size(&self) -> (i32, i32) {
        (self.card.width, self.card.height)
    }

    /// Nothing but the card itself.
    pub(super) fn clear(&mut self) {
        self.card.pixels().fill(0);
        let (width, height) = (self.width(), self.height());
        self.fill([0.0, 0.0, width, height], CORNER, CARD, CARD_ALPHA);
    }

    /// In units.
    pub fn width(&self) -> f32 {
        self.card.width as f32 / self.scale
    }

    pub fn height(&self) -> f32 {
        self.card.height as f32 / self.scale
    }

    /// How many pixels one unit is.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Fills a box with round corners: left, top, right and bottom. A `corner` of `f32::MAX`
    /// makes it a circle, or a pill.
    pub fn fill(&mut self, area: [f32; 4], corner: f32, color: Color, alpha: f32) {
        let (area, corner) = (area.map(|v| v * self.scale), corner * self.scale);
        let color = color.map(f32::from);
        self.card.blend(area, |_, _| color, |x, y| cover([x, y], area, corner) * alpha);
    }

    /// A picture in a box with round corners. `color` gives each of its pixels, counted from the
    /// box's top left: the box is `area` times `scale` pixels, rounded.
    pub fn picture(&mut self, area: [f32; 4], corner: f32, color: impl Fn(u32, u32) -> Color) {
        let [left, top, right, bottom] = area.map(|v| (v * self.scale).round());
        let (area, corner) = ([left, top, right, bottom], corner * self.scale);
        let color = |x: i32, y: i32| color((x - left as i32) as u32, (y - top as i32) as u32);
        self.card.blend(
            area,
            |x, y| color(x, y).map(f32::from),
            |x, y| cover([x, y], area, corner),
        );
    }

    /// A shape with straight edges, its points around a middle, all in units.
    pub fn shape(&mut self, points: &[(f32, f32)], middle: [f32; 2], color: Color) {
        /// How many places in a pixel are looked at, in each direction.
        const FINE: usize = 4;
        let scale = self.scale;
        let points: Vec<(f32, f32)> = points
            .iter()
            .map(|(x, y)| ((middle[0] + x) * scale, (middle[1] + y) * scale))
            .collect();
        let by = |pick: fn(&(f32, f32)) -> f32, most: fn(f32, f32) -> f32, start: f32| {
            points.iter().map(pick).fold(start, most)
        };
        let area = [
            by(|p| p.0, f32::min, f32::MAX),
            by(|p| p.1, f32::min, f32::MAX),
            by(|p| p.0, f32::max, f32::MIN),
            by(|p| p.1, f32::max, f32::MIN),
        ];
        let cover = |x: f32, y: f32| {
            let step = |n: usize| (n as f32 + 0.5) / FINE as f32 - 0.5;
            let places = (0..FINE * FINE).map(|n| (x + step(n % FINE), y + step(n / FINE)));
            places.filter(|place| is_inside(*place, &points)).count() as f32 / (FINE * FINE) as f32
        };
        let color = color.map(f32::from);
        self.card.blend(area, |_, _| color, cover);
    }

    /// One line of text, in the middle of its area from top to bottom. Cut off with an ellipsis
    /// if it's too long.
    pub fn text(&mut self, text: &str, area: [f32; 4], how: Text) {
        let [left, top, right, bottom] = area.map(|v| (v * self.scale).round() as i32);
        let mut area = RECT { left, top, right, bottom };
        // Nothing outside of it changes, so the rest can be left alone.
        let (top, bottom) = (top.clamp(0, self.card.height), bottom.clamp(0, self.card.height));
        if top >= bottom {
            return;
        }
        let rows = (top * self.card.width) as usize..(bottom * self.card.width) as usize;
        self.letters.pixels()[rows.clone()].fill(0);
        let text: Vec<u16> = text.encode_utf16().collect();
        let side = if how.right { DT_RIGHT } else { 0 };
        // SAFETY: the text has as many characters as it says. GDI may draw later, until it's
        // asked to finish.
        unsafe {
            SelectObject(self.letters.dc, if how.bold { self.bold } else { self.plain });
            let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS | side;
            DrawTextW(self.letters.dc, text.as_ptr(), text.len() as i32, &mut area, flags);
            GdiFlush();
        }
        let color = how.color.map(f32::from);
        let letters = self.letters.pixels()[rows.clone()].to_vec();
        for (pixel, letter) in self.card.pixels()[rows].iter_mut().zip(letters) {
            if letter & 0xFF != 0 {
                *pixel = over(*pixel, color, (letter & 0xFF) as f32 / 255.0);
            }
        }
    }

    /// How wide a line of text is, in units.
    pub fn measure(&mut self, text: &str, bold: bool) -> f32 {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut area = RECT::default();
        // SAFETY: as in `text`. This only measures.
        unsafe {
            SelectObject(self.letters.dc, if bold { self.bold } else { self.plain });
            let flags = DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT;
            DrawTextW(self.letters.dc, text.as_ptr(), text.len() as i32, &mut area, flags);
        }
        (area.right - area.left) as f32 / self.scale
    }

    /// One pixel as `0xAARRGGBB`, with the colors already multiplied by the alpha. Counted in
    /// pixels, not units.
    pub fn pixel(&self, x: u32, y: u32) -> u32 {
        self.card.read()[(y * self.card.width as u32 + x) as usize]
    }

    /// The card as a PNG file, see-through where it is.
    pub fn png(&self) -> Vec<u8> {
        let rgba: Vec<u8> = self
            .card
            .read()
            .iter()
            .flat_map(|&pixel| {
                let alpha = pixel >> 24;
                // Back from multiplied by the alpha.
                let part = |shift: u32| match alpha {
                    0 => 0,
                    _ => ((pixel >> shift & 0xFF) * 255 + alpha / 2) / alpha,
                } as u8;
                [part(16), part(8), part(0), alpha as u8]
            })
            .collect();
        png::encode(self.card.width as u32, self.card.height as u32, &rgba)
    }
}

/// A bitmap in memory that GDI can draw on too.
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    pixels: *mut u32,
    width: i32,
    height: i32,
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: both are freed once, the bitmap after what uses it.
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}

impl Surface {
    fn new(width: i32, height: i32) -> Option<Self> {
        let header = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // from the top down
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: header, ..Default::default() };
        let mut pixels = null_mut();
        // SAFETY: valid pointers. What was made is freed if something is missing.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            let surface = Self { dc, bitmap, pixels: pixels.cast(), width, height };
            if dc.is_null() || bitmap.is_null() {
                return None;
            }
            SelectObject(dc, bitmap);
            Some(surface)
        }
    }

    /// Each is `0xAARRGGBB`, with the colors already multiplied by the first.
    fn pixels(&mut self) -> &mut [u32] {
        let len = (self.width * self.height) as usize;
        // SAFETY: the bitmap has that many pixels, and lives as long as this.
        unsafe { std::slice::from_raw_parts_mut(self.pixels, len) }
    }

    fn read(&self) -> &[u32] {
        let len = (self.width * self.height) as usize;
        // SAFETY: as in `pixels`.
        unsafe { std::slice::from_raw_parts(self.pixels, len) }
    }

    /// Puts a color on every pixel of an area, as much as `cover` says for its middle.
    fn blend(
        &mut self,
        area: [f32; 4],
        color: impl Fn(i32, i32) -> [f32; 3],
        cover: impl Fn(f32, f32) -> f32,
    ) {
        let (width, height) = (self.width, self.height);
        let pixels = self.pixels();
        let [left, top, right, bottom] = area;
        for y in (top.floor() as i32).max(0)..(bottom.ceil() as i32).min(height) {
            for x in (left.floor() as i32).max(0)..(right.ceil() as i32).min(width) {
                let cover = cover(x as f32 + 0.5, y as f32 + 0.5);
                if cover > 0.0 {
                    let pixel = &mut pixels[(y * width + x) as usize];
                    *pixel = over(*pixel, color(x, y), cover.min(1.0));
                }
            }
        }
    }
}

/// Whether a line from there to the side crosses the edge an odd number of times.
fn is_inside((x, y): (f32, f32), points: &[(f32, f32)]) -> bool {
    let next = points.iter().cycle().skip(1);
    let crossed = points.iter().zip(next).filter(|((ax, ay), (bx, by))| {
        (*ay > y) != (*by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax
    });
    crossed.count() % 2 == 1
}

/// How much of a pixel a box with round corners covers, from its distance to the edge.
fn cover([x, y]: [f32; 2], [left, top, right, bottom]: [f32; 4], corner: f32) -> f32 {
    let corner = corner.min((right - left) / 2.0).min((bottom - top) / 2.0);
    // From the middle of the box to the middle of its corners' circles.
    let dx = (x - (left + right) / 2.0).abs() - ((right - left) / 2.0 - corner);
    let dy = (y - (top + bottom) / 2.0).abs() - ((bottom - top) / 2.0 - corner);
    let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner;
    (0.5 - outside).clamp(0.0, 1.0)
}

/// Puts a color on top of a pixel. The result is as opaque as the two together.
fn over(below: u32, color: [f32; 3], alpha: f32) -> u32 {
    let part = |shift: u32, new: f32| {
        let old = (below >> shift & 0xFF) as f32;
        ((new * alpha + old * (1.0 - alpha)).round() as u32).min(255) << shift
    };
    part(24, 255.0) | part(16, color[0]) | part(8, color[1]) | part(0, color[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHT: f32 = 80.0;

    /// A bit of everything an app paints with.
    struct Sample {
        pointed: bool,
    }

    impl Content for Sample {
        type Spot = ();

        fn paint(&mut self, card: &mut Card, pointed: Option<()>) {
            self.pointed = pointed.is_some();
            let right = card.width() - PADDING;
            let title = "A title that is much too long for the panel to hold";
            card.text(
                title,
                [PADDING, PADDING, right, 32.0],
                Text { bold: true, ..Text::default() },
            );
            card.fill([PADDING, 40.0, right, 44.0], 2.0, DATA, 0.18);
            card.fill([PADDING, 40.0, WIDTH / 2.0, 44.0], 2.0, DATA, 1.0);
            card.picture([PADDING, 50.0, PADDING + 20.0, 70.0], 4.0, |_, _| [200, 0, 0]);
            card.shape(&[(-5.0, -5.0), (5.0, -5.0), (0.0, 5.0)], [WIDTH / 2.0, 60.0], VALUE);
        }
    }

    #[test]
    fn the_card_is_drawn() {
        let mut sample = Sample { pointed: false };
        let card = render(&mut sample, HEIGHT, 1.0, Some(())).unwrap();
        assert!(sample.pointed);
        assert_eq!(card.size(), (WIDTH as i32, HEIGHT as i32));
        assert_eq!(card.pixel(0, 0), 0, "the corner is round");
        assert_eq!(card.pixel(WIDTH as u32 / 2, HEIGHT as u32 - 5) >> 24, 184, "72% of 255");
        // The first half of the bar is full, and the rest isn't.
        assert_eq!(card.pixel(PADDING as u32 + 20, 42), 0xFF7C_DCF7);
        assert_ne!(card.pixel(WIDTH as u32 - PADDING as u32 - 10, 42), 0xFF7C_DCF7);
        assert_eq!(card.pixel(PADDING as u32 + 10, 60), 0xFFC8_0000, "the picture");
        assert_eq!(card.pixel(WIDTH as u32 / 2, 58), 0xFFE8_EAF5, "the shape");
        let letters = (14..32).any(|y| card.pixel(PADDING as u32 + 3, y) >> 24 > 230);
        assert!(letters, "there's text");
        let right = (PADDING as u32 + 2..WIDTH as u32).rev().take(PADDING as usize);
        let past = right.flat_map(|x| (14..32).map(move |y| (x, y)));
        assert!(past.clone().all(|(x, y)| card.pixel(x, y) >> 24 < 200), "the title stays inside");
    }

    #[test]
    fn larger_at_150_percent() {
        let card = render(&mut Sample { pointed: false }, HEIGHT, 1.5, None).unwrap();
        assert_eq!(card.size(), (354, 120));
        assert_eq!((card.width(), card.height()), (WIDTH, HEIGHT));
        assert!(card.fits(HEIGHT, 1.5) && !card.fits(HEIGHT, 1.0));
        assert_eq!(card.pixel(30, 90), 0xFFC8_0000, "the picture is where it was, larger");
    }

    #[test]
    fn text_has_a_width() {
        let mut card = Card::new(HEIGHT, 1.0).unwrap();
        let (short, long) = (card.measure("Hi", false), card.measure("Hello there", false));
        assert!(short > 5.0 && long > short * 2.0, "{short} {long}");
        let mut big = Card::new(HEIGHT, 2.0).unwrap();
        assert!((big.measure("Hello there", false) - long).abs() < 2.0, "the same in units");
    }

    #[test]
    fn a_png_with_the_card_in_it() {
        let card = render(&mut Sample { pointed: false }, HEIGHT, 1.0, None).unwrap();
        let png = card.png();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[16..24], &[0, 0, 0, 236, 0, 0, 0, 80], "its width and height");
    }

    #[test]
    fn shapes_have_an_inside() {
        let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        assert!(is_inside((5.0, 5.0), &square));
        assert!(!is_inside((15.0, 5.0), &square) && !is_inside((5.0, -1.0), &square));
    }

    #[test]
    fn round_corners() {
        let area = [0.0, 0.0, 100.0, 40.0];
        assert_eq!(cover([50.0, 20.0], area, 10.0), 1.0);
        assert_eq!(cover([0.5, 0.5], area, 10.0), 0.0);
        assert_eq!(cover([0.5, 20.0], area, 10.0), 1.0);
        // Without corners, all of it.
        assert_eq!(cover([0.5, 0.5], area, 0.0), 1.0);
    }

    #[test]
    fn colors_on_top_of_each_other() {
        let white = [255.0; 3];
        assert_eq!(over(0, white, 1.0), 0xFFFF_FFFF);
        assert_eq!(over(0, white, 0.0), 0);
        // Colors never go over the alpha, or Windows would show them too bright.
        assert_eq!(over(0, white, 0.5), 0x8080_8080);
        assert_eq!(over(0xFF00_0000, [255.0, 0.0, 0.0], 0.5), 0xFF80_0000);
    }
}

//! Rasterizing text into PNG images with ab_glyph.

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use anyhow::{anyhow, Result};
use std::path::Path;

pub type Rgb = [u8; 3];
pub const WHITE: Rgb = [255, 255, 255];
pub const INK: Rgb = [22, 22, 30];
pub const GRAY: Rgb = [112, 112, 124];
pub const LIGHT: Rgb = [228, 228, 234];
pub const ACCENT: Rgb = [37, 99, 235];
pub const GOOD: Rgb = [22, 163, 74];
pub const WARN: Rgb = [217, 119, 6];
pub const BAD: Rgb = [220, 38, 38];

/// A simple RGB raster canvas.
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub px: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32, bg: Rgb) -> Self {
        let mut px = Vec::with_capacity((width * height * 3) as usize);
        for _ in 0..width * height {
            px.extend_from_slice(&bg);
        }
        Self { width, height, px }
    }

    /// Alpha-blend `color` at (x, y) with coverage `a` (0..1).
    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let i = ((y as u32 * self.width + x as u32) * 3) as usize;
        for (dst, &src) in self.px[i..i + 3].iter_mut().zip(color.iter()) {
            let bg = *dst as f32;
            *dst = (bg + (src as f32 - bg) * a).round() as u8;
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, color, 1.0);
            }
        }
    }

    pub fn encode_png(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.width, self.height);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Balanced);
            let mut w = enc.write_header()?;
            w.write_image_data(&self.px)?;
        }
        Ok(out)
    }

    pub fn save_png(&self, path: &Path) -> Result<()> {
        std::fs::write(path, self.encode_png()?)?;
        Ok(())
    }
}

/// Parse a face for rendering.
pub fn load_font(data: &[u8], index: u32) -> Result<FontRef<'_>> {
    FontRef::try_from_slice_and_index(data, index).map_err(|e| anyhow!("cannot rasterize font: {e}"))
}

/// Ascent and descent (positive) as a fraction of the pixel size.
pub fn vertical_ratios(font: &FontRef) -> (f32, f32) {
    let s = font.as_scaled(PxScale::from(1000.0));
    let h = s.ascent() - s.descent();
    if h <= 0.0 {
        return (0.8, 0.2);
    }
    // Normalise so ascent+descent == 1.0 * size (px scale = height in ab_glyph).
    (s.ascent() / h, -s.descent() / h)
}

/// Width of `text` at `px` in pixels.
pub fn measure(font: &FontRef, text: &str, px: f32) -> f32 {
    let sf = font.as_scaled(PxScale::from(px));
    let mut w = 0.0;
    let mut prev = None;
    for c in text.chars() {
        let id = sf.glyph_id(c);
        if let Some(p) = prev {
            w += sf.kern(p, id);
        }
        w += sf.h_advance(id);
        prev = Some(id);
    }
    w
}

#[allow(clippy::too_many_arguments)]
/// Draw text with its baseline at `baseline`; stops at `max_x`. Returns the end x.
pub fn draw_text(
    canvas: &mut Canvas,
    font: &FontRef,
    text: &str,
    x: f32,
    baseline: f32,
    px: f32,
    color: Rgb,
    max_x: f32,
) -> f32 {
    let sf = font.as_scaled(PxScale::from(px));
    let mut cx = x;
    let mut prev = None;
    for c in text.chars() {
        let id = sf.glyph_id(c);
        if let Some(p) = prev {
            cx += sf.kern(p, id);
        }
        let adv = sf.h_advance(id);
        if cx + adv > max_x {
            break;
        }
        if !c.is_whitespace() {
            let g = id.with_scale_and_position(PxScale::from(px), point(cx, baseline));
            if let Some(og) = font.outline_glyph(g) {
                let b = og.px_bounds();
                og.draw(|gx, gy, cov| {
                    canvas.blend(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, color, cov)
                });
            }
        }
        cx += adv;
        prev = Some(id);
    }
    cx
}

/// Greedy word wrap. Breaks at spaces when possible, otherwise between characters
/// (needed for CJK text without spaces).
pub fn wrap_text(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_inclusive(' ') {
        let candidate = format!("{cur}{word}");
        if measure(candidate.trim_end()) <= max_width {
            cur = candidate;
            continue;
        }
        if !cur.is_empty() {
            lines.push(cur.trim_end().to_string());
            cur.clear();
        }
        if measure(word.trim_end()) <= max_width {
            cur = word.to_string();
        } else {
            for ch in word.chars() {
                let cand = format!("{cur}{ch}");
                if measure(cand.trim_end()) > max_width && !cur.is_empty() {
                    lines.push(cur.trim_end().to_string());
                    cur = ch.to_string();
                } else {
                    cur = cand;
                }
            }
        }
    }
    if !cur.trim().is_empty() {
        lines.push(cur.trim_end().to_string());
    }
    lines
}

/// One line in a vertical layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSpec {
    pub ascent: f32,
    pub descent: f32,
    pub gap_before: f32,
}

/// Stack lines vertically from `top`. Returns baselines and the bottom y.
pub fn layout_lines(lines: &[LineSpec], top: f32) -> (Vec<f32>, f32) {
    let mut y = top;
    let mut baselines = Vec::with_capacity(lines.len());
    for l in lines {
        y += l.gap_before;
        let base = y + l.ascent;
        baselines.push(base);
        y = base + l.descent;
    }
    (baselines, y)
}

/// Default waterfall sizes in pixels.
pub const WATERFALL_SIZES: &[f32] = &[10.0, 12.0, 14.0, 16.0, 20.0, 24.0, 32.0, 40.0, 48.0, 64.0, 72.0];

/// Line specs for a waterfall of sizes using a font's vertical ratios.
pub fn waterfall_specs(sizes: &[f32], ascent_ratio: f32, descent_ratio: f32, gap: f32) -> Vec<LineSpec> {
    sizes
        .iter()
        .map(|&s| LineSpec {
            ascent: s * ascent_ratio,
            descent: s * descent_ratio,
            gap_before: gap,
        })
        .collect()
}

/// Something to draw at a laid-out line.
#[derive(Clone)]
pub enum Item {
    /// Text in the main font (index into fonts) or label font.
    Text {
        font: usize,
        text: String,
        px: f32,
        color: Rgb,
        x: f32,
        /// Optional small label drawn at the left margin with the label font.
        side_label: Option<String>,
    },
    /// Horizontal rule.
    Rule,
    /// Coverage bar: name, percent.
    Bar { name: String, percent: f64 },
}

/// A document of items with gaps, rendered to a canvas of fixed width.
pub struct Sheet<'a> {
    pub fonts: Vec<FontRef<'a>>,
    pub label_font: usize,
    pub width: u32,
    pub margin: f32,
    items: Vec<(Item, f32)>,
}

impl<'a> Sheet<'a> {
    pub fn new(fonts: Vec<FontRef<'a>>, label_font: usize, width: u32) -> Self {
        Self {
            fonts,
            label_font,
            width,
            margin: 48.0,
            items: Vec::new(),
        }
    }

    pub fn push(&mut self, item: Item, gap_before: f32) {
        self.items.push((item, gap_before));
    }

    pub fn text(&mut self, font: usize, text: &str, px: f32, color: Rgb, gap: f32) {
        self.push(
            Item::Text {
                font,
                text: text.to_string(),
                px,
                color,
                x: 0.0,
                side_label: None,
            },
            gap,
        );
    }

    /// Wrapped paragraph in a given font.
    pub fn paragraph(&mut self, font: usize, text: &str, px: f32, color: Rgb, gap: f32) {
        let max = self.width as f32 - 2.0 * self.margin;
        let f = &self.fonts[font];
        let lines = wrap_text(text, max, |s| measure(f, s, px));
        for (i, l) in lines.iter().enumerate() {
            let g = if i == 0 { gap } else { px * 0.25 };
            self.text(font, l, px, color, g);
        }
    }

    fn spec(&self, item: &Item, gap: f32) -> LineSpec {
        match item {
            Item::Text { font, px, .. } => {
                let (a, d) = vertical_ratios(&self.fonts[*font]);
                LineSpec { ascent: a * px, descent: d * px, gap_before: gap }
            }
            Item::Rule => LineSpec { ascent: 1.0, descent: 0.0, gap_before: gap },
            Item::Bar { .. } => LineSpec { ascent: 16.0, descent: 6.0, gap_before: gap },
        }
    }

    pub fn render(&self) -> Canvas {
        let specs: Vec<LineSpec> = self.items.iter().map(|(i, g)| self.spec(i, *g)).collect();
        let (baselines, bottom) = layout_lines(&specs, self.margin * 0.75);
        let height = (bottom + self.margin).ceil() as u32;
        let mut c = Canvas::new(self.width, height.max(1), WHITE);
        let right = self.width as f32 - self.margin;
        let label = &self.fonts[self.label_font];
        for ((item, _), base) in self.items.iter().zip(baselines) {
            match item {
                Item::Text { font, text, px, color, x, side_label } => {
                    let mut x0 = self.margin + x;
                    if let Some(sl) = side_label {
                        draw_text(&mut c, label, sl, self.margin, base, 12.0, GRAY, self.margin + 50.0);
                        x0 += 56.0;
                    }
                    draw_text(&mut c, &self.fonts[*font], text, x0, base, *px, *color, right);
                }
                Item::Rule => {
                    c.fill_rect(self.margin as i32, base as i32, (right - self.margin) as i32, 1, LIGHT)
                }
                Item::Bar { name, percent } => {
                    draw_text(&mut c, label, name, self.margin, base, 14.0, INK, self.margin + 250.0);
                    let bx = self.margin + 260.0;
                    let bw = (right - bx - 90.0).max(50.0);
                    c.fill_rect(bx as i32, (base - 11.0) as i32, bw as i32, 10, LIGHT);
                    let col = if *percent >= 99.99 {
                        GOOD
                    } else if *percent >= 50.0 {
                        WARN
                    } else {
                        BAD
                    };
                    let fw = (bw * (*percent as f32) / 100.0).round() as i32;
                    if fw > 0 {
                        c.fill_rect(bx as i32, (base - 11.0) as i32, fw, 10, col);
                    }
                    let pct = format!("{:.1}%", percent);
                    draw_text(&mut c, label, &pct, bx + bw + 12.0, base, 14.0, INK, right + 40.0);
                }
            }
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waterfall_layout_is_monotonic_and_sized() {
        let sizes = [10.0, 20.0, 40.0];
        let specs = waterfall_specs(&sizes, 0.8, 0.2, 5.0);
        let (bases, bottom) = layout_lines(&specs, 100.0);
        assert_eq!(bases.len(), 3);
        // first baseline = top + gap + ascent
        assert!((bases[0] - (100.0 + 5.0 + 8.0)).abs() < 1e-4);
        // each line takes gap + size
        assert!((bases[1] - (bases[0] + 2.0 + 5.0 + 16.0)).abs() < 1e-4);
        assert!((bases[2] - (bases[1] + 4.0 + 5.0 + 32.0)).abs() < 1e-4);
        // total = top + sum(gap + size)
        assert!((bottom - (100.0 + 15.0 + 70.0)).abs() < 1e-4);
        for w in bases.windows(2) {
            assert!(w[1] > w[0]);
        }
    }

    #[test]
    fn wrap_breaks_on_spaces_and_cjk() {
        let m = |s: &str| s.chars().count() as f32 * 10.0;
        let lines = wrap_text("aaa bbb ccc", 75.0, m);
        assert_eq!(lines, vec!["aaa bbb", "ccc"]);
        let lines = wrap_text("天地玄黃宇宙洪荒", 30.0, m);
        assert_eq!(lines, vec!["天地玄", "黃宇宙", "洪荒"]);
        assert!(wrap_text("", 10.0, m).is_empty());
    }

    #[test]
    fn canvas_blend_and_png() {
        let mut c = Canvas::new(4, 2, WHITE);
        c.blend(1, 1, [0, 0, 0], 0.5);
        assert_eq!(&c.px[(4 + 1) * 3..(4 + 1) * 3 + 3], &[128, 128, 128]);
        c.blend(-1, 9, [0, 0, 0], 1.0); // ignored
        let png = c.encode_png().unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }
}

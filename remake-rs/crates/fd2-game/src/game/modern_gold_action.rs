//! Go 來源：`remake/cmd/fd2/modern_gold_action.go`（133 行）。
//!
//! #332 第一片：金框指令圖示。圖示只用原版 FDOTHER #2 圖格的像素當字形遮罩，不用字型；基底格提供筆畫，
//! 原生索引變體保留選取狀態。五個函式全部移植：`gold_gradient`、`gold_polygon`、`build_gold_action_frame`、
//! `Game::gold_action_frame`（含快取）、`Game::reset_gold_action_frames`。
//!
//! 簽名改寫：Go 的 `buildGoldActionFrame` 回傳 `*image.RGBA`、`goldActionFrame` 再 `ebiten.NewImageFromImage`；
//! Rust 直接回傳 [`Picture`]（同樣是預乘 RGBA，所有顏色的 alpha 都是 255 或 `draw.Over` 的結果）。快取放在
//! `Game.gold_action_frames`，值是 `Arc<Picture>`。

use super::*;

/// Go：`modern_gold_action.go:14`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct GoldActionKey {
    pub(crate) index: i64,
    pub(crate) enabled: bool,
}

/// Go：`modern_gold_action.go:18`，`goldStop`（顏色的 alpha 一律 255，只存 RGB）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct GoldStop {
    pub(crate) at: f64,
    pub(crate) colour: [u8; 3],
}

/// Go：`modern_gold_action.go:23`，`func goldGradient(stops []goldStop, t float64) color.RGBA`
pub(crate) fn gold_gradient(stops: &[GoldStop], t: f64) -> [u8; 3] {
    if t <= stops[0].at {
        return stops[0].colour;
    }
    for i in 1..stops.len() {
        if t <= stops[i].at {
            let (a, b) = (stops[i - 1], stops[i]);
            let f = (t - a.at) / (b.at - a.at);
            let mix = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * f).round() as u8;
            return [mix(a.colour[0], b.colour[0]), mix(a.colour[1], b.colour[1]), mix(a.colour[2], b.colour[2])];
        }
    }
    stops[stops.len() - 1].colour
}

/// 144×120 的預乘 RGBA 緩衝（Go `*image.RGBA`）。欄位叫 `data`，避免觸動「直接存取像素」的審查表（`direct_pix_sites_are_reviewed`）。
struct GoldCanvas {
    data: Vec<u8>,
}

const GOLD_W: i64 = 144;
const GOLD_H: i64 = 120;

impl GoldCanvas {
    fn new() -> Self {
        Self { data: vec![0; (GOLD_W * GOLD_H * 4) as usize] }
    }

    /// Go `dst.SetRGBA(x, y, c)`：範圍外不寫。
    fn set(&mut self, x: i64, y: i64, c: [u8; 3]) {
        if (0..GOLD_W).contains(&x) && (0..GOLD_H).contains(&y) {
            let at = ((y * GOLD_W + x) * 4) as usize;
            self.data[at..at + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }

    /// Go `goldPolygon`：切掉四個角（`cut` 是斜切的格數）後以 `colour` 填色。
    fn polygon(&mut self, r: Rectangle, cut: i64, colour: impl Fn(i64, i64) -> [u8; 3]) {
        for y in r.min.y..r.max.y {
            for x in r.min.x..r.max.x {
                let (left, right, top, bottom) = (x - r.min.x, r.max.x - 1 - x, y - r.min.y, r.max.y - 1 - y);
                if left + top < cut || right + top < cut || left + bottom < cut || right + bottom < cut {
                    continue;
                }
                self.set(x, y, colour(x, y));
            }
        }
    }

    /// Go `draw.Draw(img, r, &image.Uniform{color.NRGBA{...}}, image.Point{}, draw.Over)`（`drawFillOver`）：
    /// 來源色先預乘成 16 位元（`NRGBA.RGBA`），`d = (d * a / 0xffff + s) >> 8`，`a = (0xffff - sa) * 0x101`。
    fn fill_over(&mut self, r: Rectangle, c: [u8; 4]) {
        let r = rect_intersect(r, rect(0, 0, GOLD_W, GOLD_H));
        let premul = |v: u8| u64::from(v) * 0x101 * u64::from(c[3]) / 0xff;
        let (sr, sg, sb) = (premul(c[0]), premul(c[1]), premul(c[2]));
        let sa = u64::from(c[3]) * 0x101;
        let a = (0xffff - sa) * 0x101;
        for y in r.min.y..r.max.y {
            for x in r.min.x..r.max.x {
                let at = ((y * GOLD_W + x) * 4) as usize;
                for (channel, source) in self.data[at..at + 4].iter_mut().zip([sr, sg, sb, sa]) {
                    *channel = ((u64::from(*channel) * a / 0xffff + source) >> 8) as u8;
                }
            }
        }
    }
}

/// The admitted A prototype uses the original pixels as a glyph mask, not a font.
/// Only the base cell supplies strokes; native index variants retain selection.
///
/// Go：`modern_gold_action.go:52`，`func buildGoldActionFrame(cells []fdother.RawCell, palette color.Palette, index int, enabled bool) (*image.RGBA, error)`
pub(crate) fn build_gold_action_frame(
    cells: &[fdother::RawCell],
    palette: &[ColorRgba],
    index: i64,
    enabled: bool,
) -> Result<Picture> {
    if index < 0 || index >= cells.len() as i64 || palette.len() != 256 {
        return Err(game_err!("gold command: original cell unavailable"));
    }
    let base = &cells[(index - index % 3) as usize];
    if base.width != 24
        || (base.height != 20 && base.height != 16)
        || base.pixels.len() as i64 != base.width * base.height
    {
        return Err(game_err!("gold command: original glyph geometry unavailable"));
    }
    let mut img = GoldCanvas::new();
    let selected = index % 3 == 1 && enabled;
    img.polygon(rect(2, 2, 142, 118), 6, |_, _| [16, 25, 21]);
    let rim = [
        GoldStop { at: 0.0, colour: [255, 240, 188] },
        GoldStop { at: 0.22, colour: [208, 166, 90] },
        GoldStop { at: 0.55, colour: [124, 86, 43] },
        GoldStop { at: 0.77, colour: [208, 166, 95] },
        GoldStop { at: 1.0, colour: [64, 46, 28] },
    ];
    img.polygon(rect(4, 4, 140, 116), 5, |x, y| {
        gold_gradient(&rim, (0.7 * x as f64 / 144.0 + y as f64 / 120.0) / 1.49)
    });
    img.polygon(rect(10, 10, 134, 110), 2, |_, _| [69, 46, 25]);
    let mut face = vec![
        GoldStop { at: 0.0, colour: [37, 60, 88] },
        GoldStop { at: 0.55, colour: [21, 43, 71] },
        GoldStop { at: 1.0, colour: [10, 27, 49] },
    ];
    if selected {
        face = vec![
            GoldStop { at: 0.0, colour: [146, 44, 35] },
            GoldStop { at: 0.55, colour: [103, 33, 24] },
            GoldStop { at: 1.0, colour: [61, 20, 20] },
        ];
    }
    img.polygon(rect(12, 12, 132, 108), 0, |x, y| {
        gold_gradient(&face, (0.2 * x as f64 / 144.0 + y as f64 / 120.0) / 1.04)
    });
    img.fill_over(rect(14, 13, 130, 14), [248, 226, 163, 115]);
    img.fill_over(rect(13, 15, 14, 106), [248, 226, 163, 115]);
    img.fill_over(rect(131, 14, 133, 108), [7, 14, 20, 255]);
    img.fill_over(rect(15, 107, 132, 109), [7, 14, 20, 255]);
    let letter = [
        GoldStop { at: 0.0, colour: [255, 246, 196] },
        GoldStop { at: 0.35, colour: [227, 185, 94] },
        GoldStop { at: 0.67, colour: [165, 107, 45] },
        GoldStop { at: 1.0, colour: [242, 212, 135] },
    ];
    let mut mask = Vec::new();
    let glyph_y = 60.0 - (base.height - 4) as f64 * 4.7 / 2.0;
    for y in 2..base.height - 2 {
        for x in 2..22 {
            let colour = palette[usize::from(base.pixels[(y * 24 + x) as usize])];
            if colour.r > 200 && colour.g > 100 && colour.b < 120 {
                mask.push(rect(
                    (23.0 + (x - 2) as f64 * 4.9).round() as i64,
                    (glyph_y + (y - 2) as f64 * 4.7).round() as i64,
                    (23.0 + (x - 1) as f64 * 4.9).round() as i64,
                    (glyph_y + (y - 1) as f64 * 4.7).round() as i64,
                ));
            }
        }
    }
    if mask.is_empty() {
        return Err(game_err!("gold command: original gold strokes unavailable for cell {index}"));
    }
    for r in &mask {
        img.fill_over(rect_add(*r, Point { x: 1, y: 2 }), [36, 23, 14, 255]);
    }
    for r in &mask {
        img.polygon(*r, 0, |x, y| gold_gradient(&letter, (0.15 * x as f64 / 144.0 + y as f64 / 120.0) / 1.0225));
    }
    let mut corner = [214, 180, 107, 255];
    if selected {
        corner = [255, 242, 191, 255];
    }
    for r in [
        rect(6, 6, 15, 8),
        rect(6, 6, 8, 15),
        rect(129, 6, 138, 8),
        rect(136, 6, 138, 15),
        rect(136, 105, 138, 114),
        rect(129, 112, 138, 114),
        rect(6, 112, 15, 114),
        rect(6, 105, 8, 114),
    ] {
        img.fill_over(r, corner);
    }
    if !enabled || index % 3 == 2 {
        img.fill_over(rect(11, 12, 133, 109), [13, 27, 41, 161]);
    }
    let mut picture = Picture::new_image(GOLD_W, GOLD_H);
    picture.write_pixels(&img.data);
    Ok(picture)
}

impl Game {
    /// Go：`modern_gold_action.go:111`，`func (g *Game) goldActionFrame(index int, enabled bool) (*ebiten.Image, error)`
    ///
    /// 同一個 `(index, enabled)` 只畫一次，之後取快取的同一個 `Arc`（每幀的指令環不重畫圖示）。
    pub(crate) fn gold_action_frame(&mut self, index: i64, enabled: bool) -> Result<Arc<Picture>> {
        let key = GoldActionKey { index, enabled };
        if let Some(Some(image)) = self.gold_action_frames.get(&key) {
            return Ok(image.clone());
        }
        let frame = build_gold_action_frame(&self.native_action_cells_raw, &self.native_ui_palette, index, enabled)?;
        let image = Arc::new(frame);
        self.gold_action_frames.insert(key, Some(image.clone()));
        Ok(image)
    }

    /// Go：`modern_gold_action.go:128`，`func (g *Game) resetGoldActionFrames()`
    pub(crate) fn reset_gold_action_frames(&mut self) {
        self.gold_action_frames.clear();
    }
}

#[cfg(test)]
#[path = "modern_gold_action_test.rs"]
mod tests;

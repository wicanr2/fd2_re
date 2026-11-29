//! Go 來源：`remake/cmd/fd2/modern_hd_item_panel_values.go`（164 行）。
//!
//! #330 第六片：單位狀態面板上半部（223×86 的原生面板，六倍重繪）的標籤與血條。整備的狀態面板
//! （`prepareModernHDPreparationStatus`）用它；單位狀態與道具面板（#331）共用同一份。
//!
//! 偏離 Go 的地方：函式收 [`ItemPanelSource`]（借用，不複製素材）；`d.itemValues` 的凍結快取以 `frozen` 參數傳入；
//! 封印是 Rust 自己的位元組序列（只與自己比對）。字形點陣化用 [`paint_modern_battle_panel_ink`]（zeno，非 Go 的 `vector`）。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_item_panel_values.go:17`
///
/// `gpu` 由外殼上傳，Rust 不保留；`picture` 以 `Arc` 共用（外殼依位址決定要不要重傳貼圖）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDItemPanelValues {
    pub(crate) seal: [u8; 32],
    pub(crate) picture: Arc<Picture>,
}

/// Go：`modern_hd_item_panel_values.go:23`
struct ModernHDItemPanelLabel {
    text: &'static str,
    /// Native 320x200 coordinates, measured from entry20.
    rect: Rectangle,
}

/// Go：`modern_hd_item_panel_values.go:28`，`func modernHDItemPanelLabels() []modernHDItemPanelLabel`
fn modern_hd_item_panel_labels() -> [ModernHDItemPanelLabel; 12] {
    let l = |text, x0, y0, x1, y1| ModernHDItemPanelLabel { text, rect: rect(x0, y0, x1, y1) };
    [
        l("LV·", 139, 33, 157, 41),
        l("EX·", 139, 44, 157, 52),
        l("MU·", 138, 55, 157, 63),
        l("DX·", 99, 55, 117, 63),
        l("HIT·", 96, 67, 117, 75),
        l("EV·", 99, 79, 117, 87),
        l("AP·", 139, 67, 157, 75),
        l("DP·", 139, 79, 157, 87),
        l("HP·", 177, 32, 197, 40),
        l("MP·", 177, 51, 197, 59),
        l("/", 286, 41, 293, 49),
        l("/", 286, 59, 293, 67),
    ]
}

/// Go：`modern_hd_item_panel_values.go:40`，`func modernHDItemPanelValuesSeal(d *nativeUnitStatusData, palette color.Palette) [32]byte`
pub(crate) fn modern_hd_item_panel_values_seal(d: &ItemPanelSource<'_>, palette: &ColorPalette) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update((d.record.len() as u64).to_le_bytes());
    h.update(d.record);
    let upper = &d.assets.item_panel_upper;
    h.update(upper.width.to_le_bytes());
    h.update(upper.height.to_le_bytes());
    h.update((upper.pixels.len() as u64).to_le_bytes());
    h.update(&upper.pixels);
    for index in 23..=30 {
        let cell = d.raw_cell(index);
        h.update(cell.width.to_le_bytes());
        h.update(cell.height.to_le_bytes());
        h.update((cell.pixels.len() as u64).to_le_bytes());
        h.update(&cell.pixels);
    }
    for c in palette {
        h.update([c.r, c.g, c.b, c.a]);
    }
    h.finalize().into()
}

/// This is the existing signed native bar rule, clipped only at presentation.
///
/// Go：`modern_hd_item_panel_values.go:57`，`func modernHDItemPanelBarWidth(current, maximum int) int`
pub(crate) fn modern_hd_item_panel_bar_width(current: i64, maximum: i64) -> i64 {
    if current == 0 || maximum == 0 {
        return 0;
    }
    let length = (101 * current / maximum + 1).clamp(1, 102);
    (length + 1) * 6
}

/// Go：`modern_hd_item_panel_values.go:69`，`func prepareModernHDItemPanelValues(d *nativeUnitStatusData, palette color.Palette, f *Font) (*modernHDItemPanelValues, error)`
///
/// 簽名改寫：`frozen` 是 Go 的 `d.itemValues`。Go 的 `f.sf.GlyphIndex` 在字型沒有 `sf` 時 panic；Rust 當作字形不存在
/// （回 `missing label glyph`，失敗即關閉）。
pub(crate) fn prepare_modern_hd_item_panel_values(
    d: &ItemPanelSource<'_>,
    palette: &ColorPalette,
    f: Option<&mut Font>,
    frozen: Option<&Arc<ModernHDItemPanelValues>>,
) -> Result<Arc<ModernHDItemPanelValues>> {
    let upper = &d.assets.item_panel_upper;
    let Some(f) = f.filter(|_| {
        d.record.len() == 80
            && palette.len() == 256
            && upper.width == 223
            && upper.height == 86
            && upper.pixels.len() == 223 * 86
    }) else {
        return Err(GameError::new("modern HD item values: source unavailable"));
    };
    let seal = modern_hd_item_panel_values_seal(d, palette);
    if let Some(frozen) = frozen {
        if frozen.seal != seal {
            return Err(GameError::new("modern HD item values: changed frozen source"));
        }
        return Ok(frozen.clone());
    }
    for i in 23..=30 {
        let cell = d.raw_cell(i);
        if cell.width != 1 || cell.height != 5 || cell.pixels.len() != 5 {
            return Err(game_err!("modern HD item values: bar cell{i} unavailable"));
        }
    }
    let rgba = |index: u8| -> Result<ColorRgba> {
        let c = palette[usize::from(index)];
        if c.a != 255 {
            return Err(GameError::new("modern HD item values: translucent source"));
        }
        Ok(ColorRgba { r: c.r, g: c.g, b: c.b, a: 255 })
    };
    // Entry13 belongs to dialogue. Entry20 has its own panel background.
    let background = upper.pixels[70 * 223 + 100];
    let indices =
        [background, upper.pixels[224], d.raw_cell(24).pixels[1], d.raw_cell(27).pixels[1], d.raw_cell(29).pixels[1]];
    let mut colors = [ColorRgba::default(); 5];
    for (color, index) in colors.iter_mut().zip(indices) {
        *color = rgba(index)?;
    }
    let mut canvas = Picture::new_image(223 * 6, 86 * 6);
    let labels = modern_hd_item_panel_labels();
    for label in &labels {
        let glyphs_ok =
            f.sf.as_ref()
                .zip(f.measure.0.as_ref())
                .is_some_and(|(sf, measure)| label.text.chars().all(|ch| measure.has_glyph(sf, ch)));
        if !glyphs_ok {
            return Err(GameError::new("modern HD item values: missing label glyph"));
        }
    }
    let local = |r: Rectangle| {
        let r = rect(r.min.x - 92, r.min.y - 7, r.max.x - 92, r.max.y - 7);
        rect(r.min.x * 6, r.min.y * 6, r.max.x * 6, r.max.y * 6)
    };
    for label in &labels {
        let r = local(label.rect);
        canvas.sub_image_mut(r).fill(colors[0]);
        let mut ink = ColorRgba::default();
        let mut best = -1i64;
        for y in label.rect.min.y..label.rect.max.y {
            for x in label.rect.min.x..label.rect.max.x {
                let index = upper.pixels[((y - 7) * 223 + x - 92) as usize];
                if index == background {
                    continue;
                }
                let c = rgba(index)?;
                let brightness = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                if brightness > best {
                    (ink, best) = (c, brightness);
                }
            }
        }
        if best < 0 {
            return Err(GameError::new("modern HD item values: source label unavailable"));
        }
        paint_modern_battle_panel_ink(&mut canvas, f, label.text, r, 48, ink)?;
    }
    for (i, y) in [33i64, 52].into_iter().enumerate() {
        canvas.sub_image_mut(local(rect(197, y - 1, 302, y + 6))).fill(colors[0]);
        let r = local(rect(198, y, 301, y + 5));
        canvas.sub_image_mut(r).fill(colors[4]);
        let offset = 64 + i * 4;
        let word = |at: usize| i64::from(i16::from_le_bytes([d.record[at], d.record[at + 1]]));
        let (current, maximum) = (word(offset), word(offset + 2));
        let width = modern_hd_item_panel_bar_width(current, maximum);
        if width != 0 {
            canvas.sub_image_mut(rect(r.min.x, r.min.y, r.min.x + width, r.max.y)).fill(colors[2 + i]);
        }
        for edge in [
            rect(r.min.x, r.min.y, r.max.x, r.min.y + 1),
            rect(r.min.x, r.max.y - 1, r.max.x, r.max.y),
            rect(r.min.x, r.min.y, r.min.x + 1, r.max.y),
            rect(r.max.x - 1, r.min.y, r.max.x, r.max.y),
        ] {
            canvas.sub_image_mut(edge).fill(colors[1]);
        }
    }
    Ok(Arc::new(ModernHDItemPanelValues { seal, picture: Arc::new(canvas) }))
}

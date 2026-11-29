//! Go 來源：`remake/cmd/fd2/modern_hd_item_row_labels.go`（145 行）。
//!
//! #331 第一片：單位狀態與道具面板下半部（310×99 的原生面板，六倍重繪）的物品列「+AP／+DP／+HP／+MP」標籤與指令列
//! 「-MP」標籤。型別 [`ModernHDItemRowLabels`] 在 `modern_hd_item_panel_icons.rs`（#330 第六片起，圖示載入器要用）。
//!
//! 偏離 Go 的地方：函式收 [`ItemPanelSource`]（借用，不複製素材）；`d.rowLabels` 的凍結快取以 `frozen` 參數傳入；
//! 封印是 Rust 自己的位元組序列（只與自己比對）；Go 以 `map[int]string` 迭代標籤，順序不定，Rust 依索引遞增
//! （只影響同時有兩個來源格不符時回報哪一個）。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_item_row_labels.go:22`
struct ModernHDItemRowLabel {
    source: i64,
    rect: Rectangle,
}

/// 標籤文字（Go 區域變數 `labels`）。
const ROW_LABELS: [(i64, &str); 5] = [(64, "+AP"), (65, "+DP"), (66, "+HP"), (67, "+MP"), (92, "-MP")];

fn row_label_text(source: i64) -> &'static str {
    ROW_LABELS.iter().find(|(index, _)| *index == source).map_or("", |(_, text)| text)
}

/// Go：`modern_hd_item_row_labels.go:27`，`func modernHDItemRowLabelsSeal(d *nativeUnitStatusData, palette color.Palette) [32]byte`
pub(crate) fn modern_hd_item_row_labels_seal(d: &ItemPanelSource<'_>, palette: &ColorPalette) -> [u8; 32] {
    let mut h = Sha256::new();
    for part in [d.record, d.item_rows] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    h.update((d.command_ids.len() as u64).to_le_bytes());
    for id in d.command_ids {
        h.update(id.to_le_bytes());
    }
    h.update((d.command_book.len() as u64).to_le_bytes());
    for record in d.command_book {
        for value in [
            record.id,
            record.damage,
            record.hit,
            record.selection_mode,
            record.effect_mode,
            record.mp_cost,
            record.target_code,
        ] {
            h.update(value.to_le_bytes());
        }
    }
    let bottom = &d.assets.item_panel_bottom;
    h.update(bottom.width.to_le_bytes());
    h.update(bottom.height.to_le_bytes());
    h.update((bottom.pixels.len() as u64).to_le_bytes());
    h.update(&bottom.pixels);
    for (index, _) in ROW_LABELS {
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

/// Go：`modern_hd_item_row_labels.go:39`，`func prepareModernHDItemRowLabels(d *nativeUnitStatusData, palette color.Palette, f *Font) (*modernHDItemRowLabels, error)`
///
/// 簽名改寫：`frozen` 是 Go 的 `d.rowLabels`。Go 的 `f.sf.GlyphIndex` 在字型沒有 `sf` 時 panic；Rust 當作字形不存在
/// （回 `missing glyph`，失敗即關閉）。
pub(crate) fn prepare_modern_hd_item_row_labels(
    d: &ItemPanelSource<'_>,
    palette: &ColorPalette,
    f: Option<&mut Font>,
    frozen: Option<&Arc<ModernHDItemRowLabels>>,
) -> Result<Arc<ModernHDItemRowLabels>> {
    let bottom = &d.assets.item_panel_bottom;
    let Some(f) = f.filter(|_| {
        d.record.len() == 80
            && palette.len() == 256
            && bottom.width == 310
            && bottom.height == 99
            && bottom.pixels.len() == 310 * 99
    }) else {
        return Err(GameError::new("modern HD row labels: source unavailable"));
    };
    let seal = modern_hd_item_row_labels_seal(d, palette);
    if let Some(frozen) = frozen {
        if frozen.seal != seal {
            return Err(GameError::new("modern HD row labels: changed frozen source"));
        }
        return Ok(frozen.clone());
    }
    let background = bottom.pixels[70 * 310 + 100];
    for (index, text) in ROW_LABELS {
        let cell = d.raw_cell(index);
        let width = if index == 92 { 20 } else { 21 };
        if cell.width != width
            || cell.height != 8
            || cell.pixels.len() as i64 != width * 8
            || cell.pixels[0] != background
        {
            return Err(game_err!("modern HD row labels: source cell{index} differs"));
        }
        let glyphs_ok =
            f.sf.as_ref()
                .zip(f.measure.0.as_ref())
                .is_some_and(|(sf, measure)| text.chars().all(|ch| measure.has_glyph(sf, ch)));
        if !glyphs_ok {
            return Err(GameError::new("modern HD row labels: missing glyph"));
        }
    }
    let cells = battle::native_item_selector_cells(d.record, 0, -1, d.item_rows)?;
    let mut items = Vec::new();
    let mut commands = Vec::new();
    for cell in &cells {
        if cell.has_stat_value && (64..=67).contains(&cell.stat_icon) {
            let (x, y) = (cell.label_x + 68, cell.label_y + 4);
            items.push(ModernHDItemRowLabel { source: cell.stat_icon, rect: rect(x, y, x + 21, y + 8) });
        }
    }
    for (i, &id) in d.command_ids.iter().enumerate() {
        let known =
            usize::try_from(id).ok().and_then(|at| d.command_book.get(at)).is_some_and(|record| record.id == id);
        if !known {
            return Err(GameError::new("modern HD row labels: command source unavailable"));
        }
        let i = i as i64;
        let (x, y) = (68 + 100 * (i / 4), 108 + 22 * (i % 4));
        commands.push(ModernHDItemRowLabel { source: 92, rect: rect(x, y, x + 20, y + 8) });
    }
    let mut paint = |fields: &[ModernHDItemRowLabel]| -> Result<Option<Arc<ModernHDItemPanelValues>>> {
        if fields.is_empty() {
            return Ok(None);
        }
        let mut canvas = Picture::new_image(310 * 6, 99 * 6);
        let rgba = |index: u8| -> Result<ColorRgba> {
            let c = palette[usize::from(index)];
            if c.a != 255 {
                return Err(GameError::new("modern HD row labels: translucent source"));
            }
            Ok(ColorRgba { r: c.r, g: c.g, b: c.b, a: 255 })
        };
        let bg = rgba(background)?;
        for field in fields {
            if !rect_in(field.rect, rect(5, 94, 315, 193)) {
                return Err(GameError::new("modern HD row labels: field outside source panel"));
            }
            let local = rect(field.rect.min.x - 5, field.rect.min.y - 94, field.rect.max.x - 5, field.rect.max.y - 94);
            let r = rect_mul(local, 6);
            canvas.sub_image_mut(r).fill(bg);
            let (mut ink, mut best) = (ColorRgba::default(), -1i64);
            for &index in &d.raw_cell(field.source).pixels {
                if index == background {
                    continue;
                }
                let c = rgba(index)?;
                let brightness = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                if brightness > best {
                    (ink, best) = (c, brightness);
                }
            }
            if best < 0 {
                return Err(GameError::new("modern HD row labels: source ink unavailable"));
            }
            paint_modern_battle_panel_ink(&mut canvas, f, row_label_text(field.source), r, 48, ink)?;
        }
        Ok(Some(Arc::new(ModernHDItemPanelValues { seal, picture: Arc::new(canvas) })))
    };
    let item_art = paint(&items)?;
    let command_art = paint(&commands)?;
    Ok(Arc::new(ModernHDItemRowLabels { seal, items: item_art, commands: command_art }))
}

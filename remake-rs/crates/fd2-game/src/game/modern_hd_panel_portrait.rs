//! Go 來源：`remake/cmd/fd2/modern_hd_panel_portrait.go`（37 行）。
//!
//! #331 第一片：單位狀態與道具面板的 HD 頭像。原生面板以記錄位元組 +7 選 DATO；每個來源裁切跟著它實際的
//! memmove 目的地，包括部分進入的情形。圖層由 `modern_hd_presentation.rs` 的 `append_panel_portrait_layers` 畫。

use super::*;

impl Game {
    /// The native item/status panels select DATO with raw record byte +7. Each
    /// source crop follows its actual memmove destination, including partial entry.
    ///
    /// Go：`modern_hd_panel_portrait.go:11`，`func (g *Game) addModernHDPanelPortrait(record []byte, regions []battle.NativeItemPanelRegion)`
    pub(crate) fn add_modern_hd_panel_portrait(&mut self, record: &[u8], regions: &[battle::NativeItemPanelRegion]) {
        let Some(set) = self.modern_story_portraits.as_ref().filter(|set| set.has_hd) else {
            return;
        };
        if record.len() != 80 {
            return;
        }
        let layout = battle::native_item_panel_base_layout_for();
        let Some(portrait) = set.portraits.get(&i64::from(record[layout.portrait_record_offset as usize])) else {
            return;
        };
        if portrait.hd_image.is_none() {
            return;
        }
        let (x, y) = (layout.portrait_destination.x, layout.portrait_destination.y);
        let base = rect(x * 2, y * 2, (x + 80) * 2, (y + 80) * 2);
        let mut overlays = Vec::new();
        for region in regions {
            if !region.enabled || region.width <= 0 || region.height <= 0 {
                continue;
            }
            let source = rect(
                region.source_x * 2,
                region.source_y * 2,
                (region.source_x + region.width) * 2,
                (region.source_y + region.height) * 2,
            );
            let visible = rect_intersect(source, base);
            if rect_empty(&visible) {
                continue;
            }
            let offset = Point { x: (region.dest_x - region.source_x) * 2, y: (region.dest_y - region.source_y) * 2 };
            overlays.push(ModernHDOverlay {
                portrait: Some(portrait.clone()),
                rect: rect_add(base, offset),
                clip: rect_add(visible, offset),
                mirror_x: false,
            });
        }
        self.modern_hd_panel_portraits.extend(overlays);
    }
}

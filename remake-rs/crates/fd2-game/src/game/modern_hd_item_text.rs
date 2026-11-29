//! Go 來源：`remake/cmd/fd2/modern_hd_item_text.go`（119 行）。
//!
//! #331 第一片：道具面板的 HD 文字快照（`nativeItemPanelTextData`）、HD 重合成與被不透明面板蓋住的文字裁切。
//!
//! 偏離 Go 的地方：`publishNativeItemPanelPixels` 在 Go 複製整個結構再換指標，Rust 就地改選取值（沒有其他持有者）；
//! `composeModernHDItemPanel` 暫時取出 `nativeItemPanelText`（它的 HD 凍結快取要寫回），用完放回。

use super::*;

pub(crate) const NATIVE_SHOP_EQUIP_PANEL_MODE: &str = "equip_panel";

/// Go：`modern_hd_item_text.go:11`，`const nativeItemPortraitDirectory = "portraits"`
pub(crate) const NATIVE_ITEM_PORTRAIT_DIRECTORY: &str = "portraits";

/// 與成功發布的像素面板共用輸入快照，選取值為原始八格索引。
///
/// Go：`modern_hd_item_text.go:15`
///
/// 不 derive `Debug`／`PartialEq`：`NativeUnitStatusData` 帶的面板素材沒有實作。
#[derive(Clone, Default)]
pub(crate) struct NativeItemPanelTextData {
    pub(crate) data: NativeUnitStatusData,
    pub(crate) selected_raw_slot: i64,
}

/// Go：`modern_hd_item_text.go:20`，`func prepareNativeItemPanelText(record []byte, assets battle.NativeItemPanelDataAssets, rows []byte) (*nativeItemPanelTextData, bool)`
///
/// 簽名改寫：`assets` 借用（Go 傳值，素材欄位共用）；回 `None` 對應 `ok=false`。
pub(crate) fn prepare_native_item_panel_text(
    record: &[u8],
    assets: &battle::NativeItemPanelDataAssets,
    rows: &[u8],
) -> Option<NativeItemPanelTextData> {
    if record.len() != 80 {
        return None;
    }
    let mut art = vec![0u8; 64000];
    battle::render_native_item_panel_base_resources(
        &separated_asset_path(""),
        &separated_asset_path(NATIVE_ITEM_PORTRAIT_DIRECTORY),
        i64::from(record[7]),
        &mut art,
    )
    .ok()?;
    Some(NativeItemPanelTextData {
        data: NativeUnitStatusData {
            record: record.to_vec(),
            base: art,
            assets: assets.clone(),
            item_rows: rows.to_vec(),
            ..Default::default()
        },
        selected_raw_slot: -1,
    })
}

/// Go：`modern_hd_full_reward.go:273`，`func modernHDSubtractRect(r, cut image.Rectangle) []image.Rectangle`
///
/// 從 `r` 挖掉 `cut`，回上、下、左、右四塊（空的不回）；不相交回 `r` 本身。
pub(crate) fn modern_hd_subtract_rect(r: Rectangle, cut: Rectangle) -> Vec<Rectangle> {
    let i = rect_intersect(r, cut);
    if rect_empty(&i) {
        return vec![r];
    }
    [
        rect(r.min.x, r.min.y, r.max.x, i.min.y),
        rect(r.min.x, i.max.y, r.max.x, r.max.y),
        rect(r.min.x, i.min.y, i.min.x, i.max.y),
        rect(i.max.x, i.min.y, r.max.x, i.max.y),
    ]
    .into_iter()
    .filter(|part| !rect_empty(part))
    .collect()
}

impl Game {
    /// Go：`modern_hd_item_text.go:30`，`func (g *Game) publishNativeItemPanelPixels(pixels []byte, selected int) bool`
    pub(crate) fn publish_native_item_panel_pixels(&mut self, pixels: &[u8], selected: i64) -> bool {
        if !self.set_native_item_panel_pixels(pixels) {
            return false;
        }
        if let Some(text) = self.native_item_panel_text.as_mut() {
            text.selected_raw_slot = selected;
        }
        true
    }

    /// Go：`modern_hd_item_text.go:45`，`func (g *Game) composeModernHDItemPanel() (*ebiten.Image, []modernHDTextRun, bool)`
    ///
    /// HD 文字層開著時以擷取字型重合成道具面板（索引色畫格，色盤 0 不透明），回面板貼圖與擷取的文字列。
    pub(crate) fn compose_modern_hd_item_panel(&mut self) -> Option<(Picture, Vec<ModernHDTextRun>)> {
        if self.modern_hd_text.is_none() || self.font.is_none() {
            return None;
        }
        let mut text = self.native_item_panel_text.take()?;
        let result = self.compose_modern_hd_item_panel_for(&mut text);
        self.native_item_panel_text = Some(text);
        result
    }

    fn compose_modern_hd_item_panel_for(
        &mut self,
        text: &mut NativeItemPanelTextData,
    ) -> Option<(Picture, Vec<ModernHDTextRun>)> {
        if text.data.base.len() != 64000 {
            return None;
        }
        let palette = self.native_ui_palette.clone();
        if !self.ensure_modern_hd_item_panel_chrome(&mut text.data, &palette) {
            return None;
        }
        let capture = ModernHDIndexedText::new(palette.clone());
        let previous = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
        self.font.as_mut().unwrap().indexed_hd = Some(capture.clone());
        let assets = self.modern_hd_church_item_assets(text.data.assets.clone());
        let mut pixels = text.data.base.clone();
        let rendered = battle::render_native_item_panel_data(&assets, &text.data.record, &mut pixels).is_ok()
            && battle::render_native_item_panel_rows(
                &assets,
                &text.data.record,
                text.selected_raw_slot,
                &text.data.item_rows,
                &mut pixels,
            )
            .is_ok();
        self.font.as_mut().unwrap().indexed_hd = previous;
        if !rendered || palette.len() < 256 {
            return None;
        }
        let mut palette = palette;
        palette[0] = ColorRgba { r: 0, g: 0, b: 0, a: 0xff };
        let picture = Picture::from_indexed(&indexed_frame(320, 200, &pixels, palette));
        let runs = capture.lock().runs.clone();
        Some((picture, runs))
    }

    /// 拆分裁切矩形，保留不透明面板外部的文字，不以整句丟棄代替遮蔽。
    ///
    /// Go：`modern_hd_item_text.go:76`，`func (g *Game) clearModernHDTextRegion(covered image.Rectangle)`
    pub(crate) fn clear_modern_hd_text_region(&mut self, covered: Rectangle) {
        let Some(text) = self.modern_hd_text.as_mut() else {
            return;
        };
        if rect_empty(&covered) {
            return;
        }
        let cut = rect(covered.min.x / 2, covered.min.y / 2, covered.max.x / 2, covered.max.y / 2);
        let mut panels = Vec::new();
        for panel in std::mem::take(&mut text.panels) {
            let mut visible = panel.rect;
            if !rect_empty(&panel.clip) {
                visible = rect_intersect(visible, panel.clip);
            }
            for outside in modern_hd_subtract_rect(visible, cut) {
                let mut part = panel.clone();
                part.clip = outside;
                panels.push(part);
            }
        }
        text.panels = panels;
        let mut kept = Vec::new();
        for run in text.runs.to_vec() {
            let run = run.freeze_layout();
            let mut clip = run.clip;
            if rect_empty(&clip) {
                clip = rect(0, 0, LOGICAL_W, LOGICAL_H);
            }
            let overlap = rect_intersect(clip, covered);
            if rect_empty(&overlap) {
                kept.push(run);
                continue;
            }
            for outside in [
                rect(clip.min.x, clip.min.y, clip.max.x, overlap.min.y),
                rect(clip.min.x, overlap.max.y, clip.max.x, clip.max.y),
                rect(clip.min.x, overlap.min.y, overlap.min.x, overlap.max.y),
                rect(overlap.max.x, overlap.min.y, clip.max.x, overlap.max.y),
            ] {
                if !rect_empty(&outside) {
                    let mut copy = run.clone();
                    copy.clip = outside;
                    kept.push(copy);
                }
            }
        }
        text.runs.replace(kept);
    }
}

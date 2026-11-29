//! Go 來源：`remake/cmd/fd2/modern_hd_church_fee_currency.go`（88 行）。
//!
//! #330 第四片：教會復活清單的費用 `$` 圖示。圖示取自 `uiPanelIcons[15]`（與物品列共用）；主題載入器未移植，
//! 見 `modern_hd_service_icons.rs`。

use super::*;

/// Go：`modern_hd_church_fee_currency.go:15`
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeChurchFeeCurrency {
    pub(crate) cell: fdother::RawCell,
    pub(crate) count: i64,
}

impl NativeChurchFeeCurrency {
    /// Go：`modern_hd_church_fee_currency.go:20`，`func (s *nativeChurchFeeCurrency) placements(frame []byte) ([]image.Point, bool)`
    ///
    /// 每一列費用旁的原生 `$` 圖格必須與畫格逐位元組相同才回放置點。
    pub(crate) fn placements(&self, frame: &[u8]) -> Option<Vec<Point>> {
        if frame.len() != 64000
            || self.count < 1
            || self.count > 3
            || self.cell.width != 6
            || self.cell.height != 8
            || self.cell.pixels.len() != 48
        {
            return None;
        }
        if sha256_hex(&self.cell.pixels) != "99dc9cc4c66cc7eb8d41176489540835171ce49d29808888646235abebc9734b" {
            return None;
        }
        let mut origins = Vec::new();
        for i in 0..self.count {
            let origin = Point { x: 220, y: 125 + 26 * i };
            for y in 0..8i64 {
                let at = ((origin.y + y) * 320 + origin.x) as usize;
                if frame[at..at + 6] != self.cell.pixels[(y * 6) as usize..((y + 1) * 6) as usize] {
                    return None;
                }
            }
            origins.push(origin);
        }
        Some(origins)
    }
}

impl Game {
    /// Go：`modern_hd_church_fee_currency.go:44`，`func (g *Game) prepareNativeChurchFeeCurrency(frame []byte) *nativeChurchFeeCurrency`
    pub(crate) fn prepare_native_church_fee_currency(&self, frame: &[u8]) -> Option<NativeChurchFeeCurrency> {
        let node = self.camp.as_ref()?.node()?;
        let class_ui = self.native_class_ui.as_ref()?;
        if node.r#type != "church"
            || self.church_mode != "revive"
            || self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
            || self.help_visible
            || self.transient_ui
            || self.native_player_status.is_some()
            || self.native_full_dac_black
            || self.native_full_dac_white
        {
            return None;
        }
        let (start, visible) = campaign::native_three_row_window(
            self.church_ids.len() as i64,
            self.church_sel,
            self.church_vertical_start,
        );
        if start != self.church_vertical_start {
            return None;
        }
        let source = NativeChurchFeeCurrency { cell: class_ui.price_cell.clone(), count: visible };
        source.placements(frame)?;
        Some(source)
    }

    /// Go：`modern_hd_church_fee_currency.go:70`，`func (g *Game) appendModernHDChurchFeeCurrency(frame []byte)`
    ///
    /// 未移植（blocked：同 `append_modern_hd_facility_item_rows`）。Go 在主題沒有 10 張面板圖示時
    /// `prepareModernHDFacilityItemRows` 回 nil、不放任何圖示；Rust 的主題沒有 `ui_panel_icons`，與那種主題相同。
    /// 清冊宣告了圖示而現在是教會復活清單時，失敗即關閉。
    pub(crate) fn append_modern_hd_church_fee_currency(&mut self, frame: &[u8]) {
        let _ = frame;
        if self.modern_hd_text.is_none() {
            return;
        }
        let revive_list = self.camp.as_ref().and_then(|camp| camp.node()).is_some_and(|node| node.r#type == "church")
            && self.church_mode == "revive";
        if let Some(set) = self.interface_asset_theme()
            && revive_list
        {
            self.guard_unloaded_ui_icons(set);
            if set.ui_panel_icons.len() == 10 {
                todo!(
                    "r6:modern_hd_church_fee_currency.go:appendModernHDChurchFeeCurrency（面板圖示在主題裡，費用圖示放置尚未移植）"
                );
            }
        }
    }
}

//! Go 來源：`remake/cmd/fd2/modern_hd_church_fee_currency.go`（88 行）。
//!
//! #330 第四片：教會復活清單的費用 `$` 圖示。圖示取自 `uiPanelIcons[15]`（與物品列共用）；主題載入器未移植，
//! 見 `modern_hd_service_icons.rs`。

use super::*;

impl Game {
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

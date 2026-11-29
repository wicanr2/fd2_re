//! Go 來源：`remake/cmd/fd2/modern_hd_facility_item_rows.go`（316 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// Go：`modern_hd_facility_item_rows.go:36`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDFacilityItemRows {}

impl Game {
    /// The original ??? marker, names, numbers and transaction state remain owned
    /// by RenderNativeFacilityItemRows and its existing text/decimal adapters.
    ///
    /// Go：`modern_hd_facility_item_rows.go:300`，`func (g *Game) appendModernHDFacilityItemRows(frame []byte)`
    ///
    /// 未移植（blocked：`set.uiPanelIcons` 的主題載入器還沒有）。Go 在主題沒有 10 張面板圖示時，
    /// `prepareModernHDFacilityItemRows` 回 nil，函式不放任何圖示；Rust 的主題沒有 `ui_panel_icons`，與那種主題相同，
    /// 所以這裡什麼都不做。清冊宣告了圖示、目前又是物品列畫面（商店購買、販賣、轉讓物品，教會轉讓物品）時，
    /// 失敗即關閉。
    pub(crate) fn append_modern_hd_facility_item_rows(&mut self, frame: &[u8]) {
        let _ = frame;
        if self.modern_hd_text.is_none() {
            return;
        }
        let item_row_screen = match self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.as_str()) {
            Some("shop") => matches!(self.native_shop_mode.as_str(), "purchase" | "sell_items" | "transfer_items"),
            Some("church") => self.church_mode == "transfer_item",
            _ => false,
        };
        if let Some(set) = self.interface_asset_theme()
            && item_row_screen
        {
            self.guard_unloaded_ui_icons(set);
            if set.ui_panel_icons.len() == 10 {
                todo!(
                    "r6:modern_hd_facility_item_rows.go:appendModernHDFacilityItemRows（面板圖示在主題裡，物品列放置尚未移植）"
                );
            }
        }
    }
}

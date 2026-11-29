//! Go 來源：`remake/cmd/fd2/modern_hd_facility_text.go`（147 行）。
//!
//! 骨架：Go 檔的 5 個函式中產生 2 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

impl Game {
    /// A caller uses this only around a fresh composition, then publishes the
    /// returned runs alongside that exact frame. Cached animation frames need their
    /// own explicit descriptors and must not use this adapter.
    ///
    /// Go：`modern_hd_facility_text.go:17`，`func (g *Game) modernHDFacilityFont(source *fdtxt.Font, capture *modernHDIndexedText) *fdtxt.Font`
    /// Go 第 1 個回傳值是指向參數 `source` 的指標；骨架回傳擁有的值，移植時再決定借用方式。
    pub(crate) fn modern_hd_facility_font(
        &mut self,
        source: Option<&fdtxt::Font>,
        capture: Option<&mut ModernHDIndexedText>,
    ) -> Option<fdtxt::Font> {
        if self.modern_hd_text.is_none() || self.font.is_none() || source.is_none() || capture.is_none() {
            return source.cloned();
        }
        // Go 以 `source.WithNativePresenter` 換上記錄 HD 文字的 presenter：以 `sfnt.GlyphIndex` 檢查字形、
        // 在繪字時把文字列寫回 `capture`。presenter 是 `Arc<dyn Fn>`，要寫回 `capture` 須改成共享擷取狀態，
        // 屬於 HD 文字層。
        todo!("R6: modern_hd_facility_text.go:modernHDFacilityFont（HD 文字擷取 presenter）")
    }

    /// Go：`modern_hd_facility_text.go:62`，`func (g *Game) beginModernHDFacilityText() (*modernHDIndexedText, func())`
    pub(crate) fn begin_modern_hd_facility_text(
        &mut self,
    ) -> (Option<ModernHDIndexedText>, Option<Box<dyn FnMut(&mut Game) + Send>>) {
        if self.modern_hd_text.is_none() || self.font.is_none() || self.native_class_ui.is_none() {
            return (None, Some(Box::new(|_: &mut Game| {})));
        }
        // Go 建立擷取、把 `nativeClassUI` 換成字型改用 `modernHDFacilityFont` 的複本，回傳換回的收尾。
        todo!("R6: modern_hd_facility_text.go:beginModernHDFacilityText（HD 文字擷取）")
    }
}

// ---- R5 階段 2 r5c：HD 檔的忠實模式路徑（`PORTING.json` 狀態維持 `r6`）----

impl Game {
    /// Go：`modern_hd_facility_text.go:74`，`func (g *Game) drawModernHDFacilityFrame(screen *ebiten.Image, compose func() ([]byte, bool), digits bool) bool`
    ///
    /// R5 階段 2 r5c：酒店（`drawNativeHotel`）的呈現出口。#330 第一片起移植 HD 美術（F2）分支：
    /// `drawModernHDStableFacilityScene` 在主題帶配對場景時以 HD 場景呈現並回傳畫格，之後
    /// `appendModernHDFacilityPortrait` 補靜態 HD 頭像；否則 `compose` 後 `presentNativeClassFrame`。
    /// `beginModernHDFacilityText` 在 `modernHDText` 為 nil 時回 nil 擷取，`drawModernHDFacilityRosterUnderlay`（#330 第二片
    /// 已移植）的名冊底圖只認 shop／church 擁有者（`modernFacilityRosterSource`），酒店永遠沒有；`appendModernHDFacilityDialogue`／
    /// `ServiceIcons`／`ItemRows`／`ChurchFeeCurrency` 在 `modernHDText` 為 nil 時不做事。HD 文字擷取、HD 數字與
    /// HD 文字層 `todo!("r6:…")`（#330 下一片）。
    ///
    /// 簽名改寫：`compose` 會被呼叫三次（兩次標記通道、一次實畫），收 `FnMut`。Go 的 `defer restore()` 在每條
    /// return 路徑最後執行，這裡在兩個出口各呼叫一次。
    pub(crate) fn draw_modern_hd_facility_frame(
        &mut self,
        screen: &mut Picture,
        mut compose: impl FnMut(&mut Game) -> (Vec<u8>, bool),
        digits: bool,
    ) -> bool {
        let (mut capture, restore) = self.begin_modern_hd_facility_text();
        if capture.is_some() {
            let _ = digits;
            todo!("r6:modern_hd_facility_text.go:drawModernHDFacilityFrame（HD 文字擷取與 HD 數字）");
        }
        let (mut frame, hd_scene) = self.draw_modern_hd_stable_facility_scene(screen, &mut compose, capture.as_mut());
        if !hd_scene {
            let (composed, ok) = compose(self);
            if !ok {
                if let Some(mut restore) = restore {
                    restore(self);
                }
                return false;
            }
            frame = composed;
            self.present_native_class_frame(screen, &frame);
        } else {
            self.append_modern_hd_facility_portrait(&frame);
        }
        // 酒店沒有名冊（`modernFacilityRosterSource` 的擁有者只認 shop、church），計畫為 nil，只清 `facilityRosterHD`；
        // 商店與教會的名冊底圖由各自的繪圖函式呼叫（`draw_native_shop_service`、`draw_native_church_service`）。
        self.draw_modern_hd_facility_roster_underlay(screen, &frame);
        if self.modern_hd_text.is_some() {
            todo!("r6:modern_hd_facility_text.go:drawModernHDFacilityFrame 的 HD 文字層（appendModernHDFacility*）");
        }
        if let Some(mut restore) = restore {
            restore(self);
        }
        true
    }
}

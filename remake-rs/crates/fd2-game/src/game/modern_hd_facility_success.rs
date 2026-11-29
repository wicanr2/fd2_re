//! Go 來源：`remake/cmd/fd2/modern_hd_facility_success.go`（327 行）。
//!
//! 骨架：Go 檔的 7 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #330 第一片只移植美術層的補丁圖層（`drawModernHDFacilitySuccessPatch`）。`bindModernFacilitySuccessTimeline`、
//! `drawModernHDFacilitySuccess` 等播放與繫結函式依賴 HD 文字擷取（`captureModernFacilityConfirmationSource`），
//! 屬 #330 下一片。

use super::*;

/// Go：`modern_hd_facility_success.go:16`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeFacilitySuccessPresentation {
    pub(crate) owner: String,
    pub(crate) resource: i64,
    pub(crate) variant: i64,
    pub(crate) last_draw: Option<ModernChurchConfirmationDraw>,
}

/// Go：`modern_hd_facility_success.go:27`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeFacilitySuccessStep {
    pub(crate) presentation: Option<NativeFacilitySuccessPresentation>,
    /// Go 與 `stage` 同列宣告，註解見該欄位。
    pub(crate) delta: i64,
}

/// 成功演出把補丁頭像貼在場景上（`modernFacilitySceneOverlay.success`），`delta > 0` 時加白。
///
/// Go：`modern_hd_facility_success.go:313`，`func drawModernHDFacilitySuccessPatch(target modernHDImageTarget, geometry ebiten.GeoM, overlay *modernHDOverlay, delta int)`
///
/// 簽名改寫：回傳一個 [`FacilityDraw`]（`Scale(1/3)`＋`Translate(overlay.rect.Min)`，`ColorM.Translate(d, d, d, 0)`，
/// `d = delta/63`），由 `append_facility_scene_layers` 轉成外殼圖層。Go 對沒有 HD 影像的補丁會 nil 解參考而 panic；
/// Rust 不畫（`None`）。
pub(crate) fn draw_modern_hd_facility_success_patch(overlay: &ModernHDOverlay, delta: i64) -> Option<FacilityDraw> {
    let image = overlay.portrait.as_ref()?.hd_image.clone()?;
    let region = image.bounds();
    let add = if delta > 0 { (delta as f64 / 63.0 * 255.0) as f32 } else { 0.0 };
    Some(FacilityDraw { image, region, origin: (overlay.rect.min.x as f64, overlay.rect.min.y as f64), add })
}

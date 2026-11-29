//! Go 來源：`remake/cmd/fd2/modern_hd_town_transition.go`（127 行）。
//!
//! 只移植離城轉場的幾何與變暗（`geometry`、`darken`），設施場景的圖層合成（`modern_hd_facility_layers.rs`）要用。
//! `text`、`modernTownTextRuns`、`drawModernHDTownDeparture` 屬 HD 文字層與離城繪製，留在 `r8`／#330 下一片。

use super::*;

/// Geometry uses the same fixed source center and spacing as native sampling.
/// Truecolor subtraction is an art approximation, not indexed DAC parity.
///
/// Go：`modern_hd_town_transition.go:13`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernTownDepartureTransform {
    pub(crate) geometry_source: campaign::NativeTownDepartureGeometry,
    pub(crate) delta: i64,
}

impl ModernTownDepartureTransform {
    /// Go：`modern_hd_town_transition.go:18`，`func (d *modernTownDepartureTransform) geometry() ebiten.GeoM`
    pub(crate) fn geometry(&self) -> GeoM {
        let mut result = GeoM::default();
        let s = self.geometry_source.spacing as f64;
        result.scale(128.0 / s, 128.0 / s);
        result.translate(
            2.0 * (160.0 - self.geometry_source.center.x as f64 / s),
            2.0 * (100.0 - self.geometry_source.center.y as f64 / s),
        );
        result
    }

    /// Go：`modern_hd_town_transition.go:27`，`func (d *modernTownDepartureTransform) darken(op *ebiten.DrawImageOptions)`
    ///
    /// 簽名改寫：Go 對 `op.ColorM` 做 `Translate(amount, amount, amount, 0)`，畫布子集沒有 `ColorM`，回傳 `amount`
    /// 由呼叫端（`modern_hd_facility_layers.rs`）併入色彩位移。
    pub(crate) fn darken(&self) -> f64 {
        -(self.delta as f64) / 63.0
    }
}

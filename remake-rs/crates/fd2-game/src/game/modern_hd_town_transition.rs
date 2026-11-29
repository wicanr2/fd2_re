//! Go 來源：`remake/cmd/fd2/modern_hd_town_transition.go`（127 行）。
//!
//! 離城轉場的幾何與變暗（`geometry`、`darken`），設施場景的圖層合成（`modern_hd_facility_layers.rs`）要用；
//! #330 第三片移植 `drawModernHDTownDeparture` 的 F2（HD 美術）部分。`text`、`modernTownTextRuns` 與
//! `drawModernHDTownDeparture` 的 HD 文字分支屬 HD 文字層（`modernHDText` 非 nil），留在 #330 下一片。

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

impl Game {
    /// Go：`modern_hd_town_transition.go:59`，`func (g *Game) drawModernHDTownDeparture(screen *ebiten.Image, job *nativeTownDepartureJob) bool`
    ///
    /// 簽名改寫：工作取自 `self.native_town_departure`（Go 由呼叫端傳入同一個）。只開 F2（`modernHDText` 為 nil）時：
    /// 設施場景在才畫，以原生離城畫面兩次填色的寫入遮罩算出前景，場景疊層帶縮放變暗（`departure`），之後由
    /// `append_facility_scene_layers` 轉成外殼圖層。`modernHDText` 非 nil 的文字分支（擷取、`transform.text`）是
    /// #330 下一片，`todo!`。工作的第 11 步（`step == 10`，全黑）與沒有凍結來源時回 `false`，畫面由原版離城畫格出。
    pub(crate) fn draw_modern_hd_town_departure(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_town_departure.as_ref() else {
            return false;
        };
        let Some(d) = job.source.as_ref() else {
            return false;
        };
        if job.step < 0 || job.step >= 10 || self.native_class_ui.is_none() {
            return false;
        }
        // Go 以 `[3]int{11, 61, 62}[d.variant]` 取場景；`variant` 在凍結來源裡已限定 0..3，超出時 Go panic，Rust 不畫。
        let Some(&resource) = [11, 61, 62].get(usize::try_from(d.variant).unwrap_or(usize::MAX)) else {
            return false;
        };
        let scene = self.modern_facility(resource).cloned();
        if scene.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        if self.modern_hd_text.is_some() {
            todo!("r6:modern_hd_town_transition.go:drawModernHDTownDeparture 的 HD 文字分支（#330 下一片）");
        }
        let Some(scene) = scene else {
            return false;
        };
        let Ok(geometry) = campaign::native_town_departure_geometry_for(d.variant, 2, job.step + 1) else {
            return false;
        };
        let transform = ModernTownDepartureTransform { geometry_source: geometry, delta: 4 * (job.step + 1) };
        let Ok(cursor) = self.modern_town_cursor_for(d.variant, d.selection, d.pulse, d.group) else {
            return false;
        };
        let font = d.font.as_ref();
        let mut layers: [Vec<u8>; 2] = Default::default();
        for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
            let (source, ok) = d.compose(Some(fill), false, font);
            if !ok {
                return false;
            }
            let Ok(frame) = campaign::compose_native_town_departure_frame(&source, d.variant, 2, job.step + 1) else {
                return false;
            };
            *layer = frame;
        }
        let mask: Vec<u8> = layers[0].iter().zip(&layers[1]).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
        // `scene == nil` 才畫游標（`d.compose(nil, scene == nil, font)`），這裡場景一定在。
        let (source, ok) = d.compose(None, false, font);
        if !ok {
            return false;
        }
        let Ok(frame) = campaign::compose_native_town_departure_frame(&source, d.variant, 2, job.step + 1) else {
            return false;
        };
        let palette = job.frames[job.step as usize].palette.clone();
        let overlay = ModernFacilitySceneOverlay {
            scene: Some(scene),
            source: rect(0, 0, 312 * 6, 192 * 6),
            dest: Point { x: 8, y: 8 },
            cursor,
            departure: Some(transform),
            ..Default::default()
        };
        self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay))
    }
}

#[cfg(test)]
#[path = "modern_hd_town_transition_test.rs"]
mod tests;

//! Go 來源：`remake/cmd/fd2/modern_hd_town_transition.go`（127 行）。
//!
//! 離城轉場的幾何與變暗（`geometry`、`darken`），設施場景的圖層合成（`modern_hd_facility_layers.rs`）要用；
//! #330 第三片移植 `drawModernHDTownDeparture` 的 F2（HD 美術）部分；第四片補上 `text`、`modernTownTextRuns` 與
//! HD 文字層（`modernHDText` 非 nil）的分支。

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

impl ModernTownDepartureTransform {
    /// Go：`modern_hd_town_transition.go:33`，`func (d *modernTownDepartureTransform) text(run modernHDTextRun) modernHDTextRun`
    ///
    /// 把文字列（原生 320×200 座標一倍的邏輯座標）依離城幾何搬到縮放後的位置，字級跟著縮放，顏色減去變暗量。
    pub(crate) fn text(&self, mut run: ModernHDTextRun) -> ModernHDTextRun {
        let m = self.geometry();
        let apply = |x: f64, y: f64| -> (f64, f64) {
            (
                m.element(0, 0) * x + m.element(0, 1) * y + m.element(0, 2),
                m.element(1, 0) * x + m.element(1, 1) * y + m.element(1, 2),
            )
        };
        let (x0, y0) = apply(run.clip.min.x as f64, run.clip.min.y as f64);
        let (x1, y1) = apply(run.clip.max.x as f64, run.clip.max.y as f64);
        run.clip = rect_intersect(
            rect(x0.floor() as i64, y0.floor() as i64, x1.ceil() as i64, y1.ceil() as i64),
            rect(0, 0, 640, 400),
        );
        (run.x, run.y) = apply(run.x, run.y);
        run.pixels *= 128.0 / self.geometry_source.spacing as f64;
        for c in [&mut run.color.r, &mut run.color.g, &mut run.color.b] {
            *c = (f64::from(*c) - 255.0 * self.delta as f64 / 63.0).round().max(0.0) as u8;
        }
        run
    }
}

/// Go：`modern_hd_town_transition.go:45`，`func modernTownTextRuns(runs []modernHDTextRun) []modernHDTextRun`
///
/// 城鎮畫面在 640×400 內縮進 8 像素：文字列整個平移 (8, 8)，`inkTop` 改成以字形上緣定位，裁切框也平移並限制在
/// `(8,8)–(632,392)` 內，裁切後是空的文字列丟掉。
pub(crate) fn modern_town_text_runs(runs: Vec<ModernHDTextRun>) -> Vec<ModernHDTextRun> {
    let mut result = Vec::new();
    for mut run in runs {
        run.x += 8.0;
        run.y += 8.0;
        run.ink_top = true;
        run.clip = rect_intersect(rect_add(run.clip, Point { x: 8, y: 8 }), rect(8, 8, 632, 392));
        if !rect_empty(&run.clip) {
            result.push(run);
        }
    }
    result
}

impl Game {
    /// Go：`modern_hd_town_transition.go:59`，`func (g *Game) drawModernHDTownDeparture(screen *ebiten.Image, job *nativeTownDepartureJob) bool`
    ///
    /// 簽名改寫：工作取自 `self.native_town_departure`（Go 由呼叫端傳入同一個）。設施場景在才畫（HD 美術，F2）：以原生離城
    /// 畫面兩次填色的寫入遮罩算出前景，場景疊層帶縮放變暗（`departure`），之後由 `append_facility_scene_layers` 轉成外殼
    /// 圖層。HD 文字層（`modernHDText` 非 nil）：城鎮字型換成寫入擷取的呈現器，擷取的文字列經 `modernTownTextRuns` 與
    /// `transform.text` 搬到離城幾何。工作的第 11 步（`step == 10`，全黑）與沒有凍結來源時回 `false`，畫面由原版離城畫格出。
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
        let Ok(geometry) = campaign::native_town_departure_geometry_for(d.variant, 2, job.step + 1) else {
            return false;
        };
        let transform = ModernTownDepartureTransform { geometry_source: geometry, delta: 4 * (job.step + 1) };
        let capture = ModernHDIndexedText::new(self.native_class_ui.as_ref().unwrap().palette.clone());
        let font = self.modern_hd_facility_font(d.font.as_ref(), Some(&capture));
        let mut overlay = None;
        let mut mask = Vec::new();
        if let Some(scene) = scene {
            let Ok(cursor) = self.modern_town_cursor_for(d.variant, d.selection, d.pulse, d.group) else {
                return false;
            };
            let mut layers: [Vec<u8>; 2] = Default::default();
            for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
                let (source, ok) = d.compose(Some(fill), false, font.as_ref());
                if !ok {
                    return false;
                }
                let Ok(frame) = campaign::compose_native_town_departure_frame(&source, d.variant, 2, job.step + 1)
                else {
                    return false;
                };
                *layer = frame;
            }
            mask = layers[0].iter().zip(&layers[1]).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
            overlay = Some(ModernFacilitySceneOverlay {
                scene: Some(scene),
                source: rect(0, 0, 312 * 6, 192 * 6),
                dest: Point { x: 8, y: 8 },
                cursor,
                departure: Some(transform),
                ..Default::default()
            });
        }
        capture.lock().runs.clear();
        // `scene == nil` 才畫游標（`d.compose(nil, scene == nil, font)`）。
        let (source, ok) = d.compose(None, overlay.is_none(), font.as_ref());
        if !ok {
            return false;
        }
        let Ok(frame) = campaign::compose_native_town_departure_frame(&source, d.variant, 2, job.step + 1) else {
            return false;
        };
        let palette = job.frames[job.step as usize].palette.clone();
        let presented = match overlay {
            Some(overlay) => self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay)),
            None => {
                self.present_native_class_frame_with_palette(screen, &frame, &palette);
                true
            }
        };
        if !presented {
            return false;
        }
        if let Some(text) = self.modern_hd_text.as_ref() {
            for run in modern_town_text_runs(capture.lock().runs.clone()) {
                let run = transform.text(run);
                if !rect_empty(&run.clip) {
                    text.runs.push(run);
                }
            }
        }
        true
    }
}

#[cfg(test)]
#[path = "modern_hd_town_transition_test.rs"]
mod tests;

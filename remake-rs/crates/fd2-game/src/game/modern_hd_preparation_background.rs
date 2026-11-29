//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_background.go`（189 行）。
//!
//! #330 第三片：整備畫面疊在城鎮 HD 場景上的背景（F2，`modernHDText` 為 nil 的部分）。`modernTownTextOutsideWrites`
//! 與 `modernHDText` 非 nil 的文字分支（`writes` 遮罩）仍是 `todo!`；`capture` 在第四片改成共用把手。

use super::*;

impl NativeTownFrameSource {
    /// Go：`modern_hd_preparation_background.go:11`，`func (d *nativeTownFrameSource) matches(source []byte) bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn matches(&self, source: &[u8]) -> bool {
        (0..3).contains(&self.variant) && self.indexed.len() == 64000 && source.len() == 64000 && self.indexed == source
    }
}

impl Game {
    /// Only the existing stable compositor sees the temporary source. It reads no
    /// clock or input and writes a new frame; the caller is restored before return.
    ///
    /// Go：`modern_hd_preparation_background.go:18`，`func (g *Game) composeNativePreparationOn(source []byte) ([]byte, bool)`
    pub(crate) fn compose_native_preparation_on(&mut self, source: &[u8]) -> (Vec<u8>, bool) {
        self.compose_native_preparation_on_layers(source, true)
    }

    /// Go：`modern_hd_preparation_background.go:22`，`func (g *Game) composeNativePreparationOnLayers(source []byte, drawUnits bool) ([]byte, bool)`
    pub(crate) fn compose_native_preparation_on_layers(&mut self, source: &[u8], draw_units: bool) -> (Vec<u8>, bool) {
        self.compose_native_preparation_on_parts(source, draw_units, true)
    }

    /// Go：`modern_hd_preparation_background.go:26`，`func (g *Game) composeNativePreparationOnParts(source []byte, drawUnits, drawCursor bool) ([]byte, bool)`
    ///
    /// Go 暫時把 `prepPromptSource` 換成 `source` 再還原（`defer`）；Rust 同樣換進去、呼叫後放回。
    pub(crate) fn compose_native_preparation_on_parts(
        &mut self,
        source: &[u8],
        draw_units: bool,
        draw_cursor: bool,
    ) -> (Vec<u8>, bool) {
        if source.len() != 64000 {
            return (Vec::new(), false);
        }
        let original = std::mem::replace(&mut self.prep_prompt_source, source.to_vec());
        let result = self.compose_native_preparation_stable_frame_parts(draw_units, draw_cursor);
        self.prep_prompt_source = original;
        result
    }

    /// Each pass replays the same native producer and font policy. Its mask passes
    /// never publish text or advance the preparation job.
    ///
    /// Go：`modern_hd_preparation_background.go:84`，`func (g *Game) drawModernHDPreparationBackground(screen *ebiten.Image, town *nativeTownFrameSource, source []byte, compose func([]byte) ([]byte, bool), capture *modernHDIndexedText) bool`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game, &[u8])`（Go 的 `compose` 是讀 `g` 的方法值）；`town` 與 `capture`
    /// 是 `Option`（Go 的 nil）。只開 F2（`modernHDText` 為 nil）時城鎮字型就是原字型（`modernHDFacilityFont` 在
    /// `modernHDText` 為 nil 時回傳來源字型），不擷取文字，所以 `capture` 沒有內容可清。F11 的文字分支
    /// （`writes` 遮罩、`modernTownTextOutsideWrites`、`modernHDText.runs`）屬 #330 下一片，`todo!`。
    pub(crate) fn draw_modern_hd_preparation_background(
        &mut self,
        screen: &mut Picture,
        town: Option<&NativeTownFrameSource>,
        source: &[u8],
        compose: &mut dyn FnMut(&mut Game, &[u8]) -> (Vec<u8>, bool),
        capture: Option<&ModernHDIndexedText>,
    ) -> bool {
        let Some(town) = town.filter(|town| town.matches(source)) else {
            return false;
        };
        if self.native_class_ui.is_none() {
            return false;
        }
        // Go 以 `[3]int{11, 61, 62}[town.variant]` 取場景；`matches` 已限定 0..3。
        let scene = self.modern_facility([11, 61, 62][town.variant as usize]).cloned();
        if scene.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        if self.modern_hd_text.is_some() {
            todo!(
                "r6:modern_hd_preparation_background.go:drawModernHDPreparationBackground 的 HD 文字分支（#330 下一片）"
            );
        }
        if let Some(capture) = capture {
            capture.lock().runs.clear();
        }
        let Some(scene) = scene else {
            return false;
        };
        let font = town.font.as_ref();
        let Ok(cursor) = self.modern_town_cursor_for(town.variant, town.selection, town.pulse, town.group) else {
            return false;
        };
        let mut layers: [Vec<u8>; 2] = Default::default();
        for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
            let (background, ok) = town.compose(Some(fill), false, font);
            if !ok {
                return false;
            }
            let (composed, ok) = compose(self, &background);
            if !ok || composed.len() != 64000 {
                return false;
            }
            *layer = composed;
        }
        let mask: Vec<u8> = layers[0].iter().zip(&layers[1]).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
        let overlay = ModernFacilitySceneOverlay {
            scene: Some(scene),
            source: rect(0, 0, 312 * 6, 192 * 6),
            dest: Point { x: 8, y: 8 },
            cursor,
            ..Default::default()
        };
        // `scene == nil` 才畫游標（`town.compose(nil, scene == nil, font)`），這裡場景一定在。
        let (background, ok) = town.compose(None, false, font);
        if !ok {
            return false;
        }
        let (frame, ok) = compose(self, &background);
        if !ok {
            return false;
        }
        let palette = self
            .native_class_ui
            .as_ref()
            .expect("drawModernHDPreparationBackground：nativeClassUI 為 nil")
            .palette
            .clone();
        self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay))
    }
}

#[cfg(test)]
#[path = "modern_hd_preparation_test.rs"]
mod tests;

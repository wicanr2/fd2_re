//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_background.go`（189 行）。
//!
//! #330 第三片：整備畫面疊在城鎮 HD 場景上的背景（F2，`modernHDText` 為 nil 的部分）；`capture` 在第四片改成共用把手。
//!
//! #330 第六片：`modernHDText` 非 nil 的文字分支：城鎮字型換成寫入擷取的呈現器，整備面板兩次填色（0、255）的寫入遮罩
//! `writes` 決定城鎮文字哪些部分被新面板蓋住（`modernTownTextOutsideWrites`），沒被蓋住的文字併進 `modernHDText.runs`。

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
        let original = std::mem::replace(&mut self.prep_prompt_source, Arc::new(source.to_vec()));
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
    /// `modernHDText` 為 nil 時回傳來源字型），不擷取文字；有 HD 文字層時城鎮字型記錄文字列。Go 的 `defer` 在沒有發布時
    /// 清掉兩份擷取的文字列，這裡由外層函式在回傳 `false` 時清。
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
        let town_text = ModernHDIndexedText::new(self.native_class_ui.as_ref().unwrap().palette.clone());
        let published =
            self.draw_modern_hd_preparation_background_body(screen, town, source, compose, capture, &town_text, scene);
        if !published {
            town_text.lock().runs.clear();
            if let Some(capture) = capture {
                capture.lock().runs.clear();
            }
        }
        published
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_modern_hd_preparation_background_body(
        &mut self,
        screen: &mut Picture,
        town: &NativeTownFrameSource,
        _source: &[u8],
        compose: &mut dyn FnMut(&mut Game, &[u8]) -> (Vec<u8>, bool),
        capture: Option<&ModernHDIndexedText>,
        town_text: &ModernHDIndexedText,
        scene: Option<Arc<ModernFacilityScene>>,
    ) -> bool {
        let font = self.modern_hd_facility_font(town.font.as_ref(), Some(town_text));
        let clear_runs = || {
            town_text.lock().runs.clear();
            if let Some(capture) = capture {
                capture.lock().runs.clear();
            }
        };
        let mut writes: Vec<u8> = Vec::new();
        if self.modern_hd_text.is_some() {
            let (a, ok_a) = compose(self, &[0u8; 64000]);
            let (b, ok_b) = compose(self, &[255u8; 64000]);
            if !ok_a || !ok_b || a.len() != 64000 || b.len() != 64000 {
                return false;
            }
            writes = a.iter().zip(&b).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
        }
        let mut overlay = None;
        let mut mask: Vec<u8> = Vec::new();
        if let Some(scene) = scene.as_ref() {
            let Ok(cursor) = self.modern_town_cursor_for(town.variant, town.selection, town.pulse, town.group) else {
                return false;
            };
            let mut layers: [Vec<u8>; 2] = Default::default();
            for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
                let (background, ok) = town.compose(Some(fill), false, font.as_ref());
                if !ok {
                    return false;
                }
                let (composed, ok) = compose(self, &background);
                if !ok || composed.len() != 64000 {
                    return false;
                }
                *layer = composed;
            }
            mask = layers[0].iter().zip(&layers[1]).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
            overlay = Some(ModernFacilitySceneOverlay {
                scene: Some(scene.clone()),
                source: rect(0, 0, 312 * 6, 192 * 6),
                dest: Point { x: 8, y: 8 },
                cursor,
                ..Default::default()
            });
        }
        clear_runs();
        // `scene == nil` 才畫游標（`town.compose(nil, scene == nil, font)`）。
        let (background, ok) = town.compose(None, scene.is_none(), font.as_ref());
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
        if let Some(overlay) = overlay {
            if !self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay)) {
                return false;
            }
        } else {
            self.present_native_class_frame(screen, &frame);
        }
        if self.modern_hd_text.is_some() {
            let outside =
                modern_town_text_outside_writes(modern_town_text_runs(town_text.lock().runs.clone()), &writes);
            let captured = capture.map(|capture| capture.lock().runs.clone());
            if let Some(text) = self.modern_hd_text.as_ref() {
                text.runs.extend(outside);
                if let Some(captured) = captured {
                    text.runs.extend(captured);
                }
            }
        }
        true
    }
}

/// Clip frozen town text by actual writes made by the new preparation panel.
/// Horizontal spans coalesce vertically, keeping partial opening/closing ink.
///
/// Go：`modern_hd_preparation_background.go:36`，`func modernTownTextOutsideWrites(runs []modernHDTextRun, mask []byte) []modernHDTextRun`
///
/// `mask` 是 320×200 的寫入遮罩（非 0 表示新面板寫過）；每個文字列的裁切框（640×400）依遮罩逐列切成沒被寫過的橫段，
/// 相同範圍的橫段向下合併。同一個文字列切出的幾段依裁切框的（上、左、下、右）排序，輸出順序與 Go 相同。
pub(crate) fn modern_town_text_outside_writes(runs: Vec<ModernHDTextRun>, mask: &[u8]) -> Vec<ModernHDTextRun> {
    if mask.len() != 64000 {
        return Vec::new();
    }
    let mut result: Vec<ModernHDTextRun> = Vec::new();
    for run in runs {
        let run = run.freeze_layout();
        let start = result.len();
        let clip = rect_intersect(run.clip, rect(0, 0, 640, 400));
        let flush = |result: &mut Vec<ModernHDTextRun>, area: Rectangle| {
            let mut copy = run.clone();
            copy.clip = rect_intersect(area, clip);
            if !rect_empty(&copy.clip) {
                result.push(copy);
            }
        };
        let mut spans: BTreeMap<(i64, i64), Rectangle> = BTreeMap::new();
        let x_end = (clip.max.x + 1) / 2;
        for y in clip.min.y / 2..(clip.max.y + 1) / 2 {
            let mut next: BTreeMap<(i64, i64), Rectangle> = BTreeMap::new();
            let mut x = clip.min.x / 2;
            while x < x_end {
                if mask[(y * 320 + x) as usize] != 0 {
                    x += 1;
                    continue;
                }
                let begin = x;
                while x < x_end && mask[(y * 320 + x) as usize] == 0 {
                    x += 1;
                }
                let key = (begin, x);
                let mut area = rect(begin * 2, y * 2, x * 2, (y + 1) * 2);
                if let Some(prior) = spans.remove(&key) {
                    area.min.y = prior.min.y;
                }
                next.insert(key, area);
            }
            for area in spans.values() {
                flush(&mut result, *area);
            }
            spans = next;
        }
        for area in spans.values() {
            flush(&mut result, *area);
        }
        result[start..].sort_by_key(|part| (part.clip.min.y, part.clip.min.x, part.clip.max.y, part.clip.max.x));
    }
    result
}

#[cfg(test)]
#[path = "modern_hd_preparation_test.rs"]
mod tests;

#[cfg(test)]
#[path = "modern_hd_preparation_hd_test.rs"]
mod hd_tests;

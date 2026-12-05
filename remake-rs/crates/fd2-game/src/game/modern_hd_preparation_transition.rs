//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_transition.go`（156 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #330 第三片：`compose`、`composeFrame`（整備轉場每一格的重播）與 `drawModernHDPreparationTransition` 的 F2 部分
//! （城鎮 HD 場景背景）。#330 第六片：`modernHDText` 非 nil 的文字分支（擷取每一格的文字列）。

use super::*;

/// Go：`modern_hd_preparation_transition.go:9`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct NativePreparationQuestionKind(pub(crate) u8);

/// Go 原式：`iota`
pub(crate) const NATIVE_PREPARATION_RECORD_QUESTION: NativePreparationQuestionKind = NativePreparationQuestionKind(0);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const NATIVE_PREPARATION_DEPARTURE_QUESTION: NativePreparationQuestionKind =
    NativePreparationQuestionKind(1);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const NATIVE_PREPARATION_CONFIRM_QUESTION: NativePreparationQuestionKind = NativePreparationQuestionKind(2);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const NATIVE_PREPARATION_REQUIRED_QUESTION: NativePreparationQuestionKind = NativePreparationQuestionKind(3);

/// This recipe belongs to the job, independently of the next selection or
/// confirmation. Indexed animation buffers remain the faithful source.
///
/// Go：`modern_hd_preparation_transition.go:20`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Clone, Default)]
pub(crate) struct NativePreparationTransitionText {
    pub(crate) source: Vec<u8>,
    pub(crate) assets: NativePreparationUIAssets,
    pub(crate) kind: NativePreparationQuestionKind,
    pub(crate) identity: i64,
    pub(crate) start: i64,
    pub(crate) closing: bool,
    pub(crate) town: Option<Arc<NativeTownFrameSource>>,
}

impl Game {
    /// Go：`modern_hd_preparation_transition.go:30`，`func (g *Game) snapshotNativePreparationTransition(source []byte, confirmation bool, start int, closing bool) *nativePreparationTransitionText`
    ///
    /// 簽名改寫：`source: &[u8]`（Go 只讀、複製）。這份配方只給 HD 繪製（R6）讀，忠實模式也照 Go 建立。
    pub(crate) fn snapshot_native_preparation_transition(
        &self,
        source: &[u8],
        confirmation: bool,
        start: i64,
        closing: bool,
    ) -> Option<NativePreparationTransitionText> {
        let ui = self.native_preparation_ui.as_ref()?;
        if source.len() != 320 * 200 {
            return None;
        }
        let node = self.camp.as_ref()?.node()?;
        let mut d = NativePreparationTransitionText {
            source: source.to_vec(),
            assets: ui.clone(),
            start,
            closing,
            ..Default::default()
        };
        if let Some(town) = self.prep_town_source.as_ref()
            && town.matches(source)
        {
            d.town = Some(town.clone());
        }
        if confirmation {
            d.kind = NATIVE_PREPARATION_CONFIRM_QUESTION;
        } else if let Some(identity) = self.prep_required_missing {
            (d.kind, d.identity) = (NATIVE_PREPARATION_REQUIRED_QUESTION, identity);
        } else if !node.cancel.is_empty() {
            d.kind = NATIVE_PREPARATION_DEPARTURE_QUESTION;
        } else {
            d.kind = NATIVE_PREPARATION_RECORD_QUESTION;
        }
        Some(d)
    }
}

impl NativePreparationTransitionText {
    /// Go：`modern_hd_preparation_transition.go:52`，`func (d *nativePreparationTransitionText) compose(frame int, font *fdtxt.Font) ([]byte, bool)`
    ///
    /// 簽名改寫：失敗回 `None`。Go 的 `composeFrame` 以 `copy.source = source` 換底圖再呼叫它；Rust 把底圖當參數
    /// （`compose_from`），不複製整份素材。
    pub(crate) fn compose(&self, frame: i64, font: Option<&fdtxt::Font>) -> Option<Vec<u8>> {
        self.compose_from(&self.source, frame, font)
    }

    fn compose_from(&self, source: &[u8], frame: i64, font: Option<&fdtxt::Font>) -> Option<Vec<u8>> {
        if frame < self.start {
            return None;
        }
        let index = frame - self.start;
        if (self.kind == NATIVE_PREPARATION_REQUIRED_QUESTION && index != 0) || index >= 4 {
            return None;
        }
        let a = &self.assets;
        let strings = a.status.strings.as_ref();
        let question = match self.kind {
            NATIVE_PREPARATION_RECORD_QUESTION => {
                campaign::compose_native_preparation_record_question(source, &a.dialogue, &a.portrait, strings, font)
            }
            NATIVE_PREPARATION_DEPARTURE_QUESTION => {
                campaign::compose_native_preparation_departure_question(source, &a.dialogue, &a.portrait, strings, font)
            }
            NATIVE_PREPARATION_CONFIRM_QUESTION => campaign::compose_native_preparation_confirmation_question(
                source,
                &a.dialogue,
                &a.portrait,
                strings,
                font,
            ),
            NATIVE_PREPARATION_REQUIRED_QUESTION => campaign::compose_native_preparation_required_message(
                source,
                &a.dialogue,
                &a.portrait,
                strings,
                font,
                self.identity,
            ),
            _ => return None,
        }
        .ok()?;
        if self.kind == NATIVE_PREPARATION_REQUIRED_QUESTION {
            return Some(question);
        }
        let frames = if self.closing {
            campaign::native_class_confirmation_closing_frames(&question, &a.choices)
        } else {
            campaign::native_class_confirmation_opening_frames(&question, &a.choices)
        }
        .ok()?;
        frames.get(usize::try_from(index).ok()?).cloned()
    }

    /// Replays the whole presentation job without changing its prebuilt cache or
    /// acknowledgement schedule. Question stages retain their existing recipe.
    ///
    /// Go：`modern_hd_preparation_transition.go:118`，`func (d *nativePreparationTransitionText) composeFrame(frame int, source []byte, font *fdtxt.Font) ([]byte, bool)`
    pub(crate) fn compose_frame(&self, frame: i64, source: &[u8], font: Option<&fdtxt::Font>) -> Option<Vec<u8>> {
        if source.len() != 64000 || frame < 0 {
            return None;
        }
        if !(self.kind == NATIVE_PREPARATION_REQUIRED_QUESTION && self.closing)
            && let Some(question) = self.compose_from(source, frame, font)
        {
            return Some(question);
        }
        if self.kind > NATIVE_PREPARATION_REQUIRED_QUESTION {
            return None;
        }
        if !self.closing && frame >= self.start {
            return None;
        }
        let a = &self.assets;
        let dialogue =
            campaign::compose_native_preparation_confirmation_dialogue(source, &a.dialogue, &a.portrait).ok()?;
        let mut index = frame;
        let frames = if self.closing {
            if self.kind != NATIVE_PREPARATION_REQUIRED_QUESTION {
                index -= 4;
            }
            if index == 5 {
                return Some(source.to_vec());
            }
            campaign::native_class_list_closing_frames(source, &dialogue)
        } else {
            campaign::native_class_list_opening_frames(source, &dialogue)
        }
        .ok()?;
        frames.get(usize::try_from(index).ok()?).cloned()
    }
}

impl Game {
    /// Go：`modern_hd_preparation_transition.go:93`，`func (g *Game) drawModernHDPreparationTransition(screen *ebiten.Image, job *nativeClassUIJob) bool`
    ///
    /// 簽名改寫：工作取自 `self.native_class_ui_job`（Go 由呼叫端傳入同一個）。城鎮字型換成寫入擷取的呈現器
    /// （`modernHDFacilityFont`；沒有 HD 文字層時就是原字型）：有城鎮來源與設施場景時畫在城鎮 HD 場景上
    /// （`drawModernHDPreparationBackground`，HD 文字層下另做文字遮罩），否則 HD 文字層把這一格的原生畫格呈現出來並
    /// 併入擷取的文字列。背景與文字層都不成立時回 `false`，由呼叫端畫原版畫格。
    pub(crate) fn draw_modern_hd_preparation_transition(&mut self, screen: &mut Picture) -> bool {
        // 沒有美術也沒有 HD 文字：背景一定回 false、文字分支也不成立（原版模式不必複製工作快照）。
        if self.native_class_ui.is_none() || self.modern_story_portraits.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        let Some(job) = self.native_class_ui_job.as_ref() else {
            return false;
        };
        let Some(d) = job.preparation_text.clone() else {
            return false;
        };
        let frame = job.frame;
        let capture = ModernHDIndexedText::new(self.native_class_ui.as_ref().unwrap().palette.clone());
        let font = self.modern_hd_facility_font(d.assets.status.font.as_ref(), Some(&capture));
        let mut compose = |_: &mut Game, source: &[u8]| match d.compose_frame(frame, source, font.as_ref()) {
            Some(frame) => (frame, true),
            None => (Vec::new(), false),
        };
        if self.draw_modern_hd_preparation_background(
            screen,
            d.town.as_deref(),
            &d.source,
            &mut compose,
            Some(&capture),
        ) {
            return true;
        }
        if self.modern_hd_text.is_none() || self.font.is_none() {
            return false;
        }
        let (rebuilt, ok) = compose(self, &d.source);
        if !ok {
            return false;
        }
        self.present_native_class_frame(screen, &rebuilt);
        if let Some(text) = self.modern_hd_text.as_ref() {
            text.runs.extend(capture.lock().runs.clone());
        }
        true
    }
}

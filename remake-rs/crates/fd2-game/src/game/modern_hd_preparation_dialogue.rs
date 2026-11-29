//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_dialogue.go`（146 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//!
//! #330 第三片：整備對話框（確認與必要角色提示）的 HD 頭像（F2，`modernStoryPortraits`）。對話框外框與 YES／NO 按鈕
//! （`prepareModernHDPreparationDialogue`、`appendModernHDConfirmation`、`appendModernHDDialogueChrome`）
//! 要 `modernHDText`，屬 #330 下一片，`todo!`。

use super::*;

/// Go：`modern_hd_preparation_dialogue.go:17`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDPreparationDialogue {}

/// Original separated DATO_075_m0 indices, pinned by the existing portrait
/// recipe. FDICON75 is an independent, unidentified map source.
///
/// Go：`modern_hd_preparation_dialogue.go:15`，`const preparationPortrait75SHA`
const PREPARATION_PORTRAIT75_SHA: &str = "044500b9b04d1bb7a163af5d227549219a35567623ced808738addbf05158d9b";

/// Go：`modern_hd_preparation_dialogue.go:24`
///
/// 簽名改寫：Go 另有 `kind fullRewardPhase`（按鈕的階段），只給 HD 按鈕用（#330 下一片），這裡不保存。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PreparationDialoguePlacement {
    pub(crate) shift: i64,
    pub(crate) buttons: bool,
    pub(crate) index: i64,
    pub(crate) choice: i64,
    pub(crate) pulse: i64,
}

/// Go：`modern_hd_preparation_dialogue.go:104`，`func preparationPortrait75Matches(ui *nativePreparationUIAssets) bool`
///
/// 簽名改寫：`ui` 可為 `None`（Go 的 nil）。
pub(crate) fn preparation_portrait75_matches(ui: Option<&NativePreparationUIAssets>) -> bool {
    let Some(ui) = ui else {
        return false;
    };
    ui.portrait.width == 80
        && ui.portrait.height == 80
        && ui.portrait.pixels.len() == 6400
        && sha256_hex(&ui.portrait.pixels) == PREPARATION_PORTRAIT75_SHA
}

impl Game {
    /// Go：`modern_hd_preparation_dialogue.go:31`，`func (g *Game) preparationDialoguePlacement(job *nativeClassUIJob) (preparationDialoguePlacement, bool)`
    ///
    /// 簽名改寫：失敗回 `None`。
    pub(crate) fn preparation_dialogue_placement(
        &self,
        job: Option<&NativeClassUIJob>,
    ) -> Option<PreparationDialoguePlacement> {
        let mut p = PreparationDialoguePlacement {
            choice: self.prep_confirm_sel,
            pulse: self.native_class_ui_pulse / 2,
            ..Default::default()
        };
        let Some(job) = job else {
            if !self.prep_confirm && !self.native_preparation_prompt_active() {
                return None;
            }
            p.buttons = self.prep_confirm || self.prep_required_missing.is_none();
            return Some(p);
        };
        let d = job.preparation_text.as_ref()?;
        if d.kind > NATIVE_PREPARATION_REQUIRED_QUESTION || job.frame < 0 || job.frame >= job.frames.len() as i64 {
            return None;
        }
        let required = d.kind == NATIVE_PREPARATION_REQUIRED_QUESTION;
        let (mut count, mut start) = (10, 6);
        if d.closing {
            (count, start) = (9, 0);
        }
        if required {
            count = if d.closing { 5 } else { 7 };
        }
        if job.frames.len() != count || d.start != start || d.closing && job.restore.len() != 64000 {
            return None;
        }
        if !d.closing {
            if job.frame < 6 {
                p.shift = (5 - job.frame) * 13;
                return Some(p);
            }
            if !required {
                (p.buttons, p.index) = (true, job.frame);
            }
            return Some(p);
        }
        if required {
            p.shift = (job.frame + 1) * 13;
        } else if job.frame < 4 {
            (p.buttons, p.index) = (true, job.frame);
        } else {
            p.shift = (job.frame - 3) * 13;
        }
        Some(p)
    }

    /// `appendModernHDPreparationDialogue` 的判斷與疊層建構，不寫入 `modernHDOverlay`：呼叫端借用自己的素材與工作，
    /// 所以先在 `&self` 上算出疊層，再由 `&mut self` 的呼叫端寫入。
    fn modern_hd_preparation_dialogue_overlay(
        &self,
        ui: Option<&NativePreparationUIAssets>,
        job: Option<&NativeClassUIJob>,
    ) -> Option<ModernHDOverlay> {
        let p = self.preparation_dialogue_placement(job)?;
        let region = rect_intersect(rect(5, 112 + p.shift, 315, 198 + p.shift), rect(0, 0, 320, 200));
        if rect_empty(&region) {
            return None;
        }
        if self.modern_hd_text.is_some() {
            todo!(
                "r6:modern_hd_preparation_dialogue.go:appendModernHDPreparationDialogue 的 HD 對話框外框與按鈕（#330 下一片）"
            );
        }
        if self.modern_story_portraits.is_none() || !preparation_portrait75_matches(ui) {
            return None;
        }
        let ui = ui?;
        let portrait = self.modern_story_portraits.as_ref()?.portraits.get(&75)?;
        let head = portrait.hd_image.as_ref()?;
        if (head.width, head.height) != (480, 480) {
            return None;
        }
        let (layout, mirror) = campaign::native_preparation_portrait_layout(&ui.portrait).ok()?;
        let layout = rect(layout.min.x, layout.min.y + p.shift, layout.max.x, layout.max.y + p.shift);
        Some(ModernHDOverlay {
            portrait: Some(portrait.clone()),
            mirror_x: mirror,
            rect: rect(layout.min.x * 2, layout.min.y * 2, layout.max.x * 2, layout.max.y * 2),
            clip: rect(region.min.x * 2, region.min.y * 2, region.max.x * 2, region.max.y * 2),
        })
    }

    /// 整備的穩定畫面（沒有轉場工作）：確認與必要角色提示的 HD 頭像。
    ///
    /// Go：`modern_hd_preparation_dialogue.go:112`，`func (g *Game) appendModernHDPreparationDialogue(ui *nativePreparationUIAssets, job *nativeClassUIJob)`（`job == nil`）
    ///
    /// Preparation owns this modal layer exclusively; roster/restore must also
    /// clear a preceding prompt when a caller draws without the outer Game.
    pub(crate) fn append_modern_hd_preparation_dialogue(&mut self) {
        self.modern_hd_overlay = None;
        let overlay = self.modern_hd_preparation_dialogue_overlay(self.native_preparation_ui.as_ref(), None);
        self.modern_hd_overlay = overlay;
    }

    /// 整備的轉場畫格：用工作快照的素材（`job.preparationText.assets`）與工作的畫格位置。
    ///
    /// Go：`modern_hd_preparation_dialogue.go:112`（`job != nil`；`draw_native_class_ui_job` 在有 `preparationText` 時呼叫）
    pub(crate) fn append_modern_hd_preparation_dialogue_for_job(&mut self) {
        self.modern_hd_overlay = None;
        let Some(job) = self.native_class_ui_job.as_ref() else {
            return;
        };
        let overlay = self
            .modern_hd_preparation_dialogue_overlay(job.preparation_text.as_ref().map(|text| &text.assets), Some(job));
        self.modern_hd_overlay = overlay;
    }

    /// Go：`modern_hd_preparation_status.go:74`，`func (g *Game) appendModernHDPreparationStableLayers(ui *nativePreparationUIAssets)`
    ///
    /// 對話框頭像（F2）之外，人數與狀態面板（`appendModernHDPreparationCounts`、`prepareModernHDPreparationStatus`）要
    /// `modernHDText`，屬 #330 下一片，`todo!`。
    pub(crate) fn append_modern_hd_preparation_stable_layers(&mut self) {
        self.append_modern_hd_preparation_dialogue();
        if self.modern_hd_text.is_some() {
            todo!(
                "r6:modern_hd_preparation_status.go:appendModernHDPreparationStableLayers 的人數與狀態面板（#330 下一片）"
            );
        }
    }
}

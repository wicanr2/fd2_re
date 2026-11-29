//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_dialogue.go`（146 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//!
//! #330 第三片：整備對話框（確認與必要角色提示）的 HD 頭像（F2，`modernStoryPortraits`）。
//!
//! #330 第六片：HD 文字層（`modernHDText` 非 nil）的對話框外框與 YES／NO 按鈕（`prepareModernHDPreparationDialogue`、
//! `appendModernHDConfirmation`、`appendModernHDDialogueChrome`）。凍結的外框與按鈕以素材、調色盤與字型為鍵快取在
//! `prep_dialogue_hd`。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_preparation_dialogue.go:17`
///
/// `key` 是 Go 的 `json.Marshal` 後的 SHA-256；Rust 是自己的位元組序列（只與自己比對）。`font` 是 Go 的 `*Font` 指標，
/// 以 [`FacilityFontId`] 取代。`buttons` 以 `Arc` 共用（四個語系字型不複製）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDPreparationDialogue {
    pub(crate) key: [u8; 32],
    pub(crate) font: FacilityFontId,
    pub(crate) chrome: ModernHDDialogueChrome,
    pub(crate) buttons: Arc<ModernHDConfirmation>,
}

/// Original separated DATO_075_m0 indices, pinned by the existing portrait
/// recipe. FDICON75 is an independent, unidentified map source.
///
/// Go：`modern_hd_preparation_dialogue.go:15`，`const preparationPortrait75SHA`
const PREPARATION_PORTRAIT75_SHA: &str = "044500b9b04d1bb7a163af5d227549219a35567623ced808738addbf05158d9b";

/// Go：`modern_hd_preparation_dialogue.go:24`
///
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PreparationDialoguePlacement {
    pub(crate) shift: i64,
    pub(crate) buttons: bool,
    pub(crate) kind: FullRewardPhase,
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
            kind: FULL_REWARD_CHOICE,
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
                (p.buttons, p.kind, p.index) = (true, FULL_REWARD_OPENING, job.frame);
            }
            return Some(p);
        }
        if required {
            p.shift = (job.frame + 1) * 13;
        } else if job.frame < 4 {
            (p.buttons, p.kind, p.index) = (true, FULL_REWARD_CHOICE_CLOSING, job.frame);
        } else {
            p.shift = (job.frame - 3) * 13;
        }
        Some(p)
    }

    /// `appendModernHDPreparationDialogue` 的頭像疊層（F2，`modernStoryPortraits`），不寫入 `modernHDOverlay`：呼叫端借用自己的
    /// 素材與工作，所以先在 `&self` 上算出疊層，再由 `&mut self` 的呼叫端寫入。`p` 與 `region` 已核對過（對話框在畫面內）。
    fn modern_hd_preparation_dialogue_overlay(
        &self,
        ui: Option<&NativePreparationUIAssets>,
        p: &PreparationDialoguePlacement,
        region: Rectangle,
    ) -> Option<ModernHDOverlay> {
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

    /// Go：`modern_hd_preparation_dialogue.go:62`，`func (g *Game) prepareModernHDPreparationDialogue(ui *nativePreparationUIAssets) (*modernHDPreparationDialogue, error)`
    ///
    /// 簽名改寫：`ui` 是呼叫端借用的素材（穩定畫面是 `native_preparation_ui`，轉場畫格是工作快照的素材），與可變借用的字型
    /// 及快取欄位互不重疊，所以收各個欄位而不是 `&mut self`。Native status-font adapters are excluded: the source cells,
    /// palette and display font own these reusable materials, independently of each Draw.
    fn prepare_modern_hd_preparation_dialogue(
        ui: &NativePreparationUIAssets,
        palette: &ColorPalette,
        font: Option<&mut Font>,
        slot: &mut Option<Arc<ModernHDPreparationDialogue>>,
    ) -> Result<Arc<ModernHDPreparationDialogue>> {
        let Some(font) = font else {
            return Err(GameError::new("modern HD preparation dialogue: source unavailable"));
        };
        let key: [u8; 32] = {
            let mut h = Sha256::new();
            for cells in [&ui.dialogue, &ui.choices] {
                h.update((cells.len() as u64).to_le_bytes());
                for cell in cells {
                    h.update(cell.width.to_le_bytes());
                    h.update(cell.height.to_le_bytes());
                    h.update(&cell.pixels);
                }
            }
            for c in palette {
                h.update([c.r, c.g, c.b, c.a]);
            }
            h.finalize().into()
        };
        if let Some(h) = slot.as_ref()
            && h.key == key
            && h.font.is(Some(font))
        {
            return Ok(h.clone());
        }
        let Some(chrome) = freeze_modern_hd_dialogue_chrome(&ui.dialogue, palette)? else {
            return Err(GameError::new("modern HD preparation dialogue: chrome unavailable"));
        };
        let Some(buttons) = freeze_modern_hd_confirmation(&ui.choices, palette, Some(font))? else {
            return Err(GameError::new("modern HD preparation dialogue: buttons unavailable"));
        };
        let h = Arc::new(ModernHDPreparationDialogue {
            key,
            font: FacilityFontId::of(Some(font)),
            chrome,
            buttons: Arc::new(buttons),
        });
        *slot = Some(h.clone());
        Ok(h)
    }

    /// `appendModernHDPreparationDialogue` 在 HD 文字層下的外框與按鈕（`modernHDText` 非 nil）：先 `appendModernHDConfirmation`
    /// （有按鈕的畫面），成功才 `appendModernHDDialogueChrome`；任何一步失敗（沒有素材、不支援的語系）就不放外框，原生對話框照畫。
    fn append_modern_hd_preparation_dialogue_text(
        &mut self,
        h: Result<Arc<ModernHDPreparationDialogue>>,
        p: &PreparationDialoguePlacement,
    ) {
        let Ok(h) = h else {
            return;
        };
        if p.buttons
            && self.append_modern_hd_confirmation(Some(&h.buttons), p.kind, p.index, p.choice, p.pulse).is_err()
        {
            return;
        }
        self.append_modern_hd_dialogue_chrome(Some(&h.chrome), p.shift);
    }

    /// 整備的穩定畫面（沒有轉場工作）：確認與必要角色提示的 HD 外框、按鈕與頭像。
    ///
    /// Go：`modern_hd_preparation_dialogue.go:112`，`func (g *Game) appendModernHDPreparationDialogue(ui *nativePreparationUIAssets, job *nativeClassUIJob)`（`job == nil`）
    ///
    /// Preparation owns this modal layer exclusively; roster/restore must also
    /// clear a preceding prompt when a caller draws without the outer Game.
    pub(crate) fn append_modern_hd_preparation_dialogue(&mut self) {
        self.modern_hd_overlay = None;
        let Some(p) = self.preparation_dialogue_placement(None) else {
            return;
        };
        let region = rect_intersect(rect(5, 112 + p.shift, 315, 198 + p.shift), rect(0, 0, 320, 200));
        if rect_empty(&region) {
            return;
        }
        if self.modern_hd_text.is_some() {
            let Self { native_preparation_ui, native_class_ui, font, prep_dialogue_hd, .. } = self;
            let h = match (native_preparation_ui.as_ref(), native_class_ui.as_ref()) {
                (Some(ui), Some(class_ui)) => {
                    Self::prepare_modern_hd_preparation_dialogue(ui, &class_ui.palette, font.as_mut(), prep_dialogue_hd)
                }
                _ => Err(GameError::new("modern HD preparation dialogue: source unavailable")),
            };
            self.append_modern_hd_preparation_dialogue_text(h, &p);
        }
        self.modern_hd_overlay =
            self.modern_hd_preparation_dialogue_overlay(self.native_preparation_ui.as_ref(), &p, region);
    }

    /// 整備的轉場畫格：用工作快照的素材（`job.preparationText.assets`）與工作的畫格位置。
    ///
    /// Go：`modern_hd_preparation_dialogue.go:112`（`job != nil`；`draw_native_class_ui_job` 在有 `preparationText` 時呼叫）
    pub(crate) fn append_modern_hd_preparation_dialogue_for_job(&mut self) {
        self.modern_hd_overlay = None;
        let Some(job) = self.native_class_ui_job.as_ref() else {
            return;
        };
        let Some(p) = self.preparation_dialogue_placement(Some(job)) else {
            return;
        };
        let region = rect_intersect(rect(5, 112 + p.shift, 315, 198 + p.shift), rect(0, 0, 320, 200));
        if rect_empty(&region) {
            return;
        }
        if self.modern_hd_text.is_some() {
            let Self { native_class_ui_job, native_class_ui, font, prep_dialogue_hd, .. } = self;
            let ui =
                native_class_ui_job.as_ref().and_then(|job| job.preparation_text.as_ref()).map(|text| &text.assets);
            let h = match (ui, native_class_ui.as_ref()) {
                (Some(ui), Some(class_ui)) => {
                    Self::prepare_modern_hd_preparation_dialogue(ui, &class_ui.palette, font.as_mut(), prep_dialogue_hd)
                }
                _ => Err(GameError::new("modern HD preparation dialogue: source unavailable")),
            };
            self.append_modern_hd_preparation_dialogue_text(h, &p);
        }
        let ui =
            self.native_class_ui_job.as_ref().and_then(|job| job.preparation_text.as_ref()).map(|text| &text.assets);
        self.modern_hd_overlay = self.modern_hd_preparation_dialogue_overlay(ui, &p, region);
    }
}

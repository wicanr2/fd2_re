//! Go 來源：`remake/cmd/fd2/modern_hd_system_confirmation.go`（436 行）。
//!
//! #331 第二片：系統確認框（結束回合、離開遊戲、目前戰況存檔與讀檔、全軍移動、寶箱）的 HD 呈現。確認框建立時
//! （`beginNative…`、`beginNativeTreasurePrompt`）凍結外框、確認按鈕、來源封印與（只開 HD 美術時的）HD 世界；之後每一格
//! 以同一份原生產生器重播（`frame`），只開 HD 美術（F2）時以 HD 世界為底，只有原生對話框實際寫入的像素蓋在上面；HD
//! 文字層開著時文字改以擷取字型畫成 HD。
//!
//! 偏離 Go 的地方（與 #331 第一片的完整獎勵相同，見 `modern_hd_full_reward.rs`）：
//! - 世界取最近一次穩定合成的 HD 世界（`modern_hd_steady_world.rs`），不經 `freezeNativeCommand9MapInput`、
//!   `modernHDCompoundMapScene` 與 `prepareModernHDCommandSteadyStage`；所以 `scene` 欄位沒有，`validate` 與
//!   `bytes.Equal(s.source, h.scene.vga)` 由 `freeze_modern_hd_steady_world` 核對 VGA 取代。
//! - `ui`（Go 指向 `g.nativePreparationUI` 的指標）不保存，重播時直接讀 `self.native_preparation_ui`；封印含素材內容，
//!   素材換了封印就不符。`job` 是工作序號（`NativeClassUIJob::serial`），`theme` 是主題序號。
//! - 只有 HD 呈現開著（`hdPresentationEnabled`）時才建立 `hd`；忠實模式沒有人讀它，也不會因它失敗（Go 在忠實模式也建立
//!   `hd` 並檢查頭像來源，只有 `drawModernHDSystemConfirmation` 與 `stage…` 讀它，兩者在忠實模式都不動作）。
//! - `stageModernHDSystemConfirmation`（換主題時預備新主題的世界）不移植：Rust 沒有凍結的合成輸入，換主題時舊世界以
//!   主題序號作廢，剩下的畫格畫原生對話框全畫面（失敗即關閉的退路，不畫近似畫面）。
//! - `prepareModernHDSystemConfirmation` 末段「已有工作時逐格比對時間軸」只在確認框已安裝後才會被 `stage` 呼叫；建立時
//!   （`freeze`）確認框尚未安裝（Go 的 `g.nativeSystemEndTurnUI == s` 不成立），所以不移植。
//! - 封印是 Rust 自己的位元組序列，只和自己比對。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_system_confirmation.go:18`
///
/// 不 derive `Debug`：外框與確認按鈕沒有全部實作。
#[derive(Clone, Default)]
pub(crate) struct ModernHDSystemConfirmation {
    /// 建立時的穩定來源快照（Go `scene`）：換主題或換介面時重新準備世界用，原版模式也留住。
    pub(crate) scene: Option<NativeMapHDSteady>,
    pub(crate) speaker: i64,
    pub(crate) treasure_seal: [u8; 32],
    pub(crate) world: Option<Arc<ModernHDMapFrame>>,
    /// Go `theme`：世界準備時的主題身分，見 [`Game::modern_theme_token`]。
    pub(crate) theme: u64,
    pub(crate) seal: [u8; 32],
    /// Go `job`：綁定的工作序號（0 是沒有綁定）。
    pub(crate) job: u64,
    pub(crate) kind: FullRewardPhase,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) buttons: Option<Arc<ModernHDConfirmation>>,
    pub(crate) palette: ColorPalette,
}

/// Go：`modern_hd_system_confirmation.go:32`，`type systemQuestionProducer`／`type systemResponseProducer`
///
/// Go 的 `systemConfirmationProducer` 回傳一對閉包；Rust 回傳這個列舉，`question`、`response` 兩個方法就是那一對閉包。
#[derive(Debug, Clone)]
pub(crate) enum SystemConfirmationProducer {
    Treasure(battle::Treasure),
    Exit,
    SaveCurrent,
    LoadCurrent,
    GroupMarch,
    EndTurn,
}

/// Go：`modern_hd_system_confirmation.go:36`，`func systemConfirmationProducer(s *nativeSystemEndTurnUIState) (systemQuestionProducer, systemResponseProducer)`
pub(crate) fn system_confirmation_producer(s: &NativeSystemEndTurnUIState) -> SystemConfirmationProducer {
    if let Some(treasure) = s.treasure.as_ref() {
        SystemConfirmationProducer::Treasure(treasure.reward.clone())
    } else if s.exit_program {
        SystemConfirmationProducer::Exit
    } else if s.save_current {
        SystemConfirmationProducer::SaveCurrent
    } else if s.load_current {
        SystemConfirmationProducer::LoadCurrent
    } else if s.group_march {
        SystemConfirmationProducer::GroupMarch
    } else {
        SystemConfirmationProducer::EndTurn
    }
}

impl SystemConfirmationProducer {
    /// Go 的 `systemQuestionProducer`。
    pub(crate) fn question(
        &self,
        source: &[u8],
        portrait: &dato::Frame,
        strings: &fdtxt::Strings,
        font: &fdtxt::Font,
    ) -> Result<Vec<u8>> {
        Ok(match self {
            Self::Treasure(reward) => {
                campaign::compose_native_treasure_item_question(source, portrait, strings, font, reward.hidden)?
            }
            Self::Exit => campaign::compose_native_battle_exit_question(source, portrait, strings, font)?,
            Self::SaveCurrent => {
                campaign::compose_native_battle_current_save_question(source, portrait, strings, font)?
            }
            Self::LoadCurrent => {
                campaign::compose_native_battle_current_load_question(source, portrait, strings, font)?
            }
            Self::GroupMarch => campaign::compose_native_battle_group_march_question(source, portrait, strings, font)?,
            Self::EndTurn => campaign::compose_native_battle_end_turn_question(source, portrait, strings, font)?,
        })
    }

    /// Go 的 `systemResponseProducer`。
    pub(crate) fn response(
        &self,
        source: &[u8],
        strings: Option<&fdtxt::Strings>,
        font: Option<&fdtxt::Font>,
        accepted: bool,
    ) -> Result<Vec<Vec<u8>>> {
        Ok(match self {
            Self::Treasure(reward) => {
                if !accepted {
                    return Ok(campaign::native_battle_end_turn_response_frames(source, strings, font, false)?);
                }
                match reward.kind.as_str() {
                    "item" => campaign::native_treasure_item_response_frames(
                        source,
                        strings,
                        font,
                        reward.value,
                        reward.hidden,
                    )?,
                    "gold" => campaign::native_treasure_gold_response_frames(
                        source,
                        strings,
                        font,
                        reward.value,
                        reward.hidden,
                    )?,
                    _ => return Err(game_err!("modern HD treasure: unsupported reward source")),
                }
            }
            Self::Exit => campaign::native_battle_exit_response_frames(source, strings, font, accepted)?,
            Self::SaveCurrent => campaign::native_battle_current_save_response_frames(source, strings, font, accepted)?,
            Self::LoadCurrent => campaign::native_battle_current_load_response_frames(source, strings, font, accepted)?,
            Self::GroupMarch => campaign::native_battle_group_march_response_frames(source, strings, font, accepted)?,
            Self::EndTurn => campaign::native_battle_end_turn_response_frames(source, strings, font, accepted)?,
        })
    }
}

/// Transaction latches change during the native workflow; identity and reward
/// source do not. This small seal can be checked in Draw without hashing frames.
///
/// Go：`modern_hd_system_confirmation.go:72`，`func treasureConfirmationSourceSeal(s *nativeSystemEndTurnUIState) [32]byte`
///
/// 簽名改寫：`units` 是 `g.st.Units`（寶箱的演員以索引表示）。封印是 Rust 自己的位元組序列。
pub(crate) fn treasure_confirmation_source_seal(
    s: Option<&NativeSystemEndTurnUIState>,
    units: Option<&[battle::Unit]>,
) -> [u8; 32] {
    let mut h = Sha256::new();
    match s.and_then(|s| s.treasure.as_ref()) {
        Some(p) => {
            let Some(actor) = p.actor.and_then(|at| units.and_then(|units| units.get(at))) else {
                return Sha256::digest(b"missing treasure actor").into();
            };
            h.update(b"treasure");
            h.update((p.reward.kind.len() as u64).to_le_bytes());
            h.update(p.reward.kind.as_bytes());
            h.update([p.reward.native_type, u8::from(p.reward.hidden)]);
            h.update(p.reward.slot.to_le_bytes());
            h.update(p.reward.value.to_le_bytes());
            h.update(p.x.to_le_bytes());
            h.update(p.y.to_le_bytes());
            h.update(actor.battle_fig.to_le_bytes());
            h.update([u8::from(actor.has_battle_fig)]);
        }
        None => h.update(b"no treasure"),
    }
    h.finalize().into()
}

/// Go：`modern_hd_system_confirmation.go:85`，`func systemConfirmationSourcePortrait(s *nativeSystemEndTurnUIState, ui *nativePreparationUIAssets) (dato.Frame, int, error)`
///
/// 簽名改寫：回傳頭像的借用與說話者的 `BattleFig`（Go 回傳頭像複本）；`units` 是 `g.st.Units`。
pub(crate) fn system_confirmation_source_portrait<'a>(
    s: &'a NativeSystemEndTurnUIState,
    ui: Option<&'a NativePreparationUIAssets>,
    units: Option<&[battle::Unit]>,
) -> Result<(&'a dato::Frame, i64)> {
    let Some(ui) = ui else {
        return Err(game_err!("modern HD system confirmation: portrait source unavailable"));
    };
    let Some(p) = s.treasure.as_ref() else {
        return Ok((&ui.portrait, 75));
    };
    let actor = p.actor.and_then(|at| units.and_then(|units| units.get(at)));
    let invalid = || game_err!("modern HD treasure: invalid actor or owner source");
    let Some(actor) = actor else {
        return Err(invalid());
    };
    if !actor.has_battle_fig
        || actor.battle_fig < 0
        || s.portraits.len() != 4
        || s.exit_program
        || s.save_current
        || s.load_current
        || s.group_march
    {
        return Err(invalid());
    }
    for f in &s.portraits {
        if f.width != 80 || f.height != 80 || f.pixels.len() != 6400 {
            return Err(game_err!("modern HD treasure: incomplete actor portrait"));
        }
    }
    // The original treasure producer loads these exact DATO frames by BattleFig.
    Ok((&s.portraits[0], actor.battle_fig))
}

/// Go：`modern_hd_system_confirmation.go:105`，`func systemConfirmationSeal(s *nativeSystemEndTurnUIState) [32]byte`
///
/// 簽名改寫：`ui` 是 `g.nativePreparationUI`（Go 在 `s.hd.ui`），`units` 是 `g.st.Units`。封印是 Rust 自己的位元組序列
/// （含確認按鈕的六張圖格像素）。
pub(crate) fn system_confirmation_seal(
    s: &NativeSystemEndTurnUIState,
    ui: Option<&NativePreparationUIAssets>,
    units: Option<&[battle::Unit]>,
) -> [u8; 32] {
    let (Some(h), Some(ui)) = (s.hd.as_ref(), ui) else {
        return [0; 32];
    };
    if ui.choices.len() <= 52 {
        return [0; 32];
    }
    let mut d = Sha256::new();
    let bytes = |d: &mut Sha256, part: &[u8]| {
        d.update((part.len() as u64).to_le_bytes());
        d.update(part);
    };
    bytes(&mut d, &s.source);
    bytes(&mut d, &s.dialogue);
    bytes(&mut d, &s.question);
    d.update((s.accepted.len() as u64).to_le_bytes());
    for frame in &s.accepted {
        bytes(&mut d, frame);
    }
    d.update((s.canceled.len() as u64).to_le_bytes());
    for frame in &s.canceled {
        bytes(&mut d, frame);
    }
    d.update((s.portraits.len() as u64).to_le_bytes());
    for portrait in &s.portraits {
        d.update(portrait.width.to_le_bytes());
        d.update(portrait.height.to_le_bytes());
        bytes(&mut d, &portrait.pixels);
    }
    d.update([u8::from(s.exit_program), u8::from(s.save_current), u8::from(s.load_current), u8::from(s.group_march)]);
    d.update((ui.dialogue.len() as u64).to_le_bytes());
    for cell in &ui.dialogue {
        d.update(cell.width.to_le_bytes());
        d.update(cell.height.to_le_bytes());
        bytes(&mut d, &cell.pixels);
    }
    d.update(ui.portrait.width.to_le_bytes());
    d.update(ui.portrait.height.to_le_bytes());
    bytes(&mut d, &ui.portrait.pixels);
    for &index in MODERN_HD_CONFIRMATION_INDICES.iter() {
        let cell = &ui.choices[index as usize];
        d.update(index.to_le_bytes());
        d.update(cell.width.to_le_bytes());
        d.update(cell.height.to_le_bytes());
        bytes(&mut d, &cell.pixels);
    }
    d.update(treasure_confirmation_source_seal(Some(s), units));
    d.update(h.speaker.to_le_bytes());
    d.finalize().into()
}

/// Replays only the existing display producer, never its input or transaction.
///
/// Go：`modern_hd_system_confirmation.go:147`，`func (h *modernHDSystemConfirmation) frame(s *nativeSystemEndTurnUIState, source []byte, font *fdtxt.Font, kind fullRewardPhase, index, choice, pulse int, capture *modernHDIndexedText) ([]byte, int, error)`
///
/// 簽名改寫：`ui` 是 `g.nativePreparationUI`（Go 在 `h.ui`）；`accepted_outcome` 取代 Go 驗證時複製狀態再改
/// `acceptedOutcome` 的做法；`units` 是 `g.st.Units`。回 `(畫格, 位移)`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn modern_hd_system_confirmation_frame(
    ui: &NativePreparationUIAssets,
    s: &NativeSystemEndTurnUIState,
    units: Option<&[battle::Unit]>,
    accepted_outcome: bool,
    source: &[u8],
    font: Option<&fdtxt::Font>,
    kind: FullRewardPhase,
    index: i64,
    choice: i64,
    pulse: i64,
    capture: Option<&ModernHDIndexedText>,
) -> Result<(Vec<u8>, i64)> {
    let (portrait, _) = system_confirmation_source_portrait(s, Some(ui), units)?;
    let dialogue = campaign::compose_native_preparation_confirmation_dialogue(source, &ui.dialogue, portrait)?;
    if kind == FULL_REWARD_BLANK_CLOSING {
        if index == 5 {
            return Ok((source.to_vec(), 0));
        }
        let frames = campaign::native_class_list_closing_frames(source, &dialogue).map_err(GameError::from);
        return full_reward_frame_at(frames, index, (index + 1) * 13);
    }
    if kind == FULL_REWARD_OPENING && index < 6 {
        let frames = campaign::native_class_list_opening_frames(source, &dialogue).map_err(GameError::from);
        return full_reward_frame_at(frames, index, (5 - index) * 13);
    }
    let producer = system_confirmation_producer(s);
    // Go 把 nil 的字型與文字交給 campaign 函式，由它們回錯；Rust 的問句簽名要求已載入。
    let strings = ui.status.strings.as_ref();
    let question = producer.question(
        &dialogue,
        portrait,
        strings.ok_or_else(|| game_err!("FDTXT strings unavailable"))?,
        font.ok_or_else(|| game_err!("FDTXT font unavailable"))?,
    )?;
    if kind == FULL_REWARD_CHOICE {
        let frame = campaign::compose_native_confirmation_choices(&question, &ui.choices, choice, pulse)?;
        return Ok((frame, 0));
    }
    if kind == FULL_REWARD_OPENING {
        let frames =
            campaign::native_class_confirmation_opening_frames(&question, &ui.choices).map_err(GameError::from);
        return full_reward_frame_at(frames, index - 6, 0);
    }
    if kind == FULL_REWARD_CHOICE_CLOSING {
        let frames =
            campaign::native_class_confirmation_closing_frames(&question, &ui.choices).map_err(GameError::from);
        return full_reward_frame_at(frames, index, 0);
    }
    if kind == FULL_REWARD_RESPONSE {
        let question_writes = capture.map_or(0, |capture| capture.lock().writes.as_ref().map_or(0, Vec::len));
        let frames = producer.response(&question, strings, font, accepted_outcome)?;
        let index = if index < 0 { frames.len() as i64 - 1 } else { index };
        if let Some(capture) = capture {
            let mut inner = capture.lock();
            if let Some(writes) = inner.writes.as_mut() {
                let limit = question_writes + usize::try_from(index).unwrap_or(0) + 1;
                if limit < writes.len() {
                    let start = writes[limit].start as usize;
                    writes.truncate(limit);
                    inner.runs.truncate(start);
                }
            }
        }
        return full_reward_frame_at(Ok(frames), index, 0);
    }
    Err(game_err!("modern HD system confirmation: unknown phase"))
}

/// `drawModernHDSystemConfirmation` 在改動 `Game` 之前，由唯讀狀態算出的一格畫面計畫。
struct SystemConfirmationFrame {
    kind: FullRewardPhase,
    index: i64,
    frame: Vec<u8>,
    shift: i64,
    region: Rectangle,
    /// 有 HD 世界時，原生對話框實際寫入的像素（去掉底色的 320×200 圖）。
    covered: Option<Picture>,
    capture: Option<ModernHDIndexedText>,
    chrome: Option<ModernHDDialogueChrome>,
    buttons: Option<Arc<ModernHDConfirmation>>,
    speaker: i64,
    choice: i64,
    pulse: i64,
}

impl Game {
    /// Go：`modern_hd_system_confirmation.go:119`，`func (g *Game) freezeModernHDSystemConfirmation(s *nativeSystemEndTurnUIState) bool`
    ///
    /// 簽名改寫：`s` 是尚未安裝的確認框狀態（Go 同樣在安裝前呼叫）。失敗時訊息存在 `load_err`、回 false，呼叫端
    /// 不開確認框。忠實模式（HD 呈現關閉）什麼都不做、回 true（見模組文件）。
    pub(crate) fn freeze_modern_hd_system_confirmation(&mut self, s: &mut NativeSystemEndTurnUIState) -> bool {
        // Go 無條件凍結（演出途中才開 F2 或 F11 時要用），失敗只有 HD 呈現開著才回報。原版模式的失敗是潛伏的：不留
        // `s.hd`，之後換主題時回報「來源不可用」並整個切換失敗。
        let hd_on = self.hd_presentation_enabled();
        let Some(palette) = self.native_class_ui.as_ref().map(|ui| ui.palette.clone()) else {
            if hd_on {
                self.load_err = String::from("modern HD system confirmation: changed source");
            }
            return !hd_on;
        };
        s.hd = Some(ModernHDSystemConfirmation {
            kind: FULL_REWARD_OPENING,
            palette,
            scene: self.native_map_hd_steady.clone(),
            ..Default::default()
        });
        let units = self.st.as_ref().map(|st| st.units.as_slice());
        let speaker = match system_confirmation_source_portrait(s, self.native_preparation_ui.as_ref(), units) {
            Ok((_, speaker)) => speaker,
            Err(err) => {
                if hd_on {
                    self.load_err = err.message().to_string();
                    return false;
                }
                s.hd = None;
                return true;
            }
        };
        let treasure_seal = treasure_confirmation_source_seal(Some(s), units);
        {
            let hd = s.hd.as_mut().unwrap();
            (hd.speaker, hd.treasure_seal) = (speaker, treasure_seal);
        }
        let seal = system_confirmation_seal(s, self.native_preparation_ui.as_ref(), units);
        s.hd.as_mut().unwrap().seal = seal;
        match self.prepare_modern_hd_system_confirmation(s) {
            Ok(h) => s.hd = Some(h),
            Err(err) if hd_on => {
                self.load_err = err.message().to_string();
                return false;
            }
            Err(_) => s.hd = None,
        }
        true
    }

    /// 換主題或換介面時替進行中的系統確認框重新準備（Go `stageModernHDSystemConfirmation`）：以目前的主題與介面重新驗證來源、
    /// 重新凍結外框與確認按鈕、重新準備世界。進行中的確認框沒有 HD 狀態（Go `s.hd == nil`：原版模式建立時凍結失敗）時什麼都不做。
    pub(crate) fn stage_modern_hd_system_confirmation(&mut self) -> Result<StagedAction> {
        let Some(state) = self.native_system_end_turn_ui.take() else { return Ok(Box::new(|_| {})) };
        if state.hd.is_none() {
            self.native_system_end_turn_ui = Some(state);
            return Ok(Box::new(|_| {}));
        }
        let prepared = self.prepare_modern_hd_system_confirmation(&state);
        self.native_system_end_turn_ui = Some(state);
        let h = prepared?;
        Ok(Box::new(move |g: &mut Game| {
            if let Some(state) = g.native_system_end_turn_ui.as_mut() {
                state.hd = Some(h);
            }
        }))
    }

    /// Go：`modern_hd_system_confirmation.go:209`，`func (g *Game) prepareModernHDSystemConfirmation(s *nativeSystemEndTurnUIState, set *modernStoryPortraitSet) (*modernHDSystemConfirmation, error)`
    ///
    /// 簽名改寫：主題固定是目前的 `modern_story_portraits`（換主題的 `stage` 不移植，見模組文件）；回傳準備好的複本。
    pub(crate) fn prepare_modern_hd_system_confirmation(
        &mut self,
        s: &NativeSystemEndTurnUIState,
    ) -> Result<ModernHDSystemConfirmation> {
        let Some(mut h) = s.hd.clone() else {
            return Err(game_err!("modern HD system confirmation: source unavailable"));
        };
        let has_set = self.modern_story_portraits.is_some();
        (h.world, h.theme) = (None, self.modern_theme_token());
        if !self.modern_hd_interface_enabled() && !has_set {
            return Ok(h);
        }
        let changed = |what: &str| game_err!("modern HD system confirmation: {}", what);
        let (Some(ui), Some(class_ui)) = (self.native_preparation_ui.as_ref(), self.native_class_ui.as_ref()) else {
            return Err(changed("changed source"));
        };
        let units = self.st.as_ref().map(|st| st.units.as_slice());
        if system_confirmation_seal(s, Some(ui), units) != h.seal {
            return Err(changed("changed source"));
        }
        if h.palette != class_ui.palette {
            return Err(changed("changed palette"));
        }
        let (portrait, speaker) = system_confirmation_source_portrait(s, Some(ui), units)
            .map_err(|_| changed("changed portrait or treasure source"))?;
        if speaker != h.speaker || treasure_confirmation_source_seal(Some(s), units) != h.treasure_seal {
            return Err(changed("changed portrait or treasure source"));
        }
        // Check native question and both responses independently of the HD writer.
        let producer = system_confirmation_producer(s);
        let strings = ui.status.strings.as_ref();
        let font = ui.status.font.as_ref();
        let dialogue = campaign::compose_native_preparation_confirmation_dialogue(&s.source, &ui.dialogue, portrait)
            .ok()
            .filter(|dialogue| *dialogue == s.dialogue)
            .ok_or_else(|| changed("changed dialogue"))?;
        let question = strings
            .zip(font)
            .and_then(|(strings, font)| producer.question(&dialogue, portrait, strings, font).ok())
            .filter(|question| *question == s.question)
            .ok_or_else(|| changed("changed question"))?;
        for accepted in [false, true] {
            let want = if accepted { &s.accepted } else { &s.canceled };
            let frames = producer
                .response(&question, strings, font, accepted)
                .ok()
                .filter(|frames| frames.len() == want.len())
                .ok_or_else(|| changed("changed response"))?;
            if frames.iter().zip(want).any(|(frame, want)| frame != want) {
                return Err(changed("response differs"));
            }
        }
        if self.modern_hd_interface_enabled() {
            let (dialogue_cells, choices, palette) =
                (ui.dialogue.clone(), ui.choices.clone(), class_ui.palette.clone());
            h.chrome = freeze_modern_hd_dialogue_chrome(&dialogue_cells, &palette)?;
            h.buttons = freeze_modern_hd_confirmation(&choices, &palette, self.font.as_mut())?.map(Arc::new);
            // Go 在複製的 `Game`（`modernHDText` 設成空框）上取擷取字型；Rust 暫時換上空框，驗完換回。
            let previous = self.modern_hd_text.replace(ModernHDTextFrame::default());
            let verified = (|| -> Result<()> {
                let ui = self.native_preparation_ui.as_ref().unwrap();
                let units = self.st.as_ref().map(|st| st.units.as_slice());
                for accepted in [false, true] {
                    let capture = ModernHDIndexedText::new(h.palette.clone());
                    capture.lock().writes = Some(Vec::new());
                    let font = self.modern_hd_facility_font(ui.status.font.as_ref(), Some(&capture));
                    let glyphs = modern_hd_system_confirmation_frame(
                        ui,
                        s,
                        units,
                        accepted,
                        &s.source,
                        font.as_ref(),
                        FULL_REWARD_RESPONSE,
                        -1,
                        0,
                        0,
                        Some(&capture),
                    )
                    .ok()
                    .map(|_| {
                        let inner = capture.lock();
                        let writes = inner.writes.as_ref().map_or(0, Vec::len);
                        (writes, inner.runs.len())
                    });
                    match glyphs {
                        Some((writes, runs)) if writes != 0 && runs == 2 * writes => {}
                        _ => {
                            return Err(game_err!(
                                "modern HD system confirmation: question or response glyph unavailable"
                            ));
                        }
                    }
                }
                Ok(())
            })();
            self.modern_hd_text = previous;
            verified?;
        }
        if let Some(set) = self.modern_story_portraits.as_ref() {
            if !set.portraits.get(&h.speaker).is_some_and(|portrait| portrait.hd_image.is_some()) {
                return Err(changed("source-bound DATO unavailable"));
            }
            if set.map_sprites_hd.len() != 125 {
                return Err(changed("world unavailable"));
            }
            let scene = h.scene.as_ref().ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
            h.world = Some(self.steady_world_from(scene, &s.source)?);
        }
        Ok(h)
    }

    /// Go：`modern_hd_system_confirmation.go:329`，`func (g *Game) bindModernHDSystemConfirmation(kind fullRewardPhase)`
    ///
    /// 把確認框的 HD 狀態接到目前的 `nativeClassUIJob`（Go 存指標，Rust 存序號）與階段。沒有 HD 狀態什麼都不做。
    pub(crate) fn bind_modern_hd_system_confirmation(&mut self, kind: FullRewardPhase) {
        if !self.native_system_end_turn_ui.as_ref().is_some_and(|s| s.hd.is_some()) {
            return;
        }
        let serial = match self.native_class_ui_job.as_ref() {
            Some(job) if job.serial != 0 => job.serial,
            Some(_) => {
                let serial = self.next_native_class_job_serial();
                self.native_class_ui_job.as_mut().unwrap().serial = serial;
                serial
            }
            None => 0,
        };
        if let Some(hd) = self.native_system_end_turn_ui.as_mut().and_then(|s| s.hd.as_mut()) {
            (hd.job, hd.kind) = (serial, kind);
        }
    }

    /// `drawModernHDSystemConfirmation`（Go `modern_hd_system_confirmation.go:335`）的唯讀前半：決定這一格畫什麼。
    /// `Ok(None)` 是 Go 的 `return false`（沒有訊息）；`Err` 是 Go 設 `g.loadErr` 後 `return false`。
    fn plan_modern_hd_system_confirmation(&self) -> Result<Option<SystemConfirmationFrame>> {
        if !self.hd_presentation_enabled() {
            return Ok(None);
        }
        let Some(s) = self.native_system_end_turn_ui.as_ref() else {
            return Ok(None);
        };
        let Some(h) = s.hd.as_ref() else {
            return Ok(None);
        };
        let (Some(class_ui), Some(ui)) = (self.native_class_ui.as_ref(), self.native_preparation_ui.as_ref()) else {
            return Ok(None);
        };
        let units = self.st.as_ref().map(|st| st.units.as_slice());
        if treasure_confirmation_source_seal(Some(s), units) != h.treasure_seal {
            return Ok(None);
        }
        let job = self.native_class_ui_job.as_ref();
        let (mut kind, mut index) = (h.kind, -1);
        if let Some(job) = job {
            if job.serial == 0 || job.serial != h.job {
                return Ok(None);
            }
            index = job.frame;
        } else if self.native_system_end_turn_confirm {
            kind = FULL_REWARD_CHOICE;
        } else if self.native_system_end_turn_delay <= 0 && !s.treasure.as_ref().is_some_and(|t| t.await_ack) {
            return Ok(None);
        }
        let palette = &class_ui.palette;
        let capture = self.modern_hd_text.is_some().then(|| {
            let capture = ModernHDIndexedText::new(palette.clone());
            capture.lock().writes = Some(Vec::new());
            capture
        });
        let font = self.modern_hd_facility_font(ui.status.font.as_ref(), capture.as_ref());
        let pulse = self.native_class_ui_pulse / 2;
        let replay = |source: &[u8], font: Option<&fdtxt::Font>, capture: Option<&ModernHDIndexedText>| {
            modern_hd_system_confirmation_frame(
                ui,
                s,
                units,
                s.accepted_outcome,
                source,
                font,
                kind,
                index,
                s.choice,
                pulse,
                capture,
            )
        };
        let (mut frame, shift) = replay(&s.source, font.as_ref(), capture.as_ref())?;
        if kind == FULL_REWARD_CHOICE {
            let (question, ok) = self.compose_native_confirmation_mouth(&frame, &s.portraits);
            if !ok {
                return Err(game_err!("modern HD system confirmation: mouth unavailable"));
            }
            frame = question;
        }
        let mut region = rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200));
        if job.is_some_and(|job| job.frame == job.frames.len() as i64 && !job.restore.is_empty()) {
            region = Rectangle::default();
        }
        let mut covered = None;
        if self.modern_hd_world_visible && self.modern_hd_world_current(h.world.as_ref(), h.theme) {
            let layer = overwrite_layer(64000, palette, |dst| {
                let (mut pixels, _) = replay(dst, ui.status.font.as_ref(), None)?;
                if kind == FULL_REWARD_CHOICE {
                    pixels = self.compose_native_confirmation_mouth(&pixels, &s.portraits).0;
                }
                dst.copy_from_slice(&pixels);
                Ok(())
            })?;
            let mask: Vec<bool> = layer.iter().map(|pixel| pixel[3] != 0).collect();
            covered = Some(masked_dialogue_picture(&frame, &mask, palette)?);
        }
        Ok(Some(SystemConfirmationFrame {
            kind,
            index,
            frame,
            shift,
            region,
            covered,
            capture,
            chrome: h.chrome.clone(),
            buttons: h.buttons.clone(),
            speaker: h.speaker,
            choice: s.choice,
            pulse,
        }))
    }

    /// Go：`modern_hd_system_confirmation.go:335`，`func (g *Game) drawModernHDSystemConfirmation(screen *ebiten.Image) bool`
    pub(crate) fn draw_modern_hd_system_confirmation(&mut self, screen: &mut Picture) -> bool {
        let plan = match self.plan_modern_hd_system_confirmation() {
            Ok(Some(plan)) => plan,
            Ok(None) => return false,
            Err(err) => {
                self.load_err = err.message().to_string();
                return false;
            }
        };
        let SystemConfirmationFrame { kind, index, frame, shift, region, covered, capture, .. } = &plan;
        if let Some(pixels) = covered {
            self.clear_modern_hd_text();
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(2.0, 2.0);
            screen.draw_image(pixels, &op);
        } else {
            self.present_native_class_frame(screen, frame);
        }
        if !rect_empty(region) {
            self.append_modern_hd_dialogue_chrome(plan.chrome.as_ref(), *shift);
            let clip = rect(region.min.x * 2, region.min.y * 2, region.max.x * 2, region.max.y * 2);
            for run in modern_hd_written_runs(capture.as_ref()) {
                let mut run = run.freeze_layout();
                run.y += (*shift * 2) as f64;
                run.clip = rect_intersect(rect_add(run.clip, Point { x: 0, y: *shift * 2 }), clip);
                if !rect_empty(&run.clip)
                    && let Some(text) = self.modern_hd_text.as_ref()
                {
                    text.runs.push(run);
                }
            }
            if let Some(portrait) = self
                .modern_story_portraits
                .as_ref()
                .and_then(|set| set.portraits.get(&plan.speaker))
                .filter(|portrait| portrait.hd_image.is_some())
            {
                self.modern_hd_overlay = Some(ModernHDOverlay {
                    portrait: Some(portrait.clone()),
                    mirror_x: true,
                    rect: rect(16, (115 + *shift) * 2, 176, (195 + *shift) * 2),
                    clip,
                });
            }
            if let Err(err) =
                self.append_modern_hd_confirmation(plan.buttons.as_ref(), *kind, *index, plan.choice, plan.pulse)
            {
                self.load_err = err.message().to_string();
                return false;
            }
        }
        if let Some(job) = self.native_class_ui_job.as_mut() {
            job.drawn = true;
        }
        true
    }
}

#[cfg(test)]
#[path = "modern_hd_system_confirmation_test.rs"]
mod tests;

//! 教會各服務面板的開框、收框與回返（R8 教會轉場）。
//!
//! Go 來源：`native_church_roster_ui.go`、`native_church_revive_ui.go`、`native_church_transfer_ui.go`、
//! `native_church_status_ui.go`、`native_class_ui_lifecycle.go` 與 `native_class_ui.go` 的教會部分。
//! 與 Go 相同，服務面板的轉場都放在 `native_class_ui_job`（教會主選單的開收框才用 `native_church_ui_job`），
//! 所以確認框嘴型與脈衝只在開框播完之後才走。
//!
//! 各面板的最終畫格由 `native_church_panels.rs` 的 `compose_church_panel`（依 `church_mode` 合成）提供；
//! 本檔的 `church_*_frame` 只補上 Go 各 `composeNativeChurch*Frame` 開頭的模式與資料檢查。
//!
//! HD 綁定（#330 第五片）：Go 的 `bindModernFacilityList`、`bindModernFacilityReply`、`bindModernChurchConfirmation`、
//! `bindModernFacilitySuccessTimeline` 在原生工作公開之前執行，忠實模式也照 Go 執行；描述不改原生畫格、時序與延續。
//! Go 各呼叫端自己選綁定函式；Rust 的清單開收框是共用段，以 [`ChurchListBind`] 指出該用哪一個。狀態面板的
//! `statusText` 快照只給 HD 狀態轉場繪製（#331）用，Rust 一律不建立（不論 HD 是否開著），畫原生畫格。

use super::*;

/// Rust 新增：清單開收框共用段要掛哪一種 HD 綁定（Go 由各呼叫端自己選）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChurchListBind {
    /// `bindModernFacilityList`
    List,
    /// `bindModernFacilityReply`
    Reply,
    /// 沒有綁定（`beginNativeChurchReviveDialogueClosing`）
    Plain,
}

impl Game {
    /// Go 各服務清單共用的六格開框（`campaign.NativeClassListOpeningFrames`）。Rust 新增的共用段，沒有 Go 對應。
    fn begin_church_list_opening(&mut self, final_frame: Option<Vec<u8>>, bind: ChurchListBind) -> bool {
        let Some(final_frame) = final_frame else {
            return false;
        };
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return false;
        }
        let frames = match campaign::native_class_list_opening_frames(&source, &final_frame) {
            Ok(frames) if frames.len() == 6 => frames,
            _ => return false,
        };
        let mut job = NativeClassUIJob { frames, ..Default::default() };
        match bind {
            ChurchListBind::List => self.bind_modern_facility_list(&mut job, &source, &final_frame, false),
            ChurchListBind::Reply => self.bind_modern_facility_reply(&mut job, &final_frame, false),
            ChurchListBind::Plain => {}
        }
        self.native_class_ui_job = Some(job);
        true
    }

    /// Go 各服務清單共用的五格收框，再以主選單底圖還原一格。Rust 新增的共用段，沒有 Go 對應。
    fn begin_church_list_closing(
        &mut self,
        final_frame: Option<Vec<u8>>,
        after: Option<ChurchAfter>,
        bind: ChurchListBind,
    ) -> bool {
        let Some(final_frame) = final_frame else {
            return false;
        };
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return false;
        }
        let frames = match campaign::native_class_list_closing_frames(&source, &final_frame) {
            Ok(frames) if frames.len() == 5 => frames,
            _ => return false,
        };
        let mut job = NativeClassUIJob { frames, restore: source.clone(), after, ..Default::default() };
        match bind {
            ChurchListBind::List => self.bind_modern_facility_list(&mut job, &source, &final_frame, true),
            ChurchListBind::Reply => self.bind_modern_facility_reply(&mut job, &final_frame, true),
            ChurchListBind::Plain => {}
        }
        self.native_class_ui_job = Some(job);
        true
    }

    /// Go `composeNativeChurchRosterFrame` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_roster_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none()
            || !matches!(self.church_mode.as_str(), "status_roster" | "transfer_source" | "transfer_dest")
            || self.church_ids.is_empty()
        {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// Go `composeNativeChurchReviveListFrame` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_revive_list_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none() || self.church_mode != "revive" || self.church_ids.is_empty() {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// Go `composeNativeClassListFrame` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_class_list_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none() || self.church_mode != "class" || self.church_ids.is_empty() {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// Go `composeNativeChurchTransferItemFrame` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_transfer_item_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none()
            || self.church_mode != "transfer_item"
            || self.church_transfer_source < 0
            || self.church_transfer_items.is_empty()
            || !self.party_roster.contains_key(&self.church_transfer_source)
        {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// Go `composeNativeChurchTransferFullMessage` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_transfer_full_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none()
            || self.church_mode != "transfer_full"
            || self.church_transfer_dest < 0
            || !self.party_roster.get(&self.church_transfer_dest).is_some_and(|u| u.has_native_identity)
        {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// Go `composeNativeChurchReviveMessage` 開頭的檢查，再交給 `compose_church_panel`。
    pub(crate) fn church_revive_message_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_class_ui.is_none()
            || !matches!(self.church_mode.as_str(), "revive_empty" | "revive_insufficient")
        {
            return None;
        }
        self.compose_church_panel().ok()
    }

    /// 名冊（狀態、轉讓來源與轉讓對象）的六格開框。
    ///
    /// Go：`native_church_roster_ui.go:66`，`func (g *Game) beginNativeChurchRosterOpening() bool`
    pub(crate) fn begin_native_church_roster_opening(&mut self) -> bool {
        let final_frame = self.church_roster_frame();
        self.begin_church_list_opening(final_frame, ChurchListBind::List)
    }

    /// 名冊的五格收框與主選單底圖還原，之後執行 `after`。
    ///
    /// Go：`native_church_roster_ui.go:83`，`func (g *Game) beginNativeChurchRosterClosing(after func()) bool`
    pub(crate) fn begin_native_church_roster_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_roster_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::List)
    }

    /// 復活候選清單的六格開框。
    ///
    /// Go：`native_church_revive_ui.go:87`，`func (g *Game) beginNativeChurchReviveListOpening() bool`
    pub(crate) fn begin_native_church_revive_list_opening(&mut self) -> bool {
        let final_frame = self.church_revive_list_frame();
        self.begin_church_list_opening(final_frame, ChurchListBind::List)
    }

    /// 復活候選清單的五格收框與底圖還原。
    ///
    /// Go：`native_church_revive_ui.go:104`，`func (g *Game) beginNativeChurchReviveListClosing(after func()) bool`
    pub(crate) fn begin_native_church_revive_list_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_revive_list_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::List)
    }

    /// 復活確認的問句（對話框底圖加 FDTXT 問句、角色名與費用，不含是／否）。
    ///
    /// Go：`native_church_revive_ui.go:123`，`func (g *Game) composeNativeChurchReviveQuestion() ([]byte, bool)`
    pub(crate) fn compose_native_church_revive_question(&mut self) -> (Vec<u8>, bool) {
        let Some(unit) = self.party_roster.get(&self.church_revive_id) else {
            return (Vec::new(), false);
        };
        if self.native_class_ui.is_none() || !unit.has_native_identity || self.church_revive_fee < 0 {
            return (Vec::new(), false);
        }
        let name_text_index = unit.native_identity + 1;
        let (background, ok) = self.compose_native_church_dialogue_base();
        if !ok {
            return (Vec::new(), false);
        }
        let a = self.native_class_ui.as_ref().unwrap();
        match campaign::compose_native_revive_confirmation_question(
            &background,
            a.strings.as_ref(),
            a.font.as_ref(),
            name_text_index,
            self.church_revive_fee,
        ) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// 復活確認的四格是／否開框，並重設確認脈衝。
    ///
    /// Go：`native_church_revive_ui.go:158`，`func (g *Game) beginNativeChurchReviveConfirmationOpening() bool`
    pub(crate) fn begin_native_church_revive_confirmation_opening(&mut self) -> bool {
        let (question, ok) = self.compose_native_church_revive_question();
        if !ok {
            return false;
        }
        self.begin_church_confirmation_opening(&question)
    }

    /// 復活確認的關框：是／否四格收合，再接對話框五格收合與底圖還原。
    ///
    /// Go：`native_church_revive_ui.go:174`，`func (g *Game) beginNativeChurchReviveConfirmationClosing(after func()) bool`
    pub(crate) fn begin_native_church_revive_confirmation_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let (question, ok) = self.compose_native_church_revive_question();
        if !ok {
            return false;
        }
        self.begin_church_confirmation_closing(&question, after)
    }

    /// 只收是／否四格（0x197e5），對話框留著給 FDTXT 504 或復活成功演出用；沒有底圖還原。
    ///
    /// Go：`native_church_revive_ui.go:208`，`func (g *Game) beginNativeChurchReviveChoiceClosing(after func()) bool`
    pub(crate) fn begin_native_church_revive_choice_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let (question, ok) = self.compose_native_church_revive_question();
        if !ok {
            return false;
        }
        let a = self.native_class_ui.as_ref().unwrap();
        let frames = match campaign::native_class_confirmation_closing_frames(&question, &a.choices) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return false,
        };
        let mut job = NativeClassUIJob { frames, after, ..Default::default() };
        self.bind_modern_church_confirmation(&mut job, "choice_only");
        self.native_class_ui_job = Some(job);
        true
    }

    /// 沒有可復活的人（FDTXT 588）時的提示框：模式改成 `revive_empty`，六格開框；失敗就回主選單。
    ///
    /// Go：`native_church_revive_ui.go:267`，`func (g *Game) openNativeChurchReviveEmpty()`
    pub(crate) fn open_native_church_revive_empty(&mut self) {
        self.church_mode = String::from("revive_empty");
        let final_frame = self.church_revive_message_frame();
        if !self.begin_church_list_opening(final_frame, ChurchListBind::Reply) {
            self.return_to_native_church_menu();
        }
    }

    /// 復活提示訊息（沒有候選或金錢不足）的五格收框與底圖還原。
    ///
    /// Go：`native_church_revive_ui.go:287`，`func (g *Game) beginNativeChurchReviveMessageClosing(after func()) bool`
    pub(crate) fn begin_native_church_revive_message_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_revive_message_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::Reply)
    }

    /// 復活問句對話框（不含是／否）的五格收框與底圖還原。
    ///
    /// Go：`native_church_revive_ui.go:306`，`func (g *Game) beginNativeChurchReviveDialogueClosing(after func()) bool`
    pub(crate) fn begin_native_church_revive_dialogue_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let (question, ok) = self.compose_native_church_revive_question();
        if !ok {
            return false;
        }
        self.begin_church_list_closing(Some(question), after, ChurchListBind::Plain)
    }

    /// 復活成功演出：九格動畫、調色盤升降與最終畫格的時間軸，播完才執行 `after`。
    ///
    /// Go：`native_church_revive_ui.go:325`，`func (g *Game) beginNativeChurchReviveSuccess(after func()) bool`
    /// 時間軸由 `church_revive_timeline_with_stages` 組成，再以 `bindModernFacilitySuccessTimeline` 綁定（忠實模式也綁定）。
    pub(crate) fn begin_native_church_revive_success(&mut self, after: Option<ChurchAfter>) -> bool {
        let Ok((mut timeline, stages, deltas)) = self.church_revive_timeline_with_stages() else {
            return false;
        };
        self.bind_modern_facility_success_timeline(&mut timeline, 14, &stages, &deltas);
        self.native_class_ui_job = Some(NativeClassUIJob { timeline, after, ..Default::default() });
        true
    }

    /// 回復活候選清單；沒有候選時改開「沒有可復活的人」提示。
    ///
    /// Go：`native_church_revive_ui.go:418`，`func (g *Game) returnToNativeReviveList()`
    pub(crate) fn return_to_native_revive_list(&mut self) {
        self.church_mode = String::from("revive");
        self.church_ids = self.church_candidates("revive");
        self.church_revive_id = -1;
        self.church_revive_fee = 0;
        self.church_sel = 0;
        self.church_vertical_start = 0;
        if self.church_ids.is_empty() {
            self.open_native_church_revive_empty();
            return;
        }
        self.native_church_text_index = 589;
        self.begin_native_church_revive_list_opening();
    }

    /// 轉讓物品清單的六格開框。
    ///
    /// Go：`native_church_transfer_ui.go:68`，`func (g *Game) beginNativeChurchTransferItemOpening() bool`
    pub(crate) fn begin_native_church_transfer_item_opening(&mut self) -> bool {
        let final_frame = self.church_transfer_item_frame();
        self.begin_church_list_opening(final_frame, ChurchListBind::List)
    }

    /// 轉讓物品清單的五格收框與底圖還原。
    ///
    /// Go：`native_church_transfer_ui.go:85`，`func (g *Game) beginNativeChurchTransferItemClosing(after func()) bool`
    pub(crate) fn begin_native_church_transfer_item_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_transfer_item_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::List)
    }

    /// 回轉讓來源名冊（FDTXT 512），重算有可轉讓物品的人並播名冊開框。
    ///
    /// Go：`native_church_transfer_ui.go:104`，`func (g *Game) returnToNativeTransferSource()`
    pub(crate) fn return_to_native_transfer_source(&mut self) {
        self.church_mode = String::from("transfer_source");
        self.church_transfer_dest = -1;
        self.church_ids = self.church_transfer_source_ids();
        self.church_sel = 0;
        self.church_roster_start = 0;
        self.church_item_start = 0;
        self.native_church_text_index = 512;
        self.begin_native_church_roster_opening();
    }

    /// 轉讓對象物品欄已滿（FDTXT 506）提示框的六格開框。
    ///
    /// Go：`native_church_transfer_ui.go:149`，`func (g *Game) beginNativeChurchTransferFullOpening() bool`
    pub(crate) fn begin_native_church_transfer_full_opening(&mut self) -> bool {
        let final_frame = self.church_transfer_full_frame();
        self.begin_church_list_opening(final_frame, ChurchListBind::Reply)
    }

    /// 物品欄已滿提示框的五格收框與底圖還原。
    ///
    /// Go：`native_church_transfer_ui.go:166`，`func (g *Game) beginNativeChurchTransferFullClosing(after func()) bool`
    pub(crate) fn begin_native_church_transfer_full_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_transfer_full_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::Reply)
    }

    /// 轉職候選清單的六格開框。
    ///
    /// Go：`native_class_ui_lifecycle.go:39`，`func (g *Game) beginNativeClassListOpening() bool`
    pub(crate) fn begin_native_class_list_opening(&mut self) -> bool {
        let final_frame = self.church_class_list_frame();
        self.begin_church_list_opening(final_frame, ChurchListBind::List)
    }

    /// 轉職候選清單的五格收框與底圖還原。
    ///
    /// Go：`native_class_ui_lifecycle.go:56`，`func (g *Game) beginNativeClassListClosing(after func()) bool`
    pub(crate) fn begin_native_class_list_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let final_frame = self.church_class_list_frame();
        self.begin_church_list_closing(final_frame, after, ChurchListBind::List)
    }

    /// 轉職確認的資產與問句角色名索引（頭像編號加 1）；不在轉職確認時回 `None`。
    ///
    /// Go：`native_class_ui.go:153`，`func (g *Game) nativeClassConfirmationState() (*nativeClassUIAssets, int, bool)`
    /// Go 一併回傳資產指標；Rust 呼叫端另借 `native_class_ui`，這裡只回索引。
    pub(crate) fn native_class_confirmation_state(&self) -> Option<i64> {
        if self.native_class_ui.is_none() || self.church_mode != "class_confirm" || self.church_class_id < 0 {
            return None;
        }
        let unit = self.party_roster.get(&self.church_class_id)?;
        if unit.portrait < 0 {
            return None;
        }
        Some(unit.portrait + 1)
    }

    /// 轉職確認的問句（對話框底圖加 FDTXT 問句與角色名，不含是／否）。
    ///
    /// Go：`native_class_ui.go:165`，`func (g *Game) composeNativeClassConfirmationQuestion() ([]byte, bool)`
    pub(crate) fn compose_native_class_confirmation_question(&mut self) -> (Vec<u8>, bool) {
        let Some(name_text_index) = self.native_class_confirmation_state() else {
            return (Vec::new(), false);
        };
        let (background, ok) = self.compose_native_church_dialogue_base();
        if !ok {
            return (Vec::new(), false);
        }
        let a = self.native_class_ui.as_ref().unwrap();
        match campaign::compose_native_class_confirmation_question(
            &background,
            a.strings.as_ref(),
            a.font.as_ref(),
            name_text_index,
        ) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// Go 復活與轉職確認共用的四格是／否開框段（含 `resetNativeClassUIPulse`）。Rust 新增的共用段。
    fn begin_church_confirmation_opening(&mut self, question: &[u8]) -> bool {
        let a = self.native_class_ui.as_ref().unwrap();
        let frames = match campaign::native_class_confirmation_opening_frames(question, &a.choices) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return false,
        };
        self.reset_native_class_ui_pulse();
        let mut job = NativeClassUIJob { frames, ..Default::default() };
        self.bind_modern_church_confirmation(&mut job, "opening");
        self.native_class_ui_job = Some(job);
        true
    }

    /// Go 復活與轉職確認共用的關框段：是／否四格加對話框五格，最後以主選單底圖還原。Rust 新增的共用段。
    fn begin_church_confirmation_closing(&mut self, question: &[u8], after: Option<ChurchAfter>) -> bool {
        let a = self.native_class_ui.as_ref().unwrap();
        let mut frames = match campaign::native_class_confirmation_closing_frames(question, &a.choices) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return false,
        };
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return false;
        }
        let (dialogue, ok) = self.compose_native_church_dialogue_base();
        if !ok {
            return false;
        }
        match campaign::native_class_list_closing_frames(&source, &dialogue) {
            Ok(dialogue_frames) if dialogue_frames.len() == 5 => frames.extend(dialogue_frames),
            _ => return false,
        }
        let mut job = NativeClassUIJob { frames, restore: source, after, ..Default::default() };
        self.bind_modern_church_confirmation(&mut job, "closing");
        self.native_class_ui_job = Some(job);
        true
    }

    /// 轉職確認的四格是／否開框，並重設確認脈衝。
    ///
    /// Go：`native_class_ui_lifecycle.go:75`，`func (g *Game) beginNativeClassConfirmationOpening() bool`
    pub(crate) fn begin_native_class_confirmation_opening(&mut self) -> bool {
        let (question, ok) = self.compose_native_class_confirmation_question();
        if !ok {
            return false;
        }
        self.begin_church_confirmation_opening(&question)
    }

    /// 轉職確認的關框：是／否四格收合，再接對話框五格收合與底圖還原。
    ///
    /// Go：`native_class_ui_lifecycle.go:89`，`func (g *Game) beginNativeClassConfirmationClosing(after func()) bool`
    pub(crate) fn begin_native_class_confirmation_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let (question, ok) = self.compose_native_class_confirmation_question();
        if !ok {
            return false;
        }
        self.begin_church_confirmation_closing(&question, after)
    }

    /// 回轉職候選清單（保留候選名單），播清單開框。
    ///
    /// Go：`native_class_ui_lifecycle.go:279`，`func (g *Game) returnToNativeClassList()`
    pub(crate) fn return_to_native_class_list(&mut self) {
        self.church_mode = String::from("class");
        self.church_branches = Vec::new();
        self.church_class_id = -1;
        self.church_sel = 0;
        self.church_vertical_start = 0;
        self.begin_native_class_list_opening();
    }

    /// 教會狀態檢視用的能力值頁與指令頁（沒有指令時指令頁是空的）。
    ///
    /// Go：`native_church_status_ui.go:10`，`func (g *Game) prepareNativeChurchStatus(id int) ([]byte, []byte, bool)`
    /// Go 經 `prepareNativeUnitStatus`（`:19`）丟掉面板資料；Rust 直接呼叫 `prepare_native_unit_status_data`。
    pub(crate) fn prepare_native_church_status(&self, id: i64) -> Option<(Vec<u8>, Vec<u8>)> {
        let unit = self.party_roster.get(&id)?;
        let (_, status, commands) = self.prepare_native_unit_status_data(Some(unit))?;
        Some((status, commands))
    }

    /// 開教會狀態檢視：合成能力值與指令兩頁，以主選單底圖為底播 12 格開框（0x17AED）。
    ///
    /// Go：`native_church_status_ui.go:69`，`func (g *Game) beginNativeChurchStatus(id int) bool`
    /// `preflightModernHDItemPanel` 在 HD 介面關閉時回 true；HD 介面開著時屬 R6。
    pub(crate) fn begin_native_church_status(&mut self, id: i64) -> bool {
        let Some(unit) = self.party_roster.get(&id) else {
            return false;
        };
        let Some((data, status, commands)) = self.prepare_native_unit_status_data(Some(unit)) else {
            return false;
        };
        // Go 在 HD 介面開著時先跑 `preflightModernHDItemPanel`（`modern_hd_item_panel_chrome.go:98`）準備 HD 狀態面板；
        // Rust 的 HD 面板屬 R6，HD 介面開著也照原生面板畫，不在這裡中斷。
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return false;
        }
        let Ok(frames) = native_church_panel_frames(&source, &status, true) else {
            return false;
        };
        let status_text = self.church_status_text(&source, Some(&data), NATIVE_STATUS_OPENING, false);
        self.church_mode = String::from("status_view");
        self.church_status_id = id;
        self.church_status_panel = status;
        self.church_command_panel = commands;
        self.church_status_data = Some(data);
        self.native_class_ui_job = Some(NativeClassUIJob { frames, status_text, ..Default::default() });
        true
    }

    /// 能力值頁捲到指令頁：下半部先 7 步收下（能力值頁），再 7 步升起（指令頁），共 14 格；播完換成指令頁模式。
    ///
    /// Go：`native_church_status_ui.go:99`，`func (g *Game) beginNativeChurchStatusCommandTransition() bool`
    pub(crate) fn begin_native_church_status_command_transition(&mut self) -> bool {
        if self.church_status_panel.len() != 320 * 200 || self.church_command_panel.len() != 320 * 200 {
            return false;
        }
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return false;
        }
        let mut frames = Vec::with_capacity(14);
        let steps = (0..=6)
            .map(|i| (&self.church_status_panel, i))
            .chain((0..=6).rev().map(|i| (&self.church_command_panel, i)));
        for (panel, step) in steps {
            let Ok(frame) = native_church_bottom_panel_frame(&source, panel, step) else {
                return false;
            };
            frames.push(frame);
        }
        let status_text =
            self.church_status_text(&source, self.church_status_data.as_ref(), NATIVE_STATUS_TO_COMMANDS, false);
        self.native_class_ui_job = Some(NativeClassUIJob {
            frames,
            after: Some(Box::new(|g: &mut Game| g.church_mode = String::from("status_commands"))),
            status_text,
            ..Default::default()
        });
        true
    }

    /// 關教會狀態檢視：12 格收框，以主選單底圖還原後回狀態名冊；畫格做不出來時直接回名冊。
    ///
    /// Go：`native_church_status_ui.go:130`，`func (g *Game) closeNativeChurchStatus(panel []byte)`
    pub(crate) fn close_native_church_status(&mut self, panel: &[u8]) {
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            self.return_to_native_status_roster();
            return;
        }
        let Ok(frames) = native_church_panel_frames(&source, panel, false) else {
            self.return_to_native_status_roster();
            return;
        };
        let commands = self.church_mode == "status_commands";
        let status_text =
            self.church_status_text(&source, self.church_status_data.as_ref(), NATIVE_STATUS_CLOSING, commands);
        self.native_class_ui_job = Some(NativeClassUIJob {
            frames,
            restore: source,
            after: Some(Box::new(|g: &mut Game| g.return_to_native_status_roster())),
            status_text,
            ..Default::default()
        });
    }

    /// 回狀態名冊：清掉狀態頁，保留名冊的選擇與捲動位置，播名冊開框。
    ///
    /// Go：`native_church_status_ui.go:147`，`func (g *Game) returnToNativeStatusRoster()`
    pub(crate) fn return_to_native_status_roster(&mut self) {
        self.church_mode = String::from("status_roster");
        self.church_status_id = -1;
        self.church_status_panel = Vec::new();
        self.church_command_panel = Vec::new();
        self.church_status_data = None;
        self.begin_native_church_roster_opening();
    }

    /// Go 的 `snapshotNativeStatusTransition` 只給 HD 狀態轉場繪製（R6）讀；HD 呈現關閉時不建立，
    /// 否則 `draw_native_class_ui_job` 會走 R6 分支。Rust 新增的守門，見本檔開頭。HD 狀態轉場畫法移植（R6）後再改回
    /// 依 HD 呈現建立。
    fn church_status_text(
        &self,
        source: &[u8],
        data: Option<&NativeUnitStatusData>,
        kind: NativeStatusTransitionKind,
        commands: bool,
    ) -> Option<NativeStatusTransitionText> {
        // Rust 還沒有 HD 狀態轉場的畫法（`draw_native_class_ui_job` 遇到 `status_text` 會停在 R6 的 `todo!`），所以一律
        // 不建立，畫原生畫格。Go 在 HD 文字缺席時（只開 HD 美術）也是畫原生畫格，只多疊 HD 頭像（R6）。
        let _ = (source, data, kind, commands);
        None
    }
}

#[cfg(test)]
#[path = "native_church_transitions_test.rs"]
mod native_church_transitions_test;

//! Go 來源：`remake/cmd/fd2/native_church_ui.go`（283 行）。
//!
//! 骨架：Go 檔的 16 個函式中產生 5 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! E 組另補移植 `stepNativeChurchUIPulseTick`（`r8`，`stepNativeChurchUILifecycle` 在教會主選單每幀呼叫）。
//! `drawNativeChurchUIJob`（R5）不移植；`job.drawn` 由呈現回報設定。
//! R8 教會轉場補移植主選單關框、對話底圖、輸入阻擋與回主選單；各服務面板的開框與收框在
//! `native_church_ui/native_church_transitions.rs`，輸入處理在 `native_church_ui/native_church_services.rs`。

use super::*;

mod native_church_panels;
mod native_church_services;
mod native_church_transitions;

/// 教會轉場的延續（Go 的 `after func()`）。Rust 新增的別名，沒有 Go 對應。
pub(crate) type ChurchAfter = Box<dyn FnOnce(&mut Game) + Send>;

/// Go：`native_church_ui.go:27`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Default)]
pub(crate) struct NativeChurchUIJob {
    pub(crate) service_menu: Option<Box<NativeServiceMenuPresentation>>,
    pub(crate) frames: Vec<Vec<u8>>,
    pub(crate) restore: Vec<u8>,
    pub(crate) frame: i64,
    pub(crate) drawn: bool,
    pub(crate) after: Option<Box<dyn FnOnce(&mut Game) + Send>>,
}

/// Go：`native_church_ui.go:36`，`func parseNativeChurchShotState(spec string) (selection, pulse, gold int, ok bool)`
pub(crate) fn parse_native_church_shot_state(spec: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 3 {
        return None;
    }
    let selection = parts[0].parse::<i64>().ok().filter(|v| (0..=3).contains(v))?;
    let pulse = parts[1].parse::<i64>().ok().filter(|v| (0..=3).contains(v))?;
    let gold = parts[2].parse::<i64>().ok().filter(|v| (0..=99999999).contains(v))?;
    Some((selection, pulse, gold))
}

impl Game {
    /// Go：`native_church_ui.go:97`，`func (g *Game) composeNativeChurchScene() ([]byte, bool)`
    ///
    /// Go 把 `a.strings`／`a.font`（可為 nil）直接交給 `campaign.ComposeNativeChurchScene`；Rust 的
    /// campaign 函式收借用，所以 nil 時與 campaign 回錯誤一樣回 `false`。
    pub(crate) fn compose_native_church_scene(&self) -> (Vec<u8>, bool) {
        let Some(a) = self.native_class_ui.as_ref() else {
            return (Vec::new(), false);
        };
        if a.entries.len() <= 16 || self.native_church_text_index < 0 {
            return (Vec::new(), false);
        }
        let (Some(strings), Some(font)) = (a.strings.as_ref(), a.font.as_ref()) else {
            return (Vec::new(), false);
        };
        match campaign::compose_native_church_scene(
            &a.background,
            &a.entries[1],
            &a.dialogue,
            &a.digits,
            &a.portrait,
            strings,
            font,
            self.gold,
            self.native_church_text_index,
        ) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// Go：`native_church_ui.go:120`，`func (g *Game) composeNativeChurchSourceFrame() ([]byte, bool)`
    pub(crate) fn compose_native_church_source_frame(&self) -> (Vec<u8>, bool) {
        let (scene, ok) = self.compose_native_church_scene();
        if !ok {
            return (Vec::new(), false);
        }
        match campaign::native_church_menu_base(&scene) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// Go：`native_church_ui.go:152`，`func (g *Game) beginNativeChurchMenuOpening() bool`
    pub(crate) fn begin_native_church_menu_opening(&mut self) -> bool {
        let (scene, ok) = self.compose_native_church_scene();
        if !ok {
            return false;
        }
        // `compose_native_church_scene` 成功表示 `native_class_ui` 存在。
        let a = self.native_class_ui.as_ref().unwrap();
        let frames = match campaign::native_church_menu_transition_frames(&scene, &a.entries, true) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return false,
        };
        self.reset_native_church_ui_pulse();
        let mut job = NativeChurchUIJob { frames, ..Default::default() };
        job.service_menu = self.bind_modern_facility_service_menu(None, Some(&job), false).map(Box::new);
        self.native_church_ui_job = Some(job);
        true
    }

    /// 對話框底圖：主選單底圖疊上原版對話框與店員頭像，確認與提示訊息都畫在它上面。
    ///
    /// setNativeChurchShotState 只固定正式教會主選單的可見原始狀態。它要求
    /// campaign、節點、資產與 production owner 都已存在，不建立 church、party
    /// 或像素；預檢失敗時完整回復，避免截到現代後備畫面。
    ///
    /// Go：`native_church_ui.go:59`，`func (g *Game) setNativeChurchShotState(selection, pulse, gold int) bool`
    pub(crate) fn set_native_church_shot_state(&mut self, selection: i64, pulse: i64, gold: i64) -> bool {
        if !(0..=3).contains(&selection)
            || !(0..=3).contains(&pulse)
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_class_ui.is_none()
            || self.church_mode != "menu"
        {
            return false;
        }
        if !self.camp.as_ref().and_then(|camp| camp.node()).is_some_and(|n| n.r#type == "church") {
            return false;
        }
        let old_job = self.native_church_ui_job.take();
        let (old_selection, old_pulse, old_gold) = (self.church_sel, self.native_church_ui_pulse, self.gold);
        let (old_clock, old_last_tick, old_has_tick) =
            (self.native_church_ui_clock, self.native_church_ui_last_tick, self.native_church_ui_has_tick);
        let old_shot_hold = self.native_church_ui_shot_hold;
        self.church_sel = selection;
        self.reset_native_church_ui_pulse();
        self.native_church_ui_pulse = pulse;
        self.gold = gold;
        self.native_church_ui_shot_hold = true;
        if self.compose_native_church_menu_frame().is_none() {
            self.native_church_ui_job = old_job;
            self.church_sel = old_selection;
            self.native_church_ui_pulse = old_pulse;
            self.gold = old_gold;
            self.native_church_ui_clock = old_clock;
            self.native_church_ui_last_tick = old_last_tick;
            self.native_church_ui_has_tick = old_has_tick;
            self.native_church_ui_shot_hold = old_shot_hold;
            return false;
        }
        true
    }

    /// 教會主選單的穩定畫面（選擇與脈衝取自目前狀態）；場景合成失敗或選擇超出 0..3 時回傳 `None`。
    ///
    /// Go：`native_church_ui.go:140`，`func (g *Game) composeNativeChurchMenuFrame() ([]byte, bool)`
    pub(crate) fn compose_native_church_menu_frame(&mut self) -> Option<Vec<u8>> {
        let (scene, ok) = self.compose_native_church_scene();
        if !ok || !(0..=3).contains(&self.church_sel) {
            return None;
        }
        // `compose_native_church_scene` 成功表示 `native_class_ui` 存在。
        let a = self.native_class_ui.as_ref().unwrap();
        campaign::compose_native_church_menu_frame(&scene, &a.entries, self.church_sel, self.native_church_ui_pulse / 2)
            .ok()
    }

    /// Go：`native_church_ui.go:129`，`func (g *Game) composeNativeChurchDialogueBase() ([]byte, bool)`
    pub(crate) fn compose_native_church_dialogue_base(&mut self) -> (Vec<u8>, bool) {
        let (source, ok) = self.compose_native_church_source_frame();
        if !ok {
            return (Vec::new(), false);
        }
        self.clear_modern_hd_shop_text();
        // `compose_native_church_source_frame` 成功表示 `native_class_ui` 存在。
        let a = self.native_class_ui.as_ref().unwrap();
        match campaign::compose_native_church_dialogue_overlay(&source, &a.dialogue, &a.portrait) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// 主選單關框：四格收合，再以主選單底圖還原一格，之後才執行 `after`。
    ///
    /// Go：`native_church_ui.go:169`，`func (g *Game) beginNativeChurchMenuClosing(after func()) bool`
    /// 回 `false` 時 Go 沒有存下 `after`，呼叫端自己呼叫；Rust 的 `after` 已移入本函式並被丟棄，呼叫端
    /// 改用 `church_close_then` 重建一份再執行。
    pub(crate) fn begin_native_church_menu_closing(&mut self, after: Option<ChurchAfter>) -> bool {
        let (scene, ok) = self.compose_native_church_scene();
        if !ok {
            return false;
        }
        // `compose_native_church_scene` 成功表示 `native_class_ui` 存在。
        let a = self.native_class_ui.as_ref().unwrap();
        let frames = match campaign::native_church_menu_transition_frames(&scene, &a.entries, false) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return false,
        };
        let Ok(restore) = campaign::native_church_menu_base(&scene) else {
            return false;
        };
        let mut job = NativeChurchUIJob { frames, restore, after, ..Default::default() };
        job.service_menu = self.bind_modern_facility_service_menu(None, Some(&job), true).map(Box::new);
        self.native_church_ui_job = Some(job);
        true
    }

    /// 收框函式失敗時同步執行同一個延續（Go 的 `if !begin(after) { after() }`）。Rust 新增，沒有 Go 對應：
    /// Go 傳同一個 `after` 兩次，Rust 的延續移入收框函式就被丟棄，所以收可複製的閉包，失敗時用複本。
    pub(super) fn church_close_then(
        &mut self,
        begin: fn(&mut Game, Option<ChurchAfter>) -> bool,
        after: impl FnOnce(&mut Game) + Send + Clone + 'static,
    ) {
        if !begin(self, Some(Box::new(after.clone()))) {
            after(self);
        }
    }

    /// Go：`native_church_ui.go:191`，`func (g *Game) stepNativeChurchUILifecycle(now time.Time)`
    pub(crate) fn step_native_church_ui_lifecycle(&mut self, now: GameInstant) {
        if let Some(job) = self.native_church_ui_job.as_mut()
            && job.drawn
        {
            job.drawn = false;
            let frames = job.frames.len() as i64;
            if job.frame < frames {
                job.frame += 1;
                if job.frame < frames || !job.restore.is_empty() {
                    return;
                }
            }
            if job.frame >= frames {
                let mut job = self.native_church_ui_job.take().unwrap();
                if let Some(after) = job.after.take() {
                    after(self);
                }
            }
        }
        if self.native_church_ui_job.is_none() && self.church_mode == "menu" && !self.native_church_ui_shot_hold {
            let tick = self.native_church_ui_clock.sample(now);
            self.step_native_church_ui_pulse_tick(tick);
        }
    }

    /// Go：`native_church_ui.go:244`，`func (g *Game) nativeChurchUIBlocksInput() bool`
    pub(crate) fn native_church_ui_blocks_input(&self) -> bool {
        self.native_church_ui_job.is_some()
    }

    /// Go：`native_church_ui.go:248`，`func (g *Game) resetNativeChurchUIPulse()`
    pub(crate) fn reset_native_church_ui_pulse(&mut self) {
        self.native_church_ui_clock.reset();
        self.native_church_ui_pulse = 2;
        self.native_church_ui_last_tick = 0;
        self.native_church_ui_has_tick = false;
    }

    /// Go：`native_church_ui.go:255`，`func (g *Game) stepNativeChurchUIPulseTick(rawTick int)`（`r8`，E 組隨
    /// `stepNativeChurchUILifecycle` 補移植）
    pub(crate) fn step_native_church_ui_pulse_tick(&mut self, raw_tick: i64) {
        if !self.native_church_ui_has_tick {
            self.native_church_ui_last_tick = raw_tick;
            self.native_church_ui_has_tick = true;
            return;
        }
        let delta = (raw_tick as u16).wrapping_sub(self.native_church_ui_last_tick as u16) as i16;
        if delta < 2 {
            return;
        }
        self.native_church_ui_last_tick = raw_tick;
        self.native_church_ui_pulse = (self.native_church_ui_pulse + 1) & 3;
    }

    /// 回教會主選單：清掉各服務的選擇狀態，換回主選單文字（FDTXT 586）並播主選單開框。
    ///
    /// Go：`native_church_ui.go:269`，`func (g *Game) returnToNativeChurchMenu()`
    pub(crate) fn return_to_native_church_menu(&mut self) {
        self.church_mode = String::from("menu");
        self.church_ids = Vec::new();
        self.church_roster_start = 0;
        self.church_status_id = -1;
        self.church_status_panel = Vec::new();
        self.church_command_panel = Vec::new();
        self.church_revive_id = -1;
        self.church_revive_fee = 0;
        self.church_branches = Vec::new();
        self.church_class_id = -1;
        self.church_sel = 0;
        self.native_church_text_index = 586;
        self.begin_native_church_menu_opening();
    }
}

#[cfg(test)]
mod native_church_hd_test;
#[cfg(test)]
mod native_church_ui_test;

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// Go：`native_church_ui.go:214`，`func (g *Game) drawNativeChurchUIJob(screen *ebiten.Image) bool`
    ///
    /// R5 階段 2 r5c。#330 第五片：先試 `drawModernHDFacilityServiceMenu`（描述由綁定建立，忠實模式也建立，只有 HD 美術
    /// 或 HD 文字層開著時才畫），失敗才畫原生畫格。
    pub(crate) fn draw_native_church_ui_job(&mut self, screen: &mut Picture) -> bool {
        if self.native_church_ui_job.is_none() {
            return false;
        }
        if self.draw_modern_hd_church_service_menu(screen) {
            self.native_church_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        let job = self.native_church_ui_job.as_ref().unwrap();
        let frame = job.frame;
        let pix = if frame < job.frames.len() as i64 {
            // Go 以負的 frame 索引切片會 panic；Rust 同樣 panic。
            job.frames[usize::try_from(frame).expect("drawNativeChurchUIJob：frame 為負")].clone()
        } else if job.restore.len() == 320 * 200 {
            job.restore.clone()
        } else {
            return false;
        };
        self.present_native_class_frame(screen, &pix);
        self.native_church_ui_job.as_mut().unwrap().drawn = true;
        true
    }
}

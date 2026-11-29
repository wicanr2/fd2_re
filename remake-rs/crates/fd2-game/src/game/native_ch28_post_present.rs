//! Go 來源：`remake/cmd/fd2/native_ch28_post_present.go`（363 行）。
//!
//! 骨架：Go 檔的 9 個函式中產生 5 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//!
//! R4 B 組：5 個函式移植完。`0x1DB65` 是第 28 章戰後與一般死亡事件共用的單位消失演出；第一章經
//! `startNativeUnitDeathPresentMode`（D 組的死亡演出呼叫）走到。
//!
//! #334 B 片：第 23 章地圖（map 23）的凍結來源（`deathStageDigest`、`validateModernHDDeathStageSource`，Go 在原版模式也執行）與
//! HD 死亡素材的 26 幀（`prepareModernHDDeathFrames`、`drawPreparedModernHDMapFrame`）。第 23 章整張舞台的 HD 底圖屬 A 片。

use super::*;

/// nativeCh28PostPresentJob owns sub_1DB65's 13 pose frames, two six-frame
/// FDOTHER#5 overlay loops, raw sample index 3, and final 0x11CAC redraw. The
/// address-shaped name avoids inventing a player-facing effect name.
///
/// Go：`native_ch28_post_present.go:18`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
///
/// R4 B 組：`retained_state` 由 `Option<battle::State>` 改成 `bool`。Go 存的是 `g.st` 指標本身
/// （`job.retainedState = g.st`），發布與 rollback 時再指回同一個物件；Rust 的 `g.st` 由 `Game` 擁有，
/// 保留模式就是不替換 `g.st`，只同步 HUD 狀態。Go 的 `hdInputs`（每幀的 `NativeFrameInput`，借用素材）不存：
/// 建立時以 `state_frames` 的快照重組（`modern_hd_death_stage.rs`）。
#[derive(Default)]
pub(crate) struct NativeCh28PostPresentJob {
    pub(crate) work_frames: Vec<Vec<u8>>,
    pub(crate) vga_frames: Vec<Vec<u8>>,
    pub(crate) state_frames: Vec<battle::State>,
    pub(crate) waits: Vec<i64>,
    pub(crate) palette: ColorPalette,
    pub(crate) frame: i64,
    pub(crate) wait: i64,
    pub(crate) drawn: bool,
    pub(crate) sfx_at: i64,
    pub(crate) then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    pub(crate) rollback: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    pub(crate) hd_stage: Option<ModernHDDeathStageSource>,
    pub(crate) hd_targets: Vec<battle::NativeCh28PostOverlayTarget>,
    pub(crate) hd_frames: Vec<ModernHDMapFrame>,
    /// 每幀 HD 輸入的 HUD 輸入（15 個，見 `modern_hd_death_input_source`）；只有需要 HD 輸入時（第 23 章或死亡素材組）才記。
    pub(crate) hd_huds: Vec<indexedmap::NativeMapHUDInput>,
    /// 準備 `hd_frames` 時的主題序號（Go `hdTheme` 是主題指標，[`Game::modern_theme_token`]）；0 是沒有。
    pub(crate) hd_theme: u64,
    pub(crate) presented_frame: i64,
    pub(crate) presented_hd: bool,
    /// ordinary settlement keeps its live State/Unit identities
    pub(crate) retained_state: bool,
    pub(crate) kind: String,
}

/// Go：`native_ch28_post_present.go:41`，`func cloneNativeCh28PostState(source *battle.State) (*battle.State, error)`
pub(crate) fn clone_native_ch28_post_state(source: &mut battle::State) -> Result<Option<battle::State>> {
    clone_native_turn_staging_state(Some(source))
}

impl Game {
    /// Go：`native_ch28_post_present.go:45`，`func (g *Game) nativeCh28PostFrameInput(state *battle.State) (indexedmap.NativeFrameInput, error)`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    ///
    /// R4 B 組：Go 暫時把 `g.st` 指向 `state` 取 HUD 輸入再換回；Rust 把 `state` 的內容換進 `self.st`、
    /// 取完再換回呼叫端（不複製狀態）。回傳的輸入借用 `self` 的素材庫與 `state`（C 組
    /// `build_native_map_frame_input` 的借用簽名，120「保存資源、每次重組輸入」）。
    pub(crate) fn native_ch28_post_frame_input<'a>(
        &'a mut self,
        state: Option<&'a mut battle::State>,
    ) -> Result<indexedmap::NativeFrameInput<'a>> {
        let Some(state) = state else {
            return Err(GameError::new("native ch28 post: state unavailable"));
        };
        let before = self.st.replace(std::mem::take(state));
        let (hud, ok) = self.native_map_hud_input();
        *state = std::mem::replace(&mut self.st, before).expect("nativeMapHUDInput 不會清掉 g.st");
        if !ok {
            return Err(GameError::new("native ch28 post: HUD provenance unavailable"));
        }
        let this: &'a Game = self;
        let state: &'a battle::State = state;
        build_native_map_frame_input(
            this.native_map_assets.as_ref(),
            this.m.as_ref(),
            Some(state),
            NativeMapFrameRuntime { hud, ..Default::default() },
        )
    }

    /// 第 28 關戰後 0x254c0：先以 0x35BBA(20) 清 HP 的 prelude，再走 0x1DB65 死亡呈現。
    ///
    /// Go：`native_ch28_post_present.go:59`，`func (g *Game) startNativeCh28PostPresent(then func()) error`
    pub(crate) fn start_native_ch28_post_present(
        &mut self,
        then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    ) -> Result<()> {
        self.start_native_unit_death_present(
            &mut |st: &mut battle::State| Ok(battle::apply_native_ch28_post_raw_prelude(Some(st))?),
            then,
        )
    }

    /// Go：`native_ch28_post_present.go:65`，`func (g *Game) startNativeUnitDeathPresent(prelude func(*battle.State) error, then func()) error`
    pub(crate) fn start_native_unit_death_present(
        &mut self,
        prelude: &mut dyn FnMut(&mut battle::State) -> Result<()>,
        then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    ) -> Result<()> {
        self.start_native_unit_death_present_mode(prelude, then, false)
    }

    /// Go：`native_ch28_post_present.go:331`，`func (g *Game) failNativeCh28PostPresent(err error)`
    pub(crate) fn fail_native_ch28_post_present(&mut self, err: &GameError) {
        if let Some(rollback) = self.native_ch28_post_present.as_mut().and_then(|j| j.rollback.take()) {
            rollback(self);
        }
        self.native_ch28_post_present = None;
        self.load_err = format!("native 0x1DB65: {err}");
    }

    /// Go：`native_ch28_post_present.go:69`，`func (g *Game) startNativeUnitDeathPresentMode(prelude func(*battle.State) error, then func(), retainState bool) error`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    /// Go 的 func 參數 `then` 會被存起來（工作結構的延續），Rust 收擁有的 `Box`。
    ///
    /// R4 B 組：`prelude` 改收 `&mut battle::State`（Go 的 prelude 改寫候選狀態，例如清 +0x40）。
    pub(crate) fn start_native_unit_death_present_mode(
        &mut self,
        prelude: &mut dyn FnMut(&mut battle::State) -> Result<()>,
        then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
        retain_state: bool,
    ) -> Result<()> {
        if self.native_ch28_post_present.is_some()
            || self.native_unit_present.is_some()
            || self.native2189_a.is_some()
            || self.transition_reveal.is_some()
            || self.indexed_transition.is_some()
            || self.native_palette_ramp.is_some()
            || self.native_palette_pulse.is_some()
            || self.native_ch20_sky_key.is_some()
            || self.native_ch23_loop.is_some()
        {
            return Err(GameError::new("native 0x1DB65 presentation is already active"));
        }
        if self.st.is_none()
            || self.m.is_none()
            || !native_map_assets_available(self.native_map_assets.as_ref())
            || self.native_map_work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
            || self.native_map_vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE
            || !self.st.as_ref().unwrap().has_native_map_view_state
        {
            return Err(GameError::new("native 0x1DB65 indexed map state is unavailable"));
        }
        let assets = self.native_map_assets.as_ref().unwrap();
        fdother::validate_native_ch28_post_lmi(&assets.command_heal_digits)?;
        let heal_digits = assets.command_heal_digits.clone();
        let (asset_palette, map_index) = (assets.palette.clone(), assets.map_index);
        let sample_missing = self.sfx.get(&fdother::NATIVE_CH28_POST_SFX_INDEX).is_none_or(|s| s.is_empty());
        if !os_mute_or_shot(Some(self)) && sample_missing {
            return Err(game_err!(
                "native 0x1DB65 raw sample unavailable: resource={} index={}",
                fdother::NATIVE_CH28_POST_SFX_RESOURCE,
                fdother::NATIVE_CH28_POST_SFX_INDEX
            ));
        }

        let mut candidate =
            clone_native_ch28_post_state(self.st.as_mut().unwrap())?.expect("cloneNativeCh28PostState 成功時不回 nil");
        prelude(&mut candidate)?;
        let view = candidate.native_map_view_state;
        let plan = battle::plan_native_ch28_post_presentation(Some(&candidate), view.camera_x, view.camera_y)?;

        let mut job = NativeCh28PostPresentJob {
            palette: asset_palette,
            sfx_at: fdother::NATIVE_CH28_POST_POSE_FRAMES,
            then,
            hd_targets: plan.targets.clone(),
            presented_frame: -1,
            kind: String::from("script"),
            ..Default::default()
        };
        if retain_state {
            job.retained_state = true;
        }
        if map_index == 23 {
            // map 23 的同幀舞台：每次合成前以第 23 章 staging 鋪底（`seed`），這一步也決定忠實模式的畫面。
            let Some(stage) = self.native_ch23_state.clone() else {
                return Err(GameError::new("native death: same-compose stage unavailable"));
            };
            job.hd_stage = Some(ModernHDDeathStageSource {
                stage: Some(stage),
                baseline_work: self.native_map_work.clone(),
                baseline_vga: self.native_map_vga.clone(),
                ..Default::default()
            });
        }
        if self.native_map_dac.len() == 256 * 3
            && let Ok(current) = fdother::vga_palette_from_dac(&self.native_map_dac)
        {
            job.palette = color_palette_from_nrgba(&current);
        }
        // Go 的 appendFrame 閉包。map 23 時 Go 另以 `freezeCompoundMapInput` 凍結 HD 輸入，只給 HD 讀，Rust 不收（R6）。
        fn append_frame(
            job: &mut NativeCh28PostPresentJob,
            work: &[u8],
            vga: &[u8],
            state: &mut battle::State,
            wait: i64,
        ) -> Result<()> {
            let snapshot = clone_native_ch28_post_state(state)?.expect("cloneNativeCh28PostState 成功時不回 nil");
            job.work_frames.push(work.to_vec());
            job.vga_frames.push(vga.to_vec());
            job.state_frames.push(snapshot);
            job.waits.push(wait.max(1));
            Ok(())
        }

        let mut work = self.native_map_work.clone();
        let mut vga = self.native_map_vga.clone();
        // 每幀 HD 輸入的 HUD 輸入（13 個姿勢、標記 inactive 之後、最後重繪之後），重組輸入用（`modern_hd_death_input_source`）。
        let mut huds = Vec::with_capacity(15);
        for frame in 0..fdother::NATIVE_CH28_POST_POSE_FRAMES {
            battle::apply_native_ch28_post_pose_frame(Some(&mut candidate), frame)?;
            let r#in = self.native_ch28_post_frame_input(Some(&mut candidate))?;
            huds.push(r#in.hud);
            let transition = native_transition_input(&r#in);
            if let Some(stage) = job.hd_stage.as_ref() {
                stage.seed(&mut work)?;
            }
            indexedmap::compose_native_unit_present_terrain_snapshot(&mut work, &transition)
                .map_err(|err| game_err!("native 0x1DB65 pose frame {} terrain: {err}", frame))?;
            indexedmap::redraw_native_unit_present_objects(&mut work, &transition)
                .map_err(|err| game_err!("native 0x1DB65 pose frame {} objects: {err}", frame))?;
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)
                .map_err(|err| game_err!("native 0x1DB65 pose frame {} viewport: {err}", frame))?;
            append_frame(&mut job, &work, &vga, &mut candidate, 3)?;
        }
        battle::apply_native_ch28_post_inactive_mark(Some(&mut candidate))?;
        let after_input = self.native_ch28_post_frame_input(Some(&mut candidate))?;
        huds.push(after_input.hud);
        let transition = native_transition_input(&after_input);
        let mut staged = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
        if let Some(stage) = job.hd_stage.as_ref() {
            stage.seed(&mut staged)?;
        }
        indexedmap::compose_native_unit_present_terrain_snapshot(&mut staged, &transition)
            .map_err(|err| game_err!("native 0x1DB65 staged terrain: {err}"))?;
        indexedmap::redraw_native_unit_present_objects(&mut staged, &transition)
            .map_err(|err| game_err!("native 0x1DB65 staged objects: {err}"))?;
        for (index, frame) in fdother::native_ch28_post_overlay_frames().iter().enumerate() {
            if frame.phase == "overlay_b" {
                work.clear();
                work.extend_from_slice(&staged);
            }
            for target in &plan.targets {
                let entry = heal_digits.get(frame.entry as usize).expect("Go：LMI 索引越界 panic");
                fdother::blit_native_ch28_post_overlay(entry, &mut work, target.origin)
                    .map_err(|err| game_err!("native 0x1DB65 overlay frame {} slot{}: {err}", index, target.slot))?;
            }
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)
                .map_err(|err| game_err!("native 0x1DB65 overlay frame {} viewport: {err}", index))?;
            append_frame(&mut job, &work, &vga, &mut candidate, 3)?;
        }
        let mut steady_work = work.clone();
        let mut steady_vga = vga.clone();
        // 0x1DEAE 只在最後 steady redraw 評估。candidate 不發布到前25幀，
        // 任何合成失敗仍由既有預檢／rollback 保留正式狀態。
        // Go：redraw := Game{st: candidate}; redraw.redrawNativeMapHUD()
        redraw_native_map_hud_state(&mut candidate);
        let mut after_input = self.native_ch28_post_frame_input(Some(&mut candidate))?;
        huds.push(after_input.hud);
        if let Some(stage) = job.hd_stage.as_ref() {
            stage.seed(&mut steady_work)?;
        }
        indexedmap::compose_native_frame(&mut steady_work, &mut steady_vga, &mut after_input)
            .map_err(|err| game_err!("native 0x1DB65 final steady redraw: {err}"))?;
        append_frame(&mut job, &steady_work, &steady_vga, &mut candidate, 1)?;
        if job.vga_frames.len() != 26
            || job.work_frames.len() != job.vga_frames.len()
            || job.state_frames.len() != job.vga_frames.len()
            || job.waits.len() != job.vga_frames.len()
        {
            return Err(GameError::new("native 0x1DB65 preflight produced an invalid 13+6+6+steady schedule"));
        }
        // Go 在 map 23 另凍結每幀的 HD 輸入（`freezeCompoundMapInput`）、算 `deathStageDigest` 並以
        // `validateModernHDDeathStageSource` 重組比對（原版模式也做，失敗就整個演出預檢失敗），再準備 HD 幀。
        // Rust 以狀態快照重組 26 幀輸入，檢查與準備都在建立當下做完。
        let death_bank = has_modern_hd_death_bank(self.modern_story_portraits.as_ref());
        // 每幀的 HUD 輸入無條件記下：演出途中才開 F2 或換主題時用 `state_frames` 與它重組 26 幀輸入重新準備（`stage_modern_hd_death`）。
        job.hd_huds = huds;
        if job.hd_stage.is_some() || death_bank {
            let inputs = self.rebuild_modern_hd_death_inputs(&job.state_frames, &job.hd_huds)?;
            if job.hd_stage.is_some() {
                let signature = self.modern_hd_death_stage_digest(&job, &inputs)?;
                if let Some(source) = job.hd_stage.as_mut() {
                    (source.signature, source.sealed) = (signature, true);
                }
                self.validate_modern_hd_death_stage_source(&job, &inputs)?;
            }
            if death_bank {
                let set = self.modern_story_portraits.as_ref().expect("has_modern_hd_death_bank 檢查過");
                job.hd_frames = self.prepare_modern_hd_death_frames(&job, &inputs, set)?;
                job.hd_theme = self.modern_theme_token();
            }
        }

        let before_state =
            clone_native_ch28_post_state(self.st.as_mut().unwrap())?.expect("cloneNativeCh28PostState 成功時不回 nil");
        let before_work = self.native_map_work.clone();
        let before_vga = self.native_map_vga.clone();
        let retained = job.retained_state;
        job.rollback = Some(Box::new(move |g: &mut Game| {
            if retained {
                // Go：g.st = job.retainedState（就是當時的 g.st）後只還原 HUD 狀態。
                if let Some(st) = g.st.as_mut() {
                    st.native_map_hud_state = before_state.native_map_hud_state;
                }
            } else {
                g.st = Some(before_state);
            }
            g.native_map_work = before_work;
            g.native_map_vga = before_vga;
        }));
        self.native_ch28_post_present = Some(job);
        self.publish_native_ch28_post_frame();
        Ok(())
    }

    /// Go：`native_ch28_post_present.go:283`，`func (g *Game) publishNativeCh28PostFrame()`
    ///
    /// R4 B 組：Go 非保留模式讓 `g.st` 指向 job 的快照（共用指標），Rust 複製快照；下一幀發布時兩邊都整個換掉。
    pub(crate) fn publish_native_ch28_post_frame(&mut self) {
        let Some(j) =
            self.native_ch28_post_present.as_mut().filter(|j| j.frame >= 0 && j.frame < j.vga_frames.len() as i64)
        else {
            return;
        };
        let frame = j.frame as usize;
        if j.retained_state {
            if frame == j.state_frames.len() - 1
                && let Some(st) = self.st.as_mut()
            {
                st.native_map_hud_state = j.state_frames[frame].native_map_hud_state;
            }
        } else {
            self.st = Some(j.state_frames[frame].clone());
        }
        self.native_map_work.clear();
        self.native_map_work.extend_from_slice(&j.work_frames[frame]);
        self.native_map_vga.clear();
        self.native_map_vga.extend_from_slice(&j.vga_frames[frame]);
        j.drawn = false;
        j.wait = j.waits[frame] - 1;
        if j.wait < 0 {
            j.wait = 0;
        }
    }

    /// Go：`native_ch28_post_present.go:305`，`func (g *Game) stepNativeCh28PostPresent()`
    ///
    /// R4 B 組：`drawn` 由呈現回報設定（Go 在 `drawNativeCh28PostPresent` 設）。
    pub(crate) fn step_native_ch28_post_present(&mut self) {
        let Some(j) = self.native_ch28_post_present.as_mut().filter(|j| j.drawn) else {
            return;
        };
        if j.wait > 0 {
            j.wait -= 1;
            return;
        }
        let next = j.frame + 1;
        if next >= j.vga_frames.len() as i64 {
            let mut j = self.native_ch28_post_present.take().unwrap();
            let then = j.then.take();
            j.rollback = None;
            if let Some(then) = then {
                then(self);
            }
            return;
        }
        let play = next == j.sfx_at;
        if play {
            self.play_sfx(fdother::NATIVE_CH28_POST_SFX_INDEX);
        }
        if let Some(j) = self.native_ch28_post_present.as_mut() {
            j.frame = next;
        }
        self.publish_native_ch28_post_frame();
    }
}

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// Go：`native_ch28_post_present.go:339`，`func (g *Game) drawNativeCh28PostPresent(screen *ebiten.Image) bool`
    ///
    /// R5 階段 2 r5b：逐行。`drawn`、`presentedFrame`、`presentedHD` 照 Go 在這裡設（`draw` 路徑）；HD 死亡素材
    /// 的幀（`hasModernHDDeathBank`）在 #334 B 片補上：準備好的 26 幀先於原生畫格（建立時或換主題、換介面時由 `stage_modern_hd_death`
    /// 準備），序號不符的畫原生畫格。
    pub(crate) fn draw_native_ch28_post_present(&mut self, screen: &mut Picture) -> bool {
        let Some(j) = self.native_ch28_post_present.as_ref() else {
            return false;
        };
        if j.palette.len() != 256 || self.native_map_vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE {
            return false;
        }
        // 序號不符（沒有走 `stage_modern_hd_death` 重新準備）：畫原生幀。
        let token = self.modern_theme_token();
        if has_modern_hd_death_bank(self.modern_story_portraits.as_ref())
            && token != 0
            && j.hd_theme == token
            && j.hd_frames.len() == 26
        {
            let Some(frame) = usize::try_from(j.frame).ok().and_then(|at| j.hd_frames.get(at)).cloned() else {
                return false;
            };
            if !self.draw_prepared_modern_hd_map_frame(screen, &frame) {
                return false;
            }
            let j = self.native_ch28_post_present.as_mut().unwrap();
            (j.presented_frame, j.presented_hd) = (j.frame, true);
            j.drawn = true;
            return true;
        }
        // Go：image.NewPaletted(320×200, j.palette)，copy(img.Pix, g.nativeMapVGA)（長度已核對）。
        let img =
            IndexedFrame { width: 320, height: 200, pix: self.native_map_vga.clone(), palette: j.palette.clone() };
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        screen.draw_image(&Picture::from_indexed(&img), &op);
        let j = self.native_ch28_post_present.as_mut().unwrap();
        (j.presented_frame, j.presented_hd) = (j.frame, false);
        j.drawn = true;
        true
    }
}

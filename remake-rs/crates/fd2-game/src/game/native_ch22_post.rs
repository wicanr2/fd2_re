//! Go 來源：`remake/cmd/fd2/native_ch22_post.go`（248 行）。
//!
//! 骨架：Go 檔的 6 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

/// native2189AJob is the exact ten-pass indexed presentation owned by 0x2189A.
/// The address-shaped name is deliberate: evidence proves its buffer schedule,
/// not a universal gameplay or narrative meaning.
///
/// Go：`native_ch22_post.go:18`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Default)]
pub(crate) struct Native2189AJob {
    pub(crate) work_frames: Vec<Vec<u8>>,
    pub(crate) vga_frames: Vec<Vec<u8>>,
    pub(crate) palette: ColorPalette,
    pub(crate) index: i64,
    pub(crate) drawn: bool,
    pub(crate) then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    pub(crate) rollback: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    /// 指令 11、12 的前奏 HD 幀（十段放射幀加穩定世界；Go `hdFrames`），製作來源不存進工作，見 `modern_hd_command_prelude.rs`。
    pub(crate) hd_frames: Vec<Arc<ModernHDMapFrame>>,
    /// 預備它的主題序號（Go `hdTheme` 指標）；沒有主題是 0。
    pub(crate) hd_theme: u64,
    pub(crate) map_stage: Option<NativeCh23AdapterState>,
    /// 前奏的 HD 製作來源（Go `hdInput`、`hdTerrain`、`hdRadial`、`hdLUTs`、`hdScene`）：指令 10 到 12 的前奏無條件凍結，
    /// 換主題或換介面時重新準備（見 `modern_hd_command_prelude.rs`）。
    pub(crate) hd_source: Option<ModernHDPreludeOwned>,
}

/// Go：`native_ch22_post.go:39`，`func nativeTransitionInput(in indexedmap.NativeFrameInput) indexedmap.NativeTransitionFrameInput`
///
/// R4 B 組：回傳值借用 `in` 的素材（生命週期 `'a`），骨架的 `'static` 做不到。
pub(crate) fn native_transition_input<'a>(
    r#in: &indexedmap::NativeFrameInput<'a>,
) -> indexedmap::NativeTransitionFrameInput<'a> {
    let f = &r#in.frame;
    indexedmap::NativeTransitionFrameInput {
        parallax: f.parallax,
        parallax_scroll_x: f.parallax_scroll_x,
        parallax_scroll_y: f.parallax_scroll_y,
        terrain_bank: f.terrain_bank,
        unit_bank: f.unit_bank,
        foreground_bank: f.foreground_bank,
        selector_cache: f.selector_cache,
        cells: f.cells.clone(),
        controls: f.controls,
        terrain_lut: f.lut,
        map_width: f.map_width,
        camera_x: f.camera_x,
        camera_y: f.camera_y,
        flip: f.flip,
        terrain_cycle: f.terrain_cycle,
        idle_cycle: f.idle_cycle,
        moving_cycle: f.moving_cycle,
        pixel_shift: f.pixel_shift,
        units: f.units.clone(),
        foreground_units: f.foreground_units.clone(),
    }
}

impl Game {
    /// 0x2189A 十段圓形 LUT 演出：十段畫面加上 0x219A3 呼叫 0x11CAC(0) 的穩定畫面全部預先算好，才發布第一段。
    /// 指令 10～12 的前奏在主題存在時另備 HD 幀（#334 A 片）。
    ///
    /// Go：`native_ch22_post.go:52`，`func (g *Game) startNative2189A(loop campaign.Native2189ALoop, then func()) error`
    pub(crate) fn start_native_2189a(
        &mut self,
        lp: &campaign::Native2189ALoop,
        then: Box<dyn FnOnce(&mut Game) + Send>,
    ) -> Result<()> {
        if self.native2189_a.is_some()
            || self.native_ch20_sky_key.is_some()
            || self.native_ch23_loop.is_some()
            || self.indexed_transition.is_some()
        {
            return Err(GameError::new("native 0x2189A presentation is already active"));
        }
        let (slot, initial_radius, radius_step) = (lp.slot, lp.initial_radius, lp.radius_step);
        let ch22_call = (slot == 10 && initial_radius == 15 && radius_step == 1)
            || (slot == 16 && initial_radius == 30 && radius_step == 1);
        let command_call =
            slot >= 0 && ((initial_radius == 15 && radius_step == 10) || (initial_radius == 30 && radius_step == 16));
        if !(ch22_call || command_call)
            || lp.repeat != 10
            || lp.work_offset != 0x8088
            || lp.work_stride != 456
            || lp.clip_width != 312
            || lp.clip_height != 192
        {
            return Err(GameError::new("native 0x2189A call differs from recovered ch22/command11-12 contracts"));
        }
        if self.st.as_ref().is_none_or(|st| !st.has_native_map_view_state)
            || self.m.is_none()
            || !native_map_assets_available(self.native_map_assets.as_ref())
            || self.native_map_work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
            || self.native_map_vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE
        {
            return Err(GameError::new("native 0x2189A indexed map state is unavailable"));
        }
        let Some(HandlerUnitRef::Battle(unit)) = self.handler_unit_at(slot) else {
            return Err(game_err!("native 0x2189A slot {slot} lacks raw +0/+1 presentation coordinates"));
        };
        let presentation = {
            let u = &self.st.as_ref().unwrap().units[unit];
            if !u.has_native_map_presentation {
                return Err(game_err!("native 0x2189A slot {slot} lacks raw +0/+1 presentation coordinates"));
            }
            u.native_map_presentation
        };
        let assets = self.native_map_assets.as_ref().unwrap();
        for i in 0..10 {
            if assets.luts.get(i).is_none_or(|lut| lut.len() != 256) {
                return Err(game_err!("native 0x2189A FDOTHER#3 LUT {i} is unavailable"));
            }
        }
        let (hud, ok) = self.native_map_hud_input();
        if !ok {
            return Err(GameError::new("native 0x2189A HUD provenance is unavailable"));
        }
        let stage = if self.native_map_assets.as_ref().unwrap().map_index == 23 {
            Some(
                self.native_ch23_state
                    .clone()
                    .ok_or_else(|| GameError::new("native 0x2189A same-compose stage absent"))?,
            )
        } else {
            None
        };
        let mut palette = self.native_map_assets.as_ref().unwrap().palette.clone();
        if self.native_map_dac.len() == 256 * 3
            && let Ok(current) = fdother::vga_palette_from_dac(&self.native_map_dac)
        {
            palette = color_palette_from_nrgba(&current);
        }
        let (map_work, map_vga) = (self.native_map_work.clone(), self.native_map_vga.clone());
        let assets = self.native_map_assets.as_ref().unwrap();
        let mut input = build_native_map_frame_input(
            Some(assets),
            self.m.as_ref(),
            self.st.as_ref(),
            NativeMapFrameRuntime { hud, ..Default::default() },
        )?;
        let transition = native_transition_input(&input);
        let mut snapshot = map_work.clone();
        if let Some(stage) = stage.as_ref() {
            indexedmap::seed_native_ch23_staging(&mut snapshot, &stage.staging)?;
        }
        indexedmap::compose_native_unit_present_terrain_snapshot(&mut snapshot, &transition)?;
        let center_x = (i64::from(presentation.x) - transition.camera_x) * 24 + 12;
        let center_y = (i64::from(presentation.y) - transition.camera_y) * 24 + 18;
        let (mut work_frames, mut vga_frames) = (Vec::with_capacity(11), Vec::with_capacity(11));
        let offset = lp.work_offset as usize;
        // 指令 10 到 12 的前奏（`nativeCmd1012` 存在）另記每段的放射範圍與 LUT 給 HD 幀用（Go `hdRadial`、`hdLUTs`）。
        let command_prelude = self.native_cmd1012.is_some();
        let (mut hd_radial, mut hd_luts) = (Vec::new(), Vec::new());
        for i in 0..10 {
            let mut work = snapshot.clone();
            let mut vga = map_vga.clone();
            let radius = initial_radius + i as i64 * radius_step;
            let spec = fdother::RadialLUTRemap {
                center_x,
                center_y,
                radius,
                scale: 12,
                start_y: 0,
                end_y: lp.clip_height,
                clip_width: lp.clip_width,
            };
            if command_prelude {
                hd_radial.push(spec);
                hd_luts.push(assets.luts[i].clone());
            }
            fdother::apply_radial_lut_remap(&mut work[offset..], lp.work_stride, &assets.luts[i], spec)
                .map_err(|err| game_err!("native 0x2189A pass {i}: {err}"))?;
            indexedmap::redraw_native_unit_present_objects(&mut work, &transition)
                .map_err(|err| game_err!("native 0x2189A pass {i} object redraw: {err}"))?;
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)
                .map_err(|err| game_err!("native 0x2189A pass {i} viewport: {err}"))?;
            work_frames.push(work);
            vga_frames.push(vga);
        }
        // 0x219A3 在十段之後呼叫一般 0x11CAC(0)；先建好穩定畫面，尾段失敗時不留下半套節拍。
        let (mut steady_work, mut steady_vga) = (map_work.clone(), map_vga.clone());
        if let Some(stage) = stage.as_ref() {
            indexedmap::seed_native_ch23_staging(&mut steady_work, &stage.staging)?;
        }
        indexedmap::compose_native_frame(&mut steady_work, &mut steady_vga, &mut input)
            .map_err(|err| game_err!("native 0x2189A steady restore: {err}"))?;
        work_frames.push(steady_work);
        vga_frames.push(steady_vga);
        // 指令 10 到 12 在主題存在且已準備好 HD 幀時，前奏也準備 HD 幀（Go：`nativeCmd1012.hdFrames != nil`）；失敗就不啟動。
        // Go 在指令 10 到 12 的前奏無條件凍結來源（輸入、地形快照、每段放射範圍與 LUT、基準場景）。
        let mut hd_frames = Vec::new();
        let hd_theme = self.modern_theme_token();
        let mut hd_source = None;
        if command_prelude {
            let geometry = freeze_modern_hd_command_geometry(&input)?;
            let owned = ModernHDPreludeOwned {
                input: freeze_compound_map_input(assets.map_index, &geometry)?,
                scene_work: map_work.clone(),
                scene_vga: map_vga.clone(),
                terrain: snapshot.clone(),
                radial: hd_radial.clone(),
                luts: hd_luts.clone(),
            };
            if let (Some(set), true) = (
                self.modern_story_portraits.as_ref(),
                self.native_cmd1012.as_ref().is_some_and(|job| job.hd_frames.is_some()),
            ) {
                let source = ModernHDPreludeSource {
                    input: &geometry,
                    stage: stage.as_ref(),
                    scene_work: &map_work,
                    scene_vga: &map_vga,
                    palette: &palette,
                    terrain: &snapshot,
                    radial: &hd_radial,
                    luts: &hd_luts,
                    work_frames: &work_frames,
                    vga_frames: &vga_frames,
                };
                hd_frames = self.prepare_modern_hd_command_prelude(&source, set)?;
            }
            hd_source = Some(owned);
        }
        let rollback: Box<dyn FnOnce(&mut Game) + Send> = Box::new(move |g: &mut Game| {
            (g.native_map_work, g.native_map_vga) = (map_work, map_vga);
        });
        self.native2189_a = Some(Native2189AJob {
            work_frames,
            vga_frames,
            palette,
            then: Some(then),
            rollback: Some(rollback),
            map_stage: stage,
            hd_frames,
            hd_theme,
            hd_source,
            ..Default::default()
        });
        self.publish_native_2189a_frame();
        Ok(())
    }

    /// Go：`native_ch22_post.go:193`，`func (g *Game) publishNative2189AFrame()`
    pub(crate) fn publish_native_2189a_frame(&mut self) {
        let Some(j) = self.native2189_a.as_mut() else {
            return;
        };
        let Some(index) = usize::try_from(j.index).ok().filter(|&i| i < j.vga_frames.len()) else {
            return;
        };
        self.native_map_work.clone_from(&j.work_frames[index]);
        self.native_map_vga.clone_from(&j.vga_frames[index]);
        j.drawn = false;
    }

    /// Go：`native_ch22_post.go:203`，`func (g *Game) stepNative2189A()`
    pub(crate) fn step_native_2189a(&mut self) {
        let Some(j) = self.native2189_a.as_mut().filter(|j| j.drawn) else {
            return;
        };
        j.index += 1;
        if j.index < j.vga_frames.len() as i64 {
            self.publish_native_2189a_frame();
            return;
        }
        let mut j = self.native2189_a.take().unwrap();
        j.rollback = None;
        if let Some(then) = j.then.take() {
            then(self);
        }
    }

    /// Go：`native_ch22_post.go:221`，`func (g *Game) failNative2189A(err error)`
    pub(crate) fn fail_native_2189a(&mut self, err: &str) {
        if let Some(rollback) = self.native2189_a.take().and_then(|mut j| j.rollback.take()) {
            rollback(self);
        }
        self.load_err = format!("native 0x2189A: {err}");
    }

    /// 原版索引色分支：以保存的調色盤畫目前發布的 VGA 並承認呈現。
    ///
    /// Go：`native_ch22_post.go:229`，`func (g *Game) drawNative2189A(screen *ebiten.Image) bool`
    pub(crate) fn draw_native_2189a(&mut self, screen: Option<&mut Picture>) -> bool {
        let vga_ok = self.native_map_vga.len() as i64 == indexedmap::NATIVE_MAP_VGA_SIZE;
        let token = self.modern_theme_token();
        let Some(j) = self.native2189_a.as_mut().filter(|j| j.palette.len() == 256 && vga_ok) else {
            return false;
        };
        // HD 幀（準備它的主題是目前的主題）優先：第 `index` 張。
        if !j.hd_frames.is_empty() && token != 0 && j.hd_theme == token {
            let Some(frame) = usize::try_from(j.index).ok().and_then(|i| j.hd_frames.get(i)).cloned() else {
                return false;
            };
            if let Some(screen) = screen
                && !self.draw_prepared_modern_hd_map_frame(screen, &frame)
            {
                return false;
            }
            self.native2189_a.as_mut().expect("上面取得過").drawn = true;
            return true;
        }
        let j = self.native2189_a.as_mut().expect("上面取得過");
        if let Some(screen) = screen {
            let img = indexed_frame(320, 200, &self.native_map_vga, j.palette.clone());
            let mut options = DrawImageOptions::default();
            options.geo_m.scale(2.0, 2.0);
            screen.draw_image(&Picture::from_indexed(&img), &options);
        }
        j.drawn = true;
        true
    }
}

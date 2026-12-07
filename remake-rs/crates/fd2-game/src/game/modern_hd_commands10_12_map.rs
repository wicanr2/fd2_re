//! Go 來源：`remake/cmd/fd2/modern_hd_commands10_12_map.go`（294 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #332 第一片移植 `freezeModernHDCommandGeometry`；第二片移植索引轉場、治療與事件 61 的製作鏈要用的
//! `prepareModernHDCommandSteady`、`prepareModernHDCommandSteadyStage` 與 `commandHDObjectFrame`。
//! #334 A 片移植指令 10 到 12 本身：`commandHDFloor`、`commandHDSampledTerrain`、`prepareModernHDCommand1012`，以及
//! `modern_hd_commands1012_source.go` 的 `validateModernHDCommand1012Source`。0x2189A 的前奏（`prepareModernHDCommandPrelude`）
//! 見 `modern_hd_command_prelude.rs`。
//!
//! 偏離 Go：製作來源（凍結的輸入、基準場景）在建立演出的函式內以同一份借用輸入一氣呵成，不存進工作（見
//! `modern_hd_compound_map_source.rs`），所以 Go 的 `command1012SourceDigest` 與「基準製作改變」「凍結來源改變」的簽章比對
//! 不移植；重新合成取樣面與原生主段畫格比對（`sampled producer changed`）照 Go 保留。

use super::modern_hd_terrain::{TerrainColourContext, TerrainRole};
use super::*;

use super::*;

/// Go：`modern_hd_commands10_12_map.go:15`，`type modernHDCommand1012Frames struct`
///
/// 幀都以 `Arc` 保存（外殼與圖層快取以位址辨認）。`main[0]` 與 `hold` 是同一張穩定世界。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDCommand1012Frames {
    pub(crate) main: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) results: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) hold: Option<Arc<ModernHDMapFrame>>,
}

/// 指令 10 到 12 的 HD 製作來源（Go 從 `nativeCommand1012Job` 取）。
pub(crate) struct ModernHDCommand1012Source<'a> {
    /// 轉場輸入轉成的幾何輸入（Go `hdInput`，沒有選取覆蓋層）。
    pub(crate) input: &'a indexedmap::NativeFrameInput<'a>,
    /// 基準場景：穩定畫格凍結的輸入、演出開始時的暫存緩衝與 VGA 畫格（Go `hdScene`）。
    pub(crate) scene: &'a ModernHDCompoundMapScene,
    pub(crate) schedule: &'a fdother::NativeCommand10To12Schedule,
    pub(crate) baseline_work: &'a [u8],
    pub(crate) baseline_vga: &'a [u8],
    pub(crate) palette: &'a [ColorRgba],
    /// 主段的 60 格原生畫面（取樣面依週期輪播）。
    pub(crate) main_frames: &'a [Vec<u8>],
    pub(crate) result_sources: &'a [Vec<indexedmap::NativeCommandTailLayer>],
}

/// These producers build an unadorned typed input. Selection closures belong
/// to the separately frozen steady snapshot, never the sampled terrain.
///
/// Go：`modern_hd_commands10_12_map.go:23`，`func freezeModernHDCommandGeometry(in indexedmap.NativeFrameInput) (indexedmap.NativeFrameInput, error)`
///
/// 簽名改寫（#332 第一片）：Go 深複製 `Cells`、`Units`、`ForegroundUnits`、`Controls`、`LUT` 與 `OptionalUnit`，讓凍結的輸入不與
/// 之後會被合成改寫的原輸入共用記憶體。Rust 的 `NativeFrameInput` 借用素材（`controls`、`lut` 是唯讀借用，不會被改寫），
/// 其餘欄位是擁有的 `Vec`，`clone` 就是深複製；回傳值與輸入同一個生命週期（`'static` 做不到，不能存進 `Game`）。
/// 選取覆蓋層必須是空的，同 Go。
pub(crate) fn freeze_modern_hd_command_geometry<'a>(
    r#in: &indexedmap::NativeFrameInput<'a>,
) -> Result<indexedmap::NativeFrameInput<'a>> {
    if r#in.frame.selection_overlay.is_some() {
        return Err(game_err!("modern HD command10-12: unexpected sampled selection closure"));
    }
    Ok(r#in.clone())
}

impl Game {
    /// 穩定世界的版面：第 23 章的整張舞台底圖在地形之下、HD 地形、單位、HUD，第 23 章再把單位圖依調色盤重新著色。事件世界（沒有
    /// 走行與橫幅）、視窗不位移。`seed` 是播種好的工作緩衝（第 23 章的暫存底層由呼叫端播種）。
    ///
    /// Go：`modern_hd_map_runtime.go:142`，`func (g *Game) prepareModernHDMapFrameStageLayout(in indexedmap.NativeFrameInput, seed []byte, palette color.Palette, event bool, row int, stage *nativeCh23AdapterState) (*modernHDMapFrame, error)`
    /// 的 `event = true`、`row = -1` 那一支。
    ///
    /// 簽名改寫：主題明確傳入（Go 讀 `g.modernStoryPortraits`，呼叫端以 `view := *g` 換成候選主題）。
    pub(crate) fn prepare_modern_hd_map_frame_stage_layout(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        seed: &[u8],
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
        stage: Option<&NativeCh23AdapterState>,
    ) -> Result<ModernHDMapFrame> {
        let Some(assets) = self.native_map_assets.as_ref().filter(|_| palette.len() == 256) else {
            return Err(game_err!("modern HD world: incomplete published sources"));
        };
        let terrain = self.hd_terrain_source(input, palette, set)?;
        let terrain = terrain.as_ref().map(|(map, colours)| (&**map, colours));
        let stage_image = self.prepare_modern_hd_map_stage(&input.frame, palette, -1, stage, set)?.map(Arc::new);
        let mut frame = prepare_modern_hd_map_frame(
            input,
            seed,
            palette,
            &set.map_sprites_hd,
            terrain,
            ModernHDMapMotion::Steady,
            None,
            stage_image,
        )?;
        self.apply_modern_hd_map_hud(&mut frame, input, palette, set, None)?;
        if stage.is_some() && assets.map_index == 23 {
            self.colour_modern_hd_stage_figures(&mut frame, input, palette, set)?;
        }
        Ok(frame)
    }

    /// 以 `input` 與播種緩衝 `work` 準備一張不含回合橫幅、不含走行的穩定 HD 世界，外圈四個原生像素改畫 `vga`，
    /// 覆蓋層畫在介面之上。
    ///
    /// Go：`modern_hd_commands10_12_map.go:41`，`func (g *Game) prepareModernHDCommandSteady(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`；
    /// `prepareModernHDCommandSteadyStage`（`:45`）帶第 23 章的暫存狀態時，整張舞台的 HD 底圖畫在地形圖格之下（#334 A 片）。
    ///
    /// 簽名改寫：Go 以 `view := *g; view.modernStoryPortraits = set` 換候選主題，Rust 的準備函式是 `&self`，明確傳入 `set`。
    /// `prepareModernHDMapFrameStageLayout(in, work, palette, true, -1, nil)` 是 [`prepare_modern_hd_map_frame`]（`Steady`、沒有橫幅）
    /// 加 [`Game::apply_modern_hd_map_hud`]（沿用 `prepare_hd_map` 的拆法）。
    pub(crate) fn prepare_modern_hd_command_steady(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        work: &[u8],
        vga: &[u8],
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
    ) -> Result<ModernHDMapFrame> {
        self.prepare_modern_hd_command_steady_stage(input, work, vga, palette, set, None)
    }

    /// Go：`modern_hd_commands10_12_map.go:45`，`func (g *Game) prepareModernHDCommandSteadyStage(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, set *modernStoryPortraitSet, stage *nativeCh23AdapterState) (*modernHDMapFrame, error)`
    pub(crate) fn prepare_modern_hd_command_steady_stage(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        work: &[u8],
        vga: &[u8],
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
        stage: Option<&NativeCh23AdapterState>,
    ) -> Result<ModernHDMapFrame> {
        if vga.len() != 64000 {
            return Err(game_err!("modern HD world: incomplete published sources"));
        }
        let mut frame = self.prepare_modern_hd_map_frame_stage_layout(input, work, palette, set, stage)?;
        let background =
            frame.background.as_ref().ok_or_else(|| game_err!("modern HD world: incomplete published sources"))?;
        let mut border = (**background).clone();
        let data = border.pixels_mut();
        for y in 0..200usize {
            for x in 0..320usize {
                if !(4..316).contains(&x) || !(4..196).contains(&y) {
                    let c = palette[usize::from(vga[y * 320 + x])];
                    data[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        frame.background = Some(Arc::new(border));
        frame.overlays_above_ui = true;
        Ok(frame)
    }
}

/// 把穩定世界轉成只留地圖物件的事件幀：介面層清空、沒有 HUD 補丁與面板、沒有範圍層與地形（由呼叫端重新著色後補上），
/// 背景整張取 `terrain_vga`（含視窗內的地形）。
///
/// Go：`modern_hd_commands10_12_map.go:72`，`func commandHDObjectFrame(normal *modernHDMapFrame, terrainVGA []byte, palette color.Palette) *modernHDMapFrame`
pub(crate) fn command_hd_object_frame(
    normal: &ModernHDMapFrame,
    terrain_vga: &[u8],
    palette: &[ColorRgba],
) -> ModernHDMapFrame {
    let mut frame = modern_player9_event_frame(normal, terrain_vga, palette);
    frame.ui = Some(Arc::new(Picture::new_image(320, 200)));
    frame.hud_unit = None;
    frame.hud_panel = None;
    (frame.range, frame.terrain) = (None, Vec::new());
    let mut background = Picture::new_image(320, 200);
    let data = background.pixels_mut();
    for (at, &index) in terrain_vga.iter().enumerate().take(64000) {
        let c = palette[usize::from(index)];
        data[at * 4..at * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
    }
    frame.background = Some(Arc::new(background));
    frame
}

/// Go：`modern_hd_commands10_12_map.go:75`，`func commandHDFloor(value, divisor int) (int, int)`
///
/// 向負無限大取整的商與非負的餘數。
pub(crate) fn command_hd_floor(value: i64, divisor: i64) -> (i64, i64) {
    let (mut q, mut r) = (value / divisor, value % divisor);
    if r < 0 {
        q -= 1;
        r += divisor;
    }
    (q, r)
}

impl Game {
    /// Native sampling is defined in 1/128-pixel coordinates. Multiplying its
    /// domain by six exposes HD subpixels without changing any native anchor.
    ///
    /// Go：`modern_hd_commands10_12_map.go:86`，`func (g *Game) commandHDSampledTerrain(in indexedmap.NativeFrameInput, xOrigin, yOrigin, increment int, palette color.Palette, set *modernStoryPortraitSet) (*image.RGBA, error)`
    ///
    /// 主題沒有這張地圖的 HD 地形時回全透明的 1872×1152 圖（Go 的 `terrainHDMap` 回 nil map，格子都沒有圖）。
    pub(crate) fn command_hd_sampled_terrain(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        x_origin: i64,
        y_origin: i64,
        increment: i64,
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
    ) -> Result<Picture> {
        let f = &input.frame;
        if increment <= 0 || f.map_width <= 0 || f.cells.len() as i64 % f.map_width != 0 {
            return Err(game_err!("modern HD sampled terrain: invalid geometry"));
        }
        let assets = self
            .native_map_assets
            .as_ref()
            .ok_or_else(|| game_err!("modern HD sampled terrain: native assets absent"))?;
        let tiles = match (&set.terrain_hd, &assets.terrain, u8::try_from(assets.map_index)) {
            (Some(pack), Some(bank), Ok(id)) => pack.map(id, bank)?,
            _ => None,
        };
        let colours = TerrainColourContext::new(assets.map_index as u8, &assets.palette, palette, f.lut)?;
        let mut grid: Vec<Option<Arc<Picture>>> = vec![None; f.cells.len()];
        if let Some(tiles) = &tiles {
            for (i, cell) in f.cells.iter().enumerate() {
                let tile = i64::from(cell.tile & 0x3ff);
                if tile * 4 >= f.controls.len() as i64 {
                    return Err(game_err!("modern HD sampled terrain: missing control"));
                }
                let frame =
                    fdicon::native_terrain_frame_index(tile, f.controls[(tile * 4) as usize], f.flip, f.terrain_cycle)
                        .map_err(|err| game_err!("{err}"))?;
                let id = u16::try_from(frame).map_err(|_| game_err!("modern HD sampled terrain: invalid frame"))?;
                if tiles.frames.get(&id).is_some_and(|a| a.role.supports(TerrainRole::Terrain)) {
                    // 0x1F558 reads raw terrain pixels, without the ordinary LUT.
                    grid[i] = tiles.shade(id, &colours, true)?;
                }
            }
        }
        let rows = f.cells.len() as i64 / f.map_width;
        let start_x = f.camera_x * 3072 + 13 * 1536 + x_origin - 156 * increment;
        let start_y = f.camera_y * 3072 + 8 * 1536 + y_origin - 96 * increment;
        let (width, height) = (312 * 6, 192 * 6);
        let mut picture = Picture::new_image(width, height);
        let data = picture.pixels_mut();
        for y in 0..height {
            let (ty, ry) = command_hd_floor(start_y * 6 + y * increment, 3072 * 6);
            if !(0..rows).contains(&ty) {
                continue;
            }
            for x in 0..width {
                let (tx, rx) = command_hd_floor(start_x * 6 + x * increment, 3072 * 6);
                if !(0..f.map_width).contains(&tx) {
                    continue;
                }
                if let Some(tile) = &grid[(ty * f.map_width + tx) as usize] {
                    let from = ((ry / 128 * tile.width + rx / 128) * 4) as usize;
                    let to = ((y * width + x) * 4) as usize;
                    data[to..to + 4].copy_from_slice(&tile.read_pixels()[from..from + 4]);
                }
            }
        }
        Ok(picture)
    }

    /// Go：`modern_hd_commands1012_source.go:35`，`func (g *Game) validateModernHDCommand1012Source(j *nativeCommand1012Job) error`
    ///
    /// 簽章比對不移植（見模組說明）。重新合成三個取樣面並與原生主段畫格比對。
    pub(crate) fn validate_modern_hd_command_1012_source(&self, source: &ModernHDCommand1012Source<'_>) -> Result<()> {
        source.scene.validate(self)?;
        if source.main_frames.len() != 60 {
            return Err(game_err!("modern HD command10-12: native frames absent"));
        }
        let transition = native_transition_input(source.input);
        for i in 0..3 {
            let (mut work, mut vga) = (source.baseline_work.to_vec(), source.baseline_vga.to_vec());
            indexedmap::compose_native_command10_to12_surface(
                &mut work,
                &mut vga,
                &transition,
                source.schedule.x_origins[i],
                source.schedule.y_origins[i],
                source.schedule.sampling_increments[i],
            )?;
            if vga != source.main_frames[i + 1] {
                return Err(game_err!("modern HD command10-12: sampled producer changed"));
            }
        }
        Ok(())
    }

    /// 指令 10 到 12 的整組 HD 幀：穩定世界（保持與主段第一格）、三個取樣面（HD 地形依取樣座標重新取樣，單位與前景沿用事件
    /// 幀）、22 個結果數字幀。主題沒有 125 組 HD 地圖精靈時回 `None`（只宣告了效果圖格而沒有完整人物是錯誤）。
    ///
    /// Go：`modern_hd_commands10_12_map.go:132`，`func (g *Game) prepareModernHDCommand1012(j *nativeCommand1012Job, set *modernStoryPortraitSet) (*modernHDCommand1012Frames, error)`
    pub(crate) fn prepare_modern_hd_command_1012(
        &self,
        source: &ModernHDCommand1012Source<'_>,
        set: &ModernStoryPortraitSet,
    ) -> Result<Option<ModernHDCommand1012Frames>> {
        if set.map_sprites_hd.len() != 125 {
            if set.map_effects.is_some() {
                return Err(game_err!("modern HD command10-12: incomplete HD world"));
            }
            return Ok(None);
        }
        self.validate_modern_hd_command_1012_source(source)?;
        let overlays =
            set.map_overlays.as_ref().ok_or_else(|| game_err!("modern HD command10-12: result bank unavailable"))?;
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD command10-12: native assets absent"))?;
        for index in modern_map_overlay_hd_indices(5, 13) {
            let entry = usize::try_from(index).ok().and_then(|index| assets.command_heal_digits.get(index));
            let Some(entry) = entry.filter(|entry| {
                overlays.native.get(&index) == Some(&modern_lmi_hd_description(index, entry))
                    && overlays.frames.contains_key(&index)
            }) else {
                return Err(game_err!("modern HD command10-12: incomplete result bank"));
            };
            if overlays.frames[&index].rect != rect(0, 0, entry.width * 6, entry.height * 6) {
                return Err(game_err!("modern HD command10-12: result bank geometry changed"));
            }
        }
        let palette = source.palette;
        let baseline =
            source.scene.input.as_ref().ok_or_else(|| game_err!("modern HD command10-12: frozen source absent"))?;
        let steady = Arc::new(baseline.with_input(assets, |input| {
            self.prepare_modern_hd_command_steady_stage(
                input,
                source.baseline_work,
                source.baseline_vga,
                palette,
                set,
                source.scene.stage.as_ref(),
            )
        })?);
        let objects = self.prepare_modern_hd_command_steady_stage(
            source.input,
            source.baseline_work,
            source.baseline_vga,
            palette,
            set,
            source.scene.stage.as_ref(),
        )?;
        let mut frames =
            ModernHDCommand1012Frames { hold: Some(steady.clone()), main: vec![steady.clone()], ..Default::default() };
        let mut transition = native_transition_input(source.input);
        (transition.units, transition.foreground_units) = (Vec::new(), Vec::new());
        for i in 0..3 {
            let (mut work, mut vga) = (source.baseline_work.to_vec(), source.baseline_vga.to_vec());
            indexedmap::compose_native_command10_to12_surface(
                &mut work,
                &mut vga,
                &transition,
                source.schedule.x_origins[i],
                source.schedule.y_origins[i],
                source.schedule.sampling_increments[i],
            )?;
            let mut frame = command_hd_object_frame(&objects, &vga, palette);
            let plane = self.command_hd_sampled_terrain(
                source.input,
                source.schedule.x_origins[i],
                source.schedule.y_origins[i],
                source.schedule.sampling_increments[i],
                palette,
                set,
            )?;
            // 取樣面是 312×192 視窗大小，貼在 HD 世界的視窗原點（原版 (4,4)）。
            let bounds = rect_add(plane.bounds(), NATIVE_EVENT_HD_ORIGIN);
            frame.terrain = vec![ModernHDTerrainDraw {
                image: Arc::new(plane),
                rect: bounds,
                frame: 0,
                work_offset: 0,
                scale_to_rect: false,
            }];
            frames.main.push(Arc::new(frame));
        }
        let base = modern_player9_event_frame(&steady, source.baseline_vga, palette);
        let mut pictures: std::collections::HashMap<i64, Arc<Picture>> = std::collections::HashMap::new();
        for sources in source.result_sources {
            let mut frame = base.clone();
            for layer in sources {
                let entry = layer.entry;
                let native = usize::try_from(entry).ok().and_then(|index| assets.command_heal_digits.get(index));
                let hd = overlays.frames.get(&entry);
                let (Some(native), Some(hd)) = (native, hd) else {
                    return Err(game_err!("modern HD command10-12: result source changed"));
                };
                if layer.resource != 5 || overlays.native.get(&entry) != Some(&modern_lmi_hd_description(entry, native))
                {
                    return Err(game_err!("modern HD command10-12: result source changed"));
                }
                let picture = pictures.entry(entry).or_insert_with(|| Arc::new(picture_from_go_rgba(hd))).clone();
                let area = rect_add(picture.bounds(), native_event_hd_point(layer.x, layer.y));
                frame.overlays.push(ModernHDMapOverlayDraw {
                    entry,
                    image: Some(picture),
                    rect: area,
                    scale_to_rect: false,
                });
            }
            frames.results.push(Arc::new(frame));
        }
        if frames.results.len() != 22 {
            return Err(game_err!("modern HD command10-12: incomplete result producer"));
        }
        Ok(Some(frames))
    }
}

#[cfg(test)]
#[path = "modern_hd_commands10_12_map_test.rs"]
mod tests;

impl Game {
    /// 換主題或換介面時替進行中的指令 10 到 12（含 0x2189A 前奏）重新準備 HD 幀。前奏只在指令 10 到 12 已準備好 HD 幀時才準備
    /// （Go `applyTheme` 的 `command1012Frames != nil && g.native2189A != nil`）。
    ///
    /// Go：`player_shortcuts.go` 的 `applyTheme` 對 `g.nativeCmd1012` 的 `prepareModernHDCommand1012`、`prepareModernHDCommandPrelude`。
    pub(crate) fn stage_modern_hd_command_1012(&self) -> Result<StagedAction> {
        let Some(job) = self.native_cmd1012.as_ref() else { return Ok(Box::new(|_| {})) };
        let set = self.modern_story_portraits.as_ref();
        let assets = self.native_map_assets.as_ref();
        let frames = match set {
            None => None,
            Some(set) => {
                let (Some(input), Some(scene), Some(assets)) = (job.hd_input.as_ref(), job.hd_scene.as_ref(), assets)
                else {
                    return Err(game_err!("modern HD command10-12: scene absent"));
                };
                input.with_input(assets, |geometry| {
                    let source = ModernHDCommand1012Source {
                        input: geometry,
                        scene,
                        schedule: &job.schedule,
                        baseline_work: &job.baseline_work,
                        baseline_vga: &job.baseline_vga,
                        palette: &job.palette,
                        main_frames: &job.main_frames,
                        result_sources: &job.result_sources,
                    };
                    self.prepare_modern_hd_command_1012(&source, set)
                })?
            }
        };
        let prelude_frames = match (set, frames.is_some(), self.native2189_a.as_ref()) {
            (Some(set), true, Some(prelude)) => Some(self.prepare_modern_hd_prelude_owned(prelude, set)?),
            _ => None,
        };
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_cmd1012.as_mut() {
                (job.hd_frames, job.hd_theme) = (frames, token);
            }
            if g.native_cmd1012.is_some()
                && let Some(prelude) = g.native2189_a.as_mut()
            {
                (prelude.hd_frames, prelude.hd_theme) = (prelude_frames.unwrap_or_default(), token);
            }
        }))
    }
}

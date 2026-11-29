//! Go 來源：`remake/cmd/fd2/modern_hd_compound_map.go`（317 行）。
//!
//! #334 A 片：指令 32 到 35、敵方道具、修飾（含敵方指令修飾）的地圖尾段 HD 世界。
//!
//! 結構與 Go 相同：演出建立時依原生製作的每一格建立 [`ModernHDCompoundMapSource`]（`bindModernHDCompoundMap*`），
//! 最後 [`Game::stage_modern_hd_compound_map`] 在同一個建立流程內替每個場景準備穩定世界與事件世界、加上該格的效果層、遮罩層
//! 或傷害混色層，核對重建的原生 VGA 與原生製作相同，才把準備好的畫格交給畫格來源；失敗就不建立演出。
//! 繪製（[`Game::draw_modern_hd_compound_map_frame`]）畫準備好的世界，調色盤漸變格另以著色器的混色把世界朝目標色推。
//!
//! 偏離 Go 的地方：
//! - 場景持有凍結的輸入（[`FrozenCompoundMapInput`]），見 `modern_hd_compound_map_source.rs`。
//! - 場景與畫格來源照 Go 無條件建立與綁定（R6 開關前：演出途中才開 F2 或換主題時要用來重新準備）；原版模式（沒有 HD 地圖
//!   美術）建立場景時省略 Go 白做的重新合成驗證，留到準備世界時再驗證。`bindModernHDCompoundMap*` 的長度與重複綁定檢查
//!   照 Go 無條件執行：`scene` 為 `None`（單元測試直接傳入）時只檢查、不保存畫格來源。
//! - 準備的時機：Go 在 `stageModernHDCompoundMap` 先驗證再 `publish`，Rust 的準備結果在成功後一次寫進畫格來源，
//!   失敗時畫格不變（演出整個不建立）。換主題或換介面時由 [`Game::stage_modern_hd_compound_map_jobs`]（Go 的
//!   `stageModernHDCompoundMap(g.modernCompoundMapFrames(), set)`）替進行中的演出重新準備；來源帶準備時的主題序號，
//!   序號不符就畫原生畫格（解除 `compound-no-restage`、`compound-map-no-restage`）。
//! - Go 的 `CompoundOwner` 只用來讓 GPU 圖層快取不沿用複合地圖的圖；Rust 的世界圖合成以完整輸入比對快取，沒有這個欄位。

use std::collections::HashMap;

use super::*;

/// A scene belongs to one frozen pre/post-transaction map, not the live state.
///
/// Go：`modern_hd_compound_map.go:14`
///
/// 欄位改寫：`input` 是擁有的凍結輸入（見 `modern_hd_compound_map_source.rs`），`None` 表示凍結失敗（`err` 是原因）。
/// 不 derive `Debug`（見下方手寫的實作）。
#[derive(Clone, Default)]
pub(crate) struct ModernHDCompoundMapScene {
    pub(crate) map_index: i64,
    pub(crate) stage: Option<NativeCh23AdapterState>,
    pub(crate) signature: [u8; 32],
    pub(crate) sealed: bool,
    pub(crate) input: Option<Arc<FrozenCompoundMapInput>>,
    pub(crate) work: Vec<u8>,
    pub(crate) vga: Vec<u8>,
    pub(crate) palette: ColorPalette,
    pub(crate) err: Option<GameError>,
}

impl std::fmt::Debug for ModernHDCompoundMapScene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModernHDCompoundMapScene")
            .field("map_index", &self.map_index)
            .field("sealed", &self.sealed)
            .field("err", &self.err.as_ref().map(GameError::message))
            .finish_non_exhaustive()
    }
}

/// Go：`modern_hd_compound_map.go:25`
///
/// 欄位改寫：`scene` 是共用的場景（`Arc`，Go 的指標）；`prepared` 的主題是序號（[`Game::modern_theme_token`]，Go 比
/// `*modernStoryPortraitSet` 指標）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDCompoundMapSource {
    pub(crate) signature: [u8; 32],
    pub(crate) sealed: bool,
    pub(crate) damage: bool,
    pub(crate) damage_targets: Vec<indexedmap::NativeCommandHealTailTarget>,
    pub(crate) damage_blend: i64,
    pub(crate) damage_base: u8,
    pub(crate) scene: Option<Arc<ModernHDCompoundMapScene>>,
    pub(crate) pixels: Vec<u8>,
    pub(crate) layers: Vec<indexedmap::NativeCommandTailLayer>,
    pub(crate) mask_targets: Vec<indexedmap::NativeCommandHealTailTarget>,
    pub(crate) mask_index: u8,
    pub(crate) event: bool,
    pub(crate) mix: f32,
    pub(crate) target: [f32; 3],
    pub(crate) prepared: Option<Arc<ModernHDMapFrame>>,
    pub(crate) theme: u64,
}

/// Go：`modern_hd_compound_map.go:44`，`func newModernHDCompoundMapScene(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, inputErr error) *modernHDCompoundMapScene`
///
/// 簽名改寫：`input` 是已凍結的輸入（或 Go `inputErr`）；`assets` 用來封印（取輸入身分的摘要），沒有素材庫時場景帶錯誤。
pub(crate) fn new_modern_hd_compound_map_scene(
    input: Result<Arc<FrozenCompoundMapInput>>,
    work: &[u8],
    vga: &[u8],
    palette: &[ColorRgba],
    assets: Option<&NativeMapAssets>,
) -> ModernHDCompoundMapScene {
    let mut scene = ModernHDCompoundMapScene {
        work: work.to_vec(),
        vga: vga.to_vec(),
        palette: palette.to_vec(),
        ..Default::default()
    };
    match input {
        Ok(input) => scene.input = Some(input),
        Err(err) => scene.err = Some(err),
    }
    // The Game factory attaches map-specific staging before native replay.
    // Replaying here would apply destination LUTs to an already composed stage.
    if let Some(assets) = assets {
        scene.seal(assets);
    }
    scene
}

/// 把一批畫格綁到場景的某一個狀態。`scene` 為 `None`（不需要 HD 世界）時只做 Go 無條件執行的檢查。
///
/// Go：`modern_hd_compound_map.go:55`，`func bindModernHDCompoundMap(frames []nativeCompoundPresentedFrame, scene *modernHDCompoundMapScene, pixels [][]byte, layers [][]indexedmap.NativeCommandTailLayer, targets []indexedmap.NativeCommandHealTailTarget, maskIndex byte, event bool, phase string) error`
///
/// 簽名改寫：`layers` 的 Go `nil` 是 `None`；`scene` 的 Go 指標（必不為 nil）是 `Option`，見上。
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_compound_map(
    frames: &mut [NativeCompoundPresentedFrame],
    scene: Option<&Arc<ModernHDCompoundMapScene>>,
    pixels: &[Vec<u8>],
    layers: Option<&[Vec<indexedmap::NativeCommandTailLayer>]>,
    targets: &[indexedmap::NativeCommandHealTailTarget],
    mask_index: u8,
    event: bool,
    phase: &str,
) -> Result<()> {
    if frames.is_empty() || frames.len() != pixels.len() || layers.is_some_and(|layers| layers.len() != frames.len()) {
        return Err(game_err!("modern HD compound map: frame/source count differs"));
    }
    for (frame, pixels) in frames.iter().zip(pixels) {
        if pixels.len() != 64000 || frame.hd_sources.is_some() || frame.hd_map.is_some() {
            return Err(game_err!("modern HD compound map: native frame unavailable or already bound"));
        }
    }
    let Some(scene) = scene else { return Ok(()) };
    for (i, frame) in frames.iter_mut().enumerate() {
        let mut source = ModernHDCompoundMapSource {
            scene: Some(scene.clone()),
            pixels: pixels[i].clone(),
            event,
            mask_targets: targets.to_vec(),
            mask_index,
            layers: layers.map(|layers| layers[i].clone()).unwrap_or_default(),
            ..Default::default()
        };
        source.seal()?;
        (frame.hd_map, frame.hd_phase) = (Some(source), phase.to_string());
    }
    Ok(())
}

/// Go：`modern_hd_compound_map.go:79`，`func bindModernHDCompoundMapRamp(frames []nativeCompoundPresentedFrame, scene *modernHDCompoundMapScene, pixels [][]byte, rgb [3]byte) error`
pub(crate) fn bind_modern_hd_compound_map_ramp(
    frames: &mut [NativeCompoundPresentedFrame],
    scene: Option<&Arc<ModernHDCompoundMapScene>>,
    pixels: &[Vec<u8>],
    rgb: [u8; 3],
) -> Result<()> {
    if frames.len() != 41 {
        return Err(game_err!("modern HD compound map: ramp length differs"));
    }
    bind_modern_hd_compound_map(frames, scene, pixels, None, &[], 0, false, "map-ramp")?;
    for (i, frame) in frames.iter_mut().enumerate() {
        let Some(source) = frame.hd_map.as_mut() else { continue };
        source.mix = 1.0 - i as f32 / 40.0;
        for (c, &v) in rgb.iter().enumerate() {
            source.target[c] = f32::from((v << 2) | (v >> 4)) / 255.0;
        }
        source.seal()?;
    }
    Ok(())
}

/// Go：`modern_hd_compound_map.go:98`，`func bindModernHDCompoundMapMask(frames []nativeCompoundPresentedFrame, scene *modernHDCompoundMapScene, baseline, masked []byte, targets []indexedmap.NativeCommandHealTailTarget, index byte, phase string) error`
pub(crate) fn bind_modern_hd_compound_map_mask(
    frames: &mut [NativeCompoundPresentedFrame],
    scene: Option<&Arc<ModernHDCompoundMapScene>>,
    baseline: &[u8],
    masked: &[u8],
    targets: &[indexedmap::NativeCommandHealTailTarget],
    index: u8,
    phase: &str,
) -> Result<()> {
    bind_modern_hd_compound_map_mask_stage(
        frames,
        scene,
        scene,
        &[baseline.to_vec(), masked.to_vec()],
        targets,
        index,
        phase,
    )
}

/// Go：`modern_hd_compound_map.go:102`，`func bindModernHDCompoundMapMaskStage(frames []nativeCompoundPresentedFrame, initial, stage *modernHDCompoundMapScene, pixels [][]byte, targets []indexedmap.NativeCommandHealTailTarget, index byte, phase string) error`
pub(crate) fn bind_modern_hd_compound_map_mask_stage(
    frames: &mut [NativeCompoundPresentedFrame],
    initial: Option<&Arc<ModernHDCompoundMapScene>>,
    stage: Option<&Arc<ModernHDCompoundMapScene>>,
    pixels: &[Vec<u8>],
    targets: &[indexedmap::NativeCommandHealTailTarget],
    index: u8,
    phase: &str,
) -> Result<()> {
    if pixels.len() != 2 || frames.len() != 11 {
        return Err(game_err!("modern HD compound map: mask sequence differs"));
    }
    for i in 0..frames.len() {
        let (scene, mask, event) = if i % 2 == 1 { (stage, targets, true) } else { (initial, &[][..], false) };
        bind_modern_hd_compound_map(
            &mut frames[i..i + 1],
            scene,
            &pixels[i % 2..i % 2 + 1],
            None,
            mask,
            index,
            event,
            phase,
        )?;
    }
    Ok(())
}

/// 準備好的畫格（Go 的 `prepared` 地圖，鍵是畫格序號）。
pub(crate) type StagedCompoundMap = Vec<(usize, Arc<ModernHDMapFrame>)>;

impl Game {
    /// Prepare every candidate privately. A failed F2 cannot replace the active map.
    ///
    /// Go：`modern_hd_compound_map.go:119`，`func (g *Game) stageModernHDCompoundMap(frames []nativeCompoundPresentedFrame, set *modernStoryPortraitSet) (func(), error)`
    ///
    /// 簽名改寫：Go 回傳「發布」函式，成功後呼叫它把 `prepared` 與 `theme` 寫進畫格來源；Rust 在準備全部成功後直接寫進
    /// `frames`（失敗時畫格不變），`set` 是目前的主題。沒有主題、或主題沒有 HD 地圖精靈時什麼都不做。
    pub(crate) fn stage_modern_hd_compound_map(&self, frames: &mut [NativeCompoundPresentedFrame]) -> Result<()> {
        let Some(set) = self.modern_story_portraits.as_ref() else { return Ok(()) };
        if frames.is_empty() || set.map_sprites_hd.is_empty() {
            return Ok(());
        }
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD compound map: incomplete HD world"));
        }
        let staged = self.prepare_modern_hd_compound_map(frames, set)?;
        let token = self.modern_theme_token();
        for (at, picture) in staged {
            if let Some(source) = frames[at].hd_map.as_mut() {
                (source.prepared, source.theme) = (Some(picture), token);
            }
        }
        Ok(())
    }

    fn prepare_modern_hd_compound_map(
        &self,
        frames: &[NativeCompoundPresentedFrame],
        set: &ModernStoryPortraitSet,
    ) -> Result<StagedCompoundMap> {
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD compound map: native assets absent"))?;
        struct PreparedScene {
            steady: ModernHDMapFrame,
            event: ModernHDMapFrame,
        }
        let mut scenes: HashMap<*const ModernHDCompoundMapScene, PreparedScene> = HashMap::new();
        let mut validated: HashMap<*const ModernHDCompoundMapScene, ()> = HashMap::new();
        let mut images: HashMap<(*const ModernHDCompoundMapScene, i64, i64), Arc<Picture>> = HashMap::new();
        let mut prepared = StagedCompoundMap::new();
        for (at, frame) in frames.iter().enumerate() {
            let Some(s) = frame.hd_map.as_ref() else { continue };
            let scene = s.scene.as_ref().ok_or_else(|| game_err!("modern HD compound map: frame source absent"))?;
            let key = Arc::as_ptr(scene);
            if let std::collections::hash_map::Entry::Vacant(entry) = validated.entry(key) {
                scene.validate(self)?;
                entry.insert(());
            }
            s.validate()?;
            if let std::collections::hash_map::Entry::Vacant(entry) = scenes.entry(key) {
                let input =
                    scene.input.as_ref().ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
                let steady = input.with_input(assets, |input| {
                    self.prepare_modern_hd_command_steady_stage(
                        input,
                        &scene.work,
                        &scene.vga,
                        &scene.palette,
                        set,
                        scene.stage.as_ref(),
                    )
                })?;
                let event = modern_player9_event_frame(&steady, &scene.vga, &scene.palette);
                entry.insert(PreparedScene { steady, event });
            }
            let base = &scenes[&key];
            let mut picture = if s.event { base.event.clone() } else { base.steady.clone() };
            let (mut work, mut vga) = (scene.work.clone(), scene.vga.clone());
            for source in &s.layers {
                let (entries, bank) = match source.resource {
                    5 => (&assets.command_heal_digits, set.map_overlays.as_ref()),
                    6 => (&assets.fdother6, set.map_effects.as_ref()),
                    _ => return Err(game_err!("modern HD compound map: invalid LMI resource")),
                };
                let entry = usize::try_from(source.entry)
                    .ok()
                    .and_then(|index| entries.get(index))
                    .ok_or_else(|| game_err!("modern HD compound map: missing LMI entry"))?;
                entry.blit_at(&mut work, 456, source.x + 0x8088 % 456, source.y + 0x8088 / 456, false)?;
                let image_key = (key, source.resource, source.entry);
                let image = match images.get(&image_key) {
                    Some(image) => image.clone(),
                    None => {
                        let image = self.compound_map_lmi_image(set, bank, source, entry, &scene.palette)?;
                        images.insert(image_key, image.clone());
                        image
                    }
                };
                let area = rect_add(image.bounds(), Point { x: source.x * 6, y: source.y * 6 });
                picture.overlays.push(ModernHDMapOverlayDraw {
                    entry: source.entry,
                    image: Some(image),
                    rect: area,
                    scale_to_rect: false,
                });
            }
            let input =
                scene.input.as_ref().ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
            if !s.mask_targets.is_empty() {
                self.prepare_compound_map_mask(s, scene, input, set, assets, &mut picture, &mut work, &mut vga)?;
            } else if s.damage {
                self.prepare_modern_hd_item_damage(s, scene, input, &mut picture, &mut work, &mut vga, set)?;
            } else if s.event {
                indexedmap::copy_native_unit_present_viewport(&mut vga, &work)?;
            }
            if vga != s.pixels {
                return Err(game_err!("modern HD compound map: native {} reconstruction differs", frame.hd_phase));
            }
            prepared.push((at, Arc::new(picture)));
        }
        Ok(prepared)
    }

    /// 換主題或換介面時替進行中的複合地圖演出重新準備（Go `applyTheme` 的 `stageModernHDCompoundMap(g.modernCompoundMapFrames(), set)`）。
    /// 全部成功才回傳發布函式；沒有主題或主題沒有 HD 地圖精靈時什麼都不做（畫格的主題序號不符，畫原生畫格）。
    pub(crate) fn stage_modern_hd_compound_map_jobs(&self) -> Result<StagedAction> {
        let frames = self.modern_compound_map_frames();
        let Some(set) = self.modern_story_portraits.as_ref().filter(|set| !set.map_sprites_hd.is_empty()) else {
            return Ok(Box::new(|_| {}));
        };
        if frames.is_empty() {
            return Ok(Box::new(|_| {}));
        }
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD compound map: incomplete HD world"));
        }
        let staged = self.prepare_modern_hd_compound_map(frames, set)?;
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            let frames = g.modern_compound_map_frames_mut();
            for (at, picture) in staged {
                if let Some(source) = frames.get_mut(at).and_then(|frame| frame.hd_map.as_mut()) {
                    (source.prepared, source.theme) = (Some(picture), token);
                }
            }
        }))
    }

    /// 一格效果或數字 LMI 的 HD 圖：主題宣告了這一格就逐項核對來源與尺寸並依調色盤重新著色；沒有宣告就把原生圖格放大六倍
    /// （索引 0 透明，其餘取場景調色盤）。
    fn compound_map_lmi_image(
        &self,
        _set: &ModernStoryPortraitSet,
        bank: Option<&ModernMapOverlayHDResource>,
        source: &indexedmap::NativeCommandTailLayer,
        entry: &fdother::LMI1Entry,
        palette: &[ColorRgba],
    ) -> Result<Arc<Picture>> {
        let mut image: Option<Arc<Picture>> = None;
        if let Some(bank) = bank {
            let frame = bank.frames.get(&source.entry);
            if bank.native.contains_key(&source.entry) || frame.is_some() {
                let ok = frame.is_some_and(|frame| frame.rect == rect(0, 0, entry.width * 6, entry.height * 6))
                    && bank.native.get(&source.entry) == Some(&modern_lmi_hd_description(source.entry, entry));
                if !ok {
                    return Err(game_err!(
                        "modern HD compound map: changed declared LMI source {}:{}",
                        source.resource,
                        source.entry
                    ));
                }
                image = frame.map(|frame| Arc::new(picture_from_go_rgba(frame)));
            }
        }
        if let Some(declared) = image {
            return self.colour_modern_hd_map_lmi(&declared, &entry.pixels, palette);
        }
        let (width, height) = (entry.width * 6, entry.height * 6);
        let mut picture = Picture::new_image(width, height);
        let data = picture.pixels_mut();
        for y in 0..height {
            for x in 0..width {
                let v = entry.pixels[(y / 6 * entry.width + x / 6) as usize];
                if v != 0 {
                    let c = palette[usize::from(v)];
                    let to = ((y * width + x) * 4) as usize;
                    data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        Ok(Arc::new(picture))
    }

    /// 遮罩格：把每個視窗內目標的 HD 單位圖蓋一層遮罩色（沿用單位圖的 alpha），並以原生遮罩重建 VGA。
    #[allow(clippy::too_many_arguments)]
    fn prepare_compound_map_mask(
        &self,
        s: &ModernHDCompoundMapSource,
        scene: &ModernHDCompoundMapScene,
        input: &FrozenCompoundMapInput,
        set: &ModernStoryPortraitSet,
        assets: &NativeMapAssets,
        picture: &mut ModernHDMapFrame,
        work: &mut [u8],
        vga: &mut [u8],
    ) -> Result<()> {
        let cache = input.selector_cache();
        indexedmap::compose_native_command_heal_mask_frame(
            work,
            vga,
            &scene.work,
            assets.units.as_ref(),
            cache,
            &s.mask_targets,
            input.camera_x(),
            input.camera_y(),
            input.idle_cycle(),
            s.mask_index,
        )?;
        let cycle = if input.idle_cycle() == 3 { 2 } else { input.idle_cycle() };
        let cache = cache.ok_or_else(|| game_err!("modern HD compound map: missing mask selector"))?;
        let ink = scene.palette.get(usize::from(s.mask_index)).copied().unwrap_or_default();
        for target in &s.mask_targets {
            let group = cache.key_for_slot(target.selector_slot)?;
            let images = set.map_sprites_hd.get(&group).map(Vec::as_slice).unwrap_or(&[]);
            let image = usize::try_from(cycle)
                .ok()
                .and_then(|cycle| images.get(cycle))
                .and_then(Option::as_ref)
                .ok_or_else(|| game_err!("modern HD compound map: missing mask selector"))?;
            let mut mask = Picture::new_image(144, 144);
            let data = mask.pixels_mut();
            for (to, from) in data.as_chunks_mut::<4>().0.iter_mut().zip(image.read_pixels().as_chunks::<4>().0) {
                let flat = ColorNrgba { r: ink.r, g: ink.g, b: ink.b, a: from[3] }.premultiplied();
                *to = [flat.r, flat.g, flat.b, flat.a];
            }
            let (x, y) = ((target.x - input.camera_x()) * 24, (target.y - input.camera_y()) * 24 - 6);
            let area = set.map_sprite_visual_rect(group, cycle, rect_add(mask.bounds(), Point { x: x * 6, y: y * 6 }));
            picture.overlays.push(ModernHDMapOverlayDraw {
                entry: -1,
                image: Some(Arc::new(mask)),
                rect: area,
                scale_to_rect: true,
            });
        }
        Ok(())
    }

    /// 目前主動演出的複合地圖畫格（Go `modernCompoundMapFrames`，給換主題時重新準備用）。
    ///
    /// Go：`modern_hd_compound_map.go:268`，`func (g *Game) modernCompoundMapFrames() []nativeCompoundPresentedFrame`
    pub(crate) fn modern_compound_map_frames(&self) -> &[NativeCompoundPresentedFrame] {
        if let Some(job) = &self.native_ai_item_presentation {
            return &job.frames;
        }
        if let Some(job) = &self.native_modifier_presentation {
            return &job.hd_frames;
        }
        if let Some(job) = &self.native_ai_command_modifier {
            return &job.frames;
        }
        if let Some(job) = &self.native_cmd32_presentation {
            return &job.frames;
        }
        if let Some(job) = &self.native_cmd33_presentation {
            return &job.frames;
        }
        if let Some(job) = &self.native_cmd34_presentation {
            return &job.frames;
        }
        if let Some(job) = &self.native_cmd35_presentation {
            return &job.frames;
        }
        &[]
    }

    /// [`Game::modern_compound_map_frames`] 的可變版本（同一個擁有者優先順序）。
    pub(crate) fn modern_compound_map_frames_mut(&mut self) -> &mut [NativeCompoundPresentedFrame] {
        if let Some(job) = &mut self.native_ai_item_presentation {
            return &mut job.frames;
        }
        if let Some(job) = &mut self.native_modifier_presentation {
            return &mut job.hd_frames;
        }
        if let Some(job) = &mut self.native_ai_command_modifier {
            return &mut job.frames;
        }
        if let Some(job) = &mut self.native_cmd32_presentation {
            return &mut job.frames;
        }
        if let Some(job) = &mut self.native_cmd33_presentation {
            return &mut job.frames;
        }
        if let Some(job) = &mut self.native_cmd34_presentation {
            return &mut job.frames;
        }
        if let Some(job) = &mut self.native_cmd35_presentation {
            return &mut job.frames;
        }
        &mut []
    }

    /// 畫準備好的地圖尾段世界。沒有準備好的世界、準備它的主題不是目前的主題、或沒有主題，回 `Ok(false)`（呼叫端畫原生畫格）。
    /// 調色盤漸變格（`mix != 0`）在世界圖上以著色器的混色朝目標色推。`screen` 為 `None` 是沒有畫面的呈現回報：要畫 HD 時畫到
    /// 丟棄的畫布。
    ///
    /// Go：`modern_hd_compound_map.go:288`，`func (g *Game) drawModernHDCompoundMapFrame(screen *ebiten.Image, frame *nativeCompoundPresentedFrame) (bool, error)`
    pub(crate) fn draw_modern_hd_compound_map_frame(
        &mut self,
        screen: Option<&mut Picture>,
        frame: &NativeCompoundPresentedFrame,
    ) -> Result<bool> {
        let token = self.modern_theme_token();
        let Some(s) = frame.hd_map.as_ref() else { return Ok(false) };
        let Some(prepared) = s.prepared.clone().filter(|_| token != 0 && s.theme == token) else {
            return Ok(false);
        };
        let mut scratch = None;
        let screen = match screen {
            Some(screen) => screen,
            None => scratch.insert(Picture::new_image(LOGICAL_W, LOGICAL_H)),
        };
        let tint = (s.mix != 0.0).then_some((s.target, s.mix));
        if !self.draw_prepared_modern_hd_map_frame_tinted(screen, &prepared, tint) {
            return Err(game_err!("modern HD compound map: prepared world not drawn"));
        }
        Ok(true)
    }
}

#[cfg(test)]
#[path = "modern_hd_compound_map_test.rs"]
mod tests;

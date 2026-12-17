//! Go 來源：`remake/cmd/fd2/modern_hd_map_gpu.go`（608 行）。
//!
//! 地圖層保留 HD6 計畫座標，繪製時依所選畫質投影到世界圖。

use super::*;

/// Go：`modern_hd_map_gpu.go:14`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDMapGPU {
    pub(crate) theme: Option<ModernStoryPortraitSet>,
    pub(crate) banner_name: String,
    pub(crate) quality: HdTextureQuality,
    textures: HdTextureCache,
    pub(crate) world: Option<Arc<Picture>>,
    banner: Option<Arc<Picture>>,
    /// 背景＋地形層與它的輸入，另記這一層涉及的不重複地形圖數。輸入逐像素相同時沿用，每幀只疊其餘圖層。
    base: Option<(ModernHDMapBaseKey, Arc<Picture>, u64)>,
    /// 上一張完整世界圖的全部輸入。相同時沿用同一個 `world`，外殼也就不重傳貼圖。
    last: Option<ModernHDMapFrameKey>,
    /// 效能觀測計數（Go `rendered`、`reused`、`terrainUploaded`、`terrainRetained`，`performance_trace.go` 讀）。
    /// `rendered`、`reused` 數 [`ModernHDMapGPU::compose`] 重畫與沿用整張世界圖的次數。地形的兩項數的是
    /// 背景＋地形層重建與沿用時涉及的不重複地形圖數（Go 數 GPU 貼圖的建立與保留，KNOWN_DIFFERENCES `perf-terrain-counters`）。
    pub(crate) rendered: u64,
    pub(crate) reused: u64,
    pub(crate) terrain_uploaded: u64,
    pub(crate) terrain_retained: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ModernHDMapBaseKey {
    background: Arc<Picture>,
    terrain: Vec<ModernHDTerrainDraw>,
    clip: Rectangle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ModernHDMapFrameKey {
    frame: ModernHDMapFrame,
    units: Vec<(Arc<Picture>, Rectangle)>,
    banner: Option<(String, i64)>,
}

/// 世界圖朝 `target` 混色（Go `modernHDBattleShader` 在 `FillColor`、`Subtract` 為 0 時的 `Fragment`）。
fn tint_world(world: &mut Picture, target: [f32; 3], mix: f32) {
    for pixel in world.pixels_mut().as_chunks_mut::<4>().0 {
        *pixel = shade_pixel(*pixel, None, 0.0, target, mix);
    }
}

pub(crate) const HD_MAP_WIDTH: i64 = 1920;
pub(crate) const HD_MAP_HEIGHT: i64 = 1200;

impl ModernHDMapGPU {
    pub(crate) fn set_quality(&mut self, quality: HdTextureQuality) {
        if self.quality != quality {
            self.quality = quality;
            self.world = None;
            self.last = None;
            self.base = None;
            self.textures = HdTextureCache::default();
            self.clear_banner();
        }
    }

    /// 上一張世界圖的輸入還有效（Go `frameValid`）。指令環畫在世界圖上之後作廢。
    pub(crate) fn frame_cache_valid(&self) -> bool {
        self.last.is_some()
    }

    pub(crate) fn clear_banner(&mut self) {
        self.banner_name.clear();
        self.banner = None;
    }

    pub(crate) fn compose(
        &mut self,
        frame: &ModernHDMapFrame,
        theme: &ModernStoryPortraitSet,
        banner: Option<(&str, i64)>,
    ) -> Result<Option<Arc<Picture>>> {
        let (Some(background), Some(ui)) = (&frame.background, &frame.ui) else {
            return Err(game_err!("modern HD map: missing background or UI"));
        };
        if frame.palette_add6 > 63 || [background, ui].iter().any(|p| (p.width, p.height) != (320, 200)) {
            return Err(game_err!("modern HD map: invalid plane size or palette addition"));
        }
        let clip = if rect_empty(&frame.viewport) { modern_hd_map_viewport() } else { frame.viewport };
        if let Some(range) = &frame.range
            && (range.width, range.height) != (320, 200)
        {
            return Err(game_err!("modern HD map: invalid range plane size"));
        }
        let units = frame
            .units
            .iter()
            .map(|unit| {
                let image = match &unit.colour_image {
                    Some(coloured) => coloured,
                    None => theme
                        .map_sprites_hd
                        .get(&unit.group)
                        .and_then(|frames| frames.get(unit.frame as usize))
                        .and_then(Option::as_ref)
                        .ok_or_else(|| game_err!("modern HD map: missing unit picture"))?,
                };
                Ok((image.clone(), theme.map_sprite_visual_rect(unit.group, unit.frame, unit.rect)))
            })
            .collect::<Result<Vec<_>>>()?;
        let logical_ui = (!frame.overlays_above_ui).then(|| ui.clone());
        let key = ModernHDMapFrameKey {
            frame: frame.clone(),
            units,
            banner: banner.map(|(name, step)| (name.to_owned(), step)),
        };
        if self.world.is_some() && self.last.as_ref() == Some(&key) {
            self.reused += 1;
            return Ok(logical_ui);
        }
        self.last = None;
        self.rendered += 1;
        self.textures.trim();
        let base_key = ModernHDMapBaseKey { background: background.clone(), terrain: frame.terrain.clone(), clip };
        let mut world = match &self.base {
            Some((cached, base, images)) if *cached == base_key => {
                self.terrain_retained += *images;
                (**base).clone()
            }
            _ => {
                let mut base = self.quality.world();
                draw_layer(&mut base, background, world_rect(), world_rect(), false);
                draw_terrain(&mut base, &frame.terrain, clip, &mut self.textures);
                let world = base.clone();
                let images =
                    frame.terrain.iter().map(|terrain| Arc::as_ptr(&terrain.image)).collect::<BTreeSet<_>>().len()
                        as u64;
                self.terrain_uploaded += images;
                self.base = Some((base_key, Arc::new(base), images));
                world
            }
        };
        if let Some(range) = &frame.range {
            draw_layer(&mut world, range, world_rect(), world_rect(), false);
        }
        for ((image, area), unit) in key.units.iter().zip(&frame.units) {
            let texture = self.textures.texture(self.quality, image);
            draw_layer(&mut world, &texture, *area, clip, unit.palette_band);
        }
        for foreground in &frame.foreground {
            let image = foreground
                .hd_image
                .as_ref()
                .map(|image| self.textures.texture(self.quality, image))
                .unwrap_or_else(|| foreground.image.clone());
            draw_layer(&mut world, &image, foreground.rect, clip, false);
        }
        if !frame.overlays_above_ui {
            draw_patches(&mut world, &frame.overlays, clip, &mut self.textures)?;
        }
        if let Some((name, step)) = banner {
            if self.banner_name != name || self.banner.is_none() {
                self.banner_name = name.to_owned();
                self.banner = Some(Arc::new(world));
            }
            let source = self.banner.as_ref().unwrap();
            world = if step < 0 { (**source).clone() } else { mosaic_world(source, step) };
        } else {
            self.clear_banner();
        }
        if frame.overlays_above_ui {
            draw_layer(&mut world, ui, world_rect(), world_rect(), false);
            draw_hud(&mut world, theme, frame, clip, &mut self.textures)?;
            draw_patches(&mut world, &frame.hud, clip, &mut self.textures)?;
            draw_patches(&mut world, &frame.overlays, clip, &mut self.textures)?;
        } else {
            draw_hud(&mut world, theme, frame, clip, &mut self.textures)?;
            draw_patches(&mut world, &frame.hud, clip, &mut self.textures)?;
        }
        if frame.palette_add6 != 0 {
            let addition = f32::from(frame.palette_add6) / 63.0;
            let mut pixels = world.read_pixels().to_vec();
            for p in pixels.as_chunks_mut::<4>().0 {
                for i in 0..3 {
                    p[i] = (f32::from(p[i]) + addition * f32::from(p[3])).min(f32::from(p[3])).round_ties_even() as u8;
                }
            }
            world.write_pixels(&pixels);
        }
        self.world = Some(Arc::new(world));
        self.last = Some(key);
        Ok(logical_ui)
    }
}

pub(crate) fn compose_poster_terrain(base: &Picture, terrain: &[ModernHDTerrainDraw], clip: Rectangle) -> Picture {
    let mut world = Picture::new_image(HD_MAP_WIDTH, HD_MAP_HEIGHT);
    draw_layer(&mut world, base, world_rect(), world_rect(), false);
    draw_terrain(&mut world, terrain, clip, &mut HdTextureCache::default());
    world
}

fn draw_terrain(world: &mut Picture, layers: &[ModernHDTerrainDraw], clip: Rectangle, cache: &mut HdTextureCache) {
    for terrain in layers {
        let rect = if terrain.scale_to_rect {
            terrain.rect
        } else {
            at_size(terrain.rect.min, terrain.image.width, terrain.image.height)
        };
        let texture = cache.texture(HdTextureQuality::for_world(world), &terrain.image);
        draw_layer(world, &texture, rect, clip, false);
    }
}

fn world_rect() -> Rectangle {
    rect(0, 0, HD_MAP_WIDTH, HD_MAP_HEIGHT)
}

fn at_size(origin: Point, width: i64, height: i64) -> Rectangle {
    rect(origin.x, origin.y, origin.x + width, origin.y + height)
}

fn draw_layer(world: &mut Picture, image: &Picture, area: Rectangle, clip: Rectangle, dim: bool) {
    let quality = HdTextureQuality::for_world(world);
    let mut op = DrawImageOptions::default();
    op.geo_m.scale(
        (area.max.x - area.min.x) as f64 / image.width as f64,
        (area.max.y - area.min.y) as f64 / image.height as f64,
    );
    op.geo_m.translate(area.min.x as f64, area.min.y as f64);
    op.geo_m.scale(quality.density(), quality.density());
    if dim {
        op.color_scale.scale(0.55, 0.55, 0.6, 1.0);
    }
    world.sub_image_mut(quality.raster_rect(clip)).draw_image(image, &op);
}

/// Go `modernHDMapGPU.drawUnitClipped`（`modern_hd_map_gpu.go:278`）：單位圖縮到 `mapSpriteVisualRect`，在 `clip` 內。
fn draw_unit(
    world: &mut Picture,
    theme: &ModernStoryPortraitSet,
    unit: &ModernHDMapUnitDraw,
    clip: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    let image = match &unit.colour_image {
        Some(coloured) => coloured,
        None => theme
            .map_sprites_hd
            .get(&unit.group)
            .and_then(|frames| frames.get(unit.frame as usize))
            .and_then(Option::as_ref)
            .ok_or_else(|| game_err!("modern HD map: missing unit picture"))?,
    };
    let texture = cache.texture(HdTextureQuality::for_world(world), image);
    draw_layer(
        world,
        &texture,
        theme.map_sprite_visual_rect(unit.group, unit.frame, unit.rect),
        clip,
        unit.palette_band,
    );
    Ok(())
}

/// HUD 的單位圖不經 `mapSpriteVisualRect`：直接縮成 144×144 放在補丁的位置。
fn draw_hud_unit_picture(
    world: &mut Picture,
    theme: Option<&ModernStoryPortraitSet>,
    unit: &ModernHDMapUnitDraw,
    region: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    let image = match &unit.colour_image {
        Some(coloured) => coloured,
        None => theme
            .and_then(|theme| theme.map_sprites_hd.get(&unit.group))
            .and_then(|frames| frames.get(unit.frame as usize))
            .and_then(Option::as_ref)
            .ok_or_else(|| game_err!("modern HD map: missing HUD unit picture"))?,
    };
    let texture = cache.texture(HdTextureQuality::for_world(world), image);
    draw_layer(world, &texture, at_size(unit.rect.min, 144, 144), region, false);
    Ok(())
}

/// Go `modernHDMapGPU.drawHUDUnit`（`modern_hd_map_gpu.go:111`）：24×24 的底圖放大 6 倍，其上是 HD 單位圖，最上面是血量。
fn draw_hud_unit(
    world: &mut Picture,
    theme: Option<&ModernStoryPortraitSet>,
    patch: Option<&ModernHDMapHUDUnit>,
    clip: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    let Some(patch) = patch else { return Ok(()) };
    let region = rect_intersect(rect_intersect(patch.unit.rect, clip), world_rect());
    if rect_empty(&region) {
        return Ok(());
    }
    let (Some(base), Some(above)) = (&patch.base, &patch.above) else {
        return Err(game_err!("modern HD map: incomplete HUD unit patch"));
    };
    let area = at_size(patch.unit.rect.min, 144, 144);
    draw_layer(world, base, area, region, false);
    draw_hud_unit_picture(world, theme, &patch.unit, region, cache)?;
    draw_layer(world, above, area, region, false);
    Ok(())
}

/// Go `modernHDMapGPU.drawHUD`（`modern_hd_map_gpu.go:142`）。沒有面板時只畫單位補丁；有面板時依序畫面板底圖、地形、
/// 單位（HD 單位圖或原生單位）與最上層的血量。
pub(crate) fn draw_hud(
    world: &mut Picture,
    theme: &ModernStoryPortraitSet,
    frame: &ModernHDMapFrame,
    clip: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    draw_hud_parts(world, Some(theme), frame.hud_panel.as_ref(), frame.hud_unit.as_ref(), clip, cache)
}

pub(crate) fn draw_hud_parts(
    world: &mut Picture,
    theme: Option<&ModernStoryPortraitSet>,
    panel: Option<&ModernHDMapHUDPanel>,
    unit: Option<&ModernHDMapHUDUnit>,
    clip: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    let Some(panel) = panel else { return draw_hud_unit(world, theme, unit, clip, cache) };
    let region = rect_intersect(rect_intersect(panel.rect, clip), world_rect());
    if rect_empty(&region) {
        return Ok(());
    }
    let (Some(base), Some(above), Some(terrain)) = (&panel.base, &panel.above, &panel.terrain) else {
        return Err(game_err!("modern HD map: incomplete HUD panel"));
    };
    let at = panel.rect.min;
    draw_layer(world, base, at_size(at, base.width, base.height), region, false);
    let slot = Point { x: at.x + 36, y: at.y + 30 };
    draw_layer(world, terrain, at_size(slot, 144, 144), region, false);
    if let Some(h) = unit {
        draw_hud_unit_picture(world, theme, &h.unit, region, cache)?;
    } else if let Some(native) = &panel.native_unit {
        draw_layer(world, native, at_size(slot, 144, 144), region, false);
    }
    draw_layer(world, above, at_size(at, above.width, above.height), region, false);
    Ok(())
}

fn draw_patches(
    world: &mut Picture,
    patches: &[ModernHDMapOverlayDraw],
    clip: Rectangle,
    cache: &mut HdTextureCache,
) -> Result<()> {
    for patch in patches {
        let Some(image) = &patch.image else { return Err(game_err!("modern HD map: missing overlay picture")) };
        let area = if patch.scale_to_rect { patch.rect } else { at_size(patch.rect.min, image.width, image.height) };
        let texture = cache.texture(HdTextureQuality::for_world(world), image);
        draw_layer(world, &texture, area, clip, false);
    }
    Ok(())
}

fn mosaic_world(source: &Picture, step: i64) -> Picture {
    let scale = HdTextureQuality::for_world(source).scale() as usize;
    let block = indexedmap::phase_banner_block(step) as usize * scale;
    let width = source.width as usize;
    let inset = 4 * scale;
    let dim = (indexedmap::phase_banner_dim(step) as f32 / 63.0 * 255.0).round_ties_even() as u8;
    let original = source.read_pixels().as_chunks::<4>().0;
    let mut pixels = original.to_vec();
    for y in inset..source.height as usize - inset {
        let row = y * width;
        let base = (inset + (y - inset) / block * block) * width;
        for x in inset..width - inset {
            let at = base + inset + (x - inset) / block * block;
            let [r, g, b, a] = original[at];
            pixels[row + x] = [r.saturating_sub(dim), g.saturating_sub(dim), b.saturating_sub(dim), a];
        }
    }
    let mut world = Picture::new_image(source.width, source.height);
    world.write_pixels(pixels.as_flattened());
    world
}

/// `drawPreparedModernHDMapFrame` 畫面部分（Go：`modern_hd_map_gpu.go:332` 後半）：世界在原尺寸圖上，邏輯畫面只放 2 倍的介面層。
fn present_hd_world(screen: &mut Picture, renderer: &ModernHDMapGPU, separate_world: bool, ui: Option<Arc<Picture>>) {
    screen.clear();
    if !separate_world {
        let mut op = DrawImageOptions::default();
        let world = renderer.world.as_ref().unwrap();
        op.geo_m.scale(LOGICAL_W as f64 / world.width as f64, LOGICAL_H as f64 / world.height as f64);
        screen.draw_image(world, &op);
    }
    if let Some(ui) = ui {
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        screen.draw_image(&ui, &op);
    }
}

impl Game {
    /// Go `drawModernHDMapFrame`（`modern_hd_map_gpu.go:295`）開頭四個分支：事件擁有者各自凍結的 HD 世界（系統確認框、
    /// 狀態到期框、完整獎勵、獎勵訊息）。有的話直接畫它（`drawPreparedModernHDMapFrame(frame, false)`），不再合成新的原生畫格、
    /// 不推進時鐘、不帶回合橫幅。系統確認框的世界在 #331 第二片補上，順序同 Go（最先）。
    pub(crate) fn presented_modern_hd_world(&self) -> Option<Arc<ModernHDMapFrame>> {
        if let Some(hd) = self.native_system_end_turn_ui.as_ref().and_then(|state| state.hd.as_ref())
            && self.modern_hd_world_current(hd.world.as_ref(), hd.theme)
        {
            return hd.world.clone();
        }
        if self.transient_ui
            && let Some(p) = self.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref())
            && self.modern_hd_world_current(p.world.as_ref(), p.theme)
        {
            return p.world.clone();
        }
        let state = self.native_system_end_turn_ui.as_ref()?;
        if let Some(hd) = state.death_reward.as_ref().and_then(|p| p.hd.as_ref())
            && self.modern_hd_world_current(hd.world.as_ref(), hd.theme)
        {
            return hd.world.clone();
        }
        let message = state.reward_message.as_ref()?;
        if self.modern_hd_world_current(message.hd_world.as_ref(), message.hd_theme) {
            return message.hd_world.clone();
        }
        None
    }

    /// Event owners supply their immutable frame without composing another native
    /// frame, advancing a dialogue, or inheriting the ordinary phase banner.
    ///
    /// Go：`modern_hd_map_gpu.go:347`，`func (g *Game) drawPreparedModernHDMapFrame(screen *ebiten.Image, frame *modernHDMapFrame, banner bool) bool`
    ///
    /// 簽名改寫：只有 `banner = false` 的呼叫端（事件擁有者、列震動與索引轉場）呼叫它，所以省略 `banner`；主路徑
    /// `draw_modern_hd_map_frame` 另帶回合橫幅。Go 的 GPU 圖層快取（`frameKey`）由 [`ModernHDMapGPU::compose`] 的
    /// 輸入比對取代。合成失敗時寫 `load_err` 並回 `false`（Go 只有色盤相加失敗才寫）。
    pub(crate) fn draw_prepared_modern_hd_map_frame(&mut self, screen: &mut Picture, frame: &ModernHDMapFrame) -> bool {
        self.draw_prepared_modern_hd_map_frame_tinted(screen, frame, None)
    }

    /// [`Game::draw_prepared_modern_hd_map_frame`]，世界圖合成之後可以朝一個顏色混色（Go `drawModernHDCompoundMapFrame` 的
    /// `CompoundShader`：`FillColor` 0、`Subtract` 0，`Tint` 與 `Mix` 由調色盤漸變格給）。混色後的世界不能當下一幀的快取。
    pub(crate) fn draw_prepared_modern_hd_map_frame_tinted(
        &mut self,
        screen: &mut Picture,
        frame: &ModernHDMapFrame,
        tint: Option<([f32; 3], f32)>,
    ) -> bool {
        if frame.background.is_none() || frame.ui.is_none() {
            return false;
        }
        let Some(theme) = self.modern_story_portraits.as_ref() else { return false };
        let renderer = self.modern_hd_map_gpu.get_or_insert_with(ModernHDMapGPU::default);
        renderer.set_quality(self.player_hd_quality);
        let ui = match renderer.compose(frame, theme, None) {
            Ok(ui) => ui,
            Err(err) => {
                self.load_err = err.message().to_string();
                return false;
            }
        };
        if let Some((target, mix)) = tint {
            if let Some(world) = renderer.world.as_mut() {
                tint_world(Arc::make_mut(world), target, mix);
            }
            renderer.last = None;
        }
        present_hd_world(screen, renderer, self.modern_hd_separate_world, ui);
        self.clear_modern_hd_text();
        self.modern_hd_world_visible = true;
        self.modern_hd_map_presented_frame = self.frame;
        self.modern_hd_map_presented = Some(frame.clone());
        true
    }

    pub(crate) fn draw_modern_hd_map_frame(&mut self, screen: &mut Picture) -> Result<()> {
        if let Some(world) = self.presented_modern_hd_world() {
            return if self.draw_prepared_modern_hd_map_frame(screen, &world) {
                Ok(())
            } else if self.modern_story_portraits.is_none() {
                Err(game_err!("modern HD map: missing theme"))
            } else {
                Err(game_err!("{}", self.load_err))
            };
        }
        if self.has_hd_story_map_source() {
            let frame = self.prepare_hd_story_map().inspect_err(|_| screen.clear())?;
            self.modern_hd_map_frame = Some(frame);
        } else {
            self.modern_hd_map_composing = true;
            let result = self.compose_native_map_frame();
            self.modern_hd_map_composing = false;
            result?;
        }
        let step = self.phase_banner_step();
        let timed_dialogue = self.modern_hd_timed_dialogue_eligible();
        let frame = self.modern_hd_map_frame.as_ref().ok_or_else(|| game_err!("modern HD map: missing frame"))?;
        let frame = if timed_dialogue {
            let cells = &self.native_class_ui.as_ref().unwrap().dialogue;
            let control = &self.native_dialogue_layout.as_ref().unwrap().control;
            self.native_level_up_dialogue
                .as_mut()
                .unwrap()
                .freeze_hd_world(frame, cells, control)
                .inspect_err(|_| screen.clear())?
        } else {
            frame
        };
        let theme = self.modern_story_portraits.as_ref().ok_or_else(|| game_err!("modern HD map: missing theme"))?;
        let banner = (self.banner_t > 0 && !self.banner.is_empty()).then_some((self.banner.as_str(), step));
        let renderer = self.modern_hd_map_gpu.get_or_insert_with(ModernHDMapGPU::default);
        renderer.set_quality(self.player_hd_quality);
        let ui = renderer.compose(frame, theme, banner)?;
        present_hd_world(screen, renderer, self.modern_hd_separate_world, ui);
        self.modern_hd_world_visible = true;
        self.modern_hd_map_presented_frame = self.frame;
        self.modern_hd_map_presented = Some(frame.clone());
        Ok(())
    }
}

impl Game {
    /// The modern cells use the same raw origin/offsets, availability and Draw
    /// acknowledgement as the native action overlay, above foreground but below HUD.
    ///
    /// Go：`modern_hd_map_gpu.go:502`，`func (g *Game) drawModernHDMapRing() error`
    ///
    /// 圖示畫在目前的 HD 世界圖上（Go 畫在 `r.World`）。Go 先 `frameValid = false`，下一幀不能沿用這張帶環的世界，
    /// Rust 同樣把 [`ModernHDMapGPU`] 的 `last` 清掉，下一幀的 `compose` 重畫（背景與地形層仍沿用快取）。
    pub(crate) fn draw_modern_hd_map_ring(&mut self) -> Result<()> {
        let Some(mut renderer) = self.modern_hd_map_gpu.take() else {
            return Err(game_err!("modern HD ring: incomplete sources"));
        };
        let result = self.draw_modern_hd_map_ring_on(&mut renderer);
        self.modern_hd_map_gpu = Some(renderer);
        result
    }

    fn draw_modern_hd_map_ring_on(&mut self, r: &mut ModernHDMapGPU) -> Result<()> {
        let incomplete = || game_err!("modern HD ring: incomplete sources");
        if r.world.is_none() || self.modern_story_portraits.is_none() {
            return Err(incomplete());
        }
        let Some(view) = self.st.as_ref().filter(|st| st.has_native_map_view_state).map(|st| st.native_map_view_state)
        else {
            return Err(incomplete());
        };
        r.last = None;
        let overlay = self.native_action_overlay_state();
        let (frame, closing) = self.action_overlay_render_state();
        let mut offsets = fdother::action_overlay_frame_offsets(frame, closing)?;
        let mut steady = !self.action_overlay_blocks_input();
        if steady && self.native_action_overlay_open_frame_variant {
            offsets = fdother::action_overlay_frame_offsets(3, false)?;
            steady = false;
        }
        if steady {
            offsets = [-0x23a0, 0x378, 0x3a8, 0x2ac0];
        }
        let origin = fdother::action_overlay_origin(view.visible_cursor_x, view.visible_cursor_y)?;
        let base = indexedmap::native_unit_present_strip_layout_for(0, 0, 0, 0).work_offset;
        let stride = fdicon::NATIVE_MAP_STRIDE;
        let viewport = modern_hd_map_viewport();
        let mut draws = Vec::new();
        for (direction, &offset) in offsets.iter().enumerate() {
            let direction = direction as i64;
            let mut index = overlay.cell_index(direction)?;
            let icon =
                self.ring_icons[direction as usize].clone().ok_or_else(|| game_err!("modern HD ring: missing icon"))?;
            let position = origin + offset;
            let x = (position % stride - base % stride + 4) * 6;
            let y = (position / stride - base / stride + 4) * 6;
            let enabled = fdother::action_overlay_accepts_direction(overlay.availability, direction);
            if steady && direction == self.ring_sel && enabled {
                index = overlay.selected_cell_index(direction, self.action_overlay_blink.phase)?;
            }
            draws.push(self.modern_action_icon_draw(Some(&icon), rect(x, y, x + 168, y + 156), index, enabled)?);
        }
        let world = Arc::make_mut(r.world.as_mut().ok_or_else(incomplete)?);
        for (picture, op) in &mut draws {
            op.geo_m.scale(r.quality.density(), r.quality.density());
            world.sub_image_mut(r.quality.raster_rect(viewport)).draw_image(picture, op);
        }
        let theme = self.modern_story_portraits.as_ref().ok_or_else(incomplete)?;
        let (hud_panel, hud_unit) = self
            .modern_hd_map_frame
            .as_ref()
            .map(|f| (f.hud_panel.as_ref(), f.hud_unit.as_ref()))
            .unwrap_or((None, None));
        if !closing && self.modern_hd_map_frame.is_some() {
            let st = self.st.as_ref().ok_or_else(incomplete)?;
            for raw in &st.units {
                if raw.x != view.cursor_x || raw.y != view.cursor_y {
                    continue;
                }
                let (entry, ok) = raw.native_unit_layer_entry();
                if !ok {
                    return Err(game_err!("modern HD ring: cursor provenance absent"));
                }
                if entry.inactive {
                    continue;
                }
                let assets = self.native_map_assets.as_ref().ok_or_else(incomplete)?;
                let input = indexedmap::FrameInput {
                    unit_bank: assets.units.as_ref(),
                    selector_cache: st.native_map_selector_cache.as_ref(),
                    units: vec![entry],
                    camera_x: view.camera_x,
                    camera_y: view.camera_y,
                    idle_cycle: st.native_map_cycle_state.idle,
                    moving_cycle: st.native_map_cycle_state.moving,
                    pixel_shift: st.native_unit_pixel_shift_state.value,
                    ..Default::default()
                };
                for plan in build_modern_hd_map_unit_plan(&input, base, &theme.map_sprites_hd)? {
                    draw_unit(world, theme, &plan, viewport, &mut r.textures)?;
                }
                draw_hud_parts(world, Some(theme), hud_panel, hud_unit, viewport, &mut r.textures)?;
                self.mark_action_overlay_drawn();
                return Ok(());
            }
        }
        draw_hud_parts(world, Some(theme), hud_panel, hud_unit, viewport, &mut r.textures)?;
        self.mark_action_overlay_drawn();
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_hd_map_gpu_test.rs"]
mod tests;

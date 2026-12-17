//! Go 來源：`remake/cmd/fd2/modern_hd_battle_runtime.go`（343 行）。
//!
//! 骨架：Go 檔的 10 個函式中產生 5 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// Go：`modern_hd_battle_runtime.go:14`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDBattleSource {
    pub(crate) panel_text: Option<ModernBattlePanelText>,
    pub(crate) archive: String,
    pub(crate) frame: figani::Frame,
    pub(crate) resource: i64,
    pub(crate) index: i64,
    pub(crate) dx: i64,
    pub(crate) dy: i64,
    pub(crate) fill: i64,
    /// Go `Clip`（`*image.Rectangle`）：這一層只畫在這個矩形內；捲動來源把它平移到工作緩衝座標。
    pub(crate) clip: Option<Rectangle>,
    /// Go `SurfaceLUT`：一般指令演出的背景與台座換色（LUT）。
    pub(crate) surface_lut: Option<Arc<ModernBattleSurfaceLUT>>,
    /// Go `PackedShader`、`PackedColours`：指令 6 受擊色循環（見 `modern_hd_packed_colour.rs`）。
    pub(crate) packed_shader: i64,
    pub(crate) packed_colours: Vec<u8>,
}

/// Go：`modern_hd_battle_runtime.go:25`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDBattleSources {
    pub(crate) base: Vec<u8>,
    pub(crate) layers: Vec<ModernHDBattleSource>,
    pub(crate) base_scenery: Vec<ModernHDBattleSource>,
    /// Go `FlameEmbers`：指令 29 的火星（只有呈現狀態）。
    pub(crate) flame_embers: Option<ModernHDFlameEmberState>,
}

/// Go：`modern_hd_battle_runtime.go:32`，`func modernHDBattleBodySources(base []byte, attack, idle figani.Frame, side byte, present battlepresent.NativePhysicalBodyPresent, attackResource, attackFrame, idleResource, idleFrame int) *modernHDBattleSources`
pub(crate) fn modern_hd_battle_body_sources(
    base: &[u8],
    attack: &figani::Frame,
    idle: &figani::Frame,
    side: u8,
    present: &battlepresent::NativePhysicalBodyPresent,
    attack_resource: i64,
    attack_frame: i64,
    idle_resource: i64,
    idle_frame: i64,
) -> ModernHDBattleSources {
    let a = ModernHDBattleSource {
        frame: attack.clone(),
        resource: attack_resource,
        index: attack_frame,
        fill: -1,
        ..Default::default()
    };
    let b = ModernHDBattleSource {
        frame: idle.clone(),
        resource: idle_resource,
        index: idle_frame,
        dx: present.dx,
        dy: present.dy,
        fill: present.opaque_fill,
        ..Default::default()
    };
    let layers = if (side == 0 && attack.raw_byte7 & 1 == 0) || (side != 0 && attack.raw_byte7 & 1 != 0) {
        vec![a, b]
    } else {
        vec![b, a]
    };
    ModernHDBattleSources { base: base.to_vec(), layers, ..Default::default() }
}

impl NativePhysicalScene {
    /// Go：`modern_hd_battle_runtime.go:43`，`func (scene *nativePhysicalScene) modernResources() []int`
    ///
    /// 這場演出會用到的 FIGANI 資源：攻方的待機與攻擊、守方的待機，有反擊時再加守方的攻擊。
    pub(crate) fn modern_resources(&self) -> Vec<i64> {
        let mut resources = vec![self.actor_battle_fig * 3, self.actor_battle_fig * 3 + 1, self.target_battle_fig * 3];
        if self.body_resources.as_ref().is_some_and(|r| r.counter.is_some()) {
            resources.push(self.target_battle_fig * 3 + 1);
        }
        resources
    }
}

impl Game {
    /// Go：`modern_hd_battle_runtime.go:54`，`func (g *Game) modernHDBattleWanted(scene *nativePhysicalScene) bool`
    ///
    /// 忠實模式（沒有 HD 美術、HD 介面關閉）在第一個守門就回 `false`。HD 美術開啟後依主題的背景、台座與動畫登錄判定。
    pub(crate) fn modern_hd_battle_wanted(&self, scene: Option<&NativePhysicalScene>) -> bool {
        let Some(scene) = scene else {
            return false;
        };
        if scene.body_resources.as_ref().is_none_or(|b| b.attack.is_none()) {
            return false;
        }
        if self.modern_hd_interface_enabled() && !scene.hd_panel_text.is_empty() {
            return true;
        }
        let Some(set) = self.modern_story_portraits.as_ref().filter(|set| set.has_hd) else {
            return false;
        };
        if scene.selection.has_separate_backgrounds && (0..3).any(|index| set.battle_surface("BG.DAT", index).is_some())
        {
            return true;
        }
        if modern_battle_backdrop_geometry(&scene.background_frame)
            && (set.battle_surface("BG.DAT", i64::from(scene.selection.base_bg)).is_some()
                || set.battle_surface("TAI.DAT", i64::from(scene.selection.tai)).is_some()
                || (scene.selection.has_separate_backgrounds
                    && modern_battle_backdrop_geometry(&scene.target_background)
                    && set.battle_surface("BG.DAT", i64::from(modern_physical_target_bg_index(scene))).is_some()))
        {
            return true;
        }
        scene.modern_resources().into_iter().any(|resource| set.battle_animation(resource).is_some())
    }

    /// 目前擁有 HD 戰鬥畫面的演出（Go `syncModernHDBattleOwner` 的 `owner`）。Go 比 `any` 的指標；Rust 以演出的種類編號
    /// 辨識（物理演出的場景是 1，其餘依 Go 的 switch 順序）。兩次連續的同種演出之間一定有一幀沒有擁有者（地圖畫面）。
    fn modern_hd_battle_owner(&self) -> Option<OwnerToken> {
        let owner = if self.atk.is_some() { Some(1) } else { None };
        let kinds = [
            (self.native_cmd24_presentation.is_some(), 24),
            (self.native_cmd29_presentation.is_some(), 29),
            (self.native_cmd0_presentation.is_some(), 1000),
            (self.native_cmd1_presentation.is_some(), 1001),
            (self.native_cmd2_presentation.is_some(), 1002),
            (self.native_cmd3_presentation.is_some(), 1003),
            (self.native_cmd6_presentation.is_some(), 1006),
            (self.native_cmd7_presentation.is_some(), 1007),
            (self.native_cmd8_presentation.is_some(), 1008),
            (self.native_cmd9_ai_presentation.is_some(), 1009),
            (self.native_cmd5_presentation.is_some(), 1005),
            (self.native_cmd32_presentation.is_some(), 32),
            (self.native_cmd33_presentation.is_some(), 33),
            (self.native_cmd34_presentation.is_some(), 34),
            (self.native_cmd35_presentation.is_some(), 35),
        ];
        kinds.into_iter().find(|(active, _)| *active).map(|(_, id)| id).or(owner).map(OwnerToken)
    }

    /// Go：`modern_hd_battle_runtime.go:85`，`func (g *Game) syncModernHDBattleOwner()`
    ///
    /// `modernHDBattleGPU` 只在 HD 戰鬥畫面建立；忠實模式下是 nil，Go 直接返回。擁有者或主題換了，來源快取與鏡頭重來。
    pub(crate) fn sync_modern_hd_battle_owner(&mut self) {
        if self.modern_hd_battle_gpu.is_none() {
            return;
        }
        let (owner, theme) = (self.modern_hd_battle_owner(), self.modern_theme_token());
        let r = self.modern_hd_battle_gpu.as_mut().expect("上面檢查過");
        if r.owner != owner || r.theme != theme {
            r.reset_sources();
            (r.camera_owner, r.camera_theme, r.camera_active, r.camera_start_frame) = (None, 0, false, 0);
            (r.owner, r.theme) = (owner, theme);
        }
    }

    /// Go：`modern_hd_battle_runtime.go:133`，`func (g *Game) modernHDBattlePlan(sources *modernHDBattleSources, palette color.Palette, subtract float32) (modernHDBattlePlan, error)`
    ///
    /// `sources` 收 `&mut`：面板文字的 `raster` 快取留在來源裡（Go 的 `*modernBattlePanelText` 指標共用）。
    pub(crate) fn modern_hd_battle_plan(
        &self,
        sources: &mut ModernHDBattleSources,
        palette: &ColorPalette,
        subtract: f32,
    ) -> Result<ModernHDBattlePlan> {
        let set = self.modern_story_portraits.as_ref();
        let mut plan = ModernHDBattlePlan {
            base: sources.base.clone(),
            palette: palette.clone(),
            hd_subtract: subtract,
            ..Default::default()
        };
        if set.is_some_and(|set| set.battle_presentation.is_some())
            && let Some(clean) = modern_battle_camera_base(sources)
        {
            (plan.base, plan.camera_ready) = (clean, true);
        }
        let ModernHDBattleSources { base_scenery, layers, flame_embers, .. } = sources;
        for source in base_scenery.iter_mut().chain(layers.iter_mut()) {
            if source.surface_lut.is_some() && source.archive != "BG.DAT" && source.archive != "TAI.DAT" {
                return Err(game_err!("modern HD battle: LUT requires a surface source"));
            }
            if (source.archive == "BG.DAT" || source.archive == "TAI.DAT") && source.resource < 0 {
                return Err(game_err!("modern HD battle: invalid surface resource"));
            }
            let mut picture: Option<Arc<Picture>> = None;
            let mut key = String::new();
            let mut hd_rect: Option<Rectangle> = None;
            let mut visual_scale = ModernHDVisualScale(0);
            if let Some(panel) = source.panel_text.as_mut()
                && self.interface_mode != PLAYER_INTERFACE_ORIGINAL
            {
                (picture, key) = panel.raster_painted(palette)?;
            }
            if source.resource >= 0
                && let Some(set) = set
            {
                match source.archive.as_str() {
                    "BG.DAT" | "TAI.DAT" => {
                        let surface = set.battle_surface_hd(source)?;
                        (picture, key) = match surface {
                            Some((picture, key)) => (Some(picture), key),
                            None => (None, String::new()),
                        };
                        if let Some(lut) = source.surface_lut.as_ref() {
                            (picture, key) = match lut.prepared(picture.as_ref(), &key, &source.frame)? {
                                Some((picture, key)) => (Some(picture), key),
                                None => (None, String::new()),
                            };
                        }
                    }
                    "" | "FIGANI.DAT" | "FDOTHER.DAT" => {
                        let (entries, entry) = if source.archive == "FDOTHER.DAT" {
                            (&set.battle_effects, set.battle_effect(source.resource))
                        } else {
                            (&set.battle_animations, set.battle_animation(source.resource))
                        };
                        picture = modern_battle_hd_frame(entries, source.resource, source.index)?;
                        if picture.is_some()
                            && let Some(entry) = entry
                        {
                            key = entry.hashes[source.index as usize].clone();
                            visual_scale = entry.visual_scale;
                            if let Some(rectangles) = Some(&entry.hd_rects).filter(|r| !r.is_empty()) {
                                hd_rect = Some(rect_add(
                                    rectangles[source.index as usize],
                                    Point { x: source.dx * 6, y: source.dy * 6 },
                                ));
                            }
                        }
                    }
                    _ => return Err(game_err!("modern HD battle: unsupported source archive")),
                }
            }
            let f = modern_battle_surface_native_frame(source)?;
            let mut r = rect(
                (f.x + source.dx) * 6,
                (f.y + source.dy) * 6,
                (f.x + source.dx + f.width) * 6,
                (f.y + source.dy + f.height) * 6,
            );
            if let Some(hd_rect) = hd_rect {
                r = hd_rect;
            }
            if picture.is_some() {
                r = visual_scale.rect(r, rect_dy(&r));
            }
            let clip = match source.clip {
                None => None,
                Some(c) => {
                    let limit = (1 << 20) / 6;
                    if c.min.x > c.max.x
                        || c.min.y > c.max.y
                        || c.min.x < -limit
                        || c.min.y < -limit
                        || c.max.x > limit
                        || c.max.y > limit
                    {
                        return Err(game_err!("modern HD battle: invalid source clip"));
                    }
                    Some(Rectangle {
                        min: Point { x: c.min.x * 6, y: c.min.y * 6 },
                        max: Point { x: c.max.x * 6, y: c.max.y * 6 },
                    })
                }
            };
            let panel = source.panel_text.is_some();
            plan.layers.push(ModernHDBattleLayer {
                native: f,
                hd: picture,
                hd_key: key,
                rect: r,
                fill: source.fill,
                clip,
                packed_shader: source.packed_shader,
                packed_colours: source.packed_colours.clone(),
                preserve_palette: panel,
                screen_fixed: panel,
                opacity: None,
            });
        }
        plan.particles = modern_hd_flame_ember_layers(set, flame_embers.as_ref())?;
        Ok(plan)
    }

    /// Go：`modern_hd_battle_runtime.go:236`，`func (g *Game) publishModernHDBattle(screen *ebiten.Image, sources *modernHDBattleSources, palette color.Palette, subtract float32) error`
    pub(crate) fn publish_modern_hd_battle(
        &mut self,
        screen: &mut Picture,
        sources: &mut ModernHDBattleSources,
        palette: &ColorPalette,
        subtract: f32,
    ) -> Result<()> {
        let plan = self.modern_hd_battle_plan(sources, palette, subtract)?;
        self.publish_modern_hd_battle_plan(screen, plan)
    }

    /// Go：`modern_hd_battle_runtime.go:244`，`func (g *Game) publishModernHDBattlePlan(screen *ebiten.Image, plan modernHDBattlePlan) error`
    ///
    /// 世界圖依畫質放在 `modern_hd_battle_gpu.world`，螢幕清成透明。外殼把世界圖放在 640×400 介面下方
    /// （`PlayerRunner::draw_window_layers`）。沒有獨立世界的路徑（章重播的擷取）把世界縮到邏輯畫面。
    pub(crate) fn publish_modern_hd_battle_plan(
        &mut self,
        screen: &mut Picture,
        mut plan: ModernHDBattlePlan,
    ) -> Result<()> {
        let max_zoom = self.modern_story_portraits.as_ref().and_then(|set| set.battle_presentation).map(|p| p.max_zoom);
        let frame = self.frame;
        if self.modern_hd_battle_gpu.is_none() {
            self.modern_hd_battle_gpu = Some(ModernHDBattleGPU::default());
        }
        self.sync_modern_hd_battle_owner();
        let gpu = self.modern_hd_battle_gpu.as_mut().expect("上面建立過");
        gpu.set_quality(self.player_hd_quality);
        match max_zoom {
            Some(max_zoom) if plan.camera_ready => plan.camera_zoom = gpu.presentation_zoom(frame, max_zoom),
            _ => gpu.camera_active = false,
        }
        gpu.draw(&plan)?;
        screen.clear();
        self.modern_hd_battle_visible = true;
        if !self.modern_hd_separate_world
            && let Some(world) = self.modern_hd_battle_gpu.as_ref().and_then(|gpu| gpu.world.clone())
        {
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(LOGICAL_W as f64 / world.width as f64, LOGICAL_H as f64 / world.height as f64);
            screen.draw_image(&world, &op);
        }
        Ok(())
    }

    /// Go：`modern_hd_battle_runtime.go:263`，`func (g *Game) modernHDBattlePreludeSources(scene *nativePhysicalScene, stage int) (sources *modernHDBattleSources, err error)`
    pub(crate) fn modern_hd_battle_prelude_sources(
        &self,
        scene: &NativePhysicalScene,
        stage: i64,
    ) -> Result<ModernHDBattleSources> {
        let unavailable = || game_err!("modern HD battle: prelude sources unavailable");
        let (Some(r), true) =
            (scene.body_resources.as_ref(), (0..=8).contains(&stage) && scene.prelude_base.len() == 64000)
        else {
            return Err(unavailable());
        };
        let mut base = scene.prelude_base.clone();
        let scenery =
            modern_physical_scenery(Some(scene), r.actor_side == 0 && !scene.selection.has_separate_backgrounds)?;
        let idle = |animation: &Option<figani::Animation>| animation.as_ref().and_then(|a| a.frames.first().cloned());
        let (Some(actor_idle), Some(target_idle)) = (idle(&r.actor_idle), idle(&r.target_idle)) else {
            return Err(unavailable());
        };
        let mut a = ModernHDBattleSource {
            frame: actor_idle,
            resource: scene.actor_battle_fig * 3,
            fill: -1,
            ..Default::default()
        };
        let b = ModernHDBattleSource {
            frame: target_idle,
            resource: scene.target_battle_fig * 3,
            fill: -1,
            ..Default::default()
        };
        let separate = scene.selection.has_separate_backgrounds;
        let mut sources = if r.actor_side == 0 {
            if !separate && scenery.is_empty() {
                // 尚未納入來源橋接的原框保留既有原生 base。
                let mut platform = r.platform.clone();
                (platform.x, platform.y) = (164, 157);
                platform.blit(&mut base, 320, -1)?;
            }
            a.dx = -stage * 10;
            let layers = if separate { vec![a] } else { vec![a, b] };
            ModernHDBattleSources { base, base_scenery: scenery, layers, ..Default::default() }
        } else {
            let platform = &r.platform;
            let mut p = ModernHDBattleSource {
                frame: figani::Frame {
                    x: 164,
                    y: 157,
                    width: platform.width,
                    height: platform.height,
                    pixels: platform.indexed.clone(),
                    mask: platform.mask.clone(),
                    ..Default::default()
                },
                resource: -1,
                dx: stage * 10,
                fill: -1,
                ..Default::default()
            };
            if !scenery.is_empty() {
                p = modern_physical_platform_source(scene)?;
                p.dx = stage * 10;
            }
            a.dx = stage * 10;
            let layers = if separate { vec![p, a] } else { vec![b, p, a] };
            ModernHDBattleSources { base, base_scenery: scenery, layers, ..Default::default() }
        };
        bind_modern_physical_panel_text(Some(scene), Some(&mut sources));
        Ok(sources)
    }

    /// Go：`modern_hd_battle_runtime.go:312`，`func (g *Game) drawModernHDBattlePrelude(screen *ebiten.Image, scene *nativePhysicalScene) (bool, error)`
    pub(crate) fn draw_modern_hd_battle_prelude(
        &mut self,
        screen: &mut Picture,
        scene: &mut NativePhysicalScene,
    ) -> Result<bool> {
        if !self.modern_hd_battle_wanted(Some(scene)) {
            return Ok(false);
        }
        let frame = scene
            .prelude
            .get(usize::try_from(scene.prelude_frame).unwrap_or(usize::MAX))
            .ok_or_else(|| game_err!("modern HD battle: prelude frame unavailable"))?;
        let mut sources = self.modern_hd_battle_prelude_sources(scene, frame.stage)?;
        let palette = color_palette_from_nrgba(&fdother::parse_vga_palette(&frame.dac)?);
        self.publish_modern_hd_battle(screen, &mut sources, &palette, (frame.stage * 6) as f32 / 63.0)?;
        Ok(true)
    }

    /// Go：`modern_hd_battle_runtime.go:331`，`func (g *Game) drawModernHDBattleBody(screen *ebiten.Image, scene *nativePhysicalScene, job *nativePhysicalBodyJob) (bool, error)`
    ///
    /// `wanted` 是呼叫端先算好的 `modernHDBattleWanted(scene)`（工作在場景裡，無法同時以 `&mut` 借出兩者）。
    pub(crate) fn draw_modern_hd_battle_body(
        &mut self,
        screen: &mut Picture,
        wanted: bool,
        job: &mut NativePhysicalBodyJob,
    ) -> Result<bool> {
        if !wanted || job.hd_sources.is_none() {
            return Ok(false);
        }
        let mut palette = self.native_ui_palette.clone();
        if let Some(c) = job.palette0 {
            palette[0] = c.premultiplied();
        }
        let sources = job.hd_sources.as_mut().expect("上面檢查過");
        self.publish_modern_hd_battle(screen, sources, &palette, 0.0)?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "modern_hd_battle_runtime_test.rs"]
mod tests;

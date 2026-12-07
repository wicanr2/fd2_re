//! Go 來源：`remake/cmd/fd2/modern_hd_item_map.go`（115 行）。
//!
//! #334 A 片：道具的地圖演出。效果層與數字層的 LMI 圖依調色盤著色（`colourModernHDMapLMI`），指令傷害道具（0x1cd17）的
//! 單位混色格以場景調色盤的八色輪替把每個目標的 HD 人物圖重新著色（`prepareModernHDItemDamage`）。

use super::modern_hd_terrain::TerrainColourContext;
use super::*;

impl Game {
    /// 道具與指令演出的交易前後 HD 地圖場景：交易前取穩定畫格凍結的輸入，交易後取剛組出的輸入。沒有 HD 地圖美術
    /// （忠實模式、沒有主題或只有人像的主題）時不建立，回 `(None, None)`。
    ///
    /// Go 的呼叫端各自呼叫 `freezeNativeCommand9MapInput` 與兩次 `newModernHDCompoundMapScene`。
    pub(crate) fn modern_hd_before_after_scenes(
        &self,
        palette: &[ColorRgba],
        before: (&[u8], &[u8]),
        post_input: &indexedmap::NativeFrameInput<'_>,
        post: (&[u8], &[u8]),
    ) -> (Option<Arc<ModernHDCompoundMapScene>>, Option<Arc<ModernHDCompoundMapScene>>) {
        if !self.modern_hd_compound_map_wanted() {
            return (None, None);
        }
        let before = self.new_modern_hd_compound_map_scene(self.steady_compound_input(), before.0, before.1, palette);
        let frozen_post = self.freeze_compound_map_scene_input(post_input);
        let after = self.new_modern_hd_compound_map_scene(frozen_post, post.0, post.1, palette);
        (Some(before), Some(after))
    }

    /// Go：`modern_hd_item_map.go:11`，`func (g *Game) colourModernHDMapLMI(picture *image.RGBA, pixels []byte, palette color.Palette) (*image.RGBA, error)`
    ///
    /// 圖格用到的顏色索引都沒有改變（目前調色盤與基準相同）就沿用原圖（`Arc` 同一份）。
    pub(crate) fn colour_modern_hd_map_lmi(
        &self,
        picture: &Arc<Picture>,
        pixels: &[u8],
        palette: &[ColorRgba],
    ) -> Result<Arc<Picture>> {
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD map LMI: native palette absent"))?;
        let ctx =
            TerrainColourContext::new(assets.map_index as u8, &assets.palette, palette, &modern_hd_identity_lut())?;
        let mut seen = [false; 256];
        for &c in pixels {
            if c != 0 {
                seen[usize::from(c)] = true;
            }
        }
        let colours: Vec<u8> = (0..=255u8).filter(|&c| seen[usize::from(c)]).collect();
        if colours.is_empty() {
            return Err(game_err!("modern HD map LMI: source has no writes"));
        }
        if colours.iter().all(|&c| ctx.raw[usize::from(c)] == ctx.base[usize::from(c)]) {
            return Ok(picture.clone());
        }
        shade_modern_hd_image(picture, &colours, &ctx).map(Arc::new)
    }

    /// The original's index rotation stays in its native producer. The HD coverage
    /// follows the same pose/slot and uses the existing RGB mapping approximation.
    ///
    /// Go：`modern_hd_item_map.go:64`，`func (g *Game) prepareModernHDItemDamage(s *modernHDCompoundMapSource, picture *modernHDMapFrame, work, vga []byte, set *modernStoryPortraitSet) error`
    ///
    /// 簽名改寫：場景與凍結輸入由呼叫端（`prepare_modern_hd_compound_map`）傳入。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare_modern_hd_item_damage(
        &self,
        s: &ModernHDCompoundMapSource,
        scene: &ModernHDCompoundMapScene,
        input: &FrozenCompoundMapInput,
        picture: &mut ModernHDMapFrame,
        work: &mut [u8],
        vga: &mut [u8],
        set: &ModernStoryPortraitSet,
    ) -> Result<()> {
        if !s.damage
            || !(0..=7).contains(&s.damage_blend)
            || !NATIVE_1CD17_RAW_BASES.contains(&s.damage_base)
            || !s.mask_targets.is_empty()
        {
            return Err(game_err!("modern HD item: damage source changed"));
        }
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD item: native assets absent"))?;
        let cache = input.selector_cache();
        indexedmap::compose_native_ai_item_damage_blend_frame(
            work,
            vga,
            &scene.work,
            assets.units.as_ref(),
            cache,
            &s.damage_targets,
            input.camera_x(),
            input.camera_y(),
            input.idle_cycle(),
            s.damage_blend,
            s.damage_base,
        )?;
        let mut ctx = TerrainColourContext::new(
            scene.map_index as u8,
            &assets.palette,
            &scene.palette,
            &modern_hd_identity_lut(),
        )?;
        for i in 0..256usize {
            let c = scene.palette[((i + s.damage_blend as usize) & 7) + usize::from(s.damage_base)];
            ctx.raw[i] = [c.r, c.g, c.b];
        }
        let cycle = if input.idle_cycle() == 3 { 2 } else { input.idle_cycle() };
        let units = assets.units.as_ref().ok_or_else(|| game_err!("modern HD item: unit bank absent"))?;
        for target in &s.damage_targets {
            let cache = cache.ok_or_else(|| game_err!("modern HD item: damage selector unavailable"))?;
            let group = cache.key_for_slot(target.selector_slot).map_err(|err| game_err!("{err}"))?;
            let native = units.sprite_for(group, 0, cycle).map_err(|err| game_err!("{err}"))?;
            if native.mask.iter().all(|&m| m == 0) {
                continue;
            }
            let image = usize::try_from(cycle)
                .ok()
                .and_then(|cycle| set.map_sprites_hd.get(&group).and_then(|images| images.get(cycle)))
                .and_then(Option::as_ref)
                .ok_or_else(|| game_err!("modern HD item: damage selector unavailable"))?;
            let shaded = shade_modern_hd_map_figure(Some(image), native, &ctx)?;
            let (x, y) = ((target.x - input.camera_x()) * 24, (target.y - input.camera_y()) * 24 - 6);
            let area =
                set.map_sprite_visual_rect(group, cycle, rect_add(shaded.bounds(), Point { x: x * 6, y: y * 6 }));
            picture.overlays.push(ModernHDMapOverlayDraw {
                entry: -1,
                image: Some(Arc::new(shaded)),
                rect: area,
                scale_to_rect: true,
            });
        }
        Ok(())
    }
}

/// `0x1CD17` 的混色底值取自 `0x52006[commandID]`：物品路線與敵方指令 0..3 是 `0x20`，敵方指令 8 的簡略演出是 `0xC8`
/// （Rust 新增，Go 版凍結只有 `0x20`）。
const NATIVE_1CD17_RAW_BASES: [u8; 2] = [0x20, 0xc8];

/// Go：`modern_hd_item_map.go:42`，`func bindModernHDItemDamage(frames []nativeCompoundPresentedFrame, scene *modernHDCompoundMapScene, pixels [][]byte, targets []indexedmap.NativeCommandHealTailTarget, blend [10]int, rawBase byte) error`
///
/// `blend` 是 Go 的 `[10]int`（敵方指令傷害道具的十格混色順序）。
pub(crate) fn bind_modern_hd_item_damage(
    frames: &mut [NativeCompoundPresentedFrame],
    scene: Option<&Arc<ModernHDCompoundMapScene>>,
    pixels: &[Vec<u8>],
    targets: &[indexedmap::NativeCommandHealTailTarget],
    blend: &[i64],
    raw_base: u8,
) -> Result<()> {
    if frames.len() != 10 || pixels.len() != 10 || blend.len() < 10 || !NATIVE_1CD17_RAW_BASES.contains(&raw_base) {
        return Err(game_err!("modern HD item: damage schedule changed"));
    }
    bind_modern_hd_compound_map(frames, scene, pixels, None, &[], 0, true, "item-blend")?;
    for (i, frame) in frames.iter_mut().enumerate() {
        let Some(s) = frame.hd_map.as_mut() else { continue };
        s.damage = true;
        s.damage_targets = targets.to_vec();
        (s.damage_blend, s.damage_base) = (blend[i], raw_base);
        s.seal()?;
    }
    Ok(())
}

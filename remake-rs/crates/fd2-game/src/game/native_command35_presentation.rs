//! Go 來源：`remake/cmd/fd2/native_command35_presentation.go`（553 行）。
//!
//! 原版索引色路徑、HD 戰鬥段綁定（`bindModernHDCompound*`、`drawModernHDCompoundFrame`）與地圖尾段
//! （`bindModernHDCompoundMap*`、`stageModernHDCompoundMap`，#334 A 片）都已移植。

use super::*;

/// Go：`native_command35_presentation.go:15`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Default)]
pub(crate) struct NativeCommand35PresentationJob {
    pub(crate) actor: Option<UnitIdx>,
    pub(crate) plan: Option<battle::NativeCompoundCommand35Plan>,
    pub(crate) frames: Vec<NativeCompoundPresentedFrame>,
    pub(crate) frame: i64,
    pub(crate) repeat: i64,
    pub(crate) publish_at: [i64; 3],
    pub(crate) stage_end: [i64; 3],
    pub(crate) published: i64,
    pub(crate) drawn: bool,
    pub(crate) holding: bool,
    pub(crate) hold: i64,
    pub(crate) hold_stage: i64,
    pub(crate) rng_before: u16,
    pub(crate) baseline_work: Vec<u8>,
    pub(crate) baseline_vga: Vec<u8>,
    pub(crate) stage_work: [Vec<u8>; 3],
    pub(crate) stage_vga: [Vec<u8>; 3],
    pub(crate) then: Option<Box<dyn FnOnce(&mut Game, battle::NativeCompoundCommand35Result) + Send>>,
}

/// 某一段結算後的戰場複本：目標的暫態位元組與 HP 換成那一段的值。
///
/// Go：`native_command35_presentation.go:31`，`func nativeCommand35ClonedState(st *battle.State, states []battle.NativeCommand35TargetState) (*battle.State, error)`
pub(crate) fn native_command35_cloned_state(
    st: Option<&battle::State>,
    states: &[battle::NativeCommand35TargetState],
) -> Result<battle::State> {
    let Some(st) = st.filter(|st| !st.units.is_empty() && !states.is_empty()) else {
        return Err(game_err!("native command35 cloned state unavailable"));
    };
    let mut clone = st.clone();
    for (index, state) in states.iter().enumerate() {
        let Some(copied) = state.target.and_then(|t| clone.units.get_mut(t)) else {
            return Err(game_err!("native command35 cloned target {index} unavailable"));
        };
        copied.native_transient = state.native_transient;
        copied.hp = state.hp;
    }
    Ok(clone)
}

impl Game {
    /// 玩家指令 35（0x27FC9 → 三次 0x22D1B）：前段與指令 32 相同（FDOTHER #68，含共用尾段），地圖尾段
    /// 連跑三段效果、遮罩與數字，每段數字的第一格寫入那一段的結果。HD 戰鬥段與地圖尾段（#334 A 片）一併綁定。
    ///
    /// Go：`native_command35_presentation.go:57`，`func (g *Game) startNativeCommand35Presentation(actor, confirmed *battle.Unit, then func(battle.NativeCompoundCommand35Result)) error`
    pub(crate) fn start_native_command35_presentation(
        &mut self,
        actor_index: UnitIdx,
        confirmed: Option<UnitIdx>,
        then: Box<dyn FnOnce(&mut Game, battle::NativeCompoundCommand35Result) + Send>,
    ) -> Result<()> {
        let actor = self.st.as_ref().and_then(|st| st.units.get(actor_index)).cloned();
        let (true, Some(actor), Some(confirmed)) =
            (self.current_native_system_options().full_presentation_enabled(), actor, confirmed)
        else {
            return Err(game_err!("native command35 presentation context unavailable"));
        };
        self.require_separated_command_sounds(94, &[1, 2])?;
        if self.native_cmd35_presentation.is_some()
            || self.native_cmd34_presentation.is_some()
            || self.native_cmd33_presentation.is_some()
            || self.native_command32_presentation_busy()
        {
            return Err(game_err!("native command35 presentation already active"));
        }
        let st = self.st.as_ref().unwrap();
        if !st.has_native_map_view_state
            || self.native_map_work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
            || self.native_map_vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE
            || self.native_map_dac.len() != 256 * 3
            || !native_map_assets_available(self.native_map_assets.as_ref())
        {
            return Err(game_err!("native command35 indexed map state unavailable"));
        }
        let plan = st.plan_native_compound_command35(Some(actor_index), Some(confirmed), self.native_rng_state)?;
        let r = &plan.result;
        if r.stages.len() != 3 || r.stage_states.len() != 3 || r.stage_states[0].is_empty() {
            return Err(game_err!("native command35 final target array unavailable"));
        }
        let animations = separated_asset_path("animations");
        let actor_idle = figani::load_separated_resource(&animations, actor.battle_fig * 3)
            .ok()
            .filter(|idle| !idle.frames.is_empty())
            .ok_or_else(|| game_err!("native command35 actor idle FIGANI unavailable"))?;
        let actor_effect = figani::load_separated_resource(&animations, actor.battle_fig * 3 + 1)?;
        let first_target = r.stage_states[0][0]
            .target
            .and_then(|t| st.units.get(t))
            .filter(|t| t.has_battle_fig)
            .ok_or_else(|| game_err!("native command35 first target BattleFig unavailable"))?;
        let first_target_fig = first_target.battle_fig;
        let target_idle = figani::load_separated_resource(&animations, first_target_fig * 3)
            .ok()
            .filter(|idle| !idle.frames.is_empty())
            .ok_or_else(|| game_err!("native command35 target idle FIGANI unavailable"))?;
        let common_effect = figani::load_separated_archive_resource(&animations, "FDOTHER.DAT", 68)?;
        let common_schedule = figani::build_native_compound_presentation_schedule(35, Some(&common_effect))
            .ok()
            .filter(|s| s.tail_enabled && s.mixer_sample2_frame == 1)
            .ok_or_else(|| game_err!("native command35 common schedule unavailable"))?;
        let publish_hd = stage_modern_battle_hd_banks(
            self.modern_story_portraits.as_ref(),
            &[actor.battle_fig * 3, actor.battle_fig * 3 + 1, first_target_fig * 3],
            &[68],
        )?;
        let tail_schedule = fdother::build_native_command35_tail_schedule()?;
        let a = self.native_map_assets.as_ref().unwrap();
        for stage in &tail_schedule {
            if (a.fdother6.len() as i64) < stage.effect_start + stage.effect_frames
                || a.command_heal_digits.len() as i64 <= stage.digit_bias + 9
            {
                return Err(game_err!("native command35 tail FDOTHER #5/#6 descriptors unavailable"));
            }
        }
        let (palette_dac, battle_palette) = load_native_battle_palette()
            .ok()
            .filter(|(dac, _)| dac.len() == 256 * 3)
            .ok_or_else(|| game_err!("native command35 battle DAC unavailable"))?;
        let actor_selector = native_command24_bg_selector(self.m.as_ref(), &actor)?;
        let surfaces = separated_asset_path("surfaces");
        let background = fdother::load_separated_single_frame(&surfaces, "BG.DAT", actor_selector)?;
        let panel_assets = battle::load_native_item_panel_data_assets(&separated_asset_path(""))?;
        let actor_record = battle::native_battle_panel_record_for_unit(Some(&actor))?;
        let actor_unit_index = native_command24_runtime_unit_index(self.st.as_ref(), Some(actor_index))?;
        let platform = if actor.native_record_byte6 != 0 {
            Some(fdother::load_separated_single_frame(&surfaces, "TAI.DAT", actor_selector)?)
        } else {
            None
        };
        let chapter = self.handler_chapter;
        let mut panel_text: Vec<ModernBattlePanelText> = Vec::new();
        let actor_base = self.localized_native_command24_captured_base(
            &background,
            &panel_assets,
            &actor_record,
            actor_unit_index,
            chapter,
            platform.as_ref(),
            Some(&mut panel_text),
            &[],
        )?;
        let prelude_base = self.localized_native_command24_captured_base(
            &background,
            &panel_assets,
            &actor_record,
            actor_unit_index,
            chapter,
            None,
            Some(&mut panel_text),
            &[],
        )?;
        let prelude_input = battlepresent::NativeCommandPreludeInput {
            base: &prelude_base,
            actor_idle: actor_idle.frames[0].clone(),
            platform: platform.as_ref(),
            raw_side: actor.native_record_byte6,
            mode: 1,
            baseline_dac: &palette_dac,
            ..Default::default()
        };
        let prelude = battlepresent::build_native_command_prelude_frames(&prelude_input)?;
        let prelude_images: Vec<Option<Arc<Picture>>> = native_command24_prelude_images(&prelude)?
            .into_iter()
            .map(|frame| Some(Arc::new(Picture::from_indexed(&frame))))
            .collect();
        let actor_presents = battlepresent::build_native_compound_actor_presents(
            &actor_base,
            Some(&actor_effect),
            Some(&target_idle),
            actor.native_record_byte6,
        )?;
        let actor_pixels: Vec<Vec<u8>> = actor_presents.iter().map(|present| present.pixels.clone()).collect();
        let actor_images = native_command24_indexed_images(&actor_pixels, &battle_palette)?;
        let common = battlepresent::build_native_compound_common_frames(
            &actor_base,
            actor_effect.frames.first().ok_or_else(|| game_err!("native command35 actor effect is empty"))?,
            Some(&common_effect),
            common_schedule,
        )?;
        let actor_slide = native_command24_indexed_images(&common.actor_slide, &battle_palette)?;
        let effect_slide = native_command24_indexed_images(&common.effect_slide, &battle_palette)?;
        let main_images = native_command24_indexed_images(&common.main, &battle_palette)
            .ok()
            .filter(|images| !images.is_empty())
            .ok_or_else(|| game_err!("native command35 main frames unavailable"))?;
        let tail_deltas: Vec<i64> = (0..common.tail.len() as i64).map(|index| 40 - 4 * index).collect();
        let common_tail_images =
            native_compound_images_with_dac(&common.tail, &palette_dac, &tail_deltas, common_schedule.palette_rgb)?;

        let st = self.st.as_ref().unwrap();
        let view = st.native_map_view_state;
        let target_units: Vec<Option<UnitIdx>> = plan.result.stage_states[0].iter().map(|state| state.target).collect();
        let tail_targets = native_command_heal_tail_targets(Some(st), &target_units)?;
        let effect_targets: Vec<indexedmap::NativeCommandHealTailTarget> = tail_targets
            .iter()
            .copied()
            .filter(|t| {
                (view.camera_x - 1..=view.camera_x + 12).contains(&t.x)
                    && (view.camera_y - 1..=view.camera_y + 8).contains(&t.y)
            })
            .collect();
        let (baseline_work, baseline_vga) = (self.native_map_work.clone(), self.native_map_vga.clone());
        let roster = st.native_map_frame_roster()?;
        let (hud, hud_ok) = self.native_map_hud_input();
        if !hud_ok {
            return Err(game_err!("native command35 post-transaction HUD unavailable"));
        }
        let map_palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&self.native_map_dac)?);
        let mut tail_effect_images: [Vec<Option<Arc<Picture>>>; 3] = Default::default();
        let mut mask_images: [Vec<Option<Arc<Picture>>>; 3] = Default::default();
        let mut digit_images: [Vec<Option<Arc<Picture>>>; 3] = Default::default();
        let mut stage_work: [Vec<u8>; 3] = Default::default();
        let mut stage_vga: [Vec<u8>; 3] = Default::default();
        let (mut stage_base_work, mut stage_base_vga) = (baseline_work.clone(), baseline_vga.clone());
        // HD 複合地圖場景：每一段的交易前場景接在上一段的交易後輸入上（第一段取穩定畫格凍結的輸入）。忠實模式與沒有 HD
        // 地圖美術時不建立。
        let map_wanted = self.modern_hd_compound_map_wanted();
        let mut stage_input = map_wanted.then(|| self.steady_compound_input());
        let mut map_before_stage: [Option<Arc<ModernHDCompoundMapScene>>; 3] = Default::default();
        let mut map_after_stage: [Option<Arc<ModernHDCompoundMapScene>>; 3] = Default::default();
        let mut effect_sources: [Vec<Vec<indexedmap::NativeCommandTailLayer>>; 3] = Default::default();
        let mut digit_sources: [Vec<Vec<indexedmap::NativeCommandTailLayer>>; 3] = Default::default();
        let mut effect_pixels_by_stage: [Vec<Vec<u8>>; 3] = Default::default();
        let mut mask_pixels_by_stage: [Vec<Vec<u8>>; 3] = Default::default();
        let mut digit_pixels_by_stage: [Vec<Vec<u8>>; 3] = Default::default();
        for (stage_index, schedule) in tail_schedule.iter().enumerate() {
            let st = self.st.as_ref().unwrap();
            let a = self.native_map_assets.as_ref().unwrap();
            if let Some(input) = stage_input.take() {
                map_before_stage[stage_index] =
                    Some(self.new_modern_hd_compound_map_scene(input, &stage_base_work, &stage_base_vga, &map_palette));
            }
            let mut effect_pixels = Vec::with_capacity(schedule.effect_frames as usize);
            for frame in 0..schedule.effect_frames {
                let (mut work, mut vga) = (stage_base_work.clone(), stage_base_vga.clone());
                let layers = indexedmap::compose_native_command_heal_effect_frame_with_sources(
                    &mut work,
                    &mut vga,
                    &stage_base_work,
                    &a.fdother6[(schedule.effect_start + frame) as usize],
                    &effect_targets,
                    view.camera_x,
                    view.camera_y,
                    6,
                    schedule.effect_start + frame,
                )?;
                effect_pixels.push(vga);
                effect_sources[stage_index].push(layers);
            }
            let (mut mask_work, mut mask_vga) = (stage_base_work.clone(), stage_base_vga.clone());
            indexedmap::compose_native_command_heal_mask_frame(
                &mut mask_work,
                &mut mask_vga,
                &stage_base_work,
                a.units.as_ref(),
                st.native_map_selector_cache.as_ref(),
                &effect_targets,
                view.camera_x,
                view.camera_y,
                roster.cycles.idle,
                schedule.mask_index as u8,
            )?;
            let cloned_state = native_command35_cloned_state(Some(st), &plan.result.stage_states[stage_index])?;
            let mut post_input = build_native_map_frame_input(
                Some(a),
                self.m.as_ref(),
                Some(&cloned_state),
                NativeMapFrameRuntime { hud, ..Default::default() },
            )?;
            let (mut post_work, mut post_vga) = (baseline_work.clone(), baseline_vga.clone());
            indexedmap::compose_native_frame(&mut post_work, &mut post_vga, &mut post_input)?;
            (stage_work[stage_index], stage_vga[stage_index]) = (post_work.clone(), post_vga.clone());
            if map_wanted {
                let frozen_post = self.freeze_compound_map_scene_input(&post_input);
                map_after_stage[stage_index] = Some(self.new_modern_hd_compound_map_scene(
                    frozen_post.clone(),
                    &post_work,
                    &post_vga,
                    &map_palette,
                ));
                stage_input = Some(frozen_post);
            }
            (stage_base_work, stage_base_vga) = (post_work.clone(), post_vga.clone());
            let stage = &plan.result.stages[stage_index];
            let mut queue = Vec::with_capacity(tail_targets.len() * 4);
            for (target_index, target) in tail_targets.iter().enumerate() {
                let in_camera = (view.camera_x..view.camera_x + 12).contains(&target.x)
                    && (view.camera_y - 1..=view.camera_y + 7).contains(&target.y);
                let application = &stage.results[target_index];
                let (processed, value) = (application.applied, application.damage.actual);
                if processed {
                    queue = battle::append_native_presentation_digits(
                        &queue,
                        value,
                        schedule.digit_bias,
                        target.record_index,
                        in_camera,
                    )?;
                } else if in_camera {
                    queue = battle::append_native_presentation_miss(&queue, target.record_index);
                }
            }
            let mut digit_pixels = Vec::with_capacity(schedule.digit_frames as usize);
            for frame in 0..schedule.digit_frames {
                let (mut work, mut vga) = (post_work.clone(), post_vga.clone());
                let layers = indexedmap::compose_native_command_heal_digit_frame_with_sources(
                    &mut work,
                    &mut vga,
                    &post_work,
                    &a.command_heal_digits,
                    &queue,
                    &tail_targets,
                    view.camera_x,
                    view.camera_y,
                    schedule.digit_vertical,
                    frame,
                )?;
                digit_pixels.push(vga);
                digit_sources[stage_index].push(layers);
            }
            (effect_pixels_by_stage[stage_index], digit_pixels_by_stage[stage_index]) =
                (effect_pixels.clone(), digit_pixels.clone());
            mask_pixels_by_stage[stage_index] = vec![baseline_vga.clone(), mask_vga.clone()];
            tail_effect_images[stage_index] = native_command24_indexed_images(&effect_pixels, &map_palette)?;
            mask_images[stage_index] =
                native_command24_indexed_images(&[baseline_vga.clone(), mask_vga], &map_palette)?;
            digit_images[stage_index] = native_command24_indexed_images(&digit_pixels, &map_palette)?;
        }
        let ramp_pixels: Vec<Vec<u8>> = (0..=40).map(|_| baseline_vga.clone()).collect();
        let ramp_deltas: Vec<i64> = (0..=40).collect();
        let ramp_images = native_compound_images_with_dac(
            &ramp_pixels,
            &self.native_map_dac,
            &ramp_deltas,
            common_schedule.palette_rgb,
        )?;

        let mut frames = Vec::new();
        append_native_compound_frames(&mut frames, prelude_images, 1)?;
        bind_modern_hd_compound_prelude(&mut frames, &prelude, &prelude_input, actor.battle_fig * 3)?;
        let actor_start = frames.len();
        append_native_compound_frames(&mut frames, actor_images, 1)?;
        bind_modern_hd_compound_actor(
            &mut frames[actor_start..],
            &actor_presents,
            &actor_base,
            Some(&actor_effect),
            Some(&target_idle),
            actor.native_record_byte6,
            actor.battle_fig * 3 + 1,
            first_target_fig * 3,
            &palette_dac,
        )?;
        frames.last_mut().unwrap().delay += common_schedule.prelude_hold_ticks;
        let actor_slide_start = frames.len();
        append_native_compound_frames(&mut frames, actor_slide, 1)?;
        bind_modern_hd_compound_actor_slide(
            &mut frames[actor_slide_start..],
            &actor_base,
            &actor_effect.frames[0],
            actor.battle_fig * 3 + 1,
            &common_schedule,
            &palette_dac,
        )?;
        let effect_slide_len = effect_slide.len();
        append_native_compound_frames(&mut frames, effect_slide, 1)?;
        let at = frames.len() - effect_slide_len;
        bind_modern_hd_compound_frames(
            &mut frames[at..],
            &actor_base,
            Some(&common_effect),
            &common_schedule,
            "slide",
            &palette_dac,
        )?;
        let main_start = frames.len();
        append_native_compound_frames(&mut frames, main_images, common_schedule.main_delay_ticks)?;
        bind_modern_hd_compound_frames(
            &mut frames[main_start..],
            &actor_base,
            Some(&common_effect),
            &common_schedule,
            "main",
            &palette_dac,
        )?;
        frames[main_start].sound = self.separated_command_sound(94, 2);
        let tail_start = frames.len();
        let common_tail_len = common_tail_images.len();
        append_native_compound_frames(&mut frames, common_tail_images, common_schedule.main_delay_ticks)?;
        bind_modern_hd_compound_frames(
            &mut frames[tail_start..],
            &actor_base,
            Some(&common_effect),
            &common_schedule,
            "tail",
            &palette_dac,
        )?;
        let common_sample1 = self.separated_command_sound(94, 1);
        for index in (0..common_tail_len).step_by(2) {
            frames[tail_start + index].sound = common_sample1.clone();
        }
        let ramp_start = frames.len();
        append_native_compound_frames(&mut frames, ramp_images, 6)?;
        bind_modern_hd_compound_map_ramp(
            &mut frames[ramp_start..],
            map_before_stage[0].as_ref(),
            &ramp_pixels,
            common_schedule.palette_rgb,
        )?;
        let (mut publish_at, mut stage_end) = ([0i64; 3], [0i64; 3]);
        let mut required = vec![frames[main_start].sound.clone(), common_sample1];
        for (stage_index, schedule) in tail_schedule.iter().enumerate() {
            let effect_start = frames.len();
            append_native_compound_frames(&mut frames, std::mem::take(&mut tail_effect_images[stage_index]), 1)?;
            let sample = self.separated_command_sound(80, schedule.effect_sample);
            frames[effect_start].sound = sample.clone();
            for &raw_frame in &schedule.extra_sample_frame_indices {
                if raw_frame <= 0 || raw_frame >= schedule.effect_frames {
                    return Err(game_err!("native command35 extra sample frame unavailable"));
                }
                let extra_sample = self.separated_command_sound(80, schedule.extra_sample);
                frames[effect_start + raw_frame as usize].sound = extra_sample.clone();
                required.push(extra_sample);
            }
            bind_modern_hd_compound_map(
                &mut frames[effect_start..],
                map_before_stage[stage_index].as_ref(),
                &effect_pixels_by_stage[stage_index],
                Some(&effect_sources[stage_index]),
                &[],
                0,
                true,
                &format!("map-effect-{stage_index}"),
            )?;
            let mask_start = frames.len();
            for index in 0..schedule.mask_pairs * 2 + 1 {
                let image = mask_images[stage_index][index as usize % 2].clone();
                frames.push(NativeCompoundPresentedFrame { image, delay: 1, ..Default::default() });
            }
            frames[mask_start].sound = self.separated_command_sound(80, 1);
            bind_modern_hd_compound_map_mask_stage(
                &mut frames[mask_start..],
                map_before_stage[0].as_ref(),
                map_before_stage[stage_index].as_ref(),
                &mask_pixels_by_stage[stage_index],
                &effect_targets,
                schedule.mask_index as u8,
                &format!("map-mask-{stage_index}"),
            )?;
            publish_at[stage_index] = frames.len() as i64;
            append_native_compound_frames(&mut frames, std::mem::take(&mut digit_images[stage_index]), 1)?;
            bind_modern_hd_compound_map(
                &mut frames[publish_at[stage_index] as usize..],
                map_after_stage[stage_index].as_ref(),
                &digit_pixels_by_stage[stage_index],
                Some(&digit_sources[stage_index]),
                &[],
                0,
                true,
                &format!("map-digits-{stage_index}"),
            )?;
            stage_end[stage_index] = frames.len() as i64;
            required.push(frames[effect_start].sound.clone());
            required.push(frames[mask_start].sound.clone());
        }
        if !os_mute_or_shot(Some(self)) && required.iter().any(Vec::is_empty) {
            return Err(game_err!("native command35 required raw sample unavailable"));
        }
        bind_modern_hd_compound_scenery(
            &mut frames,
            &background,
            actor_selector,
            platform.as_ref(),
            self.modern_story_portraits.as_ref(),
        )?;
        self.stage_modern_hd_compound_map(&mut frames)?;
        if let Some(staged) = publish_hd {
            staged.publish();
        }
        bind_modern_battle_panel_frames(&panel_text, frames.iter_mut().collect());
        self.native_cmd35_presentation = Some(NativeCommand35PresentationJob {
            actor: Some(actor_index),
            plan: Some(plan),
            frames,
            publish_at,
            stage_end,
            rng_before: self.native_rng_state,
            baseline_work,
            baseline_vga,
            stage_work,
            stage_vga,
            then: Some(then),
            ..Default::default()
        });
        Ok(())
    }

    /// HD 複合畫格（`drawModernHDCompoundFrame`）先於原生畫格。
    ///
    /// Go：`native_command35_presentation.go:536`，`func (g *Game) drawNativeCommand35Presentation(screen *ebiten.Image) bool`
    pub(crate) fn present_native_command35(&mut self, mut screen: Option<&mut Picture>) -> bool {
        draw_modern_hd_compound_or_continue!(
            self,
            screen,
            native_cmd35_presentation,
            fail_native_command35_presentation
        );
        let Some(j) = self.native_cmd35_presentation.as_mut() else {
            return false;
        };
        let Some(image) = usize::try_from(j.frame).ok().and_then(|i| j.frames.get(i)).and_then(|f| f.image.clone())
        else {
            return false;
        };
        if let Some(screen) = screen {
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(2.0, 2.0);
            screen.draw_image(&image, &op);
        }
        j.drawn = true;
        true
    }
}

impl Game {
    /// Go：`native_command35_presentation.go:448`，`func (g *Game) cancelNativeCommand35Presentation()`
    pub(crate) fn cancel_native_command35_presentation(&mut self) {
        let Some(mut j) = self.native_cmd35_presentation.take() else {
            return;
        };
        let _ = battle::abort_native_compound_command35(presentation_units(&mut self.st), j.plan.as_mut());
        self.native_rng_state = j.rng_before;
        self.native_map_work = j.baseline_work;
        self.native_map_vga = j.baseline_vga;
    }

    /// Go：`native_command35_presentation.go:460`，`func (g *Game) failNativeCommand35Presentation(err error)`
    /// （`r8`，隨呼叫端 `stepNativeCommand35Presentation` 補移植）。
    pub(crate) fn fail_native_command35_presentation(&mut self, err: &GameError) {
        self.cancel_native_command35_presentation();
        self.load_err = format!("native command35 presentation: {}", err.message());
    }

    /// Go：`native_command35_presentation.go:465`，`func (g *Game) stepNativeCommand35Presentation()`
    pub(crate) fn step_native_command35_presentation(&mut self) {
        let Some(j) = self.native_cmd35_presentation.as_mut() else {
            return;
        };
        if j.holding {
            if j.hold > 0 {
                j.hold -= 1;
                return;
            }
            j.holding = false;
            if j.hold_stage < 2 {
                j.frame = j.stage_end[j.hold_stage as usize];
                j.drawn = false;
                return;
            }
            let units = presentation_units(&mut self.st);
            let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
            if let Err(err) = battle::complete_native_compound_command35(units, j.plan.as_mut()) {
                self.fail_native_command35_presentation(&err.into());
                return;
            }
            let mut j = self.native_cmd35_presentation.take().expect("Go：j 仍是同一個工作");
            let (then, result) =
                (j.then.take(), j.plan.take().expect("Go：CompleteNativeCompoundCommand35 已檢查 plan").result);
            if let Some(then) = then {
                then(self, result);
            }
            return;
        }
        if !j.drawn || j.frame < 0 || j.frame >= j.frames.len() as i64 {
            return;
        }
        j.drawn = false;
        let frame = &mut j.frames[j.frame as usize];
        if !frame.sound_played && !frame.sound.is_empty() {
            let sound = frame.sound.clone();
            self.play_raw(&sound);
            let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
            j.frames[j.frame as usize].sound_played = true;
        }
        let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
        j.repeat += 1;
        if j.repeat < j.frames[j.frame as usize].delay {
            return;
        }
        j.repeat = 0;
        let next = j.frame + 1;
        for stage in 0..3i64 {
            let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
            if next == j.publish_at[stage as usize] && j.published == stage {
                let units = presentation_units(&mut self.st);
                let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
                if let Err(err) = battle::publish_native_compound_command35_stage(units, j.plan.as_mut(), stage) {
                    self.fail_native_command35_presentation(&err.into());
                    return;
                }
                self.native_rng_state =
                    j.plan.as_ref().expect("Go：j.plan 已解參考").result.stages[stage as usize].rng_state;
                self.native_map_work = j.stage_work[stage as usize].clone();
                self.native_map_vga = j.stage_vga[stage as usize].clone();
                j.published += 1;
            }
        }
        let j = self.native_cmd35_presentation.as_mut().expect("Go：j 仍是同一個工作");
        for stage in 0..3i64 {
            if next == j.stage_end[stage as usize] {
                if j.published != stage + 1 {
                    self.fail_native_command35_presentation(&game_err!("required modifier boundary was not presented"));
                    return;
                }
                j.frame = next - 1;
                (j.holding, j.hold, j.hold_stage) = (true, native_delay_ticks(500), stage);
                return;
            }
        }
        j.frame = next;
        if j.frame >= j.frames.len() as i64 {
            self.fail_native_command35_presentation(&game_err!("command35 frame boundary unavailable"));
        }
    }
}

#[cfg(test)]
#[path = "native_command35_presentation/native_command35_presentation_test.rs"]
pub(crate) mod native_command35_presentation_test;

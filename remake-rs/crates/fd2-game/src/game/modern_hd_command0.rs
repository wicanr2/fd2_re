//! Go 來源：`remake/cmd/fd2/modern_hd_command0.go`（257 行）。
//!
//! 指令 0 的 HD 畫格綁定，也是一般指令（2、3、6、7、8、9 AI、1、5）共用的開場（前奏、施放者、脈衝）與尾段。
//! 這些來源描述已驗證的 present，不推進原生擁有者、不發布數值交易、不挑另一個亂數。

use super::*;

/// These sources describe already validated presents. They never advance the
/// native owner, publish a numeric transaction or select another random value.
///
/// Go：`modern_hd_command0.go:14`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDCommand0Frames {
    pub(crate) prelude: Vec<NativeCompoundPresentedFrame>,
    pub(crate) actor: Vec<NativeCompoundPresentedFrame>,
    pub(crate) pulse: Vec<NativeCompoundPresentedFrame>,
    pub(crate) target: Vec<NativeCompoundPresentedFrame>,
    pub(crate) tail: Vec<NativeCompoundPresentedFrame>,
}

/// Go：`modern_hd_command0.go:18`，`type modernHDCommand0Input`
///
/// Go 的欄位是值（切片與指標）；Rust 借用呼叫端已建好的來源。
#[derive(Clone, Copy)]
pub(crate) struct ModernHDCommand0Input<'a> {
    pub(crate) prelude: &'a battlepresent::NativeCommandPreludeInput<'a>,
    pub(crate) prelude_frames: &'a [battlepresent::NativeCommand24PreludeFrame],
    pub(crate) actor: &'a battlepresent::NativeCommand0ActorInput<'a>,
    pub(crate) actor_frames: &'a [battlepresent::NativeCommand0ActorFrame],
    pub(crate) actor_idle_id: i64,
    pub(crate) actor_effect_id: i64,
    pub(crate) target_idle_id: i64,
    pub(crate) effect_id: i64,
    pub(crate) effect: Option<&'a figani::Animation>,
    pub(crate) schedule: figani::NativeCommand0PresentationSchedule,
    pub(crate) bases: &'a [Vec<u8>],
    pub(crate) luts: &'a [Vec<u8>],
    pub(crate) palette: &'a ColorPalette,
    pub(crate) pulse: &'a ColorPalette,
}

/// Go：`modern_hd_command0.go:41`，`func modernHDCommandShade(base []byte, bg, tai fdother.Frame, lut []byte) ([]byte, error)`
pub(crate) fn modern_hd_command_shade(
    base: &[u8],
    bg: &fdother::Frame,
    tai: &fdother::Frame,
    lut: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let mut out = base.to_vec();
    let (mut bg, mut tai) = (bg.clone(), tai.clone());
    (bg.x, bg.y, tai.x, tai.y) = (0, 50, 164, 157);
    match lut {
        None => {
            bg.blit(&mut out, 320, -1)?;
            tai.blit(&mut out, 320, -1)?;
        }
        Some(lut) => {
            bg.blit_lut_at(&mut out, 320, 0, lut)?;
            tai.blit_lut_at(&mut out, 320, 0, lut)?;
        }
    }
    Ok(out)
}

/// Go：`modern_hd_command0.go:61`，`func bindModernHDCommandOpening(in modernHDCommand0Input) (*modernHDCommand0Frames, error)`
pub(crate) fn bind_modern_hd_command_opening(input: &ModernHDCommand0Input<'_>) -> Result<ModernHDCommand0Frames> {
    let (prelude, actor) = (input.prelude, input.actor);
    let usable = |animation: Option<&figani::Animation>| animation.is_some_and(|a| !a.frames.is_empty());
    if prelude.mode != 0
        || input.prelude_frames.len() != 9
        || prelude.platform.is_none()
        || prelude.base.len() != 64000
        || actor.base_before.len() != 64000
        || actor.base_after.len() != 64000
        || !usable(actor.actor_effect)
        || !usable(actor.first_target_idle)
        || input.actor_frames.is_empty()
        || actor.lut.len() != 256
        || input.palette.len() != 256
        || input.pulse.len() != 256
    {
        return Err(game_err!("modern HD command0: sources unavailable"));
    }
    let (actor_effect, first_target_idle) =
        (actor.actor_effect.expect("上面檢查過"), actor.first_target_idle.expect("上面檢查過"));
    let mut frames = ModernHDCommand0Frames::default();
    let mut platform = prelude.platform.expect("上面檢查過").clone();
    (platform.x, platform.y) = (164, 157);
    let platform_layer = ModernHDBattleSource {
        resource: -1,
        fill: -1,
        frame: figani::Frame {
            x: platform.x,
            y: platform.y,
            width: platform.width,
            height: platform.height,
            pixels: platform.indexed.clone(),
            mask: platform.mask.clone(),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut prelude_base = prelude.base.to_vec();
    if prelude.raw_side == 0 {
        platform.blit(&mut prelude_base, 320, -1)?;
    }
    for (index, original) in input.prelude_frames.iter().enumerate() {
        if original.stage != 8 - index as i64 {
            return Err(game_err!("modern HD command0: prelude stage differs"));
        }
        let palette = color_palette_from_nrgba(&fdother::parse_vga_palette(&original.dac)?);
        let mut a = ModernHDBattleSource {
            frame: prelude.actor_idle.clone(),
            resource: input.actor_idle_id,
            fill: -1,
            dx: -original.stage * 10,
            ..Default::default()
        };
        let b = ModernHDBattleSource {
            frame: prelude.first_target_idle.clone(),
            resource: input.target_idle_id,
            fill: -1,
            ..Default::default()
        };
        let layers = if prelude.raw_side != 0 {
            let mut p = platform_layer.clone();
            p.dx = original.stage * 10;
            a.dx = original.stage * 10;
            vec![b, p, a]
        } else {
            vec![a, b]
        };
        let mut f = modern_hd_command_frame(&prelude_base, layers, &palette, "prelude");
        f.hd_subtract = (original.stage * 6) as f32 / 63.0;
        frames.prelude.push(f);
    }
    let after = modern_hd_command_shade(actor.base_after, &actor.background, &actor.platform, Some(actor.lut))?;
    let mut published = false;
    for present in input.actor_frames {
        if present.effect_frame < 0
            || present.effect_frame >= actor_effect.frames.len() as i64
            || present.target_idle_frame < 0
            || present.target_idle_frame >= first_target_idle.frames.len() as i64
        {
            return Err(game_err!("modern HD command0: actor source index differs"));
        }
        published = published || present.publish_mp;
        let base = if published { after.as_slice() } else { actor.base_before };
        let a = {
            let mut source = modern_hd_command_figure(actor_effect, input.actor_effect_id, present.effect_frame);
            source.index = present.effect_frame;
            source
        };
        let b = modern_hd_command_figure(first_target_idle, input.target_idle_id, present.target_idle_frame);
        let layers = if actor.raw_side == 0 { vec![b, a] } else { vec![a, b] };
        frames.actor.push(modern_hd_command_frame(base, layers.clone(), input.palette, "actor"));
        frames.pulse.push(modern_hd_command_frame(base, layers, input.pulse, "actor-pulse"));
    }
    Ok(frames)
}

/// Go：`modern_hd_command0.go:127`，`func bindModernHDCommand0(in modernHDCommand0Input) (*modernHDCommand0Frames, error)`
pub(crate) fn bind_modern_hd_command0(input: &ModernHDCommand0Input<'_>) -> Result<ModernHDCommand0Frames> {
    if input.bases.len() != 8 || input.luts.len() <= 14 {
        return Err(game_err!("modern HD command0: target bases unavailable"));
    }
    let want = figani::build_native_command0_presentation_schedule(input.prelude.raw_side, input.effect)
        .map_err(|_| game_err!("modern HD command0: target schedule differs"))?;
    if want != input.schedule {
        return Err(game_err!("modern HD command0: target schedule differs"));
    }
    if input.bases.iter().any(|base| base.len() != 64000) {
        return Err(game_err!("modern HD command0: base unavailable"));
    }
    let mut frames = bind_modern_hd_command_opening(input)?;
    let effect = input.effect.expect("排程核對過");
    let first_target_idle = input.actor.first_target_idle.expect("開場核對過");
    let (mut target_index, mut repeat, mut stage) = (0usize, 0i64, 0usize);
    for step in 0..input.schedule.frames {
        let mut layers: Vec<ModernHDBattleSource> = Vec::new();
        let append_effects = |layers: &mut Vec<ModernHDBattleSource>, flag: u8| {
            for (layer, &which) in input.schedule.layer_flags.iter().enumerate() {
                if which != flag {
                    continue;
                }
                let (index, ok) = figani::native_command0_effect_frame(step, layer as i64);
                if ok {
                    layers.push(ModernHDBattleSource {
                        archive: "FDOTHER.DAT".to_string(),
                        resource: input.effect_id,
                        index,
                        frame: effect.frames[index as usize].clone(),
                        fill: -1,
                        dx: input.schedule.side_x_shift + input.schedule.x_offsets[layer],
                        dy: input.schedule.y_offsets[layer],
                        ..Default::default()
                    });
                }
            }
        };
        append_effects(&mut layers, 1);
        layers.push(modern_hd_command_figure(first_target_idle, input.target_idle_id, target_index as i64));
        append_effects(&mut layers, 0);
        let base = input.bases.get(stage).ok_or_else(|| game_err!("modern HD command0: base unavailable"))?;
        frames.target.push(modern_hd_command_frame(base, layers, input.palette, "target"));
        if (0..7).any(|layer| figani::native_command0_impact(step, layer)) {
            stage += 1;
        }
        repeat += 1;
        if repeat >= first_target_idle.frames[target_index].delay {
            repeat = 0;
            target_index = (target_index + 1) % first_target_idle.frames.len();
        }
    }
    if stage as i64 != figani::NATIVE_COMMAND0_DAMAGE_STAGES {
        return Err(game_err!("modern HD command0: impact stages differ"));
    }
    frames.tail = bind_modern_hd_command_tail(
        &input.bases[7],
        &input.actor.background,
        &input.actor.platform,
        input.luts,
        input.actor.actor_effect,
        input.actor_effect_id,
        input.actor.first_target_idle,
        input.target_idle_id,
        target_index as i64,
        repeat,
        input.palette,
    )?;
    Ok(frames)
}

/// Go：`modern_hd_command0.go:177`，`func bindModernHDCommandTail(base []byte, bg, tai fdother.Frame, luts [][]byte, actor *figani.Animation, actorID int, target *figani.Animation, targetID, targetIndex, repeat int, palette color.Palette) ([]nativeCompoundPresentedFrame, error)`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_command_tail(
    base: &[u8],
    bg: &fdother::Frame,
    tai: &fdother::Frame,
    luts: &[Vec<u8>],
    actor: Option<&figani::Animation>,
    actor_id: i64,
    target: Option<&figani::Animation>,
    target_id: i64,
    mut target_index: i64,
    mut repeat: i64,
    palette: &ColorPalette,
) -> Result<Vec<NativeCompoundPresentedFrame>> {
    let (Some(actor), Some(target)) = (actor, target) else {
        return Err(game_err!("modern HD command tail: sources unavailable"));
    };
    if base.len() != 64000
        || luts.len() <= 14
        || actor.frames.is_empty()
        || target_index < 0
        || target_index >= target.frames.len() as i64
        || palette.len() != 256
    {
        return Err(game_err!("modern HD command tail: sources unavailable"));
    }
    let mut frames = Vec::new();
    for pass in 0..4usize {
        let lut = (pass < 3).then(|| luts[12 + pass].as_slice());
        let shaded = modern_hd_command_shade(base, bg, tai, lut)?;
        let layers = vec![
            modern_hd_command_figure(actor, actor_id, 0),
            modern_hd_command_figure(target, target_id, target_index),
        ];
        frames.push(modern_hd_command_frame(&shaded, layers, palette, "tail"));
        let delay = target.frames[target_index as usize].delay;
        if delay <= 0 {
            return Err(game_err!("modern HD command tail: idle delay unavailable"));
        }
        repeat += 1;
        if repeat >= delay {
            repeat = 0;
            target_index = (target_index + 1) % target.frames.len() as i64;
        }
    }
    Ok(frames)
}

impl ModernHDCommandBank for ModernHDCommand0Frames {
    fn group(&self, group: ModernHDGroup) -> Option<&Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &self.prelude,
            ModernHDGroup::Actor => &self.actor,
            ModernHDGroup::Pulse => &self.pulse,
            ModernHDGroup::Handler => &self.target,
            ModernHDGroup::Tail => &self.tail,
        })
    }

    fn group_mut(&mut self, group: ModernHDGroup) -> Option<&mut Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &mut self.prelude,
            ModernHDGroup::Actor => &mut self.actor,
            ModernHDGroup::Pulse => &mut self.pulse,
            ModernHDGroup::Handler => &mut self.target,
            ModernHDGroup::Tail => &mut self.tail,
        })
    }

    fn source_frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        [&self.prelude, &self.actor, &self.pulse, &self.target, &self.tail].into_iter().flatten().collect()
    }

    fn source_frames_mut(&mut self) -> Vec<&mut NativeCompoundPresentedFrame> {
        [&mut self.prelude, &mut self.actor, &mut self.pulse, &mut self.target, &mut self.tail]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl ModernHDFrameJob for NativeCommand0PresentationJob {
    type Bank = ModernHDCommand0Frames;

    fn hd_bank_mut(&mut self) -> Option<&mut Self::Bank> {
        self.hd.as_mut()
    }

    fn hd_bank(&self) -> Option<&Self::Bank> {
        self.hd.as_ref()
    }

    /// Go：`modern_hd_command0.go:235`，`func (j *nativeCommand0PresentationJob) modernFrame() *nativeCompoundPresentedFrame`
    ///
    /// 沒有畫格庫、階段未知或序號為負時回 `None`；序號越界由 [`Game::draw_modern_hd_job_frame`] 取不到畫格時回 `None`。
    fn modern_frame_slot(&self) -> Option<(ModernHDGroup, usize)> {
        self.hd.as_ref()?;
        let index = usize::try_from(self.frame).ok()?;
        let group = match self.phase {
            NATIVE_COMMAND0_PRELUDE => ModernHDGroup::Prelude,
            NATIVE_COMMAND0_ACTOR => {
                if self.actor_specs.get(index).is_some_and(|spec| spec.pulse) && !self.pulse_black {
                    ModernHDGroup::Pulse
                } else {
                    ModernHDGroup::Actor
                }
            }
            NATIVE_COMMAND0_TARGET => ModernHDGroup::Handler,
            NATIVE_COMMAND0_TAIL => ModernHDGroup::Tail,
            _ => return None,
        };
        Some((group, index))
    }
}

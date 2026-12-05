//! Go 來源：`remake/cmd/fd2/modern_hd_command1.go`（99 行）。
//!
//! 指令 1 的 HD 畫格綁定：綁已組好的來源，不跑規則也不挑亂數。

use super::*;

/// Binds the already composed command1 sources, without running rules or RNG.
///
/// Go：`modern_hd_command1.go:12`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDCommand1Frames {
    pub(crate) opening: Option<ModernHDCommand0Frames>,
    pub(crate) targets: Vec<NativeCompoundPresentedFrame>,
    pub(crate) tail: Vec<NativeCompoundPresentedFrame>,
}

/// Go：`modern_hd_command1.go:17`，`func bindModernHDCommand1Sources(sources []battlepresent.NativeCommand1FrameSources, actor *figani.Animation, actorID int, targets []*figani.Animation, targetIDs []int, effect *figani.Animation, effectID int, palette color.Palette, phase string) ([]nativeCompoundPresentedFrame, error)`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_command1_sources(
    sources: &[battlepresent::NativeCommand1FrameSources],
    actor: Option<&figani::Animation>,
    actor_id: i64,
    targets: &[&figani::Animation],
    target_ids: &[i64],
    effect: Option<&figani::Animation>,
    effect_id: i64,
    palette: &ColorPalette,
    phase: &str,
) -> Result<Vec<NativeCompoundPresentedFrame>> {
    let (Some(actor), Some(effect)) = (actor.filter(|a| !a.frames.is_empty()), effect) else {
        return Err(game_err!("modern HD command1: source inputs unavailable"));
    };
    if targets.is_empty() || targets.len() != target_ids.len() || palette.len() != 256 {
        return Err(game_err!("modern HD command1: source inputs unavailable"));
    }
    let mut out = Vec::with_capacity(sources.len());
    for s in sources {
        let target_index = usize::from(s.next_target);
        let target_animation = targets.get(target_index);
        if s.base.len() != 64000
            || s.actor_frame < -1
            || s.actor_frame >= actor.frames.len() as i64
            || target_animation.is_none_or(|t| s.target_frame < 0 || s.target_frame >= t.frames.len() as i64)
        {
            return Err(game_err!("modern HD command1: source index differs"));
        }
        let target_animation = target_animation.expect("上面檢查過");
        let mut layers: Vec<ModernHDBattleSource> = Vec::new();
        if s.actor_frame >= 0 {
            layers.push(modern_hd_command_figure(actor, actor_id, s.actor_frame));
        }
        let append_effects = |layers: &mut Vec<ModernHDBattleSource>,
                              effects: &[battlepresent::NativeCommand1EffectLayer]| {
            for e in effects {
                if e.frame < 0 || e.frame >= effect.frames.len() as i64 {
                    return Err(game_err!("modern HD command1: effect index differs"));
                }
                layers.push(ModernHDBattleSource {
                    archive: "FDOTHER.DAT".to_string(),
                    resource: effect_id,
                    index: e.frame,
                    frame: effect.frames[e.frame as usize].clone(),
                    dx: e.x,
                    dy: e.y,
                    fill: -1,
                    ..Default::default()
                });
            }
            Ok(())
        };
        append_effects(&mut layers, &s.before_target)?;
        let mut target = modern_hd_command_figure(target_animation, target_ids[target_index], s.target_frame);
        target.dx = s.target_offset_x;
        layers.push(target);
        append_effects(&mut layers, &s.after_target)?;
        out.push(modern_hd_command_frame(&s.base, layers, palette, phase));
    }
    Ok(out)
}

impl ModernHDCommandBank for ModernHDCommand1Frames {
    fn group(&self, group: ModernHDGroup) -> Option<&Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &self.opening.as_ref()?.prelude,
            ModernHDGroup::Actor => &self.opening.as_ref()?.actor,
            ModernHDGroup::Pulse => &self.opening.as_ref()?.pulse,
            ModernHDGroup::Handler => &self.targets,
            ModernHDGroup::Tail => &self.tail,
        })
    }

    fn group_mut(&mut self, group: ModernHDGroup) -> Option<&mut Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &mut self.opening.as_mut()?.prelude,
            ModernHDGroup::Actor => &mut self.opening.as_mut()?.actor,
            ModernHDGroup::Pulse => &mut self.opening.as_mut()?.pulse,
            ModernHDGroup::Handler => &mut self.targets,
            ModernHDGroup::Tail => &mut self.tail,
        })
    }

    /// Go：`modern_hd_command1.go:62`，`func (f *modernHDCommand1Frames) sourceFrames() []nativeCompoundPresentedFrame`
    fn source_frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        let Some(opening) = &self.opening else {
            return Vec::new();
        };
        [&opening.prelude, &opening.actor, &opening.pulse, &self.targets, &self.tail].into_iter().flatten().collect()
    }

    fn source_frames_mut(&mut self) -> Vec<&mut NativeCompoundPresentedFrame> {
        let Some(opening) = &mut self.opening else {
            return Vec::new();
        };
        [&mut opening.prelude, &mut opening.actor, &mut opening.pulse, &mut self.targets, &mut self.tail]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl ModernHDFrameJob for NativeCommand1PresentationJob {
    type Bank = ModernHDCommand1Frames;

    fn hd_bank_mut(&mut self) -> Option<&mut Self::Bank> {
        self.hd.as_mut()
    }

    fn hd_bank(&self) -> Option<&Self::Bank> {
        self.hd.as_ref()
    }

    /// Go：`modern_hd_command1.go:77`，`func (j *nativeCommand1PresentationJob) modernFrame() *nativeCompoundPresentedFrame`
    fn modern_frame_slot(&self) -> Option<(ModernHDGroup, usize)> {
        self.hd.as_ref()?.opening.as_ref()?;
        let index = usize::try_from(self.frame).ok()?;
        let group = match self.phase {
            NATIVE_COMMAND1_PRELUDE => ModernHDGroup::Prelude,
            NATIVE_COMMAND1_ACTOR => {
                if self.actor_specs.get(index).is_some_and(|spec| spec.pulse) && !self.pulse_black {
                    ModernHDGroup::Pulse
                } else {
                    ModernHDGroup::Actor
                }
            }
            NATIVE_COMMAND1_TARGETS => ModernHDGroup::Handler,
            NATIVE_COMMAND1_TAIL => ModernHDGroup::Tail,
            _ => return None,
        };
        Some((group, index))
    }
}

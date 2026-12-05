//! Go 來源：`remake/cmd/fd2/modern_hd_command5.go`（89 行）。
//!
//! 指令 4／5 的 HD 畫格綁定：只綁既有 producer 消費的來源；發布、亂數、音效與 Draw 確認仍歸原本的擁有者。

use super::*;

/// Only binds the source inputs consumed by the existing command4/5 producer.
/// Publication, RNG, sounds and Draw acknowledgments remain with its owner.
///
/// Go：`modern_hd_command5.go:14`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDCommand5Frames {
    pub(crate) opening: Option<ModernHDCommand0Frames>,
    pub(crate) handler: Vec<NativeCompoundPresentedFrame>,
    pub(crate) tail: Vec<NativeCompoundPresentedFrame>,
}

/// Go：`modern_hd_command5.go:19`，`func bindModernHDCommand5Handler(frames []battlepresent.NativeCommand5RenderedFrame, actor *figani.Animation, actorID int, targets []*figani.Animation, targetIDs []int, effect *figani.Animation, effectID int, palette color.Palette) ([]nativeCompoundPresentedFrame, error)`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_command5_handler(
    frames: &[battlepresent::NativeCommand5RenderedFrame],
    actor: Option<&figani::Animation>,
    actor_id: i64,
    targets: &[&figani::Animation],
    target_ids: &[i64],
    effect: Option<&figani::Animation>,
    effect_id: i64,
    palette: &ColorPalette,
) -> Result<Vec<NativeCompoundPresentedFrame>> {
    let (Some(actor), Some(effect)) = (actor.filter(|a| !a.frames.is_empty()), effect) else {
        return Err(game_err!("modern HD command5: source inputs unavailable"));
    };
    if targets.is_empty() || target_ids.len() != targets.len() || palette.len() != 256 {
        return Err(game_err!("modern HD command5: source inputs unavailable"));
    }
    let mut out = Vec::with_capacity(frames.len());
    for rendered in frames {
        let s = &rendered.sources;
        let target_animation = usize::try_from(s.target_index).ok().and_then(|index| targets.get(index));
        if s.base.len() != 64000
            || s.actor_frame < -1
            || s.actor_frame >= actor.frames.len() as i64
            || target_animation.is_none_or(|t| s.target_frame < 0 || s.target_frame >= t.frames.len() as i64)
            || s.phase.is_empty()
        {
            return Err(game_err!("modern HD command5: source index differs"));
        }
        let target_animation = target_animation.expect("上面檢查過");
        let mut layers: Vec<ModernHDBattleSource> = Vec::new();
        if s.actor_frame >= 0 {
            layers.push(modern_hd_command_figure(actor, actor_id, s.actor_frame));
        }
        let mut target =
            modern_hd_command_figure(target_animation, target_ids[s.target_index as usize], s.target_frame);
        target.dx = s.target_offset_x;
        layers.push(target);
        for layer in &s.layers {
            if layer.frame < 0 || layer.frame >= effect.frames.len() as i64 {
                return Err(game_err!("modern HD command5: effect index differs"));
            }
            layers.push(ModernHDBattleSource {
                archive: "FDOTHER.DAT".to_string(),
                resource: effect_id,
                index: layer.frame,
                frame: effect.frames[layer.frame as usize].clone(),
                dx: layer.x,
                fill: -1,
                ..Default::default()
            });
        }
        out.push(modern_hd_command_frame(&s.base, layers, palette, &s.phase));
    }
    Ok(out)
}

impl ModernHDCommandBank for ModernHDCommand5Frames {
    fn group(&self, group: ModernHDGroup) -> Option<&Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &self.opening.as_ref()?.prelude,
            ModernHDGroup::Actor => &self.opening.as_ref()?.actor,
            ModernHDGroup::Pulse => &self.opening.as_ref()?.pulse,
            ModernHDGroup::Handler => &self.handler,
            ModernHDGroup::Tail => &self.tail,
        })
    }

    fn group_mut(&mut self, group: ModernHDGroup) -> Option<&mut Vec<NativeCompoundPresentedFrame>> {
        Some(match group {
            ModernHDGroup::Prelude => &mut self.opening.as_mut()?.prelude,
            ModernHDGroup::Actor => &mut self.opening.as_mut()?.actor,
            ModernHDGroup::Pulse => &mut self.opening.as_mut()?.pulse,
            ModernHDGroup::Handler => &mut self.handler,
            ModernHDGroup::Tail => &mut self.tail,
        })
    }

    /// Go：`modern_hd_command5.go:52`，`func (f *modernHDCommand5Frames) sourceFrames() []nativeCompoundPresentedFrame`
    fn source_frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        let Some(opening) = &self.opening else {
            return Vec::new();
        };
        [&opening.prelude, &opening.actor, &opening.pulse, &self.handler, &self.tail].into_iter().flatten().collect()
    }

    fn source_frames_mut(&mut self) -> Vec<&mut NativeCompoundPresentedFrame> {
        let Some(opening) = &mut self.opening else {
            return Vec::new();
        };
        [&mut opening.prelude, &mut opening.actor, &mut opening.pulse, &mut self.handler, &mut self.tail]
            .into_iter()
            .flatten()
            .collect()
    }
}

impl ModernHDFrameJob for NativeCommand5PresentationJob {
    type Bank = ModernHDCommand5Frames;

    fn hd_bank_mut(&mut self) -> Option<&mut Self::Bank> {
        self.hd.as_mut()
    }

    fn hd_bank(&self) -> Option<&Self::Bank> {
        self.hd.as_ref()
    }

    /// Go：`modern_hd_command5.go:67`，`func (j *nativeCommand5PresentationJob) modernFrame() *nativeCompoundPresentedFrame`
    fn modern_frame_slot(&self) -> Option<(ModernHDGroup, usize)> {
        self.hd.as_ref()?.opening.as_ref()?;
        let index = usize::try_from(self.frame).ok()?;
        let group = match self.phase {
            NATIVE_COMMAND5_COMMON_PRELUDE => ModernHDGroup::Prelude,
            NATIVE_COMMAND5_ACTOR => {
                if self.actor_specs.get(index).is_some_and(|spec| spec.pulse) && !self.pulse_black {
                    ModernHDGroup::Pulse
                } else {
                    ModernHDGroup::Actor
                }
            }
            NATIVE_COMMAND5_HANDLER => ModernHDGroup::Handler,
            NATIVE_COMMAND5_COMMON_TAIL => ModernHDGroup::Tail,
            _ => return None,
        };
        Some((group, index))
    }
}

//! Go 來源：`remake/cmd/fd2/modern_hd_ordinary.go`（228 行）。
//!
//! 一般指令演出（2、3、6、7、8、9 AI）的 HD 畫格綁定：把 `battlepresent` 組畫格時用過的來源（底圖、施放者畫格、守方畫格、
//! FDOTHER 效果層）原樣綁成 `modernHDBattleSources`，不擁有戰鬥數值或時序。前奏、施放者與尾段與指令 0 共用
//! （`modern_hd_command0.rs`），背景與台座的 HD 圖源由 `modern_hd_ordinary_scenery.rs` 在演出建立時補上。

use super::*;

/// 只消費既有 producer 的實際來源，不擁有戰鬥數值或時序。
///
/// Go：`modern_hd_ordinary.go:12`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDOrdinaryFrames {
    pub(crate) opening: Option<ModernHDCommand0Frames>,
    pub(crate) handler: Vec<NativeCompoundPresentedFrame>,
    pub(crate) tail: Vec<NativeCompoundPresentedFrame>,
}

/// Go：`modern_hd_ordinary.go:18`，`func bindModernHDOrdinarySources(sources []battlepresent.NativeCommandSources, actor *figani.Animation, actorID int, targets []*figani.Animation, targetIDs []int, effect *figani.Animation, effectID int, palette color.Palette) ([]nativeCompoundPresentedFrame, error)`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_ordinary_sources(
    sources: &[battlepresent::NativeCommandSources],
    actor: Option<&figani::Animation>,
    actor_id: i64,
    targets: &[&figani::Animation],
    target_ids: &[i64],
    effect: Option<&figani::Animation>,
    effect_id: i64,
    palette: &ColorPalette,
) -> Result<Vec<NativeCompoundPresentedFrame>> {
    let (Some(actor), Some(effect)) = (actor.filter(|a| !a.frames.is_empty()), effect) else {
        return Err(game_err!("modern HD ordinary: source inputs unavailable"));
    };
    if targets.is_empty() || targets.len() != target_ids.len() || palette.len() != 256 {
        return Err(game_err!("modern HD ordinary: source inputs unavailable"));
    }
    let mut out = Vec::with_capacity(sources.len());
    for s in sources {
        let target_animation = usize::try_from(s.target_index).ok().and_then(|index| targets.get(index));
        if s.base.len() != 64000
            || s.phase.is_empty()
            || s.actor_frame < -1
            || s.actor_frame >= actor.frames.len() as i64
            || target_animation.is_none_or(|t| s.target_frame < 0 || s.target_frame >= t.frames.len() as i64)
        {
            return Err(game_err!("modern HD ordinary: source index differs"));
        }
        let target_animation = target_animation.expect("上面檢查過");
        if (s.omit_target && (s.target_before_effects || s.packed_target_shader != 0))
            || !valid_modern_hd_packed_shader(s.packed_target_shader)
        {
            return Err(game_err!("modern HD ordinary: target control differs"));
        }
        let mut layers: Vec<ModernHDBattleSource> = Vec::new();
        let mut target =
            modern_hd_command_figure(target_animation, target_ids[s.target_index as usize], s.target_frame);
        (target.dx, target.dy) = (s.target_offset_x, s.target_offset_y);
        let target = modern_hd_packed_target_source(target, s.packed_target_shader)?;
        let append_effects = |layers: &mut Vec<ModernHDBattleSource>,
                              effects: &[battlepresent::NativeCommandEffectSource]| {
            for e in effects {
                if e.frame < 0 || e.frame >= effect.frames.len() as i64 {
                    return Err(game_err!("modern HD ordinary: effect index differs"));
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
        if s.target_before_effects {
            layers.push(target.clone());
        }
        append_effects(&mut layers, &s.before)?;
        if s.actor_frame >= 0 {
            let mut actor_layer = modern_hd_command_figure(actor, actor_id, s.actor_frame);
            actor_layer.dx = s.actor_offset_x;
            layers.push(actor_layer);
        }
        if !s.target_before_effects && !s.omit_target {
            layers.push(target);
        }
        append_effects(&mut layers, &s.after)?;
        out.push(modern_hd_command_frame(&s.base, layers, palette, &s.phase));
    }
    Ok(out)
}

impl ModernHDCommandBank for ModernHDOrdinaryFrames {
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

    /// Go：`modern_hd_ordinary.go:215`，`func (f *modernHDOrdinaryFrames) sourceFrames() []nativeCompoundPresentedFrame`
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

/// 一般指令工作的 `modernFrame()`：前奏、施放者（脈衝旗標選 `actor` 或 `pulse`）、處理器與尾段各取自己的群組。
/// `$handler` 是處理器階段（指令 2 叫 `targets`），`$tail` 是尾段階段；指令 6 沒有尾段，省略。
///
/// Go：`modern_hd_ordinary.go:76`，`func (j *nativeCommand9AIPresentationJob) modernFrame()` 等六個
macro_rules! ordinary_frame_job {
    ($job:ty, $prelude:expr, $actor:expr, $handler:expr $(, $tail:expr)?) => {
        impl ModernHDFrameJob for $job {
            type Bank = ModernHDOrdinaryFrames;

            fn hd_bank_mut(&mut self) -> Option<&mut Self::Bank> {
                self.hd.as_mut()
            }

            fn hd_bank(&self) -> Option<&Self::Bank> {
                self.hd.as_ref()
            }

            fn modern_frame_slot(&self) -> Option<(ModernHDGroup, usize)> {
                // Go：`j == nil || j.hd == nil || j.hd.opening == nil` 回 nil。
                self.hd.as_ref()?.opening.as_ref()?;
                let index = usize::try_from(self.frame).ok()?;
                let group = if self.phase == $prelude {
                    ModernHDGroup::Prelude
                } else if self.phase == $actor {
                    if self.actor_specs.get(index).is_some_and(|spec| spec.pulse) && !self.pulse_black {
                        ModernHDGroup::Pulse
                    } else {
                        ModernHDGroup::Actor
                    }
                } else if self.phase == $handler {
                    ModernHDGroup::Handler
                } $(else if self.phase == $tail {
                    ModernHDGroup::Tail
                })? else {
                    return None;
                };
                Some((group, index))
            }
        }
    };
}

ordinary_frame_job!(
    NativeCommand2PresentationJob,
    NATIVE_COMMAND2_PRELUDE,
    NATIVE_COMMAND2_ACTOR,
    NATIVE_COMMAND2_TARGETS,
    NATIVE_COMMAND2_TAIL
);
ordinary_frame_job!(
    NativeCommand3PresentationJob,
    NATIVE_COMMAND3_COMMON_PRELUDE,
    NATIVE_COMMAND3_ACTOR,
    NATIVE_COMMAND3_HANDLER,
    NATIVE_COMMAND3_COMMON_TAIL
);
ordinary_frame_job!(
    NativeCommand6PresentationJob,
    NATIVE_COMMAND6_COMMON_PRELUDE,
    NATIVE_COMMAND6_ACTOR,
    NATIVE_COMMAND6_HANDLER
);
ordinary_frame_job!(
    NativeCommand7PresentationJob,
    NATIVE_COMMAND7_COMMON_PRELUDE,
    NATIVE_COMMAND7_ACTOR,
    NATIVE_COMMAND7_HANDLER,
    NATIVE_COMMAND7_COMMON_TAIL
);
ordinary_frame_job!(
    NativeCommand8PresentationJob,
    NATIVE_COMMAND8_COMMON_PRELUDE,
    NATIVE_COMMAND8_ACTOR,
    NATIVE_COMMAND8_HANDLER,
    NATIVE_COMMAND8_COMMON_TAIL
);
ordinary_frame_job!(
    NativeCommand9AIPresentationJob,
    NATIVE_COMMAND9_AI_COMMON_PRELUDE,
    NATIVE_COMMAND9_AI_ACTOR,
    NATIVE_COMMAND9_AI_HANDLER,
    NATIVE_COMMAND9_AI_COMMON_TAIL
);

#[cfg(test)]
#[path = "modern_hd_ordinary_test.rs"]
mod tests;

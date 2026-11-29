//! Go 來源：`remake/cmd/fd2/modern_hd_flame_embers.go`（76 行）。
//!
//! 指令 29（火焰）的 HD 火星：從主題登錄的 FIGANI 104 第 14 格裁出一顆火星，做成 22 個依時間漂浮、淡出的粒子層。

use super::*;

pub(crate) const MODERN_HD_FLAME_EMBER_SOURCE_SHA: &str =
    "8a7d7237c90f3564ec277142c4e65a1639bde1336bea70172fedef2de67054f8";
const MODERN_HD_FLAME_EMBER_KEY: &str =
    "flame-ember/8a7d7237c90f3564ec277142c4e65a1639bde1336bea70172fedef2de67054f8/212,30,226,46/20x24-nearest";

/// 只有呈現狀態；讀取原有 repeat，不持有或推進另一份時鐘。
///
/// Go：`modern_hd_flame_embers.go:16`，`type modernHDFlameEmberState`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDFlameEmberState {
    pub(crate) tick: i64,
}

/// Go：`modern_hd_flame_embers.go:20`，`func modernHDFlameEmberTick(j *nativeCommand29PresentationJob) (int, bool)`
pub(crate) fn modern_hd_flame_ember_tick(j: &NativeCommand29PresentationJob) -> Option<i64> {
    let (plan, hd) = (j.plan.as_ref()?, j.hd.as_ref()?);
    let delays = &j.schedule.frame_delays;
    if plan.command_id != 29
        || hd.effect_id != 104
        || j.prelude_frame < j.prelude_frames.len() as i64
        || j.transition_frame >= 0
        || !(14..=16).contains(&j.frame)
        || j.schedule.target_start != 11
        || j.schedule.target_impact_frame != 14
        || delays.len() != 18
        || j.repeat < 0
        || j.repeat >= delays[j.frame as usize]
    {
        return None;
    }
    let mut tick = j.repeat;
    for i in j.schedule.target_start..j.frame {
        tick += delays[i as usize];
    }
    Some(tick)
}

/// Go：`modern_hd_flame_embers.go:34`，`func modernHDFlameEmberLayers(set *modernStoryPortraitSet, state *modernHDFlameEmberState) ([]modernHDBattleLayer, error)`
pub(crate) fn modern_hd_flame_ember_layers(
    set: Option<&ModernStoryPortraitSet>,
    state: Option<&ModernHDFlameEmberState>,
) -> Result<Vec<ModernHDBattleLayer>> {
    let (Some(set), Some(state)) = (set, state) else {
        return Ok(Vec::new());
    };
    if !(6..=17).contains(&state.tick) {
        return Err(game_err!("modern HD flame embers: invalid native cursor"));
    }
    // 舊主題及其他已登錄美術保持原狀，不從未知構圖猜裁切。
    let Some(entry) = set
        .battle_animation(104)
        .filter(|entry| entry.hashes.get(14).is_some_and(|h| h == MODERN_HD_FLAME_EMBER_SOURCE_SHA))
    else {
        return Ok(Vec::new());
    };
    let picture = modern_battle_hd_frame(&set.battle_animations, 104, 14)?
        .ok_or_else(|| game_err!("modern HD battle: frame was not preflighted"))?;
    if (picture.width, picture.height) != (830, 857) {
        return Err(game_err!("modern HD flame embers: verified source geometry changed"));
    }
    let sprite = {
        let mut slot =
            entry.flame_ember_sprite.lock().map_err(|_| game_err!("modern HD flame embers: cache poisoned"))?;
        match slot.as_ref() {
            Some(sprite) => sprite.clone(),
            None => {
                // 先做一次明示最近鄰取樣；每格不再重取樣小火星。裁切是 (212,30)-(226,46)。
                let (cw, ch) = (14, 16);
                let mut out = Picture::new_image(20, 24);
                for y in 0..24i64 {
                    for x in 0..20i64 {
                        let (sx, sy) = ((2 * x + 1) * cw / 40, (2 * y + 1) * ch / 48);
                        let from = (((30 + sy) * picture.width + 212 + sx) * 4) as usize;
                        let to = ((y * 20 + x) * 4) as usize;
                        out.pixels_mut()[to..to + 4].copy_from_slice(&picture.read_pixels()[from..from + 4]);
                    }
                }
                let sprite = Arc::new(out);
                *slot = Some(sprite.clone());
                sprite
            }
        }
    };
    Ok((0..22i64)
        .map(|i| {
            let age = ((state.tick + i * 13) % 54) as f64 / 54.0;
            let x = (32.0 + ((i * 73) % 760) as f64 + fd2_formats::go_math::sin(age * 4.0 + i as f64) * 14.0).round()
                as i64;
            let y = (886.0 - age * (660 + (i % 3) * 60) as f64).round() as i64;
            ModernHDBattleLayer {
                hd: Some(sprite.clone()),
                hd_key: MODERN_HD_FLAME_EMBER_KEY.to_string(),
                rect: rect(x, y, x + 20, y + 24),
                fill: -1,
                opacity: Some((1.0 - age) as f32),
                ..Default::default()
            }
        })
        .collect())
}

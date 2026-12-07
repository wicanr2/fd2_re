//! 移植自 Go `native_ai_item_damage_tail.go`。

use super::native_flow_error::{NativeFlowError, NativeFlowResult};

pub const NATIVE_AI_ITEM_DAMAGE_EFFECT_RESOURCE: i64 = 6;
pub const NATIVE_AI_ITEM_DAMAGE_EFFECT_START: i64 = 0x31;
pub const NATIVE_AI_ITEM_DAMAGE_EFFECT_FRAMES: i64 = 8;
pub const NATIVE_AI_ITEM_DAMAGE_EFFECT_SAMPLE: i64 = 6;
pub const NATIVE_AI_ITEM_DAMAGE_BLEND_FRAMES: usize = 10;
pub const NATIVE_AI_ITEM_DAMAGE_RAW_BASE: i64 = 0x20;
pub const NATIVE_AI_ITEM_DAMAGE_DIGIT_RESOURCE: i64 = 5;
pub const NATIVE_AI_ITEM_DAMAGE_DIGIT_BIAS: i64 = 0x5e;
pub const NATIVE_AI_ITEM_DAMAGE_DIGIT_FRAMES: i64 = 22;
pub const NATIVE_AI_ITEM_DAMAGE_DIGIT_HOLD_MS: i64 = 500;

/// type 20/24 的 `0x1c4cc -> 0x1cd17 -> 0x1e0db/0x1e1dc -> 0x1df58` 路徑專屬的資料契約。
/// raw descriptor 與調色盤值刻意不命名。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NativeAIItemDamageTailSchedule {
    pub effect_resource: i64,
    pub effect_start: i64,
    pub effect_frames: i64,
    pub effect_sample: i64,
    pub effect_frame_delay_ticks: i64,
    pub blend_frames: i64,
    pub raw_base: i64,
    pub blend_delay_ticks: i64,
    pub blend: [i64; NATIVE_AI_ITEM_DAMAGE_BLEND_FRAMES],
    pub digit_resource: i64,
    pub digit_bias: i64,
    pub digit_frames: i64,
    pub digit_frame_delay_ticks: i64,
    pub digit_hold_ms: i64,
    pub digit_vertical: [i64; 25],
    /// `0x1C4CC` 在第一張之外依指令再播的 `(張序, sample)`；物品路線的 command 0／2／3 沒有。
    pub extra_samples: [Option<(i64, i64)>; 2],
}

/// 只接受已證實的 command 0、2、3。
pub fn build_native_ai_item_damage_tail_schedule(command_id: i64) -> NativeFlowResult<NativeAIItemDamageTailSchedule> {
    if command_id != 0 && command_id != 2 && command_id != 3 {
        return Err(NativeFlowError::AiItemDamageCommand(command_id));
    }
    Ok(NativeAIItemDamageTailSchedule {
        effect_resource: NATIVE_AI_ITEM_DAMAGE_EFFECT_RESOURCE,
        effect_start: NATIVE_AI_ITEM_DAMAGE_EFFECT_START,
        effect_frames: NATIVE_AI_ITEM_DAMAGE_EFFECT_FRAMES,
        effect_sample: NATIVE_AI_ITEM_DAMAGE_EFFECT_SAMPLE,
        effect_frame_delay_ticks: 1,
        blend_frames: NATIVE_AI_ITEM_DAMAGE_BLEND_FRAMES as i64,
        raw_base: NATIVE_AI_ITEM_DAMAGE_RAW_BASE,
        blend_delay_ticks: 1,
        blend: [7, 6, 5, 4, 3, 2, 1, 0, 7, 6],
        digit_resource: NATIVE_AI_ITEM_DAMAGE_DIGIT_RESOURCE,
        digit_bias: NATIVE_AI_ITEM_DAMAGE_DIGIT_BIAS,
        digit_frames: NATIVE_AI_ITEM_DAMAGE_DIGIT_FRAMES,
        digit_frame_delay_ticks: 1,
        digit_hold_ms: NATIVE_AI_ITEM_DAMAGE_DIGIT_HOLD_MS,
        digit_vertical: [15, 15, 15, 15, 7, 3, 1, 0, 0, 1, 3, 7, 15, 15, 11, 9, 8, 8, 9, 11, 15, 15, 15, 15, 15],
        extra_samples: [None, None],
    })
}

/// 敵方指令 ID 0..3、8 在戰鬥演出關閉時經 `0x15311 → funcs_1541F[ID] → 0x21227` 走同一組
/// `0x1C4CC → 0x1CD17`。表值取自 `0x51F33`／`0x51F54`／`0x51F75` 與 `0x52006`：0..3 與物品路線相同；
/// 8 是 descriptor `0x4C` 起 11 張、sample 10、混色底值 `0xC8`，並在第 3、6 張再播 sample 10
/// （`0x1C704..0x1C71B`）。
pub fn build_native_ai_command_1cd17_tail_schedule(
    command_id: i64,
) -> NativeFlowResult<NativeAIItemDamageTailSchedule> {
    let mut schedule = build_native_ai_item_damage_tail_schedule(0)?;
    match command_id {
        0..=3 => {}
        8 => {
            schedule.effect_start = 0x4c;
            schedule.effect_frames = 11;
            schedule.effect_sample = 10;
            schedule.raw_base = 0xc8;
            schedule.extra_samples = [Some((3, 10)), Some((6, 10))];
        }
        _ => return Err(NativeFlowError::AiCommandAbbreviated(command_id)),
    }
    Ok(schedule)
}

#[cfg(test)]
mod tests;

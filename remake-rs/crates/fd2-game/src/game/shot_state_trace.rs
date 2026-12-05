//! Go 來源：`remake/cmd/fd2/shot_state_trace.go`（389 行）。
//!
//! 截圖同狀態驗證的旁車紀錄。只在明確指定 `FD2_SHOT_STATE` 時由 `capture_shot` 寫出，不改變遊戲控制流或畫面。
//!
//! JSON 與 Go `encoding/json` 的對應：欄位名、順序與 `omitempty` 逐欄照 Go 標籤；`json.MarshalIndent(trace, "", "  ")`
//! 以兩個空白縮排並在結尾加換行；整數鍵的 map 依十進位字串排序（`go_json_int_key_map`）；浮點數照 Go 寫（`go_json_float`）。
//! 持續名冊的 `battle::Unit` 與存檔使用同一組 serde 標籤。

use super::*;
use serde::{Deserialize, Serialize};

/// Go：`shot_state_trace.go:15`，`type screenshotStateTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotStateTrace {
    pub(crate) frame: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) title_phase: String,
    pub(crate) title_selection: i64,
    pub(crate) title_slot_selection: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) title_cut: Option<ScreenshotTitleCutTrace>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) campaign_node: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) result: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) message: String,
    pub(crate) gold: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) party_join_order: Vec<i64>,
    #[serde(with = "go_json_int_key_map", skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) party_roster: BTreeMap<i64, battle::Unit>,
    pub(crate) cursor: [i64; 2],
    pub(crate) has_selection: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) selection: Option<[i64; 2]>,
    pub(crate) action_overlay_open: bool,
    pub(crate) native_command_open: bool,
    pub(crate) native_command_targeting: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) native_command_target_id: Option<i64>,
    pub(crate) native_item_targeting: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) native_item_target_id: Option<i64>,
    pub(crate) native_item_relocating: bool,
    pub(crate) item_open: bool,
    pub(crate) item_selection: i64,
    pub(crate) spell_open: bool,
    // 這些欄位只描述輸入是否被既有 modal 阻擋；它們讓普通 X11 重播
    // 能區分「按鍵未到」和「遊戲刻意尚未接受按鍵」。
    pub(crate) native_continue_opening_confirm: bool,
    pub(crate) native_continue_cursor_overlay: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) native_ending: Option<ScreenshotEndingTrace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) church: Option<ScreenshotChurchTrace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) preparation: Option<ScreenshotPreparationTrace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) story: Option<ScreenshotStoryTrace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) dialogue: Option<ScreenshotDialogueTrace>,
    pub(crate) dialog_count: i64,
    pub(crate) battle_event_active: bool,
    pub(crate) native_turn_staging_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cursor_unit: Option<ScreenshotCursorUnitTrace>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) load_error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) battle: Option<ScreenshotBattleTrace>,
}

/// screenshotStoryTrace 只旁車輸出目前故事場景已持有的幾何與拍點。
/// slot 是 runtime slice 索引，不冒稱角色身分或原版永久 ABI。
///
/// Go：`shot_state_trace.go:60`，`type screenshotStoryTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotStoryTrace {
    pub(crate) camera_pixels: [i64; 2],
    pub(crate) camera_grid: [i64; 2],
    pub(crate) tile_size: [i64; 2],
    pub(crate) beat_index: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) beat_op: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) beat_source: String,
    pub(crate) actors: Vec<ScreenshotStoryActorTrace>,
}

/// Go：`shot_state_trace.go:71`，`type screenshotStoryActorTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotStoryActorTrace {
    pub(crate) slot: i64,
    pub(crate) fig: i64,
    pub(crate) x: i64,
    pub(crate) y: i64,
    pub(crate) offset_x: f64,
    pub(crate) offset_y: f64,
    pub(crate) dir: i64,
    pub(crate) on_field: bool,
}

/// Go：`shot_state_trace.go:82`，`type screenshotDialogueTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotDialogueTrace {
    pub(crate) speaker: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) upper: Option<bool>,
    pub(crate) native: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) source_dat: String,
    pub(crate) string_index: i64,
    pub(crate) utterance: i64,
}

/// screenshotChurchTrace 固定教會主選單可見的原始選擇、脈衝與金幣狀態，
/// 避免把動畫相位不同造成的像素差誤判為排版或 renderer 缺陷。
///
/// Go：`shot_state_trace.go:93`，`type screenshotChurchTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotChurchTrace {
    pub(crate) mode: String,
    pub(crate) selection: i64,
    pub(crate) pulse: i64,
    pub(crate) gold: i64,
    pub(crate) shot_hold: bool,
}

/// Go：`shot_state_trace.go:101`，`type screenshotPreparationTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotPreparationTrace {
    pub(crate) selecting: bool,
    pub(crate) confirming: bool,
    pub(crate) confirm_selection: i64,
    pub(crate) selection: i64,
    pub(crate) limit: i64,
    pub(crate) candidate_count: i64,
    pub(crate) deployed_count: i64,
    pub(crate) town_backed: bool,
}

/// screenshotTitleCutTrace 讓有界 Xvfb 擷取能證明自己位於哪一個原版排程邊界；
/// 它只旁車記錄既有狀態，不提供跳段或改寫正式開場的入口。
///
/// Go：`shot_state_trace.go:113`，`type screenshotTitleCutTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotTitleCutTrace {
    pub(crate) step: i64,
    pub(crate) kind: String,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) resource: i64,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) frame: i64,
    pub(crate) tick: i64,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) scroll_y: f64,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) scroll_from: i64,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) scroll_to: i64,
}

/// screenshotCursorUnitTrace 只輸出目前游標格的互動資格，避免把角色名稱或
/// 推測性語意混進截圖證據。camp 保留 battle.Camp 的原始整數值。
///
/// Go：`shot_state_trace.go:124`，`type screenshotCursorUnitTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotCursorUnitTrace {
    pub(crate) camp: i64,
    pub(crate) on_field: bool,
    pub(crate) acted: bool,
    pub(crate) paralyzed: bool,
    pub(crate) native_command_count: i64,
    pub(crate) hp: i64,
    pub(crate) max_hp: i64,
    pub(crate) mp: i64,
    pub(crate) max_mp: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) inventory_slots: Vec<i64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) native_inventory_flags: Vec<i64>,
}

/// `battle.NativeMapViewState` 沒有 JSON 標籤，Go 以欄位名寫出；Rust 的型別沒有 serde，所以在這裡鏡像。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotNativeMapView {
    #[serde(rename = "CameraX")]
    pub(crate) camera_x: i64,
    #[serde(rename = "CameraY")]
    pub(crate) camera_y: i64,
    #[serde(rename = "CursorX")]
    pub(crate) cursor_x: i64,
    #[serde(rename = "CursorY")]
    pub(crate) cursor_y: i64,
    #[serde(rename = "VisibleCursorX")]
    pub(crate) visible_cursor_x: i64,
    #[serde(rename = "VisibleCursorY")]
    pub(crate) visible_cursor_y: i64,
}

/// Go：`shot_state_trace.go:136`，`type screenshotBattleTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotBattleTrace {
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) turn: i64,
    pub(crate) native_round_counter: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) native_map_view: Option<ScreenshotNativeMapView>,
    /// Go 的 `Units` 沒有單位時是 nil 切片，寫成 `null`。
    pub(crate) units: battle::NilableVec<ScreenshotBattleUnitTrace>,
}

/// screenshotBattleUnitTrace只複製正式runtime array已持有的scalar狀態。
/// Index是本次slice位置，不是角色身分、原版slot或FD2.SAV ABI。
///
/// Go：`shot_state_trace.go:148`，`type screenshotBattleUnitTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotBattleUnitTrace {
    pub(crate) index: i64,
    pub(crate) camp: i64,
    pub(crate) x: i64,
    pub(crate) y: i64,
    pub(crate) hp: i64,
    pub(crate) max_hp: i64,
    pub(crate) mp: i64,
    pub(crate) max_mp: i64,
    pub(crate) acted: bool,
    pub(crate) on_field: bool,
}

/// screenshotEndingTrace 保存結局截圖所在的精確 raw 邊界。它刻意只記錄狀態，
/// 不能把已還原前綴或來源約束 E1 升格成完整結局 E2 宣告。
///
/// Go：`shot_state_trace.go:162`，`type screenshotEndingTrace struct`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ScreenshotEndingTrace {
    pub(crate) playback_state: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) blocked_op: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) blocked_source: String,
    pub(crate) campaign_source_bound: bool,
    pub(crate) audio_cue_consumed: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) montage_phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) montage_plan_index: Option<i64>,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) montage_plan_count: i64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) montage_input_pending: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) montage_start_error: String,
    pub(crate) tail_start_attempted: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) tail_start_error: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) tail_phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tail_segment: Option<i64>,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) tail_segment_count: i64,
    pub(crate) tail_ready: bool,
    pub(crate) presenting_terminal: bool,
    pub(crate) review_active: bool,
    pub(crate) review_cycles: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) dialogue_phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) dialogue_block: Option<i64>,
    #[serde(skip_serializing_if = "battle::go_is_zero")]
    pub(crate) dialogue_block_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) dialogue_utterance: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) dialogue_page: Option<i64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) dialogue_waiting: bool,
}

/// Go `json.MarshalIndent(v, "", "  ")`。
fn go_json_marshal_indent_two<T: serde::Serialize>(v: &T) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut ser =
        serde_json::Serializer::with_formatter(&mut out, crate::go_json_float::GoJsonFormatter::with_indent(b"  "));
    v.serialize(&mut ser).map_err(|err| GameError::new(err.to_string()))?;
    Ok(out)
}

impl Game {
    /// 目前的遊戲狀態寫成 JSON 旁車檔（截圖同狀態驗證）。只讀取遊戲狀態，不改任何欄位。
    ///
    /// Go：`shot_state_trace.go:192`，`func (g *Game) writeShotStateTrace(path string) error`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn write_shot_state_trace(&self, path: &str) -> Result<()> {
        if path.is_empty() {
            return Err(game_err!("截圖狀態追蹤輸出路徑不可用"));
        }
        let mut trace = ScreenshotStateTrace {
            frame: self.frame,
            title_phase: self.title_phase.clone(),
            title_selection: self.title_sel,
            title_slot_selection: self.title_slot_sel,
            result: self.result.clone(),
            message: self.msg.clone(),
            gold: self.gold,
            party_join_order: self.party_join_order.clone(),
            party_roster: self.party_roster.clone(),
            cursor: [self.cur_x, self.cur_y],
            action_overlay_open: self.ring,
            native_command_open: self.native_command_open,
            native_command_targeting: self.native_command0_targeting,
            native_item_targeting: self.native_item_targeting,
            native_item_relocating: self.native_item_relocating,
            item_open: self.item_open,
            item_selection: self.item_sel,
            spell_open: self.spell_open,
            native_continue_opening_confirm: self.native_continue_opening_confirm,
            // JSON field name is retained for compatibility with the 2026-08-11
            // chapter0 trace; runtime ownership is now the shared 0x117E7 path.
            native_continue_cursor_overlay: self.native_system_cursor_overlay,
            dialog_count: self.dialog.len() as i64,
            battle_event_active: self.battle_event.is_some(),
            native_turn_staging_active: self.native_turn_staging.is_some(),
            load_error: self.load_err.clone(),
            ..Default::default()
        };
        if self.title_phase == "cutscene" && self.cut_idx >= 0 && (self.cut_idx as usize) < CUT_SCRIPT.len() {
            let step = &CUT_SCRIPT[self.cut_idx as usize];
            trace.title_cut = Some(ScreenshotTitleCutTrace {
                step: self.cut_idx,
                kind: step.kind.clone(),
                resource: step.res,
                frame: self.cut_frame,
                tick: self.cut_tick,
                scroll_y: self.scroll_y,
                scroll_from: step.scroll_from,
                scroll_to: step.scroll_to,
            });
        }
        if let Some(camp) = self.camp.as_ref() {
            let node = camp.node();
            if let (Some(node), Some(m)) = (node, self.m.as_ref())
                && (node.r#type == "story" || node.r#type == "cutscene")
            {
                let mut story = ScreenshotStoryTrace {
                    camera_pixels: [self.cam_x as i64, self.cam_y as i64],
                    tile_size: [m.tile_w, m.tile_h],
                    beat_index: self.beat_idx,
                    actors: Vec::with_capacity(self.story_actors.len()),
                    ..Default::default()
                };
                if m.tile_w > 0 && m.tile_h > 0 {
                    story.camera_grid = [self.cam_x as i64 / m.tile_w, self.cam_y as i64 / m.tile_h];
                }
                if self.beat_idx >= 0 && (self.beat_idx as usize) < self.beats.len() {
                    story.beat_op = self.beats[self.beat_idx as usize].op.clone();
                    story.beat_source = self.beats[self.beat_idx as usize].source.clone();
                }
                for (slot, actor) in self.story_actors.iter().enumerate() {
                    story.actors.push(ScreenshotStoryActorTrace {
                        slot: slot as i64,
                        fig: actor.fig,
                        x: actor.x,
                        y: actor.y,
                        offset_x: actor.off_x,
                        offset_y: actor.off_y,
                        dir: actor.dir,
                        on_field: actor.on_field,
                    });
                }
                trace.story = Some(story);
            }
            if let Some(line) = self.dialog.last() {
                let mut dialogue =
                    ScreenshotDialogueTrace { speaker: line.speaker, upper: line.upper, ..Default::default() };
                if let Some(native) = line.native_dialogue.as_ref() {
                    dialogue.native = true;
                    dialogue.source_dat = native.source_dat.clone();
                    dialogue.string_index = native.string_index;
                    dialogue.utterance = native.utterance;
                }
                trace.dialogue = Some(dialogue);
            }
            if let Some(node) = node
                && node.r#type == "church"
            {
                trace.church = Some(ScreenshotChurchTrace {
                    mode: self.church_mode.clone(),
                    selection: self.church_sel,
                    pulse: self.native_church_ui_pulse,
                    gold: self.gold,
                    shot_hold: self.native_church_ui_shot_hold,
                });
            } else if let Some(node) = node
                && node.r#type == "preparation"
            {
                let deployed = self.party_deploy.values().filter(|selected| **selected).count() as i64;
                trace.preparation = Some(ScreenshotPreparationTrace {
                    selecting: self.prep_selecting,
                    confirming: self.prep_confirm,
                    confirm_selection: self.prep_confirm_sel,
                    selection: self.prep_sel,
                    limit: self.prep_limit,
                    candidate_count: self.prep_ids.len() as i64,
                    deployed_count: deployed,
                    town_backed: !node.cancel.is_empty(),
                });
            }
        }
        if self.native_command0_targeting {
            trace.native_command_target_id = Some(self.native_command_target_id);
        }
        if self.native_item_targeting {
            trace.native_item_target_id = Some(self.native_item_target_id);
        }
        if let Some(camp) = self.camp.as_ref() {
            trace.campaign_node = camp.node_id();
        }
        if let Some(p) = self.native_ending.as_ref()
            && let Some(player) = p.player.as_ref()
        {
            let mut ending = ScreenshotEndingTrace {
                playback_state: player.state.0.to_string(),
                campaign_source_bound: p.campaign_source_bound,
                audio_cue_consumed: p.audio_cue_consumed,
                ..Default::default()
            };
            if let Some(blocked) = player.blocked.as_ref() {
                ending.blocked_op = blocked.op.clone();
                ending.blocked_source = blocked.source.clone();
            }
            if let Some(montage) = p.montage.as_ref() {
                ending.montage_phase = montage.phase.0.to_string();
                ending.montage_plan_index = Some(montage.plan_index);
                ending.montage_plan_count = montage.plans.len() as i64;
                ending.montage_input_pending = p.montage_input_pending;
            }
            if let Some(dialogue) = p.dialogue.as_ref() {
                ending.dialogue_phase = dialogue.phase.to_string();
                ending.dialogue_block = Some(dialogue.block);
                ending.dialogue_block_count = dialogue.blocks.len() as i64;
                ending.dialogue_utterance = Some(dialogue.utterance);
                ending.dialogue_page = Some(dialogue.page);
                ending.dialogue_waiting = dialogue.waiting();
            }
            ending.montage_start_error = p.montage_start_error.clone();
            ending.tail_start_attempted = p.tail_start_attempted;
            ending.tail_start_error = p.tail_start_error.clone();
            ending.presenting_terminal = p.presenting_campaign_terminal();
            ending.review_active = p.reviewing_campaign_party_outcomes();
            ending.review_cycles = p.review_cycles;
            if let Some(tail) = p.tail_player.as_ref() {
                ending.tail_phase = tail.phase.0.to_string();
                ending.tail_segment = Some(tail.segment);
                ending.tail_segment_count = tail.entries.len() as i64;
                ending.tail_ready = tail.ready();
            }
            trace.native_ending = Some(ending);
        }
        if let Some(sel) = self.sel {
            trace.has_selection = true;
            if let Some(unit) = self.st.as_ref().and_then(|st| st.units.get(sel)) {
                trace.selection = Some([unit.x, unit.y]);
            }
        }
        if let Some(st) = self.st.as_ref() {
            let mut state = ScreenshotBattleTrace {
                width: st.w,
                height: st.h,
                turn: st.turn,
                native_round_counter: st.native_round_counter,
                ..Default::default()
            };
            let mut units = Vec::new();
            for (index, unit) in st.units.iter().enumerate() {
                units.push(ScreenshotBattleUnitTrace {
                    index: index as i64,
                    camp: unit.camp.0,
                    x: unit.x,
                    y: unit.y,
                    hp: unit.hp,
                    max_hp: unit.max_hp,
                    mp: unit.mp,
                    max_mp: unit.max_mp,
                    acted: unit.acted,
                    on_field: unit.on_field,
                });
            }
            state.units = battle::NilableVec::appended(units);
            if st.has_native_map_view_state {
                let view = st.native_map_view_state;
                state.native_map_view = Some(ScreenshotNativeMapView {
                    camera_x: view.camera_x,
                    camera_y: view.camera_y,
                    cursor_x: view.cursor_x,
                    cursor_y: view.cursor_y,
                    visible_cursor_x: view.visible_cursor_x,
                    visible_cursor_y: view.visible_cursor_y,
                });
            }
            if let Some(unit) = st.unit_at(self.cur_x, self.cur_y).map(|idx| &st.units[idx]) {
                trace.cursor_unit = Some(ScreenshotCursorUnitTrace {
                    camp: unit.camp.0,
                    on_field: unit.on_field,
                    acted: unit.acted,
                    paralyzed: unit.paralyzed,
                    native_command_count: unit.native_command_ids().len() as i64,
                    hp: unit.hp,
                    max_hp: unit.max_hp,
                    mp: unit.mp,
                    max_mp: unit.max_mp,
                    inventory_slots: unit.inventory_slots.to_vec(),
                    native_inventory_flags: unit.native_inventory_flags.to_vec(),
                });
            }
            trace.battle = Some(state);
        }
        let mut encoded = go_json_marshal_indent_two(&trace)?;
        encoded.push(b'\n');
        fd2_formats::vfs::write(path, encoded).map_err(|err| GameError::new(err.to_string()))
    }
}

#[cfg(test)]
mod shot_state_trace_test;

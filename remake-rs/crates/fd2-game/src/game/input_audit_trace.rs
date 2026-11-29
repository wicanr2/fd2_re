//! Go 來源：`remake/cmd/fd2/input_audit_trace.go`（571 行）。
//!
//! 唯讀的輸入稽核觀測器：設了 `FD2_INPUT_AUDIT_LOG` 時，有輸入的幀（或每 `FD2_INPUT_AUDIT_INTERVAL`
//! 幀）追加一行 JSON。回放工具靠它等真實的 node／turn 邊界，不依賴固定延遲。
//!
//! 稽核列用 [`AuditValue`] 組成：Go 以 `map[string]any` 寫，`encoding/json` 把 map 的鍵依位元組排序、
//! 結構（沒有 json 標籤）依宣告順序、nil 切片寫 `null`、空切片寫 `[]`、`float64` 用最短寫法。這裡的
//! 型別把這幾點固定下來，輸出的位元組與 Go 同形（`BTreeMap` 保證鍵序，不依賴 serde_json 的 feature）。
//!
//! # 不移植的 HD 欄位
//!
//! Rust 的 HD 狀態屬 R6，多半不存在，下列 Go 欄位不寫：`hd_theme`、`hd_texture_quality`、
//! `hd_map_texture_quality`、`command_phase`、`command_source_layers`、`hd_timed_dialogue`、
//! `hd_timed_phase`、`hd_timed_index`、`hd_battle`、`battle_hd_camera_active`、`battle_hd_impact_extra_ms`、
//! `battle_body_job`、`battle_phase`、`battle_source_layers`、`hd_world*`、`hd_heal_overlays`、
//! `facility_money_presented`、`gold_roll_*`（`modern_hd_gold_roll.go`）、
//! `panel_transition`（三個來源都是 HD 面板文字快照）、`hd_text_runs`、`hd_gold_dialogue_rects`、
//! `hd_overlay_*`、`movement_panel_presented`、`system_info_hd`、`system_info_picture_sha256`、
//! `system_info_captions`、`system_info_lines`、`hd_opening`（Rust 沒有 `modernOpeningEnabled` 的對應）。
//! 設施轉場的 `facility_success_presented`、`facility_service_menu_presented`、`facility_confirmation_presented`、
//! `facility_reply_presented`、`church_confirmation_presented`、`facility_list_presented`（#330 第五片）由
//! [`Game::insert_facility_transition_audit`] 寫入；它們只在 HD 繪製成功（`last_draw` 有值）時才出現，忠實模式沒有這些欄位。
//! 對應的 Go 輔助函式 `physicalBattleAuditSources`、`modernBattleAuditLayers` 只服務這些欄位，不移植。

use super::*;
use crate::go_ebiten_keys::EbitenKey;
use crate::go_json_float::go_json_float64;
use std::io::Write as _;

/// 稽核列的 JSON 值。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AuditValue {
    /// Go 的 nil 切片、nil 指標
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// Go 的切片或陣列；nil 切片用 [`AuditValue::Null`]
    Array(Vec<AuditValue>),
    /// Go 的 `map[string]any`：鍵依位元組排序
    Map(AuditRow),
    /// Go 沒有 json 標籤的結構：欄位依宣告順序
    Struct(Vec<(&'static str, AuditValue)>),
}

/// 一列稽核資料（Go `map[string]any`）。
pub(crate) type AuditRow = BTreeMap<&'static str, AuditValue>;

impl From<bool> for AuditValue {
    fn from(v: bool) -> Self {
        AuditValue::Bool(v)
    }
}

impl From<i64> for AuditValue {
    fn from(v: i64) -> Self {
        AuditValue::Int(v)
    }
}

impl From<i32> for AuditValue {
    fn from(v: i32) -> Self {
        AuditValue::Int(v.into())
    }
}

impl From<u8> for AuditValue {
    fn from(v: u8) -> Self {
        AuditValue::Int(v.into())
    }
}

impl From<u16> for AuditValue {
    fn from(v: u16) -> Self {
        AuditValue::Int(v.into())
    }
}

impl From<u32> for AuditValue {
    fn from(v: u32) -> Self {
        AuditValue::Int(v.into())
    }
}

impl From<usize> for AuditValue {
    fn from(v: usize) -> Self {
        AuditValue::Int(v as i64)
    }
}

impl From<f64> for AuditValue {
    fn from(v: f64) -> Self {
        AuditValue::Float(v)
    }
}

impl From<&str> for AuditValue {
    fn from(v: &str) -> Self {
        AuditValue::Str(v.to_string())
    }
}

impl From<String> for AuditValue {
    fn from(v: String) -> Self {
        AuditValue::Str(v)
    }
}

impl AuditValue {
    /// 非 nil 的整數切片（Go `make([]int, ...)`、切片字面值或定長陣列）。
    pub(crate) fn ints<T: Into<i64>>(items: impl IntoIterator<Item = T>) -> Self {
        AuditValue::Array(items.into_iter().map(|v| AuditValue::Int(v.into())).collect())
    }

    /// Go 的 `var s []int` 加 `append`：沒有元素時是 nil，寫成 `null`。
    pub(crate) fn nil_ints(items: Vec<i64>) -> Self {
        if items.is_empty() { AuditValue::Null } else { AuditValue::ints(items) }
    }

    /// Go `[]int{x, y}` 這類座標。
    fn point(x: i64, y: i64) -> Self {
        AuditValue::ints([x, y])
    }

    /// Go `image.Point`（沒有 json 標籤）。
    fn image_point(x: i64, y: i64) -> Self {
        AuditValue::Struct(vec![("X", x.into()), ("Y", y.into())])
    }

    /// 寫成 Go `encoding/json` 的文字。非有限浮點數在 Go 是編碼錯誤、整列不寫，這裡回傳 `false`。
    fn write_json(&self, out: &mut String) -> bool {
        match self {
            AuditValue::Null => out.push_str("null"),
            AuditValue::Bool(v) => out.push_str(if *v { "true" } else { "false" }),
            AuditValue::Int(v) => out.push_str(&v.to_string()),
            AuditValue::Float(v) => {
                if !v.is_finite() {
                    return false;
                }
                out.push_str(&go_json_float64(*v));
            }
            AuditValue::Str(v) => out.push_str(&go_json_string(v)),
            AuditValue::Array(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    if !item.write_json(out) {
                        return false;
                    }
                }
                out.push(']');
            }
            AuditValue::Map(entries) => {
                out.push('{');
                for (index, (key, value)) in entries.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    out.push_str(&go_json_string(key));
                    out.push(':');
                    if !value.write_json(out) {
                        return false;
                    }
                }
                out.push('}');
            }
            AuditValue::Struct(fields) => {
                out.push('{');
                for (index, (key, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    out.push_str(&go_json_string(key));
                    out.push(':');
                    if !value.write_json(out) {
                        return false;
                    }
                }
                out.push('}');
            }
        }
        true
    }
}

/// Go `json.Marshal(string)`：serde_json 的跳脫（與 Go 1.22 相同）加上 Go 預設的 HTML 跳脫，
/// `<`、`>`、`&` 與 U+2028／U+2029 寫成 `\u` 形式。
fn go_json_string(s: &str) -> String {
    let quoted = serde_json::to_string(s).unwrap_or_default();
    let mut out = String::with_capacity(quoted.len());
    for c in quoted.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// 本幀剛放開的實體鍵，依 Ebiten 數值遞增（Go `inpututil.AppendJustReleasedKeys(nil)`）。
/// 輸入外殼不回報 [`Key`] 沒有列出的鍵何時放開，這類鍵的放開不會出現在這裡。
fn physical_just_released_keys(t: &TickInput) -> Vec<EbitenKey> {
    let mut keys: Vec<EbitenKey> = t.released.iter().map(|&k| ebiten_key_of(k)).collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

impl Game {
    /// recordInputAuditState 是唯讀的普通輸入觀測器；不指定關卡、亂數或遊戲狀態。
    /// 回放工具可等待真實 node／turn 邊界，避免固定延遲把按鍵送進下一個選單。
    ///
    /// Go：`input_audit_trace.go:18`，`func (g *Game) recordInputAuditState()`
    ///
    /// 欄位對照 Go；HD 欄位不寫，清單見模組說明。開檔失敗時靜默放棄，與 Go 相同。
    pub(crate) fn record_input_audit_state(&self) {
        let Some(path) = std::env::var_os("FD2_INPUT_AUDIT_LOG").filter(|p| !p.is_empty()) else {
            return;
        };
        let physical = self.tick_input.physical();
        let keys = physical_just_pressed_keys(physical);
        let released = physical_just_released_keys(physical);
        let (mouse_pressed, mouse_released) = (physical.mouse_left_just_pressed, physical.mouse_left_just_released);
        // Go：strconv.Atoi 成功且 1..=120，否則 120。
        let interval = std::env::var("FD2_INPUT_AUDIT_INTERVAL")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| (1..=120).contains(v))
            .unwrap_or(120);
        if keys.is_empty()
            && released.is_empty()
            && !mouse_pressed
            && !mouse_released
            && (self.balance_ui.open || self.controls.open || self.frame % interval != 0)
        {
            return;
        }
        let mut r = AuditRow::new();
        r.insert("frame", self.frame.into());
        r.insert("keys", AuditValue::nil_ints(keys.iter().map(|&k| i64::from(k)).collect()));
        r.insert("cursor", AuditValue::point(self.cur_x, self.cur_y));
        r.insert("camera", AuditValue::Array(vec![self.cam_x.into(), self.cam_y.into()]));
        r.insert("ring", self.ring.into());
        r.insert("ring_sel", self.ring_sel.into());
        r.insert("ring_phase", self.action_overlay_phase.as_str().into());
        r.insert("ring_blink", self.action_overlay_blink.phase.into());
        r.insert("banner", self.banner.as_str().into());
        r.insert("banner_t", self.banner_t.into());
        r.insert("moved", self.moved.into());
        r.insert("walking", self.walk.is_some().into());
        r.insert("error", self.load_err.as_str().into());
        r.insert("ai_busy", self.ai_busy.into());
        r.insert("dialogues", self.dialog.len().into());
        r.insert("move_preview", self.native_move_plan.is_some().into());
        r.insert("released_keys", AuditValue::nil_ints(released.iter().map(|&k| i64::from(k)).collect()));
        r.insert("mouse_left_pressed", mouse_pressed.into());
        r.insert("mouse_left_released", mouse_released.into());
        r.insert("balance_editor", AuditValue::Map(self.balance_audit_state()));
        r.insert(
            "controls_panel",
            AuditValue::Map(AuditRow::from([
                ("open", self.controls.open.into()),
                ("selected", self.controls.selected.into()),
                ("capture", self.controls.capture.into()),
                ("conflict", self.controls.conflict.is_some().into()),
            ])),
        );
        if self.pointer.active {
            r.insert("pointer", AuditValue::point(self.pointer.x, self.pointer.y));
        }
        r.insert("modern_theme", self.modern_story_portraits.is_some().into());
        r.insert("battle_animation_speed", self.player_battle_speed.into());
        r.insert("effective_game_speed", self.effective_player_speed().into());
        r.insert("presentation_clock_speed", self.player_clock.speed.into());
        r.insert("battle_scene", self.atk.is_some().into());
        self.record_native_death_audit_state(&mut r);
        r.insert(
            "command_scene",
            (self.native_cmd0_presentation.is_some()
                || self.native_cmd1_presentation.is_some()
                || self.native_cmd2_presentation.is_some()
                || self.native_cmd3_presentation.is_some()
                || self.native_cmd5_presentation.is_some()
                || self.native_cmd6_presentation.is_some()
                || self.native_cmd7_presentation.is_some()
                || self.native_cmd8_presentation.is_some()
                || self.native_cmd24_presentation.is_some()
                || self.native_cmd29_presentation.is_some())
            .into(),
        );
        r.insert("command_targeting", self.native_command0_targeting.into());
        r.insert("command_grid", self.native_command_open.into());
        r.insert("command_selection", self.native_command_sel.into());
        r.insert("command_target_id", self.native_command_target_id.into());
        r.insert("heal_scene", self.native_heal_presentation.is_some().into());
        r.insert("system_cursor_overlay", self.native_system_cursor_overlay.into());
        r.insert("system_nested_open", self.native_system_nested_open.into());
        if let Some(j) = &self.native_heal_presentation {
            r.insert("heal_command_id", j.command_id.into());
            r.insert("heal_owner", format!("{j:p}").into());
            r.insert("heal_phase", i64::from(j.phase.0).into());
            r.insert("heal_frame", j.frame.into());
            r.insert("heal_target_indices", AuditValue::ints(j.targets.iter().map(|t| t.record_index)));
            r.insert(
                "heal_results",
                AuditValue::Array(
                    j.results
                        .iter()
                        .map(|result| {
                            AuditValue::Map(AuditRow::from([
                                ("actual", result.restore.actual.into()),
                                ("rolled", result.restore.rolled.into()),
                            ]))
                        })
                        .collect(),
                ),
            );
        }
        if self.native_command0_targeting
            && let Some(st) = &self.st
            && st.w > 0
        {
            let cells = st
                .native_tile_blit_modes
                .iter()
                .enumerate()
                .filter(|&(_, &value)| value != 0xff)
                .map(|(index, _)| AuditValue::point(index as i64 % st.w, index as i64 / st.w))
                .collect();
            r.insert("command_target_cells", AuditValue::Array(cells));
        }
        if let Some(j) = &self.native_cmd0_presentation {
            r.insert("command_id", 0.into());
            r.insert("command_owner", format!("{j:p}").into());
            r.insert("command_actor_fig", self.audit_battle_fig(j.actor));
            r.insert("command_target_fig", self.audit_battle_fig(j.target));
            r.insert("command_frame", j.frame.into());
            r.insert("command_pulse_black", j.pulse_black.into());
        }
        if let Some(j) = &self.native_cmd1_presentation {
            self.audit_damage_command(&mut r, 1, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd2_presentation {
            self.audit_damage_command(&mut r, 2, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd3_presentation {
            self.audit_damage_command(&mut r, 3, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd6_presentation {
            self.audit_damage_command(&mut r, 6, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd7_presentation {
            self.audit_damage_command(&mut r, 7, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd8_presentation {
            self.audit_damage_command(&mut r, 8, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
        }
        if let Some(j) = &self.native_cmd24_presentation {
            r.insert("command_id", 24.into());
            r.insert("command_owner", format!("{j:p}").into());
            r.insert("command_actor_fig", self.audit_battle_fig(j.actor));
            r.insert("command_target_fig", self.audit_battle_fig(j.target));
            r.insert("command_frame", j.frame.into());
        }
        if let Some(j) = &self.native_cmd29_presentation {
            r.insert("command_id", j.schedule.command_id.into());
            r.insert("command_owner", format!("{j:p}").into());
            r.insert("command_mp_published", j.mp_published.into());
            r.insert("command_target_count", j.targets.len().into());
            r.insert("command_actor_fig", self.audit_battle_fig(j.actor));
            r.insert("command_target_index", j.target_index.into());
            if let Some(target) = usize::try_from(j.target_index).ok().and_then(|i| j.targets.get(i))
                && target.unit.is_some()
            {
                r.insert("command_target_fig", self.audit_battle_fig(target.unit));
            }
            r.insert("command_frame", j.frame.into());
        }
        r.insert("battle_event", self.battle_event.is_some().into());
        if let Some(j) = &self.native_cmd5_presentation {
            self.audit_damage_command(
                &mut r,
                j.command_id,
                format!("{j:p}"),
                j.actor,
                j.plan.as_ref(),
                j.frame,
                j.pulse_black,
            );
        }
        r.insert("level_up_dialogue", self.native_level_up_dialogue.is_some().into());
        if let Some(s) = &self.native_level_up_dialogue {
            r.insert("timed_dialogue_owner", format!("{s:p}").into());
            r.insert("timed_dialogue_wait", self.native_level_up_dialogue_at_wait().into());
        }
        r.insert("death_reward_ui", self.native_death_reward_ui.is_some().into());
        r.insert(
            "death_reward_message",
            self.native_system_end_turn_ui.as_ref().is_some_and(|ui| ui.reward_message.is_some()).into(),
        );
        r.insert("death_reward_message_wait", self.native_death_reward_message_awaiting_key().into());
        r.insert("transient_ui", self.transient_ui.into());
        r.insert("hd_interface", self.modern_hd_interface_enabled().into());
        r.insert("interface_mode", self.interface_mode.as_str().into());
        r.insert("game_speed", normalize_player_speed(self.player_speed).into());
        r.insert("class_ui_job", self.native_class_ui_job.is_some().into());
        r.insert("system_end_turn_ui", self.native_system_end_turn_ui.is_some().into());
        r.insert("native_map_dac_black", native_dacis_black(&self.native_map_dac).into());
        r.insert("native_full_dac_black", self.native_full_dac_black.into());
        if let Some(job) = &self.native_class_ui_job {
            r.insert("class_ui_frame", job.frame.into());
            r.insert("class_ui_frames", job.frames.len().into());
            r.insert("class_ui_restore_length", job.restore.len().into());
            r.insert("class_ui_drawn", job.drawn.into());
            r.insert("class_ui_timeline_steps", job.timeline.len().into());
            r.insert("class_ui_elapsed_ns", job.elapsed.0.into());
        }
        if self.native_move_plan.is_some() {
            // Go 依 map 迭代順序（隨機）；Rust 的 `BTreeMap` 依座標排序。
            let cells = self.reach.keys().map(|cell| AuditValue::point(cell.x, cell.y)).collect();
            r.insert("move_reachable", AuditValue::Array(cells));
        }
        if let Some(scene) = self.atk.as_ref().and_then(|atk| atk.native_scene.as_ref())
            && self.native_palette_ramp.is_none()
        {
            r.insert("battle_owner", format!("{scene:p}").into());
            r.insert("battle_actor_fig", scene.actor_battle_fig.into());
            r.insert("battle_target_fig", scene.target_battle_fig.into());
        }
        r.insert("locale", self.locale_id.as_str().into());
        r.insert("gold", self.gold.into());
        r.insert("shop_mode", self.native_shop_mode.as_str().into());
        r.insert("shop_service", self.native_shop_service_sel.into());
        r.insert("shop_ui_busy", self.native_shop_ui_job.is_some().into());
        r.insert("item_selection", self.item_sel.into());
        r.insert("item_anim_step", self.item_anim_step.into());
        r.insert("item_closing", self.item_closing.into());
        if self.native_shop_mode == NATIVE_SHOP_EQUIP_PANEL_MODE
            && let Ok((id, unit)) = self.native_shop_equip_unit()
        {
            r.insert(
                "equip_unit",
                AuditValue::Map(AuditRow::from([
                    ("ap", unit.ap.into()),
                    ("dp", unit.dp.into()),
                    (
                        "equipped",
                        if unit.equipped.is_nil() {
                            AuditValue::Null
                        } else {
                            AuditValue::Array(unit.equipped.iter().map(|&v| v.into()).collect())
                        },
                    ),
                    ("id", id.into()),
                    (
                        "inventory",
                        if unit.inventory.is_nil() {
                            AuditValue::Null
                        } else {
                            AuditValue::ints(unit.inventory.iter().copied())
                        },
                    ),
                    (
                        "raw_flags",
                        if unit.native_inventory_flags.is_nil() {
                            AuditValue::Null
                        } else {
                            AuditValue::ints(unit.native_inventory_flags.iter().copied())
                        },
                    ),
                ])),
            );
        }
        r.insert("hotel_mode", self.native_hotel_mode.as_str().into());
        r.insert("hotel_selection", self.hotel_sel.into());
        r.insert("hotel_slot", self.native_hotel_slot_sel.into());
        r.insert("church_mode", self.church_mode.as_str().into());
        r.insert("church_selection", self.church_sel.into());
        r.insert("church_status_id", self.church_status_id.into());
        r.insert("church_ui_busy", (self.native_church_ui_job.is_some() || self.native_class_ui_job.is_some()).into());
        r.insert("dialogue_progress", self.native_dialogue_progress.into());
        r.insert("dialogue_phase", self.dlg_phase.into());
        r.insert("title_phase", self.title_phase.as_str().into());
        if self.title_phase == "cutscene" {
            r.insert("opening_step", self.cut_idx.into());
            r.insert("opening_frame", self.cut_frame.into());
            r.insert("opening_step_count", CUT_SCRIPT.len().into());
        }
        r.insert("title_selection", self.title_sel.into());
        r.insert("title_slot", self.title_slot_sel.into());
        r.insert("preparation_selecting", self.prep_selecting.into());
        r.insert("preparation_confirm", self.prep_confirm.into());
        r.insert(
            "preparation_required",
            match self.prep_required_missing {
                Some(v) => v.into(),
                None => AuditValue::Null,
            },
        );
        r.insert("preparation_choice", self.prep_confirm_sel.into());
        r.insert("preparation_slots", self.prep_record_slots.into());
        r.insert("preparation_slot", self.prep_record_slot_sel.into());
        r.insert("preparation_selection", self.prep_sel.into());
        if self.prep_selecting {
            let identities = self.prep_ids.iter().map(|id| match self.party_roster.get(id) {
                Some(unit) if unit.has_native_identity => unit.native_identity,
                _ => -1,
            });
            r.insert("preparation_identities", AuditValue::ints(identities));
        }
        r.insert("preparation_selected", self.preparation_selected().into());
        r.insert("preparation_limit", self.prep_limit.into());
        r.insert("preparation_ui_busy", self.native_class_ui_job.is_some().into());
        if let Some(job) = &self.native_town_departure {
            r.insert("town_departure_step", job.step.into());
            if let Some(source) = &job.source {
                r.insert("town_departure_source_group", source.group.into());
                r.insert("town_departure_source_variant", source.variant.into());
                r.insert("town_departure_source_pulse", source.pulse.into());
            }
        }
        if let Some(job) = &self.native_class_ui_job
            && let Some(text) = &job.preparation_text
        {
            r.insert("preparation_transition_job", format!("{job:p}").into());
            r.insert("preparation_transition_frame", job.frame.into());
            r.insert("preparation_transition_text_start", text.start.into());
            r.insert("preparation_transition_required", (text.kind == NATIVE_PREPARATION_REQUIRED_QUESTION).into());
            r.insert("preparation_transition_closing", text.closing.into());
        }
        self.insert_facility_transition_audit(&mut r);
        r.insert("help_visible", self.help_visible.into());
        if let Some(line) = self.dialog.last() {
            r.insert("dialogue_speaker", line.speaker.into());
            r.insert("dialogue_native", line.native_dialogue.is_some().into());
            if let Some(n) = &line.native_dialogue {
                r.insert("dialogue_control", n.control.as_str().into());
            }
        }
        if let Some(camp) = &self.camp {
            r.insert("node", camp.node_id().into());
        }
        if let Some(st) = &self.st {
            r.insert("turn", st.turn.into());
            r.insert("native_round", st.native_round_counter.into());
            let view = &st.native_map_view_state;
            r.insert(
                "view",
                AuditValue::Struct(vec![
                    ("CameraX", view.camera_x.into()),
                    ("CameraY", view.camera_y.into()),
                    ("CursorX", view.cursor_x.into()),
                    ("CursorY", view.cursor_y.into()),
                    ("VisibleCursorX", view.visible_cursor_x.into()),
                    ("VisibleCursorY", view.visible_cursor_y.into()),
                ]),
            );
            let units = st
                .units
                .iter()
                .map(|u| {
                    AuditValue::Map(AuditRow::from([
                        ("acted", u.acted.into()),
                        ("attack_max", u.atk_max.into()),
                        ("attack_min", u.atk_min.into()),
                        ("battle_fig", u.battle_fig.into()),
                        ("camp", u.camp.0.into()),
                        ("command_ids", AuditValue::ints(u.native_command_ids())),
                        ("exp", u.exp.into()),
                        ("hp", u.hp.into()),
                        ("lv", u.lv.into()),
                        ("mp", u.mp.into()),
                        ("name", u.name.as_str().into()),
                        ("native_identity", u.native_identity.into()),
                        ("on_field", u.on_field.into()),
                        (
                            "raw",
                            AuditValue::Struct(vec![
                                ("X", u.native_map_presentation.x.into()),
                                ("Y", u.native_map_presentation.y.into()),
                                ("Pose", u.native_map_presentation.pose.into()),
                                ("Motion", u.native_map_presentation.motion.into()),
                            ]),
                        ),
                        ("x", u.x.into()),
                        ("y", u.y.into()),
                    ]))
                })
                .collect();
            r.insert("units", AuditValue::Array(units));
        }
        if let Some(sel) = self.sel {
            let name = self.st.as_ref().and_then(|st| st.units.get(sel)).map(|u| u.name.clone()).unwrap_or_default();
            r.insert("selected", name.into());
            r.insert("selection_origin", AuditValue::point(self.sel_orig_x, self.sel_orig_y));
        }
        if let Some(s) = &self.native_system_info_ui {
            r.insert("system_info_phase", s.phase.as_str().into());
            r.insert("system_info_frame", s.frame.into());
            r.insert("system_info_owner", format!("{s:p}").into());
            r.insert("system_info_values", audit_system_info_input(&s.input));
            if let Ok(regions) = fdother::native_system_info_regions(&s.phase, s.frame) {
                let regions = regions
                    .iter()
                    .map(|region| {
                        let source = region.source;
                        AuditValue::Struct(vec![
                            (
                                "Source",
                                AuditValue::Struct(vec![
                                    ("Min", AuditValue::image_point(source.min_x, source.min_y)),
                                    ("Max", AuditValue::image_point(source.max_x, source.max_y)),
                                ]),
                            ),
                            ("Destination", AuditValue::image_point(region.destination.0, region.destination.1)),
                        ])
                    })
                    .collect();
                r.insert("system_info_regions", AuditValue::Array(regions));
            }
            r.insert("system_info_text_index", s.text_index.into());
        }
        r.insert("next_player_index", self.native_next_player_index.into());
        r.insert("system_end_turn_confirm", self.native_system_end_turn_confirm.into());
        r.insert(
            "player_focus",
            match self.native_player_focus {
                Some(cell) => AuditValue::image_point(cell.x, cell.y),
                None => AuditValue::Null,
            },
        );
        if let Some(s) = self.native_system_end_turn_ui.as_ref()
            && let Some(treasure) = &s.treasure
        {
            r.insert("treasure_prompt", true.into());
            r.insert("treasure_choice", self.native_system_end_turn_confirm.into());
            r.insert("treasure_ack", treasure.await_ack.into());
        }
        if let Some(s) = &self.native_player_status {
            r.insert("player_status_phase", s.phase.as_str().into());
        }
        let mut line = String::new();
        if !AuditValue::Map(r).write_json(&mut line) {
            return;
        }
        line.push('\n');
        let Ok(mut f) = open_input_audit_file(&path) else {
            return;
        };
        let _ = f.write_all(line.as_bytes());
    }

    /// Go 讀 `j.actor.BattleFig`、`j.target.BattleFig`：`UnitIdx` 指向 `self.st` 的單位。
    /// Go 的指標不會是 nil；找不到單位時寫 `null`，不捏造數值。
    fn audit_battle_fig(&self, unit: Option<UnitIdx>) -> AuditValue {
        match unit.and_then(|i| self.st.as_ref().and_then(|st| st.units.get(i))) {
            Some(u) => u.battle_fig.into(),
            None => AuditValue::Null,
        }
    }

    /// 指令 1、2、3、5、6、7、8 的表演 job 共用的稽核欄位：目標取 `plan.Results[0].Target`。
    fn audit_damage_command(
        &self,
        r: &mut AuditRow,
        command_id: i64,
        owner: String,
        actor: Option<UnitIdx>,
        plan: Option<&battle::NativeCommandDamagePlan>,
        frame: i64,
        pulse_black: bool,
    ) {
        r.insert("command_id", command_id.into());
        r.insert("command_owner", owner.into());
        r.insert("command_actor_fig", self.audit_battle_fig(actor));
        if let Some(target) = plan.and_then(|plan| plan.results.first()).and_then(|result| result.target) {
            r.insert("command_target_fig", self.audit_battle_fig(Some(target)));
        }
        r.insert("command_frame", frame.into());
        r.insert("command_pulse_black", pulse_black.into());
    }
}

impl Game {
    /// Go `recordInputAuditState` 中設施轉場的呈現紀錄（`input_audit_trace.go:303..:366`）：成功演出、服務選單、確認、回覆、
    /// 教會確認與清單。每一項只在對應的 HD 繪製實際成功之後（`last_draw` 有值）才寫，忠實模式與原版畫面沒有這些欄位。
    ///
    /// 簽名改寫：Go 的 `job` 欄是工作指標的 `%p`；Rust 同樣寫工作位址（工作由 `Game` 擁有，位址在工作存活期間不變）。
    pub(super) fn insert_facility_transition_audit(&self, r: &mut AuditRow) {
        for slot in [FacilityJobSlot::Shop, FacilityJobSlot::Class] {
            let Some(job) = self.facility_job(slot) else {
                continue;
            };
            let Some(first) = job.timeline.first().and_then(|step| step.facility_success.as_ref()) else {
                continue;
            };
            let Some(d) = first.presentation.as_ref() else {
                continue;
            };
            let Some(drawn) = d.last_draw() else {
                continue;
            };
            let Some(step) = usize::try_from(drawn.frame).ok().and_then(|i| job.timeline.get(i)) else {
                continue;
            };
            let Some(step) =
                step.facility_success.as_ref().filter(|s| s.presentation.as_ref().is_some_and(|p| Arc::ptr_eq(p, d)))
            else {
                continue;
            };
            r.insert(
                "facility_success_presented",
                AuditValue::Map(AuditRow::from([
                    ("owner", d.owner.as_str().into()),
                    ("resource", d.resource.into()),
                    ("variant", d.variant.into()),
                    ("presented_frame", drawn.frame.into()),
                    ("animation_entry", drawn.choice_frame.into()),
                    ("white_delta", step.delta.into()),
                    ("interface_hd", drawn.interface_hd.into()),
                    ("art_hd", drawn.art_hd.into()),
                    ("rolling", job.gold_text.is_some().into()),
                ])),
            );
        }
        let menu = self
            .native_shop_ui_job
            .as_ref()
            .and_then(|job| job.service_menu.as_deref())
            .into_iter()
            .chain(self.native_church_ui_job.as_ref().and_then(|job| job.service_menu.as_deref()))
            .last();
        if let Some(d) = menu
            && let Some(drawn) = d.last_draw.as_ref()
        {
            r.insert(
                "facility_service_menu_presented",
                AuditValue::Map(AuditRow::from([
                    ("owner", d.owner.as_str().into()),
                    ("variant", d.variant.into()),
                    ("resource", d.resource.into()),
                    ("closing", d.closing.into()),
                    ("presented_frame", drawn.frame.into()),
                    ("phase", drawn.phase.as_str().into()),
                    ("interface_hd", drawn.interface_hd.into()),
                    ("art_hd", drawn.art_hd.into()),
                    ("live_job", true.into()),
                ])),
            );
        }
        for slot in [FacilityJobSlot::Class, FacilityJobSlot::Shop] {
            let Some(job) = self.facility_job(slot) else {
                continue;
            };
            let Some(d) = job.church_confirmation.as_ref() else {
                continue;
            };
            let Some(drawn) = d.last_draw.as_ref() else {
                continue;
            };
            // The active owner's last actual Draw can precede this Update.
            let record = AuditRow::from([
                ("job", format!("{job:p}").into()),
                ("owner", d.owner.as_str().into()),
                ("mode", d.mode.as_str().into()),
                ("variant", d.variant.into()),
                ("resource", d.resource.into()),
                ("kind", d.kind.as_str().into()),
                ("closing", (d.kind != "opening" && !d.pane_opening).into()),
                ("presented_frame", drawn.frame.into()),
                ("phase", drawn.phase.as_str().into()),
                ("choice_frame", drawn.choice_frame.into()),
                ("interface_hd", drawn.interface_hd.into()),
                ("art_hd", drawn.art_hd.into()),
                ("live_job", (FacilityJobSlot::of_owner(&d.owner) == Some(slot)).into()),
            ]);
            r.insert("facility_confirmation_presented", AuditValue::Map(record.clone()));
            if d.pane_opening || d.kind == "pane_closing" {
                r.insert("facility_reply_presented", AuditValue::Map(record.clone()));
            }
            if d.owner == "church" {
                r.insert("church_confirmation_presented", AuditValue::Map(record));
            }
        }
        if let Some(plan) = self.facility_list_roster_hd.as_ref()
            && let Some(active) = self.active_facility_list_job(&plan.owner)
            && let Some(d) = active.facility_list.as_ref()
            && d.id == plan.id
        {
            // Update may already have advanced the acknowledged job. This is the
            // explicit last Draw, not a claim about a simultaneous GPU screenshot.
            r.insert(
                "facility_list_presented",
                AuditValue::Map(AuditRow::from([
                    ("job", format!("{active:p}").into()),
                    ("owner", d.owner.as_str().into()),
                    ("mode", d.mode.as_str().into()),
                    ("variant", d.variant.into()),
                    ("closing", d.closing.into()),
                    ("presented_frame", plan.frame.into()),
                    ("live_job", true.into()),
                    ("rect", AuditValue::ints([plan.clip.min.x, plan.clip.min.y, plan.clip.max.x, plan.clip.max.y])),
                ])),
            );
        }
    }
}

/// Go `campaign.NativeSystemInfoInput`（沒有 json 標籤）：`Lines` 的 nil 與空切片 Rust 分不出來，空的寫 `[]`。
fn audit_system_info_input(input: &campaign::NativeSystemInfoInput) -> AuditValue {
    AuditValue::Struct(vec![
        ("RawChapter", input.raw_chapter.into()),
        ("RawRound", input.raw_round.into()),
        ("Currency", input.currency.into()),
        ("RawCampCounts", AuditValue::ints(input.raw_camp_counts)),
        ("Lines", AuditValue::Array(input.lines.iter().map(|line| AuditValue::ints(line.iter().copied())).collect())),
    ])
}

/// Go：`os.OpenFile(path, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0600)`。
fn open_input_audit_file(path: &std::ffi::OsStr) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options.open(path)
}

#[cfg(test)]
#[path = "input_audit_trace/input_audit_trace_test.rs"]
mod input_audit_trace_test;

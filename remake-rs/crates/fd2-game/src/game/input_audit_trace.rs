//! Go 來源：`remake/cmd/fd2/input_audit_trace.go`（571 行）。
//!
//! 唯讀的輸入稽核觀測器：設了 `FD2_INPUT_AUDIT_LOG` 時，有輸入的幀（或每 `FD2_INPUT_AUDIT_INTERVAL`
//! 幀）追加一行 JSON。回放工具靠它等真實的 node／turn 邊界，不依賴固定延遲。
//!
//! 稽核列用 [`AuditValue`] 組成：Go 以 `map[string]any` 寫，`encoding/json` 把 map 的鍵依位元組排序、
//! 結構（沒有 json 標籤）依宣告順序、nil 切片寫 `null`、空切片寫 `[]`、`float64` 用最短寫法。這裡的
//! 型別把這幾點固定下來，輸出的位元組與 Go 同形（`BTreeMap` 保證鍵序，不依賴 serde_json 的 feature）。
//!
//! # HD 欄位
//!
//! Go 的 HD 欄位全部寫出（[`Game::insert_hd_audit`] 與各指令區塊後的 `audit_hd_frame`）：`hd_theme`、`hd_texture_quality`、
//! `hd_map_texture_quality`、`command_phase`、`command_source_layers`、`hd_timed_dialogue`、`hd_timed_phase`、`hd_timed_index`、
//! `hd_battle`、`battle_hd_camera_active`、`battle_hd_impact_extra_ms`、`battle_body_job`、`battle_phase`、
//! `battle_source_layers`、`hd_world*`、`hd_heal_overlays`、`facility_money_presented`、`gold_roll_*`、`panel_transition`、
//! `hd_text_runs`、`hd_gold_dialogue_rects`、`hd_overlay_*`、`movement_panel_presented`、`system_info_hd`、
//! `system_info_picture_sha256`、`system_info_captions`、`system_info_lines`、`hd_opening`。
//! 設施轉場的 `facility_success_presented`、`facility_service_menu_presented`、`facility_confirmation_presented`、
//! `facility_reply_presented`、`church_confirmation_presented`、`facility_list_presented`（#330 第五片）由
//! [`Game::insert_facility_transition_audit`] 寫入；它們只在 HD 繪製成功（`last_draw` 有值）時才出現，忠實模式沒有這些欄位。
//! 對應的 Go 輔助函式 `physicalBattleAuditSources` 與 `modernBattleAuditLayers` 是 `physical_battle_audit_sources`、
//! `audit_battle_layers`。
//!
//! # 與 Go 不同的地方（KNOWN_DIFFERENCES）
//!
//! - `audit-money-presented`：Go 只在 `DrawFinalScreen` 真的畫了金幣面板之後才寫 `facility_money_presented`
//!   （`presented` 旗標）。Rust 的圖層建構只有 `&self`，不回寫旗標，`money` 有值就寫（外殼每幀都消費圖層）。
//! - `audit-hd-world-gate`：Go 的 `hd_world` 比對 `modernHDMapGPU.Theme == modernStoryPortraits`；Rust 的 HD 地圖合成器
//!   在換主題時一併丟棄（`clear_modern_theme_view`），所以只看合成器是否存在。戰鬥合成器改比主題序號（`modern_theme_token`）。
//! - `audit-lines-nil`：`system_info_lines` 的內層切片在 Go 可以是 nil（寫 `null`），Rust 的 `Vec` 分不出 nil 與空，空的寫 `[]`。
//! - `audit-cmd29-clone`：指令 24、29 的 `modernFrame()` 在 Rust 回傳新建的畫格（Go 是指標），稽核每次呼叫重建一份。

use super::modern_opening::{OpeningArchive, OpeningSource};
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
    pub(crate) fn write_json(&self, out: &mut String) -> bool {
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
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd1_presentation {
            self.audit_damage_command(&mut r, 1, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd2_presentation {
            self.audit_damage_command(&mut r, 2, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd3_presentation {
            self.audit_damage_command(&mut r, 3, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd6_presentation {
            self.audit_damage_command(&mut r, 6, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd7_presentation {
            self.audit_damage_command(&mut r, 7, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd8_presentation {
            self.audit_damage_command(&mut r, 8, format!("{j:p}"), j.actor, j.plan.as_ref(), j.frame, j.pulse_black);
            audit_hd_frame(&mut r, j.modern_frame_ref());
        }
        if let Some(j) = &self.native_cmd24_presentation {
            r.insert("command_id", 24.into());
            r.insert("command_owner", format!("{j:p}").into());
            r.insert("command_actor_fig", self.audit_battle_fig(j.actor));
            r.insert("command_target_fig", self.audit_battle_fig(j.target));
            r.insert("command_frame", j.frame.into());
            audit_hd_frame(&mut r, j.modern_frame().as_ref());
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
            // Go `modernFrame()`：指令 28 的序列先於分割打擊。
            match &j.command28 {
                Some(sequence) => {
                    let frame = usize::try_from(sequence.index).ok().and_then(|index| sequence.frames.get(index));
                    audit_hd_frame(&mut r, frame);
                }
                None => audit_hd_frame(&mut r, j.modern_frame().as_ref()),
            }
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
            audit_hd_frame(&mut r, j.modern_frame_ref());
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
            if let Some(body) = &scene.body {
                r.insert("battle_hd_impact_extra_ms", body.hd_extra_millis.into());
            }
            r.insert("battle_owner", format!("{scene:p}").into());
            r.insert("battle_actor_fig", scene.actor_battle_fig.into());
            r.insert("battle_target_fig", scene.target_battle_fig.into());
            if let Some((job, phase, layers)) = physical_battle_audit_sources(scene) {
                r.insert("battle_body_job", job.into());
                r.insert("battle_phase", phase.into());
                r.insert("battle_source_layers", layers);
            }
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
        self.insert_hd_audit(&mut r);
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
            r.insert("system_info_hd", s.hd_presented.into());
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
            if let Some(hd) = &s.hd {
                r.insert("system_info_picture_sha256", audit_hex(&hd.digest).into());
                r.insert(
                    "system_info_captions",
                    AuditValue::Array(hd.captions.iter().map(|c| c.as_str().into()).collect()),
                );
                let lines =
                    hd.lines.iter().map(|line| AuditValue::Array(line.iter().map(|l| l.as_str().into()).collect()));
                r.insert("system_info_lines", AuditValue::Array(lines.collect()));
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

/// Go `modernBattleAuditLayers`（`input_audit_trace.go:552`）：沒有來源（nil 指標）寫 `null`，有來源逐層寫一列
/// （鍵依位元組排序），`clip` 是 `*image.Rectangle`（nil 寫 `null`），打包著色層另有 `packed_shader`、`packed_colours`。
fn audit_battle_layers(sources: Option<&ModernHDBattleSources>) -> AuditValue {
    let Some(sources) = sources else {
        return AuditValue::Null;
    };
    let layers = sources.layers.iter().map(|layer| {
        let mut entry = AuditRow::from([
            ("archive", layer.archive.as_str().into()),
            ("resource", layer.resource.into()),
            ("frame", layer.index.into()),
            ("x", (layer.frame.x + layer.dx).into()),
            ("y", (layer.frame.y + layer.dy).into()),
            ("width", layer.frame.width.into()),
            ("height", layer.frame.height.into()),
            ("fill", layer.fill.into()),
            ("clip", layer.clip.map_or(AuditValue::Null, audit_rectangle)),
        ]);
        if layer.packed_shader != 0 {
            entry.insert("packed_shader", layer.packed_shader.into());
            entry.insert("packed_colours", AuditValue::ints(layer.packed_colours.iter().map(|&v| i64::from(v))));
        }
        AuditValue::Map(entry)
    });
    AuditValue::Array(layers.collect())
}

/// Go `image.Rectangle`（沒有 json 標籤）：`{"Min":{"X":…,"Y":…},"Max":{…}}`。
fn audit_rectangle(r: Rectangle) -> AuditValue {
    AuditValue::Struct(vec![
        ("Min", AuditValue::image_point(r.min.x, r.min.y)),
        ("Max", AuditValue::image_point(r.max.x, r.max.y)),
    ])
}

/// Go `[4]int{Min.X, Min.Y, Max.X, Max.Y}`。
fn audit_corners(r: Rectangle) -> AuditValue {
    AuditValue::ints([r.min.x, r.min.y, r.max.x, r.max.y])
}

/// Go 的 `fmt.Sprintf("%x", ...)`：小寫十六進位。
fn audit_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Go `fmt.Sprintf("%x", sha256.Sum256(pix))`。
fn audit_sha256(pix: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    audit_hex(&Sha256::digest(pix))
}

/// 各指令區塊的 `if frame := j.modernFrame(); frame != nil { r["command_phase"], r["command_source_layers"] = … }`。
fn audit_hd_frame(r: &mut AuditRow, frame: Option<&NativeCompoundPresentedFrame>) {
    if let Some(frame) = frame {
        r.insert("command_phase", frame.hd_phase.as_str().into());
        r.insert("command_source_layers", audit_battle_layers(frame.hd_sources.as_ref()));
    }
}

/// Go `physicalBattleAuditSources`（`input_audit_trace.go:537`）：只讀目前的工作，不表示 GPU 已呈現，也不推進時鐘或預載圖源。
/// 回傳 `(工作序號, 階段, 來源層)`；Go 的 `-1` 對應 `None`。工作沒有 HD 來源時來源層是 `null`。
fn physical_battle_audit_sources(scene: &NativePhysicalScene) -> Option<(i64, String, AuditValue)> {
    let body = scene.body.as_ref()?;
    if scene.prelude_frame < scene.prelude_images.len() as i64 || body.index < 0 {
        return None;
    }
    let job = body.jobs.get(usize::try_from(body.index).ok()?)?;
    Some((body.index, job.hd_phase.clone(), audit_battle_layers(job.hd_sources.as_ref())))
}

impl Game {
    /// Go `modernOpeningSource`（`modern_hd_opening.go:267`）：目前開場畫面要用的 HD 圖組。
    fn modern_opening_source(&self) -> OpeningSource {
        let source = |source_archive, source_resource| OpeningSource { source_archive, source_resource };
        let default = source(OpeningArchive::Fdother, 7);
        if self.title_phase != "cutscene" {
            return default;
        }
        let Some(step) = usize::try_from(self.cut_idx).ok().and_then(|index| CUT_SCRIPT.get(index)) else {
            return default;
        };
        match step.kind.as_str() {
            "publisher" => source(OpeningArchive::Fdother, 74),
            "static" => source(OpeningArchive::Fdother, [100, 75].get(step.res as usize).copied().unwrap_or(7)),
            "scroll" | "hold" | "redfade" => source(OpeningArchive::Fdother, 69),
            "afm" => source(OpeningArchive::Ani, step.res as u16),
            _ => default,
        }
    }

    /// Go `modernOpeningEnabled`（`modern_hd_opening.go:303`）。`modern_opening` 是主題的 `openingHD`。
    pub(crate) fn modern_opening_enabled(&self) -> bool {
        let Some(opening) = &self.modern_opening else {
            return false;
        };
        self.modern_story_portraits.is_some()
            && self.title_assets.is_some()
            && !self.help_visible
            && !self.startup_blocked
            && matches!(self.title_phase.as_str(), "cutscene" | "menu")
            && !opening.rejected(self.modern_opening_source())
    }

    /// Go `recordInputAuditState` 裡不屬於指令區塊的 HD 欄位（`input_audit_trace.go:61`..`:418`）。各欄位只讀目前的
    /// 呈現狀態；Go 在 `Update` 之前的最後一次 `Draw` 留下的 `modernHDText`、`modernHDMapPresented` 等，Rust 同樣留在 `Game`。
    fn insert_hd_audit(&self, r: &mut AuditRow) {
        r.insert("hd_theme", self.modern_story_portraits.as_ref().is_some_and(|set| set.has_hd).into());
        r.insert("hd_texture_quality", self.player_hd_quality.name().into());
        if let Some(gpu) = &self.modern_hd_map_gpu {
            r.insert("hd_map_texture_quality", gpu.quality.name().into());
        }
        r.insert("hd_timed_dialogue", self.modern_hd_timed_dialogue_visible.into());
        if self.modern_hd_timed_dialogue_visible {
            r.insert("hd_timed_phase", i64::from(self.modern_hd_timed_dialogue_phase.0).into());
            r.insert("hd_timed_index", self.modern_hd_timed_dialogue_index.into());
        }
        let hd_battle = self.modern_hd_battle_visible
            && self.modern_hd_battle_gpu.as_ref().is_some_and(|gpu| gpu.theme == self.modern_theme_token());
        r.insert("hd_battle", hd_battle.into());
        if hd_battle && let Some(gpu) = &self.modern_hd_battle_gpu {
            r.insert("battle_hd_camera_active", gpu.camera_active.into());
        }
        let hd_world = self.modern_hd_world_visible && self.modern_hd_map_gpu.is_some();
        r.insert("hd_world", hd_world.into());
        if hd_world && let Some(frame) = &self.modern_hd_map_presented {
            self.insert_hd_world_audit(r, frame);
        }
        if let Some(text) = &self.modern_hd_text
            && let Some(d) = &text.money
        {
            r.insert(
                "facility_money_presented",
                AuditValue::Map(AuditRow::from([
                    ("owner", d.owner.as_str().into()),
                    ("variant", d.variant.into()),
                    ("resource", d.resource.into()),
                    ("rect", audit_corners(FACILITY_MONEY_RECT)),
                    ("digit_window", audit_corners(FACILITY_MONEY_DIGITS)),
                    ("interface_hd", true.into()),
                    ("art_hd", d.art_hd.into()),
                    ("rolling", d.rolling.into()),
                ])),
            );
        }
        if let Some(job) = &self.native_shop_ui_job
            && let Some(gold) = &job.gold_text
            && !job.timeline.is_empty()
        {
            let (index, _) = job.timeline_position();
            r.insert("gold_roll_job", format!("{job:p}").into());
            r.insert("gold_roll_index", index.into());
            if let Some(window) = gold.windows.get(index) {
                r.insert("gold_roll_rows", AuditValue::ints(window.rows));
            }
            r.insert("gold_roll_credit", gold.credit.into());
        }
        // Go 依序檢查三個來源，後面的覆蓋前面的。
        if let Some(text) = &self.native_item_panel_text
            && (self.item_closing || self.item_anim_step < 11)
        {
            let index = if self.item_closing { self.item_anim_step } else { 11 - self.item_anim_step };
            r.insert(
                "panel_transition",
                AuditValue::Map(AuditRow::from([
                    ("domain", "item".into()),
                    ("job", format!("{text:p}").into()),
                    ("kind", "item".into()),
                    ("index", index.into()),
                    ("closing", self.item_closing.into()),
                ])),
            );
        }
        if let Some(job) = &self.native_class_ui_job
            && let Some(text) = &job.status_text
            && job.frame < job.frames.len() as i64
        {
            r.insert(
                "panel_transition",
                AuditValue::Map(AuditRow::from([
                    ("domain", "church".into()),
                    ("job", format!("{job:p}").into()),
                    ("kind", i64::from(text.kind.0).into()),
                    ("index", job.frame.into()),
                    ("identity", self.church_status_id.into()),
                ])),
            );
        }
        if let Some(s) = &self.native_player_status
            && let Some(text) = &s.text
            && !s.frames.is_empty()
        {
            r.insert(
                "panel_transition",
                AuditValue::Map(AuditRow::from([
                    ("domain", "battle".into()),
                    ("job", format!("{text:p}").into()),
                    ("kind", i64::from(text.kind.0).into()),
                    ("index", s.frame.into()),
                ])),
            );
        }
        if let Some(text) = &self.modern_hd_text {
            r.insert("hd_text_runs", text.runs.len().into());
            // Go `var frames [][4]int`：沒有金框時是 nil，寫 `null`。
            let frames: Vec<AuditValue> = text
                .panels
                .iter()
                .filter(|panel| panel.gold)
                .map(|panel| {
                    let physical = if rect_empty(&panel.physical_rect) {
                        let (min, max) = (panel.rect.min, panel.rect.max);
                        rect(min.x * 6, min.y * 6, max.x * 6, max.y * 6)
                    } else {
                        panel.physical_rect
                    };
                    audit_corners(physical)
                })
                .collect();
            r.insert(
                "hd_gold_dialogue_rects",
                if frames.is_empty() { AuditValue::Null } else { AuditValue::Array(frames) },
            );
        }
        if let Some(overlay) = &self.modern_hd_overlay {
            let area = overlay.rect;
            r.insert(
                "hd_overlay_rect",
                AuditValue::ints([area.min.x, area.min.y, area.max.x - area.min.x, area.max.y - area.min.y]),
            );
            r.insert("hd_overlay_mirrored", overlay.mirror_x.into());
        }
        if let Some(drawn) = &self.movement_panel_draw {
            r.insert(
                "movement_panel_presented",
                AuditValue::Map(AuditRow::from([
                    ("interface_hd", drawn.hd.into()),
                    ("art_hd", drawn.art_hd.into()),
                    ("rect", audit_rectangle(drawn.rect)),
                    ("source_key", drawn.key.as_str().into()),
                ])),
            );
        }
        r.insert("hd_opening", self.modern_opening_enabled().into());
    }

    /// `hd_world` 為真且有最近呈現的世界畫格時的欄位（`input_audit_trace.go:243`..`:281`）。
    fn insert_hd_world_audit(&self, r: &mut AuditRow, frame: &ModernHDMapFrame) {
        r.insert("hd_world_frame", self.modern_hd_map_presented_frame.into());
        let units = frame
            .units
            .iter()
            .map(|unit| {
                AuditValue::Map(AuditRow::from([
                    ("group", unit.group.into()),
                    ("frame", unit.frame.into()),
                    ("rect", audit_corners(unit.rect)),
                    ("work_offset", unit.work_offset.into()),
                    ("palette_band", unit.palette_band.into()),
                ]))
            })
            .collect();
        r.insert("hd_world_units", AuditValue::Array(units));
        let drawn = |frame: i64, area: Rectangle, pix: &[u8]| {
            AuditValue::Map(AuditRow::from([
                ("frame", frame.into()),
                ("rect", audit_corners(area)),
                ("rgba_sha256", audit_sha256(pix).into()),
            ]))
        };
        let terrain = frame.terrain.iter().map(|tile| drawn(tile.frame, tile.rect, &tile.image.pix)).collect();
        r.insert("hd_world_terrain", AuditValue::Array(terrain));
        let foreground: Vec<AuditValue> = frame
            .foreground
            .iter()
            .filter_map(|layer| layer.hd_image.as_ref().map(|image| drawn(layer.source_frame, layer.rect, &image.pix)))
            .collect();
        r.insert("hd_world_terrain_foreground", foreground.len().into());
        r.insert("hd_world_terrain_foreground_draws", AuditValue::Array(foreground));
        if self.native_heal_presentation.is_some() {
            let overlays = frame
                .overlays
                .iter()
                .map(|layer| {
                    // Go 對 `layer.Image.Pix` 取值，沒有圖會 panic；Rust 寫 `null` 而不捏造雜湊。
                    let hash = layer.image.as_ref().map_or(AuditValue::Null, |image| audit_sha256(&image.pix).into());
                    AuditValue::Map(AuditRow::from([
                        ("entry", layer.entry.into()),
                        ("rect", audit_corners(layer.rect)),
                        ("rgba_sha256", hash),
                    ]))
                })
                .collect();
            r.insert("hd_heal_overlays", AuditValue::Array(overlays));
        }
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
fn open_input_audit_file(path: &std::ffi::OsStr) -> std::io::Result<fd2_formats::vfs::File> {
    let mut options = fd2_formats::vfs::OpenOptions::new();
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

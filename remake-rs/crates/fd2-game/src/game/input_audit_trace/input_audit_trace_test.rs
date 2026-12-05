//! `input_audit_trace.go` 的測試。Go 來源：`input_audit_trace_test.go`；另補重製端測試。
//!
//! Go 以 `t.Setenv` 設環境變數；Rust 工作區禁止 `unsafe`，所以環境變數相關的測試用 `f_child_env` 在子行程裡
//! 重跑（見 `save/f_test_env.rs`）。

use super::*;
use crate::go_ebiten_keys::{KEY_ARROW_UP, KEY_ENTER};

fn read_rows(path: &std::path::Path) -> Vec<serde_json::Value> {
    let data = std::fs::read_to_string(path).unwrap();
    data.lines().map(|line| serde_json::from_str(line).expect("每行都是合法 JSON")).collect()
}

fn battle_game() -> Game {
    let mut st = battle::State::default();
    st.w = 4;
    st.h = 3;
    st.turn = 2;
    st.native_round_counter = 5;
    let mut hero = battle::Unit::default();
    (hero.name, hero.x, hero.y, hero.hp, hero.mp, hero.lv, hero.exp) = ("亞雷斯".into(), 1, 2, 30, 4, 3, 12.5);
    (hero.camp, hero.acted, hero.on_field, hero.battle_fig, hero.atk_min, hero.atk_max) =
        (battle::OWN, false, true, 7, 1, 2);
    hero.native_command_mask[0] = 0b101;
    let mut foe = battle::Unit::default();
    (foe.name, foe.camp, foe.on_field) = ("獸人 <A&B>".into(), battle::ENEMY, true);
    st.units = vec![hero, foe];
    let camp = campaign::Runner { cur: "ch01_battle".into(), ..Default::default() };
    Game {
        st: Some(st),
        camp: Some(camp),
        cur_x: 3,
        cur_y: 1,
        cam_x: 1.0,
        cam_y: 0.25,
        gold: 200,
        ..Default::default()
    }
}

/// Go：`input_audit_trace_test.go:12` `TestInputAuditTracksDeathRewardMessageOwner`
#[test]
fn test_input_audit_tracks_death_reward_message_owner() {
    let Some(dir) = f_child_env(module_path!(), "test_input_audit_tracks_death_reward_message_owner", |dir| {
        vec![("FD2_INPUT_AUDIT_LOG", dir.join("audit.jsonl").into()), ("FD2_INPUT_AUDIT_INTERVAL", "1".into())]
    }) else {
        return;
    };
    struct State {
        name: &'static str,
        ui: bool,
        message: bool,
        job: Option<fn() -> NativeClassUIJob>,
        wait: bool,
    }
    let states = [
        State { name: "idle", ui: false, message: false, job: None, wait: false },
        State { name: "other-modal", ui: true, message: false, job: None, wait: false },
        State { name: "opening", ui: true, message: true, job: Some(NativeClassUIJob::default), wait: false },
        State { name: "await-ack", ui: true, message: true, job: None, wait: true },
        State {
            name: "closing",
            ui: true,
            message: true,
            job: Some(|| NativeClassUIJob {
                frames: vec![vec![1], vec![2]],
                restore: vec![3],
                frame: 1,
                drawn: true,
                timeline: vec![NativeClassUITimelineStep::default()],
                elapsed: GoDuration(1_000_000_000),
                ..Default::default()
            }),
            wait: false,
        },
        State { name: "released", ui: false, message: false, job: None, wait: false },
    ];
    let mut g = Game { gold: 200, ..Default::default() };
    for (i, state) in states.iter().enumerate() {
        g.frame = i as i64;
        g.native_system_end_turn_ui = state.ui.then(|| {
            Box::new(NativeSystemEndTurnUIState {
                reward_message: state
                    .message
                    .then(|| NativeDeathRewardMessageState { await_ack: state.wait, ..Default::default() }),
                ..Default::default()
            })
        });
        g.native_class_ui_job = state.job.map(|make| make());
        g.record_input_audit_state();
        assert!(
            g.native_system_end_turn_ui.is_some() == state.ui
                && g.native_class_ui_job.is_some() == state.job.is_some()
                && g.native_death_reward_message_awaiting_key() == state.wait
                && g.gold == 200,
            "{}: observation changed the reward owner",
            state.name
        );
    }
    let rows = read_rows(&dir.join("audit.jsonl"));
    assert_eq!(rows.len(), states.len(), "audit rows = {}, want {}", rows.len(), states.len());
    for (row, state) in rows.iter().zip(&states) {
        let active = state.ui && state.message;
        assert!(
            row["death_reward_message"] == active
                && row["death_reward_message_wait"] == state.wait
                && row["class_ui_job"] == state.job.is_some(),
            "{}: message={} wait={} job={}, want {active}/{}/{}",
            state.name,
            row["death_reward_message"],
            row["death_reward_message_wait"],
            row["class_ui_job"],
            state.wait,
            state.job.is_some()
        );
        assert!(row["system_end_turn_ui"] == state.ui, "{}: wrong system owner observation", state.name);
        if let Some(make) = state.job {
            let job = make();
            assert!(
                row["class_ui_frame"] == job.frame
                    && row["class_ui_frames"] == job.frames.len()
                    && row["class_ui_restore_length"] == job.restore.len()
                    && row["class_ui_drawn"] == job.drawn
                    && row["class_ui_timeline_steps"] == job.timeline.len()
                    && row["class_ui_elapsed_ns"] == job.elapsed.0,
                "{}: wrong class UI observation: {row}",
                state.name
            );
        }
    }
}

/// 重製端新增，Go 沒有對應：有戰場的 Game 呼叫兩次，有按鍵那次寫一行；沒有輸入、frame 又不是
/// 間隔倍數那次略過。檔案是一行合法 JSON，含單位、node 與按下的鍵（Ebiten 數值）；再補一次間隔倍數的
/// 幀，確認沒有按鍵時 `keys` 是 `null`（Go nil 切片）。
#[test]
fn input_audit_writes_a_row_only_for_input_or_interval_frames() {
    let Some(dir) = f_child_env(module_path!(), "input_audit_writes_a_row_only_for_input_or_interval_frames", |dir| {
        vec![("FD2_INPUT_AUDIT_LOG", dir.join("audit.jsonl").into()), ("FD2_INPUT_AUDIT_INTERVAL", "7".into())]
    }) else {
        return;
    };
    let path = dir.join("audit.jsonl");
    let mut g = battle_game();
    let before = (g.frame, g.cur_x, g.cur_y, g.gold, g.st.as_ref().map(|st| st.units.len()));
    g.frame = 3;
    g.tick_input = TickInput {
        pressed: [Key::Enter, Key::ArrowUp].into(),
        held: [Key::Enter, Key::ArrowUp].into(),
        press_duration: [(Key::Enter, 1), (Key::ArrowUp, 1)].into(),
        ..Default::default()
    };
    g.record_input_audit_state();
    g.frame = 4;
    g.tick_input = TickInput::default();
    g.record_input_audit_state();
    let rows = read_rows(&path);
    assert_eq!(rows.len(), 1, "沒有輸入且 frame 不是間隔倍數的那一幀不該寫");
    let row = rows[0].as_object().unwrap();
    for key in ["frame", "keys", "units", "node", "cursor", "camera", "turn", "native_round", "view", "gold", "locale"]
    {
        assert!(row.contains_key(key), "缺少 {key}：{row:?}");
    }
    assert_eq!(row["frame"], 3);
    // 鍵依 Ebiten 數值遞增：Enter 在 ArrowUp 之後或之前由 Ebiten 數值決定。
    let mut want = vec![KEY_ENTER, KEY_ARROW_UP];
    want.sort_unstable();
    assert_eq!(row["keys"], serde_json::json!(want));
    assert_eq!(row["released_keys"], serde_json::Value::Null);
    assert_eq!(row["node"], "ch01_battle");
    assert_eq!((row["turn"].as_i64(), row["native_round"].as_i64()), (Some(2), Some(5)));
    assert_eq!(row["cursor"], serde_json::json!([3, 1]));
    assert_eq!(row["camera"], serde_json::json!([1, 0.25]));
    let units = row["units"].as_array().unwrap();
    assert_eq!(units.len(), 2);
    assert_eq!(units[0]["name"], "亞雷斯");
    assert_eq!(units[0]["exp"], 12.5);
    assert_eq!(units[0]["command_ids"], serde_json::json!([0, 2]));
    assert_eq!(units[0]["raw"], serde_json::json!({"X": 0, "Y": 0, "Pose": 0, "Motion": 0}));
    assert_eq!(units[1]["camp"], 2);
    assert_eq!(units[1]["name"], "獸人 <A&B>");
    assert_eq!(row["view"]["VisibleCursorX"], 0);
    // 稽核是唯讀觀測：不改任何遊戲狀態。
    assert_eq!(
        (before.1, before.2, before.3, before.4),
        (g.cur_x, g.cur_y, g.gold, g.st.as_ref().map(|st| st.units.len()))
    );
    // 間隔倍數的幀即使沒有輸入也寫，沒有按鍵時 keys 與 released_keys 是 null。
    g.frame = 14;
    g.record_input_audit_state();
    let rows = read_rows(&path);
    assert_eq!(rows.len(), 2);
    assert_eq!((&rows[1]["keys"], &rows[1]["frame"]), (&serde_json::Value::Null, &serde_json::json!(14)));
    // 檔案以 \n 結尾，每列一行。
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with('\n') && text.matches('\n').count() == 2);
    // HTML 字元照 Go `encoding/json` 跳脫。
    assert!(text.contains("\\u003cA\\u0026B\\u003e"), "{text}");
}

/// 重製端新增，Go 沒有對應：`FD2_INPUT_AUDIT_INTERVAL` 取 1 到 120，超出或不是整數就用 120；能力設定面板開著時
/// 即使是間隔倍數的幀也略過，但有按鍵時照寫。
#[test]
fn input_audit_interval_and_open_panels() {
    let Some(dir) = f_child_env(module_path!(), "input_audit_interval_and_open_panels", |dir| {
        vec![("FD2_INPUT_AUDIT_LOG", dir.join("audit.jsonl").into()), ("FD2_INPUT_AUDIT_INTERVAL", "999".into())]
    }) else {
        return;
    };
    let path = dir.join("audit.jsonl");
    let mut g = Game::default();
    for frame in [1, 60, 120, 121, 240] {
        g.frame = frame;
        g.record_input_audit_state();
    }
    let frames: Vec<i64> = read_rows(&path).iter().map(|row| row["frame"].as_i64().unwrap()).collect();
    assert_eq!(frames, [120, 240], "超出範圍的間隔用 120");
    g.balance_ui.open = true;
    g.frame = 360;
    g.record_input_audit_state();
    assert_eq!(read_rows(&path).len(), 2, "能力設定面板開著時，間隔幀不寫");
    g.tick_input = TickInput { pressed: [Key::Escape].into(), ..Default::default() };
    g.frame = 361;
    g.record_input_audit_state();
    let rows = read_rows(&path);
    assert_eq!(rows.len(), 3, "有按鍵時面板開著也寫");
    assert_eq!(rows[2]["balance_editor"]["open"], true);
}

/// 重製端新增，Go 沒有對應：`FD2_INPUT_AUDIT_LOG` 是空字串時什麼都不做，不建立任何檔案。
#[test]
fn input_audit_with_empty_log_variable_does_nothing() {
    let Some(dir) = f_child_env(module_path!(), "input_audit_with_empty_log_variable_does_nothing", |_dir| {
        vec![("FD2_INPUT_AUDIT_LOG", "".into()), ("FD2_INPUT_AUDIT_INTERVAL", "1".into())]
    }) else {
        return;
    };
    let g = Game { tick_input: TickInput { pressed: [Key::Enter].into(), ..Default::default() }, ..Default::default() };
    g.record_input_audit_state();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "不該建立任何檔案");
}

/// 重製端新增，Go 沒有對應：稽核值的 JSON 寫法照 Go `encoding/json`：map 依鍵排序、結構依宣告順序、
/// 整數值的浮點數不帶小數點、HTML 字元跳脫、nil 寫 `null`、非有限浮點數整列不寫。
#[test]
fn audit_value_writes_go_encoding_json_shape() {
    let mut row = AuditRow::new();
    row.insert("zeta", AuditValue::Float(1.0));
    row.insert("alpha", AuditValue::Struct(vec![("Y", 2.into()), ("X", 1.into())]));
    row.insert("mid", AuditValue::Map(AuditRow::from([("b", true.into()), ("a", AuditValue::Null)])));
    row.insert("text", "<&>\u{2028}\"".into());
    row.insert("list", AuditValue::ints([3, 1, 2]));
    row.insert("none", AuditValue::nil_ints(Vec::new()));
    row.insert("empty", AuditValue::ints(Vec::<i64>::new()));
    row.insert("small", AuditValue::Float(0.25));
    let mut out = String::new();
    assert!(AuditValue::Map(row.clone()).write_json(&mut out));
    assert_eq!(
        out,
        "{\"alpha\":{\"Y\":2,\"X\":1},\"empty\":[],\"list\":[3,1,2],\"mid\":{\"a\":null,\"b\":true},\"none\":null,\"small\":0.25,\"text\":\"\\u003c\\u0026\\u003e\\u2028\\\"\",\"zeta\":1}"
    );
    row.insert("bad", AuditValue::Float(f64::NAN));
    assert!(!AuditValue::Map(row).write_json(&mut String::new()), "NaN 在 Go 是編碼錯誤");
}

/// #330 第五片：設施轉場的呈現紀錄只在 HD 繪製實際成功之後才出現（忠實模式沒有這些欄位）。
#[test]
fn facility_transition_rows_appear_only_after_an_hd_draw() {
    use crate::game::modern_hd_facility_test_support::*;
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    let keys = [
        "facility_success_presented",
        "facility_service_menu_presented",
        "facility_confirmation_presented",
        "facility_reply_presented",
        "church_confirmation_presented",
        "facility_list_presented",
    ];
    let row = |g: &Game| {
        let mut r = AuditRow::new();
        g.insert_facility_transition_audit(&mut r);
        r
    };
    let field = |r: &AuditRow, key: &str, name: &str| match r.get(key) {
        Some(AuditValue::Map(m)) => m.get(name).cloned().unwrap_or_else(|| panic!("{key} 沒有 {name}")),
        other => panic!("{key} 不是表：{other:?}"),
    };
    let mut screen = Picture::new_image(640, 400);

    // 忠實模式：描述存在，繪製不作用，沒有任何欄位。
    set_church_dialogue_state(&mut g, "class_confirm");
    assert!(g.begin_native_class_confirmation_opening());
    g.modern_story_portraits = None;
    assert!(g.draw_native_class_ui_job(&mut screen));
    assert!(keys.iter().all(|k| !row(&g).contains_key(k)), "忠實模式寫了呈現紀錄");
    // F2：確認。
    g.modern_story_portraits = Some(transition_set());
    assert!(g.draw_native_class_ui_job(&mut screen));
    let r = row(&g);
    assert_eq!(field(&r, "facility_confirmation_presented", "art_hd"), AuditValue::Bool(true));
    assert_eq!(field(&r, "facility_confirmation_presented", "interface_hd"), AuditValue::Bool(false));
    assert_eq!(field(&r, "facility_confirmation_presented", "kind"), AuditValue::Str("opening".into()));
    assert_eq!(field(&r, "facility_confirmation_presented", "phase"), AuditValue::Str("choices".into()));
    assert_eq!(field(&r, "facility_confirmation_presented", "live_job"), AuditValue::Bool(true));
    assert!(r.contains_key("church_confirmation_presented") && !r.contains_key("facility_reply_presented"));
    assert!(g.facility_job(FacilityJobSlot::Class).unwrap().drawn);
    g.native_class_ui_job = None;

    // 回覆。
    set_church_dialogue_state(&mut g, "transfer_full");
    assert!(g.begin_native_church_transfer_full_opening());
    assert!(g.draw_native_class_ui_job(&mut screen));
    let r = row(&g);
    assert!(r.contains_key("facility_reply_presented") && r.contains_key("facility_confirmation_presented"));
    assert_eq!(field(&r, "facility_reply_presented", "kind"), AuditValue::Str("pane_opening".into()));
    assert_eq!(field(&r, "facility_reply_presented", "closing"), AuditValue::Bool(false));
    g.native_class_ui_job = None;

    // 清單：面板的可視範圍。
    set_state(&mut g, "church", "status_roster", 0, 0);
    assert!(g.begin_native_church_roster_opening());
    assert!(g.draw_native_class_ui_job(&mut screen));
    let r = row(&g);
    assert_eq!(field(&r, "facility_list_presented", "mode"), AuditValue::Str("status_roster".into()));
    assert_eq!(field(&r, "facility_list_presented", "presented_frame"), AuditValue::Int(0));
    assert_eq!(field(&r, "facility_list_presented", "rect"), AuditValue::ints([5, 177, 315, 200]));
    assert!(!r.contains_key("facility_confirmation_presented"));
    g.native_class_ui_job = None;
    g.facility_list_roster_hd = None;

    // 服務選單（教會主選單，在 `native_church_ui_job`）。
    set_state(&mut g, "church", "menu", 0, 0);
    assert!(g.begin_native_church_menu_opening());
    assert!(g.draw_native_church_ui_job(&mut screen));
    let r = row(&g);
    assert_eq!(field(&r, "facility_service_menu_presented", "phase"), AuditValue::Str("menu".into()));
    assert_eq!(field(&r, "facility_service_menu_presented", "resource"), AuditValue::Int(14));
    g.native_church_ui_job = None;

    // 成功演出：記下實際畫出的那一步與動畫項目。
    set_church_dialogue_state(&mut g, "revive_confirm");
    assert!(g.begin_native_church_revive_success(None));
    let bank = success_bank(&g, 14);
    g.modern_story_portraits.as_mut().unwrap().facility_success.insert(14, bank);
    assert!(g.draw_native_class_ui_job(&mut screen));
    let r = row(&g);
    assert_eq!(field(&r, "facility_success_presented", "resource"), AuditValue::Int(14));
    assert_eq!(field(&r, "facility_success_presented", "presented_frame"), AuditValue::Int(0));
    assert_eq!(field(&r, "facility_success_presented", "animation_entry"), AuditValue::Int(0));
    assert_eq!(field(&r, "facility_success_presented", "rolling"), AuditValue::Bool(false));
}

fn json_of(value: &AuditValue) -> String {
    let mut out = String::new();
    assert!(value.write_json(&mut out), "{value:?}");
    out
}

fn hd_row(g: &Game) -> AuditRow {
    let mut r = AuditRow::new();
    g.insert_hd_audit(&mut r);
    r
}

/// 忠實模式（沒有主題、沒有 HD 呈現）：欄位寫 Go 的零值，只有條件成立才出現的欄位不出現。
#[test]
fn hd_fields_have_go_zero_values_in_faithful_mode() {
    let r = hd_row(&Game::default());
    assert_eq!(r["hd_theme"], AuditValue::Bool(false));
    assert_eq!(r["hd_texture_quality"], AuditValue::from("full"), "Go 的 hdTextureQuality 零值是 full");
    assert_eq!(r["hd_timed_dialogue"], AuditValue::Bool(false));
    assert_eq!(r["hd_battle"], AuditValue::Bool(false));
    assert_eq!(r["hd_world"], AuditValue::Bool(false));
    assert_eq!(r["hd_opening"], AuditValue::Bool(false));
    for key in [
        "hd_map_texture_quality",
        "hd_timed_phase",
        "hd_timed_index",
        "battle_hd_camera_active",
        "hd_world_frame",
        "hd_world_units",
        "hd_world_terrain",
        "hd_world_terrain_foreground",
        "hd_world_terrain_foreground_draws",
        "hd_heal_overlays",
        "facility_money_presented",
        "gold_roll_job",
        "panel_transition",
        "hd_text_runs",
        "hd_gold_dialogue_rects",
        "hd_overlay_rect",
        "hd_overlay_mirrored",
        "movement_panel_presented",
    ] {
        assert!(!r.contains_key(key), "忠實模式不該寫 {key}");
    }
}

#[test]
fn hd_theme_quality_timed_dialogue_and_battle_gate() {
    let mut g = Game {
        modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
        player_hd_quality: HD_TEXTURE_LIGHT,
        modern_hd_timed_dialogue_visible: true,
        modern_hd_timed_dialogue_phase: campaign::NativeDialogueFramePhase(2),
        modern_hd_timed_dialogue_index: 9,
        modern_hd_battle_visible: true,
        ..Default::default()
    };
    g.modern_theme_epoch = 5;
    let mut gpu = ModernHDBattleGPU::default();
    (gpu.theme, gpu.camera_active) = (5, true);
    g.modern_hd_battle_gpu = Some(gpu);
    let mut map = ModernHDMapGPU::default();
    map.quality = HD_TEXTURE_FULL;
    g.modern_hd_map_gpu = Some(map);
    let r = hd_row(&g);
    assert_eq!(r["hd_theme"], AuditValue::Bool(true));
    assert_eq!(r["hd_texture_quality"], AuditValue::from("light"));
    assert_eq!(r["hd_map_texture_quality"], AuditValue::from("full"));
    assert_eq!(
        (&r["hd_timed_dialogue"], &r["hd_timed_phase"], &r["hd_timed_index"]),
        (&AuditValue::Bool(true), &AuditValue::Int(2), &AuditValue::Int(9))
    );
    assert_eq!((&r["hd_battle"], &r["battle_hd_camera_active"]), (&AuditValue::Bool(true), &AuditValue::Bool(true)));
    // 主題換了（序號不同）：Go 的 `theme == modernStoryPortraits` 為假，不寫鏡頭欄位。
    g.modern_theme_epoch = 6;
    let r = hd_row(&g);
    assert_eq!(r["hd_battle"], AuditValue::Bool(false));
    assert!(!r.contains_key("battle_hd_camera_active"));
}

/// Go `modernBattleAuditLayers`：鍵依位元組排序；`clip` 是指標（nil 寫 `null`、有值寫 `image.Rectangle`）；
/// 打包著色層才有 `packed_shader`、`packed_colours`；沒有來源寫 `null`。
#[test]
fn battle_audit_layers_follow_go_entry_shape() {
    assert_eq!(json_of(&audit_battle_layers(None)), "null");
    assert_eq!(json_of(&audit_battle_layers(Some(&ModernHDBattleSources::default()))), "[]");
    let plain = ModernHDBattleSource {
        archive: "FIGANI.DAT".into(),
        frame: figani::Frame { x: 10, y: 20, width: 9, height: 8, ..Default::default() },
        resource: 6,
        index: 2,
        dx: 3,
        dy: 4,
        fill: -1,
        ..Default::default()
    };
    let packed = ModernHDBattleSource {
        archive: "BG.DAT".into(),
        clip: Some(rect(1, 2, 3, 4)),
        packed_shader: 7,
        packed_colours: vec![0, 255],
        ..Default::default()
    };
    let sources = ModernHDBattleSources { layers: vec![plain, packed], ..Default::default() };
    assert_eq!(
        json_of(&audit_battle_layers(Some(&sources))),
        concat!(
            r#"[{"archive":"FIGANI.DAT","clip":null,"fill":-1,"frame":2,"height":8,"resource":6,"width":9,"x":13,"y":24},"#,
            r#"{"archive":"BG.DAT","clip":{"Min":{"X":1,"Y":2},"Max":{"X":3,"Y":4}},"fill":0,"frame":0,"height":0,"#,
            r#""packed_colours":[0,255],"packed_shader":7,"resource":0,"width":0,"x":0,"y":0}]"#
        )
    );
}

#[test]
fn command_hd_frame_writes_phase_and_layers_only_for_a_frame() {
    let mut r = AuditRow::new();
    audit_hd_frame(&mut r, None);
    assert!(r.is_empty());
    let frame = NativeCompoundPresentedFrame { hd_phase: "actor".into(), ..Default::default() };
    audit_hd_frame(&mut r, Some(&frame));
    assert_eq!(r["command_phase"], AuditValue::from("actor"));
    assert_eq!(r["command_source_layers"], AuditValue::Null, "畫格沒有 HD 來源時 Go 的 nil 切片寫 null");
    let frame = NativeCompoundPresentedFrame {
        hd_phase: "target".into(),
        hd_sources: Some(ModernHDBattleSources::default()),
        ..Default::default()
    };
    audit_hd_frame(&mut r, Some(&frame));
    assert_eq!(r["command_phase"], AuditValue::from("target"));
    assert_eq!(r["command_source_layers"], AuditValue::Array(Vec::new()));
}

/// 指令 0 的畫格庫取目前階段與序號的畫格（Go `modernFrame()`）；稽核讀到的是同一格。
#[test]
fn command_audit_reads_the_current_bank_frame() {
    let frames = |phase: &str| {
        vec![
            NativeCompoundPresentedFrame { hd_phase: format!("{phase}0"), ..Default::default() },
            NativeCompoundPresentedFrame { hd_phase: format!("{phase}1"), ..Default::default() },
        ]
    };
    let hd = ModernHDCommand0Frames {
        prelude: frames("prelude"),
        actor: frames("actor"),
        pulse: frames("pulse"),
        target: frames("target"),
        tail: frames("tail"),
    };
    let job = |phase, frame, pulse_black| NativeCommand0PresentationJob {
        hd: Some(hd.clone()),
        phase,
        frame,
        pulse_black,
        ..Default::default()
    };
    let phase_of = |job: &NativeCommand0PresentationJob| {
        let mut r = AuditRow::new();
        audit_hd_frame(&mut r, job.modern_frame_ref());
        r.get("command_phase").cloned()
    };
    assert_eq!(phase_of(&job(NATIVE_COMMAND0_PRELUDE, 1, false)), Some("prelude1".into()));
    assert_eq!(phase_of(&job(NATIVE_COMMAND0_TARGET, 0, false)), Some("target0".into()));
    assert_eq!(phase_of(&job(NATIVE_COMMAND0_TAIL, 1, false)), Some("tail1".into()));
    assert_eq!(phase_of(&job(NATIVE_COMMAND0_TAIL, 2, false)), None, "序號越界回 nil");
    assert_eq!(phase_of(&job(NATIVE_COMMAND0_TAIL, -1, false)), None);
    assert_eq!(phase_of(&NativeCommand0PresentationJob::default()), None, "沒有畫格庫回 nil");
}

#[test]
fn physical_battle_sources_follow_go_conditions() {
    let job = |phase: &str, sources: Option<ModernHDBattleSources>| NativePhysicalBodyJob {
        hd_phase: phase.into(),
        hd_sources: sources,
        ..Default::default()
    };
    let scene = |index: i64, prelude_frame: i64, prelude_images: usize| NativePhysicalScene {
        prelude_images: vec![Default::default(); prelude_images],
        prelude_frame,
        body: Some(NativePhysicalBodyPlayback {
            jobs: vec![job("idle", None), job("hit", Some(ModernHDBattleSources::default()))],
            index,
            ..Default::default()
        }),
        ..Default::default()
    };
    let json = |r: Option<(i64, String, AuditValue)>| r.map(|(i, p, l)| (i, p, json_of(&l)));
    assert_eq!(json(physical_battle_audit_sources(&scene(0, 0, 0))), Some((0, "idle".into(), "null".into())));
    assert_eq!(json(physical_battle_audit_sources(&scene(1, 3, 3))), Some((1, "hit".into(), "[]".into())));
    assert_eq!(physical_battle_audit_sources(&scene(1, 2, 3)), None, "前奏還沒播完");
    assert_eq!(physical_battle_audit_sources(&scene(2, 0, 0)), None, "序號越界");
    assert_eq!(physical_battle_audit_sources(&scene(-1, 0, 0)), None);
    assert_eq!(physical_battle_audit_sources(&NativePhysicalScene::default()), None, "沒有 body");
}

/// Go `modernOpeningSource`：非過場停在 FDOTHER 7；過場依腳本步驟選圖組。
#[test]
fn opening_source_follows_the_cut_script() {
    let mut g = Game { title_phase: "menu".into(), ..Default::default() };
    let fdother = |resource| OpeningSource { source_archive: OpeningArchive::Fdother, source_resource: resource };
    assert_eq!(g.modern_opening_source(), fdother(7));
    g.title_phase = "cutscene".into();
    for (index, step) in CUT_SCRIPT.iter().enumerate() {
        g.cut_idx = index as i64;
        let want = match step.kind.as_str() {
            "publisher" => fdother(74),
            "static" => fdother([100, 75][step.res as usize]),
            "scroll" | "hold" | "redfade" => fdother(69),
            "afm" => OpeningSource { source_archive: OpeningArchive::Ani, source_resource: step.res as u16 },
            _ => fdother(7),
        };
        assert_eq!(g.modern_opening_source(), want, "步驟 {index} {}", step.kind);
    }
    g.cut_idx = CUT_SCRIPT.len() as i64;
    assert_eq!(g.modern_opening_source(), fdother(7), "步驟越界");
    g.cut_idx = -1;
    assert_eq!(g.modern_opening_source(), fdother(7));
}

#[test]
fn hd_world_rows_hash_the_presented_images() {
    let abcd = Arc::new(Picture { width: 1, height: 1, pix: b"abcd".to_vec() });
    let abcd_hash = "88d4266fd4e6338d13b845fcf289579d209c897823b9217da3e161936f031589";
    let frame = ModernHDMapFrame {
        units: vec![ModernHDMapUnitDraw {
            group: 3,
            frame: 1,
            rect: rect(10, 20, 154, 164),
            work_offset: 5,
            palette_band: true,
            ..Default::default()
        }],
        terrain: vec![ModernHDTerrainDraw {
            image: abcd.clone(),
            rect: rect(0, 0, 144, 144),
            frame: 4,
            work_offset: 0,
            scale_to_rect: false,
        }],
        foreground: vec![
            ModernHDMapForegroundDraw {
                image: abcd.clone(),
                rect: rect(1, 2, 3, 4),
                source_frame: 8,
                work_offset: 0,
                blit_mode: 0,
                hd_image: None,
            },
            ModernHDMapForegroundDraw {
                image: abcd.clone(),
                rect: rect(5, 6, 7, 8),
                source_frame: 9,
                work_offset: 0,
                blit_mode: 0,
                hd_image: Some(abcd.clone()),
            },
        ],
        overlays: vec![ModernHDMapOverlayDraw {
            entry: 70,
            image: Some(abcd.clone()),
            rect: rect(300, 400, 546, 640),
            scale_to_rect: false,
        }],
        ..Default::default()
    };
    let mut g = Game {
        modern_hd_world_visible: true,
        modern_hd_map_presented: Some(frame),
        modern_hd_map_presented_frame: 42,
        modern_hd_map_gpu: Some(ModernHDMapGPU::default()),
        ..Default::default()
    };
    let r = hd_row(&g);
    assert_eq!(r["hd_world"], AuditValue::Bool(true));
    assert_eq!(r["hd_world_frame"], AuditValue::Int(42));
    assert_eq!(
        json_of(&r["hd_world_units"]),
        r#"[{"frame":1,"group":3,"palette_band":true,"rect":[10,20,154,164],"work_offset":5}]"#
    );
    assert_eq!(
        json_of(&r["hd_world_terrain"]),
        format!(r#"[{{"frame":4,"rect":[0,0,144,144],"rgba_sha256":"{abcd_hash}"}}]"#)
    );
    assert_eq!(r["hd_world_terrain_foreground"], AuditValue::Int(1), "只數有 HD 圖的前景層");
    assert_eq!(
        json_of(&r["hd_world_terrain_foreground_draws"]),
        format!(r#"[{{"frame":9,"rect":[5,6,7,8],"rgba_sha256":"{abcd_hash}"}}]"#)
    );
    assert!(!r.contains_key("hd_heal_overlays"), "沒有治療演出不寫");
    g.native_heal_presentation = Some(Default::default());
    let r = hd_row(&g);
    assert_eq!(
        json_of(&r["hd_heal_overlays"]),
        format!(r#"[{{"entry":70,"rect":[300,400,546,640],"rgba_sha256":"{abcd_hash}"}}]"#)
    );
    // 世界不可見、合成器不存在：只寫 `hd_world: false`。
    g.modern_hd_world_visible = false;
    let r = hd_row(&g);
    assert_eq!(r["hd_world"], AuditValue::Bool(false));
    assert!(!r.contains_key("hd_world_units"));
    g.modern_hd_world_visible = true;
    g.modern_hd_map_gpu = None;
    assert_eq!(hd_row(&g)["hd_world"], AuditValue::Bool(false));
}

#[test]
fn text_overlay_and_panel_fields() {
    let panel = |gold: bool, physical: Rectangle, area: Rectangle| ModernHDDialoguePanel {
        gold,
        physical_rect: physical,
        rect: area,
        ..Default::default()
    };
    let text = ModernHDTextFrame {
        panels: vec![
            panel(true, rect(60, 1020, 1860, 1170), rect(0, 0, 0, 0)),
            panel(false, rect(1, 1, 2, 2), rect(0, 0, 0, 0)),
            // 沒有實體矩形：取原生座標的 6 倍。
            panel(true, Rectangle::default(), rect(10, 150, 310, 195)),
        ],
        money: Some(ModernHDFacilityMoneyPanel {
            owner: "shop".into(),
            variant: 2,
            resource: 14,
            art_hd: true,
            rolling: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    text.runs.push(Default::default());
    text.runs.push(Default::default());
    let mut g = Game {
        modern_hd_text: Some(text),
        modern_hd_overlay: Some(ModernHDOverlay { rect: rect(40, 80, 200, 240), mirror_x: true, ..Default::default() }),
        movement_panel_draw: Some(ModernHDMovementPanelDraw {
            hd: true,
            art_hd: false,
            rect: rect(2, 3, 4, 5),
            key: "k".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    let r = hd_row(&g);
    assert_eq!(r["hd_text_runs"], AuditValue::Int(2));
    assert_eq!(json_of(&r["hd_gold_dialogue_rects"]), "[[60,1020,1860,1170],[60,900,1860,1170]]");
    assert_eq!(json_of(&r["hd_overlay_rect"]), "[40,80,160,160]");
    assert_eq!(r["hd_overlay_mirrored"], AuditValue::Bool(true));
    assert_eq!(
        json_of(&r["movement_panel_presented"]),
        r#"{"art_hd":false,"interface_hd":true,"rect":{"Min":{"X":2,"Y":3},"Max":{"X":4,"Y":5}},"source_key":"k"}"#
    );
    assert_eq!(
        json_of(&r["facility_money_presented"]),
        concat!(
            r#"{"art_hd":true,"digit_window":[16,98,64,107],"interface_hd":true,"owner":"shop","#,
            r#""rect":[5,95,68,110],"resource":14,"rolling":true,"variant":2}"#
        )
    );
    // 沒有金框：Go 的 nil 切片寫 null。
    g.modern_hd_text.as_mut().unwrap().panels.clear();
    assert_eq!(hd_row(&g)["hd_gold_dialogue_rects"], AuditValue::Null);
}

/// Go 依序檢查三個面板轉場來源，後面的覆蓋前面的：物品、教會狀態、戰場狀態。
#[test]
fn panel_transition_sources_override_in_go_order() {
    let mut g = Game { item_anim_step: 4, native_item_panel_text: Some(Default::default()), ..Default::default() };
    let transition = |g: &Game| match hd_row(g).remove("panel_transition") {
        Some(AuditValue::Map(m)) => Some(m),
        other => {
            assert!(other.is_none(), "{other:?}");
            None
        }
    };
    let item = transition(&g).unwrap();
    assert_eq!(item["domain"], AuditValue::from("item"));
    assert_eq!(item["kind"], AuditValue::from("item"));
    assert_eq!(
        (&item["index"], &item["closing"]),
        (&AuditValue::Int(7), &AuditValue::Bool(false)),
        "開啟中：11 減步數"
    );
    g.item_closing = true;
    let item = transition(&g).unwrap();
    assert_eq!((&item["index"], &item["closing"]), (&AuditValue::Int(4), &AuditValue::Bool(true)), "收起中：步數本身");
    g.item_closing = false;
    g.item_anim_step = 11;
    assert!(transition(&g).is_none(), "動畫走完且沒有收起：不寫");
    // 教會狀態
    g.church_status_id = 9;
    g.native_class_ui_job = Some(NativeClassUIJob {
        status_text: Some(NativeStatusTransitionText { kind: NATIVE_STATUS_CLOSING, ..Default::default() }),
        frames: vec![vec![1], vec![2]],
        frame: 1,
        ..Default::default()
    });
    let church = transition(&g).unwrap();
    assert_eq!(church["domain"], AuditValue::from("church"));
    assert_eq!(
        (&church["kind"], &church["index"], &church["identity"]),
        (&AuditValue::Int(1), &AuditValue::Int(1), &AuditValue::Int(9))
    );
    assert!(!church.contains_key("closing"));
    g.native_class_ui_job.as_mut().unwrap().frame = 2;
    assert!(transition(&g).is_none(), "畫格序號超出：不寫");
    // 戰場狀態蓋過其餘來源。
    g.item_anim_step = 0;
    g.native_player_status = Some(NativePlayerStatusState {
        text: Some(NativeStatusTransitionText { kind: NATIVE_STATUS_TO_COMMANDS, ..Default::default() }),
        frames: vec![vec![1]],
        frame: 3,
        ..Default::default()
    });
    let battle = transition(&g).unwrap();
    assert_eq!(battle["domain"], AuditValue::from("battle"));
    assert_eq!((&battle["kind"], &battle["index"]), (&AuditValue::Int(2), &AuditValue::Int(3)));
    assert!(!battle.contains_key("identity"));
}

#[test]
fn gold_roll_fields_follow_the_timeline_position() {
    let window = |base: i64| campaign::NativeGoldRollWindow { rows: [base; 8], active: [false; 8] };
    let step = |ms: i64| NativeClassUITimelineStep { duration: GoDuration(ms * 1_000_000), ..Default::default() };
    let mut g = Game {
        native_shop_ui_job: Some(NativeClassUIJob {
            gold_text: Some(NativeGoldRollText {
                windows: vec![window(1), window(2), window(3)],
                credit: true,
                ..Default::default()
            }),
            timeline: vec![step(10), step(10), step(10)],
            elapsed: GoDuration(15 * 1_000_000),
            ..Default::default()
        }),
        ..Default::default()
    };
    let r = hd_row(&g);
    assert_eq!(r["gold_roll_index"], AuditValue::Int(1));
    assert_eq!(json_of(&r["gold_roll_rows"]), "[2,2,2,2,2,2,2,2]");
    assert_eq!(r["gold_roll_credit"], AuditValue::Bool(true));
    assert!(matches!(&r["gold_roll_job"], AuditValue::Str(s) if s.starts_with("0x")));
    // 時間超過整條時間軸：停在最後一步。
    g.native_shop_ui_job.as_mut().unwrap().elapsed = GoDuration(99 * 1_000_000);
    assert_eq!(json_of(&hd_row(&g)["gold_roll_rows"]), "[3,3,3,3,3,3,3,3]");
    // 沒有時間軸或沒有金幣滾動：不寫。
    g.native_shop_ui_job.as_mut().unwrap().timeline.clear();
    assert!(!hd_row(&g).contains_key("gold_roll_job"));
}

/// `hd_opening`（Go `modernOpeningEnabled`）要同時滿足：有主題、有 HD 開場、有標題素材、說明沒開、啟動沒被擋、
/// 標題階段是過場或選單。
#[test]
fn hd_opening_needs_every_condition() {
    let ready = || Game {
        modern_story_portraits: Some(Default::default()),
        modern_opening: Some(Default::default()),
        title_assets: Some(Default::default()),
        title_phase: "menu".into(),
        ..Default::default()
    };
    assert_eq!(hd_row(&ready())["hd_opening"], AuditValue::Bool(true));
    let broken: [(&str, fn(&mut Game)); 6] = [
        ("沒有主題", |g| g.modern_story_portraits = None),
        ("沒有 HD 開場", |g| g.modern_opening = None),
        ("沒有標題素材", |g| g.title_assets = None),
        ("說明開著", |g| g.help_visible = true),
        ("啟動被擋", |g| g.startup_blocked = true),
        ("標題階段不是過場或選單", |g| g.title_phase = "game".into()),
    ];
    for (name, change) in broken {
        let mut g = ready();
        change(&mut g);
        assert_eq!(hd_row(&g)["hd_opening"], AuditValue::Bool(false), "{name}");
    }
}

/// 整列寫檔：HD 欄位與非 HD 欄位同列，鍵依位元組排序（Go `encoding/json` 寫 map 的順序）。
#[test]
fn input_audit_row_contains_hd_fields_in_sorted_order() {
    let Some(dir) = f_child_env(module_path!(), "input_audit_row_contains_hd_fields_in_sorted_order", |dir| {
        vec![("FD2_INPUT_AUDIT_LOG", dir.join("audit.jsonl").into()), ("FD2_INPUT_AUDIT_INTERVAL", "1".into())]
    }) else {
        return;
    };
    let digest = [0xabu8; 32];
    let mut g = Game {
        native_system_info_ui: Some(NativeSystemInfoUIState {
            hd_presented: true,
            hd: Some(ModernHDSystemInfo {
                digest,
                captions: std::array::from_fn(|i| format!("c{i}")),
                lines: [vec!["a".into(), "b".into()], Vec::new()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    g.record_input_audit_state();
    let text = std::fs::read_to_string(dir.join("audit.jsonl")).unwrap();
    let row = read_rows(&dir.join("audit.jsonl")).remove(0);
    let row = row.as_object().unwrap();
    for key in ["hd_theme", "hd_texture_quality", "hd_battle", "hd_world", "hd_opening", "hd_timed_dialogue"] {
        assert!(row.contains_key(key), "缺 {key}");
    }
    assert_eq!(row["system_info_hd"], true);
    assert_eq!(row["system_info_picture_sha256"], "ab".repeat(32));
    assert_eq!(row["system_info_captions"], serde_json::json!(["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7"]));
    assert_eq!(row["system_info_lines"], serde_json::json!([["a", "b"], []]));
    assert!(text.find("\"hd_battle\"").unwrap() < text.find("\"hd_theme\"").unwrap(), "鍵要依位元組排序");
    assert!(text.find("\"hd_battle\"").unwrap() > text.find("\"gold\"").unwrap());
}

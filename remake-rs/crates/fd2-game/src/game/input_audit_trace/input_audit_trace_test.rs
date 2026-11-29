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

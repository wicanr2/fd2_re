//! Go 來源：`remake/cmd/fd2/native_continue_handoff_test.go` 中標題 CONTINUE 的三項測試（期望值不改），以及失敗時
//! 標題維持原狀的 Rust 補充測試。檔內其餘 Go 測試屬系統選單（結束回合、全軍移動、離開程式），已在
//! `action_overlay_runtime` 的測試；晚期與第 29 章候選需要外部存檔（`FD2_LATE_NATIVE_SAVE` 等），Go 同樣略過。

use super::*;
use crate::test_support;

fn real_current_save() -> Option<String> {
    test_support::input("FD2_FLAME2_DIR", "FD2.SAV").map(|p| p.to_string_lossy().into_owned())
}

/// Go：`native_continue_handoff_test.go:27` `TestNativeContinueBattlePublicationFromRealCurrentSnapshot`
#[test]
fn test_native_continue_battle_publication_from_real_current_snapshot() {
    const UNITS_PATH: &str = "assets/maps/map0/map0_units.json";
    const SCENARIO_PATH: &str = "assets/scenarios/ch01.json";
    let Some(save_path) = real_current_save() else { return };
    let plain = fdsave::decode(&std::fs::read(&save_path).unwrap()).unwrap();
    let snapshot = fdsave::inspect_current_snapshot(&plain).unwrap();
    let asset_state = battle::load(&asset_path(UNITS_PATH)).unwrap();
    let scenario = battle::load_scenario(&asset_path(SCENARIO_PATH)).unwrap();
    let chapter = i64::from(snapshot.header.chapter);
    let input = fdsave::build_continue_runtime_input(
        &snapshot,
        fdsave::ContinueRuntimeContext {
            chapter,
            field_width: asset_state.w,
            field_height: asset_state.h,
            selector_group_count: 0x100,
            // The signed BIOS tick is deliberately supplied by the caller; this deterministic contract test uses a
            // valid zero seed and does not claim title-clock or pixel-timing E2.
            title_timer_tick: 0,
            has_title_timer_tick: true,
        },
    )
    .unwrap();
    // battle::State 有私有欄位，不能用結構更新語法；先取預設值再逐欄指派。
    let mut state = battle::State::default();
    state.w = asset_state.w;
    state.h = asset_state.h;
    state.own_deploy = asset_state.own_deploy.clone();
    state.cost = asset_state.cost.clone();
    state.native_composition_event_bytes = asset_state.native_composition_event_bytes.clone();
    state.native_map_event_grid = asset_state.native_map_event_grid.clone();
    state.has_native_map_event_grid = asset_state.has_native_map_event_grid;
    state.native_field_event_slots = asset_state.native_field_event_slots.clone();
    state.native_field_events = asset_state.native_field_events.clone();
    state.native_field_event_rules = asset_state.native_field_event_rules.clone();
    state.native_tile_blit_modes = asset_state.native_tile_blit_modes.clone();
    state.native_terrain_control = asset_state.native_terrain_control.clone();
    state.native_terrain_move_codes = asset_state.native_terrain_move_codes.clone();
    campaign::materialize_native_continue_field_boundary(Some(&mut state), &input, chapter).unwrap();
    let mut catalog =
        campaign::load_native_character_catalog(&asset_path("assets/data/native_character_catalog.json")).unwrap();
    campaign::materialize_native_continue_runtime_units(Some(&mut state), &input, &mut catalog).unwrap();
    campaign::materialize_native_continue_map_timing(Some(&mut state), &input).unwrap();
    let item_rows =
        battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json")).unwrap();
    campaign::materialize_native_continue_pending_groups(
        Some(&mut state),
        &input,
        chapter,
        Some(&asset_state),
        Some(&scenario),
        &item_rows,
    )
    .unwrap();
    campaign::materialize_native_continue_interactive_boundary(Some(&mut state), &input).unwrap();

    let mut graph = campaign::Campaign { start: String::from("battle_ch01"), ..Default::default() };
    graph.nodes.insert(
        String::from("battle_ch01"),
        campaign::Node {
            r#type: String::from("battle"),
            units: String::from(UNITS_PATH),
            scenario: String::from(SCENARIO_PATH),
            ..Default::default()
        },
    );
    let mut g = Game {
        camp: Some(campaign::new_runner(&graph)),
        m: Some(MapData { w: asset_state.w, h: asset_state.h, tile_w: 24, tile_h: 24, ..Default::default() }),
        dialog: vec![battle::DialogLine { text: String::from("stale"), ..Default::default() }],
        ..Default::default()
    };
    g.publish_native_continue_battle(&input, state, scenario, "battle_ch01", UNITS_PATH, SCENARIO_PATH).unwrap();
    assert!(
        g.camp.as_ref().unwrap().node_id() == "battle_ch01"
            && g.st.is_some()
            && g.sc.is_some()
            && g.title_phase.is_empty()
            && g.dialog.is_empty()
            && g.sel.is_none()
            && g.cur_x == i64::from(snapshot.header.cursor_x)
            && g.cur_y == i64::from(snapshot.header.cursor_y),
        "published CONTINUE state node={:?} title={:?} cursor=({},{})",
        g.camp.as_ref().unwrap().node_id(),
        g.title_phase,
        g.cur_x,
        g.cur_y
    );
}

/// Go：`native_continue_handoff_test.go:158` `TestNativeContinueTitleCallerPublishesRealCurrentSnapshot`。
/// Go 以 `t.Setenv("FD2_NATIVE_TITLE_TICK", "")` 清掉覆寫；測試驅動腳本不設這個變數。
#[test]
fn test_native_continue_title_caller_publishes_real_current_snapshot() {
    let Some(save_path) = real_current_save() else { return };
    let graph = campaign::load(&asset_path("assets/scenarios/campaign_full.json")).unwrap();
    let mut g =
        Game { camp: Some(campaign::new_runner(&graph)), title_phase: String::from("menu"), ..Default::default() };
    g.load_native_continue_from_current_snapshot(&save_path).unwrap();
    let st = g.st.as_ref().expect("CONTINUE publishes a battle state");
    let view = st.native_map_view_state;
    assert!(
        g.camp.as_ref().unwrap().node_id() == "battle_ch01"
            && g.sc.is_some()
            && g.title_phase.is_empty()
            && st.native_round_counter == 1
            && (g.cur_x, g.cur_y) == (8, 17)
            && (view.camera_x, view.camera_y) == (1, 13),
        "title CONTINUE publication node={:?} title={:?} round={} cursor=({},{}) view={view:?}",
        g.camp.as_ref().unwrap().node_id(),
        g.title_phase,
        st.native_round_counter,
        g.cur_x,
        g.cur_y
    );
    assert!(!g.native_current_save_plain.is_empty() && g.native_continue_opening_confirm);
}

/// Go：`native_continue_handoff_test.go:733` `TestNativeContinueTitleTimerSeedUsesRuntimeClockAndRejectsBadOverride`。
/// Go 以 `t.Setenv` 換 `FD2_NATIVE_TITLE_TICK`；Rust 直接把變數值交給讀完環境之後的那一半。
#[test]
fn test_native_continue_title_timer_seed_uses_runtime_clock_and_rejects_bad_override() {
    let mut g = Game::default();
    let tick = g.native_continue_title_timer_seed_from("").unwrap();
    assert_eq!(tick, 0, "runtime title seed");
    assert!(g.native_title_clock.seed(123, VIRTUAL_CLOCK_ORIGIN), "title clock seed rejected");
    assert_eq!(g.native_continue_title_timer_seed_from("").unwrap(), 123, "current title seed");
    assert!(g.native_continue_title_timer_seed_from("32768").is_err(), "out-of-range signed BIOS tick was accepted");
    assert_eq!(g.native_continue_title_timer_seed_from("-321").unwrap(), -321, "explicit title override");
}

/// Rust 補充：新地圖已載入之後才失敗時（這裡是單位檔不存在），標題畫面與先前的地圖都放回原狀，與 Go 丟掉
/// 副本的結果相同。
#[test]
fn native_continue_failure_after_map_load_restores_title_state() {
    let Some(save_path) = real_current_save() else { return };
    let mut graph = campaign::Campaign { start: String::from("battle_ch01"), ..Default::default() };
    graph.nodes.insert(
        String::from("battle_ch01"),
        campaign::Node {
            r#type: String::from("battle"),
            units: String::from("assets/maps/map0/missing_units.json"),
            scenario: String::from("assets/scenarios/ch01.json"),
            map: String::from("assets/maps/map0"),
            ..Default::default()
        },
    );
    let sentinel = MapData { w: 3, h: 2, tile_w: 24, tile_h: 24, ..Default::default() };
    let mut g = Game {
        camp: Some(campaign::new_runner(&graph)),
        title_phase: String::from("menu"),
        m: Some(sentinel.clone()),
        current_map_id: 77,
        ..Default::default()
    };
    let err = g.load_native_continue_from_current_snapshot(&save_path).unwrap_err();
    assert!(err.to_string().contains("單位資產"), "unexpected error: {err}");
    assert_eq!(g.m.as_ref(), Some(&sentinel), "previous map must be restored");
    assert_eq!(g.current_map_id, 77);
    assert!(g.tiles.is_empty() && g.native_map_assets.is_none());
    assert!(g.st.is_none() && g.title_phase == "menu" && g.camp.as_ref().unwrap().cur == "battle_ch01");
}

/// Go：`native_continue_handoff_test.go:707` `TestNativeCurrentLoadPreparesPrivateCandidate`。Go 檢查
/// `prepareNativeContinueFromCurrentSnapshot` 回傳的私有 `Game`；Rust 的巢狀讀檔準備是
/// `prepare_native_continue_load`，另檢查舊地圖仍在、答「是」後才換上。
#[test]
fn test_native_current_load_prepares_private_candidate() {
    let Some(save_path) = real_current_save() else { return };
    let graph = campaign::load(&asset_path("assets/scenarios/campaign_full.json")).unwrap();
    let sentinel = MapData { w: 3, h: 2, tile_w: 24, tile_h: 24, ..Default::default() };
    let mut g = Game {
        camp: Some(campaign::new_runner(&graph)),
        title_phase: String::from("unchanged"),
        m: Some(sentinel.clone()),
        ..Default::default()
    };
    let candidate = g.prepare_native_continue_load(&save_path, 0).unwrap();
    assert!(
        g.title_phase == "unchanged" && g.st.is_none() && g.m.as_ref() == Some(&sentinel),
        "private current LOAD preflight mutated the live Game"
    );
    assert_eq!(candidate.candidate.plain.len(), fdsave::FILE_SIZE, "current LOAD candidate is incomplete");
    assert_eq!(candidate.candidate.source.node_id, "battle_ch01");
    g.publish_native_continue_load(candidate);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
    assert!(g.st.is_some() && g.sc.is_some() && g.camp.as_ref().unwrap().node_id() == "battle_ch01");
    assert_ne!(g.m.as_ref(), Some(&sentinel), "YES publication must install the prepared map");
    assert_eq!(g.native_current_save_plain.len(), fdsave::FILE_SIZE);
}

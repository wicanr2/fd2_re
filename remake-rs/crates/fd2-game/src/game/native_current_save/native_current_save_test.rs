//! Go 來源：`remake/cmd/fd2/native_current_save_test.go`（期望值不改），以及 F 組函式
//! `replaceNativeCurrentSaveAtomic` 的補充測試。
//!
//! Go 以 `t.Setenv("FD2_NATIVE_SAVE", path)` 指定目標；Rust 由父測試以子行程傳入（`f_child_env`），子行程裡
//! 存檔固定放在 `<暫存目錄>/FD2.SAV`。Go 的第三項測試取消與接受各用一個暫存目錄；Rust 同一個子行程共用一個
//! 路徑，每次準備都重寫同一份初始存檔，結果相同。

use super::*;

/// F 組補充：無效輸入不碰檔案；成功時保留目標權限、不留暫存檔。
#[test]
fn replace_native_current_save_atomic_validates_and_preserves_mode() {
    let dir = crate::test_support::temp_dir("current-save-atomic");
    let path = dir.join("FD2.SAV");
    let path_str = path.to_string_lossy().into_owned();
    let old = fdsave::encode(&vec![1u8; fdsave::FILE_SIZE]).unwrap();
    std::fs::write(&path, &old).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let err = replace_native_current_save_atomic(&path_str, &old[..5]).unwrap_err();
    assert_eq!(err.message(), "原版目前戰況存檔：原子寫入輸入無效");
    assert_eq!(
        replace_native_current_save_atomic("", &old).unwrap_err().message(),
        "原版目前戰況存檔：原子寫入輸入無效"
    );
    let missing = dir.join("missing.SAV").to_string_lossy().into_owned();
    assert!(
        replace_native_current_save_atomic(&missing, &old)
            .unwrap_err()
            .message()
            .starts_with("原版目前戰況存檔：讀取目標屬性：")
    );
    assert_eq!(std::fs::read(&path).unwrap(), old);

    let new = fdsave::encode(&vec![2u8; fdsave::FILE_SIZE]).unwrap();
    replace_native_current_save_atomic(&path_str, &new).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), new);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(!name.starts_with(".FD2.SAV.tmp-"), "暫存檔留下來了：{name}");
    }
}

fn current_save_child(name: &str) -> Option<std::path::PathBuf> {
    crate::game::f_test_env::f_child_env(module_path!(), name, |dir| {
        vec![("FD2_NATIVE_SAVE", dir.join("FD2.SAV").into_os_string())]
    })
}

/// Go：`native_current_save_test.go:15` `nativeCurrentSaveTestGame`
fn native_current_save_test_game(dir: &std::path::Path) -> (Game, String, Vec<u8>) {
    let mut plain = vec![0u8; fdsave::FILE_SIZE];
    plain[fdsave::CURRENT_FIELD_CONTROL_OFFSET + 2] = 1;
    plain[fdsave::CURRENT_RUNTIME_HEADER_OFFSET
        ..fdsave::CURRENT_RUNTIME_HEADER_OFFSET + fdsave::CURRENT_RUNTIME_HEADER_SIZE]
        .copy_from_slice(&[3, 1, 0, 1, 2, 8, 7, 7, 5, 1, 10, 0, 0, 0, 0, 1, 1, 1]);
    let mut baseline = fdsave::PersistentRecord::default();
    for (at, value) in
        [(0, 8), (1, 7), (3, 2), (4, 3), (5, 0), (6, 2), (7, 9), (8, 4), (0x1f, 1), (0x20, 2), (0x21, 12), (0x3b, 5)]
    {
        baseline.raw[at] = value;
    }
    baseline.raw[0x40..0x42].copy_from_slice(&20u16.to_le_bytes());
    baseline.raw[0x42..0x44].copy_from_slice(&30u16.to_le_bytes());
    for slot in 0..8 {
        baseline.raw[0x0a + slot * 2] = 0x80;
        baseline.raw[0x0b + slot * 2] = 0xff;
    }
    let n = baseline.raw.len();
    plain[fdsave::CURRENT_RUNTIME_ROSTER_OFFSET..][..n].copy_from_slice(&baseline.raw);
    plain[fdsave::CURRENT_PERSISTENT_ROSTER_OFFSET..][..n].copy_from_slice(&baseline.raw);
    let stored = fdsave::encode(&plain).unwrap();
    let path = dir.join("FD2.SAV");
    std::fs::write(&path, &stored).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let plain = fdsave::decode(&stored).unwrap();
    let mut unit = battle::Unit::default();
    (unit.x, unit.y, unit.on_field) = (8, 7, true);
    unit.native_map_presentation = battle::NativeMapPresentationState { x: 8, y: 7, pose: 2, motion: 3 };
    unit.has_native_map_presentation = true;
    (unit.battle_fig, unit.has_battle_fig) = (9, true);
    (unit.map_selector_key, unit.has_map_selector_key) = (9, true);
    (unit.map_selector_slot, unit.has_map_selector_slot) = (0, true);
    (unit.native_record_byte5, unit.has_native_record_byte5) = (0, true);
    (unit.native_record_byte6, unit.has_native_record_byte6) = (2, true);
    (unit.native_record_byte8, unit.has_native_record_byte8) = (4, true);
    (unit.native_record_race, unit.has_native_record_race) = (1, true);
    (unit.native_record_class, unit.has_native_record_class) = (2, true);
    unit.inventory_slots = vec![0xff; 8].into();
    unit.native_inventory_flags = vec![0x80; 8].into();
    (unit.lv, unit.mv, unit.exp, unit.dx, unit.hp, unit.max_hp, unit.mp, unit.max_mp) = (12, 5, 0.0, 0, 20, 30, 4, 8);
    let mut state = battle::State::default();
    (state.w, state.h, state.native_round_counter) = (20, 20, 4);
    state.units = vec![unit];
    state.native_field_control_raw = vec![0; fdsave::CURRENT_FIELD_CONTROL_SIZE];
    state.native_field_control_raw[2] = 1;
    state.has_native_field_control_state = true;
    state.native_runtime_records =
        vec![battle::NativeRuntimeRecordState { raw: baseline.raw, selector_key: 9, selector_slot: 0 }];
    state.has_native_runtime_unit_projection = true;
    state.native_map_view_state = battle::NativeMapViewState {
        camera_x: 1,
        camera_y: 2,
        cursor_x: 8,
        cursor_y: 7,
        visible_cursor_x: 7,
        visible_cursor_y: 5,
    };
    state.has_native_map_view_state = true;
    let mut scenario = battle::Scenario::default();
    scenario.chapter = 1;
    let g = Game {
        st: Some(state),
        sc: Some(scenario),
        cur_x: 8,
        cur_y: 7,
        gold: 77,
        native_current_save_plain: plain,
        ..Default::default()
    };
    (g, path.to_string_lossy().into_owned(), stored)
}

/// Go：`native_current_save_test.go:90` `drainNativeCurrentSaveUI`
fn drain_native_current_save_ui(g: &mut Game) {
    while let Some(job) = g.native_class_ui_job.as_mut() {
        job.drawn = true;
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
}

/// Go：`native_current_save_test.go:97` `TestNativeCurrentSaveBuildAndAtomicReplaceRoundTrip`
#[test]
fn test_native_current_save_build_and_atomic_replace_round_trip() {
    let Some(dir) = current_save_child("test_native_current_save_build_and_atomic_replace_round_trip") else { return };
    let (g, path, before) = native_current_save_test_game(&dir);
    let (path_got, stored) = g.build_native_current_save_stored().unwrap();
    assert_eq!(path_got, path);
    assert_ne!(stored, before, "live current snapshot did not change encoded save");
    replace_native_current_save_atomic(&path, &stored).unwrap();
    let plain = fdsave::decode(&std::fs::read(&path).unwrap()).unwrap();
    let snapshot = fdsave::inspect_current_snapshot(&plain).unwrap();
    let view = snapshot.runtime_records[0].view();
    assert!(
        snapshot.header.turn_counter == 4 && snapshot.header.currency == 77 && view.hp == 20 && view.max_hp == 30,
        "written current snapshot header={:?} record={view:?}",
        snapshot.header
    );
}

/// Go：`native_current_save_test.go:127` `TestNativeCurrentSaveFailureLeavesOriginalFileUnchanged`
#[test]
fn test_native_current_save_failure_leaves_original_file_unchanged() {
    let Some(dir) = current_save_child("test_native_current_save_failure_leaves_original_file_unchanged") else {
        return;
    };
    let (mut g, path, before) = native_current_save_test_game(&dir);
    g.st.as_mut().unwrap().units[0].x += 1;
    assert!(g.build_native_current_save_stored().is_err(), "stale native map presentation unexpectedly produced save");
    assert_eq!(std::fs::read(&path).unwrap(), before, "failed preflight changed FD2.SAV");
}

/// Go：`native_current_save_test.go:142` `TestNativeNestedCurrentSaveWritesOnlyAfterYESAndCancelPreservesFile`。
/// Go 另設 `FD2_ORIGINAL_FDOTHER`；Rust 的介面素材只讀分離素材包。
#[test]
fn test_native_nested_current_save_writes_only_after_yes_and_cancel_preserves_file() {
    let name = "test_native_nested_current_save_writes_only_after_yes_and_cancel_preserves_file";
    let Some(dir) = current_save_child(name) else { return };
    let Ok(Some(preparation)) = load_native_preparation_ui_assets() else {
        crate::test_support::skip("原版整備介面素材");
        return;
    };
    let class_ui = load_native_class_ui_assets().unwrap().expect("loadNativeClassUIAssets");
    let prepare = || {
        let (mut g, path, before) = native_current_save_test_game(&dir);
        g.native_preparation_ui = Some(preparation.clone());
        g.native_class_ui = Some(class_ui.clone());
        g.native_map_vga = vec![0; 320 * 200];
        (g.native_system_cursor_overlay, g.native_system_nested_open, g.ring, g.ring_sel) = (true, true, true, 1);
        (g, path, before)
    };
    let close_nested = |g: &mut Game| {
        for _ in 0..4 {
            g.mark_action_overlay_drawn();
            g.step_action_overlay_lifecycle();
        }
        drain_native_current_save_ui(g);
    };
    let finish_dialogue = |g: &mut Game| {
        drain_native_current_save_ui(g);
        while g.native_system_end_turn_delay > 0 {
            g.step_native_system_end_turn();
        }
        drain_native_current_save_ui(g);
    };

    let (mut cancel, cancel_path, cancel_before) = prepare();
    assert!(cancel.activate_native_system_direction_one(), "nested SAVE route rejected");
    assert_eq!(
        std::fs::read(&cancel_path).unwrap(),
        cancel_before,
        "SAVE preflight changed FD2.SAV before confirmation"
    );
    close_nested(&mut cancel);
    cancel.cancel_native_system_end_turn();
    finish_dialogue(&mut cancel);
    assert_eq!(std::fs::read(&cancel_path).unwrap(), cancel_before, "SAVE cancellation changed FD2.SAV");

    let (mut accept, accept_path, accept_before) = prepare();
    assert!(accept.activate_native_system_direction_one(), "nested SAVE route rejected");
    close_nested(&mut accept);
    accept.confirm_native_system_end_turn();
    finish_dialogue(&mut accept);
    assert_ne!(std::fs::read(&accept_path).unwrap(), accept_before, "SAVE YES did not replace FD2.SAV");
    assert!(
        accept.native_system_end_turn_ui.is_none() && accept.st.as_ref().unwrap().turn == 0 && !accept.ai_busy,
        "SAVE completion leaked UI or ended turn: turn={} ai={} msg={:?} err={:?}",
        accept.st.as_ref().unwrap().turn,
        accept.ai_busy,
        accept.msg,
        accept.load_err
    );
}

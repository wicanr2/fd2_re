//! 教會轉場與 typed 輸入路徑的 Go 測試移植（期望值不改）。
//!
//! Go 以 `FD2_ORIGINAL_FDOTHER` 等環境變數指向玩家原版檔；Rust 的載入器只讀分離素材包（`FD2_ASSET_PACK`），
//! 所以不需要子行程。Go 測試裡的 `draw*` 穩定畫面斷言（`drawNativeClassList` 等，`r8`）改成
//! `compose_church_panel` 合成成功，那是 Rust 同一份穩定畫格的來源。
//! Rust 的轉讓物品與復活名冊從 `native_shop_ui` 取物品面板素材（Go 每次從素材包讀），測試一併載入。

use super::*;
use crate::game::native_church_ui::native_church_services::{
    NativeChurchClassInput, NativeChurchMenuInput, NativeChurchReviveInput, NativeChurchStatusInput,
    NativeChurchTransferInput,
};
use crate::game::save::save_test::attach_official_locale;
use crate::test_support;

fn church_assets() -> Option<(NativeClassUIAssets, NativeShopUIAssets)> {
    test_support::input("FD2_ASSET_PACK", "ui")?;
    let class_ui = load_native_class_ui_assets().expect("loadNativeClassUIAssets").expect("教會素材");
    let shop_ui = load_native_shop_ui_assets(Some(&class_ui)).expect("loadNativeShopUIAssets").expect("設施素材");
    Some((class_ui, shop_ui))
}

/// Go：`native_item_panel_ui_test.go:13` `nativeItemPanelTestUnit`
fn native_item_panel_test_unit() -> battle::Unit {
    let mut u = battle::Unit::default();
    (u.battle_fig, u.native_identity, u.has_native_identity) = (0, 0, true);
    (u.native_record_byte6, u.has_native_record_byte6) = (1, true);
    (u.native_record_race, u.has_native_record_race) = (1, true);
    (u.native_record_class, u.has_native_record_class) = (1, true);
    (u.lv, u.mv, u.exp, u.dx) = (12, 5, 34.0, 56);
    (u.hp, u.max_hp, u.mp, u.max_mp) = (80, 100, 20, 40);
    (u.ap, u.dp, u.hit, u.ev) = (123, 98, 76, 54);
    u.inventory_slots = vec![0, 0xff, 79, 0xff, 0xff, 0xff, 0xff, 0xff].into();
    u.native_inventory_flags = vec![0x40, 0x80, 0, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    u
}

/// Go：`native_shop_transfer_path_test.go:12` `setNativeTransferInventory`
fn set_native_transfer_inventory(mut unit: battle::Unit, items: &[i64]) -> battle::Unit {
    unit.inventory = items.to_vec().into();
    unit.equipped = vec![false; items.len()].into();
    let mut slots = vec![0xff; 8];
    let mut flags = vec![0x80; 8];
    for (slot, item) in items.iter().enumerate() {
        (slots[slot], flags[slot]) = (*item, 0);
    }
    unit.inventory_slots = slots.into();
    unit.native_inventory_flags = flags.into();
    unit
}

/// 呈現回報後推進服務面板的轉場（Go 各路徑測試的 drain：`drawn = true` 再 `stepNativeClassUILifecycle`）。
fn drain_class_jobs(g: &mut Game, label: &str) {
    for _ in 0..64 {
        let Some(job) = g.native_class_ui_job.as_mut() else {
            return;
        };
        job.drawn = true;
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    panic!("{label} did not settle: mode={:?}", g.church_mode);
}

/// 以真的 `draw_native_class_ui_job` 呈現再推進（Go 轉職、復活路徑測試的 drain），時間軸另推一小時。
fn draw_class_jobs(g: &mut Game, screen: &mut Picture, label: &str) {
    let mut now = GameInstant(100_000_000_000);
    for _ in 0..256 {
        let Some(job) = g.native_class_ui_job.as_ref() else {
            return;
        };
        if !job.timeline.is_empty() {
            g.step_native_class_ui_lifecycle(now);
            assert!(g.draw_native_class_ui_job(screen), "{label}: timeline did not draw");
            now = GameInstant(now.0 + 3_600_000_000_000);
            g.step_native_class_ui_lifecycle(now);
            assert!(g.draw_native_class_ui_job(screen), "{label}: final timeline frame did not draw");
            g.step_native_class_ui_lifecycle(now);
            continue;
        }
        assert!(g.draw_native_class_ui_job(screen), "{label}: indexed frame did not draw");
        g.step_native_class_ui_lifecycle(now);
    }
    panic!("{label} did not settle: mode={:?}", g.church_mode);
}

fn job_frames(g: &Game) -> (usize, usize) {
    let job = g.native_class_ui_job.as_ref().expect("沒有轉場工作");
    (job.frames.len(), job.restore.len())
}

/// Go：`native_class_ui_test.go:13` `TestDrawNativeClassListUsesPlayerOriginalAssets`
///
/// `draw*` 斷言改成 `compose_church_panel`（見檔頭）。
#[test]
fn test_draw_native_class_list_uses_player_original_assets() {
    let Some((class_ui, shop_ui)) = church_assets() else { return };
    let mut yuni = battle::Unit::default();
    yuni.name = "悠妮".into();
    yuni.portrait = 9;
    yuni.class_id = 5;
    yuni.native_identity = 9;
    yuni.has_native_identity = true;
    yuni.map_selector_key = 9;
    yuni.has_map_selector_key = true;
    yuni.native_record_race = 1;
    yuni.has_native_record_race = true;
    yuni.native_record_class = 5;
    yuni.has_native_record_class = true;
    yuni.native_record_byte5 = 1;
    yuni.has_native_record_byte5 = true;
    yuni.lv = 4;
    yuni.hp = 0;
    yuni.max_hp = 31;
    yuni.inventory = vec![0x5a].into();
    let mut thor = battle::Unit::default();
    thor.name = "索爾".into();
    thor.native_identity = 0;
    thor.has_native_identity = true;
    thor.map_selector_key = 0;
    thor.has_map_selector_key = true;
    let mut g = Game {
        native_class_ui: Some(class_ui),
        native_shop_ui: Some(shop_ui),
        church_mode: "class".into(),
        church_ids: vec![9],
        party_roster: [(9, yuni), (0, thor)].into(),
        class_change_table: campaign::ClassChangeTable {
            current: [(
                9,
                campaign::ClassChangeCurrent {
                    portrait: 9,
                    default_target: 0x29,
                    special_item: 0x5a,
                    special_target: Some(0x34),
                    ..Default::default()
                },
            )]
            .into(),
            targets: [
                (0x29, campaign::ClassChangeTarget { portrait: 0x29, class_id: 13, ..Default::default() }),
                (0x34, campaign::ClassChangeTarget { portrait: 0x34, class_id: 21, ..Default::default() }),
            ]
            .into(),
        },
        native_church_text_index: 585,
        revive_fee_rates: vec![0, 10, 20, 30, 40, 50],
        gold: 1000,
        ..Default::default()
    };
    assert!(g.compose_church_panel().is_ok(), "native class list unexpectedly fell back");
    assert!(g.begin_native_class_list_opening() && job_frames(&g).0 == 6, "class list opening");
    g.native_class_ui_job = None;
    assert!(g.begin_native_class_list_closing(None) && job_frames(&g) == (5, 320 * 200), "class list closing");
    g.native_class_ui_job = None;
    (g.church_mode, g.church_class_id, g.church_sel) = ("class_confirm".into(), 9, 0);
    assert!(g.compose_church_panel().is_ok(), "native class confirmation unexpectedly fell back");
    assert!(g.begin_native_class_confirmation_opening() && job_frames(&g).0 == 4, "confirmation opening");
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_class_confirmation_closing(None) && job_frames(&g) == (9, 320 * 200),
        "confirmation closing"
    );
    g.native_class_ui_job = None;
    (g.church_mode, g.church_ids, g.church_sel) = ("status_roster".into(), vec![9], 0);
    assert!(g.compose_church_panel().is_ok(), "native church roster unexpectedly fell back");
    assert!(g.begin_native_church_roster_opening() && job_frames(&g).0 == 6, "roster opening");
    g.native_class_ui_job = None;
    assert!(g.begin_native_church_roster_closing(None) && job_frames(&g) == (5, 320 * 200), "roster closing");
    g.native_class_ui_job = None;
    (g.church_mode, g.church_sel) = ("transfer_item".into(), 0);
    (g.church_transfer_source, g.church_transfer_items) = (9, vec![0]);
    g.native_church_text_index = 512;
    assert!(g.compose_church_panel().is_ok(), "native transfer item list unexpectedly fell back");
    assert!(g.begin_native_church_transfer_item_opening() && job_frames(&g).0 == 6, "transfer item opening");
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_transfer_item_closing(None) && job_frames(&g) == (5, 320 * 200),
        "transfer item closing"
    );
    g.native_class_ui_job = None;
    (g.church_mode, g.church_transfer_dest) = ("transfer_full".into(), 0);
    g.native_church_text_index = 510;
    assert!(g.compose_church_panel().is_ok(), "native transfer-full feedback unexpectedly fell back");
    assert!(g.begin_native_church_transfer_full_opening() && job_frames(&g).0 == 6, "transfer-full opening");
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_transfer_full_closing(None) && job_frames(&g) == (5, 320 * 200),
        "transfer-full closing"
    );
    g.native_class_ui_job = None;
    (g.church_mode, g.church_ids, g.church_sel) = ("revive".into(), vec![9], 0);
    g.native_church_text_index = 589;
    assert!(g.compose_church_panel().is_ok(), "native revive candidate list unexpectedly fell back");
    assert!(g.begin_native_church_revive_list_opening() && job_frames(&g).0 == 6, "revive list opening");
    g.native_class_ui_job = None;
    assert!(g.begin_native_church_revive_list_closing(None) && job_frames(&g) == (5, 320 * 200), "revive list closing");
    g.native_class_ui_job = None;
    (g.church_mode, g.church_revive_id, g.church_revive_fee, g.church_sel) = ("revive_confirm".into(), 9, 200, 0);
    assert!(g.compose_church_panel().is_ok(), "native revive confirmation unexpectedly fell back");
    assert!(
        g.begin_native_church_revive_confirmation_opening() && job_frames(&g).0 == 4,
        "revive confirmation opening"
    );
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_revive_confirmation_closing(None) && job_frames(&g) == (9, 320 * 200),
        "revive confirmation closing"
    );
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_revive_choice_closing(None) && job_frames(&g) == (4, 0),
        "revive choice-only closing"
    );
    g.native_class_ui_job = None;
    assert!(g.begin_native_church_revive_success(None), "native revive success timeline unexpectedly fell back");
    let timeline = &g.native_class_ui_job.as_ref().unwrap().timeline;
    assert!(
        timeline.len() == 76 && timeline[0].frame.len() == 320 * 200 && timeline[75].frame.len() == 320 * 200,
        "revive success timeline len={}",
        timeline.len()
    );
    assert_ne!(timeline[9].palette[1], timeline[40].palette[1], "palette rise did not change the DAC");
    g.native_class_ui_job = None;
    g.church_mode = "revive_insufficient".into();
    assert!(g.compose_church_panel().is_ok(), "native insufficient-gold message unexpectedly fell back");
    assert!(
        g.begin_native_church_revive_message_closing(None) && job_frames(&g) == (5, 320 * 200),
        "insufficient-gold closing"
    );
    g.native_class_ui_job = None;
    (g.church_mode, g.native_church_text_index) = ("revive_empty".into(), 586);
    assert!(g.compose_church_panel().is_ok(), "native no-candidate message unexpectedly fell back");
    g.open_native_church_revive_empty();
    assert!(
        g.church_mode == "revive_empty" && g.native_class_ui_job.as_ref().is_some_and(|j| j.frames.len() == 6),
        "no-candidate opening"
    );
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_revive_message_closing(None) && job_frames(&g) == (5, 320 * 200),
        "no-candidate closing"
    );
}

/// Go：`native_church_ui_test.go:156` `TestNativeChurchRuntimeUsesPlayerOriginalSceneAssets`
///
/// 開頭的 `drawNativeChurchMenu`（`r8`）改成 `compose_church_panel`。
#[test]
fn test_native_church_runtime_uses_player_original_scene_assets() {
    let Some((class_ui, _)) = church_assets() else { return };
    let mut g = Game {
        native_class_ui: Some(class_ui),
        church_mode: "menu".into(),
        church_sel: 2,
        native_church_text_index: 585,
        gold: 12345678,
        ..Default::default()
    };
    assert!(g.compose_church_panel().is_ok(), "native steady church menu unexpectedly fell back");
    assert!(
        g.begin_native_church_menu_opening() && g.native_church_ui_job.as_ref().unwrap().frames.len() == 4,
        "native church opening unexpectedly fell back"
    );
    g.native_church_ui_job = None;
    assert!(g.begin_native_church_menu_closing(None), "native church closing unexpectedly fell back");
    let job = g.native_church_ui_job.as_ref().unwrap();
    assert!(job.frames.len() == 4 && job.restore.len() == 320 * 200, "native church closing/restore");
}

/// Go：`native_church_ui_test.go:189` `TestNativeChurchMenuTypedInputDispatchesAllFourServices`
#[test]
fn test_native_church_menu_typed_input_dispatches_all_four_services() {
    let Some((class_ui, _)) = church_assets() else { return };
    for (selection, want_mode) in ["status_roster", "transfer_source", "revive_empty", "class"].into_iter().enumerate()
    {
        let mut yuni = battle::Unit::default();
        yuni.name = "悠妮".into();
        yuni.portrait = 9;
        yuni.hp = 10;
        yuni.max_hp = 10;
        (yuni.inventory, yuni.equipped) = (vec![1].into(), vec![false].into());
        let mut g = Game {
            native_class_ui: Some(class_ui.clone()),
            church_mode: "menu".into(),
            church_sel: selection as i64,
            native_church_text_index: 585,
            party_join_order: vec![9],
            party_roster: [(9, yuni)].into(),
            ..Default::default()
        };
        assert!(
            g.handle_native_church_menu_input(NativeChurchMenuInput { enter: true, ..Default::default() }),
            "selection {selection} was not consumed"
        );
        assert!(
            g.church_mode == "menu" && g.native_church_ui_job.is_some(),
            "selection {selection} published before menu closing: mode={:?}",
            g.church_mode
        );
        for steps in 0.. {
            let Some(job) = g.native_church_ui_job.as_mut() else { break };
            assert!(steps < 8, "selection {selection} closing did not settle");
            job.drawn = true;
            g.step_native_church_ui_lifecycle(GameInstant::default());
        }
        assert_eq!(g.church_mode, want_mode, "selection {selection}");
        if selection < 2 {
            assert_eq!(g.church_ids.len(), 1, "selection {selection} roster={:?}", g.church_ids);
        }
    }
}

fn church_status_game(class_ui: NativeClassUIAssets) -> Game {
    let mut unit = native_item_panel_test_unit();
    (unit.native_identity, unit.has_native_identity) = (9, true);
    (unit.map_selector_key, unit.has_map_selector_key) = (9, true);
    unit.native_command_mask = [1, 0, 0, 0, 0];
    Game {
        native_class_ui: Some(class_ui),
        native_church_text_index: 585,
        party_roster: [(9, unit)].into(),
        party_join_order: vec![9],
        church_mode: "status_roster".into(),
        church_ids: vec![9],
        church_status_id: -1,
        native_command_book: vec![battle::NativeCommandRecord { id: 0, mp_cost: 2, ..Default::default() }],
        ..Default::default()
    }
}

/// Go：`native_church_status_ui_test.go:39` `TestNativeChurchStatusUsesSeparatedAssetsWithoutOriginalArchives`
#[test]
fn test_native_church_status_uses_separated_assets_without_original_archives() {
    let Some((class_ui, _)) = church_assets() else { return };
    let mut g = church_status_game(class_ui);
    let (status, commands) = g.prepare_native_church_status(9).expect("prepareNativeChurchStatus");
    assert!(
        status.len() == 320 * 200 && commands.len() == 320 * 200,
        "status={} commands={}",
        status.len(),
        commands.len()
    );
    assert!(
        g.begin_native_church_status(9) && g.church_mode == "status_view" && job_frames(&g).0 == 12,
        "native status twelve-frame opening did not start"
    );
    g.native_class_ui_job = None;
    assert!(
        g.begin_native_church_status_command_transition() && job_frames(&g).0 == 14,
        "native status-to-command fourteen-frame transition did not start"
    );
    g.native_class_ui_job = None;
    g.church_mode = "status_commands".into();
    let panel = g.church_command_panel.clone();
    g.close_native_church_status(&panel);
    assert_eq!(job_frames(&g), (12, 320 * 200), "native command panel twelve-frame closing did not start");
}

/// Go：`native_church_status_ui_test.go:85` `TestNativeChurchStatusTypedInputRoundTrip`
#[test]
fn test_native_church_status_typed_input_round_trip() {
    let Some((class_ui, shop_ui)) = church_assets() else { return };
    let mut g = church_status_game(class_ui);
    g.native_shop_ui = Some(shop_ui);
    assert!(
        g.handle_native_church_status_input(NativeChurchStatusInput { enter: true, ..Default::default() }),
        "status roster confirmation was not consumed"
    );
    assert_eq!(g.church_mode, "status_roster", "status published before roster closing");
    drain_class_jobs(&mut g, "status opening");
    assert!(
        g.church_mode == "status_view" && g.church_status_id == 9,
        "status mode={:?} id={}",
        g.church_mode,
        g.church_status_id
    );
    assert!(
        g.handle_native_church_status_input(NativeChurchStatusInput { enter: true, ..Default::default() }),
        "status-to-command confirmation was not consumed"
    );
    drain_class_jobs(&mut g, "status-to-command");
    assert_eq!(g.church_mode, "status_commands");
    assert!(
        g.handle_native_church_status_input(NativeChurchStatusInput { escape: true, ..Default::default() }),
        "command panel escape was not consumed"
    );
    drain_class_jobs(&mut g, "command return");
    assert!(
        g.church_mode == "status_roster" && g.church_status_id == -1 && g.church_ids.len() == 1,
        "return mode={:?} id={} roster={:?}",
        g.church_mode,
        g.church_status_id,
        g.church_ids
    );
}

/// Go：`native_church_transfer_path_test.go:13` `newNativeChurchTransferPathGame`
fn new_native_church_transfer_path_game() -> Option<Game> {
    let (class_ui, shop_ui) = church_assets()?;
    let mut source = set_native_transfer_inventory(native_item_panel_test_unit(), &[0, 1]);
    (source.native_identity, source.has_native_identity) = (0, true);
    (source.map_selector_key, source.has_map_selector_key) = (0, true);
    let mut destination = set_native_transfer_inventory(native_item_panel_test_unit(), &[]);
    (destination.native_identity, destination.has_native_identity) = (9, true);
    (destination.map_selector_key, destination.has_map_selector_key) = (9, true);
    let mut g = Game {
        native_class_ui: Some(class_ui),
        native_shop_ui: Some(shop_ui),
        native_church_text_index: 512,
        church_mode: "transfer_source".into(),
        church_ids: vec![0, 9],
        church_transfer_source: -1,
        church_transfer_item: -1,
        church_transfer_dest: -1,
        party_join_order: vec![0, 9],
        party_roster: [(0, source), (9, destination)].into(),
        ..Default::default()
    };
    attach_official_locale(&mut g);
    Some(g)
}

/// Go：`native_church_transfer_path_test.go:58` `enterNativeChurchTransferDestination`
fn enter_native_church_transfer_destination(g: &mut Game) {
    let enter = NativeChurchTransferInput { enter: true, ..Default::default() };
    assert!(g.handle_native_church_transfer_input(enter), "source input");
    drain_class_jobs(g, "church transfer job");
    assert_eq!(g.church_mode, "transfer_item", "source mode");
    assert!(g.handle_native_church_transfer_input(enter), "item input");
    drain_class_jobs(g, "church transfer job");
    assert_eq!(g.church_mode, "transfer_dest", "item mode");
}

/// Go：`native_church_transfer_path_test.go:76` `TestNativeChurchTransferTypedInputSuccessAndCancel`
#[test]
fn test_native_church_transfer_typed_input_success_and_cancel() {
    let Some(mut g) = new_native_church_transfer_path_game() else { return };
    let want = g.party_roster[&0].clone();
    enter_native_church_transfer_destination(&mut g);
    g.handle_native_church_transfer_input(NativeChurchTransferInput { escape: true, ..Default::default() });
    drain_class_jobs(&mut g, "church transfer job");
    assert!(
        g.church_mode == "transfer_source" && g.party_roster[&0] == want,
        "destination cancel changed source or failed to return"
    );
    enter_native_church_transfer_destination(&mut g);
    g.handle_native_church_transfer_input(NativeChurchTransferInput { delta: 1, ..Default::default() });
    g.handle_native_church_transfer_input(NativeChurchTransferInput { enter: true, ..Default::default() });
    drain_class_jobs(&mut g, "church transfer job");
    assert!(
        g.church_mode == "transfer_source"
            && *g.party_roster[&0].inventory == [1]
            && *g.party_roster[&9].inventory == [0],
        "cross-character transfer result source={:?} destination={:?}",
        g.party_roster[&0].inventory,
        g.party_roster[&9].inventory
    );
}

/// Go：`native_church_transfer_path_test.go:98` `TestNativeChurchTransferTypedInputFullIsAtomic`
#[test]
fn test_native_church_transfer_typed_input_full_is_atomic() {
    let Some(mut g) = new_native_church_transfer_path_game() else { return };
    let full = set_native_transfer_inventory(g.party_roster[&9].clone(), &[0; 8]);
    g.party_roster.insert(9, full);
    let (want_source, want_destination) = (g.party_roster[&0].clone(), g.party_roster[&9].clone());
    enter_native_church_transfer_destination(&mut g);
    g.handle_native_church_transfer_input(NativeChurchTransferInput { delta: 1, ..Default::default() });
    g.handle_native_church_transfer_input(NativeChurchTransferInput { enter: true, ..Default::default() });
    drain_class_jobs(&mut g, "church transfer job");
    assert!(
        g.church_mode == "transfer_full" && g.party_roster[&0] == want_source && g.party_roster[&9] == want_destination,
        "full destination leaked a transaction: mode={:?}",
        g.church_mode
    );
    g.handle_native_church_transfer_input(NativeChurchTransferInput { escape: true, ..Default::default() });
    drain_class_jobs(&mut g, "church transfer job");
    assert_eq!(g.church_mode, "transfer_source", "full return mode");
}

/// Go：`native_church_transfer_path_test.go:117` `TestNativeChurchTransferTypedInputSelfReordersItem`
#[test]
fn test_native_church_transfer_typed_input_self_reorders_item() {
    let Some(mut g) = new_native_church_transfer_path_game() else { return };
    enter_native_church_transfer_destination(&mut g);
    g.handle_native_church_transfer_input(NativeChurchTransferInput { enter: true, ..Default::default() });
    drain_class_jobs(&mut g, "church transfer job");
    let got = &g.party_roster[&0];
    assert!(
        g.church_mode == "transfer_source" && *got.inventory == [1, 0] && *got.equipped == [false, false],
        "self transfer mode={:?} inventory={:?} equipped={:?}",
        g.church_mode,
        got.inventory,
        got.equipped
    );
}

/// Go：`native_church_class_path_test.go:16` `newNativeChurchClassPathGame`
fn new_native_church_class_path_game() -> Option<Game> {
    let (class_ui, _) = church_assets()?;
    let mut unit = battle::Unit::default();
    unit.name = "悠妮".into();
    unit.portrait = 9;
    unit.battle_fig = 9;
    unit.has_battle_fig = true;
    unit.class_id = 5;
    unit.native_record_class = 5;
    unit.has_native_record_class = true;
    unit.native_identity = 9;
    unit.has_native_identity = true;
    unit.map_selector_key = 9;
    unit.has_map_selector_key = true;
    unit.lv = 20;
    unit.exp = 31.0;
    unit.hp = 22;
    unit.max_hp = 30;
    unit.mp = 7;
    unit.max_mp = 10;
    unit.ap = 20;
    unit.dp = 18;
    unit.dx = 12;
    unit.mv = 5;
    (unit.inventory, unit.equipped) = (vec![0x5a, 0x64].into(), vec![false, true].into());
    unit.inventory_slots = vec![0x5a, 0x64, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff].into();
    unit.native_inventory_flags = vec![0, 0x40, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    let mut g = Game {
        native_class_ui: Some(class_ui),
        native_church_text_index: 585,
        church_mode: "class".into(),
        church_ids: vec![9],
        church_class_id: -1,
        party_join_order: vec![9],
        party_roster: [(9, unit)].into(),
        class_change_table: campaign::ClassChangeTable {
            current: [(
                9,
                campaign::ClassChangeCurrent {
                    portrait: 9,
                    default_target: 0x29,
                    special_item: 0x5a,
                    special_target: Some(0x34),
                    ..Default::default()
                },
            )]
            .into(),
            targets: [
                (0x29, campaign::ClassChangeTarget { portrait: 0x29, class_id: 13, ..Default::default() }),
                (0x34, campaign::ClassChangeTarget { portrait: 0x34, class_id: 21, mobility_increment: 2 }),
            ]
            .into(),
        },
        class_change_growth: [(
            0x34,
            campaign::ClassChangeGrowth { ap: [10, 11], dp: [20, 21], dx: [30, 31], hp: [40, 41], mp: [50, 51] },
        )]
        .into(),
        shop_item_stats: [(0x64, campaign::ItemStats { ap: 3, dp: 2, hit: 1, ev: 2, mv: 1, ..Default::default() })]
            .into(),
        rng: Some(battle::GoMathRand::new(1)),
        ..Default::default()
    };
    attach_official_locale(&mut g);
    Some(g)
}

/// Go：`native_church_class_path_test.go:78` `enterNativeChurchClassConfirmation`
fn enter_native_church_class_confirmation(g: &mut Game, screen: &mut Picture) {
    assert!(
        g.handle_native_church_class_input(NativeChurchClassInput { enter: true, ..Default::default() }),
        "class list input"
    );
    draw_class_jobs(g, screen, "class job");
    assert!(
        g.church_mode == "class_confirm" && g.church_class_id == 9 && g.church_branches.len() == 1,
        "class confirmation mode={:?} id={} branches={:?}",
        g.church_mode,
        g.church_class_id,
        g.church_branches
    );
}

/// Go：`native_church_class_path_test.go:89` `TestNativeChurchClassTypedInputCancelIsAtomic`
#[test]
fn test_native_church_class_typed_input_cancel_is_atomic() {
    let Some(mut g) = new_native_church_class_path_game() else { return };
    let mut screen = Picture::new_image(640, 400);
    let want = g.party_roster[&9].clone();
    enter_native_church_class_confirmation(&mut g, &mut screen);
    g.handle_native_church_class_input(NativeChurchClassInput { escape: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "class job");
    assert!(g.church_mode == "class" && g.party_roster[&9] == want, "class cancel changed persistent unit");
}

/// Go：`native_church_class_path_test.go:100` `TestNativeChurchClassTypedInputMissingTargetFailsClosed`
#[test]
fn test_native_church_class_typed_input_missing_target_fails_closed() {
    let Some(mut g) = new_native_church_class_path_game() else { return };
    let want = g.party_roster[&9].clone();
    g.class_change_table.targets.clear();
    g.handle_native_church_class_input(NativeChurchClassInput { enter: true, ..Default::default() });
    assert!(
        g.church_mode == "class"
            && g.native_class_ui_job.is_none()
            && g.party_roster[&9] == want
            && g.msg == "缺少原版轉職目標資料",
        "missing target leaked state: mode={:?} msg={:?}",
        g.church_mode,
        g.msg
    );
}

/// Go：`native_church_class_path_test.go:111` `TestNativeChurchClassTypedInputSuccessPublishesCompleteUnit`
#[test]
fn test_native_church_class_typed_input_success_publishes_complete_unit() {
    let Some(mut g) = new_native_church_class_path_game() else { return };
    let mut screen = Picture::new_image(640, 400);
    enter_native_church_class_confirmation(&mut g, &mut screen);
    g.handle_native_church_class_input(NativeChurchClassInput { enter: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "class job");
    let changed = &g.party_roster[&9];
    assert!(
        g.church_mode == "class"
            && changed.portrait == 0x34
            && changed.class_id == 21
            && changed.native_record_class == 21
            && changed.map_selector_key == 0x34
            && changed.mv == 8
            && changed.exp == 0.0
            && *changed.inventory == [0x64]
            && *changed.equipped == [true],
        "class success mode={:?} msg={:?} portrait={} class={} mv={} inventory={:?}",
        g.church_mode,
        g.msg,
        changed.portrait,
        changed.class_id,
        changed.mv,
        changed.inventory
    );
}

/// Go：`native_church_revive_path_test.go:15` `newNativeChurchRevivePathGame`
fn new_native_church_revive_path_game(gold: i64) -> Option<Game> {
    let (class_ui, shop_ui) = church_assets()?;
    let mut dead = native_item_panel_test_unit();
    (dead.name, dead.hp, dead.max_hp, dead.on_field) = ("亞雷斯".into(), 0, 24, false);
    dead.lv = 3;
    (dead.native_record_byte5, dead.has_native_record_byte5) = (1, true);
    (dead.native_record_class, dead.has_native_record_class) = (1, true);
    (dead.native_identity, dead.has_native_identity) = (0, true);
    (dead.map_selector_key, dead.has_map_selector_key) = (0, true);
    let mut g = Game {
        native_class_ui: Some(class_ui),
        native_shop_ui: Some(shop_ui),
        native_church_text_index: 589,
        church_mode: "revive".into(),
        church_ids: vec![0],
        church_revive_id: -1,
        gold,
        revive_fee_rates: vec![0, 7],
        party_join_order: vec![0],
        party_roster: [(0, dead)].into(),
        ..Default::default()
    };
    attach_official_locale(&mut g);
    Some(g)
}

/// Go：`native_church_revive_path_test.go:73` `enterNativeChurchReviveConfirmation`
fn enter_native_church_revive_confirmation(g: &mut Game, screen: &mut Picture) {
    assert!(
        g.handle_native_church_revive_input(NativeChurchReviveInput { enter: true, ..Default::default() }),
        "revive list input"
    );
    draw_class_jobs(g, screen, "revive job");
    assert!(
        g.church_mode == "revive_confirm" && g.church_revive_fee == 21,
        "confirm mode={:?} fee={}",
        g.church_mode,
        g.church_revive_fee
    );
}

/// Go：`native_church_revive_path_test.go:83` `TestNativeChurchReviveTypedInputCancelAndInsufficientAreAtomic`
#[test]
fn test_native_church_revive_typed_input_cancel_and_insufficient_are_atomic() {
    let Some(mut g) = new_native_church_revive_path_game(20) else { return };
    let mut screen = Picture::new_image(640, 400);
    let want = g.party_roster[&0].clone();
    enter_native_church_revive_confirmation(&mut g, &mut screen);
    g.handle_native_church_revive_input(NativeChurchReviveInput { escape: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "revive job");
    assert!(
        g.church_mode == "revive" && g.gold == 20 && g.party_roster[&0] == want,
        "revive cancel changed gold or unit"
    );
    enter_native_church_revive_confirmation(&mut g, &mut screen);
    g.handle_native_church_revive_input(NativeChurchReviveInput { enter: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "revive job");
    assert!(
        g.church_mode == "revive_insufficient" && g.gold == 20 && g.party_roster[&0] == want,
        "insufficient revive changed gold or unit: mode={:?}",
        g.church_mode
    );
}

/// Go：`native_church_revive_path_test.go:100` `TestNativeChurchReviveTypedInputSuccessReachesEmptyThenMenu`
#[test]
fn test_native_church_revive_typed_input_success_reaches_empty_then_menu() {
    let Some(mut g) = new_native_church_revive_path_game(100) else { return };
    let mut screen = Picture::new_image(640, 400);
    enter_native_church_revive_confirmation(&mut g, &mut screen);
    g.handle_native_church_revive_input(NativeChurchReviveInput { enter: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "revive job");
    let unit = &g.party_roster[&0];
    assert!(
        g.church_mode == "revive_empty" && g.gold == 79 && unit.hp == 24 && unit.on_field,
        "revive result mode={:?} gold={} hp={} on_field={} msg={:?}",
        g.church_mode,
        g.gold,
        unit.hp,
        unit.on_field,
        g.msg
    );
    g.handle_native_church_revive_input(NativeChurchReviveInput { enter: true, ..Default::default() });
    draw_class_jobs(&mut g, &mut screen, "revive job");
    assert_eq!(g.church_mode, "menu", "empty feedback return mode");
}

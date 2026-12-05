//! Go 來源：`remake/cmd/fd2/native_shop_shot_party_test.go`（13 個測試，期望值不改）。
//!
//! 與 Go 的差異：
//! - Go 的解析函式回傳零值加 `ok`；Rust 回 `Option`，`None` 對應「全部零值且 `ok == false`」。
//! - Go 的 `t.Setenv("FD2_ORIGINAL_FDOTHER", ...)` 在 Rust 不需要：素材載入器只讀 `FD2_ASSET_PACK` 的分離素材。
//! - 裝備面板：Go 斷言 `nativeItemPanel != nil`、`itemAnimStep == 11`、`nativeItemPanelRecord` 與
//!   `nativeItemPanelAssets`；Rust 的獨立裝備面板是合成在畫格裡的（`composite_equip_panel`，穩定狀態是第 0 步，等於 Go 的
//!   第 11 步），沒有這幾個欄位，改斷言 `native_item_panel_base` 的長度並實際合成一次面板。
//! - 轉移成功的存讀檔往返要用獨立的 `XDG_DATA_HOME`，Rust 以子行程帶環境（`f_child_env`）。

use super::*;
use crate::game::native_shop_equip_ui::composite_equip_panel;
use crate::test_support;

fn ok_or_zero<T: PartialEq + std::fmt::Debug>(got: Option<T>, want: Option<T>, spec: &str, name: &str) {
    assert_eq!(got, want, "{name}({spec:?})");
}

fn s(v: &str) -> String {
    v.to_string()
}

/// Go：`native_shop_shot_party_test.go:14` `TestParseNativeShopEquipmentRecipientShotState`
#[test]
fn test_parse_native_shop_equipment_recipient_shot_state() {
    // (spec, good, selection, start, cycle, gold)；None 是 Go 的 ok == false。
    type Want = Option<(i64, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("0,0,0,0,1000", Some((0, 0, 0, 0, 1000))),
        ("3,2,1,2,99999999", Some((3, 2, 1, 2, 99999999))),
        ("-1,0,0,0,1000", None),
        ("0,-1,0,0,1000", None),
        ("0,0,-1,0,1000", None),
        ("0,0,0,-1,1000", None),
        ("0,0,0,3,1000", None),
        ("0,0,0,0,-1", None),
        ("0,0,0,0,100000000", None),
        ("0,0,0,0", None),
        ("0,0,0,0,1,2", None),
        ("x,0,0,0,1", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(
            parse_native_shop_equipment_recipient_shot_state(spec),
            want,
            spec,
            "parseNativeShopEquipmentRecipientShotState",
        );
    }
}

/// Go：`native_shop_shot_party_test.go:56` `TestParseNativeShopEquipShotState`
#[test]
fn test_parse_native_shop_equip_shot_state() {
    type Want = Option<(String, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("roster,0,0,0,0", Some((s("roster"), 0, 0, 0, 0))),
        ("panel,3,2,1,99999999", Some((s("panel"), 3, 2, 1, 99999999))),
        ("items,0,0,0,0", None),
        ("roster,0,1,0,0", None),
        ("panel,-1,0,0,0", None),
        ("panel,0,-1,0,0", None),
        ("panel,0,0,-1,0", None),
        ("panel,0,0,0,-1", None),
        ("panel,0,0,0,100000000", None),
        ("panel,0,0,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(parse_native_shop_equip_shot_state(spec), want, spec, "parseNativeShopEquipShotState");
    }
}

/// Go：`native_shop_shot_party_test.go:90` `TestParseNativeShopTransferShotState`
#[test]
fn test_parse_native_shop_transfer_shot_state() {
    type Want = Option<(String, i64, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("intro,0,0,0,0,0", Some((s("intro"), 0, 0, 0, 0, 0))),
        ("source,3,0,0,1,99999999", Some((s("source"), 3, 0, 0, 1, 99999999))),
        ("items,1,2,0,0,37", Some((s("items"), 1, 2, 0, 0, 37))),
        ("dest_prompt,0,1,0,0,0", Some((s("dest_prompt"), 0, 1, 0, 0, 0))),
        ("dest,0,1,2,0,0", Some((s("dest"), 0, 1, 2, 0, 0))),
        ("full,0,0,0,0,0", None),
        ("intro,-1,0,0,0,0", None),
        ("source,0,-1,0,0,0", None),
        ("items,0,0,-1,0,0", None),
        ("dest,0,0,0,-1,0", None),
        ("dest,0,0,0,0,100000000", None),
        ("intro,0,0,0,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(parse_native_shop_transfer_shot_state(spec), want, spec, "parseNativeShopTransferShotState");
    }
}

/// Go：`native_shop_shot_party_test.go:130` `TestParseNativeShopTransferSuccessShotState`
#[test]
fn test_parse_native_shop_transfer_success_shot_state() {
    let cases: Vec<(&str, Option<NativeShopTransferSuccessShotState>)> = vec![
        ("success_intro,0,0,1,0,0,0,0", Some((s("success_intro"), 0, 0, 1, 0, 0, 0, 0))),
        ("success_items,0,0,1,1,2,0,99999999", Some((s("success_items"), 0, 0, 1, 1, 2, 0, 99999999))),
        ("intro,0,0,1,0,0,0,0", None),
        ("success_intro,0,0,1,1,0,0,0", None),
        ("success_intro,0,0,1,0,0,0,-1", None),
        ("success_items,0,0,1,1,2,0,100000000", None),
        ("success_items,0,0,1,1,2,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(
            parse_native_shop_transfer_success_shot_state(spec),
            want,
            spec,
            "parseNativeShopTransferSuccessShotState",
        );
    }
}

/// Go：`native_shop_shot_party_test.go:162` `TestParseNativeShopSellShotState`
#[test]
fn test_parse_native_shop_sell_shot_state() {
    type Want = Option<(String, i64, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("roster,0,0,0,0,0", Some((s("roster"), 0, 0, 0, 0, 0))),
        ("items,1,2,0,2,99999999", Some((s("items"), 1, 2, 0, 2, 99999999))),
        ("unknown,0,0,0,0,0", None),
        ("roster,-1,0,0,0,0", None),
        ("items,0,0,0,3,0", None),
        ("items,0,0,0,0,100000000", None),
        ("items,0,0,0,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(parse_native_shop_sell_shot_state(spec), want, spec, "parseNativeShopSellShotState");
    }
}

/// Go：`native_shop_shot_party_test.go:190` `TestParseNativeShopSellConfirmShotState`
#[test]
fn test_parse_native_shop_sell_confirm_shot_state() {
    type Want = Option<(i64, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("0,0,0,0,0", Some((0, 0, 0, 0, 0))),
        ("1,2,1,3,99999999", Some((1, 2, 1, 3, 99999999))),
        ("-1,0,0,0,0", None),
        ("0,0,2,0,0", None),
        ("0,0,0,4,0", None),
        ("0,0,0,0,100000000", None),
        ("0,0,0,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(parse_native_shop_sell_confirm_shot_state(spec), want, spec, "parseNativeShopSellConfirmShotState");
    }
}

/// Go：`native_shop_shot_party_test.go:216` `TestParseNativeShopSellSuccessShotState`
#[test]
fn test_parse_native_shop_sell_success_shot_state() {
    type Want = Option<(String, i64, i64, i64, i64)>;
    let cases: Vec<(&str, Want)> = vec![
        ("timeline,0,0,0,0", Some((s("timeline"), 0, 0, 0, 0))),
        ("credit,1,2,62,99999999", Some((s("credit"), 1, 2, 62, 99999999))),
        ("return,0,0,2,0", Some((s("return"), 0, 0, 2, 0))),
        ("success,0,0,0,0", None),
        ("return,0,0,3,0", None),
        ("timeline,-1,0,0,0", None),
        ("credit,0,0,0,100000000", None),
        ("timeline,0,0,0", None),
    ];
    for (spec, want) in cases {
        ok_or_zero(parse_native_shop_sell_success_shot_state(spec), want, spec, "parseNativeShopSellSuccessShotState");
    }
}

/// 商店截圖測試共用的素材（Go 每個測試開頭的 `loadNativeClassUIAssets`、`loadNativeShopUIAssets`、`campaign.Load`、
/// `LoadShopEligibility`、`LoadItemStats`）。素材缺席時回 `None`，`FD2_REQUIRE_ORIGINAL=1` 下失敗。
pub(crate) struct ShopShotAssets {
    shared: NativeClassUIAssets,
    shop: NativeShopUIAssets,
    campaign: campaign::Campaign,
    types: BTreeMap<i64, i64>,
    equip: BTreeMap<i64, Vec<i64>>,
    stats: BTreeMap<i64, campaign::ItemStats>,
}

pub(crate) fn load_shop_shot_assets() -> Option<ShopShotAssets> {
    test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    let campaign = campaign::load(&asset_path("assets/scenarios/campaign_full.json")).expect("campaign.Load");
    let (types, equip) = campaign::load_shop_eligibility(
        &asset_path("assets/data/item.json"),
        &asset_path("assets/data/class_equip_types.json"),
    )
    .expect("LoadShopEligibility");
    let stats = campaign::load_item_stats(&asset_path("assets/data/item.json")).expect("LoadItemStats");
    Some(ShopShotAssets { shared, shop, campaign, types, equip, stats })
}

impl ShopShotAssets {
    /// Go 各測試的 `newGame`：停在 `shop_ch02_weapon` 的截圖模式遊戲，尚未載入隊伍。
    pub(crate) fn new_game(&self, shot_path: &str) -> Game {
        let mut runner = campaign::new_runner(&self.campaign);
        runner.cur = "shop_ch02_weapon".into();
        Game {
            shot_path: shot_path.into(),
            camp: Some(runner),
            native_ui_palette: self.shared.palette.clone(),
            native_class_ui: Some(self.shared.clone()),
            native_shop_ui: Some(self.shop.clone()),
            shop_item_types: self.types.clone(),
            shop_equip_types: self.equip.clone(),
            shop_item_stats: self.stats.clone(),
            ..Default::default()
        }
    }

    /// 載入 `ch00_pre` 隊伍並進入第 2 章武器店，清掉開框工作（Go 的 `setup`）。
    pub(crate) fn new_party_game(&self, shot_path: &str) -> Game {
        let mut g = self.new_game(shot_path);
        g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch00_pre.json")
            .expect("materializeShotPartyFromBinding");
        assert!(g.setup_native_shop(), "ch02 weapon shop did not admit native owner");
        g.native_shop_ui_job = None;
        g
    }
}

fn is_frame(frame: Option<Vec<u8>>) -> bool {
    frame.is_some_and(|f| f.len() == 320 * 200)
}

/// Go：`native_shop_shot_party_test.go:236` `TestNativeShopEquipmentRecipientShotUsesBindingPartyProjection`
#[test]
fn test_native_shop_equipment_recipient_shot_uses_binding_party_projection() {
    let Some(assets) = load_shop_shot_assets() else { return };
    let mut g = assets.new_game("recipient.png");
    g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch00_pre.json").unwrap();
    assert_eq!(g.party_join_order, vec![0, 9, 4, 30], "binding party order");
    assert!(g.setup_native_shop(), "ch02 weapon shop did not admit native owner");
    g.native_shop_ui_job = None;
    assert!(
        g.set_native_shop_equipment_recipient_shot_state(0, 0, 0, 1, 1000),
        "equipment recipient state rejected verified binding party"
    );
    assert_eq!(g.native_shop_recipient_cycle, 1, "recipient cycle");
    assert_eq!(g.shop_recipients, vec![0, 9, 4], "equipment recipients, want original visible order");
    let want_stats: BTreeMap<i64, ([i64; 4], [i64; 4])> = BTreeMap::from([
        (0, ([16, 12, 97, 2], [16, 6, 97, 2])),
        (9, ([11, 7, 86, 1], [11, 4, 86, 1])),
        (4, ([26, 6, 92, 2], [26, 6, 92, 2])),
    ]);
    for id in g.shop_recipients.clone() {
        let unit = g.party_roster[&id].clone();
        let record = campaign::native_shop_equipment_record_for_unit(Some(&unit)).unwrap();
        let current = campaign::native_shop_equipment_current_stats(&record).unwrap();
        let candidate = campaign::native_shop_equipment_candidate_stats(
            &record,
            0x80,
            &g.native_shop_ui.as_ref().unwrap().effect_rows,
        )
        .unwrap();
        let (want_current, want_candidate) = want_stats[&id];
        assert!(
            current == want_current && candidate == want_candidate,
            "recipient {id} stats current={current:?} candidate={candidate:?} want={want_current:?}/{want_candidate:?}"
        );
    }
    assert!(is_frame(g.compose_native_shop_recipient()), "equipment recipient did not pass final compositor admission");

    let (old_mode, old_selection, old_start, old_gold) =
        (g.native_shop_mode.clone(), g.shop_recipient_sel, g.native_shop_recipient_start, g.gold);
    assert!(
        !g.set_native_shop_equipment_recipient_shot_state(0, 3, 0, 0, 1000)
            && g.native_shop_mode == old_mode
            && g.shop_recipient_sel == old_selection
            && g.native_shop_recipient_start == old_start
            && g.gold == old_gold,
        "out-of-range recipient state did not fail atomically"
    );
}

/// Go：`native_shop_shot_party_test.go:326` `TestNativeShopEquipShotUsesBindingPartyProjection`
#[test]
fn test_native_shop_equip_shot_uses_binding_party_projection() {
    let Some(assets) = load_shop_shot_assets() else { return };

    let mut roster = assets.new_party_game("equip.png");
    assert!(
        roster.set_native_shop_equip_shot_state("roster", 0, 0, 0, 0) && roster.native_shop_mode == "equip_roster",
        "standalone equip roster rejected verified binding party"
    );
    assert!(
        is_frame(roster.compose_native_shop_equip_roster_frame()),
        "standalone equip roster did not pass final compositor admission"
    );

    let mut panel = assets.new_party_game("equip.png");
    assert!(
        panel.set_native_shop_equip_shot_state("panel", 0, 0, 0, 0)
            && panel.native_shop_mode == "equip_panel"
            && panel.item_sel == 0,
        "standalone equip panel rejected verified binding party"
    );
    // Go 在這裡斷言 nativeItemPanel、itemAnimStep == 11、nativeItemPanelRecord 與 nativeItemPanelAssets；
    // Rust 的面板是畫格合成（第 0 步 == Go 第 11 步），改驗面板底圖並實際合成一次。
    assert_eq!(
        panel.native_item_panel_base.len(),
        320 * 200,
        "standalone equip panel did not pass production item-panel admission"
    );
    let (stable, ok) = panel.compose_native_shop_stable();
    assert!(ok, "equip panel stable frame");
    assert!(
        composite_equip_panel(&stable, &panel.native_item_panel_base, 0).is_ok_and(|f| f.len() == 320 * 200),
        "standalone equip panel did not composite"
    );

    let (old_mode, old_sel, old_start, old_gold) = (
        panel.native_shop_mode.clone(),
        panel.native_shop_equip_unit_sel,
        panel.native_shop_equip_roster_top,
        panel.gold,
    );
    assert!(
        !panel.set_native_shop_equip_shot_state("panel", 0, 0, 1, 0)
            && panel.native_shop_mode == old_mode
            && panel.native_shop_equip_unit_sel == old_sel
            && panel.native_shop_equip_roster_top == old_start
            && panel.gold == old_gold,
        "invalid standalone equip window did not fail atomically"
    );
}

/// Go：`native_shop_shot_party_test.go:408` `TestNativeShopEquipShotLoadGameAdmission`
///
/// Go 以 `t.Setenv` 設環境再呼叫 `loadGame()`；Rust 的環境變數由子行程帶入。
#[test]
fn test_native_shop_equip_shot_load_game_admission() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let name = "test_native_shop_equip_shot_load_game_admission";
    if f_child_env(module_path!(), name, |dir| shot_party_load_game_env("equip.png", dir)).is_none() {
        return;
    }
    let mut g = load_game().unwrap();
    assert!(g.load_err.is_empty(), "loadGame screenshot bootstrap: {}", g.load_err);
    assert!(
        g.native_shop_mode == "menu" && g.party_join_order.len() == 4,
        "loadGame native shop mode={:?} party={:?}",
        g.native_shop_mode,
        g.party_join_order
    );
    assert!(
        g.set_native_shop_equip_shot_state("roster", 0, 0, 0, 0),
        "loadGame screenshot bootstrap rejected standalone equip roster"
    );
}

/// `loadGame()` 的截圖環境（Go 各 `LoadGameAdmission` 測試開頭的 `t.Setenv` 一組）。
fn shot_party_load_game_env(shot: &str, dir: &std::path::Path) -> Vec<(&'static str, std::ffi::OsString)> {
    vec![
        ("XDG_DATA_HOME", dir.into()),
        ("FD2_TITLE", "0".into()),
        ("FD2_SHOT", dir.join(shot).into()),
        ("FD2_CAMPAIGN", "assets/scenarios/campaign_full.json".into()),
        ("FD2_CAMP_NODE", "shop_ch02_weapon".into()),
        ("FD2_SHOT_PARTY_BINDING", "assets/cutscenes/bindings/ch00_pre.json".into()),
        ("FD2_MUTE", "1".into()),
        ("FD2_NATIVE_SAVE", "".into()),
    ]
}

/// Go：`native_shop_shot_party_test.go:441` `TestNativeShopTransferShotUsesBindingPartyProjection`
#[test]
fn test_native_shop_transfer_shot_uses_binding_party_projection() {
    let Some(assets) = load_shop_shot_assets() else { return };
    for (mode, want_mode) in [
        ("intro", "transfer_intro"),
        ("source", "transfer_source"),
        ("items", "transfer_items"),
        ("dest_prompt", "transfer_dest_prompt"),
        ("dest", "transfer_dest"),
    ] {
        let mut g = assets.new_party_game("transfer.png");
        assert!(
            g.set_native_shop_transfer_shot_state(mode, 0, 0, 0, 0, 0)
                && g.native_shop_mode == want_mode
                && g.native_shop_ui_job.is_none(),
            "transfer state {mode:?} rejected binding party: mode={:?}",
            g.native_shop_mode
        );
        let frame = match mode {
            "intro" | "dest_prompt" => g.compose_native_shop_transfer_message(),
            "source" | "dest" => g.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]),
            "items" => g.compose_native_shop_transfer_frame(&["transfer_items"]),
            _ => None,
        };
        assert!(is_frame(frame), "transfer state {mode:?} failed final compositor admission");
    }

    let mut invalid = assets.new_party_game("transfer.png");
    let (old_mode, old_gold) = (invalid.native_shop_mode.clone(), invalid.gold);
    assert!(
        !invalid.set_native_shop_transfer_shot_state("dest", 4, 0, 0, 0, 37)
            && invalid.native_shop_mode == old_mode
            && invalid.gold == old_gold,
        "invalid transfer source did not fail atomically"
    );
}

/// Go：`native_shop_shot_party_test.go:512` `TestNativeShopTransferShotLoadGameAdmission`
#[test]
fn test_native_shop_transfer_shot_load_game_admission() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let name = "test_native_shop_transfer_shot_load_game_admission";
    if f_child_env(module_path!(), name, |dir| shot_party_load_game_env("transfer.png", dir)).is_none() {
        return;
    }
    let mut g = load_game().unwrap();
    assert!(g.load_err.is_empty(), "loadGame screenshot bootstrap: {}", g.load_err);
    assert!(
        g.native_shop_mode == "menu" && g.party_join_order.len() == 4,
        "loadGame native shop mode={:?} party={:?}",
        g.native_shop_mode,
        g.party_join_order
    );
    assert!(
        g.set_native_shop_transfer_shot_state("items", 0, 0, 0, 0, 0) && g.native_shop_mode == "transfer_items",
        "loadGame screenshot bootstrap rejected transfer items"
    );
}

/// Go：`native_shop_shot_party_test.go:540` `TestNativeShopTransferSuccessShotMutatesPrivateBindingParty`
///
/// Go 以 `t.Setenv("XDG_DATA_HOME", t.TempDir())` 並清掉 `userDataDirCached`；Rust 由子行程帶 `XDG_DATA_HOME`。
#[test]
fn test_native_shop_transfer_success_shot_mutates_private_binding_party() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let name = "test_native_shop_transfer_success_shot_mutates_private_binding_party";
    if f_child_env(module_path!(), name, |dir| vec![("XDG_DATA_HOME", dir.into())]).is_none() {
        return;
    }
    let Some(assets) = load_shop_shot_assets() else { return };

    let mut intro = assets.new_party_game("transfer-success.png");
    let original_sol = clone_native_shop_unit(&intro.party_roster[&0]);
    let original_yuni = clone_native_shop_unit(&intro.party_roster[&9]);
    assert!(
        intro.set_native_shop_transfer_success_shot_state("success_intro", 0, 0, 1, 0, 0, 0, 37)
            && intro.native_shop_mode == "transfer_intro"
            && intro.gold == 37,
        "success transfer intro rejected binding party"
    );
    assert!(
        intro.party_roster[&0].inventory == [132, 192]
            && intro.party_roster[&9].inventory == [52, 164, 0]
            && !intro.party_roster[&9].equipped[2],
        "success transfer inventory source={:?} destination={:?} equipped={:?}",
        intro.party_roster[&0].inventory,
        intro.party_roster[&9].inventory,
        intro.party_roster[&9].equipped
    );
    assert!(
        original_sol.inventory != intro.party_roster[&0].inventory
            && original_yuni.inventory != intro.party_roster[&9].inventory,
        "success transfer did not change both binding-party projections"
    );
    assert!(
        is_frame(intro.compose_native_shop_transfer_message()),
        "success transfer intro failed final compositor admission"
    );
    let want_sol = clone_native_shop_unit(&intro.party_roster[&0]);
    let want_yuni = clone_native_shop_unit(&intro.party_roster[&9]);
    let want_order = intro.party_join_order.clone();
    intro.leave_shop();
    assert_eq!(intro.camp.as_ref().unwrap().node_id(), "town_ch02", "success transfer leave node");
    intro.save_game_to_slot(0).expect("saveGameToSlot");
    intro.party_roster = BTreeMap::new();
    intro.party_members = BTreeMap::new();
    intro.party_join_order = Vec::new();
    intro.party_deploy = BTreeMap::new();
    intro.gold = 999;
    intro.native_shop_mode = "transfer_full".into();
    intro.native_shop_transfer_source = 7;
    intro.native_shop_transfer_item = 6;
    intro.native_shop_transfer_items = vec![6];
    intro.native_shop_transfer_dest = 8;
    intro.native_shop_transfer_ids = vec![7, 8];
    intro.load_game_from_slot(0);
    let got_sol = intro.party_roster.get(&0).cloned();
    let got_yuni = intro.party_roster.get(&9).cloned();
    let same = |got: &battle::Unit, want: &battle::Unit| {
        got.inventory == want.inventory
            && got.equipped == want.equipped
            && got.inventory_slots == want.inventory_slots
            && got.native_inventory_flags == want.native_inventory_flags
            && got.ap == want.ap
            && got.dp == want.dp
            && got.hit == want.hit
            && got.ev == want.ev
            && got.crit_pct == want.crit_pct
            && got.mv == want.mv
            && got.atk_min == want.atk_min
            && got.atk_max == want.atk_max
    };
    let ok = got_sol.as_ref().is_some_and(|u| same(u, &want_sol))
        && got_yuni.as_ref().is_some_and(|u| same(u, &want_yuni))
        && intro.camp.as_ref().unwrap().node_id() == "town_ch02"
        && intro.gold == 37
        && intro.party_join_order == want_order
        && intro.native_shop_mode.is_empty()
        && intro.native_shop_transfer_source == -1
        && intro.native_shop_transfer_items.is_empty()
        && intro.native_shop_transfer_ids.is_empty();
    assert!(
        ok,
        "success transfer JSON round-trip node={:?} gold={} order={:?} sol={got_sol:?} yuni={got_yuni:?} mode={:?} source={} items={:?} ids={:?}",
        intro.camp.as_ref().unwrap().node_id(),
        intro.gold,
        intro.party_join_order,
        intro.native_shop_mode,
        intro.native_shop_transfer_source,
        intro.native_shop_transfer_items,
        intro.native_shop_transfer_ids
    );

    let mut items = assets.new_party_game("transfer-success.png");
    assert!(
        items.set_native_shop_transfer_success_shot_state("success_items", 0, 0, 1, 1, 2, 0, 0)
            && items.native_shop_mode == "transfer_items"
            && items.native_shop_transfer_source == 9
            && items.native_shop_transfer_sel == 2
            && items.native_shop_transfer_items == [0, 1, 2]
            && items.party_roster[&9].inventory[items.native_shop_transfer_items[2] as usize] == 0,
        "success transfer receiver items mode={:?} source={} selection={} items={:?}",
        items.native_shop_mode,
        items.native_shop_transfer_source,
        items.native_shop_transfer_sel,
        items.native_shop_transfer_items
    );
    assert!(
        is_frame(items.compose_native_shop_transfer_frame(&["transfer_items"])),
        "success transfer receiver items failed final compositor admission"
    );

    let mut invalid = assets.new_party_game("transfer-success.png");
    let before_sol = clone_native_shop_unit(&invalid.party_roster[&0]);
    let before_yuni = clone_native_shop_unit(&invalid.party_roster[&9]);
    assert!(
        !invalid.set_native_shop_transfer_success_shot_state("success_items", 0, 0, 1, 1, 3, 0, 0)
            && invalid.party_roster[&0] == before_sol
            && invalid.party_roster[&9] == before_yuni
            && invalid.native_shop_mode == "menu",
        "invalid success selection did not fail atomically"
    );
}

/// Go：`native_shop_shot_party_test.go:703` `TestNativeShopSellShotUsesBindingPartyProjection`
#[test]
fn test_native_shop_sell_shot_uses_binding_party_projection() {
    let Some(assets) = load_shop_shot_assets() else { return };
    let mut g = assets.new_game("sell.png");
    // Go 的這個測試不設 nativeUIPalette。
    g.native_ui_palette = Default::default();
    g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch00_pre.json").unwrap();
    assert!(g.setup_native_shop(), "ch02 weapon shop did not admit native owner");
    g.native_shop_ui_job = None;
    assert!(
        g.set_native_shop_sell_shot_state("roster", 0, 0, 0, 0, 0) && g.native_shop_mode == "sell_roster",
        "sell roster shot rejected verified binding party"
    );
    assert!(
        is_frame(g.compose_native_shop_sell_frame("sell_roster")),
        "sell roster shot did not pass final compositor admission"
    );
    g.native_shop_mode = "menu".into();
    assert!(
        g.set_native_shop_sell_shot_state("items", 0, 0, 0, 0, 0) && g.native_shop_mode == "sell_items",
        "sell item shot rejected verified binding party"
    );
    assert_eq!(g.native_shop_sell_item_ids, vec![0, 132, 192], "sell items");
    assert!(
        is_frame(g.compose_native_shop_sell_frame("sell_items")),
        "sell item shot did not pass final compositor admission"
    );
    g.native_shop_mode = "menu".into();
    assert!(
        !g.set_native_shop_sell_shot_state("roster", 0, 1, 0, 0, 0),
        "sell roster shot accepted divergent unit/selection"
    );
    assert_eq!(g.native_shop_mode, "menu", "rejected sell shot did not roll back atomically");
    assert!(
        g.set_native_shop_sell_confirm_shot_state(0, 0, 0, 2, 0)
            && g.native_shop_mode == "sell_confirm"
            && g.native_shop_sell_confirm_sel == 0
            && g.native_shop_ui_pulse == 2,
        "sell confirmation shot rejected verified raw item"
    );
    assert!(
        is_frame(g.compose_native_shop_sell_frame("sell_confirm")),
        "sell confirmation shot did not pass final compositor admission"
    );
    g.native_shop_mode = "menu".into();
    assert!(
        !g.set_native_shop_sell_confirm_shot_state(0, 99, 0, 0, 0),
        "sell confirmation shot accepted missing raw item"
    );
    assert_eq!(g.native_shop_mode, "menu", "rejected sell confirmation did not roll back atomically");
    assert!(
        g.set_native_shop_sell_success_shot_state("timeline", 0, 0, 0, 0)
            && g.native_shop_mode == "sell_success"
            && g.native_shop_ui_job
                .as_ref()
                .is_some_and(|job| { job.timeline.len() == 1 && job.timeline[0].frame.len() == 320 * 200 })
            && g.gold == 0
            && g.party_roster[&0].inventory.len() == 3,
        "sell success shot did not expose a staged production frame"
    );
    g.native_shop_mode = "menu".into();
    g.native_shop_ui_job = None;
    g.native_shop_has_pending_unit = false;
    g.native_shop_pending_unit = battle::Unit::default();
    g.native_shop_pending_gold = 0;
    let want_roster = clone_native_shop_unit(&g.party_roster[&0]);
    assert!(
        !g.set_native_shop_sell_success_shot_state("timeline", 0, 0, 99, 0),
        "sell success shot accepted an absent timeline step"
    );
    assert!(
        g.native_shop_mode == "menu" && g.gold == 0 && g.party_roster[&0] == want_roster,
        "rejected sell success shot did not roll back atomically"
    );
    assert!(
        g.set_native_shop_sell_success_shot_state("credit", 0, 0, 8, 0)
            && g.native_shop_mode == "sell_success"
            && g.native_shop_ui_job
                .as_ref()
                .is_some_and(|job| { job.timeline.len() == 1 && job.timeline[0].frame.len() == 320 * 200 })
            && g.gold == 37
            && g.native_shop_has_pending_unit
            && g.party_roster[&0].inventory.len() == 3,
        "sell credit shot did not preserve the staged-unit boundary"
    );
    g.native_shop_mode = "menu".into();
    g.native_shop_ui_job = None;
    g.native_shop_has_pending_unit = false;
    g.native_shop_pending_unit = battle::Unit::default();
    g.native_shop_pending_gold = 0;
    g.gold = 0;
    assert!(
        g.set_native_shop_sell_success_shot_state("return", 0, 0, 1, 0)
            && g.native_shop_mode == "sell_roster"
            && g.native_shop_ui_job.is_none()
            && !g.native_shop_has_pending_unit
            && g.gold == 37
            && g.native_shop_sell_roster_cycle == 1,
        "sell return shot did not execute the production callback"
    );
    let returned = &g.party_roster[&0];
    assert!(
        returned.inventory.len() == 2 && returned.inventory_slots[0] == 132 && returned.inventory_slots[2] == 0xff,
        "sell return inventory={:?} slots={:?}",
        returned.inventory,
        returned.inventory_slots
    );
    assert!(
        is_frame(g.compose_native_shop_sell_frame("sell_roster")),
        "sell return shot did not pass final roster compositor admission"
    );
}

/// Go：`native_shop_shot_party_test.go:903` `TestShotPartyBindingRequiresScreenshotAndCompletePartyLoadCH`
#[test]
fn test_shot_party_binding_requires_screenshot_and_complete_party_load_ch() {
    if test_support::remake_asset("cutscenes/bindings/ch00_post.json").is_none() {
        return;
    }
    let mut g = Game::default();
    assert!(
        g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch00_pre.json").is_err(),
        "party binding accepted non-screenshot runtime"
    );
    g.shot_path = "shot.png".into();
    assert!(
        g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch00_post.json").is_err(),
        "party binding accepted handler without complete party LOADCH"
    );
}

/// Go：`ending_preview_test.go:566` `TestChapter30EndingHandoffStillRejectsShotWithoutJoinSource`
///
/// 結局交接的截圖捷徑要拒絕缺少 JOIN 來源的綁定（`materializeShotPartyFromBinding` 的消費端）。
#[test]
fn test_chapter30_ending_handoff_still_rejects_shot_without_join_source() {
    if test_support::remake_asset("cutscenes/bindings/ch29_post.json").is_none() {
        return;
    }
    // 25757→25970已READY，但截圖捷徑仍不能自行補出持續JOIN名冊。
    let (beats, issues) =
        campaign::compile_handler_binding(&asset_path("assets/cutscenes/bindings/ch29_post.json")).unwrap();
    assert!(
        issues.is_empty() && beats.last().is_some_and(|b| b.op == "ending_handoff" && b.source == "0x25970"),
        "ch29 ending owner diagnostics={issues:?}"
    );
    let dir = test_support::temp_dir("ending_shot_without_join");
    let mut g = Game { shot_path: dir.join("ending.png").to_string_lossy().into_owned(), ..Default::default() };
    assert!(
        g.materialize_shot_party_from_binding("assets/cutscenes/bindings/ch29_post.json").is_err(),
        "缺少JOIN來源的截圖捷徑被當作終局名冊"
    );
}

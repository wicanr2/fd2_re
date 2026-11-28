//! Go 來源：`remake/cmd/fd2/native_shop_ui_test.go`（R4 E 組，期望值不改）。
//!
//! 部分移植：`:20`（`TestNativeShopProductionOwnerDrawsOriginalMenuAndPurchaseList`）只移植開收框畫格數，截圖狀態、
//! 在地化、交易與存讀檔段落仍未移植。未移植：四個截圖狀態測試（`:785`、`:862`、`:940`、`:1027`，`r8`）。
//! 另移植 `native_shop_recipient_input_test.go`、`native_shop_recipient_path_test.go`、`native_shop_transfer_path_test.go`
//! 與 `native_shop_equip_path_test.go` 的轉場與收框後狀態測試。

use super::*;
use crate::test_support;

/// Go：`native_shop_ui_test.go:697` `TestNativeShopAssetsDoNotRequireFDOTHERArchive`
///
/// Go 另把 `FD2_ORIGINAL_FDOTHER` 換成不存在的檔，證明商店載入器不開封存檔；Rust 的載入器只讀分離素材包。
#[test]
fn test_native_shop_assets_do_not_require_fdother_archive() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shops = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    for variant in [1, 3, 5] {
        assert!(shops.shops.contains_key(&variant), "variant {variant} was not preflighted");
    }
}

/// Go：`native_shop_ui_test.go:1100` `TestNativeShopProductionOwnerFailsClosedForCustomVariant`
#[test]
fn test_native_shop_production_owner_fails_closed_for_custom_variant() {
    let c = campaign::Campaign {
        start: String::from("shop"),
        nodes: BTreeMap::from([(
            String::from("shop"),
            campaign::Node { r#type: String::from("shop"), native_hub_variant: 0, ..Default::default() },
        )]),
        ..Default::default()
    };
    let mut g = Game { camp: Some(campaign::new_runner(&c)), ..Default::default() };
    assert!(
        !g.setup_native_shop() && g.native_shop_mode.is_empty(),
        "custom shop node was incorrectly claimed by original shop owner"
    );
}

#[test]
fn chapter_two_secret_shop_purchase_and_save() {
    let Ok(path) = std::env::var("FD2_SHOP_PROBE_SAVE") else { return };
    let name = "chapter_two_secret_shop_purchase_and_save";
    if f_child_env(module_path!(), name, |dir| {
        vec![
            ("XDG_DATA_HOME", dir.into()),
            ("FD2_TITLE", "1".into()),
            ("FD2_MUTE", "1".into()),
            ("FD2_CAMPAIGN", "canonical".into()),
            ("FD2_NATIVE_SAVE", "".into()),
        ]
    })
    .is_none()
    {
        return;
    }

    let mut game = load_game().unwrap();
    assert!(game.load_err.is_empty(), "{}", game.load_err);
    game.load_native_game_from_slot(&path, 0).unwrap();
    game.title_phase.clear();
    assert_eq!(game.camp.as_ref().unwrap().node_id(), "town_ch02");
    assert!(game.camp.as_mut().unwrap().confirm_native_town_secret(5));
    game.enter_node();
    let mut screen = Picture::new_image(640, 400);
    let mut clock = 1_000_000_000;
    // `timeline_too` 為 false 時只播完開收框畫格，停在購買／販賣成功演出之前。
    let step_jobs = |game: &mut Game, screen: &mut Picture, clock: &mut i64, timeline_too: bool| {
        for _ in 0..700 {
            match game.native_shop_ui_job.as_ref() {
                None => return,
                Some(job) if !timeline_too && !job.timeline.is_empty() => return,
                Some(_) => {}
            }
            assert!(game.draw_native_shop(screen));
            *clock += 16_666_667;
            game.step_native_shop_ui_lifecycle(GameInstant(*clock));
        }
        panic!("shop did not finish presenting");
    };
    let drain = |game: &mut Game, screen: &mut Picture, clock: &mut i64| step_jobs(game, screen, clock, true);
    // Go 的商店每次換畫面都先收框、再在 `after` 裡開框，轉場期間擋輸入；每次按鍵後播完畫格才看結果。
    let press = |game: &mut Game, screen: &mut Picture, clock: &mut i64, input: &TickInput, enter: bool| {
        game.handle_native_shop_input(input, enter);
        step_jobs(game, screen, clock, false);
    };
    drain(&mut game, &mut screen, &mut clock);
    let confirm = TickInput::default();
    let key = |key| TickInput { pressed: [key].into(), ..Default::default() };
    let initial_gold = game.gold;
    let original = game.party_roster.clone();

    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "confirm");
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "insufficient");
    assert!(game.draw_native_shop(&mut screen));
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "purchase");
    assert_eq!(game.gold, initial_gold);
    assert_eq!(game.party_roster, original);

    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowDown), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "purchase");
    assert_eq!(game.party_roster, original);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "recipient_consumable");
    let recipient = game.shop_recipients[0];
    let full = game.party_roster.get_mut(&recipient).unwrap();
    while full.inventory.len() < 8 {
        assert!(full.add_inventory_item(192, false));
    }
    let full = full.clone();
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "recipient_full");
    assert_eq!(game.party_roster[&recipient], full);
    assert_eq!(game.gold, initial_gold);
    // Go 關掉滿欄訊息回商品清單（`native_shop_recipient_input.go:95`），要重選商品與收件人。
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "purchase");
    game.party_roster.insert(recipient, original[&recipient].clone());
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "recipient_consumable");
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "success", "{}", game.msg);
    // Go 在排入成功演出前寫回名冊、演出後才扣金幣（`native_shop_transaction_ui.go:178`）。
    assert_eq!(game.gold, initial_gold);
    assert_eq!(game.party_roster[&recipient].inventory.last(), Some(&192));
    drain(&mut game, &mut screen, &mut clock);
    assert_eq!(game.native_shop_mode, "purchase");
    assert_eq!(game.gold, initial_gold - 10);
    assert_eq!(game.party_roster[&recipient].inventory.len(), original[&recipient].inventory.len() + 1);
    assert_eq!(game.party_roster[&recipient].inventory.last(), Some(&192));

    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowUp), false);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowLeft), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "recipient_equipment");
    let recipient = game.shop_recipients[0];
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "equip_confirm");
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "success", "{}", game.msg);
    drain(&mut game, &mut screen, &mut clock);
    assert_eq!(game.gold, initial_gold - 260);
    assert_eq!(game.party_roster[&recipient].inventory.last(), Some(&1));
    assert_eq!(game.party_roster[&recipient].equipped.last(), Some(&false));

    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "equip_confirm");
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "success", "{}", game.msg);
    drain(&mut game, &mut screen, &mut clock);
    assert_eq!(game.gold, initial_gold - 510);
    assert_eq!(game.party_roster[&recipient].inventory.last(), Some(&1));
    assert_eq!(game.party_roster[&recipient].equipped.last(), Some(&true));

    let before_sale = game.party_roster.clone();
    let funds = game.gold;
    let roster_position = game.party_join_order.iter().position(|id| *id == recipient).unwrap();
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "menu");
    // Go 從商品清單退回時把服務游標放回「購買」（`native_shop_ui.go:1748`）。
    assert_eq!(game.native_shop_service_sel, 0);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "sell_roster", "{}", game.msg);
    let first = game.party_join_order[0];
    let empty = game.party_roster.get_mut(&first).unwrap();
    while !empty.inventory.is_empty() {
        battle::remove_native_compact_inventory(Some(empty), 0).unwrap();
    }
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "sell_empty", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "sell_roster");
    assert_eq!(game.gold, funds);
    game.party_roster.insert(first, before_sale[&first].clone());
    for _ in 0..roster_position {
        press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    }
    let select_last = |game: &mut Game, screen: &mut Picture, clock: &mut i64| {
        press(game, screen, clock, &confirm, true);
        assert_eq!(game.native_shop_mode, "sell_items", "{}", game.msg);
        for _ in 1..game.native_shop_sell_item_ids.len() {
            press(game, screen, clock, &key(Key::ArrowRight), false);
        }
        press(game, screen, clock, &confirm, true);
        assert_eq!(game.native_shop_mode, "sell_confirm", "{}", game.msg);
    };
    select_last(&mut game, &mut screen, &mut clock);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "sell_roster");
    assert_eq!(game.shop_sell_unit_sel, roster_position as i64);
    assert_eq!(game.party_roster, before_sale);
    assert_eq!(game.gold, funds);

    select_last(&mut game, &mut screen, &mut clock);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "sell_success", "{}", game.msg);
    assert_eq!(game.gold, funds);
    assert_eq!(game.party_roster, before_sale);
    assert!(game.save_game_to_slot(0).is_err());
    for _ in 0..700 {
        assert!(game.draw_native_shop(&mut screen));
        clock += 16_666_667;
        game.step_native_shop_ui_lifecycle(GameInstant(clock));
        if game.gold != funds {
            break;
        }
    }
    assert_eq!(game.gold, funds + 187);
    assert_eq!(game.party_roster, before_sale);
    assert!(game.save_game_to_slot(0).is_err());
    drain(&mut game, &mut screen, &mut clock);
    assert_eq!(game.native_shop_mode, "sell_roster");
    let sold = &game.party_roster[&recipient];
    let before = &before_sale[&recipient];
    assert_eq!(&sold.inventory[..], &before.inventory[..before.inventory.len() - 1]);
    assert_eq!(sold.equipped.last(), Some(&false));
    assert_ne!(sold.ap, before.ap);
    let free = sold.inventory.len();
    assert_eq!(sold.native_inventory_flags[free] & 0x80, 0x80);
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "menu");
    assert_eq!(game.native_shop_service_sel, 1);

    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "equip_roster", "{}", game.msg);
    for _ in 0..roster_position {
        press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    }
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "equip_panel", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowUp), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.party_roster[&recipient].equipped.last(), Some(&true), "{}", game.msg);
    assert_eq!(game.party_roster[&recipient].ap, before.ap);
    assert_eq!(game.gold, funds + 187);
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "equip_roster");
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "menu");
    assert_eq!(game.native_shop_service_sel, 2);

    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_intro", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_source", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_items", "{}", game.msg);
    let source = game.party_join_order[0];
    let destination = game.party_join_order[1];
    let source_before = game.party_roster[&source].inventory.clone();
    let destination_before = game.party_roster[&destination].inventory.len();
    let compact = game.native_shop_transfer_items[0] as usize;
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_dest_prompt", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_dest", "{}", game.msg);
    press(&mut game, &mut screen, &mut clock, &key(Key::ArrowRight), false);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_intro", "{}", game.msg);
    assert_eq!(game.party_roster[&source].inventory.len(), source_before.len() - 1);
    assert_eq!(game.party_roster[&destination].inventory.len(), destination_before + 1);
    assert_eq!(game.party_roster[&destination].inventory.last(), Some(&source_before[compact]));
    assert_eq!(game.party_roster[&destination].equipped.last(), Some(&false));
    assert_eq!(game.gold, funds + 187);
    press(&mut game, &mut screen, &mut clock, &confirm, true);
    assert_eq!(game.native_shop_mode, "transfer_source");
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.native_shop_mode, "menu");
    assert_eq!(game.native_shop_service_sel, 3);
    press(&mut game, &mut screen, &mut clock, &key(Key::Escape), false);
    assert_eq!(game.camp.as_ref().unwrap().node_id(), "town_ch02");
    game.save_game_to_slot(0).unwrap();
    let save = game.build_save_data();
    assert_eq!(save.node, "town_ch02");
    assert!(game.load_json_game_from_slot(0, false));
    assert_eq!(game.build_save_data().gold, save.gold);
    assert_eq!(game.build_save_data().party_roster, save.party_roster);

    let camp_press = |game: &mut Game, screen: &mut Picture, clock: &mut i64| {
        let consumed = game.camp_input();
        drain(game, screen, clock);
        consumed
    };
    for variant in [1, 3] {
        let prior_gold = game.gold;
        game.camp_sel = variant;
        game.tick_input = key(Key::Enter);
        assert!(camp_press(&mut game, &mut screen, &mut clock));
        assert_eq!(game.native_shop_variant, variant);
        assert!(game.draw_native_shop(&mut screen));
        game.tick_input = key(Key::ArrowRight);
        assert!(camp_press(&mut game, &mut screen, &mut clock));
        game.tick_input = key(Key::Enter);
        assert!(camp_press(&mut game, &mut screen, &mut clock));
        assert_eq!(game.native_shop_mode, "sell_roster", "{}", game.msg);
        camp_press(&mut game, &mut screen, &mut clock);
        assert_eq!(game.native_shop_mode, "sell_items", "{}", game.msg);
        camp_press(&mut game, &mut screen, &mut clock);
        assert_eq!(game.native_shop_mode, "sell_confirm", "{}", game.msg);
        game.handle_native_shop_input(&game.tick_input.clone(), true);
        assert_eq!(game.native_shop_ui_job.as_ref().map(|job| job.frames.len()), Some(9));
        step_jobs(&mut game, &mut screen, &mut clock, false);
        assert_eq!(game.native_shop_mode, "sell_success", "{}", game.msg);
        drain(&mut game, &mut screen, &mut clock);
        assert_eq!(game.native_shop_mode, "sell_roster", "{}", game.msg);
        assert!(game.gold > prior_gold);
        game.tick_input = key(Key::Escape);
        camp_press(&mut game, &mut screen, &mut clock);
        camp_press(&mut game, &mut screen, &mut clock);
        assert_eq!(game.camp.as_ref().unwrap().node_id(), "town_ch02");
    }
}

/// Go：`native_shop_recipient_input_test.go:5` `TestNativeShopEquipmentRecipientObservedInputTrace`
#[test]
fn test_native_shop_equipment_recipient_observed_input_trace() {
    let (mut selected, mut start) = (0, 0);
    for (name, up, down, want_selected, want_start) in [
        ("down", false, true, 1, 0),
        ("up", true, false, 0, 0),
        ("left-no-op", false, false, 0, 0),
        ("right-no-op", false, false, 0, 0),
        ("bounded-up", true, false, 0, 0),
        ("simultaneous-up-then-down", true, true, 1, 0),
    ] {
        (selected, start) = advance_native_shop_equipment_recipient(3, selected, start, up, down)
            .unwrap_or_else(|| panic!("{name} rejected"));
        assert_eq!((selected, start), (want_selected, want_start), "{name}");
    }
}

/// Go：`native_shop_recipient_input_test.go:29` `TestNativeShopEquipmentRecipientStatefulThreeRowWindow`
#[test]
fn test_native_shop_equipment_recipient_stateful_three_row_window() {
    let (mut selected, mut start) = (0, 0);
    for (step, (up, down, want_selected, want_start)) in [
        (false, true, 1, 0),
        (false, true, 2, 0),
        (false, true, 3, 1),
        (false, true, 4, 2),
        (true, false, 3, 2),
        (true, false, 2, 2),
        (true, false, 1, 1),
    ]
    .into_iter()
    .enumerate()
    {
        (selected, start) = advance_native_shop_equipment_recipient(6, selected, start, up, down)
            .unwrap_or_else(|| panic!("step{step} rejected"));
        assert_eq!((selected, start), (want_selected, want_start), "step{step}");
    }
}

/// Go：`native_shop_recipient_input_test.go:56` `TestNativeShopEquipmentRecipientRejectsInvalidState`
#[test]
fn test_native_shop_equipment_recipient_rejects_invalid_state() {
    for (count, selected, start) in [(0, 0, 0), (3, -1, 0), (3, 3, 0), (3, 0, -1)] {
        assert!(
            advance_native_shop_equipment_recipient(count, selected, start, false, false).is_none(),
            "invalid state accepted: count={count} selected={selected} start={start}"
        );
    }
}

/// Go：`native_shop_recipient_input_test.go:73` `TestNativeShopRecipientInputRejectsUnownedMode`
#[test]
fn test_native_shop_recipient_input_rejects_unowned_mode() {
    let mut g = Game { native_shop_mode: "purchase".into(), ..Default::default() };
    assert!(
        !g.handle_native_shop_recipient_input(NativeShopRecipientInput { enter: true, ..Default::default() }),
        "recipient input consumer claimed the purchase-list owner"
    );
    g.native_shop_mode = "recipient_full".into();
    assert!(
        g.handle_native_shop_recipient_input(NativeShopRecipientInput::default()),
        "recipient input consumer released an owned idle state"
    );
}

/// Go `newNativeShopRecipientPathGame`（`native_shop_recipient_path_test.go:16`）：第 1 變體商店、一件 100 金的裝備、
/// 六名可收件的空手隊員。原版素材缺席時回傳 `None`。
fn new_native_shop_recipient_path_game() -> Option<Game> {
    test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    let c = campaign::Campaign {
        start: "shop".into(),
        nodes: BTreeMap::from([
            (
                "shop".into(),
                campaign::Node {
                    r#type: "shop".into(),
                    native_hub_variant: 1,
                    goods: vec![campaign::Good { id: 0, name: "item0".into(), price: 100 }],
                    next: "town".into(),
                    ..Default::default()
                },
            ),
            ("town".into(), campaign::Node { r#type: "town".into(), ..Default::default() }),
        ]),
        ..Default::default()
    };
    let mut g = Game {
        camp: Some(campaign::new_runner(&c)),
        native_ui_palette: shared.palette.clone(),
        native_class_ui: Some(shared),
        native_shop_ui: Some(shop),
        gold: 1234,
        shop_item_types: BTreeMap::from([(0, 0)]),
        shop_equip_types: BTreeMap::from([(1, vec![0])]),
        shop_item_stats: BTreeMap::from([(0, campaign::ItemStats { r#type: 0, ap: 1, ..Default::default() })]),
        ..Default::default()
    };
    for id in 0..6 {
        g.party_join_order.push(id);
        g.party_roster.insert(id, {
            let mut u = battle::Unit::default();
            u.name = "recipient".into();
            u.class_id = 1;
            u.battle_fig = 0;
            u.native_identity = id;
            u.has_native_identity = true;
            u.map_selector_key = 0;
            u.has_map_selector_key = true;
            u.native_record_byte6 = 1;
            u.has_native_record_byte6 = true;
            u.native_record_race = 1;
            u.has_native_record_race = true;
            u.native_record_class = 1;
            u.has_native_record_class = true;
            u.lv = 8;
            u.mv = 5;
            u.exp = 10.0;
            u.dx = 17;
            u.hp = 30;
            u.max_hp = 35;
            u.mp = 5;
            u.max_mp = 9;
            u.ap = 41;
            u.dp = 32;
            u.hit = 70;
            u.ev = 22;
            u.inventory_slots = vec![0xff; 8].into();
            u.native_inventory_flags = vec![0x80; 8].into();
            u.base_ap = 29;
            u.base_dp = 25;
            u.base_hit = 17;
            u.base_ev = 17;
            u.base_mv = 5;
            u.equipment_base_set = true;
            u
        });
    }
    assert!(g.setup_native_shop(), "production shop setup rejected six-recipient fixture");
    Some(g)
}

/// Go `drainNativeShopProductionJobs`（`native_shop_recipient_path_test.go:90`）：一直畫、一直推進，直到商店轉場與成功演出都播完。
fn drain_native_shop_production_jobs(g: &mut Game, screen: &mut Picture, clock: &mut i64) {
    for _ in 0..2048 {
        if g.native_shop_ui_job.is_none() {
            return;
        }
        assert!(g.draw_native_shop_ui_job(screen), "production job did not draw: mode={:?}", g.native_shop_mode);
        *clock += 16_666_667;
        g.step_native_shop_ui_lifecycle(GameInstant(*clock));
    }
    panic!("production shop lifecycle did not settle: mode={:?}", g.native_shop_mode);
}

fn native_shop_key(key: Key) -> TickInput {
    TickInput { pressed: [key].into(), ..Default::default() }
}

/// Go `handleNativeShopInputState(nativeShopTransferInput{...})` 的 Rust 對應：`delta` 換成方向鍵。
fn press_native_shop(g: &mut Game, enter: bool, escape: bool, delta: i64) -> bool {
    let key = match delta {
        -1 => Some(Key::ArrowLeft),
        1 => Some(Key::ArrowRight),
        -2 => Some(Key::ArrowUp),
        2 => Some(Key::ArrowDown),
        _ => escape.then_some(Key::Escape),
    };
    let input = key.map(native_shop_key).unwrap_or_default();
    g.handle_native_shop_input(&input, enter)
}

/// Go `enterNativeShopEquipmentRecipients`（`native_shop_recipient_path_test.go:127`）
fn enter_native_shop_equipment_recipients(g: &mut Game, screen: &mut Picture, clock: &mut i64) {
    drain_native_shop_production_jobs(g, screen, clock);
    for want in ["purchase", "confirm", "recipient_equipment"] {
        assert!(press_native_shop(g, true, false, 0), "production input did not consume Enter before {want:?}");
        drain_native_shop_production_jobs(g, screen, clock);
        assert_eq!(g.native_shop_mode, want);
    }
}

fn recipient_input(f: impl FnOnce(&mut NativeShopRecipientInput)) -> NativeShopRecipientInput {
    let mut input = NativeShopRecipientInput::default();
    f(&mut input);
    input
}

/// Go：`native_shop_recipient_path_test.go:141` `TestNativeShopEquipmentRecipientProductionInputScrollAndPurchase`
#[test]
fn test_native_shop_equipment_recipient_production_input_scroll_and_purchase() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    enter_native_shop_equipment_recipients(&mut g, &mut screen, &mut clock);
    assert_eq!(g.shop_recipients.len(), 6, "eligible recipients={:?}, want six", g.shop_recipients);
    for step in 1..=3 {
        assert!(g.handle_native_shop_recipient_input(recipient_input(|i| i.down = true)), "recipient Down{step}");
    }
    assert_eq!((g.shop_recipient_sel, g.native_shop_recipient_start), (3, 1));
    assert!(g.handle_native_shop_recipient_input(recipient_input(|i| (i.left, i.right) = (true, true))));
    assert_eq!(
        (g.shop_recipient_sel, g.native_shop_recipient_start),
        (3, 1),
        "equipment recipient horizontal input changed the three-row window"
    );
    assert!(g.handle_native_shop_recipient_input(recipient_input(|i| i.enter = true)));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert!(
        g.native_shop_mode == "equip_confirm" && g.native_shop_has_pending_unit && g.shop_equip_unit == 3,
        "staged purchase mode={:?} pending={} unit={}",
        g.native_shop_mode,
        g.native_shop_has_pending_unit,
        g.shop_equip_unit
    );
    assert!(press_native_shop(&mut g, true, false, 0));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    let got = &g.party_roster[&3];
    assert_eq!(g.native_shop_mode, "purchase");
    assert_eq!(g.gold, 1134);
    assert_eq!(&got.inventory[..], &[0]);
    assert_eq!(&got.equipped[..], &[true]);
    assert!(!g.native_shop_has_pending_unit);
}

/// Go：`native_shop_recipient_path_test.go:193` `TestNativeShopEquipmentRecipientProductionInputFullIsAtomic`
#[test]
fn test_native_shop_equipment_recipient_production_input_full_is_atomic() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let mut full = clone_native_shop_unit(&g.party_roster[&3]);
    full.inventory = vec![1, 2, 3, 4, 5, 6, 7, 8].into();
    full.equipped = vec![false; 8].into();
    for i in 0..8 {
        full.inventory_slots[i] = full.inventory[i];
        full.native_inventory_flags[i] = 0;
    }
    g.party_roster.insert(3, full.clone());
    enter_native_shop_equipment_recipients(&mut g, &mut screen, &mut clock);
    for _ in 0..3 {
        g.handle_native_shop_recipient_input(recipient_input(|i| i.down = true));
    }
    g.handle_native_shop_recipient_input(recipient_input(|i| i.enter = true));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "recipient_full");
    assert_eq!(g.gold, 1234);
    assert!(!g.native_shop_has_pending_unit);
    assert_eq!(g.party_roster[&3], full);
    g.handle_native_shop_recipient_input(recipient_input(|i| i.enter = true));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "purchase");
    assert_eq!(g.gold, 1234, "full feedback return mutated gold");
    assert_eq!(g.party_roster[&3], full, "full feedback return mutated recipient");
}

/// Go：`native_shop_recipient_path_test.go:227` `TestNativeShopPurchaseEquipPreservesIgnoredRawCells`
#[test]
fn test_native_shop_purchase_equip_preserves_ignored_raw_cells() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let mut unit = clone_native_shop_unit(&g.party_roster[&0]);
    unit.inventory = vec![1, 132].into();
    unit.equipped = vec![true, true].into();
    unit.inventory_slots = vec![1, 132, 0xff, 0xff, 0xff, 0xff, 0, 0].into();
    unit.native_inventory_flags = vec![0x40, 0x40, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    g.party_roster.insert(0, unit.clone());
    g.shop_item_stats.insert(1, campaign::ItemStats { r#type: 0, ap: 10, ..Default::default() });
    g.shop_item_stats.insert(132, campaign::ItemStats { r#type: 21, dp: 5, ..Default::default() });
    let want_other = clone_native_shop_unit(&g.party_roster[&1]);
    enter_native_shop_equipment_recipients(&mut g, &mut screen, &mut clock);
    g.handle_native_shop_recipient_input(recipient_input(|i| i.enter = true));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "equip_confirm", "purchase did not reach equip confirmation");
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    let got = &g.party_roster[&0];
    assert_eq!(g.native_shop_mode, "purchase");
    assert_eq!(g.gold, 1134);
    assert!(!g.native_shop_has_pending_unit);
    assert_eq!(&got.inventory[..], &[1, 132, 0]);
    assert_eq!(&got.equipped[..], &[false, true, true]);
    assert_eq!(&got.inventory_slots[..], &[1, 132, 0, 0xff, 0xff, 0xff, 0, 0]);
    assert_eq!(&got.native_inventory_flags[..], &[0, 0x40, 0x40, 0x80, 0x80, 0x80, 0x80, 0x80]);
    assert_eq!(g.party_roster[&1], want_other, "purchase changed another recipient");
    assert_eq!(got.hp, unit.hp, "purchase changed HP");
}

/// Go：`native_shop_recipient_path_test.go:265` `TestNativeShopNoEligibleRecipientProductionInputIsAtomic`
#[test]
fn test_native_shop_no_eligible_recipient_production_input_is_atomic() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    g.shop_equip_types = BTreeMap::from([(1, vec![1, 2, 3, 4, 5, 6])]);
    let want = g.party_roster.clone();
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    for want_mode in ["purchase", "confirm", "no_recipient"] {
        press_native_shop(&mut g, true, false, 0);
        drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
        assert_eq!(g.native_shop_mode, want_mode);
    }
    assert_eq!(g.gold, 1234);
    assert!(!g.native_shop_has_pending_unit);
    assert_eq!(g.party_roster, want, "no-recipient feedback mutated a unit");
    g.handle_native_shop_recipient_input(recipient_input(|i| i.escape = true));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "purchase");
    assert_eq!(g.gold, 1234);
}

/// Go：`native_shop_recipient_path_test.go:295` `TestNativeShopEquipmentRecipientProductionInputCancelIsAtomic`
#[test]
fn test_native_shop_equipment_recipient_production_input_cancel_is_atomic() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let want = g.party_roster.clone();
    enter_native_shop_equipment_recipients(&mut g, &mut screen, &mut clock);
    assert!(g.handle_native_shop_recipient_input(recipient_input(|i| i.escape = true)));
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "purchase");
    assert_eq!(g.gold, 1234);
    assert!(!g.native_shop_has_pending_unit);
    assert_eq!(g.party_roster, want, "recipient cancel mutated a unit");
}

/// Go `setNativeTransferInventory`（`native_shop_transfer_path_test.go:12`）
fn set_native_transfer_inventory(mut unit: battle::Unit, items: &[i64]) -> battle::Unit {
    unit.inventory = items.to_vec().into();
    unit.equipped = vec![false; items.len()].into();
    let mut slots = vec![0xff; 8];
    let mut flags = vec![0x80; 8];
    for (slot, &item) in items.iter().enumerate() {
        slots[slot] = item;
        flags[slot] = 0;
    }
    unit.inventory_slots = slots.into();
    unit.native_inventory_flags = flags.into();
    unit
}

/// Go `enterNativeShopTransferProductionPath`（`native_shop_transfer_path_test.go:28`）
fn enter_native_shop_transfer_production_path(g: &mut Game, screen: &mut Picture, clock: &mut i64) {
    drain_native_shop_production_jobs(g, screen, clock);
    for step in 1..=3 {
        assert!(press_native_shop(g, false, false, 1), "service3 Right{step} was not consumed");
    }
    assert_eq!(g.native_shop_service_sel, 3);
    assert!(press_native_shop(g, true, false, 0), "service3 Enter was not consumed");
    drain_native_shop_production_jobs(g, screen, clock);
    assert_eq!(g.native_shop_mode, "transfer_intro");
    assert!(press_native_shop(g, true, false, 0), "transfer intro Enter was not consumed");
    drain_native_shop_production_jobs(g, screen, clock);
    assert_eq!(g.native_shop_mode, "transfer_source");
}

/// Go `enterNativeShopTransferDestination`（`native_shop_transfer_path_test.go:57`）
fn enter_native_shop_transfer_destination(g: &mut Game, screen: &mut Picture, clock: &mut i64) {
    for want in ["transfer_items", "transfer_dest_prompt", "transfer_dest"] {
        assert!(press_native_shop(g, true, false, 0), "Enter before {want:?} was not consumed");
        drain_native_shop_production_jobs(g, screen, clock);
        assert_eq!(g.native_shop_mode, want);
    }
}

/// Go：`native_shop_transfer_path_test.go:84` `TestNativeShopTransferProductionInputEmptyAndReturn`
#[test]
fn test_native_shop_transfer_production_input_empty_and_return() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let before = clone_native_shop_unit(&g.party_roster[&0]);
    enter_native_shop_transfer_production_path(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "transfer_empty");
    assert_eq!(g.party_roster[&0], before);
    assert_eq!(g.gold, 1234);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "transfer_intro");
    assert_eq!(g.party_roster[&0], before, "empty feedback return changed roster");
    assert_eq!(g.gold, 1234);
}

/// Go：`native_shop_transfer_path_test.go:102` `TestNativeShopTransferProductionInputFullIsAtomic`
#[test]
fn test_native_shop_transfer_production_input_full_is_atomic() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let source = set_native_transfer_inventory(g.party_roster[&0].clone(), &[0]);
    let destination = set_native_transfer_inventory(g.party_roster[&1].clone(), &[0; 8]);
    g.party_roster.insert(0, source.clone());
    g.party_roster.insert(1, destination.clone());
    enter_native_shop_transfer_production_path(&mut g, &mut screen, &mut clock);
    enter_native_shop_transfer_destination(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, false, false, 1);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "transfer_full");
    assert_eq!(g.gold, 1234);
    assert_eq!(g.party_roster[&0], source, "full feedback leaked transaction into source");
    assert_eq!(g.party_roster[&1], destination, "full feedback leaked transaction into destination");
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "transfer_intro");
}

/// Go：`native_shop_transfer_path_test.go:125` `TestNativeShopTransferProductionInputDestinationCancelThenSelf`
#[test]
fn test_native_shop_transfer_production_input_destination_cancel_then_self() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    g.shop_item_stats.insert(1, campaign::ItemStats { r#type: 0, ..Default::default() });
    let want = set_native_transfer_inventory(g.party_roster[&0].clone(), &[0, 1]);
    g.party_roster.insert(0, want.clone());
    enter_native_shop_transfer_production_path(&mut g, &mut screen, &mut clock);
    enter_native_shop_transfer_destination(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "transfer_intro");
    assert_eq!(g.gold, 1234);
    assert_eq!(g.party_roster[&0], want, "destination cancel did not restore source loop atomically");

    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    enter_native_shop_transfer_destination(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    let got = &g.party_roster[&0];
    assert_eq!(g.native_shop_mode, "transfer_intro");
    assert_eq!(g.gold, 1234);
    assert_eq!(&got.inventory[..], &[1, 0]);
    assert_eq!(&got.equipped[..], &[false, false]);
    assert_eq!(&got.native_inventory_flags[..], &[0, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80]);
}

/// Go `enterNativeShopEquipPanel`（`native_shop_equip_path_test.go:10`）
fn enter_native_shop_equip_service(g: &mut Game, select_unit: i64) {
    while g.native_shop_service_sel != 2 {
        press_native_shop(g, false, false, 1);
    }
    press_native_shop(g, true, false, 0);
    assert!(
        g.native_shop_mode == "menu" && g.native_shop_ui_job.is_some(),
        "service2 mode={:?} job={}",
        g.native_shop_mode,
        g.native_shop_ui_job.is_some()
    );
    g.native_shop_equip_unit_sel = select_unit;
}

/// Go：`native_shop_equip_path_test.go:28` `TestNativeShopEquipTypedInputSuccessAndReturn`
///
/// Go 以 `stepNativeShopEquipPanelLifecycle` 推進道具面板；Rust 的面板開收是商店畫格工作，同一個 drain 就會播完。
#[test]
fn test_native_shop_equip_typed_input_success_and_return() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let unit = set_native_transfer_inventory(g.party_roster[&0].clone(), &[0, 1]);
    g.party_roster.insert(0, unit);
    g.shop_item_types.insert(0, 0);
    g.shop_item_types.insert(1, 0);
    g.shop_equip_types.insert(1, vec![0]);
    g.shop_item_stats = BTreeMap::from([
        (0, campaign::ItemStats { r#type: 0, ap: 1, ..Default::default() }),
        (1, campaign::ItemStats { r#type: 0, ap: 3, ..Default::default() }),
    ]);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    enter_native_shop_equip_service(&mut g, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "equip_panel");
    press_native_shop(&mut g, false, false, 2);
    assert_eq!(g.item_sel, 1);
    press_native_shop(&mut g, true, false, 0);
    let unit = &g.party_roster[&0];
    assert_eq!(&unit.equipped[..], &[false, true], "equip result={unit:?}");
    assert_eq!(unit.ap, 32);
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "equip_roster");
    assert_eq!(g.native_shop_equip_unit_sel, 0);
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "menu");
    assert_eq!(g.native_shop_service_sel, 2);
}

/// Go：`native_shop_equip_path_test.go:67` `TestNativeShopEquipTypedInputIncompatibleAndEmptyAreAtomic`
///
/// Go 以 `stepNativeShopEquipPanelLifecycle` 推進道具面板；Rust 的面板開收是商店畫格工作，同一個 drain 就會播完。
#[test]
fn test_native_shop_equip_typed_input_incompatible_and_empty_are_atomic() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let (mut screen, mut clock) = (Picture::new_image(640, 400), 1_000_000_000);
    let unit = set_native_transfer_inventory(g.party_roster[&0].clone(), &[1]);
    g.party_roster.insert(0, unit.clone());
    g.shop_item_types.insert(1, 9);
    g.shop_equip_types.insert(1, vec![0]);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    enter_native_shop_equip_service(&mut g, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    press_native_shop(&mut g, true, false, 0);
    assert_eq!(g.party_roster[&0], unit, "incompatible item changed unit");
    assert_eq!(g.native_shop_mode, "equip_panel", "incompatible item closed panel");
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);

    g.native_shop_equip_unit_sel = 1;
    press_native_shop(&mut g, true, false, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "equip_panel");
    assert!(g.party_roster[&1].inventory.is_empty(), "empty inventory panel was unavailable");
    press_native_shop(&mut g, false, true, 0);
    drain_native_shop_production_jobs(&mut g, &mut screen, &mut clock);
    assert_eq!(g.native_shop_mode, "equip_roster");
}

/// Go：`native_shop_ui_test.go:20` `TestNativeShopProductionOwnerDrawsOriginalMenuAndPurchaseList`（只移植開收框的畫格數）
///
/// Go 同一測試另走截圖狀態、在地化、交易與存讀檔（`r8`），這裡只檢查各 `beginNativeShop*` 的畫格數與還原畫面。
#[test]
fn test_native_shop_production_owner_transition_frame_counts() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    let frames = |g: &Game| g.native_shop_ui_job.as_ref().map_or(0, |job| job.frames.len());
    let restore = |g: &Game| g.native_shop_ui_job.as_ref().map_or(0, |job| job.restore.len());
    assert_eq!(g.native_shop_mode, "menu");
    assert_eq!(frames(&g), 4, "service opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_service_closing(None));
    assert_eq!((frames(&g), restore(&g)), (4, 320 * 200), "service closing");
    g.native_shop_ui_job = None;
    g.native_shop_mode = "purchase".into();
    assert!(g.begin_native_shop_purchase_opening());
    assert_eq!(frames(&g), 6, "purchase opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_purchase_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "purchase closing");
    g.native_shop_ui_job = None;
    g.native_shop_mode = "confirm".into();
    g.native_shop_confirm_sel = 0;
    assert!(g.begin_native_shop_confirmation_opening());
    assert_eq!(frames(&g), 4, "confirmation opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_confirmation_choice_closing(None));
    assert_eq!((frames(&g), restore(&g)), (4, 0), "confirmation choice closing");
    let post_choice_close = g.native_shop_ui_job.as_ref().unwrap().frames.last().unwrap().clone();
    g.native_shop_ui_job = None;
    g.native_shop_mode = "insufficient".into();
    let insufficient = g.compose_native_shop_insufficient_gold().expect("insufficient gold");
    assert_ne!(insufficient, post_choice_close, "insufficient-gold feedback did not append after choice close");
    assert!(g.begin_native_shop_dialogue_closing(&insufficient, None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "dialogue closing");

    g.native_shop_ui_job = None;
    g.native_shop_mode = "purchase".into();
    g.shop_item_types.insert(0, 0x20);
    assert!(g.setup_native_shop_recipients());
    assert_eq!(g.native_shop_mode, "recipient_consumable");
    assert!(g.begin_native_shop_recipient_opening());
    assert_eq!(frames(&g), 6, "consumable recipient opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_recipient_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "consumable recipient closing");
    g.native_shop_ui_job = None;
    g.shop_item_types.insert(0, 0);
    assert!(g.setup_native_shop_recipients());
    assert_eq!(g.native_shop_mode, "recipient_equipment");
    let mut full = g.party_roster[&0].clone();
    for i in 0..8 {
        full.native_inventory_flags[i] = 0;
        full.inventory_slots[i] = i as i64;
    }
    assert!(native_shop_inventory_full(&full));
    g.party_roster.insert(0, full.clone());
    g.native_shop_mode = "recipient_full".into();
    assert!(g.begin_native_shop_recipient_full_opening());
    assert_eq!(frames(&g), 6, "recipient-full opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_recipient_full_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "recipient-full closing");
    g.native_shop_ui_job = None;
    g.native_shop_pending_unit = full;
    g.native_shop_has_pending_unit = true;
    g.native_shop_mode = "equip_confirm".into();
    g.native_shop_equip_sel = 0;
    assert!(g.begin_native_shop_equip_confirmation_opening());
    assert_eq!(frames(&g), 4, "equip confirmation opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_equip_confirmation_closing(None));
    assert_eq!((frames(&g), restore(&g)), (9, 320 * 200), "equip confirmation closing");
    g.native_shop_ui_job = None;
    g.native_shop_has_pending_unit = false;
    g.native_shop_mode = "purchase".into();
    g.shop_equip_types.insert(1, vec![1, 2, 3, 4, 5, 6]);
    assert!(g.setup_native_shop_recipients());
    assert_eq!(g.native_shop_mode, "no_recipient");
    assert!(g.begin_native_shop_no_eligible_recipient_opening());
    assert_eq!(frames(&g), 6, "no-eligible opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_no_eligible_recipient_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "no-eligible closing");

    g.native_shop_ui_job = None;
    let seller = set_native_transfer_inventory(g.party_roster[&0].clone(), &[0]);
    g.party_roster.insert(0, seller);
    assert!(g.setup_native_shop_sell_roster());
    assert!(g.begin_native_shop_sell_roster_opening());
    assert_eq!(frames(&g), 6, "sell roster opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_sell_roster_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "sell roster closing");
    g.native_shop_ui_job = None;
    assert!(g.setup_native_shop_sell_items());
    assert!(g.begin_native_shop_sell_items_opening());
    assert_eq!(frames(&g), 6, "sell items opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_sell_items_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "sell items closing");
    g.native_shop_ui_job = None;
    g.native_shop_mode = "sell_confirm".into();
    g.native_shop_sell_confirm_sel = 0;
    assert!(g.begin_native_shop_sell_confirmation_opening());
    assert_eq!(frames(&g), 4, "sell confirmation opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_sell_confirmation_closing(None));
    assert_eq!((frames(&g), restore(&g)), (9, 320 * 200), "sell confirmation closing");
    g.native_shop_ui_job = None;
    g.native_shop_mode = "sell_empty".into();
    assert!(g.begin_native_shop_sell_empty_opening());
    assert_eq!(frames(&g), 6, "sell empty opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_sell_empty_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "sell empty closing");

    g.native_shop_ui_job = None;
    assert!(g.setup_native_shop_equip_roster());
    assert!(g.begin_native_shop_equip_roster_opening());
    assert_eq!(frames(&g), 6, "equip roster opening");
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_equip_roster_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "equip roster closing");

    g.native_shop_ui_job = None;
    assert!(g.setup_native_shop_transfer());
    assert_eq!((g.native_shop_mode.as_str(), frames(&g)), ("transfer_intro", 6), "transfer source prompt");
    g.native_shop_ui_job = None;
    g.open_native_shop_transfer_source_roster();
    assert_eq!(g.native_shop_mode, "transfer_source");
    assert_eq!(g.native_shop_transfer_ids, g.party_join_order);
    assert_eq!(frames(&g), 6, "transfer source roster opening");
    g.native_shop_ui_job = None;
    g.native_shop_transfer_source = 0;
    assert!(g.open_native_shop_transfer_items());
    assert_eq!((g.native_shop_mode.as_str(), g.native_shop_transfer_items.len(), frames(&g)), ("transfer_items", 1, 6));
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_transfer_items_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "transfer items closing");
    g.native_shop_ui_job = None;
    g.native_shop_transfer_item = g.native_shop_transfer_items[0];
    g.open_native_shop_transfer_destination_roster();
    assert_eq!(g.native_shop_transfer_ids, g.party_join_order, "destination roster removed the source actor");
    let before_cancel = g.party_roster[&0].clone();
    g.native_shop_ui_job = None;
    assert!(g.begin_native_shop_transfer_destination_cancel());
    assert_eq!(g.native_shop_mode, "transfer_dest");
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "transfer destination cancel");
    let cancel_after = g.native_shop_ui_job.take().unwrap().after.unwrap();
    cancel_after(&mut g);
    assert_eq!((g.native_shop_mode.as_str(), frames(&g)), ("transfer_intro", 6));
    assert_eq!(g.gold, 1234);
    assert_eq!(g.party_roster[&0], before_cancel);
    g.native_shop_ui_job = None;
    assert!(
        !g.begin_native_shop_transfer_destination_cancel()
            && g.native_shop_mode == "transfer_intro"
            && g.native_shop_ui_job.is_none(),
        "transfer destination cancel accepted a non-destination state"
    );
    assert!(g.begin_native_shop_transfer_message_closing(None));
    assert_eq!((frames(&g), restore(&g)), (5, 320 * 200), "transfer message closing");
}

/// 重製端新增，沒有 Go 對應：`en`、`ja` 語系下，商品清單（`composeLocalizedNativeShopPurchaseList`）、
/// 裝備收件人名冊（`drawLocalizedEquipmentRecipientNames`）、滿欄訊息（`composeLocalizedNativeShopPlainMessage`）
/// 與販賣名冊（`composeLocalizedNativeRoster`）都合成成功，且與繁中畫格不同。
#[test]
fn localized_shop_lists_recipients_and_full_message_differ_from_traditional_chinese() {
    let Some(mut g) = new_native_shop_recipient_path_game() else { return };
    if !test_support::cjk_font_available() || test_support::remake_asset("locales").is_none() {
        return;
    }
    let font = load_font().expect("official CJK font unavailable");
    let compose = |g: &mut Game| -> Vec<(&'static str, Vec<u8>)> {
        fn fail(what: &str, e: GameError) -> Vec<u8> {
            panic!("{what}: {}", e.message())
        }
        g.native_shop_ui_job = None;
        g.native_shop_mode = "purchase".into();
        g.shop_sel = 0;
        let list = g.compose_native_shop_purchase_list().expect("purchase list");
        assert!(g.setup_native_shop_recipients(), "recipient setup");
        assert_eq!(g.native_shop_mode, "recipient_equipment");
        let (stable, ok) = g.compose_native_shop_stable();
        assert!(ok, "stable shop frame");
        let recipients = g.compose_native_secret_purchase(&stable).unwrap_or_else(|e| fail("recipients", e));
        g.native_shop_mode = "recipient_full".into();
        g.shop_recipient_sel = 1;
        let full = g.compose_native_secret_purchase(&stable).unwrap_or_else(|e| fail("full", e));
        g.native_shop_mode = "sell_roster".into();
        g.shop_sell_unit_sel = 0;
        let sell = g.compose_native_secret_sale(&stable).unwrap_or_else(|e| fail("sell roster", e));
        vec![("purchase", list), ("recipient", recipients), ("full", full), ("sell", sell)]
    };
    let traditional = compose(&mut g);
    for locale in ["en", "ja"] {
        g.locale_id = locale.into();
        g.locale_catalog = load_official_locale(locale).unwrap_or_else(|e| panic!("{locale}: {}", e.message()));
        g.locale_entities =
            load_official_locale_entities(locale).unwrap_or_else(|e| panic!("{locale}: {}", e.message()));
        g.font = Some(font.clone());
        assert!(g.native_shop_text_localized());
        for ((name, original), (_, localized)) in traditional.iter().zip(compose(&mut g)) {
            assert_eq!(localized.len(), 320 * 200, "{locale} {name}");
            assert_ne!(*original, localized, "{locale} {name} frame equals the traditional Chinese frame");
        }
    }
}

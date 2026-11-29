//! 對應 Go `modern_hd_facility_roster_test.go`。
//!
//! 已移植：`TestModernHDFacilityRosterSourceAndFallback`、`TestModernHDFacilityRosterViewportAndMissingFrame`。
//! Go 用正式 HD 圖包（`FD2_TEST_FACILITY_CATALOG`）的 125 組人物；Rust 改用合成的純色人物（每組三幀、144×144），
//! 名冊來源與原生畫格仍是真正的素材與合成器（要 `FD2_ASSET_PACK`）。
//!
//! 畫格來源兩種：`synthetic` 以面板底圖加同一個原生人物直接合成（涵蓋 11 種穩定模式，不依賴各模式的對話文字）；
//! `composed` 走 Rust 真正的合成器（商店名冊、轉讓名冊、教會名冊）。
//!
//! 未移植：`TestModernHDFacilityRosterRuntimeGPU`（Ebiten GPU，`FD2_HD_FACILITY_ROSTER_GPU`）。
//! Rust 新增：名冊底圖寫進畫面的位置、`window_layers` 的圖層（頻帶、矩形、亮度、失效條件）、商店與教會繪圖接線。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support;

const KEYS: [i64; 6] = [0, 2, 3, 9, 46, 50];
const SHOP_MODES: [&str; 6] =
    ["recipient_consumable", "recipient_equipment", "sell_roster", "equip_roster", "transfer_source", "transfer_dest"];
const CHURCH_MODES: [&str; 5] = ["class", "status_roster", "transfer_source", "transfer_dest", "revive"];

fn roster_set() -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet::default();
    for group in KEYS {
        set.map_sprites_hd
            .insert(group, (0..3).map(|frame| Some(flat_picture(144, 144, [group as u8, frame as u8, 200]))).collect());
    }
    set.has_hd = true;
    set
}

fn party_unit(id: i64, key: i64) -> battle::Unit {
    let mut u = battle::Unit::default();
    u.name = "recipient".into();
    u.class_id = 1;
    (u.native_identity, u.has_native_identity) = (id, true);
    (u.map_selector_key, u.has_map_selector_key) = (key, true);
    (u.native_record_byte6, u.has_native_record_byte6) = (1, true);
    (u.native_record_race, u.has_native_record_race) = (1, true);
    (u.native_record_class, u.has_native_record_class) = (1, true);
    (u.lv, u.mv, u.exp, u.dx) = (8, 5, 10.0, 17);
    (u.hp, u.max_hp, u.mp, u.max_mp) = (30, 35, 5, 9);
    (u.ap, u.dp, u.hit, u.ev) = (41, 32, 70, 22);
    u.inventory_slots = vec![0xff; 8].into();
    u.native_inventory_flags = vec![0x80; 8].into();
    u
}

fn owner_runner(owner: &str, variant: i64) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: owner.into(),
        nodes: BTreeMap::from([(
            owner.to_string(),
            campaign::Node { r#type: owner.into(), native_hub_variant: variant, ..Default::default() },
        )]),
        ..Default::default()
    })
}

fn roster_game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    let mut game = Game {
        native_ui_palette: shared.palette.clone(),
        native_class_ui: Some(shared),
        native_shop_ui: Some(shop),
        modern_story_portraits: set,
        gold: 1234,
        ..Default::default()
    };
    for id in 0..6 {
        game.party_join_order.push(id);
        game.party_roster.insert(id, party_unit(id, KEYS[id as usize]));
    }
    // 教會轉職名冊的第一個名單是單位 9（Go `facilityDialogueTestOwner` 的 `churchIDs = {9}`）。
    game.party_roster.insert(9, party_unit(9, 9));
    Some(game)
}

/// Go `facilityRosterTestState`（含 `shopDialogueTestState`、`facilityDialogueTestOwner` 的名冊相關欄位）。
fn set_state(g: &mut Game, owner: &str, mode: &str, variant: i64, cycle: i64) {
    g.camp = Some(owner_runner(owner, if owner == "shop" { variant } else { 0 }));
    (g.native_class_ui_job, g.native_church_ui_job, g.native_shop_ui_job) = (None, None, None);
    (g.native_hotel_mode, g.church_mode, g.native_shop_mode) = (String::new(), String::new(), String::new());
    if owner == "shop" {
        (g.native_shop_mode, g.native_shop_variant, g.native_shop_ui_pulse) = (mode.into(), variant, 0);
        g.shop_recipients = g.party_join_order.clone();
        (g.shop_recipient_sel, g.native_shop_recipient_start, g.native_shop_recipient_cycle) = (0, 0, cycle);
        (g.shop_sell_unit_sel, g.native_shop_sell_roster_top, g.native_shop_sell_roster_cycle) = (0, 0, cycle);
        (g.native_shop_equip_unit_sel, g.native_shop_equip_roster_top) = (0, 0);
        g.native_shop_transfer_ids = g.party_join_order.clone();
        (g.native_shop_transfer_source, g.native_shop_transfer_dest) = (0, 1);
        (g.native_shop_transfer_sel, g.native_shop_transfer_top) = (0, 0);
    } else {
        g.church_mode = mode.into();
        g.native_church_text_index = 586;
        g.church_sel = 0;
        g.church_ids = if mode == "class" { vec![9] } else { g.party_join_order.clone() };
        (g.church_roster_start, g.church_vertical_start, g.church_item_start) = (0, 0, 0);
    }
}

/// Go `facilityRosterTestEightParty`：多兩個單位，名冊才需要捲動。
fn eight_party(g: &mut Game) {
    for id in 6..8 {
        let mut unit = g.party_roster[&(id - 2)].clone();
        (unit.native_identity, unit.has_native_identity) = (id, true);
        g.party_roster.insert(id, unit);
    }
    g.party_join_order = (0..8).collect();
}

/// Go `facilityRosterTestScroll`。
fn scroll(g: &mut Game, owner: &str, mode: &str) {
    if owner == "shop" {
        if mode == "recipient_equipment" {
            (g.shop_recipient_sel, g.native_shop_recipient_start) = (5, 3);
        } else {
            (g.shop_sell_unit_sel, g.native_shop_sell_roster_top) = (7, 2);
        }
    } else if mode == "revive" {
        (g.church_sel, g.church_vertical_start) = (7, 5);
    } else {
        (g.church_sel, g.church_roster_start) = (7, 2);
    }
}

/// 畫格：`(5,112)` 起放面板，再把每一列的原生人物畫在 `origin`（和原生合成器在這些矩形裡寫的東西一致）。
fn synthetic(g: &Game) -> Vec<u8> {
    let s = g.modern_facility_roster_source().expect("roster source");
    let units = g.native_class_ui.as_ref().unwrap().units.as_ref().unwrap();
    let mut frame = vec![73u8; 64000];
    for y in 0..86usize {
        let at = (112 + y) * 320 + 5;
        frame[at..at + 310].copy_from_slice(&s.panel.pixels[y * 310..(y + 1) * 310]);
    }
    for (row, id) in s.ids.iter().enumerate() {
        let row = row as i64;
        let (x, y) = (14 + 132 * (row % s.cols), 117 + 26 * (row / s.cols));
        units
            .sprite_for(g.party_roster[id].map_selector_key, 0, s.cycle)
            .unwrap()
            .blit_at(&mut frame, 320, x, y)
            .unwrap();
    }
    frame
}

fn composed(g: &mut Game) -> Option<Vec<u8>> {
    if g.camp.as_ref()?.node()?.r#type == "shop" {
        g.compose_native_shop_service_frame()
    } else {
        g.compose_church_panel().ok()
    }
}

fn wanted_cycle(mode: &str, cycle: i64) -> i64 {
    if matches!(mode, "recipient_consumable" | "recipient_equipment" | "sell_roster") { cycle } else { 0 }
}

/// 一個狀態下計畫應有的樣子，並檢查換介面、換掉主題、被蓋住、外來動畫都會拒收。
fn check_state(g: &mut Game, set: &ModernStoryPortraitSet, frame: &[u8], mode: &str, cycle: i64, label: &str) {
    let before_frame = frame.to_vec();
    let party = format!("{:?}", g.party_roster);
    let plan = g.prepare_modern_hd_facility_roster(frame).unwrap_or_else(|| panic!("complete source refused {label}"));
    assert_eq!(plan.units.len(), plan.source.ids.len(), "visible typed roster count changed {label}");
    for (row, unit) in plan.units.iter().enumerate() {
        let id = plan.source.ids[row];
        let want =
            Point { x: 14 + 132 * (row as i64 % plan.source.cols), y: 117 + 26 * (row as i64 / plan.source.cols) };
        assert!(
            unit.group == g.party_roster[&id].map_selector_key
                && unit.frame == wanted_cycle(mode, cycle)
                && unit.origin == want,
            "raw key, cycle or native origin changed {label}"
        );
        assert!(Arc::ptr_eq(
            &plan.pictures[row],
            set.map_sprites_hd[&unit.group][unit.frame as usize].as_ref().unwrap()
        ));
    }
    for hd_ui in [false, true] {
        g.interface_mode = if hd_ui { "hd" } else { "original" }.into();
        assert!(g.prepare_modern_hd_facility_roster(frame).is_some(), "Q art followed the interface switch {label}");
        g.modern_story_portraits = None;
        assert!(g.prepare_modern_hd_facility_roster(frame).is_none(), "original art retained Q replacement {label}");
        g.modern_story_portraits = Some(set.clone());
    }
    let mut covered = frame.to_vec();
    covered[117 * 320 + 14] ^= 1;
    assert!(g.prepare_modern_hd_facility_roster(&covered).is_none(), "covered native sprite admitted {label}");
    g.native_shop_ui_job = Some(NativeClassUIJob::default());
    assert!(g.prepare_modern_hd_facility_roster(frame).is_none(), "foreign animation job admitted {label}");
    g.native_shop_ui_job = None;
    assert!(
        frame == before_frame && party == format!("{:?}", g.party_roster),
        "native source or typed party changed {label}"
    );
}

#[test]
fn roster_source_and_fallback_in_every_stable_mode() {
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set.clone())) else { return };
    for owner in ["shop", "church"] {
        let (modes, variants): (&[&str], &[i64]) =
            if owner == "church" { (&CHURCH_MODES, &[0]) } else { (&SHOP_MODES, &[1, 3, 5]) };
        for &variant in variants {
            for mode in modes {
                for cycle in 0..3 {
                    set_state(&mut game, owner, mode, variant, cycle);
                    let frame = synthetic(&game);
                    check_state(&mut game, &set, &frame, mode, cycle, &format!("{owner} {mode} {variant} {cycle}"));
                }
            }
        }
    }
    // 缺原始選擇鍵、缺 HD 群組、被蓋住的擁有者、外來擁有者：整個計畫拒收。
    set_state(&mut game, "shop", "sell_roster", 1, 0);
    let frame = synthetic(&game);
    let unit = game.party_roster[&0].clone();
    game.party_roster.get_mut(&0).unwrap().has_map_selector_key = false;
    assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "missing raw selector admitted");
    game.party_roster.insert(0, unit.clone());
    let frames = game.modern_story_portraits.as_mut().unwrap().map_sprites_hd.remove(&unit.map_selector_key);
    assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "missing HD group admitted");
    game.modern_story_portraits.as_mut().unwrap().map_sprites_hd.insert(unit.map_selector_key, frames.unwrap());
    for flag in ["help", "transient", "black", "white", "status"] {
        game.help_visible = flag == "help";
        game.transient_ui = flag == "transient";
        game.native_full_dac_black = flag == "black";
        game.native_full_dac_white = flag == "white";
        game.native_player_status = (flag == "status").then(Default::default);
        assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "covered owner retained roster {flag}");
    }
    (game.help_visible, game.transient_ui, game.native_full_dac_black, game.native_full_dac_white) =
        (false, false, false, false);
    game.native_player_status = None;
    assert!(game.prepare_modern_hd_facility_roster(&frame).is_some());
    game.camp = Some(owner_runner("hotel", 0));
    assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "foreign owner retained roster");
    // 長度不對的畫格。
    set_state(&mut game, "shop", "sell_roster", 1, 0);
    assert!(game.prepare_modern_hd_facility_roster(&frame[..63999]).is_none());
}

/// 同樣的檢查，畫格改走 Rust 真正的合成器（商店名冊、轉讓名冊、教會名冊）。
#[test]
fn roster_source_matches_the_real_native_compositors() {
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set.clone())) else { return };
    let cases: Vec<(&str, &str, i64)> =
        [("shop", "sell_roster", 1), ("shop", "sell_roster", 5), ("shop", "equip_roster", 3)]
            .into_iter()
            .chain([("shop", "transfer_source", 1), ("shop", "transfer_dest", 5)])
            .chain(["status_roster", "transfer_source", "transfer_dest"].map(|mode| ("church", mode, 0)))
            .collect();
    for (owner, mode, variant) in cases {
        for cycle in 0..3 {
            set_state(&mut game, owner, mode, variant, cycle);
            let frame =
                composed(&mut game).unwrap_or_else(|| panic!("actual native compositor unavailable {owner} {mode}"));
            check_state(&mut game, &set, &frame, mode, cycle, &format!("{owner} {mode} {variant} {cycle}"));
            // 真正的合成結果也和合成畫格一致（面板底圖加原生人物）。
            let plan = game.prepare_modern_hd_facility_roster(&frame).unwrap();
            let want = plan.units.iter().map(|u| (u.group, u.origin)).collect::<Vec<_>>();
            let from_panel = game.prepare_modern_hd_facility_roster(&synthetic(&game)).unwrap();
            assert_eq!(want, from_panel.units.iter().map(|u| (u.group, u.origin)).collect::<Vec<_>>());
        }
    }
}

#[test]
fn roster_viewport_follows_raw_scroll_and_rejects_wrong_frame_shape() {
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set.clone())) else { return };
    eight_party(&mut game);
    for (owner, mode) in
        [("shop", "recipient_equipment"), ("shop", "sell_roster"), ("church", "status_roster"), ("church", "revive")]
    {
        set_state(&mut game, owner, mode, 1, 2);
        scroll(&mut game, owner, mode);
        let frame = synthetic(&game);
        let plan = game
            .prepare_modern_hd_facility_roster(&frame)
            .unwrap_or_else(|| panic!("scrolled source refused {owner} {mode}"));
        let (start, count) = match mode {
            "recipient_equipment" => (3, 3),
            "revive" => (5, 3),
            _ => (2, 6),
        };
        assert!(
            plan.source.start == start && plan.units.len() == count && plan.source.ids[0] == start,
            "raw viewport start or visible party changed {owner} {mode} {:?}",
            plan.source
        );
        // 人物圖不是 144×144（或缺幀）：整個計畫拒收。
        let unit = plan.units[0];
        let mut broken = set.clone();
        broken.map_sprites_hd.get_mut(&unit.group).unwrap()[unit.frame as usize] =
            Some(flat_picture(143, 144, [1, 2, 3]));
        game.modern_story_portraits = Some(broken.clone());
        assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "wrong HD frame shape admitted");
        broken.map_sprites_hd.get_mut(&unit.group).unwrap()[unit.frame as usize] = None;
        game.modern_story_portraits = Some(broken);
        assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "missing HD frame admitted");
        game.modern_story_portraits = Some(set.clone());
    }
}

/// 沒有像素的來源群組不貼 HD 人物也不蓋底圖；整份名冊都沒有就沒有計畫。
#[test]
fn roster_skips_groups_without_pixels() {
    let Some(empty) = (0..fdicon::NATIVE_SOURCE_GROUP_COUNT).find(|&g| !fdicon::native_source_group_has_pixels(g))
    else {
        return;
    };
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set)) else { return };
    set_state(&mut game, "shop", "sell_roster", 1, 0);
    game.party_roster.get_mut(&1).unwrap().map_selector_key = empty;
    let frame = synthetic(&game);
    let plan = game.prepare_modern_hd_facility_roster(&frame).unwrap();
    assert_eq!(plan.groups.len(), 6);
    assert_eq!(plan.units.len(), 5);
    assert!(plan.units.iter().all(|u| u.group != empty));
    for id in [0, 2, 3, 4, 5] {
        game.party_roster.get_mut(&id).unwrap().map_selector_key = empty;
    }
    let frame = synthetic(&game);
    assert!(game.prepare_modern_hd_facility_roster(&frame).is_none(), "沒有任何可替換的人物");
}

fn opaque_at(screen: &Picture, x: i64, y: i64) -> [u8; 4] {
    let i = ((y * screen.width + x) * 4) as usize;
    [screen.pix[i], screen.pix[i + 1], screen.pix[i + 2], screen.pix[i + 3]]
}

/// 底圖：每個人物格換成面板底圖（2 倍），其餘不動；圖層：每人一張 48×48 的邏輯矩形，`AboveGame`。
#[test]
fn roster_underlay_and_layers_follow_go() {
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set.clone())) else { return };
    set_state(&mut game, "shop", "sell_roster", 1, 1);
    let frame = synthetic(&game);
    let mut screen = Picture::new_image(640, 400);
    screen.fill(ColorRgba { r: 9, g: 8, b: 7, a: 255 });
    game.draw_modern_hd_facility_roster_underlay(&mut screen, &frame);
    let plan = game.facility_roster_hd.as_ref().expect("plan published");
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let panel = &plan.source.panel;
    for unit in &plan.units {
        for y in 0..24 {
            for x in 0..24 {
                let base = panel.pixels[((unit.origin.y + y - 112) * 310 + unit.origin.x + x - 5) as usize];
                let c = palette[usize::from(base)];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    assert_eq!(
                        opaque_at(&screen, (unit.origin.x + x) * 2 + dx, (unit.origin.y + y) * 2 + dy),
                        [c.r, c.g, c.b, 255]
                    );
                }
            }
        }
    }
    // 人物格以外的畫面不動。
    assert_eq!(opaque_at(&screen, 0, 0), [9, 8, 7, 255]);
    assert_eq!(opaque_at(&screen, 639, 399), [9, 8, 7, 255]);
    let rows = plan.units.len();
    assert_eq!(rows, 6);

    // 圖層。
    let layers = game.window_layers();
    assert_eq!(layers.len(), 6);
    for (row, layer) in layers.iter().enumerate() {
        let (ox, oy) = (14 + 132 * (row as i64 % 2), 117 + 26 * (row as i64 / 2));
        assert_eq!((layer.band, layer.source, layer.brightness), (WindowLayerBand::AboveGame, None, 1.0));
        // Go：`Scale(1/3)`＋`Translate(origin*2)`，144 的圖落在 48×48。
        let mut geo = GeoM::default();
        geo.scale(1.0 / 3.0, 1.0 / 3.0);
        geo.translate((ox * 2) as f64, (oy * 2) as f64);
        let (x1, y1) = (geo.element(0, 0) * 144.0 + geo.element(0, 2), geo.element(1, 1) * 144.0 + geo.element(1, 2));
        assert_eq!(layer.rect, rect(ox * 2, oy * 2, x1.round() as i64, y1.round() as i64));
        assert_eq!(layer.rect, rect(ox * 2, oy * 2, ox * 2 + 48, oy * 2 + 48));
        let group = game.party_roster[&(row as i64)].map_selector_key;
        assert!(Arc::ptr_eq(&layer.image, set.map_sprites_hd[&group][1].as_ref().unwrap()));
    }
    // 淡入淡出的亮度。
    game.fade = Some(StoryFade { out: true, t: 3, total: 4, ..Default::default() });
    assert!(game.window_layers().iter().all(|l| l.brightness == 0.25));
    game.fade = None;
    // 面板群的隱藏條件：說明、全白、全黑、DAC 全黑。
    for hide in ["help", "white", "black", "dac"] {
        match hide {
            "help" => game.help_visible = true,
            "white" => game.native_full_dac_white = true,
            "black" => game.native_full_dac_black = true,
            _ => game.native_map_dac = vec![0; 256 * 3],
        }
        assert!(game.window_layers().is_empty(), "{hide}");
        (game.help_visible, game.native_full_dac_white, game.native_full_dac_black) = (false, false, false);
        game.native_map_dac.clear();
    }
    // 計畫過期：名冊選取、模式、人物鍵、名單順序、主題任一改變，圖層都不畫。
    let stale: [(&str, Box<dyn Fn(&mut Game)>, Box<dyn Fn(&mut Game)>); 7] = [
        ("selected", Box::new(|g| g.shop_sell_unit_sel = 1), Box::new(|g| g.shop_sell_unit_sel = 0)),
        (
            "mode",
            Box::new(|g| g.native_shop_mode = "equip_roster".into()),
            Box::new(|g| g.native_shop_mode = "sell_roster".into()),
        ),
        (
            "key",
            Box::new(|g| g.party_roster.get_mut(&2).unwrap().map_selector_key = 46),
            Box::new(|g| g.party_roster.get_mut(&2).unwrap().map_selector_key = 3),
        ),
        ("ids", Box::new(|g| g.party_join_order.swap(0, 1)), Box::new(|g| g.party_join_order.swap(0, 1))),
        // 換成另一份主題：同樣的人物鍵，圖不是計畫取用的那一張。
        ("theme", Box::new(|g| g.modern_story_portraits = Some(roster_set())), {
            let back = set.clone();
            Box::new(move |g| g.modern_story_portraits = Some(back.clone()))
        }),
        (
            "frame",
            Box::new(|g| {
                g.modern_story_portraits.as_mut().unwrap().map_sprites_hd.get_mut(&0).unwrap()[1] =
                    Some(flat_picture(144, 144, [9, 9, 9]))
            }),
            {
                let back = set.clone();
                Box::new(move |g| g.modern_story_portraits = Some(back.clone()))
            },
        ),
        ("gone", Box::new(|g| g.modern_story_portraits = None), {
            let back = set.clone();
            Box::new(move |g| g.modern_story_portraits = Some(back.clone()))
        }),
    ];
    for (change, apply, undo) in stale {
        apply(&mut game);
        assert!(game.window_layers().is_empty(), "{change}");
        undo(&mut game);
    }
    assert_eq!(game.window_layers().len(), 6);
    // 沒有計畫（每幀開頭清掉）：沒有圖層。
    game.facility_roster_hd = None;
    assert!(game.window_layers().is_empty());
}

/// 商店與教會的繪圖接線：HD 美術開著時發布名冊計畫並蓋底圖；原版美術時什麼都不動。
#[test]
fn shop_and_church_draws_publish_the_roster_only_with_hd_art() {
    let set = roster_set();
    let Some(mut game) = roster_game(Some(set.clone())) else { return };
    for (owner, mode, variant) in
        [("shop", "sell_roster", 1), ("shop", "transfer_source", 3), ("church", "status_roster", 0)]
    {
        set_state(&mut game, owner, mode, variant, 0);
        let mut native = Picture::new_image(640, 400);
        game.modern_story_portraits = None;
        game.facility_roster_hd = None;
        let drawn = if owner == "shop" {
            game.draw_native_shop(&mut native)
        } else {
            game.draw_native_church_service(&mut native);
            true
        };
        assert!(drawn && game.facility_roster_hd.is_none(), "{owner} {mode}: 原版美術不發布名冊");
        assert!(game.window_layers().is_empty());
        game.modern_story_portraits = Some(set.clone());
        let mut hd = Picture::new_image(640, 400);
        let drawn = if owner == "shop" {
            game.draw_native_shop(&mut hd)
        } else {
            game.draw_native_church_service(&mut hd);
            true
        };
        assert!(drawn, "{owner} {mode}");
        let plan = game.facility_roster_hd.as_ref().unwrap_or_else(|| panic!("{owner} {mode}: HD 美術要發布名冊"));
        assert_eq!(plan.units.len(), 6);
        assert_eq!(game.window_layers().len(), 6, "{owner} {mode}");
        // 人物格被蓋成底圖，其他像素與原版畫面相同。
        let covered: BTreeSet<(i64, i64)> = plan
            .units
            .iter()
            .flat_map(|u| (0..48).flat_map(move |y| (0..48).map(move |x| (u.origin.x * 2 + x, u.origin.y * 2 + y))))
            .collect();
        let mut differ = 0;
        for y in 0..400 {
            for x in 0..640 {
                if opaque_at(&native, x, y) != opaque_at(&hd, x, y) {
                    assert!(covered.contains(&(x, y)), "{owner} {mode}: ({x},{y}) 在人物格之外改變");
                    differ += 1;
                }
            }
        }
        assert!(differ > 0, "{owner} {mode}: 底圖沒有蓋掉原生人物");
        // 非名冊模式不發布。
        if owner == "shop" {
            game.native_shop_mode = "menu".into();
        } else {
            game.church_mode = "menu".into();
        }
        let mut menu = Picture::new_image(640, 400);
        if owner == "shop" {
            game.draw_native_shop(&mut menu);
        } else {
            game.draw_native_church_service(&mut menu);
        }
        assert!(game.facility_roster_hd.is_none(), "{owner} menu");
    }
}

//! Rust 新增（測試專用）：HD 設施場景相關測試共用的合成素材與遊戲夾具。
//!
//! Go 的對應測試用正式 HD 圖包（`FD2_TEST_FACILITY_CATALOG`／`_PACK`，缺了就 `t.Skip`）。Rust 測試改用合成的
//! 純色圖：清冊欄位、契約字串、雜湊與尺寸檢查都走真正的載入器，不依賴私人素材；正式圖包另有 `#[ignore]` 的測試。

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::*;

pub(crate) fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut encoder = png::Encoder::new(&mut raw, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.write_header().unwrap().write_image_data(rgba).unwrap();
    raw
}

pub(crate) fn flat_png(width: u32, height: u32, color: [u8; 3]) -> Vec<u8> {
    encode_png(width, height, &[color[0], color[1], color[2], 255].repeat((width * height) as usize))
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// 寫檔並回傳雜湊。
pub(crate) fn write_file(dir: &Path, name: &str, bytes: &[u8]) -> String {
    std::fs::write(dir.join(name), bytes).unwrap();
    digest(bytes)
}

pub(crate) fn flat_picture(width: i64, height: i64, color: [u8; 3]) -> Arc<Picture> {
    Arc::new(Picture::from_nrgba(width, height, &[color[0], color[1], color[2], 255].repeat((width * height) as usize)))
}

/// 清冊的一個設施場景項目（契約欄位齊全）。
pub(crate) fn scene_entry(resource: i64, file: &str, sha256: &str) -> Value {
    json!({
        "role": "facility_scene_hd", "status": "runtime_candidate", "file": file, "width": 1920, "height": 1200,
        "sha256": sha256, "consumer_contract": "native_facility_scene_hd6_v1", "source_archive": "FDOTHER.DAT",
        "source_resource": resource, "source_metadata_sha256": modern_facility_metadata(resource),
    })
}

pub(crate) fn scene_asset(resource: i64, file: &str, sha256: &str) -> ModernFacilityAsset {
    let mut entry = scene_entry(resource, file, sha256);
    entry.as_object_mut().unwrap().remove("role");
    serde_json::from_value(entry).unwrap()
}

pub(crate) fn write_catalog(dir: &Path, assets: &[Value]) -> PathBuf {
    let path = dir.join("catalog.json");
    std::fs::write(
        &path,
        json!({"schema_version": 1, "theme_id": MODERN_HANDPAINTED_THEME_ID, "assets": assets}).to_string(),
    )
    .unwrap();
    path
}

/// 一張記憶體內的設施場景（純色 1920×1200）。
pub(crate) fn facility_scene(color: [u8; 3]) -> Arc<ModernFacilityScene> {
    Arc::new(ModernFacilityScene {
        file: "scene.png".into(),
        sha256: "scene".into(),
        image: flat_picture(1920, 1200, color),
        ..Default::default()
    })
}

/// 六個一般設施場景（11、61、62、12、29、63）的記憶體內主題。
pub(crate) fn facility_set(color: [u8; 3]) -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet::default();
    for resource in [11, 61, 62, 12, 29, 63] {
        set.facility_scenes.insert(resource, facility_scene(color));
    }
    set.has_hd = true;
    set
}

/// 一個 144×144 的不透明人物圖（城鎮游標用）。
pub(crate) fn cursor_sprite() -> Arc<Picture> {
    flat_picture(144, 144, [200, 40, 40])
}

/// 第 `variant` 號城鎮的遊戲：真正的城鎮、設施共用素材（`FD2_ASSET_PACK`），第一位隊員的地圖選擇鍵是 `key`。
/// 素材包不在時回 `None`（要求原版輸入時 `test_support::skip` 會失敗）。
pub(crate) fn town_game(variant: i64, set: Option<ModernStoryPortraitSet>, key: i64) -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let town = load_native_town_ui_assets().expect("loadNativeTownUIAssets").unwrap();
    let campaign = campaign::Campaign {
        start: "town".into(),
        nodes: BTreeMap::from([(
            "town".into(),
            campaign::Node { r#type: "town".into(), native_town_variant: Some(variant), ..Default::default() },
        )]),
        ..Default::default()
    };
    let mut unit = battle::Unit::default();
    (unit.map_selector_key, unit.has_map_selector_key) = (key, true);
    Some(Game {
        camp: Some(campaign::new_runner(&campaign)),
        camp_sel: 1,
        native_town_ui_pulse: 3,
        native_class_ui: Some(shared),
        native_town_ui: Some(town),
        party_join_order: vec![7],
        party_roster: BTreeMap::from([(7, unit)]),
        modern_story_portraits: set,
        ..Default::default()
    })
}

/// 酒店（13）與教會（14）的合成場景與成對頭像（頭像是場景在 `offset` 的 480×480 裁切），已通過配對檢查。
pub(crate) fn paired_scene_set() -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet::default();
    for (resource, speaker, offset) in [(13, 129, 0x6ab), (14, 131, 0x576)] {
        let scene = flat_picture(1920, 1200, [resource as u8, 79, 143]);
        let (x, y) = (offset % 320 * 6, offset / 320 * 6);
        let head = Arc::new(crop_picture(&scene, x, y, 480, 480));
        set.facility_scenes.insert(resource, Arc::new(ModernFacilityScene { image: scene, ..Default::default() }));
        set.portraits.insert(
            speaker,
            ModernStoryPortraitFrame { image: Some(Arc::new(Picture::new_image(80, 80))), hd_image: Some(head) },
        );
    }
    validate_modern_facility_portrait_scene_pairs(&mut set).unwrap();
    set
}

/// 只有一個節點的戰役（節點類型 `owner`）。
pub(crate) fn single_node_runner(owner: &str) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: owner.into(),
        nodes: BTreeMap::from([(owner.to_string(), campaign::Node { r#type: owner.into(), ..Default::default() })]),
        ..Default::default()
    })
}

/// 教會主選單的遊戲：真正的設施共用素材（`FD2_ASSET_PACK`）。素材包不在時回 `None`。
pub(crate) fn church_menu_game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    Some(Game {
        native_class_ui: Some(shared),
        modern_story_portraits: set,
        church_mode: "menu".into(),
        native_church_text_index: 586,
        camp: Some(single_node_runner("church")),
        ..Default::default()
    })
}

/// 第 `variant` 款商店（1、3、5）的遊戲：真正的商店素材。素材包不在時回 `None`。
pub(crate) fn shop_game(variant: i64, set: Option<ModernStoryPortraitSet>, mode: &str) -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    Some(Game {
        native_class_ui: Some(shared),
        native_shop_ui: Some(shop),
        native_shop_variant: variant,
        native_shop_mode: mode.into(),
        modern_story_portraits: set,
        gold: 1234,
        camp: Some(campaign::new_runner(&campaign::Campaign {
            start: "shop".into(),
            nodes: BTreeMap::from([(
                "shop".to_string(),
                campaign::Node { r#type: "shop".into(), native_hub_variant: variant, ..Default::default() },
            )]),
            ..Default::default()
        })),
        ..Default::default()
    })
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh` 掛載）：頭像、地圖美術與設施場景一起載入。`#[ignore]` 的 `real_art_*` 測試用。
pub(crate) fn real_theme_set() -> ModernStoryPortraitSet {
    let env = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let mut set = ModernStoryPortraitSet::default();
    set.load_story_portraits(&catalog, &pack).expect("頭像");
    set.load_map_art(&catalog, &pack).expect("地圖美術");
    set.load_facility_art(&catalog, &pack).expect("設施美術");
    set.load_ui_icon_art(&catalog, &pack).expect("圖示美術");
    set.load_map_overlay_art(&catalog, &pack).expect("覆蓋層圖格");
    set
}

// ---- 名冊與轉場測試共用的夾具（原在 modern_hd_facility_roster_test.rs；#330 第五片起轉場測試共用）----

pub(crate) const KEYS: [i64; 6] = [0, 2, 3, 9, 46, 50];
pub(crate) const SHOP_MODES: [&str; 6] =
    ["recipient_consumable", "recipient_equipment", "sell_roster", "equip_roster", "transfer_source", "transfer_dest"];
pub(crate) const CHURCH_MODES: [&str; 5] = ["class", "status_roster", "transfer_source", "transfer_dest", "revive"];

pub(crate) fn roster_set() -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet::default();
    for group in KEYS {
        set.map_sprites_hd
            .insert(group, (0..3).map(|frame| Some(flat_picture(144, 144, [group as u8, frame as u8, 200]))).collect());
    }
    set.has_hd = true;
    set
}

pub(crate) fn party_unit(id: i64, key: i64) -> battle::Unit {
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
    // 裝備收件人名冊要有基礎 AP／DP 的來源（`native_shop_equipment_record_for_unit`）。
    (u.equipment_base_set, u.base_ap, u.base_dp) = (true, 10, 8);
    u
}

pub(crate) fn owner_runner(owner: &str, variant: i64) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: owner.into(),
        nodes: BTreeMap::from([(
            owner.to_string(),
            campaign::Node { r#type: owner.into(), native_hub_variant: variant, ..Default::default() },
        )]),
        ..Default::default()
    })
}

pub(crate) fn roster_game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json")?;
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
pub(crate) fn set_state(g: &mut Game, owner: &str, mode: &str, variant: i64, cycle: i64) {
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
pub(crate) fn eight_party(g: &mut Game) {
    for id in 6..8 {
        let mut unit = g.party_roster[&(id - 2)].clone();
        (unit.native_identity, unit.has_native_identity) = (id, true);
        g.party_roster.insert(id, unit);
    }
    g.party_join_order = (0..8).collect();
}

/// Go `facilityRosterTestScroll`。
pub(crate) fn scroll(g: &mut Game, owner: &str, mode: &str) {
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

// ---- #330 第五片：設施轉場綁定測試的夾具 ----

/// 轉場測試的主題：名冊用的 HD 人物（每組三幀）加商店三款與教會的場景。
pub(crate) fn transition_set() -> ModernStoryPortraitSet {
    let mut set = roster_set();
    for resource in [12, 29, 63, 14] {
        set.facility_scenes.insert(resource, facility_scene([20, 60 + resource as u8, 100]));
    }
    set.has_hd = true;
    set
}

/// 轉場綁定的遊戲：名冊夾具（真正的設施素材、八位隊員）加上真正的 TTF 與戰鬥字模索引（HD 文字擷取需要）。
/// 素材包或字型不在時回 `None`（要求原版輸入時 `test_support` 會失敗）。介面維持原版（`modern_hd_text` 為 `None`）。
pub(crate) fn transition_game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut game = roster_game(set)?;
    if !crate::test_support::cjk_font_available() {
        return None;
    }
    game.font = Some(load_font().expect("load_font"));
    let (_, glyphs) = load_native_battle_name_assets().expect("loadNativeBattleNameAssets");
    game.native_battle_glyphs = glyphs;
    game.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    // Go `facilityHDTestGame` 載入官方語系：HD 文字擷取時商店的穩定畫面走在地化合成器，需要語系目錄。
    game.locale_id = "zh-Hant".into();
    game.locale_catalog = load_official_locale("zh-Hant").expect("官方語系");
    game.locale_content = load_official_locale_content("zh-Hant").expect("官方全量內容");
    game.locale_entities = load_official_locale_entities("zh-Hant").expect("官方實體名稱");
    eight_party(&mut game);
    Some(game)
}

/// 開 HD 文字層（Go 測試的 `g.modernHDText = &modernHDTextFrame{}` 加 `interfaceMode = HD`）。
pub(crate) fn enable_hd_text(game: &mut Game) {
    game.interface_mode = PLAYER_INTERFACE_HD.into();
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
}

/// 只留 HD 美術（F2）：沒有 HD 文字層。
pub(crate) fn art_only(game: &mut Game) {
    game.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    game.modern_hd_text = None;
}

/// 640×400 畫面上一點的 RGBA。
pub(crate) fn screen_px(screen: &Picture, x: i64, y: i64) -> [u8; 4] {
    let i = ((y * screen.width + x) * 4) as usize;
    let pixels = screen.read_pixels();
    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
}

/// 教會對話類模式（確認、回覆、成功）要的狀態（Go `facilityDialogueTestOwner` 與 `churchConfirmationPrototypeState`）。
pub(crate) fn set_church_dialogue_state(game: &mut Game, mode: &str) {
    set_state(game, "church", mode, 0, 0);
    game.church_class_id = 0;
    (game.church_revive_id, game.church_revive_fee) = (0, 21);
    (game.church_transfer_source, game.church_transfer_dest) = (0, 1);
    game.church_transfer_items = vec![0];
    game.revive_fee_rates = vec![0, 7, 7, 7, 7, 7];
}

/// 商店確認與回覆模式要的狀態：節點帶一件商品、選第一件（Go `shopDialogueTestState`）。
pub(crate) fn set_shop_dialogue_state(game: &mut Game, variant: i64, mode: &str) {
    set_state(game, "shop", mode, variant, 0);
    game.camp = Some(campaign::new_runner(&campaign::Campaign {
        start: "shop".into(),
        nodes: BTreeMap::from([(
            "shop".to_string(),
            campaign::Node {
                r#type: "shop".into(),
                native_hub_variant: variant,
                goods: vec![campaign::Good { id: 0, name: String::new(), price: 100 }],
                ..Default::default()
            },
        )]),
        ..Default::default()
    }));
    (game.shop_sel, game.native_shop_item_start) = (0, 0);
    // 消耗品（0x20 以上）與裝備（0x20 以下）各走自己的收件人名冊。
    game.shop_item_types.insert(0, if mode == "recipient_equipment" { 5 } else { 0x20 });
}

/// 一張成功頭像組（每格 480×480 的純色，已綁定場景與原生描述），給 `facility_success` 的測試放進主題。
pub(crate) fn success_bank(game: &Game, resource: i64) -> ModernFacilitySuccessBank {
    let originals: Vec<fdother::Frame> = if resource == 14 {
        game.native_class_ui.as_ref().unwrap().revive_fx.clone()
    } else {
        game.native_shop_state().0.expect("商店素材").success_frames.clone()
    };
    let scene = game.modern_facility(resource).expect("場景").clone();
    let pictures: Vec<Arc<Picture>> =
        (0..originals.len()).map(|i| flat_picture(480, 480, [i as u8, 7, resource as u8])).collect();
    ModernFacilitySuccessBank {
        digests: pictures.iter().map(|p| sha256_bytes(p.read_pixels())).collect(),
        frames: pictures.iter().map(|p| ModernStoryPortraitFrame { image: None, hd_image: Some(p.clone()) }).collect(),
        native: originals.iter().enumerate().map(|(i, f)| facility_success_description(i as i64, f)).collect(),
        pictures,
        scene_image: Some(scene.image.clone()),
        scene: Some(scene),
        ..Default::default()
    }
}

// ---- #330 第六片：HD 圖示（面板、服務選單、內嵌）的合成素材 ----

/// 原版 FDOTHER #5 的混合編碼圖格（面板圖示、內嵌圖示的原生來源）。素材包不在時回 `None`。
pub(crate) fn original_panel_entries() -> Option<fdother::SeparatedItemPanelEntries> {
    crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_005_item_panel/resource.json")?;
    Some(fdother::load_separated_item_panel_entries(separated_asset_path("ui")).expect("FDOTHER #5"))
}

/// 服務選單圖示的原版資源目錄（Go `loadModernHDServiceIcon` 的 `folder`）。
pub(crate) fn service_folder(resource: i64) -> String {
    if resource == 14 { "ui/fdother_014_church".to_string() } else { format!("shop/FDOTHER_{resource:03}") }
}

/// 服務選單圖示的原版 24×20 圖格：直接讀資源目錄的 `entry_NNN/frame.png`（與載入器同一條來源）。
pub(crate) fn original_service_cell(resource: i64, index: i64) -> fdother::RawCell {
    let path = Path::new(&separated_asset_path(&service_folder(resource))).join(format!("entry_{index:03}/frame.png"));
    let (_, _, pixels) = decode_indexed_png(&std::fs::read(path).expect("原版服務圖格")).expect("索引色");
    fdother::RawCell { width: 24, height: 20, pixels }
}

/// 一張圖示的清冊項目（契約欄位齊全）；PNG 寫進 `dir`。`native` 是原生圖格描述，`size` 是 HD 圖的寬高。
fn ui_icon_entry(dir: &Path, name: &str, resource: i64, native: &ModernLMIHDDescriptor, size: (u32, u32)) -> Value {
    let png = flat_png(size.0, size.1, [(native.index * 7) as u8, 50 + resource as u8, 120]);
    let sha = write_file(dir, name, &png);
    json!({
        "role": "native_ui_icon_hd", "status": "runtime_candidate", "file": name, "width": size.0, "height": size.1,
        "sha256": sha, "consumer_contract": "native_raw_ui_icon_hd6_v1", "alpha_contract": "opaque",
        "layout_policy": "native_raw_cell_rect_hd6", "source_archive": "FDOTHER.DAT", "source_resource": resource,
        "source_metadata_sha256": if resource == 5 { MODERN_UI_PANEL_ICON_METADATA_SHA } else { modern_service_metadata(resource).unwrap() },
        "native_raw_cell": {"index": native.index, "width": native.width, "height": native.height, "pixels_sha256": native.pixels_sha256},
        "master_file": "master.png", "source_files": ["master.png"], "source_sha256": [digest(b"master")],
    })
}

/// 內嵌圖示（整備人數的人頭）的清冊項目：144×108、alpha 最小 0 最大 255。
pub(crate) fn embedded_icon_entry(dir: &Path) -> Value {
    let mut rgba = [90u8, 60, 40, 255].repeat(144 * 108);
    rgba[3] = 0;
    let sha = write_file(dir, "head.png", &encode_png(144, 108, &rgba));
    json!({
        "role": "native_ui_embedded_icon_hd", "status": "runtime_candidate", "file": "head.png", "width": 144, "height": 108,
        "sha256": sha, "consumer_contract": "native_embedded_ui_icon_hd6_v1", "alpha_contract": "true_alpha",
        "layout_policy": "native_frame_source_rect_hd6", "source_archive": "FDOTHER.DAT", "source_resource": 5,
        "source_metadata_sha256": MODERN_UI_PANEL_ICON_METADATA_SHA,
        "native_lmi_frames": [{"index": 137, "width": 86, "height": 86, "pixels_sha256": PREPARATION_COUNT_FRAME_SHA}],
        "native_source_rect": [20, 22, 44, 40],
        "master_file": "master.png", "source_files": ["master.png"], "source_sha256": [digest(b"master")],
    })
}

/// 十張面板圖示與四十張服務圖示（五個資源各八張）的清冊項目，加上內嵌圖示；與原版圖格逐一對得上。
pub(crate) fn icon_catalog_entries(dir: &Path) -> Option<Vec<Value>> {
    let panel = original_panel_entries()?;
    let mut entries = Vec::new();
    for index in MODERN_UI_PANEL_ICON_INDICES {
        let cell = &panel.raw[&index];
        let size = modern_ui_panel_icon_size(index).unwrap();
        entries.push(ui_icon_entry(
            dir,
            &format!("panel-{index}.png"),
            5,
            &modern_ui_raw_description(index, cell),
            ((size.x * 6) as u32, (size.y * 6) as u32),
        ));
    }
    for resource in [12, 13, 14, 29, 63] {
        for index in 3..=10 {
            let cell = original_service_cell(resource, index);
            entries.push(ui_icon_entry(
                dir,
                &format!("service-{resource}-{index}.png"),
                resource,
                &modern_ui_raw_description(index, &cell),
                (144, 120),
            ));
        }
    }
    entries.push(embedded_icon_entry(dir));
    Some(entries)
}

/// 一張記憶體內的面板圖示（純色，尺寸是原生圖格的六倍），與原生圖格對得上。
pub(crate) fn panel_icon_for(index: i64, cell: &fdother::RawCell) -> Arc<ModernUIPanelIcon> {
    let picture = flat_picture(cell.width * 6, cell.height * 6, [(index * 3) as u8, 140, 40 + index as u8]);
    Arc::new(ModernUIPanelIcon {
        native: modern_ui_raw_description(index, cell),
        digest: sha256_bytes(picture.read_pixels()),
        picture,
    })
}

/// 把十張記憶體內的面板圖示放進主題（原生來源是原版 FDOTHER #5）。素材包不在時回 `false`。
pub(crate) fn add_panel_icons(set: &mut ModernStoryPortraitSet) -> bool {
    let Some(entries) = original_panel_entries() else {
        return false;
    };
    for index in MODERN_UI_PANEL_ICON_INDICES {
        set.ui_panel_icons.insert(index, panel_icon_for(index, &entries.raw[&index]));
    }
    set.has_hd = true;
    true
}

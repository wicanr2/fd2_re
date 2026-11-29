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
    set
}

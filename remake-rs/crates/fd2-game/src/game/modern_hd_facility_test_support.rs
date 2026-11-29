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

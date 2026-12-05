use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::{Value, json};
use sha2::Digest as _;

use super::*;
use crate::test_support::temp_dir;

fn portrait(root: &Path, speaker: i64, side: u32, alpha: u8) -> Value {
    let file = format!("{speaker}-{side}.png");
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, side, side);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&[73, 11, 25, alpha].repeat((side * side) as usize)).unwrap();
    std::fs::write(root.join(&file), &bytes).unwrap();
    let (role, contract) = if side == 80 {
        ("story_portrait_frame", "native_story_dialogue_rgba_overlay_v1")
    } else {
        ("story_portrait_hd_frame", "native_story_dialogue_rgba_overlay_hd6_v1")
    };
    json!({
        "role":role, "consumer_contract":contract, "status":"runtime_ready", "speaker_id":speaker,
        "frame":0, "mouth_state":"closed", "width":side, "height":side, "file":file, "sha256":format!("{:x}", Sha256::digest(bytes))
    })
}

#[test]
fn story_portraits_require_valid_pairs_and_install_atomically() {
    let root = temp_dir("story-portrait-catalog");
    let catalog = root.join("catalog.json");
    let write = |assets: &[Value]| {
        std::fs::write(
            &catalog,
            json!({"schema_version":1,"theme_id":MODERN_HANDPAINTED_THEME_ID,"assets":assets}).to_string(),
        )
        .unwrap();
    };
    let base = portrait(&root, 0, 80, 255);
    let sibling = portrait(&root, 1, 80, 255);
    let hd = portrait(&root, 0, 480, 255);
    let mut set = ModernStoryPortraitSet::default();
    write(std::slice::from_ref(&base));
    set.load_story_portraits(&catalog, &root).unwrap();
    assert!(!set.has_hd);
    assert!(set.portraits[&0].hd_image.is_none());
    write(&[base.clone(), hd.clone()]);
    set.load_story_portraits(&catalog, &root).unwrap();
    assert!(set.has_hd);
    let before = set.clone();
    assert_eq!(before.portraits[&0].hd_image.as_ref().unwrap().width, 480);

    let transparent = portrait(&root, 2, 80, 128);
    let mut wrong_digest = hd.clone();
    wrong_digest["sha256"] = json!("wrong");
    let mut wrong_geometry = hd.clone();
    (wrong_geometry["file"], wrong_geometry["sha256"]) = (base["file"].clone(), base["sha256"].clone());
    let mut unsafe_name = hd.clone();
    unsafe_name["file"] = json!("../0-480.png");
    for bad in [
        vec![base.clone(), sibling, hd.clone()],
        vec![base.clone(), base.clone()],
        vec![base.clone(), transparent],
        vec![base.clone(), wrong_digest],
        vec![base.clone(), wrong_geometry],
        vec![base, unsafe_name],
        vec![hd],
    ] {
        write(&bad);
        assert!(set.load_story_portraits(&catalog, &root).is_err());
        assert_eq!(set, before);
    }
}

#[test]
#[ignore = "正式私人素材與 Go 黃金由 tools/rust_r6_opening.sh 安排"]
fn real_story_portraits_match_go() {
    let env = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let mut set = ModernStoryPortraitSet::default();
    set.load_story_portraits(&env("FD2_TEST_OPENING_CATALOG"), &env("FD2_TEST_OPENING_PACK")).unwrap();
    assert!(set.has_hd);
    let mut actual = String::new();
    for (&id, p) in &set.portraits {
        let base = p.image.as_ref().unwrap();
        let hd = p.hd_image.as_ref().unwrap();
        writeln!(actual, "{id} {:x} {:x}", Sha256::digest(base.read_pixels()), Sha256::digest(hd.read_pixels()))
            .unwrap();
    }
    let out = env("FD2_R6_OPENING_OUT");
    std::fs::write(out.join("rust-story-portraits.txt"), &actual).unwrap();
    assert_eq!(actual, std::fs::read_to_string(out.join("go-story-portraits.txt")).unwrap());
    println!("{} 對正式故事頭像與 Go 相同，序列 SHA-256 {:x}", set.portraits.len(), Sha256::digest(actual.as_bytes()));
}

/// Go `addModernMapTilesetFixture`：384 寬的地圖圖集，像素是 (x mod 251, y mod 251, 70, 255)。
fn map_tileset(root: &Path, map_id: i64, height: u32) -> Value {
    let file = format!("map{map_id}.png");
    let pix: Vec<u8> =
        (0..height).flat_map(|y| (0..384u32).flat_map(move |x| [(x % 251) as u8, (y % 251) as u8, 70, 255])).collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 384, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&pix).unwrap();
    std::fs::write(root.join(&file), &bytes).unwrap();
    json!({
        "role":"map_tileset_set", "status":"runtime_candidate", "consumer_contract":"map_tileset_indexed_geometry_v1",
        "map_id":map_id, "tile_width":24, "tile_height":24, "columns":16, "width":384, "height":height,
        "tile_count":height / 24 * 16, "file":file, "sha256":format!("{:x}", Sha256::digest(bytes))
    })
}

fn write_catalog(catalog: &Path, assets: &[Value]) {
    std::fs::write(
        catalog,
        json!({"schema_version":1,"theme_id":MODERN_HANDPAINTED_THEME_ID,"assets":assets}).to_string(),
    )
    .unwrap();
}

/// Go `TestLoadModernStoryPortraitSetAdmitsVariableMapGeometry` 與 `map_tileset_set` 分支的每一項拒收條件：
/// 高度可以不同（第 17 張 576），任何一張不合格整組不採用，集合不變。
#[test]
fn map_tilesets_follow_the_go_contract_and_fail_closed() {
    let root = temp_dir("map-tileset-catalog");
    let catalog = root.join("catalog.json");
    let (map0, map17) = (map_tileset(&root, 0, 432), map_tileset(&root, 17, 576));
    let mut set = ModernStoryPortraitSet::default();
    write_catalog(&catalog, &[map0.clone(), map17.clone()]);
    set.load_map_tilesets(&catalog, &root).unwrap();
    assert_eq!(set.map_tilesets.len(), 2);
    let tileset = set.map_tilesets[&0].as_ref().unwrap();
    assert_eq!((tileset.width, tileset.height), (384, 432));
    let at = ((30 * 384 + 5) * 4) as usize;
    assert_eq!(tileset.read_pixels()[at..at + 4], [5, 30, 70, 255]);
    assert_eq!(set.map_tilesets[&17].as_ref().unwrap().height, 576);
    assert!(!set.has_hd, "24 像素的地圖圖集不是 HD 素材");
    let before = set.clone();

    let with = |field: &str, value: Value| {
        let mut asset = map0.clone();
        asset[field] = value;
        asset
    };
    let cases = [
        (vec![with("status", json!("draft"))], "unsupported status"),
        (vec![with("consumer_contract", json!("other"))], "violates the tileset contract"),
        (vec![with("map_id", json!(33))], "violates the tileset contract"),
        (vec![with("map_id", json!(-1))], "violates the tileset contract"),
        (vec![with("tile_width", json!(23))], "violates the tileset contract"),
        (vec![with("columns", json!(15))], "violates the tileset contract"),
        (vec![with("width", json!(360))], "violates the tileset contract"),
        (vec![with("height", json!(0))], "violates the tileset contract"),
        (vec![with("height", json!(430))], "violates the tileset contract"),
        (vec![with("tile_count", json!(287))], "violates the tileset contract"),
        (vec![map0.clone(), map0.clone()], "is duplicated"),
        (vec![with("file", json!("../map0.png"))], "unsafe path"),
        (vec![with("file", json!("map0.PNG"))], "unsafe path"),
        (vec![with("file", json!("map9.png"))], "modern theme map 0: "),
        (vec![with("sha256", json!("wrong"))], "modern theme map 0: "),
    ];
    for (assets, expected) in cases {
        write_catalog(&catalog, &assets);
        let err = set.load_map_tilesets(&catalog, &root).unwrap_err().to_string();
        assert!(err.contains(expected), "{err}");
        assert_eq!(set, before);
    }
    // 清冊的尺寸與 PNG 不同（契約本身成立）：解碼後的幾何檢查拒收。
    let mut taller = with("height", json!(456));
    taller["tile_count"] = json!(304);
    write_catalog(&catalog, &[taller]);
    let err = set.load_map_tilesets(&catalog, &root).unwrap_err().to_string();
    assert!(err.contains("invalid PNG geometry"), "{err}");
    assert_eq!(set, before);
}

/// Go `TestModernThemeMap0UsesCatalogTileset`：主題有第 0 張的圖集時，`loadMap` 改用它切圖塊。
#[test]
fn load_map_uses_the_catalog_tileset() {
    let root = temp_dir("map-tileset-load-map");
    let catalog = root.join("catalog.json");
    write_catalog(&catalog, &[map_tileset(&root, 0, 432)]);
    let mut set = ModernStoryPortraitSet::default();
    set.load_map_tilesets(&catalog, &root).unwrap();
    let mut g = Game { modern_story_portraits: Some(set), ..Default::default() };
    g.load_map("assets/maps/map0").unwrap();
    assert!(g.modern_map_tileset_loaded, "map0 沒有採用清冊的圖集");
    assert_eq!(g.tiles.len(), 288);
    // 第 17 塊在第二列第二欄，左上角是圖集的 (24, 24)。
    assert_eq!(g.tiles[17].as_ref().unwrap().read_pixels()[..4], [24, 24, 70, 255]);
    let mut original = Game::default();
    original.load_map("assets/maps/map0").unwrap();
    assert!(!original.modern_map_tileset_loaded);
    assert_ne!(original.tiles[17], g.tiles[17]);
}

/// Go `TestModernThemePrivateCatalogAdmitsAllMaps`：正式圖包 33 張戰場都有圖集。另外核對每張地圖用到的圖塊編號都在圖集內
/// （Go 沒有這一項；超出範圍時兩版都會在繪圖時取不到圖塊）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_map_tilesets_cover_all_33_maps() {
    let env = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let mut set = ModernStoryPortraitSet::default();
    set.load_map_tilesets(&env("FD2_TEST_OPENING_CATALOG"), &env("FD2_TEST_OPENING_PACK")).expect("地圖圖集");
    assert_eq!(set.map_tilesets.len(), 33);
    for id in 0..33 {
        let tileset = set.map_tilesets[&id].as_ref().unwrap_or_else(|| panic!("map{id} 沒有圖集"));
        let raw = std::fs::read(asset_path(&format!("assets/maps/map{id}/map.json"))).unwrap();
        let m: MapData = serde_json::from_slice(&raw).unwrap();
        let tiles = map_tiles(tileset, &m);
        let used = m.tiles.iter().copied().max().unwrap_or(0);
        assert!(used < tiles.len() as i64, "map{id} 用到圖塊 {used}，圖集只有 {} 塊", tiles.len());
    }
    println!("33 張戰場圖集載入，每張地圖用到的圖塊都在圖集內");
}

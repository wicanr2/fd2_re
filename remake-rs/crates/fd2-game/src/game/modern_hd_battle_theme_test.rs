//! 戰鬥素材的清冊載入（`load_battle_art`）與 HD 戰鬥狀態欄（Go `drawBattlePanel` 的 `modernPanel` 分支）。
//!
//! 夾具自己寫 PNG 與 JSON；動畫、效果、場景圖與撞擊音效要原版分離包的中繼資料，由各自的測試與 `real_art_*` 驗證。

use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;
use crate::game::modern_hd_battle_assets::tests::png_bytes;
use crate::test_support::temp_dir;

const HUD_FILE: &str = "battle-hud-panel.png";
const ICON_NAMES: [&str; 4] = ["attack.png", "spell.png", "item.png", "wait.png"];
const PROFILE_FILE: &str = "presentation.json";
const PROFILE_TEXT: &str = r#"{"schema_version":1,"max_zoom":1.07,"impact_hold_frames":4}"#;

struct Pack {
    root: PathBuf,
    catalog: PathBuf,
    hud: Value,
    icons: Value,
    profile: Value,
}

fn pack() -> Pack {
    let root = temp_dir("battle-theme");
    let hud_raw = png_bytes(149, 42, |x, _| [x as u8, 20, 30, 255]);
    std::fs::write(root.join(HUD_FILE), &hud_raw).unwrap();
    let mut icon_hashes = Vec::new();
    for (i, name) in ICON_NAMES.into_iter().enumerate() {
        let raw = png_bytes(28, 26, |x, _| [i as u8 * 40, x as u8, 9, 255]);
        std::fs::write(root.join(name), &raw).unwrap();
        icon_hashes.push(sha256_hex(&raw));
    }
    std::fs::write(root.join(PROFILE_FILE), PROFILE_TEXT).unwrap();
    Pack {
        catalog: root.join("catalog.json"),
        hud: json!({
            "role": "battle_hud_panel", "status": "runtime_candidate", "file": HUD_FILE, "width": 149, "height": 42,
            "sha256": sha256_hex(&hud_raw), "consumer_contract": "battle_status_panel_149x42_v1"
        }),
        icons: json!({
            "role": "battle_action_icon_set", "status": "runtime_ready", "files": ICON_NAMES, "width": 28, "height": 26,
            "frame_count": 4, "frame_sha256": icon_hashes, "semantics": ["attack", "spell", "item", "wait"],
            "consumer_contract": "battle_action_icons_4x28x26_v1"
        }),
        profile: json!({
            "role": "battle_presentation_profile", "status": "runtime_candidate", "file": PROFILE_FILE,
            "sha256": sha256_hex(PROFILE_TEXT.as_bytes()), "consumer_contract": "hd1_battle_presentation_v1"
        }),
        root,
    }
}

impl Pack {
    fn write(&self, assets: &[Value]) {
        let text = json!({"schema_version": 1, "theme_id": MODERN_HANDPAINTED_THEME_ID, "assets": assets});
        std::fs::write(&self.catalog, text.to_string()).unwrap();
    }

    fn load(&self, set: &mut ModernStoryPortraitSet, assets: &[Value]) -> Result<()> {
        self.write(assets);
        set.load_battle_art(&self.catalog, &self.root)
    }

    fn all(&self) -> Vec<Value> {
        vec![
            json!({"role": "story_portrait_frame"}), // 別的角色由別的載入器處理，這裡略過。
            self.hud.clone(),
            self.icons.clone(),
            self.profile.clone(),
        ]
    }
}

#[test]
fn battle_art_loads_hud_icons_and_presentation_from_the_catalog() {
    let pack = pack();
    let mut set = ModernStoryPortraitSet::default();
    pack.load(&mut set, &pack.all()).unwrap();
    let hud = set.battle_hud_panel.as_ref().expect("HUD 面板");
    assert_eq!((hud.width, hud.height), (149, 42));
    assert_eq!(set.battle_action_icons.len(), 4);
    assert!(set.battle_action_icons.iter().all(|icon| icon.as_ref().is_some_and(|p| (p.width, p.height) == (28, 26))));
    assert_eq!(
        set.battle_presentation,
        Some(ModernBattlePresentationProfile { schema_version: 1, max_zoom: 1.07, impact_hold_frames: 4 })
    );
    // 面板、圖示與設定不是 HD 美術，不會讓主題變成「有 HD」。
    assert!(!set.has_hd && !set.has_battle_animations() && !set.has_battle_surfaces());
    // 空清冊載入成功並清掉舊的戰鬥素材（全部由清冊決定）。
    pack.load(&mut set, &[]).unwrap();
    assert!(set.battle_hud_panel.is_none() && set.battle_action_icons.is_empty() && set.battle_presentation.is_none());
}

#[test]
fn battle_art_rejects_every_bad_entry_and_keeps_the_set_unchanged() {
    let pack = pack();
    let mut loaded = ModernStoryPortraitSet::default();
    pack.load(&mut loaded, &pack.all()).unwrap();
    let before = loaded.clone();
    let write_png = |name: &str, w: u32, h: u32, alpha: u8| {
        let raw = png_bytes(w, h, |_, _| [1, 2, 3, alpha]);
        std::fs::write(pack.root.join(name), &raw).unwrap();
        sha256_hex(&raw)
    };
    let mutate = |value: &Value, key: &str, new: Value| {
        let mut out = value.clone();
        out[key] = new;
        out
    };
    let soft = write_png("soft-hud.png", 149, 42, 254);
    let small = write_png("small-hud.png", 148, 42, 255);
    let soft_icon = write_png("soft-icon.png", 28, 26, 200);
    let mut bad_icon_files = ICON_NAMES.to_vec();
    bad_icon_files[2] = "soft-icon.png";
    let mut swapped = vec!["spell", "attack", "item", "wait"];
    swapped.truncate(4);
    let mut wrong_hash = pack.icons["frame_sha256"].clone();
    wrong_hash[1] = json!(sha256_hex(b"other"));
    let mut soft_icon_hashes = pack.icons["frame_sha256"].clone();
    soft_icon_hashes[2] = json!(soft_icon);
    let cases: Vec<(&str, Vec<Value>)> = vec![
        ("hud status", vec![mutate(&pack.hud, "status", json!("draft"))]),
        ("hud contract", vec![mutate(&pack.hud, "consumer_contract", json!("battle_status_panel_149x42_v2"))]),
        ("hud width", vec![mutate(&pack.hud, "width", json!(148))]),
        ("hud path", vec![mutate(&pack.hud, "file", json!("../battle-hud-panel.png"))]),
        ("hud extension", vec![mutate(&pack.hud, "file", json!("battle-hud-panel.bmp"))]),
        ("hud missing file", vec![mutate(&pack.hud, "file", json!("absent.png"))]),
        ("hud sha", vec![mutate(&pack.hud, "sha256", json!(sha256_hex(b"other")))]),
        ("hud geometry", vec![mutate(&mutate(&pack.hud, "file", json!("small-hud.png")), "sha256", json!(small))]),
        ("hud opaque", vec![mutate(&mutate(&pack.hud, "file", json!("soft-hud.png")), "sha256", json!(soft))]),
        ("hud duplicate", vec![pack.hud.clone(), pack.hud.clone()]),
        ("hud scale", vec![mutate(&pack.hud, "visual_scale_percent", json!(115))]),
        ("hud scale null", vec![mutate(&pack.hud, "visual_scale_percent", Value::Null)]),
        ("icons status", vec![mutate(&pack.icons, "status", json!("draft"))]),
        ("icons contract", vec![mutate(&pack.icons, "consumer_contract", json!("other"))]),
        ("icons count", vec![mutate(&pack.icons, "frame_count", json!(3))]),
        ("icons order", vec![mutate(&pack.icons, "semantics", json!(swapped))]),
        ("icons duplicate", vec![pack.icons.clone(), pack.icons.clone()]),
        (
            "icons path",
            vec![mutate(&pack.icons, "files", json!(["../attack.png", "spell.png", "item.png", "wait.png"]))],
        ),
        ("icons sha", vec![mutate(&pack.icons, "frame_sha256", wrong_hash)]),
        ("icons size", vec![mutate(&pack.icons, "width", json!(26))]),
        (
            "icons opaque",
            vec![mutate(&mutate(&pack.icons, "files", json!(bad_icon_files)), "frame_sha256", soft_icon_hashes)],
        ),
        ("profile status", vec![mutate(&pack.profile, "status", json!("draft"))]),
        ("profile extension", vec![mutate(&pack.profile, "file", json!(HUD_FILE))]),
        ("profile digest", vec![mutate(&pack.profile, "sha256", json!(sha256_hex(b"other")))]),
        ("profile duplicate", vec![pack.profile.clone(), pack.profile.clone()]),
    ];
    for (name, assets) in &cases {
        assert!(pack.load(&mut loaded, assets).is_err(), "{name}: invalid entry accepted");
        assert_eq!(loaded, before, "{name}: failed load changed the theme");
    }
    // 有一項壞，整份清冊都不安裝（圖示壞在 HUD 之後）。
    let mut assets = pack.all();
    assets[2] = mutate(&pack.icons, "status", json!("draft"));
    assert!(pack.load(&mut loaded, &assets).is_err());
    assert_eq!(loaded, before);
}

#[test]
fn battle_presentation_profile_accepts_only_the_approved_values() {
    let pack = pack();
    let asset = |text: &str| {
        std::fs::write(pack.root.join(PROFILE_FILE), text).unwrap();
        mutate_digest(&pack.profile, text)
    };
    fn mutate_digest(profile: &Value, text: &str) -> Value {
        let mut out = profile.clone();
        out["sha256"] = json!(sha256_hex(text.as_bytes()));
        out
    }
    let mut ok = ModernStoryPortraitSet::default();
    let spaced = "{\n  \"schema_version\": 1,\n  \"max_zoom\": 1.07,\n  \"impact_hold_frames\": 4\n}\n";
    pack.load(&mut ok, &[asset(spaced)]).unwrap();
    assert_eq!(ok.battle_presentation.map(|p| p.impact_hold_frames), Some(4));
    for (what, text) in [
        ("schema", r#"{"schema_version":2,"max_zoom":1.07,"impact_hold_frames":4}"#),
        ("zoom", r#"{"schema_version":1,"max_zoom":1.08,"impact_hold_frames":4}"#),
        ("hold", r#"{"schema_version":1,"max_zoom":1.07,"impact_hold_frames":5}"#),
        ("unknown field", r#"{"schema_version":1,"max_zoom":1.07,"impact_hold_frames":4,"extra":1}"#),
        ("missing field", r#"{"schema_version":1,"max_zoom":1.07}"#),
        ("float schema", r#"{"schema_version":1.0,"max_zoom":1.07,"impact_hold_frames":4}"#),
        ("trailing", r#"{"schema_version":1,"max_zoom":1.07,"impact_hold_frames":4} {}"#),
        ("not json", "zoom please"),
    ] {
        let mut set = ModernStoryPortraitSet::default();
        assert!(pack.load(&mut set, &[asset(text)]).is_err(), "{what}: unsupported profile accepted");
        assert!(set.battle_presentation.is_none());
    }
    // 超過 4096 位元組一律拒收，即使內容是合法 JSON。
    let big = format!("{PROFILE_TEXT}{}", " ".repeat(4096));
    let mut set = ModernStoryPortraitSet::default();
    assert!(pack.load(&mut set, &[asset(&big)]).is_err());
    std::fs::write(pack.root.join(PROFILE_FILE), PROFILE_TEXT).unwrap();
}

#[test]
fn battle_art_requires_a_catalog_with_the_modern_identity() {
    let pack = pack();
    let mut set = ModernStoryPortraitSet::default();
    std::fs::write(
        &pack.catalog,
        json!({"schema_version": 2, "theme_id": MODERN_HANDPAINTED_THEME_ID, "assets": []}).to_string(),
    )
    .unwrap();
    assert!(set.load_battle_art(&pack.catalog, &pack.root).is_err());
    std::fs::write(&pack.catalog, json!({"schema_version": 1, "theme_id": "other", "assets": []}).to_string()).unwrap();
    assert!(set.load_battle_art(&pack.catalog, &pack.root).is_err());
    assert!(set.load_battle_art(&pack.root.join("absent.json"), &pack.root).is_err());
}

fn solid(r: u8, g: u8, b: u8) -> Arc<Picture> {
    Arc::new(Picture::from_nrgba(149, 42, &[r, g, b, 255].repeat(149 * 42)))
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

/// Go `drawBattlePanel` 的 `modernPanel`：主題帶 149×42 的狀態欄面板時，面板換成主題的（仍是 2 倍），原生數值核心
/// 不畫；血條填充照原版的位置與顏色。
#[test]
fn battle_status_bar_uses_the_themed_panel_and_keeps_the_bars() {
    const NATIVE_PANEL: [u8; 4] = [10, 10, 200, 255];
    const THEMED_PANEL: [u8; 4] = [200, 10, 10, 255];
    let draw = |theme: Option<ModernStoryPortraitSet>| {
        let mut g = Game { panel: Some(solid(10, 10, 200)), modern_story_portraits: theme, ..Default::default() };
        let mut screen = Picture::new_image(640, 400);
        g.draw_battle_panel(&mut screen, 10.0, 20.0, "索爾", 5, 40, 80, 10, 20);
        screen
    };
    let faithful = draw(None);
    let themed =
        draw(Some(ModernStoryPortraitSet { battle_hud_panel: Some(solid(200, 10, 10)), ..Default::default() }));
    // 沒有 HUD 面板的主題（F2 但清冊沒登錄）照原版畫。
    let without_panel = draw(Some(ModernStoryPortraitSet::default()));
    assert_eq!(without_panel.read_pixels(), faithful.read_pixels());
    // 面板：原生是藍、主題是紅；範圍都是 (10,20) 起 298×84。
    assert_eq!(pixel(&faithful, 10 + 4, 20 + 4), NATIVE_PANEL);
    assert_eq!(pixel(&themed, 10 + 4, 20 + 4), THEMED_PANEL);
    assert_eq!(pixel(&themed, 10 + 297, 20 + 83), THEMED_PANEL);
    assert_eq!(pixel(&themed, 10 + 298, 20 + 84), [0, 0, 0, 0]);
    // HP 血條：槽左端 x = 10 + 42，頂邊亮 2 列、本體其餘 8 列；寬 = round(204 * 40/80) = 102。
    for screen in [&faithful, &themed] {
        assert_eq!(pixel(screen, 52, 64), [0xf8, 0xe8, 0x80, 0xff]);
        assert_eq!(pixel(screen, 52, 66), [0xf0, 0xc8, 0x30, 0xff]);
        assert_eq!(pixel(screen, 52 + 101, 66), [0xf0, 0xc8, 0x30, 0xff]);
        assert_eq!(
            pixel(screen, 52 + 102, 66),
            if std::ptr::eq(screen, &faithful) { NATIVE_PANEL } else { THEMED_PANEL }
        );
        // MP 血條：槽在 y = 20 + 62。Go 以目前 MP 當上限（`mpmx := mp`），填滿整個槽，寬 204。
        assert_eq!(pixel(screen, 52, 82), [0xf0, 0x70, 0x60, 0xff]);
        assert_eq!(pixel(screen, 52, 84), [0xc8, 0x28, 0x20, 0xff]);
        assert_eq!(pixel(screen, 52 + 203, 84), [0xc8, 0x28, 0x20, 0xff]);
    }
}

fn proc_status_kib(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn real_paths() -> (PathBuf, PathBuf) {
    let env = |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"))
}

/// 正式 HD 圖包的戰鬥素材：清冊載入只核對檔案與標頭，不解碼（按需，#317）；量測載入時間與記憶體。
/// 需要分離素材包（`FD2_ASSET_PACK`）核對 FIGANI／FDOTHER／BG／TAI／撞擊音效的原生來源。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_battle_art_loads_on_demand_from_the_private_pack() {
    let (catalog, pack) = real_paths();
    let (rss_before, started) = (proc_status_kib("VmRSS:"), std::time::Instant::now());
    let mut set = ModernStoryPortraitSet::default();
    set.load_battle_art(&catalog, &pack).expect("戰鬥素材清冊");
    let (elapsed, rss_after, hwm) = (started.elapsed(), proc_status_kib("VmRSS:"), proc_status_kib("VmHWM:"));
    // 清冊的登錄數（見 PORTING.md #333 第一片）：264 張 FIGANI 動畫、23 張 FDOTHER 效果、86 張場景圖（BG、TAI 兩個封存）。
    assert_eq!((set.battle_animations.len(), set.battle_effects.len()), (264, 23));
    let surfaces: usize = set.battle_surfaces.values().map(BTreeMap::len).sum();
    assert_eq!(surfaces, 86, "{:?}", set.battle_surfaces.iter().map(|(k, v)| (k, v.len())).collect::<Vec<_>>());
    assert_eq!(set.physical_sfx.len(), 5);
    assert!(set.physical_sfx.values().all(|ogg| ogg.starts_with(b"OggS")));
    assert_eq!(set.battle_hud_panel.as_ref().map(|p| (p.width, p.height)), Some((149, 42)));
    assert_eq!(set.battle_action_icons.len(), 4);
    assert_eq!(set.battle_presentation.map(|p| (p.max_zoom, p.impact_hold_frames)), Some((1.07, 4)));
    assert!(set.has_hd && set.has_battle_animations() && set.has_battle_surfaces());
    // 載入時一張都沒解碼。
    let decoded_frames: usize = set
        .battle_animations
        .values()
        .chain(set.battle_effects.values())
        .map(|entry| entry.published_frames().iter().flatten().count())
        .sum();
    let decoded_surfaces = set.battle_surfaces.values().flat_map(BTreeMap::values).filter(|s| s.decoded()).count();
    assert_eq!((decoded_frames, decoded_surfaces), (0, 0));
    let frames: usize =
        set.battle_animations.values().chain(set.battle_effects.values()).map(|e| e.frame_count()).sum();
    // 重載同一份清冊：登錄數相同（資源是新的控制代碼，不與舊的相等）。
    set.load_battle_art(&catalog, &pack).expect("重載");
    assert_eq!((set.battle_animations.len(), set.battle_effects.len(), set.physical_sfx.len()), (264, 23, 5));
    println!(
        "battle_art: {:.3}s，RSS {} -> {} MiB（+{} MiB，HWM {} MiB），動畫 {}、效果 {}、場景圖 {}、共 {} 個 PNG 畫格未解碼",
        elapsed.as_secs_f64(),
        rss_before / 1024,
        rss_after / 1024,
        rss_after.saturating_sub(rss_before) / 1024,
        hwm / 1024,
        set.battle_animations.len(),
        set.battle_effects.len(),
        surfaces,
        frames
    );
}

/// 抽樣解碼：按需預備通過延後的透明度檢查、畫格尺寸符合原生描述，並量測每張的解碼時間與預備後的記憶體。
/// 完整 264＋23 筆的逐格解碼要數分鐘，這裡取每 N 筆一筆與全部場景圖。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_battle_assets_pass_the_deferred_checks_when_prepared() {
    let (catalog, pack) = real_paths();
    let mut set = ModernStoryPortraitSet::default();
    set.load_battle_art(&catalog, &pack).expect("戰鬥素材清冊");
    let rss_loaded = proc_status_kib("VmRSS:");
    let sample = |keys: Vec<i64>, step: usize| keys.into_iter().step_by(step).collect::<Vec<_>>();
    let figures = sample(set.battle_animations.keys().copied().collect(), 20);
    let effects = sample(set.battle_effects.keys().copied().collect(), 4);
    let (mut frames, mut elapsed) = (0usize, std::time::Duration::ZERO);
    for (archive, resources) in [("FIGANI.DAT", &figures), ("FDOTHER.DAT", &effects)] {
        for &resource in resources {
            let started = std::time::Instant::now();
            set.verify_battle_hd_resource(archive, resource)
                .unwrap_or_else(|err| panic!("{archive} {resource}: {err}"));
            elapsed += started.elapsed();
            let entry = if archive == "FDOTHER.DAT" {
                &set.battle_effects[&resource]
            } else {
                &set.battle_animations[&resource]
            };
            frames += entry.frame_count();
        }
    }
    assert!(set.notices.take().is_empty(), "registered resources were rejected by the deferred check");
    assert_eq!(set.battle_animations.len(), 264);
    // 預備（發布）一場戰鬥會用到的資源（第一章弓手 FIGANI 24、25 與山賊 288、289）：畫格是原生描述的 6 倍或明確的 HD
    // 矩形，記憶體只多這幾個資源。
    let resources = [24i64, 25, 288, 289];
    let rss_before = proc_status_kib("VmRSS:");
    let started = std::time::Instant::now();
    set.prepare_battle_hd_resources(&resources).unwrap();
    let prepare = started.elapsed();
    let mut published = Vec::new();
    for &resource in &resources {
        let entry = &set.battle_animations[&resource];
        let frames = entry.published_frames();
        assert!(frames.iter().all(Option::is_some), "FIGANI {resource}");
        for (index, picture) in frames.iter().enumerate() {
            let picture = picture.as_ref().unwrap();
            assert_eq!((picture.width, picture.height), entry.sizes[index]);
        }
        published.extend(frames);
    }
    let resource = resources[0];
    let rss_prepared = proc_status_kib("VmRSS:");
    // 換一個資源：前一個的畫格被釋放。
    let other = figures[0];
    set.prepare_battle_hd_resources(&[other]).unwrap();
    assert!(set.battle_animations[&resource].published_frames().iter().all(Option::is_none));
    // 全部場景圖：每一張都能對上原生來源並通過檢查，快取只留最近 12 張。
    let surfaces_root = separated_asset_path("surfaces");
    let started = std::time::Instant::now();
    let mut count = 0;
    for (archive, entries) in &set.battle_surfaces {
        for &resource in entries.keys() {
            let native = fdother::load_separated_single_frame(&surfaces_root, archive, resource).unwrap();
            let mut frame = modern_hd_battle_surface_frame(&native).unwrap();
            (frame.x, frame.y) = if archive == "TAI.DAT" { (164, 157) } else { (0, 50) };
            let source =
                ModernHDBattleSource { archive: archive.clone(), resource, frame, fill: -1, ..Default::default() };
            let (picture, hash) =
                set.battle_surface_hd(&source).unwrap().unwrap_or_else(|| panic!("{archive} {resource} rejected"));
            assert_eq!((picture.width, picture.height), (native.width * 6, native.height * 6));
            assert_eq!(hash.len(), 64);
            count += 1;
        }
    }
    assert_eq!(count, 86);
    assert!(set.notices.take().is_empty(), "registered surfaces were rejected by the deferred check");
    assert!(set.has_battle_surfaces());
    println!(
        "battle_decode: 抽樣 {} 筆（{} 個畫格）驗證 {:.3}s（每格約 {:.0} ms）；預備一場戰鬥的 4 個資源（{} 格）{:.3}s、RSS +{} MiB（載入後 {} MiB）；86 張場景圖解碼 {:.3}s",
        figures.len() + effects.len(),
        frames,
        elapsed.as_secs_f64(),
        elapsed.as_secs_f64() * 1000.0 / frames as f64,
        published.len(),
        prepare.as_secs_f64(),
        rss_prepared.saturating_sub(rss_before) / 1024,
        rss_loaded / 1024,
        started.elapsed().as_secs_f64()
    );
}

/// 正式 HD 面板畫在戰鬥狀態欄上：面板是主題的 149×42 圖的 2 倍，血條照原版位置。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_battle_status_bar_draws_the_registered_hud_panel() {
    let (catalog, pack) = real_paths();
    let mut set = ModernStoryPortraitSet::default();
    set.load_battle_art(&catalog, &pack).expect("戰鬥素材清冊");
    let hud = set.battle_hud_panel.clone().expect("HUD 面板");
    let mut g = Game { modern_story_portraits: Some(set), ..Default::default() };
    let mut screen = Picture::new_image(640, 400);
    g.draw_battle_panel(&mut screen, 20.0, 30.0, "索爾", 12, 60, 80, 30, 50);
    // 面板左上到右下的每個像素都是主題圖放大 2 倍（血條與名字蓋過的格子除外，所以只抽四個角與中間的一列）。
    for (x, y) in [(0, 0), (148, 0), (0, 41), (148, 41), (3, 10), (140, 5)] {
        let want = hud.read_pixels()[((y * 149 + x) * 4) as usize..((y * 149 + x) * 4 + 4) as usize].to_vec();
        for (dx, dy) in [(0, 0), (1, 1)] {
            let at = (((30 + y * 2 + dy) * 640 + 20 + x * 2 + dx) * 4) as usize;
            assert_eq!(&screen.read_pixels()[at..at + 4], &want[..], "({x},{y})+({dx},{dy})");
        }
    }
    // 血條的填充色（HP 黃）在槽左端。
    let at = ((74 * 640 + 20 + 42) * 4) as usize;
    assert_eq!(&screen.read_pixels()[at..at + 4], &[0xf8, 0xe8, 0x80, 0xff]);
}

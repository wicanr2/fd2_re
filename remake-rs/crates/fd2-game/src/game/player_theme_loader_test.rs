//! 主題包的載入降級（Go `loadModernStoryPortraitSetWithProgress`：每一種 HD 素材都是選配，只有群組不完整才失敗）。
//!
//! 夾具是臨時目錄裡手寫的清冊與最小的 PNG，不需要私人素材包。

use std::path::Path;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::*;
use crate::test_support::temp_dir;

fn write_png(root: &Path, name: &str, width: u32, height: u32, rgba: &[u8]) -> String {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(rgba).unwrap();
    std::fs::write(root.join(name), &bytes).unwrap();
    format!("{:x}", Sha256::digest(bytes))
}

fn portrait(root: &Path, speaker: i64, side: u32) -> Value {
    let file = format!("portrait-{speaker}-{side}.png");
    let sha = write_png(root, &file, side, side, &[73, 11, 25, 255].repeat((side * side) as usize));
    let (role, contract) = if side == 80 {
        ("story_portrait_frame", "native_story_dialogue_rgba_overlay_v1")
    } else {
        ("story_portrait_hd_frame", "native_story_dialogue_rgba_overlay_hd6_v1")
    };
    json!({
        "role":role, "consumer_contract":contract, "status":"runtime_ready", "speaker_id":speaker,
        "frame":0, "mouth_state":"closed", "width":side, "height":side, "file":file, "sha256":sha
    })
}

/// 24 像素的靜態地圖人物父層：三格各有一個不同位置的不透明像素。
fn static_parent(root: &Path, group: i64) -> Value {
    let mut files = Vec::new();
    let mut shas = Vec::new();
    for phase in 0..3usize {
        let mut pixels = vec![0u8; 24 * 24 * 4];
        let at = (12 * 24 + 4 + phase) * 4;
        pixels[at..at + 4].copy_from_slice(&[200, 60, 40, 255]);
        let name = format!("sprite-{group}-{phase}.png");
        shas.push(write_png(root, &name, 24, 24, &pixels));
        files.push(name);
    }
    json!({
        "role":"map_sprite_set", "source_group":group, "status":"runtime_ready",
        "consumer_contract":"fdicon_static_sprite_3x24_v1", "frame_count":3, "width":24, "height":24,
        "alpha_contract":"binary", "cycle_policy":"static_three_phase", "files":files, "frame_sha256":shas
    })
}

/// 只有 HD 子層的清冊項目（檔案不存在也沒關係：集合完整檢查在讀檔之前）。
fn static_hd_child(group: i64) -> Value {
    json!({
        "role":"map_sprite_hd_set", "source_group":group, "status":"runtime_ready",
        "consumer_contract":"fdicon_hd_static_sprite_3x144_v1", "frame_count":3, "width":144, "height":144,
        "alpha_contract":"coverage", "layout_policy":"contain_22px_cell_feet_v1", "cycle_policy":"static_three_phase",
        "files":["a.png","b.png","c.png"], "frame_sha256":["a","b","c"]
    })
}

/// 建立臨時圖包：`assets` 收到圖包目錄並回傳清冊項目，檔案由它寫進該目錄。
fn pack(assets: impl FnOnce(&Path) -> Vec<Value>) -> (PathBuf, PathBuf) {
    let root = temp_dir("theme-art-degrade");
    let catalog = root.join("catalog.json");
    let assets = assets(&root);
    std::fs::write(
        &catalog,
        json!({"schema_version":1,"theme_id":MODERN_HANDPAINTED_THEME_ID,"assets":assets}).to_string(),
    )
    .unwrap();
    (catalog, root)
}

fn visible_group() -> i64 {
    (0..fdicon::NATIVE_SOURCE_GROUP_COUNT).find(|&id| fdicon::native_source_group_has_pixels(id)).unwrap()
}

fn load(catalog: &Path, root: &Path) -> Result<ModernThemeArt> {
    load_theme_art_from(catalog, root, &root.join("no-original-pack"), None)
}

#[test]
fn web_batches_wait_for_render_frames_and_publish_only_after_success() {
    for valid in [true, false] {
        let (catalog, root) = pack(|root| {
            let mut entries = vec![portrait(root, 0, 80), portrait(root, 0, 480)];
            if !valid {
                entries.push(static_hd_child(0));
            }
            entries
        });
        let mut load = ModernThemeLoad::finished_for_test((false, false, false), None, Err(game_err!("unused")));
        load.done = channel().1;
        load.batch = Some(Box::new(ThemeBatch::new((catalog, root.clone(), root))));
        let mut game = Game {
            modern_theme_loading: Some(load),
            msg: THEME_LOADING.into(),
            interface_mode: PLAYER_INTERFACE_HD.into(),
            ..Default::default()
        };
        game.request_modern_theme(false, ModernThemePending::InterfaceAuto);
        for frame in 0..if valid { 9 } else { 2 } {
            for _ in 0..4 {
                game.poll_modern_theme_load();
            }
            let load = game.modern_theme_loading.as_ref().unwrap();
            assert!(load.pending_interface_auto);
            assert_eq!(load.batch.as_ref().unwrap().next, frame);
            game.advance_theme_frame();
            assert!(game.modern_theme_cache.is_none() && game.modern_story_portraits.is_none());
        }
        game.advance_theme_frame();
        let load = game.modern_theme_loading.as_ref().unwrap();
        assert!(load.batch.is_none());
        assert_eq!(load.arrived.as_ref().unwrap().is_ok(), valid);
        if valid {
            assert_eq!(load.percent(), 100);
        }
        game.poll_modern_theme_load();
        assert!(game.modern_theme_loading.is_none());
        assert_eq!(game.modern_theme_cache.is_some(), valid);
        if !valid {
            assert!(game.msg.starts_with("現代主題不可用"), "{}", game.msg);
        }
    }
}

#[test]
#[ignore = "需要正式 HD 圖包與原版素材"]
fn real_art_theme_progress_reaches_completion() {
    let catalog = std::env::var("FD2_TEST_OPENING_CATALOG").unwrap();
    let counts = theme_group_sizes(Path::new(&catalog)).unwrap();
    assert!(counts.iter().all(|&n| n > 0));
    let percent = AtomicU8::new(0);
    let mut batch = ThemeBatch::new(theme_paths());
    let mut previous = 0;
    for group in 0..counts.len() {
        assert_eq!(batch.advance(Some(&percent)).unwrap(), group + 1 == counts.len());
        let now = percent.load(Ordering::Relaxed);
        assert!(now >= previous);
        previous = now;
    }
    let art = batch.art;
    assert!(art.set.has_hd && art.opening.is_some());
    assert_eq!(percent.load(Ordering::Relaxed), 100);
    eprintln!("清冊各組項目數 {counts:?}");
}

#[test]
fn theme_progress_counts_only_completed_groups_and_preserves_messages() {
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), static_hd_child(0)]);
    let percent = AtomicU8::new(0);
    assert!(load_theme_art_from(&catalog, &root, &root, Some(&percent)).is_err());
    assert_eq!(percent.load(Ordering::Relaxed), 50);
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), portrait(root, 0, 480)]);
    let art = load_theme_art_from(&catalog, &root, &root, Some(&percent)).unwrap();
    assert_eq!(percent.load(Ordering::Relaxed), 100);
    let mut load = ModernThemeLoad::finished_for_test((true, false, false), None, Ok(art));
    let (send, done) = channel();
    load.done = done;
    let progress = load.percent.clone();
    let mut g = Game { modern_theme_loading: Some(load), msg: THEME_LOADING.into(), ..Default::default() };
    assert_eq!(g.toolbar_labels()[1], "載入中");
    progress.store(67, Ordering::Relaxed);
    g.poll_modern_theme_load();
    assert_eq!(g.toolbar_labels()[1], "67%");
    assert_eq!(g.msg, "HD 主題素材載入中（67%），完成後自動切換……");
    g.msg = "其他訊息".into();
    progress.store(92, Ordering::Relaxed);
    g.poll_modern_theme_load();
    assert_eq!(g.msg, "其他訊息");
    assert_eq!(g.toolbar_labels()[1], "92%");
    drop(send);
    g.poll_modern_theme_load();
    assert!(g.modern_theme_loading.is_none() && g.msg.contains("background worker exited"));
}

/// Go `loadModernStoryPortraitSet`：清冊只有 80 像素頭像時載入成功，沒有 HD 素材（`hasHD` 假），也沒有 HD 開場。
/// Rust 之前整個失敗（"HD story portraits unavailable"）。
#[test]
fn a_pack_without_hd_assets_loads_without_hd() {
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), portrait(root, 1, 80)]);
    let art = load(&catalog, &root).unwrap_or_else(|err| panic!("{}", err.message()));
    assert_eq!(art.set.portraits.len(), 2);
    assert!(!art.set.has_hd, "沒有任何 HD 素材");
    assert!(art.opening.is_none());
    assert!(art.set.map_sprites.is_empty() && art.set.map_sprites_hd.is_empty());
    assert!(art.set.facility_scenes.is_empty() && art.set.ui_panel_icons.is_empty());
    assert!(art.set.map_overlays.is_none() && art.set.map_effects.is_none());
}

/// 故事頭像至少要有一張（Go `len(set.portraits) == 0`），這一條沒有放寬。
#[test]
fn a_pack_without_story_portraits_still_fails() {
    let (catalog, root) = pack(|_| Vec::new());
    let err = load(&catalog, &root).err().expect("沒有頭像應該失敗");
    assert!(err.message().contains("no story portrait"), "{}", err.message());
}

/// HD 頭像不需要 HD 開場：有 HD 頭像就是 HD 主題，沒有開場則 `opening` 為空（Rust 之前要求開場，缺了整個失敗）。
#[test]
fn hd_portraits_without_an_opening_make_an_hd_theme() {
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), portrait(root, 0, 480)]);
    let art = load(&catalog, &root).unwrap_or_else(|err| panic!("{}", err.message()));
    assert!(art.set.has_hd && art.opening.is_none());
    assert_eq!(art.set.portraits[&0].hd_image.as_ref().unwrap().width, 480);
}

/// Go `validateModernHDMapSpriteParents`：沒有 HD 小人物時，24 像素父層可以只有一個子集，不要求涵蓋每一組。
#[test]
fn map_sprite_parents_load_as_a_subset_without_hd_children() {
    let group = visible_group();
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), static_parent(root, group)]);
    let art = load(&catalog, &root).unwrap_or_else(|err| panic!("{}", err.message()));
    assert_eq!(art.set.map_sprites.keys().copied().collect::<Vec<_>>(), vec![group]);
    assert_eq!(art.set.map_sprites[&group].len(), 3);
    assert!(art.set.map_sprites_hd.is_empty() && art.set.map_sprite_feet.is_empty());
    assert!(!art.set.has_hd, "24 像素的父層不算 HD 素材");
}

/// 有 HD 小人物就要完整：只有一組 HD 子層（沒有父層、也沒有涵蓋全部來源組）失敗，不發布任何素材。
#[test]
fn a_partial_hd_sprite_collection_still_fails() {
    let (catalog, root) = pack(|root| vec![portrait(root, 0, 80), static_hd_child(visible_group())]);
    let err = load(&catalog, &root).err().expect("不完整的 HD 集合應該失敗");
    assert!(err.message().contains("incomplete parent or HD collection"), "{}", err.message());
}

/// 啟動決定（`plan_startup_theme`）：工具路徑同步載入沒有 HD 素材的主題時，沒有指定介面就維持原版；有 HD 素材才是 HD。
/// 明確指定的介面照指定（Go 只在 `interfaceMode == ""` 時看 `hasHD`）。
#[test]
fn startup_without_hd_assets_keeps_the_original_interface() {
    let plan = |has_hd: bool, env: &str, configured: &str| plan_startup_theme(false, true, has_hd, env, configured);
    assert_eq!(plan(false, "", "").interface_mode, PLAYER_INTERFACE_ORIGINAL);
    assert_eq!(plan(true, "", "").interface_mode, PLAYER_INTERFACE_HD);
    assert_eq!(plan(false, "hd", "").interface_mode, PLAYER_INTERFACE_HD);
    assert_eq!(plan(false, "", "hd").interface_mode, PLAYER_INTERFACE_HD);
    assert_eq!(plan(true, "original", "").interface_mode, PLAYER_INTERFACE_ORIGINAL);
    // 美術延後載入：有沒有 HD 素材等載入完成再看（`InterfaceAuto`），這裡傳什麼都不影響。
    for has_hd in [false, true] {
        let deferred = plan_startup_theme(true, true, has_hd, "", "");
        assert_eq!(deferred.interface_mode, PLAYER_INTERFACE_ORIGINAL);
        assert_eq!(deferred.defer_interface, Some(ModernThemePending::InterfaceAuto));
    }
}

/// Go `TestRefreshThemeVisualsKeepsLiveBattleState`：主題有目前地圖的圖集就換圖塊，換回忠實主題就回到原版圖集；
/// 戰況、劇本與游標不動。
#[test]
fn refresh_theme_map_tiles_swaps_tiles_without_touching_the_battle() {
    let base = Arc::new(Picture::from_nrgba(48, 24, &[10, 20, 30, 255].repeat(48 * 24)));
    let modern = Arc::new(Picture::from_nrgba(48, 24, &[200, 100, 50, 255].repeat(48 * 24)));
    let mut state = battle::State::default();
    state.turn = 7;
    let live = |g: &Game| (g.st.as_ref().map(|st| st.turn), g.sc.is_some(), g.cur_x, g.cur_y);
    let mut g = Game {
        m: Some(MapData { tile_w: 24, tile_h: 24, cols: 2, ..Default::default() }),
        base_map_tileset: Some(base),
        current_map_id: 0,
        st: Some(state),
        sc: Some(battle::Scenario::default()),
        cur_x: 7,
        cur_y: 9,
        modern_story_portraits: Some(ModernStoryPortraitSet {
            map_tilesets: [(0, Some(modern))].into_iter().collect(),
            ..Default::default()
        }),
        ..Default::default()
    };
    g.refresh_theme_map_tiles();
    assert!(g.modern_map_tileset_loaded && g.tiles.len() == 2, "現代圖集沒有套用");
    assert_eq!(g.tiles[1].as_ref().unwrap().read_pixels()[..4], [200, 100, 50, 255]);
    assert_eq!(live(&g), (Some(7), true, 7, 9), "主題切換改動戰況");

    g.modern_story_portraits = None;
    g.refresh_theme_map_tiles();
    assert!(!g.modern_map_tileset_loaded && g.tiles.len() == 2, "沒有回到原版圖集");
    assert_eq!(g.tiles[0].as_ref().unwrap().read_pixels()[..4], [10, 20, 30, 255]);
    assert_eq!(live(&g), (Some(7), true, 7, 9), "切回忠實主題破壞戰況");

    // 還沒載入地圖：不做。
    let mut empty = Game::default();
    empty.refresh_theme_map_tiles();
    assert!(empty.tiles.is_empty() && !empty.modern_map_tileset_loaded);
}

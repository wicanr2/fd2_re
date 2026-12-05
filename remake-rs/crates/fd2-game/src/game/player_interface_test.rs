//! R6 開關前：F11 介面切換（Go `player_interface.go` 的 `setInterfaceMode`、`cycleInterfaceMode`）的測試。
//!
//! 開關已打開（F11 與工具列「介面」鈕走 `cycle_interface_mode`，啟動依設定決定模式，見 `main.rs` 的 `plan_startup_theme`）：
//! 成功時模式與進行中的演出一起換，任何一項失敗整個切換失敗、模式與演出都不變，第一次切到 HD 而主題包還在載入時延後。
//! 夾具是第一章合成的素材加合成的 HD 主題（事件 61 的夾具同款），需要 Noto Sans CJK（`cjk_font_available`）。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::{game as transition_game, hd_theme, spec};
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;
use crate::game::player_theme_loader::prewarm_current_terrain;
use crate::game::player_toolbar::{BUTTONS, ToolbarAction};
use crate::test_support::cjk_font_available;

fn game(theme: Option<ModernStoryPortraitSet>) -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    let (mut assets, field, state) = complete_native_map_frame_fixture();
    let ramp: Vec<u8> = (0..256 * 3).map(|n| ((n / 3) >> 2) as u8).collect();
    assets.palette_dac = ramp.clone();
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        native_map_work: vec![0; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize],
        native_map_vga: vec![0; indexedmap::NATIVE_MAP_VGA_SIZE as usize],
        native_map_dac: ramp,
        font: load_font(),
        base_map_tileset: Some(Arc::new(Picture::new_image(24, 24))),
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g.compose_native_map_frame().expect("原生穩定畫格");
    Some(g)
}

#[test]
fn an_unsupported_mode_is_rejected_without_touching_anything() {
    let Some(mut g) = game(None) else { return };
    let err = g.set_interface_mode("sideways").unwrap_err();
    assert!(err.message().contains("unsupported mode"), "{}", err.message());
    assert_eq!(g.interface_mode, "");
}

/// 切到 HD 沒有字型：整個切換失敗，模式不變。
#[test]
fn hd_without_a_font_fails_and_keeps_the_mode() {
    let Some(mut g) = game(Some(hd_theme(125))) else { return };
    g.font = None;
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let err = g.set_interface_mode(PLAYER_INTERFACE_HD).unwrap_err();
    assert!(err.message().contains("font unavailable"), "{}", err.message());
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_ORIGINAL);
}

/// 第一次切到 HD、介面素材還沒有（主題包還沒載入）：延後（回 `THEME_LOADING_ERROR`），模式不變，載入完成後補做介面切換。
#[test]
fn the_first_hd_switch_waits_for_the_theme_pack() {
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let err = g.set_interface_mode(PLAYER_INTERFACE_HD).unwrap_err();
    assert_eq!(err.message(), THEME_LOADING_ERROR);
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_ORIGINAL);
    let load = g.modern_theme_loading.as_ref().expect("沒有開始背景載入");
    assert!(load.pending_interface && !load.pending_art, "只補做介面切換，不換美術");
    // 載入中再按一次 F11：不重複啟動，只留下待補做的切換。
    g.cycle_interface_mode();
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_ORIGINAL);
    assert!(g.modern_theme_loading.is_some());
}

/// 切到 HD 與切回原版：進行中的轉場依新介面重新準備（HD 美術下 HD 幀仍在），模式、設定與系統資訊一起換。
#[test]
fn switching_the_interface_restages_the_running_presentations() {
    let Some(mut g) = game(Some(hd_theme(125))) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    // 進行中的列震動：HD 幀依 `stage_modern_hd_row_shake` 重新準備（這個夾具沒有 20×14 地圖，改用索引轉場的夾具另測）。
    let mut transition = transition_game(Some(hd_theme(125)));
    transition.font = g.font.take();
    transition.base_map_tileset = g.base_map_tileset.clone();
    transition.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let frames = transition.indexed_transition.as_ref().unwrap().hd_frames.clone();
    transition.set_interface_mode(PLAYER_INTERFACE_HD).unwrap_or_else(|err| panic!("{}", err.message()));
    assert_eq!(transition.interface_mode, PLAYER_INTERFACE_HD);
    assert!(transition.modern_hd_interface_enabled());
    let j = transition.indexed_transition.as_ref().unwrap();
    assert_eq!((j.hd_frames.len(), j.hd_theme), (41, transition.modern_theme_token()));
    assert_eq!(j.hd_frames, frames, "HD 美術下換介面改了不含介面的轉場幀");
    transition.set_interface_mode(PLAYER_INTERFACE_ORIGINAL).unwrap_or_else(|err| panic!("{}", err.message()));
    assert_eq!(transition.interface_mode, PLAYER_INTERFACE_ORIGINAL);
    assert!(!transition.modern_hd_interface_enabled());
    assert_eq!(transition.indexed_transition.as_ref().unwrap().hd_frames.len(), 41);
}

/// 切換中任何一項失敗整個失敗：進行中的轉場壞了（原生來源被改），模式都不變。
#[test]
fn a_failing_presentation_fails_the_switch_and_restores_the_mode() {
    let Some(font_game) = game(Some(hd_theme(125))) else { return };
    let mut g = transition_game(Some(hd_theme(125)));
    g.font = font_game.font;
    g.base_map_tileset = font_game.base_map_tileset;
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    g.indexed_transition.as_mut().unwrap().frame_work[0][5] ^= 1;
    let before = g.indexed_transition.as_ref().unwrap().hd_frames.clone();
    let err = g.set_interface_mode(PLAYER_INTERFACE_HD).unwrap_err();
    assert!(err.message().contains("modern HD indexed transition"), "{}", err.message());
    assert_eq!(g.interface_mode, "", "失敗的切換改了模式");
    assert_eq!(g.indexed_transition.as_ref().unwrap().hd_frames, before);
}

// ---- 開關前片：啟動決定、背景載入完成後的補做、設定保留、字級與工具列 ----

fn theme_art(set: ModernStoryPortraitSet) -> ModernThemeArt {
    ModernThemeArt { set, opening: Default::default() }
}

fn finished_loading(
    pending: (bool, bool, bool),
    startup: Option<(&str, &str)>,
    result: Result<ModernThemeArt>,
) -> ModernThemeLoad {
    ModernThemeLoad::finished_for_test(pending, startup, result)
}

/// Go `loadGame`（`main.go:11683`～`11731`）的啟動決定：一般啟動（延後載入）時 HD 介面先以原版進入、記下補做的切換；
/// 工具路徑（環境變數指定，同步載入）直接進 HD。環境變數的介面模式優先於設定。
#[test]
fn startup_plan_follows_the_go_table() {
    use ModernThemePending::{Interface, InterfaceAuto};
    let plan = |deferred, art, env: &str, configured: &str| plan_startup_theme(deferred, art, true, env, configured);
    let expect =
        |interface_mode: &str, sync_art, defer_art, defer_interface: Option<ModernThemePending>, sync_cache| {
            StartupThemePlan { interface_mode: interface_mode.into(), sync_art, defer_art, defer_interface, sync_cache }
        };
    // 一般啟動、忠實美術。
    assert_eq!(plan(true, false, "", ""), expect("original", false, false, None, false));
    assert_eq!(plan(true, false, "", "original"), expect("original", false, false, None, false));
    assert_eq!(plan(true, false, "", "hd"), expect("original", false, false, Some(Interface), false));
    // 一般啟動、設定指定現代手繪：美術延後；沒有指定介面時主題載入完成後看有沒有 HD 素材。
    assert_eq!(plan(true, true, "", ""), expect("original", false, true, Some(InterfaceAuto), false));
    assert_eq!(plan(true, true, "", "original"), expect("original", false, true, None, false));
    assert_eq!(plan(true, true, "", "hd"), expect("original", false, true, Some(Interface), false));
    // 工具路徑：同步安裝美術；沒有指定介面時有 HD 素材就是 HD。
    assert_eq!(plan(false, true, "", ""), expect("hd", true, false, None, false));
    assert_eq!(plan(false, true, "", "original"), expect("original", true, false, None, false));
    assert_eq!(plan(false, true, "", "hd"), expect("hd", true, false, None, false));
    // 工具路徑、忠實美術但指定 HD 介面：同步把主題包載進快取。
    assert_eq!(plan(false, false, "hd", ""), expect("hd", false, false, None, true));
    assert_eq!(plan(false, false, "", "hd"), expect("hd", false, false, None, true));
    assert_eq!(plan(false, false, "", ""), expect("original", false, false, None, false));
    // 環境變數優先於設定。
    assert_eq!(plan(false, false, "original", "hd"), expect("original", false, false, None, false));
    assert_eq!(plan(false, true, "hd", "original"), expect("hd", true, false, None, false));
}

/// 啟動延後載入：美術與介面兩個切換都登記在同一次背景載入上，載入期間存設定保留玩家原本選的值（Go `startupThemeSettings`）。
#[test]
fn startup_deferral_keeps_the_configured_settings_while_loading() {
    let name = "startup_deferral_keeps_the_configured_settings_while_loading";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    // 沒有要補做的切換：不起載入。
    g.defer_startup_modern_theme(false, None, "faithful", "");
    assert!(g.modern_theme_loading.is_none() && g.startup_theme_settings().is_none());
    g.defer_startup_modern_theme(
        true,
        Some(ModernThemePending::Interface),
        MODERN_HANDPAINTED_THEME_ID,
        PLAYER_INTERFACE_HD,
    );
    let load = g.modern_theme_loading.as_ref().expect("沒有開始背景載入");
    assert!(load.pending_art && load.pending_interface && !load.pending_interface_auto);
    assert_eq!(g.startup_theme_settings(), Some((MODERN_HANDPAINTED_THEME_ID, PLAYER_INTERFACE_HD)));
    // 畫面仍是原版，存設定時寫回原本的 HD 設定。
    assert!(g.modern_story_portraits.is_none() && g.interface_mode == PLAYER_INTERFACE_ORIGINAL);
    g.save_display_settings();
    let saved = load_settings();
    assert_eq!((saved.theme_id.as_str(), saved.interface_mode.as_str()), (MODERN_HANDPAINTED_THEME_ID, "hd"));
    // 玩家在載入期間已經手動換到 HD 介面時，介面以現況為準，主題仍保留。
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.save_display_settings();
    assert_eq!(load_settings().interface_mode, "hd");
    // 沒有啟動載入（一般的背景載入）：存目前的狀態。
    g.modern_theme_loading = Some(finished_loading((true, false, false), None, Err(game_err!("x"))));
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.save_display_settings();
    let saved = load_settings();
    assert_eq!((saved.theme_id.as_str(), saved.interface_mode.as_str()), ("faithful", "original"));
}

/// 啟動補做美術與介面：兩個切換分在相鄰的兩次更新（Go 避免同一幀做兩次完整的主題預備），訊息合併顯示，設定寫成 HD。
#[test]
fn art_and_interface_switch_in_adjacent_updates() {
    let name = "art_and_interface_switch_in_adjacent_updates";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.modern_theme_loading = Some(finished_loading(
        (true, true, false),
        Some((MODERN_HANDPAINTED_THEME_ID, PLAYER_INTERFACE_HD)),
        Ok(theme_art(hd_theme(125))),
    ));
    g.poll_modern_theme_load();
    assert!(g.modern_story_portraits.is_some(), "第一次更新沒有換美術：{}", g.msg);
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_ORIGINAL, "兩個切換不能在同一次更新");
    assert_eq!(g.msg, "主題：現代手繪");
    let follow = g.modern_theme_loading.as_ref().expect("沒有排下一次更新的介面切換");
    assert!(follow.pending_interface && !follow.pending_art && follow.art_message.as_deref() == Some("主題：現代手繪"));
    assert!(g.startup_theme_settings().is_none(), "補做階段不再保留啟動時的設定值");
    g.poll_modern_theme_load();
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_HD, "{}", g.msg);
    assert!(g.modern_hd_interface_enabled() && g.modern_theme_loading.is_none());
    assert_eq!(g.msg, "主題：現代手繪　介面：HD");
    let saved = load_settings();
    assert_eq!((saved.theme_id.as_str(), saved.interface_mode.as_str()), (MODERN_HANDPAINTED_THEME_ID, "hd"));
    // 沒有排程的更新不做任何事。
    g.poll_modern_theme_load();
    assert!(g.modern_theme_loading.is_none() && g.msg == "主題：現代手繪　介面：HD");
}

/// 只要介面（忠實美術加 HD 介面）：主題包放進快取、不換美術，補做介面切換；沒有 HD 素材的主題包不切。
#[test]
fn interface_only_pending_fills_the_cache_without_installing_the_art() {
    let name = "interface_only_pending_fills_the_cache_without_installing_the_art";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.modern_theme_loading = Some(finished_loading((false, true, false), None, Ok(theme_art(hd_theme(125)))));
    g.poll_modern_theme_load();
    assert!(g.modern_story_portraits.is_none(), "只要介面時不換美術");
    assert!(g.modern_theme_cache.is_some(), "主題包沒有進快取");
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_HD, "{}", g.msg);
    assert_eq!(g.msg, "介面：HD");
    assert!(g.modern_theme_loading.is_none());
    let saved = load_settings();
    assert_eq!((saved.theme_id.as_str(), saved.interface_mode.as_str()), ("faithful", "hd"));
    // 載入失敗：留在原版並顯示原因。
    let Some(mut failed) = game(None) else { return };
    failed.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    failed.modern_theme_loading = Some(finished_loading((false, true, false), None, Err(game_err!("pack missing"))));
    failed.poll_modern_theme_load();
    assert_eq!(failed.interface_mode, PLAYER_INTERFACE_ORIGINAL);
    assert!(failed.msg.starts_with("現代主題不可用：") && failed.msg.contains("pack missing"), "{}", failed.msg);
}

/// 沒有 HD 素材的主題包（沒有 HD 頭像、也沒有 HD 開場）：背景載入完成後照常安裝，沒有指定介面時維持原版；F2 換回忠實
/// 美術時舊主題連同空的開場進快取，再換回現代時從快取安裝（Go `applyTheme`、`modernThemeCache`）。
/// Rust 之前連載入都失敗，換回忠實美術時也只在有 HD 開場才重新準備進行中的演出。
#[test]
fn a_theme_without_hd_assets_installs_and_toggles() {
    let name = "a_theme_without_hd_assets_installs_and_toggles";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let set = ModernStoryPortraitSet::default();
    assert!(!set.has_hd);
    g.modern_theme_loading = Some(finished_loading((true, false, true), None, Ok(theme_art(set))));
    g.poll_modern_theme_load();
    assert!(g.modern_story_portraits.is_some(), "沒有裝上主題：{}", g.msg);
    assert!(g.modern_opening.is_none());
    assert_eq!(g.interface_mode, PLAYER_INTERFACE_ORIGINAL, "沒有 HD 素材不該補做 HD 介面切換：{}", g.msg);
    assert!(g.modern_theme_loading.is_none(), "沒有 HD 素材不該排介面切換");
    assert_eq!(g.msg, "主題：現代手繪");
    // F2 換回忠實美術：舊主題進快取，沒有開場。
    g.cycle_theme_art();
    assert!(g.modern_story_portraits.is_none(), "沒有換回忠實美術：{}", g.msg);
    assert!(g.modern_theme_cache.as_ref().is_some_and(|art| art.opening.is_none()), "舊主題沒有進快取");
    assert_eq!(g.msg, "主題：忠實原版");
    // 再換回現代：從快取安裝，不重新載入。
    g.cycle_theme_art();
    assert!(g.modern_story_portraits.is_some() && g.modern_theme_cache.is_none(), "{}", g.msg);
    assert!(g.modern_theme_loading.is_none() && g.modern_opening.is_none());
}

/// Go `applyTheme` 結尾的 `refreshThemeVisuals` 與 `loadGame` 先設主題再 `loadMap`：背景載入完成後安裝、F2 來回切換與
/// 啟動時同步安裝，目前地圖的圖塊都跟著主題的地圖圖集換（Rust 啟動時在戰役載入之後才安裝主題，所以安裝後補切）。
#[test]
fn theme_switches_and_startup_install_retile_the_current_map() {
    let name = "theme_switches_and_startup_install_retile_the_current_map";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let modern = Arc::new(Picture::from_nrgba(48, 24, &[200, 100, 50, 255].repeat(48 * 24)));
    let themed = |g: &Game| ModernStoryPortraitSet {
        map_tilesets: [(g.current_map_id, Some(modern.clone()))].into_iter().collect(),
        ..Default::default()
    };
    let tiles = |g: &Game| (g.modern_map_tileset_loaded, g.tiles.len());
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.tiles = map_tiles(g.base_map_tileset.as_ref().unwrap(), g.m.as_ref().unwrap());
    assert_eq!(tiles(&g), (false, 1));
    let set = themed(&g);
    g.modern_theme_loading = Some(finished_loading((true, false, true), None, Ok(theme_art(set))));
    g.poll_modern_theme_load();
    assert!(g.modern_story_portraits.is_some(), "沒有裝上主題：{}", g.msg);
    assert_eq!(tiles(&g), (true, 2), "背景載入完成後沒有換圖塊");
    assert_eq!(g.tiles[0].as_ref().unwrap().read_pixels()[..4], [200, 100, 50, 255]);
    g.cycle_theme_art();
    assert!(g.modern_story_portraits.is_none(), "{}", g.msg);
    assert_eq!(tiles(&g), (false, 1), "換回忠實美術沒有換回原版圖塊");
    g.cycle_theme_art();
    assert!(g.modern_story_portraits.is_some(), "{}", g.msg);
    assert_eq!(tiles(&g), (true, 2), "從快取裝回現代主題沒有換圖塊");

    let Some(mut startup) = game(None) else { return };
    let set = themed(&startup);
    startup.install_startup_modern_theme(theme_art(set)).unwrap();
    assert_eq!(tiles(&startup), (true, 2), "啟動時安裝主題沒有換圖塊");
}

/// 一張 HD 地形（單一畫格、全不透明）的主題包與對應的原生圖庫：地形圖按需解碼，解碼前 `ready` 為假。
fn terrain_theme(map_id: u8, break_file: bool) -> (ModernThemeArt, Arc<fdicon::Bank>, std::path::PathBuf) {
    let root = crate::test_support::temp_dir("theme-warm-terrain");
    let side = 144usize;
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, side as u32, side as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&[30, 40, 50, 255].repeat(side * side)).unwrap();
    let sha = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&bytes));
    std::fs::write(root.join("t.png"), &bytes).unwrap();
    let catalog = root.join("catalog.json");
    let asset = serde_json::json!({
        "role":"native_terrain_hd_set", "map_id":map_id, "status":"runtime_ready",
        "consumer_contract":"fdshap_native_hd_sparse_v1", "alpha_contract":"native_mask_nearest_6",
        "cycle_policy":"native_selector", "width":side, "height":side, "frame_count":1, "frame_ids":[0],
        "files":["t.png"], "frame_sha256":[sha], "semantics":["both"]
    });
    std::fs::write(
        &catalog,
        serde_json::json!({"schema_version":1,"theme_id":MODERN_HANDPAINTED_THEME_ID,"assets":[asset]}).to_string(),
    )
    .unwrap();
    let terrain = crate::game::modern_hd_terrain::ModernTerrainArt::load(&catalog, &root).unwrap();
    if break_file {
        std::fs::write(root.join("t.png"), b"changed").unwrap();
    }
    let cells = 24 * 24;
    let sprite = fdicon::Sprite { pixels: vec![42; cells], mask: vec![1; cells], remap_mask: vec![0; cells] };
    let bank = Arc::new(fdicon::Bank { sprites: vec![sprite; 2] });
    let set = ModernStoryPortraitSet { terrain_hd: Some(terrain), ..Default::default() };
    (theme_art(set), bank, root)
}

/// Go `warmModernThemeTerrain`：背景載入完成時目前這張地圖的地形還沒解碼，先在背景解完才切換（切換那一幀不必等）；
/// 解碼卡住時連續更新都只等待、不切換也不失敗，解完才補做切換。
#[test]
fn the_switch_waits_for_the_current_maps_terrain_to_decode() {
    let name = "the_switch_waits_for_the_current_maps_terrain_to_decode";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let (art, bank, _root) = terrain_theme(0, false);
    let terrain = art.set.terrain_hd.clone().unwrap();
    let assets = g.native_map_assets.as_mut().unwrap();
    (assets.map_index, assets.terrain) = (0, Some(bank.clone()));
    assert!(!terrain.ready(0, &bank), "還沒解碼就該是未就緒");
    g.modern_theme_loading = Some(finished_loading((true, false, false), None, Ok(art)));
    // 解碼被卡住：再多次更新也只等待。
    let hold = terrain.lock_for_test();
    for _ in 0..5 {
        g.poll_modern_theme_load();
        assert!(g.modern_story_portraits.is_none(), "地形還沒解完就切換了：{}", g.msg);
        assert!(g.modern_theme_loading.is_some() && g.modern_theme_cache.is_none());
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    drop(hold);
    let started = std::time::Instant::now();
    while g.modern_theme_loading.is_some() {
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "地形一直沒有解完");
        g.poll_modern_theme_load();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(g.modern_story_portraits.is_some(), "解完沒有切換：{}", g.msg);
    assert!(terrain.ready(0, &bank), "切換時地形應已解好");
}

/// 地形已經就緒或目前地圖沒有 HD 地形：不等待，同一次更新就切換。
#[test]
fn a_ready_or_unlisted_terrain_does_not_delay_the_switch() {
    let name = "a_ready_or_unlisted_terrain_does_not_delay_the_switch";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    // 目前地圖沒有登錄 HD 地形。
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let (art, bank, _root) = terrain_theme(5, false);
    let assets = g.native_map_assets.as_mut().unwrap();
    (assets.map_index, assets.terrain) = (0, Some(bank));
    g.modern_theme_loading = Some(finished_loading((true, false, false), None, Ok(art)));
    g.poll_modern_theme_load();
    assert!(g.modern_story_portraits.is_some() && g.modern_theme_loading.is_none(), "{}", g.msg);
    // 已經解碼過。
    let Some(mut ready) = game(None) else { return };
    ready.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let (art, bank, _root) = terrain_theme(0, false);
    let assets = ready.native_map_assets.as_mut().unwrap();
    (assets.map_index, assets.terrain) = (0, Some(bank.clone()));
    art.set.terrain_hd.as_ref().unwrap().map(0, &bank).unwrap().expect("解碼");
    ready.modern_theme_loading = Some(finished_loading((true, false, false), None, Ok(art)));
    ready.poll_modern_theme_load();
    assert!(ready.modern_story_portraits.is_some() && ready.modern_theme_loading.is_none(), "{}", ready.msg);
    // 沒有原生地形圖庫（無從核對遮罩）：不暖機。
    let Some(mut bare) = game(None) else { return };
    bare.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let (art, _bank, _root) = terrain_theme(0, false);
    bare.native_map_assets.as_mut().unwrap().terrain = None;
    bare.modern_theme_loading = Some(finished_loading((true, false, false), None, Ok(art)));
    bare.poll_modern_theme_load();
    assert!(bare.modern_story_portraits.is_some() && bare.modern_theme_loading.is_none(), "{}", bare.msg);
}

/// 背景解碼的錯誤留給切換時的正式路徑回報：暖機執行緒吞掉錯誤、不卡住切換（Go `_, _ = set.terrainHDMap(mapID)`）；
/// 載入執行緒的預先解碼也一樣，不讓整個載入失敗。
#[test]
fn terrain_warming_errors_are_left_to_the_formal_path() {
    let name = "terrain_warming_errors_are_left_to_the_formal_path";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(None) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let (art, bank, _root) = terrain_theme(0, true);
    let terrain = art.set.terrain_hd.clone().unwrap();
    let assets = g.native_map_assets.as_mut().unwrap();
    (assets.map_index, assets.terrain) = (0, Some(bank.clone()));
    g.modern_theme_loading = Some(finished_loading((true, false, false), None, Ok(art)));
    let started = std::time::Instant::now();
    while g.modern_theme_loading.is_some() {
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "暖機失敗後切換被卡住");
        g.poll_modern_theme_load();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(g.modern_story_portraits.is_some(), "暖機失敗不該擋住切換：{}", g.msg);
    assert!(!terrain.ready(0, &bank), "檔案壞了，地形不會變成就緒；正式路徑在用到時回報");
    assert!(terrain.map(0, &bank).is_err(), "正式路徑要回報錯誤");
    // 載入執行緒的預先解碼：錯誤被吞掉，不 panic、不改變結果。
    let (art, bank, _root) = terrain_theme(0, true);
    prewarm_current_terrain(&art, Some(&(0, bank.clone())));
    assert!(!art.set.terrain_hd.as_ref().unwrap().ready(0, &bank));
    let (art, bank, _root) = terrain_theme(0, false);
    prewarm_current_terrain(&art, Some(&(0, bank.clone())));
    assert!(art.set.terrain_hd.as_ref().unwrap().ready(0, &bank), "預先解碼要把目前地圖解好");
    prewarm_current_terrain(&art, None);
}

/// 設定沒有指定介面（`InterfaceAuto`）：主題包有 HD 素材才切到 HD 介面。
#[test]
fn auto_interface_waits_for_hd_content() {
    let name = "auto_interface_waits_for_hd_content";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut with_hd) = game(None) else { return };
    with_hd.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    with_hd.modern_theme_loading = Some(finished_loading((false, false, true), None, Ok(theme_art(hd_theme(125)))));
    with_hd.poll_modern_theme_load();
    assert_eq!(with_hd.interface_mode, PLAYER_INTERFACE_HD, "{}", with_hd.msg);
    let Some(mut without) = game(None) else { return };
    without.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let no_hd = ModernStoryPortraitSet::default();
    assert!(!no_hd.has_hd);
    without.modern_theme_loading = Some(finished_loading((false, false, true), None, Ok(theme_art(no_hd))));
    without.poll_modern_theme_load();
    assert_eq!(without.interface_mode, PLAYER_INTERFACE_ORIGINAL, "沒有 HD 素材卻切了介面");
    assert!(without.modern_theme_cache.is_some());
}

/// F11 與工具列「介面」鈕走同一個 `cycle_interface_mode`：原版與 HD 互換、存設定，工具列標籤與選取狀態看 `modern_hd_interface_enabled()`。
#[test]
fn toolbar_interface_button_cycles_the_mode_and_follows_the_label() {
    let name = "toolbar_interface_button_cycles_the_mode_and_follows_the_label";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(Some(hd_theme(125))) else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let interface_label = |g: &Game| g.toolbar_labels()[2].clone();
    assert_eq!(interface_label(&g), "介面 原版");
    let original_key = g.toolbar_render_key();
    g.activate_toolbar(ToolbarAction::Interface);
    assert_eq!((g.interface_mode.as_str(), g.msg.as_str()), (PLAYER_INTERFACE_HD, "介面：HD"));
    assert_eq!(interface_label(&g), "介面 HD");
    assert!(g.toolbar_render_key() != original_key, "工具列的繪製鍵沒有跟著介面變");
    assert_eq!(load_settings().interface_mode, "hd");
    g.activate_toolbar(ToolbarAction::Interface);
    assert_eq!((g.interface_mode.as_str(), g.msg.as_str()), (PLAYER_INTERFACE_ORIGINAL, "介面：原版"));
    assert_eq!(load_settings().interface_mode, "original");
    assert_eq!(g.toolbar_render_key(), original_key);
    // 沒有指定模式（舊夾具）：看主題有沒有 HD 素材（Go `modernHDInterfaceEnabled` 的預設分支）。
    g.interface_mode = String::new();
    assert_eq!(interface_label(&g), "介面 HD");
    g.modern_story_portraits = None;
    assert_eq!(interface_label(&g), "介面 原版");
    // 工具列選取：介面鈕在 HD 介面時亮起，與美術鈕各自獨立。
    let Some(font) = load_font() else { return };
    g.font = Some(font);
    let selected_of = |g: &mut Game, action: fn(&ToolbarAction) -> bool| {
        let mut surface = Picture::new_image(LOGICAL_W * 3, 72);
        g.draw_toolbar(&mut surface);
        let &(left, right, _) = BUTTONS.iter().find(|(_, _, a)| action(a)).unwrap();
        let at = ((12 * surface.width + left * 3 + 2) * 4) as usize;
        let pixel = &surface.read_pixels()[at..at + 3];
        assert!(right > left);
        pixel == [57, 77, 108]
    };
    let is_interface = |a: &ToolbarAction| matches!(a, ToolbarAction::Interface);
    let is_hd_art = |a: &ToolbarAction| matches!(a, ToolbarAction::Art(true));
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    assert!(selected_of(&mut g, is_interface) && !selected_of(&mut g, is_hd_art), "只開 HD 介面");
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.modern_story_portraits = Some(hd_theme(125));
    assert!(!selected_of(&mut g, is_interface) && selected_of(&mut g, is_hd_art), "只開 HD 美術");
}

/// 字級切換在 HD 介面開著時以新字級重新準備整個介面（Go `cycleFontScale` 走 `setInterfaceMode`）：成功時存設定，
/// 任何一項失敗就還原字級並顯示失敗訊息。
#[test]
fn font_scale_cycle_restages_the_hd_interface_and_restores_on_failure() {
    let name = "font_scale_cycle_restages_the_hd_interface_and_restores_on_failure";
    let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
    let Some(mut g) = game(Some(hd_theme(125))) else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.apply_font_scale(1.0);
    g.cycle_font_scale();
    let next = g.font_scale;
    assert!(next != 1.0, "字級沒有換");
    assert_eq!(g.msg, format!("字級：{:.0}%", next * 100.0));
    assert_eq!(load_settings().font_scale, next);
    // 失敗：進行中的轉場壞了，切換失敗，字級回到原值、設定不變。
    let Some(font_game) = game(Some(hd_theme(125))) else { return };
    let mut broken = transition_game(Some(hd_theme(125)));
    broken.font = font_game.font;
    broken.base_map_tileset = font_game.base_map_tileset;
    broken.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    broken.interface_mode = PLAYER_INTERFACE_HD.into();
    broken.apply_font_scale(1.0);
    broken.indexed_transition.as_mut().unwrap().frame_work[0][5] ^= 1;
    broken.cycle_font_scale();
    assert_eq!(broken.font_scale, 1.0, "失敗後字級沒有還原");
    assert!(
        broken.msg.starts_with("字級切換失敗：") && broken.msg.contains("modern HD indexed transition"),
        "{}",
        broken.msg
    );
    assert_eq!(load_settings().font_scale, next, "失敗時改了設定");
    // 原版介面只換字級，不重新準備。
    let Some(mut original) = game(None) else { return };
    original.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    original.apply_font_scale(1.0);
    original.cycle_font_scale();
    assert!(original.font_scale != 1.0 && original.msg.starts_with("字級："));
}

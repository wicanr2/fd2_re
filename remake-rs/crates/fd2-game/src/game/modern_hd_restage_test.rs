//! R6 開關前：換主題與換介面時進行中的演出重新準備（Go `player_shortcuts.go` 的 `applyTheme` 階段式準備）的共用測具。
//!
//! 各演出的切換測試放在各自的測試檔（用它們的夾具）：F2 開、換主題、F2 關、F11 開與關，下一次繪製畫新主題的 HD 幀。

use super::*;

/// 重現 `install_modern_theme_art` 與 `cycle_theme_art_inner` 的暫時安裝（不含素材載入、頭像、對白與面板）：暫時裝上目標主題與
/// 新序號，準備所有進行中的工作，全部成功才發布，失敗還原。沒有主題（`None`）是關 F2。
pub(crate) fn apply_theme(g: &mut Game, set: Option<ModernStoryPortraitSet>) -> Result<()> {
    let previous = (g.modern_story_portraits.take(), g.modern_theme_epoch);
    g.modern_theme_epoch += 1;
    g.modern_story_portraits = set;
    match g.stage_modern_hd_jobs() {
        Ok(publish) => {
            publish(g);
            Ok(())
        }
        Err(err) => {
            (g.modern_story_portraits, g.modern_theme_epoch) = previous;
            Err(err)
        }
    }
}

/// 重現 `set_interface_mode` 對進行中的演出的部分：暫時裝上介面模式，準備所有進行中的工作，成功才發布，失敗還原。
pub(crate) fn apply_interface(g: &mut Game, mode: &str) -> Result<()> {
    let previous = std::mem::replace(&mut g.interface_mode, mode.to_string());
    match g.stage_modern_hd_jobs() {
        Ok(publish) => {
            publish(g);
            Ok(())
        }
        Err(err) => {
            g.interface_mode = previous;
            Err(err)
        }
    }
}

/// 兩張 HD 世界幀逐欄位相同（錯了指出是哪一個欄位）。`terrain_seed` 不比：重新準備的世界以快照的（合成之後的）暫存緩衝為種子
/// （Go `prepareModernHDCommandSteadyStage` 同），演出開始時沿用的合成當下世界以合成前的暫存緩衝為種子，海報以外不讀它
/// （PORTING.md KNOWN_DIFFERENCES `restage-terrain-seed`）。
pub(crate) fn assert_same_frame(a: &ModernHDMapFrame, b: &ModernHDMapFrame, what: &str) {
    macro_rules! fields {
        ($($name:ident),*) => {
            $(assert!(a.$name == b.$name, "{what}：欄位 {} 不同", stringify!($name));)*
        };
    }
    fields!(
        background,
        ui,
        range,
        units,
        foreground,
        terrain_view_base,
        poster_base,
        terrain,
        overlays,
        viewport,
        overlays_above_ui,
        hud,
        palette_add6,
        hud_unit,
        hud_panel,
        stage_art
    );
}

/// 沒有進行中的工作時，準備與發布什麼都不改。
#[test]
fn staging_without_jobs_changes_nothing() {
    let mut g = Game::default();
    apply_theme(&mut g, Some(ModernStoryPortraitSet::default())).unwrap();
    assert!(g.modern_story_portraits.is_some());
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_theme(&mut g, None).unwrap();
    assert!(g.modern_story_portraits.is_none() && g.interface_mode == PLAYER_INTERFACE_HD);
}

/// 非 HD 繪圖路徑的穩定合成（`modern_hd_map_composing` 為假，例如第 20 章鏡頭平移每格呼叫的 `compose_native_map_frame`）：
/// HD 美術開著時 Go 不準備 HD 世界（只在 `modernHDMapComposing` 時準備，`main.go:12727`），凍結（演出建立）時才用
/// 快照重新準備。量三種合成的時間，並確認這種合成留下的快照不帶準備好的世界、凍結時才準備。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_compose_outside_the_hd_path_does_not_prepare_the_world() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    const RUNS: u32 = 10;
    let time = |g: &mut Game, composing: bool| {
        g.modern_hd_map_composing = composing;
        g.compose_native_map_frame().expect("compose");
        let started = std::time::Instant::now();
        for _ in 0..RUNS {
            g.compose_native_map_frame().expect("compose");
        }
        g.modern_hd_map_composing = false;
        started.elapsed() / RUNS
    };
    let native = time(&mut g, false);
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    let outside = time(&mut g, false);
    let steady_outside = g.native_map_hd_steady.clone().expect("穩定合成的快照");
    let inside = time(&mut g, true);
    let vga = g.native_map_vga.clone();
    let started = std::time::Instant::now();
    let world = g.steady_world_from(&steady_outside, &vga);
    let restage = started.elapsed();
    eprintln!(
        "穩定合成一次：原版 {native:?}；HD 美術開著但不在 HD 繪圖路徑 {outside:?}；HD 繪圖路徑（準備世界）{inside:?}；\
         凍結時用非 HD 路徑的快照重新準備一張世界 {restage:?}"
    );
    assert!(
        steady_outside.frame.is_err() && steady_outside.theme == 0,
        "非 HD 繪圖路徑的合成不該準備 HD 世界（Go 只在 modernHDMapComposing 時準備）"
    );
    assert!(world.is_ok(), "凍結時應能用快照重新準備世界：{:?}", world.err().map(|e| e.message().to_string()));
}

/// 原版模式每次穩定合成多做的事（來源快照：凍結的輸入、暫存緩衝、VGA、DAC 的複本）的成本，與一次穩定合成比較。第一章 map0 的真實
/// 素材（原版 FLAME2 與分離素材包）。只量時間，不下結論；數字記在 PORTING.md。
#[test]
#[ignore = "量測用，由 tools/rust_r6_facility.sh 執行"]
fn real_art_steady_source_capture_cost() {
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    g.compose_native_map_frame().expect("compose");
    const RUNS: u32 = 200;
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        g.compose_native_map_frame().expect("compose");
    }
    let compose = started.elapsed() / RUNS;
    let runtime = NativeMapFrameRuntime { hud: g.native_map_hud_input().0, chapter_aux_phase: 0 };
    let assets = g.native_map_assets.as_ref().unwrap();
    let st = g.st.as_ref().unwrap();
    let input = build_native_map_frame_input(Some(assets), g.m.as_ref(), Some(st), runtime).unwrap();
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box(freeze_compound_map_input(assets.map_index, &input).unwrap());
    }
    let capture = started.elapsed() / RUNS;
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box((g.native_map_work.clone(), g.native_map_vga.clone(), g.native_map_dac.clone()));
    }
    let copies = started.elapsed() / RUNS;
    eprintln!("穩定合成一次 {compose:?}；其中來源快照的凍結輸入 {capture:?}、暫存緩衝與 VGA 與 DAC 複本 {copies:?}");
}

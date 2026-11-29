//! R6 開關前：F11 介面切換（Go `player_interface.go` 的 `setInterfaceMode`、`cycleInterfaceMode`）的測試。
//!
//! 開關仍固定原版（`main.rs` 的 `interface_mode`、工具列「介面」鈕）；這裡直接呼叫切換函式，證明打開開關後它能正確運作：
//! 成功時模式與進行中的演出一起換，任何一項失敗整個切換失敗、模式與演出都不變，第一次切到 HD 而主題包還在載入時延後。
//! 夾具是第一章合成的素材加合成的 HD 主題（事件 61 的夾具同款），需要 Noto Sans CJK（`cjk_font_available`）。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::{game as transition_game, hd_theme, spec};
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;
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

/// 切換中任何一項失敗整個失敗：進行中的轉場壞了（原生來源被改），模式與 HD 標題選單都不變。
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
    assert!(g.hd_title_menu.is_none());
    assert_eq!(g.indexed_transition.as_ref().unwrap().hd_frames, before);
}

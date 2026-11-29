//! #330 第三片：教會各畫面的 HD 場景（F2，`modernStoryPortraits`）。
//!
//! Go：`drawNativeChurchMenu` 等各畫面經 `drawModernHDFacilityFrame(screen, compose, true)`（`native_church_ui.go:237`），
//! F2 帶配對場景（14）與神官頭像（131）時以 HD 場景呈現，遮罩取原生寫入（`drawModernHDStableFacilityScene`）。
//! Go 的對應測試走 GPU（`TestModernHDChurchRawServiceSourceGPU`），這裡以 CPU 驗證接線：
//!
//! - 原版模式：與原版畫格逐像素相同，不留 HD 場景或頭像。
//! - F2：每個走 `drawModernHDFacilityFrame` 的模式都用 HD 場景，前景遮罩與標記通道一致，神官頭像換成 HD。
//! - 不走 HD 場景的模式（`status_view`、`status_commands`）與缺場景的舊圖包照原版。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`），缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

fn opaque_cells(screen: &Picture) -> Vec<bool> {
    (0..64000).map(|i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] == 255).collect()
}

/// 只依畫格的標記通道：與 `draw_modern_hd_stable_facility_scene` 同一套（兩種填色重播、相同才是前景）。
fn marker_mask(game: &mut Game) -> Vec<bool> {
    let source = game.modern_stable_facility_source().expect("教會場景來源");
    let mut compose = |g: &mut Game| g.compose_church_panel().map_or_else(|_| (Vec::new(), false), |f| (f, true));
    let (a, ok_a) = game.compose_modern_facility_marker(&source, 0, &mut compose);
    let (b, ok_b) = game.compose_modern_facility_marker(&source, 255, &mut compose);
    assert!(ok_a && ok_b);
    a.iter().zip(&b).map(|(a, b)| a == b).collect()
}

#[test]
fn original_mode_church_modes_draw_the_native_frame() {
    for mode in ["menu", "revive_empty"] {
        let Some(mut game) = church_menu_game(None) else { return };
        game.church_mode = mode.into();
        let frame = game.compose_church_panel().expect("教會畫格");
        let mut screen = Picture::new_image(640, 400);
        game.draw_native_church_service(&mut screen);
        let mut want = Picture::new_image(640, 400);
        game.present_native_class_frame(&mut want, &frame);
        assert_eq!(screen, want, "{mode}");
        assert!(game.modern_hd_scene.is_none() && game.modern_hd_panel_portraits.is_empty(), "{mode}");
        assert!(game.window_layers().is_empty(), "{mode}");
    }
}

#[test]
fn f2_church_modes_use_the_scene_and_the_hd_priest() {
    for mode in ["menu", "revive_empty"] {
        let set = paired_scene_set();
        let Some(mut game) = church_menu_game(Some(set.clone())) else { return };
        game.church_mode = mode.into();
        let frame = game.compose_church_panel().expect("教會畫格");
        let mask = marker_mask(&mut game);
        let mut screen = Picture::new_image(640, 400);
        game.draw_native_church_service(&mut screen);

        let overlay = game.modern_hd_scene.as_ref().unwrap_or_else(|| panic!("{mode}：沒有場景"));
        assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), &set.facility_scenes[&14]), "{mode}");
        assert_eq!((overlay.source, overlay.dest, overlay.white_delta), (rect(0, 0, 1920, 1200), Point::default(), 0));
        assert!(overlay.success.is_none() && overlay.cursor.is_none() && overlay.departure.is_none());
        assert_eq!(opaque_cells(&screen), mask, "{mode}：前景遮罩");
        assert!(mask.iter().any(|&m| m) && mask.iter().any(|&m| !m), "{mode}：遮罩不是全有或全無");
        let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
        for (i, &opaque) in mask.iter().enumerate() {
            if opaque {
                let c = palette[usize::from(frame[i])];
                let at = ((i / 320 * 2) * 640 + (i % 320) * 2) * 4;
                assert_eq!(screen.pix[at..at + 4], [c.r, c.g, c.b, 255], "{mode} cell {i}");
            }
        }
        // 神官頭像：原生畫格裡的 80×80 頭像換成 HD 頭像（疊在畫格上）。
        let offset = campaign::native_facility_portrait_offset(131);
        let (x, y) = (offset % 320, offset / 320);
        assert_eq!(game.modern_hd_panel_portraits.len(), 1, "{mode}");
        assert_eq!(game.modern_hd_panel_portraits[0].rect, rect(x * 2, y * 2, (x + 80) * 2, (y + 80) * 2));
        let layers = game.window_layers();
        assert_eq!(layers.len(), 2, "{mode}");
        assert_eq!(layers[0].band, WindowLayerBand::BelowGame);
        assert!(Arc::ptr_eq(&layers[0].image, &set.facility_scenes[&14].image));
        assert_eq!(layers[1].band, WindowLayerBand::AboveGame);
    }
}

#[test]
fn modes_without_a_scene_or_without_hd_assets_stay_native() {
    // 缺場景的舊圖包：照原版。
    let mut set = paired_scene_set();
    set.facility_scenes.remove(&14);
    let Some(mut game) = church_menu_game(Some(set)) else { return };
    let frame = game.compose_church_panel().unwrap();
    let mut screen = Picture::new_image(640, 400);
    game.draw_native_church_service(&mut screen);
    let mut want = Picture::new_image(640, 400);
    game.present_native_class_frame(&mut want, &frame);
    assert_eq!(screen, want);
    assert!(game.modern_hd_scene.is_none());

    // 有轉場工作時（Go 的 `modernStableFacilitySource` 擋掉）：照原版。
    let Some(mut game) = church_menu_game(Some(paired_scene_set())) else { return };
    game.native_class_ui_job = Some(NativeClassUIJob::default());
    let mut screen = Picture::new_image(640, 400);
    game.draw_native_church_service(&mut screen);
    assert!(game.modern_hd_scene.is_none() && game.modern_hd_panel_portraits.is_empty());

    // 狀態檢視（`drawNativeChurchStatus`）不經 HD 場景：只在沒有 HD 場景時畫原生畫格。
    let Some(mut game) = church_menu_game(Some(paired_scene_set())) else { return };
    game.church_mode = "status_view".into();
    game.church_status_panel = vec![0; 64000];
    let mut screen = Picture::new_image(640, 400);
    game.draw_native_church_service(&mut screen);
    assert!(game.modern_hd_scene.is_none(), "status_view 不畫 HD 場景");
}

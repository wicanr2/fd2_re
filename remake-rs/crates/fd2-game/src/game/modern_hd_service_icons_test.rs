//! 對應 Go `modern_hd_service_icons_test.go` 中不需要 Ebiten GPU 與正式 HD 圖包的部分。
//!
//! 已移植（以合成的 144×120 圖示代替正式圖包）：`appendModernHDServiceIcons` 的來源綁定（四個選項、被選項的相位格、
//! 畫格原生像素逐格核對）、服務選單的來源（商店、酒店、教會）。
//! Rust 新增：圖層的位置（`origin×2`、48×40）、`clip` 裁切、順序（金幣、文字、圖示）、清冊宣告了圖示卻沒有載入器時的失敗即關閉。
//!
//! 未移植：`loadModernHDServiceIcon`、`validateModernHDServiceIconGroup`（主題清冊載入器，blocked）、GPU 繪製與截圖收據。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn icon_for(index: i64, cell: &fdother::RawCell, shade: u8) -> Arc<ModernHDServiceIcon> {
    let picture = flat_picture(144, 120, [shade, 40, 90]);
    Arc::new(ModernHDServiceIcon {
        native: modern_ui_raw_description(index, cell),
        digest: sha256_bytes(&picture.pix),
        picture,
    })
}

/// 商店款式 1 的服務選單畫格，與一份對得上它每一格的 40 張圖示（五個資源各八張）。
fn menu_case() -> Option<(Game, Vec<u8>)> {
    if !cjk_font_available() {
        return None;
    }
    let mut game = shop_game(1, Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }), "menu")?;
    game.font = Some(load_font().unwrap());
    let frame = game.compose_native_shop_service_frame()?;
    let source = game.modern_service_menu_source()?;
    let set = game.modern_story_portraits.as_mut().unwrap();
    for resource in [12, 13, 14, 29, 63] {
        for index in 3..=10i64 {
            let cell = &source.cells[((index - 3) / 2) as usize][((index - 3) % 2) as usize];
            set.ui_service_icons.insert([resource, index], icon_for(index, cell, index as u8 * 20));
        }
    }
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    Some((game, frame))
}

#[test]
fn menu_source_binds_each_option_and_the_selected_phase() {
    let Some((mut game, frame)) = menu_case() else { return };
    game.native_shop_service_sel = 2;
    game.native_shop_ui_pulse = 3;
    let frame2 = game.compose_native_shop_service_frame().unwrap();
    game.append_modern_hd_service_icons(&frame2);
    let icons = game.modern_hd_text.as_ref().unwrap().service_icons.clone();
    assert_eq!(icons.len(), 4);
    for (option, p) in icons.iter().enumerate() {
        assert_eq!(p.origin, Point { x: 201 + 26 * option as i64, y: 169 });
        assert!(rect_empty(&p.clip));
        // 被選的選項（2）用相位格 `phase/2 = 1`，其餘用 0 格；圖示索引 = 3 + 2×選項 + 相位。
        let index = 3 + 2 * option as i64 + i64::from(option == 2);
        assert_eq!(p.icon.native.index, index, "option {option}");
    }
    // 沒有選取項時（原選 0）：全部是 0 格。
    game.native_shop_service_sel = 0;
    game.native_shop_ui_pulse = 0;
    let frame0 = game.compose_native_shop_service_frame().unwrap();
    game.append_modern_hd_service_icons(&frame0);
    let icons = game.modern_hd_text.as_ref().unwrap().service_icons.clone();
    assert_eq!(icons.iter().map(|p| p.icon.native.index).collect::<Vec<_>>(), [3, 5, 7, 9]);
    // 畫格的原生像素被蓋掉（任何一格不同）：整批不放；`serviceIcons` 先清空。
    let mut covered = frame0.clone();
    covered[169 * 320 + 201] ^= 1;
    game.append_modern_hd_service_icons(&covered);
    assert!(game.modern_hd_text.as_ref().unwrap().service_icons.is_empty());
    // 沒有 HD 文字層：什麼都不做。
    game.modern_hd_text = None;
    game.append_modern_hd_service_icons(&frame);
    assert!(game.modern_hd_text.is_none());
}

#[test]
fn icons_fail_closed_on_wrong_sources() {
    let Some((mut game, frame)) = menu_case() else { return };
    // 少一張圖示（不是 40 張）、圖示的原生描述對不上、圖片摘要不符、調色盤 74 號不是服務選單的藍：都不放。
    let full = game.modern_story_portraits.clone().unwrap();
    for fault in ["count", "native", "digest", "palette", "job", "mode"] {
        game.modern_story_portraits = Some(full.clone());
        let set = game.modern_story_portraits.as_mut().unwrap();
        match fault {
            "count" => {
                set.ui_service_icons.remove(&[63, 10]);
            }
            "native" => {
                let mut bad = (**set.ui_service_icons.get(&[12, 3]).unwrap()).clone();
                bad.native.pixels_sha256 = "x".into();
                set.ui_service_icons.insert([12, 3], Arc::new(bad));
            }
            "digest" => {
                let mut bad = (**set.ui_service_icons.get(&[12, 3]).unwrap()).clone();
                bad.digest[0] ^= 1;
                set.ui_service_icons.insert([12, 3], Arc::new(bad));
            }
            "palette" => game.native_class_ui.as_mut().unwrap().palette[74].r ^= 1,
            "job" => game.native_shop_ui_job = Some(NativeClassUIJob::default()),
            "mode" => game.native_shop_mode = "purchase".into(),
            _ => {}
        }
        game.append_modern_hd_service_icons(&frame);
        assert!(game.modern_hd_text.as_ref().unwrap().service_icons.is_empty(), "{fault}");
        game.native_class_ui.as_mut().unwrap().palette[74].r = 40;
        game.native_shop_ui_job = None;
        game.native_shop_mode = "menu".into();
    }
    game.modern_story_portraits = Some(full);
    game.append_modern_hd_service_icons(&frame);
    assert_eq!(game.modern_hd_text.as_ref().unwrap().service_icons.len(), 4, "還原後應成立");
}

#[test]
fn icon_layers_follow_go_geometry_and_the_layer_order() {
    let Some((mut game, frame)) = menu_case() else { return };
    game.append_modern_hd_service_icons(&frame);
    let layers = game.window_layers();
    // 沒有文字列、沒有金幣：只有四張圖示，各 48×40，左上角 = origin × 2。
    assert_eq!(layers.len(), 4);
    for (option, layer) in layers.iter().enumerate() {
        let x = (201 + 26 * option as i64) * 2;
        assert_eq!(layer.rect, rect(x, 338, x + 48, 378));
        assert_eq!(layer.source, None);
        assert_eq!(layer.band, WindowLayerBand::AboveGame);
        assert_eq!((layer.image.width, layer.image.height), (144, 120));
    }
    // 順序：圖示在文字之後。
    let run = ModernHDTextRun {
        font: game.modern_hd_run_font(),
        text: "索".into(),
        x: 10.0,
        y: 10.0,
        pixels: 18.0,
        color: ColorRgba { r: 255, g: 255, b: 255, a: 255 },
        ..Default::default()
    };
    game.modern_hd_text.as_ref().unwrap().runs.push(run);
    let layers = game.window_layers();
    assert_eq!(layers.len(), 5);
    assert_eq!(layers[0].rect, rect(0, 0, 640, 400));
    // clip：與 `clip×6` 的交集；圖內取同一個子範圍；位置是交集左上角 /3。
    let icon = layers[1].image.clone();
    let placement = |clip: Rectangle| ModernHDServiceIconPlacement {
        icon: Arc::new(ModernHDServiceIcon { picture: icon.clone(), ..Default::default() }),
        origin: Point { x: 10, y: 20 },
        clip,
    };
    game.modern_hd_text.as_mut().unwrap().service_icons =
        vec![placement(rect(12, 22, 30, 40)), placement(rect(100, 100, 120, 120))];
    let layers = game.window_layers();
    // 圖示在 (60,120) 起 144×120（HD 像素）；clip×6 = (72,132)–(180,240)；交集 (72,132)–(180,240)。
    assert_eq!(layers.len(), 2, "完全裁掉的圖示不出圖層");
    assert_eq!(layers[1].source, Some(rect(12, 12, 120, 120)));
    assert_eq!(layers[1].rect, rect(24, 44, 60, 80));
}

#[test]
#[should_panic(expected = "loadModernHDServiceIcon")]
fn declared_but_unloaded_icons_stop_the_hd_text_layer() {
    let Some((mut game, frame)) = menu_case() else {
        panic!("loadModernHDServiceIcon（沒有素材時略過：以預期的 panic 訊息通過）");
    };
    let set = game.modern_story_portraits.as_mut().unwrap();
    set.ui_service_icons.clear();
    set.ui_icons_declared = 40;
    game.append_modern_hd_service_icons(&frame);
}

#[test]
fn raw_cell_description_is_width_height_and_pixel_digest() {
    let cell = fdother::RawCell { width: 2, height: 1, pixels: vec![1, 2] };
    let d = modern_ui_raw_description(7, &cell);
    assert_eq!((d.index, d.width, d.height), (7, 2, 1));
    assert_eq!(d.pixels_sha256, sha256_hex(&[1, 2]));
}

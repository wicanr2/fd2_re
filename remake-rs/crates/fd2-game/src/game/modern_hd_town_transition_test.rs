//! 對應 Go `modern_hd_town_transition_test.go` 的 `TestModernHDTownDepartureFrozenSourceAndStyles`，F2（只開 HD 美術，
//! `modernHDText` 為 nil）的部分：離城轉場的 HD 場景、凍結的來源與失敗即關閉。
//!
//! 未移植（HD 介面或 GPU）：同一個測試的 HD 介面分支（文字 run 與黑色邊界不留文字）、
//! `TestModernHDTownDepartureRuntimeGPU`（Ebiten GPU）。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`），缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

fn art_set() -> ModernStoryPortraitSet {
    let mut set = facility_set([20, 60, 100]);
    set.map_sprites_hd.insert(50, (0..4).map(|_| Some(cursor_sprite())).collect());
    set
}

fn opaque_cells(screen: &Picture) -> Vec<bool> {
    (0..64000).map(|i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] == 255).collect()
}

/// Go `townHDDepartureTestOwner`：擷取城鎮畫面（選項 2、脈動 3、第一位隊員圖示組 50），再備好離城的十一格。
fn departure_game(variant: i64, set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut game = town_game(variant, set, 50)?;
    (game.camp_sel, game.native_town_ui_pulse) = (2, 3);
    game.capture_native_town_caller();
    assert!(game.prep_town_source.is_some() && game.prep_prompt_source.len() == 64000, "城鎮來源擷取失敗");
    game.native_town_departure = Some(departure_job(&game));
    Some(game)
}

fn departure_job(game: &Game) -> NativeTownDepartureJob {
    let variant = game.prep_town_source.as_ref().unwrap().variant;
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let frames = (1..=11)
        .map(|k| NativeTownDepartureFrame {
            indexed: campaign::compose_native_town_departure_frame(&game.prep_prompt_source, variant, 2, k.min(10))
                .unwrap(),
            dac: vec![0; 768],
            palette: palette.clone(),
        })
        .collect();
    NativeTownDepartureJob { frames, source: game.prep_town_source.clone(), ..Default::default() }
}

fn set_step(game: &mut Game, step: i64) {
    let job = game.native_town_departure.as_mut().unwrap();
    (job.step, job.drawn) = (step, false);
}

#[test]
fn original_mode_draws_the_native_departure_frame() {
    for variant in 0..3 {
        let Some(mut game) = departure_game(variant, None) else { return };
        for step in [0, 4, 10] {
            set_step(&mut game, step);
            let mut screen = Picture::new_image(640, 400);
            assert!(!game.draw_modern_hd_town_departure(&mut screen), "沒有主題不畫 HD");
            game.draw_native_town_departure(&mut screen);
            let frame = game.native_town_departure.as_ref().unwrap().frames[step as usize].clone();
            let mut want = Picture::new_image(640, 400);
            game.present_native_class_frame_with_palette(&mut want, &frame.indexed, &frame.palette);
            assert_eq!(screen, want, "variant {variant} step {step}");
            assert!(game.native_town_departure.as_ref().unwrap().drawn && game.modern_hd_scene.is_none());
        }
    }
}

#[test]
fn f2_departure_zooms_the_scene_and_keeps_the_frozen_cursor() {
    for variant in 0..3 {
        let set = art_set();
        let Some(mut game) = departure_game(variant, Some(set.clone())) else { return };
        let scene = &set.facility_scenes[&[11, 61, 62][variant as usize]];
        // 活的隊伍、選項與城鎮節點都不再描述這個凍結的來源。
        game.party_roster.get_mut(&7).unwrap().map_selector_key = 118;
        (game.camp_sel, game.native_town_ui_pulse) = (0, 2);
        let source = game.native_town_departure.as_ref().unwrap().source.clone().expect("凍結來源");
        assert_eq!((source.group, source.pulse, source.selection), (50, 3, 2));
        let before = game.native_town_departure.as_ref().unwrap().frames.clone();
        for step in 0..11 {
            set_step(&mut game, step);
            game.modern_hd_scene = None; // 每幀開頭 `begin_present_frame` 清掉。
            let mut screen = Picture::new_image(640, 400);
            game.draw_native_town_departure(&mut screen);
            let job = game.native_town_departure.as_ref().unwrap();
            assert!(job.drawn && job.step == step, "繪圖不得推進轉場");
            if step == 10 {
                assert!(game.modern_hd_scene.is_none(), "全黑邊界不畫 HD 場景");
                continue;
            }
            let overlay = game.modern_hd_scene.as_ref().unwrap_or_else(|| panic!("variant {variant} step {step}"));
            assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), scene));
            assert_eq!((overlay.source, overlay.dest), (rect(0, 0, 312 * 6, 192 * 6), Point { x: 8, y: 8 }));
            let transform = overlay.departure.expect("離城變換");
            assert_eq!(transform.delta, 4 * (step + 1));
            assert_eq!(
                transform.geometry_source,
                campaign::native_town_departure_geometry_for(variant, 2, step + 1).unwrap()
            );
            let cursor = overlay.cursor.expect("游標");
            assert_eq!((cursor.group, cursor.frame), (50, 1), "離城游標沿用凍結來源，不看活的隊伍");

            // 前景遮罩：兩種背景填色下離城畫格相同的像素。
            let mut layers: [Vec<u8>; 2] = Default::default();
            for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
                let (frame, ok) = source.compose(Some(fill), false, source.font.as_ref());
                assert!(ok);
                *layer = campaign::compose_native_town_departure_frame(&frame, variant, 2, step + 1).unwrap();
            }
            let want: Vec<bool> = layers[0].iter().zip(&layers[1]).map(|(a, b)| a == b).collect();
            assert_eq!(opaque_cells(&screen), want, "variant {variant} step {step} 遮罩");
            // 背景一定透明（HD 場景透出來）；放大後前景可以整個移出畫面，所以只有第一格保證有前景。
            assert!(want.iter().any(|&m| !m), "variant {variant} step {step} 沒有透明背景");
            if step == 0 {
                assert!(want.iter().any(|&m| m), "variant {variant}：第一格沒有前景");
            }

            // 圖層：離城疊層是一張 1920×1200 的離屏面，貼滿整個邏輯畫格。
            let layers = game.window_layers();
            assert!(!layers.is_empty());
            assert_eq!(layers[0].rect, rect(0, 0, 640, 400));
            assert_eq!(layers[0].band, WindowLayerBand::BelowGame);
            assert_eq!((layers[0].image.width, layers[0].image.height), (1920, 1200));
        }
        assert_eq!(game.native_town_departure.as_ref().unwrap().frames, before, "繪圖改了原生畫格快取");
    }
}

#[test]
fn faults_fail_closed_to_the_native_departure_frame() {
    for fault in ["missing-descriptor", "missing-hd", "bad-geometry", "no-theme", "no-scene"] {
        let Some(mut game) = departure_game(2, Some(art_set())) else { return };
        match fault {
            // `build_native_town_departure` 在來源與整備底圖不符時不帶來源（`source` 為 nil）。
            "missing-descriptor" => game.native_town_departure.as_mut().unwrap().source = None,
            "missing-hd" => {
                game.modern_story_portraits.as_mut().unwrap().map_sprites_hd.remove(&50);
            }
            "bad-geometry" => {
                game.modern_story_portraits
                    .as_mut()
                    .unwrap()
                    .map_sprites_hd
                    .insert(50, vec![None, Some(flat_picture(72, 72, [1, 2, 3]))]);
            }
            "no-theme" => game.modern_story_portraits = None,
            _ => {
                game.modern_story_portraits.as_mut().unwrap().facility_scenes.remove(&62);
            }
        }
        set_step(&mut game, 3);
        let mut screen = Picture::new_image(640, 400);
        assert!(!game.draw_modern_hd_town_departure(&mut screen), "accepted {fault}");
        game.draw_native_town_departure(&mut screen);
        assert!(game.native_town_departure.as_ref().unwrap().drawn, "{fault}：原生確認遺失");
        assert!(game.modern_hd_scene.is_none(), "{fault}");
        let frame = game.native_town_departure.as_ref().unwrap().frames[3].clone();
        let mut want = Picture::new_image(640, 400);
        game.present_native_class_frame_with_palette(&mut want, &frame.indexed, &frame.palette);
        assert_eq!(screen, want, "{fault}");
    }
}

/// 正式 HD 圖包：三座城鎮的離城轉場前十格以真實場景放大變暗（離屏面 1920×1200）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_departure_draws_the_zoomed_scenes() {
    let set = real_theme_set();
    for variant in 0..3 {
        let mut game = departure_game(variant, Some(set.clone())).expect("原版城鎮素材（FD2_ASSET_PACK）");
        for step in 0..10 {
            set_step(&mut game, step);
            game.modern_hd_scene = None;
            game.draw_native_town_departure(&mut Picture::new_image(640, 400));
            let transform = game.modern_hd_scene.as_ref().and_then(|o| o.departure).expect("離城變換");
            assert_eq!(transform.delta, 4 * (step + 1));
            let layers = game.window_layers();
            assert_eq!(layers[0].rect, rect(0, 0, 640, 400), "variant {variant} step {step}");
            assert_eq!((layers[0].image.width, layers[0].image.height), (1920, 1200));
        }
        println!("離城 {variant}：十格都以放大變暗的場景為底");
    }
}

// ---- #330 第四片：HD 文字層（`modernHDText` 非 nil）的城鎮與離城 ----

fn with_hd_text(game: &mut Game) -> bool {
    if !crate::test_support::cjk_font_available() {
        return false;
    }
    game.font = Some(load_font().expect("load_font"));
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    true
}

#[test]
fn hd_text_town_without_a_scene_publishes_framed_runs() {
    for variant in 0..3 {
        let Some(mut game) = town_game(variant, None, 50) else { return };
        if !with_hd_text(&mut game) {
            return;
        }
        let font_before = format!("{:?}", game.native_class_ui.as_ref().unwrap().font);
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_modern_hd_town(&mut screen), "variant {variant}");
        let runs = game.modern_hd_text.as_ref().unwrap().runs.to_vec();
        assert!(!runs.is_empty(), "variant {variant}：沒有城鎮文字");
        for run in &runs {
            assert!(run.ink_top && run.font.is_some());
            assert!(run.clip.min.x >= 8 && run.clip.min.y >= 8 && run.clip.max.x <= 632 && run.clip.max.y <= 392);
            assert!(run.x >= 8.0 && run.y >= 8.0, "文字沒有平移進城鎮框");
        }
        // 沒有場景時畫的是原生畫格，沒有 HD 場景疊層；字型換回。
        assert!(game.modern_hd_scene.is_none());
        assert!(screen.pix.iter().any(|&b| b != 0));
        assert_eq!(format!("{:?}", game.native_class_ui.as_ref().unwrap().font), font_before);
        // 沒有 HD 文字層也沒有場景：不畫（原版）。
        game.modern_hd_text = None;
        assert!(!game.draw_modern_hd_town(&mut Picture::new_image(640, 400)));
    }
}

#[test]
fn hd_text_departure_moves_the_labels_with_the_zoom_and_darkens_them() {
    for variant in 0..3 {
        let Some(mut game) = departure_game(variant, None) else { return };
        if !with_hd_text(&mut game) {
            return;
        }
        let mut first_run = None;
        for step in [0, 3, 9] {
            set_step(&mut game, step);
            game.modern_hd_text.as_ref().unwrap().runs.clear();
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_modern_hd_town_departure(&mut screen), "variant {variant} step {step}");
            let runs = game.modern_hd_text.as_ref().unwrap().runs.to_vec();
            for run in &runs {
                assert!(!rect_empty(&run.clip), "裁切後是空的文字列應丟掉");
                assert!(run.clip.min.x >= 0 && run.clip.min.y >= 0 && run.clip.max.x <= 640 && run.clip.max.y <= 400);
            }
            first_run.get_or_insert(runs.len());
            // 變暗：越後面的步驟，文字顏色的每個通道不會比 255 − 255×delta/63 更亮。
            let ceiling = (255.0 - 255.0 * (4 * (step + 1)) as f64 / 63.0).max(0.0).round() as u8;
            assert!(
                runs.iter().all(|r| r.color.r <= ceiling && r.color.g <= ceiling && r.color.b <= ceiling),
                "step {step}"
            );
        }
        assert!(first_run.unwrap() > 0, "variant {variant}：離城第一格沒有文字");
        // 最後一步（全黑）不畫 HD。
        set_step(&mut game, 10);
        assert!(!game.draw_modern_hd_town_departure(&mut Picture::new_image(640, 400)));
    }
}

#[test]
fn hd_interface_departure_acknowledges_without_pixels_like_draw() {
    let Some(mut game) = departure_game(0, None) else { return };
    if !with_hd_text(&mut game) {
        return;
    }
    game.interface_mode = PLAYER_INTERFACE_HD.into();
    game.m = Some(MapData { w: 20, h: 20, tile_w: 48, tile_h: 48, ..Default::default() });
    set_step(&mut game, 2);
    assert_eq!(game.acknowledge_present(), PresentOwner::NativeTownDeparture);
    let job = game.native_town_departure.as_ref().unwrap();
    assert!(job.drawn && job.step == 2);
}

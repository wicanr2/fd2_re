//! Go `modern_hd_battle_runtime` 的計畫與發布（`modernHDBattlePlan`、`publishModernHDBattle`、擁有者與鏡頭）。
//! 夾具自己寫 PNG 與原生描述；前奏與整場演出的來源在 `modern_hd_battle_scroll_test.rs`（需要原版分離包）。

use super::*;
use crate::game::modern_hd_battle_assets::tests::{battle_hd_asset_fixture, load_into_set};

fn palette() -> ColorPalette {
    (0..256).map(|i| ColorRgba { r: i as u8, g: (255 - i) as u8, b: 9, a: 255 }).collect()
}

/// FIGANI 91 已登錄且預備好（兩格 12×12 的 HD 圖，原生 2×2 在 (20,30) 與 (19,31)）的主題。
fn themed_game() -> (Game, ModernBattleThemeAsset) {
    let (asset, native, root) = battle_hd_asset_fixture();
    let mut set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    load_into_set(&mut set, &asset, &root, &native).unwrap();
    set.prepare_battle_hd_resources(&[91]).unwrap();
    let game = Game {
        modern_story_portraits: Some(set),
        modern_theme_epoch: 1,
        interface_mode: PLAYER_INTERFACE_ORIGINAL.into(),
        ..Default::default()
    };
    (game, asset)
}

fn native(x: i64, y: i64) -> figani::Frame {
    figani::Frame { x, y, width: 2, height: 2, pixels: vec![1, 2, 3, 4], mask: vec![255; 4], ..Default::default() }
}

fn source(resource: i64, index: i64, frame: figani::Frame) -> ModernHDBattleSource {
    ModernHDBattleSource { frame, resource, index, fill: -1, ..Default::default() }
}

#[test]
fn plan_uses_registered_hd_frames_and_keeps_native_for_the_rest() {
    let (g, asset) = themed_game();
    let mut sources = ModernHDBattleSources {
        base: vec![5; 64000],
        layers: vec![source(91, 0, native(20, 30)), source(90, 0, native(40, 50)), source(-1, 0, native(0, 0))],
        ..Default::default()
    };
    let plan = g.modern_hd_battle_plan(&mut sources, &palette(), 0.25).unwrap();
    assert_eq!((plan.hd_subtract, plan.base.len(), plan.camera_ready), (0.25, 64000, false));
    assert_eq!(plan.layers.len(), 3);
    // 登錄的：HD 圖加鍵（第一次預備時核對的雜湊），目的矩形是原生矩形的 6 倍。
    let hd = &plan.layers[0];
    assert!(hd.hd.is_some() && hd.hd_key == asset.frame_sha256[0] && hd.rect == rect(120, 180, 132, 192));
    assert!(!hd.screen_fixed && !hd.preserve_palette && hd.fill == -1 && hd.clip.is_none());
    // 沒登錄的資源與沒有資源（-1）：原生畫格，同樣是 6 倍矩形。
    assert!(plan.layers[1].hd.is_none() && plan.layers[1].rect == rect(240, 300, 252, 312));
    assert!(plan.layers[2].hd.is_none() && plan.layers[2].hd_key.is_empty());
    // 位移與 FDOTHER：DX、DY 加在原生座標上；效果走效果表（沒登錄就是原生）。
    let mut moved = source(91, 1, native(19, 31));
    (moved.dx, moved.dy, moved.fill) = (3, -2, 33);
    let mut effect = source(65, 0, native(0, 0));
    effect.archive = "FDOTHER.DAT".into();
    let mut sources = ModernHDBattleSources { base: vec![0; 64000], layers: vec![moved, effect], ..Default::default() };
    let plan = g.modern_hd_battle_plan(&mut sources, &palette(), 0.0).unwrap();
    assert_eq!(plan.layers[0].rect, rect(22 * 6, 29 * 6, 24 * 6, 31 * 6));
    assert_eq!((plan.layers[0].fill, plan.layers[0].hd_key.as_str()), (33, asset.frame_sha256[1].as_str()));
    assert!(plan.layers[1].hd.is_none());
}

#[test]
fn plan_fails_closed_on_unprepared_frames_unsupported_archives_and_bad_clips() {
    let (g, _) = themed_game();
    let sources_with = |layer: ModernHDBattleSource| ModernHDBattleSources {
        base: vec![0; 64000],
        layers: vec![layer],
        ..Default::default()
    };
    // 登錄但沒預備的畫格（Go：`frame was not preflighted`）。
    let mut set = g.modern_story_portraits.clone().unwrap();
    set.prepare_battle_hd_resources(&[]).unwrap(); // 釋放所有已預備的畫格
    let unprepared = Game {
        modern_story_portraits: Some(set),
        modern_theme_epoch: 1,
        interface_mode: PLAYER_INTERFACE_ORIGINAL.into(),
        ..Default::default()
    };
    let err =
        unprepared.modern_hd_battle_plan(&mut sources_with(source(91, 0, native(0, 0))), &palette(), 0.0).unwrap_err();
    assert!(err.to_string().contains("not preflighted"), "{err}");
    // 超出畫格數的索引同樣失敗。
    assert!(g.modern_hd_battle_plan(&mut sources_with(source(91, 2, native(0, 0))), &palette(), 0.0).is_err());
    let mut other = source(91, 0, native(0, 0));
    other.archive = "AFM.DAT".into();
    assert!(g.modern_hd_battle_plan(&mut sources_with(other), &palette(), 0.0).is_err(), "unsupported archive");
    let mut surface = source(-1, 0, native(0, 0));
    surface.archive = "BG.DAT".into();
    assert!(
        g.modern_hd_battle_plan(&mut sources_with(surface.clone()), &palette(), 0.0).is_err(),
        "invalid surface resource"
    );
    surface.resource = 4;
    // 沒登錄的場景圖：原生畫格，不是錯誤。
    let plan = g.modern_hd_battle_plan(&mut sources_with(surface), &palette(), 0.0).unwrap();
    assert!(plan.layers[0].hd.is_none());
    let mut clip = source(-1, 0, native(0, 0));
    clip.clip = Some(rect(10, 20, 100, 60));
    let plan = g.modern_hd_battle_plan(&mut sources_with(clip.clone()), &palette(), 0.0).unwrap();
    assert_eq!(plan.layers[0].clip, Some(rect(60, 120, 600, 360)));
    for bad in [
        Rectangle { min: Point { x: 9, y: 0 }, max: Point { x: 2, y: 4 } },
        rect(-200_000, 0, 10, 10),
        rect(0, 0, 10, 200_000),
    ] {
        clip.clip = Some(bad);
        assert!(g.modern_hd_battle_plan(&mut sources_with(clip.clone()), &palette(), 0.0).is_err(), "{bad:?}");
    }
    // 打包的 shader 沒有表面來源時，LUT 必須來自場景圖。
    let basis = new_modern_battle_surface_lut_basis(&native(0, 0), &palette()).unwrap();
    let mut lut = source(-1, 0, native(0, 0));
    lut.surface_lut = Some(basis.profile(12, &(0..=255u8).collect::<Vec<_>>()).unwrap());
    assert!(g.modern_hd_battle_plan(&mut sources_with(lut), &palette(), 0.0).is_err(), "LUT requires a surface source");
}

#[test]
fn panel_sources_become_screen_fixed_layers_only_when_the_interface_is_hd() {
    let (mut g, _) = themed_game();
    let panel = ModernBattlePanelText::default();
    let mut s = source(-1, 0, native(171, 4));
    s.panel_text = Some(panel);
    let mut sources = ModernHDBattleSources { base: vec![0; 64000], base_scenery: vec![s], ..Default::default() };
    // 介面原版：不點陣化面板文字，層仍是固定在畫面上、保留調色盤的原生層。
    let plan = g.modern_hd_battle_plan(&mut sources, &palette(), 0.0).unwrap();
    assert!(plan.layers[0].screen_fixed && plan.layers[0].preserve_palette && plan.layers[0].hd.is_none());
    // HD 介面：面板文字要點陣化；沒有字型與凍結來源時失敗即關閉（不輸出沒有文字的面板）。
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    assert!(g.modern_hd_battle_plan(&mut sources, &palette(), 0.0).is_err());
}

#[test]
fn visual_scale_keeps_the_foot_and_centres_horizontally() {
    let r = rect(100, 200, 200, 300);
    assert_eq!(ModernHDVisualScale(0).rect(r, 100), r);
    assert_eq!(ModernHDVisualScale(100).rect(r, 100), r);
    assert_eq!(ModernHDVisualScale(115).rect(rect(5, 5, 5, 9), 4), rect(5, 5, 5, 9), "空矩形不縮放");
    // 115%：115×115，水平置中（左右各多 7.5，四捨五入到偶數），腳底（底邊）不動。
    let scaled = ModernHDVisualScale(115).rect(r, 100);
    assert_eq!((rect_dx(&scaled), rect_dy(&scaled)), (115, 115));
    assert_eq!(scaled.max.y, 300);
    // 水平中心 150：左緣 (100+200-115)/2 = 92.5，四捨五入到偶數 92。
    assert_eq!((scaled.min.x, scaled.max.x), (92, 207));
}

/// 鏡頭：有呈現設定且來源帶兩個完整面板與場景時啟用（底圖面板區清零），第一幀 1.0，往 1.07 平滑；來源不齊就關掉。
#[test]
fn camera_starts_when_both_panels_and_scenery_are_bound_and_stops_otherwise() {
    let (mut g, _) = themed_game();
    g.modern_story_portraits.as_mut().unwrap().battle_presentation =
        Some(ModernBattlePresentationProfile { schema_version: 1, max_zoom: 1.07, impact_hold_frames: 4 });
    let panel = |x, y| {
        let mut s = source(
            -1,
            0,
            figani::Frame {
                x,
                y,
                width: 149,
                height: 42,
                pixels: vec![1; 149 * 42],
                mask: vec![255; 149 * 42],
                ..Default::default()
            },
        );
        s.panel_text = Some(ModernBattlePanelText::default());
        s
    };
    let mut scenery = source(4, 0, native(0, 50));
    scenery.archive = "BG.DAT".into();
    let sources = ModernHDBattleSources {
        base: vec![7; 64000],
        base_scenery: vec![scenery, panel(171, 4), panel(0, 154)],
        ..Default::default()
    };
    let mut screen = Picture::new_image(640, 400);
    let mut zooms = Vec::new();
    for frame in [100, 127, 154, 300] {
        g.frame = frame;
        let mut s = sources.clone();
        let plan = g.modern_hd_battle_plan(&mut s, &palette(), 0.0).unwrap();
        assert!(plan.camera_ready);
        // 兩個面板區在底圖裡清零，其餘仍是原值。
        assert_eq!(
            (plan.base[4 * 320 + 171], plan.base[45 * 320 + 319], plan.base[154 * 320], plan.base[195 * 320 + 148]),
            (0, 0, 0, 0)
        );
        assert_eq!(
            (plan.base[3 * 320 + 171], plan.base[46 * 320 + 171], plan.base[153 * 320], plan.base[196 * 320]),
            (7, 7, 7, 7)
        );
        g.publish_modern_hd_battle_plan(&mut screen, plan).unwrap();
        zooms.push(g.modern_hd_battle_gpu.as_ref().unwrap().camera_start_frame);
    }
    assert_eq!(zooms, [100, 100, 100, 100], "鏡頭從第一幀開始，同一個擁有者不重來");
    assert!(g.modern_hd_battle_visible && g.modern_hd_battle_gpu.as_ref().unwrap().camera_active);
    // 少一個面板：沒有鏡頭，啟用旗標關掉，下一次重新從 1.0 開始。
    let mut partial = sources.clone();
    partial.base_scenery.pop();
    let plan = g.modern_hd_battle_plan(&mut partial, &palette(), 0.0).unwrap();
    assert!(!plan.camera_ready && plan.base == vec![7; 64000]);
    g.publish_modern_hd_battle_plan(&mut screen, plan).unwrap();
    assert!(!g.modern_hd_battle_gpu.as_ref().unwrap().camera_active);
}

#[test]
fn publish_clears_the_screen_and_downscales_the_world_when_there_is_no_separate_world() {
    let (mut g, _) = themed_game();
    let mut screen = Picture::new_image(640, 400);
    screen.fill(ColorRgba { r: 9, g: 9, b: 9, a: 255 });
    let plan = ModernHDBattlePlan { base: vec![200; 64000], palette: palette(), ..Default::default() };
    // 外殼的獨立世界：螢幕清成透明，世界圖在 gpu.world。
    g.modern_hd_separate_world = true;
    g.publish_modern_hd_battle_plan(&mut screen, plan.clone()).unwrap();
    assert!(screen.read_pixels().iter().all(|&v| v == 0));
    let world = g.modern_hd_battle_gpu.as_ref().unwrap().world.clone().unwrap();
    assert_eq!((world.width, world.height), (1920, 1200));
    assert!(g.modern_hd_battle_visible);
    // 沒有獨立世界（章重播的擷取）：世界縮成 640×400 畫在螢幕上。
    g.modern_hd_separate_world = false;
    let mut plain = plan;
    plain.base[0] = 1;
    g.publish_modern_hd_battle_plan(&mut screen, plain).unwrap();
    let at = (200 * 640 + 300) * 4;
    assert_eq!(&screen.read_pixels()[at..at + 4], &[200, 55, 9, 255]);
}

#[test]
fn owner_and_theme_changes_reset_the_sources_and_the_camera() {
    let (mut g, _) = themed_game();
    g.sync_modern_hd_battle_owner(); // 沒有 gpu：什麼都不做
    assert!(g.modern_hd_battle_gpu.is_none());
    g.modern_hd_battle_gpu = Some(ModernHDBattleGPU::default());
    g.atk = Some(AtkAnim::default());
    g.sync_modern_hd_battle_owner();
    let gpu = g.modern_hd_battle_gpu.as_mut().unwrap();
    assert_eq!((gpu.owner, gpu.theme), (Some(OwnerToken(1)), 1));
    (gpu.camera_active, gpu.camera_start_frame, gpu.camera_owner) = (true, 50, Some(OwnerToken(1)));
    g.sync_modern_hd_battle_owner();
    assert!(g.modern_hd_battle_gpu.as_ref().unwrap().camera_active, "同一個擁有者與主題不重設");
    // 換成指令 2 的演出：擁有者變了，鏡頭重設。
    g.native_cmd2_presentation = Some(NativeCommand2PresentationJob::default());
    g.sync_modern_hd_battle_owner();
    let gpu = g.modern_hd_battle_gpu.as_ref().unwrap();
    assert_eq!((gpu.owner, gpu.camera_active, gpu.camera_start_frame), (Some(OwnerToken(1002)), false, 0));
    // 換主題（序號變）：同樣重設。
    let gpu = g.modern_hd_battle_gpu.as_mut().unwrap();
    (gpu.camera_active, gpu.camera_owner) = (true, gpu.owner);
    g.modern_theme_epoch = 2;
    g.sync_modern_hd_battle_owner();
    let gpu = g.modern_hd_battle_gpu.as_ref().unwrap();
    assert_eq!((gpu.theme, gpu.camera_active), (2, false));
    // 沒有任何演出：擁有者是空的。
    g.native_cmd2_presentation = None;
    g.atk = None;
    g.sync_modern_hd_battle_owner();
    assert_eq!(g.modern_hd_battle_gpu.as_ref().unwrap().owner, None);
}

#[test]
fn compound_frames_draw_hd_only_when_a_layer_is_registered_and_fail_closed_otherwise() {
    let (mut g, asset) = themed_game();
    let mut screen = Picture::new_image(640, 400);
    let frame_with = |resource: i64| {
        let mut frame = NativeCompoundPresentedFrame {
            hd_sources: Some(ModernHDBattleSources {
                base: vec![3; 64000],
                layers: vec![source(resource, 0, native(20, 30))],
                ..Default::default()
            }),
            hd_palette: palette(),
            hd_phase: "target".into(),
            ..Default::default()
        };
        frame.hd_subtract = 0.0;
        frame
    };
    // 登錄的 FIGANI：畫 HD，世界在 gpu，螢幕清空，戰鬥世界可見。
    let mut frame = frame_with(91);
    assert!(g.draw_modern_hd_compound_frame(Some(&mut screen), &mut frame).unwrap());
    assert!(g.modern_hd_battle_visible);
    let world = g.modern_hd_battle_gpu.as_ref().unwrap().world.clone().unwrap();
    assert_eq!((world.width, world.height), (1920, 1200));
    let _ = asset;
    // 沒登錄的資源：Go 回 false，呼叫端畫原生畫格。
    g.modern_hd_battle_visible = false;
    assert!(!g.draw_modern_hd_compound_frame(Some(&mut screen), &mut frame_with(90)).unwrap());
    assert!(!g.modern_hd_battle_visible);
    // 沒有來源的畫格也回 false。
    assert!(!g.draw_modern_hd_compound_frame(Some(&mut screen), &mut NativeCompoundPresentedFrame::default()).unwrap());
    // 忠實模式（沒有主題、介面原版）：什麼都不畫、不建 GPU。
    let mut plain = Game { interface_mode: PLAYER_INTERFACE_ORIGINAL.into(), ..Default::default() };
    assert!(!plain.draw_modern_hd_compound_frame(Some(&mut screen), &mut frame_with(91)).unwrap());
    assert!(plain.modern_hd_battle_gpu.is_none() && !plain.modern_hd_battle_visible);
    // 沒有畫面的呈現回報：只有真的要畫 HD 時才用丟棄的畫布。
    assert!(g.draw_modern_hd_compound_frame(None, &mut frame_with(91)).unwrap());
    // 登錄但畫格索引壞掉：失敗即關閉，不退回原生。
    let mut broken = frame_with(91);
    broken.hd_sources.as_mut().unwrap().layers[0].index = 9;
    assert!(g.draw_modern_hd_compound_frame(Some(&mut screen), &mut broken).is_err());
}

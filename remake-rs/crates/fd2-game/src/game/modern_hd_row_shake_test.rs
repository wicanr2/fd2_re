//! #332 第一片：0x24B4D 列震動的 HD 幀測試。Go 對應：`TestNative24B4D*` 的 HD 分支在 Go 側以截圖收據驗證，沒有單元測試；
//! 這裡用合成的第一章夾具（`complete_native_map_frame_fixture`）驗兩個來源列的準備、與原版畫格並存、主題改變的退路。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

fn game(theme: Option<ModernStoryPortraitSet>) -> Game {
    let (assets, mut field, mut state) = complete_native_map_frame_fixture();
    // 0x24B4D 的暫存緩衝要畫 14×9 格以上的地形：夾具的 13×8 太小，換成 20×14 的全 0 號圖塊。
    let cells = 20 * 14;
    (field.w, field.h, field.tiles, field.native_tile_blit_modes) = (20, 14, vec![0; cells], vec![0xff; cells]);
    (state.w, state.h, state.native_tile_blit_modes) = (20, 14, field.native_tile_blit_modes.clone());
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        native_map_work: vec![0; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize],
        native_map_vga: vec![0; indexedmap::NATIVE_MAP_VGA_SIZE as usize],
        // 全黑的 DAC 會讓 `Draw` 結尾把畫面塗黑，測試要看得到畫面。
        native_map_dac: vec![10; 256 * 3],
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g
}

fn hd_theme(groups: i64) -> ModernStoryPortraitSet {
    let unit = Arc::new(Picture::from_nrgba(144, 144, &[60, 90, 120, 255].repeat(144 * 144)));
    ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: (0..groups).map(|group| (group, vec![Some(unit.clone()); 12])).collect(),
        ..Default::default()
    }
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

#[test]
fn hd_world_prepares_both_source_rows_without_changing_the_native_result() {
    let mut native = game(None);
    native.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    let mut hd = game(Some(hd_theme(125)));
    hd.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    // 原版畫格、暫存緩衝與延遲不因 HD 美術而不同。
    let (a, b) = (native.transition_reveal.as_ref().unwrap(), hd.transition_reveal.as_ref().unwrap());
    assert!(a.hd_frames.is_empty() && a.hd_theme == 0, "沒有主題就沒有 HD 幀");
    assert_eq!(
        (&a.work, &a.frames, &a.palette, a.delay, a.remaining),
        (&b.work, &b.frames, &b.palette, b.delay, b.remaining)
    );
    assert_eq!((&native.native_map_work, &native.native_map_vga), (&hd.native_map_work, &hd.native_map_vga));

    assert_eq!(b.hd_frames.len(), 2);
    assert_eq!(b.hd_theme, hd.modern_theme_token());
    let [row0, row1] = [&b.hd_frames[0], &b.hd_frames[1]];
    // 視窗取暫存緩衝的位移列，地形多畫一列；HUD 單位補丁隨列上移 6 個 HD 像素。
    assert_eq!((row0.terrain_view_base, row1.terrain_view_base), (0x8088, 0x8088 + 456));
    assert!(row0.overlays_above_ui && row1.overlays_above_ui);
    for (row, frame) in [row0, row1].into_iter().enumerate() {
        let background = frame.background.as_ref().unwrap();
        for (x, y) in [(0, 0), (3, 100), (316, 100), (100, 199), (319, 199)] {
            let c = b.palette[usize::from(b.frames[row][(y * 320 + x) as usize])];
            assert_eq!(pixel(background, x, y), [c.r, c.g, c.b, 255], "第 {row} 列的原生邊框 ({x},{y})");
        }
    }
    if let (Some(a), Some(b)) = (&row0.hud_unit, &row1.hud_unit) {
        assert_eq!(b.unit.rect, rect_add(a.unit.rect, Point { x: 0, y: -6 }));
    }
    assert_eq!(row0.units.len(), 1, "夾具的單位在視窗內");
}

#[test]
fn partial_hd_world_fails_closed_and_restores_the_native_state() {
    let mut g = game(Some(hd_theme(124)));
    let before = (g.native_map_work.clone(), g.native_map_vga.clone());
    let err = g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap_err();
    assert!(err.message().contains("partial HD world"), "{}", err.message());
    assert!(g.transition_reveal.is_none());
    assert_eq!((g.native_map_work.clone(), g.native_map_vga.clone()), before);
    // 主題在、但沒有任何 HD 地圖人物（只開頭像）：沒有 HD 幀，照原版。
    let mut portrait_only = game(Some(ModernStoryPortraitSet::default()));
    portrait_only.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    assert!(portrait_only.transition_reveal.as_ref().unwrap().hd_frames.is_empty());
}

#[test]
fn draw_uses_the_hd_row_only_while_the_theme_is_current() {
    let mut g = game(Some(hd_theme(125)));
    g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw(&mut screen);
    assert_eq!(g.load_err, "");
    assert!(g.modern_hd_world_visible, "HD 世界畫在世界圖上");
    assert!(g.transition_reveal.as_ref().unwrap().drawn, "畫出來就承認呈現");
    let world = g.modern_hd_map_gpu.as_ref().unwrap().world.as_ref().unwrap();
    assert_eq!((world.width, world.height), (1920, 1200));
    // 第二列：換 index 後畫另一張。
    g.transition_reveal.as_mut().unwrap().index = 1;
    g.draw(&mut screen);
    assert_eq!(g.load_err, "");
    assert_eq!(g.modern_hd_map_presented.as_ref().unwrap().terrain_view_base, 0x8088 + 456);
    // 主題改變（序號不同）：退回原生索引畫格，工作照常往下走。
    g.modern_theme_epoch += 1;
    g.draw(&mut screen);
    assert!(!g.modern_hd_world_visible);
    assert!(g.transition_reveal.is_some() && g.load_err.is_empty());
    // 沒有那一幀：失敗即關閉，復原原生緩衝並記錄錯誤。
    g.modern_theme_epoch -= 1;
    g.transition_reveal.as_mut().unwrap().index = 7;
    g.draw(&mut screen);
    assert!(g.transition_reveal.is_none());
    // Go 同：`drawNative24B4D` 失敗後 `Draw` 再呼叫一次 `failNative24B4D`，最後的訊息是通用的那一句。
    assert_eq!(g.load_err, "native 0x24B4D: presentation unavailable");
}

#[test]
fn native_row_draw_is_unchanged_without_a_theme() {
    let mut g = game(None);
    g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw(&mut screen);
    assert!(!g.modern_hd_world_visible);
    assert!(g.transition_reveal.as_ref().unwrap().drawn);
    let c = g.transition_reveal.as_ref().unwrap().palette[usize::from(g.native_map_vga[0])];
    assert_eq!(pixel(&screen, 0, 0), [c.r, c.g, c.b, 255], "原版畫格是 2 倍放大的索引畫面");
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）加第一章 map0：兩個來源列的 HD 世界都帶 HD 地形，整條 `Draw` 畫得出來。
/// 另需原版 FLAME2。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_row_shake_prepares_hd_rows_with_the_registered_terrain() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("原生穩定畫格");
    g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap_or_else(|err| panic!("{}", err.message()));
    let job = g.transition_reveal.as_ref().unwrap();
    assert_eq!(job.hd_frames.len(), 2);
    for (row, frame) in job.hd_frames.iter().enumerate() {
        assert!(!frame.terrain.is_empty(), "第 {row} 列沒有 HD 地形");
        assert_eq!(frame.terrain_view_base, 0x8088 + 456 * row);
    }
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for index in [0, 1] {
        g.transition_reveal.as_mut().unwrap().index = index;
        let shot = std::mem::take(&mut g.shot_path);
        g.frame += 1;
        g.draw(&mut screen);
        g.shot_path = shot;
        assert!(g.load_err.is_empty() && g.modern_hd_world_visible, "第 {index} 列：{}", g.load_err);
    }
}

/// 列震動進行中開 F2、換主題、關 F2：兩列 HD 幀依新主題重新準備，與一開始就帶主題準備的逐位元相同，下一次繪製畫新主題的
/// HD 列；關 F2 後畫原生索引畫格。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_row_shake() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let mut fresh = game(Some(hd_theme(125)));
    fresh.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    let mut g = game(None);
    g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    assert!(g.transition_reveal.as_ref().unwrap().hd_frames.is_empty());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw(&mut screen);
    assert!(!g.modern_hd_world_visible, "沒有主題卻畫了 HD 世界");
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.transition_reveal.as_ref().unwrap();
    assert_eq!((j.hd_frames.len(), j.hd_theme), (2, g.modern_theme_token()));
    assert_eq!(j.hd_frames, fresh.transition_reveal.as_ref().unwrap().hd_frames, "重新準備與一開始就準備的不同");
    g.draw(&mut screen);
    assert_eq!(g.load_err, "");
    assert!(g.modern_hd_world_visible, "重新準備後沒有畫 HD 世界");
    // 換主題：新序號，下一次繪製仍是 HD 列。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    assert_ne!(g.transition_reveal.as_ref().unwrap().hd_theme, before);
    g.modern_hd_world_visible = false;
    g.transition_reveal.as_mut().unwrap().index = 1;
    g.draw(&mut screen);
    assert!(g.modern_hd_world_visible);
    assert_eq!(g.modern_hd_map_presented.as_ref().unwrap().terrain_view_base, 0x8088 + 456);
    // 開與關 F11：HD 美術下列幀不變。
    let frames = g.transition_reveal.as_ref().unwrap().hd_frames.clone();
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert_eq!(g.transition_reveal.as_ref().unwrap().hd_frames, frames);
    // 關 F2：回原生索引畫格。
    apply_theme(&mut g, None).unwrap();
    assert!(g.transition_reveal.as_ref().unwrap().hd_frames.is_empty());
    g.modern_hd_world_visible = false;
    g.draw(&mut screen);
    assert!(!g.modern_hd_world_visible && g.transition_reveal.is_some() && g.load_err.is_empty());
}

/// 新主題只有部分 HD 人物：整個切換失敗，進行中的列震動與主題都沒有改變。
#[test]
fn restage_rejects_a_partial_world_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let mut g = game(Some(hd_theme(125)));
    g.start_native_24b4d(3, 20, Box::new(|_| {})).unwrap();
    let (token, frames) = (g.modern_theme_token(), g.transition_reveal.as_ref().unwrap().hd_frames.clone());
    assert!(apply_theme(&mut g, Some(hd_theme(124))).is_err());
    assert_eq!(g.modern_theme_token(), token);
    let j = g.transition_reveal.as_ref().unwrap();
    assert!(j.hd_theme == token && j.hd_frames == frames);
    // 凍結的原生來源被改：重新準備前的重組比對失敗。
    g.transition_reveal.as_mut().unwrap().frames[0][5] ^= 1;
    assert!(apply_theme(&mut g, Some(hd_theme(125))).is_err());
    assert_eq!(g.modern_theme_token(), token);
}

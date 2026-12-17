//! #332 第一片：HD 介面的指令環測試（`drawModernActionIcon`、`drawModernNativeMapRing`、`drawModernHDMapRing`、`drawRing` 的
//! 三個 HD 分支與 `refreshThemeVisuals` 的環圖示）。Go 對應：Go 側只有 GPU 與截圖收據，沒有單元測試。
//!
//! 夾具是第一章 map0 的指令夾具（`ordinary_command_test_game`：`(0,0)` 我方單位，原版 HUD 與地圖素材就緒），加原版 FDOTHER #2
//! 的真實指令圖格。需要分離素材包與原版 FLAME2，缺檔時略過。

use super::*;
use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;

const UNIT_COLOUR: [u8; 4] = [60, 90, 120, 255];

fn icon() -> Arc<Picture> {
    Arc::new(Picture::from_nrgba(28, 26, &[0x10, 0x20, 0x30, 255].repeat(28 * 26)))
}

fn theme() -> ModernStoryPortraitSet {
    let unit = Arc::new(Picture::from_nrgba(144, 144, &UNIT_COLOUR.repeat(144 * 144)));
    ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: (0..125).map(|group| (group, vec![Some(unit.clone()); 12])).collect(),
        battle_action_icons: vec![Some(icon()), Some(icon()), Some(icon()), Some(icon())],
        ..Default::default()
    }
}

/// HD 介面的指令環夾具：環開著且穩定（`ACTION_OVERLAY_OPEN`），選中第 0 個方向。
fn ring_game() -> Option<Game> {
    let (mut g, actor, _) = ordinary_command_test_game()?;
    // 游標與我方單位移到 (5,4)：四個方向的圖示都在畫面內（夾具的 (0,0) 在地圖角落，上方與左方的圖示會在畫面外）。
    let st = g.st.as_mut().unwrap();
    assert!(st.units[actor].set_map_placement(5, 4, 3));
    st.units[actor].materialize_native_map_presentation().unwrap();
    st.native_map_view_state = battle::NativeMapViewState {
        camera_x: 0,
        camera_y: 0,
        cursor_x: 5,
        cursor_y: 4,
        visible_cursor_x: 5,
        visible_cursor_y: 4,
    };
    (g.native_action_cells, g.native_action_cells_raw) = load_native_action_cells_with_raw(&g.native_ui_palette);
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.modern_story_portraits = Some(theme());
    g.modern_theme_epoch = 1;
    g.refresh_ring_icons();
    g.sel = Some(actor);
    g.ring = true;
    g.ring_sel = 0;
    g.action_overlay_phase = ACTION_OVERLAY_OPEN.to_string();
    Some(g)
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

/// 四個方向的圖示位置（原生位址空間，單位是原生像素），與 `drawModernHDMapRing` 的算式獨立重寫一次。
fn icon_positions(g: &Game, offsets: [i64; 4]) -> [(i64, i64); 4] {
    let view = g.st.as_ref().unwrap().native_map_view_state;
    let origin = fdother::action_overlay_origin(view.visible_cursor_x, view.visible_cursor_y).unwrap();
    let base = 0x8088;
    offsets.map(|offset| {
        let position = origin + offset;
        (position % 456 - base % 456 + 4, position / 456 - base / 456 + 4)
    })
}

const STEADY_OFFSETS: [i64; 4] = [-0x23a0, 0x378, 0x3a8, 0x2ac0];

#[test]
fn gold_icon_rejects_missing_sources_and_scales_into_the_rect() {
    let Some(mut g) = ring_game() else { return };
    let rect_ok = rect(10, 20, 10 + 56, 20 + 52);
    let (frame, op) = g.modern_action_icon_draw(g.ring_icons[0].clone().as_ref(), rect_ok, 0, true).unwrap();
    let mut target = Picture::new_image(100, 100);
    target.draw_image(&frame, &op);
    // 144×120 的金框縮成 56×52：外框角落是透明，中間不透明。
    assert_eq!(pixel(&target, 10, 20), [0; 4]);
    assert_eq!(pixel(&target, 10 + 28, 20 + 26)[3], 255);
    assert_eq!(pixel(&target, 10 + 56, 20 + 10), [0; 4], "矩形之外不畫");
    let err = |g: &mut Game, icon: Option<&Arc<Picture>>, area: Rectangle, index: i64| {
        g.modern_action_icon_draw(icon, area, index, true).err().map(|e| e.message().to_string())
    };
    let icon = g.ring_icons[0].clone();
    for message in [
        err(&mut g, None, rect_ok, 0),
        err(&mut g, icon.as_ref(), Rectangle::default(), 0),
        err(&mut g, icon.as_ref(), rect_ok, -1),
        err(&mut g, icon.as_ref(), rect_ok, 9999),
    ] {
        assert_eq!(message.as_deref(), Some("modern action icon: native frame unavailable"));
    }
    let mut target = Picture::new_image(10, 10);
    assert!(g.draw_modern_action_icon(&mut target, None, rect_ok, 0, true).is_err());
}

#[test]
fn hd_world_ring_draws_four_gold_icons_and_the_cursor_unit_on_the_world() {
    let Some(mut g) = ring_game() else { return };
    // 先合成一張全透明的世界（合成後圖層快取有效），環畫上去之後快取必須作廢，下一幀才不會沿用帶環的世界。
    let empty = ModernHDMapFrame {
        background: Some(Arc::new(Picture::new_image(320, 200))),
        ui: Some(Arc::new(Picture::new_image(320, 200))),
        ..Default::default()
    };
    let mut gpu = ModernHDMapGPU::default();
    gpu.compose(&empty, g.modern_story_portraits.as_ref().unwrap(), None).unwrap();
    assert!(gpu.frame_cache_valid());
    g.modern_hd_map_gpu = Some(gpu);
    g.modern_hd_world_visible = true;
    g.modern_hd_map_frame = Some(empty);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "", "環不應失敗");
    assert!(
        !g.modern_hd_map_gpu.as_ref().unwrap().frame_cache_valid(),
        "Go `frameValid = false`：下一幀不能沿用帶環的世界"
    );
    let world = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    let world = &*world;
    // 預期：四個金框圖示畫在世界的視窗範圍內，選中的方向用選取的圖格。
    let state = g.native_action_overlay_state();
    let mut expected = Picture::new_image(1920, 1200);
    for (direction, (x, y)) in icon_positions(&g, STEADY_OFFSETS).into_iter().enumerate() {
        let direction = direction as i64;
        let enabled = fdother::action_overlay_accepts_direction(state.availability, direction);
        let index = if direction == 0 && enabled {
            state.selected_cell_index(0, g.action_overlay_blink.phase).unwrap()
        } else {
            state.cell_index(direction).unwrap()
        };
        let frame = g.gold_action_frame(index, enabled).unwrap();
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(168.0 / 144.0, 156.0 / 120.0);
        op.geo_m.translate((x * 6) as f64, (y * 6) as f64);
        expected.sub_image_mut(modern_hd_map_viewport()).draw_image(&frame, &op);
        assert_eq!(pixel(world, x * 6 + 84, y * 6 + 78)[3], 255, "方向 {direction} 的圖示中心不透明");
    }
    // 游標上的單位是 HD 單位圖（夾具的單位在 (0,0)，也是游標格），畫在圖示之上。
    let cursor_unit = world.read_pixels().as_chunks::<4>().0.iter().filter(|p| **p == UNIT_COLOUR).count();
    assert!(cursor_unit > 100 * 100, "游標單位的 HD 圖沒有畫上去：{cursor_unit}");
    let covered = expected
        .read_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(world.read_pixels().as_chunks::<4>().0)
        .filter(|(e, w)| e[3] == 255 && **w != **e && **w != UNIT_COLOUR)
        .count();
    assert_eq!(covered, 0, "圖示以外沒有別的差異（單位圖與圖示重疊處除外）");
}

#[test]
fn hd_world_ring_does_not_redraw_the_unit_while_closing_and_needs_its_sources() {
    let Some(mut g) = ring_game() else { return };
    let mut gpu = ModernHDMapGPU::default();
    gpu.world = Some(Arc::new(Picture::new_image(1920, 1200)));
    g.modern_hd_map_gpu = Some(gpu);
    g.modern_hd_world_visible = true;
    g.modern_hd_map_frame = Some(ModernHDMapFrame::default());
    g.action_overlay_phase = ACTION_OVERLAY_CLOSING.to_string();
    g.action_overlay_frame = 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "");
    let world = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    assert_eq!(
        world.read_pixels().as_chunks::<4>().0.iter().filter(|p| **p == UNIT_COLOUR).count(),
        0,
        "收環時不補畫單位"
    );
    assert!(g.action_overlay_drawn, "收環的畫面要承認呈現");
    // 缺素材失敗即關閉：沒有備用圖示、沒有世界圖，都寫 `load_err`，不畫近似環。
    g.load_err.clear();
    g.ring_icons[2] = None;
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "modern HD ring: missing icon");
    g.load_err.clear();
    g.modern_hd_map_gpu.as_mut().unwrap().world = None;
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "modern HD ring: incomplete sources");
}

#[test]
fn native_world_ring_draws_icons_at_double_scale_and_the_native_cursor_unit() {
    let Some(mut g) = ring_game() else { return };
    g.modern_story_portraits = Some(ModernStoryPortraitSet {
        battle_action_icons: vec![Some(icon()), Some(icon()), Some(icon()), Some(icon())],
        ..Default::default()
    });
    g.refresh_ring_icons();
    g.native_map_presented = true;
    g.action_overlay_phase = ACTION_OVERLAY_OPENING.to_string();
    g.action_overlay_frame = 3;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "");
    assert!(g.action_overlay_drawn, "展開中的環要承認呈現");
    let offsets = fdother::action_overlay_frame_offsets(3, false).unwrap();
    for (direction, (x, y)) in icon_positions(&g, offsets).into_iter().enumerate() {
        assert_eq!(pixel(&screen, x * 2 + 28, y * 2 + 26)[3], 255, "方向 {direction}");
    }
    // 沒有 HD 美術也走這條路（原版美術加 HD 介面）；缺素材寫 `load_err`。
    let mut g2 = ring_game().unwrap();
    g2.native_map_presented = true;
    g2.native_action_cells.clear();
    g2.draw_ring(&mut screen);
    assert_eq!(g2.load_err, "modern action icon: native frame unavailable");
}

#[test]
fn fallback_ring_draws_the_gold_icons_and_reports_each_failure() {
    let Some(mut g) = ring_game() else { return };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_ring(&mut screen);
    assert_eq!(g.load_err, "");
    let (x, y, _) = g.action_overlay_anchor(g.sel);
    let drawn = |s: &Picture, px: i64, py: i64| pixel(s, px, py)[3] == 255;
    // 上方圖示：`(x + tw / 2 - 28, y - 52 - 6)` 起，56×52。
    let (tw, _) = g.m.as_ref().map(|m| (m.tile_w, m.tile_h)).unwrap();
    assert!(drawn(&screen, x as i64 + tw / 2, y as i64 - 6 - 26));
    // 圖格缺件：該方向寫 `load_err`，其餘照畫。
    let mut broken = ring_game().unwrap();
    broken.native_action_cells.fill(None);
    broken.draw_ring(&mut screen);
    assert_eq!(broken.load_err, "modern action icon: native frame unavailable");
}

#[test]
fn theme_refresh_replaces_ring_icons_and_drops_cached_gold_frames() {
    let Some(mut g) = ring_game() else { return };
    let themed = g.modern_story_portraits.as_ref().unwrap().battle_action_icons.clone();
    for (i, icon) in themed.iter().enumerate() {
        assert!(Arc::ptr_eq(g.ring_icons[i].as_ref().unwrap(), icon.as_ref().unwrap()), "環圖示是主題的圖示");
    }
    g.gold_action_frame(0, true).unwrap();
    assert!(!g.gold_action_frames.is_empty());
    // 介面回到原版：不用主題圖示（原版圖檔存在就讀原版圖檔，不存在就是空的），金框快取清空。
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.refresh_ring_icons();
    assert!(g.gold_action_frames.is_empty());
    for (i, icon) in themed.iter().enumerate() {
        assert!(!g.ring_icons[i].as_ref().is_some_and(|ring| Arc::ptr_eq(ring, icon.as_ref().unwrap())));
    }
    assert!(!g.uses_modern_battle_action_icons());
}

/// 正式 HD 圖包加第一章 map0：HD 介面加 HD 美術的地圖，穩定畫格帶左下 HUD 面板（HD 地形格），指令環畫在同一張世界圖上，
/// 整條 `Draw` 沒有錯誤。另需原版 FLAME2 與系統 Noto CJK。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_hd_interface_ring_and_hud_draw_over_the_hd_world() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    if !crate::test_support::cjk_font_available() {
        return;
    }
    let Some(mut g) = ring_game() else { return };
    g.font = Some(load_font().expect("字型"));
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    g.refresh_ring_icons();
    // 沒有選中單位且環關著：地圖層才准入 HD 世界（`modernHDMapFrameAdmission`）。
    let actor = g.sel.take().expect("夾具的我方單位");
    g.ring = false;
    g.action_overlay_phase.clear();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let draw = |g: &mut Game, screen: &mut Picture| {
        let shot = std::mem::take(&mut g.shot_path);
        g.frame += 1;
        g.draw(screen);
        g.shot_path = shot;
    };
    draw(&mut g, &mut screen);
    assert!(g.load_err.is_empty() && g.modern_hd_world_visible, "{}", g.load_err);
    let frame = g.modern_hd_map_frame.clone().expect("HD 世界");
    let panel = frame.hud_panel.as_ref().expect("HD 介面的 HUD 面板");
    assert!(panel.terrain_hd, "有 HD 地形的地圖，面板的地形格換成 HD 圖");
    let before = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    assert_eq!(pixel(&before, panel.rect.min.x, panel.rect.min.y)[3], 255, "面板底圖畫在世界圖上");
    // 環開著：四個圖示畫上去，HUD 補在環之後，不報錯。
    (g.sel, g.ring) = (Some(actor), true);
    g.action_overlay_phase = ACTION_OVERLAY_OPEN.to_string();
    draw(&mut g, &mut screen);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
    let after = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    assert_ne!(before.read_pixels(), after.read_pixels(), "環沒有畫上去");
    let (x, y) = icon_positions(&g, STEADY_OFFSETS)[0];
    assert_eq!(pixel(&after, x * 6 + 84, y * 6 + 78)[3], 255);
    for (quality, s) in [(HD_TEXTURE_BALANCED, 4), (HD_TEXTURE_LIGHT, 3), (HD_TEXTURE_FULL, 6)] {
        g.player_hd_quality = quality;
        draw(&mut g, &mut screen);
        assert!(g.load_err.is_empty() && g.modern_hd_world_visible, "{}", g.load_err);
        let world = g.modern_hd_map_gpu.as_ref().unwrap().world.as_ref().unwrap();
        assert_eq!((world.width, world.height), (320 * s, 200 * s));
        let shot = g.modern_hd_map_logical_image(&screen).unwrap();
        assert!(matches!(shot, std::borrow::Cow::Owned(_)));
        assert_eq!((shot.width, shot.height), (640, 400));
        assert_eq!(pixel(world, (x + 14) * s, (y + 13) * s)[3], 255);
        assert_eq!(pixel(world, panel.rect.min.x * s / 6, panel.rect.min.y * s / 6)[3], 255);
        assert_eq!((screen.width, screen.height), (640, 400));
    }
}

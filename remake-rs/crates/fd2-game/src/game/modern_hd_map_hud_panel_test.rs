//! #332 第一片：HD 介面的左下 HUD 面板、HUD 單位補丁與獨立介面圖層的測試。
//!
//! Go 對應：`modern_hd_map_hud_panel.go`、`modern_hd_map_hud.go`、`player_interface_hud.go` 在 Go 側沒有單元測試（只有 GPU
//! 與截圖收據），這裡用第一章測試夾具（`complete_native_map_frame_fixture`：合成的 HUD 畫格、灰階調色盤）驗位置、顏色、
//! 快取鍵與圖層的條件。需要系統 Noto CJK（面板文字），缺檔時略過。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;
use crate::test_support::cjk_font_available;

fn fixture_game() -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    let (assets, field, state) = complete_native_map_frame_fixture();
    Some(Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        font: Some(load_font()?),
        ..Default::default()
    })
}

fn hud_of(g: &mut Game) -> indexedmap::NativeMapHUDInput {
    let (hud, ok) = g.native_map_hud_input();
    assert!(ok, "夾具沒有 HUD 來源");
    hud
}

fn input_of(g: &Game, hud: indexedmap::NativeMapHUDInput) -> indexedmap::NativeFrameInput<'_> {
    build_native_map_frame_input(
        g.native_map_assets.as_ref(),
        g.m.as_ref(),
        g.st.as_ref(),
        NativeMapFrameRuntime { hud, ..Default::default() },
    )
    .unwrap()
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

fn hd_theme() -> ModernStoryPortraitSet {
    let unit = Arc::new(Picture::from_nrgba(144, 144, &[60, 90, 120, 255].repeat(144 * 144)));
    ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: (0..125).map(|group| (group, vec![Some(unit.clone()); 12])).collect(),
        ..Default::default()
    }
}

#[test]
fn panel_is_placed_by_the_native_layout_and_painted_from_native_sources() {
    let Some(mut g) = fixture_game() else { return };
    let hud = hud_of(&mut g);
    let input = input_of(&g, hud);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let panel = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().expect("兩個閘門都開著");
    let layout = fdicon::native_map_hud_layout_for(input.hud.anchor_x, fdicon::NATIVE_MAP_STRIDE).unwrap();
    let (x, y) = (layout.frame % 456 + 4, layout.frame / 456 + 4);
    assert_eq!(panel.rect, rect(x * 6, y * 6, (x + 69) * 6, (y + 34) * 6));
    let (base, above, terrain) =
        (panel.base.as_ref().unwrap(), panel.above.as_ref().unwrap(), panel.terrain.as_ref().unwrap());
    assert_eq!((base.width, base.height, above.width, above.height), (414, 204, 414, 204));
    assert_eq!((terrain.width, terrain.height, panel.terrain_hd), (144, 144, false));
    // 外框底色取原版面板 (0,1) 的像素（夾具的面板是整張索引 0x5a），地形格是原生地形圖格（索引 1）放大 6 倍。
    assert_eq!(pixel(base, 0, 0), [0x5a, 0x5a, 0x5a, 255]);
    assert_eq!(pixel(terrain, 143, 143), [1, 1, 1, 255]);
    assert_eq!(panel.native_unit.is_some(), input.hud.optional_unit.is_some());
    if let Some(native) = &panel.native_unit {
        assert_eq!(pixel(native, 70, 70), [3, 3, 3, 255], "原生單位圖格（索引 3）放大 6 倍");
    }
    // 血量只在有單位時畫在最上層，標籤與數值畫在底圖。
    let ink = |p: &Picture| p.read_pixels().as_chunks::<4>().0.iter().filter(|px| px[3] != 0).count();
    assert_eq!(ink(above) > 0, input.hud.optional_unit.is_some());
    assert!(ink(base) > 414 * 204 / 2, "底圖是不透明的外框");
}

#[test]
fn panel_pictures_are_reused_until_the_sources_change() {
    let Some(mut g) = fixture_game() else { return };
    let hud = hud_of(&mut g);
    let mut input = input_of(&g, hud);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let first = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    let again = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    assert_eq!(first, again);
    for (a, b) in [(&first.base, &again.base), (&first.above, &again.above), (&first.terrain, &again.terrain)] {
        assert!(Arc::ptr_eq(a.as_ref().unwrap(), b.as_ref().unwrap()), "沒變就沿用同一個 Arc（外殼不重傳貼圖）");
    }
    // 地形控制位元組決定攻防數值：改了就重畫底圖，地形格的內容沒變所以仍沿用。
    input.hud.terrain_control = 4;
    let changed = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    assert!(!Arc::ptr_eq(first.base.as_ref().unwrap(), changed.base.as_ref().unwrap()));
    assert!(Arc::ptr_eq(first.terrain.as_ref().unwrap(), changed.terrain.as_ref().unwrap()));
    // 閘門關著回 `None`；沒有字型也是 `None`（Go 的 `nil, nil`）。
    input.hud.display_gate_b = false;
    assert!(g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().is_none());
    input.hud.display_gate_b = true;
    let mut no_font = fixture_game().unwrap();
    no_font.font = None;
    assert!(no_font.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().is_none());
    // 地形圖格不存在是錯誤，不畫近似圖。
    input.hud.terrain_descriptor = 99;
    assert!(g.prepare_modern_hd_map_hud_panel(&input, &palette, None).is_err());
}

#[test]
fn panel_art_follows_unit_health_and_clearing_only_touches_the_panel_area() {
    let Some(mut g) = fixture_game() else { return };
    let hud = hud_of(&mut g);
    let mut input = input_of(&g, hud);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let Some(current) = input.hud.optional_unit.map(|unit| unit.current) else { return };
    let a = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    input.hud.optional_unit.as_mut().unwrap().current = if current == 321 { 123 } else { 321 };
    let b = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    assert!(!Arc::ptr_eq(a.above.as_ref().unwrap(), b.above.as_ref().unwrap()), "血量改了就重畫最上層");
    // 清除：面板範圍（除以 6）的介面像素變透明，範圍外不動。
    let mut ui = Picture::new_image(320, 200);
    ui.fill(ColorRgba { r: 9, g: 9, b: 9, a: 255 });
    clear_modern_hd_hud_panel_pixels(&mut ui, Some(&a));
    let r = a.rect;
    assert_eq!(pixel(&ui, r.min.x / 6, r.min.y / 6), [0; 4]);
    assert_eq!(pixel(&ui, r.max.x / 6 - 1, r.max.y / 6 - 1), [0; 4]);
    assert_eq!(pixel(&ui, r.min.x / 6 - 1, r.min.y / 6), [9, 9, 9, 255]);
    assert_eq!(pixel(&ui, r.max.x / 6, r.max.y / 6 - 1), [9, 9, 9, 255]);
    let mut untouched = ui.clone();
    clear_modern_hd_hud_panel_pixels(&mut untouched, None);
    assert_eq!(untouched, ui);
}

#[test]
fn hud_unit_patch_needs_the_theme_and_is_cleared_from_the_ui_plane() {
    let Some(mut g) = fixture_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let hud = hud_of(&mut g);
    let input = input_of(&g, hud);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    if input.hud.optional_unit.is_none() {
        return;
    }
    assert!(g.prepare_modern_hd_map_hud_unit(&input, &palette, None).is_err(), "沒有主題不畫近似圖");
    let theme = hd_theme();
    let patch = g.prepare_modern_hd_map_hud_unit(&input, &palette, Some(&theme)).unwrap().expect("群組 7 有像素");
    let layout = fdicon::native_map_hud_layout_for(input.hud.anchor_x, fdicon::NATIVE_MAP_STRIDE).unwrap();
    let (x, y) = (layout.unit % 456 + 4, layout.unit / 456 + 4);
    assert_eq!(patch.unit.rect, rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6));
    assert_eq!(patch.unit.group, 7);
    for image in [&patch.base, &patch.above] {
        let image = image.as_ref().unwrap();
        assert_eq!((image.width, image.height), (24, 24));
    }
    // 圖片尺寸不是 144×144 就拒收。
    let mut wrong = theme.clone();
    wrong.map_sprites_hd.get_mut(&7).unwrap()[1] = Some(Arc::new(Picture::new_image(72, 72)));
    wrong.map_sprites_hd.get_mut(&7).unwrap()[0] = Some(Arc::new(Picture::new_image(72, 72)));
    assert!(g.prepare_modern_hd_map_hud_unit(&input, &palette, Some(&wrong)).is_err());

    // 補到畫格上：介面層補丁範圍變透明，列震動把補丁上移 `row` 個原生像素；原版介面沒有面板。
    let mut frame = ModernHDMapFrame { ui: Some(Arc::new(solid(320, 200, [9, 9, 9, 255]))), ..Default::default() };
    g.apply_modern_hd_map_hud(&mut frame, &input, &palette, &theme, Some(1)).unwrap();
    assert!(frame.hud_panel.is_none());
    let shifted = frame.hud_unit.as_ref().unwrap().unit.rect;
    assert_eq!(shifted, rect_add(patch.unit.rect, Point { x: 0, y: -6 }));
    let ui = frame.ui.as_ref().unwrap();
    assert_eq!(pixel(ui, shifted.min.x / 6, shifted.min.y / 6), [0; 4]);
    assert_eq!(pixel(ui, 0, 0), [9, 9, 9, 255]);
}

fn solid(width: i64, height: i64, rgba: [u8; 4]) -> Picture {
    Picture::from_nrgba(width, height, &rgba.repeat((width * height) as usize))
}

#[test]
fn independent_hud_layer_follows_the_go_conditions_and_is_cached() {
    let Some(mut g) = fixture_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let hud = hud_of(&mut g);
    let input = input_of(&g, hud);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let panel = g.prepare_modern_hd_map_hud_panel(&input, &palette, None).unwrap().unwrap();
    g.native_interface_hud = Some(panel.clone());
    g.native_interface_hud_visible = true;
    let hud_layers = |g: &Game| {
        g.window_layers().into_iter().filter(|l| (l.image.width, l.image.height) == (1920, 1200)).collect::<Vec<_>>()
    };
    let layers = hud_layers(&g);
    assert_eq!(layers.len(), 1);
    let layer = &layers[0];
    assert_eq!((layer.rect, layer.band, layer.source), (rect(0, 0, 640, 400), WindowLayerBand::BelowPortrait, None));
    // 圖層是 1920×1200 的世界圖：面板範圍內是面板底圖，範圍外透明。
    assert_eq!(pixel(&layer.image, panel.rect.min.x, panel.rect.min.y), [0x5a, 0x5a, 0x5a, 255]);
    assert_eq!(pixel(&layer.image, panel.rect.min.x - 1, panel.rect.min.y), [0; 4]);
    assert!(Arc::ptr_eq(&layer.image, &hud_layers(&g)[0].image), "面板沒變就沿用同一張圖");
    // Go `drawIndependentInterfaceHUD` 的條件：看得見、沒有 HD 美術、HD 介面、沒有說明或蓋住的面板與對白。
    let blocked = |edit: &dyn Fn(&mut Game)| {
        let mut other = fixture_game().unwrap();
        other.interface_mode = PLAYER_INTERFACE_HD.into();
        other.native_interface_hud = Some(panel.clone());
        other.native_interface_hud_visible = true;
        edit(&mut other);
        assert!(hud_layers(&other).is_empty());
    };
    blocked(&|g| g.native_interface_hud_visible = false);
    blocked(&|g| g.help_visible = true);
    blocked(&|g| g.native_full_dac_white = true);
    blocked(&|g| g.native_full_dac_black = true);
    blocked(&|g| g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into());
    blocked(&|g| g.modern_story_portraits = Some(ModernStoryPortraitSet::default()));
    blocked(&|g| g.native_interface_hud = None);
}

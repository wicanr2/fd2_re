//! R6 開關前：0x22253 單位登場的 HD 幀測試。
//!
//! Go 對應：`modern_hd_unit_present_test.go`（`CountsUseExplicitWorkOffset`、`FrozenFramesAndNativeControl`、
//! `RejectsBeforePublication`、`StagesPendingLegsAtomically`、`LegacyEffectAndLinearRowWrap`）。Go 的 `applyTheme` 在 Rust 是
//! [`Game::stage_modern_hd_jobs`]（`modern_hd_restage.rs`）；`applyTheme` 的主題暫時安裝由 `apply_theme` 測具重現。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::modern_hd_restage::tests::apply_theme;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

/// 20×15 合成地圖，三個單位：(0,0)、(5,5)、(6,5)；鏡頭 (4,3)，可見游標 (6,4)（Go `completeNativeUnitPresentGame`）。
pub(crate) fn unit_present_game(theme: Option<ModernStoryPortraitSet>, appear: bool) -> Game {
    let (mut assets, mut field, mut state) = complete_native_map_frame_fixture();
    (field.w, field.h) = (20, 15);
    field.tiles = vec![0; 20 * 15];
    field.native_tile_blit_modes = vec![0xff; 20 * 15];
    (state.w, state.h) = (field.w, field.h);
    state.native_tile_blit_modes = field.native_tile_blit_modes.clone();
    state
        .materialize_native_map_view_state(battle::NativeMapViewState {
            camera_x: 4,
            camera_y: 3,
            cursor_x: 10,
            cursor_y: 7,
            visible_cursor_x: 6,
            visible_cursor_y: 4,
        })
        .expect("view state");
    for i in 0..2 {
        let mut clone = state.units[0].clone();
        (clone.map_selector_slot, clone.has_map_selector_slot) = (0, false);
        (clone.native_map_presentation, clone.has_native_map_presentation) = (Default::default(), false);
        (clone.x, clone.y) = (5 + i, 5);
        state.append_native_map_selector_batch(vec![clone]).expect("selector batch");
    }
    if appear {
        assert!(state.units[1].set_native_map_coordinates_raw(255, 255), "off-map fixture failed");
    }
    for (table, lut) in assets.luts.iter_mut().enumerate() {
        for (value, entry) in lut.iter_mut().enumerate() {
            *entry = ((value + table + 1) & 0xff) as u8;
        }
    }
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        cam_x: 4.0 * 24.0,
        cam_y: 3.0 * 24.0,
        shot_path: String::from("unit-present-test"),
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g.compose_native_map_frame().expect("compose");
    g
}

/// Go `unitPresentHDTestGame` 的主題：每個單位圖是一張帶透明邊的 144×144，`declared` 時 FDOTHER #6 的 114 到 124 宣告 HD 重繪。
fn theme(g: &Game, declared: bool) -> ModernStoryPortraitSet {
    let mut set = hd_theme(125);
    let mut picture = Picture::new_image(144, 144);
    let data = picture.pixels_mut();
    for y in 18..144usize {
        for x in 24..120usize {
            data[(y * 144 + x) * 4..(y * 144 + x) * 4 + 4].copy_from_slice(&[90, 180, 230, 255]);
        }
    }
    let picture = Arc::new(picture);
    for frames in set.map_sprites_hd.values_mut() {
        frames.iter_mut().for_each(|frame| *frame = Some(picture.clone()));
    }
    if declared {
        let assets = g.native_map_assets.as_ref().unwrap();
        let mut bank = ModernMapOverlayHDResource::default();
        for index in 114..=124i64 {
            let entry = &assets.fdother6[index as usize];
            let (w, h) = (entry.width * 6, entry.height * 6);
            bank.frames.insert(
                index,
                Rgba { pix: [230, 90, 40, 255].repeat((w * h) as usize), stride: w * 4, rect: rect(0, 0, w, h) },
            );
            bank.native.insert(index, modern_lmi_hd_description(index, entry));
        }
        set.map_effects = Some(bank);
    }
    set
}

fn game(top: bool, appear: bool, declared: bool) -> (Game, campaign::NativeUnitPresent) {
    let mut g = unit_present_game(None, appear);
    g.native_rng_state = 7;
    g.native_map_dac = Vec::new();
    let set = theme(&g, declared);
    g.modern_theme_epoch = 1;
    g.modern_story_portraits = Some(set);
    let y = if top { 3 } else { 5 };
    let mut spec =
        campaign::NativeUnitPresent { slot: 1, new_x: 255, new_y: 255, visual_x: 8, visual_y: y, ..Default::default() };
    if appear {
        (spec.new_x, spec.new_y) = (8, y);
    }
    (g, spec)
}

fn snapshot(g: &Game) -> (Vec<battle::Unit>, u16) {
    (g.st.as_ref().unwrap().units.clone(), g.native_rng_state)
}

/// Go `TestModernHDUnitPresentCountsUseExplicitWorkOffset`：放射計數以明確的工作位移算，與獨立重寫的幾何逐格相同。
#[test]
fn counts_use_explicit_work_offset() {
    let pass = fdother::native_unit_present_lut_pass(156, 111, 37).unwrap();
    let inside = |x: i64, y: i64, cx: i64, cy: i64, radius: i64, scale: i64, first: i64, last: i64, width: i64| {
        let dy = (cy - y).abs();
        if y < first || y >= last || dy >= radius {
            return false;
        }
        let span = (((radius * radius - dy * dy) as f64).sqrt() * scale as f64 / 10.0) as i64;
        x >= 0 && x < width && x >= cx - span && x < cx + span
    };
    for offset in [0, UNIT_PRESENT_HD_BASE] {
        let (tc, oc) = modern_hd_radial_counts(&pass, offset).unwrap();
        for y in 0..192i64 {
            for x in 0..312i64 {
                let index = UNIT_PRESENT_HD_BASE + y * 456 + x - offset;
                let (xx, yy) = (index % 456, index / 456);
                let (a, b, c) = (pass.first_radial, pass.second_radial, pass.final_rect);
                let one = inside(xx, yy, a.center_x, a.center_y, a.radius, a.scale, a.start_y, a.end_y, a.clip_width);
                let two = inside(xx, yy, b.center_x, b.center_y, b.radius, b.scale, b.start_y, b.end_y, b.clip_width);
                let three = xx >= 0
                    && xx < c.clip_width
                    && xx >= c.center_x - c.horizontal_radius
                    && xx < c.center_x + c.horizontal_radius
                    && yy >= c.start_y
                    && yy < c.end_y;
                let (mut terrain, mut objects) = (0u8, 0u8);
                if one {
                    terrain += 1;
                }
                if two {
                    terrain += 1;
                    objects += 1;
                }
                if three {
                    terrain += 1;
                    objects += 1;
                }
                assert!(
                    heal_hd_count_at(&tc, x, y) == terrain && heal_hd_count_at(&oc, x, y) == objects,
                    "offset {offset:x} mask at {x},{y}"
                );
            }
        }
    }
}

/// Go `TestModernHDUnitPresentFrozenFramesAndNativeControl`：HD 準備不改原生製作、單位與亂數；視覺錨點與 LUT 游標不混用；
/// 整場走完原生狀態與沒有主題的對照逐格相同。
#[test]
fn frozen_frames_and_native_control() {
    for top in [false, true] {
        for appear in [false, true] {
            let (mut hd, spec) = game(top, appear, true);
            let mut native = unit_present_game(None, appear);
            native.native_rng_state = 7;
            native.native_map_dac = Vec::new();
            let units = snapshot(&hd);
            hd.start_native_unit_present(&spec, None).unwrap();
            native.start_native_unit_present(&spec, None).unwrap();
            let (j, n) = (hd.native_unit_present.as_ref().unwrap(), native.native_unit_present.as_ref().unwrap());
            let count = if top { 45 } else { 51 };
            assert_eq!(j.hd_frames.len(), count, "top={top} appear={appear}");
            assert_eq!(j.hd_theme, hd.modern_theme_token());
            assert!(n.hd_frames.is_empty() && n.hd_theme == 0, "沒有主題就沒有 HD 幀");
            assert!(
                j.mutation_at == 17
                    && j.work_frames == n.work_frames
                    && j.vga_frames == n.vga_frames
                    && j.waits == n.waits
            );
            assert_eq!(units, snapshot(&hd), "預備改了單位或亂數");
            let origin = j.hd_frames[0].terrain.last().unwrap().rect.min;
            assert_eq!(
                (origin.x, origin.y),
                // 視窗相對座標加 HD 世界的視窗原點 24（原版 (4,4)）。
                ((spec.visual_x - 4) * 144 + 24, ((spec.visual_y - 3) * 24 + 1) * 6 + 24),
                "視覺錨點"
            );
            assert_eq!(j.hd_source.as_ref().unwrap().cursor, (6, 4), "LUT 游標");
            for (i, frame) in j.hd_frames.iter().enumerate() {
                assert!(frame.hud_unit.is_none() && frame.range.is_none(), "單位登場帶了 HUD");
                assert!(rect_empty(&frame.viewport) || frame.viewport == modern_hd_map_viewport(), "第 {i} 張的視窗");
                if i >= 17 && i < count - 10 {
                    assert_eq!(frame.overlays.len() as i64, i as i64 - 16, "條帶前綴少了完成的列");
                }
            }
            for i in 0..count {
                for g in [&mut hd, &mut native] {
                    let j = g.native_unit_present.as_mut().unwrap();
                    (j.drawn, j.wait) = (true, 0);
                    g.step_native_unit_present();
                }
                assert_eq!(snapshot(&hd), snapshot(&native), "第 {i} 幀後原生狀態分歧");
                assert!(hd.native_map_work == native.native_map_work && hd.native_map_vga == native.native_map_vga);
            }
            assert!(hd.native_unit_present.is_none() && native.native_unit_present.is_none(), "擁有者沒有返回");
        }
    }
}

/// 沒有宣告 HD 圖格組的主題（舊主題）：仍有 HD 世界，地面層是原生圖格放大六倍。
#[test]
fn undeclared_effects_use_the_native_tiles_scaled_by_six() {
    let (mut g, spec) = game(true, false, false);
    g.start_native_unit_present(&spec, None).unwrap();
    let j = g.native_unit_present.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), 45);
    let ground = j.hd_frames[0].terrain.last().unwrap();
    let entry = &g.native_map_assets.as_ref().unwrap().fdother6[114];
    assert_eq!((ground.image.width, ground.image.height), (entry.width * 6, entry.height * 6));
}

/// Go `TestModernHDUnitPresentRejectsBeforePublication`：宣告不全、尺寸錯、原生畫格或暫存緩衝或凍結來源被改、HD 單位圖尺寸錯，
/// 都在換主題時整個拒絕，進行中的工作與原生狀態不變。
#[test]
fn rejects_before_publication() {
    for kind in ["partial-bank", "wrong-size", "native-source", "work-source", "typed-source", "world-size"] {
        let (mut g, spec) = game(false, false, true);
        g.start_native_unit_present(&spec, None).unwrap();
        let before_frames = g.native_unit_present.as_ref().unwrap().hd_frames.clone();
        let before_theme = g.native_unit_present.as_ref().unwrap().hd_theme;
        let units = snapshot(&g);
        let (work, vga) = (g.native_map_work.clone(), g.native_map_vga.clone());
        let group = g.native_unit_present.as_ref().unwrap().hd_source.as_ref().unwrap().cursor;
        let _ = group;
        match kind {
            "partial-bank" => {
                g.modern_story_portraits.as_mut().unwrap().map_effects.as_mut().unwrap().frames.remove(&117);
            }
            "wrong-size" => {
                let bank = g.modern_story_portraits.as_mut().unwrap().map_effects.as_mut().unwrap();
                bank.frames.insert(117, Rgba { pix: vec![0; 4], stride: 4, rect: rect(0, 0, 1, 1) });
            }
            "native-source" => g.native_unit_present.as_mut().unwrap().vga_frames[20][7] ^= 1,
            "work-source" => g.native_unit_present.as_mut().unwrap().work_frames[20][10] ^= 1,
            "typed-source" => g.native_unit_present.as_mut().unwrap().hd_source.as_mut().unwrap().cursor.0 += 1,
            _ => {
                let plans = {
                    let assets = g.native_map_assets.as_ref().unwrap();
                    g.native_unit_present
                        .as_ref()
                        .unwrap()
                        .hd_source
                        .as_ref()
                        .unwrap()
                        .before
                        .with_input(assets, |input| {
                            build_modern_hd_map_unit_plan(
                                &input.frame,
                                UNIT_PRESENT_HD_BASE,
                                &g.modern_story_portraits.as_ref().unwrap().map_sprites_hd,
                            )
                        })
                        .unwrap()
                };
                let unit = plans.first().expect("夾具視窗內有單位");
                let set = g.modern_story_portraits.as_mut().unwrap();
                set.map_sprites_hd.get_mut(&unit.group).unwrap()[unit.frame as usize] =
                    Some(Arc::new(Picture::new_image(24, 24)));
            }
        }
        assert!(g.stage_modern_hd_unit_present().is_err(), "{kind}: invalid source admitted");
        let j = g.native_unit_present.as_ref().unwrap();
        assert!(
            j.hd_theme == before_theme && Arc::ptr_eq(&j.hd_frames[0], &before_frames[0]),
            "{kind}: rejection published"
        );
        assert!(
            units == snapshot(&g) && work == g.native_map_work && vga == g.native_map_vga,
            "{kind}: rejection mutated"
        );
    }
}

/// Go `TestModernHDUnitPresentStagesPendingLegsAtomically`：修飾演出排隊的重定位工作（含下一段）、對焦工作排隊的登場工作，
/// 換主題時一起準備；下一段壞了整個拒絕；關 F2 全部清空；再開 F2 全部一起回來。
#[test]
fn stages_pending_legs_atomically() {
    let (mut g, spec) = game(false, false, true);
    let build = |g: &Game| {
        g.build_native_unit_present_job(&spec, g.st.as_ref(), &g.native_map_work, &g.native_map_vga, None).unwrap()
    };
    let (mut a, b, c) = (build(&g), build(&g), build(&g));
    let token = g.modern_theme_token();
    assert!(a.hd_theme == token && b.hd_frames.len() == 51);
    a.hd_next = Some(Box::new(b));
    g.native_modifier_presentation =
        Some(NativeCommandModifierPresentationJob { unit_present: Some(a), ..Default::default() });
    g.focus_job = Some(FocusUnitJob { unit_present: Some(c), ..Default::default() });
    // 下一段的原生畫格被改：整個拒絕，沒有任何一段發布。
    fn next(g: &mut Game) -> &mut NativeUnitPresentJob {
        g.native_modifier_presentation.as_mut().unwrap().unit_present.as_mut().unwrap().hd_next.as_deref_mut().unwrap()
    }
    next(&mut g).vga_frames[10][40] ^= 1;
    assert!(g.stage_modern_hd_unit_present().is_err(), "壞的下一段沒有被預檢");
    next(&mut g).vga_frames[10][40] ^= 1;
    // 關 F2：全部清空。
    apply_theme(&mut g, None).unwrap();
    let frames = |g: &Game| {
        let a = g.native_modifier_presentation.as_ref().unwrap().unit_present.as_ref().unwrap();
        (
            a.hd_frames.len(),
            a.hd_next.as_ref().unwrap().hd_frames.len(),
            g.focus_job.as_ref().unwrap().unit_present.as_ref().unwrap().hd_frames.len(),
        )
    };
    assert_eq!(frames(&g), (0, 0, 0), "原生切換後還留著排隊的 HD 幀");
    // 再開 F2：三個一起回來，主題序號是新的。
    let again = theme(&g, true);
    apply_theme(&mut g, Some(again)).unwrap();
    assert_eq!(frames(&g), (51, 51, 51), "排隊的各段沒有一起還原");
    let token = g.modern_theme_token();
    let a = g.native_modifier_presentation.as_ref().unwrap().unit_present.as_ref().unwrap();
    assert!(a.hd_theme == token && a.hd_next.as_ref().unwrap().hd_theme == token);
}

/// 演出進行中開 F2、換主題、關 F2、開 F11 與關 F11：下一次繪製畫新主題的 HD 幀（沒有主題就畫原生畫格）；同一個主題只換介面
/// 時沿用已準備好的幀（Go 的 `hdCached`）。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_present() {
    let (mut g, spec) = game(false, false, true);
    let set = g.modern_story_portraits.take().unwrap();
    g.modern_theme_epoch = 0;
    g.start_native_unit_present(&spec, None).unwrap();
    assert!(g.native_unit_present.as_ref().unwrap().hd_frames.is_empty(), "沒有主題就沒有 HD 幀");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    // 沒有主題：畫原生畫格。
    assert!(g.draw_native_unit_present(Some(&mut screen)));
    assert!(!g.modern_hd_world_visible);
    // 開 F2。
    apply_theme(&mut g, Some(set.clone())).unwrap();
    let j = g.native_unit_present.as_ref().unwrap();
    assert_eq!((j.hd_frames.len(), j.hd_theme), (51, g.modern_theme_token()));
    let first = j.hd_frames[0].clone();
    g.native_unit_present.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_unit_present(Some(&mut screen)));
    assert!(g.modern_hd_world_visible && g.native_unit_present.as_ref().unwrap().drawn);
    // 開 F11（同一個主題）：沿用同一批幀。
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let publish = g.stage_modern_hd_unit_present().unwrap();
    publish(&mut g);
    assert!(Arc::ptr_eq(&g.native_unit_present.as_ref().unwrap().hd_frames[0], &first), "換介面重做了整組幀");
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    // 換另一個主題：新序號，重新準備（不是舊的幀）。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(set)).unwrap();
    let j = g.native_unit_present.as_ref().unwrap();
    assert_ne!(j.hd_theme, before);
    assert_eq!(j.hd_theme, g.modern_theme_token());
    assert!(!Arc::ptr_eq(&j.hd_frames[0], &first), "換主題沒有重新準備");
    // 關 F2：回原生畫格。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_unit_present.as_ref().unwrap().hd_frames.is_empty());
    g.modern_hd_world_visible = false;
    g.native_unit_present.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_unit_present(Some(&mut screen)));
    assert!(!g.modern_hd_world_visible, "關掉 F2 後還在畫 HD 世界");
}

/// 主題建立之後才換的演出（主題序號不符）畫原生畫格，不畫過期的 HD 世界。
#[test]
fn a_stale_theme_token_draws_the_native_frame() {
    let (mut g, spec) = game(true, false, false);
    g.start_native_unit_present(&spec, None).unwrap();
    g.modern_theme_epoch += 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_unit_present(Some(&mut screen)));
    assert!(!g.modern_hd_world_visible);
}

/// Go `TestModernHDUnitPresentLegacyEffectAndLinearRowWrap`：條帶的來源列可以跨過 320 位元組的目的列寬，不裁切也不加寬。
#[test]
fn linear_row_wrap_keeps_both_segments() {
    let (mut g, spec) = game(true, false, false);
    g.start_native_unit_present(&spec, None).unwrap();
    assert_eq!(g.native_unit_present.as_ref().unwrap().hd_frames.len(), 45, "舊主題失去 HD 世界");
    let mut background = Picture::new_image(320, 200);
    let data = background.pixels_mut();
    for y in 0..200usize {
        for x in 0..320usize {
            data[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[x as u8, y as u8, 90, 255]);
        }
    }
    let frame = ModernHDMapFrame {
        background: Some(Arc::new(background)),
        ui: Some(Arc::new(Picture::new_image(320, 200))),
        ..Default::default()
    };
    let layout = indexedmap::NativeUnitPresentStripLayout {
        work_offset: UNIT_PRESENT_HD_BASE + 20 * 456 + 10,
        vga_offset: 30 * 320 + 312,
        rows: 2,
    };
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let rows = unit_present_hd_strip_rows(
        &frame,
        &layout,
        &vec![0; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize],
        &palette,
    )
    .unwrap();
    assert!(rows.len() == 2 && rows[0].len() == 2);
    assert_eq!(rows[0][0].rect, rect(1872, 180, 1920, 186), "VGA 位元組換行被裁切或加寬");
    assert_eq!(rows[0][1].rect, rect(0, 186, 96, 192));
    // 換行段的來源是視窗相對 (18,20)，在 VGA (4,4) 起的視窗裡是 (22,24)。
    assert_eq!(rows[0][1].image.as_ref().unwrap().read_pixels()[..4], [22, 24, 90, 255], "換行段取錯來源位移");
}

/// 條帶的光柵化拒絕帶介面、單位、範圍層、HUD 與覆蓋層的來源，底圖與透明介面照原順序疊成預乘 alpha。
#[test]
fn raster_region_rejects_ui_planes_and_composes_premultiplied_layers() {
    let mut background = Picture::new_image(320, 200);
    background.pixels_mut().chunks_mut(4).for_each(|p| p.copy_from_slice(&[10, 20, 30, 255]));
    let mut frame = ModernHDMapFrame {
        background: Some(Arc::new(background)),
        ui: Some(Arc::new(Picture::new_image(320, 200))),
        ..Default::default()
    };
    // 光柵化範圍限在 HD 世界的視窗 (24,24)..(1896,1176)。
    let region = rect(30, 30, 42, 36);
    let mut out = raster_unit_present_hd_region(&frame, region).unwrap();
    assert_eq!(out.at(30, 30), [10, 20, 30, 255]);
    assert_eq!(raster_unit_present_hd_region(&frame, rect(0, 0, 24, 24)).unwrap().region.max.x, 24, "視窗外沒有內容");
    // 半透明的地形圖格疊在底圖上：預乘值加上底圖乘上剩餘 alpha。
    let mut tile = Picture::new_image(1, 1);
    tile.pixels_mut().copy_from_slice(&[100, 0, 0, 128]);
    frame.terrain.push(ModernHDTerrainDraw {
        image: Arc::new(tile),
        rect: rect(30, 30, 36, 36),
        frame: 0,
        work_offset: 0,
        scale_to_rect: false,
    });
    out = raster_unit_present_hd_region(&frame, region).unwrap();
    assert_eq!(out.at(30, 30), [105, 10, 15, 255]);
    assert_eq!(out.at(36, 30), [10, 20, 30, 255], "圖格外沒有被改");
    // 介面層有像素、有單位或覆蓋層：失敗即關閉。
    let mut ui = Picture::new_image(320, 200);
    ui.pixels_mut()[3] = 1;
    let with_ui = ModernHDMapFrame { ui: Some(Arc::new(ui)), ..frame.clone() };
    assert!(raster_unit_present_hd_region(&with_ui, region).is_err());
    let mut with_overlay = frame.clone();
    with_overlay.overlays.push(ModernHDMapOverlayDraw::default());
    assert!(raster_unit_present_hd_region(&with_overlay, region).is_err());
    let mut with_unit = frame.clone();
    with_unit.units.push(ModernHDMapUnitDraw::default());
    assert!(raster_unit_present_hd_region(&with_unit, region).is_err());
}

/// 正式 HD 圖包加第一章 map0 的真實素材：單位登場（出現）的每一幀都畫得出來，量準備與每格繪製的時間。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_unit_present_draws_every_frame_and_restages_in_hd() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    let (slot, x, y) = {
        let st = g.st.as_ref().unwrap();
        let slot = st.units.iter().position(|unit| unit.has_native_map_presentation).expect("map0 有單位");
        (slot as i64, st.units[slot].x, st.units[slot].y)
    };
    let spec =
        campaign::NativeUnitPresent { slot, new_x: 255, new_y: 255, visual_x: x, visual_y: y, ..Default::default() };
    // 原版建立：演出途中才開 F2（正式主題）。
    g.start_native_unit_present(&spec, None).unwrap_or_else(|err| panic!("{}", err.message()));
    let before = g.native_unit_present.as_ref().unwrap().vga_frames.len();
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(real_theme_set())).unwrap_or_else(|err| panic!("{}", err.message()));
    let restaged = started.elapsed();
    let j = g.native_unit_present.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), before);
    let mut seen = std::collections::HashSet::new();
    let bytes: usize = j
        .hd_frames
        .iter()
        .flat_map(|frame| frame.terrain.iter().map(|t| &t.image).chain(frame.foreground.iter().map(|f| &f.image)))
        .filter(|image| seen.insert(Arc::as_ptr(image)))
        .map(|image| image.pix.len())
        .sum();
    eprintln!(
        "單位登場 {} 張 HD 幀：演出途中開 F2 重新準備 {restaged:?}，不重複的圖 {} 張共 {} MB",
        j.hd_frames.len(),
        seen.len(),
        bytes >> 20
    );
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for index in [0, 11, 16, 17, 30, before as i64 - 1] {
        g.native_unit_present.as_mut().unwrap().frame = index;
        g.frame += 1;
        let drawing = std::time::Instant::now();
        assert!(g.draw_native_unit_present(Some(&mut screen)), "第 {index} 幀：{}", g.load_err);
        eprintln!("單位登場第 {index} 幀畫一幀：{:?}", drawing.elapsed());
    }
    // 關 F2 再開 F11：同一批幀不重做（沒有主題時沒有 HD 幀）。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_unit_present.as_ref().unwrap().hd_frames.is_empty());
}

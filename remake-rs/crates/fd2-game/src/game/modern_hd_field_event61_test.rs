//! #332 第二片：事件 61 的 HD 呈現測試。
//!
//! Go 對應：`modern_hd_field_event61_test.go`（`TestModernHDFieldEvent61PreservesEveryNativeWriteAndClock` 的幀與覆蓋層
//! 檢查、`...RejectsChangedSourcesBeforeThemePublish` 的來源改變）。Go 的兩個測試要整條第 26 章戰役與 `applyTheme`
//! 階段式發布；Rust 以第一章夾具（`complete_native_map_frame_fixture`）加合成的 59 幀驗同一批事實，整條事件的原版路徑由
//! `native_field_event61_test.rs`（子行程、完整戰役）涵蓋。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;
use crate::test_support::cjk_font_available;

fn game(theme: Option<ModernStoryPortraitSet>, interface_hd: bool) -> Game {
    let (mut assets, field, state) = complete_native_map_frame_fixture();
    // 灰階斜坡的 DAC：全部同色的調色盤分不出各幀的補丁。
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
        font: if interface_hd && cjk_font_available() { load_font() } else { None },
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    if interface_hd {
        g.interface_mode = PLAYER_INTERFACE_HD.into();
    }
    g.compose_native_map_frame().expect("原生穩定畫格");
    g
}

fn plan() -> battle::NativeFieldEvent61Plan {
    let mut plan = battle::NativeFieldEvent61Plan::default();
    plan.presentation = battle::NativeFieldPresentation {
        archive: "FDOTHER.DAT".into(),
        resource: 45,
        frames: 59,
        destination_offset: 48356,
        stride: 320,
        transparent: -1,
        delay_ticks: 2,
        ..Default::default()
    };
    plan
}

/// 59 幀的累積畫面：每一幀只在 8×2 的目的矩形寫新值（與 FDOTHER #45 的 `BlitAt` 相同的範圍）。
fn frames(g: &Game) -> Vec<Vec<u8>> {
    let mut current = g.native_map_vga.clone();
    (0..59u8)
        .map(|i| {
            for y in 151..153usize {
                for x in 36..44usize {
                    current[y * 320 + x] = 100 + i + (x as u8 - 36) + (y as u8 - 151) * 8;
                }
            }
            current.clone()
        })
        .collect()
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

/// 每一幀是凍結的穩定 HD 世界加一塊 48×12 的覆蓋層，覆蓋層取原生幀 8×2 位元組的色盤色放大 6 倍。
#[test]
fn every_frame_is_the_frozen_world_with_the_native_write_patch() {
    let g = game(Some(hd_theme(125)), false);
    let frames = frames(&g);
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames).unwrap().expect("HD 地圖人物開著");
    assert_eq!(hd.frames.len(), 59);
    assert_eq!(hd.theme, g.modern_theme_token());
    assert!(hd.native_hud.is_none(), "HD 美術開著時不留原版畫格的 HUD");
    let steady = g.freeze_modern_hd_steady_world(&g.native_map_vga).unwrap();
    let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&g.native_map_dac).unwrap());
    for (i, frame) in hd.frames.iter().enumerate() {
        let patch = frame.overlays.last().unwrap();
        assert_eq!(patch.rect, rect(216, 906, 264, 918), "第 {i} 幀的覆蓋層位置");
        assert_eq!(patch.entry, i as i64);
        assert!(frame.overlays_above_ui);
        let image = patch.image.as_ref().unwrap();
        assert_eq!((image.width, image.height), (48, 12));
        for y in 0..12 {
            for x in 0..48 {
                let c = palette[usize::from(frames[i][(151 + y / 6) * 320 + 36 + x / 6])];
                assert_eq!(pixel(image, x as i64, y as i64), [c.r, c.g, c.b, c.a], "第 {i} 幀覆蓋層 ({x},{y})");
            }
        }
        // 覆蓋層之外與凍結的穩定世界相同。
        let mut bare = (**frame).clone();
        bare.overlays.pop();
        assert_eq!(bare, *steady, "第 {i} 幀改了穩定世界");
    }
}

/// 沒有主題、主題沒有 HD 地圖人物、介面不是 HD：沒有 HD 呈現，原版事件不受影響。
#[test]
fn no_hd_presentation_without_hd_art_or_interface() {
    for g in [game(None, false), game(Some(ModernStoryPortraitSet::default()), false)] {
        assert_eq!(g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap(), None);
    }
}

/// Go `TestModernHDFieldEvent61RejectsChangedSourcesBeforeThemePublish`：任何一項來源不符都不發布。
#[test]
fn changed_sources_are_rejected() {
    let g = game(Some(hd_theme(125)), false);
    let good = frames(&g);
    let reject = |plan: battle::NativeFieldEvent61Plan, frames: &[Vec<u8>], want: &str| {
        let err = g.prepare_modern_hd_field_event61(&plan, frames).unwrap_err();
        assert!(err.message().contains(want), "want {want:?}, got {:?}", err.message());
    };
    // 時程常數。
    type Change = fn(&mut battle::NativeFieldPresentation);
    let changes: [Change; 6] = [
        |p| p.delay_ticks += 1,
        |p| p.frames = 58,
        |p| p.resource = 44,
        |p| p.stride = 456,
        |p| p.destination_offset += 1,
        |p| p.transparent = 0,
    ];
    for change in changes {
        let mut changed = plan();
        change(&mut changed.presentation);
        reject(changed, &good, "native schedule changed");
    }
    reject(plan(), &good[..58], "native schedule changed");
    // 幀本身：長度不對、8×2 矩形外有寫入。
    let mut short = good.clone();
    short[3].pop();
    reject(plan(), &short, "native frame changed");
    let mut outside = good.clone();
    outside[0][0] ^= 1;
    reject(plan(), &outside, "write outside source rectangle");
    let mut edge = good.clone();
    edge[10][151 * 320 + 44] ^= 1;
    reject(plan(), &edge, "write outside source rectangle");
    // 穩定世界與原生畫格不同、或根本沒有。
    let mut other = game(Some(hd_theme(125)), false);
    other.native_map_vga[0] ^= 1;
    let err = other.prepare_modern_hd_field_event61(&plan(), &frames(&other)).unwrap_err();
    assert!(err.message().contains("typed input differs from frozen VGA snapshot"), "{}", err.message());
    let mut bare = game(Some(hd_theme(125)), false);
    bare.native_map_hd_steady = None;
    assert!(bare.prepare_modern_hd_field_event61(&plan(), &frames(&bare)).is_err());
    // 只有部分 HD 人物。
    let partial = game(Some(hd_theme(124)), false);
    let err = partial.prepare_modern_hd_field_event61(&plan(), &frames(&partial)).unwrap_err();
    assert!(err.message().contains("incomplete world"), "{}", err.message());
}

/// 原版美術加 HD 介面：HUD 面板就是 `compose_native_map_frame` 剛存下的那個，原生幀照原樣畫。
#[test]
fn original_art_with_the_hd_interface_keeps_the_composed_hud_panel() {
    let g = game(None, true);
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap().expect("HD 介面開著");
    assert!(hd.frames.is_empty() && hd.theme == 0);
    assert_eq!(hd.native_hud, g.native_interface_hud);
    if cjk_font_available() {
        assert!(hd.native_hud.is_some(), "夾具的兩個顯示閘門都開著");
    }
    // 原版美術且介面不是 HD：沒有任何 HD 呈現。
    let plain = game(None, false);
    assert_eq!(plain.prepare_modern_hd_field_event61(&plan(), &frames(&plain)).unwrap(), None);
}

fn job_of(g: &Game, hd: Option<ModernHDFieldEvent61>) -> NativeFieldEvent61Job {
    NativeFieldEvent61Job {
        plan: plan(),
        frames: frames(g),
        hd,
        scene: g.native_map_hd_steady.clone(),
        ..Default::default()
    }
}

/// 繪製：HD 美術開著且幀屬於目前主題時畫 HD 世界；主題在建立之後才換就退回原生幀；有主題序號但缺那一幀失敗即關閉。
#[test]
fn draw_uses_the_hd_world_only_while_the_theme_is_current() {
    let mut g = game(Some(hd_theme(125)), false);
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap();
    g.native_field_event61 = Some(job_of(&g, hd));
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.native_field_event61.as_mut().unwrap().frame = 7;
    assert!(g.draw_native_field_event61(Some(&mut screen)), "{}", g.load_err);
    assert!(g.native_field_event61.as_ref().unwrap().drawn && g.modern_hd_world_visible);
    let presented = g.modern_hd_map_presented.as_ref().unwrap();
    assert_eq!(presented.overlays.last().unwrap().entry, 7);
    // 沒有畫面（呈現回報）只核對幀存在。
    g.native_field_event61.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_field_event61(None));
    assert!(g.native_field_event61.as_ref().unwrap().drawn);
    // 缺那一幀：記錄錯誤、不承認呈現。
    g.native_field_event61.as_mut().unwrap().hd.as_mut().unwrap().frames.truncate(5);
    g.native_field_event61.as_mut().unwrap().drawn = false;
    assert!(!g.draw_native_field_event61(Some(&mut screen)));
    assert_eq!(g.load_err, "modern HD event61: prepared world unavailable");
    assert!(!g.native_field_event61.as_ref().unwrap().drawn);
    // 建立之後換了主題：原生幀。
    g.load_err.clear();
    g.modern_hd_world_visible = false;
    g.modern_theme_epoch += 1;
    assert!(g.draw_native_field_event61(Some(&mut screen)));
    assert!(!g.modern_hd_world_visible && g.load_err.is_empty());
    assert!(g.native_field_event61.as_ref().unwrap().drawn);
}

/// 原版（沒有主題、介面原版）：畫格與 ACK 與沒有 HD 程式碼時相同，是原生幀配原版調色盤。
#[test]
fn native_draw_is_unchanged_without_a_theme() {
    let mut g = game(None, false);
    let job = job_of(&g, None);
    let expected = {
        let mut picture = Picture::new_image(LOGICAL_W, LOGICAL_H);
        let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
        g.present_native_class_frame_with_palette(&mut picture, &job.frames[0], &palette);
        picture
    };
    g.native_field_event61 = Some(job);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_field_event61(Some(&mut screen)));
    assert_eq!(screen, expected);
    assert!(g.native_field_event61.as_ref().unwrap().drawn && !g.modern_hd_world_visible);
    assert!(!g.native_interface_hud_visible, "介面不是 HD 時不發布 HUD");
}

/// 原版美術加 HD 介面：畫原生幀的同時發布事件建立時留住的 HUD 面板。
#[test]
fn native_draw_publishes_the_kept_hud_panel_for_the_hd_interface() {
    let mut g = game(None, true);
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap();
    let kept = hd.as_ref().and_then(|hd| hd.native_hud.clone());
    g.native_interface_hud = None;
    g.native_field_event61 = Some(job_of(&g, hd));
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_field_event61(Some(&mut screen)));
    assert_eq!(g.native_interface_hud_visible, kept.is_some());
    assert_eq!(g.native_interface_hud, kept);
}

/// 原版美術加 HD 介面：獨立介面 HUD 圖層在事件 61 進行中補畫目前幀的 8×2 個目的位元組（放大 6 倍，貼在 (216, 906)），
/// 並且隨幀改變；沒有事件時沒有這一塊（Go `drawIndependentInterfaceHUD` 的 `nativeFieldEvent61` 段）。
#[test]
fn independent_hud_layer_carries_the_event_write_patch() {
    if !cjk_font_available() {
        return;
    }
    let mut g = game(None, true);
    g.native_interface_hud_visible = true;
    assert!(g.native_interface_hud.is_some(), "夾具的 HUD 面板");
    let layer_of = |g: &Game| -> Arc<Picture> {
        g.window_layers()
            .into_iter()
            .find(|layer| layer.band == WindowLayerBand::BelowPortrait)
            .expect("HUD 圖層")
            .image
    };
    let bare = layer_of(&g);
    assert_eq!(pixel(&bare, 219, 909), [0, 0, 0, 0], "沒有事件時補丁的位置是空的");
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap();
    let palette = hd.as_ref().unwrap().palette.clone();
    g.native_field_event61 = Some(job_of(&g, hd));
    for frame in [0usize, 30] {
        g.native_field_event61.as_mut().unwrap().frame = frame as i64;
        let layer = layer_of(&g);
        // 補丁的每個原生像素放大成 6×6：(36 + x, 151 + y) 對應 (216 + 6x, 906 + 6y)。
        for (x, y) in [(0usize, 0usize), (3, 1), (7, 1)] {
            let index = g.native_field_event61.as_ref().unwrap().frames[frame][(151 + y) * 320 + 36 + x];
            let c = palette[usize::from(index)];
            let at = |dx: usize, dy: usize| pixel(&layer, (216 + 6 * x + dx) as i64, (906 + 6 * y + dy) as i64);
            assert_eq!([at(0, 0), at(5, 5)], [[c.r, c.g, c.b, c.a]; 2], "第 {frame} 幀補丁 ({x},{y})");
        }
        assert_ne!(*layer, *bare, "補丁沒有進圖層");
    }
    // 兩幀的補丁不同，快取不會沿用舊圖。
    g.native_field_event61.as_mut().unwrap().frame = 0;
    let first = layer_of(&g);
    g.native_field_event61.as_mut().unwrap().frame = 30;
    assert_ne!(*first, *layer_of(&g));
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）加第一章 map0 的原版素材：59 幀的 HD 世界（帶 HD 地形）畫得出來。
/// 另需原版 FLAME2 與分離素材包。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_event61_draws_the_frozen_world_with_the_patch() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("原生穩定畫格");
    let hd = g.prepare_modern_hd_field_event61(&plan(), &frames(&g)).unwrap_or_else(|err| panic!("{}", err.message()));
    assert_eq!(hd.as_ref().map(|hd| hd.frames.len()), Some(59));
    assert!(!hd.as_ref().unwrap().frames[0].terrain.is_empty(), "凍結的世界帶 HD 地形");
    g.native_field_event61 = Some(job_of(&g, hd));
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for frame in [0, 29, 58] {
        g.native_field_event61.as_mut().unwrap().frame = frame;
        g.frame += 1;
        assert!(g.draw_native_field_event61(Some(&mut screen)), "第 {frame} 幀：{}", g.load_err);
        assert!(g.modern_hd_world_visible);
    }
}

/// 事件進行中開 F2、換主題、關 F2：HD 幀（凍結的穩定世界加 48×12 補丁）依新主題重新準備，補丁與一開始就帶主題準備的相同；
/// 關 F2 後畫原生幀。
#[test]
fn restage_follows_the_theme_during_the_event() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let fresh = game(Some(hd_theme(125)), false);
    let want = fresh.prepare_modern_hd_field_event61(&plan(), &frames(&fresh)).unwrap().expect("HD 幀");
    let mut g = game(None, false);
    g.native_field_event61 = Some(job_of(&g, None));
    assert!(g.native_field_event61.as_ref().unwrap().hd.is_none());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_field_event61(Some(&mut screen)) && !g.modern_hd_world_visible);
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let hd = g.native_field_event61.as_ref().unwrap().hd.clone().expect("重新準備的 HD 呈現");
    assert_eq!((hd.frames.len(), hd.theme), (59, g.modern_theme_token()));
    for (i, (frame, want)) in hd.frames.iter().zip(&want.frames).enumerate() {
        assert_eq!(frame.overlays.last(), want.overlays.last(), "第 {i} 幀的補丁");
        assert!(frame.overlays_above_ui && frame.viewport == want.viewport);
    }
    g.native_field_event61.as_mut().unwrap().frame = 7;
    g.native_field_event61.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_field_event61(Some(&mut screen)), "{}", g.load_err);
    assert!(g.modern_hd_world_visible);
    assert_eq!(g.modern_hd_map_presented.as_ref().unwrap().overlays.last().unwrap().entry, 7);
    // 換主題：序號改變，下一次繪製仍是 HD 幀。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    assert_ne!(g.native_field_event61.as_ref().unwrap().hd.as_ref().unwrap().theme, before);
    g.native_field_event61.as_mut().unwrap().drawn = false;
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_field_event61(Some(&mut screen)) && g.modern_hd_world_visible);
    // 關 F2：沒有 HD 呈現，原生幀。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_field_event61.as_ref().unwrap().hd.is_none());
    g.native_field_event61.as_mut().unwrap().drawn = false;
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_field_event61(Some(&mut screen)) && !g.modern_hd_world_visible);
}

/// 原版美術加 HD 介面：事件進行中開 F11，HUD 面板由凍結的來源重新準備；關 F11 沒有 HD 呈現。
#[test]
fn restage_keeps_the_hud_panel_with_the_hd_interface() {
    use crate::game::modern_hd_restage::tests::apply_interface;
    if !cjk_font_available() {
        return;
    }
    let mut g = game(None, true);
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.native_field_event61 = Some(job_of(&g, None));
    assert!(g.native_field_event61.as_ref().unwrap().hd.is_none());
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    let hd = g.native_field_event61.as_ref().unwrap().hd.clone().expect("HD 介面的 HUD 呈現");
    assert!(hd.frames.is_empty() && hd.native_hud.is_some(), "夾具的兩個顯示閘門都開著");
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert!(g.native_field_event61.as_ref().unwrap().hd.is_none());
}

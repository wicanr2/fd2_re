//! #331 第二片：移動面板的 HD 介面測試。
//!
//! 已移植的 Go 測試：`TestModernHDMovementPanelSources`（位置、介面與美術獨立、字級改變只重畫圖）、
//! `TestModernHDMovementPanelRejectsChangedSource`（來源與擁有者變動時退回原生面板）、
//! `TestModernHDMovementPanelLegacyNativeAndClear`（沒有字型的舊式來源與清除）。Go 的夾具是完整一般流程的存檔
//! （`FD2_HD_MOVEMENT_PANEL_SAVE`，沒有就略過）；Rust 以第一章 map0 的指令夾具加真實字型與官方語系建立同一份移動計畫。
//! 未移植：`*GPU*`、`*Prototype*` 測試。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）、`FD2_FLAME2_DIR`、`FD2_REMAKE_ASSETS` 與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
use crate::test_support::cjk_font_available;

/// 與 `prepare_native_player_movement` 的面板部分相同的來源：單位的 0x48 位元組記錄經 `render_battle_panel_text`
/// 收集面板文字配方，裁出 149×42 的原生面板，面板放在游標對側（`x` 是 9 或 160）。移動計畫本身（需要完整的逐單位原版來源）
/// 以空計畫代替：HD 面板只比對計畫與擁有者的同一性。
fn movement_game(x: i64) -> Option<(Game, UnitIdx)> {
    if !cjk_font_available() {
        return None;
    }
    let (mut g, actor, _) = ordinary_command_test_game()?;
    g.font = Some(load_font()?);
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.sel = Some(actor);
    let unit = &mut g.st.as_mut().unwrap().units[actor];
    (unit.native_record_byte6, unit.has_native_record_byte6) = (2, true);
    (unit.native_record_byte8, unit.has_native_record_byte8) = (0, true);
    (unit.lv, unit.hp, unit.max_hp, unit.mp, unit.max_mp) = (7, 120, 130, 30, 40);
    let record =
        battle::native_battle_panel_record_for_unit(Some(&g.st.as_ref().unwrap().units[actor])).expect("record");
    let assets = battle::load_native_item_panel_data_assets(&separated_asset_path("")).expect("面板素材");
    let mut pixels = vec![0u8; 320 * 200];
    let mut collected = Vec::new();
    g.render_battle_panel_text(&assets, &record, &mut pixels, 0, 0, Some(&mut collected)).expect("render");
    let (px, py) = battle::native_battle_panel_origin(&record, 0, 0).expect("origin");
    let mut panel = indexed_frame(149, 42, &vec![0u8; 149 * 42], g.native_ui_palette.clone());
    for row in 0..42i64 {
        let src = ((py + row) * 320 + px) as usize;
        panel.pix[(row * 149) as usize..(row * 149 + 149) as usize].copy_from_slice(&pixels[src..src + 149]);
    }
    let source_image = Arc::new(picture_from_indexed(&panel));
    let plan = battle::NativePlayerMovement::default();
    let hd = g
        .freeze_modern_hd_movement_panel(
            Some(actor),
            Some(&plan),
            Some(&source_image),
            &record,
            &panel.pix,
            x,
            &collected,
        )
        .expect("freeze");
    assert!(hd.is_some(), "動作構造沒有留下移動面板來源");
    (g.native_move_panel, g.native_move_panel_x, g.movement_panel_hd) = (Some(source_image), x, hd);
    g.native_move_plan = Some(plan);
    Some((g, actor))
}

fn gameplay_digest(g: &Game) -> Vec<u8> {
    let st = g.st.as_ref().unwrap();
    let mut out = format!("{:?}|{}|{:?}", g.native_move_plan, g.gold, g.sel).into_bytes();
    out.extend_from_slice(&st.native_tile_blit_modes);
    out
}

/// Go `TestModernHDMovementPanelSources`。
#[test]
fn sources_position_and_independent_modes() {
    for x in [9i64, 160] {
        let Some((mut g, _)) = movement_game(x) else { return };
        let before = gameplay_digest(&g);
        let plan = g.native_move_plan.clone();
        let source = g.native_move_panel.clone().unwrap();
        let seal = g.movement_panel_hd.as_ref().unwrap().seal;
        for art in [false, true] {
            for ui in [false, true] {
                g.modern_story_portraits = art.then(|| ModernStoryPortraitSet { has_hd: true, ..Default::default() });
                g.interface_mode = if ui { PLAYER_INTERFACE_HD } else { PLAYER_INTERFACE_ORIGINAL }.into();
                let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
                g.draw_native_movement_panel(&mut screen);
                let d = g.movement_panel_draw.clone().expect("沒有面板繪製紀錄");
                assert!(
                    d.hd == ui && d.art_hd == art && d.rect == rect(x * 2, 18, x * 2 + 298, 102),
                    "位置或獨立模式 {x} {art} {ui} {:?}",
                    d.rect
                );
                if ui {
                    let image = d.image.as_ref().expect("沒有高解析面板");
                    assert!((image.width, image.height) == (894, 252) && !d.key.is_empty());
                    assert_eq!(screen_px(&screen, x * 2 + 10, 40)[3], 0, "HD 面板下仍畫了原生像素");
                } else {
                    assert!(d.image.is_none());
                    assert_eq!(screen_px(&screen, x * 2 + 10, 40)[3], 255, "原生面板沒有畫");
                }
                assert!(
                    g.native_move_plan == plan
                        && Arc::ptr_eq(g.native_move_panel.as_ref().unwrap(), &source)
                        && g.movement_panel_hd.as_ref().unwrap().seal == seal
                        && gameplay_digest(&g) == before,
                    "顯示改了原生移動狀態"
                );
            }
        }
        // 字級改變：只重畫面板圖，遊戲狀態不變。
        g.modern_story_portraits = None;
        g.interface_mode = PLAYER_INTERFACE_HD.into();
        g.apply_font_scale(1.0);
        let (first, first_key) = g.prepare_modern_hd_movement_panel().expect("first");
        g.apply_font_scale(1.25);
        let (next, next_key) = g.prepare_modern_hd_movement_panel().expect("next");
        assert!(next_key != first_key && !Arc::ptr_eq(&first, &next), "字級改變沒有重畫面板");
        assert!(g.native_move_plan == plan && gameplay_digest(&g) == before);
        // 字級沒變時沿用同一張圖（不每幀重傳貼圖）。
        let (again, _) = g.prepare_modern_hd_movement_panel().expect("again");
        assert!(Arc::ptr_eq(&next, &again), "同一字級每幀重畫面板");
        g.native_move_panel = None;
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        g.draw_native_movement_panel(&mut screen);
        assert!(g.movement_panel_draw.is_none(), "隱藏的面板留著上一次繪製");
    }
}

/// HD 面板的文字畫了字（不是只量字級）：面板中央的名字區有與底色不同的像素。
#[test]
fn panel_picture_carries_painted_ink() {
    let Some((mut g, _)) = movement_game(160) else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let (picture, _) = g.prepare_modern_hd_movement_panel().expect("prepare");
    let background = g.movement_panel_hd.as_ref().unwrap().recipe.as_ref().unwrap().background;
    let palette = &g.native_ui_palette;
    let bg = palette[background as usize];
    // 名字區：配方裡座標 (5,4)–(114,20) 的 6 倍。
    let mut ink = 0;
    for y in 4 * 6..20 * 6 {
        for x in 5 * 6..114 * 6 {
            let p = screen_px(&picture, x, y);
            if p != [bg.r, bg.g, bg.b, bg.a] {
                ink += 1;
            }
        }
    }
    assert!(ink > 200, "名字區只有 {ink} 個不同於底色的像素，文字沒有畫上去");
}

/// Go `TestModernHDMovementPanelRejectsChangedSource`：來源、擁有者、點陣快取任何一項變動，`prepare` 拒收，
/// HD 介面下面板退回原生像素。
#[test]
fn rejects_changed_source_and_falls_back_to_the_native_panel() {
    let Some((base, actor)) = movement_game(160) else { return };
    let faults = [
        "missing",
        "actor",
        "plan",
        "source_image",
        "anchor",
        "record",
        "raw",
        "native_pixels",
        "name",
        "values",
        "chrome",
        "font_source",
        "palette",
        "raster_key",
    ];
    for fault in faults {
        let (mut g, _) = movement_game(160).unwrap();
        g.interface_mode = PLAYER_INTERFACE_HD.into();
        g.prepare_modern_hd_movement_panel().expect("positive");
        match fault {
            "missing" => g.movement_panel_hd = None,
            "source_image" => g.native_move_panel = Some(Arc::new(Picture::new_image(149, 42))),
            "anchor" => g.native_move_panel_x = 9,
            "palette" => g.native_ui_palette[0] = ColorRgba { r: 1, a: 255, ..Default::default() },
            _ => {
                let h = g.movement_panel_hd.as_mut().unwrap();
                match fault {
                    "actor" => h.actor = Some(actor + 1),
                    "plan" => h.plan.as_mut().unwrap().field.push(1),
                    "record" => h.record[8] ^= 1,
                    "raw" => h.raw[0] ^= 1,
                    "native_pixels" => h.recipe.as_mut().unwrap().native.pixels[0] ^= 1,
                    "name" => h.recipe.as_mut().unwrap().name = String::from("changed"),
                    "values" => h.recipe.as_mut().unwrap().values.hp += 1,
                    "chrome" => h.recipe.as_mut().unwrap().chrome.border ^= 1,
                    "font_source" => h.font_sf = None,
                    "raster_key" => h.picture_key = String::from("changed"),
                    _ => unreachable!(),
                }
            }
        }
        let before = gameplay_digest(&g);
        let result = g.prepare_modern_hd_movement_panel();
        if fault == "raster_key" {
            // 快取鍵不符只觸發重傳，不是來源改變：面板仍可畫，鍵回到點陣的摘要。
            let (_, key) = result.expect("鍵不符應只重傳");
            assert_eq!(g.movement_panel_hd.as_ref().unwrap().picture_key, key);
            continue;
        }
        assert!(result.is_err(), "{fault}：改過的來源被接受");
        assert!(g.preflight_modern_hd_movement_panel().is_err(), "{fault}：預檢沒有拒收");
        assert!(g.sel == Some(actor) && gameplay_digest(&g) == before, "{fault}：拒收改了移動狀態");
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        g.draw_native_movement_panel(&mut screen);
        let d = g.movement_panel_draw.as_ref().expect("沒有繪製紀錄");
        assert!(!d.hd && d.image.is_none(), "{fault}：改過的來源仍畫 HD 而不是原生退路");
    }
    // 預檢在沒有面板、標題畫面時不動作。
    let (mut g, _) = movement_game(9).unwrap();
    g.native_move_panel = None;
    assert!(g.preflight_modern_hd_movement_panel().is_ok());
}

/// Go `TestModernHDMovementPanelLegacyNativeAndClear`：沒有 HD 字型與語系名稱的舊式來源不建立 HD 狀態，
/// 原版介面在現代美術上也畫原生面板；清除後來源與最後一次繪製都清掉。
#[test]
fn legacy_native_source_and_clear() {
    let Some((mut g, actor)) = movement_game(9) else { return };
    g.clear_native_player_movement();
    g.sel = Some(actor);
    // 沒有 HD 字型與名稱收集器時（舊式原生來源）：不建立 HD 狀態，原生面板仍可畫。
    let source = Arc::new(Picture::new_image(149, 42));
    let plan = battle::NativePlayerMovement::default();
    assert!(
        g.freeze_modern_hd_movement_panel(Some(actor), Some(&plan), Some(&source), &[0; 0x48], &[0; 149 * 42], 9, &[])
            .expect("舊式原生來源被擋")
            .is_none()
    );
    g.native_move_panel = Some(source);
    g.native_move_plan = Some(plan);
    g.native_move_panel_x = 9;
    g.movement_panel_hd = None;
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_native_movement_panel(&mut screen);
    assert!(g.movement_panel_draw.as_ref().is_some_and(|d| !d.hd), "原版介面沒有在現代美術上畫原生面板");
    g.clear_native_player_movement();
    assert!(
        g.native_move_plan.is_none()
            && g.native_move_panel.is_none()
            && g.movement_panel_hd.is_none()
            && g.movement_panel_draw.is_none()
    );
}

/// 圖層：HD 面板貼在 `d.rect`，來源是整張 894×252；原生面板（`hd` 為假）沒有圖層。
#[test]
fn layer_places_the_panel_at_the_draw_rect() {
    let Some((mut g, _)) = movement_game(160) else { return };
    let mut layers = Vec::new();
    g.append_modern_hd_movement_panel_layers(&mut layers, 0.5);
    assert!(layers.is_empty(), "還沒畫就有圖層");
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_native_movement_panel(&mut screen);
    g.append_modern_hd_movement_panel_layers(&mut layers, 0.5);
    assert_eq!(layers.len(), 1);
    assert_eq!((layers[0].rect, layers[0].source, layers[0].brightness), (rect(320, 18, 618, 102), None, 0.5));
    assert_eq!((layers[0].image.width, layers[0].image.height), (894, 252));
    // `window_layers` 在面板群裡放進同一張。
    g.native_map_dac = vec![1; 768];
    assert!(g.window_layers().iter().any(|layer| Arc::ptr_eq(&layer.image, &layers[0].image)));
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.draw_native_movement_panel(&mut screen);
    let mut native = Vec::new();
    g.append_modern_hd_movement_panel_layers(&mut native, 1.0);
    assert!(native.is_empty());
}

/// 端到端：`prepare_native_player_movement` 從原版單位記錄與移動成本表算出移動計畫，收集面板文字配方並凍結（HD 介面下
/// 沒有配方就失敗），再畫出 894×252 的面板；字級改變時以新倍率重畫，圖與快取鍵都跟著變（Go 的配方與 `g.font` 是同一個
/// `*Font`，改字級自動跟著；Rust 的配方存字型複本，`prepare_modern_hd_movement_panel` 把倍率同步過去）。
/// 夾具與 `movement_game` 相同的第一章 map0 單位，但計畫與面板都由正式入口算出，不手動凍結。
#[test]
fn prepare_native_player_movement_builds_the_hd_panel_end_to_end() {
    if !cjk_font_available() {
        return;
    }
    let Some((mut g, actor, _)) = ordinary_command_test_game() else { return };
    let Some(font) = load_font() else { return };
    g.font = Some(font);
    g.apply_font_scale(1.0);
    g.sel = Some(actor);
    let st = g.st.as_mut().unwrap();
    {
        let unit = &mut st.units[actor];
        (unit.native_record_byte6, unit.has_native_record_byte6) = (2, true);
        (unit.native_record_byte8, unit.has_native_record_byte8) = (0, true);
        (unit.lv, unit.hp, unit.max_hp, unit.mp, unit.max_mp, unit.mv) = (7, 120, 130, 30, 40, 5);
        // 單位表裡每個單位都要有完整的原始記錄來源（`native_ai_scoring_records`）：補上其餘四個欄位。
        (unit.has_native_record_byte34, unit.has_native_record_byte35, unit.has_native_record_byte36) =
            (true, true, true);
        (unit.native_record_byte34, unit.native_record_byte35, unit.native_record_byte36) = (0, 0, 0);
        (unit.has_native_record_word46, unit.native_record_word46) = (true, 0);
    }
    // 夾具的其他單位沒有原始記錄來源；單位表只留下我方單位與一個站在 (1, 0) 的敵方單位（同一份原始記錄欄位）。
    let mut enemy = st.units[actor].clone();
    assert!(enemy.set_map_placement(1, 0, 1));
    enemy.materialize_native_map_presentation().unwrap();
    (enemy.camp, enemy.native_record_byte6) = (battle::ENEMY, 1);
    let own = st.units[actor].clone();
    st.units = vec![own, enemy];
    // 原版介面：計畫與原生面板備好，不凍結 HD 配方以外的東西也不報錯。
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.prepare_native_player_movement(actor).unwrap_or_else(|e| panic!("原版介面備移動計畫失敗：{}", e.message()));
    assert!(g.native_move_plan.is_some() && g.native_move_panel.is_some() && !g.reach.is_empty());
    g.clear_native_player_movement();
    assert!(g.movement_panel_hd.is_none() && g.native_move_plan.is_none());
    // HD 介面：同一個入口也凍結 HD 面板來源，游標在左側（visible_cursor_x < 7）時面板放右邊（x = 160）。
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.prepare_native_player_movement(actor).unwrap_or_else(|e| panic!("HD 介面備移動計畫失敗：{}", e.message()));
    assert_eq!(g.native_move_panel_x, 160);
    assert!(g.movement_panel_hd.as_ref().is_some_and(|h| h.plan.as_ref() == g.native_move_plan.as_ref()));
    g.preflight_modern_hd_movement_panel().expect("預檢");
    let (first, first_key) = g.prepare_modern_hd_movement_panel().expect("面板");
    assert_eq!((first.width, first.height), (894, 252));
    assert_eq!(g.movement_panel_hd.as_ref().unwrap().picture_key, first_key);
    // 沒變就是同一張圖（快取）。
    let (again, again_key) = g.prepare_modern_hd_movement_panel().expect("面板");
    assert!(Arc::ptr_eq(&first, &again) && first_key == again_key, "沒變卻重畫");
    // 字級改變：圖與快取鍵都換，尺寸不變，擁有者核對仍通過。
    g.apply_font_scale(1.5);
    let (scaled, scaled_key) = g.prepare_modern_hd_movement_panel().expect("換字級後的面板");
    assert_eq!((scaled.width, scaled.height), (894, 252));
    assert!(scaled_key != first_key, "字級改變後快取鍵沒變，配方沒有跟著字型的倍率");
    assert!(scaled.read_pixels() != first.read_pixels());
    // 換回原字級，回到第一次的圖。
    g.apply_font_scale(1.0);
    let (back, back_key) = g.prepare_modern_hd_movement_panel().expect("換回字級後的面板");
    assert_eq!(back_key, first_key);
    assert_eq!(back.read_pixels(), first.read_pixels());
    // 切到原版介面再回來（`preflight` 是切換準備的一步）：預檢仍通過。
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.preflight_modern_hd_movement_panel().expect("切換後的預檢");
}

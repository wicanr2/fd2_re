//! #330 第六片：整備的 HD 介面與 HD 文字層。
//!
//! 對應 Go：`TestModernHDPreparationStableFramesRestoreNativeAssets`（穩定畫面的 HD 文字與素材還原）、
//! `TestModernHDPreparationCursorSourceAdapter` 與 `verifyPreparationCursorCPU`（金框游標與原生選取格的來源、材質與計畫）、
//! `TestModernHDPreparationTownTextWriterMaskKeepsLayout`（城鎮文字依寫入遮罩切開）、
//! `TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob`、`TestModernHDPreparationWholeJobMatchesNativeFrames`
//! 與 `verifyPreparationDialogueCPU` 的 HD 文字部分（轉場每一格的文字擷取、外框與按鈕）、人數與狀態面板的來源核對。
//!
//! 未移植：全部 `*GPU` 測試與截圖收據（`TestModernHDPreparationCountsRuntimeGPU`、`...StatusRuntimeGPU`、`...CursorRuntimeGPU`、
//! `...RosterRuntimeGPU`、`...DialogueRuntimeGPU`、`...TownBackgroundRuntimeGPU`）。
//!
//! Go 用正式 HD 圖包；Rust 用合成的純色美術與面板圖示（載入器另有測試），原生畫格是真正的素材與合成器
//! （要 `FD2_ASSET_PACK` 與 TTF）。

use super::tests::{art_set, begin, finish_job, standalone_prep_game, town_prep_game};
use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

/// 帶 TTF、戰鬥字模與 HD 文字層的整備遊戲（HD 介面：`interface_mode = HD`）。
///
/// 放進 `Box`：`Game` 很大，同一個測試要建好幾個時，放在堆疊上會讓測試執行緒的堆疊溢位。
fn hd_game(town: bool, set: Option<ModernStoryPortraitSet>) -> Option<Box<Game>> {
    if !cjk_font_available() {
        return None;
    }
    let mut game = Box::new(if town { town_prep_game(2, set)? } else { standalone_prep_game(set)? });
    game.font = Some(load_font().expect("load_font"));
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    enable_hd_text(&mut game);
    Some(game)
}

/// 面板圖示與內嵌圖示都在的主題（外加 F2 的城鎮場景與人物）。
fn icon_set() -> Option<ModernStoryPortraitSet> {
    let mut set = art_set();
    if !add_panel_icons(&mut set) {
        return None;
    }
    let mut rgba = [90u8, 60, 40, 255].repeat(144 * 108);
    rgba[3] = 0;
    let head = Picture::from_nrgba(144, 108, &rgba);
    set.ui_embedded_icons.insert(
        137,
        Arc::new(ModernUIEmbeddedIcon {
            native: preparation_count_icon_descriptor(),
            source: rect(20, 22, 44, 40),
            digest: sha256_bytes(head.read_pixels()),
            picture: Arc::new(head),
        }),
    );
    Some(set)
}

fn fresh_text(game: &mut Game) {
    game.modern_hd_text = None;
    enable_hd_text(game);
}

fn text(game: &Game) -> &ModernHDTextFrame {
    game.modern_hd_text.as_ref().unwrap()
}

fn gold_dialogue_panels(game: &Game) -> Vec<&ModernHDDialoguePanel> {
    text(game).panels.iter().filter(|p| p.gold).collect()
}

// ---- 穩定畫面 ----

/// Go `TestModernHDPreparationStableFramesRestoreNativeAssets`：每個穩定畫面階段都有 HD 文字列；畫完整備素材、字型與隊伍
/// 都換回原樣；原生畫格不變。
#[test]
fn stable_frames_publish_hd_text_and_restore_the_native_assets() {
    let Some(mut game) = hd_game(false, None) else { return };
    let original = game.native_preparation_ui.clone().unwrap();
    let status_font = format!("{:?}", original.status.font);
    let roster_before =
        game.party_roster.clone().into_iter().map(|(id, u)| (id, u.map_selector_key)).collect::<Vec<_>>();
    let required = 1;
    for mode in ["record_prompt", "departure_prompt", "required", "roster", "confirm"] {
        let nodes = BTreeMap::from([(
            "prep".to_string(),
            campaign::Node {
                r#type: "preparation".into(),
                cancel: if mode == "departure_prompt" { "town".into() } else { String::new() },
                party_limit: 15,
                ..Default::default()
            },
        )]);
        game.camp =
            Some(campaign::new_runner(&campaign::Campaign { start: "prep".into(), nodes, ..Default::default() }));
        (game.prep_selecting, game.prep_confirm, game.prep_record_slots) = (mode == "roster", mode == "confirm", false);
        game.prep_required_missing = (mode == "required").then_some(required);
        let (before, ok) = game.compose_native_preparation_stable_frame();
        assert!(ok, "{mode} 原生合成失敗");
        fresh_text(&mut game);
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_preparation(&mut screen), "{mode} 沒有畫");
        assert!(!text(&game).runs.is_empty(), "{mode} 沒有 HD 文字列");
        let now = game.native_preparation_ui.as_ref().unwrap();
        assert!(
            now.roster.as_ref().unwrap().quota_digits.iter().all(|d| !d.has_blit_callback()),
            "{mode} 名冊數字沒有還原"
        );
        assert_eq!(format!("{:?}", now.status.font), status_font, "{mode} 狀態字型沒有還原");
        assert!(game.font.as_ref().unwrap().indexed_hd.is_none(), "{mode} 字型的擷取沒有解開");
        let (after, ok) = game.compose_native_preparation_stable_frame();
        assert!(ok && before == after, "{mode} 改了原生畫格");
        let roster_after =
            game.party_roster.clone().into_iter().map(|(id, u)| (id, u.map_selector_key)).collect::<Vec<_>>();
        assert_eq!(roster_before, roster_after, "{mode} 改了隊伍");
    }
}

/// 對話框外框與按鈕（`appendModernHDPreparationDialogue`）：提示與確認階段有金色外框與兩顆按鈕，必要角色提示只有外框；
/// 名冊階段沒有。語系不支援時按鈕與外框都不放（Go 的 `err == nil` 條件）。
#[test]
fn stable_dialogue_adds_the_gold_chrome_and_the_confirmation_buttons() {
    let Some(mut game) = hd_game(false, None) else { return };
    for (mode, panels, buttons) in
        [("prompt", 1, true), ("confirm", 1, true), ("required", 1, false), ("roster", 0, false)]
    {
        (game.prep_selecting, game.prep_confirm) = (mode == "roster", mode == "confirm");
        game.prep_required_missing = (mode == "required").then_some(1);
        fresh_text(&mut game);
        assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)), "{mode}");
        let gold = gold_dialogue_panels(&game);
        assert_eq!(gold.len(), panels, "{mode} 外框數");
        if panels == 1 {
            assert_eq!(gold[0].rect, rect(5, 112, 315, 198), "{mode}");
            assert!(gold[0].chrome.is_some() && !gold[0].status && gold[0].values.is_none());
        }
        let choices = &text(&game).choices;
        assert_eq!(choices.len(), if buttons { 2 } else { 0 }, "{mode} 按鈕數");
        if buttons {
            // 選擇相位：被選的一顆用脈動格（48 或 51 加 `native_class_ui_pulse / 2`）。
            let pulse = i64::from(game.native_class_ui_pulse / 2 == 1);
            assert_eq!(choices[0].rect, rect(232, 168, 256, 184));
            assert_eq!(choices[0].source_index, 48 + if game.prep_confirm_sel == 0 { pulse } else { 0 });
            assert_eq!(choices[1].source_index, 51 + if game.prep_confirm_sel == 1 { pulse } else { 0 });
        }
        // 圖層：外框與按鈕出圖，順序是外框先、按鈕後。
        let layers = game.window_layers();
        let (chrome_layers, button_layers) = (
            layers.iter().filter(|l| l.rect == rect(10, 224, 630, 396)).count(),
            layers.iter().filter(|l| l.image.width == 144 && (l.image.height == 96 || l.image.height == 120)).count(),
        );
        assert_eq!((chrome_layers, button_layers), (panels, if buttons { 2 } else { 0 }), "{mode} 圖層");
    }
    // 不支援的語系：按鈕失敗，外框也不放。
    game.prep_selecting = false;
    game.prep_confirm = true;
    game.locale_id = "xx".into();
    fresh_text(&mut game);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(gold_dialogue_panels(&game).is_empty() && text(&game).choices.is_empty());
    // 凍結的外框與按鈕以素材與字型為鍵快取；字級倍率改了就重做。
    game.locale_id.clear();
    fresh_text(&mut game);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    let first = game.prep_dialogue_hd.clone().expect("凍結的對話框");
    fresh_text(&mut game);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(Arc::ptr_eq(game.prep_dialogue_hd.as_ref().unwrap(), &first), "相同來源沒有命中快取");
    game.font.as_mut().unwrap().user_scale = 1.5;
    fresh_text(&mut game);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(!Arc::ptr_eq(game.prep_dialogue_hd.as_ref().unwrap(), &first), "字級倍率改了卻沿用舊的凍結來源");
}

/// 轉場每一格（Go `verifyPreparationDialogueCPU` 的外框與按鈕）：外框隨位移，按鈕只在開框第 6 格起與收框前四格出現，
/// 必要角色提示沒有按鈕；轉場畫格仍是原生畫格的 HD 文字擷取。
#[test]
fn transition_frames_move_the_chrome_and_the_buttons_with_the_native_job() {
    for (kind, closing) in [
        ("record", false),
        ("record", true),
        ("confirmation", false),
        ("confirmation", true),
        ("required", false),
        ("required", true),
    ] {
        let Some(mut game) = hd_game(false, None) else { return };
        game.prep_selecting = false;
        if kind == "required" {
            game.prep_required_missing = Some(1);
        }
        begin(&mut game, kind, closing);
        let count = game.native_class_ui_job.as_ref().unwrap().frames.len() as i64;
        for index in 0..count {
            {
                let job = game.native_class_ui_job.as_mut().unwrap();
                (job.frame, job.drawn) = (index, false);
            }
            let p = game
                .preparation_dialogue_placement(game.native_class_ui_job.as_ref())
                .unwrap_or_else(|| panic!("{kind} {closing} {index} 沒有位置"));
            fresh_text(&mut game);
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_class_ui_job(&mut screen), "{kind} closing={closing} frame {index}");
            assert!(game.native_class_ui_job.as_ref().unwrap().drawn);
            let gold = gold_dialogue_panels(&game);
            assert_eq!(gold.len(), 1, "{kind} closing={closing} frame {index}");
            assert_eq!(gold[0].rect, rect(5, 112 + p.shift, 315, 198 + p.shift));
            let want_buttons = if p.buttons { 2 } else { 0 };
            let want_buttons = if p.buttons && p.kind == FULL_REWARD_OPENING && index < 6 { 0 } else { want_buttons };
            assert_eq!(text(&game).choices.len(), want_buttons, "{kind} closing={closing} frame {index} 按鈕數");
            if kind == "required" {
                assert!(text(&game).choices.is_empty(), "必要角色提示沒有按鈕");
            }
            if p.buttons && want_buttons == 2 {
                let spread = match p.kind {
                    FULL_REWARD_OPENING => (index - 5) * 4,
                    FULL_REWARD_CHOICE_CLOSING => 12 - index * 4,
                    _ => 16,
                };
                let choices = &text(&game).choices;
                assert_eq!((choices[0].rect.min.x, choices[1].rect.min.x), (248 - spread, 248 + spread));
            }
        }
    }
}

// ---- 游標與原生選取格 ----

/// Go `TestModernHDPreparationCursorSourceAdapter`：原版游標精靈的雜湊。
#[test]
fn cursor_source_matches_the_original_sprite() {
    let Some(game) = hd_game(false, None) else { return };
    let ui = game.native_preparation_ui.as_ref().unwrap();
    let sprite = ui.roster.as_ref().unwrap().cursor.sprites[0].clone();
    assert!(preparation_cursor_source_matches(&sprite));
    for fault in ["pixels", "mask", "remap", "size"] {
        let mut s = sprite.clone();
        match fault {
            "pixels" => s.pixels[0] ^= 1,
            "mask" => s.mask[0] ^= 255,
            "remap" => s.remap_mask[0] ^= 255,
            _ => s.mask.truncate(1),
        }
        assert!(!preparation_cursor_source_matches(&s), "{fault}");
    }
}

/// 獨立的角落材質規則（Go `referencePreparationCursorPixel`）：三層邊線（取原版格子的第 4 列／欄），四個 3×3 角落取原格角落。
fn reference_cursor_pixel(sprite: &fdicon::Sprite, palette: &[ColorRgba], x: i64, y: i64) -> ColorRgba {
    let at = |sx: i64, sy: i64| palette[usize::from(sprite.pixels[(sy * 24 + sx) as usize])];
    for (cx, cy, sx, sy) in [(0, 0, 0, 0), (141, 0, 21, 0), (0, 141, 0, 21), (141, 141, 21, 21)] {
        if (cx..cx + 3).contains(&x) && (cy..cy + 3).contains(&y) {
            return at(sx + x - cx, sy + y - cy);
        }
    }
    for band in 0..3 {
        if (y == band || y == 143 - band) && !(60..84).contains(&x) {
            return at(4, if y == band { band } else { 23 - band });
        }
        if (x == band || x == 143 - band) && !(54..78).contains(&y) {
            return at(if x == band { band } else { 23 - band }, 4);
        }
    }
    ColorRgba::default()
}

/// Go `verifyPreparationCursorCPU`：材質逐點對照獨立規則、同一來源重用、來源或調色盤被改就不重用。
#[test]
fn cursor_material_matches_the_reference_and_is_reused() {
    let Some(mut game) = hd_game(true, None) else { return };
    let cursor = game.prepare_modern_hd_preparation_cursor().expect("游標");
    assert_eq!((cursor.picture.width, cursor.picture.height), (144, 144));
    assert!(Arc::ptr_eq(&game.prepare_modern_hd_preparation_cursor().unwrap(), &cursor), "游標材質沒有重用");
    let sprite = game.native_preparation_ui.as_ref().unwrap().roster.as_ref().unwrap().cursor.sprites[0].clone();
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    for y in 0..144 {
        for x in 0..144 {
            let at = ((y * 144 + x) * 4) as usize;
            let want = reference_cursor_pixel(&sprite, &palette, x, y);
            assert_eq!(cursor.picture.read_pixels()[at..at + 4], [want.r, want.g, want.b, want.a], "角落材質 {x},{y}");
        }
    }
    // 原版介面不畫 HD 游標；來源與調色盤被改就不重用或拒收。
    game.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    assert!(game.prepare_modern_hd_preparation_cursor().is_none());
    game.interface_mode = PLAYER_INTERFACE_HD.into();
    for fault in ["pixels", "mask", "remap", "size", "palette"] {
        let ui = game.native_preparation_ui.as_mut().unwrap();
        let saved = ui.roster.as_ref().unwrap().cursor.sprites[0].clone();
        let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
        match fault {
            "pixels" => {
                game.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().cursor.sprites[0].pixels[0] ^= 1
            }
            "mask" => {
                game.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().cursor.sprites[0].mask[0] ^= 255
            }
            "remap" => {
                game.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().cursor.sprites[0].remap_mask[0] ^=
                    255
            }
            "size" => {
                game.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().cursor.sprites[0].mask.truncate(1)
            }
            _ => game.native_class_ui.as_mut().unwrap().palette.truncate(1),
        }
        assert!(game.prepare_modern_hd_preparation_cursor().is_none(), "改過的來源重用了游標 {fault}");
        game.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().cursor.sprites[0] = saved;
        game.native_class_ui.as_mut().unwrap().palette = palette;
    }
    // 調色盤改色：新材質。
    game.native_class_ui.as_mut().unwrap().palette[1] = ColorRgba { r: 9, g: 9, b: 9, a: 255 };
    assert!(!Arc::ptr_eq(&game.prepare_modern_hd_preparation_cursor().unwrap(), &cursor));
}

/// `prepareModernHDPreparationRoster` 的 HD 介面分支：沒有主題人物時只重畫選取的那一格（原生配色）加金框游標；
/// 有主題時游標加 HD 人物；原版介面只有主題；兩者都沒有就不畫。
#[test]
fn roster_plan_covers_every_art_and_interface_combination() {
    let Some(mut game) = hd_game(true, None) else { return };
    game.prep_sel = 1;
    let sprite_for = |game: &Game, slot: usize| {
        let cycle = fdicon::native_frame_index(0, false, game.prep_idle_cycle, 0).unwrap();
        let key = game.party_roster[&game.prep_ids[slot]].map_selector_key;
        game.native_preparation_ui
            .as_ref()
            .unwrap()
            .roster
            .as_ref()
            .unwrap()
            .units
            .sprite_for(key, 0, cycle)
            .unwrap()
            .clone()
    };
    // 沒有主題、HD 介面：游標 + 原生選取格。
    let plan = game.prepare_modern_hd_preparation_roster().expect("計畫");
    assert!(!plan.has_theme && plan.cursor.is_some() && plan.native.is_some());
    assert_eq!(plan.units.len(), 1);
    let selected = game.party_deploy.get(&game.prep_ids[1]).copied().unwrap_or(false);
    let (x, y) = fdother::native_preparation_roster_position(1, selected, false).unwrap();
    assert_eq!(plan.units[0].rect, rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6));
    let (cx, cy) = fdother::native_preparation_roster_position(1, false, true).unwrap();
    assert_eq!(plan.cursor_rect, rect(cx * 6, cy * 6, (cx + 24) * 6, (cy + 24) * 6));
    // 原生選取格的像素：遮罩內是調色盤色（沒出戰的取 `(index & 7) + 0x18`），遮罩外透明。
    let (sprite, palette) = (sprite_for(&game, 1), game.native_class_ui.as_ref().unwrap().palette.clone());
    let native = plan.native.as_ref().unwrap();
    for sy in 0..24i64 {
        for sx in 0..24i64 {
            let i = (sy * 24 + sx) as usize;
            let mut want = ColorRgba::default();
            if sprite.mask[i] != 0 {
                let index = if selected { sprite.pixels[i] } else { (sprite.pixels[i] & 7) + 0x18 };
                want = palette[usize::from(index)];
            }
            let at = (((sy * 6 + 2) * 144 + sx * 6 + 2) * 4) as usize;
            assert_eq!(
                native.picture.read_pixels()[at..at + 4],
                [want.r, want.g, want.b, want.a],
                "原生選取格 {sx},{sy}"
            );
        }
    }
    assert!(
        Arc::ptr_eq(game.prepare_modern_hd_preparation_roster().unwrap().native.as_ref().unwrap(), native),
        "原生選取格沒有快取"
    );
    // 圖層：游標，然後原生選取格（不再有別的）。
    game.preparation_roster_hd = Some(plan.clone());
    let mut layers = Vec::new();
    game.append_preparation_roster_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].rect, rect(cx * 2, cy * 2, cx * 2 + 48, cy * 2 + 48));
    assert_eq!(layers[1].rect, rect(x * 2, y * 2, x * 2 + 48, y * 2 + 48));
    assert!(Arc::ptr_eq(&layers[0].image, &plan.cursor.as_ref().unwrap().picture));
    // 原版介面、沒有主題：不畫。
    game.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    assert!(game.prepare_modern_hd_preparation_roster().is_none());
    // 有主題 + 原版介面：只有 HD 人物，沒有游標。
    game.modern_story_portraits = Some(art_set());
    let plan = game.prepare_modern_hd_preparation_roster().expect("F2 計畫");
    assert!(plan.has_theme && plan.cursor.is_none() && plan.native.is_none());
    assert_eq!((plan.units.len(), plan.pictures.len()), (2, 2));
    // 有主題 + HD 介面：游標加 HD 人物。
    game.interface_mode = PLAYER_INTERFACE_HD.into();
    let plan = game.prepare_modern_hd_preparation_roster().expect("F2+HD 計畫");
    assert!(plan.has_theme && plan.cursor.is_some() && plan.native.is_none());
    assert_eq!((plan.units.len(), plan.pictures.len()), (2, 2));
    game.preparation_roster_hd = Some(plan);
    let mut layers = Vec::new();
    game.append_preparation_roster_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 3, "游標加兩位成員");
    assert_eq!(layers[0].rect, rect(cx * 2, cy * 2, cx * 2 + 48, cy * 2 + 48), "游標先畫，人物蓋在上面");
    // 主題被拿掉而計畫留著：不貼 HD 人物（比有無主題）。
    game.modern_story_portraits = None;
    let mut layers = Vec::new();
    game.append_preparation_roster_layers(&mut layers, 1.0);
    assert!(layers.is_empty());
}

// ---- 城鎮文字依寫入遮罩切開 ----

/// Go `TestModernHDPreparationTownTextWriterMaskKeepsLayout`：每個像素只被一個切片蓋到（遮罩內的不蓋）、版面欄位不變、順序固定。
#[test]
fn town_text_is_cut_by_the_writer_mask_without_changing_its_layout() {
    let run = ModernHDTextRun {
        x: 20.0,
        y: 40.0,
        pixels: 28.0,
        clip: rect(20, 40, 54, 74),
        ink_top: true,
        ..Default::default()
    };
    let mut mask = vec![0u8; 64000];
    for y in 20..37i64 {
        for x in 10..27i64 {
            if (x + 3 * y) % 5 == 0 || (x > 18 && y > 29) {
                mask[(y * 320 + x) as usize] = 255;
            }
        }
    }
    let parts = modern_town_text_outside_writes(vec![run.clone()], &mask);
    assert!(!parts.is_empty(), "所有殘留墨跡都消失了");
    for _ in 0..20 {
        let again = modern_town_text_outside_writes(vec![run.clone()], &mask);
        assert!(
            parts.len() == again.len() && parts.iter().zip(&again).all(|(a, b)| a.clip == b.clip),
            "裁切順序不是決定的"
        );
    }
    let frozen = run.clone().freeze_layout();
    for part in &parts {
        assert_eq!(
            (part.x, part.y, part.pixels, part.layout_size, part.layout_offset),
            (frozen.x, frozen.y, frozen.pixels, frozen.layout_size, frozen.layout_offset),
            "裁切改了字形版面"
        );
        assert!(rect_in(part.clip, run.clip));
    }
    for y in run.clip.min.y..run.clip.max.y {
        for x in run.clip.min.x..run.clip.max.x {
            let count = parts
                .iter()
                .filter(|p| (p.clip.min.x..p.clip.max.x).contains(&x) && (p.clip.min.y..p.clip.max.y).contains(&y))
                .count();
            let want = usize::from(mask[(y / 2 * 320 + x / 2) as usize] == 0);
            assert_eq!(count, want, "寫入遮罩涵蓋 ({x},{y})");
        }
    }
    // 順序：依（上、左、下、右）排序。
    let keys: Vec<_> = parts.iter().map(|p| (p.clip.min.y, p.clip.min.x, p.clip.max.y, p.clip.max.x)).collect();
    assert!(keys.windows(2).all(|w| w[0] <= w[1]));
    // 遮罩不是整張：沒有輸出；空裁切框的文字列丟掉；遮罩全空：整個裁切框一塊。
    assert!(modern_town_text_outside_writes(vec![run.clone()], &mask[..100]).is_empty());
    assert!(
        modern_town_text_outside_writes(vec![ModernHDTextRun { clip: Rectangle::default(), ..run.clone() }], &mask)
            .is_empty()
    );
    let whole = modern_town_text_outside_writes(vec![run.clone()], &vec![0u8; 64000]);
    assert_eq!(whole.iter().map(|p| p.clip).collect::<Vec<_>>(), vec![run.clip]);
}

/// 整備疊在城鎮上時（HD 文字層、沒有場景）：城鎮的文字列依整備面板的寫入遮罩切開後併進文字層，整備自己的擷取文字跟在後面；
/// 沒有發布時兩份擷取都清空。
#[test]
fn town_background_text_is_clipped_outside_the_preparation_writes() {
    let Some(mut game) = hd_game(true, None) else { return };
    game.prep_selecting = true;
    fresh_text(&mut game);
    let town = game.prep_town_source.clone().unwrap();
    let source = game.prep_prompt_source.clone();
    let mut compose = |g: &mut Game, source: &[u8]| g.compose_native_preparation_on(source);
    // 獨立的寫入遮罩：整備面板在全 0、全 255 兩種底圖上的相同像素。
    let (a, _) = game.compose_native_preparation_on(&vec![0u8; 64000]);
    let (b, _) = game.compose_native_preparation_on(&vec![255u8; 64000]);
    let writes: Vec<u8> = a.iter().zip(&b).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
    assert!(writes.iter().any(|&w| w != 0) && writes.contains(&0));
    let capture = ModernHDIndexedText::new(game.native_class_ui.as_ref().unwrap().palette.clone());
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_modern_hd_preparation_background(
        &mut screen,
        Some(&town),
        &source,
        &mut compose,
        Some(&capture)
    ));
    let runs = text(&game).runs.to_vec();
    let town_runs: Vec<&ModernHDTextRun> = runs.iter().filter(|r| r.ink_top).collect();
    // 獨立擷取城鎮文字（同一份呈現器），搬進 640×400 後逐個文字列核對：發布的切片剛好涵蓋沒被寫過的像素，一個也不多。
    let tt = ModernHDIndexedText::new(game.native_class_ui.as_ref().unwrap().palette.clone());
    let font = game.modern_hd_facility_font(town.font.as_ref(), Some(&tt));
    assert!(town.compose(None, true, font.as_ref()).1);
    let original = modern_town_text_runs(tt.lock().runs.clone());
    assert!(!original.is_empty(), "城鎮畫面沒有可用 TTF 重畫的文字");
    let mut covered = 0;
    for run in &original {
        let mine: Vec<&&ModernHDTextRun> = town_runs
            .iter()
            .filter(|r| r.text == run.text && r.x.to_bits() == run.x.to_bits() && r.y.to_bits() == run.y.to_bits())
            .collect();
        for y in run.clip.min.y..run.clip.max.y {
            for x in run.clip.min.x..run.clip.max.x {
                let want = usize::from(writes[(y / 2 * 320 + x / 2) as usize] == 0);
                let got = mine
                    .iter()
                    .filter(|r| (r.clip.min.x..r.clip.max.x).contains(&x) && (r.clip.min.y..r.clip.max.y).contains(&y))
                    .count();
                assert_eq!(got, want, "城鎮文字 {:?} 的像素 ({x},{y})", run.text);
                covered += got;
            }
        }
    }
    // 這個畫面的城鎮文字全在整備面板下面時 `covered` 是 0（全被切掉）；部分被蓋住的切法由上一個測試獨立驗證。
    eprintln!("城鎮文字 {} 個，發布的切片涵蓋 {covered} 個像素", original.len());
    assert!(town_runs.iter().all(|r| rect_in(r.clip, rect(0, 0, 640, 400))));
    // 來源不符：沒有發布，兩份擷取都清空，文字層不變。
    fresh_text(&mut game);
    capture.lock().runs.push(ModernHDTextRun::default());
    let mut wrong = source.to_vec();
    wrong[0] ^= 255;
    assert!(!game.draw_modern_hd_preparation_background(
        &mut screen,
        Some(&town),
        &wrong,
        &mut compose,
        Some(&capture)
    ));
    assert!(text(&game).runs.is_empty() && capture.lock().runs.len() == 1, "來源不符時不該動擷取（還沒開始）");
    // 合成失敗：兩份擷取清空。
    let mut failing = |_: &mut Game, _: &[u8]| (Vec::new(), false);
    assert!(!game.draw_modern_hd_preparation_background(
        &mut screen,
        Some(&town),
        &source,
        &mut failing,
        Some(&capture)
    ));
    assert!(capture.lock().runs.is_empty() && text(&game).runs.is_empty());
}

// ---- 轉場的 HD 文字 ----

/// Go `TestModernHDPreparationWholeJobMatchesNativeFrames` 的 HD 文字部分：整個工作每一格的重播都畫得出來，文字列來自擷取，
/// 不改工作的原生畫格與確認；單獨的整備（黑底）沒有城鎮來源，走 HD 文字層自己的呈現。
#[test]
fn whole_job_replays_with_hd_text_without_changing_the_native_job() {
    for (kind, closing) in [("record", false), ("record", true), ("confirmation", false), ("required", false)] {
        let Some(mut game) = hd_game(false, None) else { return };
        game.prep_selecting = false;
        if kind == "required" {
            game.prep_required_missing = Some(1);
        }
        begin(&mut game, kind, closing);
        let frames_before = game.native_class_ui_job.as_ref().unwrap().frames.clone();
        let total = frames_before.len() as i64 + i64::from(closing);
        let mut any_text = false;
        for index in 0..total {
            {
                let job = game.native_class_ui_job.as_mut().unwrap();
                (job.frame, job.drawn) = (index, false);
            }
            fresh_text(&mut game);
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_class_ui_job(&mut screen), "{kind} closing={closing} frame {index}");
            let job = game.native_class_ui_job.as_ref().unwrap();
            assert!(job.drawn && job.frame == index, "繪圖不得推進轉場");
            any_text |= !text(&game).runs.is_empty();
            // 畫出來的是這一格的原生畫格（HD 文字層只換掉可以用 TTF 重畫的字模）。
            let native = if (index as usize) < job.frames.len() {
                job.frames[index as usize].clone()
            } else {
                job.restore.clone()
            };
            let mut want = Picture::new_image(640, 400);
            game.present_native_class_frame(&mut want, &native);
            let changed = (0..64000usize)
                .filter(|&i| {
                    let at = ((i / 320 * 2) * 640 + (i % 320) * 2) * 4;
                    screen.read_pixels()[at..at + 4] != want.read_pixels()[at..at + 4]
                })
                .count();
            assert!(changed < 64000 / 4, "{kind} frame {index}：被 HD 文字換掉的字模太多（{changed}）");
        }
        assert!(any_text, "{kind} closing={closing} 沒有任何文字列");
        assert_eq!(game.native_class_ui_job.as_ref().unwrap().frames, frames_before, "HD 改了原生畫格快取");
    }
}

/// Go `TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob`：配方無效時畫原生畫格並照常確認，不留文字列。
#[test]
fn invalid_recipe_keeps_the_native_job_under_hd_text() {
    let Some(mut game) = hd_game(false, None) else { return };
    game.prep_selecting = false;
    begin(&mut game, "record", false);
    {
        let job = game.native_class_ui_job.as_mut().unwrap();
        job.frame = 6;
        job.preparation_text.as_mut().unwrap().kind = NativePreparationQuestionKind(255);
    }
    fresh_text(&mut game);
    let mut screen = Picture::new_image(640, 400);
    assert!(!game.draw_modern_hd_preparation_transition(&mut screen));
    assert!(game.draw_native_class_ui_job(&mut screen));
    let job = game.native_class_ui_job.as_ref().unwrap();
    assert!(job.drawn && job.frame == 6);
    assert!(text(&game).runs.is_empty(), "無效的配方不該留下文字列");
    // 沒有字型：同樣退回原生畫格。
    let Some(mut game) = hd_game(false, None) else { return };
    game.prep_selecting = false;
    begin(&mut game, "record", false);
    game.font = None;
    game.modern_hd_text.as_mut().unwrap().font = None;
    assert!(!game.draw_modern_hd_preparation_transition(&mut Picture::new_image(640, 400)));
}

// ---- 人數與狀態面板 ----

fn roster_phase(game: &mut Game) {
    game.prep_selecting = true;
    fresh_text(game);
}

/// `prepareModernHDPreparationCounts`：來源畫格核對、六倍面板、標籤範圍重畫、內嵌人頭換圖、快取與守門。
#[test]
fn counts_panel_redraws_the_captions_and_swaps_the_head_icon() {
    let Some(set) = icon_set() else { return };
    let Some(mut game) = hd_game(true, Some(set.clone())) else { return };
    roster_phase(&mut game);
    let counts = game.prepare_modern_hd_preparation_counts().expect("人數面板");
    assert_eq!((counts.labels.picture.width, counts.labels.picture.height), (516, 516));
    assert!(counts.head.is_some());
    let frame = game.native_preparation_ui.as_ref().unwrap().roster.as_ref().unwrap().upper_left.clone();
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let background = palette[usize::from(frame.indexed[4 * 86 + 4])];
    let pixels = counts.labels.picture.read_pixels();
    let at = |x: i64, y: i64| {
        [
            pixels[((y * 516 + x) * 4) as usize],
            pixels[((y * 516 + x) * 4) as usize + 1],
            pixels[((y * 516 + x) * 4) as usize + 2],
            pixels[((y * 516 + x) * 4) as usize + 3],
        ]
    };
    // 每個標籤範圍：底色加至少一個墨色像素（不是純底色）；範圍以外（第一個標籤與第二個標籤之間）保持透明。
    for label in [rect(10, 4, 74, 20), rect(10, 42, 74, 58), rect(45, 28, 53, 36), rect(45, 66, 53, 74)] {
        let mut ink = false;
        for y in label.min.y * 6..label.max.y * 6 {
            for x in label.min.x * 6..label.max.x * 6 {
                ink |= at(x, y) != [background.r, background.g, background.b, 255];
            }
        }
        assert!(ink, "標籤 {label:?} 沒有字");
        assert_eq!(at(label.min.x * 6, label.min.y * 6)[3], 255);
    }
    assert_eq!(at(0, 0), [0, 0, 0, 0], "標籤以外維持透明");
    // 人頭：兩個來源矩形先填底色再疊圖（圖的第一個像素 alpha 是 0，所以左上角仍是底色，其餘是圖色）。
    for source in [rect(20, 22, 44, 40), rect(20, 60, 44, 78)] {
        assert_eq!(at(source.min.x * 6, source.min.y * 6), [background.r, background.g, background.b, 255]);
        assert_eq!(at(source.min.x * 6 + 10, source.min.y * 6 + 10), [90, 60, 40, 255]);
    }
    // 快取與守門。
    assert!(Arc::ptr_eq(&game.prepare_modern_hd_preparation_counts().unwrap(), &counts));
    for fault in ["confirm", "slots", "job", "unselecting", "selection", "no-text", "frame", "no-font"] {
        let mut g = hd_game(true, Some(set.clone())).unwrap();
        roster_phase(&mut g);
        match fault {
            "confirm" => g.prep_confirm = true,
            "slots" => g.prep_record_slots = true,
            "job" => g.native_class_ui_job = Some(NativeClassUIJob::default()),
            "unselecting" => g.prep_selecting = false,
            "selection" => g.prep_sel = 99,
            "no-text" => g.modern_hd_text = None,
            "frame" => g.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().upper_left.indexed[0] ^= 1,
            _ => g.font = None,
        }
        assert!(g.prepare_modern_hd_preparation_counts().is_none(), "{fault}");
    }
    // 沒有人頭圖示（舊清冊）：保留原生符號、其餘照畫；人頭圖被改：整個不畫。
    let mut bare = set.clone();
    bare.ui_embedded_icons.clear();
    let mut g = hd_game(true, Some(bare)).unwrap();
    roster_phase(&mut g);
    assert!(g.prepare_modern_hd_preparation_counts().expect("沒有人頭").head.is_none());
    let mut tampered = set.clone();
    let mut icon = (**tampered.ui_embedded_icons.get(&137).unwrap()).clone();
    icon.digest[0] ^= 1;
    tampered.ui_embedded_icons.insert(137, Arc::new(icon));
    let mut g = hd_game(true, Some(tampered)).unwrap();
    roster_phase(&mut g);
    assert!(g.prepare_modern_hd_preparation_counts().is_none());
    // 字級倍率改了：重做。
    game.font.as_mut().unwrap().user_scale = 1.5;
    assert!(!Arc::ptr_eq(&game.prepare_modern_hd_preparation_counts().unwrap(), &counts));
    // 發布：兩個面板，第一個帶標籤圖。
    fresh_text(&mut game);
    game.append_modern_hd_preparation_counts();
    let panels = &text(&game).panels;
    assert_eq!(panels.len(), 2);
    assert_eq!((panels[0].rect, panels[0].status, panels[0].values.is_some()), (rect(5, 7, 91, 93), true, true));
    assert_eq!((panels[1].rect, panels[1].status, panels[1].values.is_some()), (rect(5, 94, 315, 193), true, false));
}

/// `prepareModernHDPreparationStatus`：需要主題的十張面板圖示；標籤、血條與上半部圖示都畫在六倍面板上；
/// 快取鍵含單位紀錄、原生畫格與圖示摘要。
#[test]
fn status_panel_paints_the_icons_and_follows_the_selection() {
    let Some(set) = icon_set() else { return };
    let Some(mut game) = hd_game(true, Some(set.clone())) else { return };
    roster_phase(&mut game);
    let status = game.prepare_modern_hd_preparation_status().expect("狀態面板");
    assert_eq!((status.values.picture.width, status.values.picture.height), (223 * 6, 86 * 6));
    assert_eq!(status.chrome.art[1], rect(92, 7, 315, 93));
    // 上半部圖示：頭像格（53／54）貼在 (101, 30)，其餘旗標圖示依紀錄；圖示像素逐點等於主題圖。
    let unit = game.party_roster[&game.prep_ids[game.prep_sel as usize]].clone();
    let record = battle::native_item_panel_record_for_unit(Some(&unit)).unwrap();
    let head = if record[6] == 0 { 54 } else { 53 };
    let icon = &set.ui_panel_icons[&head].picture;
    let (ox, oy) = ((101 - 92) * 6, (30 - 7) * 6);
    for (x, y) in [(0, 0), (10, 10), (icon.width - 1, icon.height - 1)] {
        let from = ((y * icon.width + x) * 4) as usize;
        let to = (((oy + y) * status.values.picture.width + ox + x) * 4) as usize;
        assert_eq!(
            status.values.picture.read_pixels()[to..to + 4],
            icon.read_pixels()[from..from + 4],
            "頭像圖示 ({x},{y})"
        );
    }
    // 快取：同一選取回同一份；換選取（紀錄不同的成員）或圖示被改就重做；沒有十張圖示就不畫。
    assert!(Arc::ptr_eq(&game.prepare_modern_hd_preparation_status().unwrap(), &status));
    game.party_roster.get_mut(&game.prep_ids[0]).unwrap().lv += 1;
    let changed = game.prepare_modern_hd_preparation_status().expect("紀錄改了");
    assert!(!Arc::ptr_eq(&changed, &status), "單位紀錄改了卻沿用舊面板");
    let mut bare = set.clone();
    bare.ui_panel_icons.clear();
    let mut g = hd_game(true, Some(bare)).unwrap();
    roster_phase(&mut g);
    assert!(g.prepare_modern_hd_preparation_status().is_none(), "沒有面板圖示就保留原生面板");
    let mut g = hd_game(true, Some(set.clone())).unwrap();
    roster_phase(&mut g);
    let mut icon = (**g.modern_story_portraits.as_mut().unwrap().ui_panel_icons.get(&54).unwrap()).clone();
    icon.digest[0] ^= 1;
    g.modern_story_portraits.as_mut().unwrap().ui_panel_icons.insert(54, Arc::new(icon));
    assert!(g.prepare_modern_hd_preparation_status().is_none(), "圖示被改");
    // 守門。
    for fault in
        ["confirm", "slots", "job", "unselecting", "selection", "no-text", "source", "panel", "prompt", "no-font"]
    {
        let mut g = hd_game(true, Some(set.clone())).unwrap();
        roster_phase(&mut g);
        match fault {
            "confirm" => g.prep_confirm = true,
            "slots" => g.prep_record_slots = true,
            "job" => g.native_class_ui_job = Some(NativeClassUIJob::default()),
            "unselecting" => g.prep_selecting = false,
            "selection" => g.prep_sel = -1,
            "no-text" => g.modern_hd_text = None,
            "source" => Arc::make_mut(&mut g.prep_prompt_source).truncate(10),
            "panel" => g.native_preparation_ui.as_mut().unwrap().roster.as_mut().unwrap().upper_right.pixels[0] ^= 1,
            "prompt" => g.prep_ids.clear(),
            _ => g.font = None,
        }
        assert!(g.prepare_modern_hd_preparation_status().is_none(), "{fault}");
    }
    // 穩定畫面的 HD 層：計入人數與狀態面板；狀態面板用外框 1 與數值層。
    fresh_text(&mut game);
    game.append_modern_hd_preparation_stable_layers();
    let panels = &text(&game).panels;
    assert_eq!(panels.len(), 3, "人數兩個加狀態一個");
    let last = panels.last().unwrap();
    assert_eq!((last.rect, last.status, last.gold), (rect(92, 7, 315, 93), true, false));
    assert!(last.values.is_some());
}

/// 整備名冊階段整個繪圖（城鎮背景、HD 文字層、HD 介面）：圖層依 Go 順序出圖層（游標、面板外框與數值、確認按鈕、文字）。
#[test]
fn roster_phase_draws_every_hd_layer_in_the_go_order() {
    let Some(set) = icon_set() else { return };
    let Some(mut game) = hd_game(true, Some(set)) else { return };
    roster_phase(&mut game);
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_preparation(&mut screen));
    let layers = game.window_layers();
    // Go `DrawFinalScreen`：名冊與對話外框在對話頭像之下（`BelowPortrait`），文字面在頭像之上（`AboveGame`）。
    let above: Vec<&WindowLayer> = layers.iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).collect();
    // 順序：名冊（游標加兩位人物）、對話外框（人數面板兩個，各帶數值或不帶，加狀態面板外框與數值）、文字。
    let rosters =
        above.iter().take_while(|l| l.rect.max.x - l.rect.min.x == 48 && l.rect.max.y - l.rect.min.y == 48).count();
    assert_eq!(rosters, 3, "游標加兩位 HD 人物");
    let chrome_rects: Vec<Rectangle> = above[rosters..].iter().map(|l| l.rect).take(5).collect();
    assert_eq!(
        chrome_rects,
        [
            rect(10, 14, 182, 186),
            rect(10, 14, 182, 186),
            rect(10, 188, 630, 386),
            rect(184, 14, 630, 186),
            rect(184, 14, 630, 186)
        ]
    );
    let text_face = layers.iter().rev().find(|l| l.band == WindowLayerBand::AboveGame).expect("文字面");
    assert_eq!(text_face.rect, rect(0, 0, 640, 400), "文字面在頭像之上");
    assert_eq!(layers.last().unwrap().rect, rect(0, 0, 640, 400), "文字面在最後");
}

/// 正式 HD 圖包：整備的人數面板用真實的人頭圖，狀態面板用真實的面板圖示，整個名冊階段畫得出來。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_preparation_hd_interface_uses_the_registered_icons() {
    let set = real_theme_set();
    assert!(set.ui_embedded_icons.contains_key(&137) && set.ui_panel_icons.len() == 10);
    // 真實主題沒有名冊用的人物群組 50；補上合成的 144×144 人物，其餘（面板、人頭、狀態圖示）都是真實圖包。
    let mut set = set;
    set.map_sprites_hd.insert(50, (0..4).map(|_| Some(cursor_sprite())).collect());
    let mut game = hd_game(true, Some(set.clone())).expect("原版素材與 TTF");
    roster_phase(&mut game);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    let counts = game.prep_counts_hd.clone().expect("人數面板");
    let head = counts.head.as_ref().expect("真實的人頭圖");
    assert!(Arc::ptr_eq(head, &set.ui_embedded_icons[&137]));
    let status = game.prep_status_hd.clone().expect("狀態面板");
    assert_eq!((status.values.picture.width, status.values.picture.height), (223 * 6, 86 * 6));
    assert_eq!(text(&game).panels.len(), 3);
    assert!(game.window_layers().len() > 6);
    // 每幀成本（HD 文字層下整備名冊階段）：快取命中時只剩雜湊核對；量測各個準備函式與整個繪圖。
    let mut time = |label: &str, mut f: Box<dyn FnMut(&mut Game)>| {
        let started = std::time::Instant::now();
        for _ in 0..50 {
            f(&mut game);
        }
        println!("每幀 {label}：{:.3} ms", started.elapsed().as_secs_f64() * 1000.0 / 50.0);
    };
    time(
        "prepare_modern_hd_preparation_counts",
        Box::new(|g| assert!(g.prepare_modern_hd_preparation_counts().is_some())),
    );
    time(
        "prepare_modern_hd_preparation_status",
        Box::new(|g| assert!(g.prepare_modern_hd_preparation_status().is_some())),
    );
    time(
        "prepare_modern_hd_preparation_roster",
        Box::new(|g| assert!(g.prepare_modern_hd_preparation_roster().is_some())),
    );
    // 城鎮來源的複製（Go 以指標共用）：每幀整備名冊與背景各取一份，背景畫兩次填色各合成一次。
    time(
        "prep_town_source.clone()（每幀兩處）",
        Box::new(|g| {
            std::hint::black_box(g.prep_town_source.clone());
        }),
    );
    time(
        "town.compose(Some(0), false)（每幀兩次）",
        Box::new(|g| {
            let town = g.prep_town_source.clone().expect("城鎮來源");
            assert!(town.compose(Some(0), false, town.font.as_ref()).1);
        }),
    );
    time(
        "draw_native_preparation 加 window_layers",
        Box::new(|g| {
            fresh_text(g);
            assert!(g.draw_native_preparation(&mut Picture::new_image(640, 400)));
            assert!(!g.window_layers().is_empty());
        }),
    );
}

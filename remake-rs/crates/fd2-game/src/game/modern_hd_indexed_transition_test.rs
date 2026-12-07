//! #332 第二片：0x24618 索引轉場的 HD 幀測試。
//!
//! Go 對應：`modern_hd_indexed_transition_test.go`（`TestModernHDIndexedTransitionFrozenFramesAndNativeControl`、
//! `...UsesPreviousNativeWork`、`...MaskKeepsFullWorkOrigin`、`...ColdStartRejects`）。Go 的 `applyTheme` 階段式發布與
//! 快取重新驗證（`RejectsBeforePublication`、`StagesAllOwnersAtomically`、`CachedF2Revalidates`）在 Rust 沒有對應：
//! R6 開關前：換主題與換介面時由 `Game::stage_modern_hd_indexed_transition` 重新準備（`restage_*` 測試），主題序號不符的退路另測。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

pub(crate) fn spec() -> campaign::HandlerIndexedTransition {
    campaign::HandlerIndexedTransition {
        tile_x: 6,
        tile_y: 6,
        radial_radius: 10,
        radial_radius_step: 8,
        start_y: 0,
        end_y: 192,
        clip_width: 312,
        clip_height: 192,
        frames: 9,
        frame_delay_ms: 5,
        tail_delay_ms: 500,
        palette_range_start: 0,
        palette_range_end: 255,
        palette_delta_start: 0,
        palette_delta_end: 62,
        palette_delta_step: 2,
        palette_delay_ms: 4,
        ..Default::default()
    }
}

/// 第一章夾具的地圖與一個站在 (6, 5) 的單位（Go `indexedHDTestGame`）。
pub(crate) fn game(theme: Option<ModernStoryPortraitSet>) -> Game {
    let (mut assets, field, _state) = complete_native_map_frame_fixture();
    // 全黑的 DAC 會讓畫面全黑，測試要看得到畫面。
    // 色盤取 0..63 的灰階斜坡：全部同色的調色盤會讓放射重新著色（往 LUT 之後的顏色推）看不出差異。
    assets.palette_dac = (0..256 * 3).map(|n| ((n / 3) >> 2) as u8).collect();
    // 每一張 LUT 都不是全 0：目的端重映射與放射 LUT 才分得出歷史與段數。
    for (k, lut) in assets.luts.iter_mut().enumerate() {
        *lut = (0..=255u8).map(|n| n.wrapping_add(1 + k as u8)).collect();
    }
    let mut unit = battle::Unit::default();
    (unit.x, unit.y, unit.map_selector_key, unit.has_map_selector_key) = (6, 5, 7, true);
    (unit.native_record_byte5, unit.has_native_record_byte5) = (0, true);
    (unit.battle_fig, unit.has_battle_fig) = (9, true);
    (unit.native_record_race, unit.has_native_record_race) = (3, true);
    (unit.native_record_class, unit.has_native_record_class) = (4, true);
    (unit.hp, unit.native_record_word42, unit.has_native_record_word42) = (5, 10, true);
    (unit.native_record_byte6, unit.has_native_record_byte6) = (0, true);
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        story_actors: vec![unit],
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        native_map_work: vec![0; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize],
        native_map_vga: vec![0; indexedmap::NATIVE_MAP_VGA_SIZE as usize],
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g
}

pub(crate) fn hd_theme(groups: i64) -> ModernStoryPortraitSet {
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

/// Go `TestModernHDIndexedTransitionFrozenFramesAndNativeControl`：HD 啟動不改原生製作，41 張幀都在，
/// 事件幀沒有介面與範圍層，調色盤相加步驟共用第九張幀的畫面。
#[test]
fn hd_start_prepares_41_frames_and_keeps_the_native_producer() {
    let mut hd = game(Some(hd_theme(125)));
    let mut native = game(None);
    for g in [&mut hd, &mut native] {
        g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    }
    let (j, original) = (hd.indexed_transition.as_ref().unwrap(), native.indexed_transition.as_ref().unwrap());
    assert!(original.hd_frames.is_empty() && original.hd_theme == 0, "沒有主題就沒有 HD 幀");
    assert_eq!(j.hd_frames.len(), 41);
    assert_eq!(j.hd_theme, hd.modern_theme_token());
    assert_eq!(j.frame_work.len(), 9);
    assert_eq!(
        (&j.frame_work, &j.frame_vga, &j.work, &j.vga, &j.dac, &j.palette),
        (&original.frame_work, &original.frame_vga, &original.work, &original.vga, &original.dac, &original.palette),
        "HD 啟動改變了原生製作"
    );
    assert_eq!((&hd.native_map_work, &hd.native_map_vga), (&native.native_map_work, &native.native_map_vga));
    for (i, frame) in j.hd_frames.iter().enumerate() {
        // 0x246F3 的視窗在 (4,4)，與穩定地圖相同。
        assert!(rect_empty(&frame.viewport) || frame.viewport == modern_hd_map_viewport(), "第 {i} 張的視窗");
        assert!(frame.hud_unit.is_none() && frame.range.is_none() && frame.overlays_above_ui, "第 {i} 張帶了介面");
        let want = if i >= 9 { (i as u8 - 9) * 2 } else { 0 };
        assert_eq!(frame.palette_add6, want, "第 {i} 張的調色盤相加");
        if i >= 9 {
            assert!(
                Arc::ptr_eq(frame.background.as_ref().unwrap(), j.hd_frames[8].background.as_ref().unwrap()),
                "DAC 相位不重新合成索引畫面"
            );
        }
    }
    assert!(!j.hd_frames[0].foreground.is_empty(), "HD 世界物件沒有包含進來");
    assert!(
        j.hd_frames[0].units.is_empty() && j.hd_frames[0].terrain.is_empty(),
        "單位改以前景重新著色，沒有 HD 地形時不畫地形"
    );
}

/// Go `TestModernHDIndexedTransitionUsesPreviousNativeWork`：地面背景接在前一段完整的暫存緩衝上，目的地相依的寫入才一致。
#[test]
fn ground_backgrounds_are_composed_on_the_previous_native_work() {
    let mut g = game(Some(hd_theme(125)));
    {
        let assets = g.native_map_assets.as_mut().unwrap();
        let bank = Arc::make_mut(assets.terrain.as_mut().unwrap());
        for sprite in &mut bank.sprites {
            sprite.mask[0] = 0;
            sprite.remap_mask = vec![0; 576];
            sprite.remap_mask[0] = 1;
        }
    }
    g.m.as_mut().unwrap().native_tile_blit_modes.fill(0);
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    let assets = g.native_map_assets.as_ref().unwrap();
    let input = j.input.input(assets);
    let (frozen, source) = g.freeze_modern_hd_indexed_transition(j, &input).unwrap();
    let mut ground = native_transition_input(&frozen);
    (ground.units, ground.foreground_units) = (Vec::new(), Vec::new());
    for (i, pass) in source.passes.iter().enumerate() {
        let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
        if i > 0 {
            work.copy_from_slice(&j.frame_work[i - 1]);
        }
        let mut vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
        indexedmap::compose_native_transition_frame(&mut work, &mut vga, &ground, *pass, &source.luts[i]).unwrap();
        assert_eq!(vga, source.backgrounds[i], "第 {i} 段的背景失去前一段的完整暫存緩衝");
    }
    // 沒有前一段的歷史（冷的暫存緩衝）會得到不同的背景：夾具確實暴露目的地相依。
    let mut cold_work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
    let mut cold_vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
    indexedmap::compose_native_transition_frame(
        &mut cold_work,
        &mut cold_vga,
        &ground,
        source.passes[1],
        &source.luts[1],
    )
    .unwrap();
    assert_ne!(cold_vga, source.backgrounds[1], "夾具沒有暴露目的地相依的歷史");
}

/// Go `TestModernHDIndexedTransitionMaskKeepsFullWorkOrigin`：放射計數以完整暫存緩衝的位址算，採樣在 `0x8088` 視窗位移之後。
#[test]
fn radial_counts_keep_the_full_work_origin() {
    let inside = |x: i64, y: i64, radial: &fdother::RadialLUTRemap| {
        let dy = (y - radial.center_y).abs() as f64;
        if y < radial.start_y || y >= radial.end_y || dy >= radial.radius as f64 || x < 0 || x >= radial.clip_width {
            return false;
        }
        let span = (((radial.radius * radial.radius) as f64 - dy * dy).sqrt() * radial.scale as f64 / 10.0) as i64;
        x >= radial.center_x - span && x < radial.center_x + span
    };
    for (cx, cy) in [(6, 6), (150, 120), (300, 190)] {
        for step in 0..9 {
            let pass = fdother::build_native_indexed_transition_pass(cx, cy, 10 + step * 8, 0, 192).unwrap();
            let (terrain, objects) = modern_hd_radial_counts(&pass, 0).unwrap();
            for y in 0..192 {
                for x in 0..312 {
                    let (xx, yy) = (72 + x, 72 + y);
                    let (a, b) = (inside(xx, yy, &pass.first_radial), inside(xx, yy, &pass.second_radial));
                    let r = pass.final_rect;
                    let c = xx < r.clip_width
                        && xx >= r.center_x - r.horizontal_radius
                        && xx < r.center_x + r.horizontal_radius
                        && yy >= r.start_y
                        && yy < r.end_y;
                    let tg = u8::from(a) + u8::from(b) + u8::from(c);
                    let ob = u8::from(b) + u8::from(c);
                    assert!(
                        heal_hd_count_at(&terrain, x, y) == tg && heal_hd_count_at(&objects, x, y) == ob,
                        "work origin mismatch center({cx},{cy}) step{step} ({x},{y})"
                    );
                }
            }
        }
    }
    // 視窗外與錯誤的位移。
    assert_eq!(heal_hd_count_at(&[], -1, 0), 0);
    assert_eq!(heal_hd_count_at(&[], 312, 0), 0);
    assert_eq!(heal_hd_count_at(&[], 0, 192), 0);
    let pass = fdother::build_native_indexed_transition_pass(6, 6, 10, 0, 192).unwrap();
    assert!(modern_hd_radial_counts(&pass, -1).is_err());
    assert!(modern_hd_radial_counts(&pass, indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE).is_err());
}

/// Go `TestModernHDIndexedTransitionColdStartRejects`：選到的 HD 人物缺少、沒有圖或尺寸不對時，轉場不啟動，原生狀態不變。
#[test]
fn cold_start_rejects_a_missing_or_malformed_selected_hd_unit() {
    for failure in ["world", "image", "size"] {
        let mut theme = hd_theme(125);
        match failure {
            "world" => {
                theme.map_sprites_hd.remove(&7);
            }
            "image" => theme.map_sprites_hd.get_mut(&7).unwrap().fill(None),
            _ => {
                let small = Arc::new(Picture::from_nrgba(144, 143, &[1, 2, 3, 255].repeat(144 * 143)));
                theme.map_sprites_hd.get_mut(&7).unwrap().fill(Some(small));
            }
        }
        let mut g = game(Some(theme));
        let before = (g.native_map_work.clone(), g.native_map_vga.clone());
        let err = g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap_err();
        assert!(g.indexed_transition.is_none(), "{failure}: 失敗的啟動發布了工作（{}）", err.message());
        assert_eq!((g.native_map_work.clone(), g.native_map_vga.clone()), before, "{failure}");
    }
    // 只有部分人物：失敗即關閉。
    let mut g = game(Some(hd_theme(124)));
    let err = g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap_err();
    assert!(err.message().contains("partial HD world"), "{}", err.message());
    assert!(g.indexed_transition.is_none());
    // 主題在、但沒有任何 HD 地圖人物（只開頭像）：沒有 HD 幀，照原版。
    let mut portrait_only = game(Some(ModernStoryPortraitSet::default()));
    portrait_only.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    assert!(portrait_only.indexed_transition.as_ref().unwrap().hd_frames.is_empty());
}

/// 凍結的輸入必須與工作輸入同一身分、同一素材庫，也必須重新合成出相同的九段；任何一項被改動都失敗即關閉。
#[test]
fn validation_rejects_a_changed_source() {
    let mut g = game(Some(hd_theme(125)));
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    let assets = g.native_map_assets.as_ref().unwrap();
    let input = j.input.input(assets);
    let (frozen, source) = g.freeze_modern_hd_indexed_transition(j, &input).unwrap();
    g.validate_modern_hd_indexed_transition(j, &source, &frozen, &input).unwrap();
    let check = |label: &str,
                 mutate: &dyn Fn(&mut NativeIndexedTransitionJob, &mut ModernHDIndexedTransitionSource),
                 want: &str| {
        let mut job = NativeIndexedTransitionJob {
            frame_vga: j.frame_vga.clone(),
            frame_work: j.frame_work.clone(),
            work: j.work.clone(),
            schedule: j.schedule.clone(),
            ..Default::default()
        };
        let mut source = source.clone();
        mutate(&mut job, &mut source);
        let err = g.validate_modern_hd_indexed_transition(&job, &source, &frozen, &input).expect_err(label);
        assert!(err.message().contains(want), "{label}: want {want:?}, got {:?}", err.message());
    };
    check("frame_vga", &|job, _| job.frame_vga[8][0] ^= 1, "native pass 8 changed");
    check("frame_work", &|job, _| job.frame_work[8][0] ^= 1, "native pass 8 changed");
    check("work", &|job, _| job.work[0] ^= 1, "final work changed");
    check("map", &|_, source| source.map_index += 1, "incomplete producer");
    check(
        "backgrounds",
        &|_, source| {
            source.backgrounds.pop();
        },
        "incomplete producer",
    );
    check(
        "deltas",
        &|job, _| {
            job.schedule.palette_deltas.pop();
        },
        "incomplete producer",
    );
    // 輸入的身分改變（單位換了姿勢）。
    let mut changed = input.clone();
    changed.units[0].pose = 3;
    let err = g.validate_modern_hd_indexed_transition(j, &source, &frozen, &changed).unwrap_err();
    assert!(err.message().contains("frozen source changed"), "{}", err.message());
    // 素材 bank 改成別的位址。
    let mut other = input.clone();
    other.unit_bank = input.terrain_bank;
    let mut swapped = frozen.clone();
    swapped.frame.unit_bank = frozen.frame.terrain_bank;
    let err = g.validate_modern_hd_indexed_transition(j, &source, &swapped, &other).map(|_| ());
    // 兩邊一致地換 bank 不是「素材改變」，而是重新合成不相同。
    assert!(err.is_err());
}

/// 轉場的三個段各畫對的 HD 幀：九段各一張、保持段第九張、調色盤段第 `9 + 步驟` 張。
#[test]
fn draw_picks_the_hd_frame_of_each_phase() {
    let mut g = game(Some(hd_theme(125)));
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let want = |g: &Game, index: usize| -> Arc<ModernHDMapFrame> {
        g.indexed_transition.as_ref().unwrap().hd_frames[index].clone()
    };
    for frame in [0, 3, 8] {
        g.indexed_transition.as_mut().unwrap().frame = frame;
        g.indexed_transition.as_mut().unwrap().drawn = false;
        assert!(g.draw_native_indexed_transition(Some(&mut screen)), "{}", g.load_err);
        assert!(g.indexed_transition.as_ref().unwrap().drawn, "畫出來就承認呈現");
        assert!(g.modern_hd_world_visible);
        assert_eq!(*g.modern_hd_map_presented.as_ref().unwrap(), *want(&g, frame as usize));
    }
    g.indexed_transition.as_mut().unwrap().phase = NATIVE_TRANSITION_TAIL;
    assert!(g.draw_native_indexed_transition(Some(&mut screen)));
    assert_eq!(*g.modern_hd_map_presented.as_ref().unwrap(), *want(&g, 8));
    g.indexed_transition.as_mut().unwrap().phase = NATIVE_TRANSITION_PALETTE;
    for step in [0, 5, 31] {
        g.indexed_transition.as_mut().unwrap().palette_step = step;
        assert!(g.draw_native_indexed_transition(Some(&mut screen)));
        let presented = g.modern_hd_map_presented.as_ref().unwrap();
        assert_eq!(presented.palette_add6, (step * 2) as u8);
        assert_eq!(*presented, *want(&g, 9 + step as usize));
    }
    // 呈現回報（沒有畫面）只核對幀存在。
    g.indexed_transition.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_indexed_transition(None));
    assert!(g.indexed_transition.as_ref().unwrap().drawn);
    // 沒有那一幀：失敗即關閉（記錄錯誤、工作留著、不承認呈現）。
    let j = g.indexed_transition.as_mut().unwrap();
    (j.drawn, j.palette_step) = (false, 32);
    assert!(!g.draw_native_indexed_transition(Some(&mut screen)));
    assert_eq!(g.load_err, "modern HD indexed transition: active frame unavailable");
    assert!(g.indexed_transition.is_some() && !g.indexed_transition.as_ref().unwrap().drawn);
}

/// 建立後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）：退回原生索引畫格，工作照常往下走，不畫過期的 HD 幀。
#[test]
fn a_theme_change_falls_back_to_the_native_indexed_frame() {
    let mut g = game(Some(hd_theme(125)));
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    g.modern_theme_epoch += 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_indexed_transition(Some(&mut screen)));
    assert!(!g.modern_hd_world_visible && g.load_err.is_empty());
    let j = g.indexed_transition.as_ref().unwrap();
    assert!(j.drawn);
    let c = j.palette[usize::from(j.vga[0])];
    assert_eq!(pixel(&screen, 0, 0), [c.r, c.g, c.b, 255]);
}

/// 原版（沒有主題）：畫格、狀態與 ACK 與沒有 HD 程式碼時相同，是 2 倍放大的索引畫面。
#[test]
fn native_draw_is_unchanged_without_a_theme() {
    let mut g = game(None);
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw(&mut screen);
    assert!(!g.modern_hd_world_visible);
    let j = g.indexed_transition.as_ref().unwrap();
    assert!(j.drawn && j.hd_frames.is_empty());
    let c = j.palette[usize::from(j.vga[0])];
    assert_eq!(pixel(&screen, 0, 0), [c.r, c.g, c.b, 255]);
    assert_eq!(pixel(&screen, 1, 1), [c.r, c.g, c.b, 255], "2 倍放大");
}

/// 整條 `Draw`：HD 美術開著時轉場畫在 HD 世界圖上，每個階段都不中止；推進到結束後發布原生緩衝並呼叫 `then`。
#[test]
fn draw_and_step_run_the_whole_transition_with_hd_art() {
    let mut g = game(Some(hd_theme(125)));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = done.clone();
    g.start_native_indexed_transition(
        &spec(),
        "",
        Box::new(move |_| flag.store(true, std::sync::atomic::Ordering::SeqCst)),
    )
    .unwrap();
    let expected_work = g.indexed_transition.as_ref().unwrap().work.clone();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for _ in 0..2000 {
        if g.indexed_transition.is_none() {
            break;
        }
        g.draw(&mut screen);
        assert_eq!(g.load_err, "", "轉場中止");
        g.step_native_indexed_transition();
    }
    assert!(g.indexed_transition.is_none(), "轉場沒有走完");
    assert!(g.native_map_work == expected_work, "結束時發布最後一段的暫存緩衝");
    assert!(g.modern_hd_world_visible);
    let world = g.modern_hd_map_gpu.as_ref().unwrap().world.as_ref().unwrap();
    assert_eq!((world.width, world.height), (1920, 1200));
}

/// 放射計數改變的像素：圓心在單位上、半徑最小的第一段只涵蓋單位中央的幾列，那幾列被重新著色，其餘保持原色。
#[test]
fn radial_recolour_changes_only_the_pixels_inside_the_counts() {
    let mut g = game(Some(hd_theme(125)));
    // 讓 LUT 把每個顏色映到索引 255（白色），重新著色才看得到差異。
    for lut in &mut g.native_map_assets.as_mut().unwrap().luts {
        lut.fill(255);
    }
    // 單位的 HD 矩形是視窗座標 (144..168, 114..138)（HD 世界再加視窗原點 24），加 `0x8088` 的位移（72, 72）是暫存緩衝
    // 座標 (216..240, 186..210)。
    // 放射的圓心與列界線都在暫存緩衝座標：圓心 (228, 190)，單位的第 186 到 191 列在第二次放射與矩形之內，第 192 列起沒有。
    let centred = campaign::HandlerIndexedTransition { tile_x: 228, tile_y: 190, ..spec() };
    g.start_native_indexed_transition(&centred, "", Box::new(|_| {})).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    for index in [0usize, 1, 8] {
        let frame = &j.hd_frames[index];
        assert_eq!(frame.foreground.len(), 1);
        let unit = &frame.foreground[0];
        let pass = fdother::build_native_indexed_transition_pass(228, 190, 10 + index as i64 * 8, 0, 192).unwrap();
        let (_, objects) = modern_hd_radial_counts(&pass, 0).unwrap();
        let image = unit.hd_image.as_ref().unwrap();
        let (mut recoloured, mut untouched) = (0, 0);
        for y in 0..image.height {
            for x in 0..image.width {
                let count = heal_hd_count_at_world(&objects, unit.rect.min.x + x, unit.rect.min.y + y);
                let p = pixel(image, x, y);
                if count == 0 {
                    untouched += 1;
                    assert_eq!(p, [60, 90, 120, 255], "第 {index} 段計數 0 的像素要保持原色 ({x},{y})");
                } else {
                    recoloured += 1;
                    assert_ne!(p, [60, 90, 120, 255], "第 {index} 段計數 {count} 的像素要被重新著色 ({x},{y})");
                    assert_eq!(p[3], 255, "重新著色不改 alpha");
                }
            }
        }
        assert!(recoloured > 0, "第 {index} 段沒有重新著色的像素");
        assert!(untouched > 0, "第 {index} 段不該涵蓋整個單位（第 192 列起沒有放射）");
    }
}

/// Go `color.NRGBAModel.Convert(color.RGBA)` 的逐位元對照（以 16 位元整數除法算）。
#[test]
fn go_nrgba_conversion_matches_the_color_package() {
    // 全不透明與全透明。
    assert_eq!(go_nrgba_from_rgba(ColorRgba { r: 1, g: 2, b: 3, a: 255 }), ColorNrgba { r: 1, g: 2, b: 3, a: 255 });
    assert_eq!(go_nrgba_from_rgba(ColorRgba { r: 0, g: 0, b: 0, a: 0 }), ColorNrgba::default());
    // 半透明：r16 = 100*257，a16 = 128*257，r = (r16*0xffff)/a16 >> 8。
    let c = go_nrgba_from_rgba(ColorRgba { r: 100, g: 50, b: 25, a: 128 });
    let expect = |v: u32| (((v * 257) * 0xffff / (128 * 257)) >> 8) as u8;
    assert_eq!(c, ColorNrgba { r: expect(100), g: expect(50), b: expect(25), a: 128 });
    // 預乘再還原的往返在不透明時不變。
    let n = ColorNrgba { r: 77, g: 200, b: 5, a: 255 };
    let p = n.premultiplied();
    assert_eq!(go_nrgba_from_rgba(p), n);
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）加第一章 map0 的原版素材：HD 地形圖格依放射計數重新著色，41 張幀都畫得出來。
/// 另需原版 FLAME2 與分離素材包。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_indexed_transition_recolours_the_registered_terrain() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    // 轉場用故事演員的輸入：換成一個站在 (3, 2) 的原始單位（map0 的真實地形與素材）。
    let mut unit = game(None).story_actors.remove(0);
    (unit.x, unit.y) = (3, 2);
    (g.st, g.story_actors) = (None, vec![unit]);
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    let started = std::time::Instant::now();
    // 圓心放在暫存緩衝座標 (200, 150)：半徑最小的第一段只涵蓋視窗的一小塊，最後一段涵蓋大部分。
    let centred = campaign::HandlerIndexedTransition { tile_x: 200, tile_y: 150, ..spec() };
    g.start_native_indexed_transition(&centred, "", Box::new(|_| {})).unwrap_or_else(|err| panic!("{}", err.message()));
    let prepared = started.elapsed();
    let j = g.indexed_transition.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), 41);
    let tiles: Vec<usize> = j.hd_frames[..9].iter().map(|frame| frame.terrain.len()).collect();
    assert!(tiles.iter().all(|&n| n >= 104), "每張放射幀都帶 HD 地形圖格：{tiles:?}");
    // 半徑最小的第一段只有圓心附近有放射計數，最後一段涵蓋大部分視窗：兩段的地形圖格內容不同。
    assert!(j.hd_frames[0].terrain != j.hd_frames[8].terrain, "兩段的地形圖格內容相同");
    let mut seen = std::collections::HashSet::new();
    let bytes: usize = j
        .hd_frames
        .iter()
        .flat_map(|frame| frame.terrain.iter().map(|t| &t.image).chain(frame.foreground.iter().map(|f| &f.image)))
        .filter(|image| seen.insert(Arc::as_ptr(image)))
        .map(|image| image.pix.len())
        .sum();
    eprintln!(
        "索引轉場 41 張 HD 幀的製作時間：{prepared:?}，地形圖格數 {tiles:?}，不重複的圖格與前景圖 {} 張共 {} MB",
        seen.len(),
        bytes >> 20
    );
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for index in [0, 4, 8] {
        g.indexed_transition.as_mut().unwrap().frame = index;
        g.frame += 1;
        let drawing = std::time::Instant::now();
        assert!(g.draw_native_indexed_transition(Some(&mut screen)), "第 {index} 段：{}", g.load_err);
        eprintln!("第 {index} 段畫一幀：{:?}", drawing.elapsed());
    }
    // 調色盤相加步驟共用第九張幀的圖，只重合成世界圖。
    g.indexed_transition.as_mut().unwrap().phase = NATIVE_TRANSITION_PALETTE;
    for step in [0, 1] {
        g.indexed_transition.as_mut().unwrap().palette_step = step;
        let drawing = std::time::Instant::now();
        assert!(g.draw_native_indexed_transition(Some(&mut screen)), "調色盤步驟 {step}：{}", g.load_err);
        eprintln!("調色盤步驟 {step} 畫一幀：{:?}", drawing.elapsed());
    }
}

/// 演出進行中開 F2、換主題、關 F2、開與關 F11：每一次下一次繪製畫新主題的 HD 幀（沒有主題畫原生畫格），HD 幀與演出開始時
/// 就帶主題準備的逐位元相同。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_transition() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let mut fresh = game(Some(hd_theme(125)));
    fresh.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let mut g = game(None);
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    assert!(g.indexed_transition.as_ref().unwrap().hd_frames.is_empty());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_indexed_transition(Some(&mut screen)) && !g.modern_hd_world_visible);
    // 開 F2：新主題的 41 張幀，與一開始就帶主題準備的相同。
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    assert_eq!((j.hd_frames.len(), j.hd_theme), (41, g.modern_theme_token()));
    assert_eq!(j.hd_frames, fresh.indexed_transition.as_ref().unwrap().hd_frames, "重新準備與一開始就準備的不同");
    let first = j.hd_frames[0].clone();
    g.indexed_transition.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_indexed_transition(Some(&mut screen)) && g.modern_hd_world_visible);
    // 換另一個主題：新序號，幀重新準備（位址不同、內容相同）。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    assert_ne!(j.hd_theme, before);
    assert!(!Arc::ptr_eq(&j.hd_frames[0], &first) && *j.hd_frames[0] == *first);
    // 開 F11：HD 美術下幀不含介面，重新準備後仍是 41 張而且畫得出來。
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    assert_eq!(g.indexed_transition.as_ref().unwrap().hd_frames.len(), 41);
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    // 關 F2：沒有 HD 幀，畫原生畫格。
    apply_theme(&mut g, None).unwrap();
    let j = g.indexed_transition.as_ref().unwrap();
    assert!(j.hd_frames.is_empty() && j.hd_theme == 0);
    g.modern_hd_world_visible = false;
    g.indexed_transition.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_indexed_transition(Some(&mut screen)) && !g.modern_hd_world_visible);
    assert!(g.indexed_transition.as_ref().unwrap().drawn);
}

/// 新主題只有部分 HD 人物：整個切換失敗，進行中的轉場與主題都沒有改變。
#[test]
fn restage_rejects_a_partial_world_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let mut g = game(Some(hd_theme(125)));
    g.start_native_indexed_transition(&spec(), "", Box::new(|_| {})).unwrap();
    let (token, first) = (g.modern_theme_token(), g.indexed_transition.as_ref().unwrap().hd_frames[0].clone());
    assert!(apply_theme(&mut g, Some(hd_theme(100))).is_err());
    assert_eq!(g.modern_theme_token(), token, "失敗的切換改了主題");
    let j = g.indexed_transition.as_ref().unwrap();
    assert!(j.hd_theme == token && Arc::ptr_eq(&j.hd_frames[0], &first));
}

/// 正式 HD 圖包加 map0 的真實地形：轉場在原版建立，演出途中開 F2 時 41 張 HD 幀（九張放射幀的 HD 地形）依新主題重新準備；
/// 量測切換的時間，之後九段加調色盤步驟都畫得出來。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_indexed_transition_restages_when_the_theme_switches() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::modern_hd_restage::tests::apply_theme;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, _, _)) = ordinary_command_test_game() else { return };
    let mut unit = game(None).story_actors.remove(0);
    (unit.x, unit.y) = (3, 2);
    (g.st, g.story_actors) = (None, vec![unit]);
    let centred = campaign::HandlerIndexedTransition { tile_x: 200, tile_y: 150, ..spec() };
    g.start_native_indexed_transition(&centred, "", Box::new(|_| {})).unwrap_or_else(|err| panic!("{}", err.message()));
    assert!(g.indexed_transition.as_ref().unwrap().hd_frames.is_empty());
    let theme = real_theme_set();
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(theme.clone())).unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("索引轉場途中開 F2，41 張 HD 幀重新準備：{:?}", started.elapsed());
    assert_eq!(g.indexed_transition.as_ref().unwrap().hd_frames.len(), 41);
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(theme)).unwrap();
    eprintln!("索引轉場途中換主題，41 張 HD 幀重新準備：{:?}", started.elapsed());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for index in [0, 4, 8] {
        g.indexed_transition.as_mut().unwrap().frame = index;
        g.frame += 1;
        assert!(g.draw_native_indexed_transition(Some(&mut screen)), "第 {index} 段：{}", g.load_err);
    }
    let j = g.indexed_transition.as_ref().unwrap();
    assert!(j.hd_frames[..9].iter().all(|frame| frame.terrain.len() >= 104), "每張放射幀帶 HD 地形圖格");
}

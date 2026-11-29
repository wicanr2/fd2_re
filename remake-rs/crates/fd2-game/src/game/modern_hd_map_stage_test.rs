//! #334 A 片：第 23 章整張舞台底圖與 HD 圖重新著色（`modern_hd_map_stage.go`）的測試。
//!
//! Go 對應：`modern_hd_map_stage_test.go` 在整條戰役與正式圖包上驗證；Rust 以合成素材（`complete_native_map_frame_fixture`
//! 改成第 23 章、均勻的舞台圖與列旋轉過的暫存面）驗同一批事實：底圖只留在原生地形沒有寫入的像素、列旋轉對得上原生暫存面、
//! 放射重新著色依計數取圖、單位圖依調色盤重新著色。正式圖包的載入（清冊契約、原始來源雜湊）在 `real_art_*` 測試。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

/// 合成的舞台：原生索引面是遞增圖樣，列旋轉 `shift` 後成為暫存面；HD 圖是每個像素都不同的實心圖。
fn stage_fixture(shift: i64) -> (Arc<ModernMapStageHD>, NativeCh23AdapterState) {
    let pixels: Vec<u8> = (0..312 * 192).map(|i| (i % 251) as u8).collect();
    let mut staging = vec![0u8; 312 * 192];
    for y in 0..192usize {
        let src = (y + 192 - shift as usize) % 192;
        staging[y * 312..(y + 1) * 312].copy_from_slice(&pixels[src * 312..(src + 1) * 312]);
    }
    let mut image = Picture::new_image(1872, 1152);
    for (i, p) in image.pixels_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        *p = [(i % 1872) as u8, (i / 1872) as u8, 9, 255];
    }
    let native = figani::Frame { width: 312, height: 192, pixels, mask: vec![255; 312 * 192], ..Default::default() };
    let stage =
        ModernMapStageHD { native, image: Arc::new(image), colours: (0..=255u8).collect(), hash: String::from("h") };
    (Arc::new(stage), NativeCh23AdapterState { staging, row_shift: shift, ..Default::default() })
}

fn stage_game() -> (Game, ModernStoryPortraitSet, NativeCh23AdapterState) {
    let (mut assets, field, state) = complete_native_map_frame_fixture();
    assets.map_index = 23;
    // 地形圖格一半的像素有寫入（0x4dcc6 的透明段留下舞台底圖），其餘不寫。
    if let Some(bank) = assets.terrain.as_mut().map(Arc::make_mut) {
        for sprite in &mut bank.sprites {
            sprite.mask = (0..576).map(|i| u8::from(i % 2 == 0)).collect();
            sprite.remap_mask = vec![0; 576];
        }
    }
    let (stage, adapter) = stage_fixture(5);
    let mut theme = hd_theme(125);
    theme.map_stages.insert(42, stage);
    let g = Game { native_map_assets: Some(assets), m: Some(field), st: Some(state), ..Default::default() };
    (g, theme, adapter)
}

fn input_of(g: &mut Game) -> indexedmap::NativeFrameInput<'static> {
    // 輸入借用素材與狀態；測試在同一個函式裡立刻用完，這裡以 `leak` 取得 'static 方便傳遞（測試程序結束即釋放）。
    let (hud, _) = g.native_map_hud_input();
    let g: &'static Game = Box::leak(Box::new(Game {
        native_map_assets: g.native_map_assets.clone(),
        m: g.m.clone(),
        st: g.st.clone(),
        ..Default::default()
    }));
    build_native_map_frame_input(
        g.native_map_assets.as_ref(),
        g.m.as_ref(),
        g.st.as_ref(),
        NativeMapFrameRuntime { hud, ..Default::default() },
    )
    .expect("輸入")
}

/// 列旋轉與原生暫存面一致才算來源完整（Go `validate`）。
#[test]
fn stage_validates_the_row_rotation_against_the_native_staging() {
    let (stage, state) = stage_fixture(5);
    stage.validate(Some(&state)).unwrap();
    assert!(stage.validate(None).is_err_and(|e| e.message().contains("provenance absent")));
    let mut wrong = state.clone();
    wrong.row_shift = 6;
    assert!(stage.validate(Some(&wrong)).is_err_and(|e| e.message().contains("row rotation changed")));
    let mut short = state.clone();
    short.staging.pop();
    assert!(stage.validate(Some(&short)).is_err_and(|e| e.message().contains("provenance absent")));
    let mut out_of_range = state.clone();
    out_of_range.row_shift = 192;
    assert!(stage.validate(Some(&out_of_range)).is_err());
    let mut bare = (*stage).clone();
    bare.hash.clear();
    assert!(bare.validate(Some(&state)).is_err_and(|e| e.message().contains("wrong size")));
}

/// 底圖只留在原生地形沒有寫入的像素（有寫入的像素透明），來源列依列旋轉取；不是第 23 章、沒有狀態或沒有底圖時回 `None`。
#[test]
fn stage_art_is_visible_only_where_terrain_writes_nothing() {
    let (mut g, theme, state) = stage_game();
    let input = input_of(&mut g);
    let assets = g.native_map_assets.as_ref().unwrap();
    let palette = assets.palette.clone();
    let out = g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, Some(&state), &theme).unwrap().expect("舞台");
    assert_eq!((out.width, out.height), (1872, 1152));
    let (stage, bank) = (&theme.map_stages[&42], input.frame.terrain_bank.unwrap());
    let (mut shown, mut hidden) = (0, 0);
    for row in 0..8i64 {
        for col in 0..13i64 {
            let cell = input.frame.cells
                [((input.frame.camera_y + row) * input.frame.map_width + input.frame.camera_x + col) as usize];
            let tile = i64::from(cell.tile & 0x3ff);
            let frame = fdicon::native_terrain_frame_index(
                tile,
                input.frame.controls[(tile * 4) as usize],
                input.frame.flip,
                input.frame.terrain_cycle,
            )
            .unwrap();
            let sprite = bank.sprite_for(frame / 12, (frame % 12) / 3, frame % 3).unwrap();
            for y in 0..24i64 {
                for x in 0..24i64 {
                    let (dx, dy) = ((col * 24 + x) * 6, (row * 24 + y) * 6);
                    let got = out.read_pixels()[((dy * 1872 + dx) * 4) as usize..][..4].to_vec();
                    if sprite.mask[(y * 24 + x) as usize] != 0 {
                        assert_eq!(got, [0; 4], "地形有寫入的像素要透明 ({col},{row},{x},{y})");
                        hidden += 1;
                    } else {
                        let sy = ((row * 24 + y) * 6 - state.row_shift * 6 + 1152) % 1152;
                        let want = &stage.image.read_pixels()[((sy * 1872 + dx) * 4) as usize..][..4];
                        assert_eq!(got, want, "底圖像素 ({col},{row},{x},{y})");
                        shown += 1;
                    }
                }
            }
        }
    }
    assert!(shown > 0 && hidden > 0, "夾具要同時有透明與有寫入的像素：{shown}、{hidden}");
    // 不適用的情況。
    assert!(g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, None, &theme).unwrap().is_none(), "沒有狀態");
    assert!(
        g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, Some(&state), &hd_theme(125)).unwrap().is_none(),
        "沒有底圖"
    );
    g.native_map_assets.as_mut().unwrap().map_index = 0;
    assert!(
        g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, Some(&state), &theme).unwrap().is_none(),
        "不是第 23 章"
    );
    // 視窗列位移：往上 3 列，底部的列落在視窗外。
    g.native_map_assets.as_mut().unwrap().map_index = 23;
    let shifted = g.prepare_modern_hd_map_stage(&input.frame, &palette, 3, Some(&state), &theme).unwrap().unwrap();
    assert_ne!(shifted, out);
    // 暫存面與底圖的列旋轉對不上時失敗，不畫近似畫面。
    let mut wrong = state.clone();
    wrong.row_shift = 7;
    assert!(g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, Some(&wrong), &theme).is_err());
}

/// 調色盤改變時底圖往新色推（保留 alpha），沒變時沿用原色。
#[test]
fn stage_art_follows_the_palette() {
    let (mut g, theme, state) = stage_game();
    let input = input_of(&mut g);
    let base = g.native_map_assets.as_ref().unwrap().palette.clone();
    let plain = g.prepare_modern_hd_map_stage(&input.frame, &base, -1, Some(&state), &theme).unwrap().unwrap();
    let mut dark = base.clone();
    for c in dark.iter_mut() {
        *c = ColorRgba { r: 0, g: 0, b: 0, a: 255 };
    }
    let black = g.prepare_modern_hd_map_stage(&input.frame, &dark, -1, Some(&state), &theme).unwrap().unwrap();
    for (a, b) in plain.read_pixels().as_chunks::<4>().0.iter().zip(black.read_pixels().as_chunks::<4>().0) {
        assert_eq!(a[3], b[3], "alpha 不變");
        if b[3] == 255 {
            assert_eq!(b[..3], [0, 0, 0], "全黑調色盤把底圖著成黑色");
        }
    }
}

/// 放射重新著色：每個像素取該位置的計數對應的那一張；沒有暫存狀態、計數超出範圍都失敗。
#[test]
fn radial_stage_takes_each_pixel_from_its_count() {
    let (mut g, theme, state) = stage_game();
    let input = input_of(&mut g);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let identity: [[u8; 256]; 4] = std::array::from_fn(|_| std::array::from_fn(|n| n as u8));
    let spec = ModernHDRadialMapSpec {
        input: &input,
        palette: &palette,
        pass: Default::default(),
        lut: &[0; 256],
        work_offset: 0,
        background: None,
        ground: Vec::new(),
        stage: Some(&state),
    };
    let plain = g.prepare_modern_hd_map_stage(&input.frame, &palette, -1, Some(&state), &theme).unwrap().unwrap();
    let size = indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize;
    let counts = vec![2u8; size];
    assert_eq!(g.prepare_modern_hd_radial_stage(&spec, &theme, &counts, &identity).unwrap(), plain);
    assert!(
        g.prepare_modern_hd_radial_stage(&spec, &theme, &vec![9u8; size], &identity)
            .is_err_and(|e| e.message().contains("outside contract"))
    );
    let bare = ModernHDRadialMapSpec { stage: None, ..spec };
    assert!(
        g.prepare_modern_hd_radial_stage(&bare, &theme, &counts, &identity)
            .is_err_and(|e| e.message().contains("absent"))
    );
}

/// 第 23 章的穩定世界：整張舞台底圖是 `terrain[0]`（鋪滿視窗），單位圖依調色盤重新著色（與 `units` 逐項對應），
/// 沒有暫存狀態時沒有底圖。
#[test]
fn steady_world_carries_the_stage_and_coloured_figures() {
    let (mut g, theme, state) = stage_game();
    let input = input_of(&mut g);
    let palette = g.native_map_assets.as_ref().unwrap().palette.clone();
    let (work, vga) = (vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize], vec![0u8; 64000]);
    let with = g.prepare_modern_hd_command_steady_stage(&input, &work, &vga, &palette, &theme, Some(&state)).unwrap();
    assert!(with.stage_art && with.terrain[0].rect == modern_hd_map_viewport());
    assert_eq!((with.terrain[0].image.width, with.terrain[0].image.height), (1872, 1152));
    assert!(!with.units.is_empty() && with.units.iter().all(|unit| unit.colour_image.is_some()));
    let without = g.prepare_modern_hd_command_steady_stage(&input, &work, &vga, &palette, &theme, None).unwrap();
    assert!(!without.stage_art && without.units.iter().all(|unit| unit.colour_image.is_none()));
    assert_eq!(with.terrain.len(), without.terrain.len() + 1);
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）：舞台底圖依清冊契約載入，原始來源（FDOTHER #42）的雜湊與不透明核對通過，
/// 以原生暫存面（不旋轉）驗證來源列。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_map_stage_loads_and_matches_the_original_source() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    let set = real_theme_set();
    let stage = set.map_stages.get(&42).expect("正式圖包有第 23 章舞台底圖");
    assert_eq!((stage.image.width, stage.image.height), (1872, 1152));
    assert_eq!(stage.native.pixels.len(), 312 * 192);
    assert!(stage.native.mask.iter().all(|&m| m == 255) && !stage.colours.is_empty());
    assert!(stage.image.read_pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 255), "完全不透明");
    let state = NativeCh23AdapterState { staging: stage.native.pixels.clone(), ..Default::default() };
    stage.validate(Some(&state)).expect("不旋轉的暫存面與原生索引面相同");
    let mut rotated = state.clone();
    rotated.row_shift = 1;
    assert!(stage.validate(Some(&rotated)).is_err(), "旋轉位移與暫存面不符");
    assert!(set.has_hd);
}

/// 原版 FDOTHER #42 的原生舞台加純色的 HD 重繪（需要原版分離素材包）：整合測試用，暫存底層取原生索引面，列旋轉位移為 0。
pub(crate) fn real_native_stage() -> Option<Arc<ModernMapStageHD>> {
    let source = fdother::load_separated_native_ch23_stage(separated_asset_path("surfaces")).ok()?;
    let native = modern_hd_battle_surface_frame(&source).ok()?;
    let mut image = Picture::new_image(1872, 1152);
    for p in image.pixels_mut().as_chunks_mut::<4>().0 {
        *p = [30, 120, 60, 255];
    }
    let mut seen = [false; 256];
    for &v in &native.pixels {
        seen[usize::from(v)] = true;
    }
    let colours: Vec<u8> = (0..=255u8).filter(|&i| seen[usize::from(i)]).collect();
    Some(Arc::new(ModernMapStageHD { native, image: Arc::new(image), colours, hash: String::from("synthetic") }))
}

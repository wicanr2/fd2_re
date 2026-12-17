//! 世界圖重用：沿用的背景地形層與整張沿用，結果都要和全新合成逐位元組相同。

use super::*;

fn solid(width: i64, height: i64, rgba: [u8; 4]) -> Arc<Picture> {
    Arc::new(Picture::from_nrgba(width, height, &rgba.repeat((width * height) as usize)))
}

fn gradient(width: i64, height: i64, seed: u8) -> Arc<Picture> {
    let mut pix = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let a = if (x + y) % 7 == 0 { 0 } else { 255 };
            pix.extend_from_slice(&[(x as u8).wrapping_add(seed), (y as u8).wrapping_mul(3), seed, a]);
        }
    }
    Arc::new(Picture::from_nrgba(width, height, &pix))
}

fn terrain(seed: u8) -> Vec<ModernHDTerrainDraw> {
    (0..6)
        .map(|i| ModernHDTerrainDraw {
            image: gradient(144, 144, seed.wrapping_add(i as u8)),
            rect: rect(24 + i * 144, 24, 24 + (i + 1) * 144, 168),
            frame: i,
            work_offset: 0,
            scale_to_rect: false,
        })
        .collect()
}

fn frame(terrain: Vec<ModernHDTerrainDraw>, unit_frame: i64, x: i64) -> ModernHDMapFrame {
    ModernHDMapFrame {
        background: Some(gradient(320, 200, 9)),
        ui: Some(solid(320, 200, [0, 0, 0, 0])),
        units: vec![ModernHDMapUnitDraw {
            group: 3,
            frame: unit_frame,
            rect: rect(x, 200, x + 144, 344),
            work_offset: 0,
            palette_band: unit_frame == 1,
            colour_image: None,
        }],
        foreground: vec![ModernHDMapForegroundDraw {
            image: gradient(24, 24, 77),
            rect: rect(300, 300, 444, 444),
            source_frame: 0,
            work_offset: 0,
            blit_mode: 0,
            hd_image: None,
        }],
        terrain,
        ..Default::default()
    }
}

#[test]
fn quality_changes_rebuild_the_map_and_banner_but_keep_the_ui() {
    let mut gpu = ModernHDMapGPU::default();
    let mut f = frame(terrain(13), 0, 1800);
    f.units[0].rect = rect(1800, 1080, 1944, 1224);
    let color = [9, 21, 203, 255];
    f.units[0].colour_image = Some(solid(144, 144, color));
    let theme = ModernStoryPortraitSet::default();
    for (q, scale) in [(HD_TEXTURE_FULL, 6), (HD_TEXTURE_LIGHT, 3), (HD_TEXTURE_BALANCED, 4), (HD_TEXTURE_FULL, 6)] {
        gpu.set_quality(q);
        assert!(!gpu.frame_cache_valid());
        assert!(gpu.banner.is_none());
        let ui = gpu.compose(&f, &theme, Some(("phase", -1))).unwrap().unwrap();
        assert!(Arc::ptr_eq(&ui, f.ui.as_ref().unwrap()));
        let world = gpu.world.clone().unwrap();
        assert_eq!((world.width, world.height), (320 * scale, 200 * scale));
        let at = |x, y| {
            let offset = ((y * world.width + x) * 4) as usize;
            &world.read_pixels()[offset..offset + 4]
        };
        assert_eq!(at(316 * scale - 1, 196 * scale - 1), color);
        assert_ne!(at(316 * scale, 196 * scale - 1), color);
        gpu.compose(&f, &theme, Some(("phase", -1))).unwrap();
        assert!(Arc::ptr_eq(&world, gpu.world.as_ref().unwrap()));
        gpu.compose(&f, &theme, Some(("phase", 1))).unwrap();
        assert_eq!(gpu.world.as_ref().unwrap().bounds(), world.bounds());
    }
    assert_eq!((gpu.rendered, gpu.reused), (8, 4));
}

#[test]
fn reused_world_matches_fresh_composition() {
    let theme = ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: [(3, vec![Some(gradient(144, 144, 1)), Some(gradient(144, 144, 2))])].into(),
        ..Default::default()
    };
    let ground = terrain(10);
    let mut with_range = frame(ground.clone(), 0, 120);
    with_range.range = Some(gradient(320, 200, 40));
    let mut tinted = frame(ground.clone(), 1, 120);
    tinted.palette_add6 = 20;
    let sequence: Vec<(ModernHDMapFrame, Option<(&str, i64)>)> = vec![
        (frame(ground.clone(), 0, 120), None),
        (frame(ground.clone(), 0, 120), None),
        (frame(ground.clone(), 1, 120), None),
        (frame(ground.clone(), 1, 168), None),
        (with_range, None),
        (frame(terrain(30), 1, 168), None),
        (frame(ground.clone(), 0, 120), Some(("第一章", -1))),
        (frame(ground.clone(), 0, 120), Some(("第一章", 3))),
        (tinted, None),
        (frame(ground, 0, 120), None),
    ];
    let mut reused = ModernHDMapGPU::default();
    let mut previous: Option<(Arc<Picture>, usize)> = None;
    for (index, (input, banner)) in sequence.iter().enumerate() {
        let ui = reused.compose(input, &theme, *banner).unwrap();
        let mut fresh = ModernHDMapGPU::default();
        if let Some((name, step)) = banner
            && *step >= 0
        {
            // 橫幅馬賽克取自同名第一次的完整畫面；全新合成器先以同一畫面建立來源。
            fresh.compose(input, &theme, Some((name, -1))).unwrap();
        }
        let expected_ui = fresh.compose(input, &theme, *banner).unwrap();
        assert_eq!(ui, expected_ui, "frame {index}");
        let world = reused.world.clone().unwrap();
        assert_eq!(world.pix, fresh.world.as_ref().unwrap().pix, "frame {index}");
        if let Some((last, last_index)) = &previous
            && sequence[*last_index] == sequence[index]
        {
            assert!(Arc::ptr_eq(last, &world), "identical input {index} recomposed");
        }
        previous = Some((world, index));
    }
}

#[test]
fn failed_composition_does_not_reuse_stale_world() {
    let theme = ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: [(3, vec![Some(gradient(144, 144, 1)), None])].into(),
        ..Default::default()
    };
    let mut renderer = ModernHDMapGPU::default();
    let good = frame(terrain(10), 0, 120);
    renderer.compose(&good, &theme, None).unwrap();
    let before = renderer.world.clone().unwrap();
    assert!(renderer.compose(&frame(terrain(10), 1, 120), &theme, None).is_err());
    assert!(Arc::ptr_eq(&before, renderer.world.as_ref().unwrap()));
    let mut bad_overlay = good.clone();
    bad_overlay.hud.push(ModernHDMapOverlayDraw::default());
    assert!(renderer.compose(&bad_overlay, &theme, None).is_err());
    // 失敗後同一份好輸入要重新合成（上一筆鍵已清除），內容仍與原圖相同。
    renderer.compose(&good, &theme, None).unwrap();
    assert_eq!(renderer.world.as_ref().unwrap().pix, before.pix);
}

/// #332 第一片：HUD 面板與單位補丁在世界圖上的順序（Go `drawHUD`）：面板底圖 → 地形格 → 單位（HD 單位圖，沒有就是原生單位）
/// → 血量；沒有面板時只畫補丁：底圖 → HD 單位圖 → 血量。介面在上層時 HUD 畫在介面之後。
#[test]
fn hud_panel_and_unit_patch_are_drawn_in_go_order() {
    let theme = ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: [(3, vec![Some(solid(144, 144, [10, 200, 10, 255]))])].into(),
        ..Default::default()
    };
    let mut above = vec![0u8; 414 * 204 * 4];
    above[..4].copy_from_slice(&[250, 0, 0, 255]);
    let panel = ModernHDMapHUDPanel {
        rect: rect(900, 700, 900 + 414, 700 + 204),
        base: Some(solid(414, 204, [10, 20, 30, 255])),
        above: Some(Arc::new(Picture::from_nrgba(414, 204, &above))),
        terrain: Some(solid(144, 144, [1, 2, 3, 255])),
        native_unit: Some(solid(144, 144, [4, 5, 6, 255])),
        terrain_hd: false,
    };
    let patch = ModernHDMapHUDUnit {
        unit: ModernHDMapUnitDraw {
            group: 3,
            frame: 0,
            rect: rect(936, 730, 936 + 144, 730 + 144),
            ..Default::default()
        },
        base: Some(solid(24, 24, [7, 7, 7, 255])),
        above: Some(Arc::new(Picture::new_image(24, 24))),
    };
    let at = |world: &Picture, x: i64, y: i64| -> [u8; 4] {
        world.read_pixels()[((y * 1920 + x) * 4) as usize..][..4].try_into().unwrap()
    };
    let compose = |panel: Option<&ModernHDMapHUDPanel>, unit: Option<&ModernHDMapHUDUnit>, above_ui: bool| {
        let mut f = frame(Vec::new(), 0, 120);
        (f.hud_panel, f.hud_unit, f.overlays_above_ui) = (panel.cloned(), unit.cloned(), above_ui);
        let mut gpu = ModernHDMapGPU::default();
        gpu.compose(&f, &theme, None).unwrap();
        gpu.world.clone().unwrap()
    };
    // 面板加 HD 單位：底圖、地形格被 HD 單位圖蓋住（原生單位不畫）、左上角的血量在最上面。
    let world = compose(Some(&panel), Some(&patch), false);
    assert_eq!(at(&world, 910, 710), [10, 20, 30, 255], "面板底圖");
    assert_eq!(at(&world, 900 + 36 + 2, 700 + 30 + 2), [10, 200, 10, 255], "HD 單位圖蓋在地形格上");
    assert_eq!(at(&world, 900, 700), [250, 0, 0, 255], "血量在最上層");
    // 面板沒有 HD 單位補丁時，原生單位圖放在地形格上。
    let world = compose(Some(&panel), None, false);
    assert_eq!(at(&world, 900 + 36 + 2, 700 + 30 + 2), [4, 5, 6, 255]);
    // 只有補丁：24×24 底圖放大 6 倍，HD 單位圖畫在其上（144×144 完全蓋住）。
    let world = compose(None, Some(&patch), false);
    assert_eq!(at(&world, 940, 740), [10, 200, 10, 255]);
    assert_ne!(at(&world, 900, 700), [10, 20, 30, 255], "沒有面板就沒有面板底圖");
    // 介面在上層時 HUD 仍然畫出來，而且在介面之後。
    let world = compose(Some(&panel), Some(&patch), true);
    assert_eq!(at(&world, 910, 710), [10, 20, 30, 255]);
    // 沒有 HD 單位圖或缺補丁圖都是錯誤，不畫近似圖。
    let mut broken = patch.clone();
    broken.unit.group = 99;
    let mut f = frame(Vec::new(), 0, 120);
    f.hud_unit = Some(broken);
    assert!(ModernHDMapGPU::default().compose(&f, &theme, None).is_err());
    let mut f = frame(Vec::new(), 0, 120);
    f.hud_panel = Some(ModernHDMapHUDPanel { rect: panel.rect, ..Default::default() });
    assert!(ModernHDMapGPU::default().compose(&f, &theme, None).is_err());
}

/// HUD 補丁或面板改變時，沿用的世界圖不能被當成相同的（圖層快取鍵含 HUD）。
#[test]
fn hud_changes_invalidate_the_reused_world() {
    let theme = ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: [(3, vec![Some(gradient(144, 144, 1))])].into(),
        ..Default::default()
    };
    let panel = |colour: [u8; 4]| ModernHDMapHUDPanel {
        rect: rect(900, 700, 900 + 414, 700 + 204),
        base: Some(solid(414, 204, colour)),
        above: Some(solid(414, 204, [0; 4])),
        terrain: Some(solid(144, 144, [1, 2, 3, 255])),
        ..Default::default()
    };
    let mut gpu = ModernHDMapGPU::default();
    let mut f = frame(Vec::new(), 0, 120);
    f.hud_panel = Some(panel([10, 20, 30, 255]));
    gpu.compose(&f, &theme, None).unwrap();
    let first = gpu.world.clone().unwrap();
    gpu.compose(&f, &theme, None).unwrap();
    assert!(Arc::ptr_eq(&first, gpu.world.as_ref().unwrap()), "輸入沒變就沿用同一張世界圖");
    f.hud_panel = Some(panel([40, 50, 60, 255]));
    gpu.compose(&f, &theme, None).unwrap();
    let pixel = gpu.world.as_ref().unwrap().read_pixels()[((710 * 1920 + 910) * 4) as usize..][..4].to_vec();
    assert_eq!(pixel, [40, 50, 60, 255]);
}

/// 效能觀測計數（`performance_trace.go` 讀的 `rendered`、`reused`、`terrainUploaded`、`terrainRetained`）：
/// 整張世界圖重畫與沿用各數一次；背景＋地形層重建數不重複的地形圖，沿用時計入保留。
#[test]
fn performance_counters_count_renders_reuse_and_terrain_images() {
    let theme = ModernStoryPortraitSet {
        has_hd: true,
        map_sprites_hd: [(3, vec![Some(gradient(144, 144, 1)), Some(gradient(144, 144, 2))])].into(),
        ..Default::default()
    };
    let counters = |gpu: &ModernHDMapGPU| (gpu.rendered, gpu.reused, gpu.terrain_uploaded, gpu.terrain_retained);
    let mut gpu = ModernHDMapGPU::default();
    assert_eq!(counters(&gpu), (0, 0, 0, 0));
    let ground = terrain(10);
    gpu.compose(&frame(ground.clone(), 0, 120), &theme, None).unwrap();
    assert_eq!(counters(&gpu), (1, 0, 6, 0), "第一張：重畫、六張地形圖都是新的");
    gpu.compose(&frame(ground.clone(), 0, 120), &theme, None).unwrap();
    assert_eq!(counters(&gpu), (1, 1, 6, 0), "輸入相同：整張沿用，地形計數不動");
    gpu.compose(&frame(ground.clone(), 1, 120), &theme, None).unwrap();
    assert_eq!(counters(&gpu), (2, 1, 6, 6), "只有單位變：重畫世界，背景地形層沿用");
    gpu.compose(&frame(terrain(30), 1, 120), &theme, None).unwrap();
    assert_eq!(counters(&gpu), (3, 1, 12, 6), "地形換了：背景地形層重建");
    // 同一張圖畫在多個位置只算一張。
    let shared = gradient(144, 144, 5);
    let repeated: Vec<ModernHDTerrainDraw> = (0..6)
        .map(|i| ModernHDTerrainDraw {
            image: if i % 2 == 0 { shared.clone() } else { gradient(144, 144, 60 + i as u8) },
            rect: rect(24 + i * 144, 24, 24 + (i + 1) * 144, 168),
            frame: i,
            work_offset: 0,
            scale_to_rect: false,
        })
        .collect();
    let repeated = frame(repeated, 1, 120);
    gpu.compose(&repeated, &theme, None).unwrap();
    assert_eq!(counters(&gpu), (4, 1, 12 + 4, 6), "共用的圖只算一次（1 張共用加 3 張各自的）");
    // 指令環畫在世界圖上之後作廢（Go `frameValid = false`）：同樣的輸入也要重畫，背景地形層沿用。
    gpu.last = None;
    gpu.compose(&repeated, &theme, None).unwrap();
    assert_eq!(counters(&gpu), (5, 1, 16, 6 + 4));
}

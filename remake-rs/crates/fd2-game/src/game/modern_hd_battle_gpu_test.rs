//! Go `modern_hd_battle_gpu_test.go` 中不需要 GPU 著色器黃金的部分：計畫驗證、層序、鏡頭、快取與重用、著色器運算。
//! 世界圖在 CPU 合成（`modern_hd_battle_gpu.rs` 檔頭），期望值由獨立算式推出。

use super::*;

fn palette() -> ColorPalette {
    (0..256).map(|i| ColorRgba { r: i as u8, g: (255 - i) as u8, b: ((i * 7) % 256) as u8, a: 255 }).collect()
}

fn plan(base_index: u8) -> ModernHDBattlePlan {
    ModernHDBattlePlan { base: vec![base_index; 64000], palette: palette(), ..Default::default() }
}

fn pixel(world: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * world.width + x) * 4) as usize;
    world.read_pixels()[at..at + 4].try_into().unwrap()
}

fn rgb(index: usize) -> [u8; 4] {
    let c = palette()[index];
    [c.r, c.g, c.b, 255]
}

fn native_layer(x: i64, y: i64, w: i64, h: i64, pixels: Vec<u8>, mask: Vec<u8>) -> ModernHDBattleLayer {
    ModernHDBattleLayer {
        native: figani::Frame { x, y, width: w, height: h, pixels, mask, ..Default::default() },
        rect: rect(x * 6, y * 6, (x + w) * 6, (y + h) * 6),
        fill: -1,
        ..Default::default()
    }
}

fn solid_hd(w: i64, h: i64, c: [u8; 4]) -> Arc<Picture> {
    Arc::new(Picture::from_nrgba(w, h, &c.repeat((w * h) as usize)))
}

fn hd_layer(r: Rectangle, picture: Arc<Picture>, key: &str) -> ModernHDBattleLayer {
    ModernHDBattleLayer { hd: Some(picture), hd_key: key.into(), rect: r, fill: -1, ..Default::default() }
}

#[test]
fn quality_changes_rebuild_battle_with_clipped_fixed_layers() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(7);
    let red = [245, 23, 10, 255];
    let mut layer = hd_layer(rect(1740, 1080, 1860, 1200), solid_hd(120, 120, red), "quality");
    layer.clip = Some(rect(1800, 1080, 1860, 1200));
    layer.screen_fixed = true;
    p.layers.push(layer);
    for (q, s) in [(HD_TEXTURE_FULL, 6), (HD_TEXTURE_BALANCED, 4), (HD_TEXTURE_LIGHT, 3), (HD_TEXTURE_FULL, 6)] {
        gpu.set_quality(q);
        gpu.draw(&p).unwrap();
        let world = gpu.world.clone().unwrap();
        assert_eq!((world.width, world.height), (320 * s, 200 * s));
        assert_eq!(pixel(&world, 300 * s - 1, 190 * s), rgb(7));
        assert_eq!(pixel(&world, 300 * s, 190 * s), red);
        assert_eq!(pixel(&world, 310 * s - 1, 200 * s - 1), red);
        gpu.draw(&p).unwrap();
        assert!(Arc::ptr_eq(&world, gpu.world.as_ref().unwrap()));
    }
    assert_eq!((gpu.rendered, gpu.reused), (4, 4));
}

#[test]
fn base_is_the_native_plane_scaled_six_times_in_the_palette() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(7);
    p.base[3 * 320 + 5] = 200;
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    assert_eq!((world.width, world.height), (1920, 1200));
    assert_eq!(pixel(&world, 0, 0), rgb(7));
    assert_eq!(pixel(&world, 1919, 1199), rgb(7));
    // 原生 (5,3) 放大成 6×6，邊界逐格。
    for (x, y, want) in [(30, 18, 200), (35, 23, 200), (29, 18, 7), (36, 18, 7), (30, 17, 7), (30, 24, 7)] {
        assert_eq!(pixel(&world, x, y), rgb(want), "({x},{y})");
    }
    assert_eq!((gpu.rendered, gpu.reused), (1, 0));
}

#[test]
fn native_layers_keep_the_mask_and_draw_at_the_plan_rectangle() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(0);
    // 3×2，遮罩讓 (1,0) 與 (2,1) 透明。
    p.layers.push(native_layer(10, 20, 3, 2, vec![50, 51, 52, 53, 54, 55], vec![255, 0, 255, 255, 255, 0]));
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    for (nx, ny, want) in [(0, 0, 50), (1, 0, 0), (2, 0, 52), (0, 1, 53), (1, 1, 54), (2, 1, 0)] {
        for (dx, dy) in [(0, 0), (5, 5)] {
            let (x, y) = ((10 + nx) * 6 + dx, (20 + ny) * 6 + dy);
            assert_eq!(pixel(&world, x, y), rgb(want), "native ({nx},{ny}) +({dx},{dy})");
        }
    }
}

#[test]
fn hd_layers_draw_one_to_one_with_alpha_and_opacity() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(0);
    let mut half = hd_layer(rect(100, 100, 112, 112), solid_hd(12, 12, [200, 100, 50, 255]), "a");
    half.opacity = Some(0.5);
    p.layers.push(half);
    p.layers.push(hd_layer(rect(300, 100, 312, 112), solid_hd(12, 12, [200, 100, 50, 128]), "b"));
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    let background = rgb(0);
    let near = |got: [u8; 4], want: [u8; 4]| got.iter().zip(&want).all(|(a, b)| a.abs_diff(*b) <= 1);
    // 不透明 HD 層疊在不透明底圖上：世界仍是不透明，結果是 50% 混合。
    let half_px = pixel(&world, 105, 105);
    assert!(
        near(half_px, [100 + background[0] / 2, 50 + background[1] / 2, 25 + background[2] / 2, 255]),
        "{half_px:?} {background:?}"
    );
    assert_eq!(pixel(&world, 99, 105), background);
    assert_eq!(pixel(&world, 112, 105), background);
    // 128/255 的 alpha 同樣混合；世界保持不透明。
    let soft = pixel(&world, 305, 105);
    assert_eq!(soft[3], 255);
    assert!(soft[0] > background[0] && soft[0] < 200 + background[0]);
}

#[test]
fn fill_33_subtract_and_mix_apply_to_the_texture_texels() {
    let pal = palette();
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(0);
    let mut filled = hd_layer(rect(0, 0, 6, 6), solid_hd(6, 6, [10, 20, 30, 255]), "f");
    filled.fill = 33;
    p.layers.push(filled);
    p.layers.push(hd_layer(rect(60, 0, 66, 6), solid_hd(6, 6, [255, 255, 255, 255]), "s"));
    // 保留調色盤的層（面板文字）不受減色與混合。
    let mut kept = hd_layer(rect(120, 0, 126, 6), solid_hd(6, 6, [255, 255, 255, 255]), "k");
    kept.preserve_palette = true;
    p.layers.push(kept);
    // 原生層沒有 HD：只吃填色，不吃減色。
    let mut native = native_layer(0, 5, 1, 1, vec![200], vec![255]);
    native.fill = 33;
    p.layers.push(native);
    p.hd_subtract = 0.25;
    p.hd_mix = 0.5;
    p.hd_target = [0.0, 1.0, 0.0];
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    let near = |got: [u8; 4], want: [f32; 3]| (0..3).all(|i| (f32::from(got[i]) - want[i]).abs() <= 2.0);
    // 填色：palette[33] 先減 0.25 再朝綠色混合一半。
    let fill = |c: u8| ((f32::from(c) / 255.0 - 0.25).max(0.0) * 0.5) * 255.0;
    let fill_g = |c: u8| ((f32::from(c) / 255.0 - 0.25).max(0.0) * 0.5 + 0.5) * 255.0;
    let (r, g, b) = (pal[33].r, pal[33].g, pal[33].b);
    assert!(near(pixel(&world, 3, 3), [fill(r), fill_g(g), fill(b)]), "{:?}", pixel(&world, 3, 3));
    // 白色減 0.25 得 0.75，再混綠：R、B = 0.375，G = 0.875。
    assert!(near(pixel(&world, 63, 3), [95.6, 223.1, 95.6]), "{:?}", pixel(&world, 63, 3));
    assert_eq!(pixel(&world, 123, 3), [255, 255, 255, 255]);
    // 原生層：只填色，沒有減色與混合。
    assert_eq!(pixel(&world, 2, 33), [pal[33].r, pal[33].g, pal[33].b, 255]);
}

#[test]
fn clip_limits_a_layer_and_screen_fixed_layers_ignore_the_camera() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(0);
    let mut clipped = hd_layer(rect(0, 0, 60, 60), solid_hd(10, 10, [255, 0, 0, 255]), "c");
    clipped.clip = Some(rect(20, 20, 40, 40));
    p.layers.push(clipped);
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    assert_eq!(pixel(&world, 25, 25), [255, 0, 0, 255]);
    assert_eq!(pixel(&world, 19, 25), rgb(0));
    assert_eq!(pixel(&world, 40, 25), rgb(0));
    assert_eq!(pixel(&world, 25, 40), rgb(0));
    // 空裁切整層略過。
    p.layers[0].clip = Some(rect(30, 30, 30, 50));
    gpu.draw(&p).unwrap();
    assert_eq!(pixel(gpu.world.as_ref().unwrap(), 25, 25), rgb(0));
}

#[test]
fn camera_zoom_scales_about_the_world_centre_except_screen_fixed_layers() {
    let mut p = plan(1);
    p.base[100 * 320 + 160] = 9; // 原生 (160,100)：世界 (960..966, 600..606)
    p.camera_zoom = 1.07;
    let mut fixed = hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [0, 0, 255, 255]), "fixed");
    fixed.screen_fixed = true;
    p.layers.push(fixed);
    p.layers.push(hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [255, 0, 0, 255]), "moving"));
    let mut gpu = ModernHDBattleGPU::default();
    gpu.draw(&p).unwrap();
    let world = gpu.world.clone().unwrap();
    // 世界中心 (960,600) 附近仍是原生 (160,100) 放大後的像素。
    assert_eq!(pixel(&world, 962, 602), rgb(9));
    // 固定層不隨鏡頭移動：左上角 (0,0) 仍是它的色；移動層被推到 (-34.2,-21.3) 之外一部分。
    assert_eq!(pixel(&world, 5, 5), [0, 0, 255, 255]);
    // 鏡頭放大使角落的底圖仍填滿整張世界。
    assert_eq!(pixel(&world, 1919, 1199), rgb(1));
    // 縮放超出 1.07、小於 1 或非數值的鏡頭都拒絕。
    for zoom in [1.08, 0.99, f64::NAN, f64::INFINITY] {
        p.camera_zoom = zoom;
        assert!(gpu.draw(&p).is_err(), "zoom {zoom}");
    }
}

#[test]
fn camera_geometry_and_clip_follow_the_world_centre() {
    let mut g = GeoM::default();
    modern_battle_camera_geometry(&mut g, 1.0, rect(0, 0, 1920, 1200));
    assert_eq!((g.element(0, 0), g.element(0, 2)), (1.0, 0.0));
    modern_battle_camera_geometry(&mut g, 1.07, rect(0, 0, 1920, 1200));
    assert!((g.element(0, 0) - 1.07).abs() < 1e-12 && (g.element(1, 1) - 1.07).abs() < 1e-12);
    assert!((g.element(0, 2) - (-0.07 * 960.0)).abs() < 1e-9 && (g.element(1, 2) - (-0.07 * 600.0)).abs() < 1e-9);
    assert_eq!(modern_battle_camera_clip(rect(10, 20, 30, 40), 1.0), rect(10, 20, 30, 40));
    let clip = modern_battle_camera_clip(rect(100, 100, 200, 200), 1.07);
    let (ox, oy) = ((1.0 - 1.07) * 1920.0 / 2.0, (1.0 - 1.07) * 1200.0 / 2.0);
    let (f, c) = (f64::floor, f64::ceil);
    assert_eq!(
        clip,
        rect(
            f(100.0 * 1.07 + ox) as i64,
            f(100.0 * 1.07 + oy) as i64,
            c(200.0 * 1.07 + ox) as i64,
            c(200.0 * 1.07 + oy) as i64
        )
    );
}

#[test]
fn presentation_zoom_follows_the_smoothstep_from_the_first_frame_of_an_owner() {
    let mut gpu = ModernHDBattleGPU { owner: Some(OwnerToken(1)), theme: 5, ..Default::default() };
    assert_eq!(gpu.presentation_zoom(100, 1.07), 1.0);
    assert!((gpu.presentation_zoom(127, 1.07) - 1.035).abs() < 1e-12, "半程是 smoothstep(0.5) = 0.5");
    assert!((gpu.presentation_zoom(154, 1.07) - 1.07).abs() < 1e-12);
    assert!((gpu.presentation_zoom(500, 1.07) - 1.07).abs() < 1e-12, "t 夾在 1");
    // 換擁有者或主題：鏡頭重新開始。
    gpu.owner = Some(OwnerToken(2));
    assert_eq!(gpu.presentation_zoom(300, 1.07), 1.0);
    gpu.theme = 6;
    assert_eq!(gpu.presentation_zoom(310, 1.07), 1.0);
    // 沒有啟用的鏡頭在下一次要求時重新開始。
    gpu.camera_active = false;
    assert_eq!(gpu.presentation_zoom(400, 1.07), 1.0);
}

#[test]
fn identical_plans_reuse_the_world_and_failed_plans_keep_the_previous_one() {
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(3);
    p.layers.push(hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [9, 9, 9, 255]), "k"));
    gpu.draw(&p).unwrap();
    let first = gpu.world.clone().unwrap();
    gpu.draw(&p).unwrap();
    assert!(Arc::ptr_eq(&first, gpu.world.as_ref().unwrap()), "same plan must not redraw");
    assert_eq!((gpu.rendered, gpu.reused), (1, 1));
    // 任何輸入改變就重畫：底圖、調色盤、層。
    let mut changed = p.clone();
    changed.base[0] = 4;
    gpu.draw(&changed).unwrap();
    assert!(!Arc::ptr_eq(&first, gpu.world.as_ref().unwrap()));
    let second = gpu.world.clone().unwrap();
    let mut recolour = changed.clone();
    recolour.palette[4].r ^= 1;
    gpu.draw(&recolour).unwrap();
    assert!(!Arc::ptr_eq(&second, gpu.world.as_ref().unwrap()));
    let third = gpu.world.clone().unwrap();
    // 錯誤的計畫：不動上一張世界，也不留下半張。
    let mut bad = recolour.clone();
    bad.layers[0].fill = 5;
    assert!(gpu.draw(&bad).is_err());
    assert!(Arc::ptr_eq(&third, gpu.world.as_ref().unwrap()));
    gpu.draw(&recolour).unwrap();
    assert_eq!(gpu.reused, 2, "the previous frame is still the valid cached frame");
    // 重設來源讓下一次一定重畫。
    gpu.reset_sources();
    gpu.draw(&recolour).unwrap();
    assert!(!Arc::ptr_eq(&third, gpu.world.as_ref().unwrap()));
}

#[test]
fn invalid_plans_are_rejected_before_drawing() {
    let mut gpu = ModernHDBattleGPU::default();
    let ok = {
        let mut p = plan(0);
        p.layers.push(hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [1, 2, 3, 255]), "k"));
        p
    };
    gpu.draw(&ok).unwrap();
    let with = |change: &dyn Fn(&mut ModernHDBattlePlan)| {
        let mut p = ok.clone();
        change(&mut p);
        p
    };
    let cases: Vec<(&str, ModernHDBattlePlan)> = vec![
        ("short base", with(&|p| p.base.truncate(63999))),
        ("short palette", with(&|p| p.palette.truncate(255))),
        ("transparent palette", with(&|p| p.palette[9].a = 200)),
        ("subtract", with(&|p| p.hd_subtract = 1.5)),
        ("subtract nan", with(&|p| p.hd_subtract = f32::NAN)),
        ("mix", with(&|p| p.hd_mix = -0.1)),
        ("tint", with(&|p| p.hd_target[1] = 2.0)),
        ("opacity", with(&|p| p.layers[0].opacity = Some(1.5))),
        ("empty rect", with(&|p| p.layers[0].rect = rect(5, 5, 5, 9))),
        ("huge rect", with(&|p| p.layers[0].rect = rect(0, 0, 1 << 21, 10))),
        ("fill", with(&|p| p.layers[0].fill = 7)),
        (
            "clip order",
            with(&|p| p.layers[0].clip = Some(Rectangle { min: Point { x: 9, y: 0 }, max: Point { x: 2, y: 4 } })),
        ),
        ("clip range", with(&|p| p.layers[0].clip = Some(rect(0, 0, 1 << 21, 4)))),
        ("no key", with(&|p| p.layers[0].hd_key.clear())),
        ("huge hd", with(&|p| p.layers[0].hd = Some(Arc::new(Picture::new_image(6145, 1))))),
        (
            "native shape",
            with(&|p| {
                p.layers[0].hd = None;
                p.layers[0].native =
                    figani::Frame { width: 2, height: 2, pixels: vec![0; 3], mask: vec![0; 3], ..Default::default() };
            }),
        ),
        ("packed without colours", with(&|p| p.layers[0].packed_shader = 0x2b0)),
    ];
    for (what, bad) in cases {
        assert!(gpu.draw(&bad).is_err(), "{what}: invalid plan drawn");
    }
}

#[test]
fn particles_draw_above_world_layers_and_below_screen_fixed_layers() {
    let mut p = plan(0);
    let mut fixed = hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [1, 1, 1, 255]), "fixed");
    fixed.screen_fixed = true;
    let world = hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [2, 2, 2, 255]), "world");
    p.layers = vec![fixed.clone(), world.clone()];
    p.particles = vec![hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [3, 3, 3, 255]), "ember")];
    let keys: Vec<&str> = p.all_layers().iter().map(|layer| layer.hd_key.as_str()).collect();
    assert_eq!(keys, ["world", "ember", "fixed"]);
    // 沒有粒子時維持計畫的層序。
    p.particles.clear();
    let keys: Vec<&str> = p.all_layers().iter().map(|layer| layer.hd_key.as_str()).collect();
    assert_eq!(keys, ["fixed", "world"]);
    let mut gpu = ModernHDBattleGPU::default();
    p.particles = vec![hd_layer(rect(0, 0, 12, 12), solid_hd(12, 12, [3, 3, 3, 255]), "ember")];
    gpu.draw(&p).unwrap();
    assert_eq!(pixel(gpu.world.as_ref().unwrap(), 4, 4), [1, 1, 1, 255], "screen-fixed is last");
}

#[test]
fn packed_layers_recolour_the_hd_texture_and_cache_it() {
    // 原生導引畫格：像素是 0xb0 起的索引（command6 公式），HD 圖的顏色往導引色差靠。
    let native = figani::Frame {
        width: 1,
        height: 1,
        pixels: vec![0xb0 + (((7 + 2) & 7) as u8)],
        mask: vec![255],
        ..Default::default()
    };
    let mut gpu = ModernHDBattleGPU::default();
    let mut p = plan(0);
    let pal = palette();
    let mut layer = hd_layer(rect(0, 0, 6, 6), solid_hd(6, 6, [pal[7].r, pal[7].g, pal[7].b, 255]), "packed");
    layer.native = native;
    layer.packed_shader = 0x2b0;
    layer.packed_colours = vec![7];
    p.layers.push(layer);
    gpu.draw(&p).unwrap();
    // 單一色彩的色差插值：權重全落在索引 7，結果等於目標索引 (7+2)&7+0xb0 的色。
    let to = ((7 + 2) & 7) + 0xb0;
    let got = pixel(gpu.world.as_ref().unwrap(), 3, 3);
    assert_eq!(got, [pal[to].r, pal[to].g, pal[to].b, 255]);
    assert_eq!(gpu.packed.len(), 1);
    // 同一貼圖鍵再畫（換底圖讓畫格重做）不再重新著色。
    p.base[0] = 1;
    gpu.draw(&p).unwrap();
    assert_eq!(gpu.packed.len(), 1);
}

/// 底圖的快速填列與通式 `draw_image` 逐位元相同（任意調色盤、任意索引）。
#[test]
fn base_fast_path_equals_the_generic_draw() {
    let palette_bytes = modern_hd_battle_palette(&palette()).unwrap();
    let base: Vec<u8> = (0..64000u32).map(|i| (i.wrapping_mul(2654435761) >> 11) as u8).collect();
    let mut fast = Picture::new_image(MODERN_HD_WIDTH, MODERN_HD_HEIGHT);
    fill_scaled_base(&mut fast, &base, &palette_bytes);
    let mut source = Picture::new_image(320, 200);
    for (dst, &pixel) in source.pixels_mut().as_chunks_mut::<4>().0.iter_mut().zip(&base) {
        dst.copy_from_slice(&palette_bytes[pixel as usize * 4..pixel as usize * 4 + 4]);
    }
    let mut generic = Picture::new_image(MODERN_HD_WIDTH, MODERN_HD_HEIGHT);
    let mut op = DrawImageOptions::default();
    op.geo_m.scale(6.0, 6.0);
    generic.draw_image(&source, &op);
    assert!(fast.read_pixels() == generic.read_pixels(), "fast base differs from draw_image");
}

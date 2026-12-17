//! Go 來源：`remake/cmd/fd2/shot_test.go`（`:10` `TestCaptureShotRejectsLoadError`）。
//!
//! 另測成功輸出 PNG 加旁車、HD 世界圖合成與尺寸拒收、
//! 旁車寫不出去時不留圖。

use super::*;

fn blank_screen() -> Picture {
    Picture::new_image(640, 400)
}

/// Go：`shot_test.go:10` `TestCaptureShotRejectsLoadError`
///
/// Go 傳 `nil` 畫面；Rust 的參數是 `&Picture`，傳一張空白畫面。期望值不變：`shotTaken` 為真、輸出檔不存在。
#[test]
fn test_capture_shot_rejects_load_error() {
    let dir = crate::test_support::temp_dir("capture_shot_rejects_load_error");
    let path = dir.join("rejected.png");
    let mut g = Game {
        shot_path: path.to_string_lossy().into_owned(),
        load_err: "native map assets/field unavailable".into(),
        ..Default::default()
    };

    g.capture_shot(&blank_screen());

    assert!(g.shot_taken, "rejected screenshot must close the bounded capture run");
    assert!(!path.exists(), "rejected screenshot must not create evidence file");
}

/// Rust 新增：沒有錯誤時寫出 640x400 PNG；指定 `FD2_SHOT_STATE` 時另寫旁車 JSON。
///
/// 環境變數要由子行程帶入（`set_var` 禁用），見 `f_child_env`。
#[test]
fn capture_shot_writes_png_and_state_trace() {
    let name = "capture_shot_writes_png_and_state_trace";
    let Some(dir) = f_child_env(module_path!(), name, |dir| vec![("FD2_SHOT_STATE", dir.join("state.json").into())])
    else {
        return;
    };
    let path = dir.join("shot.png");
    let mut g = Game { shot_path: path.to_string_lossy().into_owned(), frame: 12, gold: 5, ..Default::default() };
    g.capture_shot(&blank_screen());
    assert!(g.shot_taken && g.load_err.is_empty(), "load_err={}", g.load_err);

    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).expect("PNG 檔")));
    let reader = decoder.read_info().expect("PNG 標頭");
    let info = reader.info();
    assert_eq!((info.width, info.height), (640, 400));

    let raw = std::fs::read(dir.join("state.json")).expect("旁車檔");
    let trace: ScreenshotStateTrace = serde_json::from_slice(&raw).expect("旁車 JSON");
    assert_eq!((trace.frame, trace.gold), (12, 5));
}

/// Rust 新增：旁車路徑不可寫時，`load_err` 記下原因，且不輸出圖片（Go 回傳 `writeShotStateTrace` 的錯誤後同樣不存圖）。
#[test]
fn capture_shot_rejects_unwritable_state_trace() {
    let name = "capture_shot_rejects_unwritable_state_trace";
    let Some(dir) = f_child_env(module_path!(), name, |dir| {
        vec![("FD2_SHOT_STATE", dir.join("no-such-dir").join("state.json").into())]
    }) else {
        return;
    };
    let path = dir.join("shot.png");
    let mut g = Game { shot_path: path.to_string_lossy().into_owned(), ..Default::default() };
    g.capture_shot(&blank_screen());
    assert!(g.shot_taken);
    assert!(g.load_err.starts_with("截圖狀態追蹤："), "load_err={}", g.load_err);
    assert!(!path.exists(), "旁車失敗時不得輸出圖片");
}

#[test]
fn capture_shot_samples_pixel_centres_and_overlays_ui() {
    for (scale, expected) in [(6, 80), (4, 40), (3, 20)] {
        let mut world = Picture::new_image(320 * scale, 200 * scale);
        let stride = world.width as usize * 4;
        for y in 0..3 {
            for x in 0..3 {
                let i = y * stride + x * 4;
                world.pixels_mut()[i..i + 4].copy_from_slice(&[(x * 32 + y * 48) as u8, 0, 0, 255]);
            }
        }
        let mut gpu = ModernHDMapGPU::default();
        gpu.world = Some(Arc::new(world));
        let mut g = Game { modern_hd_world_visible: true, modern_hd_map_gpu: Some(gpu), ..Default::default() };
        let mut screen = blank_screen();
        assert_eq!(&g.modern_hd_map_logical_image(&screen).unwrap().read_pixels()[..4], &[expected, 0, 0, 255]);
        let mut battle = ModernHDBattleGPU::default();
        let mut backdrop = Picture::new_image(320 * scale, 200 * scale);
        backdrop.fill(ColorRgba { r: 0, g: 255, b: 0, a: 255 });
        battle.world = Some(Arc::new(backdrop));
        g.modern_hd_battle_visible = true;
        g.modern_hd_battle_gpu = Some(battle);
        screen.pixels_mut()[..4].copy_from_slice(&[0, 0, 128, 128]);
        let out = g.modern_hd_map_logical_image(&screen).unwrap();
        assert_eq!(&out.read_pixels()[..4], &[0, 127, 128, 255]);
        assert_eq!(&out.read_pixels()[640 * 400 * 4 - 4..], &[0, 255, 0, 255]);
    }
}

#[test]
fn capture_shot_rejects_invalid_hd_world_then_writes_valid_world() {
    let name = "capture_shot_rejects_invalid_hd_world_then_writes_valid_world";
    let Some(dir) = f_child_env(module_path!(), name, |dir| vec![("FD2_SHOT_STATE", dir.join("state.json").into())])
    else {
        return;
    };
    let path = dir.join("shot.png");
    let mut gpu = ModernHDMapGPU::default();
    gpu.world = Some(Arc::new(Picture::new_image(1920, 1199)));
    let mut g = Game {
        shot_path: path.to_string_lossy().into_owned(),
        modern_hd_world_visible: true,
        modern_hd_map_gpu: Some(gpu),
        ..Default::default()
    };
    assert!(g.modern_hd_map_logical_image(&blank_screen()).is_err());
    g.capture_shot(&blank_screen());
    assert!(g.shot_taken);
    assert!(g.load_err.contains("尺寸"), "load_err={}", g.load_err);
    assert!(!path.exists(), "HD 世界圖不得輸出近似圖");
    assert!(!dir.join("state.json").exists(), "HD 世界圖被拒時不留旁車");

    let mut world = Picture::new_image(960, 600);
    world.fill(ColorRgba { r: 12, g: 34, b: 56, a: 255 });
    g.modern_hd_map_gpu.as_mut().unwrap().world = Some(Arc::new(world));
    g.load_err.clear();
    g.shot_taken = false;
    g.draw_capture_shot_point(&mut blank_screen());
    assert!(g.shot_taken && g.load_err.is_empty() && dir.join("state.json").exists());
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height, info.color_type), (640, 400, png::ColorType::Rgb));
    assert!(pixels.as_chunks::<3>().0.iter().all(|rgb| *rgb == [12, 34, 56]));

    // 沒有世界圖時回邏輯畫面本身。
    let g = Game::default();
    let screen = blank_screen();
    assert!(std::ptr::eq(g.modern_hd_map_logical_image(&screen).unwrap().as_ref(), &screen));
}

/// Go：`packaged_startup_test.go:83` `TestChapterZeroFastForwardReachesFirstBattle`
///
/// 第 0 章的開場、字幕與演出全部快轉後，停在第一關的戰鬥節點。環境變數由子行程帶入。
#[test]
fn test_chapter_zero_fast_forward_reaches_first_battle() {
    if crate::test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let name = "test_chapter_zero_fast_forward_reaches_first_battle";
    let envs = |dir: &std::path::Path| {
        vec![
            ("XDG_DATA_HOME", dir.into()),
            ("FD2_TITLE", "0".into()),
            ("FD2_MUTE", "1".into()),
            ("FD2_CAMPAIGN", "canonical".into()),
            ("FD2_NATIVE_SAVE", "".into()),
        ]
    };
    if f_child_env(module_path!(), name, envs).is_none() {
        return;
    }
    let mut g = load_game().expect("loadGame");
    assert!(g.load_err.is_empty(), "載入第 0 章：{}", g.load_err);
    g.fast_forward_shot_campaign().expect("fastForwardShotCampaign");
    let camp = g.camp.as_ref().unwrap();
    assert!(
        camp.node().is_some_and(|n| n.r#type == "battle") && camp.node_id() == "battle_ch01",
        "第 0 章未抵達第一關：node={:?}",
        camp.node_id()
    );
}

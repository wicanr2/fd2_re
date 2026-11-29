//! #332 第一片：金框指令圖示的測試。Go 對應：`modern_gold_action.go` 沒有獨立的單元測試，這裡驗幾何、顏色順序與快取。

use super::*;

/// 24×20 的基底格：左上 4×4 是金色筆畫（紅 255、綠 200、藍 40），其餘是索引 0（透明）。
fn base_cell(height: i64) -> fdother::RawCell {
    let mut pixels = vec![0u8; (24 * height) as usize];
    for y in 4..8 {
        for x in 4..8 {
            pixels[(y * 24 + x) as usize] = 1;
        }
    }
    fdother::RawCell { width: 24, height, pixels }
}

fn palette() -> ColorPalette {
    let mut palette = vec![ColorRgba { r: 0, g: 0, b: 0, a: 255 }; 256];
    palette[1] = ColorRgba { r: 255, g: 200, b: 40, a: 255 };
    palette
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

#[test]
fn gradient_clamps_to_the_ends_and_mixes_between_stops() {
    let stops = [GoldStop { at: 0.0, colour: [0, 0, 0] }, GoldStop { at: 1.0, colour: [200, 100, 50] }];
    assert_eq!(gold_gradient(&stops, -1.0), [0, 0, 0]);
    assert_eq!(gold_gradient(&stops, 2.0), [200, 100, 50]);
    // 0.5 取整：100、50、25，沒有半格誤差。
    assert_eq!(gold_gradient(&stops, 0.5), [100, 50, 25]);
    // Go `math.Round` 對 .5 進位：0.25 * 50 = 12.5 → 13。
    assert_eq!(gold_gradient(&stops, 0.25), [50, 25, 13]);
}

#[test]
fn frame_has_cut_corners_gold_rim_and_cell_variants() {
    let cells: Vec<_> = (0..12).map(|i| base_cell(if i < 6 { 20 } else { 16 })).collect();
    let palette = palette();
    let plain = build_gold_action_frame(&cells, &palette, 0, true).unwrap();
    assert_eq!((plain.width, plain.height), (144, 120));
    // 四個角被斜切成透明；外框內側是不透明的深色底。
    assert_eq!(pixel(&plain, 0, 0), [0; 4]);
    assert_eq!(pixel(&plain, 143, 119), [0; 4]);
    assert_eq!(pixel(&plain, 3, 60), [16, 25, 21, 255], "最外層深色底");
    // 筆畫像素：基底格 (4..8, 4..8) 的第一個像素落在 HD 矩形 x 33..38、y 32..37（23 + (x - 2) * 4.9、
    // 60 - (20 - 4) * 4.7 / 2 + (y - 2) * 4.7，各自四捨五入）。
    let stroke = pixel(&plain, 35, 34);
    assert!(stroke[0] > 150 && stroke[0] > stroke[2], "金色筆畫的紅色高於藍色：{stroke:?}");
    // 選中（index % 3 == 1 且可用）換成紅色面；停用或 index % 3 == 2 蓋上半透明暗層。
    let selected = build_gold_action_frame(&cells, &palette, 1, true).unwrap();
    let disabled = build_gold_action_frame(&cells, &palette, 1, false).unwrap();
    let dimmed = build_gold_action_frame(&cells, &palette, 2, true).unwrap();
    let face = |p: &Picture| pixel(p, 40, 90);
    assert!(face(&selected)[0] > face(&plain)[0] + 40, "選中的面是紅色");
    assert!(face(&disabled)[0] < face(&selected)[0], "停用的不是紅色面");
    assert_eq!(
        face(&dimmed),
        face(&build_gold_action_frame(&cells, &palette, 2, false).unwrap()),
        "停用與第三格同一個暗層"
    );
}

#[test]
fn frame_rejects_missing_or_malformed_sources() {
    let palette = palette();
    let cells = vec![base_cell(20); 3];
    assert!(build_gold_action_frame(&cells, &palette, 3, true).is_err(), "索引超出");
    assert!(build_gold_action_frame(&cells, &palette[..255], 0, true).is_err(), "調色盤不是 256 色");
    let mut wrong = cells.clone();
    wrong[0].height = 18;
    wrong[0].pixels.truncate(24 * 18);
    assert!(build_gold_action_frame(&wrong, &palette, 0, true).is_err(), "字形高度不是 20 或 16");
    let mut empty = cells.clone();
    empty[0].pixels.fill(0);
    let err = build_gold_action_frame(&empty, &palette, 0, true).unwrap_err();
    assert!(err.message().contains("gold strokes unavailable for cell 0"), "{}", err.message());
}

#[test]
fn game_caches_frames_per_index_and_enabled_and_reset_clears() {
    let mut g = Game {
        native_action_cells_raw: (0..12).map(|_| base_cell(20)).collect(),
        native_ui_palette: palette(),
        ..Default::default()
    };
    let first = g.gold_action_frame(4, true).unwrap();
    assert!(Arc::ptr_eq(&first, &g.gold_action_frame(4, true).unwrap()), "同一鍵沿用同一張圖");
    assert!(!Arc::ptr_eq(&first, &g.gold_action_frame(4, false).unwrap()), "enabled 不同是另一張");
    assert_eq!(g.gold_action_frames.len(), 2);
    g.reset_gold_action_frames();
    assert!(g.gold_action_frames.is_empty());
    assert!(g.gold_action_frame(12, true).is_err(), "失敗不進快取");
    assert!(g.gold_action_frames.is_empty());
}

/// 原版 FDOTHER #2 的真實圖格：十二格（四個指令各三種狀態）都要能畫出金框圖示。需要分離素材包。
#[test]
fn real_action_cells_build_every_gold_frame() {
    if crate::test_support::input("FD2_ASSET_PACK", "surfaces/BG_000/resource.json").is_none() {
        return;
    }
    let palette = load_native_ui_palette();
    let (cells, raw) = load_native_action_cells_with_raw(&palette);
    assert!(raw.len() >= 12 && cells.len() >= 12, "指令環圖格不足 12 格：{} / {}", raw.len(), cells.len());
    for index in 0..12 {
        for enabled in [true, false] {
            let frame = build_gold_action_frame(&raw, &palette, index, enabled)
                .unwrap_or_else(|err| panic!("cell {index} enabled={enabled}: {}", err.message()));
            assert_eq!((frame.width, frame.height), (144, 120));
        }
    }
}

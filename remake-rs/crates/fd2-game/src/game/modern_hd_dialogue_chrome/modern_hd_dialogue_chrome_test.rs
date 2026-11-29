//! R4 D 組：`freezeModernHDDialogueChrome` 的測試。Go 的兩個測試（`modern_hd_dialogue_chrome_test.go:139`、`:174`）
//! 比對的是 HD 外框貼片（`patch`，R6），這裡只移植來源驗證的部分，另核對嵌入的金色素材。

use super::*;

/// D 組補充：嵌入的金色素材與 Go `//go:embed` 的檔案逐位元組相同（SHA-256 記在常數註解），且解得出 48×48。
#[test]
fn embedded_gold_dialogue_tile_matches_go_source() {
    use sha2::Digest;
    let digest: String =
        sha2::Sha256::digest(&*MODERN_HD_GOLD_DIALOGUE_TILE).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, "e03b4aa090221e8145d36e1541c42490546cc37197279327af81df3d0d09afb8");
    let tile = decode_png_picture(&MODERN_HD_GOLD_DIALOGUE_TILE).expect("PNG 解得開");
    assert_eq!((tile.width, tile.height), (48, 48));
}

/// D 組補充：建一組形狀正確的合成格子（每格單色），檢查凍結結果與 Go 的取色規則相同。
fn synthetic_cells() -> (Vec<fdother::RawCell>, ColorPalette) {
    let mut cells = vec![fdother::RawCell::default(); 14];
    for (i, (w, h)) in [
        (1, (3, 3)),
        (2, (3, 3)),
        (3, (3, 3)),
        (4, (3, 3)),
        (9, (16, 3)),
        (10, (3, 16)),
        (11, (3, 16)),
        (12, (16, 3)),
        (13, (16, 16)),
    ] {
        cells[i] = fdother::RawCell { width: w, height: h, pixels: vec![i as u8; (w * h) as usize] };
    }
    let palette = (0..256).map(|i| ColorRgba { r: i as u8, g: 255 - i as u8, b: 7, a: 255 }).collect();
    (cells, palette)
}

#[test]
fn freeze_modern_hd_dialogue_chrome_reads_native_colors() {
    let (cells, palette) = synthetic_cells();
    let chrome = freeze_modern_hd_dialogue_chrome(&cells, &palette).unwrap().unwrap();
    assert_eq!(chrome.background, palette[13]);
    // top, right, bottom, left 依序取 cell 9、11、12、10。
    for (side, source) in [9usize, 11, 12, 10].into_iter().enumerate() {
        assert_eq!(chrome.edges[side], [palette[source]; 3]);
    }
    for corner in 0..4 {
        assert_eq!(chrome.corners[corner], [palette[corner + 1]; 9]);
    }
    assert!(chrome.gold.is_some());
}

/// Go `TestModernHDDialogueChromeRejectsSourcesBeforeCountdown`（`modern_hd_dialogue_chrome_test.go:174`）的來源拒收段，
/// 以合成格子代替 `expiryHDTestGame` 的原版素材（那段經 `beginNativeTransientPhases` 的部分屬 HD，R6）。
#[test]
fn freeze_modern_hd_dialogue_chrome_rejects_bad_sources() {
    let (cells, palette) = synthetic_cells();
    for index in [1usize, 9, 10, 11, 12, 13] {
        let mut bad = cells.clone();
        bad[index].pixels = Vec::new();
        assert!(freeze_modern_hd_dialogue_chrome(&bad, &palette).is_err(), "invalid raw cell accepted {index}");
    }
    let mut bad = cells.clone();
    bad[13].pixels[0] ^= 1;
    let err = freeze_modern_hd_dialogue_chrome(&bad, &palette).unwrap_err();
    assert!(err.message().contains("background is not uniform"), "{err}");
    let mut translucent = palette.clone();
    translucent[13].a = 0;
    assert!(freeze_modern_hd_dialogue_chrome(&cells, &translucent).is_err(), "missing source color accepted");
    assert!(freeze_modern_hd_dialogue_chrome(&cells[..13], &palette).is_err());
}
#[test]
fn gold_border_matches_reference_pixels_and_reuses_size() {
    let Some(path) = crate::test_support::docs_file("figures/hd1-gold-dialogue-frame-reference.png") else { return };
    let reference = decode_png_picture(&std::fs::read(path).unwrap()).unwrap();
    let mut chrome = ModernHDDialogueChrome {
        gold: decode_png_picture(&MODERN_HD_GOLD_DIALOGUE_TILE).map(Arc::new),
        ..Default::default()
    };
    let area = rect(5, 112, 315, 198);
    let border = chrome.gold_border(area).unwrap();
    assert_eq!((border.width, border.height), (1860, 516));
    assert!(border.read_pixels() == reference.read_pixels());
    let shifted = rect(5, 6, 315, 92);
    assert!(Arc::ptr_eq(&border, &chrome.gold_border(shifted).unwrap()));
    assert!(chrome.gold_border(Rectangle::default()).is_none());
}

// ---- #330 第六片：外框貼片與圖層 ----

fn frozen_chrome() -> ModernHDDialogueChrome {
    let (cells, palette) = synthetic_cells();
    freeze_modern_hd_dialogue_chrome(&cells, &palette).unwrap().unwrap()
}

/// 獨立的像素規則（Go `dialogueChromeSource.pixel`）：外框 18 像素內是底色，最外三格依邊取邊線色，內部透明。
fn chrome_pixel(c: &ModernHDDialogueChrome, x: i64, y: i64, w: i64, h: i64) -> ColorRgba {
    let corners = [(0, 0), (w - 3, 0), (0, h - 3), (w - 3, h - 3)];
    for (i, (cx, cy)) in corners.into_iter().enumerate() {
        if (cx..cx + 3).contains(&x) && (cy..cy + 3).contains(&y) {
            return c.corners[i][((y - cy) * 3 + x - cx) as usize];
        }
    }
    let in_band = x < 18 || y < 18 || x >= w - 18 || y >= h - 18;
    if !in_band {
        return ColorRgba::default();
    }
    if y < 3 && x >= 3 && x < w - 3 {
        c.edges[0][y as usize]
    } else if x >= w - 3 && y >= 3 && y < h - 3 {
        c.edges[1][(x - w + 3) as usize]
    } else if y >= h - 3 && x >= 3 && x < w - 3 {
        c.edges[2][(y - h + 3) as usize]
    } else if x < 3 && y >= 3 && y < h - 3 {
        c.edges[3][x as usize]
    } else {
        c.background
    }
}

/// Go `TestModernHDDialogueChromeSourceAndPatch` 的貼片比對：`patch_for` 與獨立的像素規則逐點相同；內部透明。
#[test]
fn patch_matches_the_independent_bevel_rule() {
    let chrome = frozen_chrome();
    let patch = chrome.patch_for(310 * 6, 86 * 6);
    assert_eq!((patch.width, patch.height), (1860, 516));
    for y in 0..516 {
        for x in 0..1860 {
            let at = ((y * 1860 + x) * 4) as usize;
            let c = chrome_pixel(&chrome, x, y, 1860, 516);
            assert_eq!(patch.read_pixels()[at..at + 4], [c.r, c.g, c.b, c.a], "patch differs at {x},{y}");
        }
    }
    // 凍結的顏色不跟著之後改的調色盤（`thin_border` 與 `patch_for` 同一個貼片）。
    let mut again = chrome.clone();
    assert_eq!(again.thin_border(rect(0, 0, 620, 172)).read_pixels(), chrome.patch_for(1860, 516).read_pixels());
}

fn text_game_with_panels(panels: Vec<ModernHDDialoguePanel>) -> Game {
    Game { modern_hd_text: Some(ModernHDTextFrame { panels, ..Default::default() }), ..Default::default() }
}

/// `drawModernHDDialogueChrome` 的圖層：每個面板貼它的外框貼圖，座標乘 6 取畫面與 `clip` 的交集，邏輯矩形是 HD 座標的三分之一。
#[test]
fn panel_layers_place_the_thin_and_gold_borders() {
    let chrome = frozen_chrome();
    let panel = |gold: bool| ModernHDDialoguePanel {
        chrome: Some(chrome.clone()),
        rect: rect(5, 112, 315, 198),
        gold,
        ..Default::default()
    };
    let game = text_game_with_panels(vec![panel(false), panel(true)]);
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 0.5);
    assert_eq!(layers.len(), 2);
    for layer in &layers {
        assert_eq!(layer.rect, rect(10, 224, 630, 396));
        assert_eq!((layer.image.width, layer.image.height), (1860, 516));
        assert_eq!((layer.source, layer.band, layer.brightness), (None, WindowLayerBand::AboveGame, 0.5));
    }
    // 薄邊框是原生斜角貼片；金框的外框帶取自金色素材，兩者不同、內部都透明。
    assert_eq!(layers[0].image.read_pixels(), chrome.patch_for(1860, 516).read_pixels());
    assert_eq!(
        layers[1].image.read_pixels(),
        gold_border_picture(chrome.gold.as_ref().unwrap(), Point { x: 1860, y: 516 }).read_pixels()
    );
    assert_ne!(layers[0].image.read_pixels(), layers[1].image.read_pixels());
    let centre = ((258 * 1860 + 930) * 4) as usize;
    assert!(layers.iter().all(|l| l.image.read_pixels()[centre + 3] == 0));
    // 同樣的外框與尺寸取同一張貼圖（外殼不重傳）。
    let mut again = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut again, 1.0);
    assert!(Arc::ptr_eq(&again[0].image, &layers[0].image) && Arc::ptr_eq(&again[1].image, &layers[1].image));
}

/// `clip`（移動中的面板）、`status`（玩家狀態窗開著時只留狀態面板）、空外框與整個在畫面外的面板。
#[test]
fn panel_layers_clip_hide_and_skip() {
    let chrome = frozen_chrome();
    let base =
        ModernHDDialoguePanel { chrome: Some(chrome.clone()), rect: rect(5, 112, 315, 198), ..Default::default() };
    // clip（原生座標）：圖內取同一個子範圍，邏輯矩形隨之裁切。
    let clipped = ModernHDDialoguePanel { clip: rect(5, 120, 100, 160), ..base.clone() };
    let game = text_game_with_panels(vec![clipped]);
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].rect, rect(10, 240, 200, 320));
    assert_eq!(layers[0].source, Some(rect(0, 48, 570, 288)));
    // 與畫面不相交的 clip：沒有圖層；沒有外框：沒有圖層。
    let outside = ModernHDDialoguePanel { clip: rect(400, 400, 500, 500), ..base.clone() };
    let nothing = ModernHDDialoguePanel { chrome: None, ..base.clone() };
    let game = text_game_with_panels(vec![outside, nothing]);
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert!(layers.is_empty());
    // 玩家狀態窗開著：只有 `status` 面板還在。
    let mut game = text_game_with_panels(vec![base.clone(), ModernHDDialoguePanel { status: true, ..base.clone() }]);
    game.native_player_status = Some(Default::default());
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 1);
    // 沒有 HD 文字層：沒有圖層。
    let none = Game::default();
    let mut layers = Vec::new();
    none.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert!(layers.is_empty());
}

/// 數值層（`values`）貼在外框之後，取同一個子範圍；成功演出的加白（`whiteDelta / 63`）以 CPU 位移外框與數值。
#[test]
fn panel_layers_add_the_values_overlay_and_the_white_delta() {
    let chrome = frozen_chrome();
    let values = Arc::new(ModernHDItemPanelValues {
        seal: [1; 32],
        picture: Arc::new(Picture::from_nrgba(86 * 6, 86 * 6, &[10, 20, 30, 255].repeat(86 * 6 * 86 * 6))),
    });
    let panel = ModernHDDialoguePanel {
        chrome: Some(chrome.clone()),
        rect: rect(5, 7, 91, 93),
        values: Some(values.clone()),
        status: true,
        ..Default::default()
    };
    let game = text_game_with_panels(vec![panel.clone()]);
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 2);
    assert!(Arc::ptr_eq(&layers[1].image, &values.picture));
    assert_eq!(layers[0].rect, layers[1].rect);
    // 加白 63：每個通道加 255（夾到上限），透明像素不動。
    let white = ModernHDDialoguePanel { white_delta: 63, ..panel };
    let game = text_game_with_panels(vec![white]);
    let mut layers = Vec::new();
    game.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 2);
    assert_eq!(&layers[1].image.read_pixels()[..4], &[255, 255, 255, 255]);
    assert_eq!(layers[0].image.read_pixels()[(258 * 516 + 258) * 4 + 3], 0, "透明的內部不加白");
}

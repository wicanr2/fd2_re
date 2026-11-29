//! 對應 Go `modern_hd_facility_money_test.go`。
//!
//! 已移植：`TestModernHDFacilityMoneySourceAndFallback`（來源綁定、固定來源的每個像素、十種失效條件）。Go 掃過商店與教會的
//! 全部穩定模式；Rust 的夾具涵蓋商店三款的 `menu` 與教會的 `menu`（金幣面板的來源只取決於畫面上的固定位置，與模式無關，
//! 模式只決定是否接受）。
//!
//! 未移植：`modern_hd_facility_money_gpu_test.go`、`modern_hd_facility_money_prototype_test.go`（Ebiten GPU、
//! 原型截圖）。Rust 新增：底圖的快取與圖層。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn with_hd_text(game: &mut Game) {
    game.font = Some(load_font().expect("load_font"));
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    game.modern_hd_text.as_ref().unwrap().runs.push(ModernHDTextRun { text: "retained".into(), ..Default::default() });
}

/// 商店（款式 1、3、5）與教會主選單的遊戲與畫格；素材包或字型不在回 `None`。
fn money_case(owner: &str, variant: i64) -> Option<(Game, Vec<u8>)> {
    if !cjk_font_available() {
        return None;
    }
    let (mut game, frame) = if owner == "shop" {
        let mut game = shop_game(variant, None, "menu")?;
        let frame = game.compose_native_shop_service_frame()?;
        (game, frame)
    } else {
        let mut game = church_menu_game(None)?;
        let frame = game.compose_church_panel().ok()?;
        (game, frame)
    };
    with_hd_text(&mut game);
    Some((game, frame))
}

fn runner(owner: &str, variant: i64) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: owner.into(),
        nodes: BTreeMap::from([(
            owner.to_string(),
            campaign::Node { r#type: owner.into(), native_hub_variant: variant, ..Default::default() },
        )]),
        ..Default::default()
    })
}

fn in_digits(x: i64, y: i64) -> bool {
    (16..64).contains(&x) && (98..107).contains(&y)
}

/// 來源格（商店是款式的裝飾格，教會是共用的第 1 格）。
fn source_cell(game: &mut Game, owner: &str) -> fdother::RawCell {
    if owner == "shop" {
        let d = &game.native_shop_ui.as_ref().unwrap().shops[&game.native_shop_variant].decoration;
        fdother::RawCell { width: d.width, height: d.height, pixels: d.pixels.clone() }
    } else {
        let c = &game.native_class_ui.as_ref().unwrap().entries[1];
        fdother::RawCell { width: c.width, height: c.height, pixels: c.pixels.clone() }
    }
}

#[test]
fn money_source_and_fallback() {
    let (mut cases, mut holes, mut rejected) = (0, 0, 0);
    for (owner, variants) in [("shop", vec![1, 3, 5]), ("church", vec![0])] {
        for variant in variants {
            let Some((mut game, raw)) = money_case(owner, variant) else { return };
            let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
            let before = format!("{:?}{:?}{}", game.party_roster, game.shop_pending, game.gold);
            let original = raw.clone();
            game.append_modern_hd_facility_money(&raw, &palette);
            let frame = game.modern_hd_text.as_ref().unwrap();
            let d = frame.money.clone().expect("來源沒有綁上");
            assert_eq!(d.owner, owner);
            assert_eq!(d.variant, if owner == "shop" { variant } else { 0 });
            assert_eq!(frame.runs.len(), 1, "金幣面板不該動既有文字列");
            assert_eq!(frame.runs.to_vec()[0].text, "retained");
            // `$` 取原版最亮的墨色，不取外框。
            let run = d.currency_run();
            assert!(
                d.foreground == 169 && run.color == d.palette[169],
                "currency selected outline instead of original brightest ink"
            );
            assert_eq!((run.text.as_str(), run.x, run.y, run.pixels), ("$", 18.0, 198.0, 20.0));
            assert_eq!(run.clip, rect(18, 198, 30, 214));
            assert!(run.ink_top);
            assert!(run.font.is_some(), "currency 沒有字型");
            // 面板底圖：378×90，數字窗口全透明、其餘不透明。
            let patch = d.picture();
            assert_eq!((patch.width, patch.height), (378, 90));
            for y in 0..90 {
                for x in 0..378 {
                    let inside = in_digits(x / 6 + 5, y / 6 + 95);
                    let alpha = patch.pix[((y * 378 + x) * 4 + 3) as usize];
                    assert_eq!(alpha, if inside { 0 } else { 255 }, "digit window was painted");
                    holes += i64::from(inside);
                }
            }
            let after = format!("{:?}{:?}{}", game.party_roster, game.shop_pending, game.gold);
            assert!(before == after && raw == original, "presentation mutated state or frame");

            // 固定來源的每個不在數字窗口內的像素：改 1 就不收。
            for y in 95..110 {
                for x in 5..68 {
                    if in_digits(x, y) {
                        continue;
                    }
                    let mut corrupt = raw.clone();
                    corrupt[(y * 320 + x) as usize] ^= 1;
                    game.modern_hd_text.as_mut().unwrap().money = Some(d.clone());
                    game.append_modern_hd_facility_money(&corrupt, &palette);
                    assert!(game.modern_hd_text.as_ref().unwrap().money.is_none(), "corrupt fixed source admitted");
                    rejected += 1;
                }
            }
            // 數字窗口內的像素不屬固定來源：怎麼改都收。
            let mut digits_changed = raw.clone();
            digits_changed[100 * 320 + 20] ^= 1;
            game.append_modern_hd_facility_money(&digits_changed, &palette);
            assert!(game.modern_hd_text.as_ref().unwrap().money.is_some());

            for fault in ["mode", "owner", "font", "palette", "help", "transient", "black", "white", "cell", "variant"]
            {
                if fault == "variant" && owner != "shop" {
                    continue;
                }
                let mut bad_palette = palette.clone();
                let (font, shop_variant) = (game.font.clone(), game.native_shop_variant);
                let mut cell_flipped = false;
                match fault {
                    "mode" => {
                        if owner == "shop" {
                            game.native_shop_mode = "unknown".into();
                        } else {
                            game.church_mode = "unknown".into();
                        }
                    }
                    "owner" => game.camp = Some(runner("hotel", variant)),
                    "font" => game.font = None,
                    "palette" => bad_palette[73].a = 0,
                    "cell" => {
                        let cell = source_cell(&mut game, owner);
                        assert_eq!(cell.pixels.len(), 945);
                        if owner == "shop" {
                            let v = game.native_shop_variant;
                            game.native_shop_ui.as_mut().unwrap().shops.get_mut(&v).unwrap().decoration.pixels[0] ^= 1;
                        } else {
                            game.native_class_ui.as_mut().unwrap().entries[1].pixels[0] ^= 1;
                        }
                        cell_flipped = true;
                    }
                    "variant" => game.native_shop_variant = 0,
                    _ => {}
                }
                game.help_visible = fault == "help";
                game.transient_ui = fault == "transient";
                game.native_full_dac_black = fault == "black";
                game.native_full_dac_white = fault == "white";
                game.modern_hd_text.as_mut().unwrap().money = Some(d.clone());
                game.append_modern_hd_facility_money(&raw, &bad_palette);
                assert!(
                    game.modern_hd_text.as_ref().unwrap().money.is_none(),
                    "invalid source retained money {owner} {fault}"
                );
                if cell_flipped {
                    if owner == "shop" {
                        let v = game.native_shop_variant;
                        game.native_shop_ui.as_mut().unwrap().shops.get_mut(&v).unwrap().decoration.pixels[0] ^= 1;
                    } else {
                        game.native_class_ui.as_mut().unwrap().entries[1].pixels[0] ^= 1;
                    }
                }
                game.camp = Some(runner(owner, variant));
                (game.native_shop_mode, game.church_mode) = ("menu".into(), "menu".into());
                (game.font, game.native_shop_variant) = (font, shop_variant);
                rejected += 1;
            }
            (game.help_visible, game.transient_ui, game.native_full_dac_black, game.native_full_dac_white) =
                (false, false, false, false);
            cases += 1;
        }
    }
    eprintln!("money stable_cases={cases} transparent_digit_pixels={holes} fault_guards={rejected}");
    assert!(cases == 4 && rejected > 2000);
}

#[test]
fn money_does_nothing_without_the_hd_text_frame() {
    let Some((mut game, raw)) = money_case("church", 0) else { return };
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    game.modern_hd_text = None;
    game.append_modern_hd_facility_money(&raw, &palette);
    assert!(game.modern_hd_text.is_none());
}

#[test]
fn money_panel_and_currency_become_layers_in_dac_order() {
    let Some((mut game, raw)) = money_case("church", 0) else { return };
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    game.append_modern_hd_facility_money(&raw, &palette);
    // 沒有字型的文字列（只用來驗證「不動既有文字列」）不能畫；Go 同樣會在畫的時候解參考 nil。
    game.modern_hd_text.as_ref().unwrap().runs.clear();
    let layers = game.window_layers();
    // 金幣底圖在先，文字（含 `$`）在後。
    assert_eq!(layers.len(), 2, "底圖與文字各一張");
    assert_eq!(layers[0].rect, rect(10, 190, 136, 220));
    assert_eq!((layers[0].image.width, layers[0].image.height), (378, 90));
    assert_eq!(layers[1].rect, rect(0, 0, 640, 400));
    // 金幣的 `$` 在文字面左下，(18,198)–(30,214) 內。
    let text = &layers[1].image;
    let lit = |x0: i64, y0: i64, x1: i64, y1: i64| {
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .any(|(x, y)| text.pix[((y * 1920 + x) * 4 + 3) as usize] != 0)
    };
    assert!(lit(54, 594, 90, 642), "`$` 沒有畫在 (18,198) 的裁切框內");
    assert!(!lit(0, 0, 1920, 590), "`$` 以外的地方有字");
    // 同樣的內容換幀：底圖與文字面都沿用同一張。
    let again = game.window_layers();
    assert!(Arc::ptr_eq(&layers[0].image, &again[0].image) && Arc::ptr_eq(&layers[1].image, &again[1].image));
    // 面板的來源格換了，底圖就重畫（Go 只比調色盤；Rust 多比來源格）。
    let mut other = game.modern_hd_text.as_ref().unwrap().money.clone().unwrap();
    other.cell.pixels[0] ^= 1;
    game.modern_hd_text.as_mut().unwrap().money = Some(other);
    assert!(!Arc::ptr_eq(&game.window_layers()[0].image, &layers[0].image));
}

//! Go 來源：`remake/cmd/fd2/native_shop_ui_test.go` 的四個截圖狀態測試（期望值不改）：
//! `:785` `TestNativeShopShotStateIsStrictAndStableMenuOnly`、`:862`
//! `TestNativeShopPurchaseShotStateIsStrictAndWindowBound`、`:940`
//! `TestNativeShopConfirmShotStateIsStrictAndGoodBound`、`:1027`
//! `TestNativeShopInsufficientShotStateRequiresRealFailedPrice`。
//!
//! Go 的解析函式回傳零值加 `ok`；Rust 回 `Option`，`None` 對應「全部零值且 `ok == false`」。
//! 另有 `:83` 一段（`TestNativeShopProductionOwnerDrawsOriginalMenuAndPurchaseList` 內，以真素材組出
//! 不足金額畫面）獨立成 `native_shop_insufficient_shot_state_composes_from_real_assets`。

use super::*;
use crate::test_support;

fn node_runner(node: campaign::Node) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: "shop".into(),
        nodes: BTreeMap::from([("shop".to_string(), node)]),
        ..Default::default()
    })
}

fn shop_node(variant: i64, goods: Vec<campaign::Good>) -> campaign::Node {
    campaign::Node { r#type: "shop".into(), native_hub_variant: variant, goods, ..Default::default() }
}

fn good(id: i64, price: i64) -> campaign::Good {
    campaign::Good { id, price, ..Default::default() }
}

/// Go `&nativeShopUIAssets{shops: {variant: {}}, portraits: {variant: {}}}`
fn synthetic_shop_assets(variant: i64) -> NativeShopUIAssets {
    NativeShopUIAssets {
        shops: BTreeMap::from([(variant, campaign::NativeShopAssets::default())]),
        portraits: BTreeMap::from([(variant, dato::Frame::default())]),
        ..Default::default()
    }
}

/// Go `&nativeClassUIAssets{choices: 53, dialogue: 18, strings: &fdtxt.Strings{}, font: &fdtxt.Font{}}`
fn synthetic_class_assets() -> NativeClassUIAssets {
    NativeClassUIAssets {
        choices: vec![fdother::RawCell::default(); 53],
        dialogue: vec![fdother::RawCell::default(); 18],
        strings: Some(fdtxt::parse(&[2, 0]).expect("空字表")),
        font: Some(fdtxt::parse_font(&[0u8; fdtxt::GLYPH_BYTES]).expect("空字型")),
        ..Default::default()
    }
}

/// Go：`native_shop_ui_test.go:785` `TestNativeShopShotStateIsStrictAndStableMenuOnly`
#[test]
fn test_native_shop_shot_state_is_strict_and_stable_menu_only() {
    let cases: Vec<(&str, Option<(i64, i64, i64)>)> = vec![
        ("0,0,0", Some((0, 0, 0))),
        ("3,3,99999999", Some((3, 3, 99999999))),
        ("-1,0,0", None),
        ("4,0,0", None),
        ("0,-1,0", None),
        ("0,4,0", None),
        ("0,0,-1", None),
        ("0,0,100000000", None),
        ("1", None),
        ("1,2", None),
        ("1,2,3,4", None),
        ("x,0,0", None),
    ];
    for (spec, want) in cases {
        assert_eq!(parse_native_shop_shot_state(spec), want, "parseNativeShopShotState({spec:?})");
    }

    let mut g = Game {
        camp: Some(node_runner(shop_node(5, Vec::new()))),
        native_shop_ui: Some(synthetic_shop_assets(5)),
        native_shop_variant: 5,
        native_shop_mode: "menu".into(),
        native_shop_ui_job: Some(NativeClassUIJob::default()),
        native_shop_ui_pulse: 1,
        native_shop_ui_last_tick: 123,
        native_shop_ui_has_tick: true,
        ..Default::default()
    };
    assert!(g.set_native_shop_shot_state(2, 3, 456), "native shop screenshot state rejected");
    assert!(
        g.native_shop_service_sel == 2
            && g.native_shop_ui_pulse == 3
            && g.gold == 456
            && g.native_shop_ui_job.is_none()
            && !g.native_shop_ui_has_tick
            && g.native_shop_ui_last_tick == 0,
        "shop shot state=(service {} pulse {} gold {} job {} last {} has {})",
        g.native_shop_service_sel,
        g.native_shop_ui_pulse,
        g.gold,
        g.native_shop_ui_job.is_some(),
        g.native_shop_ui_last_tick,
        g.native_shop_ui_has_tick
    );

    g.native_shop_mode = "purchase".into();
    assert!(!g.set_native_shop_shot_state(0, 0, 0), "non-menu shop screenshot state accepted");
    g.native_shop_mode = "menu".into();
    g.native_shop_variant = 3;
    assert!(!g.set_native_shop_shot_state(0, 0, 0), "mismatched native shop variant accepted");
}

/// Go：`native_shop_ui_test.go:862` `TestNativeShopPurchaseShotStateIsStrictAndWindowBound`
#[test]
fn test_native_shop_purchase_shot_state_is_strict_and_window_bound() {
    let cases: Vec<(&str, Option<(i64, i64, i64)>)> = vec![
        ("0,0,0", Some((0, 0, 0))),
        ("7,2,99999999", Some((7, 2, 99999999))),
        ("-1,0,0", None),
        ("0,-1,0", None),
        ("0,1,0", None),
        ("0,0,-1", None),
        ("0,0,100000000", None),
        ("0,0", None),
        ("0,0,0,0", None),
        ("x,0,0", None),
    ];
    for (spec, want) in cases {
        assert_eq!(parse_native_shop_purchase_shot_state(spec), want, "parseNativeShopPurchaseShotState({spec:?})");
    }

    let goods = vec![good(0x80, 0), good(0x81, 0), good(0x84, 0), good(0xa5, 0)];
    let mut g = Game {
        camp: Some(node_runner(shop_node(1, goods))),
        native_shop_ui: Some(synthetic_shop_assets(1)),
        native_shop_variant: 1,
        native_shop_mode: "menu".into(),
        native_shop_ui_job: Some(NativeClassUIJob::default()),
        ..Default::default()
    };
    assert!(g.set_native_shop_purchase_shot_state(2, 0, 456), "native purchase screenshot state rejected");
    assert!(
        g.native_shop_mode == "purchase"
            && g.shop_sel == 2
            && g.native_shop_item_start == 0
            && g.gold == 456
            && g.native_shop_ui_job.is_none(),
        "purchase shot state=(mode {:?} selection {} start {} gold {} job {})",
        g.native_shop_mode,
        g.shop_sel,
        g.native_shop_item_start,
        g.gold,
        g.native_shop_ui_job.is_some()
    );

    g.native_shop_mode = "menu".into();
    assert!(!g.set_native_shop_purchase_shot_state(4, 0, 0), "out-of-range purchase selection accepted");
    assert!(!g.set_native_shop_purchase_shot_state(0, 2, 0), "non-normalized purchase window accepted");
    g.native_shop_variant = 3;
    assert!(!g.set_native_shop_purchase_shot_state(0, 0, 0), "mismatched purchase shop variant accepted");
}

/// Go：`native_shop_ui_test.go:940` `TestNativeShopConfirmShotStateIsStrictAndGoodBound`
#[test]
fn test_native_shop_confirm_shot_state_is_strict_and_good_bound() {
    let cases: Vec<(&str, Option<(i64, i64, i64, i64)>)> = vec![
        ("0,0,0,0", Some((0, 0, 0, 0))),
        ("7,1,3,99999999", Some((7, 1, 3, 99999999))),
        ("-1,0,0,0", None),
        ("0,-1,0,0", None),
        ("0,2,0,0", None),
        ("0,0,-1,0", None),
        ("0,0,4,0", None),
        ("0,0,0,-1", None),
        ("0,0,0,100000000", None),
        ("0,0,0", None),
        ("x,0,0,0", None),
    ];
    for (spec, want) in cases {
        assert_eq!(parse_native_shop_confirm_shot_state(spec), want, "parseNativeShopConfirmShotState({spec:?})");
    }

    let mut g = Game {
        camp: Some(node_runner(shop_node(1, vec![good(0x80, 0), good(0x81, 0)]))),
        native_class_ui: Some(synthetic_class_assets()),
        native_shop_ui: Some(synthetic_shop_assets(1)),
        native_shop_variant: 1,
        native_shop_mode: "menu".into(),
        native_shop_ui_job: Some(NativeClassUIJob::default()),
        native_shop_ui_has_tick: true,
        ..Default::default()
    };
    assert!(g.set_native_shop_confirm_shot_state(1, 1, 2, 456), "native confirmation screenshot state rejected");
    assert!(
        g.native_shop_mode == "confirm"
            && g.shop_sel == 1
            && g.native_shop_confirm_sel == 1
            && g.native_shop_ui_pulse == 2
            && g.gold == 456
            && g.native_shop_ui_job.is_none()
            && !g.native_shop_ui_has_tick,
        "confirm shot state=(mode {:?} good {} choice {} pulse {} gold {} job {} tick {})",
        g.native_shop_mode,
        g.shop_sel,
        g.native_shop_confirm_sel,
        g.native_shop_ui_pulse,
        g.gold,
        g.native_shop_ui_job.is_some(),
        g.native_shop_ui_has_tick
    );

    g.native_shop_mode = "menu".into();
    assert!(!g.set_native_shop_confirm_shot_state(2, 0, 0, 0), "out-of-range confirmation good accepted");
    g.native_shop_variant = 3;
    assert!(!g.set_native_shop_confirm_shot_state(0, 0, 0, 0), "mismatched confirmation shop variant accepted");
    g.native_shop_variant = 1;
    g.native_class_ui.as_mut().unwrap().choices = Vec::new();
    assert!(!g.set_native_shop_confirm_shot_state(0, 0, 0, 0), "confirmation accepted incomplete shared choice assets");
}

/// Go：`native_shop_ui_test.go:1027` `TestNativeShopInsufficientShotStateRequiresRealFailedPrice`
#[test]
fn test_native_shop_insufficient_shot_state_requires_real_failed_price() {
    let cases: Vec<(&str, Option<(i64, i64)>)> = vec![
        ("0,0", Some((0, 0))),
        ("7,99999999", Some((7, 99999999))),
        ("-1,0", None),
        ("0,-1", None),
        ("0,100000000", None),
        ("0", None),
        ("0,0,0", None),
        ("x,0", None),
    ];
    for (spec, want) in cases {
        assert_eq!(
            parse_native_shop_insufficient_shot_state(spec),
            want,
            "parseNativeShopInsufficientShotState({spec:?})"
        );
    }

    let mut g = Game {
        camp: Some(node_runner(shop_node(1, vec![good(0x80, 50)]))),
        native_class_ui: Some(synthetic_class_assets()),
        native_shop_ui: Some(synthetic_shop_assets(1)),
        native_shop_variant: 1,
        native_shop_mode: "menu".into(),
        ..Default::default()
    };
    // The synthetic assets cannot compose a visible feedback frame, so the
    // strict final compositor admission must reject them.
    assert!(
        !g.set_native_shop_insufficient_shot_state(0, 0),
        "insufficient screenshot state accepted incomplete assets"
    );
    assert_eq!(g.native_shop_mode, "menu", "final compositor rejection mutated mode");

    g.native_shop_ui = None;
    assert!(
        !g.set_native_shop_insufficient_shot_state(0, 0),
        "insufficient screenshot state accepted missing shop assets"
    );
    g.native_shop_ui = Some(synthetic_shop_assets(1));
    assert!(
        !g.set_native_shop_insufficient_shot_state(0, 50),
        "insufficient screenshot state accepted affordable price"
    );
    assert!(
        !g.set_native_shop_insufficient_shot_state(1, 0),
        "insufficient screenshot state accepted out-of-range good"
    );
}

/// Go：`native_shop_ui_test.go:83`（`TestNativeShopProductionOwnerDrawsOriginalMenuAndPurchaseList` 內）
///
/// 以真素材（第 1 變體商店，兩件商品）組出 `insufficient` 畫面：`setNativeShopInsufficientShotState(0, 0)` 要成功，
/// 模式變成 `insufficient`，而且 `drawNativeShop` 畫得出來。
#[test]
fn native_shop_insufficient_shot_state_composes_from_real_assets() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    let c = campaign::Campaign {
        start: "shop".into(),
        nodes: BTreeMap::from([
            (
                "shop".to_string(),
                campaign::Node {
                    r#type: "shop".into(),
                    native_hub_variant: 1,
                    goods: vec![
                        campaign::Good { id: 0, name: "item0".into(), price: 100 },
                        campaign::Good { id: 1, name: "item1".into(), price: 200 },
                    ],
                    next: "town".into(),
                    ..Default::default()
                },
            ),
            ("town".to_string(), campaign::Node { r#type: "town".into(), ..Default::default() }),
        ]),
        ..Default::default()
    };
    let mut g = Game {
        camp: Some(campaign::new_runner(&c)),
        native_ui_palette: shared.palette.clone(),
        native_class_ui: Some(shared),
        native_shop_ui: Some(shop),
        gold: 1234,
        ..Default::default()
    };
    assert!(g.setup_native_shop() && g.native_shop_mode == "menu", "native shop did not claim the original node");
    let mut screen = Picture::new_image(640, 400);
    g.native_shop_ui_job = None;
    assert!(
        g.set_native_shop_insufficient_shot_state(0, 0)
            && g.native_shop_mode == "insufficient"
            && g.draw_native_shop(&mut screen),
        "strict insufficient screenshot state did not compose from real assets"
    );
}

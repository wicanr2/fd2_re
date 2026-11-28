//! Go 來源：`remake/cmd/fd2/native_shop_locale_test.go`（256 行）。
//!
//! 戰場面板（`:74`）與指令格（`:109`）兩項已在 `font/font_test.rs`，這裡不重複。

use super::*;
use crate::test_support;

/// 官方語系的實體名稱與字型都在才回傳字型；缺件時依 `FD2_REQUIRE_ORIGINAL` 失敗或略過。
fn official_font() -> Option<Font> {
    if !test_support::cjk_font_available() || test_support::remake_asset("locales").is_none() {
        return None;
    }
    Some(load_font().expect("official CJK font unavailable"))
}

fn entities(locale_id: &str) -> localization::EntityCatalog {
    load_official_locale_entities(locale_id).unwrap_or_else(|e| panic!("{locale_id}: {}", e.message())).unwrap()
}

/// Go：`native_shop_locale_test.go:10` `TestOfficialShopItemNamesFitNativeSafeRectangle`
#[test]
fn test_official_shop_item_names_fit_native_safe_rectangle() {
    let Some(mut display_font) = official_font() else { return };
    for locale_id in ["zh-Hans", "ja", "en"] {
        let catalog = entities(locale_id);
        for item_id in 0..=255 {
            let Ok(name) = catalog.item_name(item_id) else { continue };
            let (scale, ok) = localized_shop_item_scale(Some(&mut display_font), &name);
            assert!(ok, "{locale_id} item {item_id} name {name:?} exceeds safe rectangle");
            draw_indexed_localized_text(
                &mut vec![0u8; 320 * 200],
                Some(&mut display_font),
                &name,
                38,
                122,
                LOCALIZED_SHOP_ITEM_NAME_WIDTH,
                LOCALIZED_SHOP_ITEM_NAME_HEIGHT,
                scale,
                0xcd,
                0x4c,
            )
            .unwrap_or_else(|e| panic!("{locale_id} item {item_id} name {name:?}: {}", e.message()));
        }
    }
}

/// Go：`native_shop_locale_test.go:41` `TestOfficialCharacterNamesFitNativeRosterRectangle`
#[test]
fn test_official_character_names_fit_native_roster_rectangle() {
    let Some(mut display_font) = official_font() else { return };
    for locale_id in ["zh-Hans", "ja", "en"] {
        let catalog = entities(locale_id);
        for identity in 0..32 {
            let name = catalog.character_name(identity).unwrap_or_else(|e| panic!("{}", e.message()));
            assert!(
                display_font.width(&name, LOCALIZED_ROSTER_NAME_SCALE) <= LOCALIZED_ROSTER_NAME_WIDTH as f64,
                "{locale_id} character {identity} name {name:?} exceeds roster rectangle"
            );
            assert!(
                display_font.width(&name, LOCALIZED_EQUIPMENT_RECIPIENT_NAME_SCALE)
                    <= LOCALIZED_EQUIPMENT_RECIPIENT_NAME_WIDTH as f64,
                "{locale_id} character {identity} name {name:?} exceeds equipment rectangle"
            );
            draw_indexed_localized_text(
                &mut vec![0u8; 320 * 200],
                Some(&mut display_font),
                &name,
                40,
                121,
                LOCALIZED_ROSTER_NAME_WIDTH,
                LOCALIZED_ROSTER_NAME_HEIGHT,
                LOCALIZED_ROSTER_NAME_SCALE,
                0xcd,
                0x4c,
            )
            .unwrap_or_else(|e| panic!("{locale_id} character {identity} name {name:?}: {}", e.message()));
        }
    }
}

/// Go：`native_shop_locale_test.go:141` `TestOfficialClassNamesFitClassChangeTargetRectangle`
#[test]
fn test_official_class_names_fit_class_change_target_rectangle() {
    let Some(mut display_font) = official_font() else { return };
    for locale_id in ["zh-Hant", "zh-Hans", "ja", "en"] {
        let catalog = entities(locale_id);
        for class_id in 0..29 {
            let name = catalog.class_name(class_id).unwrap_or_else(|e| panic!("{}", e.message()));
            assert!(
                display_font.width(&name, 1.0) <= 160.0,
                "{locale_id} class {class_id} name {name:?} exceeds class target rectangle"
            );
        }
    }
}

/// Go：`native_shop_locale_test.go:163` `TestOfficialShopMessagesFitNativeDialogueRectangle`
#[test]
fn test_official_shop_messages_fit_native_dialogue_rectangle() {
    let Some(display_font) = official_font() else { return };
    let graph = campaign::load(&asset_path("assets/scenarios/campaign_full.json")).expect("campaign.Load");
    for locale_id in ["zh-Hans", "ja", "en"] {
        let catalog = load_official_locale(locale_id).unwrap_or_else(|e| panic!("{locale_id}: {}", e.message()));
        let entities = entities(locale_id);
        let mut g = Game {
            locale_id: locale_id.into(),
            locale_catalog: catalog,
            locale_entities: Some(entities.clone()),
            font: Some(display_font.clone()),
            ..Default::default()
        };
        let message = |g: &mut Game, key: &str, args: &[localization::FormatArg]| {
            let (message, ok) = g.locale_message(key, args);
            assert!(ok, "{}", g.load_err);
            message
        };
        for variant in [1, 3] {
            g.native_shop_variant = variant;
            for (weapon, item) in [
                ("shop.greeting.weapon", "shop.greeting.item"),
                ("shop.purchase.insufficient.weapon", "shop.purchase.insufficient.item"),
                ("shop.purchase.no_recipient.weapon", "shop.purchase.no_recipient.item"),
            ] {
                let key = g.localized_shop_key(weapon, item);
                let text = message(&mut g, &key, &[]);
                let before = vec![0u8; 320 * 200];
                let after = g.draw_localized_shop_message(&before, &text, 119, 3);
                assert!(
                    after.as_ref().is_ok_and(|after| *after != before),
                    "{locale_id} variant {variant} message {text:?}: {:?}",
                    after.err().map(|e| e.message().to_string())
                );
            }
        }
        for key in ["shop.purchase.equip_question", "shop.transfer.destination_prompt", "shop.transfer.source_prompt"] {
            let text = message(&mut g, key, &[]);
            if let Err(e) = g.draw_localized_shop_message(&vec![0u8; 320 * 200], &text, 119, 3) {
                panic!("{locale_id} {key} {text:?}: {}", e.message());
            }
        }
        for character_id in 0..32 {
            let name = entities.character_name(character_id).unwrap_or_else(|e| panic!("{}", e.message()));
            for key in ["shop.recipient.full", "shop.transfer.empty_source"] {
                let text = message(&mut g, key, &[localization::FormatArg::Str(name.clone())]);
                if let Err(e) = g.draw_localized_shop_message(&vec![0u8; 320 * 200], &text, 119, 3) {
                    panic!("{locale_id} character {character_id} {key} {text:?}: {}", e.message());
                }
            }
        }
        for node in graph.nodes.values().filter(|node| node.r#type == "shop") {
            g.native_shop_variant = node.native_hub_variant;
            for good in node.goods.iter().chain(&node.secret) {
                let name = entities.item_name(good.id).unwrap_or_else(|e| panic!("{}", e.message()));
                let key = g.localized_shop_key("shop.purchase.question.weapon", "shop.purchase.question.item");
                let text = message(
                    &mut g,
                    &key,
                    &[localization::FormatArg::Str(name), localization::FormatArg::Int(good.price)],
                );
                if let Err(e) = g.draw_localized_shop_message(&vec![0u8; 320 * 200], &text, 119, 3) {
                    panic!("{locale_id} item {} question {text:?}: {}", good.id, e.message());
                }
            }
        }
    }
}

/// Go：`native_shop_locale_test.go:248` `TestOfficialShopItemNameLookupFailsClosed`
#[test]
fn test_official_shop_item_name_lookup_fails_closed() {
    if test_support::remake_asset("locales").is_none() {
        return;
    }
    assert!(entities("en").item_name(255).is_err(), "missing item name was accepted");
}

/// 重製端新增，沒有 Go 對應：字級從 0.65 起逐次減 0.05，找不到時回 false；空字串與缺字型都失敗。
#[test]
fn localized_shop_item_scale_shrinks_then_fails_closed() {
    let Some(mut display_font) = official_font() else { return };
    assert_eq!(localized_shop_item_scale(None, "Sword"), (0.0, false));
    assert_eq!(localized_shop_item_scale(Some(&mut display_font), ""), (0.0, false));
    let (scale, ok) = localized_shop_item_scale(Some(&mut display_font), "Sword");
    assert!(ok && (scale - LOCALIZED_SHOP_ITEM_MAX_SCALE).abs() < 1e-9, "short name scale {scale}");
    let long = "Extraordinarily Long Item";
    let (scale, ok) = localized_shop_item_scale(Some(&mut display_font), long);
    if ok {
        assert!(scale < LOCALIZED_SHOP_ITEM_MAX_SCALE);
        assert!(display_font.width(long, scale) <= LOCALIZED_SHOP_ITEM_NAME_WIDTH as f64);
    }
    let (_, ok) = localized_shop_item_scale(Some(&mut display_font), &"W".repeat(40));
    assert!(!ok, "40 W fit the 67-point rectangle");
}

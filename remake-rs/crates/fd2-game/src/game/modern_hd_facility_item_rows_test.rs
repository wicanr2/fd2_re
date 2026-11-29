//! 對應 Go `modern_hd_facility_item_rows_test.go` 的 `TestModernHDFacilityItemRowsSourceAndFallback`、
//! `TestModernHDFacilityItemRowsFontMaterial`，與 `modern_hd_church_fee_currency_runtime_test.go` 的
//! `TestModernHDChurchFeeCurrencySourceAndFallback`（HD 圖示的放置與退路）。
//!
//! 未移植：`TestModernHDFacilityItemRowsRuntimeGPU`、`TestModernHDChurchFeeCurrencyRuntimeGPU`、
//! `TestModernHDChurchFeeCurrencyPrototype`（Ebiten GPU 逐位元組比對與截圖收據）。
//!
//! Go 用正式 HD 圖包的十張面板圖示；Rust 用合成的純色面板圖示（與原版圖格的描述與摘要對得上，載入器另有測試），
//! 原生畫格仍是真正的素材與合成器（要 `FD2_ASSET_PACK` 與 TTF）。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

const MODES: [&str; 4] = ["purchase", "sell_items", "transfer_items", "transfer_item"];

fn theme() -> Option<ModernStoryPortraitSet> {
    let mut set = transition_set();
    add_panel_icons(&mut set).then_some(set)
}

/// 原版效果列裡五個分支（`+AP`、`+DP`、`+HP`、`+MP`、其他）各取第一件，再加三件重複的，湊成八件；不改任何效果列。
fn item_ids(g: &Game) -> Vec<i64> {
    let rows = &g.native_shop_ui.as_ref().unwrap().effect_rows;
    let size = battle::NATIVE_ITEM_EFFECT_ROW_SIZE as usize;
    let mut ids = [-1i64; 5];
    for id in 0..rows.len() / size {
        let r = &rows[id * size..(id + 1) * size];
        let kind = match (r[0], r[13]) {
            (0..0x15, _) => 0,
            (0x15..0x20, _) => 1,
            (0x20, 5) => 2,
            (0x20, 11) => 3,
            _ => 4,
        };
        if ids[kind] < 0 {
            ids[kind] = id as i64;
        }
    }
    assert!(ids.iter().all(|&id| id >= 0), "原版效果列缺少必要的物品分支");
    let mut all = ids.to_vec();
    all.extend([ids[0], ids[2], ids[3]]);
    all
}

/// 改目前節點的類型，回傳原本的類型。
fn set_node_type(g: &mut Game, owner: &str) -> String {
    let cur = g.camp.as_ref().unwrap().cur.clone();
    let node = g.camp.as_mut().unwrap().c.as_mut().unwrap().nodes.get_mut(&cur).unwrap();
    std::mem::replace(&mut node.r#type, owner.into())
}

fn set_inventory(unit: &mut battle::Unit, items: &[i64]) {
    unit.inventory = items.to_vec().into();
    unit.equipped = vec![false; items.len()].into();
    let (mut slots, mut flags) = (vec![0xff; 8], vec![0x80; 8]);
    for (slot, item) in items.iter().enumerate() {
        (slots[slot], flags[slot]) = (*item, 0);
    }
    unit.inventory_slots = slots.into();
    unit.native_inventory_flags = flags.into();
}

/// Go `facilityItemTestState`：把某個物品清單畫面所需的狀態設好，回傳原生畫格。
fn item_state(g: &mut Game, mode: &str, variant: i64, ids: &[i64], scroll: bool) -> Vec<u8> {
    // 故意打亂緊湊欄位：原始物品編號與清單序位在兩種轉讓擁有者都不同。
    let slots = vec![4i64, 2, 0, 7, 5, 3, 1, 6];
    let mut inventory = vec![0i64; 8];
    for (i, &slot) in slots.iter().enumerate() {
        inventory[slot as usize] = ids[i];
    }
    if mode == "transfer_item" {
        set_church_dialogue_state(g, "transfer_item");
        g.church_transfer_source = 0;
    } else {
        set_shop_dialogue_state(g, variant, mode);
        let rows = g.native_shop_ui.as_ref().unwrap().effect_rows.clone();
        let goods: Vec<campaign::Good> = ids
            .iter()
            .map(|&id| {
                let price = battle::native_facility_item_list_price(&rows, id, battle::NATIVE_FACILITY_FULL_PRICE)
                    .unwrap_or(10 + id);
                campaign::Good { id, name: String::new(), price }
            })
            .collect();
        g.camp = Some(campaign::new_runner(&campaign::Campaign {
            start: "shop".into(),
            nodes: BTreeMap::from([(
                "shop".to_string(),
                campaign::Node { r#type: "shop".into(), native_hub_variant: variant, goods, ..Default::default() },
            )]),
            ..Default::default()
        }));
        g.native_shop_sell_item_ids = ids.to_vec();
    }
    set_inventory(g.party_roster.get_mut(&0).unwrap(), &inventory);
    g.native_shop_transfer_items = slots.clone();
    g.church_transfer_items = slots;
    let (selected, top) = if scroll { (7, 2) } else { (0, 0) };
    (g.shop_sel, g.native_shop_item_start) = (selected, top);
    (g.shop_sell_slot_sel, g.native_shop_sell_item_top) = (selected, top);
    (g.native_shop_transfer_sel, g.native_shop_transfer_top) = (selected, top);
    (g.church_sel, g.church_item_start) = (selected, top);
    let producer = match mode {
        "purchase" => FacilityProducer::ShopPurchaseList,
        "sell_items" => FacilityProducer::ShopSellItems,
        "transfer_items" => FacilityProducer::ShopTransferItems,
        _ => FacilityProducer::ChurchTransferItem,
    };
    let (frame, ok) = g.compose_facility_producer(producer);
    assert!(ok, "原生合成器沒有畫出 {mode}");
    frame
}

/// Go `facilityItemTestPlacements`：獨立的預期放置（原版型別對照清單與視窗後的角色）。
fn expected_placements(ids: &[i64], scroll: bool) -> Vec<(i64, Point)> {
    let roles = |id: i64| -> (i64, i64) {
        match ids.iter().position(|&x| x == id).unwrap() % 5 {
            0 => (59, 64),
            1 => (60, 65),
            2 => (61, 66),
            3 => (61, 67),
            _ => (61, 0),
        }
    };
    let start = if scroll { 2 } else { 0 };
    let mut result = Vec::new();
    for (row, &id) in ids[start..start + 6].iter().enumerate() {
        let (x, y) = (10 + 148 * (row as i64 % 2), 119 + 26 * (row as i64 / 2));
        for (index, origin) in [
            (roles(id).0, Point { x, y }),
            (roles(id).1, Point { x: x + 95, y: y + 2 }),
            (15, Point { x: x + 95, y: y + 12 }),
        ] {
            if index != 0 {
                result.push((index, origin));
            }
        }
    }
    result
}

fn game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    transition_game(set)
}

fn rows_game() -> Option<Game> {
    let mut g = game(theme())?;
    // 轉讓物品與教會物品都從第 0 位隊員的背包取。
    let ids = item_ids(&g);
    let _ = item_state(&mut g, "purchase", 1, &ids, false);
    Some(g)
}

/// 每個 HD 圖示放置：（圖示的原生圖格索引來自物品列的角色、原點）。
fn placed(g: &Game) -> Vec<ModernHDServiceIconPlacement> {
    g.modern_hd_text.as_ref().unwrap().service_icons.clone()
}

/// Go `TestModernHDFacilityItemRowsSourceAndFallback`：四種物品清單（商店購買、販賣、轉讓，教會轉讓）× 三款商店 × 是否捲動。
#[test]
fn item_rows_publish_exact_native_placements_for_every_list() {
    let Some(mut g) = rows_game() else { return };
    let ids = item_ids(&g);
    for mode in MODES {
        let variants: &[i64] = if mode == "transfer_item" { &[0] } else { &[1, 3, 5] };
        for &variant in variants {
            for scroll in [false, true] {
                let frame = item_state(&mut g, mode, variant, &ids, scroll);
                let before = frame.clone();
                let start = if scroll { 2 } else { 0 };
                let source = g.modern_facility_item_row_source().expect("來源");
                assert_eq!(source.ids, ids[start..start + 6], "緊湊欄位或視窗對照改了 {mode}");
                let positions = expected_placements(&ids, scroll);
                enable_hd_text(&mut g);
                g.append_modern_hd_facility_item_rows(&frame);
                let actual = placed(&g);
                assert_eq!(actual.len(), positions.len(), "{mode} {variant} 完整的來源被拒收");
                let h = g.facility_item_rows_hd.clone().expect("材質");
                assert!(
                    Arc::ptr_eq(&g.prepare_modern_hd_facility_item_rows(&source).unwrap(), &h),
                    "相同來源沒有命中快取"
                );
                for (i, (index, origin)) in positions.iter().enumerate() {
                    assert_eq!(actual[i].origin, *origin, "原生原點改了");
                    assert!(Arc::ptr_eq(&actual[i].icon, &h.icons[index]), "角色圖示不對 {index}");
                    assert!(rect_empty(&actual[i].clip));
                    // 任何一個放置的第一個像素被蓋掉：整批不放。
                    let mut covered = frame.clone();
                    covered[(origin.y * 320 + origin.x) as usize] ^= 1;
                    g.modern_hd_text.as_ref().unwrap();
                    enable_hd_text(&mut g);
                    g.append_modern_hd_facility_item_rows(&covered);
                    assert!(placed(&g).is_empty(), "部分被蓋住的來源仍發布了圖示 {index} {origin:?}");
                }
                // 擁有者、工作、說明、暫時介面、全黑、全白：整批不放。
                for flag in ["job", "help", "transient", "black", "white", "owner"] {
                    enable_hd_text(&mut g);
                    (g.help_visible, g.transient_ui) = (flag == "help", flag == "transient");
                    (g.native_full_dac_black, g.native_full_dac_white) = (flag == "black", flag == "white");
                    if flag == "job" {
                        g.native_shop_ui_job = Some(NativeClassUIJob::default());
                    }
                    let owner = if flag == "owner" {
                        set_node_type(&mut g, "hotel")
                    } else {
                        g.camp.as_ref().unwrap().node().unwrap().r#type.clone()
                    };
                    g.append_modern_hd_facility_item_rows(&frame);
                    assert!(placed(&g).is_empty(), "被蓋住的擁有者仍有圖示 {flag}");
                    set_node_type(&mut g, &owner);
                    g.native_shop_ui_job = None;
                }
                (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                    (false, false, false, false);
                assert_eq!(before, frame, "來源畫格被改");
                // 沒有 HD 文字層：什麼都不做。
                g.modern_hd_text = None;
                g.append_modern_hd_facility_item_rows(&frame);
                assert!(g.modern_hd_text.is_none());
            }
        }
    }
}

/// 完整的來源雜湊與登錄的圖示在快取命中之後仍然核對；調色盤與字級改了材質重做；沒有字型就不放。
#[test]
fn item_row_material_rechecks_sources_art_palette_and_font() {
    let Some(mut g) = rows_game() else { return };
    let ids = item_ids(&g);
    let _ = item_state(&mut g, "purchase", 1, &ids, false);
    enable_hd_text(&mut g);
    let source = g.modern_facility_item_row_source().unwrap();
    let h0 = g.prepare_modern_hd_facility_item_rows(&source).expect("材質");
    for index in [59, 60, 61, 64, 65, 66, 67, 15] {
        let mut bad = source.clone();
        let mut cell = bad.cell(index);
        cell.pixels[0] ^= 1;
        if index == 15 {
            bad.price = cell;
        } else {
            bad.raw_cells.insert(index, cell);
        }
        assert!(g.prepare_modern_hd_facility_item_rows(&bad).is_none(), "改過的來源重用了材質 {index}");
    }
    // 登錄的面板圖示：缺或摘要被改都拒收。
    let full = g.modern_story_portraits.clone().unwrap();
    for index in [59, 60, 61] {
        let mut set = full.clone();
        set.ui_panel_icons.remove(&index);
        g.modern_story_portraits = Some(set);
        assert!(g.prepare_modern_hd_facility_item_rows(&source).is_none(), "缺少登錄圖示 {index}");
        let mut set = full.clone();
        let mut icon = (**set.ui_panel_icons.get(&index).unwrap()).clone();
        icon.digest[0] ^= 1;
        set.ui_panel_icons.insert(index, Arc::new(icon));
        g.modern_story_portraits = Some(set);
        assert!(g.prepare_modern_hd_facility_item_rows(&source).is_none(), "改過的登錄圖示 {index}");
    }
    let mut ten = full.clone();
    ten.ui_panel_icons.remove(&63);
    g.modern_story_portraits = Some(ten);
    assert!(g.prepare_modern_hd_facility_item_rows(&source).is_none(), "不是十張圖示");
    g.modern_story_portraits = Some(full);
    assert!(Arc::ptr_eq(&g.prepare_modern_hd_facility_item_rows(&source).unwrap(), &h0), "還原後應命中快取");
    // 無效的緊湊欄位（教會轉讓物品，背包只有 8 格）。
    let _ = item_state(&mut g, "transfer_item", 0, &ids, false);
    assert!(g.modern_facility_item_row_source().is_some());
    g.church_transfer_items = vec![8];
    assert!(g.modern_facility_item_row_source().is_none());
    let _ = item_state(&mut g, "purchase", 1, &ids, false);
    // 調色盤 73 號改色：材質重做；不完整的調色盤拒收。
    let palette = g.native_class_ui.as_ref().unwrap().palette.clone();
    g.native_class_ui.as_mut().unwrap().palette[73] = ColorRgba { r: 1, g: 2, b: 3, a: 255 };
    let h1 = g.prepare_modern_hd_facility_item_rows(&source).expect("改色後的材質");
    assert!(!Arc::ptr_eq(&h1, &h0), "調色盤改了卻沿用舊材質");
    g.native_class_ui.as_mut().unwrap().palette[73].a = 0;
    assert!(g.prepare_modern_hd_facility_item_rows(&source).is_none(), "半透明調色盤被接受");
    g.native_class_ui.as_mut().unwrap().palette = palette;
    let before = g.prepare_modern_hd_facility_item_rows(&source).unwrap();
    g.font.as_mut().unwrap().user_scale = 1.5;
    let scaled = g.prepare_modern_hd_facility_item_rows(&source).expect("字級改了的材質");
    assert!(!Arc::ptr_eq(&scaled, &before), "字級改了卻沿用舊材質");
    g.font = Some(Font::default());
    assert!(g.prepare_modern_hd_facility_item_rows(&source).is_none(), "沒有字型的字型被接受");
}

/// Go `TestModernHDFacilityItemRowsFontMaterial`：標籤以原生底色加原生最亮墨色重畫；用低階的字形 API 獨立重畫一遍核對。
#[test]
fn item_row_labels_match_an_independent_font_drawing() {
    let Some(mut g) = rows_game() else { return };
    let ids = item_ids(&g);
    let _ = item_state(&mut g, "purchase", 1, &ids, false);
    enable_hd_text(&mut g);
    let source = g.modern_facility_item_row_source().unwrap();
    let h = g.prepare_modern_hd_facility_item_rows(&source).expect("材質");
    let palette = g.native_class_ui.as_ref().unwrap().palette.clone();
    let mut font = g.font.clone().unwrap();
    let measure = font.measure.0.clone().unwrap();
    for (index, text, width, _) in FACILITY_ITEM_ROW_LABELS {
        let mut want = Picture::new_image(width * 6, 48);
        want.fill(palette[73]);
        // c98ada43 起 HD 面板字帶右下 2 像素字影，安全矩形要多留 2 像素；放不下就從 48 往下找最大字級（最小 24）。
        let mut found = None;
        for size in (24..=48).rev() {
            let (face, _) = font.face_for(size);
            let face = face.unwrap();
            let b = measure.bound_string(&face, text);
            if rect_dx(&b) + 2 <= want.width && rect_dy(&b) + 2 <= want.height {
                found = Some((face, b));
                break;
            }
        }
        let (face, b) = found.expect("字級放不進原生矩形");
        let pen = (((-b.min.x) << 6) as i32, ((-b.min.y) << 6) as i32);
        let area = want.bounds();
        measure.draw_ink(
            &face,
            &mut want,
            area,
            (pen.0 + (2 << 6), pen.1 + (2 << 6)),
            text,
            ColorRgba { r: 12, g: 22, b: 38, a: 255 },
        );
        measure.draw_ink(&face, &mut want, area, pen, text, palette[169]);
        let got = &h.icons[&index];
        assert_eq!(got.picture.read_pixels(), want.read_pixels(), "材質與獨立字形重畫不同 {text}");
        assert_eq!(got.digest, sha256_bytes(want.read_pixels()));
        assert_eq!((got.picture.width, got.picture.height), (width * 6, 48));
    }
    // 三張類別圖示直接用主題的圖。
    let set = g.modern_story_portraits.as_ref().unwrap();
    for index in [59, 60, 61] {
        assert!(Arc::ptr_eq(&h.icons[&index].picture, &set.ui_panel_icons[&index].picture));
    }
}

/// 物品列的 HD 圖示放進清單轉場：每一格圖示隨面板位移、裁切在面板範圍內；沒有主題圖示時轉場退回原生畫格。
#[test]
fn list_transition_places_item_icons_with_the_moving_panel() {
    let Some(mut g) = rows_game() else { return };
    let ids = item_ids(&g);
    let _ = item_state(&mut g, "purchase", 1, &ids, false);
    for closing in [false, true] {
        let ok =
            if closing { g.begin_native_shop_purchase_closing(None) } else { g.begin_native_shop_purchase_opening() };
        assert!(ok);
        enable_hd_text(&mut g);
        let total = g.native_shop_ui_job.as_ref().unwrap().frames.len() as i64 + i64::from(closing);
        for frame in 0..total {
            g.native_shop_ui_job.as_mut().unwrap().frame = frame;
            let mut screen = Picture::new_image(640, 400);
            g.modern_hd_text.as_ref().unwrap().runs.clear();
            g.modern_hd_text.as_mut().unwrap().service_icons.clear();
            assert!(g.draw_native_shop_ui_job(&mut screen), "第 {frame} 格沒有畫");
            let d = g.native_shop_ui_job.as_ref().unwrap().facility_list.as_ref().unwrap();
            let (shift, area) = d.placement(frame).unwrap();
            let icons = placed(&g);
            if rect_empty(&area) {
                assert!(icons.is_empty(), "面板已收合卻有圖示");
                continue;
            }
            // 六列各三個（類別、屬性、$）；「其他」分支的物品沒有屬性標籤。
            assert_eq!(icons.len(), expected_placements(&ids, false).len(), "圖示數");
            for p in &icons {
                assert_eq!(p.clip, area, "圖示要裁在移動中的面板範圍");
            }
            let first = expected_placements(&ids, false);
            for (p, (_, origin)) in icons.iter().zip(&first) {
                assert_eq!(p.origin, Point { x: origin.x, y: origin.y + shift });
            }
            g.native_shop_ui_job.as_mut().unwrap().drawn = false;
        }
        g.native_shop_ui_job = None;
    }
    // 主題沒有面板圖示：物品列放置不成立，轉場退回原生畫格（Go 載入沒有圖示的舊清冊時同）。
    g.modern_story_portraits.as_mut().unwrap().ui_panel_icons.clear();
    assert!(g.begin_native_shop_purchase_opening());
    enable_hd_text(&mut g);
    g.native_shop_ui_job.as_mut().unwrap().frame = 2;
    let mut screen = Picture::new_image(640, 400);
    assert!(!g.draw_modern_hd_facility_list(&mut screen, FacilityJobSlot::Shop));
}

// ---- 教會復活費用的 `$` ----

fn revive_frame(g: &mut Game, count: usize) -> Vec<u8> {
    set_church_dialogue_state(g, "revive");
    g.native_church_text_index = 589;
    g.church_ids.truncate(count);
    let (frame, ok) = g.compose_facility_producer(FacilityProducer::ChurchReviveList);
    assert!(ok, "原生復活清單 {count}");
    frame
}

/// Go `TestModernHDChurchFeeCurrencySourceAndFallback`：一到三列的來源、被蓋住一個位元組就拒收、凍結來源不與活的圖格共用、
/// 擁有者與狀態的守門。
#[test]
fn church_fee_currency_source_covers_one_to_three_rows() {
    let Some(mut g) = rows_game() else { return };
    for count in 1..=3usize {
        let mut frame = revive_frame(&mut g, count);
        let source = g.prepare_native_church_fee_currency(&frame).expect("來源");
        assert_eq!(source.count, count as i64);
        let positions = source.placements(&frame).expect("完整的來源被拒收");
        assert_eq!(positions.len(), count);
        for p in &positions {
            for y in 0..8i64 {
                for x in 0..6i64 {
                    let at = ((p.y + y) * 320 + p.x + x) as usize;
                    frame[at] ^= 1;
                    assert!(source.placements(&frame).is_none(), "部分被蓋住的 $ 被接受");
                    frame[at] ^= 1;
                }
            }
        }
        let original = g.native_class_ui.as_ref().unwrap().price_cell.pixels[0];
        g.native_class_ui.as_mut().unwrap().price_cell.pixels[0] ^= 1;
        assert_eq!(source.cell.pixels[0], original, "凍結來源與活的圖格共用位元組");
        assert!(source.placements(&frame).is_some(), "凍結來源被改");
        assert!(g.prepare_native_church_fee_currency(&frame).is_none(), "沒有核對的來源圖格被接受");
        g.native_class_ui.as_mut().unwrap().price_cell.pixels[0] = original;
        // 守門：模式、擁有者、各種工作、說明、暫時介面、全黑全白、視窗位置。
        for fault in
            ["mode", "owner", "job", "shop-job", "church-job", "help", "transient", "black", "white", "viewport"]
        {
            match fault {
                "mode" => g.church_mode = "menu".into(),
                "owner" => {
                    set_node_type(&mut g, "shop");
                }
                "job" => g.native_class_ui_job = Some(NativeClassUIJob::default()),
                "shop-job" => g.native_shop_ui_job = Some(NativeClassUIJob::default()),
                "church-job" => g.native_church_ui_job = Some(Default::default()),
                "viewport" => g.church_vertical_start = 99,
                _ => {}
            }
            (g.help_visible, g.transient_ui) = (fault == "help", fault == "transient");
            (g.native_full_dac_black, g.native_full_dac_white) = (fault == "black", fault == "white");
            assert!(g.prepare_native_church_fee_currency(&frame).is_none(), "無效的擁有者被接受 {fault}");
            g.church_mode = "revive".into();
            set_node_type(&mut g, "church");
            (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
            g.church_vertical_start = 0;
            (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                (false, false, false, false);
        }
        // 沒有主題：沒有 `$` 圖示可放。
        let saved = g.modern_story_portraits.take();
        enable_hd_text(&mut g);
        assert!(g.modern_hd_church_fee_currency_placements(&frame, &source).is_none(), "沒有主題的 $ 被放置");
        g.modern_story_portraits = saved;
    }
}

/// 教會復活清單的 `$`：HD 文字層下每列一個放置，與物品列共用同一份 `$` 材質；被蓋住就不放。
#[test]
fn church_fee_currency_places_the_shared_dollar_icon() {
    let Some(mut g) = rows_game() else { return };
    let mut frame = revive_frame(&mut g, 3);
    enable_hd_text(&mut g);
    g.append_modern_hd_church_fee_currency(&frame);
    let icons = placed(&g);
    assert_eq!(
        icons.iter().map(|p| p.origin).collect::<Vec<_>>(),
        (0..3).map(|i| Point { x: 220, y: 125 + 26 * i }).collect::<Vec<_>>()
    );
    let h = g.facility_item_rows_hd.clone().expect("共用材質");
    assert!(icons.iter().all(|p| Arc::ptr_eq(&p.icon, &h.icons[&15])));
    assert_eq!((h.icons[&15].picture.width, h.icons[&15].picture.height), (36, 48));
    // 原生 `$` 被蓋住一個像素：整批不放；沒有 HD 文字層：什麼都不做。
    frame[(125 * 320 + 220) as usize] ^= 1;
    enable_hd_text(&mut g);
    g.append_modern_hd_church_fee_currency(&frame);
    assert!(placed(&g).is_empty());
    g.modern_hd_text = None;
    g.append_modern_hd_church_fee_currency(&frame);
    assert!(g.modern_hd_text.is_none());
}

/// 正式 HD 圖包：三款商店的購買清單與教會復活清單，物品列與費用 `$` 用圖包裡登錄的真實面板圖示。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_item_rows_and_church_fee_use_the_registered_icons() {
    let set = real_theme_set();
    assert_eq!(set.ui_panel_icons.len(), 10, "圖包的面板圖示");
    let mut g = game(Some(set.clone())).expect("原版素材（FD2_ASSET_PACK）與 TTF");
    // 清單轉場要有名冊人物與場景；真實主題有；這裡只看圖示。
    let ids = item_ids(&g);
    for variant in [1, 3, 5] {
        let frame = item_state(&mut g, "purchase", variant, &ids, false);
        enable_hd_text(&mut g);
        g.append_modern_hd_facility_item_rows(&frame);
        let icons = placed(&g);
        assert_eq!(icons.len(), expected_placements(&ids, false).len(), "商店 {variant}");
        let set = g.modern_story_portraits.as_ref().unwrap();
        for index in [59, 60, 61] {
            let used: Vec<_> =
                icons.iter().filter(|p| Arc::ptr_eq(&p.icon.picture, &set.ui_panel_icons[&index].picture)).collect();
            assert!(!used.is_empty(), "商店 {variant} 沒有用到真實的類別圖示 {index}");
        }
    }
    let frame = revive_frame(&mut g, 3);
    enable_hd_text(&mut g);
    g.append_modern_hd_church_fee_currency(&frame);
    assert_eq!(placed(&g).len(), 3);
}

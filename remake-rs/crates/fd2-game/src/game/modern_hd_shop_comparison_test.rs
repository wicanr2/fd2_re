//! 對應 Go `modern_hd_shop_comparison_test.go` 的 `TestModernHDShopComparisonSourceAndFallback`。
//!
//! 未移植：`TestModernHDShopComparisonRuntimeGPU`（Ebiten GPU 逐位元組比對與截圖收據）。
//! 原生畫格是真正的商店素材與合成器（`FD2_ASSET_PACK`）與真正的 TTF；標籤以低階字形 API 獨立重畫一遍核對。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

fn equipment_game() -> Option<Game> {
    transition_game(None)
}

fn recipient_frame(g: &mut Game, variant: i64) -> Vec<u8> {
    set_shop_dialogue_state(g, variant, "recipient_equipment");
    let (frame, ok) = g.compose_facility_producer(FacilityProducer::ShopRecipient);
    assert!(ok, "原生裝備收件人畫面");
    frame
}

fn labels(g: &Game) -> Vec<ModernHDServiceIconPlacement> {
    g.modern_hd_text.as_ref().unwrap().service_icons.clone()
}

#[test]
fn placements_follow_the_native_rectangles_row_by_row() {
    assert!(shop_comparison_placements(0).is_empty());
    let p = shop_comparison_placements(3);
    assert_eq!(p.len(), 24);
    // 每列八個：AP、DP 在左、HIT、EV 在右，四個箭頭；列距 26。
    let first: Vec<(usize, i64, i64)> = p[..8].iter().map(|p| (p.cell, p.origin.x, p.origin.y)).collect();
    assert_eq!(
        first,
        [
            (0, 122, 120),
            (1, 122, 129),
            (2, 196, 120),
            (3, 196, 129),
            (4, 157, 121),
            (4, 157, 130),
            (4, 234, 121),
            (4, 234, 130)
        ]
    );
    assert_eq!(p[8].origin.y - p[0].origin.y, 26);
    assert_eq!(p[23].origin.y - p[7].origin.y, 52);
}

/// Go `TestModernHDShopComparisonSourceAndFallback`：三款商店各 24 個標籤、快取、獨立字形重畫、被蓋住就不放、來源圖格被改拒收、
/// 擁有者與狀態守門、沒有 HD 文字層什麼都不做。
#[test]
fn comparison_labels_publish_cache_and_fail_closed() {
    let Some(mut g) = equipment_game() else { return };
    for variant in [1, 3, 5] {
        let frame = recipient_frame(&mut g, variant);
        let before = frame.clone();
        let party =
            g.party_roster.clone().into_iter().map(|(id, u)| (id, u.inventory_slots.clone())).collect::<Vec<_>>();
        enable_hd_text(&mut g);
        g.append_modern_hd_shop_comparison(&frame);
        assert_eq!(labels(&g).len(), 24, "完整的比較來源被拒收 {variant}");
        let h = g.shop_comparison_hd.clone().expect("材質");
        let cells = g.native_shop_state().0.unwrap().compare_cells.clone();
        assert!(Arc::ptr_eq(&g.prepare_modern_hd_shop_comparison(&cells).unwrap(), &h), "相同材質沒有命中快取");
        // 獨立的字形重畫：已知的基準字級、原生底色、陰影與最亮墨色。
        let palette = g.native_class_ui.as_ref().unwrap().palette.clone();
        let mut font = g.font.clone().unwrap();
        let measure = font.measure.0.clone().unwrap();
        for (i, (text, width, height, _)) in SHOP_COMPARISON_LABELS.into_iter().enumerate() {
            let mut want = Picture::new_image(width * 6, height * 6);
            want.fill(palette[73]);
            let mut found = None;
            for size in (24..=height * 6).rev() {
                let (face, _) = font.face_for(size);
                let face = face.unwrap();
                let b = measure.bound_string(&face, text);
                if rect_dx(&b) + 2 <= want.width && rect_dy(&b) + 2 <= want.height {
                    found = Some((face, b));
                    break;
                }
            }
            let (face, b) = found.expect("基準字級放不進原生矩形");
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
            assert_eq!(h.icons[i].picture.read_pixels(), want.read_pixels(), "標籤與獨立字形重畫不同 {text}");
        }
        // 每個放置的第一個像素被蓋掉：整批不放。
        for p in shop_comparison_placements(3) {
            let mut covered = frame.clone();
            covered[(p.origin.y * 320 + p.origin.x) as usize] ^= 1;
            enable_hd_text(&mut g);
            g.append_modern_hd_shop_comparison(&covered);
            assert!(labels(&g).is_empty(), "部分被蓋住的來源仍發布了標籤 {p:?}");
        }
        // 來源圖格被改（內容或幾何）：不重用材質。
        for i in 0..5 {
            let mut bad = cells.clone();
            bad[i].pixels[0] ^= 1;
            assert!(g.prepare_modern_hd_shop_comparison(&bad).is_none(), "不同的來源重用了快取 {i}");
            let mut bad = cells.clone();
            bad[i].width += 1;
            assert!(g.prepare_modern_hd_shop_comparison(&bad).is_none(), "不同的幾何被接受 {i}");
        }
        // 守門。
        for flag in ["job", "help", "transient", "black", "white", "mode", "owner"] {
            enable_hd_text(&mut g);
            (g.help_visible, g.transient_ui) = (flag == "help", flag == "transient");
            (g.native_full_dac_black, g.native_full_dac_white) = (flag == "black", flag == "white");
            if flag == "job" {
                g.native_shop_ui_job = Some(NativeClassUIJob::default());
            }
            if flag == "mode" {
                g.native_shop_mode = "recipient_consumable".into();
            }
            let cur = g.camp.as_ref().unwrap().cur.clone();
            if flag == "owner" {
                g.camp.as_mut().unwrap().c.as_mut().unwrap().nodes.get_mut(&cur).unwrap().native_hub_variant = 0;
            }
            g.append_modern_hd_shop_comparison(&frame);
            assert!(labels(&g).is_empty(), "被蓋住的擁有者仍有標籤 {flag}");
            g.native_shop_ui_job = None;
            g.native_shop_mode = "recipient_equipment".into();
            g.camp.as_mut().unwrap().c.as_mut().unwrap().nodes.get_mut(&cur).unwrap().native_hub_variant = variant;
        }
        (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
            (false, false, false, false);
        g.modern_hd_text = None;
        g.append_modern_hd_shop_comparison(&frame);
        assert!(g.modern_hd_text.is_none());
        let after =
            g.party_roster.clone().into_iter().map(|(id, u)| (id, u.inventory_slots.clone())).collect::<Vec<_>>();
        assert!(before == frame && party == after, "呈現改了原生畫格或隊伍");
    }
    // 調色盤 73 號改色重做材質；不完整的調色盤、字級改變、沒有字型。
    let cells = g.native_shop_state().0.unwrap().compare_cells.clone();
    let palette = g.native_class_ui.as_ref().unwrap().palette.clone();
    g.native_class_ui.as_mut().unwrap().palette[73] = ColorRgba { r: 1, g: 2, b: 3, a: 255 };
    let old = g.shop_comparison_hd.clone().unwrap();
    assert!(!Arc::ptr_eq(&g.prepare_modern_hd_shop_comparison(&cells).expect("改色後的材質"), &old));
    g.native_class_ui.as_mut().unwrap().palette[73].a = 0;
    assert!(g.prepare_modern_hd_shop_comparison(&cells).is_none(), "不完整的調色盤被接受");
    g.native_class_ui.as_mut().unwrap().palette = palette;
    let old = g.prepare_modern_hd_shop_comparison(&cells).unwrap();
    g.font.as_mut().unwrap().user_scale = 1.5;
    assert!(!Arc::ptr_eq(&g.prepare_modern_hd_shop_comparison(&cells).expect("字級改變的材質"), &old));
    g.font.as_mut().unwrap().user_scale = 1.0;
    let font = g.font.take();
    g.font = Some(Font::default());
    assert!(g.prepare_modern_hd_shop_comparison(&cells).is_none(), "沒有字型的字型被接受");
    g.font = font;
}

/// `drawNativeShop` 在裝備收件人畫面接上比較標籤（`append_modern_hd_shop_comparison`），F2 與忠實模式不產生；
/// 清單轉場（`drawModernHDFacilityList`）的標籤隨面板位移、裁在面板範圍內。
#[test]
fn comparison_labels_are_drawn_on_the_stable_screen_and_move_with_the_list_transition() {
    let Some(mut g) = equipment_game() else { return };
    let _ = recipient_frame(&mut g, 1);
    // 忠實模式與只開 F2：不產生標籤（沒有 HD 文字層）。
    let mut screen = Picture::new_image(640, 400);
    assert!(g.draw_native_shop(&mut screen));
    assert!(g.modern_hd_text.is_none());
    // HD 文字層：穩定畫面的標籤是 24 個。
    enable_hd_text(&mut g);
    let mut screen = Picture::new_image(640, 400);
    assert!(g.draw_native_shop(&mut screen));
    assert_eq!(labels(&g).iter().filter(|p| rect_empty(&p.clip)).count(), 24);
    // 清單轉場。
    assert!(g.begin_native_shop_recipient_opening());
    enable_hd_text(&mut g);
    let frames = g.native_shop_ui_job.as_ref().unwrap().frames.len() as i64;
    for frame in 0..frames {
        g.native_shop_ui_job.as_mut().unwrap().frame = frame;
        g.modern_hd_text.as_mut().unwrap().service_icons.clear();
        let mut screen = Picture::new_image(640, 400);
        assert!(g.draw_native_shop_ui_job(&mut screen), "第 {frame} 格沒有畫");
        let d = g.native_shop_ui_job.as_ref().unwrap().facility_list.as_ref().unwrap();
        let (shift, area) = d.placement(frame).unwrap();
        let icons = labels(&g);
        if rect_empty(&area) {
            assert!(icons.is_empty());
            continue;
        }
        assert_eq!(icons.len(), 24);
        let want = shop_comparison_placements(3);
        for (p, w) in icons.iter().zip(&want) {
            assert_eq!(p.origin, Point { x: w.origin.x, y: w.origin.y + shift });
            assert_eq!(p.clip, area);
        }
        g.native_shop_ui_job.as_mut().unwrap().drawn = false;
    }
}

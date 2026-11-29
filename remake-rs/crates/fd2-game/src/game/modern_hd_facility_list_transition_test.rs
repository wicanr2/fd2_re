//! 對應 Go `modern_hd_facility_list_transition_test.go` 與 `modern_hd_church_list_transition_test.go` 的 CPU 部分
//! （`TestModernHDFacilityListTransitionSourceAndFallback`、`TestModernHDChurchListTransitionSourceAndFallback`）。
//!
//! 未移植：`TestModernHDFacilityListTransitionRuntimeGPU`、`TestModernHDChurchListTransitionRuntimeGPU`（Ebiten GPU 逐位元組比對）。
//! Go 用正式 HD 圖包的 125 組人物；Rust 改用合成的純色人物與場景（見 `modern_hd_facility_test_support.rs`），
//! 原生畫格仍是真正的素材與合成器（要 `FD2_ASSET_PACK`）。物品清單（購買、販賣道具、轉讓道具）的 `bind` 用的是
//! 原生核對，列在 `item_lists_bind_and_item_rows_are_a_closed_door_without_icons`。
//!
//! Rust 新增：忠實模式的綁定不改工作與畫面（與沒有字型的孿生遊戲逐格相同）、F2 的 HD 場景與名冊圖層、HD 文字層的
//! 凍結問候語切分、`window_layers` 的圖層。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

const CHURCH_LISTS: [&str; 3] = ["status_roster", "transfer_source", "transfer_dest"];
const SHOP_LISTS: [&str; 6] =
    ["recipient_consumable", "recipient_equipment", "sell_roster", "equip_roster", "transfer_source", "transfer_dest"];

fn begin_list(g: &mut Game, owner: &str, mode: &str, closing: bool) -> bool {
    match (owner, mode, closing) {
        ("church", _, false) => g.begin_native_church_roster_opening(),
        ("church", _, true) => g.begin_native_church_roster_closing(None),
        ("shop", "recipient_consumable" | "recipient_equipment", false) => g.begin_native_shop_recipient_opening(),
        ("shop", "recipient_consumable" | "recipient_equipment", true) => g.begin_native_shop_recipient_closing(None),
        ("shop", "sell_roster", false) => g.begin_native_shop_sell_roster_opening(),
        ("shop", "sell_roster", true) => g.begin_native_shop_sell_roster_closing(None),
        ("shop", "equip_roster", false) => g.begin_native_shop_equip_roster_opening(),
        ("shop", "equip_roster", true) => g.begin_native_shop_equip_roster_closing(None),
        ("shop", _, false) => g.begin_native_shop_transfer_roster_opening(),
        ("shop", _, true) => g.begin_native_shop_transfer_roster_closing(None),
        _ => panic!("沒有這個清單：{owner} {mode}"),
    }
}

fn slot_of(owner: &str) -> FacilityJobSlot {
    FacilityJobSlot::of_owner(owner).expect("擁有者")
}

fn job_mut<'a>(g: &'a mut Game, owner: &str) -> &'a mut NativeClassUIJob {
    g.facility_job_mut(slot_of(owner)).expect("轉場工作")
}

fn draw_job(g: &mut Game, owner: &str, screen: &mut Picture) -> bool {
    if owner == "shop" { g.draw_native_shop_ui_job(screen) } else { g.draw_native_class_ui_job(screen) }
}

/// 每個清單狀態：（擁有者、模式、變體）。
fn list_cases() -> Vec<(&'static str, &'static str, i64)> {
    let mut cases = Vec::new();
    for mode in CHURCH_LISTS {
        cases.push(("church", mode, 0));
    }
    for variant in [1, 3, 5] {
        for mode in SHOP_LISTS {
            cases.push(("shop", mode, variant));
        }
    }
    cases
}

/// 開一個清單轉場工作；回傳工作（已存進 `Game`）。
fn bound_list(g: &mut Game, owner: &str, mode: &str, variant: i64, closing: bool, scroll_list: bool) {
    if owner == "shop" && mode.starts_with("recipient") {
        // 收件人名冊要有選定的商品（Go `shopDialogueTestState`）。
        set_shop_dialogue_state(g, variant, mode);
        (g.native_shop_recipient_cycle, g.native_shop_sell_roster_cycle) = (variant % 3, variant % 3);
    } else {
        set_state(g, owner, mode, variant, variant % 3);
    }
    if scroll_list {
        scroll(g, owner, mode);
    }
    assert!(begin_list(g, owner, mode, closing), "list job did not start {owner} {mode} {variant} {closing}");
}

/// Go `TestModernHDFacilityListTransitionSourceAndFallback`、`TestModernHDChurchListTransitionSourceAndFallback`：
/// 每個清單模式的綁定、凍結來源與失效條件。
#[test]
fn bind_freezes_native_source_and_rejects_invalid_state_in_every_list_mode() {
    let Some(mut g) = transition_game(None) else { return };
    let mut cases = 0;
    for (owner, mode, variant) in list_cases() {
        for closing in [false, true] {
            for scroll_list in [false, true] {
                // 綁定不碰上一幀的 HD 文字（Go `previous-frame`）。
                let previous = ModernHDTextFrame::default();
                previous.runs.push(ModernHDTextRun { text: "previous-frame".into(), ..Default::default() });
                g.modern_hd_text = Some(previous.clone());
                bound_list(&mut g, owner, mode, variant, closing, scroll_list);
                let kept = g.modern_hd_text.as_ref().expect("綁定換掉了上一幀的文字框");
                assert!(kept.runs.same(&previous.runs) && kept.runs.len() == 1, "綁定改了上一幀的 HD 文字");
                g.modern_hd_text = None;
                assert!(g.font.as_ref().unwrap().indexed_hd.is_none(), "擷取外洩到字型");
                let job = job_mut(&mut g, owner);
                let d = job.facility_list.take().unwrap_or_else(|| panic!("沒有綁定 {owner} {mode} {variant}"));
                let want = if closing { 5 } else { 6 };
                assert!(
                    d.raw_frames.len() == want
                        && job.frames.len() == want
                        && d.variant == if owner == "shop" { variant } else { 0 },
                    "frozen recipe lost native owner or phase"
                );
                assert_eq!((d.owner.as_str(), d.mode.as_str(), d.closing), (owner, mode, closing));
                assert_eq!(d.resource, if owner == "church" { 14 } else { [12, 29, 63][(variant / 2) as usize] });
                assert!(d.roster.is_some() && d.item_rows.is_none(), "名冊清單沒有物品列來源");
                assert!(!d.source_runs.is_empty() && !d.final_runs.is_empty(), "沒有擷取到 HD 文字");
                if closing {
                    assert_eq!(job.restore, d.source, "restore changed");
                }
                for i in 0..want {
                    assert_eq!(d.raw_frames[i], job.frames[i], "original job buffers changed");
                    let (shift, area) = d.placement(i as i64).expect("placement");
                    let step = if closing { i as i64 + 1 } else { 5 - i as i64 };
                    assert!(
                        shift == 13 * step && area.min == Point { x: 5, y: 112 + shift } && area.max.y <= 200,
                        "native moving panel geometry changed {i} {shift} {area:?}"
                    );
                    // 凍結問候語與外框要圍著移動中的面板切開，不重複也不漏。
                    let base = rect(5, 112, 315, 198);
                    let outside = outside_facility_list(base, area);
                    for y in base.min.y..base.max.y {
                        for x in base.min.x..base.max.x {
                            let count = outside
                                .iter()
                                .filter(|r| r.min.x <= x && x < r.max.x && r.min.y <= y && y < r.max.y)
                                .count();
                            let inside = area.min.x <= x && x < area.max.x && area.min.y <= y && y < area.max.y;
                            assert_eq!(count, usize::from(!inside), "source greeting clip partition changed ({x},{y})");
                        }
                    }
                }
                let restore = d.placement(want as i64);
                assert_eq!(restore.is_some(), closing, "restore retained a moving list");
                assert!(restore.is_none_or(|(_, area)| rect_empty(&area)));
                assert!(
                    d.placement(-1).is_none() && d.placement(want as i64 + 1).is_none(),
                    "frame outside the phases admitted"
                );
                job.facility_list = Some(d);
                // 凍結的來源不與可變的工作畫格共用位元組。
                let original = job.frames[0][0];
                job.frames[0][0] ^= 1;
                assert_ne!(job.facility_list.as_ref().unwrap().raw_frames[0][0], job.frames[0][0]);
                job.frames[0][0] = original;
                cases += 1;
                g.native_class_ui_job = None;
                g.native_shop_ui_job = None;
            }
        }
    }
    assert_eq!(cases, list_cases().len() * 4, "case count");
}

/// 忠實模式：描述存在，繪製不作用；孿生遊戲（沒有字型，綁定不執行）逐格相同，工作狀態也相同。
#[test]
fn faithful_mode_draws_native_frames_and_matches_an_unbound_twin() {
    let Some(mut bound) = transition_game(None) else { return };
    let Some(mut twin) = transition_game(None) else { return };
    twin.font = None;
    for (owner, mode, variant) in
        [("church", "status_roster", 0), ("shop", "sell_roster", 1), ("shop", "transfer_dest", 5)]
    {
        for closing in [false, true] {
            bound_list(&mut bound, owner, mode, variant, closing, false);
            bound_list(&mut twin, owner, mode, variant, closing, false);
            assert!(job_mut(&mut bound, owner).facility_list.is_some(), "沒有綁定");
            assert!(job_mut(&mut twin, owner).facility_list.is_none(), "孿生遊戲不該綁定");
            let frames = job_mut(&mut bound, owner).frames.len() as i64 + i64::from(closing);
            for frame in 0..frames {
                for g in [&mut bound, &mut twin] {
                    job_mut(g, owner).frame = frame;
                }
                let (mut a, mut b) = (Picture::new_image(640, 400), Picture::new_image(640, 400));
                assert!(draw_job(&mut bound, owner, &mut a) && draw_job(&mut twin, owner, &mut b));
                assert_eq!(a, b, "{owner} {mode} 第 {frame} 格與原版畫面不同");
                assert!(
                    bound.modern_hd_scene.is_none() && bound.facility_list_roster_hd.is_none(),
                    "忠實模式留下 HD 狀態"
                );
                assert!(bound.window_layers().is_empty());
                for g in [&bound, &twin] {
                    let job = g.facility_job(slot_of(owner)).unwrap();
                    assert!(job.drawn && job.frame == frame);
                }
                let (jb, jt) = (job_mut(&mut bound, owner), job_mut(&mut twin, owner));
                (jb.drawn, jt.drawn) = (false, false);
            }
            bound.native_class_ui_job = None;
            bound.native_shop_ui_job = None;
            twin.native_class_ui_job = None;
            twin.native_shop_ui_job = None;
        }
    }
}

/// F2（只開 HD 美術）：每一格都用 HD 場景，原生像素只留在寫入遮罩內，名冊人物換成 HD 圖層。
#[test]
fn f2_draws_the_hd_scene_with_native_pixels_only_under_the_write_mask() {
    let set = transition_set();
    let Some(mut g) = transition_game(Some(set.clone())) else { return };
    art_only(&mut g);
    for (owner, mode, variant) in
        [("church", "status_roster", 0), ("shop", "recipient_consumable", 3), ("shop", "sell_roster", 1)]
    {
        for closing in [false, true] {
            bound_list(&mut g, owner, mode, variant, closing, false);
            let frames = job_mut(&mut g, owner).frames.len() as i64;
            let total = frames + i64::from(closing);
            for frame in 0..total {
                job_mut(&mut g, owner).frame = frame;
                let mut screen = Picture::new_image(640, 400);
                assert!(draw_job(&mut g, owner, &mut screen), "{owner} {mode} 第 {frame} 格沒有畫");
                let job = g.facility_job(slot_of(owner)).unwrap();
                let d = job.facility_list.as_ref().unwrap();
                let overlay = g.modern_hd_scene.as_ref().expect("沒有 HD 場景");
                assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), g.modern_facility(d.resource).unwrap()));
                assert_eq!(overlay.source, rect(0, 0, 1920, 1200));
                let (shift, area) = d.placement(frame).unwrap();
                // 期望的遮罩：來源遮罩，加上移動面板範圍內的最終遮罩（Go 的 `frame`、`mask` 組合）。
                let mut want_mask = d.source_mask.clone();
                for y in area.min.y..area.max.y {
                    let (from, to) = (((y - shift) * 320 + 5) as usize, (y * 320 + 5) as usize);
                    want_mask[to..to + 310].copy_from_slice(&d.final_mask[from..from + 310]);
                }
                let roster = d.roster.as_ref().unwrap();
                let in_unit = |x: i64, y: i64| {
                    !rect_empty(&area)
                        && roster.units.iter().any(|u| {
                            x >= u.origin.x
                                && x < u.origin.x + 24
                                && y >= u.origin.y + shift
                                && y < u.origin.y + shift + 24
                        })
                };
                let palette = &g.native_class_ui.as_ref().unwrap().palette;
                let raw: &Vec<u8> = if frame < frames { &d.raw_frames[frame as usize] } else { &d.source };
                let mut opaque = 0;
                for y in 0..200i64 {
                    for x in 0..320i64 {
                        let px = screen_px(&screen, x * 2, y * 2);
                        assert_eq!(
                            px[3] == 255,
                            want_mask[(y * 320 + x) as usize] == 255,
                            "{owner} {mode} {frame} 遮罩不符 ({x},{y})"
                        );
                        if px[3] == 255 {
                            opaque += 1;
                            if !in_unit(x, y) {
                                let c = palette[usize::from(raw[(y * 320 + x) as usize])];
                                assert_eq!(px, [c.r, c.g, c.b, 255], "{owner} {mode} {frame} 原生像素不符 ({x},{y})");
                            }
                        }
                    }
                }
                assert!(opaque > 0 && opaque < 64000, "遮罩不是整張畫面也不是空的");
                // 名冊圖層：面板移動時才有，圖在面板可視範圍內。
                let layers = g.window_layers();
                let list_layers: Vec<_> = layers.iter().filter(|l| l.band == WindowLayerBand::AboveGame).collect();
                if rect_empty(&area) {
                    assert!(
                        g.facility_list_roster_hd.is_none() && list_layers.is_empty(),
                        "restore retained moving Q layer"
                    );
                } else {
                    let plan = g.facility_list_roster_hd.as_ref().expect("名冊計畫");
                    assert_eq!(
                        (plan.frame, plan.shift, plan.clip, plan.id, plan.owner.as_str()),
                        (frame, shift, area, d.id, owner)
                    );
                    let clip = rect_mul(area, 6);
                    let mut want = 0;
                    for unit in &roster.units {
                        let at = Point { x: unit.origin.x * 6, y: (unit.origin.y + shift) * 6 };
                        if !rect_empty(&rect_intersect(rect(at.x, at.y, at.x + 144, at.y + 144), clip)) {
                            want += 1;
                        }
                    }
                    assert_eq!(list_layers.len(), want, "{owner} {mode} {frame} 名冊圖層數");
                    for layer in list_layers {
                        assert!(
                            layer.rect.max.y <= area.max.y * 2 && layer.rect.min.y >= area.min.y * 2,
                            "圖層超出面板範圍"
                        );
                    }
                }
                let job = job_mut(&mut g, owner);
                job.drawn = false;
            }
            g.native_class_ui_job = None;
            g.native_shop_ui_job = None;
        }
    }
}

/// 失效條件（Go 的 `mode`、`owner`、`job`、`locale`、`font`、`palette`、`help`、`transient`、`black`、`white`、`missing-hd`、`raw`）：
/// 任何一項不符都回 false，並清掉名冊計畫。
#[test]
fn draw_rejects_invalid_state_and_clears_the_roster_plan() {
    let set = transition_set();
    for (owner, mode, variant) in [("church", "status_roster", 0), ("shop", "sell_roster", 1)] {
        let Some(mut g) = transition_game(None) else { return };
        bound_list(&mut g, owner, mode, variant, false, false);
        for fault in [
            "mode",
            "owner",
            "locale",
            "font",
            "palette",
            "help",
            "transient",
            "black",
            "white",
            "missing-hd",
            "raw",
            "foreign-job",
            "church-job",
            "missing-scene",
        ] {
            // Go：先把兩個控制都換成 HD 美術，再逐項破壞。
            g.modern_story_portraits =
                Some(if fault == "missing-hd" { ModernStoryPortraitSet::default() } else { set.clone() });
            if fault == "missing-scene" {
                g.modern_story_portraits.as_mut().unwrap().facility_scenes.clear();
            }
            let (font, palette) = (g.font.clone(), g.native_class_ui.as_ref().unwrap().palette.clone());
            let locale = g.locale_id.clone();
            let mut saved_camp = None;
            let mode_before = (g.native_shop_mode.clone(), g.church_mode.clone());
            match fault {
                "mode" => {
                    g.native_shop_mode = "menu".into();
                    g.church_mode = "menu".into();
                }
                "owner" => saved_camp = g.camp.replace(owner_runner("hotel", 0)),
                "locale" => g.locale_id = "unbound".into(),
                "font" => g.font = None,
                "palette" => g.native_class_ui.as_mut().unwrap().palette[73] = ColorRgba::default(),
                "foreign-job" => g.native_church_ui_job = Some(NativeChurchUIJob::default()),
                "church-job" => {
                    if owner == "shop" {
                        g.native_class_ui_job = Some(NativeClassUIJob::default());
                    } else {
                        g.native_shop_ui_job = Some(NativeClassUIJob::default());
                    }
                }
                "raw" => job_mut(&mut g, owner).frames[0][0] ^= 1,
                _ => {}
            }
            g.help_visible = fault == "help";
            g.transient_ui = fault == "transient";
            g.native_full_dac_black = fault == "black";
            g.native_full_dac_white = fault == "white";
            g.facility_list_roster_hd = Some(ModernFacilityListRoster::default());
            let mut screen = Picture::new_image(640, 400);
            let ok = g.draw_modern_hd_facility_list(&mut screen, slot_of(owner));
            assert!(
                !ok && g.facility_list_roster_hd.is_none(),
                "invalid owner/source retained a presentation {owner} {fault}"
            );
            // 還原。
            if fault == "raw" {
                job_mut(&mut g, owner).frames[0][0] ^= 1;
            }
            (g.font, g.native_class_ui.as_mut().unwrap().palette) = (font, palette);
            g.locale_id = locale;
            if saved_camp.is_some() {
                g.camp = saved_camp;
            }
            (g.native_shop_mode, g.church_mode) = mode_before;
            g.native_church_ui_job = None;
            if owner == "shop" {
                g.native_class_ui_job = None;
            } else {
                g.native_shop_ui_job = None;
            }
            (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                (false, false, false, false);
            // 還原後同一份描述仍能畫（沒有因為失敗而壞掉）。
            g.modern_story_portraits = Some(set.clone());
            assert!(g.draw_modern_hd_facility_list(&mut screen, slot_of(owner)), "{owner} {fault} 還原後不能畫");
        }
    }
}

/// HD 文字層（測試設 `interface_mode = HD`）：凍結的問候語與清單文字依面板位移切開，外框成對。
#[test]
fn hd_text_layer_splits_the_greeting_and_moves_the_list_text() {
    let Some(mut g) = transition_game(None) else { return };
    for (owner, mode, variant) in [("church", "status_roster", 0), ("shop", "sell_roster", 1)] {
        for closing in [false, true] {
            bound_list(&mut g, owner, mode, variant, closing, false);
            enable_hd_text(&mut g);
            let total = job_mut(&mut g, owner).frames.len() as i64 + i64::from(closing);
            for frame in 0..total {
                job_mut(&mut g, owner).frame = frame;
                g.modern_hd_text.as_ref().unwrap().runs.clear();
                g.modern_hd_text.as_mut().unwrap().panels.clear();
                let mut screen = Picture::new_image(640, 400);
                assert!(draw_job(&mut g, owner, &mut screen), "{owner} {mode} {frame} HD 文字層沒有畫");
                let d = g.facility_job(slot_of(owner)).unwrap().facility_list.as_ref().unwrap();
                let (shift, area) = d.placement(frame).unwrap();
                let text = g.modern_hd_text.as_ref().unwrap();
                let panel = rect(5, 112, 315, 198);
                let pieces = outside_facility_list(panel, area).len();
                assert_eq!(text.panels.len(), pieces + usize::from(!rect_empty(&area)), "{owner} {frame} 外框數");
                let cover = rect_mul(area, 2);
                let runs = text.runs.to_vec();
                assert!(!runs.is_empty());
                for run in &runs {
                    // 沒有文字跨過面板邊界：來源文字在面板之外，最終文字全在面板之內。
                    let inside = rect_intersect(run.clip, cover);
                    assert!(rect_empty(&inside) || inside == run.clip, "文字跨過移動面板的邊界");
                }
                // 移動中的清單文字比凍結的最終文字下移 `shift * 2`。
                if !rect_empty(&area) {
                    let moved = d
                        .final_runs
                        .iter()
                        .filter(|r| !rect_empty(&rect_intersect((*r).clone().freeze_layout().clip, rect_mul(panel, 2))))
                        .count();
                    let drawn_final = runs
                        .iter()
                        .filter(|r| {
                            d.final_runs
                                .iter()
                                .any(|f| f.text == r.text && (r.y - f.y - (shift * 2) as f64).abs() < 1e-9)
                        })
                        .count();
                    assert!(moved > 0 && drawn_final > 0, "清單文字沒有下移");
                }
                assert!(text.service_icons.is_empty() || mode != "sell_roster");
                let job = job_mut(&mut g, owner);
                job.drawn = false;
            }
            g.modern_hd_text = None;
            g.native_class_ui_job = None;
            g.native_shop_ui_job = None;
        }
    }
}

/// 裝備收件人的 HD 比較圖示在 HD 文字層下是 `todo!`（`prepareModernHDShopComparison`，TTF 字面與圖格雜湊還沒移植），
/// 失敗即關閉，不畫成沒有圖示的近似畫面。
#[test]
#[should_panic(expected = "prepareModernHDShopComparison")]
fn equipment_recipient_comparison_fails_closed_under_hd_text() {
    let Some(mut g) = transition_game(None) else { panic!("prepareModernHDShopComparison（略過：沒有素材）") };
    bound_list(&mut g, "shop", "recipient_equipment", 1, false, false);
    enable_hd_text(&mut g);
    job_mut(&mut g, "shop").frame = 2;
    let mut screen = Picture::new_image(640, 400);
    g.draw_native_shop_ui_job(&mut screen);
}

/// 物品清單（購買）：綁定核對原生物品列；HD 圖示的放置（`uiPanelIcons` 載入器未移植）在沒有圖示的主題下等於 Go 的
/// 退路，整個清單轉場不畫 HD。
#[test]
fn item_lists_bind_and_item_rows_are_a_closed_door_without_icons() {
    let set = transition_set();
    let Some(mut g) = transition_game(Some(set)) else { return };
    set_shop_dialogue_state(&mut g, 1, "purchase");
    let goods: Vec<campaign::Good> =
        (0..8).map(|id| campaign::Good { id, name: String::new(), price: 10 + id }).collect();
    g.camp = Some(campaign::new_runner(&campaign::Campaign {
        start: "shop".into(),
        nodes: BTreeMap::from([(
            "shop".to_string(),
            campaign::Node { r#type: "shop".into(), native_hub_variant: 1, goods, ..Default::default() },
        )]),
        ..Default::default()
    }));
    for closing in [false, true] {
        let ok =
            if closing { g.begin_native_shop_purchase_closing(None) } else { g.begin_native_shop_purchase_opening() };
        assert!(ok, "purchase list job");
        let job = g.native_shop_ui_job.as_ref().unwrap();
        let d = job.facility_list.as_ref().expect("購買清單沒有綁定");
        assert!(d.item_rows.is_some() && d.roster.is_none(), "item list invented roster units");
        let items = d.item_rows.as_ref().unwrap();
        assert_eq!(items.ids.len(), 6);
        assert!(items.placements(&d.final_frame).is_some(), "frozen item proof differs from original final");
        // 凍結的物品來源不與活的素材共用位元組。
        let live = g.native_shop_ui.as_ref().unwrap().item_assets.raw_cells.as_ref().unwrap()[&59].pixels[0];
        let mut live_cell = items.cell(59);
        live_cell.pixels[0] ^= 1;
        assert_eq!(g.native_shop_ui.as_ref().unwrap().item_assets.raw_cells.as_ref().unwrap()[&59].pixels[0], live);
        // F2：HD 場景畫清單，沒有 HD 圖示也不影響美術層。
        art_only(&mut g);
        g.native_shop_ui_job.as_mut().unwrap().frame = 2;
        let mut screen = Picture::new_image(640, 400);
        assert!(g.draw_native_shop_ui_job(&mut screen));
        assert!(g.facility_list_roster_hd.is_some(), "清單轉場要記下最後一次實際繪製（稽核用）");
        assert!(g.facility_list_roster_hd.as_ref().unwrap().units.is_empty());
        g.native_shop_ui_job = None;
        g.modern_story_portraits = Some(transition_set());
    }
    // HD 文字層而主題沒有圖示：物品列放置不成立，清單轉場退回原生畫格（Go 載入沒有圖示的主題時同）。
    assert!(g.begin_native_shop_purchase_opening());
    enable_hd_text(&mut g);
    g.native_shop_ui_job.as_mut().unwrap().frame = 2;
    let mut screen = Picture::new_image(640, 400);
    assert!(!g.draw_modern_hd_facility_list(&mut screen, FacilityJobSlot::Shop));
}

/// 正式 HD 圖包：商店三款與教會的服務選單、清單、確認、回覆與成功演出的每一格，以真實場景與真實成功頭像畫出
/// （Go 由 GPU 測試涵蓋）。每一格都畫成功、場景是圖包裡的那一張、原生像素只佔畫面的一部分。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_transitions_draw_over_the_scenes() {
    let set = real_theme_set();
    let Some(mut g) = transition_game(Some(set.clone())) else {
        panic!("原版素材（FD2_ASSET_PACK）或字型不在")
    };
    art_only(&mut g);
    let transparent = |screen: &Picture| {
        (0..64000).filter(|&i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] != 255).count()
    };
    let mut report = Vec::new();
    // 逐個畫面：（說明、準備、開始、擁有者、取得場景資源）。
    type Scenario = (String, Box<dyn Fn(&mut Game)>, Box<dyn Fn(&mut Game) -> bool>, &'static str, i64);
    let mut scenarios: Vec<Scenario> = Vec::new();
    for (variant, resource) in [(1, 12), (3, 29), (5, 63)] {
        scenarios.push((
            format!("商店{variant} 選單開"),
            Box::new(move |g| set_state(g, "shop", "menu", variant, 0)),
            Box::new(|g| g.begin_native_shop_service_opening()),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 選單關"),
            Box::new(move |g| set_state(g, "shop", "menu", variant, 0)),
            Box::new(|g| g.begin_native_shop_service_closing(None)),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 收件人開"),
            Box::new(move |g| {
                set_shop_dialogue_state(g, variant, "recipient_consumable");
                g.native_shop_recipient_cycle = variant % 3;
            }),
            Box::new(|g| g.begin_native_shop_recipient_opening()),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 販賣名冊關"),
            Box::new(move |g| set_state(g, "shop", "sell_roster", variant, 0)),
            Box::new(|g| g.begin_native_shop_sell_roster_closing(None)),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 購買確認開"),
            Box::new(move |g| shop_dialogue(g, variant, "confirm")),
            Box::new(|g| g.begin_native_shop_confirmation_opening()),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 購買確認關"),
            Box::new(move |g| shop_dialogue(g, variant, "confirm")),
            Box::new(|g| g.begin_native_shop_confirmation_choice_closing(None)),
            "shop",
            resource,
        ));
        scenarios.push((
            format!("商店{variant} 無人可收開"),
            Box::new(move |g| shop_dialogue(g, variant, "no_recipient")),
            Box::new(|g| g.begin_native_shop_no_eligible_recipient_opening()),
            "shop",
            resource,
        ));
    }
    scenarios.push((
        "教會 選單開".into(),
        Box::new(|g| set_state(g, "church", "menu", 0, 0)),
        Box::new(|g| g.begin_native_church_menu_opening()),
        "church-menu",
        14,
    ));
    scenarios.push((
        "教會 選單關".into(),
        Box::new(|g| set_state(g, "church", "menu", 0, 0)),
        Box::new(|g| g.begin_native_church_menu_closing(None)),
        "church-menu",
        14,
    ));
    scenarios.push((
        "教會 名冊開".into(),
        Box::new(|g| set_state(g, "church", "status_roster", 0, 0)),
        Box::new(|g| g.begin_native_church_roster_opening()),
        "church",
        14,
    ));
    scenarios.push((
        "教會 名冊關".into(),
        Box::new(|g| set_state(g, "church", "transfer_dest", 0, 0)),
        Box::new(|g| g.begin_native_church_roster_closing(None)),
        "church",
        14,
    ));
    scenarios.push((
        "教會 轉職確認開".into(),
        Box::new(|g| set_church_dialogue_state(g, "class_confirm")),
        Box::new(|g| g.begin_native_class_confirmation_opening()),
        "church",
        14,
    ));
    scenarios.push((
        "教會 轉職確認關".into(),
        Box::new(|g| set_church_dialogue_state(g, "class_confirm")),
        Box::new(|g| g.begin_native_class_confirmation_closing(None)),
        "church",
        14,
    ));
    scenarios.push((
        "教會 復活確認開".into(),
        Box::new(|g| set_church_dialogue_state(g, "revive_confirm")),
        Box::new(|g| g.begin_native_church_revive_confirmation_opening()),
        "church",
        14,
    ));
    scenarios.push((
        "教會 滿欄訊息開".into(),
        Box::new(|g| set_church_dialogue_state(g, "transfer_full")),
        Box::new(|g| g.begin_native_church_transfer_full_opening()),
        "church",
        14,
    ));
    scenarios.push((
        "教會 滿欄訊息關".into(),
        Box::new(|g| set_church_dialogue_state(g, "transfer_full")),
        Box::new(|g| g.begin_native_church_transfer_full_closing(None)),
        "church",
        14,
    ));
    for (name, prepare, begin, owner, resource) in scenarios {
        (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
        prepare(&mut g);
        assert!(begin(&mut g), "{name} 沒有開始");
        let scene = set.facility_scenes[&resource].clone();
        let (frames, closing) = {
            let (frames, restore) = match owner {
                "shop" => g.native_shop_ui_job.as_ref().map(|j| (j.frames.len(), !j.restore.is_empty())).unwrap(),
                "church-menu" => {
                    g.native_church_ui_job.as_ref().map(|j| (j.frames.len(), !j.restore.is_empty())).unwrap()
                }
                _ => g.native_class_ui_job.as_ref().map(|j| (j.frames.len(), !j.restore.is_empty())).unwrap(),
            };
            (frames as i64 + i64::from(restore), restore)
        };
        let mut worst = 64000;
        for frame in 0..frames {
            match owner {
                "shop" => g.native_shop_ui_job.as_mut().unwrap().frame = frame,
                "church-menu" => g.native_church_ui_job.as_mut().unwrap().frame = frame,
                _ => g.native_class_ui_job.as_mut().unwrap().frame = frame,
            }
            g.modern_hd_scene = None;
            let mut screen = Picture::new_image(640, 400);
            let drawn = match owner {
                "shop" => g.draw_native_shop_ui_job(&mut screen),
                "church-menu" => g.draw_native_church_ui_job(&mut screen),
                _ => g.draw_native_class_ui_job(&mut screen),
            };
            assert!(drawn, "{name} 第 {frame} 格沒有畫");
            let overlay = g
                .modern_hd_scene
                .as_ref()
                .unwrap_or_else(|| panic!("{name} 第 {frame} 格沒有用 HD 場景（退回原生畫格）"));
            assert!(Arc::ptr_eq(&overlay.scene.as_ref().unwrap().image, &scene.image), "{name}：不是圖包裡的場景");
            let layers = g.window_layers();
            assert!(layers[0].band == WindowLayerBand::BelowGame && Arc::ptr_eq(&layers[0].image, &scene.image));
            worst = worst.min(transparent(&screen));
            match owner {
                "shop" => g.native_shop_ui_job.as_mut().unwrap().drawn = false,
                "church-menu" => g.native_church_ui_job.as_mut().unwrap().drawn = false,
                _ => g.native_class_ui_job.as_mut().unwrap().drawn = false,
            }
        }
        assert!(worst > 64000 / 8, "{name}：HD 場景沒有透出來（最少透明 {worst}）");
        report.push(format!("{name}：{frames} 格{} 最少透明 {worst}", if closing { "（含還原）" } else { "" }));
    }
    // 成功演出：每一步，補丁與白光。
    for resource in [12, 29, 63, 14] {
        (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
        let slot = if resource == 14 {
            set_church_dialogue_state(&mut g, "revive_confirm");
            assert!(g.begin_native_church_revive_success(None));
            FacilityJobSlot::Class
        } else {
            let variant = match resource {
                12 => 1,
                29 => 3,
                _ => 5,
            };
            set_shop_dialogue_state(&mut g, variant, "success");
            let timeline = g.native_secret_shop_success_effect().unwrap();
            g.native_shop_ui_job = Some(NativeClassUIJob { timeline, ..Default::default() });
            FacilityJobSlot::Shop
        };
        let scene = set.facility_scenes[&resource].clone();
        let steps = g.facility_job(slot).unwrap().timeline.len();
        let (mut patches, mut whites) = (0, 0);
        for index in 0..steps {
            let mut screen = Picture::new_image(640, 400);
            assert!(
                g.draw_modern_hd_facility_success(&mut screen, slot, index),
                "資源 {resource} 第 {index} 步沒有畫（成功頭像組沒有載入？）"
            );
            let overlay = g.modern_hd_scene.as_ref().unwrap();
            assert!(Arc::ptr_eq(&overlay.scene.as_ref().unwrap().image, &scene.image));
            let step = g.facility_job(slot).unwrap().timeline[index].facility_success.clone().unwrap();
            assert_eq!(overlay.white_delta, step.delta);
            patches += usize::from(overlay.success.is_some());
            whites += usize::from(step.delta > 0);
            assert_eq!(overlay.success.is_some(), step.stage >= 0);
        }
        assert!(patches > 0, "資源 {resource} 沒有頭像補丁");
        report.push(format!("成功演出 {resource}：{steps} 步，補丁 {patches} 步，白光 {whites} 步"));
    }
    for line in report {
        println!("{line}");
    }
}

/// 商店確認與回覆模式的狀態（含暫存的購買、販賣選擇與一件商品）。
fn shop_dialogue(g: &mut Game, variant: i64, mode: &str) {
    set_shop_dialogue_state(g, variant, mode);
    g.native_shop_has_pending_unit = true;
    g.native_shop_pending_unit = g.party_roster[&0].clone();
}

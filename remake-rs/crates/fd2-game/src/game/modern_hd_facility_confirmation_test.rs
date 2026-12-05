//! 對應 Go `modern_hd_church_confirmation_transition_test.go`、`modern_hd_facility_reply_transition_test.go` 的 CPU 部分
//! （`TestModernHDChurchConfirmationSourceAndFallback`、`TestModernHDFacilityReplySourceAndFallback`）。
//!
//! 未移植：`*GPU*`、`*Prototype*`（Ebiten GPU 逐位元組比對與截圖收據）。Go 用正式 HD 圖包；Rust 改用合成的純色場景，
//! 原生畫格仍是真正的素材與合成器（要 `FD2_ASSET_PACK` 與 Noto CJK）。
//!
//! Rust 新增：忠實模式的綁定不改工作與畫面（與沒有字型的孿生遊戲逐格相同）、F2 的 HD 場景與選項按鈕遮罩、
//! 綁定不改交易狀態。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

type Begin = fn(&mut Game) -> bool;

/// 一個確認或回覆工作：（擁有者、變體、模式、種類、開始函式、準備狀態）。
struct Case {
    owner: &'static str,
    variant: i64,
    mode: &'static str,
    kind: &'static str,
    begin: Begin,
    prepare: fn(&mut Game, i64),
}

fn church_state(mode: &'static str) -> fn(&mut Game, i64) {
    match mode {
        "class_confirm" => |g, _| set_church_dialogue_state(g, "class_confirm"),
        "revive_confirm" => |g, _| set_church_dialogue_state(g, "revive_confirm"),
        "revive_empty" => |g, _| set_church_dialogue_state(g, "revive_empty"),
        "revive_insufficient" => |g, _| set_church_dialogue_state(g, "revive_insufficient"),
        _ => |g, _| set_church_dialogue_state(g, "transfer_full"),
    }
}

fn shop_confirm_state(g: &mut Game, variant: i64, mode: &str) {
    set_shop_dialogue_state(g, variant, mode);
    g.native_shop_has_pending_unit = true;
    g.native_shop_pending_unit = g.party_roster[&0].clone();
    g.native_shop_sell_item_ids = vec![0];
    (g.shop_sell_unit_sel, g.shop_sell_slot_sel) = (0, 0);
    g.shop_pending = g.camp.as_ref().unwrap().shop_goods()[0].clone();
    g.gold = 5;
}

fn cases() -> Vec<Case> {
    let mut cases = vec![
        Case {
            owner: "church",
            variant: 0,
            mode: "class_confirm",
            kind: "opening",
            begin: |g| g.begin_native_class_confirmation_opening(),
            prepare: church_state("class_confirm"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "class_confirm",
            kind: "closing",
            begin: |g| g.begin_native_class_confirmation_closing(None),
            prepare: church_state("class_confirm"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_confirm",
            kind: "opening",
            begin: |g| g.begin_native_church_revive_confirmation_opening(),
            prepare: church_state("revive_confirm"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_confirm",
            kind: "closing",
            begin: |g| g.begin_native_church_revive_confirmation_closing(None),
            prepare: church_state("revive_confirm"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_confirm",
            kind: "choice_only",
            begin: |g| g.begin_native_church_revive_choice_closing(None),
            prepare: church_state("revive_confirm"),
        },
        // 回覆（沒有選項相位）
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_empty",
            kind: "pane_opening",
            begin: |g| {
                g.open_native_church_revive_empty();
                g.native_class_ui_job.is_some()
            },
            prepare: church_state("revive_empty"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_empty",
            kind: "pane_closing",
            begin: |g| g.begin_native_church_revive_message_closing(None),
            prepare: church_state("revive_empty"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "revive_insufficient",
            kind: "pane_closing",
            begin: |g| g.begin_native_church_revive_message_closing(None),
            prepare: church_state("revive_insufficient"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "transfer_full",
            kind: "pane_opening",
            begin: |g| g.begin_native_church_transfer_full_opening(),
            prepare: church_state("transfer_full"),
        },
        Case {
            owner: "church",
            variant: 0,
            mode: "transfer_full",
            kind: "pane_closing",
            begin: |g| g.begin_native_church_transfer_full_closing(None),
            prepare: church_state("transfer_full"),
        },
    ];
    macro_rules! shop {
        ($variant:expr, $mode:expr, $kind:expr, $begin:expr) => {
            cases.push(Case {
                owner: "shop",
                variant: $variant,
                mode: $mode,
                kind: $kind,
                begin: $begin,
                prepare: |g, variant| shop_confirm_state(g, variant, $mode),
            });
        };
    }
    for variant in [1, 3, 5] {
        shop!(variant, "confirm", "opening", |g| g.begin_native_shop_confirmation_opening());
        shop!(variant, "confirm", "choice_only", |g| g.begin_native_shop_confirmation_choice_closing(None));
        shop!(variant, "confirm", "dialogue_only", |g| {
            let frame = g.native_shop_post_choice_close_frame().expect("詢問畫格");
            g.begin_native_shop_dialogue_closing(&frame, None)
        });
        shop!(variant, "equip_confirm", "opening", |g| g.begin_native_shop_equip_confirmation_opening());
        shop!(variant, "equip_confirm", "closing", |g| g.begin_native_shop_equip_confirmation_closing(None));
        shop!(variant, "sell_confirm", "opening", |g| g.begin_native_shop_sell_confirmation_opening());
        shop!(variant, "sell_confirm", "closing", |g| g.begin_native_shop_sell_confirmation_closing(None));
        shop!(variant, "recipient_full", "pane_opening", |g| g.begin_native_shop_recipient_full_opening());
        shop!(variant, "recipient_full", "pane_closing", |g| g.begin_native_shop_recipient_full_closing(None));
        shop!(variant, "no_recipient", "pane_opening", |g| g.begin_native_shop_no_eligible_recipient_opening());
        shop!(variant, "no_recipient", "pane_closing", |g| g.begin_native_shop_no_eligible_recipient_closing(None));
        shop!(variant, "sell_empty", "pane_opening", |g| g.begin_native_shop_sell_empty_opening());
        shop!(variant, "sell_empty", "pane_closing", |g| g.begin_native_shop_sell_empty_closing(None));
        shop!(variant, "transfer_intro", "pane_opening", |g| g.begin_native_shop_transfer_message_opening());
        shop!(variant, "transfer_intro", "pane_closing", |g| g.begin_native_shop_transfer_message_closing(None));
        shop!(variant, "insufficient", "pane_closing", |g| {
            let frame = g.compose_native_shop_insufficient_gold().expect("金額不足畫格");
            g.begin_native_shop_dialogue_closing(&frame, None)
        });
    }
    cases
}

fn is_reply(kind: &str) -> bool {
    kind.starts_with("pane_")
}

fn slot_of(owner: &str) -> FacilityJobSlot {
    FacilityJobSlot::of_owner(owner).expect("擁有者")
}

fn job_mut<'a>(g: &'a mut Game, owner: &str) -> &'a mut NativeClassUIJob {
    g.facility_job_mut(slot_of(owner)).expect("轉場工作")
}

fn start(g: &mut Game, c: &Case) {
    (c.prepare)(g, c.variant);
    assert!((c.begin)(g), "job did not start {} {} {} {}", c.owner, c.variant, c.mode, c.kind);
}

fn draw_job(g: &mut Game, owner: &str, screen: &mut Picture) -> bool {
    if owner == "shop" { g.draw_native_shop_ui_job(screen) } else { g.draw_native_class_ui_job(screen) }
}

fn clear_jobs(g: &mut Game) {
    (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
}

/// Go `TestModernHDChurchConfirmationSourceAndFallback`、`TestModernHDFacilityReplySourceAndFallback`：
/// 每個確認與回覆工作的綁定、凍結來源、各格的原生畫格與還原、失效條件。
#[test]
fn bind_freezes_native_frames_and_rejects_invalid_state() {
    let Some(mut g) = transition_game(None) else { return };
    let set = transition_set();
    let (mut frames, mut guards, mut restores) = (0, 0, 0);
    for c in cases() {
        // 綁定不改交易狀態（Go `binding mutated transaction`）。
        (c.prepare)(&mut g, c.variant);
        let before = format!("{:?}{:?}{}{:?}", g.party_roster, g.native_shop_pending_unit, g.gold, g.shop_pending);
        start(&mut g, &c);
        let after = format!("{:?}{:?}{}{:?}", g.party_roster, g.native_shop_pending_unit, g.gold, g.shop_pending);
        assert_eq!(before, after, "binding mutated transaction {} {} {}", c.owner, c.mode, c.kind);
        let label = format!("{} {} {} {}", c.owner, c.variant, c.mode, c.kind);
        let job = job_mut(&mut g, c.owner);
        let d = job.church_confirmation.take().unwrap_or_else(|| panic!("沒有綁定 {label}"));
        assert_eq!((d.owner.as_str(), d.mode.as_str(), d.kind.as_str()), (c.owner, c.mode, c.kind), "{label}");
        assert_eq!(d.pane_opening, c.kind == "pane_opening", "{label}");
        assert_eq!(
            d.choice_frames,
            match c.kind {
                "dialogue_only" => 0,
                k if is_reply(k) => 0,
                _ => 4,
            },
            "{label}"
        );
        for (i, frame) in job.frames.iter().enumerate() {
            let (p, ok) = d.compose(i as i64, false);
            assert!(ok && p.pixels == *frame && d.raw_frames[i] == *frame, "native plan differs {label} {i}");
            let (hd, ok) = d.compose(i as i64, true);
            assert!(
                ok && hd.pixels.len() == 64000 && hd.mask.len() == 64000 && !hd.panels.is_empty(),
                "HD plan absent {label} {i}"
            );
            if is_reply(c.kind) {
                assert!(!hd.choice && hd.choices.is_empty(), "invented choice {label}");
            }
            frames += 1;
        }
        let (restore, ok) = d.compose(job.frames.len() as i64, false);
        if d.restore_source {
            assert!(ok && restore.name == "restore" && restore.pixels == job.restore, "restore changed {label}");
            restores += 1;
        } else {
            assert!(!ok, "invented restore frame {label}");
        }
        // 凍結的選項不與使用中的素材共用位元組。
        if !is_reply(c.kind) {
            let ui = g.native_class_ui.as_mut().unwrap();
            let original = ui.choices[16].pixels[0];
            ui.choices[16].pixels[0] ^= 1;
            assert_eq!(d.choices[0].pixels[0], original, "frozen choice aliases active UI {label}");
            ui.choices[16].pixels[0] = original;
        }
        job_mut(&mut g, c.owner).church_confirmation = Some(d);
        // 原版：兩個控制都關著，上一次的繪製紀錄被清掉。
        let slot = slot_of(c.owner);
        let mut screen = Picture::new_image(640, 400);
        job_mut(&mut g, c.owner).church_confirmation.as_mut().unwrap().last_draw =
            Some(ModernChurchConfirmationDraw { frame: 99, ..Default::default() });
        assert!(!g.draw_modern_hd_facility_confirmation(&mut screen, slot), "original retained HD Draw {label}");
        assert!(job_mut(&mut g, c.owner).church_confirmation.as_ref().unwrap().last_draw.is_none(), "{label}");
        // 失效條件（Go 的 mode、owner、job、foreign-job、locale、font、palette、raw、restore、help、transient、black、white、chrome、buttons、variant）。
        for fault in [
            "mode",
            "owner",
            "job",
            "foreign-job",
            "locale",
            "font",
            "palette",
            "raw",
            "help",
            "transient",
            "black",
            "white",
            "chrome",
            "buttons",
            "variant",
            "missing-hd",
        ] {
            if fault == "variant" && c.owner != "shop" {
                continue;
            }
            g.modern_story_portraits =
                Some(if fault == "missing-hd" { ModernStoryPortraitSet::default() } else { set.clone() });
            let (font, locale, palette) =
                (g.font.clone(), g.locale_id.clone(), g.native_class_ui.as_ref().unwrap().palette.clone());
            let (shop_mode, church_mode, variant) =
                (g.native_shop_mode.clone(), g.church_mode.clone(), g.native_shop_variant);
            let mut saved_camp = None;
            let mut saved_job = None;
            let (mut saved_chrome, mut saved_buttons) = (None, None);
            match fault {
                "mode" => {
                    g.native_shop_mode = "unbound".into();
                    g.church_mode = "unbound".into();
                }
                "owner" => saved_camp = g.camp.replace(owner_runner("hotel", 0)),
                "job" => saved_job = job_mut(&mut g, c.owner).church_confirmation.take().map(|d| (d, false)),
                "foreign-job" => g.native_church_ui_job = Some(NativeChurchUIJob::default()),
                "locale" => g.locale_id = "unbound".into(),
                "font" => g.font = None,
                "palette" => g.native_class_ui.as_mut().unwrap().palette[73] = ColorRgba::default(),
                "raw" => job_mut(&mut g, c.owner).frames[0][0] ^= 1,
                "chrome" => saved_chrome = job_mut(&mut g, c.owner).church_confirmation.as_mut().unwrap().chrome.take(),
                "buttons" => {
                    saved_buttons = job_mut(&mut g, c.owner).church_confirmation.as_mut().unwrap().buttons.take()
                }
                "variant" => g.native_shop_variant = 0,
                _ => {}
            }
            g.help_visible = fault == "help";
            g.transient_ui = fault == "transient";
            g.native_full_dac_black = fault == "black";
            g.native_full_dac_white = fault == "white";
            if let Some(d) = job_mut(&mut g, c.owner).church_confirmation.as_mut() {
                d.last_draw = Some(ModernChurchConfirmationDraw { frame: 99, ..Default::default() });
            }
            let ok = g.draw_modern_hd_facility_confirmation(&mut screen, slot);
            assert!(!ok, "bad source retained HD {label} {fault}");
            if let Some(d) = job_mut(&mut g, c.owner).church_confirmation.as_ref() {
                assert!(d.last_draw.is_none(), "{label} {fault}");
            }
            // 還原。
            if let Some((d, _)) = saved_job {
                job_mut(&mut g, c.owner).church_confirmation = Some(d);
            }
            if fault == "raw" {
                job_mut(&mut g, c.owner).frames[0][0] ^= 1;
            }
            if let Some(d) = job_mut(&mut g, c.owner).church_confirmation.as_mut() {
                // 破壞的是描述自己：放回原本的外框與按鈕。
                if saved_chrome.is_some() {
                    d.chrome = saved_chrome;
                }
                if saved_buttons.is_some() {
                    d.buttons = saved_buttons;
                }
                d.last_draw = None;
            }
            g.font = font;
            g.locale_id = locale;
            g.native_class_ui.as_mut().unwrap().palette = palette;
            (g.native_shop_mode, g.church_mode, g.native_shop_variant) = (shop_mode, church_mode, variant);
            if saved_camp.is_some() {
                g.camp = saved_camp;
            }
            g.native_church_ui_job = None;
            (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                (false, false, false, false);
            guards += 1;
        }
        g.modern_story_portraits = None;
        clear_jobs(&mut g);
    }
    assert!(frames > 300 && guards > 900 && restores > 25, "frames={frames} guards={guards} restores={restores}");
}

/// 忠實模式：描述存在，繪製不作用；與沒有字型的孿生遊戲（綁定不執行）逐格相同。
#[test]
fn faithful_mode_matches_an_unbound_twin() {
    let Some(mut bound) = transition_game(None) else { return };
    let Some(mut twin) = transition_game(None) else { return };
    twin.font = None;
    for c in cases() {
        if c.variant > 1 {
            continue;
        }
        start(&mut bound, &c);
        start(&mut twin, &c);
        assert!(job_mut(&mut bound, c.owner).church_confirmation.is_some(), "沒有綁定 {} {}", c.mode, c.kind);
        assert!(job_mut(&mut twin, c.owner).church_confirmation.is_none());
        let total = job_mut(&mut bound, c.owner).frames.len() as i64
            + i64::from(!job_mut(&mut bound, c.owner).restore.is_empty());
        for frame in 0..total {
            for g in [&mut bound, &mut twin] {
                job_mut(g, c.owner).frame = frame;
            }
            let (mut a, mut b) = (Picture::new_image(640, 400), Picture::new_image(640, 400));
            assert!(draw_job(&mut bound, c.owner, &mut a) && draw_job(&mut twin, c.owner, &mut b));
            assert_eq!(a, b, "{} {} {} 第 {frame} 格與沒有綁定的畫面不同", c.owner, c.mode, c.kind);
            assert!(bound.modern_hd_scene.is_none() && bound.window_layers().is_empty());
            for g in [&mut bound, &mut twin] {
                let job = job_mut(g, c.owner);
                assert!(job.drawn && job.frame == frame);
                job.drawn = false;
            }
        }
        clear_jobs(&mut bound);
        clear_jobs(&mut twin);
    }
}

/// F2：每一格用 HD 場景；原生像素只留在寫入遮罩內，選項按鈕的原生格在遮罩內（Go `modernChurchConfirmationFrame.mask`）。
#[test]
fn f2_draws_the_hd_scene_with_buttons_and_dialogue_over_it() {
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    art_only(&mut g);
    let mut drawn = 0;
    for c in cases() {
        if c.variant > 1 {
            continue;
        }
        start(&mut g, &c);
        let total =
            job_mut(&mut g, c.owner).frames.len() as i64 + i64::from(!job_mut(&mut g, c.owner).restore.is_empty());
        for frame in 0..total {
            job_mut(&mut g, c.owner).frame = frame;
            let mut screen = Picture::new_image(640, 400);
            assert!(draw_job(&mut g, c.owner, &mut screen), "{} {} {} {frame}", c.owner, c.mode, c.kind);
            let job = g.facility_job(slot_of(c.owner)).unwrap();
            let d = job.church_confirmation.as_ref().unwrap();
            let last = d.last_draw.as_ref().expect("最近一次繪製紀錄");
            assert!(last.art_hd && !last.interface_hd && last.frame == frame, "{last:?}");
            let overlay = g.modern_hd_scene.as_ref().expect("沒有 HD 場景");
            assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), g.modern_facility(d.resource).unwrap()));
            let (p, ok) = d.compose(frame, false);
            assert!(ok);
            let palette = &g.native_class_ui.as_ref().unwrap().palette;
            let mut opaque = 0;
            for y in 0..200i64 {
                for x in 0..320i64 {
                    let px = screen_px(&screen, x * 2, y * 2);
                    assert_eq!(
                        px[3] == 255,
                        p.mask[(y * 320 + x) as usize] == 255,
                        "{} {} {frame} 遮罩不符 ({x},{y})",
                        c.mode,
                        c.kind
                    );
                    if px[3] == 255 {
                        opaque += 1;
                        let color = palette[usize::from(p.pixels[(y * 320 + x) as usize])];
                        assert_eq!(px, [color.r, color.g, color.b, 255]);
                    }
                }
            }
            assert!(opaque > 0 && opaque < 64000);
            // 選項按鈕出現在遮罩內。
            if p.choice {
                let positions = d.buttons.as_ref().unwrap().placements(p.phase, p.choice_frame, 0, 0).unwrap();
                assert_eq!(positions.len(), 2);
                for pos in &positions {
                    let cell = &d.choices[pos.option as usize];
                    for y in 0..cell.height {
                        for x in 0..cell.width {
                            if cell.pixels[(y * cell.width + x) as usize] != 0 {
                                let at = ((pos.rect.min.y + y) * 320 + pos.rect.min.x + x) as usize;
                                assert_eq!(p.mask[at], 255, "選項格不在遮罩內");
                            }
                        }
                    }
                }
            }
            job_mut(&mut g, c.owner).drawn = false;
            drawn += 1;
        }
        clear_jobs(&mut g);
    }
    assert!(drawn > 150, "drawn={drawn}");
}

/// HD 文字層（測試設 `interface_mode = HD`）：問句與對話外框進文字層，選項按鈕收進 `choices`（繪製屬 #331）。
#[test]
fn hd_text_layer_collects_runs_panels_and_buttons() {
    let Some(mut g) = transition_game(None) else { return };
    for c in cases()
        .into_iter()
        .filter(|c| c.variant <= 1 && matches!(c.kind, "opening" | "closing" | "choice_only" | "pane_opening"))
    {
        start(&mut g, &c);
        enable_hd_text(&mut g);
        let total = job_mut(&mut g, c.owner).frames.len() as i64;
        for frame in 0..total {
            job_mut(&mut g, c.owner).frame = frame;
            g.modern_hd_text.as_ref().unwrap().runs.clear();
            g.modern_hd_text.as_mut().unwrap().panels.clear();
            g.modern_hd_text.as_mut().unwrap().choices.clear();
            let mut screen = Picture::new_image(640, 400);
            assert!(draw_job(&mut g, c.owner, &mut screen), "{} {} {} {frame}", c.owner, c.mode, c.kind);
            let d = g.facility_job(slot_of(c.owner)).unwrap().church_confirmation.as_ref().unwrap();
            let last = d.last_draw.as_ref().unwrap();
            assert!(last.interface_hd && !last.art_hd, "{last:?}");
            let text = g.modern_hd_text.as_ref().unwrap();
            assert!(!text.runs.is_empty() && !text.panels.is_empty(), "{} {} {frame}", c.mode, c.kind);
            let (p, _) = d.compose(frame, true);
            if p.choice {
                assert_eq!(text.choices.len(), 2, "選項按鈕");
                for choice in &text.choices {
                    assert!(choice.owner.is_some() && choice.locale == "zh-Hant");
                }
            }
            job_mut(&mut g, c.owner).drawn = false;
        }
        g.modern_hd_text = None;
        clear_jobs(&mut g);
    }
}

/// `ModernHDConfirmation::placements`（Go `modernHDConfirmation.placements`）的相位與間距。
#[test]
fn button_placements_follow_the_opening_and_closing_spread() {
    let Some(mut g) = transition_game(None) else { return };
    set_church_dialogue_state(&mut g, "class_confirm");
    let buttons = g.prepare_modern_hd_facility_dialogue().unwrap().unwrap().buttons.clone().expect("按鈕");
    // 開框：第 6 格起出現，間距 (index - 5) * 4。
    assert!(buttons.placements(FULL_REWARD_OPENING, 5, 0, 0).unwrap().is_empty());
    for index in 6..=9 {
        let p = buttons.placements(FULL_REWARD_OPENING, index, 0, 0).unwrap();
        let spread = (index - 5) * 4;
        assert_eq!(
            (p[0].rect.min.x, p[1].rect.min.x, p[0].rect.min.y, p[0].source_index),
            (248 - spread, 248 + spread, 168, 16)
        );
        assert_eq!(p[1].source_index, 17);
    }
    assert!(buttons.placements(FULL_REWARD_OPENING, 10, 0, 0).is_err());
    for index in 0..4 {
        let p = buttons.placements(FULL_REWARD_CHOICE_CLOSING, index, 0, 0).unwrap();
        assert_eq!((p[0].rect.min.x, p[1].rect.min.x), (248 - (12 - index * 4), 248 + (12 - index * 4)));
    }
    assert!(buttons.placements(FULL_REWARD_CHOICE_CLOSING, 4, 0, 0).is_err());
    // 選擇相位：被選的一顆下移 `pulse`。
    let p = buttons.placements(FULL_REWARD_CHOICE, 0, 1, 1).unwrap();
    assert_eq!((p[0].source_index, p[1].source_index, p[0].pulse, p[1].pulse), (48, 52, 0, 1));
    assert!(buttons.placements(FULL_REWARD_CHOICE, 0, 2, 0).is_err());
    assert!(buttons.placements(FULL_REWARD_BLANK_CLOSING, 0, 0, 0).unwrap().is_empty());
}

// ---- #330 第六片：確認按鈕（`appendModernHDConfirmation`、`drawModernHDConfirmation`） ----

fn confirmation_buttons(g: &mut Game) -> Arc<ModernHDConfirmation> {
    set_church_dialogue_state(g, "class_confirm");
    g.prepare_modern_hd_facility_dialogue().unwrap().unwrap().buttons.clone().expect("按鈕")
}

/// `appendModernHDConfirmation`：沒有 HD 文字層什麼都不做；沒有凍結來源、不支援的語系失敗；成功時每個位置記下擁有者與語系
/// （空語系用 `zh-Hant`）。
#[test]
fn append_confirmation_records_owner_and_locale_and_fails_closed() {
    let Some(mut g) = transition_game(None) else { return };
    let buttons = confirmation_buttons(&mut g);
    // 沒有 HD 文字層。
    g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 0, 0).unwrap();
    assert!(g.modern_hd_text.is_none());
    enable_hd_text(&mut g);
    assert!(g.append_modern_hd_confirmation(None, FULL_REWARD_CHOICE, 0, 0, 0).is_err(), "沒有凍結來源");
    assert!(g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 2, 0).is_err(), "選項超出");
    g.locale_id = "xx".into();
    assert!(g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 0, 0).is_err(), "不支援的語系");
    assert!(g.modern_hd_text.as_ref().unwrap().choices.is_empty(), "失敗不留部分按鈕");
    for (locale, want) in [("", "zh-Hant"), ("ja", "ja")] {
        g.locale_id = locale.into();
        g.modern_hd_text.as_mut().unwrap().choices.clear();
        g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 1, 1).unwrap();
        let choices = &g.modern_hd_text.as_ref().unwrap().choices;
        assert_eq!(choices.len(), 2);
        assert!(choices.iter().all(|c| c.locale == want && Arc::ptr_eq(c.owner.as_ref().unwrap(), &buttons)));
        assert_eq!((choices[0].pulse, choices[1].pulse), (0, 1));
    }
    // 沒有按鈕的階段：不新增。
    g.modern_hd_text.as_mut().unwrap().choices.clear();
    g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_OPENING, 3, 0, 0).unwrap();
    assert!(g.modern_hd_text.as_ref().unwrap().choices.is_empty());
}

/// `drawModernHDConfirmation` 的圖層：按鈕以目標字級畫出（144 寬、格高乘 6），`rect.Min × 6` 起、除以 3 的邏輯矩形；
/// 貼圖依（原生配色、語系、選項、位移、字級倍率、標籤）快取；`clip` 取與 `clip×6` 的交集。
#[test]
fn confirmation_layers_render_cached_buttons_at_the_native_positions() {
    let Some(mut g) = transition_game(None) else { return };
    let buttons = confirmation_buttons(&mut g);
    enable_hd_text(&mut g);
    g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 1, 1).unwrap();
    let mut layers = Vec::new();
    g.append_modern_hd_confirmation_layers(&mut layers, 0.75);
    assert_eq!(layers.len(), 2);
    for (layer, choice) in layers.iter().zip(&g.modern_hd_text.as_ref().unwrap().choices) {
        assert_eq!((layer.image.width, layer.image.height), (144, choice.cell.unwrap().height * 6));
        let (x, y) = (choice.rect.min.x * 2, choice.rect.min.y * 2);
        assert_eq!(layer.rect, rect(x, y, x + 48, y + choice.cell.unwrap().height * 2));
        assert_eq!((layer.source, layer.band, layer.brightness), (None, WindowLayerBand::BelowPortrait, 0.75));
    }
    // 外框色（`ink`）填滿邊緣、標籤畫在中間：不是純色。
    let first = layers[0].image.read_pixels();
    assert_eq!(first[..4], [buttons.cells[&48].ink.r, buttons.cells[&48].ink.g, buttons.cells[&48].ink.b, 255]);
    assert!(first.as_chunks::<4>().0.iter().any(|p| p[..3] != first[..3]), "標籤沒有畫出來");
    // 同一個按鈕取同一張貼圖；被選的一顆位移不同，貼圖也不同。
    let mut again = Vec::new();
    g.append_modern_hd_confirmation_layers(&mut again, 1.0);
    assert!(Arc::ptr_eq(&again[0].image, &layers[0].image) && Arc::ptr_eq(&again[1].image, &layers[1].image));
    g.modern_hd_text.as_mut().unwrap().choices.clear();
    g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 1, 0).unwrap();
    let mut moved = Vec::new();
    g.append_modern_hd_confirmation_layers(&mut moved, 1.0);
    assert!(Arc::ptr_eq(&moved[0].image, &layers[0].image), "未被選的按鈕沒變");
    assert!(!Arc::ptr_eq(&moved[1].image, &layers[1].image), "不同位移的按鈕要重畫");
    // 字級倍率改變：重畫。
    let owner = g.modern_hd_text.as_ref().unwrap().choices[0].owner.clone().unwrap();
    let mut scaled = (*owner).clone();
    scaled.fonts.get_mut("zh-Hant").unwrap().user_scale = 1.5;
    g.modern_hd_text.as_mut().unwrap().choices[0].owner = Some(Arc::new(scaled));
    let mut rescaled = Vec::new();
    g.append_modern_hd_confirmation_layers(&mut rescaled, 1.0);
    assert!(!Arc::ptr_eq(&rescaled[0].image, &moved[0].image), "字級倍率改了卻沿用舊貼圖");
    // clip：與 `clip×6` 的交集，圖內取同一個子範圍；完全裁掉的不出圖層。
    g.modern_hd_text.as_mut().unwrap().choices.clear();
    g.append_modern_hd_confirmation(Some(&buttons), FULL_REWARD_CHOICE, 0, 0, 0).unwrap();
    let choices = &mut g.modern_hd_text.as_mut().unwrap().choices;
    let left = choices[0].rect;
    choices[0].clip = rect(left.min.x + 4, left.min.y, left.max.x, left.min.y + 5);
    choices[1].clip = rect(0, 0, 10, 10);
    let mut clipped = Vec::new();
    g.append_modern_hd_confirmation_layers(&mut clipped, 1.0);
    assert_eq!(clipped.len(), 1);
    assert_eq!(clipped[0].source, Some(rect(24, 0, 144, 30)));
    assert_eq!(clipped[0].rect, rect((left.min.x + 4) * 2, left.min.y * 2, left.max.x * 2, (left.min.y + 5) * 2));
}

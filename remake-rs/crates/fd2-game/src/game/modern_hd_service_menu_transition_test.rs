//! 對應 Go `modern_hd_service_menu_transition_test.go` 的 CPU 部分（`TestModernHDServiceMenuSourceAndFallback`）。
//!
//! 未移植：`*GPU*`、`*Prototype*`。HD 圖示（`uiServiceIcons`）的主題載入器未移植（見 `modern_hd_service_icons.rs`），
//! 圖示的來源核對與遮罩推導用合成的 40 張圖示驗證（`minimalServiceIconSet` 的對應）。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

/// 開一個服務選單工作；教會在 `native_church_ui_job`，商店在 `native_shop_ui_job`。
fn menu_job(g: &mut Game, owner: &str, variant: i64, closing: bool) {
    (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
    if owner == "shop" {
        set_state(g, "shop", "menu", variant, 0);
        let ok =
            if closing { g.begin_native_shop_service_closing(None) } else { g.begin_native_shop_service_opening() };
        assert!(ok, "native menu begin {owner} {variant} {closing}");
    } else {
        set_state(g, "church", "menu", 0, 0);
        let ok = if closing { g.begin_native_church_menu_closing(None) } else { g.begin_native_church_menu_opening() };
        assert!(ok, "native menu begin {owner} {closing}");
    }
}

fn menu_of<'a>(g: &'a Game, owner: &str) -> Option<&'a NativeServiceMenuPresentation> {
    if owner == "shop" {
        g.native_shop_ui_job.as_ref()?.service_menu.as_deref()
    } else {
        g.native_church_ui_job.as_ref()?.service_menu.as_deref()
    }
}

fn menu_frame(g: &Game, owner: &str) -> (Vec<Vec<u8>>, Vec<u8>, i64) {
    if owner == "shop" {
        let job = g.native_shop_ui_job.as_ref().unwrap();
        (job.frames.clone(), job.restore.clone(), job.frame)
    } else {
        let job = g.native_church_ui_job.as_ref().unwrap();
        (job.frames.clone(), job.restore.clone(), job.frame)
    }
}

fn set_menu_frame(g: &mut Game, owner: &str, frame: i64) {
    if owner == "shop" {
        g.native_shop_ui_job.as_mut().unwrap().frame = frame;
    } else {
        g.native_church_ui_job.as_mut().unwrap().frame = frame;
    }
}

fn draw_menu(g: &mut Game, owner: &str, screen: &mut Picture) -> bool {
    if owner == "shop" { g.draw_native_shop_ui_job(screen) } else { g.draw_native_church_ui_job(screen) }
}

/// 只呼叫 HD 服務選單繪製（失敗時 `draw_native_*_ui_job` 會退回原生畫格，所以另外測它）。
fn draw_hd_menu(g: &mut Game, owner: &str, screen: &mut Picture) -> bool {
    if owner == "shop" {
        g.draw_modern_hd_shop_service_menu(screen)
    } else {
        g.draw_modern_hd_church_service_menu(screen)
    }
}

fn menu_cases() -> Vec<(&'static str, i64)> {
    vec![("shop", 1), ("shop", 3), ("shop", 5), ("church", 0)]
}

/// 合成的 40 張服務圖示：目前資源的四個選項用真正的原生圖格描述，其餘是填充。
fn service_icon_set(g: &Game, owner: &str, resource: i64) -> BTreeMap<[i64; 2], Arc<ModernHDServiceIcon>> {
    let d = menu_of(g, owner).unwrap();
    let mut icons = BTreeMap::new();
    for r in [12, 13, 14, 29, 63] {
        for index in 3..=10i64 {
            let option = ((index - 3) / 2) as usize;
            let native = if r == resource && index % 2 == 1 {
                modern_ui_raw_description(index, &d.cells[option])
            } else {
                ModernLMIHDDescriptor { index, width: 24, height: 20, pixels_sha256: format!("filler{r}{index}") }
            };
            let picture = flat_picture(144, 120, [r as u8, index as u8, 99]);
            icons.insert(
                [r, index],
                Arc::new(ModernHDServiceIcon { native, digest: sha256_bytes(picture.read_pixels()), picture }),
            );
        }
    }
    assert_eq!(icons.len(), 40);
    icons
}

/// Go `TestModernHDServiceMenuSourceAndFallback`：原生畫格、原版的繪製、各種失效條件。
#[test]
fn bind_matches_native_frames_and_draw_rejects_invalid_state() {
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    art_only(&mut g);
    let (mut cases, mut frames, mut restores, mut guards) = (0, 0, 0, 0);
    for (owner, variant) in menu_cases() {
        for closing in [false, true] {
            g.modern_story_portraits = None;
            menu_job(&mut g, owner, variant, closing);
            let d = menu_of(&g, owner).unwrap_or_else(|| panic!("menu did not bind {owner} {variant} {closing}"));
            let (actual, restore, _) = menu_frame(&g, owner);
            for (i, frame) in actual.iter().enumerate() {
                let (p, ok) = d.compose(i as i64, false);
                assert!(ok && p.pixels == *frame, "native menu cache changed");
                let (p, ok) = d.compose(i as i64, true);
                assert!(ok && !p.runs.is_empty() && p.panels.len() == 1, "HD menu source absent");
                frames += 1;
            }
            let (p, ok) = d.compose(4, false);
            if closing {
                assert!(ok && p.pixels == restore, "source restore changed");
                restores += 1;
            } else {
                assert!(!ok, "invented restore");
            }
            // 原版：沒有 HD 美術也沒有 HD 文字，不畫、不留紀錄。
            let mut screen = Picture::new_image(640, 400);
            let result = if owner == "shop" {
                g.draw_modern_hd_shop_service_menu(&mut screen)
            } else {
                g.draw_modern_hd_church_service_menu(&mut screen)
            };
            assert!(!result && menu_of(&g, owner).unwrap().last_draw.is_none(), "original kept HD Draw");
            // 失效條件。
            g.modern_story_portraits = Some(transition_set());
            let faults = [
                "mode",
                "owner",
                "job",
                "foreign-job",
                "locale",
                "font",
                "palette",
                "raw",
                "restore",
                "help",
                "transient",
                "black",
                "white",
                "chrome",
            ];
            for fault in faults {
                if fault == "restore" && !closing {
                    continue;
                }
                let (font, locale, palette) =
                    (g.font.clone(), g.locale_id.clone(), g.native_class_ui.as_ref().unwrap().palette.clone());
                let modes = (g.native_shop_mode.clone(), g.church_mode.clone());
                let mut saved_camp = None;
                let mut saved_menu = None;
                match fault {
                    "mode" => {
                        g.native_shop_mode = "unbound".into();
                        g.church_mode = "unbound".into();
                    }
                    "owner" => saved_camp = g.camp.replace(owner_runner("hotel", 0)),
                    // 同一個描述掛在另一個擁有者的工作上：欄位對不上。
                    "job" => {
                        if owner == "shop" {
                            g.native_church_ui_job = Some(NativeChurchUIJob::default());
                        } else {
                            g.native_shop_ui_job = Some(NativeClassUIJob::default());
                        }
                    }
                    "foreign-job" => g.native_class_ui_job = Some(NativeClassUIJob::default()),
                    "locale" => g.locale_id = "unbound".into(),
                    "font" => g.font = None,
                    "palette" => g.native_class_ui.as_mut().unwrap().palette[73] = ColorRgba::default(),
                    "raw" => {
                        if owner == "shop" {
                            g.native_shop_ui_job.as_mut().unwrap().frames[0][0] ^= 1
                        } else {
                            g.native_church_ui_job.as_mut().unwrap().frames[0][0] ^= 1
                        }
                    }
                    "restore" => {
                        if owner == "shop" {
                            let job = g.native_shop_ui_job.as_mut().unwrap();
                            (job.restore[0], job.frame) = (job.restore[0] ^ 1, 4);
                        } else {
                            let job = g.native_church_ui_job.as_mut().unwrap();
                            (job.restore[0], job.frame) = (job.restore[0] ^ 1, 4);
                        }
                    }
                    "chrome" => {
                        let job_menu = if owner == "shop" {
                            g.native_shop_ui_job.as_mut().unwrap().service_menu.as_mut()
                        } else {
                            g.native_church_ui_job.as_mut().unwrap().service_menu.as_mut()
                        };
                        saved_menu = job_menu.map(|d| d.chrome.take());
                    }
                    _ => {}
                }
                g.help_visible = fault == "help";
                g.transient_ui = fault == "transient";
                g.native_full_dac_black = fault == "black";
                g.native_full_dac_white = fault == "white";
                // 失效時描述的紀錄被清掉。
                if let Some(m) = if owner == "shop" {
                    g.native_shop_ui_job.as_mut().and_then(|j| j.service_menu.as_mut())
                } else {
                    g.native_church_ui_job.as_mut().and_then(|j| j.service_menu.as_mut())
                } {
                    m.last_draw = Some(ModernChurchConfirmationDraw { frame: 99, ..Default::default() });
                }
                let result = if owner == "shop" {
                    g.draw_modern_hd_shop_service_menu(&mut screen)
                } else {
                    g.draw_modern_hd_church_service_menu(&mut screen)
                };
                assert!(!result, "invalid source retained HD Draw {owner} {fault}");
                assert!(menu_of(&g, owner).unwrap().last_draw.is_none(), "{owner} {fault}");
                // 還原。
                if fault == "raw" {
                    if owner == "shop" {
                        g.native_shop_ui_job.as_mut().unwrap().frames[0][0] ^= 1
                    } else {
                        g.native_church_ui_job.as_mut().unwrap().frames[0][0] ^= 1
                    }
                }
                if fault == "restore" {
                    if owner == "shop" {
                        let job = g.native_shop_ui_job.as_mut().unwrap();
                        (job.restore[0], job.frame) = (job.restore[0] ^ 1, 0);
                    } else {
                        let job = g.native_church_ui_job.as_mut().unwrap();
                        (job.restore[0], job.frame) = (job.restore[0] ^ 1, 0);
                    }
                }
                if let Some(chrome) = saved_menu {
                    let m = if owner == "shop" {
                        g.native_shop_ui_job.as_mut().unwrap().service_menu.as_mut()
                    } else {
                        g.native_church_ui_job.as_mut().unwrap().service_menu.as_mut()
                    };
                    m.unwrap().chrome = chrome;
                }
                g.font = font;
                g.locale_id = locale;
                g.native_class_ui.as_mut().unwrap().palette = palette;
                (g.native_shop_mode, g.church_mode) = modes;
                if saved_camp.is_some() {
                    g.camp = saved_camp;
                }
                g.native_class_ui_job = None;
                if owner == "shop" {
                    g.native_church_ui_job = None;
                } else {
                    g.native_shop_ui_job = None;
                }
                (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                    (false, false, false, false);
                guards += 1;
            }
            cases += 1;
        }
    }
    assert!(
        cases == 8 && frames == 8 * 4 / 2 * 2 && restores == 4 && guards > 100,
        "cases={cases} frames={frames} restores={restores} guards={guards}"
    );
}

/// 忠實模式：描述存在，繪製不作用；與沒有字型的孿生遊戲逐格相同。
#[test]
fn faithful_mode_matches_an_unbound_twin() {
    let Some(mut bound) = transition_game(None) else { return };
    let Some(mut twin) = transition_game(None) else { return };
    twin.font = None;
    for (owner, variant) in menu_cases() {
        for closing in [false, true] {
            menu_job(&mut bound, owner, variant, closing);
            menu_job(&mut twin, owner, variant, closing);
            assert!(menu_of(&bound, owner).is_some() && menu_of(&twin, owner).is_none());
            let total = 4 + i64::from(closing);
            for frame in 0..total {
                set_menu_frame(&mut bound, owner, frame);
                set_menu_frame(&mut twin, owner, frame);
                let (mut a, mut b) = (Picture::new_image(640, 400), Picture::new_image(640, 400));
                assert!(draw_menu(&mut bound, owner, &mut a) && draw_menu(&mut twin, owner, &mut b));
                assert_eq!(a, b, "{owner} {variant} 第 {frame} 格與沒有綁定的畫面不同");
                assert!(bound.modern_hd_scene.is_none() && bound.window_layers().is_empty());
                assert!(menu_of(&bound, owner).unwrap().last_draw.is_none());
            }
        }
    }
}

/// F2：選單轉場每一格用 HD 場景；四個選項的原生格在遮罩內，位置依 `offset / divisor`。
#[test]
fn f2_draws_the_hd_scene_with_the_four_option_cells() {
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    art_only(&mut g);
    for (owner, variant) in menu_cases() {
        for closing in [false, true] {
            menu_job(&mut g, owner, variant, closing);
            let total = 4 + i64::from(closing);
            for frame in 0..total {
                set_menu_frame(&mut g, owner, frame);
                let mut screen = Picture::new_image(640, 400);
                assert!(draw_menu(&mut g, owner, &mut screen), "{owner} {variant} {closing} {frame}");
                let d = menu_of(&g, owner).unwrap();
                let last = d.last_draw.as_ref().expect("紀錄");
                assert!(last.art_hd && !last.interface_hd && last.frame == frame);
                assert_eq!(last.phase, if frame == 4 { "restore" } else { "menu" });
                let overlay = g.modern_hd_scene.as_ref().expect("沒有 HD 場景");
                assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), g.modern_facility(d.resource).unwrap()));
                let (p, ok) = d.compose(frame, false);
                assert!(ok);
                let palette = &g.native_class_ui.as_ref().unwrap().palette;
                for y in 0..200i64 {
                    for x in 0..320i64 {
                        let px = screen_px(&screen, x * 2, y * 2);
                        assert_eq!(
                            px[3] == 255,
                            p.mask[(y * 320 + x) as usize] == 255,
                            "{owner} {frame} 遮罩不符 ({x},{y})"
                        );
                        if px[3] == 255 {
                            let c = palette[usize::from(p.pixels[(y * 320 + x) as usize])];
                            assert_eq!(px, [c.r, c.g, c.b, 255]);
                        }
                    }
                }
                if frame < 4 {
                    let divisor = if closing { frame + 1 } else { 4 - frame };
                    for (option, offset) in [-39i64, -13, 13, 39].into_iter().enumerate() {
                        let cell = &d.cells[option];
                        let x0 = 240 + offset / divisor;
                        let solid = (0..20 * 24).find(|&i| cell.pixels[i] != 0).expect("實心像素");
                        let (cx, cy) = (x0 + solid as i64 % 24, 169 + solid as i64 / 24);
                        assert_eq!(p.mask[(cy * 320 + cx) as usize], 255, "選項 {option} 的格不在遮罩內");
                    }
                }
                if owner == "shop" {
                    g.native_shop_ui_job.as_mut().unwrap().drawn = false;
                } else {
                    g.native_church_ui_job.as_mut().unwrap().drawn = false;
                }
            }
        }
    }
}

/// HD 文字層：有 40 張圖示時畫出四個選項圖示，透明度取自原生索引 0 的寫入（不看圖色）；沒有圖示時（Rust 的主題載入器
/// 未移植）退回原生畫格；清冊宣告了圖示卻沒載入時失敗即關閉。
#[test]
fn hd_text_layer_draws_masked_service_icons_or_falls_back() {
    let Some(mut g) = transition_game(None) else { return };
    for (owner, variant) in menu_cases() {
        for closing in [false, true] {
            menu_job(&mut g, owner, variant, closing);
            enable_hd_text(&mut g);
            let resource = menu_of(&g, owner).unwrap().resource;
            let mut screen = Picture::new_image(640, 400);
            // 沒有主題：不畫。
            assert!(!draw_hd_menu(&mut g, owner, &mut screen), "沒有主題也畫了 HD");
            // 退回原生畫格，工作照常推進。
            assert!(draw_menu(&mut g, owner, &mut screen));
            // 有 40 張圖示的主題。
            let mut set = transition_set();
            set.ui_service_icons = service_icon_set(&g, owner, resource);
            g.modern_story_portraits = Some(set);
            g.interface_mode = PLAYER_INTERFACE_HD.into();
            for frame in 0..4 + i64::from(closing) {
                set_menu_frame(&mut g, owner, frame);
                g.modern_hd_text.as_mut().unwrap().service_icons.clear();
                assert!(draw_hd_menu(&mut g, owner, &mut screen), "{owner} {variant} {closing} {frame}");
                let text = g.modern_hd_text.as_ref().unwrap();
                if frame == 4 {
                    assert!(text.service_icons.is_empty());
                    continue;
                }
                assert_eq!(text.service_icons.len(), 4, "HD menu normal sources absent");
                let d = menu_of(&g, owner).unwrap();
                for (option, placement) in text.service_icons.iter().enumerate() {
                    let c = &d.cells[option];
                    let picture = &placement.icon.picture;
                    for y in 0..120 {
                        for x in 0..144 {
                            let alpha = if c.pixels[(y / 6) * 24 + x / 6] == 0 { 0 } else { 255 };
                            assert_eq!(
                                picture.pix[(y * 144 + x) * 4 + 3],
                                alpha,
                                "HD mask differs from native index zero"
                            );
                        }
                    }
                }
                let last = d.last_draw.as_ref().unwrap();
                assert!(last.interface_hd && last.frame == frame);
                set_menu_frame(&mut g, owner, frame);
            }
            // 圖示的像素被改過：不畫（Go 的 `icon-pixels`）。
            let key = [resource, 3];
            let bad = {
                let icon = g.modern_story_portraits.as_ref().unwrap().ui_service_icons[&key].clone();
                let mut picture = (*icon.picture).clone();
                picture.pix[0] ^= 1;
                Arc::new(ModernHDServiceIcon {
                    native: icon.native.clone(),
                    picture: Arc::new(picture),
                    digest: icon.digest,
                })
            };
            g.modern_story_portraits.as_mut().unwrap().ui_service_icons.insert(key, bad);
            set_menu_frame(&mut g, owner, 0);
            assert!(!draw_hd_menu(&mut g, owner, &mut screen), "tampered icon admitted");
            // 少一張：不畫。
            g.modern_story_portraits.as_mut().unwrap().ui_service_icons.remove(&key);
            assert!(!draw_hd_menu(&mut g, owner, &mut screen), "incomplete icon set admitted");
            g.modern_story_portraits = None;
            g.modern_hd_text = None;
        }
    }
}

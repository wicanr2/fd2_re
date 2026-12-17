//! Go `modern_hd_battle_scroll_test.go`（`ScrollSurfaceKeepsOpaqueZeroAndTransparentMask`、
//! `ScrollMetadataRejectsBeforePartialSources`、合成的寬幅目標與遮罩回放，以及原版分離包的場景固定：出發、捲動與本體
//! 的來源逐格重組出原生畫格）。GPU 與規劃的部分（`modernHDBattlePlan`）屬第二片。
//!
//! 捲動來源在原版模式也執行（`prepareNativePhysicalDeparture`、`attachNativePhysicalBody`）：它是演出的失敗即關閉
//! 檢查。原版分離包的測試在沒有包時略過。

use super::native_physical_scene::native_physical_scene_test::{physical_scene_test_game, require_physical_scene_pack};
use super::*;

/// `fdother::Frame` 有私有欄位，不能用結構更新語法；先 `default()` 再一次寫入欄位（同 `native_physical_scene_test.rs`）。
macro_rules! build {
    ($t:ty { $($f:ident : $v:expr),* $(,)? }) => {{
        let mut x = <$t>::default();
        ($(x.$f,)*) = ($($v,)*);
        x
    }};
}

fn background_layers(holes: bool) -> [fdother::Frame; 3] {
    std::array::from_fn(|i| {
        let mut indexed = vec![0u8; 32000];
        let mut mask = vec![0u8; 32000];
        if holes {
            for (j, (value, visible)) in indexed.iter_mut().zip(mask.iter_mut()).enumerate() {
                *value = (20 + i * 10) as u8;
                if (j + i) % 4 != 0 {
                    *visible = 255;
                }
            }
        }
        build!(fdother::Frame { width: 320, height: 100, indexed: indexed, mask: mask })
    })
}

/// Go `surfaceIndexedReference`：按來源的組成順序（底圖、底層場景、疊層）在 320×200 索引畫面上重做原生寫入。
fn surface_indexed_reference(s: &ModernHDBattleSources) -> Vec<u8> {
    let mut pixels = s.base.clone();
    for l in s.base_scenery.iter().chain(&s.layers) {
        let f = &l.frame;
        for y in 0..f.height {
            for x in 0..f.width {
                let (dx, dy) = (f.x + l.dx + x, f.y + l.dy + y);
                if !(0..320).contains(&dx) || !(0..200).contains(&dy) || f.mask[(y * f.width + x) as usize] == 0 {
                    continue;
                }
                if let Some(clip) = l.clip
                    && !(clip.min.x <= dx && dx < clip.max.x && clip.min.y <= dy && dy < clip.max.y)
                {
                    continue;
                }
                let mut v = f.pixels[(y * f.width + x) as usize];
                if l.fill == 33 {
                    v = 33;
                }
                pixels[(dy * 320 + dx) as usize] = v;
            }
        }
    }
    pixels
}

fn present(viewport_x: i64, layers: &[i64]) -> battlepresent::NativeCommand24BackgroundPresent {
    battlepresent::NativeCommand24BackgroundPresent {
        pixels: vec![0; 64000],
        incoming: false,
        content_x: 0,
        bgx: 320,
        viewport_x,
        bg_layers: layers.to_vec(),
    }
}

#[test]
fn scroll_surface_keeps_opaque_zero_and_transparent_mask() {
    for input in [
        build!(fdother::Frame { width: 2, height: 1, indexed: vec![0, 99], mask: vec![255, 0] }),
        // literal 0 then skip 1
        build!(fdother::Frame { width: 2, height: 1, pixels: vec![2, 0, 1, 0, 0, 0, 192] }),
    ] {
        let f = modern_hd_battle_surface_frame(&input).unwrap();
        assert!(f.mask == [255, 0] && f.pixels[0] == 0, "surface mask: {f:?}");
    }
    for bad in [
        build!(fdother::Frame { width: 0, height: 1 }),
        build!(fdother::Frame { width: 321, height: 1 }),
        build!(fdother::Frame { width: 1, height: 201 }),
    ] {
        assert!(modern_hd_battle_surface_frame(&bad).is_err());
    }
}

#[test]
fn scroll_metadata_rejects_before_partial_sources() {
    let layers = background_layers(false);
    let source = ModernHDBattleSources { base: vec![0; 64000], ..Default::default() };
    let idle = figani::Frame::default();
    let presents = [present(32, &[1]), present(64, &[9])];
    assert!(
        modern_hd_battle_scroll_sources(&presents, &source, &vec![0; 64000], &idle, 0, &layers).is_err(),
        "invalid later metadata published partial sources"
    );
    // 單看有效的那一格是通過的。
    let ok = modern_hd_battle_scroll_sources(&presents[..1], &source, &vec![0; 64000], &idle, 0, &layers).unwrap();
    assert_eq!(ok.len(), 1);
    for (what, bad) in [
        ("pixels", battlepresent::NativeCommand24BackgroundPresent { pixels: vec![0; 63999], ..present(0, &[0]) }),
        ("content", battlepresent::NativeCommand24BackgroundPresent { content_x: 100, ..present(0, &[0]) }),
        ("bgx", battlepresent::NativeCommand24BackgroundPresent { bgx: 0, ..present(0, &[0]) }),
        ("viewport low", present(-1, &[0])),
        ("viewport high", present(321, &[0])),
        ("no layers", present(0, &[])),
        ("too many layers", present(0, &[0; 11])),
        ("negative layer", present(0, &[-1])),
    ] {
        assert!(
            modern_hd_battle_scroll_sources(&[bad], &source, &vec![0; 64000], &idle, 0, &layers).is_err(),
            "{what}: scroll metadata accepted"
        );
    }
    for (what, source, target) in [
        ("source base", ModernHDBattleSources { base: vec![0; 63999], ..Default::default() }, vec![0; 64000]),
        ("target base", source.clone(), vec![0; 63999]),
    ] {
        assert!(
            modern_hd_battle_scroll_sources(&presents[..1], &source, &target, &idle, 0, &layers).is_err(),
            "{what}: unavailable base accepted"
        );
    }
    assert!(modern_hd_battle_scroll_sources(&[], &source, &vec![0; 64000], &idle, 0, &layers).is_err());
    let mut wrong_geometry = background_layers(false);
    wrong_geometry[1].height = 101;
    assert!(
        modern_hd_battle_scroll_sources(&presents[..1], &source, &vec![0; 64000], &idle, 0, &wrong_geometry).is_err()
    );
    wrong_geometry = background_layers(false);
    wrong_geometry[2].mask.clear();
    assert!(
        modern_hd_battle_scroll_sources(&presents[..1], &source, &vec![0; 64000], &idle, 0, &wrong_geometry).is_err()
    );
}

/// Wide synthetic target crosses a work half and wraps a linear base; BG transparent holes must retain the entire
/// earlier write history. 每一格的來源重組出的索引畫面都等於原生捲動畫格。
#[test]
fn scroll_sources_rebuild_every_native_frame_including_wrap_and_mask_history() {
    let layers = background_layers(true);
    let (base, target_base) = (vec![70u8; 64000], vec![80u8; 64000]);
    let f = figani::Frame {
        x: 300,
        y: 154,
        width: 40,
        height: 3,
        pixels: vec![99; 120],
        mask: vec![255; 120],
        ..Default::default()
    };
    let mut source_raw = base.clone();
    f.blit_translated(&mut source_raw, 320, 0, 0, None).unwrap();
    let source = ModernHDBattleSources {
        base: base.clone(),
        layers: vec![ModernHDBattleSource { frame: f, resource: -1, fill: -1, ..Default::default() }],
        ..Default::default()
    };
    let idle = figani::Frame {
        x: 300,
        y: 60,
        width: 80,
        height: 3,
        pixels: vec![0; 240],
        mask: vec![255; 240],
        ..Default::default()
    };
    let mut wrapped_total = 0;
    for right in [false, true] {
        let input = battlepresent::NativeCommand24BackgroundInputs {
            layers: layers.clone(),
            source: &source_raw,
            target: &target_base,
            target_idle: idle.clone(),
        };
        let presents = native_physical_background_presents(&input, right).unwrap();
        let bound = modern_hd_battle_scroll_sources(&presents, &source, &target_base, &idle, -1, &layers).unwrap();
        assert_eq!(bound.len(), presents.len());
        let (mut incoming, mut outgoing, mut wrapped) = (0, 0, 0);
        for (i, (present, sources)) in presents.iter().zip(&bound).enumerate() {
            assert_eq!(surface_indexed_reference(sources), present.pixels, "right={right} present {i}");
            if present.incoming {
                incoming += 1;
            } else {
                outgoing += 1;
            }
            wrapped += sources
                .layers
                .iter()
                .filter(|l| l.dy == 1 && l.dx == present.content_x - present.viewport_x - 640)
                .count();
            // 平移過的來源層（捲出時的攻方畫格）有裁切，且裁切已平移到工作緩衝座標；待機層不裁切（Go 同）。
            let shift = present.content_x - present.viewport_x;
            for layer in sources.layers.iter().filter(|l| l.archive.is_empty()) {
                if present.incoming {
                    assert!(layer.clip.is_none(), "idle layer is blitted into the whole work, not clipped");
                } else {
                    let clip = layer.clip.expect("shifted layer without clip");
                    assert_eq!((clip.min.x, clip.min.y, clip.max.x, clip.max.y), (shift, 0, 320 + shift, 200));
                    assert_eq!(layer.dx, shift);
                }
            }
            // 最後的遮罩回放：每個 BG 層一層，依寫入歷史的順序，位移是 BG 在視窗內的位置。
            let replay: Vec<_> = sources.layers.iter().filter(|l| l.archive == "BG.DAT").collect();
            assert_eq!(replay.len(), present.bg_layers.len());
            for (layer, &index) in replay.iter().zip(&present.bg_layers) {
                assert_eq!((layer.resource, layer.dx, layer.fill), (index, present.bgx - present.viewport_x, -1));
                assert_eq!((layer.frame.x, layer.frame.y, layer.frame.width, layer.frame.height), (0, 50, 320, 100));
            }
        }
        assert!(incoming > 0 && outgoing > 0, "right={right}: both halves are exercised");
        wrapped_total += wrapped;
    }
    assert!(wrapped_total > 0, "the wide target never wrapped a linear base");
}

/// 輸入的來源與目標不被改動，傳入的陣列值參數也不被改（Go 的 `layers [3]fdother.Frame` 是值）。
#[test]
fn scroll_sources_do_not_mutate_their_inputs() {
    let layers = background_layers(true);
    let before = layers.clone();
    let source = ModernHDBattleSources {
        base: vec![1; 64000],
        base_scenery: vec![ModernHDBattleSource { resource: 3, fill: -1, ..Default::default() }],
        ..Default::default()
    };
    let target = ModernHDBattleSources { base: vec![2; 64000], ..Default::default() };
    let (source_before, target_before) = (source.clone(), target.clone());
    let idle = figani::Frame { width: 1, height: 1, pixels: vec![0], mask: vec![255], ..Default::default() };
    let mut p = present(40, &[0, 2]);
    p.pixels = vec![0; 64000];
    let out = modern_hd_battle_scroll_scenery_sources(&[p], &source, &target, &idle, 7, &layers).unwrap();
    assert!(
        layers.iter().zip(&before).all(|(a, b)| (a.x, a.y, &a.indexed, &a.mask) == (b.x, b.y, &b.indexed, &b.mask))
    );
    assert_eq!((source.base, source.layers.len(), source.base_scenery.len()), (source_before.base, 0, 1));
    assert_eq!(target.base, target_before.base);
    assert_eq!(out[0].base_scenery.len(), 0);
}

fn strike(damage: i64, crit: bool, status: bool, defender_hp: i64) -> battle::NativePhysicalStrike {
    let mut s = battle::NativePhysicalStrike::default();
    (s.roll.damage, s.roll.crit, s.roll.status, s.defender_hp) = (damage, crit, status, defender_hp);
    s
}

/// Go `modernScrollTargetSceneFixture`：原版弓手 25（FIGANI 8）對山賊 288／289（FIGANI 96），兩次射擊與一次反擊。
/// 只是圖形固定，不主張規則、一般玩家路徑或原版執行檔的結論。
fn scroll_scene_fixture(side: u8, theme: Option<ModernStoryPortraitSet>) -> Option<(Game, NativePhysicalScene)> {
    scroll_scene_fixture_with(side, theme, 55, 5)
}

/// 同 [`scroll_scene_fixture`]，攻方與守方的背景（地形控制位元組）由呼叫端指定（Go 的 `FD2_HD_SCROLL_SCENERY` 配對）。
fn scroll_scene_fixture_with(
    side: u8,
    theme: Option<ModernStoryPortraitSet>,
    actor_bg: u8,
    target_bg: u8,
) -> Option<(Game, NativePhysicalScene)> {
    if !require_physical_scene_pack() {
        return None;
    }
    let mut g = physical_scene_test_game()?;
    g.modern_story_portraits = theme;
    let m = g.m.as_mut().unwrap();
    m.native_terrain_control[2] = actor_bg;
    m.native_terrain_control.extend_from_slice(&[0, 0, target_bg, 0]);
    m.tiles[1] = 1; // two real BG55/5 inputs, not merely a header toggle.
    let st = g.st.as_mut().unwrap();
    (st.units[0].battle_fig, st.units[1].battle_fig) = (8, 96);
    st.units[0].native_record_byte6 = side;
    st.units[1].native_record_byte6 = if side != 0 { 0 } else { 2 };
    let mut scene = g.prepare_native_physical_scene(Some(0), 1).unwrap().unwrap();
    assert!(
        scene.selection.has_separate_backgrounds
            && scene.body_resources.as_ref().unwrap().attack.as_ref().unwrap().header_byte1 == 1,
        "fixture did not select original nonzero header"
    );
    let counter = figani::load_separated_resource(&separated_asset_path("animations"), 96 * 3 + 1).unwrap();
    let sounds = g.native_physical_sound_bank(&counter).unwrap();
    let r = scene.body_resources.as_mut().unwrap();
    r.counter = Some(counter);
    r.counter_sounds = Arc::new(sounds);
    let mut result = battle::NativePhysicalAttackResult::default();
    (result.attack_strikes, result.counter, result.counter_strikes) = (
        vec![strike(7, true, true, 73), strike(7, false, false, 66)],
        Some(battle::AttackResult::default()),
        vec![strike(9, false, false, 71)],
    );
    g.attach_native_physical_body(Some(&mut scene), &result).unwrap();
    Some((g, scene))
}

/// 原版模式（沒有主題）：出發、捲動與本體的 HD 來源都建立，並逐格重組出原生畫格；來源的捲動檢查通過。
#[test]
fn scroll_scene_sources_rebuild_the_native_frames_in_faithful_mode() {
    for side in [0u8, 2] {
        let Some((_g, scene)) = scroll_scene_fixture(side, None) else {
            return;
        };
        assert!(scene.lead_sources.len() == scene.lead_images.len() && !scene.lead_sources.is_empty());
        assert_eq!(scene.lead_sources.len(), scene.departure.len() + scene.transition.len());
        for (i, sources) in scene.lead_sources.iter().enumerate() {
            let native = if i < scene.departure.len() {
                &scene.departure[i]
            } else {
                &scene.transition[i - scene.departure.len()]
            };
            assert_eq!(&surface_indexed_reference(sources), native, "side {side} lead {i}");
        }
        // 出發階段：每格一個攻方 FIGANI 層與台座以外的 BG 底層；捲動階段：最後有 BG 遮罩回放。
        let departures = scene.lead_sources[..scene.departure.len()].iter();
        for (i, sources) in departures.enumerate() {
            assert!(sources.layers.len() == 1 && sources.layers[0].index == i as i64, "side {side} departure {i}");
            assert_eq!(sources.layers[0].resource, scene.actor_battle_fig * 3 + 1);
        }
        let mut phases = BTreeMap::<String, usize>::new();
        for (index, job) in scene.body.as_ref().unwrap().jobs.iter().enumerate() {
            let Some(sources) = job.hd_sources.as_ref() else {
                continue;
            };
            let native = if job.present.is_some() { job.indexed().unwrap() } else { job.pixels.clone() };
            assert_eq!(surface_indexed_reference(sources), native, "side {side} {} job {index}", job.hd_phase);
            *phases.entry(job.hd_phase.clone()).or_default() += 1;
        }
        for phase in ["departure", "scroll-out", "scroll-in", "body"] {
            assert!(phases.get(phase).copied().unwrap_or(0) > 0, "side {side}: missing {phase}: {phases:?}");
        }
        // 每個有畫面的工作都帶 HD 來源（只有 cue 的工作沒有）。
        for job in &scene.body.as_ref().unwrap().jobs {
            assert_eq!(job.hd_sources.is_some(), !job.pixels.is_empty() || job.present.is_some());
        }
    }
}

/// 每一對審查過的背景（Go `FD2_HD_SCROLL_SCENERY` 的六對與預設的 55:5）、兩個方向：原版模式的出發、捲動與本體來源逐格
/// 重組出原生畫格，沒有任何一對讓新的來源檢查失敗。
#[test]
fn scroll_scene_sources_rebuild_the_native_frames_for_every_reviewed_scenery_pair() {
    for (actor_bg, target_bg) in [(55, 5), (4, 5), (5, 6), (6, 4), (7, 10), (34, 36), (36, 37)] {
        for side in [0u8, 2] {
            let Some((_g, scene)) = scroll_scene_fixture_with(side, None, actor_bg, target_bg) else {
                return;
            };
            assert!(scene.lead_sources.len() == scene.lead_images.len() && !scene.lead_sources.is_empty());
            for (i, sources) in scene.lead_sources.iter().enumerate() {
                let native = if i < scene.departure.len() {
                    &scene.departure[i]
                } else {
                    &scene.transition[i - scene.departure.len()]
                };
                assert_eq!(&surface_indexed_reference(sources), native, "{actor_bg}:{target_bg} side {side} lead {i}");
            }
            for (index, job) in scene.body.as_ref().unwrap().jobs.iter().enumerate() {
                let Some(sources) = job.hd_sources.as_ref() else {
                    continue;
                };
                let native = if job.present.is_some() { job.indexed().unwrap() } else { job.pixels.clone() };
                assert_eq!(
                    surface_indexed_reference(sources),
                    native,
                    "{actor_bg}:{target_bg} side {side} {} job {index}",
                    job.hd_phase
                );
            }
        }
    }
}

/// 掃過全部 56 個原生背景：當攻方背景（守方固定 BG5）與當守方背景（攻方固定 BG55），兩個方向。新的場景來源檢查在原版模式
/// 不讓任何一個背景失敗：場景預備、出發與捲動來源、本體建立都成功。要原版分離包；224 個場景約 20 秒，所以不放進一般測試。
#[test]
#[ignore = "掃描 224 個場景約 20 秒，手動執行（見 PORTING.md #333 第一片）"]
fn scroll_scene_sweeps_every_native_background_in_faithful_mode() {
    let (mut prepared, mut separate, mut rejected) = (0, 0, Vec::new());
    for (swept, fixed) in [(0..56u8, true), (0..56u8, false)] {
        for bg in swept {
            for side in [0u8, 2] {
                let (Some(mut g), true) = (physical_scene_test_game(), require_physical_scene_pack()) else {
                    return;
                };
                let (actor_bg, target_bg) = if fixed { (bg, 5) } else { (55, bg) };
                let m = g.m.as_mut().unwrap();
                m.native_terrain_control[2] = actor_bg;
                m.native_terrain_control.extend_from_slice(&[0, 0, target_bg, 0]);
                m.tiles[1] = 1;
                let st = g.st.as_mut().unwrap();
                (st.units[0].battle_fig, st.units[1].battle_fig) = (8, 96);
                st.units[0].native_record_byte6 = side;
                st.units[1].native_record_byte6 = if side != 0 { 0 } else { 2 };
                match g.prepare_native_physical_scene(Some(0), 1) {
                    Ok(Some(mut scene)) => {
                        assert_eq!(scene.lead_sources.len(), scene.lead_images.len());
                        // 兩次射擊（沒有反擊）：出發、捲動與本體的來源也要建得起來。
                        let mut result = battle::NativePhysicalAttackResult::default();
                        (result.attack_strikes,) = (vec![strike(7, true, true, 73), strike(7, false, false, 66)],);
                        if let Err(err) = g.attach_native_physical_body(Some(&mut scene), &result) {
                            rejected.push((actor_bg, target_bg, side, err.to_string()));
                            continue;
                        }
                        separate += usize::from(scene.selection.has_separate_backgrounds);
                        prepared += 1;
                    }
                    Ok(None) => panic!("沒有原生場景"),
                    Err(err) => rejected.push((actor_bg, target_bg, side, err.to_string())),
                }
            }
        }
    }
    println!(
        "sweep: {prepared} 個場景預備與本體建立成功（其中 {separate} 個分離背景），{} 個被拒：{rejected:?}",
        rejected.len()
    );
    // 預備失敗必須來自原生選擇或素材（與這一片無關的原因），不是新的捲動來源檢查。
    assert!(
        rejected.iter().all(|(_, _, _, err)| !err.contains("modern HD") && !err.contains("scroll")),
        "{rejected:?}"
    );
}

/// 失敗即關閉：捲動背景層的幾何不是 320×100 時，出發捲動的準備回錯誤，不建立場景。
#[test]
fn scroll_scene_rejects_a_background_layer_with_unexpected_geometry() {
    let layers = {
        let mut layers = background_layers(false);
        layers[0].width = 318;
        layers
    };
    let source = ModernHDBattleSources { base: vec![0; 64000], ..Default::default() };
    let err = modern_hd_battle_scroll_sources(
        &[present(0, &[0])],
        &source,
        &vec![0; 64000],
        &figani::Frame::default(),
        0,
        &layers,
    )
    .unwrap_err();
    assert!(err.to_string().contains("scroll BG geometry differs"), "{err}");
}

/// 正式 HD 圖包的戰鬥素材裝在 F2 主題上：場景預備做完整的場景預檢與 HD 畫格預備（Go 的 `validatePhysicalScenery` 與
/// `prepareBattleHDResources`），原生畫格（前奏、出發、捲動）與沒有主題時逐位元組相同，`modernHDBattleWanted` 為真。
/// 需要原版分離包（`FD2_ASSET_PACK`）與 HD 圖包（`FD2_TEST_OPENING_*`）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_physical_scene_preflights_the_registered_hd_battle_art() {
    let env = |name: &str| std::path::PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let mut set = ModernStoryPortraitSet::default();
    set.load_battle_art(&catalog, &pack).expect("戰鬥素材清冊");
    assert!(set.has_hd);
    for side in [0u8, 2] {
        let Some((faithful_game, faithful)) = scroll_scene_fixture(side, None) else {
            return;
        };
        assert!(!faithful_game.modern_hd_battle_wanted(Some(&faithful)), "faithful mode never wants HD battle");
        let started = std::time::Instant::now();
        let Some((g, scene)) = scroll_scene_fixture(side, Some(set.clone())) else {
            return;
        };
        let elapsed = started.elapsed();
        // 原生畫格與沒有主題時相同。
        assert_eq!(scene.departure, faithful.departure, "side {side}");
        assert_eq!(scene.transition, faithful.transition, "side {side}");
        assert_eq!(scene.lead_delays, faithful.lead_delays, "side {side}");
        assert_eq!(scene.prelude_images.len(), faithful.prelude_images.len());
        assert!(scene.prelude_images.iter().zip(&faithful.prelude_images).all(|(a, b)| a.pix == b.pix));
        assert_eq!(scene.lead_sources.len(), faithful.lead_sources.len());
        // 預檢請求的資源：已登錄的有解碼畫格，沒登錄的退回原版。
        let resources = scene.modern_resources();
        assert_eq!(resources.len(), 4, "the fixture has a counter");
        let registered: Vec<i64> = resources.iter().copied().filter(|&r| set.battle_animation(r).is_some()).collect();
        // 場景預備時只預檢原生判定的三個（反擊資格由預備時的狀態決定；夾具事後才補上反擊）。
        for &resource in &resources[..3] {
            let frame = set.battle_hd_frame(resource, 0).unwrap();
            let want = registered.contains(&resource);
            assert_eq!(frame.is_some(), want, "side {side} FIGANI {resource}");
        }
        let surfaces: Vec<_> = [
            ("BG.DAT", i64::from(scene.selection.base_bg)),
            ("TAI.DAT", i64::from(scene.selection.tai)),
            ("BG.DAT", i64::from(modern_physical_target_bg_index(&scene))),
        ]
        .into_iter()
        .filter(|&(archive, resource)| set.battle_surface(archive, resource).is_some())
        .collect();
        println!(
            "physical_scene: side {side} 場景預備 {:.3}s；請求 FIGANI {resources:?}（已登錄 {registered:?}），已登錄的場景圖 {surfaces:?}",
            elapsed.as_secs_f64()
        );
        assert!(
            g.modern_hd_battle_wanted(Some(&scene))
                == (!registered.is_empty()
                    || !surfaces.is_empty()
                    || scene.selection.has_separate_backgrounds
                        && (0..3).any(|i| set.battle_surface("BG.DAT", i).is_some())),
            "side {side}: wanted differs from the catalog registrations"
        );
    }
}

/// 單次量測：`f` 跑一次的耗時（毫秒）。
fn millis(f: impl FnOnce()) -> f64 {
    let started = std::time::Instant::now();
    f();
    started.elapsed().as_secs_f64() * 1000.0
}

fn summarize(label: &str, costs: &[f64]) {
    let mut sorted = costs.to_vec();
    sorted.sort_by(f64::total_cmp);
    let (min, max) = (sorted[0], sorted[sorted.len() - 1]);
    let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
    println!(
        "hd_battle_cost: {label} {} 格，最小 {min:.2} ms、平均 {mean:.2} ms、中位 {:.2} ms、最大 {max:.2} ms",
        sorted.len(),
        sorted[sorted.len() / 2]
    );
}

/// 只開 F2（美術 HD、介面原版）：物理演出的前奏、出發捲動與本體每一格都走 HD 戰鬥世界（1920x1200），不再有 `todo!`，
/// 世界含主題的 HD 色彩（遠多於原版調色盤的 256 色）；量出每格合成時間（優化建置，無快取命中）。
///
/// 需要原版分離包（`FD2_ASSET_PACK`）與 HD 圖包（`FD2_TEST_OPENING_*`）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_physical_battle_draws_every_stage_in_hd_and_measures_the_frame_cost() {
    let env = |name: &str| std::path::PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let mut set = ModernStoryPortraitSet::default();
    set.load_battle_art(&catalog, &pack).expect("戰鬥素材清冊");
    for side in [0u8, 2] {
        let Some((mut g, mut scene)) = scroll_scene_fixture(side, Some(set.clone())) else {
            return;
        };
        g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
        g.modern_hd_separate_world = true;
        let mut screen = Picture::new_image(640, 400);
        let wanted = g.modern_hd_battle_wanted(Some(&scene));
        let registered = scene.modern_resources().iter().any(|&r| set.battle_animation(r).is_some());
        let distinct = |world: &Picture| {
            let mut colours = std::collections::HashSet::new();
            for px in world.read_pixels().as_chunks::<4>().0 {
                colours.insert([px[0], px[1], px[2]]);
                if colours.len() > 300 {
                    break;
                }
            }
            colours.len()
        };
        let mut drawn_worlds = 0;
        let mut check = |g: &Game, what: &str| {
            let gpu = g.modern_hd_battle_gpu.as_ref().expect("HD 戰鬥 GPU");
            let world = gpu.world.as_ref().expect("HD 戰鬥世界");
            assert_eq!((world.width, world.height), (1920, 1200), "{what}");
            assert!(
                world.read_pixels().as_chunks::<4>().0.iter().step_by(997).all(|px| px[3] == 255),
                "{what}: world is opaque"
            );
            assert!(g.modern_hd_battle_visible, "{what}");
            drawn_worlds += 1;
            if registered && drawn_worlds == 1 {
                assert!(distinct(world) > 256, "{what}: HD colours");
            }
        };
        let (mut prelude, mut lead, mut body) = (Vec::new(), Vec::new(), Vec::new());
        assert!(wanted || !registered);
        if !wanted {
            continue;
        }
        // 夾具在場景預備之後才補上反擊，所以預備時沒有預檢反擊的 FIGANI；這裡補預檢，與正式流程（預備時已知反擊）相同。
        g.modern_story_portraits
            .as_ref()
            .unwrap()
            .prepare_battle_hd_resources(&scene.modern_resources())
            .expect("預檢請求的資源");
        for index in 0..scene.prelude.len() {
            scene.prelude_frame = index as i64;
            prelude.push(millis(|| assert!(g.draw_modern_hd_battle_prelude(&mut screen, &mut scene).unwrap())));
            check(&g, "prelude");
        }
        for index in 0..scene.lead_sources.len() {
            let palette = g.native_ui_palette.clone();
            let mut sources = scene.lead_sources[index].clone();
            lead.push(millis(|| g.publish_modern_hd_battle(&mut screen, &mut sources, &palette, 0.0).unwrap()));
            check(&g, "lead");
        }
        let jobs = scene.body.as_ref().map_or(0, |body| body.jobs.len());
        for index in 0..jobs {
            let mut job = std::mem::take(&mut scene.body.as_mut().unwrap().jobs[index]);
            if job.hd_sources.is_some() {
                body.push(millis(|| assert!(g.draw_modern_hd_battle_body(&mut screen, wanted, &mut job).unwrap())));
                check(&g, "body");
            }
            scene.body.as_mut().unwrap().jobs[index] = job;
        }
        println!("hd_battle_cost: side {side}，場景請求 FIGANI {:?}", scene.modern_resources());
        for (label, costs) in [("前奏", &prelude), ("出發捲動", &lead), ("本體", &body)] {
            if !costs.is_empty() {
                summarize(&format!("side {side} {label}"), costs);
            }
        }
        assert!(drawn_worlds > 0, "side {side}: nothing drawn");
        // 重畫同一批來源，切換只影響世界密度，完整畫質往返的像素必須一致。
        let mut sources = scene.lead_sources[0].clone();
        let palette = g.native_ui_palette.clone();
        let mut full = None;
        for (quality, s) in
            [(HD_TEXTURE_FULL, 6), (HD_TEXTURE_BALANCED, 4), (HD_TEXTURE_LIGHT, 3), (HD_TEXTURE_FULL, 6)]
        {
            g.player_hd_quality = quality;
            g.publish_modern_hd_battle(&mut screen, &mut sources, &palette, 0.0).unwrap();
            let world = g.modern_hd_battle_gpu.as_ref().unwrap().world.as_ref().unwrap();
            assert_eq!((world.width, world.height), (320 * s, 200 * s));
            let shot = g.modern_hd_map_logical_image(&screen).unwrap();
            assert!(matches!(shot, std::borrow::Cow::Owned(_)));
            assert_eq!((shot.width, shot.height), (640, 400));
            assert!(world.read_pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 255));
            if quality == HD_TEXTURE_FULL {
                assert_eq!(full.get_or_insert_with(|| world.clone()), world);
            }
        }
    }
}

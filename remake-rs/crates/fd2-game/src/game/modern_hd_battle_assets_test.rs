//! Go `modern_hd_battle_assets_test.go`（`TestModernHDBattleAssetsCompleteAndAtomic`、`LazySetAtomic`、
//! `EmptyFrameRequiresCompleteNativeMask`）與 `modern_hd_battle_bounds_test.go` 的 `ExplicitBoundsAtomic`、
//! `ExplicitBoundsJSON`。
//!
//! 不需要原版或私人圖包：夾具自己寫 PNG 與原生描述。

use super::*;
use crate::test_support::temp_dir;

pub(crate) fn png_bytes(width: u32, height: u32, paint: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            data.extend_from_slice(&paint(x, y));
        }
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&data).unwrap();
    out
}

/// Go `battleHDAssetFixture`（`modern_hd_battle_assets_test.go:22`）：FIGANI 91 的兩個 2×2 畫格，HD 圖 12×12。
pub(crate) fn battle_hd_asset_fixture() -> (ModernBattleThemeAsset, figani::Animation, PathBuf) {
    let root = temp_dir("battle-hd-asset");
    let native = figani::Animation {
        header_byte2: 2,
        header_byte4: 6,
        frames: vec![
            figani::Frame { x: 20, y: 30, width: 2, height: 2, delay: 2, raw_byte5: 3, ..Default::default() },
            figani::Frame {
                x: 19,
                y: 31,
                width: 2,
                height: 2,
                delay: 3,
                raw_byte4: 1,
                raw_byte7: 1,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let mut a = ModernBattleThemeAsset {
        role: "battle_animation_hd_set".into(),
        status: "runtime_candidate".into(),
        source_archive: "FIGANI.DAT".into(),
        source_resource: 91,
        consumer_contract: "native_figani_rgba_hd6_v1".into(),
        alpha_contract: "coverage".into(),
        width: 1920,
        height: 1200,
        cycle_policy: "native_descriptor_key_poses".into(),
        layout_policy: "contain_native_descriptor_hd6_candidate".into(),
        frame_count: 2,
        native_header: vec![0, 2, 6],
        ..Default::default()
    };
    for (i, name) in ["a.png", "b.png"].into_iter().enumerate() {
        let raw = png_bytes(12, 12, |x, y| match (x, y) {
            (2, 2) => [80 + i as u8, 140, 230, 255],
            (3, 2) => [80, 140, 230, 128],
            _ => [0, 0, 0, 0],
        });
        std::fs::write(root.join(name), &raw).unwrap();
        a.files.push(name.into());
        a.frame_sha256.push(sha256_hex(&raw));
        let frame = &native.frames[i];
        a.native_frames.push(ModernBattleHDDescriptor {
            x: frame.x,
            y: frame.y,
            width: frame.width,
            height: frame.height,
            delay: frame.delay,
            raw_byte4: frame.raw_byte4,
            raw_byte5: frame.raw_byte5,
            raw_byte7: frame.raw_byte7,
        });
    }
    (a, native, root)
}

/// 載入一個資源到新的畫格組，並把畫格組併進主題集合（Go 的 `loadModernBattleHDAssetWithNative(set, …)`）。
pub(crate) fn load_into_set(
    set: &mut ModernStoryPortraitSet,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    native: &figani::Animation,
) -> Result<()> {
    let mut banks = ModernBattleHDBanks {
        animations: std::mem::take(&mut set.battle_animations),
        effects: std::mem::take(&mut set.battle_effects),
        notices: set.notices.clone(),
    };
    let result = load_modern_battle_hd_asset_with_native(&mut banks, asset, root, native, &set.notices.clone());
    (set.battle_animations, set.battle_effects) = (banks.animations, banks.effects);
    result
}

/// Go `loadModernBattleHDAssetVerified`：載入後立即做延後的解碼與透明度檢查；未通過時資源已退回原版（不在表內）。
fn load_verified(
    set: &mut ModernStoryPortraitSet,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    native: &figani::Animation,
) -> Result<()> {
    load_into_set(set, asset, root, native)?;
    set.verify_battle_hd_resource(&asset.source_archive, asset.source_resource)
}

fn alpha_at(picture: &Picture, x: i64, y: i64) -> u8 {
    picture.read_pixels()[((y * picture.width + x) * 4 + 3) as usize]
}

#[test]
fn battle_assets_complete_and_atomic() {
    let (a, native, root) = battle_hd_asset_fixture();
    let mut set = ModernStoryPortraitSet::default();
    load_into_set(&mut set, &a, &root, &native).unwrap();
    assert!(
        set.battle_animations.len() == 1 && set.battle_animations[&91].frame_count() == 2,
        "complete resource not published"
    );
    assert!(set.battle_hd_frame(91, 0).is_err(), "unprepared HD frame silently fell back");
    set.prepare_battle_hd_resources(&[91]).unwrap();
    let picture = set.battle_hd_frame(91, 0).unwrap().unwrap();
    assert_eq!(alpha_at(&picture, 3, 2), 128, "coverage alpha changed");
    assert!(load_into_set(&mut set, &a, &root, &native).is_err(), "duplicate resource accepted");
    assert!(set.battle_hd_frame(90, 0).unwrap().is_none(), "optional absent resource rejected");
    assert!(set.battle_hd_frame(91, 2).is_err(), "invalid HD frame silently fell back");
    for kind in ["header", "descriptor", "missing-frame", "sha", "path", "geometry"] {
        let (mut bad, mut native, root) = battle_hd_asset_fixture();
        match kind {
            "header" => bad.native_header[2] += 1,
            "descriptor" => bad.native_frames[1].raw_byte5 += 1,
            "missing-frame" => bad.files.truncate(1),
            "sha" => bad.frame_sha256[1] = bad.frame_sha256[0].clone(),
            "path" => bad.files[1] = "../b.png".into(),
            _ => {
                native.frames[1].width = 3;
                bad.native_frames[1].width = 3;
            }
        }
        let mut set = ModernStoryPortraitSet::default();
        assert!(load_into_set(&mut set, &bad, &root, &native).is_err(), "{kind}: invalid resource accepted");
        assert!(set.battle_animations.is_empty(), "{kind}: partial resource published");
    }
}

#[test]
fn battle_assets_lazy_set_atomic() {
    let (a, native, root) = battle_hd_asset_fixture();
    let (mut b, other, other_root) = battle_hd_asset_fixture();
    b.source_resource = 90;
    let mut set = ModernStoryPortraitSet::default();
    load_into_set(&mut set, &a, &root, &native).unwrap();
    load_into_set(&mut set, &b, &other_root, &other).unwrap();
    let published = |set: &ModernStoryPortraitSet, resource: i64| {
        set.battle_animations[&resource].published_frames().first().is_some_and(Option::is_some)
    };
    assert!(!published(&set, 91) && !published(&set, 90), "all animations eagerly decoded");
    set.prepare_battle_hd_resources(&[91, 91]).unwrap();
    let pinned = set.battle_hd_frame(91, 0).unwrap().unwrap();
    let path = other_root.join(&b.files[1]);
    let original = std::fs::read(&path).unwrap();
    std::fs::write(&path, b"corrupt after initial validation").unwrap();
    assert!(set.prepare_battle_hd_resources(&[90]).is_err(), "changed file accepted");
    let old = set.battle_hd_frame(91, 0).unwrap().unwrap();
    assert!(
        Arc::ptr_eq(&old, &pinned) && !published(&set, 90),
        "failed preflight published partial resources or evicted old images"
    );
    std::fs::write(&path, original).unwrap();
    set.prepare_battle_hd_resources(&[90]).unwrap();
    assert!(published(&set, 90) && !published(&set, 91), "successful new scene failed to release prior decoded images");
}

#[test]
fn battle_assets_empty_frame_requires_complete_native_mask() {
    for kind in [
        "native-empty",
        "missing-mask",
        "short-mask",
        "nonempty-native",
        "opaque-ink",
        "soft-ink",
        "late-opaque-ink",
        "late-soft-ink",
        "other-archive",
    ] {
        let (mut a, mut native, root) = battle_hd_asset_fixture();
        native.frames[1].mask = vec![0; 4];
        match kind {
            "missing-mask" => native.frames[1].mask = Vec::new(),
            "short-mask" => native.frames[1].mask = vec![0; 3],
            "nonempty-native" => native.frames[1].mask[3] = 1,
            "other-archive" => {
                a.role = "battle_effect_hd_set".into();
                a.source_archive = "FDOTHER.DAT".into();
                a.source_resource = 65;
                a.consumer_contract = "native_fdother_compound_rgba_hd6_v1".into();
                a.cycle_policy = "native_compound_frames".into();
                a.layout_policy = "native_descriptor_hd6".into();
            }
            _ => {}
        }
        let raw = png_bytes(12, 12, |x, y| match (kind, x, y) {
            ("opaque-ink", 1, 1) => [255, 0, 0, 255],
            ("soft-ink", 1, 1) => [255, 0, 0, 1],
            ("late-opaque-ink", 11, 11) => [255, 0, 0, 255],
            ("late-soft-ink", 11, 11) => [255, 0, 0, 1],
            _ => [0, 0, 0, 0],
        });
        std::fs::write(root.join(&a.files[1]), &raw).unwrap();
        a.frame_sha256[1] = sha256_hex(&raw);
        let mut set = ModernStoryPortraitSet::default();
        let result = load_verified(&mut set, &a, &root, &native);
        if kind != "native-empty" {
            assert!(
                result.is_err() && set.battle_animations.is_empty() && set.battle_effects.is_empty() ||
                    // 延後檢查沒通過：資源標成 rejected，等同不在表內。
                    set.battle_animation(91).is_none() && set.battle_effect(65).is_none(),
                "{kind}: invalid empty frame published"
            );
            assert!(result.is_err(), "{kind}: invalid empty frame accepted");
            continue;
        }
        result.unwrap();
        set.prepare_battle_hd_resources(&[91]).unwrap();
        let blank = set.battle_hd_frame(91, 1).unwrap().expect("empty frame treated as missing");
        assert!(blank.read_pixels().chunks(4).all(|px| px[3] == 0), "empty frame gained ink");
    }
}

#[test]
fn battle_assets_deferred_rejection_falls_back_to_native_and_notifies() {
    let (a, mut native, root) = battle_hd_asset_fixture();
    native.frames[1].mask = vec![0; 4];
    // 第二格的原生遮罩全空，HD 圖卻有墨跡：載入通過，第一次預備才拒收，整組退回原版畫格。
    let raw = png_bytes(12, 12, |x, y| if (x, y) == (1, 1) { [255, 0, 0, 255] } else { [0, 0, 0, 0] });
    std::fs::write(root.join(&a.files[1]), &raw).unwrap();
    let mut a = a;
    a.frame_sha256[1] = sha256_hex(&raw);
    let mut set = ModernStoryPortraitSet::default();
    load_into_set(&mut set, &a, &root, &native).unwrap();
    assert!(set.has_battle_animations());
    set.prepare_battle_hd_resources(&[91]).expect("延後檢查失敗不讓交易失敗");
    assert!(!set.has_battle_animations() && set.battle_animation(91).is_none(), "rejected resource still registered");
    assert!(set.battle_hd_frame(91, 0).unwrap().is_none(), "rejected resource served frames");
    let notices = set.notices.take();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("resource 91 frame 1 adds ink to empty native frame"), "{notices:?}");
    assert!(set.notices.take().is_empty());
}

#[test]
fn battle_assets_explicit_bounds_atomic() {
    for kind in ["valid", "missing", "negative", "empty", "overflow", "png-size", "v1-rectangles", "native-descriptor"]
    {
        let (mut a, native, root) = battle_hd_asset_fixture();
        a.consumer_contract = "native_figani_rgba_hd6_v2".into();
        a.layout_policy = "explicit_hd_frame_rects_v2".into();
        a.hd_frames = vec![
            ModernBattleHDRectangle { x: 108, y: 168, width: 24, height: 18 },
            ModernBattleHDRectangle { x: 100, y: 170, width: 12, height: 12 },
        ];
        // 原圖框以外仍有實際墨跡。
        let raw = png_bytes(24, 18, |x, y| if (x, y) == (2, 2) { [240, 0, 0, 255] } else { [0, 0, 0, 0] });
        std::fs::write(root.join(&a.files[0]), &raw).unwrap();
        a.frame_sha256[0] = sha256_hex(&raw);
        match kind {
            "missing" => a.hd_frames.truncate(1),
            "negative" => a.hd_frames[1].x = -1,
            "empty" => a.hd_frames[1].width = 0,
            "overflow" => a.hd_frames[1].x = i64::MAX,
            "png-size" => a.hd_frames[1].height += 1,
            "v1-rectangles" => {
                a.consumer_contract = "native_figani_rgba_hd6_v1".into();
                a.layout_policy = "contain_native_descriptor_hd6_candidate".into();
            }
            "native-descriptor" => a.native_frames[1].x += 1,
            _ => {}
        }
        let mut set = ModernStoryPortraitSet::default();
        let result = load_into_set(&mut set, &a, &root, &native);
        if kind != "valid" {
            assert!(result.is_err() && set.battle_animations.is_empty(), "{kind}: invalid complete bank was published");
            continue;
        }
        result.unwrap();
        set.prepare_battle_hd_resources(&[91]).unwrap();
        let entry = set.battle_animations[&91].clone();
        let frames = entry.published_frames();
        let first = frames[0].as_ref().unwrap();
        assert_eq!(entry.hd_rects[0], rect(108, 168, 132, 186));
        assert_eq!((first.width, first.height), (24, 18), "HD rectangle or PNG changed");
        assert_eq!(alpha_at(first, 2, 2), 255, "ink outside native box was lost");
        // 已載入的完整資源不因下一個缺件交易而遺失。
        let (mut other, other_native, other_root) = battle_hd_asset_fixture();
        other.source_resource = 90;
        load_into_set(&mut set, &other, &other_root, &other_native).unwrap();
        std::fs::remove_file(other_root.join(&other.files[1])).unwrap();
        assert!(set.prepare_battle_hd_resources(&[90]).is_err());
        let first_published = |set: &ModernStoryPortraitSet, resource: i64| {
            set.battle_animations[&resource].published_frames()[0].is_some()
        };
        assert!(first_published(&set, 91) && !first_published(&set, 90), "failed transaction changed either bank");
    }
}

#[test]
fn battle_rectangle_json_requires_four_integer_fields() {
    let parse = |text: &str| serde_json::from_str::<ModernBattleHDRectangle>(text);
    assert_eq!(
        parse(r#"{"x":1,"y":2,"width":3,"height":4}"#).unwrap(),
        ModernBattleHDRectangle { x: 1, y: 2, width: 3, height: 4 }
    );
    for bad in [
        r#"{"x":1,"y":2,"width":3}"#,
        r#"{"x":1,"y":2,"width":3,"height":4,"z":5}"#,
        r#"{"x":1,"y":2,"width":3,"height":null}"#,
        r#"{"x":1,"y":2,"width":3,"depth":4}"#,
        r#"{"x":1.5,"y":2,"width":3,"height":4}"#,
        r#"[1,2,3,4]"#,
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn battle_visual_scale_accepts_only_approved_percentages() {
    let parse = |text: &str| serde_json::from_str::<ModernBattleThemeAsset>(text);
    assert_eq!(parse("{}").unwrap().visual_scale_percent, ModernHDVisualScale(0));
    assert_eq!(parse(r#"{"visual_scale_percent":115}"#).unwrap().visual_scale_percent, ModernHDVisualScale(115));
    for bad in [r#"{"visual_scale_percent":null}"#, r#"{"visual_scale_percent":0}"#, r#"{"visual_scale_percent":110}"#]
    {
        assert!(parse(bad).is_err(), "{bad}");
    }
    // 只有 FIGANI 動畫可以帶比例。
    let (mut a, native, root) = battle_hd_asset_fixture();
    a.visual_scale_percent = ModernHDVisualScale(115);
    let mut set = ModernStoryPortraitSet::default();
    load_into_set(&mut set, &a, &root, &native).unwrap();
    assert_eq!(set.battle_animations[&91].visual_scale, ModernHDVisualScale(115));
    let (mut effect, native, root) = battle_hd_asset_fixture();
    effect.role = "battle_effect_hd_set".into();
    effect.source_archive = "FDOTHER.DAT".into();
    effect.source_resource = 65;
    effect.consumer_contract = "native_fdother_compound_rgba_hd6_v1".into();
    effect.cycle_policy = "native_compound_frames".into();
    effect.layout_policy = "native_descriptor_hd6".into();
    effect.visual_scale_percent = ModernHDVisualScale(115);
    assert!(load_into_set(&mut ModernStoryPortraitSet::default(), &effect, &root, &native).is_err());
    let mut bad = a.clone();
    bad.visual_scale_percent = ModernHDVisualScale(110);
    assert!(load_into_set(&mut ModernStoryPortraitSet::default(), &bad, &root, &native).is_err());
}

#[test]
fn battle_contract_selects_prefix_and_policies_by_role_archive_and_resource() {
    let asset = |role: &str, archive: &str, resource: i64, contract: &str| ModernBattleThemeAsset {
        role: role.into(),
        source_archive: archive.into(),
        source_resource: resource,
        consumer_contract: contract.into(),
        ..Default::default()
    };
    let contract =
        |a: &ModernBattleThemeAsset| modern_battle_hd_contract(a).map(|(prefix, consumer, ..)| (prefix, consumer));
    assert_eq!(
        contract(&asset("battle_animation_hd_set", "FIGANI.DAT", 408, "native_figani_rgba_hd6_v2")),
        Some(("FIGANI", "native_figani_rgba_hd6_v2"))
    );
    assert_eq!(
        contract(&asset("battle_animation_hd_set", "FIGANI.DAT", 0, "anything")),
        Some(("FIGANI", "native_figani_rgba_hd6_v1"))
    );
    assert_eq!(contract(&asset("battle_animation_hd_set", "FIGANI.DAT", 409, "")), None);
    assert_eq!(
        contract(&asset("battle_effect_hd_set", "FDOTHER.DAT", 44, "")),
        Some(("FDOTHER", "native_fdother_command9_ai_rgba_hd6_v1"))
    );
    assert_eq!(
        contract(&asset("battle_effect_hd_set", "FDOTHER.DAT", 66, "")),
        Some(("FDOTHER", "native_fdother_compound_rgba_hd6_v1"))
    );
    for resource in [18, 25, 28, 30, 32, 33, 37, 39, 43] {
        assert!(modern_hd_ordinary_effect_resource(resource), "{resource}");
        assert_eq!(
            contract(&asset("battle_effect_hd_set", "FDOTHER.DAT", resource, "")),
            Some(("FDOTHER", "native_fdother_ordinary_rgba_hd6_v1"))
        );
    }
    for resource in [17, 29, 31, 34, 36, 40, 42, 45, 64, 69] {
        assert!(!modern_hd_ordinary_effect_resource(resource), "{resource}");
        assert_eq!(contract(&asset("battle_effect_hd_set", "FDOTHER.DAT", resource, "")), None);
    }
    assert_eq!(contract(&asset("battle_effect_hd_set", "FIGANI.DAT", 65, "")), None);
}

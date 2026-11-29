//! 戰鬥場景圖（BG.DAT、TAI.DAT）的載入、按需解碼與最近用過的快取。Go 對應：`modern_hd_battle_surface_test.go`
//! 中不需要原版分離包與 GPU 的部分（Go 的 `battleSurfaceHD`、`decodedPicture`、`modernBattleSurfaceCoverage`
//! 行為，以及 #317 的延後檢查）。
//!
//! 夾具自己寫 PNG 與原生描述；整場戰鬥的場景預檢在 `native_physical_scene` 的測試與 `real_art_*`。

use super::*;
use crate::game::modern_hd_battle_assets::tests::png_bytes;
use crate::test_support::temp_dir;

/// 2×2 的原生描述：三個可見像素加一個透明像素（不是全滿遮罩）。
fn native_frame(mask: [u8; 4]) -> figani::Frame {
    figani::Frame { width: 2, height: 2, pixels: vec![1, 2, 3, 4], mask: mask.to_vec(), ..Default::default() }
}

fn surface_asset(resource: i64, name: &str, raw: &[u8]) -> ModernBattleThemeAsset {
    ModernBattleThemeAsset {
        role: "battle_surface_hd".into(),
        status: "runtime_candidate".into(),
        source_archive: "BG.DAT".into(),
        source_resource: resource,
        consumer_contract: "native_battle_surface_rgba_hd6_v1".into(),
        alpha_contract: "coverage".into(),
        layout_policy: "native_surface_hd6".into(),
        width: 12,
        height: 12,
        native_frames: vec![ModernBattleHDDescriptor { width: 2, height: 2, ..Default::default() }],
        file: name.into(),
        sha256: sha256_hex(raw),
        ..Default::default()
    }
}

/// 一半透明、一半不透明的 12×12 圖：滿足非全滿遮罩的兩端條件。
fn mixed_png() -> Vec<u8> {
    png_bytes(12, 12, |x, _| if x < 6 { [10, 20, 30, 255] } else { [0, 0, 0, 0] })
}

type Surfaces = BTreeMap<String, BTreeMap<i64, ModernBattleSurfaceHD>>;

fn source_of(native: &figani::Frame, resource: i64) -> ModernHDBattleSource {
    ModernHDBattleSource { archive: "BG.DAT".into(), resource, frame: native.clone(), fill: -1, ..Default::default() }
}

#[test]
fn surface_decodes_on_first_use_and_publishes_the_registered_picture() {
    let root = temp_dir("battle-surface-lazy");
    let raw = mixed_png();
    std::fs::write(root.join("bg.png"), &raw).unwrap();
    let native = native_frame([255, 255, 0, 255]);
    let cache = ModernBattleSurfaceCache::new(ModernThemeNotices::default());
    let mut surfaces = Surfaces::new();
    load_modern_battle_surface_hd_with_native(
        &mut surfaces,
        &surface_asset(4, "bg.png", &raw),
        &root,
        native.clone(),
        &cache,
    )
    .unwrap();
    let set = ModernStoryPortraitSet { battle_surfaces: surfaces, ..Default::default() };
    assert!(set.has_battle_surfaces());
    assert!(!set.battle_surface("BG.DAT", 4).unwrap().decoded(), "decoded at load time");
    let (picture, hash) = set.battle_surface_hd(&source_of(&native, 4)).unwrap().expect("registered surface");
    assert_eq!((picture.width, picture.height, hash.len()), (12, 12, 64));
    assert!(set.battle_surface("BG.DAT", 4).unwrap().decoded());
    assert_eq!(cache.held(), 1);
    // 再用一次是同一張圖，不重讀檔。
    std::fs::remove_file(root.join("bg.png")).unwrap();
    let (again, _) = set.battle_surface_hd(&source_of(&native, 4)).unwrap().unwrap();
    assert!(Arc::ptr_eq(&picture, &again));
    // 沒有登錄的資源與其他封存：沒有 HD，不是錯誤。
    assert!(set.battle_surface_hd(&source_of(&native, 5)).unwrap().is_none());
    let mut tai = source_of(&native, 4);
    tai.archive = "TAI.DAT".into();
    assert!(set.battle_surface_hd(&tai).unwrap().is_none());
    // 主題集合的複本共用同一份解碼結果。
    assert!(set.clone().battle_surfaces["BG.DAT"][&4] == set.battle_surfaces["BG.DAT"][&4]);
}

#[test]
fn surface_requires_the_exact_producer_source() {
    let root = temp_dir("battle-surface-identity");
    let raw = mixed_png();
    std::fs::write(root.join("bg.png"), &raw).unwrap();
    let native = native_frame([255, 255, 0, 255]);
    let cache = ModernBattleSurfaceCache::new(ModernThemeNotices::default());
    let mut surfaces = Surfaces::new();
    load_modern_battle_surface_hd_with_native(
        &mut surfaces,
        &surface_asset(4, "bg.png", &raw),
        &root,
        native.clone(),
        &cache,
    )
    .unwrap();
    let set = ModernStoryPortraitSet { battle_surfaces: surfaces, ..Default::default() };
    let mut moved_pixels = source_of(&native, 4);
    moved_pixels.frame.pixels[0] ^= 1;
    let mut moved_mask = source_of(&native, 4);
    moved_mask.frame.mask[2] = 255;
    let mut wider = source_of(&native, 4);
    wider.frame.width = 4;
    for bad in [moved_pixels, moved_mask, wider] {
        assert!(set.battle_surface_hd(&bad).is_err(), "producer source difference accepted");
    }
    let mut second_frame = source_of(&native, 4);
    second_frame.index = 1;
    let mut out_of_range = source_of(&native, 56);
    out_of_range.resource = 56;
    let mut negative = source_of(&native, 4);
    negative.resource = -1;
    for bad in [second_frame, out_of_range, negative] {
        assert!(set.battle_surface_hd(&bad).is_err(), "invalid single-frame source accepted");
    }
}

#[test]
fn surface_loader_rejects_each_contract_violation_without_publishing() {
    let root = temp_dir("battle-surface-contract");
    let raw = mixed_png();
    std::fs::write(root.join("bg.png"), &raw).unwrap();
    let cache = ModernBattleSurfaceCache::new(ModernThemeNotices::default());
    let good = surface_asset(4, "bg.png", &raw);
    let native = native_frame([255, 255, 0, 255]);
    for kind in [
        "role",
        "archive",
        "resource",
        "status",
        "contract",
        "alpha",
        "layout",
        "size",
        "descriptor",
        "path",
        "sha",
        "png-size",
        "bad-mask-value",
        "empty-native",
        "duplicate",
        "short-pixels",
    ] {
        let mut asset = good.clone();
        let mut frame = native.clone();
        let mut existing = Surfaces::new();
        match kind {
            "role" => asset.role = "battle_animation_hd_set".into(),
            "archive" => asset.source_archive = "FDOTHER.DAT".into(),
            "resource" => asset.source_resource = 56,
            "status" => asset.status = "draft".into(),
            "contract" => asset.consumer_contract = "native_battle_surface_rgba_hd6_v2".into(),
            "alpha" => asset.alpha_contract = "opaque".into(),
            "layout" => asset.layout_policy = "contain".into(),
            "size" => asset.width = 6,
            "descriptor" => asset.native_frames[0].delay = 1,
            "path" => asset.file = "../bg.png".into(),
            "sha" => asset.sha256 = sha256_hex(b"other"),
            "png-size" => {
                let wide = png_bytes(12, 6, |_, _| [0, 0, 0, 0]);
                std::fs::write(root.join("wide.png"), &wide).unwrap();
                asset.file = "wide.png".into();
                asset.sha256 = sha256_hex(&wide);
            }
            "bad-mask-value" => frame.mask[3] = 7,
            "empty-native" => frame.mask = vec![0; 4],
            "duplicate" => {
                load_modern_battle_surface_hd_with_native(&mut existing, &good, &root, native.clone(), &cache).unwrap();
            }
            _ => frame.pixels.truncate(3),
        }
        let before = existing.clone();
        assert!(
            load_modern_battle_surface_hd_with_native(&mut existing, &asset, &root, frame, &cache).is_err(),
            "{kind}: invalid surface accepted"
        );
        assert_eq!(existing.len(), before.len(), "{kind}: partial surface published");
        if kind != "duplicate" {
            assert!(existing.is_empty(), "{kind}: partial surface published");
        }
    }
}

#[test]
fn surface_deferred_check_rejects_to_the_native_picture_and_notifies_once() {
    let root = temp_dir("battle-surface-deferred");
    let notices = ModernThemeNotices::default();
    let cache = ModernBattleSurfaceCache::new(notices.clone());
    let opaque = png_bytes(12, 12, |_, _| [1, 2, 3, 255]);
    let transparent = png_bytes(12, 12, |_, _| [0, 0, 0, 0]);
    let soft = png_bytes(12, 12, |x, _| if x < 6 { [1, 2, 3, 255] } else { [1, 2, 3, 100] });
    // 標頭完好、IDAT 資料壞掉：載入只讀標頭，第一次解碼才發現。
    let mut corrupt = mixed_png();
    corrupt[45] ^= 0xff;
    let mut surfaces = Surfaces::new();
    let natives = [
        // 非全滿遮罩：全不透明沒有透明端點。
        (10, native_frame([255, 255, 0, 255]), opaque.clone(), "missing coverage endpoints"),
        // 非全滿遮罩：全透明沒有不透明端點。
        (11, native_frame([255, 255, 0, 255]), transparent, "missing coverage endpoints"),
        // 全滿遮罩：必須完全不透明。
        (12, native_frame([255; 4]), soft, "opaque source requires opaque HD"),
        // 位元組通過 SHA-256 但解不開。
        (13, native_frame([255, 255, 0, 255]), corrupt, "invalid PNG"),
    ];
    for (resource, native, raw, _) in &natives {
        let name = format!("s{resource}.png");
        std::fs::write(root.join(&name), raw).unwrap();
        let asset = surface_asset(*resource, &name, raw);
        load_modern_battle_surface_hd_with_native(&mut surfaces, &asset, &root, native.clone(), &cache).unwrap();
    }
    let set = ModernStoryPortraitSet { battle_surfaces: surfaces, notices: notices.clone(), ..Default::default() };
    for (resource, native, _, reason) in &natives {
        assert!(set.battle_surface("BG.DAT", *resource).is_some());
        assert!(
            set.battle_surface_hd(&source_of(native, *resource)).unwrap().is_none(),
            "{resource}: rejected surface still served"
        );
        assert!(set.battle_surface("BG.DAT", *resource).is_none(), "{resource}: rejected surface still registered");
        let messages = notices.take();
        assert_eq!(messages.len(), 1, "{resource}: {messages:?}");
        assert!(messages[0].contains(reason) && messages[0].contains(&format!("s{resource}.png")), "{messages:?}");
    }
    assert!(!set.has_battle_surfaces());
    assert_eq!(cache.held(), 0, "rejected surfaces held decoded pictures");
}

#[test]
fn surface_file_changed_after_load_is_a_hard_error() {
    let root = temp_dir("battle-surface-changed");
    let raw = mixed_png();
    std::fs::write(root.join("bg.png"), &raw).unwrap();
    let native = native_frame([255, 255, 0, 255]);
    let cache = ModernBattleSurfaceCache::new(ModernThemeNotices::default());
    let mut surfaces = Surfaces::new();
    load_modern_battle_surface_hd_with_native(
        &mut surfaces,
        &surface_asset(4, "bg.png", &raw),
        &root,
        native.clone(),
        &cache,
    )
    .unwrap();
    let set = ModernStoryPortraitSet { battle_surfaces: surfaces, ..Default::default() };
    std::fs::write(root.join("bg.png"), png_bytes(12, 12, |_, _| [9, 9, 9, 255])).unwrap();
    let err = set.battle_surface_hd(&source_of(&native, 4)).unwrap_err();
    assert!(err.to_string().contains("PNG changed before use"), "{err}");
    assert!(set.battle_surface("BG.DAT", 4).is_some(), "a changed file is not a deferred rejection");
    std::fs::remove_file(root.join("bg.png")).unwrap();
    assert!(set.battle_surface_hd(&source_of(&native, 4)).is_err());
}

#[test]
fn surface_cache_keeps_the_most_recently_used_twelve() {
    let root = temp_dir("battle-surface-cache");
    let native = native_frame([255, 255, 0, 255]);
    let cache = ModernBattleSurfaceCache::new(ModernThemeNotices::default());
    let mut surfaces = Surfaces::new();
    for resource in 0..14i64 {
        // 每張的像素不同，SHA-256 不同。
        let raw = png_bytes(12, 12, |x, _| if x < 6 { [resource as u8, 20, 30, 255] } else { [0, 0, 0, 0] });
        let name = format!("s{resource}.png");
        std::fs::write(root.join(&name), &raw).unwrap();
        load_modern_battle_surface_hd_with_native(
            &mut surfaces,
            &surface_asset(resource, &name, &raw),
            &root,
            native.clone(),
            &cache,
        )
        .unwrap();
    }
    let set = ModernStoryPortraitSet { battle_surfaces: surfaces, ..Default::default() };
    let decoded = |resource: i64| set.battle_surface("BG.DAT", resource).unwrap().decoded();
    let use_surface = |resource: i64| set.battle_surface_hd(&source_of(&native, resource)).unwrap().unwrap();
    for resource in 0..12 {
        use_surface(resource);
    }
    assert_eq!(cache.held(), MODERN_BATTLE_SURFACE_CACHE_SIZE);
    assert!((0..12).all(decoded));
    // 再用 0 號：它變成最近用過的；第 12 張進來時被擠掉的是 1 號，不是 0 號。
    use_surface(0);
    use_surface(12);
    assert_eq!(cache.held(), MODERN_BATTLE_SURFACE_CACHE_SIZE);
    assert!(decoded(0) && !decoded(1) && decoded(2) && decoded(12));
    // 被釋放的再用到時重新解碼，換出下一張最久沒用的（2 號）。
    let again = use_surface(1);
    assert_eq!((again.0.width, again.0.height), (12, 12));
    assert!(decoded(1) && !decoded(2) && decoded(0));
    use_surface(13);
    assert!(!decoded(3) && decoded(13));
    assert_eq!(cache.held(), MODERN_BATTLE_SURFACE_CACHE_SIZE);
}

#[test]
fn surface_without_a_cache_only_serves_its_own_picture() {
    let native = native_frame([255, 255, 0, 255]);
    let picture = Arc::new(Picture::new_image(12, 12));
    let entry = ModernBattleSurfaceHD::with_picture(native.clone(), picture.clone(), "abc");
    let set = ModernStoryPortraitSet {
        battle_surfaces: BTreeMap::from([("BG.DAT".to_string(), BTreeMap::from([(4, entry)]))]),
        ..Default::default()
    };
    let (served, hash) = set.battle_surface_hd(&source_of(&native, 4)).unwrap().unwrap();
    assert!(Arc::ptr_eq(&served, &picture) && hash == "abc");
    // 圖的尺寸和原生描述的 6 倍不符：失敗。
    let wrong = ModernBattleSurfaceHD::with_picture(native.clone(), Arc::new(Picture::new_image(6, 6)), "abc");
    let set = ModernStoryPortraitSet {
        battle_surfaces: BTreeMap::from([("BG.DAT".to_string(), BTreeMap::from([(4, wrong)]))]),
        ..Default::default()
    };
    assert!(set.battle_surface_hd(&source_of(&native, 4)).is_err());
    // 沒有雜湊的項目不能當作登錄來源。
    let unhashed = ModernBattleSurfaceHD::with_picture(native.clone(), picture, "");
    let set = ModernStoryPortraitSet {
        battle_surfaces: BTreeMap::from([("BG.DAT".to_string(), BTreeMap::from([(4, unhashed)]))]),
        ..Default::default()
    };
    assert!(set.battle_surface_hd(&source_of(&native, 4)).is_err());
}

#[test]
fn surface_coverage_matches_the_native_mask_class() {
    let picture = |paint: fn(i64) -> [u8; 4]| {
        let mut p = Picture::new_image(4, 1);
        for x in 0..4 {
            let c = paint(x);
            p.pixels_mut()[(x * 4) as usize..(x * 4 + 4) as usize].copy_from_slice(&c);
        }
        p
    };
    let mixed = picture(|x| if x == 0 { [0, 0, 0, 0] } else { [9, 9, 9, 255] });
    assert!(modern_battle_surface_coverage(&mixed, false).is_ok());
    assert_eq!(modern_battle_surface_coverage(&mixed, true), Err("opaque source requires opaque HD"));
    let all_opaque = picture(|_| [9, 9, 9, 255]);
    assert!(modern_battle_surface_coverage(&all_opaque, true).is_ok());
    assert_eq!(modern_battle_surface_coverage(&all_opaque, false), Err("missing coverage endpoints"));
    let all_clear = picture(|_| [0, 0, 0, 0]);
    // 全滿遮罩先檢查「不得有非不透明像素」，所以全透明的圖報的是這一條。
    assert_eq!(modern_battle_surface_coverage(&all_clear, true), Err("opaque source requires opaque HD"));
    assert_eq!(modern_battle_surface_coverage(&all_clear, false), Err("missing coverage endpoints"));
    // 半透明像素不算任何一端，但不影響已有兩端的非全滿來源。
    let soft = picture(|x| match x {
        0 => [0, 0, 0, 0],
        1 => [9, 9, 9, 255],
        _ => [4, 4, 4, 128],
    });
    assert!(modern_battle_surface_coverage(&soft, false).is_ok());
}

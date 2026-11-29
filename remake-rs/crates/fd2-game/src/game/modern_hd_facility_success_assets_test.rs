//! 對應 Go `modern_hd_facility_success_test.go` 的 `TestModernHDFacilitySuccessAssetGroup` 前半（成功頭像組的載入與群組檢查）。
//!
//! Go 用正式圖包；Rust 改用合成圖：場景是漸層（任何裁切原點錯誤都會被像素比對抓到），頭像幀是場景在 `offset` 的
//! 裁切、只在編輯範圍（`roi`）內改色。清冊欄位、契約字串、雜湊與尺寸檢查都走真正的載入器。
//!
//! 未移植（依賴 HD 文字層 `modernHDText`，#330 下一片）：`TestModernHDFacilitySuccessSourceAndFallback`、
//! `TestModernHDFacilitySuccessGoldInheritance`、`TestModernHDFacilitySuccessAssetGroup` 後半（`drawModernHDFacilitySuccess` 的
//! 逐項拒收）；`TestModernHDFacilitySuccessRuntimeGPU`、`...Prototype` 要 Ebiten GPU。

use serde_json::{Value, json};

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::temp_dir;

const RESOURCES: [i64; 4] = [12, 29, 63, 14];

fn gradient_scene() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(1920 * 1200 * 4);
    for y in 0..1200usize {
        for x in 0..1920usize {
            pixels.extend_from_slice(&[(x % 251) as u8, (y % 241) as u8, ((x / 251 + y / 241) * 30) as u8, 255]);
        }
    }
    pixels
}

/// 場景在 `offset` 的 480×480 裁切；`roi` 內的像素改成 `ink`。
fn success_frame(scene: &[u8], resource: i64, ink: [u8; 3]) -> Vec<u8> {
    let (_, _, _, offset, roi) = facility_success_shape(resource);
    let (ox, oy) = ((offset % 320 * 6) as usize, (offset / 320 * 6) as usize);
    let mut pixels = Vec::with_capacity(480 * 480 * 4);
    for y in 0..480usize {
        for x in 0..480usize {
            let inside = (roi.min.x as usize..roi.max.x as usize).contains(&x)
                && (roi.min.y as usize..roi.max.y as usize).contains(&y);
            if inside {
                pixels.extend_from_slice(&[ink[0], ink[1], ink[2], 255]);
            } else {
                let at = ((oy + y) * 1920 + ox + x) * 4;
                pixels.extend_from_slice(&scene[at..at + 4]);
            }
        }
    }
    pixels
}

struct Fixture {
    dir: std::path::PathBuf,
    scene_sha: String,
    entries: Vec<Value>,
    scene: Vec<u8>,
}

fn success_entry(dir: &std::path::Path, scene: &[u8], scene_sha: &str, resource: i64) -> Value {
    let (count, w, h, offset, _) = facility_success_shape(resource);
    let (mut files, mut shas, mut native) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..count as usize {
        let name = format!("success-{resource}-{i}.png");
        let ink = [200, 10 * i as u8, 5];
        shas.push(write_file(dir, &name, &encode_png(480, 480, &success_frame(scene, resource, ink))));
        files.push(name);
        native.push(json!({"index": 23 + i, "width": w, "height": h, "pixels_sha256": "ab".repeat(32)}));
    }
    json!({
        "role": "facility_success_portrait_hd_set", "status": "runtime_candidate", "width": 480, "height": 480,
        "consumer_contract": "native_facility_success_portrait_hd6_v1", "source_archive": "FDOTHER.DAT",
        "source_resource": resource, "source_metadata_sha256": modern_facility_metadata(resource),
        "alpha_contract": "opaque", "cycle_policy": "native_timeline", "layout_policy": "native_portrait_patch_hd6",
        "frame_count": count, "files": files, "frame_sha256": shas, "native_lmi_frames": native,
        "master_file": "master.png", "source_files": [format!("scene-{resource}.png"), "master.png"],
        "source_sha256": [scene_sha, "master"], "native_source_rect": [offset % 320, offset / 320, 80, 80],
    })
}

fn fixture(tag: &str) -> Fixture {
    let dir = temp_dir(tag);
    let scene = gradient_scene();
    let scene_sha = write_file(&dir, "scene.png", &encode_png(1920, 1200, &scene));
    let mut entries = Vec::new();
    for resource in [11, 61, 62, 12, 29, 63, 14] {
        // 成功頭像組的 `source_files[0]` 要等於場景的檔名與雜湊。
        let name =
            if RESOURCES.contains(&resource) { format!("scene-{resource}.png") } else { "scene.png".to_string() };
        if name != "scene.png" {
            std::fs::copy(dir.join("scene.png"), dir.join(&name)).unwrap();
        }
        entries.push(scene_entry(resource, &name, &scene_sha));
    }
    for resource in RESOURCES {
        entries.push(success_entry(&dir, &scene, &scene_sha, resource));
    }
    Fixture { dir, scene_sha, entries, scene }
}

/// 教會（14）的場景要有講者 131 的頭像：場景在 `offset` 的 480×480 裁切。
fn church_portrait(scene: &[u8]) -> ModernStoryPortraitFrame {
    let picture = Picture::from_nrgba(1920, 1200, scene);
    let offset = 0x576;
    ModernStoryPortraitFrame {
        image: Some(Arc::new(Picture::new_image(80, 80))),
        hd_image: Some(Arc::new(crop_picture(&picture, offset % 320 * 6, offset / 320 * 6, 480, 480))),
    }
}

fn load(f: &Fixture, entries: &[Value]) -> (Result<()>, ModernStoryPortraitSet) {
    let catalog = write_catalog(&f.dir, entries);
    let mut set =
        ModernStoryPortraitSet { portraits: BTreeMap::from([(131, church_portrait(&f.scene))]), ..Default::default() };
    let result = set.load_facility_art(&catalog, &f.dir);
    (result, set)
}

fn success_index(f: &Fixture, resource: i64) -> usize {
    f.entries
        .iter()
        .position(|e| e["role"] == "facility_success_portrait_hd_set" && e["source_resource"] == resource)
        .unwrap()
}

#[test]
fn success_shapes_match_native_lmi_entries() {
    assert_eq!(facility_success_shape(12), (5, 25, 17, 0x10bb, rect(253, 181, 385, 264)));
    assert_eq!(facility_success_shape(29), (1, 16, 19, 0x0f63, rect(278, 165, 397, 239)));
    assert_eq!(facility_success_shape(63), (7, 65, 31, 0x0e3c, rect(254, 202, 390, 293)));
    assert_eq!(facility_success_shape(14), (9, 3, 6, 0x0576, rect(156, 180, 192, 227)));
    assert_eq!(facility_success_shape(13), (0, 0, 0, 0, Rectangle::default()));
}

#[test]
fn success_bank_group_loads_atomically_with_scene_links() {
    let f = fixture("facility-success-group");
    let (result, set) = load(&f, &f.entries);
    result.unwrap();
    assert!(set.has_hd);
    assert_eq!(set.facility_success.keys().copied().collect::<Vec<_>>(), vec![12, 14, 29, 63]);
    for resource in RESOURCES {
        let (count, ..) = facility_success_shape(resource);
        let bank = &set.facility_success[&resource];
        assert_eq!(
            (bank.frames.len(), bank.pictures.len(), bank.digests.len(), bank.native.len()),
            (count as usize, count as usize, count as usize, count as usize)
        );
        assert_eq!(
            (bank.base_file.as_str(), bank.base_sha.as_str()),
            (format!("scene-{resource}.png").as_str(), f.scene_sha.as_str())
        );
        for (i, picture) in bank.pictures.iter().enumerate() {
            assert!(Arc::ptr_eq(bank.frames[i].hd_image.as_ref().unwrap(), picture));
            assert_eq!(bank.digests[i].as_slice(), <[u8; 32]>::from(Sha256::digest(&picture.pix)).as_slice());
            assert_eq!(bank.native[i].index, 23 + i as i64);
        }
        let scene = &set.facility_scenes[&resource];
        assert!(Arc::ptr_eq(bank.scene.as_ref().unwrap(), scene));
        assert!(Arc::ptr_eq(bank.scene_image.as_ref().unwrap(), &scene.image));
    }
    // 舊圖包沒有成功頭像組：照常載入。
    let legacy: Vec<_> =
        f.entries.iter().filter(|e| e["role"] != "facility_success_portrait_hd_set").cloned().collect();
    let (result, set) = load(&f, &legacy);
    result.unwrap();
    assert!(set.facility_success.is_empty() && set.facility_scenes.len() == 7);
}

#[test]
fn success_bank_group_rejects_partial_wrong_base_and_edits_outside_the_region() {
    let f = fixture("facility-success-faults");
    // 四個資源缺一個：整組拒收（Go：partial group admitted）。
    for resource in RESOURCES {
        let mut entries = f.entries.clone();
        entries.remove(success_index(&f, resource));
        let (result, set) = load(&f, &entries);
        assert!(result.is_err(), "partial group admitted without {resource}");
        assert!(set.facility_success.is_empty() && set.facility_scenes.is_empty(), "failed load left state");
    }
    // 頭像組的底圖不是場景的檔名或雜湊（Go：wrong base admitted）。
    for key in ["source_files", "source_sha256"] {
        let mut entries = f.entries.clone();
        entries[success_index(&f, 63)][key][0] = json!("not-the-base");
        assert!(load(&f, &entries).0.is_err(), "wrong base {key} admitted");
    }
    // 頭像組的底圖場景不在清冊裡。
    let mut entries = f.entries.clone();
    entries.retain(|e| !(e["role"] == "facility_scene_hd" && e["source_resource"] == 29));
    assert!(load(&f, &entries).0.is_err(), "missing base scene admitted");
    // 編輯範圍外改一個像素：拒收；範圍內與邊界像素：接受（`roi` 半開）。
    for resource in RESOURCES {
        let (_, _, _, _, roi) = facility_success_shape(resource);
        for (dx, dy, accepted) in [
            (roi.min.x, roi.min.y, true),
            (roi.max.x - 1, roi.max.y - 1, true),
            (roi.min.x - 1, roi.min.y, false),
            (roi.max.x, roi.max.y - 1, false),
            (roi.min.x, roi.max.y, false),
            (roi.min.x, roi.min.y - 1, false),
        ] {
            let mut frame = success_frame(&f.scene, resource, [200, 10, 5]);
            let at = ((dy * 480 + dx) * 4) as usize;
            frame[at] = frame[at].wrapping_add(77);
            let mut entries = f.entries.clone();
            let index = success_index(&f, resource);
            // 另寫新檔名，不動其他案例要用的原檔。
            let name = format!("tampered-{resource}-{dx}-{dy}.png");
            entries[index]["files"][0] = json!(name);
            entries[index]["frame_sha256"][0] = json!(write_file(&f.dir, &name, &encode_png(480, 480, &frame)));
            assert_eq!(load(&f, &entries).0.is_ok(), accepted, "resource {resource} pixel ({dx},{dy})");
        }
    }
}

#[test]
fn success_bank_loader_rejects_every_corrupt_declaration() {
    let f = fixture("facility-success-loader");
    let at = success_index(&f, 12);
    let base = f.entries[at].clone();
    let asset = |entry: &Value| -> ModernFacilityAsset {
        let mut entry = entry.clone();
        entry.as_object_mut().unwrap().remove("role");
        let mut asset: ModernFacilityAsset = serde_json::from_value(entry).unwrap();
        asset.role = "facility_success_portrait_hd_set".into();
        asset
    };
    let mut ok = ModernStoryPortraitSet::default();
    load_modern_facility_success_bank(&mut ok, &asset(&base), &f.dir).unwrap();
    assert!(ok.has_hd);
    let faults: [(&str, Box<dyn Fn(&mut Value)>); 17] = [
        ("resource", Box::new(|e| e["source_resource"] = json!(13))),
        ("metadata", Box::new(|e| e["source_metadata_sha256"] = json!("bad"))),
        ("status", Box::new(|e| e["status"] = json!("draft"))),
        ("contract", Box::new(|e| e["consumer_contract"] = json!("guessed"))),
        ("archive", Box::new(|e| e["source_archive"] = json!("FDOTHER"))),
        ("width", Box::new(|e| e["width"] = json!(481))),
        ("alpha", Box::new(|e| e["alpha_contract"] = json!("premultiplied"))),
        ("cycle", Box::new(|e| e["cycle_policy"] = json!("loop"))),
        ("layout", Box::new(|e| e["layout_policy"] = json!("free"))),
        ("count", Box::new(|e| e["frame_count"] = json!(4))),
        (
            "files",
            Box::new(|e| {
                e["files"].as_array_mut().unwrap().pop();
            }),
        ),
        (
            "sources",
            Box::new(|e| {
                e["source_files"] = json!(["only-one.png"]);
            }),
        ),
        ("master", Box::new(|e| e["master_file"] = json!("other.png"))),
        ("rect", Box::new(|e| e["native_source_rect"] = json!([0, 0, 80, 80]))),
        ("descriptor-index", Box::new(|e| e["native_lmi_frames"][2]["index"] = json!(99))),
        ("descriptor-size", Box::new(|e| e["native_lmi_frames"][0]["width"] = json!(26))),
        ("descriptor-hash", Box::new(|e| e["native_lmi_frames"][1]["pixels_sha256"] = json!("short"))),
    ];
    for (label, fault) in faults {
        let mut entry = base.clone();
        fault(&mut entry);
        let mut set = ModernStoryPortraitSet::default();
        assert!(load_modern_facility_success_bank(&mut set, &asset(&entry), &f.dir).is_err(), "accepted {label}");
        assert!(set.facility_success.is_empty(), "{label}");
    }
    // 檔案層級的錯誤：雜湊、路徑、重複的檔名、幾何、半透明。
    let rewrite = |label: &str, edit: &dyn Fn(&mut Value, &std::path::Path)| {
        let root = temp_dir("facility-success-file");
        for name in base["files"].as_array().unwrap() {
            std::fs::copy(f.dir.join(name.as_str().unwrap()), root.join(name.as_str().unwrap())).unwrap();
        }
        let mut entry = base.clone();
        edit(&mut entry, &root);
        let mut set = ModernStoryPortraitSet::default();
        assert!(load_modern_facility_success_bank(&mut set, &asset(&entry), &root).is_err(), "accepted {label}");
    };
    rewrite("hash", &|e, _| e["frame_sha256"][1] = json!("bad"));
    rewrite("path", &|e, _| e["files"][0] = json!("../success-12-0.png"));
    rewrite("not-png-name", &|e, _| e["files"][0] = json!("success-12-0.jpg"));
    rewrite("duplicate-name", &|e, _| e["files"][1] = e["files"][0].clone());
    rewrite("missing-file", &|e, root| {
        std::fs::remove_file(root.join("success-12-2.png")).unwrap();
    });
    rewrite("geometry", &|e, root| {
        e["frame_sha256"][0] = json!(write_file(root, "success-12-0.png", &flat_png(480, 479, [1, 2, 3])));
    });
    rewrite("translucent", &|e, root| {
        let mut pixels = [1, 2, 3, 255].repeat(480 * 480);
        pixels[3] = 254;
        e["frame_sha256"][0] = json!(write_file(root, "success-12-0.png", &encode_png(480, 480, &pixels)));
    });
    // 重複載入同一個資源。
    let mut twice = ok.clone();
    assert!(load_modern_facility_success_bank(&mut twice, &asset(&base), &f.dir).is_err());
    assert_eq!(twice, ok);
}

#[test]
fn success_patch_is_one_scaled_draw_with_white_delta() {
    let image = flat_picture(480, 480, [10, 20, 30]);
    let overlay = ModernHDOverlay {
        portrait: Some(ModernStoryPortraitFrame { image: None, hd_image: Some(image.clone()) }),
        rect: rect(156 / 3 * 2, 60, 316 / 3 * 2, 220),
        ..Default::default()
    };
    let draw = draw_modern_hd_facility_success_patch(&overlay, 0).unwrap();
    assert!(Arc::ptr_eq(&draw.image, &image));
    assert_eq!((draw.region, draw.origin, draw.add), (rect(0, 0, 480, 480), (overlay.rect.min.x as f64, 60.0), 0.0));
    // `ColorM.Translate(d, d, d, 0)`，`d = delta/63`，色階 0..255。
    assert_eq!(draw_modern_hd_facility_success_patch(&overlay, 63).unwrap().add, 255.0);
    assert_eq!(draw_modern_hd_facility_success_patch(&overlay, 21).unwrap().add, 85.0);
    assert_eq!(draw_modern_hd_facility_success_patch(&overlay, -3).unwrap().add, 0.0);
    // 沒有 HD 影像：不畫。
    assert!(draw_modern_hd_facility_success_patch(&ModernHDOverlay::default(), 5).is_none());
}

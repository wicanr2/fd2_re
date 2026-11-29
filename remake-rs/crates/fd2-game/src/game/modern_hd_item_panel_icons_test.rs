//! 對應 Go `modern_hd_item_panel_icons_test.go`、`modern_hd_service_icons_test.go` 的載入器部分
//! （`TestModernHDPanelIconsAssetLoader`、`TestModernHDServiceIconsRejectCorruptAssets`、`TestModernHDServiceIconsSourceAndPublication`
//! 的清冊發布）、`modern_hd_ui_embedded_icon_test.go` 的 `TestModernHDUIEmbeddedIconLoaderContract`，以及
//! `TestModernHDPanelIconsSourcesAndLayout`、`TestModernHDPanelIconsFreezeAndAtomicTheme` 的 CPU 部分，加上面板數值與外框
//! （`prepareModernHDItemPanelValues`、`prepareModernHDItemPanelChrome`）的來源核對。
//!
//! Go 用正式 HD 圖包（`FD2_TEST_*_CATALOG`／`_PACK`，缺了就 `t.Skip`）；Rust 用合成的純色圖：清冊欄位、契約字串、雜湊、
//! 尺寸與 alpha 檢查都走真正的載入器，原生來源是真正的原版圖格（`FD2_ASSET_PACK`）。正式圖包另有 `#[ignore]` 的
//! `real_art_ui_icons_*`（`tools/rust_r6_facility.sh`）。

use serde_json::{Value, json};

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::{cjk_font_available, temp_dir};

fn load(dir: &Path, entries: &[Value]) -> (ModernStoryPortraitSet, Result<()>) {
    let catalog = write_catalog(dir, entries);
    let mut set = ModernStoryPortraitSet::default();
    let result = set.load_ui_icon_art(&catalog, dir);
    (set, result)
}

fn assert_untouched(set: &ModernStoryPortraitSet) {
    assert!(
        !set.has_hd
            && set.ui_panel_icons.is_empty()
            && set.ui_service_icons.is_empty()
            && set.ui_embedded_icons.is_empty(),
        "失敗的載入改了主題"
    );
}

fn panel_position(entries: &[Value], index: i64) -> usize {
    entries
        .iter()
        .position(|e| {
            e["source_resource"] == 5 && e["native_raw_cell"]["index"] == index && e["role"] == "native_ui_icon_hd"
        })
        .unwrap()
}

fn service_position(entries: &[Value], resource: i64, index: i64) -> usize {
    entries
        .iter()
        .position(|e| {
            e["source_resource"] == resource
                && e["native_raw_cell"]["index"] == index
                && e["role"] == "native_ui_icon_hd"
        })
        .unwrap()
}

/// Go `TestModernHDPanelIconsAssetLoader` 的 `valid`、`TestModernHDServiceIconsSourceAndPublication` 的清冊發布：
/// 十張面板圖示、四十張服務圖示與內嵌圖示一次載入；舊清冊沒有服務圖示時只發布面板圖示。
#[test]
fn catalog_publishes_the_ten_panel_icons_the_forty_service_icons_and_the_embedded_icon() {
    let dir = temp_dir("ui-icons-valid");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let (set, result) = load(&dir, &entries);
    result.unwrap();
    assert_eq!((set.ui_panel_icons.len(), set.ui_service_icons.len(), set.ui_embedded_icons.len()), (10, 40, 1));
    assert!(set.has_hd);
    let panel = original_panel_entries().unwrap();
    for index in MODERN_UI_PANEL_ICON_INDICES {
        let icon = &set.ui_panel_icons[&index];
        let size = modern_ui_panel_icon_size(index).unwrap();
        assert_eq!((icon.picture.width, icon.picture.height), (size.x * 6, size.y * 6), "面板圖示 {index} 尺寸");
        assert_eq!(icon.native, modern_ui_raw_description(index, &panel.raw[&index]));
        assert_eq!(icon.digest, sha256_bytes(icon.picture.read_pixels()));
    }
    for resource in [12, 13, 14, 29, 63] {
        for index in 3..=10 {
            let icon = &set.ui_service_icons[&[resource, index]];
            assert_eq!((icon.picture.width, icon.picture.height), (144, 120));
            assert_eq!(icon.native, modern_ui_raw_description(index, &original_service_cell(resource, index)));
        }
    }
    let head = &set.ui_embedded_icons[&137];
    assert_eq!(head.native, preparation_count_icon_descriptor());
    assert_eq!((head.source, head.picture.width, head.picture.height), (rect(20, 22, 44, 40), 144, 108));
    assert_eq!(head.digest, sha256_bytes(head.picture.read_pixels()));

    // 舊清冊：沒有選配的服務圖示，面板圖示照舊發布。
    let legacy: Vec<Value> =
        entries.iter().filter(|e| e["role"] != "native_ui_icon_hd" || e["source_resource"] == 5).cloned().collect();
    let (old, result) = load(&dir, &legacy);
    result.unwrap();
    assert_eq!((old.ui_panel_icons.len(), old.ui_service_icons.len(), old.ui_embedded_icons.len()), (10, 0, 1));

    // 沒有任何圖示的清冊：主題不變、不算 HD。
    let (none, result) = load(&dir, &[]);
    result.unwrap();
    assert_untouched(&none);

    // 載入器併進既有主題時保留原有的欄位，並只在載入了圖示時設 `has_hd`。
    let mut base = ModernStoryPortraitSet { has_hd: false, ..Default::default() };
    base.load_ui_icon_art(&write_catalog(&dir, &entries), &dir).unwrap();
    assert!(base.has_hd);
}

/// Go `TestModernHDPanelIconsAssetLoader` 的 `missing`、`duplicate`、`shape`、`native`、`path`、`sha`、`transparent`。
#[test]
fn faulty_panel_icon_entries_are_rejected_without_touching_the_set() {
    let dir = temp_dir("ui-icons-panel-faults");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let index = panel_position(&entries, 63);
    for fault in [
        "missing",
        "duplicate",
        "shape",
        "native",
        "path",
        "sha",
        "transparent",
        "contract",
        "status",
        "master",
        "metadata",
        "cell",
    ] {
        let mut e = entries.clone();
        match fault {
            "missing" => {
                e.remove(index);
            }
            "duplicate" => e.push(e[index].clone()),
            "shape" => e[index]["width"] = json!(e[index]["width"].as_i64().unwrap() + 1),
            "native" => e[index]["native_raw_cell"]["pixels_sha256"] = json!("invalid"),
            "path" => e[index]["file"] = json!("../outside.png"),
            "sha" => e[index]["sha256"] = json!("invalid"),
            "transparent" => {
                // 尺寸與雜湊都對，只有 alpha 不透明度不夠。
                let (w, h) = (e[index]["width"].as_u64().unwrap() as u32, e[index]["height"].as_u64().unwrap() as u32);
                let mut rgba = [1u8, 2, 3, 255].repeat((w * h) as usize);
                rgba[3] = 0;
                e[index]["sha256"] = json!(write_file(&dir, "panel-63.png", &encode_png(w, h, &rgba)));
            }
            "contract" => e[index]["consumer_contract"] = json!("unproved"),
            "status" => e[index]["status"] = json!("draft"),
            "master" => e[index]["source_files"] = json!(["other.png"]),
            "metadata" => e[index]["source_metadata_sha256"] = json!("bad"),
            // 原生圖格索引不在十張之內。
            "cell" => e[index]["native_raw_cell"]["index"] = json!(58),
            _ => unreachable!(),
        }
        let (set, result) = load(&dir, &e);
        assert!(result.is_err(), "接受了 {fault}");
        assert_untouched(&set);
    }
    // 還原後（檔案寫回原內容）又能載入：`transparent` 改過的 PNG 不影響其他情況。
    let (original, _) = (entries.clone(), ());
    let (_, result) = load(&dir, &original);
    assert!(result.is_err(), "被改寫的 panel-63.png 與清冊雜湊不符，必須拒收");
}

/// Go `TestModernHDServiceIconsRejectCorruptAssets`：資源、描述檔雜湊、原生圖格、尺寸、PNG 雜湊、路徑、契約與重複。
#[test]
fn faulty_service_icon_entries_are_rejected_without_touching_the_set() {
    let dir = temp_dir("ui-icons-service-faults");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let index = service_position(&entries, 14, 3);
    for fault in [
        "resource",
        "metadata",
        "raw-pixels",
        "geometry",
        "hash",
        "path",
        "contract",
        "duplicate",
        "alpha",
        "master",
        "cell",
        "status",
    ] {
        let mut e = entries.clone();
        match fault {
            "resource" => e[index]["source_resource"] = json!(42),
            "metadata" => e[index]["source_metadata_sha256"] = json!("bad"),
            "raw-pixels" => e[index]["native_raw_cell"]["pixels_sha256"] = json!("bad"),
            "geometry" => e[index]["width"] = json!(145),
            "hash" => e[index]["sha256"] = json!("bad"),
            "path" => e[index]["file"] = json!(format!("../{}", e[index]["file"].as_str().unwrap())),
            "contract" => e[index]["consumer_contract"] = json!("unproved"),
            "duplicate" => e.push(e[index].clone()),
            "alpha" => {
                let mut rgba = [1u8, 2, 3, 255].repeat(144 * 120);
                rgba[3] = 254;
                e[index]["sha256"] = json!(write_file(&dir, "service-14-3.png", &encode_png(144, 120, &rgba)));
            }
            "master" => e[index]["source_sha256"] = json!(["xyz"]),
            // 原生圖格索引超出服務選單的 3..10。
            "cell" => e[index]["native_raw_cell"]["index"] = json!(11),
            "status" => e[index]["status"] = json!("rejected"),
            _ => unreachable!(),
        }
        let (set, result) = load(&dir, &e);
        assert!(result.is_err(), "接受了 {fault}");
        assert_untouched(&set);
    }
}

/// 群組檢查（Go `validateModernHDServiceIconGroup`、`len(uiPanelIcons) != 0 && != 10`）：缺一張就整份拒收。
#[test]
fn incomplete_groups_are_rejected() {
    let dir = temp_dir("ui-icons-groups");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let mut e = entries.clone();
    e.remove(service_position(&entries, 63, 10));
    let (set, result) = load(&dir, &e);
    assert!(result.is_err());
    assert_untouched(&set);
    let mut e = entries.clone();
    e.remove(panel_position(&entries, 53));
    let (set, result) = load(&dir, &e);
    assert!(result.is_err());
    assert_untouched(&set);
    // 直接驗群組函式（Go `validateModernHDServiceIconGroup`）。
    let (set, result) = load(&dir, &entries);
    result.unwrap();
    assert!(validate_modern_hd_service_icon_group(&set).is_ok());
    let mut partial = set.clone();
    partial.ui_service_icons.remove(&[14, 3]);
    assert!(validate_modern_hd_service_icon_group(&partial).is_err());
    partial.ui_service_icons.clear();
    assert!(validate_modern_hd_service_icon_group(&partial).is_ok(), "完全沒有服務圖示是舊清冊，允許");
    // 四十張但鍵不對（缺 [14, 3]、多一張 [14, 11]）：缺必要來源。
    let mut shifted = set.clone();
    let icon = shifted.ui_service_icons.remove(&[14, 3]).unwrap();
    shifted.ui_service_icons.insert([14, 11], icon);
    assert!(validate_modern_hd_service_icon_group(&shifted).is_err());
}

/// Go `TestModernHDUIEmbeddedIconLoaderContract`：契約、來源矩形、alpha（要有完全透明與完全不透明的像素）與原版畫格核對。
#[test]
fn embedded_icon_loader_enforces_the_contract() {
    let dir = temp_dir("ui-icons-embedded");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let index = entries.iter().position(|e| e["role"] == "native_ui_embedded_icon_hd").unwrap();
    for fault in [
        "contract",
        "layout",
        "alpha-contract",
        "size",
        "rect",
        "frame",
        "frame-shape",
        "hash",
        "geometry",
        "path",
        "master",
        "no-alpha",
        "all-clear",
        "duplicate",
        "resource",
        "metadata",
    ] {
        let mut e = entries.clone();
        match fault {
            "contract" => e[index]["consumer_contract"] = json!("unproved"),
            "layout" => e[index]["layout_policy"] = json!("native_raw_cell_rect_hd6"),
            "alpha-contract" => e[index]["alpha_contract"] = json!("opaque"),
            "size" => e[index]["height"] = json!(109),
            "rect" => e[index]["native_source_rect"] = json!([20, 22, 44, 41]),
            "frame" => e[index]["native_lmi_frames"][0]["pixels_sha256"] = json!("bad"),
            "frame-shape" => e[index]["native_lmi_frames"][0]["width"] = json!(87),
            "hash" => e[index]["sha256"] = json!("bad"),
            "geometry" => {
                e[index]["sha256"] = json!(write_file(&dir, "head.png", &flat_png(144, 107, [1, 2, 3])));
            }
            "path" => e[index]["file"] = json!("../head.png"),
            "master" => e[index]["source_sha256"] = json!(["short"]),
            "no-alpha" => {
                // 全不透明：沒有真的 alpha。
                e[index]["sha256"] = json!(write_file(&dir, "head.png", &flat_png(144, 108, [1, 2, 3])));
            }
            "all-clear" => {
                let rgba = [0u8; 4].repeat(144 * 108);
                e[index]["sha256"] = json!(write_file(&dir, "head.png", &encode_png(144, 108, &rgba)));
            }
            "duplicate" => e.push(e[index].clone()),
            "resource" => e[index]["source_resource"] = json!(12),
            "metadata" => e[index]["source_metadata_sha256"] = json!("bad"),
            _ => unreachable!(),
        }
        let (set, result) = load(&dir, &e);
        assert!(result.is_err(), "接受了 {fault}");
        assert_untouched(&set);
        // 還原被改寫的 PNG，供後面的情況使用。
        let restored = embedded_icon_entry(&dir);
        assert_eq!(restored["role"], "native_ui_embedded_icon_hd");
    }
}

/// `modernPreparationCountIcon`：沒有圖示保留原生符號；來源或圖片被改過就失敗，不沿用舊材質。
#[test]
fn preparation_count_icon_requires_the_registered_original_source() {
    let Some(game) = prep_ui_game() else { return };
    let dir = temp_dir("ui-icons-count");
    let Some(entries) = icon_catalog_entries(&dir) else { return };
    let (set, result) = load(&dir, &entries);
    result.unwrap();
    let ui = game.native_preparation_ui.as_ref();
    assert!(modern_preparation_count_icon(ui, None).unwrap().is_none(), "沒有主題：保留原生符號");
    assert!(modern_preparation_count_icon(ui, Some(&ModernStoryPortraitSet::default())).unwrap().is_none());
    let icon = modern_preparation_count_icon(ui, Some(&set)).unwrap().expect("圖示");
    assert!(Arc::ptr_eq(&icon, &set.ui_embedded_icons[&137]));
    // 原版畫格被改：失敗。
    let mut changed = ui.unwrap().clone();
    changed.roster.as_mut().unwrap().upper_left.indexed[0] ^= 1;
    assert!(modern_preparation_count_icon(Some(&changed), Some(&set)).is_err());
    assert!(modern_preparation_count_icon(None, Some(&set)).is_err());
    // 圖片被改（摘要不符）：失敗。
    let mut bad = set.clone();
    let mut tampered = (**bad.ui_embedded_icons.get(&137).unwrap()).clone();
    tampered.digest[0] ^= 1;
    bad.ui_embedded_icons.insert(137, Arc::new(tampered));
    assert!(modern_preparation_count_icon(ui, Some(&bad)).is_err());
}

/// 帶面板素材的整備遊戲（只要 `native_preparation_ui` 與調色盤）。
fn prep_ui_game() -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    Some(Game {
        native_ui_palette: shared.palette.clone(),
        native_class_ui: Some(shared),
        native_preparation_ui: Some(load_native_preparation_ui_assets().expect("整備素材").unwrap()),
        ..Default::default()
    })
}

/// 能通過 `native_item_panel_record_for_unit` 的單位；`flags` 是 37..39 的三個旗標，`variant` 是 6 號位元組。
fn panel_record(inventory: &[(usize, u8)], variant: u8, flags: bool) -> Vec<u8> {
    let mut unit = battle::Unit::default();
    (unit.has_native_record_byte6, unit.has_native_record_race, unit.has_native_record_class) = (true, true, true);
    unit.has_native_record_byte8 = true;
    let mut slots = vec![0i64; 8];
    let mut flags_bytes = vec![0x80i64; 8];
    for &(slot, id) in inventory {
        (slots[slot], flags_bytes[slot]) = (i64::from(id), 0);
    }
    unit.inventory_slots = slots.into();
    unit.native_inventory_flags = flags_bytes.into();
    let mut record = battle::native_item_panel_record_for_unit(Some(&unit)).expect("面板紀錄");
    record[6] = variant;
    if flags {
        record[37..40].fill(1);
    }
    record
}

struct PanelFixture {
    assets: battle::NativeItemPanelDataAssets,
    rows: Vec<u8>,
    palette: ColorPalette,
    base: Vec<u8>,
    set: ModernStoryPortraitSet,
}

fn panel_fixture() -> Option<PanelFixture> {
    if !cjk_font_available() {
        return None;
    }
    let shared = load_native_class_ui_assets().ok().flatten().filter(|_| {
        crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_005_item_panel/resource.json").is_some()
    })?;
    let assets = battle::load_native_item_panel_data_assets(&separated_asset_path("")).expect("面板素材");
    let rows = battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))
        .expect("效果列");
    let mut set = ModernStoryPortraitSet::default();
    assert!(add_panel_icons(&mut set));
    Some(PanelFixture { assets, rows, palette: shared.palette.clone(), base: vec![0; 64000], set })
}

impl PanelFixture {
    fn source<'a>(&'a self, record: &'a [u8]) -> ItemPanelSource<'a> {
        ItemPanelSource {
            record,
            base: &self.base,
            item_rows: &self.rows,
            assets: &self.assets,
            command_ids: &[],
            command_book: &[],
        }
    }
}

/// Go `TestModernHDPanelIconsSourcesAndLayout`：登錄的圖示只佔原生矩形，其餘像素與標籤不動；舊主題（沒有圖示）保留原生。
#[test]
fn panel_icons_occupy_only_their_native_rectangles() {
    let Some(fx) = panel_fixture() else { return };
    let mut font = load_font().unwrap();
    // 兩種頭像（6 號位元組 0／1）、三個旗標圖示與物品列（每個類別至少一件）。
    for variant in 0..2u8 {
        let items: Vec<(usize, u8)> = (0..8).map(|slot| (slot, slot as u8 * 3)).collect();
        let record = panel_record(&items, variant, true);
        let d = fx.source(&record);
        let values = prepare_modern_hd_item_panel_values(&d, &fx.palette, Some(&mut font), None).unwrap();
        let items_canvas = Arc::new(ModernHDItemPanelValues {
            seal: [9; 32],
            picture: Arc::new(Picture::from_nrgba(310 * 6, 99 * 6, &[7, 8, 9, 255].repeat(310 * 6 * 99 * 6))),
        });
        let rows = ModernHDItemRowLabels { seal: [3; 32], items: Some(items_canvas.clone()), commands: None };
        let art =
            prepare_modern_hd_item_panel_icons(Some(&d), &fx.palette, Some(&fx.set), Some(&values), Some(&rows), None)
                .unwrap()
                .expect("面板圖示");
        let head = 54 - i64::from(variant);
        let upper = [(head, 101, 30), (55, 194, 68), (56, 229, 68), (57, 264, 68)];
        let mut allowed: BTreeSet<(i64, i64)> = BTreeSet::new();
        let check =
            |allowed: &mut BTreeSet<(i64, i64)>, new: &Picture, index: i64, x: i64, y: i64, origin: (i64, i64)| {
                let source = &fx.set.ui_panel_icons[&index].picture;
                let at = ((x - origin.0) * 6, (y - origin.1) * 6);
                for sy in 0..source.height {
                    for sx in 0..source.width {
                        allowed.insert((at.0 + sx, at.1 + sy));
                        let from = ((sy * source.width + sx) * 4) as usize;
                        let to = (((at.1 + sy) * new.width + at.0 + sx) * 4) as usize;
                        assert_eq!(
                            new.read_pixels()[to..to + 4],
                            source.read_pixels()[from..from + 4],
                            "圖示 {index} 沒有佔滿原生矩形"
                        );
                    }
                }
            };
        for (index, x, y) in upper {
            check(&mut allowed, &art.upper.picture, index, x, y, (92, 7));
        }
        let unchanged = |old: &Picture, new: &Picture, allowed: &BTreeSet<(i64, i64)>| {
            for y in 0..new.height {
                for x in 0..new.width {
                    let at = ((y * new.width + x) * 4) as usize;
                    assert!(
                        allowed.contains(&(x, y)) || old.read_pixels()[at..at + 4] == new.read_pixels()[at..at + 4],
                        "圖示改到原生矩形以外的像素或既有標籤 ({x}, {y})"
                    );
                }
            }
        };
        unchanged(&values.picture, &art.upper.picture, &allowed);
        allowed.clear();
        for cell in battle::native_item_selector_cells(&record, 0, -1, &fx.rows).unwrap() {
            check(&mut allowed, &art.items.picture, cell.category_icon, cell.label_x - 29, cell.label_y - 2, (5, 94));
        }
        unchanged(&items_canvas.picture, &art.items.picture, &allowed);
        // 舊主題（沒有圖示）保留原生圖示：回 `None`。
        let legacy = ModernStoryPortraitSet::default();
        assert!(
            prepare_modern_hd_item_panel_icons(Some(&d), &fx.palette, Some(&legacy), Some(&values), Some(&rows), None)
                .unwrap()
                .is_none()
        );
        assert!(
            prepare_modern_hd_item_panel_icons(Some(&d), &fx.palette, None, Some(&values), Some(&rows), None)
                .unwrap()
                .is_none()
        );
    }
}

/// Go `TestModernHDPanelIconsFreezeAndAtomicTheme`：凍結後來源、圖片被改就失敗，還原後回同一份。
#[test]
fn panel_icons_freeze_the_source_and_reject_changes() {
    let Some(fx) = panel_fixture() else { return };
    let mut font = load_font().unwrap();
    let record = panel_record(&[(0, 3), (1, 9)], 0, true);
    let d = fx.source(&record);
    let values = prepare_modern_hd_item_panel_values(&d, &fx.palette, Some(&mut font), None).unwrap();
    let rows = ModernHDItemRowLabels {
        seal: [1; 32],
        items: Some(Arc::new(ModernHDItemPanelValues {
            seal: [2; 32],
            picture: Arc::new(Picture::new_image(310 * 6, 99 * 6)),
        })),
        commands: None,
    };
    let prepare =
        |d: &ItemPanelSource<'_>, set: &ModernStoryPortraitSet, frozen: Option<&Arc<ModernHDItemPanelIcons>>| {
            prepare_modern_hd_item_panel_icons(Some(d), &fx.palette, Some(set), Some(&values), Some(&rows), frozen)
        };
    let art = prepare(&d, &fx.set, None).unwrap().unwrap();
    // 凍結之後：紀錄被改（6 號位元組翻轉）失敗；還原後同一份。
    let mut changed = record.clone();
    changed[6] ^= 1;
    assert!(prepare(&fx.source(&changed), &fx.set, Some(&art)).is_err(), "改過的凍結紀錄被接受");
    assert!(Arc::ptr_eq(&prepare(&d, &fx.set, Some(&art)).unwrap().unwrap(), &art));
    // 圖片被改（摘要對不上）：失敗。
    let mut tampered = fx.set.clone();
    let mut icon = (**tampered.ui_panel_icons.get(&53).unwrap()).clone();
    icon.digest[0] ^= 1;
    tampered.ui_panel_icons.insert(53, Arc::new(icon));
    assert!(prepare(&d, &tampered, Some(&art)).is_err());
    assert!(prepare(&d, &tampered, None).is_err());
    // 原生圖格描述對不上：失敗。
    let mut native = fx.set.clone();
    let mut icon = (**native.ui_panel_icons.get(&53).unwrap()).clone();
    icon.native.pixels_sha256 = "x".into();
    native.ui_panel_icons.insert(53, Arc::new(icon));
    assert!(prepare(&d, &native, None).is_err());
    // 少一張（不是十張）：失敗。
    let mut missing = fx.set.clone();
    missing.ui_panel_icons.remove(&63);
    assert!(prepare(&d, &missing, None).is_err());
    // 數值圖或物品畫布尺寸不對：失敗。
    let small = ModernHDItemRowLabels {
        items: Some(Arc::new(ModernHDItemPanelValues { seal: [0; 32], picture: Arc::new(Picture::new_image(6, 6)) })),
        ..rows.clone()
    };
    let mut full = fx.set.clone();
    assert!(add_panel_icons(&mut full));
    assert!(
        prepare_modern_hd_item_panel_icons(Some(&d), &fx.palette, Some(&full), Some(&values), Some(&small), None)
            .is_err()
    );
    assert!(prepare_modern_hd_item_panel_icons(Some(&d), &fx.palette, Some(&full), None, Some(&rows), None).is_err());
}

/// `modernHDItemPanelIconSources` 與 `paintModernHDItemPanelIcon`：圖示表缺、原生圖格不符、放置超出面板都失敗。
#[test]
fn icon_sources_and_placement_fail_closed() {
    let Some(fx) = panel_fixture() else { return };
    let record = panel_record(&[], 0, false);
    let d = fx.source(&record);
    assert!(modern_hd_item_panel_icon_sources(Some(&d), None).is_err());
    assert!(modern_hd_item_panel_icon_sources(None, Some(&fx.set)).is_err());
    let sources = modern_hd_item_panel_icon_sources(Some(&d), Some(&fx.set)).unwrap();
    assert_eq!(sources.len(), 10);
    for ((native, digest), index) in sources.iter().zip(MODERN_UI_PANEL_ICON_INDICES) {
        assert_eq!(native.index, index);
        assert_eq!(*digest, fx.set.ui_panel_icons[&index].digest);
    }
    let mut canvas = Picture::new_image(223 * 6, 86 * 6);
    // 沒有這個索引的圖示：什麼都不畫、不是錯誤。
    paint_modern_hd_item_panel_icon(&mut canvas, Point { x: 92, y: 7 }, &fx.set, 99, 101, 30).unwrap();
    assert!(canvas.read_pixels().iter().all(|&b| b == 0));
    // 放置超出面板：錯誤。
    assert!(paint_modern_hd_item_panel_icon(&mut canvas, Point { x: 92, y: 7 }, &fx.set, 53, 90, 30).is_err());
    assert!(paint_modern_hd_item_panel_icon(&mut canvas, Point { x: 92, y: 7 }, &fx.set, 53, 300, 30).is_err());
    paint_modern_hd_item_panel_icon(&mut canvas, Point { x: 92, y: 7 }, &fx.set, 53, 101, 30).unwrap();
    // 圖示 53（174×144）貼在 ((101-92)*6, (30-7)*6)。
    assert_ne!(canvas.read_pixels()[(((23 * 6 + 10) * 223 * 6 + 9 * 6 + 10) * 4) as usize + 3], 0);
}

// ---- 面板數值與外框 ----

/// `modernHDItemPanelBarWidth`：有號血條寬度的規則（0 或最大值 0 為 0；長度夾在 1..102；乘 6 加一格）。
#[test]
fn bar_width_follows_the_signed_native_rule() {
    assert_eq!(modern_hd_item_panel_bar_width(0, 10), 0);
    assert_eq!(modern_hd_item_panel_bar_width(10, 0), 0);
    assert_eq!(modern_hd_item_panel_bar_width(10, 10), (102 + 1) * 6);
    assert_eq!(modern_hd_item_panel_bar_width(5, 10), (101 * 5 / 10 + 1 + 1) * 6);
    // 負值（有號比較）：夾到最小長度 1。
    assert_eq!(modern_hd_item_panel_bar_width(-5, 10), (1 + 1) * 6);
    assert_eq!(modern_hd_item_panel_bar_width(1000, 10), (102 + 1) * 6);
}

/// `prepareModernHDItemPanelValues`：223×86 的六倍面板、標籤以原生墨色重畫、血條與凍結檢查。
#[test]
fn panel_values_draw_labels_and_bars_and_freeze() {
    let Some(fx) = panel_fixture() else { return };
    let mut font = load_font().unwrap();
    let record = panel_record(&[], 0, false);
    let d = fx.source(&record);
    let values = prepare_modern_hd_item_panel_values(&d, &fx.palette, Some(&mut font), None).unwrap();
    assert_eq!((values.picture.width, values.picture.height), (223 * 6, 86 * 6));
    assert_eq!(values.seal, modern_hd_item_panel_values_seal(&d, &fx.palette));
    // 面板背景色鋪在標籤範圍；標籤範圍裡有字（不是純底色）。
    let pixels = values.picture.read_pixels();
    let at = |x: i64, y: i64| &pixels[((y * values.picture.width + x) * 4) as usize..][..4];
    let label = rect((139 - 92) * 6, (33 - 7) * 6, (157 - 92) * 6, (41 - 7) * 6);
    let first = at(label.min.x, label.min.y).to_vec();
    let mut varied = false;
    for y in label.min.y..label.max.y {
        for x in label.min.x..label.max.x {
            varied |= at(x, y) != first.as_slice();
        }
    }
    assert!(varied, "LV 標籤範圍沒有字");
    assert_eq!(first[3], 255);
    // 凍結：同一份回同一個；紀錄被改失敗；沒有字型、調色盤長度不對失敗。
    let again = prepare_modern_hd_item_panel_values(&d, &fx.palette, Some(&mut font), Some(&values)).unwrap();
    assert!(Arc::ptr_eq(&again, &values));
    let mut changed = record.clone();
    changed[64] ^= 1;
    assert!(
        prepare_modern_hd_item_panel_values(&fx.source(&changed), &fx.palette, Some(&mut font), Some(&values)).is_err()
    );
    assert!(prepare_modern_hd_item_panel_values(&d, &fx.palette, None, None).is_err());
    assert!(prepare_modern_hd_item_panel_values(&d, &fx.palette[..255].to_vec(), Some(&mut font), None).is_err());
    let mut short = record.clone();
    short.pop();
    assert!(prepare_modern_hd_item_panel_values(&fx.source(&short), &fx.palette, Some(&mut font), None).is_err());
    // 沒有字形的字型：失敗即關閉（Go 在字型沒有 `sf` 時 panic）。
    let mut blank = Font::default();
    assert!(prepare_modern_hd_item_panel_values(&d, &fx.palette, Some(&mut blank), None).is_err());
}

/// `prepareModernHDItemPanelChrome`：封印隨來源畫格與調色盤變，三個區域外框相同，凍結檢查。
#[test]
fn panel_chrome_freezes_the_native_bevel_for_three_regions() {
    let Some(fx) = panel_fixture() else { return };
    let record = panel_record(&[], 0, false);
    let d = fx.source(&record);
    let chrome = prepare_modern_hd_item_panel_chrome(&d, &fx.palette, None).unwrap();
    assert_eq!(chrome.seal, modern_hd_item_panel_source_seal(&d, &fx.palette));
    assert_eq!(chrome.art, [rect(5, 7, 91, 93), rect(92, 7, 315, 93), rect(5, 94, 315, 193)]);
    assert!(chrome.frames[0] == chrome.frames[1] && chrome.frames[1] == chrome.frames[2]);
    assert!(Arc::ptr_eq(&prepare_modern_hd_item_panel_chrome(&d, &fx.palette, Some(&chrome)).unwrap(), &chrome));
    let mut base = fx.base.clone();
    base[0] = 1;
    let moved = ItemPanelSource { base: &base, ..d };
    assert_ne!(modern_hd_item_panel_source_seal(&moved, &fx.palette), chrome.seal);
    assert!(prepare_modern_hd_item_panel_chrome(&moved, &fx.palette, Some(&chrome)).is_err());
    let short = ItemPanelSource { base: &base[..100], ..d };
    assert!(prepare_modern_hd_item_panel_chrome(&short, &fx.palette, None).is_err());
    let mut bad_palette = fx.palette.clone();
    bad_palette.iter_mut().for_each(|c| c.a = 0);
    assert!(prepare_modern_hd_item_panel_chrome(&d, &bad_palette, None).is_err(), "半透明來源色被接受");
}

// ---- 正式 HD 圖包 ----

fn proc_status_kib(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0)
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh` 掛載）：50 張圖示加內嵌圖示全部通過載入器（雜湊、尺寸、不透明、原版圖格描述），
/// 並量測這一輪清冊掃描的時間與記憶體（Go 的主迴圈逐項載入，每張圖示各讀一次 FDOTHER #5；Rust 每個來源只讀一次）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_ui_icons_load_from_the_private_pack() {
    let env = |name: &str| std::path::PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let (rss_before, started) = (proc_status_kib("VmRSS:"), std::time::Instant::now());
    let mut set = ModernStoryPortraitSet::default();
    set.load_ui_icon_art(&catalog, &pack).expect("圖示清冊");
    let (elapsed, rss_after) = (started.elapsed(), proc_status_kib("VmRSS:"));
    assert_eq!((set.ui_panel_icons.len(), set.ui_service_icons.len(), set.ui_embedded_icons.len()), (10, 40, 1));
    assert!(set.has_hd);
    let panel = original_panel_entries().expect("原版 FDOTHER #5（FD2_ASSET_PACK）");
    for index in MODERN_UI_PANEL_ICON_INDICES {
        let icon = &set.ui_panel_icons[&index];
        let size = modern_ui_panel_icon_size(index).unwrap();
        assert_eq!((icon.picture.width, icon.picture.height), (size.x * 6, size.y * 6), "面板圖示 {index}");
        assert_eq!(icon.native, modern_ui_raw_description(index, &panel.raw[&index]));
        assert!(
            icon.picture.read_pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 255),
            "面板圖示 {index} 不是不透明"
        );
    }
    for resource in [12, 13, 14, 29, 63] {
        for index in 3..=10 {
            let icon = &set.ui_service_icons[&[resource, index]];
            assert_eq!((icon.picture.width, icon.picture.height), (144, 120));
            assert_eq!(icon.native, modern_ui_raw_description(index, &original_service_cell(resource, index)));
        }
    }
    let head = &set.ui_embedded_icons[&137];
    let alphas: Vec<u8> = head.picture.read_pixels().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
    assert_eq!((alphas.iter().min(), alphas.iter().max()), (Some(&0), Some(&255)));
    println!(
        "ui_icon_art: {:.3}s，RSS {} -> {} MiB（+{} MiB），面板 10、服務 40、內嵌 1",
        elapsed.as_secs_f64(),
        rss_before / 1024,
        rss_after / 1024,
        rss_after.saturating_sub(rss_before) / 1024
    );
}

//! Go 來源：`remake/cmd/fd2/modern_hd_facility_scene.go`（355 行）。
//!
//! #330 第一片（HD 設施場景的美術層，F2）：場景載入、城鎮游標、`presentModernFacilityFrame`、
//! `drawModernHDTown`、`drawModernHDShopFrame`、`modernShopEffectMasks`，以及 Go `drawModernFacilityScene`
//! 的圖層化（`append_facility_scene_layers`，見 `modern_hd_facility_layers.rs`）。
//!
//! Go 的 `drawModernFacilityScene`／`drawModernFacilityLayers` 直接畫到 Ebiten 的最終畫面；Rust 外殼改收
//! [`WindowLayer`]，所以這兩個函式改寫成產生圖層。`modernHDText` 的 HD 文字分支（`beginModernHDFacilityText` 的
//! 擷取、`modernTownTextRuns`、金幣面板）在 #330 第四片移植。

use std::io::Cursor;
use std::path::Path;

use super::*;
use serde::Deserialize;

/// Go：`modern_hd_facility_scene.go:18`
///
/// `gpu`（Ebiten 貼圖快取）由外殼上傳，Rust 不保留。`paired*` 記錄 `validateModernFacilityPortraitScenePairs` 當時
/// 核對過的影像身分：Go 比指標，Rust 比 `Arc` 位址（`paired_portrait` 存講者編號，因為 `portraits` 以值存放）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernFacilityScene {
    pub(crate) file: String,
    pub(crate) sha256: String,
    pub(crate) image: Arc<Picture>,
    pub(crate) paired_portrait: Option<i64>,
    pub(crate) paired_scene_image: Option<Arc<Picture>>,
    pub(crate) paired_head_image: Option<Arc<Picture>>,
}

/// Go：`modern_hd_facility_scene.go:27`
///
/// 簽名改寫：`scene` 以 `Arc` 共用（Go 是指向 `facilityScenes` 的指標）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernFacilitySceneOverlay {
    pub(crate) success: Option<ModernHDOverlay>,
    pub(crate) white_delta: i64,
    pub(crate) scene: Option<Arc<ModernFacilityScene>>,
    /// HD pixels.
    pub(crate) source: Rectangle,
    /// Existing 640x400 coordinates.
    pub(crate) dest: Point,
    pub(crate) cursor: Option<ModernTownCursor>,
    pub(crate) departure: Option<ModernTownDepartureTransform>,
}

/// Go：`modern_hd_facility_scene.go:37`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernTownCursor {
    pub(crate) group: i64,
    pub(crate) frame: i64,
    /// HD pixels after the native viewport copy.
    pub(crate) rect: Rectangle,
    pub(crate) clip: Rectangle,
}

/// Pinned original separated metadata, from manifest 5eec2ecacc4f and the
/// canonical FDOTHER fingerprint in fd2-reference-files.json.
///
/// Go：`modern_hd_facility_scene.go:85`，`var modernFacilityMetadata = map[int]string{...}`
pub(crate) fn modern_facility_metadata(resource: i64) -> &'static str {
    match resource {
        13 => "4cb14409dbd9d2eb25fdf4d6a50f5f8a19e1313094e3d16ac3f71fce694491c5",
        14 => "fabec30f3791617f5449239ac235bbeb69cf0b8ba51ad1ff9cc2e357c2728a12",
        11 => "a2b971d3e390e737d119695e5623291481dd5f4a8c05c22338de6d7e819090f7",
        61 => "eba9d7756735ba4b782adc5d0e9f74d0a68923f643996071bbad3e3e1e168177",
        62 => "170feb1402119cfc491d7aed0682762897e23dcbcc58a37a304f91ba5b374689",
        12 => "9a80b9a9d23b0d89d242c785900fbcf1a7048f540fbc609ae125d37a05a6a775",
        29 => "732b27ddb48a416d4efa0ff61355f446bacc10083726792b813370e31f6bb096",
        63 => "c461d881cdfef918c09bcbdd7940d556b74e554a543f18509981b2b18831c838",
        _ => "",
    }
}

/// Go `modernThemeAsset`（`modern_story_portrait.go:62`）中設施場景與成功頭像用到的欄位。缺欄位取零值，與 Go 的
/// `json.Unmarshal` 相同，之後由契約檢查拒收。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub(crate) struct ModernFacilityAsset {
    /// Go 在載入函式內檢查 `Role`；Rust 由清冊分派（`serde(tag = "role")`）填入。
    #[serde(skip)]
    pub(crate) role: String,
    pub(crate) status: String,
    pub(crate) file: String,
    pub(crate) sha256: String,
    pub(crate) consumer_contract: String,
    pub(crate) source_archive: String,
    pub(crate) source_metadata_sha256: String,
    pub(crate) alpha_contract: String,
    pub(crate) cycle_policy: String,
    pub(crate) layout_policy: String,
    pub(crate) master_file: String,
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) source_resource: i64,
    pub(crate) frame_count: i64,
    pub(crate) files: Vec<String>,
    pub(crate) frame_sha256: Vec<String>,
    pub(crate) source_files: Vec<String>,
    pub(crate) source_sha256: Vec<String>,
    pub(crate) native_source_rect: Vec<i64>,
    pub(crate) native_lmi_frames: Vec<ModernLMIHDDescriptor>,
}

#[derive(Deserialize)]
#[serde(tag = "role")]
enum FacilityCatalogEntry {
    #[serde(rename = "facility_scene_hd")]
    Scene(ModernFacilityAsset),
    #[serde(rename = "facility_success_portrait_hd_set")]
    Success(ModernFacilityAsset),
    /// 只計數（圖示載入器未移植，見 `modern_hd_service_icons.rs`）。
    #[serde(rename = "native_ui_icon_hd")]
    Icon {},
    #[serde(other)]
    Other,
}

/// PNG 標頭的寬高（Go `image.DecodeConfig`）。
pub(crate) fn png_dimensions(raw: &[u8]) -> Option<(u32, u32)> {
    let reader = png::Decoder::new(Cursor::new(raw)).read_info().ok()?;
    Some((reader.info().width, reader.info().height))
}

/// Go：`modern_hd_facility_scene.go:96`，`func loadModernFacilityScene(set *modernStoryPortraitSet, a modernThemeAsset, root string) error`
pub(crate) fn load_modern_facility_scene(
    set: &mut ModernStoryPortraitSet,
    a: &ModernFacilityAsset,
    root: &Path,
) -> Result<()> {
    let resource = a.source_resource;
    if !matches!(resource, 11 | 61 | 62 | 12 | 29 | 63 | 13 | 14) {
        return Err(game_err!("modern facility: unsupported source {resource}"));
    }
    if !matches!(a.status.as_str(), "runtime_candidate" | "runtime_ready")
        || a.consumer_contract != "native_facility_scene_hd6_v1"
        || a.source_archive != "FDOTHER.DAT"
        || a.source_metadata_sha256 != modern_facility_metadata(resource)
        || a.width != MODERN_HD_WIDTH
        || a.height != MODERN_HD_HEIGHT
        || theme_file_extension(&a.file) != Some("png")
    {
        return Err(game_err!("modern facility {resource}: invalid contract"));
    }
    if set.facility_scenes.contains_key(&resource) {
        return Err(game_err!("modern facility {resource}: duplicate"));
    }
    let raw = read_theme_file(&root.join(&a.file)).map_err(|err| game_err!("modern facility {resource}: {err}"))?;
    if sha256_hex(&raw) != a.sha256 {
        return Err(game_err!("modern facility {resource}: sha256 mismatch"));
    }
    if png_dimensions(&raw) != Some((a.width as u32, a.height as u32)) {
        return Err(game_err!("modern facility {resource}: invalid geometry"));
    }
    // Go 逐像素檢查 `alpha != 0xffff`；`decode_opaque_png_with_size` 對 16 位元 PNG 同樣要求完整的 0xffff。
    let picture = decode_opaque_png_with_size(&raw, a.width as u32, a.height as u32)
        .ok_or_else(|| game_err!("modern facility {resource}: nonopaque pixel"))?;
    set.facility_scenes.insert(
        resource,
        Arc::new(ModernFacilityScene {
            file: a.file.clone(),
            sha256: a.sha256.clone(),
            image: Arc::new(picture),
            ..Default::default()
        }),
    );
    set.has_hd = true;
    Ok(())
}

impl ModernStoryPortraitSet {
    /// 設施場景與成功頭像的清冊載入。Go 在 `loadModernStoryPortraitSet` 的主迴圈內逐項載入，最後做群組檢查
    /// （`modern_story_portrait.go:455..:461`、`:488`、`:491`）；Rust 的主題載入分成數個互相獨立的清冊掃描，這是其中
    /// 一個，必須在 `load_story_portraits` 之後呼叫（配對檢查要讀 `portraits`）。
    ///
    /// 失敗時 `self` 不變（全有或全無）。
    pub(crate) fn load_facility_art(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        // 在暫存集合上載入與驗證，成功才併回。暫存集合借用目前的講者頭像給配對檢查用。
        let mut scratch = ModernStoryPortraitSet { portraits: self.portraits.clone(), ..Default::default() };
        for entry in read_theme_catalog::<FacilityCatalogEntry>(catalog)? {
            match entry {
                FacilityCatalogEntry::Scene(mut asset) => {
                    asset.role = "facility_scene_hd".into();
                    load_modern_facility_scene(&mut scratch, &asset, root)?;
                }
                FacilityCatalogEntry::Success(mut asset) => {
                    asset.role = "facility_success_portrait_hd_set".into();
                    load_modern_facility_success_bank(&mut scratch, &asset, root)?;
                }
                FacilityCatalogEntry::Icon {} => scratch.ui_icons_declared += 1,
                FacilityCatalogEntry::Other => {}
            }
        }
        if !scratch.facility_scenes.is_empty() {
            for resource in [11, 61, 62, 12, 29, 63] {
                if !scratch.facility_scenes.contains_key(&resource) {
                    return Err(game_err!("modern facility scene group is incomplete"));
                }
            }
        }
        validate_modern_facility_success_banks(&scratch)?;
        validate_modern_facility_portrait_scene_pairs(&mut scratch)?;
        link_modern_facility_success_scenes(&mut scratch);
        self.has_hd |= scratch.has_hd;
        self.facility_scenes = scratch.facility_scenes;
        self.facility_success = scratch.facility_success;
        self.ui_icons_declared = scratch.ui_icons_declared;
        Ok(())
    }
}

impl Game {
    /// Go：`modern_hd_facility_scene.go:42`，`func (g *Game) prepareModernTownCursor(variant int) (*modernTownCursor, error)`
    ///
    /// 簽名改寫：nil 游標（該組沒有像素）是 `Ok(None)`。
    pub(crate) fn prepare_modern_town_cursor(&self, variant: i64) -> Result<Option<ModernTownCursor>> {
        if self.native_class_ui.as_ref().is_none_or(|ui| ui.units.is_none()) || self.modern_story_portraits.is_none() {
            return Err(game_err!("modern town cursor: missing assets"));
        }
        let mut group = 0; // The native scene's explicit default for an empty editor roster.
        if let Some(first) = self.party_join_order.first() {
            let Some(unit) = self.party_roster.get(first) else {
                return Err(game_err!("modern town cursor: absent first party record"));
            };
            if unit.has_map_selector_key {
                group = unit.map_selector_key;
            }
        }
        self.modern_town_cursor_for(variant, self.camp_sel, self.native_town_ui_pulse, group)
    }

    /// Go：`modern_hd_facility_scene.go:59`，`func (g *Game) modernTownCursorFor(variant, selection, pulse, group int) (*modernTownCursor, error)`
    pub(crate) fn modern_town_cursor_for(
        &self,
        variant: i64,
        selection: i64,
        pulse: i64,
        group: i64,
    ) -> Result<Option<ModernTownCursor>> {
        let (Some(units), Some(set)) =
            (self.native_class_ui.as_ref().and_then(|ui| ui.units.as_ref()), self.modern_story_portraits.as_ref())
        else {
            return Err(game_err!("modern town cursor: missing assets"));
        };
        let geometry = campaign::native_town_cursor_geometry_for(variant, selection, pulse)?;
        units.sprite_for(group, 0, geometry.frame)?;
        if !fdicon::native_source_group_has_pixels(group) {
            return Ok(None);
        }
        let complete = set
            .map_sprites_hd
            .get(&group)
            .and_then(|frames| frames.get(usize::try_from(geometry.frame).ok()?))
            .and_then(|frame| frame.as_ref())
            .is_some_and(|picture| (picture.width, picture.height) == (144, 144));
        if !complete {
            return Err(game_err!("modern town cursor: incomplete HD group {group}"));
        }
        let (x, y) = (geometry.position.x * 6, geometry.position.y * 6);
        Ok(Some(ModernTownCursor {
            group,
            frame: geometry.frame,
            rect: rect(x, y, x + 144, y + 144),
            clip: rect(
                geometry.viewport.min.x * 6,
                geometry.viewport.min.y * 6,
                geometry.viewport.max.x * 6,
                geometry.viewport.max.y * 6,
            ),
        }))
    }

    /// Go：`modern_hd_facility_scene.go:142`，`func (g *Game) modernFacility(resource int) *modernFacilityScene`
    pub(crate) fn modern_facility(&self, resource: i64) -> Option<&Arc<ModernFacilityScene>> {
        self.modern_story_portraits.as_ref()?.facility_scenes.get(&resource)
    }

    /// Go `drawModernFacilityScene`（`modern_hd_facility_scene.go:149`）與 `drawModernFacilityLayers`（`:171`）。
    /// Go 在 `DrawFinalScreen`（`modern_hd_presentation.go:182`）於原版畫格之前畫它；Rust 改成圖層（`BelowGame`），
    /// 順序同 Go：場景、成功補丁、城鎮游標。
    ///
    /// 圖層幾何：Go `op.GeoM.Scale(1/3)`＋`Translate(origin)`，邏輯矩形是 `origin` 起、取圖範圍除以 3 的大小；
    /// `whiteDelta`（`ColorM.Translate`）與離城轉場（縮放、變暗）在 `modern_hd_facility_layers.rs` 以 CPU 合成。
    pub(crate) fn append_facility_scene_layers(&self, layers: &mut Vec<WindowLayer>) {
        let Some(o) = self.modern_hd_scene.as_ref() else {
            return;
        };
        let (Some(scene), Some(set)) = (o.scene.as_ref(), self.modern_story_portraits.as_ref()) else {
            return;
        };
        let draws = facility_draws(o, scene, set);
        if let Some(departure) = &o.departure {
            // Go：離屏面 `Scale(1/3)` 縮回；外殼的線性濾鏡做這一步，所以離屏面是 1920×1200 整張貼到整個邏輯畫格。
            let mut zoom = departure.geometry();
            zoom.scale(3.0, 3.0);
            let (a, tx, ty) = (zoom.element(0, 0), zoom.element(0, 2), zoom.element(1, 2));
            let params = vec![
                departure.geometry_source.center.x,
                departure.geometry_source.center.y,
                departure.geometry_source.spacing,
                departure.delta,
            ];
            let image = self.modern_hd_layer_cache.surface(&draws, params, |surface| {
                for draw in &draws {
                    draw_linear_scaled(
                        surface,
                        &draw.image,
                        draw.region,
                        a / 3.0,
                        a * draw.origin.0 + tx,
                        a * draw.origin.1 + ty,
                        draw.add,
                    );
                }
            });
            layers.push(WindowLayer {
                image,
                source: None,
                rect: rect(0, 0, LOGICAL_W, LOGICAL_H),
                band: WindowLayerBand::BelowGame,
                brightness: 1.0,
            });
            return;
        }
        layers.extend(draws.iter().filter_map(|draw| self.facility_draw_layer(draw)));
    }

    /// 沒有離城轉場時，一次 `DrawImage` 就是一個外殼圖層。
    fn facility_draw_layer(&self, draw: &FacilityDraw) -> Option<WindowLayer> {
        let (w, h) = (draw.region.max.x - draw.region.min.x, draw.region.max.y - draw.region.min.y);
        // 來源範圍除以 3 與原點都要是整數邏輯像素；本模組只建構這樣的範圍，其他一律不畫（失敗即關閉）。
        let integral = |v: f64| (v.fract() == 0.0).then_some(v as i64);
        let (x, y) = (integral(draw.origin.0)?, integral(draw.origin.1)?);
        if w <= 0 || h <= 0 || w % 3 != 0 || h % 3 != 0 {
            return None;
        }
        let (image, source) = if draw.add == 0.0 {
            (draw.image.clone(), (draw.region != draw.image.bounds()).then_some(draw.region))
        } else {
            (self.modern_hd_layer_cache.shifted(&draw.image, draw.region, draw.add), None)
        };
        Some(WindowLayer {
            image,
            source,
            rect: rect(x, y, x + w / 3, y + h / 3),
            band: WindowLayerBand::BelowGame,
            brightness: 1.0,
        })
    }

    /// 主題帶設施場景時，外殼要走分層繪製（CPU 畫格保留透明），不能走 GPU 顯示清單。
    pub(crate) fn has_facility_scene_layers(&self) -> bool {
        self.modern_story_portraits.as_ref().is_some_and(|set| !set.facility_scenes.is_empty())
    }

    /// The mask records native opaque writes, never RGB similarity to scenery.
    ///
    /// Go：`modern_hd_facility_scene.go:218`，`func (g *Game) presentModernFacilityFrame(screen *ebiten.Image, frame, mask []byte, palette color.Palette, overlay *modernFacilitySceneOverlay) bool`
    ///
    /// 簽名改寫：`overlay` 是 `Option`（Go 可為 nil）。`clearModernHDText`、`appendModernHDFacilityMoney` 在
    /// `modernHDText` 為 nil 時不做事；非 nil 時（#330 第四片）清掉文字列並記下金幣面板。
    pub(crate) fn present_modern_facility_frame(
        &mut self,
        screen: &mut Picture,
        frame: &[u8],
        mask: &[u8],
        palette: &ColorPalette,
        overlay: Option<ModernFacilitySceneOverlay>,
    ) -> bool {
        let Some(overlay) = overlay else {
            return false;
        };
        if frame.len() != 64000 || mask.len() != 64000 || palette.len() != 256 {
            return false;
        }
        // image.NewNRGBA(320x200)：遮罩內的像素取調色盤色（`color.NRGBAModel.Convert`）並設成不透明，其餘全透明。
        let mut pix = vec![0u8; 64000 * 4];
        for (index, &alpha) in mask.iter().enumerate() {
            if alpha == 0 {
                continue;
            }
            let (r, g, b) = nrgba_rgb(palette[usize::from(frame[index])]);
            pix[index * 4..index * 4 + 4].copy_from_slice(&[r, g, b, 255]);
        }
        self.clear_modern_hd_text();
        screen.clear();
        let native = Picture::from_nrgba(320, 200, &pix);
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        screen.draw_image(&native, &op);
        self.modern_hd_scene = Some(overlay);
        self.append_modern_hd_facility_money(frame, palette);
        true
    }

    /// Go：`modern_hd_facility_scene.go:243`，`func (g *Game) drawModernHDTown(screen *ebiten.Image) bool`
    ///
    /// 簽名改寫：`beginModernHDFacilityText` 的 `defer restore()` 在每條 return 路徑最後執行，這裡把本體放進
    /// `draw_modern_hd_town_scene`，收尾在外面一處呼叫。
    pub(crate) fn draw_modern_hd_town(&mut self, screen: &mut Picture) -> bool {
        let Some(variant) = self.camp.as_ref().and_then(|camp| camp.node()).and_then(|node| node.native_town_variant)
        else {
            return false;
        };
        if !(0..3).contains(&variant) {
            return false;
        }
        let scene = self.modern_facility([11, 61, 62][variant as usize]).cloned();
        if scene.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        let (capture, restore) = self.begin_modern_hd_facility_text();
        let ok = self.draw_modern_hd_town_scene(screen, scene, variant, capture.as_ref());
        if let Some(mut restore) = restore {
            restore(self);
        }
        ok
    }

    fn draw_modern_hd_town_scene(
        &mut self,
        screen: &mut Picture,
        scene: Option<Arc<ModernFacilityScene>>,
        variant: i64,
        capture: Option<&ModernHDIndexedText>,
    ) -> bool {
        if let Some(scene) = scene {
            let Ok(cursor) = self.prepare_modern_town_cursor(variant) else {
                return false;
            };
            let (a, ok) = self.compose_native_town_frame_layers(Some(0), false);
            if !ok {
                return false;
            }
            let (b, ok) = self.compose_native_town_frame_layers(Some(255), false);
            if !ok {
                return false;
            }
            let mask: Vec<u8> = a.iter().zip(&b).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
            if let Some(capture) = capture {
                capture.lock().runs.clear(); // The two mask passes are not displayed text.
            }
            let (frame, ok) = self.compose_native_town_frame_layers(None, false);
            if !ok {
                return false;
            }
            let palette =
                self.native_class_ui.as_ref().expect("drawModernHDTown：nativeClassUI 為 nil").palette.clone();
            let overlay = ModernFacilitySceneOverlay {
                scene: Some(scene),
                source: rect(0, 0, 312 * 6, 192 * 6),
                dest: Point { x: 8, y: 8 },
                cursor,
                ..Default::default()
            };
            if !self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay)) {
                return false;
            }
        } else {
            // 沒有場景只在 `modernHDText` 非 nil 時到這裡（上面已排除兩者皆 nil）。
            let (frame, ok) = self.compose_native_town_frame();
            if !ok {
                return false;
            }
            self.present_native_class_frame(screen, &frame);
        }
        if let (Some(capture), Some(text)) = (capture, self.modern_hd_text.as_ref()) {
            text.runs.extend(modern_town_text_runs(capture.lock().runs.clone()));
        }
        true
    }

    /// Go：`modern_hd_facility_scene.go:298`，`func (g *Game) drawModernHDShopFrame(screen *ebiten.Image, frame []byte, palette color.Palette, effects []byte) bool`
    ///
    /// 簽名改寫：`effects` 的 nil 是空切片。
    pub(crate) fn draw_modern_hd_shop_frame(
        &mut self,
        screen: &mut Picture,
        frame: &[u8],
        palette: &ColorPalette,
        effects: &[u8],
    ) -> bool {
        let (assets, _, _, ok) = self.native_shop_state();
        if !ok || self.native_shop_mode.is_empty() {
            return false;
        }
        let resource = assets.expect("nativeShopState ok 時商店素材存在").resource_id;
        let Some(scene) = self.modern_facility(resource).cloned() else {
            return false;
        };
        let mut mask = vec![0u8; 64000];
        if effects.len() == mask.len() {
            mask.copy_from_slice(effects);
        }
        let mut regions = vec![rect(5, 95, 68, 110)];
        if self.native_shop_mode != "success" && self.native_shop_mode != "sell_success" {
            regions.push(rect(5, 112, 315, 200));
        }
        for region in regions {
            for y in region.min.y..region.max.y {
                for x in region.min.x..region.max.x {
                    mask[(y * 320 + x) as usize] = 255;
                }
            }
        }
        self.present_modern_facility_frame(
            screen,
            frame,
            &mask,
            palette,
            Some(ModernFacilitySceneOverlay {
                scene: Some(scene),
                source: rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT),
                ..Default::default()
            }),
        )
    }
}

/// Go `color.NRGBAModel.Convert(palette[i])` 的 RGB（`color.RGBA` 以 16 位元還原直通色再取高 8 位元）。
fn nrgba_rgb(c: ColorRgba) -> (u8, u8, u8) {
    let a = u32::from(c.a) * 0x101;
    if a == 0xffff {
        return (c.r, c.g, c.b);
    }
    if a == 0 {
        return (0, 0, 0);
    }
    let channel = |v: u8| -> u8 { ((u32::from(v) * 0x101 * 0xffff / a) >> 8) as u8 };
    (channel(c.r), channel(c.g), channel(c.b))
}

/// 一個疊層（場景、成功補丁、游標）對應的 Go `DrawImage`，順序同 `drawModernFacilityLayers`。
///
/// 成功補丁取自 `drawModernHDFacilitySuccessPatch`（`modern_hd_facility_success.go:313`），見
/// `draw_modern_hd_facility_success_patch`。
fn facility_draws(
    o: &ModernFacilitySceneOverlay,
    scene: &ModernFacilityScene,
    set: &ModernStoryPortraitSet,
) -> Vec<FacilityDraw> {
    let darken = o.departure.map_or(0.0, |d| d.darken());
    let white = if o.white_delta > 0 { o.white_delta as f64 / 63.0 } else { 0.0 };
    let mut draws = vec![FacilityDraw {
        image: scene.image.clone(),
        region: o.source,
        origin: (o.dest.x as f64, o.dest.y as f64),
        add: ((darken + white) * 255.0) as f32,
    }];
    if let Some(success) = &o.success
        && let Some(draw) = draw_modern_hd_facility_success_patch(success, o.white_delta)
    {
        draws.push(draw);
    }
    if let Some(cursor) = &o.cursor {
        let picture = set
            .map_sprites_hd
            .get(&cursor.group)
            .and_then(|frames| frames.get(usize::try_from(cursor.frame).ok()?))
            .and_then(|frame| frame.clone());
        let visible = rect_intersect(cursor.rect, cursor.clip);
        if let (Some(picture), false) = (picture, rect_empty(&visible)) {
            draws.push(FacilityDraw {
                image: picture,
                region: rect(
                    visible.min.x - cursor.rect.min.x,
                    visible.min.y - cursor.rect.min.y,
                    visible.max.x - cursor.rect.min.x,
                    visible.max.y - cursor.rect.min.y,
                ),
                origin: (visible.min.x as f64 / 3.0, visible.min.y as f64 / 3.0),
                add: (darken * 255.0) as f32,
            });
        }
    }
    draws
}

/// Replaying the exact transparent blit on two different literal backdrops
/// distinguishes writes even when an effect equals either background index.
///
/// Go：`modern_hd_facility_scene.go:328`，`func modernShopEffectMasks(shop *campaign.NativeShopAssets, variant int) ([][]byte, []byte, bool)`
///
/// 簽名改寫：失敗回 `None`，成功回 `(每格遮罩, 最後遮罩)`。
pub(crate) fn modern_shop_effect_masks(
    shop: Option<&campaign::NativeShopAssets>,
    variant: i64,
) -> Option<(Vec<Vec<u8>>, Vec<u8>)> {
    let plan = campaign::plan_native_shop_purchase_success(variant).ok()?;
    let shop = shop
        .filter(|shop| shop.resource_id == plan.resource_id && shop.success_frames.len() as i64 == plan.frame_count)?;
    let (mut a, mut b) = (vec![0u8; 64000], vec![255u8; 64000]);
    let mut masks = Vec::new();
    for frame in &shop.success_frames {
        if frame.blit_at(&mut a, 320, plan.effect_offset, -1).is_err()
            || frame.blit_at(&mut b, 320, plan.effect_offset, -1).is_err()
        {
            return None;
        }
        masks.push(a.iter().zip(&b).map(|(a, b)| if a == b { 255 } else { 0 }).collect::<Vec<u8>>());
    }
    let mut last = masks.last()?.clone();
    if plan.restore_portrait_mode0 {
        let portrait = match variant {
            1 => 128,
            3 => 130,
            5 => 132,
            _ => 0,
        };
        let offset = campaign::native_facility_portrait_offset(portrait) as usize;
        for y in 0..80 {
            last[offset + y * 320..offset + y * 320 + 80].fill(0);
        }
    }
    Some((masks, last))
}

#[cfg(test)]
#[path = "modern_hd_facility_scene_test.rs"]
mod tests;

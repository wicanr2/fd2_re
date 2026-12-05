//! Go 來源：`remake/cmd/fd2/modern_hd_battle_surface.go`（403 行）。
//!
//! HD 戰鬥背景（BG.DAT）與台座（TAI.DAT）的靜態場景圖：清冊載入、按需解碼、最近用過的幾張留在記憶體，
//! 以及戰鬥結算前的場景來源預檢（#333 第一片）。LUT 重新著色（`modern_hd_battle_surface_lut.go`）屬第二片。

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::*;

/// Go：`modern_hd_battle_surface.go:30`，`const modernBattleSurfaceCacheSize`
///
/// 同時保留的已解碼戰鬥背景數。一場戰鬥最多用到基底背景、台座、三張轉場背景與目標側背景共六張；超過時釋放
/// 最久沒用的一張，下次用到再解碼。
pub(crate) const MODERN_BATTLE_SURFACE_CACHE_SIZE: usize = 12;

#[derive(Debug, Default)]
struct SurfaceSlot {
    picture: Option<Arc<Picture>>,
    rejected: bool,
}

/// Go：`modern_hd_battle_surface.go:32`，`type modernBattleSurfaceCache`
///
/// `decoded` 依最久沒用的在前排列；解碼與淘汰都在這把鎖內做（鎖序固定：先 `decoded`，後各項的槽）。
#[derive(Debug, Default)]
pub(crate) struct ModernBattleSurfaceCache {
    decoded: Mutex<Vec<Arc<Mutex<SurfaceSlot>>>>,
    notices: ModernThemeNotices,
}

impl ModernBattleSurfaceCache {
    pub(crate) fn new(notices: ModernThemeNotices) -> Arc<Self> {
        Arc::new(Self { decoded: Mutex::default(), notices })
    }

    /// 目前持有解碼圖的項目數。
    pub(crate) fn held(&self) -> usize {
        self.decoded.lock().map(|held| held.len()).unwrap_or(0)
    }
}

/// 靜態場景圖。原始像素保留供同次 producer 身分核對。載入時只核對路徑、SHA-256 與 PNG 標頭尺寸（#317 後續）；
/// 第一次用到時才解碼，同時檢查透明度條件，只有最近用過的幾張留在記憶體。
///
/// Go：`modern_hd_battle_surface.go:18`，`type modernBattleSurfaceHD`
///
/// Go 的 `picture == nil && path != ""` 表示還沒解碼或已被釋放；Rust 的解碼結果在共用的槽裡（主題集合的複本
/// 共用同一張圖，兩個項目相等就是同一個槽）。`path` 為空的項目沒有可解碼的來源。
#[derive(Debug, Clone)]
pub(crate) struct ModernBattleSurfaceHD {
    pub(crate) native: Arc<figani::Frame>,
    pub(crate) hash: String,
    path: PathBuf,
    full_mask: bool,
    cache: Option<Arc<ModernBattleSurfaceCache>>,
    slot: Arc<Mutex<SurfaceSlot>>,
}

impl PartialEq for ModernBattleSurfaceHD {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.slot, &other.slot)
    }
}

impl Eq for ModernBattleSurfaceHD {}

/// 延後的檢查沒通過（Go 的 `errModernHDDeferredRejected`）或硬性失敗。
enum SurfaceDecode {
    Picture(Arc<Picture>),
    Rejected,
}

impl ModernBattleSurfaceHD {
    /// 延後檢查沒通過時為真；Go 在那時把項目從 map 刪掉。
    pub(crate) fn rejected(&self) -> bool {
        self.slot.lock().map(|slot| slot.rejected).unwrap_or(true)
    }

    /// 已經有解碼圖（Go 的 `picture != nil`）。
    pub(crate) fn decoded(&self) -> bool {
        self.slot.lock().map(|slot| slot.picture.is_some()).unwrap_or(false)
    }

    /// 測試與離線工具用：沒有檔案來源、直接帶解碼圖的項目（Go 測試直接組 `modernBattleSurfaceHD{picture: …}`）。
    pub(crate) fn with_picture(native: figani::Frame, picture: Arc<Picture>, hash: &str) -> Self {
        Self {
            native: Arc::new(native),
            hash: hash.to_string(),
            path: PathBuf::new(),
            full_mask: false,
            cache: None,
            slot: Arc::new(Mutex::new(SurfaceSlot { picture: Some(picture), rejected: false })),
        }
    }

    /// Go：`modern_hd_battle_surface.go:55`，`func (entry *modernBattleSurfaceHD) decodedPicture() (image.Image, error)`
    ///
    /// 回傳解碼後的圖，必要時讀檔、核對 SHA-256、解碼並檢查透明度條件。檔案在載入後不見或被改是硬性錯誤；解不開
    /// 或透明度條件不符時回傳 [`SurfaceDecode::Rejected`]，呼叫端把這張背景當成包內沒有登錄。
    fn decoded_picture(&self) -> Result<SurfaceDecode> {
        let Some(cache) = self.cache.as_ref() else {
            let slot = self.slot.lock().map_err(|_| game_err!("modern HD battle surface: slot poisoned"))?;
            return match slot.picture.clone() {
                Some(picture) => Ok(SurfaceDecode::Picture(picture)),
                None => Err(game_err!("modern HD battle surface: producer source differs")),
            };
        };
        let mut held = cache.decoded.lock().map_err(|_| game_err!("modern HD battle surface: cache poisoned"))?;
        if let Some(n) = held.iter().position(|other| Arc::ptr_eq(other, &self.slot)) {
            let entry = held.remove(n);
            held.push(entry);
        }
        if let Some(picture) =
            self.slot.lock().map_err(|_| game_err!("modern HD battle surface: slot poisoned"))?.picture.clone()
        {
            return Ok(SurfaceDecode::Picture(picture));
        }
        if self.path.as_os_str().is_empty() {
            return Err(game_err!("modern HD battle surface: producer source differs"));
        }
        let raw = fd2_formats::vfs::read(&self.path).map_err(|err| game_err!("{err}"))?;
        if sha256_hex(&raw) != self.hash {
            return Err(game_err!("modern HD battle surface: PNG changed before use"));
        }
        let name = self.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let checked = match decode_precise_png_picture(&raw) {
            Some(picture) => modern_battle_surface_coverage(&picture, self.full_mask).map(|()| picture),
            None => Err("invalid PNG"),
        };
        let picture = match checked {
            Ok(picture) => Arc::new(picture),
            Err(reason) => {
                cache.notices.reject(&format!("modern HD battle surface {name}: {reason}"));
                return Ok(SurfaceDecode::Rejected);
            }
        };
        self.slot.lock().map_err(|_| game_err!("modern HD battle surface: slot poisoned"))?.picture =
            Some(picture.clone());
        held.push(self.slot.clone());
        if held.len() > MODERN_BATTLE_SURFACE_CACHE_SIZE {
            let oldest = held.remove(0);
            if let Ok(mut slot) = oldest.lock() {
                slot.picture = None;
            }
        }
        Ok(SurfaceDecode::Picture(picture))
    }
}

/// 載入時延後的透明度條件：原生遮罩全滿的來源必須完全不透明，其餘必須同時有完全不透明與完全透明的像素。
///
/// Go：`modern_hd_battle_surface.go:93`，`func modernBattleSurfaceCoverage(picture image.Image, fullMask bool) error`
pub(crate) fn modern_battle_surface_coverage(
    picture: &Picture,
    full_mask: bool,
) -> std::result::Result<(), &'static str> {
    let (mut opaque, mut transparent, mut partial) = (false, false, false);
    for px in picture.read_pixels().as_chunks::<4>().0 {
        let a = px[3];
        opaque |= a == 0xff;
        transparent |= a == 0;
        partial |= a != 0xff;
    }
    if full_mask && partial {
        return Err("opaque source requires opaque HD");
    }
    if !opaque || (!full_mask && !transparent) {
        return Err("missing coverage endpoints");
    }
    Ok(())
}

/// Go：`modern_hd_battle_surface.go:131`，`func loadModernBattleSurfaceHD(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
pub(crate) fn load_modern_battle_surface_hd(
    set: &mut BTreeMap<String, BTreeMap<i64, ModernBattleSurfaceHD>>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    cache: &Arc<ModernBattleSurfaceCache>,
) -> Result<()> {
    if asset.role != "battle_surface_hd"
        || (asset.source_archive != "BG.DAT" && asset.source_archive != "TAI.DAT")
        || !(0..56).contains(&asset.source_resource)
    {
        return Err(game_err!("modern HD battle surface: unsupported source"));
    }
    let prefix = &asset.source_archive[..asset.source_archive.len() - 4];
    let surfaces = separated_asset_path("surfaces");
    let metadata = Path::new(&surfaces).join(format!("{prefix}_{:03}", asset.source_resource)).join("resource.json");
    let raw = fd2_formats::vfs::read(&metadata).map_err(|err| game_err!("{err}"))?;
    if sha256_hex(&raw) != asset.source_metadata_sha256 {
        return Err(game_err!("modern HD battle surface: metadata sha256 mismatch"));
    }
    let native = fdother::load_separated_single_frame(&surfaces, &asset.source_archive, asset.source_resource)?;
    let frame = modern_hd_battle_surface_frame(&native)?;
    load_modern_battle_surface_hd_with_native(set, asset, root, frame, cache)
}

/// Go：`modern_hd_battle_surface.go:150`，`func loadModernBattleSurfaceHDWithNative(set *modernStoryPortraitSet, asset modernThemeAsset, root string, frame figani.Frame) error`
pub(crate) fn load_modern_battle_surface_hd_with_native(
    set: &mut BTreeMap<String, BTreeMap<i64, ModernBattleSurfaceHD>>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    frame: figani::Frame,
    cache: &Arc<ModernBattleSurfaceCache>,
) -> Result<()> {
    let descriptor = ModernBattleHDDescriptor { width: frame.width, height: frame.height, ..Default::default() };
    if asset.role != "battle_surface_hd"
        || (asset.source_archive != "BG.DAT" && asset.source_archive != "TAI.DAT")
        || !(0..56).contains(&asset.source_resource)
        || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
        || asset.consumer_contract != "native_battle_surface_rgba_hd6_v1"
        || asset.alpha_contract != "coverage"
        || asset.layout_policy != "native_surface_hd6"
        || asset.width != frame.width * 6
        || asset.height != frame.height * 6
        || frame.width <= 0
        || frame.width > 320
        || frame.height <= 0
        || frame.height > 200
        || frame.pixels.len() as i64 != frame.width * frame.height
        || frame.mask.len() != frame.pixels.len()
        || asset.native_frames.len() != 1
        || asset.native_frames[0] != descriptor
        || theme_file_extension(&asset.file) != Some("png")
    {
        return Err(game_err!("modern HD battle surface: invalid native contract"));
    }
    let (mut full_mask, mut visible) = (true, false);
    for &value in &frame.mask {
        if value != 0 && value != 255 {
            return Err(game_err!("modern HD battle surface: invalid native mask"));
        }
        full_mask = full_mask && value == 255;
        visible = visible || value != 0;
    }
    if !visible || set.get(&asset.source_archive).is_some_and(|entries| entries.contains_key(&asset.source_resource)) {
        return Err(game_err!("modern HD battle surface: empty or duplicate native source"));
    }
    let raw = fd2_formats::vfs::read(root.join(&asset.file)).map_err(|err| game_err!("{err}"))?;
    if sha256_hex(&raw) != asset.sha256 {
        return Err(game_err!("modern HD battle surface: PNG sha256 mismatch"));
    }
    if png_dimensions(&raw).is_none_or(|(w, h)| i64::from(w) != asset.width || i64::from(h) != asset.height) {
        return Err(game_err!("modern HD battle surface: PNG geometry mismatch"));
    }
    // 解碼與透明度檢查延到第一次使用（decoded_picture）。唯一的發布點：失敗不建立 map 或改已載入圖源。
    set.entry(asset.source_archive.clone()).or_default().insert(
        asset.source_resource,
        ModernBattleSurfaceHD {
            native: Arc::new(frame),
            hash: asset.sha256.clone(),
            path: root.join(&asset.file),
            full_mask,
            cache: Some(cache.clone()),
            slot: Arc::default(),
        },
    );
    Ok(())
}

impl ModernStoryPortraitSet {
    /// 登錄且沒被延後檢查拒收的戰鬥場景圖；Go 的 `battleSurfaces[archive][resource]`（被拒收的在 Go 已刪掉）。
    pub(crate) fn battle_surface(&self, archive: &str, resource: i64) -> Option<&ModernBattleSurfaceHD> {
        self.battle_surfaces.get(archive)?.get(&resource).filter(|entry| !entry.rejected())
    }

    /// 有任何未被拒收的戰鬥場景圖。
    pub(crate) fn has_battle_surfaces(&self) -> bool {
        self.battle_surfaces.values().any(|entries| entries.values().any(|entry| !entry.rejected()))
    }

    /// Go：`modern_hd_battle_surface.go:118`，`func (set *modernStoryPortraitSet) battleSurfaceHD(source modernHDBattleSource) (image.Image, string, error)`
    ///
    /// 回傳 `(圖, 雜湊)`；Go 的 `nil, "", nil`（沒有登錄、或延後檢查沒通過而退回原版）是 `Ok(None)`。
    pub(crate) fn battle_surface_hd(&self, source: &ModernHDBattleSource) -> Result<Option<(Arc<Picture>, String)>> {
        if source.index != 0 || !(0..56).contains(&source.resource) {
            return Err(game_err!("modern HD battle surface: invalid single-frame source"));
        }
        let Some(entry) = self.battle_surface(&source.archive, source.resource) else {
            return Ok(None);
        };
        let f = &source.frame;
        if entry.hash.is_empty()
            || f.width != entry.native.width
            || f.height != entry.native.height
            || f.pixels != entry.native.pixels
            || f.mask != entry.native.mask
        {
            return Err(game_err!("modern HD battle surface: producer source differs"));
        }
        let picture = match entry.decoded_picture()? {
            SurfaceDecode::Picture(picture) => picture,
            // 延後的檢查沒通過：這張背景退回原版（等同包內沒有登錄它），呼叫端的交易照常。
            SurfaceDecode::Rejected => {
                if let Ok(mut slot) = entry.slot.lock() {
                    slot.rejected = true;
                }
                return Ok(None);
            }
        };
        if (picture.width, picture.height) != (f.width * 6, f.height * 6) {
            return Err(game_err!("modern HD battle surface: producer source differs"));
        }
        Ok(Some((picture, entry.hash.clone())))
    }

    /// Go：`modern_hd_battle_surface.go:137`，`func (set *modernStoryPortraitSet) validatePhysicalScenery(scene *nativePhysicalScene) error`
    pub(crate) fn validate_physical_scenery(&self, scene: Option<&NativePhysicalScene>) -> Result<()> {
        let mut sources = modern_physical_base_scenery(scene)?;
        if let Some(scene) = scene.filter(|scene| scene.selection.has_separate_backgrounds) {
            sources.extend(modern_battle_transition_sources()?);
            for target in [false, true] {
                let (frame, index) = if target {
                    (&scene.target_background, modern_physical_target_bg_index(scene))
                } else {
                    (&scene.background_frame, scene.selection.base_bg)
                };
                sources.extend(modern_physical_backdrop_scenery(scene, frame, index, true)?);
            }
        }
        for source in &sources {
            self.battle_surface_hd(source)?;
        }
        Ok(())
    }
}

/// Go：`modern_hd_battle_surface.go:168`，`func modernBattleTransitionSources() ([]modernHDBattleSource, error)`
pub(crate) fn modern_battle_transition_sources() -> Result<Vec<ModernHDBattleSource>> {
    let surfaces = separated_asset_path("surfaces");
    let mut sources = Vec::new();
    for index in 0..3 {
        let native = fdother::load_separated_single_frame(&surfaces, "BG.DAT", index)?;
        let mut frame = modern_hd_battle_surface_frame(&native)?;
        (frame.x, frame.y) = (0, 50);
        sources.push(ModernHDBattleSource {
            archive: String::from("BG.DAT"),
            resource: index,
            frame,
            fill: -1,
            ..Default::default()
        });
    }
    Ok(sources)
}

/// Go：`modern_hd_battle_surface.go:185`，`func modernPhysicalBaseScenery(scene *nativePhysicalScene) ([]modernHDBattleSource, error)`
pub(crate) fn modern_physical_base_scenery(scene: Option<&NativePhysicalScene>) -> Result<Vec<ModernHDBattleSource>> {
    match scene {
        Some(scene) if !scene.selection.has_separate_backgrounds => modern_physical_scenery(Some(scene), true),
        _ => Ok(Vec::new()),
    }
}

/// Go：`modern_hd_battle_surface.go:192`，`func modernPhysicalTargetBGIndex(scene *nativePhysicalScene) byte`
/// （`r8`，隨呼叫端 `attachNativePhysicalBody` 補移植）。
pub(crate) fn modern_physical_target_bg_index(scene: &NativePhysicalScene) -> u8 {
    if scene.raw_side == 0 {
        return scene.selection.secondary_bg;
    }
    scene.selection.primary_bg
}

/// Go：`modern_hd_battle_surface.go:199`，`func modernPhysicalPlatformSource(scene *nativePhysicalScene) (modernHDBattleSource, error)`
pub(crate) fn modern_physical_platform_source(scene: &NativePhysicalScene) -> Result<ModernHDBattleSource> {
    modern_battle_platform_source(&scene.platform_frame, scene.selection.tai as i64)
}

/// Go：`modern_hd_battle_surface.go:203`，`func modernBattlePlatformSource(platform fdother.Frame, resource int) (modernHDBattleSource, error)`
pub(crate) fn modern_battle_platform_source(platform: &fdother::Frame, resource: i64) -> Result<ModernHDBattleSource> {
    let mut frame = modern_hd_battle_surface_frame(platform)?;
    (frame.x, frame.y) = (164, 157);
    let rect = (frame.x, frame.y, frame.x + frame.width, frame.y + frame.height);
    // Go `image.Rectangle.In`／`Overlaps`（非空矩形；寬高已由 modernHDBattleSurfaceFrame 保證為正）。
    let inside = rect.0 >= 0 && rect.1 >= 0 && rect.2 <= 320 && rect.3 <= 200;
    let overlaps = |x0: i64, y0: i64, x1: i64, y1: i64| rect.0 < x1 && x0 < rect.2 && rect.1 < y1 && y0 < rect.3;
    if !inside || overlaps(0, 154, 149, 196) || overlaps(171, 4, 320, 46) || overlaps(0, 50, 320, 150) {
        return Err(game_err!("modern HD physical platform overlaps a native base component"));
    }
    Ok(ModernHDBattleSource { archive: String::from("TAI.DAT"), resource, frame, fill: -1, ..Default::default() })
}

/// Go：`modern_hd_battle_surface.go:216`，`func modernPhysicalScenery(scene *nativePhysicalScene, platform bool) ([]modernHDBattleSource, error)`
pub(crate) fn modern_physical_scenery(
    scene: Option<&NativePhysicalScene>,
    platform: bool,
) -> Result<Vec<ModernHDBattleSource>> {
    let Some(scene) = scene else {
        return Ok(Vec::new());
    };
    modern_physical_backdrop_scenery(scene, &scene.background_frame, scene.selection.base_bg, platform)
}

/// Go：`modern_hd_battle_surface.go:223`，`func modernBattleBackdropGeometry(frame fdother.Frame) bool`
pub(crate) fn modern_battle_backdrop_geometry(frame: &fdother::Frame) -> bool {
    (frame.width == 320 && (frame.height == 100 || frame.height == 101)) || (frame.width == 318 && frame.height == 100)
}

/// Go：`modern_hd_battle_surface.go:228`，`func modernPhysicalBackdropScenery(scene *nativePhysicalScene, background fdother.Frame, index byte, platform bool) ([]modernHDBattleSource, error)`
pub(crate) fn modern_physical_backdrop_scenery(
    scene: &NativePhysicalScene,
    background: &fdother::Frame,
    index: u8,
    platform: bool,
) -> Result<Vec<ModernHDBattleSource>> {
    // 三種原框均落於y50..151，不與面板y4..46及y154..196交會。
    // 固定來源及READY契約見61「其餘可見戰鬥背景與台座HD」。
    if !modern_battle_backdrop_geometry(background) {
        return Ok(Vec::new());
    }
    let mut frame = modern_hd_battle_surface_frame(background)?;
    (frame.x, frame.y) = (0, 50);
    let mut sources = vec![ModernHDBattleSource {
        archive: String::from("BG.DAT"),
        resource: index as i64,
        frame,
        fill: -1,
        ..Default::default()
    }];
    if platform {
        sources.push(modern_physical_platform_source(scene)?);
    }
    Ok(sources)
}

/// 只還原已證實由memset供應、且不與BG／面板交會的台座底層。
/// 不改job的原生base；原生及HD-native fallback分別重組驗證。
///
/// Go：`modern_hd_battle_surface.go:252`，`func bindModernPhysicalScenery(scene *nativePhysicalScene, sources *modernHDBattleSources) (err error)`
pub(crate) fn bind_modern_physical_scenery(
    scene: &mut NativePhysicalScene,
    sources: Option<&mut ModernHDBattleSources>,
) -> Result<()> {
    // Go 以 defer 在成功時接著 bindModernPhysicalPanelText。
    let Some(sources) = sources else {
        modern_physical_base_scenery(Some(scene))?;
        return Ok(());
    };
    let mut scenery = modern_physical_base_scenery(Some(scene))?;
    if !scenery.is_empty() {
        bind_modern_physical_base_scenery(Some(sources), &mut scenery)?;
    }
    bind_modern_physical_panel_text(Some(scene), Some(sources));
    Ok(())
}

/// Go：`modern_hd_battle_surface.go:268`，`func bindModernPhysicalBaseScenery(sources *modernHDBattleSources, scenery []modernHDBattleSource) error`
pub(crate) fn bind_modern_physical_base_scenery(
    sources: Option<&mut ModernHDBattleSources>,
    scenery: &mut [ModernHDBattleSource],
) -> Result<()> {
    let Some(sources) = sources else {
        return Ok(());
    };
    if scenery.is_empty() {
        return Ok(());
    }
    if sources.base.len() != 64000 {
        return Err(game_err!("modern HD physical clean base unavailable"));
    }
    let mut base = sources.base.clone();
    for source in scenery.iter() {
        if source.archive != "TAI.DAT" {
            continue;
        }
        let platform = &source.frame;
        for y in platform.y..platform.y + platform.height {
            let at = (y * 320 + platform.x) as usize;
            base[at..at + platform.width as usize].fill(0);
        }
    }
    let mut scenery = scenery.to_vec();
    for source in &sources.base_scenery {
        if source.panel_text.is_some() {
            scenery.push(source.clone());
        }
    }
    (sources.base, sources.base_scenery) = (base, scenery);
    Ok(())
}

#[cfg(test)]
#[path = "modern_hd_battle_surface_test.rs"]
mod tests;

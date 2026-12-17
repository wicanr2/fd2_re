//! Go 來源：`remake/cmd/fd2/modern_hd_battle_assets.go`（447 行）。
//!
//! HD 戰鬥畫格（FIGANI 動畫與 FDOTHER 效果）的清冊載入、按需解碼與透明度檢查（#333 第一片）。
//!
//! 載入只核對檔案存在、路徑、SHA-256、PNG 標頭尺寸與原生 descriptor（#317）：載入時解碼全部戰鬥畫格會佔
//! 主題載入約三分之二的時間，解出的圖又立刻丟掉。完整解碼與透明度檢查延到第一次預備這筆資源（戰鬥結算前的
//! 預檢，`prepare_battle_hd_resources`）。一筆資源的延後檢查失敗時，整組退回原版畫格（等同包內沒有登錄它），
//! 其他資源照常，訊息放進主題的收集器。
//!
//! Go 的 `modernBattleHDResource` 是指標、`Frames` 由預備函式改寫；Rust 的資源是一個共用狀態的控制代碼
//! （`Arc<Mutex<_>>`），主題集合的複本共用同一份解碼結果，兩個資源相等就是同一份狀態。

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Deserializer, de::Error as _};

use super::*;

/// Go：`modern_hd_battle_assets.go:17`，`type modernBattleHDDescriptor`
///
/// 缺欄位取零值，與 Go 的 `json.Unmarshal` 相同；位元組欄位超出 0..255 時拒收（Go 同）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(crate) struct ModernBattleHDDescriptor {
    pub(crate) x: i64,
    pub(crate) y: i64,
    pub(crate) width: i64,
    pub(crate) height: i64,
    #[serde(rename = "delay_native")]
    pub(crate) delay: i64,
    #[serde(rename = "raw_byte_4")]
    pub(crate) raw_byte4: u8,
    #[serde(rename = "raw_byte_5")]
    pub(crate) raw_byte5: u8,
    #[serde(rename = "raw_byte_7")]
    pub(crate) raw_byte7: u8,
}

/// HD coordinates are independent of the immutable native FIGANI descriptor.
///
/// Go：`modern_hd_battle_assets.go:60`，`type modernBattleHDRectangle`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernBattleHDRectangle {
    pub(crate) x: i64,
    pub(crate) y: i64,
    pub(crate) width: i64,
    pub(crate) height: i64,
}

impl<'de> Deserialize<'de> for ModernBattleHDRectangle {
    /// Go：`modern_hd_battle_assets.go:46`，`func (r *modernBattleHDRectangle) UnmarshalJSON(raw []byte) error`
    ///
    /// 正好四個欄位，每個都存在且不是 `null`。
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let fields = BTreeMap::<String, serde_json::Value>::deserialize(deserializer)?;
        if fields.len() != 4 {
            return Err(D::Error::custom("modern HD battle: HD rectangle requires four integer fields"));
        }
        let mut get = |key: &str| -> std::result::Result<i64, D::Error> {
            match fields.get(key) {
                None | Some(serde_json::Value::Null) => {
                    Err(D::Error::custom("modern HD battle: incomplete HD rectangle"))
                }
                Some(value) => serde_json::from_value(value.clone()).map_err(D::Error::custom),
            }
        };
        Ok(Self { x: get("x")?, y: get("y")?, width: get("width")?, height: get("height")? })
    }
}

impl ModernBattleHDRectangle {
    /// Go：`modern_hd_battle_assets.go:68`，`func (r modernBattleHDRectangle) valid() bool`
    pub(crate) fn valid(&self) -> bool {
        self.width > 0
            && self.width <= MODERN_HD_WIDTH
            && self.height > 0
            && self.height <= MODERN_HD_HEIGHT
            && self.x >= 0
            && self.y >= 0
            && self.x <= MODERN_HD_WIDTH - self.width
            && self.y <= MODERN_HD_HEIGHT - self.height
    }

    fn rect(&self) -> Rectangle {
        rect(self.x, self.y, self.x + self.width, self.y + self.height)
    }
}

/// Go `modernThemeAsset`（`modern_story_portrait.go:62`）中戰鬥各角色用到的欄位。缺欄位取零值，與 Go 的
/// `json.Unmarshal` 相同，之後由契約檢查拒收。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub(crate) struct ModernBattleThemeAsset {
    /// Go 在載入函式內檢查 `Role`；Rust 由清冊分派（`serde(tag = "role")`）填入。
    #[serde(skip)]
    pub(crate) role: String,
    pub(crate) status: String,
    pub(crate) file: String,
    pub(crate) sha256: String,
    pub(crate) consumer_contract: String,
    pub(crate) alpha_contract: String,
    pub(crate) cycle_policy: String,
    pub(crate) layout_policy: String,
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) frame_count: i64,
    pub(crate) files: Vec<String>,
    pub(crate) frame_sha256: Vec<String>,
    pub(crate) semantics: Vec<String>,
    pub(crate) native_header: Vec<i64>,
    pub(crate) native_frames: Vec<ModernBattleHDDescriptor>,
    pub(crate) hd_frames: Vec<ModernBattleHDRectangle>,
    pub(crate) source_archive: String,
    pub(crate) source_resource: i64,
    pub(crate) source_metadata_sha256: String,
    pub(crate) cue_ids: Vec<i64>,
    pub(crate) sample_rate: i64,
    pub(crate) channels: i64,
    pub(crate) visual_scale_percent: ModernHDVisualScale,
}

/// Go：`modern_hd_battle_assets.go:41`，`type modernBattleHDCoverageRule`
///
/// 一個畫格的透明度契約：原生全空白的畫格不得有墨跡；其餘畫格必須有不透明核心，且除非原生遮罩全滿，也必須有
/// 透明背景。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernBattleHDCoverageRule {
    pub(crate) native_empty: bool,
    pub(crate) full_mask: bool,
}

impl ModernBattleHDCoverageRule {
    /// Go：`modern_hd_battle_assets.go:34`，`func (rule modernBattleHDCoverageRule) check(coverage modernHDAlphaCoverage) error`
    pub(crate) fn check(&self, coverage: ModernHDAlphaCoverage) -> std::result::Result<(), &'static str> {
        if self.native_empty && coverage.visible {
            return Err("adds ink to empty native frame");
        }
        if !self.native_empty && ((!coverage.transparent && !self.full_mask) || !coverage.opaque) {
            return Err("lacks transparent background or opaque core");
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
struct BattleHDState {
    frames: Vec<Option<Arc<Picture>>>,
    verified: Vec<bool>,
    rejected: bool,
}

/// Go：`modern_hd_battle_assets.go:28`，`type modernBattleHDResource`
///
/// 欄位只留中繼資料與共用的解碼狀態。`flameEmberSprite`（餘燼精靈）屬第二片（`modern_hd_flame_embers.go`）。
#[derive(Debug, Clone)]
pub(crate) struct ModernBattleHDResource {
    pub(crate) paths: Arc<Vec<PathBuf>>,
    pub(crate) hashes: Arc<Vec<String>>,
    pub(crate) sizes: Arc<Vec<(i64, i64)>>,
    /// 只有 `native_figani_rgba_hd6_v2` 有明確的 HD 矩形，其餘為空。
    pub(crate) hd_rects: Arc<Vec<Rectangle>>,
    pub(crate) visual_scale: ModernHDVisualScale,
    coverage: Arc<Vec<ModernBattleHDCoverageRule>>,
    state: Arc<Mutex<BattleHDState>>,
    notices: ModernThemeNotices,
    /// Go `flameEmberSprite`：指令 29 火星的 20×24 最近鄰小圖，第一次用到時做一次。
    pub(crate) flame_ember_sprite: Arc<Mutex<Option<Arc<Picture>>>>,
}

impl PartialEq for ModernBattleHDResource {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.state, &other.state)
    }
}

impl Eq for ModernBattleHDResource {}

impl ModernBattleHDResource {
    /// 畫格數。
    pub(crate) fn frame_count(&self) -> usize {
        self.paths.len()
    }

    /// 延後檢查沒通過時為真；Go 在那時把資源從 map 刪掉，Rust 以旗標表示「包內沒有登錄它」。
    pub(crate) fn rejected(&self) -> bool {
        self.state.lock().map(|state| state.rejected).unwrap_or(true)
    }

    /// 目前已發布（已解碼）的畫格；Go 的 `Frames`。
    pub(crate) fn published_frames(&self) -> Vec<Option<Arc<Picture>>> {
        self.state.lock().map(|state| state.frames.clone()).unwrap_or_default()
    }

    /// Go：`modern_hd_battle_assets.go:405`，`func (entry *modernBattleHDResource) verifyCoverage(...)`
    ///
    /// 檢查載入時延後的透明度條件；同一次預備內相同 SHA-256 的圖只掃一次。`verified` 在呼叫端持有的狀態內。
    fn verify_coverage(
        &self,
        verified: &mut [bool],
        index: usize,
        picture: &Picture,
        cache: &mut BTreeMap<String, ModernHDAlphaCoverage>,
    ) -> std::result::Result<(), String> {
        if index < verified.len() && verified[index] {
            return Ok(());
        }
        if index >= self.coverage.len() || index >= verified.len() {
            return Err("has no coverage rule".into());
        }
        let summary = *cache.entry(self.hashes[index].clone()).or_insert_with(|| modern_hd_alpha_coverage_of(picture));
        self.coverage[index].check(summary).map_err(str::to_string)?;
        verified[index] = true;
        Ok(())
    }
}

/// Go：`modern_hd_battle_assets.go:111`，`func modernBattleHDContract(asset modernThemeAsset) (prefix, consumer, cycle, layout string, ok bool)`
pub(crate) fn modern_battle_hd_contract(
    asset: &ModernBattleThemeAsset,
) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    let resource = asset.source_resource;
    if asset.role == "battle_effect_hd_set" && asset.source_archive == "FDOTHER.DAT" && resource == 44 {
        return Some((
            "FDOTHER",
            "native_fdother_command9_ai_rgba_hd6_v1",
            "native_command9_ai_frames",
            "native_descriptor_hd6",
        ));
    }
    if asset.role == "battle_animation_hd_set" && asset.source_archive == "FIGANI.DAT" && (0..409).contains(&resource) {
        if asset.consumer_contract == "native_figani_rgba_hd6_v2" {
            return Some((
                "FIGANI",
                "native_figani_rgba_hd6_v2",
                "native_descriptor_key_poses",
                "explicit_hd_frame_rects_v2",
            ));
        }
        return Some((
            "FIGANI",
            "native_figani_rgba_hd6_v1",
            "native_descriptor_key_poses",
            "contain_native_descriptor_hd6_candidate",
        ));
    }
    if asset.role == "battle_effect_hd_set" && asset.source_archive == "FDOTHER.DAT" && (65..=68).contains(&resource) {
        return Some((
            "FDOTHER",
            "native_fdother_compound_rgba_hd6_v1",
            "native_compound_frames",
            "native_descriptor_hd6",
        ));
    }
    if asset.role == "battle_effect_hd_set"
        && asset.source_archive == "FDOTHER.DAT"
        && modern_hd_ordinary_effect_resource(resource)
    {
        return Some((
            "FDOTHER",
            "native_fdother_ordinary_rgba_hd6_v1",
            "native_ordinary_frames",
            "native_descriptor_hd6",
        ));
    }
    None
}

/// Go：`modern_hd_battle_assets.go:113`，`func modernHDOrdinaryEffectResource(resource int) bool`
pub(crate) fn modern_hd_ordinary_effect_resource(resource: i64) -> bool {
    matches!(resource, 18..=28 | 30 | 32 | 33 | 37..=39 | 43)
}

/// Go：`modern_hd_battle_assets.go:73`，`func loadModernBattleHDAsset(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
pub(crate) fn load_modern_battle_hd_asset(
    set: &mut ModernBattleHDBanks,
    asset: &ModernBattleThemeAsset,
    root: &Path,
) -> Result<()> {
    let Some((prefix, ..)) = modern_battle_hd_contract(asset) else {
        return Err(game_err!("modern HD battle: invalid source archive or resource"));
    };
    let animations = separated_asset_path("animations");
    let metadata = Path::new(&animations).join(format!("{prefix}_{:03}", asset.source_resource)).join("animation.json");
    let raw = fd2_formats::vfs::read(&metadata).map_err(|err| game_err!("modern HD battle source metadata: {err}"))?;
    if sha256_hex(&raw) != asset.source_metadata_sha256 {
        return Err(game_err!("modern HD battle: source metadata sha256 mismatch"));
    }
    let native = figani::load_separated_archive_resource(&animations, &asset.source_archive, asset.source_resource)?;
    let notices = set.notices.clone();
    load_modern_battle_hd_asset_with_native(set, asset, root, &native, &notices)
}

/// 還沒併進主題集合的戰鬥畫格組（動畫與效果各一張表）。載入器在這上面做，全部成功才併回，失敗不改主題。
#[derive(Debug, Default)]
pub(crate) struct ModernBattleHDBanks {
    pub(crate) animations: BTreeMap<i64, ModernBattleHDResource>,
    pub(crate) effects: BTreeMap<i64, ModernBattleHDResource>,
    pub(crate) notices: ModernThemeNotices,
}

/// 所有候選圖片先在區域變數完整驗證；失敗不修改已載入的主題集合。
///
/// Go：`modern_hd_battle_assets.go:122`，`func loadModernBattleHDAssetWithNative(set *modernStoryPortraitSet, asset modernThemeAsset, root string, native *figani.Animation) error`
pub(crate) fn load_modern_battle_hd_asset_with_native(
    set: &mut ModernBattleHDBanks,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    native: &figani::Animation,
    notices: &ModernThemeNotices,
) -> Result<()> {
    let contract = modern_battle_hd_contract(asset);
    let (consumer, cycle, layout) = contract.map(|(_, a, b, c)| (a, b, c)).unwrap_or_default();
    let count = native.frames.len() as i64;
    let invalid = contract.is_none()
        || !asset.visual_scale_percent.valid()
        || (asset.visual_scale_percent.0 != 0 && asset.role != "battle_animation_hd_set")
        || native.frames.is_empty()
        || asset.consumer_contract != consumer
        || asset.alpha_contract != "coverage"
        || asset.width != MODERN_HD_WIDTH
        || asset.height != MODERN_HD_HEIGHT
        || asset.cycle_policy != cycle
        || asset.layout_policy != layout
        || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
        || asset.frame_count != count
        || asset.files.len() as i64 != count
        || asset.frame_sha256.len() as i64 != count
        || asset.native_frames.len() as i64 != count
        || asset.native_header.len() != 3
        || asset.native_header[0] != i64::from(native.header_byte1)
        || asset.native_header[1] != i64::from(native.header_byte2)
        || asset.native_header[2] != i64::from(native.header_byte4);
    if invalid {
        return Err(game_err!("modern HD battle: incomplete or mismatched animation"));
    }
    if asset.source_archive == "FDOTHER.DAT"
        && asset.source_resource == 44
        && (native.frames.len() != 31
            || native.header_byte1 != 0
            || native.header_byte2 != 31
            || native.header_byte4 != 0)
    {
        return Err(game_err!("modern HD battle: command9 AI native shape differs"));
    }
    let entries = if asset.source_archive == "FDOTHER.DAT" { &mut set.effects } else { &mut set.animations };
    if entries.contains_key(&asset.source_resource) {
        return Err(game_err!("modern HD battle: duplicate resource"));
    }
    let n = native.frames.len();
    let mut paths = Vec::with_capacity(n);
    let mut sizes = Vec::with_capacity(n);
    let mut coverage = Vec::with_capacity(n);
    let mut hd_rects = Vec::new();
    let explicit = consumer == "native_figani_rgba_hd6_v2";
    if explicit {
        if asset.hd_frames.len() != n {
            return Err(game_err!("modern HD battle: incomplete HD rectangles"));
        }
    } else if !asset.hd_frames.is_empty() {
        return Err(game_err!("modern HD battle: unexpected HD rectangles for v1"));
    }
    for (index, frame) in native.frames.iter().enumerate() {
        let want = ModernBattleHDDescriptor {
            x: frame.x,
            y: frame.y,
            width: frame.width,
            height: frame.height,
            delay: frame.delay,
            raw_byte4: frame.raw_byte4,
            raw_byte5: frame.raw_byte5,
            raw_byte7: frame.raw_byte7,
        };
        if want != asset.native_frames[index]
            || frame.width <= 0
            || frame.height <= 0
            || frame.width > 1024
            || frame.height > 1024
        {
            return Err(game_err!("modern HD battle: native frame {index} differs"));
        }
        let name = &asset.files[index];
        if theme_file_extension(name) != Some("png") {
            return Err(game_err!("modern HD battle: unsafe PNG path"));
        }
        let raw = fd2_formats::vfs::read(root.join(name)).map_err(|err| game_err!("{err}"))?;
        if sha256_hex(&raw) != asset.frame_sha256[index] {
            return Err(game_err!("modern HD battle: frame {index} sha256 mismatch"));
        }
        let (mut width, mut height) = (frame.width * 6, frame.height * 6);
        if explicit {
            let r = asset.hd_frames[index];
            if !r.valid() {
                return Err(game_err!("modern HD battle: frame {index} has invalid HD rectangle"));
            }
            (width, height) = (r.width, r.height);
            hd_rects.push(r.rect());
        }
        let config = png_dimensions(&raw);
        if config.is_none_or(|(w, h)| i64::from(w) != width || i64::from(h) != height) {
            return Err(game_err!("modern HD battle: frame {index} has invalid geometry"));
        }
        let (w, h) = config.map(|(w, h)| (i64::from(w), i64::from(h))).unwrap_or_default();
        // 完整解碼與透明度檢查延到第一次預備這筆資源。這裡只決定條件。
        let mask_len_ok = frame.mask.len() as i64 == frame.width * frame.height;
        let full_mask = asset.source_archive == "FDOTHER.DAT" && mask_len_ok && frame.mask.iter().all(|&v| v != 0);
        let empty_allowed = asset.source_archive == "FIGANI.DAT"
            || (asset.source_archive == "FDOTHER.DAT"
                && asset.source_resource == 44
                && native.frames.len() == 31
                && index == 30);
        let native_empty = empty_allowed && mask_len_ok && frame.mask.iter().all(|&v| v == 0);
        coverage.push(ModernBattleHDCoverageRule { native_empty, full_mask });
        paths.push(root.join(name));
        sizes.push((w, h));
    }
    let resource = ModernBattleHDResource {
        paths: Arc::new(paths),
        hashes: Arc::new(asset.frame_sha256.clone()),
        sizes: Arc::new(sizes),
        hd_rects: Arc::new(hd_rects),
        visual_scale: asset.visual_scale_percent,
        coverage: Arc::new(coverage),
        state: Arc::new(Mutex::new(BattleHDState { frames: vec![None; n], verified: vec![false; n], rejected: false })),
        notices: notices.clone(),
        flame_ember_sprite: Arc::default(),
    };
    entries.insert(asset.source_resource, resource);
    Ok(())
}

/// 準備交易暫存的結果：還沒發布的解碼畫格，加上哪些資源被要求（其餘資源在發布時釋放）。
///
/// Go：`modern_hd_battle_assets.go:206`，`type modernBattleHDPending`
#[derive(Debug, Default)]
pub(crate) struct ModernBattleHDPending {
    // 只保留要發布或釋放的共用狀態。None 表示釋放，不複製整份動畫清冊。
    changes: Vec<BattleHDChange>,
}

#[derive(Debug)]
struct BattleHDChange {
    state: Arc<Mutex<BattleHDState>>,
    frames: Option<Vec<Option<Arc<Picture>>>>,
}

impl ModernBattleHDPending {
    /// Go：`modern_hd_battle_assets.go:363`，`func (pending *modernBattleHDPending) publish()`
    pub(crate) fn publish(self) {
        for change in self.changes {
            if let Ok(mut state) = change.state.lock() {
                match change.frames {
                    Some(frames) => state.frames = frames,
                    None => state.frames.fill(None),
                }
            }
        }
    }
}

/// 兩張畫格表一起發布的交易：兩邊都解碼成功才發布，失敗時兩邊都保留原本的畫格。
///
/// Go：`modern_hd_battle_assets.go:299`，`stageBattleHDBanks` 回傳的 `func()`
#[derive(Debug, Default)]
pub(crate) struct ModernBattleHDStaged {
    figures: ModernBattleHDPending,
    effects: ModernBattleHDPending,
}

impl ModernBattleHDStaged {
    pub(crate) fn publish(self) {
        self.figures.publish();
        self.effects.publish();
    }
}

/// Go：`modern_hd_battle_assets.go:314`，`func stageModernBattleHDResources(entries map[int]*modernBattleHDResource, resources ...int) (*modernBattleHDPending, error)`
///
/// 外層錯誤是硬性失敗（檔案不見或在載入後被改），呼叫端整個交易拒收。延後檢查沒通過的資源整組退回原版畫格
/// （標成 rejected、訊息進收集器），不發布任何一格，也不讓交易因此失敗。
pub(crate) fn stage_modern_battle_hd_resources(
    entries: &BTreeMap<i64, ModernBattleHDResource>,
    resources: &[i64],
) -> Result<ModernBattleHDPending> {
    let mut requested = BTreeSet::new();
    let mut changes = Vec::with_capacity(entries.len());
    // Images are immutable. Share only newly decoded, verified sources within
    // this transaction, retaining independent path/hash/geometry validation.
    let mut decoded = BTreeMap::<String, Arc<Picture>>::new();
    let mut coverage = BTreeMap::<String, ModernHDAlphaCoverage>::new();
    for &resource in resources {
        if !requested.insert(resource) {
            continue;
        }
        let Some(entry) = entries.get(&resource).filter(|entry| !entry.rejected()) else {
            continue;
        };
        if entry.paths.is_empty() {
            return Err(game_err!("modern HD battle: empty registered resource"));
        }
        if entry.state.lock().is_ok_and(|state| state.frames.first().is_some_and(Option::is_some)) {
            continue;
        }
        match stage_modern_battle_hd_resource(entry, resource, &mut decoded, &mut coverage)? {
            Ok(frames) => {
                changes.push(BattleHDChange { state: entry.state.clone(), frames: Some(frames) });
            }
            Err(rejected) => {
                // 延後的檢查失敗：這筆資源整組退回原版畫格，其他資源照常（#317）。
                if let Ok(mut state) = entry.state.lock() {
                    state.rejected = true;
                }
                entry.notices.reject(&rejected);
            }
        }
    }
    for (resource, entry) in entries {
        if !requested.contains(resource) {
            changes.push(BattleHDChange { state: entry.state.clone(), frames: None });
        }
    }
    Ok(ModernBattleHDPending { changes })
}

/// 讀取、核對並解碼一筆資源的全部畫格。外層錯誤是原有的硬性失敗；內層錯誤是載入時延後的檢查沒有通過。
///
/// Go：`modern_hd_battle_assets.go:343`，`func stageModernBattleHDResource(...)`
fn stage_modern_battle_hd_resource(
    entry: &ModernBattleHDResource,
    resource: i64,
    decoded: &mut BTreeMap<String, Arc<Picture>>,
    coverage: &mut BTreeMap<String, ModernHDAlphaCoverage>,
) -> Result<std::result::Result<Vec<Option<Arc<Picture>>>, String>> {
    let mut frames = Vec::with_capacity(entry.paths.len());
    let mut verified = entry.state.lock().map(|state| state.verified.clone()).unwrap_or_default();
    for (index, path) in entry.paths.iter().enumerate() {
        let raw = fd2_formats::vfs::read(path).map_err(|err| game_err!("{err}"))?;
        if sha256_hex(&raw) != entry.hashes[index] {
            return Err(game_err!("modern HD battle: resource {resource} frame {index} changed before preflight"));
        }
        let picture = match decoded.get(&entry.hashes[index]) {
            Some(picture) => picture.clone(),
            None => match decode_precise_png_picture(&raw) {
                Some(picture) => Arc::new(picture),
                // 位元組已通過 SHA-256，解不開是清冊登錄了壞圖，不是檔案在載入後被改。
                None => {
                    return Ok(Err(format!("modern HD battle: resource {resource} frame {index} cannot be decoded")));
                }
            },
        };
        if (picture.width, picture.height) != entry.sizes[index] {
            return Err(game_err!("modern HD battle: resource {resource} frame {index} cannot be preloaded"));
        }
        if let Err(reason) = entry.verify_coverage(&mut verified, index, &picture, coverage) {
            return Ok(Err(format!("modern HD battle: resource {resource} frame {index} {reason}")));
        }
        decoded.insert(entry.hashes[index].clone(), picture.clone());
        frames.push(Some(picture));
    }
    if let Ok(mut state) = entry.state.lock() {
        state.verified = verified;
    }
    Ok(Ok(frames))
}

impl ModernStoryPortraitSet {
    /// 登錄且沒被延後檢查拒收的 FIGANI 動畫資源；Go 的 `battleAnimations[resource]`（被拒收的在 Go 已從 map 刪掉）。
    pub(crate) fn battle_animation(&self, resource: i64) -> Option<&ModernBattleHDResource> {
        self.battle_animations.get(&resource).filter(|entry| !entry.rejected())
    }

    /// 同上，FDOTHER 效果；Go 的 `battleEffects[resource]`。
    pub(crate) fn battle_effect(&self, resource: i64) -> Option<&ModernBattleHDResource> {
        self.battle_effects.get(&resource).filter(|entry| !entry.rejected())
    }

    /// 有任何未被拒收的 FIGANI 動畫。
    pub(crate) fn has_battle_animations(&self) -> bool {
        self.battle_animations.values().any(|entry| !entry.rejected())
    }

    /// Go：`modern_hd_battle_assets.go:238`，`func (set *modernStoryPortraitSet) battleHDFrame(resource, frame int) (image.Image, error)`
    pub(crate) fn battle_hd_frame(&self, resource: i64, frame: i64) -> Result<Option<Arc<Picture>>> {
        modern_battle_hd_frame(&self.battle_animations, resource, frame)
    }

    /// Go：`modern_hd_battle_assets.go:257`，`func (set *modernStoryPortraitSet) prepareBattleHDResources(resources ...int) error`
    ///
    /// 僅在戰鬥結算前呼叫；所有請求成功後一起發布，再釋放其他資源。
    pub(crate) fn prepare_battle_hd_resources(&self, resources: &[i64]) -> Result<()> {
        prepare_modern_battle_hd_resources(&self.battle_animations, resources)
    }

    /// Go：`modern_hd_battle_assets.go:264`，`func (set *modernStoryPortraitSet) prepareBattleHDEffects(resources ...int) error`
    pub(crate) fn prepare_battle_hd_effects(&self, resources: &[i64]) -> Result<()> {
        prepare_modern_battle_hd_resources(&self.battle_effects, resources)
    }

    /// Go：`modern_hd_battle_assets.go:288`，`func (set *modernStoryPortraitSet) prepareBattleHDBanks(figures, effects []int) error`
    ///
    /// 兩個畫格庫都要在所有請求的已登錄來源解碼成功後才一起發布；失敗時兩邊保留原本的畫格。
    pub(crate) fn prepare_battle_hd_banks(&self, figures: &[i64], effects: &[i64]) -> Result<()> {
        self.stage_battle_hd_banks(figures, effects)?.publish();
        Ok(())
    }

    /// Go：`modern_hd_battle_assets.go:299`，`func (set *modernStoryPortraitSet) stageBattleHDBanks(figures, effects []int) (func(), error)`
    ///
    /// Validate/decode before constructing expensive presentation images, but keep both banks unpublished until all
    /// native frame construction has succeeded.
    pub(crate) fn stage_battle_hd_banks(&self, figures: &[i64], effects: &[i64]) -> Result<ModernBattleHDStaged> {
        let figures = stage_modern_battle_hd_resources(&self.battle_animations, figures)?;
        let effects = stage_modern_battle_hd_resources(&self.battle_effects, effects)?;
        Ok(ModernBattleHDStaged { figures, effects })
    }

    /// Go：`modern_hd_battle_assets.go:376`，`func (set *modernStoryPortraitSet) verifyBattleHDResource(archive string, resource int) error`
    ///
    /// 立即做一筆資源延後的解碼與透明度檢查，不發布任何畫格；未通過時和第一次預備相同，退回原版畫格並回傳原因。
    pub(crate) fn verify_battle_hd_resource(&self, archive: &str, resource: i64) -> Result<()> {
        let entries = if archive == "FDOTHER.DAT" { &self.battle_effects } else { &self.battle_animations };
        let Some(entry) = entries.get(&resource).filter(|entry| !entry.rejected()) else {
            return Ok(());
        };
        let rejected = stage_modern_battle_hd_resource(entry, resource, &mut BTreeMap::new(), &mut BTreeMap::new())?;
        if let Err(cause) = rejected {
            if let Ok(mut state) = entry.state.lock() {
                state.rejected = true;
            }
            entry.notices.reject(&cause);
            return Err(GameError::new(cause));
        }
        Ok(())
    }
}

/// Go：`modern_hd_battle_assets.go:245`，`func modernBattleHDFrame(entries map[int]*modernBattleHDResource, resource, frame int) (image.Image, error)`
pub(crate) fn modern_battle_hd_frame(
    entries: &BTreeMap<i64, ModernBattleHDResource>,
    resource: i64,
    frame: i64,
) -> Result<Option<Arc<Picture>>> {
    let Some(entry) = entries.get(&resource).filter(|entry| !entry.rejected()) else {
        return Ok(None);
    };
    let state = entry.state.lock().map_err(|_| game_err!("modern HD battle: frame state poisoned"))?;
    match usize::try_from(frame).ok().and_then(|index| state.frames.get(index)).and_then(Option::as_ref) {
        Some(picture) => Ok(Some(picture.clone())),
        None => Err(game_err!("modern HD battle: frame was not preflighted")),
    }
}

/// Go：`modern_hd_battle_assets.go:271`，`func prepareModernBattleHDResources(entries map[int]*modernBattleHDResource, resources ...int) error`
pub(crate) fn prepare_modern_battle_hd_resources(
    entries: &BTreeMap<i64, ModernBattleHDResource>,
    resources: &[i64],
) -> Result<()> {
    stage_modern_battle_hd_resources(entries, resources)?.publish();
    Ok(())
}

#[cfg(test)]
#[path = "modern_hd_battle_assets_test.rs"]
pub(crate) mod tests;

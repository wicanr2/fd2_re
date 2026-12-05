//! Go 來源：`remake/cmd/fd2/modern_hd_battle_camera.go`（112 行）。
//!
//! 骨架：Go 檔的 6 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! #333 第一片：設定檔與載入器。鏡頭幾何與裁切（`modernBattleCamera*`、`presentationZoom`）屬第二片。

use std::path::Path;

use serde::Deserialize;

use super::*;

/// Go：`modern_hd_battle_camera.go:16`，`const modernBattlePresentationRole`
pub(crate) const MODERN_BATTLE_PRESENTATION_ROLE: &str = "battle_presentation_profile";

/// Go：`modern_hd_battle_camera.go:18`，`type modernBattlePresentationProfile`
///
/// 載入器只接受 `schema_version` 1、`max_zoom` 1.07、`impact_hold_frames` 4。`max_zoom` 是浮點數，所以不 derive `Eq`；
/// 驗證後的值恆為 1.07，不會是 NaN，手動標 `Eq` 讓主題集合維持 `Eq`。
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ModernBattlePresentationProfile {
    /// Go 標籤：`json:"schema_version"`
    pub(crate) schema_version: i64,
    /// Go 標籤：`json:"max_zoom"`
    pub(crate) max_zoom: f64,
    /// Go 標籤：`json:"impact_hold_frames"`
    pub(crate) impact_hold_frames: i64,
}

impl Eq for ModernBattlePresentationProfile {}

/// Go：`modern_hd_battle_camera.go:24`，`func loadModernBattlePresentation(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
///
/// `present` 是已載入的設定（重複登錄拒收）；成功時回傳驗證過的設定，由呼叫端發布。
pub(crate) fn load_modern_battle_presentation(
    present: Option<&ModernBattlePresentationProfile>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
) -> Result<ModernBattlePresentationProfile> {
    if present.is_some()
        || asset.role != MODERN_BATTLE_PRESENTATION_ROLE
        || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
        || asset.consumer_contract != "hd1_battle_presentation_v1"
        || theme_file_extension(&asset.file) != Some("json")
    {
        return Err(game_err!("modern battle presentation: invalid asset contract"));
    }
    let raw = fd2_formats::vfs::read(root.join(&asset.file)).ok().filter(|raw| raw.len() <= 4096);
    let Some(raw) = raw.filter(|raw| modern_physical_sfx_digest(raw, &asset.sha256)) else {
        return Err(game_err!("modern battle presentation: digest mismatch"));
    };
    let mut stream = serde_json::Deserializer::from_slice(&raw).into_iter::<ModernBattlePresentationProfile>();
    let profile = match stream.next() {
        Some(Ok(profile))
            if profile.schema_version == 1 && profile.max_zoom == 1.07 && profile.impact_hold_frames == 4 =>
        {
            profile
        }
        _ => return Err(game_err!("modern battle presentation: unsupported profile")),
    };
    // Go：`decoder.Decode(new(any)) != io.EOF`，檔案不得在設定之後還有任何 JSON 值。
    if stream.next().is_some() {
        return Err(game_err!("modern battle presentation: trailing data"));
    }
    Ok(profile)
}

/// The two native panels are independently bound only when every source byte matches. Partial scroll panels do not
/// admit a camera and retain their owner.
///
/// Go：`modern_hd_battle_camera.go:51`，`func modernBattleCameraBase(sources *modernHDBattleSources) ([]byte, bool)`
pub(crate) fn modern_battle_camera_base(sources: &ModernHDBattleSources) -> Option<Vec<u8>> {
    if sources.base.len() != 64000 {
        return None;
    }
    let mut panels = BTreeSet::<(i64, i64, i64, i64)>::new();
    let mut scenery = false;
    for source in &sources.base_scenery {
        if source.archive == "BG.DAT" || source.archive == "TAI.DAT" {
            scenery = true;
        }
        let f = &source.frame;
        if source.panel_text.is_some()
            && source.dx == 0
            && source.dy == 0
            && source.clip.is_none()
            && f.width == 149
            && f.height == 42
        {
            panels.insert((f.x, f.y, f.x + f.width, f.y + f.height));
        }
    }
    let want = [(171, 4, 320, 46), (0, 154, 149, 196)];
    if !scenery || panels.len() != 2 || !want.iter().all(|panel| panels.contains(panel)) {
        return None;
    }
    let mut base = sources.base.clone();
    for (x0, y0, x1, y1) in want {
        for y in y0..y1 {
            base[(y * 320 + x0) as usize..(y * 320 + x1) as usize].fill(0);
        }
    }
    Some(base)
}

/// Go：`modern_hd_battle_camera.go:89`，`func modernBattleCameraGeometry(geometry *ebiten.GeoM, zoom float64, bounds image.Rectangle)`
pub(crate) fn modern_battle_camera_geometry(geometry: &mut GeoM, zoom: f64, bounds: Rectangle) {
    if zoom <= 1.0 {
        return;
    }
    geometry.scale(zoom, zoom);
    geometry.translate((1.0 - zoom) * rect_dx(&bounds) as f64 / 2.0, (1.0 - zoom) * rect_dy(&bounds) as f64 / 2.0);
}

/// Go：`modern_hd_battle_camera.go:97`，`func modernBattleCameraClip(rect image.Rectangle, zoom float64) image.Rectangle`
pub(crate) fn modern_battle_camera_clip(r: Rectangle, zoom: f64) -> Rectangle {
    if zoom <= 1.0 {
        return r;
    }
    let x = (1.0 - zoom) * MODERN_HD_WIDTH as f64 / 2.0;
    let y = (1.0 - zoom) * MODERN_HD_HEIGHT as f64 / 2.0;
    Rectangle {
        min: Point { x: (r.min.x as f64 * zoom + x).floor() as i64, y: (r.min.y as f64 * zoom + y).floor() as i64 },
        max: Point { x: (r.max.x as f64 * zoom + x).ceil() as i64, y: (r.max.y as f64 * zoom + y).ceil() as i64 },
    }
}

impl Game {
    /// Go：`modern_hd_battle_camera.go:107`，`func (g *Game) modernPhysicalImpactHoldMillis(impact bool) float64`
    pub(crate) fn modern_physical_impact_hold_millis(&self, impact: bool) -> f64 {
        let Some(profile) = self.modern_story_portraits.as_ref().and_then(|set| set.battle_presentation.as_ref())
        else {
            return 0.0;
        };
        if !impact {
            return 0.0;
        }
        profile.impact_hold_frames as f64 * 1000.0 / 60.0
    }
}

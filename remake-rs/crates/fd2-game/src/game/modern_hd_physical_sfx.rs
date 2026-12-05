//! Go 來源：`remake/cmd/fd2/modern_hd_physical_sfx.go`（113 行）。
//!
//! 骨架：Go 檔的 6 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! #333 第一片：清冊載入器與五個撞擊音效的群組檢查。
//!
//! Go 在載入時就把 Ogg Vorbis 解成 44.1 kHz 雙聲道 PCM；Rust 的 `fd2-game` 與其他音效庫一致，只保存已核對的 Ogg
//! 位元組，解碼在外殼（`fd2-app` 的 `go_vorbis` 鏈）播放時做。載入器照 Go 核對標頭與解碼後長度上限，後者以最後
//! 一個 Ogg 頁的取樣位置換算（KNOWN_DIFFERENCES `physical-sfx-encoded`）。

use std::path::Path;

use super::*;

/// Go：`modern_hd_physical_sfx.go:16`，`const modernPhysicalSFXRole`
pub(crate) const MODERN_PHYSICAL_SFX_ROLE: &str = "battle_physical_sfx_hd";

/// Go：`modern_hd_physical_sfx.go:18`，`func modernPhysicalImpactCue(bank, cue int) bool`
pub(crate) fn modern_physical_impact_cue(bank: i64, cue: i64) -> bool {
    bank == 49 && matches!(cue, 1 | 3..=5) || bank == 53 && cue == 2
}

/// Go：`modern_hd_physical_sfx.go:22`，`func modernPhysicalSFXDigest(raw []byte, want string) bool`
pub(crate) fn modern_physical_sfx_digest(raw: &[u8], want: &str) -> bool {
    want.len() == 64 && sha256_hex(raw) == want
}

/// 最後一個帶有效取樣位置的 Ogg 頁的取樣位置；頁結構不合法時回 `None`。
fn ogg_last_granule(raw: &[u8]) -> Option<u64> {
    let (mut at, mut last) = (0usize, None);
    while at + 27 <= raw.len() {
        if &raw[at..at + 4] != b"OggS" {
            return None;
        }
        let granule = u64::from_le_bytes(raw[at + 6..at + 14].try_into().ok()?);
        let segments = usize::from(raw[at + 26]);
        let table = raw.get(at + 27..at + 27 + segments)?;
        let body: usize = table.iter().map(|&n| usize::from(n)).sum();
        if granule != u64::MAX {
            last = Some(granule);
        }
        at += 27 + segments + body;
    }
    (at == raw.len()).then_some(last).flatten()
}

/// Go：`modern_hd_physical_sfx.go:30`，`func decodeModernPhysicalSFX(raw []byte, rate, channels int) ([]byte, error)`
///
/// 標頭檢查照 Go；Go 之後解碼成 PCM 並檢查 `0 < len <= 44100*4*2` 且為 4 的倍數。Rust 不解碼，回傳核對過的 Ogg
/// 位元組，長度上限以最後一頁的取樣位置換成 44.1 kHz 取樣數（`G * 44100 / 48000`）檢查。
pub(crate) fn decode_modern_physical_sfx(raw: &[u8], rate: i64, channels: i64) -> Result<Vec<u8>> {
    let identifier = raw.windows(7).position(|window| window == b"\x01vorbis");
    let format_ok = raw.len() <= 1 << 20
        && raw.len() >= 64
        && &raw[..4] == b"OggS"
        && identifier.is_some_and(|at| {
            at + 30 <= raw.len()
                && u32::from_le_bytes([raw[at + 7], raw[at + 8], raw[at + 9], raw[at + 10]]) == 0
                && i64::from(raw[at + 11]) == channels
                && i64::from(u32::from_le_bytes([raw[at + 12], raw[at + 13], raw[at + 14], raw[at + 15]])) == rate
        })
        && rate == 48000
        && channels == 1;
    if !format_ok {
        return Err(game_err!("modern physical sound: invalid Vorbis format"));
    }
    const MAXIMUM: u64 = 44100 * 4 * 2;
    let samples = ogg_last_granule(raw).map(|granule| granule * 44100 / 48000).unwrap_or(0);
    if samples == 0 || samples * 4 > MAXIMUM {
        return Err(game_err!("modern physical sound: invalid decoded duration"));
    }
    Ok(raw.to_vec())
}

/// Go：`modern_hd_physical_sfx.go:52`，`func loadModernPhysicalSFX(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
pub(crate) fn load_modern_physical_sfx(
    set: &mut BTreeMap<[i64; 2], Vec<u8>>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
) -> Result<()> {
    load_modern_physical_sfx_from(set, asset, root, Path::new(&separated_asset_path("sfx")))
}

/// 同 [`load_modern_physical_sfx`]，原版音效庫的中繼資料目錄由呼叫端指定（測試不碰行程環境變數）。
pub(crate) fn load_modern_physical_sfx_from(
    set: &mut BTreeMap<[i64; 2], Vec<u8>>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
    sfx_root: &Path,
) -> Result<()> {
    if asset.role != MODERN_PHYSICAL_SFX_ROLE
        || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
        || asset.consumer_contract != "physical_impact_ogg_v1"
        || asset.source_archive != "FDOTHER.DAT"
        || asset.cue_ids.is_empty()
        || theme_file_extension(&asset.file) != Some("ogg")
    {
        return Err(game_err!("modern physical sound: invalid asset contract"));
    }
    let mut seen = BTreeSet::new();
    for &cue in &asset.cue_ids {
        if !modern_physical_impact_cue(asset.source_resource, cue)
            || !seen.insert(cue)
            || set.get(&[asset.source_resource, cue]).is_some_and(|pcm| !pcm.is_empty())
        {
            return Err(game_err!("modern physical sound: duplicate or unsupported cue"));
        }
    }
    let metadata = sfx_root.join(format!("FDOTHER_{:03}", asset.source_resource)).join("resource.json");
    match fd2_formats::vfs::read(&metadata) {
        Ok(raw) if modern_physical_sfx_digest(&raw, &asset.source_metadata_sha256) => {}
        _ => return Err(game_err!("modern physical sound: source metadata mismatch")),
    }
    let raw = match fd2_formats::vfs::read(root.join(&asset.file)) {
        Ok(raw) if modern_physical_sfx_digest(&raw, &asset.sha256) => raw,
        _ => return Err(game_err!("modern physical sound: asset digest mismatch")),
    };
    let pcm = decode_modern_physical_sfx(&raw, asset.sample_rate, asset.channels)?;
    for &cue in &asset.cue_ids {
        set.insert([asset.source_resource, cue], pcm.clone());
    }
    Ok(())
}

/// Go：`modern_hd_physical_sfx.go:100`，`func validateModernPhysicalSFXGroup(set *modernStoryPortraitSet) error`
pub(crate) fn validate_modern_physical_sfx_group(set: &BTreeMap<[i64; 2], Vec<u8>>) -> Result<()> {
    if set.is_empty() {
        return Ok(());
    }
    if set.len() != 5 {
        return Err(game_err!("modern physical sound: incomplete impact group"));
    }
    for key in [[49, 1], [49, 3], [49, 4], [49, 5], [53, 2]] {
        if set.get(&key).is_none_or(Vec::is_empty) {
            return Err(game_err!("modern physical sound: incomplete impact group"));
        }
    }
    Ok(())
}

impl Game {
    /// Go：`modern_hd_physical_sfx.go:90`，`func (g *Game) modernPhysicalSound(bank, cue int, original []byte) []byte`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn modern_physical_sound(&self, bank: i64, cue: i64, original: &[u8]) -> Vec<u8> {
        let Some(set) = self.modern_story_portraits.as_ref() else {
            return original.to_vec();
        };
        if original.is_empty() {
            return original.to_vec();
        }
        match set.physical_sfx.get(&[bank, cue]) {
            Some(pcm) if !pcm.is_empty() => pcm.clone(),
            _ => original.to_vec(),
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_physical_sfx_test.rs"]
mod tests;

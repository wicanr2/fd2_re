//! Go 來源：`remake/cmd/fd2/modern_hd_item_panel_chrome.go`（251 行）。
//!
//! #330 第六片：單位狀態與道具面板的外框（三個區域各一份原生細斜角外框）。整備的狀態面板
//! （`prepareModernHDPreparationStatus`）只用 `modernHDItemPanelSourceSeal` 與 `prepareModernHDItemPanelChrome`；
//! `ensureModernHDItemPanelChrome`、`preflightModernHDItemPanel`、`modernHDItemPanelPlacements`、
//! `appendModernHDItemPanelChrome`、`stageModernHDItemPanels` 屬單位狀態與道具面板（#331），沒有移植。
//!
//! 偏離 Go 的地方：函式收 [`ItemPanelSource`]（借用，不複製素材）；`d.itemChrome` 的凍結快取以 `frozen` 參數傳入；
//! 封印是 Rust 自己的位元組序列（只與自己比對）。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_item_panel_chrome.go:15`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDItemPanelChrome {
    pub(crate) seal: [u8; 32],
    pub(crate) frames: [ModernHDDialogueChrome; 3],
    pub(crate) art: [Rectangle; 3],
}

/// Go：`modern_hd_item_panel_chrome.go:21`，`func modernHDItemPanelSourceSeal(d *nativeUnitStatusData, palette color.Palette) [32]byte`
pub(crate) fn modern_hd_item_panel_source_seal(d: &ItemPanelSource<'_>, palette: &ColorPalette) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update((d.base.len() as u64).to_le_bytes());
    h.update(d.base);
    for i in 1..=17 {
        let cell = d.raw_cell(i);
        h.update(cell.width.to_le_bytes());
        h.update(cell.height.to_le_bytes());
        h.update((cell.pixels.len() as u64).to_le_bytes());
        h.update(&cell.pixels);
    }
    for entry in [&d.assets.item_panel_upper, &d.assets.item_panel_bottom] {
        h.update(entry.width.to_le_bytes());
        h.update(entry.height.to_le_bytes());
        h.update((entry.pixels.len() as u64).to_le_bytes());
        h.update(&entry.pixels);
    }
    for c in palette {
        h.update([c.r, c.g, c.b, c.a]);
    }
    h.finalize().into()
}

/// Go：`modern_hd_item_panel_chrome.go:33`，`func prepareModernHDItemPanelChrome(d *nativeUnitStatusData, palette color.Palette) (*modernHDItemPanelChrome, error)`
///
/// 簽名改寫：`frozen` 是 Go 的 `d.itemChrome`。
pub(crate) fn prepare_modern_hd_item_panel_chrome(
    d: &ItemPanelSource<'_>,
    palette: &ColorPalette,
    frozen: Option<&Arc<ModernHDItemPanelChrome>>,
) -> Result<Arc<ModernHDItemPanelChrome>> {
    if d.base.len() != 64000 {
        return Err(GameError::new("modern HD item panel: source unavailable"));
    }
    for (entry, (w, h)) in [(&d.assets.item_panel_upper, (223, 86)), (&d.assets.item_panel_bottom, (310, 99))] {
        if entry.width != w || entry.height != h || entry.pixels.len() as i64 != w * h {
            return Err(GameError::new("modern HD item panel: artwork source shape differs"));
        }
    }
    let seal = modern_hd_item_panel_source_seal(d, palette);
    if let Some(frozen) = frozen {
        if frozen.seal != seal {
            return Err(GameError::new("modern HD item panel: changed frozen source"));
        }
        return Ok(frozen.clone());
    }
    let mut cells = vec![fdother::RawCell::default(); 18];
    for (i, cell) in cells.iter_mut().enumerate().skip(1) {
        *cell = d.raw_cell(i as i64);
    }
    let Some(frame) = freeze_modern_hd_dialogue_chrome(&cells, palette)? else {
        return Err(GameError::new("modern HD item panel: dialogue chrome unavailable"));
    };
    Ok(Arc::new(ModernHDItemPanelChrome {
        seal,
        frames: [frame.clone(), frame.clone(), frame],
        art: [rect(5, 7, 91, 93), rect(92, 7, 315, 93), rect(5, 94, 315, 193)],
    }))
}

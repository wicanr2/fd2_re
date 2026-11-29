//! Go 來源：`remake/cmd/fd2/modern_hd_item_panel_chrome.go`（251 行）。
//!
//! #330 第六片：單位狀態與道具面板的外框（三個區域各一份原生細斜角外框）。整備的狀態面板
//! （`prepareModernHDPreparationStatus`）只用 `modernHDItemPanelSourceSeal` 與 `prepareModernHDItemPanelChrome`。
//! #331 第一片：`ensureModernHDItemPanelChrome`、`preflightModernHDItemPanel`、`modernHDItemPanelPlacements`、
//! `appendModernHDItemPanelChrome`、`stageModernHDItemPanels`（單位狀態、道具面板、教會狀態檢視共用）。
//!
//! 偏離 Go 的地方：函式收 [`ItemPanelSource`]（借用，不複製素材）；`d.itemChrome` 的凍結快取以 `frozen` 參數傳入；
//! 封印是 Rust 自己的位元組序列（只與自己比對）。`Game` 上的方法收 `&mut NativeUnitStatusData`：呼叫端先把資料從
//! 它的擁有者（`nativePlayerStatus`、`nativeItemPanelText`、`churchStatusData`、教會工作的 `statusText`）取出，用完放回，
//! 不與 `&mut self`（字型、主題）同時借用。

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

/// 單位狀態面板的 HD 快取一組（Go 寫進 `d.itemChrome`、`itemValues`、`rowLabels`、`itemIcons` 的四個指標）。
#[derive(Clone, Default)]
pub(crate) struct PreparedItemPanel {
    chrome: Option<Arc<ModernHDItemPanelChrome>>,
    values: Option<Arc<ModernHDItemPanelValues>>,
    rows: Option<Arc<ModernHDItemRowLabels>>,
    icons: Option<Arc<ModernHDItemPanelIcons>>,
}

impl PreparedItemPanel {
    fn publish(self, d: &mut NativeUnitStatusData) {
        (d.item_chrome, d.item_values, d.row_labels, d.item_icons) = (self.chrome, self.values, self.rows, self.icons);
    }
}

/// 四步準備（外框、數值、列標籤、圖示）。`font` 為 `None` 時：`require_font` 為真回錯（`ensureModernHDItemPanelChrome`），
/// 否則只有外框（`preflightModernHDItemPanel`、`stageModernHDItemPanels` 的 `g.font != nil` 守門）。
fn prepare_item_panel(
    d: &NativeUnitStatusData,
    palette: &ColorPalette,
    mut font: Option<&mut Font>,
    set: Option<&ModernStoryPortraitSet>,
    require_font: bool,
) -> Result<PreparedItemPanel> {
    let src = d.source();
    let chrome = prepare_modern_hd_item_panel_chrome(&src, palette, d.item_chrome.as_ref())?;
    if font.is_none() && !require_font {
        return Ok(PreparedItemPanel { chrome: Some(chrome), ..Default::default() });
    }
    let values = prepare_modern_hd_item_panel_values(&src, palette, font.as_deref_mut(), d.item_values.as_ref())?;
    let rows = prepare_modern_hd_item_row_labels(&src, palette, font, d.row_labels.as_ref())?;
    let icons = prepare_modern_hd_item_panel_icons(
        Some(&src),
        palette,
        set,
        Some(&values),
        Some(&rows),
        d.item_icons.as_ref(),
    )?;
    Ok(PreparedItemPanel { chrome: Some(chrome), values: Some(values), rows: Some(rows), icons })
}

/// The complete source rectangle moves first; only then does the native
/// memmove region clip it. A clipped edge is never a newly drawn border.
///
/// Go：`modern_hd_item_panel_chrome.go:130`，`func modernHDItemPanelPlacements(c *modernHDItemPanelChrome, regions []battle.NativeItemPanelRegion) []modernHDDialoguePanel`
///
/// 簽名改寫：每個面板附它對應的外框索引（Go 比 `&c.frames[i]` 的指標）。
pub(crate) fn modern_hd_item_panel_placements(
    c: &ModernHDItemPanelChrome,
    regions: &[battle::NativeItemPanelRegion],
) -> Vec<(usize, ModernHDDialoguePanel)> {
    let Ok(full) = battle::native_item_panel_frame_for(0) else {
        return Vec::new();
    };
    let originals = [full.left, full.upper, full.bottom];
    let mut result = Vec::new();
    for region in regions {
        if !region.enabled || region.width <= 0 || region.height <= 0 {
            continue;
        }
        let source =
            rect(region.source_x, region.source_y, region.source_x + region.width, region.source_y + region.height);
        for (i, original) in originals.iter().enumerate() {
            let base = rect(
                original.source_x,
                original.source_y,
                original.source_x + original.width,
                original.source_y + original.height,
            );
            if !rect_in(source, base) {
                continue;
            }
            let offset = Point { x: region.dest_x - region.source_x, y: region.dest_y - region.source_y };
            result.push((
                i,
                ModernHDDialoguePanel {
                    chrome: Some(c.frames[i].clone()),
                    rect: rect_add(c.art[i], offset),
                    clip: rect_add(source, offset),
                    status: true,
                    ..Default::default()
                },
            ));
            break;
        }
    }
    result
}

/// 單位狀態與道具面板暫換進主題時的預備結果（Go `stageModernHDItemPanels` 的 `pending`）。
#[derive(Default)]
pub(crate) struct StagedItemPanels {
    items: Vec<(ItemPanelOwner, PreparedItemPanel)>,
}

/// `stageModernHDItemPanels` 預備的資料擁有者。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemPanelOwner {
    ItemPanel,
    PlayerStatus,
    PlayerStatusText,
    ChurchStatus,
    ChurchJobStatusText,
}

impl StagedItemPanels {
    /// Go 回傳的 `publish` 閉包：把預備的快取寫回各擁有者。
    pub(crate) fn publish(self, g: &mut Game) {
        for (owner, prepared) in self.items {
            let data = match owner {
                ItemPanelOwner::ItemPanel => g.native_item_panel_text.as_mut().map(|t| &mut t.data),
                ItemPanelOwner::PlayerStatus => g.native_player_status.as_mut().and_then(|s| s.data.as_mut()),
                ItemPanelOwner::PlayerStatusText => {
                    g.native_player_status.as_mut().and_then(|s| s.text.as_mut()).map(|t| &mut t.data)
                }
                ItemPanelOwner::ChurchStatus => g.church_status_data.as_mut(),
                ItemPanelOwner::ChurchJobStatusText => {
                    g.native_class_ui_job.as_mut().and_then(|job| job.status_text.as_mut()).map(|t| &mut t.data)
                }
            };
            if let Some(data) = data {
                prepared.publish(data);
            }
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }
}

impl Game {
    /// Go：`modern_hd_item_panel_chrome.go:67`，`func (g *Game) ensureModernHDItemPanelChrome(d *nativeUnitStatusData, palette color.Palette) bool`
    ///
    /// HD 文字層開著時，為這份狀態資料備齊四個凍結快取（失敗寫 `loadErr`、回 false）。沒有 HD 文字層什麼都不做。
    pub(crate) fn ensure_modern_hd_item_panel_chrome(
        &mut self,
        d: &mut NativeUnitStatusData,
        palette: &ColorPalette,
    ) -> bool {
        if self.modern_hd_text.is_none() {
            return true;
        }
        let Self { font, interface_mode, modern_story_portraits, modern_theme_cache, .. } = self;
        let set = interface_theme(
            interface_mode,
            modern_story_portraits.as_ref(),
            modern_theme_cache.as_ref(),
            modern_story_portraits.as_ref(),
        );
        match prepare_item_panel(d, palette, font.as_mut(), set, true) {
            Ok(prepared) => {
                prepared.publish(d);
                true
            }
            Err(err) => {
                self.load_err = err.message().to_string();
                false
            }
        }
    }

    /// Go：`modern_hd_item_panel_chrome.go:98`，`func (g *Game) preflightModernHDItemPanel(d *nativeUnitStatusData, palette color.Palette) bool`
    ///
    /// HD 介面開著時，開面板之前先備好外框；有字型再備數值、列標籤與圖示。介面不是 HD 回 true、不動 `d`。
    pub(crate) fn preflight_modern_hd_item_panel(
        &mut self,
        d: &mut NativeUnitStatusData,
        palette: &ColorPalette,
    ) -> bool {
        if !self.modern_hd_interface_enabled() {
            return true;
        }
        let Self { font, interface_mode, modern_story_portraits, modern_theme_cache, .. } = self;
        let set = interface_theme(
            interface_mode,
            modern_story_portraits.as_ref(),
            modern_theme_cache.as_ref(),
            modern_story_portraits.as_ref(),
        );
        match prepare_item_panel(d, palette, font.as_mut(), set, false) {
            Ok(prepared) => {
                prepared.publish(d);
                true
            }
            Err(err) => {
                self.load_err = err.message().to_string();
                false
            }
        }
    }

    /// Go：`modern_hd_item_panel_chrome.go:161`，`func (g *Game) appendModernHDItemPanelChrome(d *nativeUnitStatusData, regions []battle.NativeItemPanelRegion, commands bool)`
    pub(crate) fn append_modern_hd_item_panel_chrome(
        &mut self,
        d: &NativeUnitStatusData,
        regions: &[battle::NativeItemPanelRegion],
        commands: bool,
    ) {
        let (Some(text), Some(chrome)) = (self.modern_hd_text.as_mut(), d.item_chrome.as_ref()) else {
            return;
        };
        for (i, mut panel) in modern_hd_item_panel_placements(chrome, regions) {
            if i == 1 {
                panel.values = d.item_icons.as_ref().map(|icons| icons.upper.clone()).or_else(|| d.item_values.clone());
            }
            if i == 2
                && let Some(rows) = d.row_labels.as_ref()
            {
                panel.values = if commands {
                    rows.commands.clone()
                } else if let Some(icons) = d.item_icons.as_ref() {
                    Some(icons.items.clone())
                } else {
                    rows.items.clone()
                };
            }
            text.panels.push(panel);
        }
    }

    /// 主題暫換前，為目前開著的單位狀態、道具面板與教會狀態檢視備齊四個凍結快取，全部成功才回傳（失敗時主題不變）。
    ///
    /// Go：`modern_hd_item_panel_chrome.go:184`，`func (g *Game) stageModernHDItemPanels(set *modernStoryPortraitSet) (func(), error)`
    ///
    /// 簽名改寫：回傳 [`StagedItemPanels`]（呼叫 `publish`）。`set` 沒有 HD 時什麼都不備。字型取 `g.font`。
    pub(crate) fn stage_modern_hd_item_panels(
        &mut self,
        set: Option<&ModernStoryPortraitSet>,
    ) -> Result<StagedItemPanels> {
        let mut staged = StagedItemPanels { items: Vec::new() };
        if !set.is_some_and(|set| set.has_hd) {
            return Ok(staged);
        }
        let ui_palette = self.native_ui_palette.clone();
        let class_palette = self.native_class_ui.as_ref().map(|ui| ui.palette.clone());
        let font = &mut self.font;
        let mut add =
            |owner: ItemPanelOwner, data: Option<&NativeUnitStatusData>, palette: &ColorPalette| -> Result<()> {
                let Some(data) = data else {
                    return Ok(());
                };
                staged.items.push((owner, prepare_item_panel(data, palette, font.as_mut(), set, false)?));
                Ok(())
            };
        add(ItemPanelOwner::ItemPanel, self.native_item_panel_text.as_ref().map(|t| &t.data), &ui_palette)?;
        if let Some(p) = self.native_player_status.as_ref() {
            add(ItemPanelOwner::PlayerStatus, p.data.as_ref(), &ui_palette)?;
            add(ItemPanelOwner::PlayerStatusText, p.text.as_ref().map(|t| &t.data), &ui_palette)?;
        }
        if let Some(palette) = class_palette {
            add(ItemPanelOwner::ChurchStatus, self.church_status_data.as_ref(), &palette)?;
            let job_text = self.native_class_ui_job.as_ref().and_then(|job| job.status_text.as_ref());
            add(ItemPanelOwner::ChurchJobStatusText, job_text.map(|t| &t.data), &palette)?;
        }
        Ok(staged)
    }
}

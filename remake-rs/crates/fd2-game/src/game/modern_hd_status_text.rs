//! Go 來源：`remake/cmd/fd2/modern_hd_status_text.go`（50 行）。
//!
//! #331 第一片：HD 的 `itemChrome`、`itemValues`、`rowLabels`、`itemIcons` 凍結快取（Arc 共用）與
//! `drawModernHDUnitStatus`。

use super::*;

/// This snapshot belongs to the open panel. Live unit state, display themes,
/// and the indexed animation buffers have independent lifetimes.
///
/// Go：`modern_hd_status_text.go:15`
///
/// 不 derive `Debug`／`PartialEq`：`battle::NativeItemPanelDataAssets` 沒有實作。HD 的四個凍結快取（Go 的
/// `itemChrome`、`itemValues`、`rowLabels`、`itemIcons` 指標）以 `Arc` 共用，快照複製時共用同一份。
#[derive(Clone, Default)]
pub(crate) struct NativeUnitStatusData {
    pub(crate) record: Vec<u8>,
    pub(crate) base: Vec<u8>,
    pub(crate) item_rows: Vec<u8>,
    pub(crate) assets: battle::NativeItemPanelDataAssets,
    pub(crate) command_ids: Vec<i64>,
    pub(crate) command_book: Vec<battle::NativeCommandRecord>,
    pub(crate) item_chrome: Option<Arc<ModernHDItemPanelChrome>>,
    pub(crate) item_values: Option<Arc<ModernHDItemPanelValues>>,
    pub(crate) row_labels: Option<Arc<ModernHDItemRowLabels>>,
    pub(crate) item_icons: Option<Arc<ModernHDItemPanelIcons>>,
}

/// Go：`modern_hd_status_text.go:11`
pub(crate) const NATIVE_PLAYER_STATUS_COMMANDS: &str = "commands";

impl NativeUnitStatusData {
    /// HD 面板函式讀的唯讀來源（借用，不複製素材）。
    pub(crate) fn source(&self) -> ItemPanelSource<'_> {
        ItemPanelSource {
            record: &self.record,
            base: &self.base,
            item_rows: &self.item_rows,
            assets: &self.assets,
            command_ids: &self.command_ids,
            command_book: &self.command_book,
        }
    }

    /// 在底圖上畫能力值，再畫物品列（`commands=false`）或指令列（`commands=true`）。
    ///
    /// Go：`modern_hd_status_text.go:26`，`func (d *nativeUnitStatusData) compose(assets battle.NativeItemPanelDataAssets, commands bool) ([]byte, bool)`
    pub(crate) fn compose(&self, assets: &battle::NativeItemPanelDataAssets, commands: bool) -> Option<Vec<u8>> {
        if self.base.len() != 320 * 200 {
            return None;
        }
        let mut frame = self.base.clone();
        battle::render_native_item_panel_data(assets, &self.record, &mut frame).ok()?;
        if commands {
            if self.command_ids.is_empty() {
                return None;
            }
            battle::render_native_command_overlay(assets, &self.command_ids, &self.command_book, -1, &mut frame)
                .ok()?;
        } else {
            battle::render_native_item_panel_rows(assets, &self.record, -1, &self.item_rows, &mut frame).ok()?;
        }
        Some(frame)
    }
}

impl Game {
    /// Go：`modern_hd_status_text.go:47`，`func (g *Game) drawModernHDUnitStatus(screen *ebiten.Image, source []byte, data *nativeUnitStatusData, commands bool, palette color.Palette) bool`
    ///
    /// 簽名改寫：`data` 是 `Option<&mut>`（Go 的指標可為 nil，函式會寫入它的凍結快取）。
    pub(crate) fn draw_modern_hd_unit_status(
        &mut self,
        screen: &mut Picture,
        source: &[u8],
        data: Option<&mut NativeUnitStatusData>,
        commands: bool,
        palette: &ColorPalette,
    ) -> bool {
        let Some(regions) = native_church_panel_regions(0) else {
            return false;
        };
        self.draw_modern_hd_status_regions(screen, source, data, commands, palette, &regions)
    }
}

#[cfg(test)]
#[path = "modern_hd_status_test.rs"]
mod tests;

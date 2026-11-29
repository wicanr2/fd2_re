//! Go 來源：`remake/cmd/fd2/modern_hd_service_icons.go`（250 行）與 `modern_hd_item_panel_icons.go` 的
//! `modernUIRawDescription`。
//!
//! #330 第四片：HD 圖示（144×120 的原生 24×20 圖格六倍重繪）的型別、放置與圖層。設施的服務選單
//! （`appendModernHDServiceIcons`）、物品列與教會費用的 `$`（`modern_hd_facility_item_rows.rs`、
//! `modern_hd_church_fee_currency.rs`）都產生 [`ModernHDServiceIconPlacement`]，`DrawFinalScreen` 依序貼在文字之後。
//!
//! 未移植：主題清冊的圖示載入（`loadModernHDServiceIcon`、`loadModernUIPanelIcon`、`validateModernHDServiceIconGroup`）。
//! Rust 的主題因此沒有 `ui_service_icons`、`ui_panel_icons`，與 Go 載入一份沒有這些圖示的主題相同；清冊宣告了圖示卻沒載入時，
//! HD 介面的產生函式在 `modernHDText` 非 nil 時 `todo!`（見 [`ModernStoryPortraitSet::ui_icons_declared`]）。

use super::*;

/// Go：`modern_hd_service_icons.go:20`，`var modernServiceMetadata`：來源資源編號 → 資源描述檔 SHA-256。
pub(crate) fn modern_service_metadata(resource: i64) -> Option<&'static str> {
    match resource {
        12 => Some("9a80b9a9d23b0d89d242c785900fbcf1a7048f540fbc609ae125d37a05a6a775"),
        13 => Some("4cb14409dbd9d2eb25fdf4d6a50f5f8a19e1313094e3d16ac3f71fce694491c5"),
        14 => Some("fabec30f3791617f5449239ac235bbeb69cf0b8ba51ad1ff9cc2e357c2728a12"),
        29 => Some("732b27ddb48a416d4efa0ff61355f446bacc10083726792b813370e31f6bb096"),
        63 => Some("c461d881cdfef918c09bcbdd7940d556b74e554a543f18509981b2b18831c838"),
        _ => None,
    }
}

/// Go：`modern_hd_item_panel_icons.go:24`，`modernUIPanelIcon`：FDOTHER #5 面板圖格（物品列的類別與屬性標籤等）的 HD 重繪。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernUIPanelIcon {
    pub(crate) native: ModernLMIHDDescriptor,
    pub(crate) picture: Arc<Picture>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_service_icons.go:28`
///
/// 簽名改寫：`picture` 是 `Arc<Picture>`（Go 是 `*image.RGBA`，另有 `gpu *ebiten.Image` 快取，外殼以 `Arc` 位址判斷
/// 要不要重傳貼圖）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDServiceIcon {
    pub(crate) native: ModernLMIHDDescriptor,
    pub(crate) picture: Arc<Picture>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_service_icons.go:34`
#[derive(Debug, Clone)]
pub(crate) struct ModernHDServiceIconPlacement {
    pub(crate) icon: Arc<ModernHDServiceIcon>,
    /// Native 320x200 coordinates.
    pub(crate) origin: Point,
    /// Optional native crop.
    pub(crate) clip: Rectangle,
}

/// Go：`modern_hd_item_panel_icons.go:35`，`func modernUIRawDescription(index int, cell fdother.RawCell) modernLMIHDDescriptor`
pub(crate) fn modern_ui_raw_description(index: i64, cell: &fdother::RawCell) -> ModernLMIHDDescriptor {
    ModernLMIHDDescriptor { index, width: cell.width, height: cell.height, pixels_sha256: sha256_hex(&cell.pixels) }
}

/// 服務選單的來源：資源編號、選取項、相位與四個選項各兩格。
pub(crate) struct ModernServiceMenuSource {
    pub(crate) resource: i64,
    pub(crate) selected: i64,
    pub(crate) phase: i64,
    pub(crate) cells: [[fdother::RawCell; 2]; 4],
}

impl Game {
    /// Go：`modern_hd_service_icons.go:141`，`func (g *Game) modernServiceMenuSource() (resource, selected, phase int, cells [4][2]fdother.RawCell, ok bool)`
    ///
    /// 簽名改寫：失敗回 `None`（Go 的 `ok=false`）。
    pub(crate) fn modern_service_menu_source(&self) -> Option<ModernServiceMenuSource> {
        let node = self.camp.as_ref()?.node()?;
        let class_ui = self.native_class_ui.as_ref()?;
        if self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
        {
            return None;
        }
        let (resource, selected, phase, cells);
        match node.r#type.as_str() {
            "shop" => {
                if self.native_shop_mode != "menu" {
                    return None;
                }
                let (assets, _, _, valid) = self.native_shop_state();
                let assets = assets.filter(|_| valid)?;
                (resource, selected, phase, cells) = (
                    assets.resource_id,
                    self.native_shop_service_sel,
                    self.native_shop_ui_pulse,
                    assets.service_cells.clone(),
                );
            }
            "hotel" => {
                if self.native_hotel_mode != "menu" {
                    return None;
                }
                let assets = self.native_hotel_ui.as_ref()?.assets.as_ref()?;
                (resource, selected, phase, cells) =
                    (assets.resource_id, self.hotel_sel, self.native_shop_ui_pulse, assets.service_cells.clone());
                if resource != 13 {
                    return None;
                }
            }
            "church" => {
                if self.church_mode != "menu" || class_ui.entries.len() <= 10 {
                    return None;
                }
                (resource, selected, phase) = (14, self.church_sel, self.native_church_ui_pulse);
                let mut church_cells: [[fdother::RawCell; 2]; 4] = Default::default();
                for (option, pair) in church_cells.iter_mut().enumerate() {
                    for (pulse, cell) in pair.iter_mut().enumerate() {
                        let c = &class_ui.entries[3 + 2 * option + pulse];
                        *cell = fdother::RawCell { width: c.width, height: c.height, pixels: c.pixels.clone() };
                    }
                }
                cells = church_cells;
            }
            _ => return None,
        }
        if modern_service_metadata(resource).is_none() || !(0..=3).contains(&selected) || !(0..=3).contains(&phase) {
            return None;
        }
        Some(ModernServiceMenuSource { resource, selected, phase, cells })
    }

    /// Go：`modern_hd_service_icons.go:185`，`func (g *Game) appendModernHDServiceIcons(frame []byte)`
    ///
    /// 把 `serviceIcons` 先清空；主題沒有 40 張服務圖示、畫格或調色盤不符、任何一格的原生像素與畫格不同就保持空。
    pub(crate) fn append_modern_hd_service_icons(&mut self, frame: &[u8]) {
        if self.modern_hd_text.is_none() {
            return;
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.service_icons.clear();
        }
        let set = self.interface_asset_theme();
        let Some(source) = self.modern_service_menu_source() else {
            return;
        };
        let Some(set) = set else {
            return;
        };
        self.guard_unloaded_ui_icons(set);
        let Some(class_ui) = self.native_class_ui.as_ref() else {
            return;
        };
        if set.ui_service_icons.len() != 40
            || frame.len() != 64000
            || class_ui.palette.len() != 256
            || class_ui.palette[74] != (ColorRgba { r: 40, g: 69, b: 138, a: 255 })
        {
            return;
        }
        let mut placements = Vec::new();
        for option in 0..4i64 {
            let pulse = if option == source.selected { source.phase / 2 } else { 0 };
            let index = 3 + 2 * option + pulse;
            let cell = &source.cells[option as usize][pulse as usize];
            let Some(icon) = set.ui_service_icons.get(&[source.resource, index]) else {
                return;
            };
            if cell.width != 24
                || cell.height != 20
                || cell.pixels.len() != 480
                || icon.picture.bounds() != rect(0, 0, 144, 120)
                || icon.native != modern_ui_raw_description(index, cell)
                || sha256_bytes(icon.picture.read_pixels()) != icon.digest
            {
                return;
            }
            let (x0, y0) = (201 + 26 * option, 169);
            for y in 0..20i64 {
                for x in 0..24i64 {
                    let mut value = cell.pixels[(y * 24 + x) as usize];
                    if value == 0 {
                        value = 74;
                    }
                    if frame[((y0 + y) * 320 + x0 + x) as usize] != value {
                        return;
                    }
                }
            }
            placements.push(ModernHDServiceIconPlacement {
                icon: icon.clone(),
                origin: Point { x: x0, y: y0 },
                clip: Rectangle::default(),
            });
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.service_icons = placements;
        }
    }

    /// 主題宣告了 HD 圖示（清冊有 `native_ui_icon_hd`），但 Rust 還沒有載入器：HD 文字層開著時失敗即關閉，
    /// 不畫成沒有圖示的近似畫面。
    pub(crate) fn guard_unloaded_ui_icons(&self, set: &ModernStoryPortraitSet) {
        if self.modern_hd_text.is_some()
            && set.ui_icons_declared > 0
            && set.ui_service_icons.is_empty()
            && set.ui_panel_icons.is_empty()
        {
            todo!(
                "r6:modern_hd_service_icons.go:loadModernHDServiceIcon、modern_hd_item_panel_icons.go:loadModernUIPanelIcon（主題清冊的 HD 圖示載入）"
            );
        }
    }

    /// Go `drawModernHDServiceIcons`（`modern_hd_service_icons.go:228`）的圖層版：圖示 144×120 縮 1/3，左上角在
    /// `origin*6/3` 即 `origin*2`（邏輯座標）；有 `clip` 時只貼與 `clip*6` 的交集（圖內取同一個子範圍）。
    pub(crate) fn append_modern_hd_service_icon_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(frame) = self.modern_hd_text.as_ref() else {
            return;
        };
        for placement in &frame.service_icons {
            let icon = &placement.icon;
            let size = Point { x: icon.picture.width, y: icon.picture.height };
            let mut at = Point { x: placement.origin.x * 6, y: placement.origin.y * 6 };
            let mut source = None;
            if !rect_empty(&placement.clip) {
                let on_screen = rect(at.x, at.y, at.x + size.x, at.y + size.y);
                let visible = rect_intersect(
                    on_screen,
                    rect(
                        placement.clip.min.x * 6,
                        placement.clip.min.y * 6,
                        placement.clip.max.x * 6,
                        placement.clip.max.y * 6,
                    ),
                );
                if rect_empty(&visible) {
                    continue;
                }
                source = Some(rect(
                    visible.min.x - on_screen.min.x,
                    visible.min.y - on_screen.min.y,
                    visible.max.x - on_screen.min.x,
                    visible.max.y - on_screen.min.y,
                ));
                at = visible.min;
                let (w, h) = (rect_dx(&visible), rect_dy(&visible));
                layers.push(WindowLayer {
                    image: icon.picture.clone(),
                    source,
                    rect: rect(at.x / 3, at.y / 3, (at.x + w) / 3, (at.y + h) / 3),
                    band: WindowLayerBand::AboveGame,
                    brightness,
                });
                continue;
            }
            layers.push(WindowLayer {
                image: icon.picture.clone(),
                source,
                rect: rect(at.x / 3, at.y / 3, (at.x + size.x) / 3, (at.y + size.y) / 3),
                band: WindowLayerBand::AboveGame,
                brightness,
            });
        }
    }
}

/// Go `sha256.Sum256(b)`。
pub(crate) fn sha256_bytes(b: &[u8]) -> [u8; 32] {
    use sha2::{Digest as _, Sha256};
    Sha256::digest(b).into()
}

#[cfg(test)]
#[path = "modern_hd_service_icons_test.rs"]
mod tests;

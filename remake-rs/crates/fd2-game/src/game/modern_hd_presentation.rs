//! Go 來源：`remake/cmd/fd2/modern_hd_presentation.go`（237 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// Go：`modern_hd_presentation.go:113`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDOverlay {
    pub(crate) portrait: Option<ModernStoryPortraitFrame>,
    /// Existing 640x400 layout coordinates.
    pub(crate) rect: Rectangle,
    /// Optional destination clip for moving native panels.
    pub(crate) clip: Rectangle,
    pub(crate) mirror_x: bool,
}

/// Go：`modern_hd_presentation.go:11`，`const modernHDWidth, modernHDHeight = 1920, 1200`
pub(crate) const MODERN_HD_WIDTH: i64 = 1920;
pub(crate) const MODERN_HD_HEIGHT: i64 = 1200;

/// HD 頭像與它在 640×400 邏輯畫格上的顯示區域。
pub struct WindowPortrait {
    pub image: Arc<Picture>,
    pub rect: Rectangle,
    pub brightness: f32,
    pub mirror_x: bool,
}

/// 原版畫格之外另外貼的 HD 圖層。Go `DrawFinalScreen`（`modern_hd_presentation.go:182`）在 `drawDefaultFinalScreen`
/// 之前畫設施場景，之後畫面板、HD 文字與圖示；外殼依 `band` 放在原版畫格的下層或上層，同一層依清單順序疊。
#[derive(Clone)]
pub struct WindowLayer {
    pub image: Arc<Picture>,
    /// 取圖內的像素範圍；`None` 取整張。
    pub source: Option<Rectangle>,
    /// 在 640×400 邏輯畫格上的顯示範圍。
    pub rect: Rectangle,
    pub band: WindowLayerBand,
    pub brightness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowLayerBand {
    /// 原版畫格下層：原版畫格在這裡是透明的（Go `presentModernFacilityFrame` 只畫遮罩內的原生像素）。
    BelowGame,
    /// 原版畫格上層。
    AboveGame,
}

impl WindowPortrait {
    pub fn rgba(&self) -> Vec<u8> {
        let mut pixels = self.image.read_pixels().to_vec();
        if self.brightness != 1.0 {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                for channel in &mut pixel[..3] {
                    *channel = canvas::f2u(canvas::u2f(*channel) * self.brightness);
                }
            }
        }
        pixels
    }
}

impl Game {
    /// 這一幀要另外貼的 HD 圖層，依 Go `DrawFinalScreen`（`modern_hd_presentation.go:182`）的順序排列。
    ///
    /// Go 的順序，標 `[ ]` 的尚未移植（沒有對應圖層，先空著）：
    ///
    /// 1. `drawPosters`、`drawModernHDOpening`（外殼另外處理）
    /// 2. `drawModernFacilityScene`：`BelowGame`，`append_facility_scene_layers`
    /// 3. HD 戰場世界、HD 地圖世界、原版畫格（外殼）
    /// 4. `drawIndependentInterfaceHUD`（外殼）
    /// 5. 面板群（`!helpVisible && !fullDACWhite && !fullDACBlack && !DAC 全黑` 才畫；亮度是淡入淡出）：
    ///    movement panel（`append_modern_hd_movement_panel_layers`，#331 第二片）、preparation roster（`append_preparation_roster_layers`）、facility roster（`append_facility_roster_layers`）、
    ///    facility list roster（`append_facility_list_roster_layers`）、dialogue chrome（`append_modern_hd_dialogue_chrome_layers`，
    ///    #330 第六片）、confirmation（`append_modern_hd_confirmation_layers`，#330 第六片）、system info（`append_modern_hd_system_info_layers`，#331 第二片）
    /// 6. `drawModernHDOverlay(overlay)`：對話頭像，外殼的 `WindowPortrait`（z 0.5）
    /// 7. 面板頭像：`append_panel_portrait_layers`
    /// 8. facility money（`append_modern_hd_money_layers`）、HD 文字（`append_modern_hd_text_layers`）、service icons
    ///    （`append_modern_hd_service_icon_layers`）：`!fullDACWhite && !fullDACBlack && !DAC 全黑` 才畫，不看說明畫面與暫時介面
    ///    （說明畫面開著時文字列已被 `clearModernHDText` 清掉）
    ///
    /// 第 5 到 7 項在外殼都是 `AboveGame`，同一頻帶依清單順序疊；外殼把 `AboveGame` 放在 `WindowPortrait` 之上，
    /// Go 的名冊與面板群在對話頭像之下。兩者不會同時出現（設施畫面沒有劇情對話頭像），所以不影響畫面。
    pub(crate) fn window_layers(&self) -> Vec<WindowLayer> {
        let mut layers = Vec::new();
        self.append_facility_scene_layers(&mut layers);
        if let Some(brightness) = self.window_fade_brightness(false, false) {
            self.append_modern_hd_movement_panel_layers(&mut layers, brightness);
            self.append_preparation_roster_layers(&mut layers, brightness);
            self.append_facility_roster_layers(&mut layers, brightness);
            self.append_facility_list_roster_layers(&mut layers, brightness);
            self.append_modern_hd_dialogue_chrome_layers(&mut layers, brightness);
            self.append_modern_hd_confirmation_layers(&mut layers, brightness);
            self.append_modern_hd_system_info_layers(&mut layers, brightness);
        }
        self.append_panel_portrait_layers(&mut layers);
        if let Some(brightness) = self.window_dac_brightness() {
            self.append_modern_hd_money_layers(&mut layers, brightness);
            self.append_modern_hd_text_layers(&mut layers, brightness);
            self.append_modern_hd_service_icon_layers(&mut layers, brightness);
        }
        layers
    }

    /// Go `DrawFinalScreen` 在 `drawModernHDOverlay(overlay)` 之後畫面板頭像（`modern_hd_presentation.go:205..:209`）：
    /// `!helpVisible && !transientUI && !fullDACWhite && !fullDACBlack && !(DAC 全黑)` 才畫，亮度同頭像（淡入淡出）。
    /// 每個頭像照 `drawModernHDOverlay`（`:124`）：有 `clip` 時取與 `rect` 的交集，圖內取同比例的子範圍。
    /// 外殼圖層沒有水平鏡像，`mirrorX` 的頭像不畫（面板頭像沒有鏡像，失敗即關閉）。
    fn append_panel_portrait_layers(&self, layers: &mut Vec<WindowLayer>) {
        let Some(brightness) = self.window_fade_brightness(false, true) else {
            return;
        };
        for overlay in &self.modern_hd_panel_portraits {
            let Some(image) = overlay.portrait.as_ref().and_then(|portrait| portrait.hd_image.clone()) else {
                continue;
            };
            if overlay.mirror_x {
                continue;
            }
            let (mut rect_on_screen, mut source) = (overlay.rect, None);
            if !rect_empty(&overlay.clip) {
                let clipped = rect_intersect(overlay.rect, overlay.clip);
                if rect_empty(&clipped) {
                    continue;
                }
                let (dx, dy) = (overlay.rect.max.x - overlay.rect.min.x, overlay.rect.max.y - overlay.rect.min.y);
                let from = |v: i64, origin: i64, side: i64, extent: i64| (v - origin) * side / extent;
                let part = rect(
                    from(clipped.min.x, overlay.rect.min.x, image.width, dx),
                    from(clipped.min.y, overlay.rect.min.y, image.height, dy),
                    from(clipped.max.x, overlay.rect.min.x, image.width, dx),
                    from(clipped.max.y, overlay.rect.min.y, image.height, dy),
                );
                source = (part != image.bounds()).then_some(part);
                rect_on_screen = clipped;
            }
            if rect_empty(&rect_on_screen) {
                continue;
            }
            layers.push(WindowLayer {
                image,
                source,
                rect: rect_on_screen,
                band: WindowLayerBand::AboveGame,
                brightness,
            });
        }
    }

    /// Go `drawModernHDOverlay`（`modern_hd_presentation.go:124`）：有 `clip` 時只畫與 `rect` 的交集，圖內取同比例的
    /// 子範圍（水平鏡像時左右對調），移動中的原生面板（整備對話框）用它。子範圍以快取的裁切圖交給外殼。
    pub(crate) fn window_portrait(&self) -> Option<WindowPortrait> {
        let overlay = self.modern_hd_overlay.as_ref()?;
        let mut image = overlay.portrait.as_ref()?.hd_image.clone()?;
        if rect_empty(&overlay.rect) {
            return None;
        }
        let mut on_screen = overlay.rect;
        if !rect_empty(&overlay.clip) {
            let clipped = rect_intersect(overlay.rect, overlay.clip);
            if rect_empty(&clipped) {
                return None;
            }
            let (dx, dy) = (overlay.rect.max.x - overlay.rect.min.x, overlay.rect.max.y - overlay.rect.min.y);
            let (mut left, mut right) = (clipped.min.x - overlay.rect.min.x, clipped.max.x - overlay.rect.min.x);
            if overlay.mirror_x {
                (left, right) = (dx - right, dx - left);
            }
            let part = rect(
                left * image.width / dx,
                (clipped.min.y - overlay.rect.min.y) * image.height / dy,
                right * image.width / dx,
                (clipped.max.y - overlay.rect.min.y) * image.height / dy,
            );
            if part != image.bounds() {
                image = self.modern_hd_layer_cache.shifted(&image, part, 0.0);
            }
            on_screen = clipped;
        }
        Some(WindowPortrait {
            image,
            rect: on_screen,
            brightness: self.window_overlay_brightness()?,
            mirror_x: overlay.mirror_x,
        })
    }

    pub(crate) fn window_dialogue_border(&self) -> Option<WindowPortrait> {
        let (image, rect) = self.window_dialogue_border.as_ref()?;
        Some(WindowPortrait {
            image: image.clone(),
            rect: *rect,
            brightness: self.window_overlay_brightness()?,
            mirror_x: false,
        })
    }

    /// 對話頭像（`DrawFinalScreen` 的 `overlay`）：暫時介面開著時隱藏，但到期框自己的頭像（主題相符）例外
    /// （`modernHDTransientExpiryPortraitAllowed`，`modern_hd_presentation.go:209`）。
    fn window_overlay_brightness(&self) -> Option<f32> {
        if self.help_visible
            || self.native_player_status.is_some()
            || (self.transient_ui && !self.modern_hd_transient_expiry_portrait_allowed())
        {
            return None;
        }
        self.window_dac_brightness()
    }

    /// 疊層的隱藏條件與淡入淡出亮度（`DrawFinalScreen`，`modern_hd_presentation.go:195..:208`）。
    /// 幾個群組的條件不同：對話頭像另外在 `nativePlayerStatus != nil`（`player_status_hides`）與 `transientUI`
    /// （`transient_hides`）時隱藏；面板群（名冊、對話框外框等）兩者都不看；面板頭像看 `transientUI`、不看玩家狀態窗。
    fn window_fade_brightness(&self, player_status_hides: bool, transient_hides: bool) -> Option<f32> {
        if self.help_visible
            || (player_status_hides && self.native_player_status.is_some())
            || (transient_hides && self.transient_ui)
        {
            return None;
        }
        self.window_dac_brightness()
    }

    /// 最後一組（金幣面板、HD 文字、服務圖示，`DrawFinalScreen`，`modern_hd_presentation.go:238`）只看全白、全黑與 DAC
    /// 全黑，不看說明畫面與暫時介面；亮度同樣是淡入淡出。
    fn window_dac_brightness(&self) -> Option<f32> {
        let black = self.native_defeat.is_none()
            && self.title_phase.is_empty()
            && self.native_palette_ramp.is_none()
            && self.native_map_dac.len() == 256 * 3
            && self.native_map_dac.iter().all(|&value| value == 0);
        if self.native_full_dac_white || self.native_full_dac_black || black {
            return None;
        }
        let mut brightness = 1.0;
        if self.title_phase.is_empty()
            && let Some(fade) = &self.fade
            && fade.total > 0
        {
            brightness = fade.t as f64 / fade.total as f64;
            if fade.out {
                brightness = 1.0 - brightness;
            }
        }
        Some(brightness.clamp(0.0, 1.0) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hd_portrait_keeps_source_size_and_obeys_fade_and_dac_hiding() {
        let image = Arc::new(Picture::from_nrgba(480, 480, &[240, 40, 60, 255].repeat(480 * 480)));
        let bounds = rect(16, 10, 176, 170);
        let mut game = Game {
            modern_hd_overlay: Some(ModernHDOverlay {
                portrait: Some(ModernStoryPortraitFrame { hd_image: Some(image.clone()), ..Default::default() }),
                rect: bounds,
                ..Default::default()
            }),
            ..Default::default()
        };
        let portrait = game.window_portrait().unwrap();
        assert!(Arc::ptr_eq(&portrait.image, &image));
        assert_eq!(portrait.rect, bounds);
        game.fade = Some(StoryFade { out: true, t: 3, total: 4, ..Default::default() });
        let portrait = game.window_portrait().unwrap();
        assert_eq!(portrait.brightness, 0.25);
        assert_eq!(&portrait.rgba()[..4], &[60, 10, 15, 255]);
        game.native_map_dac = vec![0; 256 * 3];
        assert!(game.window_portrait().is_none());
        game.native_map_dac.fill(1);
        assert!(game.window_portrait().is_some());
        game.native_full_dac_white = true;
        assert!(game.window_portrait().is_none());
        game.native_full_dac_white = false;
        game.help_visible = true;
        assert!(game.window_portrait().is_none());
    }
}

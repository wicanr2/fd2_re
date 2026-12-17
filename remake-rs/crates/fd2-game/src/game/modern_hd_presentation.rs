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
/// 之前畫設施場景，之後依序畫 HUD 與面板群、對話頭像（`drawModernHDOverlay`）、面板頭像、HD 文字與圖示；
/// 外殼依 `band` 決定上下，同一層依清單順序疊（深度見 [`window_layer_depths`]）。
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
    /// 原版畫格上層、對話頭像（`WindowPortrait`）下層：Go 在 `drawModernHDOverlay(overlay)` 之前畫的 HUD 與面板群
    /// （移動面板、整備與設施名冊、對話框外框、確認框、戰場資訊）。
    BelowPortrait,
    /// 對話頭像上層：Go 在 `drawModernHDOverlay(overlay)` 之後畫的面板頭像、金幣面板、HD 文字與服務圖示。
    AboveGame,
}

/// 對話頭像（`WindowPortrait`）的深度；原版畫格是 0，設定面板是 1.0。
pub const WINDOW_PORTRAIT_DEPTH: f32 = 0.5;

/// 原版畫格（z 0）的深度。
pub const WINDOW_GAME_DEPTH: f32 = 0.0;

/// 設定面板與工具列疊層的深度，比所有 HD 圖層都高。
pub const WINDOW_PANEL_DEPTH: f32 = 1.0;

/// 圖層清單裡每一張的外殼深度，順序與 Go `DrawFinalScreen` 相同：HD 世界（z −1）、`BelowGame`、原版畫格（z 0）、
/// `BelowPortrait`、對話頭像（z 0.5）、`AboveGame`、設定面板（z 1）；同一頻帶依清單順序往上疊。
/// 外殼（`fd2-app/src/shell.rs`）直接用這個函式擺放，圖層順序的測試也看它。
pub fn window_layer_depths(layers: &[WindowLayer]) -> Vec<f32> {
    let (mut below_game, mut below_portrait, mut above) = (0usize, 0usize, 0usize);
    layers
        .iter()
        .map(|layer| match layer.band {
            WindowLayerBand::BelowGame => {
                below_game += 1;
                -1.0 + below_game as f32 * 0.01
            }
            WindowLayerBand::BelowPortrait => {
                below_portrait += 1;
                WINDOW_GAME_DEPTH + below_portrait as f32 * 0.005
            }
            WindowLayerBand::AboveGame => {
                above += 1;
                WINDOW_PORTRAIT_DEPTH + above as f32 * 0.01
            }
        })
        .collect()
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
    /// 4. `drawIndependentInterfaceHUD`：`append_independent_interface_hud_layers`（#332 第一片）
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
    /// 第 4 與 5 項是 `BelowPortrait`，第 7 與 8 項是 `AboveGame`，第 6 項是外殼的 `WindowPortrait`；
    /// 深度由 [`window_layer_depths`] 決定，與 Go 的畫圖順序相同（故事對白有頭像時，外框在頭像之下，文字在頭像之上）。
    pub(crate) fn window_layers(&self) -> Vec<WindowLayer> {
        let mut layers = Vec::new();
        self.append_facility_scene_layers(&mut layers);
        self.append_independent_interface_hud_layers(&mut layers);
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

    /// An original-art world keeps its native framebuffer. Only the frozen HUD
    /// rectangle is rendered at HD resolution; its unit and terrain stay original.
    ///
    /// Go：`player_interface_hud.go:11`，`func (p *modernHDPresentation) drawIndependentInterfaceHUD(screen ebiten.FinalScreen, geometry ebiten.GeoM)`
    ///
    /// 在 `DrawFinalScreen` 裡畫完原版畫格之後、面板群之前（`modern_hd_presentation.go:195`）。Go 把面板畫進一張 1920×1200 的
    /// 世界圖，再以 1/3 縮放貼到內容區；這裡把同一張圖當一個 `AboveGame` 圖層（外殼的線性濾鏡，KNOWN_DIFFERENCES
    /// `layer-linear-filter`），依面板的圖與位置快取，面板沒變就沿用同一個 `Arc`。Go 另外在事件 61 的原生生產者之後補畫
    /// 一塊 8×2 的色塊（`nativeFieldEvent61` 的 HD 呈現，#332 第二片移植）。
    fn append_independent_interface_hud_layers(&self, layers: &mut Vec<WindowLayer>) {
        if !self.native_interface_hud_visible
            || self.modern_story_portraits.is_some()
            || !self.modern_hd_interface_enabled()
            || self.help_visible
            || self.native_full_dac_white
            || self.native_full_dac_black
            || self.native_player_status.is_some()
            || self.native_item_panel.is_some()
            || !self.dialog.is_empty()
            || self.native_system_end_turn_ui.is_some()
        {
            return;
        }
        let Some(panel) = self.native_interface_hud.as_ref() else { return };
        let (Some(base), Some(above), Some(terrain)) = (&panel.base, &panel.above, &panel.terrain) else { return };
        let sources: Vec<&Arc<Picture>> =
            [Some(base), Some(above), Some(terrain), panel.native_unit.as_ref()].into_iter().flatten().collect();
        let draws: Vec<FacilityDraw> = sources
            .iter()
            .map(|image| FacilityDraw { image: (*image).clone(), region: image.bounds(), origin: (0.0, 0.0), add: 0.0 })
            .collect();
        let mut params = vec![
            panel.rect.min.x,
            panel.rect.min.y,
            panel.rect.max.x,
            panel.rect.max.y,
            i64::from(panel.terrain_hd),
            i64::from(panel.native_unit.is_some()),
        ];
        // 事件 61 的原生生產者寫在整張地圖（含 HUD）之後：目前這一幀 8×2 個目的位元組，放大 6 倍貼在 (216, 906)
        // （Go `drawIndependentInterfaceHUD` 的 `nativeFieldEvent61` 段）。像素進快取鍵。
        let patch = self.native_field_event61.as_ref().and_then(|job| {
            let hd = job.hd.as_ref().filter(|hd| hd.palette.len() == 256)?;
            let frame = usize::try_from(job.frame).ok().and_then(|index| job.frames.get(index))?;
            let mut pixels = [[0u8; 4]; 16];
            for y in 0..2usize {
                for x in 0..8usize {
                    let c = hd.palette[usize::from(*frame.get((151 + y) * 320 + 36 + x)?)];
                    pixels[y * 8 + x] = [c.r, c.g, c.b, c.a];
                }
            }
            Some(pixels)
        });
        params.push(i64::from(patch.is_some()));
        params.extend(patch.iter().flatten().map(|pixel| i64::from(u32::from_le_bytes(*pixel))));
        let image = self.modern_hd_layer_cache.surface(&draws, params, |surface| {
            let _ = draw_hud_parts(
                surface,
                None,
                Some(panel),
                None,
                modern_hd_map_viewport(),
                &mut HdTextureCache::default(),
            );
            if let Some(pixels) = patch {
                let mut write = Picture::new_image(8, 2);
                write.write_pixels(pixels.as_flattened());
                let mut op = DrawImageOptions::default();
                op.geo_m.scale(6.0, 6.0);
                op.geo_m.translate(216.0, 906.0);
                surface.draw_image(&write, &op);
            }
        });
        layers.push(WindowLayer {
            image,
            source: None,
            rect: rect(0, 0, LOGICAL_W, LOGICAL_H),
            band: WindowLayerBand::BelowPortrait,
            brightness: 1.0,
        });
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

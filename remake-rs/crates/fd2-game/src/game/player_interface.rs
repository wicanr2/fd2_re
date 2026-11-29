//! Go 來源：`remake/cmd/fd2/player_interface.go`（165 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 3 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

pub(crate) const PLAYER_INTERFACE_ORIGINAL: &str = "original";

pub(crate) const PLAYER_INTERFACE_HD: &str = "hd";

impl Game {
    pub(crate) fn enable_hd_title_interface(&mut self) -> Result<()> {
        if self.title_phase == "loadslots"
            && !self
                .native_load_slots_ui
                .as_ref()
                .is_some_and(|assets| assets.title_slot_chrome_valid(self.title_load_slots_fallback))
        {
            return Err(game_err!("modern HD load slots: source unavailable or changed"));
        }
        let menu = self.prepare_hd_title_interface()?;
        if self.native_dialogue_chrome.is_none() {
            let assets = load_native_class_ui_assets()?.ok_or_else(|| game_err!("HD dialogue: source unavailable"))?;
            self.native_dialogue_chrome = freeze_modern_hd_dialogue_chrome(&assets.dialogue, &assets.palette)?;
        }
        self.hd_title_menu = Some(menu);
        Ok(())
    }

    pub(crate) fn cycle_hd_title_interface(&mut self) {
        if self.hd_title_menu.is_some() {
            self.hd_title_menu = None;
        } else if let Err(err) = self.enable_hd_title_interface() {
            self.msg = format!("介面切換失敗：{err}");
            if self.cutscene_log {
                eprintln!("[theme] {}", self.msg);
            }
            return;
        }
        let mut settings = load_settings();
        let (mode, label) = if self.hd_title_menu.is_some() {
            (PLAYER_INTERFACE_HD, "HD")
        } else {
            (PLAYER_INTERFACE_ORIGINAL, "原版")
        };
        settings.interface_mode = mode.into();
        save_settings(&settings);
        self.msg = format!("介面：{label}");
    }

    /// 切換介面（F11）：原版、HD 之間，進行中的工作（演出、故事對白、標題、戰場資訊、單位狀態與道具面板）以新模式重新準備；
    /// 任何一項失敗整個切換失敗，`interface_mode` 與所有進行中的工作都沒有改變。
    ///
    /// Go：`player_interface.go:67`，`func (g *Game) setInterfaceMode(mode string) error`（`candidate := *g` 的複本成功才 `*g = candidate`）。
    ///
    /// 簽名改寫：Rust 的 `Game` 不能複製，暫時裝上新模式（與清空的 HUD 圖庫、HD 標題選單），失敗時還原，準備與發布分兩段
    /// （[`Game::stage_modern_hd_jobs`]）。第一次切到 HD 而主題包還在背景載入時回 [`THEME_LOADING_ERROR`]（Go `errModernThemeLoading`）。
    pub(crate) fn set_interface_mode(&mut self, mode: &str) -> Result<()> {
        if mode != PLAYER_INTERFACE_ORIGINAL && mode != PLAYER_INTERFACE_HD {
            return Err(game_err!("interface: unsupported mode {mode:?}"));
        }
        let previous_mode = std::mem::replace(&mut self.interface_mode, mode.to_string());
        let previous_hud_art = std::mem::take(&mut self.modern_hd_map_hud_art);
        let previous_title = self.hd_title_menu.clone();
        let result = self.apply_interface_mode(mode);
        if result.is_err() {
            self.interface_mode = previous_mode;
            self.modern_hd_map_hud_art = previous_hud_art;
            self.hd_title_menu = previous_title;
        }
        result
    }

    /// `set_interface_mode` 在新模式已暫時裝上之後的部分。
    fn apply_interface_mode(&mut self, mode: &str) -> Result<()> {
        if mode == PLAYER_INTERFACE_HD {
            self.preflight_modern_hd_title_interface()?;
            self.preflight_modern_hd_movement_panel()?;
            if self.font.is_none() {
                return Err(game_err!("interface: HD font unavailable"));
            }
            if self.interface_asset_theme().is_none() {
                // 第一次切到 HD 時在背景載入主題包，完成後由 `poll_modern_theme_load` 補做這次切換。
                self.request_modern_theme_interface();
                return Err(GameError::new(THEME_LOADING_ERROR));
            }
        }
        if mode == PLAYER_INTERFACE_HD && !self.dialog.is_empty() {
            self.prepare_modern_hd_story_dialogue_chrome()?;
        }
        // 標題的 HD 選單隨介面（Go 的標題由 `modernHDInterfaceEnabled()` 決定外觀；Rust 預備好圖放在 `hd_title_menu`）。
        if mode == PLAYER_INTERFACE_HD {
            if self.title_assets.is_some() || !self.title_phase.is_empty() {
                self.enable_hd_title_interface()?;
            }
        } else {
            self.hd_title_menu = None;
        }
        // 穩定畫格的世界：有 HD 美術就以新介面重新準備整張（HUD 面板隨介面），原版美術加 HD 介面只重畫左下 HUD 面板。
        let steady =
            self.native_map_hd_steady.as_ref().filter(|steady| steady.dac.len() == 256 * 3).and_then(|steady| {
                steady.input.clone().ok().map(|input| (input, steady.dac.clone(), steady.stage.clone()))
            });
        let mut world = None;
        let mut hud = None;
        if let (Some((input, dac, stage)), Some(assets)) = (steady, self.native_map_assets.as_ref()) {
            let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&dac)?);
            if let (Some(set), true) = (self.modern_story_portraits.as_ref(), self.modern_hd_map_frame.is_some()) {
                world = Some(input.with_input(assets, |input| {
                    self.prepare_hd_map(input, stage.as_ref(), &dac, ModernHDMapMotion::Steady, false, set)
                })?);
            } else if mode == PLAYER_INTERFACE_HD && self.modern_story_portraits.is_none() {
                hud = Some(
                    input.with_input(assets, |input| self.prepare_modern_hd_map_hud_panel(input, &palette, None))?,
                );
            }
        }
        if self.base_map_tileset.is_some() && self.m.is_some() {
            // Go `candidate.applyTheme(g.modernStoryPortraits)`：F2 完整的凍結來源審查，只是美術不變。
            let has_hd = self.interface_asset_theme().is_some_and(|set| set.has_hd);
            let panels = self.with_interface_theme(|g, style| g.stage_modern_hd_item_panels(style))?;
            let info = self.stage_modern_hd_system_info(has_hd)?;
            let restaged = self.stage_modern_hd_jobs()?;
            panels.publish(self);
            self.publish_staged_system_info(info);
            restaged(self);
            if let Some(world) = world {
                self.modern_hd_map_frame = Some(world);
            }
            if let Some(hud) = hud {
                self.native_interface_hud = hud;
            }
            self.modern_hd_text = None;
            self.refresh_ring_icons();
            return Ok(());
        }
        let confirmation = self.stage_modern_hd_system_confirmation()?;
        let has_hd = self.interface_asset_theme().is_some_and(|set| set.has_hd);
        let panels = self.with_interface_theme(|g, style| g.stage_modern_hd_item_panels(style))?;
        let info = self.stage_modern_hd_system_info(has_hd)?;
        panels.publish(self);
        confirmation(self);
        self.publish_staged_system_info(info);
        self.modern_hd_text = None;
        Ok(())
    }

    /// 取出目前介面用的主題（Go `interfaceAssetTheme()`）交給 `f`，同時 `f` 仍可以可變借用 `Game`；`f` 結束後放回原位。
    fn with_interface_theme<R>(&mut self, f: impl FnOnce(&mut Game, Option<&ModernStoryPortraitSet>) -> R) -> R {
        if self.interface_mode == PLAYER_INTERFACE_ORIGINAL {
            return f(self, None);
        }
        if let Some(set) = self.modern_story_portraits.take() {
            let result = f(self, Some(&set));
            self.modern_story_portraits = Some(set);
            return result;
        }
        if let Some(art) = self.modern_theme_cache.take() {
            let result = f(self, Some(&art.set));
            self.modern_theme_cache = Some(art);
            return result;
        }
        f(self, None)
    }

    /// F11：原版、HD 介面互換，存設定並顯示訊息。第一次切到 HD 而主題包還在載入時不切換（訊息已由載入器設定）。
    ///
    /// Go：`player_interface.go:145`，`func (g *Game) cycleInterfaceMode()`
    pub(crate) fn cycle_interface_mode(&mut self) {
        let mode = if self.modern_hd_interface_enabled() { PLAYER_INTERFACE_ORIGINAL } else { PLAYER_INTERFACE_HD };
        if let Err(err) = self.set_interface_mode(mode) {
            if err.message() != THEME_LOADING_ERROR {
                self.msg = format!("介面切換失敗：{}", err.message());
            }
            return;
        }
        self.save_display_settings();
        self.msg = format!("介面：{}", if mode == PLAYER_INTERFACE_HD { "HD" } else { "原版" });
    }

    /// 存顯示設定：介面模式、主題、字級、語系與音源。Go 另在啟動延後載入主題期間保留玩家原本選的值（`startupThemeSettings`），
    /// Rust 的啟動不延後（主題在背景載入完成前不存設定的路徑由 `finish_modern_theme_art_switch` 負責），沒有這一段。
    ///
    /// Go：`player_interface.go:160`，`func (g *Game) saveDisplaySettings()`
    pub(crate) fn save_display_settings(&self) {
        let mut settings = load_settings();
        settings.interface_mode = self.interface_mode.clone();
        settings.theme_id =
            if self.modern_story_portraits.is_some() { MODERN_HANDPAINTED_THEME_ID } else { "faithful" }.into();
        settings.font_scale = self.font_scale;
        settings.locale_id = self.locale_id.clone();
        settings.bgm_source = self.bgm_source.clone();
        save_settings(&settings);
    }

    /// Empty mode retains compatibility with isolated legacy render fixtures. A
    /// normal game resolves it once at startup, then F2 and F11 stay independent.
    ///
    /// Go：`player_interface.go:18`，`func (g *Game) modernHDInterfaceEnabled() bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn modern_hd_interface_enabled(&self) -> bool {
        match self.interface_mode.as_str() {
            PLAYER_INTERFACE_ORIGINAL => false,
            PLAYER_INTERFACE_HD => true,
            _ => self.modern_story_portraits.as_ref().is_some_and(|p| p.has_hd),
        }
    }

    /// Go：`player_interface.go:36`，`func (g *Game) interfaceThemeForArt(art *modernStoryPortraitSet) *modernStoryPortraitSet`
    /// Go 回傳指標（`art` 本身或 `g` 的欄位）；Rust 回傳借用，不複製整份主題（簽名變更見 `PORTING.md`）。
    pub(crate) fn interface_theme_for_art<'a>(
        &'a self,
        art: Option<&'a ModernStoryPortraitSet>,
    ) -> Option<&'a ModernStoryPortraitSet> {
        interface_theme(
            &self.interface_mode,
            art,
            self.modern_theme_cache.as_ref(),
            self.modern_story_portraits.as_ref(),
        )
    }

    /// Go：`player_interface.go:52`，`func (g *Game) interfaceAssetTheme() *modernStoryPortraitSet`
    /// Rust 回傳借用（簽名變更見 `PORTING.md`）。
    pub(crate) fn interface_asset_theme(&self) -> Option<&ModernStoryPortraitSet> {
        self.interface_theme_for_art(self.modern_story_portraits.as_ref())
    }
}

/// `interfaceThemeForArt` 的本體（Rust 新增）：只讀四個欄位，需要同時可變借用 `font` 等其他欄位的函式用它取主題，
/// 不必借用整個 `Game`。
pub(crate) fn interface_theme<'a>(
    interface_mode: &str,
    art: Option<&'a ModernStoryPortraitSet>,
    cache: Option<&'a ModernThemeArt>,
    story_portraits: Option<&'a ModernStoryPortraitSet>,
) -> Option<&'a ModernStoryPortraitSet> {
    if interface_mode == PLAYER_INTERFACE_ORIGINAL {
        return None;
    }
    if art.is_some() {
        return art;
    }
    if interface_mode == PLAYER_INTERFACE_HD {
        if cache.is_some() {
            return cache.map(|theme| &theme.set);
        }
        return story_portraits;
    }
    None
}

#[cfg(test)]
#[path = "player_interface_test.rs"]
mod tests;

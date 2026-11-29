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

//! 背景驗證 HD 美術。只有遊戲更新能發布主題或保存設定。

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use super::modern_opening::ModernOpening;
use super::*;

pub(crate) struct ModernThemeArt {
    pub(crate) set: ModernStoryPortraitSet,
    pub(crate) opening: ModernOpening,
}

pub(crate) struct ModernThemeLoad {
    done: Receiver<Result<ModernThemeArt>>,
    persist: bool,
    started: std::time::Instant,
    /// 載入完成後要補做的切換（Go `pendingArt`、`pendingInterface`）；可以同時有美術與介面。
    pub(super) pending_art: bool,
    pub(super) pending_interface: bool,
}

/// 第一次切到 HD 介面時主題包還在背景載入：這次切換延後到載入完成（Go `errModernThemeLoading`）。
pub(crate) const THEME_LOADING_ERROR: &str = "現代主題載入中";

const THEME_LOADING: &str = "HD 主題素材載入中，完成後自動切換……";

fn load_theme_art() -> Result<ModernThemeArt> {
    let directory = asset_path("assets/themes/modern");
    let catalog = asset_path("assets/themes/modern/catalog.json");
    let root = std::env::var_os("FD2_MODERN_THEME_PACK")
        .filter(|root| !root.is_empty())
        .map_or_else(|| PathBuf::from(directory), PathBuf::from);
    let catalog = Path::new(&catalog);
    let mut set = ModernStoryPortraitSet::default();
    set.load_story_portraits(catalog, &root)?;
    if !set.has_hd {
        return Err(game_err!("modern theme: HD story portraits unavailable"));
    }
    set.load_map_art(catalog, &root)?;
    set.load_facility_art(catalog, &root)?;
    set.load_ui_icon_art(catalog, &root)?;
    set.load_battle_art(catalog, &root)?;
    set.load_map_overlay_art(catalog, &root)?;
    let opening = ModernOpening::load(catalog, &root, Path::new(&separated_asset_path("")))?
        .ok_or_else(|| game_err!("modern theme: HD opening unavailable"))?;
    Ok(ModernThemeArt { set, opening })
}

pub(crate) fn modern_theme_startup_deferred() -> bool {
    ["FD2_THEME", "FD2_INTERFACE_MODE", "FD2_SHOT", "FD2_SHOT_SERIES", "FD2_ENDING_PREFIX"]
        .iter()
        .all(|key| std::env::var_os(key).is_none_or(|value| value.is_empty()))
}

impl Game {
    pub(crate) fn request_modern_theme_art(&mut self, persist: bool) {
        self.request_modern_theme(persist, true, false);
    }

    /// Go `requestModernThemeLoad(modernThemePendingInterface)`：F11 第一次切到 HD 介面時載入主題包，完成後補做介面切換
    /// （只放進快取，不安裝美術）。
    pub(crate) fn request_modern_theme_interface(&mut self) {
        self.request_modern_theme(true, false, true);
    }

    fn request_modern_theme(&mut self, persist: bool, art: bool, interface: bool) {
        if let Some(load) = &mut self.modern_theme_loading {
            load.persist |= persist;
            load.pending_art |= art;
            load.pending_interface |= interface;
            self.msg = THEME_LOADING.into();
            return;
        }
        let current_terrain = self
            .native_map_assets
            .as_ref()
            .and_then(|assets| Some((u8::try_from(assets.map_index).ok()?, assets.terrain.clone()?)));
        let (send, done) = channel();
        match std::thread::Builder::new().name("fd2-theme".into()).spawn(move || {
            let candidate = load_theme_art().and_then(|candidate| {
                if let Some((id, bank)) = current_terrain
                    && let Some(terrain) = &candidate.set.terrain_hd
                {
                    terrain.map(id, &bank)?;
                }
                Ok(candidate)
            });
            let _ = send.send(candidate);
        }) {
            Ok(_) => {
                self.modern_theme_loading = Some(ModernThemeLoad {
                    done,
                    persist,
                    started: std::time::Instant::now(),
                    pending_art: art,
                    pending_interface: interface,
                });
                self.msg = THEME_LOADING.into();
                if self.cutscene_log {
                    eprintln!("[theme] {}", self.msg);
                }
            }
            Err(err) => self.msg = format!("現代主題不可用：{err}"),
        }
    }

    pub(crate) fn load_startup_modern_theme(&mut self) -> Result<()> {
        let art = load_theme_art()?;
        self.install_modern_theme_art(art)
    }

    pub(crate) fn poll_modern_theme_load(&mut self) {
        let Some(load) = self.modern_theme_loading.as_ref() else {
            return;
        };
        let candidate = match load.done.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(game_err!("modern theme: background worker exited")),
            Ok(candidate) => candidate,
        };
        let (persist, pending_art, pending_interface) = (load.persist, load.pending_art, load.pending_interface);
        let background = load.started.elapsed();
        self.modern_theme_loading = None;
        let install = std::time::Instant::now();
        // Go `pollModernThemeLoad`：成功就先放進快取；要補做美術切換才安裝（只要介面時不換美術），再補做介面切換。
        match candidate {
            Err(err) => self.msg = format!("現代主題不可用：{err}"),
            Ok(art) if pending_art && self.modern_story_portraits.is_none() => {
                match self.install_modern_theme_art(art) {
                    Ok(()) => {
                        self.finish_modern_theme_art_switch(persist);
                        if pending_interface && !self.modern_hd_interface_enabled() {
                            let art_message = self.msg.clone();
                            self.cycle_interface_mode();
                            if self.msg.starts_with("介面：") && art_message.starts_with("主題：") {
                                self.msg = format!("{art_message}　{}", self.msg);
                            }
                        }
                    }
                    Err(err) => self.msg = format!("現代主題不可用：{err}"),
                }
            }
            Ok(art) => {
                if self.modern_theme_cache.is_none() {
                    self.modern_theme_cache = Some(art);
                }
                if pending_interface && !self.modern_hd_interface_enabled() {
                    self.cycle_interface_mode();
                }
            }
        }
        if self.cutscene_log {
            eprintln!(
                "[theme] {}（背景載入 {} ms，安裝 {} ms）",
                self.msg,
                background.as_millis(),
                install.elapsed().as_millis()
            );
        }
    }

    pub(crate) fn cycle_theme_art(&mut self) {
        if self.base_map_tileset.is_none() || self.m.is_none() {
            return;
        }
        let started = std::time::Instant::now();
        self.cycle_theme_art_inner();
        if self.cutscene_log && self.modern_theme_loading.is_none() {
            eprintln!("[theme] {}（切換 {} ms）", self.msg, started.elapsed().as_millis());
        }
    }

    fn cycle_theme_art_inner(&mut self) {
        if let Some(set) = self.modern_story_portraits.take() {
            // Go `applyTheme(nil)`：HD 介面開著時，單位狀態與道具面板的快取仍以原主題備好（`interfaceThemeForArt(nil)`）。
            let staged = if self.interface_mode == PLAYER_INTERFACE_HD {
                self.stage_modern_hd_item_panels(Some(&set))
            } else {
                Ok(StagedItemPanels::default())
            };
            let staged = match staged {
                Ok(staged) => staged,
                Err(err) => {
                    self.modern_story_portraits = Some(set);
                    self.msg = format!("主題切換失敗：{err}");
                    return;
                }
            };
            // Go `stageModernHDSystemInfo(style)`：戰場資訊的 HD 圖也以原主題備好（`interfaceThemeForArt(nil)`）。
            let system_info = if self.interface_mode == PLAYER_INTERFACE_HD {
                self.stage_modern_hd_system_info(set.has_hd)
            } else {
                Ok(None)
            };
            let system_info = match system_info {
                Ok(info) => info,
                Err(err) => {
                    self.modern_story_portraits = Some(set);
                    self.msg = format!("主題切換失敗：{err}");
                    return;
                }
            };
            // Go `applyTheme(nil)`：暫時裝上「沒有主題」（舊主題進快取，介面 HD 時介面素材仍取它）讓準備函式讀到，
            // 進行中的工作全部以沒有 HD 美術重新準備；失敗時還原（見 `modern_hd_restage.rs`）。
            self.modern_theme_epoch += 1;
            let restaged = match self.modern_opening.take() {
                Some(opening) => {
                    self.modern_theme_cache = Some(ModernThemeArt { set, opening });
                    match self.stage_modern_hd_jobs() {
                        Ok(restaged) => Some(restaged),
                        Err(err) => {
                            let ModernThemeArt { set, opening } = self.modern_theme_cache.take().expect("上面放進去的");
                            self.modern_story_portraits = Some(set);
                            self.modern_opening = Some(opening);
                            self.modern_theme_epoch -= 1;
                            self.msg = format!("主題切換失敗：{err}");
                            return;
                        }
                    }
                }
                None => None,
            };
            self.native_dialogue_modern_portrait = None;
            self.clear_modern_theme_view();
            staged.publish(self);
            self.publish_staged_system_info(system_info);
            if let Some(restaged) = restaged {
                restaged(self);
            }
            self.finish_modern_theme_art_switch(true);
        } else if let Some(art) = self.modern_theme_cache.take() {
            match self.install_modern_theme_art(art) {
                Ok(()) => self.finish_modern_theme_art_switch(true),
                Err(err) => self.msg = format!("現代主題不可用：{err}"),
            }
        } else {
            self.request_modern_theme_art(true);
        }
    }

    fn install_modern_theme_art(&mut self, art: ModernThemeArt) -> Result<()> {
        let prepare = || {
            let portrait = self
                .dialog
                .last()
                .filter(|line| line.native_dialogue.is_some())
                .map(|line| {
                    art.set
                        .portraits
                        .get(&line.speaker)
                        .cloned()
                        .ok_or_else(|| game_err!("modern portrait for speaker {} is unavailable", line.speaker))
                })
                .transpose()?;
            let masks = self.build_current_story_dialogue_masks()?;
            let world =
                self.has_hd_story_map_source().then(|| self.prepare_hd_story_map_with_theme(&art.set)).transpose()?;
            Ok((portrait, masks, world))
        };
        let (portrait, masks, world) = match prepare() {
            Ok(prepared) => prepared,
            Err(err) => {
                self.modern_theme_cache = Some(art);
                return Err(err);
            }
        };
        // Go `stageModernHDItemPanels(style)`：全部備成功才發布主題（`interfaceThemeForArt(set)`：介面不是原版才用新主題）。
        let style = (self.interface_mode != PLAYER_INTERFACE_ORIGINAL).then_some(&art.set);
        let staged = match self.stage_modern_hd_item_panels(style) {
            Ok(staged) => staged,
            Err(err) => {
                self.modern_theme_cache = Some(art);
                return Err(err);
            }
        };
        // Go `stageModernHDSystemInfo(style)`：與單位狀態、道具面板一起備好，全部成功才發布。
        let system_info = match self.stage_modern_hd_system_info(style.is_some_and(|set| set.has_hd)) {
            Ok(info) => info,
            Err(err) => {
                self.modern_theme_cache = Some(art);
                return Err(err);
            }
        };
        // Go `applyTheme`：先替每一種進行中的工作階段式準備（失敗整個切換失敗，什麼都沒發布）。Rust 暫時裝上目標主題與
        // 序號讓準備函式讀到它，失敗時還原（見 `modern_hd_restage.rs`）。
        let previous_epoch = self.modern_theme_epoch;
        self.modern_theme_epoch += 1;
        let ModernThemeArt { set, opening } = art;
        self.modern_story_portraits = Some(set);
        let previous_opening = self.modern_opening.replace(opening);
        let restaged = match self.stage_modern_hd_jobs() {
            Ok(restaged) => restaged,
            Err(err) => {
                let set = self.modern_story_portraits.take().expect("上面裝上的");
                let opening = std::mem::replace(&mut self.modern_opening, previous_opening).expect("上面裝上的");
                self.modern_theme_epoch = previous_epoch;
                self.modern_theme_cache = Some(ModernThemeArt { set, opening });
                return Err(err);
            }
        };
        self.native_dialogue_modern_portrait = portrait;
        self.native_dialogue_hd_masks = masks;
        self.clear_modern_theme_view();
        self.modern_hd_map_frame = world;
        staged.publish(self);
        self.publish_staged_system_info(system_info);
        restaged(self);
        Ok(())
    }

    /// `stageModernHDSystemInfo` 回傳的 `publish`：把備好的戰場資訊 HD 圖寫回目前的資訊畫面。
    pub(crate) fn publish_staged_system_info(&mut self, prepared: Option<ModernHDSystemInfo>) {
        if let (Some(hd), Some(state)) = (prepared, self.native_system_info_ui.as_mut()) {
            state.hd = Some(hd);
        }
    }

    fn clear_modern_theme_view(&mut self) {
        self.modern_hd_text = None;
        self.modern_opening_view = None;
        self.modern_hd_map_frame = None;
        self.modern_hd_map_presented = None;
        self.modern_hd_map_gpu = None;
        self.modern_hd_world_visible = false;
    }

    fn finish_modern_theme_art_switch(&mut self, persist: bool) {
        // Go `refreshThemeVisuals` 的指令環部分：金框圖示快取與環的備用圖示隨主題換。
        self.refresh_ring_icons();
        let modern = self.modern_story_portraits.is_some();
        self.msg = if modern { "主題：現代手繪" } else { "主題：忠實原版" }.into();
        if persist {
            let mut settings = load_settings();
            settings.theme_id = if modern { MODERN_HANDPAINTED_THEME_ID } else { "faithful" }.into();
            settings.font_scale = self.font_scale;
            settings.locale_id = self.locale_id.clone();
            settings.bgm_source = self.bgm_source.clone();
            save_settings(&settings);
        }
    }
}

#[cfg(test)]
#[path = "player_theme_loader_measure_test.rs"]
mod measure_tests;

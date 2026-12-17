//! 背景驗證 HD 美術。只有遊戲更新能發布主題或保存設定。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use super::modern_opening::ModernOpening;
use super::*;

pub(crate) struct ModernThemeArt {
    pub(crate) set: ModernStoryPortraitSet,
    /// HD 開場（Go `modernStoryPortraitSet.openingHD`）。主題包沒有開場素材時是 `None`，主題照樣載入（Go `hasHD` 看有沒有
    /// 任何 HD 素材）。
    pub(crate) opening: Option<ModernOpening>,
}

pub(crate) struct ModernThemeLoad {
    done: Receiver<Result<ModernThemeArt>>,
    #[cfg(any(target_arch = "wasm32", test))]
    batch: Option<Box<ThemeBatch>>,
    percent: Arc<AtomicU8>,
    persist: bool,
    started: fd2_formats::platform::Instant,
    /// 載入完成後要補做的切換（Go `pendingArt`、`pendingInterface`、`pendingInterfaceAuto`）；可以同時有美術與介面。
    pub(super) pending_art: bool,
    pub(super) pending_interface: bool,
    /// 設定沒有指定介面時的啟動行為：主題包有 HD 素材才切到 HD 介面（Go `pendingInterfaceAuto`）。
    pub(super) pending_interface_auto: bool,
    /// 啟動時延後載入的設定值（Go `startup`、`startupThemeID`、`startupIfaceSet`）：載入期間 `save_display_settings`
    /// 寫回這些值，不把 HD 設定蓋成原版。`None` 表示不是啟動載入。
    pub(super) startup: Option<(String, String)>,
    /// 美術切換已補做完、下一次 Update 才補做介面切換時的上一幀訊息（Go 以 `done` 已關閉的 `modernThemeLoad` 加
    /// `artMessage` 表示）。`Some` 時 `done` 不再使用。
    pub(super) art_message: Option<String>,
    /// 背景載入已完成、但發布前還在背景解碼目前地圖地形時，暫存收回的結果（Go `load.set`、`load.err`；Rust 的結果
    /// 從通道取出就沒有了，要跨幀等待就得自己留著）。
    arrived: Option<Result<ModernThemeArt>>,
    /// 發布前在背景解碼目前地圖的地形（Go `warming`）：執行緒結束（送出或丟掉傳送端）表示完成。
    warming: Option<Receiver<()>>,
}

impl ModernThemeLoad {
    pub(super) fn percent(&self) -> u8 {
        self.percent.load(Ordering::Relaxed)
    }

    fn update_message(&self, message: &mut String) {
        let percent = self.percent();
        if percent > 0 && message.starts_with("HD 主題素材載入中") {
            let next = format!("HD 主題素材載入中（{percent}%），完成後自動切換……");
            if *message != next {
                *message = next;
            }
        }
    }
}

#[cfg(test)]
impl ModernThemeLoad {
    /// 測試用：背景載入已經完成（結果已放進通道，不起執行緒、不讀圖包）。`pending` 依序是美術、介面、自動介面。
    pub(crate) fn finished_for_test(
        pending: (bool, bool, bool),
        startup: Option<(&str, &str)>,
        result: Result<ModernThemeArt>,
    ) -> Self {
        let (send, done) = channel();
        send.send(result).unwrap();
        Self {
            done,
            batch: None,
            percent: Arc::default(),
            persist: false,
            started: fd2_formats::platform::Instant::now(),
            pending_art: pending.0,
            pending_interface: pending.1,
            pending_interface_auto: pending.2,
            startup: startup.map(|(theme, interface)| (theme.to_string(), interface.to_string())),
            art_message: None,
            arrived: None,
            warming: None,
        }
    }
}

/// 載入完成後要補做的切換種類（Go `modernThemePendingArt`、`modernThemePendingInterface`、`modernThemePendingInterfaceAuto`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModernThemePending {
    Art,
    Interface,
    InterfaceAuto,
}

/// 第一次切到 HD 介面時主題包還在背景載入：這次切換延後到載入完成（Go `errModernThemeLoading`）。
pub(crate) const THEME_LOADING_ERROR: &str = "現代主題載入中";

const THEME_LOADING: &str = "HD 主題素材載入中，完成後自動切換……";

/// Go：`player_interface.go:63`，`loadPlayerModernTheme`（路徑取 `FD2_MODERN_THEME_PACK` 或 `assets/themes/modern`）。
pub(crate) fn load_theme_art() -> Result<ModernThemeArt> {
    load_player_art(None)
}

fn load_player_art(progress: Option<&AtomicU8>) -> Result<ModernThemeArt> {
    let (catalog, root, original) = theme_paths();
    load_theme_art_from(&catalog, &root, &original, progress)
}

fn theme_paths() -> (PathBuf, PathBuf, PathBuf) {
    let directory = asset_path("assets/themes/modern");
    let catalog = asset_path("assets/themes/modern/catalog.json");
    let root = std::env::var_os("FD2_MODERN_THEME_PACK")
        .filter(|root| !root.is_empty())
        .map_or_else(|| PathBuf::from(directory), PathBuf::from);
    (PathBuf::from(catalog), root, PathBuf::from(separated_asset_path("")))
}

// 只統計清冊，不重讀素材。分組與下面的載入順序相同，未使用的角色在分類時就已處理。
fn theme_group_sizes(catalog: &Path) -> Result<[usize; 9]> {
    #[derive(serde::Deserialize)]
    struct Entry {
        role: String,
    }
    let mut sizes = [0; 9];
    for entry in read_theme_catalog::<Entry>(catalog)? {
        let group = match entry.role.as_str() {
            "story_portrait_frame" | "story_portrait_hd_frame" => 1,
            "map_sprite_set" | "map_sprite_hd_set" | "native_terrain_hd_set" | "map_stage_hd" => 2,
            "map_tileset_set" => 3,
            "facility_scene_hd" | "facility_success_portrait_hd_set" => 4,
            "native_ui_icon_hd" | "native_ui_embedded_icon_hd" => 5,
            "battle_animation_hd_set"
            | "battle_effect_hd_set"
            | "battle_surface_hd"
            | "battle_presentation_profile"
            | "battle_physical_sfx_hd"
            | "battle_hud_panel"
            | "battle_action_icon_set" => 6,
            "map_overlay_hd_set" => 7,
            "opening_presentation_hd_set" | "story_animation_hd_set" => 8,
            _ => 0,
        };
        sizes[group] += 1;
    }
    Ok(sizes)
}

/// Go：`modern_story_portrait.go:118`，`loadModernStoryPortraitSetWithProgress`（載入各角色的素材群組）。
///
/// 照 Go：每一種 HD 素材都是選配，清冊沒有就沒有，只有「某群組有一部分」才算不完整而失敗。主題包完全沒有 HD 素材時
/// `has_hd` 為假、`opening` 為 `None`，主題照樣載入（介面預設原版，見 [`plan_startup_theme`]）。故事頭像至少要有一張。
/// `has_hd` 也算 HD 開場：Go 的 `loadModernOpeningHD` 設 `hasHD`。
pub(crate) fn load_theme_art_from(
    catalog: &Path,
    root: &Path,
    original: &Path,
    progress: Option<&AtomicU8>,
) -> Result<ModernThemeArt> {
    let mut batch = ThemeBatch::new((catalog.into(), root.into(), original.into()));
    while !batch.advance(progress)? {}
    Ok(batch.art)
}

/// 桌面在載入執行緒跑完同一份工作。網頁每個顯示幀只進一步，暫存結果不對遊戲公開。
struct ThemeBatch {
    paths: (PathBuf, PathBuf, PathBuf),
    art: ModernThemeArt,
    counts: [usize; 9],
    next: usize,
}

impl ThemeBatch {
    fn new(paths: (PathBuf, PathBuf, PathBuf)) -> Self {
        Self {
            paths,
            art: ModernThemeArt { set: ModernStoryPortraitSet::default(), opening: None },
            counts: [0; 9],
            next: 0,
        }
    }

    fn advance(&mut self, progress: Option<&AtomicU8>) -> Result<bool> {
        let (catalog, root, original) = &self.paths;
        let set = &mut self.art.set;
        match self.next {
            0 => {
                if progress.is_some() {
                    self.counts = theme_group_sizes(catalog)?;
                }
            }
            1 => set.load_story_portraits(catalog, root)?,
            2 => set.load_map_art(catalog, root)?,
            3 => set.load_map_tilesets(catalog, root)?,
            4 => set.load_facility_art(catalog, root)?,
            5 => set.load_ui_icon_art(catalog, root)?,
            6 => set.load_battle_art(catalog, root)?,
            7 => set.load_map_overlay_art(catalog, root)?,
            8 => {
                self.art.opening = ModernOpening::load(catalog, root, original)?;
                set.has_hd |= self.art.opening.is_some();
            }
            _ => return Ok(true),
        }
        self.next += 1;
        let total = self.counts.iter().sum::<usize>();
        if let Some(percent) = progress
            && total > 0
        {
            let done = self.counts[..self.next].iter().sum::<usize>();
            percent.store((done * 100 / total) as u8, Ordering::Relaxed);
        }
        Ok(self.next == self.counts.len())
    }
}

/// 載入執行緒在送出結果前先解好目前這張地圖的地形：地形圖按需解碼，補做切換的那一幀就不用等（#317 後續）。錯誤留給切換
/// 時的正式路徑回報，不讓整個載入失敗（Go `_, _ = load.set.terrainHDMap(currentMap)`）。
pub(crate) fn prewarm_current_terrain(art: &ModernThemeArt, current: Option<&(u8, Arc<fdicon::Bank>)>) {
    if let Some((id, bank)) = current
        && let Some(terrain) = &art.set.terrain_hd
    {
        let _ = terrain.map(*id, bank);
    }
}

/// 在主題集合發布前，於背景解碼目前這張地圖的地形（地形按需解碼）；回傳 `true` 表示還在解碼，這次更新先不切換。
/// 集合尚未發布，背景執行緒是唯一的使用者；解碼錯誤留給切換時的正式路徑回報（Go `_, _ = set.terrainHDMap(mapID)`）。
///
/// Go：`player_theme_loader.go:180`，`func (g *Game) warmModernThemeTerrain(load *modernThemeLoad) bool`
///
/// 簽名改寫：Rust 的結果在 `load.arrived`，目前地圖來自呼叫端借出的 `native_map_assets`（Go 讀 `g.nativeMapAssets`）；
/// 地形圖需要原生圖庫核對遮罩，所以只在目前地圖有原生地形圖庫時才暖機。起不了執行緒時當作不必等。
fn warm_modern_theme_terrain(load: &mut ModernThemeLoad, assets: Option<&NativeMapAssets>) -> bool {
    if load.warming.is_none() {
        let Some(Ok(art)) = load.arrived.as_ref() else { return false };
        let Some(assets) = assets else { return false };
        let (Ok(id), Some(bank), Some(terrain)) =
            (u8::try_from(assets.map_index), assets.terrain.clone(), art.set.terrain_hd.clone())
        else {
            return false;
        };
        if terrain.ready(id, &bank) {
            return false;
        }
        // 網頁版在最後一批已預載地形。若期間換圖，由既有的按需解碼路徑處理。
        if cfg!(target_arch = "wasm32") {
            return false;
        }
        let (send, warming) = channel();
        let spawned = std::thread::Builder::new().name("fd2-theme-terrain".into()).spawn(move || {
            let _ = terrain.map(id, &bank);
            let _ = send.send(());
        });
        if spawned.is_err() {
            return false;
        }
        load.warming = Some(warming);
    }
    // 完成（送出或執行緒結束而斷線）才往下切換。
    matches!(load.warming.as_ref().map(Receiver::try_recv), Some(Err(TryRecvError::Empty)))
}

pub(crate) fn modern_theme_startup_deferred() -> bool {
    ["FD2_THEME", "FD2_INTERFACE_MODE", "FD2_SHOT", "FD2_SHOT_SERIES", "FD2_ENDING_PREFIX"]
        .iter()
        .all(|key| std::env::var_os(key).is_none_or(|value| value.is_empty()))
}

impl Game {
    pub(crate) fn request_modern_theme_art(&mut self, persist: bool) {
        self.request_modern_theme(persist, ModernThemePending::Art);
    }

    /// Go `requestModernThemeLoad(modernThemePendingInterface)`：F11 第一次切到 HD 介面時載入主題包，完成後補做介面切換
    /// （只放進快取，不安裝美術）。
    pub(crate) fn request_modern_theme_interface(&mut self) {
        self.request_modern_theme(true, ModernThemePending::Interface);
    }

    /// Go `deferStartupModernTheme`：設定指定 HD 的一般啟動不同步載入主題包，遊戲先以原版素材進入，背景載入完成後補做切換。
    /// `theme_id`、`interface_setting` 是設定檔原本的值，載入期間存設定時保留（`startup_theme_settings`）。
    pub(crate) fn defer_startup_modern_theme(
        &mut self,
        art: bool,
        interface: Option<ModernThemePending>,
        theme_id: &str,
        interface_setting: &str,
    ) {
        if !art && interface.is_none() {
            return;
        }
        if art {
            self.request_modern_theme(false, ModernThemePending::Art);
        }
        if let Some(pending) = interface {
            self.request_modern_theme(false, pending);
        }
        if let Some(load) = self.modern_theme_loading.as_mut() {
            load.startup = Some((theme_id.to_string(), interface_setting.to_string()));
        }
    }

    /// Go `startupThemeSettings`：啟動延後載入期間要寫回設定檔的主題與介面值；沒有則 `None`。
    pub(crate) fn startup_theme_settings(&self) -> Option<(&str, &str)> {
        self.modern_theme_loading
            .as_ref()?
            .startup
            .as_ref()
            .map(|(theme, interface)| (theme.as_str(), interface.as_str()))
    }

    fn request_modern_theme(&mut self, persist: bool, pending: ModernThemePending) {
        if let Some(load) = &mut self.modern_theme_loading {
            load.persist |= persist;
            match pending {
                ModernThemePending::Art => load.pending_art = true,
                ModernThemePending::Interface => load.pending_interface = true,
                ModernThemePending::InterfaceAuto => load.pending_interface_auto = true,
            }
            self.msg = THEME_LOADING.into();
            load.update_message(&mut self.msg);
            return;
        }
        let (send, done) = channel();
        let percent = Arc::new(AtomicU8::new(0));
        #[cfg(not(target_arch = "wasm32"))]
        let spawned = {
            let current_terrain = self
                .native_map_assets
                .as_ref()
                .and_then(|assets| Some((u8::try_from(assets.map_index).ok()?, assets.terrain.clone()?)));
            let worker_percent = percent.clone();
            std::thread::Builder::new().name("fd2-theme".into()).spawn(move || {
                let candidate = load_player_art(Some(&worker_percent))
                    .inspect(|candidate| prewarm_current_terrain(candidate, current_terrain.as_ref()));
                let _ = send.send(candidate);
            })
        };
        #[cfg(target_arch = "wasm32")]
        let spawned = {
            drop(send);
            Ok::<(), std::io::Error>(())
        };
        match spawned {
            Ok(_) => {
                self.modern_theme_loading = Some(ModernThemeLoad {
                    done,
                    #[cfg(target_arch = "wasm32")]
                    batch: Some(Box::new(ThemeBatch::new(theme_paths()))),
                    #[cfg(all(test, not(target_arch = "wasm32")))]
                    batch: None,
                    percent,
                    persist,
                    started: fd2_formats::platform::Instant::now(),
                    pending_art: pending == ModernThemePending::Art,
                    pending_interface: pending == ModernThemePending::Interface,
                    pending_interface_auto: pending == ModernThemePending::InterfaceAuto,
                    startup: None,
                    art_message: None,
                    arrived: None,
                    warming: None,
                });
                self.msg = THEME_LOADING.into();
                if self.cutscene_log {
                    eprintln!("[theme] {}", self.msg);
                }
            }
            Err(err) => self.msg = format!("現代主題不可用：{err}"),
        }
    }

    /// 啟動時同步載入的主題（Go `loadGame` 的 `loadModernStoryPortraitSet`，已在 `plan_startup_theme` 之前載好）。
    ///
    /// Go 在 `loadMap` 之前就設好主題，`loadMap` 直接採用主題的地圖圖集；Rust 在戰役載入之後才安裝
    /// （`startup-theme-after-campaign`），所以安裝後補切一次圖塊，結果與 Go 的 `loadMap` 相同。
    pub(crate) fn install_startup_modern_theme(&mut self, art: ModernThemeArt) -> Result<()> {
        self.install_modern_theme_art(art)?;
        self.refresh_theme_map_tiles();
        Ok(())
    }

    /// Go：`player_shortcuts.go:284`，`refreshThemeVisuals` 的地圖圖塊部分。目前這張地圖在主題裡有圖集就用它，
    /// 否則回到原版 `tileset.png`，重新切圖塊；戰況、游標與鏡頭不動。還沒載入地圖時不做（Go 的呼叫端
    /// `applyTheme` 只在 `cycleThemeArt` 確認過 `baseMapTileset` 與 `m` 之後才走到）。
    ///
    /// 其餘部分：指令環圖示在 `refresh_ring_icons`；人物圖庫由 `draw_unit_sprite` 依主題查 `map_sprites`；
    /// `loadSprites`、`loadPortraits` 重讀基底素材，與主題無關。
    pub(crate) fn refresh_theme_map_tiles(&mut self) {
        let (Some(base), Some(m)) = (self.base_map_tileset.clone(), self.m.as_ref()) else {
            return;
        };
        let mut tileset = base;
        self.modern_map_tileset_loaded = false;
        if let Some(modern) =
            self.modern_story_portraits.as_ref().and_then(|set| set.map_tilesets.get(&self.current_map_id))
        {
            // Go map 值是 image.Image；nil 項目照樣採用（與 `load_map` 相同）。
            if let Some(modern) = modern.clone() {
                tileset = modern;
            }
            self.modern_map_tileset_loaded = true;
        }
        self.tiles = map_tiles(&tileset, m);
        self.tileset = Some(tileset);
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(super) fn advance_theme_frame(&mut self) {
        let Some(load) = self.modern_theme_loading.as_mut() else { return };
        let Some(batch) = load.batch.as_mut() else { return };
        if batch.next < batch.counts.len() {
            match batch.advance(Some(&load.percent)) {
                Ok(_) => load.update_message(&mut self.msg),
                Err(err) => {
                    load.batch = None;
                    load.arrived = Some(Err(err));
                }
            }
            return;
        }
        // 取載入完成時的地圖，避免玩家在載入途中換圖後仍預載舊地形。
        let current = self
            .native_map_assets
            .as_ref()
            .and_then(|assets| Some((u8::try_from(assets.map_index).ok()?, assets.terrain.clone()?)));
        let art = load.batch.take().unwrap().art;
        prewarm_current_terrain(&art, current.as_ref());
        load.arrived = Some(Ok(art));
    }

    pub(crate) fn poll_modern_theme_load(&mut self) {
        let Some(load) = self.modern_theme_loading.as_ref() else {
            return;
        };
        if let Some(art_message) = load.art_message.clone() {
            // 上一次 Update 補做了美術切換，這一次補做介面切換（Go `pollModernThemeLoad` 的 `next`）。
            let pending_interface = load.pending_interface;
            self.modern_theme_loading = None;
            if pending_interface && !self.modern_hd_interface_enabled() {
                self.cycle_interface_mode();
                if self.msg.starts_with("介面：") && art_message.starts_with("主題：") {
                    self.msg = format!("{art_message}　{}", self.msg);
                }
            }
            return;
        }
        #[cfg(any(target_arch = "wasm32", test))]
        if load.batch.is_some() {
            return;
        }
        if load.arrived.is_none() {
            let candidate = match load.done.try_recv() {
                Err(TryRecvError::Empty) => {
                    load.update_message(&mut self.msg);
                    return;
                }
                Err(TryRecvError::Disconnected) => Err(game_err!("modern theme: background worker exited")),
                Ok(candidate) => candidate,
            };
            self.modern_theme_loading.as_mut().expect("上面取過").arrived = Some(candidate);
        }
        // Go：`load.err == nil && g.modernThemeCache == nil && g.warmModernThemeTerrain(load)`。目前這張地圖的地形還在背景
        // 解碼就先不切換，解完才切換，切換那一幀不必等。
        let load = self.modern_theme_loading.as_mut().expect("上面取過");
        if load.arrived.as_ref().is_some_and(Result::is_ok)
            && self.modern_theme_cache.is_none()
            && warm_modern_theme_terrain(load, self.native_map_assets.as_ref())
        {
            return;
        }
        let candidate = load.arrived.take().expect("上面放進去的");
        let (persist, pending_art, pending_interface, pending_auto) =
            (load.persist, load.pending_art, load.pending_interface, load.pending_interface_auto);
        let background = load.started.elapsed();
        self.modern_theme_loading = None;
        let install = fd2_formats::platform::Instant::now();
        let mut followup = None;
        // Go `pollModernThemeLoad`：成功就先放進快取；要補做美術切換才安裝（只要介面時不換美術），再補做介面切換。
        // 設定沒有指定介面時（`pendingInterfaceAuto`），主題包有 HD 素材才補做介面切換。
        match candidate {
            Err(err) => self.msg = format!("現代主題不可用：{err}"),
            Ok(art) if pending_art && self.modern_story_portraits.is_none() => {
                let pending_interface = pending_interface || (pending_auto && art.set.has_hd);
                match self.install_modern_theme_art(art) {
                    Ok(()) => {
                        self.finish_modern_theme_art_switch(persist);
                        if pending_interface {
                            // 兩個切換分在相鄰兩次 Update，避免同一幀做兩次完整的主題預備（Go `pollModernThemeLoad`）。
                            let (_, done) = channel();
                            followup = Some(ModernThemeLoad {
                                done,
                                #[cfg(any(target_arch = "wasm32", test))]
                                batch: None,
                                percent: Arc::new(AtomicU8::new(100)),
                                persist,
                                started: fd2_formats::platform::Instant::now(),
                                pending_art: false,
                                pending_interface: true,
                                pending_interface_auto: false,
                                startup: None,
                                art_message: Some(self.msg.clone()),
                                arrived: None,
                                warming: None,
                            });
                        }
                    }
                    Err(err) => self.msg = format!("現代主題不可用：{err}"),
                }
            }
            Ok(art) => {
                let pending_interface = pending_interface || (pending_auto && art.set.has_hd);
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
        if followup.is_some() {
            self.modern_theme_loading = followup;
        }
    }

    pub(crate) fn cycle_theme_art(&mut self) {
        if self.base_map_tileset.is_none() || self.m.is_none() {
            return;
        }
        let started = fd2_formats::platform::Instant::now();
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
            // 舊主題連同它的 HD 開場（沒有開場素材的主題包是 `None`）一起進快取。
            self.modern_theme_cache = Some(ModernThemeArt { set, opening: self.modern_opening.take() });
            let restaged = match self.stage_modern_hd_jobs() {
                Ok(restaged) => restaged,
                Err(err) => {
                    let ModernThemeArt { set, opening } = self.modern_theme_cache.take().expect("上面放進去的");
                    self.modern_story_portraits = Some(set);
                    self.modern_opening = opening;
                    self.modern_theme_epoch -= 1;
                    self.msg = format!("主題切換失敗：{err}");
                    return;
                }
            };
            self.native_dialogue_modern_portrait = None;
            self.clear_modern_theme_view();
            staged.publish(self);
            self.publish_staged_system_info(system_info);
            restaged(self);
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
        let previous_opening = std::mem::replace(&mut self.modern_opening, opening);
        let restaged = match self.stage_modern_hd_jobs() {
            Ok(restaged) => restaged,
            Err(err) => {
                let set = self.modern_story_portraits.take().expect("上面裝上的");
                let opening = std::mem::replace(&mut self.modern_opening, previous_opening);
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
        // Go `refreshThemeVisuals`：地圖圖塊、金框圖示快取與環的備用圖示隨主題換。
        self.refresh_theme_map_tiles();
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

#[cfg(test)]
#[path = "player_theme_loader_test.rs"]
mod tests;

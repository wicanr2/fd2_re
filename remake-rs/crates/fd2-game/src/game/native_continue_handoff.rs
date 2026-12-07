//! Go 來源：`remake/cmd/fd2/native_continue_handoff.go`（389 行）。
//!
//! Go 檔的函式已移植。
//!
//! 所有權：Go 以 `candidate := *g` 複製整個 Game，在副本上載地圖、物化、發布，全部成功才 `*g = candidate`。
//! Rust 的 `Game` 不能複製（欄位含 callback 與檔案），改成兩段：可能失敗的步驟都在區域值上完成，只有
//! `load_map` 必須寫進 `Game`，它改寫的欄位先移出保存、失敗時放回；最後的寫入（`publish_native_continue_battle`
//! 的指派、隊伍欄位、平衡設定）都不會失敗。結果與 Go 相同：任何一步失敗，標題畫面維持原狀。
//!
//! 巢狀選單的「讀回目前戰況」（`beginNativeNestedCurrentLoad`）走同一個準備函式，但戰場要等確認框答「是」
//! 才換掉：準備完就把新地圖欄位移進 `NativeContinueLoadCandidate`、放回舊地圖，答「是」時再換上（見
//! `publish_native_continue_load`）。

use super::*;

/// nativeContinueBattleSource is resolved from the editable campaign graph,
/// not from a guessed chapter-to-map formula.  A current-runtime save is only
/// accepted when exactly one battle node owns the matching scenario chapter.
///
/// Go：`native_continue_handoff.go:18`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeContinueBattleSource {
    pub(crate) node_id: String,
    pub(crate) units_path: String,
    pub(crate) scenario_path: String,
    pub(crate) node_map: String,
}

/// 準備好、尚未寫回 `Game` 的 CONTINUE 結果（Go 是整份 `candidate Game`；這裡只留發布會寫的值）。
pub(crate) struct NativeContinueCandidate {
    input: fdsave::ContinueRuntimeInput,
    state: battle::State,
    scenario: battle::Scenario,
    source: NativeContinueBattleSource,
    members: BTreeMap<i64, bool>,
    order: Vec<i64>,
    deploy: BTreeMap<i64, bool>,
    roster: BTreeMap<i64, battle::Unit>,
    balance_state: BalanceSavedState,
    plain: Vec<u8>,
}

/// 巢狀讀檔等待確認期間保存的候選：準備時載入的新地圖欄位與要發布的值。
pub(crate) struct NativeContinueLoadCandidate {
    map: LoadedMapFields,
    candidate: NativeContinueCandidate,
}

/// `load_map` 改寫的欄位。CONTINUE 在載入新地圖後才可能失敗，失敗時把舊值放回。
struct LoadedMapFields {
    modern_map_tileset_loaded: bool,
    base_map_tileset: Option<Arc<Picture>>,
    current_map_id: i64,
    tiles: Vec<Option<Arc<Picture>>>,
    tileset: Option<Arc<Picture>>,
    m: Option<MapData>,
    native_map_assets: Option<NativeMapAssets>,
    modern_hd_map_frame: Option<ModernHDMapFrame>,
    modern_hd_map_terrain: Vec<u8>,
    native_map_dac: Vec<u8>,
    native_palette_ramp: Option<NativePaletteRampJob>,
    native_palette_pulse: Option<NativePalettePulseJob>,
    native_ch28_post_present: Option<NativeCh28PostPresentJob>,
}

impl LoadedMapFields {
    fn take(g: &mut Game) -> Self {
        LoadedMapFields {
            modern_map_tileset_loaded: g.modern_map_tileset_loaded,
            base_map_tileset: g.base_map_tileset.take(),
            current_map_id: g.current_map_id,
            tiles: std::mem::take(&mut g.tiles),
            tileset: g.tileset.take(),
            m: g.m.take(),
            native_map_assets: g.native_map_assets.take(),
            modern_hd_map_frame: g.modern_hd_map_frame.take(),
            modern_hd_map_terrain: std::mem::take(&mut g.modern_hd_map_terrain),
            native_map_dac: std::mem::take(&mut g.native_map_dac),
            native_palette_ramp: g.native_palette_ramp.take(),
            native_palette_pulse: g.native_palette_pulse.take(),
            native_ch28_post_present: g.native_ch28_post_present.take(),
        }
    }

    fn restore(self, g: &mut Game) {
        g.modern_map_tileset_loaded = self.modern_map_tileset_loaded;
        g.base_map_tileset = self.base_map_tileset;
        g.current_map_id = self.current_map_id;
        g.tiles = self.tiles;
        g.tileset = self.tileset;
        g.m = self.m;
        g.native_map_assets = self.native_map_assets;
        g.modern_hd_map_frame = self.modern_hd_map_frame;
        g.modern_hd_map_terrain = self.modern_hd_map_terrain;
        g.native_map_dac = self.native_map_dac;
        g.native_palette_ramp = self.native_palette_ramp;
        g.native_palette_pulse = self.native_palette_pulse;
        g.native_ch28_post_present = self.native_ch28_post_present;
    }
}

impl Game {
    /// Go：`native_continue_handoff.go:25`，`func (g *Game) resolveNativeContinueBattleSource(chapter int) (nativeContinueBattleSource, error)`
    pub(crate) fn resolve_native_continue_battle_source(&self, chapter: i64) -> Result<NativeContinueBattleSource> {
        let Some(graph) = self.camp.as_ref().and_then(|camp| camp.c.as_ref()) else {
            return Err(GameError::new("原版續戰：戰役圖尚未載入"));
        };
        if !(0..30).contains(&chapter) {
            return Err(game_err!("原版續戰：章節索引 {chapter} 超出原版範圍"));
        }
        let mut matches = Vec::new();
        for (node_id, node) in &graph.nodes {
            if node.r#type != "battle" || node.units.is_empty() || node.scenario.is_empty() || node.map.is_empty() {
                continue;
            }
            match battle::load_scenario(&asset_path(&node.scenario)) {
                Ok(scenario) if scenario.chapter == chapter + 1 => {}
                _ => continue,
            }
            matches.push(NativeContinueBattleSource {
                node_id: node_id.clone(),
                units_path: node.units.clone(),
                scenario_path: node.scenario.clone(),
                node_map: node.map.clone(),
            });
        }
        if matches.len() != 1 {
            return Err(game_err!("原版續戰：章節 {chapter} 對應戰鬥節點數={}，拒絕猜測", matches.len()));
        }
        Ok(matches.remove(0))
    }

    /// Go：`native_continue_handoff.go:56`，`func (g *Game) nativeContinueTitleTimerSeed() (int, error)`
    pub(crate) fn native_continue_title_timer_seed(&mut self) -> Result<i64> {
        let raw = std::env::var("FD2_NATIVE_TITLE_TICK").unwrap_or_default();
        self.native_continue_title_timer_seed_from(&raw)
    }

    /// `native_continue_title_timer_seed` 讀完環境變數之後的部分；拆出來讓測試不必改行程環境。
    pub(crate) fn native_continue_title_timer_seed_from(&mut self, raw: &str) -> Result<i64> {
        if raw.is_empty() {
            if let (tick, true) = self.native_title_clock.current() {
                return Ok(tick);
            }
            let now = self.game_now();
            return Ok(self.native_title_clock.sample(now));
        }
        // Go `strconv.Atoi`：與 `str::parse::<i64>` 同樣接受正負號、拒絕空白與溢位。
        match raw.parse::<i64>().ok() {
            Some(tick) if (-0x8000..=0x7fff).contains(&tick) => Ok(tick),
            _ => Err(GameError::new("原版續戰：FD2_NATIVE_TITLE_TICK 不在 signed 16-bit 範圍")),
        }
    }

    /// loadNativeContinueFromCurrentSnapshot owns the title CONTINUE application
    /// caller.  It resolves an exact editable battle source, builds every typed
    /// adapter on private state, and publishes only after the complete handoff is
    /// valid. Missing save, invalid deterministic timer override, assets, or an ambiguous chapter mapping keeps
    /// the title active and never mutates the current battle.
    ///
    /// Go：`native_continue_handoff.go:76`，`func (g *Game) loadNativeContinueFromCurrentSnapshot(path string) error`
    pub(crate) fn load_native_continue_from_current_snapshot(&mut self, path: &str) -> Result<()> {
        let timer = self.native_continue_title_timer_seed()?;
        let saved = LoadedMapFields::take(self);
        let candidate = match self.prepare_native_continue_from_current_snapshot(path, timer) {
            Ok(candidate) => candidate,
            Err(err) => {
                saved.restore(self);
                return Err(err);
            }
        };
        if let Err(err) = self.commit_native_continue(candidate) {
            saved.restore(self);
            return Err(err);
        }
        Ok(())
    }

    /// 巢狀讀檔的準備：與標題 CONTINUE 同一個準備函式，成功時把新地圖欄位連同候選一起移出，`Game` 維持
    /// 讀檔前的戰場。
    pub(crate) fn prepare_native_continue_load(
        &mut self,
        path: &str,
        timer: i64,
    ) -> Result<NativeContinueLoadCandidate> {
        let saved = LoadedMapFields::take(self);
        let prepared = self.prepare_native_continue_from_current_snapshot(path, timer);
        let map = LoadedMapFields::take(self);
        saved.restore(self);
        Ok(NativeContinueLoadCandidate { map, candidate: prepared? })
    }

    /// 巢狀讀檔答「是」、收框結束後換上候選：Go `action_overlay_runtime.go:731` 的 `*g = candidate`。
    ///
    /// Go 換上的是準備當下的整份 `Game`。準備到確認之間改過的欄位，指令環、系統選單、確認框與延遲都已被發布裡的
    /// `resetActionOverlayLifecycle` 歸零，兩邊相同；不同的只有逐幀的值（`frame`、虛擬時鐘、確認框脈動與嘴形
    /// 擁有者），Go 會倒回準備當下，Rust 保留現值。
    pub(crate) fn publish_native_continue_load(&mut self, load: NativeContinueLoadCandidate) {
        let NativeContinueLoadCandidate { map, candidate } = load;
        let old = LoadedMapFields::take(self);
        map.restore(self);
        if let Err(err) = self.commit_native_continue(candidate) {
            old.restore(self);
            self.load_err = format!("原版目前戰況讀檔：{err}");
        }
    }

    /// prepareNativeContinueFromCurrentSnapshot builds the complete native current
    /// battle restore on a private Game. Both title CONTINUE and in-battle LOAD use
    /// this one transaction; only their clock producer and publication timing differ.
    ///
    /// Go：`native_continue_handoff.go:92`，`func (g *Game) prepareNativeContinueFromCurrentSnapshot(path string, timer int) (Game, error)`
    ///
    /// 所有權（見檔頭）：成功時 `Game` 只有 `load_map` 改寫的欄位換成新地圖，其餘發布值放在回傳的候選裡；
    /// 失敗時呼叫端放回 `load_map` 的欄位。
    pub(crate) fn prepare_native_continue_from_current_snapshot(
        &mut self,
        path: &str,
        timer: i64,
    ) -> Result<NativeContinueCandidate> {
        if path.is_empty() {
            return Err(GameError::new("原版續戰：未提供 FD2_NATIVE_SAVE"));
        }
        if !(-0x8000..=0x7fff).contains(&timer) {
            return Err(GameError::new("原版續戰：呈現時鐘不在 signed 16-bit 範圍"));
        }
        let stored = fd2_formats::vfs::read(path).map_err(|err| game_err!("原版續戰：讀取 FD2.SAV：{err}"))?;
        let plain = fdsave::decode(&stored).map_err(|err| game_err!("原版續戰：解碼 FD2.SAV：{err}"))?;
        let snapshot = fdsave::inspect_current_snapshot(&plain)
            .map_err(|err| game_err!("原版續戰：current-runtime 快照：{err}"))?;
        let chapter = i64::from(snapshot.header.chapter);
        let source = self.resolve_native_continue_battle_source(chapter)?;

        self.load_map(&source.node_map).map_err(|err| game_err!("原版續戰：地圖資產：{err}"))?;
        let mut state =
            battle::load(&asset_path(&source.units_path)).map_err(|err| game_err!("原版續戰：單位資產：{err}"))?;
        // pending-group validation compares the untouched authored FDFIELD
        // topology with the progressively materialized CONTINUE state.  Keep a
        // separate load so adapter writes cannot make that proof self-referential.
        let mut asset_state =
            battle::load(&asset_path(&source.units_path)).map_err(|err| game_err!("原版續戰：單位資產基準：{err}"))?;
        let scenario = battle::load_scenario(&asset_path(&source.scenario_path))
            .map_err(|err| game_err!("原版續戰：劇本資產：{err}"))?;
        let m = self.m.as_ref().expect("load_map 成功時 m 已設定");
        if scenario.chapter != chapter + 1
            || scenario.map < 0
            || state.w != m.w
            || state.h != m.h
            || asset_state.w != state.w
            || asset_state.h != state.h
        {
            return Err(GameError::new("原版續戰：戰場資產與 current-runtime 章節不一致"));
        }
        // CONTINUE 保留存檔中的 live roster／turn rows，不能用 SetupChecked 重播 on_battle_start；但正常戰鬥由
        // SetupChecked 綁入的 editable field rules 仍是 event75 等 runtime consumer 的必要來源。只綁規則到私有
        // 候選與未變動基準，後續 pending-group topology 比對才能在發布前拒絕任何分歧。
        scenario
            .bind_native_field_event_rules(Some(&mut state))
            .map_err(|err| game_err!("原版續戰：field rules：{err}"))?;
        scenario
            .bind_native_field_event_rules(Some(&mut asset_state))
            .map_err(|err| game_err!("原版續戰：field rules baseline：{err}"))?;
        self.bind_native_future_item_rows(Some(&mut state))
            .map_err(|err| game_err!("原版續戰：future item rows：{err}"))?;
        self.bind_native_movement_cost_rows(Some(&mut state))
            .map_err(|err| game_err!("原版續戰：movement rows：{err}"))?;
        self.bind_command_learn(Some(&mut state));
        self.bind_native_command_book(Some(&mut state));
        self.bind_native_command_resistances(Some(&mut state));
        let input = fdsave::build_continue_runtime_input(
            &snapshot,
            fdsave::ContinueRuntimeContext {
                chapter,
                field_width: state.w,
                field_height: state.h,
                selector_group_count: 0x100,
                title_timer_tick: timer,
                has_title_timer_tick: true,
            },
        )
        .map_err(|err| game_err!("原版續戰：typed input：{err}"))?;
        let mut catalog =
            campaign::load_native_character_catalog(&asset_path("assets/data/native_character_catalog.json"))
                .map_err(|err| game_err!("原版續戰：角色目錄：{err}"))?;
        campaign::materialize_native_continue_field_boundary(Some(&mut state), &input, chapter)?;
        campaign::materialize_native_continue_runtime_units(Some(&mut state), &input, &mut catalog)?;
        let (members, order, deploy, mut roster) =
            materialize_native_continue_persistent_party(&snapshot, &state, &mut catalog)?;
        for unit in roster.values_mut() {
            campaign::apply_equipped_attack_range(Some(unit), &self.shop_item_stats);
        }
        campaign::materialize_native_continue_map_timing(Some(&mut state), &input)?;
        let item_rows =
            battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))
                .map_err(|err| game_err!("原版續戰：item rows：{err}"))?;
        campaign::materialize_native_continue_pending_groups(
            Some(&mut state),
            &input,
            chapter,
            Some(&asset_state),
            Some(&scenario),
            &item_rows,
        )?;
        campaign::materialize_native_continue_interactive_boundary(Some(&mut state), &input)?;
        self.validate_native_continue_publication(&input, &state, &scenario, &source)?;
        let balance_state = load_balance_saved_state(path, &plain, -1)?;
        Ok(NativeContinueCandidate {
            input,
            state,
            scenario,
            source,
            members,
            order,
            deploy,
            roster,
            balance_state,
            plain,
        })
    }

    /// 寫回準備好的候選：Go `prepareNativeContinueFromCurrentSnapshot` 尾段的隊伍欄位、`publishNativeContinueBattle`、
    /// `restoreBalanceSavedState` 與 `nativeCurrentSavePlain`。發布已在準備階段驗證過，這裡的寫入都不會失敗；
    /// 發布若仍回錯誤，`Game` 尚未被改動。
    pub(crate) fn commit_native_continue(&mut self, candidate: NativeContinueCandidate) -> Result<()> {
        let NativeContinueCandidate {
            input,
            state,
            scenario,
            source,
            members,
            order,
            deploy,
            roster,
            balance_state,
            plain,
        } = candidate;
        self.publish_native_continue_battle(
            &input,
            state,
            scenario,
            &source.node_id,
            &source.units_path,
            &source.scenario_path,
        )?;
        self.party_members = members;
        self.party_join_order = order;
        self.party_deploy = deploy;
        self.party_roster = roster;
        self.restore_balance_saved_state(balance_state);
        self.native_current_save_plain = plain;
        Ok(())
    }

    /// `publishNativeContinueBattle` 寫入前的全部檢查（Go 在副本上檢查，失敗就丟掉副本）。成功時回傳要發布的
    /// 系統選項。Rust 另先確認戰場有原生視圖狀態：Go 在發布最後的 `syncNativeMapView` 才發現，屆時副本被丟掉；
    /// Rust 已經寫進 `Game`，所以提前檢查。
    fn validate_native_continue_publication(
        &self,
        input: &fdsave::ContinueRuntimeInput,
        state: &battle::State,
        scenario: &battle::Scenario,
        source: &NativeContinueBattleSource,
    ) -> Result<fdother::NativeSystemOptions> {
        campaign::validate_native_continue_battle_handoff(input, Some(state), Some(scenario))?;
        let header = input.header;
        let options = fdother::NativeSystemOptions {
            raw_53af9: header.raw_53af9,
            raw_51aab: header.hud_gate_a,
            raw_51e61: header.raw_51e61,
            raw_51e62: header.raw_51e62,
        };
        options.validate().map_err(|err| game_err!("native CONTINUE battle handoff: system options: {err}"))?;
        if self.m.as_ref().is_none_or(|m| m.w != state.w || m.h != state.h) {
            return Err(GameError::new("native CONTINUE battle handoff: map asset is unavailable"));
        }
        let Some(graph) = self.camp.as_ref().and_then(|camp| camp.c.as_ref()) else {
            return Err(GameError::new("native CONTINUE battle handoff: campaign graph is unavailable"));
        };
        let Some(node) = graph.nodes.get(&source.node_id).filter(|node| node.r#type == "battle") else {
            return Err(game_err!("native CONTINUE battle handoff: node {:?} is not a battle", source.node_id));
        };
        if source.units_path.is_empty()
            || source.scenario_path.is_empty()
            || node.units != source.units_path
            || node.scenario != source.scenario_path
        {
            return Err(GameError::new("native CONTINUE battle handoff: campaign asset identity mismatch"));
        }
        if !state.has_native_map_view_state {
            return Err(GameError::new("native CONTINUE battle handoff: map view publication failed"));
        }
        Ok(options)
    }

    /// publishNativeContinueBattle is the application-owned half of the native
    /// CONTINUE boundary.  It consumes a state that has already passed all typed
    /// save/resource adapters and publishes it to Game in one shallow transaction;
    /// it never calls resetBattle or Scenario.Setup, so saved turn/runtime order is
    /// not replaced by an authored battle opening.
    ///
    /// The title caller is intentionally separate: it must provide the signed BIOS
    /// timer seed and resolve the exact campaign node.  Missing either input keeps
    /// title CONTINUE fail-closed; this E1 path does not claim BIOS timing parity.
    ///
    /// Go：`native_continue_handoff.go:297`，`func (g *Game) publishNativeContinueBattle( input fdsave.ContinueRuntimeInput, state *battle.State, scenario *battle.Scenario, nodeID, unitsPath, scenarioPath string, ) error`
    ///
    /// 檢查全部在寫入之前（`validate_native_continue_publication`），失敗時 `Game` 不變。Go 複製 Runner 並
    /// 另建旗標表是為了不改到原指標；Rust 的 Runner 是值，直接改 `cur`。
    pub(crate) fn publish_native_continue_battle(
        &mut self,
        input: &fdsave::ContinueRuntimeInput,
        state: battle::State,
        scenario: battle::Scenario,
        node_id: &str,
        units_path: &str,
        scenario_path: &str,
    ) -> Result<()> {
        let source = NativeContinueBattleSource {
            node_id: node_id.to_string(),
            units_path: units_path.to_string(),
            scenario_path: scenario_path.to_string(),
            node_map: String::new(),
        };
        let options = self.validate_native_continue_publication(input, &state, &scenario, &source)?;

        self.camp.as_mut().unwrap().cur = node_id.to_string();
        self.st = Some(state);
        self.sc = Some(scenario);
        self.title_phase.clear();
        self.story_bg = false;
        self.story_actors = Vec::new();
        self.story_roster = Vec::new();
        self.story_composition_event_bytes = Vec::new();
        self.story_spawned = BTreeMap::new();
        self.story_roster_path.clear();
        self.story_party_scenario.clear();
        self.story_native_map_view = battle::NativeMapViewState::default();
        self.has_story_native_map_view = false;
        self.dialog = Vec::new();
        (self.dlg_shown, self.dlg_phase, self.dlg_t) = (DLG_NONE, 0, 0);
        self.dlg_upper = None;
        (self.dlg_page, self.dlg_scroll_t, self.dlg_scroll_from) = (0, 0, 0);
        (self.beats, self.beat_idx, self.beat_delay) = (Vec::new(), -1, 0);
        (self.cam_pan, self.focus_job, self.act_job) = (None, None, None);
        (self.fade, self.transition_reveal) = (None, None);
        (self.indexed_transition, self.spawn_intro_transition) = (None, None);
        self.native_turn_staging = None;
        self.native_field_event61 = None;
        self.native_ai_idle_recovery = None;
        self.native_ai_abbreviated_physical = None;
        (self.battle_event, self.battle_event_delay) = (None, 0);
        (self.atk, self.walk) = (None, None);
        (self.sel, self.reach) = (None, BTreeMap::new());
        (self.moved, self.result) = (false, String::new());
        (self.msg, self.load_err) = (String::new(), String::new());
        self.native_chapter_restore = None;
        self.native_system_options = Some(options);
        self.gold = i64::from(input.header.currency);
        self.restore_native_map_hud_gate_a(options.raw_51aab);
        (self.native_map_work, self.native_map_vga) = (Vec::new(), Vec::new());
        self.native_map_clock.reset();
        self.reset_action_overlay_lifecycle();
        // 原版 E2 current-runtime 畫面與 0x16f55 的關聯目前是強推論：游標仍在儲存位置時，第一個 Return 應直接開
        // action overlay。這個一次性旗標只保留該 E2 首次輸入邊界；後續空游標面板由共用 0x117E7 owner 處理。
        self.native_continue_opening_confirm = true;
        let synced = self.sync_native_map_view();
        debug_assert!(synced, "validate_native_continue_publication 已確認 m 與原生視圖狀態");
        (self.prev_cur_x, self.prev_cur_y) = (self.cur_x, self.cur_y);
        Ok(())
    }

    /// consumeNativeContinueOpeningConfirm 僅辨識剛由原版 CONTINUE 發布的
    /// 第一個玩家確認，而且游標必須還在 save header 原樣記錄的位置。它只記錄
    /// 該 E2 首次輸入；共用空游標面板本身另由 0x117E7 直接指令證實。
    ///
    /// Go：`native_continue_handoff.go:379`，`func (g *Game) consumeNativeContinueOpeningConfirm() bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn consume_native_continue_opening_confirm(&mut self) -> bool {
        if !self.native_continue_opening_confirm {
            return false;
        }
        self.native_continue_opening_confirm = false;
        let Some(st) = self.st.as_ref().filter(|st| st.has_native_map_view_state) else {
            return false;
        };
        let view = &st.native_map_view_state;
        self.cur_x == view.cursor_x && self.cur_y == view.cursor_y
    }
}

/// Go：`native_continue_handoff.go:250`，`func materializeNativeContinuePersistentParty( snapshot fdsave.CurrentSnapshot, state *battle.State, catalog *campaign.NativeCharacterCatalog, ) (map[int]bool, []int, map[int]bool, map[int]battle.Unit, error)`
#[allow(clippy::type_complexity)]
pub(crate) fn materialize_native_continue_persistent_party(
    snapshot: &fdsave::CurrentSnapshot,
    state: &battle::State,
    catalog: &mut campaign::NativeCharacterCatalog,
) -> Result<(BTreeMap<i64, bool>, Vec<i64>, BTreeMap<i64, bool>, BTreeMap<i64, battle::Unit>)> {
    let mut members = BTreeMap::new();
    let mut order = Vec::with_capacity(snapshot.header.persistent_count as usize);
    let mut deploy = BTreeMap::new();
    let mut roster = BTreeMap::new();
    for (index, record) in snapshot.active_persistent_records().into_iter().enumerate() {
        let unit = campaign::materialize_native_persistent_party_record(record, catalog)
            .map_err(|err| game_err!("原版續戰：持續隊伍紀錄 {index}：{err}"))?;
        let id = unit.native_identity;
        if members.get(&id).copied().unwrap_or(false) {
            return Err(game_err!("原版續戰：持續隊伍重複 identity {id}"));
        }
        members.insert(id, true);
        order.push(id);
        roster.insert(id, unit);
    }
    for (index, unit) in state.units.iter().enumerate() {
        if unit.camp != battle::OWN {
            continue;
        }
        if !unit.has_native_identity || !members.get(&unit.native_identity).copied().unwrap_or(false) {
            return Err(game_err!("原版續戰：場上我方紀錄 {index} 缺少持續隊伍 identity"));
        }
        deploy.insert(unit.native_identity, true);
    }
    Ok((members, order, deploy, roster))
}

#[cfg(test)]
#[path = "native_continue_handoff/native_continue_handoff_test.rs"]
mod native_continue_handoff_test;

//! 截圖模式（`FD2_SHOT_*`、`FD2_CAMP_*`）。Go 的實作散在 `main.go`：
//!
//! | Rust | Go |
//! |---|---|
//! | [`Game::capture_shot`] | `main.go:10214` `captureShot` |
//! | [`Game::modern_hd_map_logical_image`] | `modern_hd_map_gpu.go:592` `modernHDMapLogicalImage` |
//! | [`Game::apply_shot_state_setup`] | `main.go:8640` `Update` 內的 `FD2_SHOT_*` 狀態設定 |
//! | [`Game::fast_forward_shot_campaign`] | `main.go:1625` `fastForwardShotCampaign` |
//! | [`Game::shot_camp_class_fixture`]、[`Game::shot_camp_prep_battle`] | `main.go:12074`、`:12094` `loadGame` 的 `FD2_CAMP_CLASS_FIXTURE`、`FD2_CAMP_PREP_BATTLE` |
//!
//! 截圖是證據產物：失敗即關閉（`load_err` 非空就不輸出檔案），不輸出近似圖。
//!
//! HD 世界圖依實際畫質線性縮至 640×400，再疊上邏輯畫面。

use std::borrow::Cow;

use super::*;

/// Go `fastForwardShotCampaign` 的 `maxSteps`。
const SHOT_FAST_FORWARD_MAX_STEPS: i64 = 200000;

/// Go `os.Getenv`：未設定或不是合法 Unicode 都回空字串。
pub(crate) fn shot_env(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

/// Go `fmt.Sscanf(v, "%d,%d", &x, &y)`：逐個掃描，第一個成功就寫入（與 `load_game` 的 `FD2_SHOT_CUR` 同一寫法）。
fn scan_int_pair(v: &str) -> (Option<i64>, Option<i64>) {
    let mut parts = v.splitn(2, ',');
    let Some(Ok(x)) = parts.next().map(|p| p.trim_start().parse::<i64>()) else {
        return (None, None);
    };
    let y = parts.next().and_then(|p| p.trim_start().parse::<i64>().ok());
    (Some(x), y)
}

fn logical_world(world: &Picture) -> Result<Picture> {
    let quarters = match (world.width, world.height) {
        (1920, 1200) => 12,
        (1280, 800) => 8,
        (960, 600) => 6,
        _ => return Err(game_err!("HD 世界圖截圖尺寸錯誤")),
    };
    let src = world.read_pixels();
    let stride = world.width as usize * 4;
    if src.len() != stride * world.height as usize {
        return Err(game_err!("HD 世界圖截圖緩衝長度錯誤"));
    }
    // 來源座標為 (目的座標 + 0.5) × 倍率 − 0.5。三種倍率都能以四分之一像素精確表示。
    let sample = |i: usize| {
        let q = i * quarters + quarters / 2 - 2;
        (q / 4, (q % 4) as u32)
    };
    let mut out = Picture::new_image(640, 400);
    for (y, row) in out.pixels_mut().as_chunks_mut::<{ 640 * 4 }>().0.iter_mut().enumerate() {
        let (sy, fy) = sample(y);
        for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (sx, fx) = sample(x);
            let pos = sy * stride + sx * 4;
            for (c, channel) in pixel.iter_mut().enumerate() {
                let horizontal = |i: usize| u32::from(src[i]) * (4 - fx) + u32::from(src[i + 4]) * fx;
                *channel = ((horizontal(pos + c) * (4 - fy) + horizontal(pos + c + stride) * fy + 8) / 16) as u8;
            }
        }
    }
    Ok(out)
}

impl Game {
    /// Go：`modern_hd_map_gpu.go:592`，`func (g *Game) modernHDMapLogicalImage(screen *ebiten.Image) *ebiten.Image`
    ///
    /// 沒有 HD 世界圖時直接借用邏輯畫面。
    pub(crate) fn modern_hd_map_logical_image<'a>(&self, screen: &'a Picture) -> Result<Cow<'a, Picture>> {
        let world = if self.modern_hd_battle_visible && self.modern_hd_battle_gpu.is_some() {
            self.modern_hd_battle_gpu.as_ref().and_then(|gpu| gpu.world.as_ref())
        } else if self.modern_hd_world_visible && self.modern_hd_map_gpu.is_some() {
            self.modern_hd_map_gpu.as_ref().and_then(|gpu| gpu.world.as_ref())
        } else {
            None
        };
        let Some(world) = world else { return Ok(Cow::Borrowed(screen)) };
        if (screen.width, screen.height) != (640, 400) || screen.read_pixels().len() != 640 * 400 * 4 {
            return Err(game_err!("HD 截圖邏輯畫面尺寸錯誤"));
        }
        let mut out = logical_world(world)?;
        out.draw_image(screen, &DrawImageOptions::default());
        Ok(Cow::Owned(out))
    }

    /// 存下目前畫面（`FD2_SHOT`）。`FD2_SHOT_STATE` 另寫同狀態旁車 JSON。
    ///
    /// Go：`main.go:10214`，`func (g *Game) captureShot(screen *ebiten.Image)`
    ///
    /// 與 Go 的順序差異：Go 先寫旁車再縮圖；Rust 先確認畫面可輸出，這樣 HD 世界圖被拒絕時旁車與圖片都不會留下。
    pub(crate) fn capture_shot(&mut self, screen: &Picture) {
        self.shot_taken = true;
        if !self.load_err.is_empty() {
            // 截圖是證據產物，不得把失敗即關閉（fail-closed）的錯誤狀態
            // 偽裝成可比較的執行期畫面。shotTaken 仍讓無人值守程序結束，
            // 呼叫端可用輸出檔不存在判定驗證失敗。
            eprintln!("shot rejected: {}", self.load_err);
            return;
        }
        let image = match self.modern_hd_map_logical_image(screen) {
            Ok(image) => image,
            Err(err) => {
                self.load_err = err.message().to_string();
                eprintln!("shot rejected: {}", self.load_err);
                return;
            }
        };
        let trace_path = shot_env("FD2_SHOT_STATE");
        if !trace_path.is_empty()
            && let Err(err) = self.write_shot_state_trace(&trace_path)
        {
            self.load_err = format!("截圖狀態追蹤：{}", err.message());
            eprintln!("shot trace rejected: {}", self.load_err);
            return;
        }
        save_shot(&image, &self.shot_path);
    }

    /// `Update` 在 `shotFrame-1` 幀做一次的截圖狀態設定。任何 `FD2_SHOT_*_STATE` 被拒絕時回錯誤，讓遊戲結束而不是
    /// 截到錯的畫面。
    ///
    /// Go：`main.go:8650`..`8920`，`Update` 內 `if !g.shotSetup && g.frame >= g.shotFrame-1` 的區塊。
    pub(crate) fn apply_shot_state_setup(&mut self) -> Result<()> {
        let spec = shot_env("FD2_SHOT_CHURCH_STATE");
        if !spec.is_empty() {
            let ok = parse_native_church_shot_state(&spec)
                .is_some_and(|(selection, pulse, gold)| self.set_native_church_shot_state(selection, pulse, gold));
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_CHURCH_STATE expects selection 0..3,pulse 0..3,gold 0..99999999 on a stable native church menu: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_TOWN_STATE");
        if !spec.is_empty() {
            let ok = parse_native_town_shot_state(&spec)
                .is_some_and(|(selection, pulse)| self.set_native_town_shot_state(selection, pulse));
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_TOWN_STATE expects selection 0..5,pulse 0..3 on a native town node: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_shot_state(&spec)
                .is_some_and(|(service, pulse, gold)| self.set_native_shop_shot_state(service, pulse, gold));
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_STATE expects service 0..3,pulse 0..3,gold 0..99999999 on a stable native shop menu: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_PURCHASE_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_purchase_shot_state(&spec).is_some_and(|(selection, start, gold)| {
                self.set_native_shop_purchase_shot_state(selection, start, gold)
            });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_PURCHASE_STATE expects selection,start-even,gold on a claimed native shop with a stable valid item window: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_CONFIRM_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_confirm_shot_state(&spec).is_some_and(|(good, choice, pulse, gold)| {
                self.set_native_shop_confirm_shot_state(good, choice, pulse, gold)
            });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_CONFIRM_STATE expects good,choice,pulse,gold on a claimed native shop with a valid editable good: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_INSUFFICIENT_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_insufficient_shot_state(&spec)
                .is_some_and(|(good, gold)| self.set_native_shop_insufficient_shot_state(good, gold));
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_INSUFFICIENT_STATE expects good,gold with gold below the editable price on a claimed native shop: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_EQUIPMENT_RECIPIENT_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_equipment_recipient_shot_state(&spec).is_some_and(
                |(good, selection, start, cycle, gold)| {
                    self.set_native_shop_equipment_recipient_shot_state(good, selection, start, cycle, gold)
                },
            );
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_EQUIPMENT_RECIPIENT_STATE expects good,selection,start,cycle,gold on an admitted native equipment recipient party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_EQUIP_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_equip_shot_state(&spec).is_some_and(|(mode, unit, item, start, gold)| {
                self.set_native_shop_equip_shot_state(&mode, unit, item, start, gold)
            });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_EQUIP_STATE expects roster|panel,unit,item,start,gold on an admitted native equip party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_TRANSFER_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_transfer_shot_state(&spec).is_some_and(
                |(mode, source, item, selection, start, gold)| {
                    self.set_native_shop_transfer_shot_state(&mode, source, item, selection, start, gold)
                },
            );
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_TRANSFER_STATE expects intro|source|items|dest_prompt|dest,source,item,selection,start,gold on an admitted native transfer party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE");
        if !spec.is_empty() {
            let ok = parse_native_shop_transfer_success_shot_state(&spec).is_some_and(
                |(mode, source, item, destination, post_source, selection, start, gold)| {
                    self.set_native_shop_transfer_success_shot_state(
                        &mode,
                        source,
                        item,
                        destination,
                        post_source,
                        selection,
                        start,
                        gold,
                    )
                },
            );
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE expects success_intro|success_items,source,item,destination,post_source,selection,start,gold on an admitted native transfer party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_SELL_STATE");
        if !spec.is_empty() {
            let ok =
                parse_native_shop_sell_shot_state(&spec).is_some_and(|(mode, unit, selection, start, cycle, gold)| {
                    self.set_native_shop_sell_shot_state(&mode, unit, selection, start, cycle, gold)
                });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_SELL_STATE expects roster|items,unit,selection,start,cycle,gold on an admitted native sell party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_SELL_CONFIRM_STATE");
        if !spec.is_empty() {
            let ok =
                parse_native_shop_sell_confirm_shot_state(&spec).is_some_and(|(unit, item, choice, pulse, gold)| {
                    self.set_native_shop_sell_confirm_shot_state(unit, item, choice, pulse, gold)
                });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_SELL_CONFIRM_STATE expects unit,item,choice,pulse,gold on an admitted native sell party: {spec:?}"
                ));
            }
        }
        let spec = shot_env("FD2_SHOT_SHOP_SELL_SUCCESS_STATE");
        if !spec.is_empty() {
            let ok =
                parse_native_shop_sell_success_shot_state(&spec).is_some_and(|(phase, unit, item, state, gold)| {
                    self.set_native_shop_sell_success_shot_state(&phase, unit, item, state, gold)
                });
            if !ok {
                return Err(game_err!(
                    "FD2_SHOT_SHOP_SELL_SUCCESS_STATE expects timeline|credit|return,unit,item,step|cycle,gold on an admitted native sell party: {spec:?}"
                ));
            }
        }
        if !shot_env("FD2_SHOT_DISMISS_DIALOG").is_empty() {
            self.dialog.clear();
            (self.dlg_shown, self.dlg_phase, self.dlg_page, self.dlg_scroll_t) = (DLG_NONE, 0, 0, 0);
        }
        for _ in 0..self.shot_turn {
            // 推進 N 個回合(觸發增援事件),驗證進場
            self.end_turn();
        }
        if self.shot_cur_x != 0 || self.shot_cur_y != 0 {
            self.position_screenshot_cursor(self.shot_cur_x, self.shot_cur_y);
        }
        if self.shot_sel {
            self.confirm();
        }
        if !shot_env("FD2_SHOT_RING").is_empty() {
            // 截圖驗證:建立可重現的戰場 action-overlay state
            self.dialog.clear(); // 清開場對白(避免蓋住環)
            // The shot harness proves renderer state, not player eligibility;
            // event-driven scenarios can still have all party records hidden
            // at this exact frame. Pick the first materialized unit deterministically.
            let first = self.st.as_ref().expect("FD2_SHOT_RING：g.st 為 nil").units.first().map(|u| (u.x, u.y));
            if let Some((x, y)) = first {
                (self.sel, self.cur_x, self.cur_y) = (Some(0), x, y);
            }
            if self.sel.is_some() {
                (self.moved, self.reach) = (true, BTreeMap::new());
                self.begin_action_overlay_open(1);
                // Default capture is the settled oracle. A documented
                // open:N/close:N override exposes each recovered present
                // without introducing synthetic input timing.
                self.action_overlay_phase = ACTION_OVERLAY_OPEN.to_string();
                self.action_overlay_frame = 3;
                let spec = shot_env("FD2_SHOT_RING_FRAME");
                if !spec.is_empty() {
                    let (phase, raw_frame, found) = match spec.split_once(':') {
                        Some((phase, raw_frame)) => (phase, raw_frame, true),
                        None => (spec.as_str(), "", false),
                    };
                    if let (true, Ok(frame)) = (found, raw_frame.parse::<i64>())
                        && (0..4).contains(&frame)
                    {
                        match phase {
                            "open" => {
                                (self.action_overlay_phase, self.action_overlay_frame) =
                                    (ACTION_OVERLAY_OPENING.to_string(), frame);
                                self.action_overlay_shot_hold = true;
                            }
                            "close" => {
                                (self.action_overlay_phase, self.action_overlay_frame) =
                                    (ACTION_OVERLAY_CLOSING.to_string(), frame);
                                self.action_overlay_shot_hold = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if !shot_env("FD2_SHOT_COMMAND").is_empty() && self.st.is_some() {
            // The raw command-grid oracle must choose a unit that actually owns
            // a materialized native command mask. The generic ring fixture may
            // have selected an enemy or a story-only record first.
            self.dialog.clear();
            let owner = self
                .st
                .as_ref()
                .unwrap()
                .units
                .iter()
                .enumerate()
                .find(|(_, u)| !u.native_command_ids().is_empty())
                .map(|(idx, u)| (idx, u.x, u.y));
            if let Some((idx, x, y)) = owner {
                (self.sel, self.cur_x, self.cur_y) = (Some(idx), x, y);
            }
            if self.sel.is_some() {
                self.reset_action_overlay_lifecycle();
                (self.native_command_open, self.native_command_sel) = (true, 0);
            }
        }
        if !shot_env("FD2_SHOT_SPELL").is_empty() {
            // 截圖驗證:開法術選單
            self.dialog.clear();
            self.confirm();
            self.confirm();
            let has_spells = self
                .sel
                .and_then(|idx| self.st.as_ref().and_then(|st| st.units.get(idx)))
                .is_some_and(|unit| !unit.spells.is_empty());
            if has_spells {
                self.reset_action_overlay_lifecycle();
                (self.spell_open, self.spell_sel) = (true, 0);
            }
        }
        let v = shot_env("FD2_SHOT_ATTACK");
        if !v.is_empty() {
            // 全螢幕戰鬥演出(驗證用):亞雷斯打盜賊
            self.dialog.clear(); // 清開場對白(避免蓋住演出)
            let fig = v.parse::<i64>().unwrap_or(0);
            // FD2_SHOT_ATTACK_INCOMING 換成「盜賊打亞雷斯」。台座跟的是我方
            // slice，不是當回合攻守，所以兩個方向都要能拍才驗得了圖層順序；
            // 只翻 atkOwn 而不換攻守單位會拍出「面板寫我方、圖還是我方在攻」
            // 的假樣本，驗不到真正的受擊側。
            let (mut atk_group, mut def_group) = (fig, 96);
            let (mut atk_name, mut def_name) = ("亞雷斯", "盜賊");
            let (mut atk_hp, mut atk_max, mut atk_lv) = (48, 48, 1);
            let (mut def_lv, mut def_hp0, mut def_hp1, mut def_max) = (2, 28, 8, 28);
            let mut atk_own = true;
            if !shot_env("FD2_SHOT_ATTACK_INCOMING").is_empty() {
                (atk_group, def_group) = (96, fig);
                (atk_name, def_name) = ("盜賊", "亞雷斯");
                (atk_hp, atk_max, atk_lv) = (28, 28, 2);
                (def_lv, def_hp0, def_hp1, def_max) = (1, 48, 38, 48);
                atk_own = false;
            }
            self.atk = self.new_atk_anim(
                atk_group, def_group, atk_name, def_name, atk_hp, atk_max, atk_lv, 0, 0, def_lv, 0, 0, def_hp0,
                def_hp1, def_max, 0, atk_own,
            );
            if self.atk.is_none() {
                self.load_err = format!("FD2_SHOT_ATTACK FIGANI presentation unavailable: {fig}");
            }
        }
        if !shot_env("FD2_SHOT_ATKSEL").is_empty() {
            // 截圖驗證:選單位→原地開環→模擬環選「攻擊」(ringSel==1)
            // 關環,進攻擊目標選擇階段(驗證武器攻擊距離高亮,doc32;搭配 FD2_SHOT_CUR 指定選哪個單位)。
            // 環的 case1 本身由 ringInput() 真實按鍵觸發(inpututil 偵測,截圖模式無法送假按鍵),
            // 這裡直接複製 case1 的狀態轉移(g.ring=false),不能改呼叫 g.confirm() 三次
            // (ring 開啟時 confirm() 不會攔下,會落到「在自己格→待命」把 g.sel 清掉)。
            self.dialog.clear();
            self.confirm(); // 選取游標上的單位
            self.confirm(); // 原地(游標未動)→ 開指令環(moved=true, ring=true, ringSel=1)
            self.reset_action_overlay_lifecycle();
            let (message, ok) = self.locale_message("battle.attack.choose_target", &[]);
            if ok {
                self.publish_action_result_message(message);
            }
            let v = shot_env("FD2_SHOT_CUR2");
            if !v.is_empty() {
                // 進攻擊階段後把游標挪開(驗證高亮不被HUD面板擋住)
                let (x, y) = scan_int_pair(&v);
                if let Some(x) = x {
                    self.cur_x = x;
                    if let Some(y) = y {
                        self.cur_y = y;
                    }
                }
            }
        }
        Ok(())
    }

    /// Bounded headless oracle only: construct one native-eligible
    /// Lv20+ roster record so xvfb can exercise the church target UI.
    ///
    /// Go：`main.go:12074`，`loadGame` 內 `if os.Getenv("FD2_CAMP_CLASS_FIXTURE") != ""` 區塊。
    pub(crate) fn shot_camp_class_fixture(&mut self) {
        self.party_members = BTreeMap::from([(9, true)]);
        self.party_join_order = vec![9];
        // `battle::Unit` 有私有欄位，不能用結構更新語法，逐欄指定。
        let mut unit = battle::Unit::default();
        unit.camp = battle::OWN;
        unit.name = "悠妮".into();
        unit.cls_name = "法師".into();
        unit.class_id = 5;
        unit.lv = 20;
        unit.hp = 80;
        unit.max_hp = 80;
        unit.mp = 20;
        unit.max_mp = 20;
        unit.ap = 30;
        unit.dp = 20;
        unit.dx = 10;
        unit.mv = 5;
        unit.hit = 10;
        unit.ev = 10;
        unit.portrait = 9;
        unit.fig = 9;
        unit.battle_fig = 9;
        unit.native_identity = 9;
        unit.has_native_identity = true;
        unit.map_selector_key = 9;
        unit.has_map_selector_key = true;
        unit.on_field = true;
        unit.inventory = battle::NilableVec::from_vec(vec![0x58, 0x5a]);
        unit.equipped = battle::NilableVec::from_vec(vec![true, false]);
        unit.inventory_slots = battle::NilableVec::from_vec(vec![0x58, 0x5a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
        self.party_roster = BTreeMap::from([(9, unit)]);
    }

    /// Headless post-handler oracle: materialize a named battle node before
    /// jumping to its following cutscene. Normal campaign play never sets this
    /// variable; it exists so screenshots can exercise the real canonical
    /// battle slots instead of bypassing the required runtime context.
    ///
    /// Go：`main.go:12094`，`loadGame` 內 `if prep := os.Getenv("FD2_CAMP_PREP_BATTLE"); prep != ""` 區塊。
    pub(crate) fn shot_camp_prep_battle(&mut self, c: &campaign::Campaign, prep: &str) {
        let Some(battle_node) = c.nodes.get(prep).filter(|n| n.r#type == "battle") else {
            return;
        };
        if !battle_node.map.is_empty()
            && let Err(err) = self.load_map(&battle_node.map)
        {
            self.load_err = format!("prep map: {}", err.message());
        }
        self.reset_battle(&battle_node.units, &battle_node.scenario);
        if let Ok(turn) = shot_env("FD2_CAMP_PREP_TURN").parse::<i64>()
            && turn > 0
            && self.st.is_some()
            && self.sc.is_some()
        {
            self.st.as_mut().unwrap().turn = turn;
            self.sc.as_mut().unwrap().fire(self.st.as_mut(), "on_turn_end", "");
            self.apply_scenario_party_joins();
        }
        if let Ok(group) = shot_env("FD2_CAMP_PREP_DEAD_GROUP").parse::<i64>()
            && let Some(st) = self.st.as_mut()
        {
            for unit in st.units.iter_mut().filter(|unit| unit.group == group) {
                unit.hp = 0;
            }
        }
    }

    /// fastForwardShotCampaign 只供 FD2_SHOT_FAST_FORWARD=1 的隔離畫面證據。
    /// 它仍從目前 campaign 節點執行既有 BeatRunner，逐一完成阻塞拍的「狀態副作用」；
    /// 不會在一般玩家路徑啟用，也不把不同節點或未證實的 handler 直接接成戰鬥。
    /// 對白／走位／姿態／鏡頭／淡出只略過可見時間，LOADCH、SPAWN、JOIN、SYNC、
    /// SET_CHAPTER 與原生資源驗證仍由 beatStart 真實執行。遇到未完成的原生 renderer
    /// 或無法辨識的阻塞狀態時立即失敗（fail-closed），避免產生看似正式的截圖。
    ///
    /// Go：`main.go:1625`，`func (g *Game) fastForwardShotCampaign() error`
    pub(crate) fn fast_forward_shot_campaign(&mut self) -> Result<()> {
        if self.camp.is_none() {
            return Err(game_err!("shot fast-forward requires campaign"));
        }
        // Go 的 `gameNow()` 讀 `time.Now()`，載入階段就是非零時間；Rust 的 `virtual_now` 由驅動端每幀推進，
        // `load_game` 時仍是零值，零值會讓 `nativeBIOSClock.Sample` 把 `last` 當成未設定，第一次對白合成就停在
        // "auxiliary timing unavailable"。這裡取虛擬時鐘的起點（KNOWN_DIFFERENCES `shot-fast-forward-virtual-clock`）；
        // 驅動端的第一幀時間不小於起點，之後照常推進。
        if self.virtual_now.is_zero() {
            self.virtual_now = VIRTUAL_CLOCK_ORIGIN;
        }
        let max_steps = SHOT_FAST_FORWARD_MAX_STEPS;
        // 每個阻塞工作的「逐步推進到結束」迴圈：`prep` 在每一步前承認呈現，`step` 是正式的逐幀方法。
        macro_rules! drive_job {
            ($g:ident, $field:ident, $msg:expr, |$job:ident| $prep:expr, $step:expr) => {{
                let mut ticks = 0;
                while $g.$field.is_some() && ticks < max_steps {
                    if let Some($job) = $g.$field.as_mut() {
                        $prep;
                    }
                    $step;
                    ticks += 1;
                }
                if $g.$field.is_some() {
                    return Err(game_err!($msg));
                }
            }};
        }
        let g = self;
        for _ in 0..max_steps {
            let Some((node_type, cur)) =
                g.camp.as_ref().and_then(|camp| camp.node().map(|n| (n.r#type.clone(), camp.cur.clone())))
            else {
                return Ok(());
            };
            if node_type == "battle" {
                return Ok(());
            }
            if node_type != "story" && node_type != "cutscene" {
                return Err(game_err!("shot fast-forward reached non-battle node={cur:?} type={node_type:?}"));
            }
            if !g.load_err.is_empty() {
                return Err(game_err!("shot fast-forward stopped: {}", g.load_err));
            }
            if let Some(current) = g.dialog.last() {
                if current.native_dialogue.is_some() {
                    // 原生對話現在具有開框、逐字、分頁與收框四個正式相位。
                    // 快轉仍逐步呼叫相同的 progress 與 input owner；不可再用舊的
                    // dlgAdvance 直接跳過逐字／收框，否則會永遠停在 progress=-1。
                    (g.dlg_phase, g.dlg_t, g.dlg_scroll_t) = (0, 0, 0);
                    if g.native_dialogue_closing_live {
                        g.step_native_story_dialogue_progress();
                        continue;
                    }
                    if g.dlg_page >= 0
                        && (g.dlg_page as usize) < g.native_dialogue_progressive.len()
                        && g.native_dialogue_progress
                            < g.native_dialogue_progressive[g.dlg_page as usize].len() as i64 - 1
                    {
                        g.step_native_story_dialogue_progress();
                        continue;
                    }
                    let mut node = g.camp.as_ref().unwrap().node().cloned();
                    if !g.handle_native_story_input(node.as_mut(), NativeStoryInput { enter: true, escape: false }) {
                        return Err(game_err!(
                            "shot fast-forward native dialogue input rejected at node={cur:?} beat={}",
                            g.beat_idx
                        ));
                    }
                    continue;
                }
                // 逐頁、逐句重播 Enter 的狀態轉移；不可直接清空長句，否則
                // 截圖雖然前進，卻無法證明對白腳本與頁數已被消費。
                g.dlg_scroll_t = 0;
                if g.dlg_advance() && g.dialog.is_empty() {
                    (g.dlg_shown, g.dlg_phase, g.dlg_t) = (DLG_NONE, 0, 0);
                    g.beat_advance();
                }
            } else if !g.story_walks.is_empty() {
                // 使用正式逐幀方法完成走位，保留格線終點、姿態與 callback。
                let mut ticks = 0;
                while !g.story_walks.is_empty() && ticks < max_steps {
                    g.step_story_walks();
                    ticks += 1;
                }
                if !g.story_walks.is_empty() {
                    return Err(game_err!("shot fast-forward story walk exceeded step bound"));
                }
            } else if g.act_job.is_some() {
                // acting frame 仍透過原本的 0x1366a 轉錄執行；只壓縮每格的
                // 7 tick 顯示等待，不改變最終座標／pose。
                let mut ticks = 0;
                while g.act_job.is_some() && ticks < max_steps {
                    g.step_act_job();
                    ticks += 1;
                }
                if g.act_job.is_some() {
                    return Err(game_err!("shot fast-forward acting exceeded step bound"));
                }
            } else if g.focus_job.is_some() {
                let mut ticks = 0;
                while g.focus_job.is_some() && ticks < max_steps {
                    g.step_focus_unit();
                    ticks += 1;
                }
                if g.focus_job.is_some() {
                    return Err(game_err!("shot fast-forward focus exceeded step bound"));
                }
            } else if g.cam_pan.is_some() {
                // callback 會進入下一拍；先清 job 避免 callback 重入時被視為
                // 舊拍仍在執行。線性 pan 的終點就是 Beat payload 的終點。
                let job = g.cam_pan.take().unwrap();
                (g.cam_x, g.cam_y) = (job.to_x, job.to_y);
                if !g.sync_story_native_map_pan_view() {
                    return Err(game_err!("shot fast-forward camera view: {}", g.load_err));
                }
                if let Some(then) = job.then {
                    then(g);
                }
            } else if g.fade.is_some() {
                let job = g.fade.take().unwrap();
                if let Some(then) = job.then {
                    then(g);
                }
            } else if g.transition_reveal.is_some() {
                drive_job!(
                    g,
                    transition_reveal,
                    "shot fast-forward native 0x24B4D exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.ticks = 0;
                    },
                    g.step_transition_reveal()
                );
            } else if g.native_palette_ramp.is_some() {
                // Draw() normally acknowledges the currently presented DAC step.
                drive_job!(
                    g,
                    native_palette_ramp,
                    "shot fast-forward palette ramp exceeded step bound",
                    |job| job.drawn = true,
                    g.step_native_palette_ramp()
                );
            } else if g.native_palette_pulse.is_some() {
                drive_job!(
                    g,
                    native_palette_pulse,
                    "shot fast-forward native 0x35E5A exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.wait = 0;
                    },
                    g.step_native_palette_pulse()
                );
            } else if g.spawn_intro_transition.is_some() {
                // Each pass still goes through the real stepper and preserves its
                // sound callback; only the visual present acknowledgement is synthetic.
                drive_job!(
                    g,
                    spawn_intro_transition,
                    "shot fast-forward spawn intro exceeded step bound",
                    |job| job.drawn = true,
                    g.step_native_spawn_intro()
                );
            } else if g.indexed_transition.is_some() {
                drive_job!(
                    g,
                    indexed_transition,
                    "shot fast-forward indexed transition exceeded step bound",
                    |job| job.drawn = true,
                    g.step_native_indexed_transition()
                );
            } else if g.native_ch20_sky_key.is_some() {
                drive_job!(
                    g,
                    native_ch20_sky_key,
                    "shot fast-forward native 0x24336 exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.ticks = 0;
                    },
                    g.step_native_ch20_sky_key()
                );
            } else if g.native_ch23_loop.is_some() {
                drive_job!(
                    g,
                    native_ch23_loop,
                    "shot fast-forward native ch23 loop exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.wait_frames = 0;
                    },
                    {
                        let now = g.native_map_clock.last + NATIVE_BIOS_TICK_PERIOD;
                        g.step_native_ch23_loop_at(now);
                    }
                );
            } else if g.native2189_a.is_some() {
                drive_job!(
                    g,
                    native2189_a,
                    "shot fast-forward native 0x2189A exceeded step bound",
                    |job| job.drawn = true,
                    g.step_native_2189a()
                );
            } else if g.native_unit_present.is_some() {
                drive_job!(
                    g,
                    native_unit_present,
                    "shot fast-forward native 0x22253 exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.wait = 0;
                    },
                    g.step_native_unit_present()
                );
            } else if g.native_ch28_post_present.is_some() {
                drive_job!(
                    g,
                    native_ch28_post_present,
                    "shot fast-forward native 0x1DB65 exceeded step bound",
                    |job| {
                        job.drawn = true;
                        job.wait = 0;
                    },
                    g.step_native_ch28_post_present()
                );
            } else if g.beat_delay > 0 {
                g.beat_delay = 0;
                g.beat_advance();
            } else if g.story_auto_advance > 0 {
                g.story_auto_advance = 0;
                let node = g.camp.as_ref().unwrap().node().cloned().unwrap();
                g.advance_story_node(&node);
            } else {
                return Err(game_err!("shot fast-forward stuck at node={cur:?} beat={}", g.beat_idx));
            }
        }
        let cur = g.camp.as_ref().map(|camp| camp.cur.clone()).unwrap_or_default();
        Err(game_err!(
            "shot fast-forward exceeded campaign step bound: node={cur:?} beat={} dialog={} page={} progress={} opening={} closing={} closing_live={}",
            g.beat_idx,
            g.dialog.len(),
            g.dlg_page,
            g.native_dialogue_progress,
            g.native_dialogue_opening.len(),
            g.native_dialogue_closing.len(),
            g.native_dialogue_closing_live
        ))
    }
}

#[cfg(test)]
mod shot_mode_test;

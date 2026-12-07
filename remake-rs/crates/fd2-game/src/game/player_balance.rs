//! Go 來源：`remake/cmd/fd2/player_balance.go`（629 行）。
//!
//! 能力設定編輯器：調整我方當前能力、升級成長、特技命中、敵人整體強度與敵方施法／道具經驗開關。
//! 工具列「能力」鈕開啟（使用者 2026-11-29 決定放進工具列）。面板畫在與按鍵設定相同的 1920×1200 疊層
//! （Go `balanceSurface`），座標都是 640×400 的三倍。

use super::*;

/// Go：`player_balance.go:20`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct BalanceEditor {
    pub(crate) names: BTreeMap<i64, String>,
    pub(crate) open: bool,
    pub(crate) ack: i64,
    pub(crate) tab: i64,
    pub(crate) person: i64,
    pub(crate) command: i64,
    pub(crate) field: i64,
    pub(crate) all: bool,
    pub(crate) draft: Option<battle::BalanceOptions>,
    pub(crate) values: [i64; 5],
    pub(crate) input: String,
    pub(crate) message: String,
}

/// Go：`player_balance.go:29`，`var playerBalanceButton = image.Rect(569, 3, 599, 21)`。Rust 的工具列重新排過
/// （`player_toolbar.rs` 的 `BUTTONS`），能力鈕在 `586..609`；這個常數只記 Go 的原位置供對照。
#[allow(dead_code)]
pub(crate) const GO_PLAYER_BALANCE_BUTTON: Rectangle = rect(569, 3, 599, 21);

/// 「敵人強度」頁的「敵方施法與道具得經驗」開關（重製端擴充，#315；Go 沒有）。
pub(crate) const BALANCE_ENEMY_EXP_TOGGLE: Rectangle = rect(438, 228, 570, 252);

/// `image.Point.In(image.Rectangle)`：左上含、右下不含。
fn point_in(at: (i64, i64), r: Rectangle) -> bool {
    (r.min.x..r.max.x).contains(&at.0) && (r.min.y..r.max.y).contains(&at.1)
}

/// Go：`player_balance.go:122`，`func balanceRateValues(r battle.GrowthRates) [5]int`
pub(crate) fn balance_rate_values(r: battle::GrowthRates) -> [i64; 5] {
    [r.hp, r.mp, r.ap, r.dp, r.dx]
}

/// Go：`player_balance.go:123`，`func balanceValuesRate(v [5]int) battle.GrowthRates`
pub(crate) fn balance_values_rate(v: [i64; 5]) -> battle::GrowthRates {
    battle::GrowthRates { hp: v[0], mp: v[1], ap: v[2], dp: v[3], dx: v[4] }
}

/// 編輯對象：Go `balanceUnit` 回傳的 `*battle.Unit`。戰場上的單位直接改（`index`），只在名冊的回傳複本。
pub(crate) struct BalanceUnit {
    pub(crate) unit: battle::Unit,
    pub(crate) index: Option<UnitIdx>,
}

impl Game {
    /// Go：`player_balance.go:32`，`func (g *Game) balanceAllowed() bool`
    pub(crate) fn balance_allowed(&self) -> bool {
        self.player_poster_controls_allowed()
            && self.title_phase.is_empty()
            && self.camp.is_some()
            && self.walk.is_none()
            && self.native_player_status.is_none()
            && !self.ring
            && !self.native_command_open
            && !self.ai_busy
            && self.act_job.is_none()
            && self.battle_event.is_none()
            && self.cam_pan.is_none()
            && self.native_turn_staging.is_none()
            && self.native_level_up_dialogue.is_none()
            && self.native_system_end_turn_ui.is_none()
            && self.banner_t == 0
            && self.action_overlay_phase.is_empty()
    }

    /// Go：`player_balance.go:38`，`func (g *Game) openBalanceEditor()`
    ///
    /// Go 以 JSON 往返複製 `g.balance` 到新的草稿；`BalanceOptions` 的欄位都會序列化，Rust 直接 `clone`。
    pub(crate) fn open_balance_editor(&mut self) {
        if !self.balance_allowed() {
            self.msg = "請在操作空檔開啟能力設定".into();
            return;
        }
        self.balance_ui = BalanceEditor {
            open: true,
            all: true,
            field: -1,
            draft: Some(self.balance.clone().unwrap_or_else(battle::new_balance_options)),
            ..Default::default()
        };
        if let Ok(catalog) =
            campaign::load_native_character_catalog(&asset_path("assets/data/native_character_catalog.json"))
        {
            self.balance_ui.names = catalog.identities.into_iter().map(|entry| (entry.id, entry.name)).collect();
        }
        self.load_balance_values();
        // 工具列在一般 Game.Update 之前就吃掉這次點擊。
        self.record_input_audit_state();
    }

    /// Go：`player_balance.go:59`，`func (g *Game) balanceIDs() []int`
    pub(crate) fn balance_ids(&self) -> Vec<i64> {
        let mut ids: Vec<i64> = self.party_roster.keys().copied().filter(|id| (0..32).contains(id)).collect();
        if let Some(st) = &self.st {
            for unit in &st.units {
                let (id, ok) = battle::balance_identity(Some(unit));
                if ok && !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        ids.sort();
        ids
    }

    /// Go：`player_balance.go:80`，`func (g *Game) balanceUnit(id int) *battle.Unit`
    pub(crate) fn balance_unit(&self, id: i64) -> Option<BalanceUnit> {
        if let Some(st) = &self.st {
            for (index, unit) in st.units.iter().enumerate() {
                if battle::balance_identity(Some(unit)) == (id, true) {
                    return Some(BalanceUnit { unit: unit.clone(), index: Some(index) });
                }
            }
        }
        self.party_roster.get(&id).map(|unit| BalanceUnit { unit: unit.clone(), index: None })
    }

    /// Go：`player_balance.go:94`，`func (g *Game) balanceSelected() (int, *battle.Unit)`
    pub(crate) fn balance_selected(&mut self) -> (i64, Option<BalanceUnit>) {
        let ids = self.balance_ids();
        if ids.is_empty() {
            return (-1, None);
        }
        let n = ids.len() as i64;
        self.balance_ui.person = (self.balance_ui.person % n + n) % n;
        let id = ids[self.balance_ui.person as usize];
        (id, self.balance_unit(id))
    }

    /// 暫停中的編輯器仍回報收到的輸入。檢視索引取模後的選擇，不改選擇、數值、遊戲狀態，也不消耗亂數。
    ///
    /// Go：`player_balance.go:106`，`func (g *Game) balanceAuditState() map[string]any`
    pub(crate) fn balance_audit_state(&self) -> AuditRow {
        let b = &self.balance_ui;
        let ids = self.balance_ids();
        let (mut id, mut command) = (-1, -1);
        if !ids.is_empty() {
            let n = ids.len() as i64;
            id = ids[((b.person % n + n) % n) as usize];
            let commands = self.balance_commands(self.balance_unit(id).as_ref().map(|u| &u.unit));
            if !commands.is_empty() {
                let m = commands.len() as i64;
                command = commands[((b.command % m + m) % m) as usize];
            }
        }
        AuditRow::from([
            ("open", b.open.into()),
            ("ack", b.ack.into()),
            ("tab", b.tab.into()),
            ("person_index", b.person.into()),
            ("ids", AuditValue::nil_ints(ids)),
            ("identity", id.into()),
            ("command_id", command.into()),
            ("field", b.field.into()),
            ("values", AuditValue::ints(b.values)),
            ("message", b.message.as_str().into()),
        ])
    }

    /// Go：`player_balance.go:127`，`func (g *Game) balanceCommands(u *battle.Unit) []int`
    pub(crate) fn balance_commands(&self, u: Option<&battle::Unit>) -> Vec<i64> {
        let Some(u) = u else { return Vec::new() };
        (0..36).filter(|&id| u.native_command_mask[(id / 8) as usize] & (1 << (id % 8)) != 0).collect()
    }

    fn balance_draft(&mut self) -> &mut battle::BalanceOptions {
        self.balance_ui.draft.get_or_insert_with(battle::new_balance_options)
    }

    /// Go：`player_balance.go:140`，`func (g *Game) loadBalanceValues()`
    pub(crate) fn load_balance_values(&mut self) {
        self.balance_ui.field = -1;
        self.balance_ui.input.clear();
        self.balance_ui.message.clear();
        let (id, u) = self.balance_selected();
        match self.balance_ui.tab {
            0 => {
                if let Some(u) = u {
                    let s = u.unit.balance_stats();
                    self.balance_ui.values = [s.hp, s.mp, s.ap, s.dp, s.dx];
                }
            }
            1 => {
                let all = self.balance_ui.all;
                let draft = self.balance_draft();
                let mut r = draft.growth;
                if !all && let Some(v) = draft.characters.get(&id) {
                    r = *v;
                }
                self.balance_ui.values = balance_rate_values(r);
            }
            2 => {
                let ids = self.balance_commands(u.as_ref().map(|u| &u.unit));
                if !ids.is_empty() {
                    let n = ids.len() as i64;
                    self.balance_ui.command = (self.balance_ui.command % n + n) % n;
                    let cmd = ids[self.balance_ui.command as usize];
                    let mut hit = 100;
                    if let Some(record) = self.native_command_book.get(cmd as usize) {
                        hit = record.hit;
                    }
                    if matches!(cmd, 22 | 26 | 27) {
                        hit = 50;
                    }
                    if let Some(&v) = self.balance_draft().skill_hit.get(&id).and_then(|m| m.get(&cmd)) {
                        hit = v;
                    }
                    self.balance_ui.values[0] = hit;
                }
            }
            3 => self.balance_ui.values[0] = self.balance_draft().enemy_percent,
            _ => {}
        }
    }

    /// 選中的特技（Go `ids[b.command]`）。`load_balance_values` 已把索引歸一。
    fn balance_selected_command(&self, u: Option<&BalanceUnit>) -> Option<i64> {
        let ids = self.balance_commands(u.map(|u| &u.unit));
        usize::try_from(self.balance_ui.command).ok().and_then(|i| ids.get(i).copied())
    }

    /// 草稿通過驗證後發布成正式設定；跟原版相同時清成 `None`（Go `g.balance = nil`）。
    fn publish_balance_draft(&mut self) {
        let options = self.balance_draft().clone();
        self.balance = (!options.is_original()).then_some(options);
        self.sync_balance_state();
    }

    /// Go：`player_balance.go:182`，`func (g *Game) applyBalanceEditor()`
    pub(crate) fn apply_balance_editor(&mut self) {
        let (id, u) = self.balance_selected();
        let values = self.balance_ui.values;
        match self.balance_ui.tab {
            0 => {
                let Some(u) = u else {
                    self.balance_ui.message = "目前沒有可編輯的我方角色".into();
                    return;
                };
                let v =
                    battle::BalanceStats { hp: values[0], mp: values[1], ap: values[2], dp: values[3], dx: values[4] };
                let mut copy = clone_native_shop_unit(&u.unit);
                if let Err(err) = copy.set_balance_stats(v) {
                    self.balance_ui.message = err.message().into();
                    return;
                }
                if let Some(roster) = self.party_roster.get(&id) {
                    let mut roster = roster.clone();
                    if let Err(err) = roster.set_balance_stats(v) {
                        self.balance_ui.message = err.message().into();
                        return;
                    }
                    self.party_roster.insert(id, roster);
                }
                if let (Some(index), Some(st)) = (u.index, self.st.as_mut()) {
                    st.units[index] = copy;
                }
            }
            1 => {
                let all = self.balance_ui.all;
                if !all && id < 0 {
                    return;
                }
                let draft = self.balance_draft();
                if all {
                    draft.growth = balance_values_rate(values);
                } else {
                    draft.characters.insert(id, balance_values_rate(values));
                }
            }
            2 => {
                let Some(cmd) = self.balance_selected_command(u.as_ref()) else { return };
                if !battle::native_command_has_hit_roll(cmd) {
                    self.balance_ui.message = "原本無命中骰，保留原傷害規則".into();
                    return;
                }
                self.balance_draft().skill_hit.entry(id).or_default().insert(cmd, values[0]);
            }
            3 => self.balance_draft().enemy_percent = values[0],
            _ => {}
        }
        if let Err(err) = self.balance_draft().validate() {
            self.balance_ui.message = err.message().into();
            return;
        }
        self.publish_balance_draft();
        self.balance_ui.message = "已套用；請儲存遊戲以保留這份進度的設定".into();
    }

    /// Go：`player_balance.go:252`，`func (g *Game) syncBalanceState()`
    pub(crate) fn sync_balance_state(&mut self) {
        let balance = self.balance.clone();
        if let Some(st) = self.st.as_mut() {
            st.balance = balance;
            st.apply_enemy_strength();
        }
    }
}

impl Game {
    /// Go：`player_balance.go:259`，`func (g *Game) balanceFieldLimit() (int, int)`
    pub(crate) fn balance_field_limit(&self) -> (i64, i64) {
        match self.balance_ui.tab {
            0 if self.balance_ui.field == 0 => (1, 32767),
            0 => (0, 32767),
            1 => (0, 500),
            2 => (0, 100),
            _ => (10, 500),
        }
    }

    /// Go：`player_balance.go:276`，`func (g *Game) setBalanceNumber(value int)`
    pub(crate) fn set_balance_number(&mut self, value: i64) {
        let field = self.balance_ui.field;
        if field < 0 {
            return;
        }
        let (lo, hi) = self.balance_field_limit();
        self.balance_ui.values[field as usize] = value.clamp(lo, hi);
    }

    /// Go：`player_balance.go:291`，`func (g *Game) balancePoint(at image.Point)`
    pub(crate) fn balance_point(&mut self, at: (i64, i64)) {
        if !self.balance_ui.open {
            return;
        }
        if self.balance_ui.ack < 3 {
            if point_in(at, rect(342, 252, 538, 281)) {
                self.balance_ui.ack += 1;
            }
            if point_in(at, rect(102, 252, 278, 281)) {
                self.balance_ui = BalanceEditor::default();
            }
            return;
        }
        if point_in(at, rect(522, 43, 576, 68)) {
            self.balance_ui = BalanceEditor::default();
            return;
        }
        for i in 0..4 {
            if point_in(at, rect(62 + i * 130, 77, 186 + i * 130, 100)) {
                self.balance_ui.tab = i;
                self.load_balance_values();
                return;
            }
        }
        let tab = self.balance_ui.tab;
        if tab != 3 && point_in(at, rect(62, 108, 94, 132)) {
            self.balance_ui.person -= 1;
            self.balance_ui.command = 0;
            self.load_balance_values();
            return;
        }
        if tab != 3 && point_in(at, rect(400, 108, 432, 132)) {
            self.balance_ui.person += 1;
            self.balance_ui.command = 0;
            self.load_balance_values();
            return;
        }
        if tab == 1 && point_in(at, rect(440, 108, 576, 132)) {
            self.balance_ui.all = !self.balance_ui.all;
            self.load_balance_values();
            return;
        }
        if tab == 2 {
            if point_in(at, rect(62, 143, 94, 167)) {
                self.balance_ui.command -= 1;
                self.load_balance_values();
                return;
            }
            if point_in(at, rect(540, 143, 576, 167)) {
                self.balance_ui.command += 1;
                self.load_balance_values();
                return;
            }
        }
        if tab == 3 && point_in(at, BALANCE_ENEMY_EXP_TOGGLE) {
            let draft = self.balance_draft();
            draft.enemy_action_experience = !draft.enemy_action_experience;
            self.balance_ui.message = "已切換；按「套用」才生效".into();
            return;
        }
        let (rows, start) = if tab >= 2 { (1, 183) } else { (5, 145) };
        for i in 0..rows {
            let y = start + i * 25;
            let value = self.balance_ui.values[i as usize];
            if point_in(at, rect(390, y - 2, 430, y + 20)) {
                self.balance_ui.field = i;
                self.balance_ui.input.clear();
                self.set_balance_number(value - 1);
                return;
            }
            if point_in(at, rect(530, y - 2, 570, y + 20)) {
                self.balance_ui.field = i;
                self.balance_ui.input.clear();
                self.set_balance_number(value + 1);
                return;
            }
            if point_in(at, rect(438, y - 2, 522, y + 20)) {
                self.balance_ui.field = i;
                self.balance_ui.input.clear();
                return;
            }
        }
        if point_in(at, rect(62, 321, 214, 348)) {
            let (id, u) = self.balance_selected();
            match tab {
                0 => {
                    self.load_balance_values();
                    return;
                }
                1 => {
                    let all = self.balance_ui.all;
                    let draft = self.balance_draft();
                    if all {
                        draft.growth = battle::original_growth_rates();
                    } else {
                        draft.characters.remove(&id);
                    }
                }
                2 => {
                    if let Some(cmd) = self.balance_selected_command(u.as_ref()) {
                        let draft = self.balance_draft();
                        if let Some(hits) = draft.skill_hit.get_mut(&id) {
                            hits.remove(&cmd);
                            if hits.is_empty() {
                                draft.skill_hit.remove(&id);
                            }
                        }
                    }
                }
                3 => {
                    let draft = self.balance_draft();
                    draft.enemy_percent = 100;
                    draft.enemy_action_experience = false;
                }
                _ => {}
            }
            // 恢復也是一次明確的套用，刪掉覆寫就回到繼承值。
            self.publish_balance_draft();
            self.load_balance_values();
            self.balance_ui.message = "已恢復原版或全體預設；請儲存遊戲".into();
            return;
        }
        if point_in(at, rect(434, 321, 576, 348)) {
            self.apply_balance_editor();
        }
    }

    /// 面板開著就吃掉這一次 Update，遊戲時鐘不走。
    ///
    /// Go：`player_balance.go:412`，`func (p *modernHDPresentation) updateBalanceEditor() bool`
    pub(crate) fn update_balance_editor(&mut self, now: GameInstant, physical: &TickInput, focused: bool) -> bool {
        if !self.balance_ui.open {
            return false;
        }
        self.player_clock.wall = now;
        self.step_balance_editor(physical, focused);
        self.record_input_audit_state();
        true
    }

    fn step_balance_editor(&mut self, physical: &TickInput, focused: bool) {
        if physical.is_just_pressed(Key::Escape) {
            self.balance_ui = BalanceEditor::default();
            return;
        }
        let (left, top) = (self.player_viewport_left, self.player_viewport_top);
        if focused && physical.mouse_left_just_pressed {
            self.balance_point((physical.cursor.0 - left, physical.cursor.1 - top));
        }
        for &(x, y) in &physical.just_pressed_touches {
            self.balance_point((x - left, y - top));
        }
        let b = &self.balance_ui;
        if !(b.open && b.ack == 3 && b.field >= 0) {
            return;
        }
        for &r in &physical.input_chars {
            if r.is_ascii_digit() && self.balance_ui.input.len() < 5 {
                self.balance_ui.input.push(r);
                let v = self.balance_ui.input.parse().unwrap_or(0);
                self.set_balance_number(v);
            }
        }
        if physical.is_just_pressed(Key::Backspace) {
            self.balance_ui.input.pop();
            let v = self.balance_ui.input.parse().unwrap_or(0);
            self.set_balance_number(v);
        }
        let step = if physical.is_pressed(Key::Shift) { 10 } else { 1 };
        let value = self.balance_ui.values[self.balance_ui.field as usize];
        if physical.is_just_pressed(Key::ArrowUp) {
            self.set_balance_number(value + step);
        }
        let value = self.balance_ui.values[self.balance_ui.field as usize];
        if physical.is_just_pressed(Key::ArrowDown) {
            self.set_balance_number(value - step);
        }
    }

    /// 疊層內容沒變時沿用上次的圖（`player_runner.rs` 以這個鍵判斷）。
    pub(crate) fn balance_editor_render_key(&self) -> String {
        let b = &self.balance_ui;
        format!(
            "balance {} {} {} {} {} {} {:?} {:?} {} {:?}",
            b.ack, b.tab, b.person, b.command, b.field, b.all, b.values, b.draft, b.message, self.balance
        )
    }

    /// 在 1920×1200 疊層上畫編輯器（Go `drawBalanceEditor` 畫進 `balanceSurface` 的內容）；縮成內容區疊上去在外殼。
    ///
    /// Go：`player_balance.go:462`，`func (p *modernHDPresentation) drawBalanceEditor(screen ebiten.FinalScreen, geometry ebiten.GeoM)`
    pub(crate) fn draw_balance_editor_surface(&mut self, s: &mut Picture) {
        if !self.balance_ui.open {
            return;
        }
        s.fill(ColorRgba { r: 0, g: 0, b: 0, a: 180 });
        let f = self.font.as_ref().map(|f| f.hd_fonts.get(&self.locale_id).cloned().unwrap_or_else(|| f.clone()));
        let (id, u) = self.balance_selected();
        let b = self.balance_ui.clone();
        let mut p = PanelPainter { s, f, record: None, draw_text: true };
        let rgba = |r, g, b| ColorRgba { r, g, b, a: 255 };
        let panel = rect(44, 34, 596, 384);
        for (inset, chrome) in [
            rgba(13, 18, 29),
            rgba(115, 142, 153),
            rgba(247, 228, 176),
            rgba(183, 141, 70),
            rgba(69, 49, 25),
            rgba(122, 151, 168),
        ]
        .into_iter()
        .enumerate()
        {
            p.rect(inset_rect(panel, inset as i64), chrome);
        }
        p.rect(inset_rect(panel, 6), rgba(42, 70, 128));
        let heading_bottom = if b.ack < 3 { 97 } else { 72 };
        p.rect(rect(56, 43, 584, heading_bottom), rgba(50, 82, 151));
        p.rect(rect(62, heading_bottom, 578, heading_bottom + 1), rgba(169, 190, 202));
        p.rect(rect(62, heading_bottom + 1, 578, heading_bottom + 2), rgba(23, 43, 82));
        let ink = rgba(245, 237, 216);
        if b.ack < 3 {
            p.label("修改前，請先想一想", 78, 82, 57, ink);
            p.label("調整能力與成長會改變原版平衡，", 78, 126, 42, ink);
            p.label("也可能降低挑戰與探索的樂趣。", 78, 151, 42, ink);
            p.label("建議先另存遊戲。每次開啟都需按三次。", 78, 195, 39, ink);
            p.label("按下「套用」才會修改設定。", 78, 220, 39, ink);
            p.balance_button(rect(102, 252, 278, 281), "返回遊戲", false);
            p.balance_button(rect(342, 252, 538, 281), &format!("我了解，繼續（{}／3）", b.ack), true);
            return;
        }
        p.label("能力與成長", 63, 63, 51, ink);
        p.balance_button(rect(522, 43, 576, 68), "關閉", false);
        for (i, name) in ["當前能力", "升級成長", "特技命中", "敵人強度"].into_iter().enumerate() {
            let i = i as i64;
            p.balance_button(rect(62 + i * 130, 77, 186 + i * 130, 100), name, b.tab == i);
        }
        let mut name = String::from("目前沒有我方角色");
        if let Some(u) = &u {
            name = u.unit.name.clone();
            if name.is_empty()
                && let Some(roster) = self.party_roster.get(&id)
            {
                name = roster.name.clone();
            }
            if name.is_empty() {
                name = b.names.get(&id).cloned().unwrap_or_default();
            }
            if name.is_empty() {
                name = format!("角色 {id}");
            }
        }
        if b.tab == 3 {
            name = "敵方全體".into();
        } else if b.tab == 1 && b.all {
            name = "我方全體預設".into();
        }
        p.balance_button(rect(62, 108, 94, 132), "‹", false);
        p.label(&name, 108, 125, 42, ink);
        p.balance_button(rect(400, 108, 432, 132), "›", false);
        if b.tab == 1 {
            p.balance_button(rect(440, 108, 576, 132), if b.all { "全體預設" } else { "逐人覆寫" }, b.all);
        }
        let (rows, start) = if b.tab >= 2 { (1, 183) } else { (5, 145) };
        let mut names: Vec<&str> = if b.tab == 1 {
            vec!["生命成長 %", "魔力成長 %", "攻擊成長 %", "防禦成長 %", "敏捷成長 %"]
        } else {
            vec!["生命上限", "魔力上限", "基礎攻擊", "基礎防禦", "敏捷"]
        };
        let mut can_edit = true;
        if b.tab == 2 {
            let ids = self.balance_commands(u.as_ref().map(|u| &u.unit));
            let cmd = usize::try_from(b.command).ok().and_then(|i| ids.get(i).copied()).unwrap_or(-1);
            let mut caption = String::from("目前沒有已學會特技");
            if cmd >= 0 {
                caption = self.native_command_labels.get(&cmd).cloned().unwrap_or_default();
                if caption.is_empty() {
                    caption = format!("特技 {cmd}");
                }
            }
            p.balance_button(rect(62, 143, 94, 167), "‹", false);
            p.label(&caption, 108, 160, 42, ink);
            p.balance_button(rect(540, 143, 576, 167), "›", false);
            can_edit = battle::native_command_has_hit_roll(cmd);
            names = vec!["命中率 %"];
            if !can_edit {
                p.label("原本無命中骰，保留原傷害規則", 78, 222, 39, ink);
            }
        }
        if b.tab == 3 {
            names = vec!["敵人整體強度 %"];
            p.label("生命、魔力、攻擊、防禦與敏捷", 78, 160, 39, ink);
            let on = b.draft.as_ref().is_some_and(|draft| draft.enemy_action_experience);
            p.label("敵方施法與道具得經驗", 78, 244, 39, ink);
            p.balance_button(BALANCE_ENEMY_EXP_TOGGLE, if on { "開" } else { "關（原版）" }, on);
        }
        if can_edit {
            for i in 0..rows {
                let y = start + i * 25;
                p.label(names[i as usize], 78, y + 14, 39, ink);
                p.balance_button(rect(390, y - 2, 430, y + 20), "−", false);
                p.balance_button(rect(438, y - 2, 522, y + 20), &b.values[i as usize].to_string(), b.field == i);
                p.balance_button(rect(530, y - 2, 570, y + 20), "＋", false);
            }
        }
        let note = match b.tab {
            1 => "只影響之後升級；100% 使用原版成長。",
            2 => "保留目標限制、免疫與原傷害規則。",
            3 => "100% 使用原版強度；保留已受傷比例。",
            _ => "保留裝備加成；不會自動補滿生命與魔力。",
        };
        p.label(note, 63, 285, 36, ink);
        p.label("點數值輸入；上下鍵微調，Shift 每次調整 10。", 63, 306, 33, ink);
        p.balance_button(rect(62, 321, 214, 348), if b.tab == 0 { "撤銷本次修改" } else { "恢復原版／預設" }, false);
        p.balance_button(rect(434, 321, 576, 348), "套用", true);
        p.label(&b.message, 63, 369, 30, ink);
    }
}

/// `image.Rectangle.Inset(n)`（各邊內縮 n；這裡的面板夠大，不會縮到空）。
fn inset_rect(r: Rectangle, n: i64) -> Rectangle {
    rect(r.min.x + n, r.min.y + n, r.max.x - n, r.max.y - n)
}

impl PanelPainter<'_> {
    /// Go `drawBalanceEditor` 的 `button` 閉包：工具列小鈕再加一圈內側高光與陰影。
    fn balance_button(&mut self, r: Rectangle, label: &str, active: bool) {
        self.compact_toolbar_button(r, label, active);
        let (light, shade) = if active {
            (ColorRgba { r: 249, g: 230, b: 176, a: 255 }, ColorRgba { r: 78, g: 52, b: 23, a: 255 })
        } else {
            (ColorRgba { r: 156, g: 182, b: 198, a: 255 }, ColorRgba { r: 13, g: 25, b: 43, a: 255 })
        };
        self.rect(rect(r.min.x + 1, r.min.y + 1, r.max.x - 1, r.min.y + 2), light);
        self.rect(rect(r.min.x + 1, r.min.y + 1, r.min.x + 2, r.max.y - 1), light);
        self.rect(rect(r.min.x + 1, r.max.y - 2, r.max.x - 1, r.max.y - 1), shade);
        self.rect(rect(r.max.x - 2, r.min.y + 1, r.max.x - 1, r.max.y - 1), shade);
    }

    /// Go：`player_toolbar.go:318`，`func (p *modernHDPresentation) drawCompactToolbarButton(surface *ebiten.Image, rect image.Rectangle, label string, selected bool)`
    pub(crate) fn compact_toolbar_button(&mut self, r: Rectangle, label: &str, selected: bool) {
        let (fill, border) = if selected {
            (ColorRgba { r: 67, g: 57, b: 38, a: 255 }, ColorRgba { r: 220, g: 185, b: 112, a: 255 })
        } else {
            (ColorRgba { r: 30, g: 41, b: 58, a: 255 }, ColorRgba { r: 88, g: 104, b: 126, a: 255 })
        };
        let (x, y, w, h) = (r.min.x * 3, r.min.y * 3, (r.max.x - r.min.x) * 3, (r.max.y - r.min.y) * 3);
        self.fill_px(x, y, w, h, border);
        self.fill_px(x + 3, y + 3, w - 6, h - 6, fill);
        let Some((face, caption, at)) = self.toolbar_label_layout(label, r) else { return };
        if self.draw_text {
            let mut op = DrawImageOptions::default();
            op.geo_m.translate(at.0 as f64, at.1 as f64);
            op.color_scale.scale_with_color(ColorRgba { r: 242, g: 240, b: 226, a: 255 });
            let measure = self.f.as_ref().and_then(|f| f.measure.0.clone()).expect("face 成功時已注入 TextMeasure");
            measure.draw_text(&face, self.s, &caption, &op);
        }
    }

    /// 字級從 36 縮到 24 直到放得進按鈕內框，仍太寬就從尾端換成「…」，再置中。
    ///
    /// Go：`player_toolbar.go:286`，`func playerToolbarLabelLayout(f *Font, label string, rect image.Rectangle) (font.Face, string, image.Point)`
    fn toolbar_label_layout(&mut self, label: &str, r: Rectangle) -> Option<(Arc<FontFace>, String, (i64, i64))> {
        let bx = rect(r.min.x * 3 + 12, r.min.y * 3 + 6, r.max.x * 3 - 12, r.max.y * 3 - 6);
        let (bw, bh) = (bx.max.x - bx.min.x, bx.max.y - bx.min.y);
        let mut chosen = None;
        for size in (24..=36).rev() {
            let Some((face, measure)) = self.face(size) else { continue };
            let ink = measure.bound_string(&face, label);
            chosen = Some((face, measure));
            if ink.max.x - ink.min.x <= bw && ink.max.y - ink.min.y <= bh {
                break;
            }
        }
        let (face, measure) = chosen?;
        let mut label = label.to_string();
        while {
            let ink = measure.bound_string(&face, &label);
            ink.max.x - ink.min.x > bw
        } {
            let mut runes: Vec<char> = label.chars().collect();
            if runes.len() <= 1 {
                label.clear();
                break;
            }
            if runes.last() == Some(&'…') {
                runes.pop();
            }
            runes.pop();
            label = runes.into_iter().collect::<String>() + "…";
        }
        let ink = measure.bound_string(&face, &label);
        let (iw, ih) = (ink.max.x - ink.min.x, ink.max.y - ink.min.y);
        Some((face, label, (bx.min.x + (bw - iw) / 2 - ink.min.x, bx.min.y + (bh - ih) / 2 - ink.min.y)))
    }
}

#[cfg(test)]
#[path = "player_balance/player_balance_test.rs"]
mod player_balance_test;

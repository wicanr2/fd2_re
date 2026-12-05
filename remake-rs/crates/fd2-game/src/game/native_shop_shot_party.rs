//! Go 來源：`remake/cmd/fd2/native_shop_shot_party.go`（81 行）。
//!
//! 截圖專用：把指定的 LOADCH 隊伍契約變成商店與城鎮介面使用的持續名冊。測試在
//! `native_shop_shot_party/native_shop_shot_party_test.rs`。

use super::*;

#[cfg(test)]
mod native_shop_shot_party_test;

impl Game {
    /// materializeShotPartyFromBinding is a screenshot-only bridge from an
    /// chosen compiled LOADCH party contract to the same typed persistent roster
    /// consumed by production town/shop UI. It deliberately requires the binding
    /// to provide both PartyScenario and PartyOrder; source row order is not a
    /// substitute for the binding's recorded JOIN order. This hook does not
    /// independently re-prove the binding's JOIN source addresses.
    ///
    /// Go：`native_shop_shot_party.go:19`，`func (g *Game) materializeShotPartyFromBinding(path string) error`
    pub(crate) fn materialize_shot_party_from_binding(&mut self, path: &str) -> Result<()> {
        if self.shot_path.is_empty() || path.is_empty() {
            return Err(game_err!("shot party binding requires screenshot mode and a path"));
        }
        let (beats, issues) = campaign::compile_handler_binding(&asset_path(path))?;
        if !issues.is_empty() {
            return Err(game_err!("shot party binding has {} compile issues", issues.len()));
        }
        let mut source: Option<&campaign::LoadCHState> = None;
        for beat in &beats {
            let Some(load_ch) = beat.load_ch.as_ref() else {
                continue;
            };
            if load_ch.party_scenario.is_empty() || load_ch.party_order.is_empty() {
                continue;
            }
            if source.is_some() {
                return Err(game_err!("shot party binding has multiple party LOADCH states"));
            }
            source = Some(load_ch);
        }
        let Some(source) = source else {
            return Err(game_err!("shot party binding has no complete party LOADCH state"));
        };
        let mut scenario = battle::load_scenario(&asset_path(&source.party_scenario))?;
        reorder_scenario_party(Some(&mut scenario), &source.party_order)?;
        let units = scenario.party_units(&[]);
        if units.len() != source.party_order.len() {
            return Err(game_err!(
                "shot party materialized {} units for {} JOIN entries",
                units.len(),
                source.party_order.len()
            ));
        }
        let mut state = battle::State::default();
        state.units = units;
        self.initialize_equipment_bases(Some(&mut state));

        let mut members = BTreeMap::new();
        let mut roster = BTreeMap::new();
        let order = source.party_order.clone();
        for (i, unit) in state.units.iter().enumerate() {
            let id = order[i];
            if unit.fig != id
                || !unit.has_native_identity
                || unit.native_identity != id
                || !unit.has_map_selector_key
                || unit.inventory_slots.len() != 8
                || unit.native_inventory_flags.len() != 8
                || !unit.has_native_record_byte6
                || !unit.has_native_record_race
                || !unit.has_native_record_class
                || !unit.equipment_base_set
            {
                return Err(game_err!("shot party unit {id} lacks native recipient provenance"));
            }
            if roster.contains_key(&id) {
                return Err(game_err!("shot party duplicate JOIN identity {id}"));
            }
            members.insert(id, true);
            roster.insert(id, unit.clone());
        }
        self.party_members = members;
        self.party_join_order = order;
        self.party_roster = roster;
        Ok(())
    }
}

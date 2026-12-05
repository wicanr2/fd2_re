//! Go 來源：`remake/cmd/fd2/modern_hd_facility_roster.go`（225 行）。
//!
//! #330 第二片：商店與教會名冊列的 Q 版人物（HD 地圖人物 144×144）替換。只依美術層（`modernStoryPortraits` 的
//! `mapSpritesHD`），不依 HD 文字層；隨 F2，不隨 F11。
//!
//! 流程：原生畫格照常畫好後，`drawModernHDFacilityRosterUnderlay` 把每個 24×24 人物格換成「面板底圖」（原生人物被蓋掉），
//! 並記下 `facilityRosterHD`；`DrawFinalScreen` 再依同一份計畫在原版畫格之上貼 HD 人物（Go
//! `drawModernHDFacilityRoster`，Rust 是 `append_facility_roster_layers`，圖層頻帶 `AboveGame`）。

use super::*;

/// Go：`modern_hd_facility_roster.go:16`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernFacilityRosterSource {
    pub(crate) panel: fdother::LMI1Entry,
    pub(crate) ids: Vec<i64>,
    pub(crate) selected: i64,
    pub(crate) start: i64,
    pub(crate) cycle: i64,
    pub(crate) cols: i64,
    pub(crate) owner: String,
    pub(crate) mode: String,
}

/// Go：`modern_hd_facility_roster.go:23`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernFacilityRosterUnit {
    pub(crate) group: i64,
    pub(crate) frame: i64,
    /// Native 320x200 coordinates.
    pub(crate) origin: Point,
}

/// Go：`modern_hd_facility_roster.go:28`
///
/// 簽名改寫：Go 的 `theme *modernStoryPortraitSet` 用來在呈現時確認主題沒有換掉（比指標）。Rust 的 `modernStoryPortraits`
/// 以值存放，改記計畫實際取用的 HD 人物圖 `pictures`（與 `units` 同序），呈現時比 `Arc` 位址：主題換掉或圖被換掉就不貼。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernFacilityRoster {
    pub(crate) pictures: Vec<Arc<Picture>>,
    pub(crate) source: ModernFacilityRosterSource,
    pub(crate) groups: Vec<i64>,
    pub(crate) units: Vec<ModernFacilityRosterUnit>,
    /// 320×200 的 RGBA：每個人物格的面板底圖，其餘透明。
    pub(crate) underlay: Picture,
}

/// Go `modernFacilityRosterSource`、`prepareNativeFacilityRoster` 用的面板雜湊（FDOTHER 共用 310×86 面板的索引色像素）。
const FACILITY_ROSTER_PANEL_SHA256: &str = "c009ad5ed72466295e3c60d4cb5117c3331444bcbe23d5d1befd2f413b15ac00";

impl Game {
    /// Go：`modern_hd_facility_roster.go:36`，`func (g *Game) modernFacilityRosterSource() (s modernFacilityRosterSource, ok bool)`
    ///
    /// 簽名改寫：失敗回 `None`（Go 回傳 `ok=false`，部分填寫的 `s` 沒有人讀）。
    pub(crate) fn modern_facility_roster_source(&self) -> Option<ModernFacilityRosterSource> {
        let node = self.camp.as_ref()?.node()?;
        let class_ui = self.native_class_ui.as_ref()?;
        if class_ui.units.is_none()
            || self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
            || self.help_visible
            || self.transient_ui
            || self.native_player_status.is_some()
            || self.native_full_dac_black
            || self.native_full_dac_white
        {
            return None;
        }
        let mut s = ModernFacilityRosterSource {
            owner: node.r#type.clone(),
            cols: 2,
            panel: class_ui.panel.clone(),
            ..Default::default()
        };
        let ids: &[i64] = match s.owner.as_str() {
            "shop" => {
                let (assets, _, _, valid) = self.native_shop_state();
                let assets = assets.filter(|_| valid)?;
                let resource = match self.native_shop_variant {
                    1 => 12,
                    3 => 29,
                    5 => 63,
                    _ => 0,
                };
                if node.native_hub_variant != self.native_shop_variant || assets.resource_id != resource {
                    return None;
                }
                s.panel = assets.panel.clone();
                s.mode = self.native_shop_mode.clone();
                match s.mode.as_str() {
                    "recipient_consumable" | "recipient_equipment" => {
                        (s.selected, s.start, s.cycle) = (
                            self.shop_recipient_sel,
                            self.native_shop_recipient_start,
                            self.native_shop_recipient_cycle,
                        );
                        if s.mode == "recipient_equipment" {
                            s.cols = 1;
                        }
                        &self.shop_recipients
                    }
                    "sell_roster" => {
                        (s.selected, s.start, s.cycle) = (
                            self.shop_sell_unit_sel,
                            self.native_shop_sell_roster_top,
                            self.native_shop_sell_roster_cycle,
                        );
                        &self.party_join_order
                    }
                    "equip_roster" => {
                        (s.selected, s.start) = (self.native_shop_equip_unit_sel, self.native_shop_equip_roster_top);
                        &self.party_join_order
                    }
                    "transfer_source" | "transfer_dest" => {
                        (s.selected, s.start) = (self.native_shop_transfer_sel, self.native_shop_transfer_top);
                        &self.native_shop_transfer_ids
                    }
                    _ => return None,
                }
            }
            "church" => {
                s.mode = self.church_mode.clone();
                s.selected = self.church_sel;
                match s.mode.as_str() {
                    "class" | "revive" => {
                        (s.cols, s.start) = (1, self.church_vertical_start);
                    }
                    "status_roster" | "transfer_source" | "transfer_dest" => s.start = self.church_roster_start,
                    _ => return None,
                }
                &self.church_ids
            }
            _ => return None,
        };
        let count = ids.len() as i64;
        let (start, visible) = if s.cols == 1 {
            campaign::native_three_row_window(count, s.selected, s.start)
        } else {
            campaign::native_two_column_window(count, s.selected, s.start)
        };
        if visible == 0 || start != s.start || !(0..=2).contains(&s.cycle) {
            return None;
        }
        s.ids = ids[start as usize..(start + visible) as usize].to_vec();
        Some(s)
    }

    /// Rebuild each complete native sprite rectangle from the proven opaque panel
    /// and the same actual raw sprite. A covered rectangle rejects the whole plan.
    ///
    /// Go：`modern_hd_facility_roster.go:94`，`func (g *Game) prepareModernHDFacilityRoster(frame []byte) *modernFacilityRoster`
    pub(crate) fn prepare_modern_hd_facility_roster(&self, frame: &[u8]) -> Option<ModernFacilityRoster> {
        let set = self.modern_story_portraits.as_ref()?;
        let mut plan = self.prepare_native_facility_roster(frame)?;
        for unit in &plan.units {
            let picture = set
                .map_sprites_hd
                .get(&unit.group)
                .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                .and_then(|frame| frame.as_ref())
                .filter(|picture| (picture.width, picture.height) == (144, 144))?;
            plan.pictures.push(picture.clone());
        }
        Some(plan)
    }

    /// Animation jobs freeze the proven raw keys even when original art is active.
    /// The complete current HD group is checked separately at presentation time.
    ///
    /// Go：`modern_hd_facility_roster.go:114`，`func (g *Game) prepareNativeFacilityRoster(frame []byte) *modernFacilityRoster`
    pub(crate) fn prepare_native_facility_roster(&self, frame: &[u8]) -> Option<ModernFacilityRoster> {
        if frame.len() != 64000 {
            return None;
        }
        let s = self.modern_facility_roster_source()?;
        if s.panel.width != 310 || s.panel.height != 86 || s.panel.pixels.len() != 310 * 86 {
            return None;
        }
        if sha256_hex(&s.panel.pixels) != FACILITY_ROSTER_PANEL_SHA256 {
            return None;
        }
        let class_ui = self.native_class_ui.as_ref()?;
        let (palette, ok) = preparation_cursor_palette(&class_ui.palette);
        if !ok {
            return None;
        }
        let units = class_ui.units.as_ref()?;
        let mut plan = ModernFacilityRoster { underlay: Picture::new_image(320, 200), ..Default::default() };
        for (row, id) in s.ids.iter().enumerate() {
            let unit = self.party_roster.get(id)?;
            if !unit.has_native_identity || !unit.has_map_selector_key {
                return None;
            }
            let group = unit.map_selector_key;
            let sprite = units.sprite_for(group, 0, s.cycle).ok()?;
            if sprite.pixels.len() != 576 || sprite.mask.len() != 576 || sprite.remap_mask.len() != 576 {
                return None;
            }
            let row = row as i64;
            let origin = Point { x: 14 + 132 * (row % s.cols), y: 117 + 26 * (row / s.cols) };
            let mut base = vec![0u8; 576];
            for y in 0..24 {
                let at = ((origin.y + y - 112) * 310 + origin.x - 5) as usize;
                base[y as usize * 24..(y as usize + 1) * 24].copy_from_slice(s.panel.pixels.get(at..at + 24)?);
            }
            let mut expected = base.clone();
            sprite.blit_at(&mut expected, 24, 0, 0).ok()?;
            for y in 0..24 {
                let at = ((origin.y + y) * 320 + origin.x) as usize;
                if expected[y as usize * 24..(y as usize + 1) * 24] != frame[at..at + 24] {
                    return None;
                }
            }
            plan.groups.push(group);
            if !fdicon::native_source_group_has_pixels(group) {
                continue;
            }
            for y in 0..24 {
                for x in 0..24 {
                    plan.underlay.set(origin.x + x, origin.y + y, palette[usize::from(base[(y * 24 + x) as usize])]);
                }
            }
            plan.units.push(ModernFacilityRosterUnit { group, frame: s.cycle, origin });
        }
        if plan.units.is_empty() {
            return None;
        }
        plan.source = s;
        Some(plan)
    }

    /// Go：`modern_hd_facility_roster.go:175`，`func (g *Game) drawModernHDFacilityRosterUnderlay(screen *ebiten.Image, frame []byte)`
    pub(crate) fn draw_modern_hd_facility_roster_underlay(&mut self, screen: &mut Picture, frame: &[u8]) {
        self.facility_roster_hd = None;
        let Some(plan) = self.prepare_modern_hd_facility_roster(frame) else {
            return;
        };
        let mut options = DrawImageOptions::default();
        options.geo_m.scale(2.0, 2.0);
        screen.draw_image(&plan.underlay, &options);
        self.facility_roster_hd = Some(plan);
    }

    /// Go：`modern_hd_facility_roster.go:189`，`func (p *modernHDPresentation) drawModernHDFacilityRoster(screen ebiten.FinalScreen, geometry ebiten.GeoM, brightness float64)`
    ///
    /// 簽名改寫：產生 `AboveGame` 圖層（取代直接畫到最終畫面）。每個人物是 144×144 的 HD 圖貼到 48×48 的邏輯矩形：
    /// Go `Scale(1/3)`＋`Translate(origin*2)`，亮度 `ColorScale`（`brightness` 夾在 0..1）。
    /// `plan.theme != g.modernStoryPortraits`（主題換掉）改成逐張比 `Arc` 位址，見 [`ModernFacilityRoster`]。
    pub(crate) fn append_facility_roster_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let (Some(plan), Some(set)) = (self.facility_roster_hd.as_ref(), self.modern_story_portraits.as_ref()) else {
            return;
        };
        let current = plan.units.len() == plan.pictures.len()
            && plan.units.iter().zip(&plan.pictures).all(|(unit, picture)| {
                set.map_sprites_hd
                    .get(&unit.group)
                    .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                    .and_then(|frame| frame.as_ref())
                    .is_some_and(|now| Arc::ptr_eq(now, picture))
            });
        if !current {
            return;
        }
        let Some(s) = self.modern_facility_roster_source() else {
            return;
        };
        if s.owner != plan.source.owner
            || s.mode != plan.source.mode
            || s.start != plan.source.start
            || s.selected != plan.source.selected
            || s.cycle != plan.source.cycle
            || s.ids.len() != plan.source.ids.len()
        {
            return;
        }
        for (row, id) in s.ids.iter().enumerate() {
            let Some(unit) = self.party_roster.get(id) else {
                return;
            };
            if Some(id) != plan.source.ids.get(row)
                || !unit.has_map_selector_key
                || Some(&unit.map_selector_key) != plan.groups.get(row)
            {
                return;
            }
        }
        let brightness = brightness.clamp(0.0, 1.0);
        for (unit, picture) in plan.units.iter().zip(&plan.pictures) {
            let (x, y) = (unit.origin.x * 2, unit.origin.y * 2);
            layers.push(WindowLayer {
                image: picture.clone(),
                source: None,
                rect: rect(x, y, x + 48, y + 48),
                band: WindowLayerBand::BelowPortrait,
                brightness,
            });
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_roster_test.rs"]
mod tests;

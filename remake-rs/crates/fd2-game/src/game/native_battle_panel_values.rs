//! Go 來源：`remake/cmd/fd2/native_battle_panel_values.go`（54 行）。
//!
//! Go 檔的函式已移植。

use super::*;

/// Go：`native_battle_panel_values.go:10`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct NativeBattlePanelValueKey {
    pub(crate) level: i64,
    pub(crate) hp: i64,
    pub(crate) max_hp: i64,
    pub(crate) mp: i64,
    pub(crate) max_mp: i64,
}

impl Game {
    /// drawNativeBattlePanelValues 將既有 0x18C6D indexed 核心接到普通全螢幕攻擊。caller 仍只提供 E1 可見值與已選
    /// panel 原點；它不冒充 raw +6／+8 的完整轉接器。
    ///
    /// Go：`native_battle_panel_values.go:16`，`func (g *Game) drawNativeBattlePanelValues( screen *ebiten.Image, x, y float64, values battle.NativeBattlePanelValues, ) bool`
    pub(crate) fn draw_native_battle_panel_values(
        &mut self,
        screen: &mut Picture,
        x: f64,
        y: f64,
        values: battle::NativeBattlePanelValues,
    ) -> bool {
        if self.native_battle_panel.is_none() || self.native_ui_palette.len() != 256 {
            return false;
        }
        let key = NativeBattlePanelValueKey {
            level: values.level,
            hp: values.hp,
            max_hp: values.max_hp,
            mp: values.mp,
            max_mp: values.max_mp,
        };
        let panel = match self.native_battle_values.get(&key).cloned().flatten() {
            Some(panel) => panel,
            None => {
                let mut indexed = vec![0u8; 320 * 200];
                let assets = self.native_battle_panel.as_ref().unwrap();
                if battle::render_native_battle_panel_values_at(assets, &mut indexed, 0, 0, values).is_err() {
                    return false;
                }
                let mut pixels = Vec::with_capacity(149 * 42);
                for row in 0..42 {
                    pixels.extend_from_slice(&indexed[row * 320..row * 320 + 149]);
                }
                let frame = indexed_frame(149, 42, &pixels, self.native_ui_palette.clone());
                let panel = Arc::new(Picture::from_indexed(&frame));
                self.native_battle_values.insert(key, Some(panel.clone()));
                panel
            }
        };
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        op.geo_m.translate(x, y);
        screen.draw_image(&panel, &op);
        true
    }
}

//! Go 來源：`remake/cmd/fd2/battle_scene_layers.go`（36 行）。
//!
//! Go 檔的函式已移植。

use super::*;

/// battleSceneLayer 是全螢幕戰鬥演出的三個圖層。
///
/// Go：`battle_scene_layers.go:4`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct BattleSceneLayer(pub(crate) i64);

/// 守方 figure（待機幀循環）
///
/// Go 原式：`iota`
pub(crate) const BATTLE_LAYER_DEFENDER_FIGURE: BattleSceneLayer = BattleSceneLayer(0);

/// 我方腳下的 TAI 台座
///
/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const BATTLE_LAYER_OWN_PEDESTAL: BattleSceneLayer = BattleSceneLayer(1);

/// 攻方 figure（攻擊幀序）
///
/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const BATTLE_LAYER_ATTACKER_FIGURE: BattleSceneLayer = BattleSceneLayer(2);

/// 三個圖層的繪製順序。台座跟隨的是**我方**，不是當回合的攻方或守方（doc35 §3.2.5）：我方是背影在右並踩台座，
/// 敵方是正面在左且沒有台座，所以台座必須緊接在我方 figure 之前。
///
/// Go：`battle_scene_layers.go:27`，`func battleSceneLayerOrder(atkOwn bool) [3]battleSceneLayer`
pub(crate) fn battle_scene_layer_order(atk_own: bool) -> [BattleSceneLayer; 3] {
    if atk_own {
        [BATTLE_LAYER_DEFENDER_FIGURE, BATTLE_LAYER_OWN_PEDESTAL, BATTLE_LAYER_ATTACKER_FIGURE]
    } else {
        [BATTLE_LAYER_ATTACKER_FIGURE, BATTLE_LAYER_OWN_PEDESTAL, BATTLE_LAYER_DEFENDER_FIGURE]
    }
}

#[cfg(test)]
#[path = "battle_scene_layers/battle_scene_layers_test.rs"]
mod battle_scene_layers_test;

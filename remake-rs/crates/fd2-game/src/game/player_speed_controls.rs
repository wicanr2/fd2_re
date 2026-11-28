//! Go 來源：`remake/cmd/fd2/player_speed_controls.go`（109 行）。
//!
//! 工具列速度鈕展開的選單：遊戲速度 1～4 倍，戰鬥動畫「跟隨」或 1～4 倍。Go 的選單狀態在
//! `modernHDPresentation`，Rust 放在 `Game::speed_menu_open`；速度鈕位置依 Rust 工具列（`player_toolbar.rs`）。

use super::*;

/// Go：`player_speed_controls.go:13`
pub(crate) const PLAYER_SPEED_MENU: Rectangle = rect(300, 26, 634, 166);

/// Go：`player_speed_controls.go:14`
pub(crate) const PLAYER_GENERAL_SPEED_CHOICES: [Rectangle; 4] =
    [rect(376, 54, 434, 74), rect(438, 54, 496, 74), rect(500, 54, 558, 74), rect(562, 54, 622, 74)];

/// Go：`player_speed_controls.go:17`
pub(crate) const PLAYER_BATTLE_SPEED_CHOICES: [Rectangle; 5] = [
    rect(376, 86, 438, 106),
    rect(442, 86, 484, 106),
    rect(488, 86, 530, 106),
    rect(534, 86, 576, 106),
    rect(580, 86, 622, 106),
];

/// Go：`player_speed_controls.go:20`
pub(crate) const PLAYER_SPEED_CLOSE: Rectangle = rect(312, 140, 622, 160);

fn point_in(at: (i64, i64), r: Rectangle) -> bool {
    (r.min.x..r.max.x).contains(&at.0) && (r.min.y..r.max.y).contains(&at.1)
}

impl Game {
    /// 選單開著時處理一次點擊與 Esc；回傳 true 表示這一幀由選單吃掉。點在選單外會收合，點在工具列那一列則交還
    /// 工具列處理（Go 回傳 false）。
    ///
    /// Go：`player_speed_controls.go:22`，`func (p *modernHDPresentation) queueSpeedPoint(point image.Point) bool` 選單開著
    /// 的部分，與 `player_speed_controls.go:62`，`func (p *modernHDPresentation) stepSpeedMenuInput()`。速度鈕本身的切換在
    /// `player_toolbar.rs` 的 `activate_toolbar`。
    pub(crate) fn update_speed_menu(&mut self, input: &TickInput, focused: bool) -> bool {
        if !self.speed_menu_open {
            return false;
        }
        if input.is_just_pressed(Key::Escape) {
            self.speed_menu_open = false;
            return true;
        }
        if !self.player_poster_controls_allowed() {
            return false;
        }
        let left = self.player_viewport_left;
        let point = if focused && input.mouse_left_just_pressed {
            Some((input.cursor.0 - left, input.cursor.1))
        } else {
            input.just_pressed_touches.first().map(|&(x, y)| (x - left, y))
        };
        let Some(point) = point else { return false };
        if !point_in(point, PLAYER_SPEED_MENU) {
            self.speed_menu_open = false;
            return !(0..PLAYER_TOOLBAR_HEIGHT).contains(&point.1);
        }
        if let Some(i) = PLAYER_GENERAL_SPEED_CHOICES.iter().position(|&r| point_in(point, r)) {
            self.choose_general_speed(i as i64 + 1);
        } else if let Some(i) = PLAYER_BATTLE_SPEED_CHOICES.iter().position(|&r| point_in(point, r)) {
            self.set_player_battle_speed(i as i64);
        } else if point_in(point, PLAYER_SPEED_CLOSE) {
            self.speed_menu_open = false;
        }
        true
    }

    /// 選單畫在工具列疊層上（三倍座標）。
    ///
    /// Go：`player_speed_controls.go:69`，`func (p *modernHDPresentation) drawSpeedMenu(screen ebiten.FinalScreen, geometry ebiten.GeoM)`
    pub(crate) fn draw_speed_menu(&self, surface: &mut Picture) {
        if !self.speed_menu_open {
            return;
        }
        let f = self.font.as_ref().map(|f| f.hd_fonts.get(&self.locale_id).cloned().unwrap_or_else(|| f.clone()));
        let mut p = PanelPainter { s: surface, f, record: None, draw_text: true };
        let r = PLAYER_SPEED_MENU;
        let (w, h) = ((r.max.x - r.min.x) * 3, (r.max.y - r.min.y) * 3);
        p.fill_px(r.min.x * 3, r.min.y * 3, w, h, ColorRgba { r: 194, g: 158, b: 89, a: 255 });
        p.fill_px(r.min.x * 3 + 3, r.min.y * 3 + 3, w - 6, h - 6, ColorRgba { r: 17, g: 30, b: 48, a: 255 });
        let (title, game, battle, follow, note, close) = match self.locale_id.as_str() {
            "en" => ("Speed · F8", "Game", "Battle", "Follow", "Music and sound keep their original rate", "Close"),
            "ja" => ("速度 · F8", "全体", "戦闘", "連動", "音楽と効果音の速度は変わりません", "閉じる"),
            "zh-Hans" => ("速度 · F8", "游戏", "战斗", "跟随", "音乐与音效保持原速", "收起"),
            _ => ("速度 · F8", "遊戲", "戰鬥", "跟隨", "音樂與音效維持原速", "收合"),
        };
        p.compact_toolbar_button(rect(312, 29, 622, 49), title, false);
        p.compact_toolbar_button(rect(312, 54, 370, 74), game, false);
        p.compact_toolbar_button(rect(312, 86, 370, 106), battle, false);
        let general = normalize_player_speed(self.player_speed);
        for (i, choice) in PLAYER_GENERAL_SPEED_CHOICES.into_iter().enumerate() {
            let i = i as i64;
            p.compact_toolbar_button(choice, &format!("{}×", i + 1), general == i + 1);
        }
        let battle_speed = normalize_battle_animation_speed(self.player_battle_speed);
        for (i, choice) in PLAYER_BATTLE_SPEED_CHOICES.into_iter().enumerate() {
            let i = i as i64;
            let label = if i == 0 { follow.to_string() } else { format!("{i}×") };
            p.compact_toolbar_button(choice, &label, battle_speed == i);
        }
        p.compact_toolbar_button(rect(312, 113, 622, 135), note, false);
        p.compact_toolbar_button(PLAYER_SPEED_CLOSE, close, false);
    }
}

#[cfg(test)]
#[path = "player_speed_controls/player_speed_controls_test.rs"]
mod player_speed_controls_test;

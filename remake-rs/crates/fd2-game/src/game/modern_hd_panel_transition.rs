//! Go 來源：`remake/cmd/fd2/modern_hd_panel_transition.go`（209 行）。
//!
//! #331 第一片：單位狀態面板（戰場玩家狀態、教會狀態檢視）的 HD 開收與換頁轉場。快照 [`NativeStatusTransitionText`]
//! 與 Go 相同帶一份來源畫格與狀態資料；HD 文字層開著時 `composeModernHDUnitStatus` 以擷取字型重合成面板，文字列依
//! 實際 memmove 區域平移與裁切（`modernHDPanelRegionText`）；只開 HD 美術（F2）時沒有 HD 文字層，面板畫原生像素，
//! 只疊 HD 頭像（`addModernHDPanelPortrait`）。
//!
//! 偏離 Go 的地方：狀態資料以 `&mut` 傳入（Go 的指標，函式會寫它的 HD 凍結快取）；呼叫端先把資料從擁有者取出、用完放回。

use super::*;

/// Go：`modern_hd_panel_transition.go:12`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct NativeStatusTransitionKind(pub(crate) u8);

/// Go：`modern_hd_panel_transition.go:20`
///
/// 不 derive `Debug`／`PartialEq`：`NativeUnitStatusData` 帶的面板素材沒有實作。
#[derive(Clone, Default)]
pub(crate) struct NativeStatusTransitionText {
    pub(crate) source: Vec<u8>,
    pub(crate) data: NativeUnitStatusData,
    pub(crate) kind: NativeStatusTransitionKind,
    pub(crate) commands: bool,
}

/// Go：`modern_hd_panel_transition.go:14`..`17`
pub(crate) const NATIVE_STATUS_OPENING: NativeStatusTransitionKind = NativeStatusTransitionKind(0);
pub(crate) const NATIVE_STATUS_CLOSING: NativeStatusTransitionKind = NativeStatusTransitionKind(1);
pub(crate) const NATIVE_STATUS_TO_COMMANDS: NativeStatusTransitionKind = NativeStatusTransitionKind(2);

/// HD 狀態轉場文字的快照：複製來源畫格與狀態資料（HD 的凍結快取沿用同一份 `Arc`），之後面板開著期間實際單位、顯示主題
/// 與索引動畫緩衝各自變動，都不影響這份快照。輸入不完整時與 Go 相同回 `None`。
///
/// Go：`modern_hd_panel_transition.go:27`，`func snapshotNativeStatusTransition(source []byte, data *nativeUnitStatusData, kind nativeStatusTransitionKind, commands bool) *nativeStatusTransitionText`
pub(crate) fn snapshot_native_status_transition(
    source: &[u8],
    data: Option<&NativeUnitStatusData>,
    kind: NativeStatusTransitionKind,
    commands: bool,
) -> Option<NativeStatusTransitionText> {
    if source.len() != 64000 {
        return None;
    }
    Some(NativeStatusTransitionText { source: source.to_vec(), data: data?.clone(), kind, commands })
}

/// Go：`modern_hd_panel_transition.go:42`，`func nativeStatusTransitionPass(kind nativeStatusTransitionKind, index int, commands bool) ([]battle.NativeItemPanelRegion, bool, bool)`
///
/// 簽名改寫：回 `Some((區域, 是否畫指令頁))`，Go 的 `ok=false` 對應 `None`。
pub(crate) fn native_status_transition_pass(
    kind: NativeStatusTransitionKind,
    index: i64,
    commands: bool,
) -> Option<(Vec<battle::NativeItemPanelRegion>, bool)> {
    if index < 0 {
        return None;
    }
    match kind {
        NATIVE_STATUS_OPENING | NATIVE_STATUS_CLOSING => {
            if index >= 12 {
                return None;
            }
            let frame = if kind == NATIVE_STATUS_OPENING { 11 - index } else { index };
            Some((native_church_panel_regions(frame)?, commands))
        }
        NATIVE_STATUS_TO_COMMANDS => {
            if index >= 14 {
                return None;
            }
            let commands = index >= 7;
            let step = if commands { 13 - index } else { index };
            Some((native_church_bottom_panel_regions(step)?, commands))
        }
        _ => None,
    }
}

/// Both renderers use the actual memmove regions. A source clip moves with its
/// glyph baseline, then intersects the destination; stationary clipping is not
/// sufficient when a panel enters from above, left or below the framebuffer.
///
/// Go：`modern_hd_panel_transition.go:74`，`func modernHDPanelRegionText(runs []modernHDTextRun, regions []battle.NativeItemPanelRegion) []modernHDTextRun`
pub(crate) fn modern_hd_panel_region_text(
    runs: &[ModernHDTextRun],
    regions: &[battle::NativeItemPanelRegion],
) -> Vec<ModernHDTextRun> {
    let mut result = Vec::new();
    for region in regions {
        if !region.enabled || region.width <= 0 || region.height <= 0 {
            continue;
        }
        let source = rect(
            region.source_x * 2,
            region.source_y * 2,
            (region.source_x + region.width) * 2,
            (region.source_y + region.height) * 2,
        );
        let dest = rect(
            region.dest_x * 2,
            region.dest_y * 2,
            (region.dest_x + region.width) * 2,
            (region.dest_y + region.height) * 2,
        );
        let offset = Point { x: dest.min.x - source.min.x, y: dest.min.y - source.min.y };
        for run in runs {
            let run = run.clone().freeze_layout();
            let mut clip = run.clip;
            if rect_empty(&clip) {
                clip = rect(0, 0, LOGICAL_W, LOGICAL_H);
            }
            let clip = rect_intersect(clip, source);
            if rect_empty(&clip) {
                continue;
            }
            let mut copy = run;
            copy.x += offset.x as f64;
            copy.y += offset.y as f64;
            copy.clip = rect_intersect(rect_add(clip, offset), dest);
            result.push(copy);
        }
    }
    result
}

impl Game {
    /// Go：`modern_hd_panel_transition.go:103`，`func (g *Game) composeModernHDUnitStatus(data *nativeUnitStatusData, commands bool, palette color.Palette) ([]byte, []modernHDTextRun, bool)`
    ///
    /// 回 `Some((面板像素, 擷取的文字列))`；沒有 HD 文字層、字型或外框備不齊、合成失敗都回 `None`。
    pub(crate) fn compose_modern_hd_unit_status(
        &mut self,
        data: &mut NativeUnitStatusData,
        commands: bool,
        palette: &ColorPalette,
    ) -> Option<(Vec<u8>, Vec<ModernHDTextRun>)> {
        if self.modern_hd_text.is_none() || self.font.is_none() {
            return None;
        }
        if !self.ensure_modern_hd_item_panel_chrome(data, palette) {
            return None;
        }
        let capture = ModernHDIndexedText::new(palette.clone());
        let previous = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
        self.font.as_mut().unwrap().indexed_hd = Some(capture.clone());
        let assets = self.modern_hd_church_item_assets(data.assets.clone());
        let panel = data.compose(&assets, commands);
        self.font.as_mut().unwrap().indexed_hd = previous;
        let runs = capture.lock().runs.clone();
        Some((panel?, runs))
    }

    /// Go：`modern_hd_panel_transition.go:117`，`func (g *Game) drawModernHDStatusRegions(screen *ebiten.Image, source []byte, data *nativeUnitStatusData, commands bool, palette color.Palette, regions []battle.NativeItemPanelRegion) bool`
    ///
    /// 簽名改寫：`data` 是 `Option<&mut>`（Go 的指標可為 nil）。
    pub(crate) fn draw_modern_hd_status_regions(
        &mut self,
        screen: &mut Picture,
        source: &[u8],
        mut data: Option<&mut NativeUnitStatusData>,
        commands: bool,
        palette: &ColorPalette,
        regions: &[battle::NativeItemPanelRegion],
    ) -> bool {
        if source.len() != 64000 {
            return false;
        }
        for region in regions {
            if region.enabled
                && (region.width < 0
                    || region.height < 0
                    || region.source_x < 0
                    || region.source_y < 0
                    || region.dest_x < 0
                    || region.dest_y < 0
                    || region.source_x + region.width > 320
                    || region.source_y + region.height > 200
                    || region.dest_x + region.width > 320
                    || region.dest_y + region.height > 200)
            {
                return false;
            }
        }
        let composed = match data.as_deref_mut() {
            Some(d) => self.compose_modern_hd_unit_status(d, commands, palette),
            None => None,
        };
        let Some((panel, runs)) = composed else {
            if !self.modern_hd_interface_enabled()
                && self.modern_story_portraits.is_some()
                && let Some(d) = data.as_deref()
            {
                self.add_modern_hd_panel_portrait(&d.record, regions);
            }
            return false;
        };
        let data = data.expect("composeModernHDUnitStatus 成功代表有資料");
        let mut frame = source.to_vec();
        for region in regions {
            copy_native_church_panel_region(&mut frame, &panel, region);
        }
        self.present_native_class_frame_with_palette(screen, &frame, palette);
        let moved = modern_hd_panel_region_text(&runs, regions);
        if let Some(text) = self.modern_hd_text.as_ref() {
            text.runs.extend(moved);
        }
        self.append_modern_hd_item_panel_chrome(data, regions, commands);
        self.add_modern_hd_panel_portrait(&data.record, regions);
        true
    }

    /// Go：`modern_hd_panel_transition.go:146`，`func (g *Game) drawModernHDStatusTransition(screen *ebiten.Image, d *nativeStatusTransitionText, index int, palette color.Palette) bool`
    pub(crate) fn draw_modern_hd_status_transition(
        &mut self,
        screen: &mut Picture,
        d: Option<&mut NativeStatusTransitionText>,
        index: i64,
        palette: &ColorPalette,
    ) -> bool {
        let Some(d) = d else {
            return false;
        };
        let Some((regions, commands)) = native_status_transition_pass(d.kind, index, d.commands) else {
            return false;
        };
        let NativeStatusTransitionText { source, data, .. } = d;
        self.draw_modern_hd_status_regions(screen, source, Some(data), commands, palette, &regions)
    }

    /// The modern battlefield has already been drawn. Only the opaque panel regions
    /// may cover it; the indexed source contains the faithful map, not that field.
    ///
    /// Go：`modern_hd_panel_transition.go:156`，`func (g *Game) drawModernBattlePlayerStatus(screen *ebiten.Image, s *nativePlayerStatusState) bool`
    pub(crate) fn draw_modern_battle_player_status(
        &mut self,
        screen: &mut Picture,
        s: &mut NativePlayerStatusState,
    ) -> bool {
        if (self.modern_story_portraits.is_none() && !self.modern_hd_interface_enabled())
            || self.native_ui_palette.len() != 256
        {
            return false;
        }
        let mut commands = s.phase == NATIVE_PLAYER_STATUS_COMMANDS;
        let (regions, use_snapshot) = if s.frames.is_empty() {
            (native_church_panel_regions(0), false)
        } else {
            let Some(text) = s.text.as_ref() else {
                return false;
            };
            match native_status_transition_pass(text.kind, s.frame, text.commands) {
                Some((regions, pass_commands)) => {
                    commands = pass_commands;
                    (Some(regions), true)
                }
                None => (None, true),
            }
        };
        let Some(regions) = regions else {
            return false;
        };
        let palette = self.native_ui_palette.clone();
        let NativePlayerStatusState { data: live, text, status, commands: command_panel, .. } = s;
        let mut data = if use_snapshot { text.as_mut().map(|t| &mut t.data) } else { live.as_mut() };
        let composed = match data.as_deref_mut() {
            Some(d) => self.compose_modern_hd_unit_status(d, commands, &palette),
            None => None,
        };
        let (hd_panel, runs) = match composed {
            Some((panel, runs)) => (Some(panel), runs),
            None => {
                if !self.load_err.is_empty() {
                    return false;
                }
                (None, Vec::new())
            }
        };
        let panel: &[u8] = hd_panel.as_deref().unwrap_or(if commands { command_panel } else { status });
        if panel.len() != 64000 {
            return false;
        }
        let texture = Picture::from_indexed(&indexed_frame(320, 200, panel, palette.clone()));
        for region in &regions {
            if !region.enabled || region.width <= 0 || region.height <= 0 {
                continue;
            }
            let dest = rect(
                region.dest_x * 2,
                region.dest_y * 2,
                (region.dest_x + region.width) * 2,
                (region.dest_y + region.height) * 2,
            );
            self.clear_modern_hd_text_region(dest);
            let part = texture.sub_image(rect(
                region.source_x,
                region.source_y,
                region.source_x + region.width,
                region.source_y + region.height,
            ));
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(2.0, 2.0);
            op.geo_m.translate(dest.min.x as f64, dest.min.y as f64);
            screen.draw_sub_image(part, &op);
        }
        let moved = modern_hd_panel_region_text(&runs, &regions);
        if let Some(frame) = self.modern_hd_text.as_ref() {
            frame.runs.extend(moved);
        }
        if let Some(data) = data.as_deref() {
            self.append_modern_hd_item_panel_chrome(data, &regions, commands);
            self.add_modern_hd_panel_portrait(&data.record, &regions);
        }
        true
    }
}

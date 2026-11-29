//! Go 來源：`remake/cmd/fd2/modern_hd_commands10_12_map.go`（294 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #332 第一片移植 `freezeModernHDCommandGeometry`；第二片移植索引轉場、治療與事件 61 的製作鏈要用的
//! `prepareModernHDCommandSteady`、`prepareModernHDCommandSteadyStage` 與 `commandHDObjectFrame`。
//! 指令 10 到 12 本身（`prepareModernHDCommand1012`、`commandHDSampledTerrain`、`prepareModernHDCommandPrelude`）屬 #334。

use super::*;

/// Go：`modern_hd_commands10_12_map.go:15`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDCommand1012Frames {}

/// These producers build an unadorned typed input. Selection closures belong
/// to the separately frozen steady snapshot, never the sampled terrain.
///
/// Go：`modern_hd_commands10_12_map.go:23`，`func freezeModernHDCommandGeometry(in indexedmap.NativeFrameInput) (indexedmap.NativeFrameInput, error)`
///
/// 簽名改寫（#332 第一片）：Go 深複製 `Cells`、`Units`、`ForegroundUnits`、`Controls`、`LUT` 與 `OptionalUnit`，讓凍結的輸入不與
/// 之後會被合成改寫的原輸入共用記憶體。Rust 的 `NativeFrameInput` 借用素材（`controls`、`lut` 是唯讀借用，不會被改寫），
/// 其餘欄位是擁有的 `Vec`，`clone` 就是深複製；回傳值與輸入同一個生命週期（`'static` 做不到，不能存進 `Game`）。
/// 選取覆蓋層必須是空的，同 Go。
pub(crate) fn freeze_modern_hd_command_geometry<'a>(
    r#in: &indexedmap::NativeFrameInput<'a>,
) -> Result<indexedmap::NativeFrameInput<'a>> {
    if r#in.frame.selection_overlay.is_some() {
        return Err(game_err!("modern HD command10-12: unexpected sampled selection closure"));
    }
    Ok(r#in.clone())
}

impl Game {
    /// 以 `input` 與播種緩衝 `work` 準備一張不含回合橫幅、不含走行的穩定 HD 世界，外圈四個原生像素改畫 `vga`，
    /// 覆蓋層畫在介面之上。
    ///
    /// Go：`modern_hd_commands10_12_map.go:41`，`func (g *Game) prepareModernHDCommandSteady(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`；
    /// `prepareModernHDCommandSteadyStage`（`:45`）的 `stage` 恆為 `nil`：第 23 章整張舞台的 HD 底圖屬 #334。
    ///
    /// 簽名改寫：Go 以 `view := *g; view.modernStoryPortraits = set` 換候選主題，Rust 的準備函式是 `&self`，明確傳入 `set`。
    /// `prepareModernHDMapFrameStageLayout(in, work, palette, true, -1, nil)` 是 [`prepare_modern_hd_map_frame`]（`Steady`、沒有橫幅）
    /// 加 [`Game::apply_modern_hd_map_hud`]（沿用 `prepare_hd_map` 的拆法）。
    pub(crate) fn prepare_modern_hd_command_steady(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        work: &[u8],
        vga: &[u8],
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
    ) -> Result<ModernHDMapFrame> {
        if palette.len() != 256 || vga.len() != 64000 || self.native_map_assets.is_none() {
            return Err(game_err!("modern HD world: incomplete published sources"));
        }
        let terrain = self.hd_terrain_source(input, palette, set)?;
        let terrain = terrain.as_ref().map(|(map, colours)| (&**map, colours));
        let mut frame = prepare_modern_hd_map_frame(
            input,
            work,
            palette,
            &set.map_sprites_hd,
            terrain,
            ModernHDMapMotion::Steady,
            None,
        )?;
        self.apply_modern_hd_map_hud(&mut frame, input, palette, set, None)?;
        let background =
            frame.background.as_ref().ok_or_else(|| game_err!("modern HD world: incomplete published sources"))?;
        let mut border = (**background).clone();
        let data = border.pixels_mut();
        for y in 0..200usize {
            for x in 0..320usize {
                if !(4..316).contains(&x) || !(4..196).contains(&y) {
                    let c = palette[usize::from(vga[y * 320 + x])];
                    data[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        frame.background = Some(Arc::new(border));
        frame.overlays_above_ui = true;
        Ok(frame)
    }
}

/// 把穩定世界轉成只留地圖物件的事件幀：介面層清空、沒有 HUD 補丁與面板、沒有範圍層與地形（由呼叫端重新著色後補上），
/// 背景整張取 `terrain_vga`（含視窗內的地形）。
///
/// Go：`modern_hd_commands10_12_map.go:72`，`func commandHDObjectFrame(normal *modernHDMapFrame, terrainVGA []byte, palette color.Palette) *modernHDMapFrame`
pub(crate) fn command_hd_object_frame(
    normal: &ModernHDMapFrame,
    terrain_vga: &[u8],
    palette: &[ColorRgba],
) -> ModernHDMapFrame {
    let mut frame = modern_player9_event_frame(normal, terrain_vga, palette);
    frame.ui = Some(Arc::new(Picture::new_image(320, 200)));
    frame.hud_unit = None;
    frame.hud_panel = None;
    (frame.range, frame.terrain) = (None, Vec::new());
    let mut background = Picture::new_image(320, 200);
    let data = background.pixels_mut();
    for (at, &index) in terrain_vga.iter().enumerate().take(64000) {
        let c = palette[usize::from(index)];
        data[at * 4..at * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
    }
    frame.background = Some(Arc::new(background));
    frame
}

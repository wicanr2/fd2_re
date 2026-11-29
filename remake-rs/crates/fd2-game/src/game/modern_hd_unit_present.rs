//! Go 來源：`remake/cmd/fd2/modern_hd_unit_present.go`（488 行）。
//!
//! 骨架：Go 檔的 11 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #332 第二片：移植索引轉場與治療的製作鏈要用的 `unitPresentHDBase`、`unitPresentHDInput`、`unitPresentHDBorder`。
//! 0x22253 單位登場本身（`freezeModernHDUnitPresentSource`、`prepareModernHDUnitPresent` 等）屬 #334。

use super::*;

/// Go：`modern_hd_unit_present.go:19`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDUnitPresentSource {}

/// Go：`modern_hd_unit_present.go:16`，`const unitPresentHDBase = 0x8088`
pub(crate) const UNIT_PRESENT_HD_BASE: i64 = 0x8088;

impl Game {
    /// 把 0x24618 轉場輸入轉成不含選取覆蓋層與 HUD 的 `NativeFrameInput`（HD 製作用）。
    ///
    /// Go：`modern_hd_unit_present.go:32`，`func (g *Game) unitPresentHDInput(in indexedmap.NativeTransitionFrameInput) (indexedmap.NativeFrameInput, error)`
    ///
    /// 簽名改寫：回傳值借用 `in` 與素材庫的資源（Go 是指標）。Go 的 `in.SelectorCache.Clone()` 在 Rust 是借用同一份快取（唯讀）。
    pub(crate) fn unit_present_hd_input<'a>(
        &'a self,
        r#in: &indexedmap::NativeTransitionFrameInput<'a>,
    ) -> Result<indexedmap::NativeFrameInput<'a>> {
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        let frame = indexedmap::FrameInput {
            terrain_bank: r#in.terrain_bank,
            range_bank: assets.range.as_ref(),
            unit_bank: r#in.unit_bank,
            foreground_bank: r#in.foreground_bank,
            selector_cache: r#in.selector_cache,
            cells: r#in.cells.clone(),
            controls: r#in.controls,
            lut: r#in.terrain_lut,
            map_width: r#in.map_width,
            camera_x: r#in.camera_x,
            camera_y: r#in.camera_y,
            flip: r#in.flip,
            terrain_cycle: r#in.terrain_cycle,
            idle_cycle: r#in.idle_cycle,
            moving_cycle: r#in.moving_cycle,
            pixel_shift: r#in.pixel_shift,
            units: r#in.units.clone(),
            foreground_units: r#in.foreground_units.clone(),
            parallax: r#in.parallax,
            parallax_scroll_x: r#in.parallax_scroll_x,
            parallax_scroll_y: r#in.parallax_scroll_y,
            ..Default::default()
        };
        freeze_modern_hd_command_geometry(&indexedmap::NativeFrameInput { frame, ..Default::default() })
    }
}

/// 把幀的外圈（312×192 視窗以外）改畫原生 VGA 畫格；背景是複本，不改原幀。
///
/// Go：`modern_hd_unit_present.go:235`，`func unitPresentHDBorder(frame *modernHDMapFrame, vga []byte, palette color.Palette) *modernHDMapFrame`
///
/// 事件幀的背景左上角已對齊視窗（見 [`modern_player9_event_frame`]），所以邊框在 x ≥ 312 或 y ≥ 192。
pub(crate) fn unit_present_hd_border(frame: &ModernHDMapFrame, vga: &[u8], palette: &[ColorRgba]) -> ModernHDMapFrame {
    let mut out = frame.clone();
    if let Some(background) = frame.background.as_ref() {
        let mut copy = (**background).clone();
        let data = copy.pixels_mut();
        for y in 0..200usize {
            for x in 0..320usize {
                if x >= 312 || y >= 192 {
                    let c = palette[usize::from(vga[y * 320 + x])];
                    data[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        out.background = Some(Arc::new(copy));
    }
    out
}

//! Go 來源：`remake/cmd/fd2/modern_hd_commands10_12_map.go`（294 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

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

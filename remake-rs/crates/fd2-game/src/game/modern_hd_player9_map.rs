//! Go 來源：`remake/cmd/fd2/modern_hd_player9_map.go`（251 行）。
//!
//! 骨架：Go 檔的 3 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #332 第二片：移植 `modernPlayer9EventFrame`（索引轉場、治療與事件 61 的 HD 幀都由它把穩定世界轉成「不含介面的事件幀」）。
//! `freezeNativeCommand9MapInput` 仍是 `todo!`：Rust 的 `NativeFrameInput` 借用素材，不能凍結進 `Game`，#331 第一片起改用
//! `modern_hd_steady_world.rs` 的凍結世界。`prepareModernHDPlayer9Frames`（指令 9）屬 #334。

use super::*;

/// Go：`modern_hd_player9_map.go:14`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDPlayer9Frames {}

impl Game {
    /// Capture the input published with the actual steady snapshot. Legacy direct
    /// fixtures may supply a reconstructed input only if its complete VGA matches.
    ///
    /// Go：`modern_hd_player9_map.go:22`，`func (g *Game) freezeNativeCommand9MapInput() (indexedmap.NativeFrameInput, error)`
    pub(crate) fn freeze_native_command9_map_input(&mut self) -> Result<indexedmap::NativeFrameInput<'static>> {
        todo!(
            "R6: modern_hd_player9_map.go:22 freezeNativeCommand9MapInput（HD 凍結來源；Go 在忠實模式也執行，結果只給 HD 繪製讀。需要擁有資源的 NativeFrameInput，D 組的忠實模式呼叫端不呼叫，見 PORTING.md「D 組：HD 預凍結延後」）"
        )
    }
}

/// 把穩定世界轉成事件幀：視窗外移 4 個原生像素（背景、介面與範圍層取 312×192 的視窗，外圈改畫原生 VGA 畫格），
/// 所有 HD 繪製矩形左上移 24 個 HD 像素，視窗改成 1872×1152，覆蓋層畫在介面之上。
///
/// Go：`modern_hd_player9_map.go:56`，`func modernPlayer9EventFrame(normal *modernHDMapFrame, pixels []byte, palette color.Palette) *modernHDMapFrame`
///
/// 簽名改寫：回傳值不是指標（`ModernHDMapFrame` 是值）；`palette` 是 [`ColorRgba`] 切片（Go `color.Palette`）。`normal` 的
/// 背景與介面必須存在（Go 在 nil 時 panic，Rust 的製作端先檢查過，所以這裡也 panic 不會發生；缺少時直接當成全透明）。
pub(crate) fn modern_player9_event_frame(
    normal: &ModernHDMapFrame,
    pixels: &[u8],
    palette: &[ColorRgba],
) -> ModernHDMapFrame {
    let mut frame = normal.clone();
    let window = |source: Option<&Arc<Picture>>| {
        let mut picture = Picture::new_image(320, 200);
        if let Some(source) = source {
            let (width, from) = (source.width as usize, source.read_pixels());
            let to = picture.pixels_mut();
            for y in 0..192usize {
                let (src, dst) = (((y + 4) * width + 4) * 4, y * 320 * 4);
                to[dst..dst + 312 * 4].copy_from_slice(&from[src..src + 312 * 4]);
            }
        }
        picture
    };
    let mut background = window(normal.background.as_ref());
    let to = background.pixels_mut();
    for y in 0..200usize {
        for x in 0..320usize {
            if !(x < 312 && y < 192) {
                let c = palette[usize::from(pixels[y * 320 + x])];
                to[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
            }
        }
    }
    frame.background = Some(Arc::new(background));
    frame.ui = Some(Arc::new(window(normal.ui.as_ref())));
    if normal.range.is_some() {
        frame.range = Some(Arc::new(window(normal.range.as_ref())));
    }
    let shift = Point { x: -24, y: -24 };
    if let Some(panel) = frame.hud_panel.as_mut() {
        panel.rect = rect_add(panel.rect, shift);
    }
    if let Some(patch) = frame.hud_unit.as_mut() {
        patch.unit.rect = rect_add(patch.unit.rect, shift);
    }
    for unit in &mut frame.units {
        unit.rect = rect_add(unit.rect, shift);
    }
    for terrain in &mut frame.terrain {
        terrain.rect = rect_add(terrain.rect, shift);
    }
    for foreground in &mut frame.foreground {
        foreground.rect = rect_add(foreground.rect, shift);
    }
    frame.viewport = rect(0, 0, 312 * 6, 192 * 6);
    frame.overlays_above_ui = true;
    frame
}

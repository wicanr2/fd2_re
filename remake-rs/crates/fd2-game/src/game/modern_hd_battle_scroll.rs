//! Go 來源：`remake/cmd/fd2/modern_hd_battle_scroll.go`（138 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! #333 第一片：捲動來源（`modernHDBattleScrollScenerySources`）。它在原版模式也執行，是演出的失敗即關閉檢查。

use super::*;

/// Decode only the verified transparent FDOTHER blit. Two different initial
/// destinations distinguish an opaque index0 from a transparent write omission.
///
/// Go：`modern_hd_battle_scroll.go:14`，`func modernHDBattleSurfaceFrame(frame fdother.Frame) (figani.Frame, error)`
pub(crate) fn modern_hd_battle_surface_frame(frame: &fdother::Frame) -> Result<figani::Frame> {
    if frame.width <= 0 || frame.height <= 0 || frame.width > 320 || frame.height > 200 {
        return Err(game_err!("modern HD battle: invalid native surface"));
    }
    let mut a = vec![0u8; (frame.width * frame.height) as usize];
    let mut b = vec![255u8; a.len()];
    let mut local = frame.clone();
    (local.x, local.y) = (0, 0);
    local.blit(&mut a, frame.width, -1)?;
    local.blit(&mut b, frame.width, -1)?;
    let mut mask = vec![0u8; a.len()];
    for i in 0..a.len() {
        if a[i] == b[i] {
            mask[i] = 255;
        } else if !(a[i] == 0 && b[i] == 255) {
            return Err(game_err!("modern HD battle: native surface depends on destination"));
        }
    }
    Ok(figani::Frame {
        x: frame.x,
        y: frame.y,
        width: frame.width,
        height: frame.height,
        pixels: a,
        mask,
        ..Default::default()
    })
}

/// Go：`modern_hd_battle_scroll.go:44`，`func nativePhysicalBackgroundPresents(in battlepresent.NativeCommand24BackgroundInputs, right bool) ([]battlepresent.NativeCommand24BackgroundPresent, error)`
pub(crate) fn native_physical_background_presents(
    input: &battlepresent::NativeCommand24BackgroundInputs,
    right: bool,
) -> Result<Vec<battlepresent::NativeCommand24BackgroundPresent>> {
    if right {
        Ok(battlepresent::build_native_physical_right_background_presents(input)?)
    } else {
        Ok(battlepresent::build_native_command24_background_presents(input)?)
    }
}

/// The CPU producer owns phase, viewport and BG write history. The optional HD consumer supplies clean bases and
/// explicit FIGANI layers, never erased ink.
///
/// Go：`modern_hd_battle_scroll.go:53`，`func modernHDBattleScrollSources(presents []battlepresent.NativeCommand24BackgroundPresent, source *modernHDBattleSources, target []byte, idle figani.Frame, idleResource int, layers [3]fdother.Frame) ([]*modernHDBattleSources, error)`
pub(crate) fn modern_hd_battle_scroll_sources(
    presents: &[battlepresent::NativeCommand24BackgroundPresent],
    source: &ModernHDBattleSources,
    target: &[u8],
    idle: &figani::Frame,
    idle_resource: i64,
    layers: &[fdother::Frame; 3],
) -> Result<Vec<ModernHDBattleSources>> {
    let target = ModernHDBattleSources { base: target.to_vec(), ..Default::default() };
    modern_hd_battle_scroll_scenery_sources(presents, source, &target, idle, idle_resource, layers)
}

/// Go：`modern_hd_battle_scroll.go:58`，`func modernHDBattleScrollScenerySources(presents []battlepresent.NativeCommand24BackgroundPresent, source, target *modernHDBattleSources, idle figani.Frame, idleResource int, layers [3]fdother.Frame) ([]*modernHDBattleSources, error)`
///
/// 原版模式也呼叫（`prepareNativePhysicalDeparture`、`attachNativePhysicalBody`）：來源、目標底圖與捲動中繼資料不符
/// 時整個演出失敗（失敗即關閉）。Go 的 `source == nil || target == nil` 在 Rust 由參考型別排除。
pub(crate) fn modern_hd_battle_scroll_scenery_sources(
    presents: &[battlepresent::NativeCommand24BackgroundPresent],
    source: &ModernHDBattleSources,
    target: &ModernHDBattleSources,
    idle: &figani::Frame,
    idle_resource: i64,
    layers: &[fdother::Frame; 3],
) -> Result<Vec<ModernHDBattleSources>> {
    if source.base.len() != 64000 || target.base.len() != 64000 || presents.is_empty() {
        return Err(game_err!("modern HD battle: scroll bases unavailable"));
    }
    // Go 的 `layers` 是陣列值參數，函式內改寫的是自己的複本。
    let mut layers = layers.clone();
    let mut backgrounds: [figani::Frame; 3] = Default::default();
    for (i, layer) in layers.iter_mut().enumerate() {
        if layer.width != 320 || layer.height != 100 {
            return Err(game_err!("modern HD battle: scroll BG geometry differs"));
        }
        (layer.x, layer.y) = (0, 50);
        backgrounds[i] = modern_hd_battle_surface_frame(layer)?;
    }
    let mut out = Vec::with_capacity(presents.len());
    for present in presents {
        if present.pixels.len() != 64000
            || (present.content_x != 0 && present.content_x != 320)
            || present.bgx != 320 - present.content_x
            || present.viewport_x < 0
            || present.viewport_x > 320
            || present.bg_layers.is_empty()
            || present.bg_layers.len() > 10
        {
            return Err(game_err!("modern HD battle: scroll metadata differs"));
        }
        let base = if present.incoming { &target.base } else { &source.base };
        let mut work = vec![0u8; 640 * 200];
        for y in 0..200usize {
            let at = y * 640 + present.content_x as usize;
            work[at..at + 320].copy_from_slice(&base[y * 320..(y + 1) * 320]);
        }
        for &index in &present.bg_layers {
            let Some(layer) = usize::try_from(index).ok().and_then(|index| layers.get(index)) else {
                return Err(game_err!("modern HD battle: scroll BG index differs"));
            };
            layer.blit_at(&mut work, 640, present.bgx, -1)?;
        }
        let mut clean = vec![0u8; 64000];
        for y in 0..200usize {
            let at = y * 640 + present.viewport_x as usize;
            clean[y * 320..(y + 1) * 320].copy_from_slice(&work[at..at + 320]);
        }
        let mut value = ModernHDBattleSources { base: clean, ..Default::default() };
        let shift = present.content_x - present.viewport_x;
        let append_shifted = |value: &mut ModernHDBattleSources, shifted: &[ModernHDBattleSource]| {
            for layer in shifted {
                let mut layer = layer.clone();
                let mut clip = rect(0, 0, 320, 200);
                if let Some(own) = layer.clip {
                    clip = rect_intersect(clip, own);
                }
                clip = rect_add(clip, Point { x: shift, y: 0 });
                layer.clip = Some(clip);
                layer.dx += shift;
                value.layers.push(layer);
            }
        };
        if present.incoming {
            append_shifted(&mut value, &target.base_scenery);
            // TargetIdle is blitted into the 640-wide work, not clipped to its nominal half. The later BG writes can
            // cover any crossing pixels.
            value.layers.push(ModernHDBattleSource {
                frame: idle.clone(),
                resource: idle_resource,
                index: 0,
                dx: shift,
                fill: -1,
                ..Default::default()
            });
            if present.content_x + idle.x + idle.width > 640 {
                // BlitAtBase adds a linear base to each row. A descriptor wider than the remaining work row wraps to
                // x0 on the next row.
                value.layers.push(ModernHDBattleSource {
                    frame: idle.clone(),
                    resource: idle_resource,
                    index: 0,
                    dx: shift - 640,
                    dy: 1,
                    fill: -1,
                    ..Default::default()
                });
            }
        } else {
            append_shifted(&mut value, &source.base_scenery);
            append_shifted(&mut value, &source.layers);
        }
        // Replay the native mask writes after TargetIdle. Repeating them on the already composed clean base is
        // idempotent, including index0.
        for &index in &present.bg_layers {
            value.layers.push(ModernHDBattleSource {
                archive: String::from("BG.DAT"),
                frame: backgrounds[index as usize].clone(),
                resource: index,
                dx: present.bgx - present.viewport_x,
                fill: -1,
                ..Default::default()
            });
        }
        out.push(value);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "modern_hd_battle_scroll_test.rs"]
mod tests;

//! Go 來源：`remake/cmd/fd2/modern_theme_deferred.go`（延後檢查的訊息與透明度摘要）與
//! `remake/cmd/fd2/modern_hd_visual_scale.go`（清冊的 `visual_scale_percent`）。
//!
//! 主題包載入時延後到用到才做的檢查（#317）：載入逐檔核對存在、路徑、SHA-256 與 PNG 標頭尺寸，缺件或雜湊
//! 不符照舊整包拒收；只有必須解碼像素才能判斷的透明度條件延到第一次預備。延後的檢查失敗時，該筆資源退回
//! 原版畫格，並把原因放進主題的訊息收集器，遊戲更新時顯示給玩家。

use std::sync::Mutex;

use serde::{Deserialize, Deserializer, de::Error as _};

use super::*;

/// Go：`modern_theme_deferred.go:16`，`var errModernHDDeferredRejected`
pub(crate) const MODERN_HD_DEFERRED_REJECTED: &str = "HD 素材延後檢查未通過";

/// Go：`modern_theme_deferred.go:84`，`const modernThemeDeferredMessage`
pub(crate) const MODERN_THEME_DEFERRED_MESSAGE: &str = "HD 素材有一組未通過檢查，已改用原版圖：";

/// Go：`modern_theme_deferred.go:19`，`type modernHDAlphaCoverage`
///
/// 一張圖的透明度摘要：有沒有完全透明、完全不透明與任何非零 alpha 的像素。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDAlphaCoverage {
    pub(crate) transparent: bool,
    pub(crate) opaque: bool,
    pub(crate) visible: bool,
}

/// Go：`modern_theme_deferred.go:27`，`func modernHDAlphaCoverageOf(picture image.Image) modernHDAlphaCoverage`
///
/// Rust 的 [`Picture`] 一律是預乘 RGBA，alpha 在每個像素的第四個位元組，與 Go 讀 `NRGBA`／`RGBA` 的 `Pix`
/// 相同（預乘不改 alpha）。找到完全透明與完全不透明兩端後就停（此時 `visible` 必為真）。
pub(crate) fn modern_hd_alpha_coverage_of(picture: &Picture) -> ModernHDAlphaCoverage {
    let mut c = ModernHDAlphaCoverage::default();
    for px in picture.read_pixels().as_chunks::<4>().0 {
        let a = px[3];
        c.transparent |= a == 0;
        c.opaque |= a == 0xff;
        c.visible |= a != 0;
        if c.transparent && c.opaque {
            return c;
        }
    }
    c
}

/// Go：`modern_theme_deferred.go:64`，`type modernThemeNotices`
///
/// 延後檢查的拒收訊息收集器。主題集合的複本共用同一份（Go 是指標）；兩個收集器相等就是同一份。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernThemeNotices(Arc<Mutex<Vec<String>>>);

impl PartialEq for ModernThemeNotices {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for ModernThemeNotices {}

impl ModernThemeNotices {
    /// Go：`modern_theme_deferred.go:84`，`func (n *modernThemeNotices) reject(err error)`
    ///
    /// Go 先 `log.Printf` 再放進待顯示清單；Rust 以 `eprintln!` 對應 `log`。
    pub(crate) fn reject(&self, cause: &str) {
        eprintln!("HD 素材延後檢查拒收，改用原版畫格：{cause}");
        if let Ok(mut pending) = self.0.lock() {
            pending.push(cause.to_string());
        }
    }

    /// Go：`modern_theme_deferred.go:93`，`func (n *modernThemeNotices) take() []string`
    pub(crate) fn take(&self) -> Vec<String> {
        self.0.lock().map(|mut pending| std::mem::take(&mut *pending)).unwrap_or_default()
    }
}

impl Game {
    /// Go：`modern_theme_deferred.go:116`，`func (g *Game) surfaceModernThemeNotices()`
    ///
    /// 遊戲更新開頭把延後檢查的拒收訊息顯示出來；目前主題與快取中的另一份主題都看。
    pub(crate) fn surface_modern_theme_notices(&mut self) {
        let mut seen: Vec<ModernThemeNotices> = Vec::new();
        let sets = [
            self.modern_story_portraits.as_ref().map(|set| &set.notices),
            self.modern_theme_cache.as_ref().map(|art| &art.set.notices),
        ];
        let mut latest = None;
        for notices in sets.into_iter().flatten() {
            if seen.contains(notices) {
                continue;
            }
            seen.push(notices.clone());
            if let Some(last) = notices.take().pop() {
                latest = Some(last);
            }
        }
        if let Some(last) = latest {
            self.msg = format!("{MODERN_THEME_DEFERRED_MESSAGE}{last}");
        }
    }
}

/// Go：`modern_hd_visual_scale.go:12`，`type modernHDVisualScale`
///
/// 零是欄位不存在時的預設；清冊明寫的值必須是核准的比例（100 或 115），`null` 與其他值都拒收。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDVisualScale(pub(crate) i64);

impl<'de> Deserialize<'de> for ModernHDVisualScale {
    /// Go：`modern_hd_visual_scale.go:14`，`func (s *modernHDVisualScale) UnmarshalJSON(raw []byte) error`
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let value = i64::deserialize(deserializer)?;
        if value != 100 && value != 115 {
            return Err(D::Error::custom("modern HD visual scale: unsupported percentage"));
        }
        Ok(Self(value))
    }
}

impl ModernHDVisualScale {
    /// Go：`modern_hd_visual_scale.go:29`，`func (s modernHDVisualScale) valid() bool`
    pub(crate) fn valid(self) -> bool {
        matches!(self.0, 0 | 100 | 115)
    }

    /// Go：`modern_hd_visual_scale.go:31`，`func (s modernHDVisualScale) rect(rect image.Rectangle, foot int) image.Rectangle`
    ///
    /// 以腳底為準縮放：寬高依比例四捨五入到偶數，水平置中，垂直讓腳底位置不變。
    pub(crate) fn rect(self, r: Rectangle, foot: i64) -> Rectangle {
        if self.0 == 0 || self.0 == 100 || rect_empty(&r) {
            return r;
        }
        let (dx, dy) = (rect_dx(&r), rect_dy(&r));
        let w = (dx as f64 * self.0 as f64 / 100.0).round_ties_even() as i64;
        let h = (dy as f64 * self.0 as f64 / 100.0).round_ties_even() as i64;
        let x = ((r.min.x + r.max.x - w) as f64 / 2.0).round_ties_even() as i64;
        let y = ((r.min.y + foot) as f64 - foot as f64 * h as f64 / dy as f64).round_ties_even() as i64;
        rect(x, y, x + w, y + h)
    }
}

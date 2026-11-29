//! Go 來源：`remake/cmd/fd2/modern_hd_ch23.go`（114 行）。
//!
//! #334 A 片：第 23 章 0x10652 兩段迴圈（`nativeCh23LoopJob`）每次 draw 的 HD 世界。Go 凍結候選畫面的輸入
//! （`freezeModernHDCh23Source`，含簽章 `digest`），`prepareModernHDCh23` 驗證後以暫存狀態重做一張穩定世界；Rust 的迴圈就地試做、
//! 失敗還原，候選畫面的合成（`compose_native_map_frame_at_with_palette_cycle`）已經用同一份輸入記下穩定世界
//! （`native_map_hd_steady`，帶第 23 章的舞台底圖），所以這裡只凍結它（補原生邊框與覆蓋層在介面之上）。
//! `freezeModernHDCh23Source` 與 `modernHDCh23Source.digest` 不移植（KNOWN_DIFFERENCES `ch23-no-source-freeze`）；
//! `stageModernHDCh23`（換主題或換介面時重做）由 `Game::stage_modern_hd_ch23` 移植（R6 開關前，`modern_hd_restage.rs`），
//! 以最近一次穩定合成的來源快照重新準備。

use super::*;

impl Game {
    /// Go：`modern_hd_ch23.go:54`，`func (g *Game) prepareModernHDCh23(j *nativeCh23LoopJob, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`
    ///
    /// 主題沒有 HD 地圖精靈時回 `None`；不是 125 組失敗；其餘取剛合成的穩定世界。
    pub(crate) fn prepare_modern_hd_ch23(&self) -> Result<Option<Arc<ModernHDMapFrame>>> {
        let Some(set) = self.modern_story_portraits.as_ref().filter(|set| !set.map_sprites_hd.is_empty()) else {
            return Ok(None);
        };
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD ch23: incomplete HD world"));
        }
        self.freeze_modern_hd_steady_world(&self.native_map_vga).map(Some)
    }
}

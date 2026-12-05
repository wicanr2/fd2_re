//! 每個顯示幀要跑幾次 `Update`（R5 階段 4，r5w）。
//!
//! Adapted from github.com/hajimehoshi/ebiten/v2 v2.6.6 `internal/clock/clock.go`（`calcCountFromTPS`）與
//! `internal/ui/context.go`（`updateFrameImpl` 的「第一次 Draw 之前至少 Update 一次」）。Copyright 2017 The Ebiten
//! Authors，Apache License 2.0（同 Go 版 `remake/cmd/fd2/ebiten_screen_filter.go` 的處理）。改動：時間由呼叫端傳入
//! （單調時鐘的奈秒），狀態放在結構裡而不是套件變數。

const SECOND: i64 = 1_000_000_000;

/// Ebiten 的 TPS 時鐘。
#[derive(Debug, Clone)]
pub struct EbitenClock {
    last_system_time: i64,
    prev_tps: i64,
    update_called: bool,
    /// Ebiten `clock.go` 的 `actualFPS`、`actualTPS`、`lastUpdated`、`fpsCount`、`tpsCount`：每滿一秒重算一次。
    actual_fps: f64,
    actual_tps: f64,
    last_updated: i64,
    fps_count: i64,
    tps_count: i64,
}

impl EbitenClock {
    /// `now` 是起點（Ebiten `clock.init` 的 `lastSystemTime = now()`）。
    pub fn new(now: i64) -> EbitenClock {
        EbitenClock {
            last_system_time: now,
            prev_tps: 0,
            update_called: false,
            actual_fps: 0.0,
            actual_tps: 0.0,
            last_updated: now,
            fps_count: 0,
            tps_count: 0,
        }
    }

    /// Ebiten `ActualFPS()`：最近一個滿一秒的區間內的顯示幀數（尚未滿一秒時是 0）。
    pub fn actual_fps(&self) -> f64 {
        self.actual_fps
    }

    /// Ebiten `ActualTPS()`：最近一個滿一秒的區間內的 `Update` 次數（尚未滿一秒時是 0）。
    pub fn actual_tps(&self) -> f64 {
        self.actual_tps
    }

    /// Ebiten `updateFPSAndTPS`（`internal/clock/clock.go`）：每個顯示幀呼叫一次，`count` 是 `UpdateFrame` 算出的
    /// 次數（不含第一幀至少 Update 一次的補償）。滿一秒才更新 `actualFPS`、`actualTPS` 並歸零計數。
    fn update_fps_and_tps(&mut self, now: i64, count: u32) {
        self.fps_count += 1;
        self.tps_count += i64::from(count);
        let elapsed = now - self.last_updated;
        if elapsed < SECOND {
            return;
        }
        self.actual_fps = self.fps_count as f64 * SECOND as f64 / elapsed as f64;
        self.actual_tps = self.tps_count as f64 * SECOND as f64 / elapsed as f64;
        self.last_updated = now;
        self.fps_count = 0;
        self.tps_count = 0;
    }

    /// 本顯示幀的 `Update` 次數（`clock.UpdateFrame` 加上 `updateFrameImpl` 第一幀至少一次）。
    pub fn update_count(&mut self, tps: i64, now: i64) -> u32 {
        let mut count = self.calc_count_from_tps(tps, now);
        self.update_fps_and_tps(now, count);
        if !self.update_called && count == 0 {
            count = 1;
            self.update_called = true;
        }
        count
    }

    fn calc_count_from_tps(&mut self, tps: i64, now: i64) -> u32 {
        if tps <= 0 {
            return 0;
        }
        let diff = now - self.last_system_time;
        if diff < 0 {
            return 0;
        }
        let mut count: i64 = 0;
        let mut sync_with_system_clock = false;
        // Use either 5 ticks or 5/60 sec in the case when TPS is too big like 300 (#1444).
        if diff > (SECOND * 5 / tps).max(SECOND * 5 / 60) || self.prev_tps != tps {
            sync_with_system_clock = true;
        } else {
            count = diff * tps / SECOND;
        }
        self.prev_tps = tps;
        if count == 0 && SECOND / tps / 2 < diff {
            count = 1;
        }
        if count == 2 && SECOND / tps * 3 / 2 > diff {
            count = 1;
        }
        if sync_with_system_clock {
            self.last_system_time = now;
        } else {
            self.last_system_time += count * SECOND / tps;
        }
        count as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steady_sixty_fps_runs_one_update_per_frame() {
        let mut c = EbitenClock::new(0);
        // 第一幀：TPS 剛設定（prevTPS 不同）→ 與系統時鐘同步，count 0；第一次 Draw 前補一次。
        assert_eq!(c.update_count(60, 16_666_667), 1);
        let mut total = 0;
        for i in 2..=61 {
            total += c.update_count(60, i * 16_666_667);
        }
        assert!((59..=61).contains(&total), "{total}");
    }

    #[test]
    fn actual_fps_and_tps_update_once_per_second() {
        let mut c = EbitenClock::new(0);
        assert_eq!((c.actual_fps(), c.actual_tps()), (0.0, 0.0));
        // 60 個顯示幀、各 1 次 Update：滿一秒（第 60 幀剛好 1 秒）才寫入。
        for i in 1..60 {
            c.update_count(60, i * 16_666_667);
        }
        assert_eq!(c.actual_fps(), 0.0, "未滿一秒不更新");
        c.update_count(60, SECOND);
        // 計數取 `UpdateFrame` 的結果，不含第一幀「Draw 之前至少 Update 一次」的補償。
        assert_eq!(c.actual_fps(), 60.0);
        assert!((58.0..=60.0).contains(&c.actual_tps()), "{}", c.actual_tps());
        // 下一個區間的計數重新累積：一秒內 30 個顯示幀、每幀約 4 次 Update（TPS 120）。
        for i in 1..30 {
            c.update_count(120, SECOND + i * 33_333_334);
        }
        assert_eq!(c.actual_fps(), 60.0, "區間尚未結束");
        c.update_count(120, 2 * SECOND + 1);
        assert!((29.0..=31.0).contains(&c.actual_fps()), "{}", c.actual_fps());
        assert!(c.actual_tps() > 100.0, "{}", c.actual_tps());
    }

    #[test]
    fn slow_frames_catch_up_and_long_stalls_resync() {
        let mut c = EbitenClock::new(0);
        c.update_count(60, 1);
        assert_eq!(c.update_count(60, 1 + 50_000_000), 3, "50ms ≈ 3 個 tick");
        assert_eq!(
            c.update_count(60, 1 + 50_000_000 + SECOND),
            1,
            "超過 5/60 秒：與系統時鐘同步，不補跑（穩定化後 1 次）"
        );
        assert_eq!(c.update_count(120, 2 * SECOND), 1, "TPS 改變：同步（穩定化後 1 次）");
    }
}

//! Go 來源：`remake/cmd/fd2/native_bios_clock.go`（95 行）。
//!
//! Go 檔的函式已移植。

use super::*;

/// The PC/AT BIOS timer advances at PIT channel 0 frequency / 65536:
/// 1,193,182 / 65,536 ~= 18.2065 Hz. The rounded nanosecond period keeps the
/// adapter integer-only; time.Time.Sub retains Go's monotonic component.
///
/// Go 原式：`54_925_493 * time.Nanosecond`
pub(crate) const NATIVE_BIOS_TICK_PERIOD: GoDuration = GoDuration(54925493);

/// nativeBIOSClock materializes only the signed low word read by FD2 at
/// absolute 0x46c. The native animation code does not persist the daily BIOS
/// counter, so a battle-local zero origin preserves all proven delta/wrap
/// behavior without fabricating the host's time-of-day tick.
///
/// Go：`native_bios_clock.go:14`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeBIOSClock {
    pub(crate) last: GameInstant,
    pub(crate) remainder: GoDuration,
    pub(crate) elapsed_ticks: u64,
}

/// Go `int(int16(uint16(v)))`：取低 16 位元並視為有號數。
fn signed_low_word(v: u64) -> i64 {
    v as u16 as i16 as i64
}

impl NativeBIOSClock {
    /// Go：`native_bios_clock.go:20`，`func (c *nativeBIOSClock) Reset()`
    pub(crate) fn reset(&mut self) {
        *self = NativeBIOSClock::default();
    }

    /// Seed installs a captured signed BIOS low word at an explicit host-time
    /// boundary. Title CONTINUE uses this to preserve main's 0x25D83 sample while
    /// allowing later 0x11CAC redraws to observe elapsed ticks.
    ///
    /// Go：`native_bios_clock.go:27`，`func (c *nativeBIOSClock) Seed(rawTick int, now time.Time) bool`
    pub(crate) fn seed(&mut self, raw_tick: i64, now: GameInstant) -> bool {
        if now.is_zero() || !(-0x8000..=0x7fff).contains(&raw_tick) {
            return false;
        }
        *self = NativeBIOSClock { last: now, elapsed_ticks: u64::from(raw_tick as i16 as u16), ..Default::default() };
        true
    }

    /// 戰場快照還原地圖動畫計時：只接受 16 位元有號範圍，之後從這個 low word 繼續累加。
    ///
    /// Go：`native_bios_clock.go:40`，`func (c *nativeBIOSClock) RestoreTick(rawTick int) bool`
    pub(crate) fn restore_tick(&mut self, raw_tick: i64) -> bool {
        if !(-0x8000..=0x7fff).contains(&raw_tick) {
            return false;
        }
        *self = NativeBIOSClock { elapsed_ticks: u64::from(raw_tick as i16 as u16), ..Default::default() };
        true
    }

    /// Go：`native_bios_clock.go:48`，`func (c *nativeBIOSClock) Sample(now time.Time) int`
    pub(crate) fn sample(&mut self, now: GameInstant) -> i64 {
        if self.last.is_zero() {
            self.last = now;
            return signed_low_word(self.elapsed_ticks);
        }
        let elapsed = now - self.last;
        if elapsed.0 < 0 {
            return signed_low_word(self.elapsed_ticks);
        }
        self.last = now;
        self.remainder = GoDuration(self.remainder.0.wrapping_add(elapsed.0));
        let ticks = self.remainder.0 / NATIVE_BIOS_TICK_PERIOD.0;
        if ticks > 0 {
            self.elapsed_ticks = self.elapsed_ticks.wrapping_add(ticks as u64);
            self.remainder = GoDuration(self.remainder.0.wrapping_sub(ticks.wrapping_mul(NATIVE_BIOS_TICK_PERIOD.0)));
        }
        signed_low_word(self.elapsed_ticks)
    }

    /// Current returns the last signed low word actually materialized by Sample.
    /// It does not advance time. Caller-specific indexed adapters use it as the
    /// producer-backed snapshot for native globals that compare against the most
    /// recent 0x11CAC draw.
    ///
    /// Go：`native_bios_clock.go:70`，`func (c *nativeBIOSClock) Current() (int, bool)`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn current(&self) -> (i64, bool) {
        if self.last.is_zero() {
            return (0, false);
        }
        (signed_low_word(self.elapsed_ticks), true)
    }
}

impl Game {
    /// advanceNativeMapClock reproduces the one 0x1297d call at the head of one
    /// 0x11cac redraw, followed by the independent terrain/unit BIOS-word latches
    /// consumed by that same frame. Callers must invoke it from the compositor
    /// transaction, never from the generic Update cadence. A legacy or partially
    /// materialized State is left untouched.
    ///
    /// Go：`native_bios_clock.go:82`，`func (g *Game) advanceNativeMapClock(now time.Time) bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn advance_native_map_clock(&mut self, now: GameInstant) -> bool {
        self.st.as_mut().is_some_and(|state| sample_native_map_timing(state, &mut self.native_map_clock, now))
    }
}

pub(crate) fn sample_native_map_timing(
    state: &mut battle::State,
    clock: &mut NativeBIOSClock,
    now: GameInstant,
) -> bool {
    if !state.has_native_map_cycle_state
        || !state.has_native_terrain_phase_state
        || !state.has_native_map_binary_timing_state
        || !state.has_native_map_view_state
    {
        return false;
    }
    let raw_tick = clock.sample(now);
    state.advance_native_map_presentation_cycles(raw_tick)
        && state.advance_native_terrain_phase(raw_tick, -1)
        && state.advance_native_terrain_flip(raw_tick)
        && state.advance_native_unit_pixel_shift(raw_tick)
}

#[cfg(test)]
#[path = "native_bios_clock/native_bios_clock_test.rs"]
mod native_bios_clock_test;

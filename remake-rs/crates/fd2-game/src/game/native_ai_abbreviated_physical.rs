//! #335 敵方物理簡略演出：系統設定關閉戰鬥演出（`0x53AF9` 非零）時，`0x1548E` 不進 `0x28A6C`，
//! 改走 `0x11CAC(0)` 重繪、`0x1EB05` 開框、`0x1E856` 揮擊迴圈與反擊前的 `0x1E611` 視窗重繪。
//! Rust 新增，Go 凍結版沒有對應。
//!
//! 規格見 56「2026-12-07 #335 敵方物理簡略演出」；原版鏈的位址、原始 bytes 與分級見
//! `docs/data/ida/fd2_ai_abbreviated_physical_20261207.json`（固定 FD2.EXE b97caf22、IDA 9.4 線性位址）。
//! 整段畫面在交易前以候選結算預先算成「畫面、DAC、起始毫秒、音效」的步驟表；素材、座標或寫入範圍
//! 任一不成立都在改動戰場之前失敗即關閉，不改用完整演出代替。

use super::*;

const VGA_PITCH: i64 = 320;
const VGA_SIZE: i64 = 320 * 200;
const WORK_PITCH: i64 = 0x1c8;
/// `[0x53A49]+0x8088`：工作緩衝的視窗原點，`0x11EB0` 把它搬到 VGA (4,4)。
const WORK_VIEWPORT: i64 = 0x8088;
/// `0x1E611` 傳給 `0x1E7F6` 的 `[0x53A49]+0x7964`，對到 VGA (0,0)。
const WORK_VGA_ORIGIN: i64 = 0x7964;
/// `0x1E98C` 傳給 `0x1DA16` 的 `0xA0504`，即 VGA (4,4)。
const SPRITE_VGA_BASE: i64 = 0x504;
/// `0x1EB05` 的開框格 `0x27+i`（i=0..9）；最後一格 `0x30` 留在畫面，`0x1E611` 也畫它。
const PANEL_FIRST_CELL: usize = 0x27;
const PANEL_CELL_COUNT: usize = 10;
const PANEL_STEADY_CELL: usize = 0x30;
/// `0x1E611` 在守方框畫的底條長度（`push 37h`）。
const MID_REDRAW_BASE_BAR: i64 = 0x37;
/// 未命中時 `0x1E98C` 改播的子樣本（`0x1EA16 push 4`）。
const MISS_SOUND: i64 = 4;
/// FDOTHER #64 的子樣本數（巢狀 LLLLLL 另有一筆 0 位元組尾哨兵）。
const SOUND_COUNT: i64 = 6;
/// `0x203BD(1,0x20,0)` 把 256 色全部設成這個 DAC 值。
const STATUS_FLASH_RGB: [u8; 3] = [1, 0x20, 0];
/// 暴擊閃色 `0x11DF2(0,255,63)`。
const CRIT_FLASH_DELTA: i64 = 63;
/// 剪影色：`0x4DDD7` 以 pitch 的低位元組當填色，簡略鏈傳 VGA pitch `0x140`。
const SILHOUETTE_INDEX: u8 = (VGA_PITCH & 0xff) as u8;

/// `off_61955` 指到的六組序列（`0x619A9` 起）。第一個位元組是格數，之後每格是
/// （FDOTHER #6 cell, FDOTHER #64 子樣本）；子樣本 `0xFF` 不播。
const SEQUENCE_619A9: &[u8] = &[6, 0x00, 0xff, 0x01, 0x00, 0x02, 0xff, 0x03, 0xff, 0x04, 0xff, 0x05, 0xff];
const SEQUENCE_619B6: &[u8] = &[6, 0x06, 0x03, 0x07, 0x03, 0x08, 0x03, 0x09, 0xff, 0x0a, 0xff, 0x0b, 0xff];
const SEQUENCE_619C3: &[u8] = &[6, 0x0c, 0xff, 0x0d, 0x01, 0x0e, 0xff, 0x0f, 0xff, 0x10, 0xff, 0x11, 0xff];
const SEQUENCE_619D0: &[u8] =
    &[8, 0x12, 0x02, 0x13, 0x02, 0x14, 0x02, 0x15, 0xff, 0x16, 0xff, 0x17, 0xff, 0x18, 0xff, 0x19, 0xff];
const SEQUENCE_619E1: &[u8] =
    &[8, 0x1f, 0x05, 0x20, 0x05, 0x21, 0x05, 0x22, 0xff, 0x23, 0xff, 0x24, 0xff, 0x25, 0xff, 0x26, 0xff];
const SEQUENCE_619F2: &[u8] = &[5, 0x1a, 0xff, 0x1b, 0x03, 0x1c, 0xff, 0x1d, 0xff, 0x1e, 0xff];

/// `off_61955` 的 21 個指標，索引是揮擊者武器 record `+0`。
const EFFECT_TABLE_61955: [&[u8]; 21] = [
    SEQUENCE_619A9,
    SEQUENCE_619A9,
    SEQUENCE_619A9,
    SEQUENCE_619B6,
    SEQUENCE_619C3,
    SEQUENCE_619D0,
    SEQUENCE_619E1,
    SEQUENCE_619F2,
    SEQUENCE_619E1,
    SEQUENCE_619A9,
    SEQUENCE_619B6,
    SEQUENCE_619D0,
    SEQUENCE_619A9,
    SEQUENCE_619E1,
    SEQUENCE_619F2,
    SEQUENCE_619E1,
    SEQUENCE_619E1,
    SEQUENCE_619B6,
    SEQUENCE_619A9,
    SEQUENCE_619E1,
    SEQUENCE_619E1,
];

/// 命中特效序列（`0x4E52D` 查 `off_61955`）；索引超出 0..20 回 `None`。
/// 簡略畫面只讀兩段揮擊與反擊有無；升級成長與之後的 RNG 不進畫面，不列入預演與正式結算的比對。
pub(crate) fn native_abbreviated_presentation_matches(
    a: &battle::NativePhysicalAttackResult,
    b: &battle::NativePhysicalAttackResult,
) -> bool {
    a.attack_strikes == b.attack_strikes
        && a.counter.is_some() == b.counter.is_some()
        && a.counter_strikes == b.counter_strikes
}

pub(crate) fn native_abbreviated_hit_sequence(record_byte0: u8) -> Option<&'static [u8]> {
    EFFECT_TABLE_61955.get(record_byte0 as usize).copied()
}

/// `0x1EC2A` 的框位。`pose` 是單位 `+3`。
pub(crate) fn native_abbreviated_panel_position(x: i64, y: i64, camera_x: i64, camera_y: i64, pose: i64) -> (i64, i64) {
    let mut px = (x - camera_x) * 24 + 4;
    let mut py = (y - camera_y) * 24;
    if pose < 2 {
        py = if py - 18 >= 0 { py - 18 } else { py + 5 };
        px = if px + 108 > 319 { px - 86 } else { px + 28 };
    } else {
        py = if py + 37 > 199 { py + 5 } else { py + 22 };
        px = if px - 86 < 0 { px + 28 } else { px - 88 };
    }
    (px, py)
}

/// `0x1E739` 逐欄選的 FDOTHER #5 cell。
pub(crate) fn native_abbreviated_bar_cells(len: i64) -> Vec<i64> {
    let mut cells = Vec::with_capacity(71);
    if len > 0 {
        cells.push(0x17);
        cells.extend(std::iter::repeat_n(0x18, (len - 1) as usize));
        cells.push(0x19);
        if len >= 70 {
            return cells;
        }
        cells.extend(std::iter::repeat_n(0x1d, (69 - len) as usize));
        cells.push(0x1e);
        return cells;
    }
    cells.extend(std::iter::repeat_n(0x1d, 69));
    cells.push(0x1e);
    cells
}

/// `0x1E7F6` 的血條長度；HP<=0 時不畫。
pub(crate) fn native_abbreviated_unit_bar_len(hp: i64, max_hp: i64) -> Option<i64> {
    (hp > 0 && max_hp > 0).then(|| hp * 69 / max_hp + 1)
}

/// 簡略鏈額外需要的分離素材：FDOTHER #5 raw cell `0x17..0x1E` 與 FDOTHER #64 音效庫。
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeAIAbbreviatedPhysicalAssets {
    pub(crate) bar_cells: BTreeMap<i64, fdother::RawCell>,
    pub(crate) sounds: BTreeMap<i64, Vec<u8>>,
}

impl NativeAIAbbreviatedPhysicalAssets {
    pub(crate) fn validate(&self) -> Result<()> {
        for index in 0x17..=0x1e {
            if !self.bar_cells.get(&index).is_some_and(|c| c.width == 1 && c.height == 5 && c.pixels.len() == 5) {
                return Err(game_err!("native abbreviated physical: FDOTHER #5 raw cell {index:#x} is not 1x5"));
            }
        }
        for index in 0..SOUND_COUNT {
            if self.sounds.get(&index).is_none_or(Vec::is_empty) {
                return Err(game_err!("native abbreviated physical: FDOTHER #64 sub{index} unavailable"));
            }
        }
        Ok(())
    }
}

/// 從分離素材包載入（`ui/fdother_005_item_panel` 的 raw cell 23..30 與 `sfx/FDOTHER_064`）。
pub(crate) fn load_native_ai_abbreviated_physical_assets() -> Result<NativeAIAbbreviatedPhysicalAssets> {
    let panel = fdother::load_separated_item_panel_entries(separated_asset_path("ui"))
        .map_err(|e| GameError::from(e).wrap("native abbreviated physical: FDOTHER #5 raw cells: "))?;
    let bar_cells = (0x17..=0x1e).filter_map(|i| panel.raw.get(&i).map(|c| (i, c.clone()))).collect();
    let sounds = decode_separated_sound_bank(64).map_err(|e| e.wrap("native abbreviated physical: "))?;
    let assets = NativeAIAbbreviatedPhysicalAssets { bar_cells, sounds };
    assets.validate()?;
    Ok(assets)
}

/// 一個呈現步驟：從 `start_ms` 起顯示 `frames[frame]` 與 `dacs[dac]`，進入時發出 `sounds`。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeAIAbbreviatedPhysicalStep {
    pub(crate) frame: usize,
    pub(crate) dac: usize,
    pub(crate) start_ms: i64,
    pub(crate) sounds: Vec<i64>,
}

/// 預先算好的整段畫面。原版每個 `delay(ms)` 對應一個步驟；兩次 delay 之間的寫入不會被看到。
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeAIAbbreviatedPhysicalProgram {
    pub(crate) frames: Vec<Vec<u8>>,
    pub(crate) dacs: Vec<Vec<u8>>,
    pub(crate) steps: Vec<NativeAIAbbreviatedPhysicalStep>,
    pub(crate) total_ms: i64,
    vga: Vec<u8>,
    dac: Vec<u8>,
    pending_sounds: Vec<i64>,
}

impl NativeAIAbbreviatedPhysicalProgram {
    fn new(vga: Vec<u8>, dac: Vec<u8>) -> Self {
        NativeAIAbbreviatedPhysicalProgram { vga, dac, ..Default::default() }
    }

    /// 以目前的 VGA 與 DAC 開一個步驟，停留 `hold_ms`（原版 `delay(hold_ms)`）。
    fn present(&mut self, hold_ms: i64) {
        if self.frames.last() != Some(&self.vga) {
            self.frames.push(self.vga.clone());
        }
        if self.dacs.last() != Some(&self.dac) {
            self.dacs.push(self.dac.clone());
        }
        self.steps.push(NativeAIAbbreviatedPhysicalStep {
            frame: self.frames.len() - 1,
            dac: self.dacs.len() - 1,
            start_ms: self.total_ms,
            sounds: std::mem::take(&mut self.pending_sounds),
        });
        self.total_ms += hold_ms;
    }
}

/// 執行中的簡略演出。`tick` 以 60 Hz 計，畫過才推進。
#[derive(Default)]
pub(crate) struct NativeAIAbbreviatedPhysicalJob {
    pub(crate) actor: UnitIdx,
    pub(crate) target: UnitIdx,
    pub(crate) program: NativeAIAbbreviatedPhysicalProgram,
    pub(crate) sounds: BTreeMap<i64, Vec<u8>>,
    pub(crate) tick: i64,
    pub(crate) step: usize,
    pub(crate) emitted: usize,
    pub(crate) drawn: bool,
    pub(crate) after: Option<Box<dyn FnOnce(&mut Game) + Send>>,
}

impl NativeAIAbbreviatedPhysicalJob {
    fn start_tick(ms: i64) -> i64 {
        ms * 60 / 1000
    }

    pub(crate) fn end_tick(&self) -> i64 {
        ((self.program.total_ms * 60 + 999) / 1000).max(1)
    }

    /// 前進到 `tick` 時應顯示的最後一個步驟。
    fn advance_to(&mut self, tick: i64) {
        while self.step + 1 < self.program.steps.len()
            && Self::start_tick(self.program.steps[self.step + 1].start_ms) <= tick
        {
            self.step += 1;
        }
    }

    /// 取出已進入、還沒發出的音效（同一個 tick 內略過顯示的步驟也照序發出）。
    fn take_sounds(&mut self) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        while self.emitted <= self.step && self.emitted < self.program.steps.len() {
            for cue in &self.program.steps[self.emitted].sounds {
                if let Some(bytes) = self.sounds.get(cue) {
                    out.push(bytes.clone());
                }
            }
            self.emitted += 1;
        }
        out
    }

    /// 章重播比對用：把整段預算畫面寫到 `dir`（`steps.json`、`frames.bin`、`dacs.bin`）。
    #[cfg(test)]
    pub(crate) fn write_dump(
        &self,
        dir: &std::path::Path,
        units: &[battle::Unit],
        start_state: serde_json::Value,
    ) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("frames.bin"), self.program.frames.concat())?;
        std::fs::write(dir.join("dacs.bin"), self.program.dacs.concat())?;
        let unit = |i: UnitIdx| {
            let u = &units[i];
            serde_json::json!({"index": i, "x": u.x, "y": u.y, "hp": u.hp, "max_hp": u.max_hp})
        };
        let steps: Vec<_> = self
            .program
            .steps
            .iter()
            .map(|s| serde_json::json!({"frame": s.frame, "dac": s.dac, "start_ms": s.start_ms, "sounds": s.sounds}))
            .collect();
        let meta = serde_json::json!({
            "actor_after": unit(self.actor),
            "target_after": unit(self.target),
            "total_ms": self.program.total_ms,
            "start_state": start_state,
            "steps": steps,
        });
        std::fs::write(dir.join("steps.json"), serde_json::to_vec_pretty(&meta).map_err(std::io::Error::other)?)
    }

    pub(crate) fn current(&self) -> Option<(&[u8], &[u8])> {
        let step = self.program.steps.get(self.step)?;
        let frame = self.program.frames.get(step.frame).filter(|f| f.len() as i64 == VGA_SIZE)?;
        let dac = self.program.dacs.get(step.dac).filter(|d| d.len() == 256 * 3)?;
        Some((frame, dac))
    }
}

/// 存底後透明畫上的矩形（`0x15F0E`），`0x15E71` 以它還原。
struct SavedRect {
    offset: i64,
    width: i64,
    height: i64,
    pitch: i64,
    pixels: Vec<u8>,
}

fn rect_inside(len: i64, pitch: i64, offset: i64, width: i64, height: i64) -> bool {
    width > 0 && height > 0 && offset >= 0 && offset + (height - 1) * pitch + width <= len
}

/// `0x4E85B`：LMI1 高位連續段解碼後，調色盤索引 0 透明。目的端以線性位址計算。
fn draw_transparent(dst: &mut [u8], pitch: i64, offset: i64, entry: &fdother::LMI1Entry) -> Result<()> {
    if entry.pixels.len() as i64 != entry.width * entry.height
        || !rect_inside(dst.len() as i64, pitch, offset, entry.width, entry.height)
    {
        return Err(game_err!(
            "native abbreviated physical: {}x{} cell at offset {offset} is outside the surface",
            entry.width,
            entry.height
        ));
    }
    for row in 0..entry.height {
        for col in 0..entry.width {
            let v = entry.pixels[(row * entry.width + col) as usize];
            if v != 0 {
                dst[(offset + row * pitch + col) as usize] = v;
            }
        }
    }
    Ok(())
}

fn save_and_draw(dst: &mut [u8], pitch: i64, x: i64, y: i64, entry: &fdother::LMI1Entry) -> Result<SavedRect> {
    let offset = y * pitch + x;
    if !rect_inside(dst.len() as i64, pitch, offset, entry.width, entry.height) {
        return Err(game_err!("native abbreviated physical: cell at ({x},{y}) is outside VGA"));
    }
    let mut pixels = Vec::with_capacity((entry.width * entry.height) as usize);
    for row in 0..entry.height {
        let start = (offset + row * pitch) as usize;
        pixels.extend_from_slice(&dst[start..start + entry.width as usize]);
    }
    draw_transparent(dst, pitch, offset, entry)?;
    Ok(SavedRect { offset, width: entry.width, height: entry.height, pitch, pixels })
}

fn restore(dst: &mut [u8], saved: &SavedRect) {
    for row in 0..saved.height {
        let start = (saved.offset + row * saved.pitch) as usize;
        let src = (row * saved.width) as usize;
        dst[start..start + saved.width as usize].copy_from_slice(&saved.pixels[src..src + saved.width as usize]);
    }
}

/// `0x1E739`：每欄以 `0x1685C`→`0x4E9BB` 原樣複製一個 1×5 cell，不透明。
fn draw_bar(dst: &mut [u8], pitch: i64, offset: i64, len: i64, cells: &BTreeMap<i64, fdother::RawCell>) -> Result<()> {
    let columns = native_abbreviated_bar_cells(len);
    if !rect_inside(dst.len() as i64, pitch, offset, columns.len() as i64, 5) {
        return Err(game_err!("native abbreviated physical: HP bar at offset {offset} is outside the surface"));
    }
    for (col, index) in columns.iter().enumerate() {
        let cell = cells
            .get(index)
            .filter(|c| c.pixels.len() == 5)
            .ok_or_else(|| game_err!("native abbreviated physical: FDOTHER #5 raw cell {index:#x} unavailable"))?;
        for row in 0..5 {
            dst[(offset + row * pitch + col as i64) as usize] = cell.pixels[row as usize];
        }
    }
    Ok(())
}

/// `0x1E7F6(base,pitch,單位,框)`：HP>0 時在框位 `(x+7,y+6)` 畫血條。
fn draw_unit_bar(
    dst: &mut [u8],
    pitch: i64,
    origin: i64,
    hp: i64,
    max_hp: i64,
    panel: (i64, i64),
    cells: &BTreeMap<i64, fdother::RawCell>,
) -> Result<()> {
    if max_hp <= 0 {
        return Err(game_err!("native abbreviated physical: unit MaxHP is {max_hp}"));
    }
    let Some(len) = native_abbreviated_unit_bar_len(hp, max_hp) else {
        return Ok(());
    };
    draw_bar(dst, pitch, origin + (panel.1 + 6) * pitch + panel.0 + 7, len, cells)
}

/// `0x1DA16` 要的單位欄位（記錄 `+0/+1/+2/+3/+4`）。
#[derive(Debug, Clone, Copy)]
struct SpriteUnit {
    x: i64,
    y: i64,
    slot: i64,
    pose: i64,
    motion: i64,
}

/// 畫單位到 VGA 的 `0x1DA16(0xA0504,0x140,單位,mode)`。模式 2 以剪影色填 mask，模式 0 寫原始像素。
/// 週期依 `+4` 選 idle 或 moving、3 映成 1，不看 `+0x26`。VGA 範圍外的寫入丟棄。
fn draw_unit_sprite_vga(
    vga: &mut [u8],
    bank: &fdicon::Bank,
    cache: &fdicon::NativeSelectorCache,
    cycles: fdicon::NativeMapSpriteCycleState,
    camera: (i64, i64),
    unit: SpriteUnit,
    silhouette: bool,
) -> Result<()> {
    let cycle = fdicon::native_frame_index(unit.motion, false, cycles.idle, cycles.moving)
        .map_err(|e| GameError::from(e).wrap("native abbreviated physical: FDICON cycle: "))?;
    let sprite = bank
        .sprite_for_native_slot(cache, unit.slot, unit.pose, cycle)
        .map_err(|e| GameError::from(e).wrap("native abbreviated physical: FDICON selector: "))?;
    let step = [4 * VGA_PITCH, -4, -4 * VGA_PITCH, 4][unit.pose as usize];
    let offset = SPRITE_VGA_BASE - VGA_PITCH * 6
        + (unit.y - camera.1) * VGA_PITCH * 24
        + (unit.x - camera.0) * 24
        + unit.motion * step;
    let size = fdicon::NATIVE_SIZE;
    if sprite.pixels.len() as i64 != size * size || sprite.mask.len() != sprite.pixels.len() {
        return Err(game_err!("native abbreviated physical: FDICON sprite is incomplete"));
    }
    for row in 0..size {
        for col in 0..size {
            let i = (row * size + col) as usize;
            if sprite.mask[i] == 0 {
                continue;
            }
            let d = offset + row * VGA_PITCH + col;
            if (0..VGA_SIZE).contains(&d) {
                vga[d as usize] = if silhouette { SILHOUETTE_INDEX } else { sprite.pixels[i] };
            }
        }
    }
    Ok(())
}

/// 一次 `0x1E856` 呼叫的輸入。
struct StrikeSide<'a> {
    effect: u8,
    target: SpriteUnit,
    hp: i64,
    max_hp: i64,
    panel: (i64, i64),
    strikes: &'a [battle::NativePhysicalStrike],
}

/// 共用的繪圖素材。
struct DrawContext<'a> {
    fdother6: &'a [fdother::LMI1Entry],
    bank: &'a fdicon::Bank,
    cache: &'a fdicon::NativeSelectorCache,
    cycles: fdicon::NativeMapSpriteCycleState,
    camera: (i64, i64),
    bar_cells: &'a BTreeMap<i64, fdother::RawCell>,
    baseline_dac: &'a [u8],
}

impl DrawContext<'_> {
    fn cell(&self, index: usize) -> Result<&fdother::LMI1Entry> {
        self.fdother6
            .get(index)
            .ok_or_else(|| game_err!("native abbreviated physical: FDOTHER #6 cell {index:#x} unavailable"))
    }

    /// `0x1ECC7` 的兩段閃色：先設 `first`，20／40／20 毫秒後回到基準。
    fn flash(&self, program: &mut NativeAIAbbreviatedPhysicalProgram, first: &[u8]) {
        program.dac = first.to_vec();
        program.present(20);
        program.dac = self.baseline_dac.to_vec();
        program.present(40);
        program.dac = first.to_vec();
        program.present(20);
        program.dac = self.baseline_dac.to_vec();
    }

    /// `0x1E856(揮擊者,目標,框)`：每擊閃色、命中特效、血條遞減。
    fn strikes(&self, program: &mut NativeAIAbbreviatedPhysicalProgram, side: StrikeSide<'_>) -> Result<()> {
        let sequence = native_abbreviated_hit_sequence(side.effect)
            .ok_or_else(|| game_err!("native abbreviated physical: weapon record +0 is {}", side.effect))?;
        if side.max_hp <= 0 {
            return Err(game_err!("native abbreviated physical: target MaxHP is {}", side.max_hp));
        }
        let status = vec![STATUS_FLASH_RGB; 256].concat();
        let mut crit = vec![0; 256 * 3];
        fdother::apply_vga_palette_delta(&mut crit, self.baseline_dac, 0, 255, CRIT_FLASH_DELTA)
            .map_err(|e| GameError::from(e).wrap("native abbreviated physical: crit flash: "))?;
        let effect_x = (side.target.x - self.camera.0) * 24 + 4;
        let effect_y = (side.target.y - self.camera.1) * 24;
        let bar_offset = (side.panel.1 + 6) * VGA_PITCH + side.panel.0 + 7;
        let mut hp = side.hp;
        for strike in side.strikes {
            let roll = &strike.roll;
            let start = hp * 70 / side.max_hp;
            if roll.status {
                self.flash(program, &status);
            }
            if !roll.missed && roll.crit {
                self.flash(program, &crit);
            }
            for k in 0..sequence[0] as usize {
                let (cell, sound) = (sequence[1 + 2 * k] as usize, sequence[2 + 2 * k]);
                if sound != 0xff {
                    program.pending_sounds.push(if roll.missed { MISS_SOUND } else { i64::from(sound) });
                }
                if !roll.missed && k < 2 {
                    draw_unit_sprite_vga(
                        &mut program.vga,
                        self.bank,
                        self.cache,
                        self.cycles,
                        self.camera,
                        side.target,
                        k == 0,
                    )?;
                }
                let saved = save_and_draw(&mut program.vga, VGA_PITCH, effect_x, effect_y, self.cell(cell)?)?;
                program.present(80);
                restore(&mut program.vga, &saved);
            }
            hp = strike.defender_hp;
            let target = hp * 69 / side.max_hp + 1;
            let mut cur = start;
            while cur >= target {
                draw_bar(&mut program.vga, VGA_PITCH, bar_offset, cur, self.bar_cells)?;
                program.present(8);
                cur -= 1;
            }
        }
        Ok(())
    }
}

/// 交易前算好的簡略演出輸入。
struct AbbreviatedPlan<'a> {
    actor: UnitIdx,
    target: UnitIdx,
    eligible: bool,
    actor_effect: u8,
    target_effect: Option<u8>,
    result: &'a battle::NativePhysicalAttackResult,
    hud: indexedmap::NativeMapHUDInput,
    aux_phase: i64,
}

fn sprite_unit(unit: &battle::Unit, pose: i64) -> Result<SpriteUnit> {
    let (entry, ok) = unit.native_unit_layer_entry();
    if !ok {
        return Err(game_err!("native abbreviated physical: unit lacks FDICON provenance"));
    }
    Ok(SpriteUnit { x: entry.x, y: entry.y, slot: entry.slot, pose, motion: entry.motion_offset })
}

impl Game {
    /// 系統設定關閉戰鬥演出時的敵方物理（#335）。先在候選狀態結算並算好整段畫面，再進正式結算交易；
    /// 成功時回傳結算結果，演出結束後執行 `after`。失敗時戰場、亂數與姿勢都不變（範圍旗標還原）。
    pub(crate) fn begin_native_ai_abbreviated_physical(
        &mut self,
        actor: UnitIdx,
        target: UnitIdx,
        after: Box<dyn FnOnce(&mut Game) + Send>,
    ) -> Result<battle::NativePhysicalAttackResult> {
        if self.native_ai_abbreviated_physical.is_some() {
            return Err(game_err!("native abbreviated physical: presentation already active"));
        }
        if self.current_native_system_options().full_presentation_enabled() {
            return Err(game_err!("native abbreviated physical: battle presentation is enabled"));
        }
        let assets = self.native_ai_abbreviated_physical_assets()?;
        let Some(st) = self.st.as_ref() else {
            return Err(game_err!("native abbreviated physical: battle state unavailable"));
        };
        if actor >= st.units.len() || target >= st.units.len() || actor == target {
            return Err(game_err!("native abbreviated physical: actor or target unavailable"));
        }
        if !st.units[actor].alive() || !st.units[target].alive() {
            return Err(game_err!("native abbreviated physical: actor or target is not alive"));
        }
        if self.rng.is_none() {
            return Err(game_err!("native abbreviated physical: RNG unavailable"));
        }
        let eligible = st.native_physical_counterattack_eligible(Some(actor), Some(target));
        let effect = |unit: UnitIdx| {
            st.native_equipped_weapon_record_byte0(Some(unit))
                .filter(|&b| native_abbreviated_hit_sequence(b).is_some())
                .ok_or_else(|| game_err!("native abbreviated physical: unit {unit} weapon record +0 is not in 0..20"))
        };
        let actor_effect = effect(actor)?;
        let target_effect = if eligible { Some(effect(target)?) } else { None };

        let st = self.st.as_mut().unwrap();
        let (before_range, before_has) = (st.native_map_range_mode, st.has_native_map_range_mode_state);
        let restore_range = move |g: &mut Game| {
            if let Some(st) = g.st.as_mut() {
                st.native_map_range_mode = before_range;
                st.has_native_map_range_mode_state = before_has;
            }
        };
        // 0x1F04A(攻,守) 已由呼叫端做；[0x51A83]=0 → 0x11CAC(0)。
        st.native_map_range_mode = 0;
        st.has_native_map_range_mode_state = true;
        if let Err(err) = self.compose_native_map_frame() {
            restore_range(self);
            return Err(err.wrap("native abbreviated physical: start frame: "));
        }
        let (hud, hud_ok) = self.native_map_hud_input();
        let (raw_tick, clock_ok) = self.native_map_clock.current();
        if !hud_ok || !clock_ok {
            restore_range(self);
            return Err(game_err!("native abbreviated physical: map HUD or clock state unavailable"));
        }
        let aux_phase = match self.native_chapter_aux_phase_override {
            Some(phase) => phase & 15,
            None => raw_tick.rem_euclid(16),
        };
        // 預演只為了先排好畫面，不能有副作用。成長擲骰觀察者（對拍重播的 `0x1E54A` 收據佇列）
        // 每呼叫一次就前進一筆；預演留著它，正式結算會拿到下一筆。揮擊在兩段交鋒內算完，
        // 成長擲骰在最後（`0x1E292`），所以拿掉觀察者不影響畫面要用的欄位。
        let mut candidate = self.st.as_ref().unwrap().clone();
        candidate.native_growth_roll_observer = None;
        let mut rng = self.rng.clone().unwrap();
        let planned = match candidate.attack_native_physical_with_experience_rule(
            Some(actor),
            Some(target),
            self.native_rng_state,
            Some(&mut rng),
            battle::NativePhysicalStrikeRule::Abbreviated,
        ) {
            Ok(result) => result,
            Err(err) => {
                restore_range(self);
                return Err(GameError::from(err).wrap("native abbreviated physical: "));
            }
        };
        let plan =
            AbbreviatedPlan { actor, target, eligible, actor_effect, target_effect, result: &planned, hud, aux_phase };
        let program = match self.build_native_ai_abbreviated_physical_program(&plan, &assets) {
            Ok(program) => program,
            Err(err) => {
                restore_range(self);
                return Err(err);
            }
        };
        let result = match self.resolve_physical_attack_with_rule(
            Some(actor),
            Some(target),
            battle::NativePhysicalStrikeRule::Abbreviated,
        ) {
            Ok(result) => result,
            Err(err) => {
                restore_range(self);
                return Err(err);
            }
        };
        if !native_abbreviated_presentation_matches(&result, &planned) {
            return Err(game_err!("native abbreviated physical: resolution differs from the prepared presentation"));
        }
        // 0x11CAC(0) 之後 [0x51A83]=1。
        let st = self.st.as_mut().unwrap();
        st.native_map_range_mode = 1;
        st.has_native_map_range_mode_state = true;
        self.native_ai_abbreviated_physical = Some(NativeAIAbbreviatedPhysicalJob {
            actor,
            target,
            program,
            sounds: assets.sounds.clone(),
            after: Some(after),
            ..Default::default()
        });
        self.emit_native_ai_abbreviated_physical_sounds();
        Ok(result)
    }

    /// 兩條敵方物理路徑（`0x1548E` 一般與模式 11）共用的入口。照完整路徑聚焦游標，`0x1F04A(攻,守)`
    /// 轉向後交給 [`Game::begin_native_ai_abbreviated_physical`]。開始失敗時還原攻方姿勢並停下敵方回合。
    pub(crate) fn execute_native_ai_abbreviated_physical(
        &mut self,
        actor: UnitIdx,
        target: UnitIdx,
        path_len: usize,
        finish: Box<dyn FnOnce(&mut Game) + Send>,
    ) {
        let (ax, ay, tx, ty) = {
            let units = &self.st.as_ref().unwrap().units;
            (units[actor].x, units[actor].y, units[target].x, units[target].y)
        };
        // 0x154AD 聚焦自己在 0x14B78 移動之前；有走路時呼叫端已在原位聚焦過。
        if path_len < 2 {
            self.ai_focus_cursor(ax, ay);
        }
        self.ai_focus_cursor(tx, ty);
        let st = self.st.as_mut().unwrap();
        let prior_pose = st.units[actor].dir;
        st.units[actor].set_map_pose(dir_toward(ax, ay, tx, ty));
        let result = match self.begin_native_ai_abbreviated_physical(actor, target, finish) {
            Ok(result) => result,
            Err(err) => {
                if self.native_ai_abbreviated_physical.is_none()
                    && let Some(st) = self.st.as_mut()
                {
                    st.units[actor].set_map_pose(prior_pose);
                }
                self.native_ai_abbreviated_physical = None;
                self.load_err = format!("敵方物理簡略演出：{}", err.message());
                self.ai_busy = false;
                return;
            }
        };
        self.award_death_reward(Some(target), Some(actor));
        // 反擊打倒攻方時，0x1562F 0x1B6B7 → 0x1AA1D 把掉落給被打的單位（與完整路徑共用 0x15627 收尾）。
        self.award_death_reward(Some(actor), Some(target));
        let units = &self.st.as_ref().unwrap().units;
        let message = match player_physical_attack_message(
            self.locale_catalog.as_ref(),
            Some(&units[actor]),
            Some(&units[target]),
            &result.attack,
        ) {
            Ok(message) => message,
            Err(err) => {
                self.native_ai_abbreviated_physical = None;
                self.load_err = format!("敵方物理簡略演出 locale：{}", err.message());
                self.ai_busy = false;
                return;
            }
        };
        self.publish_physical_attack_message(&message);
        self.check_result();
    }

    /// 簡略鏈素材只載入一次。
    pub(crate) fn native_ai_abbreviated_physical_assets(&mut self) -> Result<Arc<NativeAIAbbreviatedPhysicalAssets>> {
        if let Some(assets) = &self.native_ai_abbreviated_physical_assets {
            return Ok(Arc::clone(assets));
        }
        let assets = Arc::new(load_native_ai_abbreviated_physical_assets()?);
        self.native_ai_abbreviated_physical_assets = Some(Arc::clone(&assets));
        Ok(assets)
    }

    /// 以目前（`0x11CAC(0)` 之後、交易之前）的戰場與候選結算算出整段畫面。
    fn build_native_ai_abbreviated_physical_program(
        &self,
        plan: &AbbreviatedPlan<'_>,
        assets: &NativeAIAbbreviatedPhysicalAssets,
    ) -> Result<NativeAIAbbreviatedPhysicalProgram> {
        let (Some(st), Some(map_assets)) = (self.st.as_ref(), self.native_map_assets.as_ref()) else {
            return Err(game_err!("native abbreviated physical: map assets unavailable"));
        };
        let (Some(bank), Some(cache)) = (map_assets.units.as_ref(), st.native_map_selector_cache.as_ref()) else {
            return Err(game_err!("native abbreviated physical: FDICON bank or selector cache unavailable"));
        };
        if self.native_map_vga.len() as i64 != VGA_SIZE
            || self.native_map_dac.len() != 256 * 3
            || map_assets.palette_dac.len() != 256 * 3
        {
            return Err(game_err!("native abbreviated physical: indexed buffers are incomplete"));
        }
        let roster = st
            .native_map_frame_roster()
            .map_err(|e| GameError::from(e).wrap("native abbreviated physical: frame roster: "))?;
        let view = st.native_map_view_state;
        let camera = (view.camera_x, view.camera_y);
        let (a, t) = (&st.units[plan.actor], &st.units[plan.target]);
        let a_sprite = sprite_unit(a, 0)?;
        let t_sprite = sprite_unit(t, 0)?;
        for unit in [a_sprite, t_sprite] {
            if !(camera.0..=camera.0 + 12).contains(&unit.x) || !(camera.1..=camera.1 + 7).contains(&unit.y) {
                return Err(game_err!("native abbreviated physical: unit ({},{}) is outside the view", unit.x, unit.y));
            }
        }
        let (a_entry, _) = a.native_unit_layer_entry();
        let (t_entry, _) = t.native_unit_layer_entry();
        let actor_pose = a_entry.pose;
        // 可反擊時 0x1F04A(守,攻)，不重繪；守方框以這個姿勢計算。
        let target_pose =
            if plan.eligible { dir_toward(t_sprite.x, t_sprite.y, a_sprite.x, a_sprite.y) } else { t_entry.pose };
        let target_panel = native_abbreviated_panel_position(t_sprite.x, t_sprite.y, camera.0, camera.1, target_pose);
        let actor_panel = plan
            .eligible
            .then(|| native_abbreviated_panel_position(a_sprite.x, a_sprite.y, camera.0, camera.1, actor_pose));
        let ctx = DrawContext {
            fdother6: &map_assets.fdother6,
            bank,
            cache,
            cycles: roster.cycles,
            camera,
            bar_cells: &assets.bar_cells,
            baseline_dac: &map_assets.palette_dac,
        };
        let mut program =
            NativeAIAbbreviatedPhysicalProgram::new(self.native_map_vga.clone(), self.native_map_dac.clone());
        program.present(0);
        // 0x1EB05 開框。
        for i in 0..PANEL_CELL_COUNT {
            let cell = ctx.cell(PANEL_FIRST_CELL + i)?;
            let saved_target = save_and_draw(&mut program.vga, VGA_PITCH, target_panel.0, target_panel.1, cell)?;
            let saved_actor =
                actor_panel.map(|p| save_and_draw(&mut program.vga, VGA_PITCH, p.0, p.1, cell)).transpose()?;
            program.present(25);
            if i + 1 < PANEL_CELL_COUNT {
                restore(&mut program.vga, &saved_target);
                if let Some(saved) = &saved_actor {
                    restore(&mut program.vga, saved);
                }
            }
        }
        // 0x1E7F6 以攻擊前 HP 畫血條。
        draw_unit_bar(&mut program.vga, VGA_PITCH, 0, t.hp, t.max_hp, target_panel, ctx.bar_cells)?;
        if let Some(panel) = actor_panel {
            draw_unit_bar(&mut program.vga, VGA_PITCH, 0, a.hp, a.max_hp, panel, ctx.bar_cells)?;
        }
        // 0x134E4：全部姿勢歸零、delay(20)，不重繪。
        program.present(20);
        ctx.strikes(
            &mut program,
            StrikeSide {
                effect: plan.actor_effect,
                target: t_sprite,
                hp: t.hp,
                max_hp: t.max_hp,
                panel: target_panel,
                strikes: &plan.result.attack_strikes,
            },
        )?;
        if plan.result.counter.is_some() {
            let (Some(actor_panel), Some(target_effect)) = (actor_panel, plan.target_effect) else {
                return Err(game_err!("native abbreviated physical: counter without 0x1F0DC eligibility"));
            };
            let actor_face = dir_toward(a_sprite.x, a_sprite.y, t_sprite.x, t_sprite.y);
            let target_face = dir_toward(t_sprite.x, t_sprite.y, a_sprite.x, a_sprite.y);
            let mut mid_state = st.clone();
            for unit in &mut mid_state.units {
                if unit.has_native_map_presentation {
                    unit.set_map_pose(0);
                }
            }
            mid_state.units[plan.actor].set_map_pose(actor_face);
            mid_state.units[plan.target].set_map_pose(target_face);
            let target_hp = plan.result.attack_strikes.last().map_or(t.hp, |s| s.defender_hp);
            program.vga = self.native_ai_abbreviated_mid_redraw(
                &mid_state,
                plan,
                &program.vga,
                (target_panel, target_hp, t.max_hp),
                (actor_panel, a.hp, a.max_hp),
                &ctx,
            )?;
            program.present(0);
            ctx.strikes(
                &mut program,
                StrikeSide {
                    effect: target_effect,
                    target: SpriteUnit { pose: actor_face, ..a_sprite },
                    hp: a.hp,
                    max_hp: a.max_hp,
                    panel: actor_panel,
                    strikes: &plan.result.counter_strikes,
                },
            )?;
        }
        // 0x15627 收尾的 0x134E4：delay(20)。
        program.present(20);
        Ok(program)
    }

    /// `0x1E611`：工作緩衝上重畫 13×8 地形與單位（等同走行重繪），畫框與血條，再搬 312×192 到 VGA (4,4)。
    fn native_ai_abbreviated_mid_redraw(
        &self,
        state: &battle::State,
        plan: &AbbreviatedPlan<'_>,
        vga: &[u8],
        target_bar: ((i64, i64), i64, i64),
        actor_bar: ((i64, i64), i64, i64),
        ctx: &DrawContext<'_>,
    ) -> Result<Vec<u8>> {
        let mut work = self.native_map_work.clone();
        if work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE {
            return Err(game_err!("native abbreviated physical: work buffer is incomplete"));
        }
        let mut scratch = vga.to_vec();
        let input = build_native_map_frame_input(
            self.native_map_assets.as_ref(),
            self.m.as_ref(),
            Some(state),
            NativeMapFrameRuntime { hud: plan.hud, chapter_aux_phase: plan.aux_phase },
        )
        .map_err(|e| e.wrap("native abbreviated physical: 0x1E611 input: "))?;
        indexedmap::compose_native_step_frame(&mut work, &mut scratch, &input.frame)
            .map_err(|e| GameError::from(e).wrap("native abbreviated physical: 0x1E611 redraw: "))?;
        let steady = ctx.cell(PANEL_STEADY_CELL)?;
        let (panel, hp, max_hp) = target_bar;
        draw_transparent(&mut work, WORK_PITCH, WORK_VIEWPORT + (panel.1 - 4) * WORK_PITCH + panel.0 - 4, steady)?;
        draw_bar(
            &mut work,
            WORK_PITCH,
            WORK_VIEWPORT + (panel.1 + 2) * WORK_PITCH + panel.0 + 3,
            MID_REDRAW_BASE_BAR,
            ctx.bar_cells,
        )?;
        draw_unit_bar(&mut work, WORK_PITCH, WORK_VGA_ORIGIN, hp, max_hp, panel, ctx.bar_cells)?;
        let (panel, hp, max_hp) = actor_bar;
        draw_transparent(&mut work, WORK_PITCH, WORK_VIEWPORT + (panel.1 - 4) * WORK_PITCH + panel.0 - 4, steady)?;
        draw_unit_bar(&mut work, WORK_PITCH, WORK_VGA_ORIGIN, hp, max_hp, panel, ctx.bar_cells)?;
        native_ai_idle_recovery_viewport(&work, vga)
    }

    fn emit_native_ai_abbreviated_physical_sounds(&mut self) {
        let Some(job) = self.native_ai_abbreviated_physical.as_mut() else {
            return;
        };
        for bytes in job.take_sounds() {
            self.play_native_physical_sound(&bytes);
        }
    }

    /// 每畫過一幀前進一個 60 Hz tick；到總長度就收尾。
    pub(crate) fn step_native_ai_abbreviated_physical(&mut self) {
        let Some(job) = self.native_ai_abbreviated_physical.as_mut() else {
            return;
        };
        if !job.drawn {
            return;
        }
        job.drawn = false;
        job.tick += 1;
        if job.tick >= job.end_tick() {
            self.finish_native_ai_abbreviated_physical();
            return;
        }
        let tick = job.tick;
        job.advance_to(tick);
        self.emit_native_ai_abbreviated_physical_sounds();
    }

    /// 進 `0x15627` 收尾：VGA 與 DAC 停在最後一個步驟，姿勢歸零（`0x134E4`），再接呼叫端的續行。
    fn finish_native_ai_abbreviated_physical(&mut self) {
        let Some(mut job) = self.native_ai_abbreviated_physical.take() else {
            return;
        };
        if let Some(step) = job.program.steps.last() {
            if let Some(frame) = job.program.frames.get(step.frame) {
                self.native_map_vga.clone_from(frame);
            }
            if let Some(dac) = job.program.dacs.get(step.dac) {
                self.native_map_dac.clone_from(dac);
            }
        }
        self.reset_all_native_map_poses();
        if let Some(after) = job.after.take() {
            after(self);
        }
    }

    /// 畫不出來時（交易已完成）停在這裡，不執行續行。
    pub(crate) fn cancel_native_ai_abbreviated_physical(&mut self, message: &str) {
        self.native_ai_abbreviated_physical = None;
        self.load_err = message.to_string();
        self.ai_busy = false;
    }

    /// 呈現回報：目前步驟的畫面與 DAC 都完整時設 `drawn`。
    pub(crate) fn acknowledge_native_ai_abbreviated_physical(&mut self) -> bool {
        let Some(job) = self.native_ai_abbreviated_physical.as_mut() else {
            return false;
        };
        let ok = job.current().is_some_and(|(_, dac)| fdother::vga_palette_from_dac(dac).is_ok());
        if ok {
            job.drawn = true;
        }
        ok
    }

    pub(crate) fn draw_native_ai_abbreviated_physical(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_ai_abbreviated_physical.as_ref() else {
            return false;
        };
        let Some((frame, dac)) = job.current() else {
            return false;
        };
        let Ok(palette) = fdother::vga_palette_from_dac(dac) else {
            return false;
        };
        let img =
            IndexedFrame { width: 320, height: 200, pix: frame.to_vec(), palette: color_palette_from_nrgba(&palette) };
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        screen.draw_image(&Picture::from_indexed(&img), &op);
        self.native_ai_abbreviated_physical.as_mut().unwrap().drawn = true;
        true
    }
}

#[cfg(test)]
#[path = "native_ai_abbreviated_physical/native_ai_abbreviated_physical_test.rs"]
mod native_ai_abbreviated_physical_test;

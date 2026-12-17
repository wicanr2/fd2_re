//! Go `remake/cmd/fd2/chapter_parity_replay_test.go`：章重播（111 章工作單元的重製側）。從同一份建構槽由正常標題
//! START 進入第一章，照原版側驅動器留下的語意動作（`actions.jsonl`）走同一組決定，每一步寫出與 oracle 同形的
//! checkpoint（單位、回合、金幣、亂數字組、節點）。
//!
//! 環境變數與 Go 相同：`FD2_PARITY_CHAPTER`、`FD2_PARITY_SLOT`、`FD2_PARITY_ORACLE_RUN`、`FD2_PARITY_OUT`、
//! `FD2_PARITY_ENTRY`、`FD2_PARITY_CAPTURE_FRAMES`。`tools/rust_parity_ch01.sh` 在 Docker 內以
//! `cargo test -- --ignored` 執行本測試。
//!
//! 只移植第一章 START、`FD2_PARITY_CAPTURE_FRAMES=0` 與第一章 38 個動作（mark、select、move、wait、attack、
//! attack_result、end_turn、force_enemy_clear、town_enter、town_save）會走到的分支；其餘停在 `todo!("R8: …")`。
//! 畫面擷取（`frame`）是 R5。

use super::*;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

// 第 27 章事件 64。對白期間逐筆驗原版亂數，不能將對白結束值灌回遊戲。
fn verify_dialogue_rng_calls(calls: &[serde_json::Value], death: &serde_json::Value, end: &serde_json::Value) {
    let first = calls.first().expect("缺死亡入口");
    let last = calls.iter().position(|row| row["eip"] == "0x35927").expect("缺對白返回");
    for (actual, expected) in [(first, death), (&calls[last], end)] {
        for key in ["step", "control_seq", "eip", "rng_word"] {
            assert_eq!(actual[key], expected[key], "亂數追蹤邊界 {key}");
        }
    }
    let mut word = u16::try_from(first["rng_word"].as_u64().unwrap()).unwrap();
    let mut rolls = 0;
    let mut step = first["step"].as_u64().unwrap();
    for row in &calls[1..=last] {
        let next = row["step"].as_u64().unwrap();
        assert!(next > step, "追蹤順序錯誤 {next}");
        step = next;
        assert_eq!(row["rng_word"], word, "原版亂數斷點 {step}");
        match row["eip"].as_str().unwrap() {
            "0x4E893" => {
                let expected = if rolls == 0 { "0x16C9E" } else { "0x16D6E" };
                assert_eq!(row["stack"][0], expected, "對白亂數返回位址 {step}");
                word = fd2_formats::native_rng::native_rng_step(word);
                rolls += 1;
            }
            "0x16C9E" => assert_eq!(rolls, 1),
            "0x35927" => assert_eq!(step, end["step"].as_u64().unwrap()),
            _ => panic!("未登錄的對白追蹤 {row}"),
        }
    }
    // 只約束同一份鎖血輸入的收據。實際玩家等多久就會改變呼叫次數。
    assert_eq!(rolls, 480);
    eprintln!("第 27 章對白亂數 {rolls} 次，返回時為 {word}");
}

/// Go `chapter_parity_replay_test.go:44`：`parityAction`（只解出第一章用到的欄位；其餘欄位存在時拒收的動作種類
/// 都是 R8）。
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub(crate) struct ParityAction {
    pub(crate) hp_lock: Option<Vec<ParityHPLockTarget>>,
    /// Go `parityAction.Captured`：oracle 回報的鎖血實際綁定。
    pub(crate) captured: Vec<ParityHPLockCell>,
    /// 驅動端 `end_turns_until_town`：最後一次 END 的回合。
    pub(crate) from_round: Option<i64>,
    pub(crate) preserved_indices: Vec<i64>,
    pub(crate) kind: String,
    pub(crate) seq: i64,
    pub(crate) round: i64,
    pub(crate) rng_word: Option<i64>,
    pub(crate) gold: Option<i64>,
    pub(crate) at: Vec<i64>,
    #[serde(rename = "frm")]
    pub(crate) from: Vec<i64>,
    pub(crate) to: Vec<i64>,
    pub(crate) target: Vec<i64>,
    pub(crate) index: Option<i64>,
    pub(crate) ui: String,
    #[serde(rename = "move")]
    pub(crate) r#move: String,
    #[serde(rename = "probe_index")]
    pub(crate) probe: Option<i64>,
    pub(crate) cleared: Option<i64>,
    pub(crate) gold_before: Option<i64>,
    pub(crate) gold_after: Option<i64>,
    pub(crate) slot: Option<i64>,
    pub(crate) item_id: Option<i64>,
    pub(crate) key: String,
    pub(crate) label: String,
    /// end_turn 開系統選單那個 enter 的 seq；在它之前的方向鍵是把游標推到空格。
    pub(crate) before_seq: Option<i64>,
}

/// Go `chapter_parity_replay_test.go:71`：`parityUnit`。
#[derive(Debug, Clone, Default)]
pub(crate) struct ParityUnit {
    pub(crate) group: i64,
    pub(crate) record_byte8: Option<i64>,
    pub(crate) native_index: i64,
    pub(crate) camp: i64,
    pub(crate) x: i64,
    pub(crate) y: i64,
    pub(crate) hp: i64,
    pub(crate) identity: i64,
    pub(crate) acted: i64,
    pub(crate) px: i64,
    pub(crate) py: i64,
}

/// Go `chapter_parity_replay_test.go:87`：`parityCheckpoint`。第一章章重播不寫鎖血、畫面與調色盤欄位（全是
/// `omitempty`），這裡只保留會出現的欄位；序列化照 Go `encoding/json` 的欄位順序與 `omitempty`。
#[derive(Debug, Clone, Default)]
pub(crate) struct ParityCheckpoint {
    pub(crate) index: i64,
    pub(crate) kind: String,
    pub(crate) oracle_seq: i64,
    pub(crate) node: String,
    pub(crate) ui: String,
    pub(crate) round: i64,
    pub(crate) gold: i64,
    pub(crate) rng_word: i64,
    pub(crate) rng_synced: bool,
    /// Go `[]int`；nil 寫 `null`。
    pub(crate) cursor: Option<Vec<i64>>,
    /// `omitempty`。
    pub(crate) camera: Option<Vec<i64>>,
    /// Go `[]parityUnit`；nil 寫 `null`。
    pub(crate) units: Option<Vec<ParityUnit>>,
    /// `omitempty`。
    pub(crate) note: String,
}

/// Go `encoding/json` 的字串跳脫：`"`、`\`、控制字元，另外把 `<`、`>`、`&`、U+2028、U+2029 寫成 `\uXXXX`
/// （`json.Marshal` 預設 `SetEscapeHTML(true)`）。
pub(crate) fn go_json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn go_json_ints(v: &[i64]) -> String {
    let parts: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    format!("[{}]", parts.join(","))
}

impl ParityUnit {
    fn go_json(&self) -> String {
        let mut s = String::from("{");
        if self.group != 0 {
            s += &format!("\"group\":{},", self.group);
        }
        if let Some(b) = self.record_byte8 {
            s += &format!("\"record_byte8\":{b},");
        }
        s += &format!(
            "\"native_index\":{},\"camp\":{},\"x\":{},\"y\":{},\"hp\":{},\"identity\":{},\"acted\":{},\"px\":{},\"py\":{}}}",
            self.native_index, self.camp, self.x, self.y, self.hp, self.identity, self.acted, self.px, self.py
        );
        s
    }
}

impl ParityCheckpoint {
    /// Go `json.Marshal(cp)`（`chapter_parity_replay_test.go:2322`）。
    pub(crate) fn go_json(&self) -> String {
        let mut s = format!(
            "{{\"index\":{},\"kind\":{},\"oracle_seq\":{},\"node\":{},\"ui\":{},\"round\":{},\"gold\":{},\"rng_word\":{},\"rng_synced\":{},\"cursor\":{}",
            self.index,
            go_json_string(&self.kind),
            self.oracle_seq,
            go_json_string(&self.node),
            go_json_string(&self.ui),
            self.round,
            self.gold,
            self.rng_word,
            self.rng_synced,
            self.cursor.as_deref().map_or_else(|| "null".to_string(), go_json_ints),
        );
        if let Some(camera) = self.camera.as_deref() {
            s += &format!(",\"camera\":{}", go_json_ints(camera));
        }
        s += ",\"units\":";
        match self.units.as_deref() {
            None => s += "null",
            Some(units) => {
                let parts: Vec<String> = units.iter().map(ParityUnit::go_json).collect();
                s += &format!("[{}]", parts.join(","));
            }
        }
        if !self.note.is_empty() {
            s += &format!(",\"note\":{}", go_json_string(&self.note));
        }
        s.push('}');
        s
    }
}

/// `checkpoints.jsonl` 的寫入端與計數（Go `parityReplay.log`、`index`）。AI 觀察者也會寫 divergence
/// checkpoint，所以與觀察者共用。
pub(crate) struct ParityLog {
    pub(crate) file: File,
    pub(crate) index: i64,
}

/// Go `chapter_parity_replay_test.go:609`：`parityAIEntry`。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParityAIEntry {
    pub(crate) control_seq: i64,
    pub(crate) unit: i64,
    pub(crate) rng_word: i64,
}

/// AI 觀察者的狀態（Go `aiEntries`、`aiCursor`、`aiOrderDivergences`）。
#[derive(Debug, Default)]
pub(crate) struct ParityAIState {
    pub(crate) entries: Vec<ParityAIEntry>,
    pub(crate) cursor: usize,
    pub(crate) divergences: i64,
}

/// 升級成長觀察者的狀態（Go `growthEntries`、`growthCursor`）。
#[derive(Debug, Default)]
pub(crate) struct ParityGrowthState {
    pub(crate) entries: Vec<ParityAIEntry>,
    pub(crate) cursor: usize,
}

/// Go `chapter_parity_replay_test.go:113`：`parityReplay`（第一章用到的欄位）。
pub(crate) struct ParityReplay {
    pub(crate) d: Driver,
    pub(crate) out: PathBuf,
    /// 原版側輸出目錄（checkpoint-NNNN.json）
    pub(crate) run: PathBuf,
    pub(crate) log: Arc<Mutex<ParityLog>>,
    pub(crate) battle: String,
    /// LOAD 進的城鎮（本章戰前）
    pub(crate) town: String,
    /// 戰後城鎮
    pub(crate) town_after: String,
    pub(crate) preparation_after: String,
    pub(crate) postbattle: String,
    pub(crate) battle_done: bool,
    pub(crate) ai: Arc<Mutex<ParityAIState>>,
    pub(crate) growth: Arc<Mutex<ParityGrowthState>>,
    /// 原版側 control-history.jsonl 的逐序號按鍵
    pub(crate) keys: Option<BTreeMap<i64, String>>,
    pub(crate) prev_seq: i64,
    pub(crate) keys_consumed_through: i64,
    pub(crate) rejected_attack: bool,
    pub(crate) walk_started_early: bool,
    pub(crate) stopped_before_ai: bool,
    pub(crate) skip_frames: bool,
    pub(crate) start_entry_trace: Option<JourneyTrace>,
    /// Go `parityReplay.partySelectionSeq`：`party_selection` 標記的原版序號。
    pub(crate) party_selection_seq: i64,
    /// Go `endingStoryTrace`：`ending_entry` 起的戰後故事輸入紀錄。
    pub(crate) ending_story_trace: Option<JourneyTrace>,
}

/// Go `chapter_parity_replay_test.go:1500`：`readParityPreparationControls`。選人起點之後到最終確認的
/// 每一格都要有連續序號與已知鍵，Enter 數必須等於 quota。
pub(crate) fn read_parity_preparation_controls(
    run: &Path,
    from: i64,
    to: i64,
    quota: i64,
) -> std::result::Result<Vec<String>, String> {
    if from <= 0 || to <= from || (quota != 15 && quota != 19) {
        return Err(String::from("選人序列／quota未知"));
    }
    let data = std::fs::read_to_string(run.join("control-history.jsonl")).map_err(|e| e.to_string())?;
    let (mut expected, mut count, mut keys) = (from + 1, 0, Vec::new());
    for line in data.lines().filter(|l| !l.trim().is_empty()) {
        let entry: serde_json::Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let seq = entry["seq"].as_i64().unwrap_or(0);
        let key = entry["key"].as_str().unwrap_or("").to_string();
        if seq <= from || seq > to {
            continue;
        }
        let known = matches!(key.as_str(), "" | "enter" | "left" | "right" | "up" | "down");
        if seq != expected || !known {
            return Err(format!("選人seq{seq}輸入缺格／順序未知"));
        }
        expected += 1;
        if key == "enter" {
            count += 1;
        }
        keys.push(key);
    }
    if expected != to + 1 || count != quota {
        return Err(format!("選人輸入數量{count}與quota{quota}不符或尾端缺格"));
    }
    Ok(keys)
}

/// 第 29 章 event79（0x35EE6）的原版入口 rng_word 佇列。
#[derive(Default)]
pub(crate) struct ParityEvent79Rng {
    pub(crate) entries: Vec<ParityAIEntry>,
    pub(crate) cursor: usize,
    pub(crate) inputs: Vec<BTreeMap<&'static str, i64>>,
}

impl ParityEvent79Rng {
    /// Go `chapter_parity_replay_test.go:648`：`observeTurnPairRNG`。正式 consumer 入口承接原版 rng_word，
    /// 並以入口前 checkpoint 核對執行器、執行檔雜湊與回合。
    fn observe(&mut self, run: &Path, g: &Game, event: &battle::NativeTurnEvent, _state: u16) -> Result<u16, String> {
        if event.event_id != 79 || event.handler != "0x35ee6" || self.cursor >= self.entries.len() {
            return Err("event79缺少唯一原版入口".into());
        }
        let entry = &self.entries[self.cursor];
        if entry.control_seq <= 0 || entry.unit != 0 || !(0..=65535).contains(&entry.rng_word) {
            return Err("event79原版入口欄位不合法".into());
        }
        let raw = oracle_checkpoint(run, entry.control_seq - 1).map_err(|err| err.to_string())?;
        let before: serde_json::Value = serde_json::from_slice(&raw).map_err(|err| err.to_string())?;
        let round = before["view"]["round"].as_i64();
        let same = before["runner"] == "dosgolem"
            && before["exe_sha256"] == "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"
            && before["control_seq"].as_i64() == Some(entry.control_seq - 1)
            && round.is_some()
            && g.st.as_ref().is_some_and(|st| Some(st.native_round_counter) == round);
        if !same {
            return Err("event79原版版本／入口前回合不相同".into());
        }
        let input = entry.rng_word as u16;
        self.inputs.push(BTreeMap::from([
            ("oracle_seq", entry.control_seq),
            ("round", round.unwrap()),
            ("input_rng_word", entry.rng_word),
            ("result_rng_word", i64::from(fd2_formats::native_rng::native_rng_step(input))),
        ]));
        self.cursor += 1;
        Ok(input)
    }
}

/// Go `chapter_parity_replay_test.go:616`：`readParityAIEntries`。讀不到檔回空（Go 回 nil）。
pub(crate) fn read_parity_ai_entries(path: &Path, eip: &str) -> Vec<ParityAIEntry> {
    let Ok(rows) = read_jsonl(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in rows {
        let stack = row["stack"].as_array().cloned().unwrap_or_default();
        if row["eip"] != eip || !row["rng_word"].is_i64() || stack.len() < 2 {
            continue;
        }
        let raw = stack[1].as_str().unwrap_or_default();
        let unit = i64::from_str_radix(raw.trim_start_matches("0x"), 16)
            .unwrap_or_else(|e| panic!("eip-trace.jsonl 堆疊引數：{e}：{row}"));
        out.push(ParityAIEntry {
            control_seq: row["control_seq"].as_i64().unwrap_or_default(),
            unit,
            rng_word: row["rng_word"].as_i64().unwrap(),
        });
    }
    out
}

/// Go `chapter_parity_replay_test.go:718`：`readParityControlKeys`（seq → key）。讀不到檔回 `None`。
pub(crate) fn read_parity_control_keys(path: &Path) -> Option<BTreeMap<i64, String>> {
    let rows = read_jsonl(path).ok()?;
    let mut out = BTreeMap::new();
    for row in rows {
        out.insert(row["seq"].as_i64().unwrap_or_default(), row["key"].as_str().unwrap_or_default().to_string());
    }
    Some(out)
}

/// Go `chapter_parity_replay_test.go:1542`：`readParityActions`。
pub(crate) fn read_parity_actions(path: &Path) -> Vec<ParityAction> {
    let raw = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}：{e}", path.display()));
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("actions.jsonl：{e}：{l}")))
        .collect()
}

/// Go `chapter_parity_replay_test.go:1674`：`nativeCampCode`，raw `+6`：0 敵方、1 友軍、2 我方。
pub(crate) fn native_camp_code(camp: battle::Camp) -> i64 {
    match camp {
        battle::OWN => 2,
        battle::ALLY => 1,
        _ => 0,
    }
}

/// Go `chapter_parity_replay_test.go:1599`：`ui`。
pub(crate) fn parity_ui(g: &Game) -> String {
    if !g.title_phase.is_empty() {
        return "title".to_string();
    }
    let Some(n) = node(g) else {
        return "unknown".to_string();
    };
    match n.r#type.as_str() {
        "town" => "town".to_string(),
        "shop" => "shop".to_string(),
        "church" => "church".to_string(),
        "hotel" => "hotel".to_string(),
        "preparation" => {
            if g.prep_record_slots {
                return "record_slots".to_string();
            }
            if g.native_preparation_prompt_active() && n.cancel.is_empty() {
                return "record_question".to_string();
            }
            "preparation".to_string()
        }
        "battle" => {
            if !g.dialog.is_empty() || g.native_death_reward_message_awaiting_key() {
                "dialogue".to_string()
            } else if g.ring {
                "ring".to_string()
            } else if g.sel.is_some() {
                "target".to_string()
            } else if g.ai_busy {
                "enemy".to_string()
            } else {
                "cursor".to_string()
            }
        }
        "story" | "cutscene" => "dialogue".to_string(),
        other => other.to_string(),
    }
}

/// Go `chapter_parity_replay_test.go:1644`：`units`。沒有鎖血政策（第一章）時不寫 `record_byte8`。
pub(crate) fn parity_units(g: &Game) -> Option<Vec<ParityUnit>> {
    let st = g.st.as_ref()?;
    let mut out = Vec::new();
    for (native_index, u) in st.units.iter().enumerate() {
        if !u.on_field || u.hp <= 0 {
            continue;
        }
        out.push(ParityUnit {
            group: u.group,
            record_byte8: None,
            native_index: native_index as i64,
            camp: native_camp_code(u.camp),
            x: u.x,
            y: u.y,
            hp: u.hp,
            identity: if u.has_native_identity { u.native_identity } else { -1 },
            acted: i64::from(u.acted),
            px: i64::from(u.native_map_presentation.x),
            py: i64::from(u.native_map_presentation.y),
        });
    }
    if out.is_empty() { None } else { Some(out) }
}

/// Go `chapter_parity_replay_test.go:2321`：`write`。
pub(crate) fn parity_write(log: &Mutex<ParityLog>, mut cp: ParityCheckpoint) {
    let mut log = log.lock().unwrap();
    cp.index = log.index;
    writeln!(log.file, "{}", cp.go_json()).expect("寫 checkpoints.jsonl");
    log.index += 1;
}

/// Go `chapter_parity_replay_test.go:2274`：`checkpoint`。`withFrame` 的畫面擷取是 R5；第一章重播以
/// `FD2_PARITY_CAPTURE_FRAMES=0` 執行（Go `frame` 在 `skipFrames` 時回空字串，調色盤等欄位也都是 nil）。
pub(crate) fn parity_checkpoint(
    g: &Game,
    log: &Mutex<ParityLog>,
    skip_frames: bool,
    kind: &str,
    seq: i64,
    ui: &str,
    with_frame: bool,
    extra: &[String],
) -> ParityCheckpoint {
    let mut cp = ParityCheckpoint {
        kind: kind.to_string(),
        oracle_seq: seq,
        node: node_id(g),
        ui: ui.to_string(),
        gold: g.gold,
        rng_word: i64::from(g.native_rng_state),
        cursor: Some(vec![g.cur_x, g.cur_y]),
        units: parity_units(g),
        ..Default::default()
    };
    if let Some(st) = g.st.as_ref().filter(|st| st.has_native_map_view_state) {
        cp.camera = Some(vec![st.native_map_view_state.camera_x, st.native_map_view_state.camera_y]);
    }
    for e in extra {
        if e == "rng_synced" {
            cp.rng_synced = true;
        } else {
            cp.note = e.clone();
        }
    }
    if let Some(st) = g.st.as_ref() {
        cp.round = st.turn;
    }
    if with_frame && !skip_frames {
        // R5 階段 3 改標 R8：FD2_PARITY_CAPTURE_FRAMES=1 的索引畫格變體是原版收據層（verify_chapter_parity.py）的
        // 輸入；R5 的黃金畫格都以 FD2_PARITY_CAPTURE_FRAMES=0 跑，開場與第一章的驗收沒有走到。
        todo!("R8: chapter_parity_replay_test.go:1696 frame（320×200 索引畫面擷取，原版收據層）")
    }
    parity_write(log, cp.clone());
    cp.index = log.lock().unwrap().index - 1;
    cp
}

/// Go `chapter_parity_replay_test.go:1566`：`playerHasControl`。
pub(crate) fn parity_player_has_control(g: &Game, battle_node: &str) -> bool {
    g.camp.is_some()
        && node_id(g) == battle_node
        && g.st.is_some()
        && g.result.is_empty()
        && !g.ai_busy
        && g.battle_event.is_none()
        && g.native_turn_staging.is_none()
        && g.banner_t == 0
        && g.dialog.is_empty()
        && g.walk.is_none()
        && g.atk.is_none()
        && !g.ring
        && g.native_class_ui_job.is_none()
        && g.spawn_intro_transition.is_none()
        && g.indexed_transition.is_none()
        && g.native_unit_present.is_none()
        && g.act_job.is_none()
        && g.cam_pan.is_none()
        && g.focus_job.is_none()
        && g.native_player_focus.is_none()
        && g.native_ch28_post_present.is_none()
        && !g.native_action_death_presentation_pending()
        && g.native_end_turn_recovery.is_none()
        && g.native_palette_pulse.is_none()
}

/// 原版 oracle 的 `checkpoint-NNNN.json`。
fn oracle_checkpoint(run: &Path, seq: i64) -> std::io::Result<Vec<u8>> {
    std::fs::read(run.join(format!("checkpoint-{seq:04}.json")))
}

/// Go `chapter_parity_replay_test.go:1477`：`verifyParityPreparationOwner`。
pub(crate) fn verify_parity_preparation_owner(run: &Path, seq: i64, owner: &str) -> std::result::Result<(), String> {
    let data = oracle_checkpoint(run, seq).map_err(|e| e.to_string())?;
    let cp: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    if cp["exe_sha256"] != PARITY_EXE_SHA256 {
        return Err("選人來源EXE未知".into());
    }
    if cp["input_chain"].as_array().is_some_and(|a| a.iter().any(|x| x == owner)) {
        return Ok(());
    }
    Err(format!("選人seq{seq}缺少已證實owner {owner}"))
}

/// Go `chapter_parity_replay_test.go:2969`：`parityTerminalENDOwner`。
pub(crate) fn parity_terminal_end_owner(data: &[u8]) -> std::result::Result<bool, String> {
    let cp: serde_json::Value = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    let chain = cp["input_chain"].as_array().cloned().unwrap_or_default();
    if cp["exe_sha256"] != PARITY_EXE_SHA256 || chain.is_empty() {
        return Err("terminal END owner source unavailable".into());
    }
    for address in chain {
        let text = address.as_str().unwrap_or_default();
        // Go `strconv.ParseUint(address, 0, 32)`：oracle 的位址都是 0x 前綴的十六進位。
        let value = u64::from_str_radix(text.trim_start_matches("0x").trim_start_matches("0X"), 16)
            .map_err(|e| format!("strconv.ParseUint: parsing {text:?}: {e}"))?;
        if (0x1A30B..0x1A7BD).contains(&value) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Go `chapter_parity_replay_test.go:1079`：`parityClearBeforeAI`。
pub(crate) fn parity_clear_before_ai(end: &ParityAction, clear: &ParityAction) -> std::result::Result<bool, String> {
    if end.kind != "end_turn"
        || clear.kind != "force_enemy_clear"
        || clear.seq <= end.seq
        || end.round <= 0
        || clear.round < end.round
        || clear.round > end.round + 1
    {
        return Err(format!("清敵時序缺少可比的END／clear回合：{end:?}／{clear:?}"));
    }
    Ok(clear.round == end.round)
}

fn unit_at(g: &Game, i: UnitIdx) -> &battle::Unit {
    &g.st.as_ref().expect("戰場狀態").units[i]
}

pub(super) fn sha256_hex_of(raw: &[u8]) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(raw).iter().map(|b| format!("{b:02x}")).collect()
}

impl ParityReplay {
    /// Go `chapter_parity_hp_lock_test.go:82`：`updateHPLocks`。先推到正常游標，依計畫綁定與目前 HP 建新政策，
    /// 必須與 oracle 回報的實際綁定（`captured`）相同才套用。
    fn update_hp_locks(&mut self, action: &ParityAction) {
        let targets = action.hp_lock.clone().unwrap_or_default();
        assert!(self.d.hp_policy.is_some() && targets.len() <= 4, "鎖血缺少明示測試政策");
        let battle = self.battle.clone();
        // 解鎖（空綁定）不需要活躍單位：清場後戰鬥已分出勝負時不等游標（第 19 章 r6）。Go 測具 2026-12-11 補上同一條件。
        let release = targets.is_empty();
        assert!(
            self.d.pump(JOURNEY_STORY_FRAMES, |g| parity_player_has_control(g, &battle)
                || (release && (!g.result.is_empty() || node_id(g) != battle))),
            "鎖血前未取得正常游標"
        );
        let old = self.d.hp_policy.as_ref().unwrap().cells.clone();
        let mut next = Vec::with_capacity(targets.len());
        let mut seen = BTreeSet::new();
        for target in &targets {
            let mut cell =
                ParityHPLockCell { index: target.index, camp: target.camp, identity: target.identity, hp: 0 };
            assert!(
                seen.insert(cell.index) && (cell.camp == 0 || cell.camp == 2) && (0..=255).contains(&cell.identity),
                "鎖血綁定重複或越界"
            );
            let index = parity_hp_lock_unit(&self.d.g, cell).unwrap_or_else(|err| panic!("{err}"));
            cell.hp = self.d.g.st.as_ref().unwrap().units[index].hp;
            if let Some(prev) =
                old.iter().find(|o| o.index == cell.index && o.camp == cell.camp && o.identity == cell.identity)
            {
                cell.hp = prev.hp;
            }
            if let Some(hp) = target.hp {
                cell.hp = hp;
            }
            assert!((1..=32767).contains(&cell.hp), "鎖血HP超出正有號word");
            next.push(cell);
        }
        assert!(next == action.captured, "鎖血來源與原版不同：{next:?}／{:?}", action.captured);
        self.d.hp_policy.as_mut().unwrap().cells = next;
        if let Err(err) = self.d.hp_policy.clone().unwrap().apply(&mut self.d.g) {
            panic!("{err}");
        }
        let ui = self.ui();
        self.checkpoint("hp_lock", action.seq, &ui, false, &[String::from("修改路徑；每次Update前後復原明示HP")]);
    }

    /// 驅動端 `do_end_turns_until_town`（`tools/dosgolem_oracle_drive.py`，第 4 章撤退 r4 起）：原版在
    /// `from_round` 回合的 END 之後，敵方回合讓最後的撤退者離場並當場判勝。重製端在同一個敵方回合必須
    /// 分出勝負、結果是勝利，回合數不變；之後由正常結果確認進戰後節點。規格見 56「第四章撤退離場與勝負判定」。
    fn end_turns_until_town(&mut self, action: &ParityAction) {
        let from_round =
            action.from_round.unwrap_or_else(|| panic!("end_turns_until_town(seq {})：缺少 from_round", action.seq));
        let battle = self.battle.clone();
        if node_id(&self.d.g) == battle {
            assert!(
                self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty()
                    || (parity_player_has_control(g, &battle) && g.st.as_ref().unwrap().turn > from_round)),
                "end_turns_until_town(seq {})：敵方回合沒有結束\n阻塞：{}",
                action.seq,
                ch01_blockers(&self.d.g)
            );
            let turn = self.d.g.st.as_ref().unwrap().turn;
            assert!(
                self.d.g.result == "win" && turn == from_round,
                "end_turns_until_town(seq {})：原版第 {from_round} 回合敵方階段判勝，重製端 result={:?} turn={turn}",
                action.seq,
                self.d.g.result
            );
        }
        self.ensure_town();
        self.checkpoint(
            "end_turns_until_town",
            action.seq,
            "town",
            true,
            &[format!("同一敵方回合判勝（第 {from_round} 回合）")],
        );
    }

    /// Go `chapter_parity_replay_test.go`：mark `record_question`。非城鎮整備（沒有 cancel）的「要記錄戰況嗎」，
    /// 原版停在 0x2CC76；從戰場或戰後節點進來時先推到下一章整備節點。
    fn mark_record_question(&mut self, action: &ParityAction) {
        if let Err(err) = verify_parity_preparation_owner(&self.run, action.seq, "0x2CC76") {
            panic!("{err}");
        }
        let id = node_id(&self.d.g);
        if id == self.battle || (!self.postbattle.is_empty() && id == self.postbattle) {
            let target = self.preparation_after.clone();
            self.ensure_postbattle_node(&target);
        }
        let ok = self.d.pump(600, |g| g.native_preparation_prompt_active() && !g.native_class_ui_blocks_input())
            && node(&self.d.g).is_some_and(|n| n.cancel.is_empty());
        assert!(ok, "非城鎮記錄問題未取得操作權");
        let ui = self.ui();
        self.checkpoint("record_question", action.seq, &ui, true, &[]);
    }

    /// Go `chapter_parity_replay_test.go`：mark `record_slots`。正常 YES 進四槽保存（0x3009C／0x2CCBB）。
    fn mark_record_slots(&mut self, action: &ParityAction) {
        assert!(
            verify_parity_preparation_owner(&self.run, action.seq, "0x3009C").is_ok()
                && verify_parity_preparation_owner(&self.run, action.seq, "0x2CCBB").is_ok(),
            "四槽保存缺少原版caller"
        );
        self.replay_preparation_record_keys(self.prev_seq, action.seq);
        assert!(self.d.g.prep_record_slots && !self.d.g.prep_selecting, "正常YES輸入沒有進四槽保存");
        let ui = self.ui();
        self.checkpoint("record_slots", action.seq, &ui, true, &[]);
    }

    /// Go `chapter_parity_replay_test.go`：mark `record_party_selection`。非城鎮 NO／四槽 ESC 回到零勾選選人。
    fn mark_record_party_selection(&mut self, action: &ParityAction) {
        if let Err(err) = verify_parity_preparation_owner(&self.run, action.seq, "0x31A2E") {
            panic!("{err}");
        }
        self.replay_preparation_record_keys(self.prev_seq, action.seq);
        let g = &self.d.g;
        let selected = g.party_deploy.values().filter(|&&v| v).count();
        assert!(g.prep_selecting && !g.prep_record_slots && selected == 0, "非城鎮NO／四槽ESC沒有回零勾選選人");
        self.party_selection_seq = action.seq;
        let ui = self.ui();
        self.checkpoint("record_party_selection", action.seq, &ui, true, &[]);
    }

    /// Go `chapter_parity_replay_test.go:3156`：`replayPreparationRecordKeys`。
    fn replay_preparation_record_keys(&mut self, from: i64, to: i64) {
        assert!(from > 0 && to > from, "整備記錄缺少控制序列邊界");
        for seq in from + 1..=to {
            let Some(key) = self.keys.as_ref().and_then(|k| k.get(&seq)).cloned() else {
                panic!("整備記錄缺control-history seq{seq}");
            };
            if key.is_empty() {
                continue;
            }
            let mut input = NativePreparationInput::default();
            match key.as_str() {
                "enter" => input.enter = true,
                "esc" => input.escape = true,
                "up" => input.up = true,
                "down" => input.down = true,
                "left" => input.left = true,
                "right" => input.right = true,
                _ => panic!("整備記錄未知按鍵{key:?}"),
            }
            assert!(
                self.d.g.handle_native_preparation_input(input)
                    && self.d.pump(600, |g| !g.native_class_ui_blocks_input()),
                "整備記錄seq{seq}輸入未消費"
            );
        }
    }

    /// Go `chapter_parity_replay_test.go:3193`：`preparationSave`。四槽列表上一次正常 Enter 寫入選定槽。
    fn preparation_save(&mut self, action: &ParityAction) {
        let g = &self.d.g;
        let ok = action.slot.is_some_and(|slot| (0..=3).contains(&slot) && g.prep_record_slot_sel == slot)
            && g.prep_record_slots
            && verify_parity_preparation_owner(&self.run, action.seq, "0x3009C").is_ok()
            && verify_parity_preparation_owner(&self.run, action.seq, "0x2CCBB").is_ok();
        assert!(ok, "整備保存缺少原版四槽owner或selected slot");
        let confirms = (self.prev_seq + 1..=action.seq).filter(|&seq| self.key(seq) == "enter").count();
        assert_eq!(confirms, 1, "整備保存必須消費一次正常Enter，不能只比既存SAV");
        self.replay_preparation_record_keys(self.prev_seq, action.seq);
        let g = &self.d.g;
        assert!(
            g.prep_record_slots
                && !g.prep_selecting
                && g.native_chapter_slot_save_err.is_none()
                && g.load_err.is_empty(),
            "整備保存後沒有保留四槽列表 {} {:?}",
            g.load_err,
            g.native_chapter_slot_save_err
        );
        let raw = std::fs::read(native_current_save_path()).unwrap_or_else(|err| panic!("{err}"));
        let ui = self.ui();
        self.checkpoint("preparation_save", action.seq, &ui, true, &[format!("save_sha256={}", sha256_hex_of(&raw))]);
    }

    /// Go `chapter_parity_replay_test.go`：mark `before_clear_viewport`（#207）。清敵前的方向鍵照原版逐一走正式
    /// 地圖游標，之後游標與鏡頭必須和原版檢查點的 view 相同。
    fn mark_before_clear_viewport(&mut self, action: &ParityAction) {
        let ok = self.player_has_control()
            && self.d.g.st.as_ref().is_some_and(|st| st.turn == action.round)
            && verify_parity_preparation_owner(&self.run, action.seq, "0x117F8").is_ok();
        assert!(ok, "清敵前視野mark缺少同回合正常游標owner");
        for seq in self.prev_seq + 1..=action.seq {
            let Some(key) = self.keys.as_ref().and_then(|k| k.get(&seq)).cloned() else {
                panic!("清敵前方向鍵seq{seq}缺少來源");
            };
            match key.as_str() {
                "" => {}
                "left" => self.d.g.move_map_cursor(-1, 0),
                "right" => self.d.g.move_map_cursor(1, 0),
                "up" => self.d.g.move_map_cursor(0, -1),
                "down" => self.d.g.move_map_cursor(0, 1),
                _ => panic!("清敵前視野seq{seq}包含非方向鍵{key}"),
            }
        }
        let data = oracle_checkpoint(&self.run, action.seq).unwrap_or_else(|err| panic!("{err}"));
        let original: serde_json::Value = serde_json::from_slice(&data).unwrap_or_else(|err| panic!("{err}"));
        let view = &original["view"];
        let field = |key: &str| view[key].as_i64().unwrap_or_else(|| panic!("清敵前視野來源缺少{key}"));
        let (cx, cy, camx, camy) = (field("cursor_x"), field("cursor_y"), field("camera_x"), field("camera_y"));
        let g = &self.d.g;
        let st = g.st.as_ref().unwrap();
        let v = st.native_map_view_state;
        assert!(
            st.has_native_map_view_state && g.cur_x == cx && g.cur_y == cy && v.camera_x == camx && v.camera_y == camy,
            "清敵前視野不同：重製cursor({},{}) camera({},{})，原版{view}",
            g.cur_x,
            g.cur_y,
            v.camera_x,
            v.camera_y
        );
        let ui = self.ui();
        self.checkpoint(&format!("mark:{}", action.label), action.seq, &ui, true, &[]);
    }

    /// Go mark `ending_entry`：原版 r2 的 893 位於 25816 文字 10 內，尚未 LOADCH30 或呼叫 2BCE5；
    /// 只沿正常故事輸入走到同一 caller，不把這個 mark 誤稱為結局影片入口。
    fn mark_ending_entry(&mut self, action: &ParityAction) {
        let mut trace = new_journey_trace();
        self.d.drive_story(&mut trace, |g| {
            node_id(g) == "postbattle_ch30_terminal"
                && usize::try_from(g.beat_idx).ok().and_then(|i| g.beats.get(i)).is_some_and(|b| b.source == "0x25816")
                && !g.dialog.is_empty()
        });
        self.ending_story_trace = Some(trace);
        self.checkpoint(
            &format!("mark:{}", action.label),
            action.seq,
            "ending",
            true,
            &[String::from("25757戰後文字10入口；不是2BCE5影片入口，畫面僅供參考")],
        );
    }

    /// Go `chapter_parity_replay_test.go:1379`：`finishEnding`。正常戰後交給 raw30 結局 owner，以固定 60 Hz 呈現時鐘
    /// 逐次走正式 Update／Draw 到終局畫面，寫 `ending-flow.json`。
    fn finish_ending(&mut self, action: &ParityAction) {
        if verify_parity_preparation_owner(&self.run, action.seq, "0x25975").is_err() {
            // 終局自迴圈沒有 caller frame，直接核對原版 PC 及固定 EXE。
            let raw = oracle_checkpoint(&self.run, action.seq).ok();
            let cp: serde_json::Value = raw.and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default();
            assert!(
                cp["eip"] == "0x25975"
                    && cp["exe_sha256"] == "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f",
                "終局缺少原版25975永久自迴圈"
            );
        }
        let mut trace = self.ending_story_trace.take().expect("終局缺少完整戰後輸入紀錄");
        self.d.drive_story(&mut trace, |g| node_id(g) == "ending");
        let bound = self.d.g.native_ending.as_ref().is_some_and(|p| p.campaign_source_bound);
        assert!(bound && self.d.g.handler_chapter == 30, "正常戰後沒有交給raw30結局owner");
        // 只固定呈現時鐘，不改規則、名冊或玩家輸入；仍逐次走正式 Update 與 Draw。
        let mut now = GameInstant(100 * GoDuration::SECOND.0);
        self.d.g.native_ending_now = Some(Box::new(move |_g: &mut Game| {
            now = GameInstant(now.0 + GoDuration::SECOND.0 / 60);
            now
        }));
        let mut screen = Picture::new_image(320, 200);
        let (mut blocks, mut seen) = (Vec::<ending::DialogueBlock>::new(), std::collections::BTreeSet::new());
        for _ in 0..50000 {
            let g = &mut self.d.g;
            let p = g.native_ending.as_ref().expect("結局 owner 消失");
            if p.presenting_campaign_terminal() {
                let records: Vec<[u8; 4]> = p
                    .montage
                    .as_ref()
                    .map(|m| m.units.iter().map(|r| [r[6], r[7], r[8], r[0x20]]).collect())
                    .unwrap_or_default();
                let before = std::fs::read(std::env::var("FD2_PARITY_SLOT").unwrap()).expect("讀建構槽");
                let after = std::fs::read(self.out.join("FD2.SAV")).expect("讀重製存檔");
                use sha2::Digest as _;
                let hex = |data: &[u8]| format!("{:x}", sha2::Sha256::digest(data));
                let proof = serde_json::json!({
                    "handler_chapter": g.handler_chapter,
                    "runtime_record_count": g.story_actors.len(),
                    "persistent_count": g.party_join_order.len(),
                    "records_2c548_consumed": records,
                    "post_story_trace": &trace,
                    "ending_dialogue_blocks": &blocks,
                    "terminal": true,
                    "terminal_owner": "presentingCampaignTerminal",
                    "save_sha256_before": hex(&before),
                    "save_sha256_after": hex(&after),
                    "presentation_clock": "deterministic 60Hz; hardware-spec approximation; no frame parity",
                });
                let mut raw = serde_json::to_vec_pretty(&proof).unwrap();
                raw.push(b'\n');
                std::fs::write(self.out.join("ending-flow.json"), raw).expect("寫 ending-flow.json");
                g.native_ending_now = None;
                self.checkpoint(
                    "ending_terminal",
                    action.seq,
                    "ending_terminal",
                    false,
                    &[String::from("正常Update／Draw完成結局；60Hz呈現時鐘近似，未比較逐幀或硬體wall-clock")],
                );
                return;
            }
            if p.dialogue.is_some() {
                let (active, ok) = p.player.as_ref().unwrap().blocked_dialogue(p.chapter);
                assert!(ok, "已發布文字缺少原始文字閘門");
                for block in active {
                    if seen.insert(format!("{}/{}", block.source_dat, block.string_index)) {
                        blocks.push(block);
                    }
                }
                g.step_native_ending_dialogue(true).unwrap_or_else(|err| panic!("{err}"));
            }
            let p = g.native_ending.as_ref().unwrap();
            if p.montage.as_ref().is_some_and(|m| m.phase == ending::MONTAGE_PHASE_PORTRAIT && !m.ready()) {
                g.apply_native_ending_input(true, false, true).unwrap_or_else(|err| panic!("{err}"));
            }
            g.update().unwrap_or_else(|err| panic!("{err}"));
            g.draw(&mut screen);
            assert!(g.load_err.is_empty(), "{}", g.load_err);
            let p = g.native_ending.as_ref().unwrap();
            assert!(
                p.montage_start_error.is_empty() && p.tail_start_error.is_empty(),
                "結局缺少來源：montage={} tail={}",
                p.montage_start_error,
                p.tail_start_error
            );
        }
        panic!("正常結局沒有在50000個呈現tick內完成");
    }

    /// Go `chapter_parity_replay_test.go:2798`：`useSelfRestoreItem`。已選角色走正式物品面板、原版選擇器確認、
    /// 第一段目標與回復交易，核對 HP 回復、行動完成與八格依原生規則補位。
    fn use_self_restore_item(&mut self, action: &ParityAction, actor: Option<UnitIdx>) {
        let (Some(actor), Some(index), Some(slot), Some(item_id)) = (actor, action.index, action.slot, action.item_id)
        else {
            panic!("item_use缺少已選角色、原始槽或指令環來源");
        };
        let ok = item_id == 195
            && (0..8).contains(&slot)
            && index as usize == actor
            && native_action_selectable(self.d.g.action_overlay_availability(), 2);
        assert!(ok, "item_use缺少已選角色、原始槽或指令環來源");
        let (occupied, held) = self.d.g.native_item_menu_slot(actor, slot);
        let u = unit_at(&self.d.g, actor);
        assert!(occupied && held == item_id && u.hp > 0 && u.hp < u.max_hp, "item_use原有回復品或受傷狀態不符");
        let (before_hp, before_flags, before_slots) =
            (u.hp, u.native_inventory_flags.to_vec(), u.inventory_slots.to_vec());
        self.d.g.ring_sel = 2;
        let opened = self.d.close_ring(Box::new(move |g: &mut Game| {
            (g.item_open, g.item_sel) = (true, 0);
            (g.item_anim_step, g.item_closing) = (0, false);
            g.prepare_native_item_panel(actor);
        })) && self
            .d
            .pump(CH01_FRAME_BUDGET, |g| g.item_open && g.native_item_panel.is_some() && g.item_anim_step == 11);
        assert!(opened, "item_use物品面板沒有正常展開");
        let raw_slots = native_item_raw_slots(unit_at(&self.d.g, actor));
        while (self.d.g.item_sel as usize) < raw_slots.len() && raw_slots[self.d.g.item_sel as usize] != slot {
            let selected = battle::advance_native_item_selector(self.d.g.item_sel, raw_slots.len() as i64, 80, true, 1)
                .map(|(s, _)| s)
                .ok()
                .filter(|&s| s > self.d.g.item_sel)
                .unwrap_or_else(|| panic!("item_use原始物品槽無法選取"));
            self.d.g.item_sel = selected;
            assert!(self.d.g.refresh_native_item_panel(actor), "item_use物品選擇畫面缺失");
        }
        let confirm = battle::advance_native_item_selector(self.d.g.item_sel, raw_slots.len() as i64, 28, true, 5);
        assert!(
            confirm.is_ok_and(|(_, result)| result == battle::NATIVE_ITEM_SELECTOR_CONFIRM),
            "item_use未通過正式物品確認規則"
        );
        match self.d.g.begin_native_target_item(slot, held) {
            Ok(true) => {}
            other => panic!("item_use目標選擇：{:?}", other.map_err(|e| e.message().to_string())),
        }
        // #340：0x115B6 開頭先聚焦第一個候選；玩家要把游標移回自己才確認。
        self.settle_cursor_walk(&format!("item_use(seq {})", action.seq));
        let (x, y) = (unit_at(&self.d.g, actor).x, unit_at(&self.d.g, actor).y);
        assert!(self.d.g.position_screenshot_cursor(x, y), "item_use(seq {})：游標移不回使用者", action.seq);
        match self.d.g.apply_native_target_item(actor) {
            Ok(true) => {}
            other => panic!("item_use回復交易：{:?}", other.map_err(|e| e.message().to_string())),
        }
        let battle = self.battle.clone();
        let done = self.d.pump(CH01_FRAME_BUDGET, |g| unit_at(g, actor).acted && parity_player_has_control(g, &battle));
        assert!(done && unit_at(&self.d.g, actor).hp > before_hp, "item_use沒有完整回復、消耗及行動完成");
        let u = unit_at(&self.d.g, actor);
        for s in 0..8usize {
            let source = if s as i64 >= slot { s + 1 } else { s };
            let (flag, item) =
                if source < 8 { (before_flags[source], before_slots[source]) } else { (0x80, before_slots[7]) };
            assert!(
                u.native_inventory_flags[s] == flag && u.inventory_slots[s] == item,
                "item_use消耗後槽{s}沒有依原生規則補位"
            );
        }
        let ui = self.ui();
        self.checkpoint("item_use", action.seq, &ui, true, &[]);
    }

    /// Go `chapter_parity_replay_test.go:2866`：`cancelUnit`。指令環上 Esc：取消這次行動，單位退回移動前那一格。
    fn cancel_unit(&mut self, action: &ParityAction) {
        self.d.close_ring(Box::new(|g: &mut Game| {
            g.msg.clear();
            let Some(sel) = g.sel else {
                return;
            };
            let (x, y, dir) = {
                let u = &g.st.as_ref().unwrap().units[sel];
                (u.x, u.y, u.dir)
            };
            if x == g.sel_orig_x && y == g.sel_orig_y {
                g.clear_native_player_movement();
                (g.sel, g.reach, g.moved) = (None, Default::default(), false);
                return;
            }
            let (ox, oy) = (g.sel_orig_x, g.sel_orig_y);
            g.st.as_mut().unwrap().units[sel].set_map_placement(ox, oy, dir);
            g.moved = false;
            g.reach = g.st.as_ref().unwrap().reachable(sel);
            g.restore_player_movement_cursor();
        }));
        self.d.pump(CH01_FRAME_BUDGET, |g| !g.ring && g.walk.is_none());
        let ui = self.ui();
        self.checkpoint("cancel", action.seq, &ui, true, &[]);
    }

    /// Go `chapter_parity_replay_test.go:1248`：mark `party_selection`。原版停在 0x31A2E 的出戰 YES，
    /// 重製端以正式整備 owner 按 YES 進入選人。
    fn mark_party_selection(&mut self, action: &ParityAction) {
        if let Err(err) = verify_parity_preparation_owner(&self.run, action.seq, "0x31A2E") {
            panic!("{err}");
        }
        let g = &self.d.g;
        let ok = node(g).is_some_and(|n| n.r#type == "preparation")
            && !g.prep_selecting
            && !g.prep_confirm
            && g.prep_ids.len() as i64 > g.prep_limit
            && (g.prep_limit == 15 || g.prep_limit == 19)
            && g.party_deploy.is_empty()
            && g.prep_confirm_sel == 0;
        assert!(ok, "選人mark缺少未消費的正常出戰YES或名冊／quota不符");
        assert!(
            self.d.g.handle_native_preparation_input(NativePreparationInput { enter: true, ..Default::default() })
                && self.d.pump(600, |g| g.prep_selecting && !g.native_class_ui_blocks_input()),
            "正式出戰YES沒有進入選人"
        );
        self.party_selection_seq = action.seq;
        self.checkpoint("party_selection", action.seq, "preparation", true, &[]);
    }

    /// Go `chapter_parity_replay_test.go:1263`：mark `departure_confirmation`。照原版 control-history 的選人鍵
    /// 交給正式整備 owner；原版停在 0x31E65 時是必出角色拒收。
    fn mark_departure_confirmation(&mut self, action: &ParityAction) {
        let rejected = verify_parity_preparation_owner(&self.run, action.seq, "0x31E65").is_ok();
        if let Err(err) = verify_parity_preparation_owner(&self.run, action.seq, "0x31D8E")
            && !rejected
        {
            panic!("{err}");
        }
        let g = &self.d.g;
        let ok = self.party_selection_seq > 0
            && node(g).is_some_and(|n| n.r#type == "preparation")
            && g.prep_selecting
            && !g.prep_confirm
            && g.prep_sel == 0
            && g.party_deploy.is_empty();
        assert!(ok, "最終確認mark缺少正常選人起點");
        let keys = read_parity_preparation_controls(&self.run, self.party_selection_seq, action.seq, g.prep_limit)
            .unwrap_or_else(|err| panic!("{err}"));
        for key in keys {
            if !key.is_empty() {
                let input = NativePreparationInput {
                    enter: key == "enter",
                    left: key == "left",
                    right: key == "right",
                    up: key == "up",
                    down: key == "down",
                    ..Default::default()
                };
                assert!(self.d.g.handle_native_preparation_input(input), "選人鍵{key}未被正式owner消費");
            }
            assert!(self.d.pump(600, |g| !g.native_class_ui_blocks_input()), "選人確認開框沒有完成");
        }
        let g = &self.d.g;
        let selected = g.prep_ids.iter().filter(|id| g.party_deploy.get(id).copied().unwrap_or(false)).count() as i64;
        if rejected {
            assert!(
                g.prep_required_missing.is_some() && !g.prep_confirm && !g.prep_selecting && selected == g.prep_limit,
                "31E65原版拒收沒有對應正式必出角色訊息"
            );
            self.checkpoint("required_party_rejection", action.seq, "preparation", true, &[]);
            let next = action.seq + 1;
            let key_ok = self.keys.as_ref().and_then(|keys| keys.get(&next)).is_some_and(|key| key == "enter");
            assert!(
                key_ok
                    && self
                        .d
                        .g
                        .handle_native_preparation_input(NativePreparationInput { enter: true, ..Default::default() }),
                "原版拒收確認鍵缺少來源或未由正式owner消費"
            );
            let cancel = node(&self.d.g).map(|n| n.cancel).unwrap_or_default();
            if !cancel.is_empty() {
                if let Err(err) = verify_parity_preparation_owner(&self.run, next, "0x2CE08") {
                    panic!("{err}");
                }
                let town = self.town.clone();
                assert!(
                    self.d.pump(600, |g| node_id(g) == town && !g.native_class_ui_blocks_input()),
                    "必出角色拒收沒有返回原城鎮"
                );
                self.checkpoint("town_after_required_rejection", next, "town", true, &[]);
            } else {
                if let Err(err) = verify_parity_preparation_owner(&self.run, next, "0x31A2E") {
                    panic!("{err}");
                }
                assert!(
                    self.d.pump(600, |g| {
                        g.prep_selecting
                            && g.party_deploy.values().filter(|&&v| v).count() == 0
                            && !g.native_class_ui_blocks_input()
                    }),
                    "非城鎮必出拒收沒有重回零勾選選人"
                );
                self.checkpoint("selection_after_required_rejection", next, "preparation", true, &[]);
            }
            return;
        }
        assert!(
            g.prep_confirm && !g.prep_selecting && selected == g.prep_limit && g.prep_confirm_sel == 0,
            "正常選人尚未完成：selected={selected} quota={}",
            g.prep_limit
        );
        self.checkpoint("departure_confirmation", action.seq, "preparation", true, &[]);
    }

    fn checkpoint(&mut self, kind: &str, seq: i64, ui: &str, with_frame: bool, extra: &[String]) -> ParityCheckpoint {
        parity_checkpoint(&self.d.g, &self.log, self.skip_frames, kind, seq, ui, with_frame, extra)
    }

    fn ui(&self) -> String {
        parity_ui(&self.d.g)
    }

    fn key(&self, seq: i64) -> &str {
        self.keys.as_ref().and_then(|k| k.get(&seq)).map_or("", String::as_str)
    }

    /// Go `chapter_parity_replay_test.go:2327`：`note`。
    fn note(&mut self, action: &ParityAction, text: &str) {
        let g = &self.d.g;
        let cp = ParityCheckpoint {
            kind: action.kind.clone(),
            oracle_seq: action.seq,
            node: node_id(g),
            ui: parity_ui(g),
            gold: g.gold,
            rng_word: i64::from(g.native_rng_state),
            note: text.to_string(),
            ..Default::default()
        };
        parity_write(&self.log, cp);
    }

    /// Go `chapter_parity_replay_test.go:2332`：`syncRNG`。
    fn sync_rng(&mut self, action: &ParityAction) -> bool {
        let Some(word) = action.rng_word else {
            return false;
        };
        self.d.g.native_rng_state = word as u16;
        true
    }

    fn player_has_control(&self) -> bool {
        parity_player_has_control(&self.d.g, &self.battle)
    }

    fn pump_player_control(&mut self, budget: i64) -> bool {
        let battle = self.battle.clone();
        self.d.pump(budget, |g| parity_player_has_control(g, &battle))
    }

    /// Go `chapter_parity_replay_test.go:1576`：`settleTown`。
    pub(crate) fn settle_town(&mut self) {
        for frame in 0..JOURNEY_TOWN_SETTLE_MAX {
            let g = &self.d.g;
            if g.native_class_ui_job.is_none()
                && g.fade.is_none()
                && g.transition_reveal.is_none()
                && g.indexed_transition.is_none()
                && frame > 10
            {
                return;
            }
            ack_presents(&mut self.d.g);
            if let Err(err) = parity_update_game(&mut self.d) {
                panic!("Update：{err}");
            }
            // R5 階段 2 r5c：戰後 settleTown 的 gap 擷取點（只在 gap_scope 期間）。
            self.d.observe_r5c_gap("settle", true);
        }
    }

    /// Go `chapter_parity_replay_test.go:1590`：`enterTownOption`。
    fn enter_town_option(&mut self, selection: i64) {
        let g = &mut self.d.g;
        let (source, ok) = g.compose_native_town_frame();
        if ok {
            g.prep_prompt_source = Arc::new(source);
        }
        g.camp.as_mut().expect("campaign").advance(&format!("opt{selection}"));
        g.enter_node();
    }

    // 第 27 章 r3。死亡事件入口早於對白等待，不能用等待後的原版亂數檢查攻擊結算。
    fn verify_captain_attack_boundaries(&self, final_seq: i64) {
        let trace = read_jsonl(&self.run.join("eip-trace.jsonl")).expect("原版事件追蹤");
        let log = read_jsonl(&self.out.join("checkpoints.jsonl")).expect("重播檢查點");
        let attacks: Vec<_> = log.iter().filter(|r| r["kind"] == "attack_armed").collect();
        let results: Vec<_> = log.iter().filter(|r| r["kind"] == "attack_result").collect();
        let deaths: Vec<_> = trace.iter().filter(|r| r["eip"] == "0x358EA").collect();
        assert_eq!((attacks.len(), results.len(), deaths.len()), (2, 2, 2));
        let original =
            |seq| -> serde_json::Value { serde_json::from_slice(&oracle_checkpoint(&self.run, seq).unwrap()).unwrap() };
        for i in 0..2 {
            let armed = attacks[i]["oracle_seq"].as_i64().unwrap();
            let settled = results[i]["oracle_seq"].as_i64().unwrap();
            let entry = deaths[i]["control_seq"].as_i64().unwrap();
            assert!(armed < entry && entry <= settled && settled < final_seq);
            assert_eq!(attacks[i]["rng_synced"], true);
            assert_eq!(attacks[i]["rng_word"], original(armed)["view"]["rng_word"]);
            assert_eq!(results[i]["rng_synced"], false);
            let word = deaths[i]["rng_word"].as_u64().unwrap();
            assert_eq!(results[i]["rng_word"], word, "死亡事件入口 seq{entry}");
        }
        let dialogue = results[1];
        assert_eq!(dialogue["ui"], "dialogue");
        let view = &original(dialogue["oracle_seq"].as_i64().unwrap())["view"];
        for field in ["cursor", "camera"] {
            assert_eq!(dialogue[field][0], view[format!("{field}_x")]);
            assert_eq!(dialogue[field][1], view[format!("{field}_y")]);
        }
        let returned = original(final_seq);
        let word = returned["view"]["rng_word"].as_u64().unwrap();
        assert_eq!(view["rng_word"], word);
        if let Some(dir) = std::env::var_os("FD2_PARITY_CH27_RNG_RUN") {
            let dir = PathBuf::from(dir);
            for file in ["actions.jsonl", "control-history.jsonl"] {
                assert!(
                    std::fs::read(self.run.join(file)).unwrap() == std::fs::read(dir.join(file)).unwrap(),
                    "追蹤輸入不一致 {file}"
                );
            }
            let calls = read_jsonl(&dir.join("eip-trace.jsonl")).expect("第 27 章亂數追蹤");
            let end = trace.iter().find(|row| row["eip"] == "0x35927").unwrap();
            verify_dialogue_rng_calls(&calls, deaths[1], end);
        }
        let mut tail = trace.iter().skip_while(|r| r["eip"] != "0x35927");
        for pc in ["0x35927", "0x35822", "0x35935", "0x35822", "0x35943", "0x35822", "0x35992"] {
            let row = tail.next().expect("缺少三路增援追蹤");
            assert_eq!(row["eip"], pc);
            assert_eq!(row["rng_word"], word, "增援 {pc}");
        }
        assert_eq!(dialogue["rng_word"], self.d.g.native_rng_state, "增援期間改動戰鬥亂數");
    }

    /// Go `chapter_parity_replay_test.go:1107`：`mark`。
    fn mark(&mut self, action: &ParityAction) {
        match action.label.as_str() {
            "battle_start" => {
                if node(&self.d.g).is_some_and(|n| n.r#type == "preparation") {
                    assert!(
                        self.d.g.handle_native_preparation_input(NativePreparationInput {
                            enter: true,
                            ..Default::default()
                        })
                    );
                    assert!(
                        self.d.pump(600, |g| node(g).is_some_and(|n| n.r#type != "preparation")),
                        "確認出戰後未離開整備：{}",
                        ch01_blockers(&self.d.g)
                    );
                }
                let mut j = self.start_entry_trace.take().unwrap_or_else(new_journey_trace);
                let battle = self.battle.clone();
                self.d.drive_story(&mut j, |g| node_id(g) == battle);
                let battle = self.battle.clone();
                let jr = &mut j;
                if !self.d.pump(JOURNEY_STORY_FRAMES, |g| {
                    jr.observe(g);
                    if parity_player_has_control(g, &battle) {
                        return true;
                    }
                    if (g.battle_event.is_some() || g.native_turn_staging.is_some())
                        && !g.dialog.is_empty()
                        && story_enter_ready(g)
                    {
                        g.handle_battle_event_dialogue_input(true);
                    }
                    false
                }) {
                    panic!("戰場沒有交出操作權\n阻塞：{}", ch01_blockers(&self.d.g));
                }
                self.postbattle = node(&self.d.g).map(|n| n.on_win).unwrap_or_default();
                j.player_control = Some(j.milestone(&self.d.g, true));
                write_journey(&self.out.join("start-entry.json"), &j);
                self.checkpoint("battle_start", action.seq, "cursor", true, &[]);
            }
            "town_after_battle" | "town_after_retreat" => {
                self.ensure_town();
                self.checkpoint("town_after_battle", action.seq, "town", true, &[]);
            }
            "town_loaded" => {
                self.settle_town();
                self.checkpoint("town_loaded", action.seq, "town", true, &[]);
            }
            "departure_prompt" => {
                for _ in 0..5 {
                    if self.d.g.camp_sel == 2 {
                        break;
                    }
                    assert!(self.d.g.move_native_town_selection(1), "無法移到城鎮出口");
                }
                assert_eq!(self.d.g.camp_sel, 2);
                self.d.g.tick_input = TickInput { pressed: [Key::Enter].into(), ..Default::default() };
                assert!(self.d.g.camp_input());
                self.d.g.tick_input = TickInput::default();
                assert!(node(&self.d.g).is_some_and(|n| n.r#type == "preparation"));
                assert!(
                    self.d.pump(600, |g| g.native_preparation_prompt_active() && !g.native_class_ui_blocks_input())
                );
                self.checkpoint("departure_prompt", action.seq, "preparation", true, &[]);
            }
            "record_question" => self.mark_record_question(action),
            "record_slots" => self.mark_record_slots(action),
            "record_party_selection" => self.mark_record_party_selection(action),
            "before_clear_viewport" => self.mark_before_clear_viewport(action),
            "ending_entry" => self.mark_ending_entry(action),
            "ending_terminal" => {
                let terminal = self.d.g.native_ending.as_ref().is_some_and(|p| p.presenting_campaign_terminal());
                assert!(terminal, "終局mark缺少正常永久畫面owner");
                self.checkpoint(&format!("mark:{}", action.label), action.seq, "ending_terminal", false, &[]);
            }
            "captain_reinforcements_arrived" => {
                // #224 只驗 r3 鎖血診斷，不設定游標或鏡頭。
                assert!(self.d.hp_policy.is_some());
                verify_parity_preparation_owner(&self.run, action.seq, "0x117F8").expect("原版未交回游標");
                assert!(self.pump_player_control(JOURNEY_STORY_FRAMES), "增援未交回操作權");
                self.verify_captain_attack_boundaries(action.seq);
                let raw = oracle_checkpoint(&self.run, action.seq).unwrap();
                let oracle: serde_json::Value = serde_json::from_slice(&raw).unwrap();
                let st = self.d.g.st.as_ref().unwrap();
                assert_eq!(st.units.len(), 96);
                assert_eq!(st.native_event_state[16], 2);
                assert_eq!([24, 25, 26, 0].map(|i: usize| st.units[i].hp), [0, 0, 3200, 30420]);
                for i in 75..96 {
                    let u = &st.units[i];
                    let original = &oracle["units"][i];
                    assert_eq!(original["index"], i);
                    let raw = original["raw_hex"].as_str().unwrap();
                    assert!(u.has_native_record_byte8);
                    assert_eq!(u.native_record_byte8, u8::from_str_radix(&raw[16..18], 16).unwrap());
                    assert!(u.on_field && u.hp > 0);
                    assert_eq!(u.group, 3 + (i as i64 - 75) / 7);
                    assert_eq!(original["x"], u.x);
                    assert_eq!(original["y"], u.y);
                    assert_eq!(original["hp"], u.hp);
                    assert_eq!(original["camp"], native_camp_code(u.camp));
                }
                assert!(st.has_native_map_view_state);
                let view = st.native_map_view_state;
                for (name, value) in [
                    ("camera_x", view.camera_x),
                    ("camera_y", view.camera_y),
                    ("cursor_x", view.cursor_x),
                    ("cursor_y", view.cursor_y),
                    ("visible_x", view.visible_cursor_x),
                    ("visible_y", view.visible_cursor_y),
                ] {
                    assert_eq!(oracle["view"][name], value, "增援後 {name}");
                }
                let ui = self.ui();
                self.checkpoint(&format!("mark:{}", action.label), action.seq, &ui, false, &["修改路徑 E1".into()]);
            }
            "party_selection" => self.mark_party_selection(action),
            "departure_confirmation" => self.mark_departure_confirmation(action),
            "defeat_return_title" => self.verify_defeat_return_title(action),
            _ => {
                // 戰場裡的 mark 通常接在 await round>=N 之後：原版側已經推過敵方階段、回到下一回合的游標。
                let in_battle = self.d.g.camp.is_some()
                    && node_id(&self.d.g) == self.battle
                    && self.d.g.st.as_ref().is_some_and(|st| action.round > st.turn);
                if in_battle {
                    let (battle, round) = (self.battle.clone(), action.round);
                    if !self.d.pump(JOURNEY_STORY_FRAMES, |g| {
                        parity_player_has_control(g, &battle) && g.st.as_ref().unwrap().turn >= round
                    }) {
                        panic!(
                            "mark {}(seq {})：推不到第 {} 回合的操作權\n阻塞：{}",
                            action.label,
                            action.seq,
                            action.round,
                            ch01_blockers(&self.d.g)
                        );
                    }
                }
                let ui = self.ui();
                self.checkpoint(&format!("mark:{}", action.label), action.seq, &ui, true, &[]);
            }
        }
    }

    /// Go `chapter_parity_replay_test.go:2340`：`selectUnit`。
    fn select_unit(&mut self, action: &ParityAction) -> Option<UnitIdx> {
        if !self.pump_player_control(JOURNEY_STORY_FRAMES) {
            panic!("select(seq {})：玩家沒有操作權\n阻塞：{}", action.seq, ch01_blockers(&self.d.g));
        }
        // 先重走上一個動作到 select 之間的方向鍵：游標經過的格子會推 HUD anchor。
        self.replay_direction_keys(action);
        if !self.d.g.position_screenshot_cursor(action.at[0], action.at[1]) {
            panic!("select(seq {})：游標移不到 ({},{})", action.seq, action.at[0], action.at[1]);
        }
        self.d.g.confirm();
        let selected = self
            .d
            .g
            .sel
            .filter(|&s| unit_at(&self.d.g, s).x == action.at[0] && unit_at(&self.d.g, s).y == action.at[1]);
        if selected.is_none() {
            let (ui, note) = (
                self.ui(),
                format!(
                    "divergence: 原版在 ({},{}) 選到單位，重製端沒有（err={:?}）",
                    action.at[0], action.at[1], self.d.g.load_err
                ),
            );
            self.checkpoint("select", action.seq, &ui, true, &[note]);
            if self.d.g.sel.is_some() {
                self.release_selection();
            }
            if self.d.g.native_system_cursor_overlay || self.d.g.ring {
                // 空格上的 enter 開的是系統選單；等同原版側送 esc 退回地圖游標。
                self.d.pump(240, |g| !g.action_overlay_blocks_input());
                self.d.g.reset_action_overlay_lifecycle();
            }
            return None;
        }
        self.checkpoint("select", action.seq, "target", true, &[]);
        self.d.g.sel
    }

    /// Go `chapter_parity_replay_test.go:2371`：`releaseSelection`。
    fn release_selection(&mut self) {
        let g = &mut self.d.g;
        g.clear_native_player_movement();
        (g.sel, g.moved) = (None, false);
        g.reach.clear();
    }

    /// Go `chapter_parity_replay_test.go:2378`：`standDown`。
    fn stand_down(&mut self, action: &ParityAction, actor: Option<UnitIdx>) {
        let Some(actor) = actor.filter(|&a| self.d.g.sel == Some(a)) else {
            return;
        };
        if !self.d.g.ring {
            self.d.g.confirm();
            self.d.pump(240, |g| g.ring);
        }
        if !self.d.g.ring || !native_action_selectable(self.d.g.action_overlay_availability(), 3) {
            return;
        }
        self.d.g.ring_sel = 3;
        self.d.close_ring(Box::new(|g: &mut Game| g.finish_selected_wait()));
        self.d.pump(CH01_FRAME_BUDGET, |g| unit_at(g, actor).acted || unit_at(g, actor).hp <= 0);
        self.checkpoint("stand_down", action.seq, "cursor", false, &["divergence 之後就地待機".to_string()]);
    }

    /// Go `chapter_parity_replay_test.go:2396`：`moveUnit`。
    fn move_unit(&mut self, action: &ParityAction, actor: Option<UnitIdx>) -> bool {
        let Some(actor) = actor else {
            panic!("move(seq {})：沒有先 select", action.seq);
        };
        if !self.replay_cursor_keys(action) && !self.d.g.position_screenshot_cursor(action.to[0], action.to[1]) {
            panic!("move(seq {})：游標移不到 ({},{})", action.seq, action.to[0], action.to[1]);
        }
        if self.walk_started_early {
            self.walk_started_early = false;
        } else {
            if self.d.g.cur_x != action.to[0] || self.d.g.cur_y != action.to[1] {
                panic!(
                    "move(seq {})：照原版按鍵走完游標在 ({},{})，不是 ({},{})",
                    action.seq, self.d.g.cur_x, self.d.g.cur_y, action.to[0], action.to[1]
                );
            }
            self.d.g.confirm();
        }
        if self.d.g.walk.is_none() && !(self.d.g.ring && action.from == action.to) {
            let (ui, note) = (
                self.ui(),
                format!(
                    "divergence: ({},{})→({},{}) 原版接受、重製端拒絕（err={:?}）",
                    action.from[0], action.from[1], action.to[0], action.to[1], self.d.g.load_err
                ),
            );
            self.checkpoint("move", action.seq, &ui, true, &[note]);
            let (x, y) = (unit_at(&self.d.g, actor).x, unit_at(&self.d.g, actor).y);
            if !self.d.g.position_screenshot_cursor(x, y) {
                panic!("move(seq {})：分岔後游標移不回 ({x},{y})", action.seq);
            }
            self.stand_down(action, Some(actor));
            return false;
        }
        if !self.d.pump(CH01_FRAME_BUDGET, |g| g.walk.is_none()) {
            panic!("move(seq {})：移動動畫沒有結束", action.seq);
        }
        if !self.d.pump(240, |g| g.ring) {
            panic!("move(seq {})：走到 ({},{}) 之後沒有開指令環", action.seq, action.to[0], action.to[1]);
        }
        self.settle_action_overlay(action);
        self.checkpoint("move", action.seq, "ring", true, &[]);
        true
    }

    /// Go `chapter_parity_replay_test.go:2442`：`replayCursorKeys`。
    fn replay_cursor_keys(&mut self, action: &ParityAction) -> bool {
        if self.keys.is_none() {
            return false;
        }
        let mut walked = false;
        for seq in self.prev_seq + 1..action.seq {
            match self.key(seq).to_string().as_str() {
                "up" => self.d.g.move_map_cursor(0, -1),
                "down" => self.d.g.move_map_cursor(0, 1),
                "left" => self.d.g.move_map_cursor(-1, 0),
                "right" => self.d.g.move_map_cursor(1, 0),
                "enter" => {
                    let (at_x, at_y) = (self.d.g.cur_x, self.d.g.cur_y);
                    self.d.g.confirm();
                    if self.d.g.walk.is_some() {
                        // 驅動端有時在 enter 之後多等一格才確認進了指令環，move 就記在後一個 seq。
                        if at_x == action.to[0]
                            && at_y == action.to[1]
                            && self.only_idle_keys_until(seq + 1, action.seq)
                        {
                            self.walk_started_early = true;
                            return true;
                        }
                        panic!(
                            "move(seq {})：原版在 seq {seq} 的 enter 被拒絕，重製端卻接受並開始走行（游標 ({at_x},{at_y})）",
                            action.seq
                        );
                    }
                }
                _ => continue,
            }
            walked = true;
        }
        walked
    }

    /// Go `chapter_parity_replay_test.go:2490`：`replayDirectionKeys`。
    fn replay_direction_keys(&mut self, action: &ParityAction) {
        let previous = self.prev_seq.max(self.keys_consumed_through);
        let mut first_key = -1;
        for seq in previous + 1..action.seq {
            if matches!(self.key(seq), "up" | "down" | "left" | "right") {
                first_key = seq;
                break;
            }
        }
        if first_key < 0 {
            return;
        }
        let Ok(raw) = oracle_checkpoint(&self.run, first_key - 1) else {
            return;
        };
        let Ok(cp) = serde_json::from_slice::<serde_json::Value>(&raw) else {
            return;
        };
        if cp["view"]["cursor_x"].as_i64().unwrap_or_default() != self.d.g.cur_x
            || cp["view"]["cursor_y"].as_i64().unwrap_or_default() != self.d.g.cur_y
        {
            return;
        }
        for seq in previous + 1..action.seq {
            match self.key(seq) {
                "up" => self.d.g.move_map_cursor(0, -1),
                "down" => self.d.g.move_map_cursor(0, 1),
                "left" => self.d.g.move_map_cursor(-1, 0),
                "right" => self.d.g.move_map_cursor(1, 0),
                _ => {}
            }
        }
    }

    /// Go `chapter_parity_replay_test.go:2537`：`onlyIdleKeysUntil`。
    fn only_idle_keys_until(&self, from: i64, to: i64) -> bool {
        (from..to).all(|seq| self.key(seq).is_empty())
    }

    /// Go `chapter_parity_replay_test.go:2550`：`settleActionOverlay`。展開幀靠「這一幀被畫過」推進。
    fn settle_action_overlay(&mut self, action: &ParityAction) {
        let mut i = 0;
        while i < 240 && self.d.g.ring && self.d.g.action_overlay_blocks_input() {
            self.d.g.mark_action_overlay_drawn();
            if let Err(err) = parity_update_game(&mut self.d) {
                panic!("Update：{err}");
            }
            i += 1;
        }
        if self.d.g.ring && self.d.g.action_overlay_blocks_input() {
            panic!("{}(seq {})：指令環展開沒有完成", action.kind, action.seq);
        }
    }

    /// Go `chapter_parity_replay_test.go:2580`：`attack`。
    fn attack(&mut self, action: &ParityAction, actor: Option<UnitIdx>) -> Option<UnitIdx> {
        self.rejected_attack = false;
        let Some(actor) = actor else {
            panic!("attack(seq {})：沒有先 select", action.seq);
        };
        let available = self.d.g.action_overlay_availability();
        if !native_action_selectable(available, 0) {
            let u = unit_at(&self.d.g, actor);
            let (ui, note) = (
                self.ui(),
                format!(
                    "divergence: 原版可攻擊 ({},{})→({},{})，重製端指令環攻擊不可選 availability={}",
                    u.x,
                    u.y,
                    action.target[0],
                    action.target[1],
                    go_int_slice(&available)
                ),
            );
            self.checkpoint("attack_armed", action.seq, &ui, true, &[note]);
            self.wait_instead_of_attack(actor);
            return None;
        }
        self.d.g.ring_sel = 0;
        if !self.d.close_ring(Box::new(|g: &mut Game| g.begin_player_attack_targeting())) {
            panic!("attack(seq {})：指令環沒有收合", action.seq);
        }
        // #340：0x115B6 開頭先聚焦第一個候選，走完才收鍵；之後的方向鍵從聚焦後的格出發。
        self.settle_cursor_walk(&format!("attack(seq {})", action.seq));
        if !self.d.g.position_screenshot_cursor(action.target[0], action.target[1]) {
            panic!("attack(seq {})：游標移不到目標 ({},{})", action.seq, action.target[0], action.target[1]);
        }
        let mut target = None;
        for (i, u) in self.d.g.st.as_ref().unwrap().units.iter().enumerate() {
            if u.on_field && u.hp > 0 && u.x == action.target[0] && u.y == action.target[1] {
                target = Some(i);
            }
        }
        let Some(target) = target else {
            let (ui, note) = (
                self.ui(),
                format!("divergence: 原版攻擊目標格 ({},{}) 重製端沒有單位", action.target[0], action.target[1]),
            );
            self.checkpoint("attack_armed", action.seq, &ui, true, &[note]);
            let (x, y) = (unit_at(&self.d.g, actor).x, unit_at(&self.d.g, actor).y);
            if self.d.g.position_screenshot_cursor(x, y) {
                self.d.g.confirm();
                self.d.pump(240, |g| g.ring);
            }
            self.wait_instead_of_attack(actor);
            return None;
        };
        let mut extra = Vec::new();
        if self.sync_rng(action) {
            extra.push("rng_synced".to_string());
        }
        self.checkpoint("attack_armed", action.seq, "target", true, &extra);
        self.d.g.confirm();
        let g = &self.d.g;
        // #115：原版自己的格不通過0x115B6。射程外的格（第4章撤退r5 seq1003，弓兵貼身）同樣不通過，
        // 原版停在target等鍵後送Esc／Down／Enter待機；鍵序由finish_rejected_attack_from_keys核對。
        if g.st.as_ref().unwrap().has_native_map_view_state
            && g.sel == Some(actor)
            && g.moved
            && !g.ring
            && !unit_at(g, actor).acted
            && g.atk.is_none()
            && g.load_err.is_empty()
        {
            // 仍在target等鍵；不得強推acted。
            self.rejected_attack = true;
            return Some(target);
        }
        let hp = unit_at(g, target).hp;
        self.d.pump(CH01_FRAME_BUDGET, |g| {
            let t = unit_at(g, target);
            g.atk.is_none() && g.walk.is_none() && !g.ring && (t.hp != hp || t.hp <= 0 || unit_at(g, actor).acted)
        });
        // 擊倒有掉落時，原版在行動收尾前停在 0x1AA1D 的訊息等鍵處；先停在那裡讓檢查點拍到。
        if !self.d.pump(CH01_FRAME_BUDGET, |g| {
            let a = unit_at(g, actor);
            a.acted || a.hp <= 0 || g.native_death_reward_message_awaiting_key() || g.native_level_up_dialogue_at_wait()
        }) {
            let g = &self.d.g;
            panic!(
                "attack(seq {})：攻擊之後沒有行動完畢 msg={:?} atk={} ring={} moved={} acted={} target_hp={}\n阻塞：{}",
                action.seq,
                g.msg,
                g.atk.is_some(),
                g.ring,
                g.moved,
                unit_at(g, actor).acted,
                unit_at(g, target).hp,
                ch01_blockers(g)
            );
        }
        Some(target)
    }

    /// Go `chapter_parity_replay_test.go:2647`：`dismissNativeLevelUpDialogue`。
    fn dismiss_native_level_up_dialogue(&mut self) {
        if !self.d.pump(CH01_FRAME_BUDGET * 4, |g| {
            if g.native_level_up_dialogue.is_some() {
                g.step_native_level_up_dialogue(true);
            }
            g.native_level_up_dialogue.is_none()
        }) {
            panic!("升級對話推不完\n阻塞：{}", ch01_blockers(&self.d.g));
        }
    }

    /// Go `chapter_parity_replay_test.go:2660`：`waitInsteadOfAttack`。
    fn wait_instead_of_attack(&mut self, actor: UnitIdx) {
        if self.d.g.ring && native_action_selectable(self.d.g.action_overlay_availability(), 3) {
            self.d.g.ring_sel = 3;
            self.d.close_ring(Box::new(|g: &mut Game| g.finish_selected_wait()));
            self.d.pump(CH01_FRAME_BUDGET, |g| unit_at(g, actor).acted || unit_at(g, actor).hp <= 0);
        }
    }

    /// Go `chapter_parity_replay_test.go:2670`：`finishRejectedAttackFromKeys`（#115）。原版自己的格不通過
    /// 0x115B6、停在選目標；之後原版送 Esc／Down／Enter 取消並待機，重製端走正式取消 owner 與指令環待機。
    fn finish_rejected_attack_from_keys(&mut self, action: &ParityAction, actor: Option<UnitIdx>) {
        let mut keys = Vec::new();
        let mut last = action.seq;
        let mut seq = action.seq + 1;
        while seq <= action.seq + 64 && keys.len() < 3 {
            let key = self.key(seq).to_string();
            if !key.is_empty() {
                keys.push(key);
                last = seq;
            }
            seq += 1;
        }
        if keys != ["esc", "down", "enter"] {
            panic!("rejected attack(seq {})：沒有原版取消／待機鍵序 {keys:?}", action.seq);
        }
        let Some(actor) = actor.filter(|&a| self.d.g.sel == Some(a)) else {
            panic!("rejected attack(seq {})：正式取消owner拒收", action.seq);
        };
        if !self.d.g.return_player_attack_target_to_ring() {
            panic!("rejected attack(seq {})：正式取消owner拒收", action.seq);
        }
        // 0x18FA4 的游標回位走完才開環。
        let mut i = 0;
        while i < 600 && self.d.g.native_cursor_walk.is_some() {
            if let Err(err) = parity_update_game(&mut self.d) {
                panic!("Update：{err}");
            }
            i += 1;
        }
        if self.d.g.native_cursor_walk.is_some() {
            panic!("rejected attack(seq {})：游標回位沒有完成", action.seq);
        }
        self.settle_action_overlay(action);
        self.wait_instead_of_attack(actor);
        if !unit_at(&self.d.g, actor).acted {
            panic!("rejected attack(seq {})：正常指令環待機未完成", action.seq);
        }
        self.keys_consumed_through = last;
    }

    /// R8 新增：把正在走的 0x12CEA 逐格聚焦跑完。
    fn settle_cursor_walk(&mut self, what: &str) {
        let mut i = 0;
        while i < 600 && self.d.g.native_cursor_walk.is_some() {
            if let Err(err) = parity_update_game(&mut self.d) {
                panic!("Update：{err}");
            }
            i += 1;
        }
        if self.d.g.native_cursor_walk.is_some() {
            panic!("{what}：選目標開頭的聚焦沒有走完");
        }
    }

    /// Go `chapter_parity_replay_test.go:2693`：`checkpointAttackResult`。
    fn checkpoint_attack_result(&mut self, action: &ParityAction, actor: Option<UnitIdx>) {
        if self.rejected_attack {
            let ui = self.ui();
            self.checkpoint("attack_result", action.seq, &ui, true, &[]);
            self.finish_rejected_attack_from_keys(action, actor);
            self.rejected_attack = false;
            return;
        }
        let battle = self.battle.clone();
        let death_dialogue_open =
            |g: &Game| (g.battle_event.is_some() || g.native_turn_staging.is_some()) && !g.dialog.is_empty();
        let settled = |g: &Game| {
            parity_player_has_control(g, &battle)
                || g.native_death_reward_message_awaiting_key()
                || g.native_level_up_dialogue_at_wait()
                || death_dialogue_open(g)
                || !g.result.is_empty()
                || node_id(g) != battle
        };
        self.d.pump(CH01_FRAME_BUDGET, |g| settled(g));
        if death_dialogue_open(&self.d.g) {
            // 對白一出現就停下，不按鍵推到這一頁打完字。
            let mut frame = 0;
            while frame < CH01_FRAME_BUDGET && !story_enter_ready(&self.d.g) {
                ack_presents(&mut self.d.g);
                if let Err(err) = parity_update_game(&mut self.d) {
                    panic!("Update：{err}");
                }
                frame += 1;
            }
        }
        let ui = self.ui();
        self.checkpoint("attack_result", action.seq, &ui, true, &[]);
        if death_dialogue_open(&self.d.g) {
            self.d.pump(CH01_FRAME_BUDGET, |g| {
                parity_player_has_control(g, &battle)
                    || g.native_death_reward_message_awaiting_key()
                    || g.native_level_up_dialogue_at_wait()
                    || !g.result.is_empty()
                    || node_id(g) != battle
            });
        }
        // 原版側驅動端在 attack_result 之後對每個等鍵處送 enter，直到回到游標才做下一個動作。
        for _ in 0..8 {
            if self.d.g.native_level_up_dialogue.is_some() {
                self.dismiss_native_level_up_dialogue();
            } else if self.d.g.native_death_reward_message_awaiting_key() {
                self.d.g.acknowledge_native_death_reward_message();
                self.d.pump(CH01_FRAME_BUDGET, |g| g.native_system_end_turn_ui.is_none());
            } else {
                return;
            }
            self.d.pump(CH01_FRAME_BUDGET, |g| settled(g));
        }
        panic!("attack_result(seq {})：攻擊之後的等鍵訊息按不完\n阻塞：{}", action.seq, ch01_blockers(&self.d.g));
    }

    /// Go `chapter_parity_replay_test.go:2751`：`waitUnit`。
    fn wait_unit(&mut self, action: &ParityAction, actor: Option<UnitIdx>) {
        let Some(actor) = actor else {
            panic!("wait(seq {})：沒有先 select", action.seq);
        };
        let available = self.d.g.action_overlay_availability();
        if !native_action_selectable(available, 3) {
            panic!("wait(seq {})：待機不可選 availability={}", action.seq, go_int_slice(&available));
        }
        self.d.g.ring_sel = 3;
        if !self.d.close_ring(Box::new(|g: &mut Game| g.finish_selected_wait())) {
            panic!("wait(seq {})：指令環沒有收合", action.seq);
        }
        // 待機在寶物格會停在 0x190AC 的取得提示；原版側的 wait 檢查點是在提示問句等鍵時取的。
        let mut checkpointed = false;
        let (log, skip_frames, seq) = (self.log.clone(), self.skip_frames, action.seq);
        let ok = self.d.pump(CH01_FRAME_BUDGET, |g| {
            if !checkpointed
                && g.native_system_end_turn_confirm
                && g.native_class_ui_job.is_none()
                && g.native_system_end_turn_ui.as_ref().and_then(|s| s.treasure.as_ref()).is_some_and(|t| !t.await_ack)
            {
                parity_checkpoint(g, &log, skip_frames, "wait", seq, "treasure", true, &[]);
                checkpointed = true;
            }
            answer_native_treasure_prompt(g);
            let a = unit_at(g, actor);
            (a.acted && g.native_level_up_dialogue.is_none() && g.native_field_event_pending.is_none()) || a.hp <= 0
        });
        if !ok {
            panic!("wait(seq {})：待機之後沒有行動完畢\n阻塞：{}", action.seq, ch01_blockers(&self.d.g));
        }
        if !checkpointed {
            // selector0事件在Acted之後同步開對白。原版wait可停在第一段等鍵；不按鍵先等文字發布。
            if self.d.g.battle_event.is_some() {
                let mut frame = 0;
                while frame < CH01_FRAME_BUDGET && !story_enter_ready(&self.d.g) {
                    ack_presents(&mut self.d.g);
                    if let Err(err) = parity_update_game(&mut self.d) {
                        panic!("wait事件對白Update：{err}");
                    }
                    frame += 1;
                }
                if !story_enter_ready(&self.d.g) {
                    panic!("wait(seq {})：事件對白未到等鍵", action.seq);
                }
            }
            let ui = self.ui();
            self.checkpoint("wait", action.seq, &ui, true, &[]);
        }
    }

    /// Go `chapter_parity_replay_test.go:2888`：`endTurn`。
    fn end_turn(&mut self, action: &ParityAction, stop_before_ai: bool) {
        if node_id(&self.d.g) != self.battle || !self.d.g.result.is_empty() {
            self.note(action, "end_turn 時已不在戰場");
            return;
        }
        // 全員行動完原版會自己換手（0x13565）；先等到玩家重新拿到操作權，再照原版送 END。
        let battle = self.battle.clone();
        assert!(
            self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty() || parity_player_has_control(g, &battle)),
            "end_turn(seq {})：上一個動作未交回操作權\n阻塞：{}",
            action.seq,
            ch01_blockers(&self.d.g)
        );
        if !self.d.g.result.is_empty() {
            self.note(action, "end_turn 前戰鬥已分出勝負");
            return;
        }
        let mut extra = Vec::new();
        if self.sync_rng(action) {
            extra.push("rng_synced".to_string());
        }
        // 驅動端開系統選單前先把游標推到空格；before_seq 之後的方向鍵是選單內移動，不重走。
        if let Some(before_seq) = action.before_seq
            && action.at.len() == 2
            && let Some(st) = self.d.g.st.as_ref().filter(|st| st.has_native_map_view_state)
        {
            // `battle::State` 有私有欄位，不能用結構更新語法（A 組「fd2-rules／fd2-campaign 缺口」）。
            #[allow(clippy::field_reassign_with_default)]
            let mut probe = battle::State::default();
            (probe.w, probe.h) = (st.w, st.h);
            probe.native_map_view_state = st.native_map_view_state;
            probe.has_native_map_view_state = true;
            let mut steps = Vec::new();
            for seq in self.prev_seq + 1..before_seq {
                let step = match self.key(seq) {
                    "up" => Some((0, -1)),
                    "down" => Some((0, 1)),
                    "left" => Some((-1, 0)),
                    "right" => Some((1, 0)),
                    _ => None,
                };
                if let Some((dx, dy)) = step {
                    probe.move_native_map_cursor(dx, dy);
                    steps.push((dx, dy));
                }
            }
            if !steps.is_empty() {
                if probe.native_map_view_state.cursor_x == action.at[0]
                    && probe.native_map_view_state.cursor_y == action.at[1]
                {
                    for (dx, dy) in steps {
                        self.d.g.move_map_cursor(dx, dy);
                    }
                } else {
                    let view = &self.d.g.st.as_ref().unwrap().native_map_view_state;
                    let text = format!(
                        "END 前 {} 個方向鍵從 ({},{}) 走不到 at ({},{})，不重走",
                        steps.len(),
                        view.cursor_x,
                        view.cursor_y,
                        action.at[0],
                        action.at[1]
                    );
                    self.note(action, &text);
                }
            }
        }
        // 方向鍵可能使畫面快取失效。實際選單在下一幀才確認 END。
        ack_presents(&mut self.d.g);
        let before = self.d.g.st.as_ref().unwrap().turn;
        self.d.g.end_turn();
        if stop_before_ai {
            if !self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty() || (g.ai_busy && g.banner_t > 0)) {
                panic!("end_turn(seq {})：敵方回合沒有開始\n阻塞：{}", action.seq, ch01_blockers(&self.d.g));
            }
            let ui = self.ui();
            self.checkpoint("enemy_phase_start", action.seq, &ui, true, &extra);
            self.stopped_before_ai = true;
            return;
        }
        if !self.d.pump(CH01_FRAME_BUDGET * 6, |g| {
            !g.result.is_empty()
                || (!g.ai_busy
                    && g.native_turn_staging.is_none()
                    && g.st.as_ref().unwrap().turn > before
                    && parity_player_has_control(g, &battle))
        }) {
            let g = &self.d.g;
            panic!(
                "end_turn(seq {})：敵方回合沒有結束（turn {before}→{} aiBusy={}）\n阻塞：{}",
                action.seq,
                g.st.as_ref().unwrap().turn,
                g.ai_busy,
                ch01_blockers(g)
            );
        }
        if !self.d.g.result.is_empty() {
            let data = oracle_checkpoint(&self.run, action.seq).expect("讀 oracle checkpoint");
            let mid = parity_terminal_end_owner(&data).unwrap_or_else(|e| panic!("{e}"));
            // 沒有下一個玩家階段；只在 oracle 仍在 0x1A30B 時保留 END 自己的邊界。
            if mid {
                let ui = self.ui();
                self.checkpoint("end_turn", action.seq, &ui, false, &extra);
                return;
            }
        }
        let ui = self.ui();
        self.checkpoint("after_enemy_phase", action.seq, &ui, true, &extra);
    }

    fn verify_defeat_return_title(&mut self, action: &ParityAction) {
        assert_eq!(action.ui, "title", "原版敗北樣本未抵達標題選單");
        assert!(self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty()));
        let g = &mut self.d.g;
        assert_eq!(g.result, "lose");
        assert!(g.native_defeat.is_some() && !g.confirm_battle_result(), "確認鍵跳過敗北演出");

        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        let mut seen = Vec::new();
        for _ in 0..500 {
            let Some(job) = self.d.g.native_defeat.as_ref() else { break };
            let step = job.plan[job.pos as usize];
            if job.ramp.is_none()
                && step.kind == fdother::PendingCode1PresentationKind::WaitTick
                && matches!(step.count, 9 | 36)
                && seen.last() != Some(&step.count)
            {
                seen.push(step.count);
                eprintln!(
                    "defeat_hold={} indexed_sha256={} dac_sha256={}",
                    step.count,
                    sha256_hex_of(&job.vga),
                    sha256_hex_of(&job.dac)
                );
            }
            self.d.g.draw(&mut screen);
            parity_update_game(&mut self.d).expect("敗北演出更新");
            assert!(self.d.g.load_err.is_empty(), "{}", self.d.g.load_err);
        }
        assert_eq!(seen, [9, 36]);
        let g = &mut self.d.g;
        assert!(g.native_defeat.is_none() && g.title_needs_new_campaign && g.st.is_none() && !g.ai_busy);
        assert_eq!((g.title_phase.as_str(), g.cut_idx), ("cutscene", 0));
        for _ in 0..JOURNEY_TITLE_FRAMES {
            if g.title_phase == "menu" {
                break;
            }
            g.title_update();
        }
        assert_eq!((g.title_phase.as_str(), g.title_sel), ("menu", 0));
        let input_slot =
            std::fs::read(std::env::var_os("FD2_PARITY_SLOT").expect("敗北重播缺少建構槽")).expect("讀原始建構槽");
        let after = std::fs::read(native_current_save_path()).expect("讀敗北後 FD2.SAV");
        assert_eq!(sha256_hex_of(&input_slot), sha256_hex_of(&after), "敗北改寫原生存檔");
        self.checkpoint("defeat_return_title", action.seq, "title", false, &[]);
    }

    /// Go `chapter_parity_replay_test.go:2992`：`forceEnemyClear`。
    fn force_enemy_clear(&mut self, action: &ParityAction, next: Option<&ParityAction>) {
        let mut defer_result = next.is_some_and(|n| n.kind == "end_turn");
        if let Some(next) = next.filter(|_| defer_result) {
            if next.round != action.round
                || next.before_seq.is_none_or(|b| b <= action.seq)
                || verify_parity_preparation_owner(&self.run, action.seq, "0x117F8").is_err()
                || verify_parity_preparation_owner(&self.run, next.before_seq.unwrap(), "0x118C6").is_err()
            {
                panic!("clear→END 缺少同回合正常玩家游標來源");
            }
            let data = oracle_checkpoint(&self.run, next.seq).expect("讀 oracle checkpoint");
            defer_result = parity_terminal_end_owner(&data).unwrap_or_else(|e| panic!("{e}"));
        }
        let battle = self.battle.clone();
        if !self.stopped_before_ai {
            self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty() || parity_player_has_control(g, &battle));
        }
        self.stopped_before_ai = false;
        // 與 oracle 的 force_enemy_clear 相同的注入：把場上 camp 0 的 HP 寫成 0（明示的修改路徑）。
        let mut cleared = 0;
        let preserved = action.preserved_indices.clone();
        let policy = self.d.hp_policy.clone();
        if policy.is_none() && !preserved.is_empty() {
            panic!("清敵保留索引缺少鎖血綁定");
        }
        for (index, u) in self.d.g.st.as_mut().unwrap().units.iter_mut().enumerate() {
            if u.on_field && u.camp == battle::ENEMY && u.hp > 0 {
                if parity_preserves_enemy(policy.as_ref(), &preserved, index as i64) {
                    continue;
                }
                u.hp = 0;
                cleared += 1;
            }
        }
        if !preserved.is_empty() && action.cleared != Some(cleared) {
            panic!("保護清敵筆數不符：重製{cleared}，原版{:?}", action.cleared);
        }
        let ui = self.ui();
        self.checkpoint("force_enemy_clear", action.seq, &ui, false, &[format!("cleared={cleared}（修改路徑）")]);
        if defer_result {
            // Oracle remains in the cursor owner. The following normal END must execute selector1 events.
            return;
        }
        self.d.g.st.as_mut().unwrap().mark_native_dead_records();
        self.d.g.check_result();
        if self.d.g.ai_busy && self.d.g.result.is_empty() {
            self.d.pump(CH01_FRAME_BUDGET * 6, |g| !g.result.is_empty() || parity_player_has_control(g, &battle));
            self.d.g.check_result();
        }
    }

    /// Go `chapter_parity_replay_test.go:3054`：`currentTown`。
    pub(crate) fn current_town(&self) -> String {
        if self.battle_done { self.town_after.clone() } else { self.town.clone() }
    }

    /// Go `chapter_parity_replay_test.go:3061`：`ensureTown`。
    fn ensure_town(&mut self) {
        let id = node_id(&self.d.g);
        if id == self.current_town() {
            return;
        }
        if id == self.town_after {
            self.battle_done = true;
            return;
        }
        let target = self.town_after.clone();
        self.ensure_postbattle_node(&target);
    }

    /// Go `chapter_parity_replay_test.go:3074`：`ensurePostbattleNode`。
    ///
    /// R5 階段 2 r5c：局部黃金打開時，整段（戰後迴圈、`drive_story`、`settle_town`）的每個 `update` 之後擷取，
    /// 對應 Go 逐字複本插入的擷取點（`rust_golden_r5c_layers_test.rs`）。
    fn ensure_postbattle_node(&mut self, target: &str) {
        if let Some(capture) = self.d.r5c_layer_capture.as_mut() {
            capture.gap_scope = true;
        }
        if let Some(capture) = self.d.r5s_frame_capture.as_mut() {
            capture.gap_scope = true;
        }
        let mut frame = 0;
        while frame < 3000 && node_id(&self.d.g) == self.battle {
            let g = &mut self.d.g;
            ack_presents(g);
            if result_input_reachable(g) && g.confirm_battle_result() {
                break;
            }
            if (g.battle_event.is_some() || g.native_turn_staging.is_some()) && !g.dialog.is_empty() {
                g.handle_battle_event_dialogue_input(true);
            }
            if let Err(err) = parity_update_game(&mut self.d) {
                panic!("Update：{err}");
            }
            self.d.observe_r5c_gap("postbattle", true);
            frame += 1;
        }
        if node_id(&self.d.g) == self.battle {
            panic!("戰鬥沒有結束：result={:?}\n阻塞：{}", self.d.g.result, ch01_blockers(&self.d.g));
        }
        let ui = self.ui();
        self.checkpoint("battle_result", 0, &ui, true, &[]);
        let mut j = new_journey_trace();
        let target = target.to_string();
        self.d.drive_story(&mut j, |g| node_id(g) == target);
        self.battle_done = true;
        self.settle_town();
        if let Some(capture) = self.d.r5c_layer_capture.as_mut() {
            capture.gap_scope = false;
        }
        if let Some(capture) = self.d.r5s_frame_capture.as_mut() {
            capture.gap_scope = false;
        }
    }

    /// Go `chapter_parity_replay_test.go:3115`：`townProbe`。
    fn town_probe(&mut self, action: &ParityAction) {
        self.ensure_town();
        let delta = if action.r#move == "right" { -1 } else { 1 };
        if !self.d.g.move_native_town_selection(delta) {
            panic!("town_enter(seq {})：城鎮選擇無法移動", action.seq);
        }
        self.d.observe_r5c_gap("town_move", false);
        let selection = self.d.g.camp_sel;
        self.enter_town_option(selection);
        self.d.pump(120, |g| g.native_class_ui_job.is_none() && g.fade.is_none());
        let ui = self.ui();
        self.checkpoint("town_enter", action.seq, &ui, true, &[]);
        // 退回城鎮，與原版側的 esc 相同。
        let town = self.current_town();
        match node(&self.d.g).map(|n| n.r#type) {
            None => {}
            Some(t) if t == "shop" => self.d.g.leave_shop(),
            Some(t) if t == "church" => self.d.g.leave_church(),
            Some(t) if t == "hotel" => self.d.g.leave_hotel(),
            Some(t) if t == "preparation" => {
                // 出口提示答 NO：走正式輸入 owner（esc），與原版側送的鍵相同。
                self.d.g.handle_native_preparation_input(NativePreparationInput { escape: true, ..Default::default() });
                self.d.pump(240, |g| node_id(g) == town);
            }
            Some(t) if t == "town" => {}
            Some(_) => {
                let g = &mut self.d.g;
                g.camp.as_mut().unwrap().advance("cancel");
                g.native_town_hub_return = true;
                g.enter_node();
            }
        }
        self.d.pump(120, |g| node_id(g) == town);
        if node_id(&self.d.g) != town {
            panic!("town_enter(seq {})：離開選項 {selection} 之後沒有回到城鎮：{:?}", action.seq, node_id(&self.d.g));
        }
    }

    /// Go `chapter_parity_replay_test.go:3222`：`townSave`。
    fn town_save(&mut self, action: &ParityAction) {
        self.ensure_town();
        let slot = action.slot.unwrap_or(0);
        // 城鎮 hub 停在酒店（0 號）按 enter → 圖示選單 right 一格到存檔 → enter 開四槽列表 → enter 確認。
        let mut guard = 0;
        while self.d.g.camp_sel != 0 && guard < 8 {
            if !self.d.g.move_native_town_selection(1) {
                panic!("town_save(seq {})：城鎮選擇移不到酒店", action.seq);
            }
            self.d.observe_r5c_gap("town_move", false);
            guard += 1;
        }
        self.enter_town_option(0);
        self.d.pump(120, |g| g.native_class_ui_job.is_none() && g.fade.is_none());
        if node(&self.d.g).is_none_or(|n| n.r#type != "hotel") || self.d.g.native_hotel_mode != "menu" {
            panic!(
                "town_save(seq {})：沒有進到原生酒店選單（node={:?} mode={:?}）",
                action.seq,
                node_id(&self.d.g),
                self.d.g.native_hotel_mode
            );
        }
        // R5 階段 2 r5c：每次酒店輸入之後的 gap 擷取點（Go 逐字複本的插入行）。
        for _ in 0..NATIVE_HOTEL_SERVICE_SAVE {
            self.d.g.handle_native_hotel_input(NativeHotelInput { delta: 1, ..Default::default() });
            self.d.observe_r5c_gap("hotel_input", false);
        }
        self.d.g.handle_native_hotel_input(NativeHotelInput { enter: true, ..Default::default() });
        self.d.observe_r5c_gap("hotel_input", false);
        if self.d.g.native_hotel_mode != "slots" {
            panic!("town_save(seq {})：存檔列表沒有開（mode={:?}）", action.seq, self.d.g.native_hotel_mode);
        }
        while self.d.g.native_hotel_slot_sel < slot {
            self.d.g.handle_native_hotel_input(NativeHotelInput { down: true, ..Default::default() });
            self.d.observe_r5c_gap("hotel_input", false);
        }
        self.d.g.handle_native_hotel_input(NativeHotelInput { enter: true, ..Default::default() });
        self.d.observe_r5c_gap("hotel_input", false);
        if self.d.g.native_hotel_mode != "saved" {
            panic!(
                "town_save(seq {})：存檔後沒有「記錄儲存完畢」（mode={:?}）",
                action.seq, self.d.g.native_hotel_mode
            );
        }
        // 收據記的是寫回後整份 FD2.SAV 的 sha256（與 oracle 的 save_sha256 同一個算法）。
        let mut note = if let Some(err) = self.d.g.native_chapter_slot_save_err.as_ref() {
            format!("原版槽寫回失敗：{err}")
        } else {
            match std::fs::read(native_current_save_path()) {
                Err(err) => format!("原版槽寫回後讀不到 FD2.SAV：{err}"),
                Ok(raw) => format!("save_sha256={}", sha256_hex_of(&raw)),
            }
        };
        if let Err(err) = std::fs::metadata(save_slot_path(slot)) {
            note += &format!("；重製端自有存檔未寫出：{err}");
        }
        self.verify_chapter_slot_save(slot);
        self.checkpoint("town_save", action.seq, "hotel", true, &[note]);
        // 原版側接著 esc 三次回到城鎮：訊息 → 選單 → 離開。
        self.d.g.handle_native_hotel_input(NativeHotelInput { esc: true, ..Default::default() });
        self.d.observe_r5c_gap("hotel_input", false);
        self.d.g.handle_native_hotel_input(NativeHotelInput { esc: true, ..Default::default() });
        self.d.observe_r5c_gap("hotel_input", false);
        let town = self.current_town();
        self.d.pump(120, |g| node_id(g) == town);
        if node_id(&self.d.g) != town {
            panic!("town_save(seq {})：離開酒店後沒有回到城鎮：{:?}", action.seq, node_id(&self.d.g));
        }
    }

    fn shop_input(&mut self, key: Option<Key>, confirm: bool, expected_mode: &str) {
        let input = TickInput { pressed: key.into_iter().collect(), ..Default::default() };
        self.d.g.handle_native_shop_input(&input, confirm);
        assert!(
            self.d.pump(700, |g| g.native_shop_ui_job.is_none() && g.fade.is_none()),
            "商店未完成演出，預期模式 {expected_mode}"
        );
        assert_eq!(self.d.g.native_shop_mode, expected_mode, "{}", self.d.g.msg);
    }

    fn shop_sell(&mut self, action: &ParityAction) {
        self.ensure_town();
        for _ in 0..6 {
            if self.d.g.camp_sel == 1 {
                break;
            }
            assert!(self.d.g.move_native_town_selection(1));
        }
        assert_eq!(self.d.g.camp_sel, 1, "武器店選項無法到達");
        self.enter_town_option(1);
        assert!(self.d.pump(700, |g| g.native_shop_ui_job.is_none() && g.fade.is_none()));
        assert_eq!(self.d.g.native_shop_mode, "menu");
        self.checkpoint("shop_menu", action.seq, "shop", false, &[]);
        let gold = self.d.g.gold;
        self.shop_input(Some(Key::ArrowRight), false, "menu");
        self.shop_input(None, true, "sell_roster");
        self.shop_input(None, true, "sell_items");
        self.shop_input(None, true, "sell_confirm");
        self.shop_input(None, true, "sell_roster");
        if let (Some(before), Some(after)) = (action.gold_before, action.gold_after) {
            assert_eq!(self.d.g.gold - gold, after - before, "販賣入帳金額");
        }
        self.d.g.leave_shop();
        self.settle_town();
        self.checkpoint("shop_sell", action.seq, "town", true, &[]);
    }

    fn secret_shop(&mut self, action: &ParityAction) {
        self.ensure_town();
        // 原版的快捷鍵由 Rust 已接線的工具列按鈕取代。先移入上緣展開，再點按入口。
        let hover = TickInput { cursor: (624, 2), ..Default::default() };
        let click = TickInput { cursor: (624, 10), mouse_left_just_pressed: true, ..Default::default() };
        assert!(self.d.g.update_toolbar(&hover, true));
        assert!(self.d.g.update_toolbar(&click, true));
        assert!(self.d.pump(700, |g| g.native_shop_ui_job.is_none() && g.fade.is_none()));
        assert_eq!(self.d.g.native_shop_mode, "menu", "工具列祕密商店無法開啟");
        self.checkpoint("secret_shop", action.seq, "shop", true, &[]);
        self.d.g.leave_shop();
        self.settle_town();
    }

    fn shop_buy(&mut self, action: &ParityAction) {
        self.ensure_town();
        for _ in 0..6 {
            if self.d.g.camp_sel == 3 {
                break;
            }
            assert!(self.d.g.move_native_town_selection(1));
        }
        assert_eq!(self.d.g.camp_sel, 3, "道具店選項無法到達");
        self.enter_town_option(3);
        assert!(self.d.pump(700, |g| g.native_shop_ui_job.is_none() && g.fade.is_none()));
        assert_eq!(self.d.g.native_shop_mode, "menu");
        let gold = self.d.g.gold;
        for mode in ["purchase", "confirm", "recipient_consumable", "purchase"] {
            self.shop_input(None, true, mode);
        }
        if let (Some(before), Some(after)) = (action.gold_before, action.gold_after) {
            assert_eq!(self.d.g.gold - gold, after - before, "購買扣款金額");
        } else {
            assert!(self.d.g.gold < gold, "購買未扣款");
        }
        self.d.g.leave_shop();
        self.settle_town();
        self.checkpoint("shop_buy", action.seq, "town", true, &[]);
    }

    /// Go `TestChapterParityReplay` 的動作迴圈（`chapter_parity_replay_test.go:972`..`1036`）。
    fn run_actions(&mut self, actions: &[ParityAction]) {
        let (mut actor, mut skip_unit): (Option<UnitIdx>, bool) = (None, false);
        for (i, action) in actions.iter().enumerate() {
            if skip_unit {
                if matches!(action.kind.as_str(), "move" | "stay" | "attack" | "attack_result" | "wait" | "cancel") {
                    self.note(action, "skipped after divergence");
                    continue;
                }
                skip_unit = false;
            }
            match action.kind.as_str() {
                "mark" => self.mark(action),
                "select" => {
                    actor = self.select_unit(action);
                    skip_unit = actor.is_none();
                }
                "move" => {
                    if !self.move_unit(action, actor) {
                        skip_unit = true;
                    }
                }
                "stay" => {
                    assert!(actor.is_some(), "stay(seq {}) 缺少角色", action.seq);
                    self.replay_cursor_keys(action);
                    self.d.g.confirm();
                    assert!(self.d.pump(240, |g| g.ring), "stay(seq {}) 未開啟指令環", action.seq);
                    self.settle_action_overlay(action);
                    self.checkpoint("stay", action.seq, "ring", true, &[]);
                }
                "attack" => {
                    if self.attack(action, actor).is_none() {
                        skip_unit = true;
                    }
                }
                "attack_result" => self.checkpoint_attack_result(action, actor),
                "wait" => self.wait_unit(action, actor),
                "end_turn" => {
                    let mut stop_before_ai = false;
                    if let Some(next) = actions.get(i + 1).filter(|n| n.kind == "force_enemy_clear") {
                        stop_before_ai = parity_clear_before_ai(action, next).unwrap_or_else(|e| panic!("{e}"));
                    }
                    self.end_turn(action, stop_before_ai);
                }
                "force_enemy_clear" => self.force_enemy_clear(action, actions.get(i + 1)),
                "town_enter" => self.town_probe(action),
                "town_save" => self.town_save(action),
                "shop_sell" => self.shop_sell(action),
                "secret_shop" => self.secret_shop(action),
                "shop_buy" => self.shop_buy(action),
                "hp_lock" => self.update_hp_locks(action),
                "end_turns_until_town" => self.end_turns_until_town(action),
                "preparation_save" => self.preparation_save(action),
                "item_use" => self.use_self_restore_item(action, actor),
                "cancel" => self.cancel_unit(action),
                "ending_terminal" => self.finish_ending(action),
                _ => self.note(action, "unhandled action kind"),
            }
            if !self.d.g.load_err.is_empty() {
                panic!(
                    "動作 {}(seq {}) 之後執行期錯誤：{}\n阻塞：{}",
                    action.kind,
                    action.seq,
                    self.d.g.load_err,
                    ch01_blockers(&self.d.g)
                );
            }
            self.prev_seq = action.seq;
        }
    }
}

/// Go `chapter_parity_replay_test.go:743`：`observeGrowthRoll`。每一次升級成長擲骰前把原版側下一筆 0x1E54A 的
/// rng_word 抄過來；原版側沒有更多收據就照重製端目前的狀態擲。
fn observe_growth_roll(growth: &Mutex<ParityGrowthState>, state: u16) -> u16 {
    let mut growth = growth.lock().unwrap();
    if growth.cursor >= growth.entries.len() {
        return state;
    }
    let entry = growth.entries[growth.cursor];
    growth.cursor += 1;
    entry.rng_word as u16
}

/// Go `chapter_parity_replay_test.go:755`：`observeAIPlan`。每個 AI 計畫產生後對齊 RNG。
fn observe_ai_plan(
    g: &mut Game,
    plan: &battle::AIPlan,
    ai: &Mutex<ParityAIState>,
    log: &Mutex<ParityLog>,
    skip_frames: bool,
) {
    let mut ai = ai.lock().unwrap();
    let Some(u) = plan.u else {
        return;
    };
    if ai.cursor >= ai.entries.len() {
        return;
    }
    let index = u as i64;
    let entry = ai.entries[ai.cursor];
    if std::env::var("FD2_PARITY_AI_DIAGNOSTICS").unwrap_or_default() == "1" {
        eprintln!(
            "AI plan diagnostic: turn={} entry={} seq={} actor={index} rng_before={} rng_entry={}",
            g.st.as_ref().map_or(0, |st| st.turn),
            ai.cursor,
            entry.control_seq,
            g.native_rng_state,
            entry.rng_word
        );
    }
    if entry.unit == index {
        ai.cursor += 1;
        g.native_rng_state = entry.rng_word as u16;
        return;
    }
    ai.divergences += 1;
    let note = format!("divergence: 原版第 {} 個 AI 行動是 record {}，重製端是 record {index}", ai.cursor, entry.unit);
    parity_checkpoint(g, log, skip_frames, "ai_order", entry.control_seq, &parity_ui(g), false, &[note]);
    let start = ai.cursor + 1;
    for j in start..ai.entries.len().min(ai.cursor + 8) {
        if ai.entries[j].unit == index {
            ai.cursor = j + 1;
            g.native_rng_state = ai.entries[j].rng_word as u16;
            return;
        }
    }
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

/// Go `chapter_parity_replay_test.go:802`：`TestChapterParityReplay`。
///
/// 父行程檢查 `FD2_PARITY_*`、把建構槽複製到輸出目錄當可寫覆蓋層，再以 Go `t.Setenv` 的那組環境變數
/// 在子行程執行重播（F 組 `f_child_env`）。缺環境變數時與 Go `t.Skip` 相同，印「略過」後返回。
#[test]
#[ignore = "章重播：由 tools/rust_parity_ch01.sh 以 --ignored 執行"]
fn test_chapter_parity_replay() {
    let (chapter_text, slot, run, out) =
        (env("FD2_PARITY_CHAPTER"), env("FD2_PARITY_SLOT"), env("FD2_PARITY_ORACLE_RUN"), env("FD2_PARITY_OUT"));
    if chapter_text.is_empty() || slot.is_empty() || run.is_empty() || out.is_empty() {
        eprintln!("略過：需要 FD2_PARITY_CHAPTER／FD2_PARITY_SLOT／FD2_PARITY_ORACLE_RUN／FD2_PARITY_OUT");
        return;
    }
    let chapter: i64 = chapter_text.parse().unwrap_or(0);
    if !(1..=30).contains(&chapter) {
        panic!("FD2_PARITY_CHAPTER={chapter_text:?}");
    }
    let mut entry_mode = env("FD2_PARITY_ENTRY");
    if entry_mode.is_empty() {
        entry_mode = "load".to_string();
    }
    if entry_mode != "load" && (entry_mode != "start" || chapter != 1) {
        panic!("FD2_PARITY_ENTRY={entry_mode:?}；START只適用首章");
    }
    let (run, out) = (PathBuf::from(run), PathBuf::from(out));
    let slot_copy = out.join("FD2.SAV");
    let child = std::env::var_os("FD2_GAME_F_TEST_DIR").is_some();
    if !child {
        std::fs::create_dir_all(&out).expect("建立輸出目錄");
        // 建構槽是唯讀輸入；酒店存檔要寫回同一份 FD2.SAV，所以在輸出目錄放一份複本當可寫覆蓋層。
        let raw = std::fs::read(&slot).unwrap_or_else(|e| panic!("{slot}：{e}"));
        std::fs::write(&slot_copy, raw).expect("寫 FD2.SAV 複本");
    }
    let slot_copy_env = slot_copy.clone();
    let Some(_data_home) = f_child_env(module_path!(), "test_chapter_parity_replay", move |dir| {
        vec![
            ("FD2_TITLE", "1".into()),
            ("FD2_SEED", "4".into()),
            ("FD2_MUTE", "1".into()),
            ("FD2_CAMPAIGN", CANONICAL_CAMPAIGN_REFERENCE.into()),
            ("FD2_SHOT_AI", "1".into()),
            ("FD2_NATIVE_SAVE", slot_copy_env.clone().into_os_string()),
            ("FD2_CUTSCENE_LOG", "1".into()),
            ("XDG_DATA_HOME", dir.as_os_str().to_os_string()),
        ]
    }) else {
        return;
    };
    run_chapter_parity_replay(chapter, &entry_mode, &run, &out);
}

/// `TestChapterParityReplay` 在 `t.Setenv` 之後的本體（子行程）。
fn run_chapter_parity_replay(chapter: i64, entry_mode: &str, run: &Path, out: &Path) {
    let mut actions = read_parity_actions(&run.join("actions.jsonl"));
    if actions.is_empty() {
        panic!("actions.jsonl 是空的");
    }
    let keys = read_parity_control_keys(&run.join("control-history.jsonl"));
    let legacy_end_sources =
        recover_parity_legacy_end_sources(run, &mut actions, keys.as_ref()).expect("核對舊版 END 的原版來源");
    let frame_setting = env("FD2_PARITY_CAPTURE_FRAMES");
    if !frame_setting.is_empty() && frame_setting != "0" && frame_setting != "1" {
        panic!("FD2_PARITY_CAPTURE_FRAMES={frame_setting:?}；只允許0或1");
    }
    if frame_setting != "0" {
        todo!(
            "R8: chapter_parity_replay_test.go:1696 frame（320×200 索引畫格變體，原版收據層；R5 黃金畫格與第一章 Rust 重播以 FD2_PARITY_CAPTURE_FRAMES=0 執行）"
        )
    }
    let g = load_game().expect("loadGame");
    // R5 r5f：Go 黃金載入了系統的 NotoSansCJK-Regular.ttc；Rust 端要求同一檔（缺檔照 FD2_REQUIRE_ORIGINAL）。
    require_golden_font(&g);
    if !g.load_err.is_empty() {
        panic!("{}", g.load_err);
    }
    let hp_policy = actions.iter().any(|a| a.kind == "hp_lock").then(ParityHPLockPolicy::default);
    let settings: BTreeMap<&str, serde_json::Value> = BTreeMap::from([
        ("go_seed", 4.into()),
        ("native_rng_initial", g.native_rng_state.into()),
        ("method", "AI／攻擊確認／END／升級比較點承接原版受控 RNG word".into()),
        ("legacy_end_sources", serde_json::to_value(&legacy_end_sources).unwrap()),
        ("capture_frames", (frame_setting != "0").into()),
        ("modified_path_hp_lock", hp_policy.is_some().into()),
        ("entry_mode", entry_mode.into()),
    ]);
    let mut raw = serde_json::to_vec_pretty(&settings).unwrap();
    raw.push(b'\n');
    std::fs::write(out.join("replay-settings.json"), raw).expect("寫 replay-settings.json");

    let file = File::create(out.join("checkpoints.jsonl")).expect("建立 checkpoints.jsonl");
    let log = Arc::new(Mutex::new(ParityLog { file, index: 0 }));
    let eip = run.join("eip-trace.jsonl");
    let ai =
        Arc::new(Mutex::new(ParityAIState { entries: read_parity_ai_entries(&eip, "0x13A9F"), ..Default::default() }));
    let growth = Arc::new(Mutex::new(ParityGrowthState {
        entries: read_parity_ai_entries(&eip, "0x1E54A"),
        ..Default::default()
    }));
    let skip_frames = frame_setting == "0";
    let mut r = ParityReplay {
        d: Driver {
            g,
            clock: VirtualFrameClock::default(),
            frame_capture: FrameCapture::from_env(),
            map_layer_capture: MapLayerCapture::from_env(),
            dialogue_layer_capture: DialogueLayerCapture::from_env(),
            r5p_layer_capture: R5pLayerCapture::from_env(),
            r5c_layer_capture: R5cLayerCapture::from_env(),
            ttf_layer_capture: TtfLayerCapture::from_env(),
            r5b_layer_capture: R5bLayerCapture::from_env(),
            r5h_layer_capture: R5hLayerCapture::from_env(),
            r5s_frame_capture: R5sFrameCapture::from_env(),
            hp_policy,
        },
        out: out.to_path_buf(),
        run: run.to_path_buf(),
        log: log.clone(),
        battle: format!("battle_ch{chapter:02}"),
        town: format!("town_ch{chapter:02}"),
        town_after: format!("town_ch{:02}", chapter + 1),
        preparation_after: format!("preparation_ch{:02}", chapter + 1),
        postbattle: String::new(),
        battle_done: false,
        ai: ai.clone(),
        growth: growth.clone(),
        keys,
        prev_seq: 0,
        keys_consumed_through: 0,
        rejected_attack: false,
        walk_started_early: false,
        stopped_before_ai: false,
        skip_frames,
        start_entry_trace: None,
        party_selection_seq: 0,
        ending_story_trace: None,
    };
    {
        let (ai, log) = (ai.clone(), log.clone());
        r.d.g.ai_plan_observer =
            Some(Box::new(move |g: &mut Game, plan: &battle::AIPlan| observe_ai_plan(g, plan, &ai, &log, skip_frames)));
        let growth = growth.clone();
        r.d.g.growth_roll_observer = Some(battle::Callback::new(Arc::new(move |_: &battle::Unit, state: u16| {
            observe_growth_roll(&growth, state)
        })));
    }
    let event79 = Arc::new(Mutex::new(ParityEvent79Rng::default()));
    if chapter == 29 {
        event79.lock().unwrap().entries = read_parity_ai_entries(&run.join("eip-trace.jsonl"), "0x35EE6");
        let (event79, run) = (event79.clone(), run.to_path_buf());
        r.d.g.native_turn_pair_rng_input =
            Some(Box::new(move |g: &mut Game, event: battle::NativeTurnEvent, state: u16| {
                event79.lock().unwrap().observe(&run, g, &event, state).map_err(|err| game_err!("{err}"))
            }));
    }
    // R5 階段 2 r5d：畫格擷取打開時照 Go 黃金的 rand.Seed(4) 接上全域亂數；關閉時維持 R4 的固定種子。
    if r.d.frame_capture.is_some()
        || r.d.map_layer_capture.is_some()
        || r.d.dialogue_layer_capture.is_some()
        || r.d.r5p_layer_capture.is_some()
        || r.d.r5c_layer_capture.is_some()
        || r.d.ttf_layer_capture.is_some()
        || r.d.r5b_layer_capture.is_some()
        || r.d.r5h_layer_capture.is_some()
        || r.d.r5s_frame_capture.is_some()
    {
        pin_global_rand(&mut r.d.g);
    }

    // 執行期失敗即關閉（loadErr）會讓 pump 直接失敗；離開前把它記成最後一筆 checkpoint（Go 的 defer）。
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if entry_mode == "start" {
            r.start_from_normal_title();
        } else {
            let g = &mut r.d.g;
            g.title_phase = "menu".into();
            g.title_sel = 0;
            assert!(g.apply_title_menu_event(TITLE_MENU_DOWN));
            assert!(g.apply_title_menu_event(TITLE_MENU_CONFIRM));
            for _ in 0..24 {
                g.apply_title_menu_event(TITLE_MENU_TICK);
            }
            assert!(g.apply_title_slot_event(TITLE_SLOT_CONFIRM), "讀取第一槽失敗：{}", g.msg);
            let standalone = node(g).is_some_and(|n| n.r#type == "preparation" && n.cancel.is_empty())
                && node_id(g) == format!("preparation_ch{chapter:02}");
            assert!(
                (node_id(g) == r.town || standalone) && g.load_err.is_empty(),
                "讀檔後節點為 {}，錯誤訊息為 {}",
                node_id(g),
                g.load_err
            );
        }
        r.settle_town();
        r.run_actions(&actions);
        let ai_state = ai.lock().unwrap();
        eprintln!(
            "AI 入口比較：原版 {} 筆、已消費 {} 筆、順序分岔 {} 筆",
            ai_state.entries.len(),
            ai_state.cursor,
            ai_state.divergences
        );
        let (total, cursor) = (ai_state.entries.len(), ai_state.cursor);
        drop(ai_state);
        if total > 0 && cursor != total {
            let ui = r.ui();
            r.checkpoint(
                "ai_order",
                0,
                &ui,
                false,
                &[format!("divergence: 原版 AI 入口 {total} 筆，重製只消費 {cursor} 筆")],
            );
        }
        {
            let state = event79.lock().unwrap();
            assert_eq!(
                state.cursor,
                state.entries.len(),
                "event79原版入口{}筆，重製只消費{}筆",
                state.entries.len(),
                state.cursor
            );
            if chapter == 29 {
                let path = out.join("replay-settings.json");
                let mut metadata: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).expect("讀 replay-settings.json")).unwrap();
                metadata["event79_rng_inputs"] = serde_json::to_value(&state.inputs).unwrap();
                metadata["event79_rng_method"] =
                    "正式consumer入口承接dosgolem35EE6原始rng_word；以入口前checkpoint核對原始回合，非整段骰序一致。"
                        .into();
                let mut raw = serde_json::to_vec_pretty(&metadata).unwrap();
                raw.push(b'\n');
                std::fs::write(&path, raw).expect("寫 replay-settings.json");
            }
        }
        if env("FD2_PARITY_DEFEAT_TAIL") == "1" {
            todo!("R8: chapter_parity_replay_test.go verifyObservedDefeatTail")
        }
        let (ui, with_frame) = (r.ui(), r.d.g.title_phase.is_empty());
        r.checkpoint("end", 0, &ui, with_frame, &[]);
        if actions.last().is_some_and(|action| action.kind == "mark" && action.label == "defeat_return_title") {
            let g = &mut r.d.g;
            let start = g.camp.as_ref().and_then(|runner| runner.c.as_ref()).expect("戰役已載入").start.clone();
            let before = std::fs::read(native_current_save_path()).expect("讀重新開始前存檔");
            assert!(g.apply_title_menu_event(TITLE_MENU_CONFIRM));
            for _ in 0..24 {
                g.apply_title_menu_event(TITLE_MENU_TICK);
            }
            assert_eq!(node_id(g), start);
            assert!(g.title_phase.is_empty() && !g.title_needs_new_campaign && g.load_err.is_empty(), "{}", g.msg);
            assert_eq!(std::fs::read(native_current_save_path()).expect("讀重新開始後存檔"), before);
        }
        if let Some(capture) = r.d.frame_capture.take() {
            capture.finish(serde_json::Map::new());
        }
        if let Some(capture) = r.d.map_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.dialogue_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.ttf_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.r5p_layer_capture.take() {
            let mut extra = serde_json::Map::new();
            extra.insert("scope".into(), "第一章受控重播的每個 pump 幀（同 TestRustGoldenFrames chapter 模式）".into());
            capture.finish("chapter", extra);
        }
        if let Some(capture) = r.d.r5c_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.r5b_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.r5h_layer_capture.take() {
            capture.finish();
        }
        if let Some(capture) = r.d.r5s_frame_capture.take() {
            capture.finish();
        }
    }));
    if let Err(panic) = outcome {
        let g = &r.d.g;
        if !g.load_err.is_empty() {
            let cp = ParityCheckpoint {
                kind: "runtime_error".to_string(),
                node: node_id(g),
                ui: parity_ui(g),
                gold: g.gold,
                rng_word: i64::from(g.native_rng_state),
                units: parity_units(g),
                note: format!("loadErr: {}", g.load_err),
                ..Default::default()
            };
            parity_write(&log, cp);
        }
        std::panic::resume_unwind(panic);
    }
}

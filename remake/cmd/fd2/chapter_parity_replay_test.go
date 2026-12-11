package main

import (
	"bufio"
	"bytes"
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"image"
	"image/color"
	"image/png"
	"log"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/hajimehoshi/ebiten/v2"
	"github.com/wicanr2/fd2_re/remake/internal/battle"
	"github.com/wicanr2/fd2_re/remake/internal/campaign"
	"github.com/wicanr2/fd2_re/remake/internal/ending"
	"github.com/wicanr2/fd2_re/remake/internal/fdother"
)

// 章重播（111 章工作單元的重製側）：從同一份建構槽由標題 LOAD 進城，照原版側
// 驅動器留下的語意動作（actions.jsonl）走同一組決定——選誰、走到哪、打誰、待機、
// END、清場、進哪棟建築——每一步寫出與 oracle 同形的 checkpoint（單位、回合、金幣、
// 亂數字組、節點）與 320×200 索引畫面。四個 gate 由 tools/verify_chapter_parity.py 判。
//
// 亂數：0x627B8 是行程級狀態，從標題畫面起就被各種演出消耗，兩側不可能逐 tick
// 對齊。所以在每個會擲骰的決定點（攻擊確認、END 換手）把原版當下的字組同步進
// 重製端，比的是「同一個字組下的結果」；同步之間的漂移由 verifier 另外列出。
//
// 環境變數：
//   FD2_PARITY_CHAPTER      章號（例：4）
//   FD2_PARITY_SLOT         建構槽 FD2.SAV（同一份餵給 dosgolem）
//   FD2_PARITY_ORACLE_RUN   dosgolem 輸出目錄（actions.jsonl、checkpoint-*.json）
//   FD2_PARITY_OUT          重製側輸出目錄
//   FD2_PARITY_DEFEAT_TAIL  設為 1 時另驗原版 current.json 的標題終態；不改整章四項門檻

type parityAction struct {
	HPLock           []parityHPLockTarget `json:"hp_lock"`
	Captured         []parityHPLockCell   `json:"captured"`
	PreservedIndices []int                `json:"preserved_indices"`
	Kind             string               `json:"kind"`
	Seq              int                  `json:"seq"`
	Round            int                  `json:"round"`
	RNGWord          *int                 `json:"rng_word"`
	Gold             *int                 `json:"gold"`
	At               []int                `json:"at"`
	From             []int                `json:"frm"`
	To               []int                `json:"to"`
	Target           []int                `json:"target"`
	Index            *int                 `json:"index"`
	UI               string               `json:"ui"`
	Move             string               `json:"move"`
	Probe            *int                 `json:"probe_index"`
	Cleared          *int                 `json:"cleared"`
	Slot             *int                 `json:"slot"`
	ItemID           *int                 `json:"item_id"`
	Moves            []string             `json:"moves"`
	Key              string               `json:"key"`
	Label            string               `json:"label"`
	// BeforeSeq 是 end_turn 開系統選單那個 enter 的 seq；在它之前的方向鍵是把游標推到空格。
	BeforeSeq *int `json:"before_seq"`
}

type parityUnit struct {
	Group       int  `json:"group,omitempty"`
	RecordByte8 *int `json:"record_byte8,omitempty"`
	// 診斷保留runtime陣列索引；不把敵軍的raw+8當持續角色身分。
	NativeIndex int `json:"native_index"`
	Camp        int `json:"camp"`
	X           int `json:"x"`
	Y           int `json:"y"`
	HP          int `json:"hp"`
	Identity    int `json:"identity"`
	Acted       int `json:"acted"`
	// PX／PY 是原版 record +0／+1（NativeMapPresentation），AI 用的是這一組座標。
	PX int `json:"px"`
	PY int `json:"py"`
}

type parityCheckpoint struct {
	HPLocks                 []parityHPLockCell             `json:"hp_locks,omitempty"`
	EventState              []byte                         `json:"event_state,omitempty"`
	RuntimeUnitCount        int                            `json:"runtime_unit_count,omitempty"`
	RuntimeGroups           map[int]int                    `json:"runtime_groups,omitempty"`
	Index                   int                            `json:"index"`
	Kind                    string                         `json:"kind"`
	OracleSeq               int                            `json:"oracle_seq"`
	Node                    string                         `json:"node"`
	UI                      string                         `json:"ui"`
	Round                   int                            `json:"round"`
	Gold                    int                            `json:"gold"`
	RNGWord                 int                            `json:"rng_word"`
	RNGSynced               bool                           `json:"rng_synced"`
	Cursor                  []int                          `json:"cursor"`
	Camera                  []int                          `json:"camera,omitempty"` // 原生地圖視圖的 camera（與 oracle view.camera_x/y 同義）
	Units                   []parityUnit                   `json:"units"`
	Frame                   string                         `json:"frame,omitempty"` // 相位 0；同名 -pK 為其他相位
	FrameHash               string                         `json:"indexed_sha256,omitempty"`
	PaletteCyclePhase       *int                           `json:"palette_cycle_phase,omitempty"` // 原版PNG的E0..EF與raw表完整匹配
	PaletteCycleWrite       *parityPaletteCycleWrite       `json:"palette_cycle_write,omitempty"`
	StageRowOffset          *int                           `json:"stage_row_offset,omitempty"`
	ActionOverlayCandidates []parityActionOverlayCandidate `json:"action_overlay_candidates,omitempty"`
	Note                    string                         `json:"note,omitempty"`
}

type parityReplay struct {
	t                 *testing.T
	g                 *Game
	out               string
	run               string // 原版側輸出目錄（checkpoint-NNNN.json）
	log               *os.File
	index             int
	battle            string
	town              string // LOAD 進的城鎮（本章戰前）
	townAfter         string // 戰後城鎮（原版 chapter 已推進，城鎮記錄是下一章的）
	preparationAfter  string // 已證實直接到下一章非城鎮整備的保存邊界
	postbattle        string // battle_start時由正式on_win讀取，不推猜節點名稱。
	battleDone        bool
	partySelectionSeq int // #84：正常選人起點；缺少此mark不推測部署
	// aiEntries 是原版側 eip-trace 的 0x13A9F 入口（每個 AI 單位行動一筆，含 rng_word）；
	// 重播在每個 AI 計畫產生後、執行前依序對齊 RNG。等待迴圈（死亡訊息、對白）會依
	// 虛擬時間消耗 0x4E893，回合內的 RNG 沒有辦法逐次對上，所以以「決策點」對齊。
	aiEntries          []parityAIEntry
	aiCursor           int
	aiOrderDivergences int
	// growthEntries 是 eip-trace 的 0x1E54A 入口（升級成長每一次會擲骰的欄位一筆）。
	// 升級訊息的等待迴圈同樣依時序吃亂數，所以每一次成長擲骰前都對齊一次。
	growthEntries   []parityAIEntry
	growthCursor    int
	turnPairEntries []parityAIEntry
	turnPairCursor  int
	turnPairInputs  []map[string]int
	// keys 是原版側 control-history.jsonl 的逐序號按鍵；move 用它重走驅動端在 select
	// 與 move 之間真正按過的方向鍵與被拒絕的 enter，鏡頭才會跟原版走到同一格。
	keys                map[int]string
	prevSeq             int // 上一個語意動作的 seq
	keysConsumedThrough int // 已依正式owner消費的取消／指令環鍵，不再當地圖方向
	rejectedAttack      bool
	// walkStartedEarly：重走按鍵時原版接受移動的那個 enter 早於 move 紀錄的 seq，走行已開始。
	walkStartedEarly bool
	// stoppedBeforeAI：上一個 END 停在敵方回合開始（下一個動作是 force_enemy_clear）。
	stoppedBeforeAI bool
	// currentSeq：正在寫畫面的檢查點對應的原版 seq。
	currentSeq                        int
	paletteCyclePhase                 *int
	paletteCycleWrite                 *parityPaletteCycleWrite
	stageRowOffset                    *int
	actionOverlayCandidatesProvenance []parityActionOverlayCandidate
	skipFrames                        bool
	endingStoryTrace                  *journeyTrace
	startEntryTrace                   *journeyTrace
}

// #144：只計已證實0x24D48的raw列旋轉，不讀影像或搜尋相位。
func parityCh23RowOffset(raw []byte, steps uint64) (int, error) {
	offset, previous := -1, uint64(0)
	presented, source := -1, ""
	scanner := bufio.NewScanner(bytes.NewReader(raw))
	for scanner.Scan() {
		var entry struct {
			Step  uint64   `json:"step"`
			EIP   string   `json:"eip"`
			EAX   string   `json:"eax"`
			Stack []string `json:"stack"`
		}
		if err := json.Unmarshal(scanner.Bytes(), &entry); err != nil {
			return 0, err
		}
		if entry.Step < previous {
			return 0, fmt.Errorf("stage trace順序錯誤")
		}
		previous = entry.Step
		if entry.Step > steps {
			break
		}
		if entry.EIP == "0x11EED" && offset >= 0 {
			if len(entry.Stack) < 7 {
				return 0, fmt.Errorf("stage copy返回參數缺失")
			}
			fullViewport := entry.Stack[1] == "0xA0504" && entry.Stack[2] == "0x140" &&
				entry.Stack[4] == "0x1C8" && entry.Stack[5] == "0x138" && entry.Stack[6] == "0xC0"
			if !fullViewport {
				if entry.Stack[0] == "0x11D3B" {
					return 0, fmt.Errorf("stage VGA copy參數未知")
				}
				continue
			}
			if source == "" && entry.Stack[0] != "0x11D3B" {
				return 0, fmt.Errorf("stage VGA work來源缺失")
			}
			pointer, err := strconv.ParseUint(entry.Stack[3], 0, 32)
			if err != nil || pointer == 0 {
				return 0, fmt.Errorf("stage VGA source無效")
			}
			// #150: a completed native viewport copy witnesses the current source.
			// Other callers may only publish the source already witnessed by 0x11D3B.
			if entry.Stack[0] != "0x11D3B" && source != entry.Stack[3] {
				presented = -1
				continue
			}
			source, presented = entry.Stack[3], offset
			continue
		}
		if entry.EIP != "0x24D48" {
			continue
		}
		latch, err := strconv.ParseUint(entry.EAX, 0, 8)
		if err != nil || latch < 1 || latch > 14 || len(entry.Stack) < 4 || entry.Stack[3] != "0x0" {
			return 0, fmt.Errorf("stage trace參數未知")
		}
		switch entry.Stack[2] {
		case "0x10842":
			offset = 0
			presented, source = -1, ""
		case "0x120B6":
		default:
			return 0, fmt.Errorf("stage trace返回caller未知")
		}
		if offset < 0 {
			return 0, fmt.Errorf("stage trace缺少loader")
		}
		offset = (offset + int(latch)) % fdother.NativeCh23StageHeight
	}
	if err := scanner.Err(); err != nil {
		return 0, err
	}
	if presented < 0 {
		return 0, fmt.Errorf("stage trace缺少完整VGA發布")
	}
	return presented, nil
}

// #153: the oracle defers PNG publication inside a viewport copy, keeping state steps.
// Only the first witnessed return of that same copy can advance the image boundary.
func parityCh23FrameSteps(raw []byte, steps uint64, deferred bool, eip string, chain []string) (uint64, error) {
	if !deferred || len(chain) == 0 || chain[0] != "0x11ED9" {
		return steps, nil
	}
	if len(chain) < 2 {
		return 0, fmt.Errorf("stage延後畫面的返回鏈缺失")
	}
	if chain[1] == "0x12103" { // stage-to-work memory copy preserves VGA.
		return steps, nil
	}
	ip, err := strconv.ParseUint(eip, 0, 32)
	if err != nil || ip < 0x373c4 || ip >= 0x37416 {
		return 0, fmt.Errorf("stage延後畫面不在已證實memcpy內")
	}
	scanner := bufio.NewScanner(bytes.NewReader(raw))
	for scanner.Scan() {
		var entry struct {
			Step  uint64   `json:"step"`
			EIP   string   `json:"eip"`
			Stack []string `json:"stack"`
		}
		if err := json.Unmarshal(scanner.Bytes(), &entry); err != nil {
			return 0, err
		}
		if entry.Step <= steps {
			continue
		}
		s := entry.Stack
		if entry.EIP != "0x11EED" || len(s) < 7 || s[0] != chain[1] ||
			s[1] != "0xA0504" || s[2] != "0x140" || s[4] != "0x1C8" || s[5] != "0x138" || s[6] != "0xC0" {
			return 0, fmt.Errorf("stage延後畫面的完整viewport返回未知")
		}
		return entry.Step, nil
	}
	if err := scanner.Err(); err != nil {
		return 0, err
	}
	return 0, fmt.Errorf("stage延後畫面缺少copy完成邊界")
}

func (r *parityReplay) oracleCh23RowOffset() (int, error) {
	var cp struct {
		Steps    uint64   `json:"steps"`
		SHA      string   `json:"exe_sha256"`
		EIP      string   `json:"eip"`
		Deferred bool     `json:"frame_deferred"`
		Chain    []string `json:"input_chain"`
	}
	var runner struct {
		Window struct {
			From uint64 `json:"from_step"`
			To   uint64 `json:"to_step"`
			Max  int    `json:"max_entries"`
		} `json:"eip_trace_window"`
	}
	raw, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", r.currentSeq)))
	if err != nil {
		return 0, err
	}
	if json.Unmarshal(raw, &cp) != nil || cp.SHA != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" {
		return 0, fmt.Errorf("stage checkpoint來源錯誤")
	}
	if _, err := strconv.ParseUint(cp.EIP, 0, 32); err != nil {
		return 0, fmt.Errorf("stage checkpoint EIP無效")
	}
	// #155: sub_24D22 rotates stage memory, preserving the last completed VGA copy.
	// parityCh23RowOffset validates that publication independently of pending work.
	raw, err = os.ReadFile(filepath.Join(r.run, "runner.json"))
	if err != nil {
		return 0, err
	}
	if json.Unmarshal(raw, &runner) != nil || runner.Window.From != 0 || runner.Window.To != 0 || runner.Window.Max <= 0 {
		return 0, fmt.Errorf("stage trace不是完整追蹤")
	}
	raw, err = os.ReadFile(filepath.Join(r.run, "eip-trace.jsonl"))
	if err != nil {
		return 0, err
	}
	if bytes.Count(bytes.TrimSpace(raw), []byte("\n"))+1 >= runner.Window.Max {
		return 0, fmt.Errorf("stage trace已達截斷上限")
	}
	frameSteps, err := parityCh23FrameSteps(raw, cp.Steps, cp.Deferred, cp.EIP, cp.Chain)
	if err != nil {
		return 0, err
	}
	return parityCh23RowOffset(raw, frameSteps)
}

// #82／#93：只承接完整RGB triplet邊界，依暫存器及全部16槽raw窗口校驗。
type parityPaletteCycleWrite struct {
	Phase            int      `json:"phase"`
	CompletedEntries int      `json:"completed_entries"`
	EIP              string   `json:"eip"`
	Registers        []uint32 `json:"registers"`
}

func parityPaletteCycleWriteWindow(palette color.Palette, checkpoint []byte) (color.Palette, *parityPaletteCycleWrite, bool) {
	var doc struct {
		EIP       string   `json:"eip"`
		EXESHA    string   `json:"exe_sha256"`
		Deferred  bool     `json:"frame_deferred"`
		Registers []uint32 `json:"registers"`
	}
	if json.Unmarshal(checkpoint, &doc) != nil || (doc.EIP != "0x4E01F" && doc.EIP != "0x4E014") || doc.Deferred ||
		doc.EXESHA != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" ||
		len(doc.Registers) != 8 || len(palette) != 256 {
		return nil, nil, false
	}
	regs := doc.Registers // EAX、ECX、EDX、EBX、ESP、EBP、ESI、EDI
	if regs[1] < 1 || regs[1] > 16 {
		return nil, nil, false
	}
	completed := 17 - int(regs[1])
	index := 0xe0 + completed - 1
	port := uint16(0x3c9)
	if doc.EIP == "0x4E014" {
		// 4E021已減ECX並跳回4E010；AH已指向下一筆，ESI仍在前筆藍色之後。
		completed--
		index = 0xe0 + completed
		port = 0x3c8
		if completed == 0 {
			return nil, nil, false
		}
	}
	if uint16(regs[2]) != port || (regs[0]>>8)&255 != uint32(index) {
		return nil, nil, false
	}
	offset := int64(regs[6]) - 0x60003 - int64(3*completed)
	if offset < 0 || offset > 45 || offset%3 != 0 {
		return nil, nil, false
	}
	phase := int(offset / 3)
	dac, next := make([]byte, 256*3), make([]byte, 256*3)
	if fdother.ApplyNativeDACPaletteCycleE0EF(dac, (phase+15)&15) != nil ||
		fdother.ApplyNativeDACPaletteCycleE0EF(next, phase) != nil ||
		byte(regs[0]) != next[(0xe0+completed-1)*3+2] {
		return nil, nil, false
	}
	copy(dac[0xe0*3:(0xe0+completed)*3], next[0xe0*3:(0xe0+completed)*3])
	known, err := fdother.VGAPaletteFromDAC(dac)
	if err != nil {
		return nil, nil, false
	}
	for i := 0xe0; i < 0xf0; i++ {
		if palette[i] == nil {
			return nil, nil, false
		}
		r, g, b, a := palette[i].RGBA()
		kr, kg, kb, ka := known[i].RGBA()
		if r != kr || g != kg || b != kb || a != ka {
			return nil, nil, false
		}
	}
	return known, &parityPaletteCycleWrite{Phase: phase, CompletedEntries: completed,
		EIP: doc.EIP, Registers: append([]uint32(nil), regs...)}, true
}

// parityPaletteCyclePhase只辨認既有原版raw窗口，不複製原版色值或以差異分數挑相位。
func parityPaletteCyclePhase(palette color.Palette) (int, bool) {
	if len(palette) != 256 {
		return 0, false
	}
	for phase := 0; phase < 16; phase++ {
		dac := make([]byte, 256*3)
		if err := fdother.ApplyNativeDACPaletteCycleE0EF(dac, phase); err != nil {
			return 0, false
		}
		known, err := fdother.VGAPaletteFromDAC(dac)
		if err != nil {
			return 0, false
		}
		matches := true
		for index := 0xe0; index < 0xf0; index++ {
			if palette[index] == nil {
				matches = false
				break
			}
			r, g, b, a := palette[index].RGBA()
			kr, kg, kb, ka := known[index].RGBA()
			if r != kr || g != kg || b != kb || a != ka {
				matches = false
				break
			}
		}
		if matches {
			return phase, true
		}
	}
	return 0, false
}

func TestParityPaletteCyclePhaseRequiresCompleteRawWindow(t *testing.T) {
	for phase := 0; phase < 16; phase++ {
		dac := make([]byte, 256*3)
		if err := fdother.ApplyNativeDACPaletteCycleE0EF(dac, phase); err != nil {
			t.Fatal(err)
		}
		palette, err := fdother.VGAPaletteFromDAC(dac)
		if err != nil {
			t.Fatal(err)
		}
		if got, ok := parityPaletteCyclePhase(palette); !ok || got != phase {
			t.Fatalf("phase%d匹配到%d，ok=%v", phase, got, ok)
		}
		// 窗口外色值不參與辨認；窗口內任一不屬原始表的色值則不得承接。
		palette[0] = color.NRGBA{R: 255, A: 255}
		if _, ok := parityPaletteCyclePhase(palette); !ok {
			t.Fatal("窗口外色值干擾raw相位辨認")
		}
		palette[0xef] = color.NRGBA{R: 255, A: 255}
		if _, ok := parityPaletteCyclePhase(palette); ok {
			t.Fatal("未知窗口被當作原版相位")
		}
		palette[0xef] = nil
		if _, ok := parityPaletteCyclePhase(palette); ok {
			t.Fatal("缺色值窗口被承接")
		}
	}
	if _, ok := parityPaletteCyclePhase(make(color.Palette, 240)); ok {
		t.Fatal("不完整色盤被承接")
	}
}

func TestParityPaletteCycleWriteWindowMatchesOriginalAndRejectsUnknown(t *testing.T) {
	raw, err := os.ReadFile("../../../docs/data/ida/fd2_ch15_palette_writer_20261002.json")
	if err != nil {
		t.Fatal(err)
	}
	var evidence struct {
		SHA        string `json:"sha256"`
		Checkpoint struct {
			EIP       string   `json:"eip"`
			Registers []uint32 `json:"registers"`
			RGB       []byte   `json:"observed_e0ef_rgb"`
		} `json:"original_checkpoint"`
	}
	if err := json.Unmarshal(raw, &evidence); err != nil {
		t.Fatal(err)
	}
	if len(evidence.Checkpoint.RGB) != 48 {
		t.Fatal("原版窗口缺16色")
	}
	palette := make(color.Palette, 256)
	for i := 0; i < 16; i++ {
		v := evidence.Checkpoint.RGB[i*3 : i*3+3]
		palette[0xe0+i] = color.NRGBA{R: v[0], G: v[1], B: v[2], A: 255}
	}
	fixture := map[string]interface{}{"eip": evidence.Checkpoint.EIP, "exe_sha256": evidence.SHA,
		"frame_deferred": false, "registers": evidence.Checkpoint.Registers}
	checkpoint, _ := json.Marshal(fixture)
	known, state, ok := parityPaletteCycleWriteWindow(palette, checkpoint)
	if !ok || state.Phase != 6 || state.CompletedEntries != 4 {
		t.Fatalf("原版writer未承接：ok=%v state=%+v", ok, state)
	}
	if _, complete := parityPaletteCyclePhase(palette); complete {
		t.Fatal("原版中間窗口被誤稱完整相位")
	}
	for i := 0xe0; i < 0xf0; i++ {
		r, g, b, a := palette[i].RGBA()
		kr, kg, kb, ka := known[i].RGBA()
		if r != kr || g != kg || b != kb || a != ka {
			t.Fatalf("原版色槽%x不符", i)
		}
	}
	for _, name := range []string{"返回位址", "EXE雜湊", "deferred", "ECX零", "ECX過大", "AH", "EDX", "ESI", "AL", "缺暫存器", "未知色值"} {
		t.Run(name, func(t *testing.T) {
			regs := append([]uint32(nil), evidence.Checkpoint.Registers...)
			doc := map[string]interface{}{"eip": evidence.Checkpoint.EIP, "exe_sha256": evidence.SHA, "frame_deferred": false, "registers": regs}
			candidate := append(color.Palette(nil), palette...)
			switch name {
			case "返回位址":
				doc["eip"] = "0x16D05"
			case "EXE雜湊":
				doc["exe_sha256"] = "wrong"
			case "deferred":
				doc["frame_deferred"] = true
			case "ECX零":
				regs[1] = 0
			case "ECX過大":
				regs[1] = 17
			case "AH":
				regs[0] ^= 1 << 8
			case "EDX":
				regs[2] = 0x3c8
			case "ESI":
				regs[6]++
			case "AL":
				regs[0] ^= 1
			case "缺暫存器":
				doc["registers"] = regs[:7]
			case "未知色值":
				candidate[0xef] = color.NRGBA{R: 255, A: 255}
			}
			input, _ := json.Marshal(doc)
			if _, _, ok := parityPaletteCycleWriteWindow(candidate, input); ok {
				t.Fatal("未知writer條件被承接")
			}
		})
	}
	// phase15→0及第一／最後完整triplet邊界。只生成raw受控條件，不挑影像分數。
	for _, completed := range []int{1, 4, 16} {
		old, next := make([]byte, 768), make([]byte, 768)
		if fdother.ApplyNativeDACPaletteCycleE0EF(old, 15) != nil || fdother.ApplyNativeDACPaletteCycleE0EF(next, 0) != nil {
			t.Fatal("raw窗口無效")
		}
		copy(old[0xe0*3:(0xe0+completed)*3], next[0xe0*3:(0xe0+completed)*3])
		pal, err := fdother.VGAPaletteFromDAC(old)
		if err != nil {
			t.Fatal(err)
		}
		regs := []uint32{uint32(0xe0+completed-1)<<8 | uint32(next[(0xe0+completed-1)*3+2]), uint32(17 - completed), 0x3c9, 0, 0, 0, uint32(0x60003 + 3*completed), 0}
		doc, _ := json.Marshal(map[string]interface{}{"eip": "0x4E01F", "exe_sha256": evidence.SHA, "registers": regs})
		if _, got, ok := parityPaletteCycleWriteWindow(pal, doc); !ok || got.Phase != 0 || got.CompletedEntries != completed {
			t.Fatalf("回繞邊界%d未承接", completed)
		}
	}
}

func (r *parityReplay) oraclePaletteCycleWindow() (color.Palette, int, *parityPaletteCycleWrite, bool) {
	f, err := os.Open(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.png", r.currentSeq)))
	if err != nil {
		return nil, 0, nil, false
	}
	defer f.Close()
	img, err := png.Decode(f)
	if err != nil {
		return nil, 0, nil, false
	}
	indexed, ok := img.(*image.Paletted)
	if !ok {
		return nil, 0, nil, false
	}
	if phase, ok := parityPaletteCyclePhase(indexed.Palette); ok {
		dac := make([]byte, 256*3)
		if fdother.ApplyNativeDACPaletteCycleE0EF(dac, phase) != nil {
			return nil, 0, nil, false
		}
		known, err := fdother.VGAPaletteFromDAC(dac)
		return known, phase, nil, err == nil
	}
	raw, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", r.currentSeq)))
	if err != nil {
		return nil, 0, nil, false
	}
	known, state, ok := parityPaletteCycleWriteWindow(indexed.Palette, raw)
	if !ok {
		return nil, 0, nil, false
	}
	return known, state.Phase, state, true
}

// oracleAuxPhase 讀原版 checkpoint 的 view.aux_phase（[0x539FC]）。
func (r *parityReplay) oracleAuxPhase(seq int) (int, bool) {
	raw, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", seq)))
	if err != nil {
		return 0, false
	}
	var doc struct {
		View map[string]*int `json:"view"`
	}
	if json.Unmarshal(raw, &doc) != nil || doc.View["aux_phase"] == nil {
		return 0, false
	}
	return *doc.View["aux_phase"], true
}

// parityAIEntry 是 eip-trace.jsonl 裡一筆 0x13A9F 入口：unit 是 record 索引（堆疊第一個引數）。
type parityAIEntry struct {
	ControlSeq int
	Unit       int
	RNGWord    int
}

// readParityAIEntries 讀 oracle 輸出目錄的 eip-trace.jsonl（沒有就回空）。
func readParityAIEntries(t *testing.T, path, eip string) []parityAIEntry {
	t.Helper()
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil
	}
	var out []parityAIEntry
	for _, line := range strings.Split(string(raw), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var row struct {
			ControlSeq int      `json:"control_seq"`
			EIP        string   `json:"eip"`
			RNGWord    *int     `json:"rng_word"`
			Stack      []string `json:"stack"`
		}
		if err := json.Unmarshal([]byte(line), &row); err != nil {
			t.Fatalf("eip-trace.jsonl：%v：%s", err, line)
		}
		if row.EIP != eip || row.RNGWord == nil || len(row.Stack) < 2 {
			continue
		}
		unit, err := strconv.ParseInt(strings.TrimPrefix(row.Stack[1], "0x"), 16, 32)
		if err != nil {
			t.Fatalf("eip-trace.jsonl 堆疊引數：%v：%s", err, line)
		}
		out = append(out, parityAIEntry{ControlSeq: row.ControlSeq, Unit: int(unit), RNGWord: *row.RNGWord})
	}
	return out
}

func (r *parityReplay) observeTurnPairRNG(event battle.NativeTurnEvent, state uint16) (uint16, error) {
	if event.EventID != 79 || event.Handler != "0x35ee6" || r.turnPairCursor >= len(r.turnPairEntries) {
		return state, fmt.Errorf("event79缺少唯一原版入口")
	}
	entry := r.turnPairEntries[r.turnPairCursor]
	if entry.ControlSeq <= 0 || entry.Unit != 0 || entry.RNGWord < 0 || entry.RNGWord > 65535 {
		return state, fmt.Errorf("event79原版入口欄位不合法")
	}
	raw, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", entry.ControlSeq-1)))
	if err != nil {
		return state, err
	}
	var before struct {
		Runner string `json:"runner"`
		EXESHA string `json:"exe_sha256"`
		Seq    int    `json:"control_seq"`
		View   struct {
			Round *int `json:"round"`
		} `json:"view"`
	}
	if err := json.Unmarshal(raw, &before); err != nil {
		return state, err
	}
	if before.Runner != "dosgolem" || before.EXESHA != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" || before.Seq != entry.ControlSeq-1 || before.View.Round == nil || r.g.st == nil || *before.View.Round != r.g.st.NativeRoundCounter {
		return state, fmt.Errorf("event79原版版本／入口前回合不相同")
	}
	r.turnPairCursor++
	r.turnPairInputs = append(r.turnPairInputs, map[string]int{"oracle_seq": entry.ControlSeq, "round": *before.View.Round, "input_rng_word": entry.RNGWord, "result_rng_word": int(fdother.NativeRNGStep(uint16(entry.RNGWord)))})
	return uint16(entry.RNGWord), nil
}

func TestEvent79ReplayRNGRejectsWrongSourceOrRound(t *testing.T) {
	for _, name := range []string{"valid", "wrong_runner", "wrong_hash", "wrong_round", "bad_rng", "missing_entry"} {
		t.Run(name, func(t *testing.T) {
			run := t.TempDir()
			doc := map[string]interface{}{"runner": "dosgolem", "exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f", "control_seq": 6, "view": map[string]int{"round": 25}}
			entries := []parityAIEntry{{ControlSeq: 7, Unit: 0, RNGWord: 40262}}
			switch name {
			case "wrong_runner":
				doc["runner"] = "other"
			case "wrong_hash":
				doc["exe_sha256"] = "unknown"
			case "wrong_round":
				doc["view"] = map[string]int{"round": 26}
			case "bad_rng":
				entries[0].RNGWord = 65536
			case "missing_entry":
				entries = nil
			}
			raw, err := json.Marshal(doc)
			if err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(run, "checkpoint-0006.json"), raw, 0600); err != nil {
				t.Fatal(err)
			}
			r := &parityReplay{run: run, g: &Game{st: &battle.State{NativeRoundCounter: 25}}, turnPairEntries: entries}
			seed, err := r.observeTurnPairRNG(battle.NativeTurnEvent{EventID: 79, Handler: "0x35ee6"}, 4)
			if name == "valid" {
				if err != nil || seed != 40262 || r.turnPairCursor != 1 || r.turnPairInputs[0]["result_rng_word"] != 27345 {
					t.Fatalf("合法入口未重播：%d %v", seed, err)
				}
			} else if err == nil || seed != 4 || r.turnPairCursor != 0 || len(r.turnPairInputs) != 0 {
				t.Fatal("錯來源／回合仍注入或消費亂數")
			}
		})
	}
}

// readParityControlKeys 讀 oracle 輸出目錄的 control-history.jsonl（seq → key）。
func readParityControlKeys(t *testing.T, path string) map[int]string {
	t.Helper()
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil
	}
	out := map[int]string{}
	for _, line := range strings.Split(string(raw), "\n") {
		if strings.TrimSpace(line) == "" {
			continue
		}
		var row struct {
			Seq int    `json:"seq"`
			Key string `json:"key"`
		}
		if err := json.Unmarshal([]byte(line), &row); err != nil {
			t.Fatalf("control-history.jsonl：%v：%s", err, line)
		}
		out[row.Seq] = row.Key
	}
	return out
}

// observeGrowthRoll 在重製端每一次升級成長擲骰前把原版側下一筆 0x1E54A 的 rng_word
// 抄過來；原版側沒有更多收據就照重製端目前的狀態擲。
func (r *parityReplay) observeGrowthRoll(u *battle.Unit, state uint16) uint16 {
	if r.growthCursor >= len(r.growthEntries) {
		return state
	}
	entry := r.growthEntries[r.growthCursor]
	r.growthCursor++
	return uint16(entry.RNGWord)
}

// observeAIPlan 在重製端每個 AI 單位計畫產生後對齊 RNG：原版側同一順序的 0x13A9F
// 入口若是同一個 record 索引就把 rng_word 抄過來；不是就記一筆 ai_order 分岔並
// 往後找同一單位的入口（找到才對齊）。
func (r *parityReplay) observeAIPlan(plan *battle.AIPlan) {
	if plan == nil || plan.U == nil || r.aiCursor >= len(r.aiEntries) {
		return
	}
	index := -1
	for i, u := range r.g.st.Units {
		if u == plan.U {
			index = i
			break
		}
	}
	entry := r.aiEntries[r.aiCursor]
	if os.Getenv("FD2_PARITY_AI_DIAGNOSTICS") == "1" {
		targetIndex := -1
		for i, u := range r.g.st.Units {
			if u == plan.Target {
				targetIndex = i
				break
			}
		}
		r.t.Logf("AI plan diagnostic: turn=%d entry=%d seq=%d actor=%d target=%d kind=%d command=%d item=%d route=%+v destination=%+v path=%+v rng_before=%d rng_entry=%d", r.g.st.Turn, r.aiCursor, entry.ControlSeq, index, targetIndex, plan.NativeActionKind, plan.NativeCommandID, plan.NativeItemID, plan.NativeAI14EF0Route, plan.NativeActionDestination, plan.Path, r.g.nativeRNGState, entry.RNGWord)
		r.t.Logf("AI movement diagnostic: turn=%d entry=%d actor=%d fallback=%t mode=%d intended=%+v blocked=%+v blocked_found=%t candidates=%+v opposite=%+v", r.g.st.Turn, r.aiCursor, index, plan.NativeModeFallbackActive, plan.NativeModeFallback, plan.NativeModeIntended, plan.NativeModeBlockedCell, plan.NativeModeBlockedFound, plan.NativeModeCandidates, plan.NativeModeOpposite)
		if os.Getenv("FD2_PARITY_AI_RECORDS") == "1" {
			records, err := battle.NativeAIScoringRecords(r.g.st.Units)
			if err != nil {
				r.t.Fatalf("AI record diagnostic: %v", err)
			}
			r.t.Logf("AI record diagnostic: turn=%d entry=%d actor=%d records=%x", r.g.st.Turn, r.aiCursor, index, records)
		}
	}
	if entry.Unit == index {
		r.aiCursor++
		r.g.nativeRNGState = uint16(entry.RNGWord)
		return
	}
	r.aiOrderDivergences++
	r.checkpoint("ai_order", entry.ControlSeq, r.ui(), false,
		fmt.Sprintf("divergence: 原版第 %d 個 AI 行動是 record %d，重製端是 record %d", r.aiCursor, entry.Unit, index))
	for j := r.aiCursor + 1; j < len(r.aiEntries) && j < r.aiCursor+8; j++ {
		if r.aiEntries[j].Unit == index {
			r.aiCursor = j + 1
			r.g.nativeRNGState = uint16(r.aiEntries[j].RNGWord)
			return
		}
	}
}

func TestChapterParityReplay(t *testing.T) {
	chapterText := os.Getenv("FD2_PARITY_CHAPTER")
	slot := os.Getenv("FD2_PARITY_SLOT")
	run := os.Getenv("FD2_PARITY_ORACLE_RUN")
	out := os.Getenv("FD2_PARITY_OUT")
	if chapterText == "" || slot == "" || run == "" || out == "" {
		t.Skip("需要 FD2_PARITY_CHAPTER／FD2_PARITY_SLOT／FD2_PARITY_ORACLE_RUN／FD2_PARITY_OUT")
	}
	chapter, err := strconv.Atoi(chapterText)
	if err != nil || chapter < 1 || chapter > 30 {
		t.Fatalf("FD2_PARITY_CHAPTER=%q", chapterText)
	}
	entryMode := os.Getenv("FD2_PARITY_ENTRY")
	if entryMode == "" {
		entryMode = "load"
	}
	if entryMode != "load" && (entryMode != "start" || chapter != 1) {
		t.Fatalf("FD2_PARITY_ENTRY=%q；START只適用首章", entryMode)
	}
	actions := readParityActions(t, filepath.Join(run, "actions.jsonl"))
	if len(actions) == 0 {
		t.Fatal("actions.jsonl 是空的")
	}
	legacyENDSources, err := recoverParityLegacyENDSources(run, actions, readParityControlKeys(t, filepath.Join(run, "control-history.jsonl")))
	if err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll(out, 0o755); err != nil {
		t.Fatal(err)
	}
	frameSetting := os.Getenv("FD2_PARITY_CAPTURE_FRAMES")
	if frameSetting != "" && frameSetting != "0" && frameSetting != "1" {
		t.Fatalf("FD2_PARITY_CAPTURE_FRAMES=%q；只允許0或1", frameSetting)
	}

	t.Setenv("FD2_TITLE", "1")
	t.Setenv("FD2_SEED", "4")
	t.Setenv("FD2_MUTE", "1")
	t.Setenv("FD2_CAMPAIGN", defaultPlayerCampaign)
	t.Setenv("FD2_SHOT_AI", "1")
	battle.DebugAI = log.Printf
	defer func() { battle.DebugAI = nil }()
	// 建構槽是唯讀輸入；酒店存檔（0x30012）要寫回同一份 FD2.SAV，所以在輸出目錄
	// 放一份複本當可寫覆蓋層，與 oracle 的 -state 覆蓋層同一個角色。
	slotCopy := filepath.Join(out, "FD2.SAV")
	if raw, err := os.ReadFile(slot); err != nil {
		t.Fatal(err)
	} else if err := os.WriteFile(slotCopy, raw, 0o644); err != nil {
		t.Fatal(err)
	}
	t.Setenv("FD2_NATIVE_SAVE", slotCopy)
	t.Setenv("FD2_CUTSCENE_LOG", "1")
	t.Setenv("XDG_DATA_HOME", t.TempDir())
	userDataDirCached = ""
	t.Cleanup(func() { userDataDirCached = "" })

	g := loadGame()
	if g.loadErr != "" {
		t.Fatal(g.loadErr)
	}
	hpPolicy := &parityHPLockPolicy{}
	for _, action := range actions {
		if action.Kind == "hp_lock" {
			parityHPPolicies[g] = hpPolicy
			break
		}
	}
	t.Cleanup(func() { delete(parityHPPolicies, g) })
	settings, err := json.MarshalIndent(map[string]interface{}{
		"go_seed":               4,
		"native_rng_initial":    g.nativeRNGState,
		"method":                "AI／攻擊確認／END／升級比較點承接原版受控 RNG word",
		"legacy_end_sources":    legacyENDSources,
		"capture_frames":        frameSetting != "0",
		"modified_path_hp_lock": parityHPPolicies[g] != nil,
		"entry_mode":            entryMode,
	}, "", "  ")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(out, "replay-settings.json"), append(settings, '\n'), 0o644); err != nil {
		t.Fatal(err)
	}
	r := &parityReplay{t: t, g: g, out: out, run: run,
		battle:           fmt.Sprintf("battle_ch%02d", chapter),
		town:             fmt.Sprintf("town_ch%02d", chapter),
		townAfter:        fmt.Sprintf("town_ch%02d", chapter+1),
		preparationAfter: fmt.Sprintf("preparation_ch%02d", chapter+1),
		aiEntries:        readParityAIEntries(t, filepath.Join(run, "eip-trace.jsonl"), "0x13A9F"),
		growthEntries:    readParityAIEntries(t, filepath.Join(run, "eip-trace.jsonl"), "0x1E54A"),
		skipFrames:       frameSetting == "0",
		keys:             readParityControlKeys(t, filepath.Join(run, "control-history.jsonl"))}
	g.aiPlanObserver = r.observeAIPlan
	g.growthRollObserver = r.observeGrowthRoll
	if chapter == 29 {
		r.turnPairEntries = readParityAIEntries(t, filepath.Join(run, "eip-trace.jsonl"), "0x35EE6")
		g.nativeTurnPairRNGInput = r.observeTurnPairRNG
	}
	logFile, err := os.Create(filepath.Join(out, "checkpoints.jsonl"))
	if err != nil {
		t.Fatal(err)
	}
	defer logFile.Close()
	r.log = logFile
	// 執行期失敗即關閉（loadErr）會讓 pump 直接 Fatalf；離開前把它記成最後一筆
	// checkpoint，verifier 才知道這一章是在哪個動作後被重製端的錯誤擋住。
	defer func() {
		if g.loadErr != "" {
			r.write(parityCheckpoint{Index: r.index, Kind: "runtime_error", Node: g.camp.NodeID(), UI: r.ui(),
				Gold: g.gold, RNGWord: int(g.nativeRNGState), Units: r.units(), Note: "loadErr: " + g.loadErr})
		}
	}()

	// 標題 LOAD：與原版側計畫一樣走 LOAD → 四槽 → 槽 0。開場動畫直接跳到選單，
	// 那一段不在本章的比較範圍。
	if entryMode == "start" {
		r.startFromNormalTitle()
	} else {
		g.titlePhase, g.titleSel = "menu", 0
		if !g.applyTitleMenuEvent(TitleMenuDown) || !g.applyTitleMenuEvent(TitleMenuConfirm) {
			t.Fatal("標題 LOAD 未由正式 menu owner 消費")
		}
		for i := 0; i < 24; i++ {
			g.applyTitleMenuEvent(TitleMenuTick)
		}
		if !g.applyTitleSlotEvent(TitleSlotConfirm) {
			t.Fatalf("LOAD 槽 0 失敗：%s", g.msg)
		}
		loadNode := g.camp.Node()
		standalone := loadNode != nil && loadNode.Type == "preparation" && loadNode.Cancel == "" &&
			g.camp.NodeID() == fmt.Sprintf("preparation_ch%02d", chapter)
		if (g.camp.NodeID() != r.town && !standalone) || g.loadErr != "" {
			t.Fatalf("LOAD 後 node=%q err=%q", g.camp.NodeID(), g.loadErr)
		}
	}
	r.settleTown()

	// 依原版側的語意動作重播。戰場上遇到分岔（原版選得到的格重製端沒單位、原版
	// 接受的移動重製端拒絕、攻擊目標格沒人）不中止：記一筆 divergence checkpoint，
	// 讓這個單位待機，跳過它後面的動作，繼續到 END／清場／城鎮，四個 gate 才都有資料。
	var actor, target *battle.Unit
	var moveTo [2]int
	skipUnit := false
	traceSeq := 0
	if path := os.Getenv("FD2_FOCUS_TRACE_OUT"); path != "" {
		trace, err := os.Create(path)
		if err != nil {
			t.Fatal(err)
		}
		defer trace.Close()
		battle.NativeFocusTraceHook = func(x, y int, view battle.NativeMapViewState) {
			round := 0
			if g.st != nil {
				round = g.st.Turn
			}
			fmt.Fprintf(trace, "%d r%d (%d,%d) from cur(%d,%d) cam(%d,%d)\n", traceSeq, round, x, y,
				view.CursorX, view.CursorY, view.CameraX, view.CameraY)
		}
		defer func() { battle.NativeFocusTraceHook = nil }()
	}
	for i, action := range actions {
		traceSeq = action.Seq
		if skipUnit {
			switch action.Kind {
			case "move", "stay", "attack", "attack_result", "wait", "cancel":
				r.note(action, "skipped after divergence")
				continue
			}
			skipUnit = false
		}
		switch action.Kind {
		case "hp_lock":
			r.updateHPLocks(action)
		case "mark":
			r.mark(action)
		case "select":
			actor = r.selectUnit(action)
			if actor == nil {
				skipUnit = true
			}
		case "move":
			moveTo = [2]int{action.To[0], action.To[1]}
			if !r.moveUnit(action, actor) {
				skipUnit = true
			}
		case "stay":
			moveTo = [2]int{action.At[0], action.At[1]}
			r.stayUnit(action, actor)
		case "attack":
			target = r.attack(action, actor)
			if target == nil {
				skipUnit = true
			}
		case "attack_result":
			r.checkpointAttackResult(action, actor, target, moveTo)
		case "wait":
			r.waitUnit(action, actor)
		case "item_use":
			r.useSelfRestoreItem(action, actor)
		case "cancel":
			r.cancelUnit(action, actor)
		case "end_turn":
			stopBeforeAI := false
			if i+1 < len(actions) && actions[i+1].Kind == "force_enemy_clear" {
				var err error
				stopBeforeAI, err = parityClearBeforeAI(action, actions[i+1])
				if err != nil {
					t.Fatal(err)
				}
			}
			r.endTurn(action, stopBeforeAI)
		case "force_enemy_clear":
			var next *parityAction
			if i+1 < len(actions) {
				next = &actions[i+1]
			}
			r.forceEnemyClear(action, next)
		case "town_enter":
			r.townProbe(action)
		case "town_save":
			r.townSave(action)
		case "preparation_save":
			r.preparationSave(action)
		case "ending_terminal":
			r.finishEnding(action)
		case "shop_sell":
			r.shopSell(action)
		case "shop_buy":
			r.shopBuy(action)
		case "secret_shop":
			r.secretShop(action)
		default:
			r.note(action, "unhandled action kind")
		}
		if g.loadErr != "" {
			t.Fatalf("動作 %s(seq %d) 之後執行期錯誤：%s\n阻塞：%s", action.Kind, action.Seq, g.loadErr, ch01Blockers(g))
		}
		r.prevSeq = action.Seq
		if requested := os.Getenv("FD2_PARITY_RING_GPU_SEQ"); requested != "" && requested == strconv.Itoa(action.Seq) {
			if skipUnit || (action.Kind != "move" && action.Kind != "stay") || !g.ring {
				t.Fatal("GPU prefix lacks the requested normal ring owner")
			}
			r.verifyRingGPU(action)
			return // Explicit prefix receipt; never publish a complete chapter receipt.
		}
	}
	t.Logf("AI 入口比較：原版 %d 筆、已消費 %d 筆、順序分岔 %d 筆", len(r.aiEntries), r.aiCursor, r.aiOrderDivergences)
	if r.turnPairCursor != len(r.turnPairEntries) {
		t.Fatalf("event79原版入口%d筆，重製只消費%d筆", len(r.turnPairEntries), r.turnPairCursor)
	}
	if chapter == 29 {
		var metadata map[string]interface{}
		if err := json.Unmarshal(settings, &metadata); err != nil {
			t.Fatal(err)
		}
		metadata["event79_rng_inputs"] = r.turnPairInputs
		metadata["event79_rng_method"] = "正式consumer入口承接dosgolem35EE6原始rng_word；以入口前checkpoint核對原始回合，非整段骰序一致。"
		raw, err := json.MarshalIndent(metadata, "", "  ")
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(out, "replay-settings.json"), append(raw, '\n'), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if len(r.aiEntries) > 0 && r.aiCursor != len(r.aiEntries) {
		r.checkpoint("ai_order", 0, r.ui(), false,
			fmt.Sprintf("divergence: 原版 AI 入口 %d 筆，重製只消費 %d 筆", len(r.aiEntries), r.aiCursor))
	}
	if os.Getenv("FD2_PARITY_DEFEAT_TAIL") == "1" {
		r.verifyObservedDefeatTail()
	}
	r.checkpoint("end", 0, r.ui(), g.titlePhase == "")
}

// parityClearBeforeAI保留原版實際清敵回合。控制計畫的await不產生語意動作，
// END與clear相鄰仍可能已跑完整敵方回合；來源不完整時拒絕猜測。
func parityClearBeforeAI(end, clear parityAction) (bool, error) {
	if end.Kind != "end_turn" || clear.Kind != "force_enemy_clear" || clear.Seq <= end.Seq ||
		end.Round <= 0 || clear.Round < end.Round || clear.Round > end.Round+1 {
		return false, fmt.Errorf("清敵時序缺少可比的END／clear回合：%+v／%+v", end, clear)
	}
	return clear.Round == end.Round, nil
}

func TestParityClearRespectsOraclePhaseBoundary(t *testing.T) {
	end := parityAction{Kind: "end_turn", Seq: 1022, Round: 3}
	clear := parityAction{Kind: "force_enemy_clear", Seq: 1074, Round: 4}
	if early, err := parityClearBeforeAI(end, clear); err != nil || early {
		t.Fatal("第十四章完整第三回合不能因動作相鄰而略過", early, err)
	}
	clear.Round = 3
	if early, err := parityClearBeforeAI(end, clear); err != nil || !early {
		t.Fatal("同回合的既有提前清敵停點必須保留", early, err)
	}
	for _, round := range []int{0, 2, 5} {
		clear.Round = round
		if _, err := parityClearBeforeAI(end, clear); err == nil {
			t.Fatal("不可猜測缺失或跨越的回合", round)
		}
	}
}

// mark 對應驅動端的 mark：同一個節點兩側各取一張畫面。標記本身不送鍵，但重製端
// 要在這裡把節點推到同一處（出口提示、戰場交出操作權、戰後城鎮）。
func (r *parityReplay) mark(action parityAction) {
	t, g := r.t, r.g
	switch action.Label {
	case "ending_entry":
		// 原版r2的893位於25816文字10內，尚未LOADCH30或呼叫2BCE5。
		// 只沿正常故事輸入走到同一caller，不把這個mark誤稱為結局影片入口。
		r.endingStoryTrace = newJourneyTrace()
		driveStory(t, g, r.endingStoryTrace, func() bool {
			return g.camp.NodeID() == "postbattle_ch30_terminal" &&
				g.beatIdx >= 0 && g.beatIdx < len(g.beats) &&
				g.beats[g.beatIdx].Source == "0x25816" && len(g.dialog) > 0
		})
		r.checkpoint("mark:"+action.Label, action.Seq, "ending", true,
			"25757戰後文字10入口；不是2BCE5影片入口，畫面僅供參考")
	case "ending_terminal":
		if g.nativeEnding == nil || !g.nativeEnding.presentingCampaignTerminal() {
			t.Fatal("終局mark缺少正常永久畫面owner")
		}
		r.checkpoint("mark:"+action.Label, action.Seq, "ending_terminal", false)
	case "captain_reinforcements_arrived":
		if parityHPPolicies[g] == nil || verifyParityPreparationOwner(r.run, action.Seq, "0x117F8") != nil ||
			!pump(t, g, journeyStoryFrames, r.playerHasControl) {
			t.Fatal("增援mark缺少修改路徑政策或正常游標")
		}
		if len(g.st.Units) != 96 || g.st.NativeEventState[16] != 2 ||
			g.st.Units[24].HP > 0 || g.st.Units[25].HP > 0 || g.st.Units[26].HP != 3200 || g.st.Units[0].HP != 30420 {
			t.Fatalf("雙隊長死亡後的增援或保護狀態不符：units=%d state16=%d", len(g.st.Units), g.st.NativeEventState[16])
		}
		for group := 3; group <= 5; group++ {
			count := 0
			for _, u := range g.st.Units {
				if u != nil && u.OnField && u.HP > 0 && u.Group == group {
					count++
				}
			}
			if count != 7 {
				t.Fatalf("增援group%d只有%d筆", group, count)
			}
		}
		skipped := r.skipFrames
		r.skipFrames = false
		r.checkpoint("mark:"+action.Label, action.Seq, r.ui(), true, "修改路徑E1；三路增援實際完成")
		r.skipFrames = skipped
	case "before_clear_viewport":
		// #207：mark沿用最後完成的seq，故末端方向鍵也要消費。
		if !r.playerHasControl() || g.st.Turn != action.Round ||
			verifyParityPreparationOwner(r.run, action.Seq, "0x117F8") != nil {
			t.Fatal("清敵前視野mark缺少同回合正常游標owner")
		}
		for seq := r.prevSeq + 1; seq <= action.Seq; seq++ {
			key, exists := r.keys[seq]
			if !exists {
				t.Fatalf("清敵前方向鍵seq%d缺少來源", seq)
			}
			switch key {
			case "":
			case "left":
				g.moveMapCursor(-1, 0)
			case "right":
				g.moveMapCursor(1, 0)
			case "up":
				g.moveMapCursor(0, -1)
			case "down":
				g.moveMapCursor(0, 1)
			default:
				t.Fatalf("清敵前視野seq%d包含非方向鍵%s", seq, key)
			}
		}
		data, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", action.Seq)))
		if err != nil {
			t.Fatal(err)
		}
		var original struct {
			View map[string]int `json:"view"`
		}
		if err := json.Unmarshal(data, &original); err != nil {
			t.Fatal(err)
		}
		for _, key := range []string{"cursor_x", "cursor_y", "camera_x", "camera_y"} {
			if _, exists := original.View[key]; !exists {
				t.Fatalf("清敵前視野來源缺少%s", key)
			}
		}
		view := g.st.NativeMapViewState
		if !g.st.HasNativeMapViewState || g.curX != original.View["cursor_x"] || g.curY != original.View["cursor_y"] ||
			view.CameraX != original.View["camera_x"] || view.CameraY != original.View["camera_y"] {
			t.Fatalf("清敵前視野不同：重製cursor(%d,%d) camera(%d,%d)，原版%+v",
				g.curX, g.curY, view.CameraX, view.CameraY, original.View)
		}
		r.checkpoint("mark:"+action.Label, action.Seq, r.ui(), true)
	case "record_question":
		if err := verifyParityPreparationOwner(r.run, action.Seq, "0x2CC76"); err != nil {
			t.Fatal(err)
		}
		if g.camp.NodeID() == r.battle || (r.postbattle != "" && g.camp.NodeID() == r.postbattle) {
			r.ensurePostbattleNode(r.preparationAfter)
		}
		if !pump(t, g, 600, func() bool {
			return g.nativePreparationPromptActive() && !g.nativeClassUIBlocksInput()
		}) || g.camp.Node().Cancel != "" {
			t.Fatal("非城鎮記錄問題未取得操作權")
		}
		r.checkpoint("record_question", action.Seq, r.ui(), true)
	case "record_slots":
		if verifyParityPreparationOwner(r.run, action.Seq, "0x3009C") != nil ||
			verifyParityPreparationOwner(r.run, action.Seq, "0x2CCBB") != nil {
			t.Fatal("四槽保存缺少原版caller")
		}
		r.replayPreparationRecordKeys(r.prevSeq, action.Seq)
		if !g.prepRecordSlots || g.prepSelecting {
			t.Fatal("正常YES輸入沒有進四槽保存")
		}
		r.checkpoint("record_slots", action.Seq, r.ui(), true)
	case "record_party_selection":
		if err := verifyParityPreparationOwner(r.run, action.Seq, "0x31A2E"); err != nil {
			t.Fatal(err)
		}
		r.replayPreparationRecordKeys(r.prevSeq, action.Seq)
		if !g.prepSelecting || g.prepRecordSlots || g.preparationSelected() != 0 {
			t.Fatal("非城鎮NO／四槽ESC沒有回零勾選選人")
		}
		r.partySelectionSeq = action.Seq
		r.checkpoint("record_party_selection", action.Seq, r.ui(), true)
	case "town_loaded":
		r.settleTown()
		r.checkpoint("town_loaded", action.Seq, "town", true)
	case "departure_prompt":
		for g.campSel != 2 {
			if !g.moveNativeTownSelection(1) {
				t.Fatal("無法走到出口")
			}
		}
		r.enterTownOption(2)
		if g.camp.Node() == nil || g.camp.Node().Type != "preparation" {
			t.Fatalf("出口之後不是整備節點：%q", g.camp.NodeID())
		}
		// 提示的開啟動畫跑完、owner 開始收鍵之後才算同一個節點（原版側等 14 格）。
		if !pump(t, g, 600, func() bool { return !g.nativeClassUIBlocksInput() }) {
			t.Fatal("整備提示的開啟動畫沒有結束")
		}
		r.checkpoint("departure_prompt", action.Seq, "preparation", true)
	case "party_selection":
		if err := verifyParityPreparationOwner(r.run, action.Seq, "0x31A2E"); err != nil {
			t.Fatal(err)
		}
		if g.camp == nil || g.camp.Node() == nil || g.camp.Node().Type != "preparation" ||
			g.prepSelecting || g.prepConfirm || len(g.prepIDs) <= g.prepLimit ||
			(g.prepLimit != 15 && g.prepLimit != 19) || len(g.partyDeploy) != 0 || g.prepConfirmSel != 0 {
			t.Fatal("選人mark缺少未消費的正常出戰YES或名冊／quota不符")
		}
		if !g.handleNativePreparationInput(nativePreparationInput{enter: true}) ||
			!pump(t, g, 600, func() bool { return g.prepSelecting && !g.nativeClassUIBlocksInput() }) {
			t.Fatal("正式出戰YES沒有進入選人")
		}
		r.partySelectionSeq = action.Seq
		r.checkpoint("party_selection", action.Seq, "preparation", true)
	case "departure_confirmation":
		rejected := verifyParityPreparationOwner(r.run, action.Seq, "0x31E65") == nil
		if err := verifyParityPreparationOwner(r.run, action.Seq, "0x31D8E"); err != nil && !rejected {
			t.Fatal(err)
		}
		if r.partySelectionSeq <= 0 || g.camp == nil || g.camp.Node() == nil || g.camp.Node().Type != "preparation" ||
			!g.prepSelecting || g.prepConfirm || g.prepSel != 0 || len(g.partyDeploy) != 0 {
			t.Fatal("最終確認mark缺少正常選人起點")
		}
		keys, err := readParityPreparationControls(r.run, r.partySelectionSeq, action.Seq, g.prepLimit)
		if err != nil {
			t.Fatal(err)
		}
		for _, key := range keys {
			if key != "" && !g.handleNativePreparationInput(nativePreparationInput{
				enter: key == "enter", left: key == "left", right: key == "right",
				up: key == "up", down: key == "down",
			}) {
				t.Fatalf("選人鍵%s未被正式owner消費", key)
			}
			if !pump(t, g, 600, func() bool { return !g.nativeClassUIBlocksInput() }) {
				t.Fatal("選人確認開框沒有完成")
			}
		}
		selected := 0
		for _, id := range g.prepIDs {
			if g.partyDeploy[id] {
				selected++
			}
		}
		if rejected {
			if g.prepRequiredMissing == nil || g.prepConfirm || g.prepSelecting || selected != g.prepLimit {
				t.Fatal("31E65原版拒收沒有對應正式必出角色訊息")
			}
			r.checkpoint("required_party_rejection", action.Seq, "preparation", true)
			if r.keys[action.Seq+1] != "enter" || !g.handleNativePreparationInput(nativePreparationInput{enter: true}) {
				t.Fatal("原版拒收確認鍵缺少來源或未由正式owner消費")
			}
			if g.camp.Node().Cancel != "" {
				if err := verifyParityPreparationOwner(r.run, action.Seq+1, "0x2CE08"); err != nil {
					t.Fatal(err)
				}
				if !pump(t, g, 600, func() bool { return g.camp.NodeID() == r.town && !g.nativeClassUIBlocksInput() }) {
					t.Fatal("必出角色拒收沒有返回原城鎮")
				}
				r.checkpoint("town_after_required_rejection", action.Seq+1, "town", true)
			} else {
				if err := verifyParityPreparationOwner(r.run, action.Seq+1, "0x31A2E"); err != nil {
					t.Fatal(err)
				}
				if !pump(t, g, 600, func() bool {
					return g.prepSelecting && g.preparationSelected() == 0 && !g.nativeClassUIBlocksInput()
				}) {
					t.Fatal("非城鎮必出拒收沒有重回零勾選選人")
				}
				r.checkpoint("selection_after_required_rejection", action.Seq+1, "preparation", true)
			}
			return
		}
		if !g.prepConfirm || g.prepSelecting || selected != g.prepLimit || g.prepConfirmSel != 0 {
			t.Fatalf("正常選人尚未完成：selected=%d quota=%d", selected, g.prepLimit)
		}
		r.checkpoint("departure_confirmation", action.Seq, "preparation", true)
	case "battle_start":
		if g.camp.Node() != nil && g.camp.Node().Type == "preparation" {
			if !g.handleNativePreparationInput(nativePreparationInput{enter: true}) {
				t.Fatal("整備 YES 未被正式 owner 消費")
			}
			if !pump(t, g, 600, func() bool { return g.camp.Node() != nil && g.camp.Node().Type != "preparation" }) {
				t.Fatalf("YES 之後沒有離開整備節點：%q（prepSelecting=%v prepConfirm=%v prepIDs=%d prepLimit=%d job=%v err=%q）",
					g.camp.NodeID(), g.prepSelecting, g.prepConfirm, len(g.prepIDs), g.prepLimit, g.nativeClassUIJob != nil, g.loadErr)
			}
		}
		j := newJourneyTrace()
		if r.startEntryTrace != nil {
			j = r.startEntryTrace
		}
		driveStory(t, g, j, func() bool { return g.camp.NodeID() == r.battle })
		if !pump(t, g, journeyStoryFrames, func() bool {
			j.observe(g)
			if r.playerHasControl() {
				return true
			}
			if (g.battleEvent != nil || g.nativeTurnStaging != nil) && len(g.dialog) > 0 && storyEnterReady(g) {
				g.handleBattleEventDialogueInput(true)
			}
			return false
		}) {
			t.Fatalf("戰場沒有交出操作權\n阻塞：%s", ch01Blockers(g))
		}
		r.postbattle = g.camp.Node().OnWin
		if r.startEntryTrace != nil {
			j.PlayerControl = j.milestone(g, true)
			writeJourney(t, filepath.Join(r.out, "start-entry.json"), j)
		}
		r.checkpoint("battle_start", action.Seq, "cursor", true)
	case "town_after_battle":
		r.ensureTown()
		r.checkpoint("town_after_battle", action.Seq, "town", true)
	case "defeat_return_title":
		r.verifyNativeDefeatReturnTitle(action)
	default:
		// 戰場裡的 mark 通常接在 await round>=N 之後：原版側已經推過敵方階段、回到下一回合
		// 的游標。重製端上一個動作（全員行動完的 wait）只觸發自動換手，敵方階段還沒跑完，
		// 先推到有操作權再拍，否則比到的是換手前的畫面。
		if g.camp != nil && g.camp.NodeID() == r.battle && g.st != nil && action.Round > g.st.Turn {
			if !pump(t, g, journeyStoryFrames, func() bool {
				return r.playerHasControl() && g.st.Turn >= action.Round
			}) {
				t.Fatalf("mark %s(seq %d)：推不到第 %d 回合的操作權\n阻塞：%s", action.Label, action.Seq, action.Round, ch01Blockers(g))
			}
		}
		r.checkpoint("mark:"+action.Label, action.Seq, r.ui(), true)
	}
}

func (r *parityReplay) finishEnding(action parityAction) {
	g, t := r.g, r.t
	if err := verifyParityPreparationOwner(r.run, action.Seq, "0x25975"); err != nil {
		// 終局自迴圈沒有caller frame，直接核對原版PC及固定EXE。
		raw, readErr := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", action.Seq)))
		var cp struct {
			EIP string `json:"eip"`
			SHA string `json:"exe_sha256"`
		}
		if readErr != nil || json.Unmarshal(raw, &cp) != nil || cp.EIP != "0x25975" || cp.SHA != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" {
			t.Fatal("終局缺少原版25975永久自迴圈")
		}
	}
	if r.endingStoryTrace == nil {
		t.Fatal("終局缺少完整戰後輸入紀錄")
	}
	driveStory(t, g, r.endingStoryTrace, func() bool { return g.camp.NodeID() == "ending" })
	if g.nativeEnding == nil || !g.nativeEnding.campaignSourceBound || g.handlerChapter != 30 {
		t.Fatal("正常戰後沒有交給raw30結局owner")
	}
	// 只固定呈現時鐘，不改規則、名冊或玩家輸入。仍逐次走正式Update及Draw。
	now := time.Unix(100, 0)
	g.nativeEndingNow = func() time.Time { now = now.Add(time.Second / 60); return now }
	defer func() { g.nativeEndingNow = nil }()
	screen := ebiten.NewImage(320, 200)
	defer screen.Dispose()
	var blocks []ending.DialogueBlock
	seen := map[string]bool{}
	for frame := 0; frame < 50000; frame++ {
		p := g.nativeEnding
		if p.presentingCampaignTerminal() {
			var records [][4]byte
			for _, record := range p.montage.Units {
				records = append(records, [4]byte{record[6], record[7], record[8], record[0x20]})
			}
			before, err := os.ReadFile(os.Getenv("FD2_PARITY_SLOT"))
			if err != nil {
				t.Fatal(err)
			}
			after, err := os.ReadFile(filepath.Join(r.out, "FD2.SAV"))
			if err != nil {
				t.Fatal(err)
			}
			proof, err := json.MarshalIndent(map[string]interface{}{
				"handler_chapter": g.handlerChapter, "runtime_record_count": len(g.storyActors),
				"persistent_count": len(g.partyJoinOrder), "records_2c548_consumed": records,
				"post_story_trace": r.endingStoryTrace, "ending_dialogue_blocks": blocks,
				"terminal": true, "terminal_owner": "presentingCampaignTerminal",
				"save_sha256_before": fmt.Sprintf("%x", sha256.Sum256(before)),
				"save_sha256_after":  fmt.Sprintf("%x", sha256.Sum256(after)),
				"presentation_clock": "deterministic 60Hz; hardware-spec approximation; no frame parity",
			}, "", "  ")
			if err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(r.out, "ending-flow.json"), append(proof, '\n'), 0644); err != nil {
				t.Fatal(err)
			}
			r.checkpoint("ending_terminal", action.Seq, "ending_terminal", false,
				"正常Update／Draw完成結局；60Hz呈現時鐘近似，未比較逐幀或硬體wall-clock")
			return
		}
		if p.dialogue != nil {
			activeBlocks, ok := p.player.BlockedDialogue(p.chapter)
			if !ok {
				t.Fatal("已發布文字缺少原始文字閘門")
			}
			for _, block := range activeBlocks {
				key := fmt.Sprintf("%s/%d", block.SourceDAT, block.StringIndex)
				if !seen[key] {
					seen[key] = true
					blocks = append(blocks, block)
				}
			}
			if err := g.stepNativeEndingDialogue(true); err != nil {
				t.Fatal(err)
			}
		}
		if p.montage != nil && p.montage.Phase == ending.MontagePhasePortrait && !p.montage.Ready() {
			if err := g.applyNativeEndingInput(true, false, true); err != nil {
				t.Fatal(err)
			}
		}
		if err := g.Update(); err != nil {
			t.Fatal(err)
		}
		g.Draw(screen)
		if g.loadErr != "" {
			t.Fatal(g.loadErr)
		}
		if p.montageStartError != "" || p.tailStartError != "" {
			t.Fatalf("結局缺少來源：montage=%s tail=%s", p.montageStartError, p.tailStartError)
		}
	}
	t.Fatal("正常結局沒有在50000個呈現tick內完成")
}

// #84只支援受版控計畫中的順序Enter選人；未知來源、缺格或方向輸入都拒收。
func verifyParityPreparationOwner(run string, seq int, owner string) error {
	data, err := os.ReadFile(filepath.Join(run, fmt.Sprintf("checkpoint-%04d.json", seq)))
	if err != nil {
		return err
	}
	var cp struct {
		EXE   string   `json:"exe_sha256"`
		Chain []string `json:"input_chain"`
	}
	if err := json.Unmarshal(data, &cp); err != nil {
		return err
	}
	if cp.EXE != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" {
		return fmt.Errorf("選人來源EXE未知")
	}
	for _, address := range cp.Chain {
		if address == owner {
			return nil
		}
	}
	return fmt.Errorf("選人seq%d缺少已證實owner %s", seq, owner)
}

func readParityPreparationControls(run string, from, to, quota int) ([]string, error) {
	if from <= 0 || to <= from || (quota != 15 && quota != 19) {
		return nil, fmt.Errorf("選人序列／quota未知")
	}
	f, err := os.Open(filepath.Join(run, "control-history.jsonl"))
	if err != nil {
		return nil, err
	}
	defer f.Close()
	scanner := bufio.NewScanner(f)
	expected, count := from+1, 0
	var keys []string
	for scanner.Scan() {
		var entry struct {
			Seq int    `json:"seq"`
			Key string `json:"key"`
		}
		if err := json.Unmarshal(scanner.Bytes(), &entry); err != nil {
			return nil, err
		}
		if entry.Seq <= from || entry.Seq > to {
			continue
		}
		knownKey := entry.Key == "" || entry.Key == "enter" || entry.Key == "left" || entry.Key == "right" || entry.Key == "up" || entry.Key == "down"
		if entry.Seq != expected || !knownKey {
			return nil, fmt.Errorf("選人seq%d輸入缺格／順序未知", entry.Seq)
		}
		expected++
		if entry.Key == "enter" {
			count++
		}
		keys = append(keys, entry.Key)
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	if expected != to+1 || count != quota {
		return nil, fmt.Errorf("選人輸入數量%d與quota%d不符或尾端缺格", count, quota)
	}
	return keys, nil
}

func readParityActions(t *testing.T, path string) []parityAction {
	t.Helper()
	f, err := os.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	var out []parityAction
	scanner := bufio.NewScanner(f)
	scanner.Buffer(make([]byte, 1<<20), 1<<20)
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" {
			continue
		}
		var a parityAction
		if err := json.Unmarshal([]byte(line), &a); err != nil {
			t.Fatalf("actions.jsonl：%v：%s", err, line)
		}
		out = append(out, a)
	}
	return out
}

func (r *parityReplay) playerHasControl() bool {
	g := r.g
	return g.camp != nil && g.camp.NodeID() == r.battle && g.st != nil &&
		g.result == "" && !g.aiBusy && g.battleEvent == nil && g.nativeTurnStaging == nil &&
		g.bannerT == 0 && len(g.dialog) == 0 && g.walk == nil && g.atk == nil && !g.ring &&
		g.nativeClassUIJob == nil && g.spawnIntroTransition == nil && g.indexedTransition == nil &&
		g.nativeUnitPresent == nil && g.actJob == nil && g.camPan == nil && g.focusJob == nil &&
		g.nativePlayerFocus == nil && g.nativeEndTurnRecovery == nil && g.nativePalettePulse == nil &&
		// 行動擊倒的死亡演出（0x1DB65）與它的續行跑完才算交回控制，與 Rust 的
		// parity_player_has_control 相同。少了這兩項，測具會在演出中拍 attack_result、
		// 送 END 或移動，Update 先處理 END 回復就返回，演出永遠推不完（#344）。
		g.nativeCh28PostPresent == nil && !g.nativeActionDeathPresentationPending()
}

func (r *parityReplay) settleTown() {
	g := r.g
	for frame := 0; frame < journeyTownSettleMax; frame++ {
		if g.nativeClassUIJob == nil && g.fade == nil && g.transitionReveal == nil &&
			g.indexedTransition == nil && frame > 10 {
			return
		}
		ackPresents(g)
		if err := parityUpdateGame(g); err != nil {
			r.t.Fatalf("Update：%v", err)
		}
	}
}

func (r *parityReplay) enterTownOption(selection int) {
	g := r.g
	if source, ok := g.composeNativeTownFrame(); ok {
		g.prepPromptSource = append([]byte(nil), source...)
	}
	g.camp.Advance(fmt.Sprintf("opt%d", selection))
	g.enterNode()
}

func (r *parityReplay) ui() string {
	g := r.g
	if g.titlePhase != "" {
		return "title"
	}
	n := g.camp.Node()
	if n == nil {
		return "unknown"
	}
	switch n.Type {
	case "town":
		return "town"
	case "shop":
		return "shop"
	case "church":
		return "church"
	case "hotel":
		return "hotel"
	case "preparation":
		if g.prepRecordSlots {
			return "record_slots"
		}
		if g.nativePreparationPromptActive() && n.Cancel == "" {
			return "record_question"
		}
		return "preparation"
	case "battle":
		switch {
		case len(g.dialog) > 0, g.nativeDeathRewardMessageAwaitingKey():
			return "dialogue"
		case g.ring:
			return "ring"
		case g.sel != nil:
			return "target"
		case g.aiBusy:
			return "enemy"
		default:
			return "cursor"
		}
	case "story", "cutscene":
		return "dialogue"
	}
	return n.Type
}

func (r *parityReplay) units() []parityUnit {
	g := r.g
	if g.st == nil {
		return nil
	}
	var out []parityUnit
	for nativeIndex, u := range g.st.Units {
		if u == nil || !u.OnField || u.HP <= 0 {
			continue
		}
		acted := 0
		if u.Acted {
			acted = 1
		}
		identity := -1
		if u.HasNativeIdentity {
			identity = u.NativeIdentity
		}
		var rawByte8 *int
		if parityHPPolicies[g] != nil && u.HasNativeRecordByte8 {
			value := int(u.NativeRecordByte8)
			rawByte8 = &value
		}
		out = append(out, parityUnit{Group: u.Group, RecordByte8: rawByte8, NativeIndex: nativeIndex, Camp: nativeCampCode(u.Camp), X: u.X, Y: u.Y, HP: u.HP, Identity: identity, Acted: acted,
			PX: int(u.NativeMapPresentation.X), PY: int(u.NativeMapPresentation.Y)})
	}
	return out
}

// nativeCampCode 對應 raw `+6`：0 敵方、1 友軍、2 我方（與 dosgolem 收據一致）。
func nativeCampCode(camp battle.Camp) int {
	switch camp {
	case battle.Own:
		return 2
	case battle.Ally:
		return 1
	default:
		return 0
	}
}

// frame 寫出這一點的 320×200 索引畫面。精靈的待機循環（sub_1297d 的 Idle 0..3）與
// 城鎮游標脈衝相位是 BIOS tick 決定的，兩側不可能逐 tick 對齊；所以每一點寫出
// 全部相位的變體（remake-NNNN-pK.png），verifier 取差異最小的那一張。回傳主檔名
// 與主檔雜湊（相位 0）。
// frameVariant 是一個檢查點的一張候選畫面；橫幅馬賽克各步的 DAC 不同，所以
// 每張自帶調色盤。
type frameVariant struct {
	pix     []byte
	palette color.Palette
}

func (r *parityReplay) frame(kind string) (string, string) {
	if r.skipFrames {
		return "", ""
	}
	g := r.g
	r.paletteCyclePhase = nil
	r.paletteCycleWrite = nil
	r.stageRowOffset = nil
	r.actionOverlayCandidatesProvenance = nil
	var stageTime *time.Time
	if r.currentSeq > 0 && g.nativeMapAssets != nil && g.nativeMapAssets.MapIndex == 23 && g.st != nil && g.st.HasNativeMapViewState {
		offset, err := r.oracleCh23RowOffset()
		if err != nil {
			r.t.Fatal(err)
		}
		frame, err := fdother.LoadSeparatedNativeCh23Stage(separatedAssetPath("surfaces"))
		if err != nil {
			r.t.Fatal(err)
		}
		frozen := time.Now()
		stageTime = &frozen
		clock := g.nativeMapClock
		tick := clock.Sample(frozen)
		candidate := cloneNativeCh23AdapterState(g.nativeCh23State)
		if candidate == nil {
			candidate, err = g.prepareNativeCh23SteadyStage(tick)
			if err != nil || candidate == nil {
				r.t.Fatalf("stage初始化失敗：%v", err)
			}
		}
		candidate.staging = make([]byte, fdother.NativeCh23StageStride*fdother.NativeCh23StageHeight)
		if err := fdother.BlitNativeCh23Stage(frame, candidate.staging); err != nil {
			r.t.Fatal(err)
		}
		if err := fdother.RotateNativeCh23Rows(candidate.staging, offset); err != nil {
			r.t.Fatal(err)
		}
		candidate.tickSnapshot = tick
		savedStage, savedFrozen := g.nativeCh23State, g.nativeMapFrozenNow
		g.nativeCh23State = candidate
		g.nativeMapFrozenNow = func() time.Time { return frozen }
		defer func() { g.nativeCh23State, g.nativeMapFrozenNow = savedStage, savedFrozen }()
		r.stageRowOffset = &offset
	}
	variants := []frameVariant{}
	var palette color.Palette
	switch {
	case g.camp != nil && g.camp.Node() != nil && g.camp.Node().Type == "battle" && g.st != nil:
		// 輔助底面（raw chapter 9/24/25/28/29）：原版收據記下 [0x539FC]。畫面上的底面相位實測是
		// (aux_phase-1)&15 或 (aux_phase-2)&15（強推論：第十章 r4 十四點以 FDOTHER #15 逐相位比對
		// 原版索引畫面，都落在這兩個值之一；差在讀鍵前 0x11EEE 有沒有多推進一次）。兩個各出一組；
		// 收據沒有這個欄位就沿用 BIOS tick 推算。
		auxPhases := []*int{nil}
		if g.nativeMapAssets != nil && g.nativeMapAssets.ChapterAux != nil {
			if phase, ok := r.oracleAuxPhase(r.currentSeq); ok {
				one, two := (phase+15)&15, (phase+14)&15
				auxPhases = []*int{&one, &two}
			}
		}
		defer func() { g.nativeChapterAuxPhaseOverride = nil }()
		saved := g.st.NativeMapCycleState
		savedPhase := g.st.NativeTerrainPhaseState
		savedFlip := g.st.NativeTerrainFlipState
		// 地形逐格動畫（第十章火柱）吃 TerrainCycle（＝idle）與 0x11CAC 的二元 tick 翻轉；翻轉
		// 相位原版 checkpoint 也沒輸出，0／1 各出一組。
		flips := []int{savedFlip.Value}
		if g.st.HasNativeMapBinaryTimingState {
			flips = []int{0, 1}
		}
		// 0x11EEE 對標記格（移動範圍）用 [0x53C1F] 相位選的 LUT 著色，20 個相位對到
		// 11 張 LUT 隨 BIOS 計時脈動；原版 checkpoint 沒有輸出這個相位，所以有標記格
		// 時每張 LUT 各出一個變體，verifier 取差異最小的。
		phases := []int{savedPhase.Phase}
		for _, mode := range g.st.NativeTileBlitModes {
			if mode != 0xff && g.bannerT <= 0 {
				phases = []int{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10}
				break
			}
		}
		// 列舉變體時凍結 BIOS 取樣：兩次合成之間跨過 tick 會推進 idle 或地形脈動相位，
		// 同一個 checkpoint 在不同輪取到不同變體（第八章 reg3 seq 2611 idle、reg3b seq 2322
		// 脈動相位，各 1951／1607 px）。
		frozen := time.Now()
		if stageTime != nil {
			frozen = *stageTime
		}
		savedFrozenNow := g.nativeMapFrozenNow
		if savedFrozenNow != nil {
			frozen = savedFrozenNow()
		}
		g.nativeMapFrozenNow = func() time.Time { return frozen }
		restore := func() {
			g.st.NativeMapCycleState = saved
			g.st.NativeTerrainPhaseState = savedPhase
			g.st.NativeTerrainFlipState = savedFlip
			g.nativeMapFrozenNow = savedFrozenNow
		}
		// 指令環穩態的檢查點：原版 0x179D5 可能在第一次穩態重繪前就讀鍵，畫面還是 0x1741C
		// 最後一張展開幀（第十章 r2 seq 1328 上／下圖示各差 2 列），兩種位置各出一組。
		savedOverlay := parityActionOverlayCandidate{Phase: g.actionOverlayPhase, Frame: g.actionOverlayFrame,
			OpenVariant: g.nativeActionOverlayOpenFrameVariant, BlinkPhase: g.actionOverlayBlink.Phase}
		overlayCandidates := r.actionOverlayCandidates(kind)
		defer r.applyActionOverlayCandidate(savedOverlay)
		for _, auxPhase := range auxPhases {
			g.nativeChapterAuxPhaseOverride = auxPhase
			for _, overlayCandidate := range overlayCandidates {
				r.applyActionOverlayCandidate(overlayCandidate)
				overlayCandidate.FirstVariant = len(variants)
				for _, flip := range flips {
					for _, phase := range phases {
						for idle := 0; idle < 4; idle++ {
							g.st.NativeMapCycleState.Idle = idle
							g.st.NativeTerrainPhaseState.Phase = phase
							g.st.NativeTerrainFlipState.Value = flip
							compose := g.composeNativeMapFrame
							if g.nativeDeathRewardMessageAwaitingKey() {
								// 0x1AA1D 的訊息在 0x13512 設 bit7 之前：底圖上行動單位沒變灰。
								rewardActor := g.nativeSystemEndTurnUI.rewardMessage.actor
								compose = func() error { return g.composeNativeMapFrameBeforeActed(rewardActor) }
							}
							err := compose()
							if err == nil && (g.st.NativeMapCycleState.Idle != idle || g.st.NativeTerrainPhaseState.Phase != phase ||
								g.st.NativeTerrainFlipState.Value != flip) {
								// 0x1297D 在每次重繪開頭依 BIOS tick 推進 idle 相位；上一次重繪
								// 之後若已過四個 tick，這一張會先 +1 再畫，設定的相位就少一張
								// （第四章 seq 934 只差 idle 0 那一幀）。推進後 last tick 已更新，
								// 重設相位再畫一次就不會再推進。
								g.st.NativeMapCycleState.Idle = idle
								g.st.NativeTerrainPhaseState.Phase = phase
								g.st.NativeTerrainFlipState.Value = flip
								err = compose()
							}
							if err != nil {
								restore()
								var prov []string
								for i, u := range g.st.Units {
									if u == nil {
										continue
									}
									prov = append(prov, fmt.Sprintf("%d:camp=%d (%d,%d) fig=%d on=%v hp=%d pres=%v slot=%v key=%v b5=%v id=%v/%d",
										i, u.Camp, u.X, u.Y, u.BattleFig, u.OnField, u.HP, u.HasNativeMapPresentation, u.HasMapSelectorSlot, u.HasMapSelectorKey,
										u.HasNativeRecordByte5, u.HasNativeIdentity, u.NativeIdentity))
								}
								r.t.Fatalf("%s 組不出戰場整幀：%v\n%s", kind, err, strings.Join(prov, "\n"))
							}
							variants = append(variants, r.bannerVariants()...)
						}
					}
				}
				if g.ring {
					overlayCandidate.VariantCount = len(variants) - overlayCandidate.FirstVariant
					r.actionOverlayCandidatesProvenance = append(r.actionOverlayCandidatesProvenance, overlayCandidate)
				}
			}
		}
		restore()
		// 0x4DFCC獨立於人物idle／地形LUT相位。只承接原版已記錄且與raw表完整相符的窗口，
		// 寫候選的私有palette，不改Game DAC、phase/tick或任一indexed像素。其他owner不套用。
		if g.bannerT <= 0 {
			if known, phase, writer, ok := r.oraclePaletteCycleWindow(); ok {
				for i := range variants {
					if len(variants[i].palette) != 256 {
						r.t.Fatal("戰場候選缺少完整色盤")
					}
					candidate := append(color.Palette(nil), variants[i].palette...)
					copy(candidate[0xe0:0xf0], known[0xe0:0xf0])
					variants[i].palette = candidate
				}
				r.paletteCyclePhase = &phase
				r.paletteCycleWrite = writer
			}
		}
	case g.camp != nil && g.camp.Node() != nil && g.camp.Node().Type == "town":
		saved := g.nativeTownUIPulse
		for pulse := 0; pulse < 4; pulse++ {
			g.nativeTownUIPulse = pulse
			source, ok := g.composeNativeTownFrame()
			if !ok {
				g.nativeTownUIPulse = saved
				return "", ""
			}
			variants = append(variants, frameVariant{pix: append([]byte(nil), source...)})
		}
		g.nativeTownUIPulse = saved
		palette = g.nativeClassUI.palette
	case g.camp != nil && g.camp.Node() != nil && g.camp.Node().Type == "hotel":
		// 店主頭像在 0x16559 等待期間會眨眼（DATO 0x81 各幀）、圖示閃爍有四個相位；
		// 原版 checkpoint 沒記這兩個相位，各出一張。
		if g.nativeHotelUI == nil {
			return "", ""
		}
		saved := g.nativeShopUIPulse
		for portraitFrame := range g.nativeHotelUI.portraits {
			for pulse := 0; pulse < 4; pulse++ {
				g.nativeShopUIPulse = pulse
				source, ok := g.composeNativeHotelFrame(portraitFrame)
				if !ok {
					g.nativeShopUIPulse = saved
					return "", ""
				}
				variants = append(variants, frameVariant{pix: append([]byte(nil), source...)})
				if g.nativeHotelMode != "menu" {
					break
				}
			}
		}
		g.nativeShopUIPulse = saved
		palette = g.nativeClassUI.palette
	case g.camp != nil && g.camp.Node() != nil && g.camp.Node().Type == "preparation":
		variants = r.preparationFrameVariants()
		palette = g.nativeClassUI.palette
	case g.camp != nil && g.camp.Node() != nil && g.camp.Node().Type == "shop":
		saved := g.nativeShopUIPulse
		for pulse := 0; pulse < 4; pulse++ {
			g.nativeShopUIPulse = pulse
			source, ok := g.composeNativeShopServiceMenu()
			if !ok {
				break
			}
			variants = append(variants, frameVariant{pix: append([]byte(nil), source...)})
		}
		g.nativeShopUIPulse = saved
		palette = g.nativeClassUI.palette
	default:
		return "", ""
	}
	if len(variants) == 0 {
		return "", ""
	}
	var mainName, mainHash string
	for k, variant := range variants {
		pix := variant.pix
		if len(pix) != 320*200 {
			r.t.Fatalf("%s 相位 %d 的畫面不是 320×200：%d", kind, k, len(pix))
		}
		pal := variant.palette
		if pal == nil {
			pal = palette
		}
		if len(pal) == 0 {
			return "", ""
		}
		pic := image.NewPaletted(image.Rect(0, 0, 320, 200), pal)
		copy(pic.Pix, pix)
		name := fmt.Sprintf("remake-%04d-p%d.png", r.index, k)
		f, err := os.Create(filepath.Join(r.out, name))
		if err != nil {
			r.t.Fatal(err)
		}
		if err := png.Encode(f, pic); err != nil {
			f.Close()
			r.t.Fatal(err)
		}
		f.Close()
		if k == 0 {
			mainName, mainHash = name, fmt.Sprintf("%x", sha256.Sum256(pix))
		}
	}
	return mainName, mainHash
}

func TestParityCh23RowOffsetRequiresOriginalLoaderAndCaller(t *testing.T) {
	loader := `{"step":1,"eip":"0x24D48","eax":"0x1","stack":["0x0","0x0","0x10842","0x0"]}`
	draw := `{"step":2,"eip":"0x24D48","eax":"0x2","stack":["0x0","0x0","0x120B6","0x0"]}`
	present := `{"step":3,"eip":"0x11EED","stack":["0x11D3B","0xA0504","0x140","0x14CCC4","0x1C8","0x138","0xC0"]}`
	trace := loader + "\n" + draw + "\n" + present
	if offset, err := parityCh23RowOffset([]byte(trace), 3); err != nil || offset != 3 {
		t.Fatalf("raw stage offset=%d err=%v", offset, err)
	}
	pending := strings.Replace(draw, `"step":2`, `"step":4`, 1)
	if offset, err := parityCh23RowOffset([]byte(trace+"\n"+pending), 4); err != nil || offset != 3 {
		t.Fatalf("未發布的work相位進入VGA快照：offset=%d err=%v", offset, err)
	}
	for _, bad := range []string{
		draw, "", strings.Replace(loader, "0x10842", "0x12345", 1),
		strings.Replace(loader, `"eax":"0x1"`, `"eax":"0xff"`, 1),
		draw + "\n" + loader,
		loader + "\n" + draw,
		strings.Replace(trace, "0xA0504", "0xA0000", 1),
		strings.Replace(trace, "0x1C8", "0x140", 1),
	} {
		if _, err := parityCh23RowOffset([]byte(bad), 4); err == nil {
			t.Fatal("unknown stage trace accepted")
		}
	}
	reset := strings.Replace(loader, `"step":1`, `"step":4`, 1)
	if _, err := parityCh23RowOffset([]byte(trace+"\n"+reset), 4); err == nil {
		t.Fatal("重載後尚未發布卻沿用舊VGA相位")
	}
	if _, err := parityCh23RowOffset([]byte(trace), 2); err == nil {
		t.Fatal("future present進入快照")
	}
	selection := strings.Replace(strings.Replace(present, `"step":3`, `"step":5`, 1), "0x11D3B", "0x18C5D", 1)
	if offset, err := parityCh23RowOffset([]byte(trace+"\n"+pending+"\n"+selection), 5); err != nil || offset != 5 {
		t.Fatalf("選取介面獨立發布未承接：offset=%d err=%v", offset, err)
	}
	otherSource := strings.Replace(strings.Replace(selection, `"step":5`, `"step":6`, 1), "0x14CCC4", "0x14D3E4", 1)
	if _, err := parityCh23RowOffset([]byte(trace+"\n"+otherSource), 6); err == nil {
		t.Fatal("不同viewport來源的stage相位被猜補")
	}
	resume := strings.Replace(selection, `"step":5`, `"step":7`, 1)
	if offset, err := parityCh23RowOffset([]byte(trace+"\n"+otherSource+"\n"+resume), 7); err != nil || offset != 3 {
		t.Fatalf("已驗work再次發布後未恢復相位：offset=%d err=%v", offset, err)
	}
}

// #155：觀測到的EIP使用受控trace測驗wrapper，不冒充原版收據。
func TestParityCh23CheckpointDuringWorkRotationKeepsPublishedPhase(t *testing.T) {
	run := t.TempDir()
	write := func(name string, value interface{}) {
		t.Helper()
		raw, err := json.Marshal(value)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(run, name), raw, 0600); err != nil {
			t.Fatal(err)
		}
	}
	checkpoint := map[string]interface{}{"steps": 4, "eip": "0x24DBB", "exe_sha256": "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"}
	write("checkpoint-1840.json", checkpoint)
	write("runner.json", map[string]interface{}{"eip_trace_window": map[string]interface{}{"from_step": 0, "to_step": 0, "max_entries": 100}})
	entries := []map[string]interface{}{
		{"step": 1, "eip": "0x24D48", "eax": "0x1", "stack": []string{"0x0", "0x0", "0x10842", "0x0"}},
		{"step": 2, "eip": "0x24D48", "eax": "0x2", "stack": []string{"0x0", "0x0", "0x120B6", "0x0"}},
		{"step": 3, "eip": "0x11EED", "stack": []string{"0x11D3B", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"}},
		{"step": 4, "eip": "0x24D48", "eax": "0x2", "stack": []string{"0x0", "0x0", "0x120B6", "0x0"}},
	}
	var trace []byte
	for _, row := range entries {
		raw, err := json.Marshal(row)
		if err != nil {
			t.Fatal(err)
		}
		trace = append(trace, raw...)
		trace = append(trace, '\n')
	}
	if err := os.WriteFile(filepath.Join(run, "eip-trace.jsonl"), trace, 0600); err != nil {
		t.Fatal(err)
	}
	r := parityReplay{run: run, currentSeq: 1840}
	if offset, err := r.oracleCh23RowOffset(); err != nil || offset != 3 {
		t.Fatalf("已發布的VGA相位被工作旋轉拒收：offset=%d err=%v", offset, err)
	}
	checkpoint["eip"] = "invalid"
	write("checkpoint-1840.json", checkpoint)
	if _, err := r.oracleCh23RowOffset(); err == nil {
		t.Fatal("未知checkpoint EIP被接受")
	}
}

// #150：copy參數直接取正常r6主證據；旋轉序列為受控單元測試，不冒充原版收據。
func TestParityCh23RowOffsetAcceptsWitnessedSourceRebind(t *testing.T) {
	raw, err := os.ReadFile("../../../docs/data/ida/fd2_ch24_stage_runtime_20261003.json")
	if err != nil {
		t.Fatal(err)
	}
	var doc map[string]interface{}
	if err := json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	var before, after map[string]interface{}
	for _, item := range doc["corrections"].([]interface{}) {
		correction := item.(map[string]interface{})
		if correction["issue"] != "#150" {
			continue
		}
		runtime := correction["runtime"].(map[string]interface{})
		change := runtime["normal_source_changes"].([]interface{})[0].(map[string]interface{})
		before, after = change["before"].(map[string]interface{}), change["after"].(map[string]interface{})
	}
	if before == nil || after == nil {
		t.Fatal("缺正常source重綁證據")
	}
	loader := map[string]interface{}{"step": 1, "eip": "0x24D48", "eax": "0x1", "stack": []string{"0x0", "0x0", "0x10842", "0x0"}}
	rotation := map[string]interface{}{"step": uint64(before["step"].(float64)) + 1, "eip": "0x24D48", "eax": "0x2", "stack": []string{"0x0", "0x0", "0x120B6", "0x0"}}
	encode := func(entries ...map[string]interface{}) []byte {
		var trace []byte
		for _, entry := range entries {
			row, err := json.Marshal(entry)
			if err != nil {
				t.Fatal(err)
			}
			trace = append(trace, row...)
			trace = append(trace, '\n')
		}
		return trace
	}
	cutoff := uint64(after["step"].(float64))
	if offset, err := parityCh23RowOffset(encode(loader, before, rotation, after), cutoff); err != nil || offset != 3 {
		t.Fatalf("正常consumer重新綁定未發布：offset=%d err=%v", offset, err)
	}
	clone := func(row map[string]interface{}) map[string]interface{} {
		data, _ := json.Marshal(row)
		var copy map[string]interface{}
		json.Unmarshal(data, &copy)
		return copy
	}
	foreign := clone(after)
	foreign["stack"].([]interface{})[0] = "0x12F57"
	if _, err := parityCh23RowOffset(encode(loader, before, rotation, foreign), cutoff); err == nil {
		t.Fatal("非正常caller重新綁定了來源")
	}
	foreign["step"] = uint64(before["step"].(float64)) + 2
	if offset, err := parityCh23RowOffset(encode(loader, before, rotation, foreign, after), cutoff); err != nil || offset != 3 {
		t.Fatalf("正常copy未解除來源未知：offset=%d err=%v", offset, err)
	}
	for _, src := range []string{"0x0", "garbage", "0x100000000"} {
		bad := clone(after)
		bad["stack"].([]interface{})[3] = src
		if _, err := parityCh23RowOffset(encode(loader, before, rotation, bad), cutoff); err == nil {
			t.Fatalf("錯誤來源%s被承接", src)
		}
	}
	// 舊來源不能由其他caller把新見證撤回；必須再有正常copy見證。
	old := clone(before)
	old["step"] = cutoff + 1
	old["stack"].([]interface{})[0] = "0x18C5D"
	if _, err := parityCh23RowOffset(encode(loader, before, rotation, after, old), cutoff+1); err == nil {
		t.Fatal("其他caller把source回綁到舊來源")
	}
}

// bannerVariants 把目前組好的 nativeMapVGA 配上 DAC 出一張；回合橫幅進行中
// （全員行動完自動換手、END 之後）再把橫幅每一個不同的（馬賽克步、字樣偏移）
// 各出一張——原版 checkpoint 沒記橫幅走到哪一步，verifier 取差異最小的。
// 橫幅期間畫面凍結在進場那一刻，這裡以當前 nativeMapVGA 當那張快照。
func (r *parityReplay) bannerVariants() []frameVariant {
	g := r.g
	out := []frameVariant{}
	if g.bannerT <= 0 || g.banner == "" {
		img, ok := g.nativeMapFrameImage()
		if !ok {
			return out
		}
		if state := g.nativeSystemEndTurnUI; state != nil && state.treasure != nil &&
			g.nativeSystemEndTurnConfirm && g.nativeClassUIJob == nil && g.nativePreparationUI != nil {
			// 相位變體仍走正式取寶底圖 owner；副本避免更新正式狀態與時鐘。
			candidate := *g
			candidateState := *g.st
			candidate.st = &candidateState
			candidate.nativeMapWork = append([]byte(nil), g.nativeMapWork...)
			candidate.nativeMapVGA = append([]byte(nil), g.nativeMapVGA...)
			if err := candidate.composeNativeMapFrameForActionBackground(true); err != nil {
				r.t.Fatalf("取寶底圖相位合成失敗：%v", err)
			}
			img, ok = candidate.nativeMapFrameImage()
			if !ok {
				r.t.Fatal("取寶底圖相位影像不可用")
			}
			// 0x190AC 的取得提問停在 0x19953 讀鍵：畫面是開框時抄下的底圖＋問句＋YES／NO，
			// 選項外框脈動相位原版 checkpoint 沒記，各出一張。
			// 框外是開框時抄下的底圖；輔助底面相位跟著這一張變體走，所以框外改抄目前整幀，
			// 框內（問句與原底圖不同的外接矩形）保留提問畫面。
			x0, y0, x1, y1 := 320, 200, -1, -1
			for i := range state.question {
				if i < len(state.source) && state.question[i] != state.source[i] {
					x, y := i%320, i/320
					x0, y0, x1, y1 = min(x0, x), min(y0, y), max(x1, x), max(y1, y)
				}
			}
			for pulse := 0; pulse < 2; pulse++ {
				pix, err := campaign.ComposeNativeConfirmationChoices(
					state.question, g.nativePreparationUI.choices, state.choice, pulse,
				)
				if err != nil {
					r.t.Fatalf("寶物提問畫面：%v", err)
				}
				if x1 >= 0 && len(img.Pix) == len(pix) {
					merged := append([]byte(nil), img.Pix...)
					for y := y0; y <= y1; y++ {
						copy(merged[y*320+x0:y*320+x1+1], pix[y*320+x0:y*320+x1+1])
					}
					pix = merged
				}
				out = append(out, frameVariant{pix: pix, palette: img.Palette})
			}
			return out
		}
		if g.nativeDeathRewardMessageAwaitingKey() {
			// 0x1AA1D 的訊息：0x1956B 把當下畫面抄走再開對話格，底圖跟著這一張
			// idle／LUT 相位變體走。
			count := len(g.nativeSystemEndTurnUI.rewardMessage.portraits)
			if count == 0 {
				count = 1
			}
			for frame := 0; frame < count; frame++ {
				pix, err := g.composeNativeDeathRewardMessageOn(img.Pix, frame)
				if err != nil {
					r.t.Fatalf("掉落訊息疊不上戰場整幀：%v", err)
				}
				out = append(out, frameVariant{pix: pix, palette: img.Palette})
			}
			return out
		}
		if (g.battleEvent != nil || g.nativeTurnStaging != nil) && len(g.dialog) > 0 && g.nativeStoryDialogueAtInputWait() {
			// 戰場事件對白（死亡程式、回合事件的 0x15F84）停在等鍵處：開框時就組好整幀，
			// 嘴型與箭頭各出變體（第八章 c2 seq 1452 騎士倒下的 text 2）。
			variants, err := g.nativeStoryDialogueWaitVariants()
			if err != nil {
				r.t.Fatalf("戰場事件對白等鍵畫面：%v", err)
			}
			for _, pix := range variants {
				// 對白框外仍是開框當下的待機相位；與升級對白相同，
				// 以此輪已枚舉的整幀承載框外，保留原有對白框與頭像。
				if g.nativeDialogueLayout.Control == "FFEF" || g.nativeDialogueLayout.Control == "FFED" {
					pix = rebaseNativeUpperDialogueFrame(pix, img.Pix)
				} else {
					pix = rebaseNativeLowerDialogueFrame(pix, img.Pix)
				}
				out = append(out, frameVariant{pix: pix, palette: img.Palette})
			}
			return out
		}
		if g.nativeLevelUpDialogueAtWait() {
			// 0x1E292 的對話停在等鍵處：嘴型與箭頭各出變體。底圖是 0x11CAC 開框前那一次
			// 重繪，單位 idle 相位跟著那一拍的 BIOS tick 走，原版 checkpoint 沒記；框外
			// 的部分改抄這一張 idle／LUT 相位變體的整幀（r6 seq 932／1022／1747 只差
			// 框上方敵人的 idle 幀）。
			variants, err := g.nativeStoryDialogueWaitVariants()
			if err != nil {
				r.t.Fatalf("升級對話等鍵畫面：%v", err)
			}
			for _, pix := range variants {
				out = append(out, frameVariant{pix: rebaseNativeLowerDialogueFrame(pix, img.Pix), palette: img.Palette})
			}
			return out
		}
		return append(out, frameVariant{pix: append([]byte(nil), img.Pix...), palette: img.Palette})
	}
	savedT, savedFrame := g.bannerT, g.bannerFrame
	defer func() { g.bannerT, g.bannerFrame = savedT, savedFrame }()
	seen := map[[3]int]bool{}
	total := phaseBannerFrames(g.banner)
	for t := total; t >= 1; t-- {
		g.bannerT, g.bannerFrame = t, nil
		offset, visible := g.phaseBannerSlideOffset()
		key := [3]int{g.phaseBannerStep(), offset, 0}
		if visible {
			key[2] = 1
		}
		if seen[key] {
			continue
		}
		seen[key] = true
		img, ok := g.nativeMapFrameImage()
		if !ok {
			continue
		}
		out = append(out, frameVariant{pix: append([]byte(nil), img.Pix...), palette: img.Palette})
	}
	return out
}

// rebaseNativeLowerDialogueFrame 把下框對話幀（0x1956B 的 19×5 格框：x 5..314、y 112..197，
// 見 campaign.ComposeNativeStoryDialogueBaseFrame）框外的像素換成另一張戰場整幀。
func rebaseNativeLowerDialogueFrame(variant, base []byte) []byte {
	if len(variant) != 320*200 || len(base) != 320*200 {
		return variant
	}
	out := append([]byte(nil), base...)
	for y := 112; y < 198; y++ {
		copy(out[y*320+5:y*320+315], variant[y*320+5:y*320+315])
	}
	return out
}

func rebaseNativeUpperDialogueFrame(variant, base []byte) []byte {
	if len(variant) != 320*200 || len(base) != 320*200 {
		return variant
	}
	out := append([]byte(nil), base...)
	for y := 2; y < 88; y++ {
		copy(out[y*320+5:y*320+315], variant[y*320+5:y*320+315])
	}
	return out
}

func (r *parityReplay) checkpoint(kind string, seq int, ui string, withFrame bool, extra ...string) parityCheckpoint {
	g := r.g
	cp := parityCheckpoint{Index: r.index, Kind: kind, OracleSeq: seq, Node: g.camp.NodeID(), UI: ui,
		Gold: g.gold, RNGWord: int(g.nativeRNGState), Cursor: []int{g.curX, g.curY}, Units: r.units()}
	if g.st != nil && g.st.HasNativeMapViewState {
		cp.Camera = []int{g.st.NativeMapViewState.CameraX, g.st.NativeMapViewState.CameraY}
	}
	for _, e := range extra {
		if e == "rng_synced" {
			cp.RNGSynced = true
		} else {
			cp.Note = e
		}
	}
	if g.st != nil {
		cp.Round = g.st.Turn
		if policy := parityHPPolicies[g]; policy != nil {
			cp.HPLocks = append([]parityHPLockCell(nil), policy.cells...)
			cp.EventState = append([]byte(nil), g.st.NativeEventState[:]...)
			cp.RuntimeUnitCount = len(g.st.Units)
			cp.RuntimeGroups = map[int]int{}
			for _, unit := range g.st.Units {
				if unit != nil {
					cp.RuntimeGroups[unit.Group]++
				}
			}
		}
		if os.Getenv("FD2_PARITY_TRACE_KEYS") != "" {
			for index, unit := range g.st.Units {
				if unit != nil && unit.OnField && unit.HP > 0 {
					r.t.Logf("stat seq=%d kind=%s record=%d lv=%d exp=%.0f base=%d/%d effective=%d/%d dx=%d", seq, kind, index, unit.Lv, unit.Exp, unit.BaseAP, unit.BaseDP, unit.AP, unit.DP, unit.DX)
				}
			}
		}
	}
	if withFrame {
		r.currentSeq = seq
		cp.Frame, cp.FrameHash = r.frame(kind)
		cp.PaletteCyclePhase = r.paletteCyclePhase
		cp.PaletteCycleWrite = r.paletteCycleWrite
		cp.StageRowOffset = r.stageRowOffset
		cp.ActionOverlayCandidates = r.actionOverlayCandidatesProvenance
	}
	r.write(cp)
	return cp
}

func (r *parityReplay) write(cp parityCheckpoint) {
	encoded, _ := json.Marshal(cp)
	fmt.Fprintf(r.log, "%s\n", encoded)
	r.index++
}

func (r *parityReplay) note(action parityAction, text string) {
	r.write(parityCheckpoint{Index: r.index, Kind: action.Kind, OracleSeq: action.Seq, Node: r.g.camp.NodeID(),
		UI: r.ui(), Gold: r.g.gold, RNGWord: int(r.g.nativeRNGState), Note: text})
}

func (r *parityReplay) syncRNG(action parityAction) bool {
	if action.RNGWord == nil {
		return false
	}
	r.g.nativeRNGState = uint16(*action.RNGWord)
	return true
}

func (r *parityReplay) selectUnit(action parityAction) *battle.Unit {
	t, g := r.t, r.g
	if !pump(t, g, journeyStoryFrames, r.playerHasControl) {
		t.Fatalf("select(seq %d)：玩家沒有操作權\n阻塞：%s", action.Seq, ch01Blockers(g))
	}
	// 先重走上一個動作到 select 之間的方向鍵：游標經過的格子會推 HUD anchor
	//（0x11B48 家族每步重繪走 0x1ACF3）。第八章 r1 seq 1919..1923 左三上二，途中可見游標
	// (2,6) 把小窗翻到右邊；瞬移到選取格就漏掉那一步（seq 1924 起 4600 px）。
	r.replayDirectionKeys(action)
	if !g.positionScreenshotCursor(action.At[0], action.At[1]) {
		t.Fatalf("select(seq %d)：游標移不到 (%d,%d)", action.Seq, action.At[0], action.At[1])
	}
	g.confirm()
	if g.sel == nil || g.sel.X != action.At[0] || g.sel.Y != action.At[1] {
		r.checkpoint("select", action.Seq, r.ui(), true,
			fmt.Sprintf("divergence: 原版在 (%d,%d) 選到單位，重製端沒有（err=%q）", action.At[0], action.At[1], g.loadErr))
		if g.sel != nil {
			r.releaseSelection()
		}
		if g.nativeSystemCursorOverlay || g.ring {
			// 空格上的 enter 開的是系統選單（0x117E7→0x16F55）；等同原版側送 esc 退回地圖游標。
			pump(t, g, 240, func() bool { return !g.actionOverlayBlocksInput() })
			g.resetActionOverlayLifecycle()
		}
		return nil
	}
	r.checkpoint("select", action.Seq, "target", true)
	return g.sel
}

// releaseSelection 把誤選的單位放掉（等同原版在 target 模式送 esc）。
func (r *parityReplay) releaseSelection() {
	g := r.g
	g.clearNativePlayerMovement()
	g.sel, g.reach, g.moved = nil, nil, false
}

// standDown 讓目前選中的單位就地待機，分岔之後用它把回合推得動。
func (r *parityReplay) standDown(action parityAction, actor *battle.Unit) {
	t, g := r.t, r.g
	if actor == nil || g.sel != actor {
		return
	}
	if !g.ring {
		g.confirm()
		pump(t, g, 240, func() bool { return g.ring })
	}
	if !g.ring || !nativeActionSelectable(g.actionOverlayAvailability(), 3) {
		return
	}
	g.ringSel = 3
	closeRing(t, g, g.finishSelectedWait)
	pump(t, g, ch01FrameBudget, func() bool { return actor.Acted || actor.HP <= 0 })
	r.checkpoint("stand_down", action.Seq, "cursor", false, "divergence 之後就地待機")
}

func (r *parityReplay) moveUnit(action parityAction, actor *battle.Unit) bool {
	t, g := r.t, r.g
	if actor == nil {
		t.Fatalf("move(seq %d)：沒有先 select", action.Seq)
	}
	// 驅動端在 select 與 move 之間可能繞路（先試別的格、被拒絕的 enter）；鏡頭
	// 跟著這些方向鍵捲動，只走直線會停在不同的鏡頭位置（r9 seq 459：原版 camera_y
	// 11、直線重播 12）。有 control-history 就照按鍵重走，沒有才走直線。
	if !r.replayCursorKeys(action) {
		if !g.positionScreenshotCursor(action.To[0], action.To[1]) {
			t.Fatalf("move(seq %d)：游標移不到 (%d,%d)", action.Seq, action.To[0], action.To[1])
		}
	}
	if r.walkStartedEarly {
		// 走行已在重走按鍵時開始（游標跟著走行，不在目的格）。
		r.walkStartedEarly = false
	} else {
		if g.curX != action.To[0] || g.curY != action.To[1] {
			t.Fatalf("move(seq %d)：照原版按鍵走完游標在 (%d,%d)，不是 (%d,%d)", action.Seq, g.curX, g.curY, action.To[0], action.To[1])
		}
		g.confirm()
	}
	if g.walk == nil && !(g.ring && action.From[0] == action.To[0] && action.From[1] == action.To[1]) {
		r.checkpoint("move", action.Seq, r.ui(), true,
			fmt.Sprintf("divergence: (%d,%d)→(%d,%d) 原版接受、重製端拒絕（err=%q）",
				action.From[0], action.From[1], action.To[0], action.To[1], g.loadErr))
		if !g.positionScreenshotCursor(actor.X, actor.Y) {
			t.Fatalf("move(seq %d)：分岔後游標移不回 (%d,%d)", action.Seq, actor.X, actor.Y)
		}
		r.standDown(action, actor)
		return false
	}
	if !pump(t, g, ch01FrameBudget, func() bool { return g.walk == nil }) {
		t.Fatalf("move(seq %d)：移動動畫沒有結束", action.Seq)
	}
	if !pump(t, g, 240, func() bool { return g.ring }) {
		t.Fatalf("move(seq %d)：走到 (%d,%d) 之後沒有開指令環", action.Seq, action.To[0], action.To[1])
	}
	r.settleActionOverlay(action)
	r.checkpoint("move", action.Seq, "ring", true)
	return true
}

// replayCursorKeys 重走 (prevSeq, action.Seq) 之間的方向鍵與 enter：方向鍵走鍵盤
// 游標處理器（0x11B48 家族），enter 走 confirm——原版側那些 enter 都被拒絕了（否則
// 動作就會記在那個 seq），重製端若接受就是分岔，直接 Fatalf。沒有按鍵資料回 false。
func (r *parityReplay) replayCursorKeys(action parityAction) bool {
	t, g := r.t, r.g
	if r.keys == nil {
		return false
	}
	walked := false
	for seq := r.prevSeq + 1; seq < action.Seq; seq++ {
		switch r.keys[seq] {
		case "up":
			g.moveMapCursor(0, -1)
		case "down":
			g.moveMapCursor(0, 1)
		case "left":
			g.moveMapCursor(-1, 0)
		case "right":
			g.moveMapCursor(1, 0)
		case "enter":
			atX, atY := g.curX, g.curY
			g.confirm()
			if g.walk != nil {
				// 驅動端有時在 enter 之後多等一格才確認進了指令環，move 就記在後一個
				// seq（第五章 r5 seq 601 enter、602 記 move）：那個 enter 就是這次移動，
				// 只要按下時游標在目的格、之後到 action.Seq 之間沒有再送鍵。
				if atX == action.To[0] && atY == action.To[1] && r.onlyIdleKeysUntil(seq+1, action.Seq) {
					r.walkStartedEarly = true
					return true
				}
				t.Fatalf("move(seq %d)：原版在 seq %d 的 enter 被拒絕，重製端卻接受並開始走行（游標 (%d,%d)）",
					action.Seq, seq, atX, atY)
			}
		default:
			continue
		}
		if os.Getenv("FD2_PARITY_TRACE_KEYS") != "" && g.st != nil && g.st.HasNativeMapViewState {
			v := g.st.NativeMapViewState
			t.Logf("key seq=%d %s cursor=(%d,%d) camera=(%d,%d) visible=(%d,%d) range=%d anchor=%#x gateB=%d", seq, r.keys[seq],
				v.CursorX, v.CursorY, v.CameraX, v.CameraY, v.VisibleCursorX, v.VisibleCursorY,
				g.st.NativeMapRangeMode, g.st.NativeMapHUDState.AnchorX, g.st.NativeMapHUDState.DisplayGateB)
		}
		walked = true
	}
	return walked
}

// replayDirectionKeys 只重走 (prevSeq, action.Seq) 之間的方向鍵，不碰 enter／esc：select
// 之前那些鍵是驅動端把游標推到單位上，沒有被拒絕的確認可比對。起點要和原版側上一個動作
// 的 checkpoint 游標同一格才重走；起點不同（例如攻擊者反擊陣亡後游標停的格子不同，第四章
// r13 seq 793）從別處走同樣的鍵會把鏡頭推歪，那種情況照舊直接定位。
func (r *parityReplay) replayDirectionKeys(action parityAction) {
	g := r.g
	previous := max(r.prevSeq, r.keysConsumedThrough)
	// 前提檢查取第一個方向鍵之前那一格的檢查點：上一個動作的檢查點可能在 0x1A30B 換手
	// 中途取樣（第十章 r4 seq 3613 游標還在 (10,27)，之後回合開頭聚焦才到 (16,28)），拿它
	// 比會把整段鍵跳過、瞬移到選取格，漏掉途中 HUD 翻邊（seq 3645 起約 4300 px）。
	firstKey := -1
	for seq := previous + 1; seq < action.Seq; seq++ {
		switch r.keys[seq] {
		case "up", "down", "left", "right":
			firstKey = seq
		}
		if firstKey >= 0 {
			break
		}
	}
	if firstKey < 0 {
		return
	}
	raw, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", firstKey-1)))
	if err != nil {
		return
	}
	var cp struct {
		View struct {
			CursorX int `json:"cursor_x"`
			CursorY int `json:"cursor_y"`
		} `json:"view"`
	}
	if json.Unmarshal(raw, &cp) != nil || cp.View.CursorX != g.curX || cp.View.CursorY != g.curY {
		return
	}
	for seq := previous + 1; seq < action.Seq; seq++ {
		switch r.keys[seq] {
		case "up":
			g.moveMapCursor(0, -1)
		case "down":
			g.moveMapCursor(0, 1)
		case "left":
			g.moveMapCursor(-1, 0)
		case "right":
			g.moveMapCursor(1, 0)
		}
	}
}

// onlyIdleKeysUntil 回報 [from, to) 之間原版側沒有再送任何鍵（只有空字串的前進格）。
func (r *parityReplay) onlyIdleKeysUntil(from, to int) bool {
	for seq := from; seq < to; seq++ {
		if r.keys[seq] != "" {
			return false
		}
	}
	return true
}

// settleActionOverlay 把指令環推到穩態（0x1741C 的四張展開幀播完、進 0x179D5 的
// 停留迴圈）再繼續重播。frame 另列舉 raw 規格的開框與閃爍候選，
// 不由殘差形狀判斷原版 owner，也不讓候選推進正式輸入。
// 展開幀靠「這一幀被畫過」推進，離屏測試用 markActionOverlayDrawn 承認。
func (r *parityReplay) settleActionOverlay(action parityAction) {
	t, g := r.t, r.g
	for i := 0; i < 240 && g.ring && g.actionOverlayBlocksInput(); i++ {
		g.markActionOverlayDrawn()
		if err := parityUpdateGame(g); err != nil {
			t.Fatalf("Update：%v", err)
		}
	}
	if g.ring && g.actionOverlayBlocksInput() {
		t.Fatalf("%s(seq %d)：指令環展開沒有完成", action.Kind, action.Seq)
	}
}

func (r *parityReplay) stayUnit(action parityAction, actor *battle.Unit) {
	t, g := r.t, r.g
	if actor == nil {
		t.Fatalf("stay(seq %d)：沒有先 select", action.Seq)
	}
	// 驅動端在選取之後常先試幾個走不到的格（enter 被拒絕）再把游標移回單位原地：
	// 那些方向鍵會動鏡頭（第六章 r3 seq 1275–1442 讓鏡頭從 y=18 捲到 17），原地待機
	// 的畫面要跟著同一段鍵才會一樣。
	r.replayCursorKeys(action)
	g.confirm()
	if !pump(t, g, 240, func() bool { return g.ring }) {
		t.Fatalf("stay(seq %d)：原地確認之後沒有開指令環", action.Seq)
	}
	r.settleActionOverlay(action)
	r.checkpoint("stay", action.Seq, "ring", true)
}

func (r *parityReplay) attack(action parityAction, actor *battle.Unit) *battle.Unit {
	t, g := r.t, r.g
	r.rejectedAttack = false
	if actor == nil {
		t.Fatalf("attack(seq %d)：沒有先 select", action.Seq)
	}
	available := g.actionOverlayAvailability()
	if !nativeActionSelectable(available, 0) {
		// 位置早已分岔時，原版打得到的格在重製端可能沒有敵人；這是行為 gate
		// 的分岔點，不是重播的執行期錯誤。記下來、改待機，讓後面的節點繼續對。
		r.checkpoint("attack_armed", action.Seq, r.ui(), true,
			fmt.Sprintf("divergence: 原版可攻擊 (%d,%d)→(%d,%d)，重製端指令環攻擊不可選 availability=%v",
				actor.X, actor.Y, action.Target[0], action.Target[1], available))
		r.waitInsteadOfAttack(actor)
		return nil
	}
	g.ringSel = 0
	if !closeRing(t, g, g.beginPlayerAttackTargeting) {
		t.Fatalf("attack(seq %d)：指令環沒有收合", action.Seq)
	}
	if !g.positionScreenshotCursor(action.Target[0], action.Target[1]) {
		t.Fatalf("attack(seq %d)：游標移不到目標 (%d,%d)", action.Seq, action.Target[0], action.Target[1])
	}
	var target *battle.Unit
	for _, u := range g.st.Units {
		if u != nil && u.OnField && u.HP > 0 && u.X == action.Target[0] && u.Y == action.Target[1] {
			target = u
		}
	}
	if target == nil {
		r.checkpoint("attack_armed", action.Seq, r.ui(), true,
			fmt.Sprintf("divergence: 原版攻擊目標格 (%d,%d) 重製端沒有單位", action.Target[0], action.Target[1]))
		// 收掉目標選擇回到指令環，改待機。
		if g.positionScreenshotCursor(actor.X, actor.Y) {
			g.confirm()
			pump(t, g, 240, func() bool { return g.ring })
		}
		r.waitInsteadOfAttack(actor)
		return nil
	}
	extra := []string{}
	if r.syncRNG(action) {
		extra = append(extra, "rng_synced")
	}
	r.checkpoint("attack_armed", action.Seq, "target", true, extra...)
	g.confirm()
	if g.st.HasNativeMapViewState && target == actor && g.sel == actor &&
		g.moved && !g.ring && !actor.Acted && g.atk == nil && g.loadErr == "" {
		// #115：原版自己的格不通過0x115B6，仍在target等鍵；不得強推acted。
		r.rejectedAttack = true
		return target
	}
	hp := target.HP
	pump(t, g, ch01FrameBudget, func() bool {
		return g.atk == nil && g.walk == nil && !g.ring && (target.HP != hp || target.HP <= 0 || actor.Acted)
	})
	// 擊倒有掉落時，原版在行動收尾前停在 0x1AA1D 的訊息等鍵處（第七章 r3 seq 389），
	// 原版側的 attack_result 就是在那裡拍的；先停在那裡讓檢查點拍到，之後再按鍵。
	if !pump(t, g, ch01FrameBudget, func() bool {
		return actor.Acted || actor.HP <= 0 || g.nativeDeathRewardMessageAwaitingKey() || g.nativeLevelUpDialogueAtWait()
	}) {
		t.Fatalf("attack(seq %d)：攻擊之後沒有行動完畢\n阻塞：%s", action.Seq, ch01Blockers(g))
	}
	return target
}

// dismissNativeLevelUpDialogue 逐頁按鍵推完 0x1E292 的對話，直到關框。
func (r *parityReplay) dismissNativeLevelUpDialogue() {
	t, g := r.t, r.g
	if !pump(t, g, ch01FrameBudget*4, func() bool {
		if g.nativeLevelUpDialogue != nil {
			g.stepNativeLevelUpDialogue(true)
		}
		return g.nativeLevelUpDialogue == nil
	}) {
		t.Fatalf("升級對話推不完\n阻塞：%s", ch01Blockers(g))
	}
}

// waitInsteadOfAttack 在攻擊已分岔時讓單位待機，維持「每個單位都行動完」的回合結構。
func (r *parityReplay) waitInsteadOfAttack(actor *battle.Unit) {
	t, g := r.t, r.g
	if g.ring && nativeActionSelectable(g.actionOverlayAvailability(), 3) {
		g.ringSel = 3
		closeRing(t, g, g.finishSelectedWait)
		pump(t, g, ch01FrameBudget, func() bool { return actor.Acted || actor.HP <= 0 })
	}
}

// #115：只承接受版控oracle已記錄的取消→待機鍵序。未匹配就拒收，不補猜測鍵。
func (r *parityReplay) finishRejectedAttackFromKeys(action parityAction, actor *battle.Unit) {
	var keys []string
	last := action.Seq
	for seq := action.Seq + 1; seq <= action.Seq+64 && len(keys) < 3; seq++ {
		if key := r.keys[seq]; key != "" {
			keys = append(keys, key)
			last = seq
		}
	}
	if len(keys) != 3 || keys[0] != "esc" || keys[1] != "down" || keys[2] != "enter" {
		r.t.Fatalf("rejected attack(seq %d)：沒有原版取消／待機鍵序 %v", action.Seq, keys)
	}
	if actor == nil || actor != r.g.sel || !r.g.returnPlayerAttackTargetToRing() {
		r.t.Fatalf("rejected attack(seq %d)：正式取消owner拒收", action.Seq)
	}
	r.settleActionOverlay(action)
	r.waitInsteadOfAttack(actor)
	if !actor.Acted {
		r.t.Fatalf("rejected attack(seq %d)：正常指令環待機未完成", action.Seq)
	}
	r.keysConsumedThrough = last
}

func (r *parityReplay) checkpointAttackResult(action parityAction, actor *battle.Unit, _ *battle.Unit, _ [2]int) {
	g := r.g
	if r.rejectedAttack {
		r.checkpoint("attack_result", action.Seq, r.ui(), true)
		r.finishRejectedAttackFromKeys(action, actor)
		r.rejectedAttack = false
		return
	}
	// 攻擊收尾之後可能接 0x1AA1D 的掉落訊息（等鍵）、0x1E292 的經驗／升級對話（每個 FFFD
	// 等鍵；只有經驗那一頁走 0x1E5C0 計時自己關）、死亡對白；推到玩家再度有操作權、停在
	// 等鍵處或戰鬥結束。原版側的 attack_result 就是在第一個等鍵處拍的。
	// 死亡程式的對白（第八章騎士 slot 10 倒下跑事件 29 的 text 2）也是等鍵處：原版側 c2
	// seq 1452 停在那一頁打完字的畫面。pump 會自己按掉戰場事件對白，所以在按之前先停。
	deathDialogueOpen := func() bool {
		return (g.battleEvent != nil || g.nativeTurnStaging != nil) && len(g.dialog) > 0
	}
	settled := func() bool {
		return r.playerHasControl() || g.nativeDeathRewardMessageAwaitingKey() || g.nativeLevelUpDialogueAtWait() ||
			deathDialogueOpen() || g.result != "" || g.camp.NodeID() != r.battle
	}
	pump(r.t, g, ch01FrameBudget, settled)
	if deathDialogueOpen() {
		// 對白一出現就停下，不按鍵推到這一頁打完字（pump 每幀都會替戰場事件對白按 enter）。
		for frame := 0; frame < ch01FrameBudget && !storyEnterReady(g); frame++ {
			ackPresents(g)
			if err := parityUpdateGame(g); err != nil {
				r.t.Fatalf("Update：%v", err)
			}
		}
	}
	r.checkpoint("attack_result", action.Seq, r.ui(), true)
	if deathDialogueOpen() {
		// 原版驅動端在死亡事件對白之後仍逐則送 enter；接著可能是玩家升級，
		// 不能交給只會在 aiBusy 時按升級訊息的共用 pump，否則下一次 select 會卡住。
		pump(r.t, g, ch01FrameBudget, func() bool {
			return r.playerHasControl() || g.nativeDeathRewardMessageAwaitingKey() ||
				g.nativeLevelUpDialogueAtWait() || g.result != "" || g.camp.NodeID() != r.battle
		})
	}
	// 原版側驅動端在 attack_result 之後對每個等鍵處送 enter（finish-dialogue），直到回到
	// 游標才做下一個動作：掉落訊息一鍵、升級對話每頁一鍵（r4 seq 969..973、r6 seq
	// 1837..1841）。同一次行動可能先掉落再升級（0x18890 handler 裡的 0x1AA1D 在 0x1196D 的
	// 0x1E292 之前），照同樣順序按完。
	for step := 0; step < 8; step++ {
		switch {
		case g.nativeLevelUpDialogue != nil:
			r.dismissNativeLevelUpDialogue()
		case g.nativeDeathRewardMessageAwaitingKey():
			g.acknowledgeNativeDeathRewardMessage()
			pump(r.t, g, ch01FrameBudget, func() bool { return g.nativeSystemEndTurnUI == nil })
		default:
			return
		}
		pump(r.t, g, ch01FrameBudget, settled)
	}
	r.t.Fatalf("attack_result(seq %d)：攻擊之後的等鍵訊息按不完\n阻塞：%s", action.Seq, ch01Blockers(g))
}

func (r *parityReplay) waitUnit(action parityAction, actor *battle.Unit) {
	t, g := r.t, r.g
	if actor == nil {
		t.Fatalf("wait(seq %d)：沒有先 select", action.Seq)
	}
	available := g.actionOverlayAvailability()
	if !nativeActionSelectable(available, 3) {
		t.Fatalf("wait(seq %d)：待機不可選 availability=%v", action.Seq, available)
	}
	g.ringSel = 3
	if !closeRing(t, g, g.finishSelectedWait) {
		t.Fatalf("wait(seq %d)：指令環沒有收合", action.Seq)
	}
	// 待機在寶物格會停在 0x190AC 的取得提示；驅動端一律按 enter（預設 YES，再確認取得訊息）。
	// 原版側的 wait 檢查點是在提示問句等鍵時取的（0x19953 讀鍵，金錢還沒加），所以
	// 重製端也在問句展開完、回答之前取這一點。
	checkpointed := false
	if !pump(t, g, ch01FrameBudget, func() bool {
		if state := g.nativeSystemEndTurnUI; !checkpointed && state != nil && state.treasure != nil &&
			g.nativeSystemEndTurnConfirm && g.nativeClassUIJob == nil && !state.treasure.awaitAck {
			r.checkpoint("wait", action.Seq, "treasure", true)
			checkpointed = true
		}
		answerNativeTreasurePrompt(g)
		return (actor.Acted && g.nativeLevelUpDialogue == nil && g.nativeFieldEventPending == nil) || actor.HP <= 0
	}) {
		t.Fatalf("wait(seq %d)：待機之後沒有行動完畢\n阻塞：%s", action.Seq, ch01Blockers(g))
	}
	if !checkpointed {
		// selector0事件在Acted之後同步開對白。原版wait可停在第一段等鍵，
		// 不能用Acted把開框之前的戰場當成同狀態畫面；不按鍵先等文字發布。
		if g.battleEvent != nil {
			for frame := 0; frame < ch01FrameBudget && !storyEnterReady(g); frame++ {
				ackPresents(g)
				if err := parityUpdateGame(g); err != nil {
					t.Fatalf("wait事件對白Update：%v", err)
				}
			}
			if !storyEnterReady(g) {
				t.Fatalf("wait(seq %d)：事件對白未到等鍵", action.Seq)
			}
		}
		r.checkpoint("wait", action.Seq, r.ui(), true)
	}
}

// 沿正式物品面板、目標規劃與回復交易消費原有藥水，不直接改HP或物品欄。
func (r *parityReplay) useSelfRestoreItem(action parityAction, actor *battle.Unit) {
	t, g := r.t, r.g
	if actor == nil || action.Index == nil || action.Slot == nil || action.ItemID == nil ||
		*action.ItemID != 195 || *action.Slot < 0 || *action.Slot >= 8 ||
		*action.Index < 0 || *action.Index >= len(g.st.Units) || g.st.Units[*action.Index] != actor ||
		!nativeActionSelectable(g.actionOverlayAvailability(), 2) {
		t.Fatal("item_use缺少已選角色、原始槽或指令環來源")
	}
	occupied, itemID := g.nativeItemMenuSlot(actor, *action.Slot)
	if !occupied || itemID != *action.ItemID || actor.HP <= 0 || actor.HP >= actor.MaxHP {
		t.Fatal("item_use原有回復品或受傷狀態不符")
	}
	beforeHP := actor.HP
	beforeFlags := append([]int(nil), actor.NativeInventoryFlags...)
	beforeSlots := append([]int(nil), actor.InventorySlots...)
	g.ringSel = 2
	if !closeRing(t, g, func() {
		g.itemOpen, g.itemSel = true, 0
		g.itemAnimStep, g.itemClosing = 0, false
		g.prepareNativeItemPanel(actor)
	}) || !pump(t, g, ch01FrameBudget, func() bool {
		return g.itemOpen && g.nativeItemPanel != nil && g.itemAnimStep == 11
	}) {
		t.Fatal("item_use物品面板沒有正常展開")
	}
	rawSlots := nativeItemRawSlots(actor)
	for g.itemSel < len(rawSlots) && rawSlots[g.itemSel] != *action.Slot {
		selected, _, err := battle.AdvanceNativeItemSelector(g.itemSel, len(rawSlots), 80, true, 1)
		if err != nil || selected <= g.itemSel {
			t.Fatal("item_use原始物品槽無法選取")
		}
		g.itemSel = selected
		if !g.refreshNativeItemPanel(actor) {
			t.Fatal("item_use物品選擇畫面缺失")
		}
	}
	if _, result, err := battle.AdvanceNativeItemSelector(g.itemSel, len(rawSlots), 28, true, 5); err != nil || result != battle.NativeItemSelectorConfirm {
		t.Fatal("item_use未通過正式物品確認規則")
	}
	if started, err := g.beginNativeTargetItem(*action.Slot, itemID); err != nil || !started {
		t.Fatalf("item_use目標選擇：started=%v err=%v", started, err)
	}
	if applied, err := g.applyNativeTargetItem(actor); err != nil || !applied {
		t.Fatalf("item_use回復交易：applied=%v err=%v", applied, err)
	}
	if !pump(t, g, ch01FrameBudget, func() bool { return actor.Acted && r.playerHasControl() }) || actor.HP <= beforeHP {
		t.Fatal("item_use沒有完整回復、消耗及行動完成")
	}
	for slot := 0; slot < 8; slot++ {
		source := slot
		if slot >= *action.Slot {
			source++
		}
		flag, item := 0x80, beforeSlots[7]
		if source < 8 {
			flag, item = beforeFlags[source], beforeSlots[source]
		}
		if actor.NativeInventoryFlags[slot] != flag || actor.InventorySlots[slot] != item {
			t.Fatalf("item_use消耗後槽%d沒有依原生規則補位", slot)
		}
	}
	r.checkpoint("item_use", action.Seq, r.ui(), true)
}

func (r *parityReplay) cancelUnit(action parityAction, actor *battle.Unit) {
	g := r.g
	// 原版側在指令環上 esc：取消這次行動，單位退回移動前那一格（ringInput 的 esc 分支）。
	closeRing(r.t, g, func() {
		g.msg = ""
		if g.sel == nil {
			return
		}
		if g.sel.X == g.selOrigX && g.sel.Y == g.selOrigY {
			g.clearNativePlayerMovement()
			g.sel, g.reach, g.moved = nil, nil, false
			return
		}
		g.sel.SetMapPlacement(g.selOrigX, g.selOrigY, g.sel.Dir)
		g.moved = false
		g.reach = g.st.Reachable(g.sel)
		g.restorePlayerMovementCursor()
	})
	pump(r.t, g, ch01FrameBudget, func() bool { return !g.ring && g.walk == nil })
	r.checkpoint("cancel", action.Seq, r.ui(), true)
}

// endTurn 送 END。stopBeforeAI 為真時只推到敵方回合開始（0x1A30B 的回復與 selector 1
// 事件之後、第一個 AI 行動之前）就停：原版側的 force_enemy_clear 是在 END 之後 20M
// 指令注入的，那時敵方還沒有任何一個單位行動（r9 收據 seq 934→935 之間沒有 0x13A9F
// 入口），所以那一回合的敵方 AI 在原版根本沒跑。
func (r *parityReplay) endTurn(action parityAction, stopBeforeAI bool) {
	t, g := r.t, r.g
	if g.camp.NodeID() != r.battle || g.result != "" {
		r.note(action, "end_turn 時已不在戰場")
		return
	}
	// 全員行動完原版會自己換手（0x13565）：那時敵方回合可能還在跑，原版側的 END
	// 是在下一回合才按下去的。先等到玩家重新拿到操作權，再照原版送 END。
	pump(t, g, ch01FrameBudget*6, func() bool { return g.result != "" || r.playerHasControl() })
	if g.result != "" {
		r.note(action, "end_turn 前戰鬥已分出勝負")
		return
	}
	extra := []string{}
	if r.syncRNG(action) {
		extra = append(extra, "rng_synced")
	}
	// 驅動端開系統選單前先把游標推到空格（第八章 c3 seq 1700 down：(13,22)→(13,23)，鏡頭
	// 跟著下捲一列）。這幾鍵走地圖游標處理器，會改鏡頭；before_seq 之後的方向鍵是選單內
	// 移動，不重走。
	// 上一個動作若也是 END，原版側 checkpoint 的游標是按 END 那一刻、不是敵方回合收尾
	// 0x1A7B0 聚焦之後，不能當起點；改成先在副本上走一遍，終點等於 at 才重走。
	if action.BeforeSeq != nil && len(action.At) == 2 && g.st != nil && g.st.HasNativeMapViewState {
		probe := &battle.State{W: g.st.W, H: g.st.H, NativeMapViewState: g.st.NativeMapViewState, HasNativeMapViewState: true}
		var steps [][2]int
		for seq := r.prevSeq + 1; seq < *action.BeforeSeq; seq++ {
			step, ok := map[string][2]int{"up": {0, -1}, "down": {0, 1}, "left": {-1, 0}, "right": {1, 0}}[r.keys[seq]]
			if ok {
				probe.MoveNativeMapCursor(step[0], step[1])
				steps = append(steps, step)
			}
		}
		if len(steps) > 0 {
			if probe.NativeMapViewState.CursorX == action.At[0] && probe.NativeMapViewState.CursorY == action.At[1] {
				for _, step := range steps {
					g.moveMapCursor(step[0], step[1])
				}
			} else {
				r.note(action, fmt.Sprintf("END 前 %d 個方向鍵從 (%d,%d) 走不到 at (%d,%d)，不重走",
					len(steps), g.st.NativeMapViewState.CursorX, g.st.NativeMapViewState.CursorY, action.At[0], action.At[1]))
			}
		}
	}
	before := g.st.Turn
	g.endTurn()
	if stopBeforeAI {
		// 0x1A30B 先跑友軍 AI（0x1D80B）才進 ENEMY PHASE 橫幅；原版側這一點的檢查點
		// 是橫幅（第四章 seq 934 的 EIP 在 0x4E809 馬賽克裡），所以等到橫幅開始。
		if !pump(t, g, ch01FrameBudget*6, func() bool { return g.result != "" || (g.aiBusy && g.bannerT > 0) }) {
			t.Fatalf("end_turn(seq %d)：敵方回合沒有開始\n阻塞：%s", action.Seq, ch01Blockers(g))
		}
		r.checkpoint("enemy_phase_start", action.Seq, r.ui(), true, extra...)
		r.stoppedBeforeAI = true
		return
	}
	if !pump(t, g, ch01FrameBudget*6, func() bool {
		return g.result != "" || (!g.aiBusy && g.nativeTurnStaging == nil && g.st.Turn > before && r.playerHasControl())
	}) {
		t.Fatalf("end_turn(seq %d)：敵方回合沒有結束（turn %d→%d aiBusy=%v）\n阻塞：%s",
			action.Seq, before, g.st.Turn, g.aiBusy, ch01Blockers(g))
	}
	if g.result != "" {
		data, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", action.Seq)))
		if err != nil {
			t.Fatal(err)
		}
		mid, err := parityTerminalENDOwner(data)
		if err != nil {
			t.Fatal(err)
		}
		// No subsequent player phase exists after a terminal END. Retain its
		// own boundary only when the oracle is still in 0x1A30B. An already
		// entered post-handler retains the established next-action pairing.
		if mid {
			r.checkpoint("end_turn", action.Seq, r.ui(), false, extra...)
			return
		}
	}
	r.checkpoint("after_enemy_phase", action.Seq, r.ui(), true, extra...)
}

func parityTerminalENDOwner(data []byte) (bool, error) {
	var cp struct {
		EXE   string   `json:"exe_sha256"`
		Chain []string `json:"input_chain"`
	}
	if err := json.Unmarshal(data, &cp); err != nil {
		return false, err
	}
	if cp.EXE != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" || len(cp.Chain) == 0 {
		return false, fmt.Errorf("terminal END owner source unavailable")
	}
	for _, address := range cp.Chain {
		value, err := strconv.ParseUint(address, 0, 32)
		if err != nil {
			return false, err
		}
		if value >= 0x1A30B && value < 0x1A7BD {
			return true, nil
		}
	}
	return false, nil
}

func (r *parityReplay) forceEnemyClear(action parityAction, next *parityAction) {
	g := r.g
	deferResult := next != nil && next.Kind == "end_turn"
	if deferResult {
		if next.Round != action.Round || next.BeforeSeq == nil || *next.BeforeSeq <= action.Seq ||
			verifyParityPreparationOwner(r.run, action.Seq, "0x117F8") != nil ||
			verifyParityPreparationOwner(r.run, *next.BeforeSeq, "0x118C6") != nil {
			r.t.Fatal("clear→END 缺少同回合正常玩家游標來源")
		}
		data, err := os.ReadFile(filepath.Join(r.run, fmt.Sprintf("checkpoint-%04d.json", next.Seq)))
		if err != nil {
			r.t.Fatal(err)
		}
		deferResult, err = parityTerminalENDOwner(data)
		if err != nil {
			r.t.Fatal(err)
		}
		// A post-handler owner has already crossed the result boundary.
		// Preserve immediate completion there; only an observed 0x1A30B
		// owner requires the following END to run its selector1 events.
	}
	// 清場前一個動作若不是 END（全員行動完自動換手，原版側是等敵方回合跑完、下一
	// 回合拿回游標才注入），先把換手處理與敵方回合跑完；接在 END 後面的維持在敵方
	// 回合開始時注入（第四章）。
	if !r.stoppedBeforeAI {
		pump(r.t, g, ch01FrameBudget*6, func() bool { return g.result != "" || r.playerHasControl() })
	}
	r.stoppedBeforeAI = false
	// 與 oracle 的 force_enemy_clear 相同的注入：把場上 camp 0 的 HP 寫成 0。
	// 這是明示的修改路徑；收據會標記。
	cleared := 0
	for index, u := range g.st.Units {
		if u != nil && u.OnField && u.Camp == battle.Enemy && u.HP > 0 {
			if parityPreservesEnemy(r.t, g, action.PreservedIndices, index) {
				continue
			}
			u.HP = 0
			cleared++
		}
	}
	if len(action.PreservedIndices) > 0 && (action.Cleared == nil || cleared != *action.Cleared) {
		r.t.Fatalf("保護清敵筆數不符：重製%d，原版%v", cleared, action.Cleared)
	}
	r.checkpoint("force_enemy_clear", action.Seq, r.ui(), false, fmt.Sprintf("cleared=%d（修改路徑）", cleared))
	if deferResult {
		// Oracle remains in the cursor owner. The following normal END must
		// execute selector1 events and JOIN before its own result boundary.
		return
	}
	// 原版在下一個勝負檢查點（單位行動收尾／回合邊界）發現敵方全滅就直接進戰後；
	// 重製端的同一檢查是 checkResult，這裡沒有行動可掛，所以直接呼叫。敵方回合
	// 正要開始時（見 endTurn 的 stopBeforeAI），先把 HP 歸零的記錄標成 +5＝1，
	// AI 掃描才不會讓屍體行動；沒有存活敵人的回合會自己收掉。
	g.st.MarkNativeDeadRecords()
	g.checkResult()
	if g.aiBusy && g.result == "" {
		pump(r.t, g, ch01FrameBudget*6, func() bool { return g.result != "" || r.playerHasControl() })
		g.checkResult()
	}
}

// currentTown 回報現在該在哪個城鎮節點：戰鬥還沒打就是本章城鎮，打完就是下一章的。
func (r *parityReplay) currentTown() string {
	if r.battleDone {
		return r.townAfter
	}
	return r.town
}

func (r *parityReplay) ensureTown() {
	g := r.g
	if g.camp.NodeID() == r.currentTown() {
		return
	}
	if g.camp.NodeID() == r.townAfter {
		r.battleDone = true
		return
	}
	r.ensurePostbattleNode(r.townAfter)
}

// #130：沿既有正常戰果確認與故事輸入，到來源owner對應的戰間節點。
func (r *parityReplay) ensurePostbattleNode(target string) {
	t, g := r.t, r.g
	// 戰鬥結束：等演出收掉，在正式 Enter 邊界確認，走戰後過場到城鎮。
	for frame := 0; frame < 3000 && g.camp.NodeID() == r.battle; frame++ {
		ackPresents(g)
		if resultInputReachable(g) && g.confirmBattleResult() {
			break
		}
		if (g.battleEvent != nil || g.nativeTurnStaging != nil) && len(g.dialog) > 0 {
			g.handleBattleEventDialogueInput(true)
		}
		if err := parityUpdateGame(g); err != nil {
			t.Fatalf("Update：%v", err)
		}
	}
	if g.camp.NodeID() == r.battle {
		t.Fatalf("戰鬥沒有結束：result=%q\n阻塞：%s", g.result, ch01Blockers(g))
	}
	r.checkpoint("battle_result", 0, r.ui(), true)
	j := newJourneyTrace()
	defer func() {
		if !strings.Contains(g.loadErr, "invalid radial LUT remap geometry") {
			return
		}
		t.Logf("戰後徑向幾何：story view=%+v", g.storyNativeMapView)
		if hud, ok := g.nativeMapHUDInput(); ok {
			if in, err := buildNativeMapFrameInput(g.nativeMapAssets, g.m, g.st, nativeMapFrameRuntime{HUD: hud}); err == nil {
				t.Logf("戰後徑向幾何：native frame camera=(%d,%d)", in.Frame.CameraX, in.Frame.CameraY)
			}
		}
		for _, slot := range []int{10, 16} {
			if unit := g.handlerUnitAt(slot); unit != nil {
				t.Logf("戰後徑向幾何：slot%d XY=(%d,%d) presentation=%+v", slot, unit.X, unit.Y, unit.NativeMapPresentation)
			}
		}
	}()
	driveStory(t, g, j, func() bool { return g.camp.NodeID() == target })
	r.battleDone = true
	r.settleTown()
}

func (r *parityReplay) townProbe(action parityAction) {
	t, g := r.t, r.g
	r.ensureTown()
	delta := 1
	if action.Move == "right" {
		delta = -1
	}
	if !g.moveNativeTownSelection(delta) {
		t.Fatalf("town_enter(seq %d)：城鎮選擇無法移動", action.Seq)
	}
	selection := g.campSel
	r.enterTownOption(selection)
	pump(t, g, 120, func() bool { return g.nativeClassUIJob == nil && g.fade == nil })
	r.checkpoint("town_enter", action.Seq, r.ui(), true)
	// 退回城鎮，與原版側的 esc 相同。
	n := g.camp.Node()
	switch {
	case n == nil:
	case n.Type == "shop":
		g.leaveShop()
	case n.Type == "church":
		g.leaveChurch()
	case n.Type == "hotel":
		g.leaveHotel()
	case n.Type == "preparation":
		// 出口提示答 NO：走正式輸入 owner（esc），與原版側送的鍵相同。
		g.handleNativePreparationInput(nativePreparationInput{escape: true})
		pump(t, g, 240, func() bool { return g.camp.NodeID() == r.currentTown() })
	case n.Type == "town":
	default:
		g.camp.Advance("cancel")
		g.nativeTownHubReturn = true
		g.enterNode()
	}
	pump(t, g, 120, func() bool { return g.camp.NodeID() == r.currentTown() })
	if g.camp.NodeID() != r.currentTown() {
		t.Fatalf("town_enter(seq %d)：離開選項 %d 之後沒有回到城鎮：%q", action.Seq, selection, g.camp.NodeID())
	}
}

// #125：只重播原版實際按鍵，缺控制格或非整備owner即拒收。
func (r *parityReplay) replayPreparationRecordKeys(from, to int) {
	t, g := r.t, r.g
	if from <= 0 || to <= from {
		t.Fatal("整備記錄缺少控制序列邊界")
	}
	for seq := from + 1; seq <= to; seq++ {
		key, ok := r.keys[seq]
		if !ok {
			t.Fatalf("整備記錄缺control-history seq%d", seq)
		}
		if key == "" {
			continue
		}
		input := nativePreparationInput{}
		switch key {
		case "enter":
			input.enter = true
		case "esc":
			input.escape = true
		case "up":
			input.up = true
		case "down":
			input.down = true
		case "left":
			input.left = true
		case "right":
			input.right = true
		default:
			t.Fatalf("整備記錄未知按鍵%q", key)
		}
		if !g.handleNativePreparationInput(input) ||
			!pump(t, g, 600, func() bool { return !g.nativeClassUIBlocksInput() }) {
			t.Fatalf("整備記錄seq%d輸入未消費", seq)
		}
	}
}

func (r *parityReplay) preparationSave(action parityAction) {
	t, g := r.t, r.g
	if action.Slot == nil || *action.Slot < 0 || *action.Slot > 3 || !g.prepRecordSlots ||
		g.prepRecordSlotSel != *action.Slot ||
		verifyParityPreparationOwner(r.run, action.Seq, "0x3009C") != nil ||
		verifyParityPreparationOwner(r.run, action.Seq, "0x2CCBB") != nil {
		t.Fatal("整備保存缺少原版四槽owner或selected slot")
	}
	confirms := 0
	for seq := r.prevSeq + 1; seq <= action.Seq; seq++ {
		if r.keys[seq] == "enter" {
			confirms++
		}
	}
	if confirms != 1 {
		t.Fatal("整備保存必須消費一次正常Enter，不能只比既存SAV")
	}
	r.replayPreparationRecordKeys(r.prevSeq, action.Seq)
	if !g.prepRecordSlots || g.prepSelecting || g.nativeChapterSlotSaveErr != nil || g.loadErr != "" {
		t.Fatal("整備保存後沒有保留四槽列表", g.loadErr, g.nativeChapterSlotSaveErr)
	}
	raw, err := os.ReadFile(nativeCurrentSavePath())
	if err != nil {
		t.Fatal(err)
	}
	r.checkpoint("preparation_save", action.Seq, r.ui(), true,
		fmt.Sprintf("save_sha256=%x", sha256.Sum256(raw)))
}

func (r *parityReplay) townSave(action parityAction) {
	t, g := r.t, r.g
	r.ensureTown()
	slot := 0
	if action.Slot != nil {
		slot = *action.Slot
	}
	// 原版側：城鎮 hub 停在酒店（0 號）按 enter → 圖示選單 right 一格到存檔 → enter
	// 開四槽列表 → enter 確認第一槽 → 「記錄儲存完畢！」；重製端走同一套原生酒店 UI。
	for guard := 0; g.campSel != 0 && guard < 8; guard++ {
		if !g.moveNativeTownSelection(1) {
			t.Fatalf("town_save(seq %d)：城鎮選擇移不到酒店", action.Seq)
		}
	}
	r.enterTownOption(0)
	pump(t, g, 120, func() bool { return g.nativeClassUIJob == nil && g.fade == nil })
	if n := g.camp.Node(); n == nil || n.Type != "hotel" || g.nativeHotelMode != "menu" {
		t.Fatalf("town_save(seq %d)：沒有進到原生酒店選單（node=%q mode=%q）", action.Seq, g.camp.NodeID(), g.nativeHotelMode)
	}
	for step := 0; step < nativeHotelServiceSave; step++ {
		g.handleNativeHotelInput(nativeHotelInput{delta: 1})
	}
	g.handleNativeHotelInput(nativeHotelInput{enter: true})
	if g.nativeHotelMode != "slots" {
		t.Fatalf("town_save(seq %d)：存檔列表沒有開（mode=%q）", action.Seq, g.nativeHotelMode)
	}
	for g.nativeHotelSlotSel < slot {
		g.handleNativeHotelInput(nativeHotelInput{down: true})
	}
	g.handleNativeHotelInput(nativeHotelInput{enter: true})
	if g.nativeHotelMode != "saved" {
		t.Fatalf("town_save(seq %d)：存檔後沒有「記錄儲存完畢」（mode=%q）", action.Seq, g.nativeHotelMode)
	}
	// 收據記的是寫回後整份 FD2.SAV 的 sha256（與 oracle 的 save_sha256 同一個算法）；
	// 寫不出原版槽就把錯誤寫進 note，verifier 會判 save 項失敗。
	note := ""
	if g.nativeChapterSlotSaveErr != nil {
		note = "原版槽寫回失敗：" + g.nativeChapterSlotSaveErr.Error()
	} else if raw, err := os.ReadFile(nativeCurrentSavePath()); err != nil {
		note = "原版槽寫回後讀不到 FD2.SAV：" + err.Error()
	} else {
		note = fmt.Sprintf("save_sha256=%x", sha256.Sum256(raw))
	}
	if _, err := os.Stat(saveSlotPath(slot)); err != nil {
		note += "；重製端自有存檔未寫出：" + err.Error()
	}
	r.verifyChapterSlotSave(slot)
	r.checkpoint("town_save", action.Seq, "hotel", true, note)
	// 原版側接著 esc 三次回到城鎮：訊息 → 選單 → 離開。
	g.handleNativeHotelInput(nativeHotelInput{esc: true})
	g.handleNativeHotelInput(nativeHotelInput{esc: true})
	pump(t, g, 120, func() bool { return g.camp.NodeID() == r.currentTown() })
	if g.camp.NodeID() != r.currentTown() {
		t.Fatalf("town_save(seq %d)：離開酒店後沒有回到城鎮：%q", action.Seq, g.camp.NodeID())
	}
}

// shopSell 對應驅動端的 shop_sell：武器店（選項 1）賣掉第一位隊員的第一件物品。
// 走的是 town-shop 三章收據同一組正式 owner。
func (r *parityReplay) shopSell(action parityAction) {
	t, g := r.t, r.g
	r.ensureTown()
	for g.campSel != 1 {
		if !g.moveNativeTownSelection(1) {
			t.Fatalf("shop_sell(seq %d)：無法走到武器店", action.Seq)
		}
	}
	r.enterTownOption(1)
	if g.nativeShopMode != "menu" || g.loadErr != "" {
		t.Fatalf("shop_sell(seq %d)：武器店 mode=%q node=%q err=%q", action.Seq, g.nativeShopMode, g.camp.NodeID(), g.loadErr)
	}
	r.checkpoint("shop_menu", action.Seq, "shop", false)
	g.nativeShopUIJob = nil
	rosterOK := g.setupNativeShopSellRoster()
	itemsOK := rosterOK && g.setupNativeShopSellItems()
	if !rosterOK || !itemsOK {
		for _, id := range g.partyJoinOrder {
			u, exists := g.partyRoster[id]
			t.Logf("sell owner diagnostic: id=%d exists=%t native=%d/%t map=%d/%t inventory=%v flags=%v", id, exists, u.NativeIdentity, u.HasNativeIdentity, u.MapSelectorKey, u.HasMapSelectorKey, u.InventorySlots, u.NativeInventoryFlags)
		}
		t.Fatalf("shop_sell(seq %d)：正式 sell roster／item owner 無法建立（roster=%t items=%t）", action.Seq, rosterOK, itemsOK)
	}
	g.nativeShopMode, g.nativeShopSellConfirmSel = "sell_confirm", 0
	if !g.beginNativeShopSellSuccess() || g.nativeShopUIJob == nil {
		t.Fatalf("shop_sell(seq %d)：正式 sell success owner 無法建立", action.Seq)
	}
	for i := 0; i < 2; i++ {
		after := g.nativeShopUIJob.after
		g.nativeShopUIJob = nil
		if after == nil {
			t.Fatalf("shop_sell(seq %d)：sell callback %d 缺失", action.Seq, i)
		}
		after()
	}
	g.leaveShop()
	pump(t, g, 120, func() bool { return g.camp.NodeID() == r.currentTown() })
	r.checkpoint("shop_sell", action.Seq, "town", true)
}

// shopBuy 對應驅動端的 shop_buy：道具店（選項 3）買清單第一件給第一位收件人。
// 鍵序與驅動端相同（enter 進店、enter 購買、enter 第一件、enter YES、enter 第一位），
// 每一鍵都走 handleNativeShopInputState，中間的開關框工作直接收掉（離屏不畫）。
func (r *parityReplay) shopBuy(action parityAction) {
	t, g := r.t, r.g
	r.ensureTown()
	for g.campSel != 3 {
		if !g.moveNativeTownSelection(1) {
			t.Fatalf("shop_buy(seq %d)：無法走到道具店", action.Seq)
		}
	}
	r.enterTownOption(3)
	drain := func() {
		for i := 0; g.nativeShopUIJob != nil; i++ {
			if i > 32 {
				t.Fatalf("shop_buy(seq %d)：商店工作收不完（mode=%q）", action.Seq, g.nativeShopMode)
			}
			after := g.nativeShopUIJob.after
			g.nativeShopUIJob = nil
			if after != nil {
				after()
			}
		}
	}
	drain()
	gold := g.gold
	for _, want := range []string{"menu", "purchase", "confirm", "recipient_consumable"} {
		if g.nativeShopMode != want || g.loadErr != "" {
			t.Fatalf("shop_buy(seq %d)：預期 %q，實際 mode=%q err=%q msg=%q",
				action.Seq, want, g.nativeShopMode, g.loadErr, g.msg)
		}
		g.handleNativeShopInputState(nativeShopTransferInput{enter: true})
		drain()
	}
	// 成功動畫與扣款之後回到購買清單（product loop）。
	if g.nativeShopMode != "purchase" || g.gold == gold {
		t.Fatalf("shop_buy(seq %d)：購買沒有完成（mode=%q gold %d→%d msg=%q）",
			action.Seq, g.nativeShopMode, gold, g.gold, g.msg)
	}
	if action.Gold != nil && g.gold != *action.Gold {
		r.note(action, fmt.Sprintf("金幣 %d，原版 %d", g.gold, *action.Gold))
	}
	g.leaveShop()
	pump(t, g, 120, func() bool { return g.camp.NodeID() == r.currentTown() })
	r.checkpoint("shop_buy", action.Seq, "town", true)
}

// secretChordScanCode 把 dosgolem 鍵表的 F 鍵 chord 名稱換成 BIOS 掃描碼：
// shift-f1..f10 是 0x54..0x5D、ctrl 是 0x5E..0x67、alt 是 0x68..0x71。
func secretChordScanCode(chord string) (int, bool) {
	bases := map[string]int{"shift-f": 0x54, "ctrl-f": 0x5E, "alt-f": 0x68}
	for prefix, base := range bases {
		if strings.HasPrefix(chord, prefix) {
			n, err := strconv.Atoi(strings.TrimPrefix(chord, prefix))
			if err != nil || n < 1 || n > 10 {
				return 0, false
			}
			return base + n - 1, true
		}
	}
	return 0, false
}

// secretShop 對應驅動端的 secret_shop：切到指定建築、送功能鍵 chord、enter 進店。
func (r *parityReplay) secretShop(action parityAction) {
	t, g := r.t, r.g
	r.ensureTown()
	for _, move := range action.Moves {
		delta := 1
		if move == "right" {
			delta = -1
		}
		g.moveNativeTownSelection(delta)
	}
	n := g.camp.Node()
	if n == nil || n.NativeSecretGate == nil {
		t.Fatalf("secret_shop(seq %d)：節點沒有祕密商店 gate", action.Seq)
	}
	// 原版側送的是驅動端計畫裡的 chord；重製端的 gate 是戰役資料的 scan code。兩者要
	// 對得上，不然重製端用自己的資料開門，原版按錯鍵也看不出來。
	if scan, ok := secretChordScanCode(action.Key); !ok || scan != n.NativeSecretGate.ScanCode {
		t.Fatalf("secret_shop(seq %d)：原版側 chord %q（scan %02X）與節點 gate scan %02X 不同",
			action.Seq, action.Key, scan, n.NativeSecretGate.ScanCode)
	}
	if !g.revealNativeTownSecret(n.NativeSecretGate.ScanCode) || !g.camp.ConfirmNativeTownSecret(g.campSel) {
		r.checkpoint("secret_shop", action.Seq, "town", true, fmt.Sprintf("gate 未開：selection=%d scan=%02X", g.campSel, n.NativeSecretGate.ScanCode))
		return
	}
	g.enterNode()
	pump(t, g, 120, func() bool { return g.nativeClassUIJob == nil && g.fade == nil })
	ui := "shop"
	if g.nativeShopMode == "" {
		ui = r.ui()
	}
	r.checkpoint("secret_shop", action.Seq, ui, true)
}

func TestParityPreparationControlsRejectIncompleteOrUnknownSource(t *testing.T) {
	for _, tc := range []struct {
		name   string
		quota  int
		count  int
		remove int
		key    string
		wantOK bool
	}{
		{"normal15", 15, 15, 0, "enter", true},
		{"late19", 19, 19, 0, "enter", true},
		{"missing_selection", 15, 0, 0, "enter", false},
		{"one_short", 15, 14, 0, "enter", false},
		{"one_extra", 15, 16, 0, "enter", false},
		{"missing_middle", 15, 15, 6, "enter", false},
		{"directions_without_selection", 15, 15, 0, "right", false},
		{"unsupported_key", 15, 15, 0, "escape", false},
		{"unknown_quota", 16, 16, 0, "enter", false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			run := t.TempDir()
			var data strings.Builder
			for i := 1; i <= tc.count; i++ {
				if i == tc.remove {
					continue
				}
				fmt.Fprintf(&data, "{\"seq\":%d,\"key\":%q}\n", 43+i, tc.key)
			}
			if err := os.WriteFile(filepath.Join(run, "control-history.jsonl"), []byte(data.String()), 0600); err != nil {
				t.Fatal(err)
			}
			_, err := readParityPreparationControls(run, 43, 43+tc.count, tc.quota)
			if (err == nil) != tc.wantOK {
				t.Fatalf("accepted=%v want=%v err=%v", err == nil, tc.wantOK, err)
			}
		})
	}
	if _, err := readParityPreparationControls(t.TempDir(), 0, 70, 15); err == nil {
		t.Fatal("接受缺少選人mark")
	}
}

func TestParityPreparationOwnerRejectsSharedHelperOrWrongEXE(t *testing.T) {
	const fixedEXE = "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"
	for _, tc := range []struct {
		name, exe, owner string
		wantOK           bool
	}{
		{"proven_selector", fixedEXE, "0x31A2E", true},
		{"shared_render_only", fixedEXE, "0x32051", false},
		{"wrong_exe", "other", "0x31A2E", false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			run := t.TempDir()
			data, err := json.Marshal(map[string]any{"exe_sha256": tc.exe, "input_chain": []string{tc.owner}})
			if err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(run, "checkpoint-0043.json"), data, 0600); err != nil {
				t.Fatal(err)
			}
			err = verifyParityPreparationOwner(run, 43, "0x31A2E")
			if (err == nil) != tc.wantOK {
				t.Fatalf("accepted=%v want=%v err=%v", err == nil, tc.wantOK, err)
			}
		})
	}
}

func TestParityPreparationControlsPreserveDirectionsAndSelectionQuota(t *testing.T) {
	run := t.TempDir()
	keys := append(make([]string, 14), "right", "right", "enter")
	for i := 0; i < 14; i++ {
		keys[i] = "enter"
	}
	var data strings.Builder
	for i, key := range keys {
		fmt.Fprintf(&data, "{\"seq\":%d,\"key\":%q}\n", 45+i, key)
	}
	if err := os.WriteFile(filepath.Join(run, "control-history.jsonl"), []byte(data.String()), 0600); err != nil {
		t.Fatal(err)
	}
	got, err := readParityPreparationControls(run, 44, 61, 15)
	if err != nil || !reflect.DeepEqual(got, keys) {
		t.Fatalf("normal direction history=%v err=%v", got, err)
	}
}

func TestParityTerminalENDUsesObservedOwnerBeforePairing(t *testing.T) {
	const fixed = "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"
	for _, tc := range []struct {
		name, exe, owner string
		wantMid, wantErr bool
	}{
		{"ch19_selector1_dialogue", fixed, "0x1A4CC", true, false},
		{"ch18_already_post_handler", fixed, "0x23D65", false, false},
		{"first_instruction", fixed, "0x1A30B", true, false},
		{"last_instruction", fixed, "0x1A7BC", true, false},
		{"outside_function", fixed, "0x1A7BD", false, false},
		{"wrong_version", "other", "0x1A4CC", false, true},
		{"malformed_owner", fixed, "unknown", false, true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			data, _ := json.Marshal(map[string]any{"exe_sha256": tc.exe, "input_chain": []string{tc.owner}})
			mid, err := parityTerminalENDOwner(data)
			if mid != tc.wantMid || (err != nil) != tc.wantErr {
				t.Fatalf("mid=%v err=%v", mid, err)
			}
		})
	}
}

func TestParityCh23DeferredViewportUsesFramePublication(t *testing.T) {
	run := t.TempDir()
	write := func(name string, value interface{}) {
		t.Helper()
		raw, err := json.Marshal(value)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(run, name), raw, 0600); err != nil {
			t.Fatal(err)
		}
	}
	cp := map[string]interface{}{"steps": 4, "eip": "0x37415", "frame_deferred": true,
		"input_chain": []string{"0x11ED9", "0x18C5D"},
		"exe_sha256":  "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"}
	write("checkpoint-0206.json", cp)
	write("runner.json", map[string]interface{}{"eip_trace_window": map[string]interface{}{"from_step": 0, "to_step": 0, "max_entries": 100}})
	entries := []map[string]interface{}{
		{"step": 1, "eip": "0x24D48", "eax": "0x1", "stack": []string{"0x0", "0x0", "0x10842", "0x0"}},
		{"step": 2, "eip": "0x24D48", "eax": "0x2", "stack": []string{"0x0", "0x0", "0x120B6", "0x0"}},
		{"step": 3, "eip": "0x11EED", "stack": []string{"0x11D3B", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"}},
		{"step": 4, "eip": "0x24D48", "eax": "0x2", "stack": []string{"0x0", "0x0", "0x120B6", "0x0"}},
		{"step": 5, "eip": "0x11EED", "stack": []string{"0x18C5D", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"}},
	}
	check := func(rows []map[string]interface{}) (int, error) {
		t.Helper()
		var raw []byte
		for _, row := range rows {
			line, err := json.Marshal(row)
			if err != nil {
				t.Fatal(err)
			}
			raw = append(raw, line...)
			raw = append(raw, '\n')
		}
		if err := os.WriteFile(filepath.Join(run, "eip-trace.jsonl"), raw, 0600); err != nil {
			t.Fatal(err)
		}
		r := parityReplay{run: run, currentSeq: 206}
		return r.oracleCh23RowOffset()
	}
	if got, err := check(entries); err != nil || got != 5 {
		t.Fatalf("延後PNG未承接新發布：offset=%d err=%v", got, err)
	}
	if _, err := check(entries[:4]); err == nil {
		t.Fatal("缺完成邊界卻接受延後PNG")
	}
	for _, stack := range [][]string{
		{"0x19D59", "0xA0504", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"},
		{"0x18C5D", "0xA0504", "0x140", "0x14D3E4", "0x1C8", "0x138", "0xC0"},
		{"0x18C5D", "0xA0000", "0x140", "0x14CCC4", "0x1C8", "0x138", "0xC0"},
	} {
		bad := append([]map[string]interface{}(nil), entries[:4]...)
		bad = append(bad, map[string]interface{}{"step": 5, "eip": "0x11EED", "stack": stack})
		if _, err := check(bad); err == nil {
			t.Fatalf("錯誤延後copy被接受：%v", stack)
		}
	}
	cp["frame_deferred"] = false
	write("checkpoint-0206.json", cp)
	if got, err := check(entries); err != nil || got != 3 {
		t.Fatalf("未延後PNG的state發布被改動：%d %v", got, err)
	}
	cp["frame_deferred"] = true
	cp["input_chain"] = []string{"0x11ED9", "0x12103"}
	write("checkpoint-0206.json", cp)
	if got, err := check(entries); err != nil || got != 3 {
		t.Fatalf("stage→work被當VGA發布：%d %v", got, err)
	}
}

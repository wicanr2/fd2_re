package battle

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"sort"
	"strings"
	"testing"
)

func bindNativeFutureItemRowsForTest(t *testing.T, st *State) {
	t.Helper()
	rows, err := LoadNativeItemEffectRowPrefix("../../assets/data/native_item_effect_rows.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := st.BindNativeFutureItemRows(rows); err != nil {
		t.Fatal(err)
	}
}

func TestNativeEventStateScenarioConditionFailsClosedWhenIncomplete(t *testing.T) {
	path := filepath.Join(t.TempDir(), "scenario.json")
	if err := os.WriteFile(path, []byte(`{
		"events":[{
			"trigger":"on_turn_end",
			"when":{"native_event_state_index":16},
			"do":[]
		}]
	}`), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("partial native event-state condition unexpectedly loaded")
	}
	index := 16
	if (&When{NativeEventStateIndex: &index}).match(&State{}, "") {
		t.Fatal("partial direct native event-state condition unexpectedly matched")
	}
	value, eventID := 1, 90
	_, _, err := (&Scenario{}).ExecuteActionChecked(&State{}, Action{
		Type: "set_native_event_state", NativeEventID: &eventID,
		EventStateIndex: &index, EventStateValue: &value, NativeSource: "0x34996",
	})
	if err == nil {
		t.Fatal("out-of-range native event provenance unexpectedly executed")
	}
}

func TestScenarioPartyUnitsPreserveRuntimeOrderAndDeployment(t *testing.T) {
	sc := &Scenario{
		Party: []PartyMember{
			{Name: "索爾", Fig: 0, HP: 42},
			{Name: "悠妮", Fig: 9, HP: 28},
			{Name: "亞雷斯", Fig: 4, HP: 48},
			{Name: "蓋亞", Fig: 30, HP: 50},
		},
		DeployCells: [][2]int{{7, 20}, {8, 22}, {10, 21}, {11, 23}},
	}
	units := sc.PartyUnits(nil)
	if len(units) != 4 {
		t.Fatalf("party units=%d, want 4", len(units))
	}
	for slot, want := range []struct{ fig, x, y int }{
		{0, 7, 20}, {9, 8, 22}, {4, 10, 21}, {30, 11, 23},
	} {
		u := units[slot]
		if u.Fig != want.fig || u.X != want.x || u.Y != want.y || !u.OnField || u.Camp != Own {
			t.Fatalf("runtime slot %d = %#v, want fig=%d at (%d,%d)", slot, u, want.fig, want.x, want.y)
		}
		if u.BattleFig != want.fig || !u.HasMapSelectorKey || u.MapSelectorKey != want.fig {
			t.Fatalf("fresh JOIN selector source slot %d = battle=%d key=%d known=%v", slot, u.BattleFig, u.MapSelectorKey, u.HasMapSelectorKey)
		}
	}
}

func TestScenarioPartyUnitsUseFDFIELDFallbackCells(t *testing.T) {
	sc := &Scenario{Party: []PartyMember{{Fig: 0}, {Fig: 9}}}
	units := sc.PartyUnits([]Cell{{X: 3, Y: 4}, {X: 5, Y: 6}})
	if units[0].X != 3 || units[0].Y != 4 || units[1].X != 5 || units[1].Y != 6 {
		t.Fatalf("fallback deployment lost: %#v", units)
	}
}

func TestScenarioPartyUnitsCaptureEffectiveStatsAsEquipmentBase(t *testing.T) {
	sc := &Scenario{Party: []PartyMember{{Fig: 0, AP: 16, DP: 12, HIT: 97, EV: 2, MV: 4, AtkMin: 1, AtkMax: 1}}}
	u := sc.PartyUnits(nil)[0]
	if u.EquipmentBaseSet || u.BaseAP != 16 || u.BaseDP != 12 || u.BaseHIT != 97 || u.BaseEV != 2 || u.BaseMV != 4 || len(u.Equipped) != 0 {
		t.Fatalf("equipment base not captured: %#v", u)
	}
}

func TestScenarioPartyUnitsMaterializeRawCommandMask(t *testing.T) {
	sc := &Scenario{Party: []PartyMember{{Name: "原始指令", InitialCommandMask: []byte{0x81, 0x01, 0, 0x80}}}}
	u := sc.PartyUnits(nil)[0]
	got, want := u.NativeCommandIDs(), []int{0, 7, 8, 31}
	if len(got) != len(want) {
		t.Fatalf("native command IDs=%v want %v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("native command IDs=%v want %v", got, want)
		}
	}
}

func TestScenarioPartyUnitsPreserveOptionalNativeIdentity(t *testing.T) {
	identity := 0x2a
	race, class := byte(1), byte(5)
	sc := &Scenario{Party: []PartyMember{{
		Fig: 9, NativeIdentity: &identity,
		NativeRecordRace: &race, NativeRecordClass: &class,
	}}}
	u := sc.PartyUnits(nil)[0]
	if !u.HasNativeIdentity || u.NativeIdentity != identity {
		t.Fatalf("native identity=%d known=%v, want %d/true", u.NativeIdentity, u.HasNativeIdentity, identity)
	}
	if !u.HasNativeRecordRace || u.NativeRecordRace != race ||
		!u.HasNativeRecordClass || u.NativeRecordClass != class {
		t.Fatalf("native race/class=%d/%d known=%v/%v", u.NativeRecordRace, u.NativeRecordClass, u.HasNativeRecordRace, u.HasNativeRecordClass)
	}
	legacy := (&Scenario{Party: []PartyMember{{Fig: 9}}}).PartyUnits(nil)[0]
	if legacy.HasNativeIdentity {
		t.Fatal("legacy Fig must not imply native +0x08 identity")
	}
}

func TestLoadScenarioRejectsNativeIdentityOutsideByte(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad-identity.json")
	if err := os.WriteFile(path, []byte(`{"party":[{"name":"bad","native_identity":256}]}`), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("out-of-range native identity accepted")
	}
}

func TestLoadScenarioRejectsIncompleteNativeSpawnCall(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad-native-spawn.json")
	data := []byte(`{"events":[{"trigger":"on_turn_end","do":[{"type":"spawn_group","groups":[2],"native_event_id":15,"native_spawns":[{"group":2,"via":"spawn_group","source":"0x3464b"}]}]}]}`)
	if err := os.WriteFile(path, data, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("缺少 raw_placement_gate 的原版增援呼叫被接受")
	}
}

func TestLoadScenarioRejectsNativeEventOutsideGlobalTable(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad-native-event.json")
	data := []byte(`{"events":[{"trigger":"on_turn_end","do":[{"type":"spawn_group","groups":[2],"native_event_id":90,"native_spawns":[{"group":2,"via":"spawn_group","source":"0x3464b","raw_placement_gate":1}]}]}]}`)
	if err := os.WriteFile(path, data, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("超出90項全域表的 native_event_id 被接受")
	}
}

func TestLoadScenarioRequiresFollowingActingForNativeIntroSpawn(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad-native-intro.json")
	data := []byte(`{"events":[{"trigger":"on_turn_end","do":[{"type":"spawn_group","groups":[4],"native_event_id":1,"native_spawns":[{"group":4,"via":"spawn_group_with_intro","source":"0x342ce","raw_placement_gate":0}]}]}]}`)
	if err := os.WriteFile(path, data, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("缺少呼叫端 following_acting 的原版 intro spawn 被接受")
	}
	data = []byte(`{"events":[{"trigger":"on_turn_end","do":[{"type":"spawn_group","groups":[4],"native_event_id":1,"native_spawns":[{"group":4,"via":"spawn_group_with_intro","source":"0x342ce","raw_placement_gate":0,"following_acting":{"resource":3,"source":"0x342e7"}}]}]}]}`)
	if err := os.WriteFile(path, data, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("缺少 native_acting_resources 的原版 intro spawn 被接受")
	}
	data = []byte(`{"native_acting_resources":"assets/cutscenes/acting/map32.json","events":[{"trigger":"on_turn_end","do":[{"type":"spawn_group","groups":[4],"native_event_id":1,"native_spawns":[{"group":4,"via":"spawn_group_with_intro","source":"0x342ce","raw_placement_gate":0,"following_acting":{"resource":3,"source":"0x342e7"}}]}]}]}`)
	if err := os.WriteFile(path, data, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err != nil {
		t.Fatalf("完整 native intro provenance/resources 被拒絕：%v", err)
	}
}

func TestGeneratedTurnSpawnsCarryExactNativeCallMetadata(t *testing.T) {
	paths, err := filepath.Glob("../../assets/scenarios/ch*.json")
	if err != nil {
		t.Fatal(err)
	}
	var calls, actions int
	var gateOne []string
	var intro []string
	for _, path := range paths {
		sc, err := LoadScenario(path)
		if err != nil {
			t.Fatalf("%s: %v", path, err)
		}
		for _, event := range sc.Events {
			for _, action := range event.Do {
				if action.Type != "spawn_group" {
					continue
				}
				actions++
				if len(action.NativeSpawns) != len(action.Groups) {
					t.Fatalf("%s/%s: groups=%v native=%v", filepath.Base(path), event.ID, action.Groups, action.NativeSpawns)
				}
				if action.NativeEventID == nil {
					t.Fatalf("%s/%s: 缺少 native_event_id", filepath.Base(path), event.ID)
				}
				for _, call := range action.NativeSpawns {
					calls++
					if call.Via == "spawn_group_with_intro" {
						intro = append(intro, fmt.Sprintf(
							"%d:%d:%s", call.Group, call.FollowingActing.Resource, call.FollowingActing.Source,
						))
					}
					if *call.RawPlacementGate == 1 {
						gateOne = append(gateOne, fmt.Sprintf("%s:%d:%s", filepath.Base(path), call.Group, call.Source))
					}
				}
			}
		}
	}
	// 第十三章 event5 的入口前共用尾段加入第47個呼叫；原始來源
	// 與實際配置另由 TestChapter13Turn4AppendsOriginalRecord59 核對。
	if actions != 47 || calls != 47 {
		t.Fatalf("產生的增援覆蓋 actions/calls=%d/%d，預期 47/47", actions, calls)
	}
	sort.Strings(intro)
	wantIntro := []string{"4:3:0x342e7", "5:4:0x3434f"}
	if fmt.Sprint(intro) != fmt.Sprint(wantIntro) {
		t.Fatalf("intro 後續 acting=%v，預期 %v", intro, wantIntro)
	}
	sort.Strings(gateOne)
	want := []string{
		"ch01.json:6:0x34397",
		"ch02.json:3:0x3444c",
		"ch05.json:2:0x3464b",
		"ch07.json:2:0x34945",
		"ch12.json:2:0x34c95",
		"ch13.json:2:0x34d91",
	}
	sort.Strings(want)
	if fmt.Sprint(gateOne) != fmt.Sprint(want) {
		t.Fatalf("gate=1 呼叫=%v，預期 %v", gateOne, want)
	}
}

func TestChapter13Turn4AppendsOriginalRecord59(t *testing.T) {
	// 獨立 fixture 是 dosgolem 原版第四回合首次新增記錄的 raw checkpoint，
	// 不從 scenario／constructor 的輸出反推預期結果。
	raw, err := os.ReadFile("../../../docs/data/ida/fd2_ch13_result_conditions_20261001.json")
	if err != nil {
		t.Fatal(err)
	}
	var evidence struct {
		Samples []struct {
			Seq   int `json:"control_seq"`
			Units []struct {
				Index int `json:"index"`
				HP    int `json:"hp"`
				X     int `json:"x"`
				Y     int `json:"y"`
				Fig   int `json:"fig"`
			} `json:"units"`
		} `json:"runtime_samples"`
	}
	if err := json.Unmarshal(raw, &evidence); err != nil {
		t.Fatal(err)
	}
	want := []int{}
	for _, sample := range evidence.Samples {
		if sample.Seq == 2034 {
			for _, unit := range sample.Units {
				if unit.Index == 59 {
					want = []int{unit.HP, unit.X, unit.Y, unit.Fig}
				}
			}
		}
	}
	if len(want) != 4 {
		t.Fatal("原版第四回合記錄59的 fixture 缺漏")
	}
	st, err := Load("../../assets/maps/map12/map12_units.json")
	if err != nil {
		t.Fatal(err)
	}
	bindNativeFutureItemRowsForTest(t, st)
	sc, err := LoadScenario("../../assets/scenarios/ch13.json")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := sc.SetupChecked(st); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) != 59 {
		t.Fatalf("第四回合前名冊應有59筆，實際%d", len(st.Units))
	}
	st.Turn, st.NativeRoundCounter = 3, 3
	if actions := sc.TriggerActions(st, "on_turn_end", ""); len(actions) != 0 {
		t.Fatal("第四回合援軍提前出現")
	}
	st.Turn, st.NativeRoundCounter = 4, 4
	actions := sc.TriggerActions(st, "on_turn_end", "")
	if len(actions) != 8 || actions[0].Type != "spawn_group" ||
		actions[0].NativeEventID == nil || *actions[0].NativeEventID != 5 ||
		len(actions[0].NativeSpawns) != 1 || actions[0].NativeSpawns[0].Source != "0x34bee" ||
		actions[0].NativeSpawns[0].RawPlacementGate == nil || *actions[0].NativeSpawns[0].RawPlacementGate != 0 {
		t.Fatalf("event5 缺少先生成group1的完整來源：%+v", actions)
	}
	if _, _, err := sc.ExecuteActionChecked(st, actions[0]); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) != 60 {
		t.Fatalf("第四回合後名冊應有60筆，實際%d", len(st.Units))
	}
	u := st.Units[59]
	if u == nil || u.Camp != Ally || u.Group != 1 ||
		!reflect.DeepEqual([]int{u.HP, u.X, u.Y, u.Fig}, want) {
		t.Fatalf("新增記錄59與原版不符：%+v，原版%v", u, want)
	}
	for i, action := range actions[1:] {
		if action.Type != "dialogue" || action.NativeTextIndex == nil || *action.NativeTextIndex != 1 ||
			action.NativeDialogueRef == nil || action.NativeDialogueRef.Utterance != i {
			t.Fatalf("援軍後第%d句未按原始文字1順序接線：%+v", i, action)
		}
	}
	if actions := sc.TriggerActions(st, "on_turn_end", ""); len(actions) != 0 {
		t.Fatal("event5 在同一回合重複觸發")
	}
}

func TestExecuteActionCheckedUsesNativeTurnSpawnPlacement(t *testing.T) {
	gate := 1
	active := &Unit{
		X: 1, Y: 1,
		MapSelectorKey:           2,
		HasMapSelectorKey:        true,
		NativeMapPresentation:    NativeMapPresentationState{X: 1, Y: 1},
		HasNativeMapPresentation: true,
		NativeRecordByte5:        0,
		HasNativeRecordByte5:     true,
		NativeRecordByte6:        2,
		HasNativeRecordByte6:     true,
	}
	pending := &Unit{
		Group:                   6,
		Lv:                      2,
		MapSelectorKey:          3,
		HasMapSelectorKey:       true,
		NativeRecordByte5:       0,
		HasNativeRecordByte5:    true,
		NativeRecordByte6:       1,
		HasNativeRecordByte6:    true,
		NativePositionRecord:    NativePositionRecord{XWord: 1, YWord: 1},
		HasNativePositionRecord: true,
		NativeConstructor: &NativeConstructorTable{
			Branch: "high_class", Index: 0,
			Record: []byte{4, 5, 10, 0, 3, 6, 7, 8, 9, 0},
		},
		Inventory:            []int{0},
		Equipped:             []bool{true},
		InventorySlots:       []int{0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff},
		NativeInventoryFlags: []int{0x40, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80},
	}
	st := &State{
		W: 3, H: 3, Roster: []*Unit{pending},
		NativeCompositionEventBytes: make([]byte, 9),
	}
	bindNativeFutureItemRowsForTest(t, st)
	if err := st.AppendNativeMapSelectorBatch([]*Unit{active}); err != nil {
		t.Fatal(err)
	}
	sc := &Scenario{RuntimeAppendGroups: true}
	eventID := 3
	action := Action{Type: "spawn_group", Groups: []int{6}, NativeEventID: &eventID, NativeSpawns: []NativeSpawnCall{{
		Group: 6, Via: "spawn_group", Source: "0x34397", RawPlacementGate: &gate,
	}}}
	if _, _, err := sc.ExecuteActionChecked(st, action); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) != 2 || st.Units[1] == pending || st.Units[1].X != 1 || st.Units[1].Y != 1 {
		t.Fatalf("原版 gate=1 增援沒有落在直接座標：units=%#v", st.Units)
	}
	if pending.AP != 0 || pending.HasNativeRecordRace {
		t.Fatal("原子預檢改寫了尚未提交的來源名冊記錄")
	}
}

func TestExecuteActionCheckedFailsClosedWithoutRuntimeRoster(t *testing.T) {
	gate := 1
	sc := &Scenario{RuntimeAppendGroups: true}
	eventID := 3
	action := Action{Type: "spawn_group", Groups: []int{6}, NativeEventID: &eventID, NativeSpawns: []NativeSpawnCall{{
		Group: 6, Via: "spawn_group", Source: "0x34397", RawPlacementGate: &gate,
	}}}
	if _, _, err := sc.ExecuteActionChecked(&State{}, action); err == nil {
		t.Fatal("需要原版名冊的增援在名冊缺失時未採失敗即關閉")
	}
}

func TestExecuteActionCheckedFailsClosedBeforeNativeIntroMutation(t *testing.T) {
	gate, eventID := 0, 1
	acting := &NativeFollowingActing{Resource: 3, Source: "0x342e7"}
	active := &Unit{Name: "active"}
	pending := &Unit{Name: "pending", Group: 4}
	st := &State{Units: []*Unit{active}, Roster: []*Unit{pending}}
	sc := &Scenario{RuntimeAppendGroups: true}
	action := Action{Type: "spawn_group", Groups: []int{4}, NativeEventID: &eventID, NativeSpawns: []NativeSpawnCall{{
		Group: 4, Via: "spawn_group_with_intro", Source: "0x342ce",
		RawPlacementGate: &gate, FollowingActing: acting,
	}}}
	if _, _, err := sc.ExecuteActionChecked(st, action); err == nil {
		t.Fatal("不具視覺／後續 acting adapter 的低階 action executor 把 0x32999 當成一般增援執行")
	}
	if len(st.Units) != 1 || st.Units[0] != active {
		t.Fatalf("失敗前已改變 runtime roster：%#v", st.Units)
	}
}

func TestChapter1SetupMaterializesYuniCommandZero(t *testing.T) {
	st, err := Load("../../assets/map0_units.json")
	if err != nil {
		t.Fatal(err)
	}
	sc, err := LoadScenario("../../assets/scenarios/ch01.json")
	if err != nil {
		t.Fatal(err)
	}
	sc.Setup(st)
	for _, u := range st.Units {
		if u != nil && u.Name == "悠妮" {
			got := u.NativeCommandIDs()
			if len(got) != 1 || got[0] != 0 {
				t.Fatalf("悠妮 native commands=%v, want [0]", got)
			}
			return
		}
	}
	t.Fatal("悠妮 was not materialized by ch01 spawn_party")
}

func TestAdoptHandlerBattleStateSkipsRepeatedOpeningAndKeepsTurnGroups(t *testing.T) {
	sc := &Scenario{
		RuntimeAppendGroups: true,
		Events: []Event{
			{Trigger: "on_battle_start", Once: true, Do: []Action{
				{Type: "spawn_party"},
				{Type: "dialogue", Text: "must not replay"},
			}},
			{Trigger: "on_turn_end", Once: true, When: &When{Turn: 3}, Do: []Action{
				{Type: "spawn_group", Groups: []int{4}},
			}},
		},
	}
	st := &State{Units: []*Unit{{OnField: true}}, Roster: []*Unit{{Group: 4}}}
	if err := sc.AdoptHandlerBattleState(st); err != nil {
		t.Fatal(err)
	}
	if got := sc.Fire(st, "on_battle_start", ""); len(got) != 0 || len(st.Units) != 1 {
		t.Fatalf("adopted opening replayed: dialogue=%v units=%d", got, len(st.Units))
	}
	if !st.PendingGroups[4] {
		t.Fatalf("pending groups=%v", st.PendingGroups)
	}
	st.Turn = 3
	sc.Fire(st, "on_turn_end", "")
	if len(st.Units) != 2 || st.Units[1].Group != 4 {
		t.Fatalf("turn event did not retain adopted roster: %#v", st.Units)
	}
}

func TestAdoptHandlerBattleStateAppendsUnmaterializedInitialGroups(t *testing.T) {
	party := &Unit{Camp: Own, MapSelectorKey: 0, HasMapSelectorKey: true, X: 1, Y: 1}
	if err := party.MaterializeNativeMapPresentation(); err != nil {
		t.Fatal(err)
	}
	group0 := &Unit{Camp: Enemy, Group: 0, MapSelectorKey: 100, HasMapSelectorKey: true, X: 2, Y: 2}
	group1 := &Unit{Camp: Enemy, Group: 1, MapSelectorKey: 101, HasMapSelectorKey: true, X: 3, Y: 3}
	st := &State{Roster: []*Unit{group0, group1}}
	if err := st.AppendNativeMapSelectorBatch([]*Unit{party}); err != nil {
		t.Fatal(err)
	}
	sc := &Scenario{RuntimeAppendGroups: true, InitialGroups: []int{0, 1}}
	if err := sc.AdoptHandlerBattleState(st); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) != 3 || st.Units[1] != group0 || st.Units[2] != group1 || len(st.Roster) != 0 {
		t.Fatalf("adopted initial groups units=%#v roster=%#v", st.Units, st.Roster)
	}
	for index, unit := range st.Units {
		if !unit.HasMapSelectorSlot || !unit.HasNativeMapPresentation {
			t.Fatalf("adopted unit%d lacks native selector/presentation: %#v", index, unit)
		}
	}
}

func TestChapter8UsesNativePartyThenGroup0RuntimeOrder(t *testing.T) {
	st, err := Load("../../assets/maps/map7/map7_units.json")
	if err != nil {
		t.Fatal(err)
	}
	bindNativeFutureItemRowsForTest(t, st)
	sc, err := LoadScenario("../../assets/scenarios/ch08.json")
	if err != nil {
		t.Fatal(err)
	}
	if !sc.RuntimeAppendGroups || len(sc.InitialGroups) != 1 || sc.InitialGroups[0] != 0 {
		t.Fatalf("chapter8 constructor policy runtime=%v initial=%v", sc.RuntimeAppendGroups, sc.InitialGroups)
	}
	sc.Setup(st)
	if len(st.Units) != 29 || len(st.Roster) == 0 {
		t.Fatalf("chapter8 opening units=%d roster=%d", len(st.Units), len(st.Roster))
	}
	for slot := 0; slot < 10; slot++ {
		if st.Units[slot] == nil || st.Units[slot].Camp != Own || !st.Units[slot].HasNativeIdentity {
			t.Fatalf("chapter8 party slot%d=%#v", slot, st.Units[slot])
		}
	}
	for slot := 10; slot < 29; slot++ {
		if st.Units[slot] == nil || st.Units[slot].Group != 0 {
			t.Fatalf("chapter8 group0 slot%d=%#v", slot, st.Units[slot])
		}
	}
	for group := 2; group <= 7; group++ {
		if !st.PendingGroups[group] {
			t.Fatalf("chapter8 reinforcement group%d missing from pending=%v", group, st.PendingGroups)
		}
	}
	for _, group := range []int{1, 8, 9, 10} {
		if st.PendingGroups[group] {
			t.Fatalf("chapter8 group%d has no proven producer but is pending=%v", group, st.PendingGroups)
		}
		for _, unit := range st.Units {
			if unit != nil && unit.Group == group {
				t.Fatalf("chapter8 group%d was materialized without a producer: %#v", group, unit)
			}
		}
	}

	st.Turn = 2
	actions := sc.TriggerActions(st, "on_turn_end", "")
	// event 27 0x349D9：pan (8,2) → delay(100) → 0x10B4E([0x53BEF]) → delay(100)。
	kinds := make([]string, len(actions))
	for i, action := range actions {
		kinds[i] = action.Type
	}
	if !reflect.DeepEqual(kinds, []string{"pan", "delay", "spawn_group", "delay"}) {
		t.Fatalf("chapter8 turn2 actions=%v", kinds)
	}
	if _, _, err := sc.ExecuteActionChecked(st, actions[2]); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) != 31 || st.Units[29] == nil || st.Units[29].Group != 2 ||
		st.Units[30] == nil || st.Units[30].Group != 2 {
		t.Fatalf("chapter8 event27 group2 frontier=%#v", st.Units)
	}
}

func TestLoadScenarioRejectsMalformedPartyCommandMask(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad-mask.json")
	if err := os.WriteFile(path, []byte(`{"party":[{"name":"bad","initial_command_mask":[1,2,3]}]}`), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadScenario(path); err == nil {
		t.Fatal("malformed party command mask was accepted")
	}
}

func TestChapter2RuntimeAppendOrderMatchesOriginalHandlerSlots(t *testing.T) {
	st, err := Load("../../assets/maps/map1/map1_units.json")
	if err != nil {
		t.Fatal(err)
	}
	bindNativeFutureItemRowsForTest(t, st)
	sc, err := LoadScenario("../../assets/scenarios/ch02.json")
	if err != nil {
		t.Fatal(err)
	}
	sc.Setup(st)
	if st.NativeMapSelectorError != nil {
		t.Fatalf("native selector construction failed: %v", st.NativeMapSelectorError)
	}
	for index, u := range st.Units[5:] {
		slot := index + 5
		key, ok := st.NativeMapSpriteKey(u)
		if !ok {
			t.Fatalf("runtime slot %d lacks an enabled native map key", slot)
		}
		if !u.HasBattleFig {
			t.Fatalf("runtime slot %d lacks FDFIELD b1 battle selector", slot)
		}
		want := u.BattleFig // scripted map key and unit+7 both source FDFIELD b1
		if key != want {
			t.Fatalf("runtime slot %d native key=%d, want FDFIELD b1 %d", slot, key, want)
		}
	}
	if len(st.Units) != 21 {
		t.Fatalf("setup runtime units=%d, want party5 + group1/2=16", len(st.Units))
	}
	for slot, portrait := range []int{0, 4, 9, 30, 1} {
		if st.Units[slot].Portrait != portrait || st.Units[slot].Camp != Own {
			t.Fatalf("party slot %d = portrait%d camp%s", slot, st.Units[slot].Portrait, st.Units[slot].Camp)
		}
	}
	for slot, portrait := range []int{134, 133, 134, 133, 134, 133} {
		u := st.Units[slot+5]
		if u.Portrait != portrait || u.Group != 1 || u.Camp != Ally {
			t.Fatalf("villager slot %d = portrait%d group%d camp%s", slot+5, u.Portrait, u.Group, u.Camp)
		}
	}
	if got := st.PendingCount(Enemy); got != 6 {
		t.Fatalf("pending enemies=%d, want scheduled group3 only", got)
	}
	st.Turn = 3
	actions := sc.TriggerActions(st, "on_turn_end", "")
	if len(actions) != 20 || actions[0].Type != "pan" || actions[0].Grid == nil ||
		*actions[0].Grid != [2]int{9, 1} || actions[3].Type != "native_acting" ||
		actions[3].NativeActing == nil || actions[3].NativeActing.Resource != 13 {
		t.Fatal("turn3缺少來源PAN、ACT及完整20個event6動作")
	}
	for index, action := range actions {
		if action.NativeEventID == nil || *action.NativeEventID != 6 || action.Camp != "ally" {
			t.Fatalf("event6動作%d缺selector1來源", index)
		}
		if index >= 5 && index < 14 && (action.Type != "dialogue" || action.NativeTextIndex == nil || *action.NativeTextIndex != 4) {
			t.Fatalf("event6對白%d缺FDTXT002#4來源", index)
		}
		// 純規則路徑只執行名冊與raw寫入；鏡頭／演出／對白另由正常Game章收據驗證。
		if action.Type == "spawn_group" {
			if _, _, err := sc.ExecuteActionChecked(st, action); err != nil {
				t.Fatal(err)
			}
		} else if action.Type == "native_death_op" {
			// GUI owner沿runNativeDeathOp呼叫同一規則；同步Scenario動作不消費此原語。
			if action.NativeDeathOp == nil {
				t.Fatal("event6缺少具型別原生寫入")
			}
			if err := st.ApplyNativeDeathOp(*action.NativeDeathOp); err != nil {
				t.Fatal(err)
			}
		}
	}
	for slot := 5; slot <= 10; slot++ {
		u := st.Units[slot]
		if u.NativeRecordByte34&15 != 4 || u.NativeRecordByte35 != 26 || u.NativeRecordByte36 != 15 {
			t.Fatalf("村民%d欄位 mode=%d x=%d y=%d has=%t/%t/%t", slot, u.NativeRecordByte34, u.NativeRecordByte35, u.NativeRecordByte36, u.HasNativeRecordByte34, u.HasNativeRecordByte35, u.HasNativeRecordByte36)
		}
	}
	if len(st.Units) != 27 {
		t.Fatalf("turn3 exact event6 runtime units=%d, want 27", len(st.Units))
	}
	// turn_events 的第三個 byte 是 0x1A813 的 phase selector，不是陣營；登場單位
	// 的陣營跟著 FDFIELD record +6（這批是 0＝敵軍）。第四章 event 11 的原版收據
	// （parity-ch04.json，turn_events 同樣標 ally）登場的就是 camp 0。
	for _, unit := range st.Units[21:] {
		if unit.Group != 3 || unit.Camp != Enemy || unit.NativeRecordByte6 != 0 || unit.Acted {
			t.Fatalf("turn3 exact event6 unit=%#v", unit)
		}
		if unit.X != int(byte(unit.NativePositionRecord.XWord)) ||
			unit.Y != int(byte(unit.NativePositionRecord.YWord)) {
			t.Fatalf("turn3 gate=1 未採原始 position row：unit=%#v", unit)
		}
	}
	for slot, u := range st.Units {
		if _, ok := st.NativeMapSpriteKey(u); !ok {
			t.Fatalf("post-spawn runtime slot %d lacks an enabled native map key", slot)
		}
	}
	if got := st.AppendGroup(4); got != 1 || len(st.Units) != 28 {
		t.Fatalf("post SPAWN4=%d runtime units=%d, want 1/28", got, len(st.Units))
	}
	hilia := st.Units[27]
	if hilia.Portrait != 8 || hilia.Group != 4 || hilia.X != 22 || hilia.Y != 4 || !hilia.OnField {
		t.Fatalf("post slot27 = %#v", hilia)
	}
	for _, u := range st.Units {
		if u.Group == 255 {
			t.Fatal("group255 placeholder polluted canonical runtime slots")
		}
	}
}

func TestInitialGroupAbsentPartyConditionControlsOnlyOpeningVisibility(t *testing.T) {
	makeState := func() *State {
		return &State{Units: []*Unit{{Group: 0, OnField: true}, {Group: 1, OnField: true}}}
	}
	sc := &Scenario{
		InitialGroups:       []int{0},
		InitialGroupsAbsent: []InitialGroupAbsent{{CharID: 18, Group: 1}},
	}
	present := makeState()
	sc.Party = []PartyMember{{Fig: 18}}
	sc.Setup(present)
	if !present.Units[0].OnField || present.Units[1].OnField {
		t.Fatalf("present char18 opening groups = %#v", present.Units)
	}
	absent := makeState()
	sc.Party = nil
	sc.Setup(absent)
	if !absent.Units[0].OnField || !absent.Units[1].OnField {
		t.Fatalf("absent char18 opening groups = %#v", absent.Units)
	}
}

func TestChapter1Turn3JoinsHanoBeforeSpawningHisGroup(t *testing.T) {
	st, err := Load("../../assets/maps/map0/map0_units.json")
	if err != nil {
		t.Fatal(err)
	}
	bindNativeFutureItemRowsForTest(t, st)
	sc, err := LoadScenario("../../assets/scenarios/ch01.json")
	if err != nil {
		t.Fatal(err)
	}
	sc.Setup(st)
	st.Turn = 3
	sc.Fire(st, "on_turn_end", "")
	joins := sc.TakePartyJoins()
	if len(joins) != 1 || joins[0] != 1 {
		t.Fatalf("turn3 joins=%#v, want Hano char1", joins)
	}
	var hano, hawat *Unit
	for _, unit := range st.Units {
		if unit.Fig == 1 {
			hano = unit
		}
		if unit.Fig == 3 {
			hawat = unit
		}
	}
	if hano == nil || !hano.OnField || hano.Camp != Own {
		t.Fatalf("Hano spawn = %#v, want recruited OWN unit", hano)
	}
	// 哈瓦特是我方，不是 allied NPC：map0 建構資料明列 group7 的 raw `+6 = 2`
	// 且 camp 為 own，ch01 的 spawn_group 也寫 `"camp": "own"`。舊斷言來自手寫
	// 的 `camp: ally`，與原版建構資料矛盾。
	if hawat == nil || !hawat.OnField || hawat.Camp != Own {
		t.Fatalf("Hawat spawn = %#v, want OWN unit", hawat)
	}
	if got := sc.TakePartyJoins(); len(got) != 0 {
		t.Fatalf("party joins were not consumed: %#v", got)
	}
}

func TestChapter3RuntimeAppendOrderMatchesPreHandlerSlots(t *testing.T) {
	st, err := Load("../../assets/maps/map2/map2_units.json")
	if err != nil {
		t.Fatal(err)
	}
	sc, err := LoadScenario("../../assets/scenarios/ch03.json")
	if err != nil {
		t.Fatal(err)
	}
	sc.Setup(st)
	if len(st.Units) != 15 {
		t.Fatalf("chapter3 initial slots=%d, want six party + nine group1 records", len(st.Units))
	}
	for slot, id := range []int{0, 4, 9, 30, 1, 8} {
		if st.Units[slot].Fig != id {
			t.Fatalf("authored party slot%d fig=%d, want %d before JOIN-order adapter", slot, st.Units[slot].Fig, id)
		}
	}
	if st.Units[6].Fig != 2 || st.Units[6].Camp != Ally {
		t.Fatalf("chapter3 slot6 = %#v, want Tino ally", st.Units[6])
	}
	for slot := 7; slot <= 14; slot++ {
		if st.Units[slot].Camp != Enemy {
			t.Fatalf("chapter3 slot%d camp=%v, want enemy", slot, st.Units[slot].Camp)
		}
	}
	for _, unit := range st.Units {
		if unit.Group == 255 {
			t.Fatalf("group255 source padding polluted runtime: %#v", unit)
		}
	}
}

// 事件 9（0x344C2）的每個動作都帶 native_when.any_active=[6,6]（0x3453E 讀記錄 6 的 +5 bit0）。
// 這裡照遊戲端推進回合事件的順序：先判斷條件，條件不成立就跳過，成立才執行；Fire 是同步
// 相容路徑，不看 NativeWhen。原版死亡由扣血寫入端把 +5 寫成 1，直接改 HP 不會碰 +5，
// 所以走 ApplyHPDamage。2026-12-09 #33 隨共用劇本更新（Go 凍結例外，只改測試）。
func TestChapter3Turn3ReinforcementRequiresLivingTinoInRuntimeSlot6(t *testing.T) {
	load := func(t *testing.T) (*State, *Scenario) {
		t.Helper()
		st, err := Load("../../assets/maps/map2/map2_units.json")
		if err != nil {
			t.Fatal(err)
		}
		bindNativeFutureItemRowsForTest(t, st)
		sc, err := LoadScenario("../../assets/scenarios/ch03.json")
		if err != nil {
			t.Fatal(err)
		}
		sc.Setup(st)
		st.Turn = 3
		return st, sc
	}
	type line struct {
		speaker int
		text    string
	}
	run := func(t *testing.T, st *State, sc *Scenario) []line {
		t.Helper()
		actions := sc.TriggerActions(st, "on_turn_end", "")
		if len(actions) == 0 {
			t.Fatal("第3章T3回合事件沒有觸發")
		}
		var lines []line
		for _, a := range actions {
			if a.NativeWhen != nil {
				ok, err := a.NativeWhen.Match(st)
				if err != nil {
					t.Fatal(err)
				}
				if !ok {
					continue
				}
			}
			if r := a.NativeDialogueRef; r != nil {
				text := ""
				for _, page := range r.Pages {
					text += strings.Join(page, "")
				}
				lines = append(lines, line{r.Operand, text})
				continue
			}
			if _, _, err := sc.ExecuteActionChecked(st, a); err != nil {
				t.Fatal(err)
			}
		}
		return lines
	}

	dead, deadScenario := load(t)
	if !dead.Units[6].HasNativeRecordByte5 {
		t.Fatal("記錄 6 缺原版 +5")
	}
	dead.Units[6].ApplyHPDamage(dead.Units[6].HP)
	deadDialogues := run(t, dead, deadScenario)
	if len(dead.Units) != 15 {
		t.Fatalf("dead Tino spawned group2: runtime units=%d, want 15", len(dead.Units))
	}
	if len(deadDialogues) != 0 {
		t.Fatalf("dead Tino played living-only #4 dialogue: %#v", deadDialogues)
	}

	alive, aliveScenario := load(t)
	aliveDialogues := run(t, alive, aliveScenario)
	if len(alive.Units) != 27 {
		t.Fatalf("living Tino runtime units=%d, want 15+12 group2", len(alive.Units))
	}
	want := []int{77, 2, 77, 8, 2, 8, 77}
	if len(aliveDialogues) != len(want) {
		t.Fatalf("turn3 FDTXT_003 #4 dialogues = %#v", aliveDialogues)
	}
	for i, s := range want {
		if aliveDialogues[i].speaker != s {
			t.Fatalf("turn3 FDTXT_003 #4 說話者 = %#v", aliveDialogues)
		}
	}
	if aliveDialogues[1].text != "『如果不是這些年輕人幫忙的　話，我早就沒命了！不過既　然我還活著，我還是要問你　一個問題：到底是誰命令你　來殺我？』" {
		t.Fatalf("turn3 Tino line drifted: %q", aliveDialogues[1].text)
	}
}

func TestChapter3Turn3TriggerPreservesOriginalStagingOrder(t *testing.T) {
	st, err := Load("../../assets/maps/map2/map2_units.json")
	if err != nil {
		t.Fatal(err)
	}
	sc, err := LoadScenario("../../assets/scenarios/ch03.json")
	if err != nil {
		t.Fatal(err)
	}
	sc.Setup(st)
	st.Turn = 3
	actions := sc.TriggerActions(st, "on_turn_end", "")
	wantTypes := []string{"spawn_group", "pan", "delay", "pan", "delay", "dialogue", "dialogue", "dialogue", "dialogue", "dialogue", "dialogue", "dialogue"}
	if len(actions) != len(wantTypes) {
		t.Fatalf("turn3 actions=%d, want %d: %#v", len(actions), len(wantTypes), actions)
	}
	for i, want := range wantTypes {
		if actions[i].Type != want {
			t.Fatalf("turn3 action[%d]=%q, want %q", i, actions[i].Type, want)
		}
	}
	if actions[1].Grid == nil || *actions[1].Grid != [2]int{3, 0} || actions[2].Ms != 800 ||
		actions[3].Grid == nil || *actions[3].Grid != [2]int{3, 17} || actions[4].Ms != 200 {
		t.Fatalf("turn3 PAN/delay staging drifted: %#v", actions[1:5])
	}
	if again := sc.TriggerActions(st, "on_turn_end", ""); len(again) != 0 {
		t.Fatalf("once event triggered twice: %#v", again)
	}
}

// 第九章：開場只有隊伍＋group 0（0x1088D 只呼叫 0x10B4E(0)）；事件 31 在 map 8 控制列是休眠列，
// 由事件 30 的 control_turn 啟用後才在 selector 0 分派，登場的 group 讀 state16（事件 30 寫 2，
// 所以第一次是 group 2），接著 state16 加一。
func TestChapter9Event31SpawnsGroupFromStateWhenControlRowIsLive(t *testing.T) {
	st, err := Load("../../assets/maps/map8/map8_units.json")
	if err != nil {
		t.Fatal(err)
	}
	bindNativeFutureItemRowsForTest(t, st)
	sc, err := LoadScenario("../../assets/scenarios/ch09.json")
	if err != nil {
		t.Fatal(err)
	}
	if !sc.RuntimeAppendGroups || !reflect.DeepEqual(sc.InitialGroups, []int{0}) {
		t.Fatalf("chapter9 constructor policy runtime=%v initial=%v", sc.RuntimeAppendGroups, sc.InitialGroups)
	}
	sc.Setup(st)
	if !st.HasNativeTurnEventControlState || st.NativeTurnEventControls[0] != (NativeTurnEventControl{Turn: 0xff, EventID: 31}) {
		t.Fatalf("map8 control rows=%v has=%v", st.NativeTurnEventControls[:2], st.HasNativeTurnEventControlState)
	}
	if got := sc.NativeTurnActionEventsAt(st, 0); len(got) != 0 {
		t.Fatalf("休眠列不該分派：%v", got)
	}
	opening := len(st.Units)
	st.NativeEventState[0x10] = 2
	st.NativeTurnEventControls[0].Turn = byte(st.NativeRoundCounter)
	events := sc.NativeTurnActionEventsAt(st, 0)
	if len(events) != 1 || events[0].EventID != 31 {
		t.Fatalf("啟用後應分派事件 31：%v", events)
	}
	actions := events[0].Actions
	if actions[0].Type != "spawn_group" || actions[1].Type != "native_death_op" {
		t.Fatalf("事件 31 動作順序=%v", actions)
	}
	if _, _, err := sc.ExecuteActionChecked(st, actions[0]); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) == opening || st.Units[opening].Group != 2 {
		t.Fatalf("state16=2 應登場 group 2：units %d→%d", opening, len(st.Units))
	}
}

func TestNativeResultCode1ChecksListedRecordsByte5Bit0(t *testing.T) {
	// 0x20707：0x3453E(0x32)／0x3453E(0x33) 任一非 0 就寫 [0x53ECC]=1。
	sc := &Scenario{NativeResultHandler: "0x20707", NativeResultCode1Records: []int{2, 3, 9}}
	st := &State{Units: []*Unit{{}, {}, {HasNativeRecordByte5: true}, {HasNativeRecordByte5: true, NativeRecordByte5: 0x80}}}
	if sc.NativeResultCode1(st) {
		t.Fatal("bit0 都沒成立卻判成結果碼 1")
	}
	st.Units[3].NativeRecordByte5 = 0x81
	if !sc.NativeResultCode1(st) {
		t.Fatal("記錄 3 的 +5 bit0 成立沒有判成結果碼 1")
	}
	if (&Scenario{}).NativeResultCode1(st) {
		t.Fatal("沒有列記錄的章節不該覆寫結果")
	}
}

func TestChapter12ProtectsNativeRecord14WhilePartySurvives(t *testing.T) {
	st, err := Load("../../assets/maps/map11/map11_units.json")
	if err != nil {
		t.Fatal(err)
	}
	sc, err := LoadScenario("../../assets/scenarios/ch12.json")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := sc.SetupChecked(st); err != nil {
		t.Fatal(err)
	}
	if len(st.Units) <= 14 || st.Units[14].Fig != 17 || st.Units[14].Camp != Ally {
		t.Fatalf("chapter12 protected record has wrong construction order: %v", st.Units)
	}
	protected := st.Units[14]
	protected.NativeRecordByte5 = 0x80
	if sc.NativeResultCode1(st) {
		t.Fatal("acted bit7 caused defeat while the protected ally remains active")
	}
	protected.NativeRecordByte5 = 0x81
	protected.HP = 0
	if !st.Units[0].Alive() || !sc.NativeResultCode1(st) {
		t.Fatal("protected record bit0 did not cause defeat while the party survives")
	}
}

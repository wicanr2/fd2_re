package main

import (
	"fmt"
	"image"
	"math/rand"
	"os"
	"path/filepath"
	"slices"
	"testing"
	"time"

	"github.com/hajimehoshi/ebiten/v2"
	"github.com/wicanr2/fd2_re/remake/internal/battle"
	"github.com/wicanr2/fd2_re/remake/internal/fdother"
)

func TestModernThemeOwnsBattleActionIconPresentation(t *testing.T) {
	var faithful Game
	if faithful.usesModernBattleActionIcons() {
		t.Fatal("faithful theme unexpectedly selected modern action icons")
	}

	modern := Game{modernStoryPortraits: &modernStoryPortraitSet{
		battleActionIcons: make([]image.Image, 4),
	}}
	if !modern.usesModernBattleActionIcons() {
		t.Fatal("complete modern action icon set did not own presentation")
	}

	incomplete := Game{modernStoryPortraits: &modernStoryPortraitSet{
		battleActionIcons: make([]image.Image, 3),
	}}
	if incomplete.usesModernBattleActionIcons() {
		t.Fatal("incomplete modern action icon set bypassed native overlay")
	}
}

func TestNativeActionOffsetXYMatchesFinalOpenFrame(t *testing.T) {
	offsets, err := fdother.ActionOverlayFrameOffsets(3, false)
	if err != nil {
		t.Fatal(err)
	}
	// 0x1741C 的展開迴圈：四個位移在 0x1746C..0x17483 初始化為 0x390，計數器
	// 在 0x1757C 與 4 比較，**先加一次差值再呈現**（0x17587..0x17598 的
	// -0x8E8／-6／+6／+0x8E8，接著 0x175A0 呼叫 0x17643 並在 0x174F9 迴圈
	// 貼四格），所以四張呈現幀分別是一到四倍差值。最後一張是四倍。
	want := [4][2]int{{0, -18}, {-24, 2}, {24, 2}, {0, 22}}
	for direction, offset := range offsets {
		x, y := nativeActionOffsetXY(offset)
		if got := [2]int{x, y}; got != want[direction] {
			t.Fatalf("direction %d offset=%#x gives %v, want %v", direction, offset, got, want[direction])
		}
	}
}

func TestNativeSystemOverlayUses16F55CellState(t *testing.T) {
	g := &Game{nativeSystemCursorOverlay: true}
	state := g.nativeActionOverlayState()
	want := [4]int{21, 15, 18, 12}
	for direction := range want {
		got, err := state.CellIndex(direction)
		if err != nil || got != want[direction] {
			t.Fatalf("direction %d: index=%d err=%v, want %d", direction, got, err, want[direction])
		}
	}
}

func TestSharedBattleEmptyCursorOpensNativeSystemOverlay(t *testing.T) {
	g := &Game{
		m:                 &MapData{W: 20, H: 20, TileW: 24, TileH: 24},
		st:                &battle.State{W: 20, H: 20},
		curX:              9,
		curY:              7,
		nativeActionCells: nativeSystemOverlayTestCells(),
	}
	g.confirm()
	if !g.ring || !g.nativeSystemCursorOverlay || g.ringSel != 0 ||
		g.actionOverlayPhase != actionOverlayOpening || g.sel != nil {
		t.Fatalf("shared 0x117E7 empty-cursor overlay = %+v", g)
	}
}

func TestSharedBattleEmptyCursorRejectsIncompleteNativeOverlay(t *testing.T) {
	cells := nativeSystemOverlayTestCells()
	cells[18] = nil
	g := &Game{
		m:                 &MapData{W: 20, H: 20, TileW: 24, TileH: 24},
		st:                &battle.State{W: 20, H: 20},
		curX:              9,
		curY:              7,
		nativeActionCells: cells,
	}
	g.confirm()
	if g.ring || g.nativeSystemCursorOverlay || g.sel != nil {
		t.Fatalf("incomplete FDOTHER #2 opened invisible system overlay: %+v", g)
	}
}

func TestLoadNativeActionCellsKeepsFullReferenceBank(t *testing.T) {
	pack := filepath.Clean("../../generated-assets/fd2-original-b97caf22")
	if _, err := os.Stat(filepath.Join(pack, "ui", "action_cells", "cell_077.png")); err != nil {
		t.Skipf("player-generated separated asset pack is absent: %v", err)
	}
	t.Setenv("FD2_ASSET_PACK", pack)
	t.Setenv("FD2_ORIGINAL_FDOTHER", filepath.Join(t.TempDir(), "must-not-be-read.dat"))
	palette := loadNativeUIPalette()
	cells := loadNativeActionCells(palette)
	if len(cells) != nativeActionOverlayCellCount {
		t.Fatalf("cell bank length=%d, want %d", len(cells), nativeActionOverlayCellCount)
	}
	for _, index := range []int{12, 15, 18, 21} {
		if cells[index] == nil {
			t.Fatalf("current-runtime cell %d was not loaded", index)
		}
	}
}

func TestNativeMapFrameAdmissionKeepsActionOverlayOnCompleteFrame(t *testing.T) {
	if !(&Game{ring: true}).nativeMapFrameAdmission(false, true) {
		t.Fatal("action overlay was excluded from the complete native map frame")
	}
	if !(&Game{nativeCommandOpen: true}).nativeMapFrameAdmission(false, true) {
		t.Fatal("native command grid was excluded from the complete native map frame")
	}
	if !(&Game{sel: &battle.Unit{}, nativeItemTargeting: true}).nativeMapFrameAdmission(false, true) {
		t.Fatal("item target modal was excluded from the complete native map frame")
	}
	if !(&Game{sel: &battle.Unit{}, nativeItemRelocating: true}).nativeMapFrameAdmission(false, true) {
		t.Fatal("item relocation modal was excluded from the complete native map frame")
	}
	if (&Game{sel: &battle.Unit{}}).nativeMapFrameAdmission(false, true) {
		t.Fatal("ordinary selected-unit movement was admitted without a complete modal state")
	}
	for _, state := range []*Game{
		{ring: true, spellOpen: true},
		{nativeCommandOpen: true, itemOpen: true},
		{nativeCommand0Targeting: true, castSp: &battle.Spell{}},
	} {
		if state.nativeMapFrameAdmission(false, true) {
			t.Fatalf("incompatible modal state was admitted: %+v", state)
		}
	}
	if (&Game{ring: true}).nativeMapFrameAdmission(true, true) {
		t.Fatal("legacy viewport was admitted")
	}
}

func TestNativeActionOverlayAnchorUsesPresentationScale(t *testing.T) {
	unit := &battle.Unit{X: 8, Y: 16}
	base := &Game{
		m:               &MapData{TileW: 24, TileH: 24},
		camX:            24,
		camY:            312,
		nativeMapAssets: &nativeMapAssets{},
		st: &battle.State{HasNativeMapViewState: true, NativeMapViewState: battle.NativeMapViewState{
			CursorX: 8, CursorY: 16,
		}},
		ring: true,
	}
	x, y, scale := base.actionOverlayAnchor(unit)
	if scale != 2 || x != 336 || y != 144 {
		t.Fatalf("native anchor=(%.0f,%.0f) scale=%.0f, want (336,144) scale=2", x, y, scale)
	}
	base.nativeMapAssets = nil
	x, y, scale = base.actionOverlayAnchor(unit)
	if scale != 1 || x != 168 || y != 72 {
		t.Fatalf("normalized anchor=(%.0f,%.0f) scale=%.0f, want (168,72) scale=1", x, y, scale)
	}
}

func TestSystemActionOverlayFallbackAnchorsToActiveCursor(t *testing.T) {
	g := &Game{
		m:                         &MapData{TileW: 24, TileH: 24},
		curX:                      9,
		curY:                      7,
		camX:                      48,
		camY:                      72,
		nativeSystemCursorOverlay: true,
	}
	x, y, scale := g.actionOverlayAnchor(nil)
	if scale != 1 || x != 168 || y != 96 {
		t.Fatalf("system cursor fallback anchor=(%.0f,%.0f) scale=%.0f, want (168,96) scale=1", x, y, scale)
	}
}

func TestActionOverlayAnchorIsChapterIndependent(t *testing.T) {
	for _, tc := range []struct {
		name             string
		cursorX, cursorY int
		cameraX, cameraY int
		wantX, wantY     float64
	}{
		{name: "early-map0", cursorX: 8, cursorY: 17, cameraX: 1, cameraY: 13, wantX: 336, wantY: 192},
		{name: "middle-map25", cursorX: 14, cursorY: 54, cameraX: 9, cameraY: 49, wantX: 240, wantY: 240},
		{name: "late-map28", cursorX: 21, cursorY: 20, cameraX: 16, cameraY: 16, wantX: 240, wantY: 192},
	} {
		t.Run(tc.name, func(t *testing.T) {
			g := &Game{
				m:               &MapData{W: 80, H: 80, TileW: 24, TileH: 24},
				camX:            float64(tc.cameraX * 24),
				camY:            float64(tc.cameraY * 24),
				nativeMapAssets: &nativeMapAssets{},
				st: &battle.State{W: 80, H: 80, HasNativeMapViewState: true, NativeMapViewState: battle.NativeMapViewState{
					CameraX: tc.cameraX, CameraY: tc.cameraY, CursorX: tc.cursorX, CursorY: tc.cursorY,
					VisibleCursorX: tc.cursorX - tc.cameraX, VisibleCursorY: tc.cursorY - tc.cameraY,
				}},
				ring: true, nativeSystemCursorOverlay: true,
			}
			x, y, scale := g.actionOverlayAnchor(nil)
			if scale != 2 || x != tc.wantX || y != tc.wantY {
				t.Fatalf("anchor=(%.0f,%.0f) scale=%.0f, want (%.0f,%.0f) scale=2", x, y, scale, tc.wantX, tc.wantY)
			}
		})
	}
}

func TestActionOverlayLifecyclePresentsAllOpeningAndClosingFrames(t *testing.T) {
	g := &Game{}
	g.beginActionOverlayOpen(2)
	if !g.ring || g.ringSel != 2 || !g.actionOverlayBlocksInput() {
		t.Fatalf("opening state = ring:%v sel:%d phase:%q", g.ring, g.ringSel, g.actionOverlayPhase)
	}
	for want := 0; want < 4; want++ {
		frame, closing := g.actionOverlayRenderState()
		if frame != want || closing {
			t.Fatalf("opening present %d = frame%d closing=%v", want, frame, closing)
		}
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	if !g.ring || g.actionOverlayPhase != actionOverlayOpen || g.actionOverlayBlocksInput() {
		t.Fatalf("settled open state = ring:%v phase:%q", g.ring, g.actionOverlayPhase)
	}

	completed := false
	g.beginActionOverlayClose(func() { completed = true })
	for want := 0; want < 4; want++ {
		frame, closing := g.actionOverlayRenderState()
		if frame != want || !closing || completed {
			t.Fatalf("closing present %d = frame%d closing=%v completed=%v", want, frame, closing, completed)
		}
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	if g.ring || g.actionOverlayPhase != "" || !completed {
		t.Fatalf("completed close state = ring:%v phase:%q completed=%v", g.ring, g.actionOverlayPhase, completed)
	}
}

func TestActionOverlayCloseDefersChildMenuUntilFourthPresent(t *testing.T) {
	g := &Game{}
	g.beginActionOverlayOpen(1)
	for g.actionOverlayBlocksInput() {
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	g.beginActionOverlayClose(func() { g.nativeCommandOpen = true })
	for present := 0; present < 4; present++ {
		if g.nativeCommandOpen {
			t.Fatalf("child menu opened beneath close frame %d", present)
		}
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	if !g.nativeCommandOpen || g.ring {
		t.Fatalf("close did not hand off to child menu: command=%v ring=%v", g.nativeCommandOpen, g.ring)
	}
}

func TestSystemOptionsOverlayUsesExactCellsAndReturnsAfterFourClosePresents(t *testing.T) {
	g := &Game{
		nativeSystemCursorOverlay: true,
		nativeSystemOptionsOpen:   true,
		nativeActionCells:         make([]*ebiten.Image, 76),
	}
	for _, index := range []int{54, 57, 60, 63, 66, 69, 72, 75} {
		g.nativeActionCells[index] = ebiten.NewImage(1, 1)
	}
	if !g.nativeSystemOptionsReady() {
		t.Fatal("complete 0x1728c cell bank was rejected")
	}
	g.beginActionOverlayOpen(0)
	for g.actionOverlayBlocksInput() {
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	if !g.toggleNativeSystemOption(0) {
		t.Fatal("music option toggle failed")
	}
	state := g.nativeActionOverlayState()
	if cell, err := state.CellIndex(0); err != nil || cell != 57 {
		t.Fatalf("toggled music cell=%d err=%v, want 57", cell, err)
	}
	g.beginActionOverlayClose(func() {
		g.nativeSystemOptionsOpen = false
		g.nativeSystemCursorOverlay = false
	})
	for present := 0; present < 4; present++ {
		if !g.nativeSystemOptionsOpen {
			t.Fatalf("system options closed before present %d", present)
		}
		g.markActionOverlayDrawn()
		g.stepActionOverlayLifecycle()
	}
	if g.ring || g.nativeSystemOptionsOpen || g.nativeSystemCursorOverlay {
		t.Fatalf("system options did not return to field: ring=%v options=%v system=%v", g.ring, g.nativeSystemOptionsOpen, g.nativeSystemCursorOverlay)
	}
}

func TestDisabledFullPresentationFailsClosedBeforeAnyCommandTransaction(t *testing.T) {
	options := fdother.DefaultNativeSystemOptions()
	options.Raw53AF9 = 1
	g := &Game{nativeSystemOptions: &options}
	want := "native abbreviated presentation owner unavailable"
	if err := g.startNativeCommand0Presentation(nil, nil, nil); err == nil || err.Error() != want {
		t.Fatalf("command0 gate err=%v, want %q", err, want)
	}
	if err := g.startNativeCommand24Presentation(nil, nil, nil); err == nil || err.Error() != want {
		t.Fatalf("command24 gate err=%v, want %q", err, want)
	}
	if err := g.startNativeCommandHealPresentation(17, nil, nil, nil); err == nil || err.Error() != want {
		t.Fatalf("heal gate err=%v, want %q", err, want)
	}
	if err := g.startNativeCommandPalettePresentation(17, nil, nil, nil); err == nil || err.Error() != want {
		t.Fatalf("palette gate err=%v, want %q", err, want)
	}
}

func TestActionOverlayLifecycleCannotSkipAnUndrawnFrame(t *testing.T) {
	g := &Game{}
	g.beginActionOverlayOpen(1)
	g.stepActionOverlayLifecycle()
	g.stepActionOverlayLifecycle()
	if frame, closing := g.actionOverlayRenderState(); frame != 0 || closing {
		t.Fatalf("undrawn opening frame advanced to frame%d closing=%v", frame, closing)
	}
	g.markActionOverlayDrawn()
	g.stepActionOverlayLifecycle()
	if frame, _ := g.actionOverlayRenderState(); frame != 1 {
		t.Fatalf("drawn opening frame did not advance: frame%d", frame)
	}
}

func TestActionOverlayAvailabilityUsesCurrentRemakeGates(t *testing.T) {
	g := &Game{st: &battle.State{}, sel: &battle.Unit{Spells: []int{1}, Inventory: []int{2}}}
	if got := g.actionOverlayAvailability(); got != [4]int{1, 0, 0, 0} {
		t.Fatalf("availability=%v", got)
	}
	g.sel.Sealed = true
	g.sel.Inventory = nil
	if got := g.actionOverlayAvailability(); got != [4]int{1, 1, 1, 0} {
		t.Fatalf("availability=%v", got)
	}
}

func TestActionOverlayAvailabilityRequiresRecoveredNativeInventoryGates(t *testing.T) {
	selected := battle.Unit{OnField: true, HP: 10, AtkMin: 1, AtkMax: 1, Inventory: []int{3}, Equipped: []bool{false}}
	enemy := &battle.Unit{OnField: true, HP: 10, Camp: battle.Enemy, X: 1, Y: 0}
	g := &Game{st: &battle.State{Units: []*battle.Unit{enemy}}, sel: &selected}
	if got := g.actionOverlayAvailability(); got != [4]int{1, 1, 0, 0} {
		t.Fatalf("without equipped weapon/raw command availability=%v", got)
	}
	selected.Equipped[0] = true
	selected.NativeCommandMask[0] = 0x01
	if got := g.actionOverlayAvailability(); got != [4]int{0, 0, 0, 0} {
		t.Fatalf("with equipped weapon/raw command availability=%v", got)
	}
}

func TestActionOverlayNativeCommandGateUsesRawOffset27NotLegacySeal(t *testing.T) {
	selected := battle.Unit{
		OnField: true, HP: 10, AtkMin: 1, AtkMax: 1,
		Inventory: []int{3}, Equipped: []bool{true},
		NativeCommandMask: [5]byte{1},
	}
	enemy := &battle.Unit{OnField: true, HP: 10, Camp: battle.Enemy, X: 1, Y: 0}
	g := &Game{st: &battle.State{Units: []*battle.Unit{enemy}}, sel: &selected}
	selected.Sealed = true // normalized legacy state is not the native +0x27 gate.
	if got := g.actionOverlayAvailability(); got != [4]int{0, 0, 0, 0} {
		t.Fatalf("legacy seal must not disable raw command: availability=%v", got)
	}
	selected.NativeTransient[5] = 1 // exact raw unit+0x27.
	if got := g.actionOverlayAvailability(); got != [4]int{0, 1, 0, 0} {
		t.Fatalf("raw +0x27 must disable command: availability=%v", got)
	}
}

// 0x18a5f..0x18a72：走過路之後只有 raw +7 為 0x12／0x13／0x22 的單位還能選指令；
// 原地開環沒有這一條。
func TestActionOverlayCommandDisabledAfterMoveExceptThreeFigs(t *testing.T) {
	selected := battle.Unit{
		OnField: true, HP: 10, AtkMin: 1, AtkMax: 1, X: 2, Y: 2,
		Inventory: []int{3}, Equipped: []bool{true},
		NativeCommandMask: [5]byte{1}, BattleFig: 9,
	}
	enemy := &battle.Unit{OnField: true, HP: 10, Camp: battle.Enemy, X: 3, Y: 2}
	g := &Game{st: &battle.State{Units: []*battle.Unit{enemy}}, sel: &selected,
		moved: true, selOrigX: 2, selOrigY: 2}
	if got := g.actionOverlayAvailability(); got != [4]int{0, 0, 0, 0} {
		t.Fatalf("原地開環 availability=%v", got)
	}
	g.selOrigX, g.selOrigY = 2, 5
	if got := g.actionOverlayAvailability(); got != [4]int{0, 1, 0, 0} {
		t.Fatalf("走過路 availability=%v", got)
	}
	for _, fig := range []int{0x12, 0x13, 0x22} {
		selected.BattleFig = fig
		if got := g.actionOverlayAvailability(); got != [4]int{0, 0, 0, 0} {
			t.Fatalf("fig %#x 走過路 availability=%v", fig, got)
		}
	}
}

func TestNativeActionSelectableRejectsDisabledWordAndInvalidDirection(t *testing.T) {
	availability := [4]int{0, 1, 0, 0}
	for _, direction := range []int{-1, 1, 4} {
		if nativeActionSelectable(availability, direction) {
			t.Fatalf("direction %d must not be selectable", direction)
		}
	}
	if !nativeActionSelectable(availability, 0) || !nativeActionSelectable(availability, 3) {
		t.Fatal("zero disabled-word must be selectable")
	}
}

func TestNativeCommandTargetWhitelistKeepsUnresolvedIDsFailClosed(t *testing.T) {
	g := &Game{}
	// 10、23、30 已由 38eff878 補上玩家入口與演出，白名單隨之放行；9 不走這份目標白名單。
	for id := 0; id <= 35; id++ {
		if id == 9 {
			continue
		}
		if !g.nativeCommandTargetSupported(id) {
			t.Fatalf("verified target/effect id %d was rejected", id)
		}
	}
	for _, id := range []int{-1, 9, 36} {
		if g.nativeCommandTargetSupported(id) {
			t.Fatalf("unresolved target/effect id %d was enabled", id)
		}
	}
}

func TestNativeCommand34ConfirmFailsClosedWithoutIndexedPresentation(t *testing.T) {
	actor := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 0, Y: 0, HP: 100, MaxHP: 100, MP: 30,
		AP: 100, DP: 80, HIT: 60, EV: 50, Lv: 20,
		BattleFig: 4, HasBattleFig: true, NativeRecordClass: 19, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	target := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 1, Y: 0, HP: 90, MaxHP: 90,
		AP: 70, DP: 60, HIT: 50, EV: 40, Lv: 12,
		BattleFig: 5, HasBattleFig: true, NativeRecordClass: 2, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[34] = battle.NativeCommandRecord{ID: 34, SelectionMode: 5, EffectMode: 3, MPCost: 28, TargetCode: 1}
	state := &battle.State{
		W: 2, H: 1, Units: []*battle.Unit{actor, target}, NativeCommandBook: book,
		NativeCompositionEventBytes: make([]byte, 2), NativeTileBlitModes: make([]byte, 2),
		NativeMapRangeMode: 2, HasNativeMapRangeModeState: true,
	}
	g := &Game{
		m: &MapData{W: 2, H: 1}, st: state, sel: actor, curX: 1, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 34, nativeRNGState: 1,
	}
	g.confirm()
	if actor.Acted || actor.MP != 30 || actor.NativeTransient != [6]byte{} || target.NativeTransient != [6]byte{} || g.nativeCmd34Presentation != nil || g.msg == "" {
		t.Fatalf("command34 missing indexed assets did not fail closed actor=%#v target=%#v msg=%q", actor, target, g.msg)
	}
}

func TestNativeCommand33ConfirmFailsClosedWithoutIndexedPresentation(t *testing.T) {
	actor := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 0, Y: 0, HP: 40, MaxHP: 100, MP: 60, Lv: 20,
		BattleFig: 4, HasBattleFig: true, NativeRecordClass: 19, HasNativeRecordClass: true,
		NativeTransient:      [6]byte{1, 2, 3, 4, 5, 6},
		HasNativeRecordByte5: true,
	}
	target := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 1, Y: 0, HP: 10, MaxHP: 90, Lv: 12,
		BattleFig: 5, HasBattleFig: true, NativeRecordClass: 2, HasNativeRecordClass: true,
		NativeTransient:      [6]byte{7, 8, 9, 10, 11, 12},
		HasNativeRecordByte5: true,
	}
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[33] = battle.NativeCommandRecord{ID: 33, SelectionMode: 5, EffectMode: 3, MPCost: 52, TargetCode: 1}
	state := &battle.State{
		W: 2, H: 1, Units: []*battle.Unit{actor, target}, NativeCommandBook: book,
		NativeCompositionEventBytes: make([]byte, 2), NativeTileBlitModes: make([]byte, 2),
		NativeMapRangeMode: 2, HasNativeMapRangeModeState: true,
	}
	g := &Game{
		m: &MapData{W: 2, H: 1}, st: state, sel: actor, curX: 1, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 33, nativeRNGState: 1,
	}
	g.confirm()
	if actor.Acted || actor.MP != 60 || actor.HP != 40 || target.HP != 10 ||
		actor.NativeTransient != [6]byte{1, 2, 3, 4, 5, 6} ||
		target.NativeTransient != [6]byte{7, 8, 9, 10, 11, 12} {
		t.Fatalf("command33 missing indexed input mutated state actor=%#v target=%#v msg=%q", actor, target, g.msg)
	}
}

func TestNativeCommand35ConfirmFailsClosedWithoutIndexedPresentation(t *testing.T) {
	actor := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 0, Y: 0, HP: 100, MaxHP: 100, MP: 40, Lv: 20,
		BattleFig: 4, HasBattleFig: true, NativeRecordClass: 19, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	target := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 1, Y: 0, HP: 90, MaxHP: 90, Lv: 12,
		BattleFig: 5, HasBattleFig: true, NativeRecordClass: 2, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[35] = battle.NativeCommandRecord{ID: 35, SelectionMode: 5, EffectMode: 3, MPCost: 36, TargetCode: 1}
	state := &battle.State{
		W: 2, H: 1, Units: []*battle.Unit{actor, target}, NativeCommandBook: book,
		NativeCompositionEventBytes: make([]byte, 2), NativeTileBlitModes: make([]byte, 2),
		NativeMapRangeMode: 2, HasNativeMapRangeModeState: true,
	}
	g := &Game{
		m: &MapData{W: 2, H: 1}, st: state, sel: actor, curX: 1, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 35, nativeRNGState: 1,
	}
	g.confirm()
	if actor.Acted || actor.MP != 40 || actor.HP != 100 || target.HP != 90 || actor.NativeTransient != [6]byte{} || target.NativeTransient != [6]byte{} || g.nativeCmd35Presentation != nil || g.msg == "" {
		t.Fatalf("command35 missing indexed assets did not fail closed actor=%#v target=%#v msg=%q", actor, target, g.msg)
	}
}

func TestNativeCommand32ConfirmFailsClosedWithoutIndexedPresentation(t *testing.T) {
	actor := &battle.Unit{
		Camp: battle.Own, OnField: true, X: 0, Y: 0, HP: 100, MaxHP: 100, MP: 80, Lv: 20,
		ClassID: 5, BattleFig: 4, HasBattleFig: true, NativeRecordClass: 19, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	target := &battle.Unit{
		Camp: battle.Enemy, OnField: true, X: 1, Y: 0, HP: 100, MaxHP: 100, Lv: 12,
		ClassID: 5, BattleFig: 5, HasBattleFig: true, NativeRecordClass: 2, HasNativeRecordClass: true,
		HasNativeRecordByte5: true,
	}
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[32] = battle.NativeCommandRecord{ID: 32, Damage: 50, Hit: 100, SelectionMode: 1, EffectMode: 0, MPCost: 76, TargetCode: 0}
	state := &battle.State{
		W: 2, H: 1, Units: []*battle.Unit{actor, target}, NativeCommandBook: book,
		NativeCommandResistances: map[int]int{5: 10}, NativeCompositionEventBytes: make([]byte, 2),
		NativeTileBlitModes: make([]byte, 2), NativeMapRangeMode: 2, HasNativeMapRangeModeState: true,
	}
	g := &Game{
		m: &MapData{W: 2, H: 1}, st: state, sel: actor, curX: 1, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 32, nativeRNGState: 7,
	}
	g.confirm()
	if actor.Acted || actor.MP != 80 || target.HP != 100 || g.nativeRNGState != 7 || g.nativeCmd32Presentation != nil {
		t.Fatalf("command32 missing presentation mutated actor=%#v target=%#v msg=%q", actor, target, g.msg)
	}
}

func TestNativeCommandTargetProjectionUsesSelectedRawCommandRecord(t *testing.T) {
	book := make([]battle.NativeCommandRecord, 36)
	book[0] = battle.NativeCommandRecord{ID: 0, SelectionMode: 1, TargetCode: 0}
	// An invalid selected record must fail; hard-coding record 0 would
	// incorrectly return a target list here.
	book[13] = battle.NativeCommandRecord{ID: 13, SelectionMode: -1, TargetCode: 0}
	actor := &battle.Unit{Camp: battle.Own, OnField: true, HP: 10, X: 0, Y: 0}
	target := &battle.Unit{Camp: battle.Enemy, OnField: true, HP: 10, X: 1, Y: 0}
	g := &Game{
		st:  &battle.State{W: 2, H: 1, Units: []*battle.Unit{actor, target}, NativeCommandBook: book, NativeCompositionEventBytes: make([]byte, 2)},
		sel: actor, nativeCommandTargetID: 13,
	}
	if _, err := g.nativeCommandTargetUnits(); err == nil {
		t.Fatal("selected raw command record was not used")
	}
}

func TestNativeCommandTargetFieldMaterializeAndReset(t *testing.T) {
	actor := &battle.Unit{X: 0, Y: 0}
	g := &Game{
		st: &battle.State{
			W: 3, H: 1,
			NativeCompositionEventBytes: make([]byte, 3),
			NativeTileBlitModes:         []byte{0xff, 0xff, 0xff},
		},
		sel: actor,
	}
	record := battle.NativeCommandRecord{SelectionMode: 1}
	if err := g.materializeNativeCommandTargetField(record); err != nil {
		t.Fatal(err)
	}
	if got, want := g.st.NativeTileBlitModes, []byte{1, 0, 0xff}; !slices.Equal(got, want) {
		t.Fatalf("target field=%#v want %#v", got, want)
	}
	if !g.st.HasNativeMapRangeModeState || g.st.NativeMapRangeMode != 2 {
		t.Fatalf("target selector=%d/%v", g.st.NativeMapRangeMode, g.st.HasNativeMapRangeModeState)
	}
	if !g.resetNativeTargetField() ||
		!slices.Equal(g.st.NativeTileBlitModes, []byte{0xff, 0xff, 0xff}) {
		t.Fatalf("target field reset=%#v", g.st.NativeTileBlitModes)
	}
}

func TestPlayerNativeCommand0RunsIndexedPresentationThroughCursorConfirm(t *testing.T) {
	assets, field, state := completeNativeMapFrameFixture(t)
	base := filepath.Clean("../../../org_game/炎龍騎士團/FLAME2")
	pack := filepath.Clean("../../generated-assets/fd2-original-b97caf22")
	if !fileExists(filepath.Join(pack, "surfaces", "BG_000", "resource.json")) {
		t.Skip("separated command0 asset pack unavailable")
	}
	t.Setenv("FD2_ASSET_PACK", pack)
	for _, name := range []string{"FDOTHER.DAT", "FDTXT.DAT"} {
		if !fileExists(filepath.Join(base, name)) {
			t.Skip("player-provided command0 archives unavailable")
		}
	}
	t.Setenv("FD2_ORIGINAL_FIGANI", filepath.Join(t.TempDir(), "missing-FIGANI.DAT"))
	t.Setenv("FD2_ORIGINAL_FDOTHER", filepath.Join(base, "FDOTHER.DAT"))
	t.Setenv("FD2_ORIGINAL_BG", filepath.Join(t.TempDir(), "missing-BG.DAT"))
	t.Setenv("FD2_ORIGINAL_FDTXT", filepath.Join(base, "FDTXT.DAT"))
	t.Setenv("FD2_ORIGINAL_TAI", filepath.Join(t.TempDir(), "missing-TAI.DAT"))
	t.Setenv("FD2_MUTE", "1")
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[0] = battle.NativeCommandRecord{
		ID: 0, Damage: 50, Hit: 100, SelectionMode: 5, EffectMode: 0,
		MPCost: 2, TargetCode: 0,
	}
	actor := state.Units[0]
	actor.Camp, actor.OnField, actor.HP, actor.MaxHP, actor.MP = battle.Own, true, 28, 28, 8
	actor.MaxMP, actor.NativeRecordByte8, actor.HasNativeRecordByte8 = 8, 0, true
	actor.InventorySlots, actor.NativeInventoryFlags = make([]int, 8), make([]int, 8)
	target := &battle.Unit{
		Camp: battle.Enemy, OnField: true, X: 1, Y: 0,
		HP: 100, MaxHP: 100, ClassID: 5,
		NativeRecordByte5: 0, HasNativeRecordByte5: true,
		NativeRecordByte6: 1, HasNativeRecordByte6: true,
		BattleFig: 0, HasBattleFig: true,
		NativeRecordByte8: 1, HasNativeRecordByte8: true,
		NativeRecordRace: 1, HasNativeRecordRace: true,
		NativeRecordClass: 1, HasNativeRecordClass: true,
		InventorySlots: make([]int, 8), NativeInventoryFlags: make([]int, 8),
	}
	state.Units = append(state.Units, target)
	state.NativeCommandBook = book
	state.NativeCompositionEventBytes = make([]byte, state.W*state.H)
	state.NativeTileBlitModes[target.Y*state.W+target.X] = 0
	state.MaterializeNativeMapRangeMode(3)
	scene, err := battle.LoadNativeCommandSceneTable("../../assets/data/native_command_scene.json")
	if err != nil {
		t.Fatal(err)
	}
	flash, err := battle.LoadNativeCommandPaletteFlashTable("../../assets/data/native_command_palette_flash.json")
	if err != nil {
		t.Fatal(err)
	}
	for len(assets.LUTs) <= 14 {
		lut := make([]byte, 256)
		for i := range lut {
			lut[i] = byte(i)
		}
		assets.LUTs = append(assets.LUTs, lut)
	}
	g := &Game{
		m: field, st: state, sel: actor, curX: target.X, curY: target.Y,
		nativeCommand0Targeting: true, nativeCommandTargetID: 0,
		nativeRNGState: 1, nativeMapAssets: assets, nativeUIPalette: loadNativeUIPalette(),
		nativeCommandScene: scene, nativeCommandPaletteFlash: flash,
	}
	attachOfficialLocale(t, g)

	// 缺少原版 class resistance table 時，正式 confirm 必須保留 modal，
	// 並在 MP、HP、acted 或 target field 之前失敗即關閉。
	g.confirm()
	if actor.MP != 8 || actor.Acted || target.HP != 100 ||
		!g.nativeCommand0Targeting || g.sel != actor ||
		state.NativeTileBlitModes[target.Y*state.W+target.X] != 0 {
		t.Fatalf("command0 missing resistance crossed transaction boundary: actor=%#v target=%#v targeting=%v sel=%#v",
			actor, target, g.nativeCommand0Targeting, g.sel)
	}
	state.NativeCommandResistances = map[int]int{1: 10}
	target.HasBattleFig = false
	g.confirm()
	if g.nativeCmd0Presentation != nil || actor.MP != 8 || actor.Acted || target.HP != 100 || !g.nativeCommand0Targeting {
		t.Fatal("command0 missing FIGANI provenance crossed presentation boundary")
	}
	target.HasBattleFig = true
	g.confirm()
	if g.nativeCmd0Presentation == nil || actor.MP != 8 || actor.Acted || target.HP != 100 {
		t.Fatalf("command0 start crossed transaction boundary actor=%#v target=%#v msg=%q", actor, target, g.msg)
	}
	g.stepNativeCommand0Presentation()
	if actor.MP != 8 || target.HP != 100 || actor.Acted {
		t.Fatal("command0 advanced without Draw acknowledgement")
	}
	screen := ebiten.NewImage(640, 400)
	hpChanges, mpChanges := 0, 0
	for steps := 0; g.nativeCmd0Presentation != nil && steps < 512; steps++ {
		job := g.nativeCmd0Presentation
		phase, frame := job.phase, job.frame
		beforeMP, beforeHP := actor.MP, target.HP
		if !g.drawNativeCommand0Presentation(screen) {
			t.Fatalf("command0 draw failed at step %d", steps)
		}
		g.stepNativeCommand0Presentation()
		if actor.MP != beforeMP {
			mpChanges++
			if phase != nativeCommand0Actor || !job.actorSpecs[frame].PublishMP {
				t.Fatalf("MP changed outside actor marker phase=%d frame=%d", phase, frame)
			}
		}
		if target.HP != beforeHP {
			hpChanges++
			if phase != nativeCommand0Target || !job.targetImpact[frame] {
				t.Fatalf("HP changed outside target marker phase=%d frame=%d", phase, frame)
			}
		}
	}
	if g.nativeCmd0Presentation != nil || actor.MP != 6 || !actor.Acted || target.HP >= 100 {
		t.Fatalf("command0 presentation result actor=%#v target=%#v job=%v msg=%q", actor, target, g.nativeCmd0Presentation != nil, g.msg)
	}
	if mpChanges != 1 || hpChanges != 7 {
		t.Fatalf("command0 publication counts MP=%d HP=%d", mpChanges, hpChanges)
	}
	if g.nativeCommand0Targeting || g.sel != nil || state.NativeMapRangeMode != 1 {
		t.Fatalf("command0 cleanup targeting=%v sel=%#v range=%d",
			g.nativeCommand0Targeting, g.sel, state.NativeMapRangeMode)
	}
	for index, value := range state.NativeTileBlitModes {
		if value != 0xff {
			t.Fatalf("command0 target field[%d]=%#x want 0xff", index, value)
		}
	}
	if g.msg != "" {
		t.Fatalf("command0 結果訊息不應畫在戰場上（#341）：%q", g.msg)
	}
}

func TestPlayerNativeCommand13RunsCursorTransactionThroughConfirm(t *testing.T) {
	assets, field, state := completeNativeMapFrameFixture(t)
	for i := range assets.LUTs {
		for p := range assets.LUTs[i] {
			assets.LUTs[i][p] = byte(p)
		}
	}
	book := make([]battle.NativeCommandRecord, 36)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[13] = battle.NativeCommandRecord{
		ID: 13, Damage: 70, SelectionMode: 1, EffectMode: 0,
		MPCost: 3, TargetCode: 1,
	}
	actor := state.Units[0]
	actor.Camp, actor.OnField = battle.Own, true
	actor.HP, actor.MaxHP, actor.MP = 40, 100, 5
	actor.NativeRecordWord42, actor.HasNativeRecordWord42 = 100, true
	state.NativeCommandBook = book
	state.NativeCompositionEventBytes = make([]byte, state.W*state.H)
	state.NativeTileBlitModes[0], field.NativeTileBlitModes[0] = 0, 0
	state.MaterializeNativeMapRangeMode(3)
	g := &Game{
		nativeMapAssets: assets, nativeMapDAC: append([]byte(nil), assets.PaletteDAC...),
		m: field, st: state, sel: actor, curX: 0, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 13,
		rng: rand.New(rand.NewSource(2)),
	}
	g.confirm()
	if g.nativeHealPresentation != nil || actor.MP != 5 || actor.HP != 40 || actor.Acted {
		t.Fatalf("missing indexed baseline did not fail closed: job=%v actor=%#v",
			g.nativeHealPresentation != nil, actor)
	}
	if err := g.composeNativeMapFrameAt(time.Unix(0, 0)); err != nil {
		t.Fatal(err)
	}
	digits := assets.CommandHealDigits
	assets.CommandHealDigits = nil
	g.confirm()
	if g.nativeHealPresentation != nil || actor.MP != 5 || actor.HP != 40 || actor.Acted {
		t.Fatalf("missing FDOTHER#5 did not fail closed: job=%v actor=%#v", g.nativeHealPresentation != nil, actor)
	}
	assets.CommandHealDigits = digits

	g.confirm()
	if g.nativeHealPresentation == nil || actor.MP != 5 || actor.HP != 40 || actor.Acted {
		t.Fatalf("command13 did not stop at presentation boundary: job=%v actor=%#v",
			g.nativeHealPresentation != nil, actor)
	}
	for step := 0; g.nativeHealPresentation != nil && step < 256; step++ {
		if phase := g.nativeHealPresentation.phase; phase == nativeCommandHealFrames || phase == nativeCommandHealEffectFrames || phase == nativeCommandHealMaskFrames || phase == nativeCommandHealDigitFrames {
			g.nativeHealPresentation.drawn = true
		}
		g.stepNativeCommandHealPresentation()
	}
	if g.nativeHealPresentation != nil {
		t.Fatal("command13 presentation did not complete")
	}

	if actor.MP != 2 || !actor.Acted || actor.HP != 100 {
		t.Fatalf("player command13 transaction actor=%#v", actor)
	}
	if g.nativeCommand0Targeting || g.sel != nil || state.NativeMapRangeMode != 1 {
		t.Fatalf("player command13 cleanup targeting=%v sel=%#v range=%d",
			g.nativeCommand0Targeting, g.sel, state.NativeMapRangeMode)
	}
	if g.msg != "" {
		t.Fatalf("command13 結果訊息不應畫在戰場上（#341）：%q", g.msg)
	}
}

// TestActionResultMessageOnlyShownInDiagnosticMode 守 #341：指令與道具的結果訊息平常不畫，
// 並清掉先前的短訊；只有 F3 診斷模式照舊顯示。
func TestActionResultMessageOnlyShownInDiagnosticMode(t *testing.T) {
	g := &Game{msg: "已讀檔（槽位1：battle_ch01）"}
	g.publishActionResultMessage("原始指令 13：回復 60")
	if g.msg != "" || g.shouldDrawTransientBattleMessage() {
		t.Fatalf("一般模式 msg=%q", g.msg)
	}
	g.debug = true
	g.publishActionResultMessage("原始指令 13：回復 60")
	if g.msg != "原始指令 13：回復 60" {
		t.Fatalf("診斷模式 msg=%q", g.msg)
	}
}

func TestPlayerNativeCommand17WaitsForEightPalettePhasesBeforeTransaction(t *testing.T) {
	assets, field, state := completeNativeMapFrameFixture(t)
	book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
	for id := range book {
		book[id] = battle.NativeCommandRecord{ID: id}
	}
	book[17] = battle.NativeCommandRecord{ID: 17, SelectionMode: 1, EffectMode: 0, MPCost: 99, TargetCode: 1}
	book[18] = battle.NativeCommandRecord{ID: 18, SelectionMode: 1, EffectMode: 0, MPCost: 4, TargetCode: 1}
	actor := state.Units[0]
	actor.Camp, actor.OnField = battle.Own, true
	actor.HP, actor.MaxHP, actor.MP, actor.AP = 40, 100, 10, 100
	actor.Lv, actor.NativeRecordClass, actor.HasNativeRecordClass = 2, 9, true
	actor.NativeTransient = [6]byte{}
	state.NativeCommandBook = book
	state.NativeCompositionEventBytes = make([]byte, state.W*state.H)
	state.NativeTileBlitModes[0], field.NativeTileBlitModes[0] = 0, 0
	state.MaterializeNativeMapRangeMode(3)
	table, err := battle.LoadNativeCommandPaletteFlashTable("../../assets/data/native_command_palette_flash.json")
	if err != nil {
		t.Fatal(err)
	}
	g := &Game{
		nativeMapAssets: assets, nativeMapDAC: append([]byte(nil), assets.PaletteDAC...),
		m: field, st: state, sel: actor, curX: 0, curY: 0,
		nativeCommand0Targeting: true, nativeCommandTargetID: 17,
		nativeCommandPaletteFlash: table,
	}

	// Missing framebuffer and then missing exact sample must both reject before
	// any palette frame, MP debit or target mutation.
	g.confirm()
	if g.nativeModifierPresentation != nil || actor.MP != 10 || actor.AP != 100 || actor.Acted {
		t.Fatalf("missing framebuffer crossed boundary: job=%v actor=%#v", g.nativeModifierPresentation != nil, actor)
	}
	if err := g.composeNativeMapFrameAt(time.Unix(0, 0)); err != nil {
		t.Fatal(err)
	}
	g.confirm()
	if g.nativeModifierPresentation != nil || actor.MP != 10 || actor.AP != 100 || actor.Acted {
		t.Fatalf("missing sample crossed boundary: job=%v actor=%#v", g.nativeModifierPresentation != nil, actor)
	}

	t.Setenv("FD2_MUTE", "1")
	g.confirm()
	if g.nativeModifierPresentation == nil || actor.MP != 10 || actor.AP != 100 || actor.Acted {
		t.Fatalf("command17 did not stop at palette boundary: job=%v actor=%#v", g.nativeModifierPresentation != nil, actor)
	}
	if len(g.nativeModifierPresentation.palettes) != 8 {
		t.Fatalf("palette phases=%d want 8", len(g.nativeModifierPresentation.palettes))
	}
	for phase := 0; phase < 8; phase++ {
		job := g.nativeModifierPresentation
		if job == nil || job.phase != phase || actor.MP != 10 || actor.AP != 100 || actor.Acted {
			t.Fatalf("phase %d mutated early: job=%#v actor=%#v", phase, job, actor)
		}
		entry := job.palettes[phase][0]
		r, green, blue, _ := entry.RGBA()
		black := r == 0 && green == 0 && blue == 0
		if phase%2 == 0 {
			if black {
				t.Fatalf("phase %d command color is black", phase)
			}
		} else if !black {
			t.Fatalf("phase %d black entry=%v", phase, entry)
		}
		if !g.drawNativeCommandModifierPresentation(ebiten.NewImage(640, 400)) {
			t.Fatalf("phase %d did not draw", phase)
		}
		g.stepNativeCommandModifierPresentation()
	}
	if g.nativeModifierPresentation != nil || actor.MP != 6 || actor.AP != 116 ||
		actor.NativeTransient[0] != 2 || !actor.Acted {
		t.Fatalf("command17 transaction actor=%#v job=%v", actor, g.nativeModifierPresentation != nil)
	}
}

func TestPlayerNativeCommands25To27RejectMissingHandlerTailAssets(t *testing.T) {
	for _, commandID := range []int{25, 26, 27} {
		t.Run(fmt.Sprintf("command_%d", commandID), func(t *testing.T) {
			assets, field, state := completeNativeMapFrameFixture(t)
			book := make([]battle.NativeCommandRecord, battle.NativeCommandRecordCount)
			for id := range book {
				book[id] = battle.NativeCommandRecord{ID: id}
			}
			book[10].Damage = 100
			book[commandID] = battle.NativeCommandRecord{
				ID: commandID, SelectionMode: 1, EffectMode: 0, MPCost: 2, TargetCode: 1,
			}
			actor := state.Units[0]
			actor.Camp, actor.OnField, actor.MP = battle.Own, true, 5
			actor.HP, actor.MaxHP = 10, 100
			state.NativeCommandBook = book
			state.NativeCompositionEventBytes = make([]byte, state.W*state.H)
			state.NativeTileBlitModes[0], field.NativeTileBlitModes[0] = 0, 0
			state.MaterializeNativeMapRangeMode(3)

			if commandID == 22 || commandID == 26 {
				book[commandID].TargetCode = 0
			}
			table, err := battle.LoadNativeCommandPaletteFlashTable("../../assets/data/native_command_palette_flash.json")
			if err != nil {
				t.Fatal(err)
			}
			g := &Game{
				nativeMapAssets: assets, nativeMapDAC: append([]byte(nil), assets.PaletteDAC...),
				m: field, st: state, sel: actor,
				nativeCommand0Targeting: true, nativeCommandTargetID: commandID,
				nativeCommandPaletteFlash: table, rng: rand.New(rand.NewSource(0)),
			}
			if err := g.composeNativeMapFrameAt(time.Unix(0, 0)); err != nil {
				t.Fatal(err)
			}
			target := &battle.Unit{
				Camp: battle.Own, OnField: true, HP: 1, MaxHP: 100,
				X: 1, Y: 0, NativeTransient: [6]byte{0, 0, 0, 3},
				NativeRecordClass: 2, HasNativeRecordClass: true, BattleFig: 0, HasBattleFig: true, Lv: 1,
				NativeRecordByte5: 0, HasNativeRecordByte5: true,
				NativeRecordByte6: 0, HasNativeRecordByte6: true,
			}
			if commandID == 22 || commandID == 26 {
				target.Camp, target.ClassID, target.HP, target.MaxHP = battle.Enemy, 2, 20, 20
				target.NativeRecordByte6 = 1
				target.NativeTransient = [6]byte{}
			} else if commandID == 25 {
				target.Acted = true
				target.NativeRecordByte5 = 0x80
			}
			state.Units = append(state.Units, target)
			state.NativeTileBlitModes[target.Y*state.W+target.X] = 0
			g.curX, g.curY = target.X, target.Y
			if allowed, gateErr := battle.NativeCursorConfirmationAllowed(
				battle.Cell{X: g.curX, Y: g.curY}, 0, state.NativeMapRangeMode,
				book[commandID].TargetCode, state.Units,
			); gateErr != nil || !allowed {
				t.Fatalf("command %d fixture cursor gate allowed=%v err=%v range=%d targetCode=%d",
					commandID, allowed, gateErr, state.NativeMapRangeMode, book[commandID].TargetCode)
			}
			t.Setenv("FD2_MUTE", "1")
			g.confirm()
			expectedByte5 := byte(0)
			if commandID == 25 {
				expectedByte5 = 0x80
			}
			if g.nativeModifierPresentation != nil || g.nativeAICommandModifier != nil || actor.MP != 5 || actor.Acted ||
				target.NativeRecordByte5 != expectedByte5 {
				t.Fatalf("command %d missing tail crossed boundary: MP=%d acted=%v targetByte5=%#x msg=%q",
					commandID, actor.MP, actor.Acted, target.NativeRecordByte5, g.msg)
			}
		})
	}
}

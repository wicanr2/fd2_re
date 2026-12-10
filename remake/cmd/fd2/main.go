// 炎龍騎士團2 重製 — Go/Ebiten 垂直切片(MVP)。
//
// 目標:證明「Go/Ebiten 跑得起來,且讀得到我們逆向出的資料」。
// 本切片:載入一張戰場(tileset PNG + 地圖 JSON)→ 用 hi-res 畫布渲染 →
//
//	方向鍵 / WASD / 觸控移動游標,相機跟隨。桌面 / Web(WASM)/ 手機共用。
//
// 資產(玩家自備原版後由 tools/ 產生,不隨庫散布):
//
//	assets/tileset.png  一張 24×24 圖塊的網格圖(cols 欄)
//	assets/map.json     {"w","h","tileW","tileH","cols","tiles":[地形索引...]}
//
// 建置:見 remake/README.md(docker golang;WASM / 桌面 / 手機)。
package main

import (
	"bytes"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"image"
	"image/color"
	"image/png"
	"log"
	"math"
	"math/rand"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"

	"github.com/hajimehoshi/ebiten/v2"
	"github.com/hajimehoshi/ebiten/v2/audio"
	"github.com/hajimehoshi/ebiten/v2/ebitenutil"
	"github.com/hajimehoshi/ebiten/v2/inpututil"
	"github.com/wicanr2/fd2_re/remake/internal/battle"
	"github.com/wicanr2/fd2_re/remake/internal/campaign"
	"github.com/wicanr2/fd2_re/remake/internal/dato"
	"github.com/wicanr2/fd2_re/remake/internal/fdicon"
	"github.com/wicanr2/fd2_re/remake/internal/fdother"
	"github.com/wicanr2/fd2_re/remake/internal/fdsave"
	"github.com/wicanr2/fd2_re/remake/internal/fdtxt"
	"github.com/wicanr2/fd2_re/remake/internal/figani"
	"github.com/wicanr2/fd2_re/remake/internal/indexedmap"
	"github.com/wicanr2/fd2_re/remake/internal/localization"
	"github.com/wicanr2/fd2_re/remake/internal/musiccatalog"
)

const (
	logicalW = 640 // hi-res 內部畫布(CJK/觀感原則:拉畫布、別縮字)
	logicalH = 400
	// storyZoom:story 場景(cutscene)世界層放大倍率。原版視窗固定 13×8 格
	// (312×192px @320×200,doc25 0x11eee),remake 戰場自訂 640 寬 FOV 一屏裝下整廳,
	// 走入/運鏡完全失去意義(使用者 2-1);story 場景世界層 2×(48px/格,視野 13.3×8.3 格)
	// 用來保留原版 13×8 格附近的局部取景與長廊運鏡手感；完整鏡頭／HUD
	// 同狀態 E2 仍由 UI 證據矩陣逐場驗收，不能由倍率常數自行宣稱還原。
	storyZoom = 2
)

// buildVersion 由正式封裝流程以 -ldflags 注入；開發建置維持 dev。
var buildVersion = "dev"

// MapData 對應 assets/map.json(由 tools/export_engine_assets.py 產生)。
type MapData struct {
	W     int   `json:"w"`
	H     int   `json:"h"`
	TileW int   `json:"tileW"`
	TileH int   `json:"tileH"`
	Cols  int   `json:"cols"` // tileset 每列圖塊數
	Tiles []int `json:"tiles"`
	// Native fields are optional: legacy PNG-only maps must not be treated as
	// verified indexed input. They mirror export_engine_assets.py's raw FDFIELD
	// composition bytes and FDSHAP four-byte control table.
	NativeCompositionEventBytes []byte `json:"native_composition_event_bytes,omitempty"`
	NativeTileBlitModes         []byte `json:"native_tile_blit_modes,omitempty"`
	NativeTerrainControl        []byte `json:"native_terrain_control,omitempty"`
}

type Game struct {
	balance   *battle.BalanceOptions
	balanceUI balanceEditor
	controls  controlsPanel // F12 按鍵設定面板
	input     *playerInput  // 輸入對應層；nil 時鍵盤直讀（測試與工具）
	pointer   pointerTick   // 本次 Update 的滑鼠指向

	m                            *MapData
	nativeMapAssets              *nativeMapAssets             // all original map HUD resources, nil on any missing/malformed asset
	modernMapTilesetLoaded       bool                         // 本次 loadMap 已原子採用現代圖集
	baseMapTileset               image.Image                  // 目前地圖的忠實原版 PNG；F2 只重建圖層，不改戰況
	currentMapID                 int                          // 目前地圖 selector；-1 表示尚未載入
	nativeMapWork                []byte                       // persistent 456-stride original tactical framebuffer
	nativeMapVGA                 []byte                       // persistent 320x200 indexed VGA surface
	nativeMapFrameSource         *indexedmap.NativeFrameInput // Published with the successful steady snapshot.
	modernHDMapFrame             *modernHDMapFrame
	modernHDMapGPU               *modernHDMapGPU
	modernHDMapHUDArt            *modernHDMapHUDArt
	modernHDBattleGPU            *modernHDBattleGPU
	modernHDBattleVisible        bool
	modernHDWorldVisible         bool
	runLog                       runLogTrace
	modernHDMapComposing         bool
	modernHDMapPresentedFrame    int
	modernHDMapPresented         *modernHDMapFrame
	modernHDTimedDialogueVisible bool
	modernHDTimedDialoguePhase   campaign.NativeDialogueFramePhase
	modernHDTimedDialogueIndex   int
	modernHDMapTerrain           []byte
	modernHDMapTerrainAssets     *nativeMapAssets
	modernHDMapTerrainState      *battle.State
	nativeMapDAC                 []byte                 // current 256xRGB six-bit DAC state for handler palette ramps
	nativePhysicalSoundBanks     map[int]map[int][]byte // 2BC9A 的 FIGANI sound banks，獨立於完整 command bank cache。
	nativePaletteRamp            *nativePaletteRampJob  // exact 0x1f882/0x1f525 indexed DAC presentation
	nativeTownDeparture          *nativeTownDepartureJob
	nativeTownLoadPending        bool
	nativeDefeat                 *nativeDefeatJob
	nativeChapterResult          *nativeChapterResultJob
	nativeResultMatchedRules     []string
	titleNeedsNewCampaign        bool
	nativePalettePulse           *nativePalettePulseJob             // exact 0x35E5A 0..63/hold/62..0 indexed DAC presentation
	nativeCh20SkyKey             *nativeCh20SkyKeyJob               // raw ch20 post 0x24336 fixed FDOTHER/ANI/palette sequence
	nativeCh23State              *nativeCh23AdapterState            // raw ch23 staging/latch/timer state shared across both handler loops
	nativeCh23Loop               *nativeCh23LoopJob                 // blocking raw ch23 indexed presentation loop
	native2189A                  *native2189AJob                    // blocking raw ch22 post 0x2189A ten-pass presentation
	nativeUnitPresent            *nativeUnitPresentJob              // blocking shared 0x22253 11+6+bridge+10 indexed presentation
	nativeCh28PostPresent        *nativeCh28PostPresentJob          // blocking 0x1DB65 13+6+6 indexed presentation
	nativeActionDeathBefore      map[int]byte                       // pre-settlement +5, keyed by stable runtime slot
	nativeCh22Reload             *nativeCh22ReloadState             // atomic FDFIELD69/FDSHAP46/47/FDOTHER42 tail transaction
	nativeFDOTHERPalettePhase    int                                // process-lifetime 0x4DFCC phase projection (0..15)
	nativeMapHUDInputReason      string                             // 最近一次 nativeMapHUDInput 失敗即關閉的原因，只供診斷訊息
	nativeFDOTHERPaletteTick     int                                // process-lifetime 0x4DFCC unsigned BIOS low-word snapshot
	nativeFullDACWhite           bool                               // exact 0x11DF2(0,255,255) overlay for legacy RGB scenes
	nativeFullDACBlack           bool                               // exact ch07 post 0x11D40(0,255,64)+mode-13h clear
	nativeMapHUDPersistent       battle.NativeMapHUDPersistentState // gate A save-persistent；anchor process-persistent
	tileset                      *ebiten.Image
	tiles                        []*ebiten.Image     // 切好的圖塊
	st                           *battle.State       // 戰鬥狀態(單位)
	nativeMapClock               nativeBIOSClock     // battle-local 18.2065Hz BIOS low-word adapter
	nativeTitleClock             nativeBIOSClock     // title-lifetime 18.2065Hz timer seed for normal CONTINUE
	sc                           *battle.Scenario    // 劇本(事件系統,doc 29)
	dialog                       []battle.DialogLine // 待顯示對話(事件產生,含說話者)
	storyBG                      bool                // 場景背景模式(story 節點指定 Map):鏡頭固定不跟游標,不畫單位/游標/HUD(doc23 §4)
	storyActors                  []battle.Unit       // 原版目前已 materialize 的 scene unit array；index 只在該 load/spawn 時序內有意義
	storyRoster                  []battle.Unit       // LOADCH 保留的 FDFIELD records；SPAWN 按 group 順序 append 到 storyActors
	storyCompositionEventBytes   []byte              // LOADCH 的 immutable FDFIELD composition +2；future-group placement 的原始輸入
	storySpawned                 map[int]bool        // 原版 group 已 materialize；防止 handler 重複 SPAWN 時重複 append
	storyRosterPath              string              // 最近一次 handler LOADCH 的 exact roster source；battle handoff gate
	storyPartyScenario           string              // 最近一次 handler LOADCH 的 exact party scenario；battle handoff gate
	partyMembers                 map[int]bool        // JOIN 建立的永久玩家名冊；key=原版 0..31 charID，不使用 NPC portrait
	partyJoinOrder               []int               // JOIN 首次出現順序；章0 cutscene 的 party runtime slot 以此為準
	partyRoster                  map[int]battle.Unit // 0x11506 戰後同步的跨關角色能力／HP／MP／經驗快照
	partyDeploy                  map[int]bool        // preparation 0x318ad 的本戰出擊勾選；不改永久 JOIN 名冊
	prepIDs                      []int               // preparation UI 角色順序（JOIN chronology）
	prepSel                      int                 // preparation UI 游標
	prepLimit                    int                 // preparation UI 原版出擊上限（15，末段 19）
	prepSelecting                bool                // 已通過前置確認，且流程要求進入原版選人階段
	prepRecordSlots              bool                // 0x2CCB6→0x30012 的非城鎮四槽保存
	prepRecordSlotSel            int                 // 0x30550 的0..3槽游標
	prepConfirm                  bool                // 選滿或小隊確認後的最終出戰確認階段
	prepRequiredMissing          *int                // 原生必出角色拒收訊息，確認後返回城鎮
	prepConfirmSel               int                 // 0=肯定，1=取消
	prepClock                    nativeBIOSClock     // preparation 0x31e80→0x1297d 的 BIOS 低字來源
	prepIdleCycle                int                 // 原版 [0x53c0b] 0..3；繪圖時 3 正規化為1
	prepLastTick                 int                 // 原版 [0x53c0f] 有號 BIOS 低字 latch
	prepShotCycleFrozen          bool                // 固定雜湊截圖專用；一般玩家路徑永不設定
	prepPromptSource             []byte              // 0x1956b 前的 town 畫面或 0x2cc04 黑色來源
	prepTownSource               *nativeTownFrameSource
	prepDialogueHD               *modernHDPreparationDialogue
	facilityDialogueHD           *modernHDFacilityDialogue
	shopComparisonHD             *modernHDShopComparison
	facilityItemRowsHD           *modernHDFacilityItemRows
	facilityListRosterHD         *modernFacilityListRoster
	churchSel                    int    // church service menu cursor (0..3)
	churchMode                   string // menu / status_* / transfer_* / revive* / class / class_confirm
	churchIDs                    []int  // current church candidate ids
	churchRosterStart            int    // 0x2e6b8 [0x5412f], even six-entry viewport origin
	churchVerticalStart          int    // 0x30c22/0x311dc three-row viewport origin
	churchStatusID               int    // selected actor passed to 0x17aed
	churchStatusData             *nativeUnitStatusData
	churchStatusPanel            []byte // 0x17eef/0x17fc0 + 0x184c0(actor,-1)
	churchCommandPanel           []byte // 0x17eef/0x17fc0 + 0x1ceed(actor,-1)
	churchItemStart              int    // 0x2df6b even six-entry item viewport origin
	churchTransferSource         int    // raw transfer source roster id
	churchTransferItem           int    // compact source inventory index
	churchTransferItems          []int  // compact source inventory indices
	churchTransferDest           int    // raw destination id used by FDTXT506 FFFC
	churchReviveID               int    // selected 0x30dc3 candidate
	churchReviveFee              int    // level * raw class fee
	churchClassID                int    // selected class-change candidate
	churchBranches               []campaign.ClassChangeBranch
	hotelSel                     int // raw 0x2fc85 selector (0..3)
	hotelRoute                   fdother.NativeHotelServiceRoute
	hotelHasRoute                bool
	titleSlotSel                 int // title LOAD selector: native 0x30550 slots 0..3
	classChangeTable             campaign.ClassChangeTable
	classChangeGrowth            map[int]campaign.ClassChangeGrowth
	nativeJoinConstructor        campaign.NativeJoinConstructorTable
	hasNativeJoinConstructor     bool
	nativeJoinBases              campaign.NativeJoinBaseTable
	hasNativeJoinBases           bool
	nativeJoinItemEffectRows     []byte
	handlerChapter               int // 原版 [0x53c03]；set_chapter 與無立即數 LOADCH 的 resource chapter
	handlerInheritedMapView      battle.NativeMapViewState
	hasHandlerInheritedMapView   bool
	storyWalks                   []*storyWalkJob // 場景走位動畫佇列(doc46 §5.3);逐幀推進、完成後移除
	storyAutoAdvance             int             // story 節點無對白時的自動轉場倒數幀(doc46 行軍蒙太奇,0=不自動)
	storyView                    *ebiten.Image   // story 場景離屏世界層(320×200,放大 storyZoom 倍貼上畫布;2-1 原版取景)
	walkFirst                    bool            // 本節點:進場走位走完才顯示對白(campaign.Node.WalkFirst)
	followWalk                   bool            // 本節點:走位期間鏡頭跟隨走位者(campaign.Node.FollowWalk;beat walk 依 Follow 逐拍設值)
	camMaxY                      float64         // 本節點:鏡頭 Y 上限(campaign.Node.CamMaxY;0=不限)
	camPan                       *camPanJob      // beat「pan」進行中(doc50 §1);storyBG 專用,與 followWalk 互斥
	focusJob                     *focusUnitJob   // beat「focus_unit」：依原版 0x12cea 先 X 後 Y 逐格移動游標／鏡頭
	actJob                       *actPoseJob     // beat「act」進行中(近似姿態循環,見 actPoseJob 註解)
	actTickAccumulator           float64         // 60Hz Update 到原版約18.2065Hz來源拍的投影餘數
	beats                        []campaign.Beat // 目前 cutscene 節點的過場原語序列(doc50 §2)
	beatIdx                      int             // 目前執行到第幾拍(-1=尚未開始)
	beatDelay                    int             // beat「delay」剩餘幀數(0=非等待中)
	battleEvent                  *battleEventRun // 戰場事件的阻塞 action 序列；與 campaign BeatRunner 分離
	battleEventDelay             int             // battle event delay 剩餘幀數
	campLines                    []campaign.Line // cutscene 節點載入的章文本(dialog beat 依 Line/Count 取子段)
	dlgShown                     int             // 對話框目前顯示的說話者(dlgNone=無;換人時播縮/展動畫)
	dlgUpper                     *bool           // 與 dlgShown 同步的上/下框覆蓋(來自 DialogLine.Upper;nil=沿用預設規則)
	dlgPhase                     int             // 對話框動畫相位:0=常態 1=縮小(換人前收合) 2=展開
	dlgT                         int             // 對話框動畫相位內計時(幀)
	dlgPage                      int             // 目前FFFD頁碼；頁內第4個FFFE邏輯列由原版三列窗口捲動，不另造頁
	dlgScrollT                   int             // 分頁捲動剩餘幀數(0=靜止)
	dlgScrollFrom                int             // 分頁捲動開始頁碼
	nativeDialogueFrames         [][]byte        // caller-specific 0x15F84 stable indexed pages
	nativeDialogueProgressive    [][][]byte      // 每頁 frame0框／頭像，之後逐字形發布
	nativeDialogueMouthOpen      [][]byte        // 每頁完整文字＋DATO frame3 indexed overlay
	nativeDialogueProgress       int             // 目前頁已發布的逐字 frame；-1尚未開始
	nativeDialogueSpeakingCycle  int             // 原版 0x53A10，跨句保留
	nativeDialogueSpeakingHalf   int             // 原版 0x53A14，跨句保留
	nativeDialogueSpeakingFrame  int
	nativeDialoguePortraits      []dato.Frame
	nativeDialogueLayout         *campaign.NativeDialogueLayout
	nativeDialogueChrome         *modernHDDialogueChrome
	nativeDialogueChromeBounds   map[campaign.NativeDialogueFramePhase][]image.Rectangle
	nativeDialogueGlyphSteps     [][]bool
	nativeDialogueOpening        [][]byte // caller-specific sub_165AC五階段格網
	nativeDialogueClosing        [][]byte // caller-specific sub_16B43 snapshot restore＋可選游標尾段
	nativeDialogueClosingT       int
	nativeDialogueClosingLive    bool
	fade                         *storyFade // 場景淡出/淡入轉場(doc46 §5.2)
	transitionReveal             *transitionRevealJob
	indexedTransition            *nativeIndexedTransitionJob
	nativeHealPresentation       *nativeCommandHealPresentationJob
	nativeModifierPresentation   *nativeCommandModifierPresentationJob
	nativeAICommandModifier      *nativeAICommandModifierPresentationJob
	nativeAIActionPlan           *battle.AIPlan                                       // 0x15311 route being dispatched; owns the winner cell [0x53C27]/[0x53C2B]
	nativeTownHubReturn          bool                                                 // 下一次 enterNode 進城鎮是 hub 子場景返回：保留 [0x5412B] 選擇器
	aiPlanObserver               func(*battle.AIPlan)                                 // 對拍測試用：每個 AI 單位計畫產生後、執行前呼叫（可對齊 RNG）
	nativeTurnPairRNGInput       func(battle.NativeTurnEvent, uint16) (uint16, error) // 對拍測試明示事件決策種子；正式執行為nil。
	growthRollObserver           func(*battle.Unit, uint16) uint16                    // 對拍測試用：每次升級成長擲骰（0x1E54A）前對齊 RNG
	nativeCmd0Presentation       *nativeCommand0PresentationJob
	nativeCmd1Presentation       *nativeCommand1PresentationJob
	nativeCmd2Presentation       *nativeCommand2PresentationJob
	nativeCmd3Presentation       *nativeCommand3PresentationJob
	nativeCmd5Presentation       *nativeCommand5PresentationJob
	nativeCmd6Presentation       *nativeCommand6PresentationJob
	nativeCmd7Presentation       *nativeCommand7PresentationJob
	nativeCmd8Presentation       *nativeCommand8PresentationJob
	nativeCmd9Player             *nativeCommand9PlayerJob
	nativeCmd9AIPresentation     *nativeCommand9AIPresentationJob
	nativeCmd1012                *nativeCommand1012Job
	nativeCmd24Presentation      *nativeCommand24PresentationJob
	nativeCmd29Presentation      *nativeCommand29PresentationJob
	nativeCmd32Presentation      *nativeCommand32PresentationJob
	nativeCmd33Presentation      *nativeCommand33PresentationJob
	nativeCmd34Presentation      *nativeCommand34PresentationJob
	nativeCmd35Presentation      *nativeCommand35PresentationJob
	nativeAIItemPresentation     *nativeAIItemPresentationJob
	spawnIntroTransition         *nativeSpawnIntroJob
	nativeTurnStaging            *nativeTurnStagingJob
	nativeFieldEvent61           *nativeFieldEvent61Job
	nativeAIIdleRecovery         *nativeAIIdleRecoveryJob  // direct 0x13FD4 indexed/audio owner
	nativeEndTurnRecovery        *nativeEndTurnRecoveryJob // 0x1A30B two-pass indexed owner
	nativeEnding                 *nativeEndingPreview      // FD2_ENDING_PREFIX 或來源約束 campaign ending；缺原始資料時走明示 fallback
	nativeEndingNow              func() time.Time          // 可重播的呈現時鐘；nil時使用正常wall-clock。
	endingNotice                 string                    // 原始素材不足或來源約束終局無法發布時的玩家提示
	walk                         *walkAnim                 // 移動動畫(沿路徑逐格走,FDICON 方向幀)
	camp                         *campaign.Runner          // 劇本節點圖(doc 19;FD2_CAMPAIGN 啟用)
	campSel                      int                       // choice 節點游標
	// 開頭動畫/主選單(title.go,doc23)
	titleAssets    *titleAssets
	titlePhase     string  // "scroll"→"menu"→""(進遊戲)
	startupBlocked bool    // 正式標題素材失敗時阻擋輸入，禁止落入預載第一關
	scrollY        float64 // 捲動來源列(535→0)
	titleSel       int
	titleFlash     int
	titleTick      int
	// 開場 AFM 過場(title.go cutscene phase)
	cutIdx   int
	cutFrame int
	cutTick  int
	cutCur   []*ebiten.Image
	// radial 指令環(原版 [0x3C57]:↑0=攻擊/←1=法術/→2=物品/↓3=待機)
	ring                     bool
	ringSel                  int
	actionOverlayPhase       string
	actionOverlayFrame       int
	actionOverlayAfter       func()
	actionOverlayDrawn       bool
	actionOverlayShotHold    bool
	ringIcons                [4]*ebiten.Image // fallback only: 0上=攻擊 1左=法術 2右=物品 3下=待機
	helpVisible              bool             // F1 玩家操作說明；顯示時暫停遊戲輸入
	nativeActionCells        []*ebiten.Image  // FDOTHER#2 的完整 78 格；只取自使用者提供的原始資料
	nativeUIPalette          color.Palette
	nativeClassUI            *nativeClassUIAssets
	nativeLoadSlotsUI        *nativeLoadSlotsUIAssets
	nativeClassUIJob         *nativeClassUIJob
	nativePlayerStatus       *nativePlayerStatusState
	nativePlayerFocus        *battle.Cell
	nativePlayerFocusStarted bool
	nativeGateBAfterFocus    bool // 0x1A7AB 聚焦在 0x1A30B 裡；閘 B 要等 0x17277／0x135D4 返回後才寫回 1
	nativeNextPlayerIndex    int
	transientUI              bool
	nativeClassUIClock       nativeBIOSClock
	nativeClassUIPulse       int
	nativeClassUILastTick    int
	nativeClassUIHasTick     bool
	nativeTownUI             *nativeTownUIAssets
	nativeTownUIClock        nativeBIOSClock
	nativeTownUIPulse        int
	nativeTownUILastTick     int
	nativeTownUIHasTick      bool
	nativePreparationUI      *nativePreparationUIAssets
	nativeChurchUIJob        *nativeChurchUIJob
	nativeChurchUIClock      nativeBIOSClock
	nativeChurchUIPulse      int
	nativeChurchUILastTick   int
	nativeChurchUIHasTick    bool
	nativeChurchUIShotHold   bool
	nativeChurchTextIndex    int
	nativeShopUI             *nativeShopUIAssets
	nativeHotelUI            *nativeHotelUIAssets
	nativeHotelMode          string // ""＝舊版面；menu／slots／saved／loadslots／loaded／load_blocked
	nativeHotelPromptReturn  bool
	nativeHotelSlotSel       int
	nativeShopUIJob          *nativeClassUIJob
	nativeShopUIClock        nativeBIOSClock
	nativeShopUIPulse        int
	nativeShopUILastTick     int
	nativeShopUIHasTick      bool
	nativeShopVariant        int
	nativeShopMode           string
	nativeShopServiceSel     int
	nativeShopItemStart      int
	nativeShopConfirmSel     int
	nativeShopRecipientStart int
	nativeShopRecipientCycle int
	nativeShopEquipSel       int
	nativeShopPendingUnit    battle.Unit
	nativeShopHasPendingUnit bool
	nativeShopPendingGold    int
	nativeShopSellRosterTop  int
	nativeShopSellItemTop    int
	nativeShopSellConfirmSel int
	nativeShopSellItemIDs    []int
	nativeShopEquipRosterTop int
	nativeShopEquipUnitSel   int
	nativeShopTransferSource int
	nativeShopTransferItem   int
	nativeShopTransferItems  []int
	nativeShopTransferDest   int
	nativeShopTransferIDs    []int
	nativeShopTransferSel    int
	nativeShopTransferTop    int

	nativeShopSellRosterCycle int
	nativeCommandLabels       map[int]string
	nativeCommandOpen         bool
	nativeCommandSel          int
	nativeCommand0Targeting   bool
	nativeCommandTargetID     int
	// nativeContinueOpeningConfirm 只由已驗證的原版 FD2.SAV current-runtime
	// 發布點設一次。它讓該 E2 錨點的第一個 Return 直接開 action overlay；
	// 一經消費，後續空游標確認由已證實的共用 0x117E7 owner 處理。
	nativeContinueOpeningConfirm bool
	// nativeCurrentSavePlain is the checksum-validated plaintext baseline from
	// the exact FD2.SAV that produced the active CONTINUE battle. Current-save
	// writes preserve its chapter slots and opaque bytes; authored battles never
	// receive this carrier.
	nativeCurrentSavePlain []byte
	// nativeChapterSlotPlain／nativeChapterSlotBaseline 是標題四槽 LOAD 或正常 START
	// 首次保存建立的 FD2.SAV plaintext 與槽快照；後續酒店保存保留其 raw 基底。
	nativeChapterSlotPlain    []byte
	nativeChapterSlotBaseline *fdsave.ChapterSlotSnapshot
	nativeChapterSlotSaveErr  error                             // 最近一次酒店存檔寫回原版槽的結果（對拍收據用）
	nativeChapterSlotStarted  bool                              // 正式 START 後首次保存；無 LOAD 名冊來源。
	nativeMapUnitWindowAssets *battle.NativeItemPanelDataAssets // 0x18B84 單位資訊視窗（框／bar／digit／姓名）
	nativeActionCellsRaw      []fdother.RawCell                 // FDOTHER#2 指令環 indexed 原格（整幀合成用）
	// nativeSystemCursorOverlay 對應共用 0x117E7 在 0x12C0D 回傳 -1 時
	// 呼叫的 0x16F55 空游標面板。direction0／巢狀戰場資訊、direction2／設定
	// 與 direction3／END 已有 action owner；巢狀 direction3 離場亦已閉合到
	// main 清理出口；外層 direction1 亦有無事件全軍移動 owner。巢狀存讀檔與
	// direction1 尚未接線的90-entry事件效果仍維持失敗即關閉。
	nativeSystemCursorOverlay bool
	nativeSystemNestedOpen    bool
	nativeSystemOptionsOpen   bool
	nativeSystemOptions       *fdother.NativeSystemOptions
	nativeSystemInfoAssets    *campaign.NativeSystemInfoAssets
	nativeSystemInfoUI        *nativeSystemInfoUIState
	spellOpen                 bool
	spellSel                  int
	itemOpen                  bool // native 0x1b932 eight-slot selector; unsupported effect presentations remain fail-closed
	itemSel                   int
	itemAnimStep              int
	itemClosing               bool
	pendingNativeDeathRewards []pendingNativeDeathReward
	pendingNativeRewardMsgs   []pendingNativeDeathRewardMessage // 0x1AA1D 物品／金錢成功訊息，行動收尾時逐則播
	pendingNativeLevelUps     []pendingNativeLevelUp            // 0x1E292 經驗／升級對話，行動收尾時逐則播
	nativeLevelUpDialogue     *nativeLevelUpDialogueState
	nativeDeathRewardUI       *nativeDeathRewardUIState
	nativeDeathRewardThen     func()
	nativeItemTargeting       bool
	nativeItemTargetID        int
	nativeItemTargetRawSlot   int
	nativeItemRelocating      bool
	nativeCommand23Relocating bool
	nativeItemRelocationUnit  int
	nativeMovementCostRows    [][]byte
	nativeRNGState            uint16                   // original 0x627b8: initialized to zero, process-lifetime only
	nativeFieldEventPending   *nativeFieldEventPending // original [0x51A8F]: selector 0 field event noted during the walk, dispatched at action end
	nativeItemPanelText       *nativeItemPanelTextData
	nativeItemPanel           *ebiten.Image
	nativeItemPanelBase       []byte
	nativeItemPanelRecord     []byte
	nativeItemPanelAssets     *battle.NativeItemPanelDataAssets
	nativeItemEffectRows      []byte
	castSp                    *battle.Spell // 施法目標選擇中
	spells                    []battle.Spell
	nativeCommandBook         []battle.NativeCommandRecord
	nativeCommandPaletteFlash *battle.NativeCommandPaletteFlashTable
	nativeCommandScene        *battle.NativeCommandSceneTable
	nativeCommandResistances  map[int]int
	commandLearn              map[int][]battle.CommandLearnEntry // growth byte10 learn_idx -> command rows
	commandLearnSelectors     map[int]int                        // raw unit+7 -> growth byte10 learn_idx
	nativeGrowthRows          map[int]battle.GrowthRow           // native unit+7 selector -> 0x4E4D1 升級成長列
	bgm                       *audio.Player                      // BGM(doc12 play_bgm 語意:同曲不重播)
	bgmCur                    string
	nativeSystemBGMTrack      string
	bgmSource                 string                 // 音源設定 "fm"/"mt32"(settings.go;F2 切換)
	musicCatalog              *musiccatalog.Catalog  // 30份分離OGG完整驗證後的唯一BGM路徑來源
	debug                     bool                   // F3:開發除錯 HUD(座標/陣營原文等)
	approximateMode           bool                   // FD2_APPROXIMATE=1:可玩近似模式；不宣稱原版 handler 等價
	approximatePostbattle     bool                   // 未綁定戰後節點的近似整理提示，等待玩家確認後才進城鎮／整備
	unitLabels                bool                   // FD2_UNIT_LABELS=1:cutscene sprite 左上標 [idx]fig+名+座標(協助回報/對映原版 slot)
	cutsceneLog               bool                   // FD2_CUTSCENE_LOG=1:過場 node/beat/走位逐步 log 到 stderr(協助對原版資料比對)
	banner                    string                 // 回合橫幅文字(PLAYER/ENEMY PHASE)
	bannerT                   int                    // 橫幅剩餘幀(60 Hz)
	bannerFrame               []byte                 // 橫幅進場時凍結的 320×200 索引畫面(對應 0x1F1CC 開頭的 memcpy(0xA0000))
	sfx                       map[int][]byte         // SFX PCM（doc36 FDOTHER#31：14個目錄項目／13個非空樣本）
	sfxVoices                 []sfxVoice             // 保留疊播播放器至自然結束，避免 Play 後立即失去生命週期
	nativePhysicalVoice       sfxVoice               // 25A96的53EE4同通道；地圖返回後、caller續行前停止
	separatedCommandSFX       map[int]map[int][]byte // 已納入契約的 FDOTHER 指令音效；只讀分離 OGG
	sfxTitleMove              []byte                 // FDOTHER #77 sub2: sub_1F894 H／P 標題選單移動分支
	sfxTitleConfirm           []byte                 // FDOTHER #77 sub1: sub_1F894 標題選單確認分支
	sfxTitleANI1              []byte                 // FDOTHER #78 sub0: ANI #1 第一幀 companion
	titleANI1Voice            sfxVoice               // ANI #1 專用 owner；結束／略過時明確停止
	sfxSwing                  []byte                 // 戰鬥揮擊音(doc36 戰鬥池 #48-64 sub0,七池共用)
	sfxImpact                 []byte                 // 命中音(近似:最短最尖池;attack_id→sfx 對照表 doc36 未 RE)
	sfxDeath                  []byte                 // 陣亡/重擊音(近似:最長池)
	sfxTransition             []byte                 // FDOTHER #88 sub1: ch24 transition SFX
	sfxCommandModifier        []byte                 // FDOTHER #80 selector0: 0x1D6C8 command palette owner
	sfxCommand24Actor         []byte                 // FDOTHER #53 sub3: selector32 resource98 actor marker
	sfxCommand24Target        []byte                 // FDOTHER #53 sub2: selector32 resource98 target marker
	sfxCommand0Actor          []byte                 // FDOTHER #82 sub0: 0x2B659 actor raw +4 marker
	sfxCommand0Target         []byte                 // FDOTHER #82 sub1: 0x26152 seven target markers
	sfxCommand2Actor          []byte                 // FDOTHER #83 sub0: common 0x2B659 actor marker
	sfxCommand2Mode2          []byte                 // FDOTHER #83 sub1: 0x26528 mode2/8 marker
	sfxCommand2Mode5          []byte                 // FDOTHER #83 sub2: 0x26528 mode5 marker
	sfxCommand2Mode6          []byte                 // FDOTHER #83 sub3: 0x26528 mode6 marker
	sfxCommand3Actor          []byte                 // FDOTHER #84 sub0: common actor marker
	sfxCommand3Sub1           []byte                 // FDOTHER #84 sub1: 0x26795 post-counter3／zero frame-base marker
	sfxCommand3Sub2           []byte                 // FDOTHER #84 sub2: 0x26795 pre-counter0／nonzero frame-base marker
	sfxCommand5Actor          []byte                 // FDOTHER #86 sub0: common actor marker
	sfxCommand5Target         []byte                 // FDOTHER #86 sub1: channel0／3 handler markers
	sfxCommand4Actor          []byte                 // FDOTHER #85 sub0: common actor marker
	sfxCommand4Target         []byte                 // FDOTHER #85 sub1: 0x269D3 six-slot markers
	sfxCommand6Actor          []byte                 // FDOTHER #87 sub0: common 0x2B659 actor marker
	sfxCommand6Target         []byte                 // FDOTHER #87 sub1: command6 mode5 counter markers
	sfxCommand6Front          []byte                 // FDOTHER #87 sub2: command6 mode0 before seven front frames
	sfxCommand6Tail           []byte                 // FDOTHER #87 sub3: command6 mode6 before seven tail frames
	sfxCommand7Actor          []byte                 // FDOTHER #88 sub0: common actor marker
	sfxCommand7Target         []byte                 // FDOTHER #88 sub1: 0x272B8 channel0／1 playback handles
	sfxCommand8Actor          []byte                 // FDOTHER #90 sub0: common actor marker
	sfxCommand8Sub1           []byte                 // FDOTHER #90 sub1: 0x274B0 pre-counter0 marker
	sfxCommand8Sub2           []byte                 // FDOTHER #90 sub2: 0x274B0 pre-counter4 marker
	sfxCommand9PlayerPalette  []byte                 // FDOTHER #80 selector0: 0x1D6C8 palette marker
	sfxCommand9PlayerInitial  []byte                 // FDOTHER #80 selector14: 0x1C4CC frame0
	sfxCommand9PlayerRepeat   []byte                 // FDOTHER #80 selector15: 0x1C4CC frame15／19
	sfxCommand1012Prelude     []byte                 // FDOTHER #80 selector2: command11／12 0x2189A prelude
	sfxCommand1012Main        []byte                 // FDOTHER #80 selector13: 0x21548 frame markers
	sfxSpawnIntro             []byte                 // FDOTHER #95 sub0: 0x32999 pass1 raw sample（11025Hz 為既有工具鏈推論）
	handlerResource           int                    // currently loaded handler resource-table id
	prevCurX, prevCurY        int                    // 游標移動音偵測
	aiBusy                    bool                   // AI 回合進行中(逐單位行走動畫)
	aiPhaseClearBit7Pending   bool                   // 橫幅播完後第一次 aiStep 要跑 0x13536（全記錄 +5 bit7 清零）
	aiPhaseSelector0Pending   bool                   // 0x13536 之後、敵方 AI 之前要跑 0x1A813(0) 的 selector 0 回合事件
	aiPhaseSelector0SweepPend bool                   // selector 0 回合事件之後、敵方 AI 之前要跑 sub_1A866(0)
	aiAllyPhasePending        bool                   // 橫幅之前先跑 0x1D80B 友軍 AI（pass 0）
	deathRewarded             map[*battle.Unit]bool  // 每個死亡 transition 的 reward 只執行一次
	pendingDeathPrograms      []pendingDeathProgram  // 本次行動擊倒、帶型態 2／3 死亡效果的單位
	deathProgramKiller        *battle.Unit           // 正在執行的死亡程式的擊殺者（0x1AA1D 的第一個參數）
	deathProgramRunning       bool                   // 死亡程式執行中；勝敗判定等它跑完
	deathProgramDead          *battle.Unit           // 正在分派死亡效果的單位
	rng                       *rand.Rand             // 施法擲骰(FD2_SEED 可固定,headless 重現)
	gold                      int                    // 金幣(商店)
	items                     []string               // 隊伍道具(名稱;道具效果待實裝)
	shopSel                   int                    // 商店游標
	shopRecipientSel          int
	shopRecipients            []int
	shopPicking               bool
	shopPending               campaign.Good
	shopEquipPrompt           bool
	shopEquipUnit             int
	shopEquipSlot             int
	shopItemTypes             map[int]int
	shopEquipTypes            map[int][]int
	shopItemPrices            map[int]int
	shopItemStats             map[int]campaign.ItemStats
	reviveFeeRates            []int  // church 0x30dc3 class fee words
	shopMode                  string // buy or sell
	shopSellPicking           bool
	shopSellUnitSel           int
	shopSellSlotSel           int
	portraits                 map[int][]*ebiten.Image // DATO 頭像:肖像 id → 4 嘴型幀
	mouthOpen                 bool                    // 嘴型動畫狀態(原版 0x16d00:m0閉/m3開)
	mouthTimer                int                     // 閉嘴倒數(原版 rand%30+2 tick)
	mouthState                dato.MouthState         // native 0x16d00 cadence adapter
	nativeDialogueMouthReady  bool                    // 完整頁等待期已取初始閉嘴倒數
	curX                      int
	curY                      int
	camX                      float64
	camY                      float64
	loadErr                   string

	// nativeSystemEndTurnConfirm 承接共用 0x16F55 的 END 確認生命週期；
	// 其餘三個 cell 沒有已證實 owner，仍失敗即關閉。
	nativeSystemEndTurnConfirm bool
	nativeSystemEndTurnDelay   int
	nativeSystemEndTurnUI      *nativeSystemEndTurnUIState
	nativeSystemExitRequested  bool
	nativeSystemGroupMarch     *battle.NativeSystemGroupMarchPlan
	nativeSystemGroupMarchStep int

	// 截圖鉤子(FD2_SHOT=path 啟用):第 shotFrame 幀存 PNG 後自動退出(有界,供無人值守驗證)
	frame      int
	shotPath   string
	shotFrame  int
	shotSeries string // 逐幀截圖目錄(FD2_SHOT_SERIES):戰鬥演出每幀存 frame_NN.png,演出結束自動退出
	shotTurn   int    // 截圖前自動推進到第 N 回合(FD2_SHOT_TURN,驗證增援進場)
	shotCurX   int    // 截圖時把游標放這(FD2_SHOT_CUR=x,y)
	shotCurY   int
	shotSel    bool // 截圖前自動選取游標單位(FD2_SHOT_SELECT=1)
	shotSetup  bool // screenshot setup also must tolerate skipped exact frames
	shotTaken  bool // frame scheduling may skip an exact number; capture once at-or-after it
	// 選取狀態
	sel                *battle.Unit
	reach              map[battle.Cell]bool
	selOrigX, selOrigY int  // 選取單位當下的原始格(ESC 取消移動時退回,playfix #4)
	moved              bool // 已選單位是否移動完(進入攻擊階段)
	nativeMovePlan     *battle.NativePlayerMovement
	movementPanelHD    *modernHDMovementPanel
	movementPanelDraw  *modernHDMovementPanelDraw
	nativeMovePanel    *ebiten.Image
	nativeMovePanelX   int
	result             string // 勝負:""/win/lose
	msg                string // 短訊息(攻擊傷害等)
	// 地圖單位 sprite(FDICON 待機分鏡):fig index → 幀序列
	sprites                             map[int][]*ebiten.Image
	figani                              map[int][]*ebiten.Image                     // 攻擊全身動畫(FIGANI):fig → 幀序列
	figaniDelays                        map[int][]int                               // 原始 FIGANI descriptor +6 delay，與 PNG 幀數一一對齊
	atk                                 *atkAnim                                    // 進行中的攻擊演出
	bg                                  *ebiten.Image                               // 戰鬥背景(BG.DAT,by 戰場;map0=BG_004 森林)
	tai                                 *ebiten.Image                               // 我方腳下台座(TAI.DAT;0x29164 載 0x28c46,doc35 §3.3)
	panel                               *ebiten.Image                               // 狀態欄框素材(FDOTHER#5 LMI1 #22,149×42;含bevel+HP/MP標籤+槽,doc35 §4)
	dlgBox                              *ebiten.Image                               // 對話框框素材(FDOTHER#5 LMI1 #21,310×99;orig 下框(5,112)@320)
	dlgGrad                             *ebiten.Image                               // 對話框內部漸層(比對頭像底色 40,69,138→56,85,154 消接縫色差;lazy 建)
	fontNm                              *Font                                       // 狀態欄名字(整數尺寸 face,scale1 銳利)
	nativeBattleFont                    *fdtxt.Font                                 // 全螢幕戰鬥狀態欄 FDOTHER#4 16×16 字模
	nativeBattleGlyphs                  map[string]int                              // Unicode→原版 glyph 索引（未知字元失敗即關閉）
	nativeMapFrozenNow                  func() time.Time                            // 對拍重播列舉相位變體時凍結 BIOS 取樣；nil 用實際時鐘
	nativeChapterAuxPhaseOverride       *int                                        // 非 nil：0x4EB90 底面相位改用此值（對拍重播依原版收據 [0x539FC] 指定）
	nativeActionOverlayOpenFrameVariant bool                                        // 對拍重播用：指令環穩態時仍以 0x1741C 最後一張展開幀位移貼圖示（0x179D5 可能在第一次穩態重繪前讀鍵）
	nativeBattlePanel                   *battle.NativeItemPanelDataAssets           // 0x18C6D框／bar／digit indexed素材
	nativeBattleValues                  map[nativeBattlePanelValueKey]*ebiten.Image // 可見值panel快取
	digits                              [10]*ebiten.Image                           // 狀態欄數字 0-9(LMI1 #31-40 原版 digit cell,白/藍影)
	redSil                              map[*ebiten.Image]*ebiten.Image             // E1 紅色剪影近似快取；不是 raw DAC 脈衝本身
	dim                                 *ebiten.Image                               // 全螢幕暗化/底板共用(回合橫幅、單位面板)
	figMeta                             map[int][][2]int                            // FIGANI 每幀內嵌絕對螢幕座標 (dx,dy)@320(doc06;動畫走位全靠它)
	font                                *Font                                       // 原版點陣中文字型(doc 08)
	fontScale                           float64                                     // 玩家選的字級倍率(F7;settings.go fontScales)
	localeID                            string                                      // 全域語系設定；不寫入戰役存檔
	localeCatalog                       *localization.Catalog                       // 已完整驗證的官方語言包
	localeContent                       *localization.ContentCatalog                // 已完整驗證的全量玩家內容目錄
	localeEntities                      *localization.EntityCatalog                 // 已按遊戲 ID 正規化的實體名稱
	sourceBattleEntities                *localization.EntityCatalog                 // protect 使用來源姓名，不受顯示語系影響
	modernStoryPortraits                *modernStoryPortraitSet                     // 顯式 FD2_THEME 候選；缺 speaker 時整頁拒絕
	modernThemeCache                    *modernStoryPortraitSet                     // 同一程序內已通過預檢的完整素材
	modernThemeLoading                  *modernThemeLoad                            // 第一次切到 HD 的背景載入；nil 表示沒有進行中的載入
	modernThemeLoader                   func() (*modernStoryPortraitSet, error)     // 測試替換用；nil 時用 loadPlayerModernTheme
	nativeDialogueModernPortrait        *modernStoryPortraitFrame                   // 目前對話拍的靜態閉嘴真彩色層
	modernHDOverlay                     *modernHDOverlay                            // 本次Draw實際呈現的高解析頭像
	modernHDScene                       *modernFacilitySceneOverlay
	preparationRosterHD                 *modernPreparationRoster
	facilityRosterHD                    *modernFacilityRoster
	prepStatusHD                        *modernHDPreparationStatus
	prepCountsHD                        *modernHDPreparationCounts
	prepCursorHD                        *modernPreparationCursor
	prepNativeCursorUnitHD              *modernPreparationNativeCursorUnit
	modernHDPanelPortraits              []*modernHDOverlay
	playerThemeRequested                bool
	playerInterfaceRequested            bool
	interfaceMode                       string
	playerSpeed                         int
	playerBattleSpeed                   int
	goldActionFrames                    map[goldActionKey]*ebiten.Image
	playerHDQuality                     hdTextureQuality
	playerClock                         playerGameClock
	playerSpeedRequested                bool
	playerFontRequested                 bool
	playerFullscreenRequested           bool
	playerPosterCycleRequested          bool
	playerViewportLeft                  int
	playerOverlayBlock                  image.Rectangle
	nativeMapPresented                  bool
	nativeInterfaceHUD                  *modernHDMapHUDPanel
	nativeInterfaceHUDVisible           bool
	playerLocaleRequested               bool
	playerToolbarTouchBlocked           bool
	playerViewportTop                   int
	nativeCommand30SavedCursor          *battle.Cell
	modernHDText                        *modernHDTextFrame
	nativeDialogueArrowTicks            int

	nativeChapterRestore *campaign.NativeChapterSlotRestorePlan // 四槽 LOAD 的已驗證戰間狀態；未知 raw bytes 僅保存、不猜接

	storyNativeMapView    battle.NativeMapViewState // LOADCH 後原版六個視圖全域的場景專用載體；不冒充 battle.State
	hasStoryNativeMapView bool                      // 僅在已證實的 LOADCH 視圖重設與 pan 步進後有效
	storyNativeMapSource  *battle.State             // LOADCH 的完整 renderer source；只在 caller 要求原生對話時 materialize
	storyNativeMapState   *battle.State             // LOADCH 場景的 indexed terrain/unit timing 載體；不含戰鬥規則或可見 HUD

	// actionOverlayBlink 保存 sub_17898 直接讀寫的 [0x53c13]／[0x53c17]：
	// 穩態重繪時選中格每四個 BIOS tick 在 base 與 base+1 之間閃爍。
	actionOverlayBlink fdother.ActionOverlaySelectionBlink

	nativeConfirmationMouth      dato.ConfirmationMouthState
	nativeConfirmationMouthOwner any
	nativeConfirmationMouthRNG   *rand.Rand

	// nativeDialogueHDMasks 是 HD 世界上只保留原生對白實際寫入像素的遮罩；nil 時沿用完整原生幀。
	nativeDialogueHDMasks *modernHDStoryDialogueMasks
}

// atkAnim 是重製端 E1 全螢幕戰鬥演出；土台、角色、斬擊弧與血條使用
// 已接資源與幾何，但命中 DAC、逐幀調色盤及完整原版 owner 尚未達 E2。
type atkAnim struct {
	atkFig, defFig   int    // 攻方(右土台)/ 守方(左)FIGANI
	atkName, defName string // 名字(資訊條)
	atkHP, atkMax    int
	atkMP, atkMaxMP  int
	defMP, defMaxMP  int
	atkLV, defLV     int
	defHP0, defHP1   int // 守方攻擊前/後 HP(impact 抽乾動畫)
	defMax           int
	timer, total     int
	// accumMillis 是還沒換成顯示 tick 的毫秒。一個顯示 tick 是「一個 BIOS
	// tick ÷ fpt」，不是一個 60 Hz 畫格；見 Update 裡的推進段。
	accumMillis     float64
	fpt             int                      // 播放速度(tick/幀;FD2_BATTLE_FPT 可調)
	atkOwn          bool                     // 攻方是否我方(狀態欄按陣營:我方欄右上/敵方欄左下)
	terrain         int                      // 攻擊格地形索引(戰鬥背景 = 戰場地形,跟 FDFIELD 戰場資料有關)
	figaniTimeline  *figani.DisplayScheduler // 已證實 FIGANI 幀延遲；不承載命中／傷害語意
	nativeImpactRaw *nativeImpactDACInput    // 尚未接線；缺 raw provenance 時保持 nil
	nativeScene     *nativePhysicalScene     // 正常物理入口的 BG／TAI；反擊不重選
	frameIndex      int                      // 目前已呈現的 FIGANI 幀
	bodyTicks       int                      // 幀本體的精確延遲總長，尾段停格另計
	// counter 是反擊那一段。原版一次攻擊的兩次結算共用一段演出（`sub_29164` 只
	// 滑入一次，`sub_2939D` 跑兩次，第二次攻守對調），所以這裡不另起一段演出，
	// 而是在主攻段跑完時就地換上第二段的資源與資訊條。nil 表示沒有反擊。
	counter *atkStage
	after   func() // 原版 action handler 完成後才進 selector1；不得在演出前提交
}

// atkStage 是一段交鋒要換上的東西。欄位刻意只有「會變的那些」——資訊條的名字、
// 等級與 MP 由 atkAnim 自己對調，不必再存一份。
type atkStage struct {
	atkFig, defFig   int // 這一段的攻方動作資源與守方待機資源
	timeline         *figani.DisplayScheduler
	bodyTicks, total int
	defHP0, defHP1   int // 這一段守方（＝上一段的攻方）的 HP 變化
	defMax           int
}

// nativeImpactDACInput 只保存原版 0x2939d 命中分支仍可回查的 raw 條件。
// rawOutput20/rawOutput1C 對應 0x29f72 輸出暫存的 stack local 位移；它們不是
// 暴擊、狀態或其他高階語意名稱。正式 renderer 尚未取得這組來源，故指標為 nil。
type nativeImpactDACInput struct {
	frameFlag          byte
	damageStepComplete bool
	rawOutput20        bool
	rawOutput1C        bool
}

func nativeImpactDACAllowed(raw *nativeImpactDACInput) bool {
	return raw != nil && raw.frameFlag == 1 && raw.damageStepComplete &&
		(raw.rawOutput20 || raw.rawOutput1C)
}

// storyWalkJob 場景走位動畫(doc46 §5.3):cutscene 固定路徑位移,非玩家可控,重用
// battle.Unit.OffX/OffY/Dir 插值(同行軍/移動動畫的畫法),完成時呼叫 then(可為 nil)。
type storyWalkJob struct {
	actor        int // g.storyActors 索引
	fromX, fromY int
	toX, toY     int
	t, frames    int
	finalDir     int // 走完後面向(-1=保留走位末向;>=0=設定,如進場走位面向 actor 目標 dir)
	scrollFollow bool
	fromCamY     float64 // 0x13185 專用：超過原版 screen-row 安全帶後與 actor 同速捲圖
	scrollFree   int     // actor 可先上移而不捲圖的格數（screenY-1）
	then         func()
}

// storyFade 場景淡出/淡入轉場(doc46 §5.2):story 節點換場時不硬切。out=true 淡出(變黑)、
// false 淡入(轉亮);走完(不分 out/in)觸發 then(可為 nil;beat fade 靠它接回下一拍)。
type storyFade struct {
	out   bool
	t     int
	total int
	then  func()
}

// transitionRevealJob owns native 0x24B4D's two proven row-shifted indexed
// viewports. The address-specific constructor validates and prepares every
// buffer before this blocking job can become visible.
type transitionRevealJob struct {
	hdSource  *modernHDRowShakeSource
	hdFrames  []*modernHDMapFrame
	hdTheme   *modernStoryPortraitSet
	work      []byte
	frames    [2][]byte
	palette   color.Palette
	index     int
	remaining int
	ticks     int
	delay     int
	drawn     bool
	then      func()
	rollback  func()
}

// storyFadeFrames 淡出/淡入各自幀數(60fps;doc46 要求 0.5–1s,先做快版 0.6s,實測後可調)。
const storyFadeFrames = 36

// camPanJob beat「pan」原語。tileStep 精確重現 0x135dd：先 X 後 Y、每 tick
// 移一個 tile 並 redraw；舊 authored scenes 保留 frames 線性內插相容模式。
type camPanJob struct {
	fromX, fromY float64
	toX, toY     float64
	t, frames    int
	tileStep     bool
	then         func()
}

// battleEventRun preserves the authored order of on-turn battle actions.
// It deliberately does not reuse campaign beats: finishing a battle event
// must finish the turn, never advance the campaign node.
type battleEventRun struct {
	actions []battle.Action
	index   int
	then    func()
}

// focusUnitJob 保留 0x12cea 的阻塞移動目標。原版每輪只移動一格，X 到位後才移 Y；
// 游標接近 13×8 視窗邊緣時才推進 map origin，並非直接把目標置中。
type focusUnitJob struct {
	targetX, targetY int
	then             func()
	nativeView       bool
	started          bool // 0x12CEA 開頭的 0x11CAC(0) 已經做過
	unitPresent      *nativeUnitPresentJob
}

// actPoseJob 承接 beat「act」。acting 非空時按原版 0x1366a 規則播放：正常 frame
// (bit7=0)的每一 Beat 都走一格、每格 7 個內插 tick；special frame(bit7=1)原地停留。
// poses/frames 則保留給尚未轉錄的舊場景作原地姿態相容。
type actPoseJob struct {
	actor  int
	poses  []int
	frames int
	t, idx int
	acting []campaign.ActingFrame
	frame  int
	beat   int
	tick   int
	then   func()
}

// 原版 acting 的格線動作以 BIOS 約 18.2065 Hz 的來源拍等待；Ebiten 預設
// 60 Hz Update 只負責跨平台投影，不可把一次 Update 當成一次原版來源拍。
// 這是硬體規格近似，不宣稱 DOS PIT wall-clock 逐週期一致。
const actingSourceTicksPerUpdate = (1193182.0 / 65536.0) / 60.0

// startFadeTransition 淡出 storyFadeFrames 幀 → 執行 action(通常是 Advance+enterNode 或
// 換擺位)→ 淡入 storyFadeFrames 幀。
func (g *Game) startFadeTransition(action func()) {
	g.fade = &storyFade{out: true, total: storyFadeFrames, then: func() {
		action()
		g.fade = &storyFade{out: false, total: storyFadeFrames}
	}}
}

// advanceStoryNode 對白播完離開 story 節點:若節點設 ExitWalk(s),先讓對應 actor(可多人,
// 使用者回饋 #A:草地小徑幕結尾索爾+亞雷斯一起走離)全部走完一段路(doc46 §5.3)再淡出換場;
// 否則直接淡出換場。多個 exit walk 共用同一個「全部走完才轉場」計數器,不是走完第一個就轉場。
func (g *Game) advanceStoryNode(n *campaign.Node) {
	doAdvance := func() {
		g.startFadeTransition(func() {
			g.camp.Advance("")
			g.enterNode()
		})
	}
	var walks []campaign.ActorWalk
	if n.ExitWalk != nil {
		walks = append(walks, *n.ExitWalk)
	}
	walks = append(walks, n.ExitWalks...)
	if len(walks) == 0 {
		doAdvance()
		return
	}
	remaining := len(walks)
	onDone := func() {
		remaining--
		if remaining == 0 {
			doAdvance()
		}
	}
	for _, ew := range walks {
		for i := range g.storyActors {
			if g.storyActors[i].Fig == ew.Fig {
				u := &g.storyActors[i]
				finalDir := -1 // 預設保留走位末段方向;ew.Dir 指定則覆蓋(如索爾走到亞雷斯旁定住面右)
				if ew.Dir != nil {
					finalDir = *ew.Dir
				}
				g.storyWalks = append(g.storyWalks, &storyWalkJob{
					actor: i, fromX: u.X, fromY: u.Y,
					toX: ew.ToX, toY: ew.ToY,
					frames: ew.Frames, finalDir: finalDir, then: onDone,
				})
				break
			}
		}
	}
}

// stepStoryWalks 逐幀推進場景走位動畫佇列,完成的 job 更新最終座標、呼叫 then 後移除。
// 走位沿格線(先長軸後短軸,不斜切)——原版單位走位以戰場格為單位軸向移動
// (使用者回饋 2026-07-04 #4:「走路沒照著格子走」=舊版起訖點直線內插會斜切格線)。
func (g *Game) stepStoryWalks() {
	if len(g.storyWalks) == 0 {
		return
	}
	sgn := func(v int) float64 {
		if v > 0 {
			return 1
		} else if v < 0 {
			return -1
		}
		return 0
	}
	absi := func(v int) int {
		if v < 0 {
			return -v
		}
		return v
	}
	live := g.storyWalks[:0]
	for _, w := range g.storyWalks {
		w.t++
		frac := float64(w.t) / float64(w.frames)
		if frac > 1 {
			frac = 1
		}
		u := &g.storyActors[w.actor]
		dx, dy := w.toX-w.fromX, w.toY-w.fromY
		adx, ady := absi(dx), absi(dy)
		total := adx + ady // 曼哈頓距離(格)
		if total == 0 {
			total = 1
		}
		dist := frac * float64(total) // 已走格數(含小數)
		var cx, cy float64            // 相對起點的位移(格)
		if adx >= ady {               // 先走長軸,再走短軸(格線行走)
			if dist <= float64(adx) {
				cx, cy = dist*sgn(dx), 0
				u.SetMapPose(dirToward(0, 0, dx, 0))
			} else {
				cx, cy = float64(dx), (dist-float64(adx))*sgn(dy)
				u.SetMapPose(dirToward(0, 0, 0, dy))
			}
		} else {
			if dist <= float64(ady) {
				cx, cy = 0, dist*sgn(dy)
				u.SetMapPose(dirToward(0, 0, 0, dy))
			} else {
				cx, cy = (dist-float64(ady))*sgn(dx), float64(dy)
				u.SetMapPose(dirToward(0, 0, dx, 0))
			}
		}
		u.X, u.Y = w.toX, w.toY // 掛在終點格,Off 為「當前位置-終點」(同 walkAnim 慣例)
		u.OffX = (float64(w.fromX) + cx - float64(w.toX)) * float64(g.m.TileW)
		u.OffY = (float64(w.fromY) + cy - float64(w.toY)) * float64(g.m.TileH)
		if w.scrollFollow {
			scrollDist := dist - float64(w.scrollFree)
			if scrollDist < 0 {
				scrollDist = 0
			}
			g.camY = w.fromCamY - scrollDist*float64(g.m.TileH)
			clamp(&g.camY, 0, float64(g.m.H*g.m.TileH-logicalH/storyZoom))
		}
		if w.t >= w.frames {
			u.OffX, u.OffY = 0, 0
			// 0x13185 與後續 0x15F84 共用同一組相機全域。scroll_step
			// 完成後必須先發布最後一格 view，再讓 dialog 預建 indexed
			// 背景；否則畫面會錯用 STEP 前的 LOADCH/PAN snapshot。
			if w.scrollFollow && !g.syncStoryNativeMapScrollView(w) {
				g.storyWalks = nil
				return
			}
			if w.finalDir >= 0 { // 走完面向目標(如 Ares 走到索爾旁面向他),不停在走位末段的短軸方向
				u.SetMapPose(w.finalDir)
			}
			// 完成的故事行走必須同步原生 +0/+1/+3/+4；不能依靠下一次
			// 繪圖快取重建補座標，因為重新建構同時會錯誤清掉既有方向。
			u.SetMapPlacement(u.X, u.Y, u.Dir)
			if g.cutsceneLog { // FD2_CUTSCENE_LOG:印走位完成(誰、從哪到哪、末向),對原版走位比對
				fmt.Fprintf(os.Stderr, "[cutscene] walk done: %s (%d,%d)->(%d,%d) dir=%d\n",
					figName(u.Fig), w.fromX, w.fromY, w.toX, w.toY, u.Dir)
			}
			if w.then != nil {
				w.then()
			}
			continue // 不放回 live,即移除
		}
		live = append(live, w)
	}
	g.storyWalks = live
}

// stepFade 逐幀推進場景淡出/淡入(storyFade,doc46 §5.2):走完(不分 out/in)呼叫 then;
// g.fade 為空時內部直接返回(同 stepStoryWalks/stepActJob/stepCamPan 慣例)。
func (g *Game) stepFade() {
	if g.fade == nil {
		return
	}
	g.fade.t++
	if g.fade.t >= g.fade.total {
		cb := g.fade.then
		g.fade = nil
		if cb != nil {
			cb()
		}
	}
}

func (g *Game) stepTransitionReveal() {
	job := g.transitionReveal
	if job == nil {
		return
	}
	if !job.drawn {
		return
	}
	if job.ticks > 0 {
		job.ticks--
		return
	}
	job.remaining--
	if job.remaining <= 0 {
		job.rollback = nil
		g.transitionReveal = nil
		if job.then != nil {
			job.then()
		}
		return
	}
	job.index ^= 1
	g.nativeMapVGA = append(g.nativeMapVGA[:0], job.frames[job.index]...)
	job.drawn = false
	// The current tick already presents one frame; wait only the remaining
	// delay ticks so a 20ms native delay maps to one 60Hz update, not two.
	job.ticks = job.delay - 1
	if job.ticks < 0 {
		job.ticks = 0
	}
}

// syncStoryNativeMapPanView 發布 0x135DD（劇情 pan）走完之後的六個視圖全域。
// 0x135DD 的迴圈對每一格同時寫鏡頭與絕對游標：X 先走完再走 Y，
// 每格一次 0x11CAC(0) 重繪，可見游標整段不寫。
//
//	0x13606 dec [0x53AB1] / 0x1360C dec [0x53AA9]   ; 游標與鏡頭同減
//	0x13614 inc [0x53AB1] / 0x1361A inc [0x53AA9]   ; 同加
//	0x1363F/0x13645、0x1364D/0x13653                ; Y 軸同一對
//
// 因此游標的位移量就是鏡頭的位移量，不是由 camera + visible 反推——後者只有
// 在恆等式成立時才碰巧一致；游標的位移要照 0x135DD 自己的寫法算。
// 收據：docs/data/ui-traces/fd2-story-pan-cursor-20260909.json。
func (g *Game) syncStoryNativeMapPanView() bool {
	return g.publishStoryNativeMapView(func(view battle.NativeMapViewState) (battle.NativeMapViewState, bool) {
		cameraX, cameraY := int(g.camX)/g.m.TileW, int(g.camY)/g.m.TileH
		view.CursorX += cameraX - view.CameraX
		view.CursorY += cameraY - view.CameraY
		view.CameraX, view.CameraY = cameraX, cameraY
		return view, true
	})
}

// syncStoryNativeMapScrollView 發布 0x13185（劇情走行捲動）整段走完之後的視圖。
//
// 0x13185 家族一格寫一次：絕對游標一定跟著走行單位動一格，另外二選一——單位
// 還在安全帶內（`unitY - camY >= 2`，或鏡頭已到邊界）就動可見游標，否則捲鏡頭
// 一格。三者的關係不是 `cursor = camera + visible` 反推得出來的：ch00_pre 的
// 15 格捲動在原版走完之後是 camera_y 34→20、cursor_y 34→19、visible_y 0→-1
// （收據 docs/data/ui-traces/fd2-story-pan-cursor-20260909.json，抓幀邊界在
// 0x11CAC，整段捲動一次都沒進去，所以只取得端點），反推會少算第一格那次
// 可見游標位移，把游標停在 20。
//
// 因此這裡逐格套用同一條規則（battle.AdvanceNativeMapWalkStepViewState），
// 再核對逐格算出來的鏡頭與插值走完的鏡頭一致；不一致就失敗即關閉，不從兩個
// 答案裡挑一個。
func (g *Game) syncStoryNativeMapScrollView(w *storyWalkJob) bool {
	if g == nil || w == nil {
		return true
	}
	dx, dy := w.toX-w.fromX, w.toY-w.fromY
	if (dx != 0 && dy != 0) || (dx == 0 && dy == 0) {
		g.loadErr = fmt.Sprintf(
			"native story map view: 走行捲動只支援單軸整段，(%d,%d)→(%d,%d)",
			w.fromX, w.fromY, w.toX, w.toY)
		return false
	}
	stepX, stepY := sgnInt(dx), sgnInt(dy)
	return g.publishStoryNativeMapView(func(view battle.NativeMapViewState) (battle.NativeMapViewState, bool) {
		x, y := w.fromX, w.fromY
		for x != w.toX || y != w.toY {
			next, ok := battle.AdvanceNativeMapWalkStepViewState(
				view, g.m.W, g.m.H, x, y, stepX, stepY)
			if !ok {
				g.loadErr = fmt.Sprintf(
					"native story map view: 走行捲動第 (%d,%d) 格的視圖更新被拒絕", x, y)
				return view, false
			}
			view = next
			x, y = x+stepX, y+stepY
		}
		cameraX, cameraY := int(g.camX)/g.m.TileW, int(g.camY)/g.m.TileH
		if view.CameraX != cameraX || view.CameraY != cameraY {
			g.loadErr = fmt.Sprintf(
				"native story map view: 逐格鏡頭 (%d,%d) 與插值鏡頭 (%d,%d) 不一致",
				view.CameraX, view.CameraY, cameraX, cameraY)
			return view, false
		}
		return view, true
	})
}

func sgnInt(v int) int {
	switch {
	case v > 0:
		return 1
	case v < 0:
		return -1
	}
	return 0
}

// publishStoryNativeMapView 是劇情／戰鬥事件共用的視圖發布邊界：取出目前追蹤
// 的六個全域，交給 advance 依各自的原版家族算出新值，再原子地發布。
func (g *Game) publishStoryNativeMapView(
	advance func(battle.NativeMapViewState) (battle.NativeMapViewState, bool),
) bool {
	if g == nil {
		return true
	}
	ch28Continuity := g.ch28HandlerNativeMapViewContinuity()
	ownedBattleEvent := g.battleEvent != nil
	hasBattleView := (ch28Continuity || ownedBattleEvent) && g.st != nil && g.st.HasNativeMapViewState
	if !g.hasStoryNativeMapView && !hasBattleView {
		return true
	}
	if g.m == nil || g.m.TileW <= 0 || g.m.TileH <= 0 || g.m.W <= 0 || g.m.H <= 0 ||
		int(g.camX)%g.m.TileW != 0 || int(g.camY)%g.m.TileH != 0 ||
		g.camX != float64(int(g.camX)) || g.camY != float64(int(g.camY)) {
		g.loadErr = "native story map view: pan camera is not tile-aligned"
		return false
	}
	view := g.storyNativeMapView
	if !g.hasStoryNativeMapView {
		view = g.st.NativeMapViewState
	}
	view, ok := advance(view)
	if !ok {
		return false
	}
	carrier := &battle.State{W: g.m.W, H: g.m.H}
	if err := carrier.MaterializeNativeMapViewState(view); err != nil {
		g.loadErr = "native story map view: " + err.Error()
		return false
	}
	if g.hasStoryNativeMapView {
		g.storyNativeMapView = carrier.NativeMapViewState
		if g.camp != nil && g.camp.NodeID() == "postbattle_ch23_persist" && g.st != nil && g.st.HasNativeMapViewState {
			g.st.NativeMapViewState = carrier.NativeMapViewState
		}
	} else {
		g.st.NativeMapViewState = carrier.NativeMapViewState
	}
	// The original uses the same absolute cursor globals throughout the
	// handler. Keep the generic renderer cursor aligned with that typed carrier
	// so a following 0x12D7B focus starts from the post-pan position.
	if ch28Continuity || ownedBattleEvent || (g.camp != nil && g.camp.NodeID() == "story_ch24") {
		g.curX, g.curY = view.CursorX, view.CursorY
	}
	return true
}

// ch28HandlerNativeMapViewContinuity is deliberately caller-specific. Raw
// ch28 pre/post share the six native view globals across the remake's
// artificial cutscene/battle node boundary. Battle turn-event staging owns a
// separate private snapshot and must not be mutated by this bridge.
func (g *Game) ch28HandlerNativeMapViewContinuity() bool {
	if g == nil {
		return false
	}
	if g.camp == nil {
		return g.handlerChapter == 28 // narrow unit fixture
	}
	id := g.camp.NodeID()
	return id == "story_ch29" || id == "postbattle_ch29_persist"
}

// syncStoryNativeMapFocusView mirrors the six globals after one 0x12CEA
// focus step. Unlike 0x135DD, focus updates absolute and visible cursor while
// moving the camera only when the native safe band is crossed.
func (g *Game) syncStoryNativeMapFocusView(visibleX, visibleY int) bool {
	if g == nil {
		return true
	}
	ownedByNativeWrapper := g.focusJob != nil && g.focusJob.nativeView
	if !g.ch28HandlerNativeMapViewContinuity() && !ownedByNativeWrapper {
		return true
	}
	hasBattleView := g.st != nil && g.st.HasNativeMapViewState
	if !g.hasStoryNativeMapView && !hasBattleView {
		return true
	}
	if g.m == nil || g.m.TileW <= 0 || g.m.TileH <= 0 ||
		int(g.camX)%g.m.TileW != 0 || int(g.camY)%g.m.TileH != 0 ||
		g.camX != float64(int(g.camX)) || g.camY != float64(int(g.camY)) {
		g.loadErr = "native story map view: focus camera is not tile-aligned"
		return false
	}
	originX, originY := int(g.camX)/g.m.TileW, int(g.camY)/g.m.TileH
	view := battle.NativeMapViewState{
		CameraX: originX, CameraY: originY,
		CursorX: g.curX, CursorY: g.curY,
		VisibleCursorX: visibleX, VisibleCursorY: visibleY,
	}
	carrier := &battle.State{W: g.m.W, H: g.m.H}
	if err := carrier.MaterializeNativeMapViewState(view); err != nil {
		g.loadErr = "native story map view: " + err.Error()
		return false
	}
	if g.hasStoryNativeMapView {
		g.storyNativeMapView = carrier.NativeMapViewState
		if g.camp != nil && g.camp.NodeID() == "postbattle_ch23_persist" && g.st != nil && g.st.HasNativeMapViewState {
			g.st.NativeMapViewState = carrier.NativeMapViewState
		}
	} else {
		g.st.NativeMapViewState = carrier.NativeMapViewState
	}
	return true
}

// stepCamPan 逐幀推進 beat「pan」鏡頭位移；原版模式逐 tile、X-first，
// 相容模式線性內插。走完清除 job 並接下一拍。
func (g *Game) stepCamPan() {
	j := g.camPan
	if j == nil {
		return
	}
	if j.tileStep {
		step := func(current, target float64, tile int) float64 {
			if current < target {
				current += float64(tile)
				if current > target {
					current = target
				}
			} else if current > target {
				current -= float64(tile)
				if current < target {
					current = target
				}
			}
			return current
		}
		if g.camX != j.toX {
			g.camX = step(g.camX, j.toX, g.m.TileW)
		} else if g.camY != j.toY {
			g.camY = step(g.camY, j.toY, g.m.TileH)
		}
		if !g.syncStoryNativeMapPanView() {
			g.camPan = nil
			return
		}
		if g.camX == j.toX && g.camY == j.toY {
			g.camPan = nil
			if j.then != nil {
				j.then()
			}
		}
		return
	}
	j.t++
	frac := float64(j.t) / float64(j.frames)
	if frac > 1 {
		frac = 1
	}
	g.camX = j.fromX + (j.toX-j.fromX)*frac
	g.camY = j.fromY + (j.toY-j.fromY)*frac
	if j.t >= j.frames {
		g.camPan = nil
		// 相容插值仍須在整格終點交接同一組原生視圖；後續對話聚焦
		// 不可混用新鏡頭與插值前的視窗游標。中途的非整格不發布。
		if !g.syncStoryNativeMapPanView() {
			return
		}
		if j.then != nil {
			j.then()
		}
	}
}

// nativeMapFocusVisibleSeed 是「完全沒有已追蹤可見游標」時的重製端後備值：
// 把 cursor - camera 夾回 13×8 視窗。原版永遠有一份可見游標可以沿用，這裡只
// 是不讓直接進場的 renderer 因為缺少那份狀態而產生視窗外的座標。
func nativeMapFocusVisibleSeed(x, y int) (int, int) {
	clamp := func(v, limit int) int {
		if v < 0 {
			return 0
		}
		if v >= limit {
			return limit - 1
		}
		return v
	}
	return clamp(x, 13), clamp(y, 8)
}

// stepFocusUnit 逐格重現 0x12cea 與 0x11b48/0x11b9b/0x11bfa/0x11c59。
// 原版視窗游標的安全帶為 X=2..10、Y=2..5；超出安全帶後，能捲圖時保持
// screen cursor 不動並移動 map origin，碰地圖邊界時才讓 screen cursor 靠邊。
func (g *Game) stepFocusUnit() {
	j := g.focusJob
	if j == nil || g.m == nil || g.m.TileW <= 0 || g.m.TileH <= 0 {
		return
	}
	// 戰場視圖上的聚焦（0x13FD4 原地回復的 0x12D7B 等）與 AI 聚焦是同一支 0x12CEA：開頭重繪
	// 一次，逐步照游標鍵處理器的重繪規則；故事視圖另有自己的 HUD，不動戰場的 anchor。
	battleView := j.nativeView && !g.hasStoryNativeMapView && g.st != nil && g.st.HasNativeMapViewState
	storyView := j.nativeView && g.nativeCh12StoryFocus()
	if !j.started {
		j.started = true
		if battleView {
			if battle.NativeFocusTraceHook != nil {
				battle.NativeFocusTraceHook(j.targetX, j.targetY, g.st.NativeMapViewState)
			}
			g.redrawNativeMapHUD()
		}
		if storyView {
			if err := g.composeNativeStoryMapFrame(); err != nil {
				g.loadErr = "native story focus: " + err.Error()
				g.focusJob = nil
				return
			}
		}
	}
	var stepBefore battle.NativeMapViewState
	if battleView {
		stepBefore = g.st.NativeMapViewState
	} else if storyView {
		stepBefore = g.storyNativeMapView
	}
	finish := func() {
		g.focusJob = nil
		if j.then != nil {
			j.then()
			// 有明確 continuation 的 native wrapper 自行接管下一階段。
		} else if g.camp != nil {
			// 一般 focus beat 由 campaign 擁有者接下一拍；direct-entry
			// renderer／證據測試不會因此偽造戰役進度。
			g.beatAdvance()
		}
	}
	originX, originY := int(g.camX)/g.m.TileW, int(g.camY)/g.m.TileH
	// 可見游標一律沿用已追蹤的值。原版沒有任何一處由 cursor - camera 重算它
	// （寫入端清單見 docs/data/ida/fd2_visible_cursor_writers_ida.txt），鏡頭
	// 一旦捲過游標，減法就會給出負值，而那是視窗外的無效格。
	screenX, screenY := nativeMapFocusVisibleSeed(g.curX-originX, g.curY-originY)
	if g.hasStoryNativeMapView {
		screenX, screenY = g.storyNativeMapView.VisibleCursorX, g.storyNativeMapView.VisibleCursorY
	} else if g.st != nil && g.st.HasNativeMapViewState {
		screenX, screenY = g.st.NativeMapViewState.VisibleCursorX, g.st.NativeMapViewState.VisibleCursorY
	}
	if g.curX == j.targetX && g.curY == j.targetY {
		if !g.syncStoryNativeMapFocusView(screenX, screenY) {
			g.focusJob = nil
			return
		}
		finish()
		return
	}
	maxOriginX, maxOriginY := g.m.W-13, g.m.H-8
	if maxOriginX < 0 {
		maxOriginX = 0
	}
	if maxOriginY < 0 {
		maxOriginY = 0
	}
	switch {
	case g.curX > j.targetX:
		g.curX--
		if screenX < 2 && originX > 0 {
			originX--
		} else {
			screenX--
		}
	case g.curX < j.targetX:
		g.curX++
		if screenX > 10 && originX < maxOriginX {
			originX++
		} else {
			screenX++
		}
	case g.curY > j.targetY:
		g.curY--
		if screenY < 2 && originY > 0 {
			originY--
		} else {
			screenY--
		}
	case g.curY < j.targetY:
		g.curY++
		if screenY > 5 && originY < maxOriginY {
			originY++
		} else {
			screenY++
		}
	}
	g.camX, g.camY = float64(originX*g.m.TileW), float64(originY*g.m.TileH)
	if !g.syncStoryNativeMapFocusView(screenX, screenY) {
		g.focusJob = nil
		return
	}
	if battleView {
		g.nativeCursorStepHUD(stepBefore, g.st.NativeMapViewState)
	}
	if storyView && g.storyNativeMapState.NativeMapCursorStepRedraws(stepBefore, g.storyNativeMapView) {
		if err := g.composeNativeStoryMapFrame(); err != nil {
			g.loadErr = "native story focus step: " + err.Error()
			g.focusJob = nil
			return
		}
	}
	if g.curX == j.targetX && g.curY == j.targetY {
		finish()
	}
}

// finishActJob 清除 acting job 後接下一個 beat。
func (g *Game) finishActJob(j *actPoseJob) {
	g.actJob = nil
	if j.then != nil {
		j.then()
	}
}

// actingActor resolves decoded acting against the original FDFIELD roster
// slot first.  Fig is deliberately only a legacy authored-scene fallback:
// using it for decoded frames would move the first matching guard when the
// original bytecode targeted a different same-Fig guard.
func (g *Game) actingActor(target campaign.ActingUnit) *battle.Unit {
	if target.Slot != nil {
		slot := *target.Slot
		if g.st != nil {
			if slot >= 0 && slot < len(g.st.Units) {
				return g.st.Units[slot]
			}
			return nil
		}
		if slot >= 0 && slot < len(g.storyActors) {
			return &g.storyActors[slot]
		}
		return nil
	}
	fig := target.Fig
	for i := range g.storyActors {
		if g.storyActors[i].Fig == fig {
			return &g.storyActors[i]
		}
	}
	return nil
}

// nativeRuntimeRecordCapacity 是原版 runtime 記錄表的配置筆數（[0x53A45] 之後 96×0x50
// bytes）；[0x53BEB] 是已物化筆數，兩者不同。
const nativeRuntimeRecordCapacity = 96

func (g *Game) handlerUnitCount() int {
	if g.st != nil {
		return len(g.st.Units)
	}
	return len(g.storyActors)
}

// handlerRuntimeSlotCount preserves LOADCH's raw FDFIELD count before later
// SPAWN beats append records to the scene actor array.  A runtime_context beat
// therefore validates the original load context, not only the currently
// visible/materialized actors.
func (g *Game) handlerRuntimeSlotCount() int {
	if g.st != nil {
		return len(g.st.Units)
	}
	if g.storyRoster != nil {
		return len(g.storyRoster)
	}
	return len(g.storyActors)
}

func (g *Game) handlerUnitAt(slot int) *battle.Unit {
	if slot < 0 {
		return nil
	}
	if g.st != nil {
		if slot < len(g.st.Units) {
			return g.st.Units[slot]
		}
		return nil
	}
	if slot < len(g.storyActors) {
		return &g.storyActors[slot]
	}
	return nil
}

// beginActingFrame 設定目前 frame 的姿態。呼叫端保證 j.frame 有效。
func (g *Game) beginActingFrame(j *actPoseJob) {
	j.beat, j.tick = 0, 0
	for _, au := range j.acting[j.frame].Units {
		if u := g.actingActor(au); u != nil {
			u.SetMapPose(au.Pose)
		}
	}
}

func actingDelta(pose int) (int, int) {
	switch pose {
	case 0:
		return 0, 1
	case 1:
		return -1, 0
	case 2:
		return 0, -1
	case 3:
		return 1, 0
	default:
		return 0, 0
	}
}

func (g *Game) nextActingFrame(j *actPoseJob) {
	j.frame++
	if j.frame >= len(j.acting) {
		g.finishActJob(j)
		return
	}
	g.beginActingFrame(j)
}

// stepOriginalActing 精確承接已破解的 acting frame 行為(doc50 §1.2)。
func (g *Game) stepOriginalActing(j *actPoseJob) {
	f := j.acting[j.frame]
	if f.Special && f.Beats == 0 {
		// Original bit7=1/low7=0 is not an empty terminator. 0x136d9..
		// 0x137c5 performs a terrain/unit composite bracketed by delay(1) and
		// delay(2), then redraws. Ebiten redraws continuously, so retain its
		// three-tick hold before advancing to preserve handler timing.
		// The native loop writes pose (+3) before every redraw even for this
		// zero-duration special frame.  Re-apply it here so a concurrent
		// actor update cannot leave the frame with a stale direction.
		for _, au := range f.Units {
			if u := g.actingActor(au); u != nil {
				u.SetMapPose(au.Pose)
			}
		}
		j.tick++
		if j.tick >= 3 {
			g.nextActingFrame(j)
		}
		return
	}
	if f.Beats <= 0 {
		g.nextActingFrame(j)
		return
	}
	if f.Special { // bit7=1：原地姿態，beat 為顯示節奏
		j.tick++
		if j.tick >= f.Beats {
			g.nextActingFrame(j)
		}
		return
	}

	// bit7=0：原版對每一格跑 tick=1..6，再在第 7 tick 寫入 X/Y。
	j.tick++
	frac := float64(j.tick) / 7
	for _, au := range f.Units {
		if u := g.actingActor(au); u != nil {
			dx, dy := actingDelta(au.Pose)
			u.OffX = float64(dx) * float64(g.m.TileW) * frac
			u.OffY = float64(dy) * float64(g.m.TileH) * frac
			if j.tick < 7 {
				u.SetNativeMapGridMotion(au.Pose, j.tick)
			}
		}
	}
	if j.tick < 7 {
		return
	}
	for _, au := range f.Units {
		if u := g.actingActor(au); u != nil {
			dx, dy := actingDelta(au.Pose)
			x, y := u.X+dx, u.Y+dy
			if !u.FinishNativeMapGridStep(au.Pose, x, y) {
				u.X, u.Y = x, y
				u.OffX, u.OffY = 0, 0
				u.SetMapPose(au.Pose)
			}
		}
	}
	j.tick = 0
	j.beat++
	if j.beat >= f.Beats {
		g.nextActingFrame(j)
	}
}

// stepActJob 逐幀推進原版 acting frame 或舊版姿態近似。
func (g *Game) stepActJob() {
	j := g.actJob
	if j == nil {
		return
	}
	if len(j.acting) > 0 {
		g.stepOriginalActing(j)
		return
	}
	u := &g.storyActors[j.actor]
	u.SetMapPose(j.poses[j.idx])
	j.t++
	if j.t >= j.frames {
		j.t = 0
		j.idx++
		if j.idx >= len(j.poses) {
			g.finishActJob(j)
		}
	}
}

func (g *Game) stepActJobAtUpdateRate() {
	if g.actJob == nil {
		g.actTickAccumulator = 0
		return
	}
	g.actTickAccumulator += actingSourceTicksPerUpdate
	if g.actTickAccumulator < 1 {
		return
	}
	g.actTickAccumulator--
	g.stepActJob()
}

// ── BeatRunner(doc50):cutscene 節點的過場原語序列引擎 ──────────────
// beats 是平面序列,一次只有一拍在跑(pan/walk/dialog/act/fade/delay 皆為阻塞拍,
// 完成後呼叫 beatAdvance 進下一拍;spawn/join/bgm 為非阻塞拍,beatStart 內直接連呼
// beatAdvance)。全部跑完後比照 story 節點收尾:先走 ExitWalk(s)、再淡出、Advance、enterNode
// (advanceStoryNode 已實作,直接重用,不重造輪子)。

// beatAdvance 進下一拍;序列跑完則走節點收尾流程。
func (g *Game) beatAdvance() {
	g.beatIdx++
	if g.beatIdx >= len(g.beats) {
		g.followWalk = false // 走位跟焦只在 walk 拍內有效,收尾(ExitWalk/淡出)一律鏡頭固定
		if n := g.camp.Node(); n != nil {
			g.advanceStoryNode(n)
		}
		return
	}
	g.beatStart(g.beats[g.beatIdx])
}

// fastForwardShotCampaign 只供 FD2_SHOT_FAST_FORWARD=1 的隔離畫面證據。
// 它仍從目前 campaign 節點執行既有 BeatRunner，逐一完成阻塞拍的「狀態副作用」；
// 不會在一般玩家路徑啟用，也不把不同節點或未證實的 handler 直接接成戰鬥。
// 對白／走位／姿態／鏡頭／淡出只略過可見時間，LOADCH、SPAWN、JOIN、SYNC、
// SET_CHAPTER 與原生資源驗證仍由 beatStart 真實執行。遇到未完成的原生 renderer
// 或無法辨識的阻塞狀態時立即失敗（fail-closed），避免產生看似正式的截圖。
func (g *Game) fastForwardShotCampaign() error {
	if g == nil || g.camp == nil {
		return errors.New("shot fast-forward requires campaign")
	}
	const maxSteps = 200000
	for step := 0; step < maxSteps; step++ {
		n := g.camp.Node()
		if n == nil || n.Type == "battle" {
			return nil
		}
		if n.Type != "story" && n.Type != "cutscene" {
			return fmt.Errorf("shot fast-forward reached non-battle node=%q type=%q", g.camp.Cur, n.Type)
		}
		if g.loadErr != "" {
			return fmt.Errorf("shot fast-forward stopped: %s", g.loadErr)
		}
		switch {
		case len(g.dialog) > 0:
			current := g.dialog[len(g.dialog)-1]
			if current.NativeDialogue != nil {
				// 原生對話現在具有開框、逐字、分頁與收框四個正式相位。
				// 快轉仍逐步呼叫相同的 progress 與 input owner；不可再用舊的
				// dlgAdvance 直接跳過逐字／收框，否則會永遠停在 progress=-1。
				g.dlgPhase, g.dlgT, g.dlgScrollT = 0, 0, 0
				if g.nativeDialogueClosingLive {
					g.stepNativeStoryDialogueProgress()
					continue
				}
				if g.dlgPage >= 0 && g.dlgPage < len(g.nativeDialogueProgressive) &&
					g.nativeDialogueProgress < len(g.nativeDialogueProgressive[g.dlgPage])-1 {
					g.stepNativeStoryDialogueProgress()
					continue
				}
				if !g.handleNativeStoryInput(n, nativeStoryInput{enter: true}) {
					return fmt.Errorf("shot fast-forward native dialogue input rejected at node=%q beat=%d", g.camp.Cur, g.beatIdx)
				}
				continue
			}
			// 逐頁、逐句重播 Enter 的狀態轉移；不可直接清空長句，否則
			// 截圖雖然前進，卻無法證明對白腳本與頁數已被消費。
			g.dlgScrollT = 0
			if g.dlgAdvance() && len(g.dialog) == 0 {
				g.dlgShown, g.dlgPhase, g.dlgT = dlgNone, 0, 0
				g.beatAdvance()
			}
		case g.storyWalks != nil && len(g.storyWalks) > 0:
			// 使用正式逐幀方法完成走位，保留格線終點、姿態與 callback。
			for ticks := 0; len(g.storyWalks) > 0 && ticks < maxSteps; ticks++ {
				g.stepStoryWalks()
			}
			if len(g.storyWalks) != 0 {
				return errors.New("shot fast-forward story walk exceeded step bound")
			}
		case g.actJob != nil:
			// acting frame 仍透過原本的 0x1366a 轉錄執行；只壓縮每格的
			// 7 tick 顯示等待，不改變最終座標／pose。
			for ticks := 0; g.actJob != nil && ticks < maxSteps; ticks++ {
				g.stepActJob()
			}
			if g.actJob != nil {
				return errors.New("shot fast-forward acting exceeded step bound")
			}
		case g.focusJob != nil:
			for ticks := 0; g.focusJob != nil && ticks < maxSteps; ticks++ {
				g.stepFocusUnit()
			}
			if g.focusJob != nil {
				return errors.New("shot fast-forward focus exceeded step bound")
			}
		case g.camPan != nil:
			// callback 會進入下一拍；先清 job 避免 callback 重入時被視為
			// 舊拍仍在執行。線性 pan 的終點就是 Beat payload 的終點。
			job := g.camPan
			g.camX, g.camY, g.camPan = job.toX, job.toY, nil
			if !g.syncStoryNativeMapPanView() {
				return fmt.Errorf("shot fast-forward camera view: %s", g.loadErr)
			}
			if job.then != nil {
				job.then()
			}
		case g.fade != nil:
			job := g.fade
			g.fade = nil
			if job.then != nil {
				job.then()
			}
		case g.transitionReveal != nil:
			for ticks := 0; g.transitionReveal != nil && ticks < maxSteps; ticks++ {
				g.transitionReveal.drawn = true
				g.transitionReveal.ticks = 0
				g.stepTransitionReveal()
			}
			if g.transitionReveal != nil {
				return errors.New("shot fast-forward native 0x24B4D exceeded step bound")
			}
		case g.nativePaletteRamp != nil:
			for ticks := 0; g.nativePaletteRamp != nil && ticks < maxSteps; ticks++ {
				// Draw() normally acknowledges the currently presented DAC step.
				g.nativePaletteRamp.drawn = true
				g.stepNativePaletteRamp()
			}
			if g.nativePaletteRamp != nil {
				return errors.New("shot fast-forward palette ramp exceeded step bound")
			}
		case g.nativePalettePulse != nil:
			for ticks := 0; g.nativePalettePulse != nil && ticks < maxSteps; ticks++ {
				g.nativePalettePulse.drawn = true
				g.nativePalettePulse.wait = 0
				g.stepNativePalettePulse()
			}
			if g.nativePalettePulse != nil {
				return errors.New("shot fast-forward native 0x35E5A exceeded step bound")
			}
		case g.spawnIntroTransition != nil:
			for ticks := 0; g.spawnIntroTransition != nil && ticks < maxSteps; ticks++ {
				// Each pass still goes through the real stepper and preserves its
				// sound callback; only the visual present acknowledgement is synthetic.
				g.spawnIntroTransition.drawn = true
				g.stepNativeSpawnIntro()
			}
			if g.spawnIntroTransition != nil {
				return errors.New("shot fast-forward spawn intro exceeded step bound")
			}
		case g.indexedTransition != nil:
			for ticks := 0; g.indexedTransition != nil && ticks < maxSteps; ticks++ {
				g.indexedTransition.drawn = true
				g.stepNativeIndexedTransition()
			}
			if g.indexedTransition != nil {
				return errors.New("shot fast-forward indexed transition exceeded step bound")
			}
		case g.nativeCh20SkyKey != nil:
			for ticks := 0; g.nativeCh20SkyKey != nil && ticks < maxSteps; ticks++ {
				g.nativeCh20SkyKey.drawn = true
				g.nativeCh20SkyKey.ticks = 0
				g.stepNativeCh20SkyKey()
			}
			if g.nativeCh20SkyKey != nil {
				return errors.New("shot fast-forward native 0x24336 exceeded step bound")
			}
		case g.nativeCh23Loop != nil:
			for ticks := 0; g.nativeCh23Loop != nil && ticks < maxSteps; ticks++ {
				g.nativeCh23Loop.drawn = true
				g.nativeCh23Loop.waitFrames = 0
				now := g.nativeMapClock.last.Add(nativeBIOSTickPeriod)
				g.stepNativeCh23LoopAt(now)
			}
			if g.nativeCh23Loop != nil {
				return errors.New("shot fast-forward native ch23 loop exceeded step bound")
			}
		case g.native2189A != nil:
			for ticks := 0; g.native2189A != nil && ticks < maxSteps; ticks++ {
				g.native2189A.drawn = true
				g.stepNative2189A()
			}
			if g.native2189A != nil {
				return errors.New("shot fast-forward native 0x2189A exceeded step bound")
			}
		case g.nativeUnitPresent != nil:
			for ticks := 0; g.nativeUnitPresent != nil && ticks < maxSteps; ticks++ {
				g.nativeUnitPresent.drawn = true
				g.nativeUnitPresent.wait = 0
				g.stepNativeUnitPresent()
			}
			if g.nativeUnitPresent != nil {
				return errors.New("shot fast-forward native 0x22253 exceeded step bound")
			}
		case g.nativeCh28PostPresent != nil:
			for ticks := 0; g.nativeCh28PostPresent != nil && ticks < maxSteps; ticks++ {
				g.nativeCh28PostPresent.drawn = true
				g.nativeCh28PostPresent.wait = 0
				g.stepNativeCh28PostPresent()
			}
			if g.nativeCh28PostPresent != nil {
				return errors.New("shot fast-forward native 0x1DB65 exceeded step bound")
			}
		case g.beatDelay > 0:
			g.beatDelay = 0
			g.beatAdvance()
		case g.storyAutoAdvance > 0:
			g.storyAutoAdvance = 0
			g.advanceStoryNode(n)
		default:
			return fmt.Errorf("shot fast-forward stuck at node=%q beat=%d", g.camp.Cur, g.beatIdx)
		}
	}
	return fmt.Errorf(
		"shot fast-forward exceeded campaign step bound: node=%q beat=%d dialog=%d page=%d progress=%d opening=%d closing=%d closing_live=%v",
		g.camp.Cur, g.beatIdx, len(g.dialog), g.dlgPage, g.nativeDialogueProgress,
		len(g.nativeDialogueOpening), len(g.nativeDialogueClosing), g.nativeDialogueClosingLive,
	)
}

// beatStart 依原語種類啟動目前這一拍(狀態掛到 g.camPan/g.storyWalks/g.dialog/g.actJob/
// g.fade/g.beatDelay,交給 Update 既有機制逐幀推進)。找不到對應角色 / 資料缺漏時直接跳拍
// 並記到 loadErr,不讓整個過場卡死(誠實 stub,勝過假裝完成)。
// figName cutscene sprite 標號用:fig id → 角色名(協助使用者回報 + 對映原版 slot)。
func figName(fig int) string {
	switch fig {
	case 0:
		return "索爾"
	case 4:
		return "亞雷斯"
	case 9:
		return "悠妮"
	case 30:
		return "蓋亞"
	case 48:
		return "國王"
	case 66:
		return "王后"
	case 68, 69:
		return "守衛"
	}
	return fmt.Sprintf("fig%d", fig)
}

func (g *Game) beatStart(b campaign.Beat) {
	if g.cutsceneLog { // FD2_CUTSCENE_LOG:印每一拍(op+參數),對原版 handler beat 序列比對
		fmt.Fprintf(os.Stderr, "[cutscene] beat op=%s source=%s fig=%d x=%d y=%d frames=%d line=%d count=%d script=%s scene=%s scene_index=%v loadch=%+v\n",
			b.Op, b.Source, b.Fig, b.X, b.Y, b.Frames, b.Line, b.Count, b.Script, b.Scene, b.SceneIndex, b.LoadCH)
	}
	if b.Op != "walk" && b.Op != "scroll_step" { // 兩種格線走位拍才啟用跟焦
		g.followWalk = false
	}
	findActor := func(fig int) int {
		for i := range g.storyActors {
			if g.storyActors[i].Fig == fig {
				return i
			}
		}
		return -1
	}
	switch b.Op {
	case "runtime_context":
		if b.RuntimeContext == nil || b.RuntimeContext.MinimumSlotCount() <= 0 {
			g.loadErr = "beat runtime_context:缺少有效 slot_count/slot_counts"
			return
		}
		if !b.RuntimeContext.AcceptsSlotCount(g.handlerRuntimeSlotCount()) {
			// Compiler metadata is emitted before LOADCH, while the previous
			// battle state may still be installed (or the scene array may be
			// empty). Validate the declared LOADCH record count here instead of
			// comparing unrelated prior-battle slots; applyLoadCH then validates
			// the actual roster bytes before replacing the scene state.
			nextIsLoadCH := g.beatIdx+1 < len(g.beats) && g.beats[g.beatIdx+1].Op == "loadch" && g.beats[g.beatIdx+1].LoadCH != nil
			if !nextIsLoadCH || !b.RuntimeContext.AcceptsSlotCount(g.beats[g.beatIdx+1].LoadCH.SlotCount) {
				g.loadErr = fmt.Sprintf("beat runtime_context: runtime slots=%d, want exact %d or one of %v", g.handlerRuntimeSlotCount(), b.RuntimeContext.SlotCount, b.RuntimeContext.SlotCounts)
				return
			}
		}
		if b.RuntimeContext.StoryViewport {
			g.storyBG = true
			if g.hasHandlerInheritedMapView {
				g.storyNativeMapView = g.handlerInheritedMapView
				g.hasStoryNativeMapView = true
				if g.m != nil && g.m.TileW > 0 && g.m.TileH > 0 {
					g.camX = float64(g.storyNativeMapView.CameraX * g.m.TileW)
					g.camY = float64(g.storyNativeMapView.CameraY * g.m.TileH)
					g.curX, g.curY = g.storyNativeMapView.CursorX, g.storyNativeMapView.CursorY
				}
			}
		}
		g.beatAdvance()
	case "unit_present":
		// Legacy metadata described only the six-frame 0x22547 tail and did
		// not identify a proven caller.  The separate native_unit_present op
		// owns the recovered 0x25535 battle-state path; keep this legacy shape
		// closed instead of silently treating it as that caller.
		if b.UnitPresent == nil {
			g.loadErr = "beat unit_present:缺少 placement payload"
			return
		}
		g.loadErr = "beat unit_present: legacy payload未綁定已證實的0x22253 caller"
		return
	case "native_unit_present":
		if b.NativeUnitPresent == nil || b.Source != "0x25535" || !b.NativeUnitPresent.LastRuntimeSlot {
			g.loadErr = "beat native_unit_present:缺少原版 0x25535 payload"
			return
		}
		if err := g.startNativeUnitPresent(*b.NativeUnitPresent, g.beatAdvance); err != nil {
			g.loadErr = "beat native_unit_present: " + err.Error()
		}
		return
	case "native_ch28_post_present":
		if b.NativeCh28PostPresent == nil || b.Source != "0x254c0" ||
			!b.NativeCh28PostPresent.IsRecoveredContract() {
			g.loadErr = "beat native_ch28_post_present:缺少原版 0x254c0 payload"
			return
		}
		if err := g.startNativeCh28PostPresent(g.beatAdvance); err != nil {
			g.loadErr = "beat native_ch28_post_present: " + err.Error()
		}
		return
	case "indexed_transition":
		if b.IndexedTransition == nil {
			g.loadErr = "beat indexed_transition:缺少 transition payload"
			return
		}
		if err := g.startNativeIndexedTransition(*b.IndexedTransition, b.Source, g.beatAdvance); err != nil {
			g.loadErr = "beat indexed_transition: " + err.Error()
		}
		return
	case "native_ch20_sky_key_sequence":
		if b.Source != "0x242c9" || !b.NativeCh20SkyKey.IsRecoveredContract() {
			g.loadErr = "beat native_ch20_sky_key_sequence:缺少原版 0x242c9 payload"
			return
		}
		if err := g.startNativeCh20SkyKeySequence(*b.NativeCh20SkyKey, g.beatAdvance); err != nil {
			g.loadErr = "beat native_ch20_sky_key_sequence: " + err.Error()
		}
		return
	case "native_palette_fade_out":
		if b.NativePaletteFade == nil || b.NativePaletteFade.Start != 0 || b.NativePaletteFade.End != 63 || b.NativePaletteFade.DelayMs != 2 {
			g.loadErr = "beat native_palette_fade_out:缺少原版 64-step DAC payload"
			return
		}
		if err := g.startNativePaletteRamp(0, 63, 2, g.beatAdvance); err != nil {
			g.loadErr = "beat native_palette_fade_out: " + err.Error()
		}
		return
	case "native_palette_fade_in":
		if b.NativePaletteFadeIn == nil || b.NativePaletteFadeIn.Start != 64 || b.NativePaletteFadeIn.End != 0 || b.NativePaletteFadeIn.DelayMs != 2 {
			g.loadErr = "beat native_palette_fade_in:缺少原版 65-step DAC payload"
			return
		}
		if err := g.startNativePaletteRamp(64, 0, 2, g.beatAdvance); err != nil {
			g.loadErr = "beat native_palette_fade_in: " + err.Error()
		}
		return
	case "native_palette_pulse":
		pulse := b.NativePalettePulse
		if pulse == nil || pulse.RiseStart != 0 || pulse.RiseEnd != 63 || pulse.RiseDelayMs != 8 || pulse.HoldMs != 400 || pulse.FallStart != 62 || pulse.FallEnd != 0 || pulse.FallDelayMs != 8 {
			g.loadErr = "beat native_palette_pulse:缺少原版 DAC pulse payload"
			return
		}
		if err := g.startNativePalettePulse(*pulse, g.beatAdvance); err != nil {
			g.loadErr = "beat native_palette_pulse: " + err.Error()
		}
		return
	case "native_palette_blackout":
		blackout := b.NativePaletteBlackout
		if blackout == nil || blackout.Start != 0 || blackout.End != 255 ||
			blackout.Delta != 64 || blackout.ClearBytes != 0xFA00 || b.Source != "0x23599" {
			g.loadErr = "beat native_palette_blackout:缺少原版全色盤與畫面清除 payload"
			return
		}
		// Every baseline DAC component is at most 63, so the exact native
		// subtraction clamps all 256 entries to zero.  The adjacent memset
		// clears the complete 320x200 framebuffer.  A full-surface black cover
		// is therefore exact for this one call site without inventing an
		// indexed-palette approximation for other 0x11d40 callers.
		if len(g.nativeMapVGA) != 0 {
			if len(g.nativeMapVGA) < blackout.ClearBytes {
				g.loadErr = fmt.Sprintf("beat native_palette_blackout: indexed framebuffer=%d, want at least %d", len(g.nativeMapVGA), blackout.ClearBytes)
				return
			}
			clear(g.nativeMapVGA[:blackout.ClearBytes])
		}
		g.nativeFullDACBlack = true
		g.beatAdvance()
	case "native_staging_present":
		present := b.NativeStagingPresent
		if present == nil || present.Slot < 0 || present.X < 0 || present.Y < 0 {
			g.loadErr = "beat native_staging_present:缺少原版 wrapper ABI payload"
			return
		}
		if err := g.startNativeStagingPresent(*present); err != nil {
			g.loadErr = "beat native_staging_present: " + err.Error()
		}
		return
	case "native_ch23_loop":
		if b.NativeCh23Loop == nil {
			g.loadErr = "beat native_ch23_loop:缺少原始兩段 loop payload"
			return
		}
		if err := g.startNativeCh23Loop(*b.NativeCh23Loop, g.beatAdvance); err != nil {
			g.loadErr = "beat native_ch23_loop: " + err.Error()
		}
		return
	case "native_2189a_loop":
		if b.Native2189ALoop == nil {
			g.loadErr = "beat native_2189a_loop:缺少原始十次 loop payload"
			return
		}
		if err := g.startNative2189A(*b.Native2189ALoop, g.beatAdvance); err != nil {
			g.loadErr = "beat native_2189a_loop: " + err.Error()
		}
		return
	case "layout_units":
		if b.Layout == nil || len(b.Layout.Units) == 0 {
			g.loadErr = "beat layout_units:缺少可編輯的 runtime layout"
			return
		}
		// 0x247B4 calls 0x233C6: 0x23465..0x23493 resets all six
		// view globals, not only the pixel camera. Both postbattle carriers
		// represent those same globals (Issue #140).
		var layoutView *battle.NativeMapViewState
		if b.Source == "0x247b4" || b.Source == "0x257b4" {
			if g.m == nil || g.m.TileW <= 0 || g.m.TileH <= 0 ||
				b.Layout.CamX%g.m.TileW != 0 || b.Layout.CamY%g.m.TileH != 0 {
				g.loadErr = "beat layout_units: native reset camera is unavailable"
				return
			}
			x, y := b.Layout.CamX/g.m.TileW, b.Layout.CamY/g.m.TileH
			view := battle.NativeMapViewState{CameraX: x, CameraY: y, CursorX: x, CursorY: y}
			carrier := &battle.State{W: g.m.W, H: g.m.H}
			if err := carrier.MaterializeNativeMapViewState(view); err != nil {
				g.loadErr = "beat layout_units: " + err.Error()
				return
			}
			layoutView = &view
		}
		for _, placement := range b.Layout.Units {
			unit := g.handlerUnitAt(placement.Slot)
			if unit == nil || placement.Pose < 0 || placement.Pose > 3 {
				g.loadErr = fmt.Sprintf("beat layout_units: slot%d/pose%d unavailable", placement.Slot, placement.Pose)
				return
			}
		}
		for _, placement := range b.Layout.Units {
			unit := g.handlerUnitAt(placement.Slot)
			unit.SetMapPlacement(placement.X, placement.Y, placement.Pose)
		}
		g.camX, g.camY = float64(b.Layout.CamX), float64(b.Layout.CamY)
		if layoutView != nil {
			g.curX, g.curY = layoutView.CursorX, layoutView.CursorY
			g.storyNativeMapView, g.hasStoryNativeMapView = *layoutView, true
			if g.st != nil {
				g.st.NativeMapViewState, g.st.HasNativeMapViewState = *layoutView, true
				g.st.MaterializeNativeMapRangeMode(0)
			}
		}
		g.beatAdvance()
	case "direct_record_patch":
		if (b.Source != "0x2362d" && b.Source != "0x23ec4" && b.Source != "0x33346" && b.Source != "0x25116") || b.DirectRecordPatch == nil {
			g.loadErr = "beat direct_record_patch:缺少原版來源或 sparse payload"
			return
		}
		if err := g.applyHandlerDirectRecordPatch(b.DirectRecordPatch); err != nil {
			g.loadErr = "beat direct_record_patch: " + err.Error()
			return
		}
		g.beatAdvance()
	case "if":
		matched, err := g.evalBeatCondition(b.Condition)
		if err != nil {
			g.loadErr = "beat if:" + err.Error()
			return
		}
		arm := b.Else
		if matched {
			arm = b.Then
		}
		g.spliceBeatsAfterCurrent(arm)
		g.beatAdvance()
	case "loadch":
		if b.LoadCH == nil {
			g.loadErr = "beat loadch:缺少完整狀態映射"
			return // compiler should prevent this; never turn it into a no-op.
		}
		if err := g.applyLoadCH(b.LoadCH); err != nil {
			g.loadErr = "beat loadch: " + err.Error()
			return // fail closed rather than continuing on the old map/roster.
		}
		if g.nativeTownLoadPending {
			if err := g.materializeNativeStoryMapState(g.storyNativeMapSource); err != nil {
				g.loadErr = "town LOADCH state: " + err.Error()
				return
			}
			if err := g.composeNativeStoryMapFrame(); err != nil {
				g.loadErr = "town LOADCH frame: " + err.Error()
				return
			}
			if err := g.startNativePaletteRamp(64, 0, 2, g.beatAdvance); err != nil {
				g.loadErr = "town LOADCH fade-in: " + err.Error()
				return
			}
			g.nativeTownLoadPending = false
			return
		}
		g.beatAdvance()
	case "ending_handoff":
		if b.Source != "0x25970" || g.camp == nil || g.camp.Node() == nil || g.camp.Node().Next == "" || g.beatIdx != len(g.beats)-1 {
			g.loadErr = "ending handoff: recovered final edge unavailable"
			return
		}
		// 25970直接呼叫2BCE5，不額外排入一般故事節點的淡出。
		g.camp.Advance("")
		g.enterNode()
		if g.camp.Node() == nil || g.camp.Node().Type != "ending" {
			g.loadErr = "ending handoff: final edge is not an ending"
		}
	case "pan":
		frames := b.Frames
		if frames == 0 {
			frames = 30
		}
		g.camPan = &camPanJob{fromX: g.camX, fromY: g.camY, toX: float64(b.X), toY: float64(b.Y), frames: frames, tileStep: b.TileStep, then: g.beatAdvance}
	case "walk":
		idx := findActor(b.Fig)
		if idx < 0 {
			g.loadErr = fmt.Sprintf("beat walk:找不到 fig=%d", b.Fig)
			g.beatAdvance()
			return
		}
		u := &g.storyActors[idx]
		fromX, fromY := b.FromX, b.FromY
		if fromX == 0 && fromY == 0 { // 未指定起點:沿用角色目前座標(接續上一拍)
			fromX, fromY = u.X, u.Y
		}
		frames := b.Frames
		if frames == 0 {
			frames = 60
		}
		g.followWalk = b.Follow
		bdir := -1 // beat walk 面向:預設保留走位末向(如索爾往上走完仍面上);b.Dir 指定則走完面向它
		if b.Dir != nil {
			bdir = *b.Dir
		}
		g.storyWalks = append(g.storyWalks, &storyWalkJob{
			actor: idx, fromX: fromX, fromY: fromY,
			toX: b.X, toY: b.Y, frames: frames, finalDir: bdir, then: g.beatAdvance,
		})
	case "scroll_step":
		if b.Slot == nil || *b.Slot < 0 || *b.Slot >= len(g.storyActors) || b.Steps <= 0 {
			g.loadErr = fmt.Sprintf("beat scroll_step: runtime slot %v/steps=%d unavailable (materialized=%d)", b.Slot, b.Steps, len(g.storyActors))
			return
		}
		idx := *b.Slot
		u := &g.storyActors[idx]
		frames := b.Frames
		if frames <= 0 {
			frames = b.Steps * 7
		}
		// 0x13185 does not center on the actor. It lets the actor reach screen
		// row 1, then scrolls one tile (smoothly over the same seven ticks) per
		// further upward step. Preserve the current map-origin boundary.
		g.followWalk = false
		originY := int(g.camY) / g.m.TileH
		free := u.Y - originY - 1
		if free < 0 {
			free = 0
		}
		if originY == 0 {
			free = b.Steps
		}
		g.storyWalks = append(g.storyWalks, &storyWalkJob{
			actor: idx, fromX: u.X, fromY: u.Y,
			toX: u.X, toY: u.Y - b.Steps, frames: frames, finalDir: 2,
			scrollFollow: true, fromCamY: g.camY, scrollFree: free, then: g.beatAdvance,
		})
	case "dialog":
		lines := g.campLines
		if b.Script != "" {
			// A compiled handler carries an explicit editable-story context.  Do
			// not fall back to the enclosing Node's lines here: that could play a
			// valid index from the wrong FDTXT/loadch segment.
			var err error
			lines, err = loadStoryScriptWithIdentityAt(handlerStoryPath(b.Script), b.Scene, b.SceneIndex)
			if err != nil {
				g.loadErr = fmt.Sprintf("beat dialog:無法載入 script=%q scene=%q scene_index=%v: %v", b.Script, b.Scene, b.SceneIndex, err)
				g.beatAdvance()
				return
			}
		}
		n := b.Count
		if n <= 0 {
			n = 1
		}
		if len(b.NativeDialogues) > 0 && len(b.NativeDialogues) != n {
			g.loadErr = fmt.Sprintf("beat dialog: native_dialogues=%d want count=%d", len(b.NativeDialogues), n)
			return
		}
		if b.NativeDialogue != nil && len(b.NativeDialogues) > 0 {
			g.loadErr = "beat dialog: native_dialogue 與 native_dialogues 不可混用"
			return
		}
		end := b.Line + n
		if end > len(lines) {
			end = len(lines)
		}
		g.dialog = nil
		g.dlgPage = 0                                  // 新對白從第一頁起
		for i := end - 1; i >= b.Line && i >= 0; i-- { // 反序堆疊(同 enterNode story 分支慣例)
			ln := lines[i]
			native := b.NativeDialogue
			if len(b.NativeDialogues) > 0 {
				native = b.NativeDialogues[i-b.Line]
			}
			dialogLine, err := g.resolveCampaignDialogLine(ln, b.Upper, native)
			if err != nil {
				g.dialog = nil
				g.loadErr = "beat dialog:" + err.Error()
				return
			}
			g.dialog = append(g.dialog, dialogLine)
		}
		if len(g.dialog) == 0 { // line/count 對不到資料:跳拍避免卡死
			g.loadErr = fmt.Sprintf("beat dialog:line=%d count=%d 對不到 script lines(len=%d)", b.Line, n, len(lines))
			g.beatAdvance()
			return
		}
		if err := g.startNativeDialogueFrames(); err != nil {
			g.dialog = nil
			g.loadErr = "beat dialog:" + err.Error()
			return
		}
	case "act":
		if len(b.Acting) > 0 {
			// Decoded acting refers to the current materialized unit array. A slot
			// beyond the materialized count but inside the native 96-record
			// allocation is what the original also hits: 0x1366A writes the pose
			// into a record nothing draws. 第六章 ch05_post 的 ACTING 27 指 slot 34，
			// 原版當時只有 34 筆（r3 seq 1508–1528，記錄 33 的 +3 全程是 0），畫面沒有
			// 任何單位動——重製端同樣略過那一筆，不當成錯誤。超出 96 筆才是資料錯。
			for _, frame := range b.Acting {
				for _, target := range frame.Units {
					if target.Slot != nil && (*target.Slot < 0 || *target.Slot >= nativeRuntimeRecordCapacity) {
						g.loadErr = fmt.Sprintf("beat act %s: original runtime slot %d outside the %d-record allocation", b.Source, *target.Slot, nativeRuntimeRecordCapacity)
						return
					}
					if target.Slot != nil && *target.Slot >= g.handlerUnitCount() && g.cutsceneLog {
						log.Printf("[cutscene] act %s slot %d beyond materialized %d: original writes an unmaterialized record, no visible effect", b.Source, *target.Slot, g.handlerUnitCount())
					}
				}
			}
			g.actJob = &actPoseJob{acting: b.Acting, then: g.beatAdvance}
			g.beginActingFrame(g.actJob)
			return
		}
		idx := findActor(b.Fig)
		if idx < 0 || len(b.Poses) == 0 {
			g.beatAdvance()
			return
		}
		frames := b.PoseFrames
		if frames == 0 {
			frames = 30
		}
		g.actJob = &actPoseJob{actor: idx, poses: b.Poses, frames: frames, then: g.beatAdvance}
	case "spawn":
		// Original 0x10b4e scans the FDFIELD records for this group and calls
		// the unit constructor once per match.  That constructor writes at the
		// current unit_count and increments it: this is append, not toggling an
		// already slot-stable full roster.  Keep the legacy activation fallback
		// for authored scene beats that have no LOADCH roster.
		materialized := 0
		if g.st != nil {
			if b.RawPlacementGate != nil {
				var err error
				materialized, err = g.st.AppendGroupWithNativePlacement(
					b.Group, byte(*b.RawPlacementGate),
				)
				if err != nil {
					g.loadErr = fmt.Sprintf("beat spawn %s: %v", b.Source, err)
					return
				}
			} else {
				materialized = g.st.AppendGroup(b.Group)
			}
		} else {
			materialized = g.materializeStoryGroup(b.Group)
		}
		if materialized == 0 && (b.Source != "" || b.Count > 0) {
			g.loadErr = fmt.Sprintf("beat spawn %s: group %d unavailable in runtime roster", b.Source, b.Group)
			return
		}
		if b.Count > 0 && materialized != b.Count {
			g.loadErr = fmt.Sprintf("beat spawn %s: group %d materialized=%d want=%d", b.Source, b.Group, materialized, b.Count)
			return
		}
		g.beatAdvance()
	case "spawn_intro":
		if b.Source != "" {
			if b.RawPlacementGate == nil {
				g.loadErr = fmt.Sprintf("beat spawn_intro %s: raw placement gate unavailable", b.Source)
				return
			}
			if err := g.startNativeSpawnIntro(b.Group, byte(*b.RawPlacementGate), g.beatAdvance); err != nil {
				g.loadErr = fmt.Sprintf("beat spawn_intro %s: %v", b.Source, err)
			}
			return
		}
		if g.st != nil && b.RawPlacementGate != nil {
			if _, err := g.st.AppendGroupWithNativePlacement(
				b.Group, byte(*b.RawPlacementGate),
			); err != nil {
				g.loadErr = fmt.Sprintf("beat spawn_intro %s: %v", b.Source, err)
				return
			}
		} else {
			g.materializeStoryGroup(b.Group)
		}
		frames := b.Frames
		if frames <= 0 {
			frames = 12
		}
		g.beatDelay = frames
	case "deactivate_unit":
		if b.Slot == nil || g.handlerUnitAt(*b.Slot) == nil {
			g.loadErr = fmt.Sprintf("beat deactivate_unit: runtime slot %v unavailable (materialized=%d)", b.Slot, g.handlerUnitCount())
			return
		}
		u := g.handlerUnitAt(*b.Slot)
		u.OnField = false
		if u.HasNativeRecordByte5 {
			// 0x32975 overwrites the complete byte with 1; do not OR only bit0.
			u.NativeRecordByte5 = 1
		}
		g.beatAdvance()
	case "reactivate_nonzero_hp":
		knownLoop := b.Source == "0x33cea" && b.Dir == nil
		if b.Source == "0x336ed" {
			knownLoop = b.Count == 16 && b.Dir != nil && *b.Dir == 2
		}
		if !knownLoop || b.Count <= 0 {
			g.loadErr = "beat reactivate_nonzero_hp:缺少已證實的 counted-loop 來源"
			return
		}
		// Preflight the whole raw loop before changing any record.  The native
		// +0x40 word is the already-closed current-HP field represented by Unit.HP;
		// byte +5 remains explicit provenance and is never inferred from HP.
		for slot := 0; slot < b.Count; slot++ {
			u := g.handlerUnitAt(slot)
			if u == nil || u.Camp != battle.Own || !u.HasNativeRecordByte5 {
				g.loadErr = fmt.Sprintf("beat reactivate_nonzero_hp: slot%d lacks player/raw byte+5 provenance", slot)
				return
			}
		}
		for slot := 0; slot < b.Count; slot++ {
			u := g.handlerUnitAt(slot)
			if u.HP != 0 {
				u.OnField = true
				u.NativeRecordByte5 = 0
				if b.Dir != nil {
					u.SetMapPose(*b.Dir)
				}
			}
		}
		g.beatAdvance()
	case "reset_pose":
		if g.st != nil {
			for _, unit := range g.st.Units {
				if unit != nil {
					unit.SetMapPose(0)
				}
			}
		} else {
			for i := range g.storyActors {
				g.storyActors[i].SetMapPose(0)
			}
		}
		g.beatDelay = 1 // original 20ms at a 60Hz remake clock
	case "redraw":
		if b.Source == "0x236ee" || b.Source == "0x23f69" {
			if err := g.composeNativeMapFrame(); err != nil {
				g.loadErr = "beat redraw: native " + b.Source + ": " + err.Error()
				return
			}
		}
		// Ebiten presents the current state once after this Update.  Blocking
		// one frame preserves the standalone original 0x11cac(0) boundary.
		g.beatDelay = 1
	case "focus_unit":
		if b.Slot == nil || *b.Slot < 0 || *b.Slot >= len(g.storyActors) {
			g.loadErr = fmt.Sprintf("beat focus_unit: runtime slot %v unavailable (materialized=%d)", b.Slot, len(g.storyActors))
			return
		}
		u := &g.storyActors[*b.Slot]
		g.focusJob = &focusUnitJob{targetX: u.X, targetY: u.Y}
		if g.camp != nil && g.camp.NodeID() == "story_ch24" {
			// 0x33142 的尾端聚焦延續對白留下的六個全域，不能改回章節常數。
			if !g.hasStoryNativeMapView {
				g.loadErr = "beat focus_unit:原生視圖交接缺失"
				g.focusJob = nil
				return
			}
			g.curX, g.curY = g.storyNativeMapView.CursorX, g.storyNativeMapView.CursorY
			g.focusJob.nativeView = true
		}
	case "join":
		if !campaign.JoinableCharacterID(b.CharID) {
			g.loadErr = fmt.Sprintf("beat join:非法 player char_id=%d", b.CharID)
			return
		}
		if _, exists := g.partyRoster[b.CharID]; b.Source != "" && !exists {
			var base *battle.Unit
			if g.st != nil {
				matches := 0
				for _, unit := range g.st.Units {
					if unit != nil && unit.HasNativeRecordByte8 && int(unit.NativeRecordByte8) == b.CharID {
						base = unit
						matches++
					}
				}
				if matches > 1 {
					g.loadErr = fmt.Sprintf("beat join:char_id=%d 有 %d 筆 raw +8 runtime records", b.CharID, matches)
					return
				}
			}
			if base == nil {
				matches := 0
				for i := range g.storyActors {
					unit := &g.storyActors[i]
					if unit.HasNativeRecordByte8 && int(unit.NativeRecordByte8) == b.CharID {
						base = unit
						matches++
					}
				}
				if matches > 1 {
					g.loadErr = fmt.Sprintf("beat join:char_id=%d 有 %d 筆 raw +8 story records", b.CharID, matches)
					return
				}
			}
			if base == nil {
				// Native sub_112A5 appends a new persistent record from its
				// character-data helpers; it does not require the character to
				// already occupy the current field array.  Only an explicit,
				// evidence-labelled base roster may bridge that boundary.
				if !g.hasNativeJoinBases {
					joinPath := assetPath("assets/data/native_join_base_units.json")
					table, err := campaign.LoadNativeJoinBaseTable(joinPath)
					if err != nil {
						g.loadErr = fmt.Sprintf("beat join:char_id=%d 缺少 raw +8 runtime record 且 base table 無法載入: %v", b.CharID, err)
						return
					}
					g.nativeJoinBases = table
					g.hasNativeJoinBases = true
				}
				fallback, err := g.nativeJoinBases.LoadBaseUnit(b.CharID)
				if err != nil {
					g.loadErr = "beat join: " + err.Error()
					return
				}
				base = &fallback
			}
			materialized, err := g.materializeNativeJoinPersistentUnit(b.CharID, *base)
			if err != nil {
				g.loadErr = "beat join: " + err.Error()
				return
			}
			if g.partyRoster == nil {
				g.partyRoster = make(map[int]battle.Unit)
			}
			g.partyRoster[b.CharID] = cloneNativeShopUnit(materialized)
		}
		if g.partyMembers == nil {
			g.partyMembers = make(map[int]bool)
		}
		if !g.partyMembers[b.CharID] {
			g.partyMembers[b.CharID] = true
			g.partyJoinOrder = append(g.partyJoinOrder, b.CharID)
		}
		g.beatAdvance()
	case "sync_party":
		if err := g.syncPartyFromBattle(); err != nil {
			g.loadErr = "beat sync_party: " + err.Error()
			return
		}
		g.beatAdvance()
	case "clear_native_record_bit7":
		if g.st == nil || len(g.st.Units) == 0 {
			g.loadErr = "beat clear_native_record_bit7:缺少 runtime battle records"
			return
		}
		for i, unit := range g.st.Units {
			if unit == nil || !unit.HasNativeRecordByte5 {
				g.loadErr = fmt.Sprintf("beat clear_native_record_bit7: slot%d lacks raw byte+5 provenance", i)
				return
			}
		}
		for _, unit := range g.st.Units {
			unit.NativeRecordByte5 &= 0x7f
		}
		g.beatAdvance()
	case "reset_persistent_roster_state":
		g.resetPersistentRosterState()
		g.beatAdvance()
	case "set_chapter":
		if b.Chapter == nil || *b.Chapter < 0 {
			g.loadErr = "beat set_chapter:缺少有效章節"
			return
		}
		g.handlerChapter = *b.Chapter
		g.beatAdvance()
	case "grant_item":
		if b.ItemID == nil || *b.ItemID < 0 || *b.ItemID > 0xff {
			g.loadErr = "beat grant_item:缺少有效 item_id"
			return
		}
		if g.st == nil {
			g.loadErr = "beat grant_item:缺少 runtime battle state"
			return
		}
		g.grantItemToParty(*b.ItemID)
		g.beatAdvance()
	case "bgm":
		g.playBGM(b.Track)
		g.beatAdvance()
	case "bgm_stop":
		g.stopBGM()
		g.beatAdvance()
	case "fade":
		frames := b.Frames
		if frames == 0 {
			frames = storyFadeFrames
		}
		g.fade = &storyFade{out: b.Out, total: frames, then: g.beatAdvance}
	case "transition_reveal":
		if b.RevealFrames <= 0 {
			g.loadErr = "beat transition_reveal:缺少正確 frame count"
			return
		}
		if err := g.startNative24B4D(b.RevealFrames, b.RevealDelayMs, g.beatAdvance); err != nil {
			g.loadErr = "beat transition_reveal: " + err.Error()
		}
	case "load_res":
		if b.ResourceID == nil || *b.ResourceID < 0 {
			g.loadErr = "beat load_res:缺少 resource_id"
			return
		}
		if b.Source == "0x24a4b" || b.Source == "0x24a65" || b.Source == "0x24a7f" {
			if err := g.stageNativeCh22Resource(b); err != nil {
				g.nativeCh22Reload = nil
				g.loadErr = "beat load_res: " + err.Error()
				return
			}
		} else {
			g.handlerResource = *b.ResourceID
		}
		g.beatAdvance()
	case "native_ch22_reset_grid":
		if err := g.resetNativeCh22ReloadGrid(); err != nil {
			g.nativeCh22Reload = nil
			g.loadErr = "beat native_ch22_reset_grid: " + err.Error()
			return
		}
		g.beatAdvance()
	case "native_ch22_prepare_aux":
		if err := g.prepareNativeCh22Aux(); err != nil {
			g.nativeCh22Reload = nil
			g.loadErr = "beat native_ch22_prepare_aux: " + err.Error()
			return
		}
		g.beatAdvance()
	case "play_sfx":
		if b.ResourceID == nil || b.SFXIndex == nil || *b.ResourceID != 88 || (*b.SFXIndex != 1 && *b.SFXIndex != -1) {
			g.loadErr = fmt.Sprintf("beat play_sfx:未映射 resource=%v index=%v", b.ResourceID, b.SFXIndex)
			return
		}
		if g.handlerResource != 88 {
			g.loadErr = fmt.Sprintf("beat play_sfx:resource handle=%d want 88", g.handlerResource)
			return
		}
		if *b.SFXIndex == 1 {
			g.playRaw(g.sfxTransition)
		}
		g.beatAdvance()
	case "release_res":
		if b.ResourceID == nil || *b.ResourceID != g.handlerResource {
			g.loadErr = fmt.Sprintf("beat release_res:resource=%v handle=%d", b.ResourceID, g.handlerResource)
			return
		}
		g.handlerResource = 0
		g.beatAdvance()
	case "palette_update":
		if b.PaletteStart == 0 && b.PaletteEnd == 255 &&
			b.PaletteDelta >= 0 && b.PaletteDelta <= 63 && nativeMapAssetsAvailable(g.nativeMapAssets) {
			if err := g.startNativePaletteUpdate(b.PaletteDelta, g.beatAdvance); err != nil {
				g.loadErr = "beat palette_update: " + err.Error()
			}
			return
		}
		// Full range delta=255 is independent of source RGB: every six-bit
		// component saturates to white. This exact operation can cover legacy
		// scene presentation without inventing a general RGB approximation.
		// Legacy scenes without an indexed frame retain their white/restore path.
		switch {
		case b.PaletteStart == 0 && b.PaletteEnd == 255 && b.PaletteDelta == 255:
			g.nativeFullDACWhite = true
		case b.PaletteDelta == 0:
			g.nativeFullDACWhite = false
		default:
			g.loadErr = fmt.Sprintf(
				"beat palette_update: range %d..%d delta %d requires indexed palette renderer",
				b.PaletteStart, b.PaletteEnd, b.PaletteDelta,
			)
			return
		}
		g.beatAdvance()
	case "delay":
		frames := b.Frames
		if frames == 0 && b.Ms > 0 {
			frames = b.Ms * 60 / 1000
		}
		if frames <= 0 {
			frames = 1
		}
		g.beatDelay = frames
	default:
		g.loadErr = "beat:未知原語 " + b.Op
		g.beatAdvance()
	}
}

func (g *Game) resolveCampaignDialogLine(line campaign.Line, upperOverride *bool, nativeOverride *campaign.NativeDialogueLayout) (battle.DialogLine, error) {
	text, err := g.localizedStoryText(line)
	if err != nil {
		return battle.DialogLine{}, err
	}
	speaker := line.Speaker
	if line.SpeakerSlot != nil {
		slot := *line.SpeakerSlot
		var unit *battle.Unit
		if g.st != nil {
			if slot < 0 || slot >= len(g.st.Units) || g.st.Units[slot] == nil {
				return battle.DialogLine{}, fmt.Errorf("speaker_slot %d unavailable (battle units=%d)", slot, len(g.st.Units))
			}
			unit = g.st.Units[slot]
		} else {
			if slot < 0 || slot >= len(g.storyActors) {
				return battle.DialogLine{}, fmt.Errorf("speaker_slot %d unavailable (cutscene units=%d)", slot, len(g.storyActors))
			}
			unit = &g.storyActors[slot]
		}
		speaker = unit.Portrait
	}
	upper := line.Upper
	if upperOverride != nil {
		upper = upperOverride
	}
	var native *battle.NativeDialogueLayout
	layout := nativeOverride
	if layout != nil && g.localeID != "zh-Hant" {
		localized, err := localizedNativeDialogueLayout(text, layout, g.font)
		if err != nil {
			return battle.DialogLine{}, err
		}
		layout = localized
	}
	if layout != nil {
		resolvedSpeaker, err := g.resolveNativeStoryDialogueSpeaker(layout)
		if err != nil {
			return battle.DialogLine{}, err
		}
		motionTargetY, err := g.resolveNativeStoryDialogueMotionTarget(layout)
		if err != nil {
			return battle.DialogLine{}, err
		}
		speaker = resolvedSpeaker
		native = &battle.NativeDialogueLayout{
			SourceDAT: layout.SourceDAT, StringIndex: layout.StringIndex,
			Utterance: layout.Utterance, Control: layout.Control, Operand: layout.Operand,
			Pages:         make([][]string, len(layout.Pages)),
			MotionTargetY: motionTargetY, HasMotionTargetY: true,
		}
		for i := range layout.Pages {
			native.Pages[i] = append([]string(nil), layout.Pages[i]...)
		}
		if len(layout.GlyphIDs) != 0 {
			native.GlyphIDs = make([][][]int, len(layout.GlyphIDs))
			for page := range layout.GlyphIDs {
				native.GlyphIDs[page] = make([][]int, len(layout.GlyphIDs[page]))
				for row := range layout.GlyphIDs[page] {
					native.GlyphIDs[page][row] = append([]int(nil), layout.GlyphIDs[page][row]...)
				}
			}
		}
		if len(layout.GlyphPages) != 0 {
			native.GlyphPages = make([][][]string, len(layout.GlyphPages))
			for page := range layout.GlyphPages {
				native.GlyphPages[page] = make([][]string, len(layout.GlyphPages[page]))
				for row := range layout.GlyphPages[page] {
					native.GlyphPages[page][row] = append([]string(nil), layout.GlyphPages[page][row]...)
				}
			}
		}
	}
	return battle.DialogLine{Speaker: speaker, Text: text, Upper: upper, NativeDialogue: native}, nil
}

// resolveNativeStoryDialogueSpeaker 重播 sub_15F84 的 DATO selector owner。
// FFED/FFEC 的 operand 是第一張 runtime array slot；FFEF/FFEE 則先以
// raw +8 查找 active record，命中後取 raw +7，未命中保留 direct-DATO operand。
func (g *Game) resolveNativeStoryDialogueSpeaker(layout *campaign.NativeDialogueLayout) (int, error) {
	units := make([]*battle.Unit, 0, len(g.storyActors))
	if g.st != nil {
		units = append(units, g.st.Units...)
	} else {
		for index := range g.storyActors {
			units = append(units, &g.storyActors[index])
		}
	}
	switch layout.Control {
	case "FFED", "FFEC":
		if layout.Operand < 0 || layout.Operand >= len(units) || units[layout.Operand] == nil ||
			!units[layout.Operand].HasBattleFig {
			return 0, fmt.Errorf("native story dialogue: runtime speaker slot %d lacks raw +7 provenance", layout.Operand)
		}
		return units[layout.Operand].BattleFig, nil
	case "FFEF", "FFEE":
	default:
		return 0, fmt.Errorf("native story dialogue: unsupported speaker control %q", layout.Control)
	}
	for index, unit := range units {
		if unit == nil || !unit.HasNativeRecordByte5 ||
			(!unit.HasNativeRecordByte8 && !unit.HasNativeIdentity) {
			return 0, fmt.Errorf("native story dialogue: scene unit %d lacks speaker raw +8/+5 provenance", index)
		}
		rawIdentity := unit.NativeIdentity
		if unit.HasNativeRecordByte8 {
			rawIdentity = int(unit.NativeRecordByte8)
		}
		if rawIdentity == layout.Operand && unit.NativeRecordByte5&1 == 0 {
			if !unit.HasBattleFig {
				return 0, fmt.Errorf("native story dialogue: matched identity %d lacks raw +7 provenance", layout.Operand)
			}
			return unit.BattleFig, nil
		}
	}
	return layout.Operand, nil
}

// resolveNativeStoryDialogueMotionTarget 重播 sub_15F84 的 var_20 writer。
// FFED/FFEC 是 caller 常數；FFEF/FFEE 只在 sub_12C60 的第一張0x50-byte
// scene-unit array 找到 raw +8，且 sub_3453E 證實的 raw +5 bit0 為0時命中。
func (g *Game) resolveNativeStoryDialogueMotionTarget(layout *campaign.NativeDialogueLayout) (int, error) {
	switch layout.Control {
	case "FFED":
		return 2, nil
	case "FFEC":
		return 112, nil
	case "FFEF", "FFEE":
	default:
		return 0, fmt.Errorf("native story dialogue: unsupported motion control %q", layout.Control)
	}
	units := make([]*battle.Unit, 0, len(g.storyActors))
	if g.st != nil {
		units = append(units, g.st.Units...)
	} else {
		for index := range g.storyActors {
			units = append(units, &g.storyActors[index])
		}
	}
	for index, unit := range units {
		if unit == nil || !unit.HasNativeRecordByte5 ||
			(!unit.HasNativeRecordByte8 && !unit.HasNativeIdentity) {
			return 0, fmt.Errorf("native story dialogue: scene unit %d lacks 0x12C60 raw +8/+5 provenance", index)
		}
		rawIdentity := unit.NativeIdentity
		if unit.HasNativeRecordByte8 {
			rawIdentity = int(unit.NativeRecordByte8)
		}
		if rawIdentity == layout.Operand && unit.NativeRecordByte5&1 == 0 {
			if layout.Control == "FFEF" {
				return 2, nil
			}
			return 112, nil
		}
	}
	return 0, nil
}

func (g *Game) evalBeatCondition(condition *campaign.BeatCondition) (bool, error) {
	if condition == nil {
		return false, fmt.Errorf("缺少有效 handler condition")
	}
	switch condition.Op {
	case "native_event_state_nonzero":
		if g.st == nil || condition.EventStateIndex == nil || *condition.EventStateIndex < 0 || *condition.EventStateIndex >= len(g.st.NativeEventState) {
			return false, fmt.Errorf("缺少有效 native_event_state condition")
		}
		return g.st.NativeEventState[*condition.EventStateIndex] != 0, nil
	case "native_event_state_eq":
		if g.st == nil || condition.EventStateIndex == nil || *condition.EventStateIndex < 0 || *condition.EventStateIndex >= len(g.st.NativeEventState) ||
			condition.EventStateValue == nil || *condition.EventStateValue < 0 || *condition.EventStateValue > 0xff ||
			condition.RequiredSlotCount == nil || *condition.RequiredSlotCount <= 0 {
			return false, fmt.Errorf("缺少有效 native_event_state_eq condition")
		}
		matched := g.st.NativeEventState[*condition.EventStateIndex] == byte(*condition.EventStateValue)
		if matched && len(g.st.Units) != *condition.RequiredSlotCount {
			return false, fmt.Errorf(
				"native_event_state_eq matched but runtime slots=%d, want exact %d",
				len(g.st.Units), *condition.RequiredSlotCount,
			)
		}
		return matched, nil
	case "roster_has":
		if condition.CharID == nil || !campaign.JoinableCharacterID(*condition.CharID) {
			return false, fmt.Errorf("缺少有效 roster_has char_id")
		}
		// 0x33499 reads the permanent player roster, not the temporary deployed
		// battle party.  Do not infer it from story actors: a direct/debug entry
		// without persistent membership must stop instead of choosing a branch.
		if g.partyMembers == nil {
			return false, fmt.Errorf("roster_has 缺少 permanent party roster")
		}
		return g.partyMembers[*condition.CharID], nil
	case "any_unit_inactive":
		if len(condition.UnitSlots) == 0 {
			return false, fmt.Errorf("缺少有效 any_unit_inactive condition")
		}
		if g.st == nil {
			return false, fmt.Errorf("any_unit_inactive 缺少 runtime battle state")
		}
		for _, slot := range condition.UnitSlots {
			if slot < 0 || slot >= len(g.st.Units) || g.st.Units[slot] == nil {
				return false, fmt.Errorf("any_unit_inactive slot %d unavailable (units=%d)", slot, len(g.st.Units))
			}
		}
		rawComplete := true
		for _, unit := range g.st.Units {
			if unit == nil || !unit.HasNativeRecordByte5 {
				rawComplete = false
				break
			}
		}
		for _, slot := range condition.UnitSlots {
			unit := g.st.Units[slot]
			if rawComplete {
				// A fully materialized runtime must use the native raw predicate;
				// do not silently substitute HP/OnField semantics.
				if unit.NativeRecordByte5&1 != 0 {
					return true, nil
				}
				continue
			}
			// Compatibility projection for old authored JSON without complete raw
			// provenance. This remains E1, not native parity; SDD56 documents it.
			if unit.HasNativeRecordByte5 {
				if unit.NativeRecordByte5&1 != 0 {
					return true, nil
				}
				continue
			}
			if !unit.OnField || !unit.Alive() {
				return true, nil
			}
		}
		return false, nil
	case "native_inventory_item_present":
		// 第27章揭幕的33B3F在LOADCH之後、可操作戰鬥建立前查同一原生陣列。
		// READY契約：fd2_ch27_flow_20261016.json story_inventory_predicate。
		state := g.st
		if state == nil && g.hasStoryNativeMapView {
			state = g.storyNativeMapState
		}
		if state == nil || condition.NativeInventoryItemID == nil || *condition.NativeInventoryItemID < 0 || *condition.NativeInventoryItemID > 0xff {
			return false, fmt.Errorf("native_inventory_item_present lacks raw item byte or runtime state")
		}
		if len(state.Units) < 16 {
			return false, fmt.Errorf("native_inventory_item_present requires 16 runtime records, got %d", len(state.Units))
		}
		records, err := battle.NativeInventoryRecords(state.Units, 16)
		if err != nil {
			return false, fmt.Errorf("native_inventory_item_present raw records: %w", err)
		}
		unit, _, err := battle.FindNativeInventoryItem(records, byte(*condition.NativeInventoryItemID))
		if err != nil {
			return false, fmt.Errorf("native_inventory_item_present search: %w", err)
		}
		return unit >= 0, nil
	case "native_persistent_identity_present":
		if condition.NativePersistentIdentity == nil || *condition.NativePersistentIdentity < 0 || *condition.NativePersistentIdentity > 0xff {
			return false, fmt.Errorf("native_persistent_identity_present lacks raw record+0x08 byte")
		}
		if g.partyRoster == nil {
			return false, fmt.Errorf("native_persistent_identity_present lacks persistent roster")
		}
		for index, unit := range g.partyRoster {
			if !unit.HasNativeIdentity {
				return false, fmt.Errorf("native_persistent_identity_present roster record %d lacks raw +0x08", index)
			}
			if unit.NativeIdentity == *condition.NativePersistentIdentity {
				return true, nil
			}
		}
		return false, nil
	case "native_inactive_count_gt":
		if len(condition.UnitSlots) == 0 || condition.Threshold == nil || *condition.Threshold < 0 {
			return false, fmt.Errorf("缺少有效 native_inactive_count_gt condition")
		}
		if g.st == nil {
			return false, fmt.Errorf("native_inactive_count_gt 缺少 runtime battle state")
		}
		inactive := 0
		for _, slot := range condition.UnitSlots {
			if slot < 0 || slot >= len(g.st.Units) || g.st.Units[slot] == nil {
				return false, fmt.Errorf("native_inactive_count_gt slot %d unavailable (units=%d)", slot, len(g.st.Units))
			}
			unit := g.st.Units[slot]
			if !unit.HasNativeRecordByte5 {
				return false, fmt.Errorf("native_inactive_count_gt slot %d lacks raw byte5", slot)
			}
			if unit.NativeRecordByte5&1 != 0 {
				inactive++
			}
		}
		return inactive > *condition.Threshold, nil
	case "native_round_gt":
		if g.st == nil || condition.NativeRound == nil || *condition.NativeRound < 0 || g.st.NativeRoundCounter <= 0 {
			return false, fmt.Errorf("native_round_gt lacks raw [0x53bef] provenance")
		}
		return g.st.NativeRoundCounter > *condition.NativeRound, nil
	case "native_round_lt":
		if g.st == nil || condition.NativeRound == nil || *condition.NativeRound < 0 || g.st.NativeRoundCounter <= 0 {
			return false, fmt.Errorf("native_round_lt lacks raw [0x53bef] provenance")
		}
		return g.st.NativeRoundCounter < *condition.NativeRound, nil
	case "native_record_word_gte":
		if g.st == nil || condition.UnitSlot == nil || condition.NativeRecordWordOffset == nil || *condition.NativeRecordWordOffset != 0x42 || condition.NativeRecordWordValue == nil || *condition.NativeRecordWordValue < 0 || *condition.NativeRecordWordValue > 0xffff {
			return false, fmt.Errorf("native_record_word_gte lacks raw +0x42 contract")
		}
		slot := *condition.UnitSlot
		if slot < 0 || slot >= len(g.st.Units) || g.st.Units[slot] == nil {
			return false, fmt.Errorf("native_record_word_gte slot %d unavailable (units=%d)", slot, len(g.st.Units))
		}
		u := g.st.Units[slot]
		if !u.HasNativeRecordWord42 {
			return false, fmt.Errorf("native_record_word_gte slot %d lacks raw +0x42", slot)
		}
		return int(u.NativeRecordWord42) >= *condition.NativeRecordWordValue, nil
	case "native_any_of":
		if len(condition.Any) == 0 {
			return false, fmt.Errorf("native_any_of lacks proven child predicates")
		}
		var firstErr error
		for i := range condition.Any {
			matched, err := g.evalBeatCondition(&condition.Any[i])
			if err != nil {
				if firstErr == nil {
					firstErr = err
				}
				continue
			}
			if matched {
				return true, nil
			}
		}
		if firstErr != nil {
			return false, firstErr
		}
		return false, nil
	default:
		return false, fmt.Errorf("未知 handler condition %q", condition.Op)
	}
}

// spliceBeatsAfterCurrent chooses one structured branch without mutating the
// campaign node's backing array. The common continuation remains exactly once
// after the selected arm.
func (g *Game) spliceBeatsAfterCurrent(arm []campaign.Beat) {
	prefix := g.beats[:g.beatIdx+1]
	tail := g.beats[g.beatIdx+1:]
	selected := make([]campaign.Beat, 0, len(prefix)+len(arm)+len(tail))
	selected = append(selected, prefix...)
	selected = append(selected, arm...)
	selected = append(selected, tail...)
	g.beats = selected
}

func (g *Game) materializeStoryGroup(group int) int {
	if g.storyRoster != nil {
		if g.storySpawned[group] {
			return 0
		}
		materialized := 0
		start := len(g.storyActors)
		for _, actor := range g.storyRoster {
			if actor.Group == group {
				actor.OnField = true
				g.storyActors = append(g.storyActors, actor)
				materialized++
			}
		}
		if materialized > 0 {
			if g.storyNativeMapState != nil {
				if err := g.appendNativeStoryMapActors(start); err != nil {
					g.loadErr = "story SPAWN native map state: " + err.Error()
					return 0
				}
			}
			g.storySpawned[group] = true
		}
		return materialized
	}
	materialized := 0
	for i := range g.storyActors {
		if g.storyActors[i].Group == group {
			g.storyActors[i].OnField = true
			materialized++
		}
	}
	return materialized
}

// loadCHPartyOrder projects the permanent JOIN chronology through the current
// preparation selection.  The original LOADCH constructs the deployed party
// first, so a late-game cutscene must not silently resurrect every joined
// character merely because partyJoinOrder is longer than the selected roster.
// With no JOIN history this remains a direct/debug binding's authored order.
func (g *Game) loadCHPartyOrder(state *campaign.LoadCHState) []int {
	if g == nil || len(g.partyJoinOrder) == 0 {
		if state == nil {
			return nil
		}
		return append([]int(nil), state.PartyOrder...)
	}
	if state != nil && state.AllPersistentParty {
		return append([]int(nil), g.partyJoinOrder...)
	}
	members := g.battlePartyMembers()
	order := make([]int, 0, len(g.partyJoinOrder))
	for _, id := range g.partyJoinOrder {
		if members[id] {
			order = append(order, id)
		}
	}
	return order
}

func (g *Game) nativeRestoredPartyUnitsForLoadCH(
	order []int, deploy []battle.Cell, scenario *battle.Scenario,
) ([]*battle.Unit, error) {
	if g == nil || g.nativeChapterRestore == nil {
		return nil, nil
	}
	if len(order) == 0 || len(deploy) < len(order) {
		return nil, fmt.Errorf(
			"原版 LOADCH 部署格／順序長度不符：deploy=%d order=%d",
			len(deploy), len(order),
		)
	}
	templates := make(map[int]battle.Unit)
	if scenario != nil {
		for _, unit := range scenario.PartyUnits(nil) {
			if unit != nil {
				templates[unit.Fig] = *unit
			}
		}
	}
	units := make([]*battle.Unit, 0, len(order))
	for index, id := range order {
		source, ok := g.partyRoster[id]
		if !ok || !source.HasNativeIdentity || source.NativeIdentity != id ||
			!source.HasMapSelectorKey || !source.HasNativeRecordDeathEffect {
			return nil, fmt.Errorf(
				"原版 LOADCH 隊伍 slot %d 缺 persistent identity %d 來源",
				index, id,
			)
		}
		unit, hasTemplate := templates[id]
		if hasTemplate {
			applyPersistentStats(&unit, &source)
		} else {
			unit = cloneNativeShopUnit(source)
		}
		unit.Camp = battle.Own
		// 0x1088D 的80-byte持續record copy後，0x10AB1只將+31寫FF。
		unit.NativeRecordDeathEffect = source.NativeRecordDeathEffect
		unit.NativeRecordDeathEffect[0] = 0xff
		unit.HasNativeRecordDeathEffect = true
		unit.DeathEffect, unit.DeathReward = nil, nil
		unit.Fig = id
		unit.BattleFig = unit.MapSelectorKey
		unit.HasBattleFig = true
		unit.X, unit.Y = deploy[index].X, deploy[index].Y
		unit.Group, unit.OnField, unit.Acted = 0, true, false
		units = append(units, &unit)
	}
	return units, nil
}

// applyLoadCH is the remake adapter for original 0x205da/0x1088d.  The
// original operation selects FDTXT chapter+1 and the three FDFIELD resources
// for the same chapter in one call; it is not merely a camera/map command.
// The binding therefore provides all three editable counterparts.  Validate
// roster and text before replacing the rendered map so a malformed asset does
// not leave a half-applied chapter transition behind.
func (g *Game) applyLoadCH(state *campaign.LoadCHState) error {
	if state == nil || state.Chapter < 0 || state.Map == "" || state.Roster == "" || state.SlotCount <= 0 || state.Script == "" {
		return fmt.Errorf("incomplete map/roster/story state")
	}
	roster, err := battle.Load(assetPath(state.Roster))
	if err != nil {
		return fmt.Errorf("roster %q: %w", state.Roster, err)
	}
	// 原版 LOADCH 建構的 runtime record 已經走過 0x10C50＋0x1B750；這裡綁物品表
	// 讓 FDFIELD 單位的 AP／DP／HIT／EV／HP／MP 由建構器補齊（見 BindNativeFutureItemRows）。
	if err := g.bindNativeFutureItemRows(roster); err != nil {
		return fmt.Errorf("roster %q native constructor item rows: %w", state.Roster, err)
	}
	sourceSlots := state.SlotCount
	if state.SourceSlotCount != nil {
		if !state.AllPersistentParty || state.Chapter != 30 || state.SlotCount != 31 || *state.SourceSlotCount != 1 || len(roster.OwnDeploy) != 31 {
			return fmt.Errorf("LOADCH source/deployment capacity lacks selector30 provenance")
		}
		sourceSlots = *state.SourceSlotCount
	}
	if len(roster.Units) != sourceSlots {
		return fmt.Errorf("roster %q has %d slots, binding declares %d", state.Roster, len(roster.Units), sourceSlots)
	}
	lines, err := loadStoryScriptWithIdentityAt(state.Script, "", nil)
	if err != nil {
		return fmt.Errorf("story script %q: %w", state.Script, err)
	}
	if err := g.loadMap(state.Map); err != nil {
		return fmt.Errorf("map %q: %w", state.Map, err)
	}
	// 0x205da/0x1088d resets camera, absolute cursor and visible cursor to
	// zero after loading the field. Keep this raw view in a scene-only carrier;
	// putting it in g.st would make later story SPAWN beats use the battle-state
	// append path and invent runtime records that LOADCH has not materialized.
	loadCHView := battle.NativeMapViewState{}
	viewCarrier := &battle.State{W: g.m.W, H: g.m.H}
	if view := state.PostLoadView; view != nil {
		if !state.AllPersistentParty || view.Validate(g.m.W, g.m.H) != nil {
			return fmt.Errorf("LOADCH caller view lacks the selector30 contract")
		}
		loadCHView = battle.NativeMapViewState{CameraX: view.CameraX, CameraY: view.CameraY, CursorX: view.CursorX, CursorY: view.CursorY, VisibleCursorX: view.VisibleCursorX, VisibleCursorY: view.VisibleCursorY}
	}
	if err := viewCarrier.MaterializeNativeMapViewState(loadCHView); err != nil {
		return fmt.Errorf("map %q native view reset: %w", state.Map, err)
	}
	var party []*battle.Unit
	if state.AllPersistentParty && (state.Chapter != 30 || state.SlotCount != 31 || sourceSlots != 1 || len(roster.OwnDeploy) != 31 || len(g.partyJoinOrder) == 0) {
		return fmt.Errorf("LOADCH all-party source is not selector30/31 records")
	}
	if state.PartyScenario != "" {
		scenario, err := battle.LoadScenario(assetPath(state.PartyScenario))
		if err != nil {
			return fmt.Errorf("party scenario %q: %w", state.PartyScenario, err)
		}
		// A normal campaign reaches this LOADCH after JOIN established permanent
		// membership. Direct scene/debug starts have no membership history and
		// use the evidence-backed PartyOrder stored in the editable binding.
		partyOrder := g.loadCHPartyOrder(state)
		// A binding's PartyOrder describes the normal permanent chronology.  Once
		// preparation has an active selection, the projected deployed order is the
		// native runtime source and may intentionally be shorter than that field.
		if len(g.partyJoinOrder) != 0 && len(g.partyDeploy) == 0 && len(state.PartyOrder) != 0 && !equalIntOrder(partyOrder, state.PartyOrder) {
			return fmt.Errorf("party JOIN chronology %v differs from binding %v", partyOrder, state.PartyOrder)
		}
		if restored, err := g.nativeRestoredPartyUnitsForLoadCH(
			partyOrder, roster.OwnDeploy, scenario,
		); err != nil {
			return fmt.Errorf("party scenario %q: %w", state.PartyScenario, err)
		} else if restored != nil {
			party = restored
		} else {
			members := g.battlePartyMembers()
			if state.AllPersistentParty {
				members = make(map[int]bool, len(partyOrder))
				for _, id := range partyOrder {
					members[id] = true
				}
			}
			filterScenarioParty(scenario, members)
			if err := reorderScenarioParty(scenario, partyOrder); err != nil {
				return fmt.Errorf("party scenario %q: %w", state.PartyScenario, err)
			}
			party = scenario.PartyUnits(roster.OwnDeploy)
		}
		// Native JOIN has already created persistent records before a normal
		// campaign reaches this LOADCH. The remake JOIN beat records membership
		// and chronology, so seed only records that are still absent from the
		// typed roster. Direct/debug LOADCH replay has no JOIN history and must
		// not silently manufacture persistent campaign state.
		if len(g.partyJoinOrder) != 0 && g.nativeChapterRestore == nil {
			g.initializeEquipmentBases(&battle.State{Units: party})
			if err := g.seedPersistentPartyFromLoadCH(partyOrder, party); err != nil {
				return fmt.Errorf("party scenario %q persistence: %w", state.PartyScenario, err)
			}
		}
		if len(g.partyRoster) != 0 {
			g.applyPersistentParty(&battle.State{Units: party})
		}
	}

	// A handler cutscene uses the loaded FDFIELD records as a source, not as a
	// pre-built unit array. Original 0x10b4e appends matching group records to
	// the current array. Persistent party members are constructed first when a
	// binding supplies PartyScenario; LOADCH then materializes group 0 and later
	// SPAWN calls append groups in FDFIELD order. This preserves the actual
	// runtime slot identity for every evidence-backed load/spawn sequence.
	actors := make([]battle.Unit, 0, len(party)+len(roster.Units))
	sourceRoster := make([]battle.Unit, 0, len(roster.Units))
	prospective := make([]*battle.Unit, 0, len(party)+len(roster.Units))
	for _, unit := range party {
		actor := *unit
		// 0x10A8A..0x10AAD writes deployment coordinates, zero pose/motion
		// and raw camp 2 after copying the persistent record.
		if err := actor.MaterializeNativeMapPresentation(); err != nil {
			return fmt.Errorf("LOADCH party native presentation: %w", err)
		}
		actors = append(actors, actor)
		prospective = append(prospective, &actor)
	}
	if state.AllPersistentParty {
		for len(actors) < 31 {
			// 1088D對未用deployment record清零，僅寫raw+5=1。
			empty := battle.Unit{Group: 255, NativeRecordByte5: 1, HasNativeRecordByte5: true,
				HasNativeRecordByte6: true, HasNativeRecordByte8: true, HasNativeMapPresentation: true,
				HasMapSelectorKey: true, HasMapSelectorSlot: true, HasBattleFig: true,
				HasNativeRecordRace: true, HasNativeRecordClass: true}
			actors = append(actors, empty)
		}
	}
	for _, u := range roster.Units {
		if u == nil {
			// State.Load does not create holes. Keep a harmless roster placeholder
			// if a future loader does, without inventing a live unit.
			sourceRoster = append(sourceRoster, battle.Unit{Group: 255})
			continue
		}
		actor := *u
		actor.OffX, actor.OffY = 0, 0
		actor.OnField = false
		sourceRoster = append(sourceRoster, actor)
		if actor.Group == 0 {
			// 0x10B3C calls 0x10B4E(0) with [0x53AFA]=0. Each
			// constructor sees the party and all preceding group0 records.
			// Evidence and READY contract: fd2_ch20_initial_placement_20261003.json.
			if !actor.HasNativePositionRecord {
				return fmt.Errorf("LOADCH group0 row %d lacks native position record", len(sourceRoster)-1)
			}
			cell, err := battle.NativeFutureGroupPlacement(
				g.m.W, g.m.H, g.m.NativeCompositionEventBytes,
				prospective, actor.NativePositionRecord, 0,
			)
			if err != nil {
				return fmt.Errorf("LOADCH group0 row %d placement: %w", len(sourceRoster)-1, err)
			}
			if !actor.SetMapPlacement(cell.X, cell.Y, 0) {
				return fmt.Errorf("LOADCH group0 row %d invalid placement", len(sourceRoster)-1)
			}
			if err := actor.MaterializeNativeMapPresentation(); err != nil {
				return fmt.Errorf("LOADCH group0 row %d presentation: %w", len(sourceRoster)-1, err)
			}
			actor.OnField = true
			actors = append(actors, actor)
			prospective = append(prospective, &actor)
		}
	}
	g.st, g.sel, g.sc = nil, nil, nil
	g.storyActors, g.storyRoster = actors, sourceRoster
	g.storySpawned = make(map[int]bool)
	g.storySpawned[0] = true
	// LOADCH has constructed these runtime records before any hard-coded
	// 0x22253 coordinate writer can consume them. Scenario/FDFIELD JSON keeps
	// the raw coordinates but is not itself a live runtime record, so publish
	// the verified +0/+1/+3/+4 presentation carrier now. Persistent actors that
	// already carry it retain their exact pose/motion state.
	for i := range g.storyActors {
		if g.storyActors[i].HasNativeMapPresentation {
			continue
		}
		if err := g.storyActors[i].MaterializeNativeMapPresentation(); err != nil {
			return fmt.Errorf("story actor %d native presentation: %w", i, err)
		}
	}
	g.storyCompositionEventBytes = append(g.storyCompositionEventBytes[:0], g.m.NativeCompositionEventBytes...)
	g.storyRosterPath = state.Roster
	g.storyPartyScenario = state.PartyScenario
	g.storyWalks = nil
	g.storyBG = true
	g.walkFirst, g.followWalk = false, false
	g.camMaxY = float64(state.CamMaxY)
	g.camX, g.camY = float64(state.CamX), float64(state.CamY)
	// 0x205DA/0x1088D resets the absolute cursor globals together with the
	// scene-only native view.  Keeping the generic renderer cursor from the
	// preceding battle makes the first 0x12CEA focus start from stale bounds.
	g.curX, g.curY = 0, 0
	if state.PostLoadView != nil {
		g.camX, g.camY = float64(loadCHView.CameraX*g.m.TileW), float64(loadCHView.CameraY*g.m.TileH)
		g.curX, g.curY = loadCHView.CursorX, loadCHView.CursorY
	}
	g.storyNativeMapView = loadCHView
	g.hasStoryNativeMapView = true
	g.storyNativeMapSource = roster
	g.storyNativeMapState = nil
	g.campLines = lines
	return nil
}

func equalIntOrder(a, b []int) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

// dlgWrap 把一句對白依框寬換行成顯示列(繪製與 Enter 分頁共用同一套,確保頁數一致)。
// 換行寬度與繪製碼一致:下框到框右緣;上框(說話者 id>=32,頭像在右)止於頭像左緣前。
func dlgWrap(dl battle.DialogLine) []string {
	if dl.NativeDialogue != nil {
		var lines []string
		for _, page := range dl.NativeDialogue.Pages {
			lines = append(lines, page...)
			for len(lines)%3 != 0 {
				lines = append(lines, "")
			}
		}
		return lines
	}
	const ps = 2.1
	upper := dl.Speaker >= 32
	bx, tx := 10.0, 216.0
	rightEdge := bx + 620 - 16
	if upper {
		tx = 32
		rightEdge = (float64(logicalW) - 16 - 80*ps) - 8 // 頭像左緣前 8px
	}
	perLine := int((rightEdge - tx) / (fontSize * 1.7))
	if perLine < 1 {
		perLine = 1
	}
	txt := []rune("『" + toFullWidth(dl.Text) + "』")
	var lines []string
	for len(txt) > 0 {
		nn := perLine
		if nn > len(txt) {
			nn = len(txt)
		}
		lines = append(lines, string(txt[:nn]))
		txt = txt[nn:]
	}
	return lines
}

// dlgPageCount 該句對白的FFFD總頁數；FFFE只形成頁內邏輯列與三列窗口捲動。
func dlgPageCount(dl battle.DialogLine) int {
	if dl.NativeDialogue != nil {
		if len(dl.NativeDialogue.Pages) > 0 {
			return len(dl.NativeDialogue.Pages)
		}
		return 1
	}
	n := (len(dlgWrap(dl)) + 2) / 3
	if n < 1 {
		n = 1
	}
	return n
}

// dlgAdvance 處理 Enter:目前句還有下一頁就翻頁(回 false,不換句);翻完(或本就單頁)就 pop
// 到下一句、頁碼歸零(回 true=已換句)。修長對白被截斷丟棄的 bug(使用者回饋 2026-07-05)。
func (g *Game) dlgAdvance() bool {
	if g.dlgScrollT > 0 { // 捲動尚未完成時，Enter 不得跳過下一頁
		return false
	}
	if len(g.dialog) > 0 && g.dialog[len(g.dialog)-1].NativeDialogue != nil {
		if g.dlgPage < 0 || g.dlgPage >= len(g.nativeDialogueProgressive) ||
			len(g.nativeDialogueProgressive[g.dlgPage]) == 0 {
			// 已宣告原生 caller 卻缺正式幀時，不得退回可玩但未證實的換頁路徑。
			return false
		}
		if g.nativeDialogueProgress < len(g.nativeDialogueProgressive[g.dlgPage])-1 {
			// 原版 0x15F84 尚在逐字寫入時不會回到外層輸入 owner。
			return false
		}
	}
	if len(g.dialog) > 0 && g.dlgPage+1 < dlgPageCount(g.dialog[len(g.dialog)-1]) {
		g.dlgScrollFrom = g.dlgPage
		g.dlgPage++
		g.nativeDialogueProgress = -1
		g.nativeDialogueSpeakingFrame = 0
		g.resetNativeStoryDialogueMouth()
		g.dlgScrollT = dlgScrollFrames
		if g.localeID == "zh-Hant" && g.dialog[len(g.dialog)-1].NativeDialogue != nil {
			// 原生後頁本身已含三行窗口捲動，不再先插入空頁翻頁延遲。
			g.dlgScrollT = 0
		}
		return false
	}
	if len(g.dialog) > 0 {
		g.dialog = g.dialog[:len(g.dialog)-1]
	}
	g.dlgPage = 0
	g.dlgScrollT = 0
	g.dlgScrollFrom = 0
	g.nativeDialogueProgress = -1
	g.resetNativeStoryDialogueMouth()
	return true
}

// ── 對話框切換動畫(使用者回饋 2026-07-04 #3:換人說話時框先收合再展開)──
const dlgNone = -999       // dlgShown 無框哨兵
const dlgAnimFrames = 7    // 縮/展各自幀數(~0.12s@60fps)
const dlgScrollFrames = 10 // 分頁文字往上捲動幀數(~0.17s@60fps)

// stepDlgAnim 逐幀推進對話框縮/展動畫:首句直接展開;說話者變更先縮(phase1)再換人展開(phase2)。
func (g *Game) stepDlgAnim() {
	show := len(g.dialog) > 0 && !(g.storyBG && g.walkFirst && len(g.storyWalks) > 0)
	if !show {
		g.dlgShown, g.dlgPhase, g.dlgT = dlgNone, 0, 0
		return
	}
	cur := g.dialog[len(g.dialog)-1].Speaker
	switch g.dlgPhase {
	case 0:
		if g.dlgShown == dlgNone { // 首句:直接展開
			g.dlgShown, g.dlgPhase, g.dlgT = cur, 2, 0
			g.dlgUpper = g.dialog[len(g.dialog)-1].Upper
		} else if cur != g.dlgShown { // 換人:先收合
			g.dlgPhase, g.dlgT = 1, 0
		}
	case 1:
		g.dlgT++
		if g.dlgT >= dlgAnimFrames {
			g.dlgShown, g.dlgPhase, g.dlgT = cur, 2, 0
			g.dlgUpper = g.dialog[len(g.dialog)-1].Upper
		}
	case 2:
		g.dlgT++
		if g.dlgT >= dlgAnimFrames {
			g.dlgPhase, g.dlgT = 0, 0
		}
	}
}

// terrainAt 回傳某格的地形索引(戰鬥背景用;越界回 -1)。
func (g *Game) terrainAt(x, y int) int {
	if g.m == nil || x < 0 || y < 0 || x >= g.m.W || y >= g.m.H {
		return -1
	}
	return g.m.Tiles[y*g.m.W+x]
}

// ── campaign(劇本節點圖,doc 19)引擎接線 ──────────────────────────

// enterNode 進入 camp 目前節點:story→掛對白、battle→重開戰場、inventory_gate→依角色物品欄自動分支、
// event→套旗標直通、town/preparation/choice/ending→等輸入。
func (g *Game) enterNode() {
	if g.camp == nil {
		return
	}
	g.captureNativeMapHUDPersistence()
	// 第27章同一原生handler拆成可編輯節點後，故事視圖仍是目前共享globals。
	// READY契約見fd2_ch27_flow_20261016.json node_view_handoff。
	if g.storyBG && g.hasStoryNativeMapView && g.st != nil {
		g.st.NativeMapViewState, g.st.HasNativeMapViewState = g.storyNativeMapView, true
	}
	// 原版故事 renderer 與戰場共用 [0x53AB9]/[0x53ABD] 等視圖全域；在戰果
	// handler 清除 battle.State 前保存該 raw carrier，只有明示 story_viewport
	// 的 runtime_context 才能領回，避免一般故事節點繼承陳舊視圖。
	g.hasHandlerInheritedMapView = g.st != nil && g.st.HasNativeMapViewState
	if g.hasHandlerInheritedMapView {
		g.handlerInheritedMapView = g.st.NativeMapViewState
	} else {
		g.handlerInheritedMapView = battle.NativeMapViewState{}
	}
	if g.camp.NodeID() == "battle_ch24" && g.hasStoryNativeMapView &&
		g.camp.Node() != nil && g.storyRosterPath == g.camp.Node().Units &&
		g.storyPartyScenario == g.camp.Node().Scenario {
		g.handlerInheritedMapView = g.storyNativeMapView
		g.hasHandlerInheritedMapView = true
	}
	g.resetActionOverlayLifecycle()
	g.nativeEnding = nil
	g.endingNotice = ""
	n := g.camp.Node()
	if n == nil {
		return // 流程結束(game over)
	}
	stageHandoff := g.camp.NodeID() == "battle_ch24" && g.nativeMapAssets != nil &&
		g.nativeMapAssets.MapIndex == 23 && g.hasStoryNativeMapView &&
		g.storyRosterPath == n.Units && g.storyPartyScenario == n.Scenario
	var storyWork, storyVGA []byte
	if g.nativeCh12StoryWorkHandoff(n.Units, n.Scenario) {
		storyWork, storyVGA = g.nativeMapWork, g.nativeMapVGA
	}
	// campaign 結局尚無已證實的場景→曲目對映；空白 ending BGM 先停止前一場景，
	// 避免戰鬥音樂漏到終局頁。若資料明確填入 BGM，仍保留可編輯的曲目入口，
	// 待證據閉合後即可使用。
	if n.Type == "ending" && n.BGM == "" {
		g.stopBGM()
	} else {
		g.playBGM(n.BGM)
	}
	g.storyBG = false // 預設離開場景背景模式;story+Map 節點下面再開回
	g.storyWalks = nil
	g.storyAutoAdvance = 0
	g.walkFirst, g.followWalk, g.camMaxY = false, false, 0
	g.storyNativeMapView = battle.NativeMapViewState{}
	g.hasStoryNativeMapView = false
	g.storyNativeMapSource = nil
	g.storyNativeMapState = nil
	g.camPan, g.focusJob, g.actJob, g.beats, g.beatIdx, g.beatDelay = nil, nil, nil, nil, -1, 0
	g.transitionReveal = nil
	g.indexedTransition = nil
	g.nativeCh20SkyKey = nil
	if g.camp.NodeID() != "postbattle_ch24_persist" && !stageHandoff {
		g.nativeCh23State = nil
	}
	g.nativeCh23Loop = nil
	g.native2189A = nil
	g.nativeUnitPresent = nil
	g.nativeCh28PostPresent = nil
	g.nativeCh22Reload = nil
	g.spawnIntroTransition = nil
	g.nativeTurnStaging = nil
	g.nativeFullDACWhite = false
	g.nativeFullDACBlack = false
	g.handlerResource = 0
	g.battleEvent, g.battleEventDelay = nil, 0
	g.nativeChapterResult, g.nativeResultMatchedRules = nil, nil
	g.dlgShown, g.dlgPhase, g.dlgT = dlgNone, 0, 0
	g.dlgUpper = nil
	g.dlgScrollT, g.dlgScrollFrom = 0, 0
	switch n.Type {
	case "story", "cutscene": // cutscene(doc50):同一套場景設置,進行中改由 Beats 驅動(見下)
		g.dialog = nil
		g.dlgPage = 0 // 新對白從第一頁起
		lines := n.Lines
		script := n.Script
		if script == "" && n.Type == "story" {
			script = defaultChapterStoryScript(g.camp.NodeID())
		}
		if script != "" { // 正式劇情必須與 editor canonical line_id 完整對齊
			ls, err := loadStoryScriptWithIdentityAt(script, n.Scene, nil)
			if err != nil {
				g.loadErr = "story script: " + err.Error()
				return
			}
			lines = ls
		}
		g.campLines = lines // cutscene dialog beat 依 Line/Count 取子段;story 節點也存一份備用
		if n.Type == "story" {
			for i := len(lines) - 1; i >= 0; i-- { // 反序堆疊:顯示取末端,Enter 逐句 pop
				text, err := g.localizedStoryText(lines[i])
				if err != nil {
					g.dialog = nil
					g.loadErr = "story locale: " + err.Error()
					return
				}
				g.dialog = append(g.dialog, battle.DialogLine{Speaker: lines[i].Speaker, Text: text})
			}
		}
		if n.Map != "" { // 場景背景圖(doc23 §4:序幕王城/草地= FDFIELD map32 複合場景,非戰場地圖疊對白)
			if err := g.loadMap(n.Map); err != nil {
				g.loadErr = "map: " + err.Error()
			}
			g.st, g.sel = nil, nil // 清殘留單位/選取(避免上一戰場畫面疊在新背景上)
			g.storyBG = true
			g.walkFirst, g.followWalk = n.WalkFirst, n.FollowWalk
			g.camMaxY = float64(n.CamMaxY)
			g.camX, g.camY = float64(n.CamX), float64(n.CamY)
			g.storyActors = nil
			g.storyRoster, g.storySpawned = nil, nil
			g.storyRosterPath, g.storyPartyScenario = "", ""
			for _, a := range n.Actors { // cutscene 靜態擺位(國王/王后/主角等),無 AI/戰鬥邏輯
				u := battle.Unit{Fig: a.Fig, X: a.X, Y: a.Y, Dir: a.Dir, OnField: true}
				g.storyActors = append(g.storyActors, u)
				if a.WalkFrames > 0 && (a.FromX != a.X || a.FromY != a.Y) { // 進場走位(doc46 §5.3)
					idx := len(g.storyActors) - 1
					g.storyWalks = append(g.storyWalks, &storyWalkJob{
						actor: idx, fromX: a.FromX, fromY: a.FromY,
						toX: a.X, toY: a.Y, frames: a.WalkFrames,
						finalDir: a.Dir, // 進場走完面向 actor 宣告的 dir(如 Ares 面向索爾)
					})
				}
			}
		} else {
			g.storyActors = nil
			g.storyRoster, g.storySpawned = nil, nil
			g.storyRosterPath, g.storyPartyScenario = "", ""
		}
		if g.cutsceneLog { // FD2_CUTSCENE_LOG:進場印節點 + 每個 actor(idx/名/座標/dir)
			fmt.Fprintf(os.Stderr, "[cutscene] === node %q map=%s cam=(%d,%d) ===\n", g.camp.Cur, n.Map, n.CamX, n.CamY)
			for i, a := range g.storyActors {
				fmt.Fprintf(os.Stderr, "[cutscene]   actor[%d] %s (%d,%d) dir=%d\n", i, figName(a.Fig), a.X, a.Y, a.Dir)
			}
		}
		if n.Type == "cutscene" {
			g.beats = n.Beats
			if n.HandlerBinding != "" {
				beats, issues, err := campaign.CompileHandlerBinding(assetPath(n.HandlerBinding))
				if err != nil || len(issues) > 0 {
					g.loadErr = fmt.Sprintf("handler binding %q unresolved: %v issues=%d", n.HandlerBinding, err, len(issues))
					return // fail closed: never replace authored beats with a partial handler
				}
				g.beats = beats
			}
			expanded, err := campaign.ExpandNativeDialogueGroups(g.beats)
			if err != nil {
				g.loadErr = fmt.Sprintf("cutscene %q 原生對話群組無效: %v", g.camp.NodeID(), err)
				return
			}
			g.beats = expanded
			// An unbound postbattle node must never be treated as an empty
			// interlude: doing so would silently skip persistent sync/rewards and
			// jump straight to town. Keep the authored graph cursor in place until
			// an active handler binding is supplied.
			if len(g.beats) == 0 && n.HandlerBinding == "" && strings.HasPrefix(g.camp.NodeID(), "postbattle_") {
				if g.approximateMode {
					// 此節點的原版 handler 仍未知。明確啟用的近似模式只保留玩家可見的
					// 戰役邊界，不捏造 JOIN／獎勵語意：只同步已物化的戰場隊伍，等待
					// Enter 後才沿 authored Next 邊進入城鎮／整備。
					if err := g.syncPartyFromBattle(); err != nil {
						g.loadErr = fmt.Sprintf("approximate postbattle %q: party sync unavailable: %v", g.camp.NodeID(), err)
						return
					}
					g.approximatePostbattle = true
					// 這是未綁定原版 handler 時才允許的後備流程，只維持 authored
					// 戰役邊界；不得用來宣稱該章戰後 handler 或一般玩家路徑已達 E2。
					g.msg = "戰後整理（近似模式；原版 handler 尚未證實）按 Enter 繼續"
					return
				}
				g.loadErr = fmt.Sprintf("postbattle node %q has no active handler binding", g.camp.NodeID())
				g.msg = "戰後 handler 尚未接線，流程已停止"
				return
			}
			g.beatAdvance() // beatIdx -1 → 0,啟動第一拍(doc50 BeatRunner)
		} else if len(lines) == 0 && n.AutoAdvance > 0 { // 無對白節點(行軍蒙太奇):進場後自動倒數轉場
			g.storyAutoAdvance = n.AutoAdvance
		}
	case "battle":
		if n.Map != "" { // 指定戰場(assets/maps/mapN;全 33 圖已匯出)
			if err := g.loadMap(n.Map); err != nil {
				g.loadErr = "map: " + err.Error()
			}
		}
		g.resetBattle(n.Units, n.Scenario)
		g.applyFieldOwnAttackRanges()
		if !g.materializeNativeMapRuntime(n) {
			return
		}
		if storyWork != nil {
			g.nativeMapWork, g.nativeMapVGA = storyWork, storyVGA
		}
	case "inventory_gate":
		if n.ItemID == nil { // Load 已拒絕；保留 runtime fail-closed 防線給手工測試 Campaign。
			g.loadErr = "inventory_gate: missing item_id"
			return
		}
		outcome := "missing"
		if g.partyHasItemID(*n.ItemID) {
			outcome = "present"
		}
		g.camp.Advance(outcome)
		g.enterNode()
	case "inventory_recipe":
		crafted, err := g.applyInventoryRecipe(n)
		if err != nil {
			g.loadErr = "inventory_recipe: " + err.Error()
			return
		}
		outcome := "insufficient"
		if crafted {
			outcome = "crafted"
		}
		g.camp.Advance(outcome)
		g.enterNode()
	case "event":
		g.camp.Advance("")
		g.enterNode()
	case "choice", "town":
		g.dialog, g.st, g.sel = nil, nil, nil // 戰間 hub 不可殘留上一戰的單位或勝利對白
		// 城鎮 hub 從自己的子場景（酒店／商店／教會／出口提示答 NO）回來時，
		// 原版在 0x2CAD7 內重複 hub 迴圈、不重設 [0x5412B]：第四章原版收據
		// （docs/data/ui-traces/parity-ch04.json）出口答 NO 之後 left 落在道具店、
		// 教會之後 left 落在酒店。只有從外面（戰後劇情／讀檔）進城鎮才歸零。
		if n.Type != "town" || !g.nativeTownHubReturn {
			g.campSel = 0
		}
		g.nativeTownHubReturn = false
		if n.Type == "town" {
			g.resetNativeTownUIPulse()
		}
	case "preparation", "church":
		g.dialog, g.st, g.sel = nil, nil, nil
		// 節點邊界 UI；preparation 可在此安全 F5 存檔，Enter 才進下一章 pre handler。
		if n.Type == "preparation" {
			g.setupPreparation(n)
		} else {
			g.setupChurch()
		}
	case "hotel":
		g.dialog, g.st, g.sel = nil, nil, nil
		g.hotelSel = 0
		g.hotelRoute = fdother.NativeHotelServiceRoute{}
		g.hotelHasRoute = false
		g.nativeHotelMode = ""
		g.setupNativeHotel()
	case "shop":
		g.dialog, g.st, g.sel = nil, nil, nil
		g.shopSel = 0
		g.shopPicking = false
		g.shopEquipPrompt = false
		g.shopMode = "buy"
		g.shopSellPicking = false
		g.shopSellUnitSel = 0
		g.shopSellSlotSel = 0
		g.shopRecipientSel = 0
		g.shopRecipients = nil
		g.nativeShopUIJob = nil
		g.nativeShopVariant = 0
		g.nativeShopMode = ""
		g.nativeShopServiceSel = 0
		g.nativeShopItemStart = 0
		g.nativeShopEquipRosterTop = 0
		g.nativeShopEquipUnitSel = 0
		g.nativeShopTransferSource = -1
		g.nativeShopTransferItem = -1
		g.nativeShopTransferItems = nil
		g.nativeShopTransferDest = -1
		g.nativeShopTransferIDs = nil
		g.nativeShopTransferSel = 0
		g.nativeShopTransferTop = 0
		g.clearNativeItemPanel()
		g.setupNativeShop()
	case "ending":
		g.dialog, g.st, g.sel = nil, nil, nil
		if n.NativeEndingPrefix != nil {
			if err := g.startCampaignNativeEnding(n.NativeEndingPrefix); err != nil {
				// 原始結局資源是玩家自備且不隨專案散布；載入失敗時保留
				// 可編輯結語，不發布部分原生演出。
				g.endingNotice = "原始結局素材不足，顯示可編輯結語：" + err.Error()
			}
		}
	}
}

func (g *Game) materializeNativeMapRuntime(n *campaign.Node) bool {
	if n == nil || (n.NativeMapView == nil && n.NativeMapHUD == nil && n.NativeMapHUDInherited == nil) {
		return true
	}
	if g.st == nil {
		g.loadErr = "native map runtime: battle state is unavailable"
		return false
	}
	if n.NativeMapView == nil {
		g.loadErr = "native map runtime: HUD lacks a sourced view"
		return false
	}
	// Preflight into a narrow candidate so an invalid optional HUD cannot leave
	// a published view/range half-state. A sourced view may stand alone: ch27's
	// handler closes the six view globals, while gate A remains inherited from
	// a separate persistent option and must not be fabricated.
	candidate := &battle.State{W: g.st.W, H: g.st.H}
	view := n.NativeMapView
	// 節點常數走它自己的入口契約（進場即繪的靜止視圖），不是執行期狀態的
	// 那一套；兩者的差別寫在 campaign.NativeMapViewConfig.Validate。
	if err := view.Validate(g.st.W, g.st.H); err != nil {
		g.loadErr = "native map runtime view: " + err.Error()
		return false
	}
	entryView := battle.NativeMapViewState{
		CameraX: view.CameraX, CameraY: view.CameraY,
		CursorX: view.CursorX, CursorY: view.CursorY,
		VisibleCursorX: view.VisibleCursorX, VisibleCursorY: view.VisibleCursorY,
	}
	if g.camp != nil && g.camp.NodeID() == "battle_ch24" && g.hasHandlerInheritedMapView {
		entryView = g.handlerInheritedMapView
	}
	if err := candidate.MaterializeNativeMapViewState(entryView); err != nil {
		g.loadErr = "native map runtime view: " + err.Error()
		return false
	}
	if view.RangeMode == nil || (*view.RangeMode != 0 && *view.RangeMode != 1) ||
		!candidate.MaterializeNativeMapRangeMode(*view.RangeMode) {
		g.loadErr = "native map campaign selector is not a verified entry value"
		return false
	}
	if hud := n.NativeMapHUD; hud != nil {
		if hud.DisplayGateA < 0 || hud.DisplayGateA > 0xff ||
			hud.DisplayGateB < 0 || hud.DisplayGateB > 0xff ||
			!candidate.MaterializeNativeMapHUDState(byte(hud.DisplayGateA), byte(hud.DisplayGateB), hud.AnchorX) {
			g.loadErr = "native map runtime HUD is outside raw bounds"
			return false
		}
	} else if inherited := n.NativeMapHUDInherited; inherited != nil {
		persistentSource := g.nativeMapHUDPersistent
		// A wholly uninitialized Game still represents a fresh original process,
		// whose data image seeds gate A and anchor to 1. A partial state is not a
		// fresh process and remains rejected rather than filling one missing field.
		if !persistentSource.HasDisplayGateA && !persistentSource.HasAnchorX {
			persistentSource = battle.InitialNativeMapHUDPersistentState()
		}
		hud, ok := persistentSource.MaterializeRuntime(byte(inherited.DisplayGateB))
		if !ok || !candidate.MaterializeNativeMapHUDState(hud.DisplayGateA, hud.DisplayGateB, hud.AnchorX) {
			g.loadErr = "native map runtime HUD persistent state is incomplete"
			return false
		}
	}
	persistentCandidate := g.nativeMapHUDPersistent
	if candidate.HasNativeMapHUDState &&
		!persistentCandidate.CaptureNativeMapHUD(candidate.NativeMapHUDState) {
		g.loadErr = "native map runtime HUD persistent capture failed"
		return false
	}
	g.st.NativeMapViewState = candidate.NativeMapViewState
	g.st.HasNativeMapViewState = true
	g.st.NativeMapRangeMode = candidate.NativeMapRangeMode
	g.st.HasNativeMapRangeModeState = true
	g.st.NativeMapHUDState = candidate.NativeMapHUDState
	g.st.HasNativeMapHUDState = candidate.HasNativeMapHUDState
	g.nativeMapHUDPersistent = persistentCandidate
	// 戰前 handler 把游標聚焦到記錄 0 之後，第一次重繪就走 0x1ACF3→0x1AD2A：兩個閘門都開
	// 時 anchor 依可見游標決定。第七章 battle_start（可見游標 (2,7)）的原版 checkpoint
	// 小窗已經在右側；只靠繼承的 anchor 1 會畫在左側（r3 seq 60 差 4617 px）。
	g.st.AdvanceNativeMapHUDAnchor(entryView.VisibleCursorX, entryView.VisibleCursorY)
	g.nativeMapHUDPersistent.CaptureNativeMapHUD(g.st.NativeMapHUDState)
	g.syncNativeMapView()
	return true
}

// applyFieldOwnAttackRanges 讓 FDFIELD 直接登場的我方記錄（raw +6==2、不在持久名冊裡，
// 例如第八章 group 0 的洛娜）和 LOAD 進來的名冊用同一條射程規則：地圖單位檔沒有射程
// 欄位，沒有這一步就一律是 1，裝槍的單位在距離 2 的敵人前面攻擊不可選（原版 r1 seq 94
// 可以攻擊）。已經有射程的單位（名冊、劇本手寫值）不動。
func (g *Game) applyFieldOwnAttackRanges() {
	if g.st == nil {
		return
	}
	for _, units := range [][]*battle.Unit{g.st.Units, g.st.Roster} {
		for _, u := range units {
			if u == nil || !u.HasNativeRecordByte6 || u.NativeRecordByte6 != 2 ||
				u.AtkMin != 0 || u.AtkMax != 0 {
				continue
			}
			campaign.ApplyEquippedAttackRange(u, g.shopItemStats)
		}
	}
}

// captureNativeMapHUDPersistence runs before a campaign node can clear or
// replace the previous battle state. The original carries gate A and anchor
// across nodes, but not the transient gate B.
func (g *Game) captureNativeMapHUDPersistence() {
	if g == nil || g.st == nil || !g.st.HasNativeMapHUDState {
		return
	}
	g.nativeMapHUDPersistent.CaptureNativeMapHUD(g.st.NativeMapHUDState)
}

// resetBattle 重開一場戰鬥(campaign battle 節點;敗北重試也走這裡)。
func (g *Game) resetBattle(unitsPath, scnPath string) {
	continueNativeCh23Stage := g.nativeMapAssets != nil && g.nativeMapAssets.MapIndex == 23 && g.nativeCh23State != nil &&
		len(g.storyActors) > 0 && g.storyRosterPath == unitsPath && g.storyPartyScenario == scnPath
	g.cancelNativeCommand32Presentation()
	g.cancelNativeCommand33Presentation()
	g.resetActionOverlayLifecycle()
	g.nativeContinueOpeningConfirm = false
	g.nativeCurrentSavePlain = nil
	g.nativeSystemCursorOverlay = false
	g.nativeCh20SkyKey = nil
	if !continueNativeCh23Stage {
		g.nativeCh23State = nil
		g.nativeMapClock.Reset()
	}
	g.nativeCh23Loop = nil
	g.native2189A = nil
	g.nativeUnitPresent = nil
	g.nativeCh28PostPresent = nil
	g.nativeCh22Reload = nil
	g.indexedTransition = nil
	g.spawnIntroTransition = nil
	g.nativeTurnStaging = nil
	g.nativeFullDACWhite = false
	g.nativeFullDACBlack = false
	g.nativeMapWork, g.nativeMapVGA = nil, nil
	if unitsPath == "" {
		unitsPath = "assets/map0_units.json"
	}
	// A verified pre-handler LOADCH owns the same runtime array used by the
	// following battle. Preserve it only when both editable source paths match
	// exactly; direct/debug starts and unrelated scene maps still rebuild.
	adoptHandlerState := len(g.storyActors) > 0 &&
		g.storyRosterPath == unitsPath &&
		g.storyPartyScenario == scnPath
	if g.cutsceneLog {
		fmt.Fprintf(os.Stderr, "[cutscene] battle adopt=%v actors=%d roster=%q/%q scenario=%q/%q\n",
			adoptHandlerState, len(g.storyActors), g.storyRosterPath, unitsPath, g.storyPartyScenario, scnPath)
	}
	handlerActors := g.storyActors
	handlerRoster := g.storyRoster
	g.storyActors, g.storyRoster, g.storySpawned = nil, nil, nil
	g.storyCompositionEventBytes = nil
	g.storyRosterPath, g.storyPartyScenario = "", ""
	if st, err := battle.Load(assetPath(unitsPath)); err == nil {
		g.st = st
		if err := g.bindNativeFutureItemRows(st); err != nil {
			g.loadErr = "native future constructor item rows: " + err.Error()
			return
		}
		if err := g.bindNativeMovementCostRows(st); err != nil {
			g.loadErr = "native movement rows: " + err.Error()
			return
		}
		g.bindCommandLearn(st)
		g.bindNativeCommandBook(st)
		g.bindNativeCommandResistances(st)
	}
	g.result, g.sel, g.reach, g.moved = "", nil, nil, false
	g.atk, g.walk, g.dialog, g.msg = nil, nil, nil, ""
	g.sc = nil // scenario 空 = 無劇本(FDFIELD roster 全員照 units.json 登場;不 fallback ch01——
	// ch01 的 initial_groups/party/deploy 是 map0 專屬,錯配到他章會讓單位消失。每章 stub 見 worklist)
	if g.st != nil && scnPath != "" {
		if sc, err := battle.LoadScenario(assetPath(scnPath)); err == nil {
			// Scenario owns chapter-specific combat statistics, but its party list
			// is filtered by the permanent membership established by JOIN.  A
			// direct chapter/debug start has no JOIN history and therefore keeps
			// the authored scenario party intact.
			if !(adoptHandlerState && g.nativeChapterRestore != nil) {
				filterScenarioParty(sc, g.battlePartyMembers())
				partyOrder := g.partyJoinOrder
				if len(g.partyDeploy) != 0 {
					partyOrder = g.loadCHPartyOrder(nil)
				}
				if err := reorderScenarioParty(sc, partyOrder); err != nil {
					g.loadErr = "scenario party order: " + err.Error()
					return
				}
			}
			if adoptHandlerState && !sc.RuntimeAppendGroups {
				// Matching asset paths alone do not prove that the following battle
				// consumes the handler's partial runtime array.  Without the
				// explicit runtime-append contract, rebuild the authored battle
				// state and keep the boundary fail-closed rather than calling
				// AdoptHandlerBattleState on an incompatible scenario.
				adoptHandlerState = false
				if continueNativeCh23Stage {
					g.nativeCh23State = nil
					g.nativeMapClock.Reset()
				}
			}
			g.sc = sc
			g.bindNativeDeathPrograms()
			if adoptHandlerState {
				// 只有 runtime-append scenario 可用 handler 前置陣列取代 authored state。
				// 若在讀到 scenario 合約前就取代，後續 fallback 即使關閉採用旗標，
				// handler 單位仍會殘留，普通 spawn_party 便會重複加入玩家隊伍。
				remainingRoster := pruneHandlerMaterializedRoster(handlerActors, handlerRoster)
				g.st.Units = nil
				g.st.Roster = make([]*battle.Unit, len(remainingRoster))
				for i := range remainingRoster {
					g.st.Roster[i] = &remainingRoster[i]
				}
				g.st.NativeMapSelectorCache = nil
				g.st.NativeMapSelectorError = nil
				actors := make([]*battle.Unit, len(handlerActors))
				for i := range handlerActors {
					actors[i] = &handlerActors[i]
				}
				if err := g.st.AppendNativeMapSelectorBatch(actors); err != nil {
					g.loadErr = "handler battle roster: " + err.Error()
					return
				}
				if err := sc.AdoptHandlerBattleState(g.st); err != nil {
					g.loadErr = "handler battle scenario: " + err.Error()
					return
				}
			} else {
				dialogue, err := sc.SetupChecked(g.st)
				if err != nil {
					g.loadErr = "scenario setup: " + err.Error()
					return
				}
				g.dialog = append(g.dialog, dialogue...)
			}
			g.initializeEquipmentBases(g.st)
			g.applyScenarioPartyJoins()
			g.applyPersistentParty(g.st)
			g.focusOnParty()
		}
	}
}

type handlerRosterOriginKey struct {
	group        int
	x, y, rawKey uint16
}

// pruneHandlerMaterializedRoster removes only FDFIELD rows already copied by
// the immediately preceding LOADCH. Persistent party constructors have no
// NativePositionRecord and are intentionally ignored. Matching the immutable
// raw position/key provenance rather than current X/Y keeps staged movement
// from duplicating an initial group at the battle handoff.
func pruneHandlerMaterializedRoster(actors, roster []battle.Unit) []battle.Unit {
	want := make(map[handlerRosterOriginKey]int)
	for _, actor := range actors {
		if !actor.HasNativePositionRecord {
			continue
		}
		key := handlerRosterOriginKey{
			group: actor.Group, x: actor.NativePositionRecord.XWord,
			y: actor.NativePositionRecord.YWord, rawKey: actor.NativePositionRecord.RawKey,
		}
		want[key]++
	}
	remaining := make([]battle.Unit, 0, len(roster))
	for _, row := range roster {
		if row.HasNativePositionRecord {
			key := handlerRosterOriginKey{
				group: row.Group, x: row.NativePositionRecord.XWord,
				y: row.NativePositionRecord.YWord, rawKey: row.NativePositionRecord.RawKey,
			}
			if want[key] > 0 {
				want[key]--
				continue
			}
		}
		remaining = append(remaining, row)
	}
	// A SPAWN beat consumes its FDFIELD source rows before this boundary, so a
	// materialized actor may legitimately have no row left to remove. Exact
	// provenance matches are removed when present; unmatched rows stay pending.
	return remaining
}

// bindNativeCommandBook gives each freshly loaded battle the immutable raw
// ABI table.  It never derives records from the legacy SpellBook.
func (g *Game) bindNativeCommandBook(st *battle.State) {
	if st == nil {
		return
	}
	st.NativeCommandBook = append([]battle.NativeCommandRecord(nil), g.nativeCommandBook...)
}

// bindNativeMovementCostRows 將有機會進入 AI runner 的每個 battle state 綁定
// 版本化 0x4e555 表。缺少或格式錯誤時，在 mode 2 窄切片嘗試以正規化移動成本
// 取代原始成本前先停止。
func (g *Game) bindNativeMovementCostRows(st *battle.State) error {
	if st == nil {
		return fmt.Errorf("native movement rows: nil battle state")
	}
	rows, err := battle.LoadNativeMovementCostRows(
		assetPath("assets/data/native_movement_cost_rows.json"),
	)
	if err != nil {
		return err
	}
	return st.BindNativeMovementCostRows(rows)
}

func (g *Game) bindNativeCommandResistances(st *battle.State) {
	if st == nil || len(g.nativeCommandResistances) == 0 {
		return
	}
	st.NativeCommandResistances = make(map[int]int, len(g.nativeCommandResistances))
	for classID, raw := range g.nativeCommandResistances {
		st.NativeCommandResistances[classID] = raw
	}
}

// bindCommandLearn makes every newly loaded battle state use the same
// explicit editable export. A missing table leaves the state fail-closed;
// it never falls back to the legacy normalized Spells list.
func (g *Game) bindCommandLearn(st *battle.State) {
	if st != nil {
		st.Balance = g.balance
	}

	if st != nil && g.commandLearn != nil && g.commandLearnSelectors != nil {
		st.CommandLearn = g.commandLearn
		st.CommandLearnSelectors = g.commandLearnSelectors
	}
	if st != nil && g.nativeGrowthRows != nil {
		st.NativeGrowthRows = g.nativeGrowthRows
	}
	if st != nil {
		st.NativeGrowthRollObserver = g.growthRollObserver
	}
}

// applyPersistentParty overlays the post-battle roster snapshot on freshly
// materialized player units while preserving this scenario's deployment,
// camp/group and on-field state. Original 0x11506 matches on charID; remake
// player Fig is the same stable 0..31 identity used by JOIN.
func (g *Game) applyPersistentParty(st *battle.State) {
	if st == nil || len(g.partyRoster) == 0 {
		return
	}
	for _, dst := range st.Units {
		if dst == nil || dst.Camp != battle.Own {
			continue
		}
		if src, ok := g.partyRoster[dst.Fig]; ok {
			applyPersistentStats(dst, &src)
		}
	}
}

func (g *Game) initializeEquipmentBases(st *battle.State) {
	if st == nil || g.shopItemStats == nil {
		return
	}
	for _, u := range st.Units {
		if u != nil && u.Camp == battle.Own {
			campaign.InitializeEquipmentBase(u, g.shopItemStats)
		}
	}
}

// seedPersistentPartyFromLoadCH materializes the remake counterpart of the
// persistent records already created by preceding native JOIN calls. Existing
// records always win, preserving battle/shop/class-change progress. This is a
// normal-campaign bridge, not FD2.SAV byte compatibility.
func (g *Game) seedPersistentPartyFromLoadCH(
	order []int,
	units []*battle.Unit,
) error {
	if len(order) == 0 || len(units) != len(order) {
		return fmt.Errorf(
			"LOADCH party/order length mismatch: units=%d order=%d",
			len(units), len(order),
		)
	}
	if g.partyRoster == nil {
		g.partyRoster = make(map[int]battle.Unit, len(order))
	}
	for i, id := range order {
		unit := units[i]
		if unit == nil || unit.Fig != id || !g.partyMembers[id] {
			return fmt.Errorf(
				"LOADCH party slot %d does not match joined identity %d",
				i, id,
			)
		}
		if _, exists := g.partyRoster[id]; exists {
			continue
		}
		materialized, err := g.materializeNativeJoinPersistentUnit(id, *unit)
		if err != nil {
			return err
		}
		g.partyRoster[id] = cloneNativeShopUnit(materialized)
	}
	return nil
}

func (g *Game) materializeNativeJoinPersistentUnit(id int, base battle.Unit) (battle.Unit, error) {
	if g == nil {
		return battle.Unit{}, fmt.Errorf("native JOIN constructor owner is unavailable")
	}
	if !g.hasNativeJoinConstructor {
		table, err := campaign.LoadNativeJoinConstructorTable(assetPath("assets/data/native_join_constructor.json"))
		if err != nil {
			return battle.Unit{}, fmt.Errorf("native JOIN constructor table: %w", err)
		}
		g.nativeJoinConstructor = table
		g.hasNativeJoinConstructor = true
	}
	if len(g.nativeJoinItemEffectRows) == 0 {
		rows, err := battle.LoadNativeItemEffectRowPrefix(
			assetPath("assets/data/native_item_effect_rows.json"),
		)
		if err != nil {
			return battle.Unit{}, fmt.Errorf("native JOIN item effect rows: %w", err)
		}
		g.nativeJoinItemEffectRows = rows
	}
	return g.nativeJoinConstructor.MaterializePersistentUnitOn(
		g.nativeJoinResidualRecord(), id, base, g.nativeJoinItemEffectRows,
	)
}

// nativeJoinResidualRecord 回 sub_112A5 這次要寫的那一格在寫入前的內容：持續名冊是
// 0x10010 從 LOAD 的槽整批還原的，count 之後的格子就是槽裡的 bytes；沒有 LOAD 基底
// 時，重製端使用零基底；這不代表原版新開局記憶體全零。首章正常 START
// 收據已觀察到非零殘值，保存限制見 fd2_ch01_flow_20261017.json。
// 索引 = 基底筆數 + 基底之後已加入的人數。
func (g *Game) nativeJoinResidualRecord() fdsave.PersistentRecord {
	if g == nil || g.nativeChapterSlotBaseline == nil {
		return fdsave.PersistentRecord{}
	}
	baseline := g.nativeChapterSlotBaseline
	count := int(baseline.Verified.RosterCount)
	if count < 0 || count > len(baseline.Records) {
		return fdsave.PersistentRecord{}
	}
	known := make(map[int]bool, count)
	for index := 0; index < count; index++ {
		known[int(baseline.Records[index].Raw[8])] = true
	}
	index := count
	for _, id := range g.partyJoinOrder {
		unit, ok := g.partyRoster[id]
		if !ok || !unit.HasNativeIdentity || known[unit.NativeIdentity] {
			continue
		}
		known[unit.NativeIdentity] = true
		index++
	}
	if index >= len(baseline.Records) {
		return fdsave.PersistentRecord{}
	}
	return baseline.Records[index]
}

func applyPersistentStats(dst, src *battle.Unit) {
	if dst == nil || src == nil {
		return
	}
	dst.Name, dst.ClsName, dst.ClassID, dst.Lv = src.Name, src.ClsName, src.ClassID, src.Lv
	dst.HP, dst.MaxHP, dst.MP, dst.MaxMP = src.HP, src.MaxHP, src.MP, src.MaxMP
	dst.AP, dst.DP, dst.DX = src.AP, src.DP, src.DX
	dst.HIT, dst.EV, dst.CritPct, dst.MV = src.HIT, src.EV, src.CritPct, src.MV
	dst.AtkMin, dst.AtkMax = src.AtkMin, src.AtkMax
	dst.BaseAP, dst.BaseDP, dst.BaseHIT, dst.BaseEV, dst.BaseMV = src.BaseAP, src.BaseDP, src.BaseHIT, src.BaseEV, src.BaseMV
	dst.BaseAtkMin, dst.BaseAtkMax, dst.EquipmentBaseSet = src.BaseAtkMin, src.BaseAtkMax, src.EquipmentBaseSet
	// Portrait 與 Fig 是目的端 constructor 的穩定 authored 身分／呈現欄位。
	// 原版 persistent record 沒有已證實的 portrait selector；它只在 +8 保存身分、
	// +7 保存可變 presentation selector，因此此處不可覆蓋兩者。
	if src.HasBattleFig {
		dst.BattleFig, dst.HasBattleFig = src.BattleFig, true
	}
	dst.MapSelectorKey, dst.HasMapSelectorKey = src.MapSelectorKey, src.HasMapSelectorKey
	dst.Exp, dst.ExpPerLevel = src.Exp, src.ExpPerLevel
	dst.Spells = append(dst.Spells[:0], src.Spells...)
	dst.NativeCommandMask = src.NativeCommandMask
	dst.NativeIdentity, dst.HasNativeIdentity = src.NativeIdentity, src.HasNativeIdentity
	dst.NativeRecordRace, dst.HasNativeRecordRace = src.NativeRecordRace, src.HasNativeRecordRace
	dst.NativeRecordClass, dst.HasNativeRecordClass = src.NativeRecordClass, src.HasNativeRecordClass
	dst.NativeTransient = src.NativeTransient
	dst.NativeRecordByte5, dst.HasNativeRecordByte5 = src.NativeRecordByte5, src.HasNativeRecordByte5
	dst.NativeRecordByte6, dst.HasNativeRecordByte6 = src.NativeRecordByte6, src.HasNativeRecordByte6
	dst.NativeRecordByte8, dst.HasNativeRecordByte8 = src.NativeRecordByte8, src.HasNativeRecordByte8
	dst.NativeRecordByte34, dst.HasNativeRecordByte34 = src.NativeRecordByte34, src.HasNativeRecordByte34
	dst.NativeRecordByte35, dst.HasNativeRecordByte35 = src.NativeRecordByte35, src.HasNativeRecordByte35
	dst.NativeRecordByte36, dst.HasNativeRecordByte36 = src.NativeRecordByte36, src.HasNativeRecordByte36
	// +0x42 is a raw persistent word used by ch15_post; preserve it only when
	// the source carries explicit provenance, never derive it from normalized HP.
	dst.NativeRecordWord42, dst.HasNativeRecordWord42 = src.NativeRecordWord42, src.HasNativeRecordWord42
	dst.NativeRecordWord46, dst.HasNativeRecordWord46 = src.NativeRecordWord46, src.HasNativeRecordWord46
	dst.Inventory = append(dst.Inventory[:0], src.Inventory...)
	dst.Equipped = append(dst.Equipped[:0], src.Equipped...)
	dst.InventorySlots = append(dst.InventorySlots[:0], src.InventorySlots...)
	dst.NativeInventoryFlags = append(dst.NativeInventoryFlags[:0], src.NativeInventoryFlags...)
}

// grantItemToParty projects original 0x1c220 + 0x1bb8c: scan runtime units in
// slot order, skip non-player camps and append an unequipped item to the first
// player inventory with room. If every player has eight items, the original
// silently drops the reward.
func (g *Game) grantItemToParty(itemID int) bool {
	if g.st == nil {
		return false
	}
	for _, unit := range g.st.Units {
		if unit == nil || unit.Camp != battle.Own || len(unit.Inventory) >= 8 {
			continue
		}
		if unit.AddInventoryItem(itemID, false) {
			return true
		}
	}
	return false
}

// partyHasItemID is the campaign projection used when only normalized Unit
// inventory values are available: it searches runtime slots 0..15 without a
// camp/activity filter, then falls back to the persistent roster at a
// node-boundary save/load. It is deliberately not called byte-identical to
// native 0x24b14: that routine first counts raw flag-bit7-clear cells and only
// scans the resulting prefix. battle.FindNativeInventoryItem is the exact raw
// adapter; this projection remains a compatibility path until runtime raw
// records are carried through the campaign boundary.
func (g *Game) partyHasItemID(itemID int) bool {
	if g.st != nil {
		if itemID >= 0 && itemID <= 0xff {
			if records, err := battle.NativeInventoryRecords(g.st.Units, 16); err == nil {
				unit, _, searchErr := battle.FindNativeInventoryItem(records, byte(itemID))
				return searchErr == nil && unit >= 0
			}
		}
		limit := len(g.st.Units)
		if limit > 16 {
			limit = 16
		}
		for _, unit := range g.st.Units[:limit] {
			if unit == nil {
				continue
			}
			for _, held := range unit.Inventory {
				if held == itemID {
					return true
				}
			}
		}
	}
	for _, unit := range g.partyRoster {
		for _, held := range unit.Inventory {
			if held == itemID {
				return true
			}
		}
	}
	return false
}

// applyInventoryRecipe projects the original ch20_post nested loops rather
// than normalising them into a friendlier "one of each" recipe. Each
// (item_id,runtime_slot) pair contributes at most one match; crafting happens
// only when the total equals RequiredMatches exactly. On success the first
// matching copy for every pair is removed in original item-then-slot order,
// then RewardItemID is granted by the normal 0x1c220 projection.
func (g *Game) applyInventoryRecipe(n *campaign.Node) (bool, error) {
	if n == nil || n.RewardItemID == nil || len(n.ItemIDs) == 0 || n.SlotCount <= 0 || n.RequiredMatches <= 0 {
		return false, fmt.Errorf("invalid recipe data")
	}
	if g.st == nil || len(g.st.Units) < n.SlotCount {
		return false, fmt.Errorf("runtime slots=%d, want at least %d", g.handlerUnitCount(), n.SlotCount)
	}
	find := func(unit *battle.Unit, itemID int) int {
		if unit == nil {
			return -1
		}
		for i, held := range unit.Inventory {
			if held == itemID {
				return i
			}
		}
		return -1
	}
	matches := 0
	for _, itemID := range n.ItemIDs {
		for slot := 0; slot < n.SlotCount; slot++ {
			if find(g.st.Units[slot], itemID) >= 0 {
				matches++
			}
		}
	}
	if matches != n.RequiredMatches {
		return false, nil
	}
	for _, itemID := range n.ItemIDs {
		for slot := 0; slot < n.SlotCount; slot++ {
			unit := g.st.Units[slot]
			if idx := find(unit, itemID); idx >= 0 {
				unit.RemoveInventoryIndex(idx)
			}
		}
	}
	g.grantItemToParty(*n.RewardItemID) // original silently drops the reward only if every player inventory is full
	return true, nil
}

// syncPartyFromBattle is the remake projection of original 0x11506. The EXE
// matches persistent records by raw +0x08 identity before copying its full
// 0x50-byte runtime record. When optional raw identities are present, this
// projection uses that exact key; records with an unknown raw key are skipped
// (fail closed). Records without raw identity retain the legacy Fig projection.
// It clears transient state/path bytes, restores
// active survivors to full HP and restores everyone's MP. Defeated/inactive
// members retain their zero HP. The projection snapshots JOIN member 0 as
// compatibility behavior; it is not byte-identical proof of native 0x11506.
func (g *Game) syncPartyFromBattle() error {
	_, err := g.syncPartyFromBattleRecords()
	return err
}

// syncPartyFromBattleRecords 回傳實際發布到持續隊伍的紀錄（record）數。一般戰後
// 呼叫維持既有相容行為；終局來源約束邊界另要求至少一筆，避免所有原始身分
// （raw identity）都不相符時帶著舊名冊靜默進入角色蒙太奇。
func (g *Game) syncPartyFromBattleRecords() (int, error) {
	if g.st == nil {
		return 0, fmt.Errorf("缺少已完成的戰場狀態")
	}
	candidate := make(map[int]battle.Unit, len(g.partyRoster))
	for id, member := range g.partyRoster {
		candidate[id] = member
	}
	var itemRows []byte
	synced := 0
	for index, current := range g.st.Units {
		if current == nil {
			continue
		}
		id := current.Fig
		rawIdentity, hasRawIdentity := current.NativeIdentity, current.HasNativeIdentity
		if !hasRawIdentity && current.HasNativeRecordByte8 {
			rawIdentity, hasRawIdentity = int(current.NativeRecordByte8), true
		}
		if hasRawIdentity {
			matched := false
			for rosterID, roster := range g.partyRoster {
				if roster.HasNativeIdentity && roster.NativeIdentity == rawIdentity {
					id, matched = rosterID, true
					break
				}
			}
			if !matched {
				continue
			}
		}
		if len(g.partyMembers) != 0 {
			if !g.partyMembers[id] {
				continue
			}
		} else if current.Camp != battle.Own {
			continue
		}
		snapshot := *current
		if hasRawIdentity {
			snapshot.NativeIdentity, snapshot.HasNativeIdentity = rawIdentity, true
		}
		snapshot.Spells = append([]int(nil), current.Spells...)
		// 0x11586／0x1158E：清六個 raw 暫態 bytes，+5 僅保留 inactive bit0。
		snapshot.NativeTransient = [battle.NativeTransientCount]byte{}
		if snapshot.HasNativeRecordByte5 {
			snapshot.NativeRecordByte5 &= 1
		}
		snapshot.Inventory = append([]int(nil), current.Inventory...)
		snapshot.Equipped = append([]bool(nil), current.Equipped...)
		snapshot.InventorySlots = append([]int(nil), current.InventorySlots...)
		snapshot.NativeInventoryFlags = append([]int(nil), current.NativeInventoryFlags...)
		if snapshot.MaxMP < snapshot.MP {
			snapshot.MaxMP = snapshot.MP
		}
		if snapshot.HasNativeRecordByte5 {
			if snapshot.NativeRecordByte5&1 == 0 {
				snapshot.HP = snapshot.MaxHP
			}
		} else if snapshot.OnField && snapshot.Alive() {
			snapshot.HP = snapshot.MaxHP
		}
		snapshot.MP = snapshot.MaxMP
		snapshot.Acted = false
		snapshot.OffX, snapshot.OffY = 0, 0
		// 0x11506 整筆抄回之後，JOIN 建構留下的殘值就被場上記錄取代。
		snapshot.NativeJoinPersistentPending = false
		// 0x11506 把 runtime 紀錄整筆抄回持續槽，+2／+3／+4 照抄當下的值：+2 是
		// 0x11019 的 FDICON 選擇器快取槽（第五章戰前事件登場的角色 10 是第 14 個
		// 鍵，存檔裡 +2=13，不是 runtime 索引 41）；+3 是戰後 layout（0x233c6）寫下的
		// 朝向，沒有 layout 的章在行動收尾（0x134E4）與死亡演出結尾（0x1DB65 第 12 格）
		// 都已歸零。第四章 r9 與第五章 r5 的酒店存檔收據各證實一種形狀。沒有原生
		// 快取槽出處的舊資料才退回 runtime 索引。
		if !snapshot.HasMapSelectorSlot {
			snapshot.MapSelectorSlot, snapshot.HasMapSelectorSlot = index, true
		}
		snapshot.BuffAPPct, snapshot.BuffDPPct = 0, 0
		snapshot.BuffHit, snapshot.BuffEV, snapshot.BuffTurns = 0, 0, 0
		snapshot.Sealed, snapshot.SealTurns = false, 0
		snapshot.Poisoned, snapshot.PoisonTurns = false, 0
		snapshot.Paralyzed, snapshot.ParalyzeTurns = false, 0
		// 0x115AC → sub_1145A：持續副本清暫態後，從基礎值與裝備重算。
		// 沒有原生出處的舊相容紀錄保留既有投影；正式原生紀錄缺欄位則拒收。
		if g.st.HasNativeRuntimeUnitProjection || snapshot.EquipmentBaseSet ||
			snapshot.HasNativeRecordRace || snapshot.HasNativeRecordClass {
			record, err := campaign.NativeShopEquipmentRecordForUnit(&snapshot)
			if err != nil {
				return 0, fmt.Errorf("sync_party record %d: %w", index, err)
			}
			if itemRows == nil {
				itemRows, err = battle.LoadNativeItemEffectRowPrefix(assetPath("assets/data/native_item_effect_rows.json"))
				if err != nil {
					return 0, fmt.Errorf("sync_party item rows: %w", err)
				}
			}
			if err := battle.ApplyNativeEquipmentRecalc(record, itemRows); err != nil {
				return 0, fmt.Errorf("sync_party record %d equipment: %w", index, err)
			}
			snapshot.AP = int(int16(binary.LittleEndian.Uint16(record[0x48:])))
			snapshot.DP = int(int16(binary.LittleEndian.Uint16(record[0x4a:])))
			snapshot.HIT = int(int16(binary.LittleEndian.Uint16(record[0x4c:])))
			snapshot.EV = int(int16(binary.LittleEndian.Uint16(record[0x4e:])))
		}
		candidate[id] = snapshot
		synced++
	}
	g.partyRoster = candidate
	return synced, nil
}

// resetPersistentRosterState mirrors native 0x25089, which is separate from
// the battle-to-roster projection.  The routine clears the persistent status
// byte and copies each member's max HP/MP into the current values before the
// next town/preparation or ending branch.
func (g *Game) resetPersistentRosterState() {
	for id, u := range g.partyRoster {
		u.Acted = false
		u.HP = u.MaxHP
		u.MP = u.MaxMP
		u.OffX, u.OffY = 0, 0
		u.BuffAPPct, u.BuffDPPct, u.BuffHit, u.BuffEV, u.BuffTurns = 0, 0, 0, 0, 0
		u.Sealed, u.SealTurns = false, 0
		u.Poisoned, u.PoisonTurns = false, 0
		u.Paralyzed, u.ParalyzeTurns = false, 0
		g.partyRoster[id] = u
	}
}

func (g *Game) applyScenarioPartyJoins() {
	if g.sc == nil {
		return
	}
	for _, id := range g.sc.TakePartyJoins() {
		if !campaign.JoinableCharacterID(id) {
			g.loadErr = fmt.Sprintf("scenario join_party:非法 player char_id=%d", id)
			continue
		}
		if _, exists := g.partyRoster[id]; exists {
			if g.partyMembers == nil {
				g.partyMembers = make(map[int]bool)
			}
			if !g.partyMembers[id] {
				g.partyMembers[id] = true
				g.partyJoinOrder = append(g.partyJoinOrder, id)
			}
			continue
		}
		if g.st == nil {
			g.loadErr = "scenario join_party:缺少戰場來源"
			return
		}
		var joined *battle.Unit
		for _, unit := range g.st.Units {
			// Native JOIN establishes permanent membership independently of the
			// actor's current camp colour. Many recruits are still Ally here.
			if unit != nil && unit.Fig == id {
				if joined != nil {
					g.loadErr = fmt.Sprintf("scenario join_party:角色%d有多筆場上記錄", id)
					joined = nil
					break
				}
				joined = unit
			}
		}
		if joined == nil && g.loadErr == "" {
			// 原版 JOIN 先建永久記錄，場上登場可以是後續動作。
			// 待登場名冊只提供原始身分相符的來源，不提前發布場上單位。
			for _, unit := range g.st.Roster {
				if unit == nil || !unit.HasNativeRecordByte8 || int(unit.NativeRecordByte8) != id {
					continue
				}
				if joined != nil {
					g.loadErr = fmt.Sprintf("scenario join_party:角色%d有多筆待登場來源", id)
					return
				}
				joined = unit
			}
		}
		if joined == nil {
			if g.loadErr == "" {
				g.loadErr = fmt.Sprintf("scenario join_party:找不到角色%d的我方記錄", id)
			}
			continue
		}
		base := cloneNativeShopUnit(*joined)
		g.initializeEquipmentBases(&battle.State{Units: []*battle.Unit{&base}})
		materialized, err := g.materializeNativeJoinPersistentUnit(id, base)
		if err != nil {
			g.loadErr = fmt.Sprintf("scenario join_party:角色%d persistent record: %v", id, err)
			continue
		}
		if g.partyRoster == nil {
			g.partyRoster = make(map[int]battle.Unit)
		}
		g.partyRoster[id] = cloneNativeShopUnit(materialized)
		if g.partyMembers == nil {
			g.partyMembers = make(map[int]bool)
		}
		if !g.partyMembers[id] {
			g.partyMembers[id] = true
			g.partyJoinOrder = append(g.partyJoinOrder, id)
		}
	}
}

// filterScenarioParty applies the campaign's JOIN membership to a freshly
// loaded battle scenario.  A nil/empty membership intentionally means a
// direct chapter/debug start, so the authored scenario party remains usable.
func filterScenarioParty(sc *battle.Scenario, members map[int]bool) {
	if sc == nil || len(members) == 0 {
		return
	}
	// 部署格跟槽位不跟角色：0x1088D 把出戰的持續記錄依序建成 runtime 記錄，第 i 筆
	// 站 FDFIELD 出場位置的第 i 格。這裡只把沒出戰的人拿掉，格子清單原封不動。
	party := sc.Party[:0]
	for _, member := range sc.Party {
		if members[member.Fig] {
			party = append(party, member)
		}
	}
	sc.Party = party
}

// battlePartyMembers returns the temporary roster selected by the original
// preparation screen, falling back to the permanent JOIN roster for direct
// starts and campaigns that have not reached a preparation node yet.
func (g *Game) battlePartyMembers() map[int]bool {
	if len(g.partyDeploy) != 0 {
		// sub_320FC keeps persistent record zero fixed and reorders only
		// selection-table entry i -> persistent record i+1. partyDeploy stores
		// those selectable flags, so add the fixed record without mutating the
		// editable selection set itself.
		members := make(map[int]bool, len(g.partyDeploy)+1)
		for id, selected := range g.partyDeploy {
			if selected {
				members[id] = true
			}
		}
		if len(g.partyJoinOrder) != 0 {
			members[g.partyJoinOrder[0]] = true
		}
		return members
	}
	return g.partyMembers
}

func (g *Game) setupPreparation(n *campaign.Node) {
	// 0x318AD exposes [0x53BFB]-1 flags. sub_320FC maps flag i to
	// persistent record i+1 and always leaves record zero in slot zero.
	// The fixed leader therefore must not consume one of the 15/19 choices.
	g.prepIDs = g.prepIDs[:0]
	if len(g.partyJoinOrder) > 1 {
		g.prepIDs = append(g.prepIDs, g.partyJoinOrder[1:]...)
	}
	seen := make(map[int]bool, len(g.prepIDs))
	if len(g.partyJoinOrder) != 0 {
		seen[g.partyJoinOrder[0]] = true
	}
	for _, id := range g.prepIDs {
		seen[id] = true
	}
	for id := range g.partyRoster {
		if !seen[id] {
			g.prepIDs = append(g.prepIDs, id)
			seen[id] = true
		}
	}
	g.prepSel = 0
	g.prepSelecting = false
	g.prepRecordSlots = false
	g.prepRecordSlotSel = 0
	g.prepConfirm = false
	g.prepConfirmSel = 0
	g.prepRequiredMissing = nil
	g.nativeClassUIJob = nil
	g.resetNativeClassUIPulse()
	g.prepLimit = 15
	if n != nil && n.PartyLimit > 0 {
		g.prepLimit = n.PartyLimit
	}
	// Direct EXE evidence: 0x318ad uses 0x13 instead of 0x0f after the
	// late-game chapter threshold. Keep this fallback editable via PartyLimit.
	if g.prepLimit == 15 && g.camp != nil {
		if strings.HasSuffix(g.camp.Cur, "28") || strings.HasSuffix(g.camp.Cur, "29") || strings.HasSuffix(g.camp.Cur, "30") {
			g.prepLimit = 19
		}
	}
	// 0x318c7 calls memset(flags, 0, 30) on every entry. A previous battle's
	// deployment and the remake save projection therefore cannot preselect
	// this native selection pass.
	g.partyDeploy = make(map[int]bool)
	if n == nil || n.Cancel == "" {
		// 0x2cc04 clears the complete VGA target before the standalone
		// FDTXT 0x19a record prompt.
		g.prepPromptSource = make([]byte, 320*200)
		g.prepTownSource = nil
	} else if len(g.prepPromptSource) != 320*200 {
		// A town-backed prompt must retain its actual town frame; never
		// substitute a black or modern background for missing provenance.
		g.prepPromptSource = nil
	}
	g.beginNativePreparationPromptOpening()
}

func (g *Game) preparationSelected() int {
	n := 0
	for _, selected := range g.partyDeploy {
		if selected {
			n++
		}
	}
	return n
}

// togglePreparationSelection is the production owner for the Enter branch of
// the 0x318ad selection loop.  It changes only the current editable deployment
// flag and enters the verified 0x31d3c confirmation owner at the exact quota.
func (g *Game) togglePreparationSelection() bool {
	if !g.prepSelecting || g.prepSel < 0 || g.prepSel >= len(g.prepIDs) {
		return false
	}
	id := g.prepIDs[g.prepSel]
	g.partyDeploy[id] = !g.partyDeploy[id]
	if g.preparationSelected() == g.prepLimit {
		if err := g.packNativePreparationRoster(); err != nil {
			g.loadErr = err.Error()
			return false
		}
		g.prepSelecting = false
		missing, err := g.missingPreparationRequiredIdentity()
		if err != nil {
			g.loadErr = err.Error()
			return false
		}
		if missing != nil {
			g.prepRequiredMissing = missing
			if !g.beginNativePreparationRequiredOpening() {
				g.loadErr = "preparation required-character message assets unavailable"
				return false
			}
			return true
		}
		if err := g.frontNativePreparationRequiredRoster(); err != nil {
			g.loadErr = err.Error()
			return false
		}
		g.prepConfirm = true
		g.prepConfirmSel = 0
		g.beginNativePreparationConfirmationOpening()
	} else if g.partyDeploy[id] && g.prepSel+1 < len(g.prepIDs) {
		// 未修改原版晚期 LOAD trace 證實：選取一筆後會前進至下一筆。一般玩家因此
		// 可連按 Return 達到名額，不需要測試或 controller 直接寫游標。
		g.prepSel++
	}
	return true
}

// confirmPreparationDeparture 擁有 0x31D3C 的肯定分支；原生索引關框必須先於戰役
// 轉場完成，決定性玩家路徑測試與鍵盤輸入共用此 consumer。
func (g *Game) missingPreparationRequiredIdentity() (*int, error) {
	if g.camp == nil || g.camp.Node() == nil {
		return nil, nil
	}
	for _, required := range g.camp.Node().RequiredPartyIdentities {
		found := false
		for _, id := range g.prepIDs {
			if !g.partyDeploy[id] {
				continue
			}
			u, ok := g.partyRoster[id]
			if !ok || !u.HasNativeRecordByte8 {
				return nil, fmt.Errorf("preparation selected record %d lacks native +8 provenance", id)
			}
			found = found || int(u.NativeRecordByte8) == required
		}
		if !found {
			identity := required
			return &identity, nil
		}
	}
	return nil, nil
}

func (g *Game) confirmPreparationDeparture() bool {
	if g.camp == nil || !g.prepConfirm || g.prepConfirmSel != 0 {
		return false
	}
	after := func() {
		g.finishNativePreparationDeparture(func() {
			if g.camp.Advance("confirm") != "" {
				g.enterNode()
			}
		})
	}
	if !g.beginNativePreparationConfirmationClosing(after) {
		after()
	}
	return true
}

// acceptTownDeparturePrompt reproduces the 0x2d13d..0x2d161 caller gate.
// prepIDs models the selectable records (native [0x53bfb]-1); persistent
// record zero is fixed outside this list. At most cap selectable records skip
// 0x318ad and depart immediately. Larger rosters enter the zero-initialized
// selection pass.
func (g *Game) acceptTownDeparturePrompt() bool {
	if len(g.prepIDs) <= g.prepLimit {
		return true
	}
	g.restartPreparationSelection()
	return false
}

func (g *Game) restartPreparationSelection() {
	g.prepRecordSlots = false
	g.prepSelecting = true
	g.prepConfirm = false
	g.prepRequiredMissing = nil
	g.prepConfirmSel = 0
	g.nativeClassUIJob = nil
	g.resetNativeClassUIPulse()
	// 0x31930保存caller；選人與最終確認都沿用同一來源。
	g.partyDeploy = make(map[int]bool)
}

func (g *Game) setupChurch() {
	g.nativeClassUIJob = nil
	g.nativeChurchUIJob = nil
	g.churchSel = 0
	g.churchMode = "menu"
	g.churchIDs = nil
	g.churchRosterStart = 0
	g.churchVerticalStart = 0
	g.churchTransferSource = -1
	g.churchTransferItem = -1
	g.churchTransferItems = nil
	g.churchTransferDest = -1
	g.churchItemStart = 0
	g.churchReviveID = -1
	g.churchReviveFee = 0
	g.churchClassID = -1
	g.churchStatusID = -1
	g.churchStatusPanel = nil
	g.churchCommandPanel = nil
	g.churchStatusData = nil
	g.churchBranches = nil
	g.nativeChurchTextIndex = 585
	g.beginNativeChurchMenuOpening()
}

func (g *Game) churchTransferSourceIDs() []int {
	// The native branch keeps every occupied cell whose signed flag is
	// non-negative (including 0x40 equipped cells); only 0x80 reserved cells
	// are excluded. Raw constructor flags take precedence over projections.
	ids := make([]int, 0)
	for _, id := range g.partyJoinOrder {
		u, ok := g.partyRoster[id]
		if !ok {
			continue
		}
		if len(u.Equipped) != len(u.Inventory) {
			continue
		}
		for i := range u.Inventory {
			eligible := true
			if i < len(u.Equipped) {
				// Legacy JSON has no raw flags; preserve its conservative projection
				// until source provenance is available.
				eligible = !u.Equipped[i]
			}
			if len(u.NativeInventoryFlags) == 8 && len(u.InventorySlots) == 8 {
				var err error
				eligible, err = battle.NativeInventoryCompactEligible(u.NativeInventoryFlags, u.InventorySlots, i)
				if err != nil {
					eligible = false
				}
			}
			if eligible {
				ids = append(ids, id)
				break
			}
		}
	}
	return ids
}

func (g *Game) churchRosterIDs() []int {
	ids := make([]int, 0, len(g.partyJoinOrder))
	for _, id := range g.partyJoinOrder {
		if _, ok := g.partyRoster[id]; ok {
			ids = append(ids, id)
		}
	}
	return ids
}

func (g *Game) churchTransferItemSlots(id int) []int {
	u, ok := g.partyRoster[id]
	if !ok {
		return nil
	}
	if len(u.Equipped) != len(u.Inventory) {
		return nil
	}
	slots := make([]int, 0)
	for i := range u.Inventory {
		eligible := true
		if i < len(u.Equipped) {
			eligible = !u.Equipped[i]
		}
		if len(u.NativeInventoryFlags) == 8 && len(u.InventorySlots) == 8 {
			var err error
			eligible, err = battle.NativeInventoryCompactEligible(u.NativeInventoryFlags, u.InventorySlots, i)
			if err != nil {
				return nil
			}
		}
		if eligible {
			slots = append(slots, i)
		}
	}
	return slots
}

func (g *Game) churchTransferDestinationIDs(_ int) []int {
	ids := make([]int, 0, len(g.partyJoinOrder))
	for _, id := range g.partyJoinOrder {
		if _, ok := g.partyRoster[id]; ok {
			ids = append(ids, id)
		}
	}
	return ids
}

func (g *Game) churchCandidates(mode string) []int {
	if mode == "revive" {
		ids := make([]int, 0)
		for _, id := range g.partyJoinOrder {
			if u, ok := g.partyRoster[id]; ok && campaign.CanRevive(&u) {
				ids = append(ids, id)
			}
		}
		return ids
	}
	return campaign.ClassChangeCandidates(g.partyRoster, g.partyJoinOrder)
}

// reorderScenarioParty applies the original JOIN chronology before either a
// battle or handler cutscene constructs its runtime unit array. Chapter 0
// proves the order 0,9,4,30 rather than the authored battle-UI order 0,4,9,30,
// and later acting/post handlers address those construction slots.
//
// 部署格不跟著角色走：0x1088D 讓第 i 筆 runtime 記錄站 FDFIELD 出場位置的第 i 格，
// 所以 DeployCells 維持劇本（FDFIELD）順序，只有隊員順序改成 JOIN 順序。第六章
// 收據（parity-ch06 r3）：slot 1 悠妮站第 2 格 (7,23)、slot 2 亞雷斯站第 3 格 (10,25)，
// 而劇本裡亞雷斯排在悠妮前面。
func reorderScenarioParty(sc *battle.Scenario, joinOrder []int) error {
	if sc == nil || len(joinOrder) == 0 {
		return nil
	}
	if len(sc.DeployCells) != 0 && len(sc.DeployCells) < len(sc.Party) {
		return fmt.Errorf("JOIN reordering requires complete deploy cells, got %d for %d party members", len(sc.DeployCells), len(sc.Party))
	}
	byID := make(map[int]battle.PartyMember, len(sc.Party))
	for _, member := range sc.Party {
		byID[member.Fig] = member
	}
	ordered := make([]battle.PartyMember, 0, len(sc.Party))
	for _, id := range joinOrder {
		if member, ok := byID[id]; ok {
			ordered = append(ordered, member)
			delete(byID, id)
		}
	}
	if len(ordered) != len(sc.Party) {
		return fmt.Errorf("JOIN order covers %d of %d scenario party members", len(ordered), len(sc.Party))
	}
	sc.Party = ordered
	return nil
}

// focusOnParty 開局/戰鬥重開後把游標(=鏡頭中心)移到我方主角隊部署格的重心。
// 原鏡頭預設停在 (0,0),不對準的話玩家開局完全看不到主角隊(playfix #3)。
// 現有影片證據支持第一關開場含多幀人物走位，但確切起點、路徑與時序尚未閉合；
// 本函式只負責戰鬥控制權交接時把鏡頭對準已物化的我方隊伍，不宣稱重現該段演出。
func (g *Game) focusOnParty() {
	if g.st == nil {
		return
	}
	n, sx, sy := 0, 0, 0
	for _, u := range g.st.Units {
		if u.Camp == battle.Own && u.OnField {
			sx += u.X
			sy += u.Y
			n++
		}
	}
	if n > 0 {
		g.curX, g.curY = sx/n, sy/n
	}
}

func (g *Game) shopReceiverIDs(good campaign.Good) []int {
	ids := append([]int(nil), g.partyJoinOrder...)
	seen := map[int]bool{}
	for _, id := range ids {
		seen[id] = true
	}
	for id := range g.partyRoster {
		if !seen[id] {
			ids = append(ids, id)
		}
	}
	itemType, known := g.shopItemTypes[good.ID]
	out := ids[:0]
	for _, id := range ids {
		u, ok := g.partyRoster[id]
		if !ok {
			continue
		}
		if known && itemType < 0x20 && !campaign.CanEquip(u.ClassID, itemType, g.shopEquipTypes) {
			continue
		}
		out = append(out, id)
	}
	return out
}

func (g *Game) shopSellIDs() []int {
	ids := append([]int(nil), g.partyJoinOrder...)
	seen := map[int]bool{}
	for _, id := range ids {
		seen[id] = true
	}
	for id := range g.partyRoster {
		if !seen[id] {
			ids = append(ids, id)
		}
	}
	out := ids[:0]
	for _, id := range ids {
		if u, ok := g.partyRoster[id]; ok && len(u.Inventory) > 0 {
			out = append(out, id)
		}
	}
	return out
}

// continueApproximatePostbattle 在明確近似提示後只沿 authored graph 邊前進；
// 不合成原版 JOIN、獎勵、章節值或 handler 分支。
func (g *Game) continueApproximatePostbattle() bool {
	if g == nil || !g.approximatePostbattle || g.camp == nil {
		return false
	}
	g.approximatePostbattle = false
	g.msg = ""
	g.camp.Advance("")
	g.enterNode()
	return true
}

// campInput 處理 campaign 節點的輸入。回傳 true = 已攔截(擋掉戰場一般輸入)。
func (g *Game) campInput() bool {
	if g.camp == nil {
		return false
	}
	enter := keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace)
	n := g.camp.Node()
	if n == nil {
		return true // game over:鎖定
	}
	switch n.Type {
	case "story":
		return g.handleNativeStoryInput(n, nativeStoryInput{
			enter:  enter,
			escape: keyJustPressed(ebiten.KeyEscape),
		})
	case "cutscene":
		return g.handleNativeStoryInput(n, nativeStoryInput{
			enter:  enter,
			escape: keyJustPressed(ebiten.KeyEscape),
		})
	case "choice", "town":
		nativeTown := n.Type == "town" && n.NativeTownVariant != nil
		if nativeTown {
			if scanCode, ok := pressedNativeTownSecretScan(); ok &&
				g.revealNativeTownSecret(scanCode) {
				return true
			}
			if keyJustPressed(ebiten.KeyArrowRight) {
				g.moveNativeTownSelection(-1)
			}
			if keyJustPressed(ebiten.KeyArrowLeft) {
				g.moveNativeTownSelection(1)
			}
			g.applyPointerToNativeTown(*n.NativeTownVariant)
			if enter {
				if g.camp.ConfirmNativeTownSecret(g.campSel) {
					g.enterNode()
					return true
				}
				if g.campSel >= 0 && g.campSel < 5 {
					g.captureNativeTownCaller()
					g.camp.Advance(fmt.Sprintf("opt%d", g.campSel))
					g.enterNode()
				}
			}
			return true
		}
		if keyJustPressed(ebiten.KeyArrowUp) {
			g.stepCampaignMenu(campaign.MenuUp)
		}
		if keyJustPressed(ebiten.KeyArrowDown) {
			g.stepCampaignMenu(campaign.MenuDown)
		}
		g.applyPointerToChoiceMenu()
		selected, confirm := g.stepCampaignMenu(campaign.MenuTick)
		if enter {
			selected, confirm = g.stepCampaignMenu(campaign.MenuConfirm)
		}
		if confirm {
			g.camp.Advance(fmt.Sprintf("opt%d", selected))
			g.enterNode()
		}
		return true
	case "preparation", "church":
		if n.Type == "preparation" {
			return g.handleNativePreparationInput(nativePreparationInput{
				left:   keyJustPressed(ebiten.KeyArrowLeft),
				right:  keyJustPressed(ebiten.KeyArrowRight),
				up:     keyJustPressed(ebiten.KeyArrowUp),
				down:   keyJustPressed(ebiten.KeyArrowDown),
				enter:  enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
		}
		if g.nativeClassUIBlocksInput() || g.nativeChurchUIBlocksInput() {
			return true
		}
		if g.churchMode == "menu" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowLeft) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowRight) {
				delta = 1
			}
			g.handleNativeChurchMenuInput(nativeChurchMenuInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "status_roster" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowLeft) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowRight) {
				delta = 1
			} else if keyJustPressed(ebiten.KeyArrowUp) {
				delta = -2
			} else if keyJustPressed(ebiten.KeyArrowDown) {
				delta = 2
			}
			g.handleNativeChurchStatusInput(nativeChurchStatusInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "status_view" || g.churchMode == "status_commands" {
			ack := enter || keyJustPressed(ebiten.KeyEscape) ||
				keyJustPressed(ebiten.KeyBackspace)
			g.handleNativeChurchStatusInput(nativeChurchStatusInput{enter: ack})
			return true
		}
		if g.churchMode == "transfer_full" {
			g.handleNativeChurchTransferInput(nativeChurchTransferInput{
				enter: enter, escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "transfer_source" || g.churchMode == "transfer_item" || g.churchMode == "transfer_dest" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowLeft) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowRight) {
				delta = 1
			} else if keyJustPressed(ebiten.KeyArrowUp) {
				delta = -2
			} else if keyJustPressed(ebiten.KeyArrowDown) {
				delta = 2
			}
			g.handleNativeChurchTransferInput(nativeChurchTransferInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "revive_confirm" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowLeft) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowRight) {
				delta = 1
			}
			g.handleNativeChurchReviveInput(nativeChurchReviveInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "revive_empty" || g.churchMode == "revive_insufficient" {
			g.handleNativeChurchReviveInput(nativeChurchReviveInput{
				enter: enter, escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if g.churchMode == "class" || g.churchMode == "class_confirm" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowLeft) ||
				keyJustPressed(ebiten.KeyArrowUp) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowRight) ||
				keyJustPressed(ebiten.KeyArrowDown) {
				delta = 1
			}
			g.handleNativeChurchClassInput(nativeChurchClassInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		if keyJustPressed(ebiten.KeyEscape) {
			g.returnToNativeChurchMenu()
			return true
		}
		if g.churchMode == "revive" {
			delta := 0
			if keyJustPressed(ebiten.KeyArrowUp) {
				delta = -1
			} else if keyJustPressed(ebiten.KeyArrowDown) {
				delta = 1
			}
			g.handleNativeChurchReviveInput(nativeChurchReviveInput{
				delta: delta, enter: enter,
				escape: keyJustPressed(ebiten.KeyEscape),
			})
			return true
		}
		return true
	case "shop":
		if g.handleNativeShopInput(enter) {
			return true
		}
		goods := g.camp.ShopGoods()
		if g.shopEquipPrompt {
			// Original ESC at the equip prompt means "leave it unequipped";
			// the purchase still completes and money is deducted last.
			if enter || keyJustPressed(ebiten.KeyEscape) {
				u := g.partyRoster[g.shopEquipUnit]
				if enter {
					if err := campaign.EquipItem(&u, g.shopEquipSlot, g.shopItemStats); err != nil {
						g.msg = err.Error()
						return true
					}
					for len(u.Equipped) < len(u.Inventory) {
						u.Equipped = append(u.Equipped, false)
					}
					u.Equipped[g.shopEquipSlot] = true
				}
				g.gold = campaign.FinalizeGood(g.gold, g.shopPending)
				g.partyRoster[g.shopEquipUnit] = u
				g.shopEquipPrompt = false
				if message, ok := g.localeMessage("shop.purchase.success", g.shopPending.Name, g.shopPending.Price); ok {
					g.msg = message
				}
			}
			return true
		}
		if keyJustPressed(ebiten.KeyTab) {
			if g.shopMode == "sell" {
				g.shopMode = "buy"
			} else {
				g.shopMode = "sell"
			}
			g.shopSellPicking = false
			g.shopSellUnitSel, g.shopSellSlotSel = 0, 0
			return true
		}
		if g.shopMode == "sell" {
			ids := g.shopSellIDs()
			if g.shopSellPicking {
				u := g.partyRoster[ids[g.shopSellUnitSel]]
				if keyJustPressed(ebiten.KeyArrowUp) && g.shopSellSlotSel > 0 {
					g.shopSellSlotSel--
				}
				if keyJustPressed(ebiten.KeyArrowDown) && g.shopSellSlotSel < len(u.Inventory)-1 {
					g.shopSellSlotSel++
				}
				if keyJustPressed(ebiten.KeyEscape) {
					g.shopSellPicking = false
					return true
				}
				if enter && g.shopSellSlotSel < len(u.Inventory) {
					itemID := u.Inventory[g.shopSellSlotSel]
					price, ok := g.shopItemPrices[itemID]
					if !ok {
						g.msg = fmt.Sprintf("物品 %02Xh 沒有價格資料", itemID)
					} else if gold, err := campaign.SellSlot(g.gold, &u, g.shopSellSlotSel, price); err != nil {
						g.msg = err.Error()
					} else {
						campaign.RecomputeEquipment(&u, g.shopItemStats)
						g.gold, g.partyRoster[ids[g.shopSellUnitSel]] = gold, u
						if message, ok := g.localeMessage("shop.sell.success", itemID, price*3/4); ok {
							g.msg = message
						}
						if len(u.Inventory) == 0 {
							g.shopSellPicking = false
						}
						if g.shopSellSlotSel >= len(u.Inventory) && g.shopSellSlotSel > 0 {
							g.shopSellSlotSel--
						}
					}
				}
				return true
			}
			if keyJustPressed(ebiten.KeyArrowUp) && g.shopSellUnitSel > 0 {
				g.shopSellUnitSel--
			}
			if keyJustPressed(ebiten.KeyArrowDown) && g.shopSellUnitSel < len(ids)-1 {
				g.shopSellUnitSel++
			}
			if keyJustPressed(ebiten.KeyEscape) {
				g.shopMode = "buy"
				return true
			}
			if enter && len(ids) > 0 {
				g.shopSellPicking = true
				g.shopSellSlotSel = 0
			}
			return true
		}
		if g.shopPicking {
			if keyJustPressed(ebiten.KeyArrowUp) && g.shopRecipientSel > 0 {
				g.shopRecipientSel--
			}
			if keyJustPressed(ebiten.KeyArrowDown) && g.shopRecipientSel < len(g.shopRecipients)-1 {
				g.shopRecipientSel++
			}
			if keyJustPressed(ebiten.KeyEscape) {
				g.shopPicking = false
				return true
			}
			if enter && len(g.shopRecipients) > 0 {
				id := g.shopRecipients[g.shopRecipientSel]
				u := g.partyRoster[id]
				slot, err := campaign.ReserveGood(g.gold, &u, g.shopPending)
				if err != nil {
					g.msg = err.Error()
				} else {
					g.partyRoster[id] = u
					g.shopPicking = false
					if g.shopItemTypes[g.shopPending.ID] < 0x20 {
						g.shopEquipPrompt, g.shopEquipUnit, g.shopEquipSlot = true, id, slot
						if message, ok := g.localeMessage("shop.purchase.equip_prompt"); ok {
							g.msg = message
						}
					} else {
						g.gold = campaign.FinalizeGood(g.gold, g.shopPending)
						if message, ok := g.localeMessage("shop.purchase.success", g.shopPending.Name, g.shopPending.Price); ok {
							g.msg = message
						}
					}
				}
			}
			return true
		}
		if keyJustPressed(ebiten.KeyArrowUp) && g.shopSel > 0 {
			g.shopSel--
		}
		if keyJustPressed(ebiten.KeyArrowDown) && g.shopSel < len(goods)-1 {
			g.shopSel++
		}
		if enter && g.shopSel < len(goods) { // 購買
			gd := goods[g.shopSel]
			g.shopPending = gd
			g.shopRecipients = g.shopReceiverIDs(gd)
			g.shopRecipientSel = 0
			if len(g.shopRecipients) == 0 {
				if message, ok := g.localeMessage("shop.recipient.none"); ok {
					g.msg = message
				}
			} else {
				g.shopPicking = true
			}
		}
		if keyJustPressed(ebiten.KeyEscape) { // 離店
			g.leaveShop()
		}
		return true
	case "hotel":
		if g.nativeHotelMode != "" {
			return g.handleNativeHotelInput(currentNativeHotelInput(enter))
		}
		if keyJustPressed(ebiten.KeyArrowUp) && g.hotelSel > 0 {
			g.hotelSel--
		}
		if keyJustPressed(ebiten.KeyArrowDown) && g.hotelSel < 3 {
			g.hotelSel++
		}
		if keyJustPressed(ebiten.KeyEscape) {
			g.leaveHotel()
			return true
		}
		if enter {
			g.applyHotelServiceSelection(byte(g.hotelSel))
		}
		return true
	case "ending":
		return true
	case "battle":
		if g.result != "" && enter { // 勝敗後 Enter → 依結果轉場(敗北可走敗北路線)
			return g.confirmBattleResult()
		}
		return false // 戰鬥照常
	}
	return false
}

// confirmBattleResult consumes the already displayed battle result at the
// explicit Enter boundary.  Keeping this seam separate prevents tests and
// future input adapters from bypassing the same postbattle/campaign handoff
// used by the player-facing control path.
func (g *Game) confirmBattleResult() bool {
	if g == nil || g.camp == nil || g.result == "" {
		return false
	}
	if g.result == "lose" && g.camp.Node() != nil && g.camp.Node().NativeDefeatReturnTitle != nil {
		return false // 原生敗北自動返回標題，Enter 不得走相容 on_lose。
	}
	outcome := g.result
	current := g.camp.Node()
	// 第30戰的可編輯 ending edge明確要求保存最後隊伍，供來源約束 E1 的角色
	// 終局回顧使用；這是 remake 資料邊界，不冒稱原版 FD2.SAV ABI。
	if outcome == "win" && current != nil && current.EndingPartySnapshotOnWin {
		synced, err := g.syncPartyFromBattleRecords()
		if err == nil && synced == 0 {
			err = fmt.Errorf("完成的戰場沒有任何持續隊伍身分符合")
		}
		if err != nil {
			g.loadErr = "終局隊伍同步失敗: " + err.Error()
			g.msg = "最終戰結果尚未保存，流程已停止"
			return false
		}
	}
	// An empty next id is a valid terminal/game-over result; consume the same
	// Enter boundary and let enterNode observe the ended campaign.
	g.camp.Advance(outcome)
	// The result belongs to the battle node only.  Postbattle/cutscene and town
	// nodes must not inherit a stale win/lose overlay while they persist the
	// party and expose the next hub.
	g.result = ""
	g.enterNode()
	return true
}

// applyChurchClassChange is the runtime seam for the native class-change
// mutation. 0x31793 preselects exactly one target per candidate; the branch
// slice therefore contains one confirmation target, never a player menu.
// Candidate/target data stays editable and unknown growth rows fail
// closed before touching the persistent roster.
func (g *Game) applyChurchClassChange(branchIndex int) bool {
	if g.churchClassID < 0 || branchIndex < 0 || branchIndex >= len(g.churchBranches) {
		g.msg = "缺少有效轉職目標"
		return false
	}
	id := g.churchClassID
	u, ok := g.partyRoster[id]
	if !ok {
		g.msg = fmt.Sprintf("轉職角色不存在 id=%d", id)
		return false
	}
	branch := g.churchBranches[branchIndex]
	row, ok := g.classChangeGrowth[branch.Portrait]
	if !ok {
		g.msg = fmt.Sprintf("缺少轉職成長列 portrait=%02Xh", branch.Portrait)
		return false
	}
	className, err := g.localeEntities.ClassName(branch.ClassID)
	if err != nil {
		g.loadErr = "class change: " + err.Error()
		return false
	}
	displayName := u.Name
	if u.HasNativeIdentity {
		displayName, err = g.localeEntities.CharacterName(u.NativeIdentity)
		if err != nil {
			g.loadErr = "class change: " + err.Error()
			return false
		}
	}
	successMessage, ok := g.localeMessage("church.class_change.success", displayName, className)
	if !ok {
		return false
	}
	if err := campaign.ApplyClassChange(&u, branch.Portrait, branch.ClassID, branch.MobilityIncrement, row, g.rng, branch.InventoryIndex); err != nil {
		g.msg = err.Error()
		return false
	}
	u.ClsName = className
	campaign.RecomputeAfterClassChange(&u, g.shopItemStats)
	g.partyRoster[id] = u
	g.msg = successMessage
	g.churchMode, g.churchBranches, g.churchIDs = "class", nil, g.churchCandidates("class")
	g.churchSel = 0
	g.churchVerticalStart = 0
	return true
}

// leaveChurch is the editable campaign boundary for the church menu's Escape
// action. It never assumes a specific town or service return target.
func (g *Game) leaveChurch() {
	if g.camp == nil || g.camp.Node() == nil || g.camp.Node().Type != "church" {
		return
	}
	g.camp.Advance("")
	g.nativeTownHubReturn = true
	g.enterNode()
}

// reviveChurchUnit is the runtime seam for the native revive branch. Fee data
// and candidate filtering remain explicit; unknown class rows fail closed.
func (g *Game) reviveChurchUnit(id int) bool {
	u, ok := g.partyRoster[id]
	if !ok {
		g.msg = fmt.Sprintf("復活角色不存在 id=%d", id)
		return false
	}
	if !u.HasNativeRecordClass || int(u.NativeRecordClass) >= len(g.reviveFeeRates) {
		g.msg = fmt.Sprintf("復活費率缺少 raw class=%d", u.NativeRecordClass)
		return false
	}
	expectedCost, ok := g.nativeReviveFeeForUnit(u)
	if !ok {
		g.msg = fmt.Sprintf("復活費率缺少 raw class=%d", u.NativeRecordClass)
		return false
	}
	successMessage, ok := g.localeMessage("church.revive.success", u.Name, expectedCost)
	if !ok {
		return false
	}
	gold, cost, err := campaign.ReviveUnit(
		g.gold, &u, g.reviveFeeRates[int(u.NativeRecordClass)],
	)
	if err != nil {
		g.msg = fmt.Sprintf("復活費用 %d G：%v", cost, err)
		return false
	}
	g.gold, g.partyRoster[id] = gold, u
	g.msg = successMessage
	g.churchIDs = g.churchCandidates("revive")
	if g.churchSel >= len(g.churchIDs) {
		g.churchSel = 0
	}
	return true
}

// leaveShop is the campaign boundary for the shop's Escape/leave action. It
// deliberately delegates the next node to editable campaign data instead of
// assuming every shop returns to the same town.
func (g *Game) leaveShop() {
	if g.camp == nil || g.camp.Node() == nil || g.camp.Node().Type != "shop" {
		return
	}
	returnSelection := g.nativeShopVariant
	g.nativeShopUIJob = nil
	g.nativeShopMode = ""
	g.nativeShopVariant = 0
	g.camp.Advance("")
	g.nativeTownHubReturn = true
	g.enterNode()
	if n := g.camp.Node(); n != nil && n.Type == "town" &&
		(returnSelection == 1 || returnSelection == 3 ||
			returnSelection == 5) {
		// 0x2e341 returns to the same town selector that dispatched the
		// weapon/item/secret branch. In particular, DOSBox E2 confirms
		// secret variant 5 restores the revealed hidden selection 5.
		g.campSel = returnSelection
	}
}

// applyHotelServiceSelection is deliberately raw: official 0x2fc85 proves
// selector/resource/callee order, but not the high-level service names. It
// records the route for an eventual indexed/UI consumer and never mutates
// party, gold, or campaign state on its own.
func (g *Game) applyHotelServiceSelection(selector byte) bool {
	route, ok := fdother.ResolveNativeHotelServiceRoute(selector)
	if !ok {
		g.msg = fmt.Sprintf("旅館 raw selector %d 無效", selector)
		return false
	}
	g.hotelRoute, g.hotelHasRoute = route, true
	g.msg = "酒店介面素材不完整，保留目前狀態"
	return true
}

// leaveHotel returns through the authored campaign edge. It never assumes a
// specific town or converts an unresolved raw hotel callee into gameplay.
func (g *Game) leaveHotel() {
	if g.camp == nil || g.camp.Node() == nil || g.camp.Node().Type != "hotel" {
		return
	}
	g.nativeHotelMode = ""
	g.nativeHotelPromptReturn = false
	g.camp.Advance("")
	g.nativeTownHubReturn = true
	g.enterNode()
}

// stepCampaignMenu is the runtime seam for deterministic choice/town input
// traces. It owns only cursor state; the runner still owns editable option
// visibility and transition targets.
func (g *Game) stepCampaignMenu(event campaign.MenuEvent) (selected int, confirm bool) {
	if g.camp == nil {
		return 0, false
	}
	menu := campaign.MenuState{Selection: g.campSel, Count: len(g.camp.Visible())}
	selected, confirm = menu.Step(event)
	g.campSel = menu.Selection
	return selected, confirm
}

// ringInput 暫定四向命令選單 + 法術選單輸入。回傳 true = 已攔截。
// 方向配對已由 Docker Capstone 0x18d8c switch 釘死：↑0攻擊/←1法術/→2物品/↓3待機。
func (g *Game) ringInput() bool {
	g.pointerOverlayRejectsClick()
	enter := keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace)
	esc := keyJustPressed(ebiten.KeyEscape) || keyJustPressed(ebiten.KeyBackspace)
	if g.nativeSystemInfoUI != nil {
		if g.nativeSystemInfoUI.phase == "steady" && len(appendJustPressedKeys(nil)) != 0 {
			g.closeNativeSystemInfoUI()
		}
		return true
	}
	if g.nativeSystemEndTurnUI != nil && g.nativeClassUIJob != nil {
		return true
	}
	if g.nativeSystemEndTurnDelay > 0 {
		return true
	}
	if state := g.nativeSystemEndTurnUI; state != nil && state.treasure != nil && state.treasure.awaitAck {
		if enter || esc {
			state.treasure.awaitAck = false
			g.nativeSystemEndTurnDelay = 1
		}
		return true
	}
	if g.nativeSystemEndTurnConfirm {
		if g.nativeClassUIJob != nil {
			return true
		}
		if esc {
			g.cancelNativeSystemEndTurn()
			return true
		}
		if keyJustPressed(ebiten.KeyArrowLeft) && g.nativeSystemEndTurnUI != nil {
			g.nativeSystemEndTurnUI.choice = 0
		}
		if keyJustPressed(ebiten.KeyArrowRight) && g.nativeSystemEndTurnUI != nil {
			g.nativeSystemEndTurnUI.choice = 1
		}
		if enter {
			if g.nativeSystemEndTurnUI != nil && g.nativeSystemEndTurnUI.choice == 1 {
				g.cancelNativeSystemEndTurn()
			} else {
				g.confirmNativeSystemEndTurn()
			}
		}
		return true
	}
	if g.nativeSystemOptionsOpen {
		if !g.ring {
			g.nativeSystemOptionsOpen = false
			g.nativeSystemCursorOverlay = false
			return false
		}
		if g.actionOverlayBlocksInput() {
			return true
		}
		g.applyNativeOverlayDirectionInput()
		if esc {
			g.beginActionOverlayClose(func() {
				g.nativeSystemOptionsOpen = false
				g.nativeSystemCursorOverlay = false
				g.msg = ""
			})
			return true
		}
		if enter {
			if !g.toggleNativeSystemOption(g.ringSel) {
				g.msg = "原版系統設定值無效，未變更"
			}
			return true
		}
		return true
	}
	if g.nativeSystemNestedOpen {
		if !g.ring {
			g.nativeSystemNestedOpen = false
			g.nativeSystemCursorOverlay = false
			return false
		}
		if g.actionOverlayBlocksInput() {
			return true
		}
		g.applyNativeOverlayDirectionInput()
		if esc {
			g.beginActionOverlayClose(func() {
				g.nativeSystemNestedOpen = false
				g.nativeSystemCursorOverlay = false
				g.msg = ""
			})
			return true
		}
		if enter {
			if g.ringSel == 1 {
				g.activateNativeSystemDirectionOne()
				return true
			}
			if g.ringSel == 0 {
				state, err := g.prepareNativeSystemInfoUI()
				if err != nil {
					g.msg = "原版戰場資訊來源不完整，未開啟畫面"
					return true
				}
				g.beginActionOverlayClose(func() {
					g.nativeSystemNestedOpen = false
					g.nativeSystemCursorOverlay = false
					g.nativeSystemInfoUI = state
				})
				return true
			}
			if g.ringSel == 3 {
				if !g.beginNativeNestedSystemExit() {
					g.msg = "原版離場確認資產不完整，未離開遊戲"
				}
				return true
			}
			if g.ringSel == 2 {
				if !g.beginNativeNestedCurrentLoad() {
					g.msg = "原版目前戰況讀檔來源或資產不完整，保留目前戰場"
				}
				return true
			}
		}
		return true
	}
	if g.nativeSystemCursorOverlay {
		if !g.ring {
			g.nativeSystemCursorOverlay = false
			return false
		}
		if g.actionOverlayBlocksInput() {
			return true
		}
		g.applyNativeOverlayDirectionInput()
		if esc {
			g.beginActionOverlayClose(func() {
				g.nativeSystemCursorOverlay = false
				g.msg = ""
			})
			return true
		}
		if enter {
			if g.ringSel == 0 {
				if _, ok := g.nativeNestedSystemOverlayState(); !ok {
					g.msg = "原版巢狀系統選單圖格或狀態不完整"
					return true
				}
				g.beginActionOverlayClose(func() {
					g.nativeSystemNestedOpen = true
					g.beginActionOverlayOpen(0)
				})
				return true
			}
			if g.ringSel == 3 {
				if !g.beginNativeSystemEndTurn() {
					g.msg = "原版 END 確認資產不完整，未結束回合"
				}
				return true
			}
			if g.ringSel == 2 {
				if !g.nativeSystemOptionsReady() {
					g.msg = "原版系統設定圖格不完整，未開啟選單"
					return true
				}
				g.beginActionOverlayClose(func() {
					g.nativeSystemOptionsOpen = true
					g.beginActionOverlayOpen(0)
				})
				return true
			}
			if g.ringSel == 1 {
				g.activateNativeSystemDirectionOne()
				return true
			}
		}
		return true
	}
	if g.itemOpen {
		if g.sel == nil {
			g.itemOpen = false
			g.clearNativeItemPanel()
			return false
		}
		if g.stepNativeItemPanelAnimation() {
			return true
		}
		if g.nativeDeathRewardUI != nil {
			return g.handleNativeDeathRewardItemInput(nativeDeathRewardInput{
				up:      keyJustPressed(ebiten.KeyArrowUp),
				down:    keyJustPressed(ebiten.KeyArrowDown),
				left:    keyJustPressed(ebiten.KeyArrowLeft),
				right:   keyJustPressed(ebiten.KeyArrowRight),
				confirm: enter,
				cancel:  esc,
			})
		}
		if esc {
			g.beginNativeItemPanelClose()
			return true
		}
		if g.nativeItemPanel != nil {
			rawSlots := nativeItemRawSlots(g.sel)
			if len(rawSlots) == 0 {
				g.itemOpen = false
				g.beginActionOverlayOpen(g.ringSel)
				g.clearNativeItemPanel()
				return true
			}
			key := 0
			switch {
			case keyJustPressed(ebiten.KeyArrowUp):
				key = 72
			case keyJustPressed(ebiten.KeyArrowDown):
				key = 80
			case keyJustPressed(ebiten.KeyArrowLeft):
				key = 75
			case keyJustPressed(ebiten.KeyArrowRight):
				key = 77
			}
			if key != 0 {
				selected, _, err := battle.AdvanceNativeItemSelector(g.itemSel, len(rawSlots), key, true, 1)
				if err == nil && selected != g.itemSel {
					g.itemSel = selected
					g.refreshNativeItemPanel(g.sel)
				}
			}
			if enter {
				rawSlot := rawSlots[g.itemSel]
				occupied, itemID := g.nativeItemMenuSlot(g.sel, rawSlot)
				if !occupied {
					if message, ok := g.localeMessage("battle.item.empty_slot"); ok {
						g.msg = message
					}
					return true
				}
				row := itemID * battle.NativeItemEffectRowSize
				if row < 0 || row+battle.NativeItemEffectRowSize > len(g.nativeItemEffectRows) {
					if message, ok := g.localeMessage("battle.item.data_incomplete"); ok {
						g.msg = message
					}
					return true
				}
				_, result, err := battle.AdvanceNativeItemSelector(
					g.itemSel, len(rawSlots), 28, true,
					g.nativeItemEffectRows[row+0x0d],
				)
				if err != nil || result != battle.NativeItemSelectorConfirm {
					if message, ok := g.localeMessage("battle.item.unusable"); ok {
						g.msg = message
					}
					return true
				}
				if applied, applyErr := g.applyNativeImmediateItem(rawSlot, itemID); applyErr != nil {
					g.msg = fmt.Sprintf("物品 %02Xh：%v", itemID, applyErr)
					return true
				} else if applied {
					if message, ok := g.localeMessage("battle.item.effect_complete", itemID); ok {
						g.publishActionResultMessage(message)
					}
					return true
				}
				if targeting, targetErr := g.beginNativeTargetItem(rawSlot, itemID); targetErr != nil {
					g.msg = fmt.Sprintf("物品 %02Xh：%v", itemID, targetErr)
					return true
				} else if targeting {
					if message, ok := g.localeMessage("battle.item.choose_target", itemID); ok {
						g.publishActionResultMessage(message)
					}
					return true
				}
				if message, ok := g.localeMessage("battle.item.effect_unverified", itemID); ok {
					g.msg = message
				}
			}
			return true
		}
		if keyJustPressed(ebiten.KeyArrowUp) && g.itemSel > 0 {
			g.itemSel--
		}
		if keyJustPressed(ebiten.KeyArrowDown) && g.itemSel < 7 {
			g.itemSel++
		}
		if enter {
			occupied, itemID := g.nativeItemMenuSlot(g.sel, g.itemSel)
			if !occupied {
				if message, ok := g.localeMessage("battle.item.empty_slot"); ok {
					g.msg = message
				}
				return true
			}
			// 0x1bbdc case 0 delegates to 0x20c6f.  Its effect/target table
			// is not yet closed, so selection is visible but never mutates state.
			if message, ok := g.localeMessage("battle.item.effect_unverified", itemID); ok {
				g.msg = message
			}
			return true
		}
		return true
	}
	if g.nativeCommandOpen {
		if g.sel == nil {
			g.nativeCommandOpen = false
			return false
		}
		ids := g.sel.NativeCommandIDs()
		if esc {
			g.nativeCommandOpen = false
			g.beginActionOverlayOpen(g.ringSel)
			return true
		}
		if keyJustPressed(ebiten.KeyArrowUp) {
			g.nativeCommandSel = battle.NativeCommandGridMove(g.nativeCommandSel, len(ids), 0)
		}
		if keyJustPressed(ebiten.KeyArrowDown) {
			g.nativeCommandSel = battle.NativeCommandGridMove(g.nativeCommandSel, len(ids), 1)
		}
		if keyJustPressed(ebiten.KeyArrowLeft) {
			g.nativeCommandSel = battle.NativeCommandGridMove(g.nativeCommandSel, len(ids), 2)
		}
		if keyJustPressed(ebiten.KeyArrowRight) {
			g.nativeCommandSel = battle.NativeCommandGridMove(g.nativeCommandSel, len(ids), 3)
		}
		if enter && g.nativeCommandSel >= 0 && g.nativeCommandSel < len(ids) {
			id := ids[g.nativeCommandSel]
			if g.nativeCommandTargetSupported(id) && g.st != nil && len(g.st.NativeCommandBook) == 36 {
				record := g.st.NativeCommandBook[id]
				if id == 0 && len(g.st.NativeCommandResistances) == 0 {
					g.msg = "原始指令 0：抗性資料未驗證"
					return true
				}
				if g.sel.MP < record.MPCost {
					if message, ok := g.localeMessage("battle.mp.insufficient"); ok {
						g.msg = message
					}
					return true
				}
				if _, err := g.nativeCommandTargetUnitsFor(id); err == nil {
					if err := g.beginNativeCommandTargetSelection(id); err != nil {
						g.msg = fmt.Sprintf("原始指令 %d：target grid 無法 materialize", id)
						return true
					}
					g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：選擇目標", id))
					return true
				}
			}
			// Do not translate a raw command ID into legacy CastArea.  Native
			// 0x1cff0 is two-stage: record+3 picks a cursor candidate, then
			// record+4 builds the final effect list from the confirmed cursor.
			// Matching bytes in spells.json only prove the table identity for
			// IDs 0..35, not legacy target/effect equivalence.
			g.nativeCommandOpen = false
			g.beginActionOverlayOpen(g.ringSel)
			g.msg = fmt.Sprintf("原始指令 %d：目標／效果尚未驗證", id)
		}
		return true
	}
	if g.spellOpen { // 法術選單
		if g.sel == nil {
			g.spellOpen = false
			return false
		}
		if keyJustPressed(ebiten.KeyArrowUp) && g.spellSel > 0 {
			g.spellSel--
		}
		if keyJustPressed(ebiten.KeyArrowDown) && g.spellSel < len(g.sel.Spells)-1 {
			g.spellSel++
		}
		if esc {
			g.spellOpen = false
			g.beginActionOverlayOpen(g.ringSel)
		}
		if enter && g.spellSel < len(g.sel.Spells) {
			id := g.sel.Spells[g.spellSel]
			for i := range g.spells {
				if g.spells[i].ID == id {
					if g.sel.MP < g.spells[i].MP {
						if message, ok := g.localeMessage("battle.mp.insufficient"); ok {
							g.msg = message
						}
						return true
					}
					g.castSp = &g.spells[i]
					g.spellOpen = false
					if message, ok := g.localeMessage("battle.spell.target_prompt", g.spells[i].Name, g.spells[i].Dist); ok {
						g.publishActionResultMessage(message)
					}
					break
				}
			}
		}
		return true
	}
	if !g.ring || g.sel == nil {
		return false
	}
	if g.actionOverlayBlocksInput() {
		return true
	}
	// 環導航：方向寫入 [0x53c57] 的閘門在 sub_177FC 0x17835..0x17897，
	// 該方向的 availability 不為零時原版根本不改變選擇。
	g.applyNativeOverlayDirectionInput()
	if esc { // ESC = 取消(doc13):先播放0x176b4四幀，再退回移動前位置
		g.beginActionOverlayClose(func() {
			g.msg = ""
			if g.sel.X == g.selOrigX && g.sel.Y == g.selOrigY {
				g.clearNativePlayerMovement()
				g.sel, g.reach, g.moved = nil, nil, false
			} else {
				g.sel.SetMapPlacement(g.selOrigX, g.selOrigY, g.sel.Dir)
				g.moved = false
				g.reach = g.st.Reachable(g.sel)
				g.restorePlayerMovementCursor()
				if g.st.HasNativeMapViewState && nativeMapAssetsAvailable(g.nativeMapAssets) {
					if err := g.prepareNativePlayerMovement(g.sel); err != nil {
						g.loadErr = err.Error()
					}
				}
			}
		})
		return true
	}
	if enter {
		// 0x177fc accepts a direction only when its corresponding 0x18d8c
		// availability word is zero.  Rendering a disabled FDOTHER cell without
		// enforcing the same input gate would let the remake execute an action
		// the native chooser rejects.
		if !nativeActionSelectable(g.actionOverlayAvailability(), g.ringSel) {
			if message, ok := g.localeMessage("battle.command.unavailable"); ok {
				g.msg = message
			}
			return true
		}
		switch g.ringSel {
		case 0: // 攻擊 → 關環,進選目標(游標移到攻擊範圍內的敵人;範圍依武器射程,doc32)
			g.beginActionOverlayClose(g.beginPlayerAttackTargeting)
		case 1: // 法術(原版 0x1cff0；有法術者才可用)
			if ids := g.sel.NativeCommandIDs(); len(ids) > 0 && g.localeEntities != nil && len(g.nativeUIPalette) >= 0xce {
				// Native 0x18d8c disables its command action when raw unit+0x27
				// is nonzero.  NativeTransient[5] preserves exactly that byte;
				// legacy Sealed is a separate normalized compatibility status.
				if nativeCommandActionBlocked(g.sel) {
					if message, ok := g.localeMessage("battle.command.native_unavailable"); ok {
						g.msg = message
					}
					return true
				}
				g.beginActionOverlayClose(func() {
					g.nativeCommandOpen, g.nativeCommandSel = true, 0
				})
				return true
			}
			if len(g.sel.Spells) > 0 {
				if g.sel.Sealed {
					if message, ok := g.localeMessage("battle.spell.sealed"); ok {
						g.msg = message
					}
				} else {
					g.beginActionOverlayClose(func() {
						g.spellOpen, g.spellSel = true, 0
					})
				}
			} else {
				if message, ok := g.localeMessage("battle.spell.none"); ok {
					g.msg = message
				}
			}
		case 2: // 物品(原版 0x1bbdc；完整 item action 仍 fail-closed)
			g.beginActionOverlayClose(func() {
				g.itemOpen, g.itemSel = true, 0
				g.itemAnimStep, g.itemClosing = 0, false
				g.prepareNativeItemPanel(g.sel)
				if message, ok := g.localeMessage("battle.item.choose_slot"); ok {
					g.publishActionResultMessage(message)
				}
			})
		case 3: // 休息回復／格子互動(原版 0x13fd4→0x190ac)
			g.beginActionOverlayClose(g.finishSelectedWait)
		}
	}
	return true
}

// nativeCommandTargetSupported is deliberately a small whitelist.  These
// IDs have both the recovered two-stage target contract and a formal
// transaction owner; other command labels remain visible but fail closed at confirm.
func (g *Game) nativeCommandTargetSupported(id int) bool {
	switch id {
	case 0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35:
		return true
	default:
		return false
	}
}

// nativeCommandTargetUnits is the shared target-candidate projection for the
// command cursor and its renderer.  The selected raw command ID, rather than
// command 0 or a normalized spell, supplies the record+3 selection fields.
// Missing book/flags/actor state remains an error so UI cannot highlight or
// confirm a target from an unrelated record.
func (g *Game) nativeCommandTargetUnits() ([]*battle.Unit, error) {
	if g == nil {
		return nil, fmt.Errorf("native target command context unavailable")
	}
	return g.nativeCommandTargetUnitsFor(g.nativeCommandTargetID)
}

func (g *Game) nativeCommandTargetUnitsFor(id int) ([]*battle.Unit, error) {
	if g == nil || g.st == nil || g.sel == nil || !g.nativeCommandTargetSupported(id) {
		return nil, fmt.Errorf("native target command context unavailable")
	}
	if len(g.st.NativeCommandBook) != 36 {
		return nil, fmt.Errorf("native command book incomplete")
	}
	record := g.st.NativeCommandBook[id]
	flags, err := g.st.NativeCommandBaseFlags()
	if err != nil {
		return nil, err
	}
	if id == 23 {
		return battle.NativeAttackCandidates(g.st.W, g.st.H, battle.Cell{X: g.sel.X, Y: g.sel.Y}, record.SelectionMode, 1, record.TargetCode, flags, g.st.Units)
	}
	return battle.NativeCommandTargets(
		g.st.W, g.st.H,
		battle.Cell{X: g.sel.X, Y: g.sel.Y},
		record.SelectionMode, record.TargetCode,
		flags, g.st.Units,
	)
}

func (g *Game) materializeNativeCommandTargetField(record battle.NativeCommandRecord) error {
	if g == nil || g.st == nil || g.sel == nil {
		return fmt.Errorf("native command target field context unavailable")
	}
	flags, err := g.st.NativeCommandBaseFlags()
	if err != nil {
		return err
	}
	selectionMode := record.SelectionMode
	overlaySelector := battle.NativeMapOverlaySelectorFromRecordByte(byte(record.EffectMode))
	if selectionMode == 0 {
		// sub_1CFF0 0x1D366 fixes the actor-centered effect field before
		// confirmation; its overlay is1, not record+4 plus2.
		selectionMode, overlaySelector = record.EffectMode, 1
	}
	innerRadius := 0
	if record.ID == 23 {
		innerRadius = 1
	}
	fieldBytes, err := battle.NativeCommandTargetFieldBytes(
		g.st.W, g.st.H,
		battle.Cell{X: g.sel.X, Y: g.sel.Y},
		selectionMode, innerRadius, flags,
	)
	if err != nil || len(g.st.NativeTileBlitModes) != len(fieldBytes) {
		return fmt.Errorf("native command target field incomplete")
	}
	if record.EffectMode < 0 || record.EffectMode > 0xff ||
		!g.st.MaterializeNativeMapRangeMode(overlaySelector) {
		return fmt.Errorf("native command overlay selector invalid")
	}
	copy(g.st.NativeTileBlitModes, fieldBytes)
	return nil
}

func (g *Game) beginNativeCommandTargetSelection(id int) error {
	if g == nil || g.st == nil || len(g.st.NativeCommandBook) != 36 || !g.nativeCommandTargetSupported(id) {
		return fmt.Errorf("native command target context unavailable")
	}
	if err := g.materializeNativeCommandTargetField(g.st.NativeCommandBook[id]); err != nil {
		return err
	}
	g.nativeCommandOpen, g.nativeCommand0Targeting = false, true
	g.nativeCommandTargetID = id
	g.nativeCommand30SavedCursor = nil
	if id == 30 {
		saved := battle.Cell{X: g.curX, Y: g.curY}
		g.nativeCommand30SavedCursor = &saved
	}
	return nil
}

func (g *Game) cancelNativeCommandTargetSelection() {
	if g.nativeCommand0Targeting && g.st != nil {
		g.resetNativeTargetField()
		g.st.MaterializeNativeMapRangeMode(1)
	}
	g.castSp, g.nativeCommand0Targeting, g.nativeCommandOpen = nil, false, true
	g.nativeCommand30SavedCursor = nil
}

func (g *Game) resetNativeTargetField() bool {
	if g == nil || g.st == nil || g.st.W <= 0 || g.st.H <= 0 ||
		len(g.st.NativeTileBlitModes) != g.st.W*g.st.H {
		return false
	}
	// 0x4dbfc runs immediately after 0x115b6 returns.
	for i := range g.st.NativeTileBlitModes {
		g.st.NativeTileBlitModes[i] = 0xff
	}
	return true
}

func (g *Game) cancelNativeItemTargetModal() bool {
	if g == nil || g.st == nil || (!g.nativeItemTargeting && !g.nativeItemRelocating) {
		return false
	}
	g.resetNativeTargetField()
	g.st.MaterializeNativeMapRangeMode(1)
	g.nativeItemTargeting = false
	g.nativeItemRelocating = false
	g.nativeMovementCostRows = nil
	if g.nativeCommand23Relocating {
		g.nativeCommand23Relocating = false
		g.nativeCommandOpen = true
		return true
	}
	g.itemOpen = true
	// The native item panel remains the caller-owned parent while either
	// selector is active.  Redraw the retained panel state; re-preparing it
	// would clear the already loaded raw effect table before a second confirm.
	g.refreshNativeItemPanel(g.sel)
	return true
}

// finishSelectedWait 對應原版行動選單第四項「下／休息」。未移動時走
// 0x13fd4：current HP != max HP 且 raw +0x25/+0x26 都為零才增加
// floor(max HP/5)，不保證最少回復 1。其後 0x190ac 檢查當格寶物；
// 不是踩上格子立即開箱，也不是道具指令。
func (g *Game) finishSelectedWait() {
	u := g.sel
	if u == nil {
		return
	}
	g.ring = false
	if u.X == g.selOrigX && u.Y == g.selOrigY &&
		u.HP != u.MaxHP &&
		u.NativeTransient[3] == 0 &&
		u.NativeTransient[4] == 0 {
		heal := u.MaxHP / 5
		u.HP += heal
		if u.HP > u.MaxHP {
			u.HP = u.MaxHP
		}
	}
	if before, exists := g.st.TreasureAt(u.X, u.Y); exists {
		if g.st.HasNativeMapViewState && ((before.Kind == "item" && len(u.Inventory) < 8) || before.Kind == "gold") {
			if err := g.beginNativeTreasureItemPrompt(u, before); err != nil {
				g.loadErr = err.Error()
			}
			return
		}
		if got, ok := g.st.ClaimTreasure(u, u.X, u.Y); ok {
			if got.Kind == "gold" {
				g.gold += got.Value
				if message, ok := g.localeMessage("battle.treasure.gold", got.Value); ok {
					g.msg = message
				}
			} else {
				if message, ok := g.localeMessage("battle.treasure.item", got.Value); ok {
					g.msg = message
				}
			}
		} else if (before.Kind == "item" || before.Kind == "event") &&
			len(u.Inventory) >= 8 {
			if message, ok := g.localeMessage("battle.treasure.inventory_full"); ok {
				g.msg = message
			}
		}
	}
	g.finishSuccessfulUnitAction(u, func() {
		g.sel, g.reach, g.moved = nil, nil, false
	})
}

// finishSuccessfulUnitAction 對應 0x18890 外層在 action handler 成功返回後
// 才呼叫 selector1 的共同提交點。呼叫者必須先完成實際 mutation；取消、目標
// 不合法及 executor 錯誤不得抵達此處。after 保留各動作自己的介面清理。
func (g *Game) finishSuccessfulUnitAction(actor *battle.Unit, after func()) {
	if actor == nil {
		return
	}
	if g.beginNativeActionDeathPresentation(actor, after) {
		return
	}
	if g.st != nil {
		// 0x1DB65：行動結算後把 HP 歸零的記錄標成 +5＝1，指令傷害的擊殺才會從
		// AI 目標掃描與回合回復裡消失（第四章 r9 收據第 5 回合 0x13 的目標選擇）。
		g.st.MarkNativeDeadRecords()
	}
	// 0x134E4：每個行動收尾（0x13E77 的 AI 合流、0x1566A 攻擊路徑、玩家 0x18890）都把
	// **全部**記錄的 raw +3 歸零，不只行動者。掉落訊息（r6 seq 633）與升級對話（r4 seq
	// 968、r6 seq 1836）的底圖上攻擊者已是 pose 0；第十回合 event 25 的 ACTING 30 讓凱麗
	// 停在 pose 3，敵方第一個行動收尾就把她歸零（r6 seq 1962→1963）。冪等。
	g.resetAllNativeMapPoses()
	// 0x1AA1D 成功臂（在 0x18890 的 handler 裡、bit7 之前：r4 seq 279 攻擊者還沒變灰）：
	// 先播「得到 X」訊息（等鍵、關框），再回來收尾。
	if g.runPendingNativeDeathRewardMessages(actor, func() {
		g.finishSuccessfulUnitAction(actor, after)
		g.checkResult()
	}) {
		return
	}
	if g.runPendingNativeDeathRewards(func() {
		g.finishSuccessfulUnitAction(actor, after)
		g.checkResult()
	}) {
		return
	}
	// 死亡程式在攻擊演出之後、行動收尾之前執行（0x1CFF0 → 0x1B6B7／0x1AA1D）。
	if g.runPendingDeathPrograms(actor, func() {
		g.finishSuccessfulUnitAction(actor, after)
		g.checkResult()
	}) {
		return
	}
	// handler 成功返回臂（0x13512）：Acted、靜止姿態、+5 bit7。這些是冪等的，對話回來
	// 再進一次也不會變。
	actor.Acted = true
	playerActor := actor == g.sel || (!g.aiBusy && actor.HasNativeRecordByte6 && actor.NativeRecordByte6 == 2)
	if playerActor && g.st != nil && g.st.HasNativeMapViewState && actor.HasNativeRecordByte5 {
		actor.NativeRecordByte5 |= 0x80
	}
	// 0x11951 0x11CAC 重繪之後才 0x1196D 0x1E292：經驗／升級對話看到的是攻擊者已變灰、
	// 屍體已移除、姿勢已靜止的地圖（r4 seq 968、r6 seq 1836）；章節函式表、0x13565 自動
	// 換手與 0x1198A 格子事件都在它之後。
	if g.runPendingNativeLevelUpDialogues(func() {
		g.finishSuccessfulUnitAction(actor, after)
		g.checkResult()
	}) {
		return
	}
	if actor == g.sel {
		g.clearNativePlayerMovement()
	}
	if after != nil {
		after()
	}
	// 0x11985 的 0x13565 在 0x1198A 之前：最後一個我方單位收尾就直接進 0x1A30B 換手，
	// [0x51A8F] 在友軍 AI 迴圈第一筆（0x1D853）就被寫回 0xff，這次踏到的格子事件不會分派。
	if g.autoEndPlayerPhase(actor) {
		g.nativeFieldEventPending = nil
		return
	}
	// 0x1198A（玩家）／0x1D855 等（AI）：分派走行時記下的 selector 0 格子事件，或收尾格
	// 以 selector 1 查到的 event 61／75（0x18B0C／0x18B66 同樣寫 [0x51A8F]）。
	if g.dispatchNativeFieldEventPending(actor) {
		return
	}
	if g.beginNativeFieldEvent80(actor) {
		return
	}
	if g.beginNativeFieldEvent61(actor, nil) {
		return
	}
	g.beginNativeFieldEvent75(actor, nil)
}

// resetAllNativeMapPoses 是 0x134E4：對 [0x53BEB] 筆記錄逐筆 `+3 = 0`，再 delay(0x14) 毫秒。
func (g *Game) resetAllNativeMapPoses() {
	if g == nil || g.st == nil {
		return
	}
	for _, u := range g.st.Units {
		if u != nil && u.HasNativeMapPresentation {
			u.SetMapPose(nativeMapRestPose)
		}
	}
}

// autoEndPlayerPhase 是玩家控制器 0x117E7 在每個單位行動收尾（0x1E292 升級與
// 章節函式表之後、0x1198A 格子事件分派之前、0x11985）呼叫的 0x13565：掃全部 record，只要還有一筆
// `(+5 & 0x81)==0`、`+6==2`、`+0x26==0` 的單位就什麼都不做；一筆都沒有就直接
// 走 0x1A30B（與系統選單 END／YES 同一條路）換手。第四章原版收據
// （docs/data/ui-traces/parity-ch04.json）第 3 回合最後一個單位待機之後沒有送 END
// 就進了敵方回合，就是這一條。只有玩家自己的行動會觸發；AI 行動不在那個控制器裡。
func (g *Game) autoEndPlayerPhase(actor *battle.Unit) bool {
	if g == nil || g.st == nil || actor == nil || actor.Camp != battle.Own || g.aiBusy ||
		g.result != "" || g.nativeTurnStaging != nil || g.battleEvent != nil {
		return false
	}
	for _, u := range g.st.Units {
		if u == nil || u.Camp != battle.Own || !u.OnField || !u.Alive() || u.Acted {
			continue
		}
		if u.HasNativeRecordByte5 && u.NativeRecordByte5&0x81 != 0 {
			continue
		}
		if transient, ok := u.NativeTransientDuration(0x26); ok && transient != 0 {
			continue
		}
		return false
	}
	g.endTurn()
	return true
}

// awardDeathReward 在擊倒當下處理死亡效果：型態 0／1 直接給（只給原版陣營 2 的
// 擊殺者，見 grantNativeDeathReward），型態 2／3 登記成死亡程式，等行動收尾依記錄
// 順序執行。每個死亡 transition 只處理一次。
func (g *Game) awardDeathReward(dead, killer *battle.Unit) {
	if dead == nil || dead.Alive() {
		return
	}
	if g.deathRewarded == nil {
		g.deathRewarded = make(map[*battle.Unit]bool)
	}
	if g.deathRewarded[dead] {
		return
	}
	g.deathRewarded[dead] = true
	if r := dead.DeathReward; r != nil && (r.Type == 0 || r.Type == 1) {
		g.grantNativeDeathReward(r.Type, r.Value, killer)
	}
	g.queueNativeDeathProgram(dead, killer)
}

// walkAnim 沿路徑逐格行走(玩家/AI 移動;FDICON 方向走動幀 + OffX/OffY 內插)。
type walkAnim struct {
	u    *battle.Unit
	path []battle.Cell // 含起點
	seg  int           // 目前段:path[seg] → path[seg+1]
	tick int           // 原版 unit+4:每格 1..6，第7 tick提交目的格並直接接上下一段
	then func()        // 走完回呼(nil=玩家預設:開指令環)
	// followView：走行步進家族搬視圖。玩家自己的走行（then 為 nil）一定跟；敵方 AI
	// 走的是同一支 0x13488（0x14EC4），所以也跟；劇情走位另有 owner。
	followView bool
	// nil 保留既有 selector0；全軍移動明確帶 selector1。
	nativeEventSelector *byte
	// 全軍移動的 selector1 事件已在確認前預演；walk 到達指定格時暫停，
	// 由既有 event61／75 owner 完成後才續行。
	nativeGroupMarchEvents []battle.NativeSystemGroupMarchEvent
	nativeGroupMarchEvent  int
	nativeGroupMarchPaused bool
}

func (g *Game) stepBattleWalk() {
	w := g.walk
	if w == nil || g.m == nil {
		return
	}
	if w.nativeGroupMarchPaused {
		return
	}
	finish := func(pose int) {
		if w.nativeGroupMarchEvent != len(w.nativeGroupMarchEvents) {
			g.loadErr = "native system group-march ended before planned field events"
			g.walk = nil
			g.nativeSystemGroupMarch = nil
			return
		}
		last := w.path[len(w.path)-1]
		w.u.SetMapPlacement(last.X, last.Y, pose)
		g.walk = nil
		if w.then != nil {
			w.then()
		} else {
			g.moved = true
			g.beginBattleActionOverlay()
		}
	}
	for {
		if !g.stepBattleWalkSegment(w, finish) {
			return
		}
	}
}

// nativeMapGridMotionFrames 是原版每格發佈的 `+4` 動作幀數。dosgolem 收據
// （docs/data/ui-traces/fd2-map-walk-pose-20260909.json，10 萬指令粒度）量到
// 每格 `+4` 走 1..6，跨格那一幀 raw 座標換成新格、`+4` 同時重設為 1，中間
// **沒有** `+4 = 0`；只有整段抵達才是 pose 0／`+4` 0。24 px 的格子配六幀等於
// 每幀 4 px。
const nativeMapGridMotionFrames = 6

// stepBattleWalkSegment 推進一拍。回傳 true 表示這一拍只做了跨格提交、還要
// 在同一幀接著發佈下一段的第一拍（原版沒有跨格的 `+4 = 0` 幀）。
func (g *Game) stepBattleWalkSegment(w *walkAnim, finish func(pose int)) bool {
	if len(w.path) < 2 || w.seg >= len(w.path)-1 {
		// 沒有實際走過任何一格：保留目前姿態，不憑空補一次寫入。
		pose := w.u.Dir
		if pose < 0 || pose > 3 {
			pose = 0
		}
		finish(pose)
		return false
	}
	a, b := w.path[w.seg], w.path[w.seg+1]
	pose := dirToward(a.X, a.Y, b.X, b.Y)
	w.tick++
	if w.tick <= nativeMapGridMotionFrames {
		w.u.X, w.u.Y = a.X, a.Y
		w.u.SetMapPose(pose)
		w.u.OffX = float64(b.X-a.X) * float64(g.m.TileW) * float64(w.tick) / nativeMapGridMotionFrames
		w.u.OffY = float64(b.Y-a.Y) * float64(g.m.TileH) * float64(w.tick) / nativeMapGridMotionFrames
		w.u.SetNativeMapGridMotion(pose, w.tick)
		// 13185 redraws each motion before committing the next grid position.
		// Keep the work writer even when Update runs without a subsequent Draw.
		if _, _, ok := g.nativeCh12UpWalkFrame(); ok {
			if err := g.composeNativeMapFrame(); err != nil {
				g.loadErr = "native up-step redraw: " + err.Error()
				g.walk = nil
			}
		}
		return false
	}
	if !w.u.FinishNativeMapGridStep(pose, b.X, b.Y) {
		w.u.SetMapPlacement(b.X, b.Y, pose)
	}
	// 走行步進家族在格邊界也搬視圖：絕對游標跟著單位走一格，可見游標或鏡頭
	// 二選一。只有玩家自己的走行才跟；AI 與劇情走位由各自的 owner 決定。
	if w.then == nil || w.followView {
		g.followNativeMapCursorStep(a.X, a.Y, b.X-a.X, b.Y-a.Y)
	}
	// 0x1300D 每提交一格就以新座標呼叫 0x13A44(x, y, selector0)，把格子事件 id 記進
	// [0x51A8F]，行動收尾才分派（第七章 r2：直線向上走進 (12,15) 也觸發 event 26）。
	// 全軍移動（selector 1）另有預演過的 owner，走原本的分段路徑。
	selector := byte(0)
	if w.nativeEventSelector != nil {
		selector = *w.nativeEventSelector
	}
	if selector == 0 {
		g.noteNativeFieldEventStep(w.u, b.X, b.Y)
	} else if b.X == a.X-1 && b.Y == a.Y {
		eventID, bound := battle.NativeFieldEventIDAt(g.st, b.X, b.Y, selector)
		planned := w.nativeGroupMarchEvent < len(w.nativeGroupMarchEvents) &&
			w.nativeGroupMarchEvents[w.nativeGroupMarchEvent].PathIndex == w.seg+1
		if bound != planned || (planned &&
			w.nativeGroupMarchEvents[w.nativeGroupMarchEvent].EventID != eventID) {
			g.loadErr = "native system group-march event changed after atomic preflight"
			g.walk = nil
			g.nativeSystemGroupMarch = nil
			return false
		}
		if planned {
			event := w.nativeGroupMarchEvents[w.nativeGroupMarchEvent]
			w.seg++
			w.tick = 0
			w.nativeGroupMarchPaused = true
			if !g.beginNativeSystemGroupMarchFieldEvent(w, event) {
				g.loadErr = "native system group-march field event owner rejected runtime state"
				g.walk = nil
				g.nativeSystemGroupMarch = nil
			}
			return false
		}
	}
	w.seg++
	w.tick = 0
	if w.seg >= len(w.path)-1 {
		// 原版在整段移動抵達時把 raw +3 姿態重設為 0、+4 動作重設為 0，
		// 不停在最後一格的行走方向。dosgolem 原版收據（10 萬指令粒度）：
		// 走第一格 pose=2／motion 1..6、第二格 pose=2／motion 重設後 1..6、
		// 抵達時 pose=0／motion=0 並保持到玩家下指令。
		finish(nativeMapRestPose)
		return false
	}
	// 還有下一段：原版跨格那一幀就是下一段的 `+4 = 1`，不會停在 0。
	return true
}

// nativeMapRestPose 是原版單位靜止時的 raw +3 值。移動抵達、等待指令期間都是
// 這個值；行走途中才是移動方向。收據見 docs/knowledge-base/97-map-walk-pose-20260909.md。
const nativeMapRestPose = 0

// SFX 事件 index（doc36 第 9 輪對照）：index 0=游標移動已確認（5 處方向鍵
// 分支證據）；0xc=「已選定」旗標伴隨音（疑確認，handle B 疊播）。戰鬥命中音
// 屬另一獨立池（[0x5411f] 動態子容器，尚未導出）；目前 sfx_03 只是重製端
// E1 近似音，不是已證實的原版 owner 或音訊 parity，待戰鬥池證據閉合後替換。
const (
	sfxCursor  = 0
	sfxConfirm = 12
	sfxHit     = 3 // ⚠ 暫代(真戰鬥音效池待導出)
)

// loadMap 載入一張戰場(dir 下的 map.json + tileset.png,並切圖塊)。
// dir 例:"assets"(map0 舊結構)或 "assets/maps/map3"(全 33 圖匯出結構)。
func (g *Game) loadMap(dir string) error {
	g.modernMapTilesetLoaded = false
	dir = assetPath(dir)
	raw, err := os.ReadFile(dir + "/map.json")
	if err != nil {
		return err
	}
	var m MapData
	if err := json.Unmarshal(raw, &m); err != nil {
		return err
	}
	pngRaw, err := os.ReadFile(dir + "/tileset.png")
	if err != nil {
		return err
	}
	img, _, err := image.Decode(bytes.NewReader(pngRaw))
	if err != nil {
		return err
	}
	g.baseMapTileset = img
	g.currentMapID = -1
	if g.modernStoryPortraits != nil {
		base := filepath.Base(filepath.Clean(dir))
		mapID := -1
		if base == "assets" {
			mapID = 0
		} else if strings.HasPrefix(base, "map") {
			if parsed, parseErr := strconv.Atoi(strings.TrimPrefix(base, "map")); parseErr == nil {
				mapID = parsed
			}
		}
		if mapID >= 0 {
			g.currentMapID = mapID
			if modern, ok := g.modernStoryPortraits.mapTilesets[mapID]; ok {
				img = modern
				g.modernMapTilesetLoaded = true
			}
		}
	} else {
		base := filepath.Base(filepath.Clean(dir))
		if base == "assets" {
			g.currentMapID = 0
		} else if strings.HasPrefix(base, "map") {
			g.currentMapID, _ = strconv.Atoi(strings.TrimPrefix(base, "map"))
		}
	}
	g.tileset = ebiten.NewImageFromImage(img)
	g.tiles = nil
	tsW := g.tileset.Bounds().Dx()
	cols := m.Cols
	if cols == 0 {
		cols = tsW / m.TileW
	}
	n := (g.tileset.Bounds().Dy() / m.TileH) * cols
	for i := 0; i < n; i++ {
		sx := (i % cols) * m.TileW
		sy := (i / cols) * m.TileH
		r := image.Rect(sx, sy, sx+m.TileW, sy+m.TileH)
		g.tiles = append(g.tiles, g.tileset.SubImage(r).(*ebiten.Image))
	}
	g.m = &m
	// Keep the existing PNG map playable, but expose native resources only as
	// an all-or-nothing bundle. The indexed presentation bridge consumes this
	// field later; no partial resource is allowed to affect gameplay.
	g.nativeMapAssets = nil
	g.nativeMapDAC = nil
	g.nativePaletteRamp = nil
	g.nativePalettePulse = nil
	g.nativeCh28PostPresent = nil
	if native, nativeErr := loadNativeMapAssets(dir); nativeErr == nil && nativeMapAssetsAvailable(native) {
		g.nativeMapAssets = native
		g.nativeMapDAC = append(g.nativeMapDAC[:0], native.PaletteDAC...)
	}
	return nil
}

// battleFPT 戰鬥演出播放速度(tick/幀):環境變數 FD2_BATTLE_FPT 可調(調慢=數字大),預設 3。
func battleFPT() int {
	if v, e := strconv.Atoi(os.Getenv("FD2_BATTLE_FPT")); e == nil && v > 0 {
		return v
	}
	return 3
}

// newAtkAnim 建立全螢幕戰鬥演出(所有角色通用):攻方=攻擊動作(組×3+1)、守方=待機(組×3),
// 幀長由 FIGANI descriptor +6 與明確的 fpt 顯示倍率決定；位置/走位由幀內嵌 (dx,dy)
// 資料驅動(doc06)。缺少一一配對的延遲表時返回 nil，呼叫端必須明確記錄呈現缺口，
// 不得宣稱畫面已播放。
func (g *Game) newAtkAnim(atkGroup, defGroup int, atkName, defName string,
	atkHP, atkMax, atkLV, atkMP, atkMaxMP, defLV, defMP, defMaxMP,
	defHP0, defHP1, defMax, terrain int, atkOwn bool) *atkAnim {
	if !g.nativeAttackPresentationAvailable(atkGroup, defGroup) {
		return nil
	}
	fpt := battleFPT()
	af := figaniIndex(atkGroup) + 1
	frames := g.figani[af]
	delays, ok := g.figaniDelays[af]
	if len(frames) == 0 || !ok || len(delays) != len(frames) {
		// Never invent a 15-frame animation or silently fall back to a fixed
		// delay: an unpaired PNG/export schedule is not an original attack.
		return nil
	}
	df := figaniIndex(defGroup)
	defFrames := g.figani[df]
	defDelays, defOK := g.figaniDelays[df]
	if len(defFrames) == 0 || !defOK || len(defDelays) != len(defFrames) {
		// The defender idle figure is a native presentation input too; do not
		// fall back to a guessed fixed-period breathing loop.
		return nil
	}
	timeline, err := figani.NewDisplayScheduler(delays, fpt)
	if err != nil {
		return nil
	}
	bodyTicks := timeline.BodyTicks()
	total := bodyTicks + 4*fpt // 尾段停格 4 幀時間
	return &atkAnim{atkFig: af, defFig: figaniIndex(defGroup), atkName: atkName, defName: defName,
		atkHP: atkHP, atkMax: atkMax, atkLV: atkLV, atkMP: atkMP, atkMaxMP: atkMaxMP,
		defLV: defLV, defMP: defMP, defMaxMP: defMaxMP,
		defHP0: defHP0, defHP1: defHP1, defMax: defMax, timer: total, total: total,
		fpt: fpt, terrain: terrain, atkOwn: atkOwn, figaniTimeline: timeline,
		bodyTicks: bodyTicks}
}

// newCounterStage 建反擊那一段：攻方換成原守方的攻擊動作、守方換成原攻方的待機。
// 資源或延遲表缺一不可——缺了就回 nil，呼叫端維持只有主攻的演出，而不是用猜的
// 幀數硬演一段。defHP0／defHP1 是這一段守方（也就是原攻方）反擊前後的 HP。
func (g *Game) newCounterStage(counterAtkGroup, counterDefGroup, defHP0, defHP1, defMax int) *atkStage {
	if g == nil || !g.nativeAttackPresentationAvailable(counterAtkGroup, counterDefGroup) {
		return nil
	}
	fpt := battleFPT()
	af := figaniIndex(counterAtkGroup) + 1
	delays, ok := g.figaniDelays[af]
	if !ok || len(delays) != len(g.figani[af]) {
		return nil
	}
	timeline, err := figani.NewDisplayScheduler(delays, fpt)
	if err != nil {
		return nil
	}
	bodyTicks := timeline.BodyTicks()
	return &atkStage{
		atkFig: af, defFig: figaniIndex(counterDefGroup), timeline: timeline,
		bodyTicks: bodyTicks, total: bodyTicks + 4*fpt,
		defHP0: defHP0, defHP1: defHP1, defMax: defMax,
	}
}

// attachCounterPresentation 把反擊接成同一段演出的第二半，並把第一段顯示的攻方
// HP 修回反擊之前的值——結算在演出之前就完成了，actor.HP 這時已經是被反擊之後的。
//
// 反擊的素材缺件時只接不上第二段，主攻那一段照常演；傷害本身已經結算，不會因為
// 演不出來就不算。
func (g *Game) attachCounterPresentation(a *atkAnim, actor, target *battle.Unit, result battle.AttackResult) {
	if a == nil || actor == nil || target == nil || result.Counter == nil {
		return
	}
	before := actor.HP + result.Counter.Amount
	a.atkHP = before
	a.counter = g.newCounterStage(target.BattleFig, actor.BattleFig, before, actor.HP, actor.MaxHP)
}

// nativeAttackPresentationAvailable 執行 newAtkAnim 所需的完整資產與排程檢查，
// 但不消耗戰鬥亂數，也不修改 HP；敵方 AI 以此作為失敗即關閉的交易預檢。
func (g *Game) nativeAttackPresentationAvailable(atkGroup, defGroup int) bool {
	if g == nil {
		return false
	}
	fpt := battleFPT()
	af := figaniIndex(atkGroup) + 1
	frames := g.figani[af]
	delays, ok := g.figaniDelays[af]
	if len(frames) == 0 || !ok || len(delays) != len(frames) {
		return false
	}
	df := figaniIndex(defGroup)
	defFrames := g.figani[df]
	defDelays, defOK := g.figaniDelays[df]
	if len(defFrames) == 0 || !defOK || len(defDelays) != len(defFrames) {
		return false
	}
	_, err := figani.NewDisplayScheduler(delays, fpt)
	return err == nil
}

// attackPresentationTickMillis 是一個顯示 tick 的長度。原版 `sub_2939D` 對每一格
// 重複 `cell+6` 次 `sub_17AA9(1)`，每次一個 BIOS tick；fpt 是重製端在一個原版延遲
// 單位裡插幾個顯示 tick 的解析度，所以一個顯示 tick 就是 BIOS tick 除以 fpt。
func attackPresentationTickMillis(fpt int) float64 {
	if fpt <= 0 {
		return indexedmap.PhaseBannerStepMillis
	}
	return indexedmap.PhaseBannerStepMillis / float64(fpt)
}

// attackPresentationTicks 把累積的毫秒換成這一畫格要推進幾個顯示 tick，並回傳
// 還沒換掉的餘數。餘數要留著——丟掉的話 60 Hz 與 BIOS tick 的不整除會讓整段
// 演出愈跑愈短。
func attackPresentationTicks(accumMillis float64, fpt int) (ticks int, rest float64) {
	step := attackPresentationTickMillis(fpt)
	rest = accumMillis
	for rest >= step {
		rest -= step
		ticks++
	}
	return ticks, rest
}

// errAttackPresentationYield 不是失敗：它表示這一幀要在演出收尾之後立刻交還，
// 因為接手的事件流程（field event 61 或 battleEvent）已經接管。
var errAttackPresentationYield = errors.New("attack presentation yielded to an event")

// stepAttackPresentationTick 推進一個**顯示 tick**（不是一個畫格）：走一步
// FIGANI 時間軸、判三段音效、時間到就收掉演出。
func (g *Game) stepAttackPresentationTick() error {
	a := g.atk
	if a == nil {
		return nil
	}
	if scene := a.nativeScene; scene != nil && scene.preludeFrame < len(scene.preludeImages) {
		if scene.preludeDrawn {
			scene.preludeDrawn = false
			scene.preludeFrame++
		}
		return nil
	}
	if scene := a.nativeScene; scene != nil && scene.body != nil {
		return g.stepNativePhysicalBodyMillis(scene, attackPresentationTickMillis(a.fpt))
	}
	if scene := a.nativeScene; scene != nil && scene.leadFrame < len(scene.leadImages) {
		if !scene.leadDrawn {
			return nil
		}
		scene.leadTicks++
		wait := 1
		if scene.leadFrame < len(scene.departure) {
			wait = scene.leadDelays[scene.leadFrame]
			if wait < 1 {
				wait = 1
			}
			wait *= a.fpt
			scene.leadBodyTicks++
		}
		if scene.leadTicks >= wait {
			scene.leadFrame++
			scene.leadTicks, scene.leadDrawn = 0, false
			if scene.leadFrame == len(scene.leadImages) {
				// E1 尾段從 header2 接續；首次 departure 不再重播。
				for i := 0; i < scene.leadBodyTicks; i++ {
					if a.figaniTimeline == nil {
						return errors.New("native physical departure timeline unavailable")
					}
					if _, _, _, err := a.figaniTimeline.Step(); err != nil {
						return err
					}
				}
				a.timer -= scene.leadBodyTicks
				a.frameIndex = scene.attackStart
			}
		}
		return nil
	}
	a.timer--
	prog := a.total - a.timer
	if a.figaniTimeline != nil && prog <= a.bodyTicks {
		frame, presented, _, err := a.figaniTimeline.Step()
		if err != nil {
			// The timeline was validated at load time; a runtime failure must
			// not run the action continuation with an unpresented frame.
			a.after = nil
			g.atk = nil
			g.loadErr = "FIGANI attack timeline: " + err.Error()
			return err
		}
		if presented {
			a.frameIndex = frame
		}
	}
	if a.fpt > 0 { // 三段音效(== 比對每 tick 遞增的 prog,各觸發一次)
		swingAt := (len(g.figani[a.atkFig]) - 4) * a.fpt
		switch prog {
		case swingAt: // 揮擊(蓄力揮出)
			g.playRaw(g.sfxSwing)
		case swingAt + 3*a.fpt: // 命中(劈中、守方 HP 抽乾)
			g.playRaw(g.sfxImpact)
		}
	}
	if a.timer == a.fpt && a.defHP1 <= 0 { // 收勢那幀:守方陣亡音
		g.playRaw(g.sfxDeath)
	}
	if a.timer <= 0 {
		if a.counter != nil {
			a.beginCounterStage()
			return nil
		}
		g.finishAttackPresentation()
		if g.nativeFieldEvent61 != nil || g.battleEvent != nil {
			return errAttackPresentationYield
		}
	}
	return nil
}

// beginCounterStage 把演出換成反擊那一段：資源與 HP 變化換成第二次 `sub_2939D`
// 的參數，資訊條左右對調（陣營換邊），時間軸重新開始。畫面不重新滑入——原版
// 的 `sub_29164` 整段只跑一次。
func (a *atkAnim) beginCounterStage() {
	next := a.counter
	if next == nil {
		return
	}
	a.counter = nil
	if a.nativeScene != nil {
		a.nativeScene.counterActive = true
	}
	a.atkFig, a.defFig = next.atkFig, next.defFig
	a.atkName, a.defName = a.defName, a.atkName
	a.atkLV, a.defLV = a.defLV, a.atkLV
	a.atkMP, a.defMP = a.defMP, a.atkMP
	a.atkMaxMP, a.defMaxMP = a.defMaxMP, a.atkMaxMP
	// 第二段的攻方就是上一段的守方，HP 停在上一段結算後的值。
	a.atkHP, a.atkMax = a.defHP1, a.defMax
	a.defHP0, a.defHP1, a.defMax = next.defHP0, next.defHP1, next.defMax
	a.atkOwn = !a.atkOwn
	a.figaniTimeline = next.timeline
	a.bodyTicks, a.total, a.timer = next.bodyTicks, next.total, next.total
	a.frameIndex = 0
}

func (g *Game) finishAttackPresentation() {
	if g.atk == nil {
		return
	}
	if scene := g.atk.nativeScene; scene != nil {
		if scene.body != nil && scene.body.image != nil {
			scene.body.image.Dispose()
		}
		for _, images := range [][]*ebiten.Image{scene.preludeImages, scene.leadImages} {
			for _, img := range images {
				img.Dispose()
			}
		}
		if scene.baseImage != nil {
			scene.baseImage.Dispose()
		}
		// 正常原生演出在11CAC(1)／caller續行前明確清除VGA。
		// 契約見fd2_physical_background_selection_20261004.json的physical_map_return_spec；
		// 不推定重新malloc的地圖work初值。
		clear(g.nativeMapVGA) // 0x290AC..0x290BD: memset(0xA0000,0,0xFA00)。
		// 290C2的11CAC(1)在290D4停止音效之前返回。
		// nil bundle保留既有PNG相容路徑；已宣告bundle不得略過合成失敗。
		if g.nativeMapAssets != nil {
			if err := g.composeNativeMapFrameForPhysicalReturn(); err != nil {
				g.stopNativePhysicalSound()
				g.atk = nil
				g.loadErr = fmt.Sprintf("native physical map return: %v", err)
				return
			}
		}
		g.stopNativePhysicalSound()
		if scene.body != nil && scene.body.returnRampStarted && g.nativeMapAssets != nil {
			// 2910A→1F525在重建map後以delta64..0漸亮；最後Draw才返回caller。
			// READY：physical_owner_return_dac_spec。孤立map helper未走body，不外推owner。
			if err := g.startNativePaletteRamp(64, 0, 2, g.completeAttackPresentation); err != nil {
				g.atk = nil
				g.loadErr = fmt.Sprintf("native physical return fade-in: %v", err)
			}
			return
		}
	}
	g.completeAttackPresentation()
}

func (g *Game) completeAttackPresentation() {
	if g.atk == nil {
		return
	}
	after := g.atk.after
	g.atk = nil
	if after != nil {
		after()
	}
}

// figaniIndex maps the battle FIGANI visual selector to its resource trio.
// Native ABI keeps this separate from the map FDICON selector: 0x127e0 uses
// unit+2 ×12 for map sprites, while 0x287b5..0x2884c uses unit+7 ×3 for
// FIGANI. Current exported records only pass the shared visual id where that
// equality is evidenced; this helper must not be read as an ABI field alias.
func figaniIndex(fig int) int { return fig * 3 }

// loadSprites 載入 assets/sprites/fig_NNN_fMM.png,按 fig index 分組成幀序列。
func loadSprites() map[int][]*ebiten.Image {
	out := map[int][]*ebiten.Image{}
	files := assetGlob("assets/sprites/fig_*_f*.png")
	type fr struct {
		idx, fno int
		img      *ebiten.Image
	}
	var frs []fr
	for _, fp := range files {
		var idx, fno int
		if _, e := fmt.Sscanf(filepath.Base(fp), "fig_%d_f%d.png", &idx, &fno); e != nil {
			continue
		}
		raw, e := os.ReadFile(fp)
		if e != nil {
			continue
		}
		im, _, e := image.Decode(bytes.NewReader(raw))
		if e != nil {
			continue
		}
		frs = append(frs, fr{idx, fno, ebiten.NewImageFromImage(im)})
	}
	sort.Slice(frs, func(i, j int) bool {
		if frs[i].idx != frs[j].idx {
			return frs[i].idx < frs[j].idx
		}
		return frs[i].fno < frs[j].fno
	})
	for _, f := range frs {
		out[f.idx] = append(out[f.idx], f.img)
	}
	return out
}

// loadPortraits 載入 assets/portraits/DATO_NNN_mM.png,按肖像 id 分組成 4 嘴型幀。
func loadPortraits() map[int][]*ebiten.Image {
	out := map[int][]*ebiten.Image{}
	files := assetGlob("assets/portraits/DATO_*_m*.png")
	type fr struct {
		id, m int
		img   *ebiten.Image
	}
	var frs []fr
	for _, fp := range files {
		var id, m int
		if _, e := fmt.Sscanf(filepath.Base(fp), "DATO_%d_m%d.png", &id, &m); e != nil {
			continue
		}
		raw, e := os.ReadFile(fp)
		if e != nil {
			continue
		}
		im, _, e := image.Decode(bytes.NewReader(raw))
		if e != nil {
			continue
		}
		frs = append(frs, fr{id, m, ebiten.NewImageFromImage(im)})
	}
	sort.Slice(frs, func(i, j int) bool {
		if frs[i].id != frs[j].id {
			return frs[i].id < frs[j].id
		}
		return frs[i].m < frs[j].m
	})
	for _, f := range frs {
		out[f.id] = append(out[f.id], f.img)
	}
	return out
}

// loadFIGANI 載入 assets/figani/FIGANI_NNN_fNN.png,按 fig id 分組成攻擊全身分鏡。
func loadFIGANI() map[int][]*ebiten.Image {
	out := map[int][]*ebiten.Image{}
	files := assetGlob("assets/figani/FIGANI_*_f*.png")
	type fr struct {
		id, f int
		img   *ebiten.Image
	}
	var frs []fr
	for _, fp := range files {
		var id, f int
		if _, e := fmt.Sscanf(filepath.Base(fp), "FIGANI_%d_f%d.png", &id, &f); e != nil {
			continue
		}
		raw, e := os.ReadFile(fp)
		if e != nil {
			continue
		}
		im, _, e := image.Decode(bytes.NewReader(raw))
		if e != nil {
			continue
		}
		frs = append(frs, fr{id, f, ebiten.NewImageFromImage(im)})
	}
	sort.Slice(frs, func(i, j int) bool {
		if frs[i].id != frs[j].id {
			return frs[i].id < frs[j].id
		}
		return frs[i].f < frs[j].f
	})
	for _, f := range frs {
		out[f.id] = append(out[f.id], f.img)
	}
	return out
}

// loadFIGANIDelays loads descriptor +6 values exported from the fixed
// player-provided FIGANI.DAT. It is deliberately separate from the PNG
// presentation assets: a missing, malformed, or mismatched schedule must not
// be replaced with a guessed frame count or delay.
func loadFIGANIDelays() (map[int][]int, error) {
	raw, err := os.ReadFile(assetPath("assets/figani/delays.json"))
	if err != nil {
		return nil, err
	}
	var encoded map[string][]int
	if err := json.Unmarshal(raw, &encoded); err != nil {
		return nil, err
	}
	out := make(map[int][]int, len(encoded))
	for key, delays := range encoded {
		id, err := strconv.Atoi(key)
		if err != nil || id < 0 {
			return nil, fmt.Errorf("invalid FIGANI delay resource %q", key)
		}
		if len(delays) == 0 {
			return nil, fmt.Errorf("FIGANI %d has no frame delays", id)
		}
		for frame, delay := range delays {
			if delay < 0 {
				return nil, fmt.Errorf("FIGANI %d frame %d has invalid delay %d", id, frame, delay)
			}
		}
		out[id] = append([]int(nil), delays...)
	}
	if len(out) == 0 {
		return nil, errors.New("FIGANI delay table is empty")
	}
	return out, nil
}

// loadStoryScript 讀本機劇情文本檔(story-pipe 管線輸出:{"scenes":[{"label","lines":[{speaker,text}]}]})。
// scene 為空:舊行為,攤平全部 scenes 的 lines(整份劇本塞一個節點,ch02-33 尚未逐段接線時的 fallback)。
// scene 非空(doc46 §5.2):只取 label 對映的那一段——**每個 story 節點播一段,別把整份劇本攤平**,
// 才能讓場景/鏡頭/擺位跟著劇情分段切換,不會「一次播完才進戰場」。找不到該 label 時回 nil(呼叫端
// fallback 用節點內嵌 Lines,不會靜默播錯段)。檔案缺失(玩家未自備素材)同樣回 nil。
func loadStoryScript(path, scene string) []campaign.Line {
	return loadStoryScriptAt(path, scene, nil)
}

// defaultChapterStoryScript supplies the editable full-chapter transcript for
// generic story nodes whose campaign entry only carries a short fallback line.
// It is deliberately limited to the exact story_chNN key shape: handler
// cutscenes (story_chNN_pre/post or named scenes) must keep their explicit
// beats/bindings instead of silently replaying an entire chapter.
func defaultChapterStoryScript(nodeID string) string {
	if !strings.HasPrefix(nodeID, "story_ch") || len(nodeID) != len("story_ch00") {
		return ""
	}
	chapter, err := strconv.Atoi(nodeID[len("story_ch"):])
	if err != nil || chapter < 1 || chapter > 33 {
		return ""
	}
	return fmt.Sprintf("assets/story/ch%02d.json", chapter)
}

// loadStoryScriptAt extends the label-oriented legacy loader with an exact
// scene index.  Handler mappings use scene_index because editable scripts may
// intentionally contain an unlabeled scene or repeat a label; in that mode
// the index is authoritative and an invalid index fails closed.
func loadStoryScriptAt(path, scene string, sceneIndex *int) []campaign.Line {
	lines, err := loadStoryScriptWithIdentityAt(path, scene, sceneIndex)
	if err != nil {
		return nil
	}
	return lines
}

// loadStoryScriptWithIdentityAt joins the legacy runtime script (numeric
// speaker/control provenance) with the editor-canonical story (stable line_id).
// Array positions are accepted only after every line's source text and legacy
// speaker agree, so a reordered or stale document fails closed.
func loadStoryScriptWithIdentityAt(path, scene string, sceneIndex *int) ([]campaign.Line, error) {
	raw, err := os.ReadFile(assetPath(path))
	if err != nil {
		return nil, err
	}
	var f struct {
		Scenes []struct {
			Label string          `json:"label"`
			Lines []campaign.Line `json:"lines"`
		} `json:"scenes"`
	}
	if err := json.Unmarshal(raw, &f); err != nil {
		return nil, err
	}
	canonicalPath := filepath.Join("assets", "editor-canonical", "story", filepath.Base(path))
	canonicalRaw, err := os.ReadFile(assetPath(canonicalPath))
	if err != nil {
		return nil, fmt.Errorf("canonical story %q: %w", canonicalPath, err)
	}
	var canonical struct {
		Scenes []struct {
			Lines []struct {
				LineID     string `json:"line_id"`
				Text       string `json:"text"`
				Extensions struct {
					Legacy struct {
						Speaker *int `json:"speaker"`
					} `json:"legacy"`
				} `json:"extensions"`
			} `json:"lines"`
		} `json:"scenes"`
	}
	if err := json.Unmarshal(canonicalRaw, &canonical); err != nil {
		return nil, fmt.Errorf("canonical story %q: %w", canonicalPath, err)
	}
	if len(f.Scenes) != len(canonical.Scenes) {
		return nil, fmt.Errorf("story %q scene count %d != canonical %d", path, len(f.Scenes), len(canonical.Scenes))
	}
	for sceneNumber := range f.Scenes {
		legacyLines := f.Scenes[sceneNumber].Lines
		canonicalLines := canonical.Scenes[sceneNumber].Lines
		if len(legacyLines) != len(canonicalLines) {
			return nil, fmt.Errorf("story %q scene %d line count %d != canonical %d", path, sceneNumber, len(legacyLines), len(canonicalLines))
		}
		for lineNumber := range legacyLines {
			identity := canonicalLines[lineNumber]
			if identity.LineID == "" || identity.Text != legacyLines[lineNumber].Text || identity.Extensions.Legacy.Speaker == nil || *identity.Extensions.Legacy.Speaker != legacyLines[lineNumber].Speaker {
				return nil, fmt.Errorf("story %q scene %d line %d canonical identity mismatch", path, sceneNumber, lineNumber)
			}
			legacyLines[lineNumber].LineID = identity.LineID
		}
	}
	if sceneIndex != nil {
		if *sceneIndex < 0 || *sceneIndex >= len(f.Scenes) {
			return nil, fmt.Errorf("story %q scene index %d out of range", path, *sceneIndex)
		}
		return f.Scenes[*sceneIndex].Lines, nil
	}
	if scene == "" {
		var out []campaign.Line
		for _, sc := range f.Scenes {
			out = append(out, sc.Lines...)
		}
		return out, nil
	}
	for _, sc := range f.Scenes {
		if sc.Label == scene {
			return sc.Lines, nil
		}
	}
	return nil, fmt.Errorf("story %q scene %q not found", path, scene)
}

// handlerStoryPath converts a StoryIndexMap script path (relative to
// assets/story) into the normal asset lookup path.  Existing authored beats
// may already carry assets/... or an absolute path, which stays untouched.
func handlerStoryPath(script string) string {
	if filepath.IsAbs(script) || strings.HasPrefix(filepath.ToSlash(script), "assets/") {
		return script
	}
	return filepath.Join("assets", "story", script)
}

// loadFigMeta 載入 FIGANI 每幀內嵌絕對螢幕座標 (dx,dy)@320(assets/figani/meta.json;doc06:
// 幀標頭 +0/+2,動畫的走位/伸擊/突刺全靠逐幀 (dx,dy) 變化,引擎不需錨點/位移計算)。
func loadFigMeta() map[int][][2]int {
	out := map[int][][2]int{}
	raw, err := os.ReadFile(assetPath("assets/figani/meta.json"))
	if err != nil {
		return out
	}
	var m map[string][][2]int
	if json.Unmarshal(raw, &m) != nil {
		return out
	}
	for k, v := range m {
		if id, e := strconv.Atoi(k); e == nil {
			out[id] = v
		}
	}
	return out
}

// toFullWidth 把半形標點轉全形(中文排版 + 避開部分 face 缺半形 ASCII glyph)。
func toFullWidth(s string) string {
	r := []rune(s)
	for i, c := range r {
		switch c {
		case ',':
			r[i] = '，'
		case '!':
			r[i] = '！'
		case ':':
			r[i] = '：'
		case '?':
			r[i] = '？'
		case ';':
			r[i] = '；'
		case '.':
			r[i] = '。'
		case '(':
			r[i] = '（'
		case ')':
			r[i] = '）'
		}
	}
	return string(r)
}

func absInt(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

// resolvePhysicalAttack is the production bridge from a battle action path to
// the typed physical-settlement result.  The old UI path used
// State.Attack, which consumes a process-global RNG and discards Miss/Crit/
// experience metadata even though AttackWithRNG already exposes them.  A
// missing game RNG is an input failure: do not mutate the battle state through
// an implicit fallback source.
func (g *Game) resolvePhysicalAttack(actor, target *battle.Unit) (battle.AttackResult, error) {
	result, err := g.resolvePhysicalAttackFull(actor, target)
	if err != nil {
		return battle.AttackResult{}, err
	}
	return result.Attack, nil
}

// resolvePhysicalAttackFull 回傳完整結算，含守方反擊拿到的經驗與升級。
func (g *Game) resolvePhysicalAttackFull(actor, target *battle.Unit) (battle.NativePhysicalAttackResult, error) {
	if g == nil || g.st == nil || actor == nil || target == nil {
		return battle.NativePhysicalAttackResult{}, errors.New("physical attack context unavailable")
	}
	if g.rng == nil {
		return battle.NativePhysicalAttackResult{}, errors.New("physical attack RNG unavailable")
	}
	// 傷害、反擊與原生單位的經驗／升級成長都走原版的全域 `0x627B8`
	// （g.nativeRNGState）；g.rng 只剩沒有原版 `+6` 的舊可編輯單位在用。
	initialActedBit := actor.NativeRecordByte5 & 0x80
	deathBefore := captureNativeActionDeathFlags(actor, target)
	result, err := g.st.AttackNativePhysicalWithExperience(
		actor, target, g.nativeRNGState, g.rng)
	if err != nil {
		return battle.NativePhysicalAttackResult{}, err
	}
	g.queueNativeActionDeathPresentation(deathBefore)
	// 純結算先標行動完成，正式 UI 則由 0x13512 的既有尾端 owner 發布 bit7。
	// 保留入口位元直到死亡事件／掉落對話結束，避免 delay 期間重繪提前變灰。
	if actor == g.sel && !g.aiBusy && actor.HasNativeRecordByte5 {
		actor.NativeRecordByte5 = actor.NativeRecordByte5&^0x80 | initialActedBit
	}
	g.nativeRNGState = result.RNGState
	// 0x1196D／0x1566A：兩段交鋒結束後才 0x1E292；經驗非零就有對話（行動收尾時播）。
	g.queueNativeLevelUpDialogue(actor, int(result.Attack.ExpGained), result.Attack.LevelUps)
	if result.CounterExpGained > 0 {
		g.queueNativeLevelUpDialogue(target, result.CounterExpGained, result.CounterLevelUps)
	}
	return result, nil
}

func (g *Game) resolvePlayerPhysicalAttack(actor, target *battle.Unit) (battle.AttackResult, error) {
	return g.resolvePhysicalAttack(actor, target)
}

// publishPhysicalAttackMessage 只在 F3 診斷模式顯示物理攻擊的結果字串。
//
// 原版沒有這一行。`battle.attack.hit`／`miss`／`critical_suffix`／`exp_suffix`
// 四筆的 `source_string_id` 都指向重製端自己的 Go 原始碼，而原版分離出的
// FDTXT 全庫沒有任何「造成 N 傷害」型的戰鬥結果模板（僅有的「傷害／造成」
// 字樣都在劇情對白裡）。原版的傷害數字出現在全螢幕戰鬥演出**之內**，不是
// 戰鬥結束後留在地圖底部的一行字。
//
// 字串本身保留：它同時是語言包完整性的前置檢查，缺條目要在改動 HP 之前就
// 失敗。這裡只擋顯示。
func (g *Game) publishPhysicalAttackMessage(message string) {
	if g == nil || !g.debug {
		return
	}
	g.msg = message
}

// publishActionResultMessage 處理指令與道具的成功、演出進行中與選目標訊息（#341）。
//
// 這些是重製端的診斷字串（帶原始指令或物品編號），原版這時畫面上沒有文字。
// 與 publishPhysicalAttackMessage 相同，只在 F3 診斷模式顯示；平常清掉戰場短訊，
// 只寫進執行紀錄。失敗訊息（演出不可用、請選擇有效目標等）不走這裡，照舊顯示。
// 使用者 2026-12-09 決定，Go 與 Rust 一起修。
func (g *Game) publishActionResultMessage(message string) {
	if g == nil {
		return
	}
	if g.debug {
		g.msg = message
		return
	}
	g.msg = ""
	g.logRunNote(message)
}

func playerPhysicalAttackMessage(catalog *localization.Catalog, actor, target *battle.Unit, result battle.AttackResult) (string, error) {
	if catalog == nil || actor == nil || target == nil {
		return "", errors.New("physical attack message context unavailable")
	}
	actorName := actor.Name
	if actorName == "" {
		actorName = actor.ClsName
	}
	targetName := target.Name
	if targetName == "" {
		targetName = target.ClsName
	}
	if actorName == "" || targetName == "" {
		return "", errors.New("physical attack message name unavailable")
	}
	if result.Missed {
		return catalog.Format("battle.attack.miss", actorName, targetName)
	}
	message, err := catalog.Format("battle.attack.hit", actorName, targetName, result.Amount)
	if err != nil {
		return "", err
	}
	if result.Crit {
		suffix, err := catalog.Format("battle.attack.critical_suffix")
		if err != nil {
			return "", err
		}
		message += suffix
	}
	if result.ExpGained > 0 {
		suffix, err := catalog.Format("battle.attack.exp_suffix", result.ExpGained)
		if err != nil {
			return "", err
		}
		message += suffix
	}
	return message, nil
}

// dirToward 從 (ax,ay) 朝 (tx,ty) 的方向:0下 1左 2上 3右(FDICON 方向幀)。
func dirToward(ax, ay, tx, ty int) int {
	dx, dy := tx-ax, ty-ay
	if absInt(dx) > absInt(dy) {
		if dx > 0 {
			return 3
		}
		return 1
	}
	if dy > 0 {
		return 0
	}
	return 2
}

// confirm 處理 Enter/Space:選取我方單位顯示移動範圍,或移動到可達格 / 原地待機。
func (g *Game) confirm() {
	if g.st == nil || g.walk != nil || g.aiBusy {
		return
	}
	g.playSFX(sfxConfirm)
	cur := battle.Cell{X: g.curX, Y: g.curY}
	if g.sel == nil { // 選我方單位
		u := g.st.UnitAt(g.curX, g.curY)
		g.consumeNativeContinueOpeningConfirm()
		if u != nil && u.HasNativeRecordByte6 {
			// 0x118EE：0x12C0D 返回單位索引即清零，早於檢視／行動 gate。
			g.st.NativeExperienceAccumulator = 0
		}
		if u != nil && g.st.HasNativeMapViewState {
			handled, err := g.inspectNativePlayerUnit(u, false)
			if err != nil {
				g.loadErr = err.Error()
			}
			if handled || err != nil {
				return
			}
		}
		if u == nil && g.nativeSystemOverlayReady() {
			// 0x117E7 在 0x12C0D 回傳 -1 時直接呼叫 0x16F55；這是共用
			// 玩家控制器，不是 chapter0 CONTINUE 特例。ActionOverlayOrigin
			// 以 visible map cursor 為基準，不借用選取單位座標。
			g.nativeSystemCursorOverlay = true
			// 0x16f55 將 action selector 初始化為 0；此值只保留輸入游標
			// 的原始順序，並不替四格指派動作語意。
			g.beginActionOverlayOpen(0)
			return
		}
		if u != nil && u.Camp == battle.Own && u.Paralyzed {
			if message, ok := g.localeMessage("battle.unit.paralyzed"); ok {
				g.msg = message
			}
			return
		}
		if u != nil && u.Camp == battle.Own && !u.Acted {
			g.sel = u
			g.nativeFieldEventPending = nil   // 0x188BF：[0x51A8F] = 0xff
			g.selOrigX, g.selOrigY = u.X, u.Y // 記移動前位置(ESC 取消退回,playfix #4)
			g.moved = false
			g.reach = g.st.Reachable(u)
			if g.st.HasNativeMapViewState && nativeMapAssetsAvailable(g.nativeMapAssets) {
				if err := g.prepareNativePlayerMovement(u); err != nil {
					g.sel, g.reach = nil, nil
					g.loadErr = "native player movement: " + err.Error()
				}
			}
		}
		return
	}
	if g.castSp != nil { // 施法目標選擇:游標=施放中心(AoE 可指空地;單體需單位)→ CastArea 結算
		sp := *g.castSp
		if !g.st.InCastRange(g.sel, sp, g.curX, g.curY) {
			return
		}
		if sp.Range == 0 { // 單體:中心格需有合法目標
			tgt := g.st.UnitAt(g.curX, g.curY)
			okCamp := tgt != nil && ((sp.Target == 0 && tgt.Camp != battle.Own) || (sp.Target == 1 && tgt.Camp == battle.Own))
			if !okCamp {
				return
			}
		}
		results := g.st.CastArea(g.sel, g.curX, g.curY, sp, g.rng)
		if results == nil {
			if message, ok := g.localeMessage("battle.spell.blocked"); ok {
				g.msg = message
			}
			return
		}
		// 訊息彙總 + 單體攻擊接全螢幕演出
		hitN, missN, total := 0, 0, 0
		var first *battle.CastResult
		for i := range results {
			if results[i].Missed {
				missN++
				continue
			}
			hitN++
			total += results[i].Amount
			if first == nil {
				first = &results[i]
			}
		}
		for i := range results {
			g.awardDeathReward(results[i].Target, g.sel)
		}
		if message, ok := g.localizedSpellResult(g.sel.Name, sp.Name, hitN, total, sp.Target == 1, missN); ok {
			g.publishActionResultMessage(message)
		}
		if sp.Target == 0 && first != nil && first.Amount > 0 { // 攻擊法術演出(首目標)
			tgt := first.Target
			nm := tgt.Name
			if nm == "" {
				nm = tgt.ClsName
			}
			g.atk = g.newAtkAnim(g.sel.BattleFig, tgt.BattleFig, g.sel.Name, nm,
				g.sel.HP, g.sel.MaxHP, g.sel.Lv, g.sel.MP, g.sel.MaxMP,
				tgt.Lv, tgt.MP, tgt.MaxMP,
				tgt.HP+first.Amount, tgt.HP, tgt.MaxHP, g.terrainAt(tgt.X, tgt.Y), true)
		}
		actor := g.sel
		actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
		g.castSp, g.sel, g.reach, g.moved = nil, nil, nil, false
		if g.atk != nil {
			g.atk.after = func() { g.finishSuccessfulUnitAction(actor, nil) }
		} else {
			g.finishSuccessfulUnitAction(actor, nil)
		}
		g.checkResult()
		return
	}
	if g.nativeItemTargeting {
		tgt := g.st.UnitAt(g.curX, g.curY)
		applied, err := g.applyNativeTargetItem(tgt)
		if err != nil {
			g.msg = fmt.Sprintf("物品 %02Xh：%v", g.nativeItemTargetID, err)
			return
		}
		if !applied {
			if g.nativeItemRelocating {
				if message, ok := g.localeMessage("battle.item.choose_destination", g.nativeItemTargetID); ok {
					g.publishActionResultMessage(message)
				}
			}
			return
		}
		if g.nativeAIItemPresentation != nil {
			if message, ok := g.localeMessage("battle.item.damage_presenting", g.nativeItemTargetID); ok {
				g.publishActionResultMessage(message)
			}
		} else {
			if message, ok := g.localeMessage("battle.item.recovery_complete", g.nativeItemTargetID); ok {
				g.publishActionResultMessage(message)
			}
		}
		return
	}
	if g.nativeItemRelocating {
		applied, err := g.applyNativeRelocationDestination(g.curX, g.curY)
		if err != nil {
			if g.nativeCommand23Relocating {
				g.msg = fmt.Sprintf("傳送術：%v", err)
				return
			}
			g.msg = fmt.Sprintf("物品 %02Xh：%v", g.nativeItemTargetID, err)
			return
		}
		if applied {
			if g.nativeCommand23Relocating {
				g.publishActionResultMessage("傳送術：演出進行中")
				return
			}
			if g.nativeModifierPresentation != nil || g.nativeUnitPresent != nil {
				if message, ok := g.localeMessage("battle.item.relocation_presenting", g.nativeItemTargetID); ok {
					g.publishActionResultMessage(message)
				}
			} else {
				if message, ok := g.localeMessage("battle.item.relocation_complete", g.nativeItemTargetID); ok {
					g.publishActionResultMessage(message)
				}
			}
		}
		return
	}
	if g.nativeCommand0Targeting {
		id := g.nativeCommandTargetID
		tgt := g.st.UnitAt(g.curX, g.curY)
		if len(g.st.NativeCommandBook) != 36 || id < 0 || id >= len(g.st.NativeCommandBook) ||
			len(g.st.NativeTileBlitModes) != g.st.W*g.st.H ||
			g.curX < 0 || g.curX >= g.st.W || g.curY < 0 || g.curY >= g.st.H {
			g.msg = fmt.Sprintf("原始指令 %d：cursor-confirm raw state 不完整", id)
			return
		}
		record := g.st.NativeCommandBook[id]
		targetCode := record.TargetCode
		if record.SelectionMode == 0 {
			flags, err := g.st.NativeCommandBaseFlags()
			if err == nil {
				_, err = battle.NativeCommandSelfCenteredTargets(g.st.W, g.st.H, g.sel,
					battle.Cell{X: g.curX, Y: g.curY}, record.EffectMode, flags, g.st.Units)
			}
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：自身範圍確認不合法", id)
				return
			}
			targetCode = 4
		}
		allowed, gateErr := battle.NativeCursorConfirmationAllowed(
			battle.Cell{X: g.curX, Y: g.curY},
			g.st.NativeTileBlitModes[g.curY*g.st.W+g.curX],
			g.st.NativeMapRangeMode, targetCode, g.st.Units,
		)
		if gateErr != nil || !allowed {
			g.msg = fmt.Sprintf("原始指令 %d：游標確認不合法", id)
			return
		}
		if id == 23 {
			if err := g.beginNativeCommand23Destination(tgt); err != nil {
				g.msg = fmt.Sprintf("傳送術：%v", err)
			} else {
				g.publishActionResultMessage("傳送術：選擇目的地")
			}
			return
		}
		if id == 32 {
			actor := g.sel
			err := g.startNativeCommand32Presentation(actor, tgt, func(result battle.NativeCompoundCommand32Result) {
				g.nativeRNGState = result.RNGState
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage("原始指令 32：完成 indexed command damage")
				g.awardNativeCompoundCommand32Experience(actor, result)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 32：請選擇有效目標 (%v)", err)
				return
			}
			g.publishActionResultMessage("原始指令 32：indexed 演出進行中")
			return
		}
		if id == 33 {
			actor := g.sel
			err := g.startNativeCommand33Presentation(actor, tgt, func(result battle.NativeCompoundCommand33Result) {
				g.nativeRNGState = result.Restore.RNGState
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage("原始指令 33：完成 indexed 清除與回復")
				g.awardNativeCompoundCommand33Experience(actor, result)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 33：請選擇有效目標 (%v)", err)
				return
			}
			g.publishActionResultMessage("原始指令 33：indexed 演出進行中")
			return
		}
		if id == 34 {
			actor := g.sel
			err := g.startNativeCommand34Presentation(actor, tgt, func(result battle.NativeCompoundCommand34Result) {
				g.nativeRNGState = result.RNGState
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage("原始指令 34：完成三段 indexed modifier")
				g.awardNativeCompoundCommand34Experience(actor, result)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 34：請選擇有效目標 (%v)", err)
				return
			}
			g.publishActionResultMessage("原始指令 34：indexed 演出進行中")
			return
		}
		if id == 35 {
			actor := g.sel
			err := g.startNativeCommand35Presentation(actor, tgt, func(result battle.NativeCompoundCommand35Result) {
				g.nativeRNGState = result.RNGState
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage("原始指令 35：完成三段 indexed application")
				g.awardNativeCompoundCommand35Experience(actor, result)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 35：請選擇有效目標 (%v)", err)
				return
			}
			g.publishActionResultMessage("原始指令 35：indexed 演出進行中")
			return
		}
		if id >= 13 && id <= 16 {
			actor := g.sel
			targets, err := g.st.NativeCommandHealTargets(actor, tgt, id)
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：請選擇有效目標 (%v)", id, err)
				return
			}
			err = g.startNativeCommandHealPresentation(id, targets, func() ([]battle.NativeCommandHealResult, error) {
				// 0x1C916 每個目標走一步 0x4E893，玩家與 AI 同一條序列。
				results, next, err := g.st.ExecuteNativeCommandHealNative(actor, tgt, id, g.nativeRNGState)
				if err == nil {
					g.nativeRNGState = next
				}
				return results, err
			}, func(results []battle.NativeCommandHealResult) {
				total := 0
				for _, result := range results {
					total += result.Restore.Actual
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：回復 %d", id, total))
				g.awardNativeCommandHealExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：indexed 演出不可用 (%v)", id, err)
			}
			return
		}
		if id >= 17 && id <= 19 {
			actor := g.sel
			targets, err := g.st.NativeCommandModifierTargets(actor, tgt, id)
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：請選擇有效目標 (%v)", id, err)
				return
			}
			var result battle.NativeCommandModifierResult
			err = g.startNativeCommandPalettePresentation(id, func() error {
				return g.st.ValidateNativeCommandModifierTargets(actor, targets, id)
			}, func() error {
				var e error
				result, e = g.st.ExecuteNativeCommandModifier(actor, tgt, id, g.nativeRNGState)
				if e == nil {
					g.nativeRNGState = result.RNGState
				}
				return e
			}, func() {
				count := len(result.WordSteps)
				if id == 19 {
					count = len(result.PairSteps)
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：完成 raw modifier (%d targets)", id, count))
				g.awardNativeCommandModifierExperience(actor, result, targets)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：palette 演出不可用 (%v)", id, err)
			}
			return
		}
		if id >= 20 && id <= 22 {
			actor := g.sel
			err := g.startNativeCommand2022Presentation(actor, tgt, id, true, func(plan *battle.NativeAICommand2022Plan) {
				for _, result := range plan.Results {
					if result.Apply != nil && result.Apply.Damage.Actual > 0 {
						g.awardDeathReward(result.Target, actor)
					}
				}
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：完成palette與indexed尾段 (%d targets)", id, len(plan.Results)))
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.awardNativeCommand2022Experience(actor, plan)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：完整演出不可用 (%v)", id, err)
			}
			return
		}
		if id >= 25 && id <= 27 {
			actor := g.sel
			err := g.startNativeCommand2022Presentation(actor, tgt, id, true, func(plan *battle.NativeAICommand2022Plan) {
				if id == 25 {
					g.publishActionResultMessage(fmt.Sprintf("原始指令 25：完成 palette 與 indexed 尾段 (%d targets)", len(plan.Results)))
				} else {
					for _, result := range plan.Results {
						if result.Apply != nil && result.Apply.Damage.Actual > 0 {
							g.awardDeathReward(result.Target, actor)
						}
					}
					g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：完成 palette 與 indexed 尾段 (%d targets)", id, len(plan.Results)))
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.awardNativeCommand2022Experience(actor, plan)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：完整演出不可用 (%v)", id, err)
			}
			return
		}
		if id == 24 {
			actor := g.sel
			err := g.startNativeCommand24Presentation(actor, tgt, func(results []battle.NativeCommand24Damage) {
				total := 0
				for _, result := range results {
					total += result.Damage
					if result.Damage > 0 {
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 24：傷害 %d", total))
				g.awardNativeCommandDerivedStrikeExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 24：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		}
		message := ""
		var err error
		var damageTargets []*battle.Unit
		var derivedStrikeResults []battle.NativeCommand24Damage
		switch {
		case id == 0:
			actor := g.sel
			err := g.startNativeCommand0Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 0：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 0：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 1:
			actor := g.sel
			err := g.startNativeCommand1Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 1：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 1：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 2:
			actor := g.sel
			err := g.startNativeCommand2Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 2：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 2：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 3:
			actor := g.sel
			err = g.startNativeCommand3Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 3：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 3：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 4 || id == 5:
			actor := g.sel
			err = g.startNativeCommand45Presentation(actor, tgt, id, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：命中 %d，傷害 %d", id, hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：演出不可用 (%v)", id, err)
			}
			return
		case id == 7:
			actor := g.sel
			err = g.startNativeCommand7Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 7：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 7：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 8:
			actor := g.sel
			err = g.startNativeCommand8Presentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 8：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 8：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 9:
			actor := g.sel
			err = g.startNativeCommand9PlayerPresentation(actor, tgt, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 9：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 9：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id >= 10 && id <= 12:
			actor := g.sel
			err = g.startNativeCommand1012PresentationAtCursor(actor, battle.Cell{X: g.curX, Y: g.curY}, id, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：命中 %d，傷害 %d", id, hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：indexed 演出不可用 (%v)", id, err)
			}
			return
		case id == 6:
			actor := g.sel
			err := g.startNativeCommand6PresentationAtCursor(actor, battle.Cell{X: g.curX, Y: g.curY}, func(results []battle.NativeCommandDamageResult) {
				hit, total := 0, 0
				for _, result := range results {
					if result.Hit {
						hit++
						total += result.Damage
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 6：命中 %d，傷害 %d", hit, total))
				g.awardNativeCommandDamageExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
				})
				g.checkResult()
			})
			if err != nil {
				g.msg = "原始指令 6：indexed 演出不可用 (" + err.Error() + ")"
			}
			return
		case id == 28 || id == 29 || id == 30:
			actor := g.sel
			then := func(results []battle.NativeCommand24Damage) {
				total := 0
				for _, result := range results {
					total += result.Damage
					if result.Damage > 0 {
						g.awardDeathReward(result.Target, actor)
					}
				}
				actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
				g.publishActionResultMessage(fmt.Sprintf("原始指令 %d：傷害 %d", id, total))
				g.awardNativeCommandDerivedStrikeExperience(actor, results)
				g.finishSuccessfulUnitAction(actor, func() {
					g.resetNativeTargetField()
					g.st.MaterializeNativeMapRangeMode(1)
					g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
					g.nativeCommand30SavedCursor = nil
				})
				g.checkResult()
			}
			var err error
			if id == 28 {
				err = g.startNativeCommand28Presentation(actor, tgt, then)
			} else if id == 30 {
				if g.nativeCommand30SavedCursor == nil {
					g.msg = "原始指令 30：缺少選取前游標"
					return
				}
				err = g.startNativeCommand30PresentationAtCursor(actor, *g.nativeCommand30SavedCursor, battle.Cell{X: g.curX, Y: g.curY}, then)
			} else {
				err = g.startNativeCommand29PresentationAtCursor(actor, battle.Cell{X: g.curX, Y: g.curY}, then)
			}
			if err != nil {
				g.msg = fmt.Sprintf("原始指令 %d：indexed 演出不可用 (%v)", id, err)
			}
			return
		case id == 31:
			results, e := g.st.ExecuteNativeCommandDerivedStrike(g.sel, tgt, id, g.rng)
			err = e
			derivedStrikeResults = results
			total := 0
			for _, result := range results {
				total += result.Damage
				damageTargets = append(damageTargets, result.Target)
			}
			message = fmt.Sprintf("原始指令 %d：傷害 %d", id, total)
		default:
			err = fmt.Errorf("native command target executor unavailable id=%d", id)
		}
		if err != nil {
			g.msg = fmt.Sprintf("原始指令 %d：請選擇有效目標 (%v)", id, err)
			return
		}
		for _, target := range damageTargets {
			g.awardDeathReward(target, g.sel)
		}
		actor := g.sel
		actor.SetMapPose(dirToward(actor.X, actor.Y, g.curX, g.curY))
		g.publishActionResultMessage(message)
		if derivedStrikeResults != nil {
			g.awardNativeCommandDerivedStrikeExperience(actor, derivedStrikeResults)
		}
		g.finishSuccessfulUnitAction(actor, func() {
			g.resetNativeTargetField()
			g.st.MaterializeNativeMapRangeMode(1)
			g.nativeCommand0Targeting, g.nativeCommandTargetID, g.sel, g.reach, g.moved = false, 0, nil, nil, false
		})
		g.checkResult()
		return
	}
	if !g.moved { // 移動階段
		switch {
		case g.curX == g.sel.X && g.curY == g.sel.Y: // 原地 → 不移動,開指令環
			g.clearNativePlayerMovement()
			g.moved = true
			g.reach = nil
			g.beginBattleActionOverlay()
		case g.reach[cur] && g.st.UnitAt(g.curX, g.curY) == nil: // 移動到可達空格:沿路徑逐格走
			p := g.st.Path(g.sel, g.curX, g.curY)
			if g.nativeMovePlan != nil {
				var err error
				p, err = g.nativeMovePlan.Path(cur)
				if err != nil {
					g.loadErr = err.Error()
					return
				}
				g.resetNativeTargetField()
				g.nativeMovePanel = nil
			}
			if len(p) >= 2 {
				g.walk = &walkAnim{u: g.sel, path: p}
				// 原版確認之後游標回到單位所在格：0x18960 先存下游標，
				// 0x18A26 以那個值呼叫 0x12CEA，逐格走回去。走的是鍵盤處理器，所以
				// 可見游標與鏡頭一起動——收據 fd2-move-confirm-cursor-20260909 的 cp0071
				// 量到游標 14→16 的同時可見游標 1→2（第三格由接著開始的走行
				// 步進先扣掉），正是「成對搬動」的形狀。0x18A14 先把 [0x51A83] 寫 0，
				// 0x18A2E 才寫回 1：走回去的每一格只動可見游標時不重繪，HUD anchor
				// 不評估（第六章 r3 seq 817：走回 (7,23) 可見 (2,6) 沒把小窗翻到右邊）。
				if g.st != nil {
					g.st.MaterializeNativeMapRangeMode(0)
				}
				g.focusNativeMapCursorOnUnit(g.sel)
				if g.st != nil {
					g.st.MaterializeNativeMapRangeMode(1)
				}
			} else { // 理論上不會(reach 內必可達),保底瞬移
				g.sel.SetMapPlacement(g.curX, g.curY, g.sel.Dir)
				g.moved = true
				g.beginBattleActionOverlay()
			}
			g.reach = nil
		}
		return
	}
	// 原生0x18F76共用0x115B6確認閘門。自己格不能在攻擊目標階段直接待機。
	if g.st.HasNativeMapViewState && !g.nativePhysicalAttackConfirmationAllowed() {
		return
	}
	// 攻擊階段：合法敵方格進攻擊；無raw來源的相容場景保留原地待機。
	if tgt := g.st.UnitAt(g.curX, g.curY); tgt != nil && tgt != g.sel &&
		tgt.Camp != battle.Own && g.st.InAttackRange(g.sel, g.curX, g.curY) {
		// 0x115b6 確認回來，0x18f86 的 0x4dbfc 先於攻擊演出清掉射程標記。
		g.resetNativeTargetField()
		// The original transaction requires both attack and defender-idle FIGANI
		// inputs. Preflight the complete separated pair before direction, RNG, HP,
		// EXP or acted state changes; a missing presentation must not become a
		// successful invisible attack.
		if err := g.ensureNativeAttackPresentation(g.sel.BattleFig, tgt.BattleFig); err != nil {
			g.loadErr = fmt.Sprintf("FIGANI attack presentation unavailable: %d -> %d: %v", g.sel.BattleFig, tgt.BattleFig, err)
			return
		}
		scene, err := g.prepareNativePhysicalScene(g.sel, tgt)
		if err != nil {
			g.loadErr = "physical attack scene unavailable: " + err.Error()
			return
		}
		// 攻擊者面向目標(FDICON 方向幀)
		g.sel.SetMapPose(dirToward(g.sel.X, g.sel.Y, g.curX, g.curY))
		nm := tgt.Name
		if nm == "" {
			nm = tgt.ClsName
		}
		anm := g.sel.Name
		if anm == "" {
			anm = g.sel.ClsName
		}
		defHP0 := tgt.HP
		fullResult, err := g.resolvePhysicalAttackFull(g.sel, tgt)
		if err != nil {
			g.msg = "攻擊：" + err.Error()
			return
		}
		attackResult := fullResult.Attack
		g.awardDeathReward(tgt, g.sel)
		message, messageErr := playerPhysicalAttackMessage(g.localeCatalog, g.sel, tgt, attackResult)
		if messageErr != nil {
			g.loadErr = "physical attack locale: " + messageErr.Error()
			return
		}
		g.publishPhysicalAttackMessage(message)
		actor := g.sel
		g.atk = g.newAtkAnim(actor.BattleFig, tgt.BattleFig, anm, nm,
			actor.HP, actor.MaxHP, actor.Lv, actor.MP, actor.MaxMP,
			tgt.Lv, tgt.MP, tgt.MaxMP,
			defHP0, tgt.HP, tgt.MaxHP, g.terrainAt(g.curX, g.curY), true)
		// 反擊接成同一段演出的第二半，與原版一樣不重新滑入。
		g.attachCounterPresentation(g.atk, actor, tgt, attackResult)
		if g.atk != nil {
			g.atk.nativeScene = scene
			if err := g.attachNativePhysicalBody(scene, fullResult); err != nil {
				g.loadErr = "physical attack body: " + err.Error()
				g.atk = nil
				return
			}
			g.atk.after = func() {
				g.finishSuccessfulUnitAction(actor, nil)
			}
		} else {
			// The complete pair was preflighted above. Reaching this branch means
			// the cache contract changed between settlement and player creation;
			// stop rather than pretending the invisible presentation succeeded.
			g.loadErr = fmt.Sprintf("FIGANI attack presentation disappeared after preflight: %d -> %d", actor.BattleFig, tgt.BattleFig)
			return
		}
		g.sel, g.reach, g.moved = nil, nil, false
		g.checkResult()
	} else if g.curX == g.sel.X && g.curY == g.sel.Y { // 原地待命
		g.resetNativeTargetField()
		g.finishSelectedWait()
	}
}

// checkResult 檢查勝負(失敗條件:索爾死;勝利:敵全滅,doc28 第1章)。
func (g *Game) checkResult() {
	if g.result != "" || g.sc == nil || g.nativeChapterResult != nil {
		return
	}
	// 死亡程式還沒跑完（例如頭目的死亡台詞）就先不判；跑完的續行會再判一次。
	if g.nativeDeathProgramsPending() {
		return
	}
	if g.nativeActionDeathPresentationPending() || g.nativeCh28PostPresent != nil {
		return
	}
	if len(g.sc.NativeResultRules) != 0 {
		g.beginNativeChapterResult()
		return
	}
	protect := "索爾"
	if g.camp != nil {
		if n := g.camp.Node(); n != nil && n.Protect != "" {
			protect = n.Protect
		}
	}
	alive, err := g.protectedBattleUnitAlive(protect)
	if err != nil {
		g.loadErr = "battle protection: " + err.Error()
		return
	}
	if !alive {
		g.result = "lose"
		g.beginNativeDefeatIfConfigured()
		return
	}
	// 章節 handler（第十章 0x20707）在 0x205BE 之後覆寫結果碼 1。
	if g.sc.NativeResultCode1(g.st) {
		g.result = "lose"
		g.beginNativeDefeatIfConfigured()
		return
	}
	if r := g.st.Result(""); r != "" {
		g.result = r
		g.beginNativeDefeatIfConfigured()
	}
}

// 陣營顏色(M1 暫用色塊,M2/sprite 後換真圖)。
func campColor(c battle.Camp) color.RGBA {
	switch c {
	case battle.Own:
		return color.RGBA{0x40, 0x80, 0xff, 0xff} // 藍
	case battle.Ally:
		return color.RGBA{0x40, 0xc0, 0x40, 0xff} // 綠
	default:
		return color.RGBA{0xe0, 0x40, 0x40, 0xff} // 紅
	}
}

func (g *Game) tileAt(idx int) *ebiten.Image {
	if idx < 0 || idx >= len(g.tiles) {
		return nil
	}
	return g.tiles[idx]
}

func (g *Game) Update() error {
	g.syncBalanceState()
	defer g.syncBalanceState()

	g.playerPosterCycleRequested = false
	defer func() {
		g.playerThemeRequested, g.playerLocaleRequested, g.playerInterfaceRequested = false, false, false
		g.playerSpeedRequested, g.playerFontRequested, g.playerFullscreenRequested = false, false, false
	}()
	defer g.recordInputAuditState()
	defer g.traceRunLog()
	g.frame++
	if g.playerPosterControlsAllowed() && keyJustPressed(ebiten.KeyF10) {
		g.playerPosterCycleRequested = true
		return nil // Presentation input must not also advance a dialogue or map.
	}
	if g.playerFullscreenRequested || (inpututil.IsKeyJustPressed(ebiten.KeyEnter) && (ebiten.IsKeyPressed(ebiten.KeyAlt) || ebiten.IsKeyPressed(ebiten.KeyAltLeft) || ebiten.IsKeyPressed(ebiten.KeyAltRight))) {
		ebiten.SetFullscreen(!ebiten.IsFullscreen())
		return nil
	}
	if !nativeModifierHeld() && keyJustPressed(ebiten.KeyF12) { // 全域：按鍵設定面板（手把 Start 預設對應 F12）
		g.openControlsPanel()
		return nil
	}
	if g.nativeDefeat != nil {
		g.stepNativeDefeat(g.gameNow())
		return nil
	}
	if g.startupBlocked {
		return nil
	}
	g.stepSFXVoices()
	g.stepActionOverlayLifecycle()
	g.stepNativeSystemInfoUI()
	g.stepNativePlayerStatus()
	g.stepNativeSystemEndTurn()
	g.stepNativeClassUILifecycle(g.gameNow())
	if g.nativeEnding == nil && !nativeModifierHeld() && keyJustPressed(ebiten.KeyF1) {
		g.helpVisible = !g.helpVisible
	}
	if g.helpVisible {
		if keyJustPressed(ebiten.KeyEscape) {
			g.helpVisible = false
		}
		return nil
	}
	if g.transientUI {
		return nil
	}
	if state := g.nativeSystemEndTurnUI; state != nil && state.rewardMessage != nil {
		// 0x1AA1D 的訊息是同步的：開框、0x16C57(0) 等任一鍵、關框期間 AI 與玩家輸入都不動。
		if state.rewardMessage.awaitAck && g.nativeClassUIJob == nil &&
			len(appendJustPressedKeys(nil)) != 0 {
			g.acknowledgeNativeDeathRewardMessage()
		}
		return nil
	}
	if g.nativeSystemExitRequested {
		return ebiten.Termination
	}
	g.stepNativeChurchUILifecycle(g.gameNow())
	g.stepNativeShopUILifecycle(g.gameNow())
	g.stepNativeTownUILifecycle(g.nativeTownUIClock.Sample(g.gameNow()))
	g.stepNativePreparationUILifecycle(g.gameNow())
	g.pollModernThemeLoad()                                                                                         // 背景載入完成時補做第一次 F2／F11
	g.surfaceModernThemeNotices()                                                                                   // 延後檢查拒收時告訴玩家已改用原版圖
	if g.nativeEnding == nil && !nativeModifierHeld() && (g.playerThemeRequested || keyJustPressed(ebiten.KeyF2)) { // 全域：忠實／現代主題
		g.cycleTheme()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && (g.playerInterfaceRequested || keyJustPressed(ebiten.KeyF11)) {
		g.cycleInterfaceMode()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && keyJustPressed(ebiten.KeyF3) { // 全域：切換音源
		g.cycleBGMSource()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && (g.playerLocaleRequested || keyJustPressed(ebiten.KeyF4)) { // 全域：切換官方語系
		g.cycleLocale()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && (g.playerFontRequested || keyJustPressed(ebiten.KeyF7)) { // 全域：切換字級
		g.cycleFontScale()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && (g.playerSpeedRequested || keyJustPressed(ebiten.KeyF8)) {
		g.cyclePlayerSpeed()
	}
	if g.nativeEnding == nil && !nativeModifierHeld() && keyJustPressed(ebiten.KeyF6) { // 全域：音樂開關
		if g.toggleNativeSystemOption(0) {
			if g.currentNativeSystemOptions().MusicEnabled() {
				g.msg = "音樂：開啟"
			} else {
				g.msg = "音樂：關閉"
			}
		}
	}
	if g.nativeEnding == nil && ebiten.IsKeyPressed(ebiten.KeyControl) && inpututil.IsKeyJustPressed(ebiten.KeyF12) { // 全域：Ctrl+F12 開發除錯 HUD 開關（實體鍵）
		g.debug = !g.debug
	}
	if g.bannerT > 0 {
		g.bannerT--
		if g.bannerT == 0 {
			g.bannerFrame = nil
		}
	}
	if g.titlePhase != "" {
		if g.titleUpdate() {
			if g.shotPath != "" && g.shotTaken { // 截圖模式在 title 也要能退出
				return ebiten.Termination
			}
			return nil
		}
	}
	if g.nativeEnding != nil {
		endingConfirm := keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace)
		reviewExit := keyJustPressed(ebiten.KeyEscape)
		if err := g.applyNativeEndingInput(
			endingConfirm, reviewExit, len(appendJustPressedKeys(nil)) != 0,
		); err != nil {
			g.loadErr = "native ending input: " + err.Error()
			return err
		}
		now := g.gameNow()
		if g.nativeEndingNow != nil {
			now = g.nativeEndingNow()
		}
		if err := g.nativeEnding.advance(now, &g.nativeRNGState); err != nil {
			g.loadErr = "native ending: " + err.Error()
			return err
		}
		if g.nativeEnding.atNativeMontageGate() && g.nativeEnding.montage == nil && !g.nativeEnding.montageStartAttempted {
			// Failure here keeps the explicitly approximate fallback available;
			// it never substitutes a guessed native renderer in faithful mode.
			_ = g.startCampaignNativeMontage()
		}
		if g.nativeEnding.atNativeMontageGate() && g.nativeEnding.montage != nil &&
			g.nativeEnding.montage.Ready() && !g.nativeEnding.tailStartAttempted {
			// Explicit approximate mode consumes the provenance-checked 20-entry
			// source schedule, then holds the final native image. Faithful mode
			// never reaches this adapter.
			_ = g.startCampaignNativeTail()
		}
		dialogueWasQueued := g.nativeEnding.dialogue != nil
		if err := g.queueNativeEndingDialogue(); err != nil {
			g.loadErr = "native ending dialogue: " + err.Error()
			return err
		}
		g.consumeNativeEndingAudioAtGate()
		if dialogueWasQueued {
			if err := g.stepNativeEndingDialogue(endingConfirm); err != nil {
				g.loadErr = "native ending dialogue: " + err.Error()
				return err
			}
		}
		if endingConfirm && g.finishCampaignNativeEndingFallback() {
			return nil
		}
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeFieldEvent61 != nil {
		g.stepNativeFieldEvent61Tick(
			g.nativeFieldEvent61.clock.Sample(g.gameNow()),
		)
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeEndTurnRecovery != nil {
		g.stepNativeEndTurnRecovery(g.gameNow())
		return nil
	}
	if g.nativeAIIdleRecovery != nil {
		g.stepNativeAIIdleRecovery()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeCh20SkyKey != nil {
		g.stepNativeCh20SkyKey()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeCh23Loop != nil {
		g.stepNativeCh23Loop()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.native2189A != nil {
		g.stepNative2189A()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeUnitPresent != nil {
		g.stepNativeUnitPresent()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	if g.nativeCh28PostPresent != nil {
		g.stepNativeCh28PostPresent()
		if g.shotPath != "" && g.shotTaken {
			return ebiten.Termination
		}
		return nil
	}
	// 攻擊演出推進(FIGANI 全身分鏡;演出期間鎖玩家輸入)
	//
	// 一個顯示 tick 不是一個 60 Hz 畫格。原版 `sub_2939D` 對每一格重複
	// `cell+6` 次 `sub_17AA9(1)`，也就是每格停留 `cell+6` 個 BIOS tick；
	// fpt 是重製端在一個原版延遲單位裡插幾個顯示 tick 的解析度，所以一個顯示
	// tick 的長度是「一個 BIOS tick ÷ fpt」。照 60 Hz 一格一 tick 會讓整段快
	// 約 9%（50 對 54.925 毫秒）。BIOS tick 常數與回合橫幅同源，見
	// docs/knowledge-base/105-phase-banner-timing-20260910.md。
	if g.atk != nil {
		a := g.atk
		if scene := a.nativeScene; scene != nil && scene.body != nil && scene.preludeFrame >= len(scene.preludeImages) {
			if err := g.stepNativePhysicalBodyMillis(scene, 1000.0/60); err != nil {
				return nil
			}
		} else {
			ticks, rest := attackPresentationTicks(a.accumMillis+1000.0/60, a.fpt)
			a.accumMillis = rest
			for ; ticks > 0 && g.atk != nil; ticks-- {
				if err := g.stepAttackPresentationTick(); err != nil {
					return nil
				}
			}
		}
	}
	// 行軍動畫(spawn_march):進場位移緩動歸零,到位轉正面待機
	if g.st != nil {
		for _, u := range g.st.Units {
			if u.OffX != 0 {
				u.OffX *= 0.85
				if u.OffX < 1 && u.OffX > -1 {
					u.OffX = 0
				}
			}
			if u.OffY != 0 {
				u.OffY *= 0.85
				if u.OffY < 1 && u.OffY > -1 {
					u.OffY = 0
					u.SetMapPose(0) // 到位面向鏡頭待機
				}
			}
		}
	}
	// 移動動畫:原版每格 unit+4=1..6，第7 tick提交目的格。
	g.stepBattleWalk()
	g.aiStep() // AI 回合驅動(aiBusy 時逐單位行走→攻擊演出)
	g.stepNativeStoryDialogueProgress()
	g.stepDialogueMouth()
	// 截圖模式:到指定幀後自動退出(畫面已於 Draw 存檔)。逐幀攻擊序列
	// 只有 `FD2_SHOT_SERIES` 時也必須進入同一個 setup，否則攻擊演出永遠
	// 不會建立，逐幀工具只能得到空目錄而無法驗證 GUI 時序。
	if g.shotPath != "" || g.shotSeries != "" {
		// Apply screenshot-only setup immediately before capture, after scenario
		// setup has had time to spawn its party. Frame 1 is too early for
		// FD2_SHOT_RING on battle-start event scenarios.
		if !g.shotSetup && g.frame >= g.shotFrame-1 {
			g.shotSetup = true
			if spec := os.Getenv("FD2_SHOT_CHURCH_STATE"); spec != "" {
				selection, pulse, gold, ok := parseNativeChurchShotState(spec)
				if !ok || !g.setNativeChurchShotState(selection, pulse, gold) {
					return fmt.Errorf(
						"FD2_SHOT_CHURCH_STATE expects selection 0..3,pulse 0..3,gold 0..99999999 on a stable native church menu: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_TOWN_STATE"); spec != "" {
				selection, pulse, ok := parseNativeTownShotState(spec)
				if !ok || !g.setNativeTownShotState(selection, pulse) {
					return fmt.Errorf(
						"FD2_SHOT_TOWN_STATE expects selection 0..5,pulse 0..3 on a native town node: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_STATE"); spec != "" {
				service, pulse, gold, ok := parseNativeShopShotState(spec)
				if !ok || !g.setNativeShopShotState(service, pulse, gold) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_STATE expects service 0..3,pulse 0..3,gold 0..99999999 on a stable native shop menu: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_PURCHASE_STATE"); spec != "" {
				selection, start, gold, ok :=
					parseNativeShopPurchaseShotState(spec)
				if !ok ||
					!g.setNativeShopPurchaseShotState(selection, start, gold) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_PURCHASE_STATE expects selection,start-even,gold on a claimed native shop with a stable valid item window: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_CONFIRM_STATE"); spec != "" {
				good, choice, pulse, gold, ok :=
					parseNativeShopConfirmShotState(spec)
				if !ok ||
					!g.setNativeShopConfirmShotState(
						good, choice, pulse, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_CONFIRM_STATE expects good,choice,pulse,gold on a claimed native shop with a valid editable good: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_INSUFFICIENT_STATE"); spec != "" {
				good, gold, ok :=
					parseNativeShopInsufficientShotState(spec)
				if !ok ||
					!g.setNativeShopInsufficientShotState(good, gold) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_INSUFFICIENT_STATE expects good,gold with gold below the editable price on a claimed native shop: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_EQUIPMENT_RECIPIENT_STATE"); spec != "" {
				good, selection, start, cycle, gold, ok :=
					parseNativeShopEquipmentRecipientShotState(spec)
				if !ok ||
					!g.setNativeShopEquipmentRecipientShotState(
						good, selection, start, cycle, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_EQUIPMENT_RECIPIENT_STATE expects good,selection,start,cycle,gold on an admitted native equipment recipient party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_EQUIP_STATE"); spec != "" {
				mode, unit, item, start, gold, ok :=
					parseNativeShopEquipShotState(spec)
				if !ok ||
					!g.setNativeShopEquipShotState(
						mode, unit, item, start, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_EQUIP_STATE expects roster|panel,unit,item,start,gold on an admitted native equip party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_TRANSFER_STATE"); spec != "" {
				mode, source, item, selection, start, gold, ok :=
					parseNativeShopTransferShotState(spec)
				if !ok ||
					!g.setNativeShopTransferShotState(
						mode, source, item, selection, start, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_TRANSFER_STATE expects intro|source|items|dest_prompt|dest,source,item,selection,start,gold on an admitted native transfer party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE"); spec != "" {
				mode, source, item, destination, postSource, selection, start, gold, ok :=
					parseNativeShopTransferSuccessShotState(spec)
				if !ok || !g.setNativeShopTransferSuccessShotState(
					mode, source, item, destination, postSource, selection, start, gold,
				) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE expects success_intro|success_items,source,item,destination,post_source,selection,start,gold on an admitted native transfer party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_SELL_STATE"); spec != "" {
				mode, unit, selection, start, cycle, gold, ok :=
					parseNativeShopSellShotState(spec)
				if !ok ||
					!g.setNativeShopSellShotState(
						mode, unit, selection, start, cycle, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_SELL_STATE expects roster|items,unit,selection,start,cycle,gold on an admitted native sell party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_SELL_CONFIRM_STATE"); spec != "" {
				unit, item, choice, pulse, gold, ok :=
					parseNativeShopSellConfirmShotState(spec)
				if !ok ||
					!g.setNativeShopSellConfirmShotState(
						unit, item, choice, pulse, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_SELL_CONFIRM_STATE expects unit,item,choice,pulse,gold on an admitted native sell party: %q",
						spec,
					)
				}
			}
			if spec := os.Getenv("FD2_SHOT_SHOP_SELL_SUCCESS_STATE"); spec != "" {
				phase, unit, item, state, gold, ok :=
					parseNativeShopSellSuccessShotState(spec)
				if !ok ||
					!g.setNativeShopSellSuccessShotState(
						phase, unit, item, state, gold,
					) {
					return fmt.Errorf(
						"FD2_SHOT_SHOP_SELL_SUCCESS_STATE expects timeline|credit|return,unit,item,step|cycle,gold on an admitted native sell party: %q",
						spec,
					)
				}
			}
			if os.Getenv("FD2_SHOT_DISMISS_DIALOG") != "" {
				for len(g.dialog) > 0 {
					g.dialog = g.dialog[:len(g.dialog)-1]
				}
				g.dlgShown, g.dlgPhase, g.dlgPage, g.dlgScrollT = dlgNone, 0, 0, 0
			}
			for i := 0; i < g.shotTurn; i++ { // 推進 N 個回合(觸發增援事件),驗證進場
				g.endTurn()
			}
			if g.shotCurX != 0 || g.shotCurY != 0 {
				g.positionScreenshotCursor(g.shotCurX, g.shotCurY)
			}
			if g.shotSel {
				g.confirm()
			}
			if os.Getenv("FD2_SHOT_RING") != "" { // 截圖驗證:建立可重現的戰場 action-overlay state
				g.dialog = nil // 清開場對白(避免蓋住環)
				for _, unit := range g.st.Units {
					// The shot harness proves renderer state, not player eligibility;
					// event-driven scenarios can still have all party records hidden
					// at this exact frame. Pick the first materialized unit deterministically.
					if unit != nil {
						g.sel, g.curX, g.curY = unit, unit.X, unit.Y
						break
					}
				}
				if g.sel != nil {
					g.moved, g.reach = true, nil
					g.beginActionOverlayOpen(1)
					// Default capture is the settled oracle. A documented
					// open:N/close:N override exposes each recovered present
					// without introducing synthetic input timing.
					g.actionOverlayPhase = actionOverlayOpen
					g.actionOverlayFrame = 3
					if spec := os.Getenv("FD2_SHOT_RING_FRAME"); spec != "" {
						phase, rawFrame, found := strings.Cut(spec, ":")
						frame, err := strconv.Atoi(rawFrame)
						if found && err == nil && frame >= 0 && frame < 4 {
							switch phase {
							case "open":
								g.actionOverlayPhase, g.actionOverlayFrame = actionOverlayOpening, frame
								g.actionOverlayShotHold = true
							case "close":
								g.actionOverlayPhase, g.actionOverlayFrame = actionOverlayClosing, frame
								g.actionOverlayShotHold = true
							}
						}
					}
				}
			}
			if os.Getenv("FD2_SHOT_COMMAND") != "" && g.st != nil {
				// The raw command-grid oracle must choose a unit that actually owns
				// a materialized native command mask. The generic ring fixture may
				// have selected an enemy or a story-only record first.
				g.dialog = nil
				for _, unit := range g.st.Units {
					if unit != nil && len(unit.NativeCommandIDs()) > 0 {
						g.sel, g.curX, g.curY = unit, unit.X, unit.Y
						break
					}
				}
				if g.sel != nil {
					g.resetActionOverlayLifecycle()
					g.nativeCommandOpen, g.nativeCommandSel = true, 0
				}
			}
			if os.Getenv("FD2_SHOT_SPELL") != "" { // 截圖驗證:開法術選單
				g.dialog = nil
				g.confirm()
				g.confirm()
				if g.sel != nil && len(g.sel.Spells) > 0 {
					g.resetActionOverlayLifecycle()
					g.spellOpen, g.spellSel = true, 0
				}
			}
			if v := os.Getenv("FD2_SHOT_ATTACK"); v != "" { // 全螢幕戰鬥演出(驗證用):亞雷斯打盜賊
				g.dialog = nil // 清開場對白(避免蓋住演出)
				fig, _ := strconv.Atoi(v)
				// FD2_SHOT_ATTACK_INCOMING 換成「盜賊打亞雷斯」。台座跟的是我方
				// slice，不是當回合攻守，所以兩個方向都要能拍才驗得了圖層順序；
				// 只翻 atkOwn 而不換攻守單位會拍出「面板寫我方、圖還是我方在攻」
				// 的假樣本，驗不到真正的受擊側。
				atkGroup, defGroup := fig, 96
				atkName, defName := "亞雷斯", "盜賊"
				atkHP, atkMax, atkLV := 48, 48, 1
				defLV, defHP0, defHP1, defMax := 2, 28, 8, 28
				atkOwn := true
				if os.Getenv("FD2_SHOT_ATTACK_INCOMING") != "" {
					atkGroup, defGroup = 96, fig
					atkName, defName = "盜賊", "亞雷斯"
					atkHP, atkMax, atkLV = 28, 28, 2
					defLV, defHP0, defHP1, defMax = 1, 48, 38, 48
					atkOwn = false
				}
				g.atk = g.newAtkAnim(atkGroup, defGroup, atkName, defName,
					atkHP, atkMax, atkLV, 0, 0, defLV, 0, 0, defHP0, defHP1, defMax, 0, atkOwn)
				if g.atk == nil {
					g.loadErr = fmt.Sprintf("FD2_SHOT_ATTACK FIGANI presentation unavailable: %d", fig)
				}
			}
			if os.Getenv("FD2_SHOT_ATKSEL") != "" { // 截圖驗證:選單位→原地開環→模擬環選「攻擊」(ringSel==1)
				// 關環,進攻擊目標選擇階段(驗證武器攻擊距離高亮,doc32;搭配 FD2_SHOT_CUR 指定選哪個單位)。
				// 環的 case1 本身由 ringInput() 真實按鍵觸發(inpututil 偵測,截圖模式無法送假按鍵),
				// 這裡直接複製 case1 的狀態轉移(g.ring=false),不能改呼叫 g.confirm() 三次
				// (ring 開啟時 confirm() 不會攔下,會落到「在自己格→待命」把 g.sel 清掉)。
				g.dialog = nil
				g.confirm() // 選取游標上的單位
				g.confirm() // 原地(游標未動)→ 開指令環(moved=true, ring=true, ringSel=1)
				g.resetActionOverlayLifecycle()
				if message, ok := g.localeMessage("battle.attack.choose_target"); ok {
					g.publishActionResultMessage(message)
				}
				if v := os.Getenv("FD2_SHOT_CUR2"); v != "" { // 進攻擊階段後把游標挪開(驗證高亮不被HUD面板擋住)
					fmt.Sscanf(v, "%d,%d", &g.curX, &g.curY)
				}
			}
		}
		if g.shotSeries != "" { // 逐幀模式:演出播完才退出
			if g.frame > 2 && g.atk == nil {
				return ebiten.Termination
			}
		} else if g.shotTaken {
			return ebiten.Termination
		}
	}
	if g.m == nil {
		return nil
	}
	g.stepStoryWalks()         // 場景走位動畫(doc46 §5.3);storyWalks 為空時內部直接返回
	g.stepActJobAtUpdateRate() // beat「act」以約18.2065Hz來源拍投影到60Hz更新
	g.stepFocusUnit()          // beat「focus_unit」依原版安全帶逐格移動游標／鏡頭
	g.stepDlgAnim()            // 對話框換人縮/展動畫(使用者回饋 #3)
	if g.dlgScrollT > 0 {
		g.dlgScrollT--
	}
	g.stepFade()                                 // 場景淡出/淡入轉場(doc46 §5.2;beat「fade」兩個方向都靠 then 接回下一拍)
	g.stepTransitionReveal()                     // native 0x24b4d alternating present loop
	g.stepNativeIndexedTransition()              // native 0x24618 indexed map/palette transition
	g.stepNativeCommandHealPresentation()        // native 0x21EB1 command 13..16 indexed presentation
	g.stepNativeCommandModifierPresentation()    // native 0x1D6C8 command 17..19 palette presentation
	g.stepNativeAICommandModifierPresentation()  // native 0x1541F enemy command17..19 handler tail
	g.stepNativeCommand0Presentation()           // native 0x2A6BD→0x26152 command0 battle presentation
	g.stepNativeCommand1Presentation()           // native 0x2A6BD→0x262EF command1 battle presentation
	g.stepNativeCommand2Presentation()           // native 0x2A6BD→0x26528 command2 battle presentation
	g.stepNativeCommand3Presentation()           // native 0x2A6BD→0x26795 command3 battle presentation
	g.stepNativeCommand5Presentation()           // native 0x2A6BD→0x26BFD command5 battle presentation
	g.stepNativeCommand6Presentation()           // native 0x2A6BD→0x26E39 command6 battle presentation
	g.stepNativeCommand7Presentation()           // native 0x2A6BD→0x272B8 command7 battle presentation
	g.stepNativeCommand8Presentation()           // native 0x2A6BD→0x274B0 command8 battle presentation
	g.stepNativeCommand9PlayerPresentation()     // native 0x1CFF0→0x214AD player command9 map presentation
	g.stepNativeCommand9AIPresentation()         // native 0x2A6BD→0x275D6 enemy command9 presentation
	g.stepNativeCommand1012Presentation()        // native 0x21527/0x2185F/0x21A9E player map presentation
	g.stepNativeCommand24Presentation()          // native 0x276EC selector32 FIGANI presentation
	g.stepNativeCommand29Presentation()          // native 0x276EC selector34 multi-target FIGANI presentation
	g.stepNativeCommand32Presentation()          // native 0x27FC9→0x2111A player command32 presentation
	g.stepNativeCommand33Presentation()          // native 0x27FC9→0x211A4 player command33 presentation
	g.stepNativeCommand34Presentation()          // native 0x27FC9→0x22721/0x22866/0x22997 player command34 presentation
	g.stepNativeCommand35Presentation()          // native 0x27FC9→0x22D1B×3 player command35 presentation
	g.stepNativeAIItemPresentation()             // native 0x15055→0x211A4 AI item type5/13 tail
	g.stepNativeTownDeparture()                  // native 0x2d190 town caller
	g.stepNativePaletteRamp()                    // native 0x1f882/0x1f525 whole-DAC ramps
	g.stepNativePalettePulse()                   // native 0x35E5A whole-DAC pulse
	g.stepNativeSpawnIntro()                     // native 0x32999 twelve-pass indexed spawn transition
	g.stepNativeTurnStaging()                    // typed raw-camp0 pre-AI staging helper
	if g.camp != nil && g.storyAutoAdvance > 0 { // 無對白節點自動轉場倒數(行軍蒙太奇)
		g.storyAutoAdvance--
		if g.storyAutoAdvance == 0 {
			if n := g.camp.Node(); n != nil {
				g.advanceStoryNode(n)
			}
		}
	}
	if g.beatDelay > 0 { // beat「delay」倒數(doc50 0x375b2)
		g.beatDelay--
		if g.beatDelay == 0 {
			g.beatAdvance()
		}
	}
	g.stepBattleEventDelay()
	if g.curX != g.prevCurX || g.curY != g.prevCurY { // 游標移動音
		g.playSFX(sfxCursor)
		g.prevCurX, g.prevCurY = g.curX, g.curY
	}
	// 相機跟隨游標(置中,夾在地圖內;先於各攔截,避免環/選單開啟時相機停擺)
	// storyBG 場景背景模式鏡頭固定(enterNode 已設 CamX/CamY),不跟游標走。
	// FollowWalk 節點例外:走位期間鏡頭鎖定走位者(原版長廊運鏡,2-1;視野=320×200 世界px)。
	if g.camPan != nil {
		g.stepCamPan()
	} else if g.storyBG {
		switch {
		case g.followWalk && len(g.storyWalks) > 0:
			w := g.storyWalks[0]
			u := &g.storyActors[w.actor]
			vw, vh := logicalW/storyZoom, logicalH/storyZoom
			g.camX = float64(u.X*g.m.TileW) + u.OffX + float64(g.m.TileW)/2 - float64(vw)/2
			g.camY = float64(u.Y*g.m.TileH) + u.OffY + float64(g.m.TileH)/2 - float64(vh)/2
			clamp(&g.camX, 0, float64(g.m.W*g.m.TileW-vw))
			clamp(&g.camY, 0, float64(g.m.H*g.m.TileH-vh))
			if g.camMaxY > 0 && g.camY > g.camMaxY { // 場景鏡頭上限(王座廳擋草地;走位者可從畫面外走入)
				g.camY = g.camMaxY
			}
		}
	} else if g.battleEvent == nil && g.nativeTurnStaging == nil {
		if !g.syncNativeMapView() {
			g.camX = float64(g.curX*g.m.TileW - logicalW/2 + g.m.TileW/2)
			g.camY = float64(g.curY*g.m.TileH - logicalH/2 + g.m.TileH/2)
			clamp(&g.camX, 0, float64(g.m.W*g.m.TileW-logicalW))
			clamp(&g.camY, 0, float64(g.m.H*g.m.TileH-logicalH))
		}
	}
	if g.nativeHealPresentation != nil || g.nativeModifierPresentation != nil || g.nativeAICommandModifier != nil || g.nativeAIItemPresentation != nil || g.nativeCmd0Presentation != nil || g.nativeCmd1Presentation != nil || g.nativeCmd2Presentation != nil || g.nativeCmd3Presentation != nil || g.nativeCmd5Presentation != nil || g.nativeCmd6Presentation != nil || g.nativeCmd7Presentation != nil || g.nativeCmd8Presentation != nil || g.nativeCmd9Player != nil || g.nativeCmd9AIPresentation != nil || g.nativeCmd1012 != nil || g.nativeCmd24Presentation != nil || g.nativeCmd29Presentation != nil || g.nativeCmd32Presentation != nil || g.nativeCmd33Presentation != nil || g.nativeCmd34Presentation != nil || g.nativeCmd35Presentation != nil {
		return nil
	}
	if g.nativeSystemInfoUI != nil {
		g.ringInput()
		return nil
	}
	// 35D60的六次35E5A是同步演出；續行前不可開啟另一個END owner。
	// READY: fd2_ch29_flow_20261017.json event76_input_gate_contract。
	if g.nativePalettePulse != nil {
		return nil
	}
	if !nativeModifierHeld() && keyJustPressed(ebiten.KeyF5) { // 快速存檔:節點進度;戰鬥中可操作時附戰場快照(battle_snapshot.go)
		g.saveGame()
	}
	if !nativeModifierHeld() && keyJustPressed(ebiten.KeyF9) { // 快速讀檔
		g.loadGame()
	}
	if g.nativeLevelUpDialogue != nil {
		g.stepNativeLevelUpDialogue(nativeBattleDialogueAdvanceInput(
			keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace),
			keyJustPressed(ebiten.KeyEscape)))
		return nil // 0x1E292 同步：對話期間不進 AI 與其他輸入
	}
	if g.battleEvent != nil || g.nativeTurnStaging != nil {
		g.handleBattleEventDialogueInput(nativeBattleDialogueAdvanceInput(
			keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace),
			keyJustPressed(ebiten.KeyEscape)))
		return nil // PAN/delay/dialogue sequence blocks battle input and repeated end-turn
	}
	if g.campInput() { // campaign 節點(story/choice/ending/勝敗轉場)攔截輸入
		return nil
	}
	// 0x1A30B is synchronous: map input resumes only after the AI phase.
	// Dialogue input still belongs to its existing owner below.
	if g.aiBusy && len(g.dialog) == 0 {
		return nil
	}
	if g.nativePlayerStatus != nil {
		if keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace) || keyJustPressed(ebiten.KeyEscape) {
			g.advanceNativePlayerStatus()
		}
		return nil
	}
	if g.nativePlayerFocus != nil {
		g.stepNativePlayerFocus()
		return nil
	}
	if g.ringInput() { // radial 指令環 / 法術選單
		return nil
	}
	if len(g.dialog) > 0 { // 戰鬥起手對白(g.camp==nil 直接開局,或 campaign battle 節點無 story 攔截):Enter/Space/Esc 逐句清除
		if nativeBattleDialogueAdvanceInput(
			keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace),
			keyJustPressed(ebiten.KeyEscape)) {
			g.dlgAdvance() // 翻頁優先,翻完換句(長對白分頁,不截斷)
		}
		return nil
	}
	if g.nativeItemTargeting { // 原始物品第一階段 target selector：ESC 回物品列
		if keyJustPressed(ebiten.KeyEscape) || keyJustPressed(ebiten.KeyBackspace) {
			g.cancelNativeItemTargetModal()
			return nil
		}
	}
	if g.nativeItemRelocating {
		if keyJustPressed(ebiten.KeyEscape) || keyJustPressed(ebiten.KeyBackspace) {
			g.cancelNativeItemTargetModal()
			return nil
		}
	}
	if g.castSp != nil || g.nativeCommand0Targeting { // native target selection: ESC 回 command grid
		if keyJustPressed(ebiten.KeyEscape) {
			g.cancelNativeCommandTargetSelection()
			return nil
		}
	}
	// 游標移動:方向鍵 / WASD(按住持續移動,keyRepeat)/ 觸控
	if g.nativeMovePanel != nil && len(appendJustPressedKeys(nil)) > 0 {
		g.nativeMovePanel = nil
	}
	if keyRepeat(ebiten.KeyArrowLeft) || keyRepeat(ebiten.KeyA) {
		g.moveMapCursor(-1, 0)
	}
	if keyRepeat(ebiten.KeyArrowRight) || keyRepeat(ebiten.KeyD) {
		g.moveMapCursor(1, 0)
	}
	if keyRepeat(ebiten.KeyArrowUp) || keyRepeat(ebiten.KeyW) {
		g.moveMapCursor(0, -1)
	}
	if keyRepeat(ebiten.KeyArrowDown) || keyRepeat(ebiten.KeyS) {
		g.moveMapCursor(0, 1)
	}
	// 觸控:點哪格移到哪格
	for _, id := range inpututil.AppendJustPressedTouchIDs(nil) {
		tx, ty := ebiten.TouchPosition(id)
		tx, ty, accepted := g.playerTouchCoordinates(tx, ty)
		if !accepted {
			continue
		}
		targetX := (int(g.camX) + tx) / g.m.TileW
		targetY := (int(g.camY) + ty) / g.m.TileH
		if targetX < 0 {
			targetX = 0
		} else if targetX >= g.m.W {
			targetX = g.m.W - 1
		}
		if targetY < 0 {
			targetY = 0
		} else if targetY >= g.m.H {
			targetY = g.m.H - 1
		}
		for g.curX < targetX {
			g.moveMapCursor(1, 0)
		}
		for g.curX > targetX {
			g.moveMapCursor(-1, 0)
		}
		for g.curY < targetY {
			g.moveMapCursor(0, 1)
		}
		for g.curY > targetY {
			g.moveMapCursor(0, -1)
		}
	}
	g.followPointerOnMap() // 滑鼠：移動或點下時游標跟到指向的格子
	// 邊界
	if g.curX < 0 {
		g.curX = 0
	}
	if g.curY < 0 {
		g.curY = 0
	}
	if g.curX >= g.m.W {
		g.curX = g.m.W - 1
	}
	if g.curY >= g.m.H {
		g.curY = g.m.H - 1
	}
	// 選取 / 移動 / 取消
	if keyJustPressed(ebiten.KeyEnter) || keyJustPressed(ebiten.KeySpace) {
		g.confirm()
	}
	if keyJustPressed(ebiten.KeyEscape) || keyJustPressed(ebiten.KeyBackspace) {
		if g.sel != nil && g.moved { // 已移動、正在選攻擊目標:退回指令環(取消一層,doc13;ring 的 ESC 才真正退回原位)
			g.returnPlayerAttackTargetToRing()
		} else if g.sel == nil && g.st.HasNativeMapViewState && keyJustPressed(ebiten.KeyEscape) {
			g.cycleNativePlayerUnit()
		} else {
			if g.nativeMovePlan != nil {
				g.restorePlayerMovementCursor()
				g.clearNativePlayerMovement()
			}
			g.sel, g.reach = nil, nil
			g.msg = ""
		}
	}
	if g.sel == nil && g.st.HasNativeMapViewState {
		if keyJustPressed(ebiten.KeyZ) || keyJustPressed(ebiten.KeyNumpad5) {
			g.cycleNativePlayerUnit()
		}
		if keyJustPressed(ebiten.KeyHome) {
			if u := g.st.UnitAt(g.curX, g.curY); u != nil {
				if _, err := g.inspectNativePlayerUnit(u, true); err != nil {
					g.loadErr = err.Error()
				}
			}
		}
	}
	// Tab 是重製端快速鍵；原版式正常入口是空游標四格系統面板的 Down→END。
	if keyJustPressed(ebiten.KeyTab) {
		g.endTurn()
	}
	// 相機跟隨游標(置中,夾在地圖內)
	if !g.syncNativeMapView() {
		g.camX = float64(g.curX*g.m.TileW - logicalW/2 + g.m.TileW/2)
		g.camY = float64(g.curY*g.m.TileH - logicalH/2 + g.m.TileH/2)
		clamp(&g.camX, 0, float64(g.m.W*g.m.TileW-logicalW))
		clamp(&g.camY, 0, float64(g.m.H*g.m.TileH-logicalH))
	}
	return nil
}

func (g *Game) syncNativeMapView() bool {
	if g == nil || g.m == nil || g.st == nil || !g.st.HasNativeMapViewState {
		return false
	}
	view := g.st.NativeMapViewState
	g.curX, g.curY = view.CursorX, view.CursorY
	g.camX = float64(view.CameraX * g.m.TileW)
	g.camY = float64(view.CameraY * g.m.TileH)
	return true
}

// nativeCursorStepHUD 在一格游標步之後照 0x11C59 家族的重繪規則更新 HUD anchor：
// 沒重繪（只動可見游標且 [0x51A83]==0）就不評估 0x1AD2A。
func (g *Game) nativeCursorStepHUD(before, after battle.NativeMapViewState) {
	if g == nil || g.st == nil || !g.st.NativeMapCursorStepRedraws(before, after) {
		return
	}
	g.redrawNativeMapHUD()
	// 第十二章的 mode3 會保留前一鏡頭底色；11CAC 不只更新 HUD。
	// 已證實 caller／literal writer 見 terrain review 的 battle_cursor_redraw。
	if g.camp != nil && g.camp.NodeID() == "battle_ch12" &&
		g.nativeMapAssets != nil && g.nativeMapAssets.MapIndex == 11 &&
		!g.hasStoryNativeMapView && g.st.HasNativeMapViewState {
		if err := g.composeNativeMapFrame(); err != nil {
			g.loadErr = "native cursor redraw: " + err.Error()
		}
	}
}

// redrawNativeMapHUD 是一次原版 0x11CAC 重繪裡 0x1ACF3→0x1AD2A 的 HUD anchor 評估：閘 A／閘 B
// 由 AdvanceNativeMapHUDAnchor 判，可見游標取當下視圖。重製端每幀 Draw 的整幀重組不是原版的
// 重繪（走行步進 0x12EAA 家族就不呼叫 0x11CAC），所以 anchor 只在對應原版重繪點的地方經這裡
// 評估；對照表見 56 §#40 重繪入口。
func (g *Game) redrawNativeMapHUD() {
	if g == nil || g.st == nil || !g.st.HasNativeMapHUDState || !g.st.HasNativeMapViewState {
		return
	}
	v := g.st.NativeMapViewState
	g.st.AdvanceNativeMapHUDAnchor(v.VisibleCursorX, v.VisibleCursorY)
}

func (g *Game) moveMapCursor(dx, dy int) {
	if g.st != nil && g.st.HasNativeMapViewState {
		before := g.st.NativeMapViewState
		if _, ok := g.st.MoveNativeMapCursor(dx, dy); ok {
			g.nativeCursorStepHUD(before, g.st.NativeMapViewState)
			g.syncNativeMapView()
		}
		return
	}
	g.curX += dx
	g.curY += dy
}

// focusNativeMapCursorOnUnit 重現 0x12D7B→0x12CEA：讀單位記錄的 x/y，再把游標
// 先 X 後 Y 逐格移過去。逐格走的是四個鍵盤處理器，所以可見游標與鏡頭跟著同一套
// 安全帶規則，三組全域不會脫節。
func (g *Game) focusNativeMapCursorOnUnit(u *battle.Unit) {
	if g == nil || u == nil || g.st == nil || !g.st.HasNativeMapViewState {
		return
	}
	g.redrawNativeMapHUD() // 0x12D01：0x12CEA 開頭的 0x11CAC(0)
	if !g.st.FocusNativeMapCursorSteps(u.X, u.Y, g.nativeCursorStepHUD) {
		return
	}
	g.syncNativeMapView()
}

// aiFocusCursor 是敵方回合裡的 0x12D7B／0x12CEA：游標先 X 後 Y 逐格走到 (x,y)，
// 可見游標與鏡頭照鍵盤處理器的安全帶規則跟著動。第四章 r10 收據（eip-trace
// 0x12CEA）的順序：走路的單位先聚焦自己（0x13BA5／0x14203）再走（0x13488 跟視圖）；
// 攻擊前 0x1548E 再聚焦自己（0x154AD）與目標（0x154DE）；指令／物品路徑聚焦自己後
// 把游標移到目標格（0x153C2／0x1515B）。原版每一步有沒有等 tick 只影響時間，
// 不影響最後的視圖狀態。
//
// 0x11CAC 是一般地圖重繪（docs/knowledge-base/104、105）：原版聚焦結束時離屏地圖緩衝已是
// 最後鏡頭的畫面。重製端平常把像素合成延到 Draw，但敵方指令、道具與攻擊演出在同一次 Update
// 裡、聚焦之後立刻拿 nativeMapWork／nativeMapVGA 當底圖，所以聚焦結束補一次同一合成器的合成
// （#342）。不補時底圖停在聚焦前的鏡頭，HD 複合演出以凍結輸入重建也對不上。
func (g *Game) aiFocusCursor(x, y int) {
	if g == nil || g.st == nil || !g.st.HasNativeMapViewState {
		return
	}
	if battle.NativeFocusTraceHook != nil {
		battle.NativeFocusTraceHook(x, y, g.st.NativeMapViewState)
	}
	g.redrawNativeMapHUD() // 0x12D01：0x12CEA 開頭的 0x11CAC(0)
	if !g.st.FocusNativeMapCursorSteps(x, y, g.nativeCursorStepHUD) {
		return
	}
	g.syncNativeMapView()
	if !g.hasStoryNativeMapView && g.m != nil && nativeMapAssetsAvailable(g.nativeMapAssets) {
		if err := g.composeNativeMapFrame(); err != nil {
			g.loadErr = "敵方聚焦重繪：" + err.Error()
		}
	}
}

// followNativeMapCursorStep 讓視圖跟著走行的單位走一格。判準是單位自己的
// 相對列／行，不是已存的可見游標值；寫入端清單與安全帶規則見
// docs/data/ida/fd2_visible_cursor_writers_ida.txt。
func (g *Game) followNativeMapCursorStep(fromX, fromY, dx, dy int) {
	if g == nil || g.st == nil || !g.st.HasNativeMapViewState {
		return
	}
	if !g.st.AdvanceNativeMapWalkStepView(fromX, fromY, dx, dy) {
		return
	}
	// 走行步進不推 HUD anchor：0x12EAA／0x1300D／0x13185／0x13315 只呼叫 0x1297D 局部重繪與
	// 0x11EB0／0x11EEE 拷貝，不經過 0x11CAC，所以不會進 0x1ACF3。第八章 c2 seq 1667 單位走過
	// 可見游標 (2,6)，原版小窗沒翻邊。
	g.syncNativeMapView()
}

// positionScreenshotCursor drives the same recovered cursor/camera state
// machine as interactive input. Directly assigning curX/curY leaves the
// production indexed frame on stale NativeMapViewState and produces a false
// visual oracle.
func (g *Game) positionScreenshotCursor(x, y int) bool {
	if g == nil || g.st == nil || x < 0 || y < 0 || x >= g.st.W || y >= g.st.H {
		return false
	}
	if !g.st.HasNativeMapViewState {
		g.curX, g.curY = x, y
		return true
	}
	// 與玩家確認移動同一條路（0x12CEA：先 X 後 Y，逐格走鍵盤處理器），
	// 所以截圖與正式路徑產生的視圖狀態一致。
	// 原版逐格重繪會留下 mode3 後續消費的底色。只合成終點會漏掉
	// 中間鏡頭的 literal writer；#52 主證據的 cursor_helper 記錄此契約。
	if !g.st.FocusNativeMapCursorSteps(x, y, g.nativeCursorStepHUD) {
		return false
	}
	if g.st.HasNativeMapHUDState {
		view := g.st.NativeMapViewState
		g.st.AdvanceNativeMapHUDAnchor(view.VisibleCursorX, view.VisibleCursorY)
	}
	g.syncNativeMapView()
	return g.curX == x && g.curY == y
}

// keyRepeat 方向鍵按住持續觸發(playfix #1):首次按下立即動一格,按住 12 tick 後
// 每 5 tick 再動一格(可玩性手感參數,原版掃描碼節奏未逐格量測,見 doc13 §游標)。
func keyRepeat(k ebiten.Key) bool {
	d := keyPressDuration(k)
	if d == 0 {
		return false
	}
	if d == 1 {
		return true
	}
	if d < 12 {
		return false
	}
	return (d-12)%5 == 0
}

func clamp(v *float64, lo, hi float64) {
	if hi < lo {
		hi = lo
	}
	if *v < lo {
		*v = lo
	}
	if *v > hi {
		*v = hi
	}
}

func (g *Game) nativeMapFrameAdmission(legacyViewport, campaignBattleView bool) bool {
	if g == nil || legacyViewport || !campaignBattleView {
		return false
	}
	// 現代主題由正規化 renderer 疊加真彩圖集與人物；原版完整索引幀會把它們
	// 全部蓋掉，因此兩種呈現管線必須互斥。
	if g.modernStoryPortraits != nil {
		return false
	}
	if g.spellOpen || g.itemOpen || g.castSp != nil {
		return false
	}
	return g.sel == nil || g.nativeCommand0Targeting ||
		g.nativeItemTargeting || g.nativeItemRelocating ||
		g.ring || g.nativeCommandOpen || g.nativeMovePlan != nil
}

func (g *Game) Draw(screen *ebiten.Image) {
	g.nativeMapPresented = false
	g.movementPanelDraw = nil
	g.nativeInterfaceHUDVisible = false
	g.modernHDOverlay = nil
	g.modernHDScene = nil
	g.preparationRosterHD = nil
	g.facilityRosterHD = nil
	g.facilityListRosterHD = nil
	g.modernHDPanelPortraits = nil
	g.modernHDBattleVisible = false
	g.syncModernHDBattleOwner()
	g.modernHDWorldVisible = false
	g.modernHDTimedDialogueVisible = false
	if g.modernHDMapGPU != nil && g.bannerT <= 0 {
		g.modernHDMapGPU.BannerName = ""
	}
	defer g.beginModernHDText(screen)()
	// The exact full-DAC saturation covers the complete mode-13h surface,
	// including HUD and dialogue. Defer preserves that hardware ordering across
	// every early-return presentation branch.
	defer func() {
		if g.nativeFullDACWhite {
			screen.Fill(color.White)
		}
		if g.nativeFullDACBlack {
			screen.Fill(color.Black)
		}
		if g.nativeDefeat == nil && g.titlePhase == "" && g.nativePaletteRamp == nil && nativeDACIsBlack(g.nativeMapDAC) {
			screen.Fill(color.Black)
		}
		if g.nativeTurnStaging != nil && !g.nativeTurnStaging.indexed &&
			g.nativeTurnStaging.phase == nativeTurnStagingFlash {
			g.nativeTurnStaging.drawn = true
		}
		if g.helpVisible {
			g.clearModernHDText()
			g.drawPlayerHelp(screen)
		}
	}()
	if g.startupBlocked {
		screen.Fill(color.RGBA{0x12, 0x16, 0x20, 0xff})
		ebitenutil.DebugPrintAt(screen,
			"FD2 remake cannot start\nRequired original assets are missing or invalid.\nImport a legal FD2 asset pack, then restart.\n\n"+g.loadErr,
			24, 32)
		return
	}
	if g.nativeDefeat != nil {
		g.drawNativeDefeat(screen)
		return
	}
	if g.titlePhase != "" {
		g.drawTitle(screen)
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeEnding != nil {
		g.drawNativeEndingPreview(screen)
		return
	}
	if g.nativeCh20SkyKey != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCh20SkyKey(screen) {
			g.failNativeCh20SkyKey(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x24336 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCh23Loop != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCh23Loop(screen) {
			g.failNativeCh23Loop(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native ch23 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.native2189A != nil {
		screen.Fill(color.Black)
		if !g.drawNative2189A(screen) {
			g.failNative2189A(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x2189A presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeUnitPresent != nil {
		screen.Fill(color.Black)
		if !g.drawNativeUnitPresent(screen) {
			g.failNativeUnitPresent(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x22253 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCh28PostPresent != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCh28PostPresent(screen) {
			g.failNativeCh28PostPresent(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x1DB65 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.transitionReveal != nil {
		screen.Fill(color.Black)
		if !g.drawNative24B4D(screen) {
			g.failNative24B4D(errors.New("presentation unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x24B4D presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.m == nil {
		ebitenutil.DebugPrint(screen, "FD2 重製 MVP\n缺 assets/(tileset.png + map.json)\n用 tools/export_engine_assets.py 產生\n"+g.loadErr)
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.indexedTransition != nil {
		screen.Fill(color.Black)
		if !g.drawNativeIndexedTransition(screen) {
			ebitenutil.DebugPrint(screen, "native 0x24618 transition unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeHealPresentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommandHealPresentation(screen) {
			ebitenutil.DebugPrint(screen, "native 0x21EB1 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeModifierPresentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommandModifierPresentation(screen) {
			ebitenutil.DebugPrint(screen, "native 0x1D6C8 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeAICommandModifier != nil {
		screen.Fill(color.Black)
		if !g.drawNativeAICommandModifierPresentation(screen) {
			g.failNativeAICommandModifierPresentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native AI modifier presentation unavailable")
		}
		return
	}
	if g.nativeCmd0Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand0Presentation(screen) {
			g.failNativeCommand0Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command0 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd6Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand6Presentation(screen) {
			g.failNativeCommand6Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command6 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd1Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand1Presentation(screen) {
			g.failNativeCommand1Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command1 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd2Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand2Presentation(screen) {
			g.failNativeCommand2Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command2 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd3Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand3Presentation(screen) {
			g.failNativeCommand3Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command3 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd5Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand5Presentation(screen) {
			g.failNativeCommand5Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command5 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd7Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand7Presentation(screen) {
			g.failNativeCommand7Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command7 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd8Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand8Presentation(screen) {
			g.failNativeCommand8Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command8 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd9Player != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand9PlayerPresentation(screen) {
			g.failNativeCommand9PlayerPresentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command9 player presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd9AIPresentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand9AIPresentation(screen) {
			g.failNativeCommand9AIPresentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command9 AI presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd1012 != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand1012Presentation(screen) {
			g.failNativeCommand1012Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command10-12 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd24Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand24Presentation(screen) {
			g.failNativeCommand24Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native 0x276EC presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd29Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand29Presentation(screen) {
			g.failNativeCommand29Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command29 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd32Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand32Presentation(screen) {
			g.failNativeCommand32Presentation(errors.New("draw unavailable"))
			ebitenutil.DebugPrint(screen, "native command32 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeCmd33Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand33Presentation(screen) {
			g.failNativeCommand33Presentation(errors.New("draw input unavailable"))
		}
		return
	}
	if g.nativeCmd34Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand34Presentation(screen) {
			g.failNativeCommand34Presentation(errors.New("draw input unavailable"))
		}
		return
	}
	if g.nativeCmd35Presentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeCommand35Presentation(screen) {
			g.failNativeCommand35Presentation(errors.New("draw input unavailable"))
		}
		return
	}
	if g.nativeAIItemPresentation != nil {
		screen.Fill(color.Black)
		if !g.drawNativeAIItemPresentation(screen) {
			g.failNativeAIItemPresentation(errors.New("draw input unavailable"))
		}
		return
	}
	if g.nativeTownDeparture != nil {
		screen.Fill(color.Black)
		g.drawNativeTownDeparture(screen)
		return
	}
	if g.nativePaletteRamp != nil {
		screen.Fill(color.Black)
		if !g.drawNativePaletteRamp(screen) {
			ebitenutil.DebugPrint(screen, "native palette ramp unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativePalettePulse != nil {
		screen.Fill(color.Black)
		if !g.drawNativePalettePulse(screen) {
			ebitenutil.DebugPrint(screen, "native 0x35E5A palette pulse unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.spawnIntroTransition != nil {
		screen.Fill(color.Black)
		if !g.drawNativeSpawnIntro(screen) {
			ebitenutil.DebugPrint(screen, "native 0x32999 spawn-intro unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeTurnStaging != nil && g.nativeTurnStaging.indexed {
		screen.Fill(color.Black)
		if !g.drawNativeTurnStaging(screen) {
			ebitenutil.DebugPrint(screen, "native turn staging unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeFieldEvent61 != nil {
		screen.Fill(color.Black)
		if !g.drawNativeFieldEvent61(screen) {
			ebitenutil.DebugPrint(screen, "native event61 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeEndTurnRecovery != nil {
		screen.Fill(color.Black)
		if !g.drawNativeEndTurnRecovery(screen) {
			g.cancelNativeEndTurnRecovery(fmt.Errorf("native END recovery: Draw unavailable"))
			ebitenutil.DebugPrint(screen, g.loadErr)
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	if g.nativeAIIdleRecovery != nil {
		screen.Fill(color.Black)
		if !g.drawNativeAIIdleRecovery(screen) {
			job := g.nativeAIIdleRecovery
			g.restoreNativeAIIdleRecoveryRange(job)
			g.nativeAIIdleRecovery = nil
			g.loadErr = "native AI 0x13fd4 presentation unavailable"
			g.aiBusy = false
			ebitenutil.DebugPrint(screen, "native AI 0x13fd4 presentation unavailable")
		}
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	// 攻擊演出:切全螢幕戰鬥畫面(蓋地圖,對照原版 orig_05 全螢幕戰鬥)
	if g.atk != nil {
		g.drawBattleScene(screen)
		if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
			g.captureShot(screen)
		}
		return
	}
	// 清背景:地圖比畫面窄時右/上下留黑邊(非殘影黃白)。
	// RE 結論(0x11eee 地形迴圈,doc 見 knowledge-base/25):原版戰場視窗固定 13×8 格(312×192px)、
	// 逐格 blit 全無 memset/fillrect,且全 34 張地圖最小 18×20 格恆大於視窗——這個「地圖比視窗窄」情境
	// 原版從未觸發,無「原版清色」可對齊;黑色是 remake 自訂 FOV(640 寬、tile 維持原生 24px)才會露出的
	// 邊,選黑純為視覺乾淨、非還原原版行為。
	screen.Fill(color.RGBA{0, 0, 0, 0xff})
	nativeMapPresented := false
	campaignBattleView := g.camp == nil || (g.camp.Node() != nil && g.camp.Node().Type == "battle")
	modernHDRequested := g.modernHDMapFrameAdmission(g.storyBG, campaignBattleView)
	// story 場景與原版阻塞 battle event 走 320×200 離屏再放大 storyZoom 倍
	// (還原 13×8 格取景)；一般可操作戰場維持 640×400 直繪。
	// 對話框/HUD/淡幕仍畫在 screen 原生解析度。
	target, viewW, viewH := screen, logicalW, logicalH
	legacyViewport := g.storyBG || g.battleEvent != nil
	tw, th := g.m.TileW, g.m.TileH
	if !modernHDRequested {
		if legacyViewport {
			if g.storyView == nil {
				g.storyView = ebiten.NewImage(logicalW/storyZoom, logicalH/storyZoom)
			}
			g.storyView.Fill(color.RGBA{0, 0, 0, 0xff})
			target, viewW, viewH = g.storyView, logicalW/storyZoom, logicalH/storyZoom
		}
		// 只畫可見範圍
		x0 := int(g.camX) / tw
		y0 := int(g.camY) / th
		x1 := (int(g.camX)+viewW)/tw + 1
		y1 := (int(g.camY)+viewH)/th + 1
		for cy := y0; cy <= y1 && cy < g.m.H; cy++ {
			for cx := x0; cx <= x1 && cx < g.m.W; cx++ {
				if cy < 0 || cx < 0 {
					continue
				}
				t := g.tileAt(g.m.Tiles[cy*g.m.W+cx])
				if t == nil {
					continue
				}
				op := &ebiten.DrawImageOptions{}
				op.GeoM.Translate(float64(cx*tw)-g.camX, float64(cy*th)-g.camY)
				target.DrawImage(t, op)
			}
		}
		// 移動範圍高亮(已選單位:藍色半透明格)
		if g.sel != nil {
			hl := ebiten.NewImage(tw, th)
			hl.Fill(color.RGBA{0x40, 0x80, 0xff, 0x66})
			for c := range g.reach {
				op := &ebiten.DrawImageOptions{}
				op.GeoM.Translate(float64(c.X*tw)-g.camX, float64(c.Y*th)-g.camY)
				target.DrawImage(hl, op)
			}
			if g.castSp != nil { // 施法射程高亮(紫)
				ch := ebiten.NewImage(tw, th)
				ch.Fill(color.RGBA{0xa0, 0x50, 0xe0, 0x5c})
				for y := 0; y < g.m.H; y++ {
					for x := 0; x < g.m.W; x++ {
						if g.st.InCastRange(g.sel, *g.castSp, x, y) {
							op := &ebiten.DrawImageOptions{}
							op.GeoM.Translate(float64(x*tw)-g.camX, float64(y*th)-g.camY)
							target.DrawImage(ch, op)
						}
					}
				}
			}
			// 原生物品／command 0 目標 modal 只由完整的 0x11CAC 索引畫面
			// 呈現。缺少 raw target field、LUT 或 range sprite 時，不畫沒有
			// 原版證據的 RGBA 色塊作後備，避免把 renderer 失敗偽裝成成功。
			// 攻擊射程高亮(紅;已移動、選攻擊、尚未選中目標的階段,doc32 武器攻擊距離接線 —
			// 沒有這格高亮,槍兵2格射程會「打得到但畫面看不出範圍」)
			if g.castSp == nil && g.moved && !g.ring && !g.spellOpen {
				ah := ebiten.NewImage(tw, th)
				ah.Fill(color.RGBA{0xe0, 0x30, 0x30, 0x5c})
				for y := 0; y < g.m.H; y++ {
					for x := 0; x < g.m.W; x++ {
						if g.st.InAttackRange(g.sel, x, y) {
							op := &ebiten.DrawImageOptions{}
							op.GeoM.Translate(float64(x*tw)-g.camX, float64(y*th)-g.camY)
							target.DrawImage(ah, op)
						}
					}
				}
			}
		}
		// 單位層(M1:FIGANI 待機動畫 sprite + 陣營腳標 + HP bar;無 sprite 退回色塊)
		if g.st != nil {
			for _, u := range g.st.Units {
				if !u.OnField || !u.Alive() { // 待命(未進場)單位不畫
					continue
				}
				ux := float64(u.X*tw) - g.camX
				uy := float64(u.Y*th) - g.camY
				if ux < -float64(tw) || ux > float64(viewW) || uy < -float64(th) || uy > float64(viewH) {
					continue
				}
				g.drawUnitSprite(target, ux, uy, float64(tw), float64(th), u, g.mapSpriteGroup(u))
			}
		}
		// storyBG 場景靜態角色(doc23 §4:王座廳國王/王后/主角等 cutscene 擺位,同一 sprite 繪法無戰鬥邏輯)
		for i := range g.storyActors {
			u := &g.storyActors[i]
			if !u.OnField || !u.Alive() {
				continue
			}
			ux := float64(u.X*tw) - g.camX
			uy := float64(u.Y*th) - g.camY
			g.drawUnitSprite(target, ux, uy, float64(tw), float64(th), u, u.Fig)
		}
		if legacyViewport { // 離屏世界層放大貼回畫布(48px/格,原版取景)
			op := &ebiten.DrawImageOptions{}
			op.GeoM.Scale(storyZoom, storyZoom)
			screen.DrawImage(g.storyView, op)
			if g.unitLabels { // FD2_UNIT_LABELS:cutscene sprite 左上標 [idx]名(x,y)dDir,協助回報/對映原版 slot
				for i := range g.storyActors {
					u := &g.storyActors[i]
					sx := (float64(u.X*tw) - g.camX + u.OffX) * storyZoom
					sy := (float64(u.Y*th) - g.camY + u.OffY) * storyZoom
					ebitenutil.DebugPrintAt(screen, fmt.Sprintf("[%d]f%d(%d,%d)d%d", i, u.Fig, u.X, u.Y, u.Dir), int(sx), int(sy)-14)
				}
			}
		}
		// 游標(白框):指令環/法術選單開啟時不顯示(原版該狀態下選取指示只在環上的選中圖示,
		// 常駐白框會疊在中央、與環的選中框混淆,見 playfix #5)
		curPx := float64(g.curX*tw) - g.camX
		curPy := float64(g.curY*th) - g.camY
		if !g.ring && !g.spellOpen && !legacyViewport && campaignBattleView {
			drawCursor(screen, curPx, curPy, float64(tw), float64(th))
		}
		// HUD(對照原版 orig_04/08):游標單位資訊=左下面板(非常駐頂列);回合切換=中央大字橫幅。
		if g.st != nil && g.font != nil && !legacyViewport {
			if u := g.st.UnitAt(g.curX, g.curY); u != nil { // 左下單位面板(orig 樣式)
				if !g.drawNativeMapHUD(screen) {
					g.drawUnitHUD(screen, u)
				}
			}
			if g.debug { // F3:詳細除錯(回合/戰況/座標)
				ebitenutil.DebugPrintAt(screen, fmt.Sprintf("T%d own%d ally%d enemy%d cur(%d,%d)",
					g.st.Turn, g.st.AliveCount(battle.Own), g.st.AliveCount(battle.Ally), g.st.AliveCount(battle.Enemy), g.curX, g.curY), 6, 4)
			}
		}
		// A complete original indexed frame supersedes the normalized map/unit/HUD
		// layers for the verified drawable selectors 1..5. Target selection keeps
		// g.sel as its actor, so explicitly admit those modal states. The recovered
		// action overlay and raw command grid are composited after this frame; if
		// their parent remains on the normalized map, short maps leave an unproven
		// black band below the 320x200 native viewport. Record-byte+2 writers can
		// exceed six and target validation still consumes those values even when
		// 0x122dc draws no overlay; those states retain the playable renderer until
		// their complete presentation lifecycle is materialized.
		// 戰場對白不換世界層。原版逐幀收據（docs/knowledge-base/99 §對話）：對白
		// 出現期間地圖仍由 0x11CAC 這條路重繪，層集合與平時相同，畫面四邊維持
		// 4 px 黑邊、地圖不位移；只有對白框那一側因為框畫到邊界上而縮成 2 px。
		// 因此只有 storyBG 場景背景才交給正規化管線，battle event 保留原生整幀。
	}
	if modernHDRequested {
		nativeMapPresented = g.drawModernHDMapFrame(screen)
		if !nativeMapPresented {
			return
		}
	} else if g.nativeMapFrameAdmission(g.storyBG, campaignBattleView) {
		nativeMapPresented = g.drawNativeMapFrame(screen)
	}
	if nativeMapPresented {
		g.drawNativeMovementPanel(screen)
	}
	// 回合橫幅(PLAYER/ENEMY PHASE，transient)必須畫在原生整幀之後：
	// drawNativeMapFrame 是覆蓋全畫面的 320×200 blit，畫在它前面等於沒畫。
	// 這一層是重製端的近似呈現，原版自己的回合字樣仍未解出，不宣稱一致。
	if !legacyViewport && campaignBattleView {
		g.drawPhaseBanner(screen)
	}

	nativeStoryDialogueDrawn := g.drawNativeStoryDialogue(screen)

	// 中文層(原版點陣字型,doc 08):選中單位名 + 對話框(DebugPrint 不支援中文)
	if g.font != nil {
		if g.st != nil && !legacyViewport && !nativeMapPresented { // 選中單位中文名(放游標格上方,避開頂部 DebugPrint)
			if u := g.st.UnitAt(g.curX, g.curY); u != nil {
				nm := u.Name
				if nm == "" {
					nm = u.ClsName
				}
				if nm != "" {
					nx := float64(g.curX*tw) - g.camX
					ny := float64(g.curY*th) - g.camY - 18
					g.font.Draw(screen, nm, nx, ny, 1.0, color.RGBA{0xff, 0xeb, 0x78, 0xff})
				}
			}
		}
		if !nativeStoryDialogueDrawn && len(g.dialog) > 0 && !(g.storyBG && g.walkFirst && len(g.storyWalks) > 0) && g.dlgShown != dlgNone {
			// 對話框:原版素材(FDOTHER#5 LMI1 #21,310×99 素藍細邊框)+ orig 量測佈局。
			// walk_first 節點在進場走位期間不顯示(2-1:原版索爾走到王座前對話框才出現)。
			// 換人說話:框先垂直收合再展開(stepDlgAnim 相位;使用者回饋 #3),相位中不畫文字/頭像。
			dl := g.dialog[len(g.dialog)-1]
			sc := 1.0 // 垂直縮放(1=常態)
			switch g.dlgPhase {
			case 1:
				sc = 1 - float64(g.dlgT)/float64(dlgAnimFrames)
			case 2:
				sc = float64(g.dlgT) / float64(dlgAnimFrames)
			}
			// 依說話者切上/下框 + 左/右頭像(對照原版 orig_02_dialog:我方下框左頭像、對方/NPC 上框右頭像)
			// 相位中(收合舊框)以 dlgShown 為準,避免框在收合前就跳到新說話者的位置。
			upper := g.dlgShown >= 32 // >=32 為對方/敵/NPC(我方角色 id 0-31)
			if g.dlgUpper != nil {    // per-line 覆蓋(campaign.Beat.Upper,doc55 草地幕亞雷斯進場句例外)
				upper = *g.dlgUpper
			}
			// 框位置:模板匹配 orig 下框 (5,112)@320(底部裁 11px 超出畫面,原版如此);上框鏡射 y=-11
			bx, by := 10.0, 198.0 // 下框上移使底邊396在畫面內(原224底邊422出畫面,使用者回饋2026-07-05)
			if upper {
				by = 4 // 上框下移使頂邊4在畫面內(原-22頂邊出畫面)
			}
			top := by
			if g.dlgBox != nil {
				op := &ebiten.DrawImageOptions{}
				op.GeoM.Scale(2, 2*sc)
				op.GeoM.Translate(bx, by+(1-sc)*99) // 以框垂直中心收合
				screen.DrawImage(g.dlgBox, op)
			} else { // 無素材 fallback:純色框
				box := ebiten.NewImage(620, 198)
				box.Fill(color.RGBA{0x2c, 0x44, 0x84, 0xf2})
				op := &ebiten.DrawImageOptions{}
				op.GeoM.Scale(1, sc)
				op.GeoM.Translate(bx, by+(1-sc)*99)
				screen.DrawImage(box, op)
			}
			if g.modernHDText != nil && sc > 0 {
				if g.nativeDialogueChrome == nil {
					if err := g.prepareModernHDStoryDialogueChrome(); err != nil {
						g.loadErr = err.Error()
						return
					}
				}
				y := by + (1-sc)*99
				r := image.Rect(int(math.Round(bx*3)), int(math.Round(y*3)), int(math.Round((bx+620)*3)), int(math.Round((y+198*sc)*3)))
				g.modernHDText.panels = append(g.modernHDText.panels, modernHDDialoguePanel{chrome: g.nativeDialogueChrome, gold: true, physicalRect: r})
			}
			if g.dlgPhase == 0 { // 縮/展相位中不畫頭像與文字
				// 框內部漸層:與頭像底色同一漸層(頂 40,69,138 → 底 56,85,154),消除頭像↔框接縫色差
				// (使用者回饋 2026-07-05)。疊在框素材上、頭像/文字之下。
				if g.dlgGrad == nil {
					const gh = 198
					gi := ebiten.NewImage(1, gh)
					for y := 0; y < gh; y++ {
						f := float64(y) / float64(gh-1)
						gi.Set(0, y, color.RGBA{
							uint8(40 + (56-40)*f), uint8(69 + (85-69)*f), uint8(138 + (154-138)*f), 255})
					}
					g.dlgGrad = gi
				}
				gop := &ebiten.DrawImageOptions{}
				gop.GeoM.Scale(620-16, 182.0/198.0) // 1×198 → 內部 604×182(框邊界內縮 8px)
				gop.GeoM.Translate(bx+8, by+8)
				screen.DrawImage(g.dlgGrad, gop)
				// 頭像:側臉,收進框內(不凸出框頂),臉朝文字(對照 orig_02:我方左朝右、對方上框右朝左)。
				const ps = 2.1 // 80×80 DATO → 168px,收進框高(~176px)內
				hx, tx, ty := 16.0, 216.0, by+24
				hy := by + (198-80*ps)/2 // 頭像垂直置中於框內(框高198,頭像168),不凸出框上下邊
				if upper {
					hx = float64(logicalW) - 16 - 80*ps
					tx = 32
					ty = by + 46
				}
				var portrait *ebiten.Image
				var modernPortrait *modernStoryPortraitFrame
				if g.modernStoryPortraits != nil {
					modern, ok := g.modernStoryPortraits.portraits[dl.Speaker]
					if !ok || modern == nil || modern.image == nil {
						return // 整句失敗即關閉；不混用原版頭像
					}
					portrait = ebiten.NewImageFromImage(modern.image)
					modernPortrait = modern
				} else if fr := g.portraits[dl.Speaker]; len(fr) > 0 {
					mi := 0
					if g.mouthOpen && len(fr) > 3 {
						mi = 3
					}
					portrait = fr[mi]
				}
				if portrait != nil {
					// 原生 DATO 面朝右;要臉朝文字:下框(頭像在左)朝右=鏡像、上框(頭像在右)朝左=不鏡像。
					po := &ebiten.DrawImageOptions{}
					if upper { // 上框:頭像在右,臉朝左文字 → 原生朝右不鏡像
						po.GeoM.Scale(ps, ps)
						po.GeoM.Translate(hx, hy)
					} else { // 下框:頭像在左,臉朝右文字 → 鏡像
						po.GeoM.Scale(-ps, ps)
						po.GeoM.Translate(hx+80*ps, hy)
					}
					screen.DrawImage(portrait, po)
					if modernPortrait != nil && modernPortrait.hdImage != nil {
						g.modernHDOverlay = &modernHDOverlay{
							portrait: modernPortrait,
							rect:     image.Rect(int(hx), int(hy), int(hx+80*ps), int(hy+80*ps)),
							mirrorX:  !upper,
						}
					}
				} else {
					tx = 32
				}
				// 自動換行(dlgWrap 與 Enter 分頁共用)。Enter 翻頁時保留舊頁與新頁，
				// 以平滑往上捲動取代瞬間切換(原版文字捲動效果;速度為 remake 可編輯參數)。
				lines := dlgWrap(dl)
				drawPage := func(page int, offset float64) {
					start := page * 3
					for i := 0; i < 3 && start+i < len(lines); i++ {
						y := ty + float64(i)*38 + offset
						if y < by+8 || y > by+184 { // clip 於框內，避免捲出框外
							continue
						}
						g.font.Draw(screen, lines[start+i], tx, y, 1.7, color.RGBA{0xf0, 0xf4, 0xff, 0xff})
					}
				}
				if g.dlgScrollT > 0 {
					progress := 1 - float64(g.dlgScrollT)/float64(dlgScrollFrames)
					drawPage(g.dlgScrollFrom, -progress*114)
					drawPage(g.dlgPage, (1-progress)*114)
				} else {
					drawPage(g.dlgPage, 0)
				}
			}
			_ = top
		}
		if g.shouldDrawTransientBattleMessage() { // 攻擊等短訊(無對話框時)
			g.font.Draw(screen, g.msg, 8, float64(logicalH)-30, 1.2, color.RGBA{0xff, 0xf0, 0xb4, 0xff})
		}
		if g.result != "" { // 勝負(中央大字)
			t, ok := g.localeMessage("battle.result.win")
			if !ok {
				return
			}
			c := color.RGBA{0xff, 0xdc, 0x50, 0xff}
			if g.result == "lose" {
				t, ok = g.localeMessage("battle.result.lose")
				if !ok {
					return
				}
				c = color.RGBA{0xff, 0x70, 0x70, 0xff}
			}
			g.font.Draw(screen, t, float64(logicalW)/2-78, float64(logicalH)/2-30, 3.0, c)
			if g.camp != nil {
				continueText, ok := g.localeMessage("battle.result.continue")
				if !ok {
					return
				}
				g.font.Draw(screen, continueText, float64(logicalW)/2-70, float64(logicalH)/2+36, 1.0,
					color.RGBA{0xe0, 0xe0, 0xe0, 0xff})
			}
		}
	}
	g.drawCampaignUI(screen)

	// Command UI is an indexed-sprite layer; it must not depend on an optional
	// Chinese font being available in the runtime environment.
	if g.transientUI && g.drawNativeClassUIJob(screen) {
		return
	}
	if !g.drawNativeSystemEndTurn(screen) {
		if g.nativeActionOverlayInMapFrame(nativeMapPresented) {
			// The admitted indexed frame already owns icons then cursor unit.
			// A second drawRing changes their placement and covers that unit.
			g.markActionOverlayDrawn()
		} else {
			g.drawRing(screen)
		}
		g.drawNativeCommandGrid(screen)
		g.drawSpellMenu(screen)
		g.drawItemMenu(screen)
	}

	// 原版戰場資訊是 320×200 indexed 全畫面，最後覆蓋戰場與選單層。
	g.drawNativeSystemInfoUI(screen)
	g.drawNativePlayerStatus(screen)

	// 場景淡出/淡入轉場(doc46 §5.2):全螢幕黑色疊層,alpha 隨 fade.t 漸變。
	if g.fade != nil {
		frac := float64(g.fade.t) / float64(g.fade.total)
		alpha := frac
		if !g.fade.out {
			alpha = 1 - frac
		}
		ov := ebiten.NewImage(logicalW, logicalH)
		ov.Fill(color.RGBA{0, 0, 0, uint8(alpha * 0xff)})
		screen.DrawImage(ov, &ebiten.DrawImageOptions{})
	}

	// 截圖鉤子:指定幀把畫面存 PNG(無人值守驗證用)
	if g.shotPath != "" && !g.shotTaken && g.frame >= g.shotFrame {
		g.captureShot(screen)
	}
}

// shouldDrawTransientBattleMessage 不讓診斷／結果文字覆蓋已還原的原生目標選擇器。
// 未修改原版的 command 0 玩家軌跡在 LUT 相位循環中只呈現索引地圖、游標與 HUD；
// modal 關閉後仍保留 g.msg，供拒絕或結果 owner 使用。其餘既有戰鬥短訊在各自
// caller-specific UI 閉合前維持原本呈現。
func (g *Game) shouldDrawTransientBattleMessage() bool {
	return g != nil && g.msg != "" && len(g.dialog) == 0 &&
		!g.nativeCommand0Targeting
}

func (g *Game) captureShot(screen *ebiten.Image) {
	g.shotTaken = true
	if g.loadErr != "" {
		// 截圖是證據產物，不得把失敗即關閉（fail-closed）的錯誤狀態
		// 偽裝成可比較的執行期畫面。shotTaken 仍讓無人值守程序結束，
		// 呼叫端可用輸出檔不存在判定驗證失敗。
		log.Printf("shot rejected: %s", g.loadErr)
		return
	}
	if tracePath := os.Getenv("FD2_SHOT_STATE"); tracePath != "" {
		if err := g.writeShotStateTrace(tracePath); err != nil {
			g.loadErr = "截圖狀態追蹤：" + err.Error()
			log.Printf("shot trace rejected: %s", g.loadErr)
			return
		}
	}
	saveShot(g.modernHDMapLogicalImage(screen), g.shotPath)
}

// drawRing shows the native FDOTHER #2 action overlay in the faithful theme.
// A fully admitted modern theme deliberately bypasses that original overlay so
// its catalog-verified action icons remain visible in local complete packages.
func (g *Game) drawRing(screen *ebiten.Image) {
	if !g.ring || g.m == nil || (g.sel == nil && !g.nativeSystemCursorOverlay) {
		return
	}
	if g.modernHDWorldVisible && g.usesModernBattleActionIcons() {
		if err := g.drawModernHDMapRing(); err != nil {
			g.loadErr = err.Error()
		}
		return
	}
	if g.nativeMapPresented && g.usesModernBattleActionIcons() {
		if err := g.drawModernNativeMapRing(screen); err != nil {
			g.loadErr = err.Error()
		}
		return
	}
	tw, th := g.m.TileW, g.m.TileH
	ux, uy, _ := g.actionOverlayAnchor(g.sel)
	if !g.usesModernBattleActionIcons() && g.drawNativeActionOverlay(screen, ux, uy) {
		g.markActionOverlayDrawn()
		return
	}
	if g.sel == nil {
		// 游標命令格只能使用使用者提供的原始 indexed cell；缺資產時
		// 不以現代圖示或虛構選取單位取代。
		return
	}
	// 行動中單位標記 + 補畫其 sprite 在最上層:部署較密的隊形下,鄰格友軍的 sprite
	// 可能探進環的中央空隙,讓人誤以為環中央是別的角色(playfix #5)。用橘色底標記
	// 「這是誰在動」+ 把 g.sel 自己的 sprite 疊到最上層,消除歧義。
	mark := ebiten.NewImage(tw, th)
	mark.Fill(color.RGBA{0xff, 0xa8, 0x20, 0x50})
	mop := &ebiten.DrawImageOptions{}
	mop.GeoM.Translate(ux, uy)
	screen.DrawImage(mark, mop)
	g.drawUnitSprite(screen, ux, uy, float64(tw), float64(th), g.sel, g.mapSpriteGroup(g.sel))
	const iw, ih = 56.0, 52.0 // 28×26 ×2
	pos := [4][2]float64{     // 0上 1左 2右 3下
		{ux + float64(tw)/2 - iw/2, uy - ih - 6},
		{ux - iw - 6, uy + float64(th)/2 - ih/2},
		{ux + float64(tw) + 6, uy + float64(th)/2 - ih/2},
		{ux + float64(tw)/2 - iw/2, uy + float64(th) + 6},
	}
	border := func(x, y float64, c color.RGBA) {
		for _, r := range [][4]float64{{x - 3, y - 3, iw + 6, 3}, {x - 3, y + ih, iw + 6, 3},
			{x - 3, y, 3, ih}, {x + iw, y, 3, ih}} {
			b := ebiten.NewImage(int(r[2]), int(r[3]))
			b.Fill(c)
			op := &ebiten.DrawImageOptions{}
			op.GeoM.Translate(r[0], r[1])
			screen.DrawImage(b, op)
		}
	}
	for i, ic := range g.ringIcons {
		if ic == nil {
			continue
		}
		x, y := pos[i][0], pos[i][1]
		if g.usesModernBattleActionIcons() {
			state := g.nativeActionOverlayState()
			index, err := state.CellIndex(i)
			enabled := fdother.ActionOverlayAcceptsDirection(state.Availability, i)
			if err == nil && i == g.ringSel && enabled && !g.actionOverlayBlocksInput() {
				index, err = state.SelectedCellIndex(i, g.actionOverlayBlink.Phase)
			}
			if err == nil {
				err = g.drawModernActionIcon(screen, ic, image.Rect(int(x), int(y), int(x+iw), int(y+ih)), index, enabled)
			}
			if err != nil {
				g.loadErr = err.Error()
			}
			continue
		}
		if i == g.ringSel { // 選中:橘黃框(orig 選中樣式)
			border(x, y, color.RGBA{0xff, 0xa8, 0x20, 0xff})
		}
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Scale(2, 2)
		op.GeoM.Translate(x, y)
		screen.DrawImage(ic, op)
	}
	g.markActionOverlayDrawn()
}

func (g *Game) usesModernBattleActionIcons() bool {
	if g == nil {
		return false
	}
	style := g.interfaceAssetTheme()
	return style != nil && len(style.battleActionIcons) == 4
}

// actionOverlayAnchor converts the native visible map cursor (or the selected
// unit in the legacy normalized renderer) into the screen coordinate system
// used by the overlay. The raw 0x1741c address contract, exported as
// fdother.ActionOverlayOrigin, is cursor-based; native frames must therefore
// not anchor the overlay to a unit that happens to be nearby.
func (g *Game) actionOverlayAnchor(u *battle.Unit) (x, y, scale float64) {
	if g == nil || g.m == nil {
		return 0, 0, 1
	}
	scale = 1
	if g.nativeMapAssets != nil && g.st != nil && g.st.HasNativeMapViewState &&
		(g.nativeMapFrameAdmission(false, g.camp == nil || (g.camp.Node() != nil && g.camp.Node().Type == "battle")) ||
			g.modernHDMapFrameAdmission(false, g.camp == nil || (g.camp.Node() != nil && g.camp.Node().Type == "battle"))) {
		scale = 2
		cursor := g.st.NativeMapViewState
		return (float64(cursor.CursorX*g.m.TileW) - g.camX) * scale,
			(float64(cursor.CursorY*g.m.TileH) - g.camY) * scale, scale
	}
	anchorX, anchorY := g.curX, g.curY
	if u != nil && !g.nativeSystemCursorOverlay {
		anchorX, anchorY = u.X, u.Y
	}
	return (float64(anchorX*g.m.TileW) - g.camX) * scale,
		(float64(anchorY*g.m.TileH) - g.camY) * scale, scale
}

func (g *Game) actionOverlayAvailability() [4]int {
	availability := [4]int{}
	if g.sel == nil || g.st == nil {
		return [4]int{1, 1, 1, 1}
	}
	attack := false
	// 0x1b83d first requires an equipped inventory entry whose ID is < 0x80.
	// The following target geometry is still the current remake range model;
	// the original item-record +0xb/+0xc calculation is not yet an adapter.
	if hasNativeEquippedWeapon(g.sel) {
		for _, unit := range g.st.Units {
			if unit.OnField && unit.HP > 0 && unit.Camp != battle.Own && g.st.InAttackRange(g.sel, unit.X, unit.Y) {
				attack = true
				break
			}
		}
	}
	if !attack {
		availability[0] = 1
	}
	if hasNativeCommand(g.sel) {
		// A raw command inventory follows the original unit+0x27 gate.  The
		// normalized Spells list is retained only for old editable scenarios;
		// it has its own legacy Sealed gate and is not evidence about FD2 ABI.
		if nativeCommandActionBlocked(g.sel) {
			availability[1] = 1
		}
	} else if g.sel.Sealed || len(g.sel.Spells) == 0 {
		availability[1] = 1
	}
	// 0x18a5f..0x18a72：真的走過路（0x4e1a6 步數非 0／0xff，經 0x13488）之後才進
	// 0x18d8c 的那一條，會先把表的 +4 設 1，只放過 raw +7 為 0x12／0x13／0x22 的
	// 單位；原地開環走 0x18b33 沒有這一條。第四章 r9 收據 seq 459：有指令的單位
	// 走完五格，指令格是紅的。
	if g.moved && (g.sel.X != g.selOrigX || g.sel.Y != g.selOrigY) &&
		!nativeCommandAllowedAfterMove(g.sel.BattleFig) {
		availability[1] = 1
	}
	if len(g.sel.NativeInventoryFlags) == 8 {
		if count, err := battle.NativeInventoryAvailableCount(g.sel.NativeInventoryFlags); err != nil || count == 0 {
			availability[2] = 1
		}
	} else if len(g.sel.Inventory) == 0 {
		// Legacy editable JSON has no raw eight-cell flags; this is explicitly
		// a compatibility approximation, not native item availability.
		availability[2] = 1
	}
	return availability
}

// nativeItemMenuSlot preserves the eight-cell selector boundary used by
// 0x1b932.  InventorySlots/NativeInventoryFlags are required for the raw
// layout; legacy units fall back to their compact editable inventory solely
// to keep the selector visible.  It never assigns an effect meaning to the
// selected row.
func (g *Game) nativeItemMenuSlot(u *battle.Unit, slot int) (occupied bool, itemID int) {
	if u == nil || slot < 0 || slot >= 8 {
		return false, 0
	}
	if len(u.InventorySlots) == 8 && len(u.NativeInventoryFlags) == 8 {
		if u.NativeInventoryFlags[slot]&0x80 != 0 {
			return false, u.InventorySlots[slot]
		}
		return true, u.InventorySlots[slot]
	}
	if slot >= len(u.Inventory) {
		return false, 0
	}
	return true, u.Inventory[slot]
}

// hasNativeEquippedWeapon is the recovered 0x1b83d inventory precondition.
// Inventory/Equipped are the remake's compact projection of the native eight
// slots; a missing equipped entry is deliberately not treated as a weapon.
func hasNativeEquippedWeapon(unit *battle.Unit) bool {
	if unit == nil {
		return false
	}
	if len(unit.NativeInventoryFlags) == 8 && len(unit.InventorySlots) == 8 {
		slot, err := battle.NativeEquippedInventorySlot(unit.NativeInventoryFlags, unit.InventorySlots, 0)
		return err == nil && slot >= 0
	}
	for i, itemID := range unit.Inventory {
		if itemID >= 0 && itemID < 0x80 && i < len(unit.Equipped) && unit.Equipped[i] {
			return true
		}
	}
	return false
}

// nativeCommandAllowedAfterMove 是 0x18a5f..0x18a70 的三個 raw +7 常數；其餘
// 單位移動之後指令格一律不可選。
func nativeCommandAllowedAfterMove(battleFig int) bool {
	switch battleFig {
	case 0x12, 0x13, 0x22:
		return true
	default:
		return false
	}
}

// hasNativeCommand uses only the exact 0x1c269 bit inventory.  It must not
// infer native command availability from the normalized editable Spells list.
func hasNativeCommand(unit *battle.Unit) bool {
	if unit == nil {
		return false
	}
	for _, bits := range unit.NativeCommandMask {
		if bits != 0 {
			return true
		}
	}
	return false
}

// nativeCommandActionBlocked is the raw action-menu gate recovered from
// 0x18d8c: after 0x1c269 finds a command, unit+0x27 nonzero disables the
// command direction. Command 22 is a verified writer of this duration byte,
// but its gameplay name and exhaustive producer set remain intentionally
// unknown; NativeTransient[5] is the fail-closed storage of that byte.
func nativeCommandActionBlocked(unit *battle.Unit) bool {
	return unit == nil || unit.NativeTransient[5] != 0
}

// nativeActionSelectable mirrors the final 0x177fc availability check after
// a direction is chosen: only a zero disabled-word may dispatch an action.
func nativeActionSelectable(availability [4]int, direction int) bool {
	return direction >= 0 && direction < len(availability) && availability[direction] == 0
}

func nativeActionOffsetXY(offset int) (int, int) {
	const stride = 0x1c8
	y, x := offset/stride, offset%stride
	if x > stride/2 {
		x -= stride
		y++
	}
	return x, y
}

func (g *Game) drawNativeActionOverlay(screen *ebiten.Image, cursorX, cursorY float64) bool {
	state := g.nativeActionOverlayState()
	frame, closing := g.actionOverlayRenderState()
	offsets, err := fdother.ActionOverlayFrameOffsets(frame, closing)
	if err != nil {
		return false
	}
	steady := !g.actionOverlayBlocksInput()
	if steady {
		// 0x179D5 的停留位置與 0x1741C 最後一張展開幀不同。
		offsets = [4]int{-0x23a0, 0x378, 0x3a8, 0x2ac0}
	}
	for direction, offset := range offsets {
		index, err := state.CellIndex(direction)
		// 0x17A7D..0x17A8B：穩態重繪只對「等於 [0x53c57] 的方向」加上閃爍
		// 相位。原版的選擇永遠停在可用方向（sub_173E7 起始 + sub_177FC
		// 閘門），所以不可用的方向不套用，避免越界取到下一組圖示。
		if steady && direction == g.ringSel &&
			fdother.ActionOverlayAcceptsDirection(state.Availability, direction) {
			index, err = state.SelectedCellIndex(direction, g.actionOverlayBlink.Phase)
		}
		if err != nil || index >= len(g.nativeActionCells) || g.nativeActionCells[index] == nil {
			return false
		}
		dx, dy := nativeActionOffsetXY(offset)
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Scale(2, 2)
		op.GeoM.Translate(cursorX+float64(dx*2), cursorY+float64(dy*2))
		screen.DrawImage(g.nativeActionCells[index], op)
	}
	return true
}

// nativeActionOverlayState keeps each original 0x1741c caller's two raw
// tables separate. The shared empty-cursor system owner is not a battle-unit
// wrapper: it uses 0x16f55's [7,5,6,4]/[0,0,0,0] tables and therefore must not
// borrow the normalized selected-unit availability approximation.
func (g *Game) nativeActionOverlayState() fdother.ActionOverlayState {
	if g != nil && g.nativeSystemOptionsOpen {
		state, err := g.currentNativeSystemOptions().ActionOverlayState()
		if err == nil {
			return state
		}
		return fdother.ActionOverlayState{Availability: [4]int{-1, -1, -1, -1}}
	}
	if g != nil && g.nativeSystemNestedOpen {
		if state, ok := g.nativeNestedSystemOverlayState(); ok {
			return state
		}
		return fdother.ActionOverlayState{Availability: [4]int{-1, -1, -1, -1}}
	}
	if g != nil && g.nativeSystemCursorOverlay {
		return fdother.NativeContinueActionOverlayState()
	}
	return fdother.BattleActionOverlayState(g.actionOverlayAvailability())
}

// drawSpellMenu 法術選單(名稱 + MP;↑↓選、Enter 施放、ESC 回環)。
func (g *Game) drawSpellMenu(screen *ebiten.Image) {
	if !g.spellOpen || g.sel == nil || g.font == nil {
		return
	}
	h := 44 + float64(len(g.sel.Spells))*30
	box := ebiten.NewImage(230, int(h))
	box.Fill(color.RGBA{0x10, 0x1c, 0x40, 0xee})
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Translate(20, 60)
	screen.DrawImage(box, op)
	if title, ok := g.localeMessage("battle.spell.menu_title", g.sel.MP); ok {
		g.font.Draw(screen, title, 34, 68, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
	}
	for i, id := range g.sel.Spells {
		var sp *battle.Spell
		for k := range g.spells {
			if g.spells[k].ID == id {
				sp = &g.spells[k]
				break
			}
		}
		if sp == nil {
			continue
		}
		c := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
		pre := "　"
		if i == g.spellSel {
			c = color.RGBA{0xff, 0xff, 0xff, 0xff}
			pre = "▶"
		}
		if g.sel.MP < sp.MP {
			c = color.RGBA{0x80, 0x80, 0x90, 0xff} // MP 不足變暗
		}
		g.font.Draw(screen, fmt.Sprintf("%s%s  MP%d", pre, sp.Name, sp.MP), 32, 96+float64(i)*30, 1.0, c)
	}
}

// drawItemMenu prefers the proven indexed native panel. The text shell below
// is only a legacy/missing-original-assets fallback; using an item remains
// blocked when its 0x20c6f effect/target transaction is unavailable.
func (g *Game) drawItemMenu(screen *ebiten.Image) {
	if !g.itemOpen || g.sel == nil {
		return
	}
	if g.drawNativeItemPanel(screen) {
		return
	}
	if g.font == nil {
		return
	}
	title, titleOK := g.localeMessage("battle.item.title", g.sel.Name)
	emptyLabel, emptyOK := g.localeMessage("battle.item.empty_label")
	if !titleOK || !emptyOK {
		return
	}
	box := ebiten.NewImage(250, 270)
	box.Fill(color.RGBA{0x10, 0x1c, 0x40, 0xee})
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Translate(18, 42)
	screen.DrawImage(box, op)
	g.font.Draw(screen, title, 32, 52, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
	for slot := 0; slot < 8; slot++ {
		occupied, itemID := g.nativeItemMenuSlot(g.sel, slot)
		c := color.RGBA{0x80, 0x88, 0x98, 0xff}
		label := emptyLabel
		if occupied {
			c = color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			label = fmt.Sprintf("%02Xh", itemID)
		}
		pre := "　"
		if slot == g.itemSel {
			pre = "▶"
			c = color.RGBA{0xff, 0xff, 0xff, 0xff}
		}
		g.font.Draw(screen, fmt.Sprintf("%s[%d] %s", pre, slot+1, label), 32, 82+float64(slot)*25, 1.0, c)
	}
}

// drawNativeCommandGrid renders the recovered 0x1ceed four-row layout only
// when its player-provided labels and VGA palette are both available.
func (g *Game) drawNativeCommandGrid(screen *ebiten.Image) {
	if !g.nativeCommandOpen || g.sel == nil || g.font == nil || len(g.nativeUIPalette) < 0xce {
		return
	}
	for _, cell := range battle.NativeCommandGrid(g.sel.NativeCommandIDs(), g.nativeCommandSel) {
		label, scale, err := g.localizedNativeCommandLabel(cell.CommandID)
		if err != nil {
			g.loadErr = "native command locale: " + err.Error()
			return
		}
		index := 0xcd
		if cell.Selected {
			index = 0xc9
		}
		r, green, b, a := g.nativeUIPalette[index].RGBA()
		c := color.RGBA{R: uint8(r >> 8), G: uint8(green >> 8), B: uint8(b >> 8), A: uint8(a >> 8)}
		g.font.Draw(screen, label, float64(cell.X*2), float64(cell.Y*2), scale, c)
	}
}

// drawCampaignUI campaign 節點 UI:choice 選單 / ending 結語 / game over。
func (g *Game) drawCampaignUI(screen *ebiten.Image) {
	if g.camp == nil || g.font == nil {
		return
	}
	n := g.camp.Node()
	fillBox := func(x, y, w, h float64) {
		box := ebiten.NewImage(int(w), int(h))
		box.Fill(color.RGBA{0x10, 0x1c, 0x40, 0xe8})
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Translate(x, y)
		screen.DrawImage(box, op)
	}
	switch {
	case n == nil: // 流程結束(無敗北路線的 game over)
		fillBox(0, float64(logicalH)/2-40, float64(logicalW), 80)
		g.font.Draw(screen, "GAME OVER", float64(logicalW)/2-90, float64(logicalH)/2-20, 2.0,
			color.RGBA{0xff, 0x70, 0x70, 0xff})
	case n.Type == "choice" || n.Type == "town":
		if n.Type == "town" && g.drawNativeTown(screen) {
			return
		}
		vis := g.camp.Visible()
		h := 60 + float64(len(vis))*28
		fillBox(160, 120, 320, h)
		title := n.Prompt
		if n.Type == "town" && n.Town != "" {
			var ok bool
			title, ok = g.localeMessage("postbattle.preparation.title", n.Town)
			if !ok {
				return
			}
		}
		g.font.Draw(screen, title, 176, 130, 1.1, color.RGBA{0xff, 0xe0, 0x90, 0xff})
		for i, o := range vis {
			c := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			pre := "　"
			if i == g.campSel {
				c = color.RGBA{0xff, 0xff, 0xff, 0xff}
				pre = "▶"
			}
			g.font.Draw(screen, pre+o.Label, 190, 162+float64(i)*28, 1.0, c)
		}
	case n.Type == "shop":
		if g.drawNativeShop(screen) {
			return
		}
		if g.shopEquipPrompt {
			fillBox(150, 150, 340, 120)
			u := g.partyRoster[g.shopEquipUnit]
			title, _ := g.localeMessage("shop.purchase.equip_prompt.title", u.Name)
			controls, _ := g.localeMessage("shop.purchase.equip_prompt.controls")
			g.font.Draw(screen, title, 170, 170, 1.1, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			g.font.Draw(screen, controls, 170, 210, 1.0, color.RGBA{0xff, 0xff, 0xff, 0xff})
			break
		}
		if g.shopMode == "sell" {
			ids := g.shopSellIDs()
			if g.shopSellPicking && g.shopSellUnitSel < len(ids) {
				u := g.partyRoster[ids[g.shopSellUnitSel]]
				h := 76 + float64(len(u.Inventory))*28
				fillBox(140, 60, 360, h)
				title, _ := g.localeMessage("shop.sell.item_title", u.Name)
				g.font.Draw(screen, title, 156, 70, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
				for i, id := range u.Inventory {
					pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
					if i == g.shopSellSlotSel {
						pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
					}
					price := g.shopItemPrices[id]
					flag := ""
					if i < len(u.Equipped) && u.Equipped[i] {
						flag, _ = g.localeMessage("shop.item.equipped_label")
					}
					g.font.Draw(screen, fmt.Sprintf("%s%02Xh%s  +%d G", pre, id, flag, price*3/4), 156, 100+float64(i)*28, 1.0, c)
				}
				break
			}
			h := 76 + float64(len(ids))*30
			fillBox(140, 60, 360, h)
			title, _ := g.localeMessage("shop.sell.roster_title")
			g.font.Draw(screen, title, 156, 70, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			for i, id := range ids {
				u := g.partyRoster[id]
				pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
				if i == g.shopSellUnitSel {
					pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
				}
				row, _ := g.localeMessage("shop.sell.inventory_count", u.Name, len(u.Inventory))
				g.font.Draw(screen, pre+row, 156, 100+float64(i)*30, 1.0, c)
			}
			break
		}
		if g.shopPicking {
			h := 76 + float64(len(g.shopRecipients))*30
			fillBox(140, 60, 360, h)
			title, _ := g.localeMessage("shop.purchase.recipient_title", g.shopPending.Name)
			g.font.Draw(screen, title, 156, 70, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			for i, id := range g.shopRecipients {
				u := g.partyRoster[id]
				pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
				if i == g.shopRecipientSel {
					pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
				}
				row, _ := g.localeMessage("shop.purchase.recipient_inventory", u.Name, len(u.Inventory))
				g.font.Draw(screen, pre+row, 156, 100+float64(i)*30, 1.0, c)
			}
			break
		}
		goods := g.camp.ShopGoods()
		h := 76 + float64(len(goods))*30
		fillBox(140, 60, 360, h)
		panelTitle, _ := g.localeMessage("shop.panel.title_controls", g.gold)
		g.font.Draw(screen, panelTitle, 156, 70, 1.0,
			color.RGBA{0xff, 0xe0, 0x90, 0xff})
		for i, gd := range goods {
			c := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			pre := "　"
			if i == g.shopSel {
				c = color.RGBA{0xff, 0xff, 0xff, 0xff}
				pre = "▶"
			}
			if g.gold < gd.Price {
				c = color.RGBA{0x80, 0x80, 0x90, 0xff}
			}
			g.font.Draw(screen, fmt.Sprintf("%s%s  %d G", pre, gd.Name, gd.Price), 156, 100+float64(i)*30, 1.0, c)
		}
	case n.Type == "hotel":
		if g.drawNativeHotel(screen) {
			return
		}
		fillBox(140, 105, 360, 210)
		title := n.Text
		if title == "" {
			var ok bool
			title, ok = g.localeMessage("hotel.title.fallback")
			if !ok {
				return
			}
		}
		g.font.Draw(screen, title, 166, 122, 1.1, color.RGBA{0xff, 0xe0, 0x90, 0xff})
		for i := 0; i < 4; i++ {
			pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			if i == g.hotelSel {
				pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
			}
			label := fmt.Sprintf("raw selector %d", i)
			if g.hotelHasRoute && int(g.hotelRoute.Selector) == i {
				label = fmt.Sprintf("raw selector %d → %05X", i, g.hotelRoute.Primary)
			}
			g.font.Draw(screen, pre+label, 176, 154+float64(i)*28, 1.0, c)
		}
		controls, ok := g.localeMessage("hotel.controls")
		if !ok {
			return
		}
		g.font.Draw(screen, controls, 176, 286, 0.85, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
	case n.Type == "preparation":
		if g.drawNativePreparation(screen) {
			return
		}
		h := 118 + float64((len(g.prepIDs)+1)/2)*24
		if h < 170 {
			h = 170
		}
		fillBox(64, 42, 512, h)
		prepTitle, ok := g.localeMessage("preparation.title")
		if !ok {
			return
		}
		g.font.Draw(screen, prepTitle, 84, 56, 1.2, color.RGBA{0xff, 0xe0, 0x90, 0xff})
		if !g.prepSelecting && !g.prepConfirm {
			prompt := n.Prompt
			if prompt == "" {
				prompt, ok = g.localeMessage("preparation.save_prompt")
				if !ok {
					return
				}
			}
			g.font.Draw(screen, prompt, 184, 120, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			yesColor := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			noColor := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			if g.prepConfirmSel == 0 {
				yesColor = color.RGBA{0xff, 0xff, 0xff, 0xff}
			} else {
				noColor = color.RGBA{0xff, 0xff, 0xff, 0xff}
			}
			yes, yesOK := g.localeMessage("common.yes")
			no, noOK := g.localeMessage("common.no")
			if !yesOK || !noOK {
				return
			}
			g.font.Draw(screen, yes, 240, 158, 0.95, yesColor)
			g.font.Draw(screen, no, 370, 158, 0.95, noColor)
		} else {
			deployControls, ok := g.localeMessage("preparation.deploy.controls", g.preparationSelected(), g.prepLimit)
			if !ok {
				return
			}
			g.font.Draw(screen, deployControls, 84, 82, 1.0, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
			for i, id := range g.prepIDs {
				x := 88.0
				if i%2 == 1 {
					x = 320
				}
				y := 108 + float64(i/2)*24
				prefix := "　"
				c := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
				if i == g.prepSel {
					prefix, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
				}
				mark := "□"
				if g.partyDeploy[id] {
					mark = "■"
				}
				name, ok := g.localeMessage("preparation.unknown_character", id)
				if !ok {
					return
				}
				if u, ok := g.partyRoster[id]; ok && u.Name != "" {
					name = u.Name
				}
				g.font.Draw(screen, fmt.Sprintf("%s%s %s", prefix, mark, name), x, y, 0.95, c)
			}
		}
		if g.prepConfirm {
			fillBox(154, 174, 332, 92)
			confirm, ok := g.localeMessage("preparation.enter_confirm")
			if !ok {
				return
			}
			g.font.Draw(screen, confirm, 184, 190, 1.0, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			yesColor := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			noColor := color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
			if g.prepConfirmSel == 0 {
				yesColor = color.RGBA{0xff, 0xff, 0xff, 0xff}
			} else {
				noColor = color.RGBA{0xff, 0xff, 0xff, 0xff}
			}
			yes, yesOK := g.localeMessage("common.yes")
			no, noOK := g.localeMessage("common.no")
			if !yesOK || !noOK {
				return
			}
			g.font.Draw(screen, yes, 240, 222, 0.95, yesColor)
			g.font.Draw(screen, no, 370, 222, 0.95, noColor)
		}
		saveHint, ok := g.localeMessage("preparation.save_hint")
		if !ok {
			return
		}
		g.font.Draw(screen, saveHint, 84, 88+h-24, 0.9, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
	case n.Type == "church":
		if g.drawNativeChurchUIJob(screen) {
			return
		}
		if g.drawNativeClassUIJob(screen) {
			return
		}
		if g.drawNativeChurchStatus(screen) {
			return
		}
		if g.drawNativeChurchTransferItem(screen) {
			return
		}
		if g.drawNativeChurchTransferFull(screen) {
			return
		}
		if g.drawNativeChurchReviveConfirmation(screen) {
			return
		}
		if g.drawNativeChurchReviveMessage(screen) {
			return
		}
		if g.drawNativeChurchReviveList(screen) {
			return
		}
		if g.drawNativeChurchRoster(screen) {
			return
		}
		if g.drawNativeClassConfirmation(screen) {
			return
		}
		if g.drawNativeClassList(screen) {
			return
		}
		if g.drawNativeChurchMenu(screen) {
			return
		}
		if g.churchMode == "menu" {
			fillBox(150, 110, 340, 180)
			g.font.Draw(screen, n.Text, 182, 126, 1.2, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			labels := make([]string, 4)
			for i, key := range []string{
				"church.service.status", "church.service.transfer",
				"church.service.revive", "church.service.class_change",
			} {
				var ok bool
				labels[i], ok = g.localeMessage(key)
				if !ok {
					return
				}
			}
			for i, label := range labels {
				pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
				if i == g.churchSel {
					pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
				}
				g.font.Draw(screen, pre+label, 188, 158+float64(i)*24, 1.0, c)
			}
			controls, ok := g.localeMessage("church.controls")
			if !ok {
				return
			}
			g.font.Draw(screen, controls, 188, 266, 0.9, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
		} else if g.churchMode == "transfer_source" || g.churchMode == "transfer_item" || g.churchMode == "transfer_dest" {
			fillBox(120, 90, 400, 260)
			titleKey := "church.transfer.source"
			if g.churchMode == "transfer_item" {
				titleKey = "church.transfer.unequipped_item"
			} else if g.churchMode == "transfer_dest" {
				titleKey = "church.transfer.destination"
			}
			title, ok := g.localeMessage(titleKey)
			if !ok {
				return
			}
			g.font.Draw(screen, title, 150, 108, 1.2, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			listLen := len(g.churchIDs)
			if g.churchMode == "transfer_item" {
				listLen = len(g.churchTransferItems)
			}
			if listLen == 0 {
				empty, ok := g.localeMessage("church.empty_selection")
				if !ok {
					return
				}
				g.font.Draw(screen, empty, 150, 150, 1.0, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
			}
			for i := 0; i < listLen; i++ {
				pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
				if i == g.churchSel {
					pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
				}
				label := ""
				if g.churchMode == "transfer_item" {
					var ok bool
					label, ok = g.localeMessage("church.transfer.item_label", g.partyRoster[g.churchTransferSource].Inventory[g.churchTransferItems[i]])
					if !ok {
						return
					}
				} else {
					id := g.churchIDs[i]
					name, ok := g.localeMessage("preparation.unknown_character", id)
					if !ok {
						return
					}
					if u, ok := g.partyRoster[id]; ok && u.Name != "" {
						name = u.Name
					}
					label = name
				}
				x := 150.0 + float64(i%2)*180
				y := 150.0 + float64(i/2)*26
				g.font.Draw(screen, fmt.Sprintf("%s%s", pre, label), x, y, 1.0, c)
			}
			selectionControls, ok := g.localeMessage("church.selection_controls")
			if !ok {
				return
			}
			g.font.Draw(screen, selectionControls, 150, 330, 0.9, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
		} else {
			listLen := len(g.churchIDs)
			if g.churchMode == "class_confirm" {
				listLen = 2
			}
			visibleLen := listLen
			if g.churchMode == "class" && visibleLen > 3 {
				visibleLen = 3
			}
			h := 120 + float64(visibleLen)*26
			fillBox(120, 90, 400, h)
			title, ok := g.localeMessage("church.service.revive")
			if !ok {
				return
			}
			if g.churchMode == "class" {
				title, ok = g.localeMessage("church.service.class_change")
				if !ok {
					return
				}
			} else if g.churchMode == "class_confirm" {
				title, ok = g.localeMessage("church.class_change.confirm_title")
				if !ok {
					return
				}
			}
			g.font.Draw(screen, title, 150, 108, 1.2, color.RGBA{0xff, 0xe0, 0x90, 0xff})
			if listLen == 0 {
				emptyKey := "church.empty_selection"
				if g.churchMode == "class" {
					emptyKey = "church.class_change.empty"
				}
				message, ok := g.localeMessage(emptyKey)
				if !ok {
					return
				}
				g.font.Draw(screen, message, 150, 150, 1.0, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
			} else if g.churchMode == "class_confirm" {
				target := campaign.ClassChangeBranch{}
				if len(g.churchBranches) == 1 {
					target = g.churchBranches[0]
				}
				if g.localeEntities == nil {
					g.loadErr = "church class confirmation: locale entities unavailable"
					return
				}
				className, classErr := g.localeEntities.ClassName(target.ClassID)
				if classErr != nil {
					g.loadErr = "church class confirmation: " + classErr.Error()
					return
				}
				targetLabel, targetOK := g.localeMessage("church.class_change.target", className)
				if !targetOK {
					return
				}
				g.font.Draw(screen, targetLabel, 150, 150, 1.0, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
				yes, yesOK := g.localeMessage("common.yes")
				no, noOK := g.localeMessage("common.no")
				if !yesOK || !noOK {
					return
				}
				for i, label := range []string{yes, no} {
					pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
					if i == g.churchSel {
						pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
					}
					g.font.Draw(screen, pre+label, 150+float64(i)*100, 180, 1.0, c)
				}
			} else {
				start, visible := 0, len(g.churchIDs)
				if g.churchMode == "class" {
					start, visible = campaign.NativeClassCandidateWindow(len(g.churchIDs), g.churchSel)
				}
				for row := 0; row < visible; row++ {
					i := start + row
					id := g.churchIDs[i]
					pre, c := "　", color.RGBA{0xd0, 0xd8, 0xe8, 0xff}
					if i == g.churchSel {
						pre, c = "▶", color.RGBA{0xff, 0xff, 0xff, 0xff}
					}
					u := g.partyRoster[id]
					g.font.Draw(screen, fmt.Sprintf("%s%s Lv%d", pre, u.Name, u.Lv), 150, 150+float64(row)*26, 1.0, c)
				}
			}
			executeControls, ok := g.localeMessage("church.execute_controls")
			if !ok {
				return
			}
			g.font.Draw(screen, executeControls, 150, 108+h-24, 0.9, color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
		}
	case n.Type == "ending":
		// Ending 是獨立頁，不可讓上一張 battle map／HUD 從半透明框後露出。
		screen.Fill(color.RGBA{0, 0, 0, 0xff})
		const scale, maxWidth = 1.2, 560.0
		lines := g.font.Wrap(n.Text, scale, maxWidth)
		lineH := g.font.LineHeight(scale)
		panelH := 70 + lineH*float64(len(lines))
		panelY := (float64(logicalH) - panelH) / 2
		fillBox(24, panelY, float64(logicalW)-48, panelH)
		endingTitle, ok := g.localeMessage("ending.title")
		if !ok {
			return
		}
		g.font.Draw(screen, endingTitle, float64(logicalW)/2-g.font.Width(endingTitle, 1.35)/2, panelY+18, 1.35,
			color.RGBA{0xff, 0xff, 0xff, 0xff})
		for i, line := range lines {
			x := float64(logicalW)/2 - g.font.Width(line, scale)/2
			g.font.Draw(screen, line, x, panelY+55+float64(i)*lineH, scale,
				color.RGBA{0xff, 0xe0, 0x90, 0xff})
		}
		if g.endingNotice != "" {
			g.font.Draw(screen, g.endingNotice, 28, logicalH-30, 0.9,
				color.RGBA{0xd0, 0xd8, 0xe8, 0xff})
		}
	}
}

// nativeImpactSilhouetteColor 是目前 E1 影像證據中的原版紅色（RGB
// 190,0,0）。它只約束剪影近似的顏色，不代表已接上 0x2939d 的 DAC 脈衝。
var nativeImpactSilhouetteColor = color.RGBA{0xbe, 0x00, 0x00, 0xff}

var nativeImpactHorizontalDisplacement = [...]int{0, 4, 9, 14, 18, 14}
var nativeImpactVerticalDisplacement = [...]int{0, 2, 4, 6, 8, 10}

// nativeImpactDisplacement 保存 0x2939D 對 0x5255F／0x52577 的直接消費契約。
// phase 是原始 5→0 位移相位；negative 對應第一筆 runtime record raw +6 非零
// 的分支。它不判斷命中、暴擊或 0x29F72 未命名輸出，只轉換已由 caller 擁有的
// 原始相位與方向。
func nativeImpactDisplacement(phase int, negative bool) (dx, dy int, ok bool) {
	if phase < 0 || phase >= len(nativeImpactHorizontalDisplacement) {
		return 0, 0, false
	}
	dx = nativeImpactHorizontalDisplacement[phase]
	dy = nativeImpactVerticalDisplacement[phase]
	if negative {
		dx, dy = -dx, -dy
	}
	return dx, dy, true
}

// battleImpactHP 對應 orig_05 可見的命中邊界：守方在命中演出開始前保留原 HP，
// 命中開始後立即顯示扣血後 HP。原始傷害／演出寫入者仍未知，因此不從這個邊界
// 推導其他 native 時序。
func battleImpactHP(prog, impactStart, before, after int) int {
	if prog < impactStart {
		return before
	}
	return after
}

// figaniFrameAtDisplayTick 依 FIGANI descriptor +6 與顯示倍率選出指定 tick
// 的幀。它是 0x2b9a1／0x2935b 的純排程橋，不替幀賦予命中或傷害語意。
func figaniFrameAtDisplayTick(delays []int, ticksPerNative, tick int) (int, bool) {
	if len(delays) == 0 || ticksPerNative <= 0 || tick < 0 {
		return 0, false
	}
	total := 0
	for _, delay := range delays {
		if delay < 0 {
			return 0, false
		}
		if delay == 0 {
			delay = 1
		}
		total += delay * ticksPerNative
	}
	if total <= 0 {
		return 0, false
	}
	remaining := tick % total
	for i, delay := range delays {
		if delay == 0 {
			delay = 1
		}
		span := delay * ticksPerNative
		if remaining < span {
			return i, true
		}
		remaining -= span
	}
	return len(delays) - 1, true
}

// redSilhouette 全紅剪影(快取):目前只作 E1 視覺近似。原版 0x2939d 的命中
// DAC 分支受 raw frame flag、傷害步進與 0x29f72 輸出欄位控制；在這些欄位
// 尚未接入前，不把剪影快取宣稱為原版色盤寫入的等價實作。
func (g *Game) redSilhouette(src *ebiten.Image) *ebiten.Image {
	if g.redSil == nil {
		g.redSil = map[*ebiten.Image]*ebiten.Image{}
	}
	if r, ok := g.redSil[src]; ok {
		return r
	}
	b := src.Bounds()
	out := image.NewRGBA(image.Rect(0, 0, b.Dx(), b.Dy()))
	for y := 0; y < b.Dy(); y++ {
		for x := 0; x < b.Dx(); x++ {
			_, _, _, al := src.At(b.Min.X+x, b.Min.Y+y).RGBA()
			if al > 0x4000 {
				out.Set(x, y, nativeImpactSilhouetteColor)
			}
		}
	}
	r := ebiten.NewImageFromImage(out)
	g.redSil[src] = r
	return r
}

func saveShot(img *ebiten.Image, path string) {
	f, err := os.Create(path)
	if err != nil {
		log.Println("shot:", err)
		return
	}
	defer f.Close()
	if err := png.Encode(f, img); err != nil { // *ebiten.Image 實作 image.Image
		log.Println("shot encode:", err)
		return
	}
	log.Println("screenshot ->", path)
}

// drawBattleScene 全螢幕戰鬥演出(對照原版 orig_05:守方左面右/攻方右土台/斬擊弧/血條/命中閃紅抽血)。
func (g *Game) drawBattleScene(screen *ebiten.Image) {
	a := g.atk
	if g.drawNativePhysicalPrelude(screen) {
		return
	}
	prog := a.total - a.timer
	// 原版 320×200 精確 layout(網格量測)→ 本畫布 ×2。黑底(畫面外圍黑邊)
	screen.Fill(color.RGBA{0, 0, 0, 0xff})
	background := g.bg
	if a.nativeScene != nil {
		background = a.nativeScene.background
	}
	if background != nil { // BG 原生貼 (0,50) → ×2 貼 (0,100)
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Scale(2, 2)
		op.GeoM.Translate(0, 100)
		screen.DrawImage(background, op)
	}
	// 繪製順序(doc35 §4 RE:演出 0x28a6c 內「狀態欄 0x2a289(0x28ce7/0x28d62)先畫、
	// figure(0x28e76 起 0x29164/0x2939d)後畫」→ figure z-order 高於狀態欄，
	// 動畫可覆蓋狀態欄；這只證明繪製順序，不代表完整演出、色盤、音效或時序 E2。
	const sc = 2.0 // doc35:無 runtime 縮放,FIGANI 原生尺寸 ×2(原版 320→畫布 640)

	// 資料驅動動畫(doc06,所有角色通用):每幀貼幀標頭內嵌的絕對螢幕座標 (dx,dy)@320 ×2,
	// 走位/伸擊/突刺全在資料裡。幀停留消費原始 descriptor +6 delay，並以
	// FD2_BATTLE_FPT 作為明確的顯示速度倍率；未配對的資源不會建立攻擊演出。
	atkFrames := g.figani[a.atkFig]
	atkFi := a.frameIndex
	if atkFi < 0 {
		atkFi = 0
	}
	if len(atkFrames) > 0 && atkFi >= len(atkFrames) {
		atkFi = len(atkFrames) - 1
	}
	impactFi := len(atkFrames) - 4
	if impactFi < 1 {
		impactFi = 1
	}
	impactS := impactFi * a.fpt
	if a.figaniTimeline != nil {
		if start, ok := a.figaniTimeline.FrameStart(impactFi); ok {
			impactS = start
		}
	}
	impactE := impactS + 8
	// (1) 狀態欄先畫(會被 figure 蓋住一部分,如原版)
	dhp := battleImpactHP(prog, impactS, a.defHP0, a.defHP1)
	nativeBase, err := g.drawNativePhysicalBase(screen, dhp)
	if err != nil {
		g.loadErr = "native physical panel: " + err.Error()
		return
	}
	if !nativeBase && g.font != nil {
		// 位置=模板匹配 orig:我方 (171,4)@320、敵方 (0,154)@320(下欄匹配 err=0 像素全等)
		// 欄位按「陣營」分:我方欄右上、敵方欄左下(atkOwn=false 表敵攻我,資料對調)
		if a.atkOwn {
			g.drawBattlePanel(screen, 342, 8, a.atkName, a.atkLV, a.atkHP, a.atkMax, a.atkMP, a.atkMaxMP) // 我方(攻)右上
			g.drawBattlePanel(screen, 0, 308, a.defName, a.defLV, dhp, a.defMax, a.defMP, a.defMaxMP)     // 敵方(守)左下
		} else {
			g.drawBattlePanel(screen, 342, 8, a.defName, a.defLV, dhp, a.defMax, a.defMP, a.defMaxMP)     // 我方(守)右上
			g.drawBattlePanel(screen, 0, 308, a.atkName, a.atkLV, a.atkHP, a.atkMax, a.atkMP, a.atkMaxMP) // 敵方(攻)左下
		}
	}

	// (2)(2.5)(3) 三個圖層的順序由**陣營**決定，不由當回合攻／守決定：
	// 台座必須緊接在我方 figure 之前畫。
	//
	// doc35 §3.2.5：台座跟隨我方 slice，我方是背影在右並帶 TAI 台座，敵方是
	// 正面在左且沒有台座；該節並已註明「先前用攻方／守方描述左右是誤框架」。
	// 反組譯側 `0x29164` 在 `0x28c46` 載入 TAI 後與 figure 一起畫在腳下。
	//
	// 左右由 FIGANI 幀標頭內嵌的絕對座標決定，而那組座標是按陣營分的：我方
	// 亞雷斯（資源 12／13）待機與攻擊都落在 x=89..178，敵方盜賊（資源 288／289）
	// 兩者都落在 x=6..28。同一個單位不論當回合攻或守都待在自己那一側，所以
	// 會踩到台座的永遠是我方那張圖。原版收據
	// （docs/data/ui-traces/fd2-physical-attack-presentation-20260909.json）
	// 拍到敵方攻擊我方那一段：我方索爾仍在右邊、踩在台座上、腳沒有被蓋住。
	// 守方幀先解析完才開始畫任何一層：排程解不出來時整幀都不畫。順序會隨陣營
	// 變，若留在 blit 途中才失敗即關閉，敵方攻擊方向會漏出「只有台座與攻方」
	// 的半成品畫面。
	var defImg *ebiten.Image
	defX, defY := 16.0, 41.0
	if fr := g.figani[a.defFig]; len(fr) > 0 {
		fi, ok := figaniFrameAtDisplayTick(g.figaniDelays[a.defFig], a.fpt, prog)
		if !ok || fi >= len(fr) {
			return
		}
		defImg = fr[fi]
		// E1 紅色剪影近似；原版 DAC 條件尚未由 raw presentation adapter 提供。
		impactSilhouette := prog >= impactS && prog < impactE && (prog/2)%2 == 0
		if impactSilhouette {
			defImg = g.redSilhouette(defImg)
		}
		if m := g.figMeta[a.defFig]; fi < len(m) {
			defX, defY = float64(m[fi][0]), float64(m[fi][1])
		}
		if impactSilhouette {
			// 現有 AttackResult 尚未帶入 0x29F72 的 raw trigger，因此 E1
			// 剪影只重播原版命中錨點已觀察到的第一個 phase5 present。
			// 玩家攻擊位於 0x2939D 的 raw +6 非零（負向）視覺分支；
			// 反向攻擊使用對稱正向分支。完整 5→0 生命週期待 raw owner。
			if ox, oy, ok := nativeImpactDisplacement(5, a.atkOwn); ok {
				defX += float64(ox)
				defY += float64(oy)
			}
		}
	}
	blit := func(img *ebiten.Image, dx, dy float64) {
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Scale(sc, sc)
		op.GeoM.Translate(dx*sc, dy*sc)
		screen.DrawImage(img, op)
	}
	for _, layer := range battleSceneLayerOrder(a.atkOwn) {
		switch layer {
		case battleLayerDefenderFigure:
			if defImg != nil {
				blit(defImg, defX, defY)
			}
		case battleLayerOwnPedestal:
			if a.nativeScene != nil {
				// 0x28F6B／0x29164 固定座標，不按 TAI 寬高重新置中。
				// 非零 header 的 TAI 已由29DED目標base按原始分支處理。
				if !a.nativeScene.selection.HasSeparateBackgrounds {
					blit(a.nativeScene.pedestal, 164, 157)
				}
			} else if g.tai != nil {
				tb := g.tai.Bounds()
				tw, th := float64(tb.Dx())*sc, float64(tb.Dy())*sc
				op := &ebiten.DrawImageOptions{}
				op.GeoM.Scale(sc, sc)
				op.GeoM.Translate(482-tw/2, 356-th/2)
				screen.DrawImage(g.tai, op)
			}
		case battleLayerAttackerFigure:
			// 攻方 figure(蓋住狀態欄):攻擊幀序播放(停末幀=突刺收勢),位置=各幀
			// 內嵌 (dx,dy)(f11 劈擊伸左、f12-14 突刺,走位在資料裡,不需 lunge 計算)。
			// 原版 impact 參考圖（orig_05_attack_03_impact）只把守方受擊者顯示
			// 為紅色剪影；攻方仍使用原本的 FIGANI 幀。未有 raw 旗標前，不把攻方
			// 也染紅成未證實的對稱效果。
			if len(atkFrames) > 0 {
				dx, dy := 141.0, 3.0
				if m := g.figMeta[a.atkFig]; atkFi < len(m) {
					dx, dy = float64(m[atkFi][0]), float64(m[atkFi][1])
				}
				blit(atkFrames[atkFi], dx, dy)
			}
		}
	}
	// (4) 原版的 VGA DAC 脈衝不能以 RGBA 全畫面紅罩替代。IDA 在
	// 0x2939d 只證實它受 FIGANI frame flag、傷害步進及 sub_29f72 的
	// 原始輸出欄位控制；目前 AttackResult 沒有這些欄位的可追溯來源，
	// 因此此處保持失敗即關閉，不繪製未證實的全畫面效果。
	if g.shotSeries != "" { // 逐幀截圖(GIF/分鏡素材)
		saveShot(screen, fmt.Sprintf("%s/frame_%02d.png", g.shotSeries, prog))
	}
}

// drawBattlePanel 原版戰鬥狀態欄:用 FDOTHER#5 LMI1 #22 框素材(149×42,含 bevel + HP/MP標籤 +
// LV‧ + 血條槽,codec 反組譯 0x4e916 破解,doc35 §4),只疊上名字 / LV數字 / 血條填充 / HP-MP數值。
// 框內槽 native:HP y22-26、MP y31-35、x26-145(量測)。
func (g *Game) drawBattlePanel(screen *ebiten.Image, x, y float64, name string, lv, hp, mx, mp, maxMP int) {
	panel := g.panel
	modernPanel := false
	if g.modernStoryPortraits != nil && g.modernStoryPortraits.battleHUDPanel != nil {
		panel = ebiten.NewImageFromImage(g.modernStoryPortraits.battleHUDPanel)
		modernPanel = true
	}
	// orig 是 149×42 原生尺寸 blit(非拉伸滿半屏;網格比對 v37 抓到的差異)→ 固定 ×2
	const sc = 2.0
	fillRect := func(bx, by, bw, bh float64, c color.RGBA) {
		if bw < 1 {
			return
		}
		im := ebiten.NewImage(int(bw), int(bh))
		im.Fill(c)
		o := &ebiten.DrawImageOptions{}
		o.GeoM.Translate(bx, by)
		screen.DrawImage(im, o)
	}
	nativeValuesDrawn := false
	if !modernPanel {
		nativeValuesDrawn = g.drawNativeBattlePanelValues(screen, x, y, battle.NativeBattlePanelValues{
			Level: lv, HP: hp, MaxHP: mx, MP: mp, MaxMP: maxMP,
		})
	}
	if !nativeValuesDrawn && panel != nil { // 框素材(bevel + HP/MP標籤 + LV‧ + 槽 全來自原版;palette 已 6→8bit 校正)
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Scale(sc, sc)
		op.GeoM.Translate(x, y)
		screen.DrawImage(panel, op)
	}
	white := color.RGBA{0xff, 0xff, 0xff, 0xff}
	// 血條填充(槽 native 量測:x21–123 寬102、HP y22–26、MP y31–35 各5列;靠左對齊槽左端)
	// 高度用四捨五入避免 int 截斷造成槽上下露紅邊
	rnd := func(v float64) float64 { return float64(int(v + 0.5)) }
	slotX, slotW := x+21*sc, 102*sc
	slotH, lightH := rnd(5*sc), rnd(1*sc)
	drawFill := func(slotY, frac float64, light, body color.RGBA) {
		if frac > 1 {
			frac = 1
		} else if frac < 0 {
			frac = 0
		}
		w := rnd(slotW * frac)
		fillRect(slotX, slotY, w, lightH, light)             // 頂邊亮(orig 漸層)
		fillRect(slotX, slotY+lightH, w, slotH-lightH, body) // 本體
	}
	if !nativeValuesDrawn {
		drawFill(rnd(y+22*sc), float64(hp)/float64(mx),
			color.RGBA{0xf8, 0xe8, 0x80, 0xff}, color.RGBA{0xf0, 0xc8, 0x30, 0xff}) // HP 黃
	}
	mpmx := mp
	if mpmx < 1 {
		mpmx = 1
	}
	if !nativeValuesDrawn {
		drawFill(rnd(y+31*sc), float64(mp)/float64(mpmx),
			color.RGBA{0xf0, 0x70, 0x60, 0xff}, color.RGBA{0xc8, 0x28, 0x20, 0xff}) // MP 紅
	}
	// 排版(0x18C6D直接caller):名(5,4) 16px;LV數字接框內「LV‧」後(132,4);
	// HP/MP 數值與槽同列(125,20)/(125,29) 8px
	_ = white
	// 名字：原版 0x15f84→0x4ea2a 使用 FDOTHER#4 16×16 glyph；只有
	// 字模／Unicode 索引缺失時才退回現代字型，避免未證實字元讓戰鬥畫面失敗。
	if g.drawNativeBattleName(screen, x, y, name) {
		// native bitmap path consumed the name; do not paint a second TTF layer.
	} else if g.fontNm != nil {
		nx, ny := rnd(x+8*sc), rnd(y+2*sc)-2
		dk := color.RGBA{0x20, 0x30, 0x60, 0xff}
		for _, o := range [][2]float64{{-2, 0}, {2, 0}, {0, -2}, {0, 2}, {2, 2}} {
			g.fontNm.Draw(screen, name, nx+o[0], ny+o[1], 1.0, dk)
		}
		g.fontNm.Draw(screen, name, nx, ny, 1.0, color.RGBA{0xe0, 0xee, 0xff, 0xff})
	}
	if nativeValuesDrawn {
		return
	}
	// 數字使用原版 6×8 digit cell 與 native 7px advance；這只固定素材與
	drawNum := func(s string, nxN, nyN float64) {
		for k, ch := range s {
			if ch < '0' || ch > '9' || g.digits[ch-'0'] == nil {
				continue
			}
			op := &ebiten.DrawImageOptions{}
			op.GeoM.Scale(sc, sc)
			op.GeoM.Translate(x+(nxN+float64(k)*7)*sc, y+nyN*sc)
			screen.DrawImage(g.digits[ch-'0'], op)
		}
	}
	// 位置=模板匹配 orig 定位(LV/HP/MP 首位數字 local (132,4)/(126,21)/(126,30),advance 7)
	if lv > 0 {
		drawNum(fmt.Sprintf("%02d", lv), 132, 4)
	}
	drawNum(fmt.Sprintf("%03d", hp), 126, 21)
	drawNum(fmt.Sprintf("%03d", mp), 126, 30)
}

// drawStatBar 狀態條(暗槽 + 填充);暗槽 = 填充色暗版(對照 orig:空槽呈暗黃/暗紅,非統一黑)。
func drawStatBar(screen *ebiten.Image, x, y, w, frac float64, c color.RGBA) {
	if frac < 0 {
		frac = 0
	}
	if frac > 1 {
		frac = 1
	}
	slot := ebiten.NewImage(int(w), 9)
	slot.Fill(color.RGBA{c.R / 4, c.G / 4, c.B / 4, 0xff}) // 暗槽=填充色暗版
	os := &ebiten.DrawImageOptions{}
	os.GeoM.Translate(x, y)
	screen.DrawImage(slot, os)
	if frac > 0 {
		bar := ebiten.NewImage(int(w*frac)+1, 9)
		bar.Fill(c)
		ob := &ebiten.DrawImageOptions{}
		ob.GeoM.Translate(x, y)
		screen.DrawImage(bar, ob)
	}
}

// mapSpriteGroup chooses the exact native raw FDICON key only for a battle
// State whose whole construction sequence materialized successfully. Story
// actors remain on their editable legacy Fig path by construction.
func (g *Game) mapSpriteGroup(u *battle.Unit) int {
	if g.st != nil {
		if key, ok := g.st.NativeMapSpriteKey(u); ok {
			return key
		}
	}
	return u.Fig
}

// drawUnitSprite 以 FDICON Q 版 sprite 呈現單位；正式 sprite 路徑不另加重製端
// HP bar／腳標，fallback 色塊則仍有自己的除錯資訊。完整戰場畫面另依 E2 驗收。
// 用方向走動分鏡(FDICON 12幀=4方向×3:站/抬左手/抬右手);行軍時套用 OffX/OffY 位移。
// spriteGroup is either a proven native raw key or an explicit legacy Fig;
// this helper never infers one from the other.
func (g *Game) drawUnitSprite(screen *ebiten.Image, x, y, w, h float64, u *battle.Unit, spriteGroup int) {
	x += u.OffX // 行軍/移動位移
	y += u.OffY
	frames := g.sprites[spriteGroup]
	if len(frames) == 0 {
		drawUnit(screen, x, y, w, h, campColor(u.Camp), u) // fallback 色塊
		return
	}
	// 方向走動幀:dir(0下1左2上3右)×3 + 走動相位;不足 12 幀(只導下方向)則退回
	f := (g.frame / 8) % 3
	idx := u.Dir*3 + f
	if idx >= len(frames) {
		idx = f % len(frames)
	}
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Translate(x, y-4) // 略上移讓單位「站」在格上
	if u.Acted {
		op.ColorScale.Scale(0.55, 0.55, 0.6, 1) // 已行動變暗(對映原版灰階)
	}
	screen.DrawImage(frames[idx], op)
}

// drawUnit 畫一個單位(fallback:內縮色塊 + 頂部 HP bar)。
func drawUnit(dst *ebiten.Image, x, y, w, h float64, col color.RGBA, u *battle.Unit) {
	pad := 3.0
	body := ebiten.NewImage(int(w-2*pad), int(h-2*pad))
	body.Fill(col)
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Translate(x+pad, y+pad)
	dst.DrawImage(body, op)
	// HP bar
	bw := w - 2*pad
	frac := float64(u.HP) / float64(u.MaxHP)
	if frac < 0 {
		frac = 0
	}
	bar := ebiten.NewImage(int(bw*frac)+1, 2)
	bar.Fill(color.RGBA{0x30, 0xff, 0x30, 0xff})
	op2 := &ebiten.DrawImageOptions{}
	op2.GeoM.Translate(x+pad, y+pad-3)
	dst.DrawImage(bar, op2)
}

func drawCursor(dst *ebiten.Image, x, y, w, h float64) {
	col := image.White
	t := 2.0
	bars := []struct{ x, y, w, h float64 }{
		{x, y, w, t}, {x, y + h - t, w, t}, {x, y, t, h}, {x + w - t, y, t, h},
	}
	for _, b := range bars {
		sub := ebiten.NewImage(int(b.w), int(b.h))
		sub.Fill(col)
		op := &ebiten.DrawImageOptions{}
		op.GeoM.Translate(b.x, b.y)
		dst.DrawImage(sub, op)
	}
}

func (g *Game) Layout(outsideW, outsideH int) (int, int) {
	return logicalW, logicalH
}

const nativeActionOverlayCellCount = 78

// loadNativeCommandLabels reads the editable export of FDTXT_000 command
// labels. It is optional because the export is player-provided original text;
// absence deliberately leaves the normalized presentation names intact.
func loadNativeCommandLabels() map[int]string {
	path := assetPath("assets/data/command_labels.json")
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil
	}
	var document struct {
		Entries []struct {
			CommandID int    `json:"command_id"`
			Label     string `json:"label"`
		} `json:"entries"`
	}
	if err := json.Unmarshal(raw, &document); err != nil {
		return nil
	}
	labels := make(map[int]string, len(document.Entries))
	for _, entry := range document.Entries {
		if entry.CommandID >= 0 && entry.CommandID < 40 && entry.Label != "" {
			labels[entry.CommandID] = entry.Label
		}
	}
	return labels
}

func loadGame() *Game {
	g := &Game{
		shotFrame:              20,
		nativeMapHUDPersistent: battle.InitialNativeMapHUDPersistentState(),
	}
	configured := loadSettings()
	g.playerSpeed = normalizePlayerSpeed(configured.GameSpeed)
	g.playerBattleSpeed = normalizeBattleAnimationSpeed(configured.BattleAnimationSpeed)
	g.playerHDQuality = parseHDTextureQuality(configured.HDTextureQuality)
	if quality := os.Getenv("FD2_HD_TEXTURE_QUALITY"); quality != "" {
		if quality != "full" && quality != "balanced" && quality != "light" {
			g.loadErr = "HD texture quality: unsupported value " + quality
			return g
		}
		g.playerHDQuality = parseHDTextureQuality(quality)
	}
	g.playerClock.speed = g.playerSpeed
	g.bgmSource = configured.BGMSource // 音源設定(預設 fm=Sound Blaster)
	g.localeID = configured.LocaleID
	g.applyFontScale(configured.FontScale)
	if v := os.Getenv("FD2_LOCALE"); v != "" {
		if localeDisplayName[v] == "" {
			g.loadErr = "locale setting: unsupported locale " + v
			return g
		}
		g.localeID = v
	}
	var localeErr error
	g.localeCatalog, localeErr = loadOfficialLocale(g.localeID)
	if localeErr != nil {
		g.loadErr = "locale setting: " + localeErr.Error()
		return g
	}
	g.localeContent, localeErr = loadOfficialLocaleContent(g.localeID)
	if localeErr != nil {
		g.loadErr = "locale content: " + localeErr.Error()
		return g
	}
	g.localeEntities, localeErr = loadOfficialLocaleEntities(g.localeID)
	if localeErr != nil {
		g.loadErr = "locale entities: " + localeErr.Error()
		return g
	}
	themeID := os.Getenv("FD2_THEME")
	if themeID == "" {
		themeID = configured.ThemeID
	}
	// 設定存成 HD 的一般啟動不在這裡同步載入主題包（要數十秒到數分鐘，視窗出現前沒有進度）：
	// 先以原版素材進入，背景載入完成後補做切換（#318）。工具路徑維持同步載入。
	deferTheme := modernThemeStartupDeferred()
	deferArt, deferInterface := false, ""
	if deferTheme && themeID == modernHandpaintedThemeID {
		deferArt, themeID = true, ""
	}
	if themeID != "" && themeID != "faithful" {
		if themeID != modernHandpaintedThemeID {
			g.loadErr = "modern theme: unsupported theme " + themeID
			return g
		}
		packRoot := os.Getenv("FD2_MODERN_THEME_PACK")
		if packRoot == "" {
			packRoot = assetPath("assets/themes/modern")
		}
		g.modernStoryPortraits, localeErr = loadModernStoryPortraitSet(
			assetPath("assets/themes/modern/catalog.json"), packRoot,
		)
		if localeErr != nil {
			g.loadErr = "modern theme: " + localeErr.Error()
			return g
		}
		g.modernThemeCache = g.modernStoryPortraits
	}
	g.interfaceMode = configured.InterfaceMode
	if mode := os.Getenv("FD2_INTERFACE_MODE"); mode != "" {
		if mode != playerInterfaceOriginal && mode != playerInterfaceHD {
			g.loadErr = "interface: unsupported mode " + mode
			return g
		}
		g.interfaceMode = mode
	}
	if g.interfaceMode == "" {
		g.interfaceMode = playerInterfaceOriginal
		if g.modernStoryPortraits != nil && g.modernStoryPortraits.hasHD {
			g.interfaceMode = playerInterfaceHD
		}
		if deferArt {
			deferInterface = modernThemePendingInterfaceAuto
		}
	}
	if deferTheme && g.interfaceMode == playerInterfaceHD && g.modernThemeCache == nil {
		g.interfaceMode, deferInterface = playerInterfaceOriginal, modernThemePendingInterface
	}
	g.deferStartupModernTheme(deferArt, deferInterface, configured.ThemeID, configured.InterfaceMode)
	if g.interfaceMode == playerInterfaceHD && g.modernThemeCache == nil {
		g.modernThemeCache, localeErr = loadPlayerModernTheme()
		if localeErr != nil {
			g.loadErr = "interface: " + localeErr.Error()
			return g
		}
	}
	if v := os.Getenv("FD2_BGM_SOURCE"); v != "" && bgmSourceName[v] != "" {
		g.bgmSource = v // 覆寫(截圖/測試用)
	}
	g.unitLabels = os.Getenv("FD2_UNIT_LABELS") != ""
	g.cutsceneLog = os.Getenv("FD2_CUTSCENE_LOG") != ""
	g.approximateMode = os.Getenv("FD2_APPROXIMATE") == "1"
	g.shotPath = os.Getenv("FD2_SHOT")
	g.shotSeries = os.Getenv("FD2_SHOT_SERIES")
	if v := os.Getenv("FD2_SHOT_FRAME"); v != "" {
		if n, e := strconv.Atoi(v); e == nil {
			g.shotFrame = n
		}
	}
	if v := os.Getenv("FD2_SHOT_CUR"); v != "" {
		fmt.Sscanf(v, "%d,%d", &g.shotCurX, &g.shotCurY)
	}
	if v := os.Getenv("FD2_SHOT_TURN"); v != "" {
		if n, e := strconv.Atoi(v); e == nil {
			g.shotTurn = n
		}
	}
	if os.Getenv("FD2_ENDING_PREFIX") != "" {
		preview, err := newNativeEndingPreview()
		if err != nil {
			g.loadErr = "native ending: " + err.Error()
			return g
		}
		g.nativeEnding = preview
		// 直接預覽刻意略過地圖／戰鬥載入；抵達已還原文字分支後，
		// 0x2c39b owner 仍只使用玩家提供的 DATO、FDOTHER 與 FDTXT 資產。
		g.portraits = loadPortraits()
		g.font = loadFont()
		return g
	}
	if err := g.loadMap("assets"); err != nil {
		g.loadErr = err.Error()
		return g
	}
	// 載入單位(M1)
	if st, err := battle.Load(assetPath("assets/map0_units.json")); err == nil {
		g.st = st
		if err := g.bindNativeFutureItemRows(st); err != nil {
			g.loadErr = "native future constructor item rows: " + err.Error()
		} else if err := g.bindNativeMovementCostRows(st); err != nil {
			g.loadErr = "native movement rows: " + err.Error()
		}
	} else if g.loadErr == "" {
		g.loadErr = "units: " + err.Error()
	}
	// 載入劇本 + 套用初始(待命 group + on_battle_start 主角隊進場,doc 25/29)
	if g.st != nil {
		if sc, err := battle.LoadScenario(assetPath("assets/scenarios/ch01.json")); err == nil {
			g.sc = sc
			g.bindNativeDeathPrograms()
			dialogue, setupErr := sc.SetupChecked(g.st)
			if setupErr != nil {
				g.loadErr = "scenario setup: " + setupErr.Error()
			} else {
				g.dialog = append(g.dialog, dialogue...)
			}
			g.focusOnParty()
		} else if g.loadErr == "" {
			g.loadErr = "scenario: " + err.Error()
		}
	}
	g.sprites = loadSprites()
	if g.modernStoryPortraits != nil {
		for group, sourceFrames := range g.modernStoryPortraits.mapSprites {
			frames := make([]*ebiten.Image, len(sourceFrames))
			for i, source := range sourceFrames {
				frames[i] = ebiten.NewImageFromImage(source)
			}
			g.sprites[group] = frames
		}
	}
	g.portraits = loadPortraits()
	g.figani = loadFIGANI()
	if delays, e := loadFIGANIDelays(); e == nil {
		g.figaniDelays = delays
	} else if g.loadErr == "" {
		g.loadErr = "FIGANI delays: " + e.Error()
	}
	g.figMeta = loadFigMeta()
	g.nativeUIPalette = loadNativeUIPalette()
	if nativeFont, nativeGlyphs, err := loadNativeBattleNameAssets(); err == nil {
		g.nativeBattleFont = nativeFont
		g.nativeBattleGlyphs = nativeGlyphs
	}
	if panelAssets, err := battle.LoadNativeBattlePanelValueAssets(separatedAssetPath("")); err == nil {
		g.nativeBattlePanel = &panelAssets
		g.nativeBattleValues = make(map[nativeBattlePanelValueKey]*ebiten.Image)
	}
	g.nativeActionCells, g.nativeActionCellsRaw = loadNativeActionCellsWithRaw(g.nativeUIPalette)
	if systemInfo, err := loadNativeSystemInfoAssets(); err == nil {
		g.nativeSystemInfoAssets = systemInfo
	}
	if loadSlotsUI, err := loadNativeLoadSlotsUIAssets(); err == nil {
		g.nativeLoadSlotsUI = loadSlotsUI
	}
	if classUI, err := loadNativeClassUIAssets(); err == nil {
		g.nativeClassUI = classUI
		if preparationUI, preparationErr := loadNativePreparationUIAssets(); preparationErr == nil {
			g.nativePreparationUI = preparationUI
		}
		if townUI, townErr := loadNativeTownUIAssets(); townErr == nil {
			g.nativeTownUI = townUI
		}
		if shopUI, shopErr := loadNativeShopUIAssets(classUI); shopErr == nil {
			g.nativeShopUI = shopUI
		}
		if hotelUI, hotelErr := loadNativeHotelUIAssets(classUI); hotelErr == nil {
			g.nativeHotelUI = hotelUI
		}
	}
	if raw, e := os.ReadFile(assetPath("assets/bg/bg.png")); e == nil { // 戰鬥背景(BG.DAT)
		if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
			g.bg = ebiten.NewImageFromImage(im)
		}
	}
	if raw, e := os.ReadFile(assetPath("assets/tai/tai_004.png")); e == nil { // 我方台座(TAI_004 綠草橢圓)
		if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
			g.tai = ebiten.NewImageFromImage(im)
		}
	}
	if raw, e := os.ReadFile(assetPath("assets/ui/panel.png")); e == nil { // 狀態欄框(LMI1 #22)
		if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
			g.panel = ebiten.NewImageFromImage(im)
		}
	}
	if raw, e := os.ReadFile(assetPath("assets/ui/dialog.png")); e == nil { // 對話框框(LMI1 #21)
		if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
			g.dlgBox = ebiten.NewImageFromImage(im)
		}
	}
	// Native 0x18d8c result order is attack, spell, item, wait.  There is no
	// separately proven spell icon in the extracted set; keep the historical
	// status asset as the spell slot until the resource table is decoded.
	for i, nm := range []string{"attack", "status", "item", "wait"} {
		if raw, e := os.ReadFile(assetPath("assets/ui/ring_" + nm + ".png")); e == nil {
			if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
				g.ringIcons[i] = ebiten.NewImageFromImage(im)
			}
		}
	}
	if g.modernStoryPortraits != nil && len(g.modernStoryPortraits.battleActionIcons) == 4 {
		for i, icon := range g.modernStoryPortraits.battleActionIcons {
			g.ringIcons[i] = ebiten.NewImageFromImage(icon)
		}
	}
	if sp, e := battle.LoadSpells(assetPath("assets/spells.json")); e == nil { // 法術表(EXE dump)
		labels := loadNativeCommandLabels()
		g.nativeCommandLabels = labels
		sp, e = localizedSpellBook(g.localeEntities, sp)
		if e != nil {
			g.loadErr = "localized spell book: " + e.Error()
			return g
		}
		g.spells = sp
		if g.st != nil {
			g.st.SpellBook = append([]battle.Spell(nil), sp...)
		}
	}
	if records, e := battle.LoadNativeCommandRecords(assetPath("assets/spells.json")); e == nil {
		g.nativeCommandBook = records
		g.bindNativeCommandBook(g.st)
	} else if g.loadErr == "" {
		g.loadErr = "native command records: " + e.Error()
	}
	if resistances, e := battle.LoadNativeCommandResistances(assetPath("assets/data/native_command_resistances.json")); e == nil {
		g.nativeCommandResistances = resistances
		g.bindNativeCommandResistances(g.st)
	} else if g.loadErr == "" {
		g.loadErr = "native command resistances: " + e.Error()
	}
	learnPath := assetPath("assets/data/command_learn.json")
	if !fileExists(learnPath) {
		learnPath = "../docs/data/exe_tables/command_learn.json"
	}
	if table, e := battle.LoadCommandLearn(learnPath); e == nil {
		g.commandLearn = table
	} else if g.loadErr == "" {
		g.loadErr = "command learn: " + e.Error()
	}
	learnSelectorPath := assetPath("assets/data/class_change_growth.json")
	if !fileExists(learnSelectorPath) {
		learnSelectorPath = "../docs/data/exe_tables/growth.json"
	}
	if selectors, e := battle.LoadCommandLearnSelectors(learnSelectorPath); e == nil {
		g.commandLearnSelectors = selectors
	} else if g.loadErr == "" {
		g.loadErr = "command learn selectors: " + e.Error()
	}
	// 原生0x1E292以byte +7直接取槽；68列後的相鄰讀取與負跨距見第十五章#81。
	// 角色轉職／學招仍使用作者的68列；原生成長承接完整256槽的明示資料。
	nativeGrowthPath := assetPath("assets/data/native_growth_slots.json")
	if !fileExists(nativeGrowthPath) {
		nativeGrowthPath = "../docs/data/exe_tables/native_growth_slots.json"
	}
	if rows, e := battle.LoadNativeGrowthSlots(nativeGrowthPath); e == nil {
		g.nativeGrowthRows = rows
	} else if g.loadErr == "" {
		g.loadErr = "native growth rows: " + e.Error()
	}
	g.bindCommandLearn(g.st)
	if commands, e := campaign.LoadAICommandSpellMap(assetPath("assets/data/item.json")); e == nil && g.st != nil {
		g.st.AICommandSpell = commands
	}
	if types, equip, e := campaign.LoadShopEligibility(assetPath("assets/data/item.json"), assetPath("assets/data/class_equip_types.json")); e == nil {
		g.shopItemTypes, g.shopEquipTypes = types, equip
	}
	if prices, e := campaign.LoadItemPrices(assetPath("assets/data/item.json")); e == nil {
		g.shopItemPrices = prices
	}
	if stats, e := campaign.LoadItemStats(assetPath("assets/data/item.json")); e == nil {
		g.shopItemStats = stats
	}
	if rates, e := campaign.LoadReviveFeeRates(assetPath("assets/data/revive_fee_rates.json")); e == nil {
		g.reviveFeeRates = rates
	}
	classTablePath := assetPath("assets/data/class_change_targets.json")
	if _, e := os.Stat(classTablePath); e != nil {
		classTablePath = "docs/data/exe_tables/class_change_targets.json"
	}
	if table, e := campaign.LoadClassChangeTable(classTablePath); e == nil {
		g.classChangeTable = table
	}
	growthPath := assetPath("assets/data/class_change_growth.json")
	if _, e := os.Stat(growthPath); e != nil {
		growthPath = "docs/data/exe_tables/growth.json"
	}
	if growth, e := campaign.LoadClassChangeGrowth(growthPath); e == nil {
		g.classChangeGrowth = growth
	}
	joinPath := assetPath("assets/data/native_join_constructor.json")
	if table, e := campaign.LoadNativeJoinConstructorTable(joinPath); e == nil {
		g.nativeJoinConstructor = table
		g.hasNativeJoinConstructor = true
	}
	if table, e := campaign.LoadNativeJoinBaseTable(assetPath("assets/data/native_join_base_units.json")); e == nil {
		g.nativeJoinBases = table
		g.hasNativeJoinBases = true
	}
	if rows, e := battle.LoadNativeItemEffectRowPrefix(
		assetPath("assets/data/native_item_effect_rows.json"),
	); e == nil {
		g.nativeJoinItemEffectRows = rows
	}
	if table, e := battle.LoadNativeCommandPaletteFlashTable(
		assetPath("assets/data/native_command_palette_flash.json"),
	); e == nil {
		g.nativeCommandPaletteFlash = table
	}
	if table, e := battle.LoadNativeCommandSceneTable(
		assetPath("assets/data/native_command_scene.json"),
	); e == nil {
		g.nativeCommandScene = table
	} else if g.loadErr == "" {
		g.loadErr = "native command scene: " + e.Error()
	}
	g.initializeEquipmentBases(g.st)
	g.font = loadFont()
	// 狀態欄名字專用整數尺寸 face(scale 1.0 繪製,避免非整數縮放模糊);orig 名墨高 13px→face 28
	g.fontNm = loadFontSized(28)
	g.applyFontScale(g.fontScale)
	for k := 0; k < 10; k++ { // 原版數字 cell(LMI1 #31-40)
		if raw, e := os.ReadFile(assetPath(fmt.Sprintf("assets/ui/digit_%d.png", k))); e == nil {
			if im, _, e2 := image.Decode(bytes.NewReader(raw)); e2 == nil {
				g.digits[k] = ebiten.NewImageFromImage(im)
			}
		}
	}
	g.gold = 0 // 普通 START 戰況資訊為零；92 保存原版畫面，移除早期猜測的 1000。
	seed := time.Now().UnixNano()
	if v, e := strconv.ParseInt(os.Getenv("FD2_SEED"), 10, 64); e == nil {
		seed = v
	}
	g.rng = rand.New(rand.NewSource(seed))
	if bank, e := loadSFX(); e != nil {
		if g.loadErr == "" {
			g.loadErr = "separated UI sounds: " + e.Error()
		}
	} else {
		g.sfx = bank
	}
	if banks, e := loadSeparatedCommandSoundBanks(); e != nil {
		if g.loadErr == "" {
			g.loadErr = "separated command sounds: " + e.Error()
		}
	} else {
		g.installSeparatedCommandSounds(banks)
	}
	// 戰鬥音效:揮擊/命中/陣亡三段(真素材;attack_id→池 精確對照 doc36 未 RE,故命中/陣亡池為近似選擇)
	g.sfxSwing = loadWav("assets/sfx/battle_48_00.wav")  // 揮擊(池 sub0,七池共用)
	g.sfxImpact = loadWav("assets/sfx/battle_64_00.wav") // 命中(最短最尖池)
	// FDMUS_018 的已閉合用途是 boot／標題，不在此猜測戰場或商店曲目。
	if os.Getenv("FD2_TITLE") == "1" || (g.shotPath == "" && os.Getenv("FD2_TITLE") != "0") { // 開頭動畫+主選單(headless 截圖預設跳過)
		ta, err := loadTitleAssets()
		if err != nil {
			g.loadErr = err.Error()
			g.startupBlocked = true
			return g
		}
		g.titleAssets = ta
		if os.Getenv("FD2_NOCUT") == "" {
			g.titlePhase = "cutscene" // 分離 ANI 已在 loadTitleAssets 一次預檢；完整原版排程仍非 E2
		} else {
			g.titlePhase = "scroll" // 明確測試／除錯旗標略過 AFM 過場
			g.scrollY = 535
		}
	}
	if os.Getenv("FD2_SHOT_TITLE_MENU") == "1" {
		if g.shotPath == "" || g.titleAssets == nil {
			g.loadErr = "FD2_SHOT_TITLE_MENU requires FD2_SHOT and loaded title assets"
			return g
		}
		// 有界畫面 oracle：只跳過開場排程，不改正式玩家預設流程。
		g.enterTitleMenu()
		g.titleFlash = 0
	}
	if shotState := os.Getenv("FD2_SHOT_LOAD_STATE"); shotState != "" {
		selection, ok := parseNativeLoadSlotShotState(shotState)
		if !ok || g.shotPath == "" || g.nativeLoadSlotsUI == nil {
			g.loadErr = "FD2_SHOT_LOAD_STATE expects selection 0..3 with native load-slot assets and FD2_SHOT"
			return g
		}
		g.titlePhase = "loadslots"
		g.titleSlotSel = selection
	}
	if cp := os.Getenv("FD2_CAMPAIGN"); cp != "" { // 劇本節點圖模式(doc 19;放最後,story 對白不被開場 Setup 蓋掉)
		if cp == "1" {
			cp = "assets/scenarios/campaign.json"
		}
		if c, err := loadPlayerCampaign(cp); err == nil {
			g.camp = campaign.NewRunner(c)
			if os.Getenv("FD2_SHOT_LATE_PREPARATION") == "1" {
				if err := g.prepareReviewedLatePreparationShot(); err != nil {
					g.loadErr = err.Error()
				}
				return g
			}
			if os.Getenv("FD2_CAMP_CLASS_FIXTURE") != "" {
				// Bounded headless oracle only: construct one native-eligible
				// Lv20+ roster record so xvfb can exercise the church target UI.
				g.partyMembers = map[int]bool{9: true}
				g.partyJoinOrder = []int{9}
				g.partyRoster = map[int]battle.Unit{9: {
					Camp: battle.Own, Name: "悠妮", ClsName: "法師", ClassID: 5,
					Lv: 20, HP: 80, MaxHP: 80, MP: 20, MaxMP: 20,
					AP: 30, DP: 20, DX: 10, MV: 5, HIT: 10, EV: 10,
					Portrait: 9, Fig: 9, BattleFig: 9,
					NativeIdentity: 9, HasNativeIdentity: true,
					MapSelectorKey: 9, HasMapSelectorKey: true, OnField: true,
					Inventory: []int{0x58, 0x5a}, Equipped: []bool{true, false},
					InventorySlots: []int{0x58, 0x5a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff},
				}}
			}
			// Headless post-handler oracle: materialize a named battle node before
			// jumping to its following cutscene. Normal campaign play never sets this
			// variable; it exists so screenshots can exercise the real canonical
			// battle slots instead of bypassing the required runtime context.
			if prep := os.Getenv("FD2_CAMP_PREP_BATTLE"); prep != "" {
				if battleNode, ok := c.Nodes[prep]; ok && battleNode.Type == "battle" {
					if battleNode.Map != "" {
						if err := g.loadMap(battleNode.Map); err != nil {
							g.loadErr = "prep map: " + err.Error()
						}
					}
					g.resetBattle(battleNode.Units, battleNode.Scenario)
					if turn, err := strconv.Atoi(os.Getenv("FD2_CAMP_PREP_TURN")); err == nil && turn > 0 && g.st != nil && g.sc != nil {
						g.st.Turn = turn
						g.sc.Fire(g.st, "on_turn_end", "")
						g.applyScenarioPartyJoins()
					}
					if group, err := strconv.Atoi(os.Getenv("FD2_CAMP_PREP_DEAD_GROUP")); err == nil && g.st != nil {
						for _, unit := range g.st.Units {
							if unit.Group == group {
								unit.HP = 0
							}
						}
					}
				}
			}
			if binding := os.Getenv("FD2_SHOT_PARTY_BINDING"); binding != "" {
				if err := g.materializeShotPartyFromBinding(binding); err != nil {
					g.loadErr = "shot party binding: " + err.Error()
				}
			}
			if n := os.Getenv("FD2_CAMP_NODE"); n != "" { // 驗證鉤子:直接跳指定節點
				if _, ok := c.Nodes[n]; ok {
					g.camp.Cur = n
					g.camp.Flags["found_secret"] = os.Getenv("FD2_CAMP_SECRET") != ""
				}
			}
			g.enterNode()
			// 只在明確的截圖證據模式壓縮既有 cutscene 的等待時間。一般
			// 玩家輸入、正常戰役與存檔永遠不會走這條分支；若任何 beat
			// 或原生 renderer 尚未閉合，保留 loadErr 而停止，不產生假正式畫面。
			if g.shotPath != "" && os.Getenv("FD2_SHOT_FAST_FORWARD") == "1" &&
				g.camp.Cur == "story_ch00_handler" && g.loadErr == "" {
				if err := g.fastForwardShotCampaign(); err != nil {
					g.loadErr = "shot campaign fast-forward: " + err.Error()
				}
			}
		} else {
			g.loadErr = "campaign: " + err.Error()
		}
	}
	return g
}

// endTurn 結束當前回合:觸發 on_turn_end 事件(增援等),回合 +1,清除已行動。
// 回合無上限(doc 27);只由劇本事件決定勝負。
// showBanner 觸發回合橫幅(截圖模式不顯以免擋驗證畫面)。
//
// 節奏由原版契約決定：`sub_1F1CC`／`sub_1F30A` 的每一步都以 `sub_17AA9(1)`
// 等一個 BIOS tick(54.925 毫秒)，兩段之間再走 Watcom `delay()`——敵方回合
// 20 毫秒(`0x1A52F`)、玩家回合 150 毫秒(`0x1A5D9`)。量測與原始指令見
// docs/knowledge-base/105-phase-banner-timing-20260910.md。
const (
	phaseBannerEnemyHoldMillis  = 20
	phaseBannerPlayerHoldMillis = 150
	phaseBannerPlayerText       = "PLAYER PHASE"
	phaseBannerEnemyText        = "ENEMY PHASE"
)

// phaseBannerHoldMillis 回傳中段停留的毫秒數。未知字樣時採敵方回合的 20 毫秒，
// 這是兩者中較短的一個，不會憑空拉長演出。
func phaseBannerHoldMillis(banner string) float64 {
	if banner == phaseBannerPlayerText {
		return phaseBannerPlayerHoldMillis
	}
	return phaseBannerEnemyHoldMillis
}

// phaseBannerTotalMillis 是整段橫幅的原版長度：字樣滑入 7 步、馬賽克 33 步、
// 滑出 5 步，各一個 BIOS tick，加上中段停留。
func phaseBannerTotalMillis(banner string) float64 {
	steps := indexedmap.PhaseBannerSlideInSteps + indexedmap.PhaseBannerSteps +
		indexedmap.PhaseBannerSlideOutSteps
	return float64(steps)*indexedmap.PhaseBannerStepMillis + phaseBannerHoldMillis(banner)
}

// phaseBannerElapsedMillis 是這一段橫幅已經走了多少毫秒。
func (g *Game) phaseBannerElapsedMillis() float64 {
	return float64(phaseBannerFrames(g.banner)-g.bannerT) * 1000 / 60
}

// phaseBannerSlideOffset 回傳字樣相對停住位置的 x 偏移（原版像素），以及字樣
// 這一刻要不要畫。滑入在馬賽克之前、滑出在馬賽克之後，都是每步一個 BIOS tick。
func (g *Game) phaseBannerSlideOffset() (int, bool) {
	if g == nil || g.bannerT <= 0 || g.banner == "" {
		return 0, false
	}
	elapsed := g.phaseBannerElapsedMillis()
	slideIn := float64(indexedmap.PhaseBannerSlideInSteps) * indexedmap.PhaseBannerStepMillis
	if elapsed < slideIn {
		return indexedmap.PhaseBannerSlideInOffset(
			int(elapsed / indexedmap.PhaseBannerStepMillis)), true
	}
	mosaic := float64(indexedmap.PhaseBannerSteps)*indexedmap.PhaseBannerStepMillis +
		phaseBannerHoldMillis(g.banner)
	if elapsed < slideIn+mosaic {
		return 0, true
	}
	return indexedmap.PhaseBannerSlideOutOffset(
		int((elapsed - slideIn - mosaic) / indexedmap.PhaseBannerStepMillis)), true
}

// phaseBannerFrames 把原版長度換成 60 Hz 的重製端幀數(無條件進位，寧可多留一
// 幀也不提前收掉最後一步)。
func phaseBannerFrames(banner string) int {
	return int(math.Ceil(phaseBannerTotalMillis(banner) * 60 / 1000))
}

// 橫幅字樣的原版來源：FDOTHER #5 的 LMI1 cell。`sub_1F1CC` 由 `[0x53A81]`
// （`0x25CE5` 以 `sub_111BA("FDOTHER.DAT", …, 5)` 載入）取三格——`0x50` PLAYER、
// `0x51` PHASE、`0x52` ENEMY——再用 `sub_15F0E` 畫成兩塊。
//
// 兩塊的座標寫在 `sub_1F42D`（0x1F43F 起）：第一塊 x ＝ `0x55 − 參數`，第二塊
// （固定 `0x51` PHASE）x ＝ `參數 + 0xA5`，兩塊 y 都是 `0x52`。**兩塊是相向
// 移動的**——參數由 100 遞減到 0，第一塊由左往右、第二塊由右往左，在中間會合。
// 那組座標是離屏緩衝區的（`sub_11EB0` 之後整塊複製到 VGA 的 `0xA0504`，也就是
// (4,4)），換算成 VGA 就是停住時的 (0x59,0x56) 與 (0xA9,0x56)。
//
// 索引 0 是透明：字身用 2..9（落在 DAC 暗化不動的 0x00..0x0F），左下的投影
// 陰影用 0xFE。所以走 BlitAtClipped 的透明語意，不是 BlitOpaqueAt。
const (
	phaseBannerGlyphPlayer  = 0x50
	phaseBannerGlyphPhase   = 0x51
	phaseBannerGlyphEnemy   = 0x52
	phaseBannerGlyphFirstX  = 0x59
	phaseBannerGlyphSecondX = 0xA9
	phaseBannerGlyphY       = 0x56
)

// blitPhaseBannerGlyphs 把兩塊原版字樣畫進索引畫面，回傳是否畫成。缺分離素材時
// 回 false，由 drawPhaseBanner 用重製端字型頂著——那是可玩性的後備，不是原版
// 版面。
func (g *Game) blitPhaseBannerGlyphs(dst []byte, offset int) bool {
	assets := g.nativeMapAssets
	if assets == nil || len(assets.CommandHealDigits) <= phaseBannerGlyphEnemy {
		return false
	}
	first := phaseBannerGlyphEnemy
	if g.banner == phaseBannerPlayerText {
		first = phaseBannerGlyphPlayer
	}
	// offset 是第一塊的偏移（負值＝還在左邊畫面外），第二塊取相反數往右退。
	return blitPhaseBannerGlyph(dst, assets.CommandHealDigits[first],
		phaseBannerGlyphFirstX+offset) &&
		blitPhaseBannerGlyph(dst, assets.CommandHealDigits[phaseBannerGlyphPhase],
			phaseBannerGlyphSecondX-offset)
}

// blitPhaseBannerGlyph 把一格字模畫在索引畫面的 y ＝ phaseBannerGlyphY 上，
// **裁在 0x11EB0 的搬運窗格內**。
//
// 原版把字樣畫進離屏緩衝區，再由 `sub_11EB0` 把 312×192 搬到 VGA 的 (4,4)；
// 超出窗格的部分不會出現在畫面上。滑入第一步的 `ENEMY` 落在 x ＝ −11，若照著
// 整幀去畫就會多畫到左邊那四欄黑邊——原版那四欄留著先前的內容。
func blitPhaseBannerGlyph(dst []byte, cell fdother.LMI1Entry, x int) bool {
	if cell.Width <= 0 || cell.Height <= 0 || len(cell.Pixels) != cell.Width*cell.Height {
		return false
	}
	for row := 0; row < cell.Height; row++ {
		y := phaseBannerGlyphY + row
		if y < indexedmap.NativeMapViewportY0 || y > indexedmap.NativeMapViewportY1 {
			continue
		}
		for col := 0; col < cell.Width; col++ {
			dx := x + col
			if dx < indexedmap.NativeMapViewportX0 || dx > indexedmap.NativeMapViewportX1 {
				continue
			}
			// 索引 0 是透明；字身 2..9 落在 DAC 暗化不動的 0x00..0x0F。
			if v := cell.Pixels[row*cell.Width+col]; v != 0 {
				dst[y*320+dx] = v
			}
		}
	}
	return true
}

// phaseBannerGlyphsAvailable 回報這一輪橫幅會不會用原版字樣。
func (g *Game) phaseBannerGlyphsAvailable() bool {
	return g.nativeMapAssets != nil &&
		len(g.nativeMapAssets.CommandHealDigits) > phaseBannerGlyphEnemy
}

func (g *Game) showBanner(s string) {
	if g.shotPath != "" {
		return
	}
	g.banner, g.bannerT = s, phaseBannerFrames(s)
	// 原版在 `sub_1F1CC` 開頭 memcpy(0xA0000) 保存整幀，之後整段不重繪；快照
	// 在橫幅第一次繪製時取，那時的 nativeMapVGA 才是玩家看到的那一張。
	g.bannerFrame = nil
}

// phaseBannerStep 回傳目前的馬賽克步驟；沒有橫幅時回 -1。
//
// 三段對應原版的三段：進場 16 步、中段 `delay()`(畫面停在進場最後一步)、
// 退場 17 步。
func (g *Game) phaseBannerStep() int {
	if g == nil || g.bannerT <= 0 || g.banner == "" {
		return -1
	}
	// 馬賽克夾在字樣滑入與滑出之間，滑動那兩段畫的是正常地圖。
	slideIn := float64(indexedmap.PhaseBannerSlideInSteps) * indexedmap.PhaseBannerStepMillis
	elapsed := g.phaseBannerElapsedMillis() - slideIn
	if elapsed < 0 {
		return -1
	}
	enterMillis := indexedmap.PhaseBannerEnterSteps * indexedmap.PhaseBannerStepMillis
	hold := phaseBannerHoldMillis(g.banner)
	mosaic := float64(indexedmap.PhaseBannerSteps)*indexedmap.PhaseBannerStepMillis + hold
	if elapsed >= mosaic {
		return -1
	}
	var step int
	switch {
	case elapsed < enterMillis:
		step = int(elapsed / indexedmap.PhaseBannerStepMillis)
	case elapsed < enterMillis+hold:
		step = indexedmap.PhaseBannerEnterSteps - 1
	default:
		step = indexedmap.PhaseBannerEnterSteps +
			int((elapsed-enterMillis-hold)/indexedmap.PhaseBannerStepMillis)
	}
	if step < 0 {
		step = 0
	}
	if step >= indexedmap.PhaseBannerSteps {
		step = indexedmap.PhaseBannerSteps - 1
	}
	return step
}

// drawPhaseBanner 是回合字樣的**後備路徑**：拿得到 FDOTHER #5 的三格字模時，
// 字樣已經由 blitPhaseBannerGlyphs 畫進索引畫面，這裡直接讓開；只有分離素材
// 缺件時才用重製端字型頂著，那時的字寬與落點都不是原版版面。
//
// 原版整段期間不重繪地圖，畫面變化來自對進場時那張快照重算的馬賽克，以及每步
// 套在 DAC 上的減量(`sub_11D40`，只動索引 0x10..0xFF，所以字樣不變暗)。馬賽克
// 前後另有字樣滑入 7 步與滑出 5 步(`sub_1F42D`)，每步同樣等一個 BIOS tick，
// 偏移就是那七／五個參數(見 indexedmap 的 PhaseBannerSlideInOffset／
// PhaseBannerSlideOutOffset；兩塊是相向移動的)。
// 見 docs/knowledge-base/105-phase-banner-timing-20260910.md。
//
// 落點與相向滑動來自 `sub_1F42D` 的 `0x55 − 參數` 與 `參數 + 0xA5`，並由原版
// 逐幀畫面逐像素比對確認(滑入 7 步、停留 33 步、滑出 5 步全中，收據
// docs/data/ui-traces/fd2-phase-banner-glyph-parity-20260910.json)。
func (g *Game) drawPhaseBanner(screen *ebiten.Image) {
	if g.bannerT <= 0 || g.banner == "" || g.font == nil {
		return
	}
	if g.phaseBannerGlyphsAvailable() {
		// 原版字樣已經畫進索引畫面了，不要再疊一層自訂字型。
		return
	}
	offset, visible := g.phaseBannerSlideOffset()
	if !visible {
		return
	}
	w := g.font.Width(g.banner, 2.2)
	c := color.RGBA{0xff, 0xc8, 0x50, 0xff}
	// 原版座標是 320 寬，重製端的邏輯畫布是它的兩倍。
	x := (float64(logicalW)-w)/2 + float64(offset*logicalW/320)
	g.font.Draw(screen, g.banner, x, float64(logicalH)/2-24, 2.2, c)
}

// drawUnitHUD 是 native full-frame admission 失敗時的 playable fallback，
// 復用 full-screen battle panel 的 FDOTHER#5 LMI1 #22 frame。ch01 production
// path 已由 ComposeNativeFrame 接入完整 0x1acf3 HUD；本函式不可再用來描述
// native HUD 的完成度。AP/DP/MV 素材也未證實屬於 #22，故 fallback 仍以文字補列。
func (g *Game) drawUnitHUD(screen *ebiten.Image, u *battle.Unit) {
	nm := u.Name
	if nm == "" {
		nm = u.ClsName
	}
	const bh = 84.0 // 149×42 原生 ×2
	bx, by := 6.0, float64(logicalH)-bh-6-20
	g.drawBattlePanel(screen, bx, by, nm, u.Lv, u.HP, u.MaxHP, u.MP, u.MaxMP)
	g.font.Draw(screen, fmt.Sprintf("AP %d  DP %d  MV %d", u.AP, u.DP, u.MV), bx+8, by+bh+2, 0.9, color.RGBA{0xc8, 0xe0, 0xff, 0xff})
}

// drawNativeMapHUD presents the proven indexed 0x1acf3 panel/terrain/AP/DP
// subpasses at the native 320x200 surface. It returns false on any missing or
// unverified raw input, preserving the legacy approximation without partial
// drawing. Raw gates/anchor and optional unit/HP must all come from the
// materialized battle runtime; this function never hardcodes native globals.
func (g *Game) nativeMapHUDInput() (indexedmap.NativeMapHUDInput, bool) {
	a := g.nativeMapAssets
	if !nativeMapAssetsAvailable(a) || g.m == nil || g.st == nil ||
		!g.st.HasNativeMapHUDState || !g.st.HasNativeMapCycleState || g.st.NativeMapSelectorCache == nil ||
		g.curX < 0 || g.curY < 0 || g.curX >= g.m.W || g.curY >= g.m.H {
		g.nativeMapHUDInputReason = "資產、HUD／cycle 狀態、selector cache 或游標界線其一不成立"
		return indexedmap.NativeMapHUDInput{}, false
	}
	var tile int
	if g.st.HasNativeMapEventGrid {
		var ok bool
		tile, ok = g.st.NativeMapTileAt(g.curX, g.curY)
		if !ok {
			g.nativeMapHUDInputReason = "原生可變地圖緩衝損壞"
			return indexedmap.NativeMapHUDInput{}, false
		}
	} else {
		index := g.curY*g.m.W + g.curX
		if index >= len(g.m.Tiles) {
			g.nativeMapHUDInputReason = "初始地圖圖塊資料不足"
			return indexedmap.NativeMapHUDInput{}, false
		}
		tile = g.m.Tiles[index]
	}
	if tile < 0 || tile >= len(a.Controls)/4 || tile > 0x3ff {
		g.nativeMapHUDInputReason = fmt.Sprintf("terrain descriptor %d outside 0..%d", tile, len(a.Controls)/4-1)
		return indexedmap.NativeMapHUDInput{}, false
	}
	control := a.Controls[tile*4+1]
	rawHUD := g.st.NativeMapHUDState
	in := indexedmap.NativeMapHUDInput{
		DisplayGateA: rawHUD.DisplayGateA != 0,
		DisplayGateB: rawHUD.DisplayGateB != 0,
		AnchorX:      rawHUD.AnchorX, TerrainDescriptor: tile, TerrainControl: control,
	}
	// 與 BlitNativeMapHUD 的原版顯示閘門一致；故事隱藏 HUD 時不消費
	// 游標下角色的血量／職業資料，不能因此拒絕整張背景。
	if !in.DisplayGateA || !in.DisplayGateB {
		return in, true
	}
	if u := g.st.UnitAt(g.curX, g.curY); u != nil {
		if !u.HasMapSelectorSlot || !u.HasBattleFig || u.BattleFig < 0 || u.BattleFig > 0xff ||
			!u.HasNativeRecordRace || !u.HasNativeRecordByte6 ||
			!u.HasNativeRecordWord42 || u.HP < 0 || u.HP > 0xffff {
			g.nativeMapHUDInputReason = fmt.Sprintf(
				"游標下單位缺少 raw 出處：slot=%v fig=%v(%d) race=%v byte6=%v word42=%v hp=%d",
				u.HasMapSelectorSlot, u.HasBattleFig, u.BattleFig,
				u.HasNativeRecordRace, u.HasNativeRecordByte6, u.HasNativeRecordWord42, u.HP,
			)
			return indexedmap.NativeMapHUDInput{}, false
		}
		if indexedmap.NativeMapHUDOptionalUnitEligible(
			byte(u.BattleFig), u.NativeRecordRace, u.NativeRecordByte6,
		) {
			in.OptionalUnit = &indexedmap.NativeMapHUDOptionalUnit{
				SelectorSlot: u.MapSelectorSlot,
				RawState:     g.st.NativeMapCycleState.Idle,
				Current:      uint16(u.HP),
				Maximum:      u.NativeRecordWord42,
			}
		}
	}
	return in, true
}

func (g *Game) drawNativeMapHUD(screen *ebiten.Image) bool {
	a := g.nativeMapAssets
	in, ok := g.nativeMapHUDInput()
	if !ok {
		return false
	}
	frame := make([]byte, fdicon.NativeMapStride*200)
	if err := indexedmap.BlitNativeMapHUD(a.Frames, a.Terrain, a.Units, g.st.NativeMapSelectorCache, frame, in); err != nil {
		return false
	}
	overlayPalette := append(color.Palette(nil), a.Palette...)
	r, green, b, _ := overlayPalette[0].RGBA()
	overlayPalette[0] = color.NRGBA{
		R: uint8(r >> 8), G: uint8(green >> 8), B: uint8(b >> 8), A: 0,
	}
	img := image.NewPaletted(image.Rect(0, 0, 320, 200), overlayPalette)
	for y := 0; y < 200; y++ {
		copy(img.Pix[y*img.Stride:y*img.Stride+320], frame[y*fdicon.NativeMapStride:y*fdicon.NativeMapStride+320])
	}
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Scale(2, 2)
	screen.DrawImage(ebiten.NewImageFromImage(img), op)
	return true
}

// drawNativeMapFrame is the production 0x11cac bridge for the currently
// materialized neutral tactical state. It composes terrain, range, units,
// foreground and HUD atomically, then presents the corrected 312x192 viewport
// at VGA (4,4) on a 320x200 paletted surface.
func (g *Game) drawNativeMapFrame(screen *ebiten.Image) bool {
	if err := g.composeNativeMapFrame(); err != nil {
		return false
	}
	img, ok := g.nativeMapFrameImage()
	if !ok {
		return false
	}
	op := &ebiten.DrawImageOptions{}
	op.GeoM.Scale(2, 2)
	screen.DrawImage(ebiten.NewImageFromImage(img), op)
	g.nativeInterfaceHUDVisible = g.nativeInterfaceHUD != nil
	g.nativeMapPresented = true
	return true
}

// nativeMapFrameImage 把已組好的 nativeMapVGA 配上當前 DAC，再依橫幅狀態
// （bannerT）疊上馬賽克與字樣，回傳玩家看到的 320×200 索引畫面。重播測試
// 也走這裡取橫幅期間的畫面。
func (g *Game) nativeMapFrameImage() (*image.Paletted, bool) {
	a := g.nativeMapAssets
	if a == nil || len(g.nativeMapVGA) < indexedmap.NativeMapVGASize {
		return nil, false
	}
	palette := a.Palette
	if len(g.nativeMapDAC) == 256*3 {
		if current, err := fdother.VGAPaletteFromDAC(g.nativeMapDAC); err == nil {
			palette = current
		}
	}
	// 回合橫幅期間，原版在 `sub_1F1CC` 開頭 memcpy 整幀螢幕，之後整段不重繪，
	// 每一步都對那張快照重算馬賽克再整幀寫回。這裡照同一個模型：第一次繪製
	// 時凍結一份，之後只從它取樣，不再跟著當前畫面走。
	step := g.phaseBannerStep()
	// 原版在 `sub_1F1CC` 一進來就 memcpy 螢幕，那是**字樣滑入之前**；滑入期間
	// 地圖本身不重繪，所以在橫幅一開始就凍結與原版等價。
	if g.bannerT > 0 && g.banner != "" && g.bannerFrame == nil &&
		len(g.nativeMapVGA) >= indexedmap.NativeMapVGASize {
		g.bannerFrame = append([]byte(nil), g.nativeMapVGA...)
	}
	// 每一步另外把 DAC 索引 0x10..0xFF 減去「方塊邊長 − 1」(`sub_11D40`)，
	// 索引 0x00..0x0F 不動，所以字樣不隨地圖變暗。
	if step >= 0 {
		if level := indexedmap.PhaseBannerDim(step); level > 0 &&
			len(g.nativeMapDAC) == 256*3 && a != nil && len(a.PaletteDAC) == 256*3 {
			dimmed := append([]byte(nil), g.nativeMapDAC...)
			if err := fdother.ApplyVGAPaletteSubtraction(
				dimmed, a.PaletteDAC,
				indexedmap.PhaseBannerDimFirstIndex, indexedmap.PhaseBannerDimLastIndex,
				level,
			); err == nil {
				if current, err := fdother.VGAPaletteFromDAC(dimmed); err == nil {
					palette = current
				}
			}
		}
	}
	img := image.NewPaletted(image.Rect(0, 0, 320, 200), palette)
	copy(img.Pix, g.nativeMapVGA)
	if step >= 0 {
		src := g.bannerFrame
		if len(src) < indexedmap.NativeMapVGASize {
			src = g.nativeMapVGA
		}
		if err := indexedmap.MosaicNativeMapViewport(
			img.Pix, src, indexedmap.PhaseBannerBlock(step),
		); err != nil {
			return nil, false
		}
	}
	// 字樣疊在馬賽克之後，與原版同序（`sub_4E809` 之後才 `sub_15F0E`）。
	if offset, visible := g.phaseBannerSlideOffset(); visible {
		g.blitPhaseBannerGlyphs(img.Pix, offset)
	}
	return img, true
}

func (g *Game) composeNativeMapFrame() error {
	return g.composeNativeMapFrameForActionBackground(false)
}

// composeNativeMapFrameForActionBackground 的 closedAction 投影只供 0x190AC
// 取寶提示底圖；依 17643 的背景恢復與 seq3820 的同狀態畫面，保留原始
// selector，省略互動 range／selection。契約見 SDD #53，不能套用其他對話。
func (g *Game) composeNativeMapFrameForActionBackground(closedAction bool) error {
	return g.composeNativeMapFrameForCaller(closedAction, true)
}

// 正常物理返回呼叫11CAC(1)，只略過4DFCC；其他地圖層及時鐘照常。
// 契約見physical_return_palette_spec，不用closedAction省略range／selection。
func (g *Game) composeNativeMapFrameForPhysicalReturn() error {
	return g.composeNativeMapFrameForCaller(false, false)
}

func (g *Game) composeNativeMapFrameForCaller(closedAction, updateSteadyPalette bool) error {
	now := g.gameNow()
	if g != nil && g.nativeMapFrozenNow != nil {
		now = g.nativeMapFrozenNow()
	}
	if g != nil && (g.shotPath != "" || g.shotSeries != "") && os.Getenv("FD2_SHOT_DETERMINISTIC") == "1" {
		// 截圖證據只取固定 60 Hz 虛擬時鐘；一般玩家仍使用實際 BIOS
		// 時鐘。這避免 Xvfb 排程差異把同一狀態存成不同動畫幀。
		now = time.Unix(0, int64(g.frame)*int64(time.Second/60))
	}
	return g.composeNativeMapFrameAtWithPaletteCycle(now, closedAction, updateSteadyPalette)
}

// composeNativeMapFrameAt owns one complete 0x11CAC-style transaction:
// sample the BIOS low word, advance all frame-local timing state, build the
// indexed frame, and publish both timing and pixels only after every preflight
// succeeds. The explicit time argument keeps CONTINUE redraw tests
// deterministic.
func (g *Game) composeNativeMapFrameAt(now time.Time) error {
	return g.composeNativeMapFrameAtForActionBackground(now, false)
}

func (g *Game) composeNativeMapFrameAtForActionBackground(now time.Time, closedAction bool) error {
	return g.composeNativeMapFrameAtWithPaletteCycle(now, closedAction, true)
}

func (g *Game) composeNativeMapFrameAtWithPaletteCycle(now time.Time, closedAction, updateSteadyPalette bool) error {
	a := g.nativeMapAssets
	if g.st == nil {
		return errors.New("native map frame: battle state is unavailable")
	}
	hud, ok := g.nativeMapHUDInput()
	if !ok {
		return fmt.Errorf(
			"native map frame: HUD input unavailable（%s；assets=%v hud=%v cycle=%v selector_cache=%v cursor=(%d,%d) map=%v）",
			g.nativeMapHUDInputReason,
			nativeMapAssetsAvailable(a), g.st.HasNativeMapHUDState, g.st.HasNativeMapCycleState,
			g.st.NativeMapSelectorCache != nil, g.curX, g.curY, g.m != nil,
		)
	}
	if !g.st.HasNativeMapRangeModeState ||
		g.st.NativeMapRangeMode < 0 || g.st.NativeMapRangeMode > 5 {
		return fmt.Errorf("native map frame: drawable selector state unavailable（has=%v mode=%d）",
			g.st.HasNativeMapRangeModeState, g.st.NativeMapRangeMode)
	}
	candidateState := *g.st
	candidateClock := g.nativeMapClock
	candidateGame := Game{st: &candidateState, nativeMapClock: candidateClock}
	if !candidateGame.advanceNativeMapClock(now) {
		return errors.New("native map frame: timing state unavailable")
	}
	rawTick, ok := candidateGame.nativeMapClock.Current()
	if !ok {
		return errors.New("native map frame: auxiliary timing unavailable")
	}
	auxPhase := rawTick % 16
	if auxPhase < 0 {
		auxPhase += 16
	}
	if g.nativeChapterAuxPhaseOverride != nil {
		auxPhase = *g.nativeChapterAuxPhaseOverride & 15
	}
	currentDAC := g.nativeMapDAC
	if len(currentDAC) == 0 && nativeMapAssetsAvailable(a) {
		// loadMap normally owns this initialization. Direct compositor owners
		// may materialize the same complete original bundle without passing
		// through loadMap; the immutable bundled baseline is the only safe
		// equivalent initial DAC, not a synthesized palette.
		currentDAC = a.PaletteDAC
	}
	if len(currentDAC) != 256*3 {
		return errors.New("native map frame: current DAC unavailable")
	}
	candidateDAC := append([]byte(nil), currentDAC...)
	candidatePalettePhase, candidatePaletteTick := g.nativeFDOTHERPalettePhase, g.nativeFDOTHERPaletteTick
	if updateSteadyPalette {
		var err error
		candidatePalettePhase, candidatePaletteTick, _, err = fdother.AdvanceNativeDACPaletteCycleE0EF(
			candidateDAC, candidatePalettePhase, candidatePaletteTick, rawTick,
		)
		if err != nil {
			return fmt.Errorf("native map frame: steady DAC cycle: %w", err)
		}
	}
	// 1297D先於1ACF3；預檢的HUD圖示需讀本次candidate idle。
	// 複製optional值，保留前置快照與失敗交易的原子性。契約見physical_map_hud_cycle_spec。
	if hud.OptionalUnit != nil {
		candidateHUDUnit := *hud.OptionalUnit
		candidateHUDUnit.RawState = candidateState.NativeMapCycleState.Idle
		hud.OptionalUnit = &candidateHUDUnit
	}
	in, err := buildNativeMapFrameInput(
		a, g.m, &candidateState, nativeMapFrameRuntime{HUD: hud, ChapterAuxPhase: auxPhase},
	)
	if err != nil {
		return err
	}
	if closedAction {
		in.Frame.RangeMode = 0
	} else if overlay, err := g.nativeMapSelectionOverlay(&candidateState); err != nil {
		return err
	} else if overlay != nil {
		in.Frame.SelectionOverlay = overlay
		if g.ring {
			// 指令環貼在走行結束時的畫面上，0x1741C 的迴圈不再進 0x122DC：畫面上
			// 沒有游標白框（第四章 r9 seq 208 收據），只有四張圖示。
			in.Frame.RangeMode = 0
		}
	}
	if g.ring && g.usesModernBattleActionIcons() {
		in.Frame.SelectionOverlay = nil
		in.Frame.RangeMode = 0
	}
	stage, err := g.prepareNativeCh23SteadyStage(rawTick)
	if err != nil {
		return fmt.Errorf("native map frame: ch23 staging: %w", err)
	}
	work, vga := g.nativeMapWork, g.nativeMapVGA
	if len(work) != indexedmap.NativeUnitPresentWorkSize {
		work = make([]byte, indexedmap.NativeUnitPresentWorkSize)
	}
	if len(vga) != indexedmap.NativeMapVGASize {
		vga = make([]byte, indexedmap.NativeMapVGASize)
	}
	if stage != nil || g.modernHDMapComposing {
		work = append([]byte(nil), work...)
		vga = append([]byte(nil), vga...)
	}
	if stage != nil {
		if err := indexedmap.SeedNativeCh23Staging(work, stage.staging); err != nil {
			return err
		}
	}
	// 走行中的重繪是另一條路徑，不是整幀排程關掉幾層：原版每一幀只進地形、
	// 單位與前景，完全不進 0x11CAC、0x122DC 與 0x1AD72，所以畫面上沒有游標
	// 白框也沒有左下 HUD 面板。收據見
	// docs/knowledge-base/99-move-confirm-cursor-20260909.md。
	// 回合橫幅期間也是同一種畫面：0x1A30B 在 0x1F1CC 之前用 0x11EB0 把離屏地圖
	// 緩衝區（地形、單位、前景）整塊搬到 VGA (4,4)，蓋掉左下 HUD；游標白框也不
	// 在裡面（第四章 r9 收據 seq 636／913：全員行動完自動換手，橫幅下沒有白框
	// 與地形面板）。橫幅本身對這張快照做馬賽克，之後不重繪。
	if unitY, motion, ok := g.nativeCh12UpWalkFrame(); ok {
		if err := indexedmap.ComposeNativeUpStepFrame(work, vga, in.Frame, unitY, motion); err != nil {
			return err
		}
	} else if g.walk != nil || g.bannerT > 0 {
		if err := indexedmap.ComposeNativeStepFrame(work, vga, in.Frame); err != nil {
			return err
		}
	} else if err := indexedmap.ComposeNativeFrame(work, vga, in); err != nil {
		return err
	}
	var modernFrame *modernHDMapFrame
	var modernHUDArt *modernHDMapHUDArt
	if g.modernHDMapComposing {
		seed := g.modernHDMapTerrain
		if g.modernHDMapTerrainAssets != a || g.modernHDMapTerrainState != g.st || len(seed) != indexedmap.NativeUnitPresentWorkSize {
			seed = make([]byte, indexedmap.NativeUnitPresentWorkSize)
		}
		stageForHD := stage
		if stageForHD == nil && a.MapIndex == 23 {
			stageForHD = g.nativeCh23State
		}
		if stageForHD != nil {
			seed = append([]byte(nil), seed...)
			if err := indexedmap.SeedNativeCh23Staging(seed, stageForHD.staging); err != nil {
				return err
			}
		}
		palette, err := fdother.VGAPaletteFromDAC(candidateDAC)
		if err != nil {
			return err
		}
		view := *g
		view.nativeCh23State = stageForHD
		modernFrame, err = view.prepareModernHDMapFrameStageLayout(in, seed, palette, false, -1, stageForHD)
		if err != nil {
			return err
		}
		modernHUDArt = view.modernHDMapHUDArt
	}
	var interfaceHUD *modernHDMapHUDPanel
	if g.modernStoryPortraits == nil && g.modernHDInterfaceEnabled() && g.font != nil && g.walk == nil && g.bannerT <= 0 {
		palette, err := fdother.VGAPaletteFromDAC(candidateDAC)
		if err != nil {
			return err
		}
		interfaceHUD, err = g.prepareModernHDMapHUDPanel(in, palette)
		if err != nil {
			return err
		}
	}
	if stage != nil {
		g.nativeCh23State = stage
	}
	g.nativeInterfaceHUD = interfaceHUD
	g.nativeMapWork, g.nativeMapVGA = work, vga
	g.nativeMapFrameSource = nil
	if _, _, walkingUp := g.nativeCh12UpWalkFrame(); !walkingUp && g.walk == nil && g.bannerT <= 0 {
		published := in
		g.nativeMapFrameSource = &published
	}
	*g.st = candidateState
	g.nativeMapClock = candidateGame.nativeMapClock
	g.nativeMapDAC = candidateDAC
	g.nativeFDOTHERPalettePhase = candidatePalettePhase
	g.nativeFDOTHERPaletteTick = candidatePaletteTick
	if modernFrame != nil {
		g.modernHDMapFrame = modernFrame
		g.modernHDMapHUDArt = modernHUDArt
		g.modernHDMapTerrain = modernFrame.TerrainSeed
		g.modernHDMapTerrainAssets = a
		g.modernHDMapTerrainState = g.st
	}
	return nil
}

// endTurn 是 0x1A30B 的入口（系統選單 END／YES、全員行動完的 0x13565、全軍移動收尾
// 都走這裡）。原版順序：selector 1 回合事件（0x1A813(1)）→ selector 1 暫時狀態
// → 友軍 AI → selector 0 回合事件 → selector 0 暫時狀態 → 敵方 AI → 回合數加一。
// 可編輯的回合事件依 NativeTurnPhaseSelector 插在對應位置；沒有 selector 的手寫
// 事件仍留在敵方回合之後（finishTurn）。
func (g *Game) endTurn() {
	if g.st == nil || g.result != "" || g.aiBusy || g.nativeEndTurnRecovery != nil || g.nativeTurnStaging != nil || g.battleEvent != nil || g.nativePalettePulse != nil {
		return
	}
	if g.st.HasNativeRuntimeUnitProjection || g.st.HasNativeMapViewState {
		if err := g.beginNativeEndTurnRecovery(func() {
			g.runEditableTurnEvents(1, g.endTurnAfterSelector1Events)
		}); err != nil {
			g.loadErr = err.Error()
		}
		return
	}
	// 兩條 END 路徑（系統選單 0x1726B、全員行動完 0x135B4）進 0x1A30B 之前都把 HUD
	// 顯示閘門 B [0x51AAC] 寫 0，返回後寫 1：整個換手、敵方回合到 PLAYER PHASE 橫幅
	// 都不畫小窗，0x1ACF3 的 anchor 分支也不跑。
	if g.st.HasNativeMapHUDState {
		g.st.NativeMapHUDState.DisplayGateB = 0
	}
	// 沒有正式原版 runtime/view 的舊可編輯劇本保留同步數值路徑。
	for _, rec := range g.st.ApplyNativeEndTurnRecovery() {
		if os.Getenv("FD2_SHOT_AI") != "" {
			log.Printf("END recovery: %s(%d,%d) hp %d→%d", rec.Unit.ClsName, rec.Unit.X, rec.Unit.Y, rec.Before, rec.After)
		}
	}
	g.runEditableTurnEvents(1, g.endTurnAfterSelector1Events)
}

func (g *Game) endTurnAfterSelector1Events() {
	started, err := g.startNativeRawCamp0TurnEvents()
	if err != nil {
		g.loadErr = "native raw camp0 phase: " + err.Error()
		return
	}
	if started {
		return
	}
	// 0x1A30B：selector 1 回合事件 → sub_1A866(1) → 友軍 AI（0x1D80B）→ 橫幅 → 0x13536 →
	// selector 0 回合事件 → sub_1A866(0) → 敵軍兩遍。selector 0 的掃描在 aiStep 的橫幅之後
	// 才跑（aiPhaseSelector0SweepPending），不和 selector 1 併在友軍 AI 之前。
	if g.nativeTransientSweepAvailable() {
		if err := g.beginNativeTransientPhases([]byte{1}, g.beginEnemyPhaseAfterTurnEvents); err != nil {
			g.loadErr = err.Error()
		}
		return
	}
	g.beginEnemyPhaseAfterTurnEvents()
}

// nativeTransientSweepAvailable：sub_1A866 的掃描只在名冊每筆都有 raw +5／+6 出處時
// 跑（原版名冊或 saved runtime 投影）；沒有 raw 出處的舊可編輯劇本沒有 +0x22..+0x27，
// 跳過。第六章 r4 收據：敵方法師的強化 +0x22 每回合 −1、歸零後才會再被 0x1598A
// 的指令 17 評分選中，不遞減就永遠不再施放。
func (g *Game) nativeTransientSweepAvailable() bool {
	if g == nil || g.st == nil || len(g.st.Units) == 0 {
		return false
	}
	if g.st.HasNativeRuntimeUnitProjection {
		return true
	}
	for _, unit := range g.st.Units {
		if unit == nil || !unit.HasNativeRecordByte5 || !unit.HasNativeRecordByte6 {
			return false
		}
	}
	return true
}

// beginEnemyPhaseAfterTurnEvents 進敵方回合。0x1A30B 的順序是橫幅（0x1A3A2）→
// 0x13536 清已行動 → 0x1A813(0) 的 selector 0 回合事件 → 0x1D8BA 敵方 AI，所以
// selector 0 的事件（第五章第 3 回合的 event 14：AI 模式改寫＋對白）要等橫幅播完才跑，
// 由 aiStep 在清 bit7 之後接手；不跑 AI 的截圖模式直接在這裡跑完再收回合。
func (g *Game) beginEnemyPhaseAfterTurnEvents() {
	if g.shotPath != "" && os.Getenv("FD2_SHOT_AI") == "" {
		g.runEditableTurnEvents(0, g.beginEnemyPhase)
		return
	}
	g.beginEnemyPhase()
}

// runEditableTurnEvents 觸發 on_turn_end 裡 phase selector 相符的事件，跑完再 then。
func (g *Game) runEditableTurnEvents(selector int, then func()) {
	if g.sc == nil || g.st == nil {
		then()
		return
	}
	actions := g.sc.TriggerActionsWhere(g.st, "on_turn_end", "", func(e *battle.Event) bool {
		return e.NativeTurnPhaseSelector() == selector
	})
	// 由 control_turn 動態啟用的控制列（第九章事件 30 排的事件 31）同樣由 0x1A813 在這個
	// selector 分派，接在靜態列降成的劇本事件之後。
	for _, event := range g.sc.NativeTurnActionEventsAt(g.st, byte(selector)) {
		actions = append(actions, event.Actions...)
	}
	if len(actions) == 0 {
		then()
		return
	}
	g.startBattleEvent(actions, then)
}

func (g *Game) beginEnemyPhase() {
	if g.st != nil {
		g.st.ResetNativeAIScan()
	}
	if g.shotPath == "" || os.Getenv("FD2_SHOT_AI") != "" { // 截圖模式預設跳 AI;FD2_SHOT_AI=1 強制驗證 AI 行走
		g.aiBusy = true // AI 階段:逐單位行走動畫(Update 內 aiStep 驅動),播完 finishTurn
		// 0x1A30B：友軍 AI（0x1D80B，raw +6==1）在橫幅之前；aiStep 跑完 pass 0 才
		// 進 ENEMY PHASE 橫幅、0x13536、selector 0 事件與敵軍兩遍。
		g.aiAllyPhasePending = true
		return
	}
	g.finishTurn()
}

// startBattleEvent runs ordered scenario actions without borrowing campaign's
// BeatRunner. Immediate state actions execute in-order; pan/delay/dialogue block
// until their visual/input boundary finishes, then resume at the next action.
func (g *Game) startBattleEvent(actions []battle.Action, then func()) {
	if len(actions) == 0 {
		then()
		return
	}
	g.battleEvent = &battleEventRun{actions: actions, index: -1, then: then}
	g.advanceBattleEvent()
}

func (g *Game) finishBattleEventWithError(message string) {
	g.loadErr = "battle event: " + message
	if g.nativeChapterResult != nil {
		g.failNativeChapterResult(message)
	}
	g.battleEvent, g.battleEventDelay, g.camPan = nil, 0, nil
}

func (g *Game) advanceBattleEvent() {
	run := g.battleEvent
	if run == nil {
		return
	}
	for {
		run.index++
		if run.index >= len(run.actions) {
			g.battleEvent = nil
			if run.then != nil {
				run.then()
			}
			return
		}
		action := run.actions[run.index]
		if action.NativeWhen != nil {
			ok, err := action.NativeWhen.Match(g.st)
			if err != nil {
				g.finishBattleEventWithError(err.Error())
				return
			}
			if !ok {
				continue
			}
		}
		if action.Type == "dialogue" && action.NativeDialogueRef != nil {
			if err := g.startNativeEventDialogue(action); err != nil {
				g.finishBattleEventWithError(err.Error())
			}
			return
		}
		switch action.Type {
		case "native_death_op":
			if g.runNativeDeathOp(action) {
				return
			}
			continue
		case "reset_pose":
			if g.st == nil {
				g.finishBattleEventWithError("重設姿態缺少戰場")
				return
			}
			for _, unit := range g.st.Units {
				if unit != nil {
					unit.SetMapPose(0)
				}
			}
			g.battleEventDelay = 1
			return
		case "redraw":
			g.nativeMapVGA = nil
			if err := g.composeNativeMapFrame(); err != nil {
				g.finishBattleEventWithError(err.Error())
				return
			}
			g.battleEventDelay = 1
			return
		case "native_staging_present":
			if action.NativeEventID == nil || *action.NativeEventID != 82 || action.NativeSource == "" {
				g.finishBattleEventWithError("staging 缺少已證實caller")
				return
			}
			if err := g.startNativeBattleStagingPresent(action.NativeStagingPresent, g.advanceBattleEvent); err != nil {
				g.finishBattleEventWithError(err.Error())
			}
			return
		case "native_range_zero", "native_range_one":
			if g.st == nil || action.NativeSource == "" {
				g.finishBattleEventWithError("range 寫入缺少來源")
				return
			}
			value := 0
			if action.Type == "native_range_one" {
				value = 1
			}
			g.st.NativeMapRangeMode, g.st.HasNativeMapRangeModeState = value, true
		case "pan":
			if action.Grid == nil || g.m == nil || g.m.TileW <= 0 || g.m.TileH <= 0 {
				g.finishBattleEventWithError("pan 缺少有效 grid/map")
				return
			}
			g.camPan = &camPanJob{
				fromX: g.camX, fromY: g.camY,
				toX:      float64((*action.Grid)[0] * g.m.TileW),
				toY:      float64((*action.Grid)[1] * g.m.TileH),
				tileStep: true, then: g.advanceBattleEvent,
			}
			return
		case "delay":
			frames := action.Ms * 60 / 1000
			if frames <= 0 {
				frames = 1
			}
			g.battleEventDelay = frames
			return
		case "native_acting":
			if g.st == nil {
				g.finishBattleEventWithError("native acting 缺少 runtime battle state")
				return
			}
			frames, err := g.loadNativeBattleFollowingActing(
				action.NativeActing, len(g.st.Units),
			)
			if err != nil {
				g.finishBattleEventWithError(err.Error())
				return
			}
			g.startNativeBattleFollowingActing(frames, g.advanceBattleEvent)
			return
		default:
			call, isNativeIntro, introErr := nativeBattleIntroCall(action)
			if introErr != nil {
				g.finishBattleEventWithError(introErr.Error())
				return
			}
			if isNativeIntro {
				if err := g.startNativeBattleSpawnIntro(action, call, g.advanceBattleEvent); err != nil {
					g.finishBattleEventWithError(err.Error())
				}
				return
			}
			dialogue, isDialogue, err := g.sc.ExecuteActionChecked(g.st, action)
			if err != nil {
				g.finishBattleEventWithError(err.Error())
				return
			}
			g.applyScenarioPartyJoins()
			if g.loadErr != "" {
				g.finishBattleEventWithError(g.loadErr)
				return
			}
			if isDialogue {
				g.dialog = []battle.DialogLine{dialogue}
				g.dlgPage = 0
				return
			}
		}
	}
}

func (g *Game) stepBattleEventDelay() {
	if g.battleEventDelay <= 0 {
		return
	}
	g.battleEventDelay--
	if g.battleEventDelay == 0 {
		g.advanceBattleEvent()
	}
}

// finishTurn starts the ordered on_turn_end event. Turn/status bookkeeping is
// deferred until the complete visual sequence finishes.
func (g *Game) finishTurn() {
	if g.battleEvent != nil {
		return
	}
	if g.sc != nil {
		// 帶 phase selector 的事件已在 endTurn／敵方 AI 前／下一回合玩家輸入前
		// 各自觸發；這裡只剩沒有 selector 的手寫事件。
		actions := g.sc.TriggerActionsWhere(g.st, "on_turn_end", "", func(e *battle.Event) bool {
			return e.NativeTurnPhaseSelector() == -1
		})
		if len(actions) > 0 {
			g.startBattleEvent(actions, g.completeTurn)
			return
		}
	}
	g.completeTurn()
}

func (g *Game) completeTurn() {
	g.st.Turn++
	// Keep the executable [0x53bef] counter only for states that entered with
	// explicit native provenance; hand-authored tests/legacy states remain
	// unproven (zero) and therefore fail closed for native round predicates.
	if g.st.NativeRoundCounter > 0 {
		g.st.NativeRoundCounter++
	}
	for _, u := range g.st.Units {
		u.Acted = false
		if g.st.HasNativeMapViewState && u.HasNativeRecordByte5 {
			u.NativeRecordByte5 &= 0x7f
		}
		u.TickStatus()             // buff/封咒/中毒/麻痺回合遞減+中毒扣血(doc02 §6.4)
		g.awardDeathReward(u, nil) // poison/status death shares the same once-only reward path
	}
	started, err := g.startNativeRawCamp2TurnEvents(g.completeTurnPlayerPhase)
	if err != nil {
		g.loadErr = "native raw camp2 phase: " + err.Error()
		return
	}
	if started {
		return
	}
	g.completeTurnPlayerPhase()
}

func (g *Game) completeTurnPlayerPhase() {
	// 0x1A78B→0x1A797 passes selector 2 after the phase presentation and
	// immediately before range mode 1/player input. Keep the raw selector;
	// do not substitute normalized Camp.
	if g.nativeTransientSweepAvailable() {
		if err := g.beginNativeTransientPhases([]byte{2}, g.finishNativeTransientPlayerPhase); err != nil {
			g.loadErr = err.Error()
		}
		return
	}
	g.finishNativeTransientPlayerPhase()
}

func (g *Game) finishNativeTransientPlayerPhase() {
	if g.result == "" {
		g.showBanner("PLAYER PHASE")
	}
	// 0x1A78B→0x1A797：phase 演出之後、玩家輸入之前的 selector 2 回合事件，
	// 此時回合數已加一，所以 when.turn 對的是新回合。
	g.runEditableTurnEvents(2, g.finishNativeTransientPlayerPhaseInput)
}

func (g *Game) finishNativeTransientPlayerPhaseInput() {
	g.sel, g.reach, g.moved = nil, nil, false
	// 0x1A79F [0x51A83]=1 → 0x1A7AB 0x12D7B(0) 聚焦記錄 0 都還在 0x1A30B 裡，閘 B 仍是 0，
	// 逐格重繪不評估 HUD anchor；0x1A30B 返回後 0x17277／0x135D4 才寫回 1（第九章 r1 seq 814：
	// 聚焦途中可見游標 (2,6)，原版小窗沒翻到右側）。
	if g.st != nil && g.st.HasNativeMapViewState && len(g.st.Units) > 0 {
		g.nativeNextPlayerIndex = 0
		// 0x1A79F：聚焦前 [0x51A83]=1，逐格都重繪（閘 B 仍是 0，anchor 不動）。
		g.st.MaterializeNativeMapRangeMode(1)
		if g.beginNativePlayerFocus(g.st.Units[0]) {
			g.nativeGateBAfterFocus = true
			g.checkResult()
			return
		}
	}
	g.restoreNativeDisplayGateB()
	g.checkResult()
}

// restoreNativeDisplayGateB 是 0x1A30B 返回後的 0x17277／0x135D4 閘 B 寫回；輸入迴圈接著的
// 0x11CAC 重繪經 0x1ACF3 依當下可見游標評估 anchor。
func (g *Game) restoreNativeDisplayGateB() {
	g.nativeGateBAfterFocus = false
	if g.st == nil || !g.st.HasNativeMapHUDState {
		return
	}
	g.st.NativeMapHUDState.DisplayGateB = 1
	g.redrawNativeMapHUD()
}

// aiStep AI 回合驅動:一次取一個單位的行動計畫,播行走動畫→到位攻擊(全螢幕演出)。
// 全單位動完 → finishTurn。
func (g *Game) aiStep() {
	// 回合橫幅（0x1F1CC）是同步播完才回到 0x1A30B 往下走；橫幅期間 AI 不動。
	if g.bannerT > 0 {
		return
	}
	if g.aiPhaseClearBit7Pending && g.aiBusy && g.st != nil {
		// 0x13536：橫幅之後、敵方 AI 之前把全部記錄的 +5 bit7 清掉（含 END 回復
		// 剛設的與玩家已行動位）；戰鬥在敵方回合中結束時，持續紀錄裡就不會留著它。
		for _, u := range g.st.Units {
			if u == nil {
				continue
			}
			if u.HasNativeRecordByte5 {
				u.NativeRecordByte5 &= 0x7f
			}
			u.Acted = false
		}
		g.aiPhaseClearBit7Pending = false
	}
	// 回合事件（對白、鏡頭、演出）進行中 AI 不動；0x1A813(0) 是同步呼叫，回來才進 AI。
	if g.battleEvent != nil || g.camPan != nil || g.actJob != nil || g.nativeTurnStaging != nil ||
		g.nativeLevelUpDialogue != nil || g.nativeSystemEndTurnUI != nil {
		return
	}
	if g.aiPhaseSelector0Pending && g.aiBusy && g.st != nil {
		g.aiPhaseSelector0Pending = false
		// 79的兩個bit7必須在13536之後發布，否則會被同一階段清掉。
		if err := g.applyNativeRawCamp0PairEvent(); err != nil {
			g.loadErr = "native event79 phase: " + err.Error()
			g.aiBusy = false
			return
		}
		g.runEditableTurnEvents(0, func() {})
		if g.battleEvent != nil {
			return
		}
	}
	if g.aiPhaseSelector0SweepPend && g.aiBusy && g.st != nil {
		// sub_1A866(0)：selector 0 回合事件之後、敵方 AI 之前掃 camp 0 的暫時狀態。
		g.aiPhaseSelector0SweepPend = false
		if g.nativeTransientSweepAvailable() {
			if err := g.beginNativeTransientPhases([]byte{0}, nil); err != nil {
				g.loadErr = err.Error()
				g.aiBusy = false
				return
			}
			if g.nativeTransientPresentationActive() {
				return
			}
		}
	}
	if !g.aiBusy || g.walk != nil || g.atk != nil || g.nativeAIIdleRecovery != nil || g.nativeEndTurnRecovery != nil || g.nativeHealPresentation != nil || g.nativeModifierPresentation != nil || g.nativeAICommandModifier != nil || g.nativeAIItemPresentation != nil || g.nativeCmd0Presentation != nil || g.nativeCmd1Presentation != nil || g.nativeCmd2Presentation != nil || g.nativeCmd3Presentation != nil || g.nativeCmd5Presentation != nil || g.nativeCmd6Presentation != nil || g.nativeCmd7Presentation != nil || g.nativeCmd8Presentation != nil || g.nativeCmd9Player != nil || g.nativeCmd9AIPresentation != nil || g.nativeCmd1012 != nil || g.nativeCmd24Presentation != nil || g.nativeCmd29Presentation != nil || g.nativeCmd32Presentation != nil || g.nativeCmd33Presentation != nil || g.nativeCmd34Presentation != nil || g.nativeCmd35Presentation != nil || g.result != "" {
		if g.result != "" {
			g.aiBusy = false
		}
		return
	}
	var plan *battle.AIPlan
	if g.aiAllyPhasePending {
		allyPlan, handled := g.st.NextAllyAIPlan()
		if !handled || allyPlan == nil {
			// 友軍那一遍跑完（或名冊沒有 raw +6，沒有獨立的友軍遍）：進橫幅。
			g.aiAllyPhasePending = false
			g.showBanner("ENEMY PHASE")
			g.aiPhaseClearBit7Pending = true
			g.aiPhaseSelector0Pending = true
			g.aiPhaseSelector0SweepPend = true
			return
		}
		plan = allyPlan
	} else {
		plan = g.st.NextAIPlan()
	}
	if plan == nil {
		g.aiBusy = false
		g.finishTurn()
		return
	}
	if g.aiPlanObserver != nil && plan.NativeError == nil {
		g.aiPlanObserver(plan)
	}
	g.nativeFieldEventPending = nil // 0x1D855 等：每個 AI 單位行動前 [0x51A8F] = 0xff
	if plan.NativeModeFallbackActive && plan.NativeModeFallback == 8 && plan.NativeError == nil {
		// 0x13D9A→0x1317D直接返回，跳過0x13512／selector1／姿態重設。
		// 不設Acted，第二遍仍能依raw入場；原生掃描游標已前進，不會原地重試。
		return
	}
	if plan.NativeError != nil {
		// Native mode 2 有明確的原始來源閘門；閘門失敗時不可消耗行動，也不可
		// 靜默替換成正規化 AI。
		g.loadErr = "native AI: " + plan.NativeError.Error()
		g.aiBusy = false
		return
	}
	if len(plan.NativeMode11Stages) > 0 {
		g.startNativeAIMode11(plan)
		return
	}
	if plan.NativeIdleRecovery != nil {
		if err := g.beginNativeAIIdleRecovery(plan.U, *plan.NativeIdleRecovery, func() {
			g.finishSuccessfulUnitAction(plan.U, nil)
		}); err != nil {
			g.loadErr = "native AI 0x13fd4: " + err.Error()
			g.aiBusy = false
		}
		return
	}
	u := plan.U
	act := func() {
		if plan.NativeModeWriteRangeZero {
			// The dispatcher writes the raw map-range global [0x51a83] on
			// these branches. Keep the state field explicitly raw; it is not
			// a normalized command-selection value.
			g.st.NativeMapRangeMode = 0
			g.st.HasNativeMapRangeModeState = true
		}
		if plan.SpellID >= 0 {
			if err := g.executeAISpell(plan); err != nil {
				g.loadErr = "敵方 AI 法術：" + err.Error()
				g.aiBusy = false
			}
			return
		}
		if plan.NativeActionKind == battle.NativeAIActionCommand ||
			plan.NativeActionKind == battle.NativeAIActionItem {
			if err := g.executeNativeAIAction(plan); err != nil {
				g.loadErr = "native AI action: " + err.Error()
				g.aiBusy = false
			}
			return
		}
		finish := func() {
			if plan.NativeModeEventActive {
				audioCue := battle.NativeAIMode5AudioCueForRawTail()
				if os.Getenv("FD2_MUTE") == "" && g.shotPath == "" &&
					(g.sfx == nil || len(g.sfx[audioCue.Index]) == 0) {
					g.loadErr = fmt.Sprintf("native AI mode 5 raw sample unavailable: resource=%d index=%d", audioCue.ResourceID, audioCue.Index)
					g.aiBusy = false
					return
				}
				emitMode5Audio := func(cue battle.NativeAIMode5AudioCue) {
					// Native 0x13D0D calls 0x25B45([0x53EE8],12,1).
					// The extracted FDOTHER #31 sample index is the only
					// accepted mapping; do not substitute a normalized SFX.
					if cue.HandleLinearAddress == battle.NativeAIMode5AudioHandle &&
						cue.ResourceID == battle.NativeAIMode5AudioResource &&
						cue.Index == battle.NativeAIMode5AudioIndex &&
						cue.LoopCount == battle.NativeAIMode5AudioLoopCount {
						g.playSFX(cue.Index)
					}
				}
				if os.Getenv("FD2_SHOT_AI") != "" {
					log.Printf("0x13a9f mode5 event: unit id=%d at (%d,%d) event=%d dest=(%d,%d) before=%v",
						u.NativeIdentity, u.X, u.Y, plan.NativeModeEventID,
						plan.NativeModeEventDestination.X, plan.NativeModeEventDestination.Y,
						u.NativeRecordDeathEffect)
				}
				if err := g.st.ApplyNativeAIMode5EventWithAudioCue(
					u, plan.NativeModeEventID, plan.NativeModeEventDestination,
					emitMode5Audio,
				); err != nil {
					g.loadErr = "native AI mode event: " + err.Error()
					g.aiBusy = false
					return
				}
			}
			writeByte5 := func() bool {
				if plan.NativeModeWriteByte5 {
					// 0x32975 writes the complete runtime +0x05 byte only after
					// mode 7's raw destination comparison succeeds (0x13D60, after
					// the optional 0x13FD4).  The record leaves the field: OnField
					// follows +5 bit0 so the result rule no longer counts it.
					// Acted remains the engine projection updated by the common
					// completion owner below.
					if err := g.st.MarkNativeUnitInactive(u); err != nil {
						g.loadErr = "native AI mode 7 departure: " + err.Error()
						g.aiBusy = false
						return false
					}
				}
				return true
			}
			// 0x1D80B／0x1D8BA／0x1D988 每個單位走完 0x13A9F 都呼叫章節處理器
			// [0x51B19]（0x1D8A0／0x1D96C／0x1D9FC），[0x53ECC] 非零就停下敵方迴圈；
			// 撤退的最後一名敵軍抵達離場的當下就判勝負，不等下一個玩家行動。
			// 收尾若開了格子事件（0x51B91 在 0x51B19 之前），等它播完；玩家回合
			// 開始的 checkResult 仍會補判。
			departed := func() {
				if plan.NativeModeWriteByte5 && g.battleEvent == nil {
					g.checkResult()
				}
			}
			if plan.NativeFallbackIdleRecovery != nil {
				if err := g.beginNativeAIIdleRecovery(u, *plan.NativeFallbackIdleRecovery, func() {
					if !writeByte5() {
						return
					}
					g.finishSuccessfulUnitAction(u, nil)
					departed()
				}); err != nil {
					g.loadErr = "native AI mode fallback 0x13fd4: " + err.Error()
					g.aiBusy = false
				}
				return
			}
			if !writeByte5() {
				return
			}
			g.finishSuccessfulUnitAction(u, nil)
			departed()
		}
		if plan.Target != nil && plan.Target.Alive() {
			tgt := plan.Target
			nm, anm := tgt.Name, u.Name
			if nm == "" {
				nm = tgt.ClsName
			}
			if anm == "" {
				anm = u.ClsName
			}
			if err := g.ensureNativeAttackPresentation(u.BattleFig, tgt.BattleFig); err != nil {
				g.loadErr = fmt.Sprintf("AI FIGANI attack presentation unavailable: %d -> %d: %v", u.BattleFig, tgt.BattleFig, err)
				g.aiBusy = false
				return
			}
			scene, err := g.prepareNativePhysicalScene(u, tgt)
			if err != nil {
				g.loadErr = "AI physical scene unavailable: " + err.Error()
				g.aiBusy = false
				return
			}
			// 0x1548E：聚焦自己（0x154AD）→ 0x14B78 移動 → 聚焦目標（0x154DE）再進 0x1F04A
			// 演出。有走路時自己的聚焦已在走之前做過（原位），走完不再聚焦自己（第八章 c3
			// eip-trace seq 1692：(20,18) 0x154B2 → (16,22) 0x154E3，中間沒有 (18,20)）。
			if len(plan.Path) < 2 {
				g.aiFocusCursor(u.X, u.Y)
			}
			g.aiFocusCursor(tgt.X, tgt.Y)
			u.SetMapPose(dirToward(u.X, u.Y, tgt.X, tgt.Y))
			hp0 := tgt.HP
			rngBefore := g.nativeRNGState
			fullResult, err := g.resolvePhysicalAttackFull(u, tgt)
			if err != nil {
				// The normalized planner must not consume an action when the
				// production RNG boundary is unavailable.
				g.loadErr = "AI physical attack: " + err.Error()
				g.aiBusy = false
				return
			}
			attackResult := fullResult.Attack
			if os.Getenv("FD2_SHOT_AI") != "" {
				counter := "none"
				if attackResult.Counter != nil {
					counter = fmt.Sprintf("dmg=%d miss=%v exp=%d lvups=%+v", attackResult.Counter.Amount,
						attackResult.Counter.Missed, fullResult.CounterExpGained, fullResult.CounterLevelUps)
				}
				log.Printf("AI attack: %s(%d,%d) hp=%d → (%d,%d) id=%d hp %d→%d dmg=%d miss=%v counter=%s rng %d→%d",
					u.ClsName, u.X, u.Y, u.HP, tgt.X, tgt.Y, tgt.NativeIdentity, hp0, tgt.HP,
					attackResult.Amount, attackResult.Missed, counter, rngBefore, g.nativeRNGState)
			}
			g.awardDeathReward(tgt, u)
			// 反擊把攻方打倒：0x1562F 0x1B6B7 → 0x1AA1D([0x53C4B]) 把掉落給被打的那個
			// 單位（第四章 r9 酒店存檔收據 rec2 多出 0xCE／0xCA 兩件）。
			g.awardDeathReward(u, tgt)
			message, messageErr := playerPhysicalAttackMessage(g.localeCatalog, u, tgt, attackResult)
			if messageErr != nil {
				g.loadErr = "AI physical attack locale: " + messageErr.Error()
				g.aiBusy = false
				return
			}
			g.publishPhysicalAttackMessage(message)
			g.atk = g.newAtkAnim(u.BattleFig, tgt.BattleFig, anm, nm,
				u.HP, u.MaxHP, u.Lv, u.MP, u.MaxMP,
				tgt.Lv, tgt.MP, tgt.MaxMP,
				hp0, tgt.HP, tgt.MaxHP, g.terrainAt(tgt.X, tgt.Y), u.Camp == battle.Own)
			g.attachCounterPresentation(g.atk, u, tgt, attackResult)
			if g.atk != nil {
				g.atk.nativeScene = scene
				if err := g.attachNativePhysicalBody(scene, fullResult); err != nil {
					g.loadErr = "AI physical attack body: " + err.Error()
					g.atk = nil
					g.aiBusy = false
					return
				}
				g.atk.after = finish
			} else {
				g.loadErr = fmt.Sprintf("AI FIGANI attack presentation unavailable: %d -> %d", u.BattleFig, tgt.BattleFig)
				finish()
			}
			g.checkResult()
			return
		}
		finish()
	}
	if len(plan.Path) >= 2 {
		if os.Getenv("FD2_SHOT_AI") != "" {
			log.Printf("AI walk: %s(%d,%d)→(%d,%d) 段數%d 目標=%v mode=%d intended=(%d,%d) blocked=(%d,%d,%v) opposite=%v candidates=%v", u.ClsName, plan.Path[0].X, plan.Path[0].Y,
				plan.Path[len(plan.Path)-1].X, plan.Path[len(plan.Path)-1].Y, len(plan.Path)-1, plan.Target != nil,
				plan.NativeModeFallback, plan.NativeModeIntended.X, plan.NativeModeIntended.Y,
				plan.NativeModeBlockedCell.X, plan.NativeModeBlockedCell.Y, plan.NativeModeBlockedFound, plan.NativeModeOpposite, plan.NativeModeCandidates)
		}
		// 0x13BA5／0x14203：走之前先把游標走到自己身上。
		g.aiFocusCursor(u.X, u.Y)
		g.walk = &walkAnim{u: u, path: plan.Path, then: act, followView: true}
	} else {
		if plan.NativeModeFocusActor && plan.Target == nil {
			// 已在目的地：分派器照樣在 0x14B78 之前 0x12D7B 聚焦自己。mode 4／7／10 在聚焦
			// 前寫 [0x51A83]=0（0x13BE1／0x13D2E／0x13DF8）；mode 0／3／9 沒有這個前置寫入。
			if plan.NativeModeWriteRangeZero && plan.NativeModeFallback != 3 {
				g.st.NativeMapRangeMode = 0
				g.st.HasNativeMapRangeModeState = true
			}
			g.aiFocusCursor(u.X, u.Y)
		}
		act()
	}
}

func main() {
	if os.Getenv("FD2_PACKAGE_SELF_CHECK") == "1" {
		if err := packageSelfCheck(); err != nil {
			log.Fatal("封裝自我檢查失敗: ", err)
		}
		fmt.Printf("FD2 %s 封裝自我檢查通過\n", buildVersion)
		return
	}
	openRunLog()
	applyPackagedPlayerDefaults()
	floatingToolbar := os.Getenv("FD2_TOOLBAR_LAYOUT") != "fixed"
	height := logicalH
	if !floatingToolbar {
		height += playerToolbarHeight
	}
	ebiten.SetWindowSize(logicalW*2, height*2)
	ebiten.SetWindowTitle(fmt.Sprintf("炎龍騎士團2 重製 (fd2_re %s)", buildVersion))
	ebiten.SetWindowResizingMode(ebiten.WindowResizingModeEnabled)
	g := loadGame()
	defer g.closeAudioPlayers()
	g.input = newPlayerInput(loadControlsSettings())
	activeInput = g.input
	player := &modernHDPresentation{Game: g, toolbar: true, floatingToolbar: floatingToolbar, faithfulWidth: logicalW * 2, faithfulHeight: height * 2}
	player.initPosters()
	if g.hdPresentationEnabled() {
		ebiten.SetWindowSize(modernHDWidth, player.presentationHeight(modernHDWidth))
	} else if player.posterOffset() > 0 {
		ebiten.SetWindowSize(logicalW*2, player.presentationHeight(logicalW*2))
	}
	ebiten.SetTPS(60 * normalizePlayerSpeed(g.playerSpeed))
	var runner ebiten.Game = player
	if path := os.Getenv("FD2_PERFORMANCE_REPORT"); path != "" {
		trace, err := openPerformanceTrace(player, path)
		if err != nil {
			log.Fatal(err)
		}
		defer func() {
			if err := trace.Close(); err != nil {
				log.Print("效能觀測結束：", err)
			}
		}()
		runner = trace
	}
	if err := ebiten.RunGame(runner); err != nil {
		log.Fatal(err)
	}
}

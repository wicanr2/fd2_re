# fd2-game 移植說明

## R4 階段 1 骨架（2026-11-14）

`fd2_game::game` 對應凍結 Go 版 `remake/cmd/fd2`（`package main`）的流程部分，依
[120](../../../docs/goal/120-goal-rust-r4-game-state-split-20261114.md)「階段 1 骨架的對應規則」。階段 1 把
`Game` 與可達的型別、函式本體用到的常數與表格，以及階段 0 清單的 565 個函式簽名搬過來；函式本體是
`todo!("<file>.go:<FuncName>")`。型別與所有權的決定寫在 [`src/game.rs`](src/game.rs) 的模組文件，支援型別在
[`src/game/support.rs`](src/game/support.rs)。

逐檔、逐函式的機器可讀清單在 [`PORTING.json`](PORTING.json)：每個 Go 檔的 Rust 路徑與行數、型別／常數／變數對應、
每個函式（含未產生的）的 Rust 名稱、狀態（`todo` 是骨架已有簽名，`r8` 是第一章沒有執行到、這次不產生）、階段 0
的分類與覆蓋率、階段 2 組別、檔內呼叫到的其他選定函式，以及型別對應表、callback 欄位種類與分組統計。

### 骨架現況

以凍結 Go 版 `remake/cmd/fd2`（階段 0 量測時的 `5747771c`，`cmd/fd2` 之後沒有改動）產生。

| 項目 | 數量 |
|---|---|
| Go 正式檔（linux build，不含 `_test.go`）／行數 | 254／77822 |
| 被 build tag 排除的 Go 檔 | 3（`assets_glob_js.go`、`run_log_windows.go`、`separated_asset_path_js.go`） |
| 有 Rust 子模組的 Go 檔 | 186（其餘 68 檔沒有選定函式、也沒有可達的型別或用到的常數） |
| 型別 | 221（套件全體 311）：結構 197、具名整數 newtype 23、別名 1（`sfxVoice` → `AudioVoice`）；其中 HD 型別 87 |
| 常數 | 143（選定函式本體用到的；套件全體 230） |
| 套件層變數 | 19（套件全體 62）：唯讀表格 11、執行期會改寫的 6（`RwLock`）、`errors.New` 哨兵 2 |
| 函式 | 1922 個中產生 565 個（`todo`），其餘 1357 個標 `r8` |
| `Game` 欄位 | Go 538 個全部保留，另加 Rust 的 `tick_input`、`virtual_now` |
| Rust 行數 | 約 12100（含 `support.rs`） |

- 每個 Go 檔 `x.go` 一個子模組 `src/game/x.rs`，各自寫 `impl Game`（或其他接收者型別）。手寫、沒有 Go 對應的檔只有
  `support.rs`。子模組以 `use super::*` 互相看見，和 Go 的單一套件命名空間相同。
- 每個函式的 doc 保留 Go 註解，接著一行 `Go：<檔>:<行>` 與原始 Go 簽名，再接簽名改寫的說明行（接收者 nil 檢查、
  延續參數、借用回傳等）。Go 的 JSON 標籤保留在欄位 doc 的「Go 標籤：」。
- `cargo check`、`cargo clippy --offline --locked -p fd2-game --all-targets -- -D warnings`、`cargo fmt --check` 通過
  （`tools/rust_game_test.sh`）。`lib.rs` 的 `allow(unused, dead_code, unreachable_code, clippy::todo)` 是骨架專用，
  階段 2 全部移植後移除；`allow(clippy::too_many_arguments, clippy::type_complexity)` 與兩個 doc lint 照
  `fd2-rules` 長期保留。
- `Cargo.toml` 依賴 `fd2-campaign`、`fd2-formats`、`fd2-rules` 與工作區已鎖定的 `base64`、`serde`、`serde_json`、`png`、
  `sha2`（版本照 `fd2-campaign`）。`Cargo.lock` 只多了 `fd2-game` 這個工作區成員與它的依賴邊，沒有新外部套件或版本。

### 產生器

骨架由受版控的產生器產生，可以重跑：

```
tools/rust_r4_skeleton.sh          # 在工作樹副本中執行時加 FD2_GOCACHE=<主工作區>/work/gocache
```

- 第一個容器（`fd2-go-test-local`，`--network none`）跑 `go list -export -deps -json ./cmd/fd2` 取得相依套件的匯出資料，
  建置 [`tools/rust_r4_skeleton/`](../../../tools/rust_r4_skeleton) 並以 `go/parser`＋`go/types` 分析 `cmd/fd2` 正式程式。
  `remake/` 唯讀掛載，產生器不在 `remake/` 底下。
- 第二個容器（`fd2-rust`）以 `rustfmt` 排版；最後取代本 crate 的 `Cargo.toml`、`PORTING.json` 與 `src/`。**本檔
  （`PORTING.md`）是人工維護的，產生器不會動它。**
- 輸入：`remake/cmd/fd2`、[`docs/data/rust-r4-ch01-coverage-20261114.json`](../../../docs/data/rust-r4-ch01-coverage-20261114.json)
  （SHA-256 寫在 `PORTING.json` 的 `coverage_input`），以及 `fd2-rules`、`fd2-formats`、`fd2-campaign` 的 Rust 原始碼
  （外部型別的 Rust 名稱、derive、方法的接收者是 `&self` 還是 `&mut self`）。
- 腳本最後印出輸出檔數與總雜湊（每個輸出檔 SHA-256 清單的 SHA-256）。2026-11-14 連跑兩次都是 191 個檔、
  `c076fdd5f995ac230cf36166b26e8ac9b038bdf7a603e1666adef9f89a66ced2`。
- 階段 2 開始移植後，crate 內的檔案改為人工維護；再跑產生器會蓋掉移植成果，只用來重現骨架提交或比對簽名。

產生器的檔案：`load.go`（`go list` 匯出資料與型別檢查）、`scope.go`（函式選取、型別閉包、HD 欄位裁剪）、
`analysis.go`（參數改寫、nil 檢查、延續參數、借用回傳）、`rtype.go`（型別對應與 trait）、`emit.go`（Rust 輸出）、
`groups.go`（分組）、`generate.go`（命名與 `PORTING.json`）、`rustscan.go`（掃描既有 crate，改寫自 R3 產生器）、
`templates/`（`support.rs`、`game.rs` 檔頭、`lib.rs`、`Cargo.toml`）。

### 對應規則的實際落地

| Go | Rust | 範圍 |
|---|---|---|
| `*ebiten.Image`（欄位、容器元素、回傳值） | `Option<Arc<Picture>>` | 120 的規則，容器元素也保留 `Option`（Go 的畫格快取常留 nil） |
| `*ebiten.Image` 參數 | 會畫上去的 `&mut Picture`；只讀的 `&Arc<Picture>`（可直接存進狀態）；Go 檢查 nil 時包 `Option` | 11 個參數是 `&mut Picture` |
| `*image.NRGBA`、`image.Image` | `Option<Arc<Picture>>` | |
| `*image.Paletted` | `Option<Arc<IndexedFrame>>` | |
| `*image.RGBA`、`image.Point`、`image.Rectangle` | `fd2_campaign::campaign` 的 `Rgba`、`Point`、`Rectangle` | 與 R3 共用同一份 |
| `color.RGBA`、`color.NRGBA`、`color.Palette` | `ColorRgba`、`ColorNrgba`、`ColorPalette`（`Vec<ColorRgba>`） | |
| `inpututil`、`ebiten.IsKeyPressed` | `Game::tick_input: TickInput` | `Key` 列出 Go 正式程式用到的 33 個鍵 |
| `time.Time`、`gameNow()`、`time.Duration` | `GameInstant`、`Game::virtual_now`、`GoDuration` | `now` 參數照 Go 保留 |
| `drawn`／`presented` 旗標 | 欄位照留 | 呈現請求與回報的介面在階段 3 的驅動端定義 |
| `*audio.Player`、`sfxVoice`、`*audio.Context` | `Option<AudioVoice>`、`AudioVoice` 別名、`Option<AudioContext>` | |
| func 欄位 | `Option<Box<dyn FnOnce/FnMut(&mut Game, ..) -> R + Send>>` | 見下方偏離 1 |
| func 參數 | `&mut dyn FnMut(..)`；被存起來的是擁有的 `Box` | 見下方偏離 2 |
| `*battle.Unit` | 欄位與容器 `UnitIdx`（欄位 `Option<UnitIdx>`）；`Game` 方法與帶 `*battle.State` 的函式的參數 `UnitIdx`；其他函式 `&battle::Unit`／`&mut battle::Unit` | 同 R2、R3 |
| `error` | 欄位 `Option<GameError>`，回傳 `Result<T>`，參數 `Option<&GameError>` | |
| HD 型別 | 保留型別名；欄位只留選定函式本體（欄位選取或複合字面值）用到的 | 87 個 HD 型別：31 個部分保留、37 個 0 欄位，其餘 19 個欄位全留或不是結構 |
| 套件層變數 | 唯讀 `LazyLock<T>`、執行期會改寫的 `LazyLock<RwLock<T>>`、`errors.New` 哨兵 `static GameError` | 初始式的字面值與複合字面值都翻好了（包括 `cutScript`、`officialLocaleContract`） |

接收者與參數的可變性由 `go/types` 分析：寫入欄位、索引、取址、遞增、`append`／`copy`／`delete`、呼叫會改寫接收者
的方法（套件內以不動點分析；外部 crate 以 Rust 方法收 `&self` 或 `&mut self` 判定）、把參考型別交給會改寫該參數的
函式，以及經區域變數別名的寫入，都算改寫；拿不準的（例如交給未知的外部函式、存進複合字面值）算改寫。
結果：方法 263 個 `&mut self`、66 個 `&self`。`&st.Units[i]` 在 Rust 是 `UnitIdx`，不算借用。

指標回傳值：Go 回傳 `&g.x`、接收者欄位或指向它們的區域變數時回傳借用（`prepare_modern_hd_facility_dialogue`
回傳 `Option<&mut ModernHDFacilityDialogue>`）；其他新建的回傳擁有的值。3 個函式回傳指向參數的指標，生命週期無法
省略，骨架先回傳擁有的值並在 doc 註明。

### 偏離 120 對應規則的地方

1. **func 欄位不一律是 `FnOnce(&mut Game)`。** 120 寫 `Option<Box<dyn FnOnce(&mut Game) + Send>>`。實際上 66 個 func 欄位
   裡，名稱是 `then`／`after`／`rollback`（工作結束時只呼叫一次的延續）的 57 個是 `FnOnce`；另外 9 個會被重複呼叫，
   改成 `FnMut`：`Game` 的 `aiPlanObserver`、`growthRollObserver`、`modernThemeLoader`、`nativeEndingNow`、
   `nativeMapFrozenNow`、`nativeTurnPairRNGInput`，以及 `transaction`（兩個）、`mutate`。Go 的 func 有參數或回傳值時，
   Rust 在 `&mut Game` 之後照列（例如 `then func([]battle.NativeCommandDamageResult)` →
   `FnOnce(&mut Game, Vec<battle::NativeCommandDamageResult>)`），`*battle.Unit` 參數是 `UnitIdx`。種類清單在
   `PORTING.json` 的 `callback_fields`。
2. **存起來的 func 參數收擁有的 `Box`。** 120 寫函式參數的 func 是 `&mut dyn FnMut`。Go 把 30 個 func 參數（`then` 19、
   `after` 8、`compose` 2、`action` 1）指定給工作結構的欄位、放進閉包或交給會存起來的參數；借用的閉包不能存進
   `Game`，所以這些參數與欄位同型：`Option<Box<dyn FnOnce(&mut Game, ..) + Send>>`。其餘照 120。
3. **`*ebiten.Image` 參數。** 120 只定了欄位。參數依用途分成 `&mut Picture`（Go 對它 `DrawImage`、`Fill` 等）與
   `&Arc<Picture>`（只讀，可以直接存進狀態）。
4. **`Game` 多兩個 Rust 欄位。** 120 階段 1 要求 `TickInput` 與虛擬時鐘；骨架把它們放成 `Game::tick_input` 與
   `Game::virtual_now`，Go 散在數百個函式的 `inpututil` 查詢與 `gameNow()` 都改讀這兩個欄位，不必改動 Go 對應的簽名。
   驅動端在每次 `update` 前設定。
5. **支援型別比任務列的多。** `Picture`、`IndexedFrame`、`TickInput`／`Key`、`GameInstant`／`GoDuration`、`AudioVoice`、
   `GameError`／`game_err!` 之外，型別閉包還需要 `ColorRgba`、`ColorNrgba`、`ColorPalette`、`AudioContext`
   （`audioCtx`）、`FontFace`／`SfntFont`（TTF 繪字的 `font.Face`、`*sfnt.Font`）、`OwnerToken`；`*os.File` 直接用
   `std::fs::File`，`chan struct{}`（HD 主題背景載入的完成通知）用 `std::sync::mpsc::Receiver<()>`。
6. **`any` → `Option<OwnerToken>`。** `cmd/fd2` 的 `any` 欄位（`nativeConfirmationMouthOwner`、HD 戰鬥的 `owner`／
   `cameraOwner`）只用來比對「是不是同一個擁有者」，不是 JSON 值，所以不沿用 R3 的 `serde_json::Value`。
7. **`GameError` 多記哨兵來源。** 形狀同 `BattleError`，但 `cmd/fd2` 有兩處 `errors.Is`
   （`errAttackPresentationYield`、`errNativeHotelPreparationSlot`），所以 `GameError::sentinel` 建立的錯誤經 `wrap`
   仍保留來源，`GameError::is` 對應 `errors.Is`。
8. **借用資源的外部型別暫用 `'static`。** `indexedmap::NativeFrameInput<'a>`、`NativeTransitionFrameInput<'a>` 借用呼叫端
   的資源，Go 卻把 `*indexedmap.NativeFrameInput` 存在 `Game.nativeMapFrameSource` 與演出工作的 `hdInput`／`hdBaseline`。
   骨架在欄位與回傳值寫 `<'static>`、參數寫 `<'_>`，只為了能編譯；見下方缺口。
9. **常數與變數的範圍。** 120 只定了型別範圍。骨架產生選定函式本體用到的常數與變數（含變數初始式遞移用到的），
   其餘留給用到它們的 `r8` 函式。型別依 120 是 `Game` 與選定函式簽名可達的全部型別。
10. **`go:embed`。** `modernHDGoldDialogueTile` 是 `//go:embed modern_hd_gold_dialogue.png`；素材不在 `remake-rs` 底下
    （Rust 容器只掛 `remake-rs`），骨架的初始式是 `todo!()`，由擁有該檔的組決定 `include_bytes!` 的素材位置或改成執行期讀檔。
11. **同名方法以行號指定。** 階段 0 清單只記函式名稱；`modern_hd_compound_map_source.go` 的 `digest`、`seal`、`validate`
    與 `title_menu_state.go` 的 `Step` 在同檔有兩個接收者不同的同名方法。產生器以階段 0 `go tool cover -func` 的行號
    （`work/r4-stage0-20261114/cover-func.txt`：執行到的覆蓋率非 0，另一個是 0.0%）指定，寫在 `scope.go` 的 `coverageLines`。

### 階段 2 分組

產生器先依檔名把專用檔歸組（`groups.go` 的前綴規則），`main.go`（154 個選定函式）、HD 檔與沒對上的檔再逐函式歸到呼叫邊
（選定函式之間，雙向計數）最多的組；Ebiten 主迴圈入口 `Update`、`Draw`、`Layout` 固定歸 A（否則會被拉到呼叫最多的
演出組）。120 預估的「敵方回合銜接」只有 13 個函式（`native_ai_*`、`native_end_turn_recovery`），併入 C，共六組。

| 組 | 主題 | 函式 | 其中 `main.go` | 其中 HD | 檔數 |
|---|---|---|---|---|---|
| A | 主迴圈、啟動、標題與開場 | 156 | 69 | 13 | 27 |
| B | 劇情對話與事件演出 | 108 | 43 | 2 | 22 |
| C | 戰場操作、指令環與敵方回合 | 83 | 22 | 7 | 23 |
| D | 攻擊演出與動畫指令播放 | 120 | 16 | 25 | 44 |
| E | 城鎮、商店、教會與整備 | 70 | 3 | 20 | 24 |
| F | 存讀檔與設定 | 28 | 1 | 0 | 8 |

各組的專用檔（`main.go` 與跨組的 HD 檔另依函式分給多組，逐函式的組別在 `PORTING.json` 的 `group`）：

- **A**：`title`、`title_menu_state`、`packaged_startup`、`assets`、`assets_glob_native`、`font`、`locale`、`audio`、`run_log`、
  `input_audit_trace`、`separated_asset_path_native`、`separated_ui_assets`、`native_bios_clock`、
  `player_{balance,battle_speed,game_clock,hd_quality,interface,theme_loader}`；HD：`modern_hd_title_interface`、
  `modern_hd_confirmation`、`player_poster_controls`，以及 `modern_hd_text`、`modern_hd_battle_{panel,runtime,surface}` 的一部分
- **B**：`native_story_{dialogue,dialogue_locale,input,map}`、`native_event_dialogue`、`native_confirmation_mouth`、`native_spawn_intro`、
  `native_staging_present`、`native_battle_staging_present`、`native_field_event{61,75,_pending}`、`native_turn_event76`、
  `native_ch{22,23}_post`、`native_ch28_post_present`、`native_palette_{pulse,ramp}`、`native_indexed_transition`；
  HD：`modern_hd_death_stage`、`modern_hd_map_overlay_assets`
- **C**：`action_overlay_runtime`、`native_player_{input,movement}`、`native_map_{assets,frame_input,unit_window}`、`native_battle_name`、
  `native_battle_panel_locale`、`native_command_locale`、`native_item_panel_ui`、`native_turn_staging`、`native_system_info_{locale,ui}`、
  `battle_protection`、`native_ai_{idle_recovery,item_presentation,modifier_presentation}`、`native_end_turn_recovery`；
  HD：`modern_hd_battle_gpu`、`modern_hd_battle_panel_chrome`、`modern_hd_movement_panel`，以及 `modern_hd_battle_panel` 的一部分
- **D**：`native_command{0..9,10_12,24,29,32..35}_*presentation`、`native_command_{heal,modifier}_presentation`、
  `native_physical_{body,scene}`、`native_attack_assets`、`native_action_death_present`、`native_death_{program_runtime,reward_message,reward_ui}`、
  `native_transient_{phase,presentation}`、`native_defeat`、`native_level_up_dialogue`；
  HD：`modern_hd_commands10_12_map`、`modern_hd_compound_map{,_source}`、`modern_hd_player9_map`、`modern_hd_indexed_transition`、
  `modern_hd_physical_sfx`、`modern_hd_transient_expiry`、`modern_hd_dialogue_chrome`、`modern_hd_battle_{camera,scroll}`，以及
  `modern_hd_battle_{panel,runtime,surface}` 的一部分
- **E**：`native_town_{ui,departure,secret_input}`、`native_shop_{ui,locale,transaction_ui}`、`native_church_ui`、`native_class_ui{,_lifecycle}`、
  `native_hotel_ui`、`native_preparation_{ui,input}`；HD：`modern_hd_facility_*`、`modern_hd_preparation_*`、`modern_hd_shop_digits`、
  `modern_hd_service_menu_transition`、`modern_hd_church_confirmation_transition`，以及 `modern_hd_text` 的一部分
- **F**：`save`、`settings`、`balance_save`、`native_current_save`、`native_chapter_slot_save`、`native_continue_handoff`、`native_load_slots_ui`

組間相依（選定函式之間的呼叫邊數，列＝呼叫端所在組，行＝被呼叫端所在組）：

| 呼叫端＼被呼叫端 | A | B | C | D | E | F |
|---|---|---|---|---|---|---|
| A | | 29 | 35 | 33 | 23 | 4 |
| B | 26 | | 16 | 9 | 4 | |
| C | 26 | 16 | | 15 | | 1 |
| D | 35 | 32 | 13 | | 2 | |
| E | 25 | 9 | 2 | 1 | | 3 |
| F | 14 | | 3 | 3 | | |

- 組間呼叫有循環（A 的 `Update` 呼叫各組的 `step*`，各組又呼叫 A 的共用工具），沒有一組完全獨立，F 依賴最少。和 R3
  一樣六組可以同一波次平行移植；呼叫到別組未完成的函式就停在對方的 `todo!()`，對應的測試標
  `#[ignore = "等 <組> 合併"]`，整合時拿掉。
- `main.go` 被六組共用（154 個函式分到 A 69、B 43、C 22、D 16、E 3、F 1）。各組只改自己函式的本體，git 依 hunk 合併；
  `Game` 結構與其他型別定義不歸任何一組改，需要調整時回報主代理。
- A 最大（156 個函式），其中 69 個是 `main.go` 裡只由主迴圈呼叫的流程函式；D 次之（120 個、44 檔），但
  `native_command*_presentation` 二十個檔的結構相同（演出工作＋`step` 函式），可以照同一個範本移植。

### fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate。Go 用到的外部型別都有公開的 Rust 對應（`PORTING.json` 的 `missing_external_types` 是空的）；下列是
形狀不足：

| 需要 | 現況 | 暫時做法 |
|---|---|---|
| 擁有資源、可以存進 `Game` 的 `indexedmap::NativeFrameInput` 與 `NativeTransitionFrameInput`（Go 存在 `Game.nativeMapFrameSource` 與演出工作的 `hdInput`／`hdBaseline`） | 兩個型別帶生命週期 `'a`，以 `Option<&'a T>`／`&'a [u8]` 借用呼叫端的資源（R3 present 組的決定） | 骨架欄位與回傳值寫 `<'static>`；建議 `fd2-campaign` 補擁有資源的版本（或由 `fd2-game` 存資源本身、每幀重組借用的輸入），由主代理決定 |
| `battle::GoMathRand` 的 `Default`、`PartialEq` | 只有 `Clone`、`Debug` | 含它的結構只 derive 做得到的 trait（`Game` 本身因 callback 欄位只有 `Default`） |
| `fdtxt::Font` 等沒有 `Default`／`PartialEq` 的格式型別 | 同 R3 | 產生器依掃描結果自動決定 derive |

### 移植時要注意

- **畫格的型別**：120 要求演出工作只保存索引色畫面與調色盤。骨架照 120 的型別表把 `*ebiten.Image` 欄位寫成
  `Option<Arc<Picture>>`；擁有演出工作的組若確認 Go 的 `*ebiten.Image` 是由索引色畫格轉出（例如攻擊場景的
  `preludeImages`），把欄位改成 `IndexedFrame` 或 `Vec<u8>` 並記在本檔的簽名變更紀錄。
- **接收者 nil 檢查**：104 個方法的 Go 本體檢查 `g == nil`（或其他接收者）；Rust 的 `self` 不會是 null，那些分支不移植，
  對它們傳 nil 的 Go 測試分支也不移植（同 R2）。
- **值接收者**：3 個方法是 Go 值接收者，本體對接收者的改寫只影響副本；Rust 收 `&self`，需要改寫時在本體 `clone()`。
- **callback 借用**：呼叫存在欄位裡的延續前先 `take()`，再以 `&mut self` 呼叫；`FnMut` 的觀察者呼叫完放回。
- **map 迭代順序**：Go `range` map 的順序隨機、Rust `BTreeMap` 有序；結果受順序影響的地方由各組在移植時列出。

### 簽名變更紀錄

階段 2 改動骨架簽名時，在這裡逐條記錄（函式、原簽名、新簽名、理由）。

| 組 | 函式 | 原簽名 | 新簽名 | 理由 |
|---|---|---|---|---|
| A | `Game::start_fade_transition` | `action: Option<Box<dyn FnMut(&mut Game) + Send>>` | `Option<Box<dyn FnOnce(&mut Game) + Send>>` | Go 的 `action` 只呼叫一次 |
| A | `Game::native_restored_party_units_for_load_ch` | `-> Result<Vec<UnitIdx>>` | `-> Result<Option<Vec<battle::Unit>>>` | 回傳的是 LOADCH 新建、不在 `st` 裡的單位；`None` 對應 Go 的 nil 結果 |
| A | `Game::apply_load_ch` | `state: Option<&mut campaign::LoadCHState>` | `Option<&campaign::LoadCHState>` | Go 不改寫 `state` |
| A | `Game::seed_persistent_party_from_load_ch` | `units: &[UnitIdx]` | `units: &[battle::Unit]` | 同上，單位不在 `st` 裡 |
| A | `Game::interface_theme_for_art` | `-> Option<ModernStoryPortraitSet>` | `<'a>(&'a self, Option<&'a ModernStoryPortraitSet>) -> Option<&'a ModernStoryPortraitSet>` | Go 回傳指標；不複製整份主題 |
| A | `Game::interface_asset_theme` | `(&mut self) -> Option<ModernStoryPortraitSet>` | `(&self) -> Option<&ModernStoryPortraitSet>` | 同上 |
| A | `Game::locale_message` | `args: &[Option<OwnerToken>]` | `args: &[localization::FormatArg]` | Go 的 `...any` 是格式參數，不是擁有者比對 |
| A | `Game::play_raw`、`Game::play_native_physical_sound` | `b: &mut [u8]` | `b: &[u8]` | 不改寫樣本；呼叫端傳 `&mut Vec<u8>` 仍可編譯 |
| A | `key_repeat` | `fn key_repeat(k: Key) -> bool` | `fn key_repeat(input: &TickInput, k: Key) -> bool` | Go 讀全域 `inpututil.KeyPressDuration`；改讀本幀輸入 |
| A | `title_menu_hd_seal` | `h: Option<&mut ModernHDTitleMenuItem>` | `h: Option<&ModernHDTitleMenuItem>` | 只讀 |
| A | `freeze_modern_hd_title_menu_item` | `original: Option<&mut Picture>` | `original: Option<&Arc<Picture>>` | Go 以指標身分比對，存同一個 `Arc` |
| A | `title_load_slots_hd_seal`、`freeze_modern_hd_title_load_slots` | `Option<&mut NativeLoadSlotsUIAssets>`（及 `Option<&mut ModernHDTitleLoadSlots>`） | `Option<&NativeLoadSlotsUIAssets>`（及 `Option<&ModernHDTitleLoadSlots>`） | 只讀；F 組的呼叫端改用 `.as_ref()` |
| A（B 的函式，跨組介面） | `Game::step_battle_walk_segment` | `(&mut self, w: &mut WalkAnim, finish: &mut dyn FnMut(i64)) -> bool` | `(&mut self, finish: &mut dyn FnMut(&mut Game, i64)) -> bool` | 見「A 組：跨組介面」；本體仍是 B 的 `todo!()`，由主代理與 B 組定案 |
| A | `Font`（型別，A 組專用檔） | — | 加欄位 `measure: TextMeasurer` | 量寬由外殼注入（見「A 組：字型」） |
| F | `PlayerPosterSettings`（A 組 `player_poster_assets.rs`） | 0 欄位、`Copy` | `set`、`edge`、`fade_ms` 三欄與 serde，去掉 `Copy` | `fd2_settings.json` 的 `poster` 要能讀回並照原樣寫出；另補 `default_player_posters`、`valid_poster_mode`、`normalize_player_posters`（原標 `r8`，`loadSettings` 呼叫） |
| F | `BalanceSavedState`、`BalanceSidecar`、`Settings` | 沒有 serde | serde，欄位名與 `omitempty` 照 Go 標籤 | 附檔與設定檔的讀寫；`BalanceSidecar` 改手寫 `Default`（`version: 1`，Go 解碼前的起點） |
| C | `build_native_map_frame_input` | `(assets: &mut NativeMapAssets, field: Option<&MapData>, state: Option<&mut battle::State>, ..) -> Result<NativeFrameInput<'static>>` | `<'a>(assets: Option<&'a NativeMapAssets>, field: Option<&MapData>, state: Option<&'a battle::State>, ..) -> Result<NativeFrameInput<'a>>` | 120 定案：`fd2-game` 保存資源本身，每次呼叫重組借用的輸入；Go 三個指標都檢查 nil、都不改寫。D 組十幾個呼叫端照這個簽名傳 `self.native_map_assets.as_ref()`／`self.st.as_ref()` |
| C | `Game::native_map_selection_overlay` | `(state: Option<&mut battle::State>) -> Result<Option<Box<dyn FnMut(&mut Game, Vec<u8>, i64, i64) -> Result<()>>>>` | `(state: Option<&battle::State>) -> Result<Option<NativeMapSelectionOverlay>>` | `indexedmap::SelectionOverlay` 是借用的 `&dyn Fn(&mut [u8], i64, i64)`；Rust 回傳記下 Go 閉包捕捉值的 enum，合成時以 `render(&Game, &State, ..)` 組成借用的閉包 |
| C | `Game::native_map_action_overlay` | `(state: &mut battle::State) -> Option<Box<dyn FnMut(..)>>` | `(state: &battle::State) -> NativeMapSelectionOverlay` | 同上；Go 在建立時就失敗的閉包是 `NativeMapSelectionOverlay::Failed` |
| C | `Game::render_battle_panel_text` | `record: &mut [u8]` | `record: &[u8]` | 只讀；`&mut Vec<u8>` 的呼叫端照樣可編譯 |
| C | `Game::freeze_modern_hd_movement_panel` | `plan: Option<&mut NativePlayerMovement>, source: Option<&mut Picture>, panels: &mut [ModernBattlePanelText]` | `plan: Option<&NativePlayerMovement>, source: Option<&Arc<Picture>>, panels: &[ModernBattlePanelText]` | 只讀；Go 以指標存進 HD 狀態，Rust 存同一個 `Arc` 與複本 |
| C | `movement_panel_source_seal` | `h: Option<&mut ModernHDMovementPanel>` | `h: Option<&ModernHDMovementPanel>` | 只讀 |
| C | `clone_native_turn_staging_state` | `source: Option<&mut battle::State>` | `source: Option<&battle::State>` | 只讀；`State::clone` 已是深複製 |
| B | `Game::acting_actor` | `(&self, target: campaign::ActingUnit) -> Option<UnitIdx>` | `(&self, target: &campaign::ActingUnit) -> Option<HandlerUnitRef>` | Go 的 `*battle.Unit` 可能指向 `g.storyActors`，`UnitIdx` 只能指 `st.units`；新列舉 `HandlerUnitRef` 見「B 組：所有權」 |
| B | `Game::handler_unit_at` | `-> Option<UnitIdx>` | `-> Option<HandlerUnitRef>` | 同上 |
| B | `Game::begin_acting_frame` | `(&self, j: &mut ActPoseJob)` | `(&mut self, j: &mut ActPoseJob)` | Go 經單位指標改寫姿態 |
| B | `Game::finish_act_job` | `j: &ActPoseJob` | `j: &mut ActPoseJob` | 延續要 `take()` 出來 |
| B | `Game::resolve_campaign_dialog_line` | `upper_override: Option<&mut bool>, native_override: &mut campaign::NativeDialogueLayout` | `upper_override: Option<bool>, native_override: Option<&campaign::NativeDialogueLayout>` | Go 只讀兩者，`nativeOverride` 可為 nil |
| B | `Game::prepare_native_story_map_spawn_state` | `actors: &[battle::Unit]` | `actors: &mut [battle::Unit]` | Go 的 `view.storyActors = actors` 共用底層陣列，selector slot 寫回呼叫端 |
| B | `clone_story_unit_pointers`、`clone_battle_unit_pointers` | `(&[battle::Unit]) -> Vec<UnitIdx>`、`(&[UnitIdx]) -> Vec<UnitIdx>` | 都是 `(&[battle::Unit]) -> Vec<battle::Unit>` | Go 複製單位值；`UnitIdx` 指不到新陣列。C 組 `native_turn_staging`、D 組 `native_unit_present` 的呼叫端照新簽名 |
| B | `Game::build_native_indexed_transition_input_for_actors`、`…_for_state` | `(&mut self, …) -> Result<indexedmap::NativeTransitionFrameInput<'static>>`，`state: Option<&mut battle::State>` | `(&self, …) -> Result<NativeTransitionFrameSource>`，`state: Option<&battle::State>` | 借用的輸入不能回傳（`for_actors` 的載體是區域變數）；呼叫端以 `source.input(assets)` 組出借用輸入。D 組（補血、單位登場）照用 |
| B | `NativeIndexedTransitionJob::input`（B 組型別） | `indexedmap::NativeTransitionFrameInput<'static>` | `NativeTransitionFrameSource` | 同上 |
| B | `native_transition_input` | `-> NativeTransitionFrameInput<'static>` | `<'a>(&NativeFrameInput<'a>) -> NativeTransitionFrameInput<'a>` | 只是轉換欄位，借用照傳 |
| B | `Game::start_native_unit_death_present_mode` | `prelude: &mut dyn FnMut(&battle::State) -> Result<()>` | `prelude: &mut dyn FnMut(&mut battle::State) -> Result<()>` | Go 的 prelude 改寫候選狀態（清 +0x40） |
| B | `NativeCh28PostPresentJob::retained_state`（B 組型別） | `Option<battle::State>` | `bool` | Go 存 `g.st` 指標本身；Rust 保留模式就是不替換 `g.st` |
| B（D 的函式，跨組介面） | `Game::award_death_reward` | `killer: UnitIdx` | `killer: Option<UnitIdx>` | B 的 `completeTurn` 傳 nil killer（`main.go:13084`）；本體仍是 D 的 `todo!()` |
| D | `Game::begin_native_action_death_presentation` | `after: Option<Box<dyn FnOnce(&mut Game) + Send>>` | `after: &SharedAfter` | Go 的 `after` 同時被 `finishSuccessfulUnitAction` 的五個續行閉包捕捉；`FnOnce` 只能交出一次，改放共用格子（見「D 組：所有權」） |
| D | `capture_native_action_death_flags` | `(units: &[UnitIdx])` | `(st: &battle::State, units: &[Option<UnitIdx>])` | 要讀 HP 與 +5；Go 可傳 nil 單位 |
| D | `native_death_flag_prelude` | `-> Option<Box<dyn FnMut(&mut Game, &battle::State) -> Result<()> + Send>>` | `-> impl FnMut(&mut battle::State) -> Result<()>` | 直接交給 B 組 `start_native_unit_death_present_mode` 的 `prelude` |
| D | `Game::start_native_map_death_visual` | `flags: &mut BTreeMap<i64, u8>` | `flags: &BTreeMap<i64, u8>` | 只讀 |
| D | `Game::preflight_native_transient_death`、`native_transient_death_preview`、`native_transient_focus_preview` | `(&self, candidate: &mut battle::State, …) -> Result<Option<Game>>` | `(&mut self, candidate: &battle::State, …) -> Result<NativeTransientPreviewSaved>`（preflight 回 `Result<()>`） | Go 淺複製整個 `Game`；Rust 就地預覽再還原（見「D 組：預覽」） |
| D | `Game::grant_native_death_reward` | `killer: UnitIdx` | `killer: Option<UnitIdx>` | Go 可傳 nil（狀態致死、`deathProgramKiller` 為 nil） |
| D | `Game::queue_native_level_up_dialogue` | `ups: &mut [battle::LevelUpEvent]` | `ups: &[battle::LevelUpEvent]` | 只讀 |
| D | `expand_native_message_words`、`native_level_up_dialogue_lines`（另補 `native_message_pages`） | `strings: &fdtxt::Strings` | `strings: &dyn NativeMessageStrings` | Go 參數是匿名介面，測試傳假字串表 |
| D | `Game::render_physical_battle_panel`、`native_physical_base` | `record: &mut [u8]`（及 `actor_record`、`target_record`） | `&[u8]` | 只讀 |
| D | `bind_modern_physical_panel_text`、`bind_modern_battle_panel_text` | `(scene: Option<&mut NativePhysicalScene>, sources: &mut …)`、`panels: &mut [..]` | `(scene: Option<&NativePhysicalScene>, sources: Option<&mut ModernHDBattleSources>)`、`panels: &[..]` | 面板只讀；Go 的 `sources` 可為 nil |
| D | `modern_hd_battle_body_sources` | `(base: &mut [u8], …, present: NativePhysicalBodyPresent, …) -> Option<ModernHDBattleSources>` | `(base: &[u8], …, present: &NativePhysicalBodyPresent, …) -> ModernHDBattleSources` | 只讀；Go 一定回傳非 nil |
| D | `Game::prepare_native_physical_body_resources`、`prepare_native_physical_prelude` | `attack: &mut figani::Animation` | `attack: &figani::Animation` | 只讀 |
| D | `Game::preflight_native_physical_map_return` | `(&self)` | `(&mut self)` | Go `probe := *g` 試合成；Rust 就地合成再還原 |
| D | `NativePhysicalBodyResources::{main_sounds, counter_sounds}`、`NativePhysicalBodyJob::sounds`（D 組型別） | `BTreeMap<i64, Vec<u8>>` | `Arc<BTreeMap<i64, Vec<u8>>>` | Go 所有工作共用同一份 map |
| D | `NativePhysicalScene::prelude_images`（D 組型別）、`native_command24_prelude_images` | `Vec<Option<Arc<Picture>>>`、`-> Result<Vec<Option<Arc<Picture>>>>` | `Vec<IndexedFrame>`、`-> Result<Vec<IndexedFrame>>` | 120：演出工作保存索引色畫格，GPU 貼圖在 R5 |
| D | `NativeCommand29PresentationJob::actor_cues`（D 組型別） | `BTreeMap<i64, Vec<u8>>` | `Option<BTreeMap<i64, Vec<u8>>>` | Go 以 `actorCues == nil` 決定播 `sfxActor`（`native_command29_presentation.go:436`），空 map 分不出 nil |
| D | `Game::build_native_transient_phases`、`build_native_transient_phases_typed` | `-> Result<(Option<battle::State>, …)>` | `-> Result<(battle::State, …)>` | 成功時候選一定存在 |
| D | `Game::adopt_native_state_candidate` | `candidate: Option<&mut battle::State>` | `candidate: Option<battle::State>` | 換上候選狀態；對照表見「D 組：所有權」 |
| D | `Game::preflight_modern_hd_transient_expiry` | `candidate: &mut battle::State, …, damage: &mut [..]` | `&battle::State`、`&[..]` | 只讀 |
| E | `native_modifier_held`、`pressed_native_town_secret_scan` | `()` | `(input: &TickInput)` | Go 讀全域鍵盤；改讀本幀輸入。A 組呼叫端（`update_frame` 四處傳 `&input`、`player_poster_controls_allowed` 傳 `&self.tick_input`）只改呼叫那一行 |
| E | `current_native_hotel_input`（`r8`，隨 `campInput` 補移植） | `(enter: bool)` | `(input: &TickInput, enter: bool)` | 同上 |
| E | `Game::snapshot_native_town_source` | `(&mut self)` | `(&self)` | Go 不改寫 `g` |
| E | `NativeTownFrameSource::compose` | `(&mut self, fill: Option<&u8>, cursor, font: &mut fdtxt::Font)` | `(&self, fill: Option<u8>, cursor, font: Option<&fdtxt::Font>)` | Go 先複製 `scene` 再改背景；`*byte` 只讀；`font` 可為 nil |
| E | `Game::compose_native_town_frame`、`…_with_background`、`…_layers` | `(&mut self)`，`fill: &mut u8` | `(&self)`，`fill: Option<u8>` | 同上 |
| E | `Game::native_shop_state` | `-> (Option<campaign::NativeShopAssets>, …)` | `-> (Option<&campaign::NativeShopAssets>, …)` | Go 回傳指向 `nativeShopUI` 的指標；每幀合成不複製整份商店素材 |
| E | `Game::snapshot_native_preparation_transition` | `source: &mut [u8]` | `source: &[u8]` | 只讀、複製 |
| E | `Game::bind_modern_facility_service_menu` | `Option<&mut NativeClassUIJob>`、`Option<&mut NativeChurchUIJob>` | `Option<&NativeClassUIJob>`、`Option<&NativeChurchUIJob>` | 只讀 `frames`／`restore` |
| E | `NativeServiceMenuPresentation::compose` | `(&mut self)` | `(&self)` | 只讀接收者 |
| E | `Game::capture_modern_facility_confirmation_source`、`Game::freeze_modern_facility_list_writer` | `compose: Option<Box<dyn FnMut(&mut Game) -> (Vec<u8>, bool) + Send>>` | `compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool)` | Go 的 `compose` 是讀 `g` 的方法值，只在本次呼叫內重複呼叫、不存起來 |
| E | `capture_modern_facility_list_text`、`Game::compose_modern_shop_list_marker`、`Game::compose_modern_facility_marker` | `compose: &mut dyn FnMut() -> (Vec<u8>, bool)` | `compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool)` | `compose` 要讀 `Game`，而這些函式在呼叫期間換掉 `Game` 的素材欄位 |
| 階段 3 | `Game::growth_roll_observer`（欄位） | `Option<Box<dyn FnMut(&mut Game, UnitIdx, u16) -> u16 + Send>>` | `Option<battle::Callback<dyn Fn(&battle::Unit, u16) -> u16 + Send + Sync>>` | Go 把同一個 func 交給 `st.NativeGrowthRollObserver`（`main.go:4088`）；見「R4 階段 3 整合紀錄」 |

## R4 階段 2：A 組（主迴圈、啟動、標題與開場）

2026-11-14，代號 `r4a`，合併基準 `451620de`。範圍是 `PORTING.json` 裡 `group` 為 `A` 的 156 個函式（含 `main.go` 的 69 個），
另加 Go `Layout`（`r8`，只回傳 640×400，照移）。

### 移植結果

| 項目 | 數量 |
|---|---|
| A 組函式 | 156 個全部有本體；另隨呼叫端補移植 7 個 `r8` 小函式（下表） |
| 整個本體是 `todo!()` 的 | 3 個：`draw_battle_scene`（R5）、`load_hd_regional_fonts`（R6）、`draw_modern_battle_panel_ink`（R6） |
| 部分是 `todo!()` 的 | `draw`（重設本幀旗標之後是 R5）、`update`（截圖模式設定是 fd2-tools；第一章沒有的分支是 R8）、`load_game`（HD 主題 R6；截圖與結局預覽的環境變數分支 R8）、`enter_node`（物品閘門／合成／原生結局節點 R8）、`title_update`／`apply_title_menu_event`（LOAD 讀檔槽、CONTINUE、戰敗後重新開始 R8）、`modern_hd_*` 與 `poll_modern_theme_load`（HD 開啟後的分支 R6）、`face_for`／`width`（沒有注入量測器時 R5）、`bind_command_learn`（設了測試觀察者時，共用變更） |
| `todo!` 分類 | R5 5、R6 14、R8 35、fd2-tools 2、共用變更 1 |

R8 的 `todo!` 都在第一章重播沒有執行到的分支上（呼叫的函式在 `PORTING.json` 標 `r8`）：F2～F12 的玩家設定鍵、F5／F9 快速存讀、
敗北、結局、第二十章以後的章節演出、物品閘門與合成節點、ESC 輪選單位等。

隨呼叫端補移植的 `r8` 函式（A 組函式需要它們，本體照 Go）：

| Go | Rust | 呼叫端 |
|---|---|---|
| `audio.go:musicRenderPath` | `Game::music_render_path`（私有） | `play_bgm_count` |
| `audio.go:playPCMVoice` | `Game::play_pcm_voice`（私有） | `play_raw`、`play_sfx` |
| `title.go:titleLogoTransitionIndex` | `title_logo_transition_index` | `try_skip_title_cut_step` |
| `run_log.go:runLogNode` | `Game::run_log_node`（私有） | `trace_run_log` |
| `main.go:defaultChapterStoryScript` | `enter_node` 內的區域函式 | `enter_node` |
| `main.go:(*atkAnim).beginCounterStage` | `AtkAnim::begin_counter_stage`（私有） | `step_attack_presentation_tick` |
| `main.go:Layout` | `Game::layout` | Ebiten 主迴圈（外殼） |

Rust 新增、沒有 Go 對應的工具（都在 A 組的檔，其他組可用）：`assets.rs` 的 `join_path`、`go_int_slice`、`color_palette_from_nrgba`、
`nrgba_palette_from_color`、`picture_from_indexed`、`picture_from_paletted`、`indexed_frame`、`crop_picture`、`decode_png_picture`；
`modern_hd_title_interface.rs` 的 `sha256_hex`；`font.rs` 的 `rect_dx`／`rect_dy`／`rect_empty`；`main.rs` 的 `ERR_TERMINATION`、
`Game::update_frame`、`center_camera_on_cursor`、`shot_termination`、`tile_aligned_story_map`、`materialize_story_native_map_view`、
`current_node_type_is`、`load_numbered_frames`、`scan_numbered_frame`。`main.rs` 新增的私有函式都緊鄰 A 組的函式，不動其他組的位置。

### 虛擬時鐘

Go 主迴圈的時間有兩層：Ebiten 以 `SetTPS(60 × speed)` 決定每秒呼叫幾次 `Update`（`main.go:13475`、`modern_hd_presentation.go:83`），
`gameNow()` 再把牆鐘差乘 `speed`（`player_game_clock.go:17`）。穩態下每次 `Update` 的遊戲時間恰好前進 1/60 秒，速度只改變每秒跑幾次
`Update`。Rust 照這個關係，牆鐘換成 `Game::virtual_now`：

| 項目 | 規則 |
|---|---|
| 誰推進 | 驅動端持有 `VirtualFrameClock`（`player_game_clock.rs`），每個邏輯幀（每次 `update` 之前）呼叫一次 `Game::advance_virtual_frame` |
| 每幀前進多少 | 虛擬牆鐘前進 `1e9 / (60 × speed)` 奈秒；除不盡的部分以 `1/(60 × speed)` 奈秒為單位累積，速度固定時每 `60 × speed` 幀牆鐘恰為 1 秒 |
| 速度從哪裡來 | `normalize_player_speed(player_clock.speed)`，即 Go `syncPlayerClockSpeedAt` 寫入、`SetTPS` 讀的同一個值；越界照 Go 視為 1 |
| 速度倍率怎麼套 | 照 Go 由 `PlayerGameClock::sample` 把牆鐘差乘 speed，所以每幀遊戲時間是 1/60 秒（逐幀誤差小於 speed 奈秒） |
| 起點 | `VIRTUAL_CLOCK_ORIGIN` = 1 秒。Go 的 `time.Now()` 不會是零值，而 `playerGameClock.sample`、各演出工作的 `started.IsZero()` 都把零值當「尚未開始」 |
| 讀取 | `game_now()` 讀 `virtual_now`；BIOS 時鐘（`NativeBIOSClock`）與所有收 `now` 參數的函式都從 `game_now()` 取值 |
| 截圖決定性時鐘 | Go `FD2_SHOT_DETERMINISTIC=1` 的 `time.Unix(0, frame × 16666666)` 改成 `VIRTUAL_CLOCK_ORIGIN + frame × 16666666`，相鄰幀的差相同 |

速度改變時，未滿 1 奈秒的累積餘數沿用新分母，誤差小於 1 奈秒。單元測試在 `player_game_clock/player_game_clock_test.rs`：起點非零、
速度 1 時 60 幀恰為 1 秒、速度 1～4 每幀遊戲時間 1/60 秒且 `60 × speed` 幀恰為 `speed` 秒、越界速度、60 幀驅動 BIOS 時鐘跨 18 tick。

### 輸入

- `update`、`title_update` 等只讀 `self.tick_input`。`update` 開頭複製一份本幀輸入，整個函式用同一份（Go 每次查 `inpututil` 也是同一幀的值）。
- `inpututil.AppendJustPressedKeys(nil)` 非空 → `TickInput::any_just_pressed`；`inpututil.KeyPressDuration` → `TickInput::key_press_duration`
  （共用變更：`TickInput::press_duration`）。`key_repeat` 改收 `&TickInput`。
- Go `inpututil.AppendJustPressedTouchIDs`（點格移動游標，`main.go:9087`）沒有移植：`TickInput` 沒有觸控，座標換算 `playerTouchCoordinates`
  是 `r8`。列為共用變更需求，R5 接上。
- Alt+Enter 的 `ebiten.SetFullscreen` 改設 `Game::fullscreen_toggle_requested`（共用變更），外殼讀取後清除。
- `ebiten.Termination` 對應 `ERR_TERMINATION`；`update` 回傳 `Err(e)` 且 `e.is(&ERR_TERMINATION)` 表示正常結束。

### `Update` 的 `defer`

Go `Update` 開頭排了四個 `defer`：`syncBalanceState`、清除玩家面板請求旗標、`recordInputAuditState`、`traceRunLog`，在每條 return 路徑上依
後進先出執行。Rust 把本體放在私有的 `update_frame`，`update` 在它回來後依 `traceRunLog` → `recordInputAuditState` → 清旗標 →
`syncBalanceState` 的順序呼叫（Go 的 panic 路徑不移植）。

### Draw 中改狀態的位置

階段 3 要定義「呈現請求與回報」介面。下列是 Go `Draw`（`main.go:9355`..`10188`）與 A 組繪圖函式裡改寫流程狀態的地方。Rust 的 `draw` 只做
第 1、3 項，其餘停在 `todo!("R5: …")`；表中屬於別組的旗標由該組的 `draw*` 函式設定。R5 階段 1 起 `draw` 是完整的分派骨架，
見「R5 階段 1」的「`Game::draw` 分派骨架」。

| # | Go 位置 | 改寫 | 階段 3 的對應 |
|---|---|---|---|
| 1 | `main.go:9356`..`9368` | 每幀開頭清 `nativeMapPresented`、`movementPanelDraw`、`nativeInterfaceHUDVisible`、`modernHDOverlay`、`modernHDScene`、三個 HD 名冊、`modernHDPanelPortraits`、`modernHDBattleVisible`、`modernHDWorldVisible`、`modernHDTimedDialogueVisible`；呼叫 `syncModernHDBattleOwner` | Rust `draw` 已移植；無畫面驅動端每幀也要做（或改成呈現回報的開頭） |
| 2 | `main.go:9369`..`9371` | HD：`modernHDMapGPU.BannerName = ""` | R6 |
| 3 | `main.go:9372` | `beginModernHDText`：清 `modernHDText`，HD 介面時把字型的 `hd` 指向本幀文字框 | 忠實模式只清欄位（已移植） |
| 4 | `main.go:9386`..`9389`（defer） | `nativeTurnStaging.drawn = true`（非 indexed 的 flash 階段） | `stepNativeTurnStaging` 等這個旗標才前進，呈現回報要設 |
| 5 | `main.go:9391`（defer） | 說明畫面時 `clearModernHDText` | HD 文字層，R6 |
| 6 | `main.go:9409` 等約 30 處 | `captureShot`：截圖模式存 PNG 並設 `shotTaken`，下一次 `Update` 回傳 `Termination` | 截圖模式（fd2-tools） |
| 7 | `main.go:9420`..`9706` | 各原生演出的 `draw*` 回傳 false 時呼叫 `failNative…Presentation`（ch20 天空之鑰、ch23、2189A、單位登場、ch28、24B4D、AI 指令修飾、指令 0～35、AI 物品） | 呈現失敗要回報給流程，否則演出不收尾 |
| 8 | 各 `drawNative…Presentation`（B／C／D 組） | 演出工作的 `drawn`／`presented` 旗標（指令環、指令 0～35、補血、修飾、物理攻擊前奏 `preludeDrawn`、尾段 `leadDrawn`、24B4D 的 `transitionReveal.drawn`、spawn intro、索引轉場、調色盤漸變等） | 對應的 `step*` 等旗標才前進；這是 120「畫過才推進」的主體 |
| 9 | `main.go:9768` | END 回收畫不出來時 `cancelNativeEndTurnRecovery` | 同 7 |
| 10 | `main.go:9780`..`9783` | AI 閒置回收畫不出來時 `restoreNativeAIIdleRecoveryRange`、清 `nativeAIIdleRecovery`、寫 `loadErr`、`aiBusy = false` | 同 7 |
| 11 | `main.go:9817` | 建立 `storyView` 離屏畫布（快取） | 畫面資源，R5 |
| 12 | `main.go:9958` → `drawNativeMapFrame`（`main.go:12451`，C 組） | `composeNativeMapFrame`：取 `gameNow`、推進原生地圖 BIOS 時鐘與地形／單位相位、合成整幀並發布 `nativeMapVGA`；設 `nativeInterfaceHUDVisible`、`nativeMapPresented = true`；首次顯示回合橫幅時複製 `bannerFrame` | **影響流程計時**：原生地圖時鐘只在合成時推進（`advance_native_map_clock` 只從合成交易呼叫）。無畫面驅動端每幀要照 Go `Draw` 的條件執行合成 |
| 13 | `main.go:10026`..`10027` | HD 對話框外框準備失敗寫 `loadErr` | R6 |
| 14 | `main.go:10046` | 對話框漸層 `dlgGrad` 快取 | 畫面資源，R5 |
| 15 | `main.go:10089` | HD：`modernHDOverlay` | R6 |
| 16 | `main.go:10159` | 指令環已在原生整幀中時 `markActionOverlayDrawn`（否則在 `drawRing` 內設） | 指令環動畫等這個旗標前進 |
| 17 | `main.go:11280`（`drawBattleScene`） | 物理攻擊面板畫不出來時寫 `loadErr` | 同 7 |

### 音訊

- `AudioVoice`（共用變更：加 `encoded`、`looping`）記錄播放請求：`source`（BGM 是檔案路徑，音效是 `"pcm"`）、`encoded`（編碼後位元組）、
  `looping`（BGM loop count 0）、`playing`（建立時為 true，外殼播完設 false）、`closed`。
- 音效庫與 `sfx*` 欄位保存**編碼後**的 OGG／WAV 位元組；Go 在載入時解碼成 PCM，Rust 的解碼在 R5（`fd2-app`）。
- `title_ani1_voice`、`native_physical_voice` 改成 `Option<SfxVoice>`（共用變更，Go 介面值可為 nil）。
- `step_sfx_voices` 丟棄 `!is_playing()` 的 voice；無畫面驅動端要回報播完，否則佇列會一直累積。

### 字型

`Font` 有 `measure: TextMeasurer`（`TextMeasure`：`ascent`、`bound_string`、`has_glyph`，R5 r5f 加 `draw_text`、`draw_alpha`，對應 Go 的
opentype face、`text.BoundString`、`sfnt.GlyphIndex`、`text.DrawWithOptions`、`font.Drawer`）。R5 r5f 起 `load_font_sized` 解析字型成功就注入
`XImageMeasure`（`skrifa`／`swash`，見「R5 階段 2：r5f」）；沒有字型檔時 `width` 照 Go 回 0，帶 `sf` 卻沒有量測器的 `Font` 只能手動組出，
`face_for` 直接 panic，不以猜測的寬度斷行。依家族名稱選區域字型（`hdFonts`）只給 HD 用，在 R6。
`rune_breakable` 的 Han／Hiragana／Katakana／Hangul 判斷放在 `src/go_unicode.rs`，是教訓 `rust-port-no-go-stdlib` 的第四項具名例外
（2026-11-15 使用者同意）：表格照 Go 1.22.12 `unicode.Scripts`（Unicode 15.0.0），`is`／`is_in` 對應 `unicode.Is`／`In`。2026-11-15 以
`fd2-go-test-local` 容器列印 Go 的四張表，與 Rust 表逐列比對 54 列相同。

### A 組：跨組介面

`stepBattleWalk`（A）與 `stepBattleWalkSegment`（B）：Go 的 `w` 與 `g.walk` 是同一個指標，segment 內 `nativeCh12UpWalkFrame` 讀 `g.walk`、
`beginNativeSystemGroupMarchFieldEvent` 比對 `g.walk != walk`、錯誤路徑寫 `g.walk = nil`，`finish` 閉包要 `&mut Game`。骨架的
`(w: &mut WalkAnim, finish: &mut dyn FnMut(i64))` 無法同時滿足。A 組在本工作樹把 B 的骨架簽名改成
`(&mut self, finish: &mut dyn FnMut(&mut Game, i64)) -> bool`：walk 留在 `self.walk`，segment 以 `self.walk.as_mut()` 存取，在 Go 呼叫
`finish(pose)` 的地方呼叫 `finish(self, pose)`；`finish` 開頭把 walk 取出（呼叫當下 `g.walk == w`）。整合時與 B 組的實作對齊。

`OFFICIAL_LOCALE_CONTRACT`（A）：Go `native_system_info_locale.go:14` 的 `init()` 在套件初始化時加入 68 個 `battle.info.*` 鍵，骨架沒有產生
`init`。A 組在這個變數的初始式呼叫 `system_info_locale_contract()`（C 組，`todo!()`），C 組合併前載入官方語系會停在那裡。

### 共用變更需求

本工作樹已以最小改動先做（主代理整合時決定採用）：

| 項目 | 原因 | 寫法 |
|---|---|---|
| `TickInput::press_duration` 與 `key_press_duration`、`any_just_pressed` | `keyRepeat` 讀 `KeyPressDuration`；多處「任意鍵」 | `support.rs`，`BTreeMap<Key, i64>` |
| `AudioVoice::encoded`、`AudioVoice::looping` | 外殼要知道播什麼、BGM 是否循環 | `support.rs` |
| `Game::title_ani1_voice`、`Game::native_physical_voice` 改 `Option<SfxVoice>` | Go 介面值可為 nil | `main.rs` 欄位型別 |
| `Game::fullscreen_toggle_requested`（新欄位） | `SetFullscreen` 是外殼的事 | `main.rs` |
| `MapData` derive `Deserialize` | `loadMap` 讀 `map.json` | `main.rs`，`[]byte` 欄位用 `battle::go_bytes` |
| `step_battle_walk_segment` 簽名（B 的函式） | 見上節 | `main.rs` |

未做、需要主代理決定：

| 項目 | 原因 | 建議 |
|---|---|---|
| `TickInput` 加觸控（本幀點擊的邏輯座標） | Go 點格移動游標 | `touches: Vec<(f64, f64)>`，外殼先做 `playerTouchCoordinates` 的換算 |
| `Game::growth_roll_observer` 改成 `State::native_growth_roll_observer` 的型別 | Go 把同一個 func 交給 `battle.State`；Rust 兩邊型別不同，`bind_command_learn` 有設定時停在 `todo!` | `Option<battle::Callback<dyn Fn(&battle::Unit, u16) -> u16 + Send + Sync>>` |
| TTF 量測 | 斷行與名稱寬度影響對話分頁 | 由 `fd2-app` 注入 `TextMeasure`；無畫面重播若要與 Go 同寬，需要與 `golang.org/x/image/font/opentype` 同結果的量測 |
| `fd2_campaign::go_filepath` 公開 | 路徑 Join 的詞法 Clean | 目前 `pub(crate)`；A 組改用 `std::path`（只略過空段），呼叫端只傳固定相對路徑 |

### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `load-game-seed-no-wall-clock` | 沒有 `FD2_SEED` 時 Go 用 `time.Now().UnixNano()`，Rust 用 `VIRTUAL_CLOCK_ORIGIN` 的奈秒值 | 不讀主機時間；要不同種子的外殼設 `FD2_SEED` 或替換 `rng` |
| `audio-decode-deferred` | Go 在載入時把 OGG／WAV 解成 PCM，解不開就拒收；Rust 只檢查編碼位元組非空 | 損壞音檔改在 R5 播放時才發現 |
| `run-log-no-wall-timestamp` | Go `log.Printf` 帶主機時間前綴，Rust 不寫 | 只影響 run log 文字 |
| `run-log-panic-hook` | Go 在 Windows 以 `SetStdHandle` 把行程 stderr 導向 `fd2-run.log`，runtime 崩潰堆疊因此入檔；Rust 改裝 panic hook 寫 panic 訊息與回溯，不轉向 stderr，`eprintln!` 仍寫原本的 stderr；啟動行也不寫主機時間與 Go runtime 版本 | 只影響 run log 內容 |
| `hd-title-seal-bytes` | HD 標題與讀檔槽的 `seal` 是 Rust 自訂位元組序列的 SHA-256，不是 Go `json.Marshal` 的 | `seal` 只和自己比對 |
| `locale-contract-map-order`、`figani-delays-map-order`、`party-roster-map-order` | Go `range` map 隨機，Rust 依鍵排序 | 只在同時有多個錯誤或名冊 identity 重複時，回報的項目不同 |
| `figani-meta-pair-length` | Go `[2]int` 接受長度不是 2 的 JSON 陣列，Rust 整份視為解碼失敗 | 正式匯出檔都是長度 2 |
| `go-stdlib-error-text` | 讀檔、JSON、PNG 的錯誤文字是 Rust 的（教訓 `rust-port-no-go-stdlib`） | 接受與拒收相同 |
| `story-walk-callback-view` | `stepStoryWalks` 迴圈中延續看到的 `story_walks` 是空的（Go 看到原長度）；延續推入的工作照 Go 在迴圈結尾被丟掉（`main.go:947`） | 目前沒有延續讀 `storyWalks` |
| `asset-glob-subset` | `filepath.Glob` 只實作「最後一段含 `*`」 | 三個呼叫端的樣式都是這種 |
| `map-json-key-case` | Go `json.Unmarshal` 的鍵比對不分大小寫，Rust 只認標籤上的寫法 | 正式匯出檔與標籤相同 |

`NORMALIZATIONS`：無（A 組沒有黃金差分）。

### A 組測試

`tools/rust_game_test.sh`（`FD2_REQUIRE_ORIGINAL=1`，輸出沒有「略過」）：72 個測試，63 通過、9 個 `ignore`。

| ignore | 等 | 原因 |
|---|---|---|
| `official_locales_satisfy_contract`、`locale_message_reports_missing_catalog_and_bad_keys` | C | `OFFICIAL_LOCALE_CONTRACT` 初始式呼叫 `system_info_locale_contract` |
| `test_play_raw_retains_real_audio_player`、`test_fm_and_mt32_tracks_decode_and_switch_at_runtime`、`test_unknown_catalog_track_does_not_mutate_current_bgm` | C | `current_native_system_options` |
| `test_separated_title_fdother_matches_fixed_archive` | E | HD 選單凍結呼叫 `modern_hd_native_text_color` |
| `test_game_materializes_editable_native_map_runtime` | B | `sync_native_map_view` |
| `test_native_nested_system_exit_publishes_ebiten_termination`、`update_runs_deferred_cleanup_on_early_return` | E | `update` 開頭的 `native_modifier_held` |

移植範圍：測試檔名對應 A 組 Go 檔的測試（`player_game_clock`、`native_bios_clock`、`player_battle_speed`、`player_hd_quality`、`title_menu_state`、
`audio_voice`、`separated_command_sound`、`separated_ui_assets`、`text_wrap_segments`、`font`、`font_scale`、`modern_hd_title_interface`），以及
以 A 組 `main.go` 函式為主題的測試（`atk_animation_test.go`、`beatrunner_test.go` 的隊伍同步／排序／篩選、`persistent_native_command_test.go`、
`native_map_presentation_test.go`、`native_continue_handoff_test.go` 的 Termination）。`Update`、`loadGame`、`enterNode`、`resetBattle` 被其他主題的
Go 測試當驅動用（以函式名掃描，共 460 個 Go 測試直接引用 A 組函式），那些測試的主題屬於別組，由主題組或階段 3 移植。

未移植的 A 組檔案測試：

| 類別 | 測試 | 原因 |
|---|---|---|
| R5（畫面或真字型量寬） | `TestFontUserScaleChangesMeasuredWidth`（`font_scale_test.go:99`）、`TestLocalizedDialogueWrapKeepsEnglishWordsWhole`（`text_wrap_segments_test.go:71`）、`TestLocaleDialogueCorpusNeverSplitsWords`（`text_wrap_locale_corpus_test.go:19`）、`TestModernHDTitleInterfaceRuntimeGPU`（`modern_hd_title_interface_gpu_test.go:450`）、`TestModernHDTitleInterfacePrototype`（`modern_hd_title_interface_prototype_test.go:88`）、`TestHDTextureQualityBattleGeometryGPU`（`player_hd_quality_gpu_test.go:108`）、`TestHDTextureQualityKeepsSourceAndAlpha`（`player_hd_quality_test.go:12`）、`TestTitleScrollPalettePulseMatchesNativeRowWindows`、`TestTitlePublisherScheduleAndBrightness`（`title_menu_state_test.go:110`、`129`，繪圖用的 `r8` 函式）、`TestOriginalInterfaceKeepsHDPanelPortrait`、`TestInterfaceBattlePanelSelectionKeepsNativePixels`、`TestInterfaceSystemInfoWithOriginalArtwork`、`TestInterfaceStatusWithOriginalArtwork`（`player_interface_test.go:49`、`89`、`128`、`151`） | 量寬由外殼注入；或斷言畫面像素 |
| R6（HD 切換） | `TestIndependentInterfaceFourModesKeepArtworkAndBattle`、`TestInterfaceRejectsBeforeChangingModeOrArtwork`、`TestInterfaceSettingsSurviveLocaleAndAudio`（`player_interface_test.go:12`、`36`、`62`）、`TestFirstThemeSwitchLoadsInBackgroundAndAppliesOnce`、`TestBackgroundThemeLoadFailureLeavesFaithfulMode`、`TestFirstInterfaceSwitchDefersWhileThemeLoads`（`player_theme_loader_test.go:38`、`74`、`89`）、`TestModernHDTitleInterfaceSources`、`TestModernHDTitleLoadSlotsChromeSource` 與 `TestModernHDTitleInterfaceRejectsSource` 的前半（`modern_hd_title_interface_test.go:25`、`173`、`98`）、`TestHDQualityRasterCoordinatesAndSceneryCache`、`TestHDTextureQualitySettingsAndToolbar`（`player_hd_quality_test.go:45`、`80`） | 經 `setInterfaceMode`／`cycleTheme`／HD 繪製 |
| 改寫環境變數 | `separated_ui_assets_test.go` 的 3 個（`:133`、`:184`、`:193`）、`separated_command_sound_test.go:51`、`:79`、`assets_test.go` 的 3 個（`:39`、`:52`、`:71`）、`packaged_startup_test.go` 的 3 個（`:9`、`:38`、`:83`）、`title_menu_state_test.go:339`、`:387`、`:398`、`player_game_clock_test.go` `TestPlayerSpeedIsSeparateFromCampaign`、`player_battle_speed_test.go:32` | `t.Setenv`：Rust 2024 的 `std::env::set_var` 是 `unsafe`，工作區 `forbid(unsafe_code)`。對真實素材包的對應測試已另寫 |
| `r8` 函式 | `player_battle_speed_test.go` 的 `:9`、`:57`、`:94`、`:101`、`font_scale_test.go:10`、`:64`、`title_menu_state_test.go:165`、`:194`（`decode…`；雜湊已併入 `test_separated_title_publisher_matches_fixed_archive`）、`:349`、`:453`、`audio_voice_test.go:59` | 受測函式第一章沒有執行到，骨架沒有產生 |
| 別組主題 | `audio_voice_test.go` 的物理演出 7 個（`:129`..`:283`，D 組）、`TestPlayTitleStartThroughChapterOneToTown`（`native_title_to_town_test.go:689`，整合） | 主題屬於別組或階段 3 的重播 |
| 逐句譯文核對 | `story_locale_test.go` 13 個（`TestReviewed…`、`TestAllRuntimeStoriesMatchCanonicalLineIdentities` 等） | 測的是受版控的譯文資料；`load_story_script_with_identity_at` 與 `localized_story_text` 的行為已有對應測試。逐句清單可交由較低成本的子代理照抄 |

黃金差分：A 組沒有加。`title_update` 的開場排程、`step_attack_presentation_tick` 等收 `now` 的工作要等 B～E 合併後才跑得完整，適合在
階段 3 以重播檢查點比對。

### fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate。`battle::Unit`／`battle::State` 有私有欄位，結構字面值不能用 `..Default::default()`，改成先 `default()` 再逐欄寫入。
`fd2_campaign::go_filepath` 是 `pub(crate)`，見共用變更需求。

## R4 階段 2 F 組：存讀檔與設定（2026-11-14）

- `PORTING.json` 的 F 組 28 個函式全部移植，沒有剩下 F 組的 `todo!()`。同檔另外移植原標 `r8` 的
  `savePath`、`validateSavePartyTopology`、`saveGame`、`loadGame`、`loadGameFromSlot`、`loadJSONGameFromSlot`、
  `saveSettings`、`nativeHotelNodeForTown`、`restoreBalanceSavedState`：120 的 R4 完成條件要能讀 Go 版存檔，
  `confirmTitleLoadSlot` 的 JSON 分支與 Go 測試都經過它們。`PORTING.json` 的狀態沒有改（不在 F 組可改的檔），
  由主代理整合時更新。
- 新型別：`SaveData`、`BattleSnapshot`（Go `battle_snapshot.go:20`；該檔沒有子模組，型別先放 `save.rs`）。
  JSON 輔助：`go_json_marshal_indent`（Go `json.MarshalIndent(v, "", " ")`，serde_json `PrettyFormatter` 縮排一格）、
  `go_json_unmarshal_zero`（零值起點的 `json.Unmarshal`：頂層 `null` 得零值、頂層陣列拒收）、
  `go_json_int_key_map`（整數鍵 map 依十進位字串排序寫出）、`go_json_balance_options`（`BalanceOptions` 以 Go 的鍵順序寫出）、
  `settings.rs` 的 `go_json_float64`（整數值的 `float64` 寫成 `1` 而不是 `1.0`）與 `go_json_unmarshal_settings`
  （`loadSettings` 起點上的解碼：沒寫或寫 `null` 的欄位保留起點，重複鍵取最後一個）。都是 serde 的欄位層寫法，
  沒有移植 `encoding/json`。
- 停在 `todo!()` 的地方：
  - 別組：A（`user_data_path`、`asset_path`、`separated_asset_path`、`locale_message`、`enter_node`、
    `freeze_modern_hd_title_load_slots`、`load_native_battle_palette`、`normalize_player_speed` 等正規化、
    `Font::set_user_scale`）、C（`current_native_system_options`、`clear_native_player_movement`、
    `clear_native_item_panel`）、E（`reset_native_shop_ui_pulse`、`reset_native_church_ui_pulse`、
    `reset_native_class_ui_pulse`）。
  - R8：`saveGameToSlotFrom` 的戰鬥中分支（`captureBattleSnapshot`）、`loadJSONGameFromSlot` 讀到
    `battle_snapshot` 時的 `validateBattleSnapshotNode`／`applyBattleSnapshot`。三個函式在 `battle_snapshot.go`，
    第一章受控流程沒有執行到，骨架沒有子模組。存檔的 `battle_snapshot` 已能讀回、照原樣寫出（黃金涵蓋）。
- Go 的 nil 與空：`saveData.items`、`flags` 沒有 `omitempty`，`SaveData` 用 `Option` 區分。從 `Game` 存檔時
  `items` 空的寫 `null`（Go 版 `items` 只由讀檔設定，平常是 nil），`flags` 寫 `{}`（Go `NewRunner` 建立非 nil map）。
- map 迭代順序：`validateSavePartyTopology`、`readBalanceSidecar` 與 `BalanceOptions.Validate` 在多筆違規時 Go 報哪一筆
  隨 map 順序而定，Rust 依鍵升冪。黃金在 Go 端重跑 300 次收集所有可能的錯誤，Rust 的結果必須是其中之一。
- `restoreNativeChapterSlot`：Go 讓 `g.partyRoster` 等欄位與 `nativeChapterRestore` 共用同一份 map；
  `nativeChapterRestore` 之後只當旗標讀（`main.go:3044`、`3188`、`3930`），Rust 存複本。

### 測試

- 移植 Go 測試 21 個：`save_test.go` 12、`settings_test.go` 2、`font_scale_test.go` 1、`balance_save_test.go` 2、
  `native_load_slots_ui_test.go` 4；另有 F 組補充測試 5 個（標「F 組補充」）與黃金差分 2 個，共 28 個。
  `tools/rust_game_test.sh` 在 `FD2_REQUIRE_ORIGINAL=1` 下 11 通過、17 ignore、沒有略過。ignore：等 A 10 個、
  等 A、C 4 個、等 A～E 1 個（`campaign_save_load_restores_town_boundary_and_party`）、黃金差分 2 個（由
  `tools/rust_golden_save.sh` 以 `--ignored` 執行，其中 `golden_save_settings_loaded_matches_go` 另等 A）。
- 改環境變數的 Go 測試（`t.Setenv("XDG_DATA_HOME"|"FD2_NATIVE_SAVE")`）：工作區禁止 `unsafe`，`set_var` 不能用，
  改由 `save/f_test_env.rs` 的 `f_child_env` 在子行程重跑該測試並傳入環境變數。
- 不在這裡移植的 Go 測試（都不需要畫面，所以不列 R5）：
  - `native_current_save_test.go` 的 3 個測試先呼叫 `buildNativeCurrentSaveStored`（`r8`），R8 移植。
  - `settings_test.go:11` 測 A 組語系目錄；`balance_save_test.go` 前兩個測 A 組 `player_balance.go`；
    `font_scale_test.go` 其餘 3 個測 A 組 `Font`、R8 的 `cycleFontScale` 與真字型量寬。
  - `native_chapter_slot_restore_test.go`、`native_continue_handoff_test.go` 與各章流程測試也經過 F 組函式，
    但測的是整段讀檔流程（`enterNode`、CONTINUE、整備），屬於呼叫端各組與階段 3 的整合。
- R5 測試清單：F 組沒有需要畫面的測試（`drawNativeLoadSlots` 是 `r8`，不在骨架）。

### 黃金差分

`tools/rust_golden_save.sh`：Go 端 `remake/cmd/fd2/rust_golden_save_test.go`（`TestRustGoldenSave`，只在
`FD2_RUST_GOLDEN_SAVE_OUT` 設定時執行、只輸出資料）連跑兩次、SHA-256 必須相同；Rust 端
`src/game/save/golden_save_test.rs`。`fd2-game` 的函式與型別是 `pub(crate)`，`tests/` 的整合測試看不到，所以
黃金比對放在 crate 內的單元測試，以 `#[ignore]` 擋在一般 `cargo test --lib` 之外。

| 項目 | 內容 |
|---|---|
| 黃金檔 | `work/rust-build/golden/fd2-game-save-r4f-v1.json`，349 個案例，SHA-256 `dab44975b1397534f88679fee5fdc490f1558f9725d9d7ee9138028ac1169faa`（go1.22.12，Go 端連跑兩次相同） |
| 存檔 196 | Go 寫出的固定與固定種子隨機 `saveData` 164 份（含 JOIN 建構器建立的真實持續隊伍單位）、手寫讀取端輸入 23 份、第一章戰鬥中 F5 存檔 2 份（附戰場快照）、真實 Go 版存檔 7 份 |
| 設定 80 | Go 寫出的 64 份、手寫 14 份、真實設定檔 2 份；比零值起點與 `loadSettings` 起點的解碼及重新寫出的位元組 |
| 附檔 45、附檔鍵 28 | `readBalanceSidecar` 的接受／拒收與錯誤文字、讀回與重新寫出；`balanceSaveKey` 的鍵與錯誤 |
| 存檔位元組 | 191 份接受的存檔由 Rust 重新寫出全部與 Go 逐位元組相同（#319 修正後；之前 127 份只在 battle 套件子樹不同，見下方「fd2-rules 缺口」）。設定與附檔逐位元組相同 |
| 竄改反向檢查 | 測試內對九類比對各改一個欄位（讀回金幣、名冊 HP、外層位元組、名冊單位的浮點寫法 `0`→`0.0`、nil 切片 `null`→`[]`、設定位元組、設定讀回、附檔錯誤文字、附檔鍵），全部被抓到 |

真實輸入（主工作區 `work/`，唯讀；大小與 SHA-256 寫進黃金檔）：

| 檔 | 大小 | SHA-256 |
|---|---|---|
| `ch01-flow-20261017/remake-full-r10/hotel-save.json` | 14825 | `190b9f8f614c69a4…` |
| `ch02-flow-20261017/remake-full-r4/hotel-save.json` | 17755 | `69d122a76091cb21…` |
| `ch03-flow-20261017/remake-full-r2/hotel-save.json` | 20475 | `5e4388d33faf7912…` |
| `hd1-feedback-20261104-r83/special-sources-r4/command30/fd2_save.json` | 88129 | `1363b356a9c411e5…` |
| `hd1-performance-60fps-20261105-r89/candidate-gui/user-data/fd2_re/fd2_save.json` | 12982 | `089b077b8d334bab…` |
| `hd1-performance-60fps-20261105-r89/candidate-gui/user-data/fd2_re/fd2_settings.json` | 146 | `8670d2eae96de202…` |
| `hd1-performance-60fps-20261105-r89/quality-normal-gui/user-data/fd2_re/fd2_settings.json` | 181 | `a171535e1465913f…` |
| `promo-v.1.0.0-20261017/r2/user-data/fd2_re/fd2_save.json` | 14864 | `e144fa57c6e4127f…` |
| `r4-stage0-20261114/parity-out/hotel-save.json` | 14825 | `190b9f8f614c69a4…`（與 ch01 r10 相同） |

`KNOWN_DIFFERENCES`（`save.rs` 的 `SAVE_JSON_KNOWN_DIFFERENCES`）：JSON 欄位名大小寫；battle 套件型別的純量 null；
型別錯誤時的部分填入（設定檔）；字串的 HTML 與控制字元跳脫；整數鍵的非標準寫法；作業系統錯誤文字；非有限小數；
巢狀結構欄位的陣列寫法；存檔與附檔 JSON 的重複鍵。`NORMALIZATIONS`：只剩讀回結果的 `party_join_order` 的 null 與 `[]`
（`omitempty`，位元組相同）；battle 子樹的正規化在 #319 拿掉。

### fd2-rules 缺口（F 組發現，2026-11-15 以 #319 修正）

Go 寫出的存檔由 Rust 讀回再寫出時，位元組原本只在 fd2-rules 型別的 serde 上不同（黃金統計，127 份存檔）：

| 型別 | 欄位 | Go | 修正前的 fd2-rules | 修正 |
|---|---|---|---|---|
| `Unit` | `OffX`、`OffY`、`Exp`（`float64`） | 整數值寫 `0` | `0.0` | `go_json_marshal_indent` 改用 `src/go_json_float.rs` 的 `GoJsonFormatter`（第五項具名例外） |
| `Unit` | `Spells`、`Inventory`、`Equipped`、`InventorySlots`、`NativeInventoryFlags` | nil 寫 `null`、空的寫 `[]` | `Vec` 不分 nil，寫 `[]` | 欄位改為 fd2-rules 的 `NilableVec` |
| `State`／`StateSnapshot` | `flags` | nil 寫 `null`、空的寫 `{}` | 空的寫 `null` | 欄位改為 `NilableMap`，快照照 Go `cloneMap` 保留 nil |
| `BalanceOptions` | `characters`、`skill_hit`（整數鍵） | 依鍵的字串排序 | 依整數排序 | F 組寫出時已改走 `go_json_balance_options` |

`NilableVec`／`NilableMap` 以 `Deref` 當成 `Vec`／`BTreeMap` 使用；重新指定整個欄位的地方照 Go 原檔選 nil 或非 nil：
`append([]T(nil), src...)` 用 `NilableVec::appended`（沒有元素時是 nil），`make` 與字面值用 `from_vec`，`= nil` 用 `nil()`。
修正後 191 份存檔與第一章章重播的 `hotel-save.json`（`190b9f8f…`）都與 Go 逐位元組相同。

### 整合紀錄（A＋F，2026-11-14）

- A（`2a714a36`）與 F（`e217df8b`）合併。兩組都把 `Game::locale_message` 的參數改成 `&[localization::FormatArg]`，保留 A 的本體；F 的簽名變更列併入上方表格。F 的呼叫端配合 A 的只讀簽名改成 `freeze_modern_hd_title_load_slots(Some(&assets), …)`。
- 合併後 8 個原本「等 A 合併」的測試通過，拿掉 ignore；其餘依實際停點改標等 B／C／E。`tools/rust_game_test.sh`：82 通過、18 ignore。
- 存檔黃金在主 checkout 重跑時，Go 端兩次輸出不同：第一章戰中 F5 存檔的快照含 BIOS 地圖時鐘、地形翻轉、單位位移、地圖循環與地形相位，隨牆鐘前進。黃金工具在兩次存檔前以 `rustGoldenPinSnapshotTiming` 把這些欄位固定成同一組值（只影響測試輸入）。修正後 Go 端連續四次輸出相同，SHA-256 `dab44975…`。

## R4 階段 2 C 組：戰場操作、指令環與敵方回合（2026-11-14）

代號 `r4c`，合併基準 `1310436e`。範圍是 `PORTING.json` 裡 `group` 為 `C` 的 83 個函式（含 `main.go` 的 22 個）。

### 移植結果

| 項目 | 數量 |
|---|---|
| C 組函式 | 83 個全部有本體 |
| 整個本體是 `todo!()` 的 | 1 個：`draw_native_end_turn_recovery`（R5，純繪圖；`job.drawn` 由呈現回報設） |
| 分支停在 `todo!()` 的 | R8 21 處、R6 4 處（見下） |
| 隨呼叫端補移植的 `r8` 函式 | 12 個（下表） |

R8 的 `todo!` 都在第一章重播沒有執行到的分支（呼叫的函式在 `PORTING.json` 標 `r8`，或整段是 `r8` 的演出）：`ring_input` 的 END 確認、系統設定、巢狀系統選單、系統游標選單、物品面板、原始指令格；`confirm` 的施法、物品目標、物品／傳送術目的地與原始指令 0..35 目標確認（含 2026-11-14 修正的 `awardNative*Experience` 經驗發放，R8 移植這些分支時照 v.1.1.12 的 Go 現行版本）；`finish_selected_wait` 的原版取寶提示；`inspect_native_player_unit` 的狀態頁；`native_action_overlay_state` 的巢狀選單；`step_native_system_end_turn` 收合延續的取寶、死亡獎勵與全軍移動；`start_native_raw_camp0_turn_events` 的 `beginNativeStagingJob` 與 `step_native_turn_staging` 的第二次呼叫。R6 是 HD：`compose_native_map_frame_buffers` 的 HD 地圖合成與 HD 介面 HUD、END 收合的 `bindModernHDFullReward`／`bindModernHDSystemConfirmation`（忠實模式下 `hd` 是 nil，不會進入）。

隨呼叫端補移植的 `r8` 函式（本體照 Go，放在各自的 C 組檔）：

| Go | Rust | 呼叫端 |
|---|---|---|
| `action_overlay_runtime.go:nativeSystemOverlayReady` | `Game::native_system_overlay_ready` | `confirm` |
| `modern_hd_full_reward.go:bindModernHDFullReward`、`modern_hd_system_confirmation.go:bindModernHDSystemConfirmation` | `Game::bind_native_system_end_turn_hd`（私有，忠實模式無動作，HD 分支 R6） | `step_native_system_end_turn` |
| `modern_hd_battle_panel_chrome.go:preserveNativePanelMarker` | `ModernBattlePanelText::preserve_native_panel_marker`（私有） | `raster` |
| `native_player_movement.go:restorePlayerMovementCursor` | `Game::restore_player_movement_cursor` | `ring_input` 的 ESC |
| `native_turn_staging.go:failNativeTurnStaging` | `Game::fail_native_turn_staging`（私有） | `step_native_turn_staging` |
| `native_indexed_transition.go:nativeDelayTicks`（B 組檔） | `native_delay_ticks_ms`（`native_turn_staging.rs`） | 回合演出、AI 物品／修飾演出的 500 ms 停留；另取名字避免與 B 組補移植的同名函式衝突，整合時可合併 |
| `native_end_turn_recovery.go:cancelNativeEndTurnRecovery` | `Game::cancel_native_end_turn_recovery` | `step_native_end_turn_recovery`；Go `Draw` 在 END 回收畫不出來時也呼叫 |
| `native_ai_idle_recovery.go:restoreNativeAIIdleRecoveryRange` | 併入 `Game::fail_native_ai_idle_recovery_commit`（私有） | `step_native_ai_idle_recovery` |
| `native_ai_item_presentation.go:failNativeAIItemPresentation` | `Game::fail_native_ai_item_presentation` | `step_native_ai_item_presentation`（Go `Draw` 也呼叫） |
| `native_ai_modifier_presentation.go:failNativeAICommandModifierPresentation` | `Game::fail_native_ai_command_modifier_presentation` | `step_native_ai_command_modifier_presentation` |
| `native_item_panel_ui.go:nativeItemRuntimeRecords`、`syncNativeItemRuntimeRecord`、`commitNativeAIItemTransaction` | 同名 | AI 物品演出的發布與取消 |

Rust 新增、沒有 Go 對應的工具：`native_player_movement.rs` 的 `go_copy`（Go 內建 `copy`）；`modern_hd_battle_panel_chrome.rs` 的 `rgba_rect`、`new_rgba_canvas`；`modern_hd_battle_panel.rs` 的 `same_panel_font`、`picture_from_rgba`；`native_map_unit_window.rs` 的 `NativeMapSelectionOverlay`、`NativeMapActionOverlay`；`main.rs` 的私有 `compose_native_map_frame_buffers`（緊鄰 `compose_native_map_frame_at_with_palette_cycle`）。

### C 組：呈現回報

Go 由 `Draw` 設下列旗標，對應的 `step*` 等旗標才前進；Rust 的流程端都不設，階段 3 的呈現回報介面要涵蓋（無畫面驅動端直接回報）：

| 旗標 | Go 寫入端 | 等它的流程 | 備註 |
|---|---|---|---|
| `action_overlay_drawn`（經 `mark_action_overlay_drawn`） | `main.go:10159`（指令環已在原生整幀中）、`drawRing`（`main.go:10240`、`10302`）、HD 的 `modern_hd_action_icon.go:74`、`modern_hd_map_gpu.go:581`、`588` | `step_action_overlay_lifecycle`：開合各四幀，每幀要一次回報 | `mark_action_overlay_drawn` 已移植，只在開合中（`action_overlay_blocks_input`）生效；回報就是呼叫它 |
| `NativeTurnStagingJob::drawn` | `drawNativeTurnStaging`（`native_turn_staging.go:503`）與 `Draw` 的 defer（`main.go:9386`） | `step_native_turn_staging` 的白閃 | `drawNativeTurnStaging` 在 PAN 階段**先合成整幀**再複製到 `job.vga`（`native_turn_staging.go:491`），影響流程，無畫面驅動端也要做 |
| `NativePlayerStatusState::drawn` | `drawNativePlayerStatus`（`native_player_input.go:220`..`236`） | `step_native_player_status` | |
| `NativeSystemInfoUIState::drawn` | `drawNativeSystemInfoUI`（`native_system_info_ui.go:231`） | `step_native_system_info_ui`（開合十二幀、穩態調色盤循環） | |
| `NativeAIIdleRecoveryJob::drawn` | `drawNativeAIIdleRecovery`（`native_ai_idle_recovery.go:348`） | `step_native_ai_idle_recovery`：三張畫面後才提交 HP | 畫不出來時 `Draw` 復原 range、清 job、寫 `loadErr`、`aiBusy = false`（A 組表第 10 項） |
| `NativeEndTurnRecoveryJob::drawn` | `drawNativeEndTurnRecovery`（`native_end_turn_recovery.go:177`） | `step_native_end_turn_recovery` | 畫不出來時 `Draw` 呼叫 `cancel_native_end_turn_recovery`（A 組表第 9 項） |
| `NativeAIItemPresentationJob::drawn` | `drawNativeAIItemPresentation`（`native_ai_item_presentation.go:634`、`644`） | `step_native_ai_item_presentation` | HD 圖源缺件時 `Draw` 呼叫 `fail_native_ai_item_presentation` |
| `NativeAICommandModifierPresentationJob::drawn` | `drawNativeAICommandModifierPresentation`（`native_ai_modifier_presentation.go:596`、`602`） | `step_native_ai_command_modifier_presentation` | |

C 組的測試照 Go 測試直接呼叫 `mark_action_overlay_drawn` 或寫 `drawn = true`，等同回報。

### C 組：原生地圖整幀

- `compose_native_map_frame_at_with_palette_cycle` 照 Go 的交易：候選狀態與候選時鐘推進、DAC 循環、組輸入、合成，全部成功才發布。Go 另建 `candidateGame := Game{st, nativeMapClock}` 推進時鐘；`advance_native_map_clock` 只讀寫這兩個欄位，Rust 暫時把候選值換進 `self` 再換回。
- Go 的 `work`／`vga` 與 `g.nativeMapWork`／`g.nativeMapVGA` 共用記憶體（長度正確、沒有 ch23 暫存也沒有 HD 合成時），合成到一半失敗時已寫入的像素留在 `g` 上。Rust 照樣：就地寫入的緩衝失敗時也放回。
- 選取覆蓋層：Go 在輸入建好之後才呼叫 `nativeMapSelectionOverlay`（它延遲載入單位視窗素材）。Rust 的覆蓋層要 `&mut self`、輸入借用 `self`，所以先建覆蓋層、把它的錯誤留到同一個位置才回報；先建只多做一次素材快取，輸入建不成時 Go 不會載入這份素材。
- `nativeMapFrameSource`：Go 在不走行、沒有回合橫幅時把這一幀的輸入發布到 `g.nativeMapFrameSource`。它借用素材與戰場狀態，Rust 不保存，`Game::native_map_frame_source` 一律是 `None`；讀它的都是 HD（`modern_hd_ch23`、`modern_hd_sky_key`、`modern_hd_player9_map`、`modern_hd_story_motion`、`player_interface` 的 F11 切換、`player_poster`），R6 由那些呼叫端以同一組資源重組。見共用變更需求。

### C 組：共用變更需求

本工作樹沒有改 `Game`、`support.rs` 或別組的型別。下列需要主代理決定：

| 項目 | 原因 | 建議 |
|---|---|---|
| `draw_modern_battle_panel_ink`（A 組，`todo!("R6")`）在忠實模式也會被呼叫 | Go `prepareNativePlayerMovement`（與 D 組的物理演出）在字型有 TTF、`localeEntities` 存在時就收集 HD 面板文字，`renderBattlePanelText` 以 `raster` 預檢，`raster` 呼叫 `drawModernBattlePanelInk`；第一章重播的選取單位就會走到。只要字型載入了 TTF，`prepare_native_player_movement` 會停在這個 `todo!` | 把 `drawModernBattlePanelInk` 的「找得到不超框的字級」檢查（`faceFor` 與 `font.BoundString`，經 `Font::measure`）在 R4 移植，像素繪製留 R5；或在 R5 前讓無畫面驅動端不載入 TTF（`font.sf` 為 `None` 時不收集，與 Go 相同） |
| `Game::native_map_frame_source` 的型別 | `NativeFrameInput<'static>` 存不進借用的輸入（見上） | 改存重組所需的小型描述（`NativeMapFrameRuntime`、`range_mode`、覆蓋層描述與「已發布」旗標），或維持 `None` 到 R6 |
| `ModernBattlePanelText::font` 的比較 | Go 以 `previous.font == p.font` 比 `*Font` 指標；Rust 存複本。現以 `same_panel_font`（同一份 `sf` 的 `Arc`、基準尺寸與字級倍率相同）比較 | 若要與 Go 完全相同，`font` 改成共用的 `Arc<Font>` 再以 `Arc::ptr_eq` 比較 |
| `native_delay_ticks_ms` 與 B 組的 `native_delay_ticks` | 同一個 `nativeDelayTicks`，B 組的檔 | 整合時留一個 |

### C 組：KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `reach-nil-vs-empty` | Go `g.reach == nil` 與空 map 不同；Rust 的 `reach` 是 `BTreeMap`，nil 與空都是空，`native_map_selection_overlay` 以 `is_empty()` 代替 `== nil` | Go 只有在可達集合非 nil 卻是空的時候才不同；`PlanNativePlayerMovement` 的可達集合至少含原地 |
| `panel-font-identity` | 見上表 `same_panel_font` | 同一次面板收集裡 Go 的指標都是 `g.font` 或同一個區域字型，兩種比法結果相同 |
| `selection-overlay-asset-cache-order` | 輸入建不成時 Rust 已載入單位視窗素材（Go 不載入） | 只是快取，下一幀照樣使用 |
| `movement-seal-bytes` | `movementPanelSourceSeal` 以 serde_json 寫出與 Go `json.Marshal` 同形狀的陣列再取 SHA-256；位元組不保證與 Go 相同 | `seal` 只和自己比對 |
| `end-recovery-log-text` | Go `FD2_SHOT_AI` 時以 `log.Printf` 記 END 回收；Rust 以 `eprintln!`，沒有時間前綴 | 只影響診斷輸出 |
| `native-system-end-turn-state-take` | Go 的收合延續捕捉 `state` 指標，Rust 在延續執行時才從 `Game::native_system_end_turn_ui` 取出 | 收合期間沒有別的寫入端替換這個欄位 |

`NORMALIZATIONS`：無（C 組沒有黃金差分）。

### C 組：測試

`tools/rust_game_test.sh`（`FD2_REQUIRE_ORIGINAL=1`，輸出沒有「略過」）整個 crate：135 通過、22 ignore。C 組新增 57 個測試（Go 移植 45、Rust 新增 12），43 通過、14 ignore：

| ignore | 等 | 停點 |
|---|---|---|
| END 回收 4 個、AI 閒置回收 2 個、`test_compose_native_map_hud_uses_advanced_cycle` | B | 夾具或受測函式合成整幀，停在 `native_map_hud_input` |
| `test_native_player_focus_uses_raw_battle_view_and_x_first_safe_band`、`test_native_player_movement_cancel_restores_raw_cursor_before_sync` | B | `redraw_native_map_hud`、`sync_native_map_view` |
| `treasure_test.go` 4 個（`finishSelectedWait`） | D | `finish_successful_unit_action` |
| `reset_action_overlay_lifecycle_clears_end_turn_owner_and_ring`（Rust 新增） | D | `cancel_native_command32_presentation` |

Go 以 `t.Setenv("FD2_MUTE", "1")` 的 END／AI 回收夾具，在子行程設這個變數（F 組的 `f_child_env`）。

原本等 C 的 A、F 組測試：10 個通過、拿掉 ignore（`audio_test.rs` 3、`locale_test.rs` 2、`save_test.rs` 5）；`save_test.rs` 的 `title_json_load_accepts_saved_zero_chapter_and_keeps_bytes` 與 `campaign_save_load_restores_town_boundary_and_party` 改標實際停點「等 E」（`reset_native_class_ui_pulse`）。只改了屬性行。

R5 測試清單（需要 `Draw`、GPU 圖片或真 TTF 繪字，不在本階段移植）：

| 測試 | Go 檔:行 | 原因 |
|---|---|---|
| `TestNativeEndTurnRecoveryDrawCommitAndCallbackOrder` | `native_end_turn_recovery_test.go:87` | 以 `g.Draw` 與 `g.Update` 推進 |
| `TestNativeAIIdleRecoveryThreeDrawsBeforeHPCommit` | `native_ai_idle_recovery_test.go:74` | 同上 |
| `TestModernBattlePanelTextFrozenSources`、`TestModernBattlePanelChromeNativeSpans`、`TestModernBattlePanelChromeFrozenPaletteAndReject` | `modern_hd_battle_panel_test.go:19`、`124`、`192` | `raster` 經 `drawModernBattlePanelInk` 以真 TTF 繪字（另經 D 組 `renderPhysicalBattlePanel`）；外框與調色盤部分改由 Rust 新增測試驗 |
| `TestModernBattlePanelTextGPU`、`TestModernBattlePanelTextFourLocalePreview` | `modern_hd_battle_panel_test.go:238`、`353` | GPU 圖片 |
| `TestExecuteNativeAIItemRestoreUsesOriginalIndexedTail`、`…Damage…1CD17Tail`、`…Type21…1CAC7Tail` | `native_ai_item_presentation_test.go:14`、`108`、`347` | 以 `Draw` 推進演出 |
| `TestExecuteNativeAICommand17UsesOriginalIndexedTail` | `native_ai_modifier_presentation_test.go:13` | 同上 |
| `TestEvent63RunsBeforeEnemyAIWithTwoAtomicStagingCalls` | `native_turn_staging_test.go:210` | 以 `Draw` 推進白閃（另需 R8 的 `beginNativeStagingJob`） |
| `TestNativeAIIdleRecoverySameSourceProbe`、`TestNativeEndTurnRecoverySameSourceProbe` | `native_ai_idle_recovery_probe_test.go:25`、`native_end_turn_recovery_probe_test.go:24` | 以環境變數啟用的同源探針，輸出畫面（fd2-tools） |
| `TestModernHDMovementPanelLegacyNativeAndClear`、`TestModernHDMovementPanelSources`、`TestModernHDMovementPanelRejectsChangedSource` | `modern_hd_movement_panel_test.go:201`、`79`、`134` | 需要 `FD2_HD_MOVEMENT_PANEL_SAVE` 外部存檔與 `drawNativeMovementPanel` |

其他沒有移植的 C 組主題 Go 測試（不需要畫面，所以不列 R5）：

- 受測函式是 `r8`：`TestSystemOptionsOverlayUsesExactCellsAndReturnsAfterFourClosePresents`（`nativeSystemOptionsReady`、`toggleNativeSystemOption`）、`TestNativeCommandTargetFieldMaterializeAndReset`（`materializeNativeCommandTargetField`）、`TestNativePlayerStatusTwoPagesWaitForDrawAndRestore`（`advanceNativePlayerStatus`）、`TestNativeAIItemPresentationLateCancelRollsBack`（`planNativeAITargetItem`）、`TestPrepareNativeSystemInfoUIRunsTwelveOpenWaitTwelveClose`（`prepareNativeSystemInfoUI`；改以 Rust 新增測試直接建立狀態）、`native_system_info_locale_test.go` 3 個（`localizeSystemInfo`）、`native_battle_name_test.go` 其餘 3 個（`renderNativeBattleNameIndexed` 與兩個原點常數，都是 `r8`）、`TestNativeEndTurnRecoveryCommittedFieldsRoundTripCurrentSave`（`buildNativeCurrentSaveStored`）。
- 走到本組 R8 分支：`native_action_overlay_test.go` 的原始指令 0／13／17／25..27／32..35 確認 8 個（`confirm` 的原始指令目標確認）、`native_turn_staging_test.go` 的 event52／63／72／74／76／79 9 個（`beginNativeStagingJob`，第二十三章以後）。
- 部分移植：`TestNativePlayerStatusGatesAndFailedResourcesDoNotSelect` 只移前兩段；第三段要 `t.Setenv("FD2_ASSET_PACK", 空目錄)` 並走 `r8` 的 `beginNativePlayerStatus`。`TestBundledNativeBattleNameAssetsCoverImpactFixture` 只移載入部分；後半的 `nativeBattleNameImage` 是 `r8` 的畫面轉換。
- 別組主題、以 C 組函式當驅動：`native_continue_handoff_test.go`、`battleevent_test.go`、`native_physical_scene_test.go`、`native_command*_presentation_test.go`、各章流程測試等，由主題組或階段 3 移植。

黃金差分：C 組沒有加。指令環生命週期、availability 與 END 回收是決定性的狀態機，已以 Go 測試的期望值覆蓋；合成整幀要等 B 合併才跑得完整，適合在階段 3 以重播檢查點比對。

### C 組：fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate。測試發現：`fd2_formats::fdother::FdotherError` 沒有 `PartialEq`（測試改比 `ok()`）；`battle::Unit` 有私有欄位，不能用結構更新語法建立。

### C 組：敵方回合與亂數

`native_ai_*`、`native_end_turn_recovery` 只呼叫 `fd2_rules` 的計畫、驗證、提交與取消函式，亂數狀態沿用 `Game::native_rng_state`（Go `nativeRNGState`）與各計畫自帶的 `rng_state`，沒有另造亂數來源。單位一律以 `UnitIdx` 指向 `st.units`；Go 以指標相等找單位的 `unitIndex` 改成檢查索引範圍。

## R4 階段 2：B 組（劇情對話與事件演出）

2026-11-14，代號 `r4b`，合併基準 `1310436e`。範圍是 `PORTING.json` 裡 `group` 為 `B` 的 108 個函式（含 `main.go` 的 43 個）。

### 移植結果

| 項目 | 數量 |
|---|---|
| B 組函式 | 108 個全部有本體；另隨呼叫端補移植 6 個 `r8` 小函式（下表） |
| 整個本體是 `todo!()` 的 | 2 個，都是 R5：`draw_native_palette_ramp`（繪圖；`drawn` 由呈現回報設定）、`draw_indexed_localized_text`（非繁中語系的 TTF 點陣化） |
| 部分是 `todo!()` 的 | `beat_start`（第一章沒有的原語）、`resolve_campaign_dialog_line`／`prepare_native_dialogue_frames`（非繁中語系、HD 介面、第 28 章視圖繼承）、`dlg_page_count`（非原生對白）、`step_battle_walk_segment`（全軍移動的格子事件）、`advance_battle_event`／`finish_battle_event_with_error`（ch20 系 staging、章節結果失敗）、`handle_native_story_input`（近似戰後）、`begin_native_field_event61`／`75`、`start_native_raw_camp2_turn_events`（命中之後的對白與演出）、`start_native_unit_death_present_mode`（map 23 舞台、HD 死亡素材） |
| `todo!` 分類 | R5 2、R6 4、R8 30 |

R8 的 `todo!` 都在第一章重播沒有執行到的分支上：分支呼叫的 Go 函式在 `PORTING.json` 標 `r8`（例如 `startNativeCh20SkyKeySequence`、`startNativeCh23Loop`、`startNative2189A`、`startNativeUnitPresent`、`evalBeatCondition`、`grantItemToParty`、`event61DialogueActions`、`preflightNativeEvent76Final`）。進 `todo!` 之前的 payload 檢查與 `loadErr` 照 Go 移植，失敗即關閉的訊息與 Go 相同。

隨呼叫端補移植的 `r8` 函式：

| Go | Rust | 呼叫端 |
|---|---|---|
| `main.go:finishBattleEventWithError` | `Game::finish_battle_event_with_error` | `advance_battle_event`、`handle_battle_event_dialogue_input` |
| `native_indexed_transition.go:nativeDelayTicks` | `native_delay_ticks` | `step_native_indexed_transition` |
| `native_indexed_transition.go:applyNativeIndexedTransitionPalette` | `Game::apply_native_indexed_transition_palette` | 同上 |
| `native_indexed_transition.go:buildNativeIndexedTransitionInput` | `Game::build_native_indexed_transition_input` | `ensure_native_palette_frame` |
| `native_palette_pulse.go:(*nativePalettePulseJob).applyCurrent` | `NativePalettePulseJob::apply_current` | `step_native_palette_pulse` |
| `native_ch23_post.go:(*nativeCh23AdapterState).rotateRows` | `NativeCh23AdapterState::rotate_rows` | `prepare_native_ch23_steady_stage` |

`cloneNativeCh23AdapterState`（`r8`）就是 `Clone`，`itoa`（`r8`）對整數與 `to_string()` 相同，兩者直接寫在呼叫處。

Rust 新增、沒有 Go 對應的項目：`main.rs` 的 `HandlerUnitRef`、`Game::handler_unit`／`handler_unit_mut`、`Game::focus_native_map_cursor_steps_with_hud`、`redraw_native_map_hud_state`、`Game::walk_unit`／`walk_unit_mut`、`beat_advance_then`、`go_int_ptr`；`native_story_map.rs` 的 `Game::sync_story_native_map_units`、`append_native_story_map_actors_into`、`go_native_map_view_plus_v`；`native_indexed_transition.rs` 的 `NativeTransitionFrameSource`；`native_story_dialogue.rs` 的 `STORY_MOUTH_RNG_SEED`、`Game::story_mouth_intn30`；`native_confirmation_mouth.rs` 的 `CONFIRMATION_MOUTH_RNG_SEED`、`NATIVE_CONFIRMATION_OWNER_END_TURN`、`confirmation_owner_token`。`main.rs` 新增的項目都緊鄰 B 組的函式。

### B 組：所有權

- **處理器單位參照**：Go 的 `actingActor`、`handlerUnitAt` 回傳 `*battle.Unit`，戰場上指 `g.st.Units[slot]`，劇情場景指 `&g.storyActors[slot]`。Rust 回傳 `HandlerUnitRef::{Battle(UnitIdx), Story(usize)}`，再以 `handler_unit(_mut)` 取用。
- **演出工作**：`step_act_job` 先把 job 從 `self.act_job` 取出再推進，沒有收尾才放回；收尾時延續可能裝上新 job（`beat_advance` → 下一個 `act` 拍），所以不放回舊 job。`step_focus_unit` 反過來把 job 留在 `self.focus_job` 原地改寫，因為 A 組的 `sync_story_native_map_focus_view` 在步進途中讀 `focus_job.native_view`（Go `main.go:1150`）。其他演出工作（索引轉場、調色盤漸變／脈衝、出場、0x1DB65）也原地推進，收尾時 `take()` 出來再呼叫延續。
- **走行**：照 A 組定的跨組介面，`step_battle_walk_segment` 一律讀寫 `self.walk`，走行單位是 `st.units` 的索引（Go 的 `w.u` 為 nil 時解參考 panic，Rust 以 `expect` 對應）。
- **游標聚焦**：Go 把會改寫 `Game` 的 `nativeCursorStepHUD` 當 callback 交給 `battle.State.FocusNativeMapCursorSteps`；借用 `st` 時不能再借用 `Game`，所以 `focus_native_map_cursor_steps_with_hud` 在 `Game` 這層照 fd2-rules 的迴圈重寫（含追蹤 hook 呼叫），三個呼叫端（`focus_native_map_cursor_on_unit`、`ai_focus_cursor`、`position_screenshot_cursor`）共用。
- **劇情地圖載體**：Go 的 `storyNativeMapState.Units[i]` 是 `&g.storyActors[i]`。Rust 的載體擁有單位複本，建立與 SPAWN 時與 `story_actors` 等長，`compose_native_story_map_frame` 合成前以 `sync_story_native_map_units` 重新對齊。**別組讀 `story_native_map_state.units` 之前要先呼叫它**（Go 讀這份指標的還有 `native_24b4d.go`、`modern_hd_story_map.go`、`evalBeatCondition`，都是 R6／R8）。
- **0x24618 輸入**：`indexedmap::NativeTransitionFrameInput<'a>` 借用素材庫與選擇器快取。`build_native_indexed_transition_input_for_*` 回傳擁有資源的 `NativeTransitionFrameSource`（選擇器快取、格子、單位層等複本與 LUT 索引），合成前以 `source.input(assets)` 組出借用輸入（120「fd2-game 保存資源本身，每幀組出借用的輸入」）。`fd2-campaign` 沒有改。
- **0x1DB65 的狀態快照**：非保留模式時 Go 讓 `g.st` 指向 job 的逐幀快照，Rust 每次發布複製快照；保留模式不換 `g.st`，只在最後一幀同步 HUD 狀態，rollback 同理。`hd_inputs` 只給 HD（map 23 舞台、HD 死亡素材），忠實模式不填。

### 虛擬時鐘與輸入

- 對白的逐字（`step_native_story_dialogue_progress`）、開框／收框（`native_dialogue_closing_t`）、翻頁捲動（`dlg_scroll_t`）、嘴型（`step_dialogue_mouth` 看 `self.frame` 的奇偶）與等鍵箭頭（`native_dialogue_arrow_ticks`）都按邏輯幀推進，一幀一步，不讀牆鐘也不讀 `virtual_now`。驅動端照 A 組「虛擬時鐘」每幀呼叫一次 `update` 即可。
- B 組沒有直接讀鍵盤：推進鍵由呼叫端組成 `NativeStoryInput`（Enter／ESC）或 `native_battle_dialogue_advance_input` 的參數，都來自 `tick_input`（A 組 `update`）。
- 演出工作的 `drawn` 旗標（索引轉場、調色盤漸變／脈衝、出場、0x1DB65）在 Go 由 `draw*` 設定；Rust 的流程端不設，等階段 3 的呈現回報。沒有回報時這些工作停在第一幀不前進（與 Go 不呼叫 `Draw` 時相同）。

### 亂數

Go `stepDialogueMouth` 呼叫套件層 `rand.Intn(30)`（全域來源，每次啟動不同種子），`sampleNativeConfirmationMouthRandom` 以 `rand.Int63()` 當私有來源的種子。兩者都只影響嘴型，不碰 `g.rng` 與存檔。Rust 不用全域狀態：故事對白嘴型新增 `Game::story_mouth_rng`（共用變更），確認嘴型沿用 `native_confirmation_mouth_rng`，都以固定種子惰性建立（`VIRTUAL_CLOCK_ORIGIN` 的奈秒值加 1、加 2，與遊戲亂數的預設種子錯開）。同一輸入序列的嘴型因此可以重現；Go 本來就不可重現，所以這不改變任何可比對的輸出。

### TTF 量測的影響

對白的量寬與斷行只在兩種情況用到 TTF（A 組由外殼注入的 `TextMeasurer`）：

| 函式 | 用到 TTF 的分支 | 無畫面時目前的行為 |
|---|---|---|
| `dlg_page_count` | 非原生對白（沒有 `native_dialogue`）以 `dlgWrap` 依字寬斷行算頁數 | 停在 `todo!("R8: main.go:dlgWrap")` |
| `resolve_campaign_dialog_line` | 非繁中語系以 `localizedNativeDialogueLayout` 依字寬重排原生頁 | 停在 `todo!("R8: …")` |
| `prepare_native_dialogue_frames` | 非繁中語系以 `composeLocalizedNativeDialogueProgressiveFrames` 逐字合成 | 停在 `todo!("R8: …")` |
| `draw_indexed_localized_text` | TTF 點陣化進索引色畫格 | R5 r5f 已移植（`font.Drawer` 照 x/image 的字形位置，點陣化是 zeno） |

忠實模式繁中的原生對白用 FDTXT 點陣字與編譯好的頁面（`NativeDialogueLayout.pages`／`glyph_ids`），完全不經 TTF，結果決定性。第一章重播的對白都是原生繁中（`dlgWrap` 在階段 0 覆蓋率是 0），所以階段 3 的檢查點重播不受 TTF 量測影響；改跑其他語系或含一般對白的章節時，`dlgWrap` 與在地化重排要先有與 Go 相同的量寬。

### 共用變更需求

本工作樹已以最小改動先做（主代理整合時決定採用）：

| 項目 | 原因 | 寫法 |
|---|---|---|
| `Game::story_mouth_rng: Option<battle::GoMathRand>`（新欄位） | 故事對白嘴型的亂數不能用全域狀態，也不能借用遊戲亂數 `rng` | `main.rs` 的 `Game`，緊鄰 `native_confirmation_mouth_rng` |
| `Game::award_death_reward` 的 `killer` 改 `Option<UnitIdx>`（D 組函式的簽名） | `completeTurn` 傳 nil killer | `main.rs`，本體仍是 D 的 `todo!()`；D 組呼叫端傳 `Some(..)` |
| `HandlerUnitRef` 與 `Game::handler_unit(_mut)`（新型別，放在共用的 `main.rs`） | 處理器單位可能在 `st.units` 或 `story_actors` | 緊鄰 `acting_actor` |
| `main.rs` 尾端 `mod main_b_test;` 一行 | B 組 `main.go` 函式的測試 | 緊鄰 A 組的 `mod main_a_test;` |
| A 組測試 `test_game_materializes_editable_native_map_runtime` 拿掉 ignore | `sync_native_map_view` 已移植，`--ignored` 跑過通過 | 只刪那一行屬性 |

需要主代理或別組決定：

| 項目 | 原因 | 建議 |
|---|---|---|
| C 組 `build_native_map_frame_input` 的回傳生命週期 | 骨架是 `(&mut NativeMapAssets, …) -> NativeFrameInput<'static>`；B 組 `native_ch28_post_frame_input` 照這個簽名轉回。C 組改成借用素材庫的 `NativeFrameInput<'a>` 時，`native_ch28_post_frame_input` 要跟著加生命週期，`start_native_unit_death_present_mode` 逐幀用完即丟，不受影響 | 整合時一起改 |
| D 組讀 `NativeTransitionFrameSource` | `build_native_indexed_transition_input_for_state` 的 D 組呼叫端（補血演出、單位登場）照新回傳型別 | 呼叫端改用 `source.input(assets)` |
| 別組讀 `story_native_map_state.units` | Rust 存複本，見「B 組：所有權」 | 讀之前呼叫 `sync_story_native_map_units` |

### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `cosmetic-mouth-rng-fixed-seed` | 嘴型亂數用固定種子（見「亂數」） | Go 本來就不可重現；不影響戰況與存檔 |
| `confirmation-mouth-owner-token` | Go 的擁有者是 `any`（結束回合介面指標或字串），Rust 對應成 `OwnerToken`：結束回合介面是固定標記，字串是 FNV-1a 雜湊。前後兩個結束回合介面在 Go 是不同擁有者 | 兩個介面之間一定經過沒有擁有者的幀，嘴型照樣重來 |
| `go-int-pointer-format` | Go 錯誤訊息以 `%v` 印 `*int`，非 nil 時是記憶體位址；Rust 印值（nil 都是 `<nil>`） | 只影響 `loadErr` 文字 |
| `story-roster-nil-vs-empty` | Go 以 `g.storyRoster != nil`、`g.storySpawned == nil`、`g.nativeBattleGlyphs == nil` 區分 nil 與空，Rust 的容器不分 | 只在 LOADCH 給出空的非 nil 名冊時走不同分支；正式資料沒有 |
| `handler-story-path-no-clean` | Go `filepath.Join` 會詞法整理路徑，Rust 用 `join_path` | StoryIndexMap 的 script 都是單純相對檔名 |
| `story-native-map-units-copy` | Go 載體的單位是指向 `storyActors` 的指標，Rust 存複本、讀前同步 | B 組讀取處都先同步；別組見共用變更需求 |
| `battle-event-run-pointer` | Go `advanceBattleEvent` 持有 `run` 指標逐項推進；若某個動作中途換掉 `g.battleEvent`，Go 繼續舊的，Rust 繼續 `self.battle_event` | 目前沒有動作在迴圈內換掉 `battle_event` |
| `native-dialogue-bounds-error-order` | Go 以 map 字面值（順序隨機）逐 phase 算對白框範圍，Rust 依 opening、steady、closing 的順序 | 只在多個 phase 同時算不出範圍時，回報的錯誤不同 |
| `cutscene-log-no-timestamp` | Go `log.Printf` 帶主機時間前綴，Rust `eprintln!` 不帶 | 只影響 `FD2_CUTSCENE_LOG` 的除錯輸出 |
| `ch28-post-hd-inputs-unrecorded` | 0x1DB65 的 `hd_inputs` 不填 | 只給 HD 與 map 23（R6／R8） |

`NORMALIZATIONS`：無（B 組沒有黃金差分）。

### B 組測試

`tools/rust_game_test.sh`（`FD2_REQUIRE_ORIGINAL=1`，輸出沒有「略過」）：全 crate 133 通過、24 ignore。B 組 57 個測試，50 通過、7 個 `ignore`；其中 Go 測試 51 個、B 組補充 6 個。

| 檔 | Go 來源 | 測試 |
|---|---|---|
| `main/main_b_test.rs` | `beatrunner_test.go` 30 個、`native_map_presentation_test.go` 6 個、`native_hud_redraw_test.go` 4 個、`battleevent_test.go` 1 個 | 41 個 Go 測試、4 個補充 |
| `native_story_dialogue/native_story_dialogue_test.rs` | `native_story_dialogue_progress_test.go` 7 個 | 7 個 Go 測試、1 個補充（嘴型亂數可重現且不碰 `rng`） |
| `native_palette_ramp/native_palette_ramp_test.rs` | `native_palette_ramp_test.go:200` | 1 個 Go 測試、1 個補充 |
| `native_story_input/native_story_input_test.rs` | `native_story_input_test.go` 1 個 | 1 |
| `native_event_dialogue/native_event_dialogue_test.rs` | `native_event_dialogue_input_test.go` 1 個 | 1 |

| ignore | 等 | 原因 |
|---|---|---|
| `test_beat_palette_update_presents_recovered_full_dac_white_flash`、`test_beat_native_palette_fade_out_fails_closed_without_indexed_input` | C | `native_map_assets_available` |
| `test_beat_sequence_end_triggers_node_transition` | C | `bgm` 拍經 `play_bgm` 呼叫 `current_native_system_options` |
| `test_native_story_advance_accepts_escape_like_enter` | C | `enter_node` 呼叫 `reset_action_overlay_lifecycle` |
| `test_battle_walk_preserves_native_seven_tick_record_lifecycle`、`test_battle_walk_notes_selector0_during_walk_and_dispatches_at_action_end`、`test_battle_walk_right_step_also_notes_selector0` | C | 走行每格呼叫 `native_ch12_up_walk_frame`，走完呼叫 `begin_battle_action_overlay` |

測試寫法的調整：Go 的 `newBeatTestGame` 呼叫 `attachOfficialLocale`，這些測試的 `campLines` 沒有 `line_id`，`localizedStoryText` 在 `zh-Hant` 下直接回傳原文，Rust 的 helper 只設 `locale_id`（官方語系目錄要等 C 組的語系契約）。Go 以 `assetPath("assets/…")` 讀受版控素材，Rust 改用 `test_support::remake_asset`（同一個檔）。Go 走行測試的單位不在 `g.st` 裡，Rust 的走行單位是 `st.units` 的索引，所以放進一個沒有視圖、沒有格子事件的 `State`。

R5 測試清單（需要畫面或真字型量寬，不在本階段移植）：

| 測試 | Go 檔:行 | 原因 |
|---|---|---|
| `TestDlgPaginationPreservesText`、`TestDlgShortLineSinglePage`、`TestDlgPaginationStartsSmoothScrollAndBlocksSkip` | `dlg_test.go:12`、`:40`、`:47` | 非原生對白的頁數經 `dlgWrap`（TTF 量寬） |
| `TestNativeStoryOpeningFrameIndexPreservesFiveStageOrder` | `native_story_dialogue_progress_test.go:176` | 受測的 `nativeStoryOpeningFrameIndex` 只給 `drawNativeStoryDialogue` 用（`r8`） |
| `TestNativePaletteRampDrawAcknowledgesIndexedFrame` | `native_palette_ramp_test.go:53` | 斷言 `drawNativePaletteRamp` 的畫面 |
| `TestDrawIndexedLocalizedLineUsesNativePaletteAndRejectsMissingGlyph`、`TestAllHandlerNativeDialoguesCompileForThreeTranslatedLocales`（另 `:14`、`:53` 測 `r8` 的在地化重排） | `native_story_dialogue_locale_test.go:97`、`:123` | 非繁中語系以 TTF 點陣化、重排與逐字合成 |
| `TestNativeDeathStageUsesSnapshotSeed` | `modern_hd_death_stage_test.go:165` | HD 死亡舞台的畫面（R6） |

未移植的其他 Go 測試（不需要畫面，但不屬於這一階段能單獨跑的範圍）：

| 類別 | 測試 | 原因 |
|---|---|---|
| 依賴 C 組測試 fixture | `native_palette_ramp_test.go:14`、`native_indexed_transition_test.go:150`、`native_story_map_spawn_test.go:23`、`:59`、`native_ch28_post_present_test.go:49`、`:89` | 都先以 `completeNativeMapFrameFixture`（`native_map_frame_input_test.go`）建素材庫，並經 `native_map_assets_available`；C 組合併後連同 fixture 移植 |
| `r8` 函式或其他章 | `beatrunner_test.go` 的條件分支（`TestBeatAnyUnitInactive…` 3 個、`TestBeatRosterHas…`、`TestBeatNativeEventState…`、`TestBeatNativeInactiveCount…`、`TestBeatNativeCh15Raw…`、`TestBeatChapter22Raw…`、`TestBeatNativeAnyOf…`，共 9 個）、`TestBeatGrantItem…`、`TestBeatNativePalettePulseFailsClosed…`、`TestBeatNativeStagingPresentFailsClosed…`、`TestBeatNativeCh23LoopFailsClosed…`；`native_palette_pulse_test.go` 的 `:18`、`:58`；`native_field_event61_test.go` 5 個、`native_field_event75_test.go` 2 個、`native_turn_event76_test.go` 1 個 | 受測分支呼叫 `r8` 函式（`evalBeatCondition`、`grantItemToParty`、`startNativePalettePulse`、`startNativePaletteUpdate`、`event61DialogueActions` 等），在 R8 對應章移植 |
| 整段流程（階段 3） | `beatrunner_test.go` 其餘（`TestChapter1PostRuntimeContext…`、`TestCh00…`、`TestChapter1PreLoadCH…`、`TestPostSpawnJoinTail…`、`TestBeatSyncParty…`、`TestCampaignPersistence…`、`TestMap0Acting…`、`TestBeatSpawnCarriesRawPlacementGate…`、`TestBeatSpawnIntroWithoutNativeAssets…`、`TestChapter2StoryPreserves…`）、`battleevent_test.go` 其餘 19 個、`ch*_flow_test.go`、`native_dialogue_parity_test.go`、`storybg_dialogue_parity_test.go` 等 | 以真實章節腳本、地圖與戰役圖跑整段（經 `enter_node`、`load_game`、`assetPath` 解析），屬於別組函式或階段 3 的重播（`TestFastForwardShotCampaignCompletesBlockingBeats` 已隨截圖模式移植，見「fd2-tools 截圖模式」） |
| 別組主題 | `native_confirmation_mouth_test.go` 3 個（整備確認與結束回合介面，E／C）、`native_action_death_present_test.go`、`native_unit_present_test.go`、`native_turn_staging_test.go` 等呼叫 B 組函式的演出測試 | 主題屬於 C／D／E，由主題組移植 |

黃金差分：B 組沒有加。可以逐幀比對的是對白逐字與 0x1DB65 等演出的 `step*`，但它們需要 C 組的素材庫（`native_map_assets_available`）與呈現回報；適合在階段 3 以重播檢查點或收 `drawn` 回報的單元黃金比對。

### fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate。`battle::State::focus_native_map_cursor_steps` 的 callback 只收兩個視圖值，不能改寫呼叫端的 `Game`，B 組在 `Game` 這層重寫同一個迴圈（見「B 組：所有權」）；`indexedmap::NativeTransitionFrameInput` 借用資源，B 組以 `NativeTransitionFrameSource` 擁有資源。兩者都不需要改上游。

### 整合紀錄（B＋C，2026-11-14）

- C（`fb4b47dc`）與 B（`43176839`）合併；`main.rs` 自動合併，`PORTING.md` 以 C 版為底接上 B 段落，B 的 13 列簽名變更併入表格。
- 跨組簽名對齊兩處：C 的 `award_death_reward(Some(tgt), sel)` 配合 B 改成 `Option<UnitIdx>` 的擊殺者；B 的 `native_ch28_post_frame_input` 改成借用 `self` 與候選狀態的 `<'a>` 簽名，配合 C 的 `build_native_map_frame_input`。
- C 的 `native_delay_ticks_ms` 與 B 補移植的 `native_delay_ticks` 是同一個 Go `nativeDelayTicks`（`native_indexed_transition.go:55`），留 B 的一份，C 的三個呼叫端改用它。
- 合併後 14 個互等的測試通過，拿掉 ignore；其餘 12 個依實際停點改標等 D（`finish_successful_unit_action`、`cancel_native_command32_presentation`）或等 E。`tools/rust_game_test.sh`：200 通過、14 ignore（含 2 個由黃金腳本執行）。
- C 組提出、主代理的決定：
  - A 組 `draw_modern_battle_panel_ink` 在忠實模式也會被呼叫（有 TTF 與 `locale_entities` 時預檢 HD 面板文字），第一章選取單位就會走到。R4 先移植「找得到不超框字級」的量測部分，像素繪製留 R5；交給第三波 E 組（`modern_hd_text`）。
  - `Game::native_map_frame_source` 只有 HD 程式讀，維持 `None` 到 R6。
  - 面板字型以 `same_panel_font` 比較，列為已知差異；要完全一致時再把 `font` 改成 `Arc<Font>`。

## R4 階段 2：D 組（攻擊演出與動畫指令播放）

2026-11-15，代號 `r4d`，合併基準 `57e34259`。範圍是 `PORTING.json` 裡 `group` 為 `D` 的 120 個函式（含 `main.go` 的 16 個）。
`native_command*_presentation` 十七個檔的 step／cancel 由同組分身在獨立工作樹移植（`6f81b961`），再快轉併入。

### 移植結果

| 項目 | 數量 |
|---|---|
| D 組函式 | 120 個全部有本體；另隨呼叫端補移植 `r8` 函式（下表） |
| 整個本體是 `todo!()` 的 | R5 2 個：`draw_native_physical_body`、`draw_native_physical_prelude`（純繪圖；旗標由呈現回報設）。R6 9 個：HD 凍結來源 `freeze_native_command9_map_input`、`new_modern_hd_compound_map_scene`（兩個同名，一個自由函式、一個 `Game` 方法）、`freeze_compound_map_input`、`ModernHDCompoundMapScene::{digest, seal, validate}`、`freeze_modern_hd_command_geometry`、`indexed_hd_input_identity`（見「D 組：HD 預凍結延後」） |
| 分支停在 `todo!()` 的 | R8 15 處、R6 3 處（見下） |

R8 的 `todo!` 都在第一章重播沒有執行到的分支（呼叫的函式在 `PORTING.json` 標 `r8`）：`check_result` 的原生章節結果（`beginNativeChapterResult`）、`ai_step` 的 mode 11、敵方法術與敵方指令／物品（`startNativeAIMode11`、`executeAISpell`、`executeNativeAIAction`）、物理攻擊 FIGANI header1 非零的出發與捲動（`prepareNativePhysicalDeparture`、`nativePhysicalScroll`、兩擊之間的回捲）、死亡程式的 `staging` 與 `clear_hp_from`、滿欄掉落的丟棄提示（`prepareNativeItemPanel` 之後）、敗北返回標題（`startNativeDefeat`）、暫時狀態到期提示（`composeNativeTransientExpiryFrame`）、command29 的 command28 分支、補血演出的 `validateModernHDHealSource` 與 `buildNativeCommandHealDigitFrames`。其中敵方法術與滿欄掉落的丟棄提示已在 R8 補移植，見 119「R8 可編輯法術後備：玩家施法確認與 AI 法術」與「R8 死亡獎勵滿欄替換」；地圖事件 61 與全軍移動的 selector1 事件擁有者見 119「R8 地圖事件 61」，第 20 章天空之鑰演出見 119「R8 第二十章天空之鑰演出」，玩家指令 9 的演出見 119「R8 玩家指令 9 演出」（Go 的還原閉包改存 `NativeCh20SkyKeySnapshot`：快照含不能跨執行緒的 `NativeFrameInput`），Rust 另把 event61／75／76 共用的對白迴圈抽成 `native_field_event75.rs` 的 `story_dialogue_actions`。R6 是 HD 開啟時才走的分支：HD 素材預檢（`prepareBattleHDResources`）、HD 到期框預檢、HD 主題的獎勵訊息底圖（`prepareModernHDRewardWorld`）。

隨呼叫端補移植的 `r8` 函式（本體照 Go，放在各自的 D 組檔）：

| Go | Rust | 呼叫端 |
|---|---|---|
| `native_command{0,1,2,3,5,6,7,8,9_ai,9_player,10_12,24,29,32,33,34,35}_presentation.go` 的 `failNative…Presentation` | 同名 `fail_native_…_presentation` | 各自的 step；Go `Draw` 畫不出來時也呼叫 |
| `modern_hd_heal_source.go:76` 的 rollback | `native_heal_rollback` | `step_native_command_heal_presentation` |
| `native_command24_presentation.go` 的 `nativeCommand24RawFramesDelay` 與延遲表 | `native_command24_raw_frames_delay`、`NATIVE_COMMAND24_RAW_DELAYS` | `step_native_command24_presentation` |
| `native_command24_presentation.go:109` `nativeFIGANIImages` | `native_figani_images`（`native_attack_assets.rs`） | `ensure_native_attack_presentation` |
| `native_level_up_dialogue.go:104` `nativeMessagePages` | `native_message_pages` | `begin_native_transient_phases` |
| `native_transient_presentation.go:187` `focusNativeTransientRecord`、`:205` `nativeTransientPresentationEvent` | 同名 | `begin_native_transient_phases` |
| `modern_hd_battle_surface.go:192` `modernPhysicalTargetBGIndex` | `modern_physical_target_bg_index` | 物理攻擊 HD 來源 |
| `player_interface.go:32` `hdPresentationEnabled` | 寫在 `preflight_modern_hd_transient_expiry` 內 | 同左 |

Rust 新增、沒有 Go 對應的項目：`native_command0_presentation.rs` 的 `presentation_units`（演出工作與計畫的單位在 `g.st.Units`，`fd2_rules` 的發布函式另收單位切片）與各指令檔的 `publish_native_commandN_mp`；`main.rs` 的 `SharedAfter`、`take_shared_after`、`finish_successful_unit_action_then`、`Game::ai_step_act`、`ai_step_finish`、`ai_step_write_byte5`（`aiStep` 的三個閉包）；`native_action_death_present.rs` 的 `NativeTransientPreviewSaved`、`save_native_game_preview`、`restore_native_transient_preview`、`native_transient_focus_preview_slots`；`native_physical_body.rs` 的 `NativePhysicalBodyAssembly`、`append_native_physical_body_stage`；`native_death_program_runtime.rs` 的 `run_pending_death_program_step`；`native_transient_presentation.rs` 的 `NativeTransientRun`、`run_native_transient_damage`、`run_native_transient_expiry`；`native_transient_phase.rs` 的 `native_record_i16`；`native_level_up_dialogue.rs` 的 `NativeMessageStrings`；`modern_hd_battle_panel.rs` 的 `same_panel_text`；`modern_hd_dialogue_chrome.rs` 的 `MODERN_HD_GOLD_DIALOGUE_TILE_BYTES`。`main.rs` 新增的項目都緊鄰 D 組的函式。

### D 組：所有權

- **行動收尾的 `after`**：Go `finishSuccessfulUnitAction(actor, after)` 把同一個 `after` 交給五個續行閉包（死亡演出、掉落訊息、滿欄丟棄、死亡程式、升級對話），每個閉包都以同一個 `after` 重入自己；沒有被存起來的閉包就丟掉。`FnOnce` 只能交出一次，Rust 放進 `SharedAfter`（`Arc<Mutex<Option<Box<dyn FnOnce>>>>`），真正執行的那條路才取出。沒有開始的工作把閉包丟掉，`after` 仍留在格子裡，與 Go 相同。
- **演出工作的單位**：計畫與工作的 Go `*battle.Unit` 都是 `st.units` 的 `UnitIdx`；`fd2_rules` 的發布、完成與中止函式收 `presentation_units(&mut self.st)`（`st` 為 `None` 時以 `expect` 對應 Go 解參考 nil）。
- **AI 計畫**：Go 的 `act`、`finish` 閉包捕捉 `*battle.AIPlan`；Rust 以 `Arc<AIPlan>` 交給走行延續與演出收尾。
- **暫時狀態的候選**：Go `adoptNativeStateCandidate` 把候選的單位內容寫回 `g.st` 原本的 `*Unit`，回傳「候選指標 → 原指標」讓握著舊指標的地方不失效；Rust 的單位一律是索引，候選與現況索引相同，直接換上候選狀態，對照永遠是空的（`resolve` 是恆等）。
- **掉落訊息的 `message`**：Go 的開框、關框閉包捕捉 `message` 指標並把 `message.opening`／`closing` 指向 `g.nativeClassUIJob`。Rust 的閉包在執行時從 `native_system_end_turn_ui.reward_message` 取同一則訊息；`opening`／`closing` 只給 HD 繪製比對，Rust 不另存複本（R6）。
- **物理攻擊的 HD 來源**：Go 的脈衝工作是前一個工作的值複製，與它共用同一個 `*modernHDBattleSources`，最後一輪以指標去重綁定一次；Rust 每個工作各有一份、逐份綁定。綁定對同一份來源是冪等的（清台座底層、補面板文字），結果相同。

### D 組：預覽（Go `preview := *g`）

`nativeTransientFocusPreview` 與 `preflightNativePhysicalMapReturn` 淺複製整個 `Game`，在副本上聚焦、合成或試建 0x1DB65 演出再丟掉。Rust 的 `Game` 有不能複製的延續與工作欄位，改在 `self` 上就地執行：先以 `save_native_game_preview` 保存預覽路徑實際寫入的欄位（`st`、`native_map_work`、`native_map_vga`、`native_ch28_post_present`、`load_err`、`cur_x/y`、`cam_x/y`、`native_ch23_state`、`native_interface_hud`、`native_map_clock`、`native_map_dac`、`native_fdother_palette_phase/tick`），結束時 `restore_native_transient_preview` 放回。欄位清單來自 `redraw_native_map_hud`、`native_cursor_step_hud`、`sync_native_map_view`、`compose_native_map_frame_*`、`start_native_unit_death_present_mode` 與它發布的第一幀在 Rust 的寫入端；單位視窗素材的延遲載入快取不還原（只是快取）。別組改動這些函式、多寫了欄位時，要同步這份清單。

### D 組：HD 預凍結延後

Go 在忠實模式也會凍結 HD 地圖場景（`freezeNativeCommand9MapInput`、`newModernHDCompoundMapScene` 等），結果只存進 `hdScene`／`hdInput` 一類欄位，只有 HD 繪製讀。這些函式需要擁有資源的 `indexedmap::NativeFrameInput`（Go 存指標，`fd2-campaign` 的型別借用資源）與 `json.Marshal` 摘要，Rust 留到 R6，本體是 `todo!("R6: …")`（#334 B 片起，天空之鑰、玩家指令 9 與第 28 章死亡的 HD 凍結已改用輸入食譜移植，見「#334 B 片」；複合場景與第 23 章舞台仍是 `todo!`）；D 組在忠實模式的呼叫端（`begin_native_death_reward_message`）不呼叫，`hd_scene` 是 `None`。`freeze_modern_hd_dialogue_chrome` 另外移植了：A 組 HD 標題選單以 `?` 呼叫它，錯誤會影響流程。它要的金色素材 `modern_hd_gold_dialogue.png`（310 位元組、由 SVG 產生，不是原版美術）寫成位元組常數，單元測試核對 SHA-256。

物理攻擊的 HD 來源（`modern_hd_battle_{surface,scroll,runtime,panel}` 的 D 組函式）照 Go 移植：它們在忠實模式也跑，台座位置檢查等會讓整個演出失敗即關閉。

### D 組：呈現回報

Go 由 `Draw` 設下列旗標，對應的 `step*` 等旗標才前進；Rust 的流程端都不設，階段 3 的呈現回報介面要涵蓋（無畫面驅動端直接回報）。各 `draw*` 回傳 false 時 Go `Draw` 呼叫對應的 `fail*`／`cancel*`（`main.go:9502`..`9698`，A 組表第 7 項）。

| 旗標 | Go 寫入端（檔:行） | 等它的流程 |
|---|---|---|
| `NativeCommand0PresentationJob::drawn` | `native_command0_presentation.go:537`、`544` | `step_native_command0_presentation` |
| `NativeCommand1…8` 的 `drawn` | command1 `518`、`525`；command2 `580`、`587`；command3 `499`、`506`；command5 `568`、`575`；command6 `551`、`558`；command7 `502`、`509`；command8 `441`、`448` | 各自的 step |
| `NativeCommand9AIPresentationJob::drawn`、`NativeCommand9PlayerJob::drawn` | `native_command9_ai_presentation.go:447`、`454`；`native_command9_player_presentation.go:262`、`298` | 各自的 step（player 的 hold 階段不等旗標） |
| `NativeCommand1012Job::drawn` | `native_command10_12_presentation.go:321`、`344` | main 與 result 階段；prelude 階段等 `native2189_a` 結束 |
| `NativeCommand24／29PresentationJob::drawn` | command24 `475`、`486`、`496`、`535`；command29 `519`、`530`、`541`、`583` | 各自的 step |
| `NativeCommand32…35PresentationJob::drawn` | command32 `514`、`520`；command33 `479`、`485`；command34 `528`、`534`；command35 `545`、`551` | 各自的 step |
| `NativeCommandHealPresentationJob::drawn`、`NativeCommandModifierPresentationJob::drawn` | `native_command_heal_presentation.go:474`、`493`；`native_command_modifier_presentation.go:127`、`136` | 各自的 step（補血只在畫格階段） |
| `NativePhysicalScene::prelude_drawn` | `native_physical_scene.go:383`、`387` | A 組 `step_attack_presentation_tick` 的前奏 9 幀 |
| `NativePhysicalScene::lead_drawn` | `native_physical_scene.go:404`、`408` | 同上，出發與捲動（第一章沒有） |
| `NativePhysicalBodyPlayback::drawn` | `native_physical_body.go:430`、`452` | `step_native_physical_body_millis`：每個有畫面的工作要一次回報才累積等待時間 |
| `drawNativePhysicalPrelude` 寫的 `loadErr` | `native_physical_scene.go:380`、`391`、`397`、`401`、`412` | HD 前奏／本體畫不出來；流程端要收到失敗才不卡住 |

### D 組：虛擬時鐘與輸入

- D 組沒有讀牆鐘也沒有讀鍵盤：物理演出以 A 組 `step_attack_presentation_tick` 傳入的顯示 tick 毫秒推進，指令演出依呈現回報逐格推進，`native_delay_ticks(500)` 的停留也是幀數。`battle_fpt` 讀環境變數 `FD2_BATTLE_FPT`（同 Go）。
- 升級對話的推進鍵（`step_native_level_up_dialogue(advance)`）由呼叫端從 `tick_input` 組出。

### D 組：共用變更需求

本工作樹已以最小改動先做（主代理整合時決定採用）：

| 項目 | 原因 | 寫法 |
|---|---|---|
| `main.rs` 尾端 `mod main_d_test;` 三行 | D 組 `main.go` 函式的測試 | 緊鄰 B 組的 `mod main_b_test;` |
| 6 個原本「等 D 合併」的測試拿掉 `ignore`；`test_native_story_advance_accepts_escape_like_enter` 改標實際停點（B 組 R8 的 `dlgWrap`） | `--ignored` 跑過 | 只改屬性行 |

需要主代理或別組決定：

| 項目 | 原因 | 建議 |
|---|---|---|
| A 組 `step_attack_presentation_tick` 呼叫 `step_native_physical_body_millis` 前把 `native_scene` 取出 | 沒有原生地圖素材時本體直接 `finish_attack_presentation`；Go 那時看得到 scene（清 VGA、停物理音效），Rust 看不到。第一章有原生地圖素材，走 DAC 漸變路徑不受影響 | 把 step 改成讀寫 `self.atk.native_scene`（不收 `scene` 參數），或在 A 的呼叫端呼叫完再判斷收尾 |
| `begin_native_transient_phases` 的 `selectors` 維持骨架的 `&mut [u8]` | 只讀，但 C 組兩個呼叫端傳 `&mut [..]`，改成 `&` 會讓 clippy 抓 `unnecessary_mut_passed` | 整合時一起改成 `&[u8]` |
| `NativeTransientPreviewSaved` 的欄位清單 | 見「D 組：預覽」 | 別組改到預覽路徑的寫入端時同步 |
| HD 凍結來源需要擁有資源的 `NativeFrameInput` | 見「D 組：HD 預凍結延後」 | R6 由 `fd2-game` 存資源本身、凍結時記下重組所需的小型描述（同 C 組 `native_map_frame_source` 的建議） |

### D 組：KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `death-flag-map-order` | Go `range` map 隨機，Rust 依鍵升冪（`nativeDeathFlagPrelude`、`freezeModernHDDialogueChrome` 的格子檢查） | 只在多筆同時不合法時回報的項目不同 |
| `transient-preview-in-place` | 預覽在 `self` 上就地執行再還原，不複製 `Game` | 只要保存清單完整，結果相同；單位視窗素材快取會留下 |
| `hd-preflight-scene-deferred` | Go 在忠實模式也凍結 HD 地圖場景，Rust 不凍結（R6） | 結果只給 HD 繪製讀；忠實模式流程不受影響 |
| `panel-text-identity` | Go 以 `*modernBattlePanelText` 指標相等辨認同一塊面板，Rust 比對原點、名稱、數值、外框、字型與原生像素 | 同一場景內兩者等價 |
| `mode5-audio-after-apply` | Go 在 `ApplyNativeAIMode5EventWithAudioCue` 的回呼裡直接 `playSFX`，Rust 套用完再依序播放 | 只在套用失敗時 Go 已先播了音效 |
| `reward-message-owner-take` | 掉落訊息的關框延續在執行時才從 `nativeSystemEndTurnUI` 取出訊息（Go 捕捉指標） | 關框期間沒有別的寫入端替換這個欄位 |
| `transient-candidate-deep-clone` | Go 的候選是淺複製 `State` 再逐筆複製單位，Rust 深複製整個 `State` | 只在 Go 經共用切片在失敗路徑改到 `g.st` 時不同；目前的寫入端都寫候選自己的單位與記錄 |
| `shot-ai-log-text` | `FD2_SHOT_AI` 的診斷以 `eprintln!` 輸出，沒有時間前綴；`%v`／`%+v` 改成 Rust 的 `{:?}` | 只影響診斷輸出 |
| `gold-tile-embedded-bytes` | Go `//go:embed` 的 PNG 在 Rust 是位元組常數 | SHA-256 由單元測試核對 |
| 分身組的 `presentation-units-from-st`、`heal-rollback-by-index` | 見上；command0～9_ai 的 `fail*` 遇到 `None` 單位時略過（Go 解參考 nil 會 panic），command10_12、24、29、9_player 以 `expect` 對應 | 正式路徑的工作只在戰場上建立 |

`NORMALIZATIONS`：無（D 組沒有黃金差分）。

### D 組：測試

`tools/rust_game_test.sh` 同樣的檢查（`FD2_REQUIRE_ORIGINAL=1`，輸出沒有「略過」）：整個 crate 266 通過、8 個 `ignore`（等 E 5 個、黃金腳本 2 個、B 組 R8 1 個）。D 組新增 60 個測試，全部通過：

| 檔 | 測試 |
|---|---|
| `native_command{1,2,3,5,6,7,8,9_ai,9_player,10_12,33,34,35}_presentation/*_test.rs`（分身） | 31 個 Go 測試；共用夾具在 `native_command1_presentation_test.rs` |
| `main/main_d_test.rs` | `atk_animation_test.go` 4 個（`:12`、`:38`、`:199`、`:257`）、`phase_banner_test.go:13` 的長度部分、`native_death_program_test.go:189`；補充 4 個（橫幅幀數與截圖模式、`awardDeathReward` 一次性與死亡程式登記、`battleFPT`／`figaniIndex`、`resetAllNativeMapPoses`） |
| `native_level_up_dialogue/native_level_up_dialogue_test.rs` | `native_level_up_dialogue_test.go` 3 個、`native_transient_phase_test.go:311`；補充 2 個 |
| `native_physical_scene/native_physical_scene_test.rs` | `native_physical_scene_test.go` 的 `:61`（真實分離素材包建第八章 BG55／TAI55 場景）、`:79`、`:100`、`:156` 與 `:183` 的 player 分支 |
| `native_physical_body/native_physical_body_test.rs` | `native_physical_body_test.go:30`（多擊、反擊、狀態與暴擊脈衝、最後還原畫格）；補充 1 個（`step_native_physical_body_millis` 等回報與餘數） |
| `native_attack_assets/native_attack_assets_test.rs` | `native_attack_assets_test.go:13`、`:101`（子行程換空素材包）；補充 1 個 |
| `modern_hd_dialogue_chrome/modern_hd_dialogue_chrome_test.rs` | 嵌入素材 SHA-256、取色規則與拒收（`modern_hd_dialogue_chrome_test.go:174` 的來源拒收段） |

改環境變數的 Go 測試（`FD2_BATTLE_FPT`、`FD2_ASSET_PACK`）以 F 組的 `f_child_env` 在子行程執行。

原本等 D 的測試：`finishSelectedWait` 4 個、`reset_action_overlay_lifecycle_clears_end_turn_owner_and_ring`、`test_beat_sequence_end_triggers_node_transition` 通過，拿掉 ignore；`test_native_story_advance_accepts_escape_like_enter` 現在停在 B 組 `dlg_page_count` 的 R8 `dlgWrap`，改標那個停點。

R5 測試清單（需要 `Draw`、GPU 圖片或畫面用的 `r8` 函式，不在本階段移植）：

| 測試 | Go 檔:行 | 原因 |
|---|---|---|
| `TestPhaseBannerScheduleFollowsTheBiosTickContract` 的逐幀部分、`TestPhaseBannerHoldKeepsTheLastEnterStep` | `phase_banner_test.go:13`、`:86` | `phaseBannerStep`／`phaseBannerSlideOffset` 只給繪圖用（`r8`） |
| `phase_banner_glyph_test.go` 5 個 | `:14`、`:93`、`:126`、`:161`、`:186` | `blitPhaseBannerGlyphs` 是繪圖（`r8`） |
| `TestFIGANIFrameAtDisplayTickUsesNativeDelays`、`TestNativeImpactDACRequiresRawFrameAndDamageProvenance`、`TestBattleImpactHPCommitsPostHitValueAtImpactBoundary`、`TestNativeImpactDisplacementPreserves2939DPhaseAndDirection`、`TestAttackPresentationTickFollowsTheBiosTick`、`TestAttackPresentationTicksKeepsTheRemainder`、`TestAttackPresentationRunsBothStages` | `atk_animation_test.go:55`、`:69`、`:91`、`:104`、`:127`、`:149`、`:287` | 受測的是 A 組 `main.go` 的演出推進與繪圖輔助，由 A 組或階段 3 移植 |
| `TestNativePhysicalBodyGPU`、`TestNativePhysicalReturnClearsVGA`、`TestNativePhysicalReturnWaitSixBIOSTicks` | `native_physical_body_test.go:349`、`:769`、`:818` | 以 `Draw` 推進 |
| `TestNativePhysicalDepartureGPU`、`TestNativePhysicalPreludeGPU`、`TestNativePhysicalOwnerMapHandoffFromOracle` | `native_physical_scene_test.go:586`、`:723`、`native_physical_owner_test.go:27` | GPU 圖片或 `Draw` |
| `TestNativeDeathRewardDiscardCommitsOnlyAfterItemPanelClose`、`TestNativeDefeatRequiresDrawAndFixedHolds`、`TestNativeDefeatChapter12ReturnsTitleAndStartResetsCampaign` | `native_death_reward_ui_test.go:155`、`native_defeat_test.go:53`、`:126` | 以 `Draw` 推進（另需 R8 的滿欄提示與敗北演出） |
| HD 的 GPU 測試 | `modern_hd_battle_surface_test.go:142`、`:568`、`modern_hd_battle_camera_gpu_test.go:89`、`modern_hd_battle_scroll_test.go:350`、`:444`、`modern_hd_battle_scroll_lifecycle_test.go:20`、`modern_hd_battle_panel_test.go:238`、`:353`、`modern_hd_battle_panel_style_prototype_test.go:76`、`modern_hd_player9_map_gpu_test.go:287`、`:350`、`modern_hd_player9_stage_gpu_test.go:151`、`modern_hd_transient_expiry_test.go:117`、`:457`、`modern_hd_indexed_transition_gpu_test.go:277`、`modern_hd_commands10_12_map_gpu_test.go:208`、`modern_hd_dialogue_chrome_layer_test.go:152`、`modern_hd_gold_dialogue_test.go:287` | GPU 圖片（同時是 R6 的 HD） |
| 分身組列的指令演出測試 | `native_command3_presentation_test.go:12`、`native_command6_presentation_test.go:163`、`:955`、`native_command29_presentation_test.go:13`、`native_command10_12_presentation_test.go:17`、`:69` | 以 `Draw` 推進（另需 `r8` 的 confirm 分支或 AI 執行路徑） |

其他沒有移植的 D 組主題 Go 測試（不需要畫面，所以不列 R5）：

- 受測或夾具是 `r8` 函式：`native_transient_phase_test.go` 的 `:14`..`:138`、`:151`、`:272`、`:290`、`:358`（夾具 `nativeCurrentSaveTestGame` 經 `buildNativeCurrentSaveStored`，受測的 `applyNativeTransientPhase(s)` 是 `r8`）；`native_command24_presentation_test.go` 8 個、`native_command29_presentation_test.go` 4 個、`TestStartNativeCommand33／34／35…`（start 函式是 `r8`）；`native_ai_physical_atomic_test.go` 2 個（mode 11、AI 指令 0）；`TestNativePhysicalSceneMissingBGStopsPlayerAndMode11BeforeSettlement`、`:156`／`:183` 的 mode11 分支、`TestNativePhysicalDepartureMissingLayerStopsBeforeSettlement`（`executeNativeAIMode11Physical`、出發段是 `r8`）；`native_death_reward_ui_test.go` 其餘 3 個（滿欄丟棄提示）；`native_defeat_test.go:18`、`:113`、`native_defeat_parity_test.go:62`（敗北演出）；`native_death_program_test.go:129`、`:165`（死亡程式的 `staging`）。
- 原版 oracle 或整段流程（階段 3）：`native_physical_body_test.go` 的 `NormalOracle`／`MapReturnCompleteFrameFromOracle` 7 個與 `:107`、`native_physical_scene_test.go:356`、`:425`、`native_action_death_present_test.go` 7 個、`native_death_program_test.go:83`、`:228`、`TestPlayerPhysicalAttackPreflightsSeparatedPairBeforeMutation`、`…LoadsDynamicSeparatedPairWithoutArchive`（`native_attack_assets_test.go:36`、`:68`，經 `confirm` 走整段玩家攻擊並比對 Go 亂數序列）、`TestCompatiblePhysicalReturnKeepsOwnVGA`（`native_physical_body_test.go:806`，受測的 `finishAttackPresentation` 是 A 組）、`native_transient_phase_test.go:319`。
- HD（R6）：`modern_hd_*_test.go` 其餘非 GPU 的測試（battle surface 5、physical sfx 4、battle camera 5、battle scroll 4、battle panel 4、compound map 2、player9 map 4、player9 stage 3、transient expiry 2、indexed transition 7、commands10_12 map 2、dialogue chrome 1、gold dialogue 2），都經 HD 主題、HD 凍結來源或 HD 繪製。

黃金差分：D 組沒有加。可以逐幀比對的是指令演出與物理演出的 step，但它們要等呈現回報；適合在階段 3 以收 `drawn` 回報的驅動端或重播檢查點比對。

### D 組：fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate，也沒有發現缺少的函式。`battle::Unit`／`State`、`fdother::Frame` 有私有欄位，測試以 `build!` 巨集先 `default()` 再寫入。`Cargo.lock` 沒有變動。

## R4 階段 2：E 組（城鎮、商店、教會與整備）

2026-11-15，代號 `r4e`，合併基準 `57e34259`。範圍是 `PORTING.json` 裡 `group` 為 `E` 的 70 個函式（含 `main.go` 的
`setupPreparation`、`campInput`、`leaveHotel`），另加主代理指派的 A 組 `draw_modern_battle_panel_ink`。

### E 組：移植結果

| 項目 | 數量 |
|---|---|
| E 組函式 | 70 個全部有本體；另隨呼叫端補移植 9 個 `r8` 小函式（下表） |
| 整個本體是 `todo!()` 的 | 0 個 |
| 分支停在 `todo!()` 的 | R8 12 處、R6 5 處（見下） |

R8 的 `todo!` 都在第一章重播沒有執行到的分支（覆蓋率取自 `work/r4-stage0-20261114/cover.out` 的區塊計數），呼叫的 Go 函式在
`PORTING.json` 標 `r8`：

- `camp_input`：教會選單以下的全部輸入（`handleNativeChurch*Input`、`returnToNativeChurchMenu`，`main.go:5121`）與商店輸入
  （`handleNativeShopInput` 與相容購買／販賣路徑，`main.go:5251`）。城鎮、劇情、選項、整備、酒店、結局與戰鬥分支照 Go 移植。
- `handle_native_preparation_input`：獨立整備的記錄槽、必要角色提示、出擊名單確認、出發（`acceptTownDeparturePrompt` →
  `finishNativePreparationDeparture`）、選人的 Enter 與獨立整備的 ESC，共 8 處。第一章執行到的城鎮出口提示（左右換選項、
  ESC 或「否」收框回城鎮）與選人的方向鍵已移植。
- `handle_native_hotel_input`：讀檔槽的 Enter（`confirmNativeHotelLoadSlot`）。
- `step_native_shop_ui_lifecycle`：購買後的裝備面板（`stepNativeShopEquipPanelLifecycle`）。

R6 的 `todo!` 都是 HD 文字擷取：`modern_hd_facility_font`（以 `WithNativePresenter` 換上記錄 HD 文字的 presenter）、
`begin_modern_hd_facility_text`、`capture_modern_facility_list_text`、`begin_modern_hd_shop_digits`、`modern_hd_decimal_sprite`
（`TextPlaceholder` 的繪字回呼）。Go 的 presenter 與佔位回呼在繪字時寫回 `g.font.indexedHD`，Rust 的 `fdtxt::NativePresenter`
是 `Arc<dyn Fn>`、佔位回呼要 `'static`，要寫回 `Game` 須改成共享的擷取狀態，屬於 R6 的 HD 文字層設計。各函式在 `todo!` 之前照 Go
移植退出條件（`modernHDText`、`font`、`nativeClassUI` 為 nil 等）。

隨呼叫端補移植的 `r8` 函式（本體照 Go）：

| Go | Rust | 呼叫端 |
|---|---|---|
| `native_town_secret_input.go:nativeBIOSFunctionScan` 與 `nativeFunction*` 常數 | `native_bios_function_scan`、`NATIVE_FUNCTION_*` | `pressed_native_town_secret_scan` |
| `native_town_ui.go:captureNativeTownCaller`、`revealNativeTownSecret` | `Game::capture_native_town_caller`、`Game::reveal_native_town_secret` | `camp_input` 的城鎮分支 |
| `native_shop_ui.go:stepNativeShopUIPulseTick` | `Game::step_native_shop_ui_pulse_tick` | `step_native_shop_ui_lifecycle` |
| `native_church_ui.go:stepNativeChurchUIPulseTick` | `Game::step_native_church_ui_pulse_tick` | `step_native_church_ui_lifecycle` |
| `native_preparation_ui.go:stepNativePreparationCycleTick` | `Game::step_native_preparation_cycle_tick` | `step_native_preparation_ui_lifecycle` |
| `native_hotel_ui.go:currentNativeHotelInput` | `current_native_hotel_input`（改收 `&TickInput`） | `camp_input` 的酒店分支 |
| `main.go:applyHotelServiceSelection`、`stepCampaignMenu` | `Game::apply_hotel_service_selection`、`Game::step_campaign_menu`（`main.rs`，緊鄰 `leave_hotel`／`camp_input`） | `camp_input`、`handle_native_hotel_input` |

`native_church_ui.go:nativeChurchUIBlocksInput`（`r8`）只是 `g.nativeChurchUIJob != nil`，直接寫在 `camp_input`。Rust 新增、沒有 Go
對應的項目：`native_preparation_input.rs` 的 `leave_preparation`（Go 的區域閉包）與 `Game::close_preparation_prompt_then`
（Go 的區域閉包 `closeThen`）、`modern_hd_facility_dialogue.rs` 的 `facility_dialogue_key`。

### E 組：虛擬時鐘、輸入與呈現回報

- 城鎮、商店、教會、轉職／確認框與整備選人的脈衝都由 `NativeBIOSClock::sample(now)` 換算 BIOS tick，`now` 來自 A 組的
  `game_now()`（虛擬時鐘）；城鎮的 tick 由 A 組 `update` 傳入 `step_native_town_ui_lifecycle`。E 組沒有讀牆鐘。
- 輸入一律讀 `tick_input`：`camp_input` 開頭複製一份本幀輸入；`native_modifier_held`、`pressed_native_town_secret_scan`、
  `current_native_hotel_input` 改收 `&TickInput`（見簽名變更紀錄）。
- 下列旗標在 Go 由 `Draw` 設定，對應的 `step*` 等旗標才前進；Rust 的流程端不設，階段 3 的呈現回報要涵蓋：

| 旗標 | Go 寫入端 | 等它的流程 |
|---|---|---|
| `NativeClassUIJob::drawn`（整備提示、轉職／復活確認、商店確認等共用工作） | `drawNativeClassUIJob`（`native_class_ui_lifecycle.go:179`） | `step_native_class_ui_lifecycle`：開框、收框每格一次回報，收框另要還原畫面一次回報才呼叫延續 |
| `Game::native_shop_ui_job` 的 `drawn` | `drawNativeShopUIJob`（`native_shop_ui.go:1495`） | `step_native_shop_ui_lifecycle` |
| `NativeChurchUIJob::drawn` | `drawNativeChurchUIJob`（`native_church_ui.go:214`） | `step_native_church_ui_lifecycle` |
| `NativeTownDepartureJob::drawn` | `drawNativeTownDeparture`（`native_town_departure.go:86`） | `step_native_town_departure` |

E 組的測試照 Go 測試直接寫 `drawn = true`，等同回報。

### E 組：忠實模式下的 HD 預檢

> 已被取代（#330 第五片，2026-11-29）：Rust 不再跳過這份預檢，忠實模式也照 Go 建立描述與其餘四種轉場的描述，
> 見「R6 HD 設施轉場綁定（#330 第五片）」。下面是當時（R5）的決定紀錄，`facility-hd-precompute-faithful-skip` 已移除。

Go 的 `bindModernFacilityServiceMenu`（商店、教會服務選單的開框與收框）只看 `g.font.sf != nil`，與 HD 介面開關無關：載入 TTF 後，
忠實模式也會預先建立 HD 描述，過程以 HD 文字擷取重組畫面（上面的 R6 函式）。這份描述只有 HD 繪製
（`drawModernHDFacilityServiceMenu`，R6）與輸入稽核的 `lastDraw`（只由 HD 繪製寫入）讀取，不影響節點、交易或延續。Rust 照 Go 移植
全部前置檢查，在 HD 介面關閉時於前置檢查之後回 `None`（KNOWN_DIFFERENCES `facility-hd-precompute-faithful-skip`），不進入要 TTF
擷取的部分；HD 介面開啟時照 Go 往下做，停在 R6 的 `todo!`。要主代理確認這個作法；若要逐位元組保留 Go 的預檢，需要 R6 的擷取狀態。

`snapshot_native_preparation_transition`（整備提示的 HD 配方）不需要 TTF，忠實模式照 Go 建立。

### E 組：HD 面板文字的字級量測（主代理指派）

C 組回報：`prepareNativePlayerMovement` 與物理演出在字型有 TTF、`localeEntities` 存在時收集 HD 面板文字，`renderBattlePanelText` 以
`raster` 預檢（`modern_hd_battle_panel.go:114`），預檢失敗會讓流程回錯誤；`raster` 呼叫 `drawModernBattlePanelInk`。E 組把
`draw_modern_battle_panel_ink`（A 組檔，本體原是 `todo!("R6")`）改成：

- 照 Go `modern_hd_battle_panel.go:224` 逐行移植字級搜尋：`int(f.effectiveScale(maximum))` 向零截斷，從大到小試到 24，
  `faceFor` 取不到 face 回 `modern HD panel: font unavailable`，找不到不超框（`Dx+2`、`Dy+2`）的字級回
  `modern HD panel: text exceeds safe rectangle: %q`。
- 量寬經 `Font::measure` 的 `bound_string`。Go 這裡用 `font.BoundString`（x/image v0.12.0 `font/font.go:245`）再取
  `Floor`／`Ceil`，量測器的契約是 Ebiten `text.BoundString`（v2.6.6 `text/text.go:281`）。兩者對單行字串的聯集相同：
  `fixed.Rectangle26_6.Union` 本身略過空矩形，x/image 另以 `!b.Empty()` 略過；只在字串含 `\n` 或全是空白字形時不同，面板字串
  （名稱、`LV·`、`HP`、`MP` 與數字）都不是（強推論，依兩份原始碼）。
- 找到字級之後的點陣化（陰影與前景兩次 `font.Drawer.DrawString`）是 R5。Rust 不畫字、直接回成功，不寫成 `todo!`，否則忠實模式照樣
  停住；`raster` 的畫布與 `key` 因此沒有文字墨跡（KNOWN_DIFFERENCES `panel-ink-measure-only`，只有 HD 繪製讀它們）。
- 沒有注入量測器卻有 TTF 時停在 `todo!("R5: …")`，與 A 組 `Font::width` 相同。

### E 組：交易

第一章重播只執行到城鎮選單、出口提示、商店與教會服務選單的開框，以及酒店選單；購買、販賣、裝備、轉移、復活與轉職的交易函式都標
`r8`（`handleNativeShopInput`、`handleNativeChurch*Input` 等），R4 沒有移植，也沒有重寫規則層。R8 移植這些分支時呼叫 `fd2_campaign`
既有的 `reserve_good`、`finalize_good`、`sell_slot`、`equip_item`、`recompute_equipment`、`revive_unit`、`native_class_change_target`。

### E 組：共用變更需求

本工作樹沒有改 `Game`、`support.rs` 或別組的型別。動到別組檔的地方（都只限必要的行）：

| 檔 | 改動 | 原因 |
|---|---|---|
| `main.rs`（A 組 `update_frame`） | 四處 `native_modifier_held()` → `native_modifier_held(&input)` | 簽名改收本幀輸入 |
| `player_poster_controls.rs`（A） | `native_modifier_held(&self.tick_input)` | 同上 |
| `modern_hd_battle_panel.rs`（A） | `draw_modern_battle_panel_ink` 本體與檔尾 `mod modern_hd_battle_panel_ink_test;` | 主代理指派 |
| `title/title_test.rs`、`main/main_a_test.rs` | 拿掉三個「等 E」的 ignore 屬性行 | `--ignored` 跑過通過 |
| `save/save_test.rs` | 兩個「等 E」改標「等 D 合併（停在 cancel_native_command32_presentation）」 | 實際停點 |

需要主代理決定：

| 項目 | 原因 | 建議 |
|---|---|---|
| `facility-hd-precompute-faithful-skip` | 見「忠實模式下的 HD 預檢」 | 已解除（#330 第五片）：共享擷取狀態在第四片建立，提前返回拿掉，忠實模式也建立描述 |
| `NativeServiceMenuPresentation::shop_job`／`church_job` | Go 存工作指標，HD 繪製以指標比對身分；Rust 的工作由 `Game` 擁有 | 已解除（#330 第五片）：描述由工作持有，欄位移除；身分見「R6 HD 設施轉場綁定」的「偏離 Go 的地方」 |

### E 組：KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `preparation-roster-map-order` | `setupPreparation` 以 `range g.partyRoster`（隨機）補上不在 JOIN 順序裡的成員；Rust 依 ID 排序 | 只在名冊有 JOIN 順序以外的成員時影響選人順序；Go 本身不可重現 |
| `facility-hd-precompute-faithful-skip`（已移除，#330 第五片） | 原本：HD 介面關閉時不建立服務選單的 HD 描述 | 現在忠實模式也建立；只給 HD 繪製與輸入稽核的呈現紀錄讀 |
| `panel-ink-measure-only` | HD 面板文字只量字級、不畫字 | 只給 HD 繪製讀；預檢的成敗與 Go 相同 |
| `facility-dialogue-key-bytes` | `prepareModernHDFacilityDialogue` 的快取鍵是自訂位元組序列的 SHA-256，不是 Go `json.Marshal` 的 | 鍵只和自己比對 |
| `facility-dialogue-font-identity` | Go 以 `h.font == g.font` 比字型指標，Rust 以 `same_panel_font` | 同 C 組 `panel-font-identity` |
| `shop-assets-map-order` | `loadNativeShopUIAssets` 以 `range` map 載入三個變體，Rust 依變體排序 | 只在同時有多個缺件時回報的項目不同 |
| `town-source-value-copies` | `nativeTownFrameSource` 的 `strings`／`font` 在 Go 是指標，Rust 存複本 | 素材載入後不再改寫 |

`NORMALIZATIONS`：無（E 組沒有黃金差分）。

### E 組：測試

`tools/rust_game_test.sh`（`FD2_REQUIRE_ORIGINAL=1`，輸出沒有「略過」）：全 crate 234 通過、13 ignore（含 2 個由黃金腳本執行）。
E 組新增 33 個測試（Go 移植 27、Rust 補充 6），31 通過、2 個 `ignore`；另外原本等 E 的 5 個：3 個通過、拿掉 ignore，2 個改標等 D。

| 檔 | Go 來源 | 測試 |
|---|---|---|
| `native_class_ui_lifecycle/native_class_ui_lifecycle_test.rs` | `native_class_ui_lifecycle_test.go` 7 個 | 7 |
| `native_preparation_ui/native_preparation_cycle_test.rs` | `native_preparation_cycle_test.go` 6 個 | 6 |
| `native_town_ui/native_town_ui_test.rs` | `native_town_ui_test.go` 5 個 | 5 |
| `native_church_ui/native_church_ui_test.rs` | `native_church_ui_test.go` 3 個 | 3 |
| `native_shop_ui/native_shop_ui_test.rs` | `native_shop_ui_test.go:697`、`:1100` | 2 |
| `native_class_ui/native_class_ui_test.rs` | `native_class_ui_test.go:202` | 1 |
| `native_hotel_ui/native_hotel_ui_test.rs` | `hotel_trace_test.go:18` | 1（ignore） |
| `native_town_secret_input/native_town_secret_input_test.rs` | `native_town_secret_input_test.go:5` | 1 個 Go、2 個補充（`TickInput` 修飾鍵與 F 鍵） |
| `native_preparation_input/native_preparation_input_test.rs` | `preparation_test.go:95`（部分：中段的 `restartPreparationSelection` 是 `r8`） | 1 個 Go、2 個補充（`setup_preparation` 的順序與名額；城鎮 → 出口提示 → ESC 回城鎮整段，ignore） |
| `modern_hd_battle_panel/modern_hd_battle_panel_ink_test.rs` | 無（Go 的面板測試都以真 TTF 繪字） | 2 個補充（假量測器驗字級搜尋與兩個錯誤） |

| ignore | 等 | 停點 |
|---|---|---|
| `test_campaign_town_hotel_raw_route_return_trace`、`town_exit_prompt_escape_returns_to_same_town_selector` | D | `enter_node` 經 `reset_action_overlay_lifecycle` 停在 `cancel_native_command32_presentation`；本地把 D 的四個 `cancel_native_command3x_presentation` 暫改成「沒有工作就返回」後兩個都通過（只是驗證，已還原） |
| `save_test.rs` 的 `campaign_save_load_restores_town_boundary_and_party`、`title_json_load_accepts_saved_zero_chapter_and_keeps_bytes` | D | 同上；同一個暫改下兩個都通過 |

Go 以 `t.Setenv("FD2_ASSET_PACK", …)` 指向分離素材包的測試，Rust 沿用 `tools/rust_game_test.sh` 對整個測試行程設定的同一個變數；
`FD2_ORIGINAL_*` 只影響 Go 的封存檔退路，Rust 的載入器只讀分離素材包，所以 Go 以「封存檔不存在」證明不讀封存檔的部分自然成立。

R5 測試清單（需要 `Draw`、GPU 圖片或真 TTF 量寬／繪字，不在本階段移植）：

| 測試 | Go 檔:行 | 原因 |
|---|---|---|
| `TestNativeTownDeparturePreflightAndPresentBoundary`、`TestNativeTownDepartureFromOracle` | `native_town_departure_test.go:22`、`:151` | 以 `Draw` 推進（另需 `r8` 的 `startNativeTownDeparture`；後者是原版對照） |
| `TestDrawNativeClassListUsesPlayerOriginalAssets` | `native_class_ui_test.go:13` | 斷言 `Draw` 的畫面（另走轉職、復活的 `r8` 函式） |
| `TestNativeChurchRuntimeUsesPlayerOriginalSceneAssets` | `native_church_ui_test.go:156` | `drawNativeChurchMenu` |
| `TestNativeShopProductionOwnerDrawsOriginalMenuAndPurchaseList` | `native_shop_ui_test.go:20` | 以 `Draw` 推進（另走購買、販賣、裝備、轉移的 `r8` 函式） |
| `TestOfficialShopItemNamesFitNativeSafeRectangle`、`TestOfficialCharacterNamesFitNativeRosterRectangle`、`TestOfficialBattleNamesFitNativePanelRectangle`、`TestOfficialCommandNamesFitNativeGridCell`、`TestOfficialClassNamesFitClassChangeTargetRectangle`、`TestOfficialShopMessagesFitNativeDialogueRectangle` | `native_shop_locale_test.go:10`、`:41`、`:74`、`:109`、`:141`、`:163` | 以真 TTF 量寬核對四語系譯名與商店訊息 |
| `TestModernHDTextRequiresCompleteHDAndKeepsLogicalMetrics` | `modern_hd_text_test.go:10` | `Draw` |
| `TestModernHDFacilityDialogueRuntimeGPU`、`TestModernHDServiceMenuSourceAndFallback` | `modern_hd_facility_dialogue_test.go:166`、`modern_hd_service_menu_transition_test.go:31` | GPU 圖片或 HD 繪製（R6） |
| `TestModernHDPreparationTransitionRecipesMatchNativeFrames`、`TestModernHDPreparationBackgroundFrozenSourceAndFallback`、`TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob`、`TestModernHDPreparationTownBackgroundRuntimeGPU`、`TestModernHDPreparationDialogueRuntimeGPU`、`TestModernHDPreparationCursorRuntimeGPU` | `modern_hd_preparation_transition_test.go:19`、`:145`、`:619`、`:354`、`:361`、`modern_hd_preparation_cursor_test.go:266` | `Draw` 或 GPU（R6） |

其他沒有移植的 E 組主題 Go 測試（不需要畫面，所以不列 R5）：

- 受測函式是 `r8`：`native_town_ui_test.go:188`、`native_church_ui_test.go:14`、`native_shop_ui_test.go:785`、`:862`、`:940`、`:1027`
  （截圖狀態）；`native_church_ui_test.go:189`（`handleNativeChurchMenuInput`）；`native_preparation_ui_test.go` 4 個（記錄槽、
  `composeNativePreparationFrame`）；`preparation_test.go` 其餘 4 個（`acceptTownDeparturePrompt`、`restartPreparationSelection`、
  `togglePreparationSelection`）；`hotel_trace_test.go:62`、`:89`、`:112`、`:140`（`confirmNativeHotelLoadSlot`）；
  `modern_hd_facility_dialogue_test.go:83`、`modern_hd_preparation_transition_test.go:514`、`:576`、`modern_hd_preparation_cursor_test.go:273`
  （HD 的 `r8` 函式）。
- 別組主題或整段流程：`hotel_trace_test.go:172`（傳聞劇情）、`:209`（同源探針）、`native_shop_locale_test.go:248`（A 組語系目錄）、
  `native_church_*_path_test.go`、`native_shop_*_path_test.go`、`town_shop_early_mid_late_e2_test.go`、`native_title_to_town_test.go` 等
  走完整交易或章節的測試，在 R8 或階段 3 的重播移植。

黃金差分：E 組沒有加。城鎮、轉職與教會的脈衝計數、選單換位都是小型純函式，Go 測試的期望值已逐條覆蓋（含有號 BIOS 字繞回）；開框、
收框與延續要呈現回報才前進，適合在階段 3 以重播檢查點比對。

### E 組：fd2-rules／fd2-campaign 缺口

沒有改那兩個 crate。`campaign::compose_native_church_scene` 的 `strings`／`font` 收借用（Go 是可為 nil 的指標），Rust 在 nil 時回
`false`，與 campaign 回錯誤相同。

### 整合紀錄（D＋E，階段 2 收尾，2026-11-15）

- D（`8ff1e1eb`、`3c12fbfe`、`dd99b7cc`）與 E（`3341a052`）合併；只有 `PORTING.md` 衝突，以 D 版為底接上 E 段落，E 的 11 列簽名變更併入表格。程式自動合併後直接通過。
- 4 個「等 D」測試通過並拿掉 ignore。`tools/rust_game_test.sh`：304 通過、3 ignore（2 個存檔黃金由腳本執行；`test_native_story_advance_accepts_escape_like_enter` 停在 B 組 R8 的 `dlgWrap`，第一章不會走到）。
- `PORTING.json` 函式狀態依本體重新判定：骨架範圍 565 個中 553 個 `ported`、2 個 `r5`、10 個 `r6`；另 78 個原標 `r8` 的函式隨呼叫端移植為 `ported`。全套 1922 個：ported 631、r5 2、r6 17、r8 1272。
- crate 層的骨架 allow 暫留：`Game::update` 還沒有公開入口，拿掉會出現約 900 個未使用警告。階段 3 接上無畫面驅動端後清理。
- 主代理的決定：
  - E 組 `draw_modern_battle_panel_ink` 只量字級、不畫字，回成功（`panel-ink-measure-only`），接受；忠實模式流程與 Go 相同。
  - E 組服務選單的 HD 預先描述在 HD 介面關閉時跳過（`facility-hd-precompute-faithful-skip`），接受；只有 HD 繪製與輸入稽核讀它。
  - D 組待決留給階段 3：A 的 `step_attack_presentation_tick` 先取出 `native_scene` 的時機（沒有原生地圖素材時與 Go 不同，第一章有素材不受影響）；`begin_native_transient_phases` 的參數可變性；`NativeTransientPreviewSaved` 的還原清單要隨別組新增欄位同步。

## R4 階段 3：呈現回報與第一章無畫面重播（2026-11-15）

代號 `r4i`，合併基準 `92bb5116`。

### 呈現回報介面

`src/game/present.rs`（Rust 新增，沒有單一 Go 檔對應）。契約寫在模組文件：

- `Game::acknowledge_present() -> PresentOwner`：外殼（`fd2-app`，R5）每畫完一幀呼叫一次；無畫面驅動端在 Go 呼叫
  `g.Draw(screen)` 的地方直接呼叫。它照 Go `Draw` 的分支優先序選出本幀的呈現擁有者，做那個擁有者的 `draw*` 函式裡的
  狀態改寫，回傳擁有者讓外殼畫對應的畫面。不畫像素。
- 前置條件只看狀態（幀索引、緩衝長度、調色盤長度），與 Go `draw*` 的 `return false` 條件逐條相同；不成立時走 Go `Draw`
  的失敗路徑。
- 唯一建立的畫面是 `NativePhysicalBodyPlayback::image`：Go 把它快取在演出工作裡，`stepNativePhysicalBodyMillis` 以「有沒有
  快取」決定換幀（`native_physical_body.go:433`、`:484`），所以照 Go 以 `picture_from_indexed` 建立同一份畫面。
- `begin_present_frame` 是 Go `Draw` 開頭的重設，可單獨呼叫；`Game::draw`（A 組，R5）的開頭與它相同；R5 階段 1 起 `draw` 直接呼叫它。

| A 組表 | Go 位置 | Rust |
|---|---|---|
| 1 | `main.go:9356`..`9368` 每幀重設 | `begin_present_frame` |
| 2 | `main.go:9369` HD 橫幅名稱 | R6（`modern_hd_map_gpu` 存在時 `todo!`） |
| 3 | `main.go:9372` `beginModernHDText` | `begin_present_frame` 清 `modern_hd_text`；HD 介面 R6 |
| 4 | `main.go:9386`..`9388` 白閃 defer | `finish_present_frame`，每條 return 路徑都執行 |
| 5 | `main.go:9390` 說明畫面清 HD 文字 | R6 |
| 6 | `captureShot` | fd2-tools，不移植 |
| 7 | 各 `fail*` | END 回收、AI 閒置回收已移植；其他擁有者的 `fail*` 還是 `r8`，見下表 |
| 8 | 演出工作的 `drawn` | 見下表 |
| 9 | `main.go:9768` | `cancel_native_end_turn_recovery("native END recovery: Draw unavailable")` |
| 10 | `main.go:9779`..`9783` | 復原 range、清 job、`loadErr`、`ai_busy = false`（與 Go 同一則訊息） |
| 11、14 | `storyView`、`dlgGrad` 快取 | 畫面資源，R5 |
| 12、16、17 | 地圖整幀、指令環 `markActionOverlayDrawn`、物理面板失敗 | Go `Draw` 尾段（`main.go:9804`..`10188`），R5 `todo!` |
| 13、15 | HD 對話框外框、HD 覆蓋層 | R6 |

逐分支（Go `Draw` 的 if 鏈）：

| 擁有者 | Go draw 函式 | Rust |
|---|---|---|
| `startupBlocked`、`m == nil` | — | 直接回傳 |
| `nativeDefeat` | `native_defeat.go:160` | `drawn`，有斜坡時 `ramp.drawn` |
| `titlePhase` | `title.go:716` | 沒有流程旗標；HD 文字與截圖不在流程 |
| `indexedTransition` | `native_indexed_transition.go:331` | 非 HD：vga 與 256 色齊全才 `drawn`；HD R6 |
| `nativeTownDeparture` | `native_town_departure.go:86` | 非 HD 一律 `drawn`（越界照 Go panic）；HD 介面開啟時 R6 |
| `nativePaletteRamp` | `native_palette_ramp.go:164` | vga 與調色盤齊全才 `drawn`；HD 物理返回 R6 |
| `nativePalettePulse` | `native_palette_pulse.go:158` | 同上 |
| `spawnIntroTransition` | `native_spawn_intro.go:360` | 同上 |
| `nativeEndTurnRecovery` | `native_end_turn_recovery.go:162` | 幀索引、VGA 長度、768 位元組 DAC 與調色盤可解才 `drawn`；否則取消 |
| `nativeAIIdleRecovery` | `native_ai_idle_recovery.go:328` | 幀索引、素材調色盤 256、VGA 長度；否則失敗收尾 |
| `atk`（有原生場景） | `main.go:11231` → `native_physical_scene.go:372`、`native_physical_body.go:414` | 前奏 `prelude_drawn`、出發與捲動 `lead_drawn`、本體 `p.drawn` 與 `p.image`；cue-only 項目不設；本體錯誤寫 `loadErr`。前奏與本體之後、沒有原生場景的近似畫面 R8（R5 階段 2 r5b 依覆蓋率改標，開場與第一章沒有走到）；HD R6 |
| 結局、ch20／ch23／2189A／單位登場／ch28／24B4D、補血、修飾、AI 修飾、指令 0～35、AI 物品、indexed 回合演出、事件 61 | 見 `present.rs` 各 `todo!` 的 Go 行號 | R8：對應的 `fail*` 還沒移植，`drawn` 條件各自不同（例如補血的 FrontHold／DigitHold 不設 `drawn`、`drawn` 先於長度檢查），第一章重播沒有執行到 |

涵蓋：開頭重設、結尾 defer 兩項加 12 個分支已移植；`todo!` 共 26 個（R5 3、R6 9、R8 14）。單元測試
`present/present_test.rs` 5 個（重設、斜坡前置條件、END 回收取消、白閃 defer、成長觀察者交給戰場狀態）。

### 無畫面重播驅動端

`src/game/parity_replay.rs`（`#[cfg(test)]`）與子模組 `parity_replay/`，一個 Go 測試檔一個：

| Rust | Go | 函式 |
|---|---|---|
| `chapter_parity_replay_test.rs` | `chapter_parity_replay_test.go` | `TestChapterParityReplay` 與 `parityReplay` 的方法、輔助函式，共 40 個 |
| `chapter_parity_start_test.rs` | `chapter_parity_start_test.go` | `verifyParityStartSource`、`startFromNormalTitle`、`verifyChapterSlotSave` |
| `chapter_parity_hp_lock_test.rs` | `chapter_parity_hp_lock_test.go` | `parityUpdateGame`；`parityPreservesEnemy` 只有無鎖血政策的分支 |
| `chapter_parity_legacy_end_test.rs` | `chapter_parity_legacy_end_test.go` | `recoverParityLegacyENDSources` 只有「沒有缺 `before_seq`」的分支 |
| `native_chapter_one_play_test.rs` | `native_chapter_one_play_test.go` | `pump`、`closeRing`、`ackPresents`、`answerNativeTreasurePrompt`、`ch01Blockers`、`pendingOwn` |
| `native_title_to_town_test.rs` | `native_title_to_town_test.go` | `journeyTrace` 與 `observe`、`milestone`、`press`、`storyEnterReady`、`storySignature`、`progressSignature`、`driveStory`、`resultInputReachable`、`writeJourney` 等 12 個 |

共 64 個函式；`todo!` 16 個（R5 2：畫面擷取；R8 14：其他章、LOAD 入口、鎖血、#115 拒收攻擊、舊 oracle 的 `before_seq`、
第一章沒有的 mark 與動作種類、寶物提示的 `confirmNativeSystemEndTurn`、第二十四章舞台）。

- `Driver` 持有 `Game` 與 `VirtualFrameClock`；Go 每次 `g.Update()` 讀的牆鐘改成在 `update` 前以 `advance_virtual_frame`
  推進一個邏輯幀。
- `ackPresents` 逐項照 Go：Go 呼叫 `g.Draw` 的三處（城鎮出發、有原生場景的攻擊演出、END 回收）呼叫 `Game::draw` 畫到暫存畫布（R5 階段 3 起；R4 時是 `acknowledge_present`），
  其餘照 Go 只設 `drawn`；地圖快取失效時照 Go 呼叫 `compose_native_map_frame`。
- Go `t.Setenv` 的八個變數（`FD2_TITLE`、`FD2_SEED`、`FD2_MUTE`、`FD2_CAMPAIGN`、`FD2_SHOT_AI`、`FD2_NATIVE_SAVE`、
  `FD2_CUTSCENE_LOG`、`XDG_DATA_HOME`）以 F 組的 `f_child_env` 在子行程設定；父行程先把建構槽複製成 `<out>/FD2.SAV`。
- AI 與升級成長觀察者以 `Arc<Mutex<…>>` 共用游標；AI 觀察者分岔時寫 `ai_order` checkpoint，所以 `checkpoints.jsonl` 的
  寫入端也共用。
- `checkpoints.jsonl` 照 Go `encoding/json` 的欄位順序、`omitempty` 與 HTML 跳脫手寫序列化；`replay-settings.json` 與
  `start-entry.json` 照 `json.MarshalIndent`（兩格與一格縮排、map 鍵排序）。
- 驅動端的 `KNOWN_DIFFERENCES`（都不影響這次的輸出檔）：`journey-known-unit-index`（Go 以 `*battle.Unit` 指標記已見單位，
  Rust 記 `st.units` 索引並在節點改變時清空；只影響援軍紀錄 `spawns`，章重播的 `start-entry.json` 在第一戰取得操作權時就寫出）、
  `ch01-blockers-no-reflection`（失敗訊息只列流程欄位）、`debug-ai-log`（Go `battle.DebugAI = log.Printf` 只是記錄，沒有移植）、
  `ai-diagnostics-subset`（`FD2_PARITY_AI_DIAGNOSTICS` 只印入口與亂數）。

### 比對（`tools/rust_parity_ch01.sh`）

`tools/rust_parity_ch01.sh <輸出目錄>`：在 `fd2-rust:1.99.1-r3` 以 `--release` 跑重播（建構槽、原版輸出、Go 黃金唯讀掛載），
以 `tools/rust_parity_compare.py` 比對，再以 `tools/verify_chapter_parity.py`（`--frame-policy advisory --save-policy
ch01-start-residual-20261017 --oracle-save state-full-r4/FD2.SAV`）各判 Rust 與 Go 輸出一次，收據寫到
`work/rust-build/golden/r4i-<輸出目錄名>-{rust,go}.json`。在工作樹副本中執行時設 `FD2_WORK=<主工作區>/work`。

| 輸出 | 結果 |
|---|---|
| `checkpoints.jsonl` | 40 筆，與 Go 黃金逐位元組相同，SHA-256 `1c846f573434658cabb3cfa486edd5826b401673c3bff411e30cbdc3e18ac0cc` |
| `FD2.SAV` | 逐位元組相同，SHA-256 `f3942ff2288a76d1c736a3a6f6ff8b7661efea0fc9870c323bc49da8805f1860` |
| `start-entry.json`、`replay-settings.json` | 逐位元組相同（不是要求項目，順帶核對） |
| `hotel-save.json` | 階段 3 時位元組不同（Rust `baca933d…`、Go `190b9f8f…`），只在 `party_roster` 的 `OffX`／`OffY`／`Exp` 整數值與 `Spells` 的 nil；#319 修正後逐位元組相同（`190b9f8f…`），比對工具不再正規化 |
| `verify_chapter_parity.py` | 兩份都是 `status=passed`、behavior／nodes／transaction 通過、frames 依政策不要求、保存 `accepted_disclosed_difference`，結論相同 |

竄改反向檢查：把 Rust `checkpoints.jsonl` 第 12 筆的 `rng_word` 改一個值，比對工具列出該筆該欄並以結束碼 1 失敗。

### R4 階段 3 整合紀錄

| 症狀 | 真因 | Go 行號 | 修正 |
|---|---|---|---|
| 設了升級成長觀察者時 `bind_command_learn` 停在 `todo!` | `Game::growth_roll_observer` 的型別（收 `&mut Game` 的 `FnMut`）與 `State::native_growth_roll_observer` 不同，無法照 Go 交給戰場狀態（A 組共用變更需求） | `main.go:4087`..`4088` | 欄位改成 `Option<battle::Callback<dyn Fn(&battle::Unit, u16) -> u16 + Send + Sync>>`，`bind_command_learn` 直接 `clone` 給 `st`；回歸測試 `growth_roll_observer_reaches_battle_state` |

除此之外，第一次完整重播就與 Go 黃金逐位元組相同，沒有其他移植錯誤要修；`fd2-rules`、`fd2-campaign` 沒有改動。
檢查點層的 `KNOWN_DIFFERENCES`：無。

crate 層 `allow(unused, dead_code, unreachable_code, clippy::todo)` 仍保留：驅動端只在測試編譯，正式建置仍沒有呼叫 `update` 的
公開入口。2026-11-15 試算拿掉後 `cargo clippy --all-targets` 有 882 則警告（lib 819、lib test 另 63 則不重複）。

## R5 階段 1：CPU 畫布、Ebiten 語意子集與 Draw 骨架（2026-11-15）

代號 `r5a`，合併基準 `eeb024d7`（含 R5 階段 0）。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。

### CPU 畫布

`src/game/canvas.rs`（Rust 新增，沒有 Go 檔對應），測試在 `src/game/canvas/canvas_test.rs`。放在 `game` 底下而不是 crate 層：
R4 已經把 `*ebiten.Image` 定成 `Picture`，每個繪圖函式的簽名都收 `&mut Picture`／`&Arc<Picture>`；畫布操作寫成 `Picture`
的方法，`screen.DrawImage(img, op)` 一對一寫成 `screen.draw_image(&img, &op)`。`fd2-app` 只讀畫格位元組（`Picture` 的欄位
是 `pub`），之後的 GPU 模式以這裡的輸出當黃金，都不需要畫布操作本身。

**`Picture` 改存預乘 alpha。** R4 的 doc 寫「不預乘」，但 Ebiten 影像在 `NewImageFromImage` 時就預乘，之後混色也在預乘空間，
`ReadPixels` 讀回的也是預乘值；照存才能和 Go 黃金逐位元組比。沒有另立畫布型別。R4 的轉換函式逐一對照：

| 函式 | R4 | R5 階段 1 | 影響 |
|---|---|---|---|
| `picture_from_indexed`（`*image.Paletted`） | 調色盤解除預乘後存 | 原值（`ColorRgba` 本來就是預乘） | 調色盤都是不透明色，位元組不變 |
| `picture_from_paletted`（`color.NRGBA` 調色盤） | 原值 | 依 `color.RGBAModel` 預乘 | 同上 |
| `decode_png_picture`（Go `*image.NRGBA`） | 不預乘 | `uint8((v*a*0x101/0xff)>>8)` | 只有半透明像素會變；原版美術模式的 PNG（舊 tileset、sprite）是全透明或不透明 |
| `masked_rgba`（Go 寫 NRGBA 後再 `NewImageFromImage`） | 原值 | 再預乘一次（與 Go 兩步相同） | 調色盤不透明，位元組不變 |
| `picture_from_rgba`、`native_attack_assets`、`title` 的 AFM 畫格 | 原值 | 不變（Go 本來就是 `*image.RGBA` 或不透明） | 無 |

Go `*image.NRGBA` 對應的 `Picture` 存的是 `NewImageFromImage` 之後的值；Go 直接讀 NRGBA 像素做計算的地方只在 HD，R6 處理。

子集與 Go 對照：

| Go（Ebiten v2.6.6） | Rust |
|---|---|
| `ebiten.NewImage(w, h)` | `Picture::new_image(w, h)`（寬高非正時 panic，同 Ebiten） |
| `ebiten.NewImageFromImage(*image.Paletted)`／`(*image.NRGBA)` | `Picture::from_indexed`（即 `picture_from_indexed`）／`Picture::from_nrgba` |
| `img.Clear()`、`img.Fill(c)` | `clear`、`fill`（覆蓋，不疊合） |
| `img.Set(x, y, c)` | `set`（`color.NRGBA` 先 `ColorNrgba::premultiplied`） |
| `img.WritePixels`、`img.ReadPixels` | `write_pixels`（長度不符 panic）、`read_pixels` |
| `img.SubImage(r)` | `sub_image`（來源）、`sub_image_mut`（目標：`fill`、`clear`、`set`、`draw_image`、`draw_sub_image`、`sub_image_mut`） |
| `dst.DrawImage(src, op)` | `draw_image`、`draw_sub_image` |
| `ebiten.GeoM`（`Translate`、`Scale`、`Element`） | `GeoM`（同樣存 `a-1`、`d-1`，`elements32` 轉 float32） |
| `ebiten.ColorScale`（`Scale`、`ScaleWithColor`） | `ColorScale`（float32 存 `係數-1`） |
| `ebiten.DrawImageOptions` | `DrawImageOptions { geo_m, color_scale }`（source-over、最近鄰、`ColorM` 單位矩陣） |
| `image.Rect`、`r.Intersect` | `rect`、`rect_intersect`（`r.Empty()` 沿用 `font.rs` 的 `rect_empty`） |

公式與出處寫在 `canvas.rs` 的模組文件。旋轉、負縮放、`ColorM`、線性濾鏡、其他混色模式不實作，用到時 panic，不輸出近似值。

測試向量 `src/game/canvas/ebiten_vectors.json`（93 KB，SHA-256 `5ade78bf…c339`）由 `tools/rust_r5_canvas_vectors.sh` 從兩份
Go 實測輸出抽出，輸入檔雜湊寫在檔內 `inputs`：

- 每個實驗保留重建輸入的參數與整張讀回的 SHA-256。測試照 Go 工具重建同一份輸入，以畫布畫一次再比雜湊，雜湊相同即每個通道值都相同：
  階段 0 混色 30 組（每組 196608 個通道值）、階段 1 取樣 89 組（640×400）、語意 11 組。
- 另外逐筆比對常見公式會算錯的值（階段 0 每個非逐值相同候選列出的不符，去重後 546 筆），包括 121 列出的 d=191、a=2 → 189 與
  30×0.55 → 16。
- 反向檢查：`common_rounding_formula_is_rejected` 以 `(d*(255-a)+127)/255` 算 `alpha_sweep_black` 必須得到不同雜湊；另手動把
  `adjust_destination_pixel` 的 11/16 改成 1/2、`mul255` 改成 `(x+127)/255` 各跑一次，取樣、混色與抽樣值測試都失敗（語意實驗
  `over_translucent_dst` 兩式結果相同，不能分辨），改回後通過。

KNOWN_DIFFERENCES：

| 名稱 | 內容 |
|---|---|
| `indexed-out-of-palette-transparent` | 索引超出調色盤時 Ebiten `imageToBytes` 會 panic；Rust 沿用 R4 寫成透明黑。正式素材的調色盤都是 256 色 |
| `png-16bit-premultiply` | 16 位元 PNG 先去掉低位元組再預乘，Go 在 16 位元預乘後才取高位元組，半透明時可能差 1。原版美術模式沒有 16 位元 PNG，未實測 |
| `sampling-out-of-range-texel` | 對齊後的頂點讓覆蓋像素的來源索引不會越界（89 組實測都沒有）；萬一越界，Ebiten 會取到圖集鄰格，Rust 當作沒有覆蓋 |

### Ebiten 實測補充（取樣與 Fill）

命令：`FD2_GOCACHE=<主工作區>/work/gocache tools/rust_r5_ebiten_sampling.sh <主工作區>/work/r5-stage1-20261115/sampling`。
只執行 R5 新增的 `remake/cmd/fd2-r5-ebiten-rounding`（加 `-sampling-out`，實驗在 `sampling.go`），環境同階段 0（`fd2-go-test-local`、
Go 1.22.12、Ebiten v2.6.6、Xvfb 下 Mesa llvmpipe）。兩次輸出逐位元組相同，`ebiten-sampling.json` SHA-256
`096f7972595345223ebc3e4335cbed53da5c96ca1429a3d99b4c20a3e17bdce8`。工具改成每個 Update 執行一步後，重跑階段 0 的 `-out`
仍是 `1dc87b3a…`。

- **取樣**：來源圖以座標編碼，讀回先確認可拆成兩軸對應表，再與候選規則逐值比。89 組（原生整幀與 storyView 的 2 倍、標題捲動
  的 2 倍加整數平移、倍率 1 的小數平移 32 組、圖塊鏡頭 4 組、舊對話框 `Scale(2, 2*sc)` 14 組、2.1 倍頭像 2 組、1×198 漸層
  `Scale(604, 182/198)` 2 組、標題 logo 縮放 30 組）全部可拆成兩軸，下列規則逐值相同：頂點先經 Ebiten
  `adjustDestinationPixel` 對齊到 0、5/16、11/16、1（`internal/graphics/vertex.go:113`），像素中心 `p+0.5` 在 `[x0, x1)` 內才
  覆蓋，來源索引 `floor((p+0.5-x0)*n/(x1-x0))`。float32 與 float64 內插都逐值相同，畫布用 float32。不經對齊的像素中心公式在平移小數
  約 0.3、0.5 時不符（`frac_translate_02`、`_07`、`tile_cam_37.5`，每軸 24 到 49 個）與舊對話框垂直縮放 k=1、3、4、6（6 到 8 個），
  logo 縮放與 2.1 倍頭像則碰巧相同；左緣四捨五入的公式連整數 2 倍都不符。
- **Fill**：直接 `Fill` 半透明或 R/G/B 大於 A 的非預乘色是**覆蓋**（BlendCopy），讀回等於 `color.RGBA` 的四個位元組
  （256 個值 × 13 個 alpha）。`SubImage(r)` 與父影像相交，座標是父影像座標，`Fill`、`DrawImage` 都只寫入相交矩形（含出界矩形
  與子影像的子影像）。`Clear` 全部為 0。
- **其他語意**：`Set` 寫入 `clr.RGBA()>>8`；`NewImageFromImage(*image.Paletted)` 是 `color.RGBAModel.Convert`；
  `NewImageFromImage(*image.NRGBA)` 是 `image/draw` 的預乘；`WritePixels` 後 `ReadPixels` 原樣（含 R/G/B 大於 A）；
  疊到半透明底時四個通道（含 alpha）都是 `min(255, s+mul255(d*(255-a)))`。

### PORTING.json 狀態與骨架

`tools/rust_r5_skeleton.sh`：Go 容器以 `tools/rust_r4_skeleton -r5` 讀階段 0 盤點的受版控複本
[`docs/data/rust-r5-executed-draw-functions-20261115.json`](../../../docs/data/rust-r5-executed-draw-functions-20261115.json)
（與 `work/r5-stage0-20261115/inventory/executed-draw-functions.json` 逐位元組相同，`60e0a421…`），以 R4 的型別閉包與命名產生簽名，
輸出 `r5-plan.json`；Python 容器以 `tools/rust_r5_skeleton_apply.py` 依 crate 現況套用；最後 `cargo fmt`。規則：

- 已是 `ported` 的不動；非 HD 的改 `r5`，crate 裡沒有對應函式的補 `todo!("r5:<檔>.go:<函式名>")` 骨架，附在該 Go 檔子模組末尾的
  「R5 階段 1 骨架」區段；HD 檔的 `r8` 改 `r6`，不產生骨架（Draw 裡的 HD 分支 `todo!("r6:…")`）。
- 例外：更正錯誤的 `ported`（逐筆記在 `PORTING.json` 的 `r5_stage1.corrections`）。

| Go | 原狀態 | 改為 | 原因 |
|---|---|---|---|
| `font.go:175` `Font.Draw` | ported | r5（補骨架） | crate 裡沒有這個函式：R4 階段 2 的狀態工具以名稱比對，把 `Game.Draw` 的狀態套到 `Font.Draw` |
| `native_end_turn_recovery.go:162` `drawNativeEndTurnRecovery` | ported | r5 | 本體只有 `todo!("R5: …")`，狀態工具把註解算成本體 |
| `native_physical_body.go:414` `drawNativePhysicalBody` | ported | r5 | 同上（另有 `let _ = …;`） |
| `native_physical_scene.go:372` `drawNativePhysicalPrelude` | ported | r5 | 同上 |
| `native_story_dialogue_locale.go:160` `drawIndexedLocalizedText` | ported | r5 | 同上 |

只有部分分支是 `todo!("R5…")` 的仍算 ported，列在 `r5_stage1.ported_with_r5_todo_branch`：`Font.faceFor`、`Font.Width`
（等外殼注入 `TextMeasure`）、`Game.Draw`（本節的分派骨架）、`drawModernBattlePanelInk`（HD）。

結果（`r5_stage1.result`）：盤點 196 個函式，非 HD 127 個中 ported 69、r5 58（新骨架 52）；HD 69 個中 ported 27、r6 42。
全 crate 狀態 ported 626、r5 58、r6 59、r8 1179。重跑第二次不改任何檔；從 `eeb024d7` 的 crate 重新套一次，`PORTING.json` 與
20 個子模組的骨架區段與這次逐位元組相同。

### `Game::draw` 分派骨架

`main.rs` 的 `Game::draw` = `begin_present_frame`（R4，Go 9356..9372）→ `draw_frame`（Go 的 if 鏈）→ `draw_deferred`（Go 第二個
`defer`：`nativeFullDACWhite`／`Black` 與黑 DAC 的 `Fill`、白閃 `drawn`、說明畫面）。分支是否執行到依階段 0 的 `Draw` 覆蓋率
（opening＋chapter 合計次數）：

| Go 分支 | 行 | 執行次數 | Rust |
|---|---|---|---|
| `startupBlocked`、`nativeDefeat`、`nativeEnding`、ch20／ch23／2189A／單位登場、24B4D、`m == nil` | 9395..9488 | 0 | `todo!("r8:…")`（需要 Fill 的先 Fill 黑） |
| `titlePhase` → `drawTitle` | 9406 | 1964 | `draw_title`（R5 階段 2 `r5t` 已移植） |
| `nativeCh28PostPresent` | 9461 | 1064 | `draw_native_ch28_post_present`（R5 階段 2 `r5b` 已移植）；失敗路徑 r8 |
| `indexedTransition`、補血、修飾、AI 修飾、指令 0～35、AI 物品、`nativeTownDeparture` | 9490..9714 | 0 | `todo!("r8:…")` |
| `nativePaletteRamp` | 9715 | 5934 | `draw_native_palette_ramp`（R5 階段 2 `r5p` 已移植）；DebugPrint r8 |
| `nativePalettePulse` | 9725 | 0 | r8 |
| `spawnIntroTransition` | 9735 | 48 | `draw_native_spawn_intro`（r5） |
| indexed 回合演出、事件 61 | 9745..9763 | 0 | r8 |
| `nativeEndTurnRecovery` | 9765 | 42 | `draw_native_end_turn_recovery`（R5 階段 2 `r5h` 已移植）；失敗時 `cancel_native_end_turn_recovery` 已移植，DebugPrint r8 |
| `nativeAIIdleRecovery` | 9776 | 3 | `draw_native_ai_idle_recovery`（R5 階段 2 `r5b` 已移植）；失敗收尾與 `present.rs` 相同 |
| `atk` → `drawBattleScene` | 9792 | 6488 | `draw_battle_scene`（R5 階段 2 `r5b` 已移植；6488 次都在原生前奏／本體返回，其後的近似畫面 r8） |
| 尾段 `draw_field` | 9804..10188 | 14812 | 見下 |

尾段：`modernHDMapFrameAdmission` 在 `modern_story_portraits` 為 `None` 時一律 false（忠實模式），否則 `todo!("r6:…")`；
正規化地圖層 9814..9950（storyView 10941 次、圖塊、移動範圍格 135 次、單位、游標 3828 次、`drawNativeMapHUD` 3200 次）的
世界層部分由 `r5p` 移植成 `draw_normalized_world_layer`（9812..9919），游標 `drawCursor` 與 `drawNativeMapHUD` 是 HUD 組（R5 階段 2 `r5h` 移植；這兩個與移動面板、回合橫幅、尾段的指令 UI 三段拆成 `draw_field_cursor_hud`、`draw_field_map_overlays`、`draw_field_command_ui`）；`drawNativeMapFrame` 6371 次；`drawNativeMovementPanel`、`drawPhaseBanner`、`drawNativeStoryDialogue`；
TTF 短訊 2650 次與勝負字樣 1 次由 `r5f` 移植（`battle_text_draws` 列出、`Font::draw` 畫）；選中單位中文名與舊對話框 0 次（r8）；`drawCampaignUI`、
`drawNativeClassUIJob`、`drawNativeSystemEndTurn`、`markActionOverlayDrawn`（10 次）或 `drawRing`、指令格、法術與物品選單、
`drawNativeSystemInfoUI`、`drawNativePlayerStatus`；舊 fade 疊層 106 次由 `r5p` 移植成 `draw_story_fade_overlay`；`captureShot` 是 r8（截圖模式）。

Draw 裡改流程狀態的地方（R4 A 組表）在 `draw` 路徑由各 `draw*` 函式自己做，與 Go 相同；`acknowledge_present` 照舊是無畫面重播
不擷取畫格時的版本。兩者不能在同一幀都呼叫（旗標會設兩次，Go 黃金是「pump 擷取點呼叫 Draw，`ackPresents` 另外只在三處呼叫
Draw」，見下節）。`finish_present_frame` 改成 `pub(crate)` 讓 `draw_deferred` 共用。

### R5 對照表（階段 2 的工作單）

依階段 0 分組；「局部黃金」是該函式在哪一種 Go 黃金畫格裡執行到：`opening`、`chapter` 是 `tools/rust_r5_golden_frames.sh` 的兩種
模式；`FD2_SHOT_STATE` 表示城鎮與設施在 `chapter` 模式只擷到 1 到 21 幀（多半不經 `pump`），要照 121「驗證」第 2 點另補。
畫布操作取自盤點的 `ebiten_api`（函式本體直接用到的）。表由 `PORTING.json` 狀態與盤點檔產生。`Game.Draw` 本體原有兩段 r5
`todo!`（正規化地圖層 9814..9950 約 137 行、fade 疊層 12 行），R5 階段 2 `r5p` 已移植（見「R5 階段 2：r5p」）。

| 分組 | 函式（r5／ported／HD r6） | 行數（r5） | 畫布操作 | 局部黃金 |
|---|---|---|---|---|
| 城鎮與設施 | 28（0／28／0；`presentNativeClassFrame` 兩個由 r5d、其餘 14 個由 R5 階段 2 `r5c` 移植） | 0 | DrawImage、平移、縮放、NewImageFromImage、NewImage、Fill | chapter（`r5c`：pump 13751 次加戰後迴圈、城鎮游標與酒店輸入的 gap 828 次，有畫的 80 張與 Go 相同） |
| Game.Draw 本體（分派、正規化地圖層、舊對話框與 fade） | 1（0／1／0；正規化地圖層與 fade 疊層由 `r5p` 移植） | 0 | DrawImage、平移、縮放、NewImageFromImage、NewImage、Fill、Set、DebugPrint | opening＋chapter（`r5p` 圖層級） |
| HUD 與選單 | 35（0／35／0；回合橫幅 6 個由 r5m、`shouldDrawTransientBattleMessage` 由 r5f、其餘 13 個由 R5 階段 2 `r5h` 移植） | 0 | DrawImage、平移、縮放、NewImageFromImage、NewImage、Fill、SubImage | chapter、opening＋chapter |
| 對話與文字 | 16（0／16／0；R5 階段 2 r5d 移植 3 個，TTF 的 2 個由 r5f 移植） | 0 | 平移、ColorScale、TTF | chapter（r5d：嘴型 13751 次、對白畫格 2254 張與 Go 相同；r5f：TTF 文字與外框，見「R5 階段 2：r5f」）、opening＋chapter |
| 戰鬥演出 | 7（0／7／0；R5 階段 2 `r5b` 移植 5 個） | 0 | DrawImage、平移、縮放、NewImageFromImage、Fill | chapter（`r5b`：本組分支 4311 張整張 Draw 與 Go、階段 0 相同，見「R5 階段 2：r5b」） |
| 地圖與單位 | 14（0／14／0；R5 階段 2 r5m） | 136 | DrawImage、平移、縮放、NewImageFromImage、ColorScale | opening＋chapter |
| 標題與開場 | 7（0／7／0；R5 階段 2 `r5t` 移植 4 個） | 0 | DrawImage、平移、縮放、NewImage、Fill、Clear、ColorScale | opening（標題段 1940／1940 次與 Go 相同）、opening＋chapter |
| 轉場與調色盤 | 4（0／4／0；R5 階段 2 `r5p`） | 0 | DrawImage、縮放、NewImageFromImage | chapter（`r5p`：調色盤斜坡 2967 次整張與 Go 相同） |
| 素材路徑與時鐘（非繪圖） | 14（0／14／0） | 0 | — | — |
| 共用與其他 | 1（0／1／0） | 0 | — | — |
| HD 檔（原版模式下有執行，多為守門） | 69（0／27／42） | 0 | DrawImage、平移、縮放、NewImageFromImage、NewImage、WritePixels、TTF、Dispose | — |

| 分組 | Go 位置 | 函式 | 行數 | 畫布操作 | 局部黃金 |
|---|---|---|---|---|---|
| 城鎮與設施 | `main.go:10638..11123` | `drawCampaignUI`（ported，r5c） | 486 | DrawImage、平移、NewImage、Fill | opening＋chapter |
| 城鎮與設施 | `native_church_ui.go:214..235` | `drawNativeChurchUIJob`（ported，r5c） | 22 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_class_ui.go:206..208` | `presentNativeClassFrame`（ported，r5d） | 3 | — | opening＋chapter |
| 城鎮與設施 | `native_class_ui.go:210..223` | `presentNativeClassFrameWithPalette`（ported，r5d） | 14 | DrawImage、縮放、NewImageFromImage | opening＋chapter |
| 城鎮與設施 | `native_class_ui_lifecycle.go:179..240` | `drawNativeClassUIJob`（ported，r5c） | 62 | — | chapter |
| 城鎮與設施 | `native_hotel_ui.go:82..102` | `composeNativeHotelStable`（ported，r5c） | 21 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_hotel_ui.go:106..157` | `composeNativeHotelFrame`（ported，r5c） | 52 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_hotel_ui.go:159..164` | `drawNativeHotel`（ported，r5c） | 6 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_preparation_ui.go:244..263` | `composeNativePreparationPromptFrame`（ported，r5c） | 20 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_preparation_ui.go:429..456` | `drawNativePreparation`（ported，r5c） | 28 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_preparation_ui.go:458..460` | `composeNativePreparationStableFrame`（ported，r5c） | 3 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_preparation_ui.go:462..464` | `composeNativePreparationStableFrameLayers`（ported，r5c） | 3 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_preparation_ui.go:466..477` | `composeNativePreparationStableFrameParts`（ported，r5c） | 12 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_shop_ui.go:1495..1541` | `drawNativeShopUIJob`（ported，r5c） | 47 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_shop_ui.go:1543..1611` | `drawNativeShop`（ported，r5c） | 69 | — | chapter＋FD2_SHOT_STATE |
| 城鎮與設施 | `native_town_ui.go:224..234` | `drawNativeTown`（ported，r5c） | 11 | — | chapter＋FD2_SHOT_STATE |
| HUD 與選單 | `action_overlay_runtime.go:823..873` | `drawNativeSystemEndTurn`（ported，r5h） | 51 | — | opening＋chapter |
| HUD 與選單 | `main.go:10194..10197` | `shouldDrawTransientBattleMessage`（ported，r5f：TTF 短訊的條件） | 4 | — | opening＋chapter |
| HUD 與選單 | `main.go:10221..10303` | `drawRing`（ported，r5h） | 83 | DrawImage、平移、縮放、NewImage、Fill | opening＋chapter |
| HUD 與選單 | `main.go:10537..10572` | `drawSpellMenu`（ported，r5h） | 36 | DrawImage、平移、NewImage、Fill | opening＋chapter |
| HUD 與選單 | `main.go:10577..10613` | `drawItemMenu`（ported，r5h） | 37 | DrawImage、平移、NewImage、Fill | opening＋chapter |
| HUD 與選單 | `main.go:10617..10635` | `drawNativeCommandGrid`（ported，r5h） | 19 | — | opening＋chapter |
| HUD 與選單 | `main.go:11571..11584` | `drawCursor`（ported，r5h） | 14 | DrawImage、平移、NewImage、Fill | opening＋chapter |
| HUD 與選單 | `main.go:12148..12150` | `phaseBannerElapsedMillis`（ported，r5m） | 3 | — | chapter |
| HUD 與選單 | `main.go:12154..12171` | `phaseBannerSlideOffset`（ported，r5m） | 18 | — | opening＋chapter |
| HUD 與選單 | `main.go:12203..12217` | `blitPhaseBannerGlyphs`（ported，r5m） | 15 | — | chapter |
| HUD 與選單 | `main.go:12225..12246` | `blitPhaseBannerGlyph`（ported，r5m） | 22 | — | chapter |
| HUD 與選單 | `main.go:12249..12252` | `phaseBannerGlyphsAvailable`（ported，r5m） | 4 | — | chapter |
| HUD 與選單 | `main.go:12268..12301` | `phaseBannerStep`（ported，r5m） | 34 | — | opening＋chapter |
| HUD 與選單 | `main.go:12317..12334` | `drawPhaseBanner`（ported，r5h） | 18 | — | opening＋chapter |
| HUD 與選單 | `main.go:12421..12444` | `drawNativeMapHUD`（ported，r5h） | 24 | DrawImage、縮放、NewImageFromImage | opening＋chapter |
| HUD 與選單 | `native_end_turn_recovery.go:162..179` | `drawNativeEndTurnRecovery`（ported，r5h） | 18 | DrawImage、縮放、NewImageFromImage | chapter |
| HUD 與選單 | `native_map_unit_window.go:14..17` | `nativeActionOverlayInMapFrame`（ported，r5h） | 4 | — | opening＋chapter |
| HUD 與選單 | `native_player_input.go:214..237` | `drawNativePlayerStatus`（ported，r5h） | 24 | — | opening＋chapter |
| HUD 與選單 | `native_player_movement.go:100..118` | `drawNativeMovementPanel`（ported，r5h） | 19 | DrawImage、平移、縮放 | opening＋chapter |
| HUD 與選單 | `native_system_info_ui.go:186..233` | `drawNativeSystemInfoUI`（ported，r5h） | 48 | DrawImage、平移、縮放、NewImageFromImage、SubImage | opening＋chapter |
| 對話與文字 | `font.go:175..191` | `Font.Draw`（ported，r5f） | 17 | 平移、ColorScale、TTF | chapter |
| 對話與文字 | `native_confirmation_mouth.go:71..81` | `composeNativeConfirmationMouth`（ported，r5d） | 11 | — | chapter |
| 對話與文字 | `native_story_dialogue.go:339..351` | `nativeStoryOpeningFrameIndex`（ported，r5d） | 13 | — | opening＋chapter |
| 對話與文字 | `native_story_dialogue.go:485..586` | `drawNativeStoryDialogue`（ported，r5d） | 102 | — | opening＋chapter |
| 對話與文字 | `native_story_dialogue_locale.go:160..221` | `drawIndexedLocalizedText`（ported，r5f） | 62 | — | chapter |
| 戰鬥演出 | `main.go:11231..11387` | `drawBattleScene`（ported，r5b；前奏之後 r8） | 157 | DrawImage、平移、縮放、Fill | chapter |
| 戰鬥演出 | `native_ai_idle_recovery.go:328..350` | `drawNativeAIIdleRecovery`（ported，r5b） | 23 | DrawImage、縮放、NewImageFromImage | chapter |
| 戰鬥演出 | `native_ch28_post_present.go:339..363` | `drawNativeCh28PostPresent`（ported，r5b） | 25 | DrawImage、縮放、NewImageFromImage | chapter |
| 戰鬥演出 | `native_physical_body.go:414..454` | `drawNativePhysicalBody`（ported，r5b） | 41 | DrawImage、縮放、NewImageFromImage | chapter |
| 戰鬥演出 | `native_physical_scene.go:372..422` | `drawNativePhysicalPrelude`（ported，r5b；出發與捲動 r8） | 51 | DrawImage、縮放 | chapter |
| 地圖與單位 | `main.go:8363..8368` | `tileAt`（ported，r5m） | 6 | — | opening＋chapter |
| 地圖與單位 | `main.go:9338..9353` | `nativeMapFrameAdmission`（ported，r5m） | 16 | — | opening＋chapter |
| 地圖與單位 | `main.go:11514..11521` | `mapSpriteGroup`（ported，r5m） | 8 | — | opening＋chapter |
| 地圖與單位 | `main.go:11528..11548` | `drawUnitSprite`（ported，r5m） | 21 | DrawImage、平移、ColorScale | opening＋chapter |
| 地圖與單位 | `main.go:12450..12464` | `drawNativeMapFrame`（ported，r5m） | 15 | DrawImage、縮放、NewImageFromImage | opening＋chapter |
| 地圖與單位 | `main.go:12469..12525` | `nativeMapFrameImage`（ported，r5m） | 57 | — | opening＋chapter |
| 地圖與單位 | `native_spawn_intro.go:360..372` | `drawNativeSpawnIntro`（ported，r5m） | 13 | DrawImage、縮放、NewImageFromImage | opening＋chapter |
| 標題與開場 | `title.go:45..47` | `titleMenuY` | 3 | — | opening＋chapter（`r5t` ported） |
| 標題與開場 | `title.go:456..467` | `titlePublisherBrightness` | 12 | — | opening（`r5t` ported） |
| 標題與開場 | `title.go:486..493` | `titleScrollUsesPulsePalette` | 8 | — | opening（`r5t` ported） |
| 標題與開場 | `title.go:716..890` | `drawTitle` | 175 | DrawImage、平移、縮放、NewImage、Fill、Clear、ColorScale | opening＋chapter（`r5t` ported；opening 標題段 1940 次相同） |
| 轉場與調色盤 | `native_palette_ramp.go:164..188` | `drawNativePaletteRamp`（ported，r5p） | 25 | DrawImage、縮放、NewImageFromImage | chapter（`r5p` ported） |

### R5 階段 1：畫格擷取介面

`src/game/parity_replay/rust_golden_frames_test.rs`（對應 Go `remake/cmd/fd2/rust_golden_frames_test.go` 的 chapter 模式）。
設 `FD2_GOLDEN_FRAMES_MODE=chapter` 與 `FD2_GOLDEN_FRAMES_OUT=<目錄>` 才建立 `FrameCapture`，掛在 `Driver::frame_capture`；兩者都沒
設時是 `None`，重播與 R4 完全相同。只設一個或模式不是 `chapter` 時 panic。

| Go | Rust |
|---|---|
| `pump` 每一幀開頭的 `ch01FrameObserver(g)`（`native_chapter_one_play_test.go:305`，在上一個 `Update` 之後、`done` 與 `ackPresents` 之前） | `Driver::pump` 每一幀開頭的 `FrameCapture::observe`，同一位置 |
| `goldenFrameRecorder.observe`：`pinClock` → 記 gap → `screen.Clear()` → `g.Draw(screen)` → `ReadPixels` → SHA-256 | 同順序：`pin_clock` → gap → `Picture::clear` → `Game::draw` → `read_pixels` → SHA-256 |
| 連續相同雜湊併成一列（`count`）；序列雜湊是每次擷取 SHA-256 串接後的 SHA-256 | 同（`rows`、`sequence_sha256`） |
| 重播結束寫 `frames.json` | `ParityReplay` 的 `end` checkpoint 之後 `FrameCapture::finish` 寫 `<目錄>/frames.json`，欄位與 Go 同名 |
| `ackPresents` 在城鎮出發、有原生場景的攻擊演出、END 回收三處另外呼叫 `g.Draw` 到暫存影像 | 階段 1、2 照舊呼叫 `acknowledge_present`（R4），不畫像素；R5 階段 3 起照 Go 呼叫 `Game::draw` 到丟棄的暫存畫布（見「R5 階段 3」） |

目前 r5 函式都是 `todo!`，打開擷取會停在第一個擷取點；本輪只驗證關閉時重播結果不變。下列是重現 Go 黃金畫格的規格：

| 項目 | Go 黃金（`rust_golden_frames_test.go`） | Rust | 狀態 |
|---|---|---|---|
| 60 Hz 虛擬時鐘 | 第一次擷取時把 `playerClock.wall` 設在遠未來（`sample` 只回傳 `game`），`wall` 為零時 `game` 從 `time.Unix(1<<30, 0)` 起；之後每次擷取前把 `game` 推進 `Δg.frame × 16666666 ns × normalizePlayerSpeed(speed)`。pump 以外的 `Update` 期間遊戲時間凍結，到下一個 pump 幀才補上；pump 的 `Update` 看到的是上一次擷取的時間（比 `Draw` 晚一幀推進） | `FrameCapture::pin_clock` 照寫：`player_clock.wall = GameInstant(i64::MAX/2)`，`game += d × 16666666 × speed`。`VirtualFrameClock` 照舊每幀推進 `virtual_now`，但 `sample` 的差值為負，只回傳凍結的 `game`，與 Go 相同。擷取打開時遊戲時間改由擷取點推進，與 R4 重播（每個 `update` 前推進 1/60 秒，誤差小於 speed 奈秒）不同；Go 黃金在這個模型下檢查點仍是 `1c846f57…` | 已實作 |
| 第一個 pump 之前 | Go 以真實牆鐘跑 `startFromNormalTitle`（`clock = "virtual-60hz-from-first-pump"`），只有差值影響畫面 | 以 R4 的 `VirtualFrameClock` 跑，`clock` 同名 | 同 |
| 全域亂數 | 測試開頭 `rand.Seed(4)`，之後 `math/rand` 全域來源依程式順序被取用：故事對白嘴型 `rand.Intn(30)`（`native_story_dialogue.go:430`、`442`、`453`）、確認框嘴型第一次用到時 `rand.New(rand.NewSource(rand.Int63()))`（`native_confirmation_mouth.go:38`）、結局預覽（R8） | 擷取打開時要改成：`Game` 另存一個 `GoMathRand::new(4)` 代表全域來源，在重播開始前建立；`story_mouth_intn30` 改取它的 `intn(30)`；`native_confirmation_mouth_rng` 惰性建立時改用 `GoMathRand::new(global.int63())`；擷取關閉時維持 R4 的兩個固定種子（KNOWN_DIFFERENCES `cosmetic-mouth-rng-fixed-seed`） | 已實作（R5 階段 2 r5d：`Game::go_global_rand`、`pin_global_rand`，見「R5 階段 2：r5d」） |
| gaps | pump 以外迴圈的 `Update` 不擷取，記 `{after_capture, uncaptured_updates, from_update_frame, to_update_frame, node}`；第一章 7 段 9282 個（`driveStory` 8430、武器店直接迴圈 817、`closeRing`／`settleActionOverlay` 5 段各 7） | 同一格式記在 `gaps`；Rust 的迴圈結構照 Go 移植（R4），段數與長度應相同，階段 3 先比 `gaps` 再比畫格 | 已實作 |
| 調色盤與像素格式 | `ReadPixels` 的預乘 RGBA8 | `Picture` 預乘（本節「CPU 畫布」） | 已實作 |

### R5 階段 1 驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；320 passed、4 ignored（R4 312 項加畫布 8 項） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage1-20261115/r5a-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，三者與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `Cargo.lock` | 沒有改動；沒有新增套件 |
| 實驗重跑 | `tools/rust_r5_ebiten_sampling.sh` 兩次輸出相同；`tools/rust_r5_canvas_vectors.sh`、`tools/rust_r5_skeleton.sh` 重跑結果相同 |

## R5 階段 2：r5t（標題與開場，2026-11-15）

代號 `r5t`，基準 `eb24e88b`。工作單是本檔「R5 對照表」的「標題與開場」4 個 r5 函式；同組已 ported 的 3 個沒有動。

### r5t：移植結果

| Go | Rust | 說明 |
|---|---|---|
| `title.go:41`、`42` 常數 `titleMenuTopY`、`titleMenuGapY` | `TITLE_MENU_TOP_Y`、`TITLE_MENU_GAP_Y` | 新增（R4 骨架沒有） |
| `title.go:45` `titleMenuY` | `title_menu_y` | 逐行 |
| `title.go:456` `titlePublisherBrightness` | `title_publisher_brightness` | 逐行；`float32(tick+1)/8` 寫成 `(tick + 1) as f32 / 8.0` |
| `title.go:480` `nativeTitlePalettePulseRows` | `NATIVE_TITLE_PALETTE_PULSE_ROWS` | 新增 |
| `title.go:486` `titleScrollUsesPulsePalette` | `title_scroll_uses_pulse_palette` | 逐行 |
| `title.go:716` `drawTitle` | `Game::draw_title` | 見下 |

`draw_title` 照 Go 的 `switch g.titlePhase` 與 `switch step.kind` 逐分支寫，畫布操作一對一：`op.GeoM.Scale(2, 2)`、
`Translate(0, -scrollY*2)`、publisher 的 `ColorScale.Scale(s, s, s, 1)`、scroll 淡入的 `ColorScale`、logo 縮放的
`Translate(-160,-100)`→`Scale(sc,sc)`→`Translate(320,200)`、白閃的 `NewImage`＋`Fill(color.RGBA{a,a,a,a})`＋`DrawImage(w, nil)`、
紅幕 `Fill`、選單項的 `((320-Dx)/2*2, titleMenuY(i)*2)`。canvas 沒有補任何語意。

| 分支 | 開場與第一章 | Rust |
|---|---|---|
| `modernOpeningEnabled()`（HD 開場） | 忠實模式為 false | `modern_story_portraits` 為 `None` 時 false，否則 `todo!("r6:…")`（同 `draw_field` 的 `modernHDMapFrameAdmission` 守門） |
| `drawModernHDTitleMenuItem`（HD 選單項） | `modernHDText` 為 nil，回 false | `modern_hd_text` 為 `None` 時照畫原版選單項，否則 `todo!("r6:…")` |
| `redfade`／`titlefade` 預建幀缺漏時的 `titlePaletteBlend`（`ColorM`） | 沒有走到（階段 0 盤點 0 次） | `todo!("r8:title.go:titlePaletteBlend…")`：canvas 不實作 `ColorM` |
| `loadslots`（`drawNativeLoadSlots` 與其後的 TTF 後備） | 沒有走到 | `todo!("r8:native_load_slots_ui.go:drawNativeLoadSlots…")`：`drawNativeLoadSlots` 是 r8，後備要 `Font.Draw`（對話與文字組） |
| `scroll`、`logozoom` 兩個 `titlePhase` | 沒有走到（`FD2_TITLE=1` 從 `cutscene` 開始） | 照 Go 移植，opening 黃金沒有涵蓋 |

Go 在 `titleAssets` 或該幕影像為 nil 時解參考會 panic；Rust 與 R4 的 `title_update` 相同，把缺少的素材當作不畫
（`loadGame` 在素材不全時失敗即關閉，正式路徑不會走到）。`PORTING.json` 以 `tools/rust_r5_mark_ported.py` 把 4 個函式改成
`ported`，未執行分支的 `todo!` 逐筆記在 `r5_stage2_r5t.functions[].todo_branches`；全 crate 狀態 ported 630、r5 54、r6 59、r8 1179。

### r5t：測試

Go 對這 4 個函式的測試都在 `title_menu_state_test.go`，逐條移植到 `title/title_test.rs`：

| Go | Rust |
|---|---|
| `TestTitleScrollPalettePulseMatchesNativeRowWindows`（:110） | `test_title_scroll_palette_pulse_matches_native_row_windows` |
| `TestTitlePublisherScheduleAndBrightness`（:129） | `test_title_publisher_schedule_and_brightness` |
| `TestTitleMenuRowsMatchStableDOSBoxOracle`（:349） | `test_title_menu_rows_match_stable_dosbox_oracle` |

`drawTitle` 在 Go 只有 HD 開場的 GPU 測試（`modern_hd_opening_test.go` `TestModernHDOpeningRuntimeGPU`，畫 HD 層後檢查原版層全為 0），
屬 R6；忠實模式的畫格改由下節的 opening 黃金逐張比對。

### r5t：opening 模式擷取

`parity_replay/rust_golden_frames_opening_test.rs`（`test_rust_golden_frames_opening`，`#[ignore]`）對應 Go
`rust_golden_frames_test.go` 的 `goldenFramesOpening`：同一組 `t.Setenv`（`FD2_TITLE=1`、`FD2_SEED=4`、`FD2_MUTE=1`、
`FD2_CAMPAIGN=canonical`、`FD2_SHOT_AI=1`、建構槽複本、`XDG_DATA_HOME`，以子行程傳入），`loadGame` 後擷取一次，之後四段迴圈與 Go
相同（開場到選單、START 後等標題結束、`settleTown`、`driveStory` 到 `battle_ch01`），每段迴圈都是 `ackPresents`→`parityUpdateGame`
→擷取。時鐘沿用 chapter 模式的 `pin_clock`（第一次擷取時牆鐘為零，`clock` 是 `virtual-60hz-fixed-origin`，與 Go 黃金相同）。

`Game::draw` 停在未移植的 `todo!` 時，`FrameCapture::try_observe` 以 `catch_unwind` 接住，把擷取序號、`update_frame`、節點與訊息寫進
`frames.json` 的 `stopped`，驅動端結束並照常寫檔；停下的那一次不算進序列。命令：

```
FD2_WORK=<主工作區>/work FD2_ASSET_PACK=… FD2_REMAKE_ASSETS=… FD2_RUST_BUILD=… FD2_RUST_TARGET=… \
  tools/rust_r5_opening_frames.sh <輸出目錄>
```

腳本在 Docker 內跑擷取，再以 `tools/rust_r5_frames_compare.py --path title` 與 Go 黃金
`work/r5-stage0-20261115/r1/opening/frames.json`（`7a9c8226…`）逐次比 RGBA SHA-256：rows 依 `capture`／`count` 展開成每次擷取，
比 Rust 擷取到的範圍，並要求 Go `draw_path` 為 `title` 的每一次都在範圍內且相同。`FD2_GOLDEN_FRAMES_DUMP=<序號,…>` 可另把指定擷取的
RGBA 原樣寫出，供逐像素找差異（本輪沒有用到）。

### r5t：局部黃金結果

輸出在主工作區 `work/r5-stage2-r5t-20261115/opening-r1`、`opening-r2`（不進版控）。

| 項目 | 結果 |
|---|---|
| Rust 擷取 | 1940 次（變化 1256 列、相異 1208 張），停在第 1940 次（`update_frame` 1940，`story_ch00_handler`，`titlePhase` 已清空）：`todo!("r5:main.go:9814..9950 正規化地圖層（Draw 本體）")`，即序章第一幀走到 `story-viewport`，屬 Draw 本體的正規化地圖層，不在本組 |
| Go 黃金的 `title` 擷取 | 1940 次，序號 0..1939 連續（`cutscene` 0..1915、`menu` 1916..1939；第 1916 次之後按 START，其後 23 次是選中項閃爍） |
| 逐次比對 | 1940／1940 相同，沒有不同的擷取；前 1940 次的序列雜湊兩邊都是 `8768d920a135e001a53a2bed8f1b230d402fd07b2dd49d72fa76b875d7e3fa06` |
| 重跑 | 三次的 `frames.json` 逐位元組相同（`7fb4b7b2…`）；竄改反向檢查見「r5t：驗證」 |

標題段涵蓋 publisher 的 `ColorScale` 亮度（119 幀）、AFM 幀、捲動與 #102 短暫調色盤、兩張靜態幕、紅幕與標題的預建調色盤幀、紅色
`Fill`、主選單與選中項閃爍。沒有遮蔽任何像素。`scroll`／`logozoom` 兩個 `titlePhase`、`ColorM` 後備與讀檔槽畫面不在 Go 黃金範圍內。

### r5t：共用檔改動

| 檔 | 改動 |
|---|---|
| `parity_replay/rust_golden_frames_test.rs` | `FrameCapture` 加 `mode`、`stopped`、`dump` 欄位；`FrameCapture::new(mode, out)`（`from_env` 改呼叫它）；`observe` 改成共用的 `observe_with`，另加 `try_observe`（`catch_unwind`）與 `captures()`；`finish` 收 `extra`（Go `finish(mode, extra)`），`frames.json` 多 `stopped`，`mode` 改寫實際模式。chapter 模式的行為不變 |
| `parity_replay/chapter_parity_replay_test.rs` | `capture.finish()` 改成 `capture.finish(serde_json::Map::new())` |
| `parity_replay.rs` | 掛新子模組 `rust_golden_frames_opening_test`、模組文件加一行 |
| `main.rs` 的 `Game::draw`、`canvas.rs` | 沒有改 |

### r5t：KNOWN_DIFFERENCES

沒有新增。缺素材時「不畫」而不是 panic 的差異與 R4 `title_update` 相同，正式路徑不會走到。

### r5t：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；323 passed、5 ignored（加本組 3 項測試；ignored 多 1 個 opening 擷取） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage2-r5t-20261115/parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5_opening_frames.sh` | 上節；三次（`opening-r1`..`r3`）的 `frames.json` 逐位元組相同 |
| 竄改反向檢查 | 暫時拿掉 publisher 的 `ColorScale.Scale(s, s, s, 1)` 重跑（`opening-tamper`），比對失敗：1926／1940 相同，第一個不同在第 0 次（`cutscene` 的 publisher 淡入）；改回後重跑相同 |
## R5 階段 2：r5m 組（地圖與單位，2026-11-15）

代號 `r5m`，基準 `eb24e88b`（R5 階段 1 之後）。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。

### 移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py`（重跑不改檔）把 13 個函式從 `r5` 改成 `ported`，清單記在 `r5_stage2_r5m`：

| Go | Rust | 說明 |
|---|---|---|
| `main.go:8363` `tileAt` | `Game::tile_at` | nil 圖塊是 `None` |
| `main.go:9338` `nativeMapFrameAdmission` | `Game::native_map_frame_admission` | |
| `main.go:11514` `mapSpriteGroup` | `Game::map_sprite_group` | `u` 是 `st.units` 的索引（唯一呼叫端只傳 `g.st.Units`） |
| `main.go:11528` `drawUnitSprite` | `Game::draw_unit_sprite` | 已行動單位 `ColorScale.Scale(0.55, 0.55, 0.6, 1)`；缺 sprite 的 `drawUnit` 色塊是 `todo!("r8:…")`（開場與第一章 0 次，局部黃金的 `world_fallback_units` 也是 0） |
| `main.go:12450` `drawNativeMapFrame` | `Game::draw_native_map_frame` | `Picture::from_indexed` 後 `GeoM.Scale(2, 2)` |
| `main.go:12469` `nativeMapFrameImage` | `Game::native_map_frame_image` | `bannerFrame == nil` 在 Rust 是空 `Vec` |
| `native_spawn_intro.go:360` `drawNativeSpawnIntro` | `Game::draw_native_spawn_intro` | |
| `main.go:12148` `phaseBannerElapsedMillis`、`:12154` `phaseBannerSlideOffset`、`:12203` `blitPhaseBannerGlyphs`、`:12225` `blitPhaseBannerGlyph`、`:12249` `phaseBannerGlyphsAvailable`、`:12268` `phaseBannerStep` | 同名 snake_case | 分組表列在「HUD 與選單」，但 `nativeMapFrameImage` 每次都呼叫前五個，沒有它們本組的函式畫不出來；另一組（r5t）不碰這幾個。`drawPhaseBanner` 本身（TTF 後備）沒有動 |

補的常數：`PHASE_BANNER_ENEMY_TEXT`（`main.go:12142`）、`PHASE_BANNER_GLYPH_*` 六個（`main.go:12206`..`12213`）。

畫布：只用到 `canvas.rs` 既有的 `draw_image`（平移、`Scale(2, 2)`、`ColorScale.Scale`）、`from_indexed`、`fill`、`clear`，沒有補新語意。

### 簽名變更

| 函式 | 骨架 | 改為 | 原因 |
|---|---|---|---|
| `draw_unit_sprite` | `&mut self`、`u: UnitIdx` | `&self`、`u: &battle::Unit` | Go 的呼叫端傳 `g.st.Units` 的單位、`&g.storyActors[i]`（`main.go:9894`、`9905`）與 `g.sel`（`drawRing`，`main.go:10257`），storyActors 不在 `st.units`；函式本身不改 `Game` |

### 共用檔的改動

`Game::draw`／`draw_field` 與 `canvas.rs` 沒有改。`parity_replay` 只加局部黃金的掛點：

| 檔 | 改動 |
|---|---|
| `parity_replay.rs` | `mod rust_golden_map_layers_test` 與 `pub(crate) use`；模組文件加一行 |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `map_layer_capture: Option<MapLayerCapture>`；`pump` 在 `frame_capture` 之後呼叫它的 `observe` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `MapLayerCapture::from_env()`；`end` checkpoint 之後 `finish` |
| `main.rs` | 本組 13 個函式的本體、7 個常數、測試模組 `main/main_r5m_test.rs` 的登記 |

`FD2_GOLDEN_MAP_LAYERS_OUT` 沒設時 `MapLayerCapture` 是 `None`，重播與 R4 相同。

### 局部黃金

`chapter` 畫格混有 HUD、TTF 短訊與指令環，整張畫格不能單獨驗本組。做法是新增只輸出資料的 Go 測試，在同一個擷取點只呼叫本組
的函式，Rust 端照同樣的順序呼叫，逐擷取點比對雜湊。

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_map_layers_test.go` | `TestRustGoldenMapLayers`，未設 `FD2_GOLDEN_MAP_LAYERS_OUT` 時 `t.Skip`；借用 `rust_golden_frames_test.go` 的 `goldenFrameProbe` 與 `pinClock`，既有 Go 檔沒有改 |
| `src/game/parity_replay/rust_golden_map_layers_test.rs` | Rust 端 `MapLayerCapture` |
| `tools/rust_r5_map_layers.sh` | Docker 驅動：Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`）各跑一次第一章受控重播，再比對 |
| `tools/rust_r5_map_layers_compare.py` | 逐擷取點比對，印出各圖層的張數、相同數與第一個不同 |

擷取規則（兩邊相同）：

- 掛點、時鐘與亂數照階段 0 `chapter` 模式：`ch01FrameObserver`／`Driver::pump` 每一幀開頭、60 Hz 虛擬時鐘（`pinClock`）、Go
  `rand.Seed(4)`（Rust 的全域亂數還沒接上，`GLOBAL_RAND_MODEL`；它只影響嘴型，不進本組圖層）。每一幀不呼叫整個 `Draw`，先照 `Draw` 開頭清 `nativeMapPresented`、`movementPanelDraw`、
  `nativeInterfaceHUDVisible`，再以 `goldenMapLayersBranch`（`Draw` 的 early-return 順序，只讀欄位）決定分支。
- `spawn` 分支：640×400 畫布 `Fill` 黑，`drawNativeSpawnIntro`，記成功與否與 RGBA 雜湊。
- `tail` 分支：
  - world：照 `Draw` 本體 `main.go:9817..9909` 的圖塊迴圈（`tileAt`）、單位迴圈（`mapSpriteGroup`＋`drawUnitSprite`）與
    storyActors 迴圈，畫到 `Fill` 黑的目標（storyBG 或戰場事件時是 320×200，否則 640×400）；另記單位數、已行動數、缺 sprite 數。
    移動範圍格、`storyZoom` 放大、游標與 HUD 是 Draw 本體與別組的，不畫。
  - map：`nativeMapFrameAdmission` 的結果；通過時 640×400 `Fill` 黑後 `drawNativeMapFrame`，記成功與否、RGBA 雜湊、
    `nativeInterfaceHUDVisible`，再呼叫一次 `nativeMapFrameImage` 記索引畫格與調色盤（每色 `color.RGBA()>>8`）的雜湊。
- 每一幀的結果組成一行比對鍵（`rows[].key`，連續相同併成一列）；`sequence_sha256` 是所有鍵加換行串接後的 SHA-256。

結果（命令 `tools/rust_r5_map_layers.sh <主工作區>/work/r5-stage2-r5m-20261115/r1`、`r2`，輸出不進版控）：

| 項目 | Go | Rust |
|---|---|---|
| `checkpoints.jsonl` | `1c846f57…`（R4 黃金） | `1c846f57…` |
| 擷取數 | 13751（與階段 0 `chapter` 相同） | 13751 |
| 分支 | early 7323、spawn 24、tail 6404 | 同 |
| 序列雜湊 | `bb359b4d5a0d0c69500b12adde78e4217ad3d45c3105fc7394c49b93c6eb1238` | 同 |

逐圖層：spawn 24 張、world 6404 張、admission 6404 次、map 6370 張、索引畫格 6370 張，全部相同；沒有遮蔽像素。這些畫格涵蓋
已行動單位變暗 9071 次（與階段 0 覆蓋率的 `main.go:11545` 次數相同）、回合橫幅馬賽克 1472 張與字樣 1999 張；Go 的相異畫格數是
spawn 24、world 1796、map 2257、索引 2170。r1（Go 端用舊版掛載配置）與 r2（最終腳本）兩次的 `rows` 逐筆相同。

參考：拿 Go 鍵裡畫成的畫格對照階段 0 `chapter` 黃金（整張 `Draw`）同一擷取點，spawn 24 張全部逐位元組相同，map 6370 張中
1407 張相同（其餘的整張畫格上另有移動面板、指令環、TTF 短訊等別組圖層）。這只是旁證，不取代上面的比對。

### 測試

`src/game/main/main_r5m_test.rs` 15 項：

| Go 測試 | 備註 |
|---|---|
| `phase_banner_test.go:13` 的逐幀部分、`:86` | 長度部分 D 組已移植（`main_d_test.rs`）；D 組「R5 測試清單」的這兩項與下一列 5 項到此移植 |
| `phase_banner_glyph_test.go:14`、`:93`、`:126`、`:161`、`:186` | `:14` 讀分離素材包 `ui/fdother_005_lmi1_opaque`，缺檔依 `FD2_REQUIRE_ORIGINAL` 失敗 |
| `native_action_overlay_test.go:119`、`modern_story_portrait_test.go:350`、`native_player_movement_test.go:57` | Go 的 `sel: &battle.Unit{}` 寫成 `Some(0)` |
| `native_map_frame_input_test.go:179` | Go 的 `gameNow` 讀 `time.Now()`，Rust 讀虛擬時鐘，夾具設 `virtual_now: VIRTUAL_CLOCK_ORIGIN`；另加畫面是索引畫格 2 倍放大的檢查 |
| Rust 新增 4 項 | `drawNativeSpawnIntro` 的 2 倍貼上與失敗條件、`tileAt` 邊界、`drawUnitSprite` 的分鏡選擇／位移／`ColorScale`（期望值照 `canvas.rs` 的 `u2f`／`f2u`）、`nativeMapFrameImage` 的橫幅快照 |

`native_map_frame_input_test.go:246` `TestNativeItemTargetEntryOwnsIndexedMapFrameAndFailsClosed` 只有一行查守門，主體是
`beginNativeTargetItem`（crate 裡還沒有），留給物品目標的移植。

### KNOWN_DIFFERENCES

沒有新增。

### 驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；335 passed、4 ignored（階段 1 的 320 項加本組 15 項） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同（`work/r5-stage2-r5m-20261115/r5m-parity`） |
| `Cargo.lock` | 沒有改動；沒有新增套件 |

## R5 階段 2：r5d（全域亂數、對話與文字，2026-11-15）

代號 `r5d`，基準 `4bcefc55`（含 r5t、r5m）。工作單是「R5 對照表」的「對話與文字」5 個 r5 函式，加上「畫格擷取介面」的全域亂數。

### r5d：全域亂數

| 項目 | 內容 |
|---|---|
| 欄位 | `Game::go_global_rand: Option<battle::GoMathRand>`（Rust 新增，代表 Go `math/rand` 的套件層全域來源）。沿用 `fd2-rules` 的 `GoMathRand`（`rust-port-no-go-stdlib` 的具名例外 `rng.rs`），沒有另寫一份 |
| 設定 | `parity_replay::pin_global_rand`：`GoMathRand::new(4)`（Go 黃金 `rand.Seed(goldenFrameGlobalRandSeed)`；Go 1.22 的 `Seed` 對 `lockedSource` 重新播種，序列與 `NewSource(4)` 相同）。Go 在建立 `Game` 之前播種，`loadGame` 不取用全域來源，所以 Rust 在 `load_game` 之後、第一個 `update` 之前設定等價；設定前檢查兩個嘴型來源都還沒建立 |
| 何時打開 | 章重播的 `frame_capture`、`map_layer_capture`、`dialogue_layer_capture` 任一個打開時；opening 模式一律打開。全部關閉時 `go_global_rand` 是 `None`，嘴型照 R4 的兩個固定種子（KNOWN_DIFFERENCES `cosmetic-mouth-rng-fixed-seed` 只剩擷取關閉時適用），第一章重播結果不變 |
| 故事對白嘴型 | `story_mouth_intn30`：有全域來源時取它的 `intn(30)`（Go `rand.Intn(30)`，`native_story_dialogue.go:430`、`442`、`453`） |
| 確認框嘴型 | `sample_native_confirmation_mouth_random`：私有來源還沒建立時，有全域來源就以它的 `int63()` 當種子（Go `rand.New(rand.NewSource(rand.Int63()))`，`native_confirmation_mouth.go:38`），之後只抽私有來源 |
| 其他取用者 | `grep` `remake/` 非測試 Go 檔的全域 `rand.*(`：只有上面三處與結局預覽（`ending_preview.go:641`、`646`，R8） |

`frames.json`、`map-layers.json`、`dialogue-layers.json` 的 `global_rand` 寫成實際模型。

### r5d：移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py` 把 5 個函式從 `r5` 改成 `ported`（記在 `r5_stage2_r5d`）；全 crate 狀態 ported 648、r5 36、r6 59、r8 1179。

| Go | Rust | 說明 |
|---|---|---|
| `native_confirmation_mouth.go:71` `composeNativeConfirmationMouth` | `Game::compose_native_confirmation_mouth` | 不成立時 Go 回同一個切片，Rust 回複本 |
| `native_story_dialogue.go:339` `nativeStoryOpeningFrameIndex` | `native_story_opening_frame_index` | 逐行 |
| `native_story_dialogue.go:485` `drawNativeStoryDialogue` | `Game::draw_native_story_dialogue` | 收框、開框、穩定頁、說話嘴型、等鍵張嘴與等鍵箭頭照 Go 逐分支；`nativeClassUI` 為 nil 時 Go 解參考 panic，Rust 同樣 panic；`nativeDialogueLayout` 為 nil 時以空的 `NativeDialogueLayout` 代入，`validate` 回與 Go nil 相同的錯誤。`modernHDStoryTextFrame`、`nativeDialogueModernPortrait` 在忠實模式不成立，HD 時 `todo!("r6:…")` |
| `native_class_ui.go:206` `presentNativeClassFrame`、`:210` `presentNativeClassFrameWithPalette` | 同名 snake_case | 分組表列在「城鎮與設施」，是 `drawNativeStoryDialogue` 的呈現出口；本批沒有別組移植它們。`clearModernHDText`、`appendModernHDFacilityMoney` 在 `modernHDText` 為 nil 時不做事，HD 時 `todo!("r6:…")` |
| `modern_hd_timed_dialogue.go:65` `presentNativeStoryDialogueFrame` | `Game::present_native_story_dialogue_frame`（放在 `native_story_dialogue.rs`） | R5 移植忠實模式路徑。R6 已補 RGBA 頭像、普通遮罩及計時遮罩。HD 框線面板仍在 R6。 |

畫布只用 `canvas.rs` 既有的 `from_indexed`、`draw_image`（`Scale(2, 2)`），沒有補語意。

簽名變更：`present_native_class_frame`、`present_native_class_frame_with_palette` 的 `frame` 由 `&mut [u8]` 改成 `&[u8]`（Go 只讀）。

### r5d：`Font.Draw` 與 `drawIndexedLocalizedText` 留在 r5

兩個都要把 TTF 字形點陣化：`Font.Draw` 是 `text.DrawWithOptions`，`drawIndexedLocalizedText` 是 `font.Drawer` 畫 alpha 遮罩再以 A≥32 二值化。121 定案要用 `Cargo.lock` 已鎖定的套件，查到的情況：

| 項目 | 現況 |
|---|---|
| `Cargo.lock` 已鎖定的點陣化套件 | `ab_glyph` 0.2.32（`ab_glyph_rasterizer` 0.1.10、`owned_ttf_parser` 0.25.1；由 `sctk-adwaita` 帶進）、`swash` 0.2.10 與 `skrifa` 0.44.0（由 `bevy_text`、`parley` 帶進）；原始碼都在 `work/rust-build/cargo` 的套件快取 |
| 直接依賴 | `fd2-game`、`fd2-app` 都沒有。加 `ab_glyph = "=0.2.32"` 不新增套件版本，但 `Cargo.lock` 裡 `fd2-game` 的 `dependencies` 會多一行；`tools/rust_game_test.sh` 以 `--locked` 執行，不改 `Cargo.lock` 就建不起來。本輪規定 `Cargo.lock` 不變，所以沒有做 |
| 字型檔 | Go 黃金的 `fd2-go-test-local` 裝了 `fonts-noto-cjk`，`load_font` 讀到 `/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`；`fd2-rust:1.99.1-r3` 只有 DejaVu，主工作區 `remake/assets/fonts` 也沒有 `cjk.ttc`。Rust 章重播的 `load_font` 回 `None`，`draw_field` 的 `font.is_some()` 文字層整段不走（Go 會畫 `g.msg`），也不會碰到 `Font::draw` 的 `todo!` |
| 影響 | 階段 0 `chapter` 帶 `+ttf-msg` 的 5763 張在整張比對時會不同；繁中對白走原版點陣字模，不受影響 |
| 需要決定 | (1) 是否同意 `fd2-game` 加 `ab_glyph`（或 `swash`）的依賴邊並更新 `Cargo.lock`；(2) Rust 測試映像是否加 `fonts-noto-cjk`，或唯讀掛入同一份 `NotoSansCJK-Regular.ttc`（雜湊寫進收據）。兩項都定了，`Font.Draw`、`drawIndexedLocalizedText` 與 `TextMeasure`（`face_for`、`width` 的 `todo!("R5…")`）可以一起接 |

`drawIndexedLocalizedText` 在第一章 Go 執行 2 次，覆蓋率顯示都走 `displayFont.indexedHD` 的 HD 擷取分支（商店 HD 文字，R6），忠實模式繁中不經過。

使用者 2026-11-15 定案兩項（`swash`／`skrifa`、唯讀掛入同一份字型），兩個函式與 `TextMeasure` 由 `r5f` 接上，見「R5 階段 2：r5f」。

### r5d：測試

| Go 測試 | Rust |
|---|---|
| `native_story_dialogue_progress_test.go:176` `TestNativeStoryOpeningFrameIndexPreservesFiveStageOrder` | `test_native_story_opening_frame_index_preserves_five_stage_order` |
| Rust 新增 3 項（`native_story_dialogue_test.rs`） | 穩定頁依進度選幀並 2 倍貼上、清本幀旗標、等鍵張嘴；開框與收框選幀、其他階段不畫；說話嘴型合成與沒有版面時的失敗訊息 |
| Rust 新增 4 項（`native_confirmation_mouth/native_confirmation_mouth_test.rs`） | 確認框嘴型的原樣回傳分支、以第 3 幀合成與失敗條件；全域亂數依 Go 取用順序共用；擷取關閉時維持 R4 固定種子 |

沒有移植：`native_confirmation_mouth_test.go` 3 項經 `newPreparationRecordTestGame`、`composeNativePreparationPromptFrame`（城鎮與設施，r5）與 `beginNativeSystemEndTurn`（crate 裡還沒有）驅動，留給主題組；`native_story_dialogue_locale_test.go:97`、`:123` 與 `native_shop_locale_test.go` 要真 TTF；`modern_hd_text_test.go:10` 是 HD（R6）。

### r5d：局部黃金

第一章 `chapter` 畫格的對白多半疊在正規化地圖層上（`r5p`），所以照 r5m 的做法做圖層級比對：

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_dialogue_layers_test.go` | `TestRustGoldenDialogueLayers`，未設 `FD2_GOLDEN_DIALOGUE_LAYERS_OUT` 時 `t.Skip`；借用 `goldenFrameProbe`、`pinClock`、`goldenMapLayersBranch`、`mapLayerSHA`，既有 Go 檔沒有改 |
| `src/game/parity_replay/rust_golden_dialogue_layers_test.rs` | Rust 端 `DialogueLayerCapture`，掛在 `Driver::pump` 同一位置 |
| `tools/rust_r5_dialogue_layers.sh` | Docker 驅動（同 `tools/rust_r5_map_layers.sh`）：Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`）各跑一次第一章受控重播，再比對 |
| `tools/rust_r5_dialogue_layers_compare.py` | 逐擷取點比對，印出嘴型、對白畫格的張數與相同數、各階段張數與第一個不同 |

擷取規則（兩邊相同）：

- 掛點與時鐘照階段 0 `chapter` 模式；Go `rand.Seed(4)`，Rust `pin_global_rand`。每一幀先照 `Draw` 開頭清三個本幀旗標，以 `goldenMapLayersBranch` 決定分支。
- 每次擷取都記嘴型狀態：故事對白 `mouthState` 的 `Open`、`Countdown`，確認框嘴型的擁有者是否存在、`Open`、`Countdown`。兩者都取自全域亂數，逐幀相同才代表取用順序相同。
- 尾段時 640×400 `Fill` 黑後呼叫 `drawNativeStoryDialogue`；回 true 時另記階段（收框、開框、穩定頁）、`closingT`、`dlgT`、頁、進度、說話幀與是否合成說話嘴型、是否換等鍵張嘴、是否疊等鍵箭頭與箭頭計數、本次新增的 `loadErr`、畫布 RGBA SHA-256。
- 每一幀的結果組成一行比對鍵（`rows[].key`），`sequence_sha256` 是所有鍵加換行串接後的 SHA-256。

結果（`tools/rust_r5_dialogue_layers.sh <主工作區>/work/r5-stage2-r5d-20261115/r1`、`r2`，輸出不進版控）：

| 項目 | Go | Rust |
|---|---|---|
| `checkpoints.jsonl` | `1c846f57…`（R4 黃金） | `1c846f57…` |
| 擷取數 | 13751（early 7323、spawn 24、tail 6404） | 同 |
| 序列雜湊 | `967a046ce56677913083e427014740611823e2a6e2c1ec2f9d834158f1858363` | 同 |
| 嘴型狀態 | 13751 次 | 13751 次相同 |
| 對白畫格 | 2254 張（Go 相異 1630 張） | 2254 張相同（狀態與 RGBA） |

對白畫格分類：收框 548、開框 364、穩定頁 1342；穩定頁中說話嘴型合成 789、等鍵張嘴 4、等鍵箭頭 7；`loadErr` 0。沒有遮蔽像素。

- 竄改反向檢查（`work/r5-stage2-r5d-20261115/tamper`，只重跑 Rust 端、沿用 r1 的 Go 端）：全域種子暫改 5、說話嘴型改取前一幀頭像，比對失敗：嘴型狀態 13636／13751、對白畫格 1457／2254，第一個不同在第 469 次（說話嘴型的 RGBA）。改回後 r2 重跑相同。
- 旁證：對照階段 0 `chapter` 整張黃金同一擷取點，對白 2254 張中 1037 張逐位元組相同（`presentNativeClassFrame` 蓋滿全畫面、之後沒有 TTF 短訊等別組圖層的那些）。這只是旁證，不取代上面的比對。
- 涵蓋限制：等鍵張嘴只有 4 張、等鍵箭頭 7 張；序章（`driveStory`）的對白在 `chapter` 模式是 gaps，不擷取，要等 opening 模式整張比對（`r5p` 的正規化地圖層接上後）涵蓋。

### r5d：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` | `Game` 加欄位 `go_global_rand`；`Game::draw`、`draw_field` 沒有改 |
| `parity_replay.rs` | 掛 `rust_golden_dialogue_layers_test` 子模組與 `pub(crate) use`；模組文件加一行 |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `dialogue_layer_capture`；`pump` 在 `map_layer_capture` 之後呼叫它的 `observe` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `DialogueLayerCapture::from_env()`；任一擷取打開時 `pin_global_rand`；`end` checkpoint 之後 `finish` |
| `parity_replay/rust_golden_frames_test.rs` | `GOLDEN_GLOBAL_RAND_SEED`、`pin_global_rand`，`GLOBAL_RAND_MODEL` 改寫成實際模型 |
| `parity_replay/rust_golden_frames_opening_test.rs` | `Driver` 加新欄位；`load_game` 後 `pin_global_rand` |
| `canvas.rs` | 沒有改 |

### r5d：KNOWN_DIFFERENCES

沒有新增。`cosmetic-mouth-rng-fixed-seed` 的適用範圍縮成擷取關閉時（正式執行與 R4 重播）。

### r5d：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；346 passed、5 ignored（基準 338 項加本組 8 項） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage2-r5d-20261115/r5d-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5_dialogue_layers.sh` | 上節；r1、r2 兩次序列雜湊相同，兩邊的 `checkpoints.jsonl` 都是 `1c846f57…` |
## R5 階段 2：r5p（轉場與調色盤＋Draw 本體兩段，2026-11-15）

代號 `r5p`，基準 `4bcefc55`（含 r5t、r5m）。工作單是本檔「R5 對照表」的「轉場與調色盤」1 個 r5 函式，與 `Game::draw` 本體的
兩段 r5 `todo!`（正規化地圖層、舊 fade 疊層）。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。

### r5p：移植結果

| Go | Rust | 說明 |
|---|---|---|
| `native_palette_ramp.go:164` `drawNativePaletteRamp` | `Game::draw_native_palette_ramp` | 逐行；`j.drawn = true` 照 Go 在這裡設（`draw` 路徑），無畫面重播仍由呈現回報設定。HD 物理演出返回的 `publishModernHDBattle` 是 `todo!("r6:…")`，守門照 Go 的 `&&` 短路（`hdBattleSources` 為 nil 時不呼叫 `modernHDBattleWanted`） |
| `main.go:9812..9919`（Draw 本體） | `Game::draw_normalized_world_layer` | storyView 離屏（第一次需要時建立、每幀 `Fill` 黑）、圖塊、移動範圍格、施法／攻擊射程格、單位（`draw_unit_sprite`）、storyActors、`GeoM.Scale(storyZoom)` 貼回。`FD2_UNIT_LABELS` 的 `DebugPrintAt` 是 `todo!("r8:…")` |
| `main.go:9920..9950`（Draw 本體） | `Game::draw_field` 內 | 游標 `draw_cursor` 與左下 `draw_native_map_hud` 照 Go 條件呼叫，兩者屬 HUD 組（仍是 r5）；`drawUnitHUD` 後備與 F3 除錯字是 `todo!("r8:…")` |
| `main.go:10173..10183`（Draw 本體） | `Game::draw_story_fade_overlay` | `uint8(alpha*0xff)` 寫成 `(alpha * 255.0) as i64 as u8`：amd64 的 Go 先截成 int64 再取低 8 位元，Rust 的 `as u8` 會飽和，範圍外結果不同（`t`、`total` 正常時都在 0..255） |

- Draw 本體兩段拆成 `draw_normalized_world_layer`、`draw_story_fade_overlay` 兩個 `Game` 方法，`draw_field` 呼叫它們；理由只有一個：
  讓局部黃金呼叫同一份程式，不在測試裡另抄一份 Rust。Go 沒有對應的函式邊界，`PORTING.json` 另記在 `r5_stage2_r5p_draw_body`。
- `g.storyView` 在 Rust 是 `Option<Arc<Picture>>`：畫到它的期間暫時取出成區域變數，`&self` 的 `tile_at`／`draw_unit_sprite` 才能同時借用。
- Go 走訪 `g.reach`（map）的順序不固定；每格位置不同、互不重疊，順序不影響像素，Rust 照 `BTreeMap` 順序。
- 畫布：只用 `canvas.rs` 既有的 `new_image`、`fill`、`draw_image`（平移、`Scale(2, 2)`）、`from_indexed`，沒有補語意。
- `PORTING.json`：`tools/rust_r5_mark_ported.py … r5p native_palette_ramp.go:164`，記在 `r5_stage2_r5p`；Draw 本體三段另記在
  `r5_stage2_r5p_draw_body`（不是 Go 函式，標記工具不收）。全 crate 狀態 ported 644、r5 40、r6 59、r8 1179。

### r5p：測試

| Go 測試 | Rust |
|---|---|
| `native_palette_ramp_test.go:14` `TestNativePaletteRampExecutesExactOutAndInEndpoints` | `test_native_palette_ramp_executes_exact_out_and_in_endpoints`（B 組時等 C 組 fixture，現已在 crate 裡） |
| `native_palette_ramp_test.go:53` `TestNativePaletteRampDrawAcknowledgesIndexedFrame` | `test_native_palette_ramp_draw_acknowledges_indexed_frame`（Go 比 16 位元 `RGBA()`，Rust 調色盤是 8 位元；另加整張畫面是索引 7 的顏色） |
| Rust 新增 | `draw_native_palette_ramp_scales_and_fails_closed`（逐像素 2 倍貼上、`drawn`、兩個失敗條件） |
| Rust 新增（`main/main_r5p_test.rs`） | storyView 建立與重用、鏡頭位移、2 倍貼回；直繪時移動範圍格與攻擊射程格的 source-over（期望值照 `mul255` 公式）、`ring` 時不畫射程；fade 疊層的 alpha 截斷與混色 |

Go 對 Draw 本體這兩段沒有只看非 HD 像素的測試：`modern_hd_dialogue_chrome_layer_test.go` 的 fade 案例是 HD（R6），其餘呼叫整個
`g.Draw` 的測試（`native_turn_staging_test.go`、`native_continue_handoff_test.go` 等）是第 23、29 章等 R8 流程。

### r5p：opening 模式整張比對

`tools/rust_r5_opening_frames.sh`（r5t 的工具）重跑：1940 次擷取，停在第 1940 次（`update_frame` 1940，`story_ch00_handler`）：`todo!("r5:native_story_dialogue.go:drawNativeStoryDialogue")`，屬對話與文字組（`r5d`）。r5t 時停在同一次擷取的正規化地圖層 `todo!`，現在走過本組的世界層後才停。前 1940 次與 Go 黃金逐次相同（序列雜湊 `8768d920…`），序章故事段一張也比不到，所以序章改由下節的圖層級比對涵蓋（`work/r5-stage2-r5p-20261115/opening-frames`）。

### r5p：局部黃金

整張畫格在序章與第一章幾乎都疊了對白、HUD、短訊等別組圖層，所以照 r5m 的做法做圖層級比對：

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_r5p_layers_test.go` | `TestRustGoldenR5pLayers`，未設 `FD2_GOLDEN_R5P_LAYERS_OUT` 時 `t.Skip`；`FD2_GOLDEN_R5P_LAYERS_MODE` 選 `opening`（照 `goldenFramesOpening` 的步驟）或 `chapter`（`ch01FrameObserver`）。借用 `goldenFrameProbe`、`pinClock`、`goldenMapLayersBranch`，既有 Go 檔沒有改 |
| `src/game/parity_replay/rust_golden_r5p_layers_test.rs` | Rust 端 `R5pLayerCapture`：chapter 模式掛在 `Driver::pump`，opening 模式是 `test_rust_golden_r5p_layers_opening`（`#[ignore]`） |
| `tools/rust_r5p_layers.sh` | Docker 驅動：先核對 Go 測試裡的逐字複本，再兩種模式各跑 Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`），最後比對 |
| `tools/rust_r5p_layers_compare.py` | 逐擷取點比對鍵；`--stage0` 另與階段 0 整張黃金對照；`--verbatim` 核對逐字複本 |

擷取規則（兩邊相同）：

- 掛點、步驟、60 Hz 虛擬時鐘與 Go `rand.Seed(4)` 同階段 0 黃金（Rust 的全域亂數仍未接上，只影響嘴型，不進本組圖層）。每次擷取先照
  `Draw` 開頭清 `nativeMapPresented`、`movementPanelDraw`、`nativeInterfaceHUDVisible`，再依 `Draw` 的 early-return 順序分支：
- `ramp`：`nativePaletteRamp` 之前的分支都沒有成立時，呼叫**整個** `Draw`（這個分支只有 `Fill` 黑、`drawNativePaletteRamp`、`defer` 的
  DAC 白／黑 `Fill`，沒有別組圖層），記整張 640×400 雜湊與 `step`、`drawn`、DAC 白／黑旗標。
- `tail`：640×400 `Fill` 黑後畫正規化世界層，記雜湊與 `sel`、`reach` 格數、施法／攻擊射程條件；再照 `Draw` 把原生整幀（r5m）畫到另一張
  畫布，鍵只記成功與否；`g.fade` 非 nil 時在世界層那張畫布疊 fade 黑色疊層，記雜湊與 alpha。
- Go 端的正規化世界層與 fade 疊層是 `main.go:9816..9919`、`10174..10183` 的逐字複本（標記包住）；`rust_r5p_layers.sh` 每次先以
  `--verbatim` 核對兩段與 `main.go` 逐字相同（104 行、10 行）。Rust 端呼叫正式的 `draw_normalized_world_layer`／
  `draw_story_fade_overlay`。

原生整幀那一步的理由：第一版（`layers-r1`）沒有呼叫它，Go 與 Rust 每個擷取點仍相同，但 ramp 與階段 0 整張黃金只有 1961／2967 張相同。
23 段斜坡（每段淡出 64 步、淡入 65 步）中 15 段的淡入第 3 步起不同，淡出全部相同。原因是 `drawNativeMapFrame` 先
`composeNativeMapFrame`，依當下時間重建 `nativeMapVGA`；淡入的底圖取自它。階段 0 每幀都跑整個 `Draw`，沒呼叫時底圖停在較早的合成。
加上這一步之後（`layers-r2`）ramp 2967 張全部與階段 0 相同，證實是這個 Draw 內的狀態改動，不是斜坡本身的差異。

結果（`tools/rust_r5p_layers.sh <主工作區>/work/r5-stage2-r5p-20261115/layers-r2`，輸出不進版控）：

| 項目 | opening | chapter |
|---|---|---|
| 擷取數（Go／Rust；與階段 0 相同） | 10372／10372 | 13751／13751 |
| 分支 | early 1940、spawn 24、tail 8408 | early 4356、ramp 2967、spawn 24、tail 6404 |
| world（正規化世界層） | 8408 張相同（其中 storyView 8407 張） | 6404 張相同（storyView 2534 張；選中單位 135 張） |
| fade 疊層 | 72 張相同 | 34 張相同 |
| ramp（整張 Draw） | — | 2967 張相同，且 2967 張都與階段 0 chapter 整張黃金同一擷取點相同 |
| 原生整幀 `map_ok` | 1 次相同 | 6370 次相同 |
| 序列雜湊（兩邊相同） | `40f0309d295e993f9c9a8c9fbafe4c95220c6883538e0f0ba486fa5f7a155ef0` | `75f4529073de5107b4ceae7b7a7d71db8e1a8f3102fc1980d54b4024e86cbc9a` |
| `checkpoints.jsonl`（chapter） | — | Go、Rust 都是 R4 黃金 `1c846f57…` |

- Go 的相異畫格數：opening world 1271、fade 71；chapter world 1796、fade 30、ramp 2756。沒有遮蔽像素。
- 參考（不影響結論）：opening 的 fade 72 張全部、world 8408 張中 3129 張剛好等於階段 0 整張畫格（其餘疊了對白）；chapter 的 world 1 張、
  fade 3 張。
- 涵蓋限制：第一章選中單位的 135 張裡 `reach` 都是空的，施法與攻擊射程條件 0 次；移動範圍格與射程格的像素只由單元測試驗。storyView 以外的
  直繪世界層在 chapter 有 3870 張。
- 重跑：`layers-r3` 與 `layers-r2` 兩種模式、兩邊的 `rows` 逐筆相同，序列雜湊相同。
- 竄改反向檢查：暫時把 storyView 貼回改成多平移 1 像素、fade 的 `alpha*255` 改成 `alpha*254`，只重跑 Rust opening（`tamper`）：world 8408 張只剩 1 張（唯一一張非 storyView）相同、fade 72 張全部不同，第一個不同在第 1940 次；改回後 `layers-r3` 相同。

### r5p：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` 的 `Game::draw_field` | 只改兩段 r5 `todo!`：正規化地圖層改成呼叫 `draw_normalized_world_layer` 再畫游標與 HUD；fade 改成呼叫 `draw_story_fade_overlay`。分派骨架其他分支沒有動 |
| `main.rs` | 新增 `draw_normalized_world_layer`、`draw_story_fade_overlay` 兩個方法與測試模組 `main/main_r5p_test.rs` 的登記 |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `r5p_layer_capture: Option<R5pLayerCapture>`；`pump` 在 `map_layer_capture` 之後呼叫它的 `observe` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `R5pLayerCapture::from_env()`；`end` checkpoint 之後 `finish` |
| `parity_replay/rust_golden_frames_opening_test.rs` | `Driver` 字面值補 `r5p_layer_capture: None` |
| `parity_replay.rs` | 掛新子模組、模組文件加一行 |
| `canvas.rs` | 沒有改 |

### r5p：KNOWN_DIFFERENCES

沒有新增。`uint8(alpha*0xff)` 照 amd64 Go 的轉換寫，範圍內兩者相同。

### r5p：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；344 passed、6 ignored（基準 338／5，加本組 6 項；ignored 多 1 個 opening 局部黃金） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage2-r5p-20261115/r5p-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5p_layers.sh` | 上節；`layers-r2`、`layers-r3` 相同；chapter 兩邊的 `checkpoints.jsonl` 都是 `1c846f57…` |
| `tools/rust_r5_opening_frames.sh` | 1940／1940 相同，停在 `drawNativeStoryDialogue` |
| Go 新檔 | `gofmt -l` 無輸出、`go vet ./cmd/fd2` 通過；未設環境變數時 `t.Skip` |
| `Cargo.lock` | 沒有改動；沒有新增套件 |

## R5 階段 2：r5c（城鎮與設施，2026-11-15）

代號 `r5c`，基準 `34620dd3`（含 r5t、r5m、r5d、r5p）。工作單是「R5 對照表」的「城鎮與設施」14 個 r5 函式（同組
`presentNativeClassFrame` 兩個已由 r5d 移植）。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。

### r5c：移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py … r5c …` 把 14 個函式從 `r5` 改成 `ported`（記在 `r5_stage2_r5c`，未執行分支的
`todo!` 逐筆在 `todo_branches`）；全 crate 狀態 ported 663、r5 21、r6 59、r8 1179。畫布只用 `canvas.rs` 既有的 `from_indexed`、
`draw_image`（`Scale(2, 2)`），都經 r5d 的 `present_native_class_frame`；`canvas.rs` 沒有改。

| Go | Rust | 說明 |
|---|---|---|
| `main.go:10638` `drawCampaignUI` | `Game::draw_campaign_ui` | 分支表見下 |
| `native_church_ui.go:214` `drawNativeChurchUIJob` | `Game::draw_native_church_ui_job` | 逐行；HD 服務選單描述存在時 `todo!("r6:…")` |
| `native_class_ui_lifecycle.go:179` `drawNativeClassUIJob` | `Game::draw_native_class_ui_job` | 開關框幀與還原畫面逐行；timeline（設施成功演出）`todo!("r8:…")` |
| `native_hotel_ui.go:82` `composeNativeHotelStable`、`:106` `composeNativeHotelFrame`、`:159` `drawNativeHotel` | 同名 snake_case | `menu`、`slots`／`loadslots`、`saved`／`loaded`／`load_blocked` 三段都移植：第一章正式路徑只畫到 `menu`，`slots`、`saved` 由酒店保存走到，局部黃金在每次輸入後擷取 |
| `native_preparation_ui.go:244` `composeNativePreparationPromptFrame`、`:429` `drawNativePreparation`、`:458`／`:462`／`:466` `composeNativePreparationStableFrame*` | 同名 snake_case | 出擊前提示逐行；四槽列表、出擊確認、整備名冊的合成（`composeNativePreparationRecordSlotsFrame`、`ConfirmationFrame`、`FrameParts`）在 crate 裡還沒有，`todo!("r8:…")` |
| `native_shop_ui.go:1495` `drawNativeShopUIJob`、`:1543` `drawNativeShop` | 同名 snake_case | 開關框幀逐行；timeline 與各模式的穩態合成（`composeNativeShop*`）`todo!("r8:…")` |
| `native_town_ui.go:224` `drawNativeTown` | `Game::draw_native_town` | 逐行 |
| `modern_hd_facility_text.go:74` `drawModernHDFacilityFrame`（HD 檔） | `Game::draw_modern_hd_facility_frame`（放在 `modern_hd_facility_text.rs`） | 酒店的呈現出口，只移植忠實模式路徑，`PORTING.json` 狀態維持 `r6`（同 r5d 的 `presentNativeStoryDialogueFrame`）。HD 文字擷取、HD 場景與 HD 文字層 `todo!("r6:…")` |

`drawCampaignUI` 的分支（階段 0 覆蓋率，`cover-*.out` 的行號比現行 `main.go` 少 1；次數是 opening／chapter）：

| Go 分支（現行 `main.go`） | 次數 | Rust |
|---|---|---|
| 守門 `g.camp == nil \|\| g.font == nil`（10640） | 進入 8408／6404，return 0／0 | 照寫 |
| `n == nil` 的 GAME OVER（10652） | 0／0 | `todo!("r8:…")` |
| `choice`／`town`（10656） | 0／7，都是 town 且 `drawNativeTown` 成立 | `draw_native_town`；不成立時的 TTF 後備選單 `todo!("r8:…")` |
| `shop`（10681） | 0／2，`drawNativeShop` 成立 | 同上，後備（購買、出售、收件人等 TTF 版面）r8 |
| `hotel`（10765） | 0／2，`drawNativeHotel` 成立 | 同上，後備 r8 |
| `preparation`（10795） | 0／21，`drawNativePreparation` 成立 | 同上，後備 r8 |
| `church`（10890） | 0／1，`drawNativeChurchUIJob` 成立 | 其後的 `drawNativeClassUIJob` 照寫（0 次）；教會其餘原生子畫面與 TTF 後備（10897..11098）r8 |
| `ending`（11099） | 0／0 | r8 |
| 其他型別（cutscene、story、battle 等） | 8408／6371 | 沒有分支，與 Go 相同 |

HD 路徑：Go 的 `drawModernHD*` 在忠實模式都回 false，`appendModernHD*` 不做事。依賴 HD 描述的（服務選單、確認框、清單、狀態轉場、
到期訊息）在描述存在時 `todo!("r6:…")`：Rust 在忠實模式不建立這些描述（`facility-hd-precompute-faithful-skip`）；依賴 HD 主題或
`modernHDText` 的（城鎮、商店、整備背景與名冊、酒店穩態場景）以新增的 `Game::facility_hd_draw_active`（`modernStoryPortraits`、
`modernHDText` 任一存在，或介面是 HD）或 `modern_story_portraits` 守門。忠實模式下這些 HD 函式留下的副作用只有清 HD 狀態：
`drawModernHDFacilityList` 的 `facilityListRosterHD = nil`、`drawModernHDFacilityRosterUnderlay` 的 `facilityRosterHD = nil`、
`appendModernHDPreparationDialogue` 的 `modernHDOverlay = nil`，Rust 照做。Go 以負的 frame 索引切片或 `ui.assets` 為 nil 時 panic，
Rust 同樣 panic；`strings`／`font` 為 nil 時與 `compose_native_church_scene` 相同回 false。

### r5c：測試

`src/game/main/main_r5c_test.rs` 5 項：

| Go 測試 | Rust |
|---|---|
| `native_confirmation_mouth_test.go:15` `TestNativePreparationConfirmationMouthWaitShowsBothFrames` | `test_native_preparation_confirmation_mouth_wait_shows_both_frames`（夾具 `newPreparationRecordTestGame` 照 Go；`t.Setenv` 以子行程傳入） |
| Rust 新增 4 項 | 開關框幀與還原畫面的選幀、2 倍貼上、`drawn` 與失敗條件（班級、教會、商店工作）；`drawCampaignUI` 的守門與教會分派；酒店三種畫格與直接呼叫 campaign 合成器逐位元組相同（讀分離素材包，缺檔依 `FD2_REQUIRE_ORIGINAL` 失敗） |

沒有移植：同檔另兩項經 `beginNativeSystemEndTurn`（crate 裡還沒有）；`native_shop_ui_test.go`、`native_shop_recipient_path_test.go`、
`native_church_class_path_test.go`、`native_church_revive_path_test.go`、`native_preparation_ui_test.go:124` 經商店購買清單、教會轉職清單、
復活與整備名冊的合成（r8）；`hotel_trace_test.go:209` 是以環境變數啟用、輸出畫面的同源探針。

### r5c：局部黃金

城鎮、商店、整備在 `chapter` 模式多半不經 `pump`：戰後到城鎮的 817 個 Update 在 `ensurePostbattleNode`、`driveStory`、`settleTown`
的直接迴圈裡，酒店保存的每次輸入不經 Update，凍結的 Go 測試在這些地方沒有掛點。做法：

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_r5c_layers_test.go` | `TestRustGoldenR5cLayers`，未設 `FD2_GOLDEN_R5C_LAYERS_OUT` 時 `t.Skip`。pump 擷取點同階段 0（`ch01FrameObserver`）；檔末是 `TestChapterParityReplay`、`ensureTown`、`ensurePostbattleNode`、`driveStory`、`settleTown`、`townProbe`、`townSave` 的逐字複本，只換互相呼叫的名稱並插入標 `// r5c-insert` 的 gap 擷取行；第一章第一次走 `ensureTown` 的是 `town_after_battle` mark，手寫的 `mark` 先走複本的 `ensureTown` 再呼叫原本的 `r.mark`（之後的 `r.ensureTown()` 直接返回）。既有 Go 檔沒有改 |
| `src/game/parity_replay/rust_golden_r5c_layers_test.rs` | Rust 端 `R5cLayerCapture`：pump 掛在 `Driver::pump`；gap 是 `Driver::observe_r5c_gap`，插在章重播同一處（`ensure_postbattle_node` 期間打開 `gap_scope`，涵蓋其中的 `drive_story`、`settle_town`） |
| `tools/rust_r5c_layers.sh` | Docker 驅動：先以 `--verbatim` 核對逐字複本，再跑 Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`），最後比對 |
| `tools/rust_r5c_layers_compare.py` | `--verbatim` 核對複本（拿掉插入行、換回名稱後與原檔逐行相同）；`--emit-copies` 從原檔重產複本區段；比對模式逐擷取點比鍵，`--stage0` 另與階段 0 整張黃金對照 |

擷取規則（兩邊相同）：

- pump 擷取推進 60 Hz 虛擬時鐘（`pinClock`），gap 擷取不推進（階段 0 在這些迴圈裡時鐘凍結）；Go `rand.Seed(4)`、Rust `pin_global_rand`。
- 每次擷取先照 `Draw` 開頭清三個本幀旗標，以 `goldenMapLayersBranch` 決定分支；尾段時在 `Fill` 黑的 640×400 畫布上依 `Draw` 的順序呼叫
  `drawCampaignUI`，`transientUI` 時再呼叫 `drawNativeClassUIJob`，讀回取雜湊。鍵另記節點型別、各設施模式、游標、三個脈動相位與
  三個 UI 工作（畫之前）；畫布全為不透明黑時只記狀態。
- gap 擷取點：戰後迴圈與戰後 `driveStory`、`settleTown` 每個 Update 之後，`townProbe`／`townSave` 移動城鎮游標之後，`townSave` 每次
  酒店輸入之後。
- Go 黃金容器有 Noto CJK，`g.font` 不是 nil；Rust 測試映像沒有字型，擷取期間暫時代入空的 `Font`（`sf` 為 `None`）只為通過
  `drawCampaignUI` 的守門，畫完換回（`rust_font_stub`，只有 Rust 端有）。本組走到的分支不呼叫 `Font::draw`。

結果（`tools/rust_r5c_layers.sh <主工作區>/work/r5-stage2-r5c-20261115/r2`；r1 是兩邊分開跑的同一份程式，輸出不進版控）：

| 項目 | Go | Rust |
|---|---|---|
| `checkpoints.jsonl` | `1c846f57…`（R4 黃金） | `1c846f57…` |
| 擷取數 | 14579（pump 13751，與階段 0 相同；gap 828：戰後 `driveStory` 782、`settleTown` 36、城鎮游標 5、酒店輸入 5；戰後迴圈本身 0 次，進迴圈時勝負確認已可按） | 同 |
| 分支 | early 7323、spawn 24、tail 7232 | 同 |
| 序列雜湊 | `4c5a3720b3488b482f4fb6f338b7df311ee0ea197a23f2290ab2683dd605440d` | 同 |
| 逐擷取點 | — | 14579／14579 相同 |

本組有畫的 80 張全部相同（相異 25 張）：城鎮 50（pump 7、settle 36、游標 5、戰後故事最後一幀 1、離開酒店 1）、整備 21（開框 20、出擊前提示穩態 1）、
酒店 6（`menu` 4、`slots` 1、`saved` 1）、商店開框 2、教會開框 1。沒有遮蔽像素。

- 逐字複本核對：7 個函式拿掉插入行、換回名稱後與原檔逐行相同（`verbatim.txt`）；`--emit-copies` 重產的區段與檔內逐位元組相同。
- 重跑：r1（兩邊分開跑）與 r2 兩邊的 `rows` 逐筆相同。
- 旁證：pump 擷取裡有畫的 33 張全部與階段 0 `chapter` 整張黃金同一擷取點逐位元組相同（設施畫面蓋滿全畫面）。gap 的 47 張階段 0 沒有對應畫格。
- 竄改反向檢查（`work/r5-stage2-r5c-20261115/tamper`，只重跑 Rust、沿用 r1 的 Go）：城鎮畫格第 0 個索引改 1 位元、酒店 `saved` 改用招呼語
  文字，比對失敗：14528／14579，城鎮 50 張與 `saved` 1 張不同，第一個不同在第 14499 次（戰後故事最後一幀的城鎮）。改回後 r2 相同。
- 涵蓋限制：商店與教會只畫到開框第 0 幀（`townProbe` 的 pump 第一幀就達成停止條件），整備只有出擊前提示；商店穩態、購買與出售清單、教會子畫面、
  整備名冊與四槽列表在第一章沒有畫到，留 r8。

### r5c：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` | `draw_campaign_ui` 本體、測試模組 `main/main_r5c_test.rs` 的登記；`Game::draw`／`draw_field` 沒有改 |
| `native_class_ui_lifecycle.rs` | 新增 `Game::facility_hd_draw_active`（本組的 HD 守門） |
| `modern_hd_facility_text.rs` | 新增 `draw_modern_hd_facility_frame`（HD 檔的忠實模式路徑） |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `r5c_layer_capture`；`pump` 在 `r5p_layer_capture` 之後呼叫它的 `observe` |
| `parity_replay/native_title_to_town_test.rs` | `Driver::drive_story` 每個 `update` 之後呼叫 `observe_r5c_gap("story", true)`（只在 `gap_scope` 期間） |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `R5cLayerCapture::from_env()`；任一擷取打開時 `pin_global_rand` 的條件加上它；`ensure_postbattle_node` 開關 `gap_scope` 並在迴圈裡擷取；`settle_town`、`town_probe`、`town_save` 插 gap 擷取點；`end` 之後 `finish`。擷取關閉時這些呼叫不做事 |
| `parity_replay/rust_golden_frames_opening_test.rs`、`rust_golden_r5p_layers_test.rs` | `Driver` 字面值補 `r5c_layer_capture: None` |
| `parity_replay.rs` | 掛新子模組、模組文件加一行 |
| `canvas.rs` | 沒有改 |

### r5c：KNOWN_DIFFERENCES

沒有新增。整張畫格比對時要注意：Rust 測試映像沒有字型時 `draw_campaign_ui` 照 Go 在 `g.font == nil` 時整段不畫，Go 黃金有字型，
階段 0 `chapter` 的 33 張設施畫格會不同；r5f 接上字型後才一致。

### r5c：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；357 passed、6 ignored（基準 352／6，加本組 5 項） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage2-r5c-20261115/r5c-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5c_layers.sh` | 上節；r1、r2 相同，兩邊的 `checkpoints.jsonl` 都是 `1c846f57…` |
| `tools/rust_r5_opening_frames.sh`（`work/r5-stage2-r5c-20261115/opening-frames`） | 1940／1940 相同（序列雜湊 `8768d920…`）；第 1940 次（`story_ch00_handler`）走過本組的 `draw_campaign_ui`（Rust 沒有字型時在守門返回，Go 有字型但序章節點沒有分支，兩者都不畫）與 `transientUI` 的判斷，停在 HUD 組的 `todo!("r5:action_overlay_runtime.go:drawNativeSystemEndTurn")` |
| Go 新檔 | `gofmt -l` 無輸出、`go vet ./cmd/fd2` 通過；未設環境變數時 `t.Skip` |
| `Cargo.lock` | 沒有改動；沒有新增套件 |

## R5 階段 2：r5f（TTF 文字，2026-11-15）

代號 `r5f`，基準 `34620dd3`（含 r5t、r5m、r5d、r5p）。工作單是「R5 對照表」對話與文字組留在 r5 的 `Font.Draw`、`drawIndexedLocalizedText`，
`TextMeasure`（`face_for`／`width` 的 `todo!("R5…")`），以及 `Draw` 尾段的 TTF 戰場短訊與勝負字樣（含 HUD 組的 `shouldDrawTransientBattleMessage`）。
使用者 2026-11-15 定案：點陣化用 `Cargo.lock` 已鎖定的 `swash` 0.2.10／`skrifa` 0.44.0；字型唯讀掛入主機同一份 `NotoSansCJK-Regular.ttc`。

### r5f：依賴與字型

| 項目 | 內容 |
|---|---|
| `Cargo.toml` | `skrifa = "=0.44.0"`（`default-features = false`、`std`）、`swash = "=0.2.10"`（`default-features = false`、`std`、`render`） |
| `Cargo.lock` | 只有 `fd2-game` 的 `dependencies` 多 `"skrifa"`、`"swash"` 兩行；沒有改版本、沒有新增套件（read-fonts 0.41.0、font-types 0.12.7、zeno 0.3.3、yazi 0.2.2 原本就在） |
| 字型 | `/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`（Go `fontPaths` 第三項），SHA-256 `b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a`，與 `fd2-go-test-local` 映像內同一檔相同（`rust_r5f_ttf_layers.sh` 每次在 Go 容器內重算） |
| 驅動腳本 | 新增 `tools/rust_ttf_font.sh`（`source`）：執行前核對主機字型的 SHA-256，缺檔或不符即失敗；Rust 容器唯讀掛到同一路徑並設 `FD2_REQUIRE_ORIGINAL=1`。`tools/rust_game_test.sh`、`rust_parity_ch01.sh`、`rust_r5_opening_frames.sh`、`rust_r5_map_layers.sh`、`rust_r5_dialogue_layers.sh`、`rust_r5p_layers.sh` 都改成載入它；`rust_golden_save.sh` 不建 `Game`，沒有改 |
| 測試端 | `test_support::cjk_font_available`：字型在且雜湊相符才回 true，缺檔照 `FD2_REQUIRE_ORIGINAL` 略過或失敗，存在卻不符一律失敗。章重播、opening 模式與 r5p opening 驅動端在 `load_game` 之後呼叫 `require_golden_font`，要求 `load_font` 真的讀到這一檔（`fontPaths` 前兩個相對路徑不存在） |

### r5f：移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py … r5f font.go:175 native_story_dialogue_locale.go:160 main.go:10194` 改 `ported`（記在
`r5_stage2_r5f`）；`faceFor`／`Width` 拿掉 R5 分支、Draw 本體 TTF 段與 Rust 新增模組另記在 `r5_stage2_r5f_extra`。全 crate 狀態 ported 652、
r5 32、r6 59、r8 1179。

| Go | Rust | 說明 |
|---|---|---|
| `font.go:175` `Font.Draw` | `Font::draw` | 逐行：`px = round(base*effectiveScale(scale))`、`faceFor`、`GeoM.Translate(round(x), round(y)+asc)`、`ColorScale.ScaleWithColor(clr)`，再交給量測器的 `draw_text`（Ebiten `text.DrawWithOptions`）。`f.hd` 有值（HD 文字框）是 `todo!("r6:…")`：R5 沒有建立 `hd` 的路徑 |
| `font.go:157` `faceFor`、`:194` `Width`（原本 ported，R5 分支） | 同名 | 「有字型卻沒注入量測器」的 `todo!("R5…")` 改成 `expect`：`load_font_sized` 讀到字型就注入，只有手動組出的 `Font` 會走到 |
| `font.go:80` `loadFontSized` | `load_font_sized` | 解析（`XImageFont::parse`，對應 `sfnt.ParseCollection`＋`Font(0)`，失敗再 `sfnt.Parse`）失敗時回 `None`，與 Go 回 nil 相同；成功注入 `XImageMeasure` |
| `native_story_dialogue_locale.go:160` `drawIndexedLocalizedText` | `draw_indexed_localized_text` | 逐行：邊界、`Width` 安全寬度、逐字 `GlyphIndex`、`indexedHD` 擷取（記兩條 HD 文字列，不畫像素）、`font.Drawer` 畫 alpha 遮罩（dot `(0, ascent)`）、A≥32 先寫右下陰影再寫前景。錯誤訊息照 Go（`%q` 的字元以 `go_quote_rune`） |
| `main.go:10194` `shouldDrawTransientBattleMessage` | 同名 | 分組表列在「HUD 與選單」，是 TTF 短訊的條件，本組一併移植（4 行） |
| `main.go:10122..10147`（Draw 本體） | `Game::battle_text_draws` | TTF 戰場短訊（`g.msg`）與勝負字樣：列出每次 `g.font.Draw` 的參數，`draw_field` 逐一 `Font::draw`；第二個回傳值是 false 對應 Go 在語系缺鍵時 `return` 出 `Draw`（已列出的先畫）。畫字不改判斷用到的狀態，先列再畫結果相同；拆出來只為了讓局部黃金呼叫同一份程式 |

Rust 新增：

| 檔／型別 | 內容 |
|---|---|
| `src/go_x_image_font.rs` | `golang.org/x/image` v0.12.0 的度量慣例，以 `skrifa`（`skrifa::raw` 即 read-fonts）讀 head／hhea／hmtx／maxp／cmap／GPOS 與未縮放外框、以 `swash::zeno` 點陣化。照做的慣例：`opentype.NewFace` 的 ppem `Int26_6(0.5+size*dpi*64/72)`；`sfnt.scale` 的四捨五入（遠離零）；`Metrics` 以 hhea ascender／descender／lineGap 縮放、HintingFull 向上取整；`GlyphAdvance` HintingFull 四捨五入；`GlyphBounds` 是外框**所有控制點**的極值；`LoadGlyph` 縮放到 26.6、Y 翻轉；`opentype.Face.Kern` 把 unitsPerEm 當 ppem 傳給 `sfnt.Kern`（結果是字型單位原值），HintingFull 四捨五入；GPOS kern 只取 `latn`（沒有再 `DFLT`）預設語系的 `kern` 功能、PairPos 格式 1／2、ValueFormat 恰為 X_ADVANCE／0、略過 markFilteringSet、延伸 lookup 型別不是 2 就略過整個 lookup，第一個認得這一對的子表為準（格式 2 涵蓋到就回類別值，含 0）；`opentype.Face.Glyph` 的 `dr`（極值加 dot 取 floor／ceil）與 `bias`；`font.Drawer.DrawString`（kern、`draw.Over` 的 16 位元式）。檔頭保留 x/image 的 BSD 聲明 |
| `XImageMeasure`（`font.rs`） | `TextMeasure` 的正式實作：`ascent`（`Metrics().Ascent.Round()`）、`bound_string`（Ebiten v2.6.6 `text.BoundString`：kern、`\n` 換行、空外框不並入、floor／ceil）、`has_glyph`、`draw_text`（Ebiten `text.DrawWithOptions`：x 次像素偏移以 1/4 像素為單位、字形影像寬高 ceil 且起點有小數時加 1、以白色 `font.Drawer` 畫成四通道相同的 RGBA、整數位置 `DrawImage`，`op.GeoM` 接在字形平移後；子集只收純平移）、`draw_alpha`。字形影像以 Ebiten 的鍵（尺寸、字、x 偏移）快取，不淘汰 |
| `TextMeasure` | 加 `draw_text`、`draw_alpha` 兩個方法，預設 panic（只量寬的測試量測器不必實作） |

點陣化不照 Go：Go 是 `golang.org/x/image/vector` 的面積累加，Rust 是 zeno 的非零規則填滿，輸入是同一組 26.6 線段（`float32(v+bias)/64`）。
`skrifa` 的 CFF 解譯會濾掉退化的 move／line（`NopFilterSink`），x/image 的 Type 2 解譯器把 16.16 小數運算元取整；這兩點可能讓外框或極值不同，
度量黃金（下節）對 3067 個字元、8 個尺寸全部相同，`fractional_points` 為 0。

這一模組照的是 Go 函式庫（x/image 不是 Go 標準函式庫）的數值慣例，沒有逐行搬移程式碼；外框與斷行寬度必須與 Go 相同才能符合 121 的「只比文字
位置與外框」，所以是必要的。它與教訓 `rust-port-no-go-stdlib` 的具名例外同一性質，是否登記成第六項由使用者決定（本輪沒有改 `fd2-lessons.json`）。

### r5f：測試

| Go 測試 | Rust |
|---|---|
| `font_scale_test.go:99` `TestFontUserScaleChangesMeasuredWidth` | `test_font_user_scale_changes_measured_width` |
| `native_story_dialogue_locale_test.go:97` `TestDrawIndexedLocalizedLineUsesNativePaletteAndRejectsMissingGlyph` | `test_draw_indexed_localized_line_uses_native_palette_and_rejects_missing_glyph`（`drawIndexedLocalizedLine` 是 r8，以它的固定參數直接呼叫） |
| `native_shop_locale_test.go:74` `TestOfficialBattleNamesFitNativePanelRectangle` | `test_official_battle_names_fit_native_panel_rectangle`（三語系 94 個戰鬥名） |
| Rust 新增（`font/font_test.rs`） | `x_image_metrics_kern_and_bounds_match_go_probe`（Go 探針列印的 Metrics、kern、GlyphBounds 26.6 值）、`font_draw_places_glyphs_inside_bound_string`（墨跡不超出平移後的 BoundString、不透明處等於 `clr`） |
| Rust 新增（`go_x_image_font.rs`） | `fixed_helpers_follow_go`（Floor／Ceil／Round、`sfnt.scale`、Union） |

真字型測試經 `test_support::cjk_font_available`：`tools/rust_game_test.sh` 掛入字型並設 `FD2_REQUIRE_ORIGINAL=1`，缺檔即失敗。沒有移植：
`native_shop_locale_test.go` 其餘 5 項與 `text_wrap_segments_test.go:71`、`native_story_dialogue_locale_test.go:123` 受測函式是 r8
（`localizedShopItemScale`、`wrapLocalizedNativeDialogue` 等）；HD 檔的真字型測試在 R6。

### r5f：局部黃金

`chapter` 畫格的 TTF 短訊疊在原生整幀、HUD 等別組圖層上，所以照 r5m 的做法做圖層級比對；另加一份不跑遊戲的度量黃金，直接比 `TextMeasure`。

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_ttf_layers_test.go` | `TestRustGoldenTTFLayers`（未設 `FD2_GOLDEN_TTF_LAYERS_OUT` 時 `t.Skip`）與 `TestRustGoldenTTFMetrics`（未設 `FD2_GOLDEN_TTF_METRICS_OUT` 時 `t.Skip`）；借用 `goldenFrameProbe`、`pinClock`、`goldenMapLayersBranch`、`mapLayerSHA`，既有 Go 檔沒有改 |
| `src/game/parity_replay/rust_golden_ttf_layers_test.rs` | Rust 端 `TtfLayerCapture`（掛在 `Driver::pump` 同一位置）與 `test_rust_golden_ttf_metrics`（`#[ignore]`，以 Go 輸出的清單當輸入） |
| `tools/rust_r5f_ttf_layers.sh` | Docker 驅動：先核對 Go 測試裡的逐字複本，Go（`fd2-go-test-local`、Xvfb）跑兩個測試並在容器內重算字型雜湊，Rust（`fd2-rust:1.99.1-r3`）跑章重播與度量，最後比對 |
| `tools/rust_r5f_ttf_layers_compare.py` | `--verbatim`、`--metrics-go/--metrics-rust`、`--go/--rust`（`--stage0` 對照張數） |

圖層擷取規則（兩邊相同）：

- 掛點、60 Hz 虛擬時鐘與全域種子 4 同階段 0 `chapter` 模式；每一幀先照 `Draw` 開頭清三個本幀旗標，以 `goldenMapLayersBranch` 決定分支。
- 尾段：640×400 `Clear` 後只執行 Draw 的 TTF 段。Go 端是 `main.go:10122..10147` 的逐字複本（`g.font.Draw(` 換成記錄用的
  `r.fontDraw(g.font, `，3 處），`rust_r5f_ttf_layers.sh` 每次以 `--verbatim` 核對；Rust 端呼叫正式的 `battle_text_draws` 與 `Font::draw`。
- 比對鍵：每次繪字的文字（`%+q`，非 ASCII 一律 `\u` 跳脫）、`x`、`y`、`scale`、像素尺寸、ascent、顏色、`text.BoundString` 平移到
  `(round(x), round(y)+ascent)` 的外框。鍵相同才算通過。
- 畫素另存 `renders`（每個不同的鍵一份）：非透明像素數、不透明數、alpha 總和、墨跡外框、落在外框外的像素數、整張 RGBA SHA-256，以及外框
  外擴 2 像素的裁切 RGBA。比對程式逐像素相減。墨跡在外框外或同一個鍵兩次畫出不同像素算失敗。
- 選中單位中文名（`main.go:9974`）與舊對話框（`9987`）兩段不在複本內：階段 0 覆蓋率 0 次，Rust 是 `todo!("r8:…")`。

度量黃金的輸入：`remake/assets/locales` 每個 JSON 的全部字串葉節點（排序去重，17131 個）、其中的字元加 ASCII 列印字元（3067 個）。

結果（`tools/rust_r5f_ttf_layers.sh <主工作區>/work/r5-stage2-r5f-20261115/r2`，輸出不進版控）：

| 項目 | Go | Rust |
|---|---|---|
| `checkpoints.jsonl` | `1c846f57…`（R4 黃金） | `1c846f57…` |
| 字型 SHA-256 | 主機與 `fd2-go-test-local` 映像內都是 `b76b0433…690a` | 唯讀掛入同一檔 |
| 擷取數 | 13751（early 7323、spawn 24、tail 6404） | 同 |
| TTF 擷取 | 2651（戰場短訊 2650 張；勝負字樣 1 張，「勝　利」與「按 Enter 繼續」兩次繪字） | 2651 張文字與外框全部相同 |
| 序列雜湊 | `2edbfb5a55245cbc41d7e6d2db27c8a804cefdb84bbc38d840d7e2d67a4e957e` | 同 |
| `Face.Metrics` | 8 個尺寸（6、12、14、18、22、28、31、54） | 相同 |
| `GlyphIndex`＋`GlyphBounds` | 3067 字元 × 8 尺寸（字型沒有的字 3 個，取 .notdef） | 全部相同；字型單位小數座標 0 個 |
| `Kern` | 50324 對，非零 297 對 | 相同 |
| `BoundString` | 17131 字串 × 18、22 像素 | 全部相同 |

不同的繪字結果只有 3 個（「攻擊：選擇目標」2649 次、「已存檔（槽位 1：hotel_ch02）」1 次、勝負字樣 1 次）。畫素差異（KNOWN_DIFFERENCES
`ttf-raster-coverage`，沒有遮蔽）：

| 繪字結果 | 不同像素 | 最大通道差 | 非透明像素 Go／Rust | alpha 總和 Go／Rust | 墨跡外框 |
|---|---|---|---|---|---|
| 勝　利＋按 Enter 繼續 | 958 | 39 | 3409／3408 | 626247／626758 | 相同 |
| 已存檔（槽位 1：hotel_ch02） | 785 | 32 | 2266／2265 | 352803／353515 | 相同 |
| 攻擊：選擇目標 | 459 | 28 | 1692／1693 | 249858／250339 | 相同 |
| 合計 | 2202／23486（9.38%） | 39 | — | — | 兩邊墨跡都在外框內、同鍵像素不變 |

- 階段 0 的 `+ttf-msg` 5763 張是 `goldenFrameDrawPath` 依 Draw 後狀態推定的分類（含尾段以外的分支）；尾段真正以 TTF 畫 `g.msg` 的是 2650 張，
  與階段 0 覆蓋率（`main.go:10122` 2650 次、勝負 1 次）相同。
- 第一次執行（`r1`）比對鍵用 `%q`：Go 把 U+3000 跳脫成 `　`（`strconv.IsPrint` 不收全形空白），Rust 原樣輸出，勝負那一張的鍵不同。改成兩邊都用
  ASCII 跳脫（`%+q`）後重跑 `r2`；度量與其餘 2650 張在 `r1` 已相同。
- 竄改反向檢查（只重跑 Rust 端、沿用 `r2` 的 Go 端，改回後檔案逐位元組相同）：
  - `tamper-ascent`：`Metrics` 的 HintingFull 向上取整改成向下取整。TTF 擷取 0／2651 相同（第一個不同在第 515 次，ascent 26→25、外框上移 1），
    `Face.Metrics` 不同、`BoundString` 57 個不同（多行字串的行高）。
  - `tamper-shift`：`draw_text` 每個字多平移 1 像素。比對鍵仍 2651 張相同（外框是量測，不受影響），但三個繪字結果的墨跡都超出外框
    （9、7、49 個像素）、不同像素升到 6573 個、最大通道差 255，比對失敗。
- 涵蓋限制：第一章的 TTF 文字只有上面三種，都是中文加少數 ASCII，kern 都是 0；kern、多行與其他語系由度量黃金涵蓋（`BoundString` 含
  `\n` 的字串一併比對）。`drawIndexedLocalizedText` 的像素路徑（非繁中語系）只由單元測試驗；第一章 Go 走到的 2 次是 `indexedHD` 擷取分支。

### r5f：共用檔改動

| 檔 | 改動 |
|---|---|
| `Cargo.toml`／`Cargo.lock` | `fd2-game` 加 `skrifa`、`swash` 兩條依賴邊（見上） |
| `main.rs` 的 `Game::draw_field` | 只改 TTF 段：照 Go 寫好的短訊與勝負字樣改成呼叫 `battle_text_draws` 再逐一 `Font::draw`；分派骨架其他分支沒有動。另加 `battle_text_draws`、`BattleTextDraw`，`should_draw_transient_battle_message` 補本體 |
| `font.rs` | `TextMeasure` 加兩個預設方法；`load_font_sized` 注入 `XImageMeasure`；`face_for`／`width` 的 R5 分支改 `expect` |
| `lib.rs` | 掛 `go_x_image_font` |
| `test_support.rs` | `NOTO_SANS_CJK_REGULAR_*`、`cjk_font_available` |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `ttf_layer_capture`；`pump` 在 `r5p_layer_capture` 之後呼叫它的 `observe` |
| `parity_replay/chapter_parity_replay_test.rs` | `load_game` 後 `require_golden_font`；建 `Driver` 時 `TtfLayerCapture::from_env()`；它打開時也 `pin_global_rand`；`end` 之後 `finish` |
| `parity_replay/rust_golden_frames_opening_test.rs`、`rust_golden_r5p_layers_test.rs` | `Driver` 字面值補 `ttf_layer_capture: None`；`load_game` 後 `require_golden_font` |
| `parity_replay.rs` | 掛新子模組、模組文件加一行 |
| `tools/rust_game_test.sh`、`rust_parity_ch01.sh`、`rust_r5_opening_frames.sh`、`rust_r5_map_layers.sh`、`rust_r5_dialogue_layers.sh`、`rust_r5p_layers.sh` | `source tools/rust_ttf_font.sh`，Rust 容器加 `"${ttf_mounts[@]}"` |
| `canvas.rs` | 沒有改（`ColorScale::scale_with_color`、`draw_image` 的整數平移已有） |

### r5f：KNOWN_DIFFERENCES

| 名稱 | 內容 |
|---|---|
| `ttf-raster-coverage` | TTF 字形的反鋸齒覆蓋率：Go 是 `golang.org/x/image/vector`，Rust 是 `swash` 重新匯出的 zeno（121 定案不移植 Go 的點陣化器）。兩邊輸入同一組 26.6 線段、同一個字形影像大小與位置，所以文字位置、`BoundString` 外框、墨跡外框相同；邊緣像素的 alpha 不同。第一章三個繪字結果的不同像素 9.38%、最大通道差 39（上節）。非繁中語系的 `drawIndexedLocalizedText` 以 A≥32 二值化，閾值附近的像素可能一邊有墨一邊沒有 |

### r5f：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（字型掛入、`FD2_REQUIRE_ORIGINAL=1`） | fmt、clippy `-D warnings` 通過；358 passed、7 ignored（基準 352／6，加本組 6 項；ignored 多 1 個度量黃金）；沒有「略過」 |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉、字型已載入，`work/r5-stage2-r5f-20261115/r5f-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同；`replay-settings.json`、`start-entry.json` 與 r5p 沒載字型時的輸出逐位元組相同。載入字型沒有改變第一章重播的流程 |
| `tools/rust_r5f_ttf_layers.sh` | 上節（`r2`）；兩邊 `checkpoints.jsonl` 都是 `1c846f57…`；兩個竄改檢查都失敗 |
| 其他組的局部黃金（字型已載入，只重跑 Rust 端、沿用合併時的 Go 端） | `rust_r5p_layers.sh` opening `40f0309d…`、chapter `75f45290…`，`rust_r5_dialogue_layers.sh` `967a046c…`，`rust_r5_map_layers.sh`，全部每個擷取點與 Go 相同（`work/r5-stage2-r5f-20261115/regress-*`） |
| `tools/rust_r5_opening_frames.sh` | 1940／1940 相同，停在第 1940 次的 `drawCampaignUI`（城鎮與設施組，r5c） |
| Go 新檔 | `gofmt -l` 不列出本檔、`go vet ./cmd/fd2` 通過；未設環境變數時 `t.Skip` |
| `Cargo.lock` | 只多 `fd2-game` 依賴清單的 `"skrifa"`、`"swash"` 兩行 |

字型載入後 Rust 多走的路：`bind_modern_facility_service_menu`（商店、教會服務選單）以前在 `self.font.as_ref()?` 就回 `None`，現在照 Go
做完前置檢查，到 HD 介面關閉的地方才回 `None`（E 組的 KNOWN_DIFFERENCES `facility-hd-precompute-faithful-skip`）。Go 忠實模式會往下做 HD 預檢
（`captureModernFacilityListText` 覆蓋率 3 次、`drawIndexedLocalizedText` 的 `indexedHD` 分支 2 次）；Rust 仍跳過，結果不進節點、交易或延續，
上表的重播收據相同。這是既有的 E 組決定，本組沒有改。

## R5 階段 2：r5b（戰鬥演出，2026-11-15）

代號 `r5b`，基準 `8cc5d394`（含前三批六組與 Go v.1.1.14 修正）。工作單是「R5 對照表」戰鬥演出組的 5 個 r5 函式。計畫見
[121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。本節的「目前 `main.go` 行號」比 `PORTING.json` 記的階段 0 行號多 4
（`drawBattleScene` 階段 0 是 11231，目前是 11235）；`PORTING.json` 照舊用階段 0 行號。

### r5b：移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py … r5b main.go:11231 native_ai_idle_recovery.go:328 native_ch28_post_present.go:339
native_physical_body.go:414 native_physical_scene.go:372` 改 `ported`（記在 `r5_stage2_r5b`）；全 crate 狀態 ported 671、r5 13、r6 59、r8 1179。
畫布只用 `canvas.rs` 既有的 `from_indexed`、`draw_image`（`Scale(2, 2)`），`canvas.rs` 沒有改。分支是否執行到依階段 0 覆蓋率
（`work/r5-stage0-20261115/r1/cover-*.out`，opening 都是 0 次，下列是 chapter 次數，含 `ackPresents` 另外呼叫的 `Draw`）。

| Go | Rust | 說明 |
|---|---|---|
| `main.go:11231` `drawBattleScene` | `Game::draw_battle_scene` | 6488 次都在 `drawNativePhysicalPrelude` 回 true 時返回，其後 0 次。其後的近似畫面（黑底、背景、`drawNativePhysicalBase` 與失敗時的 `loadErr`、TTF 狀態欄 `drawBattlePanel`、`battleSceneLayerOrder` 的守方／台座／攻方圖層、`redSilhouette`）用到的函式都是 r8，整段 `todo!("r8:main.go:11240..11391 …")`（目前行號） |
| `native_physical_scene.go:372` `drawNativePhysicalPrelude` | `Game::draw_native_physical_prelude` | 逐行；前奏 460 次、前奏之後畫本體 6028 次。Go 以 `scene` 指標同時改場景與 `g`，Rust 在函式期間把場景從 `self.atk` 取出、結束前放回（Go 的 `return` 寫成 `break 'draw`）；期間呼叫的 HD 前奏守門與本體只經參數讀場景。前奏的 `preludeImages` 在 Rust 是索引色畫格，這裡 `from_indexed` 成同一份畫面。出發與捲動（`leadFrame < len(leadImages)`，0 次；`leadImages` 由 R8 的 `prepareNativePhysicalDeparture` 建立）`todo!("r8:…")`；HD 前奏由 `draw_modern_hd_battle_prelude` 守門（忠實模式回 false，HD `todo!("r6:…")`） |
| `native_physical_body.go:414` `drawNativePhysicalBody` | `Game::draw_native_physical_body` | 逐行；Go 的 `drawModernHDBattleBody(screen, scene, job)` 需要同時以 `&mut` 借出場景與其中的工作，Rust 照它的守門（`modernHDBattleWanted(scene)` 且 `job.hdSources` 非 nil）判斷，成立時 `todo!("r6:…")`。快取畫面 `p.image` 的建立拆成 `NativePhysicalBodyJob::present_image`，與 `present.rs` 的呈現回報共用：`palette0`（Go `*color.NRGBA`）照 `NewImageFromImage` 以 `color.RGBAModel` 預乘、像素照 `copy` 補足 320×200。R4 的 `present.rs` 原本直接拷貝 `palette0` 的四個位元組、不補長度，第一章的 `palette0` 都不透明、像素都是 64000，結果相同 |
| `native_ai_idle_recovery.go:328` `drawNativeAIIdleRecovery` | `Game::draw_native_ai_idle_recovery` | 逐行（3 次）；`nativeMapDAC` 768 位元組且可解時改用目前 DAC 的調色盤 |
| `native_ch28_post_present.go:339` `drawNativeCh28PostPresent` | `Game::draw_native_ch28_post_present` | 逐行（1064 次）；HD 死亡素材（`hasModernHDDeathBank`）`todo!("r6:…")`，忠實模式 `prepare` 也不建 HD 幀 |

`drawn`、`preludeDrawn`、body 的 `drawn` 與 `p.image`、`presentedFrame`／`presentedHD`、畫不出來時的 `loadErr` 照 Go 在 `draw` 路徑設；無畫面重播
仍由 `present.rs` 做同樣的狀態改寫。`present.rs` 的 `acknowledge_battle_scene` 兩個 `todo!("R5: main.go:11236 …")`（沒有原生場景、前奏與
本體之後）依覆蓋率改標 `R8`，與 `draw_battle_scene` 一致。

### r5b：測試

| Go 測試 | Rust |
|---|---|
| `native_physical_scene_test.go:723` `TestNativePhysicalPreludeGPU` | `main/main_r5b_test.rs` `test_native_physical_prelude_gpu`：同一夾具建第八章 BG55／TAI55 場景，無 Draw 時 10 次 step 不前進；之後每格先 `step_attack_presentation_tick` 再 `draw_battle_scene`，9 幀逐像素等於該幀 DAC 調色盤的 2 倍貼上，最後一次回報前時間軸不前進，反擊不重播前奏。第 8 幀之後的 `drawNativePhysicalBase` 狀態欄段是 r8，沒有移植 |
| `native_ai_idle_recovery_test.go:74` `TestNativeAIIdleRecoveryThreeDrawsBeforeHPCommit`（C 組 R5 測試清單） | `native_end_turn_recovery_test.rs` `test_native_ai_idle_recovery_three_draws_before_hp_commit`：`Game::draw` 畫到 CPU 畫布、`Game::update` 推進，三張發布前不提交 HP |
| Rust 新增 4 項（`main/main_r5b_test.rs`） | 本體的 2 倍貼上、半透明 `palette0` 預乘、快取重用、cue-only 不畫不設 `drawn`、caller 等待取 `lastPresent`、沒有目前畫面時的錯誤；`Game::draw` 攻擊分支的前奏→本體→本體錯誤寫 `loadErr`、場景放回；ch28 的調色盤、`presentedFrame` 與三個失敗條件；AI 閒置回收的 DAC 調色盤與五個失敗條件 |

沒有移植（D 組「R5 測試清單」其餘項目）：`TestNativePhysicalBodyGPU`、`TestNativePhysicalReturnClearsVGA`、`TestNativePhysicalReturnWaitSixBIOSTicks`、
`TestNativePhysicalOwnerMapHandoffFromOracle` 以環境變數指定第八章原版收據（`work/parity-slot-ch08/…`），夾具 `physicalSettledBodyFromOracle` 等
解碼原版 checkpoint 的單位紀錄，crate 裡沒有（D 組列為階段 3 的原版 oracle 測試）；`TestNativePhysicalDepartureGPU` 走分離背景的出發與捲動
（R8）；`native_command10_12_presentation_test.go:166` 的 ch28 段要先跑 r8 的指令 10 演出。

### r5b：局部黃金

本組三個分支（`nativeCh28PostPresent`、`nativeAIIdleRecovery`、`atk`）在 `Draw` 裡都是 early-return 的全螢幕原生呈現：只有 `Fill` 黑、本組函式與
`defer` 的 DAC 白／黑 `Fill`，沒有別組圖層。所以這三個分支呼叫**整個** `Draw`，同一擷取點可以直接與階段 0 整張黃金比。

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_r5b_layers_test.go` | `TestRustGoldenR5bLayers`，未設 `FD2_GOLDEN_R5B_LAYERS_OUT` 時 `t.Skip`；chapter 模式，掛點同階段 0（`ch01FrameObserver`）。借用 `goldenFrameProbe`、`pinClock`、`goldenFrameNode`，既有 Go 檔沒有改，沒有逐字複本 |
| `src/game/parity_replay/rust_golden_r5b_layers_test.rs` | Rust 端 `R5bLayerCapture`，掛在 `Driver::pump` 同一位置；打開時 `pin_global_rand` |
| `tools/rust_r5b_layers.sh` | Docker 驅動：Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`）各跑一次第一章受控重播，再比對 |
| `tools/rust_r5b_layers_compare.py` | 逐擷取點比對鍵；`--stage0` 把整個 Draw 的分支與階段 0 整張黃金同一擷取點對照 |

擷取規則（兩邊相同）：掛點、60 Hz 虛擬時鐘與全域種子 4 同階段 0；每次擷取先照 `Draw` 開頭清三個本幀旗標，依 `Draw`（目前行號 9398..9805）的
early-return 順序分支：

- `ch28`／`idle`／`atk`：`Clear` 後呼叫整個 `Draw`，記整張 640×400 雜湊與工作狀態（ch28 的幀、`drawn`、`presentedFrame`／`HD`；閒置回收的幀、
  DAC 長度、`drawn`；物理演出 Draw 前後的前奏幀、`preludeDrawn`、出發幀、`counterActive`、本體 index／`drawn`／`p.image` 有無／`lastPresent`／
  等待／返回斜坡；`loadErr` 是否非空）。
- `ramp`、`spawn`：調色盤斜坡（r5p）與登場轉場（r5m）也只有自己一層，同樣呼叫整個 `Draw`，為了留下 Draw 的狀態改動。
- `tail`：照 `Draw` 把原生整幀（r5m）畫到另一張畫布，留下 `composeNativeMapFrame` 對 `nativeMapVGA`／`nativeMapDAC` 的重建（AI 閒置回收的調色盤取自
  `nativeMapDAC`）；鍵只記成功與否。HUD、選單、對白、TTF 不畫。
- `early`：其餘 early-return 分支（含 HUD 組的 END 回收），不畫。

結果（`tools/rust_r5b_layers.sh <主工作區>/work/r5-stage2-r5b-20261115/layers-r1`，輸出不進版控）：

| 項目 | 結果 |
|---|---|
| `checkpoints.jsonl` | Go、Rust 都是 R4 黃金 `1c846f57…` |
| 擷取數 | 13751（與階段 0 相同）：atk 3244（前奏 230、本體 3014）、ch28 1064、idle 3、ramp 2967、spawn 24、tail 6404、early 45 |
| 逐擷取點 | 13751／13751 相同；序列雜湊兩邊都是 `64e96cadd704d2cd2d192e5a8d46c15de3db10f1cc4fcd7e67f9abba15c357e5` |
| 與階段 0 整張黃金 | 本組 4311 張（atk 3244、ch28 1064、idle 3）全部與同一擷取點相同；ramp 2967、spawn 24 也全部相同；兩邊都有列開頭的 4052 個擷取點 `update_frame` 相同 |
| Go 相異畫格數 | atk 638、ch28 238、idle 2 |

- 沒有遮蔽像素。階段 0 的 `draw_path` 把 ch28 與 idle 歸成 `battle-normalized`、atk 歸成 `fullscreen-native`，其中 1556 張 atk 與 228 張 ch28 標了
  `+ttf-msg`；那是依 Draw 後狀態推定的分類，這些分支實際在 TTF 段之前就 return，整張雜湊相同證實沒有 TTF 圖層。
- 重跑：`layers-r2`（只重跑 Rust、沿用 r1 的 Go）的 `rows` 與 r1 逐筆相同。
- 竄改反向檢查（`tamper`，只重跑 Rust、沿用 r1 的 Go，改回後檔案與 r1 相同）：本體貼上多平移 1 像素、AI 閒置回收不用目前 DAC。物理演出 3244 張
  只剩前奏 230 張相同，第一個不同在第 134 次（第一個本體幀），比對失敗。AI 閒置回收 3 張仍相同：第一章那 3 幀的 `nativeMapDAC` 是 768 位元組，
  解出的調色盤與素材調色盤畫出相同像素，這條分支只由單元測試（`draw_native_ai_idle_recovery_prefers_current_dac_and_fails_closed`）驗。
- 涵蓋限制：第一章的物理演出都是同一型（沒有分離背景、沒有 HD），出發與捲動、本體的錯誤路徑與 cue-only 幀只由單元測試驗；第一章的
  `palette0` 都不透明；AI 閒置回收只有 3 張。

### r5b：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` | `draw_battle_scene` 本體、測試模組 `main/main_r5b_test.rs` 的登記；`Game::draw`／`draw_frame`／`draw_field` 的分派沒有改 |
| `present.rs` | 本體快取畫面改呼叫 `present_image`；`acknowledge_battle_scene` 兩個 `todo!("R5…")` 改標 `R8` |
| `native_physical_body.rs` | 新增 `NativePhysicalBodyJob::present_image` |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `r5b_layer_capture`；`pump` 在 `ttf_layer_capture` 之後呼叫它的 `observe` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `R5bLayerCapture::from_env()`；它打開時也 `pin_global_rand`；`end` 之後 `finish` |
| `parity_replay/rust_golden_frames_opening_test.rs`、`rust_golden_r5p_layers_test.rs` | `Driver` 字面值補 `r5b_layer_capture: None` |
| `parity_replay/rust_golden_frames_test.rs` | chapter 模式 `observe` 改經 `try_observe`：停在未移植的 `todo!` 時先寫出已擷取部分的 `frames.json`（含 `stopped`），再照舊 panic；`finish` 的本體拆成 `write_manifest`。擷取都成功時輸出不變 |
| `parity_replay.rs` | 掛新子模組、模組文件加一行 |
| `tools/rust_r5_chapter_frames.sh`（新增） | chapter 模式整張畫格擷取與階段 0 黃金比對（`rust_r5_frames_compare.py`），供階段 3 用 |
| `canvas.rs` | 沒有改 |

### r5b：KNOWN_DIFFERENCES

沒有新增。

### r5b：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | fmt、clippy `-D warnings` 通過；369 passed、7 ignored（基準 363／7，加本組 6 項）；沒有「略過」 |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉、字型已載入，`work/r5-stage2-r5b-20261115/r5b-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5b_layers.sh` | 上節；r1、r2 相同，兩邊的 `checkpoints.jsonl` 都是 `1c846f57…`；竄改檢查失敗 |
| Go 新檔 | `gofmt -l` 無輸出；未設環境變數時 `t.Skip` |
| `Cargo.lock` | 沒有改動；沒有新增套件 |

### r5b：階段 3 預備（chapter 整張比對）

`tools/rust_r5_chapter_frames.sh <主工作區>/work/r5-stage2-r5b-20261115/chapter-frames`：Rust chapter 模式整張擷取停在第 24 次（`update_frame` 1940，
`story_ch00_handler`）的 `todo!("r5:action_overlay_runtime.go:drawNativeSystemEndTurn")`，屬 HUD 組（`r5h`）。前 24 次（登場轉場）與階段 0 黃金逐次相同，
前綴序列雜湊兩邊都是 `b17f233a…`，沒有不同的擷取。本組的 4311 張在停點之後，由上節的局部黃金與階段 0 整張黃金逐張對照。

## R5 階段 2：r5h（HUD 與選單，2026-11-15）

代號 `r5h`，基準 `8cc5d394`（含前三批六組與 Go v.1.1.14 修正）。工作單是「R5 對照表」HUD 與選單組留在 `r5` 的 13 個函式。
計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)。

### r5h：移植結果

`PORTING.json` 以 `tools/rust_r5_mark_ported.py … r5h …` 把 13 個函式從 `r5` 改成 `ported`（記在 `r5_stage2_r5h`，未執行分支的
`todo!` 逐筆在 `todo_branches`）；全 crate 狀態 ported 679、r5 5（戰鬥演出組）、r6 59、r8 1179。畫布只用 `canvas.rs` 既有的
`new_image`、`fill`、`from_indexed`、`draw_image`（平移、`Scale(2, 2)`），`canvas.rs` 沒有改。

分支是否走到依階段 0 覆蓋率（`cover-*.out` 對應 `go_source_commit_stage0` 的行號；次數是 opening／chapter）：

| Go | Rust | 開場與第一章走到的部分 | 其餘 |
|---|---|---|---|
| `action_overlay_runtime.go:823` `drawNativeSystemEndTurn` | `Game::draw_native_system_end_turn` | 守門、HD 三個守門、`drawNativeClassUIJob`（開合幀 36 次）、死亡獎勵訊息等鍵時的最後一幀（3 次） | 確認框（`composeNativeConfirmationMouth`＋`ComposeNativeConfirmationChoices`）與回覆延遲／寶箱等鍵兩支照 Go 移植，只由單元測試驗；`hdPresentationEnabled` 成立且有 HD 描述時 `todo!("r6:…")` |
| `main.go:10221` `drawRing` | `Game::draw_ring` | 只有守門（8408／6355 次全在守門返回；指令環開著的 10 幀由 `nativeActionOverlayInMapFrame` 承認） | HD 指令環兩條 `todo!("r6:…")`；`actionOverlayAnchor`、`drawNativeActionOverlay`（`r8`）與重製端後備環 `todo!("r8:…")` |
| `main.go:10537` `drawSpellMenu` | `Game::draw_spell_menu` | 只有守門 | 本體照 Go 逐行移植（底框 `Fill`＋source-over、`localeMessage` 標題、每個法術一行 TTF），單元測試驗 |
| `main.go:10577` `drawItemMenu` | `Game::draw_item_menu` | 只有守門 | `drawNativeItemPanel`、`nativeItemMenuSlot` 是 `r8`，整段 `todo!("r8:…")` |
| `main.go:10617` `drawNativeCommandGrid` | `Game::draw_native_command_grid` | 只有守門 | `localizedNativeCommandLabel` 是 `r8`，守門之後 `todo!("r8:…")` |
| `main.go:11571` `drawCursor` | `draw_cursor` | 全部（1／3827 次） | — |
| `main.go:12317` `drawPhaseBanner` | `Game::draw_phase_banner` | 守門與 `phaseBannerGlyphsAvailable` 讓開（1999 次） | TTF 後備照 Go 移植，單元測試驗 |
| `main.go:12421` `drawNativeMapHUD` | `Game::draw_native_map_hud` | 全部（1／3199 次） | — |
| `native_end_turn_recovery.go:162` `drawNativeEndTurnRecovery` | `Game::draw_native_end_turn_recovery` | 全部（0／42 次，含 `ackPresents` 另外呼叫的 21 次） | 畫成才設 `job.drawn`（`draw` 路徑同 Go）；無畫面重播仍由呈現回報設 |
| `native_map_unit_window.go:14` `nativeActionOverlayInMapFrame` | `Game::native_action_overlay_in_map_frame` | 全部 | — |
| `native_player_input.go:214` `drawNativePlayerStatus` | `Game::draw_native_player_status` | 只有守門 | 穩態／轉場幀以 `nativeUIPalette` 貼上並設 `drawn`；HD 三條在 `facility_hd_draw_active()` 時 `todo!("r6:…")`（忠實模式下 Go 都回 false、沒有副作用） |
| `native_player_movement.go:100` `drawNativeMovementPanel` | `Game::draw_native_movement_panel` | 只有守門 | 面板 `Scale(2,2)` 後平移到 `(x*2, 18)`、記 `movementPanelDraw`；HD 介面 `todo!("r6:…")` |
| `native_system_info_ui.go:186` `drawNativeSystemInfoUI` | `Game::draw_native_system_info_ui` | 只有守門 | 依階段選幀、以 `state.palette` 貼上、設 `drawn`；HD 介面 `todo!("r6:…")`；非繁中語系的 6 倍 HD 合成不照做（KNOWN_DIFFERENCES `system-info-locale-hd-overlay`） |

- `drawRing`、`drawItemMenu`、`drawNativeCommandGrid` 守門之後需要的 `r8` 函式不在本組，開場與第一章也沒有走到，沒有補移植。
- `hdPresentationEnabled`（`player_interface.go:32`，`r6`）照 `modern_hd_transient_expiry.rs` 的寫法就地展開。
- `drawSpellMenu` 的 `g.sel` 在 Rust 是 `st.units` 的索引；`MP` 與法術清單先複製出來，再借用 `font` 畫字。

### r5h：測試

`src/game/main/main_r5h_test.rs` 9 項：

| Go 測試 | Rust |
|---|---|
| `chapter_parity_ring_open_test.go:35` `TestNativeActionOverlayMapAdmissionRequiresThisDrawAndFaithfulSource` | `test_native_action_overlay_map_admission_requires_this_draw_and_faithful_source`（Go 的 `sel: &battle.Unit{}` 寫成 `Some(0)`） |
| Rust 新增 8 項 | 游標四條白條與小數平移；END 回收以 DAC 調色盤 2 倍貼上、`drawn` 與三個失敗條件；移動面板的縮放、平移、矩形與清除；角色狀態的穩態／轉場幀；系統資訊的開框／收框／穩態選幀與兩個失敗條件；END 對話的守門、死亡獎勵訊息與回覆延遲兩支；回合橫幅只在缺原版字模時以 TTF 畫（與直接以 Go 參數呼叫 `Font::draw` 逐位元組相同）；法術選單底框與每行文字（後兩項經 `cjk_font_available`，缺字型依 `FD2_REQUIRE_ORIGINAL` 失敗） |

沒有移植：`modern_hd_full_reward_test.go`、`modern_hd_reward_message_test.go`、`modern_hd_status_text_test.go` 經 HD 呈現（R6）；
`modern_hd_movement_panel_test.go` 三項要 `FD2_HD_MOVEMENT_PANEL_SAVE` 指定的完整存檔（未設時 Go 也 `t.Skip`），其中兩項是 HD；
`phase_banner_glyph_test.go` 的字模部分 r5m 已移植。

### r5h：局部黃金

第一章畫格裡本組的圖層多半被原生整幀、對白或別組圖層蓋住（游標與左下 HUD 畫在原生整幀之前），所以照 r5m 的做法做圖層級比對：

| 檔案 | 用途 |
|---|---|
| `remake/cmd/fd2/rust_golden_r5h_layers_test.go` | `TestRustGoldenR5hLayers`，未設 `FD2_GOLDEN_R5H_LAYERS_OUT` 時 `t.Skip`；借用 `goldenFrameProbe`、`pinClock`、`goldenFrameNode`，既有 Go 檔沒有改。三段 `main.go` 逐字複本（`9925..9941`、`9964..9972`、`10156..10174`，現行 `main.go` 行號）以標記包住 |
| `src/game/parity_replay/rust_golden_r5h_layers_test.rs` | Rust 端 `R5hLayerCapture`，掛在 `Driver::pump` 同一位置；呼叫從 `draw_field` 拆出的 `draw_field_cursor_hud`、`draw_field_map_overlays`、`draw_field_command_ui` |
| `tools/rust_r5h_layers.sh` | Docker 驅動：先以 `--verbatim` 核對三段逐字複本，再跑 Go（`fd2-go-test-local`、Xvfb）與 Rust（`fd2-rust:1.99.1-r3`），最後比對 |
| `tools/rust_r5h_layers_compare.py` | `--verbatim` 核對複本；比對模式逐擷取點比鍵，`--stage0` 另與階段 0 整張黃金對照 |

擷取規則（兩邊相同）：

- 掛點、60 Hz 虛擬時鐘與全域種子 4 同階段 0 `chapter` 模式；每一幀先照 `Draw` 開頭清三個本幀旗標，再依 `Draw` 的 early-return
  順序分支（同 `goldenMapLayersBranch`，另把 END 回收分成 `recovery`）。
- `recovery`：呼叫**整個** `Draw`（這個分支只有 `Fill` 黑、`drawNativeEndTurnRecovery`、`defer` 的 DAC 白／黑 `Fill`，沒有別組圖層），記幀索引、
  `drawn` 與整張 640×400 雜湊。
- `tail`：三層各畫到一張 `Clear` 的 640×400 畫布，記雜湊（全透明記 `0`）：
  1. 游標白框與左下 HUD（第一段複本；Rust `draw_field_cursor_hud`）。
  2. 照 `Draw` 把原生整幀（r5m）畫到另一張畫布，取 `nativeMapPresented` 與它對狀態的改動，鍵只記准入與成功與否；再畫移動面板與回合橫幅
     （第二段；`draw_field_map_overlays`）。
  3. TTF 段在語系缺鍵時 return 出 `Draw`，照同一條件判斷（Go 端以 `localeMessage` 重查三個鍵，Rust 端用 `battle_text_draws` 的第二個回傳值）；
     沒有 return 時畫設施／班級工作、END 對話、指令環、指令格、法術與物品選單、系統資訊與角色狀態（第三段；`draw_field_command_ui`）。
  鍵另記各層的前置條件（游標條件、游標格有單位、橫幅後備條件、`transientUI`、END 對話狀態、`nativeActionOverlayInMapFrame`、系統資訊與角色狀態
  是否存在）與畫後的 `movementPanelDraw`、`actionOverlayDrawn`。
- 正規化世界層（r5p）、對白（r5d）、TTF 短訊（r5f）與 `drawCampaignUI`（r5c）不畫：它們不改本組三層用到的狀態（`presentNativeClassFrame` 清的
  `nativeMapPresented` 欄位只在 HD 指令環的條件裡讀）。

結果（`tools/rust_r5h_layers.sh <主工作區>/work/r5-stage2-r5h-20261115/r1`、`r2`，輸出不進版控）：

| 項目 | Go | Rust |
|---|---|---|
| `checkpoints.jsonl` | `1c846f57…`（R4 黃金） | `1c846f57…` |
| 擷取數 | 13751（early 7302、recovery 21、spawn 24、tail 6404） | 同 |
| 序列雜湊 | `c5e59e7b4d72f99cebfd01b6b6b608e0aeb818caacc513dc3df78f5590508fc7` | 同 |
| 逐擷取點 | — | 13751／13751 相同 |

- 有畫的畫格：游標與 HUD 3837 張（游標 3827 次、游標格有單位 3199 次，與階段 0 覆蓋率 `drawCursor` 3827 次、`drawNativeMapHUD` 3199 次相同；
  Go 相異 125 張）、指令 UI 39 張（END 對話 39 次：班級工作開合 36、死亡獎勵訊息 3，與覆蓋率相同；相異 21 張）、END 回收 21 張（相異 11 張）。
  移動面板、回合橫幅 TTF 後備、指令環、選單、系統資訊與角色狀態在第一章都沒有畫（`overlays` 6404 張全透明，`nativeActionOverlayInMapFrame` 承認 10 次）。
- 階段 0 對照：recovery 21 張全部與同一擷取點的整張黃金相同（整個 `Draw`，比對要求相同）；指令 UI 39 張也剛好都與整張畫格相同（END 對話蓋滿畫面，
  之後沒有別組圖層）。游標與 HUD 在整張畫格裡被原生整幀蓋住，0 張相同，只是參考。
- 竄改反向檢查（`work/r5-stage2-r5h-20261115/tamper`，只重跑 Rust、沿用 r1 的 Go 端）：游標白條寬度改 3、左下 HUD 調色盤索引 0 改不透明，比對失敗：
  游標與 HUD 6404 張只剩 2567 張相同（沒畫的那些），第一個不同在第 25 次；改回後 r2 相同。
- 沒有遮蔽像素。涵蓋限制：確認框、回覆延遲、移動面板、回合橫幅後備、法術選單、系統資訊與角色狀態的像素只由單元測試驗。

### r5h：opening 模式整張比對

`tools/rust_r5_opening_frames.sh`（`work/r5-stage2-r5h-20261115/opening-frames`、`opening-frames-r2`）：10372 次擷取全部與 Go 黃金
`work/r5-stage0-20261115/r1/opening/frames.json`（`7a9c8226…`）逐次相同，沒有停點（`stopped` 為 null），整段序列雜湊兩邊都是
`eeed99ea185fa936fe7470db9149bd1f4268b158173e7ea857b561e4830be771`（即階段 0 opening 的序列雜湊）。r5c 時停在第 1940 次的
`drawNativeSystemEndTurn`，本組移植後序章故事段與第一次進入 `battle_ch01` 都走完。

### r5h：chapter 模式整張比對（階段 3 預備）

`FD2_GOLDEN_FRAMES_MODE=chapter` 的章重播（`rust_golden_frames_test.rs`）與階段 0 Go 黃金 `work/r5-stage0-20261115/r1/chapter/frames.json`
（`d71aad6a…`）逐次比對（`work/r5-stage2-r5h-20261115/chapter-frames`，比對工具 `tools/rust_r5_frames_compare.py`）：

| 項目 | 結果 |
|---|---|
| 停點 | 第 124 次擷取（`update_frame` 10482，`battle_ch01`）：`todo!("R5: main.go:drawBattleScene…")`，屬戰鬥演出組（r5b） |
| 已比對 | 124 張，124 張相同；前 124 次的序列雜湊兩邊都是 `66441ec489870e68c32ac226f96315e61060dd02c5c76e6cae5f7f43845599b8` |
| 第一張不同 | 沒有 |
| `checkpoints.jsonl` | 停下後重播照 R4 走完，仍是 `1c846f57…` |

為了拿到停點，`Driver::pump` 的 chapter 模式擷取改用 `FrameCapture::try_observe`：`Game::draw` 停在未移植的 `todo!` 時記進 `frames.json` 的
`stopped`，之後不再擷取，重播照 R4（只有呈現回報）走完。以前 panic 會中止整個重播、沒有 `frames.json`；沒有停下時行為不變。

### r5h：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` 的 `Game::draw_field` | 游標與左下 HUD、移動面板與回合橫幅、尾段的指令 UI 三段原樣拆成 `draw_field_cursor_hud`、`draw_field_map_overlays`、`draw_field_command_ui` 三個方法（理由同 r5p：局部黃金呼叫同一份程式）；分派骨架其他分支沒有動 |
| `main.rs` | 本組 7 個函式的本體（`draw_ring`、`draw_spell_menu`、`draw_item_menu`、`draw_native_command_grid`、`draw_phase_banner`、`draw_native_map_hud`、`draw_cursor`）與測試模組 `main/main_r5h_test.rs` 的登記 |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `r5h_layer_capture`；`pump` 在 `ttf_layer_capture` 之後呼叫它的 `observe`；`frame_capture` 改用 `try_observe`（上節） |
| `parity_replay/rust_golden_frames_test.rs` | 加 `FrameCapture::is_stopped` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `R5hLayerCapture::from_env()`；它打開時也 `pin_global_rand`；`end` 之後 `finish` |
| `parity_replay/rust_golden_frames_opening_test.rs`、`rust_golden_r5p_layers_test.rs` | `Driver` 字面值補 `r5h_layer_capture: None` |
| `parity_replay.rs` | 掛新子模組、模組文件加一行 |
| `canvas.rs` | 沒有改 |

### r5h：KNOWN_DIFFERENCES

| 名稱 | 內容 |
|---|---|
| `system-info-locale-hd-overlay` | 使用者 2026-11-15 定案（121「貼圖與語系分開」）的刻意差異：Go `drawNativeSystemInfoUI` 在非繁中語系不管 F2／F11，以 6 倍解析度合成含當地文字的 HD 圖，再縮成 1/3 疊在原版外框上（`native_system_info_ui.go:208`..`229`，失敗時寫 `loadErr`）。Rust 在原版美術時所有語系都只畫原版外框的索引畫格，當地文字由畫格合成端（`prepareNativeSystemInfoUI`，`r8`）走該語系的一般文字路徑；HD 美術由 R6 對所有語系一致處理。Go 黃金的非繁中系統資訊畫格不作為比對基準；第一章黃金是繁中，沒有打開系統資訊 |

### r5h：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（字型掛入、`FD2_REQUIRE_ORIGINAL=1`） | fmt、clippy `-D warnings` 通過；372 passed、7 ignored（基準 363／7，加本組 9 項）；沒有「略過」 |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（兩個 crate 沒有改動） |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage2-r5h-20261115/r5h-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5h_layers.sh` | 上節；r1、r2 的 `rows` 逐筆相同，兩邊 `checkpoints.jsonl` 都是 `1c846f57…`；竄改檢查失敗 |
| `tools/rust_r5_opening_frames.sh` | 10372／10372 相同，沒有停點；兩次相同 |
| Go 新檔 | `gofmt -l` 無輸出、`go vet ./cmd/fd2` 通過；未設環境變數時 `t.Skip` |
| `Cargo.lock` | 沒有改動；沒有新增套件 |

## R5 階段 3（r5s：開場與第一章整張畫格整合，2026-11-15）

代號 `r5s`，基準 `bbdba651`（含階段 2 八組）。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)「階段 3 結果」。
本節的 `main.go` 行號是目前的 `main.go`（v.1.1.14 之後）。

### r5s：工具

| 檔案 | 用途 |
|---|---|
| `tools/rust_r5_stage3_verify.sh` | Docker 驅動，三段（`FD2_STAGE3_PARTS`，預設全跑）：`ttf` 跑 `tools/rust_r5f_ttf_layers.sh`；`chapter` 跑 `tools/rust_r5_chapter_frames.sh`（`FD2_R5_DUMP_DIFF=1`）再逐張核對；`facility` 先核對 Go 逐字複本，跑 Go 與 Rust 的整張畫格黃金，兩邊 `checkpoints.jsonl` 必須是 R4 黃金，再逐張核對 |
| `tools/rust_r5_stage3_compare.py` | `chapter`／`facility` 兩種模式的逐張核對（規則見下） |
| `remake/cmd/fd2/rust_golden_r5s_frames_test.go` | `TestRustGoldenR5sFrames`，未設 `FD2_GOLDEN_R5S_FRAMES_OUT` 時 `t.Skip`。擷取點與 r5c 相同（pump 加 828 個 gap），每次呼叫整個 `g.Draw`；檔末是 r5c 同一批 7 個函式的逐字複本（接收者 `r5sFrameRecorder`、插入行 `// r5s-insert`）。TTF 鍵借用 r5f 的 `ttfLayerRecorder.ttfSection`（`main.go:10125..10150` 的逐字複本）。既有 Go 檔沒有改 |
| `parity_replay/rust_golden_r5s_frames_test.rs` | Rust 端 `R5sFrameCapture`：pump 掛在 `Driver::pump`，gap 由 `Driver::observe_r5c_gap` 轉來（r5c 的同一批插入點），`ensure_postbattle_node` 期間打開 `gap_scope` |
| `tools/rust_r5c_layers_compare.py --profile r5s` | `--verbatim`／`--emit-copies` 改核對 r5s 的 Go 測試檔；預設 `r5c` 行為不變 |
| `parity_replay/rust_golden_frames_test.rs` 的 `DiffDump` | `FD2_GOLDEN_FRAMES_DUMP_DIFF`（chapter 模式）與 `FD2_GOLDEN_R5S_FRAMES_DIFF_REF`（r5s）：與參考 `frames.json` 同一擷取序號雜湊不同的畫格，以雜湊為檔名寫出 RGBA，同一雜湊只寫一次 |

逐張核對的規則（兩種模式相同，不遮蔽像素）：

- 依 `rows` 的 `capture`／`count` 展開成每次擷取的 RGBA SHA-256 逐次比；雜湊相同即整張相同。
- 雜湊不同的擷取讀兩邊像素（讀回的位元組先核對雜湊），列出不同的像素。該擷取點兩邊的 TTF 鍵（文字、座標、倍率、像素尺寸、
  ascent、顏色、`BoundString`）與 TTF 圖層的墨跡外框都要相同，每個不同的像素都要落在 Go 的墨跡外框內；另記落在 `BoundString`
  外框外的個數。
- `chapter` 模式另以 r5f 的兩邊圖層裁切核對：不同的像素處兩邊 TTF 圖層也不同，並記能以「同一底色分別疊上兩邊圖層」
  （source-over `min(255, s + mul255(d*(255-a)))`）逐通道重現的像素數。
- 同一對（Go 雜湊、Rust 雜湊）的像素差只算一次；外框核對逐張做。輸出 `<模式>-captures.jsonl`（每張一行：不同像素數、是否全在外框內、
  所屬繪字）、`<模式>-summary.json`／`.txt`。

### r5s：chapter 模式整張比對

`tools/rust_r5_stage3_verify.sh <主工作區>/work/r5-stage3-20261115/final`（Go 黃金是階段 0 `chapter/frames.json`，`d71aad6a…`；TTF 鍵與
圖層取同一次執行的 r5f 工具輸出）：

| 項目 | 結果 |
|---|---|
| 擷取數 | 13751（Rust 沒有停點） |
| 整張相同 | 11101 |
| 不同 | 2650，相異的（Go、Rust）雜湊對 1298 |
| 不同的像素 | 共 1192464 個，最大通道差 28；落在墨跡外框外 0、`BoundString` 外框外 0；不同像素處兩邊 TTF 圖層相同 0；1192464 個全部能以同一底色疊兩邊圖層重現 |
| 依繪字 | 「攻擊：選擇目標」2649 張，每張 435..459 個像素；「勝　利」＋「按 Enter 繼續」1 張（第 13717 次），910 個像素 |
| 有 TTF 繪字的擷取 | 2651 張：2650 張不同；「已存檔（槽位 1：hotel_ch02）」1 張整張相同（TTF 之後的 `drawCampaignUI` 城鎮畫面蓋滿） |
| 沒有 TTF 的擷取 | 11100 張全部相同 |

- 第 13717 次（`update_frame` 24066，`battle_ch01` 第 8 回合，階段 0 `draw_path` 是 `native-map`）是 `Draw` 尾段的勝負字樣：
  `勝　利`（`x=242`、`y=170`、倍率 3、54 像素、`BoundString` `243,187,400,238`）與 `按 Enter 繼續`（`x=250`、`y=236`、18 像素、
  `250,241,358,259`），墨跡外框 `243,187,400,259`。`g.msg` 是空字串，所以階段 0 的分類沒有 `+ttf-msg`。
- 階段 0 的 `draw_path` 是依 `Draw` 後狀態推定的近似分類：`native-map+ttf-msg` 2649 張全部不同；`fullscreen-native+ttf-msg`、
  `battle-normalized+ttf-msg`、`story-viewport+ttf-msg` 共 3114 張在 TTF 段之前就 return 或沒有短訊，全部相同。
- 竄改反向檢查（`work/r5-stage3-20261115/tamper`）：把第 515..516 次的 Rust 畫格在 (0,0) 改 1 個通道值（墨跡外框外），比對判 2 張違規、
  結束碼 1。
- 重跑：`try1` 與 `final` 兩次結果相同。chapter 段 Rust 的序列雜湊都是 `4c3effd3…2b9f811`（與階段 2 合併時的
  `work/r5-stage2d-merge-20261115/chapter` 相同）；城鎮與設施段 Go `dc4d417c…86210500`、Rust `5e606567…5e9dfd1d`，兩次相同。

### r5s：城鎮與設施整張比對

`facility` 段（同一次執行）。擷取點與 r5c 局部黃金相同：pump 13751（推進 60 Hz 虛擬時鐘）加 gap 828（戰後 `driveStory` 782、
`settleTown` 36、城鎮游標 5、酒店輸入 5；不推進時鐘），每次 `Clear` 後呼叫整個 `Draw`。

| 項目 | 結果 |
|---|---|
| 擷取數 | Go、Rust 都是 14579；分支 early 7323、spawn 24、tail 7232 |
| `checkpoints.jsonl` | 兩邊都是 R4 黃金 `1c846f57…`（gap 擷取的整個 `Draw` 沒有改變流程） |
| gap 擷取 | 828／828 張整張相同（相異畫面 584 張：戰後故事 539、城鎮 41、酒店 4）；其中 3 次有 TTF 繪字，都被設施畫面蓋住 |
| pump 擷取 | Go 13751 張全部與階段 0 整張黃金同一擷取點相同；Rust 11101 張相同，其餘 2650 張即 chapter 段的 TTF 差異（同一批雜湊對） |
| 整體 | 11929 張相同、2650 張不同，不同的像素全部在墨跡外框內（外框外 0、`BoundString` 外框外 0） |

依節點：pump 的城鎮 5、商店 2、酒店 2、整備 23、教會 1 與故事 25 張全部相同；設施畫面裡沒有 TTF 差異。指令環開合的 5 段各 7 個
Update（`closeRing`）沒有掛 gap：Go 的 `closeRing` 是共用函式，呼叫端是 6 個 `parityReplay` 方法，要逐字複製整條呼叫鏈；環開合幀的
原生整幀由 r5m、r5h 的局部黃金涵蓋。

### r5s：R5 標記清理

`grep -rn 'todo!("R5\|todo!("r5' remake-rs/crates/fd2-game/src` 剩 0 處（`main.rs` 的文件註解另改成「不再有 r5」）。

| 位置 | 原標記 | 處理 | 依據 |
|---|---|---|---|
| `present.rs` `acknowledge_present` 尾段 | `todo!("R5: main.go:9804..10188 …")` | 改成呼叫 `Game::draw_field`（`main.go:9799..10188` 的移植，改成 `pub(crate)`）畫到丟棄的 640×400 畫布，回 `PresentOwner::Map`：尾段的狀態改寫（原生整幀重建 `nativeMapVGA`、設施與對白的 `drawn`、`markActionOverlayDrawn` 等）與合成交錯，照 `Draw` 執行同一份程式 | 121 範圍表「`acknowledge_present` 剩下的 R5 分支：接上」 |
| `parity_replay` `ack_presents` | 呼叫 `acknowledge_present` | 照 Go `ackPresents`（`native_chapter_one_play_test.go:535`）在城鎮出發、有原生場景的攻擊演出、END 回收三處呼叫 `Game::draw`，畫到每次新建的暫存畫布 | Go 在這三處呼叫 `g.Draw`；改後第一章重播、兩種整張比對與六組局部黃金不變 |
| `modern_hd_battle_panel.rs` `draw_modern_battle_panel_ink` | `todo!("R5: … 需要外殼注入 TextMeasure")` | 改 `expect`：`face_for` 回 `Some` 時一定已注入量測器（同 r5f 對 `face_for`／`width` 的處理）；畫字的註解改標 R6（只有 HD 讀，`panel-ink-measure-only`） | r5f |
| `main.rs` `draw_deferred` 說明畫面 | `todo!("r5:player_shortcuts.go:drawPlayerHelp …")` | 改標 `r8`：開場與第一章沒有開說明畫面，`PORTING.json` 狀態本來就是 `r8` | 階段 0 覆蓋率 0 次；121 範圍表把說明畫面列在 R5 外殼，留給階段 4 接 F1 |
| `chapter_parity_replay_test.rs` `checkpoint` 與 `run_chapter_parity_replay` | `todo!("R5: chapter_parity_replay_test.go:1696 frame …")` 兩處 | 改標 `R8`：`FD2_PARITY_CAPTURE_FRAMES=1` 的 320×200 索引畫格變體是原版收據層（`verify_chapter_parity.py`）的輸入 | R5 的黃金畫格與第一章 Rust 重播都以 `FD2_PARITY_CAPTURE_FRAMES=0` 執行 |

`PORTING.json` 函式狀態不變（ported 684、r6 59、r8 1179），另記頂層 `r5_stage3_r5s`；`r5_stage1.ported_with_r5_todo_branch` 的 4 個函式
已沒有 R5 分支。

### r5s：KNOWN_DIFFERENCES

沒有新增。開場與第一章畫格用到的總表在 121「階段 3 結果」。

### r5s：共用檔改動

| 檔 | 改動 |
|---|---|
| `main.rs` | `draw_field` 改 `pub(crate)`；說明畫面 `todo!` 改標 r8；`draw` 的文件註解 |
| `present.rs` | 尾段 `todo!` 改呼叫 `draw_field`；模組文件 |
| `modern_hd_battle_panel.rs` | `todo!("R5…")` 改 `expect`、註解 R6 |
| `parity_replay/native_chapter_one_play_test.rs` | `Driver` 加 `r5s_frame_capture`；`pump` 在 `r5h_layer_capture` 之後呼叫它；`ack_presents` 三處改呼叫 `Game::draw` |
| `parity_replay/chapter_parity_replay_test.rs` | 建 `Driver` 時 `R5sFrameCapture::from_env()`；它打開時也 `pin_global_rand`；`ensure_postbattle_node` 開關 `gap_scope`；`end` 之後 `finish`；兩個 `todo!("R5…")` 改標 R8 |
| `parity_replay/rust_golden_r5c_layers_test.rs` | `observe_r5c_gap` 也轉給 `R5sFrameCapture` |
| `parity_replay/rust_golden_ttf_layers_test.rs` | `TtfLayerDraw`、`ttf_layer_draw_key` 改 `pub(crate)`（r5s 組 TTF 鍵用） |
| `parity_replay/rust_golden_frames_test.rs` | `DiffDump` 與 `FD2_GOLDEN_FRAMES_DUMP_DIFF` |
| `parity_replay/rust_golden_frames_opening_test.rs`、`rust_golden_r5p_layers_test.rs` | `Driver` 字面值補 `r5s_frame_capture: None` |
| `parity_replay.rs` | 掛新子模組、模組文件 |
| `tools/rust_r5_chapter_frames.sh` | `FD2_R5_DUMP_DIFF=1` 時掛入 Go 黃金並設 `FD2_GOLDEN_FRAMES_DUMP_DIFF` |
| `canvas.rs`、`Cargo.lock` | 沒有改 |

### r5s：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（字型掛入、`FD2_REQUIRE_ORIGINAL=1`） | fmt、clippy `-D warnings` 通過；378 passed、7 ignored；沒有「略過」 |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed |
| `tools/rust_parity_ch01.sh`（擷取關閉，`work/r5-stage3-20261115/r5s-parity`） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同；`verify_chapter_parity.py` 兩份結論相同 |
| `tools/rust_r5_opening_frames.sh`（`work/r5-stage3-20261115/opening-frames`） | 10372／10372 相同，沒有停點，序列雜湊 `eeed99ea…0be771` |
| `tools/rust_r5_stage3_verify.sh`（`work/r5-stage3-20261115/final`） | 上兩節；r5f 的 TTF 圖層黃金同時重跑，2651 張文字與外框相同 |
| 六組局部黃金（`rust_r5b_layers.sh`、`rust_r5h_layers.sh`、`rust_r5c_layers.sh`、`rust_r5_map_layers.sh`、`rust_r5_dialogue_layers.sh`、`rust_r5p_layers.sh`，兩側重跑，`work/r5-stage3-20261115/layers`） | 六組兩邊的 `checkpoints.jsonl` 都是 `1c846f57…`，序列雜湊兩邊相同且與階段 2 各組紀錄相同：r5b `64e96cad…`、r5h `c5e59e7b…`、r5c `4c5a3720…`（14579／14579）、r5m `bb359b4d…`、r5d `967a046c…`、r5p opening `40f0309d…`／chapter `75f45290…` |
| Go 新檔 | `gofmt -l` 無輸出、`go vet ./cmd/fd2` 通過；未設環境變數時 `t.Skip`；逐字複本 7 個函式與原檔逐字相同 |
| `Cargo.lock` | 沒有改動 |

## R5 階段 4：r5w（視窗、畫格呈現、輸入、說明畫面，2026-11-15）

代號 `r5w`，基準 `253f5f27`。計畫見 [121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)「階段 4 結果：r5w」。
音訊是同時進行的 `r5o`，不在本節。

### r5w：fd2-game 對外 API（最小公開）

`fd2-app` 只透過下列項目驅動遊戲；其餘欄位與函式維持 `pub(crate)`。

| 項目 | 位置 | 說明 |
|---|---|---|
| `fd2_game::PlayerRunner`、`RunnerStep` | `src/game/player_runner.rs`（Rust 新增） | 主迴圈 runner：`load`（Go `main()` 的 `loadGame` 到 `SetTPS`）、`update(&RawInputState)`、`draw(&mut Picture)`、`layout`、`ticks_per_second`（`60 × appliedPlayerSpeed`）、`take_fullscreen_request`、`load_error`、`game_frame`／`progress`（診斷） |
| `RawInputState`、`EbitenInputState` | `src/game/support.rs` | 輸入介面（下節）；`TickInput`、`Key`、`Picture` 本來就是 `pub` |
| `Key::ALL` | 同上 | 33 個鍵的清單 |
| `TickInput` 新欄位 | 同上 | `other_just_pressed`、`just_pressed_touches`、`touches`、`cursor`、`mouse_left_held`／`_just_pressed`／`_just_released`、`input_chars`；`any_just_pressed` 含 `other_just_pressed` |

`PlayerRunner::update` 照 Go `modernHDPresentation.Update`（`modern_hd_presentation.go:35`）的忠實模式子集：`inpututil` 推進一幀 →
虛擬時鐘推進一幀 → `syncPlayerClockSpeedAt` → `Game.Update` → `syncPlayerClockSpeedAt` → 依 `effectivePlayerSpeed` 更新 TPS。工具列、
速度選單、海報與數值編輯器在 R6：runner 以 `toolbar == false` 的形狀執行（`toolbarOffset`／`posterOffset` 都是 0，`Layout` 640×400，
`Draw` 直接 `Game.Draw`）；數值編輯器已開啟、HD 呈現、F10 海報要求時停在 `todo!("r6:…")`。`applyPackagedPlayerDefaults` 在
`fd2-app` 的 `bin/fd2.rs`：`FD2_CAMPAIGN` 完全沒有設定時，以同一個執行檔補上 `canonical` 重新啟動（工作區禁用 `unsafe`，不能改
行程內的環境變數）。

### r5w：輸入層

兩層，之後加手把與自訂綁定只改 `fd2-app`（使用者 2026-11-16）：

1. `fd2-app/src/input.rs`：實體輸入（`PhysicalSnapshot`：Bevy 按住中的 `KeyCode`、滑鼠左鍵、游標、觸控點、輸入文字，視窗實體像素）
   經對應表 `Bindings`（`PhysicalInput → Key`，預設 `Bindings::ebiten()` 是 Ebiten 鍵名的一對一對應）換成 `RawInputState`
   （邏輯鍵、沒有對應的鍵、Ebiten 邏輯座標的觸控與游標、文字）。手把之後加成 `PhysicalInput` 的新變體。
2. `fd2-game` 的 `EbitenInputState::update(&RawInputState) -> TickInput`：Ebiten v2.6.6 `inpututil` 的每幀狀態（每次 `Update` 前一次），
   持續時間、剛按下、剛放開、虛擬鍵 `Alt`（左右任一）、觸控與滑鼠左鍵的持續時間。同一顯示幀跑多次 `Update` 時每次傳同一份
   `RawInputState`（Ebiten `internal/ui/context.go:136`）。

座標：滑鼠與觸控照 Ebiten `clientPositionToLogicalPosition` 的 `(x - ox) / s`，再 `int()` 向零截斷；`s`、`ox`、`oy` 是外殼實際顯示的
整數倍位置。

Go 實際讀的輸入（`cmd/fd2` 非測試檔逐一 grep）與 Rust 的對應：

| Go | 讀的地方 | Rust |
|---|---|---|
| `inpututil.IsKeyJustPressed(k)`（Escape 46、方向鍵各 20～24、Enter 11、Space 10、Backspace 5、Tab 2、F1～F12、Home、Numpad5、Z，另有迴圈變數 2 處） | `main.go`、`title.go`、`native_shop_ui.go`、`native_hotel_ui.go`、`native_town_secret_input.go`、`action_overlay_runtime.go` | `TickInput::is_just_pressed`（`pressed`） |
| `ebiten.IsKeyPressed`（`KeyAlt`／`KeyAltLeft`／`KeyAltRight` Alt+Enter、`KeyControl`／`KeyShift` 修飾鍵、秘密商店的修飾鍵） | `main.go`、`native_town_secret_input.go` | `is_pressed`（`held`）；`Alt` 由 `EbitenInputState` 從左右算出 |
| `inpututil.KeyPressDuration(k)`（`keyRepeat`，方向鍵與 WASD） | `main.go:9317` | `key_press_duration` |
| `inpututil.AppendJustPressedKeys(nil)` 非空（8 處「任意鍵」） | `main.go` 等 | `any_just_pressed`：`pressed` 或 `other_just_pressed`（`Key` 沒列出的鍵，例如 Q） |
| `inpututil.AppendJustPressedTouchIDs` ＋ `TouchPosition`（點格移動游標） | `main.go:9095` | `just_pressed_touches`，經 `player_touch_coordinates`（`player_toolbar.go:26`，本輪移植） |
| `AppendJustReleasedKeys`、`IsMouseButtonJustPressed/JustReleased(Left)` | `input_audit_trace.go:24`（除錯觀測器） | `released`、`mouse_left_just_pressed`／`_just_released`；觀測器本體已移植（`input_audit_trace.rs`，讀 `TickInput::physical()`；`Key` 沒列出的鍵放開時外殼不回報，不會出現在 `released_keys`） |
| `CursorPosition`、`IsMouseButtonPressed/JustPressed(Left)`、`AppendTouchIDs`＋`TouchPosition`、`AppendInputChars`、`IsKeyPressed(KeyShift)` | 工具列、海報、速度選單、數值編輯器（`player_toolbar.go`、`player_poster_controls.go`、`player_speed_controls.go`、`player_balance.go`） | `cursor`、`mouse_left_held`、`mouse_left_just_pressed`、`touches`、`input_chars`：資料已接到 `TickInput`，消費端在 R6 |
| 滾輪、手把 | Go 沒有讀 | 沒有接；遊戲內滑鼠語意與手把等 Go 版定案後再移植（使用者 2026-11-16） |

鍵盤實體對應（`input.rs` 的 `EBITEN_KEYS`）：`KeyA/D/S/W/Z`、`AltLeft`、`AltRight`、`ControlLeft/Right → Control`、
`ShiftLeft/Right → Shift`、四個方向鍵、`Backspace`、`Enter`、`Escape`、`Space`、`Tab`、`Home`、`Numpad5`、`F1`～`F12`；其餘
`KeyCode`（含 `NumpadEnter`，Ebiten 的 `KeyNumpadEnter` 與 `KeyEnter` 不同）是 `other_keys`。

### r5w：主迴圈與畫格呈現

- 每個顯示幀照 Ebiten `updateFrameImpl`：讀一次實體輸入；`Update` 次數由 `fd2-app/src/clock.rs`（Ebiten `internal/clock/clock.go`
  `calcCountFromTPS` 的移植，含「第一次 Draw 前至少 Update 一次」）依 `PlayerRunner::ticks_per_second` 算出；之後每幀把全新的
  640×400 畫布交給 `PlayerRunner::draw`（Ebiten 預設每幀清畫面），`Update` 次數為 0 時也畫。Go 沒有改 TPS 以外的主迴圈設定
  （`main.go:13493`、`modern_hd_presentation.go:83` 的 `SetTPS(60 * speed)`）。
- 呈現（`fd2-app/src/video.rs`）：CPU 畫格的預乘 RGB 照抄、alpha 改 255，上傳成 `Rgba8UnormSrgb` 貼圖（最近鄰）；倍率
  `max(1, min(w/640, h/400))`、置中，餘下黑邊（`ClearColor` 黑）。視窗初始 1280×800、可調整大小，Alt+Enter 切換無邊框全螢幕。

### r5w：說明畫面

- `drawPlayerHelp`（`player_shortcuts.go:330`）移植到 `src/game/player_shortcuts.rs`；`Draw` 的 defer 在 `help_visible` 時呼叫
  （`main.rs` 的 `draw_deferred`，原本 `todo!("r8:…drawPlayerHelp")`）。F1 開關與 Esc 關閉（`main.go:8406`..`8414`）在 R4 已移植。
- Go 沒有畫說明畫面的測試（`player_shortcuts_test.go` 的 4 個測試都是主題切換，R6）。Rust 加 2 項：無字型時只畫面板，逐像素
  等於 Ebiten 實測的 source-over（`(8,18,44,242)` 疊在不透明底）；有字型時 12 行字只畫在面板內、每行寬度不超過 524。

### r5w：其他移植

| Go | Rust | 測試 |
|---|---|---|
| `player_battle_speed.go:13` `battleAnimationActive`、`:25` `effectivePlayerSpeed`、`:35` `syncPlayerClockSpeedAt` | `player_battle_speed.rs` | Go `player_battle_speed_test.go:9`、`:57`、`:94` 三項移植 |
| `player_game_clock.go:35` `setPlayerSpeedAt` | `player_game_clock.rs`（只給上列測試用；F8 仍是 `r8`） | 同上 |
| `player_toolbar.go:26` `playerTouchCoordinates` | `player_toolbar.rs`（新子模組，工具列其餘在 R6） | Go `player_toolbar_floating_test.go:54`..`68` 的觸控表、`player_poster_test.go:176`..`191` 的海報位移與選單阻擋 |
| `main.go:9095`..`9125` 觸控移動游標 | `main.rs` `update_frame`（原本是註解「R5 接上」） | 由外殼腳本驅動（下節） |

`PORTING.json` 以 `tools/rust_r5_mark_ported.py --stage4`（新旗標：也接受 `r8`，Go 檔沒有 Rust 子模組時補上路徑）把上列 6 個函式改
`ported`，紀錄在頂層 `r5_stage4_r5w`。

### r5w：KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `window-integer-scale-letterbox` | Go 的視窗倍率可為小數（Ebiten `screenScaleAndOffsets` 取 `min(w/640, h/400)`，非整數倍時用 screen shader 混色，`ebiten_screen_filter.go:52`）；Rust 只用整數倍、留黑邊（121 定案）；視窗小於 640×400 時倍率 1、超出部分裁掉 | 只在視窗不是 640×400 整數倍時看得出來；觸控座標依實際顯示的位置換算 |
| `player-toolbar-redesigned` | Go 的浮動工具列在 `modernHDPresentation`；Rust 在 `player_toolbar.rs` 重新排過（2026-11-29 加「能力」鈕與速度選單），按鈕位置與 Go 不同，功能依 119「R6 工具列設定入口」的定案：F2～F11 的功能移到工具列，只保留 F5／F9 | 點選座標與 Go 不同；工具列展開時同樣擋掉 y<24 的觸控 |
| `bevy-keycode-universe` | `other_keys` 依 Bevy `KeyCode` 判斷，Ebiten 與 Bevy 的鍵集合在罕用鍵（多媒體鍵、`Fn` 等）不一致 | 只影響「任意鍵」對罕用鍵的反應 |
| `packaged-defaults-reexec` | Go 以 `os.Setenv` 補 `FD2_CAMPAIGN`；Rust 外殼補上後重新啟動自己 | 多一個父行程 |

### r5w：外殼驗證（`tools/rust_r5_app_frames.sh`）

每份腳本（`tools/rust_r5_app_scripts/*.json`，格式見 `fd2-app/src/script.rs`）跑兩個驅動端：無畫面的 `fd2_frames`（只用
`fd2-game` 的 `PlayerRunner`，腳本的邏輯鍵直接組 `RawInputState`）與 Bevy 外殼 `fd2`（Xvfb＋Mesa llvmpipe；按鍵與觸控寫成 Bevy 的
`KeyboardInput`／`TouchInput` 訊息，經 Bevy 輸入系統、`Bindings` 與 `EbitenInputState`）。`tools/rust_r5_app_frames_compare.py` 核對：

1. 驅動一致：兩邊每個顯示幀的紀錄（`Update` 次數、CPU 畫格 RGBA SHA-256、`g.frame`、標題階段、節點）逐行相同。
2. 外殼截圖：Bevy 截取的視窗 PNG 以工具內的 PNG 解碼器讀回，與同一幀 CPU 畫格（外殼另存 `shots/<名稱>.rgba`）依視窗大小獨立算出的
   整數倍最近鄰放大、置中、黑邊逐像素比對；外殼自己也在截圖當下比一次（`shots.jsonl`）。不遮蔽像素。

腳本模式下截圖期間不前進遊戲、不重畫（視窗持續顯示同一張畫格），垂直同步關閉、視窗沒有焦點也連續更新；這些只影響跑完腳本的時間，
不影響每個顯示幀的 `Update` 次數與畫格。

| 腳本 | 視窗 | 內容 | 顯示幀 | 相異畫格 | 序列雜湊（兩邊相同） | 截圖 |
|---|---|---|---|---|---|---|
| `opening-ch01-1280x800` | 1280×800（倍率 2） | 開場動畫 300 幀、標題選單、START、序章（每幀 8 次 `Update`、每 2 幀按 Enter）、第 1912 幀進入 `battle_ch01`、方向鍵移動游標、F1 說明開關、觸控點格 | 2319（`g.frame` 12293） | 1507 | `6f981065…bb8d430` | 8 張全部相同 |
| `letterbox-1500x850` | 1500×850（倍率 2，左右 110、上下 25 黑邊） | 開場動畫（每幀 1～4 次 `Update`）、標題上的 F1 說明開關、黑邊上的觸控 | 433 | 257 | `1841c0e3…18b09431` | 5 張全部相同 |

- 截圖：`title-cutscene`、`title-menu`、`story`、`battle-start`、`battle-cursor`、`help-battle`、`help-closed`、`touch`；
  `lb-cutscene-start`、`lb-cutscene-x3`、`lb-help-title`、`lb-help-closed`、`lb-cutscene-late`，每張不同像素 0。
- 截取的格式是 llvmpipe 的交換鏈格式，外殼依 `TextureFormat` 轉成 RGBA 再比；PNG 由 Bevy `save_to_disk` 寫出。
- 竄改反向檢查（`work/r5-stage4-r5w-20261115/tamper`）：無畫面紀錄第 100 行的 `updates` 改 2，比對報第 99 幀不同；`touch.rgba` 改 1 個位元組，
  該張截圖報 4 個不同像素（1 個邏輯像素的 2×2）。兩者 `ok` 都是 false。
- 觸控點格（`main.go:9095`）照 Go 逐行移植，游標與鏡頭有動，但目標格是否與 Go 相同沒有 Go 黃金可比（第一章受控重播沒有觸控）。
- 腳本進入 `battle_ch01` 之後不按 Enter：選中單位後的指令環、物品面板等分支多為 `todo!("R8…")`（探查時按 Enter 停在
  `prepareNativeItemPanel`）。

### r5w：共用檔改動

| 檔 | 改動 |
|---|---|
| `support.rs` | `TickInput` 加 7 個欄位、`any_just_pressed` 含其他鍵；新增 `Key::ALL`、`RawInputState`、`EbitenInputState` 與測試子模組 |
| `main.rs` | `update_frame` 接上觸控移動游標；`draw_deferred` 的說明畫面 `todo!` 改呼叫 `draw_player_help` |
| `game.rs`、`lib.rs` | 掛 `player_runner`、`player_shortcuts`、`player_toolbar` 子模組；公開 `PlayerRunner`、`RunnerStep` |
| `player_battle_speed.rs`、`player_game_clock.rs` | 上表的速度函式與測試 |
| `fd2-app` | `Cargo.toml` 加 `fd2-game` 與 `sha2`（`=0.10.9`）；`lib.rs` 掛 `clock`、`input`、`script`、`shell`、`video`；新增 `bin/fd2.rs`、`bin/fd2_frames.rs`。R0 探針沒有動 |
| `Cargo.lock` | 只多出 `fd2-app` 依賴清單的 `fd2-game`、`sha2` 兩行，沒有改版本、沒有新增套件 |
| `tools/rust_r5_mark_ported.py` | 加 `--stage4` 旗標（預設行為不變） |
| `canvas.rs`、`present.rs`、`parity_replay` | 沒有改 |

### r5w：驗證

| 檢查 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（字型掛入、`FD2_REQUIRE_ORIGINAL=1`） | fmt、clippy `-D warnings` 通過；390 passed、7 ignored（新增 12 項）；沒有「略過」 |
| `fd2-app` | `cargo clippy -p fd2-app --all-targets -D warnings` 通過；單元測試 9 passed（倍率與置中、座標截斷、預期畫面、鍵盤對應、腳本解析、TPS 時鐘） |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed |
| `tools/rust_parity_ch01.sh`（擷取關閉） | `checkpoints.jsonl` `1c846f57…`、`FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…`，與 Go 黃金逐位元組相同 |
| `tools/rust_r5_opening_frames.sh` | 10372／10372 相同，序列雜湊 `eeed99ea…0be771` |
| `tools/rust_r5_app_frames.sh` | 上節，兩次執行結果相同 |
| `tools/rust_r5_mark_ported.py --stage4` | 重跑不改 `PORTING.json`（SHA-256 相同） |

## R5 階段 4：r5o（音訊，2026-11-15）

代號 `r5o`，基準 `253f5f27`。`fd2-app` 解碼 BGM 與音效，依 `AudioVoice` 以 Bevy 播放，並與 Go 逐樣本比對。命令：
`FD2_DATA_ROOT=<主工作區> tools/rust_r5o_audio_pcm.sh work/r5-stage4-r5o-20261115/final`；輸出在主工作區，不進版控
（`.s16` 比對完刪除，留 jsonl 與摘要）。

### r5o：fd2-game 對外介面

| 項目 | 位置 | 說明 |
|---|---|---|
| `AudioVoice::serial` | `support.rs` | 共用變更：建立請求時由 `next_voice_serial()` 配發，從 1 遞增，不進存檔與檢查點。Go 以 `*audio.Player` 指標分辨「同一個播放器」與「同內容的新播放器」（停掉同一首再重播、同一音效連播），外殼以序號做同樣的分辨。`Default` 的 0 只出現在測試替身 |
| `next_voice_serial()`、`VoiceSlot` | `support.rs` | 新增公開項；`VoiceSlot` 是 `Bgm`／`TitleAni1`／`NativePhysical`／`Sfx` |
| `Game::audio_voices_mut()` | `audio.rs` | 新增公開方法：依 BGM、標題 ANI #1、物理演出、疊播音效的順序列出播放請求的可變參照 |
| `new_pcm_voice`、`play_bgm_count` | `audio.rs` | 建立 `AudioVoice` 時配發序號 |

`Game` 不是 `Send`／`Sync`（`Box<dyn FnMut + Send>` 欄位、借用 `&dyn Fn` 的 `FrameInput`、`mpsc::Receiver` 等），不能當 Bevy
資源；`fd2-app` 以 `App::insert_non_send` 放入，系統用 `NonSendMut` 取得。新測試 `audio_voices_mut_lists_slots_in_order_with_fresh_serials`。

### r5o：fd2-app 的解碼與播放（`fd2-app/src/audio.rs`）

- 依賴：`fd2-game`、`lewton =0.10.2`、`rodio =0.22.2`（`default-features = false`，feature 照 bevy_audio 已啟用的 playback、tracing、
  lewton）、`sha2 =0.10.9`。`Cargo.lock` 只在 `fd2-app` 多出這四條依賴邊，沒有改版本，沒有新增套件。
- 解碼（`open_stream`／`decode_pcm`）：輸出 44.1 kHz、雙聲道、`i16` 交錯，與 Go 相同。OGG 以 lewton 逐封包解成浮點；WAV 用
  本模組的 RIFF 解析，檢查與錯誤訊息照 Ebiten `audio/wav`，8 位元照 `convert.Stereo16` 轉成 `int16(b*0x101-32768)`。取樣率不是
  44.1 kHz 時以 rodio `SampleRateConverter` 在浮點轉換，再照 Ebiten 夾到 ±1、乘 32767、向零取整；單聲道複製成雙聲道。
  採串流解碼，BGM 不必整首先解完。
- 播放（`VoiceSync`、`Fd2AudioPlugin<H>`）：每幀讀 `audio_voices_mut`。新序號建一個 `AudioPlayer<Fd2Sound>` 實體，BGM `looping`
  用 `PlaybackSettings::LOOP`，其餘用 `ONCE`。不在清單、`closed` 或 `playing == false` 的序號停止並 despawn。一次性播放的
  sink `empty()` 時把 `playing` 設回 `false`，由 `fd2-game` 的 `step_sfx_voices` 回收。`Fd2Sound` 的 `Decodable` 把 `i16` 除以
  32768 交給 rodio（2 的冪次，不損失精度）。同步系統排在 `PostUpdate` 的 `TransformSystems::Propagate` 之前；Bevy 的播放系統
  在其後，所以同一幀就建立 sink。
- 音量與靜音：Go 沒有呼叫 `SetVolume`，音量一律 1.0。`FD2_MUTE`、截圖模式、系統設定的音樂／音效開關由 `fd2-game` 在建立請求時
  判斷，與 Go 相同，外殼不再判斷。
- 解碼失敗：外殼不播放，並把 `playing` 設成 `false`。Go 的 BGM 解不開就不換曲，音效庫解不開就整批拒收；`audio-decode-deferred`
  不變。
- 接線：`H` 是提供播放請求的 non-send 資源，`fd2_game::Game` 已實作 `GameAudioHost`。主迴圈只要 `insert_non_send(game)`、
  加 `Fd2AudioPlugin::<Game>`，並讓 `fd2-game` 的 `Update` 排在 `PostUpdate` 之前。

### r5o：Go／Rust 逐樣本比對

Go 端新增只輸出資料的 `remake/cmd/fd2-r5-audio-pcm`（既有 Go 檔與 `go.mod` 沒改），照 `cmd/fd2` 的路徑解碼：OGG 用
`vorbis.DecodeWithSampleRate(44100, …)`＋`io.ReadAll`，WAV 用 `wav.DecodeWithSampleRate`；另外輸出不重取樣的中間層
（`DecodeWithoutResampling`）。跑兩次，`go-pcm.jsonl` 相同（`441e3463…`）。範圍是 `music_catalog.json` 的 15 曲 × FM／MT-32
共 30 個 BGM（192 kHz 立體聲）、分離素材包 `sfx/` 全部 100 個 OGG（11025 Hz 單聲道），以及 `assets/sfx/` 全部 97 個 WAV
（8 位元 11025 Hz 單聲道；Go 只載入其中的 `battle_48_00`、`battle_64_00`）。Rust 端 `fd2-app` 的 `r5o_audio_pcm` 逐檔比對：

| 階段 | Rust | 對照的 Go |
|---|---|---|
| `final` | 正式播放路徑 `decode_pcm` | `DecodeWithSampleRate`＋`ReadAll` |
| `native` | lewton 浮點 → Ebiten 取整 → 單聲道複製（WAV 是整數樣本） | `DecodeWithoutResampling` |
| `ebiten_on_go_native` | 診斷：Ebiten `convert.Resampling` 的 Rust 移植，輸入 Go 的 `native` | `final` |
| `ebiten_on_rust_native` | 診斷：同一個移植，輸入 Rust 的 `native` | `final` |
| `*_head` | 同上，只取重取樣窗完全落在兩邊都有樣本的前段 | `final` 前段 |

結果（`compare/summary.json` `3c17e711…`，兩次執行相同；差值以 16 位元樣本計）：

| 類別 | 階段 | 整檔相同 | 長度相同 | Rust−Go 幀數 | 不同樣本／比較樣本 | 最大差 | RMS |
|---|---|---|---|---|---|---|---|
| BGM 30 | `final` | 0 | 1 | −4395..0 | 94809036／153587278 | 865 | 6.84 |
| | `native` | 0 | 1 | −994..0 | 562438／668679084，全為 ±1 | 1 | 0.029 |
| | `ebiten_on_go_native` | 30 | 30 | 0 | 0 | 0 | 0 |
| | `ebiten_on_rust_native_head` | 0 | 30 | 0 | 219621／153587086 | 2 | 0.038 |
| SFX OGG 100 | `final` | 0 | 0 | −3..1017 | 3843508／5173090 | 6912 | 453.4 |
| | `native` | 0 | 13 | 0..255 | 842／1293292，全為 ±1 | 1 | 0.026 |
| | `ebiten_on_go_native` | 100 | 100 | 0 | 0 | 0 | 0 |
| | `ebiten_on_rust_native` | 19 | 100 | 0 | 5652／5173168，全為 ±1 | 1 | 0.033 |
| WAV 97 | `final` | 0 | 0 | −3 | 3353908／4573194 | 7509 | 477.0 |
| | `native` | 97 | 97 | 0 | 0 | 0 | 0 |
| | `ebiten_on_go_native`、`ebiten_on_rust_native` | 97 | 97 | 0 | 0 | 0 | 0 |

差異來源逐項分開：

| 來源 | 證據 | 影響 |
|---|---|---|
| 重取樣器 | Ebiten 是 ±8 個來源樣本的加窗 sinc（`fastCos01` 查表），rodio 是相鄰兩點線性內插。Ebiten 移植版輸入 Go `native` 時 227 檔全部逐位元組相同；WAV 的 `native` 本來就相同，換成移植版後 97 檔全部相同 | `final` 的差異幾乎全部來自這裡：11025 Hz 音效 RMS 約 450、最大 7509；192 kHz BGM RMS 6.8 |
| 取整順序 | Go 先把解碼浮點轉 16 位元，重取樣時除以 32767，算完再轉一次；Rust 在浮點重取樣後只轉一次 | 含在上一列；移植版照 Go 的順序 |
| 解碼器浮點 | lewton 與 `jfreymuth/vorbis` 的浮點運算不同，轉 16 位元時約 0.07～0.08% 的樣本差 1（BGM 562438／668679084、SFX 842／1293292），沒有更大的差 | 移植版重取樣後，BGM 前段最大差 2、RMS 0.038；SFX 100 檔中 19 檔整檔相同 |
| BGM 結尾 | 這批 BGM 的頁 granule 與實際解出的樣本數不一致：FDMUS_014 MT-32 以外的 29 曲都有，兩個解碼器解完的樣本都比最後 granule 少（lewton 最多少 19139 幀）。Ebiten 解碼時的 `Seek(0)` 讓 oggvorbis 從 0 自行計數，沒有超過最後 granule，所以保留最後一個封包的全部樣本；lewton 每頁把計數對齊到頁 granule，再把最後一個封包截到最後 granule，因此比 Go 少 0..994 個來源幀（約 0～5 ms） | 結尾最後幾 ms |
| BGM 長度補零 | Go 的 `Resampling` 以最後 granule 定長度，解出的樣本不夠時補零：27 曲結尾多 1472..18752 個來源幀（約 8～98 ms）的靜音，BGM 以 `NewInfiniteLoop` 循環時每圈都有這段靜音；Rust 的長度是實際解出的樣本數 | Go 的循環點有最多約 98 ms 的空白，Rust 沒有 |
| SFX 結尾 | 音效只有一頁，lewton 沒有頁 granule 可對齊，不截最後一個封包；Go 從 0 計數，截到最後 granule | Rust 多 0..255 個來源幀（13 檔相同），輸出多 −3..1017 幀 |
| rodio 結尾 | `SampleRateConverter` 在最後少輸出 3 幀 | WAV 全部與 13 個 SFX 少 3 幀 |

以上只是位元層級的量化；人耳聽辨沒有做。

### r5o：播放驗證

`r5o_audio_play`（`play/r5o-audio-play.json`，`status=passed`）：Bevy `MinimalPlugins`＋`AssetPlugin`＋`AudioPlugin`＋
`Fd2AudioPlugin`，容器的 ALSA null 裝置，以腳本改 `AudioVoice`：

| 步驟 | 觀察 |
|---|---|
| BGM FDMUS_018（循環） | 序號 1 建 1 個 sink，位置前進 |
| 換 FDMUS_004 | 停 1、開 2，始終 1 個 sink |
| 三個音效（#77 sub2、#77 sub1、WAV `battle_48_00`） | 開 3、4、5；sink 播完後回報 `finished`、`playing=false`，腳本照 `step_sfx_voices` 回收 |
| 停止 BGM | 停 2，沒有播放器 |
| 停止後重播同一首（內容相同、序號 6） | 新 sink 從頭播 |
| 再停止 | 沒有播放器 |

五個音檔交給 sink 的樣本（`Fd2Sound::decoder()` 乘回 32768）與 `decode_pcm` 逐樣本相同：樣本數與 SHA-256 都相同，全為整數。
null 裝置消耗樣本比實際時間快（20 幀內 BGM 位置到 8.5 秒），所以這裡不驗證播放速度與時序；人耳聽辨列為未驗。

### r5o：需要使用者決定

逐樣本與 Go 不同。以下三案擇一；目前程式是 A，沒有照 Go 改：

| 案 | 內容 | 與 Go 的差 |
|---|---|---|
| A | 維持 lewton＋rodio 線性重取樣，差異登記成 KNOWN_DIFFERENCES（建議名稱 `audio-resampler-rodio-linear`、`audio-vorbis-decoder-lewton`、`audio-ogg-tail-granule`） | 上表 `final` |
| B | 把診斷用的 Ebiten `convert.Resampling` 移植（約 120 行；輸入相同時 227 檔逐位元組相同）改成正式路徑，並照 Go 的取整順序、以最後 granule 定長度補零、音效截到 granule、BGM 保留最後一個封包 | WAV 全同；OGG 只剩解碼器的 ±1，需要具名例外（例如 `audio-vorbis-decoder-lewton`） |
| C | B 再加上移植 Go 的 `jfreymuth/vorbis` 解碼器（約 2000 行） | 可能逐位元組相同，但要另外驗證浮點運算順序；工作量大 |

另一個獨立的問題：Go 的 BGM 循環點有最多約 98 ms 的靜音（補零）。B、C 案照 Go 會保留，A 案沒有。

### r5o：共用檔改動

| 檔案 | 改動 |
|---|---|
| `fd2-game/src/game/support.rs` | `AudioVoice::serial`、`next_voice_serial`、`VoiceSlot` |
| `fd2-game/src/game/audio.rs` | 建立請求時配發序號；`audio_voices_mut` |
| `fd2-game/src/game/audio/audio_test.rs` | 新測試 1 個 |
| `fd2-app/Cargo.toml`、`src/lib.rs` | 四條依賴、`pub mod audio` |
| `Cargo.lock` | `fd2-app` 多四條依賴邊 |

### r5o：驗證

見 [`docs/goal/121`](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)「階段 4 結果：r5o」。

## R5 階段 4：r5v（音訊 C 案：照 Go 移植解碼鏈，2026-11-21）

代號 `r5v`，基準 `3d96186e`。使用者 2026-11-16 定案音訊採 C 案（[121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)
「階段 4 使用者定案」）：Ebiten 的重取樣與 Go 實際用的 vorbis 解碼器都照 Go 移植成正式路徑，目標與 Go 逐樣本相同；BGM 循環點的
靜音照 Go 保留。r5o 的 lewton＋rodio 路徑（A 案）已移除。命令：
`FD2_DATA_ROOT=<主工作區> FD2_GOCACHE=… FD2_RUST_BUILD=… FD2_RUST_TARGET=… tools/rust_r5o_audio_pcm.sh <輸出目錄>`
（腳本與 `r5o_audio_pcm` 沿用 r5o 的名稱，內容改成比對 C 案；r5o 一節的數字是 A 案當時的紀錄）。

### r5v：模組（`fd2-app`，`rust-port-no-go-stdlib` 的具名例外）

| 模組 | Go 來源 | 授權 | 內容 |
|---|---|---|---|
| `go_vorbis`（含 `codebook`、`floor`、`residue`、`imdct`、`inverse_db_table`） | `github.com/jfreymuth/vorbis` v1.0.2 | MIT，原檔 `third_party/jfreymuth-vorbis-v1.0.2-LICENSE` | 標頭、codebook／Huffman、floor0／floor1、殘差、IMDCT、視窗與重疊相加 |
| `go_oggvorbis` | `github.com/jfreymuth/oggvorbis` v1.0.5 | MIT，`third_party/jfreymuth-oggvorbis-v1.0.5-LICENSE` | Ogg 頁與封包、CRC、`LastPosition`、`SeekPageBefore`、`Reader`（`Read`、`SetPosition`、結尾截斷）、`ReadAll`／`GetFormat`／`GetLength` |
| `go_ebiten_audio` | Ebiten v2.6.6 `audio/vorbis`、`audio/wav`、`audio/internal/convert` | Apache 2.0，全文 `third_party/ebiten-v2.6.6-LICENSE` | `decoded`（含先讀 65536 位元組再 `Seek(0)`）、`f32Reader`、`Stereo16`、`Resampling`（加窗 sinc，cos 查表）、WAV 標頭與 `stream` |
| `go_io` | Go `io.Reader`／`io.Seeker` 契約、`bytes.Reader`、`io.ReadFull`／`ReadAtLeast` | — | 解碼鏈依 `(n, err)` 同時回傳的契約決定停止、補零與重新定位，不是標準函式庫移植 |

運算照 Go：無號整數環繞、Go 對 32 位元以上位移得 0（`shl32`）、`f32` 運算順序逐項照寫（Go 在 amd64 `GOAMD64=v1` 不合併乘加）、
IMDCT／視窗／重取樣的三角函數用 `fd2_formats::go_math`（Go `math.Sin`／`Cos`）、amd64 的浮點轉整數（`go_float_to_i16`）。
照 Go 保留的非規格行為：殘差型別 2 只看第一個聲道的 `doNotDecode`、`init` 以值數切 `-offset`、floor0 的 `q = 1 / 4`（整數 0）。

`Cargo.lock`：`fd2-app` 拿掉 `lewton`、`rodio` 兩條依賴邊，多出 `fd2-formats`（workspace crate）一條；沒有改版本、沒有新增套件。
Bevy 播放用的 rodio 型別經 `bevy::audio` 取得。

### r5v：已知的移植限制

| 項目 | 內容 | 影響 |
|---|---|---|
| `lookup1Values` | Go `math.Pow` 在 amd64 經組語 `Exp`／`Log`，dim ≥ 3 的完全次方比整數根少 1（例如 27、dim 3 得 2）；glibc 的 `powf` 得整數根，第一次比對 13546 筆中 108 筆不同 | 改成整數根加 231 組 Go 例外表（產生 Go 黃金的主機窮舉 dim 1..24、`r^dim ≤ 2^24` 的完全次方 ±1 取得），不依賴平台數學函式庫；Go 工具的 dim 1..16 × entries 1..65536 表雜湊與整數次方逐筆值全部相同 |
| floor0 | `math.Exp`、`math.Atan` 用 Rust 的 `f64::exp`、`atan`，末位可能與 Go 不同 | 素材只用 floor1（比對工具記錄 floor 型別），floor0 沒有逐樣本驗證 |
| floor1 排序 | Go `sort.Sort` 不穩定，Rust 用穩定排序 | 只在 X 座標重複時可能不同；Vorbis I 要求互不相同 |
| 取樣率 0 | Go 的 `Resampling.Length()` 是 `int64(+Inf)`，讀取時中止 | Rust 建立串流時回報 `sample rate is zero` |
| 損壞輸入的 panic | Go 解碼器遇到越界會 panic，Rust 照樣中止 | 與 Go 相同；素材由比對工具全部解過 |

### r5v：測試

Go 測試逐條移植：`jfreymuth/vorbis` 的 `TestDecode`（原本讀 gob 封包，改從同一段音訊的 `test.ogg` 拆封包，參考輸出 `test.raw`
相同）、`TestIMDCT`（Go 用未設種子的亂數，改成固定序列）；`jfreymuth/oggvorbis` 的 `TestRead`（可定位與不可定位）、`TestFormat`、
`TestLength`、`TestLengthForUnexpectedEof`、`TestSeek`、`TestEmpty`；Ebiten 的 `TestResampling`、`TestFloat32Reader`、`TestMono`、
`TestTooShort`、`TestNonSeeker`。測試檔複本在 `fd2-app/third_party/testdata/`（`.gitignore` 對 `*.ogg` 加了這個目錄的例外），
驅動腳本以 `cmp` 核對與 Go 模組快取的原檔相同。Rust 新增：位元讀取、位移語意、`float32Unpack`、標頭錯誤文字、CRC 錯誤、
讀取大小不影響樣本、`Seek(0)` 後第二圈相同、WAV 標頭錯誤文字、串流與整檔解碼相同。

### r5v：驗證（2026-11-21）

`FD2_DATA_ROOT=<主工作區> FD2_GOCACHE=<主工作區>/work/gocache-r5v FD2_RUST_TARGET=target-r5v tools/rust_r5o_audio_pcm.sh work/r5v-20261121/run2`：

| 檢查 | 結果 |
|---|---|
| Go 兩次相同 | `go-pcm.jsonl` `441e3463…`（與 r5o 相同）、`loop.jsonl` `97c945a6…`、`lookup1.json` `52348373…` |
| 逐樣本比對（`final`、`native`、`resample_on_go_native`） | BGM 30、音效 OGG 100、WAV 97 檔全部整檔相同、長度相同，不同樣本 0；`summary.json` `5a1e62c3…`，結論 `identical` |
| BGM 循環兩圈 | 30／30 與 Go `audio.NewInfiniteLoop` 相同（含循環點的靜音） |
| `lookup1Values` | 表相同；整數次方 13546 筆不同 0 筆（第一次執行 `run1` 是 108 筆，見上表） |
| floor 型別 | 全部 floor1（160 個），floor0 0 |
| `fd2-app` | fmt、clippy `-D warnings` 通過；單元測試 47 passed |
| 播放驗證 `r5o_audio_play` | `passed`（ALSA null 裝置，沒有人耳聽辨） |

`fd2-game`、`fd2-rules`、`fd2-campaign` 的原始碼沒有改，只有 `Cargo.lock` 的 `fd2-app` 依賴邊變動，本輪沒有重跑三者的測試套件與第一章重播。

## R5 階段 4：r5i（滑鼠、手把與按鍵設定面板，2026-11-21）

代號 `r5i`。照 Go v.1.1.15（`7c710b34`，使用者 2026-11-16 同意的第四次凍結例外）移植遊戲內滑鼠、手把與 F12 按鍵設定面板
（[121](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md)「階段 4 使用者定案」）。

### r5i：模組

| Rust | Go 來源 | 內容 |
|---|---|---|
| `game/player_input.rs` | `player_input.go` | 輸入對應層：實體輸入 → `PlayerInput` → 邏輯按鍵；滑鼠與手把每次 `Update` 前取樣一次換成「虛擬按住」的邏輯鍵，滑鼠另產生 `PointerTick` |
| `game/player_input_bindings.rs` | `player_input_bindings.go` | 可設定動作、鍵盤鍵與手把按鈕的綁定，`controls-settings.json` 讀寫（寫出位元組與 Go `MarshalIndent` 相同，兩版互通） |
| `game/player_input_pointer.rs` | `player_input_pointer.go` | 滑鼠指向換算成游標格或選單列，走方向鍵同一條路；左鍵轉 Enter，點到不可用的指令環方向時作廢 |
| `game/player_controls_panel.rs` | `player_controls_panel.go` | F12 設定面板（版面依 mm3 核可的分組表格）：CPU 畫 1920×1200 疊層，縮放與疊合由外殼做 |
| `game/player_controls_locale.rs` | `player_controls_locale.go` | `assets/locales/<語系>/controls.json` 的精確鍵集合契約（不進 `pack.json`） |
| `go_ebiten_keys.rs` | Ebiten v2.6.6 `internal/ui/keys.go` | `ebiten.Key` 數值、鍵名與別名；設定檔鍵名與面板取鍵順序照 Ebiten。`rust-port-no-go-stdlib` 的具名例外（使用者 2026-11-21 同意），Apache 2.0 聲明在模組內 |
| `fd2-app/src/input.rs`、`shell.rs` | — | 實體快照加滑鼠右鍵、滾輪、視窗焦點與手把（Bevy gamepad），設定面板疊層的呈現 |

`PORTING.json` 以 `tools/rust_r5_mark_ported.py` 重算，74 個 Go 函式標 `r5_stage4_r5i`。

### r5i：KNOWN_DIFFERENCES

| 名稱 | 內容 | 影響 |
|---|---|---|
| `controls-settings-json-decoder` | Go `encoding/json` 欄位名不分大小寫、重複鍵取最後一個；serde 分大小寫、重複鍵拒收 | 只影響手改過的設定檔；兩版寫出的檔案互通 |
| `controls-panel-final-filter` | 面板疊層在 CPU 畫，最後的縮放與疊合由 Bevy 在 GPU 做，濾波取整與 Ebiten 不同 | 只在面板開著時的視窗輸出；疊層本身逐項比對 |
| `wheel-pixel-unit` | Bevy 的像素單位滾輪（觸控板）以 100 像素當一格，Ebiten 由平台換算 | 觸控板捲動速度 |

### r5i：驗證（2026-11-21，重定基底到 r5v `81e5abdd` 之後）

| 檢查 | 結果 |
|---|---|
| `tools/rust_r5i_controls.sh`（Go 端 `remake/cmd/fd2/rust_golden_r5i_controls_test.go` 只輸出資料，manifest `4ab2beb8…` 兩輪相同） | 鍵名 593、設定 618、輸入序列 14400、指向換算 120372、面板 744 項全部相同；面板 60 張 1920×1200 疊層的 179077 個不同像素全在 TTF 文字外框內（外框外 0，同 `ttf-raster-coverage`） |
| 負向對照（竄改黃金） | 測試如預期失敗 |
| `tools/rust_game_test.sh` | 413 passed、8 ignored |
| `tools/rust_campaign_test.sh`、`tools/rust_rules_test.sh` | 530 passed、654 passed（重定基底前；r5v 沒有改這兩個套件） |
| `tools/rust_parity_ch01.sh` | `FD2.SAV` `f3942ff2…`、`hotel-save.json` `190b9f8f…` 與 Go 逐位元組相同，`verify_chapter_parity.py` 兩份結論相同（重定基底前；r5v 沒有改 `fd2-game`） |
| `tools/rust_r5_app_frames.sh` | `letterbox-1500x850` 433 幀、`opening-ch01-1280x800` 2319 幀，外殼與無畫面驅動逐幀相同（`7808b6b4…`、`cc82070f…`），13 張截圖不同像素 0 |
| `fd2-app`（含 r5v 音訊） | fmt、`fd2-app`／`fd2-game` clippy `-D warnings` 通過；單元測試 49 passed |

## R5 階段 5：GPU 合成與主視窗音訊

- `game/canvas/display_list.rs` 錄製畫面目標的繪圖操作。無畫面測具可透過 `r5g_gpu_exec` 執行同一批清單，或用 CPU 逐項重播。顯示清單格式供測具在本機程序間傳輸。
- `fd2-app/src/gpu.rs` 由 CPU 準備 32×32 區塊的指令索引，GPU 依序做整數取樣與混色。原生 `wgpu` 以 `std` 功能隔離各執行緒的錯誤範圍。
- `fd2-app/src/gpu_shell.rs` 透過 Bevy 渲染排程執行清單，成功後直接更新顯示貼圖。CPU 合成仍是預設值及 GPU 合成不可用時的後備。
- `fd2-app/src/shell.rs` 把 `Fd2AudioPlugin` 接到 `PlayerRunner`，讓主視窗消費遊戲的播放請求。測具以 `summary.json` 的 `audio_sinks` 記錄腳本結束前的播放器數量。

實作驗證與量測見 [121 階段 5](../../../docs/goal/121-goal-rust-r5-original-art-shell-20261115.md#階段-5-接手2026-11-21)。

## R6 開場清冊與逐格解碼

`game/modern_opening.rs` 移植 `modern_hd_opening.go` 的圖組形狀、原版來源雜湊、清冊預檢與取圖。開場持有壓縮檔與目前一格的 `Picture`。`game/modern_hd_sky_key_assets.rs` 移植共用 ANI #0 與 FDOTHER #34 的入場、取圖、三格快取與原版來源預檢。開場的 ANI #0 走同一圖庫。畫面選擇和 F2 切換留給播放器接線。[119 的 R6 驗證](../../../docs/goal/119-goal-rust-bevy-rewrite-20261113.md#r6-天空之鑰共用圖庫data-ready2026-11-21)

## R6 地形清冊與按需解碼

`game/modern_hd_terrain.rs` 移植 `modern_hd_terrain.go` 的清冊預檢、地圖按需解碼及原版遮罩核對。每個來源路徑驗過雜湊後，等同內容共用像素。交付的地圖附畫格用途與原版索引色，快取最近兩張。[119 的 R6 地形驗證](../../../docs/goal/119-goal-rust-bevy-rewrite-20261113.md#r6-hd1-地形清冊與按需解碼data-ready2026-11-22)

`game/modern_hd_terrain_colour.rs` 移植原生色盤重映射與 HD 像素調色。快取由已驗證的地圖持有，畫格以 `Arc<Picture>` 共用，每格保留三種調色結果。`game/modern_hd_terrain_plan.rs` 依原生選格、北移工作位址及視窗範圍產生地形繪圖計畫，供 HD 地圖合成接入。

`game/modern_hd_map_unit_plan.rs` 和 `game/modern_hd_map_foreground_plan.rs` 沿用原生的畫格及遮罩語意。人物計畫把 Go 執行期的 HD 尺寸驗證併入選格，前景在單次計畫內依畫格及查色路徑共用像素。`prepare_modern_hd_map_geometry` 接收原生合成前後的地格，回傳地形、人物與前景，供正式合成交易取用。

`game/modern_hd_map_runtime.rs` 在原生地圖交易內建立獨立底圖、範圍與介面，繪圖來源與候選時鐘和色盤一起發布。`game/modern_hd_map_gpu.rs` 沿 Go 的圖層順序用 `Picture` 合成世界。Bevy 直接收 1920×1200 世界與 640×400 介面。受控世界與介面的 Go 比對見 [119 的圖層驗收](../../../docs/goal/119-goal-rust-bevy-rewrite-20261113.md#r6-hd1-戰場圖層合成runtime-e12026-11-22)。

`game/modern_hd_map_sprite_assets.rs` 將已驗過的 24×24 與 144×144 人物圖庫裝入同一候選主題。透明度檢查讀原 PNG 位深，圖格用雜湊共用解碼。115% 角色沿 24×24 圖的落腳點放大。主題持有按需解碼的地形圖庫，戰場合成直接用當前原版 FDSHAP 的共享參考核對遮罩。

`game/modern_story_portrait.rs` 核對故事頭像清冊、靜態畫格、80×80／480×480 講者配對及完整不透明，全部成功才更新候選主題。`game/native_story_dialogue.rs` 在穩定對白頁依原生頭像矩形畫 80×80 圖，並交付 480×480 最終呈現描述。

`game/native_story_dialogue.rs` 以兩種底色重播原生合成器，為 HD 世界建立開框、分頁和收框遮罩。索引 0 的實寫依舊不透明。`game/modern_hd_presentation.rs` 提供最終頭像及顯示矩形。Bevy 於介面上方呈現原尺寸頭像，同一來源及亮度重用貼圖。

計時 `FFEC` 對白的處理器保存首次 HD 戰場繪圖計畫。`modern_hd_map_gpu.rs` 照常提交原生繪製交易，再畫快照。對白呈現優先取計時處理器的原生格網遮罩，並記錄本幀的呈現階段與索引。

`game/modern_opening.rs` 把原生開場排程對應到 HD FDOTHER 與 ANI 圖庫。原尺寸開場畫布由 `PlayerRunner::draw_window_layers` 交給 Bevy，原介面選單留在邏輯畫布。相同來源及色彩、裁切狀態共用畫布與貼圖。光柵差分限受控開場狀態，完整主題載入仍在 R6。

`game/native_story_map.rs` 從原生 `LOADCH` 載體的私有複本準備 HD 劇情地圖。沿用戰場地形與前景合成器，HUD 與範圍關閉。兩種原生載體共用 `sample_native_map_timing`。`game/modern_hd_story_motion.rs` 取樣走行人物與移鏡，補畫從視窗右側和下側進入的地形，並依原生比例繪製視差。

### R6 美術啟用

`game/player_theme_loader.rs` 將 Go `requestModernThemeLoad` 的美術請求移到背景執行緒。通道攜帶整個候選圖庫或錯誤，更新端先核對當前劇情圖層再套用。已載入圖庫在切回原版時移入快取。原生劇情對白沿已保存的排版、圖源及收框座標重建遮罩，頁次和時鐘仍由既有控制器推進。Bevy 以現有獨立圖層顯示 HD 美術。

### R6 HD 設施場景（#330 第一片，F2）

`game/modern_hd_facility_scene.rs` 移植 `modern_hd_facility_scene.go`：場景清冊載入（八個資源的契約、雜湊、尺寸與完全不透明檢查）、城鎮游標、`presentModernFacilityFrame`、`drawModernHDTown`、`drawModernHDShopFrame`、`modernShopEffectMasks`。`modern_hd_facility_scene_pair.rs`、`modern_hd_facility_portrait.rs`、`modern_hd_facility_success_assets.rs` 移植配對檢查、酒店與教會的靜態 HD 頭像、成功頭像組的載入與群組檢查。`load_facility_art` 是主題載入的另一次清冊掃描（接在 `load_map_art` 之後），在暫存集合上載入與驗證，全部通過才併回，失敗時候選主題不變。

Go 的 `drawModernFacilityScene`、`drawModernFacilityLayers` 直接畫到最終畫面；Rust 外殼收 `WindowLayer`，所以 `Game::append_facility_scene_layers` 把同一份疊層（場景、成功補丁、城鎮游標，順序同 Go）改成 `BelowGame` 圖層，邏輯矩形是 Go `Scale(1/3)`＋`Translate` 的結果。外殼沒有的兩樣東西由 `modern_hd_facility_layers.rs` 在 CPU 預先合成：`ColorM.Translate`（成功演出加白、離城變暗）與離城轉場的縮放。合成結果依來源影像與參數快取。色彩位移與雙線性取樣是對 GPU 濾鏡的 CPU 重現，不保證與 GPU 逐位元組相同。`modern_hd_town_transition.rs` 只移植離城的幾何與變暗量；離城轉場的繪製與文字仍在 `r8`，所以離城疊層目前只有測試建構。

偏離 Go 的地方：

- 場景以 `Arc<ModernFacilityScene>` 共用。Go 比指標的配對記錄（`pairedPortrait` 等）在 Rust 比 `Arc` 位址，講者頭像以講者編號記錄（`portraits` 以值存放）。成功頭像組與場景的連結在配對檢查之後才寫（`link_modern_facility_success_scenes`）。
- 角色由清冊分派（`serde(tag = "role")`）。Go 的 `modernThemeAsset` 在整份清冊一次解碼，任何欄位型別錯誤都讓整份失敗；Rust 每次掃描只解碼自己用的角色。
- `modernStableFacilitySource` 不保存 `background`、`originals`，它們只在建構時核對。
- `drawModernHDFacilityFrame` 的 `compose` 改收 `FnMut`（標記通道與實畫共呼叫三次）。
- 面板頭像（`modernHDPanelPortraits`）在 `window_layers` 以 `AboveGame` 圖層輸出，條件與淡入淡出同 `DrawFinalScreen`；外殼圖層沒有水平鏡像，`mirrorX` 的頭像不畫。

`modernHDText` 非 nil 的分支（HD 文字擷取、HD 數字、`appendModernHDFacility*`、`modernTownTextRuns`）仍是 `todo!("r6:…")`，屬 #330 下一片。`drawModernHDShopFrame` 與 `modernShopEffectMasks` 在這一片已移植，第三片才接上商店的繪圖與成功演出時間軸（見「R6 HD 商店、教會、整備與離城轉場」）。`bindModernFacilitySuccessTimeline`、`drawModernHDFacilitySuccess` 依賴 `captureModernFacilityConfirmationSource` 的 HD 文字擷取，仍在 `r8`。

### R6 HD 設施名冊（#330 第二片，F2）

`game/modern_hd_facility_roster.rs` 移植 `modern_hd_facility_roster.go` 全部五個函式：名冊來源（`modern_facility_roster_source`，商店六種模式與教會五種模式的選取、起始列、動畫相位與欄數）、`prepare_native_facility_roster`（用已證實的 310×86 面板與同一個原生人物重建每個 24×24 格，被蓋住的格整個計畫拒收）、`prepare_modern_hd_facility_roster`（再核對 HD 人物 144×144）、`draw_modern_hd_facility_roster_underlay`（把人物格換成面板底圖）與 `append_facility_roster_layers`。名冊只依美術層，隨 F2、不隨 F11。

Rust 的商店與教會繪圖不經 `drawModernHDFacilityFrame`，所以底圖在 `draw_native_shop_service`、`draw_native_church_service` 呈現原生畫格之後呼叫（Go 的呼叫點：`native_shop_ui.go:1601`、`modern_hd_facility_text.go:102`）；`draw_modern_hd_facility_frame`（酒店）的 `todo!` 守門換成同一個呼叫。圖層是 `AboveGame`，每位成員一張 48×48 的邏輯矩形（Go `Scale(1/3)`＋`Translate(origin*2)`），亮度與隱藏條件照 `DrawFinalScreen` 的面板群；`window_layers` 的順序與尚未移植的項目寫在該函式的註解。

偏離 Go 的地方：`plan.theme != g.modernStoryPortraits`（比主題指標）改成逐張比計畫取用的 HD 人物圖的 `Arc` 位址，主題換掉或圖被換掉就不貼。外殼把 `AboveGame` 放在對話頭像（`WindowPortrait`）之上，Go 的名冊在頭像之下，兩者不會同時出現。

### R6 HD 商店、教會、整備與離城轉場（#330 第三片，F2）

四個畫面在只開 HD 美術（`modernStoryPortraits` 非 nil、`modernHDText` 為 nil）時改畫 HD 場景。HD 文字層與 HD 介面（`interfaceMode == HD`）仍固定原版，非 nil 時的分支停在 `todo!("r6:…")`。

商店：`draw_native_shop_ui_job`（時間軸、清單、還原畫格）與 `draw_native_shop_service`（穩定畫面）先試 `draw_modern_hd_shop_frame`，沒有設施場景才畫原版畫格，順序同 Go `drawNativeShopUIJob`／`drawNativeShop`。成功演出的資料流：`native_secret_shop_success_effect`（Go `nativeShopSuccessTimeline`，購買與販賣共用）依 `modern_shop_effect_masks` 為每一步填 `shop_effect_mask`，停留步驟沒有遮罩，最後一步用清掉頭像區的最終遮罩；購買扣款的時間軸沿用最後一格的遮罩，販賣入帳不帶（Go `native_shop_transaction_ui.go:171`、`native_shop_sell_ui.go:436`）。遮罩跟著步驟走，繪圖取 `job.frame` 指到的那一步，所以畫格與遮罩一定成對。Rust 逐段推進 `job.frame`（Go 以經過時間取位置）的步進沒有改，原版模式的畫格、時長與時序不變，測試比對原版與 F2 的整條時間軸相同、步進序列相同。遮罩無效時 Go 整條失敗；Rust 只有設施場景存在才照 Go 失敗，原版模式回空遮罩，流程不變。獨立裝備面板（`equip_panel`）在 Go 由 `drawNativeItemPanel` 把左、上、下三個區域的原生像素畫在 HD 場景之上，Rust 的面板合成在畫格裡，所以以 `equip_panel_mask` 取同一組區域當前景遮罩（展開、收合與穩定畫面各取對應的步數）。

教會：`draw_native_church_service` 對 Go 經 `drawModernHDFacilityFrame` 的十二個模式（主選單、轉職清單與確認、名冊三種、轉讓物品與滿欄訊息、復活清單、確認與兩種訊息）改呼叫 `draw_modern_hd_facility_frame`：有配對場景（14）與神官頭像（131）時以 HD 場景呈現，遮罩取原生寫入，神官頭像換 HD；`status_view`、`status_commands` 不經 HD 場景，照原樣。

整備：`draw_native_preparation` 依 Go 順序試名冊（`draw_modern_hd_preparation_roster`）、城鎮背景（`draw_modern_hd_preparation_background`），最後原生畫格，之後 `append_modern_hd_preparation_stable_layers`。名冊的 HD 人物以 `AboveGame` 圖層輸出（`append_preparation_roster_layers`，排在設施名冊之前），沒出戰者乘 `(0.55, 0.55, 0.6)`，外殼只有一致亮度，先在 CPU 乘好並快取（`FacilityLayerCache::tinted`，另設容量 64 的小圖清單，放得下 30 位名冊）。確認與必要角色提示的轉場工作補上 `preparation_text`（Go `native_preparation_ui.go:279`、`:294`、`:399`、`:424`），`draw_native_class_ui_job` 在有配方時先試 `draw_modern_hd_preparation_transition`（用 `NativePreparationTransitionText::compose_frame` 重播每一格取得前景遮罩），再把 75 號 HD 頭像疊在對話框位置（`append_modern_hd_preparation_dialogue_for_job`）。頭像要依轉場位移裁切在對話框範圍內，所以 `window_portrait` 補上 Go `drawModernHDOverlay` 的 `clip` 與鏡像處理。

離城：`draw_native_town_departure` 先試 `draw_modern_hd_town_departure`：凍結的城鎮來源、離城幾何與變暗量、游標與前景遮罩（兩種填色下的離城畫格），疊層是 1920×1200 的離屏面。最後一步（全黑）與沒有凍結來源回 false，畫原版離城畫格。`present.rs` 的守門仍是 HD 介面，那個分支只回報呈現，F2 不經過。

外殼：圖層精靈池由 16 改 48（整備名冊 30 位加場景、游標與補丁），超過時警告只印一次。

偏離 Go 的地方：
- （已被取代：#330 第五片移植了全部轉場綁定，見「R6 HD 設施轉場綁定（#330 第五片）」。）當時：沒有轉場綁定。Go 的 `bindModernFacilityServiceMenu`、`bindModernFacilityList`、`bindModernFacilityConfirmation`、`bindModernFacilityReply`、`bindModernFacilitySuccessTimeline` 與對應的 `drawModernHDFacility*` 在 F2 也會跑，但建立描述要經 `captureModernFacilityConfirmationSource` 的 HD 文字擷取（`modernHDFacilityFont` 的 presenter）。Rust 的 F2 不建立描述（KNOWN_DIFFERENCES `facility-hd-precompute-faithful-skip`），等於 Go 綁定失敗時的退路：商店的轉場畫格走 `drawModernHDShopFrame`（HD 場景加下框對話區與價牌的原生像素），教會與酒店的轉場、商店成功演出的 HD 頭像補丁與白光仍畫原版畫格。
- 教會狀態檢視的 HD 頭像（`addModernHDPanelPortrait`，單位狀態面板）屬 #331，沒有移植。
- 整備名冊計畫的 `theme` 指標改記取用的 HD 人物圖（同設施名冊）；`cursor`、`native` 只在 HD 介面有值，遇到時 `todo!`。
- `preparationDialoguePlacement` 的 `kind` 只給 HD 按鈕用，不保存。

移植的 Go 測試：`TestNativePreparationPortraitLayoutUsesOriginalBlit`、`TestModernHDPreparationTransitionRecipesMatchNativeFrames`、`TestModernHDPreparationWholeJobMatchesNativeFrames`、`TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob`、`TestModernHDPreparationBackgroundFrozenSourceAndFallback`、`TestModernHDTownDepartureFrozenSourceAndStyles` 的 F2 部分，以及 `verifyPreparationRosterCPU`、`verifyPreparationDialogueCPU` 的計畫與頭像部分。依賴 HD 文字層、HD 介面或 Ebiten GPU 的部分（`*Counts*`、`*Status*`、`*Cursor*`、`modernTownTextOutsideWrites`、全部 `*GPU` 與截圖收據）未移植。Rust 另補商店、教會的接線與原版模式不變的測試。

原版模式不變的驗證：第 2 到 30 章的受控重播（`tools/rust_parity_all.sh`，輸出到工作樹內的暫存目錄）狀態、檢查點數與存檔雜湊與 `0abad3d5`、#330 第二片的總表完全相同（第 1 章走 `rust_parity_ch01.sh`，它把收據寫到共用的建置目錄，這一輪沒有重跑）。正式 HD 圖包的 `real_art_*` 測試（商店三款、教會、整備三座城鎮、離城）由 `tools/rust_r6_facility.sh` 安排。

### R6 HD 文字層核心與設施文字（#330 第四片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版、工具列「介面」鈕只切標題選單，這一片都沒有動。HD 文字層（`modernHDText` 非 nil）由測試設 `interface_mode = PLAYER_INTERFACE_HD`（或有 `has_hd` 的主題）或直接給框來驗證；只開 F2 時 `modern_hd_text` 恆為 `None`，每一條新分支都在 `is_some()` 之後，原版與 F2 的畫面、狀態與時序不變。

移植的 Go：`modern_hd_text.go` 全部（`freezeLayout`、`modernHDTextFace`、`beginModernHDText`、`drawModernHDText`、`clearModernHDText`）、`font.go` 的 HD 部分（`Draw` 記錄 run、`loadHDRegionalFonts`、`loadFontSized` 的 `hdFonts` 與 `hdHeavy`）、`modern_hd_facility_text.go` 全部、`modern_hd_facility_money.go` 全部、`modern_hd_shop_digits.go` 全部、`modern_hd_gold_roll.go` 全部、`modern_hd_town_transition.go` 的 `text` 與 `modernTownTextRuns`（含 `drawModernHDTownDeparture` 的 HD 文字分支）、`modern_hd_service_icons.go` 的型別、`modernServiceMenuSource`、`appendModernHDServiceIcons`、`drawModernHDServiceIcons`、`facilityDialoguePolicy` 與 `appendModernHDFacilityDialogue` 的非確認按鈕部分。呼叫端接線：`presentNativeClassFrameWithPalette`、`presentModernFacilityFrame`（清文字、記金幣面板）、`drawModernHDTown` 無場景分支、`drawNativeShop`（擷取與數字佔位）、`drawNativePreparation`（`beginModernHDPreparationText` 的擷取）、購買扣款與販賣入帳的金幣滾動快照。

所有權（`modern_hd_text.rs` 檔頭有完整說明）：Go 的 `modernHDTextFrame` 是指標，`g.modernHDText`、`g.font.hd`、`g.fontNm.hd` 與各 `appendModernHDFacility*` 都往同一個 `runs` 追加，文字列的先後就是疊放順序。Rust 的作法：

- `Game.modern_hd_text` 擁有整個框；`runs` 是 `ModernHDRunSink`（`Arc<Mutex<Vec>>`），框與每個字型的記錄器 `ModernHDTextRecorder`（`Font.hd`）持有同一個把手。`Font::draw` 與直接 `push` 的順序與 Go 完全相同，不需要「收回並合併」。
- `ModernHDTextRun.font` 是 `Arc<Font>`：開幀時為 `g.font`、`g.font_nm` 各拍一份快照（不含 `hd`、`indexed_hd`，沒有環），記錄與擷取的文字列共用，不必每個字複製整個字型。
- 框的 `scene`（Go 的 `*ebiten.Image`）是畫面 `Picture` 的位址，`Font::draw` 比對 `dst` 的位址，等於 Go 的指標相等；沒有畫面的呈現回報用 0，不會與任何 `dst` 相等。
- `ModernHDIndexedText`（索引色畫面的文字擷取）是 `Arc<Mutex<..>>` 把手，複製等於複製 Go 的指標；呈現器的回呼、`font.indexed_hd` 與呼叫端的區域變數共用同一份。`modernHDDecimalSprite` 的回呼在建立佔位字模時取走擷取把手（Go 在回呼時才讀 `g.font.indexedHD`；所有呼叫端都是先設 `indexedHD` 才建立佔位字模）。
- Go 的 `beginModernHDFacilityText` 複製 `nativeClassUI` 結構、只換複本的字型。Rust 的 `native_class_ui` 以值存放，就地換 `font`，收尾換回；`drawModernHDFacilityFrame` 的十進位字模、`beginModernHDPreparationText` 的狀態資產與名冊數字、`beginModernHDShopDigits` 同樣就地換、收尾換回。
- `begin_modern_hd_text` 的收尾（解綁字型）在 `Game::draw` 的尾端（`draw_deferred`，說明畫面之後）與 `acknowledge_present`；說明畫面先 `clearModernHDText`，說明文字在字型仍綁著時畫，所以進 HD 文字層，同 Go（收尾 `defer` 最後才跑）。

HD 文字圖層與外殼需求：`render_modern_hd_text` 在 CPU 把 runs 畫進 1920×1200 的 `Picture`（`modernHDTextFace` 選字級、`clip` 乘 3 後與文字面相交、`text.DrawWithOptions` 以 `TextMeasure::draw_text_clipped` 對應 `SubImage` 的裁切），金幣面板的 `$`（`currencyRun`）併進 runs。`ModernHDTextCache` 以文字列內容（字型身分、文字、座標、顏色、裁切、凍結版面）、語系與字級倍率為鍵，沒變就回同一個 `Arc`；外殼依 `Arc::ptr_eq` 決定要不要重傳貼圖，亮度由圖層的 `brightness` 乘。`window_layers` 的順序同 `DrawFinalScreen`：面板頭像之後依序是金幣底圖（378×90，邏輯矩形 `(10,190)–(136,220)`）、文字面（整個 640×400）、服務圖示（`origin×2`、48×40，`clip` 取交集）。隱藏條件只看全白、全黑與 DAC 全黑（不看說明畫面與暫時介面，Go 的最後一組如此），亮度是淡入淡出。外殼不用改；`has_hd_window_layers` 在 HD 介面開著時回真，圖層畫面走 CPU 路徑（GPU 顯示清單不帶圖層）。

偏離 Go 的地方：

- 文字面由 CPU 畫，不是 Ebiten GPU；縮 1/3 的線性濾鏡、亮度在外殼（KNOWN_DIFFERENCES `ttf-raster-coverage`）。金幣底圖 Go 用最近鄰濾鏡，外殼的圖層一律線性濾鏡；視窗縮放剛好 3 倍時相同，其他比例比 Go 柔和。
- 金幣底圖的快取鍵多比來源格像素（Go 只比調色盤，商店與教會的來源格不同時會留著前一個擁有者的圖）。`presented` 在 Go 由繪圖設定，Rust 的圖層建構是 `&self`，恆為 `false`（只有 Go 的稽核紀錄讀它，Rust 的稽核沒有這項）；`art_hd` 在記錄時設。
- `load_font_sized` 讀的檔案與 TTC 成員的解析結果以路徑快取（`FontMember`），多次載入不重讀十幾 MB。`SfntFont.data` 改 `Arc<Vec<u8>>` 並加 `index`。**無襯線的區域字型現在載入了**（Go 一直有）：`hd_fonts` 不再是空的，使用 `hd_fonts[locale]` 的原版模式面板（設定面板、能力編輯器、速度選單等的文字）改用 TC／SC／JP 的區域字型，與 Go 相同；Go 黃金用的是 `fonts-noto-cjk`（只有 Sans），所以測試映像不掛襯線。
- `family_name` 照 x/image v0.12.0 `Font.Name` 的規則：依記錄順序取第一筆 nameID 相符、平台是 Macintosh Roman 或 Windows UCS-2 的字串，不看語系。
- Go 呼叫 `g.font.sf.GlyphIndex` 在字型沒有 `sf` 時 panic；Rust 的 `modern_hd_facility_font` 當作字形不存在，畫原生墨色。
- 沒有字型的文字列（Go 畫的時候解參考 nil）：Rust 同樣 panic（失敗即關閉）。
- `drawModernHDTownDeparture` 的呈現回報：`acknowledge_present` 在 HD 介面時過去停在 `todo!`；現在照 Go 走同一份繪圖（畫到丟棄的畫布），`drawn` 由它設。

移植的 Go 測試：`TestModernHDTextRequiresCompleteHDAndKeepsLogicalMetrics`（含四個語系的區域字型）、`TestModernHDFacilityUnknownAndAmbiguousGlyphsKeepNativeInk`、`TestModernHDHotelSlotsCoverPromptAndRestoreSharedAssets`、`TestModernHDFacilityMoneySourceAndFallback`（商店三款與教會的 `menu`，固定來源逐像素與十種失效條件）、`TestModernHDGoldRollSnapshotsAndThemeSwitchKeepNativeSchedule` 與 `TestModernHDGoldRollRejectsBadRecipeWithoutBlockingNativeDraw` 的快照、compose、退路，以及 `modern_hd_service_icons_test.go` 中不需要 GPU 與正式圖包的來源綁定（以合成的 144×120 圖示）。Rust 新增：`modernHDTextFace` 的字級與基線、`freezeLayout`、文字面的裁切與顏色、區域字型、快取與圖層順序、DAC 與淡入規則、說明畫面、共用清單的呼叫順序、`modernHDDecimalSprite` 與 `begin_modern_hd_shop_digits`、離城文字、整備擷取接線、商店與教會經擷取的畫面。襯線版（`real_serif_*`，`#[ignore]`）由 `tools/rust_r6_hd_text.sh` 掛載主機的 `NotoSerifCJK-SemiBold.ttc`、`-Black.ttc`（先核對 SHA-256）。

未移植的 Go 測試：全部 `*GPU*`、`*Prototype*` 與截圖收據（`modern_hd_facility_money_gpu_test.go`、`modern_hd_facility_money_prototype_test.go`、`TestModernHDFacilityItemRowsRuntimeGPU`）；`TestModernHDFacilityItemRowsSourceAndFallback`、`TestModernHDFacilityItemRowsFontMaterial`、`TestModernHDChurchFeeCurrencyPrototype` 與 `modern_hd_church_fee_currency_runtime_test.go`（已被取代：#330 第六片移植了載入器，物品列與教會費用的 CPU 測試已移植，見「R6 HD 圖示、物品列、整備介面（#330 第六片）」）；`TestModernHDShopSaleQuestionReplacesCoveredGreeting`（販賣詢問對話，#331）。

（已被取代：#330 第六片移植了 `loadModernHDServiceIcon`、`validateModernHDServiceIconGroup`、`loadModernUIPanelIcon` 與依賴它們的物品列、教會費用放置。）當時：未移植的函式（blocked）：`loadModernHDServiceIcon`、`validateModernHDServiceIconGroup`、`loadModernUIPanelIcon`（主題清冊的 `native_ui_icon_hd` 圖示載入）；依賴它們的 `appendModernHDFacilityItemRows`、`appendModernHDChurchFeeCurrency` 與物品列、教會費用的放置（`modern_hd_facility_item_rows.go`、`modern_hd_church_fee_currency.go` 其餘函式）。Rust 的主題沒有 `ui_service_icons`、`ui_panel_icons`，等於 Go 載入沒有這些圖示的主題（Go 函式在沒有圖示時什麼都不放）；清冊宣告了 `native_ui_icon_hd`（`ui_icons_declared > 0`）而目前畫面需要時，`todo!("r6:…")` 失敗即關閉，不畫成沒有圖示的近似畫面。

開關打開後仍走得到的 `todo!`（守門皆為 `modern_hd_text.is_some()` 或 `modern_hd_interface_enabled()`；#331 與後續的清單）：

| 位置 | 守門 | Go |
|---|---|---|
| `native_story_dialogue.rs` 345、521、888、990 | `modern_hd_interface_enabled()`、`modern_hd_text.is_some()` | 故事對白框與文字層（`prepareModernHDStoryDialogueChrome`、`freezeModernHDDialogueChrome`、`modernHDStoryTextFrame`、`presentNativeStoryDialogueFrame`） |
| `action_overlay_runtime.rs` 822、825、882、885、888 | 擁有者的 `hd` 描述、`hd_presentation` | 系統確認框、獎勵與完整獎勵（`bindModernHD*`、`drawModernHDSystemConfirmation`、`drawModernHDRewardMessage`、`drawModernHDFullReward`） |
| `native_item_panel_ui.rs` 229、`native_player_input.rs` 143、266 | `modern_hd_interface_enabled()` 與狀態面板 | 單位狀態與道具面板（`preflightModernHDItemPanel`、`drawModernHDUnitStatus`、`drawModernHDStatusTransition`） |
| `native_player_movement.rs` 191 | `modern_hd_interface_enabled()` | 移動面板 |
| `main.rs` 10978、`native_field_event61.rs` 128 | `modern_hd_interface_enabled()` | 地圖 HUD 面板 |
| `modern_hd_transient_expiry.rs` 41、`native_class_ui_lifecycle.rs` 178、183、186、208 | 描述存在（#330 第五片起 `church_confirmation`、`facility_list` 的繪製已移植，不再 `todo!`）、`expiry_text` 且 `facility_hd_draw_active()`、`status_text` | 到期框、狀態轉場（教會確認與設施清單已在第五片完成） |
| `modern_hd_preparation_transition.rs` 212、`modern_hd_preparation_background.rs`（HD 文字分支）、`modern_hd_preparation_dialogue.rs` 115、170、`modern_hd_preparation_roster.rs` 50 | `modern_hd_text.is_some()`、`interface_mode == HD` | （已被取代：#330 第六片）整備轉場文字、背景的 `writes` 遮罩與 `modernTownTextOutsideWrites`、對話框外框與按鈕、HD 游標 |
| `native_shop_ui.rs` 856 | `modern_hd_text.is_some()` 且 `recipient_equipment` | （已被取代：#330 第六片）`appendModernHDShopComparison` |
| `modern_hd_facility_dialogue.rs`（`choices` 分支）、`modern_hd_facility_item_rows.rs`、`modern_hd_church_fee_currency.rs`、`modern_hd_service_icons.rs`（`guard_unloaded_ui_icons`） | `modern_hd_text.is_some()` | （已被取代：#330 第六片）確認按鈕（`appendModernHDConfirmation`）、物品列、費用圖示、圖示載入器 |
| `title.rs` 802 | `modern_hd_text.is_some()` | `drawModernHDTitleMenuItem` |

（已被取代：#330 第五片移植了設施轉場綁定與 HD 繪製。）當時另有一項不是 `todo!` 的缺口：Rust 在 F2 與 HD 介面都不建立設施轉場綁定（`bindModernFacilityServiceMenu`、`...List`、`...Confirmation`、`...Reply`、`...SuccessTimeline`，KNOWN_DIFFERENCES `facility-hd-precompute-faithful-skip`）。HD 文字層開著時，這些轉場的畫格（服務選單開收、清單、確認、成功演出）是原生畫格（原生字模、不是 HD 文字），與 Go 綁定成功時不同；打開開關前要決定是移植綁定（要 `captureModernFacilityConfirmationSource` 與清單文字擷取）還是在轉場期間 `todo!`。

### R6 HD 設施轉場綁定（#330 第五片）

商店與教會的服務選單、清單、確認、回覆與成功演出，在原生工作公開之前由 `bindModernFacility*` 建立 HD 描述；只開 HD 美術（F2，`modernStoryPortraits`）時，這些轉場的每一格改畫 HD 場景，不再在穩定畫面與轉場之間切回原版。`main.rs` 固定原版介面、工具列「介面」鈕只切標題選單，都沒有動；HD 文字層（`modernHDText` 非 nil）由測試設 `interface_mode = PLAYER_INTERFACE_HD` 驗證。

移植的 Go：`modern_hd_service_menu_transition.go` 全部（`bindModernFacilityServiceMenu`、`compose`、`modernServiceMenuIcons`、`drawModernHDFacilityServiceMenu`）、`modern_hd_facility_list_transition.go` 全部（`captureModernFacilityListText` 的擷取本體、`bindModernFacilityList`、`placement`、`outsideFacilityList`、`drawModernHDFacilityList`、`drawModernHDFacilityListRoster`）、`modern_hd_facility_reply_transition.go`（`bindModernFacilityReply`）、`modern_hd_church_confirmation_transition.go` 全部（`bindModernFacilityConfirmation`、`compose`、`drawModernHDFacilityConfirmation`）、`modern_hd_facility_success.go` 全部（`bindModernFacilitySuccessTimeline`、`inheritModernFacilitySuccess`、`drawModernHDFacilitySuccess`、`facilitySuccessWhite`），以及綁定要用的 `modernHDConfirmation.placements`、`facilityItemRowSource`（`cell`、`validSources`、`frozen`、`placements`、`modernFacilityItemRowSource`）、`nativeChurchFeeCurrency`（`placements`、`prepareNativeChurchFeeCurrency`）、`input_audit_trace.go` 的六個呈現紀錄。

呼叫端：Go 的各 `begin*Opening`／`begin*Closing` 在工作公開前呼叫綁定函式，Rust 對應的位置照樣呼叫。

| Go 呼叫端 | Rust |
|---|---|
| `native_church_ui.go`（主選單開收框） | `begin_native_church_menu_opening`／`closing`（先前已有，現在忠實模式也綁定） |
| `native_shop_ui.go`（服務選單、購買清單、購買確認） | `begin_native_shop_service_opening`／`closing`、共用段 `begin_native_shop_list_opening`／`closing`、`begin_native_shop_confirmation_opening`、`..._choice_closing`、`begin_native_shop_dialogue_closing` |
| `native_shop_recipient_ui.go`、`native_shop_sell_ui.go`、`native_shop_transfer_ui.go`、`native_shop_equip_ui.go` | 同一組共用段；裝備與販賣確認走 `begin_native_shop_equip_confirmation_opening`、`begin_native_shop_confirmation_dialogue_closing`、`begin_native_shop_sell_confirmation_opening` |
| `native_class_ui_lifecycle.go`、`native_church_roster_ui.go`、`native_church_revive_ui.go`、`native_church_transfer_ui.go` | `native_church_ui/native_church_transitions.rs` 的共用段 `begin_church_list_opening`／`closing`（以 `ChurchListBind` 指定清單、回覆或不綁定）與 `begin_church_confirmation_opening`／`closing`、`begin_native_church_revive_choice_closing`、`begin_native_church_revive_success` |
| `native_shop_transaction_ui.go:171,260`、`native_shop_sell_ui.go:436` | `native_secret_shop_success_effect`（綁定成功演出時間軸）、`begin_native_shop_purchase_success`、`try_begin_native_shop_sell_success`（`inheritModernFacilitySuccess`） |

繪製端：`draw_native_class_ui_job`、`draw_native_shop_ui_job`、`draw_native_church_ui_job` 依 Go 的順序先試 HD 繪製（服務選單、確認、清單、成功演出、金幣滾動），失敗才畫原生畫格。

#### 忠實模式與每幀成本

Go 的綁定只看字型（`g.font.sf != nil`）與狀態，與 HD 開關無關，忠實模式也照樣預先建立描述。Rust 拿掉 `facility-hd-precompute-faithful-skip` 的提前返回，照 Go 做（`bind_modern_facility_service_menu` 以前在 HD 介面關閉時回 `None`）。綁定只讀狀態與原生畫格：不改工作的畫格、延遲、ACK、延續、交易、亂數、金幣或隊伍（測試以前後比對）。描述不進存檔、不影響節點。

- 一次綁定的成本：商店與教會的 26 種確認、回覆與清單工作，每次 3 到 10 毫秒（測試映像，優化建置；包含重組原生畫面十次上下與 HD 文字擷取）。綁定只在工作開始時執行一次，繪圖不重算。
- 每幀成本：忠實模式的繪製函式在清掉上一次紀錄之後，先看 `modern_story_portraits` 與 `modern_hd_text` 都是 `None` 就回 false，不比對畫格、不複製。Go 在那之前做的核對（`bytes.Equal` 畫格、調色盤）都是只回 false 的檢查，提前結束不改結果。
- 不深複製大型素材：`compose_modern_shop_list_marker` 只暫換 `shops[variant].background` 與 `portraits[variant]`、呼叫後放回，不複製整份商店素材（骨架版本曾複製整份 `NativeShopUIAssets`）；`capture_modern_facility_list_text` 就地換字型與十進位字模、收尾換回（Go 複製 `nativeClassUI` 結構）；物品列來源只留 `RawCells`（不帶字型與字串）；描述是 `Box`／`Arc`，繪圖時取出放回。
- 輸入稽核：忠實模式沒有新增欄位。`facility_success_presented`、`facility_service_menu_presented`、`facility_confirmation_presented`、`facility_reply_presented`、`church_confirmation_presented`、`facility_list_presented` 只在對應的 HD 繪製實際成功（`last_draw` 有值）之後出現，與 Go 相同；`facility_money_presented` 仍不寫。

#### 偏離 Go 的地方

- 描述由工作持有（`NativeClassUIJob::{service_menu, facility_list, church_confirmation}`、`NativeChurchUIJob::service_menu`），Go 靠工作指標辨識身分。Rust 以 `FacilityJobSlot`（`nativeShopUIJob` 或 `nativeClassUIJob`）與遞增的描述 `id` 取代：`activeFacilityListJob(owner) == job`、`plan.job`、`job.serviceMenu != d` 都成立與否由持有關係和 `id` 判定。繪圖時把描述 `take()` 出來、畫完放回，所有路徑都放回；`ModernFacilityListRoster` 記 `owner`、`id`、`frame`，圖層建構時回頭核對工作欄位。
- 字型身分（Go 比 `*Font`）改 `FacilityFontId`：同一份 TTF（`Arc` 位址）、基準尺寸、字級倍率。字級倍率改變時 Go 的指標不變而 Rust 視為不同字型，轉場退回原生畫格（失敗即關閉，原版畫格不變）。
- Go 的 `compose func() ([]byte, bool)` 方法值改成 `FacilityProducer` 列舉（`compose_facility_producer`），因為產生器需要 `&mut Game` 且分散在商店與教會的檔案；商店與教會各函式的模式檢查維持原樣，只把 `fn` 改 `pub(crate)`。
- Go 各呼叫端自選 `bindModernFacilityList` 或 `bindModernFacilityReply`；Rust 的商店清單開收框是共用段，`bind_modern_shop_job` 依模式選。兩個 Go 綁定函式的第一個 `switch` 都拒收對方的模式，所以結果相同。`beginNativeShopDialogueClosing` 另自建工作並綁定 `dialogue_only` 確認（金額不足走回覆）。
- `NativeFacilitySuccessStep` 的 `PartialEq` 不含描述的身分（只看描述是否存在與步驟自己的欄位）：同一條時間軸的步驟以 `Arc` 共用描述，`last_draw` 在 `Mutex` 內。
- `ModernHDFacilityDialogue.buttons` 改 `Option<Arc<ModernHDConfirmation>>`（描述與按鈕位置共用，不複製四個語系字型）；`ModernHDDialoguePanel` 補 `clip`、`white_delta`；`FullRewardPhase` 補 `FULL_REWARD_CHOICE`、`FULL_REWARD_CHOICE_CLOSING`。
- `native_secret_shop_success_effect` 改 `&mut self`（綁定要擷取原生畫面）。教會復活的時間軸一併回傳階段與白光量（`church_revive_timeline_with_stages`）。
- 名冊清單的 `final` 畫格在 F2 的人物位置換成面板底圖（Go `copy(final[at:at+24], d.panel.Pixels[...])`），HD 人物以 `AboveGame` 圖層貼上（`append_facility_list_roster_layers`，排在設施名冊圖層之後），只貼與面板可視範圍相交的部分。

#### F2 下畫 HD 的轉場

只開 HD 美術（`modern_story_portraits` 帶對應的設施場景）時：

| 擁有者 | 畫 HD 場景的轉場 |
|---|---|
| 商店（12、29、63） | 服務選單開收（含還原）、收件人／販賣／裝備／轉讓名冊與物品清單的開收、購買／裝備／販賣確認的選項開收與對話收合、金額不足與滿欄、無人可收、販賣清空、轉讓訊息的開收、成功演出（HD 頭像補丁與白光）與金幣滾動的最後一臉 |
| 教會（14） | 主選單開收（含還原）、狀態／轉讓／復活名冊與轉讓物品清單的開收、轉職與復活確認、復活與轉讓提示訊息的開收、復活成功演出（HD 頭像補丁與白光） |

酒店在 Go 沒有轉場工作（`native_hotel*.go` 不建立 `nativeClassUIJob`），Rust 同；酒店只有穩定畫面（第一片、第四片）。教會狀態檢視轉場（`statusText`）屬 #331，仍不建立描述。

#### 仍停在 `todo!` 的分支（已被取代：#330 第六片全部移植，見下一節）

| 位置 | 守門 | 可達性 | Go |
|---|---|---|---|
| `modern_hd_facility_list_transition.rs` `append_modern_hd_facility_list_text` | HD 文字層、`recipient_equipment` 清單轉場 | 只在 HD 介面 | `prepareModernHDShopComparison`（裝備比較圖示） |
| `modern_hd_facility_list_transition.rs` `modern_hd_facility_item_row_placements`、`modern_hd_church_fee_currency_placements` | HD 文字層、主題有十張 `uiPanelIcons` | 只在 HD 介面（Rust 的圖示載入器未移植，主題沒有圖示時回 `None`，轉場退回原生畫格，同 Go 載入沒有圖示的主題） | `modernHDFacilityItemRowPlacements`、`modernHDChurchFeeCurrencyPlacements` |
| `modern_hd_service_icons.rs` `guard_unloaded_ui_icons`（服務選單轉場呼叫） | HD 文字層、清冊宣告了 HD 圖示卻沒載入 | 只在 HD 介面 | `loadModernHDServiceIcon`、`loadModernUIPanelIcon` |
| `native_class_ui_lifecycle.rs` `expiry_text`、`status_text` | 描述存在 | 描述 Rust 不建立（#331） | `drawModernHDTransientExpiryMessage`、`drawModernHDStatusTransition` |

F2（只開 HD 美術）可達的範圍沒有 `todo!`。（已被取代：#330 第六片補了對話外框與確認按鈕的圖層，上表前三列的 `todo!` 也已移植。）當時另有不是 `todo!` 的缺口：外殼還沒有 HD 文字層的對話外框（`modernHDText.panels`）、確認按鈕（`modernHDText.choices`，`drawModernHDConfirmation`）圖層，資料完整（位置、`owner`、`locale`、字型）但沒有圖層畫它。

#### 測試

移植的 Go 測試：`TestModernHDServiceMenuSourceAndFallback`、`TestModernHDFacilityListTransitionSourceAndFallback`、`TestModernHDChurchListTransitionSourceAndFallback`、`TestModernHDFacilityReplySourceAndFallback`、`TestModernHDChurchConfirmationSourceAndFallback`、`TestModernHDFacilitySuccessSourceAndFallback`、`TestModernHDFacilitySuccessGoldInheritance` 的 CPU 部分（每個模式的綁定、凍結來源、各格的原生畫格與還原、失效條件）。未移植：全部 `*GPU*`、`*Prototype*` 與截圖收據。Rust 新增：忠實模式的綁定不改工作與畫面（與沒有字型的孿生遊戲逐格相同，涵蓋全部清單、確認、回覆、服務選單與成功演出）、F2 的遮罩與原生像素逐格核對（只有遮罩內畫原生像素）、名冊與按鈕圖層、HD 文字層的凍結問候語切分、成功頭像補丁與白光圖層、金幣滾動繼承、稽核紀錄、裝備比較 `todo!` 失敗即關閉、物品清單綁定。正式圖包的 `real_art_transitions_draw_over_the_scenes`（`tools/rust_r6_facility.sh`，該腳本現在另掛 Noto Sans CJK 並設 `FD2_REMAKE_ASSETS`）：商店三款（各 7 組）與教會（9 組）共 30 組轉場每一格畫出圖包的真實場景，成功演出四組用真實成功頭像組（補丁與白光量照步驟）。

驗證（2026-11-29，工作樹 `work/wt-bind`，建置目錄 `target-shop`）：

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 767 passed、0 failed、26 ignored（新增 25 個，另有 1 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 5 passed（含 `real_art_transitions_draw_over_the_scenes`） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |

`display_list_test.rs` 的 `direct_pix_sites_are_reviewed` 表新增 `modern_hd_service_menu_transition.rs`（2 處，複製出來的圖示，不是畫面目標）。第 2 到 30 章的受控重播沒有在這一輪跑（主迴圈執行）。

### R6 HD 圖示、物品列、整備介面（#330 第六片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版，工具列「介面」鈕只切標題選單，這一片都沒有動。HD 介面與 HD 文字層由測試設 `interface_mode = PLAYER_INTERFACE_HD`（`enable_hd_text`）驗證。只開 F2（HD 美術）時 `modern_hd_text` 與 HD 介面分支都不成立：新的圖層函式一開頭看 `modern_hd_text`，沒有就直接回傳；整備名冊的 HD 介面分支在 `interface_mode` 不是 HD 時不進入，原版與 F2 的畫格、狀態、延遲與 ACK 不變。

移植的 Go：

- `modern_hd_service_icons.go`：`loadModernHDServiceIcon`、`validateModernHDServiceIconGroup`；移除 `guard_unloaded_ui_icons`。
- `modern_hd_item_panel_icons.go`、`modern_hd_ui_embedded_icon.go`：面板圖示與內嵌人頭圖載入器、`paintModernHDItemPanelUpperIcons`、`paintModernHDItemPanelIcon`、`prepareModernHDItemPanelIcons`、`modernHDItemPanelIconSources`。
- `modern_hd_item_panel_values.go`、`modern_hd_item_panel_chrome.go`：單位面板上半部的標籤與血條、外框三張圖（整備的狀態面板與 #331 的單位狀態、道具面板共用）。
- `modern_hd_facility_item_rows.go`、`modern_hd_church_fee_currency.go`：物品列與教會費用的放置與 HD 文字層追加（穩定畫面與清單轉場）。
- `modern_hd_shop_comparison.go`：裝備比較標籤（穩定畫面與清單轉場）。
- `modern_hd_preparation_counts.go`、`_status.go`、`_cursor.go`、`_dialogue.go`、`_roster.go`、`_background.go`（`writes` 遮罩分支與 `modernTownTextOutsideWrites`）、`_transition.go`（HD 文字分支）。
- `modern_hd_facility_dialogue.go` 的 `choices` 分支（按鈕原生圖格逐像素核對後 `appendModernHDConfirmation`）。
- 外殼圖層：`appendModernHDDialogueChrome`、`drawModernHDDialogueChrome`、`patch`／`patchFor`／`goldPatchFor`、`appendModernHDConfirmation`、`drawModernHDConfirmation`（`buttonImage`、`labelLayout`）。圖層加在 `window_layers` 的設施名冊圖層之後（對話外框，再確認按鈕，同一個亮度群組），Go `DrawFinalScreen` 的順序。

#### 主題載入

`ModernStoryPortraitSet::load_ui_icon_art(catalog, root)` 是第四個獨立的清冊掃描（接在 `load_facility_art` 之後，`player_theme_loader` 呼叫），角色 `native_ui_icon_hd`：

- 契約字串、清冊雜湊、PNG 尺寸（格寬高乘 6）、索引化調色盤與全不透明（內嵌人頭圖例外，要有透明與不透明兩種）、原版圖格的描述（寬高、遮罩、`RawCell` 摘要）都照 Go 檢查；載入在一份暫存集合上做，面板圖示總數必須是 0 或 10、服務圖示 0 或 40，全部通過才併回主題，任何一項失敗都不改主題（`has_hd` 也不變）。
- 原版來源（資源描述檔雜湊與 FDOTHER #5 圖格）以 `UiIconSources` 快取，每個來源只讀一次。Go 每張圖示各讀一次。

#### 偏離 Go 的地方

- `ItemPanelSource{record, base, item_rows, assets}` 借用素材，取代 Go 的 `*nativeUnitStatusData`（只讀的部分）；`prepare_modern_hd_item_panel_icons`、`_values`、`_chrome` 的 `d.itemIcons`／`itemValues`／`itemChrome` 凍結快取改以 `frozen` 參數傳入，呼叫端（整備狀態面板）把結果存在 `Game.prep_status_hd`。`ModernHDItemRowLabels` 只有型別，`prepareModernHDItemRowLabels` 屬 #331。
- 教會物品列的原生來源（FDOTHER #5 圖格與效果列）改為 `Game::church_item_sources`（`OnceLock<Arc<..>>`）遊戲層快取；Go 每次呼叫重讀。
- 快取鍵一律是 Rust 自己的位元組雜湊加 `FacilityFontId`（同一份 TTF 位址、基準尺寸、字級倍率）；物品列、比較標籤、人數面板、狀態面板、整備對話框的凍結材質都以它判定重用。Go 的字型身分是指標。
- 對話外框與確認按鈕的貼圖以內容鍵快取在 `Game.modern_hd_panel_cache`（`ModernHDPanelCache`，兩個各 24 筆的 `Mutex` 表）：外框是（外框封印、尺寸、金框或薄框）；按鈕是（原生配色、語系、選項、位移、字級倍率位元、標籤、字型位址）。Go 把貼圖存在外框與按鈕擁有者上，依擁有者指標判斷是否重傳。
- `ModernHDDialoguePanel` 補 `status`（玩家狀態窗開著時只留狀態面板）與 `values`（數值層，與外框同一個子範圍）。圖層可見範圍由 `rect×6` 與 `clip×6` 對畫面取交集；`physical_rect` 不是 3 的倍數時改畫進 1920×1200 的離屏面，與 Go 在實體像素上貼的位置一致（#331 第二片，見「故事對白」一節的外框範圍核對）。
- `paint_modern_battle_panel_ink` 是 `drawModernBattlePanelInk` 的畫字版（陰影 `RGBA{12,22,38,A}` 偏 (2,2)，再畫墨色，裁在矩形內）。戰鬥面板仍用只量字級的 `draw_modern_battle_panel_ink`（KNOWN_DIFFERENCES `panel-ink-measure-only` 保留），不改忠實模式的成本與行為。畫字走新增的 `TextMeasure::draw_ink` 與 `go_x_image_font::draw_string_over_rgba`，公式與 Go `drawGlyphOver` 相同（在 Go 的 `fd2-go-test-local` 映像讀過 `image/draw` 原始碼核對），字形覆蓋率用 zeno，與 Go `vector` 的差異同 KNOWN_DIFFERENCES `ttf-raster-coverage`。
- 人數面板的標籤與內嵌人頭圖用 `go_draw_over` 重現 Go `drawCopyOver`。
- 整備對話框的 `prepare_modern_hd_preparation_dialogue` 收各個欄位（素材、調色盤、字型、快取槽）而不是 `&mut self`：轉場的素材是工作快照，與可變借用的字型、快取欄位互不重疊。
- 外殼 `Picture` 新增 `pixels_mut()`，`.pix` 的稽核表（`direct_pix_sites_are_reviewed`）不變：新增的讀取一律改走 `read_pixels()`，寫入走 `pixels_mut()`。
- `modern_hd_ui_embedded_icon_test.rs` 沒有獨立測試（內嵌圖示的載入器契約測試在 `modern_hd_item_panel_icons_test.rs`）。

#### 整備的 HD 介面

| 畫面 | HD 介面（`interface_mode = HD`）下的行為 |
|---|---|
| 名冊階段 | 人數面板兩個（第一個帶 516×516 的標籤與人頭圖，第二個是原生畫面）、狀態面板（需要主題的十張面板圖示，缺了保留原生面板）；游標是 144×144 金框貼圖，沒有主題人物時選取的那一格以原生配色重畫（`native`）；有主題時游標加 HD 人物 |
| 提示、確認、必要角色提示 | 金色外框（`gold`）加兩顆按鈕（必要角色提示只有外框）；語系不支援時外框與按鈕都不放，原生對話框照畫 |
| 轉場每一格 | 外框隨位移，按鈕在開框第 6 格起、收框前四格出現；畫格是原生畫格的 HD 文字擷取，配方無效時畫原生畫格並照常確認 |
| 疊在城鎮上 | 城鎮文字依整備面板的寫入遮罩（`writes`，compose(0) 與 compose(255) 相同的像素）切開後併進文字層，整備自己的擷取文字跟在後面；來源不符或合成失敗時兩份擷取都清空 |

#### 每幀成本

- 圖示、物品列、費用、比較標籤、人數面板、狀態面板、整備對話框的材質都在來源或字型改變時才重做，快取命中只剩雜湊核對。不深複製大型素材：`ItemPanelSource` 借用；面板與按鈕貼圖以 `Arc` 共用，外殼依位址決定是否重傳。
- 實測（`real_art_preparation_hd_interface_uses_the_registered_icons`，測試映像的偵錯建置，真實圖包與原版素材）：`prepare_modern_hd_preparation_counts` 0.087 ms、`prepare_modern_hd_preparation_status` 0.677 ms、`prepare_modern_hd_preparation_roster` 0.010 ms、整個 `draw_native_preparation` 加 `window_layers` 11.4 ms。
- 已知的每幀成本（沿 Go）：`NativeTownFrameSource::compose` 每次呼叫複製整份 `NativeTownAssets` 場景（第一片起就有）；HD 文字背景分支為了求 `writes` 遮罩，每幀多做兩次整備合成（compose(0)、compose(255)），Go 同。尚未優化。

#### 載入量測

正式 HD 圖包，優化建置（`tools/rust_hd_load_measure.sh`，`measure_theme_load_phases`，每項測試各一個程序）：

| 階段 | 時間 | RSS（累計） |
|---|---|---|
| `story_portraits` | 0.172 s | 50 MiB |
| `map_art` | 0.623 s | 166 MiB |
| `facility_art` | 0.443 s | 257 MiB |
| `ui_icon_art`（本片新增） | 0.026 s | 262 MiB（+5 MiB） |
| `opening` | 0.637 s | 265 MiB |
| 合計 | 1.901 s | 265 MiB（峰值 265 MiB） |

`measure_theme_load_whole`（`load_theme_art`，載入後丟棄）：1.524 s，載入後 RSS 168 MiB，峰值 264 MiB。圖示階段只讀 FDOTHER #5 與十張面板圖、四十張服務圖、一張人頭圖，占整個主題載入的 1.4%；原版來源只讀一次。偵錯建置的 `real_art_ui_icons_load_from_the_private_pack` 量到 0.032 s。

#### 仍停在 `todo!` 的分支（開關打開後仍走得到；#331 與後續）

#330 範圍（設施與整備）沒有 `todo!`。下列的守門都是 `modern_hd_text.is_some()` 或 `modern_hd_interface_enabled()`，F2（只開 HD 美術）可達的範圍沒有；`native_class_ui_lifecycle.rs` 的 `expiry_text`、`status_text` 與 `native_item_panel_ui.rs`、`native_player_input.rs` 的狀態與道具面板是描述 Rust 還不建立。

| 位置 | Go |
|---|---|
| `native_story_dialogue.rs` 888、990 | 故事對白文字層與對白框（`modernHDStoryTextFrame`、`presentNativeStoryDialogueFrame`），外框與確認按鈕的圖層已由本片提供 |
| `action_overlay_runtime.rs` 882、885、888 | （已被取代：#331 第一片移植獎勵訊息與完整獎勵，系統確認框仍是 `action_overlay_runtime.rs` 825、881）系統確認框、獎勵訊息、完整獎勵（`drawModernHDSystemConfirmation`、`drawModernHDRewardMessage`、`drawModernHDFullReward`），按鈕圖層已提供 |
| `native_item_panel_ui.rs` 229、`native_player_input.rs` 266 | （已被取代：#331 第一片）單位狀態與道具面板（`preflightModernHDItemPanel`、`drawModernBattlePlayerStatus`），圖示、數值、外框材質已提供 |
| `native_class_ui_lifecycle.rs` 186、210 | （已被取代：#331 第一片）到期框、狀態轉場（`drawModernHDTransientExpiryMessage`、`drawModernHDStatusTransition`） |
| `native_player_movement.rs` 191 | `prepareModernHDMovementPanel` |
| `main.rs` 12153、12156、12204 | 指令環（`drawModernHDMapRing`、`drawModernNativeMapRing`、`drawModernActionIcon`） |
| `native_command9_player_presentation.rs` 225、241、`native_ch28_post_present.rs` 276、378、`native_ch20_sky_key.rs` 304、430、`native_field_event61.rs` 125、267、`modern_hd_player9_map.rs`、`modern_hd_compound_map_source.rs` | HD 地圖人物與特殊幀（`drawPreparedModernHDMapFrame` 與各 `prepareModernHD*`） |
| `modern_hd_battle_runtime.rs`、`native_physical_body.rs` 583、`native_palette_ramp.rs` 190、`present.rs` 195、327、413、421、455 | HD 戰鬥與物理演出、索引轉場 |
| `title.rs` 802 | `drawModernHDTitleMenuItem` |

#### 測試

移植的 Go 測試（CPU 部分）：`TestModernHDPanelIconsAssetLoader`、`TestModernHDServiceIconsRejectCorruptAssets`、`TestModernHDServiceIconsSourceAndPublication` 的清冊發布、`TestModernHDUIEmbeddedIconLoaderContract`、`TestModernHDPanelIconsSourcesAndLayout`、`TestModernHDPanelIconsFreezeAndAtomicTheme`、`TestModernHDFacilityItemRowsSourceAndFallback`、`TestModernHDFacilityItemRowsFontMaterial`、`TestModernHDChurchFeeCurrencySourceAndFallback`、`TestModernHDShopComparisonSourceAndFallback`、`TestModernHDDialogueChromeSourceAndPatch` 的貼片比對、`TestModernHDPreparationStableFramesRestoreNativeAssets`、`TestModernHDPreparationCursorSourceAdapter` 與 `verifyPreparationCursorCPU`、`TestModernHDPreparationTownTextWriterMaskKeepsLayout`、`TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob`、`TestModernHDPreparationWholeJobMatchesNativeFrames` 與 `verifyPreparationDialogueCPU` 的 HD 文字部分，以及人數與狀態面板的來源核對。

未移植：全部 `*GPU*`、`*Prototype*` 與截圖收據。

Rust 新增：面板圖示、服務圖示、不完整的群組與內嵌圖示契約的各種壞清冊項目，載入失敗都不改主題（`has_hd` 也不變）；`paint_modern_battle_panel_ink` 的畫字；對話外框與確認按鈕的圖層（位置、`clip`、`status`、數值層、白光、快取重用、字級倍率改變重畫）；整備名冊計畫在「有無主題人物、有無 HD 介面」四種組合的圖層與原生選取格像素；游標材質與獨立規則逐點比對；原版與 F2 的穩定畫面沒有新圖層。

正式 HD 圖包的 `#[ignore]` 測試（`tools/rust_r6_facility.sh`，過濾 `real_art_`）：`real_art_ui_icons_load_from_the_private_pack`（50 張圖示加內嵌人頭圖、描述與原版圖格對照，量載入時間與記憶體）、`real_art_item_rows_and_church_fee_use_the_registered_icons`、`real_art_preparation_hd_interface_uses_the_registered_icons`（含每幀成本）。

驗證（2026-11-29，工作樹 `work/wt-icons`，建置目錄 `target-shop`）：

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 805 passed、0 failed、29 ignored（相對第五片的 767 項新增 38 個、3 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 8 passed（原有 5 項加 `real_art_ui_icons_load_from_the_private_pack`、`real_art_item_rows_and_church_fee_use_the_registered_icons`、`real_art_preparation_hd_interface_uses_the_registered_icons`） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |
| `tools/rust_hd_load_measure.sh` | 見「載入量測」 |

第 2 到 30 章的受控重播沒有在這一輪跑（主迴圈執行）。原版與 F2 的畫面不變靠現有測試保證（原版與 F2 的整備、設施、商店、教會畫格測試全數通過，沒有新增可達的 `todo!`）。

### R6 HD 單位狀態、道具面板、到期框與獎勵（#331 第一片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版，工具列「介面」鈕只切標題選單，這一片都沒有動。HD 介面與 HD 文字層由測試設 `interface_mode = PLAYER_INTERFACE_HD`（`enable_hd_text`）或直接給 `modern_hd_text` 驗證。只開 F2（HD 美術）時沒有 HD 文字層：狀態面板與道具面板的區域照原生像素以 2 倍畫，只多疊 HD 頭像；到期框與獎勵的原生對話框像素蓋在凍結的 HD 世界上，外框與文字沿原生。原版（F2、F11 都關）的每個新分支都在 `modern_story_portraits`、`modern_hd_text` 或 `modern_hd_interface_enabled()` 之後，畫格、狀態、延遲與 ACK 不變。

移植的 Go：

- `modern_hd_panel_transition.go` 全部：`snapshotNativeStatusTransition`（帶來源畫格與狀態資料）、`nativeStatusTransitionPass`、`modernHDPanelRegionText`、`composeModernHDUnitStatus`、`drawModernHDStatusRegions`、`drawModernHDStatusTransition`、`drawModernBattlePlayerStatus`。
- `modern_hd_status_text.go`：`drawModernHDUnitStatus` 與 `nativeUnitStatusData` 的四個凍結快取（`itemChrome`、`itemValues`、`rowLabels`、`itemIcons`，`Arc` 共用）。
- `modern_hd_panel_portrait.go`：`addModernHDPanelPortrait`（頭像裁切跟著 memmove 的實際目的地）。
- `modern_hd_item_row_labels.go`：`modernHDItemRowLabelsSeal`、`prepareModernHDItemRowLabels`（物品列「+AP／+DP／+HP／+MP」與指令列「-MP」標籤）。
- `modern_hd_item_panel_chrome.go` 其餘：`ensureModernHDItemPanelChrome`、`preflightModernHDItemPanel`、`modernHDItemPanelPlacements`、`appendModernHDItemPanelChrome`、`stageModernHDItemPanels`。
- `modern_hd_item_text.go`：`nativeItemPanelTextData`、`prepareNativeItemPanelText`、`publishNativeItemPanelPixels`、`composeModernHDItemPanel`、`clearModernHDTextRegion`。接線：`prepareNativeItemPanelMode`、`refreshNativeItemPanelMode`、`drawNativeItemPanel`、`beginNativePlayerStatus`、`drawNativePlayerStatus`、`beginNativeChurchStatus` 與教會狀態的三種轉場快照、`drawNativeChurchStatus`、`drawNativeClassUIJob` 的狀態轉場分支。
- `modern_hd_transient_expiry.go` 全部（`stageModernHDTransientExpiry` 見下）：`composeNativeTransientExpiryFrame`（`compose_native_transient_expiry_with_font`）、`newNativeTransientExpiryPresentation`、`prepareModernHDTransientExpiryWorld`、`preflightModernHDTransientExpiry`（預覽鏈）、`modernHDTransientExpiryRegion`、`modernHDTransientExpiryPortraitAllowed`、`drawModernHDTransientExpiryMessage`。接線：`beginNativeTransientPhases` 的預檢、`runExpiry` 建立到期呈現、`drawNativeClassUIJob`、對話頭像的隱藏條件（`window_overlay_brightness`）。
- `modern_hd_reward_message.go` 全部：`prepareModernHDRewardWorld`、`modernHDRewardRegion`、`drawModernHDRewardMessage`；接線：`beginNativeDeathRewardMessage`、`acknowledgeNativeDeathRewardMessage`（開框、關框的工作序號）、`drawNativeSystemEndTurn`。
- `modern_hd_full_reward.go` 全部：`modernHDFullRewardSeal`、`bindModernHDFullReward`、`modernHDFrame`、`fullRewardFrameAt`、`prepareModernHDFullRewardWorld`、`modernHDWrittenRuns`、`modernHDSubtractRect`、`drawModernHDFullReward`，補上 `fullRewardResponse` 常數；接線：`runPendingNativeDeathRewards` 建立 `prompt.hd`、`beginNativeDeathRewardSelectorCancel`、`confirmNativeSystemEndTurn` 的收合與放棄回覆的綁定、`stepNativeSystemEndTurn`。
- `modern_hd_map_gpu.go` 的 `drawModernHDMapFrame` 與 `modern_hd_map_runtime.go` 的 `modernHDMapFrameAdmission`：到期框、完整獎勵、獎勵訊息凍結的世界直接畫（`drawPreparedModernHDMapFrame(frame, false)`），並准入。
- `player_interface.go` 的 `hdPresentationEnabled`。

#### 凍結的 HD 世界（偏離 Go）

Go 的到期框、獎勵訊息與完整獎勵在建立時以 `freezeNativeCommand9MapInput` 凍結 `nativeMapFrameSource`（借用素材的 `NativeFrameInput`）、包成 `modernHDCompoundMapScene`，再由 `prepareModernHDCommandSteadyStage` 重做 HD 世界。這一串（`freezeCompoundMapInput`、`newModernHDCompoundMapScene`、`validate`、`digest`）屬 #334，Rust 的 `NativeFrameInput` 不能存進 `Game`，本片沒有移植。改法（`modern_hd_steady_world.rs`）：

- 每次穩定合成（不走行、沒有回合橫幅，與 Go 發布 `nativeMapFrameSource` 的條件相同）且主題有 125 組 HD 地圖人物，`compose_native_map_frame_buffers` 把當時準備好的 HD 世界連同原生 VGA 畫格記進 `Game.native_map_hd_steady`（`prepare_hd_map` 的結果；失敗時記錯誤，凍結時才回報，同 Go 的 `scene.err`）。已經在 Draw 內合成 HD 世界時直接取同一張，不重做。
- 凍結（`freeze_modern_hd_steady_world`）核對記下的 VGA 與呼叫端的來源相同（Go `bytes.Equal(vga, g.nativeMapVGA)`），補原生邊框（用凍結時的色盤）與 `overlays_above_ui`（`prepareModernHDCommandSteadyStage` 的結尾）。
- 世界在合成當下用合成當下的色盤準備，Go 在凍結時用當時的色盤重準備；兩者之間色盤不變時相同（獎勵訊息與完整獎勵都是剛合成完就凍結）。`validate` 的重組比對不做，因為世界直接來自那次合成。
- 主題身分：Go 比 `*modernStoryPortraitSet` 指標，Rust 比 `Game.modern_theme_epoch`（發布主題、關閉主題各加一）。演出持有的 `theme` 是建立時的 `modern_theme_token()`（沒有主題是 0），不符的世界不畫、不准入。Go 的 `applyTheme` 對進行中的演出用凍結來源重做世界（`stageModernHDTransientExpiry`、`prepareModernHDRewardWorld`／`prepareModernHDFullRewardWorld` 的 `set` 參數），Rust 沒有凍結來源，所以演出進行中換主題時舊世界作廢，剩下的畫格畫原生對話框全畫面（失敗即關閉的退路，不畫近似畫面）。演出一結束下一個演出用新主題。`stageModernHDTransientExpiry` 因此維持 `r8`。
- 預覽（`nativeTransientFocusPreview`）把 `native_map_hd_steady` 一併存回（`NativeTransientPreviewSaved`）。

#### 其他偏離 Go 的地方

- `ModernHDFullReward` 沒有 `scene` 與 `ui`：`ui`（Go 指向 `g.nativePreparationUI`）改讀 `self.native_preparation_ui`，封印含確認按鈕圖格像素；`job` 是工作序號。`prepareModernHDFullRewardWorld` 只移植建立時的檢查（外框、確認按鈕、封印、頭像、世界來源），換主題時對 `state`、`job`、開框畫格的逐項比對隨世界重做一起不移植。
- `NativeClassUIJob` 新增 `serial`（`Game::next_native_class_job_serial`）：Go 以 `*nativeClassUIJob` 指標辨認「哪個擁有者的工作」，Rust 的工作不共用，擁有者記下建立時取的序號（獎勵訊息的 `opening_job`／`closing_job`、完整獎勵的 `hd.job`）。
- `NativeDeathRewardUIState` 在 Rust 有兩份（`native_death_reward_ui` 與結束回合狀態的 `death_reward`），完整獎勵的綁定同時更新兩份；繪製讀結束回合那份（Go 是同一個指標）。`prompt.hd` 只在 HD 呈現開著時建立（忠實模式不讀它、也不會失敗）；到期呈現照 Go 一律建立。
- 狀態資料以 `&mut NativeUnitStatusData` 傳入（Go 的指標，函式寫它的凍結快取）：呼叫端先把資料從擁有者取出（`native_player_status`、`native_item_panel_text`、`church_status_data`、教會工作的 `status_text`），用完放回。
- `stageModernHDItemPanels` 回傳 `StagedItemPanels`（`publish`）；Rust 的主題發布（`install_modern_theme_art`）在備好主題之後、發布之前呼叫，失敗時主題不變；關閉主題時 HD 介面開著才備（`interfaceThemeForArt(nil)`）。`player_interface.go` 的 `setInterfaceMode` 屬下一片。
- `drawNativeItemPanel` 的 `loadErr` 守門（Go 在任何模式 `loadErr` 非空就回 false）只在 HD 呈現開著時生效，忠實模式維持原本的畫法，不讓殘留的錯誤訊息擋掉原版面板。
- `ModernHDItemRowLabels` 的標籤迭代順序依索引遞增（Go 是 `map` 隨機）。`ItemPanelSource` 加 `command_ids`、`command_book`。
- 沒有移植：`modern_hd_item_map.go`（AI 物品使用的地圖演出，屬 #332）、`rebuildNativeItemPanelContents`（商店裝備面板，`r8`；移植時要補寫 `native_item_panel_text`）。

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `hd-world-from-steady-compose` | 到期框、獎勵訊息與完整獎勵的 HD 世界取最近一次穩定合成準備好的世界，不經凍結輸入與 `modernHDCompoundMapScene` | 色盤在合成與凍結之間改變時，世界仍是合成當下的色盤（目前三個呼叫端都是剛合成完就凍結） |
| `hd-world-theme-switch-invalidates` | （已解除：R6 開關前）演出進行中換主題，舊世界作廢，不替新主題重做 | 該演出剩下的畫格畫原生對話框，下一個演出用新主題 |
| `class-job-serial` | `*nativeClassUIJob` 指標相等改工作序號 | 等價 |
| `death-reward-prompt-two-copies` | `nativeDeathRewardUI` 與結束回合狀態各一份提示，綁定同時更新 | 等價 |
| `item-panel-load-err-guard-hd-only` | `drawNativeItemPanel` 的 `loadErr` 守門只在 HD 呈現開著時生效 | 只影響忠實模式下殘留的 `loadErr` |

#### 每幀成本

- 單位狀態與道具面板在 HD 文字層開著時每幀重合成（Go 同）：`compose_modern_hd_unit_status` 與 `compose_modern_hd_item_panel` 複製一份 `NativeItemPanelDataAssets` 給擷取字型用（`modern_hd_church_item_assets` 取走所有權）。四個凍結快取（外框、數值、列標籤、圖示）在來源封印沒變時沿用同一份 `Arc`，每幀只算封印的雜湊。只開 F2 時沒有 HD 文字層，這兩個函式第一行就返回。
- 穩定合成多準備一張 HD 世界（只在 HD 地圖美術開著且不是 Draw 內合成時；Draw 內合成本來就準備，只多複製一次 `ModernHDMapFrame`，內含的圖以 `Arc` 共用）。
- 凍結世界每次只複製一次框架與背景。獎勵訊息與完整獎勵的畫格每幀由原生產生器重播（Go 同），遮罩（完整獎勵）每幀兩次重播。

#### 仍停在 `todo!` 的分支

只開 F2 可達的範圍：單位狀態、道具面板、教會狀態檢視、到期框、獎勵訊息、完整獎勵沒有 `todo!`。系統確認框（`modern_hd_system_confirmation`）的建立在 `main.rs` 之外沒有呼叫端，`NativeSystemEndTurnUIState.hd` 一律是 `None`，`action_overlay_runtime.rs` 的兩處 `todo!`（`bindModernHDSystemConfirmation`、`drawModernHDSystemConfirmation`）只有建立後才走得到。

開關打開後整體仍走得到的 `todo!`（下一片與後續）：

| 位置 | Go | 歸屬 |
|---|---|---|
| `action_overlay_runtime.rs` bind、draw 兩處 | `bindModernHDSystemConfirmation`、`drawModernHDSystemConfirmation` | #331 下一片 |
| `native_system_info_ui.rs` | `drawModernHDSystemInfoUI`（HD 介面） | #331 下一片 |
| `native_player_movement.rs` 191 | `prepareModernHDMovementPanel`（HD 介面） | #331 下一片 |
| `native_story_dialogue.rs` 345、521、888、990 | 故事對白的 HD 外框與文字層 | #331 下一片 |
| `title.rs` 802 | `drawModernHDTitleMenuItem` | #331 下一片 |
| `main.rs` 11004 | `prepareModernHDMapHUDPanel`（HD 介面的地圖 HUD） | #331 下一片或 #332 |
| `main.rs` 8893、8915、9914、12175、12178、12226 | 列震動、索引轉場、戰鬥狀態欄、指令環 | #332 |
| `present.rs`、`modern_hd_battle_runtime.rs`、`native_physical_body.rs`、`native_palette_ramp.rs`、`modern_hd_indexed_transition.rs` | HD 戰鬥與索引轉場 | #333、#332 |
| `native_command9_player_presentation.rs`、`native_ch28_post_present.rs`、`native_ch20_sky_key.rs`、`native_field_event61.rs`、`modern_hd_player9_map.rs`、`modern_hd_compound_map*.rs`、`modern_hd_commands10_12_map.rs` | HD 指令演出與特殊幀（含 `modernHDCompoundMapScene`） | #334 |

（已被取代：#331 第二片移植系統確認框、戰場資訊、移動面板、故事對白與標題選單，這張表的前五列只剩地圖 HUD 與 #332 以後的項目，見「#331 第二片」一節。）

#### 測試

移植的 Go 測試：`TestModernHDTransientExpiryNativeCoverage`、`TestModernHDTransientExpiryRejectsBeforeCountdown`、`TestModernHDTransientExpiryNativeChain`、`TestModernHDRewardPanelCoverage`、`TestModernHDRewardTextAndNativeAssets`（繪製部分）、`TestModernHDFullRewardGlyphClears`、`TestModernHDFullRewardChromeRejectsBeforeQueue`、`TestModernHDFullRewardQuestion` 的回覆逐格揭露部分，以及狀態與道具面板的 `TestModernHDStatusSnapshotMatchesLegacyComposition`、`TestModernHDStatusChurchAndPlayerKeepIndexedTransitions`、`TestModernHDPanelRegionsMoveBothTextAndClip`、`TestModernHDStatusTransitionsKeepSnapshotAndIndexedCache`、`TestModernHDStatusSnapshotKeepsEmptyCommandCache`、`TestModernHDItemEveryTransitionPassHasTranslatedText`、`TestModernBattleStatusPreservesUncoveredTextAndFaithfulCache`、`TestModernHDItemSelectionUsesRawSlotsAndKeepsIndexedCache`、`TestModernHDItemEmptyAndEquipRollbackKeepSnapshot`（空面板半段）、`TestModernHDItemOcclusionKeepsExactlyTheOuterArea`、`TestModernHDRowLabelSourcesAndLayout`、`TestModernHDRowLabelFreezeAndAtomicTheme`、`TestModernHDItemPanelChromeFreezeAndStaging`。
未移植：全部 `*GPU*`（含 `TestModernHDItemPanelStatusGameGPU`）、`*Prototype*` 與截圖收據；`TestModernHDRewardTextAndNativeAssets` 結尾與 `TestModernHDFullRewardSource` 對 `applyTheme` 的逐項比對（Rust 不替進行中的演出重做世界）；`TestModernHDItemEmptyAndEquipRollbackKeepSnapshot` 的商店裝備半段（`rebuildNativeItemPanelContents`，`r8`）。 逐項比對在「R6 開關前：單位登場、切換重新準備與 restage」由 `stage_modern_hd_*` 與 `real_art_*_restages_when_the_theme_switches` 涵蓋。

Rust 新增：
- 凍結世界：到期框、獎勵訊息、完整獎勵的世界取自穩定畫格，主題序號改變後作廢；到期框頭像只在主題相符時不被暫時介面隱藏。
- 只開 F2：狀態面板、道具面板的原生像素加 HD 頭像；獎勵訊息在沒有完整 HD 世界時保留原生全畫面，世界不完整時報錯而不畫近似畫面。
- HD 介面：狀態面板三塊外框（`status`）、數值層與外殼圖層，玩家狀態窗開著時 `status` 以外的面板隱藏；凍結外框跨幀沿用同一份 `Arc`；完整獎勵各階段的工作綁定（兩份提示一致）。
- `real_art_*`（正式 HD 圖包，`tools/rust_r6_facility.sh`）：`real_art_reward_message_draws_over_the_frozen_hd_world`、`real_art_full_reward_prompt_draws_over_the_frozen_hd_world`、`real_art_expiry_draws_over_the_frozen_hd_world`，逐幀確認畫的是凍結世界，獎勵訊息在換主題後世界作廢。這三項另需原版 FLAME2（`FD2_FLAME2_DIR`），`rust_r6_facility.sh` 因此多掛一個唯讀目錄。

驗證（2026-11-29，工作樹 `work/wt-status`，建置目錄 `target-shop`）：

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 832 passed、0 failed、32 ignored（相對第六片的 805 項新增 27 個、3 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 11 passed（原有 8 項加三項 `real_art_*`） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |

第 2 到 30 章的受控重播與 `fd2-app` clippy 沒有在這一輪跑（`fd2-app` 未改）。原版與 F2 的畫面不變靠現有測試保證（原版、F2 的整備、設施、商店、教會、玩家狀態、道具面板、到期與獎勵畫格測試全數通過）。

### R6 HD 系統確認框、戰場資訊、移動面板、故事對白與標題選單（#331 第二片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版、工具列「介面」鈕只切標題選單（`hd_title_menu`），這一片都沒有動。HD 介面與 HD 文字層由測試設 `interface_mode = PLAYER_INTERFACE_HD`（`enable_hd_text`）或直接給 `modern_hd_text` 驗證。原版（F2、F11 都關）的每個新分支都在 `hd_presentation_enabled()`、`modern_hd_text` 或 `modern_hd_interface_enabled()` 之後：確認框不建立 `hd`、不綁定、不畫；戰場資訊不預備 HD 圖；移動面板畫原生像素；故事對白不加文字列與面板；標題選單畫原圖。畫格、狀態、延遲與 ACK 不變。

移植的 Go：

- `modern_hd_system_confirmation.go` 全部：`systemConfirmationProducer`（Rust 回傳列舉，`question`、`response` 兩個方法是那一對閉包）、`treasureConfirmationSourceSeal`、`systemConfirmationSourcePortrait`、`systemConfirmationSeal`、`freezeModernHDSystemConfirmation`、`frame`（`modern_hd_system_confirmation_frame`）、`prepareModernHDSystemConfirmation`、`bindModernHDSystemConfirmation`、`drawModernHDSystemConfirmation`。呼叫端：`beginNativeSystemEndTurn` 等五個入口共用的 `begin_native_system_confirmation`（收框前凍結、收框後綁定）、`beginNativeTreasurePrompt`、`bindNativeSystemEndTurnHD`、`drawNativeSystemEndTurn`；`modernHDMapFrameAdmission` 與 `drawModernHDMapFrame` 補上系統確認框的世界（Go 順序的第一個分支）。
- `modern_hd_system_info.go` 全部：`modernSystemInfoLines`、`freezeModernHDSystemInfo`、`compose`、`prepareModernHDSystemInfo`、`stageModernHDSystemInfo`、`drawModernHDSystemInfoUI`、`drawModernHDSystemInfo`（圖層版 `append_modern_hd_system_info_layers`），加 `native_system_info_locale.go` 的 `localizeSystemInfo`。呼叫端：`prepareNativeSystemInfoUI`、`drawNativeSystemInfoUI`、`install_modern_theme_art` 與關閉主題的預備。
- `modern_hd_movement_panel.go`：`prepareModernHDMovementPanel`、`preflightModernHDMovementPanel`、`drawModernHDMovementPanel`（圖層版 `append_modern_hd_movement_panel_layers`，在面板群的第一個）。呼叫端：`drawNativeMovementPanel`。
- `modern_hd_story_text.go`：`modernHDStoryTextFrame`。`modern_hd_dialogue_chrome.go`：`prepareModernHDStoryDialogueChrome`。`modern_hd_timed_dialogue.go`：`presentNativeStoryDialogueFrame` 的外框面板分支（`modernHDTimedDialogueEligible`、`freezeModernHDTimedDialogue`、`modernHDTimedDialoguePixels` 早已在 `native_level_up_dialogue.rs`、`native_story_dialogue.rs`，這一片只補登狀態）。呼叫端：`prepareNativeDialogueFrames`、`drawNativeStoryDialogue`，以及 `main.go:10043` 的舊式對白框外框（`draw_legacy_story_dialogue`）。
- `modern_hd_title_interface.go` 其餘函式：`valid`、`titleMenuHDRuns`、`drawModernHDTitleMenuItem`、`appendModernHDJSONLoadFrame`、`preflightModernHDTitleInterface`（`titleChromeHDValid` 與 `titleJSONChromeHDValid` 早已是 `title_slot_chrome_valid`）。呼叫端：`draw_title` 的選單項、JSON 讀檔槽的後備畫面。另外補上 `native_load_slots_ui.go` 的 `drawNativeLoadSlots` 的 HD 文字擷取分支（原先沒有 `todo!`，HD 介面下靜默缺文字層）。

#### 系統確認框

| 項目 | 作法 |
|---|---|
| 建立 | 只在 `hd_presentation_enabled()` 時凍結：外框（`freeze_modern_hd_dialogue_chrome`）、確認按鈕、來源封印、講者（一般 75，寶箱用 `BattleFig`）；驗證問句與兩份回覆都能由原生產生器重播；HD 介面時再核對兩個回覆的每個字模都有 HD 字（擷取字型的 `writes` 與文字列成對）。失敗寫 `load_err` 並讓呼叫端不開確認框（同 Go） |
| 世界 | 只開 F2（`modern_story_portraits`）時取最近一次穩定合成的 HD 世界，核對 VGA 同 `s.source`、講者有 HD 頭像、主題有 125 組 HD 地圖人物；任何一項不成立失敗即關閉 |
| 綁定 | 開框、選擇收框、回覆、結尾收框各階段在工作建立後呼叫 `bind`，以工作序號（`NativeClassUIJob::serial`）綁定，`kind` 記階段 |
| 繪製 | 每幀以原生產生器重播（`frame`）。有 HD 世界時只留原生對話框實際寫入的像素（同一產生器在 0 與 255 兩種底色上各畫一次，相同處才是寫入），否則 `present_native_class_frame`。HD 文字層開著時對白文字改成文字列、外框隨位移、兩顆確認按鈕進圖層；講者的 HD 頭像鏡像放在 `modern_hd_overlay` |
| 地圖層 | `presented_modern_hd_world` 與 `modern_hd_map_frame_admission` 的第一個分支：確認框的世界與目前主題相符時直接畫它，不再合成新畫格 |

#### 偏離 Go 的地方

- 世界取穩定合成的 HD 世界，不經 `freezeNativeCommand9MapInput`、`modernHDCompoundMapScene` 與 `prepareModernHDCommandSteadyStage`（同第一片）。`scene` 欄位沒有；`validate` 與 `bytes.Equal(s.source, h.scene.vga)` 由 `freeze_modern_hd_steady_world` 的 VGA 核對取代。
- `ModernHDSystemConfirmation.ui` 不保存，重播讀 `native_preparation_ui`；封印含該素材的內容。`job` 是工作序號，`theme` 是主題序號。封印是 Rust 自己的位元組序列。
- 只在 HD 呈現開著時建立 `hd`。Go 在忠實模式也建立並檢查講者頭像來源（`systemConfirmationSourcePortrait` 失敗會讓確認框打不開），這個檢查在忠實模式沒有人讀，Rust 不做，忠實模式的開啟條件與原本相同。
- `stageModernHDSystemConfirmation` 不移植（維持 `r8`）：換主題時舊世界以主題序號作廢，剩下的畫格畫原生全畫面。`prepareModernHDSystemConfirmation` 末段「已安裝的工作逐格比對時間軸」只有 `stage` 會走到，建立時確認框尚未安裝，不移植。 已在「R6 開關前：單位登場、切換重新準備與 restage」解除。
- 驗證用的 `h.frame` 以參數 `accepted_outcome` 取代 Go 複製整個狀態再改 `acceptedOutcome`；取擷取字型時暫時換上空的文字框（Go 複製 `Game`），驗完換回。

#### 戰場資訊

HD 介面時四塊面板在 1920×1200 的圖上以 CPU 重畫（斜角外框三色、TTF 的標題、章節與回合、金額、三方人數與兩行目標文字），原生 320×200 畫格不畫，只清掉開收動畫每一格的複製區域（`NativeSystemInfoRegions`），圖層把 HD 圖的對應子範圍（來源範圍乘 6）貼到目的位置乘 2。數字欄位的位置、順序與墨色有獨立重畫的逐像素測試。

- 不恢復 Go 的非繁中強制 HD 合成（KNOWN_DIFFERENCES `system-info-locale-hd-overlay`，使用者定案，語系貼圖與 F2、F11 分開）：`prepare_native_system_info_ui` 與 `draw_native_system_info_ui` 只在 `modern_hd_interface_enabled()` 時走 HD 分支。`nativeChrome`（沿用原生外框像素）保留在合成函式，HD 介面開著時恆為 false。
- `localizeSystemInfo` 照 Go 移植：HD 介面且有語系時，八個標題與兩行條件文字取自語系目錄，來源字詞或出處不符就拒收。
- 字型身分（TTF 的位址、基準尺寸、字級倍率）取代 `*Font` 指標；字級倍率改變時重畫，Go 只比指標。
- `prepareModernHDSystemInfo` 取走 `s.hd` 就地修改，失敗時存回已清掉圖的版本（Go 複製後成功才存回）。畫面都不輸出。
- `stageModernHDSystemInfo` 回傳備好的 `ModernHDSystemInfo`，由 `install_modern_theme_art` 與關閉主題的路徑在全部備成功後寫回。

#### 移動面板

`prepare_modern_hd_movement_panel` 比對演員、計畫（`NativePlayerMovement` 的值相等，Go 比指標）、來源圖（`Arc::ptr_eq`）、位置、字型（TTF 的 `Arc`）、封印、調色盤，再取畫好字的 894×252 點陣；任何一項不符回錯誤，`draw_native_movement_panel` 退回原生像素。

- `ModernBattlePanelText::raster` 在戰鬥面板的預檢只量字級（KNOWN_DIFFERENCES `panel-ink-measure-only`，不動忠實模式的成本）。移動面板的 HD 繪製用新增的 `raster_painted`（`paint_modern_battle_panel_ink` 畫字），兩種畫布以 `painted` 欄位分開快取，快取命中回同一個 `Arc`，外殼不會每幀重傳貼圖。
- Go 的配方字型與 `g.font` 是同一個指標，`applyFontScale` 改字級時面板跟著重畫；Rust 的配方存字型複本，`prepare` 在取點陣前把現行字型（含區域字型與 `hd_heavy`）的 `user_scale` 同步給配方。

#### 故事對白

| 項目 | 作法 |
|---|---|
| 文字 | `modern_hd_story_text_frame`：HD 文字層開著時，對白視窗內的原生字模換成底圖（`ComposeNativeStoryDialogueBaseFrame`），可見字模各出陰影與本色兩個文字列，裁在視窗乘 2 內。沒有對應字體或原版自製字的字模不畫 HD 文字，保留該格的原生像素。非繁中語系取每列前 `progress` 個字，視窗高度為三列。Go 在頁碼或視窗越界時 panic，Rust 失敗即關閉，原樣回傳 |
| 外框 | HD 介面時 `prepare_native_dialogue_frames` 凍結古金外框存進 `native_dialogue_chrome`；`present_native_story_dialogue_frame` 每格加一個 `gold` 面板（`rect` 是該格的原生範圍），缺外框或範圍越界回錯誤。HD 介面關閉時不清 `native_dialogue_chrome`：F11 標題介面（`enable_hd_title_interface`）把自己凍結的外框放在同一個欄位 |
| 舊式對白框 | `draw_legacy_story_dialogue` 在 HD 介面時加 `physical_rect = round(×3)` 的古金面板（`main.go:10043`） |

對話外框實體範圍的核對（119 第六片待核對點）：Go 只有舊式對白框用 `physicalRect`，原生對白的面板都用原生 320×200 座標乘 6，四邊恆為 3 的倍數。舊式對白框常態是 `(30,594)–(1890,1188)`，也是 3 的倍數；開收動畫的 7 格由 `y = 198 + (1−sc)×99` 決定，`round(y×3)` 不是 3 的倍數。原本的外殼圖層以向外取整的邏輯矩形貼，圖會被拉伸最多一個邏輯像素。改法：`append_modern_hd_dialogue_chrome_layers` 在任何一邊不是 3 的倍數時，把該範圍以整數像素位置畫進 1920×1200 的離屏面（`FacilityLayerCache::surface`、`draw_linear_scaled` 縮放 1.0，平移是整數時等於逐像素複製），整張離屏面當一個全畫面圖層；四邊都是 3 的倍數時照舊取子範圍。測試核對外框的四個角在實體像素上，邊外的像素是透明。離屏面只在這 7 格各出一次，依來源與範圍快取。

#### 標題選單

`draw_modern_hd_title_menu_item`：HD 文字層開著且來源有效（`valid`：項目、狀態、原圖與貼圖的同一性、封印）時，把去掉文字的原圖以 2 倍貼在原位，兩個文字列（陰影、本色）進文字層；字級從 `round(54 × 字級倍率)` 往下找放得進選單項範圍三倍的。來源無效或字型放不下回 false，呼叫端畫原圖。JSON 讀檔槽的後備畫面在文字層開著且外框有效時加一個 `(70,35)–(250,160)` 的薄外框面板；原生四槽畫面在文字層開著時以擷取字型畫文字、外框面板在 `(5,112)–(315,198)`。`preflight_modern_hd_title_interface` 已移植，`setInterfaceMode` 還沒有 Rust 對應，目前沒有呼叫端。

與 F11 標題介面（`hd_title_menu`，`prepare_hd_title_interface`）的關係：那是 #330 之前的 Rust 專用路徑（整排選單預先畫成 1920×1200 的圖），`modern_hd_text` 與它同時成立時兩條路徑會重複畫外框與選單。開關打開（#331、#332 完成後）時要拿掉 `hd_title_menu` 路徑，改走 Go 的 `modern_hd_text`。

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `system-info-locale-hd-overlay` | 沿用：非繁中語系不強制 HD 合成 | 同前 |
| `hd-world-from-steady-compose` | 沿用第一片：系統確認框的世界取穩定合成的世界 | 色盤在合成與凍結之間改變時，世界仍是合成當下的色盤 |
| `hd-world-theme-switch-invalidates` | （已解除：R6 開關前）沿用第一片：換主題時舊世界作廢，不重做 | 該確認框剩下的畫格畫原生對話框 |
| `system-confirmation-hd-only-when-presented` | 忠實模式不建立 `hd`，也不做講者頭像來源檢查 | 只影響忠實模式下 Go 會因頭像來源不完整而打不開的情形 |
| `layer-linear-filter` | 戰場資訊與移動面板圖層走外殼的線性濾鏡（Go 用最近鄰縮 1/3） | 視窗縮放剛好 3 倍時相同 |
| `story-chrome-field-shared-with-f11` | HD 介面關閉時不清 `native_dialogue_chrome` | 等價（Go 沒有 F11 標題介面的 Rust 專用路徑） |

#### 每幀成本

- 系統確認框每幀重播原生產生器兩次（帶世界時另有覆蓋層的兩次）：問句與回覆的合成各約一個 320×200 畫格，同 Go。建立時才做的封印與驗證（兩份回覆全部畫格的雜湊與逐格比對）只在 HD 呈現開著時執行。
- 戰場資訊的 HD 圖只在來源、字型身分或調色盤上被用到的顏色改變時重畫；圖以 `Arc` 共用，外殼依位址決定是否重傳。
- 移動面板每幀只算封印的雜湊與一次調色盤比對，點陣沿用同一個 `Arc`。
- 故事對白文字每幀重算底圖與可見字模（同 Go），文字面由 `ModernHDTextCache` 依內容快取。

#### 仍停在 `todo!` 的分支

只開 F2 可達的範圍：0。開關打開（`interface_mode = HD`）後仍走得到的 `todo!`：

| 位置 | Go | 歸屬 |
|---|---|---|
| `main.rs` 11004、`native_field_event61.rs` 128 | `prepareModernHDMapHUDPanel`（HD 介面的地圖 HUD） | #332 |
| `main.rs` 8893、8915、9914、12175、12178、12226 | 列震動、索引轉場、戰鬥狀態欄、指令環 | #332 |
| `present.rs`、`modern_hd_battle_runtime.rs`、`native_physical_body.rs`、`native_palette_ramp.rs`、`modern_hd_indexed_transition.rs` | HD 戰鬥與索引轉場 | #333、#332 |
| `native_command9_player_presentation.rs`、`native_ch28_post_present.rs`、`native_ch20_sky_key.rs`、`native_field_event61.rs`、`modern_hd_player9_map.rs`、`modern_hd_compound_map*.rs`、`modern_hd_commands10_12_map.rs` | HD 指令演出與特殊幀 | #334 |

這一片之前的表格中，系統確認框、戰場資訊、移動面板、故事對白與標題選單各列已被取代。

#### 測試

移植的 Go 測試：`TestModernHDSystemConfirmationNativeProducers`、`TestModernHDSystemConfirmationAtomicRejection`（來源檢查，直接呼叫 `prepare`）、`TestModernHDSystemInfoOriginalInkAndNumbers`、`TestModernHDSystemInfoChapter16UsesNativePartyBranch`、`TestModernHDSystemInfoAllChapterSourcesAndFrozenData`、`TestModernHDSystemInfoRejectsSourcesAndPublishesAtomically`、`TestModernHDMovementPanelSources`、`TestModernHDMovementPanelRejectsChangedSource`、`TestModernHDMovementPanelLegacyNativeAndClear`（Go 的夾具是完整一般流程存檔；Rust 以指令夾具加真實字型與官方語系的面板配方，移動計畫以空計畫代替，因為真實計畫需要逐單位的原版來源）、`TestModernHDTitleInterfaceSources`、`TestModernHDTitleInterfaceRejectsSource` 的十種活的來源錯誤。
未移植：全部 `*GPU*`、`*Prototype*` 與截圖收據；`TestModernHDSystemConfirmationWorldAndSwitches`（需要實際主題與 `applyTheme` 逐項切換）；`TestModernHDMovementPanel*` 的 `setInterfaceMode` 部分。

Rust 新增：系統確認框忠實模式不建立 `hd`、只開 F2 的凍結世界與覆蓋層（缺世界、缺講者頭像、VGA 不符、換主題）、工作序號綁定、開收動畫每一格的外框位移、從系統游標選單到確認框的流程、圖層；戰場資訊的語系文字、開收動畫逐格的清除區域與圖層、忠實模式與只開 F2 不走 HD 分支；移動面板的畫字、字級改變只重畫、圖層；故事對白的逐字文字列與視窗還原、未知字模的原生退路、非繁中前綴、外框準備與面板、舊式對白框的實體像素外框與離屏面對齊；標題選單的 HD 繪製、選單畫面、JSON 讀檔槽的外框、原生四槽畫面的文字擷取；`real_art_system_confirmation_draws_over_the_frozen_hd_world`（正式 HD 圖包，`tools/rust_r6_facility.sh`，F2 與 F2 加 HD 介面）。

`direct_pix_sites_are_reviewed` 的審查表（`canvas/display_list_test.rs`）：`modern_hd_battle_panel.rs` 由 3 處改 4 處。`raster_with` 把畫好文字的離屏 `Picture` 寫回 `Rgba` 畫布（`canvas.pix.copy_from_slice`），畫布是點陣快取，不是畫面目標；離屏 `Picture` 的讀取走 `read_pixels()`。

驗證（2026-11-29，工作樹 `work/wt-dialog`，建置目錄 `target-shop`）：

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 865 passed、0 failed、33 ignored（相對第一片的 832 項新增 33 個、1 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 12 passed（原有 11 項加 `real_art_system_confirmation_draws_over_the_frozen_hd_world`，F2 與 F2 加 HD 介面兩種） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |

第 2 到 30 章的受控重播與 `fd2-app` clippy 沒有在這一輪跑（`fd2-app` 未改；重播由主迴圈執行）。原版與 F2 的畫面不變靠現有測試保證（整套 865 項含原版、F2 的設施、整備、商店、教會、狀態、到期、獎勵畫格測試全數通過）。實際圖包測試確認正式主題有講者 75 的 HD 頭像，且指令環開著時穩定合成記下的世界可供系統確認框凍結。

### R6 HD 地圖層：指令環、HUD 與列震動（#332 第一片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版、工具列「介面」鈕只切標題選單，這一片都沒有動。HD 介面由測試設 `interface_mode = PLAYER_INTERFACE_HD` 驗證。原版（F2、F11 都關）的每個新分支都在 `modern_story_portraits`、`modern_hd_interface_enabled()` 或 `uses_modern_battle_action_icons()` 之後：畫格、狀態、延遲與 ACK 不變。

移植的 Go：

- `modern_gold_action.go` 全部：`goldGradient`、`goldPolygon`、`buildGoldActionFrame`（`draw.Over` 的 `drawFillOver` 逐位元重現）、`goldActionFrame`、`resetGoldActionFrames`。
- `modern_hd_action_icon.go` 全部：`drawModernActionIcon`（拆成 `modern_action_icon_draw` 與 `draw_modern_action_icon`，HD 世界的呼叫端畫在世界圖的子影像上）、`drawModernNativeMapRing`、`drawNativeRingCursorUnit`。`drawRing`（`main.go:10221`）的三個 HD 分支：HD 世界（`drawModernHDMapRing`）、原生世界（`drawModernNativeMapRing`）、備用環的 HD 圖示。
- `modern_hd_map_gpu.go`：`drawHUD`、`drawHUDUnit`、`drawUnit`／`drawUnitClipped`（`draw_unit`）、`drawPreparedModernHDMapFrame`（`draw_prepared_modern_hd_map_frame`，只有 `banner = false` 的呼叫端）、`drawModernHDMapRing`；`compose` 在介面與覆蓋層的順序上補 HUD（`overlays_above_ui` 時 HUD 在介面之後）。
- `modern_hd_map_hud_panel.go`、`modern_hd_map_hud.go` 全部：面板底圖與數值（TTF 加原版字模的墨色）、地形格（原生放大 6 倍或 HD 地形）、單位格、單位補丁與清介面像素。接線：`compose_native_map_frame_buffers` 的 HD 介面分支（原版美術加 HD 介面，結果存 `native_interface_hud`）、`prepare_hd_map` 的 HUD 段（`apply_modern_hd_map_hud`，HD 美術的世界）。
- `player_interface_hud.go`：`drawIndependentInterfaceHUD` 改成 `append_independent_interface_hud_layers`，一個 `AboveGame` 圖層，放在原版畫格之後、面板群之前（`DrawFinalScreen` 的順序）；條件同 Go（看得見、沒有 HD 美術、HD 介面、沒有說明畫面、全白或全黑 DAC、玩家狀態、道具面板、對白與系統確認框）。
- `modern_hd_row_shake.go` 的 `prepareModernHDRowShake`，加 `freezeModernHDCommandGeometry`（`modern_hd_commands10_12_map.go`，列震動的輸入檢查）。`prepare_modern_hd_map_frame` 新增動作 `ModernHDMapMotion::Row`（`prepareModernHDMapFrameLayout` 的 `row` 0／1：以 0x24B4D 暫存緩衝播種、視窗取 `work + 0x8088 + row * 456`、地形九列）。`start_native_24b4d` 在 HD 美術開著時準備兩張 HD 幀，`draw_native_24b4d` 畫它們。
- `refreshThemeVisuals` 的指令環部分（`refresh_ring_icons`）：金框快取清空、環的備用圖示讀回原版圖檔，介面主題有四個戰鬥指令圖示時換成主題的；在 `finish_modern_theme_art_switch` 呼叫（主題安裝與關閉兩條路徑）。

#### 偏離 Go 的地方

- Rust 的 `NativeFrameInput` 借用素材，不能存進工作（同第一片）。列震動不保存凍結來源與簽章：HD 幀在 `start_native_24b4d` 內以同一份借用輸入直接準備，`validateModernHDRowShake` 的三項重新推導比對（凍結來源、暫存緩衝、原生視窗）比對的就是剛算出來的值，不做；只保留製作端檢查（調色盤長度、HD 人物組數）。`stageModernHDRowShake` 不移植：工作持有建立時的主題序號（`TransitionRevealJob.hd_theme`，`modern_theme_token()`），換主題後序號不符，`draw_native_24b4d` 退回原生索引畫格（同 Go `job.hdTheme == g.modernStoryPortraits` 不成立的分支）。 這幾個函式已在「R6 開關前：單位登場、切換重新準備與 restage」移植，凍結來源與簽章也已補上。
- `freeze_modern_hd_command_geometry` 回傳與輸入同生命週期的 `NativeFrameInput`，不是 `'static`：Go 的深複製在 Rust 是 `clone`（`controls`、`lut` 是唯讀借用）。
- `prepareModernHDMapHUDPanel`、`prepareModernHDMapHUDUnit` 多一個 `theme` 參數（Go 以 `view := *g; view.modernStoryPortraits = set` 換候選主題）。面板底圖快取（`Game.modernHDMapHUDArt`）改放 `ModernHDMapHUDArtCache`（`Mutex`，準備函式是 `&self`），同時保留上一幀的地形格與單位格圖：內容相同就沿用同一個 `Arc`，圖層快取與外殼以位址辨認，面板沒變時不重畫、不重傳貼圖。快取鍵是 Rust 自己的 SHA-256 位元組序列，字型身分（Go 的 `*Font` 指標）是「同一份 TTF 的 `Arc`、基準尺寸與字級倍率」。
- 材質品質（`quality`、`rasterRect`、`density`）不移植（不在這一片）：HD 世界圖一律 1920×1200，HUD 與指令環以 6 倍座標畫。`drawUnitClipped` 的 `ColourImage`（第 23 章舞台人物）屬 #334。
- 指令環畫在 `ModernHDMapGPU.world`（`Arc<Picture>`）上：用 `Arc::make_mut` 就地改寫（外殼持有舊圖時複製一份），並把 `last` 清掉（Go `frameValid = false`），下一幀的 `compose` 重畫整張世界（背景與地形層沿用快取）。非獨立世界模式（`modern_hd_separate_world = false`，只有診斷用）世界在環之前已縮到邏輯畫面，畫面上沒有環；外殼與正式路徑用獨立世界，環在世界圖上。
- `drawIndependentInterfaceHUD` 在 Go 把面板畫進 1920×1200 的世界圖再以 1/3 最近鄰縮放貼上；Rust 是一個外殼圖層（線性濾鏡，KNOWN_DIFFERENCES `layer-linear-filter`），圖依面板的三張底圖與位置快取。Go 在事件 61 的原生生產者之後補畫的 8×2 色塊（`nativeFieldEvent61` 的 HD 呈現）沒有移植（#334，`native_field_event61.rs` 的 `todo!` 仍在）。
- 備用環的圖示（`ringIcons`）在 Go 是 `ebiten.Image`，Rust 是 `Arc<Picture>`；`drawModernActionIcon` 只核對它不是空的，畫出來的是金框圖示。

#### 沒有移植的項目與原因

索引轉場的 HD 幀與 `native_field_event61.rs` 的三處 `todo!` 在第二片移植（見「#332 第二片」）。

其餘：`stageModernHDRowShake`、`modernHDRowShakeSignature`（不需要，見上）；`modernHDMapLogicalImage`（診斷截圖，`r8`）；`setInterfaceMode` 的 HUD 預備（開關還沒接，屬 #334 之後）。 `stageModernHDRowShake`、`modernHDRowShakeSignature`、`setInterfaceMode` 的切換準備已在「R6 開關前：單位登場、切換重新準備與 restage」移植。

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `row-shake-no-frozen-source` | （已解除：R6 開關前）列震動不保存凍結來源與簽章，不做重新推導比對，換主題時退回原生畫格 | 與 Go 差在換主題的那一次列震動（Go 重做 HD 幀，Rust 畫原生畫格） |
| `hud-layer-linear-filter` | 獨立介面 HUD 是外殼圖層，走線性濾鏡（Go 最近鄰縮 1/3） | 視窗縮放剛好 3 倍時相同；沿用 `layer-linear-filter` |
| `ring-on-world-in-place` | 指令環畫在世界圖上（`Arc::make_mut`），診斷用的非獨立世界模式畫面上沒有環 | 正式路徑（外殼）與 Go 相同 |

#### 每幀成本

- 指令環與 HUD 是每幀畫的：金框圖示依 `(index, enabled)` 快取（`gold_action_frames`），每個方向每幀只做一次縮放貼圖；環開著時 HD 世界圖每幀重合成（背景與地形層沿用快取，Go 同樣 `frameValid = false`），多一次世界圖複製（約 9 MB，外殼持有舊圖時）。
- 左下 HUD 面板底圖（TTF 與原版字模墨色）依來源鍵快取：每幀只算鍵（約 25 張原版 HUD 畫格的雜湊，約 10 KB）與兩個 24×24 槽位的 `overwrite_layer`（各兩次 576 像素的繪製）；地形格與單位格內容相同時沿用同一個 `Arc`，獨立 HUD 圖層依三張底圖的位址與面板位置快取，面板沒變就不重畫 1920×1200 的圖層、外殼不重傳貼圖。
- HD 美術的世界在穩定幀多算 HUD 單位補丁（兩次 456×200 的 `overwrite_layer`）與一份介面層複製（320×200）。
- 列震動的兩張 HD 幀在 `start_native_24b4d` 同步準備（Go 同），每張一次完整的 HD 世界準備；之後每幀只畫已備好的幀。

#### 仍停在 `todo!` 的分支

只開 F2 可達的範圍：第一片結束時是索引轉場的兩處，第二片移植後為 0。列震動準備 HD 幀，HD 介面與 HUD 都在 `modern_hd_interface_enabled()` 之後。開關打開後仍走得到的 `todo!`（本片範圍外）：

| 位置 | Go | 歸屬 |
|---|---|---|
| `main.rs`（戰鬥狀態欄）、`present.rs`、`modern_hd_battle_runtime.rs`、`native_physical_body.rs`、`native_palette_ramp.rs` | HD 戰鬥 | #333 |
| `native_command9_player_presentation.rs`、`native_ch28_post_present.rs`、`native_ch20_sky_key.rs`、`modern_hd_player9_map.rs`、`modern_hd_compound_map*.rs`、`modern_hd_commands10_12_map.rs`（第二片移植的三個函式之外） | HD 指令演出與特殊幀 | #334 |

#### 測試

Go 側這幾個檔沒有單元測試（只有 GPU 與截圖收據），沒有移植的 Go 測試。Rust 新增（22 項一般測試，2 項 `#[ignore]` 的 `real_art_*`）：

- 金框圖示（`modern_gold_action_test.rs`，5 項）：漸層端點與四捨五入、斜切角與筆畫位置、選中與停用與第三格的面色、缺來源與格式錯誤失敗即關閉、依 `(index, enabled)` 快取與重設、原版 FDOTHER #2 的十二格都能建出金框圖示（需要分離素材包）。
- HUD 面板與單位補丁（`modern_hd_map_hud_panel_test.rs`，5 項）：位置依原生版面、底色與地形格取自原生來源、來源不變時沿用同一個 `Arc`、地形控制位元組與血量改變時重畫、閘門關著與沒有字型回 `None`、地形圖格缺失報錯、清介面像素只動面板範圍、單位補丁需要主題且尺寸不對報錯、列震動上移與清除、獨立介面 HUD 圖層的條件（看得見、無 HD 美術、HD 介面、說明、全白全黑 DAC、缺面板）與跨幀沿用同一張圖。
- 世界圖上的 HUD（`modern_hd_map_gpu_test.rs`，2 項）：面板底圖、地形格、HD 單位圖或原生單位、血量的順序，只有補丁時的順序，介面在上層時 HUD 在介面之後，缺補丁圖或單位圖報錯；HUD 改變使沿用的世界圖作廢。
- 指令環（`modern_hd_action_icon_test.rs`，6 項）：金框圖示縮放與缺來源報錯；HD 世界的四個圖示與游標單位（與獨立重寫的位置算式及預期圖逐像素比對），收環時不補畫單位、缺圖示與缺世界圖寫 `load_err`，環畫完後 `compose` 的快取作廢；原生世界的 2 倍環與原生游標單位；備用環的 HD 圖示與缺圖格；主題換新後環圖示與金框快取。
- 列震動（`modern_hd_row_shake_test.rs`，4 項）：兩列 HD 幀的準備（視窗基底差一列、邊框取該列 VGA、HUD 補丁上移）且原版畫格與緩衝與沒有主題時相同；人物組數不是 125 時失敗即關閉並復原；繪製只在主題序號相符時走 HD，序號不符退回原生畫格、缺幀時失敗；沒有主題時畫格不變。
- `real_art_row_shake_prepares_hd_rows_with_the_registered_terrain`、`real_art_hd_interface_ring_and_hud_draw_over_the_hd_world`（正式 HD 圖包，`tools/rust_r6_facility.sh`）：第一章 map0 的兩列 HD 世界帶 HD 地形、整條 `Draw` 畫得出來；HD 介面加 HD 美術時穩定畫格帶左下 HUD 面板（HD 地形格）、指令環畫在 HD 世界圖上並使圖改變，不報錯。

`direct_pix_sites_are_reviewed`（`canvas/display_list_test.rs`）的審查表不變：新程式碼都用 `pixels_mut()`／`read_pixels()` 寫新建的離屏圖，沒有新的 `.pix` 直接存取。

#### 驗證

2026-11-30，工作樹 `work/wt-maplayer`，建置目錄 `target-maplayer`（從 `target-shop` 複製後清掉工作區 crate 的建置結果）。同一個工作區內的多個工作樹以相同路徑 `/src` 掛進容器並共用 `target-shop`，cargo 以檔案修改時間判斷新舊，另一個工作樹剛編好的測試執行檔會被誤認為最新（實測一次全套只跑出 741 項、審查表內容也不是這個工作樹的），所以這一輪改用獨立的建置目錄。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 888 passed、0 failed、35 ignored（相對 #331 第二片的 865 項新增 23 個、2 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 14 passed（原有 12 項加兩項 `real_art_*`） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |

第 2 到 30 章的受控重播與 `fd2-app` clippy 沒有在這一輪跑（`fd2-app` 未改；重播由主迴圈執行）。原版與 F2 的畫面不變靠現有測試保證（整套 888 項含原版、F2 的設施、整備、商店、教會、狀態、到期、獎勵畫格測試全數通過），以及新增的 `native_row_draw_is_unchanged_without_a_theme`、`hd_art_plays_the_native_transition_without_stopping`（F2 與原版逐位元組相同）。

### R6 HD 地圖層：索引轉場、事件 61 與治療演出（#332 第二片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版、工具列「介面」鈕只切標題選單，這一片都沒有動。原版（F2、F11 都關）的每個新分支都在 `modern_story_portraits`（HD 美術）或 `modern_hd_interface_enabled()` 之後：畫格、狀態、延遲與 ACK 不變（`native_draw_is_unchanged_without_a_theme` 三項，以及整套 913 項測試與 17 項 `real_art_*`）。

移植的 Go（24 個函式，`PORTING.json` 的 `r6_332_second`）：

- `modern_hd_indexed_transition.go`：`indexedHDInputIdentity`、`freezeModernHDIndexedTransition`、`validateModernHDIndexedTransition`、`prepareModernHDIndexedTransition`。0x24618 轉場啟動時同步準備 41 張 HD 幀（九張放射幀，加 32 個調色盤相加步驟共用第九張的畫面），接在 `start_native_indexed_transition` 的原生預合成之後，失敗就不啟動；`draw_native_indexed_transition` 依階段選幀（九段各一張、保持段第九張、調色盤段第 `9 + 步驟` 張）。
- `modern_hd_heal_map.go`：`healHDCounts`、`modernHDRadialCounts`、`healHDCountAt`、`hasHealHDBank`、`validateHealHDBanks`、`healHDFront`、`prepareModernHDRadialMap`（放射狀重新著色：地形圖格依四個放射計數取該計數次 LUT 之後的著色圖，單位與前景以顏色權重往 LUT 之後的調色盤色推）、`prepareModernHDHeal`（放射前段 16 張、效果 7 張、遮罩一張、數字幀與兩張靜止世界）。治療演出開始時準備整組，`present_native_command_heal` 依階段選幀。
- `modern_hd_commands10_12_map.go`：`prepareModernHDCommandSteady`、`prepareModernHDCommandSteadyStage`（同一個 Rust 函式，`stage` 恆為 `nil`）、`commandHDObjectFrame`。`modern_hd_player9_map.go`：`modernPlayer9EventFrame`。`modern_hd_unit_present.go`：`unitPresentHDInput`、`unitPresentHDBorder`。`modern_hd_map_overlay_assets.go`：`modernLMIHDDescription`。這幾組檔的其他函式屬 #334，沒有動。
- `modern_hd_field_event61.go`：`freezeModernHDFieldEvent61`、`prepareModernHDFieldEvent61`、`validateModernHDFieldEvent61`、`prepareModernHDFieldEvent61NativeHUD`（合併成 `prepare_modern_hd_field_event61`）。HD 美術開著時 59 幀是凍結的穩定 HD 世界加一塊 48×12 覆蓋層；原版美術加 HD 介面時事件開始時留住 HUD 面板，畫原生幀時發布它，獨立介面 HUD 圖層另補畫目前幀的 8×2 色塊（Go `drawIndependentInterfaceHUD` 的事件 61 段，第一片留下的缺口）。`native_field_event61.rs` 的三處 `todo!` 都已移除。
- 新增欄位 `ModernStoryPortraitSet::map_effects`（Go `mapEffects`，FDOTHER #6 效果圖格的 HD 重繪）與 `modern_lmi_hd_description`、`picture_from_go_rgba`，讓治療的「宣告了 HD 圖格組」分支可以測。`modern_hd_terrain_colour.rs` 的 `ColourWeights` 與 `TerrainColourContext::base` 改為 `pub(crate)`。

#### 偏離 Go 的地方

- Rust 的 `NativeFrameInput` 借用素材，不能存進工作（同第一片與 `modern_hd_steady_world.rs`）。轉場與治療的凍結、驗證、準備都在建立工作的函式內以同一份借用輸入一氣呵成，工作只保存做好的幀與主題序號（`hd_theme`，[`Game::modern_theme_token`]）。Go 比對「凍結來源簽章」的重新推導在 Rust 只剩建立當下的一次：轉場比對凍結輸入與工作輸入的身分（`indexed_hd_input_identity` 的 SHA-256）、素材 bank 位址與九段暫存緩衝與 VGA 的重新合成；事件 61 比對時程常數與每幀「8×2 矩形外沒有寫入」，以及穩定世界的原生 VGA 就是 `native_map_vga`。
- 換主題（序號不符）不重做幀（Go 的 `stageModernHDIndexedTransition`、`stageModernHDFieldEvent61`、治療的 `hdCached` 都不移植）：建立之後才換了主題的工作退回原生畫格，序號相符但幀不存在才失敗即關閉。 已在「R6 開關前：單位登場、切換重新準備與 restage」解除。
- 事件 61 與治療交易前的靜止世界取 `compose_native_map_frame` 記下的穩定世界（`freeze_modern_hd_steady_world`），不是 Go 的 `freezeNativeCommand9MapInput`（仍是 `todo!`，屬 #334）。穩定世界缺少、或它的原生畫格與目前不同（例如合成時有回合橫幅）失敗即關閉，Go 同樣會在 `typed input differs from frozen VGA snapshot` 失敗。
- 治療的製作時機：Go 在演出開始時準備交易前的幀，交易之後的 `buildNativeCommandHealDigitFrames` 以交易後的世界再準備一次整組。Rust 在演出開始時已經用 `post` 狀態合成交易後的原生畫格，所以一次準備好兩組，交易後階段（數字、數字保持）取交易後那組。交易後的 HD 準備若失敗，Go 在交易時才回報並還原，Rust 在演出開始時就不啟動。
- `prepareModernHDRadialMap` 輸出與 Go 逐位元相同，只省製作成本：地形圖格依（地形畫格、是否經 LUT）記下四個計數的著色圖（`TerrainMap::shade` 只留最近三張，四個計數輪流會每次落空），整張 144×144 的放射計數相同時沿用同一個 `Arc`；顏色權重表在同一輪的所有幀共用。
- 第 23 章整張舞台的 HD 底圖（`tile.Stage`、`prepareModernHDRadialStage`、`prepareModernHDMapStage`）屬 #334：Rust 的 `ModernHDTerrainDraw` 沒有 `Stage` 欄位，穩定世界與所有第一片、第二片的幀都不畫舞台底圖；治療在第 23 章仍播種暫存底層（原生畫格與 Go 相同）。
- 治療的 HD 圖格組（FDOTHER #6 的 57..63、#5 的 105..114）：Go 的主題載入器（`loadModernMapOverlayHDAsset`）還沒移植（它同時載入死亡素材組，移植會讓第 28 章死亡演出的 `todo!` 在只開 F2 時走得到，屬 #334），所以正式主題目前載不到 `map_effects` 與 `map_overlays`，治療一律走 Go 的「沒有宣告 HD 圖格組」分支：效果與數字圖層是原生 LMI 像素放大 6 倍。宣告分支（逐格核對來源與尺寸、用 HD 圖）以合成圖格組測試。
- 畫不出來時（治療缺幀）沿用 Rust 原有的失敗路徑清掉工作並記錄錯誤，Go 只印除錯字、工作留著。

#### 沒有移植的項目與原因

| 項目 | Go | 原因與現況 |
|---|---|---|
| 道具的地圖演出 | `modern_hd_item_map.go`（`colourModernHDMapLMI`、`bindModernHDItemDamage`、`prepareModernHDItemDamage`） | 依賴複合地圖場景（`modernHDCompoundMapScene`、`bindModernHDCompoundMap`、`stageModernHDCompoundMap`，`modern_hd_compound_map*.go`），要對每一幀以凍結的 `NativeFrameInput` 重新準備世界。Rust 的場景型別帶 `NativeFrameInput<'static>`，借用素材做不到。現況：敵方道具演出（`native_ai_item_presentation.rs`）在 HD 美術開著時仍畫原生畫格，沒有 `todo!`。 |
| 修飾的地圖演出 | `modern_hd_modifier_map.go`（`freezeModernHDModifierScene`、`bindModernHDModifierPalette`、`bindModernHDModifierFrames`） | 同上，且玩家修飾的 8 個相位以各自的調色盤（DAC 第 0 色）重新準備穩定世界，需要穩定畫格的完整輸入。現況：玩家修飾與敵方修飾（`native_command_modifier_presentation.rs`、`native_ai_modifier_presentation.rs`）在 HD 美術開著時仍畫原生畫格，沒有 `todo!`。 |
| 材質品質 | `modernHDMapGPU.quality`、`rasterRect`、`density`、`textureSource`（`modern_hd_map_gpu.go`、`modern_hd_battle_gpu.go`） | Go 的 `balanced` 以 4/6 密度繪製世界圖。Rust 的世界圖是 CPU 合成的 1920×1200 `Picture`，外殼（`present_hd_world`、`WindowLayer`）與所有 HD 圖層都以這個尺寸為前提；改密度要同時改合成尺寸、所有繪製的縮放與外殼的貼圖縮放，範圍遠大於一個欄位的讀取端，單獨一片處理。`ModernHDMapGPU::quality` 仍沒有讀取端。 |
| 換主題時重做幀 | `stageModernHDIndexedTransition`、`stageModernHDFieldEvent61`、治療的 `hdCached` | 見「偏離 Go 的地方」，工作持有建立時的主題序號。已在「R6 開關前：單位登場、切換重新準備與 restage」移植。 |
| 凍結場景與簽章 | `freezeModernHDHealScene`、`modernHealSourceDigest`、`validateModernHDHealSource`、`freezeHealHDInput`、`modernHDSignature` | 見「偏離 Go 的地方」，來源就是剛算出來的，沒有可變動的空間。 |
| 第 23 章舞台底圖 | `prepareModernHDRadialStage`、`prepareModernHDMapStage` | #334。 |

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `indexed-transition-no-restage` | （已解除：R6 開關前）索引轉場建立之後換主題，不重做 HD 幀，退回原生索引畫格 | Go 換主題時重做 41 張幀 |
| `event61-no-restage` | （已解除：R6 開關前）事件 61 建立之後換主題，退回原生幀（原版美術加 HD 介面時 HUD 面板仍是建立時留住的） | 同上 |
| `heal-no-restage` | （已解除：R6 開關前）治療建立之後換主題，退回原生索引畫格 | 同上 |
| `heal-hd-post-frames-at-start` | 治療交易後的 HD 幀（數字、數字保持的靜止世界）在演出開始時準備 | 交易後準備失敗時，Go 在交易時還原並報錯，Rust 在開始時不啟動演出 |
| `heal-lmi-bank-not-loaded` | 主題載入器沒有載入 `map_overlay_hd_set`（FDOTHER #5、#6 的 HD 重繪），治療圖層一律是原生 LMI 放大 6 倍 | 正式主題的治療效果與數字沒有 HD 重繪（Go 有） |
| `hud-layer-linear-filter` | 沿用第一片：獨立介面 HUD（含事件 61 的色塊）是外殼圖層，走線性濾鏡 | 視窗縮放剛好 3 倍時相同 |

#### 啟動與每幀成本

2026-11-30，正式 HD 圖包加第一章 map0（13×8 視窗，104 個地形圖格），`opt-level` 開著的 `dev` 建置，單執行緒：

| 項目 | 製作時間 | 記憶體（不重複的圖格與前景圖） |
|---|---|---|
| 索引轉場 41 張幀（九張放射幀，每張 104 個地形圖格） | 約 2.3 到 3.2 秒，啟動時同步 | 569 張共 45 MB |
| 治療前段 16 張放射幀，加兩張靜止世界、遮罩與效果幀 | 約 3.9 到 5.2 秒，演出開始時同步 | 前段 720 張共 56 MB |
| 事件 61 的 59 幀 | 取穩定世界加 48×12 覆蓋層，毫秒級 | 每幀一個覆蓋層 |

每幀：轉場的放射幀畫一幀約 125 到 130 毫秒（`ModernHDMapGPU::compose` 重合成 1920×1200 的世界圖，這一片之前的列震動幀同一個路徑）；調色盤相加步驟共用第九張幀的圖，世界圖有快取時約 5 毫秒，相加量改變時約 55 毫秒（重算一次相加）。Go 的 41 張幀與每個放射幀 126 個地形圖在啟動時同步製作，這一點相同。

#### 仍停在 `todo!` 的分支

只開 F2 可達的範圍：0（這一片範圍內：索引轉場、事件 61、治療）。開關打開後仍走得到的 `todo!`（本片範圍外）：

| 位置 | Go | 歸屬 |
|---|---|---|
| `main.rs`（戰鬥狀態欄）、`present.rs`、`modern_hd_battle_runtime.rs`、`native_physical_body.rs`、`native_palette_ramp.rs` | HD 戰鬥 | #333 |
| `native_command9_player_presentation.rs`、`native_ch28_post_present.rs`、`native_ch20_sky_key.rs`、`modern_hd_player9_map.rs`（`freezeNativeCommand9MapInput`）、`modern_hd_compound_map*.rs`、`modern_hd_commands10_12_map.rs`（第二片移植的三個函式之外） | HD 指令演出與特殊幀 | #334 |

#### 測試

Go 的 `modern_hd_indexed_transition_test.go`（`FrozenFramesAndNativeControl`、`UsesPreviousNativeWork`、`MaskKeepsFullWorkOrigin`、`ColdStartRejects`）照移植；`applyTheme` 的階段式發布與快取重新驗證三項在 Rust 沒有對應（不在換主題時重做），改測主題序號不符的退路。Go 的事件 61 與治療測試要整條戰役與 `applyTheme`，Rust 以第一章夾具加合成的 HD 主題驗同一批事實，整條事件的原版路徑由 `native_field_event61_test.rs` 涵蓋。新增 26 項一般測試與 3 項 `#[ignore]` 的 `real_art_*`： 這三項在「R6 開關前：單位登場、切換重新準備與 restage」補上對應的切換測試。

- 索引轉場（`modern_hd_indexed_transition_test.rs`，11 項）：41 張幀與原生製作逐位元不變（`hd_start_prepares_41_frames_and_keeps_the_native_producer`）；地面背景接在前一段完整的暫存緩衝上；放射計數以完整暫存緩衝的位址算（三個圓心、九段，逐格與獨立重寫的幾何比對）；選到的 HD 人物缺少、沒有圖、尺寸不對、只有部分人物失敗即關閉且原生狀態不變；驗證拒收被改動的來源（畫格、暫存緩衝、最終緩衝、地圖編號、背景數、調色盤步驟數、輸入身分）；三個階段畫對的幀、缺幀失敗即關閉；換主題退回原生畫格；整條 `Draw` 加 `step` 走完並發布最後一段緩衝；放射重新著色只改計數不為零的像素且不改 alpha；`go_nrgba_from_rgba` 與 Go `color` 套件的整數式一致。
- 事件 61（`modern_hd_field_event61_test.rs`，8 項）：每一幀是凍結世界加 48×12 覆蓋層（位置、像素、不改世界）；沒有 HD 美術或 HD 介面時沒有 HD 呈現；來源改變（六項時程常數、幀長度、矩形外寫入、穩定世界與原生畫格不同或缺少、部分人物）失敗即關閉；原版美術加 HD 介面留住 HUD 面板；繪製的三條路（HD 世界、缺幀、換主題退回）；原版畫格不變；獨立介面 HUD 圖層補畫目前幀的 8×2 色塊並隨幀改變。
- 治療（`modern_hd_heal_map_test.rs`，7 項）：整組 HD 幀備妥（16、7、數字幀、遮罩與兩張靜止世界）且原生製作逐位元不變；七個階段各畫對的幀、演出走完並寫回交易；原版畫格不變；換主題退回原生；缺幀失敗即關閉；部分 HD 人物沒有宣告圖格組時照原版、宣告了就不啟動；宣告的 HD 圖格組逐格核對並用 HD 圖，缺一組、少一格、來源改變、尺寸不對都不啟動。
- `real_art_indexed_transition_recolours_the_registered_terrain`、`real_art_event61_draws_the_frozen_world_with_the_patch`、`real_art_heal_draws_every_phase_with_the_registered_terrain`（正式 HD 圖包，`tools/rust_r6_facility.sh`）：map0 的真實地形與素材，轉場與治療每張放射幀帶 104 個 HD 地形圖格、兩段的地形圖格內容不同，整條 `Draw` 畫得出來。

`direct_pix_sites_are_reviewed` 的審查表不變（新程式碼用 `pixels_mut()`／`read_pixels()`，`Go image.RGBA` 形式的圖格以解構取欄位）。

#### 驗證

2026-11-30，工作樹 `work/wt-radial`（`0e7aef95` 的 detached worktree），建置目錄 `target-radial`（從 `target-maplayer` 複製後清掉工作區 crate 的建置結果）。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 913 passed、0 failed、38 ignored（相對第一片的 887 項新增 26 個、3 個 `#[ignore]` 的 `real_art_*`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 17 passed（原有 14 項加 3 項 `real_art_*`） |
| `tools/rust_r6_hd_text.sh` | 1 passed（襯線字型） |

第 2 到 30 章的受控重播與 `fd2-app` clippy 沒有在這一輪跑（`fd2-app` 未改；重播由主迴圈執行）。原版與 F2 的畫面不變靠現有測試保證（整套 913 項含原版、F2 的設施、整備、商店、教會、狀態、到期、獎勵、列震動畫格測試全數通過），以及新增的 `native_draw_is_unchanged_without_a_theme`（轉場、事件 61）與 `native_present_is_unchanged_without_a_theme`（治療）。

### R6 HD 戰鬥素材與場景來源（#333 第一片）

開關仍固定原版：`main.rs` 把 `interface_mode` 設成原版、工具列「介面」鈕只切標題選單，這一片都沒有動。原版（F2、F11 都關）的畫格、狀態、延遲與 ACK 不變：新的 HD 分支都在 `modern_story_portraits` 之後。唯一在原版模式也執行的新程式是場景的捲動與出發來源（`modernHDBattleScrollScenerySources`，Go 在 `prepareNativePhysicalDeparture` 與 `attachNativePhysicalBody` 無條件呼叫），它是演出的失敗即關閉檢查，見下「原版模式的檢查」。

移植的 Go：

- `modern_story_portrait.go` 的戰鬥各角色：`battle_animation_hd_set`、`battle_effect_hd_set`、`battle_surface_hd`、`battle_presentation_profile`、`battle_physical_sfx_hd`、`battle_hud_panel`、`battle_action_icon_set`。Go 在 `loadModernStoryPortraitSetWithProgress` 的一個迴圈逐項載入；Rust 的主題載入是數個獨立的清冊掃描，`ModernStoryPortraitSet::load_battle_art(catalog, root)` 是第五個（接在 `load_ui_icon_art` 之後，`player_theme_loader` 呼叫）。全有或全無：任何一項失敗，`self` 不變。`battle_action_icon_set` 原本不在這一片的範圍，但 #332 第一片的指令環要主題帶四個圖示（`battle_action_icons.len() == 4`），而正式主題一直載不到，所以一併載入。
- `modern_hd_battle_assets.go` 全部：描述檔、HD 矩形（正好四個整數欄位）、`modernBattleHDContract`、`loadModernBattleHDAsset`（原生來源核對：`animation.json` 雜湊與 `figani::load_separated_archive_resource`）、透明度契約、按需解碼的 `stageModernBattleHDResources`／`publish`／`prepareBattleHDResources`／`prepareBattleHDEffects`／`prepareBattleHDBanks`／`verifyBattleHDResource`。
- `modern_hd_battle_surface.go`：場景圖載入器、`battleSurfaceHD`、`decodedPicture`（最近用過的 12 張留在記憶體）、`validatePhysicalScenery`、`modernBattleTransitionSources`。
- `modern_hd_battle_camera.go` 的 `loadModernBattlePresentation`；`modern_hd_physical_sfx.go` 的載入器與群組檢查；`modern_theme_deferred.go`（延後檢查的訊息與透明度摘要）；`modern_hd_visual_scale.go` 的 `UnmarshalJSON` 與 `valid`。
- HD 戰鬥狀態欄（`main.go` 的 `drawBattlePanel`）：主題帶 `battleHUDPanel` 時換成主題的 149×42 面板（仍是 2 倍），原生數值核心不畫（`modernPanel`），血條填充與名字照原版。移除 `main.rs` 的 `todo!`。`modern_hd_battle_panel.go` 與 `modern_hd_battle_panel_chrome.go` 的面板文字收集、外框與字級預檢早已移植（`renderPhysicalBattlePanel`、`raster`、`freezeModernBattlePanelChrome`）。
- `modern_hd_battle_scroll.go`：`modernHDBattleScrollScenerySources`、`modernHDBattleScrollSources`、`nativePhysicalBackgroundPresents`。`prepareNativePhysicalDeparture` 照 Go 重寫：每個出發畫格與捲動畫格都有 HD 來源（`leadSources`），台座底層與面板文字照 Go 綁定。`attachNativePhysicalBody` 的出發與捲動工作也帶 HD 來源（`hdSources`、`hdPhase`）。
- `modern_hd_battle_candidate.go` 全部（離線候選，不由 `Draw` 呼叫）。
- `modern_hd_battle_runtime.go`：`modernResources`，以及 `modernHDBattleWanted` 的 HD 美術判定（背景、台座、動畫登錄）。
- `prepareNativePhysicalBodyResources` 的 HD 素材預檢（`validatePhysicalScenery` 與 `prepareBattleHDResources`）：主題非空就做（Go 同），移除 `todo!`。

#### 原版模式的檢查

Go 在原版模式（沒有主題、介面原版）也執行下列檢查，Rust 之前沒有：

| 位置 | 條件 | 失敗 |
|---|---|---|
| `modernHDBattleScrollScenerySources`（出發的 `prepareNativePhysicalDeparture`、每次捲動的 `attachNativePhysicalBody`） | 來源與目標底圖各 64000 位元組、至少一格；三張捲動背景是 320×100 且可還原成不依目的端的遮罩；每格的 `ContentX` 是 0 或 320、`BGX = 320 - ContentX`、`ViewportX` 在 0 到 320、`BGLayers` 有 1 到 10 個且索引在 0 到 2；每個 BG 層能寫進 640 寬的工作緩衝 | 整個演出失敗（場景預備回錯誤，不改任何單位或亂數） |
| `modernPhysicalBackdropScenery`（出發目標側、每次捲動的下一個背景） | 背景幾何屬三種審查過的形狀才處理；`modernHDBattleSurfaceFrame` 要求原生解碼不依目的端；台座不得與面板或 BG 交會 | 同上 |
| 出發畫格的 `modernPhysicalScenery(scene, false)` 與 `bindModernPhysicalBaseScenery` | 同上 | 同上 |

Rust 的實測（測試 `scroll_scene_sources_rebuild_the_native_frames_in_faithful_mode`、`scroll_scene_sources_rebuild_the_native_frames_for_every_reviewed_scenery_pair`、`scroll_scene_sweeps_every_native_background_in_faithful_mode`，原版分離包）：原版分離包的場景固定（第一章弓手 FIGANI 8 對山賊 FIGANI 96，兩次射擊加一次反擊）在七對審查過的背景（55:5、4:5、5:6、6:4、7:10、34:36、36:37）與兩個方向，出發、捲動與本體的每一個有畫面的工作，其 HD 來源重組出的索引畫面都等於原生畫格；掃過全部 56 個原生背景當攻方背景（守方 BG5）與當守方背景（攻方 BG55）、兩個方向共 224 個場景，場景預備與本體建立全部成功，沒有任何一個被新檢查拒收。

#### 偏離 Go 的地方

- Go 的資源是指標，預備函式改寫 `Frames`、拒收時從 map 刪掉；Rust 的 `ModernBattleHDResource`、`ModernBattleSurfaceHD` 是共用狀態的控制代碼（`Arc<Mutex<_>>`），主題集合的複本共用同一份解碼結果，兩個控制代碼相等就是同一份狀態。延後檢查拒收時把資源標成 rejected，查詢函式（`battle_animation`、`battle_effect`、`battle_surface`、`has_battle_animations`、`has_battle_surfaces`）略過它，行為等同 Go 的 delete。`ModernThemeNotices` 是共用的訊息收集器，`Game::surface_modern_theme_notices` 在遊戲更新開頭取走並顯示（Go `surfaceModernThemeNotices`）。
- `ModernBattleThemeAsset` 是 Go `modernThemeAsset` 中戰鬥各角色用到的欄位，缺欄位取零值，與 Go 的 `json.Unmarshal` 相同；清冊 JSON 的其他角色由別的載入器處理，這裡略過。
- 載入器收集清冊後，動畫、效果、場景圖三組各在一條執行緒上依清冊順序載入、遇錯即停（`std::thread::scope`），回報清冊索引最小的錯誤；同時執行的條數是處理器數的一半、最多三（Go `modernThemeLoadWorkers`）。
- 撞擊音效：Go 載入時把 Ogg Vorbis 解成 44.1 kHz 雙聲道 PCM；Rust 與其他音效庫一致，只保存核對過的 Ogg 位元組，解碼在 `fd2-app` 播放時做（KNOWN_DIFFERENCES `physical-sfx-encoded`）。
- 離線候選的 HD 圖收預乘的 `Picture`，輸出也是 `Picture`；部分透明像素的 `draw.Over` 以預乘 8 位元來源計算（KNOWN_DIFFERENCES `candidate-premultiplied-over`）。
- `ModernBattlePresentationProfile` 帶浮點的 `max_zoom`，手動標 `Eq`（驗證後恆為 1.07）。
- `ModernHDBattleSource` 新增 `clip`；第二片補 `SurfaceLUT`、`PackedShader`、`PackedColours` 與 `ModernHDBattleSources.FlameEmbers`（見「#333 第二片」）。

#### 第一片之後的項目

第一片沒有移植的項目（一般指令的畫格庫與背景比對、HD 戰鬥計畫與發布、前奏與本體繪製、鏡頭、場景 LUT、打包著色、火星、面板文字綁定）都在第二片移植，見「R6 HD 戰鬥繪製與指令演出（#333 第二片）」。輸入都由第一片備好：`scene.lead_sources`（出發與捲動畫格）、`job.hd_sources`（本體、出發、捲動、還原）、主題的 `battle_hd_frame`、`battle_surface_hd`、`battle_hud_panel`、`battle_presentation`、`modern_physical_sound`。

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `physical-sfx-encoded` | 撞擊音效載入時不解碼，保存核對過的 Ogg 位元組；解碼後長度上限以最後一個 Ogg 頁的取樣位置換算（`G × 44100 / 48000 × 4 ≤ 352800`） | 標頭與長度合法但串流本身損壞的檔案，Go 在載入就拒收，Rust 到播放才發現（雜湊已核對，正式圖包不會發生） |
| `candidate-premultiplied-over` | 離線候選的 `draw.Over` 以預乘 8 位元的 HD 來源計算 | 只有部分透明的像素與 Go 可能差 1；不透明與全透明逐位元相同 |
| `battle-notices-no-log-file` | 延後檢查的拒收訊息以 `eprintln!` 對應 Go 的 `log.Printf` | 沒有日誌檔，只有標準錯誤 |

#### 載入量測

正式 HD 圖包，優化建置（`tools/rust_hd_load_measure.sh`，`measure_theme_load_phases`，每項測試各一個程序，`FD2_RUST_TARGET=target-battle`）：

| 階段 | 時間 | RSS（累計） |
|---|---|---|
| `story_portraits` | 0.164 s | 50 MiB |
| `map_art` | 1.008 s | 166 MiB |
| `facility_art` | 0.413 s | 258 MiB |
| `ui_icon_art` | 0.033 s | 262 MiB |
| `battle_art`（本片新增） | 2.528 s | 269 MiB（+7 MiB） |
| `opening` | 0.612 s | 272 MiB |
| 合計 | 4.758 s | 272 MiB（峰值 272 MiB） |

`measure_theme_load_whole`（`load_theme_art`，載入後丟棄）：2.881 s，載入後 RSS 205 MiB，峰值 272 MiB。同一台機器上其他程序的負載使每次差異可達 1.5 倍：前一片量到 `map_art` 0.623 s，本次兩輪是 1.008 s 與 1.382 s；`battle_art` 在載入器依序載入時量到 2.052 s（+3 MiB），分組並行後在 4 處理器限制下是 2.528 s，在 `tools/rust_r6_facility.sh` 的偵錯建置是 1.1 到 1.7 s（三輪 1.58、1.70、1.71 s，依序載入的對照是 2.09 s）。並行的收益有限，原因是時間花在讀檔與 SHA-256。

載入只核對檔案、路徑、SHA-256 與 PNG 標頭，不解碼：清冊登錄的 2526 個 PNG 畫格（動畫 2118 個 1.38 GB、效果 408 個 0.19 GB）與 86 張場景圖（0.11 GB）都只讀檔、算 SHA-256、讀標頭，一格都沒解碼，所以載入階段只多 3 到 7 MiB；這 1.68 GB 的讀取與雜湊就是上表的 2 秒（Go 載入同樣讀並雜湊每個檔案）。解碼在戰鬥結算前（`prepare_native_physical_body_resources`）：偵錯建置量到每格約 5 到 8 ms，第一章弓手對山賊一場戰鬥的 4 個資源（32 格）0.13 到 0.20 s、RSS +63 MiB（同一次預備內相同雜湊的圖共用像素），換下一場時釋放前一場；86 張場景圖逐一解碼 1.0 到 1.3 s，快取只留最近 12 張。F2 主題下第一章場景預備（含原版素材）第一次 0.33 到 0.41 s，之後 0.07 到 0.12 s。若要讓載入更快，可以把畫格雜湊核對延到預備時；那會改變 Go 的載入時失敗即關閉契約，需要另行定案，這一片沒有做。

#### 仍停在 `todo!` 的分支

第二片之後的清單見「R6 HD 戰鬥繪製與指令演出（#333 第二片）」的「仍停在 `todo!` 的分支」。

#### 測試

Go 側對應的單元測試多半要 GPU 或原版分離包；下列是 Rust 新增的 35 項一般測試（`fd2-game` 913 到 948 項）與 5 項 `#[ignore]`（4 項 `real_art_*` 由 `tools/rust_r6_facility.sh` 執行，1 項手動掃描）：

- 畫格組載入與按需解碼（`modern_hd_battle_assets_test.rs`，8 項）：Go `TestModernHDBattleAssetsCompleteAndAtomic`（完整資源、未預備取畫格報錯、重複資源、六種壞資源不發布）、`LazySetAtomic`（載入不解碼、預備失敗不發布也不釋放舊圖、成功預備釋放前一個）、`EmptyFrameRequiresCompleteNativeMask`（九種遮罩與墨跡組合）、`ExplicitBoundsAtomic`（八種明確 HD 矩形）、`ExplicitBoundsJSON`；Rust 新增：延後檢查拒收退回原版並通知一次、`visual_scale_percent` 只收 100 與 115 且只有 FIGANI 動畫可帶、`modernBattleHDContract` 的角色、封存與資源對應。
- 場景圖（`modern_hd_battle_surface_test.rs`，8 項）：第一次使用才解碼且主題複本共用、必須是同一個製作來源（像素、遮罩、尺寸）、十六種載入契約違規不發布、四種延後拒收（缺端點、全滿遮罩有透明、壞 PNG 資料）各通知一次、檔案在載入後被改是硬性錯誤、快取只留最近 12 張（最近用過的不被擠掉、被釋放的再用時重新解碼）、無快取項目、透明度端點判斷。
- 撞擊音效（`modern_hd_physical_sfx_test.rs`，4 項）：cue 與雜湊、Ogg 標頭與時間上限（十三種）、群組要五個 cue 且十三種契約違規不發布、`modern_physical_sound` 取代與保留原音。
- 清冊載入與狀態欄（`modern_hd_battle_theme_test.rs`，5 項）：面板、圖示與呈現設定載入；二十五種壞項目都不改主題；呈現設定只收核准值（八種壞檔與 4096 位元組上限）；清冊身分；HD 狀態欄換成主題面板、血條位置與顏色不變、沒有面板的主題照原版。
- 捲動來源（`modern_hd_battle_scroll_test.rs`，7 項）：Go `ScrollSurfaceKeepsOpaqueZeroAndTransparentMask`、`ScrollMetadataRejectsBeforePartialSources`（加八種中繼資料與兩種底圖、背景幾何違規）、合成的寬幅目標在兩個方向逐格重組出原生捲動畫格（含換列與遮罩歷史）、不改輸入；原版分離包的第一章弓手對山賊場景：出發、捲動與本體的來源逐格重組出原生畫格，七對審查過的背景（Go `FD2_HD_SCROLL_SCENERY`）與兩個方向。
- 離線候選（`modern_hd_battle_candidate_test.rs`，3 項）：Go `NativeGeometry`（三個位置、三個方向、兩種旗標與填色、兩種位移與原生合成器逐像素相同）、`HDDetailsAlphaAndFill`、`RejectsInvalidSources`。
- `real_art_battle_art_loads_on_demand_from_the_private_pack`：264 動畫、23 效果、86 場景圖、5 個撞擊音效、面板、四個圖示、呈現設定都載入，載入時一格都沒解碼；量測時間與記憶體。
- `real_art_battle_assets_pass_the_deferred_checks_when_prepared`：每 20 筆動畫與每 4 筆效果（221 格）通過延後檢查、預備一場戰鬥的四個資源（32 格）、86 張場景圖逐一對上原生來源並通過檢查，量測解碼時間。
- `real_art_battle_status_bar_draws_the_registered_hud_panel`：正式面板畫在狀態欄上。
- `real_art_physical_scene_preflights_the_registered_hd_battle_art`：F2 主題下的場景預檢通過，原生畫格與沒有主題時逐位元組相同，`modernHDBattleWanted` 與清冊登錄一致。
- `scroll_scene_sweeps_every_native_background_in_faithful_mode`（`#[ignore]`，手動執行）：56 個原生背景各當一次攻方背景與守方背景、兩個方向，共 224 個場景，預備與本體建立全部成功。

`direct_pix_sites_are_reviewed`（`canvas/display_list_test.rs`）的審查表不變：新程式碼只用 `pixels_mut()`／`read_pixels()`。

#### 驗證

2026-11-30，工作樹 `work/wt-battle`（`f1c0165d` 之上），建置目錄 `target-battle`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（主工作區的原版與 remake 素材以環境變數指定） | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 948 passed、0 failed、43 ignored（相對 #332 第二片的 913／38 新增 35 項、5 個 `#[ignore]`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 21 passed（原有 17 項加 4 項 `real_art_*`） |
| `scroll_scene_sweeps_every_native_background_in_faithful_mode`（`--ignored`） | 224 個場景預備與本體建立全部成功，0 個被拒 |
| `tools/rust_hd_load_measure.sh`（`FD2_RUST_TARGET=target-battle`） | 見「載入量測」 |

`fd2-app` 的 clippy 與第 2 到 30 章的受控重播沒有在這一輪跑（`fd2-app` 未改、所有新項目都是 `pub(crate)`；重播由主迴圈執行）。原版與 F2 的畫面不變靠現有測試保證（整套 948 項含原版、F2 的戰鬥、設施、整備、商店、教會、狀態、到期、獎勵畫格測試全數通過），以及新增的原版分離包場景測試：出發、捲動與本體的來源重組出的索引畫面都等於原生畫格。原版模式新增的行為只有捲動與出發來源的檢查（見「原版模式的檢查」），七對審查過的背景與 224 個掃描場景都通過；若重播有任何一章改變，請先看那三處。

### R6 HD 戰鬥繪製與指令演出（#333 第二片）

開關仍固定原版：`main.rs` 的 `interface_mode` 與工具列「介面」鈕沒有動。原版（F2、F11 都關）的畫格、狀態、延遲與 ACK 不變：HD 繪製分支都在 `modern_story_portraits` 之後。原版模式也執行的新程式與 Go 相同，是演出建立時的失敗即關閉檢查，見下「原版模式的檢查」。

#### 移植的 Go

- `modern_hd_battle_gpu.go`：HD 戰鬥世界的合成（`ModernHDBattleGPU::draw`）、層序、畫格鍵（SHA-256）、快取重用、鏡頭擁有者。Go 在 GPU 上用 Kage 著色器合成 1920×1200 的世界；Rust 在 CPU 以 `Picture` 合成（見 KNOWN_DIFFERENCES `battle-shader-cpu`）。著色器只依取樣到的像素與 uniform、與位置無關，所以先對貼圖逐像素套用同一組運算（填色 33、減色、朝目標色混合，`f32`，用 `u2f`／`f2u` 模擬 llvmpipe 的 8 位元取樣與寫回），再以 `draw_image`（最近鄰、頂點對齊）畫到世界圖。底圖（320×200 調色盤圖）放大 6 倍；沒有鏡頭縮放時用快速路徑逐列複製（測試 `base_fast_path_equals_the_generic_draw` 證明與 `draw_image` 逐位元相同）。
- `modern_hd_battle_camera.go`：鏡頭幾何（`Scale(zoom)` 加 `Translate((1-zoom)*W/2, (1-zoom)*H/2)`）、層裁切（`floor`／`ceil`）、`presentationZoom`（54 格的 smoothstep，最大 1.07，擁有者或主題改變時重新開始）、`modernBattleCameraBase`（兩個面板區在底圖清零、只有兩個完整面板與場景都綁定時啟用）。打擊停格（`modernPhysicalImpactHoldMillis`）第一片已移植。
- `modern_hd_battle_runtime.go`：`modernHDBattlePlan`（HD 畫格、場景圖、面板文字、鏡頭底圖）、`publishModernHDBattle`、`publishModernHDBattlePlan`、`modernHDBattlePreludeSources`、`drawModernHDBattlePrelude`、`drawModernHDBattleBody`、`syncModernHDBattleOwner`；`ModernHDBattleSource` 補 `SurfaceLUT`、`PackedShader`、`PackedColours`，`ModernHDBattleSources` 補 `FlameEmbers`。
- `modern_hd_battle_surface_lut.go`：基底與 profile（`Arc` 加內部鎖，來源複製後共用同一份快取）、`validate`、`nativeFrame`、`prepare`、`prepared`、`prepareModernBattleSurfaceSource`。`modern_hd_packed_colour.go`：指令 6 受擊色循環的打包著色（來源、貼圖鍵、四近鄰色差插值）。`modern_hd_flame_embers.go`：指令 29 的 22 個火星層與取樣游標。
- `modern_hd_ordinary.go`、`modern_hd_ordinary_scenery.go`、`modern_hd_command0.go`、`modern_hd_command1.go`、`modern_hd_command5.go`、`modern_hd_compound.go`（除地圖尾段）：一般指令與複合指令的畫格庫綁定、背景與台座的原生 LUT 變體比對、畫格庫預備、`drawModernHDCompoundFrame`。Go 的 `modernHDCommandBankSource` 與各工作的 `modernFrame()` 在 Rust 是 `ModernHDCommandBank`（`source_frames`、`source_frames_mut`、`group_mut`）與 `ModernHDFrameJob`（`modern_frame_slot`，回傳群組與序號）；Go 的畫格是指標，Rust 的畫格由工作持有，繪製時 `Game::draw_modern_hd_job_frame` 把畫格暫時取出、畫完放回，工作留在 `Game` 裡，所以擁有者與鏡頭不會被當成換了演出。
- `modern_hd_split_strike.go`：指令 24、29、30（分割打擊）的畫格庫（`bindModernHDSplitStrike`、`addTarget`、`actorEndSources`、`targetEndSources`、`frame`、`modernFrame`）與暫存（`stageModernHDSplitStrikeBanks`、`stageModernHDSplitStrikeTargetBanks`）。
- 呼叫端：`native_physical_scene.rs` 的出發與捲動、`native_physical_body.rs` 的本體、`native_palette_ramp.rs` 與 `present.rs` 的物理演出返回 DAC、`present.rs` 無畫面重播的三處。`PlayerRunner::draw_window_layers` 在戰鬥世界可見時回傳它（`has_hd_window_layers` 也在主題登錄了戰鬥動畫或場景圖時為真，外殼走 CPU 路徑）。
- 指令 28 的建立補上 Go 的 HD 暫存與發布：`prepareModernBattleSurfaceSource`（背景與台座場景圖）、`stageBattleHDBanks`、面板文字收集、`bindModernBattlePanelFrames`、`publishHD`。
- 指令演出（`start_native_command0_presentation` 等的建立函式）依 Go 建立畫格庫並綁定背景台座、面板文字、預備素材；`native_damage_command_base` 補面板文字收集器（`localizedNativeCommand0Base` 的 `panelText`，整張底圖成功才提交）。

#### 指令演出的 HD 畫格

| 指令 | 畫格庫 | 來源 | 備註 |
|---|---|---|---|
| 0 | `ModernHDCommand0Frames`（前奏、施放者、脈衝、目標、尾段） | `bindModernHDCommand0` | 目標段依 FDOTHER 排程逐格綁特效層 |
| 1、4、5 | `ModernHDCommand5Frames` | 指令 1：`bindModernHDCommand1Sources`；指令 4、5：`bindModernHDCommand5Handler` | Rust 的指令 1 與指令 4、5 合成一個工作（`NativeCommand5PresentationJob`），形狀與 Go 的 `modernHDCommand1Frames` 相同；指令 1 的轉場用 `build_native_command1_transition_sequence` 取來源 |
| 2、3、6、7、8 | `ModernHDOrdinaryFrames` | `bindModernHDOrdinarySources` | 指令 6 帶打包著色；指令 2 的 `targets` 階段對應處理器群組 |
| 9 AI | 同上 | 同上 | 處理器的演出者用待機動畫 `actorIdle`（Go 同），其餘指令用 `actorEffect` |
| 28 | `NativeCommand28Sequence`（原本就綁了來源） | `bindModernPhysicalBaseScenery` | 第二片補 HD 暫存與發布、面板文字綁定與 `present_native_command28` 的 HD 繪製 |
| 32、33、34、35 | `frames`（複合畫格） | `bindModernHDCompoundPrelude`、`Actor`、`ActorSlide`、`Frames`（滑入、主段、尾段）、`bindModernHDCompoundScenery` | 地圖尾段（`bindModernHDCompoundMap*`、`stageModernHDCompoundMap`）屬 #334 |
| 24、29、30 | `ModernHDSplitStrike` | `bindModernHDSplitStrike` | 指令 29 另帶火星游標 |

一般指令的畫格庫建好後依序做：`bindModernHDOrdinaryScenery`（逐格比對底圖與六種原生 LUT 變體，只接受完全吻合的，並用原生畫格重建底圖核對）、`bindModernBattlePanelBank`、`prepareModernHDCommandBanks`（BG／TAI 場景圖與 FIGANI／FDOTHER 畫格解碼）。HD 畫格先於原生畫格：`present_native_commandN` 開頭試 `draw_modern_hd_compound_frame`，畫成就標記已呈現，失敗就取消演出，主題沒有登錄這一格會用到的資源就落到原生畫格。

#### 原版模式的檢查

Go 在原版模式也執行，Rust 之前沒有；第二片依 Go 無條件執行：

| 位置 | 失敗 |
|---|---|
| `bindModernHDCommandOpening`、`bindModernHDCommand0`、`bindModernHDCommandTail`、`bindModernHDOrdinarySources`、`bindModernHDCommand1Sources`、`bindModernHDCommand5Handler`：來源索引、鏡頭外的底圖長度、特效索引、打包著色值 | 演出建立失敗，不改任何單位或亂數 |
| `bindModernHDOrdinaryScenery`：每格底圖必須吻合背景與台座的某個原生 LUT 變體，且用原生畫格重建後與底圖相同 | 同上 |
| `bindModernHDCompound*`、`bindModernHDCompoundScenery`（指令 32 到 35） | 同上 |
| `bindModernHDSplitStrike`、`addTarget`（指令 24、29、30） | 同上 |
| 面板文字收集（`renderBattlePanelText` 的 `collected`）：有字型與在地化名稱時先點陣化預檢 | 同上 |

#### 偏離 Go 的地方（KNOWN_DIFFERENCES）

| 名稱 | 差異 | 影響 |
|---|---|---|
| `battle-shader-cpu` | 世界在 CPU 合成：著色器的填色、減色、混色先對貼圖逐像素套用，再以 `draw_image` 畫（`f32`，用 llvmpipe 的 8 位元換算） | 沒有 GPU 的黃金可對；不透明像素與 Go 的 CPU 後端模擬一致，部分透明像素與混色在最後一位元可能差 1 |
| `battle-quality-fixed` | 品質固定 full（1920×1200，密度 1），沒有 `setQuality` | 與地圖世界相同 |
| `hd-job-frame-take` | 畫格由工作持有，繪製時暫時取出；面板文字的 raster 快取跟著畫格存放 | 沒有可觀察的差異 |
| `hd-before-native-check` | 指令 2、3、5、6、7、8、9 AI 的 `present_native_commandN` 在取原生畫格之前先試 HD（Go：原生畫格存在才試）；指令 0、24、28、29、32 到 35 與 Go 同序 | 只影響原生畫格與 HD 畫格不成對的損壞工作 |
| `ack-scratch-canvas` | 沒有畫面的呈現回報（章重播）在要畫 HD 時畫到丟棄的 640×400 畫布 | 原版模式不建畫布 |
| `split-strike-panel-copy` | `ModernHDSplitStrike.bind_panel_text` 保存收集器的複本（Go 保存指標） | 綁定時收集器已完成，內容相同 |
| `physical-sfx-encoded`（第一片） | 撞擊音效保存 Ogg 位元組，解碼在 `fd2-app` | 見下「撞擊音效」 |

#### 撞擊音效的播放端

`modern_physical_sound` 回傳主題的 Ogg 位元組（48 kHz 單聲道）。`native_physical_body.rs` 把它交給 `play_native_physical_sound`，`new_pcm_voice` 把位元組放進 `AudioVoice::encoded`。`fd2-app/src/audio.rs` 的 `VoiceSync` 依 `AudioVoice::serial` 開始播放，`Fd2Sound::decoder` 依開頭位元組（`OggS`）選 `go_ebiten_audio::vorbis::decode_with_sample_rate(44100)`（`go_oggvorbis` 到 `go_vorbis`，重取樣為 Ebiten 的加窗 sinc），輸出 44.1 kHz 雙聲道。沒有改 `fd2-app` 的程式。測試 `real_art_physical_impact_ogg_decodes_and_plays_through_voice_sync`（`fd2-app/src/audio/audio_test.rs`，`#[ignore]`，手動用 `FD2_TEST_OPENING_CATALOG` 與 `FD2_TEST_OPENING_PACK`）以圖包裡的撞擊音效走同一條路：解碼成功、取樣數與最後一個 Ogg 頁的取樣位置相符、不是靜音、兩個聲道相同、`VoiceSync` 開始播放。

#### 每幀成本

優化建置（`cargo test --release`，`FD2_RUST_TARGET=target-battle`，4 處理器限制，同一台機器上其他程序的負載使每次差異可達 1.5 倍）。測試 `real_art_physical_battle_draws_every_stage_in_hd_and_measures_the_frame_cost`（第一章弓手對山賊，兩個方向，正式 HD 圖包）對每一格量 `modernHDBattlePlan` 加世界合成（不含外殼的貼圖上傳）：

| 階段 | 格數 | 最小 | 平均 | 中位 | 最大 |
|---|---|---|---|---|---|
| 前奏 | 9 | 6.6 到 7.5 ms | 12.9 到 14.7 ms | 12.7 到 14.3 ms | 17 到 19 ms |
| 出發與捲動 | 33 到 34 | 5.4 ms | 10.2 到 10.3 ms | 7.2 到 7.6 ms | 25 到 28 ms |
| 本體 | 130 到 131 | 0.33 到 0.35 ms | 9.5 到 9.9 ms | 7.8 到 8.3 ms | 28 到 29 ms |

60 Hz 的幀預算是 16.7 ms：平均在預算內，前奏與有多個大尺寸 HD 人物的格子超出。成本主要是每層的 `draw_image`（HD 人物約 830×857 像素，單層 1.7 到 2.6 ms）。測試設定（`opt-level = 1`）下同一組格子平均 35 到 45 ms；`draw_quad` 的兩條捷徑（全零來源保留目的端、不透明來源直接覆蓋，`blend_shortcuts_are_exact` 證明與通式相同）與底圖快速路徑把測試設定的平均從 70 到 80 ms 降到 35 到 45 ms。畫格鍵的 SHA-256 每格 0.1 到 0.6 ms。

#### 仍停在 `todo!` 的分支

只開 F2（`modern_story_portraits` 帶這張圖包、介面原版）時，戰鬥路徑走得到的 `todo!`：

| 位置 | 條件 | 屬於 |
|---|---|---|
| `modern_hd_compound.rs` `stage_modern_hd_compound_map` | 指令 32、33、34、35 的演出建立時，主題登錄了 125 組 HD 地圖精靈（正式圖包都有） | 已由 #334 A 片移植（見該小節）：複合地圖尾段的 HD 世界（`newModernHDCompoundMapScene`、`bindModernHDCompoundMap*`、`stageModernHDCompoundMap`、`drawModernHDCompoundMapFrame`） |
| `native_command9_player_presentation.rs`（兩處） | 玩家指令 9（地圖治療）的 HD 幀 | #334 |
| `native_ch28_post_present.rs`（兩處） | 第 28 章死亡素材 | #334 |
| `native_ch20_sky_key.rs`（兩處） | 第 20 章天空之鑰 | #334 |

指令 0、1、2、3、5、6、7、8、9 AI、28、24、29、30 的畫格庫在 F2 下全部走 HD，不再停在 `todo!`，也不退回原生畫面。指令 32 到 35 的戰鬥段（前奏、施放者、滑入、效果、背景台座）也畫 HD；地圖尾段已由 #334 A 片移植（見「R6 HD 複合地圖尾段、道具與修飾、指令 10 到 12、第 23 章舞台（#334 A 片）」）。

開關全開（F2 加 F11）另外走得到：`modern_hd_interface_enabled()` 且面板文字非空時戰鬥畫格要點陣化面板文字（已移植）；其餘與上表相同。#332 的指令環、HUD 與治療等地圖層項目在各自的小節。

仍未做的項目：

| 項目 | 原因 |
|---|---|
| F2／F11 在演出進行中切換時對指令庫的重新預備（`player_shortcuts.go` 的 `prepareModernHDCommandBanks` 區塊、`modernCompoundFigureResources`） | 切換快捷鍵的程式不在這一片；開關固定時不會走到 |
| `modernHDFlameEmberTick`、火星層、分割打擊用真實圖包的整場演出 | 有單元測試與原版素材的建立測試，沒有 F2 加真實 HD 圖包的整場繪製測試（圖包的 FIGANI 104 第 14 格雜湊決定是否畫火星） |
| 指令 0、1、2、3、5、6、7、8、9 AI、32 到 35 用真實 HD 圖包的整場演出 | 同上：單元測試涵蓋綁定與繪製選擇，沒有整場建立加繪製的真實素材測試（建立一場指令演出需要整套戰場夾具） |

#### 測試

新增的一般測試與 `#[ignore]` 見下表（`fd2-game`）：

| 檔案 | 內容 |
|---|---|
| `modern_hd_battle_gpu_test.rs` | 底圖六倍放大與調色盤、原生層遮罩與矩形、HD 層一比一與不透明度、填色 33 與減色與混色、裁切與鏡頭固定層、鏡頭幾何與裁切、`presentationZoom` 的 smoothstep 與重新開始、相同計畫重用世界與失敗不留半張、十七種無效計畫、粒子層序、打包著色快取、底圖快速路徑與 `draw_image` 逐位元相同 |
| `modern_hd_battle_runtime_test.rs` | 計畫使用登錄的 HD 畫格與原生退路、失敗即關閉（未預備、不支援的 archive、無效裁切、LUT 需要場景來源）、面板文字層、視覺縮放、鏡頭啟用與關閉、發布清空螢幕與縮到邏輯畫面、擁有者與主題改變重設、複合畫格只在登錄時畫 HD |
| `modern_hd_ordinary_test.rs` | 一般指令來源的層序與偏移、打包著色與十項失敗、指令 1 與 5 的來源版面、`modernHDCommandShade`、尾段（LUT 12 到 14、待機推進）、開場（前奏、施放者、脈衝、五種失敗）、複合各段與調色盤混色、複合前奏、施放者與滑入的契約、背景台座的 LUT 比對與重建核對、畫格庫的群組順序、各工作的畫格槽、畫格取出與放回 |
| `canvas/canvas_test.rs`、`canvas/display_list_test.rs` | `blend_shortcuts_are_exact`（`draw_quad` 兩條捷徑依賴的恆等式）；`.pix` 審查表加三個檔案 |
| `modern_hd_battle_scroll_test.rs` | `real_art_physical_battle_draws_every_stage_in_hd_and_measures_the_frame_cost`（`#[ignore]`，由 `tools/rust_r6_facility.sh` 執行：前奏、出發捲動與本體每一格走 HD 世界、世界不透明且色彩多於 256 色、量每格時間） |
| `fd2-app/src/audio/audio_test.rs` | `real_art_physical_impact_ogg_decodes_and_plays_through_voice_sync`（`#[ignore]`，手動） |

#### 驗證

2026-11-30，工作樹 `work/wt-battle`（`f1c0165d` 之上，第一片與第二片合在一起），建置目錄 `target-battle`。

| 命令 | 結果 |
|---|---|
| `cargo fmt --check` | 通過 |
| `cargo clippy --offline --locked -p fd2-game --all-targets -- -D warnings` | 通過 |
| `cargo clippy --offline --locked -p fd2-app --all-targets -- -D warnings` | 通過（`fd2-app` 只加了一個測試，沒有改程式） |
| `cargo test --offline --locked -p fd2-game --lib`（原版與 remake 素材由環境變數指定） | 983 passed、0 failed、44 ignored（第一片 948／43：新增 35 項、1 個 `#[ignore]`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 22 passed（第一片 21 項加 `real_art_physical_battle_draws_every_stage_in_hd_and_measures_the_frame_cost`） |
| `cargo test -p fd2-app --lib -- --ignored real_art_physical_impact`（手動，圖包） | 1 passed：兩個撞擊音效檔（刀刃與蓋亞，共五個 cue）解碼取樣數 14336 與 25600，與 Ogg 最後一頁的取樣位置相符 |
| `cargo test --release -p fd2-game --lib -- --ignored real_art_physical_battle_draws`（圖包） | 1 passed，數字見「每幀成本」 |

第 2 到 30 章的受控重播沒有在這一輪跑（由主迴圈在合併後執行）。原版模式的畫格、狀態、延遲與 ACK 靠現有的 983 項測試保證（含原版素材的指令 24、29、30 建立測試、戰鬥、設施、整備、商店、教會、狀態、到期與獎勵畫格測試）。原版模式新增的行為都是 Go 無條件執行的檢查（見「原版模式的檢查」）與 `draw_quad` 的兩條位元相同的捷徑；重播若有任何一章改變，請先看一般指令的畫格庫綁定與背景台座的 LUT 比對。

### R6 HD 複合地圖尾段、道具與修飾、指令 10 到 12、第 23 章舞台（#334 A 片）

開關仍固定原版：`main.rs` 的 `interface_mode` 與工具列「介面」鈕沒有動。原版（F2、F11 都關）的畫格、狀態、延遲與 ACK 不變：場景與地圖來源只在主題登錄了 HD 地圖精靈（`map_sprites_hd` 非空）時建立，`bindModernHDCompoundMap*`、`bindModernHDItemDamage`、`bindModernHDModifierFrames` 的長度與重複綁定檢查照 Go 無條件執行（`scene` 為 `None` 時只檢查、不保存畫格來源）。

#### 移植的 Go（`PORTING.json` 的 `r6_334_a`）

- `modern_hd_compound_map.go` 全部：場景與畫格來源型別、`bindModernHDCompoundMap`、`...Ramp`、`...Mask`、`...MaskStage`、`stageModernHDCompoundMap`、`modernCompoundMapFrames`、`drawModernHDCompoundMapFrame`。`modern_hd_compound_map_source.go` 全部：`freezeCompoundMapInput`、場景與畫格來源的 `digest`、`seal`、`validate`、`newModernHDCompoundMapScene`。
- `modern_hd_item_map.go` 全部：`colourModernHDMapLMI`、`bindModernHDItemDamage`、`prepareModernHDItemDamage`。`modern_hd_modifier_map.go` 全部：`freezeModernHDModifierScene`、`bindModernHDModifierPalette`、`bindModernHDModifierFrames`。`modern_hd_map_stage.go` 的 `shadeModernHDImage`、`shadeModernHDMapFigure`。
- `modern_hd_commands10_12_map.go`：`commandHDFloor`、`commandHDSampledTerrain`、`prepareModernHDCommand1012`、`prepareModernHDCommandPrelude`。`modern_hd_commands1012_source.go`：`validateModernHDCommand1012Source`、`validateModernHDCommandPreludeSource`。`modern_hd_map_overlay_assets.go` 的 `modernMapOverlayHDIndices`。
- 呼叫端：指令 32 到 35 的演出建立（`bindModernHDCompoundMapRamp`、`...Map`、`...MapMask`、`...MapMaskStage`、`stageModernHDCompoundMap`）、敵方道具三條路線（回復、指令傷害 0x1cd17、type21 0x1cac7）、玩家修飾八相位、敵方指令修飾（17 到 19）與指令 20 到 27 的尾段（敵方與玩家）、指令 10 到 12 的建立與繪製、0x2189A 前奏的建立與繪製。
- 第 23 章舞台：`modern_hd_map_stage.go` 的 `loadModernMapStageHD`（`ModernStoryPortraitSet::load_map_stage`，在 `load_map_art` 結尾呼叫）、`validate`、`prepareModernHDMapStage`、`colourModernHDStageFigures`；`modern_hd_heal_source.go` 的 `prepareModernHDRadialStage`；`modern_hd_ch23.go` 的 `prepareModernHDCh23`。接線：`prepare_modern_hd_map_frame` 的 `stage_image`（整張舞台底圖插在 `terrain` 最前面，`ModernHDMapFrame::stage_art` 標記）、`prepare_hd_map` 與 `prepare_modern_hd_command_steady_stage`、單位圖的 `unit_colours` 與 HUD 單位的 `colour_image`（世界圖合成取它們優先）、治療的放射幀與前奏的放射幀（舞台底圖那一支）、第 23 章迴圈每次 draw 的 HD 世界。

#### 凍結輸入與場景（偏離 Go）

Go 的場景持有 `indexedmap.NativeFrameInput` 值，Rust 的輸入借用素材，不能存進 `Game`。改法：

- `FrozenCompoundMapInput`（`modern_hd_compound_map_source.rs`）擁有輸入的可變部分（格子、單位、HUD、選擇器快取，選取覆蓋層以兩種全填背景的探針凍結成固定寫入，目的端相依的寫入拒收），素材庫的 bank、視差面在使用當下（`with_input`）從目前的 `NativeMapAssets` 借用；Go 的 bank 指標比對改成 `map_index` 比對。
- 穩定合成（`compose_native_map_frame_buffers`，HD 世界準備好的那一次）同時凍結輸入，存在 `NativeMapHDSteady::input`；Go 的 `freezeNativeCommand9MapInput` 對應 `Game::steady_compound_input`（核對記下的 VGA 與目前的原生 VGA 相同）。交易前的場景取它，交易後的場景取演出建立函式裡剛組出的借用輸入（`freeze_compound_map_scene_input`）。玩家修飾的八個相位因此能各以自己的調色盤重新準備穩定世界（相同第 0 色的相位共用場景與世界）。
- 準備（`stage_modern_hd_compound_map`）在演出建立函式內一次完成：每個場景準備穩定世界與事件世界，每格加上效果層、遮罩層或傷害混色層，核對重建的原生 VGA 與原生製作相同，全部成功才把準備好的畫格交給畫格來源；失敗就不建立演出，不退回原生畫格。
- 簽章：Go 以 `json.Marshal` 取摘要，Rust 以 SHA-256 餵入同一批值；摘要只偵測封印後的改動。指令 10 到 12 與前奏的 `command1012SourceDigest`、`commandPreludeSourceDigest` 不移植（來源在同一個函式內組出、不可能被改寫），原生取樣面、放射十段與最後穩定畫面的重新合成比對照 Go 保留。

#### 原版模式的檢查

Go 在原版模式也執行、Rust 照樣無條件執行（沒有主題或沒有 HD 地圖精靈時只檢查、不保存畫格來源）：

| 位置 | 失敗 |
|---|---|
| `bindModernHDCompoundMap`、`...Ramp`、`...Mask`、`...MaskStage`：畫格長度、重複綁定、遮罩序號、事件相位 | 演出建立失敗，不改任何單位或亂數 |
| `bindModernHDItemDamage`、`bindModernHDModifierFrames`、`bindModernHDModifierPalette`：長度、重複綁定、第 0 色以外的調色盤項目變動 | 同上 |
| `validateModernHDCommand1012Source`、`validateModernHDCommandPreludeSource` 的取樣面與放射段核對 | 同上（只在主題有 HD 地圖精靈時才準備來源，檢查跟著來源） |

原版模式（F2、F11 都關）的畫格、狀態、延遲與 ACK 沒有改變：場景與來源只在 `modern_hd_compound_map_wanted()`（主題登錄了 HD 地圖精靈）時建立，既有的 983 項測試一項都沒有調整。

#### 偏離 Go 的地方（KNOWN_DIFFERENCES）

| 名稱 | 差異 | 影響 |
|---|---|---|
| `compound-frozen-input-owned` | 場景凍結的輸入由 `FrozenCompoundMapInput` 擁有（Go 持有借用素材的 `NativeFrameInput` 值）；bank 在使用時從目前素材借用，Go 的 bank 指標比對改成 `map_index` 相同 | 建立後換了地圖素材（不同章）會被 `validate` 拒收，與 Go 指標不同的結果一致；同章重載素材時 Go 會拒收、Rust 接受（bank 內容相同才可能發生，演出進行中不會重載） |
| `compound-digest-sha256` | 簽章以 SHA-256 餵入同一批值，不用 `json.Marshal` | 只偵測封印後的改動，沒有可觀察的差異 |
| `compound-selection-probe` | 選取覆蓋層以兩個全填背景（0 與 255）的探針凍結成固定寫入，目的端相依的寫入拒收 | 覆蓋層的寫入若依目的端內容而變，Rust 失敗即關閉而不是照 Go 重新執行 |
| `compound-tint-cpu` | 調色盤漸變（`bindModernHDCompoundMapRamp`）以 CPU 的 `shade_pixel` 逐像素套用在 1920×1200 的世界上，不走 GPU 著色器 | 與 `battle-shader-cpu` 同一個理由；最後一位元可能差 1 |
| `compound-no-restage` | （已解除：R6 開關前）演出建立後換了主題，畫格退回原生畫面（以 `modern_theme_token()` 判斷），不重新準備 | 同 `indexed-transition-no-restage` |
| `cmd1012-no-source-digest` | 指令 10 到 12 與前奏的來源在同一個函式內組出，不計 `command1012SourceDigest`、`commandPreludeSourceDigest` | 來源不會被改寫；原生取樣面、放射十段與最後穩定畫面的重新合成比對照 Go 保留 |
| `ch23-no-source-freeze`、`ch23-no-restage` | （`ch23-no-restage` 已解除：R6 開關前；`ch23-no-source-freeze` 保留）第 23 章迴圈就地試做並在失敗時還原，不凍結候選畫面的輸入（`freezeModernHDCh23Source`）也不在換主題時重做 | 失敗即關閉與原生退路與 Go 相同 |
| `stage-art-marker` | 整張舞台底圖永遠是 `terrain[0]`，以 `ModernHDMapFrame::stage_art` 標記（Go 在 `modernHDTerrainDraw` 加 `Stage` 欄位） | 繪製與放射重新著色都只認第一項，行為相同 |

#### 每幀與建立成本

正式 HD 圖包，`tools/rust_r6_facility.sh` 的測試建置（`opt-level = 1`），4 處理器限制，同一台機器的其他負載使時間可差 1.5 倍。處理程序的常駐記憶體沒有量（映像沒有 `/usr/bin/time`），下表的記憶體是準備好的畫面裡不重複的圖的位元組數。

| 演出 | 建立 | 世界格數 | 不重複的圖 | 整場畫完 |
|---|---|---|---|---|
| 指令 33 地圖尾段（含戰鬥段） | 261 ms | 81 | 68 張 6 MB | 11 秒（含 `run_compound` 的步進與逐格 1 tick） |
| 敵方 type21 道具 | 72 ms | 38 | 57 張 5 MB | 1.6 秒（約 43 ms 每格，含繪到 640×400 畫布與步進） |
| 敵方指令傷害道具（type24） | 106 ms | 40 | 66 張 5 MB | 1.0 秒 |
| 玩家修飾八相位 | 13 ms | 8 相位各一個穩定世界 | 45 張 4 MB | 逐相位繪製通過 |
| 指令 10 | 170 ms | 11 幀前奏加 22 張結果幀加主幀 | 57 張 30 MB | 繪製與步進通過 |

調色盤漸變的每一格（`shade_pixel` 掃 1920×1200）是建立時一次做完，繪製時不再計算。指令 10 的 30 MB 是結果層用合成的純色圖（正式圖包沒有登錄 `map_overlays`），不代表正式素材的大小。

#### 仍停在 `todo!` 與未做的分支

只開 F2 時，A 片範圍內沒有可到達的 `todo!`。F2 加 F11 的 A 片路徑（介面開啟時的 HUD 面板與指令環）沿用 #332 的 `apply_modern_hd_map_hud`，也沒有新的 `todo!`。

玩家指令 9、第 28 章死亡與第 20 章天空之鑰屬 B 片（本片沒有碰），見下一節。指令 10 到 12 的結果層要 `map_effects`、`map_overlays`，這兩類素材由 B 片的載入器（`loadModernMapOverlayHDAsset`）載入；整合後正式圖包下指令 10 到 12 能建立（見「A、B 整合」）。

沒有做的項目：

| 項目 | 原因 |
|---|---|
| 0x22253 單位登場的 HD 幀（`modern_hd_unit_present.go` 的 `freezeModernHDUnitPresentSource`、`validate...`、`prepareModernHDUnitPresent`、`rasterUnitPresentHDRegion`、`unitPresentHDStripRows`、`stageModernHDUnitPresent`，約 400 行） | 本片沒有排到。Rust 的 `NativeUnitPresentJob::hd_frames` 目前永遠是空的，F2 下單位登場畫原生畫格，沒有 `todo!` 擋住，要另開一片補；已在「R6 開關前：單位登場、切換重新準備與 restage」移植。 |
| `modernHDCommand0Frames.resources`、`modernHDCommand1Frames.resources`、`modernHDCommand5Frames.resources`、`modernHDOrdinaryFrames.resources`、`modernHDSplitStrike.sourceFrames`、`modernCompoundEffectResource`、`modernCompoundFigureResources` | 只被 F2／F11 在演出進行中切換時對指令庫重新預備的程式呼叫（`player_shortcuts.go`），開關固定時走不到；已在「R6 開關前：單位登場、切換重新準備與 restage」移植。 |
| 第 23 章整個迴圈在真實 HD 圖包下的整場繪製 | 只驗證舞台底圖載入、來源核對與合成夾具的繪製；整個 0x10652 迴圈需要整套第 23 章戰場，沒有夾具 |

#### 測試

| 檔案 | 內容 |
|---|---|
| `modern_hd_compound_map_test.rs` | 原版模式的檢查在沒有場景時照 Go 執行；綁定的原子性；漸變的混色與目標色；遮罩序列奇偶幀；畫格來源改動被偵測；沒有 HD 世界時階段不做事；原生道具演出不受主題影響；HD 道具演出畫完；道具傷害混色畫格與重新著色的人物；宣告的 LMI 圖庫核對與原生圖放大；LMI 重新著色保留恆等與 alpha；玩家修飾每個第 0 色一個世界；第 0 色以外變動被拒收；漸變世界朝目標混色；指令 32 到 35 各一個整場演出（子行程）；第 23 章迴圈的 HD 世界與換主題退回原生；4 項 `#[ignore]` 的 `real_art_*` |
| `modern_hd_commands10_12_map_test.rs` | `commandHDFloor` 向負無限大取整；取樣地形沒有 HD 地形時透明、幾何錯誤失敗；指令 10 到 12 每一格與前奏準備並繪製；世界或圖庫不完整時失敗即關閉；原生取樣面改動被拒收 |
| `modern_hd_map_stage_test.rs` | 列旋轉驗證；底圖只留在地形沒有寫入的像素；底圖隨調色盤；放射重新著色依計數取圖；穩定世界帶舞台與重新著色的人物；`#[ignore]` 的 `real_art_map_stage_loads_and_matches_the_original_source`（正式圖包、原生來源雜湊、完全不透明） |
| 既有測試檔 | `native_ai_item_presentation_test.rs`、`native_command{10_12,32,33,34,35}_presentation/*_test.rs` 的夾具改成 `pub(crate)`，沒有改任何斷言 |

#### 驗證

2026-11-30，工作樹 `work/wt-compound`（`b31904e0` 之上），建置目錄 `target-compound`。

| 命令 | 結果 |
|---|---|
| `cargo fmt --check` | 通過 |
| `cargo clippy --offline --locked -p fd2-game --all-targets -- -D warnings` | 通過 |
| `cargo test --offline --locked -p fd2-game --lib`（原版與 remake 素材由環境變數指定） | 1012 passed、0 failed、49 ignored（基線 983／44：新增 29 項、5 個 `#[ignore]`） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 27 passed（基線 22 項加 4 項複合地圖與指令 10 的 `real_art_*` 加 1 項舞台） |

第 2 到 30 章的受控重播沒有在這一輪跑（由主迴圈在合併後執行）。若有任何一章的原版模式畫格改變，先看 `native_command_modifier_presentation.rs` 與 `native_ai_item_presentation.rs` 的建立函式：它們是本片唯一在原版模式也會走的新程式，內容是 Go 無條件執行的長度與重複綁定檢查。

### R6 HD 指令演出：覆蓋層載入器、第 28 章死亡、天空之鑰與指令 9（#334 B 片）

開關仍固定原版：`main.rs` 的 `interface_mode` 與工具列「介面」鈕沒有動。原版（F2、F11 都關）的畫格、狀態、延遲與 ACK 不變：每個新分支都在 `modern_story_portraits`（HD 美術）之後。唯一在原版模式也執行的新程式是第 23 章死亡演出的凍結來源檢查（Go 同，見下「原版模式的檢查」）。

移植的 Go（`PORTING.json` 的 `r6_334_b`，20 個函式加 7 個補上 HD 分支的函式）：

- `modern_hd_map_overlay_assets.go`：`loadModernMapOverlayHDAsset`（`read_native_lmi_bank`：核對 `bank.json` 雜湊並讀原生 LMI1 圖庫）、`modernMapOverlayHDIndices`、`loadModernMapOverlayHDWithNative`。清冊分派與結尾的群組檢查（`hasPlayer9Results` 與 `mapEffects` 要成對）在 `ModernStoryPortraitSet::load_map_overlay_art`，接在 `player_theme_loader` 的 `load_battle_art` 之後。十組圖格（資源 5：死亡 12、玩家指令 9 結果 13、治療數字 10；資源 6：玩家指令 9 效果 27、道具 8、治療效果 7、複合尾段 12／65、修飾尾段 39、單位出場 11）共 204 張 PNG，載入時逐張核對檔案、雜湊、標頭尺寸（原生圖格的 6 倍）、來源圖格身分與透明度，全部成功才發布。治療因此改走 Go 的「宣告了 HD 圖格組」分支（`validate_heal_hd_banks` 逐格核對、效果與數字用 HD 圖）。
- `modern_hd_death_runtime.go`、`modern_hd_death_stage.go`：`prepareModernHDDeathFrames`（26 幀：13 個姿勢、A 組六幀與 B 組六幀的 FDOTHER #5 圖層、最後的穩定重繪）、`modernHDDeathInput`、`deathStageDigest`、`validateModernHDDeathStageSource`。`todo!` 兩處（建立與繪製）移除。
- `modern_hd_sky_key.go`、`modern_hd_sky_key_assets.go`：`modernSkyKeyWorld.digest`、`freezeModernSkyKeyWorld`、`prepareModernHDSkyKey`（捲動、FDOTHER #34 首段與尾段、ANI #0、白閃與還原）、`modernSkyKeyPair`、`preflightModernSkyKey`、`skyKeyPaletteMatches`，以及 `validateFDFrame`、`validateANIFrame` 的公開入口。`todo!` 兩處移除。
- `modern_hd_player9_map.go`：`freezeNativeCommand9MapInput`、`prepareModernHDPlayer9Frames`（八段調色盤、27 張效果、22 張結果、保持段）；`native_command9_player_presentation.go` 的 HD 分支。`todo!` 三處（兩處在演出，一處在 `freeze_native_command9_map_input`）移除。
- `modern_hd_map_stage.go`（只有調色盤的部分）：`shadeModernHDImage`、`shadeModernHDMapFigure`、`colourModernHDStageFigures`（整合後與 A 片的舞台載入、`prepareModernHDMapStage` 同在 `modern_hd_map_stage.rs`）。`ModernHDMapUnitDraw` 新增 `colour_image`（Go `ColourImage`），HD 世界合成與 HUD 單位以它取代主題的單位圖；`ModernHDMapUnitDraw` 因此不再是 `Copy`。
- 稽核列：`native_death_audit.rs` 補上 HD 呈現時的 `unit_death_viewport` 與 `unit_death_layers`（`presentedHD` 為真且有呈現的世界時才寫，與 Go 相同）。

#### 偏離 Go 的地方

- Rust 的 `NativeFrameInput` 借用素材與戰場狀態，不能存進 `Game` 或工作（同 `modern_hd_steady_world.rs`）。Go 的 `nativeMapFrameSource`（穩定合成的整份輸入）在 Rust 以 A 片的 `FrozenCompoundMapInput` 取代（穩定合成成功時記進 `NativeMapHDSteady::input`，用時以目前素材庫借出）。B 片原本另做的輸入食譜（`NativeMapSteadyRecipe`、`with_native_map_steady_input`）已在整合時刪除，見「A、B 整合」。
- 天空之鑰：凍結的世界存凍結輸入、`work`、`vga` 與簽章；準備幀時以目前素材庫借出輸入並以簽章核對（Go 同：凍結來源改變就失敗）。只有 HD 主題與天空之鑰圖庫都在時才凍結（Go 在原版模式也凍結，結果只給 HD 讀）。圖庫在 `Game::modern_opening.sky_key`（與開場共用 ANI #0），不在主題集合；`ModernOpening::load` 補上 Go 的成對檢查。
- 玩家指令 9：凍結與準備在 `prepare_modern_hd_player9_frames` 內一氣呵成，錯誤直接回傳（Go 存進 `hdInputErr` 後由準備函式回報）；凍結輸入合成出的 VGA 必須等於目前的原生畫格，選取覆蓋層「不依目的緩衝」的檢查在凍結時做。整合後場景用 A 片的 `new_modern_hd_compound_map_scene`（封存、驗證、第 23 章暫存底層），見「A、B 整合」。
- 死亡：Go 把每幀的輸入存在工作（`hdInputs`）；Rust 以 `state_frames` 的快照加 15 個 HUD 輸入重組（`modern_hd_death_input_source`：姿勢各自一個；A 組用最後一個可見姿勢，雖然發布的狀態已經 inactive；B 組用標記之後；最後一幀用重繪之後）。HD 幀、摘要與重組比對都在建立當下做完。摘要用位元組雜湊取代 JSON 雜湊，只比較同一份來源的兩次計算。
- 載入器對同一資源的原生圖庫只讀一次（Go 每個清冊項目各讀一次）；`load_modern_map_overlay_hd_with_native` 回傳新圖格由呼叫端併入，失敗時不改主題（Go 就地發布，失敗時同樣不改）。
- 換主題不重做幀（Go 的 `stageModernHDSkyKey`、死亡與指令 9 的 `applyTheme` 階段式發布不移植）：工作持有準備幀時的主題序號，序號不符就畫原生幀。天空之鑰每一步以目前的主題重新準備，所以換主題後下一步就是新主題的 HD 幀；死亡與指令 9 的幀在建立時一次準備好，換主題後該次演出剩下的幀畫原生幀。 已在「R6 開關前：單位登場、切換重新準備與 restage」解除。

#### 原版模式的檢查

Go 在第 23 章（map 23）的死亡演出建立時，原版模式也凍結每幀輸入（`freezeCompoundMapInput`）、封存 `deathStageDigest`，並以 `validateModernHDDeathStageSource` 重組 26 幀比對；失敗就整個死亡預檢失敗。Rust 之前沒有這個檢查，這一片照 Go 補上：

| 位置 | 條件 | 失敗 |
|---|---|---|
| `start_native_unit_death_present_mode`（地圖編號 23） | 同幀暫存底層存在；每幀輸入沒有選取覆蓋層；摘要重算與封存相同；基準緩衝與色盤的尺寸；素材 bank 位址；前 13 幀、B 組暫存緩衝加六幀圖層、最後穩定重繪都能由凍結的輸入逐位元重組 | 整個演出不啟動（`start` 回錯誤，不改任何狀態） |

其他地圖沒有暫存底層，不做這項檢查。這個檢查在原版模式的實測：整套測試沒有任何原版測試改變（983 項全過，含第一章的死亡演出）；`real_chapter_24_death_passes_the_frozen_stage_checks_in_faithful_mode` 以真實的第 24 章（map 23）戰場與原版分離素材跑過一次，預檢通過、封存的凍結來源與原生 26 幀逐位元相同。

#### 沒有移植的項目與原因

| 項目 | Go | 原因與現況 |
|---|---|---|
| 第 23 章舞台底圖 | `prepareModernHDMapStage`（`modern_hd_map_stage.go`）、`scene.stage` | 已在整合時接上（A 片的移植），見「A、B 整合」。 |
| 換主題時重做幀 | `stageModernHDSkyKey`、死亡與指令 9 的 `applyTheme` | 見「偏離 Go 的地方」。已在「R6 開關前：單位登場、切換重新準備與 restage」移植。 |
| 複合場景 | `newModernHDCompoundMapScene`、`modernHDCompoundMapScene.digest`、`freezeCompoundMapInput` | 指令 9 已在整合時改用 A 片的實作。死亡以自己的摘要與狀態快照重組比對取代（`hdInputs` 是 26 份狀態快照，不是凍結輸入）。 |
| 稽核列的 `unit_death_presented_hd`、`unit_death_targets` | `native_death_audit.go` | 已在「R6 開關前：效能觀測、稽核欄位與啟動降級」移植。 |

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `sky-key-no-restage` | （已解除：R6 開關前）換主題時不重做目前這一格的 HD 幀 | 換主題的那一格畫原生幀，下一步起是新主題的 HD 幀（Go 立刻重做） |
| `sky-key-world-frozen-with-theme` | （已解除：R6 開關前）只有 HD 主題與圖庫都在時才凍結世界 | 演出途中才打開 F2，該段（捲動、首段或尾段）剩下的步驟畫原生幀，下一次凍結（首段開始）起是 HD |
| `death-no-restage` | （已解除：R6 開關前）死亡演出建立之後換了主題，該次演出畫原生幀 | Go 換主題時重做 26 幀 |
| `player9-no-restage` | （已解除：R6 開關前）指令 9 建立之後換了主題，該次演出畫原生幀 | 同上 |
| `steady-input-frozen-copy` | 穩定合成的輸入存成擁有資料的凍結輸入（A 片的 `FrozenCompoundMapInput`），素材庫的 bank 在使用時借用（取代 B 片原本的 `steady-recipe-rebuild`，輸入食譜已刪除） | 天空之鑰的簽章與指令 9 的 VGA 比對照 Go；建立後換了地圖素材會被 `validate` 拒收（見 A 片的 `compound-frozen-input-owned`） |

#332 第二片的 KNOWN_DIFFERENCES `heal-lmi-bank-not-loaded` 在這一片解除：載入器載入 `map_effects` 與 `map_overlays` 之後，治療的圖層走宣告了 HD 圖格組的分支。

#### 成本（正式 HD 圖包，偵錯建置，`tools/rust_r6_facility.sh`）

| 項目 | 時間 | 記憶體 |
|---|---|---|
| 載入十組覆蓋層（204 張 PNG：載入時逐張核對雜湊、標頭、透明度並解碼） | 優化建置 0.094 秒（偵錯建置約 70 毫秒） | RSS 268 到 283 MiB（+15 MiB，像素共 16449 KiB，其餘是解碼暫存與配置器保留） |
| 死亡演出 26 幀（第一章 map0，一個倒下的單位） | 建立時同步 55 到 58 毫秒（兩輪） | 不重複的 HD 地形圖格與前景圖 39 張共 3 MB |
| 玩家指令 9 整組 HD 幀 | 建立時同步 25 到 31 毫秒（兩輪，命中與不中相同） | 每幀一個覆蓋層 |
| 天空之鑰預檢（逐格核對 101 加 96 格原版畫格與 196 個 HD 檔的雜湊）加第一步 | 239 到 284 毫秒（兩輪） | 圖庫快取最近 3 格 |
| 天空之鑰整段序列每步準備（約 200 步） | 合計 3.6 到 4.5 秒（兩輪），平均約 18 到 22 毫秒，最慢一步 47 到 61 毫秒 | 每步一個世界加一個 FDOTHER 畫格 |

載入量測（`tools/rust_hd_load_measure.sh`，優化建置，`FD2_RUST_TARGET=target-scenes`，機器上另有他人的建置在跑，同一階段的時間每次差可達 1.5 倍）：`measure_theme_load_phases` 的新階段 `map_overlay_art` 是 0.094 秒、RSS 268 到 283 MiB；六個階段加開場合計 5.899 秒、峰值 289 MiB（#333 第一片量到 4.758 秒、272 MiB，差異主要是其餘階段的負載波動，本階段只佔 0.09 秒與 15 MiB）。`measure_theme_load_whole` 的 `load_theme_art` 是 5.961 秒、載入後 RSS 288 MiB，丟棄後 205 MiB。

每幀繪製：死亡演出每幀約 6 毫秒（第一幀與最後一幀約 55 毫秒，重合成 1920×1200 的世界圖）。

#### 仍停在 `todo!` 的分支

整合後 `fd2-game` 沒有 R6 的 `todo!`（見「A、B 整合」）。第 23 章（map 23）的 HD 死亡與 HD 指令 9 已接上 A 片的舞台底圖。

#### 測試

新增 25 項一般測試與 4 項 `#[ignore]` 的 `real_art_*`（`PORTING.json` 的 `r6_334_b`）：

- 載入器（`modern_hd_map_overlay_assets_test.rs`，4 項加 1 項 `real_art_*`）：Go `TestModernHDDeathAssetLoader`（合法的死亡組載入十二格，八種壞項目加重複圖格與沒有墨跡都不收）、缺原生圖格、十組圖格編號、群組檢查；`real_art_map_overlays_load_from_the_private_pack`（正式圖包 35 加 169 格，逐格核對原生來源與尺寸，量測載入）。
- 死亡（`modern_hd_death_test.rs`，10 項加 1 項 `real_art_*`）：Go `ScheduleAndAtomicPreflight`（26 幀、圖層累積、A 組保留最後姿勢、B 組不留倒下的單位、前 25 幀不畫介面）、壞來源整個演出不啟動、繪製與換主題退路、原版畫格不變；第 23 章（原版模式）凍結來源封存與重組、沒有暫存底層就不啟動、九種被改動的來源（Go `SourceAndReject`）都不通過、B 組以暫存底層播種、前 25 幀的輸入沒有輔助寫入；真實第 24 章戰場的預檢；`real_art_death_draws_every_frame_with_the_registered_art`。
- 天空之鑰（`native_ch20_sky_key_hd_test.rs`，5 項加 1 項 `real_art_*`）：整段序列每一步都有 HD 幀、各階段的幀長、原生製作與沒有主題的對照逐步相同、演出各返回一次；沒有主題或沒有圖庫保持原版；圖庫不成對與缺完整人物失敗且不改地圖；凍結的世界被改該步失敗並整個還原；換主題的退路與下一步重新準備；`real_art_sky_key_draws_every_phase_with_the_registered_art`（第 21 戰第 20 張地圖，正式圖包）。
- 指令 9（`modern_hd_player9_map_test.rs`，6 項加 1 項 `real_art_*`）：整組幀（宣告與沒宣告 HD 圖格組、命中與不中）、原生製作不變、每階段畫對的幀、舊主題保持原版與缺完整人物失敗、六種壞來源整個演出不啟動、凍結輸入必須合成出目前的原生畫格（含沒有穩定世界輸入時重算 HUD 的退路）、換主題退路；`real_art_player9_draws_every_phase_with_the_registered_art`。

#### 驗證

2026-11-30，工作樹 `work/wt-scenes`（`b31904e0` 的 detached worktree），建置目錄 `target-scenes`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1008 passed、0 failed、48 ignored（相對 #333 第二片後的 983／44 新增 25 項、4 個 `#[ignore]` 的 `real_art_*`；原有的 983 項全部照舊通過） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 26 passed（原有 22 項加 4 項 `real_art_*`；`real_theme_set` 補載覆蓋層圖格後，治療的 `real_art_*` 走宣告 HD 圖格組的分支，仍通過） |

第 2 到 30 章的受控重播與 `fd2-app` clippy 沒有在這一輪跑（`fd2-app` 未改；重播由主迴圈執行，請特別看第 24 章與所有死亡演出的章）。

### R6 HD 指令演出：A、B 整合（#334）

A 片（`wt-compound`）與 B 片（`wt-scenes`）各自從 `b31904e0` 分出，整合時合成同一棵樹。兩片各移植了一部分相同的 Go 函式與相同用途的輸入保存機制，這一節記錄去重與接線。

#### 去重

| 重複的項目 | 留下 | 刪除 | 理由 |
|---|---|---|---|
| 穩定合成輸入的保存：A 的 `FrozenCompoundMapInput`（`NativeMapHDSteady::input`、`Game::steady_compound_input`）與 B 的 `NativeMapSteadyRecipe`（`Game::native_map_steady_recipe`、`with_native_map_steady_input`、`check_selection_is_destination_independent`、`modern_hd_steady_input.rs`） | A 的凍結輸入 | B 的食譜與整個 `modern_hd_steady_input.rs` | Go 保存整份輸入的值（`freezeCompoundMapInput` 的結果）。食譜在用時以目前的戰場狀態重組，A 片的「交易前」場景用不了：場景建立時戰場狀態已經被交易改寫。凍結輸入擁有資料，兩邊的呼叫端都能用，選取覆蓋層的「不依目的緩衝」檢查已在凍結時做（食譜版本的 `check_selection_is_destination_independent` 與它是同一個檢查） |
| `shadeModernHDImage`、`shadeModernHDMapFigure`、`colourModernHDStageFigures`：A 的 `modern_hd_map_stage.rs` 與 B 的 `modern_hd_sky_key_shade.rs` | 都放在 `modern_hd_map_stage.rs`（Go 的來源檔）。`shade_modern_hd_map_figure` 與 `colour_modern_hd_stage_figures` 取 B 的版本（`raw` 為 `Option`，對應 Go 的 `raw == nil` 檢查），`shade_modern_hd_image` 取 A 的（內部走 `shade_modern_hd_image_to`，目標調色盤可指定，舞台底圖的 LUT 重映射要用） | `modern_hd_sky_key_shade.rs` | 兩份實作逐行對過，預乘與還原預乘（`go_nrgba_from_rgba`、`premultiply_channel`）算法相同；只有簽名不同 |
| 單位的重新著色圖：A 的 `ModernHDMapFrame::unit_colours`（加 `ModernHDMapHUDUnit::colour_image`）與 B 的 `ModernHDMapUnitDraw::colour_image` | B 的欄位 | A 的兩個欄位與 `draw_hud_unit_picture` 的額外參數 | Go 是 `unit.ColourImage` 欄位，HUD 單位的 `Unit` 也是同一個結構 |
| `modernMapOverlayHDIndices`：A 的（五種組合）與 B 的（十種組合） | B 的（`modern_hd_map_overlay_assets.rs`，Go 的來源檔） | A 的 | B 的涵蓋全部已證實的組合 |

#### 接線（原本各以 `todo!` 等對方）

- 玩家指令 9（B 的 `prepare_modern_hd_player9_frames`）：凍結輸入改取 A 的凍結輸入（沒有穩定世界的輸入時照 Go 退回 `nativeCh28PostFrameInput`：重算 HUD 輸入，凍結後合成並比對原生畫格）；場景用 A 的 `new_modern_hd_compound_map_scene`（封存、驗證、第 23 章暫存底層），八段調色盤幀與保持段用 `prepare_modern_hd_command_steady_stage`（第 23 章帶整張舞台底圖與重新著色的單位圖）。`todo!` 移除。
- 第 28 章與一般死亡（B 的 `prepare_modern_hd_death_frames`）：26 幀的版面改走新抽出的 `prepare_modern_hd_map_frame_stage_layout`（Go `prepareModernHDMapFrameStageLayout` 的事件版：舞台底圖、地形、單位、HUD、第 23 章單位著色），第 23 章每幀的種子先播凍結的暫存底層。`todo!` 移除。`prepare_modern_hd_command_steady_stage` 也改用同一個版面函式。
- 天空之鑰（B 的 `ModernSkyKeyWorld`）：凍結取 A 的 `Game::steady_input`（不核對原生畫格，同 Go 直接取 `*g.nativeMapFrameSource`），帶選取覆蓋層就失敗（`freezeModernHDCommandGeometry`）；簽章用凍結輸入的摘要；準備幀以目前素材庫借出輸入。預覽路徑與天空之鑰的回復快照不再保存食譜。
- 指令 10 到 12（A）：結果層取 B 的載入器載入的登錄圖格（`map_overlays` 的 94 到 103、116 到 118）；`real_art_command1012_samples_the_registered_terrain` 不再自備合成的結果層，指令 10、11、12 各建立一次、整場畫完。

整合後 `fd2-game` 沒有 R6 的 `todo!`；`src` 裡剩下的 `todo!` 都是 R8（`FD2_SHOT_*` 截圖模式、章重播的未涵蓋動作）與註解。

#### 新增的測試（2 項）

| 測試 | 內容 |
|---|---|
| `modern_hd_death_runtime::tests::chapter_23_draws_the_stage_art_under_every_frame` | 第 23 章死亡 26 幀都帶整張舞台底圖與重新著色的單位圖，前 25 幀的視窗上移 24 個 HD 像素；主題沒有舞台底圖時照 Go 不畫（單位圖仍著色）；舞台底圖與暫存面的列旋轉對不上時整個演出不啟動，原生狀態不變 |
| `modern_hd_player9_map::tests::chapter_23_draws_the_stage_art_under_every_frame` | 第 23 章玩家指令 9：八段調色盤幀、保持段、效果與結果幀都帶整張舞台底圖與重新著色的單位圖，整場畫完；列旋轉對不上時演出不啟動（子行程，要原版分離素材包） |

既有測試沒有刪除，也沒有改斷言。改動的測試只有兩處：B 的 `the_frozen_input_must_compose_the_current_native_frame`（食譜相等改成「凍結的是穩定合成記下的那一份」，沒有穩定世界輸入改成清掉 `native_map_hd_steady`）、A 的 `modern_hd_map_stage_test.rs`（單位圖著色改看 `unit.colour_image`）。

#### 整合後的建立成本（正式 HD 圖包，facility 測試建置，同機有別人的負載）

| 演出 | 建立 | 備註 |
|---|---|---|
| 指令 10（登錄的結果層） | 63 ms | 57 張不重複的圖共 30 MB |
| 指令 11、12（含 0x2189A 前奏 11 幀） | 912 ms、922 ms | 同上；前奏每幀要重新著色地形取樣面 |
| 指令 33 地圖尾段（含戰鬥段） | 121 ms | 81 格，68 張共 6 MB |
| type21、type24 道具 | 37 ms、53 ms | 38、40 格，各 5 MB；整場畫完 0.5 秒 |
| 玩家修飾八相位 | 6.7 ms | |
| 死亡演出 26 幀 | 41.5 ms | 39 張共 3 MB |
| 玩家指令 9 | 29 ms、32 ms | 命中、不中 |
| 天空之鑰預檢與第一步 | 238 ms | 整段每步準備合計 3.7 秒，最慢一步 49 ms |

處理程序的常駐記憶體沒有量（映像沒有 `/usr/bin/time`）；覆蓋層圖格載入 59 ms。

#### 驗證

2026-11-30，工作樹 `work/wt-merge334`（`b31904e0` 之上，A 片暫存提交加 B 片），建置目錄 `target-merge334`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1039 passed、0 failed、53 ignored（983 加 A 片 29 加 B 片 25 加整合 2 項；ignored 44 加 5 加 4） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 31 passed（A 片 5 項加 B 片 4 項 `real_art_*` 加基線 22 項；指令 10、11、12 在正式圖包下建立並整場畫完） |

第 2 到 30 章的受控重播沒有在這一輪跑（由主迴圈執行；原版模式在 A、B 兩片各自的驗證下沒有變動，整合新增的程式都在 HD 守門之後）。

### R6 開關前：單位登場、切換重新準備與 restage

開關仍固定原版：`main.rs` 的 `interface_mode` 與工具列「介面」鈕沒有動。F2（`modern_story_portraits`）與 F11（`interface_mode`）的切換邏輯由測試直接呼叫 `apply_theme` 測具與 `set_interface_mode`、`cycle_interface_mode` 驗證。原版（F2、F11 都關）的畫格、狀態、延遲與 ACK 不變：新的 HD 準備都在主題或 HD 介面之後，唯一在原版模式也執行的是演出建立時的來源快照（見「原版模式的影響」，Go 同樣無條件保留）。

移植的 Go（`PORTING.json` 的 `r6_switch`，37 個函式，其中 29 個由 `r8` 改 `ported`）：

- `modern_hd_unit_present.go` 其餘全部：`freezeModernHDUnitPresentSource`、`modernHDUnitPresentSource.signature`、`validateModernHDUnitPresentSource`、`unitPresentHDBank`、`unitPresentHDGround`、`prepareModernHDUnitPresent`、`rasterUnitPresentHDRegion`、`unitPresentHDStripRows`、`stageModernHDUnitPresent`。F2 下單位登場（0x22253）畫 HD 幀，`NativeUnitPresentJob::hd_frames` 不再是空的。
- `player_shortcuts.go:45` `applyTheme` 的階段式準備：`Game::stage_modern_hd_jobs`（`modern_hd_restage.rs`），逐一呼叫下表各 `stage*`。`player_interface.go:69` `setInterfaceMode`、`:145` `cycleInterfaceMode`、`saveDisplaySettings`，`player_shortcuts.go:13` `cycleTheme`，`player_theme_loader.go` 的 `requestModernThemeLoad`（待補做的美術與介面切換旗標）。
- `resources()` 家族：`modernHDCommand0Frames`、`modernHDCommand1Frames`、`modernHDCommand5Frames`、`modernHDOrdinaryFrames` 的 `resources`（共用 `ModernHDCommandBank::resources` 預設方法），`modernHDSplitStrike.sourceFrames`、`modernCompoundEffectResource`、`modernCompoundFigureResources`，用於 `validate_modern_hd_command_banks`。

#### 切換流程

Go 的 `applyTheme(set)` 先對每一種進行中的工作做階段式準備，全部成功才安裝新主題並依序發布，任何一個失敗什麼都不發布。F11 的 `setInterfaceMode` 以 `candidate := *g` 複本套用，成功才 `*g = candidate`。Rust 的 `Game` 不能複製，改成：

1. 呼叫端暫時裝上目標狀態：`modern_story_portraits`、`modern_opening`、`modern_theme_epoch + 1`（F2），或 `interface_mode`（F11）。
2. `stage_modern_hd_jobs()` 以這個狀態替每一種進行中的工作重新準備，回傳 `StagedAction`（Go 的 `func()`）。
3. 全部成功就呼叫發布函式；任何一個失敗就還原步驟 1 暫時裝上的狀態，沒有任何工作被改過。

`install_modern_theme_art`、`cycle_theme_art_inner`（F2）與 `set_interface_mode`（F11）都走這個流程。第一次切到 HD 介面而主題包還在背景載入時，回 `THEME_LOADING_ERROR` 並登記待補做的介面切換（Go `errModernThemeLoading`），載入完成後補做。

`stage_modern_hd_jobs` 的順序與 Go `applyTheme` 相同：系統確認框、狀態到期框、天空之鑰、第 23 章迴圈、列震動、索引轉場、事件 61、單位登場、完整獎勵、獎勵訊息、複合地圖尾段、治療、指令 10 到 12 與前奏、玩家指令 9、各指令演出庫的預備檢查、死亡演出。戰場資訊、單位狀態與道具面板、故事對白與故事地圖世界不在這裡，由安裝路徑自己準備（先前各片已移植）。

#### 原版模式的影響

演出建立之後才開 F2 時，重新準備需要的來源在建立當下就要存在。Go 在原版模式也無條件保留它們，Rust 照做，錯誤是潛伏的：原版模式不因它們失敗而不建立演出，也不輸出，錯誤留到有主題要準備或切換重新準備時才回報。

| 演出 | 無條件保留的來源 | 欄位 |
|---|---|---|
| 所有借用穩定合成輸入的演出 | 每次穩定合成記下輸入、暫存緩衝、VGA、DAC、第 23 章暫存底層 | `NativeMapHDSteady`（取代原本只在 HD 美術開著時才記的世界） |
| 單位登場 | 前後兩份凍結輸入、地形、穩定來源快照、簽章 | `hd_source`、`hd_source_err`、`hd_signature` |
| 列震動 | 凍結輸入、種子、起始 VGA、簽章 | `ModernHDRowShakeSource` |
| 事件 61、獎勵訊息、完整獎勵、狀態到期、系統確認框 | 穩定來源快照 | `scene`、`hd_scene`、`steady`、`hd` 恆建立 |
| 治療、指令 10 到 12 與前奏、指令 9、複合地圖尾段、天空之鑰 | 凍結場景或輸入 | `ModernHDHealOwned`、`hd_input`、`hd_scene`、`hd_input_err` |
| 第 28 章與一般死亡 | 15 個 HUD 輸入 | `hd_huds`（演出途中才開 F2 時重組 26 幀） |

實測成本在「成本」一節。為了守住「原版模式不變」，原有的原版模式測試中有九處斷言從「原版不建立 X」改成「原版建立 X 但沒有準備好的世界」，列在「既有測試的改動」。

#### 單位登場

- 登場工作建立時（`build_native_unit_present_job`）凍結來源並簽章；有主題時準備 HD 幀（原生畫格數的 HD 幀加橋接放射幀）。繪製時取主題序號相符的 HD 幀，序號不符畫原生幀。
- 單位登場工作會排隊（Go 以指標串接下一段）。Rust 以 `hd_next` 串接，完成時把 `hd_next` 交給 `native_unit_present_follow` 槽位。`stage_modern_hd_unit_present` 的根是三處：目前的工作、修飾演出的 `unit_present`、對焦工作的 `unit_present`；從每個根沿 `hd_next` 走到底，全部預檢成功才發布。
- 簽章驗證：重組前後兩份輸入與入口幀、收縮段、帶狀列，逐位元比對；與 Go 不同處見下表 `unit-present-signature-sha256`。
- 道具面板的搬移演出（`native_item_panel_ui.rs`）也以 `modifier_presentation.unit_present` 為根。

#### 解除的 KNOWN_DIFFERENCES

| 名稱 | 處理 | Go 證據 |
|---|---|---|
| `indexed-transition-no-restage` | 解除：`stage_modern_hd_indexed_transition` | `modern_hd_indexed_transition.go:183` `stageModernHDIndexedTransition`，`applyTheme` 內 `publishIndexedTransition` |
| `event61-no-restage` | 解除：`stage_modern_hd_field_event61`，原版美術加 HD 介面時 HUD 面板由來源快照重新準備 | `modern_hd_field_event61.go:113` |
| `heal-no-restage` | 解除：`stage_modern_hd_heal`（`ModernHDHealOwned`） | `applyTheme` 對 `g.nativeHealPresentation` 的 `prepareModernHDHeal` 與發布 |
| `compound-no-restage` | 解除：`stage_modern_hd_compound_map_jobs` | `modern_hd_compound_map.go:119` `stageModernHDCompoundMap(g.modernCompoundMapFrames(), set)` |
| `ch23-no-restage` | 解除：`stage_modern_hd_ch23`。同列的 `ch23-no-source-freeze` 保留 | `modern_hd_ch23.go:104` |
| `death-no-restage` | 解除：`stage_modern_hd_death` | `applyTheme` 內 `hasModernHDDeathBank(set)` 時的 `prepareModernHDDeathFrames` |
| `player9-no-restage` | 解除：`stage_modern_hd_player9` | `applyTheme` 內 `prepareModernHDPlayer9Frames(g.nativeCmd9Player, set)` |
| `sky-key-no-restage`、`sky-key-world-frozen-with-theme` | 解除：`stage_modern_hd_sky_key`（`recheck` 重新核對圖庫檔案），世界無條件凍結 | `modern_hd_sky_key.go:214` |
| `row-shake-no-frozen-source` | 解除：`ModernHDRowShakeSource`、`validate_modern_hd_row_shake`、`stage_modern_hd_row_shake` | `modern_hd_row_shake.go:40`、`:112` |
| `hd-world-theme-switch-invalidates`（獎勵訊息、完整獎勵、狀態到期、系統確認框） | 解除：`stage_modern_hd_reward_message`、`stage_modern_hd_full_reward`、`stage_modern_hd_transient_expiry`、`stage_modern_hd_system_confirmation` | `modern_hd_system_confirmation.go:317`、`modern_hd_transient_expiry.go:144`，`applyTheme` 對 `fullRewardWorld`、`rewardWorld` 的重新準備 |

#### 保留與新增的 KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `restage-terrain-seed` | 重新準備的世界以快照的（合成之後的）暫存緩衝為種子，與 Go `prepareModernHDCommandSteadyStage` 相同；演出建立時直接沿用的合成當下世界以合成前的暫存緩衝為種子。兩者只有 `ModernHDMapFrame::terrain_seed` 不同 | `terrain_seed` 只給海報底圖讀，其餘欄位逐位元相同（`assert_same_frame` 在治療與第 23 章測試比對） |
| `unit-present-signature-sha256` | 單位登場簽章以 SHA-256 餵入 `Debug` 文字與位元組，不用 `json.Marshal` | 只偵測封印後的改動，沒有可觀察的差異 |
| `restage-tentative-install` | 以暫時裝上目標狀態加失敗還原取代 Go 的 `candidate := *g` 複本 | 準備期間 `Game` 的主題與介面模式暫時是目標值；單執行緒，準備完成前沒有繪製 |
| `ch23-no-source-freeze` | 保留：第 23 章迴圈不凍結候選畫面的輸入（`freezeModernHDCh23Source`），重新準備取最近一次穩定合成的來源快照 | 失敗即關閉與原生退路與 Go 相同 |
| `indexed-transition-no-signature` | 索引轉場沒有 `modernHDSignature` 封印，重新準備以工作持有的凍結原生幀重新推導 | 工作持有的幀被改時，重新推導的 HD 幀與原生幀對不上而失敗，與 Go 的簽章失敗等效 |
| `settings-no-startup-defer` | （已解除：「R6 開關前：打開開關」）`save_display_settings` 沒有 `startupThemeSettings` | 見該節 |

沒有移植（維持 `r8`）：`refreshThemeVisuals` 的其餘部分（指令環以外的視覺重整，由 `finish_modern_theme_art_switch` 負責已接部分）、`loadPlayerModernTheme`、`stageModernHDSystemInfo`、`stageModernHDItemPanels`、`stageModernBattlePanelText`（先前各片的安裝路徑自己準備）、`freezeModernHDCh23Source`、`modernHDSignature`（索引轉場）、`freezeHealHDInput`、`freezeModernHDHealScene`、`validateModernHDHealSource`（治療以 `ModernHDHealOwned` 取代，見上）。

#### 新增的測試（34 項，另 7 項 `real_art_*`）

每個演出的切換測試涵蓋：演出進行中開 F2、換主題、關 F2、（有介面差異者）開與關 F11，下一次繪製畫新主題的 HD 幀（或關 F2 後畫原生畫格）；重新準備的幀與一開始就帶主題準備的逐位元相同；新主題不完整時整個切換失敗，主題與演出都不變。

| 檔 | 項數 | 內容 |
|---|---|---|
| `modern_hd_unit_present_test.rs` | 9 | 工作偏移、凍結幀與原生製作不變、未宣告的效果用原生圖格放大 6 倍、發布前拒收、排隊的後續段原子預檢、切換跟隨主題與介面、序號不符畫原生幀、線性列環繞、`raster_unit_present_hd_region` 拒收 UI 平面與預乘合成 |
| `modern_hd_restage_test.rs` | 1 | 沒有進行中的工作時切換不改任何東西；`apply_theme`、`apply_interface`、`assert_same_frame` 測具 |
| `modern_hd_indexed_transition_test.rs` | 2 | 41 張幀、換主題、F11、關 F2；部分人物的主題整個失敗 |
| `modern_hd_heal_map_test.rs` | 2 | 前段、效果、遮罩、數字與兩張靜止世界逐組比對；部分人物失敗 |
| `modern_hd_field_event61_test.rs` | 2 | 48×12 補丁與世界；原版美術加 HD 介面的 HUD 面板 |
| `modern_hd_death_test.rs` | 2 | 26 幀；沒有死亡圖格組時清空、圖格組壞掉時失敗 |
| `modern_hd_row_shake_test.rs` | 2 | 兩列 HD 幀；部分人物與凍結來源被改時失敗 |
| `modern_hd_commands10_12_map_test.rs` | 2 | 指令 10、11、12 與前奏 11 幀；缺結果圖格組時失敗 |
| `modern_hd_player9_map_test.rs` | 2 | 整組幀與每階段繪製；壞主題失敗 |
| `modern_hd_compound_map_test.rs` | 3 | 道具演出每格的世界（整場畫完）；部分人物失敗；第 23 章迴圈 |
| `modern_hd_system_confirmation_test.rs` | 1 | 確認框世界的重新準備與關 F2 後的原生全畫面 |
| `native_ch20_sky_key_hd_test.rs` | 1 | 原版建立的天空之鑰在途中開 F2、換主題、開關 F11、關 F2 |
| `player_interface_test.rs` | 5 | 不支援的模式、缺字型、第一次切 HD 延後、切到 HD 與切回原版時轉場一起換、轉場壞掉時整個切換失敗且模式不變 |

`real_art_*`（`tools/rust_r6_facility.sh`，7 項）：`real_art_unit_present_draws_every_frame_and_restages_in_hd`、`real_art_indexed_transition_restages_when_the_theme_switches`、`real_art_heal_restages_when_the_theme_switches`、`real_art_reward_message_restages_when_the_theme_switches`、`real_art_full_reward_prompt_restages_when_the_theme_switches`、`real_art_expiry_restages_when_the_theme_switches`、`real_art_steady_source_capture_cost`（量測用）。

未涵蓋：事件 61、列震動、指令 10 到 12、指令 9、死亡、天空之鑰、第 23 章迴圈沒有各自的正式圖包 `real_art_*` 切換測試，正式圖包只驗證單位登場、索引轉場、治療與三個獎勵類演出的切換；其餘用合成主題的單元測試。

#### 既有測試的改動

原版模式下「不建立」改成「建立但沒有準備好的世界」，共九處，都在 HD 守門之後的斷言：`modern_hd_compound_map_test.rs` 的原版綁定（`check_compound_tail`、`native_item_presentation_is_unchanged_by_the_theme`、`player_modifier_prepares_one_world_per_palette_zero`，改看綁定畫格數與 HD 相同、`prepared` 為空、`theme == 0`）；`modern_hd_death_test.rs` 兩項（原版建立時仍記 15 個 HUD 輸入）；`modern_hd_reward_test.rs` 一項（原版也凍結 `hd`）；`modern_hd_system_confirmation_test.rs` 兩項（原版凍結來源、綁定工作序號）；`native_ch20_sky_key_hd_test.rs` 一項（原版也凍結世界）。`modern_hd_system_confirmation_test.rs` 的 `NativeMapHDSteady` 夾具加上新欄位。沒有刪除測試。

#### 成本（正式 HD 圖包，facility 測試建置，同機有別人的負載）

| 項目 | 時間 | 備註 |
|---|---|---|
| 每次穩定合成多做的來源快照 | 約 7 µs | 穩定合成一次 293 µs；凍結輸入 0.45 µs，暫存緩衝加 VGA 加 DAC 複本 6.9 µs |
| 單位登場演出途中開 F2 | 7.38 s | 45 張 HD 幀，801 張不重複的圖共 63 MB；繪製單幀 11 到 64 ms |
| 治療演出途中開 F2、換主題 | 4.23 s、4.50 s | 原版建立治療演出 2.5 ms；從頭帶主題建立 7.10 s |
| 索引轉場演出途中開 F2、換主題 | 3.09 s、3.04 s | 41 張 HD 幀；從頭帶主題建立 3.17 s |
| 獎勵訊息演出途中開 F2 | 1.36 s | 重新準備一張世界 |

切換時間與 Go 從頭準備的量級相同（Go 的 `applyTheme` 也在主執行緒同步準備，沒有做背景載入）。單位登場與治療在 F2 當下卡 4 到 7 秒，是這一片留下的使用者可感知的成本，Go 同。切換發生在演出進行中的機率低（要剛好在這幾種演出的幾秒內按 F2 或 F11）。處理程序常駐記憶體沒有量。

#### 原版模式有沒有改變

沒有。依據：整套 `fd2-game` 測試的原版模式用例全過（只有上節九處斷言因為「建立來源快照」改寫，畫格、狀態、延遲、ACK 的斷言都沒動）；第 2 到 30 章的受控重播由主迴圈執行，這一輪沒有跑。

#### 驗證

2026-11-30，工作樹 `work/wt-switch`（`3e857262` 之上，未提交），建置目錄 `target-switch`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh` | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1073 passed、0 failed、60 ignored（基線 1039 加 34 項，ignored 53 加 7 項） |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 38 passed（基線 31 加 7 項 `real_art_*`） |

#### 仍未完成

- （已解除：見「R6 開關前：打開開關」）開關仍固定原版：`main.rs` 的 `interface_mode` 與工具列介面鈕沒有接，切換邏輯只由單元測試驗證。
- 0x22253 單位登場在正式圖包下的演出途中切換重新準備 7.4 秒，沒有最佳化；Go 同。
- `src` 內 R6 的 `todo!` 在 #334 整合後為 0，這一片沒有新增；剩下的 `todo!` 都是 R8（`FD2_SHOT_*` 截圖模式與章重播未涵蓋的動作）。

### R6 開關前：打開開關

打開 F11（工具列「介面」鈕）的 HD 介面開關，拿掉 Rust 專用的 `hd_title_menu` 路徑。Go 版是行為規格（`remake/` 凍結）；Go 沒有的行為一律失敗即關閉。2026-11-30 的 `wt-open-unverified-20261130.patch`（`cf72996e` 之上，未驗證）逐項對 Go 審過再保留或修正。

#### 啟動、背景載入與設定

| Go | Rust | 內容 |
|---|---|---|
| `main.go:11683`～`11731` `loadGame` 的主題與介面決定 | `plan_startup_theme`（`main.rs`，純函式，表格式單元測試） | 介面模式取 `FD2_INTERFACE_MODE`，沒有就取設定；兩者皆空：美術同步載入且主題有 HD 素材才是 HD（沒有 HD 素材的主題包介面維持原版），美術延後則記 `InterfaceAuto`；一般啟動（延後載入）時 HD 介面先以原版進入、記下補做的 `Interface`；工具路徑且只要 HD 介面時同步把主題包載進快取 |
| `player_theme_loader.go:111` `deferStartupModernTheme`、`:201` `startupThemeSettings` | `Game::defer_startup_modern_theme`、`Game::startup_theme_settings`（`player_theme_loader.rs`） | 美術與介面兩個補做旗標登記在同一次背景載入，載入期間 `save_display_settings` 寫回啟動時的設定值（`player_interface.go:161`） |
| `player_theme_loader.go:138` `pollModernThemeLoad` | `Game::poll_modern_theme_load` | 載入完成先換美術，介面切換留到相鄰的下一次 Update（不在同一幀做兩次完整的主題準備）；兩次的訊息合併成「主題：…　介面：HD」；`InterfaceAuto` 只在主題包有 HD 素材時才切 |
| `settings.go:202` `cycleFontScale` | `Game::cycle_font_scale` | HD 介面開著時走 `set_interface_mode` 重新準備整個介面，失敗還原字級並顯示失敗訊息 |
| `player_toolbar.go:225`～`245` | `Game::toolbar_labels`、`draw_toolbar`、`toolbar_render_key` | 介面鈕的文字與選取狀態、繪製鍵都讀 `modern_hd_interface_enabled()`；點擊走 `cycle_interface_mode` |

鍵盤 F2、F11 維持退役：`b330e787`（使用者 2026-11-22 決定把設定移到工具列）把 `player_theme_requested`、`player_interface_requested` 的鍵盤來源拿掉，這一片不恢復，視窗測試 `title-shortcuts-retired` 的期望不變。

#### 拿掉的 Rust 專用路徑

`hd_title_menu`、`enable_hd_title_interface`、`cycle_hd_title_interface`、`prepare_hd_title_interface`、`hd_title_interface_picture`、`title_interface_rect`、`window_dialogue_border`、`publish_title_slot_border`，以及外殼的 `dialogue_border` 精靈。標題選單、讀檔槽外框與故事對白外框改走 Go 的正式路徑：`modern_hd_text` 的文字列與 `panels`（`modern_hd_title_interface.go`、`modern_hd_presentation.go`）。`prepare_native_dialogue_frames` 每一句都先把 `native_dialogue_chrome` 清成 `None`（Go `native_story_dialogue.go:107`），HD 介面才另外準備外框。

#### 圖層順序

Go `DrawFinalScreen`（`modern_hd_presentation.go:182`）的順序是：HUD 與面板群、對話頭像（`drawModernHDOverlay`）、面板頭像、金幣、HD 文字、服務圖示。`WindowLayerBand` 新增 `BelowPortrait`，`window_layer_depths` 依頻帶排深度（HD 世界 −1、`BelowGame`、原版畫格 0、`BelowPortrait`、頭像 0.5、`AboveGame`、設定面板 1），外殼（`fd2-app/src/shell.rs`）直接用它擺放。

| 頻帶 | 圖層 |
|---|---|
| `BelowPortrait` | 獨立 HUD、移動面板、整備名冊、設施名冊與清單名冊、對話框外框（薄框與金框）、確認框、系統資訊 |
| `AboveGame` | 面板頭像、金幣面板、HD 文字、服務圖示 |

故事對白有頭像時，外框在頭像之下，文字在頭像之上。

#### 移動面板的 `user_scale`

`prepare_modern_hd_movement_panel` 把現行字型的 `user_scale`（與 `hd_heavy` 的倍率）複製到配方的字型複本。Go 的配方字型與 `g.font`（或其 `hdFonts` 項）是同一個 `*Font`，`applyFontScale` 改倍率時面板自動跟著；Rust 的 `Font` 是值，配方在凍結當下複製一份，複製之後的倍率改變不會自動傳過去，所以取點陣前同步。兩者等效。新增端到端測試 `prepare_native_player_movement_builds_the_hd_panel_end_to_end` 走正式入口 `prepare_native_player_movement`：計畫與配方由原版單位記錄算出，字級改變後圖與快取鍵都變、換回後逐位元相同。

#### 兩項每幀成本

| 項目 | 原因 | 處理 | 前 | 後 |
|---|---|---|---|---|
| 非 HD 繪圖路徑的穩定合成多準備一張 HD 世界（例如第 20 章鏡頭平移每格的 `compose_native_map_frame`） | `compose_native_map_frame_buffers` 在 HD 美術開著、`modern_hd_map_composing` 為假時仍呼叫 `prepare_hd_map`；Go 只在 `modernHDMapComposing` 時準備（`main.go:12727`） | 快照只記來源（`theme` 為 0、`frame` 為錯誤），凍結時由 `steady_world_from` 重新準備 | 5.44 ms（原版 0.62 ms） | 1.04 ms、0.52 ms（原版 0.54、0.59 ms，兩次量測） |
| 整備名冊階段每幀複製 `NativeTownAssets` | `prep_town_source.clone()` 每幀兩處、`NativeTownFrameSource::compose` 每次複製整份場景（3 張 64000 位元組背景加標籤與動畫格），背景畫兩次填色各合成一次；Go 以指標共用 | `prep_town_source` 改 `Option<Arc<NativeTownFrameSource>>`；`compose` 無填色時借用整份場景，有填色時只建該城鎮的背景 | clone 0.127 ms、compose 0.443 ms，每幀約 1.1 ms | clone 0.000 ms、compose 0.036～0.044 ms，每幀約 0.1 ms |

量測在 facility 測試建置（優化加除錯資訊），同機有別人的負載，同一段不變的程式碼（HD 繪圖路徑 5.4、12.3、9.8 ms）在三次量測間差到 2 倍，所以只看數量級。凍結時重新準備一張世界 9 到 11 ms（沿用合成當下的世界只要 0.2 ms），只在建立演出的那一刻付一次。整備畫面每幀 20 到 26 ms 不是這兩項造成，沒有處理。

#### 新增與改動的測試

新增 9 項單元測試與 1 項 `real_art_*`，另一項既有的 `real_art_*` 加量測：

| 檔 | 項 | 內容 |
|---|---|---|
| `player_interface_test.rs` | 7 | 啟動決定表（延後與否、有無美術、環境變數與設定、空字串）、延後載入期間保留設定、美術與介面分在相鄰兩次更新並合併訊息、只要介面（快取、失敗）、`InterfaceAuto` 看 HD 素材、工具列介面鈕（標籤、選取、繪製鍵、存設定）、字級切換重新準備與失敗還原 |
| `modern_hd_story_text_test.rs` | 1 | `window_layer_depths` 的頻帶與疊放順序；另在既有的 `steady_page_draws_hd_text_over_the_restored_window` 加外框深度在頭像之下、文字在頭像之上的斷言 |
| `modern_hd_movement_panel_test.rs` | 1 | 移動面板端到端（見上） |
| `modern_hd_restage_test.rs` | `real_art_*` 1 | 非 HD 路徑合成不準備世界、凍結時才準備，量三種合成的時間 |
| `modern_hd_preparation_hd_test.rs` | 既有 `real_art_*` 加量測 | 城鎮來源複製與合成的每幀成本 |

既有測試的改動：10 項把面板群的頻帶從 `AboveGame` 改成 `BelowPortrait`（獨立 HUD、確認框、對話外框、設施名冊與清單、整備名冊）；`preparing_a_dialogue_freezes_the_story_chrome` 的原版介面分支改成每一句都清掉外框；`modern_hd_compound_map_test.rs` 與 `modern_hd_reward_test.rs` 各一處不再假設非 HD 路徑的合成備好世界。沒有刪除測試。

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `settings-no-startup-defer` | 解除 | 見上 |
| `startup-theme-after-campaign` | Rust 的主題與介面決定在 `load_game` 最後（進入起始節點之後）才套用；Go 在載入主題後立刻設 `interfaceMode`。原因：`install_modern_theme_art` 需要地圖與單位，這個順序在這一片之前就有 | 沒有實測有差；起始節點的對白在 `update` 之後才啟動，介面模式此時已設。工具路徑（非延後）設 HD 介面時，若 `enter_node` 內就準備了依介面模式決定的素材，會差一步 |
| `keyboard-f2-f11-retired` | Go 的 `keyJustPressed(KeyF2/F11)` 在 Rust 沒有對應（`b330e787`） | 只能由工具列切換 |

#### 驗證

2026-12-05，工作樹 `work/wt-open2`（`a805a4c9` 之上），建置目錄 `target-wt-open2`。併入主線後在主線重跑 fd2-game 全套（1082 項）、fd2-app Clippy、`rust_r6_facility.sh`（39 項）與視窗測試六段（收據 `work/r6-window-20261205-open`），全部通過。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（fd2-game） | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1082 passed、0 failed、61 ignored（相對上一節 1073 加 9 項，ignored 60 加 1 項） |
| `cargo clippy -p fd2-app --all-targets -- -D warnings`、`cargo fmt --all --check` | 通過 |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 39 passed（38 加 1 項 `real_art_*`） |
| `tools/rust_parity_all.sh`（30 章重播，收據 `work/rust-parity-all-wt-open2`） | 失敗 0 章；`summary.tsv` 取第 1、2、3、5 欄與基線 `rust-parity-all-0abad3d5` 比對，無差異 |
| `tools/rust_r6_theme_window.sh`（收據 `work/r6-window-wt-open2-r2`） | f2、cold、missing、toggle、interface-cold、no-font 六段 PASS |

- 30 章重播以預設設定（原版介面）跑，只證明原版模式沒有改變，沒有走到 HD 介面的程式。
- 視窗測試的 toggle 與 interface-cold 經工具列第 153 點的介面鈕切換 `interface_mode`，檢查設定檔寫入與標題畫面；地圖、戰鬥與對白在 HD 介面下的畫面由單元測試與 `real_art_*` 驗證，沒有經視窗逐章操作。
- 視窗腳本改動一處：`tools/rust_r6_theme_window.sh` 新增 `FD2_REMAKE_ASSETS`（預設仍是 `$root/remake/assets`），與 `rust_r6_facility.sh` 一致。工作樹副本沒有產生過的 `remake/assets/map.json`，第一次執行（收據 `work/r6-window-wt-open2-r1`）在 f2 段以 `loadGame：open /assets/map.json` 失敗；各段的期望與比對沒有改。

#### 仍未完成

- 鍵盤 F2、F11 仍退役（`b330e787`），Go 的 `keyJustPressed(F2/F11)`（`main.go:8445`～`8450`）沒有對應。
- 啟動決定的差異見上節 `startup-theme-after-campaign`。
- HD 介面下的地圖、戰鬥、對白、設施與整備畫面沒有經真實視窗逐章操作，只有單元測試與 `real_art_*`。
- 整備畫面每幀 20 到 26 ms（優化加除錯資訊建置）沒有處理；Go 的對應數字沒有量。

### R6 開關前：效能觀測、稽核欄位與啟動降級

2026-12-05，工作樹 `work/wt-perf`（`af384f85` 之上），建置目錄 `target-wt-perf`。補上 Go 已有而 Rust 缺的觀測與啟動行為。Go 版是行為規格（`remake/` 凍結）；Go 沒有的一律失敗即關閉，不新增行為。

#### 效能觀測

Go：`performance_trace.go`（164 行）與 `main.go:13529` 的 `FD2_PERFORMANCE_REPORT`。設了 `FD2_PERFORMANCE_REPORT=<路徑>` 時，每累積滿 1 秒（牆鐘）在報告檔追加一行 JSON，結束時補寫最後一段（`final: true`）。既有的 `FD2_FRAME_TIMING` 不變。

| Go | Rust |
|---|---|
| `performanceTrace`、`openPerformanceTrace`、`sample`、`Update`、`Draw`、`DrawFinalScreen`、`Close` | `fd2-game` 的 `performance_trace.rs`：`PerformanceTrace::{open, pre_update, after_update, record_draw, record_final_screen, sample, close}`，時間由呼叫端傳入，測試用固定時間點 |
| `main` 讀的環境變數 | `performance_report_path`：回報告路徑；報告路徑與 `FD2_PERFORMANCE_CPU_PROFILE` 都設了才回錯誤。外殼在 `PlayerRunner::load` 之後開檔，同 Go 在 `loadGame` 之後 |
| `Draw` 的場景分類 | `Game::performance_scene`：實體戰鬥、分割指令（24、29）、複合指令（32 到 35）、其餘 `world-or-ui` |
| `sample` 讀 `modernHDPresentation` 與 `Game` 的計數 | `Game::performance_probe` 回 `PerformanceProbe`（`ModernHDMapGPU`、`ModernHDBattleGPU`、`player_poster_controls` 補上沿用與重畫計數） |
| `ebiten.ActualFPS`、`ActualTPS` | `fd2-app` 的 `clock.rs`：照 Ebiten v2.6.6 每秒以 `UpdateFrame` 次數（不含第一幀補償）重算 |
| 接線 | `fd2-app/src/shell.rs`：每幀 `pre_update`、`after_update`、`record_draw`，`Last` 排程的 `close_performance_trace` 在 `AppExit::Success` 時關閉 |

JSON 的欄位順序、型別與 Go `encoding/json` 的結構輸出相同（整數值的浮點數寫 `2`、省略值為假的 `cpu_profile_finished`、HTML 跳脫、非有限浮點數是編碼錯誤）。報告檔以 `O_WRONLY|O_CREATE|O_EXCL`、權限 `0600` 開啟，已存在就失敗。寫入失敗記下並停止觀測，下一次 `Update` 把錯誤交給外殼（Go 的 `p.err` 檢查）。

#### 稽核欄位

Go：`input_audit_trace.go`（`recordInputAuditState`、`physicalBattleAuditSources`、`modernBattleAuditLayers`）、`native_death_audit.go`。逐欄位對過，Rust 補上的 HD 欄位如下，鍵名、型別與順序照 Go 的 `encoding/json`（map 鍵依位元組排序，結構依宣告順序，nil 切片 `null`、空切片 `[]`）。

| 類別 | 欄位 |
|---|---|
| 主題與品質 | `hd_theme`、`hd_texture_quality`（零值是 `full`）、`hd_map_texture_quality`、`hd_opening` |
| 對白與開場 | `hd_timed_dialogue`、`hd_timed_phase`、`hd_timed_index`（`modernOpeningEnabled` 的六個條件逐一對過） |
| 指令演出 | `command_phase`、`command_source_layers`（指令 0、1、5、24、29 與一般、複合指令的 `modernFrame()`） |
| 戰鬥 | `hd_battle`、`battle_hd_camera_active`、`battle_hd_impact_extra_ms`、`battle_body_job`、`battle_phase`、`battle_source_layers` |
| HD 世界 | `hd_world`、`hd_world_frame`、`hd_world_units`、`hd_world_terrain`、`hd_world_terrain_foreground`、`hd_world_terrain_foreground_draws`、`hd_heal_overlays`（畫面雜湊用 SHA-256） |
| 面板與文字 | `facility_money_presented`、`gold_roll_job`、`gold_roll_index`、`gold_roll_rows`、`gold_roll_credit`、`panel_transition`（物品、教會狀態、戰場狀態三個來源依序覆蓋）、`hd_text_runs`、`hd_gold_dialogue_rects`（用 `physical_rect`，沒有就取 `rect×6`）、`hd_overlay_rect`、`hd_overlay_mirrored`、`movement_panel_presented` |
| 系統資訊 | `system_info_hd`、`system_info_picture_sha256`、`system_info_captions`、`system_info_lines` |
| 死亡 | `unit_death_presented_hd`、`unit_death_targets`（Go 在原版模式也寫，Rust 同；KNOWN_DIFFERENCES `death-audit-no-targets` 解除） |

Rust 仍缺或不同的地方列在下面的 KNOWN_DIFFERENCES。平衡編輯器的稽核 `balance_editor`（`balanceAuditState` 的 `open`、`ack`、`tab`、`person_index`、`ids`、`identity`、`command_id`、`field`、`values`、`message`）Go 與 Rust 逐欄位相同，沒有缺項。

#### 沒有 HD 素材的主題包

Go `loadGame`（`main.go:11683`～`11731`）與 `loadModernStoryPortraitSetWithProgress`：每一種 HD 素材都是選配，只有某個群組只有一部分才失敗，故事頭像至少要有一張；`hasHD` 看有沒有任何 HD 素材（HD 頭像、圖示、地圖覆蓋層、戰鬥場景、舞台、設施、開場）。沒有 HD 素材的主題包照樣載入，介面預設原版。Rust 之前整個失敗（`load_theme_art` 回 "HD story portraits unavailable"，也要求開場）。

| 項目 | 作法 |
|---|---|
| 載入 | `load_theme_art` 拆出 `load_theme_art_from(catalog, root, original)`（可測）；拿掉 `has_hd` 檢查；`ModernThemeArt::opening` 改 `Option<ModernOpening>`，`has_hd` 併入「有 HD 開場」（Go `loadModernOpeningHD` 設 `hasHD`） |
| 地圖人物 | `load_map_art` 只在有 HD 小人物時檢查父層與 HD 層涵蓋每一個有像素的來源組（Go `validateModernHDMapSpriteParents` 的 `len(mapSpritesHD) == 0` 提前返回）；24 像素父層可以是任何子集 |
| 啟動決定 | `plan_startup_theme` 多一個參數 `sync_has_hd`：沒有指定介面、美術同步載入時，有 HD 素材才是 HD。`load_game` 改成先載入、決定介面模式、最後才安裝（`install_startup_modern_theme`；安裝要用地圖與單位，見 `startup-theme-after-campaign`） |
| 換回忠實美術 | `cycle_theme_art_inner` 一律把舊主題連同它的開場（可能沒有）放進快取並重新準備進行中的演出；之前只在有 HD 開場時才做，沒有開場的主題包會把整個主題丟掉 |
| 開場相關 | `modern_opening` 是 `None` 時 `modern_opening_enabled` 為假，天空之鑰圖庫也要開場才存在（見 `skykey-requires-opening`） |

#### 整備提示底圖的共用

`Game::prep_prompt_source` 由 `Vec<u8>` 改 `Arc<Vec<u8>>`（64000 位元組）。每幀整備名冊與背景繪製各取一份參照傳給合成函式；`compose_native_preparation_on_parts` 暫時換底圖，結束後放回的是同一份（`Arc::ptr_eq`）。行為不變。轉場工作的 `restore` 仍是複製（每個工作一次）。KNOWN_DIFFERENCES `town-source-prompt-copy` 解除。

#### 地形暖機

Go `warmModernThemeTerrain`（`player_theme_loader.go:180`）與 `terrainHDMapReady`（`modern_hd_terrain.go:107`）。

| 項目 | 作法 |
|---|---|
| 載入執行緒的預先解碼 | `prewarm_current_terrain`：解好要求載入當下那張地圖的地形，錯誤吞掉（Go `_, _ = terrainHDMap(currentMap)`）。之前 Rust 用 `?`，地形檔有問題會讓整個載入失敗 |
| 發布前暖機 | `warm_modern_theme_terrain`：背景載入完成、快取還沒有主題時，若目前這張地圖的地形還沒解碼，起背景執行緒解完才發布，期間每次更新只等待。`ModernThemeLoad` 增加 `arrived`（收回的結果，Rust 的通道取出就沒有了）與 `warming` |
| 就緒判斷 | `ModernTerrainArt::ready(id, bank)`：沒有登錄、已退回原版，或已解碼且遮罩核對過同一個原生圖庫。Go 沒有圖庫參數，Rust 的快取命中也要同一個圖庫。鎖被別的執行緒持有（正在解碼）時回「還沒好」而不等待（`terrain-ready-nonblocking`） |
| 不暖機的情形 | 目前地圖沒有 HD 地形、已經解碼、沒有原生地形圖庫（無從核對遮罩），或起不了執行緒 |

#### 故事對白外框的座標系

119 第六片的待核對點已經在 #331 第二片處理：Go 的 `drawModernHDDialogueChrome` 以 `physicalRect`（沒有就取 `rect×6`）決定範圍，貼法是 `Scale(1/3)` 加 `Translate(visible.Min/3)`，即實體 1920×1200 的座標。只有舊式對白框用 `physicalRect`，開收動畫的 `round(y×3)` 不是 3 的倍數。Rust 的 `append_modern_hd_dialogue_chrome_layers` 在任何一邊不是 3 的倍數時改畫進 1920×1200 的離屏面，整張當一個全畫面圖層（見「故事對白」一節）。測試 `legacy_box_chrome_uses_physical_pixels` 核對外框四個角落在實體像素上。這一輪逐行重讀 Go 與 Rust，兩邊一致，沒有改動；`input_audit_trace.rs` 的 `hd_gold_dialogue_rects` 也用同一個規則。

#### 新增的測試

| 檔 | 內容 |
|---|---|
| `performance_trace/performance_trace_test.rs` | 窗口與獨佔輸出、`0600` 與已存在失敗、一行 JSON 的位元組、沒有播放器的零值、戰鬥沿用計數、品質與海報與地圖尺寸、場景分類優先序、寫入失敗停止觀測、非有限數字、結束補寫最後一段、環境變數與 pprof 失敗 |
| `modern_hd_map_gpu_test.rs` | 新增計數：重建、沿用、地形上傳與保留 |
| `fd2-app` 的 `clock.rs`、`shell.rs` | 每秒重算 FPS 與 TPS、繪圖庫名稱取 wgpu 後端 |
| `input_audit_trace_test.rs` | 忠實模式的零值、主題與品質與限時對白與戰鬥條件、戰鬥圖層 JSON、指令畫格與階段、物理戰鬥來源條件、開場來源對照腳本、HD 世界列的雜湊、金框矩形與覆蓋層與移動面板與金幣面板、面板轉場的覆蓋順序、金幣滾動、`hd_opening` 六個條件、整列鍵序 |
| `native_death_audit_test.rs` | `unit_death_presented_hd`、`unit_death_targets` |
| `player_theme_loader_test.rs` | 沒有 HD 素材載入成功、沒有頭像仍失敗、HD 頭像無開場、父層子集、HD 集合不完整仍失敗、啟動決定 |
| `player_interface_test.rs` | 沒有 HD 素材的主題安裝與來回切換、暖機等待與就緒與不暖機、暖機錯誤留給正式路徑 |
| `modern_hd_preparation_test.rs` | 提示底圖以參照共用、暫時換底圖後放回同一份 |
| `modern_hd_map_sprite_assets_test.rs` | 空清冊現在載入成功（原本斷言失敗，改成斷言不完整的 HD 集合才失敗） |

#### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `perf-cpu-profile` | `FD2_PERFORMANCE_CPU_PROFILE` 是 Go `runtime/pprof`，Rust 沒有對應（`Cargo.lock` 不能新增套件）。Go 在設了報告路徑時，第一次進入剖析場景才開始剖析；Rust 在報告路徑與這個變數都設了時，啟動就失敗即關閉（結束碼 1，同 `log.Fatal`）。沒設報告路徑時兩邊都不讀；只設 `FD2_PERFORMANCE_CPU_PROFILE_SCENE` 不剖析。報告的 `cpu_profile_finished` 只會省略 | 要 CPU 剖析改用外部工具 |
| `perf-terrain-counters` | `map_terrain_texture_uploads_total`、`map_terrain_texture_retained_total` 在 Go 數 GPU 貼圖的建立與保留；Rust 的世界圖在 CPU 合成，改數背景與地形層重建與沿用時涉及的不重複地形圖數。`map_gpu_reused_total` 是 `compose` 輸入逐項相同的沿用次數，與 Go 的 `cacheable` 條件不同 | 兩邊的計數不能逐項對照，只能看趨勢 |
| `perf-graphics-library` | `graphics_library` 在 Go 是 `ebiten.ReadDebugInfo` 的名稱。Rust 的 CPU 繪製模式讀不到渲染世界的轉接器，寫 `Unknown`；GPU 模式取 wgpu 後端名稱 | 值不同，欄位在 |
| `perf-close-error` | Go `file.Close()` 的錯誤會記錄；Rust 以 `Drop` 關閉，看不到關閉錯誤。寫入每次一個 `write_all`，寫入錯誤照 Go 記下 | 只影響關閉時的錯誤訊息 |
| `perf-open-error-text` | 開檔失敗的訊息沿用作業系統錯誤文字（`File exists (os error 17)`），不是 Go `*PathError` 的 `file exists`；前綴 `效能觀測輸出：` 相同 | 文字不同 |
| `perf-final-draw` | Rust 沒有 `DrawFinalScreen` 的掛鉤，`finals` 在這一幀的畫面交給渲染世界之後計數 | 同一秒的取樣邊界可能差一幀 |
| `audit-money-presented` | Go 只在 `DrawFinalScreen` 真的畫了金幣面板後才寫 `facility_money_presented`（`presented` 旗標）；Rust 的圖層建構只有 `&self`，不回寫旗標，`money` 有值就寫 | 金幣面板建立但沒有被畫到的幀，Rust 多寫一個欄位 |
| `audit-hd-world-gate` | Go 的 `hd_world` 比對合成器的主題與目前主題；Rust 的 HD 地圖合成器在換主題時一併丟棄，只看合成器是否存在。戰鬥合成器改比主題序號 | 等價 |
| `audit-lines-nil` | `system_info_lines` 的內層切片在 Go 可以是 nil（`null`），Rust 的 `Vec` 分不出 nil 與空，空的寫 `[]` | 空列的寫法不同 |
| `audit-cmd29-clone` | 指令 24、29 的 `modernFrame()` 在 Rust 回傳新建的畫格（Go 是指標），稽核每次呼叫重建一份 | 只有成本 |
| `audit-overlay-no-image` | Go 對沒有圖的治療覆蓋層取 `Image.Pix` 會 panic；Rust 的 `rgba_sha256` 寫 `null`，不捏造雜湊 | Go 在這種情形會當機 |
| `terrain-ready-nonblocking` | Go 的 `terrainHDMapReady` 等鎖、等到別的執行緒解完才回 `true`；Rust 的 `ModernTerrainArt::ready` 用 `try_lock`，鎖被持有時回 `false`，呼叫端起暖機執行緒排在後面，解完後同樣往下切換 | 結果相同，更新執行緒不會被卡住 |
| `skykey-requires-opening` | Rust 的天空之鑰圖庫放在 `ModernOpening` 內，清冊有天空之鑰但沒有任何開場圖庫時 `ModernOpening::load` 回 `None`，天空之鑰一併不載入；Go 的天空之鑰在主題集合，不依賴開場 | 只影響「有天空之鑰、沒有開場」的圖包，正式圖包兩者都有 |

#### 驗證

2026-12-05，工作樹 `work/wt-perf`（`af384f85` 之上），建置目錄 `target-wt-perf`（release 與 debug 放在同一個目錄）。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（fd2-game） | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1119 passed、0 failed、61 ignored（基線 1082 加 37 項，ignored 不變） |
| `cargo clippy --offline --locked -p fd2-app --all-targets -- -D warnings`、`cargo test --offline --locked -p fd2-app` | 通過；53 passed、0 failed、1 ignored |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 39 passed |
| `tools/rust_parity_all.sh`（30 章重播，收據 `work/rust-parity-all-wt-perf`） | 失敗 0 章；`summary.tsv` 取第 1、2、3、5 欄與基線 `rust-parity-all-0abad3d5` 比對，無差異 |
| `tools/rust_r6_theme_window.sh`，`FD2_R6_PERFORMANCE=1`（收據 `work/r6-window-wt-perf-r4`：f2、cold、missing；`work/r6-window-wt-perf-r6`：toggle、interface-cold、no-font，以 r4 為基準目錄；同一個 release 執行檔） | 六段 PASS |

- 主線套用後（`ac5a1b9f` 之上，與 R7 打包、結束階段修正同一棵樹）：fd2-game 1168 passed、fd2-app 53 passed、設施 39 passed，30 章重播第 1、2、3、5 欄與基線相同，視窗測試六段 PASS（`work/r6-window-main-combo`）。見 119「主線合併驗證」。
- `Cargo.lock` 沒有變動，沒有新增套件。
- 30 章重播以預設設定（原版介面）跑，只證明原版模式沒有改變；效能觀測、稽核欄位與沒有 HD 素材的啟動降級不在這條路徑上，由單元測試與視窗測試承擔。
- 效能報告：視窗測試每一段各寫一份 `<模式>-performance.jsonl`（`O_EXCL`、權限 `0600`），欄位與型別如「效能觀測」一節。畫面在軟體繪製（llvmpipe）下，`graphics_library` 是 `Unknown`、`map_raster_size` 是 `[0,0]`，場景只有 `world-or-ui`（標題與序幕）。視窗測試以 `docker stop` 結束行程，外殼不是以 `AppExit::Success` 離開，所以報告沒有 `final: true` 的最後一行，與 Go 被信號終止時相同。
- `tools/rust_r6_theme_window.sh` 的改動：新增 `FD2_R6_PERFORMANCE`（每段各設一份 `FD2_PERFORMANCE_REPORT`）；新增時間旋鈕 `FD2_WINDOW_KEY_HOLD`（按鍵按住秒數，預設 0.45）、`FD2_WINDOW_HOVER`（工具列懸停秒數，預設 0.6）、`FD2_WINDOW_WAIT_SCALE`（各種等待上限的倍率，預設 1），並把原本沒有傳進驅動容器的 `FD2_WINDOW_CLICK_HOLD` 傳進去。預設值全部不變。
- 旋鈕的用途：腳本的預設時間是照幀間隔 0.12 到 1.8 秒訂的。驗證時主機一分鐘平均負載 20 到 55（14 核，同時有其他工作），軟體繪製的幀間隔 0.2 到 2.7 秒，預設時間下按鍵、工具列點擊與等待上限會不足（標題選單沒有抵達、工具列點擊落在標題畫面上、序幕對白等不到）。收據用 `FD2_WINDOW_KEY_HOLD=1.5`、`FD2_WINDOW_CLICK_HOLD=4` 跑 f2、cold、missing，再加 `FD2_WINDOW_HOVER=6`、`FD2_WINDOW_WAIT_SCALE=3` 跑 toggle、interface-cold、no-font。主機安靜時預設值即可，沒有以預設值在安靜主機上重跑。

#### 仍未完成

- 鍵盤 F2、F11 仍退役（`b330e787`），Go 的 `keyJustPressed(F2/F11)`（`main.go:8445`～`8450`）沒有對應。
- `FD2_PERFORMANCE_CPU_PROFILE` 沒有對應（`perf-cpu-profile`）。
- HD 介面下的地圖、戰鬥、對白、設施與整備畫面沒有經真實視窗逐章操作，只有單元測試與 `real_art_*`。
- 整備畫面每幀 20 到 26 ms（優化加除錯資訊建置）沒有處理；Go 的對應數字沒有量。
- 視窗測試在軟體繪製的幀間隔超過約 2 秒時，工具列收起（90 個 Update）的 180 秒上限不夠，要空一點的主機或加大 `FD2_WINDOW_WAIT_SCALE`。
- 沒有 HD 素材的主題包只用合成的最小圖包測試，沒有用真實的非 HD 圖包驗證；介面、地圖與戰鬥在這種圖包下的畫面沒有逐章操作。

## fd2-tools 截圖模式

把 Go 的 `FD2_SHOT_*`、`FD2_CAMP_*` 截圖模式逐行移植到 `fd2-game`，拿掉 `main.rs` 裡 8 處生產用的 `todo!`。Go 是行為規格（`remake/` 凍結），Rust 不能由同一來源重現的情形一律失敗即關閉，不輸出近似圖。

### 移植範圍與對照

| Go | Rust | 備註 |
|---|---|---|
| `main.go:8640`～`8920` `Update` 內 `!g.shotSetup && g.frame >= g.shotFrame-1` 區塊 | `Game::apply_shot_state_setup`（`shot_mode.rs`） | 任一 `FD2_SHOT_*_STATE` 被拒就回錯誤，遊戲結束；共用的環境變數讀取是 `shot_env` |
| `main.go:10214` `captureShot` | `Game::capture_shot`（`shot_mode.rs`） | 寫圖用 `save_shot`（不透明畫面存 RGB，否則 RGBA） |
| `modern_hd_map_gpu.go:592` `modernHDMapLogicalImage` | `Game::modern_hd_map_logical_image` | 沒有可見的 HD 世界時回邏輯畫面；有時失敗即關閉（`shot-hd-world-linear`） |
| `shot_state_trace.go`（389 行） | `shot_state_trace.rs`：`ScreenshotStateTrace` 與子結構、`Game::write_shot_state_trace` | 欄位名、順序與 `omitempty` 逐欄照 Go 標籤；兩格縮排與結尾換行；整數鍵 map 依字串排序；nil 切片寫 `null`（`battle::NilableVec`） |
| `main.go:1625` `fastForwardShotCampaign` | `Game::fast_forward_shot_campaign` | 上限 200000 步；Go 的每個阻塞工作用同一組正式逐幀方法推進 |
| `main.go:12074` `FD2_CAMP_CLASS_FIXTURE` | `Game::shot_camp_class_fixture` | 在 `load_game` 內 |
| `main.go:12094` `FD2_CAMP_PREP_BATTLE`（含 `FD2_CAMP_PREP_TURN`、`FD2_CAMP_PREP_DEAD_GROUP`） | `Game::shot_camp_prep_battle` | 在 `load_game` 內 |
| `main.go` `acceptTownDeparturePrompt` | `Game::accept_town_departure_prompt` | 整備人數超過上限時回到名冊選擇並回傳 false |
| `native_shop_shot_party.go` `materializeShotPartyFromBinding` | `Game::materialize_shot_party_from_binding` | `FD2_SHOT_PARTY_BINDING` 的名冊投影 |
| `late_preparation_shot.go` `prepareReviewedLatePreparationShot` | `Game::prepare_reviewed_late_preparation_shot` | 已審查存檔的 SHA-256 常數與 Go 相同 |
| `native_church_ui.go` `parseNativeChurchShotState`、`setNativeChurchShotState`、`composeNativeChurchMenuFrame` | `parse_native_church_shot_state`、`Game::set_native_church_shot_state`、`Game::compose_native_church_menu_frame` | |
| `native_town_ui.go` `parseNativeTownShotState`、`setNativeTownShotState` | `parse_native_town_shot_state`、`Game::set_native_town_shot_state` | |
| `native_load_slots_ui.go` `parseNativeLoadSlotShotState` | `parse_native_load_slot_shot_state` | 回傳 `(選取, 是否有效)` |
| `native_shop_ui.go` 的 `parseNativeShop*ShotState`（11）、`setNativeShop*ShotState`（11） | `native_shop_ui/native_shop_shot_ui.rs` | 見下表的快照 |

`PORTING.json` 這 35 個函式從 `r8` 改 `ported`，列在新區塊 `shot_mode`。前面 R4 到 R6 各節把 `captureShot`、`fastForwardShotCampaign` 等寫成 `r8` 或 fd2-tools 的敘述是當時的狀態，以本節為準。`src` 裡生產程式碼不再有 `todo!`；剩下的 `todo!` 只在 `parity_replay` 的測試輔助與別組函式的註解。

### Go 與 Rust 的結構差異

| 項目 | Go | Rust |
|---|---|---|
| `Game` 複本 | 裝備、轉移、轉移成功三個設定函式用 `candidate := *g`，成功才 `*g = candidate` | `Game` 不是 `Clone`。改成 `NativeShopShotSnapshot` 快照商店狀態，預檢失敗時整組放回；商店工作用 `Option::take` 取出，失敗放回 |
| 裝備面板 | 獨立的 `nativeItemPanel`、`nativeItemPanelRecord`、`nativeItemPanelAssets`，`itemAnimStep == 11` 是展開完成的穩定畫面 | 面板在畫格裡合成：`composite_equip_panel(stable, native_item_panel_base, 0)` 的畫格 0 就是展開完成，對應 Go 步 11；「panel」狀態寫 `native_item_panel_base`、`item_sel` 與模式 `equip_panel` |
| `fmt.Sscanf("%d,%d")` | 標準函式 | `scan_int_pair`：逐個掃描，第一個成功就寫入 |
| 解析函式的 `ok == false` | 回傳全零值加 `false` | 回傳 `Option`，`None` 對應全零值加 `false` |
| `json.MarshalIndent(v, "", "  ")` | 標準函式 | `go_json_marshal_indent_two`：`GoJsonFormatter::with_indent(b"  ")`，結尾加換行 |
| 取環境變數 | `os.Getenv` | `shot_env`：未設定或不是合法 Unicode 都是空字串 |
| 測試用 `t.Setenv` | 標準函式 | 禁止 `set_var`；以 `f_child_env` 在子行程帶入 |

### 測試

移植 Go 28 個（`shot_test.go` 1、`shot_state_trace_test.go` 12、`native_shop_shot_party_test.go` 15）加相關的 Go 測試，補 Rust 專用測試，共新增 48 項。期望值一律照 Go，沒有改。

| Rust 檔 | 項 | 內容 |
|---|---|---|
| `shot_mode/shot_mode_test.rs` | 5 | Go `shot_test.go:10`（`load_err` 非空不輸出）；Go `packaged_startup_test.go:83`（第 0 章快轉停在 `battle_ch01`）；Rust 專用：存 PNG 與旁車、旁車無法寫入時拒絕、可見 HD 世界時拒絕（含旁車不留下） |
| `shot_state_trace/shot_state_trace_test.rs` | 13 | Go `shot_state_trace_test.go` 12 個，加 1 項 Rust 專用：位元組版面與 Go `json.MarshalIndent` 相同 |
| `native_shop_shot_party/native_shop_shot_party_test.rs` | 16 | Go `native_shop_shot_party_test.go` 15 個（7 個解析、8 個整合：名冊投影、`load_game` 准入、轉移成功寫私有名冊、`FD2_SHOT_PARTY_BINDING` 須搭配截圖），加 Go `ending_preview_test.go:566`（第 30 章結局交接沒有加入來源時仍拒絕截圖） |
| `native_shop_ui/native_shop_shot_ui_test.rs` | 5 | Go `native_shop_ui_test.go:785`、`:862`、`:940`、`:1027` 的截圖狀態測試，加 1 項以真實素材合成的不足金額畫面（Go `:83` 的片段） |
| `late_preparation_shot/late_preparation_shot_test.rs` | 5 | Go `native_chapter_slot_restore_test.go:271`、`:292`、`:299`，加 2 項 Rust 專用：沒有明確旗標拒絕、存檔雜湊不符拒絕。需要 `FD2_LATE_CHAPTER_SLOT_SAVE` 的兩項在該檔不存在時略過 |
| `native_church_ui/native_church_ui_test.rs` | 1 | Go `native_church_ui_test.go:14`（嚴格解析、只限穩定主選單） |
| `native_town_ui/native_town_ui_test.rs` | 1 | Go `native_town_ui_test.go:188`（嚴格解析、只限城鎮節點） |
| `native_load_slots_ui/native_load_slots_ui_test.rs` | 1 | Go `native_load_slots_ui_test.go:116` |
| `main/main_b_test.rs` | 1 | Go `beatrunner_test.go:120`（`fastForwardShotCampaign` 完成阻塞拍） |

沒有移植的 Go 測試與原因：

| 測試 | 原因 |
|---|---|
| `battle_snapshot_test.go` 的整合測試（`TestBattleSnapshotQuickSaveRestoresSameTurn`、`…RejectsBusyBattle`、`…RejectsMismatchedNode`、`TestBattleSystemMenuSaveFallsBackToSnapshot`） | 用反射比較 `Game` 與 `State` 的欄位差（`stateFieldDiffs`、`gameFieldDiffs`、`plainDataType`），Rust 沒有反射；另依賴 `loadChapterOneDeathBattle`、`playUnit`、`ch23JourneyScreen` 等 Go 測試輔助 |
| 其他 `fastForwardShotCampaign` 的使用者：`native_map_frame_dump`、`native_map_attack_dump`、`ch27_post_native_dialogue`、`native_chapter_one_play`、`ch22_campaign_flow`、`ch28_runtime_seam` | 依賴 Rust 沒有的測試基礎（地圖畫格傾印、逐章遊玩輔助）；由 30 章重播（`rust_parity_all.sh`）涵蓋同一條 `pump` 路徑 |
| `native_chapter_slot_restore_test.go:376` | 同上，依賴該檔的章節存檔輔助 |
| 需要 `FD2_LATE_CHAPTER_SLOT_SAVE` 的晚期整備測試 | 已移植，但外部審查存檔不在本機時略過，不算驗證 |

### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `shot-hd-world-linear` | Go 在 HD 世界圖可見（`modern_hd_battle_gpu.world` 或 `modern_hd_map_gpu.world`，1920x1200）時，把世界圖以 `FilterLinear` 縮成 640x400 疊在邏輯畫面下面再存檔。Rust 的 CPU 畫布沒有線性濾鏡 | 該情形回錯誤並拒絕輸出，不產生近似圖。檢查在旁車寫出之前（Go 先寫旁車再縮圖），所以被拒時圖與旁車都不留下。一般（原版）介面的截圖不受影響 |
| `shot-fast-forward-virtual-clock` | Go 的 `gameNow()` 讀 `time.Now()`，載入階段就是非零時間；Rust 的 `virtual_now` 由驅動端每幀推進，`load_game` 時是零值，零值使 `nativeBIOSClock` 的 `last` 當成未設定，第一次對白合成回 `native map frame: auxiliary timing unavailable` | `fast_forward_shot_campaign` 開頭把零值的 `virtual_now` 設成虛擬時鐘起點 `VIRTUAL_CLOCK_ORIGIN`。Go 每次呼叫之間的牆鐘差遠小於一個 BIOS tick（54.9 ms），Rust 以零差取代；驅動端的第一幀時間不小於起點 |
| `shot-no-game-clone` | 見上節 `Game` 複本 | 預檢失敗時商店欄位逐欄還原，沒有涵蓋的欄位不會還原。快照涵蓋這些函式與其呼叫的 `setup`／`open`／`apply` 動到的全部欄位 |
| `shot-equip-panel-frame0` | 見上節裝備面板 | 畫面由 CPU 合成而非獨立面板；`Game` 沒有 `nativeItemPanel*` 三個欄位，旁車也不記錄它們 |
| `ttf-raster-coverage` | 截圖上有 TTF 文字（HD 介面或可縮放字型）的區域，Go 與 Rust 的字形光柵化覆蓋率不同（沿 R5 r5f 的既有差異） | 端對端比對只允許差異落在文字墨跡外框內；原版介面的 FD2 點陣字沒有這項差異 |
| `shot-go-frame-count` | 旁車的 `frame` 是 Go 的 Update 次數。Ebiten 在 Draw 之前可能多跑幾次 Update，所以 Go 同一個案例每次可能是 3 或 5、90 或 92；Rust 外殼每次 Update 後緊接一次 Draw，固定等於 `FD2_SHOT_FRAME` | 比對工具只在 `frame` 是唯一差異、且 Go 的值不小於 Rust 時判為 `frame-only`，印出但不算失敗；其他欄位一律逐欄比。證據：同一案例 Go 在不同次跑得 5 與 3 |
| `shot-test-child-env` | Go 的 `t.Setenv` 在 Rust 以子行程帶環境變數 | 只影響測試的執行方式，期望值不變 |

### 驗證

2026-12-05，工作樹 `work/wt-shot`（`af384f85` 之上），建置目錄 `target-wt-shot`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（fd2-game） | `cargo fmt --check`、`cargo clippy --all-targets -D warnings` 通過；`cargo test` 1130 passed、0 failed、61 ignored（基線 1082，新增 48 項） |
| `cargo clippy -p fd2-app --all-targets -- -D warnings`、`cargo fmt --all --check` | 通過 |
| `tools/rust_parity_all.sh`（30 章重播，收據 `work/rust-parity-all-wt-shot`） | 失敗 0 章；`summary.tsv` 取第 1、2、3、5 欄與基線 `rust-parity-all-0abad3d5` 比對，無差異 |
| `tools/rust_shot_compare.sh work/rust-shot-wt-shot-3`（端對端，11 個畫面加 2 個拒絕案例） | 11 個畫面逐像素 0 個不同（每張 640x400，256000 個像素）；旁車 10 個逐欄相同、1 個 `frame-only`（`battle_ring`，Go 91、Rust 90）；2 個拒絕案例兩邊都沒有存圖，都以 1 結束 |
| `Cargo.lock` | 沒有改動 |

端對端比對的做法：同一組環境變數、同一份原版素材包（唯讀掛載，不掛 HD 主題包，`FD2_THEME=faithful`、`FD2_INTERFACE_MODE=original`），在容器內的 Xvfb 分別跑 Rust `fd2`（release）與凍結的 Go `cmd/fd2`，各存一張 `FD2_SHOT` 與一份 `FD2_SHOT_STATE` 旁車，再由 `tools/rust_shot_compare.py` 逐像素與逐欄比。兩邊都設 `FD2_SHOT_DETERMINISTIC=1`（固定 60 Hz 虛擬時鐘）。

| 案例 | 環境 | 圖片 | 旁車 |
|---|---|---|---|
| `title_menu` | `FD2_TITLE=1 FD2_SHOT_TITLE_MENU=1 FD2_SHOT_FRAME=2` | 相同 | 相同 |
| `title_loadslots` | 加 `FD2_SHOT_LOAD_STATE=2` | 相同 | 相同 |
| `town` | `FD2_CAMP_NODE=town_ch02 FD2_SHOT_PARTY_BINDING=… FD2_SHOT_TOWN_STATE=1,2` | 相同 | 相同 |
| `church` | `church_ch02`、`FD2_SHOT_CHURCH_STATE=1,2,1000` | 相同 | 相同 |
| `shop_menu` | `shop_ch02_weapon`、`FD2_SHOT_SHOP_STATE=2,1,500` | 相同 | 相同 |
| `shop_purchase` | `FD2_SHOT_SHOP_PURCHASE_STATE=1,0,500` | 相同 | 相同 |
| `shop_equip_panel` | `FD2_SHOT_SHOP_EQUIP_STATE=panel,0,0,0,1234` | 相同 | 相同 |
| `shop_transfer_success` | `FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE=success_intro,0,0,1,0,0,0,37` | 相同 | 相同 |
| `shop_sell_roster` | `FD2_SHOT_SHOP_SELL_STATE=roster,0,0,0,0,300` | 相同 | 相同 |
| `battle_fast_forward` | `FD2_SHOT_FAST_FORWARD=1 FD2_SHOT_AI=1 FD2_SHOT_FRAME=90` | 相同 | 相同 |
| `battle_ring` | 加 `FD2_SHOT_CUR=8,17 FD2_SHOT_RING=1` | 相同 | `frame-only` |
| `reject_town_state` | `FD2_SHOT_TOWN_STATE=9,9` | 兩邊都不存圖 | 結束碼都是 1 |
| `reject_church_on_town` | 城鎮節點上設 `FD2_SHOT_CHURCH_STATE` | 兩邊都不存圖 | 結束碼都是 1 |

- 11 個畫面都是原版介面的 FD2 點陣字，沒有 TTF 文字，所以沒有用到 `ttf-raster-coverage` 的允許範圍，差異是 0 個像素。沒有遮蔽任何像素。
- 收據：`work/rust-shot-wt-shot-1`、`-2`、`-3`（每個案例的圖片、旁車、記錄、結束碼與 `compare.log`、`summary.json`、`binary.txt`）。第 1 次沒有設 `FD2_SHOT_DETERMINISTIC`，兩張戰場圖各有 9388 個像素不同（單位與樹的動畫相位隨牆鐘），所以腳本改成兩邊都固定虛擬時鐘；第 2 次起戰場圖相同。第 1、2 次的旁車差異都只有 `frame`（Go 5 對 Rust 3、Go 92 對 Rust 90），見 `shot-go-frame-count`。
- `HD` 主題包沒有掛，所以沒有走到 `shot-hd-world-linear` 的拒絕路徑；該路徑由單元測試 `capture_shot_rejects_visible_hd_world` 驗證。
- 第 3 次有兩個 Rust 案例（`title_menu`、`shop_equip_panel`）在存完圖後以 139（SIGSEGV）結束，圖片與旁車都完整；第 1、2 次與另跑的 10 次 `title_menu` 都是 0。崩潰發生在 `screenshot ->` 那行之後的結束階段，原因與修正見下節「外殼結束階段的崩潰與卡住」。收據 `work/rust-shot-wt-shot-segv`。

#### 仍未完成

- 可見 HD 世界圖的截圖（`shot-hd-world-linear`）：Rust 沒有線性濾鏡，要等 CPU 畫布或 GPU 擷取提供同一個縮小法才能移植；現在失敗即關閉。
- HD 介面下的 F2、F11 截圖沒有端對端比對（沒有掛 HD 主題包）。
- `battle_snapshot_test.go` 的整合測試與其他 `fastForwardShotCampaign` 使用者沒有移植，原因見上表。
- 需要 `FD2_LATE_CHAPTER_SLOT_SAVE` 的晚期整備測試，本機沒有外部審查存檔，兩項略過。

## 外殼結束階段的崩潰與卡住

2026-12-05。截圖模式端對端比對時，Rust `fd2` 存完圖、`main` 已回傳後偶發 SIGSEGV（139）、卡住到逾時（124）或 abort（134）。這條路徑與玩家關閉視窗相同（`AppExit` 後 `App::run` 回傳、`main` 回傳），不限截圖模式。

### 量測

同一個 release 執行檔、`title_menu` 截圖案例（`FD2_SHOT_FRAME=2`）、軟體 Vulkan（Mesa lavapipe）、主機一分鐘平均負載 19 到 50，每次一個新容器：

| 執行方式 | 次數 | SIGSEGV | 卡住 | abort |
|---|---|---|---|---|
| 直接執行 | 30 | 1 | 1 | 0 |
| 直接執行，加結束時間戳記 | 40 | 2 | 3 | 0 |
| 卡住時以 gdb 附掛 | 42 | 4 | 1 | 1 |
| 啟動就以 gdb 附掛 | 41 | 2 | 1 | 0 |
| gdb 下執行（關閉 ASLR） | 20 | 0 | 0 | 0 |
| 修正後直接執行 | 60 | 0 | 0 | 0 |

時間戳記顯示每一次失敗都在 `main` 回傳之後，遊戲本身已經結束。

### 原因

Bevy 的 `PipelineCache` 預設在全域的 Async Compute 執行緒池非同步編譯渲染管線。那個工作比 `App` 活得久：`App` 解構後，它仍握著 wgpu `BindGroupLayout`，經 `Global` 到 `Instance` 的最後參照。主執行緒的 `exit()` 執行共享庫的解構函式時，三種結果取決於時序：

- SIGSEGV：那個執行緒還在用 LLVM MCJIT 編譯 lavapipe 管線（`libvulkan_lvp.so` → `LLVMGetPointerToGlobal` → `TargetPassConfig::addPass`），LLVM 的全域狀態已被解構。
- 卡住：工作結束，在那個執行緒上丟掉最後參照而呼叫 `vkDestroyInstance`，與主執行緒 `exit()` 裡 lavapipe 的結束處理互等（另一個 Mesa 執行緒停在 `pthread_barrier_wait`）。
- abort：同一競爭下 futex 回傳非預期錯誤（`The futex facility returned an unexpected error code.`）。

回溯在收據的 `gdb.txt`。

### 修正

`fd2-app/src/shell.rs` 的 `RenderPlugin` 設 `synchronous_pipeline_compilation: true`。管線在渲染世界內同步編譯，沒有活過 `App` 的工作，裝置與 `Instance` 在 `App` 解構時於主執行緒釋放。Bevy 文件註明這個設定在 macOS、Wasm、iOS 沒有作用（那些平台本來就同步編譯）。Go／Ebiten 沒有對應的非同步編譯，玩家可見行為不變；代價是第一次用到某條管線的那一幀多花編譯時間。

### 收據

- `work/rust-shot-segv-plain-20261205`、`work/rust-shot-segv-trace-20261205`：修正前直接執行。
- `work/rust-shot-segv-attach2-20261205`、`work/rust-shot-segv-attachall-20261205`：gdb 回溯。
- `work/rust-shot-segv-gdb-20261205`：gdb 下執行，沒有重現。
- `work/rust-shot-segv-sync-20261205`：修正後 60 次。
- `work/rust-shot-main-combo`：修正併入主線後的截圖比對，13 個案例的結束碼都與 Go 相同，沒有 139。
- 診斷用映像 `fd2-rust-gdb:1.99.1-r1`（`fd2-rust:1.99.1-r3` 加 gdb），只供本機診斷。

## R6 主題地圖圖集

2026-12-05。Go `loadModernStoryPortraitSetWithProgress` 的 `map_tileset_set` 分支（`modern_story_portrait.go:286`）載入 33 張戰場各自的 24×24 圖集，`loadMap`（`main.go:6629`）與 `refreshThemeVisuals`（`player_shortcuts.go:284`）用它取代原版 `tileset.png`。現代主題開著時原版完整索引幀不採用（`nativeMapFrameAdmission`），HD 世界圖也不採用的畫面就由這組圖塊畫地圖，例如法術或道具選單開著、施法中（`modernHDMapFrameAdmission`），以及沒有 125 組 HD 人物的主題包。

Rust 之前 `map_tilesets` 一直是空的：`load_map` 會讀它，但沒有載入器，主題切換也不重切圖塊，所以上述畫面在 Rust 仍是原版圖塊。

### 移植

| Go | Rust |
|---|---|
| `map_tileset_set` 分支 | `ModernStoryPortraitSet::load_map_tilesets`，在 `load_theme_art_from` 載入地圖人物之後呼叫 |
| `refreshThemeVisuals` 的地圖圖塊部分 | `Game::refresh_theme_map_tiles`：目前地圖在主題裡有圖集就用它，否則回到 `base_map_tileset`，重新切圖塊；戰況、劇本與游標不動 |
| `loadMap`、`refreshThemeVisuals` 的切圖塊 | `map_tiles`（兩處共用） |
| `loadGame` 先設主題再 `loadMap` | Rust 在戰役載入之後才安裝主題（`startup-theme-after-campaign`），`install_startup_modern_theme` 安裝後補切一次，結果同 Go |

- 拒收條件與順序照 Go：狀態不是 `runtime_candidate`／`runtime_ready`；契約不是 `map_tileset_indexed_geometry_v1`、`map_id` 不在 0..33、圖塊不是 24×24、欄數不是 16、寬度不是欄數乘 24、高度不是 24 的正倍數、`tile_count` 不等於列數乘欄數；重複；檔名不是單純的 `.png`；讀檔失敗；SHA-256 不同；PNG 尺寸與清冊不同。任何一張不合格整組不採用，集合不變。錯誤文字照 Go，讀檔的部分是 Rust 的。
- 這組圖集不是 HD 素材，不影響 `has_hd`（Go 同）。
- `refreshThemeVisuals` 其餘部分：指令環在 `refresh_ring_icons`；人物圖庫由 `draw_unit_sprite` 依主題查 `map_sprites`，效果與 Go 換掉 `g.sprites` 相同；`loadSprites`、`loadPortraits` 重讀基底素材，與主題無關。`PORTING.json` 的 `refreshThemeVisuals` 因此改為 `ported`。

### 測試

| 測試 | 對應 Go | 內容 |
|---|---|---|
| `map_tilesets_follow_the_go_contract_and_fail_closed` | `TestLoadModernStoryPortraitSetAdmitsVariableMapGeometry` | 高度 432 與 576 都收；16 種拒收各自的錯誤，集合不變 |
| `load_map_uses_the_catalog_tileset` | `TestModernThemeMap0UsesCatalogTileset` | 第 0 張 288 塊，第 17 塊取自圖集 (24, 24) |
| `refresh_theme_map_tiles_swaps_tiles_without_touching_the_battle` | `TestRefreshThemeVisualsKeepsLiveBattleState` | 換上與換回圖集，戰況、劇本與游標不變；還沒載入地圖時不做 |
| `theme_switches_and_startup_install_retile_the_current_map` | 無（Go 在 `applyTheme` 與 `loadMap`） | 背景載入完成、F2 來回切換與啟動安裝都換圖塊 |
| `real_art_map_tilesets_cover_all_33_maps`（私人圖包） | `TestModernThemePrivateCatalogAdmitsAllMaps` | 33 張都在；另核對每張地圖用到的圖塊編號都在圖集內（Go 沒有這一項） |

### 驗證

主線（`7e85f95f` 之上），建置目錄 `target-wt-perf`：fd2-game 1172 passed、0 failed、62 ignored；fd2-app 的 Clippy 與測試通過；`tools/rust_r6_facility.sh` 40 passed（含 `real_art_map_tilesets_cover_all_33_maps`）；30 章重播第 1、2、3、5 欄與 `0abad3d5` 相同；截圖比對 13 案相同；視窗測試六段 PASS（`work/r6-window-main-tileset`）。重播與截圖比對用原版美術，只證明原版模式沒變。

### 仍未完成

- 現代美術、法術或道具選單開著的地圖畫面沒有在視窗比對 Go。

- Rust `fd2` 在存圖後的結束階段偶發 SIGSEGV（上述），沒有追查。

## R7 網頁版：虛擬檔案系統

使用者 2026-12-05 定案：Rust 改寫版要能在瀏覽器（`wasm32-unknown-unknown`）啟動。所有檔案讀寫改走 `fd2_formats::vfs`，桌面行為不變，網頁版從資產包讀、寫入走 `localStorage`。Go 網頁版（`remake/web/index.html` 的 `assetPak`、`writableFS`）是行為規格。

### 設計

| 項目 | 內容 |
|---|---|
| 桌面（非 wasm32） | `vfs` 直接 `pub use std::fs::{…}`（`read`、`read_to_string`、`write`、`create_dir_all`、`rename`、`remove_file`、`metadata`、`canonicalize`、`read_dir`、`File`、`OpenOptions`、`Metadata`、`ReadDir`、`DirEntry`）。型別與函式就是標準函式庫本身，`std::io::Error` 的種類與訊息文字不可能不同 |
| wasm32 | `vfs::web`：全域 `MemVfs`。讀取先查可寫層再查資產包；寫入進可寫層並同步存進 `localStorage` |
| 可攜核心 | `vfs::mem`（`MemVfs`、`MemFile`）與 `vfs::pak`（`FD2PAK01` 解析）所有目標都編譯，桌面單元測試直接測（14 項） |
| 資產包 | `tools/build_asset_pak.py` 的格式，路徑前綴 `assets/`（`remake/assets`）與 `pack/`（`FD2_ASSET_PACK`）。位元組留在 JavaScript 端的全域 `fd2Pak`（`Uint8Array`），讀到某個檔案才複製那一段進 wasm 記憶體。解析時檢查魔術字、索引與每一段的範圍，任何一項不符就拒收整個包 |
| 可寫層 | 與 Go 相同：`localStorage` 的 key 是 `fd2fs:` 加去掉開頭斜線的路徑，值是 base64（`btoa` 標準，含補位）。與 Go 網頁版同一個瀏覽器來源的存檔互通。第一次用到檔案系統時把所有 `fd2fs:` 項目讀進記憶體，無法解碼的項目忽略 |
| 路徑 | 去掉開頭斜線並消去 `.`、`..`、空段：`./.local/share/fd2_re/x` 與 `/.local/share/fd2_re/x` 都是 `.local/share/fd2_re/x` |
| 目錄與 glob | 目錄由檔案路徑推得（資產包與可寫層）；`read_dir` 與 `asset_glob` 用資產包的檔案清單。Go 的 `assets_glob_js.go`、`separated_asset_path_js.go` 在 wasm32 以 `assets_glob_js.rs`、`separated_asset_path_js.rs` 移植（非 wasm32 仍用 `assets_glob_native.rs` 與 `separated_asset_path_native`） |
| 時間與行程編號 | `fd2_formats::platform`：桌面重新匯出 `std::time`，wasm32 用 `web-time`。`Instant::now()`、`SystemTime::now()`、`std::process::id()` 在 wasm32 上會 panic |

### 執行緒

wasm32 沒有 `std::thread`。四處在 wasm32 改成同步執行，非 wasm32 的路徑行為不變：

| 位置 | wasm32 的做法 | 非 wasm32 |
|---|---|---|
| `player_theme_loader.rs` 背景載入主題 | 同一個閉包直接在呼叫端執行，結果已放進通道，下一次 `Update` 的 `poll_modern_theme_load` 照原流程取用 | 同一個閉包交給同一個 `std::thread::Builder::spawn` |
| `modern_opening.rs` 預取下一格 | 不預取，要用時才同步解碼 | `OpeningPrefetch` 包住同一個 `JoinHandle`，新增的 `join` 方法呼叫同一個 `JoinHandle::join` |
| `modern_hd_terrain.rs`、`modern_hd_battle_theme.rs` 的 `thread::scope` 解碼 | 工作者數固定為 1，同一執行緒依序解碼（原本就有 `workers > 1` 才開執行緒的分支） | 工作者數公式不變 |

### 改動範圍

| crate | 改成 `fd2_formats::vfs` 的呼叫點（行） | 檔案 |
|---|---|---|
| fd2-formats | 14 | 10 |
| fd2-rules | 8 | 2 |
| fd2-campaign | 7 | 5 |
| fd2-game | 73 | 29 |
| fd2-app | 11 | 1 |
| 合計 | 113 | 47 |

正式程式碼（`src` 底下，不含 `#[cfg(test)]` 模組與 `src/bin`）已沒有 `std::fs` 呼叫；測試與 `src/bin` 的診斷工具維持 `std::fs`。`save.rs` 的 `Permissions::from_mode` 留在 `cfg(unix)` 內。`std::time::Instant`、`SystemTime`、`std::process::id()` 的正式呼叫改走 `fd2_formats::platform`。

`fd2-app` 新增 `web.rs`（網頁版入口 `start`、全域 `fd2Progress`／`fd2Error`、讀取探針）與 `bin/fd2.rs` 的 wasm32 `main`。`Cargo.lock` 只多出 fd2-formats 與 fd2-app 對既有套件（`js-sys`、`wasm-bindgen`、`web-sys`、`web-time`、`base64`）的依賴邊，沒有新增套件或改版本。`Cargo.toml` 的 wasm32 專用依賴：fd2-formats 的 `js-sys`、`wasm-bindgen`、`web-sys`（`Window`、`Storage`）、`web-time`；fd2-app 的 `bevy`（`web` 功能）、`js-sys`、`wasm-bindgen`、`web-sys`（`console`）。

### 網頁版建置與驗證工具

| 檔案 | 用途 |
|---|---|
| `tools/docker/fd2-rust-web.Dockerfile` | 映像 `fd2-rust-web:1.99.1-r1`（3.15 GB），以 `fd2-rust:1.99.1-r3` 為底，`cargo install --locked` 裝 `wasm-bindgen-cli` 0.2.130（等於 `Cargo.lock` 的 `wasm-bindgen`）。建置要網路 |
| `tools/build_rust_wasm.sh` | 在映像內建 `fd2-app` 的 wasm32 release、跑 `wasm-bindgen --target web`、打資產包（`tools/build_asset_pak.py --with-music`，含 TTF 字型 `assets/fonts/cjk.ttc`），輸出 `index.html`、`fd2.js`、`fd2_bg.wasm`、`assets.pak` 與 `BUILD.json`（各檔大小與 SHA-256）到 `work/` 底下。指令列工具版本與 `Cargo.lock` 不同時失敗 |
| `tools/rust_web/index.html` | 載入頁：抓資產包放進 `fd2Pak`、載入 wasm、包 `AudioContext` 建構子並在第一次輸入時 `resume()` |
| `tools/rust_web_title.sh`、`tools/rust_web/title_check.mjs` | Playwright 映像的 headless Chromium（直接用 DevTools 協定，映像沒有 playwright 的 npm 套件）載入產物，等標題選單，截圖與桌面外殼的視窗截圖逐像素比較，收集 console 訊息；`--persist` 做存檔讀檔驗證 |
| `tools/rust_web_battle.sh`、`tools/rust_web/battle_check.mjs` | 第一關玩家路徑：容器內以 `xvfb-run`（`docker run --init`）開完整 Chromium，確認頁面在前景，從開場只按一般鍵走到第一關可操作、移動游標、F5 存檔、重新載入、標題 LOAD 讀回。預設視窗 640x400 |
| `tools/rust_web/lib.mjs` | 兩支檢查共用：內建 HTTP 伺服器、啟動 Chromium 與 CDP 連線、PNG 解碼與比較、按鍵與略過開場 |
| `tools/rust_web/title-menu-1280x800.json` | 桌面參考用的 `fd2-app-script/1` 腳本（`tools/rust_r5_app_frames.sh` 執行） |
| `tools/build_asset_pak.py` | 新增 `--with-music`（連 `music`、`music_fm`、`music_mt32` 一起打包）；沒有旗標時行為不變，Go 的 `tools/build_wasm.sh` 不受影響 |
| `tools/rust_formats_test.sh` | 補上與其他三個測試腳本相同的環境變數（`FD2_RUST_BUILD`、`FD2_RUST_TARGET`、`FD2_*` 輸入路徑）；都沒設時行為不變 |

### 桌面行為不變的證據

| 項目 | 內容 |
|---|---|
| 型別與錯誤 | 桌面的 `vfs` 是 `pub use std::fs::{…}`，沒有包一層，傳回的就是標準函式庫的型別與 `std::io::Error` |
| 呼叫點 | 113 行只改了名稱前綴（`std::fs::` 改成 `fd2_formats::vfs::`）；`save.rs`、`native_current_save.rs` 的檔案與中繼資料型別名稱同樣只換前綴 |
| 執行緒 | 四處都是 `cfg(target_arch = "wasm32")` 分支，見上表 |
| 測試 | 見「驗證」：fd2-game 1130 passed、61 ignored，與基線相同；30 章重播的狀態、檢查點數與存檔雜湊與基線逐欄相同；設施測試 39 項與基線相同 |

### wasm 限制

| 項目 | 說明 |
|---|---|
| 沒有環境變數 | 瀏覽器沒有 `FD2_*`。`FD2_CAMPAIGN` 在 `load_game` 的 `env()` 固定回 `canonical`（Go `applyPackagedPlayerDefaults` 的結果），其餘變數都是未設定：截圖模式、播放腳本、`FD2_RENDERER=gpu`、`FD2_MUTE`、`FD2_SEED` 等都不能用 |
| 單執行緒 | HD 主題載入、開場預取、HD 地形與戰鬥主題解碼都同步在主執行緒執行，載入期間畫面不更新 |
| 啟動 | 先抓完整個資產包（210 MB）才載入 wasm。wasm 本體 141 MB（Rust release，沒有跑 `wasm-opt`，映像沒有 binaryen） |
| 儲存 | 存檔與設定走 `localStorage`，上限約 5 MB（依瀏覽器）。寫入失敗回 `StorageFull` 並回復成寫入前的內容 |
| 沒有逐檔回退 | Go 的轉接層在檔案不在資產包時退回同步 XHR 逐檔取用（Go 的包不含音樂目錄）。Rust 沒有這一層，資產包是唯一來源，所以包含音樂目錄與 TTF 字型 |
| 音訊 | Bevy 的音訊（cpal 的 WebAudio 後端），沒有略過。瀏覽器在第一次使用者操作之前不讓 `AudioContext` 出聲，`index.html` 在第一次按鍵、點擊或觸控時 `resume()`。出聲只以送進瀏覽器的取樣峰值與 `currentTime` 前進驗證，沒有人耳聽過 |
| 繪製 | Bevy 外殼走 WebGL2（`webgl2` 在 `bevy` 預設功能內）。headless Chromium 沒有 GPU，走 SwiftShader 軟體繪製，每個遊戲幀的時間與視窗像素數成正比：同一段開場，320x200 每秒 30 個遊戲幀、640x400 每秒 7.5 個、1280x800 約 1.5 個。有 GPU 的瀏覽器沒有量 |
| 視窗 | 畫布選擇器 `#fd2-canvas`，`fit_canvas_to_parent`。放大與置中與桌面外殼是同一份程式碼 |
| 沒有 wasm-bindgen 匯出 | 工作區 `unsafe_code = "forbid"` 與 `#[wasm_bindgen]` 巨集衝突。JavaScript 與 Rust 之間用全域變數交換：`fd2Pak`（`index.html` 設資產包位元組）、`fd2Progress`、`fd2Error`、`fd2Probe`／`fd2ProbeResult`（`web.rs` 設）。`fd2Progress` 是 `{phase, node, frame, battle, cursor}`：`battle` 取 `PlayerRunner::battle_state`，即 Go `battleSnapshotBlocker()` 的回傳值，空字串代表戰鬥中可操作；`cursor` 是地圖游標格 |

### KNOWN_DIFFERENCES

| 名稱 | 差異 | 影響 |
|---|---|---|
| `web-dirs-derived` | Go 的 `mkdir` 一律成功、`stat` 一律回「不是目錄」。Rust 的目錄由檔案路徑推得（資產包與可寫層），`create_dir_all` 建立的目錄也算（只存在於本次執行，不寫進 `localStorage`） | `read_dir`、`metadata().is_dir()` 在網頁版可用。Go 沒有列目錄的呼叫端 |
| `web-pak-readonly` | Go 的 `unlink` 對資產包內的檔案靜默成功卻沒有效果。Rust 的 `remove_file`、`rename` 對包內檔案回 `PermissionDenied` | 呼叫端把它當一般失敗處理 |
| `web-storage-full-rollback` | Go 的 `put` 先更新記憶體快取再回報配額失敗，快取與儲存不一致。Rust 回復成寫入前的內容並回 `StorageFull` | 配額滿時讀回的是舊內容 |
| `web-commit-on-flush` | Go 在 `close` 時才落地，`fsync` 是空操作。Rust 的檔案控制代碼持有工作副本，`flush`、`sync_all`、`sync_data` 或丟棄時寫回；以 `create`、`create_new`、`truncate` 開檔會立刻在可寫層建立（或清空）檔案 | 讓 `create_new` 能擋下同名暫存檔；`sync_all` 比 Go 早落地 |
| `web-sync-theme-load` | 見「執行緒」 | HD 主題載入期間畫面停住，桌面是背景載入 |
| `web-no-opening-prefetch` | 見「執行緒」 | HD 開場每格同步解碼 |
| `web-single-thread-decode` | 見「執行緒」 | HD 地形與戰鬥主題解碼變慢，結果相同 |
| `web-pak-with-music` | Go 的資產包不含 `music`、`music_fm`、`music_mt32`，音樂走同步 XHR 逐檔取用。Rust 的包含這三個目錄 | 包多約 52 MB（三個音樂目錄共 52,447,353 位元組）；標題音樂的取樣有送進瀏覽器（峰值 0.89） |
| `web-no-sync-fetch-fallback` | Go 在包內找不到時退回同步 XHR。Rust 沒有這一層 | 包外的檔案讀不到，回 `NotFound` |
| `web-no-env` | 見「wasm 限制」 | 只有 `FD2_CAMPAIGN` 有固定預設值 |
| `web-asset-glob-from-pak` | Go 的 `assetGlob` 比對 `tools/build_asset_manifest.py` 產生的 `assets-manifest.json`（只收 `assetGlob` 用到的目錄；索引載不到時回空）。Rust 直接用資產包的檔案清單比對，沒有第二份索引 | 不限於 `assetGlob` 用到的目錄；資產包載不進來時整個遊戲已不能啟動 |
| `web-time-source` | wasm32 的時間來自 `web-time`（`performance.now()`、`Date.now()`） | 解析度由瀏覽器決定 |
| `web-audio-resume-glue` | 網頁需要 `index.html` 包 `AudioContext` 建構子並在第一次輸入時 `resume()` | 第一次輸入之前沒有聲音；Chromium 會在 console 記幾則「AudioContext was not allowed to start」警告 |
| `web-ttf-in-pak` | Rust 的 HD 介面與工具列文字用 TTF 字型，瀏覽器沒有系統字型路徑，所以放在包內 `assets/fonts/cjk.ttc`（`FONT_PATHS` 第一項） | 與桌面同一個字型檔（SHA-256 記在 `BUILD.json` 的 `ttf_sha256`，來源 `tools/rust_ttf_font.sh`） |
| `web-porting-json` | `PORTING.json` 的 `excluded_go_files` 仍列 `assets_glob_js.go`、`separated_asset_path_js.go` | 兩個檔案已在 wasm32 以 `assets_glob_js.rs`、`separated_asset_path_js.rs` 移植，對應記在 `PORTING.json` 的 `r7_web_vfs`；`excluded_go_files` 由工具產生，沒有重產 |
| `web-no-wasm-opt` | wasm 沒有經 `wasm-opt` 縮小 | 141 MB |
| `web-software-gl` | 見「wasm 限制」的繪製一列 | 驗證在 SwiftShader 下的速度很慢，每次驗證要等 1 到 2 分鐘才到標題選單 |

### 併入主線

工作樹的基底是 `ac5a1b9f`，2026-12-06 重定基底到 `a9168d99` 之上。主線在這段期間新增的程式也改走同一層：

- `performance_trace.rs`（效能觀測）：`Instant` 改用 `fd2_formats::platform`，輸出檔的 `OpenOptions` 改用 `fd2_formats::vfs`。
- `bin/fd2.rs`：`BUILD_VERSION` 的 `use` 只在非 wasm32 編譯（網頁版的 `main` 不用它）。
- `shell.rs`：保留主線的同步管線編譯與視窗標題，視窗的其餘欄位改用 `platform_window()`；效能觀測的 `Update` 錯誤也改用 `report_error`。
- `player_theme_loader.rs`：背景載入的閉包本體用主線的 `prewarm_current_terrain`，外面照網頁版的 `cfg` 分支。地形暖機（`warm_modern_theme_terrain`）的執行緒在 wasm32 起不來時，照原本的處理當作不必等；主題閉包已同步暖過目前地圖的地形。

### 驗證

**主線合併驗證**：2026-12-06，主線 `f9ca1826`（驗證時是同一份樹的暫存提交 `8ffd9662`，收據的 `head` 欄記的是它；`remake-rs` 沒有未提交的變更），桌面建置目錄 `target-wt-perf`，wasm 建置目錄 `target-wt-web`。

| 命令 | 結果 |
|---|---|
| `cargo fmt --all --check`、桌面 `cargo clippy --workspace --all-targets -D warnings`、`cargo clippy --target wasm32-unknown-unknown -p fd2-app -D warnings` | 通過 |
| `tools/rust_formats_test.sh`、`rust_rules_test.sh`、`rust_campaign_test.sh` | 438、656、530 passed，0 failed |
| `tools/rust_game_test.sh` | 1172 passed、0 failed、62 ignored（與 `04fe80aa` 相同） |
| fd2-app 的 Clippy 與測試 | 通過；53 passed、1 ignored |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 40 passed |
| `tools/rust_parity_all.sh`（`work/rust-parity-all-main-web`） | `summary.tsv` 第 1、2、3、5 欄與 `rust-parity-all-0abad3d5` 相同 |
| `tools/rust_shot_compare.sh`（`work/rust-shot-main-web`） | 13 個案例與 Go 相同，結束碼相同 |
| `tools/rust_r6_theme_window.sh`（`work/r6-window-main-web`，`FD2_WINDOW_KEY_HOLD=1.5`、`CLICK_HOLD=4`、`HOVER=6`、`WAIT_SCALE=3`） | 六段 PASS |
| `tools/build_rust_wasm.sh work/rust-web-main-web` | 成功：`fd2_bg.wasm` 141,183,072 B、`assets.pak` 210,534,461 B |
| `tools/rust_web_title.sh work/rust-web-main-web work/rust-web-title-main-web --persist` | 通過。桌面參考的無畫面驅動端與 Bevy 外殼 710 幀相同；瀏覽器約 4 秒開始播開場，按鍵略過後約 50 秒到標題選單；1280x800 標題截圖與桌面參考 0 個像素不同；`AudioContext` 為 running、`currentTime` 前進、取樣峰值 0.891；設定檔 121 位元組寫進 `localStorage`，重新載入後讀回相同位元組；console 32 則，沒有錯誤，警告是第一次輸入前的 `AudioContext` 政策與 SwiftShader 不支援的 Bevy 外掛 |

**工作樹驗證**：2026-12-05，工作樹 `work/wt-web`（`ac5a1b9f` 之上），建置目錄 `target-wt-web`，收據在 `work/rust-web-wt-web/`。

| 命令 | 結果 |
|---|---|
| `cargo fmt --all --check` | 通過 |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`（桌面） | 通過 |
| `cargo clippy --offline --locked --target wasm32-unknown-unknown -p fd2-app -- -D warnings` | 通過 |
| `tools/rust_formats_test.sh` | fmt、clippy、`cargo test`：438 passed，0 failed（含新增 14 項 `vfs` 測試） |
| `tools/rust_rules_test.sh` | 656 passed，0 failed |
| `tools/rust_campaign_test.sh` | 530 passed，0 failed |
| `tools/rust_game_test.sh` | fmt、clippy、`cargo test`：1130 passed、0 failed、61 ignored（基線 1130 passed、61 ignored） |
| `cargo test --offline --locked -p fd2-app`（原版輸入唯讀掛載） | 51 passed、0 failed、1 ignored |
| `tools/rust_r6_facility.sh` | 39 passed（基線 39） |
| `tools/rust_parity_all.sh work/rust-parity-all-wt-web` | 30 章全部 `passed`；`summary.tsv` 第 1、2、3、5 欄與基線 `rust-parity-all-0abad3d5` 逐行相同 |
| `tools/rust_r6_theme_window.sh work/r6-window-wt-web`（`7e85f95f` 版腳本，`FD2_WINDOW_KEY_HOLD=1.5`、`FD2_WINDOW_CLICK_HOLD=4`、`FD2_WINDOW_HOVER=6`、`FD2_WINDOW_WAIT_SCALE=3`，對本工作樹的建置） | 六段 PASS：f2、cold、missing、toggle、interface-cold、no-font。fd2 執行檔 SHA-256 `711721c0…39f2`。腳本在工作樹外的 `work/rust-web-wt-web/harness/`（`remake-rs`、`LICENSE`、`work` 是符號連結），所以 `binary.txt` 的 `head` 欄是主工作區的提交，不是本工作樹 |
| `tools/rust_r6_theme_window.sh`（本工作樹 `ac5a1b9f` 版，預設時間） | 不計入驗證。f2、cold、missing 三段 5 次整輪都 PASS；toggle 6 次都失敗，分在 5 種位置（按 Down 後畫面沒變、等 `beat op=dialog` 逾時（2 次）、工具列點擊後設定沒寫入、按 Up 沒生效、標題選單沒抵達），interface-cold 與 no-font 沒跑到。失敗時主機一分鐘平均負載 14 到 33（14 核，同時有其他專案的容器）。`ac5a1b9f` 版的腳本沒有時間旋鈕，也沒有把 `FD2_WINDOW_CLICK_HOLD` 傳進驅動容器；這兩點在 `7e85f95f` 補上 |
| `tools/build_rust_wasm.sh` | 冷建置（4 核）31 分 34 秒；產物 `index.html` 5,712 B、`fd2.js` 121,394 B、`fd2_bg.wasm` 140,930,446 B、`assets.pak` 210,534,461 B（43,309 個檔案）；重跑得到相同的 `fd2_bg.wasm` 與 `assets.pak` SHA-256 |
| `tools/rust_web_title.sh work/rust-web-wt-web/web work/rust-web-wt-web/title --persist` | 通過，見下 |
| `Cargo.lock` | 只多出依賴邊，沒有新增套件或改版本 |

網頁版標題驗證（1280x800，`work/rust-web-wt-web/title/`）：

| 項目 | 結果 |
|---|---|
| 桌面參考 | Bevy 外殼在 Xvfb 跑 `title-menu-1280x800.json`，無畫面驅動端與外殼的 710 個顯示幀雜湊逐幀相同；視窗截圖等於 CPU 畫格的 2 倍最近鄰放大，0 個像素不同 |
| 啟動 | 載入頁面後 5.2 秒進入開場動畫；按空白鍵略過開場，約 62 秒到標題選單（`fd2Progress.phase == "menu"`，遊戲幀 175） |
| 像素比對 | 瀏覽器標題截圖與桌面視窗截圖：1,024,000 個像素 0 個不同，最大通道差 0，沒有遮蔽任何像素 |
| console | 31 則訊息，0 個錯誤與例外，5 則警告，全部是「The AudioContext was not allowed to start」（第一次使用者操作之前的瀏覽器政策） |
| 音訊 | 第一次按鍵後 `AudioContext` 為 `running`（44100 Hz），2 秒內 `currentTime` 前進 1.9 秒，建立 1578 個來源節點（2 秒後 1619），送進瀏覽器的取樣峰值 0.89 |
| 存檔讀檔 | 在標題點工具列「字級」鈕，遊戲寫出 `fd2fs:.local/share/fd2_re/fd2_settings.json`（121 位元組，`font_scale` 1.1）；重新載入頁面（wasm 與資產包整個重來）後經讀取探針讀回，SHA-256 `6dd9a0e8…` 與寫入相同；另探資產包內 `pack/manifest.json`（18,503,126 位元組），SHA-256 與從 `assets.pak` 檔切出的那一段相同 |

網頁版第一關玩家路徑（2026-12-06，`tools/rust_web_battle.sh work/rust-web-battle work/rust-web-battle-check-r3`，主線 `5ffdaa1a` 加上 `fd2Progress` 的 `battle`、`cursor` 兩欄）：

| 項目 | 結果 |
|---|---|
| 瀏覽器 | Xvfb 上的完整 Chromium 141（userAgent 沒有 HeadlessChrome），SwiftShader 軟體繪製，視窗 640x400。`Page.bringToFront` 後 `visibilityState` 是 `visible`、`hasFocus()` 為真；重新載入後仍是 `visible` |
| 開場到標題 | 載入後 4.5 秒開始播開場，按 Esc 略過，37 秒到標題選單（遊戲幀 194） |
| 序章到第一關 | 按 Enter 選 START，序章全程按 Enter，1,568 秒後 `battle_ch01` 可操作（遊戲幀 9,089，游標 (7,14)）。序章約每秒 5.6 幀；同一份產物前一次執行 826 秒、約每秒 11 幀，兩次的差別沒有查原因 |
| 操作 | 按右鍵，游標 (7,14) 到 (8,14) |
| 存檔 | 按 F5 後頁面沒有重新整理（遊戲攔下瀏覽器的 F5），`localStorage` 出現 `fd2fs:.local/share/fd2_re/fd2_save.json`，134,777 位元組，節點 `battle_ch01`，戰場快照版本 1、游標 (8,14) |
| 讀回 | 先換到 `about:blank` 再重新載入，Esc 略過開場，標題按下、Enter 進選槽畫面，Enter 讀第 1 槽。回到 `battle_ch01` 可操作，游標 (8,14)；讀取探針經虛擬檔案系統讀到的存檔與 F5 寫入的 SHA-256 相同 |
| 畫面 | 存檔前與讀回後兩張截圖單位位置、游標格與地形資訊相同；12,592 個像素不同，是單位待機動畫的畫格與讀回後底部的「已讀檔（槽位 1：battle_ch01）」訊息。屬相近狀態，不是逐像素比較 |
| 輸入與 console | 共按鍵 2,523 次（Enter 2,480、Esc 40、右、下、F5 各 1）；console 75 則、0 個未處理例外，錯誤是三次 `favicon.ico` 的 404，警告是第一次按鍵前 BGM 不能播放的 `AudioContext` 政策（46 則）。本項不檢查音訊，音訊見上方標題驗證 |

這條路徑只有一般鍵盤輸入，沒有除錯捷徑或改檔；仍是 SwiftShader 下的 RUNTIME-E1，不是一般玩家在實體瀏覽器的驗收。

受版控的紀錄是 `docs/data/ui-traces/wasm-browser-player-path-e1.json`（`tools/rust_web_battle_trace.py` 由收據目錄產生），檢查是 `tools/test_wasm_browser_player_path_receipt.py`（`python3 -I` 直接執行）。

#### 仍未完成

- 在有 GPU 的瀏覽器上量幀率；目前只在 SwiftShader 軟體繪製下驗證。
- 第一關之後在瀏覽器遊玩（戰鬥結束、城鎮、存檔槽的其他用法）沒有驗證；目前驗證到標題選單、設定檔存讀，以及第一關的快速存檔與標題讀檔。
- 手機與觸控、全螢幕、手把在瀏覽器的行為沒有驗證。
- `PORTING.json` 的 `excluded_go_files` 沒有重產（`web-porting-json`）。

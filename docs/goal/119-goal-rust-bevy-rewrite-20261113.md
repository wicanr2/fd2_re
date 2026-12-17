# 以 Rust／Bevy 改寫重製引擎

## 定案（使用者 2026-11-13）

| 項目 | 決定 |
|---|---|
| 推進方式 | 凍結 Go 版，直接改寫 |
| 繪圖與平台層 | Bevy |
| 動機 | 與 dosgolem-rust 統一工具鏈；長期維護與擴充引擎；處理 Windows 閃爍、效能與當機；網頁與手機版 |
| 本輪產出 | 計畫書，加上第一個可驗證切片 |

## 定案（使用者 2026-12-06）

| 項目 | 決定 |
|---|---|
| CI | `.github/workflows/` 改建 Rust 版。Windows、macOS 留在 GitHub 的原生機器（`windows-2022`、`macos-15`）建置並原生自檢；Linux 與網頁版在 `ubuntu-24.04` 用 Docker。CI 不放 Apple SDK。 |
| Linux glibc 下限 | 支援 Debian 12 與 Ubuntu 22.04：AppImage 連同內附共享庫的需求不超過 glibc 2.35。 |
| R8 切換時機 | 等 GPU／音訊、HD 畫面與 Windows 實機的人工驗收之後才切換。在那之前不宣稱 Rust 版可玩，tag 觸發的發行只建成預先發行。 |

## Go 版凍結的意思

- 凍結點是 `v.1.1.11-20261113`，來源提交 `5186e022`；之後 `remake/` 不再新增遊戲功能，也不再發新版。
- Go 原始碼與測試完整保留在 `remake/`，切換後也不刪除；Rust 程式另放 `remake-rs/`，兩者並存。
- 凍結的 Go 版改當「可執行規格」。它的行為已累積大量原版對拍證據，Rust 版逐模組和它比對輸出。
- 允許的例外只有一種：在 `remake/cmd/` 下新增只輸出黃金資料的工具，不改任何遊戲行為。
- 玩家回報的 Go 版缺陷（#303～#305）不在 Go 修，改列為 Rust 版的驗收項目。真的需要緊急修 Go，另外徵得使用者同意。
- 2026-11-14 使用者同意的例外：玩家回報的指令經驗（提交 `1892614b`）與第一次 F2／F11 卡死（`ea7ef639`）在 Go 修正，發 `v.1.1.12-20261114` 修正版。兩項修正同時列為 Rust 版的驗收項目；後續相關缺口見 #315～#318。2026-12-07 補查原版 `0x18D8C` 的 `0x19029..0x19045`，指令經驗發放前還要除以施術者有效等級，`1892614b` 沒有做；Go 不修，只在 Rust 修正，所以兩版的指令經驗不同（見 `remake-rs/crates/fd2-rules/PORTING.md`「指令經驗除以行動者等級」）。同日使用者決定 Rust 另加能力設定「敵方施法／道具得經驗」（#315），預設關，關閉時與原版及 Go 相同（見同檔「敵方施法／道具得經驗設定」）。
- 2026-11-15 使用者同意的例外：F2／F11 切到 HD 與 HD 設定啟動太慢（#317、#318）在 Go 修正（戰鬥 HD 畫格延後解碼、分組並行載入、啟動改背景載入，提交 `a399da4a`），發 `v.1.1.13-20261115`。R6 的 HD 主題載入照這一版的 Go 行為移植。
- 2026-11-15 使用者再同意一次例外：HD 美術下每句對白期間整張地圖與地圖人物變回原版（玩家回報，v.1.1.11 起就有）。改為 HD 美術時只疊對白實際寫入的像素（提交 `ce192d22`），發 `v.1.1.14-20261115`。R6 的 HD 對白照這一版的 Go 行為移植。
- 2026-11-16 使用者同意第四次例外：遊戲內滑鼠（對應成按鍵：指向移游標與選取列、左鍵 Enter、右鍵 Esc、滾輪上下）、手把（十字鍵／左搖桿方向、A Enter、B Esc、X Space、Start 開設定）與 F12「手把與自訂按鍵」設定面板（介面參考 mm3，設定存 `controls-settings.json`；除錯 HUD 改 Ctrl+F12），提交 `7c710b34`，發 `v.1.1.15-20261116`。Rust 版照這一版的 Go 行為移植（`fd2-app` 的輸入對應層已預留）。
- 原版 `FD2.EXE` 仍是最終判準，dosgolem 對拍、E0／E1／E2 證據分級與「RE → 規格 → 實作」閘門全部照舊。Go 版只是較便宜的中間對照，不能取代原版證據。

## 規模

Go 版正式程式約 13.7 萬行，測試約 15 萬行（2026-11-13 以 `wc -l` 量測）。

| 層 | Go 套件 | 正式程式行數 | 是否依賴 Ebiten |
|---|---|---|---|
| 原版格式 | `fdicon` `fdsave` `afm` `fdtxt` `fdother` `dato` `figani` | 約 1.3 萬 | 否 |
| 規則核心 | `battle` | 20931 | 否 |
| 戰役與內容 | `campaign` `indexedmap` `battlepresent` `ending` `editorcanonical` `localization` `musiccatalog` | 約 2.4 萬 | 否 |
| 遊戲程式 | `cmd/fd2`（255 檔：`native_*` 105、`modern_*` 107、`player_*` 12 等） | 77697 | 是 |
| 工具 | `cmd/fd2-asset-import` 與各 oracle 工具 | 約 0.5 萬 | 部分 |

`internal/` 的相依方向是單向的：格式層 → `battle` → 戰役與內容層，沒有任何套件依賴 Ebiten。這是改寫能逐層推進的前提。

## 架構

新程式放在 `remake-rs/`，是一個 Cargo workspace，和 `remake/` 並存。`remake/assets/` 的劇本、語系、HD 清冊與存檔格式沿用不改，Rust 版直接讀同一份資料與玩家既有存檔。

| crate | 職責 | 對應 Go | 依賴 Bevy |
|---|---|---|---|
| `fd2-formats` | 原版檔案格式：存檔 ABI、字表、圖格、動畫、頭像 | 格式層七個套件 | 否 |
| `fd2-rules` | 戰鬥、AI、事件、經驗、商店等決定性規則 | `battle` | 否 |
| `fd2-campaign` | 劇本節點圖、戰役流程、結局、編輯器資料、語系、音樂清冊 | 戰役與內容層 | 否 |
| `fd2-game` | 遊戲狀態機：標題、劇情、戰場操作、城鎮、整備、存讀檔 | `cmd/fd2` 的流程部分 | 否 |
| `fd2-app` | Bevy 外殼：視窗、繪圖、輸入、音訊、HD 主題、工具列 | `cmd/fd2` 的畫面與平台部分 | 是 |
| `fd2-tools` | 素材匯入、黃金資料比對、oracle 橋接 | `cmd/fd2-*` 工具 | 否 |

設計原則：

- **遊戲邏輯不放進 ECS。** `fd2-game` 以下都是一般 Rust 型別與純函式，給定狀態、輸入與亂數種子就有固定結果。Bevy 只負責把狀態畫出來、收輸入、放聲音。這樣規則可以在沒有 GPU 的容器裡測試，也能讓 dosgolem-rust 直接引用。
- **固定邏輯幀。** 原版行為以 tick 計時，`fd2-game` 用固定步長推進；畫面幀率與邏輯幀分開。Go 版「Draw 在沒有 Update 時也會被呼叫」的時序問題在設計上就不存在。
- **介面窄、內部深。** 每個 crate 只公開少數型別與函式；原始位址、偏移與證據等級寫在程式註解與 `docs/data/`，不靠命名承載。
- **失敗即關閉照舊。** 未知行為回傳錯誤或拒絕操作，不猜測。

## 驗證策略

每個移植單位都要同時通過三層：

| 層 | 內容 | 能證明什麼 |
|---|---|---|
| 1. 移植單元測試 | Go 的 `_test.go` 逐條改寫成 Rust 測試，期望值不改 | Rust 版重現 Go 版已知的邊界與拒收行為 |
| 2. Go 黃金差分 | 凍結的 Go 版輸出黃金 JSON（固定輸入、隨機輸入、真實原版檔），Rust 版逐欄比對 | 兩版在大量輸入下行為相同 |
| 3. 原版 oracle | 既有 dosgolem 收據與章節對拍照舊執行 | 和原版一致；只有這一層能升格 E2 |

黃金差分的隨機輸入以固定種子產生，種子與輸入雜湊寫進收據。第 1、2 層只證明 Rust 版和 Go 版一致，不能單獨宣稱忠於原版。

## 工具鏈

| 項目 | 選擇 |
|---|---|
| Rust | 1.99.1、edition 2024，和 dosgolem-rust 相同 |
| 映像 | `tools/docker/fd2-rust.Dockerfile`；所有建置與測試在 Docker 內執行，`CARGO_HOME` 與 `target/` 放在 `work/rust-build/` |
| Bevy | 版本由 `Cargo.lock` 鎖定；升級另開工單，不隨手更新 |
| Windows | `x86_64-pc-windows-gnu`（mingw-w64），沿用本機 Wine＋Xvfb 自檢 |
| macOS | osxcross（SDK 15.5），沿用 `remake/packaging/Dockerfile.osxcross` 的工具鏈，只做靜態檢查 |
| Linux | AppImage，沿用既有打包流程 |
| 網頁、手機 | wasm32 與 Android／iOS 在 R7 才處理，R0 只確認 Bevy 能建 wasm |

## 階段

| 階段 | 內容 | 完成條件 |
|---|---|---|
| R0 基礎 | workspace、Docker 映像、黃金差分框架、Bevy 最小視窗 | 映像可重建；`cargo test` 通過；Bevy 視窗在 Xvfb 下產出截圖；確認 CJK 字型（含 TTC）與 OGG 播放可行 |
| R1 格式層 | `fd2-formats` 移植七個格式套件 | 三層驗證通過；對 `org_game` 原版檔的解碼結果與 Go 黃金資料逐位元相同 |
| R2 規則核心 | `fd2-rules` 移植 `battle` | 三層驗證通過；Go 的戰鬥決定性測試以相同種子產生相同結果 |
| R3 戰役與內容 | `fd2-campaign` | 讀入全部 `remake/assets` 劇本與語系，與 Go 黃金資料相同 |
| R4 遊戲狀態機 | `fd2-game`：無畫面跑完標題、劇情、第一章戰鬥、城鎮、存讀檔 | 第一章受控流程的狀態軌跡與 Go 黃金軌跡相同；能讀 Go 版的存檔 |
| R5 Bevy 外殼（原版美術） | `fd2-app`：原版像素繪圖、對話框、選單、音訊、輸入 | 開場與第一章畫面和 Go 版同狀態截圖逐像素一致 |
| R6 HD1 與工具列 | HD 主題、工具列設定、畫質與速度 | HD1 清冊全部素材可載入；切換與設定保存相容 |
| R7 平台 | Windows、macOS、Linux、網頁、手機打包 | 三平台完整包可組裝；Windows 實機驗收 #303～#305 |
| R8 切換 | 每章先依該章重播的覆蓋率補移植第一章以外的流程程式，再跑 30 章受控流程對拍、正式發行 | 依 `111` 的章收據規則重跑；通過後 Rust 版成為正式主線，Go 版封存 |

各階段工單：R0 [#306](https://github.com/wicanr2/fd2_re/issues/306)、R1 [#307](https://github.com/wicanr2/fd2_re/issues/307)、R2 [#308](https://github.com/wicanr2/fd2_re/issues/308)、R3 [#309](https://github.com/wicanr2/fd2_re/issues/309)、R4 [#310](https://github.com/wicanr2/fd2_re/issues/310)、R5 [#311](https://github.com/wicanr2/fd2_re/issues/311)、R6 [#312](https://github.com/wicanr2/fd2_re/issues/312)、R7 [#313](https://github.com/wicanr2/fd2_re/issues/313)、R8 [#314](https://github.com/wicanr2/fd2_re/issues/314)。R0～R4 各階段收尾時，在下方「進度」加一個標題寫明該階段已完成的小節（格式見 R0），工單的機器檢查以這個標題判定；其他段落不要寫出那個字串，以免誤判。

R4 的流程與畫面拆分計畫見 [120](120-goal-rust-r4-game-state-split-20261114.md)。R5 的原版美術外殼計畫（CPU 合成、之後加 GPU 加速模式）見 [121](121-goal-rust-r5-original-art-shell-20261115.md)。

R1 到 R3 彼此有相依但可以按 crate 平行；R4 之後必須依序。每個階段完成時更新 `56` 與 `58`，切換前 Go 版的發行包維持可用。

## 風險

| 風險 | 處理 |
|---|---|
| Bevy 版本更新頻繁、API 變動大 | 鎖定版本；Bevy 只在 `fd2-app`，換版時只動這一層 |
| Bevy 編譯時間長、執行檔大 | 開發用動態連結與增量編譯；發行用 release profile 並量測大小 |
| 中文字型：Bevy 是否能直接讀 TTC | R0 驗證；不行就在匯入時把 TTC 拆成 TTF |
| 逐像素一致：GPU 取樣與 Ebiten 不同 | 原版模式以整數倍放大、最近鄰取樣；R5 用同狀態截圖逐像素驗收 |
| Windows 閃爍的根因仍未知（#305） | 換引擎不保證消失；R7 以實機錄影驗收，不以換 Bevy 當作修好 |
| 改寫期間沒有新版 | Go 版 v.1.1.11 維持可玩；改寫進度只以通過驗收的階段計算 |

## 本輪工作（R0 起步與 R1 第一個切片）

1. 建 `remake-rs/` workspace 與 `fd2-rust` 映像。
2. `fd2-formats` 先移植 `fdsave`（存檔 ABI，813 行，無其他相依），三層驗證中的前兩層：
   - `save_test.go` 與 `keyboard_buffer_test.go` 逐條移植。
   - 新增 Go 黃金匯出工具，對固定與隨機輸入輸出解碼結果，Rust 測試逐欄比對。
3. Bevy 最小視窗與 CJK 字型、OGG 的可行性驗證留到下一輪，結果寫回本文件。

## 進度

### 人工驗收用預先發行 v.2.0.0-20261209（2026-12-09）

使用者 2026-12-09 決定：Rust 版重新打包本機完整版，定位是人工驗收用的預先發行，版號 `v.2.0.0-20261209`；推廣片照 v.1.1.10 的分鏡以 Rust 版重錄全片。R8 仍等人工驗收後才切換。發行說明見 [`docs/releases/v.2.0.0-20261209.md`](../releases/v.2.0.0-20261209.md)。

- 三平台引擎由 `d290a04a` 以 `remake-rs/packaging/build-local-release.sh` 在本機 Docker 建置；完整版以 `tools/build_fd2_full_local.py --engine rust` 組裝，含 HD1 私人主題包。這個提交沒有跑原生 CI。
- 推廣片錄影程式 `remake-rs/crates/fd2-app/src/bin/fd2_record.rs` 不開視窗，以固定 60 格每秒推進遊戲，在 CPU 上照外殼的圖層合成畫面並寫出音效音軌，輸入由 `tools/fd2_rust_promo_recorder.py` 照一般玩家操作送出；切換美術與介面一律點工具列。
- 天空之鑰幕的來源是 `native_ch20_sky_key_test.rs` 的 `promo_chapter21_sky_key_source`（只在設定 `FD2_PROMO_SKY_KEY_SOURCE_OUT` 時執行）建出的第 21 戰快照存檔，是建構進度：前六格放入六件材料，敵軍只留一名，HP 1、防禦 0、迴避 −100，並移到我方旁的空出擊格。錄影器照一般操作打倒它，之後的勝負判定、戰後對白、材料配對與演出都走正式流程。
- 鐵諾的特技幕在演出結束後停在 #320（轉職後的鐵諾是說話者 34，沒有 HD 頭像），錄影只取停住之前的畫面，收據記為 `PASS-TRUNCATED`。

### R7 CI 改建 Rust 版與 Linux glibc 2.35（2026-12-06）

依本檔「定案（使用者 2026-12-06）」。各流程的步驟見 `docs/knowledge-base/41-packaging.md`「Rust 版 CI 與 Linux glibc 下限」。

**CI**
- `build-linux.yml`、`build-wasm.yml` 在 `ubuntu-24.04` 建鎖版映像。`remake-rs/packaging/cargo-fetch.sh` 抓 crate，是唯一開網路的步驟；之後的編譯、組包與自檢都在 `--network none` 的容器內。
- `build-windows.yml` 在 `windows-2022`、`build-macos.yml` 在 `macos-15` 原生建置。`native-windows.ps1`、`native-macos.sh` 的目標、連結參數與反例清單照本機的 `inner-windows.sh`、`inner-macos.sh`，自檢改在原生系統執行，收據 `builder` 是 `github-actions`、狀態 `passed`。
- `release.yml` 改用 `remake-rs/packaging/release.py collect`，只收原生自檢通過的收據。加上手動觸發，只跑三平台建置與彙整；publish 仍只在 tag 上執行，R8 切換前建成預先發行。
- `CARGO_TARGET_DIR` 放在 runner 暫存目錄：`remake-rs/target` 沒有被 `.gitignore` 排除，放在儲存庫內會讓收據的 `source_dirty` 成立。

**Linux glibc 下限**
- `fd2-rust-appimage:1.99.1-r2` 多一個 Debian 12 階段，取 `libudev1` 252.39-1~deb12u2 的 `libudev.so.1`（需要 2.34，不連結 libcap）。AppImage 內附共享庫剩 libffi 與這個 libudev。
- linuxdeploy 會把內附庫的 RUNPATH 改成 `$ORIGIN`，檔案雜湊因此改變。`release.py system-licenses` 先核對映像內原檔的 SHA-256 等於 manifest，再以 GNU build ID 認出 AppDir 那一份，授權文字附 Debian 12 那個版本的。
- 封包 README 改寫 glibc 2.35 以上（Ubuntu 22.04、Debian 12 或更新版本）。glibc 2.39 以前的系統啟動時，載入器會為 Rust std 以弱符號引用的 `pidfd_spawnp` 等函式印一行 `weak version GLIBC_2.39 not found`，README 一併說明。Ubuntu 22.04 容器內實測一般啟動：父程序照常以 `Command` 重新啟動自己（警告印兩次，父子各一），子程序跑到 Bevy 建立事件迴圈，因容器沒有顯示器而停止。
- `remake-rs/packaging/check-glibc-floor.sh` 在 Debian 12 與 Ubuntu 22.04 的官方映像（只加 `libasound2`、`libwayland-client0`）上跑 AppImage 自檢，`build-linux.yml` 也跑這一步。

**驗證**
- 本機在 `e4810f2d` 乾淨重建 Linux 包，收據 `source_dirty` 是 false。執行檔與內附共享庫的非弱需求都是 GLIBC_2.35，與 README 相同；內附庫為 libffi8 與 Debian 12 的 libudev1，`system-libraries.json` 記原檔 SHA-256 與 build ID。Xvfb 下自檢通過，三個反例以 1 結束。
- 同一個 AppImage 在 Debian 12（glibc 2.36）與 Ubuntu 22.04（glibc 2.35）自檢通過，底層映像 digest 記在紀錄裡。收據 `work/r7-linux-glibc235-e4810f2d`。
- CI（各流程手動觸發）：
  - Linux run 47638860329（`bb8ba06e`，14 分）：非弱需求 2.35，自檢與三個反例照預期，Debian 12、Ubuntu 22.04 自檢通過，收據 `source_dirty` false、狀態 `passed`。
  - Windows：release run 47638490666 的 Windows 工作（`e4810f2d`，冷編譯 23 分）在原生 Windows 自檢通過，三個反例以 1 結束，沒有動態連結 mingw 執行期 DLL。C 執行期與本機 Docker 版不同：CI 版經 `api-ms-win-crt-*` 連 UCRT，本機 mingw 版連 `msvcrt.dll`，Windows 10 以上兩者都有。
  - macOS run 47638863071（`bb8ba06e`，兩個架構各編 15 分）：靜態檢查與 `inner-macos.sh` 相同（SDK 15.5、`minos` 11.0、arm64 有簽章段、只連系統庫）。原生自檢 arm64 通過，x86_64 切片經 Rosetta 也通過，三個反例以 1 結束。這是 Rust 版第一次在 macOS 上執行。
  - 網頁版 run 47638866143（`bb8ba06e`，13 分）：`fd2_bg.wasm`、`fd2.js`、`index.html` 的 SHA-256 與本機主線建置（`f9ca1826`，`fd2_bg.wasm` 為 `4fbf783d909a9512…`，本機 `BUILD.json` 留在 `work/rust-web-title-main-web/BUILD-rust-web-main-web.json`）相同；字型雜湊相符。資產包沒有分離素材，產物停在缺素材的阻擋畫面。
- 完整 release run 47641915537（`34bd7b26`，手動觸發）：三平台建置與 `collect` 全部通過，publish 依設計略過。`VALIDATION.json` 的三份收據都是 `passed`、`github-actions`、原生自檢、`source_dirty` false；`SHA256SUMS.json` 記三包大小與雜湊。收據與自檢紀錄存本機 `work/r7-ci-release-34bd7b26`（不含封包本身）。
- 第一次 release run 的 Linux 與 macOS 失敗在腳本本身，修正見 `344711e6`、`bb8ba06e`，教訓 `ci-macos-bash32-brace-before-cjk`、`ci-fresh-checkout-no-work-dir`。

### R7 網頁版：虛擬檔案系統與標題選單（RUNTIME-E1，2026-12-06）

使用者 2026-12-05 定案：網頁版的檔案讀寫全部改走虛擬檔案系統。Rust 版現在可以建成 `wasm32-unknown-unknown`，在瀏覽器啟動到標題選單。設計、已知差異與驗證細節見 `remake-rs/crates/fd2-game/PORTING.md`「R7 網頁版：虛擬檔案系統」。

- 檔案：正式程式碼的讀寫走 `fd2_formats::vfs`。桌面直接重新匯出 `std::fs`；wasm32 從資產包讀，寫入進可寫層並同步存進 `localStorage`，鍵名與 base64 格式與 Go 網頁版（`remake/web/index.html`）相同，同一個瀏覽器來源的存檔互通。
- 時間與行程編號走 `fd2_formats::platform`，wasm32 用 `web-time`。
- HD 主題的延後載入依 [61](../knowledge-base/61-modern-theme-runtime-spec.md#rust-hd1-載入與邏輯截圖ready) 分幀執行。每個顯示幀最多處理一組，組內解碼、開場按需解碼仍同步。一般網頁包只含清冊，另選本機 HD 包才啟動。
- 工具：`tools/build_rust_wasm.sh`（映像 `fd2-rust-web:1.99.1-r1`）建 wasm、跑 wasm-bindgen、打資產包；`tools/rust_web_title.sh` 用 headless Chromium 檢查標題選單、音訊與存讀檔；`tools/rust_web_battle.sh` 在 Xvfb 上開完整 Chromium，從開場走到第一關、存檔、重新載入並讀回。

**驗證**
主線 `f9ca1826`：三個 crate 與 fd2-game 測試、設施、30 章重播、截圖比對與視窗測試都與 `04fe80aa` 相同。網頁版（SwiftShader 軟體繪製）：

| 項目 | 結果 |
|---|---|
| 標題選單 | 1280x800 截圖與桌面外殼的視窗截圖 0 個像素不同 |
| 時間 | 約 4 秒開始播開場，按鍵略過後約 50 秒到標題選單 |
| 音訊 | `AudioContext` 為 running、`currentTime` 前進、送進瀏覽器的取樣峰值 0.891；沒有人耳聽過 |
| 存讀檔 | 工具列「字級」寫出的設定檔（121 位元組）進 `localStorage`，重新載入頁面後讀回相同位元組 |
| console | 32 則，沒有錯誤 |

**第一關玩家路徑（2026-12-06）**

`fd2Progress` 多兩欄：`battle` 是 Go `battleSnapshotBlocker()` 的回傳值，空字串代表戰鬥中可操作；`cursor` 是地圖游標格。`tools/rust_web_battle.sh work/rust-web-battle work/rust-web-battle-check-r3`（主線 `5ffdaa1a` 加上這兩欄）在 Xvfb 上的完整 Chromium 141、視窗 640x400 執行，全程只送一般鍵盤輸入：

| 項目 | 結果 |
|---|---|
| 前景 | `Page.bringToFront` 後 `visibilityState` 是 `visible`、`hasFocus()` 為真，userAgent 沒有 HeadlessChrome |
| 到第一關 | Esc 略過開場，37 秒到標題；START 後序章按 Enter，1,568 秒後 `battle_ch01` 可操作（遊戲幀 9,089）。前一次執行同一段 826 秒，兩次的速度差沒有查原因 |
| 操作與存檔 | 右鍵把游標從 (7,14) 移到 (8,14)；F5 沒有觸發瀏覽器的重新整理，存檔 134,777 位元組進 `localStorage`，節點 `battle_ch01`，戰場快照游標 (8,14) |
| 讀回 | 重新載入頁面，標題 LOAD 讀第 1 槽，回到 `battle_ch01` 可操作、游標 (8,14)；經虛擬檔案系統讀到的存檔與寫入的 SHA-256 相同 |
| 畫面 | 存檔前與讀回後單位位置、游標與地形資訊相同；不同的 12,592 個像素是單位待機動畫的畫格與「已讀檔」訊息，屬相近狀態 |
| console | 75 則，0 個未處理例外；錯誤只有 `favicon.ico` 的 404，警告是第一次按鍵前的 `AudioContext` 政策 |

細節與按鍵統計見 `remake-rs/crates/fd2-game/PORTING.md`「網頁版第一關玩家路徑」。

使用者 2026-12-06 決定以這份收據關閉 worklist #7（`wasm-web-release`）。`tools/rust_web_battle_trace.py` 把收據整理成 `docs/data/ui-traces/wasm-browser-player-path-e1.json`（輸入、節點與遊戲幀、console、`localStorage` 前後值、截圖 SHA-256；截圖含原版美術，只留本機），`tools/test_wasm_browser_player_path_receipt.py` 核對前景、非 headless、只有一般按鍵、存檔與讀回是同一份。

**未完成**
- 有 GPU 的瀏覽器沒有量幀率。軟體繪製下 1280x800 約每秒 1.5 個遊戲幀，只能證明流程。
- 驗證到標題選單、設定檔存讀，以及第一關的快速存檔與標題讀檔；第一關之後的戰鬥、城鎮與存檔槽其他用法沒有在瀏覽器跑過。
- 瀏覽器在離線 Chromium 以模擬短按測過工具列。仍欠手機實機、全螢幕與手把驗收。
- 網頁啟動前須讀入基礎包及本機 HD 包。HD 圖檔依索引順序逐檔讀入，清冊雜湊相同且內容相符的檔案共用緩衝區。讀取個別檔案才複製進 WebAssembly。仍需容納基礎包、去重後的 HD 素材與遊戲執行所需記憶體。
- CI 的 `build-wasm.yml` 會建網頁產物（見「R7 CI 改建 Rust 版與 Linux glibc 2.35」），三平台發行包不含網頁版。

#### 本機網頁完整測試包

使用者指定網頁版要提供本機 HD 包才啟動。一般網頁手動選取本機完整包的 `hd.pak`。選檔不會上傳。僅供本機使用的完整包另附 [啟動器](../../tools/rust_web/launcher.go)。

1. 解壓整個資料夾。Windows x86-64 開 `FD2-Web.exe`，Linux x86-64 執行 `./FD2-Web`。保持啟動器視窗開啟。使用者不用另裝開發工具。
2. 啟動器核對遊戲檔和同目錄的 `hd.pak`，只監聽 `127.0.0.1`。預設網址是 `http://127.0.0.1:19895/?local=1`。可用 `-hd 路徑` 指定相同版本的包。用 `-no-browser` 可手動開啟網址。
3. 美術經工具列 HD 切換。設定和存檔留在該瀏覽器的本機儲存空間。若用 `-port` 改連接埠，瀏覽器會另建儲存空間。結束時在啟動器按 Ctrl+C。

`v.2.0.2-20261217` 起，本機啟動器驗完整包後以 HTTP Range 按檔供應 HD 資料。瀏覽器留存基礎包與索引，HD 資料快取上限為 64 MiB。啟動後若包的長度或修改時間改變，啟動器會拒絕後續讀取。手動選檔仍逐檔驗證，將不同內容留在記憶體。驗證本機路徑時，給 `tools/test_local_web.sh` 加上 `--require-ranges`，手動選檔則用 `--manual --require-stream-compare`。

建置使用 [build_local_web.sh](../../tools/build_local_web.sh)，從專案根目錄執行。先準備 R7 的 `fd2-rust-web:1.99.1-r1`、離線 Cargo 快取、`work/rust-build/target-r7-web`、`golang:1.24-bookworm`、`python:3.13-slim` 及既有版本的 `full-local` 目錄。`OUT` 指向尚未建立的測試目錄。採用已核准私人清冊，桌面引擎不參與執行。

```bash
export FD2_MODERN_THEME_PACK="$PWD/../fd2-assets-private/packs/fd2-modern-handpainted-a"
version="$(<VERSION)"
OUT="dist-all/$version/full-local/FD2-$version-web-full-local"
bash tools/build_local_web.sh "$OUT"
bash tools/test_local_web.sh "$OUT"
bash tools/test_local_web.sh "$OUT" --manual
bash tools/test_local_web.sh "$OUT" --touch
```

[test_local_web.sh](../../tools/test_local_web.sh) 使用離線 Chromium、正式 Linux 啟動器與 [local_check.mjs](../../tools/rust_web/local_check.mjs)。`--manual` 改測手動選檔，`--touch` 以兩次短按操作工具列。測試檢查未選包、選錯檔、跨 2 GiB 素材雜湊、標題和工具列切換。`fd2Pak.payloadBytes` 只計基礎包與唯一 HD 檔案的緩衝區長度。測試包另存自己的雜湊，不取代原三平台封包或發行清單。

**wasm 體積（2026-12-06）**

`fd2_bg.wasm` 的 141 MB 有 65 MB 是 `name` 區段（函式名稱，只用在瀏覽器的 panic 堆疊）。`tools/build_rust_wasm.sh` 改為預設以 wasm-bindgen 的 `--remove-name-section` 拿掉它，`FD2_WEB_KEEP_NAMES=1` 保留；`BUILD.json` 記 `name_section`。

| 版本 | 原始大小 | gzip 後 |
|---|---|---|
| 含 `name` 區段 | 141.2 MB | 22.9 MB |
| 拿掉 `name` 區段（現行） | 75.9 MB | 17.4 MB |
| 再跑 `wasm-opt -O2`（binaryen 120） | 66.0 MB | 17.8 MB |
| 再跑 `wasm-opt -Oz` | 48.1 MB | 17.2 MB |

`wasm-opt` 壓縮後只再少 0.2 MB，卻要多 11～17 分鐘建置與一個工具鏈相依，對執行速度的影響也沒量，所以不採用。拿掉 `name` 區段後重跑 `tools/rust_web_title.sh`（收據 `work/rust-web-title-nonames`）：標題選單與桌面外殼 0 個像素不同，音訊 running、峰值 0.891，設定檔存進 `localStorage` 後重新載入讀回相同位元組，console 32 則。`fd2.js` 與拿掉前相同。

### R6 主題地圖圖集（RUNTIME-E1，2026-12-05）

主線合併後核對清冊的每一個 role 是否都有 Rust 載入器，發現 `map_tileset_set`（33 張戰場各自的 24×24 圖集）沒有。Rust 有 `map_tilesets` 欄位，`load_map` 也讀它，但沒有人寫入，主題切換也不重切圖塊。Go 在現代主題開著、HD 世界圖不採用的畫面用這組圖塊畫地圖，例如法術或道具選單開著、施法中，以及沒有 HD 人物的主題包；這些畫面在 Rust 仍是原版圖塊。其餘 21 個 role 都在 Rust 非測試碼的載入程式裡出現。Go 對照、拒收條件與測試見 `remake-rs/crates/fd2-game/PORTING.md`「R6 主題地圖圖集」。

- 載入：`ModernStoryPortraitSet::load_map_tilesets` 照 Go `modern_story_portrait.go:286` 的拒收條件與順序，任何一張不合格整組不採用。
- 換圖塊：`Game::refresh_theme_map_tiles` 對應 Go `refreshThemeVisuals`（`player_shortcuts.go:284`）的地圖圖塊部分，主題安裝與卸下時呼叫。`PORTING.json` 的 `refreshThemeVisuals` 改為 `ported`。
- 啟動：Go 先設主題再 `loadMap`；Rust 在戰役載入之後才安裝主題，所以安裝後補切一次。
- 新增 5 項測試，其中私人圖包那項另外核對每張地圖用到的圖塊編號都在圖集內（Go 沒有這一項）。

**驗證**
主線（`7e85f95f` 之上），建置目錄 `target-wt-perf`：

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（含 fmt 與 Clippy） | 1172 passed、0 failed、62 ignored（加 4 項，ignored 加私人圖包那 1 項） |
| fd2-app 的 Clippy 與測試 | 通過 |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 40 passed；33 張圖集都載入，每張地圖用到的圖塊都在圖集內 |
| `tools/rust_parity_all.sh`（`work/rust-parity-all-main-tileset`） | 第 1、2、3、5 欄與 `0abad3d5` 相同 |
| `tools/rust_shot_compare.sh`（`work/rust-shot-main-tileset`） | 13 個案例相同，結束碼與 Go 相同 |
| `tools/rust_r6_theme_window.sh`（`work/r6-window-main-tileset`） | 六段 PASS |

重播、截圖比對都用原版美術，只證明原版模式沒變；視窗測試的 F2 段會切到現代美術。

**未完成**
- 現代美術、法術選單開著的地圖畫面沒有在視窗比對 Go。2026-12-06 試過用截圖模式的 `FD2_SHOT_SPELL` 做這個案例，行不通：
  - 原生地圖的戰場單位沒有 `Spells`，兩版的旁車 `spell_open` 都是 false。選單沒開，HD 世界圖照樣採用。當時 Rust 截圖模式拒絕輸出，後續已接入世界圖合成。
  - 同一畫面在原版美術下，指令環停在開環動畫中。要求第 91 幀，Rust 4 次都在 91 擷取、畫面相同；Go 4 次有 2 次延到 94 擷取。Go 在 91 擷取時環少走一步，在 94 擷取的與 Rust 只差 40 個地圖動畫像素。差異來自 Go 連跑兩次 Update 才 Draw，不是 Rust 的邏輯。收據 `work/rust-shot-modern-spell-2`、`work/ring-sweep-1`、`work/ring-sweep-2a`～`2c`，教訓 `shot-compare-no-mid-animation-ring`。
  - 截圖比對腳本沒有加這個案例。

### 主線合併驗證（2026-12-05）

下面三片在主線一起套用（`ac5a1b9f` 之上），整棵樹驗證一次，再分成三個提交。建置目錄 `target-wt-perf`。

| 命令 | 結果 |
|---|---|
| `tools/rust_game_test.sh`（fd2-game，含 fmt 與 Clippy） | 1168 passed、0 failed、61 ignored。截圖模式之後是 1130，效能觀測加 37 項，R7 的 Windows 路徑修正加 1 項 |
| fd2-app 的 Clippy（`-D warnings`）與測試 | 通過；53 passed、0 failed、1 ignored |
| `tools/rust_r6_facility.sh`（私人 HD 圖包） | 39 passed |
| `tools/rust_parity_all.sh`（30 章重播，`work/rust-parity-all-main-combo`） | `summary.tsv` 第 1、2、3、5 欄與 `0abad3d5` 相同 |
| `tools/rust_shot_compare.sh`（`work/rust-shot-main-combo`） | 13 個案例：11 張截圖與 Go 逐像素相同，旁車 JSON 的比對結果都是 same；2 個拒收案例兩邊都以 1 結束。Rust 沒有出現 139 |
| `tools/rust_r6_theme_window.sh`，`FD2_R6_PERFORMANCE=1`（`work/r6-window-main-combo`） | 六段 PASS。主機忙碌，用 `FD2_WINDOW_KEY_HOLD=1.5`、`FD2_WINDOW_CLICK_HOLD=4`、`FD2_WINDOW_HOVER=6`、`FD2_WINDOW_WAIT_SCALE=3` |

### 外殼結束階段的崩潰與卡住（2026-12-05）

截圖模式端對端比對時出現的 139，追到外殼結束階段的競爭。Rust `fd2` 在 `main` 回傳之後偶發 SIGSEGV、卡住或 abort。這條路徑與玩家關閉視窗相同，不限截圖模式。

- 原因：Bevy 的 `PipelineCache` 在 Async Compute 執行緒池非同步編譯渲染管線。那個工作比 `App` 活得久，握著 wgpu `Instance` 的最後參照。主執行緒的 `exit()` 解構共享庫時，它可能還在用 lavapipe 的 LLVM 編譯管線（SIGSEGV），或在自己的執行緒呼叫 `vkDestroyInstance`，與 lavapipe 的結束處理互等（卡住）。
- 修正：`fd2-app/src/shell.rs` 的 `RenderPlugin` 設 `synchronous_pipeline_compilation: true`。管線在渲染世界內同步編譯，`App` 解構時裝置與 `Instance` 在主執行緒釋放。代價是第一次用到某條管線的那一幀要多花編譯時間；Go／Ebiten 沒有非同步編譯，玩家可見行為不變。
- 量測：同一個 `title_menu` 截圖案例，修正前直接執行或以 gdb 附掛共 153 次，16 次失敗（SIGSEGV 9、卡住 6、abort 1）；修正後 60 次全部正常。在 gdb 下執行（關閉 ASLR）20 次沒有重現。
- 量測都在軟體 Vulkan（Mesa lavapipe）上，GPU 驅動下沒有量。

回溯、各執行方式的次數與收據見 `remake-rs/crates/fd2-game/PORTING.md`「外殼結束階段的崩潰與卡住」。教訓登在 `docs/data/fd2-lessons.json` 的 `rust-exit-crash-check-after-main`。

### R7 桌面三平台引擎包（2026-12-05）

照凍結的 Go 版 `remake/packaging/` 寫 Rust 版的打包腳本，全部在 Docker 內建置。由子代理在工作樹 `work/wt-r7` 完成，主迴圈審查後併入。入口是 `remake-rs/packaging/build-local-release.sh [linux] [windows] [macos]`，產物在 `remake-rs/packaging/dist/<版本>/`，不入庫。

| 平台 | 映像 | 作法 | 驗證 |
|---|---|---|---|
| Linux x86_64 | `fd2-rust-appimage:1.99.1-r1` | AppImage；linuxdeploy 帶進 libcap、libffi、libudev，逐一附 Debian 授權文字 | Xvfb 下封包自檢通過；拿掉一項必要資產時以 1 結束 |
| Windows x86_64 | `fd2-rust-mingw:1.99.1-r1` | mingw-w64 交叉建置，GUI 子系統 | Wine 加 Xvfb 自檢通過，反例同上 |
| macOS universal | `fd2-rust-osxcross:1.99.1-sdk15.5-r1` | osxcross 分別編 x86_64 與 arm64，再 `lipo` | 只做靜態檢查：兩個架構、`minos` 11.0、arm64 有簽章段、只連系統庫、Info.plist 與 bundle 結構 |

- 三個包都有 577 個公開資產、`LICENSE`、`FD2-RELEASE.json` 與 `third-party/`。第三方授權由 `cargo metadata` 的相依圖逐 crate 收集，依 SHA-256 去重。
- 收據比 Go 版多記 `engine: rust-bevy`、`rustc` 與 `source_dirty`。工作樹有未提交變更時，`collect` 預設拒收。
- `assemble-local-full.sh` 把引擎包、原版分離素材與 HD 主題組成本機完整版。Linux 版組好後，在 Xvfb 下可以到標題選單（截圖含原版美術，只留本機）。
- 版本字串：`fd2-app` 的 `BUILD_VERSION` 取編譯期的 `FD2_BUILD_VERSION`，沒設就用 `CARGO_PKG_VERSION`，對應 Go 的 `-X main.buildVersion`。自檢訊息、執行紀錄與視窗標題都用它，標題格式照 Go `main.go:13514`。
- Windows 路徑修正：`std::fs::canonicalize` 在 Windows 回傳 `\\?\` 開頭的路徑，接上含 `/` 的相對路徑會得到 os error 123，語系包載不到。`assets.rs` 新增 `strip_verbatim_prefix`，只在 Windows 去掉這個前綴。
- `.gitattributes` 讓 `remake-rs/packaging/*.bat` 以 CRLF 簽出。

**Linux 的 glibc 下限**
- Go 版在 Debian 12 建置（glibc 2.36）。Rust 版在 Debian 13 建置，README 寫需要 glibc 2.38 以上。
- 執行檔本身的非弱版本需求最高是 2.35（`hypotf`）。`pidfd_spawnp` 等 2.39 的符號是 Rust std 以弱符號引用，載入時不要求。內附的 Debian 13 libudev、libcap 需要 2.38。
- `inner-appimage.sh` 用 `readelf -V` 算出執行檔加內附共享庫的非弱需求，高於 README 的數字就建置失敗。
- 使用者 2026-12-06 決定支援 Ubuntu 22.04 與 Debian 12。內附的 libudev 改取 Debian 12 的版本，整包降到 2.35，見「R7 CI 改建 Rust 版與 Linux glibc 2.35」。

**驗證**（工作樹，`af384f85` 之上）
- 三平台冷建置一次完成：Windows 48 分、macOS arm64 55 分、Linux 約 40 分。收據 `work/r7-desktop-wt-r7`（`VALIDATION.json`、`build-local-release.log`、`macos-static-check.log`）。
- 工作樹收據的 `source_dirty` 是 true（當時還沒提交），glibc 欄位也是修正前的 2.39。
- 2026-12-06 在主線 `04fe80aa` 重建三平台：三份收據 `source_dirty` 都是 false，`collect` 不加 `--allow-dirty` 就收下。Linux 與 Windows 自檢 `passed`、反例照預期失敗，macOS `static-verified`。排除弱符號的 glibc 核對端對端通過：執行檔 2.35，加內附共享庫 2.38，與 README 相同。收據 `work/r7-desktop-clean-04fe80aa`（`SHA256SUMS.json`、各平台 smoke 紀錄）。
- `Cargo.lock` 沒有變動。主線驗證見「主線合併驗證」。

**未完成**
- Windows、macOS 的原生執行只有 CI 的封包自檢（見「R7 CI 改建 Rust 版與 Linux glibc 2.35」），實體桌面的輸入與音訊沒有驗（#303～#305）。
- Windows、macOS 沒有簽署，macOS 沒有公證。
- CI：使用者 2026-12-06 決定改建 Rust 版、Windows 與 macOS 保留原生 runner，見「R7 CI 改建 Rust 版與 Linux glibc 2.35」。
- 網頁版見[本機網頁完整測試包](#本機網頁完整測試包)。手機原生入口與存檔目錄見下節。

### R7 手機啟動與觸控

- 手機直接使用正式戰役，略過桌面版用來設定環境變數的子行程。Android 的 `fd2-app/src/lib.rs` 經 Bevy 的 `NativeActivity` 進入外殼，存檔目錄是系統提供的內部資料目錄下的 `fd2_re`。iOS 由 `fd2-app/src/bin/fd2.rs` 啟動，使用 App 容器下的 `Library/Application Support/fd2_re`。兩者都在首次讀設定前初始化。目錄無法建立時停止啟動。
- `fd2-app/src/shell.rs` 在沒有遊戲更新的顯示幀暫存觸控按下位置。手指已離開時只送一次，仍在滑動時保留即時位置。取消或失焦時清除，腳本輸入保持原時序。
- 原生版單指沿用指標命中與確認，工具列與海報保留既有觸控處理。外接滑鼠已按住時優先使用滑鼠。尚未驗收全戰役的純觸控操作。
- 私人完整包另附 `FD2/assets`。Android 放到 App 的外部檔案目錄，iOS 放到 App 的 `Documents`。啟動檢查 `manifest.json`、`music_catalog.json`、`themes/modern/catalog.json` 與 `fonts/cjk.ttc` 存在且非空，通過後才讀遊戲設定。單檔與萬用字元查找都使用這個固定目錄。圖檔仍依原載入流程核對。

#### Android 私人測試包

在專案根目錄建置。選擇尚未存在的輸出名稱。[原生函式庫腳本](../../tools/build_rust_android_lib.sh) 使用 `sf-rust-android:1.99.1-ndk27d-r2`、NDK 27.3.13750724 及離線 Cargo 快取。[組包腳本](../../tools/build_local_mobile.sh) 使用平台 35 和建置工具 36.1.0，檢查 ARM64、16 KiB 區段對齊、啟動符號、APK 簽章和素材雜湊。測試金鑰留在 `work/rust-build/target-android-fd2/local-test.p12`，只供本機除錯，不能用來簽發正式版。

```bash
export FD2_MODERN_THEME_PACK="$PWD/../fd2-assets-private/packs/fd2-modern-handpainted-a"
version="$(<VERSION)"
OUT="dist-all/$version/full-local/FD2-$version-android-arm64-full-local"
bash tools/build_local_mobile.sh "$OUT"
```

使用 Android 8 以上的 ARM64 裝置。以下是測試者在已授權裝置上使用 Android SDK 平台工具的安裝步驟。先安裝，再複製整個 `FD2` 目錄，最後啟動。若已經有同名素材，複製會覆蓋同名檔案。更新時使用同一把測試金鑰，解除安裝會清除 App 資料。

```sh
adb install -r FD2-local-arm64.apk
adb shell mkdir -p /sdcard/Android/data/org.fd2re.local/files
adb push FD2 /sdcard/Android/data/org.fd2re.local/files/
adb shell am start -n org.fd2re.local/android.app.NativeActivity
```

#### iOS 私人測試包

原生入口使用 `fd2-app` 的 `fd2` 執行檔。在 iOS 包裝目標以 [ios-Info.plist](../../remake-rs/packaging/ios-Info.plist) 設定 `INFOPLIST_FILE`，由包裝目標提供執行檔名、套件識別碼和版本。啟用檔案共享和橫向畫面，將相同的 `FD2` 目錄放進 App 的「文件」。目前只有入口與設定範本，仍需要 iPhoneOS SDK、包裝目標、簽章與實機測試。

### R6 開關前：效能觀測、稽核欄位與啟動降級（RUNTIME-E1，2026-12-05）

照 Go 補上 Rust 缺的效能報告、輸入稽核的 HD 欄位，以及沒有 HD 素材時的啟動降級。由子代理在工作樹 `work/wt-perf` 移植，主迴圈對照 Go 審查後併入。Go 對照、測試清單與 KNOWN_DIFFERENCES 見 `remake-rs/crates/fd2-game/PORTING.md`「R6 開關前：效能觀測、稽核欄位與啟動降級」。

- 效能報告：設了 `FD2_PERFORMANCE_REPORT=<路徑>` 時，每秒追加一行 JSON，欄位、型別與順序照 Go `performance_trace.go`。外殼在載入戰役之後開檔（Go `main.go:13529`），開檔或環境變數有誤時以結束碼 1 結束。
- 稽核欄位：輸入稽核與死亡稽核補上 HD 主題、限時對白、指令與戰鬥圖層、HD 世界、面板與系統資訊等欄位，鍵名與順序照 Go 的 `encoding/json`。
- 啟動降級：沒有 HD 素材的主題包照 Go 載入成功，介面預設原版，解除 `startup-hd-assumed`。
- 地形暖機：背景載入完成後，先解碼目前地圖的 HD 地形再切換（Go `warmModernThemeTerrain`）。
- 整備提示底圖改以 `Arc` 共用，每幀不再複製 64000 位元組。
- 審查時照 Go 改了兩處：`FD2_PERFORMANCE_CPU_PROFILE` 只在報告路徑也設了時才拒絕啟動（Go 只在開了報告後才讀它）；報告改在載入戰役之後才開檔。

**與 Go 的差異**（PORTING.md KNOWN_DIFFERENCES，共 13 項）
- `perf-cpu-profile`：Go 用 `runtime/pprof` 剖析，Rust 不新增套件，設了就拒絕啟動。
- `perf-terrain-counters`：地形貼圖計數在 Go 數 GPU 貼圖，Rust 的世界圖在 CPU 合成，兩邊只能比趨勢。
- `perf-graphics-library`：軟體繪製下讀不到轉接器，寫 `Unknown`。

**未完成**
- HD 介面下的地圖、戰鬥、對白、設施與整備沒有在視窗逐章操作，只有單元測試與 `real_art_*`。
- 整備畫面當時每幀 20 到 26 ms。後續已移除 HD 字型切換時的圖庫複製，量測條件與結果見 WORKLOG「HD1 載入、截圖與整備」。
- GPU 上的效能報告沒有量；軟體繪製下場景只有 `world-or-ui`。
- 沒有 HD 素材的主題包只用合成的最小圖包測試。
- 視窗測試受主機負載影響：一分鐘平均負載 20 到 55 時，要加大 `FD2_WINDOW_*` 的等候旋鈕才會通過。
- 背景載入沒有 Go 的進度數字（`modernThemeLoadProgressMessage`）。

### fd2-tools 截圖模式（#329，RUNTIME-E1，2026-12-05）

照 Go 移植 `FD2_SHOT` 系列，fd2-game 正式路徑的截圖模式 `todo!` 全部移除，`PORTING.json` 35 個 Go 函式改 `ported`。由 sonnet 子代理在工作樹 `work/wt-shot` 移植，主迴圈對照 Go `main.go:10214`（`captureShot`）與 `:12044`～`12140`（載入前置）審查後併入。Go 對照與測試清單見 `PORTING.md`「fd2-tools 截圖模式」。

- 存圖：`capture_shot` 照 Go 先擋 `load_err`，再寫 `FD2_SHOT_STATE` 旁車 JSON，最後存 PNG。
- 截圖狀態：`Update` 在 `FD2_SHOT_FRAME` 前一幀依環境變數設定教會、城鎮、商店 11 種、指令環、指令、法術與攻擊演出的固定狀態，狀態不合法時遊戲以錯誤結束、不存圖。
- 載入前置：標題選單、讀檔槽、晚期整備、教會轉職名冊、前置戰場（含回合與陣亡組）、截圖隊伍、序章快轉。

**驗證**
- 主線套用後：fd2-game 1130 項通過（新增 48 項，其中 41 項移植自 Go），fmt、fd2-game 與 fd2-app Clippy 通過。
- 30 章重播在工作樹跑（`work/rust-parity-all-wt-shot`），與 `0abad3d5` 相同。
- `tools/rust_shot_compare.sh` 以同一組環境變數分別跑 Rust 與凍結的 Go 版（原版介面、固定時鐘 `FD2_SHOT_DETERMINISTIC=1`）：標題選單、讀檔槽、城鎮、教會、商店 5 種、序章快轉後的戰場、戰場指令環共 11 張 640×400 截圖逐像素相同，沒有遮蔽像素。旁車 JSON 10 份逐欄相同；指令環那份只差 `frame`（Go 91、Rust 90），同一案例 Go 兩次執行分別得 5 與 3，是 Go 的 Update 次數不固定。兩個拒收案例兩邊都不存圖、都以 1 結束。收據 `work/rust-shot-wt-shot-3`。

**與 Go 的差異**
- HD 地圖與戰鬥截圖已依 [61 的載入與截圖規格](../knowledge-base/61-modern-theme-runtime-spec.md#rust-hd1-載入與邏輯截圖ready)支援三段畫質。Rust 在 CPU 上取樣，尚未比對 Go 的 GPU 捨入差異。
- 序章快轉開始時虛擬時鐘若是零值，先設成 `VIRTUAL_CLOCK_ORIGIN`（Go 讀的 `time.Now()` 不會是零）。

端對端第 3 次有 2 個 Rust 案例存完圖後在結束階段以 SIGSEGV（139）結束，圖片與旁車完整。原因與修正見「外殼結束階段的崩潰與卡住」。

### R6 開關前：打開開關（RUNTIME-E1，2026-12-05）

工具列「介面」鈕改走 `cycle_interface_mode`，照 Go 的 `interface_mode` 切換原版與 HD 介面。由 sonnet 子代理在工作樹審查 2026-11-30 中斷的補丁並補完，主迴圈審查 Go 對照後併入。Go 對照、測試清單與成本表見 `remake-rs/crates/fd2-game/PORTING.md`「R6 開關前：打開開關」。

- 啟動：`plan_startup_theme` 照 Go `main.go:11683`～`11731` 決定介面模式，一般啟動時 HD 設定先以原版進入，背景載入完成後補做。載入期間存設定會寫回啟動時的值（Go `startupThemeSettings`）。
- 背景載入完成後先換美術，介面切換留到下一次 Update，訊息合併（Go `pollModernThemeLoad`）。
- 拿掉 Rust 專用的 `hd_title_menu` 舊路徑；標題選單、讀檔槽與故事對白的外框改走 Go 的 HD 文字與面板路徑。HD 介面標題與舊路徑的擷取只差選單文字的 2672 個像素。
- 圖層新增 `BelowPortrait` 頻帶，深度照 Go `DrawFinalScreen`：對白外框在頭像之下，文字在頭像之上。
- 字級切換在 HD 介面開著時走 `set_interface_mode`，失敗還原字級。
- 兩項成本照 Go 移除：非 HD 繪圖路徑的合成不再多準備 HD 世界（5.44 ms 降到約 1 ms），整備名冊不再每幀複製 `NativeTownAssets`（每幀約 1.1 ms 降到約 0.1 ms）。
- 移動面板補端到端測試；`user_scale` 以複本同步，效果等同 Go 共用字型指標。

**驗證**
- 主線套用後：fd2-game 1082 項通過（新增 9 項），fmt、fd2-game 與 fd2-app Clippy 通過，`tools/rust_r6_facility.sh` 39 項通過。
- 30 章重播在工作樹跑（`work/rust-parity-all-wt-open2`），與 `0abad3d5` 相同。重播用原版介面，只證明原版模式沒變。
- 視窗測試六段在主線全部通過（`work/r6-window-20261205-open`，執行檔 SHA-256 `145df24f` 與工作樹相同）。

**與 Go 的差異**（PORTING.md KNOWN_DIFFERENCES）
- `startup-theme-after-campaign`：主題與介面在 `load_game` 最後才套用，因為安裝主題要用到地圖與單位。沒有實測出差異。
- `startup-hd-assumed`：設定與環境變數都沒指定介面時，Rust 同步載入成功就視為 HD；沒有 HD 素材的圖包在 Rust 啟動失敗，Go 降級成原版介面。下一片已照 Go 改成降級。
- `keyboard-f2-f11-retired`：鍵盤 F2、F11 依使用者 2026-11-22 決定退役，只能由工具列切換。
- 背景載入已補上目前地圖地形預載及清冊進度。桌面由背景執行緒逐組處理，網頁由外殼每幀推進一組。

**未驗證與未完成**
- HD 介面下的地圖、戰鬥、對白、設施與整備沒有在視窗逐章操作，只有單元測試與 `real_art_*`。
- 對話外框的實體範圍不是 3 的倍數時，外殼以向外取整近似（#330 第六片所記），沒有核對版面。
- 整備的 `prep_prompt_source` 早已改為共用。HD 字型切換時的整套名冊複製另由「HD1 載入、截圖與整備」處理。

### R6 視窗測試（2026-12-05）

主線建置下，`tools/rust_r6_theme_window.sh` 預設的六段全部通過：f2、cold、missing、toggle、interface-cold、no-font（收據 `work/r6-window-20261205-r10`，不入庫）。toggle 段仍經舊的 `hd_title_menu` 路徑切換介面，美術與介面的四種組合都有截圖比對。2026-11-30 那次視窗測試的勘誤見 WORKLOG 2026-12-05。

**HD 主題載入**
- 無視窗量測 `load_theme_art` 5.24 秒，峰值 RSS 297 MiB（`tools/rust_hd_load_measure.sh`，主線 `418cf086`）。
- 分段：頭像 0.17、地圖 0.76、設施 0.60、介面圖示 0.03、戰鬥 1.83、地圖覆蓋層 0.09、開場 0.53 秒。
- 視窗測試裡的背景載入是 4.1 到 10.0 秒。

**測試環境的幀間隔**
- 軟體繪製下，標題畫面的幀間隔平均 120 到 840 ms，最長 1.8 秒。update、draw、place 合計約 2 ms，其餘時間在 Bevy 的繪製與呈現，細項沒有拆開量。
- 幀間隔超過 5/60 秒時，`fd2-app/src/clock.rs` 每幀只跑一次 Update，與 Ebiten 相同，所以測試裡的遊戲時間比牆鐘慢 7 到 50 倍。
- GPU 上的幀間隔沒有量，併入 #329。

**腳本修正**
- 工具列座標改成 2026-11-29 加入「能力」鈕後的版面。
- 每次先從工作樹建置 release，收據的 `binary.txt` 記 HEAD、`remake-rs` 未提交檔數與執行檔 SHA-256。
- 點擊按住 2.5 秒，長過量到的最長幀間隔。工具列收起以 180 秒為限等候，標題選單等到相隔一個幀間隔的兩次擷取相同才截圖。
- 遊戲速度改點速度選單裡的 2 倍，數值設定改成輪詢。
- Xvfb 加 `-noreset`；控制端開 `set -E`，函式裡的失敗也會印出行號。
- `FD2_FRAME_TIMING=1` 每 60 幀彙整間隔、更新、繪製及貼圖準備時間。啟用執行紀錄時，`fd2-app/src/shell.rs` 也把摘要、顯示卡與驅動資訊、外殼錯誤寫進 `fd2-run.log`。Windows 預設開啟執行紀錄，其他平台設 `FD2_RUN_LOG=1`。Windows 沒有 Linux 的 `/proc/self/status`，摘要中的 RSS 為 0 時代表沒有量測。

### R6 開關前：單位登場、切換重新準備與換主題重做（RUNTIME-E1，2026-11-30）

- 單位登場 HD（0x22253）：`modern_hd_unit_present.go` 其餘函式全部移植，F2 下單位登場畫 HD 幀。排隊的後續段以 `hd_next` 與 `native_unit_present_follow` 槽位取代 Go 的指標串接。
- 切換流程 `modern_hd_restage.rs`：`Game::stage_modern_hd_jobs` 依 Go `applyTheme` 的順序重新準備每個進行中的演出。
  - Rust 的 `Game` 不能複製，所以先暫時裝上目標狀態（主題、序號、`interface_mode`），全部準備成功才發布，任一失敗就還原，演出不變。
  - F2 的 `install_modern_theme_art`、`cycle_theme_art_inner`，以及 F11 的 `set_interface_mode`、`cycle_interface_mode` 都走這條。
  - 第一次切到 HD 介面時主題包若還在載入，回 `THEME_LOADING_ERROR` 並登記待補做，對應 Go `errModernThemeLoading`。
- `resources()` 系列與分割打擊、複合演出的資源列舉接進畫格庫驗證。
- 換主題重做，照 Go 解除下列差異：`indexed-transition-no-restage`、`event61-no-restage`、`heal-no-restage`、`compound-no-restage`、`ch23-no-restage`、`death-no-restage`、`player9-no-restage`、`sky-key-no-restage`、`row-shake-no-frozen-source`，以及獎勵訊息、完整獎勵、狀態到期、系統確認框的世界失效。
- 演出來源改成建立時無條件保留，與 Go 相同。原版模式的來源錯誤先潛伏，要等有主題要準備或切換時才回報，原版本身不會因此失敗。
- PORTING.json：新增群組 `r6_switch`，29 個 r8 改為 ported，統計為 ported 1616、r8 303、r6 3。

**成本**（facility 建置，主執行緒同步，與 Go 相同）
- 每次穩定合成多做的來源快照約 7 µs，只量了 map0。
- 演出途中開 F2：單位登場 7.4 秒，治療 4.2 秒，索引轉場 3.1 秒，獎勵訊息 1.4 秒。併入 #329。

**未驗證**
- 事件 61、列震動、指令 10 到 12、指令 9、死亡、天空之鑰、第 23 章迴圈的切換，只用合成主題測過，沒有實際圖包測試。
- 重做出的穩定世界只在治療與第 23 章迴圈逐欄位比對過，其他演出只檢查畫得出來。
- 單位登場排隊與三個重做入口，沒有在真實戰役裡途中切換過。
- 原版模式每次穩定合成都保留來源，大地圖與長時間重播的記憶體沒有量。

**視窗測試**：見上一節「R6 視窗測試（2026-12-05）」。

**開關前片**：2026-11-30 做到一半時使用者要求暫停，未驗證的改動存成 `work/patches/wt-open-unverified-20261130.patch`。2026-12-05 審查後完成並併入主線，見「R6 開關前：打開開關（2026-12-05）」。

**驗證**
- fd2-game 1073 項（新增 34 項）通過，fd2-app Clippy 通過。既有測試改了九處斷言，從「原版不建立來源」改成「原版建立來源但沒有準備好的世界」。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 38 項通過。
- 原版模式 30 章重播（`work/rust-parity-all-switch`）與 0abad3d5 相同。

### R6 HD 指令演出：複合地圖、道具與修飾、天空之鑰、死亡與指令 9（#334 A、B 片，RUNTIME-E1，2026-11-30）

兩片同時在不同工作樹移植，再整合成一份。R6 的 `todo!` 剩 0，只開 F2 或開關全開都走不到中止點。

**A 片**
- 指令 32 到 35 的複合地圖尾段。
- 敵方道具三條路線（回復、指令傷害、type21），以及敵方指令修飾 17 到 19 與 20 到 27 的尾段。
- 玩家修飾的八個相位：每個不同的 DAC 第 0 色各做一個場景與一份穩定世界。
- 指令 10 到 12：主幀、取樣地形、22 張結果幀、0x2189A 前奏 11 幀。
- 第 23 張圖的舞台：底圖載入、驗證、著色、放射重新著色、單位圖著色，以及帶舞台的穩定世界。

#332 第二片留下的「道具與修飾地圖演出在 HD 美術下畫原生畫格」由此補上。

**B 片**
- 主題載入器 `load_map_overlay_art`：十組 204 張，載入時逐張核對。治療改走宣告 HD 圖格組的分支，指令 10 到 12 的結果層也由它供應。
- 第 20 章天空之鑰：各階段 HD 幀、預檢、世界凍結與簽章。
- 第 28 章死亡 26 幀：原版模式補上 Go 的 `deathStageDigest` 與 `validateModernHDDeathStageSource`。真實第 24 章戰場（map 23）的預檢通過。
- 指令 9：`freeze_native_command9_map_input` 與 HD 幀。

**整合**
- 單位著色圖：保留 `ModernHDMapUnitDraw::colour_image`，對應 Go 的 `unit.ColourImage`。
- 著色函式：只留 `modern_hd_map_stage.rs` 一份。
- 凍結輸入：保留 A 的 `FrozenCompoundMapInput`，刪除 B 的 `NativeMapSteadyRecipe`。B 的食譜要在用時依目前戰場狀態重組，而 A「交易前」的場景建立時，戰場狀態已被交易改寫，所以留 A 的。
- 死亡仍由 26 份狀態快照重組輸入。
- map 23 的指令 9 與死亡改走舞台版面。
- PORTING.json 統計：ported 1587、r8 332、r6 3。

**與 Go 的差異**
- 建立後換主題時改畫原生畫格：`compound-no-restage`、`ch23-no-restage`、`death-no-restage`、`player9-no-restage`、`sky-key-no-restage`。
- 指令 9 的 Go `probe.digest` 沒有移植，改由場景封存與重新合成驗證。
- 修飾漸變與舞台著色用 CPU 運算，沒有和 Go GPU 逐像素比對。

**還沒做**
- 單位登場 HD（`modern_hd_unit_present.go` 的 0x22253，約 400 行）：`NativeUnitPresentJob::hd_frames` 永遠是空的，F2 下單位登場畫原生畫格，沒有 `todo!`。這與「直接補真正的 HD」不符，要另一片補。
- 演出中切換 F2 或 F11 時重新準備素材：`resources()` 系列與 `player_shortcuts.go`。
- 第 23 章 0x10652 整個迴圈沒有用真實 HD 圖包畫過一整場，缺整套戰場夾具。

**成本**（facility 建置 `opt-level=1`）
- 指令 11 與 12 含前奏，建立約 0.9 秒。
- 指令 33 地圖尾段 121 毫秒，死亡 26 幀 42 毫秒，指令 9 約 30 毫秒。
- 天空之鑰預檢 238 毫秒，之後每步最慢約 50 毫秒。
- 覆蓋層載入約 0.1 秒、15 MiB。

**驗證**
- fd2-game 1039 項（新增 56 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 31 項通過。
- 原版模式 30 章重播與 0abad3d5 相同：A 片 `work/rust-parity-all-compound`、B 片 `work/rust-parity-all-scenes`、整合 `work/rust-parity-all-merge334`。

### R6 HD 戰鬥：素材、狀態欄、戰鬥世界與指令畫格庫（#333 第一、二片，RUNTIME-E1，2026-11-30）

兩片一起合併：只有第一片時主題已載入戰鬥素材，但戰鬥繪製還沒移植，只開 F2 的每場戰鬥都會中止。

- 主題載入器補戰鬥素材：動畫 264 個資源、效果 23、場景圖 86、撞擊音效 5 個 cue、呈現設定、狀態欄面板、指令圖示。
  - 載入時讀檔並核對 SHA-256 與 PNG 標頭，不解碼，與 Go 的載入時失敗即關閉相同。
  - 用到時才解碼，場景圖快取最近 12 張。延後檢查失敗的資源整組退回原版並通知。
- HD 戰鬥狀態欄：主題的 149×42 面板，原生數值核心不畫，血條與名字照原版。
- 戰鬥世界：CPU 合成 1920×1200。包含鏡頭幾何、裁切、打擊停格與 1.07 倍推近、`SurfaceLUT`、填色、減色、混色著色器與火星。
- 指令 0、1、2、3、5、6、7、8、9AI、24、28、29、30、32 到 35 的 HD 畫格庫在建立時綁定，失敗即關閉。
- 撞擊音效：Ogg 位元組交給 fd2-app 的 Vorbis 解碼鏈，重取樣到 44.1 kHz。用圖包真檔測過解碼長度與播放。
- PORTING.json 共 110 個 Go 函式改為 `ported`（ported 1534、r8 373、r6 15）。

**原版模式新增的檢查**

Go 在原版模式也無條件執行下列檢查，失敗就取消演出。Rust 以前沒有，這次補上：
- `modernHDBattleScrollScenerySources`：背景幾何與捲動資料。
- `modernPhysicalBackdropScenery`：台座與面板是否交會。
- 一般指令、複合指令、分割打擊的畫格庫綁定與背景台座 LUT 變體比對。
- 面板文字點陣化預檢。

56 個原生背景各當攻方與守方、兩個方向，共 224 個場景都通過。30 章重播未變。

**只開 F2 還走得到的中止點**

指令 32 到 35 的 `stage_modern_hd_compound_map`，屬 #334 的複合地圖尾段。正式圖包有 125 組 HD 地圖人物，所以走得到。戰鬥段本身已畫 HD。

**與 Go 的差異**
- `battle-shader-cpu`：著色器改成 CPU 合成，照 Kage 原始碼推出運算順序。沒有 GPU 黃金可對，混色與部分透明可能差 1。
- `battle-quality-fixed` 已由 #312 三段畫質接線取代，見 [61 的貼圖品質選項](../knowledge-base/61-modern-theme-runtime-spec.md#貼圖品質選項conformed-scoped使用者已確認)。
- `physical-sfx-encoded`：撞擊音效保留 Ogg 位元組，不在 fd2-game 解碼。
- 演出中切換 F2 或 F11 時，Go 會重新準備指令畫格庫（`player_shortcuts.go`），Rust 還沒移植。開關打開前要補上。

**成本**
- 主題載入多讀並雜湊 1.68 GB PNG，2526 格。在背景執行緒，約 1.1 到 2.5 秒。
- 一場戰鬥預備約 0.13 到 0.4 秒。
- 每幀：release 建置每格平均 10 到 15 毫秒，在 60 Hz 預算內，但前奏與大尺寸人物的格子最高 28 毫秒。`opt-level=1` 約 35 到 45 毫秒。併入 #329。

**未驗證**
- 指令 0 到 9AI、28、32 到 35 的建立只用合成夾具測過，沒有用整套戰場的真實素材。
- F2 加真實圖包的整場指令演出與分割打擊沒有端到端畫面。

**驗證**
- fd2-game 983 項（新增 70 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 22 項通過。
- 原版模式 30 章重播（第一片 `work/rust-parity-all-battle1`、兩片合併 `work/rust-parity-all-battle`）與 0abad3d5 相同。

### R6 HD 地圖層：索引轉場、事件 61 與治療（#332 第二片，RUNTIME-E1，2026-11-30）

只開 F2 走得到的地圖層 `todo!` 剩 0。開關全開後還走得到的都在 #333（HD 戰鬥）與 #334（指令 9、第 28 章死亡素材、第 20 章天空之鑰、複合地圖場景、指令 10 到 12）。

- 索引轉場：啟動時同步準備 41 張 HD 幀，九張放射幀加 32 個調色盤相加步驟，相加步驟共用第九張的世界。失敗就不啟動，與 Go 相同。
- 事件 61：HD 美術下 59 幀由凍結的穩定世界加 48×12 覆蓋層組成。原版美術加 HD 介面時保留 HUD 面板，並在獨立 HUD 圖層補畫目前幀的 8×2 色塊。
- 治療：演出開始時一次準備整組 HD 幀，包含放射前段 16 張、效果 7 張、遮罩、數字幀，以及交易前後兩張靜止世界。
- 製作鏈：放射狀重新著色、`prepare_modern_hd_command_steady`、`command_hd_object_frame`、`modern_player9_event_frame`、`unit_present_hd_input`、`unit_present_hd_border`、`indexed_hd_input_identity` 等 24 個 Go 函式改為 `ported`。

**與 Go 的差異**
- 建立演出後才換主題時，Go 重做 HD 幀，Rust 改畫原生畫格（`indexed-transition-no-restage`、`event61-no-restage`、`heal-no-restage`）。開關打開前要補上重做。
- 治療的 HD 效果與數字圖層：主題載入器 `loadModernMapOverlayHDAsset` 還沒移植，正式主題走 Go「沒有宣告 HD 圖格組」的分支，也就是原生 LMI 放大 6 倍。這個載入器同時載入死亡素材，屬 #334。
- 治療交易前的靜止世界取穩定世界記錄，不重新凍結。穩定世界缺少或 VGA 不同時，整個演出不啟動。

**還沒做**
- 道具與修飾的地圖演出（`modern_hd_item_map.go`、`modern_hd_modifier_map.go`，含敵方）：依賴複合地圖場景與逐幀重做世界，玩家修飾要對 8 個調色盤相位各做一次穩定世界。HD 美術下目前仍畫原生畫格，沒有 `todo!`。
- 材質品質後續由 #312 接入。地圖與戰鬥保持 1920×1200 計畫座標，依設定改變世界圖解析度。

**成本**（正式圖包、第一章 map0、13×8 視窗；opt-level 開著的 dev 建置）
- 索引轉場啟動約 2.3 到 3.2 秒同步，569 張圖格共 45 MB。
- 治療啟動約 3.9 到 5.2 秒同步，720 張共 56 MB。
- 放射幀每幀約 125 到 130 毫秒，`ModernHDMapGPU::compose` 每幀重合成世界圖。Go 也在啟動時同步製作，但 GPU 每幀成本低得多。這是遊戲中看得出的卡頓，併入 #329 的效能工作。

**未驗證**
- 放射圓心座標只用 map0 與合成夾具驗過，沒有拿第 21、22、27 章的實際呼叫端比對畫面。
- 事件 61 的 HUD 面板與交易後 HUD 沿用既有面板，沒有用第 26 章完整流程或玩家治療的實機畫面比對。

**驗證**
- fd2-game 913 項（新增 26 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 17 項通過（新增 3 項 `real_art_*`）。
- 原版模式 30 章重播（`work/rust-parity-all-radial`）與 0abad3d5 相同。

### R6 HD 地圖層：指令環、HUD 與列震動（#332 第一片，RUNTIME-E1，2026-11-30）

- 指令環：HD 世界與原生世界的環、備用環，以及金框圖示（`modern_gold_action.go`、`modern_hd_action_icon.go`）。
- 左下 HUD：面板底圖、地形格、單位格。只開 F2 時，左下單位格從原生 24×24 換成 HD 大頭圖，Go 也是這樣，Rust 之前沒做。
- HD 介面加原版美術時，獨立 HUD 改畫成 `AboveGame` 圖層（2026-12-05 起改為 `BelowPortrait`，見「R6 開關前：打開開關」）。
- 列震動：`start_native_24b4d` 照 Go 同步準備兩張 HD 幀。換主題後主題序號不符，退回原生畫格（`row-shake-no-frozen-source`）。
- 24 個 Go 函式改為 `ported`。

索引轉場的 HD 幀在第二片完成，見上一節。

**每幀成本**
- HUD 面板依來源鍵快取，每幀只算約 10 KB 的鍵，外加兩個 24×24 槽位。
- 指令環開著時，HD 世界圖每幀重合成，Go 也是。外殼還持有舊圖時，會多一次約 9 MB 的複製。

**未驗證**

環圖示縮放與 HUD 6 倍貼圖用的濾鏡，還沒和 Go GPU 逐像素比對過，Go 側也沒有這些函式的單元測試。

**驗證**
- fd2-game 887 項（新增 22 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 14 項通過。
- 原版模式 30 章重播（`work/rust-parity-all-maplayer`）與 0abad3d5 相同。
- 工作樹改用自己的建置目錄，教訓 `rust-worktree-own-cargo-target`。

### R6 HD 系統確認框、戰場資訊、移動面板、故事對白與標題選單（#331 第二片，RUNTIME-E1，2026-11-29）

#331 範圍內的 `todo!` 全部移除，只開 F2 或 HD 介面走得到的介面類中止點剩 0。遊戲內介面開關打開後還會走到的中止點都在 #332～#334：地圖 HUD、列震動、索引轉場、戰鬥狀態欄、指令環、HD 戰鬥與指令演出。所以開關要等這三組補完才開。

- 系統確認框：五個確認入口與寶箱提示都在收起命令框前凍結 HD 狀態，以工作序號綁定。地圖幀准入補上第一片留空的確認框分支。
- 戰場資訊（`modern_hd_system_info.go` 全部）：語系貼圖維持使用者定案的 `system-info-locale-hd-overlay`，HD 分支只在 HD 介面走。
- 移動面板：HD 介面成功時改畫 HD 面板圖層，失敗時退回原生像素。
- 故事對白：`modernHDStoryTextFrame`、對話外框準備、計時對白的外框面板，以及舊式對白框外框。
- 標題選單：選單項、JSON 讀檔槽與預檢。原生四槽畫面補上 HD 文字擷取。
- 33 個 Go 函式改為 `ported`。

**第六片待核對點的結論（對話外框位置）**
- 原生對白面板的座標是原生座標乘 6，四邊恆為 3 的倍數。
- 只有舊式對白框的開收 7 格不是 3 的倍數。
- 改法：遇到這種範圍，以整數像素畫進 1920×1200 離屏面，再當全畫面圖層，不再向外取整拉伸。

**與 Go 相同的失敗即關閉**

只開 F2 時，若講者沒有 HD 頭像、主題不是恰好 125 組 HD 地圖人物，或穩定合成的世界不可用，確認框打不開（含結束回合）。Go `prepareModernHDSystemConfirmation` 也是這樣。正式圖包的 `real_art_*` 測試能開，其他章節未實測。

**開開關前要處理的事**（2026-12-05 已處理，見「R6 開關前：打開開關」）
- F11 標題介面的 `hd_title_menu` 舊路徑與 Go 的 HD 文字路徑並存，兩者同時成立會重複畫外框與選單。開開關時要拿掉舊路徑。
- 故事對白有頭像時，外殼把 `AboveGame` 圖層放在頭像之上，與 Go 相反。目前外框帶與頭像不重疊，要逐章核對。
- 移動面板：
  - 完整的 `prepare_native_player_movement` 路徑在 HD 介面下沒有端到端測試。
  - 配方字型的 `user_scale` 以複本同步，這是 Rust 補的，Go 用的是同一個字型指標。

**驗證**
- fd2-game 865 項（新增 33 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 12 項通過，`tools/rust_r6_hd_text.sh` 通過。
- 原版模式 30 章重播（`work/rust-parity-all-dialog`）與 0abad3d5 相同。

### R6 HD 單位狀態、道具面板、到期框與獎勵（#331 第一片，RUNTIME-E1，2026-11-29）

只開 HD 美術（F2）就會中止的五個畫面接上 HD：檢視單位、道具面板、教會與整備的到期框、敵人死亡掉落、完整獎勵。這五處的 `todo!` 都已移除，只開 F2 走得到的 `todo!` 剩 0。系統確認框兩處 `todo!` 的 `state.hd` 目前沒有建立端，要等第二片。

- 單位狀態與轉場（`drawModernBattlePlayerStatus`、`drawModernHDUnitStatus`、`drawModernHDStatusTransition`、HD 頭像）：教會狀態檢視與 `drawNativeClassUIJob` 的狀態轉場也接上。
- 道具面板：HD 文字快照、預檢、列標籤、外框與頭像。被不透明面板蓋住的文字先裁掉，文字列照實際的 memmove 區域平移。
- 到期框、獎勵訊息、完整獎勵：完整獎勵補上 Go 693、696 兩處遺漏的 bind。
- 外殼：地圖幀准入照 Go 順序加入到期、死亡獎勵、獎勵訊息三個分支。系統確認框分支留空，等第二片。
- 41 個 Go 函式改為 `ported`。

**凍結世界（Rust 新增，`modern_hd_steady_world.rs`）**

Go 在凍結時用借用素材的 `nativeMapFrameSource` 重新準備 HD 世界。Rust 的 `NativeFrameInput` 不能存進 `Game`，所以改成在每次穩定合成時（HD 地圖美術開著）記下當時的 HD 世界與原生 VGA 畫格。凍結時先核對 VGA 相同，再補 4px 原生邊框。

- 主題更換時，舊世界以 `modern_theme_epoch` 作廢，演出剩下的畫格改畫原版，屬於失敗即關閉。
- 世界的色盤取合成當下、邊框的色盤取凍結當下。目前三個呼叫端都在合成後立即凍結，兩者相同。

**刻意偏離 Go 的地方**

`draw_native_item_panel` 只在 HD 繪製開著時才因 `load_err` 非空而回 false。Go 在任何模式都會這樣做，Rust 不讓原版模式被殘留的錯誤訊息擋掉面板。

**待量測**

開著 F2 時，`compose_native_map_frame` 若不是從 HD 繪製路徑呼叫（例如第 20 章天空之鑰的鏡頭平移），每一格會多準備一次 HD 世界並複製一份 VGA。2026-12-05 量測後照 Go 移除，見「R6 開關前：打開開關」。

**驗證**
- fd2-game 832 項（新增 27 項）通過，fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包跑 11 項（新增 3 項 `real_art_*`，另掛唯讀 FLAME2）通過，`tools/rust_r6_hd_text.sh` 通過。
- 原版模式 30 章重播（`work/rust-parity-all-status`）與 0abad3d5 相同。

### R6 HD 圖示、物品列、整備介面（#330 第六片，RUNTIME-E1，2026-11-29）

#330 範圍內的 `todo!` 全部移除（worklist verify 訊號消失）。剩下的驗收項只有遊戲內介面開關（`interface_mode`），它一打開就會走到 #331 的中止點，所以等 #331 補完再開，#330 保持開著。

- 主題載入補 catalog 的 `native_ui_icon_hd`：服務圖示與面板圖示（`loadModernHDServiceIcon`、`loadModernUIPanelIcon`），契約與尺寸照 Go，失敗時主題不變。實際圖包多 0.026 秒、約 5 MiB。
- 物品列與教會費用 `$` 圖示、商店裝備比較標籤：穩定畫面與第五片的清單轉場都接上。
- 整備：人數、狀態面板、HD 游標、對話框，背景的 `writes` 遮罩分支與轉場的 HD 文字分支。
- 外殼圖層：對話外框（`appendModernHDDialogueChrome`）與確認按鈕（`appendModernHDConfirmation`）加在設施名冊之後，故事對白（#331）也會用到。
- 51 個 Go 函式改 `ported`。

開開關前要再處理的兩點：
- 整備背景的 HD 文字分支每幀照 Go 各合成一次填 0 與填 255 的畫面求 `writes` 遮罩，每次都複製整份 `NativeTownAssets`。2026-12-05 改成共用來源，見「R6 開關前：打開開關」。
- 對話外框的實體範圍不是 3 的倍數時，外殼圖層（640×400 邏輯座標）以向外取整近似。只有故事對白用得到，#331 啟用時要核對版面，或改畫進 1920×1200 的文字層。

驗證：
- fd2-game 805 項（新增 38 項）、fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 實際私人圖包 8 項（新增 3 項）、`tools/rust_r6_hd_text.sh` 通過。
- 原版模式 30 章重播（`work/rust-parity-all-icons`）與 0abad3d5 相同。
- 視窗實跑截圖與幀時間尚未量測。

### R6 HD 設施轉場綁定（#330 第五片，RUNTIME-E1，2026-11-29）

HD 美術下，商店與教會的轉場不再切回原版畫面。服務選單、清單、確認、回覆與成功演出都先綁定 HD 描述，再畫 HD 場景。

- 移植 `bindModernFacilityServiceMenu`、`...List`、`...Reply`、`...Confirmation`、`...SuccessTimeline` 與對應的 HD 繪製，含清單文字擷取、成功頭像補丁與白光，共 29 個 Go 函式改 `ported`。
- 商店三款：服務選單開收與還原；收件人、販賣、裝備、轉讓名冊與物品清單的開收；購買、裝備、販賣確認；金額不足、滿欄、無人可收、販賣清空、轉讓訊息；成功演出與金幣滾動。
- 教會：主選單開收與還原；狀態、轉讓、復活名冊與轉讓物品清單；轉職與復活確認；復活與轉讓提示；復活成功演出（補丁加 63 步白光）。教會狀態檢視轉場屬 #331。
- Go 的酒店沒有轉場工作，沒有可移植的綁定。
- 綁定照 Go 在原版模式也執行，KNOWN_DIFFERENCES `facility-hd-precompute-faithful-skip` 拿掉。綁定只讀狀態與原生畫格。測試與沒有字型的孿生遊戲逐格比對，畫面、工作狀態、金幣、隊伍與亂數都相同；原版模式不新增稽核欄位。每次綁定 3 到 10 毫秒，只在工作開始時付。
- Rust 的商店與教會清單開收共用一段，以 `bind_modern_shop_job`、`ChurchListBind` 依模式選綁定；模式集合與 Go 兩個綁定函式的拒收條件一致。
- 偏離：Go 比對字型指標，Rust 比對 `FacilityFontId`（TTF 位址、基準尺寸、字級倍率）。轉場途中改字級時 Rust 退回原生畫格，屬失敗即關閉。

只開 F2 時，商店與教會範圍沒有走得到的 `todo!`。HD 介面下仍停在 `todo!` 的是裝備比較圖示、物品列與教會費用圖示（圖示載入器未移植），外殼也還沒有對話外框與確認按鈕的圖層（資料已建立，屬 #331）。

驗證：
- fd2-game 767 項（新增 25 項）、fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 實際私人圖包 5 項：商店三款各 7 組、教會 9 組共 30 組轉場每一格畫出真實場景，4 組成功演出用真實成功頭像。腳本改為掛 Noto Sans CJK 並照 `FD2_REMAKE_ASSETS` 掛素材，字型缺檔或雜湊不符直接失敗。
- 原版模式 30 章重播（`work/rust-parity-all-bind`）與 0abad3d5 相同。
- 視窗實跑截圖與幀時間尚未量測。

### R6 HD 文字層核心與設施文字（#330 第四片，RUNTIME-E1，2026-11-29）

HD 介面的文字層（Go `modern_hd_text.go`）與設施的 HD 文字、金幣、數字已移植。遊戲內介面開關仍固定原版（`main.rs` 的設定與工具列沒動），新功能先由測試直接開 `interface_mode = PLAYER_INTERFACE_HD` 驗證，開關等 #331 補完再打開。

- 字型：`Font::draw` 照 Go 記錄文字列；`loadHDRegionalFonts` 與 `loadFontSized` 的 `hdFonts`、`hdHeavy` 移植。無襯線的繁中、簡中、日文區域字型照 Go 每次載入，襯線 SemiBold 四個語系都在才整組換成襯線，附 Black 的 `hdHeavy`。Go 的工具列與設定面板本來就用這組字型，所以原版模式的這些面板文字也改用區域字型；原版遊戲畫格不受影響。字型檔與解析結果以路徑快取。
- 文字框歸 `Game.modern_hd_text`，與兩個字型的記錄器共用同一份文字列清單，寫入順序與 Go 相同。每幀開頭綁定，收尾在 `draw_deferred` 與 `acknowledge_present` 尾端解綁；說明畫面先清文字層。
- 設施：`modern_hd_facility_text`、`_facility_money`、`_shop_digits`、`_gold_roll` 全部移植，離城轉場的 HD 文字分支、服務圖示的來源綁定與圖層、設施對話（確認按鈕分支除外）接上。
- 圖層：HD 文字以 CPU 畫成 1920×1200 的 `Picture`，以文字列內容、語系與字級為鍵快取。`window_layers` 在面板頭像之後依序放金幣底圖、文字面與服務圖示；這一組只看全白、全黑與 DAC 全黑，亮度是淡入淡出。fd2-app 不用改。

23 個 Go 函式改 `ported`。主題清冊的 HD 圖示載入器（`loadModernHDServiceIcon`、`loadModernUIPanelIcon`）尚未移植，物品列與教會費用 `$` 圖示只有守門：清冊宣告了圖示而畫面需要時 `todo!`。開關打開後仍走得到的 `todo!` 清單在 `remake-rs/crates/fd2-game/PORTING.md`「R6 HD 文字層核心與設施文字」，大半屬 #331。轉場綁定（`bindModernFacility*`）在第五片移植。

驗證：
- fd2-game 742 項（新增 44 項）、fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 實際私人圖包 4 項、新增的 `tools/rust_r6_hd_text.sh`（掛主機 NotoSerifCJK SemiBold／Black，先核對 SHA-256）通過。
- 原版模式 30 章重播（`work/rust-parity-all-hdtext`）與 0abad3d5 相同。
- 視窗實跑截圖與幀時間尚未量測。

### R6 HD 商店、教會、整備場景與離城轉場（#330 第三片，RUNTIME-E1，2026-11-29）

HD 美術下，商店、教會、整備與離城轉場改畫 HD 場景；穩定畫面與成功演出都已接上。

- 商店：時間軸、清單、還原畫格與服務畫面先走 `draw_modern_hd_shop_frame`，沒有場景才畫原版。成功演出照 Go 為每一步帶特效遮罩（`modern_shop_effect_masks`）：停留步驟不帶，最後一步用清掉頭像區的最終遮罩；購買扣款沿用最後一格遮罩，販賣入帳不帶，與 Go 兩處的差別相同。獨立裝備面板在 Rust 合成在畫格裡，所以用同一組區域當前景遮罩。
- 教會：`menu`、轉職、狀態名冊、轉讓、復活等 12 個模式經 `draw_modern_hd_facility_frame`；`status_view`、`status_commands` 不經 HD 場景，與 Go 相同。
- 整備：HD 背景、名冊 HD 人物與 75 號 HD 頭像。頭像依轉場位移裁切，`window_portrait` 補上 Go `ModernHDOverlay` 的 `clip`。確認與必要角色提示的轉場工作補上 Go 的 `preparationText`（`native_preparation_ui.go:279`、`:294`、`:399`、`:424`），原版模式的輸入稽核因此多出 `preparation_transition_*` 欄位，與 Go 相同。
- 離城轉場：1920×1200 離屏面的縮放與變暗，沿用 CPU 預先合成。
- 外殼精靈池從 16 張改成 48 張（整備名冊最多 30 位）。
- 主迴圈修正：教會與酒店的標記重播每幀做兩次，子代理的版本每次深複製整份素材（含地圖人物圖庫與字型）。Go 那裡是淺複製結構，改成只暫換背景與頭像兩個欄位，用完換回。

27 個 Go 函式改 `ported`。教會轉場畫格與商店成功演出的 HD 頭像補丁與白光在第五片接上。教會狀態檢視的 HD 頭像屬 #331。只開 F2 時，商店、教會、城鎮、整備範圍內沒有走得到的 `todo!`。

驗證：
- 新增 30 項測試，涵蓋原版不變、F2 遮罩與前景、失敗關閉。原版模式的商店成功演出，F2 與原版的整條時間軸與步進序列相同，每一步與 `present_native_class_frame` 逐像素相同。fd2-game 698 項、fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 用實際私人圖包：商店三款、教會、整備三座城鎮與離城十格都以真實場景畫出。
- 原版模式 30 章重播（`work/rust-parity-all-facility3`）與 0abad3d5 相同。
- 視窗實跑截圖與幀時間尚未量測。

### R6 HD 設施場景與名冊（#330 前兩片，RUNTIME-E1，2026-11-29）

HD 美術下的城鎮與酒店不再中止，畫面改用 HD 場景；商店與教會名冊改畫 HD 地圖人物。

外殼新增分層接口：
- fd2-game 的 `Game::window_layers()` 依 Go `DrawFinalScreen`（`modern_hd_presentation.go:182`）的順序回傳 `WindowLayer` 清單，每張帶圖、來源範圍、640×400 邏輯範圍、上下層與亮度。
- 外殼（`fd2-app` 的 `place_window_layers`）用 16 張精靈的池子，以線性濾鏡貼圖。下層放在 HD 世界與原版畫格之間，上層放在頭像之上。
- 有下層圖層時，原版畫格保留透明。這對應 Go `presentModernFacilityFrame` 先清空畫面、只畫遮罩內原生像素的做法。
- Go 的 `ColorM.Translate`（加白）與離城轉場的縮放外殼不支援，在 fd2-game 以 CPU 預先合成並快取。

移植內容（sonnet 子代理在獨立 worktree 移植，主迴圈抽驗中止點的守門條件、圖層換算與商店、教會接線後合併）：
- 主題載入補 catalog 的 `facility_scene_hd`（8 張）與 `facility_success_portrait_hd_set`（4 組）。契約、雜湊、尺寸、不透明檢查與頭像配對照 Go，失敗時主題不變。實際圖包額外約 0.57 秒、91 MiB。
- `modern_hd_facility_scene.go`、`_scene_pair.go`、`_portrait.go`、`_success_assets.go`、`_roster.go` 的正式函式，`_success.go` 的成功補丁，以及 `modern_hd_town_transition.go` 的幾何與變暗量。共 28 個函式改 `ported`。
- 城鎮（`native_town_ui.rs`）與酒店（`modern_hd_facility_text.rs`）的兩個 `todo!` 換成移植的行為。商店與教會畫面呈現後接名冊底圖，對應 Go `native_shop_ui.go:1601`。

尚未接上：
- 商店的 HD 場景。`draw_modern_hd_shop_frame` 與 `modern_shop_effect_masks` 已移植並測試，但 Rust 商店的成功演出時間軸和 Go 結構不同，只接一半會讓特效像素消失，所以 HD 美術下商店仍畫原版畫格。
- 教會 HD 場景、整備 HD 背景、離城轉場縮放。
- `modern_hd_text` 非空才走到的 HD 文字分支，仍是 `todo!`，屬 #330 下一片。子代理逐一檢查守門條件：只開 F2、介面固定原版時，城鎮、設施、教會、商店、整備範圍內沒有走得到的 `todo!`。

驗證：
- 移植 Go 測試 9 項（不依賴 HD 文字層的部分），另補圖層換算、遮罩語意與載入器故障等測試。fd2-game 668 項、fd2-app Clippy 通過。
- `tools/rust_r6_facility.sh` 以實際私人圖包唯讀掛載，8 個場景與 4 組成功頭像載入，13、14 號場景與頭像成對。
- 原版模式 30 章重播（`work/rust-parity-all-facility330`）與 0abad3d5 的總表相同。
- 視窗實跑截圖尚未做。

### R6 HD 真缺口盤點（2026-11-29）

R8 缺口收完後，盤點 R6 範圍的 Go 函式：`PORTING.json` 標 `r6` 的 59 個，加上標 `r8` 而屬 HD 的 469 個（Go 檔名以 `modern` 開頭或函式名含 `ModernHD`，截圖模式除外），共 528 個。分三組由 sonnet 子代理唯讀對讀 Go 與 Rust，主迴圈抽驗中止點與介面開關後採用。逐筆結果在當輪 scratchpad，以下是彙整。

| 判定 | 數量 |
|---|---:|
| 已移植 | 35 |
| 併入別的函式 | 51 |
| Go 只有測試用到 | 10 |
| 不需要（Ebiten 貼圖快取、Dispose 等） | 11 |
| 有殼、本體 `todo!` | 53 |
| 沒有 | 367 |
| 待查 | 1 |

已完成的是 HD 地圖世界的核心（地形、地圖人物、前景、單位計畫、合成）、HD 開場、劇情頭像與對白金框、標題選單與讀檔槽。

兩個架構事實決定缺口的形狀：
- 主題載入器（`player_theme_loader.rs`）只組頭像、地圖美術與開場。Go `loadModernStoryPortraitSet` 另載的戰鬥動畫、戰鬥場景、呈現設定、物理音效、介面圖示、地圖舞台、設施場景與成功演出、地圖覆蓋、指令環圖示、戰鬥 HUD 都沒有載入，`ModernStoryPortraitSet` 的對應欄位沒有寫入端。
- 遊戲內 HD 介面沒有作用。`main.rs` 建構時把 `interface_mode` 固定成原版（Go `main.go:11706` 依設定與主題決定），F11 與工具列「介面」只切換標題選單。依賴 `modern_hd_text` 或 `modern_hd_interface_enabled()` 的 HD 文字層、面板、確認框、設施文字都走不到。Go 的設施與整備 HD 大多同時用到美術層與文字層，所以要先接上介面開關與文字層。

開 HD 美術（工具列「影像」）後，下列 `todo!` 是玩家走得到的中止點：
- 城鎮 `native_town_ui.rs:241`、設施畫面 `modern_hd_facility_text.rs:64`。
- 檢視己方單位 `native_player_input.rs:266`；教會與整備的到期框 `native_class_ui_lifecycle.rs:186`。
- 敵人死亡掉落 `native_death_reward_message.rs:147`、`native_death_reward_ui.rs:133`。
- 索引轉場 `main.rs:8897`、`present.rs:182`。
- 地圖事件 61 `native_field_event61.rs:125`、`:267`。
- 第 20 章天空之鑰 `native_ch20_sky_key.rs:304`。
- 戰鬥狀態欄 `main.rs:9896`。
- 玩家指令 9 `native_command9_player_presentation.rs:225`，目前沒有玩家取得途徑。

Go 在素材缺時多半退回原版畫法；Rust 的守門只看有沒有主題，所以較嚴。使用者 2026-11-29 決定不做退回原版的過渡，直接補真正的 HD。

缺口依玩家可見功能分五組，各開一條 worklist，依序先做設施與整備：

| 組 | 內容 | Go 檔（缺口函式數） |
|---|---|---|
| 設施與整備（[#330](https://github.com/wicanr2/fd2_re/issues/330)） | 介面開關與 HD 文字層基礎；城鎮、旅館、教會、商店的 HD 場景、頭像、成功演出、服務圖示、金幣滾動、比較框、離城轉場；整備名冊、游標、人數、狀態、背景、對白與轉場 | `modern_hd_facility_*`、`modern_hd_church_*`、`modern_hd_preparation_*`、`modern_hd_service_*`、`modern_hd_shop_comparison`、`modern_hd_gold_roll`、`modern_hd_town_transition`、`modern_hd_ui_embedded_icon`、`modern_hd_confirmation`、`modern_hd_text`（約 120） |
| 遊戲內 HD 介面（[#331](https://github.com/wicanr2/fd2_re/issues/331)） | 系統確認框、戰場資訊、到期框、獎勵訊息、完整獎勵、單位狀態與道具、移動面板、對白外框、區域字型 | `modern_hd_system_*`、`modern_hd_transient_expiry`、`modern_hd_reward_message`、`modern_hd_full_reward`、`modern_hd_item_*`、`modern_hd_panel_*`、`modern_hd_status_text`、`modern_hd_movement_panel`、`modern_hd_dialogue_chrome`、`font.go`（約 75） |
| HD 戰場地圖其餘層（[#332](https://github.com/wicanr2/fd2_re/issues/332)） | 索引轉場、地圖事件 61、治療、道具、修飾的地圖演出、左下 HUD、第 23 章舞台、地圖覆蓋、列震動、指令環金框圖示、材質品質 | `modern_hd_indexed_transition`、`modern_hd_field_event61`、`modern_hd_heal_*`、`modern_hd_item_map`、`modern_hd_modifier_map`、`modern_hd_map_*`、`modern_hd_row_shake`、`modern_hd_action_icon`、`modern_gold_action`（約 65） |
| HD 戰鬥演出（[#333](https://github.com/wicanr2/fd2_re/issues/333)） | 戰鬥動畫、場景與 LUT、台座、打擊停格與 1.07 倍推近、戰鬥 HUD、火星、物理衝擊音效 | `modern_hd_battle_*`、`modern_hd_ordinary*`、`modern_hd_flame_embers`、`modern_hd_physical_sfx`（約 65） |
| HD 指令演出（[#334](https://github.com/wicanr2/fd2_re/issues/334)） | 指令 0、1、5 與複合指令、分割打擊、傳送、packed 著色、指令 10～12 地圖幀、第 22、23 章、第 28 章死亡、天空之鑰世界、指令 9 | `modern_hd_command*`、`modern_hd_compound*`、`modern_hd_split_strike`、`modern_hd_unit_present`、`modern_hd_packed_colour`、`modern_hd_ch23`、`modern_hd_death_*`、`modern_hd_sky_key*`、`modern_hd_player9_map`（約 100） |

另查到兩處不屬於 HD 但和 Go 不同：
- Go 在原版模式也呼叫 `modernHDBattleScrollScenerySources`（`native_physical_scene.go:356`、`native_physical_body.go:252`），背景幾何或捲動資料不符就讓演出失敗；Rust 沒有這道檢查。第 23 張圖的 `deathStageDigest` 與 `validateModernHDDeathStageSource` 同類。歸入「HD 戰鬥演出」與「HD 指令演出」兩組。
- 商店的工作在 Rust 用 `job.frame` 逐段推進、每段重設起點（`native_shop_ui.rs:474`），Go 用經過時間取位置、總時長到了才收尾。30 章重播通過，但沒有確認重播是否涵蓋這段時序，歸入「設施與整備」組一併查。

### R8 封包自我檢查（RUNTIME-E1，2026-11-29）

使用者同意先做工具類 #329 的封包自我檢查。`fd2` 以 `FD2_PACKAGE_SELF_CHECK=1` 啟動時不開視窗，照 Go `packageSelfCheck`（`assets.go:135`）驗證封包帶的資料：編輯器 canonical bundle、四個官方語系的字串、全量內容與實體名稱、`assets/scenarios/campaign_full.json` 起點為 `story_ch00_handler`、法術表 36 筆且 ID 不重複、戰役引用的每個腳本存在且是有效 JSON。通過時印「FD2 <版本> 封裝自我檢查通過」並回 0，失敗時印原因並回 1。這是 R7 改用 Rust 版做三平台封包驗收的前提。

驗證：
- 移植 Go `TestPackageSelfCheckUsesMacBundleAndFailsClosed`。Rust 測試行程不能改執行檔位置，最小戰役資料改放在資產解析的第一層（使用者資料夾）。另補一項：受版控資產本身通過。fd2-game 628 項、fd2-app 建置與 Clippy 通過。
- release 版 `fd2` 掛 `remake/assets` 實跑通過；掛空目錄時回 1 並指出缺 `assets/editor-canonical/bundle-summary.json`。

#329 其餘三項綁著 Go 的 Ebiten 與 HD 呈現層。使用者同意先做輸入與死亡稽核的原版部分，效能追蹤與截圖模式留到 R6／R7。

輸入與死亡稽核（Go `recordInputAuditState`、`recordNativeDeathAuditState`、`balanceAuditState`）：設 `FD2_INPUT_AUDIT_LOG` 時，每次有按鍵、放鍵、滑鼠，或每 `FD2_INPUT_AUDIT_INTERVAL`（1～120，預設 120）幀寫一行 JSON；能力設定或按鍵設定面板開著時只在有輸入時寫。由 sonnet 子代理在獨立 worktree 移植，主迴圈抽查寫列條件與死亡階段分界後合併。
- Go 的 198 個頂層欄位寫 151 個，鍵名、型別與 `encoding/json` 的鍵排序、跳脫一致；略過的 47 個都是 HD 狀態（HD 圖層、HD 文字、金幣滾動 HD 文字、HD 開場等），留到 R6。
- 稽核函式是 `&self`，型別上保證不改遊戲狀態、時鐘與亂數。
- 與 Go 的差異：外殼不回報 `Key` 沒列出的鍵何時放開，所以那些鍵的放開不會出現在 `released_keys`；可移動格與指令目標格依座標排序（Go 依 map 迭代順序）。
- 移植 Go 測試 3 項，另補 6 項；fd2-game 637 項通過。

### R8 缺口修正：敵方指令、商店與教會流程、能力設定、速度選單與執行紀錄（RUNTIME-E1，2026-11-29）

接續「R8 真缺口盤點」。使用者 2026-11-29 決定：能力設定編輯器要做並放進工具列；缺口每組開一條 worklist issue（#322～#329）；先修玩法，再做轉場與語系。

- 敵方指令 10～12（#322）：`execute_native_ai_action` 補上 `10..=12` 分派，走玩家施放同一段地圖演出（Go `native_ai_execute.go:197`）。照 Go 先聚焦施放者，再聚焦 0x15311 選定的目標格，演出取聚焦後的地圖做基底；完成回呼對每個結果都發死亡獎勵（不限命中）。依 Go `nativeAICommandHasIndexedOwner` 的註解，固定 FDFIELD 敵軍只有指令 8 與 19 沒有生產者，所以 10～12 是正常敵軍會用到的指令。
- 商店購買收件人（#323 五項全部）：
  - 滿欄訊息關閉後回商品清單。
  - 裝備收件人名冊只吃上下鍵（`advance_native_shop_equipment_recipient`），消耗品名冊用 `advance_native_two_column_selection` 並保存視窗起點。
  - 隊伍或商品資料不全時顯示「原版購買 recipient 缺少 raw 候選資料」並回清單；「無人可收」只留給資料完整、但沒有人能裝備的情形。
  - 滿欄訊息的姓名索引改用 `BattleFig + 1`。
  - 名冊在排入成功演出前寫回，金幣在演出結束後扣，與 Go `native_shop_transaction_ui.go:178` 相同。
- 能力設定編輯器（#326）：移植 Go `player_balance.go` 的開啟條件、三次確認、四個分頁（當前能力、升級成長、特技命中、敵人強度）、欄位上下限、數字輸入與 Shift 十倍微調、套用、恢復與同步。面板畫在與按鍵設定相同的 1920×1200 疊層。開啟時遊戲時鐘不走。
  - 工具列新增「能力」鈕，放在 586～609。前面 11 個鈕左移 27 點，「原版」鈕由 70 點縮成 43 點。「事件／祕店」鈕留在 613～636，因為第 2 章祕密商店的重播以 x=624 點它。
  - Go 的編輯器在 HD 呈現層，用 `drawCompactToolbarButton` 畫按鈕；Rust 移植同一函式與 `playerToolbarLabelLayout`，按鍵設定面板的畫筆 `PanelPainter` 改成兩個面板共用。

驗證：
- 商店與教會轉場另移植 Go 測試 25 項（商店 12、教會 13）。合併後第 2 章祕密商店、整備，與第 2、3 章教會探針測試（`FD2_SHOP_PROBE_SAVE`、`FD2_CHURCH_PROBE_SAVE` 指向 `work/ch02-flow-20261017`、`work/ch03-flow-20261017` 的酒店存檔）都通過。
- 移植 Go 測試 5 項：敵方指令 10 走原版索引色演出並延後到死亡演出結束才接續、裝備收件人三項游標測試、能力設定每次開啟都要按三次。另補 7 項：敵人強度套用與恢復、欄位上下限與 Esc、當前能力寫回戰場與名冊、工具列能力鈕、速度選單兩項、執行紀錄輪替與崩潰紀錄。fd2-game 618 項、Clippy 通過；fd2-app release 建置與 Clippy 通過。
- 第 2 章祕密商店探針測試（`FD2_SHOP_PROBE_SAVE` 指向 `work/ch02-flow-20261017/input/FD2.SAV`）以 Go 行為改兩處期望值後通過：滿欄後要重選商品，成功演出期間名冊已寫回、金幣未扣。
- 能力設定編輯器與速度選單的畫面以暫時測試輸出 PNG 目視確認，看完移除。
- 30 章重播：在提交 `620b8c45`、`287958b9`、`a8e4bd49`（含 `5181c475` 的速度選單）的獨立 worktree 各重跑第 1～30 章，全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-{620b8c45,287958b9,a8e4bd49}/summary.tsv`）。重播會走商店購買、販賣與祕密商店，轉場改寫後結果不變。`71a31f0c` 的執行紀錄只在設 `FD2_RUN_LOG` 時啟用，重播沒有開，沒有另跑。

- 速度選單（#327）：工具列速度鈕照 Go `player_speed_controls.go` 展開選單，遊戲速度 1～4 倍、戰鬥動畫「跟隨」或 1～4 倍，選擇寫進設定檔。速度鈕標籤顯示實際生效的倍率。
- 商店與教會轉場（#324）：分給兩個子代理，各在獨立 worktree 照 Go 移植，主迴圈另派兩個審查代理拿 Go 逐段對照後合併。
  - 商店：服務選單、商品清單、確認框、收件人名冊、滿欄與無人可收訊息、裝備確認、販賣四組、獨立裝備名冊、轉讓三組，共 50 個 Go 函式。輸入處理照 `handleNativeShopInputState` 逐模式分派，換畫面一律先收框，`after` 裡換模式再開框；開框失敗時清空模式，與 Go 一樣落到舊版商店畫面。退回服務選單時游標依服務放在 0～3。
  - 教會：主選單收框、名冊、復活七個轉場、轉讓四個、能力值頁到指令頁的 14 格捲動，以及轉職清單與確認，共 48 個 Go 函式。服務面板的轉場放在 `native_class_ui_job`，主選單才用 `native_church_ui_job`，與 Go 相同，所以確認框的嘴形與脈衝要等開框播完才走。金錢不足只收是／否就換模式；復活成功時間軸 76 步。
  - 兩邊的畫面都不再畫 `msg`：Go 只在共用前段畫戰場短訊，教會與商店的全幅畫格會蓋掉它；Rust 原本另外畫在設施畫面上，進服務時還得先清掉。
  - 審查時改掉的兩處：子代理在教會狀態頁加了 HD 介面開著就 `todo!`、只開 HD 美術時狀態轉場也會走到 `todo!` 的路徑，舊版 Rust 不會停。改成照舊畫原生畫格，HD 疊層留給 R6。
  - 審查找到、這輪沒改的邊界差異（都不影響玩家狀態）：
    - 教會轉職或轉讓清單變空時，Go 畫 TTF 後備文字（`church.class_change.empty`、`church.empty_selection`），Rust 畫空的教會底圖。舊版 Rust 相同。
    - 商店某個原生畫面合成失敗但模式沒清時，Go 落到舊版商店面板，Rust 畫空的商店底圖。
    - 素材缺件時，Go 的金幣不足畫面與成功演出另檢查選項收合幀數、遮罩資源與畫格數，Rust 只檢查時間軸非空。
    - 獨立裝備面板收框，Rust 12 幀再加一張還原畫面，Go 是 `itemAnimStep` 12 步；尚缺 Go 每步實際畫幾張的證據。
    - 教會轉讓物品與復活名冊的道具素材，Rust 從商店素材取，Go 每次從素材包讀。

- 執行紀錄（#328）：照 Go `openRunLog`，Windows 預設啟用（`FD2_RUN_LOG=0` 關閉），其他平台 `FD2_RUN_LOG=1` 才啟用；舊檔改名 `fd2-run.prev.log`，新檔寫啟動行，之後記錄錯誤與狀態訊息的變化。Go 在 Windows 以 `SetStdHandle` 把行程 stderr 導進紀錄檔；Rust 改裝 panic hook，把 panic 訊息與回溯寫進同一檔（`PORTING.md` 的 `run-log-panic-hook`）。

- 在地化（#325，提交 `12c1bdb2`）：移植 Go `native_shop_locale.go` 其餘 7 個函式，接上 Go 的 16 處呼叫點。切到簡中、日文、英文（或 HD 擷取文字）時，商品清單、購買問句、要裝備嗎、滿欄、無人可收、金幣不足、販賣與轉讓訊息，以及收件人、販賣、裝備、轉讓與教會名冊都改畫譯名與譯文。教會名冊照 Go 只看語系。工具列與海報選單在非繁中語系改用 Go 的各語系文字。
  - 繁中下 Rust 工具列原有三個標籤與 Go 不同，使用者 2026-11-29 同意改回 Go 的文字：海報鈕「影像」、「漸層」、「重播」。海報選單標題維持「海報」，不加 Go 的「· F10」（功能鍵依定案移到工具列）。
  - 合成函式在 Rust 併進別的函式的，PORTING 仍標 `r8`（例如 `composeNativeShopSellRoster` 併進 `compose_native_secret_sale`）；Go 只在 HD 文字時換字型的販賣詢問屬 R6。
  - 驗證：移植 Go 測試 5 項（官方譯名放得進商品、名冊、轉職與訊息框，查無譯名時失敗），另補 3 項（en／ja 合成結果與繁中不同、商品名縮放、工具列標籤寬度）。fd2-game 626 項通過，三個探針通過；`12c1bdb2` 重跑第 1～30 章全數通過，與 `0abad3d5` 相同（`work/rust-parity-all-12c1bdb2/summary.tsv`）。

### R8 真缺口盤點（2026-11-28）

「R8 移植盤點」剩下的 361 個 `other`，加上只在 Rust 註解出現名稱的 31 個與 Go 正式碼沒有呼叫端的 11 個，逐一對讀 Go 與 Rust 的行為。分三組由 sonnet 子代理唯讀對讀，主迴圈抽驗關鍵判定後採用；另有 38 個 Rust 有同名函式的項目由主迴圈逐一確認不是 `todo!` 空殼。結果：

| 判定 | 商店 | 教會、整備、main.go 等 | 玩家外殼、指令演出 |
|---|---:|---:|---:|
| 已移植或併入別的函式 | 62 | 89 | 58 |
| Go 只有測試用到、不需要、HD | 1 | 22 | 19 |
| 工具 | 0 | 2 | 6 |
| 缺口 | 28 | 11 | 25 |
| 合計 | 91 | 124 | 108 |

缺口依玩家影響整理如下。

玩法：
- 敵方指令 10～12：Go `native_ai_execute.go:197` 有分派，Rust `execute_native_ai_action`（`main.rs`）沒有這一支，會以「指令 N 尚無執行入口」失敗即關閉。玩家施放的同一演出已移植（`start_native_command1012_presentation_target`）。哪些敵軍指令集含 10～12 尚未查。
- 商店購買滿欄訊息關閉後，Go 回商品清單（`native_shop_recipient_input.go:96`），Rust 回收件人名冊（`native_shop_transaction_ui.rs:75`）。
- 商店另有四處與 Go 不同，尚未逐項查證：
  - 裝備收件人選擇時左右鍵會移動（Go 不動）。
  - 購買滿欄訊息的姓名索引用 `party_roster` 的鍵（Go 用 `BattleFig + 1`）。
  - 隊伍資料不全時直接進「無人可收」（Go 回清單並顯示原因）。
  - 裝備購買在收框後才寫入名冊（Go 在建立畫格前，最終狀態相同）。

畫面：
- 商店 21 個轉場：購買、確認、收件人、滿欄、裝備確認、販賣、裝備名冊與轉讓的開場或收框。Rust 直接切換 `native_shop_mode`，不播轉場畫格；畫格合成在 campaign 層已移植，遊戲層沒有呼叫。
- 教會 10 個轉場：名冊、復活、轉讓、轉職的收框，以及能力值頁到指令頁的 14 格捲動。Rust 只播開框。

語系（切到簡中、日文、英文時）：
- 商店面板七個在地化合成函式沒有移植，購買清單、問句、訊息與收件人姓名仍畫原版繁中。
- 商店與教會名冊的譯名（`composeLocalizedNativeRoster`）沒有移植。
- 工具列的美術鈕與海報選單標籤固定繁中。

玩家外殼：
- 能力設定編輯器的介面（Go `player_balance.go` 15 個函式）沒有移植，工具列也沒有「能力」鈕。規則層與存檔側檔已移植，所以讀到含平衡設定的存檔會套用，只是沒有地方改。工具列定案（「R6 工具列設定入口」）沒有列這個功能，要不要做需要使用者決定。
- 戰鬥動畫速度選單：Rust 的速度鈕只循環遊戲速度，沒有寫入 `player_battle_speed`。
- 執行紀錄：沒有建立 `fd2-run.log`／`fd2-run.prev.log`，也沒有 panic hook，`trace_run_log` 永遠不寫檔。Go 的 Windows 版預設啟用。

工具（範圍歸 `fd2-tools`）：封包自我檢查 `FD2_PACKAGE_SELF_CHECK`（Go 三平台 CI 用它驗收）、輸入稽核與死亡稽核 JSONL、效能追蹤、截圖模式 32 項。

另外查到兩處不一致：
- 按鍵設定面板（`CONTROL_ACTIONS`）仍列出美術、音源、語言、音樂、字級、速度、海報、介面八個動作可改鍵。依工具列定案它們已沒有按鍵消費端。
- `native_command1_presentation.rs` 的工作型別沒有任何地方建立：指令 1 已併入指令 4／5 的建構函式，這是殘留的孤兒碼。

不是缺口的項目也列出，避免下一輪重查：
- F2～F11 功能鍵：依「R6 工具列設定入口」的定案移到工具列，只保留 F5／F9。
- 戰敗清理：`clear_defeated_battle_state` 先呼叫 `reset_action_overlay_lifecycle`，涵蓋 Go 另外清的指令 32～35、敵方道具、死亡獎勵與系統確認框。
- 工具列、海報選單與海報繪製：Rust 已重新設計（`player_toolbar.rs`、`player_poster_controls.rs`、`fd2-app/src/shell.rs`）。`PORTING.md` 的 `player-toolbar-deferred-r6` 一列已過時。

### R8 原版目前戰況：標題 CONTINUE 與戰鬥中存讀（RUNTIME-E1，2026-11-28）

標題選單第三項 CONTINUE 從原版 `FD2.SAV` 的目前戰況接續戰鬥（Go `native_continue_handoff.go`）。由戰役圖找出唯一對應章節的戰鬥節點，載地圖與單位，物化存檔裡的場上單位、持續隊伍、地圖計時與待命群組，驗證後發布到戰場；對不上就拒絕，不猜。

Go 以 `candidate := *g` 在副本上做完再整份換上。Rust 的 `Game` 不能複製，改成：
- 可能失敗的步驟都在區域值上完成。只有 `load_map` 必須寫進 `Game`，它改寫的 13 個欄位先移出保存，失敗時放回。
- 發布的檢查全部移到寫入之前，包括原生視圖狀態（Go 在最後的 `syncNativeMapView` 才檢查）。任何一步失敗，標題畫面維持原狀。

從 CONTINUE 進戰後，戰鬥中巢狀系統選單的兩項也接上：
- 存目前戰況（`buildNativeCurrentSaveStored`、`beginNativeNestedCurrentSave`）：在記憶體組好整份替換檔與確認框畫格，答「是」才原子替換並同步平衡側檔；寫入失敗改走「否」的回覆。先前 Rust 在這條路徑只回「來源或資產不完整，未寫入檔案」。
- 讀回目前戰況（`beginNativeNestedCurrentLoad`）：以目前戰場時鐘為種子，用同一個準備函式建好候選；準備完就把新地圖欄位移進候選、放回舊地圖，答「是」且收框結束才換上。Go 換上的是準備當下的整份 `Game`；準備到確認之間改過的指令環、系統選單、確認框與延遲都被發布裡的 `resetActionOverlayLifecycle` 歸零，兩邊相同。只有畫格計數、虛擬時鐘、確認框脈動與嘴形擁有者這類逐幀值，Go 會倒回準備當下，Rust 保留現值。

驗證：
- 移植 Go 測試 7 項：標題 CONTINUE 以原版 `FD2.SAV` 發布第一章（節點 `battle_ch01`、第 1 回合、游標 (8,17)、鏡頭 (1,13)）、直接發布、計時種子、讀檔私有候選、目前戰況組檔往返、預檢失敗不動檔、取消不寫而確認才寫。另補兩項：載入新地圖後才失敗時標題與舊地圖放回原狀，以及讀檔答「是」才換上地圖與戰場。
- 晚期與第 29 章候選的兩項 Go 測試需要外部存檔（`FD2_LATE_NATIVE_SAVE` 等），Go 同樣略過，沒有移植。
- 30 章重播走 START，不經過這三條路徑，用來確認沒有影響既有流程：在提交 `691bb965`（含 `e26f5c88` 與標題 CONTINUE）與 `cbed8876`（含戰鬥中存讀）的獨立 worktree 各重跑第 1～30 章，全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-691bb965/summary.tsv`、`work/rust-parity-all-cbed8876/summary.tsv`）。

### R8 除錯字、地圖與戰鬥的後備畫法（RUNTIME-E1，2026-11-28）

這一輪補的是原生素材或原生場景缺席時才走的畫法，以及 Go 的除錯字。

- Ebiten 除錯字：移植 v2.6.6 的 `ebitenutil.DebugPrint`／`DebugPrintAt`，原樣收錄其 6×16 字圖 `text.png`（SHA-256 `b88c6afcc98cf3a58fbb7cc938f4d0d0ff353ef54b2d42980a71f41e5d60868a`，Apache 2.0，授權全文在 `remake-rs/crates/fd2-game/third_party/`）。補回 Go `Draw` 30 處演出畫不出來時的除錯字、缺地圖訊息、F3 除錯列與 `FD2_UNIT_LABELS`；先前 Rust 以「由 `load_err` 顯示」略過的也一併補上。
- 0x24B4D 演出畫不出來時，Rust 原本沒有呼叫 `failNative24B4D`（Go 有）。`Draw` 與呈現回報兩邊都補上。
- 全螢幕攻擊畫面：沒有原生場景，或場景演完前奏與本體時，照 Go `drawBattleScene` 畫黑底、背景、原生 base 或 TTF 狀態欄（原生數值核心、框、血條、原版名字字模），再依陣營畫守方、我方台座與攻方三個 FIGANI 圖層；命中期間守方換成紅色剪影並套 phase 5 位移。
- 地圖：選中單位名稱、原生左下面板畫不出來時的 `drawUnitHUD`、沒有 sprite 時的 `drawUnit` 色塊。
- 指令環：`actionOverlayAnchor`、`drawNativeActionOverlay`（逐方向畫，缺格就停）與圖格缺件時的重製端四向圖示環。
- 標題：紅幕與標題淡入的預建調色盤幀缺漏時，照 `titlePaletteBlend` 的矩陣混色。Rust 畫布沒有 `ColorM`，改在 CPU 先算好一張圖。
- 第 23 張地圖的單位死亡演出（0x1DB65）建立同幀舞台：每次合成前以第 23 章 staging 鋪底，這一步也決定忠實畫面。Go 另凍結的 HD 輸入與摘要只給 HD 讀，留到 R6。

驗證：
- 移植 Go 測試 8 項（戰鬥圖層順序 4 項、指令環錨點與位移 4 項），另補 4 項重製端測試（無原生場景的攻擊畫面、除錯字圖、單位色塊與後備指令環、標題混色）。第 23 張地圖的死亡舞台沒有測具能進到入口，沒有補測試。
- 在提交 `92115d33`（含 `3c65f52f`）的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-92115d33/summary.tsv`）。

### R8 移植盤點（2026-11-28）

PORTING.json 的 `r8` 來自階段 0 骨架：沒有產生 Rust 函式的 Go 函式一律標 `r8`，之後移植的函式不一定回頭改狀態。本輪以 `tools/rust_porting_r8_inventory.py remake-rs` 比對 Rust 原始碼的 ``Go：`<檔>:<行>`，`func …(`` 註解，找出 87 個已移植卻還標 `r8` 的函式並改成 `ported`。目前狀態（同一工具，2026-11-28）：

| 類別 | 數量 | 說明 |
|---|---:|---|
| `hd` | 469 | R6 範圍 |
| `shot` | 32 | 截圖模式，120 範圍表歸 `fd2-tools` |
| `other` | 361 | Rust 沒有同名註解；可能真的沒移植，也可能改名或併進別的函式 |

`other` 是上限，不是缺口數。例如商店販賣在 `native_shop_ui/native_shop_sell_ui.rs` 重新組織，教會復活在 `native_church_ui/native_church_services.rs`，戰敗重開在 `restart_campaign_after_defeat`，名稱都與 Go 不同。要知道真正缺什麼，得逐檔對照 Go 的行為。`todo!` 從 107 降到 88，其餘多為 HD（R6）、截圖工具與重播測具。

### R8 後備介面與小型流程缺口（RUNTIME-E1，2026-11-28）

這一輪補的是缺原版素材時才會走的 TTF 後備介面，以及幾個只有晚期章節走得到的小流程。

流程缺口：
- 指令環在巢狀系統選單開著時，改用 `nativeNestedSystemOverlayState`；圖格或紀錄缺件時四向都不可用。
- 近似戰後節點按確認後前進（`continueApproximatePostbattle`）。
- 第 28 章戰後對話在戰場還沒有原生視圖時，以圖塊對齊的戰鬥鏡頭與游標物化視圖（`materializeInheritedNativeDialogueView`），不對齊或為負值就回錯。
- 戰鬥事件出錯時，原生章節結果進行中就以 `failNativeChapterResult` 擋住啟動。

後備介面：
- 戰場物品：原版面板畫不出來時改用八格 TTF 清單，Enter 只顯示訊息、不使用物品（0x20c6f 的效果／目標表未閉合）。
- 原生指令格：依 0x1CEED 的四列配置畫官方指令名稱，名稱以 1.0 倍起每次縮 0.02 放進 138 像素寬，縮到 0.6 倍以下仍放不進就回錯。
- 戰役介面：流程結束的 GAME OVER、choice 與城鎮的後備選單、ending 結語，以及商店、酒店、整備的後備版面。
- TTF 後備商店的輸入：Rust 原本在原生商店沒有啟動時只接受 Esc 離店，Go `main.go:5242` 的買賣流程沒有移植也沒有標記。現在補上買（選收件人、裝備類先詢問是否裝備，Esc 不裝備也成交、最後扣錢）、Tab 切到賣（選人、選道具，得 75% 價格）與逐層退回。Go 的 `shopReceiverIDs`／`shopSellIDs` 補名冊其餘成員時走 map，順序不固定；Rust 的名冊是 `BTreeMap`，依編號遞增。

驗證：
- 移植 Go 的 `TestApproximatePostbattlePreservesAuthoredIntermissionBoundary` 與 `TestOfficialCommandNamesFitNativeGridCell`（四語系各 35 個指令名放得進格子），並在 `TestNestedSystemOverlayUsesRuntimeSaveAndFD2SAVGates` 補上指令環狀態的分派。另補重製端測試：章節結果失敗、繼承視圖的對齊檢查、後備物品清單、後備商店買賣、六種戰役後備版面以真字型畫出。
- fd2-game 561 項、Clippy 通過；`todo!` 從 120 降到 107。
- 在提交 `e9e30299`（流程缺口）與 `de96dfce`（含其後三個後備介面提交）的獨立 worktree 各重跑第 1～30 章，全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-e9e30299/summary.tsv`、`work/rust-parity-all-de96dfce/summary.tsv`）。

### R8 玩家指令 9 演出（RUNTIME-E1，2026-11-28）

玩家指令 9 的地圖演出照 Go `startNativeCommand9PlayerPresentation` 移植（主證據 `docs/data/ida/fd2_command9_player_ai_presentation_ida.txt`）。開演出前先合成全部畫格，計畫、聲音或素材任一不合就不開：

1. 指令調色盤閃爍：依 `native_command_palette_flash.json` 的指令 9 相位改 DAC 第 0 色，底圖是目前地圖畫面。
2. 效果：目標身上疊 FDOTHER#6 的 27 格。效果段結束時才扣 MP、寫入傷害並推進亂數。
3. 數字：FDOTHER#5 的 22 格傷害數字；沒命中且目標在鏡頭內時寫 MISS 四個字。
4. 停 500 ms，交回基準畫面，續行一次。

派送分支接上 id 9。Go 的指令選單（`nativeCommandTargetSupported`）刻意不放行指令 9：目前只有敵方來源，沒有玩家取得途徑的證據（`docs/data/fd2-hd1-feedback-20261104.json`），Rust 照同樣做法，這條演出只由測試直接呼叫。HD 地圖凍結與 HD 幀屬 R6。

驗證：
- 移植 Go `TestModernHDPlayer9NativeSourcesMatchFullVGA` 的原版索引色部分：命中與不中各一次，27 格效果的圖層來源都是 FDOTHER#6 第 87 格起、位置 (24,−6)；MISS 依序寫 116、117、118、118 四個字形；每一格都與不經合成器的逐位元組重組相同。另補一項端到端測試，以正式呈現與 stepper 走完四段，確認 MP 與 HP 只在效果段結束時寫入，續行一次並交回基準畫面。
- fd2-game 553 項、Clippy 通過；`todo!` 移除 2 處、新增 HD 2 處。
- 在提交 `a302e345`（含天空之鑰 `9d67beec` 與玩家指令 9）的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-a302e345/summary.tsv`）。

### R8 第二十章天空之鑰演出（RUNTIME-E1，2026-11-28）

第 21 戰（map20）勝利後，隊伍湊齊六件材料（道具 0xD1～0xD6）時進入天空之鑰的成功臂，handler 在 0x242C9 呼叫 0x24336。這段演出的參數是寫死的原版契約（`IsRecoveredContract`），被改過就在動任何狀態前拒收。流程如下：

1. 預檢：FDOTHER#34 的 101 格逐格試解、ANI #0 的 96 格畫面與調色盤快照都要完整，並先算出捲動終點驗一次。
2. 捲動：鏡頭與絕對游標每步同移一格，先走 X 再走 Y，直到鏡頭在 (14,8)；每步重繪地圖。
3. FDOTHER#34：以第 0 格疊在地圖上當底，播第 1～68 格，每格等 3 個 BIOS tick，並推進一次 0x4DFCC 的調色盤相位。
4. ANI #0：96 格各帶自己的調色盤，每格 15 ms。
5. 白閃與還原：以地圖調色盤為基準整盤加 63 停 100 ms，再還原停 500 ms。
6. 尾段：換回地圖調色盤播第 69～100 格，最後一格的畫面與調色盤交回地圖，接著續行後面的 beat。

每一格都要畫過才推進。任何一步失敗都還原鏡頭、游標、地圖時鐘、畫面、調色盤與調色盤相位。本輪移植 `native_ch20_sky_key.go` 的 15 個函式，接上 beat、`Update`、`Draw` 與呈現回報。Go 的還原是閉包；快照含不能跨執行緒的 `NativeFrameInput`，Rust 改存快照結構再還原。HD 的天空之鑰世界凍結、預檢與 HD 幀屬 R6。

驗證：
- 移植 Go 的 `native_ch20_sky_key_test.go` 六項：分離素材符合契約、ANI 不完整時拒收、改過的 payload 在動狀態前拒收、演出失敗時完整還原地圖交易，以及第 21 戰兩臂的端到端測試。成功臂從勝利經過全部六個階段、相鄰兩段 ACTING、26 段原生對話、JOIN 24／23 到 `town_ch22`，天空之鑰（0x64）進入持續隊伍，存讀檔後隊伍不變；FirstFrames 的調色盤相位剛好推進 68 次。材料不足臂只播 14 段對話、不開演出也不給天空之鑰，同樣 JOIN 24／23 並存讀檔。這兩項以 `ch21.json` 的出戰順序建持續隊伍投影、直接進第 21 戰勝利邊界，屬 RUNTIME-E1，不代表一般玩家路徑。
- 測試 helper `tick` 補上 `stepNativeCh20SkyKey`，與 Go 相同。
- fd2-game 551 項、Clippy 通過；`todo!` 淨減 2 處（移除 4 處，新增 HD 2 處）。演出畫不出來時 Go 另印一行除錯字，Rust 照其他指令演出的做法由 `load_err` 顯示同一失敗。
- 在提交 `a302e345`（含天空之鑰 `9d67beec` 與玩家指令 9）的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-a302e345/summary.tsv`）。

### R8 地圖事件 61（RUNTIME-E1，2026-11-28）

第 26 章的地圖事件 61 是把控制中樞（道具 0xD0）放進機兵頭部、讓渥德加入。單位行動結束時停在 selector1 為 61 的格子上，`planNativeFieldEvent61` 先驗原版事件狀態與觸發者道具；驗不過就停止寫入並回錯。驗過之後：

1. 觸發者沒有控制中樞：只播 `ch26.json` 第 0 幕第 10 句（FDTXT2），不寫任何狀態。
2. 有控制中樞：先播第 11 句（FDTXT3），收框後以中性戰術重繪為底，把 FDOTHER#45 的 59 格逐格疊上去。每一格要畫過、且 BIOS tick 前進到計畫的延遲才換下一格。
3. 最後一格之後才提交：消耗控制中樞、事件狀態 12 設為 1、渥德的記錄寫進持續隊伍（JOIN 31），接著播第 1 幕的十句（FDTXT4），播完才結束行動。

全軍移動走到 selector1 事件格時暫停，交給事件 61 或 75 的擁有者，事件結束才續走；全軍移動的預檢也補上事件 61 的對白與圖格表。

本輪移植 `event61DialogueActions`、`beginNativeFieldEvent61` 後半、`beginNativeFieldEvent61Presentation`、`stepNativeFieldEvent61Tick`、`persistNativeFieldEvent61Join`、`drawNativeFieldEvent61`、`beginNativeSystemGroupMarchFieldEvent`，以及 `preflightNativeSystemGroupMarchEvents` 的事件 61 分支。Go 的走行續行以指標比對 `g.walk == walk`；Rust 的走行沒有身分，改以「同一個單位、仍停在全軍移動事件」判斷。HD 的 `modernHDFieldEvent61` 凍結、HD 世界與 HD HUD 屬 R6。

驗證：
- 移植 Go 的 `native_field_event61_test.go` 六項，從 `loadGame` 進第 26 章戰場：缺控制中樞只播 FDTXT2、攻擊後等全螢幕演出結束才觸發、使用道具後觸發、59 格演出後提交並寫入渥德、全軍移動暫停與續走、缺圖格表時兩個擁有者都拒收且不寫狀態。Go 在載入後才把 `FD2_ASSET_PACK` 換成空目錄；Rust 不能在行程中改環境變數，改由父行程組一份少了事件 61 圖格表的素材包給子行程。
- fd2-game 545 項、Clippy 通過；`todo!` 淨減 1 處（移除 5 處，新增 HD 3 處與演出畫不出來時的除錯字 1 處）。
- 在提交 `27974569` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-27974569/summary.tsv`）。

### R8 死亡獎勵滿欄替換（RUNTIME-E1，2026-11-28）

敵人死亡掉落的物品要給擊殺者，擊殺者八格道具欄已滿時，行動收尾開原版 0x1AA56 的丟棄提示。流程如下：

1. 以目前地圖畫面為底，對話框展開並問要丟哪一件（FDTXT#0x1B1）。
2. 選「否」或按 Esc：問句下方寫放棄訊息（FDTXT#0x1B2），停留後收框，道具欄不變。
3. 選「是」：對話框收起，開擊殺者的八格物品面板。方向鍵走原版選擇器，Enter 先在複本上試換，成功才記下這一格並收面板；面板收完才真正丟棄舊物品、把獎勵接在尾端。
4. 在選擇器按 Esc：面板收完後另開一個對話框顯示放棄訊息（0x1AB1F），道具欄不變。
5. 同一次行動有多筆獎勵時依序接手，全部結束才完成擊殺者的行動。

本輪移植 `runPendingNativeDeathRewards` 在物品面板之後的部分、`handleNativeDeathRewardItemInput`、`finishNativeDeathRewardItemClose`、`beginNativeDeathRewardSelectorCancel`、`finishNativeDeathRewardUI`，以及 `finishNativeSystemEndTurnChoice` 的死亡獎勵分支。HD 的 `modernHDFullReward` 凍結與綁定屬 R6，忠實模式下 `hd` 是 `None`。

驗證：
- 移植 Go 的 `native_death_reward_ui_test.go` 四項：選「否」與 Esc 不動道具欄、丟棄只在面板收完後提交、選擇器取消與兩筆獎勵循序接手、缺來源時失敗即關閉。前三項從 `loadGame` 進第一章戰場，以正式 `draw` 與 `update` 推進，環境變數在子行程設。
- fd2-game 539 項、Clippy 通過；`todo!` 淨減 3 處（移除 4 處，新增 HD 主題底圖 1 處）。
- 在提交 `89566a73` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-89566a73/summary.tsv`）。

### R8 戰場玩家狀態面板（RUNTIME-E1，2026-11-28）

在地圖上對單位按確認時，`inspectNativePlayerUnit` 讀該單位的原始記錄：+7 為 0x79 或 +0x1F 為 10 的特殊記錄直接吃掉確認鍵；非強制檢視且 +6 為 2、+5 bit7 為 0、+0x26 為 0 時照常選取；其餘情況開原版 0x17AED 的狀態面板。

- 開啟：以目前地圖畫面為底，面板 12 幀由小到大展開；停在能力值頁。
- 確認鍵：單位有指令列時，下半部先收 7 步再展開 7 步，換成指令頁；再按一次（或沒有指令列時）面板 12 幀收起，回到地圖。
- 每一幀都等畫過才推進（`drawn`），與 Go 相同。

本輪移植 `prepareNativeUnitStatusData`、`nativeUnitStatusData.compose`、0x17AED 面板幀合成（`native_church_status_ui.go` 的幀與區域函式）、`beginNativePlayerStatus` 與 `advanceNativePlayerStatus`。素材全部讀分離素材包，缺件時回錯誤、不開面板也不選取單位。HD 面板預檢（`preflightModernHDItemPanel`）屬 R6，`snapshotNativeStatusTransition` 只留忠實模式用到的轉場種類與頁別，`source`／`data` 複本隨 HD 欄位補。教會的狀態檢視在 Rust 走 `native_church_panels.rs` 的既有實作，Go 的 `beginNativeChurchStatus` 等教會入口仍是 `r8`。

驗證：
- 移植 Go 的 `TestNativePlayerStatusTwoPagesWaitForDrawAndRestore`、`TestNativeChurchPanelLifecycleMatches17AEDSchedules`，以及 `TestNativePlayerStatusGatesAndFailedResourcesDoNotSelect` 先前未移植的第三段（空素材包要失敗即關閉，在子行程設 `FD2_ASSET_PACK`）。另補一項用分離素材包真實資源開啟、翻頁到關閉的重製端測試。
- fd2-game 535 項、Clippy 通過；`todo!` 淨減 1 處（移除 2 處，新增 HD 預檢 1 處）。
- 在提交 `39a4de7c` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-39a4de7c/summary.tsv`）。

### R8 酒店讀檔（RUNTIME-E1，2026-11-28）

酒店服務 2 的四槽讀檔接上 `confirmNativeHotelLoadSlot`（Go `native_hotel_ui.go:259`）。有 `FD2_NATIVE_SAVE` 時走原版章節槽復原：該章在戰間 gate 表標成要整備（第 22～24、27～29 章）就切到 `load_blocked` 顯示 0x1DF，不寫任何隊伍狀態；其他錯誤只顯示訊息。沒有原版存檔時走 JSON 槽，成功後留在讀出的那間酒店並保持服務 2，Esc 再沿已編寫的邊回城鎮。復原與 JSON 讀檔本身早已移植，本輪只接上分派。

驗證：移植 Go 的 `TestNativeHotelLoadPublishesAtHotelThenReturnsThroughAuthoredTown`、`TestNativeHotelLoadRejectsEveryPreparationGateBeforeRosterPublication`、`TestNativeHotelLoadRejectsTamperAndMissingAuthoredReturn`、`TestNativeHotelLoadUsesJSONBoundaryReader` 與 `writeNativeRestoreFixture` 測具，Go 以 `t.Setenv` 設的環境變數改在子行程設。在提交 `9e624301` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-9e624301/summary.tsv`）。

### R8 可編輯法術後備：玩家施法確認與 AI 法術（RUNTIME-E1，2026-11-28）

這條路徑是重製端的可編輯法術後備，不是原版指令流程。玩家側在單位沒有原生指令列、或缺官方實體名稱與介面調色盤時，才從指令環開 `spells` 清單（Go `main.go:6071`）；AI 側由正規化規劃器給出 `spell_id`。兩邊都走 `SpellBook`／`CastArea` 交易，不含原版 0x1598A 的命令評分與索引色法術演出。

本輪移植的範圍：
- `confirm` 的施法分支（Go `main.go:7484`..`7543`）：施法距離與單體法術的陣營閘門、`CastArea` 結算、死亡獎勵、結果訊息，攻擊法術以首個命中目標接全螢幕攻擊演出。
- `executeAISpell` 與 `actorDisplayName`（`ai_spell_execute.go`）：目標、距離、法術列、MP 任一不合就在扣 MP 前回錯；`CastArea` 沒有結果時退回 MP。`ai_step_act` 失敗時寫 `load_err` 並停住 AI。
- `localizedSpellResult`（`locale.go:213`）。

Go 的 `g.rng` 為 nil 時，玩家施法會在 `CastArea` 擲骰處 panic。Rust 改在扣 MP 前寫 `load_err` 並保留選目標狀態，屬失敗即關閉的差異。

驗證：
- 移植 Go 的 `ai_spell_consumer_test.go` 三項與 `TestOfficialLocalesCoverSystemAndSaveMessages`，另補玩家施法確認兩項重製端測試（射程外、陣營不符、封咒、缺亂數都不動 MP 與行動旗標）。
- fd2-game 528 項、Clippy 通過；`todo!` 再減 2 處。
- 在提交 `86fec1b3` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-86fec1b3/summary.tsv`）。

### R8 玩家指令施放：指令 23 與傳送物品（RUNTIME-E1，2026-11-28）

傳送術（指令 23）和傳送物品（type 23）共用同一段目的地流程。選定目標後換成模式 6 的目的地選擇器，游標移到目標身上，Esc 退回指令格或物品面板。確認目的地時依序做：

1. 0x115b6 的落點判定：目的地不能有其他在場記錄，目標的移動成本列在該地形不是 20。
2. 在記錄複本上跑 0x2218A 交易，扣 MP、算經驗累加值。
3. 預算 0x22253 的消失段與出現段兩份演出。

三步都成功才開 0x1D6C8 調色盤前奏。前奏八個階段畫完才接消失段，出現段結束時才把記錄寫回，指令 23 再發經驗。任何一步失敗都不動 MP、行動旗標與目標座標。本輪移植 Go 的 `beginNativeCommand23Destination`、`nativeRelocationDestinationAllowed`、`applyNativeRelocationDestination`，以及 `applyNativeTargetItem` 的傳送分支。HD 的 `unitPresent`／`hdNext` 預檢串接屬 R6。

指令 0～35 中只剩 9 沒有玩家入口，和 Go 一樣不在選目標白名單裡；繪製段的 `todo!` 也只剩它的演出工作。

驗證：
- 移植 Go 的 `TestNativeCommand23FormalConfirmCancelAndFullPresentation`、`TestNativeCommand23InsufficientMPOrMissingArtIsAtomic`、`TestNativeRelocationUsesSeparateDestinationCursorAndMode6Legality`，以及三者共用的 `completeNativeUnitPresentGame` 合成測具。正式確認走完 96 個演出階段，中途目標確實離開地圖。
- fd2-game 522 項、Clippy 通過；`todo!` 剩 126 處。
- 在提交 `9274f12f` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-9274f12f/summary.tsv`）。

### R8 玩家指令施放：指令 10～12（RUNTIME-E1，2026-11-28）

指令 10～12 在地圖畫面上演出：三種取樣面依原版順序輪播 60 格，再播傷害數字，扣血在結果段才寫入。指令 11、12 先跑 0x2189A 的十次半徑前奏（第 22 章戰後也用同一段），前奏收尾才進主段並播主音效。本輪從 Go 移植建立函式與原版索引色繪製（`native_command10_12_presentation.go`）。

`start_native_2189a` 先前在 `native_cmd1012` 存在時直接拒收。Go 在這個情況只多凍結 HD 前奏用的地圖輸入、徑向 LUT 與穩定場景，錯誤也只記在工作上不擲出，所以原版路徑拿掉這道拒收；HD 欄位屬 R6。

繪製段剩下的 `todo!` 只剩玩家指令 9 的演出工作。指令 9 和 Go 一樣不在選目標白名單裡。指令 23 接在下一輪，見「R8 玩家指令施放：指令 23 與傳送物品」。

驗證：移植 Go 的 `TestNativeCommand1012FormalPlayerConfirmAndReturn`（10、11、12 各走一次正式確認，11、12 經 0x2189A 前奏，結束時 MP 扣掉法術表的消耗、選取與範圍模式都還原）。步進、回滾與前奏消失的測試先前已移植。fd2-game 519 項通過；`todo!` 剩 128 處。

在提交 `b512d2af` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-b512d2af/summary.tsv`）；第 22 章戰後的 0x2189A 也走這次放寬的入口。

### R8 玩家指令施放：指令 32～35（RUNTIME-E1，2026-11-28）

這四個指令走 0x27FC9 複合演出：九格前奏、施放者特效、FDOTHER 共用段（#65～#68）、地圖調色盤漸變，最後回到地圖畫面播尾段。Rust 先前只有步進與取消函式，本輪從 Go 移植建立函式與原版索引色繪製：

| 指令 | 共用段 | 地圖尾段 | 寫入時機 |
|---|---|---|---|
| 32 | #65，含共用尾段 | FDOTHER #6 受擊、閃爍、傷害數字 | 數字段第一格 |
| 33 | #66 | 回復效果、遮罩閃爍、回復數字 | 數字段第一格 |
| 34 | #67 | 三段效果、遮罩、數字（0x22721／0x22866／0x22997） | 各段數字的第一格 |
| 35 | #68，含共用尾段 | 三段效果、遮罩、數字（三次 0x22D1B） | 各段數字的第一格 |

交易後的地圖畫面在建立時就用戰場複本預先合成，演出到寫入那一格才換上；取消或失敗時亂數狀態與地圖畫面都還原。指令家族的發經驗函式補上 32～35。HD 複合畫格的綁定與繪製屬 R6。

指令 10～12 接在下一輪，見「R8 玩家指令施放：指令 10～12」。

驗證：
- 移植 Go 的 `native_command32_presentation_test.go` 4 項；33～35 的步進、回滾與取消測試先前已移植，本輪補上三者的原版素材端到端測試（`TestStartNativeCommand33／34／35PresentationUsesOriginalAssetsEndToEnd`）。
- fd2-game 518 項通過；`todo!` 剩 128 處。
- 在提交 `ec208d28` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-ec208d28/summary.tsv`）。

### R8 玩家指令施放：指令 24、28～30（RUNTIME-E1，2026-11-28）

這四個指令都走 0x276EC 衍生打擊：九格淡入前奏、施放者特效、BG.DAT 二十格背景滑移、目標受擊。Rust 先前只有步進函式，本輪從 Go 移植建立函式與原版索引色繪製：

| 指令 | 施放者 selector | 目標 | Go 來源 |
|---|---|---|---|
| 24 | 32 | 單體 | `native_command24_presentation.go` |
| 28 | 19 | 確認單位起算的效果範圍，每個目標八段受擊 | `native_command28_presentation.go`，畫格整批預先合成，掛在指令 29 的工作上 |
| 29 | 34 | 以施放者為中心的效果範圍，逐一滑移到每個目標 | `native_command29_presentation.go` |
| 30 | 18 | 選取前游標到確認游標的直線 | `native_command30_presentation.go`，共用指令 29 的建立函式 |

共用部分一併移植：戰鬥底圖組裝（`localizedNativeCommand24CapturedBase`）、指令音效庫檢查（`requireSeparatedCommandSounds`、`separatedCommandSound`），以及消耗亂數前的靜態來源預檢（`preflightNativeDerivedStrikeSources`）。HD 背景來源（`modernSplitStrikeScenery`）在原版路徑也照 Go 先跑，背景或平台幾何不合時在消耗亂數前拒收。HD 分割打擊的繪製與 HD 庫 stage 屬 R6。

完成回呼與 Go `main.go:7843`、`8123` 相同：傷害大於 0 才發死亡獎勵、面向游標、發衍生打擊經驗；指令 30 收尾另清掉選取前游標。

指令 32～35 接在下一輪，見「R8 玩家指令施放：指令 32～35」。

驗證：
- 移植 Go 的 `native_command24_presentation_test.go` 8 項、`native_command28_presentation_test.go` 3 項、`native_command29_presentation_test.go` 5 項、`native_command30_presentation_test.go` 4 項，另寫指令 24 走玩家入口的測試。原版標記的幀位、MP 與 HP 發布次數、晚期失敗整筆回滾、預檢失敗不動亂數都與 Go 的斷言相同；指令 30 的演出結果與純狀態的 `ExecuteNativeCommand30` 逐欄相同。
- fd2-game 511 項通過；`todo!` 剩 128 處。
- 在提交 `d172ff5f` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `0abad3d5` 相同（`work/rust-parity-all-d172ff5f/summary.tsv`）。

### R8 玩家指令施放：指令 1～8、13～22、25～27、31（RUNTIME-E1，2026-11-27）

Go 的 AI 與玩家共用同一個指令建立函式，差在計畫來源與完成回呼。Rust 先前只移植了敵方分支，指令 3、6、7 甚至明確拒收我方施放者。本輪照 Go 的結構把指令 2、3、5（含 1、4）、6、7、8、回復 13～16、尾段 20～22／25～27 拆成 AI 入口與共用建立函式：

| 項目 | 敵方 | 玩家 |
|---|---|---|
| 計畫來源 | 0x15311 選定的目標格（`nativeAIActionOrigin`） | 確認的目標；指令 6 以確認時的游標格為中心 |
| 死亡獎勵 | 每個結果都發 | 只發命中的目標 |
| 經驗 | 不發 | `native_command_experience` 依家族發 |
| 收尾 | 交給 AI 的後續 | 清目標標記、範圍模式回 1、結束選取 |

玩家的尾段 20～22、25～27 先播 0x1D6C8 調色盤前奏的八個階段；指令 17～19 用同一個前奏（`startNativeCommandPalettePresentation`，本輪移植原版索引色分支與繪製），八個階段都被畫面承認之後才跑 0x22721／0x22866／0x22997 交易。指令 31 沒有演出，確認即結算。

指令 24、28～30 接在下一輪，見「R8 玩家指令施放：指令 24、28～30」。

驗證：
- 移植 Go 測試 `TestNativePlayerFormalCommandEntryAndPresentation`（Go 測 3、4、5、7；Rust 另加 1、2、8，各兩種 +6 值）、`TestPlayerNativeCommand6CursorCentersThroughConfirm`（MP 1071、HP 4、亂數 33552 與 Go 相同）、`…Command13…`（回復 60）、`…Command17…`（八階段前不改 MP／AP，結算後 MP 6、AP 116）、`…Command20…`、`…Command25…`。指令 31 另寫 Rust 測試。
- AI 路徑重構在提交 `0abad3d5` 的獨立 worktree 重跑第 1～30 章全數通過，每章筆數與存檔 SHA-256 和 `ec0d4a50` 相同。fd2-game 490 項通過；`todo!` 剩 129 處。

### R8 30 章總表與玩家指令格（RUNTIME-E1，2026-11-27）

`tools/rust_parity_all.sh` 依 [`rust-parity-chapters.json`](../data/rust-parity-chapters.json) 逐章重跑。在提交 `ec0d4a50` 的獨立 worktree 上跑，素材指主工作區的 `remake/assets` 與原版分離包，第 1～30 章全部通過（輸出 `work/rust-parity-all-ec0d4a50/summary.tsv`）。第 22 章存檔 `3c7298cd` 與原版逐位元組相同；第 29 章產出的 `33c3d74d` 正是第 30 章的輸入槽。這是受控樣本的回歸證據，不代表樣本外的玩家路徑已移植。

玩家指令格（選「法術」後的原生指令格）先前整段是 `todo!`，打開就會中止。本輪補上指令格輸入、白名單、選目標候選與目標格、進入／取消選目標，以及確認時的共用游標閘門；指令家族的發經驗函式（`native_command_experience.go`）整檔移植。各指令的玩家演出入口逐一補：指令 0 的建立函式改成由呼叫端傳入完成回呼，AI 與玩家共用，玩家收尾另發經驗。其餘 ID 確認時留在選目標並顯示「玩家演出尚未移植」，Esc 回指令格。`todo!` 剩 131 處。

驗證：移植 `TestNativeCommandTargetFieldMaterializeAndReset`、白名單測試與 `TestPlayerNativeCommand0RunsIndexedPresentationThroughCursorConfirm`（缺抗性表、缺 FIGANI 出處都在交易前拒收；MP 發布 1 次、HP 7 次，與 Go 相同）。fd2-game 483 項通過。

### R8 一般玩家路徑補移植：系統選單、戰場快照與快捷鍵（RUNTIME-E1，2026-11-27）

30 章受控重播都通過，只代表樣本走到的函式已移植。產品碼仍留著 `todo!()` 樁，一般玩家走到就會中止；剩下多少一律以 [`tools/rust_todo_inventory.py`](../../tools/rust_todo_inventory.py) 現場產生，不在文件寫死。本輪從 151 處降到 134 處（R8 84→68、R6 65→64），照 Go 補上：

- 地圖操作：取消移動、選攻擊目標時 Esc 退回指令環、空游標 Esc／Z／Numpad5 輪流選我方單位（`cycleNativePlayerUnit`）。
- 系統游標選單（0x16F55）與巢狀選單（0x19DF7）：結束回合確認、系統選項切換（含音樂與 HUD 閘門 A）、離開遊戲確認、全軍移動、戰場資訊畫面。確認框共用一段建立程序，問句、兩組回覆與 10 格開場全部建好才收起命令框。
- 戰場快照（`battle_snapshot.go`，56「#303 戰場JSON快照」）：戰鬥中 F5 與巢狀選單存檔附快照，F9／LOAD 先正常進場再套用。Rust 的 `Game` 不能複製，能預先驗的都在複本上做；寫回後的視角或可操作檢查失敗時重新進入同一個戰鬥節點，結果與 Go 保留剛進場的狀態相同。
- 快捷鍵：F5、F9、F7 字級、F8 速度；工具列的字級與速度改呼叫同一個方法。

仍失敗即關閉、顯示 Go 的同一句訊息，不中止的有：

- 巢狀選單讀回目前戰況（`prepareNativeContinueFromCurrentSnapshot` 未移植）。
- 有原版目前戰況基底時的原版存檔（`buildNativeCurrentSaveStored` 未移植）。
- 含事件 61 的全軍移動（`event61DialogueActions` 未移植）。

HD 介面下的系統確認框與戰場資訊先畫原版索引畫格（HD 版屬 R6）；非繁中語系的戰場資訊目前仍是原版中文。

驗證：照 Go 移植 `TestNativePlayerCycleRawOrderSkipsEachGateAndWraps`、`TestSystemOptionsOverlayUsesExactCellsAndReturnsAfterFourClosePresents`、`TestPrepareNativeSystemInfoUIRunsTwelveOpenWaitTwelveClose`、`TestPrepareNativeSystemInfoUIFailsBeforePublicationWithoutRawCount`、`TestNestedSystemOverlayUsesRuntimeSaveAndFD2SAVGates`、`TestNativeConfirmationMouthMissingFrameFailsBeforeENDMutation`；新增 END 確認取消不結束回合、快照來回與阻擋、版本／節點／地圖不符時不改狀態。fd2-game 480 項與 Clippy 通過。Go 的第一關快照整合測試要先補 `fastForwardShotCampaign`，尚未移植。

### R6 HD 載入、記憶體與繪製尖峰（RUNTIME-E1，2026-11-27）

使用者要求 Rust 版優化圖片讀取與記憶體，載入或切換原版／HD 不要久等。先量再改，畫面結果不變：

- **HD 地圖世界圖重用**（`modern_hd_map_gpu.rs`）：原本每次 draw 都在 CPU 從零合成 1920×1200 世界圖，再包成新的 `Arc`，畫面靜止時外殼也每幀重傳 9 MB 貼圖。現在全部輸入（畫面計畫、人物圖與位置、橫幅）逐像素相同時沿用同一張；背景加地形層另外快取，只重疊人物、前景與介面。比對靠 `Picture` 的內容相等，不靠位址。
- **開場捲動與淡化**（`modern_opening.rs`）：`opening_viewport` 原本對 920 萬個位元組逐一做 f32 內插，改成以同一算式先算 256×256（淡化 3×256）對照表再查表，結果逐位元組相同。
- **開場預解碼**：解完一格就在背景執行緒解下一格，只多留一格。
- **開場不常駐壓縮檔**：載入時照 61 核對每檔 SHA-256 與 PNG 標頭，之後只留路徑；用到時重讀並再驗 SHA-256，檔案不見或被改仍是硬性錯誤。

量測工具：[`tools/rust_hd_load_measure.sh`](../../tools/rust_hd_load_measure.sh) 量載入器（release、每項獨立程序）；視窗流程用 `FD2_FRAME_TIMING=1 tools/rust_r6_theme_window.sh`，外殼每 60 幀輸出 update／draw／放置與 RSS，超過 50 ms 的幀另記一行；主題載入與切換時間在 `FD2_CUTSCENE_LOG` 的 `[theme]` 行。環境為 Docker `--cpus 4`、Xvfb 與 llvmpipe，主機另有負載，秒數只用來比較前後。

| 項目 | 改前 | 改後 |
|---|---|---|
| 載入器（release）秒數／記憶體高峰 | 2.1 秒／320 MiB | 1.4 秒／176 MiB |
| 第一次 F2 到套用（視窗） | 1.4～3.2 秒 | 1.2～2.1 秒 |
| 已載入後原版／HD 來回切換 | 0～1 ms | 0～2 ms |
| 超過 50 ms 的幀：首次 F2／冷啟動／序章來回切換 | 9／5／87 | 1／1／4 |
| 整個程式 HD 下 RSS 高峰（原版 650 MiB） | 1030～1072 MiB | 860～924 MiB |

剩下的尖峰都是一次性：HD 剛套用時開場第一格同步解碼（130～180 ms）、對白中切到 HD 的第一幀重建背景地形層（約 48 ms）、地圖第一次使用時整張地形解碼（START 進序章約 120 ms）。HD 地圖人物 125 組在載入時全部解碼，約 117 MiB，是載入器剩下最大的一塊；改成按需要先把載入時的幾何檢查延後，另案處理。

驗證：新增世界圖重用與全新合成逐位元組比對（含橫幅、範圍層、調色加亮與失敗後不沿用）、開場查表對照逐位元組算式、預解碼與跳格、載入後改檔報錯；`tools/rust_r6_opening.sh` 的 Go 差分 10 項（含開場呈現 173 格）通過；fd2-game 470 項、fd2-app 51 項與 Clippy 通過；視窗驗證 f2、cold、missing、toggle、interface-cold、no-font 全部 PASS。收據在 `work/rust-hd-measure-r1`、`r2` 與 `work/rust-hd-window-timing-r1`～`r4`。

### R6 工具列設定入口

使用者確認將美術、介面、音訊、語言、字級、速度、海報、全螢幕及按鍵設定移到工具列。保留 F5／F9 快速存讀檔與遊戲操作。

滑鼠移到遊戲畫面上緣即可顯示工具列。觸控同樣可從上緣開啟。工具列提供美術、標題介面、音源、語言、音樂開關、字級、速度、全螢幕、海報及按鍵面板。

Linux Bevy 發行組態建置及格式檢查通過。`work/r6-toolbar-20261122-r2` 用滑鼠驗證四種美術與介面組合，並比對按下 F2／F11 前後的標題畫面。`work/r6-toolbar-settings-20261122` 驗證偏好冷啟動、按鍵面板開關，以及音源、字級與速度保存。重跑入口為 [`tools/rust_r6_theme_window.sh`](../../tools/rust_r6_theme_window.sh)。

### R6 工具列語言與原生劇情對白

工具列依繁中、簡中、日文、英文循環。官方介面、對白及實體名稱清冊與法術顯示名稱先完成檢查，才套用並保存 `locale_id`。對白進行中會保留該句已編排的語系。非繁中對白依既有正式譯文、TTF 字寬及原生框位斷行與分頁，沿固定閉嘴頭像的節拍繪製。原生講者、控制碼、來源識別值及劇情動作仍取原始資料。

Linux Bevy（RUNTIME-E1）以 `tools/rust_r6_theme_window.sh` 的 `locales` 模式操作標題工具列。`work/r6-locale-window-20261122` 通過繁中至簡中、日文、英文切換，F4 保持英文設定，英文皇城首句可翻頁並續行。`locale-samples` 模式使用該輪保存的英文設定，驗證首個完成文字區冷啟動逐像素一致。日文及簡中從標題正常進入同一句並核對官方譯文。樣本用軟體 GPU、1280×800、原版美術、`FD2_SEED=4`。後三個重驗樣本使用遊戲四倍速設定，收據在 `work/r6-locale-samples-20261122-r2`。格式、Clippy、發行組態建置及 449 項 Rust 測試通過。

### R6 HD1 海報素材（DATA-READY）

沿 [61 的雙側海報規格](../knowledge-base/61-modern-theme-runtime-spec.md#hd1雙側海報正式接線conformed-scopedruntime-e1285)移植兩組圖稿的清冊、SHA-256、尺寸與不透明度檢查。整組驗過後才交付四張側欄，每張 296×900。內緣遮罩沿凍結 Go 版的分段漸層及預乘色彩規則。

`tools/rust_game_test.sh --release --quiet` 通過格式、Clippy 與 448 項回歸。唯讀掛載私人 HD 包後，在 Docker 以 `cargo test --offline --locked -p fd2-game --release --lib approved_posters_match_independent_crop_and_mask -- --ignored` 重驗正式素材。`FD2_REMAKE_ASSETS` 設為掛載的 `remake/assets`，`FD2_MODERN_THEME_PACK` 設為掛載的私人圖稿目錄。四張裁切圖及其 48 像素預設遮罩的 RGBA 雜湊均與獨立 Pillow 計算一致。

### R6 HD1 雙側海報

從上緣工具列的「海報」按鈕開啟選單。可關閉、切換兩組圖稿、調整內緣寬度及淡入時間，或重播淡入。偏好沿既有 `poster` 物件保存。Bevy 以兩張獨立精靈疊在乾淨地形或深藍底上，每側佔 132 邏輯像素。側欄點擊被排除，輸入以中央 640×400 為原點。HD 只從地形種子、當次色盤及地形圖層組合底圖，原版穩定地圖沿排程的地形階段取樣。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/<新收據目錄> '' posters` 重跑 Linux Bevy 視窗。`work/r6-poster-window-20261122-r2` 檢查兩組切換、側欄點擊、漸層及淡入偏好保存、冷啟動、關閉與缺件回退。1808×800 視窗下的中央標題背景為零像素差異。格式、Clippy、Linux 發行組態建置及 448 項 Rust 回歸通過。

`work/r6-poster-scenery-20261122` 用 `poster-scenery` 測具模式，從標題 START 走到皇城首句對白。以側欄內緣取樣確認標題沿深藍底，皇城在原版與 HD 美術下都改用乾淨地形，對白和人物仍在中央。此為 Linux Bevy 的正常玩家路徑抽樣（RUNTIME-E1）。其他平台與戰役場景未納入本次抽樣。

### R6 原生劇情古金對白框

沿 [61 的古金色對白框規格](../knowledge-base/61-modern-theme-runtime-spec.md#hd1古金色對話框conformed-scopedruntime-e1normal-start)共用工具列的介面偏好。選擇 HD 前先驗證既有 FDOTHER 格網、色盤及 48×48 材質。開框、穩定頁、收框各按原生格網界線定位，游標尾段不畫框。Bevy 以獨立邊帶疊在對白底圖上、HD 頭像下，沿既有畫面淡出與遮擋條件。地圖與頭像繼續由美術設定控制。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/<新收據目錄> '' gold-dialogue` 在 Linux Bevy 正常 START 到皇城。`work/r6-gold-dialogue-20261123` 驗證同一句的四種美術與介面組合。切換介面時文字區為零像素差異，兩種美術及英文翻頁後的對白上框像素相同。樣本為 1280×800、`FD2_SEED=4`、遊戲四倍速。獨立 1860×516 參考圖逐像素核對通過，450 項 Rust 回歸通過。本輪視窗驗證限皇城穩定頁及翻頁（RUNTIME-E1）。

### R6 標題讀檔槽與 HD 細框

標題 LOAD 接回四槽選取、確認和取消。原生中繼資料通過檢查時沿用原生索引畫格，章號 0 的 JSON 存檔走原有後備框。兩種畫面各用實際列位置接收滑鼠，鍵盤上下鍵在首尾槽停止。工具列 HD 介面以各自的尺寸及來源色盤疊上細框。JSON 保留半透明底，原生槽仍沿原字模。確認沿既有存檔驗證與還原交易，遇到尚未支援的戰場中途快照會留在選槽畫面。

從首章章界存檔還原時，沿用凍結 Go 版的劇本起始對白、三列分頁與頭像。這條路徑的對白也使用同一古金框材質，並跟隨說話者切換時的收展動畫。

使用 `FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/<新收據目錄> <章界存檔目錄> loadslots`，存檔目錄以唯讀方式掛載。樣本為首章 `battle_ch01` JSON 章界存檔，SHA-256 為 `089b077b8d334babd5d9f7005ff6ed6499ccb7987520a8f56d59e79bf3edb1d2`。測試以 1280×800、`FD2_SEED=4` 和遊戲四倍速執行。這次的原生版面樣本使用空槽。

`work/r6-loadslots-20261123-r9/json` 核對細框、空槽拒收、取消與首章讀檔。從工具列切換首章對白框時，框線像素改變，框內頭像與文字的比較區為零像素差異。視窗確認可以繼續到戰場，讀檔前後的存檔複本雜湊一致。此驗證屬 RUNTIME-E1。

原版 `FD2.SAV` 另用[第 2 章來源清冊](../data/parity-slots/ch02-manifest.json)中的酒店實存檔。標題 LOAD 拒收第二槽，取消後重開再選第一槽，成功還原羅德鎮。用同一份存檔的 dosgolem `town_loaded` 畫格比對，右側營帳區逐像素相同。工具列下方其餘畫面有 5,760 個差異像素，集中在索爾圖格。存檔複本的 SHA-256 維持 `540c3bc156ba94b2f0dd06ca83f6a0d8c6c6dd48c49621c73add3f839bfc118b`。這份 Rust 收據只涵蓋載入城鎮。

```bash
FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh \
  'work/<新收據目錄>' work/ch02-flow-20261017/input native-save \
  work/ch02-flow-20261017/original-startup-r1/checkpoint-0018.png
```

### R6 F11 標題介面（RUNTIME-E1，2026-11-22）

沿凍結 Go `modern_hd_title_interface.go` 的 FDOTHER #7 六個原生選單格、原生色盤與字型配置。預先驗證來源與字型，保留兩側選取標記、定位和閃爍，於選單中間以三倍畫布排繪 START、LOAD、CONTINUE。初版用 F11 保存 `interface_mode`，F2 保有獨立美術偏好。現行入口為工具列。讀檔槽見上一節，戰場介面另行接線。用正常 Bevy 視窗核對四種組合、缺字型、設定保存與冷啟動。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/r6-f11-title-20261122 work/r6-theme-toggle-20261122-r3` 通過 Linux Bevy 視窗測試。四種美術與介面組合通過，F11 切換前後的上方背景逐像素相同，兩種偏好冷啟動重現相同畫面。缺字型時原版標題像素相同且未寫設定。普通 START 與序章首句的 F2 切換仍通過。此輪使用 Noto Sans CJK 基底字型，區域字型家族仍待移植。

### R6 HD1 美術啟用與背景載入（RUNTIME-E1，2026-11-22）

依 Go `697c0913` 的 `player_theme_loader.go`、`player_shortcuts.go` 與 61 的 HD 主題包契約。第一個 F2 和 HD 美術設定啟動共用背景載入。繪製及輸入照常，成功後由遊戲更新套用，失敗留在原版並回報原因。切回原版時保留已驗證圖庫，重切不讀檔。F2 只寫美術設定，保留既有 F11 介面偏好。

此切片啟用已通過差分的開場、故事頭像、劇情地圖與戰場圖層。沿用各圖庫的清冊身份、雜湊、尺寸與按需解碼。在對白進行中只替換畫面引用與遮罩，保留頁次與節拍。物理攻防沿原生畫面。完整 HD 清冊、F11 與工具列依 #312 追蹤。

`FD2_RUST_TARGET=target-r5i bash tools/rust_game_test.sh --quiet` 通過格式、Clippy 與 446 項 Rust 回歸。`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-theme-golden-20261122` 通過十項 Go 差分，包含開場、頭像、故事對白、計時對白及地圖圖層。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/r6-theme-window-20261122-r6` 通過 Linux Bevy 視窗驗證。首次 F2 後開場持續更新，美術偏好落盤並保留原介面偏好。冷啟動以保存的設定進入相同 HD 標題畫面，兩張 X11 擷取逐像素相同，PNG 的 SHA-256 為 `99edd3b6e1f2b359fe3a8cb305baf1a2816f95f3c71a5b039ecf109600396d57`。缺包時拒收並抵達原版標題，設定檔沒有寫入。視窗測試使用正常 Escape 略過開場。標題上的再次 F2 曾等候逾時，普通 START 後的對白切換仍待視窗驗證。

標題重驗在 Bevy 視窗等到選單就緒。切換 START／LOAD 時，選單上方 1280×656 像素完全相同。F2 切回原版及再切回 HD，各自逐像素重現原版及 HD 標題基準。此前逾時保留在舊收據。Bevy 只在 HD 分層模式及介面像素連續相同時，沿用上一張介面貼圖。進出 HD 都會重新上傳介面，套用對應的透明度。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_theme_window.sh work/r6-theme-toggle-20261122-r3 work/r6-theme-toggle-20261122` 通過標題及序章重驗。普通 START 進入皇城首句對白，F2 來回切換地圖、人物及頭像，原版對白框與同一句台詞持續顯示。首次 F2、冷啟動及缺包驗證在同一執行檔的 `work/r6-theme-toggle-20261122` 通過。F11 與完整 HD 清冊仍依 #312 追蹤。

### R6 HD1 劇情走行與鏡頭滑動（RUNTIME-E1，2026-11-22）

沿 Go `697c0913` 的 `modern_hd_story_motion.go` 及規格 61。使用現行劇情控制器的座標、偏移、面向和節拍。HD 鏡頭投影到私有地格視圖，保留小數像素位移及原生角色落腳點。地形補足右側一欄與下側一列，再裁切到原生視窗。視差採原生每格水平 3 像素與垂直 2 像素的比例。地形與前景的原生索引色映射各照來源遮罩執行。

走行人物由原生 selector 確認圖源，四方向各用三拍。遮擋使用私有視覺座標。取樣只改候選幀，錯誤格網、錯誤鏡頭及缺圖在發布前拒收。輸入、完成回呼、原生索引位置及保存沿既有控制器。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-story-motion-20261122` 通過。皇城 map32 的四向走行、兩次轉向、雙軸移鏡及跟隨捲動合計八張 1920×1200 畫布，皆經 Rust `Game::draw` 與 Go 世界合成比對，單一色彩通道最大差值為 1。底圖像素雜湊、圖格及矩形完全相同。鏡頭兩組取樣使用原版 FDOTHER #16／#17 視差資料。圖層計畫和畫布比較紀錄的 SHA-256 分別為 `a4ed743d0d5753c0a007ef80165cc89bd5ccc005123b6bf17c133e18565662a8` 與 `f56276f3aee134ed945fa5276b6f57ef06091774d84d8a76ae4ee01f8477f067`。

測試確認繪製保留原生視圖與時鐘，走行完成回呼只執行一次，無效鏡頭或缺件保留上一份合成計畫。格式、Clippy、446 項 Rust 回歸與十項 Go 差分通過。此切片使用受控位置與原版介面。完整主題啟用、F2／F11 與一般遊玩仍由 #312 追蹤。[61 的走行和移鏡契約](../knowledge-base/61-modern-theme-runtime-spec.md#故事走位與插值移鏡hdconformed-scopedruntime-e1)

### R6 HD1 固定鏡頭的劇情地圖（RUNTIME-E1，2026-11-22）

依 Go `697c0913` 的 `hasModernHDStoryMapSource`、`prepareModernHDStoryMapFrame` 及規格 61 的故事載體契約。限定具有原生 `LOADCH` 載體、24×24 地格、原生視圖且鏡頭對齊的劇情場景。畫面使用同一場景地形、色盤、人物及前景，關閉戰鬥 HUD 與範圍。原生對白仍由獨立介面繪製。

候選載體讀目前已發布的劇情角色，沿用既有原生前景近似與時鐘規則。預備只操作複本，成功才交付 HD 繪圖計畫。角色名冊、索引工作區、VGA、DAC、相機與時鐘皆保留原控制器的發布邊界。缺來源或圖格時不發布畫面。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-story-map-20261122-r2` 通過。皇城 map32 採正式地形、人物、清冊及場景資料，在兩個固定鏡頭走 `Game::draw`。1920×1200 世界與 Go 的獨立 CPU 合成相比，單一通道最大差值為 1。兩側介面皆透明。重複繪製保留載體、名冊及時鐘，拿掉一張必要人物圖格時保留上一份合成結果。比較紀錄 SHA-256 為 `061f2c377f804421fca6574b4035bbfca8dddec7f49282236ae51f6c4a1081ee`。格式、Clippy、446 項 Rust 回歸與十項差分通過。

`FD2_RUST_TARGET=target-r5i FD2_GOCACHE="$PWD/work/gocache-r5i" FD2_R5P_MODES=opening bash tools/rust_r5p_layers.sh work/r6-story-map-original-20261122` 通過。原版美術從開場、START、序章到第一關的 10,372 個圖層擷取點與 Go 相同，含 8,408 張世界圖層及 72 張淡幕。序列 SHA-256 為 `40f0309d295e993f9c9a8c9fbafe4c95220c6883538e0f0ba486fa5f7a155ef0`。

完整 HD 主題載入與一般啟動仍由 #312 追蹤。[61 的劇情載體契約](../knowledge-base/61-modern-theme-runtime-spec.md#hd1首關出場名冊同步修正conformed-scopedruntime-e1)

### R6 HD1 開場視窗合成（RUNTIME-E1，2026-11-22）

沿 Go `697c0913` 的 `modernOpeningSource`、`drawModernHDOpening`、`drawTitle` 及 61 的開場與按需解碼契約。由原有排程決定 FDOTHER／ANI 資源、畫格、淡色、長卷裁切與調色閃動。ANI #0 沿用共用圖庫，紅閃仍由邏輯畫布持有。開始選單以 FDOTHER #7 的 HD 畫布為底，原介面選單項獨立呈現。[61 的開場契約](../knowledge-base/61-modern-theme-runtime-spec.md#hd開場素材與呈現契約) [61 的按需解碼契約](../knowledge-base/61-modern-theme-runtime-spec.md#hd主題包按需解碼conformed-scopedgo-版2026-11-21)

目前畫格以完整 1920×1200 交給 Bevy 線性取樣，只有長卷或色彩需要處理時才建立新畫布。相同畫格可重用貼圖。畫格若因延後檢查而拒收，下一畫格回到同幕原版圖。說明、啟動錯誤及非開場狀態依現有繪製分流。維持原有輸入、音效、開場時鐘與選單轉移。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-opening-view-20261122` 通過。以受控 HD 狀態走 Rust `Game::draw`，比較 Go 的 12 個 1920×1200 最終畫格。八格完全相同，四格的單一色彩通道最大差為 1。開始選單逐像素相同。比較紀錄 `rust-opening-view.txt` 的 SHA-256 為 `683f9c0068362ac93135973cd8e795800dbb944b7c49cb5679f59a32348c7e3c`。格式、Clippy、446 項 Rust 回歸與十項差分通過。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r5_app_frames.sh work/r6-opening-view-app-20261122 tools/rust_r5_app_scripts/letterbox-1500x850.json` 通過。Bevy 發行版原版美術回歸的 433 格與無畫面端相同，五張視窗截圖逐像素相同。完整主題載入、F2／F11 及正常 HD 啟動仍由 #312 追蹤。

### R6 HD1 戰場計時對白（RUNTIME-E1，2026-11-22）

沿 [61 的計時戰場對話規格](../knowledge-base/61-modern-theme-runtime-spec.md#2026-10-19-計時戰場對話透明圖層conformed-scoped限runtime-e1及明示槽普通輸入)及其 `timed_dialogue_followup_20261019` 收據。移植基準為 Go `697c0913` 的 `freezeModernHDTimedDialogue` 與 `drawModernHDMapFrame`。FDTXT_000 的經驗、升級及中毒訊息已由原生計時對白處理器供應。

戰場只有在唯一一則原生 `FFEC` 下框、已知零位移、五格收框且沒有走行或回合橫幅時才凍結 HD 背景。首次合成從當幀取世界與介面繪圖計畫，由對白處理器保有，接續畫格仍提交當次的原生戰場時鐘與工作區。五張開框、一張穩定格網及五張收框全部通過原生格網覆蓋預檢才發布。對白只疊覆蓋區內的索引像素。缺錯格網時回報錯誤，處理器離場時釋放快照。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-timed-dialogue-20261122` 通過。以正式 FDTXT_000 及 FDOTHER #5 比對五張開框、三頁升級訊息與五張收框。13 張 RGBA 畫格與 Go 逐位元組相同，序列 SHA-256 為 `89e33c5ff45025dce851f1c79aa4d64b931250f3f180356e6e6090a53af73b0f`。Rust 戰場繪製入口證實原生時鐘及候選背景更新時仍沿用首次 HD 畫面，收框後恢復即時戰場。錯誤格網不發布快照。格式、Clippy、445 項 Rust 回歸與九項差分通過。

本輪驗證使用原版介面與受控的升級狀態。完整 HD 主題、F2／F11、普通輸入與原版 DOS 對拍依各自閘門。

### R6 HD1 對白遮罩與頭像視窗呈現（RUNTIME-E1，2026-11-22）

依 Go `697c0913` 的 `freezeModernHDStoryDialogueMasks` 與 `DrawFinalScreen`。原生對白合成器在索引 0 及 255 的底圖各重跑一次。同座標輸出相同即保留該處覆寫，可辨認索引 0 的真實寫入。開框與收框逐格保存遮罩。穩定頁包含全部逐字畫格的寫入聯集。遮罩依階段、頁碼及畫格選用。分頁捲動或缺少遮罩時沿用完整原生幀。

Bevy 將已驗證的 480×480 頭像以線性取樣疊在邏輯介面之上，沿原生 160×160 顯示位置及視窗縮放。全黑／全白、說明或模態狀態依 Go 抑制頭像。畫面淡出以相同的亮度縮放頭像。驗收比較 Go 的遮罩像素與最終座標，再核對 Rust 的對白畫布與視窗回歸。本切片的對白遮罩驗收範圍為一般繁中原生對白。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-dialogue-masks-20261122-r2` 通過。以正式對白綁定的四種控制碼及兩個收框位移（0、37），核對 138 張開框、穩定頁與收框的 RGBA 遮罩。Go 與 Rust 逐張相同，序列 SHA-256 為 `faeffaa87a7bc375195894532290d6d6e6fe9e5173b9f10f820266d29b088922`。兩側使用 HD 美術與原版介面。Rust 另核對索引 0 的不透明寫入、背景保留及分頁捲動的完整原生畫格。格式、Clippy、444 項 Rust 回歸與八項差分通過。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r5_app_frames.sh work/r6-dialogue-app-20261122 tools/rust_r5_app_scripts/letterbox-1500x850.json` 通過。原版美術的 433 個畫格與無畫面端相同，五張 1500×850 視窗截圖逐像素相同。480×480 圖源、原生頭像矩形、淡出及遮蔽另由執行期測試核對。HD 主題啟用後的視窗截圖、其他語系與 F2／F11 仍待驗收。

### R6 HD1 故事頭像清冊與對白接線（RUNTIME-E1，2026-11-22）

依 Go `697c0913` 的 `loadModernStoryPortraitSetWithProgress`、`drawNativeStoryDialogue` 和 `presentNativeStoryDialogueFrame`。候選主題核對 80×80 與 480×480 頭像的講者 ID、靜態閉嘴畫格、清冊契約、PNG 幾何、SHA-256 與完全不透明。480×480 選配集合若存在，講者須與 80×80 集合一一配對，整批驗過才交付。

穩定對白依原生 control 取得頭像矩形。在原生索引背景上疊 80×80 頭像，並交付同位置的 480×480 最終呈現描述。開框、收框與對話進度沿既有原生排程。驗收逐格比對 Go 的正式圖包，並抽樣上下框的疊圖與透明度拒收。HD 世界遮罩、480×480 最終呈現與主題啟用依各自 R6 接線。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-story-portrait-20261122-r2` 通過。正式圖包 44 對頭像在兩種解析度的 RGBA 雜湊逐格相同，序列 SHA-256 為 `c9001c9ade4ebbe1e28a0b3fa9de71399670879e297611a5cdf9771b330fda49`。Go 測具同時讀取旅館與教會場景，保留正式場景與頭像的配對驗證。Rust 以受控對白驗上框、下框、開框與收框的像素，並驗清冊缺件、重複、雜湊、尺寸及透明度拒收。格式、Clippy、442 項 Rust 回歸及七項差分通過。

### R6 HD1 戰場圖源接線（RUNTIME-E1，2026-11-22）

依凍結 Go `697c0913`、[61 的 FDICON 契約](../knowledge-base/61-modern-theme-runtime-spec.md#fdicon-地圖人物-12-格契約)與既有地形按需解碼。正式人物清冊須為每個有原版來源覆寫的圖組提供 24×24 與 144×144 圖格。核對角色清冊的大小、透明度、SHA-256、三拍／十二格規則、重複關係、置中與落腳點。115% 的角色沿原落腳點放大，平手取偶數。使用原生 FDICON 選格的空白畫格規則。

候選主題只能整批收入已核對的人物及地形。在戰場繪製交易中，依地圖索引與當前 FDSHAP 圖庫取地形。首次取用解碼並核對原版遮罩，沿用最近兩張地圖快取。解碼或透明度不合時該地圖回退原生底圖，檔案被更換、缺失或原版遮罩不符則拒收。驗收以正式素材比對 Go 取圖與 115% 矩形，再由 Rust 戰場入口抽測兩圖的地形及人物。整套主題啟用與切換沿既有 R6 閘門。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-map-art-20261122-r2` 通過。正式圖包共 125 組、1,455 對人物圖格，24×24 與 144×144 的像素及四組 115% 的落腳矩形與 Go 逐筆相同。序列 SHA-256 為 `550337549ab5b36b83b5f663f55e59af76f36f492bf56f5738cb286946ffd3b9`。原始地圖索引 0 與 9 的受控 `draw_field` 各取得 104 筆 HD 地形指令和一筆 HD 人物指令，索引 9 使用原版 FDOTHER #15 輔助底圖。格式、Clippy、440 項 Rust 回歸與六項差分通過。

### R6 HD1 戰場圖層合成（RUNTIME-E1，2026-11-22）

依凍結 Go `697c0913` 的 `prepareModernHDMapFrameStageLayout` 和 `drawPreparedModernHDMapFrame`。戰場使用同一批候選時鐘、色盤、地格及單位。底圖讀獨立的地形工作區，原生整幀和 HD 圖層一同通過後發布。普通步進、北移和靜止沿各自的原生排程。範圍與介面使用兩種底色辨認覆寫，保留零索引與同色寫入，拒收目的地相依的寫入。

完整解析度畫布依序畫底圖、HD 地形、範圍、人物、前景與場景覆蓋。普通介面使用獨立的 640×400 畫布。指定在介面上方的覆蓋則在世界畫布合成 HUD 後再畫。所有物件依照原視窗裁切。驗收以 Go 正式繪圖讀回 RGBA 比對兩種覆蓋順序，並確認正常戰場合成的原生狀態與失敗交易。主題載入、畫質衍生圖與各劇情演出依各自的 R6 入口驗收。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-map-layers-20261122` 通過。以固定圖層、非整格裁切、半透明前景及 HUD 圖片跑 Go 正式繪製。兩種覆蓋順序的 1920×1200 世界及 640×400 介面全畫布 RGBA 逐位元組相同，雜湊序列 SHA-256 為 `bc09a12b106d95872dca48787509c2b57540a627553869cd0188a05d12ba654e`。以固定戰場素材走 Rust `draw_field`，核對 DAC、時鐘、循環、工作區與 VGA，並驗缺件時保留前一畫格及原生狀態。格式、Clippy、438 項 Rust 回歸與五項差分通過。

Bevy 以線性取樣顯示世界，再疊 640×400 介面。目前 HD 地圖合成採完整解析度 CPU 路徑，固定尺寸的原版 GPU 合成照原設定運作。此收據涵蓋受控畫格及戰場入口。主題載入、F2／F11、兩種衍生畫質、獨立 HD HUD 圖源與劇情演出另依 R6 驗收。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r5_app_frames.sh work/r6-map-layers-app-20261122 tools/rust_r5_app_scripts/letterbox-1500x850.json` 通過發行建置以及原版美術視窗回歸。無畫面驅動端與 Bevy 的 433 幀雜湊相同，五張視窗截圖逐像素相同。

### R6 HD1 地圖人物與前景繪圖計畫（Go 對照通過，2026-11-22）

依 Go `697c0913` 的 `buildModernHDMapUnitRegionPlan`、`buildModernHDMapForegroundRegionPlan` 與 `prepareModernHDMapFrameStageLayout`。人物沿用 fdicon 的槽位、動作畫格、位移與原生寫入遮罩，空畫格不產生命令。前景沿用原生重繪資格、相鄰格、原生選格與透明遮罩。遮罩中的同色寫入仍遮擋下層，目的地重映射區維持透明。原生前景與 HD 前景共用工作位址、六倍矩形與色盤路徑。

地圖繪圖計畫依繪製階段分別讀取範圍模式改寫前的地形和改寫後的前景地格。前景只取與用途相符的 HD 畫格，缺件沿用已解碼的 24×24 原生前景。人物 HD 畫格缺件或尺寸錯誤、前景來源不完整、色盤或位址異常均拒收整份計畫。驗收對照 Go 的人物與前景計畫，另與 Rust 原生寫入逐像素比對。正式視窗仍須接上主題交易與圖層合成。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-map-geometry-20261122` 通過。固定輸入涵蓋 1,568 組人物與 96 組前景，包括動作、鏡頭位移、色帶、前景資格、查色表和工作區邊界。Go 與 Rust 的指令序列與前景像素雜湊逐筆相同，序列 SHA-256 為 `1b96cbc30c193340809a2a36fbbd2f6b428465f8c6c9addec1c470f7900e00fb`。Rust 原生工作區的寫入對照、改寫前後地格及 HD 用途後備通過。格式、Clippy、436 項 Rust 回歸及前批正式素材差分也通過。

### R6 HD1 地形調色與座標投影（Go 對照通過，2026-11-22）

依凍結 Go 版 `697c0913` 的 `terrainColourContext`、`modernTerrainHDAsset.shade`、`buildModernHDTerrainRegionPlan` 與 `prepareModernHDMapFrameStageLayout`，沿用已核對的 FDSHAP 畫格、遮罩、索引色、地形選格器及原生工作位址。色盤與查色表須各有 256 項。`BlitMode == 0xff` 使用目前色盤，其餘經查色表取色。以四個最近原版色的加權 RGB 差值調整 HD 像素，保留透明像素、同色免重算及全黑／全白收斂。RGB 插值屬現代美術規則。每格保留三種調色結果，原始色盤變更時重建權重。

繪圖計畫依原生座標輸出可見的地形畫格、原工作位址、HD 矩形與像素；缺少替換畫格時留給原生底圖。畫格選取沿用原生翻格與循環參數。視窗使用原生範圍與六倍縮放；向北移動沿用 `native_up_step_layout`，裁切只剔除完全離開視窗的畫格。無效區域、缺少控制記錄及寫入位址越界回報錯誤。驗收以正式 HD1 圖包對照 Go，抽測靜止與北移六拍、原始／重映射色盤及裁切。完整地圖合成與主題發布由後續執行期接線處理。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-terrain-plan-20261122` 通過。三張地圖使用正式 HD1 畫格及固定測試色盤與地格排列。靜止、北移六拍及窄視窗合計 2,385 筆繪圖指令，Go／Rust 的畫格、工作位址、矩形及 RGBA 像素雜湊逐筆相同，序列 SHA-256 為 `2eb94c4c3b4d9889177aa01c91141291fc5bd1dfbd0b2b75f15df5d02dc582d7`。33 張地圖共 3,983 格的取圖差分、開場與共用圖庫複驗通過。格式、Clippy 與 433 項 Rust 回歸通過。另驗色盤長度、透明度、全黑／全白、快取淘汰、地形選格及工作區越界。

### R6 HD1 地形清冊與按需解碼（DATA-READY，2026-11-22）

依 [61 的按需解碼契約](../knowledge-base/61-modern-theme-runtime-spec.md) 與 Go `697c0913` 的 `modern_hd_terrain.go`。清冊 SHA-256 為 `ea41e4b9a9d656f707a4f05c7eb64ddf36f0bbbeaee55ea1ff085b2f067988f1`，其中 492 筆地形登錄涵蓋 33 張地圖、3,983 個畫格。每格保留地圖 ID、原生畫格索引及地形或前景用途。

載入清冊時核對身分、索引、重複登錄、逐檔 SHA-256 和 144×144 PNG 標頭。首次取用以最多三條工作流解碼，同 SHA-256 共用像素，驗過原版 FDSHAP 遮罩與索引色後才交付整張地圖。每個來源路徑在首次使用及快取淘汰後都重驗。解碼或透明度異常讓該地圖退回原版，檔案變動和原版遮罩不符回報硬性錯誤。最近兩張地圖保留解碼結果。驗收比對全部 Go 畫格與原版遮罩，另驗地圖整批拒收、共用與淘汰。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-terrain-20261122` 通過。33 張地圖的 3,983 格畫面、用途與原版索引色集合逐格相同，序列 SHA-256 為 `fbbffed2e8cafd31ca8c9ff65f3a38e285e308a134dc91acd50534c393a8e974`。原版資料由 `load_separated_fdshap_bank` 核對 `FDSHAP.DAT` 識別與來源雜湊，再驗各格透明像素及分離遮罩。開場 173 格與天空之鑰 196 格重跑通過。格式、Clippy 和 431 項 Rust 回歸通過。

同內容但不同檔名在首次解碼及重載時各自驗 SHA-256。Go 的冷載入只重驗各 SHA 群組的代表檔，兩版正式素材輸出相同。快取淘汰會釋出地形圖庫持有的像素，原版圖庫仍為同一份時重用已驗索引色集合。

### R6 天空之鑰共用圖庫（DATA-READY，2026-11-21）

依 [61 的按需解碼契約](../knowledge-base/61-modern-theme-runtime-spec.md)及 Go 提交 `697c0913` 的 `modern_hd_sky_key_assets.go`。同一份正式清冊登錄 ANI #0 的 96 格和 FDOTHER #34 的 100 格。分離素材的原始中繼資料 SHA-256 分別是 `7822c022…6313`、`49b732cb…e25c`。FDOTHER 原版第 0 格只核對來源，HD 從第 1 格開始。

入場驗證來源、製圖計畫、幾何和每格 PNG 雜湊。取圖時再讀同一路徑並核對雜湊，每庫保留最近使用的三張，以內容雜湊共用已解碼的唯讀畫格。ANI #0 的全不透明與黑幕條件、FDOTHER #34 的透明與不透明像素覆蓋均逐格驗證。像素檢查不符時退回該庫的原版畫格，檔案缺失或改動屬硬性錯誤。原版驗證使用分離素材的索引畫格、遮罩與 VGA 色盤。完成條件是兩庫逐格比對 Go 取圖、核對原版來源與測通錯誤邊界。這次接到開場資料入口，畫面與 F2 依完整主題交易接線。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-sky-key-20261121` 重跑開場 173 格與共用圖庫 196 格。兩份序列分別與 Go 一致，共用圖庫序列 SHA-256 為 `983e940824caf698cd8ef0fc9389982a80cac298651fb6c6f7157c29cbceb729`。原版核對涵蓋 FDOTHER #34 的 101 格和 ANI #0 的 96 份索引畫格及色盤。負向測試覆蓋快取命中時缺檔、超出索引、快取淘汰、同一 PNG 對應不同黑幕條件與原生資料改動。

開場取圖直接使用天空之鑰的 ANI #0 圖庫。Rust 以共享的唯讀 `Arc<Picture>` 保護快取像素，持有者修改時會複製。重新解碼時仍核對先前的像素雜湊。第二十章繪製和 HD 世界預檢待接入播放器。

### R6 開場 HD 清冊與逐格解碼（DATA-READY，2026-11-21）

依 [61 的按需解碼契約](../knowledge-base/61-modern-theme-runtime-spec.md) 和凍結 Go 提交 `697c0913` 的 `modern_hd_opening.go`。清冊 SHA-256 為 `ea41e4b9a9d656f707a4f05c7eb64ddf36f0bbbeaee55ea1ff085b2f067988f1`。本切片涵蓋 `opening_presentation_hd_set` 的 12 組、173 格。共用的 ANI #0 另有圖庫與黑幕契約，整套主題要等該圖庫及其餘角色驗證後才可發布。

載入端核對清冊身分、圖組來源、形狀、檔名、來源雜湊、製圖計畫與 PNG 標頭。每條登錄路徑都讀檔並驗 SHA-256。組內相同 SHA 共用壓縮位元組。取圖時才解碼，檢查尺寸和全不透明，保留目前一格。延後檢查失敗時整組退回原版並通知一次。驗收以 Go 正式取圖所解出的像素比對整套清冊，另驗缺件、錯誤雜湊、路徑、重複圖組、截斷圖及非全不透明的拒收邊界。此載入層不改存檔或 DOS 原版行為。

`FD2_RUST_TARGET=target-r5i bash tools/rust_r6_opening.sh work/r6-opening-20261121` 通過。Go 與 Rust 的 173 格像素雜湊逐格相同，序列 SHA-256 為 `02baa600964a9fcf88db55b6d5c169593979d094a8d539a0fdce7a9e224c1f2a`。Rust 的三項邊界測試與 Go 的八項清冊反例通過。16 位元 PNG 以完整 alpha 判斷不透明。`tools/rust_game_test.sh` 的格式、Clippy 與 427 項測試通過。收據只保存雜湊及測試紀錄，私人素材以唯讀掛載。

Rust 開場載入與取圖已可由測具驗證。共用 ANI #0 已接到取圖端。完整主題交易及開場繪製接線後，再驗證 F2 和視窗畫面。

### 2026-11-13 R0 起步、R1 第一個切片：`fdsave`

| 項目 | 結果 |
|---|---|
| 映像 | `fd2-rust:1.99.1-r1`，由 [fd2-rust.Dockerfile](../../tools/docker/fd2-rust.Dockerfile) 建置，rustc 1.99.1（58cf8f9c3 2026-10-13） |
| workspace | [`remake-rs/`](../../remake-rs/Cargo.toml)，edition 2024，`unsafe_code = "forbid"`，rustfmt 120 欄 |
| 移植 | [`fd2-formats::save`](../../remake-rs/crates/fd2-formats/src/save.rs) 與 [`keyboard`](../../remake-rs/crates/fd2-formats/src/keyboard.rs)，錯誤訊息與 Go 版逐字相同 |
| 第 1 層 | Go 的 19 項測試全部移植，另加驗證橋竄改與錯誤文字 2 項，共 21 項通過；Go 版 nil 指標拒寫一項由 Rust 型別排除 |
| 第 2 層 | [Go 黃金匯出工具](../../remake/cmd/fd2-golden-fdsave/main.go)以 PCG 種子 20261113 產生 192 個隨機與結構化案例，另加 12 份真實 FD2.SAV，共 204 案例逐欄相符 |
| 黃金檔 | `work/rust-build/golden/fdsave-v1.json`，SHA-256 `c12a72e270685de3bd579b1ff4ca288722ad58eed9623f3e0a1829f1c7436070`，同輸入重跑兩次相同；真實存檔清單在同目錄 `fdsave-saves.txt` |
| 反向檢查 | 把一個案例的 selector slot 改掉，差分測試精確報出 `case 7 result.continue.selector[0][1]` 並失敗 |
| 覆蓋 | 161 案例解碼成功、43 案例校驗失敗、6 案例大小錯誤；28 案例 CONTINUE 通過且驗證橋成立，其餘涵蓋各類拒收訊息。HUD 錨點 `0xf2` 分支沒有隨機案例命中，由第 1 層測試覆蓋 |
| 第 3 層 | 本切片沒有新增原版對拍；fdsave 的原版證據沿用 Go 版既有收據 |

重跑：`tools/rust_golden_fdsave.sh $(cat work/rust-build/golden/fdsave-saves.txt)`。clippy 以 `-D warnings` 無警告。

下一步：R0 剩下的 Bevy 最小視窗、Xvfb 截圖、CJK TTC 字型與 OGG 播放可行性，以及 R1 其餘六個格式套件。

### 2026-11-13 R0 完成：Bevy 可行性

收據：[rust-r0-probe-20261113.json](../data/rust-r0-probe-20261113.json)，探針 [r0_probe.rs](../../remake-rs/crates/fd2-app/src/bin/r0_probe.rs)，重跑 `tools/rust_r0_probe.sh <輸出目錄> <TTC> <OGG>...`。

| 項目 | 結果 |
|---|---|
| 版本 | Bevy 0.20.1、wgpu 30.0.2；映像 `fd2-rust:1.99.1-r3`（加入 wasm 目標、ALSA null 裝置、`libxkbcommon-x11-0`） |
| 視窗與截圖 | Xvfb＋Mesa llvmpipe（Vulkan）開啟 1280×800 視窗並截圖；同輸入兩次截圖 SHA 相同 |
| 整數倍最近鄰放大 | 中文字框外 934999 個像素全部等於 640×400 測試圖 2 倍放大的預期值 |
| 中文 TTC | Bevy 0.20 改用 parley／fontique，TTC 字型集合可直接載入；以家族名稱與直接載入兩種方式都排出正確字形，不需拆成 TTF |
| OGG | FM 音樂與原版音效完整解碼，聲道與取樣率與 ffprobe 相符；兩個播放器都建立了 AudioSink（容器內是 null 裝置，沒有人耳聽辨） |
| wasm | `wasm32-unknown-unknown` 可編譯（120 MB，未處理） |

待查：OGG 解碼長度與 ffprobe 有小差異（音樂少 0.088 秒、音效多 0.003 秒），R5 要和 Go 版解碼器逐樣本比對；wasm 的 bindgen、瘦身與瀏覽器執行留到 R7；軟體繪圖只證明可行，不代表 Windows 實機幀率或閃爍行為。

### 2026-11-14 R1 進行中：格式模組移植

R1 改由子代理平行移植，每個子代理在獨立 git worktree 工作；主代理審查差異、在主 checkout 重跑黃金差分確認 SHA 相同後，以 squash 合併。

| 模組 | Go 測試移植 | 黃金差分 | 黃金檔 SHA-256 |
|---|---|---|---|
| `archive`、`native_rng`（自 `fdother` 拆出的共用層） | 5／5 | 以原版 FDOTHER.DAT 實跑 | — |
| `dato` | 13／13 | 1285 案例＋DATO.DAT 全部 137 筆＋544 張分離頭像 | `cd0c5d11…` |
| `afm` | 6／6 | 1158 案例＋ANI.DAT 289 幀＋587 個分離動畫檔 | `346f368c…` |
| `fdicon` | 31／31 | 3336 案例＋FDICON.B24＋5041 個單位圖＋24801 個 FDSHAP 檔 | `72003b8f…` |
| `fdtxt` | 13／13 | FDTXT.DAT 全部 35 筆、FDOTHER #4 全部 1824 字形＋分離字表與字型 | `46b35584…` |

分離素材的 JSON、PNG 與路徑一律用已鎖定的 serde、serde_json、png 與 `std::path`，不逐行移植 Go 標準函式庫。原版資料、真實分離素材與格式正確的生成輸入逐欄比對；損壞的 JSON／PNG 只比接受或拒收，差異依種類列在各黃金測試的 `KNOWN_DIFFERENCES`，標為刻意不照做。png crate 不驗 zlib 的 Adler-32，壓縮資料損壞時靠素材包雜湊把關。

未完成：`fdother`（分三份：核心與分離載入、原版流程邏輯、依賴核心的其餘檔案）與 `figani`。讀原版檔的環境變數尚未統一（`FD2_FLAME2_DIR`、`FD2_FDICON_REAL_FLAME`、`FD2_FLAME` 並存），R1 收尾時統一。

### 2026-11-14 R1 完成：原版格式層

`fd2-formats` 已涵蓋 Go 格式層的七個套件（`fdsave`、`fdicon`、`afm`、`fdtxt`、`fdother`、`dato`、`figani`），另從 `fdother` 拆出共用的 `archive` 與 `native_rng`。正式程式約 1.6 萬行、單元測試約 8200 行、黃金差分測試約 7000 行。

| 模組 | Go 測試移植 | 黃金案例 | 黃金檔 SHA-256 |
|---|---|---|---|
| `fdsave` | 21 | 204 | `c12a72e2…` |
| `dato` | 13 | 1285＋DATO.DAT 137 筆＋544 張頭像 | `cd0c5d11…` |
| `afm` | 6 | 1158＋ANI.DAT 289 幀 | `346f368c…` |
| `fdicon` | 31 | 3336 | `72003b8f…` |
| `fdtxt` | 13 | FDTXT.DAT 全部＋1824 字形 | `46b35584…` |
| `figani` | 86 | 5061 | `143e1de1…` |
| `fdother` 核心與分離載入 | 103 | 22200 | `e7bac982…` |
| `fdother` 原版流程邏輯 | 66 | 21362 | `e3aa5a4e…` |
| `fdother` 其餘流程 | 71 | 15249 | `edb5b35a…` |

- 每個黃金檔都在子代理 worktree 與主 checkout 各產一次，SHA 相同；每份都做過竄改反向檢查。
- `tools/rust_formats_test.sh` 在 `FD2_REQUIRE_ORIGINAL=1` 下跑完 421 項單元測試，沒有任何略過。讀原版檔的環境變數統一為 `FD2_FLAME2_DIR`、`FD2_ASSET_PACK`、`FD2_EXTRACTED_RAW_DIR`、`FD2_REMAKE_ASSETS`（`src/test_support.rs`）。
- 刻意不照做：分離素材的損壞 JSON／PNG 只比接受或拒收，差異依種類列在各黃金測試的 `KNOWN_DIFFERENCES`；png crate 不驗 zlib Adler-32；`archive` 以無號整數表示資源索引，Go 的負索引在型別上無法傳入；`figani` 在負容量輸入時不 panic。
- 只證明 Rust 與凍結 Go 版一致，沒有新增原版對拍。

### 2026-11-14 R2 完成：戰鬥規則核心

`fd2-rules` 已涵蓋 Go `internal/battle` 的 129 個檔、633 個函式與方法，PORTING.json 全部標 `ported`。做法分兩段：先建立含全部型別、常數與函式簽名的骨架，定下單位所有權設計（單位本體只在 `State::units`／`roster`，其他地方以索引參照）；再分六組、三個波次平行補上本體。分組、決定與每組紀錄在 `remake-rs/crates/fd2-rules/PORTING.md`。

| 組 | 內容 | Go 測試移植 | 黃金案例 | 黃金檔 SHA-256 |
|---|---|---|---|---|
| — | Go `math/rand` 序列 | 2 | 146432 個值 | `5fbfe200…` |
| A | 單位、記錄、物品欄 | 144 | 6797 | `40a7130d…` |
| B | 指令、目標、死亡程式 | 136 | 8541 | `c677d580…` |
| C | 物品效果、面板繪製 | 97 | 2481 | `e5e6610b…` |
| D | 敵我 AI | 108 | 5570 | `0bd44fb5…` |
| E | 戰鬥、成長、法術 | 83 | 5188 | `30b4c98a…` |
| F | 劇本事件、回合、快照 | 77 | 9385 步 | `4101bc16…` |
| 跨組 | AI 戰鬥逐步重播與跨組路徑 | — | 99 場、36552 步 | `32d0fd19…` |

- 完成條件「Go 的戰鬥決定性測試以相同種子產生相同結果」：Go 測試的固定種子期望值不改即全部通過；跨組黃金在 33 張地圖 × 3 個種子上跑敵我 AI 戰鬥（上限 24 回合），每一步的計畫、結果、單位變化與下一個亂數都和 Go 相同，結局 `StateSnapshot` 相同。
- `tools/rust_rules_test.sh` 在 `FD2_REQUIRE_ORIGINAL=1` 下 647 項單元測試通過，沒有 ignore 或略過；clippy `-D warnings` 乾淨。每份黃金都在子代理 worktree 與整合後的主 checkout 各產一次，SHA 相同，並做過竄改反向檢查。
- 快照與 Go 雙向相容：Rust 讀 Go 寫的快照再寫出與 Go 相同，Rust 寫出的快照 Go 能讀回。
- Go `math/rand` 的 `rngSource` 與 `Intn` 取樣在 `battle/rng.rs` 重現，是「不移植 Go 標準函式庫」的具名例外之一；2026-11-14 使用者另同意登記 `fd2-formats` 的 `go_math`（`math.Sin`／`Cos`）與 `fd2-campaign` 的 `go_filepath`（`filepath.Clean`／`Join`），2026-11-15 再同意登記 `fd2-game` 的 `go_unicode`（斷行用的 `unicode.Han` 等 Script 表與 `unicode.Is`／`In`）與 `go_json_float`（`encoding/json` 寫 `float64` 的格式），以及 `go_x_image_font`（R5 TTF 用的 `golang.org/x/image` 字型度量慣例，第六項），清單見 `docs/data/fd2-lessons.json` 的 `rust-port-no-go-stdlib`。
- `serde_json` 開啟 `float_roundtrip`，讀小數與 Go 一樣正確捨入。
- 跨組黃金抓到一處：Go `native_ai_action_runtime.go` 531 行以 `:=` 重新賦值了 `found`，診斷欄位 `NativeModeBlockedFound` 實際寫入「找到最近對立單位」。Rust 照 Go 的實際值寫入並在註解寫明。
- 刻意不照做：Go 解 JSON 時欄位名不分大小寫，Rust 只認標籤原文；損壞輸入只比接受或拒收；Go map 迭代順序造成的平手與錯誤訊息選擇（`combat.go` reach 平手在重播中出現 0 次）；nil 接收者與不在 `State.Units` 裡的單位指標。各組清單在各黃金測試的 `KNOWN_DIFFERENCES`。
- 跨組重播的我方每回合直接結束回合，並省略死亡程式、格子事件、帶演出的出場與部分原生指令效果，這些路徑由各組單元測試與黃金涵蓋；完整流程的狀態軌跡留給 R4。
- 只證明 Rust 與凍結 Go 版一致，沒有新增原版對拍；`58` 的證據分層沒有變動。

### 2026-11-14 R3 完成：戰役與內容層

`fd2-campaign` 已涵蓋 Go 戰役與內容層的七個套件（`campaign`、`ending`、`editorcanonical`、`localization`、`musiccatalog`、`indexedmap`、`battlepresent`），每個套件一個同名模組。`campaign`／`ending`／`editorcanonical` 比照 R2 先建骨架再分三組平行補本體；其餘四個套件由一組直接移植。分組、決定與各組紀錄在 `remake-rs/crates/fd2-campaign/PORTING.md`。

| 組 | 內容 | Go 測試移植 | 黃金案例 | 黃金檔 SHA-256 |
|---|---|---|---|---|
| present | 語系與音樂清冊 | 20 | 2744 | `e446bb6b…` |
| present | indexedmap 地圖繪製 | 55 | 1196 | `a9aa1288…` |
| present | battlepresent 戰鬥演出 | 70 | 174 | `b5bdb374…` |
| A | 劇本資料與處理器編譯 | 177 | 492 案例、2905 項比對 | `5958f83f…` |
| B | 設施畫面與城鎮／商店／教會規則 | 94 | 2573 | `b4fc7f00…` |
| C | 存檔、CONTINUE、JOIN 與結局 | 112 | 607 | `9004ce71…` |

- 完成條件「讀入全部 `remake/assets` 劇本與語系，結果與 Go 黃金資料相同」：campaign-a 讀入全部劇本資料（scenarios 32、handlers 64、bindings 368、acting 12、dialogue-index 1 與 editor-canonical，共 545 個輸入檔），`CompileCampaignJSON` 輸出與 Go `json.Marshal` 逐位元組相同；present-loc 讀入四個語系的 pack、content、entities 與音樂清冊。
- `tools/rust_campaign_test.sh` 在 `FD2_REQUIRE_ORIGINAL=1` 下 528 項單元測試通過，與 Go 七個套件的測試函式數相同，沒有 ignore 或略過；clippy `-D warnings` 乾淨。每份黃金都在子代理 worktree 與整合後的主 checkout 各產一次，SHA 相同，並做過竄改反向檢查。
- 依賴：`fd2-campaign` 使用工作區已鎖定的 `png 0.18.1`（分離素材的 indexed 與灰階 PNG）與 `serde_json` 的 `raw_value`；`fd2-rules` 的 `go_quote` 等五個 Go 格式化輔助改為公開共用。`Cargo.lock` 沒有新套件或新版本。
- 對齊 Go 實際行為的地方：`PhaseBannerStepMillis` 直接寫 Go 無型別常數在編譯期捨入後的值，Rust 以 f64 執行期除法會差 1 ulp；`localization` 的 `Format` 依 Go 1.22 實測對齊官方語系用到的動詞。
- 刻意不照做：Go 解 JSON 時欄位名不分大小寫與重複鍵；Go map 迭代順序決定的「多項不合法時先報哪一項」與 `ClassChangeCandidates` 不在 order 裡的 id 的附加順序（黃金改比集合）；`%#v`、`%v` 印指標等診斷文字。各組清單在各黃金測試的 `KNOWN_DIFFERENCES`。
- 只證明 Rust 與凍結 Go 版一致，沒有新增原版對拍；`58` 的證據分層沒有變動。

### 2026-11-15 R4 完成：遊戲狀態機

`fd2-game` 已涵蓋第一章受控流程（標題、開場劇情、第一章戰鬥、城鎮與存讀檔）執行到的 `cmd/fd2` 函式。做法依 [120](120-goal-rust-r4-game-state-split-20261114.md)：階段 0 以第一章重播的覆蓋率圈出 565 個函式；階段 1 由產生器建立 186 個模組的骨架；階段 2 分六組、三個波次平行移植；階段 3 定義呈現回報介面，並把 Go 的章重播測試移植成無畫面驅動端。分組與各組紀錄在 `remake-rs/crates/fd2-game/PORTING.md`。

| 項目 | 結果 |
|---|---|
| 移植 | 骨架範圍 565 個函式移植 553 個，剩下 2 個純繪圖（R5）與 10 個 HD 本體（R6）；另移植 78 個原標 R8 的小函式 |
| 第一章檢查點 | Rust 重播 40 個檢查點與 Go 黃金逐位元組相同，SHA-256 `1c846f57…`；子代理 worktree 三次、整合後主 checkout 一次，結果相同 |
| 存檔 | 流程結束時的 `FD2.SAV` 逐位元組相同（`f3942ff2…`）；`hotel-save.json` 在 #319 修正後也逐位元組相同（`190b9f8f…`） |
| 讀 Go 版存檔 | 存讀檔黃金 349 個案例（`dab44975…`），含 7 份 Go 版實際寫出的存檔與 2 份設定檔；191 份接受的存檔由 Rust 讀回再寫出，全部與 Go 逐位元組相同（#319） |
| 原版收據層 | `verify_chapter_parity.py` 以收據同一套政策判 Rust 與 Go 輸出，兩份都是 behavior、nodes、transaction 通過，保存為 `accepted_disclosed_difference`，結論相同 |

- 完成條件「第一章受控流程的狀態軌跡與 Go 黃金軌跡相同；能讀 Go 版的存檔」：依上表成立。比對入口 `tools/rust_parity_ch01.sh`，竄改檢查點的單位 HP 或亂數字組時比對失敗。
- 時間與輸入：Go 讀牆鐘的地方改讀虛擬時鐘，每個邏輯幀前進固定步長；輸入只來自 `TickInput`。
- 呈現回報：`Game::acknowledge_present` 做 Go `Draw` 裡改流程狀態的部分，不畫像素；外殼每畫完一幀呼叫一次，無畫面驅動端在 Go 呼叫 `Draw` 的地方呼叫。第一章用到的分支已移植，其餘分支停在 R5／R6／R8 的 `todo!`。
- `tools/rust_game_test.sh` 在 `FD2_REQUIRE_ORIGINAL=1` 下 310 項通過，4 項 ignore：存讀檔黃金 2 項與章重播 1 項由各自的腳本執行，1 項停在第一章不會走到的 R8 分支。clippy `-D warnings` 乾淨，`Cargo.lock` 沒有新套件。
- 斷行用的 Unicode Script 表照 Go 1.22.12 放在 `go_unicode`，是第四項具名例外。
- 存檔 JSON 的位元組（#319）：`fd2-rules` 的 `NilableVec`／`NilableMap` 記住 Go 切片與 map 的 nil 狀態，`fd2-game` 的 `go_json_float` 照 Go `encoding/json` 寫浮點數（第五項具名例外）；存讀檔黃金與章重播的比對都拿掉了 battle 子樹的正規化。
- 刻意不照做與尚待處理：crate 層的未使用警告豁免保留到 R5 接上正式入口（拿掉後 882 則，多數是 R8 範圍的函式）；第一章沒有執行到的流程留給 R8。
- 只證明 Rust 與凍結 Go 版一致；原版收據層沿用 2026-10-17 的原版輸出，沒有新增原版對拍，`58` 的證據分層沒有變動。

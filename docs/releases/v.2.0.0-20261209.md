# v.2.0.0-20261209 發行說明

本版是 Rust／Bevy 改寫版（`remake-rs/`）的第一個本機完整版，定位是人工驗收用的預先發行（使用者 2026-12-09 定案）。GPU／音訊、HD 畫面與 Windows 實機的人工驗收完成後，才會依 [119](../goal/119-goal-rust-bevy-rewrite-20261113.md) 的 R8 切換成正式主線；在那之前不宣稱 Rust 版可玩。公開下載仍是 Go 版正式第一版。

Go 版凍結於 `v.1.1.17-20261127`，是 Rust 版的對照規格。

## 與 v.1.1.17 的差異

| 項目 | 內容 |
|---|---|
| 引擎 | 由 Go／Ebiten 換成 Rust／Bevy。原版模式 30 章受控重播的檢查點、存檔與酒店存檔，和 Go 版黃金資料逐位元組相同；HD 呈現（R6）已移植。進度見 [119](../goal/119-goal-rust-bevy-rewrite-20261113.md)「進度」。 |
| 設定入口 | 美術、介面、音訊、語言、字級、速度、海報、全螢幕與按鍵設定都在工具列（使用者 2026-11-22 定案）。滑鼠移到畫面頂端開啟工具列。F2／F11 不再是快捷鍵；鍵盤只保留 F5 存檔、F9 讀檔。 |
| HD 貼圖品質 | 設定可在工具列切換並保存，本版一律以完整品質繪製。 |
| 素材 | 原版分離素材包、HD1 私人主題包（私人庫 `4ed8eb72`）與字型同 v.1.1.17 的來源；Noto CJK 字型與授權隨包附上。 |

## 已知限制

| 工單 | 內容 |
|---|---|
| [#320](https://github.com/wicanr2/fd2_re/issues/320) | HD 美術下部分說話者沒有 HD 頭像，那幾句對白會停住。轉職後的鐵諾（說話者 34）也在其中：HD 美術下他升級時的對白會報錯停住。Go 版同樣如此。 |
| [#298](https://github.com/wicanr2/fd2_re/issues/298)、[#304](https://github.com/wicanr2/fd2_re/issues/304)、[#305](https://github.com/wicanr2/fd2_re/issues/305) | Windows 實機待驗：HD 切換掉速與 60fps、遊玩中當機、HD 背景與人物閃爍。當機時請附存檔資料夾的 `fd2-run.log`。 |
| [#311](https://github.com/wicanr2/fd2_re/issues/311)～[#314](https://github.com/wicanr2/fd2_re/issues/314) | Rust 改寫 R5～R8 的階段工單，R8 切換尚未進行。 |

- 沒有 Windows／macOS 實機測試。三平台引擎在本機 Docker 建置，Windows 只在 Wine 下自檢，macOS 只做靜態檢查。本版來源提交沒有跑原生 CI；最近一次原生 CI 是 2026-12-06 的 `34bd7b26`（release run 47641915537）。
- Windows／macOS 未簽署，macOS 未公證。
- 30 章是受控流程重播，不是所有分支或自然難度的驗收。

## 交付內容

| 交付內容 | 位置 |
|---|---|
| Windows、macOS 通用版、Linux 本機完整版 | `dist-all/v.2.0.0-20261209/full-local/` |
| 三平台引擎包 | `dist-all/v.2.0.0-20261209/patch/` |
| 推廣影片 | `dist-all/v.2.0.0-20261209/promo/` |
| 雜湊清單與驗收收據 | `dist-all/v.2.0.0-20261209/SHA256SUMS.json`、`smoke/` |

| 完整版 | 位元組 | SHA-256 |
|---|---|---|
| Windows x86_64 ZIP | 3787582575 | `20b6a79584769cb28e7d359eeae6a504d334e7747352cb192f3d68652350bace` |
| macOS 通用版 ZIP | 3813635342 | `f289f984c38f1f45f1260063f5bd52ea44223efeff5197ab498b09d155d32578` |
| Linux x86_64 AppImage | 3265567224 | `d674a1bcfc116026e3683cf505ba8b80db12aa6c2d187d00b989e71ccb47c2d4` |

| 引擎包 | 位元組 | SHA-256 |
|---|---|---|
| Linux AppImage | 37677560 | `f361fa393a3a30c7b66bde3665875d00841913a2990a9e60c2f777a0eb19547a` |
| Windows ZIP | 48007782 | `2dfc62f99ebcdb3e0433e69a58c9c15c2c330c0a30b4ff010988b35fa4888b4f` |
| macOS 通用版 ZIP | 70979873 | `8229c2a98a8e0fbaa342071f1764baf3ac77ef599807f5c32030d2039a9c480e` |

完整版與推廣影片含原版衍生素材、原版配樂與音效，只供合法持有者本機使用，不公開上傳。本版沒有建立 tag 或公開 Release。

## 建置與驗證範圍

三平台引擎由來源提交 `d290a04a` 以 `remake-rs/packaging/build-local-release.sh` 在本機 Docker 建置，方式見[打包文件 §4.4](../knowledge-base/41-packaging.md#44-本機-osxcross-建置使用者2026-11-13定案)。完整版以 `tools/build_fd2_full_local.py stage --engine rust` 與 `package` 組裝。

| 平台 | 已驗證 |
|---|---|
| Linux | 引擎包在 Xvfb 下自檢正反例；完整包在 Xvfb 下自檢，並以 `remake-rs/packaging/smoke-title.sh` 開窗，播完開場到標題選單（軟體繪製） |
| Windows | 引擎包與完整包在 Wine 下自檢；完整包開窗截圖在 Wine 拿不到 GPU 裝置（wgpu `Device(Lost)`），沒有畫面驗證 |
| macOS 通用版 | 只做靜態檢查：雙架構、arm64 簽章、只連結系統框架、最低 macOS 11.0 |

- `tools/verify_fd2_full_local.py` 獨立解包核對三包：各 54588 份素材逐檔相符，三平台引擎與引擎包相同，結果 `STATIC-CONTENT-PASSED`（`smoke/full-local-content.json`）。
- 收據：引擎包在 `smoke/` 的 `linux-*`、`windows-*`、`macos-*`；完整包在 `smoke/full-*`。

## 推廣影片

照 v.1.1.10 的分鏡以 Rust 版重錄。開場、戰鬥、特技與能力設定的畫面取自 Rust 引擎；伙伴介紹卡與 HD2 概念圖沿用 v.1.1.10 的素材。配樂是原版 `FDMUS_018`，音效是錄影時引擎播放的原版音效，36 段旁白沿用使用者 2026-11-11 選定的 Microsoft 曉雨（快 8%）。

| 推廣影片 | 長度 | 位元組 | SHA-256 |
|---|---|---|---|
| `FD2-v.2.0.0-20261209-hd1-promo.mp4`（1920×1080、30 格每秒） | 293.9 秒 | 53633872 | `9a8984a5dfad0a44c0a0ef2b5c3046d492f0a5d2b34bda37b9789b0432c0d3b0` |

- 錄影程式 `fd2_record` 以固定 60 格每秒推進 Rust 引擎，驅動程式照一般玩家操作送出輸入，美術與介面一律點工具列切換。
- 開場到第一關站位、地圖切換是一般操作；蓋亞、亞雷斯、悠妮與能力設定從開場錄影按 F5 存下的第一關存檔讀入。
- 蜜蒂、鐵諾、羅德曼三幕從特技建構存檔讀入，天空之鑰幕從受控第 21 戰快照存檔讀入；這四幕是建構進度，不代表一般玩家路徑。
- 鐵諾幕的錄影因 [#320](https://github.com/wicanr2/fd2_re/issues/320) 在演出結束後截斷，窗口從截斷點往前取。
- 技術驗證 `PASS-TECHNICAL`（`promo/VALIDATION.json`）：沒有無聲或黑畫面，靜止段都落在分鏡標為刻意靜止的段落：卡片、靜態擷圖、開始選單、皇城對話開頭與 HD2 概念圖。
- 視覺抽查 `PASS-SAMPLED`（`promo/VISUAL-REVIEW.json`）：52 張抽格，另掃成片遊戲區底部，沒有讀檔或傷害等狀態訊息。全片人耳複核尚未記錄。
- 授權紀錄在 `promo/RIGHTS.json`：只供本機保存，不公開上傳。

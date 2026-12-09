# 41 — 三平台打包(AppImage / Windows / macOS)

> **2026-08-30 v0.1.0 發行前授權勘誤：**獨立解包驗證發現前三套候選雖由
> 儲存庫採 PolyForm Noncommercial 1.0.0，封包本身卻漏帶 `LICENSE`，因此全部
> 作廢且未發布。AppImage、Windows ZIP 與 macOS app bundle 現在分別安裝授權
> 正文，原生工作流程也會在上傳前從實際 AppImage／ZIP／tar.gz 反查；缺件即
> 失敗。只有重建後通過這道閘門的附件可進 GitHub Release。

對應 `remake/`(Go/Ebiten)的散布版本。前置是「資產路徑解析層」——沒有這層,唯讀掛載
(AppImage squashfs)內既讀不到 `assets/`、也寫不了存檔,詳見 `38-editor-design.md` §6.5 的設計討論;
本篇是那份設計的**實作紀錄 + 驗證證據**。

> **2026-08-29 四語封包候選：**Linux AppImage 與 Windows ZIP 已由更新後的
> 一次性無網路 Docker 流程重建，兩包均包含 `zh-Hant`、`zh-Hans`、`ja`、`en`
> 四份官方 `pack.json`。AppImage 為 5,384,696 bytes，SHA-256
> `7cd1604195029c5009c0dd3a6d652521db5c08eef103f3c3071da0b50f67488a`，並從空白
> cwd 在有界 Xvfb 下通過 `FD2_PACKAGE_SELF_CHECK=1`。Windows ZIP 為 4,977,102
> bytes，SHA-256 為
> `7d202d0196a0ae3f5712e244c5c46e2355a7cbd184c9a60c5fd709a8edff48a4`，已逐名
> 驗證四包存在；本輪未取得 Wine／Windows 原生執行收據。macOS workflow 已同步
> 複製 locales。推送後的 Windows 原生
> [run 33256784182](https://github.com/wicanr2/fd2_re/actions/runs/33256784182)與 macOS
> [run 33256785580](https://github.com/wicanr2/fd2_re/actions/runs/33256785580)均成功；兩者
> 都從空白 cwd 通過正式封包自我檢查並上傳 artifact。下載後再以唯讀 Docker
> 獨立複驗：Windows ZIP 5,055,987 bytes（SHA-256
> `1d50218d272705d010b72210be48fa9e2b0f4390983af2e4a80385fa26be9909`）；macOS
> tar.gz 9,251,765 bytes（`efd14afce56dfb41552d22ec77a7e9e1cfd8deba7967cbfd939cf7ea8651ea8b`）及
> DMG 10,445,388 bytes（`96b065c7f53f50c37a702377a58149012c1d28b987491199e2b8d47fd037ff9c`）。
> Windows ZIP 與 macOS app bundle 均逐名確認四語包存在，可攜 SHA-256 manifest
> 也全部通過；這仍不取代實體玩家桌面的視窗、輸入、存檔與音訊驗收。

> **2026-08-27 `3dd0bd20` 最新候選：**既有鎖定映像在一次性無網路Docker中
> 重建Linux AppImage 5,327,352 bytes（SHA-256
> `32239daafc48bfda68d1ea0ba945ef51e54f1e74128bac21c1d9ebc2a12091f5`）與Windows
> ZIP 4,910,912 bytes（SHA-256
> `c85e466b2b0c11c02c784c1564d8325fec6de44dd210a98093402fdeed98ee11`）。兩包都由
> 空白工作目錄執行`FD2_PACKAGE_SELF_CHECK=1`成功；Windows經既有Wine 9.0／Xvfb
> 執行。macOS原生
> [run 33037065272](https://github.com/wicanr2/fd2_re/actions/runs/33037065272)
> 亦成功完成arm64／amd64、`lipo` universal、bundle自我檢查、DMG／tar.gz及artifact。
> 這取代下方較早候選作為最新封包證據，但仍不冒稱Windows／macOS實體機的視窗、
> 輸入、存檔、音訊、簽章或Gatekeeper驗收。

> **2026-08-27 Linux 普通輸入補證：**本機現存 5,327,352-byte AppImage（SHA-256
> `ea132427…7373`）已由一次性無網路 Docker／Xvfb 從空白程序啟動，以普通 X11
> `Escape→Down→Return→Return` 走正式標題 LOAD，讀取合法重製槽位並抵達
> `town_ch02`；狀態旁車確認沒有對話、戰鬥事件或 turn staging 殘留。證據見
> [`release-appimage-title-load-town-ch02-e1.json`](../data/ui-traces/release-appimage-title-load-town-ch02-e1.json)。
> 固定標題時鐘與節點存檔來源使它維持 `RUNTIME-E1`，不外推長程戰役、音訊或
> 非 Debian 實體桌面。後續 F5 哨兵試跑因按鍵時點落入 START 分支而作廢，沒有
> 把驗證腳本失敗寫成產品缺陷。

> **可攜雜湊契約：**Windows原生工作流程現在把ZIP的SHA-256寫成只含相對檔名的
> `fd2-windows-x86_64.sha256`，在runner內重新計算比對後，與ZIP一起上傳。
> macOS原生工作流程同樣產生`FD2-macos-universal.sha256`，逐一記錄DMG與tar.gz，
> 並在上傳前以`shasum -a 256 -c`複驗。兩份manifest不得保存runner或容器的絕對
> 路徑；下載到同一目錄後即可直接驗證。macOS的`setup-go`亦固定從
> `remake/go.sum`建立快取，不再因錯誤根目錄產生缺dependency file警告。
>
> 真實Windows
> [run 33038018401](https://github.com/wicanr2/fd2_re/actions/runs/33038018401)
> 與macOS
> [run 33038019716](https://github.com/wicanr2/fd2_re/actions/runs/33038019716)
> 均通過上述manifest gate。下載artifact後再以唯讀Docker獨立複驗：Windows ZIP
> 4,990,917 bytes（SHA-256 `c1af7b65…30915`）與88-byte manifest通過；macOS DMG
> 10,302,019 bytes（`32e94c9e…98b85`）、tar.gz 9,124,134 bytes
> （`6e8a3769…8195b`）與159-byte manifest皆通過。這證明manifest可攜且artifact層級正確，
> 不只是在runner日誌印出雜湊。

> **2026-08-27 前一版候選：**Linux提交`77017ead`及既有Windows封包均不含原版資產。
> Linux AppImage為5,306,872 bytes，SHA-256
> `9e54d32e1e928c42b62012a30c2e64b77e5de2dcaf42ec56bbda01f88951ca4d`；從空工作目錄
> 以唯讀XDG玩家資產實際啟動至`town_ch02`，見
> [`release-appimage-town-ch02.png`](../figures/release-appimage-town-ch02.png)及
> [狀態紀錄](../data/ui-traces/release-appimage-town-ch02.json)。Windows ZIP為
> 4,895,851 bytes，SHA-256
> `931397d8b60f85af976c68017d17f238a77ab904d4b00d8081e0267ceb0eb286`；內含GUI PE與
> 受版控scenario／story／spells共72項。兩包均逐名確認未夾帶原版EXE、DAT或存檔。
> Windows真機與macOS實體機操作仍是外部平台驗收，不由Linux交叉建置冒稱完成。
>
> 同一AppImage另在既有Ubuntu 24.04 Noble映像以相同空工作目錄／唯讀資產啟動，
> `town_ch02`畫面與Debian系工具映像達`AE=0/256000`。Windows ZIP則在Wine 9.0／
> Xvfb實際接收城鎮方向鍵＋確認並離開`town_ch02`，另一次F5於Windows路徑寫出
> 1,632-byte、node=`town_ch02`的可解析JSON存檔；見
> [`release-windows-wine-smoke.json`](../data/ui-traces/release-windows-wine-smoke.json)及
> [商店畫面](../figures/release-windows-wine-shop-ch02.png)。X11自動注入的方向對映不作
> 原版方向忠實度證據；Wine通過也不取代Windows真機。
>
> **macOS真實CI：**為避免建立正式發行標籤，以一次性測試分支觸發相同workflow。
> [run 32997009964](https://github.com/wicanr2/fd2_re/actions/runs/32997009964)於
> `macos-14`在2026-08-26 17:57:28Z至17:58:43Z完成，job `build`結論為success；
> arm64／amd64編譯、`lipo` universal、`.app`、DMG／tar.gz與artifact upload均由
> workflow成功閘門涵蓋。官方API記錄artifact `fd2-macos-universal` ID 9616984049、
> 19,299,516 bytes、未過期。無憑證下載端點回應401，故本輪不能在本機解包核對；
> 更不能以CI綠燈冒稱實體Mac啟動、輸入、存檔、音訊或Gatekeeper驗收。
>
> **macOS bundle 資產勘誤與執行驗證：**上述首次CI成功後發現 `.app` 把資料放在
> `Contents/Resources/assets`，舊 runtime 卻只會從 `Contents/MacOS/assets` 後備查找；因此
> 首次run不能證明戰役資料可讀。提交`54b4f0a3`依本篇§1契約加入bundle層與失敗即關閉的
> `FD2_PACKAGE_SELF_CHECK=1`。真實[run 32998426963](https://github.com/wicanr2/fd2_re/actions/runs/32998426963)
> 的job `98273613960`已在`macos-14`從空白cwd實際執行universal bundle binary，並成功解析
> `campaign_full.json`、`spells.json`、`ch01.json`與`ch30.json`；其後DMG／tar.gz及artifact
> 上傳亦成功。這關閉「封包內建資料無法解析」的實際缺陷，但仍不等於視窗、輸入、存檔、
> 音訊、簽章或實體Mac驗收。
>
> **具型別完整性加強：**run 32998426963只抽四份JSON語法；後續提交`b9ebf7ca`改以正式
> campaign／spell loader驗證全部轉場、36個唯一法術ID與所有非空`Node.Script`引用。
> 真實[run 32999934526](https://github.com/wicanr2/fd2_re/actions/runs/32999934526)、job
> `98278796187`再次從空白cwd成功執行bundle binary，之後的DMG／tar.gz與artifact上傳亦通過。
> 缺任一中段劇情檔、懸空轉場、法術筆數／ID錯誤都會在發行封包階段失敗，不再只靠首末章抽樣。

> **2026-08-25 現況勘誤：**本篇第2節的 AppImage 結果是歷史封包證據，不代表
> 每個新提交都已重新封裝。提交 `8e7683b1` 已以現行 `fd2-go-test-local` 在
> Docker／Xvfb 實際建置並啟動 Linux x86_64 執行檔至 `town_ch02`，擷取有效
> 320×200 城鎮畫面；執行檔 SHA-256 為
> `8d29122a162dec8f5873cfd183d8352f3b56d0891da714e3ac70c22f07f432ab`。
> 同一提交也以可重建的 `remake/packaging/Dockerfile.mingw` 產生 Windows x86_64
> GUI PE，SHA-256 為
> `665b2cd49823fb74a2531188b6867592a2ae53b178af0b350308a9d6b85a2a8e`；這只證明
> 交叉編譯與格式，不證明 Windows 能啟動。macOS 工作流程目前執行次數為零，
> 本輪因既有 GitHub 權杖失效而無法派送；這是驗證授權受阻，不是編譯失敗。
>
> **2026-08-26 Windows 封包勘誤：** `build-windows.sh` 已移除主機端
> `rm`／`cp`／`zip`、root-owned 輸出與事後遞迴 `chown`。目前由單一
> `docker run --rm --network none`、UID/GID `1000:1000`、3 GiB／2 CPU／384 pids
> 的容器完成清理、CGO 交叉編譯、資產組裝、PE 檢查、ZIP 與 SHA-256。實際產物
> `fd2-windows-x86_64.zip` 為 4,887,398 bytes，SHA-256
> `a8601c8e3e88b71054e4de1624f421f98ae539d8417c816f7722877294182d5f`；其中
> `fd2.exe` 為 `PE32+ executable (GUI) x86-64`。這關閉可重現 Windows 封包，
> 仍不等於 Windows 真機啟動／輸入／存檔／音訊驗收。macOS workflow 同日移除
> PNG 假 `.icns`，改由 `sips` 與 `iconutil` 產生原生圖示；尚待真實 CI 執行。
>
> **2026-08-26 Linux AppImage 現況：** 新增
> `packaging/Dockerfile.appimage`，將 `linuxdeploy`、`appimagetool`及Type-2 runtime
> 三個原本會在封包階段下載的檔案，改在image build階段取得並分別核對受版控
> SHA-256。`build-appimage.sh`目前只啟動單一無網路、指定UID/GID、3 GiB／2 CPU／
> 384 pids的一次性容器；主機不再清檔、複製、下載、root寫入或事後`chown`。
> 實際`FD2-x86_64.AppImage`為5,298,680 bytes，SHA-256
> `0a619a3a431c37ba73f790bf8817a9915cb08d8ff9b99ebd893142307a6c4e63`。
> 以唯讀玩家資產作XDG覆蓋層，從空工作目錄經`--appimage-extract-and-run`抵達
> `town_ch02`並產生203,943-byte PNG，產物雜湊複驗通過。這是Linux封包與啟動
> E1，不外推成其他Linux發行版、音訊或實機長程驗收。

2026-10-18新增本機四語推廣片136.035秒與12秒DOSBox-X輔助比較短片，見[節奏與驗證收據](../data/fd2-promo-cadence-20261018.json)。
正式第一版與原影片保持，新影片使用promo-multilang檔名及multilang-收據；DELIVERY-SHA256SUMS另列兩份成品。
來源代表片段約35至49fps，輸出60fps含重複影格；不宣稱全部畫面60次更新或原版時序一致。四語商店與兩件藥草交易均為實際操作。

## 1. 資產路徑解析層(`remake/cmd/fd2/assets.go`)

### 1.1 五層查找,不混層

唯讀資產(`assets/...` 相對路徑)依序:

1. **XDG 使用者覆蓋層** `$XDG_DATA_HOME/fd2_re/assets/...`(預設 `~/.local/share/fd2_re/assets/`)——
   玩家自備原版跑 `tools/export_engine_assets.py` 等工具產出的版權衍生素材(maps/sprites/music/portraits/
   figani/bg/tai/ui/sfx/fonts/title/tileset.png/spells.json 以外的其他非入庫檔/ANI.DAT)放這裡。
2. **AppImage 唯讀基底** `$APPDIR/assets/...`(僅在 `APPDIR` 環境變數有設時查;AppImage runtime
   執行時會自動設好)——只含**已入庫的原創內容**:`assets/scenarios/`、`assets/story/`、`assets/spells.json`
   (與 `remake/.gitignore` 的例外清單完全一致,見下方「版權資產分離」)。
3. **macOS app bundle 唯讀基底**：執行檔若位於 `FD2.app/Contents/MacOS/`，查找同一 bundle 的
   `Contents/Resources/assets/...`。只有候選實際存在時才採用；不可因路徑外觀像 `.app` 就吞掉
   後續開發模式。這一層位於 AppImage 後、執行檔同目錄前，且同樣禁止跨層拼接。
4. **執行檔所在目錄相對**：支援從任意 cwd 直接啟動可攜式 binary。
5. **cwd 與其祖先相對**(開發模式既有行為)——`go run`/`go build` 後直接在
   `remake/` 目錄執行,行為與改動前完全一致。

五層都沒有 → 回傳未改寫的 cwd 相對路徑,呼叫端的 `os.ReadFile` 自然得到「檔案不存在」,行為與改動前一致。

萬用字元批次載入(sprite/portrait/figani 逐檔 glob)用 `assetGlob`,同樣五層查找,但**第一層有命中
就整層採用,不同層的檔案不混拼**(避免玩家覆蓋一半、AppImage 基底補另一半這種不一致狀態)。

macOS 封裝必須在空白 cwd 實際執行 bundle 內 binary 的 `FD2_PACKAGE_SELF_CHECK=1` 模式。
檢查必須以正式具型別載入器驗證`campaign_full.json`的起點與全部轉場、確認`spells.json`
恰有ID 0..35各一筆，並逐一解析campaign所有非空`Node.Script`引用；因此不是只抽首／末章或
只呼叫`json.Valid`。這個檢查只驗證可散布資料的封裝與解析，不要求玩家自備的原版衍生素材；
任一檔缺失、重複ID、筆數錯誤、懸空轉場或JSON無效即以非零狀態失敗。

可寫檔(存檔 `fd2_save.json`、設定 `fd2_settings.json`)一律走 `userDataPath()` → `$XDG_DATA_HOME/fd2_re/`,
不再用 cwd(唯讀 mount 內無法寫入;這條規則不分 AppImage/開發模式,全平台統一)。

### 1.2 為什麼 macOS/Windows 也能沿用同一套邏輯

`userDataDir()` 用 `os.Getenv("XDG_DATA_HOME")` 找不到時 fallback 到 `$HOME/.local/share/`,而
`os.UserHomeDir()` 是 Go 標準庫的跨平台實作(Windows 對到 `%USERPROFILE%`,macOS 對到 `/Users/<user>`)。
沒有刻意做「macOS 用 `~/Library/Application Support`、Windows 用 `%APPDATA%`」這種平台慣例路徑——
先用最小可行的統一實作,三平台都能找到並寫入同一種目錄結構,以後有需要再依平台慣例拆。

### 1.3 驗證(非「應該可以」,實測)

用 dev binary 直接模擬「AppImage 唯讀基底 + XDG 覆蓋層」的資產分割(空 cwd、`APPDIR` 只放
`scenarios/story/spells.json`、其餘全部搬進 `~/.local/share/fd2_re/assets/`),跑 headless
screenshot(`FD2_SHOT`)比對:

```
$ cmp verify_dev.png verify_appdir_xdg_split.png
IDENTICAL
```

三層查找、可寫檔分離、玩家自備 ANI.DAT 走 XDG——全部路徑都在這次驗證裡被實際跑過一次,不是紙上設計。

## 2. Linux AppImage(`remake/packaging/build-appimage.sh`)

全程使用`fd2-build-appimage` image（`golang:1.22-bookworm`、Ebiten X11／ALSA
headers及雜湊鎖定AppImage工具），不污染主機；正式封包階段關閉網路。
`linuxdeploy`／`appimagetool`用`--appimage-extract-and-run`執行，不需要host FUSE。

流程:編譯 Linux amd64 binary → 組 AppDir(`AppRun` + `.desktop` + 圖示 + 只放已入庫資產的
`assets/`)→ `linuxdeploy` 掃 ELF 依賴補齊 `libXau`/`libXdmcp`/`libbsd`/`libmd` 等動態庫
(`libX11`/`libasound`/`libc`/`libm`/`libxcb` 是系統黑名單庫,不打包,任何目標發行版都有)→
`appimagetool` 封裝成 `FD2-x86_64.AppImage`。

### 2.1 AppRun

```bash
HERE="$(dirname "$(readlink -f "${0}")")"
export APPDIR="${APPDIR:-$HERE}"
exec "${APPDIR}/usr/bin/fd2" "$@"
```

AppImage runtime 正常執行時已經設好 `APPDIR`;這行是給「直接執行解壓後的 `AppDir/AppRun`」這種
繞過 squashfs 的手動測試場景補上,兩種執行方式行為一致。

### 2.2 圖示

`packaging/gen_icon.py` 用 PIL 畫的原創幾何圖形(深藍底+金邊+紅劍),不是從遊戲截圖裁的——
遊戲原始素材(title/sprite 等)是受著作權保護的抽取物,`remake/.gitignore` 本來就不讓它們入庫,
桌面圖示這種會被打包進散布物、也會被 commit 進 repo 的檔案更不能用抽取素材頂替。

### 2.3 驗證(三個情境都實測,非推論)

**A. 全新玩家(尚未跑 export 工具,XDG 空)**——本段舊版曾宣稱可在第20幀存下
缺資產提示截圖；2026-08-26以現行封包重跑時，程式確實啟動並回報缺`map.json`，
但證據截圖鉤子依現行失敗即關閉契約拒絕`loadErr`畫面並正常結束。因此舊截圖宣稱
已撤回；它只證明缺資產路徑沒有崩潰，不再當作目前畫面證據。

**B. 玩家已跑 export 工具(XDG 填滿完整資產)**——2026-08-26由空工作目錄直接
執行實際`FD2-x86_64.AppImage --appimage-extract-and-run`，唯讀XDG覆蓋層載入
玩家資產，Xvfb抵達正式`town_ch02`並成功輸出203,943-byte PNG；AppImage
SHA-256由同一無網路容器再次驗證。

較早封包曾留下`cmp verify_dev.png verify_appimage_direct.png → IDENTICAL`的歷史
結果；本次沒有重跑該兩張舊檔比較，因此只宣稱目前封包能由空工作目錄消費XDG
覆蓋層並產生有效城鎮畫面，不把舊比較外推成目前提交的逐位元組證據。

### 2.4 AppStream metadata

AppImage組裝會把受版控的`fd2.appdata.xml`安裝到
`usr/share/metainfo/`，並在呼叫`linuxdeploy`前用標準XML解析器驗證。component ID
固定為`tw.wicanr2.fd2re`，`launchable`指向`fd2.desktop`；文字只描述非官方文化
保存、潔淨室重製及玩家自備合法原版資料，不宣稱官方授權、完整原版素材散布或
原版權利人的背書。專案原創程式碼與文件採 RRSAL-1.0；商業
用途必須另向儲存庫擁有者取得書面授權。`metadata_license=CC0-1.0` 只適用這份
軟體中心描述資料，不取代專案程式碼與文件的授權，也不涵蓋原版資產。

2026-08-27以既有`fd2-build-appimage:latest`、一次性無網路Docker重建成功；
`appimagetool`明確辨識`usr/share/metainfo/fd2.appdata.xml`，不再出現缺少upstream
metadata警告。產物5,327,352 bytes，SHA-256
`ea132427a657b072b70d6df6683f8322c9390f63cd157f09a1ebe0b2c2737373`；從空白cwd
執行`FD2_PACKAGE_SELF_CHECK=1`及相對雜湊複驗均通過。工具映像沒有`appstreamcli`
所以仍提示無法做該額外lint；XML已由容器內標準解析器檢查，這不冒稱完整商店驗收。

### 2.5 已知限制

- 未做簽章；AppStream metadata已接入並通過最新AppImage重建。
- `libXau`/`libXdmcp`/`libbsd`/`libmd` 是 X11 認證鏈的傳遞依賴,目標機器理論上都有,但沒有在
  非 Debian 系發行版(如 Arch/Fedora)上實測執行。

### 2.6 Linux 原生持續整合封包契約

Linux 發行物必須由 `ubuntu-latest` 的正式工作流程重建，不可只引用開發主機上
既有的 `packaging/dist`。工作流程先從受版控的 `Dockerfile.appimage` 建立鎖定工具
映像，再呼叫 `build-appimage.sh`；正式組包容器維持無網路、一次性及目前 runner
UID/GID 寫入。產物完成後，必須從空白工作目錄執行實際
`FD2-x86_64.AppImage --appimage-extract-and-run`。Ebiten 的 Linux 後端會在進入
`main` 前初始化 X11，因此此步必須由有界的 Xvfb 擁有程序，不可把缺少 `DISPLAY`
造成的初始化失敗誤判成封包資料缺陷；其後再以
`FD2_PACKAGE_SELF_CHECK=1` 具型別驗證全部戰役轉場、36 個唯一法術 ID 及所有劇情
引用。只有自我檢查退出碼為零，才可上傳 AppImage 與 SHA-256。
SHA-256 清單只記錄 `FD2-x86_64.AppImage` 相對檔名，不得洩漏建置容器內的
`/src/packaging/dist` 絕對路徑，並須能在下載後的同一目錄直接以 `sha256sum -c`
驗證。

這項契約證明的是 Linux x86_64 原生程序、AppImage 唯讀資產層與可散布資料完整性；
非互動 runner 不證明實體桌面的視窗、鍵盤、音訊、顯示伺服器相容性或長時間遊玩。
這些仍須與 Debian／Ubuntu 既有畫面證據及後續玩家回報分開記錄。

真實[Linux run 33002216602](https://github.com/wicanr2/fd2_re/actions/runs/33002216602)、
job `98286706193`已在`ubuntu-latest`成功完成鎖定Docker映像建置、無網路AppImage
組包、空白cwd＋有界Xvfb具型別自我檢查、可攜SHA-256複驗與artifact上傳。首次本機
試跑暴露兩項封包驗證缺陷：缺`DISPLAY`會在進入`main`前失敗，舊雜湊清單又保存
容器內`/src/packaging/dist`絕對路徑；兩者均在正式工作流程前修正並以同一命令重跑通過。

## 3. Windows(`remake/packaging/build-windows.sh`)

### 3.1 Windows 原生持續整合契約

Linux／MinGW容器仍是可重現的正式交叉封包來源，但Wine只能提供相容層煙霧測試。
GitHub Actions的`windows-latest`流程必須另以原生Go／MinGW工具鏈建置同一GUI程式，
只封入`assets/scenarios`、`assets/story`、`assets/locales`與`assets/spells.json`。組裝後須切換到空白工作目錄，
直接執行ZIP目錄內的`fd2.exe`並設定`FD2_PACKAGE_SELF_CHECK=1`；其驗收條件與macOS相同：
完整campaign轉場、36個唯一法術ID與全部story引用均通過。任何資料缺漏、程式非零退出、
封包失敗或artifact缺失都必須讓workflow失敗。此項只證明Windows原生程序與公開資料封包，
不取代實體玩家桌面的視窗、鍵盤、存檔、音訊或防毒軟體驗收。

CGO 跨編:`packaging/Dockerfile.mingw` 建一個 `golang:1.22-bookworm` + `gcc-mingw-w64-x86-64` 的
image(`fd2-build-mingw`),並預抓 Go modules、內建`file`／`zip`；正式封包容器關閉網路。
`CGO_ENABLED=1 GOOS=windows GOARCH=amd64 CC=x86_64-w64-mingw32-gcc`。
`-ldflags="-H=windowsgui"` 讓正式版雙擊不彈 cmd 黑窗。

產物 `fd2-windows-x86_64.zip`：`fd2.exe` + Git 追蹤的 `remake/assets/`。Windows 沒有
XDG 慣例,桌面版走 `assetPath()` 三層查找的**第 3 層(cwd 相對)**——玩家自備原版產出的資產放在
`fd2.exe` 旁的 `assets/` 資料夾即可,不強制走 `%USERPROFILE%\.local\share`(該路徑仍是存檔/設定
的落點,兩者不衝突)。

### 3.2 驗證

- `file fd2.exe` 確認 `PE32+ executable (GUI) x86-64, for MS Windows`——交叉編譯產物格式正確。
- ZIP 由同一容器組裝並立即以 `sha256sum -c` 驗證；輸出檔與目錄抽查均為目前
  使用者 UID/GID，不再需要 root 或事後 `chown`。
- Wine 9.0／Xvfb後續已實際接收城鎮輸入、進入商店並寫出可解析F5存檔；這仍是相容層證據。
- 真實[Windows run 33000820996](https://github.com/wicanr2/fd2_re/actions/runs/33000820996)、
  job `98281879552`在`windows-latest`成功完成原生CGO建置、公開資產組裝，並從空白cwd
  以`Start-Process -Wait`執行GUI子系統`fd2.exe`的具型別自我檢查；ZIP、SHA-256及artifact
  上傳亦全部成功。首次run `33000572634`的建置已成功，但PowerShell直接呼叫GUI程式無法
  可靠取得退出狀態；改用明確process owner後通過，故該次失敗分類為驗證腳本問題。
- 尚未證實的是實體玩家桌面的視窗繪製、鍵盤、存檔、音訊、防毒軟體與長時間執行；
  Windows runner的非互動自我檢查不冒稱這些項目完成。

## 4. macOS（工作流程與 bundle 自我檢查已在真實 runner 成功）

### 4.1 為什麼原本不採 docker 跨編

使用者2026-11-13定案：本機三平台建置的 macOS 改用 osxcross，入口見§4.4。下列是原本不採用的理由，
SDK 授權的顧慮仍然成立，所以 SDK 只留在本機映像，不推送、不匯出，也不進任何交付物。

Go 的 CGO 需要目標平台的 C 工具鏈與 SDK headers;Ebiten 的 macOS 後端吃 Cocoa/OpenGL framework,
這些 header 只存在於 macOS SDK 內。跨平台編譯 macOS binary 理論上可行(`osxcross`),但:

- 需要合法取得並打包一份 macOS SDK(Apple SDK EULA 限制只能在 Apple 硬體上編譯 macOS 目標),
  法務風險不是「重」的問題,是「不該做」的問題。
- `osxcross` 建置本身也重(要抽 SDK、編一輪 cctools/clang wrapper),投入產出比很差。

### 4.2 建議路徑:GitHub Actions `macos-14` runner

不跨編,借用 GitHub 提供的 Apple Silicon runner(`macos-14`,免費額度每月 6 小時,足夠這種輕量
build)直接原生編譯。草稿見 `.github/workflows/build-macos.yml`:

- `GOARCH=arm64` 原生編一份、`GOARCH=amd64` + `CGO_CFLAGS="-arch x86_64"` 用系統 clang 的
  universal 工具鏈跨架構編另一份,`lipo -create` 合併成 universal binary(單一 `fd2.exe` 同時
  支援 Apple Silicon 與 Intel Mac,不用像 Windows/Linux 那樣拆兩個產物)。
- 因為 Ebiten macOS 後端只吃系統 framework、不依賴第三方 `.dylib`,不需要 SDL2/C++ 老遊戲那套
  `dylibbundler` 打包工序(對照 `mac-app-cross-pack` skill 的 SDL 案例複雜度低很多)。
- 產 `.dmg`(`hdiutil`,CI 上就是真 macOS,不必走「WSL mkisofs -hfs 土砲」那條路)+ `.tar.gz` 雙保險。
- 版權資產一樣不 ship，`.app` 內只精確複製 Git 追蹤的 `remake/assets/`；
  玩家資產一樣走 XDG fallback(見 §1.2)。

### 4.3 已驗證與仍未驗證項目

真實run `32998426963`已證實雙架構CGO、`lipo`、原生`.icns`、bundle、空白cwd資料解析、
DMG／tar.gz及artifact上傳。仍未驗證的是實體Mac上的視窗、鍵盤、存檔與音訊，以及簽章／公證。
未簽署app可能被Gatekeeper阻擋；測試者可依README使用
`xattr -dr com.apple.quarantine FD2.app`，但這不是正式發行方案。

### 4.4 本機 osxcross 建置（使用者2026-11-13定案）

[build-local-release.sh](../../remake/packaging/build-local-release.sh)在本機Docker依序建三平台引擎包，
輸出與`release.yml`相同的`dist-all/<版號>/patch`、`smoke`及`SHA256SUMS.json`，之後照常交給
[完整版組裝器](../../tools/build_fd2_full_local.py)。

| 平台 | 映像 | 自檢 |
|---|---|---|
| Linux | `fd2-build-appimage:latest`，與CI同一支`build-appimage.sh` | Xvfb下執行AppImage封裝自檢 |
| Windows | [Dockerfile.mingw](../../remake/packaging/Dockerfile.mingw)：trixie、mingw-w64、Wine 10、Xvfb | Wine執行`fd2.exe`封裝自檢 |
| macOS | [Dockerfile.osxcross](../../remake/packaging/Dockerfile.osxcross)：crazymax/osxcross 15.5、trixie | 只做靜態檢查 |

- Go一律1.22.12，ldflags與CI相同。macOS每弧各編一次再`lipo`，`MACOSX_DEPLOYMENT_TARGET=11.0`，
  即Go 1.22支援的最低版本；CI原生版的最低版本是建置機的15.0。
- Linux上無法執行Mach-O，macOS收據狀態為`static-verified`：雙架構、arm64的`LC_CODE_SIGNATURE`、
  只連結`/usr/lib`與`/System/Library`、最低版本與SDK，以及本版功能字串。`collect`須以
  `--allow-static macos-universal`明示接受，VALIDATION另列本機建置的限制。
- 收據的`builder`欄位區分`github-actions`與`local-docker`；Windows本機收據的檢查項目寫明在Wine執行。
- 兩個陷阱：bookworm的Wine 8.0沒有Go 1.22 runtime載入的`bcryptprimitives.dll`；
  osxcross預編工具鏈需要glibc 2.38。兩個映像因此都以trixie為底，Go從官方映像複製。
  Ebiten在套件初始化就建立視窗，Wine自檢需要Xvfb。

## 5. 版權資產分離(三平台一致)

| 內容 | 入庫(git) | 打包進散布物 | 玩家自備位置 |
|---|---|---|---|
| `assets/scenarios/*.json`(節點圖劇本) | ✅ | ✅ | — |
| `assets/story/*.json`(可編輯劇本，原版文字權利不變) | ✅ | ✅ | — |
| `assets/spells.json`(EXE dump 數值) | ✅ | ✅ | — |
| `assets/maps/`、`sprites/`、`music*/`、`portraits/`、`figani/`、`bg/`、`tai/`、`ui/`、`fonts/`、`title/`、`tileset.png`、`map.json`、`map0_units.json` | ❌ | ❌ | `$XDG_DATA_HOME/fd2_re/assets/`(玩家跑 `tools/export_engine_assets.py` 等工具產出) |
| `ANI.DAT`(開場過場,玩家原版檔案本身) | ❌ | ❌ | 同上,`assets/ANI.DAT` |

判準:**已入庫清單 = `remake/.gitignore` 的例外規則**,三個打包腳本(AppImage/Windows/macOS)
都從同一份清單複製,沒有各自維護一份「該打包什麼」的影子清單。

## 6. 檔案清單

```
remake/cmd/fd2/assets.go        資產路徑解析層(assetPath/assetGlob/userDataDir/userDataPath)
remake/packaging/
  AppRun                        AppImage 進入點
  fd2.desktop                   桌面項目
  gen_icon.py / fd2.png         原創圖示(PIL 產生,非抽取素材)
  Dockerfile.appimage           雜湊鎖定工具與相依項目的Linux封包映像
  build-appimage.sh             Linux AppImage單一無網路容器建置腳本
  Dockerfile.mingw              Windows 跨編 docker image 定義
  build-windows.sh              Windows exe 建置腳本(docker fd2-build-mingw)
  dist/                         建置產物(gitignore,可重跑腳本重建)
.github/workflows/build-macos.yml   macOS universal binary、bundle自我檢查與封包流程
```

## 7. 正式啟動契約（READY，2026-09-07）

`v.1.0.3-20260907` 的實際封包揭露兩個阻斷問題：未設定 `FD2_CAMPAIGN` 時只留下
預載戰場；標題原版分離素材缺失時，載入錯誤又會讓該戰場直接顯示。這不能視為
第一關可玩或正常降級。正式啟動必須遵守下列契約：

1. 玩家未提供 `FD2_CAMPAIGN` 時，程式預設載入
   `assets/scenarios/campaign_full.json`；明確的空值或自訂值仍保留給測試與工具。
2. 正常順序是原版開頭排程 → 標題選單 → `START` →
   `story_ch00_handler` → 第 0 章完整對話／演出 → `battle_ch01`。
3. 標題所需的合法匯入素材缺失或格式錯誤時，正式程式必須顯示阻擋訊息並停止
   遊戲輸入；不得落入預載戰場，也不得把此狀態宣稱為可玩封包。
4. 公開封包精確收錄 Git 追蹤的 `remake/assets/`；不得再以手寫子目錄清單遺漏
   `cutscenes/`、`maps/`、`endings/` 等可散布資料。原版衍生影像與音樂仍由合法
   原版匯入，不得公開散布。
5. 本機完整版必須合併可公開資料、執行期分離原版素材及已核准的現代主題；至少
   驗證標題 `surfaces/`、`palette/`、`animations/`、第 0 章 handler binding、
   `music_catalog.json` 與標題／第 0 章曲目實檔。

驗收門檻是從三平台封包結構執行資料自我檢查，以及 Linux 本機完整版在未設定
戰役捷徑的情況下，以正常輸入依序擷取開頭、選單、第 0 章和第一關；音樂須另外
驗證清冊解析及非靜音播放啟動。原版開場對拍只能使用 dosgolem 的同狀態實際擷取，
舊 DOSBox 歡迎畫面不得充當原版開場證據。

2026-09-07 修正後的 Docker 收據：正常啟動整合測試由未設定戰役變數的狀態載入
開頭與 `story_ch00_handler`，標題 `START` 由正式輸入 owner 揭示第 0 章；第 0 章
原生對話再逐拍消費開框、逐字、分頁與收框，最後抵達 `battle_ch01`。公開候選從
Git 清冊複製 441 檔並在封包目錄通過自我檢查；本機候選合併後為 42,720 檔，
640×400 標題選單已實際擷取。FM／MT-32 的 `FDMUS_004` 與 `FDMUS_018` 均完成
Vorbis 解碼及播放器建立。這些收據關閉重製端啟動缺陷，但 dosgolem 的 FD2 分支
目前只到 DOS/4GW／Watcom 初始化與 `FD2 main`，尚不能輸出原版 VGA 開場；因此
原版開場動態對拍與新版本發布仍保持未完成。


## v.1.0.0-20261017 正式第一版契約

狀態：CONFORMED，限本節封包與原生程序驗收。使用者明示發布第一版，指定macOS、Windows ZIP與Linux AppImage；完整識別依版號契約為v.1.0.0-20261017。既有歷史tag／Release不移動、不刪除。30章受控流程驗收及保存例外見[58](58-fd2-exe-re-coverage.md)與[正式台帳](../data/parity-campaign-progress.json)，HD與實體桌面驗收不包含於完成聲明。

正式封包只含引擎、Git追蹤資料與第三方授權文字。原版／私人現代素材留本機，公開包需玩家自備完整合法分離素材；單一extract_all.py或fd2-asset-import並非完整包產生器。使用者資料及存檔仍在XDG_DATA_HOME/fd2_re或使用者家目錄.local/share/fd2_re，不變更正式遊戲規則或save格式。

共用工具為[release.py](../../remake/packaging/release.py)：stage／verify只接納Git公開清單，Windows ZIP驗UTF-8旗標與README BOM／CRLF，attest要求本版本原生自檢成功log，collect必須有三平台同版本／同提交的收據及封包SHA。Linux採[build-appimage.sh](../../remake/packaging/build-appimage.sh)的隔離工具鏈，macOS及Windows沿既有原生CI契約；中央[release.yml](../../.github/workflows/release.yml)先在release分支預檢，三平台通過才允許tag發布job建立草稿、上傳並公開。

正式輸出為dist-all/<版本>/patch/三平台封包、版本根目錄SHA256SUMS.json，以及smoke/原生自檢與限制；work只放中間資料。每包包含完整版號、source commit、LICENSE、third-party與玩家說明。Linux空白cwd及Xvfb、Windows原生GUI子程序、macOS雙架構／bundle原生程序自檢必須成功。macOS未簽章／公證及Windows未簽署如實揭露，不冒稱實體輸入、音訊或Gatekeeper驗收。

發行工具負例測試入口：[test_release_packaging.py](../../tools/test_release_packaging.py)，在Docker內執行python3 -m unittest discover -s tools -p test_release_packaging.py；覆蓋錯誤tag／日期、中文ZIP與執行權限、來源提交不同、封包被修改及缺原生收據。AppImage的[專用context清單](../../remake/packaging/Dockerfile.appimage.dockerignore)只送go.mod／go.sum，不把org_game、work或其他專案輸入送入建置daemon；其他Dockerfile沿原有context。

Linux靜態執行期沿官方type2-runtime 20251108的[MIT授權全文](../../remake/packaging/appimage-runtime-LICENSE)，來源https://github.com/AppImage/type2-runtime/tree/20251108，SHA-256 aa154fc9070614bbe7921f89db11efd1dba7a1f3a41685958110e2230f9c0ca1；與Go／實際模組及X11傳遞依賴授權一併入包。macOS清冊取arm64與amd64依賴聯集，平台原生數字版號欄使用1.0.0，FD2ReleaseVersion及程式版號保存完整識別。

正式版已於2026-10-17 22:48:16台北時間公開為Latest：[Release](https://github.com/wicanr2/fd2_re/releases/tag/v.1.0.0-20261017)。三平台原生建置、自檢、聚合及發布job全數成功，來源d8c361a8324cb19b5a0738897e15c151500a8de8。回下載三包SHA、ZIP CRC、447份公開素材、架構及授權全部通過，實際Linux附件從空白cwd自檢再次成功；[主收據](../data/fd2-release-v.1.0.0-20261017.json)保留檔案大小／SHA及完整限制。

重跑附件核對使用[verify_fd2_release.py](../../tools/verify_fd2_release.py)：在由本專案Dockerfile.appimage建立的fd2-build-appimage:latest內，執行python3 tools/verify_fd2_release.py --version v.1.0.0-20261017 --commit d8c361a8324cb19b5a0738897e15c151500a8de8。允許公開下載網路，repo唯讀，只有work及dist-all可寫，使用目前UID/GID；命令與掛載見主收據及WORKLOG。

第7節的2026-09-07 checkpoint與更早CI數字保留為歷史；目前原版執行器能力、30章及發布狀態由58與本節取代。舊build-windows.sh的packaging/dist是交叉建置中間產物，正式發行由中央release.yml與三個原生工作流程輸出dist-all；不把中間包當現行交付。實機抽測、簽署／公證及HD仍未完成。

## 第一版本機非HD完整包與推廣影片

狀態：CONFORMED，限組包、內容與本輪抽測。交付日期2026-10-18，沿用已發布的
`v.1.0.0-20261017`及相同三平台引擎，沒有移動tag或修改公開Release。
[交付收據](../data/fd2-full-local-v.1.0.0-20261017.json)保存來源、大小、SHA與驗證界線。

- `dist-all/v.1.0.0-20261017/full-local/`提供macOS通用ZIP、Windows x86_64 ZIP及Linux x86_64 AppImage。每包含43,177份資產；Windows三份公開README保留原生CRLF，其餘資產與Linux相同。完整素材含原版衍生美術、文字及音訊，只供合法持有者本機使用，不入Git或公開Release。
- `assets/`保存正式公開劇本及補齊的執行期素材，`pack/`保持獨立。Linux AppRun與macOS啟動器設定包內素材路徑；Windows解壓後執行`開始遊戲.bat`。三平台README均說明原版像素風格、存檔位置與平台限制。
- 三包實際解包逐檔SHA、ZIP CRC、全部非ASCII名稱的UTF-8旗標、README BOM／CRLF、GUI PE、雙架構Mach-O、bundle、啟動器及授權均通過。實際完整AppImage與Windows ZIP均完成自檢及預設場景擷取；Windows為Wine輔助，macOS完整包未執行，實機輸入／存讀檔／音訊仍由#9追蹤。
- `promo/`保存138.035秒H.264／AAC影片、16份抽樣圖、音畫檢查、權利與操作紀錄。正常開場及START至第一章，實際選人、移動與互相攻擊後，以已驗證首章通關存檔經F9接續城鎮，買入兩件藥草，金幣1000→980。影片明示接續與非HD；技術段介紹可編輯流程、dosgolem、AFM／中文字模及Go／Ebiten。
- 影片完整解碼、字幕邊界及交易通過。平均音量−20.7dB、峰值−2.7dB；2.5秒遊戲區黑幕為實際戰鬥返回轉場，靜止及靜音窗逐項判讀，不隱藏或誤稱擷取中斷。驗證後刪除19份暫存錄影及剪輯檔，正式影片、操作、必要PNG與收據保留。

重建使用[組裝器](../../tools/build_fd2_full_local.py)的`stage`及`package`，在本專案
`fd2-build-appimage:latest`內執行；輸入為不可變的三份公開包、本機合法
`remake/generated-assets/fd2-original-b97caf22/`及`remake/assets/`。
先驗來源與公開基底，再補缺檔；工具拒絕覆寫既有正式輸出。
[獨立核對器](../../tools/verify_fd2_full_local.py)直接讀三個成品，
[啟動抽測](../../tools/smoke_fd2_full_local.sh)只在Docker內執行。
`DELIVERY-SHA256SUMS.json`列出七份正式交付物；原公開`SHA256SUMS.json`保持。

影片採[製作規格](../data/fd2-promo-v.1.0.0-20261017.json)、
[擷取器](../../tools/capture_fd2_release_promo.sh)、
[普通輸入記錄器](../../tools/operate_fd2_promo.py)、
[合成器](../../tools/build_fd2_release_promo.py)及
[驗證器](../../tools/verify_fd2_promo.py)，使用
[錄影工具鏈](../../tools/docker/fd2-promo.Dockerfile)。來源素材維持唯讀，所有正式媒體留本機。

## Rust 版 CI 與 Linux glibc 下限（2026-12-06）

使用者 2026-12-06 決定 `.github/workflows/` 改建 Rust 版（`remake-rs/`），定案與驗證見 [119](../goal/119-goal-rust-bevy-rewrite-20261113.md)。Go 版不再由 CI 建置；`remake/packaging/` 註解裡提到的 `build-*.yml` 指切換前的版本，以 `git show db5c7f05:.github/workflows/build-macos.yml` 查看。

| 流程 | runner | 作法 |
|---|---|---|
| `build-linux.yml` | `ubuntu-24.04` | 建 `fd2-rust`、`fd2-rust-appimage` 映像；[cargo-fetch.sh](../../remake-rs/packaging/cargo-fetch.sh) 抓 crate，是唯一開網路的步驟；[build-appimage.sh](../../remake-rs/packaging/build-appimage.sh) 在無網路容器內編譯、組 AppImage、Xvfb 下自檢正反例 |
| `build-windows.yml` | `windows-2022` | rustup 鎖 1.99.1，目標 `x86_64-pc-windows-gnu`，以 MSYS2 mingw64 連結；[native-windows.ps1](../../remake-rs/packaging/native-windows.ps1) 原生自檢正反例 |
| `build-macos.yml` | `macos-15` | 兩個 Apple 目標各編一次再 `lipo`；[native-macos.sh](../../remake-rs/packaging/native-macos.sh) 的靜態檢查與 `inner-macos.sh` 相同，另跑原生自檢正反例，runner 有 Rosetta 時 x86_64 切片也自檢 |
| `build-wasm.yml` | `ubuntu-24.04` | [build_rust_wasm.sh](../../tools/build_rust_wasm.sh)；分離素材給空目錄，產物停在缺素材的阻擋畫面 |
| `release.yml` | `ubuntu-24.04` | `remake-rs/packaging/release.py collect` 只收 `passed` 且來源提交相同的收據；R8 切換前，tag 只建預先發行 |

- CI 收據的 `builder` 是 `github-actions`，自檢在原生系統執行。本機 Docker 版維持 `local-docker`：Windows 在 Wine 自檢，macOS 只做靜態檢查（`static-verified`）。
- `CARGO_TARGET_DIR` 放在 runner 暫存目錄。`remake-rs/target` 沒有被 `.gitignore` 排除，放在儲存庫內會讓收據的 `source_dirty` 成立。
- Windows runner 預設 `core.autocrlf=true`，checkout 前先關掉。

**Linux glibc 下限**

- 執行檔本身的非弱版本需求最高是 2.35。Debian 13 的 libudev 與它連結的 libcap 需要 2.38。
- `fd2-rust-appimage:1.99.1-r2` 多一個 Debian 12 階段：把 `libudev1` 252.39-1~deb12u2 的 `libudev.so.1`（需要 2.34，不連結 libcap）連同授權檔與 `manifest.json`（套件、版本、SHA-256）放進 `/opt/fd2-oldlibs`。
- `inner-appimage.sh` 以 `LD_LIBRARY_PATH` 讓 linuxdeploy 帶這一份。linuxdeploy 會把它的 RUNPATH 改成 `$ORIGIN`，檔案雜湊因此改變。`release.py system-licenses` 先核對映像內原檔的 SHA-256 等於 manifest，再核對 AppDir 那一份的 GNU build ID 與原檔相同，任一段不符就建置失敗；授權文字取這個套件版本的，記在 `third-party/system/system-libraries.json` 的 `pinned`。
- 封包 README 寫需要 glibc 2.35 以上（Ubuntu 22.04、Debian 12 或更新版本）。`inner-appimage.sh` 以 `readelf -V` 算出執行檔加內附共享庫的非弱需求，高於 README 的數字就建置失敗。

## Rust 版本機完整版（v.2.0.0-20261209）

使用者 2026-12-09 決定以 Rust 版重新打包本機完整版，定位是人工驗收用的預先發行。發行說明見 [`v.2.0.0-20261209`](../releases/v.2.0.0-20261209.md)。

- 引擎包由 [build-local-release.sh](../../remake-rs/packaging/build-local-release.sh) 在本機 Docker 建置（§4.4），放在 `dist-all/<版號>/patch/`。
- [組裝器](../../tools/build_fd2_full_local.py) 的 `stage --engine rust` 改用 Rust 引擎包，說明文字改寫成工具列操作（F2／F11 不是快捷鍵），限制欄依本機實際做過的檢查填寫。組裝在 `fd2-rust-appimage:1.99.1-r2` 內執行，三份 Noto CJK 字型與授權由 `--cjk-font` 等參數指定的掛載路徑讀入。
- [獨立核對器](../../tools/verify_fd2_full_local.py) 會寫 `dist-all/<版號>/smoke/full-local-content.json`：交付目錄掛唯讀時，`smoke/` 要另外掛成可寫。
- 開窗抽測：Linux 完整包以 [smoke-title.sh](../../remake-rs/packaging/smoke-title.sh) 在 Xvfb 下播完開場到標題選單；Windows 完整包在 Wine 只能自檢，開窗時 wgpu 拿不到裝置（`Device(Lost)`）。
- 推廣片以 Rust 版重錄：錄影程式 `remake-rs/crates/fd2-app/src/bin/fd2_record.rs`、驅動 [fd2_rust_promo_recorder.py](../../tools/fd2_rust_promo_recorder.py)、批次 [record_fd2_rust_promo.sh](../../tools/record_fd2_rust_promo.sh)，剪輯與驗證由 [build_fd2_rust_promo.sh](../../tools/build_fd2_rust_promo.sh) 串起。分鏡沿用 v.1.1.10 的剪輯表，窗口位移由 [plan_fd2_rust_promo.py](../../tools/plan_fd2_rust_promo.py) 的 `CUTS` 決定。

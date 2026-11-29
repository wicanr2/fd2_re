# 91 — FD2 remake 目前未完成項

未完成項的唯一權威是 GitHub Issues（[`wicanr2/fd2_re`](https://github.com/wicanr2/fd2_re/issues?q=is%3Aissue+label%3Aworklist)，
標籤 `worklist`）。[`docs/data/fd2-worklist.json`](../data/fd2-worklist.json) 是
`tools/fd2_worklist_issues.py pull` 拉下來的快照；下面那一節由
[`tools/fd2_worklist.py`](../../tools/fd2_worklist.py) 從快照產生，**不要手改**，
改了下一次 pull／render 就會被蓋掉。

每一條掛一個 `verify`：跑起來為真代表這一條仍然未完成，為假就是東西做好了而條目
沒改。這樣「動手前先確認那條還成不成立」不必靠人記得。

2026-10-15 使用者要求重製完成與HD優先。GitHub Issues已標示P0～P3，
暫停項保持開啟並加上`狀態:暫停`；開啟不代表本輪應執行。
總項只彙整子項，不以Issue數量換算完成度。實際程式、章台帳與證據分層見[58](58-fd2-exe-re-coverage.md)。

| 優先級 | 執行順序與範圍 |
|---|---|
| P0 | [#203](https://github.com/wicanr2/fd2_re/issues/203)工具鏈及[#205](https://github.com/wicanr2/fd2_re/issues/205)IRQ7鏈已限定驗收，接續[#142](https://github.com/wicanr2/fd2_re/issues/142)第24章 → [#199](https://github.com/wicanr2/fd2_re/issues/199)第25～30章與結局 → [#200](https://github.com/wicanr2/fd2_re/issues/200)補第1～3章。事件[#33](https://github.com/wicanr2/fd2_re/issues/33)隨相關章收斂；[#14](https://github.com/wicanr2/fd2_re/issues/14)為總項 |
| P1 | 與主線交錯處理[#201](https://github.com/wicanr2/fd2_re/issues/201)現代素材需求與[#202](https://github.com/wicanr2/fd2_re/issues/202)正常路徑，總項[#4](https://github.com/wicanr2/fd2_re/issues/4)。[#204](https://github.com/wicanr2/fd2_re/issues/204)先確認高解析範圍。HUD #41、戰鬥 #12、身份 #6、音訊 #15併入代表性驗收；造成實際玩家阻擋時優先修正 |
| P2 | 平台與交付#7／#8／#9，最後處理編輯器#10／#11。原先最後處理的前置排除暫停研究與非阻擋診斷，避免永久等待 |
| P3 | #52／#197第12章單像素目標追蹤維持暫停；#198全檔C匹配依使用者要求暫停。保留證據與未完成狀態，不作P0／P1／P2前置 |

```sh
tools/fd2_worklist_issues.py pull   # 從 GitHub 拉下開著的條目，重寫快照（主機，要 gh 登入）
tools/fd2_worklist.py verify        # 逐條檢查，發現訊號消失的條目就以 exit 1 收場
tools/fd2_worklist.py render        # 重寫下面的產生區塊
python3 -m unittest discover -s tools -p 'test_fd2_worklist.py'
```

條目做完就在 GitHub 關掉那個 issue（`tools/fd2_worklist_issues.py close <id> <留言>`），不是在這裡打勾，也不是改快照。

其他入口：

- 每一題的 RE／資料／正式執行期／E2 分層現況：[`58-fd2-exe-re-coverage.md`](58-fd2-exe-re-coverage.md)
- 介面覆蓋率與尚未關閉的關卡：[`57-ui-evidence-matrix.md`](57-ui-evidence-matrix.md)
- 各輪的工作記錄、勘誤與位址出處：[`91-worklist-history.md`](91-worklist-history.md)
- 已閉合位址的「不要重做」索引在 `58`；重開條件是輸入雜湊不同、原始指令或跳表
  直接反證、同狀態執行結果矛盾，或主證據缺少它聲稱具備的 writer／consumer。

<!-- BEGIN fd2_worklist.py render；不要手改這一段 -->

共 39 條未完成項。權威是 GitHub Issues（標籤 `worklist`），[`docs/data/fd2-worklist.json`](../data/fd2-worklist.json) 是拉下來的快照，本節由 [`tools/fd2_worklist.py`](../../tools/fd2_worklist.py) 產生。

`要人判` 的條目沒有機器訊號，每一輪都會被列出來——沉默不等於通過。
新增、修改、關閉條目都在 GitHub 上做（[`tools/fd2_worklist_issues.py`](../../tools/fd2_worklist_issues.py) 的 `new`／`close`），之後 `pull` 更新快照。

## re — 原版證據還沒閉合

### P2 經驗累計寫入端0x1ECC7的語意

`exp-writer-1ecc7-semantics` · RE待解 · [#316](https://github.com/wicanr2/fd2_re/issues/316) · 仍未完成 · 自承還在 docs/data/ida/fd2_command_experience_writers_20261114.json

IDA 9.4列出[0x53EC8]的直接寫入端時，函式0x1ECC7（由0x1E856呼叫）在0x1F024／0x1F03C以mov覆寫累計，不是累加。呼叫情境與覆寫值的來源未查。證據見docs/data/ida/fd2_command_experience_writers_20261114.json的not_resolved。

怎樣算做完：以IDA直接指令與caller閉合0x1ECC7覆寫的情境與數值來源，寫入證據檔並登記58；若屬玩家可達路徑，重製端依規格接線。

## data — 可編輯資料還沒就緒

### P1 HD／現代主題總項：素材覆蓋、正常路徑與交付驗收

`modern-theme-prototype-status` · 工作 · [#4](https://github.com/wicanr2/fd2_re/issues/4) · 仍未完成 · 要人判

音速刃已補受控章前來源的普通鍵盤選人、十字目標、取消／重選、施放、途中F2、自然返回及保存／新程序LOAD。共用owner觀測改讀真實指令ID，#281由提交6ac91c8c修正關閉；正式交易、排程、傷害及存檔格式保持。原始audit、實際HD斬擊與反例均核對，README改用普通遊玩總覽。唯一數量及限制依58／61及HD主收據command30_normal_gui_followup_20261026。

章前來源經正式JOIN及原生升級writer取得技能，含明示強化政策，不代表自然招募、原版動態或完整章節。完整戰鬥HD與集中造型／效能等原驗收仍待；本父項保持OPEN。

戰場資訊窗已補四語條件與固定標籤，沿原來源ID、章號分支、數值與開收流程；正常四語／兩主題開關、F2／F4、返回及保存冷讀通過。像素繁中保留原圖字，其餘語系保留原框，HD沿既有細框與字區。來源／長譯文、缺翻譯拒收、實際PNG及反例均已驗，工單#280由提交7bbce98f完成關閉。唯一數量與限制依58、61及HD主收據system_info_locales_followup_20261026，README新增四語實際遊戲總覽。

本輪沒有新美術包、改正式規則或存檔，也沒有新DOS原版動態對拍。其餘HD1介面、未登錄地形與集中人工／平台仍待；父項保持OPEN，未發布新版。

戰場資訊四面板已接入HD細框、數字、標題與條件文字，沿原生12拍開收及裁切位置，矩形外保留HD地圖。完整Game.Draw／F2、同frame獨立地圖控制組、最終GPU及正常PNG重建均通過；普通鍵盤空地系統環、巢狀資訊、三次開關、F2原任意鍵收合、返回與保存冷讀通過。唯一數量、來源與資源限制依58、61及HD主收據system_info_hd_followup_20261026，README新增實際遊戲總覽。

此項保留原文字，四語勝敗條件及固定標籤另列#280，不冒稱翻譯完成。本輪沒有新增美術包、改遊戲規則或存檔格式，也沒有新的DOS原版動態對拍。其餘HD1操作介面、未登錄地形及集中人工／平台仍待；本項保持OPEN。

回復術13～16已補正常第23章選人、取消與施放，另一次13專驗途中F2。實際HD光環／綠字、逐拍唯一扣MP、正常返回、F5／F2與新程序標題LOAD通過；獨立PNG核對及變造收據反例通過。來源為既有強化槽且全員滿血，限定演出與滿血上限，不新增正回復量、原版動態或完整章節聲明。唯一數量、資源限制與來源依58、61及HD主收據heal_normal_gui_followup_20261026，README新增實際視窗總覽。HD1其餘接線及集中人工／平台仍待；本項保持OPEN。

HD1原生地圖資訊窗的細框、A／D、HP與已登錄地形縮圖已接入，沿既有HD人物、原位置與層序。六種地形修正、血量邊界、完整GPU／F2、事件位移與省略、同來源框外保持、實際圖源及收據反例均已驗證。唯一數量、來源與記憶體限制依58、61及HD主收據map_hud_hd_followup_20261026。共用面板十個分類／裝備／狀態圖示保持。

正常首章標題LOAD、走行／行動環、兩場演出取樣及F9回載、Home狀態／指令頁、F2與保存／新程序LOAD通過。自然返回與戰後保存按獨立收據分列，不從攻擊擷取推定。HD1正式版仍有未登錄地形、其餘操作介面與集中人工／平台驗收待完成；本輪優先HD1，HD2既定方向保留，尚未發布新版。新增工具列控制是否列為本版發行門檻待使用者決定。

六種狀態到期提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容。四語完整Game.Draw、代表階段F2、原生倒數／扣血／死亡順序、一次恢復、損壞來源拒收及保存冷讀回歸通過；獨立核對最終PNG與實際文字。來源及永久重跑為58、61及HD主收據transient_expiry_hd_followup_20261026。

限定CONFORMED-SCOPED／RUNTIME-E1：使用明示seed7、selector2、六counter=1、HP100/100及基礎AP100／DP60／DX20的typed槽；DATO9與位置沿受控fixture，不宣稱正常角色配置或取得狀態。GPU207.025秒、峰值6363865088 bytes，接近6GiB且無OOM，不能推論平台餘裕。README新增四語完整畫面總覽；其他框線、地形／HD2／完整介面／工具列及集中正常／人工／平台仍待。

共用戰鬥面板框線、分隔線與HP／MP條已直接HD繪製，保留原點、凍結數值、當次色盤、層序及捲動。十六來源入口、24來源GPU、八組原生bar邊界、31份Go閘門與十二完整流程通過；24／29／30共223完整畫布獨立合成、累計40面板／色盤組與十五反例通過。規則、保存、清冊及私人素材包未改。

首章既有來源槽普通LOAD、攻擊、自然返回、F2、保存與新程序LOAD通過；兩面板72未遮擋幾何點及19主要PNG，README新增完整實際畫面。GUI295.292秒、峰值4775550976 bytes；Go驗證容器累計峰值達6GiB、無OOM／逾時，不推論平台餘裕。其他介面、HD2、工具列其餘控制／速度／海報與全部HD後集中人工及平台仍待。來源及永久重跑依58、61與HD主收據battle_panel_chrome_followup_20261026。

使用者已選1920×1200畫布、480×480頭像及清晰黑體，並確認HD2斜角站姿、雙側海報與單列頂端浮出工具列方向。刪除高解析範圍尚未選定及僅有原生尺寸候選的過期停止線。

現行頭像、字型、人物／戰鬥演出、部分地形與HUD已分切片接入並驗證；浮出工具列主題／四語系與蓋亞v2正常流程已有目前收據。目前狀態依[58](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/58-fd2-exe-re-coverage.md)，契約及重跑入口依[61](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/61-modern-theme-runtime-spec.md)，主收據為docs/data/fd2-modern-hd-battlefield-20261019.json。

仍需其餘地形、HD2圖源、完整HUD與操作介面、介面／主題獨立控制、字級／加速／海報漸層，以及全部HD後集中正常玩家／人工／平台與封包驗收。總項保持開啟。子項以#201、#202、#204與#263為入口，不沿用已關閉工具鏈工單作阻擋。

使用者2026-10-25定案：已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍。過期或與指示衝突的停止線直接刪除，不以逐幀一致重開；傷害公式允許後續調整，原版預設值保留。全部HD先接上，再集中人工確認。

素材沿清冊白名單保存於唯一私人庫；公開庫只放引擎、清冊、收據與已授權總覽。

怎樣算做完：素材覆蓋及正常路徑子項完成；高解析範圍經使用者確認並依其規格驗收；catalog／loader／同步工具的正式狀態一致；私人包與封包驗收通過後才將總項結案。

### 四筆角色身份的多名稱已分類，剩人複核

`editor-identity-ambiguity` · 工作 · [#6](https://github.com/wicanr2/fd2_re/issues/6) · 仍未完成 · 自承還在 remake/assets/editor-canonical/character-identity.json

排程：P1，併入代表性玩家路徑與素材驗收；保持原驗收條件，不以綠色單元測試代替人工聽辨或正常路徑。

native-0／native-1／native-7／native-96 的多個候選名稱已由資料本身分成兩類：章節互不重疊的是同一身份在不同段落的稱呼（索爾／索爾(少年)、刺客／蘭斯洛特），同章且共同前綴加單一編號的是多個雜兵共用一個 sprite（強盜 B/C/L/M/N）。診斷都帶著章節依據，severity 從 error 降為 note，canonical 已無未分類衝突。剩下的是人複核那個分類對不對——判準是從資料算的，不是從劇情知識來的。

怎樣算做完：人複核四筆的分類；若有誤判就調整判準並重生 bundle。

### P0 補齊剩餘回合事件：增援、AI、鏡頭、演出與對白

`turn-event-handlers-partial-transcription` · 缺陷 · [#33](https://github.com/wicanr2/fd2_re/issues/33) · 仍未完成 · 要人判

2026-10-16目前：第26章event57九列已完整轉寫並消費，操作為依當前round生成group、pan(9,0)、delay400。沿固定EXE／既有IDA9.4 sub_354DD 33 bytes及353C4..353DA共用尾段建立READY契約，再實作與同狀態重播，沒有新matching編譯。

原版r4正常觀測T2／4／6／8／10／12／15／16／17九波，之後才一次清敵；完整Game 913筆AI零順序分歧、行為／節點／交易通過，22987 bytes整檔SAV嚴格相同。按111章前作弊政策列PLAYER-E2，畫面參考，不證明自然戰鬥難度。正式收據docs/data/ui-traces/parity-ch26.json；主契約docs/data/ida/fd2_turn_event57_20261016.json。

全域tools/sync_native_turn_events.py --check通過，尚未轉寫13筆；本項保持開啟。現況數量與分布唯一入口為58及可重跑工具，不由單章passed推定其他事件完成。後續隨相應正常章路徑補足，不能以清敵略過未驗事件。

以下保留較早歷史，文中22／23筆與第26章待驗均已被上述新收據取代。

2026-10-16目前：第25章event56正式完整流程已按111明示保存政策驗收，240筆AI零分歧。#212不再阻塞；下一章26的event57待正常原版收據後接完整consumer。全域剩餘數量仍依58及sync工具，不從本次驗收政策推定其他事件完成。下列為歷史。

2026-10-15最新：第25章T6 event56已按READY契約接上完整pan(6,40)、group1、ACTING74、text5及134E4重設pose。正常原版r4及完整Game重播確實消費，240筆AI順序零分歧；全域--check通過，未轉寫22筆。第25章完整保存尚因#212未過，不稱本章PLAYER-E2；下一章26事件待本章驗收後接續。主契約docs/data/ida/fd2_turn_event56_20261015.json。下列記錄保留為歷史。

2026-10-15 更新：第24章event54完整九操作已轉寫，四筆T2／4／7／10控制列同步到正式及canonical劇本。來源為既有IDA9.4與固定EXE的125 bytes核對；補足四角鏡頭與等待，規格先達READY再實作。主契約docs/data/ida/fd2_turn_event54_20261015.json。既有短鏈13張完整RGB、行為／節點／完整SAV回歸通過，本輪T2／4／7／10至T11、戰後、記錄／保存及退出列表已通過流程三閘門，兩側完整SAV相同；280筆AI入口零順序分岔。#207／#208已限定修正並關閉，正式收據docs/data/ui-traces/parity-ch24.json。下一個事件為第25章T6 event56，仍須取得該章正常原版收據後接完整劇本。依使用者最新定案，畫面只作參考，不因逐幀差異阻塞流程；未轉寫事件仍須逐章補足，不能用清敵掩蓋。

排程：P0，與相關章的正常玩家路徑一起處理。2026-10-15 容器執行全域 sync --check 通過，但仍有未轉寫事件；唯一數量與分布見 [58](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/58-fd2-exe-re-coverage.md)。

既有完整轉寫與已通過章保持。優先補第24～26章會被正常路徑消費的事件，再補第1～3章及第21／22章剩餘事件。每個handler須保留完整動作與參數、共享尾段、READY審查及正式consumer，不能只把增援資料視為完整事件。

FDFIELD回合事件由完整具型別處理器降成正式劇本，保留增援、AI模式、鏡頭、演出與對白；不得只保留spawn。原始表為0x51B91，工具為tools/extract_native_death_events.py與tools/sync_native_turn_events.py。

2026-10-15較早快照：當時全域--check通過，仍有23筆未轉寫；現況見本文首段及58。原先「其餘57筆、只有第四／五章」是歷史快照，不能作目前待辦。現已轉寫的章由工具直接列出；其餘依111正常章收據逐章處理，不先批次替換。

本輪補第十七章event40：group2後鏡頭(17,37)與text1三句。固定EXE／IDA9.4全handler與共享尾段經READY審查，再由正式lower同步到scenarios及canonical。正常Game確實消費原先缺失三句，124筆AI零順序分歧，98張畫面與酒店SAV保持。#195／#196工具補正後同來源四gate皆通過。既有第17章PLAYER-E2保持，未重新執行原版或新增章收據。

主契約：docs/data/ida/fd2_turn_event40_20261006.json；唯一分層現況見58。剩餘未轉寫列分布於第1／2／3／21／22／25／26章，本題維持開啟。

怎樣算做完：tools/sync_native_turn_events.py --check（不帶 --chapters）通過，報告裡「尚未轉寫的回合事件」為 0，且每一章的擴充都有該章 111 收據。

### P1 HD素材覆蓋：由正式玩家consumer列出缺件並補齊

`modern-theme-player-asset-coverage` · 工作 · [#201](https://github.com/wicanr2/fd2_re/issues/201) · 仍未完成 · 要人判

音速刃已補受控章前來源的普通鍵盤選人、十字目標、取消／重選、施放、途中F2、自然返回及保存／新程序LOAD。共用owner觀測改讀真實指令ID，#281由提交6ac91c8c修正關閉；正式交易、排程、傷害及存檔格式保持。原始audit、實際HD斬擊與反例均核對，README改用普通遊玩總覽。唯一數量及限制依58／61及HD主收據command30_normal_gui_followup_20261026。

章前來源經正式JOIN及原生升級writer取得技能，含明示強化政策，不代表自然招募、原版動態或完整章節。完整戰鬥HD與集中造型／效能等原驗收仍待；本父項保持OPEN。

戰場資訊窗已補四語條件與固定標籤，沿原來源ID、章號分支、數值與開收流程；正常四語／兩主題開關、F2／F4、返回及保存冷讀通過。像素繁中保留原圖字，其餘語系保留原框，HD沿既有細框與字區。來源／長譯文、缺翻譯拒收、實際PNG及反例均已驗，工單#280由提交7bbce98f完成關閉。唯一數量與限制依58、61及HD主收據system_info_locales_followup_20261026，README新增四語實際遊戲總覽。

本輪沒有新美術包、改正式規則或存檔，也沒有新DOS原版動態對拍。其餘HD1介面、未登錄地形與集中人工／平台仍待；父項保持OPEN，未發布新版。

戰場資訊四面板已接入HD細框、數字、標題與條件文字，沿原生12拍開收及裁切位置，矩形外保留HD地圖。完整Game.Draw／F2、同frame獨立地圖控制組、最終GPU及正常PNG重建均通過；普通鍵盤空地系統環、巢狀資訊、三次開關、F2原任意鍵收合、返回與保存冷讀通過。唯一數量、來源與資源限制依58、61及HD主收據system_info_hd_followup_20261026，README新增實際遊戲總覽。

此項保留原文字，四語勝敗條件及固定標籤另列#280，不冒稱翻譯完成。本輪沒有新增美術包、改遊戲規則或存檔格式，也沒有新的DOS原版動態對拍。其餘HD1操作介面、未登錄地形及集中人工／平台仍待；本項保持OPEN。

回復術13～16已補正常第23章選人、取消與施放，另一次13專驗途中F2。實際HD光環／綠字、逐拍唯一扣MP、正常返回、F5／F2與新程序標題LOAD通過；獨立PNG核對及變造收據反例通過。來源為既有強化槽且全員滿血，限定演出與滿血上限，不新增正回復量、原版動態或完整章節聲明。唯一數量、資源限制與來源依58、61及HD主收據heal_normal_gui_followup_20261026，README新增實際視窗總覽。HD1其餘接線及集中人工／平台仍待；本項保持OPEN。

HD1原生地圖資訊窗的細框、A／D、HP與已登錄地形縮圖已接入，沿既有HD人物、原位置與層序。六種地形修正、血量邊界、完整GPU／F2、事件位移與省略、同來源框外保持、實際圖源及收據反例均已驗證。唯一數量、來源與記憶體限制依58、61及HD主收據map_hud_hd_followup_20261026。共用面板十個分類／裝備／狀態圖示保持。

正常首章標題LOAD、走行／行動環、兩場演出取樣及F9回載、Home狀態／指令頁、F2與保存／新程序LOAD通過。自然返回與戰後保存按獨立收據分列，不從攻擊擷取推定。HD1正式版仍有未登錄地形、其餘操作介面與集中人工／平台驗收待完成；本輪優先HD1，HD2既定方向保留，尚未發布新版。新增工具列控制是否列為本版發行門檻待使用者決定。

六種狀態到期提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容。四語完整Game.Draw、代表階段F2、原生倒數／扣血／死亡順序、一次恢復、損壞來源拒收及保存冷讀回歸通過；獨立核對最終PNG與實際文字。來源及永久重跑為58、61及HD主收據transient_expiry_hd_followup_20261026。

限定CONFORMED-SCOPED／RUNTIME-E1：使用明示seed7、selector2、六counter=1、HP100/100及基礎AP100／DP60／DX20的typed槽；DATO9與位置沿受控fixture，不宣稱正常角色配置或取得狀態。GPU207.025秒、峰值6363865088 bytes，接近6GiB且無OOM，不能推論平台餘裕。README新增四語完整畫面總覽；其他框線、地形／HD2／完整介面／工具列及集中正常／人工／平台仍待。

共用戰鬥面板框線、分隔線與HP／MP條已直接HD繪製，保留原點、凍結數值、當次色盤、層序及捲動。十六來源入口、24來源GPU、八組原生bar邊界、31份Go閘門與十二完整流程通過；24／29／30共223完整畫布獨立合成、累計40面板／色盤組與十五反例通過。規則、保存、清冊及私人素材包未改。

首章既有來源槽普通LOAD、攻擊、自然返回、F2、保存與新程序LOAD通過；兩面板72未遮擋幾何點及19主要PNG，README新增完整實際畫面。GUI295.292秒、峰值4775550976 bytes；Go驗證容器累計峰值達6GiB、無OOM／逾時，不推論平台餘裕。其他介面、HD2、工具列其餘控制／速度／海報與全部HD後集中人工及平台仍待。來源及永久重跑依58、61與HD主收據battle_panel_chrome_followup_20261026。

全部HD尚未完成。先完成全部HD串接，再集中人工確認與回報。目前狀態依[58](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/58-fd2-exe-re-coverage.md)，契約及重跑入口依[61](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/61-modern-theme-runtime-spec.md)，主收據為docs/data/fd2-modern-hd-battlefield-20261019.json。

人物、指令與效果的目前覆蓋以受版控consumer盤點及實際清冊為準，已驗切片不因舊缺件列表重開。原signal: killed已定位4 GiB核心OOM；既有標準8 GiB／4 CPU回歸及後續有界切片收據保留，不要求為同一歷史失敗反覆重跑。

仍須補其餘地形、HD2人物及地形圖源、完整HUD與操作介面、工具列其餘控制。來源要沿正式consumer接入，缺件明示且切換原子；登錄後同步私人庫。正常玩家及集中人工／平台依#202、#204與#263，來源齊全不等於所有玩家流程已驗。

使用者2026-10-25定案：已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍。過期或與指示衝突的停止線直接刪除，不以逐幀一致重開；傷害公式允許後續調整，原版預設值保留。全部HD先接上，再集中人工確認。

怎樣算做完：受版控需求盤點可重跑，列出來源與consumer；既有已核准現代替換範圍零非預期缺件，其他畫面各有明示分類與決策；缺件拒收與原子切換回歸通過，私人包雜湊及遠端HEAD可核對。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### P2 校譯新恢復終局六段的簡中、英文與日文候選

`ending-six-restored-lines-locale-review` · 工作 · [#239](https://github.com/wicanr2/fd2_re/issues/239) · 仍未完成 · 要人判

FDTXT031 strings40..45原版尾聲先前未納入可編輯劇本，完整60句索引已補回。三語新候選依既有遷移工具加入，明示machine_draft，六個canonical line_id及來源SHA凍結於supplements；不冒稱人工審校。原版繁中終局以分離原始字模播放，不由此推定三語已驗收。

怎樣算做完：由使用者或譯者核對六段來源、專名與語氣後逐筆reviewed，保存校譯紀錄並更新受控六句待審範圍；其他已審校譯文保持。

證據：`docs/data/localization/ending-story-supplements.json`

### HD美術下部分說話者沒有HD頭像，那幾句對白可能畫不出來

`hd-missing-speaker-portraits` · 缺陷 · [#320](https://github.com/wicanr2/fd2_re/issues/320) · 仍未完成 · 要人判

2026-11-15 診斷 v.1.1.11 玩家回報的 HD 對白問題時順帶發現（只讀程式推論，尚未實測）：

- speaker 77「刺客隊長」沒有 HD 頭像。第三章第 3 回合事件走舊對話框，`remake/cmd/fd2/main.go` 約 10067 行（v.1.1.14 行號約 10070）找不到 HD 頭像時直接結束整個 `Draw`，那幾句的頭像與文字都不會畫出來。
- 第十七章戰場事件有 68 號說話者，同樣沒有 HD 頭像；照程式，HD 下故事對白預備會回 `native story dialogue: modern portrait for speaker 68 is unavailable`。真實第十七章戰場的說話者解析沒有實測。

要做：盤點正式章節對白用到的全部說話者，列出 HD 主題缺頭像的清單；決定缺圖時的行為（補 HD 頭像，或退回原版頭像），不讓整幀消失或報錯。Go 版凍結，修正需另徵使用者同意；Rust 版於 R6 處理。

出處：`work/gpf-20261115/`（本機診斷收據）、v.1.1.14 發行說明「已知限制」。

怎樣算做完：列出正式章節對白用到、HD 主題缺頭像的全部說話者；HD 美術下這些對白不會讓 Draw 提早結束或報錯（補圖或退回原版頭像），並以真實 HD 包實測第三章第 3 回合與第十七章的對白。

## runtime — 還沒接進正式執行期

### P1 補齊剩餘 HUD 重繪：玩家確認、物理返回與劇情關框

`hud-anchor-attack-and-message-redraws` · 缺陷 · [#41](https://github.com/wicanr2/fd2_re/issues/41) · 仍未完成 · 自承還在 docs/knowledge-base/56-fd2-remake-sdd.md

排程：P1；若在P0章路徑造成差異，當場提升為該章阻擋。

死亡最後steady的0x1DEAE及已證實196CB戰場END／獎勵closing已接線並有有限回歸。剩餘為玩家指令確認的0x1D3FF、普通物理0x1563B／0x1565C與尚未覆蓋的劇情／升級closing。0x15510屬簡略演出，不能接到普通full攻擊。逐caller證據與目前consumer以 [HUD主契約](https://github.com/wicanr2/fd2_re/blob/main/docs/data/ida/fd2_hud_redraw_20261006.json) 及56為準。

利用後續正常章收據確認，不重跑已passed章，不重解已閉合caller，也不以額外評估點消除未知差異。

怎樣算做完：以原版 eip-trace（或同狀態擷取）證明這三類重繪發生的時機與當時的閘門／可見游標，接到同一個入口。不為了驗收重跑已 passed 的章（使用者 2026-09-18 定案）：以之後正常排程的新章收據順帶確認即可，沒有出現對應時點就在 56 §#40 記錄仍未被覆蓋。

### P1 HD高解析呈現：原生面板字型、介面、戰場與平台驗收

`modern-theme-highres-prototype` · 工作 · [#204](https://github.com/wicanr2/fd2_re/issues/204) · 仍未完成 · 要人判

使用者2026-10-28定案：先完成HD接線，人工驗證由使用者接手。造型自然度、逐章操作、音畫感受與實機平台人工試玩不再作接線停止線；既有證據分級保持。AGENTS、58／61及HD主收據hd1_wiring_handoff_20261028為目前入口。

使用者2026-10-27確認四種獨立美術主題：原版／HD／HD2／HD-2D。HD2保留既定斜角站姿與海報設計，HD-2D另做可撤回原型，不改名或合併。操作介面仍獨立原版／HD，目標為八組合。正式遊戲目前仍只有原版／HD，HD2與HD-2D尚未接入；HD-2D人物風格待使用者比較選定，投影、鏡頭與架構仍為DRAFT。規格入口為61「四種美術主題」，既有HD1接線與戰鬥驗收繼續。

音速刃已補受控章前來源的普通鍵盤選人、十字目標、取消／重選、施放、途中F2、自然返回及保存／新程序LOAD。共用owner觀測改讀真實指令ID，#281由提交6ac91c8c修正關閉；正式交易、排程、傷害及存檔格式保持。原始audit、實際HD斬擊與反例均核對，README改用普通遊玩總覽。唯一數量及限制依58／61及HD主收據command30_normal_gui_followup_20261026。

章前來源經正式JOIN及原生升級writer取得技能，含明示強化政策，不代表自然招募、原版動態或完整章節。完整戰鬥HD與集中造型／效能等原驗收仍待；本父項保持OPEN。

戰場資訊窗已補四語條件與固定標籤，沿原來源ID、章號分支、數值與開收流程；正常四語／兩主題開關、F2／F4、返回及保存冷讀通過。像素繁中保留原圖字，其餘語系保留原框，HD沿既有細框與字區。來源／長譯文、缺翻譯拒收、實際PNG及反例均已驗，工單#280由提交7bbce98f完成關閉。唯一數量與限制依58、61及HD主收據system_info_locales_followup_20261026，README新增四語實際遊戲總覽。

本輪沒有新美術包、改正式規則或存檔，也沒有新DOS原版動態對拍。其餘HD1介面、未登錄地形與集中人工／平台仍待；父項保持OPEN，未發布新版。

戰場資訊四面板已接入HD細框、數字、標題與條件文字，沿原生12拍開收及裁切位置，矩形外保留HD地圖。完整Game.Draw／F2、同frame獨立地圖控制組、最終GPU及正常PNG重建均通過；普通鍵盤空地系統環、巢狀資訊、三次開關、F2原任意鍵收合、返回與保存冷讀通過。唯一數量、來源與資源限制依58、61及HD主收據system_info_hd_followup_20261026，README新增實際遊戲總覽。

此項保留原文字，四語勝敗條件及固定標籤另列#280，不冒稱翻譯完成。本輪沒有新增美術包、改遊戲規則或存檔格式，也沒有新的DOS原版動態對拍。其餘HD1操作介面、未登錄地形及集中人工／平台仍待；本項保持OPEN。

回復術13～16已補正常第23章選人、取消與施放，另一次13專驗途中F2。實際HD光環／綠字、逐拍唯一扣MP、正常返回、F5／F2與新程序標題LOAD通過；獨立PNG核對及變造收據反例通過。來源為既有強化槽且全員滿血，限定演出與滿血上限，不新增正回復量、原版動態或完整章節聲明。唯一數量、資源限制與來源依58、61及HD主收據heal_normal_gui_followup_20261026，README新增實際視窗總覽。HD1其餘接線及集中人工／平台仍待；本項保持OPEN。

HD1原生地圖資訊窗的細框、A／D、HP與已登錄地形縮圖已接入，沿既有HD人物、原位置與層序。六種地形修正、血量邊界、完整GPU／F2、事件位移與省略、同來源框外保持、實際圖源及收據反例均已驗證。唯一數量、來源與記憶體限制依58、61及HD主收據map_hud_hd_followup_20261026。共用面板十個分類／裝備／狀態圖示保持。

正常首章標題LOAD、走行／行動環、兩場演出取樣及F9回載、Home狀態／指令頁、F2與保存／新程序LOAD通過。自然返回與戰後保存按獨立收據分列，不從攻擊擷取推定。HD1正式版仍有未登錄地形、其餘操作介面與集中人工／平台驗收待完成；本輪優先HD1，HD2既定方向保留，尚未發布新版。新增工具列控制是否列為本版發行門檻待使用者決定。

六種狀態到期提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容。四語完整Game.Draw、代表階段F2、原生倒數／扣血／死亡順序、一次恢復、損壞來源拒收及保存冷讀回歸通過；獨立核對最終PNG與實際文字。來源及永久重跑為58、61及HD主收據transient_expiry_hd_followup_20261026。

限定CONFORMED-SCOPED／RUNTIME-E1：使用明示seed7、selector2、六counter=1、HP100/100及基礎AP100／DP60／DX20的typed槽；DATO9與位置沿受控fixture，不宣稱正常角色配置或取得狀態。GPU207.025秒、峰值6363865088 bytes，接近6GiB且無OOM，不能推論平台餘裕。README新增四語完整畫面總覽；其他框線、地形／HD2／完整介面／工具列及集中正常／人工／平台仍待。

共用戰鬥面板框線、分隔線與HP／MP條已直接HD繪製，保留原點、凍結數值、當次色盤、層序及捲動。十六來源入口、24來源GPU、八組原生bar邊界、31份Go閘門與十二完整流程通過；24／29／30共223完整畫布獨立合成、累計40面板／色盤組與十五反例通過。規則、保存、清冊及私人素材包未改。

首章既有來源槽普通LOAD、攻擊、自然返回、F2、保存與新程序LOAD通過；兩面板72未遮擋幾何點及19主要PNG，README新增完整實際畫面。GUI295.292秒、峰值4775550976 bytes；Go驗證容器累計峰值達6GiB、無OOM／逾時，不推論平台餘裕。其他介面、HD2、工具列其餘控制／速度／海報與全部HD後集中人工及平台仍待。來源及永久重跑依58、61與HD主收據battle_panel_chrome_followup_20261026。

蓋亞手腕v2已補第23章正常鍵盤操作：選角、進軍八回合、攻擊116隊長、死亡、自然戰後至第24章整備，F2、保存及新程序標題LOAD通過。五張實際PNG涵蓋新版待機／蓄力／出拳，人物與既有隊長守衛共20項反例拒收；舊fixture模式十五幀Game.Draw／F2與逐圖核心回歸也通過。章前強化來源及seed如實登錄，章內無鎖血；不由此宣稱自然難度或原版逐幀一致。GUI約596秒、峰值約5.07 GiB，6 GiB／2 CPU下無OOM／逾時，不能推論平台餘裕。README已更新成現行v2完整普通GUI畫面。

蜜蒂音速刃已補正式學招後的玩家入口、保存游標四格選取、原生／HD動畫與音效49。雙側受控Game.Draw、F2、死亡回復、獨立CPU畫面及新程序存檔冷讀通過；來源為docs/data/ida/fd2_command30_player_acquisition_20261025.json與規格61。限定RUNTIME-E1，完整正常鍵盤、真正戰場返回與人工／平台仍依本工單集中抽驗。

正式啟動入口已改成單列頂端浮出、自動隱藏工具列，主題與語系按鈕沿既有F2／F4閘門；遊戲區與HD最終繪圖不平移。真實滑鼠、四語、說明頁阻擋、完整保存內容及固定列相容回歸已驗，限定CONFORMED-SCOPED／RUNTIME-E1。來源為HD主收據floating_toolbar_followup_20261025與規格61，唯一目前數量依58。

先前人物／效果／可見戰鬥背景、地圖法術與物品、故事演出、滿背包獎勵及死亡同次背景／HUD邊界等切片保持。完整圖源盤點已重跑；資料齊全不推定全部caller或正常玩家完成。歷史fixed工具列仍可明示重跑，不再作正式預設。

仍須完成其餘地形、HD2斜角站姿圖源、完整HUD與操作介面、介面／主題獨立八組合，以及工具列字級、遊戲加速、雙側海報與漸層控制。全部HD接上後集中正常玩家、蓋亞手腕及凱麗右腳人工確認、存讀檔與平台效能。混合header反擊#265正常可達性仍未知，原守衛保持；不以錯誤裝備測具開新RE。完整HD總項維持開啟，沒有新Release、原版對拍或平台完成聲明。

使用者2026-10-25定案：已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍。過期或與指示衝突的停止線直接刪除，不以逐幀一致重開；傷害公式允許後續調整，原版預設值保留。全部HD先接上，再集中人工確認。

怎樣算做完：既有HD頭像／黑體／穩定頁／整備問句／金幣／角色物品轉場及首章角色狀態覆蓋已抽驗。接續其他設施轉場、成功演出、圖示與未列畫面，再完成角色／地形真正高解析素材、戰場交界及跨平台HD效能；完整HD仍未完成。 工具列須分開控制操作介面原版／HD與美術主題原版／HD／HD2／HD-2D，四種主題與兩種介面共八組合互不改寫；介面內人物圖示、頭像與戰鬥動畫跟主題切換，HD介面沿既有原型串接，接線完成後由使用者人工驗證。 新增使用者已選的HD2斜角站姿／HD地形主題，游標下敵人的地圖與HUD人物圖示一致；單列頂端浮出、自動隱藏工具列提供獨立海報控制。第一組左索爾＋悠妮朝右、右空魔神＋四天王；第二組依使用者給定原稿重繪並保留來源。 海報內緣漸層及淡入可由單列工具列調整，切海報與漸層不得影響戰場／HUD；保存已選概念至GitHub作HD2設計基準。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### P1 大型戰鬥動畫HD：人物、效果與正常玩家呈現

`modern-battle-animation-hd` · 工作 · [#263](https://github.com/wicanr2/fd2_re/issues/263) · 仍未完成 · 要人判

使用者2026-10-28定案：先完成HD接線，人工驗證由使用者接手。造型自然度、逐章操作、音畫感受與實機平台人工試玩不再作接線停止線；既有證據分級保持。AGENTS、58／61及HD主收據hd1_wiring_handoff_20261028為目前入口。

狀態致死已補明示首章低HP／中毒來源的正常操作：Z選角、正式可達格退避／待機、空地END／YES，selector2扣血後由status死亡owner返回。完整HD與途中F2分兩次；兩張A／B來源核心、26項收據／來源／歷史見證反例、章界保存及新程序標題LOAD通過。唯一入口為58／61與HD主收據status_death_normal_gui_followup_20261027。

來源只在啟動前改非隊長身分4的HP與原生暫態六byte，逐欄揭露；章內無寫入或鎖血，不證明正常取得中毒、章內存檔、自然難度、整章E2或新DOS對拍。X11落後Draw的取樣僅加同owner／原點／viewport且audit實際已呈現的前一畫格見證，像素容差與100點閘門保持。正常GUI231.4秒、峰值5474689024 bytes，memory.events全零。正式規則／Go程式／素材／清冊／私人庫未變，其他可達指令／召喚與集中人工／平台仍待，本項維持OPEN。

已補HD解碼圖片唯讀共享：天空之鑰單庫冷載入、戰鬥單次預備中，完全相同且當次檔案SHA已核的圖片共享儲存。每路徑讀檔、每畫格尺寸／黑幕／透明度、原子發布及未請求圖庫釋放保持。代表圖源223份配置降為158份，少約144MiB RGBA等價容量，回收後Go heap亦減約144MiB。11個共享／拒收／交易控制及12個既有天空之鑰CPU控制通過；完整202拍GPU、12次F2、一次返回與蓋亞攻防回歸通過。唯一目前入口為58／61及HD主收據battle_decoded_storage_followup_20261027。

同來源seed1／2CPU／6GiB普通攻防、F2、返回、章界保存與新程序LOAD通過，252.514秒、峰值約5.82GiB，memory.events全零。沒有新增GC限制、降低圖質或改規則／音效／保存。正常物理窗203次合成／178次重用，Draw25.96Hz／更新53.60Hz為當批軟體GPU觀測，不宣稱固定加速、最低需求或平台餘裕。效能模式明示未重驗走行PNG。1173份Go來源重生21案例與前批相同、19反例拒收，16快取owner／17建構保持。集中人工造型及平台驗收仍待，本項保持OPEN。

召喚32～35地圖尾段已補來源清冊：LMI1與動畫分開命名空間，從固定raw獨立重解，核實際HD光效／數字及同selector的人物遮罩。四個完整主題預備均無所列LMI原生回退，原生重建、狀態／RNG保持及缺件拒收通過；另補32完整Game.Draw／F2／地圖返回與GPU取樣。唯一數量及限制依58、61、docs/data/fd2-battle-hd-consumers.json與HD主收據battle_consumer_map_inventory_followup_20261027。

來源匯出35沿seed1，既有預備helper沿seed7，兩組實際數字來源分列，不稱同狀態數值對拍。GPU32為修改配置的既有受控測具，未新增正常玩家或原版動態證據。沒有改正式交易、時序、素材或存檔。來源清冊及工具已由1467242f併入main，未發布新Release；原驗收保持，本項仍OPEN，正常反擊已由新批次補驗，集中造型及效能保持原範圍。

本批新增受控正式消費端清冊：普通指令、分段絕招、召喚及共／分背景雙側物理攻防，已核對實際archive圖源、原生描述子／像素／遮罩與HD成品，固定輸入兩次重播逐位元組一致。來源與唯一數量依58、61、docs/data/fd2-battle-hd-consumers.json及HD主收據battle_consumer_inventory_followup_20261027。工具與文件已由1467242f併入main，來源與驗收可由該提交回查。

本輪沒有改正式規則、素材或存檔。其他地圖owner、非archive文字／Base像素、全部角色／分支、正常玩家、其他GPU與集中人工／平台仍依各自證據；沒有由來源清冊提升完成等級，本項保持OPEN。

音速刃已補受控章前來源的普通鍵盤選人、十字目標、取消／重選、施放、途中F2、自然返回及保存／新程序LOAD。共用owner觀測改讀真實指令ID，#281由提交6ac91c8c修正關閉；正式交易、排程、傷害及存檔格式保持。原始audit、實際HD斬擊與反例均核對，README改用普通遊玩總覽。唯一數量及限制依58／61及HD主收據command30_normal_gui_followup_20261026。

章前來源經正式JOIN及原生升級writer取得技能，含明示強化政策，不代表自然招募、原版動態或完整章節。完整戰鬥HD與集中造型／效能等原驗收仍待；本父項保持OPEN。

戰場資訊窗已補四語條件與固定標籤，沿原來源ID、章號分支、數值與開收流程；正常四語／兩主題開關、F2／F4、返回及保存冷讀通過。像素繁中保留原圖字，其餘語系保留原框，HD沿既有細框與字區。來源／長譯文、缺翻譯拒收、實際PNG及反例均已驗，工單#280由提交7bbce98f完成關閉。唯一數量與限制依58、61及HD主收據system_info_locales_followup_20261026，README新增四語實際遊戲總覽。

本輪沒有新美術包、改正式規則或存檔，也沒有新DOS原版動態對拍。其餘HD1介面、未登錄地形與集中人工／平台仍待；父項保持OPEN，未發布新版。

戰場資訊四面板已接入HD細框、數字、標題與條件文字，沿原生12拍開收及裁切位置，矩形外保留HD地圖。完整Game.Draw／F2、同frame獨立地圖控制組、最終GPU及正常PNG重建均通過；普通鍵盤空地系統環、巢狀資訊、三次開關、F2原任意鍵收合、返回與保存冷讀通過。唯一數量、來源與資源限制依58、61及HD主收據system_info_hd_followup_20261026，README新增實際遊戲總覽。

此項保留原文字，四語勝敗條件及固定標籤另列#280，不冒稱翻譯完成。本輪沒有新增美術包、改遊戲規則或存檔格式，也沒有新的DOS原版動態對拍。其餘HD1操作介面、未登錄地形及集中人工／平台仍待；本項保持OPEN。

回復術13～16已補正常第23章選人、取消與施放，另一次13專驗途中F2。實際HD光環／綠字、逐拍唯一扣MP、正常返回、F5／F2與新程序標題LOAD通過；獨立PNG核對及變造收據反例通過。來源為既有強化槽且全員滿血，限定演出與滿血上限，不新增正回復量、原版動態或完整章節聲明。唯一數量、資源限制與來源依58、61及HD主收據heal_normal_gui_followup_20261026，README新增實際視窗總覽。HD1其餘接線及集中人工／平台仍待；本項保持OPEN。

HD1原生地圖資訊窗的細框、A／D、HP與已登錄地形縮圖已接入，沿既有HD人物、原位置與層序。六種地形修正、血量邊界、完整GPU／F2、事件位移與省略、同來源框外保持、實際圖源及收據反例均已驗證。唯一數量、來源與記憶體限制依58、61及HD主收據map_hud_hd_followup_20261026。共用面板十個分類／裝備／狀態圖示保持。

正常首章標題LOAD、走行／行動環、兩場演出取樣及F9回載、Home狀態／指令頁、F2與保存／新程序LOAD通過。自然返回與戰後保存按獨立收據分列，不從攻擊擷取推定。HD1正式版仍有未登錄地形、其餘操作介面與集中人工／平台驗收待完成；本輪優先HD1，HD2既定方向保留，尚未發布新版。新增工具列控制是否列為本版發行門檻待使用者決定。

六種狀態到期提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容。四語完整Game.Draw、代表階段F2、原生倒數／扣血／死亡順序、一次恢復、損壞來源拒收及保存冷讀回歸通過；獨立核對最終PNG與實際文字。來源及永久重跑為58、61及HD主收據transient_expiry_hd_followup_20261026。

限定CONFORMED-SCOPED／RUNTIME-E1：使用明示seed7、selector2、六counter=1、HP100/100及基礎AP100／DP60／DX20的typed槽；DATO9與位置沿受控fixture，不宣稱正常角色配置或取得狀態。GPU207.025秒、峰值6363865088 bytes，接近6GiB且無OOM，不能推論平台餘裕。README新增四語完整畫面總覽；其他框線、地形／HD2／完整介面／工具列及集中正常／人工／平台仍待。

共用戰鬥面板框線、分隔線與HP／MP條已直接HD繪製，保留原點、凍結數值、當次色盤、層序及捲動。十六來源入口、24來源GPU、八組原生bar邊界、31份Go閘門與十二完整流程通過；24／29／30共223完整畫布獨立合成、累計40面板／色盤組與十五反例通過。規則、保存、清冊及私人素材包未改。

首章既有來源槽普通LOAD、攻擊、自然返回、F2、保存與新程序LOAD通過；兩面板72未遮擋幾何點及19主要PNG，README新增完整實際畫面。GUI295.292秒、峰值4775550976 bytes；Go驗證容器累計峰值達6GiB、無OOM／逾時，不推論平台餘裕。其他介面、HD2、工具列其餘控制／速度／海報與全部HD後集中人工及平台仍待。來源及永久重跑依58、61與HD主收據battle_panel_chrome_followup_20261026。

蓋亞手腕v2已補第23章正常鍵盤操作：選角、進軍八回合、攻擊116隊長、死亡、自然戰後至第24章整備，F2、保存及新程序標題LOAD通過。五張實際PNG涵蓋新版待機／蓄力／出拳，人物與既有隊長守衛共20項反例拒收；舊fixture模式十五幀Game.Draw／F2與逐圖核心回歸也通過。章前強化來源及seed如實登錄，章內無鎖血；不由此宣稱自然難度或原版逐幀一致。GUI約596秒、峰值約5.07 GiB，6 GiB／2 CPU下無OOM／逾時，不能推論平台餘裕。README已更新成現行v2完整普通GUI畫面。

蜜蒂音速刃已補正式學招後的玩家入口、保存游標四格選取、原生／HD動畫與音效49。雙側受控Game.Draw、F2、死亡回復、獨立CPU畫面及新程序存檔冷讀通過；來源為docs/data/ida/fd2_command30_player_acquisition_20261025.json與規格61。限定RUNTIME-E1，完整正常鍵盤、真正戰場返回與人工／平台仍依本工單集中抽驗。

正式啟動入口已改成單列頂端浮出、自動隱藏工具列，主題與語系按鈕沿既有F2／F4閘門；遊戲區與HD最終繪圖不平移。真實滑鼠、四語、說明頁阻擋、完整保存內容及固定列相容回歸已驗，限定CONFORMED-SCOPED／RUNTIME-E1。來源為HD主收據floating_toolbar_followup_20261025與規格61，唯一目前數量依58。

先前人物／效果／可見戰鬥背景、地圖法術與物品、故事演出、滿背包獎勵及死亡同次背景／HUD邊界等切片保持。完整圖源盤點已重跑；資料齊全不推定全部caller或正常玩家完成。歷史fixed工具列仍可明示重跑，不再作正式預設。

仍須完成其餘地形、HD2斜角站姿圖源、完整HUD與操作介面、介面／主題獨立八組合，以及工具列字級、遊戲加速、雙側海報與漸層控制。全部HD接上後集中正常玩家、蓋亞手腕及凱麗右腳人工確認、存讀檔與平台效能。混合header反擊#265正常可達性仍未知，原守衛保持；不以錯誤裝備測具開新RE。完整HD總項維持開啟，沒有新Release、原版對拍或平台完成聲明。

使用者2026-10-25定案：已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍。過期或與指示衝突的停止線直接刪除，不以逐幀一致重開；傷害公式允許後續調整，原版預設值保留。全部HD先接上，再集中人工確認。

怎樣算做完：建立由正式consumer到FIGANI人物及共同效果的可重跑覆蓋清冊；完成可達戰鬥動畫HD素材、原始位置／層序／節拍／命中與音效標記的正式呈現，缺件明示；完成必要載入、缺件原子性、F2與保存相容性檢查，既有充分收據沿用；已登錄素材同步私人庫，保留原版像素模式。造型、逐場操作與平台人工驗證由使用者接手，不阻擋接線完成；資料測試不提升為原版parity或PLAYER-E2，未接功能與未製作素材仍須分列。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### P2 傷害公式可調整：保留原版預設並支援後續自訂

`damage-formula-editability` · 工作 · [#278](https://github.com/wicanr2/fd2_re/issues/278) · 仍未完成 · 要人判

使用者2026-10-25要求傷害公式之後允許調整。先完成現行HD串接，此項記錄後續擴充，不是新增HD停止線。

物理、法術及絕招計算須可按正式規格調整；忠實模式保留已還原的原版預設。先盤點正式規則及玩家consumer，再定義設定、相容性與驗收。資料格式、調整介面與存檔方式尚未選定，不先行改平衡。規格入口為61「傷害公式可調整」。

怎樣算做完：完成規則與consumer盤點並取得READY規格；可編輯設定進入正式玩家路徑，原版預設通過既有規則及保存回歸；自訂設定可追溯使用值，於相同狀態與固定亂數條件下可重播，並完成相關UI／保存及抽樣驗證。

證據：`docs/knowledge-base/61-modern-theme-runtime-spec.md`

### Rust改寫R5：Bevy外殼與原版美術

`rust-r5-bevy-original` · 工作 · [#311](https://github.com/wicanr2/fd2_re/issues/311) · 仍未完成 · 要人判

`fd2-app`：原版像素繪圖、對話框、選單、音訊、輸入。原版模式以整數倍放大、最近鄰取樣。

依[119 改寫目標](https://github.com/wicanr2/fd2_re/blob/main/docs/goal/119-goal-rust-bevy-rewrite-20261113.md)。Go版`remake/`凍結於v.1.1.11並完整保留作對照規格，Rust程式在`remake-rs/`。每個移植單位都要過三層：Go測試逐條移植、凍結Go版黃金差分、原版oracle；前兩層只證明兩版一致。

怎樣算做完：開場與第一章畫面和Go版同狀態截圖逐像素一致；輸入與音訊在Docker下有可重跑收據。

### Rust改寫R6：HD1主題、工具列與設定

`rust-r6-hd1-toolbar` · 工作 · [#312](https://github.com/wicanr2/fd2_re/issues/312) · 仍未完成 · 要人判

HD主題、F2／F11切換、畫質與速度設定、浮出工具列，沿用私人HD清冊。

依[119 改寫目標](https://github.com/wicanr2/fd2_re/blob/main/docs/goal/119-goal-rust-bevy-rewrite-20261113.md)。Go版`remake/`凍結於v.1.1.11並完整保留作對照規格，Rust程式在`remake-rs/`。每個移植單位都要過三層：Go測試逐條移植、凍結Go版黃金差分、原版oracle；前兩層只證明兩版一致。

怎樣算做完：HD1清冊全部素材可載入；美術／介面切換與設定保存和Go版相容。

### P2 敵方施法與物品使用路徑的經驗發放

`ai-item-command-exp-award` · 缺陷 · [#315](https://github.com/wicanr2/fd2_re/issues/315) · 仍未完成 · 還沒出現

玩家指令的經驗發放已於1892614b補上（凍結例外）。敵方行動路徑0x1546A清零、0x1566A發給[0x53C4B]，AI施法累加的[0x53EC8]在重製端沒有發放；物品使用（0x20C6F呼叫的寫入端）也沒有接發放。證據與寫入端清單見docs/data/ida/fd2_command_experience_writers_20261114.json。Go版已凍結，於Rust版（fd2-rules／fd2-game）實作並驗收。

怎樣算做完：AI施法與物品使用依原版寫入端累加並由正確單位收下經驗；單元測試涵蓋兩條路徑，並以原版oracle抽驗至少一次AI施法與一次物品使用的經驗變化。

### Rust R6：設施與整備 HD（含介面開關與 HD 文字層）

`rust-r6-hd-facility` · 工作 · [#330](https://github.com/wicanr2/fd2_re/issues/330) · 仍未完成 · 自承還在 remake-rs/crates/fd2-game/src/game/modern_hd_facility_list_transition.rs

Rust 改寫 R6 缺口（119「R6 HD 真缺口盤點」）。Go 對照：`remake/cmd/fd2/`。每個函式照 R8 的做法移植 Go 測試，30 章原版模式重播不得改變。

先接上 `interface_mode`（Go `main.go:11706` 依設定與主題決定，Rust 建構時固定原版）與 HD 文字層（`modern_hd_text.go`），再補城鎮、旅館、教會、商店的 HD 場景、頭像、成功演出、服務圖示、金幣滾動、比較框、離城轉場，以及整備名冊、游標、人數、狀態、背景、對白與轉場；主題載入器補設施場景、成功演出與介面圖示。

開 HD 美術後的中止點：城鎮 `native_town_ui.rs:241`、設施畫面 `modern_hd_facility_text.rs:64`。

同組另查：商店工作在 Rust 用 `job.frame` 逐段推進（`native_shop_ui.rs:474`），Go 用經過時間取位置。

怎樣算做完：Go `modern_hd_facility_*`、`modern_hd_church_*`、`modern_hd_preparation_*`、`modern_hd_service_*`、`modern_hd_shop_comparison`、`modern_hd_gold_roll`、`modern_hd_town_transition`、`modern_hd_ui_embedded_icon`、`modern_hd_confirmation`、`modern_hd_text` 的正式函式移植；HD 美術與 HD 介面下進出城鎮、旅館、教會、商店與整備不中止，素材缺時照 Go 退回原版。

### Rust R6：遊戲內 HD 介面（確認框、資訊、獎勵與面板）

`rust-r6-hd-interface` · 工作 · [#331](https://github.com/wicanr2/fd2_re/issues/331) · 仍未完成 · 自承還在 remake-rs/crates/fd2-game/src/game/action_overlay_runtime.rs

Rust 改寫 R6 缺口（119「R6 HD 真缺口盤點」）。Go 對照：`remake/cmd/fd2/`。每個函式照 R8 的做法移植 Go 測試，30 章原版模式重播不得改變。

系統確認框、戰場資訊、到期框、獎勵訊息、完整獎勵、單位狀態與道具面板、移動面板、對白外框、區域字型。依賴「設施與整備」組先接上的介面開關與文字層。

開 HD 美術後的中止點：檢視己方單位 `native_player_input.rs:266`、教會與整備的到期框 `native_class_ui_lifecycle.rs:186`、敵人死亡掉落 `native_death_reward_message.rs:147`、`native_death_reward_ui.rs:133`。

怎樣算做完：Go `modern_hd_system_*`、`modern_hd_transient_expiry`、`modern_hd_reward_message`、`modern_hd_full_reward`、`modern_hd_item_*`、`modern_hd_panel_*`、`modern_hd_status_text`、`modern_hd_movement_panel`、`modern_hd_dialogue_chrome`、`font.go` HD 字型的正式函式移植；HD 美術與介面下上述畫面不中止。

### Rust R6：HD 戰場地圖其餘層

`rust-r6-hd-map-layers` · 工作 · [#332](https://github.com/wicanr2/fd2_re/issues/332) · 仍未完成 · 自承還在 remake-rs/crates/fd2-game/src/game/main.rs

Rust 改寫 R6 缺口（119「R6 HD 真缺口盤點」）。Go 對照：`remake/cmd/fd2/`。每個函式照 R8 的做法移植 Go 測試，30 章原版模式重播不得改變。

索引轉場、地圖事件 61、治療、道具、修飾的地圖演出、左下 HUD、第 23 章舞台、地圖覆蓋、列震動、指令環金框圖示、材質品質（Go 預設 balanced 以 4/6 密度繪製，Rust `quality` 欄位沒有讀取端）。

開 HD 美術後的中止點：索引轉場 `main.rs:8897`、`present.rs:182`；地圖事件 61 `native_field_event61.rs:125`、`:267`。

怎樣算做完：Go `modern_hd_indexed_transition`、`modern_hd_field_event61`、`modern_hd_heal_*`、`modern_hd_item_map`、`modern_hd_modifier_map`、`modern_hd_map_*`、`modern_hd_row_shake`、`modern_hd_action_icon`、`modern_gold_action` 的正式函式移植；HD 美術下上述演出不中止。

### Rust R6：HD 戰鬥演出與鏡頭

`rust-r6-hd-battle` · 工作 · [#333](https://github.com/wicanr2/fd2_re/issues/333) · 仍未完成 · 自承還在 remake-rs/crates/fd2-game/src/game/main.rs

Rust 改寫 R6 缺口（119「R6 HD 真缺口盤點」）。Go 對照：`remake/cmd/fd2/`。每個函式照 R8 的做法移植 Go 測試，30 章原版模式重播不得改變。

戰鬥動畫、場景與 LUT、台座、打擊停格與 1.07 倍推近、戰鬥 HUD 框、火星、物理衝擊音效；主題載入器補戰鬥動畫、場景、呈現設定、物理音效與戰鬥 HUD。

開 HD 美術後的中止點：戰鬥狀態欄 `main.rs:9896`。

同組另查：Go 在原版模式也呼叫 `modernHDBattleScrollScenerySources`（`native_physical_scene.go:356`、`native_physical_body.go:252`），背景幾何或捲動資料不符就讓演出失敗，Rust 沒有這道檢查。

怎樣算做完：Go `modern_hd_battle_*`、`modern_hd_ordinary*`、`modern_hd_flame_embers`、`modern_hd_physical_sfx` 的正式函式移植；HD 美術下物理攻擊走 HD 動畫與場景。

## player — 缺未修改一般玩家路徑的驗收（PLAYER-E2）

### 戰鬥交易缺代表性玩家路徑驗收

`battle-transaction-e2` · 工作 · [#12](https://github.com/wicanr2/fd2_re/issues/12) · 仍未完成 · 要人判

排程：P1，併入全部HD串接後的代表性玩家路徑與素材驗收；不以綠色單元測試代替人工聽辨或正常路徑。

正常 producer 的物品、command 與敵方 AI 都已達 `RUNTIME-E1`。仍須抽驗代表性玩家與敵方回合的流程、演出、結算、音訊與未修改一般玩家路徑的 `PLAYER-E2`。依使用者定案，已接HD且有目前原版證據支持流程一致的絕招沿用已驗範圍，逐幀或逐音訊一致不作完成門檻。

怎樣算做完：挑代表性的玩家與敵方回合，以未修改路徑核對同狀態流程、演出順序、結算、返回與音訊抽樣；不要求每個影格或波形一致。

### 曲號與音效還需要人耳確認

`bgm-sfx-listening` · 工作 · [#15](https://github.com/wicanr2/fd2_re/issues/15) · 仍未完成 · 要人判

排程：P1，併入代表性玩家路徑與素材驗收；保持原驗收條件，不以綠色單元測試代替人工聽辨或正常路徑。

開場配樂曲號、戰鬥曲與勝利曲的對應、以及 UI 音效 index 2..0xb 的語意畫面，都要實際聽辨才能定案。容器內無音訊裝置，驗不了。

怎樣算做完：逐項聽辨後修正曲號對映與音效語意記錄。

### P3 第12章單像素差異：保留證據，非章驗收阻擋

`ch12-hud-terrain-single-pixel` · 缺陷 · [#52](https://github.com/wicanr2/fd2_re/issues/52) · 仍未完成 · 要人判

排程：P3，保留精確視覺差異；原先第12章目標追蹤仍暫停。不影響已通過章台帳，也不作其他章、HD或發行預覽的前置條件。

正式native六回合seq3146的(11,85)原版118、Game116仍是已證實差異，writer未知。不改像素、不遮罩、不調門檻，也不稱為逐像素完成。重啟需使用者明確指定此診斷，或出現新的玩家可見缺陷證據。

2026-10-01 定位勘誤：目前正式 treasure-original-r2／treasure-formal-r2 收據的17個差異點，均位於地圖 tile27 的局部像素(7,9)，不是HUD地形縮圖。13張完整畫面只差1px，另4張與指令環差異共存；完整四gate仍通過，本項維持可選像素修飾、不阻塞111。

原版IDA 9.4既有解碼契約核對：0x11EEE的0x1220C／0x12220分別呼叫raw 0x4DEDA及LUT 0x4DCC6。mode3在raw路徑保留目的底色，在LUT路徑讀目的像素並映射。每張殘差的實際分支及底色寫入來源尚未知，不能用archive byte+3推論runtime分支，也不能改成固定色。

主證據：docs/data/ida/fd2_terrain_mode3_review_20261001.json（輸入雜湊、工具／位址空間、原始bytes、分級與17點影像雜湊）。舊HUD解釋保留於Issue歷史與專案交接，新增證據以未遮罩座標及camera→world tile對照否定該定位；不宣稱根因已閉合。

2026-10-06 原生來源勘誤：使用正式native近堆模式、同固定槽及受版控六回合前綴，原版seq3146 attack_result在(11,85)為索引118，正式Game為116，完整差異仍1px。舊adapter索引0只解釋舊收據，不能宣稱目前差異僅由工具清零造成。253畫面點中246點完整0px，整體行為／節點／畫面比較仍未通過，跨同步HP與unknown UI限制保留。下一步只追必要copy plane／map work的writer，不填固定色或改容差。來源、命令及限制：主契約native_profile_recheck。

怎樣算做完：定位單像素來源的原生writer／繪圖契約，依READY規格修正並以相同狀態點驗證，不遮蔽或調預算。

### P1 HD正常路徑：早中晚期操作、戰場返回與存讀檔

`modern-theme-normal-player-validation` · 工作 · [#202](https://github.com/wicanr2/fd2_re/issues/202) · 仍未完成 · 要人判

音速刃已補受控章前來源的普通鍵盤選人、十字目標、取消／重選、施放、途中F2、自然返回及保存／新程序LOAD。共用owner觀測改讀真實指令ID，#281由提交6ac91c8c修正關閉；正式交易、排程、傷害及存檔格式保持。原始audit、實際HD斬擊與反例均核對，README改用普通遊玩總覽。唯一數量及限制依58／61及HD主收據command30_normal_gui_followup_20261026。

章前來源經正式JOIN及原生升級writer取得技能，含明示強化政策，不代表自然招募、原版動態或完整章節。完整戰鬥HD與集中造型／效能等原驗收仍待；本父項保持OPEN。

戰場資訊窗已補四語條件與固定標籤，沿原來源ID、章號分支、數值與開收流程；正常四語／兩主題開關、F2／F4、返回及保存冷讀通過。像素繁中保留原圖字，其餘語系保留原框，HD沿既有細框與字區。來源／長譯文、缺翻譯拒收、實際PNG及反例均已驗，工單#280由提交7bbce98f完成關閉。唯一數量與限制依58、61及HD主收據system_info_locales_followup_20261026，README新增四語實際遊戲總覽。

本輪沒有新美術包、改正式規則或存檔，也沒有新DOS原版動態對拍。其餘HD1介面、未登錄地形與集中人工／平台仍待；父項保持OPEN，未發布新版。

戰場資訊四面板已接入HD細框、數字、標題與條件文字，沿原生12拍開收及裁切位置，矩形外保留HD地圖。完整Game.Draw／F2、同frame獨立地圖控制組、最終GPU及正常PNG重建均通過；普通鍵盤空地系統環、巢狀資訊、三次開關、F2原任意鍵收合、返回與保存冷讀通過。唯一數量、來源與資源限制依58、61及HD主收據system_info_hd_followup_20261026，README新增實際遊戲總覽。

此項保留原文字，四語勝敗條件及固定標籤另列#280，不冒稱翻譯完成。本輪沒有新增美術包、改遊戲規則或存檔格式，也沒有新的DOS原版動態對拍。其餘HD1操作介面、未登錄地形及集中人工／平台仍待；本項保持OPEN。

回復術13～16已補正常第23章選人、取消與施放，另一次13專驗途中F2。實際HD光環／綠字、逐拍唯一扣MP、正常返回、F5／F2與新程序標題LOAD通過；獨立PNG核對及變造收據反例通過。來源為既有強化槽且全員滿血，限定演出與滿血上限，不新增正回復量、原版動態或完整章節聲明。唯一數量、資源限制與來源依58、61及HD主收據heal_normal_gui_followup_20261026，README新增實際視窗總覽。HD1其餘接線及集中人工／平台仍待；本項保持OPEN。

HD1原生地圖資訊窗的細框、A／D、HP與已登錄地形縮圖已接入，沿既有HD人物、原位置與層序。六種地形修正、血量邊界、完整GPU／F2、事件位移與省略、同來源框外保持、實際圖源及收據反例均已驗證。唯一數量、來源與記憶體限制依58、61及HD主收據map_hud_hd_followup_20261026。共用面板十個分類／裝備／狀態圖示保持。

正常首章標題LOAD、走行／行動環、兩場演出取樣及F9回載、Home狀態／指令頁、F2與保存／新程序LOAD通過。自然返回與戰後保存按獨立收據分列，不從攻擊擷取推定。HD1正式版仍有未登錄地形、其餘操作介面與集中人工／平台驗收待完成；本輪優先HD1，HD2既定方向保留，尚未發布新版。新增工具列控制是否列為本版發行門檻待使用者決定。

六種狀態到期提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容。四語完整Game.Draw、代表階段F2、原生倒數／扣血／死亡順序、一次恢復、損壞來源拒收及保存冷讀回歸通過；獨立核對最終PNG與實際文字。來源及永久重跑為58、61及HD主收據transient_expiry_hd_followup_20261026。

限定CONFORMED-SCOPED／RUNTIME-E1：使用明示seed7、selector2、六counter=1、HP100/100及基礎AP100／DP60／DX20的typed槽；DATO9與位置沿受控fixture，不宣稱正常角色配置或取得狀態。GPU207.025秒、峰值6363865088 bytes，接近6GiB且無OOM，不能推論平台餘裕。README新增四語完整畫面總覽；其他框線、地形／HD2／完整介面／工具列及集中正常／人工／平台仍待。

共用戰鬥面板框線、分隔線與HP／MP條已直接HD繪製，保留原點、凍結數值、當次色盤、層序及捲動。十六來源入口、24來源GPU、八組原生bar邊界、31份Go閘門與十二完整流程通過；24／29／30共223完整畫布獨立合成、累計40面板／色盤組與十五反例通過。規則、保存、清冊及私人素材包未改。

首章既有來源槽普通LOAD、攻擊、自然返回、F2、保存與新程序LOAD通過；兩面板72未遮擋幾何點及19主要PNG，README新增完整實際畫面。GUI295.292秒、峰值4775550976 bytes；Go驗證容器累計峰值達6GiB、無OOM／逾時，不推論平台餘裕。其他介面、HD2、工具列其餘控制／速度／海報與全部HD後集中人工及平台仍待。來源及永久重跑依58、61與HD主收據battle_panel_chrome_followup_20261026。

HD正常玩家驗證按早／中／晚期及正式消費端分別記錄。目前狀態依[58](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/58-fd2-exe-re-coverage.md)，契約及重跑入口依[61](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/61-modern-theme-runtime-spec.md)，主收據為docs/data/fd2-modern-hd-battlefield-20261019.json。

蓋亞手腕v2已補第23章正常鍵盤操作：選角、進軍八回合、攻擊116隊長、死亡、自然戰後至第24章整備，F2、保存及新程序標題LOAD通過。五張實際PNG涵蓋新版待機／蓄力／出拳，人物與既有隊長守衛共20項反例拒收；舊fixture模式十五幀Game.Draw／F2與逐圖核心回歸也通過。章前強化來源及seed如實登錄，章內無鎖血；不由此宣稱自然難度或原版逐幀一致。GUI約596秒、峰值約5.07 GiB，6 GiB／2 CPU下無OOM／逾時，不能推論平台餘裕。README已更新成現行v2完整普通GUI畫面。

既有首章頭像／對話、普通施術、城鎮／商店、戰場返回及保存冷讀各自沿目前收據，不把獨立抽樣合併成未跑過的完整章節。刪除蓋亞大型FIGANI仍為原版的過期敘述，現行人物與圖源依清冊。

其他未驗正常玩家分支、END參戰、故事／效果交界及平台仍待；全部HD接上後集中人工確認蓋亞手腕及凱麗右腳。本項保持開啟。

使用者2026-10-25定案：已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍。過期或與指示衝突的停止線直接刪除，不以逐幀一致重開；傷害公式允許後續調整，原版預設值保留。全部HD先接上，再集中人工確認。

怎樣算做完：受版控計畫及目前正式runtime的正常鍵盤／GPU收據涵蓋早中晚期與上述主要交界；存檔可冷讀回，忠實主題抽樣回歸通過；已登錄素材顯示與catalog一致，未驗範圍明示。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### P1 第27章增援後游標與鏡頭回交邊界待核對

`ch27-reinforcement-view-handoff` · RE待解 · [#224](https://github.com/wicanr2/fd2_re/issues/224) · 仍未完成 · 要人判

第27章修改路徑補抽已驗原版與重製都實際追加三路21筆，270筆AI零順序分歧，新增單位位置／HP逐筆相同。既有正式章收據與24／30台帳維持。來源為 docs/data/ui-traces/ch27-captain-reinforcement-resample.json，READY與限定CONFORMED契約在 docs/data/ida/fd2_ch27_flow_20261016.json#resample_hp_lock_policy。

增援完成的游標／鏡頭交回點仍不同：重製回死亡隊長附近，原版停於最後援軍附近。完整兩側view保存在收據advisory_view。不宣稱這是單一frame相位差，也不先斷言正式Game缺陷；先分清35822／35992演出返回邊界與重播器後續焦點移動。

排程P1可選呈現，非增援或章流程阻擋。使用者只要求流程一致、畫面參考，這項不重開已通過章，也不啟動全面matching或硬體時序研究。

怎樣算做完：由既有IDA與目前同源執行收據定位原版回交邊界，辨明正式Game或測試重播差異；READY契約後修正對應consumer，以同源局部重播核對終點並保留舊差異歷史。

### P1 蓋亞HD待機與蓄力手腕反折及修正版確認

`gaia-hd-guard-wrist-review` · 缺陷 · [#268](https://github.com/wicanr2/fd2_re/issues/268) · 仍未完成 · 要人判

使用者2026-10-28定案：先完成HD接線，人工驗證由使用者接手。造型自然度、逐章操作、音畫感受與實機平台人工試玩不再作接線停止線；既有證據分級保持。AGENTS、58／61及HD主收據hd1_wiring_handoff_20261028為目前入口。

蓋亞v2保留原版厚甲造型，已修正待機與蓄力的前臂／手腕朝向，十幀更新，出拳後五幀保持。

蓋亞手腕v2已補第23章正常鍵盤操作：選角、進軍八回合、攻擊116隊長、死亡、自然戰後至第24章整備，F2、保存及新程序標題LOAD通過。五張實際PNG涵蓋新版待機／蓄力／出拳，人物與既有隊長守衛共20項反例拒收；舊fixture模式十五幀Game.Draw／F2與逐圖核心回歸也通過。章前強化來源及seed如實登錄，章內無鎖血；不由此宣稱自然難度或原版逐幀一致。GUI約596秒、峰值約5.07 GiB，6 GiB／2 CPU下無OOM／逾時，不能推論平台餘裕。README已更新成現行v2完整普通GUI畫面。

目前狀態依[58](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/58-fd2-exe-re-coverage.md)，契約及重跑入口依[61](https://github.com/wicanr2/fd2_re/blob/main/docs/knowledge-base/61-modern-theme-runtime-spec.md)，主收據為docs/data/fd2-modern-hd-battlefield-20261019.json。

新造型人工確認仍按使用者決定，留待全部HD串接後集中處理，不另設逐角色批准流程。本議題只剩集中造型確認，保持開啟。

怎樣算做完：修正待機與蓄力母稿的連續肩肘、前臂、手腕與拳頭結構，接入全部受影響影格，完整Game.Draw、F2及缺件原子性通過；集中人工確認時檢查站姿自然度，確認後才關閉。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### 凱麗HD戰鬥右腳落點與README動畫修正

`kylie-hd-right-foot-review` · 缺陷 · [#269](https://github.com/wicanr2/fd2_re/issues/269) · 仍未完成 · 要人判

使用者2026-10-28定案：先完成HD接線，人工驗證由使用者接手。造型自然度、逐章操作、音畫感受與實機平台人工試玩不再作接線停止線；既有證據分級保持。AGENTS、58／61及HD主收據hd1_wiring_handoff_20261028為目前入口。

凱麗舊HD母稿的可見右靴誤畫為懸空並露鞋底，與固定FIGANI36／37的踩地承重姿勢不同。六母稿及完整20幀已修為v2，原框、節拍、標記、規則與保存保持。20幀來源及Game.Draw核心、五組Go、21項來源拒收、兩包載入／缺件原子性均通過，無SKIP或OOM。第九章同槽seed1普通攻擊、自然返回、F2、保存與新程序冷讀通過；25張普通PNG實際圖源核心通過。README GIF與靜態圖改用新普通v2，完整工具列原PNG及精確遊戲區裁切逐筆保留。剪輯配對依實際PNG核心相容集合，audit先行及多候選歧義明示；相近戰況不宣稱逐幀一致。新造型仍依全部HD後集中人工確認，保持OPEN。

主收據kylie_right_foot_followup_20261022及kylie_readme_animation_20261022；規格61「凱麗右腳與README動畫修正」。

怎樣算做完：修正髖／膝／踝與腳底的連續結構及原版右腳承重落點，六母稿與20影格接入；完整來源GPU、Game.Draw／F2／返回及兩包載入／缺件原子性通過，以新普通GUI擷取更新README GIF；集中人工確認自然度後才關閉。

證據：`docs/data/fd2-modern-hd-battlefield-20261019.json`

### P1 HD1 Windows切換掉速：貼圖品質、GPU後端與60fps驗證

`hd1-windows-performance-60fps` · 缺陷 · [#298](https://github.com/wicanr2/fd2_re/issues/298) · 仍未完成 · 要人判

使用者回報Windows／i7-9700K切至HD1後變慢，顯卡型號未知。已選定預設均衡，可切完整／輕量；原始母稿、文字與介面保持。

先量測真正Update／Draw與顯示後端，沿正式GPU路徑減少重複合成及縮減上傳貼圖。影片30fps不代表遊戲幀率，CPU型號也不足以判定硬體加速。

本輪唯一現況：docs/data/fd2-hd1-performance-20261105.json；規格：docs/knowledge-base/61-modern-theme-runtime-spec.md「HD1繪製效能與60fps量測」。HD2依使用者指示延後。

怎樣算做完：三品質、設定保存、GPU像素／幾何與正常選人攻擊返回、F2及新程序LOAD通過；公開可重跑量測與範圍。Windows實際裝置核對顯卡／後端、取得幀率，未達60fps的場景分列，不能由軟體GPU測試或補幀宣稱達標。

## release — 發行、平台與封包

### 網頁版前景玩家路徑待最終自動驗收

`wasm-web-release` · 工作 · [#7](https://github.com/wicanr2/fd2_re/issues/7) · 仍未完成 · 還沒出現

排程：P2，維持先前「最後處理」決議；本輪只修正依賴定義。已暫停的全檔C研究 #198 與非阻擋診斷 #52／#197 不算本項前置，避免永久等待。

建置、資產與存檔都已通過；剩餘缺口是前景瀏覽器中的開場至第一關操作，以及重新載入後的存檔讀回。

2026-09-14 決議：本項延到其餘非「最後處理」worklist 完成後才做。屆時由代理程式在 Docker／Xvfb 啟動非 headless 瀏覽器，以 CDP 將頁面帶到前景並自動送正常輸入、截圖與檢查 localStorage；不再要求使用者人工確認。若 Chromium 仍把頁面標成 hidden，先修正可重現的前景瀏覽器工具鏈，不得把 hidden 分頁結果冒充通過。

卡在：完成目前啟用的P0戰役與P1重製／現代主題工作後執行；P3考古、暫停研究與非阻擋像素診斷不在依賴內。

怎樣算做完：目前啟用的P0／P1重製與現代主題工作完成後，在 Docker／Xvfb 的非 headless Chromium 中由 CDP `Page.bringToFront` 確認 `visibilityState=visible`，從目前 WASM 產物正常走到第一關可操作，完成一次存檔、重新載入與讀回；保存輸入、畫格、console、localStorage 前後值與截圖到 docs/data/ui-traces/wasm-browser-player-path-e1.json，並由自動測試驗證。

### Android 封包沒有建置

`android-package` · 工作 · [#8](https://github.com/wicanr2/fd2_re/issues/8) · 仍未完成 · 還沒出現

排程：P2，平台交付階段；保留原平台與實機驗收範圍，不因Linux結果宣稱其他平台完成。

觸控輸入已支援，但沒有 `ebitenmobile bind` → `.aar` → APK 的建置流程。

怎樣算做完：產出可安裝的 APK，並在實機確認啟動、存檔與音訊。

### Windows 與 macOS 還沒有實機抽測

`release-platform-acceptance` · 工作 · [#9](https://github.com/wicanr2/fd2_re/issues/9) · 仍未完成 · 要人判

排程：P2，平台交付階段；保留 Windows 與 macOS 實機驗收範圍。

2026-10-17 正式第一版 [v.1.0.0-20261017](https://github.com/wicanr2/fd2_re/releases/tag/v.1.0.0-20261017) 已公開為 Latest。macOS 通用 ZIP、Windows x86_64 ZIP、Linux x86_64 AppImage 均從同提交完成原生程序自檢；回下載 SHA、架構、授權與每包 447 份公開素材核對通過。來源、原生 CI 及限制見[正式發行收據](https://github.com/wicanr2/fd2_re/blob/main/docs/data/fd2-release-v.1.0.0-20261017.json)。

仍待 Windows 與 macOS 實機的啟動、存檔／讀檔與音訊抽測。本版 Windows／macOS 未簽署，macOS 尚未公證，已在公開發行說明中揭露。這項 Issue 保持開啟。

怎樣算做完：兩個平台各自在實機完成啟動、存檔／讀檔與音訊抽測並記錄結果。

### P1 Windows遊玩中當機：補執行紀錄並定位原因

`windows-crash-run-log` · 缺陷 · [#304](https://github.com/wicanr2/fd2_re/issues/304) · 仍未完成 · 要人判

使用者2026-11-12回報v.1.1.9 Windows完整版遊玩中當機，發生時機不確定。

Windows版以`-H=windowsgui`建置（`.github/workflows/build-windows.yml`），沒有主控台，引擎也沒有崩潰紀錄；panic與fatal error的堆疊全部遺失，目前無法回查。Go 1.22 runtime在Windows每次寫fd 2都重新呼叫`GetStdHandle(STD_ERROR_HANDLE)`，啟動時`SetStdHandle`導向檔案即可保存堆疊。

處理順序：先加入使用者資料夾內的`fd2-run.log`（保留前一次為`fd2-run.prev.log`），同時記錄`loadErr`與狀態訊息轉換；交付診斷版給使用者重現，再依紀錄定位真因。

怎樣算做完：正式Windows包啟動即建立fd2-run.log；人為panic的堆疊會完整寫入（Wine或真機驗證）。依使用者重現的紀錄找到當機真因並修正，同一操作在Windows實機不再當機。

### P1 Windows HD背景與人物閃爍變換

`hd1-windows-flicker` · 缺陷 · [#305](https://github.com/wicanr2/fd2_re/issues/305) · 仍未完成 · 要人判

使用者2026-11-12回報v.1.1.9 Windows完整版的HD背景與人物畫面閃爍變換，型態未能描述。

2026-11-12 Linux Docker重現（llvmpipe／OpenGL，正式loadGame、modern-handpainted-a、HD介面、均衡畫質、首章戰場）：每tick一次Update配三次Draw共360次Draw，與每次Draw前兩次以上Update共240次Update，皆無World交替、無不可見幀、無loadErr；相鄰幀差異只在單位待機動畫與HUD。「同tick多次Draw不冪等」假說在OpenGL下否定。Ebiten v2.6.6每幀Draw前清畫布，DrawFinalScreen不會被跳過（`internal/ui/context.go`）。測試與輸出在本機work/flicker-repro-20261112，未納入版控。

未測：DirectX 11／12後端、F2／F11與畫質切換中、HD戰鬥演出、敵方回合、城鎮與設施。需要Windows實機的錄影，以及閃爍時工具列顯示的繪圖後端與fps。與#298掉速可能相關。

怎樣算做完：取得Windows實機閃爍錄影與後端資訊，定位真因並修正；同場景在Windows實機與Linux回歸都不再閃爍。

### Rust改寫R7：三平台、網頁與手機打包

`rust-r7-platforms` · 工作 · [#313](https://github.com/wicanr2/fd2_re/issues/313) · 仍未完成 · 要人判

Windows（mingw＋Wine自檢）、macOS（osxcross，只做靜態檢查）、Linux AppImage、wasm、Android／iOS。

依[119 改寫目標](https://github.com/wicanr2/fd2_re/blob/main/docs/goal/119-goal-rust-bevy-rewrite-20261113.md)。Go版`remake/`凍結於v.1.1.11並完整保留作對照規格，Rust程式在`remake-rs/`。每個移植單位都要過三層：Go測試逐條移植、凍結Go版黃金差分、原版oracle；前兩層只證明兩版一致。

怎樣算做完：三平台完整包可組裝並通過現有驗證工具；Windows實機驗收#303～#305相關行為；網頁與手機至少一個平台可啟動到標題。

### Rust改寫R8：30章對拍後切換為正式主線

`rust-r8-cutover` · 工作 · [#314](https://github.com/wicanr2/fd2_re/issues/314) · 仍未完成 · 要人判

依111的章收據規則以Rust版重跑30章受控流程；通過後Rust版成為正式主線並發行，Go版封存保留。

依[119 改寫目標](https://github.com/wicanr2/fd2_re/blob/main/docs/goal/119-goal-rust-bevy-rewrite-20261113.md)。Go版`remake/`凍結於v.1.1.11並完整保留作對照規格，Rust程式在`remake-rs/`。每個移植單位都要過三層：Go測試逐條移植、凍結Go版黃金差分、原版oracle；前兩層只證明兩版一致。

怎樣算做完：30章章收據全部通過；發行說明、README與58／56同步更新；Go原始碼保留於repo。

## tooling — 工具、編輯器與工作流程

### 戰場編輯器待最終自動端到端驗收

`battlefield-editor-mvp` · 工作 · [#10](https://github.com/wicanr2/fd2_re/issues/10) · 仍未完成 · 還沒出現

排程：P2，維持先前「最後處理」決議；本輪只修正依賴定義。已暫停的全檔C研究 #198 與非阻擋診斷 #52／#197 不算本項前置，避免永久等待。

戰場編輯器已具備地圖與單位編輯、部署格、波次總覽、復原及格式保真測試；缺的是由瀏覽器編輯正式複本、存回、重生 canonical，再由正式 runtime 載入的端到端收據。

2026-09-14 決議：本項延到其餘非「最後處理」worklist 完成後才做，屆時由代理程式以瀏覽器自動化操作可丟棄複本並驗證，不再要求使用者人工畫圖或授權目錄。

卡在：完成目前啟用的P0戰役與P1重製／現代主題工作後執行；P3考古、暫停研究與非阻擋像素診斷不在依賴內。

怎樣算做完：目前啟用的P0／P1重製與現代主題工作完成後，在 Docker 中啟動 editor server 與非 headless 瀏覽器，對一張原版地圖的可丟棄複本執行圖塊、單位與部署格各一項編輯，經正式 save API 存回並重生 canonical；正式 runtime 載入後核對地形成本、單位、部署格與畫面，最後還原來源零差異。保存 docs/data/ui-traces/battlefield-editor-roundtrip-e1.json 並由自動測試驗證。

### 劇情編輯器待最終自動端到端驗收

`campaign-editor-ui` · 工作 · [#11](https://github.com/wicanr2/fd2_re/issues/11) · 仍未完成 · 還沒出現

排程：P2，維持先前「最後處理」決議；本輪只修正依賴定義。已暫停的全檔C研究 #198 與非阻擋診斷 #52／#197 不算本項前置，避免永久等待。

劇情編輯器五個分頁與節點圖均已可用，現有原版路線 round-trip 已通過；缺的是建立一條原版沒有的敗北／choice 路線，再由正式引擎走通首尾的端到端收據。

2026-09-14 決議：本項延到其餘非「最後處理」worklist 完成後才做。屆時由代理程式以瀏覽器自動化建立可丟棄測試路線並驅動引擎驗收，不再要求使用者人工設計或試玩。

卡在：完成目前啟用的P0戰役與P1重製／現代主題工作後執行；P3考古、暫停研究與非阻擋像素診斷不在依賴內。

怎樣算做完：目前啟用的P0／P1重製與現代主題工作完成後，在 Docker／非 headless 瀏覽器中用編輯器對可丟棄複本新增一條 battle.on_lose 敗北路線與一個依旗標過濾的 choice 分支，透過正式 save API 存回、重生 canonical，並由正式引擎以決定性輸入分別走通兩個分支首尾；還原來源零差異。保存 docs/data/ui-traces/campaign-editor-custom-route-e1.json 並由自動測試驗證。

### P3 有界記憶體觀察：工具已備，目標像素追蹤待重啟

`oracle-bounded-memory-change-observation` · 工作 · [#197](https://github.com/wicanr2/fd2_re/issues/197) · 仍未完成 · 要人判

排程：P3，依附 #52 目標診斷；不是重製主線或HD的前置。

既有工具、參數拒收、正常短前綴與觀察開關不擾動結果已具有限收據。尚缺第12章目標窗口的正式正常來源，不得把READY工具誤標為pixel writer已解。使用者重啟 #52 或新的實際玩家阻擋需要此能力時再執行。

父項#52。正式native第12章seq3146像素仍118對116，現有EIP／map_state只有配置回傳與16項全域，沒有原始目標byte的改變來源；不能用位址重用或舊adapter清零推定最後writer。只擴充既有受版控apps/fd2/cmd/oracle，預設停用、宣告固定最多16個LE線性byte位址、既有追蹤窗口及筆數上限，每次成功instruction後唯讀觀察，記錄baseline或value change與原始指令定位。未變同值寫入不宣稱已觀察；不改CPU、heap、RNG、鍵盤、畫面或遊戲檔案。輸出留本地work，公開庫只存來源／收據雜湊。READY規格先於實作，wrapper明示參數與來源審查。

2026-10-06 READY工具實作已由dosgolem fa25f6e7d7f6be399b6563b7df6a55995daba77b提交推送，真正遠端相同。1058項平台測試零失敗零略過；原版百萬步啟用／停用的完整報告及PNG一致，除新增觀察欄位及輸出路徑。53筆觀察含52次變更。FD2兩層wrapper傳遞旗標並綁來源清冊，CPU／heap來源保持。BOOT時目標pixel尚未配置的false收據保留，不使用0代替；正向BOOT使用當時已存在全域／stack。首次fixture漏DS descriptor已修正並乾淨重跑。正常短槽已通過：233份JSON、232張PNG、輸入與EIP追蹤逐檔相同。FD2驅動器0734838e已推送。第12章目標觀察於2026-10-06依使用者要求暫停，保存到第1回合control_seq1110、2,900,397,260步；1111份JSON與1111張PNG與既有前綴相同，尚未到byte觀察窗口。停止程序143不是產品失敗，無target writer新結論。本案保持開啟，下次以同槽／計畫及新輸出與新覆蓋層重跑，保留中止收據。唯一來源／命令／雜湊：地形主契約memory_observation。

卡在：第12章目標追蹤維持暫停；既有觀察工具供需要時使用。

怎樣算做完：bounded參數與越界拒收、disabled原metadata保持、原始記憶體／CPU不變；同固定槽native正常計畫重生，既有完整checkpoint／PNG／controls一致後確認原生byte變更定位，不用新觀察放寬#52比較。

證據：`['docs/data/ida/fd2_terrain_mode3_review_20261001.json#native_profile_recheck', 'tools/dosgolem_oracle_container.sh']`

### 【暫停】全檔 C 位元組匹配與原始碼保存

`fd2-full-matching-decompilation` · 工作 · [#198](https://github.com/wicanr2/fd2_re/issues/198) · 仍未完成 · 要人判

排程：P3，使用者於 2026-10-15 明確暫停。保留既有成果與原始驗收條件；使用者本輪補充允許必要時局部匹配確認已重現差異；全面工作仍暫停。每個局部任務先定玩家阻塞點、固定輸入、待驗函式與停止條件，既有證據足夠就不重編。

本題是工具鏈與原始碼保存研究，不是 Go／Ebiten 重製版、HD 主題、章節驗收或封包的前置條件。一般原版行為對拍繼續使用正式 dosgolem oracle；遇到具體玩家缺陷才做最小充分 RE，不重開全檔匹配。

使用者2026-10-08定案：完成固定版 FD2.EXE 的 matching decompilation，遊戲邏輯還原成 C；原作組語與第三方函式庫可保留，覆蓋分列。

主契約：docs/goal/118-goal-fd2-matching-decompilation-20261008.md。原版固定357074 bytes，SHA-256 222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f。

已完成的前置試驗不等於全檔完成；不得以原版 EXE 複製或未知遊戲機器碼回填冒稱 C 還原。

卡在：全檔工作依使用者指示暫停；必要時有界局部匹配已獲允許，不能擴張為全檔重啟。

怎樣算做完：從受版控來源及明示本機依賴乾淨建置完整 FD2.EXE，全檔大小及 SHA-256 相同；遊戲 C 函式逐一產碼一致；原作組語、第三方函式庫、資料與未知分列，未知不得冒稱已還原；正式 dosgolem 原版入口抽樣啟動。

證據：`docs/goal/118-goal-fd2-matching-decompilation-20261008.md`

### P1 原版收據連續延後截圖不得覆寫待輸出檔名

`oracle-deferred-frame-overwrite` · 缺陷 · [#206](https://github.com/wicanr2/fd2_re/issues/206) · 仍未完成 · 要人判

固定FD2.EXE、dosgolem 2c5c104的第24章ch24-sample-r3兩輪皆缺seq162 PNG。該點在runtime memcpy／11ED9→12103，frame_deferred=true；下一個force-enemy-clear只跑1步，capture把單一pendingFrame覆為163，162沒有輸出。原始失敗及完整保存留work/remake-recovery-20261015/ch24-original-r1與r2，主證據docs/data/fd2-remake-toolchain-recovery-20261015.json。

這是工具收據缺件，不是重製畫面錯誤。章計畫r4明示在mark後正常空等待200萬步，先完成原輸出再清敵；不補圖、不遮罩或放寬比較器。通用工具修正另走READY規格，保存每個待輸出名稱與其狀態邊界，禁止把較晚畫面冒稱同狀態。

怎樣算做完：受版控READY規格先於修正；相鄰兩個insideScreenWriter邊界的PNG都不丟失且來源／延後步數可追；保留CPU與輸入時序、不以中途畫面充數。正反向測試及固定原版重跑通過，既有前綴與畫面比較保持。

證據：`docs/data/fd2-remake-toolchain-recovery-20261015.json`

### Rust：封包自我檢查、稽核、效能追蹤與截圖模式

`rust-r8-tools` · 工作 · [#329](https://github.com/wicanr2/fd2_re/issues/329) · **可能已完成，回去確認** · 已經出現在 remake-rs/crates/fd2-app/src/bin/fd2.rs

Rust 改寫 R8 缺口（119「R8 真缺口盤點」，提交 34e1f015）。

範圍歸 `fd2-tools`：
- 封包自我檢查 `FD2_PACKAGE_SELF_CHECK`，Go 三平台 CI 用它驗收封包。
- 輸入稽核與死亡稽核 JSONL。
- 效能追蹤。
- 截圖模式 32 項。

怎樣算做完：各工具在 Rust 有對應入口與測試，R7 平台 CI 改用 Rust 的封包自我檢查。

<!-- END fd2_worklist.py render -->

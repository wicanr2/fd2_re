# 炎龍騎士團2 逆向工程知識庫 — 索引(問題導向路由)

HD2／HD-2D人物製作採使用者已選定的3D骨架離線渲染路線，先做索爾樣本；階段、動畫及驗收入口見[人物與動畫計畫](../hd2-character-animation-plan.md)。目前只有無身份的技術示意，正式模型與遊戲接線尚未完成。

第67組靜態人物的原圖、身份限制與已確認來源例外見[來源盤點](../data/ida/fd2_static67_source_audit_20261101.json)，重跑入口為[IDA數值引用工具](../../tools/ida_probe_fd2_static67.py)；美術接線契約見[61](61-modern-theme-runtime-spec.md)「第67組無名靜態圖源Q版接線」。

> 《炎龍騎士團2》(Flame Dragon Knight 2),漢堂國際 1995,DOS / DOS4GW 保護模式。
> 由逆向工程逐輪累積。本檔只負責把問題路由到主證據；現況與逐輪反思分別寫入
> `58` 覆蓋矩陣、`91` 工作佇列與 `99` 歷史反思，不再把同一結論複製到每份文件。
>
> **用法**:先看下面「§A 問題 → 查哪份」路由表定位;§B 完整文件清單;§C 機器可讀資料(別忘了用);§D 還原 chNN.json 工作流。
>
> **🎯 目標 + [HARD] 鐵則**:用 Go/Ebiten + RE 原版 DOS，逐步收斂到可驗證的 remake parity；
> 「目標是一模一樣」不是目前完成宣稱，所有未閉合部分都必須保持 fail-closed。
> **禁止用推測/外推寫 code**——每個進 code 的值(座標/幀數/鏡頭/時機/射程/回合)必須有 RE 來源
> (反組譯 doc47/50、dosbox doc48、青衫、影片、FDFIELD 直讀)。不知道就先 RE 拿真值,拿不到就誠實停,不准猜。
> (BeatRunner 外推 pan 值→越改越偏的教訓;驗收對 reference 實測非「測試綠」,規則 65。)

> **進度入口**：整體覆蓋與下一個缺欄位先看
> [`58-fd2-exe-re-coverage.md`](58-fd2-exe-re-coverage.md)，再依問題讀 `56` SDD、
> `57` UI evidence matrix 與 `91` worklist。根目錄 [`README.md`](../../README.md)
> 是對外摘要；`SESSION-HANDOFF-*` 是歷史 provenance，不是目前工作指令。
> 本索引與其他專題文件是證據路由，不是「已完成全遊戲」清單。

> **文件裁決順序（2026-08-27）**：整體 RE／資料／執行期／E2 分層狀態看 `58`；
> raw ABI 與系統契約看 `56`；UI 證據看 `57`；有效下一步看 `91`。沒有獨有證據、
> 已被這些入口完全取代的早期規劃快照已刪除，原文仍可由 Git 歷史回查。`51`、
> `99` 與 `SESSION-HANDOFF-*` 因保有玩家實測或錯誤形成脈絡而保留；其中的
> 「下一輪」「全章可玩」「已完成」等歷史字樣不覆蓋現況。

第12章後段地形追蹤使用 [六回合有界輸入](../data/parity-plans/ch12-terrain-late-probe.jsonl)。它逐字保留 ch12-sample 前50行，停止於第六回合抽樣；原版使用[官方容器入口](../../tools/dosgolem_oracle_container.sh)。追蹤歸入 #52 與 [mode3 主證據](../data/ida/fd2_terrain_mode3_review_20261001.json)，尚未證實的寫入來源不接正式執行期。

- 高解析正常流程：[verify_fd2_hd_gui.py](../../tools/verify_fd2_hd_gui.py)，以Docker內普通鍵盤START驗97個序章拍點及實際1920×1200視窗；不建立錄影。
- 高解析可丟棄原型：[preview_fd2_hd_resolution.go](../../tools/preview_fd2_hd_resolution.go)，在remake目錄以Docker內go run執行，參數為1280或1920、場景PNG、母稿PNG、輸出PNG；不啟動遊戲狀態。
- 高解析頭像產生器：[register_modern_hd_portraits.py](../../tools/register_modern_hd_portraits.py)，依61的READY契約產生480×480完整集合；[製作與呈現收據](../data/fd2-modern-hd-20261018.json)。

## 現況文件與歷史文件

第24章事件54與流程驗收政策見[2026-10-15主契約](../data/ida/fd2_turn_event54_20261015.json)。
保存完整handler及共享尾段、四角鏡頭／延遲、攻略旁證，以及使用者允許作弊、畫面改為參考的定案。
[第24章流程計畫](../data/parity-plans/ch24-flow-cheat-r1.jsonl)使用同章DP強化槽，正常鍵盤走至T11及戰後保存。
[DP+1000測試槽清冊](../data/parity-slots/ch24-flow-dp1000-manifest.json)保存來源、繼承政策、校準值與雜湊，不包含原版存檔。

FD2工具鏈恢復與合併後oracle來源准入見[2026-10-15主收據](../data/fd2-remake-toolchain-recovery-20261015.json)。
第 24 章連續延後截圖的來源步數與輸出邊界由[重跑驗證器](../../tools/verify_fd2_deferred_frames.py)核對，命令見主收據的 `deferred_frame_followup_20261215`。
原Dockerfile、固定指紋tuple、私人素材回歸及BOOT差異分列；准入不代表舊metadata或正常章收據已相同。
來源准入的[真實bytes拒收回歸](../../tools/test_oracle_native_source_profiles.py)同時驗舊／新tuple與混搭；
現代素材的[靜態宣告盤點](../../tools/audit_modern_theme_coverage.py)只產生候選，不把未證明可達的說話者算成產品阻擋。
第24章接續採[正常等待版計畫r4](../data/parity-plans/ch24-sample-r4.jsonl)，
在既有T3 mark後等延後截圖完成再清敵；r3缺圖與工具缺陷保留於上述主收據，不修改驗收門檻。

| 需求 | 唯一入口 | 不可取代它的文件 |
|---|---|---|
| 判斷是否還要 RE、缺實作還是缺 E2 | [`58` 覆蓋矩陣](58-fd2-exe-re-coverage.md) | handoff、raw exporter 的 `unknown` 統計 |
| 系統架構、ABI 與證據 gate | [`56` SDD](56-fd2-remake-sdd.md) | 舊 WBS、聊天摘要 |
| 玩家可見 UI 與畫面差距 | [`57` UI 矩陣](57-ui-evidence-matrix.md) | README 圖片、單一 screenshot |
| 下一批可執行工作 | [`fd2-worklist.json`](../data/fd2-worklist.json)，渲染在 [`91`](91-worklist.md) | [`91-worklist-history.md`](91-worklist-history.md) 的舊勾選與規劃快照 |
| 全戰役原版一致目標：門檻、章工作單元、開工順序 | [`111` 目標提示詞](../goal/111-goal-original-parity-campaign-20260915.md)，進度台帳 `parity-campaign-progress.json` | 逐章收據自己的散文摘要 |
| 目前這一章的工作單元（順序、門檻、交付物） | [`117` 寶箱／HUD 修正（#44／#43）＋第十二章（北山道）提示詞](../goal/117-goal-chest-hud-fixes-and-ch12-parity-20260918.md)（做完就換下一章的；目標文件都在 [`docs/goal/`](../goal/README.md)） | 聊天裡貼的舊版提示詞 |
| 位址／位元組主證據 | `docs/data/ida/`、`docs/data/fd2_*` | 自訂名稱、handoff 重述、generated binding |
| 位元組一致的反編譯（matching decompilation）可行性 | [三函式試驗](../data/ida/fd2_matching_pilot_20261008.json)、[原始 IDA 匯出](../data/ida/fd2_matching_pilot_original_20261008.json)、[編譯比對工具](../../tools/fd2_matching_pilot.py) | C 能編譯或函式長度相同不代表位元組一致；原作工具版本仍依 [04](04-original-toolchain.md) |
| 全檔位元組一致反編譯的完成範圍 | [118 全檔目標](../goal/118-goal-fd2-matching-decompilation-20261008.md) | 全檔雜湊與 C／原作組語／第三方函式庫覆蓋分開驗收 |
| Rust／Bevy 改寫：Go 凍結範圍、crate 架構、驗證層與階段 | [119 改寫目標](../goal/119-goal-rust-bevy-rewrite-20261113.md) | Go 黃金差分只證明兩版一致，不取代原版 oracle |
| 工作歷程與提交驗證 | [WORKLOG](../../WORKLOG.md) | 本輪變更、可重跑入口與限制；目前分層狀態仍以58及主收據為準 |
| DOS服務與檔案流程C匹配 | [C來源](../../tools/fd2_matching_game_dos_file.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_dos_file、[完整函式與別名回歸](../../tools/test_fd2_matching_dos_file.py) | 361CC／36284／36344／36900／36955完整815 bytes匹配；保留分支、204-byte局部布局與EBX跨呼叫存活；原始分類及作者宣告保持未知 |
| 狀態處理與四函式共用尾段C候選 | [C來源](../../tools/fd2_matching_game_state_group.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_state_group、[原始載入位元組與完整群組回歸](../../tools/test_fd2_matching_state_group.py) | 比較22AF6暫存值與22A85／22AA8／22AF6／22BC6完整群組；從原版及LE fixup重算loaded_bytes，拒收偽造匹配；局部相同不增加覆蓋 |
| 開場與戰後的較大完整C呼叫序列匹配 | [C來源](../../tools/fd2_matching_game_long_sequences.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_long_sequences、[完整序列與計數回歸](../../tools/test_fd2_matching_long_sequences.py) | 3231B完整1626 bytes及2548C完整715 bytes匹配；保留8-bit計數、呼叫順序與全域寫入，既有開場／戰後語意保持 |
| 演出與介面局部布局C候選 | [C來源](../../tools/fd2_matching_game_animation_panel.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_animation_panel、[實參與保存回歸](../../tools/test_fd2_matching_animation_panel.py)、[IDA局部導覽匯出](../../tools/ida_export_fd2_local_navigation.py) | 比較28784完整744 bytes及2EBE0完整943 bytes；EDI初值不猜補，callee輸出視角、局部欄位與Hex-Rays型別只作導覽，完整匹配才計覆蓋 |
| 戰後對話與資源切換完整C匹配 | [C來源](../../tools/fd2_matching_game_post_dialogue.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_post_dialogue、[備份／副作用與派送回歸](../../tools/test_fd2_matching_post_dialogue.py) | 24754完整960 bytes匹配；保留三個17-byte備份、分支及呼叫副作用順序，作者表示未知，已閉合語意保持 |
| 六模式分派完整C匹配 | [C來源](../../tools/fd2_matching_game_overlay_dispatch.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_overlay_dispatch、[條件邊／記錄寫入回歸](../../tools/test_fd2_matching_overlay_dispatch.py) | 122DC完整1051 bytes匹配；六個原始條件邊、共用返回及四位元組記錄的+7寫入保持，原始分類與作者宣告未知 |
| 音效過場與事件尾呼叫完整C匹配 | [過場C](../../tools/fd2_matching_game_sound_transition.c)、[事件C](../../tools/fd2_matching_game_tail_calls.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_sound_transition／game_tail_events、[尾呼叫與備份回歸](../../tools/test_fd2_matching_tail_and_backups.py) | 3396A／34C76／35487完整匹配；原始E9到完整callee入口、間接表項及#88局部範圍保留 |
| 對話備份完整C候選 | [C來源](../../tools/fd2_matching_game_dialogue_backups.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_dialogue_backups、[原始有號除法與負例回歸](../../tools/test_fd2_matching_tail_and_backups.py) | 165AC完整688 bytes尚未匹配；參數槽、兩次有號除法、五次備份與返回位址保留，聚合／volatile表示不推定作者宣告 |
| START／LOAD主流程完整C匹配 | [C來源](../../tools/fd2_matching_game_start_load.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_start_load、[欄位／重試／保存契約回歸](../../tools/test_fd2_matching_start_load.py) | 25EBB完整663 bytes匹配；12587-byte header、2600-byte槽及原始+2未對齊dword載入保持，pragma允許修改與callee實際保存分列 |
| 終局對話完整C匹配與較大owner候選 | [對話C](../../tools/fd2_matching_game_terminal_dialogue.c)、[owner C](../../tools/fd2_matching_game_terminal_body.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_terminal_dialogue／game_terminal_body、[完整對話／布局回歸](../../tools/test_fd2_matching_terminal.py) | 2C39B完整106 bytes匹配；2BCE5完整1718 bytes尚未匹配，三份20-byte表、84-byte局部布局與迴圈保持原始證據；相容pragma不推定作者ABI |
| 原廠SDK完整群組與額外來源重建 | [來源工具](../../tools/fd2_matching_library_extension.py)、[完整群組／分類拒收回歸](../../tools/test_fd2_matching_library_extension.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的sdk_extension_spec／sdk_library_extension_origin | 原生重建amodf整個302-byte CODE及ioalloc／setvbuf／unlink；只補既有保留函式庫來源，未知／C目標拒收，C覆蓋保持 |
| AI物品完整執行流程C匹配 | [C來源](../../tools/fd2_matching_game_ai_item_execute.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_ai_item_execute、[清單／byte算式／夾限回歸](../../tools/test_fd2_matching_ai_item_execute.py) | 15055完整700 bytes匹配；36-byte局部、完整target list與count、byte32運算及signed座標夾限保持，原始callee保存與相容pragma分列 |
| AI物品評分候選與REGS完整C匹配 | [評分C](../../tools/fd2_matching_game_ai_item_select.c)、[REGS C](../../tools/fd2_matching_game_int31_regs.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_ai_item_select／game_int31_regs、[完整區間與錯址回歸](../../tools/test_fd2_matching_ai_item_select_regs.py) | 36255完整47 bytes匹配；1567E完整514-byte候選162份均負例，同長度差七bytes仍拒收，來源與原始caller分列 |
| 物品效果與命中完整C候選 | [效果C](../../tools/fd2_matching_game_item_effect.c)、[命中C](../../tools/fd2_matching_game_command_hit.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_item_effect／game_command_hit、[完整區間與錯址回歸](../../tools/test_fd2_matching_item_effect_hit.py) | 20C6F完整1043 bytes與1C75E完整193 bytes；兩個歷史compiler共396份候選雙輪均負例，同長度差六bytes仍拒收，既有覆蓋保持 |
| ACTING與標題共享返回段完整C候選 | [群組C](../../tools/fd2_matching_game_title_acting_group.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_title_acting_group、[區間分割工具](../../tools/fd2_matching_sparse.py)、[完整群組回歸](../../tools/test_fd2_matching_title_shared_group.py) | 1366A的818 bytes與1F894的1765 bytes共同驗收；compiler自然產生共享收尾，完整群組仍未匹配，不裁切或單獨計數返回段 |
| 狀態演出完整C候選與暫停前負例 | [候選C](../../tools/fd2_matching_game_record_resolution.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_record_resolution、[主收據](../data/ida/fd2_matching_full_20261008.json)的record_resolution_single_pass／validation.record_resolution_commit | 1DB65完整857 bytes；當前來源三份單輪負例另列，未完成正式矩陣。COMMAND_HIT_11兩版本單輪負例保存歷史driver重建方式；覆蓋不增加，Goal暫停 |
| 全檔重建基準與目前 C 匹配 | [匹配收據](../data/ida/fd2_matching_full_20261008.json)、[C 還原驅動器](../../tools/fd2_matching_c_restore.py)、[工具準備](../../tools/fd2_matching_prepare_tools.py)、[全檔組合基準](../../tools/fd2_matching_bootstrap.py) | 基準仍保留未還原的遊戲機器碼；全檔 SHA 相同不能單獨結案 |
| 主程式 C 循環及資源呼叫匹配 | [C 來源](../../tools/fd2_matching_game_slices.c)、[編譯及比較驅動器](../../tools/fd2_matching_game_restore.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_matches` | C 控制流程依原始條件邊及 jmp 排列；呼叫端與被呼叫端的暫存器保存分別核對，缺原始語意的項目維持原分類 |
| 逐列複製、物品欄左移與記錄旗標 C 匹配 | [C 來源](../../tools/fd2_matching_game_slices.c)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`compiler_documentation`、`game_matches`及`unmatched_game_candidates` | 原廠預設成本策略與固定來源共同核對；回傳型別只描述EAX結果，不推定作者宣告 |
| 完整游標控制、座標查找與四槽累加 C 匹配 | [C 來源](../../tools/fd2_matching_game_records.c)、[驅動器](../../tools/fd2_matching_game_restore.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_record_matches` | 原始跳躍目標、測試寬度與堆疊槽分別核對；可按來源、函式、CPU及成本策略篩選候選 |
| 裁切複製及八格寫入 C 匹配 | [C 來源](../../tools/fd2_matching_game_copy.c)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_copy_matches` | 保留參數修改、共同運算與原始呼叫順序；原作者型別仍未知 |
| 六項查表、比例、填色及位置選擇 C 匹配 | [C 來源](../../tools/fd2_matching_game_queries.c)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_query_matches` | 原始呼叫位址與完整區間逐一核對；方向及反向遍歷候選仍未匹配 |
| 主程式控制與事件呼叫 C 匹配 | [C 來源](../../tools/fd2_matching_game_controls.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_controls`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_control_matches` | 保留原始名稱、呼叫目標與欄位位移；完整匹配才計入覆蓋，共用跨函式尾段另行處理 |
| 戰鬥記錄與共用返回尾段 C 匹配 | [C 來源](../../tools/fd2_matching_game_battle_records.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_battle_records`與`CASE_GROUPS`、[真實收據驗證](../../tools/test_fd2_matching_groups.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_battle_record_matches`與`common_epilogue` | 多函式一起編譯；完整連續區間及各函式入口都相同才計入覆蓋，不用補丁或位元組遮罩 |
| 匹配清冊與 IDA 函式覆蓋核對 | [非破壞性查詢](../../tools/ida_probe_fd2_matching_coverage.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`instruction_ownership_audit` | 原版及正式資料庫唯讀，查詢一次性資料庫複本；列全部CODE段未歸屬指令及指定區間owner／xref，不從缺項猜測分類；JSON讀寫明示UTF-8 |
| 事件目標列表 C 匹配 | [C 來源](../../tools/fd2_matching_game_events.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_events`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_event_matches` | 單函式及共用返回尾段單元皆比較完整原始區間；取址保留在呼叫參數內重現求值順序，未知宣告不提升為作者或玩法證據 |
| 清冊外程式碼的完整來源布局 | [區間驗證](../../tools/fd2_matching_intervals.py)、[布局C來源](../../tools/fd2_matching_game_event_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_event_layout`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_event_layout_matches` | 清冊外位元組須有固定IDA證據並與整個單元相同；C導航符號不增加原始函式數量，也不提升原始owner或分類 |
| 大型事件的完整C匹配 | [C來源](../../tools/fd2_matching_game_quake.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_quake`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_quake_matches` | 預設3s完整791 bytes匹配；兩輪九份物件及收據相同，另由objcopy核對。明示中間值及32位元位址整數重現原始產碼；先前負例留在`game_quake_attempt`，導航型別不推定作者宣告 |
| 相鄰事件及共享尾段的C候選 | [C來源](../../tools/fd2_matching_game_effect_tail.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_effect_tail`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_effect_tail_matches` | 90份候選包含385／942-byte四函式單元，新增三包裝函式匹配；74份連結比對、16份原址無法容納而未連結。2189A／219AD仍未匹配，單函式與同單元策略分列 |
| 非連續C函式的共用尾段布局 | [COFF轉換](../../tools/fd2_matching_sparse.py)、[真實物件驗證](../../tools/test_fd2_matching_sparse.py)、[全檔組合](../../tools/fd2_matching_bootstrap.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`validation.effect_tail` | 同一compiler單元的完整函式分別放回原始位址；既有32-bit跨函式分支提升為標準REL32供ld計算，保留指令寬度及其餘bytes；每個完整函式及入口皆須相同，267／279 bytes不變及六項拒收已驗證 |
| 匹配C include的可重現依賴 | [既有大型事件C](../../tools/fd2_matching_game_quake.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`SOURCE_INCLUDES`、[真實物件驗證](../../tools/test_fd2_matching_sparse.py) | QUAKE.C只由已登錄來源產生；SOURCE_DATE_EPOCH固定時間、來源SHA、DOS內容及收據全部核對，遺漏、內容、時間及雜湊錯誤均在連結輸出前拒收 |
| 寶物處理與徑向返回段C候選 | [C候選](../../tools/fd2_matching_game_treasure.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_treasure`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_treasure_attempt` | 1215-byte原始owner與241-byte徑向函式18份候選均未匹配，12份連結比較／6份布局拒收分列；浮點宣告修正及1438-byte間接呼叫產碼不變驗證通過，不增加覆蓋 |
| 具名位址的原始參照守衛 | [驅動器](../../tools/fd2_matching_game_restore.py)的`verify_original_bindings`、[原始參照測試](../../tools/test_fd2_matching_bindings.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`validation.original_binding_guard` | 從直接call及LE fixup逐筆核對，不由導覽名稱數字推位址；funcs_1199C實際表址51B91，67筆正例及四項負例通過，任一矛盾在連結輸出前拒收 |
| 完整線性呼叫包裝C匹配 | [C來源](../../tools/fd2_matching_game_call_wrappers.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_call_wrappers`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_call_wrapper_matches` | 七個完整函式381 bytes全部匹配，兩輪63份物件／收據及objcopy核對通過；只選有原始RET的完整區間，不猜callee語意或原作者宣告 |
| 全域寫入及線性呼叫C匹配 | [C來源](../../tools/fd2_matching_game_global_calls.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_global_calls`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_global_call_matches` | 五個完整函式295 bytes匹配，兩輪54份物件／收據及objcopy核對通過；33FAF等長但stack check不同，仍未匹配，不填補bytes |
| 短資料讀寫與archive C匹配 | [C來源](../../tools/fd2_matching_game_short_data.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_short_data`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_short_data_matches` | 八個完整函式420 bytes匹配，兩輪99份物件／收據及objcopy核對通過；低byte寬度、3-byte複製及空callback完整保留，三候選仍未匹配 |
| 短條件與有界迴圈C匹配 | [C來源](../../tools/fd2_matching_game_short_branches.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_short_branches`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_short_branch_matches` | 十二個完整函式793 bytes匹配，兩輪189份物件／收據及objcopy核對通過；九個候選仍未匹配，保留原始分支與資料寬度，不推定原作者型別 |
| 搜尋、條件呼叫與畫面收尾C匹配 | [C來源](../../tools/fd2_matching_game_extended_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_extended_flow`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_extended_flow_matches` | 十一個完整函式1154 bytes匹配，兩輪270份物件／收據及objcopy核對通過；普通C標籤保留309FF／31860迴圈布局，十九個候選仍未匹配 |
| 中型條件、緩衝與cue C匹配 | [C來源](../../tools/fd2_matching_game_mid_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_mid_flow`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_mid_flow_matches` | 八個完整函式1576 bytes匹配，兩輪198份物件／收據及objcopy核對通過；保留9-byte局部複製與byte擴寬位置，十四個候選仍未匹配 |
| 較大場景及畫面流程C匹配 | [C來源](../../tools/fd2_matching_game_scene_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_scene_flow`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_scene_flow_matches` | 三個完整函式1137 bytes匹配，兩輪126份物件／收據及objcopy核對通過；十一個候選仍未匹配，230F2三個C入口仍屬單一IDA owner，不拆分增加覆蓋 |
| 單一owner的反序C入口匹配 | [C來源](../../tools/fd2_matching_game_compound.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_compound`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_compound_matches` | 230F2完整420-byte owner匹配；三個C入口反序編譯並標準重定位，只增加一份原始覆蓋。兩輪九份物件、一份連結產碼及八份布局拒收分列 |
| 複合owner的真實物件驗證 | [驗證工具](../../tools/test_fd2_matching_compound.py)、[COFF轉換器](../../tools/fd2_matching_sparse.py)、[全檔組合器](../../tools/fd2_matching_bootstrap.py) | 回到compiler原布局420 bytes不變；八項入口、來源、原始prologue、區段／位移及owner拒收通過，原始owner仍只計一份 |
| 多分支搜尋及裁切C匹配 | [C來源](../../tools/fd2_matching_game_dense_branches.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_dense_branches`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_dense_branch_matches` | 七個完整函式1012 bytes匹配，兩輪144份物件／收據及objcopy核對通過；六筆明示+1參照與三項拒收通過。此舊來源九項負例保持；12DAC以原始ESI輸入模型匹配見新入口，初值來源仍未知 |
| 中型狀態更新與資料讀取C匹配 | [C來源](../../tools/fd2_matching_game_state_queries.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_state_queries`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_state_query_matches` | 四個完整函式813 bytes匹配，兩輪117份物件／收據及objcopy核對通過；九個候選仍未匹配，檔案錯誤exit(1)保留但共用尾段未匹配 |
| 較大介面服務與存檔C候選 | [C來源](../../tools/fd2_matching_game_ui_services.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_ui_services`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_ui_service_attempt` | 八個完整區間均未匹配；兩輪72份物件／收據及產碼一致，prologue差異不猜補，237D5區間外共用尾段另列 |
| 數字、搜尋及短資料流程C匹配 | [C來源](../../tools/fd2_matching_game_auxiliary_flows.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_auxiliary_flows`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_auxiliary_flow_matches` | 三個完整函式641 bytes匹配，兩輪81份物件／收據及objcopy核對通過；六個候選未匹配，不新增硬體時序聲明 |
| 短服務及callback C匹配 | [C來源](../../tools/fd2_matching_game_service_wrappers.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_service_wrappers`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_service_wrapper_matches` | 八個完整區間196 bytes匹配，其中四個72 bytes已有覆蓋，只新增四個124 bytes；兩輪108份物件及objcopy核對通過。空常式群組仍未匹配，不由位址或樣式改第三方runtime分類 |
| 演出步進及資源控制C匹配 | [C來源](../../tools/fd2_matching_game_animation_steps.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_animation_steps`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_animation_step_matches` | 三個完整函式858 bytes新增匹配；此來源的274B0／2D3FF負例保留，2D3FF已由下列獨立等價算式來源完整匹配，不提升硬體時序契約 |
| 數字動畫原C負例 | [C來源](../../tools/fd2_matching_game_digit_roll.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_digit_roll`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_digit_roll_attempt` | 此279-byte來源仍差offset133的CMP ModRM一byte，舊雙輪負例保留；新來源完整匹配不改寫此歷史結果 |
| 完整顯示、事件派送及選單C匹配 | [C來源](../../tools/fd2_matching_game_display_control.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_display_control`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_display_control_matches` | 15311／1956B兩個完整函式733 bytes匹配；兩輪45份物件及objcopy核對通過，三個候選仍未匹配，間接表址逐筆核對 |
| 完整資源、隊伍記錄及介面C匹配 | [C來源](../../tools/fd2_matching_game_resource_records.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_resource_records`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_resource_record_matches` | 三個完整函式1151 bytes匹配，兩輪54份物件及objcopy核對通過；11019／1C2DA／321C8仍未匹配，保留原始讀寫寬度及導覽名稱 |
| 匹配候選及布局拒收總數重算 | [重算工具](../../tools/fd2_matching_report_totals.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`matching_summary` | 在Docker執行`python tools/fd2_matching_report_totals.py --check`，按實際雙輪收據計數，包含稀疏及複合owner拒收 |
| 人工智慧及場景完整C匹配 | [C來源](../../tools/fd2_matching_game_ai_sequences.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的`game_ai_sequences`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`game_ai_sequence_95_matches`與`game_ai_sequence_10_attempt` | 240FA完整572 bytes由9.5匹配；相同來源10.0a矩陣未匹配，兩版各重建兩輪108份物件及objcopy核對通過。此舊來源另外五項保持負例；1598A新來源匹配見點位入口，不推定原作精確版本 |
| 已匹配C區間的實際編譯來源 | [全檔組合器](../../tools/fd2_matching_bootstrap.py)的`restored_spans`、[主收據](../data/ida/fd2_matching_full_20261008.json)的`bootstrap` | 每段綁定被採用收據的目錄與SHA；收據有編譯器版本、組件及來源雜湊時原樣保存，不由全域標題推版本 |
| 有界迴圈完整C匹配 | [C來源](../../tools/fd2_matching_game_loop_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_loop_layout、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_loop_layout_matches | 25052／34A0E完整101 bytes匹配，兩輪27份物件及objcopy核對通過；2D620的位址更新及乘法排列仍不同 |
| 較大介面步進及交易C匹配 | [C來源](../../tools/fd2_matching_game_menu_sequences.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_menu_sequences、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_menu_sequence_10_matches與game_menu_sequence_95_attempt | 2E6B8完整535 bytes由10.0a匹配；兩版各重建兩輪72份物件及objcopy核對通過。此舊來源另外三項保持負例；2F642新來源匹配見物品選擇與交易完整C入口 |
| 存檔及隊伍服務原C負例 | [C來源](../../tools/fd2_matching_game_save_services.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_save_services、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_save_service_attempts | 此來源的三個區間在三版本皆未匹配，63份雙輪候選保留；301F4原579-byte兩byte差異仍是負例，後續獨立來源的完整匹配見下一列 |
| 完整讀檔C匹配 | [C來源](../../tools/fd2_matching_game_load_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_load_layout、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_load_layout_matches | LOAD_STRUCT在10.0a及9.5重現301F4完整579 bytes，9.01與另外兩種表示未匹配；原作者宣告與精確版本未知，原始函式只計一次 |
| 隊伍服務原C負例 | [C來源](../../tools/fd2_matching_game_team_services.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_team_services、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_team_service_attempts | 此來源的30DC3／31385三版負例保留，31385等長候選仍差10 bytes；30DC3已由下列獨立乘積保存來源完整匹配，不改寫舊來源結果 |
| 隊伍服務普通C呼叫宣告負例 | [C來源](../../tools/fd2_matching_game_team_abi.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_team_abi、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_team_abi_attempt | 原始4E031沒有EBX寫入且保存ESI；標準__cdecl候選仍未匹配，作者宣告未知。同目標符號別名逐筆驗原始call，不用自訂register pragma |
| 原廠Watcom最佳化選項比較 | [驅動器](../../tools/fd2_matching_game_restore.py)的--costs、[原有C來源](../../tools/fd2_matching_game_team_services.c) | 保留原預設三種成本；alias／loop／unroll／reorder／intrinsic／optimize由固定10.0a無參數usage核對，optimize用-omiler保留stack check，沒有沿用會關閉檢查的-ox |
| 數字演出比較操作數C負例 | [C來源](../../tools/fd2_matching_game_digit_compare.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_digit_compare、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_digit_compare_attempt | 保留原始兩次byte載入順序與十種同值C比較／型別，30份雙輪候選仍未匹配，不用SUB與CMP同值掩蓋原始指令差異 |
| 數字演出完整C算式匹配 | [C來源](../../tools/fd2_matching_game_digit_arithmetic.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_digit_arithmetic、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_digit_arithmetic_matches | DIGIT_FORM_11在C／C++兩前端均完整匹配279 bytes；先保存amount再加9*base，16種等價式按完整區間驗證，原始函式只計一次，不推定作者語言 |
| 價格服務完整C匹配 | [C來源](../../tools/fd2_matching_game_price_arithmetic.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_price_arithmetic、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_price_arithmetic_matches | PRICE_FORM_01在兩前端完整匹配30DC3的598 bytes；先載入有號word與byte，以quantity乘price再存全域，四種C／三種C++表示匹配同一原始函式，只計一次 |
| 隊伍服務基底生命週期C負例 | [C來源](../../tools/fd2_matching_game_class_lifetime.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_class_lifetime、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_class_31385_attempts | 31385的16種80-byte基底／回傳暫存表示在兩前端皆未完整匹配；32-bit轉換值不被解參照，真正記錄基底依原流程覆寫 |
| 隊伍服務80-byte記錄C負例 | [C來源](../../tools/fd2_matching_game_class_record.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_class_record、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_class_31385_attempts | raw+7／+32讀寫與80-byte步長保持，四種記錄表示兩前端皆未匹配；型別只作產碼導航，等長637 bytes不計覆蓋 |
| 隊伍服務取槽及消費端C負例 | [C來源](../../tools/fd2_matching_game_class_calls.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_class_calls、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_class_31385_attempts | 保留52／50條件、31860回傳到1B8E7順序，四種C保存／直接消費仍未匹配，不猜ABI契約 |
| 隊伍服務標準C儲存提示負例 | [C來源](../../tools/fd2_matching_game_class_register.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_class_register、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_class_31385_attempts | 四種register提示在各前端未改變最近負例，不重複同類變體；未指定physical register或改callee保存契約 |
| 原廠DOS函式庫整物件比對 | [比對工具](../../tools/fd2_matching_library_probe.py)、[IDA呼叫者核對](../../tools/ida_export_fd2_matching_library.py) | 固定9.01／9.5／10.0a DOS CLIB3S來源，原生OMF及EasyOMF；只接受完整唯一code區段、入口0、無重定位及32 bytes以上的全IDA函式相同，不遮罩、裁切或自動改分類 |
| 原廠SDK原生重定位連結 | [原生連結工具](../../tools/fd2_matching_library_link.py)、[真實SDK拒收回歸](../../tools/test_fd2_matching_library_link.py) | 固定9.5 SDK與原生WLINK／WDIS；外部符號由原始call或LE fixup核對，零長度區段不含指令，完整CODE不遮罩、不裁切或自動改分類 |
| 原生SDK完整函式加入全檔 | [重建工具](../../tools/fd2_matching_library_native_restore.py)、[來源與重複覆蓋回歸](../../tools/test_fd2_matching_library_native_restore.py) | 寫入前從原廠物件重新連結並核對IDA，既有SDK出處保留，重複函式只計一次；C覆蓋與原始分類不變 |
| 已分類runtime的SDK來源重建 | [重建工具](../../tools/fd2_matching_library_restore.py)、[真實SDK及拒收回歸](../../tools/test_fd2_matching_library.py) | 從固定LIB中的完整物件重新解析code並寫入本機C基準；函式庫子集另列，不增加C覆蓋或替未知code分類 |
| FIGANI計數推進完整C比較 | [C來源](../../tools/fd2_matching_game_idle_advance.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_idle_advance | 保留2B9A1完整129-byte目標、兩個byte計數器及raw frame讀取；六種最後比較的C資料流候選，未匹配不增加覆蓋 |
| 面板逐列複製完整C匹配 | [C來源](../../tools/fd2_matching_game_panel_rows.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_panel_rows、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_panel_rows_matches | 1B0AD完整158 bytes匹配；保留170-byte複製及320-byte步距，PANEL_FORM_0／2在4s／5s產碼相同，不推定用途、作者宣告或原作CPU |
| 物品欄地址表示完整C比較 | [C來源](../../tools/fd2_matching_game_slot_address.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_slot_address | 保留1B722完整46-byte目標、80／2步距與+11 byte讀取；整數地址候選限定原始-mf的32-bit模型，未匹配不提升覆蓋 |
| 物品欄計數完整C比較 | [C來源](../../tools/fd2_matching_game_inventory_count.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_inventory_count | 保留1B8A6完整65-byte目標、八槽及+10 bit7測試；八種局部生命週期表示，未匹配不提升覆蓋或欄位語意 |
| 狀態byte寫入完整C匹配 | [C來源](../../tools/fd2_matching_game_state_bytes.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_state_bytes、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_state_bytes_matches | 35F6F完整35 bytes匹配；STATE_FORM_3／4保留低byte加一及兩個byte寫入，不推定原作者宣告或玩法語意 |
| bit7地址計算完整C匹配 | [C來源](../../tools/fd2_matching_game_bit_address.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_bit_address、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_bit_address_matches | 13512完整36 bytes匹配；BIT_FORM_4先乘5再乘16，在4s／5s重現原始bit7寫入，不推定作者回傳宣告或玩法語意 |
| 物品欄分段倍率完整C比較 | [C來源](../../tools/fd2_matching_game_slot_scale.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_slot_scale | 保留1B722完整46-byte目標；以5乘16計算80-byte步距，兩種C指標表示，未匹配不提高覆蓋 |
| 查詢失敗尾端完整C匹配 | [C來源](../../tools/fd2_matching_game_query_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_query_layout、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_query_layout_matches | 24B14／24BDE／33499完整57／64／64 bytes匹配，依原始jge排列失敗返回尾端；各函式語意分級分別保持 |
| 記錄讀取與返回路徑完整C匹配 | [C來源](../../tools/fd2_matching_game_record_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_record_flow、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_record_flow_matches | 12C60／1DEBE完整138／154 bytes匹配，保留全域寫入、讀取及返回邊；1F183負例不提高覆蓋或用途 |
| 位置與呈現流程完整C匹配 | [C來源](../../tools/fd2_matching_game_presentation_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_presentation_flow、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_presentation_flow_matches | 35D60完整250 bytes匹配，保留byte計數器、呼叫順序與返回路徑；1F04A／16559負例不提升覆蓋或時序語意 |
| 查詢與地圖共同尾端完整C匹配 | [C來源](../../tools/fd2_matching_game_map_group.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_map_group、[共同尾端與include回歸](../../tools/test_fd2_matching_map_group.py) | 12C60與12CEA完整283 bytes匹配，compiler直接生成12D48到12CE6返回邊；新增只計145 bytes，REC.C來源與時間逐項綁定 |
| 地圖座標轉發完整C匹配 | [C來源](../../tools/fd2_matching_game_map_extended.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_map_extended、[三入口與include回歸](../../tools/test_fd2_matching_map_group.py)的--extended | 12C60／12CEA／12D7B完整332 bytes與三入口匹配；新增只計49 bytes，MAP.C及REC.C逐項綁定 |
| 數字減算共同尾端完整C匹配 | [C來源](../../tools/fd2_matching_game_digit_decrement_group.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_digit_decrement_group、[共同清理尾端與include回歸](../../tools/test_fd2_matching_digit_group.py) | DOWN_FORM_2的2D3FF／2D516完整545 bytes匹配，只新增266 bytes；60-byte局部資料及共同清理尾端保持 |
| 數字逐列繪製完整C匹配 | [C來源](../../tools/fd2_matching_game_digit_draw_group.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_digit_draw_group、[三入口與include回歸](../../tools/test_fd2_matching_digit_group.py)的--draw | 2D3FF／2D516／2D620完整618 bytes與三入口匹配，只新增73 bytes；兩份include綁定，原作者宣告與資產語意仍未知 |
| 同包C++前端的C語法來源比較 | [輸入準備工具](../../tools/fd2_matching_prepare_tools.py)與[匹配驅動器](../../tools/fd2_matching_game_restore.py)的--compiler-frontend cpp | 只支援已鎖版10.0a的WPP386；C語法來源經固定extern C包裝，逐筆保留實際前端、組件及包裝SHA，不推定原作語言 |
| C++前端的來源包裝守衛 | [真實物件回歸](../../tools/test_fd2_matching_cpp.py)、[全檔組合器](../../tools/fd2_matching_bootstrap.py) | 缺檔、內容、時間、雜湊、前端、組件及未鎖版版本在輸出前拒收；已匹配區間保留實際前端與固定C包裝，不由全域標題猜版本 |
| 整備畫面轉換完整C負例 | [C來源](../../tools/fd2_matching_game_screen_transition.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_screen_transition、[主收據](../data/ida/fd2_matching_full_20261008.json)的game_screen_transition_attempt | 2D669保留16-byte表、64000-byte工作緩衝與有號除法；九份候選雙輪及objcopy核對通過，完整340-byte區間仍未匹配 |
| 整備畫面轉換C布局比較 | [C來源](../../tools/fd2_matching_game_screen_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_screen_layout | 核對2D669完整區間、重用迴圈變數及兩個呼叫分支；未匹配不增加覆蓋，舊負例來源保持 |
| 整備選單BIOS讀取C布局比較 | [C來源](../../tools/fd2_matching_game_menu_bios_layout.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_menu_bios_layout | 核對2D85F完整區間、局部字寬度、輸入與原始呼叫；未匹配不增加覆蓋，不新增硬體時序聲明 |
| 完整函式暫存器文字對應診斷 | [診斷工具](../../tools/fd2_matching_register_diagnostic.py)、[真實負例與拒收回歸](../../tools/test_fd2_matching_register_diagnostic.py) | 綁定原始檔、IDA與連結收據，核對全部指令邊界及暫存器對應；診斷不取代逐byte判定，不證明ABI或行為等價 |
| 物品選擇與交易完整C匹配 | [C來源](../../tools/fd2_matching_game_item_transaction.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_item_transaction、[初次檢查與來源回歸](../../tools/test_fd2_matching_item_transaction.py) | 2F642完整577 bytes匹配；Watcom 9.5的3s預設策略由索引互斥或清零保留初次比較，原作者宣告與語意分級保持 |
| 面板、狀態、FIGANI及物品運算元C比較 | [C來源](../../tools/fd2_matching_game_operand_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_operand_flow、[四函式真實負例回歸](../../tools/test_fd2_matching_operand_flow.py) | 核對17EEF／22AF6／2B9A1／1B722完整592 bytes、運算元與入口宣告；未匹配不增加覆蓋，文字對應不證明ABI或行為等價 |
| 人工智慧點位與執行期清零完整C匹配 | [C來源](../../tools/fd2_matching_game_ai_point_flow.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_ai_point_flow、[堆疊寫入與字寬度回歸](../../tools/test_fd2_matching_ai_point_flow.py) | 1598A完整493 bytes及35BBA完整56 bytes匹配，保留88-byte區域資料布局及16-bit清零；獨立暫存值與限定寫入只作相容產碼表示，作者宣告未知 |
| 隊伍／面板負例與ESI輸入完整C匹配 | [C來源](../../tools/fd2_matching_game_class_stack.c)、[驅動器](../../tools/fd2_matching_game_restore.py)的game_class_stack、[先讀後寫及來源回歸](../../tools/test_fd2_matching_input_esi.py) | 12DAC完整140 bytes由明示ESI輸入及暫存器宣告匹配，初值來源仍未知；31385／2DF6B及非匹配模型保持負例，不增加覆蓋 |
| 本機歷史Watcom DOS輸入核對 | [準備工具](../../tools/fd2_matching_prepare_legacy.py)、[版本驅動器](../../tools/fd2_matching_game_restore.py) | 9.01／9.5組件按固定SHA準備，原廠來源唯讀、本機輸出不入Git；9.01由--compiler-version 9.01與/wc901使用 |
| 既有C的9.5版本初輪比較 | [主收據](../data/ida/fd2_matching_full_20261008.json)的version_sweep_95_attempts與game_loop_digit_95_attempt、[版本驅動器](../../tools/fd2_matching_game_restore.py) | 12個既有函式108份候選及數字迴圈九份候選皆未完整匹配，117份獨立核對但未重建兩輪，不計入雙輪矩陣 |
| 使用者授權子代理的匹配審查 | [主收據](../data/ida/fd2_matching_full_20261008.json)的`parallel_review`、[複製來源](../../tools/fd2_matching_game_copy.c) | 子代理只產生有界候選，主代理審查原始證據並重跑整合；未匹配來源不增加覆蓋 |
| Watcom 9.5 同來源版本比較 | [驅動器](../../tools/fd2_matching_game_restore.py)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`compiler_95_inputs`及`compiler_95_comparisons` | `--compiler-version 9.5`預設唯讀`/wc95`，組件逐一驗SHA；所列七函式的63份候選均未匹配，不能辨識原作精確版本 |
| 80-byte 記錄型別的未匹配布局候選 | [C 候選](../../tools/fd2_matching_record_layout.c)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`record_layout_attempt` | 27份候選全部未匹配；原作者型別保持未知，不增加覆蓋 |
| 物品欄結構與堆疊慣例的未匹配候選 | [C 候選](../../tools/fd2_matching_inventory_watstack.c)、[主收據](../data/ida/fd2_matching_full_20261008.json)的`inventory_watstack_attempt` | 八份候選完整區間皆未匹配；結構欄位只供導航，不增加覆蓋 |
| 歷史錯誤形成與勘誤 | [`SESSION-HANDOFF`](SESSION-HANDOFF-2026-07-06.md)、[`99`](99-reflections-log.md) | 現況矩陣 |

---

- [HD1第117／118／119／120組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-adult-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_adult_faces_followup_20261101。
- [HD1第123／124／126／134組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-pale-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_pale_faces_followup_20261101。
- [HD1第96／97／98／102組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-guard-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_guard_faces_followup_20261101。
- [HD1第66／74／75組原圖三拍例外](61-modern-theme-runtime-spec.md)：[來源稽核與使用者決定](../data/fd2-hd1-static-source-audit.json)、[配方](../../remake/assets/themes/modern/hd1-final-static-refresh.recipe.json)。
- [HD1第116／122／135組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-final-known-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_final_known_faces_followup_20261101。
- [HD1第90／92／112／113／114／115組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-late-masked-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_late_masked_faces_followup_20261101。
- [HD1第103／108／109／110組個別面容](61-modern-theme-runtime-spec.md)：[配方與完整提示詞](../../remake/assets/themes/modern/hd1-horned-faces-refresh.recipe.json)，接線與證據依58及主收據hd1_horned_faces_followup_20261101。
- [HD1第99／100／101／107組面容與獨立控制現況](61-modern-theme-runtime-spec.md)：[配方及提示詞](../../remake/assets/themes/modern/hd1-shadow-faces-refresh.recipe.json)，正式接線與證據以58及HD主收據hd1_shadow_faces_followup_20261101為準。

## §A 問題 → 查哪份文件(路由表)

### 過場 / 開場動畫 / 劇情演出(近期主線)
| 我想知道… | 查 |
|---|---|
| 第一章**開場**逐幕時間軸(王座廳→草地→密林→行軍→海島)、remake 差異 | **`46`**(影片觀測時間軸；畫面／順序 oracle，不取代 handler E0) |
| 開場 handler `0x3231b` **完整指令序列**(每 beat 的 call+參數+語意) | **`47`**(§3/§7 逐 beat 全轉錄) |
| START→開場→第一關第一回合**逐項 RE 來源對照**(禁推測驗收表:哪些✅可寫/⚠須換/❓待RE) | **`53`** |
| 過場**原語**(pan/走位/對白/演出/spawn/入隊/step家族)怎麼運作、位址 | **`50`**(過場機制唯一主檔;原始逐beat轉錄見`47`) |
| 「兩套腳本系統」——開場 cutscene vs 戰鬥中事件對話,界線在哪 | **`52`** §0(**先讀這個再碰過場**) |
| 某關**玩家可見事件候選**(第幾回合/增援/加入/勝敗) | **青衫攻略 `references/text/fd2-walkthrough-index.md`**(E3 authored reference)+ 全文 `references/text/fd2.md`；忠實 chNN 仍須 handler/FDFIELD/DOSBox 證據 |
| 某句對白**第幾回合/什麼事件**觸發(哈諾/海盜頭目/海防隊) | 青衫索引(時機)+ **`ch01.json` events**(Fable5 RE 範本)+ `26` + `battle_events.json` + `52` §1.2 |
| 草地幕走位逐幀量測(原始數據) | `55`(機制見 **`50` §1.1**) |
| 單位倒下時的死亡效果（掉落、金錢、全域事件、死亡台詞）、狀態致死無分派，以及升級上限、30 級歸零 | **`110`**（轉寫 `remake/assets/data/native_death_events.json`；狀態 phase 主證據 `fd2_status_death_ida.txt`） |
| 重製端從標題 START 走到第一關後的城鎮,逐項對原版證據(序章對白、第 1 回合單位、戰場事件、戰後、進城) | **`109`**(收據 `docs/data/ui-traces/title-to-town-ch01-e1.json`) |
| 索爾四人**怎麼進戰場**(進場動畫/站位) | `52` §1.1 + `46` §4(⚠ 進場動畫細節待 dosbox 定稿) |
| acting 機制(正常 frame 逐格移動；特殊 frame 原地姿態) | **`50` §1.2**(`54` 僅存 dosbox 實測原始記錄) |
| 「走位」機制(step家族4方向+路徑走位0x13488)、單位欄位 +0/+1/+3/+4、面向規則 | **`50` §1.1** |
| remake 過場**引擎**(BeatRunner / cutscene 節點 / beats DSL)怎麼設計 | **`50`**(§2 DSL,§3 全33關管線) |
| **某一幕的原始資料×解讀**(handler beat 反組譯 + acting hex+解碼 + roster + campaign 對映 + 可疑點,供人工覆核) | `scene-decode/ch1-throne.md`(皇宮)、`scene-decode/ch1-meadow.md`(草地);每幕一份 |
| 全 33 關過場 beats(機器可讀) | `docs/data/chapter_beats/chNN_{pre,post}.json` |
| 開機/標題/主選單/劇情自動過場流程(反組譯) | `23` + `39`(ANI.DAT AFM 開場)；`sub_1F894` 捲動／AFM 交錯的 canonical IDA 主證據見 [`fd2_title_scroll_schedule_ida.txt`](../data/ida/fd2_title_scroll_schedule_ida.txt) |

### 角色 / 單位 / 數值
| 我想知道… | 查 |
|---|---|
| portrait/char id → **角色名** | **`49`** + `docs/data/portrait_names.json`(證據分級) |
| 說話者 id 兩種定址(-17/-18 全域 vs -19/-20 場景) | `40` |
| 職業名顯示錯位(海盜→劍士 bug) | `45` |
| **武器/攻擊範圍/物品數值**(靜態表,不需 debugger) | `32` + `02` + `03`(青衫+反組譯) |
| **法術**(id→特效、效果、面板) | `37` + `02` + `13`(Get_EasyMagic) |
| 戰鬥公式(命中/暴擊/傷害/**成長**) | `02` §4 + `27` + `internal/battle/growth.go` |
| 敵/NPC **AI** 決策 | `11`（`0x13A9F/0x14EF0/0x15B77` raw boundaries；完整 runtime 仍 fail-closed） |
| 全 30 關**目標/勝敗/加入條件** | `28` + `docs/data/battle_events.json` |
| 逐關戰鬥事件 handler 細節 | `25`(機制)+ `26`(逐關)+ `battle_events.json` |
| 地圖單位 sprite(FDICON Q版小人/待機動畫) | `31` |

### 資產格式(RE 完成度高)
| 我想知道… | 查 |
|---|---|
| `.DAT` 容器 / 圖像 / 調色盤 / 地形格式 | `01` |
| 圖像 RLE 壓縮 | `05` |
| 動畫(FIGANI/AFM)格式 | `06` + `39`(ANI.DAT) |
| 全螢幕戰鬥演出繪圖 | `35` |
| 文本 / 自製字型 / 控制碼 | `08` + `09` + `14` |
| 音樂 XMIDI / 播放換曲 / 音色(SoundFont/MT-32) | `07` + `12` + `16` |
| 音效 SFX 資料 | `36` + `docs/data/battle_sfx_map.json` |
| EXE 資料表 offset / 核心結構 | `03` |

### remake(Go/Ebiten)
| 我想知道… | 查 |
|---|---|
| 重製架構／建置／驗證入口 | [`docs/ENGINEERING.md`](../ENGINEERING.md) + `56` + `41` |
| 字型現代化(UTF-8/TTF) | `18` |
| 劇本/事件系統設計(節點圖/可擴展 DSL) | `19` + `29` |
| **試玩落差清單**（結束回合／武器射程／法術／狀態欄／對話框） | **`51`**（玩家實測快照）+ `44` + `57`（現況） |
| 打包(AppImage/Win/macOS) | `41` |
| 編輯器設計 | `38` |
| 目前可交付範圍與限制 | [`REMAKE-STATUS.md`](../REMAKE-STATUS.md) + `58` |

### 工具 / 方法
| 我想做… | 查 |
|---|---|
| **dosbox-x debugger**(建置/BP trace/dump/BPLM 判死) | **`48`** |
| 原版 dosgolem 對拍、直接 Docker 入口與出處收據 | [96 對拍工具鏈](96-parity-toolchain-20260909.md)，入口 [dosgolem_oracle_container.sh](../../tools/dosgolem_oracle_container.sh) |
| Call-graph 反組譯方法紀錄 | `24` |
| Watcom `push N; call helper` stack check／probe/runtime 辨識 | [`59`](59-watcom-stack-runtime-patterns.md) |
| 原作 compiler／linker／DOS extender／Miles AIL／AFM 工具鏈指紋 | [`04`](04-original-toolchain.md)、[`0x3EEDA` AIL 證據](../data/ida/fd2_ail_background_3eeda_ida.txt) |
| 當年開發工具考證 | `04` |
| 「1995 年怎麼做這遊戲」總覽 | `15` |

### 專案管理
| | 查 |
|---|---|
| 整體 RE／資料／執行期／E2 覆蓋與「是否重做」 | **`58`**（唯一現況矩陣） |
| 這輪做什麼 / 待辦 | `91`(worklist) |
| 逐輪反思 / 踩雷 | `99`(reflections) |
| 工程入口／有效計畫 | [`docs/ENGINEERING.md`](../ENGINEERING.md) + `91` 檔首 |

---

## §B 完整文件清單(依編號)

`01`容器/資產 · `02`遊戲數值(青衫) · `03`EXE表/結構 · `04`開發工具考證 · `05`圖像RLE · `06`動畫AFM ·
`07`XMIDI · `08`文本/字型 · `09`劇情/對話 · `10`sprite著色/狀態 · `11`AI · `12`音樂播放/場景 ·
`13`戰場選單 · `14`文本控制碼 · `15`1995怎麼做(總覽) · `16`音色合成 · `17`擴充可行性 · `18`字型現代化 ·
`19`劇本系統設計 · `23`開機/標題/過場流程 ·
`24`callgraph紀錄 · `25`戰場事件系統 · `26`逐關事件handler · `27`戰鬥規則+驗證清單 · `28`全30關目標 ·
`29`可擴展事件系統 · `31`FDICON地圖sprite · `32`物品/戰鬥數值 · `35`戰鬥演出繪圖 ·
`36`SFX · `37`法術特效對映 · `38`編輯器設計 · `39`ANI.DAT AFM · `40`說話者→頭像查表 · `41`打包 ·
`44`第一章對照 · `45`職業名錯位 · `46`第一章開場時間軸 · `47`序章handler全轉錄 ·
`48`dosbox-x debugger · `49`char id→角色名 · `50`**過場機制總表(唯一主檔)** · `51`試玩落差R2 · `52`戰場分鏡+兩套系統 · `53`START→ch1回合1 RE來源表 · `54`acting實測原始記錄(機制見`50`) · `55`草地走位量測 ·
`56` FD2 remake SDD（UI／campaign／證據 gate） · `57` UI evidence matrix · `58` FD2.EXE RE／remake 覆蓋矩陣 · `91`worklist（現況；歷史在 `91-worklist-history`） · `99`反思

`100`對話視窗 · `101`回合橫幅（呈現） · `102`戰果訊息 · `103`戰鬥台座 z 序 · `104`回歸基線審查 · `105`回合橫幅（節奏、字樣與版面） · `106`物理攻擊：結算鏈、反擊條件與傷害公式 · `107`六個暫時狀態的語意 · `108`地形移動成本表與移動確認游標 · `109`標題 START 到羅德鎮的整段對照 · `110`死亡效果與升級上限

（缺號 20／21／22／30／42／90 是 2026-08-27 刪除的早期規劃／落差快照；
其內容已被現行入口取代且沒有獨有原始證據，原文仍保留於 Git 歷史。缺號
33／34／43 則是曾用後併入他篇或未建。）

---

## §C 機器可讀資料 + 本機 dump(別忘了用!)

**入庫(`docs/data/`,可公開整理)**:
- `chapter_beats/chNN_{pre,post}.json`(+`_stats.json`)— 全 33 關過場 beats(系統 A),`50` 產出
- `battle_events.json` — 全 30 關戰鬥事件(系統 B),`26` 產出
- `portrait_names.json` — char id→角色名(證據分級),`49`
- `turn_events.json` / `event_id_groups.json` / `shops.json` / `battle_sfx_map.json` — 事件/商店/音效
- `glyph_map.json` / `unicode_to_glyph.json` — 字型對照
- `exe_tables/` — EXE dump 出的數值表
- `campaign_sample.json` — 節點圖範例

**本機 dump(`extracted/`,gitignore,版權物,不上 GitHub)**:
- **舊 `acting_decoded_throne.txt`** — 其 `0x207718`／高 ID 74 筆／id−48 結論已確認為錯 context dump，
  僅保留考古用途，不能供 remake 使用。正確來源是 EXE 106-entry direct-ID bank，可由
  `tools/export_acting_resources.py` 決定性重建（詳見 `47`、`48`、`50`）。
- `dosbox_dump/out/*.bin` — 單位陣列槽 dump、acting 資源原始 bytes、鏡頭/單位數快照(`47`/`48` 實測證據)
- `extracted/maps/` `extracted/images/` `extracted/story/` 等 — 解出的地圖/圖/劇情文本(玩家自備原版跑 tools 解)

---

## §D 還原 chNN.json 的工作流(核心目標)

remake 每關的劇本檔 `remake/assets/scenarios/chNN.json` = **事件骨架 + 對白文字**兩者合成:

1. **事件候選骨架**(玩家觀測到何時發生什麼)← **青衫攻略**
   (`references/text/fd2-walkthrough-index.md`,E3 authored reference)+
   `battle_events.json`(只保存部分勝敗 handler metadata，不含完整動作／postbattle)；
   兩者都不能單獨解除逐章 evidence gate。
2. **對白文字**← FDTXT 轉錄(`extracted/story/`,全 1533 句)。
3. **資料結構示例**:`ch01.json` 可示範現有 events/trigger/when/do 與 dialogue
   schema，但不是其餘章的語意 oracle；ch02~30 必須各自轉錄 pre/battle/post
   handler、FDFIELD、town/preparation 與 persistence 邊界。系統 A(開場過場)
   進 cutscene 節點；系統 B(戰鬥中事件)進 scenario events(doc52)。

## 標註慣例
- **[已驗證]** 原版實檔/反組譯/dosbox 交叉確認 · **[假設]** 待後輪確認/推翻 · **[攻略]** 青衫玩家觀測(實作以反組譯為準)

## 原始素材(不入 git,不散布)
- 遊戲本體 `org_game/炎龍騎士團/FLAME2/` · 攻略鏡像 `references/`(E3 authored reference) · 原版錄影 `video/`(E2/E3 visual oracle，依捕捉 provenance 分級)


## 2026-10-01 JOIN 戰後尾格有限證據入口

[58 分層現況](58-fd2-exe-re-coverage.md) →
[IDA／FDFIELD寫入與複製證據](../data/ida/fd2_join_copyback_20261001.json)、
[九項驗收收據](../data/fd2_join_copyback_verification_20261001.json)及
[原版受版控控制計畫](../data/parity-plans/ch02-join-copyback.jsonl)。
工具、規格、正式與建槽回歸入口集中58；既有JOIN殘值歷史收據保留。


#53 取寶提示底圖：[58蒐證入口](58-fd2-exe-re-coverage.md) →
[開框VGA與行動caller](../data/ida/fd2_treasure_background_20261001.json)；
原版控制計畫沿用 ch12-sample.jsonl，規格狀態與限制由56／58承載。


#52 地圖tile27殘差定位勘誤：[58入口](58-fd2-exe-re-coverage.md) →
[17點座標與既有raw／LUT指令契約](../data/ida/fd2_terrain_mode3_review_20261001.json)。
[正常操作前綴唯讀探針](../data/parity-plans/ch12-terrain-mode3-probe.jsonl)。
[正常 LOAD 的工作緩衝交接診斷](../../remake/cmd/fd2/native_terrain_work_handoff_test.go)。
原版底色寫入來源仍未知，不重開已閉合的解碼器。

第十三章正常LOAD：[58入口](58-fd2-exe-re-coverage.md) → [有限收據](../data/parity-slots/ch13-load-validation.json)；
manifest、控制計畫與slot-ready現況統一由[戰役台帳](../data/parity-campaign-progress.json)連結。

#58 第十三章原生交接與#59完整函式chunks：[58入口](58-fd2-exe-re-coverage.md) →
[IDA與59筆原版起手對照](../data/ida/fd2_ch13_handoff_20261001.json)。

第十三章診斷收據：[58目前阻塞](58-fd2-exe-re-coverage.md) →
[有界預檢，整章未通過](../data/ui-traces/parity-ch13-preflight.json)；#60／#61分別追畫面與結果判定。

#60 色盤表與對拍相位：[58入口](58-fd2-exe-re-coverage.md) →
[IDA原始93-byte表及consumer](../data/ida/fd2_palette_cycle_table_20261001.json)；規格見56末節。


#61 第十三章結果條件與 #62 匯出器勘誤：[58入口](58-fd2-exe-re-coverage.md) →
[IDA直接分支、完整chunks與原版raw狀態](../data/ida/fd2_ch13_result_conditions_20261001.json)。
正式接線與敗北／戰後對拍狀態仍由58及#61承載。

#62來源工具回歸：`tools/test_event_handler_dump.py` 與
`tools/test_extract_event_id_groups.py`；固定原版與主證據、執行命令見56／58。

#61有限敗北重生：[58現況](58-fd2-exe-re-coverage.md) →
[第十三章正常輸入控制計畫](../data/parity-plans/ch13-defeat.jsonl)。

#61逐條原生結果：[56 READY契約](56-fd2-remake-sdd.md) →
`remake/internal/battle/native_result.go`、`remake/cmd/fd2/native_chapter_result.go`；
對應測試native_result_test.go／native_chapter_result_test.go，有限敗北收據仍由58索引。
- 第十三章有限敗北同槽收據：[ch13-defeat-return-title.json](../data/ui-traces/ch13-defeat-return-title.json)，依原版固定呼叫錨點比較兩張提示，保存亂數控制與存檔限制；不代表整章通關。
- 第十三章保護友軍與第九回合抽樣計畫：[ch13-protect-sample.jsonl](../data/parity-plans/ch13-protect-sample.jsonl)，保持114建構槽、seed4與正常章內操作；完整驗收狀態見58與#61。
- 第十三章東側護援計畫：[ch13-east-guard-sample.jsonl](../data/parity-plans/ch13-east-guard-sample.jsonl)，以正常鍵盤提早派 slot3／14 向東；同槽、亂數與驗收限制維持 #61，結果由58記錄。
- 第十三章戰後秘密商店 #67：[合法酒店存檔重載計畫](../data/parity-plans/ch13-secret-shop-reload.jsonl)，只驗證第十四章城鎮 selection2／Shift+F3；結果與完整章限制由58及第十三章結果條件證據保存。
- 第十三章整章 r3 [四項診斷](../data/ui-traces/parity-ch13-r3.json)：行為、交易與258張畫面通過，秘密商店錯誤按鍵使節點驗收失敗；[秘密商店有界重載收據](../data/ui-traces/ch13-secret-shop-reload.json)驗證修正後的輸入，兩份收據不拼接成整章完成。
- 第十三章修正後完整計畫的[整章收據](../data/ui-traces/parity-ch13.json)由同一建構槽與完整原版／重製重播產生；驗收狀態及111／114限制統一見58與戰役台帳。
- 原版掃描末名自動換手缺陷 #65：[有界回合計畫](../data/parity-plans/ch13-auto-end-boundary.jsonl)與[驗證收據](../data/fd2_oracle_sweep_auto_end_20261002.json)，只驗證新回合不被多送 END，完整章現況見58。
- 原版麻痺單位選取缺陷 #66：[原始選取判準與工具回歸](../data/fd2_oracle_paralyzed_selection_20261002.json)，保存第八回合角色狀態面板與 raw 閘門；完整章仍由 #61 驗收。
- 戰後測試入口勘誤 #64：[八條測試與分支驗證](../data/fd2_post_fixture_verification_20261001.json)，保存正確素材、前置狀態與實際非略過結果；證據範圍見58。

- 第十四章 #69：[建構槽清冊](../data/parity-slots/ch14-manifest.json)與[正常LOAD有界預檢計畫](../data/parity-plans/ch14-preflight.jsonl)；固定政策依111／114，整章現況由58與戰役台帳承載。
- 第十四章有界預檢[診斷收據](../data/ui-traces/parity-ch14-preflight.json)：原版已進場，重製起手HUD缺少輸入；整章尚未通過，後續修正與驗收由#69追蹤。
- 第十四章起手缺陷 #70：[IDA章別入口與同槽原版狀態](../data/ida/fd2_ch14_startup_20261002.json)，共用constructor／HUD沿用已閉合證據；規格與分層現況見56／58。
- 第十四章 #69 的[整章抽樣計畫](../data/parity-plans/ch14-sample.jsonl)：三回合正常抽樣後依111清敵，戰後完整節點驗收；正式收據尚未產生，現況見58。
- 第十四章 #70 [同槽原生起手收據](../data/ui-traces/ch14-native-startup.json)：三張完整畫面0px，僅有限RUNTIME-E1，整章仍由#69驗收；原始失敗預檢收據保留。
- 第十四章整章[首次失敗診斷](../data/ui-traces/parity-ch14-r1.json)：原版完整退出，重製在事件10停止並有AI順序差異；正式完成範圍仍由58及#69承載。
- 第十四章事件10 #71：[IDA完整owner／範圍consumer與原版live模式轉移](../data/ida/fd2_ch14_event10_20261002.json)；超過live前沿的處理仍待證據，規格DRAFT，AI較早分岔由#72獨立處理。

- 第十四章AI兩遍差異 #72：[mode8跳過成功收尾的IDA與原版trace](../data/ida/fd2_ch14_mode8_dispatch_20261002.json)；有限READY規格與重開原因見56／58。

- 第十四章戰後排列缺陷 #75：[既有 IDA 主證據追加16筆原表](../data/ida/fd2_ch12_post_persistence_20261001.json)，原始定位與writer保留；正式規格、重開原因與驗收由56／58承載。

- 第十四章修正後[完整四項收據](../data/ui-traces/parity-ch14.json)，保持同槽、固定亂數與111／114限制；完整現況統一見58。

- 第十四章[原版／重製／差異固定抽樣索引](../data/ui-traces/parity-ch14-samples.json)與[總覽一](../figures/parity-ch14-samples-p1.png)、[總覽二](../figures/parity-ch14-samples-p2.png)，按每種動作首點與所有非零差異抽樣，不另提升驗證範圍。

- 第十五章 #76：[建構槽清冊](../data/parity-slots/ch15-manifest.json)與[正常LOAD有界預檢計畫](../data/parity-plans/ch15-preflight.jsonl)，僅起手核對，不宣稱整章完成；現況仍由58與台帳承載。

- 第十五章 #77：[起手原版證據與READY規格](../data/ida/fd2_ch15_startup_20261002.json)，只核對74筆名冊、16格部署與視圖／HUD，整章由 #76 驗收。

- 第十五章 #77：[正常LOAD起手比較收據](../data/ui-traces/ch15-native-startup.json)，三張完整RGB影像差異均為0；整章12張與戰後／存檔門檻仍保留。

- 第十五章 #78：[回合事件13／18／38原始指令與CONFORMED規格](../data/ida/fd2_ch15_turn_events_20261002.json)，沿用全域事件表與既有record_bytes，不以spawn-only代表完整handler。

- 第十五章 #76：[原首次完整計畫（歷史敗北樣本）](../data/parity-plans/ch15-sample.jsonl)，正常鍵盤涵蓋第4／7／9回合後round10清敵，戰後town_ch16買賣／酒店／Alt+F5秘密商店。

- [第十五章 record64 無對白敗北（#79 有限 CONFORMED）](../data/ida/fd2_ch15_result_conditions_20261002.json)：固定雜湊、完整20822原始指令、結果writer／consumer、同槽正常回放至完整標題選單、存檔不變與重生命令；整章成功路徑依正式parity-ch15收據驗收。
- [第十五章正常護援控制計畫（#76／#78，完整四項通過）](../data/parity-plans/ch15-guard.jsonl)：相同槽與亂數政策，記錄2／10先推進護援、保留第4／7／9回合、round10才清敵；原失敗計畫與收據保留。
- [原版預算重跑前綴核對工具](../../tools/verify_oracle_prefix.py)與[拒收測試](../../tools/test_verify_oracle_prefix.py)：比較完整CPU／原始記錄、亂數及控制序列，只排除PNG背景輸出排程；配合章驗證器確認提高預算未變更既有結果。

- [第十五章完整首次失敗診斷（#76／#81）](../data/ui-traces/parity-ch15-r1.json)：原版第六回合敗北、AI首個分岔及61張嚴格整幀比較，四項皆未通過。

- [第十五章離屏狀態到期前置修正（#80）](../data/fd2_ch15_transient_replay_20261002.json)：原失敗checkpoint、正式Draw來源、到期提示測試與19套件回歸；整章仍failed。

- [第十五章 AI 首個分岔診斷計畫](../data/parity-plans/ch15-ai-prefix.jsonl)：GitHub #81，沿整章相同正常輸入只到第五回合；不作整章收據。

- [第十五章敵方承接共享經驗與成長槽](../data/ida/fd2_ch15_ai_growth_20261002.json)：#81，RE-CLOSED／READY；[256槽資料](../data/exe_tables/native_growth_slots.json)與[重生工具](../../tools/extract_native_growth_slots.py)。68列後是相鄰讀取，不是作者表。

- [第十五章成長修正後嚴格診斷（#81／#82）](../data/ui-traces/parity-ch15-r2.json)：297筆AI無分岔、66個行為點通過；seq849色盤與完整章仍未通過，分層現況見58。

- [第十五章色盤寫入中間狀態（#82）](../data/ida/fd2_ch15_palette_writer_20261002.json)：原版EIP／暫存器直接證實phase5→6的四槽進度，有限對拍工具規格READY；現況見58。

- [第十五章AI與嚴格畫面修正後診斷（#81／#82）](../data/ui-traces/parity-ch15-r3.json)：61張畫面與66個行為點通過，完整章節點／交易仍未完成；最新分層由58承載。

- [第十五章完整對拍正式收據（#76／#78）](../data/ui-traces/parity-ch15.json)：第4／7／9回合、416筆AI、戰後城鎮、交易與酒店SAV；依111／114例外列PLAYER-E2，舊失敗與140億預算前綴均可回查。

- [第十五章固定抽樣對照總覽索引](../data/ui-traces/parity-ch15-samples.json)：每種畫面第一點、所有非零差異與回合事件後指定點，完整原版／重製／差異三欄，可回查正式收據與PNG雜湊。

- 第十六章 #83：[建構槽清冊](../data/parity-slots/ch16-manifest.json)與[正常LOAD有界起手預檢](../data/parity-plans/ch16-preflight.jsonl)，只驗名冊／部署／視圖；完整章四項與戰後SAV見正式parity-ch16收據。

- 第十六章 #84：[17人名冊正常選人預檢計畫](../data/parity-plans/ch16-preflight-select.jsonl)，15位可選隊員與固定隊長；原首次計畫停在選人，舊輸入與收據保留，不列產品缺陷。

- [章對拍選人工具規格（#84）](../data/fd2_parity_preparation_selection_20261002.json)：既有IDA固定隊長契約、17人槽正常按鍵與有界起手收據；有限CONFORMED／RUNTIME-E1，完整章已由#83正式收據驗收。

- [第十六章原生起手規格（#85）](../data/ida/fd2_ch16_startup_20261002.json)：335A0跳躍尾段、既有constructor與76筆同槽起手，有限CONFORMED／RUNTIME-E1。
- [城鎮整備caller背景（#86）](../data/ida/fd2_town_preparation_background_20261002.json)：完整原始保存／還原與確認consumer，有限CONFORMED／RUNTIME-E1；[原失敗診斷](../data/ui-traces/parity-ch16-preflight.json)保留。

- [第十六章有限原生起手收據（#84／#85／#86）](../data/ui-traces/ch16-native-startup.json)：五個完整RGB點0px、16人原序與76筆起手；僅RUNTIME-E1，完整章12幀及戰後SAV由#83正式收據另驗。

- [第十六章有限起手總覽索引](../data/ui-traces/ch16-native-startup-samples.json)與[原版／重製／差異總覽](../figures/ch16-native-startup-samples.png)：固定抽樣五個kind首點，僅有限起手RUNTIME-E1，完整章另見#83正式收據。

- [第十六章完整抽樣計畫（#83）](../data/parity-plans/ch16-sample.jsonl)：正常選人、三回合抽樣、第4回合清敵、戰後交易／酒店SAV及城鎮17秘密商店。計畫本身不代表通過，驗收結果見正式parity-ch16收據。

- [第十六章完整首次診斷（#83）](../data/ui-traces/parity-ch16-r1.json)：行為／節點／76張完整RGB通過，酒店SAV全檔不同；整章保持未完成。

- [第十六章未出戰持續槽（#87）](../data/ida/fd2_ch16_unselected_persistence_20261002.json)：沿已閉合11506的raw身分匹配，五欄缺呈現出處的consumer重開及有限CONFORMED規格；原失敗收據保留。

- [第十六章完整對拍收據（#83／#87）](../data/ui-traces/parity-ch16.json)：同槽三回合、戰後18人、買賣／酒店SAV／秘密商店四項通過；依111／114例外列PLAYER-E2，完整Go已通過。

- [第十六章固定抽樣總覽索引](../data/ui-traces/parity-ch16-samples.json)、[總覽一](../figures/parity-ch16-samples-p1.png)與[總覽二](../figures/parity-ch16-samples-p2.png)：每種畫面首點及所有非零差異，完整原版／重製／差異三欄。

- 第十七章 #88：[建構槽清冊](../data/parity-slots/ch17-manifest.json)與[正常選人起手預檢計畫](../data/parity-plans/ch17-preflight-select.jsonl)。目前為待驗輸入，不代表完整章對拍通過。

- [第十七章有限原生起手規格（#89）](../data/ida/fd2_ch17_startup_20261002.json)：sub_335AA、shared text／focus原始指令及53筆同槽起手；完整章仍由#88驗收。

- [第十七章有限起手收據（#89）](../data/ui-traces/ch17-native-startup.json)：五點完整RGB0px、53筆起手；僅RUNTIME-E1，完整章仍#88。另保留[缺HUD首次診斷](../data/ui-traces/parity-ch17-preflight.json)。

- [第十七章有限起手總覽索引](../data/ui-traces/ch17-native-startup-samples.json)與[完整三欄總覽](../figures/ch17-native-startup-samples.png)：五點RUNTIME-E1，無完整章或存檔宣稱。

- [第十七章完整抽樣計畫（#88）](../data/parity-plans/ch17-sample.jsonl)：正常選人、四回合至round5、turn4增援後清敵、戰後交易／酒店SAV與Ctrl+F7。計畫本身不代表整章通過。

- [第十七章原版CPU缺口診斷與修復（#90）](../data/ida/fd2_ch17_oracle_d1_20261002.json)：IDA LE 15C59 bytes d1642408、原版D1退出保留；CPU有限CONFORMED，升級後118點起手及592點失敗前綴全同。原版正常敗北，完整章由#88護援續驗。
- [第十七章正常護援計畫（#88）](../data/parity-plans/ch17-guard.jsonl)：NPC52後撤，南側記錄0／2正常移動掩護；四回合與turn4事件保留，round5才依111清敵，完整章仍待驗。
- [第十七章FIGANI畫布界線consumer（#92）](../data/ida/fd2_ch17_figani_bounds_20261002.json)：FANI51 frame0原始header與640-stride右半畫布最後span；有限CONFORMED，修正合法末列誤拒收，不重新解原版prelude或handler。

- [第十七章調色盤下一筆寫入前停點](../data/ida/fd2_ch17_palette_writer_20261002.json)：#93，有限CONFORMED，只擴充已證實完整triplet窗口的對拍候選。

- [第十七章完整同槽章收據](../data/ui-traces/parity-ch17.json)：#88，98張RGB／酒店SAV四項通過，依111／114例外列PLAYER-E2。
- 第十七章原始診斷：[FIGANI拒收r1](../data/ui-traces/parity-ch17-figani-r1.json)、[writer未承接r3](../data/ui-traces/parity-ch17-writer-r3.json)，保留失敗形成原因；由正式收據取代。
- [第十七章固定抽樣總覽索引](../data/ui-traces/parity-ch17-samples.json)：每種畫面首點及所有非零差異，包含seq1287原始writer停點；[總覽一](../figures/parity-ch17-samples-p1.png)與[總覽二](../figures/parity-ch17-samples-p2.png)。

- 第十八章 #94：[建構槽清冊](../data/parity-slots/ch18-manifest.json)與[正常選人起手預檢](../data/parity-plans/ch18-preflight-select.jsonl)。已由[完整章收據](../data/ui-traces/parity-ch18.json)驗收，現況依58。

- [第十八章有限原生起手規格（#95）](../data/ida/fd2_ch18_startup_20261002.json)：335DA與既有shared tail、53筆原版起手；有限CONFORMED，整章例外驗收另見完整收據。

- [第十八章山景底面規格](../data/ida/fd2_ch18_parallax_backdrop_20261002.json)：#96，FDOTHER16/17 writer／consumer與有限CONFORMED契約；同狀態起手已驗收。

- [第十八章有限起手收據](../data/ui-traces/ch18-native-startup.json)與[五點抽樣來源](../data/ui-traces/ch18-native-startup-samples.json)：#95／#96，正常起手五點完整RGB0px、Go19與第17章98張四項回歸；只列有限RUNTIME-E1，整章仍#94。

- [第十八章正常護援計畫](../data/parity-plans/ch18-guard.jsonl)：#94，八回合含event43／42，round9才清敵；早期計畫的原始拒收保留，現行計畫見r4。

- [第十八章 event43 規格](../data/ida/fd2_ch18_event43_20261002.json)：#97，原始35091與34F37尾段將單位16模式低四位設3；CONFORMED，完整T3與戰後收據已通過。

- [第十八章模式9分派規格](../data/ida/fd2_ch18_mode9_dispatch_20261002.json)：#98，重用13A9F直接branch；有效raw目標先跟隨，不進14EF0；有限CONFORMED，首輪同槽已驗收。

- [第十八章護援r2計畫](../data/parity-plans/ch18-guard-r2.jsonl)：#94，固定同槽seed4與前四輪，只移除後四輪對戰死record2的選取；舊r1收據保留。

- [第十八章四輪有限對拍收據](../data/ui-traces/ch18-turns1-4.json)：#97／#98的正式事件與模式9順序修正；原版該計畫於round5停止；整章已由r4收據驗收。

- [第十八章event42完整規格](../data/ida/fd2_ch18_event42_20261002.json)：#99，3505F先追加group1再播text6，原始shared tail與CONFORMED；正常T8及戰後SAV已驗收。

- [指令傷害的原生職業抗性索引](../data/ida/fd2_command_damage_raw_class_20261002.json)：#100，sub_1C75E 的 target record+0x20 讀取證據與有限CONFORMED修正规格。

- [指令2目標間的演出亂數](../data/ida/fd2_command2_target_rng_20261002.json)：#101，既有六段HP marker的原始consumer與有限CONFORMED規格。

- [第十八章六輪有限收據](../data/ui-traces/ch18-turns1-6.json)：#100／#101，同一原版r2的213筆AI順序與153張RGB；該r2完整章仍拒收，現行r4見完整章收據。

- [第十八章有界後撤計畫r3](../data/parity-plans/ch18-guard-r3.jsonl)：#94，只將我方record0的正常移動目標改為8,10，原版第7輪STOSB停止，未解限制見#102；不修改NPC或HP。

- [工具收尾有限驗收](../data/ui-traces/tooling-closeout-20261003.json)：#91，四項過時 fixture／快照修正及既有 Capstone、Pillow 映像分流，63項通過；不改遊戲規則或證據等級。

- [第十八章原版素材解碼停止與唯讀追蹤](../data/ida/fd2_ch18_oracle_stosb_20261003.json)：#102，固定原版r3的STOSB停止、IDA sub_4E63D與有限重製前綴；目前oracle有限生命週期根因閉合，原生配置器重用未知；同r3仍停止，#102保持開啟。

- [第十八章配置器局部診斷工具](../../tools/fd2_watcom_heap_probe.go)：#102，原始CPU helper的人工free list與自然LE啟動首次配置分開記錄；不取代章oracle。契約與命令登記於[同一主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)。

- [第十八章第7／8輪正常後撤計畫r4](../data/parity-plans/ch18-guard-r4.jsonl)：#94，前六輪保持r3，record8正常鍵盤後撤；不改slot、seed、NPC或原版記憶體契約，完整章已驗收。

- [第十八章增援後戰後槽數契約](../data/ida/fd2_ch18_postbattle_slots_20261003.json)：#103，正常T8的53→75及11506 reader，舊55保留建構E1來源；CONFORMED，完整章通過。

- [第十八章戰後裝備重算契約](../data/ida/fd2_ch18_postbattle_equipment_20261003.json)：#104，115AC→1145A與酒店SAV單欄差異；CONFORMED，完整章及共用同步回歸通過。

- [戰後同步工具回歸與字串位置對照](../data/ui-traces/postbattle-tooling-regression-20261003.json)：#105，六個舊章測試補正式覆蓋；97筆人工處置保持，清冊位置轉移逐項可查。

- [第十八章整章四項收據](../data/ui-traces/parity-ch18.json)：#94／#97／#99／#103／#104，受版控r4正常章r8與Go r3；全檔SAV及正式回歸通過，依111／114列本章PLAYER-E2。

- [第十八章整章總覽來源索引](../data/ui-traces/parity-ch18-samples.json)：完整RGB抽樣及全部非零差異來源；圖面留本機，不新增公開原版素材。

- [第十九章建構槽清冊](../data/parity-slots/ch19-manifest.json)與[正常啟動計畫](../data/parity-plans/ch19-startup.jsonl)：固定111／114政策；前15人缺凱拉斯，拒收前綴保留。
- [第十九章初始整章抽樣計畫](../data/parity-plans/ch19-sample.jsonl)：缺identity16的早期拒收診斷，沒有完成戰鬥。
- [第十九章錯選identity7的計畫r2](../data/parity-plans/ch19-sample-r2.jsonl)：誤讀名字的拒收診斷，正式必出者是identity16凱拉斯。
- [第十九章正確選人計畫r3](../data/parity-plans/ch19-sample-r3.jsonl)：納入identity16，第二回合record2自然陣亡，後續計畫停止。
- [第十九章正式整章計畫r4](../data/parity-plans/ch19-sample-r4.jsonl)：保留前兩輪，後三輪正常END；T6先清敵一次，再以END執行事件46。舊第二行註解失效，實際順序見正式收據。
- [第十九章T6事件46完整契約](../data/ida/fd2_ch19_turn_event46_20261003.json)：#107，有限CONFORMED，文字1與永久JOIN27。
- [第十九章凱拉斯必出限制](../data/ida/fd2_ch19_required_character_20261003.json)：#108，identity16、原生訊息與返回城鎮，有限CONFORMED。
- [第十九章原生起手](../data/ida/fd2_ch19_startup_20261003.json)：#110，64筆、16格部署與HUD，有限CONFORMED。
- [第十九章事件44／45與整備名冊排列](../data/ida/fd2_ch19_modes_and_selection_pack_20261003.json)：#111，T4與持續排列通過；T10限局部E1。
- [第十九章完整四項對拍](../data/ui-traces/parity-ch19.json)、[全部非零差異抽樣索引](../data/ui-traces/parity-ch19-samples.json)與[凱拉斯必出拒收前綴](../data/ui-traces/ch19-required-party-rejection.json)：原版圖面與SAV留本機，分級與限制依58。

- [第二十章正常啟動計畫](../data/parity-plans/ch20-startup.jsonl)與[前章酒店存檔接續清冊](../data/parity-slots/ch20-manifest.json)：[#112](https://github.com/wicanr2/fd2_re/issues/112)，沿用第十九章SAV；準備期清冊，正常選人與整章結果見正式章收據。

- [第二十章原生起手視圖 READY](../data/ida/fd2_ch20_startup_20261003.json)：[#113](https://github.com/wicanr2/fd2_re/issues/113)，原版83筆前沿與HUD；record35位置差異另由#114追查。

- 第二十章初始配置的 writer／consumer 與 READY 規格：[fd2_ch20_initial_placement_20261003.json](../data/ida/fd2_ch20_initial_placement_20261003.json)；Issue #114，沿用已閉合的 LOADCH／0x10C50 證據。

- 第二十章章內／戰後正常鍵盤計畫：[ch20-sample-r1.jsonl](../data/parity-plans/ch20-sample-r1.jsonl)，Issue #112，尚待四項驗收。

- [第二十章有限起手收據](../data/ui-traces/ch20-native-startup.json)：83筆前沿與五點完整RGB，RUNTIME-E1；整章權威仍依58。

- [第二十章短路徑計畫](../data/parity-plans/ch20-sample-r2.jsonl)：沿用r1首回合與固定SAV，一次敵方階段後清敵；r1保留失敗来源，#112。

- [章比較器獨立原版介面契約](../data/fd2-chapter-node-comparison-contract.json)：#117，原版輸入鏈分類、跨時序限制與假通過的拒收條件；入口為 `tools/verify_chapter_parity.py`，在 `fd2-assets-local:20260829-sfx` 執行。 #158 的固定指紋／巢狀頭像返回配對補正亦存於此契約。

- [章比較器原版來源回歸](../data/ui-traces/parity-node-source-regression-20261003.json)：#117，第二十章兩個介面差異拒收、第十九章四項重新通過，以及舊節點欄位的證據限制。

- [原生物理攻擊目標確認 CONFORMED](../data/ida/fd2_player_physical_target_confirmation_20261003.json)：#115，sub_18D8C／sub_115B6保留原始名稱與bytes，補正式確認consumer與重播按鍵邊界。
- [第二十章商店方向鍵訂正計畫r3](../data/parity-plans/ch20-sample-r3.jsonl)：#112／#116，保留r2首回合與同源SAV，酒店選擇0以right到4，再Ctrl+F10；新原版r3及正式章收據已通過。

- [第二十章物理確認有限收據](../data/ui-traces/ch20-physical-target-confirmation.json)：#115，seq593／612完整RGB0px、原版正常取消／待機鍵序、完整Go19套件及第十九章完整回歸。整章未在此驗收。

- [第二十章正式四項對拍](../data/ui-traces/parity-ch20.json)與[全部非零差異抽樣索引](../data/ui-traces/parity-ch20-samples.json)：#112／#115／#116，31張完整RGB、酒店全檔SAV、正常商店鍵序；PLAYER-E2限111／114建構槽例外，現況與未驗範圍見58。

- [第二十一章酒店存檔接續清冊](../data/parity-slots/ch21-manifest.json)與[正常啟動計畫](../data/parity-plans/ch21-startup.jsonl)：[#118](https://github.com/wicanr2/fd2_re/issues/118)，SAV源自第二十章正式收據，不追加強化或治療；有限起手已驗收，整章仍待四項及酒店SAV。

- [第二十一章約拿必出及record1排序CONFORMED規格](../data/ida/fd2_ch21_required_character_20261003.json)：#119，raw chapter20／31C93 push21，沿用既有IDA writer與checker；提示初讀「索爾」已由固定名字索引22訂正。

- [第二十一章合法選入約拿計畫r2](../data/parity-plans/ch21-startup-r2.jsonl)：#118／#119，三次right僅改正常選人，SAV與政策不變；原版合法進場，末點PNG限制由r3補擷取。

- [第二十一章相同合法前綴與擷取等待r3](../data/parity-plans/ch21-startup-r3.jsonl)：#118／#120，原r2最後PNG未落檔；只在battle_start mark之後增加有界空白等待，固定同一SAV與鍵序。

- [第二十一章原生起手主證據與有限CONFORMED](../data/ida/fd2_ch21_startup_20261003.json)：#120，shared runtime0 focus、正常75筆及視圖／HUD；原版raw gate B精確值保留限制，五點完整RGB皆0px。

- [第二十一章有限起手及必出拒收收據](../data/ui-traces/ch21-native-startup.json)：#119／#120，75筆前沿、72筆active快照、五點完整RGB0px；缺約拿返回城鎮的五點畫面另列，拒收前綴節點判準仍有缺項，不提升整章。

- [第二十一章章內／天空之鑰與城鎮抽樣計畫](../data/parity-plans/ch21-sample-r1.jsonl)：#118，同源SAV與合法前綴，正常一個敵方階段後清敵一次；戰後使用實際道具分支，正式四項與全檔SAV通過。

- [第二十一章戰後JOIN資料來源有限CONFORMED](../data/ida/fd2_ch21_post_join_materialization_20261003.json)：#121，已閉合24312／2431C來源補到兩臂；修正缺少持續record的販售拒收，同收據四項／SAV通過。

- [第二十一章戰後固定配置表有限CONFORMED訂正](../data/ida/fd2_ch21_post_layout_tables_20261003.json)：#122，IDA與固定EXE75-byte三表一致，X起點21；保留舊證據並說明取代範圍，整檔SAV通過。

- [第二十一章正式四項對拍](../data/ui-traces/parity-ch21.json)與[全部非零抽樣索引](../data/ui-traces/parity-ch21-samples.json)：#118／#121／#122，30張完整RGB、酒店全檔SAV及原版不足臂；PLAYER-E2限111／114例外，現況與限制見58。

- [第二十二章接續清冊](../data/parity-slots/ch22-manifest.json)與[首15候選拒收計畫](../data/parity-plans/ch22-startup-r1.jsonl)：#123，同源第二十一章正式SAV，不追加強化或治療；原r1拒收保留，合法起手另見r2有限收據，後續記錄邊界已由正式第二十二章收據驗收。

- [第二十二章必出希爾法與持續record排序有限CONFORMED](../data/ida/fd2_ch22_required_character_20261003.json)：#124，raw21兩個caller均push24，固定名字索引25；沿用已閉合checker／321C8，合法起手五點完整RGB0px。

- [第二十二章合法選入希爾法起手計畫](../data/parity-plans/ch22-startup-r2.jsonl)：#124，鍵序依同源SAV解碼身份定位，原版及重製有限起手五點完整RGB0px。

- [第二十二章原生起手有限CONFORMED](../data/ida/fd2_ch22_startup_20261003.json)：#126，3367E新caller與shared runtime0 focus，66筆／camera16,27；raw HUD B精確值保留限制。

- [第二十二章正常起手與必出拒收有限收據](../data/ui-traces/ch22-native-startup.json)：#124／#126，66筆前沿、63筆active快照；合法與拒收各五點完整RGB0px，此起手最高RUNTIME-E1，整章另見正式收據；#125保存局部E1已由四槽收據驗收。

- [非城鎮記錄提示探查清冊](../data/parity-slots/preparation-record-probe-manifest.json)與[正常鍵盤計畫](../data/parity-plans/preparation-record-probe-r1.jsonl)：#125，獨立建構槽只探保存UI與DOS writer，最高局部E1，不代替第二十二章同源整章路徑。

- [非城鎮記錄提示保存後Escape計畫](../data/parity-plans/preparation-record-probe-r2.jsonl)：#125，原版已證成功保存後留四槽列表；r2只改最後退出鍵，歷史待驗狀態由r3正常選人收據取代。

整備記錄四槽保存主證據與 READY 規格：[fd2_preparation_record_save_20261003.json](../data/ida/fd2_preparation_record_save_20261003.json)。保留原始名稱、IDA LE 位址與bytes；建構raw22槽probe只算E1。

#125／#127 可重跑保存計畫：[preparation-record-save-r3.jsonl](../data/parity-plans/preparation-record-save-r3.jsonl)。同一建構槽，正式driver正常YES／保存／ESC；局部四項、四張完整RGB0px及全檔SAV已驗收，最高RUNTIME-E1。

### 2026-10-03 非城鎮整備四槽保存（#125／#127）

[主規格](../data/ida/fd2_preparation_record_save_20261003.json)與[有限收據](../data/ui-traces/preparation-record-save.json)限局部RUNTIME-E1列CONFORMED。2CC76問題YES→2CCBB／3009C四槽；Enter寫完整SAV後保留列表，ESC才到31A2E零勾選選人。重製已補上正式owner，NO不保存；素材／來源或寫入失敗即停止。

四個完整RGB皆0px，22987 bytes SAV兩側SHA-256相同。原版成功寫入22528+459 bytes，內容相同也屬合法覆寫。driver、replay及比較器新增preparation_save；缺planned save、錯owner、無成功寫入均拒收，沒有跨時序畫面豁免。相關三套件與第二十一章30畫面／全檔SAV回歸通過。建構raw22槽不代表第二十二章戰後可達；#123仍開啟，整章數以正式台帳為準。

- [第二十二章整章抽樣計畫r1](../data/parity-plans/ch22-sample-r1.jsonl)：#123，同源SAV、正常城鎮交易／酒店保存、T3／5／7增援與T7清敵一次，非城鎮記錄保存；r1為第五回合敗北診斷，未到第七回合；正式通過來源為r2。

- [第二十二章第五回合短路徑計畫r2](../data/parity-plans/ch22-sample-r2.jsonl)：#123，同源SAV及seed4；原r1第五回合敗北，r2在已抽樣T3／T5的玩家游標清敵一次，不刷關、不追加強化或治療，T7不列本收據範圍。

- [第二十二章T5事件50完整有限CONFORMED契約](../data/ida/fd2_ch22_turn_event50_20261003.json)：#129，group2、PAN16,42、8 BIOS tick、JOIN20及文字2九句；正式原版視圖與全檔保存已在章收據驗收。

- [第二十二章原版record欄位有限CONFORMED契約](../data/ida/fd2_ch22_record_fields_20261003.json)：#131，24512原始16-byte布局表與LOADCH 10AB1死亡效果禁用writer；不在SAV或重播猜補。

- [第二十二章正式四項章收據](../data/ui-traces/parity-ch22.json)：#123／#128至132，PLAYER-E2限111／114例外；原975點、42動作、212筆AI零分岔，34張完整RGB、全檔SAV相同。T7與延後PNG限制如實保存。

- [第二十三章接續清冊](../data/parity-slots/ch23-manifest.json)：#133，沿用第22章正式SAV3c7298cd，不追加強化或治療。
- [第二十三章raw22必出／前置有限CONFORMED](../data/ida/fd2_ch23_required_character_20261003.json)：#134，重用已有31CA0／31D12原始條件與checker／writer，未外推整章。
- [第二十三章缺希爾法探查](../data/parity-plans/ch23-startup-r1.jsonl)與[合法首15起手探查](../data/parity-plans/ch23-startup-r2.jsonl)：正常非城鎮NO→選人；r1保留誤標診斷，r2有限驗收通過。

- [第二十三章拒收返回選人計畫r3](../data/parity-plans/ch23-startup-r3.jsonl)：#134／#135，同源r1鍵序，僅訂正最後來源標籤；保留r1誤標診斷。

- [第二十三章原生起手契約（#136）](../data/ida/fd2_ch23_startup_20261003.json)：原始caller、typed view／HUD及有限驗收。

- [第二十三章第二回合診斷計畫r1](../data/parity-plans/ch23-sample-r1.jsonl)：#133，同源SAV、正常攻擊／移動、敵方回合與一次清敵，已完成T2有限診斷。不涵蓋晚期事件52，不作整章驗收。

- [第二十三章有限原生起手收據](../data/ui-traces/ch23-native-startup.json)：#134／#135／#136／#137，合法四點與拒收返回五張RGB；整章及事件52另驗。

- [第二十三章42筆戰後前沿READY](../data/ida/fd2_ch23_post_frontier_20261003.json)：#139，正常T2診斷反證exact86；沿現有slot_counts格式，不外推晚期前沿。

- [第23章戰後視圖重設與共用載體 CONFORMED，Issue #140](../data/ida/fd2_ch23_post_view_20261003.json)：沿用233C6六全域writer；T2有限RGB／SAV與完整Go通過，不提升整章覆蓋。

- [第23章T2戰後有限收據](../data/ui-traces/ch23-post-frontier.json)：42筆正常戰後、14張全RGB及完整SAV；不作整章驗收。

- [第23章晚期事件抽樣計畫r2](../data/parity-plans/ch23-sample-r2.jsonl)：#133／#138，正常END推進與事件前後T13／15／18／22；r2於T18主角死亡，T22與保存未執行，不算整章驗收。

- [第23章晚期抽樣r3](../data/parity-plans/ch23-sample-r3.jsonl)：r2索爾T18死亡後，以相同seed／SAV、正常移動record0避開敵軍；不改HP／DP，未通過不作驗收。

- [第23章事件52 CONFORMED契約](../data/ida/fd2_ch23_event52_20261003.json)：#138，IDA完整byte算式、空群組consumer及T13／15／18原版stack；T22動態未抽樣；整章正式驗收範圍另見本章收據。

- [第23章三次事件後保存計畫r4](../data/parity-plans/ch23-sample-r4.jsonl)：#133／#138，保留r3相同前綴，到T19玩家游標清敵一次；T22不列本次抽樣，敗北不刪除。

- [第23章正式四項對拍](../data/ui-traces/parity-ch23.json)及[全部非零RGB抽樣](../data/ui-traces/parity-ch23-samples.json)：#133／#138／#141；T13／15／18正常事件、T19一次清敵、62筆正常戰後與全檔SAV，24張完整RGB。PLAYER-E2限111／114例外，T22未抽樣；回歸已通過。

- [第24章接續槽清冊](../data/parity-slots/ch24-manifest.json)與[正常起手有限計畫](../data/parity-plans/ch24-startup-r1.jsonl)：#142，沿用第23章完整SAV、seed4，零額外改寫；尚未驗收。

- [第24章四次增援抽樣計畫](../data/parity-plans/ch24-sample-r1.jsonl)：#142，正常移動與END至T11後清敵一次、正常戰後保存；未通過四項門檻不作驗收。

- [第24章正常起手前沿有限CONFORMED契約](../data/ida/fd2_ch24_startup_frontier_20261003.json)：#143，0x338CE／0x338FC正常16＋4筆，完整清冊97筆重建失敗反證；先規格再資料契約。

- [第24章存活隊員正常選人計畫r2](../data/parity-plans/ch24-sample-r2.jsonl)：#142，保留r1 T4敗北；相同SAV與seed4，只用正常方向鍵排除HP0隊員，不改HP。

- [第24章舞台執行期有限CONFORMED契約](../data/ida/fd2_ch24_stage_runtime_20261003.json)：#144／#150，沿既有#42／0x10652／0x11EEE case23；補正常compositor並接續戰後owner，完整0x11D3B copy可重綁來源。抽樣相位已驗，晚期RGB／AI差異與未抽樣仍未知。

- [第24章T3戰後保存有限計畫r3](../data/parity-plans/ch24-sample-r3.jsonl)：#142／#144，r1與r2均T4敗北，不再刷長局；只抽樣事件54@T2，再一次清敵及正常戰後保存。本有限計畫未抽樣T4／7／10；目前整章現況見[58](58-fd2-exe-re-coverage.md)。

- [第24章28筆正常戰後有限CONFORMED](../data/ida/fd2_ch24_post_frontier_20261003.json)：#145，24C4C／24CAD原版caller與28筆count；86只留歷史fixture，其他形狀仍拒收。

- [第24章既定政策全員存活建構槽](../data/parity-slots/ch24-fresh-policy-manifest.json)與[有界正常LOAD探查](../data/parity-plans/ch24-fresh-startup-r1.jsonl)：#142，沿111／114固定AP+200／DP+0／DX+60與seed4，不額外改政策。

- [第24章有限同狀態收據](../data/ui-traces/ch24-finite-parity.json)：#143／#144／#145限RUNTIME-E1驗收，兩種正常選人分支、T2增援與28筆戰後保存；#142整章仍需T4／7／10。

- [第24章全員存活槽正常接戰至T11計畫](../data/parity-plans/ch24-fresh-sample-r1.jsonl)：#142，沿已驗正常LOAD前綴，正常接戰後END，T11才清敵一次；晚期與戰後尚未驗收。

- [第24章原版執行器D8 /1停止與READY契約](../data/ida/fd2_ch24_oracle_d8_20261004.json)：工單#146，CPU切片與整章#142分開。

- [第24章原版執行器FCOS缺口與三角函數READY](../data/ida/fd2_ch24_oracle_fcos_20261004.json)：#147，FSIN目前只有靜態原bytes證據。

- [第24章原版短JP／JNP缺口與READY](../data/ida/fd2_ch24_oracle_parity_branch_20261004.json)：#148，原x87狀態消費端的PF分支。

- [第24章原版FILD m16int缺口與READY](../data/ida/fd2_ch24_oracle_fild16_20261004.json)：#149，已知乘加鏈的有界指令盤點。

- [第24章正常避敵計畫r2](../data/parity-plans/ch24-fresh-sample-r2.jsonl)：#142同槽／seed鍵盤輸入；現況與限制見[58](58-fd2-exe-re-coverage.md)。

- [第24章指令6工作緩衝與目標演出契約](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)：#151配置、#156分層與跨目標state、#157亂數及#162取整沿用；#154固定hash有界隔離已由使用者批准，#161正式12張全幅與#160正常鍵盤取消／施法通過。isolation_validation保存完整命令、三輪GPU及既有章／SAV回歸；原版完整heap與整章PLAYER-E2未宣稱。

- [指令7跨目標亂數交錯](../data/ida/fd2_command7_target_rng_20261004.json)：#152，有界原版trace及規格入口。

- [指令6亂數有界正常計畫](../data/parity-plans/ch24-command6-rng-r1.jsonl)：#157，同fresh-r1至第5回合入口，命中／miss逐次trace；主證據與狀態在[指令6契約](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)。

- [指令6非零側正常施法計畫](../data/parity-plans/ch24-command6-side1-r1.jsonl)：#154，同固定槽第4回合記錄13，原版寫入／viewport消費端追蹤；主證據仍為指令6工作契約。

- [#154 非零側正常指令6輸入修正版](../data/parity-plans/ch24-command6-side1-r2.jsonl)：同槽同政策；指令環方向鍵後確認，再等待法術清單。主證據見fd2_ch24_command6_work_bounds_20261004.json的normal_probe。

- [#154 玩家槽原地指令6短路徑](../data/parity-plans/ch30-command6-side1-player-r1.jsonl)：既有固定第三方槽普通CONTINUE、前回合移動待機，下回合原地施法；不增加章E2。來源與實驗收據見指令6主證據normal_probe。

- [#154 玩家槽原地範圍指令6探針](../data/parity-plans/ch30-command6-side1-player-r2.jsonl)：同源正常CONTINUE、不經過敵軍回合；檢驗既有selection／effect與空格確認，非章E2。

- [#160 玩家指令6範圍中心契約](../data/ida/fd2_player_command6_cursor_center_20261004.json)：固定IDA caller／bytes及正常收據，游標Cell與effect名單達CONFORMED／RUNTIME-E1；completion_validation連至本輪正式取消／施法驗收，歷史限制保留。

- [酒店讀檔與傳聞返回契約](../data/ida/fd2_hotel_load_20261004.json)：#32，服務2的整備槽拒絕／成功提示及酒店返回直接bytes；[正常酒店讀檔計畫](../data/parity-plans/hotel-load-ch04-r1.jsonl)只使用已登記第4章固定槽。

  #32 計畫多送鍵的勘誤及[修訂計畫r2](../data/parity-plans/hotel-load-ch04-r2.jsonl)由同一酒店主契約承載，r1不覆寫。

  [酒店 LOAD 完整影格比較工具](../../tools/verify_hotel_load_parity.py)只驗固定停點的合法相位等價；用法與收據見酒店主契約。

- [END回復演出主契約](../data/ida/fd2_end_turn_recovery_20261004.json)：#29，原版兩輪work發布／一次sample4／HP與bit7 writer；[正常END探針](../data/parity-plans/end-recovery-ch04-r1.jsonl)固定第4章建構槽，無章內注入。

  #29 [END有候選探針r2](../data/parity-plans/end-recovery-ch04-r2.jsonl)完整沿既有第4章輸入，第一／二輪無候選與後續正例均由同一主契約承載；#163為另已登記的AI consumer缺口。

- [END 正常探針 r3](../data/parity-plans/end-recovery-ch04-r3.jsonl)：Issue #29，固定槽五次正常 END，不移動與不注入。

- [END 回復正式演出](../../remake/cmd/fd2/native_end_turn_recovery.go)：Issue #29，依上述 READY 規格執行兩輪發布。
- [END 回復演出驗證](../../remake/cmd/fd2/native_end_turn_recovery_test.go)：發布、交易拒絕、遮罩與畫面外候選。
- [END 同源探針](../../remake/cmd/fd2/native_end_turn_recovery_probe_test.go)：固定正常原版收據的 E1 狀態夾具與正式 END／YES。
- [END 完整畫面比較工具](../../tools/verify_end_recovery_parity.py)與[收據](../data/ui-traces/end-recovery-20261004.json)：固定三張原版影格、單次 sample4、完整索引與 RGB。

- #163 [AI原地回復caller規格](../data/ida/fd2_ai_idle_recovery_20261004.json)與[正常ch04探針](../data/parity-plans/ai-idle-recovery-ch04-r1.jsonl)：重用13FD4／1DA16／4DDD7證據，補三個indexed邊界；已CONFORMED／RUNTIME-E1；正常原版接受分支三張完整畫面已閉合，範圍限此caller。

- #163 [正常ch08探針](../data/parity-plans/ai-idle-recovery-ch08-r3.jsonl)改選既有mode2守軍章，原政策不變；結果回填同一caller規格。

- #163 [AI同源E1探針](../../remake/cmd/fd2/native_ai_idle_recovery_probe_test.go)：正常LOAD／出戰後匯入原版停點raw狀態，經正式AI呈現consumer輸出三張完整影格，原版像素只供比較。

- #163 [正常洛娜原地攻擊探針](../data/parity-plans/ai-idle-recovery-ch08-r4.jsonl)：依已裝item22的range[1,2]選取正常鍵盤路徑，回填同一caller規格。

- #163 [ACTING末端起點的正常洛娜路徑](../data/parity-plans/ai-idle-recovery-ch08-r5.jsonl)：修正r4使用演出中途座標的輸入計畫，完整來源與限制見同一caller規格。

- #163 [索爾正常接戰探針](../data/parity-plans/ai-idle-recovery-ch08-r6.jsonl)：依raw AP／DP與已證mode2分支取得受傷敵方停點，不修改正式隊伍政策，回填同一caller規格。

- [AI 原地回復 r6 輸入的精確停點重播](../data/parity-plans/ai-idle-recovery-ch08-r7.jsonl)：#163 的三次顯示入點與 HP 尾端；不改鍵盤輸入或亂數。
- [AI 原地回復完整索引與 RGB 核對工具](../../tools/verify_ai_idle_recovery_parity.py)：在 Docker 內核對 #163 的 r7 三停點、HP 尾端及合法相位；不遮罩像素。

- [AI 原地回復三次顯示與 HP 尾端收據](../data/ui-traces/ai-idle-recovery-20261004.json)：#163，正常原版重生、同源 raw E1、完整索引／RGB 0 差異；不提升章台帳。

- [第七章目前重播的節點配對回歸收據](../data/ui-traces/parity-ch07-node-regression-20261004.json)：#164，唯一語意來源與實際對白 EIP 判準；歷史原版 sample-r6、目前 Game 四 gate 通過，不新增章 PLAYER-E2。規格沿用[節點主契約 extension164](../data/fd2-chapter-node-comparison-contract.json)。

- [原版近堆替代政策與透明底色勘誤](../data/ida/fd2_terrain_mode3_review_20261001.json)：#167，oracle_heap_policy_correction；檢查方式見[對拍工具鏈](96-parity-toolchain-20260909.md)，入口[Docker收據](../../tools/dosgolem_oracle_container.sh)與[來源反例](../../tools/test_dosgolem_oracle_drive.py)。原版配置器未知，#52最後1px保留，不改章門檻。

- [物理攻擊背景與台座選擇契約](../data/ida/fd2_physical_background_selection_20261004.json)：#166，保留28A6C與12E38的原始位址、bytes、推論等級及正常第八章dosgolem收據。選擇規則有限CONFORMED，正式BG／TAI快照列RUNTIME-E1；剩餘整場景與工作緩衝驗收見[58](58-fd2-exe-re-coverage.md)。
- #166 程式與測試：[具型別選擇](../../remake/internal/battle/native_physical_scene.go)、[選擇反例](../../remake/internal/battle/native_physical_scene_test.go)、[正式素材consumer](../../remake/cmd/fd2/native_physical_scene.go)、[Game來源及原子性測試](../../remake/cmd/fd2/native_physical_scene_test.go)。

- #166 [正常敵方場景輸入計畫](../data/parity-plans/physical-background-ch08-enemy-r1.jsonl)：完整沿用第八章r7前綴；此版end_turn未受支援，失敗紀錄保留於上列主契約。
- [第八章敵方物理場景正常 END 修正版計畫](../data/parity-plans/physical-background-ch08-enemy-r2.jsonl)：同一前段輸入，以實際按鍵送 END；證據同上。

- #166 [第十二章雙敵方回合場景計畫](../data/parity-plans/physical-background-ch12-enemy-r1.jsonl)：沿用既有抽樣前35行，實測見[場景主契約](../data/ida/fd2_physical_background_selection_20261004.json)。

- #166 [非零旗標首次轉場固定輸入](../data/parity-plans/physical-scroll-ch12-fixed-r1.jsonl)與[IDA9.4非破壞匯出工具](../../tools/ida_probe_physical_presentation.py)：首次departure與29C90／29DED的caller、bytes及分級合併至[場景主契約](../data/ida/fd2_physical_background_selection_20261004.json)。
- [物理首次捲動比較圖](../figures/physical-scroll-scoped-compare.png)：原版、同輸入合成與完整未遮差異；不外推完整攻擊或章PLAYER-E2。


- #166 [逐揮物理演出計畫](../../remake/internal/battlepresent/native_physical_body.go)與[規則反例](../../remake/internal/battlepresent/native_physical_body_test.go)、[正式Game owner](../../remake/cmd/fd2/native_physical_body.go)與[完整合成／GPU及原子性測試](../../remake/cmd/fd2/native_physical_body_test.go)：READY及有限CONFORMED範圍見[場景主契約](../data/ida/fd2_physical_background_selection_20261004.json)。
- [單次未命中物理尾段比較圖](../figures/physical-tail-scoped-compare.png)：原版、同輸入合成與完整未遮差異，不外推連擊、counter或章PLAYER-E2。
- #166 分離音效[可重跑匯出工具](../../tools/export_sfx.py)與[strict銀行consumer](../../remake/internal/fdother/separated_sound.go)：來源、硬體規格近似、私人清冊同步及目前覆蓋只見[主契約](../data/ida/fd2_physical_background_selection_20261004.json)與[58](58-fd2-exe-re-coverage.md)。


- #166 正常零旗標主攻／counter的完整對拍：[既有測試檔的TestNativePhysicalBodyCounterNormalOracle](../../remake/cmd/fd2/native_physical_body_test.go)，由正式resolver解碼raw記錄並結算一次。固定copy／DAC取樣契約、IDA11EED返回證據及同輸入限制見[主契約physical_counter_validation](../data/ida/fd2_physical_background_selection_20261004.json)，唯一結果見[58](58-fd2-exe-re-coverage.md)。


- #168 [正式finishAttackPresentation](../../remake/cmd/fd2/main.go)與[原生VGA收尾回歸](../../remake/cmd/fd2/native_physical_body_test.go)：沿用已閉合290AC..290BD直接bytes，證據與READY契約見[physical_map_return_spec](../data/ida/fd2_physical_background_selection_20261004.json)，目前驗證只見[58](58-fd2-exe-re-coverage.md)。map work初值限制仍在#166／#167。

- #166 [第八章攻方非零側別的固定四輪探針](../data/parity-plans/physical-own-nonzero-ch08-r1.jsonl)：正常LOAD前74步沿用r7，首次射擊與窗口政策記錄於[physical_opposite_side_probe](../data/ida/fd2_physical_background_selection_20261004.json)。

- #166 [第八章攻方非零側別探針 r2](../data/parity-plans/physical-own-nonzero-ch08-r2.jsonl)：排除實測第28筆普通我方隊員，只修正常輸入名單；r1失敗與同槽限制保留於上述physical_opposite_side_probe。

- #166 [第八章弓手首擊的固定控制窗口](../data/parity-plans/physical-own-nonzero-ch08-fixed-r1.jsonl)：r2首次record5→11射擊的controls1..201，不挑結果；READY驗收見上述physical_tail_spec.opposite_side_acceptance_extension。

- #166 [弓手首擊完整畫面測試](../../remake/cmd/fd2/native_physical_body_test.go)：TestNativePhysicalBodyOwnNonzeroNormalOracle與既有GPU入口共用正式resolver；caller分界及有限CONFORMED見[physical_opposite_side_validation](../data/ida/fd2_physical_background_selection_20261004.json)，唯一現況見[58](58-fd2-exe-re-coverage.md)。


- #169／#170 [正常物理尾端等待與聲音wrapper契約](../data/ida/fd2_physical_background_selection_20261004.json)：physical_sound_evidence／physical_return_wait_spec；IDA窄匯出由[既有工具](../../tools/ida_probe_physical_presentation.py)的FD2_IDA_PHYSICAL_SOUND=1重生，正常17AA9(6)與25A96停止保留原始定位；目前分層與限制只見[58](58-fd2-exe-re-coverage.md)。


- #170 [正常物理同通道PCM與返回順序的正式實作](../../remake/cmd/fd2/audio.go)、[回歸與原子拒收](../../remake/cmd/fd2/audio_voice_test.go)：physical_sound_spec／validation的有限CONFORMED見[主契約](../data/ida/fd2_physical_background_selection_20261004.json)，唯一現況與原版限制見[58](58-fd2-exe-re-coverage.md)。事件61的追加敵兵回歸見[既有測試](../../remake/cmd/fd2/native_field_event61_test.go)。

- #166 [零旗標敵方主攻與友軍命中反擊的完整演出驗收](../data/ida/fd2_physical_background_selection_20261004.json)：physical_counter_hit_probe／validation與counter_hit_acceptance_extension；[受版控測試](../../remake/cmd/fd2/native_physical_body_test.go)沿用106與固定輸入，保留raw camp 1為Ally、同控制移動座標及原始caller界線。唯一現況見[58](58-fd2-exe-re-coverage.md)。

- #171 [逐格同時點單位原始記錄的已驗工具契約](../data/ida/fd2_physical_background_selection_20261004.json)：physical_frame_unit_records_spec／validation；[既有oracle包裝入口](../../tools/dosgolem_oracle_container.sh)傳遞可選旗標，完整來源與範圍見[58](58-fd2-exe-re-coverage.md)。

- #172 [正常物理返回11CAC(1)色盤閘門證據與限定CONFORMED](../data/ida/fd2_physical_background_selection_20261004.json)：physical_return_palette_evidence／spec／validation重用已閉合caller及palette gate原始bytes；正式來源見[58](58-fd2-exe-re-coverage.md)。

- #173 [完整地圖同時點週期／HUD／色盤來源缺口](../data/ida/fd2_physical_background_selection_20261004.json)：physical_map_runtime_spec／tool_validation已限定工具CONFORMED；原缺口歷史保持，限定consumer結果見後文，現況見[58](58-fd2-exe-re-coverage.md)。

#173的[physical_map_runtime_evidence／spec](../data/ida/fd2_physical_background_selection_20261004.json)已複核既有IDA欄位與HUD dword指令，為RE-CLOSED／READY。只授權唯一oracle可選唯讀觀測；完整map與PLAYER-E2未驗收。

- #173 [16個原始地圖全域與獨立色盤的已驗工具](../data/ida/fd2_physical_background_selection_20261004.json)：physical_map_runtime_tool_validation；[包裝入口](../../tools/dosgolem_oracle.sh)以FD2_ORACLE_MAP_STATE=1啟用，支援既有有界trace／接受frame，來源與限制見[58](58-fd2-exe-re-coverage.md)。

#166的[physical_map_consumer_probe](../data/ida/fd2_physical_background_selection_20261004.json)保留DRAFT診斷歷史；正式限定驗收見後文。

#166的[physical_map_return_acceptance_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1；同源完整返回畫布與色盤通過，時鐘近似及一般work生命週期限制保持。正式測試入口為[物理演出測試](../../remake/cmd/fd2/native_physical_body_test.go)，目前數字見[58](58-fd2-exe-re-coverage.md)，不升PLAYER-E2。

#166的[physical_own_map_return_probe](../data/ida/fd2_physical_background_selection_20261004.json)為DRAFT；固定第八章弓手首擊後返回地圖，沿原槽／控制／窗口補同時點來源，尚未提高驗收層級。

#166的[physical_own_map_return_acceptance_spec](../data/ida/fd2_physical_background_selection_20261004.json)已READY：固定原版輸入、caller與同時點來源已核對，授權共用完整畫布驗收；重製結果仍待實跑。

#174的[physical_map_hud_cycle_evidence／spec](../data/ida/fd2_physical_background_selection_20261004.json)已RE-CLOSED／READY；optional HUD讀取更新前idle，先建立產品反例再修正候選交易來源。#166其餘索引差異仍待分類。

#175的[physical_own_map_selector_probe](../data/ida/fd2_physical_background_selection_20261004.json)為DRAFT；固定首次返回窄追原始cycle與sprite pointer，不用候選像素挑幀。

#175的[physical_own_map_raw_restore_spec](../data/ida/fd2_physical_background_selection_20261004.json)已READY：正式oracle確認slot5／pose2／cycle2與指標，308差異來自驗收constructor重設raw姿勢。修正限測試輸入，未證明正式blitter有缺陷。

目前#174 HUD來源與#175驗收raw匯入勘誤已限定CONFORMED；入口為[physical_map_hud_cycle_validation／physical_own_map_return_acceptance_validation](../data/ida/fd2_physical_background_selection_20261004.json)及[58現況表](58-fd2-exe-re-coverage.md)。先前READY與拒收段落保留形成過程，不再作現況待辦。

#166反擊MISS的[physical_counter_miss_map_return_acceptance_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1；完整返回畫布與色盤通過，原版caller、固定來源與限制見[58現況表](58-fd2-exe-re-coverage.md)。一般保留work生命週期尚未驗收。

#166的[physical_owner_map_handoff_probe](../data/ida/fd2_physical_background_selection_20261004.json)保存DRAFT反例；正式正常Game保留work交接與DAC caller已限定CONFORMED，見physical_owner_return_dac_validation，未宣稱PLAYER-E2。

- [正常物理owner的DAC返回交接](../data/ida/fd2_physical_background_selection_20261004.json)：#176的physical_owner_return_dac_evidence／physical_owner_return_dac_spec，IDA9.4與正常caller漸暗／漸亮已閉合；正常完整Game保留work與GPU已限定CONFORMED，驗收見physical_owner_return_dac_validation。

[完整正常物理owner驗收測試](../../remake/cmd/fd2/native_physical_owner_test.go)核對固定前置map、完整兩段DAC／GPU、保留work與最後caller返回；主契約physical_owner_return_dac_spec／validation限定RUNTIME-E1。

- [城鎮出發與LOADCH過場主證據](../data/ida/fd2_town_departure_20261005.json)：#39 的限定CONFORMED／RUNTIME-E1；[可重跑原版鍵盤序列](../data/parity-plans/ch07-town-departure-probe.jsonl)。正式現況見[58](58-fd2-exe-re-coverage.md)。

#39 的正式接線入口為 [城鎮出發擁有者](../../remake/cmd/fd2/native_town_departure.go)及[定點採樣器](../../remake/internal/campaign/native_town_departure.go)；READY 範圍與驗收仍依主證據。

[城鎮過場完整來源／正常owner驗收](../../remake/cmd/fd2/native_town_departure_test.go)使用#39的固定槽與原版兩個取樣窗口；沒有收據時明示略過。

[城鎮過場總覽產生器](../../tools/fd2_town_departure_sheet.py)由原版indexed及同時點DAC重建左欄、正式GPU擷取作中欄，僅輸出壓平總覽；命令與範圍見主契約。

- [確認框共享相位證據](../data/ida/fd2_confirmation_pulse_20261005.json)：#35的原始writer／consumer；共享相位規格已限定CONFORMED，現行原版及GPU通過。[有界38格正常鍵盤探針](../data/parity-plans/ch04-confirmation-pulse-probe.jsonl)使用既有第四章槽。

[#35四點有限驗收](../../remake/cmd/fd2/native_confirmation_pulse_oracle_test.go)由正常LOAD及出口／ESC取得兩個合法相位；戰後兩點只比較排版，不取代章收據。

[#35四點收據產生器](../../tools/fd2_confirmation_pulse_receipts.py)只補驗已知確認框並保存歷史四點，不重跑或重寫整章來源。

[#38確認嘴型與循環色候選契約](../data/ida/fd2_parity_mouth_cycle_20261005.json)沿既有19953／4DFCC原始證據；正式嘴型owner另見[#177](https://github.com/wicanr2/fd2_re/issues/177)。

[#38整備嘴型候選與狀態還原測試](../../remake/cmd/fd2/chapter_parity_preparation_mouth_test.go)及[三點收據補驗工具](../../tools/fd2_mouth_cycle_receipts.py)只閉合工具層，不代替#177正式等待owner。

- [#177 正式確認框嘴型規格](../data/ida/fd2_confirmation_mouth_runtime_20261005.json)：限定CONFORMED／RUNTIME-E1，19953局部倒數與正式等待owner；[獨立收據工具](../../tools/fd2_confirmation_mouth_receipts.py)、[typed規則](../../remake/internal/dato/confirmation_mouth.go)、[正常Update／Draw驗證](../../remake/cmd/fd2/native_confirmation_mouth_oracle_test.go)。

- [#178 語意清冊離線重綁](../../tools/compact_fd2_function_inventory.py)：以--refresh-semantic-index更新既有[IDA函式清冊](../data/ida/fd2_function_inventory.json)，保留原始metadata；來源指紋與命令見[#177主契約相關工單節](../data/ida/fd2_confirmation_mouth_runtime_20261005.json)。

- [#34 指令環四步開框候選契約](../data/ida/fd2_parity_ring_open_20261005.json)：只補章重播工具的已證實開框相位，正式動畫與章驗收維持原分層。

- [#34 完整候選收據工具](../../tools/fd2_ring_open_receipts.py)與[重播候選測試](../../remake/cmd/fd2/chapter_parity_ring_open_test.go)：同時核對完整索引、RGB、候選來源及玩家狀態。

- [#179 舊版 END 來源承接](../../remake/cmd/fd2/chapter_parity_legacy_end_test.go)：從原始鍵盤與相鄰 cursor／system owner 嚴格補 before_seq；契約見[#34相關規格](../data/ida/fd2_parity_ring_open_20261005.json)。

- #180 指令環游標角色 consumer：[native_map_unit_window.go](../../remake/cmd/fd2/native_map_unit_window.go)；正常原版短路徑為 [ch04-ring-cursor-probe.jsonl](../data/parity-plans/ch04-ring-cursor-probe.jsonl)，規格與工具入口見 [fd2_parity_ring_open_20261005.json](../data/ida/fd2_parity_ring_open_20261005.json)。

- #181 正式Draw指令環單次呈現：同一份[指令環規格](../data/ida/fd2_parity_ring_open_20261005.json)的 draw_layer_spec；[正常GPU與邊界測試](../../remake/cmd/fd2/chapter_parity_ring_open_test.go)。

- 指令環有限公開總覽：[README繪圖順序](../../README.md#指令環與角色的繪圖順序)與[局部圖](../figures/ring-cursor-original-remake-overview.png)。完整原版／GPU留本機，來源雜湊見[主契約](../data/ida/fd2_parity_ring_open_20261005.json)。
- #182 字串來源重綁：[清冊](../data/fd2-string-inventory.json)、[逐項處置](../data/fd2-string-review.json)，證據見同一份指令環主契約的inventory_rebind。

- [指令6正常鍵盤GPU驗收](../../remake/cmd/fd2/native_command6_presentation_test.go)：TestNativeCommand6NormalKeyboardGPU由標題選單CONTINUE驅動正式Update／Draw，runner.json與固定EXE／SAV來源核對；命令見[主契約isolation_validation](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)。

- [#194 AI 尾端回傳契約](../data/ida/fd2_ai_14ef0_return_20261006.json)：補 0x14EF0 三者同分無動作仍回1；[T6 正常輸入前綴](../data/parity-plans/ch18-native-ai194-t6.jsonl)只作唯讀原版定位。

- [#33 第十七章event40轉寫契約](../data/ida/fd2_turn_event40_20261006.json)：既有group2後補鏡頭(17,37)與text1，READY先於正式資料轉寫，現已有限CONFORMED。

- [#41 HUD重繪caller契約](../data/ida/fd2_hud_redraw_20261006.json)：既有IDA來源與第二十四章[正常T2短探針](../data/parity-plans/ch24-hud-redraw-probe.jsonl)，DRAFT，未接正式路徑。
- #41 第二輪[六caller窄探針](../data/parity-plans/ch24-hud-redraw-probe-r2.jsonl)：保持同槽與原計畫前綴，修正首輪等待熱點封頂的觀察限制。

第24章晚期事件的[第一輪失敗流程收據](../data/ui-traces/parity-ch24-flow-c1-failed.json)保留原版戰後異常、缺少保存與三閘門結果，不能當成章通過。

第24章[正常移鏡頭後清敵計畫](../data/parity-plans/ch24-flow-cheat-r2.jsonl)依event54主契約的postbattle_clear_viewport_spec，避開原版死亡收尾30格上限。

[清敵視野稽核工具](../../tools/fd2_clear_viewport_audit.py)重算固定原版30格陣列、失敗前候選與保存暫存器／返回位址覆寫；原始證據見event54主契約。

第24章[正式流程收據](../data/ui-traces/parity-ch24.json)通過行為、節點、交易與完整SAV；畫面只作參考。[戰後76筆前沿修訂](../data/ida/fd2_ch24_post_frontier_20261003.json)以current_revision指定新契約，保留28／86的歷史範圍。

- 第25章主線流程接續：[槽清冊](../data/parity-slots/ch25-manifest.json)、[鍵盤計畫r1](../data/parity-plans/ch25-flow-cheat-r1.jsonl)。r1是失敗歷史；最新r4已驗援軍與戰後保存邊界，2026-10-16按有界保存政策通過，現況依58與正式章台帳。

- 第25章event56：[原始86-byte函式、五項操作與READY契約](../data/ida/fd2_turn_event56_20261015.json)。沿已有35487完整匹配，不重做編譯；正式接線與完整流程已驗，未知保存差異獨立列於同契約opaque_save_gap。

- 第25章[主線計畫r2](../data/parity-plans/ch25-flow-cheat-r2.jsonl)：r1聖寇拉斯T5死亡，r2正常退避後核對T6援軍，無追加狀態注入。

- 第25章[首輪失敗流程收據](../data/ui-traces/parity-ch25-flow-r1-failed.json)：原版T5必存角色死亡，重製前綴另被戰前揭幕擋住；兩者分開記錄，不提升章台帳。

- 第25章[主線計畫r3](../data/parity-plans/ch25-flow-cheat-r3.jsonl)：沿同SAV退避，T5／6各正常自用一瓶原有神聖之水。物品控制與完成閘門見event56主契約。

- 第25章[主線計畫r4](../data/parity-plans/ch25-flow-cheat-r4.jsonl)：修正原生物品左移驗證；兩次正常自用補位後的raw槽2。

- 第25章[正式流程收據](../data/ui-traces/parity-ch25.json)：2026-10-16依111有界保存政策通過，240筆AI零順序分歧；七byte及衍生檢查碼兩byte差異仍逐筆揭露，bytes_equal=false，不宣稱整檔相同。

- 第25章[完整保存失敗歷史](../data/ui-traces/parity-ch25-flow-r2-save-failed.json)：保留2026-10-15嚴格保存門檻的完整原始結果；2026-10-16有界例外只依111與event56主契約驗收，不重寫此失敗收據。

- 第26章較早接續診斷：[來源槽清冊](../data/parity-slots/ch26-manifest.json)、[r1控制計畫](../data/parity-plans/ch26-flow-cheat-r1.jsonl)、[event57原始函式及契約](../data/ida/fd2_turn_event57_20261016.json)。r1未進戰鬥即取消；正式完整流程與保存見下方r4收據。

- 第26章r2建構槽政策：[清冊](../data/parity-slots/ch26-fresh-policy-manifest.json)、[正常城鎮及九波輸入](../data/parity-plans/ch26-flow-cheat-r2.jsonl)。

- 第26章低HP敗北診斷：[r3原定九波輸入](../data/parity-plans/ch26-flow-cheat-r3.jsonl)。r1／r2保留為已取消的控制計畫診斷。

- 第26章必出及前置缺陷 #213：沿[第26章主契約](../data/ida/fd2_turn_event57_20261016.json)的`preparation_contract`，重用31DBE／321C8已閉合證據。

- 第26章章前HP作弊政策：[逐筆清冊](../data/parity-slots/ch26-hp-policy-manifest.json)、[r4正常輸入](../data/parity-plans/ch26-flow-cheat-r4.jsonl)，契約見第26章主證據`hp_slot_policy`與111最新政策。

- 第26章陣亡返回標題 #214：沿[第26章主契約](../data/ida/fd2_turn_event57_20261016.json)的`defeat_contract`，重用3453E／結果列／22E5C已閉合consumer。

- 第26章戰後84筆前沿 #215：沿[第26章主契約](../data/ida/fd2_turn_event57_20261016.json)的`post_frontier_contract`，只接實測數量。

- 第26章正式流程章收據：[parity-ch26](../data/ui-traces/parity-ch26.json)，章前HP作弊政策、九波與嚴格整檔保存；依111例外登記PLAYER-E2，畫面只作參考。

- 既有戰役重匯入的節點ID保留 #217：[import_editor_legacy工具](../../tools/import_editor_legacy.py)的`--preserve-ids-from`，限同一schema_version=1戰役，驗證見第26章主契約`canonical_identity_preservation`。

- 第27章接續：[同源實際保存清冊](../data/parity-slots/ch27-manifest.json)、[正常移動與單次清敵計畫](../data/parity-plans/ch27-flow-cheat-r1.jsonl)、[原版caller與READY契約](../data/ida/fd2_ch27_flow_20261016.json)。正式[流程收據](../data/ui-traces/parity-ch27.json)已通過行為／節點／完整SAV；未抽樣分支與畫面限制見主契約。

- 第27章正式重跑：[r2輸入](../data/parity-plans/ch27-flow-cheat-r2.jsonl)，保留r1為首次敵方行動前取消的trace設定診斷。

- 第27章戰後共同前綴及持鑰匙成功臂 #220：[intro handler](../../remake/assets/cutscenes/handlers/ch26_post_intro.json)、[intro binding](../../remake/assets/cutscenes/bindings/ch26_post_intro.json)、[success handler](../../remake/assets/cutscenes/handlers/ch26_post_sky_key_success.json)、[success binding](../../remake/assets/cutscenes/bindings/ch26_post_sky_key_success.json)。固定原始表、CONFORMED規格、75筆實測與畫面限制見第27章主契約。

- 第27章選擇性鎖血增援診斷：[r1控制計畫](../data/parity-plans/ch27-captain-reinforcement-lock-r1.jsonl)，來源與證據限制見[第27章主契約](../data/ida/fd2_ch27_flow_20261016.json)的resample_hp_lock_policy。

- 第27章修改路徑重播鎖血：[測試政策](../../remake/cmd/fd2/chapter_parity_hp_lock_test.go)，限增援診斷，不改正式規則。

- 第27章增援診斷驗證：[雙端收據驗證器](../../tools/verify_ch27_reinforcement_resample.py)，只驗明示修改路徑，不改正式章台帳。

- 第27章增援繞行修正：[r2計畫](../data/parity-plans/ch27-captain-reinforcement-lock-r2.jsonl)，按實際成本格經x13繞過y31中央障礙；r1保留為未達增援的診斷。

- 第27章增援攻防校準：[r3正常輸入](../data/parity-plans/ch27-captain-reinforcement-lock-r3.jsonl)，依已授權作弊以既有boost-only章前AP+1000，避免普通攻擊零傷害；不改正式規則或章台帳。

- 第27章增援診斷[AP+1000槽清冊](../data/parity-slots/ch27-reinforcement-ap-manifest.json)，由同章boost-only建構器產生，原正式槽維持。

- 第27章[雙隊長死亡增援補抽收據](../data/ui-traces/ch27-captain-reinforcement-resample.json)：原版與重製三路已實際登場；明示鎖血及章前AP作弊，限定E1，不改正式章台帳。鏡頭回交差異另列#224。

- 第28章接續：[主契約](../data/ida/fd2_ch28_flow_20261016.json)、[同源保存清冊](../data/parity-slots/ch28-manifest.json)、[正常LOAD短計畫](../data/parity-plans/ch28-load-prefix-r1.jsonl)。本輪先核對非城鎮入口及休眠增援；驗證結果由主契約登記。

- 第28章完整流程候選：[正常區域／死亡增援與單次清敵計畫](../data/parity-plans/ch28-flow-cheat-r1.jsonl)，同源實際槽及驗證限制見第28章主契約。

- 第28章有界作弊校準：[AP+1000清冊](../data/parity-slots/ch28-ap1000-manifest.json)與[r2完整流程](../data/parity-plans/ch28-flow-cheat-r2.jsonl)。保留r1堵路失敗，r2先要求64筆增援皆已物化才清敵；政策與逐欄位差異在主契約。

- [第28章正式流程收據](../data/ui-traces/parity-ch28.json)：三波增援、戰後與完整非城鎮保存；流程模式，章前政策見主契約。

- 第29章正常接續：[實際SAV清冊](../data/parity-slots/ch29-manifest.json)、[正常LOAD短計畫](../data/parity-plans/ch29-load-prefix-r1.jsonl)。原版證據沿[map28拓撲](../data/ida/fd2_map28_runtime_topology_ida.txt)與[ch28 post](../data/ida/fd2_ch28_post_ida.txt)，完整章現已通過，見本節正式收據。

- [第29章正常流程主契約](../data/ida/fd2_ch29_flow_20261017.json)：原版LOAD收據、固定輸入路由界線、必出前置及map28增援；READY先於正式修改。

- 第29章有界護送：[AP+5000槽清冊](../data/parity-slots/ch29-ap5000-manifest.json)、[正常輸入完整計畫](../data/parity-plans/ch29-flow-cheat-r1.jsonl)。政策與停止門檻見第29章主契約；歷史失敗計畫不計整章。

- 第29章[r2正常護送計畫](../data/parity-plans/ch29-flow-cheat-r2.jsonl)：修正未來敵軍封路排序，兩名正常接戰助手；r1診斷保留，不計整章。

- 第29章[r3有界輸入計畫](../data/parity-plans/ch29-flow-cheat-r3.jsonl)：固定來源／seed，最多40輪；護送角色用正常攻擊解開貼身阻擋，不新增狀態注入。
- [第29章正常三頭龍流程計畫](../data/parity-plans/ch29-flow-dragons-r4.jsonl)：同源護送、完整增援與正常死亡旗標；不用HP-only清敵。

- [第29章完整流程正式收據](../data/ui-traces/parity-ch29.json)：護送、增援、三龍、自動戰後及strict SAV，依111／114例外PLAYER-E2。

- [第30章流程主契約](../data/ida/fd2_ch30_flow_20261017.json)與[正常LOAD短探針](../data/parity-plans/ch30-load-prefix-r1.jsonl)：原樣接續第29章正式實際SAV，正常全章與終局流程已通過，限制見正式收據。

- [第30章原樣接續槽清冊](../data/parity-slots/ch30-manifest.json)：既有槽工具零強化重生，完整SAV SHA與第29章正式實際保存相同。

- [第30章地魔神與第一波增援抽樣](../data/parity-plans/ch30-stage1-r1.jsonl)：固定來源與seed4，正常攻擊及END，不計整章。

- [第30章完整魔神與終局正常輸入計畫](../data/parity-plans/ch30-full-flow-r1.jsonl)：固定來源／seed4，所有魔神正常擊倒，追25757、2BCE5與25975，整章結果見正式收據，畫面僅參考。

- [正常終局文字重生工具](../../tools/sync_native_ending_dialogue.py)：依第30章READY來源以FDTXT031 controls／glyphs重生2BCE5正常分支，--check／--write僅限Docker；不是第31個可玩章節。

- [第30章完整流程正式收據](../data/ui-traces/parity-ch30.json)：三波增援、正常五魔神、完整戰後與終局、27人名冊及整檔無保存證據，依111／114例外PLAYER-E2。

- [終局六句三語候選與待審範圍](../data/localization/ending-story-supplements.json)：來源FDTXT031 strings40..45，保留machine_draft；不影響繁中原始字模流程驗收。

### 2026-10-17 首章正常START流程驗收

- [首章流程主契約](../data/ida/fd2_ch01_flow_20261017.json)：既有證據、DRAFT／READY狀態、目前dosgolem收據與完整章限制。
- [首章START入口計畫](../data/parity-plans/ch01-start-prefix-r1.jsonl)：正常標題START至首章可操作，不使用CONTINUE或狀態注入。
- [首章START入口計畫r2](../data/parity-plans/ch01-start-prefix-r2.jsonl)：縮短觀測間隔，保留正常輸入與全部故事。
- [首章START輸入清冊](../data/parity-slots/ch01-start-manifest.json)：未修改SAV覆蓋層、固定seed與零強化政策。
- [首章正常START整章計畫](../data/parity-plans/ch01-start-flow-r1.jsonl)：有界戰鬥至T7增援，依111清敵後驗正常城鎮保存。
- [首章正常START整章計畫r2](../data/parity-plans/ch01-start-flow-r2.jsonl)：同一抽樣範圍，正常owner收尾，移除140M攻擊冗餘等待。
- [首章正常START整章計畫r3](../data/parity-plans/ch01-start-flow-r3.jsonl)：逐次讀原版raw移動預算、模型只排序，正常Enter裁決。
- [首章正常START整章計畫r4](../data/parity-plans/ch01-start-flow-r4.jsonl)：一次物理抽樣後正常退守，END到全部增援，不鎖血。

- [首章正常START完整流程收據](../data/ui-traces/parity-ch01.json)：四回合事件、哈諾死亡分支、T7後111清敵、羅德鎮酒店保存及冷讀；保存採本份逐筆差異政策，畫面僅參考。

### 2026-10-17 第2章正常接續驗收

- [第2章主契約](../data/ida/fd2_ch02_flow_20261017.json)：原版證據、起手及整章分層狀態。
- [第2章首章實際SAV接續清冊](../data/parity-slots/ch02-manifest.json)：零新強化，保留祖先與HP0來源。
- [第2章正常LOAD起手計畫](../data/parity-plans/ch02-startup-r1.jsonl)：短探針，不以起手通過代替整章。

- [第2章完整流程計畫r2](../data/parity-plans/ch02-full-flow-r2.jsonl)：修正短探針的提示標籤，正常接戰至T3事件後再依111清敵保存。

- [第2章希莉亞保存來源驗證器](../../tools/fd2_ch02_save_source.py)：限Docker，核對固定EXE、IDA9.4、同輸入唯讀memory-change及Watcom連結結果；參數由`--help`列出，證據與完整命令記於第2章主契約，不放行保存差異。

- [第2章正式流程收據](../data/ui-traces/parity-ch02.json)：T3六人增援、村民目的地、希莉亞JOIN、正常保存及冷讀；只接受本份11個已揭露差異，畫面僅參考。

### 2026-10-17 第3章正常接續驗收

- [第3章主契約](../data/ida/fd2_ch03_flow_20261017.json)：CONFORMED，正常LOAD、T3援軍、鐵諾JOIN與strict保存；攻略只作旁證。
- [第3章接續清冊](../data/parity-slots/ch03-manifest.json)：第2章原版實際SAV原樣接續，零新強化。
- [第3章正常LOAD短計畫](../data/parity-plans/ch03-startup-r1.jsonl)：完整章前至游標，不提升整章台帳。

- [第3章正常完整抽樣計畫r2](../data/parity-plans/ch03-full-flow-r2.jsonl)：退守、接戰與三次END；T3援軍到達後額外END造成自然敗北，保留失敗收據。

- [第3章T3援軍後收尾計畫r3](../data/parity-plans/ch03-full-flow-r3.jsonl)：同一來源及兩次END，省去已造成自然敗北的額外回合；原r2保留失敗。

- [第3章正式流程收據](../data/ui-traces/parity-ch03.json)：T3兩端援軍、鐵諾存活JOIN、下一城鎮、酒店保存與正式LOAD冷讀；完整SAV含checksum零差異，依111流程例外，畫面僅參考。


### 正式第一版發行

- [三平台正式封包契約](41-packaging.md)：發行格式、公開與本機素材邊界、原生程序與實機驗收。
- [v.1.0.0-20261017三平台發行收據](../data/fd2-release-v.1.0.0-20261017.json)：公開Release、原生CI、附件SHA、447份公開素材與平台限制。
- [發布後附件核對工具](../../tools/verify_fd2_release.py)：獨立驗版號、來源提交、架構、授權、UTF-8及內容SHA，輸出至dist-all。

- [三平台本機非HD完整包組裝器](../../tools/build_fd2_full_local.py)：沿用正式第一版引擎，保留執行期與分離素材命名空間，只輸出本機full-local；工具用Docker執行。
- [實際遊玩錄影工具鏈](../../tools/docker/fd2-promo.Dockerfile)：沿用既有Go／X11環境，加上FFmpeg、普通鍵盤輸入與遊戲音訊擷取工具。
- [第一版實際遊玩擷取器](../../tools/capture_fd2_release_promo.sh)：有界Xvfb與音訊擷取，預設正常開場；操作與戰後存檔接續另存紀錄。
- [影片節奏量測](../../tools/audit_fd2_video_cadence.py)：只量測指定遊戲區域與片段，區分低變化停留與錄影幀率，不單獨判定掉幀。
- [現代序章正式消費端稽核](../../tools/audit_fd2_modern_intro_consumers.py)：沿正式起點、handler、原生對話與LOADCH roster解析DATO，限序章頭像需求。
- [序章現代頭像登錄器](../../tools/register_modern_intro_portraits.py)：依61的READY契約保存母稿、轉換80×80候選並登錄三個DATO身分，拒絕覆寫不同內容。
- [序章現代頭像製作收據](../data/fd2-modern-portraits-20261018.json)：使用者確認的風格、母稿與執行期雜湊、正常START及私人同步狀態。
- [F9角色資訊面板GPU驗證](../../tools/verify_fd2_quickload_gui.py)：從明示建構槽用普通Home／F9驗證成功讀檔丟棄舊面板，限定RUNTIME-E1。
- [F9面板暫態清除主收據](../data/fd2-quickload-20261018.json)：正常缺陷來源、修正前後回歸、GPU結果及建構槽限制。
- [推廣片節奏與DOSBox-X診斷收據](../data/fd2-promo-cadence-20261018.json)：原版輔助片段、舊／新擷取率、四語新版成片及已保留差異。
- [2026-10-18序章頭像需求收據](../data/fd2-modern-intro-coverage-20261018.json)：97句正式映射需要DATO 0／1／4／9／30／48／66／96；缺48／66／96，其他章未由本收據驗收。
- [DOSBox-X節奏輔助擷取](../../tools/capture_fd2_dosbox_cadence.sh)：唯讀原版的容器內複本，固定cycles與60fps，限呈現診斷，不取代dosgolem收據。
- [DOSBox-X／重製並列診斷合成器](../../tools/build_fd2_cadence_comparison.py)：相近開場片段與明示時序限制，輸出本機比較短片及來源雜湊。
- [錄影普通輸入與截圖記錄器](../../tools/operate_fd2_promo.py)：在擷取容器送X11按鍵，記錄時點、唯讀狀態及畫面雜湊。
- [第一版推廣影片製作規格](../data/fd2-promo-v.1.0.0-20261017.json)：開場、第一章、戰後存檔接續、購物交易與技術介紹的素材、聲明及驗收邊界。
- [第一版實機混剪合成器](../../tools/build_fd2_release_promo.py)：實際遊玩影片加技術側欄，保留遊戲音訊並核對總長，正式輸出至promo。
- [推廣影片驗證器](../../tools/verify_fd2_promo.py)：完整解碼、音量、黑幀、凍結、字幕抽圖與購物前後保存核對；訊號通過後仍須檢視畫面。
- [完整包獨立核對器](../../tools/verify_fd2_full_local.py)：從三個正式封包核對全部素材、執行檔、啟動器、架構、ZIP及授權；實機結果另外記錄。
- [忠實縮放GPU對照工具](../../tools/verify_fd2_screen_filter_gpu.py)：以測試專用程式分別跑鎖定Ebiten預設及正式最終呈現器，核對整數、非整數、縮小、黑邊與關閉濾鏡，不建立錄影。
- [F2動態高解析主收據](../data/fd2-modern-hd-f2-20261018.json)：忠實啟動、對話途中切換、遮罩、縮放、節點存讀檔與GPU濾鏡的限定驗證。
- [非原生對話HD主收據](../data/fd2-modern-hd-dialogue-20261018.json)：首章下框兩個新程序START後F9冷讀、GPU與存檔不變；上框僅E1；該輪未驗標題LOAD，後續#252主契約另有獨立收據。
- [非原生對話HD冷讀驗證](../../tools/verify_fd2_hd_dialogue_gui.py)：原樣正常F5存檔、預設兩個新程序普通START後F9；加--load-entry title另驗標題LOAD及重新F5後第三次冷讀，包含F2與實際GPU頭像，不建立錄影。
- [完整包啟動抽測](../../tools/smoke_fd2_full_local.sh)：容器內從實際完整AppImage及Windows ZIP執行自檢與預設場景擷取；Windows為Wine輔助，不替代實機。
- [第一版非HD完整版與推廣片交付收據](../data/fd2-full-local-v.1.0.0-20261017.json)：三平台完整包、43,177份素材、Linux／Wine啟動、2分18秒實機混剪、購物交易及本機權利邊界。

- [首章JSON標題LOAD契約](../data/fd2-json-title-load-20261018.json)：首章零章號、標題與F9共用成功判定、原樣存檔與原生SAV守衛。

- [README 四語忠實模式商店截圖與來源](../data/fd2-readme-locales-20261018.json)。

- [HD戰場主收據：F2衝突修正、同狀態取景缺陷與144角色候選](../data/fd2-modern-hd-battlefield-20261019.json)，編製器與正式接線閘門見[61](61-modern-theme-runtime-spec.md)。
- [共用事件死亡HD編製器](../../tools/build_fd2_lmi_death_hd.py)與[獨立GPU來源重組](../../tools/verify_fd2_hd_death_gpu.py)：FDOTHER5項68..79、逐拍viewport與13＋6＋6＋steady事件呈現；契約依61，來源及拒收輪次見HD戰場主收據的shared_death_followup_20261020。正常章節事件與普通擊殺不由fixture推定。普通行動／狀態consumer與正常擊殺後續見同一主收據的death_consumers_followup_20261021；狀態正常GUI仍待。
- [HD地形圖源核對與草地排版原型](../../tools/prototype_fd2_hd_terrain.py)：逐幀核對原生圖層、正規化alpha及索引色對應；只產生可丟棄排版比較，不接正式GPU。來源與限制見HD戰場主收據的`terrain_source_followup_20261019`。
- [原生地形製圖來源匯出](../../remake/cmd/fd2-terrain-sources/main.go)、[獨立回讀](../../tools/verify_fd2_terrain_sources.py)、[房屋候選編製](../../tools/build_fd2_hd_terrain_object.py)及[拒收回歸](../../tools/test_fd2_hd_terrain_sources.py)：沿正式載入器與原生遮罩製圖；[可編輯配方](../../remake/assets/themes/modern/terrain-house-map0.recipe.json)只供離線候選。主收據的`native_terrain_source_followup_20261019`保存提示、SHA、來源及未完成GPU閘門。
- [房屋稀疏HD集合登錄](../../tools/register_fd2_hd_terrain.py)、[正式載入／RGB映射](../../remake/cmd/fd2/modern_hd_terrain.go)、[原生地形定位](../../remake/cmd/fd2/modern_hd_terrain_plan.go)及[實際GPU核對](../../tools/verify_fd2_hd_terrain_gpu.py)：30槽沿61契約接正式世界；正常首章底圖及未驗前景範圍見主收據的`house_runtime_followup_20261019`。
- [屋後正常移動／END](../../tools/verify_fd2_hd_terrain_walk.py)、[實際GPU前景遮擋核對](../../tools/verify_fd2_hd_terrain_occlusion.py)與[相鄰褐頂物件配方](../../remake/assets/themes/modern/terrain-roof-object-map0.recipe.json)：沿61契約；普通路徑與圖源證據分列，不推定物件用途或新增原版對拍。
- [GPU遮擋驗證器拒收測試](../../tools/test_fd2_hd_terrain_occlusion.py)：以實際PNG與分段收據驗錯hash、opaque像素、透明處人物核心及缺前景，不改原始收據或遊戲。
- [尖頂綠色物件配方](../../remake/assets/themes/modern/terrain-tall-green-map0.recipe.json)與[褐色成組物件配方](../../remake/assets/themes/modern/terrain-brown-group-map0.recipe.json)：原生來源、離線UV／重複中段校準、正式九槽與正常GPU，沿61及主收據的`green_and_brown_followup_20261019`；不推定物件用途，相鄰變體仍未HD化。
- [圓頂綠色物件配方](../../remake/assets/themes/modern/terrain-rounded-green-map0.recipe.json)與[褐色雙塊物件配方](../../remake/assets/themes/modern/terrain-brown-pair-map0.recipe.json)：沿61契約追加四槽；正常GPU／保存冷讀、完整提示及明示範圍拒收沿主收據的`rounded_green_and_pair_followup_20261019`。
- [HD 清晰黑體、旅館／教會／角色狀態／物品／整備／標題讀檔、整備問句／角色物品轉場／金幣滾動、首章戰場覆蓋修正與四語 GUI 主收據](../data/fd2-modern-hd-fonts-20261018.json)、[正常驗證工具](../../tools/verify_fd2_hd_fonts_gui.py)、[已確認字型原型](../figures/hd-font-style-comparison.png)，契約見[61](61-modern-theme-runtime-spec.md)。
\n- HD1完整地表圖集第一批：見[規格61](61-modern-theme-runtime-spec.md)「HD1完整地表圖集第一批」、[離線配方](../../remake/assets/themes/modern/hd1-terrain-atlas-pilot16.recipe.json)與[編製器](../../tools/build_fd2_hd_terrain_atlas.py)與[已登錄母稿重編](../../tools/rebuild_fd2_hd_terrain_atlas.py)。\n

## 2026-11-05 戰鬥動畫逐人審閱

[本機逐人Markdown](../../work/hd1-battle-review-20261105-r84/overview-r3/README.md)列出32名伙伴、原始轉職表明示的形態及其餘圖組，共136組原版／HD全幀來源對照，已採羅德曼補頭後的正式圖源。完整圖源對照限本機，並非原版執行對拍或全部正式caller驗收。

[編製器](../../tools/build_fd2_battle_animation_overview.py)與[現況收據](../data/fd2-hd1-feedback-20261104.json)的battle_animation_review_20261105是重跑入口。原創悠妮配音試聽沿[語音編製器](../../tools/synthesize_fd2_promo_voice.py)，音色與模仿邊界記於同份收據。

[32人平滑HD頭像總覽](../figures/hd1-party-portrait-review.png)由[既有頭像總覽工具](../../tools/build_modern_portrait_overview.py)以`--party-only --font`讀正式480像素圖源重生；[配對候選編製器](../../tools/complete_fd2_party_portraits.py)以逐人明示範圍補齊80／480圖源。[能力視窗總覽](../figures/hd1-balance-editor-overview.png)由[正常GUI收據編製器](../../tools/build_fd2_balance_overview.py)重生。蘭斯洛特已選定男性面容與原版長棕盔纓，配音已選溫柔可愛版；後續影片及封包驗收依[#295](https://github.com/wicanr2/fd2_re/issues/295)。

[旁白混音器](../../tools/mix_fd2_promo_narration.py)核對逐段文字、聲線、音訊SHA、分鏡時間窗與不重疊，再正規化、混音及壓低旁白期間的遊戲底音；保留原影片畫面，產出獨立旁白來源清冊及可開啟的影片。

[HD1影片逐幕檢視工具](../../tools/review_fd2_hd1_promo.py)的extract在既有推廣片容器擷取43幕與三招九張動作，核對混音前後視訊封包一致；contact在Pillow容器重生接觸表。搭配[HD1音畫驗證器](../../tools/validate_fd2_hd1_promo.py)核對36段旁白時間、音量、黑幀、凍結與字幕安全區。視覺與人耳確認仍分開記錄。

[新實錄剪輯計畫器](../../tools/plan_fd2_hd1_promo_refresh.py)逐一核對目前程式、清冊、普通操作收據與畫面來源，明示新錄及沿用場景；[重剪核對器](../../tools/verify_fd2_promo_refresh.py)驗證新畫面封包、36段已選旁白PCM及原速配樂PCM。現況與重跑輸入沿[HD1主收據](../data/fd2-hd1-feedback-20261104.json)的`promo_refresh_20261111`。

[戰鬥節奏計畫器](../../tools/plan_fd2_promo_battle_pace.py)將軟體繪圖拖長的錄影時間映射至既有60拍觀測，保留原速配樂與36段原速旁白；使用者「影片戰鬥偏慢」回饋的試看與驗證沿同一主收據，不修改遊戲速度。

[金色命令框與速度選單試稿器](../../tools/build_fd2_command_gold_prototype.py)從本機原版字形與現有戰場產生本機可操作對照；屬設計試稿，正式命令框與戰鬥速度另依下方契約及實機收據。

[速度選單GUI操作](../../tools/fd2_battle_speed_gui.py)由既有正常LOAD驗證器的`--battle-speed-check`呼叫，實際點擊獨立戰鬥速度、核對設定保存與地圖不變；[正式契約](61-modern-theme-runtime-spec.md#工具列戰鬥速度與原版金字命令框)另列執行期與試稿範圍。

[戰鬥速度與金框收據核對器](../../tools/verify_fd2_battle_speed_ui.py)接受正常GUI的`--run`與`--binary`，核對出招倍率、返回、冷讀及四組實機畫面，以`--out`寫入新收據；選填`--overview`產生裁切拼排PNG。

[草地烘入底色一致化候選器](../../tools/refresh_fd2_terrain_embedded_ground.py)逐一核對既有圖集的原生三層內容，只在接近原生草地、與圖邊連通的綠色背景換用已登錄草地；保留非背景RGB，候選須經畫面複核後才可登錄。

[逐戰場圖冊編製器](../../tools/build_fd2_battlefield_gallery.py)讀取30章完整Game.Draw收據，以正式章名輸出獨立PNG、Markdown及來源紀錄；取景規格依[逐戰場HD地形圖冊](61-modern-theme-runtime-spec.md#逐戰場hd地形圖冊與草地拼接回饋)。

[HD1戰場地形圖冊](../hd1-battlefield-terrain.md)逐場列圖，來源與驗證集中[圖冊收據](../data/fd2-hd1-battlefield-gallery-20261111.json)；圖冊是受控取景，不作全戰役通關聲明。

[工作區清理紀錄](../data/fd2-workspace-cleanup-20261105.json)保存明示清單、移除原因、封包／錄影雜湊與清理前後用量。[清理工具](../../tools/cleanup_fd2_workspace.py)僅在Docker使用，傳入`--plan`清單、`--tracked-list`受版控檔案清單及`--report`紀錄；預設只檢查，`--apply`才移除。它保護最新成品、受版控來源與兩份未提交工作樹，拒絕指紋已變動或經符號連結轉向的候選。歷次驗收保留原有雜湊，已清理的中間產物依本紀錄辨識。

## HD2首章站姿原型

[本切片現況與來源](../data/fd2-hd2-first-slice-20261105.json)及[規格61](61-modern-theme-runtime-spec.md#hd2首章站姿原型draft呈現驗證)保存已選168像素基準、索爾／亞雷斯／悠妮／蓋亞四人站姿、原方格落腳點與下一閘門。[編製器](../../tools/build_fd2_hd2_first_map_prototype.py)消費保留的本機母稿與唯讀私人素材，[HTML範本](../../tools/fd2_hd2_first_map_prototype.html)提供可撤回操作頁，[瀏覽器驗證器](../../tools/verify_fd2_hd2_first_map_prototype.mjs)重跑四人實際指標／鍵盤、尺寸、身份及頭像來源一致，另保留單人回歸。這是DRAFT呈現原型，未接正式遊戲；[四人本機預覽](../../work/hd2-first-map-party-20261105-r87/browser-r1/party-1800.png)及[生成提示詞](../../work/hd2-first-map-party-20261105-r87/generation-requests.json)不列為公開素材。

[推廣片正常速度配樂修正](61-modern-theme-runtime-spec.md#推廣片正常速度配樂修正)沿[HD1主收據](../data/fd2-hd1-feedback-20261104.json)的`promo_audio_repair_20261105`。[分軌重混器](../../tools/remix_fd2_promo_music.py)保持主音樂與PCM原速，[獨立波形核對器](../../tools/verify_fd2_promo_audio_repair.py)驗原旁白／視訊相同、正常原波形及錯誤變速拒收；舊[剪輯器](../../tools/build_fd2_hd1_promo.py)已拒絕加速混合配樂的擷取音軌。該批未修的角色圖說，後續另由下列蓋亞兩幕修正版閉合，不由音訊通過推論修正。

[蓋亞兩幕修正契約](61-modern-theme-runtime-spec.md#推廣片蓋亞原版鏡頭修正)與[修正工具](../../tools/repair_fd2_promo_gaia.py)使用正常LOAD的原版／HD蓋亞錄影，核對實際攻守角色與自然返回，再逐格驗證替換範圍內外。check／prepare／build三階段均使用同一份明示來源計畫；其他場景、旁白及正常速度配樂沿既有來源，不由此宣稱全片已更新所有最新美術。

只改畫面時可用[配音音軌重用工具](../../tools/reuse_fd2_promo_audio.py)，明示已通過波形核對的來源影片、音訊收據及新畫面基底，逐封包驗證輸出音軌與來源相同、視訊與新基底相同；不重新生成或正規化已驗證旁白。工具核對相同分鏡順序、逐幕時長與字幕，允許293.9秒等小數時長；[時窗守衛回歸](../../tools/test_reuse_fd2_promo_audio.py)驗證錯位、加速與錯誤來源會被拒收。

[金字操作按鈕影片與README編製器](../../tools/prepare_fd2_gold_command_promo.py)使用`--run`正常操作收據、`--recording`實錄、`--binary`正式引擎、`--source-promo`前版、`--previous-terrain`舊對照圖與`--font`，以`--version`指定合規修訂版號。先在FFmpeg映像執行`--phase video`，再於Pillow映像執行`--phase figures`，共用`--out`產生新剪輯表、來源紀錄及兩張候選截圖。舊對照圖可從`3b7bf7f2:docs/figures/hd1-pixel-terrain-normal-comparison.png`取回；不得以已更新圖片代替。規格依[操作按鈕同步](61-modern-theme-runtime-spec.md#推廣片操作按鈕與readme同步)。

[v.1.1.10修正說明](../releases/v.1.1.10-20261112.md)列出推廣片與README的金字HD操作按鈕修正，並說明三平台完整版沿用v.1.1.9。本機交付目錄另附相同內容的`RELEASE-NOTES.md`，由根`SHA256SUMS.json`登錄大小與雜湊。

[HD1繪製效能與60fps量測](61-modern-theme-runtime-spec.md#hd1繪製效能與60fps量測)及[本輪唯一現況表](../data/fd2-hd1-performance-20261105.json)區分30fps推廣片、遊戲實際頻率與普通地圖重繪重構；HD2依使用者指示延後。

[HD1戰鬥音畫修訂](61-modern-theme-runtime-spec.md#2026-11-06-hd1戰鬥音畫修訂)保存三人的完整姿勢修正、已選A音色及B分鏡接線。入口沿HD1主收據的`battle_audiovisual_review_20261106`，不由離線60fps短片推論遊戲效能。

## HD1戰鬥音畫候選工具

`tools/build_fd2_hd1_audiovisual_candidate.py` 將已選A音效與B分鏡接入隔離清冊，來源、驗收與限制見[61](61-modern-theme-runtime-spec.md)「2026-11-06 HD1戰鬥音畫修訂」。

## 2026-11-06 HD1三人戰鬥音畫修訂

亞雷斯、蓋亞、羅德曼較早配方及驗證界線見[音畫修訂收據](../data/fd2-hd1-battle-audiovisual-20261106.json)，固定原始資料見[本輪圖源盤點](../data/fd2-battle-hd-source-inventory-20261106.json)。唯一工作現況由HD1主收據的`active_battle_review`指向最新欄位；本機全幀總覽另由`tools/build_fd2_battle_animation_overview.py --figures 4,19,30`重生，不公開可重組圖源。

三人最新全幀圖與Markdown入口為[本機總覽](/home/anr2/cht/fd2/work/hd1-feedback-20261106-r91/three-person-overview/README.md)。

## HD1完整輪廓、字型與像素戰鬥

[戰鬥比較工具](../../tools/build_fd2_hd1_battle_review.py)的`--ares-unclipped <compiled.json> --font <字型> --out <新目錄>`可重生相同母稿、比例與定位的原框內／完整輪廓比較；只做DRAFT診斷，不登錄正式圖源。現況與回覆範圍沿HD1主收據。

[字型與血條比較工具](../../tools/build_fd2_hd1_font_review.py)保留原尺寸外框，比較古典明體與明體／厚黑英數；使用者已選A古典明體，原型數值只供排版。完整HD矩形、明體／立體血條、B音效與蓋亞原版像素手繪的正式範圍見[61](61-modern-theme-runtime-spec.md#hd1完整輪廓與第二輪觀感回饋)。蓋亞使用`tools/build_fd2_character_battle_hd.py --pixel-art`，現況及可重跑配方沿[HD1主收據](../data/fd2-hd1-feedback-20261104.json)。

[龍人比例比較工具](../../tools/build_fd2_hd1_dragon_scale_review.py)依正式角色表的種族4選四名龍人，並列地圖及戰鬥本體首幀的100%／115%／125%來源縮放。以`--modern <私人素材包> --font <Noto TTC> --out <本人工作區新目錄>`重生；只供DRAFT比例取捨，不改清冊、方向、站位或規則，也不證明全動作與正式GUI通過。

使用者已選115%。[龍人清冊編製器](../../tools/build_fd2_hd1_dragon_scale.py)以`--catalog <已保存的基底清冊> --out <本人工作區新目錄>`建立可驗證候選，保留既有48張地圖與67張戰鬥PNG，只新增HD顯示比例；已選原型原圖另列私人來源。規格及驗收入口見[61](61-modern-theme-runtime-spec.md#龍人115顯示比例)，GPU共用矩形實作為[modern_hd_visual_scale.go](../../remake/cmd/fd2/modern_hd_visual_scale.go)。[四名龍人67幀Markdown總覽](/home/anr2/cht/fd2/work/hd1-feedback-20261106-r91/dragon-scale-runtime-r1/dragon-overview/README.md)按115%比例合成，完整圖源留在本機。

[龍人圖源與GPU拒收檢查](../../tools/test_fd2_hd1_dragon_scale.py)使用`--base-catalog <原清冊> --catalog <候選> --modern <候選包> --original-pack <原包> --lifecycle-root <本輪工作根> --out <新目錄>`，核48張落腳點、63張可見來源與四個原版透明節拍；錯比例及錯caller位移必須由實際PNG拒收。

- HD1原版像素手繪地表刷新：[READY契約](61-modern-theme-runtime-spec.md#hd1-pixel-terrain-refresh)、[配方](../../remake/assets/themes/modern/hd1-pixel-terrain-refresh.recipe.json)、[編製工具](../../tools/refresh_fd2_hd1_pixel_terrain.py)。

- HD1像素地表範圍與負向檢查：[獨立稽核工具](../../tools/audit_fd2_hd1_pixel_terrain.py)。

- 精簡工作區的隔離驗證素材：[覆蓋編製工具](../../tools/stage_fd2_runtime_overlay.py)，以唯讀原包、專案assets與指定清冊組合，輸出APPDIR可用的assets根目錄。

- 熾炎刀B火焰：[逐拍美術契約與驗收](61-modern-theme-runtime-spec.md#熾炎刀b火焰與逐拍火星)、[四母稿配方](../../remake/assets/themes/modern/hd1-fire-edge-refresh.recipe.json)與[候選編製器](../../tools/refresh_fd2_hd1_fire_effect.py)。沿既有v2明示HD矩形保留火舌，不新增獨立粒子時鐘；[完整GPU核對器](../../tools/verify_fd2_split_strike_gpu.py)與[錯件拒收](../../tools/test_fd2_split_strike_gpu.py)同驗原生描述子、來源、目的矩形及透明空拍。

- 熾炎刀B連續火星：[暫態呈現契約](61-modern-theme-runtime-spec.md#熾炎刀b連續漂浮火星)、[owner節拍與圖源裁切](../../remake/cmd/fd2/modern_hd_flame_embers.go)及[三畫質GPU抽樣](../../remake/cmd/fd2/modern_hd_flame_embers_test.go)。在既有Go Docker以verify_fd2_battle_surface_hd.py的--kind flame-embers-gpu重跑小貼圖／相機／透明度快取，完整split-game與獨立核對器加--require-flame-embers驗逐目標12拍及22顆火星；不新增原版或平台60fps聲明。

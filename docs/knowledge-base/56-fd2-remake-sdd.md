# 56 — FD2 remake 系統設計規格（SDD，2026-08-09）

地形、地圖人物、介面、事件61、控制與工具列依各自已結案收據保持已驗範圍。地形覆蓋依hd1_final_terrain_followup_20261103與[61](61-modern-theme-runtime-spec.md#hd1最後地形與前景)。完整HD1仍缺戰鬥正式入口及淒煌斬動畫，最新缺口與來源指紋依[58](58-fd2-exe-re-coverage.md#2026-11-04-玩家回饋與推廣片修訂)及[61「戰鬥指令入口稽核」](61-modern-theme-runtime-spec.md#戰鬥指令入口稽核)。人工觀感、逐章與平台由使用者接手，不取代未接功能。下列較早切片保留當批證據範圍，舊缺圖數不作現行停止線。

HD1地圖人物125組1455來源的已定Q版圖源與接線完成。66／74／75採使用者確認的三拍原圖例外，連同67保持未知身份，75橫向保持。本批18完整Game.Draw、九PNG、三次F2、59167核心點及39反例，普通十PNG、26頂層Go與21消費來源／416幀／19反例通過。只換六項、877保持；21新檔及10130舊美術保持。HD1素材與接線現況依58首列完成收據，人工觀感／逐章／平台由使用者接手。現況依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主收據hd1_final_static_followup_20261101。

戶外草、土、沙、水與石路已依定版風格刷新，原生輪廓、物件與規則保持。完整GPU及普通首章切換、走行取消、保存冷讀通過，README總覽及普通遊玩圖已更新。現況與來源依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及主收據`hd1_painted_ground_followup_20261029`；地形缺圖已清零，人工由使用者接手。

古金雙層對話框已接原生與一般故事、既有提示共用材質，F11介面與F2美術獨立。普通START到父王及首章保存冷讀相容通過；框內內容、原版介面與其他面板保持。現況與目前Go來源依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及主收據`hd1_gold_dialogue_followup_20261029`；本節接線已驗，完整戰鬥缺口依58首節，集中人工由使用者接手。

亞雷斯、哈諾、鐵諾與哈瓦特已依使用者定版換成大頭短身Q版，戰場與資訊窗使用新版圖源。哈瓦特另已改成成熟、威嚴的大鬍子造型。三組新增人物由受控繪圖核實，普通首章只驗完整候選載入與原有角色操作／保存相容性；Harvat受控投影不作能力值或自然加入證據。範圍依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)與主收據`hd1_harvat_mature_followup_20261029`；125組的正式地圖圖源與接線已完成，完整原版／HD1總覽已更新；逐人造型由使用者複核。

一般系統確認已接HD世界、DATO75頭像、字型、細框及選項，涵蓋END、離開、目前戰況保存／讀取與全軍移動。五caller的完整GPU／四組控制及普通END／NO返回抽樣通過；問句保留原文，YES／NO沿四語。現況與目前Go指紋依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及HD主收據`hd1_system_confirmation_followup_20261029`；地形／介面接線現況依58首列完成收據。

洞窟外緣新增16張圖並接兩圖32槽，README六圖總覽已同步。原生黑洞輪廓、128來源及六組完整繪製、目前Go指紋與正式搬移等價依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及HD主收據`hd1_cave_rim_followup_20261029`；地形與介面接線現況依58首列完成收據。

README新增六張代表地圖的同版受控總覽，保留像素區域。擷取、目前Go來源指紋及圖源上界說明依[61](61-modern-theme-runtime-spec.md)與HD主收據`hd1_map_overview_followup_20261028`；首章測試名冊包含蓋亞，不提升為正常戰役加入證據。

HD1範圍已定為地形、介面、獨立控制與完整工具列，歸入[里程碑1](https://github.com/wicanr2/fd2_re/milestone/1)。單列工具列已接獨立介面／美術、語系、字級、加速、全螢幕與雙組海報、漸層及淡入；城鎮人物、獨立介面、離城、整備背景／提示／名冊／狀態卡、計數文字／圖示與游標、酒店／教堂完整插畫與穩定框線、三商店21穩定模式、五種設施40來源服務圖示、11模式名冊Q版、裝備比較欄標籤、商店九種與教會六種列表開收框、四類穩定物品列表的類別／屬性／價格符號與教會復活費用符號、轉職／復活及三商店購買／裝備／販售確認開收、商店八種與教會三種回覆開收、三商店與教會服務主選單開收、金額框／貨幣符號及三店成功眨眼／閃光、教會復活寶石與閃白、寶箱物品／金錢確認及開收／回覆／ACK、標題三選項及四槽細框已接通，部分地表已按原生陰影輪廓接手繪素材；完整地形與介面已逐來源及消費端核對，現況依58首列。技術驗證與限制依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`hd1_title_interface_followup_20261103`；人工驗證仍由使用者接手。

HD1地形已接部分來源遮罩，洞窟石壁及部分地板已沿相同原生資料接到其他地圖。透明區保留已完成合成的原生或已登錄HD背景，既有LUT不重複套用；其餘缺圖與未知HD背景仍由#282追蹤。數量與目前指紋依[58](58-fd2-exe-re-coverage.md)、[生成覆蓋資料](../data/fd2-hd1-terrain-coverage.json)及HD主收據`hd1_cave_floor_followup_20261028`；不將來源上界、受控Game.Draw或單元測試當作逐章可達性。

HD接線與人工驗證已分工：使用者接手造型、逐章操作及平台人工試玩，這些不再阻擋接線完成。現有已登錄圖源與正式消費端、載入／缺件保護已核對；實際未製作地形與其餘介面仍列實作工作；海報現況依上述入口。唯一數量與限制依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)「HD1接線與人工驗證交接」，[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)為`hd1_wiring_handoff_20261028`。不宣稱全部HD1完成。

狀態致死已補明示章前低HP／中毒來源的正常鍵盤操作：首章退避／待機、END／YES、狀態死亡、途中F2、返回與章界保存新程序LOAD通過。僅驗狀態消費端，不證明正常取得中毒、章內存檔、自然難度或整章E2。唯一目前數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)，[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)為`status_death_normal_gui_followup_20261027`。正式遊戲未改，地形、地圖人物與介面的已驗接線保持；完整戰鬥缺口依58首節，集中造型／平台由使用者接手。

HD解碼圖片已補唯讀共享，當次讀檔／SHA、逐畫格尺寸與透明度、發布原子性保持。完整天空之鑰GPU／F2、蓋亞攻防與正常首章保存冷讀通過；數量、CPU儲存與程序記憶體分列於[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)為`battle_decoded_storage_followup_20261027`。集中造型與平台仍待。

戰鬥同畫面重用已通過完整RGBA與失效邊界驗證，正式首章攻防確有重用，普通返回、F2、保存冷讀與蓋亞完整Game.Draw回歸通過。規則、演出節拍、音效與存檔保持。唯一數量、記憶體限制與分級依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)為`battle_frame_reuse_followup_20261027`。集中造型與平台效能仍待。

正常END反擊已補目前程式的實圖核對：敵方發動、我方反擊的角色／owner與攻擊圖源相符，普通攻擊自然返回、F2、章節邊界保存與新程序LOAD通過。測具戰後強制選索爾的錯誤斷言已修正，沿原生Z選取可行動者；同程式、來源與seed重跑通過，正式選人規則不變。快取owner的結構覆蓋另有可重跑AST索引。唯一數量及限制依[58](58-fd2-exe-re-coverage.md)，契約與入口依[61](61-modern-theme-runtime-spec.md)，[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)為`normal_counter_followup_20261027`。集中造型仍待。代表性效能已補有界CPU profile與同owner執行緒觀測，顯示軟體繪圖佔主要CPU樣本；2／4／8CPU資源實驗保留原始結果，沒有硬體GPU或平台通過聲明。未證實的繪圖優化已撤回，正式規則、時序與素材保持。CPU定位與各配額條件依同一主收據`battle_cpu_diagnostics_followup_20261027`；目前程式與來源清冊依`battle_decoded_storage_followup_20261027`，先前兩輪依`battle_performance_followup_20261027`保存。

音速刃已補受控章前組隊來源的普通鍵盤選人、十字目標、取消、施放、途中F2、自然返回與章節邊界保存／新程序LOAD；唯讀共用owner標記改讀正式指令ID。正式JOIN與升級writer取得技能，未直接授予或改章內規則。實際HD斬擊核對通過，跨相位觀測不當完整畫格證據。唯一數量及限制依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主收據為`command30_normal_gui_followup_20261026`。完整戰鬥HD與集中人工／平台仍待。

回復術13～16已補上既有第23章存檔的正常選人、取消及施放驗證，另一次施放驗途中F2；HD光環、綠字、唯一扣MP邊界、返回地圖及新程序保存冷讀通過。來源全員滿血，僅證明演出與滿血上限；不新增原版動態、正回復量或完整章節聲明。現況數量依[58](58-fd2-exe-re-coverage.md)，規格依[61](61-modern-theme-runtime-spec.md)，主收據為`heal_normal_gui_followup_20261026`。地形與介面已驗接線保持；戰鬥缺口依58首節，集中人工／平台由使用者接手。

HD1目前優先完成正式接線。戰場資訊四面板已接細框、數字、標題與條件文字，原生開收位置保持，矩形外保留HD地圖。完整GPU與普通鍵盤開關、F2、保存冷讀通過；原生地圖HUD及共用面板圖示保持已驗範圍。唯一數量依[58](58-fd2-exe-re-coverage.md)，規格依[61](61-modern-theme-runtime-spec.md)，主收據為`system_info_hd_followup_20261026`及`hd1_release_integration_20261026`。資訊窗四語內容、兩主題正常開關與保存冷讀已補驗，來源依主收據`system_info_locales_followup_20261026`；介面與地形接線已完成，集中人工／平台由使用者接手，沒有新正式版發行。

共用物品列表的+AP／+DP／+HP／+MP及指令頁-MP已接HD，沿原生資料、緊密排列與三區位移裁切，完整預檢後才切換主題。兩條完整Game.Draw及八格四類／十二指令／空列補樣、原生控制、F2、交易與JSON保存冷讀通過，限定CONFORMED-SCOPED／RUNTIME-E1。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的item_row_labels_followup_20261026。分類／裝備及角色狀態圖示、地形／介面／工具列的HD1接線現況依58；HD2另期，正常／人工／平台由使用者接手。

共用物品／狀態上框的十個固定標籤、兩斜線與HP／MP條已接HD，保留原生數值、來源色、位移及裁切。28項Go、兩條完整Game.Draw及33張PNG通過，範圍為CONFORMED-SCOPED／RUNTIME-E1；物品列縮寫現況依本頁新摘要；分類／裝備圖示與其他介面仍待。來源與單一數量見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的item_panel_values_followup_20261026及[61](61-modern-theme-runtime-spec.md)。

到期提示與戰後物品／金錢訊息的共用HD框線現採定版古金材質，保留原生位置、字區與開收流程。現況依58、61及主收據`hd1_gold_dialogue_followup_20261029`；前版三實體像素灰綠框保留於`battle_dialogue_chrome_followup_20261026`作歷史來源，不再限制HD框色。

狀態效果到期的提示已接同次HD世界、480頭像與Noto文字，新增六則四語內容；原生倒數、扣血／死亡順序、Draw確認、恢復與一次續行保持。限定CONFORMED-SCOPED／RUNTIME-E1，使用明示建構的狀態與角色欄位；未新增正常取得狀態或PLAYER-E2。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與永久驗證器依[61](61-modern-theme-runtime-spec.md)，來源為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的transient_expiry_hd_followup_20261026。其他介面／HD2／工具列與集中正常／人工／平台仍待。

共用戰鬥面板的框、分隔線與HP／MP條已直接以六倍解析度繪製，限定CONFORMED-SCOPED／RUNTIME-E1／NORMAL-GUI。當次色盤、凍結HP、原生來源、字區、層序及捲動保持；全部十六來源入口與十二完整流程、223全畫布獨立合成及十五反例通過。首章普通攻防、自然返回、F2與保存／新程序LOAD通過。唯一數量與範圍依[58](58-fd2-exe-re-coverage.md)，契約及工具依[61](61-modern-theme-runtime-spec.md)，主收據為battle_panel_chrome_followup_20261026。完整介面、HD2、工具列其餘控制與全部HD後集中人工／平台仍待。

首章寶箱開合與兩種小石塊已接入既有稀疏HD地形。初始地圖之外的開箱圖源，沿已閉合0x12263 writer實際重生；完整來源GPU與閉箱／開箱Game.Draw／F2、單次更新、來源及登錄拒收、舊地形相容性與完整私人包已驗。普通標題LOAD、方向鍵取景、F2、面板及保存／新程序LOAD已通過，正常取寶待集中抽驗。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約及重跑依[61](61-modern-theme-runtime-spec.md)，主收據為props_followup_20261025。其他地形、HD2、完整介面／工具列及集中人工／平台保持未完成。

首章陰影、土脊與石路已接入手繪稀疏HD地形。完整來源GPU、原樣Game.Draw／F2、來源與暗部拒收、登錄原子性及實檔清冊通過；舊底材與水岸重編逐byte保持。普通標題LOAD、方向鍵取景、F2、面板、保存及新程序LOAD已通過；未抽本批攻擊或戰後返回。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)，主收據為relief_followup_20261025。私人同步已補普通副本的相同內容跳過；初次mtime變更如實揭露。地形與介面接線已驗；完整戰鬥缺口依58首節，集中人工／平台由使用者接手。

水面、沙地與首章全部實際使用的草沙／沙水交界已接既有144稀疏地形。來源與完整GPU、F2、拒收、清冊及首章普通北岸取景／面板／來源槽冷讀通過；既有兩材質模式重編逐byte相同，純草模式回歸保持。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)，主收據為shore_followup_20261025。其他地形、HD2、完整介面／工具列與集中人工／平台仍待。

已接HD且有目前原版證據支持流程一致的絕招，維持已驗範圍，過期停止線直接刪除。傷害公式後續可調整，原版預設保留；需求與驗收方向見[61](61-modern-theme-runtime-spec.md)及[#278](https://github.com/wicanr2/fd2_re/issues/278)。

蓋亞v2已補現行圖包的第23章普通鍵盤進軍、攻擊、死亡演出、戰後及保存新程序LOAD，限定CONFORMED-SCOPED／NORMAL-GUI。實際PNG辨認待機／蓄力／出拳的相容圖源，沒有把audit索引當唯一畫格。README舊版圖已替換；原版、規則、素材與保存格式未改。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)及HD主收據`gaia_v2_normal_followup_20261025`。#268的造型人工確認保持開啟。

蜜蒂音速刃的既有玩家入口已補入原生／HD共用分段打擊播放器。固定growth18→learn5的Lv2授招反證舊ID30停止線；四格保存游標、正式確認、依序HP／MP、缺件回復及存檔冷讀已受控驗證。這是RUNTIME-E1，完整正常玩家、原版動態、音訊聽感與人工／平台仍待集中驗收。唯一目前狀態依[58](58-fd2-exe-re-coverage.md)，READY契約與重跑入口依[61](61-modern-theme-runtime-spec.md)，證據為[取得與播放紀錄](../data/ida/fd2_command30_player_acquisition_20261025.json)。28／31停止線及正式保存格式保持。

單列頂端浮出工具列已接入正式啟動入口，主題／語系按鈕沿既有F2／F4閘門，遊戲及HD最終層不平移。顯隱、觸控所有權、四語字界、真實滑鼠與說明頁阻擋、完整保存bytes及固定列相容回歸通過，限定CONFORMED-SCOPED／RUNTIME-E1。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的floating_toolbar_followup_20261025。其餘工具列控制、地形／HD2／完整介面與集中正常／人工／平台仍待。

共用死亡動畫已補齊同次地圖23背景及HUD邊界，限定CONFORMED-SCOPED／RUNTIME-E1。原生姿勢／B段／最後重畫先恢復stage；HD前25拍不另疊穩定HUD人物，最後才恢復。事件、普通擊殺與完整狀態訊息caller、F2／返回及舊一般地圖逐RGB診斷通過。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的death_stage_hd_followup_20261025。混合反擊正常可達性仍未知，守衛保持；地形與介面接線已驗；完整戰鬥缺口依58首節，集中正常／人工／平台由使用者接手。

滿背包獎勵的問句、逐字放棄回覆與八槽選擇器銜接已接HD，限定CONFORMED-SCOPED／RUNTIME-E1。沿既有原生規則與密封背景，HD字型、480頭像、F2與返回保持同一流程；物品仍只在選擇器關閉後替換。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的full_inventory_reward_hd_followup_20261025。對話細框現況依HD主收據full_reward_chrome_followup_20261026；滿背包YESNO已接四語HD選項，依full_reward_confirmation_followup_20261026；共用物品／狀態三區細框依item_panel_chrome_followup_20261026；其餘確認caller、圖示及介面已依58完成接線；其他提示／HUD、地形與工具列的本節接線已驗，完整戰鬥缺口依58首節；HD2另期，集中正常／人工／平台由使用者接手。

戰後物品／金錢成功訊息已接上同次地圖23背景，限定CONFORMED-SCOPED／RUNTIME-E1。沿既有密封場景保存原生before-acted來源，每次F2驗簽章、原生重組與面板底圖。完整開框／等待／關框、文字與480頭像裁切、結算、原圖控制組及HD返回通過。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的reward_message_stage_hd_followup_20261025。原版RE與規則保持，沒有新素材／清冊；滿背包問句現況依本頁新摘要，其他提示／HUD、地形、HD2與全部HD後集中正常／人工／平台仍待。

移位物品的雙段單位轉場已保留同次地圖23背景，限定CONFORMED-SCOPED／RUNTIME-E1。每段各自封存stage、地形及LMI快照；F2即使已有快取也重驗背景。兩種18／24列順序的完整Game.Draw、獨立CPU條帶、結算與HD返回，以及普通地圖／故事caller回歸通過。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的unit_present_stage_hd_followup_20261025。原生背景writer經狹義IDA複核，未重跑FD2.EXE；其他可達消費端、地形、HD2與全部串接後的集中正常／人工／平台仍待。

指令10～12的基準底圖、結果與11／12前奏已接同次地圖23背景，限定CONFORMED-SCOPED／RUNTIME-E1。前奏原生重組先恢復staging，前底圖與AI最後重繪各自密封來源，F2重驗；三張衍生surface保留原始地形取樣。完整矩陣、私人兩端抽樣、AI入口、原子拒收及一般地圖回歸通過。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的commands1012_stage_hd_followup_20261025。未重跑FD2.EXE，城堡及框線仍為像素；其他消費端與全部HD後的集中正常／人工／平台仍待。

回復13～16已接同次地圖23背景快照與整張HD徑向遮罩，限定CONFORMED-SCOPED／RUNTIME-E1。中段停格保留第九張，原生來源、HP／MP／RNG及一次續行已驗；冷來源缺失與晚期重繪失敗原子回復。正式完整矩陣與私人兩端抽樣、F2、AI入口及既有一般地圖／共用徑向回歸通過。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的heal_stage_hd_followup_20261025。城堡及框線仍為像素；未重跑FD2.EXE，不新增正常玩家或平台聲明。其餘凍結消費端與全部HD後的集中驗收仍待。

玩家第9號法術已接同次地圖23手繪背景，完成受控命中／MISS全流程、F2、來源隔離與原子拒收。來源及唯一數量依[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)與HD主收據player9_stage_hd_followup_20261025；其他凍結消費端及集中正常／人工／平台仍待。

物品地圖演出已接入HD，限定CONFORMED-SCOPED／RUNTIME-E1。範圍為AI回復及玩家／AI傷害、三種特殊效果；原生結算、道具消耗與保留、RNG、Draw確認、尾停及一次返回保持。玩家type5/13仍走既有直接結算。MISS佇列依既有原版十六進位表修正，像素與HD模式皆改用正確字母，來源及實際消費端已回歸。共用compound場景新增同次地圖23背景快照與來源簽章，四召喚及狀態法術來源回歸通過。兩包完整Game.Draw、F2及相同畫面已驗，來源與數量依[58](58-fd2-exe-re-coverage.md)、契約依[61](61-modern-theme-runtime-spec.md)及[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的item_map_hd_followup_20261025。美術與RGB映色為近似，未重跑FD2.EXE；凍結消費端的HD1接線現況依58，正常／集中人工／平台由使用者接手。

天空之鑰的FDOTHER34人物／元件與ANI0近景已接入HD，限定CONFORMED-SCOPED／RUNTIME-E1。原生鏡頭、等待、色盤閃白／還原、尾段與一次續行保持，兩包完整Game.Draw／F2及原圖主題控制組通過；來源拒收、凍結世界與交易回復、共享地圖／故事回歸保持。地圖20地形與介面框線仍用像素，金鎖仿射與早期縮遠延拓屬美術近似。本批未重跑FD2.EXE，不新增正常玩家、每frame或硬體時鐘聲明。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的sky_key_hd_followup_20261025。其餘凍結caller、地形／HD2／完整HUD仍待；工具列現況依本檔入口，人工與平台由使用者驗證。

地圖23的FDOTHER42特殊背景已接入手繪HD紋理，限定CONFORMED-SCOPED／RUNTIME-E1。循環列位移、地形遮罩與當次DAC下的HD人物／HUD人物顏色同時接入，原生排程、規則及保存保持。兩包各300次完整Game.Draw、6次F2與兩段各一次續行通過；八張跨包PNG與完整收據相同，舊列位移四流程及十二張PNG保持。這是受控角色與實際map23資料的重製端驗證，未重跑原版執行器。天空之鑰現況依58對應列；其他凍結caller來源、地形與HUD的HD1接線現況依58；HD2另期；工具列現況依本檔入口，人工與平台由使用者驗證。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的special_scene_hd_followup_20261025。

既有0x24618的九階徑向、停留及baseline DAC加亮已接HD，限定CONFORMED-SCOPED／RUNTIME-E1。凍結同次地圖、selector、LUT與原生work歷史，逐byte重建後規劃HD；GPU調色以baseline的delta/63飽和加亮，alpha保持，屬明示顯示近似。兩包完整Game.Draw／F2、原圖主題控制組、一次返回及跨包畫面通過；原有故事走位、入場與返回畫面保持。沒有新美術、規則或保存欄位，原版執行器未在本批重跑。0x24B4D現況依58對應列；其他特殊背景的HD1接線現況依58，正常／集中人工／平台由使用者接手。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的indexed_transition_hd_followup_20261024；前批故事收據各自保留。

共用單位消失／出現轉場已接HD世界與光形，限定CONFORMED-SCOPED／RUNTIME-E1。玩家23正式確認後完整調色、消失、出現與MP／Acted結算，以及戰場staging待啟動焦點、各階段F2、原單位／RNG／work／VGA控制組均通過。故事呼叫者已接同一預檢，沿原生回歸，不新增故事GPU或正常玩家聲明。正式及私人實檔包的完整畫面相同；舊主題缺整組時可回退原圖光形，部分宣告仍拒收。原生排程、保存與規則保持。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約及重跑依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的unit_present_hd_followup_20261024。其餘效果、完整HUD與正常／集中人工／平台仍待。

HD2的斜角站姿戰場、單列浮出工具列與雙側海報已建立公開設計基準。海報已沿選定原稿接入HD1正式Go，漸層及淡入的必要技術檢查依上述入口；HD2戰場圖源仍待。使用者已增列HD-2D為第四主題，操作介面原版／HD獨立，共八組合；人物風格與正式接線仍依61「四種美術主題」的DRAFT，不把原型當成遊戲完成。既有HD主題的地圖資訊窗人物已補接高解析圖源，範圍依58及61的HUD人物切片。入口依[61](61-modern-theme-runtime-spec.md)、[設計清冊](../data/fd2-hd2-concept-design-20261024.json)及[58現況](58-fd2-exe-re-coverage.md)，不外推遊戲完成。

狀態法術的既有HD地圖接線與191～229光效已接入正式主題，限定CONFORMED-SCOPED／RUNTIME-E1。圓環及兩色菱形沿未修改手繪母稿，保留原生位置、孔洞、亮度節拍、失敗提示與25無數字成功；逐來源GPU、正式與私人實檔流程、F2、原單位／RNG及一次續行通過。舊763主題保持原生光效回退。私有白名單已同步，舊資產逐SHA保持；分量材質、羽化及調色是明示美術近似。本段為較早接線；玩家23完整兩段轉場依上列新切片。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約及重跑依[61](61-modern-theme-runtime-spec.md)，證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的modifier_tail_art_followup_20261024與較早modifier_map_hd_followup_20261024。其他owner、完整HUD與集中正常／人工／平台仍待。

四召喚尾段原先缺少的77份可見LMI光效已接入正式HD圖包，限定CONFORMED-SCOPED／RUNTIME-E1。雙側四語完整Game.Draw沒有可見LMI原生回退，保留F2、結算／RNG與一次返回；舊主題仍可原圖回退。母稿材質、原生輪廓支撐、羽化與亮度屬明示美術近似。正式與獨立素材包已驗，已登錄素材同步私人白名單庫。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約及重跑依[61](61-modern-theme-runtime-spec.md)，主收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的compound_tail_art_followup_20261024。其他效果owner、完整HUD、未知來源及集中正常／人工／平台仍待。

一般指令0～8與敵方9的戰鬥背景及台座已接入HD，限定CONFORMED-SCOPED／RUNTIME-E1。當幀來源須匹配原始或11～15查表後的全部可見像素，再原子附加；HD以既有四色差近似處理查表並保alpha。合法雙側／AI9單側完整Game.Draw、變色、F2、原交易及返回通過；AI9非法側維持拒收，全透明TAI3維持原生空白。沒有新美術或清冊／保存欄位；其餘效果尾段、HUD及集中正常／人工／平台仍待。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)及[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`ordinary_scenery_followup_20261024`。

四種召喚32～35的戰鬥背景及可選台座已接入既有HD圖源，限定CONFORMED-SCOPED／RUNTIME-E1。前導保留台座滑入、其餘戰鬥幀原子拆出背景／台座，原生base逐byte重組相同；八個雙側完整Game.Draw、實際RGB、F2、原交易與返回及原生入口回歸通過。fixture選固定控制表已有圖塊，不改原生控制表；HD扣色／插色沿既有近似。沒有新美術或清冊／保存格式；一般指令LUT依後續切片；其餘尾段圖源／其他效果、HUD及集中正常／人工／平台仍待。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與重跑依[61](61-modern-theme-runtime-spec.md)及[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`compound_scenery_followup_20261024`。

戰鬥面板的高解析Noto文字已由物理攻防延伸至法術、分段打擊與四種召喚，限定CONFORMED-SCOPED／RUNTIME-E1。逐次raw姓名、typed數值、原生source、層序、色盤及捲動裁切保持；正式Game.Draw、各階段F2、交易／RNG、物理回歸與獨立合成拒收已驗。沒有新美術或保存欄位；本段為文字切片，框線與血條現況依本頁新摘要；其餘背景caller／效果及集中正常／人工／平台仍待。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約與工具依[61](61-modern-theme-runtime-spec.md)，證據見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`command_panel_text_followup_20261024`；先前物理切片依`battle_panel_text_followup_20261024`。

森林內部／海岸的背景與台座已接共用物理，限定CONFORMED-SCOPED／RUNTIME-E1。兩包八完整攻防、24次F2、56跨包PNG相同、原生重組與來源GPU、舊來源及正式載入通過；原框、層序、聲音／節拍與規則保持。數量只見[58](58-fd2-exe-re-coverage.md)，重跑與手繪近似依[61](61-modern-theme-runtime-spec.md)及[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的forest_coast_surface_followup_20261024；其他來源／caller及正常／集中人工／平台仍待。

戰後物品／金錢成功訊息已接HD世界、清晰文字與480頭像，限定CONFORMED-SCOPED／RUNTIME-E1。四項驗證批次通過，含兩完整Game.Draw共26拍／26次F2、開收框及restore、金額數字、原生獎勵交易與HUD回交。使用受控頭像／獎勵值，正常玩家及人工／平台仍待；清冊與素材保持，依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的reward_message_hd_followup_20261023及[61](61-modern-theme-runtime-spec.md)。

指令13～16回復的前導、淡藍環、HD輪廓閃光、綠色數字與等待已接入，限定CONFORMED-SCOPED／RUNTIME-E1。兩包各八完整Game.Draw、88次F2、一次結算／續行與四指令非空HD地形變色通過；48張跨包畫面SHA相同。固定種子7與受控記錄／角色位置明示，未新增正常玩家、原版RGB或PLAYER-E2。其他效果／指令owner、背景／台座／HUD與集中正常／人工／平台仍待。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的heal13_16_map_hd_followup_20261023。

BG_004森林背景與TAI_004透明草地台座已接入一般共用背景物理戰鬥，限定CONFORMED-SCOPED／RUNTIME-E1。兩側預備、主攻／反擊、restore與既有DAC沿同次圖源呈現，保留F2及原HP／RNG／一次返回。兩包完整主題、來源拒收、獨立GPU及七項舊路徑回歸已驗；面板、其他背景／台座／捲動／指令caller仍待。這是受控攻防fixture，未新增正常玩家、原版RGB或PLAYER-E2聲明。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源及重跑依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的tai004_physical_followup_20261023。

指令10～12的60幀地圖取樣與11／12十輪前導已接入HD，限定RUNTIME-E1。正式及獨立素材包各驗三指令命中、MISS、雙目標、22張結果與500ms hold；F2、MP／HP／RNG／Acted及一次續行保持。四surface沿原固定小數表取樣HD子像素，徑向LUT沿原生範圍，以既有四色差近似接入手繪地形。缺件／尺寸原子拒收、非空HD徑向變色及舊2189A／敵方10／玩家9／死亡回歸通過。沒有新增素材、規則或保存格式。其他效果／地圖回復／背景／HUD、正常玩家與集中人工／平台仍待。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的commands10_12_map_hd_followup_20261023。

前批玩家9的40來源與完整地圖演出保持，依同份主收據player9_map_hd_followup_20261023；地圖取樣與原LMI效果分開驗證。

敵方指令9既有31來源、119幀與完整Game.Draw／F2收據保持，依同份主收據command9_battle_hd_followup_20261023；玩家地圖效果與敵方大型效果分開核對。

上一批十五種圖源的33個圖庫284幀已接入，限定RUNTIME-E1。兩包完整來源GPU、230個攻防／待機與34個施術本體核心、18個特效及兩個原空拍的實際Game.Draw核對通過；十四攻防、四普通0與135僅待機均保留適用F2、HP／MP／RNG、淡出及一次返回。319編製反例、55接點與五錯根、48特效及28施術反例、八閃色遮罩、兩包完整主題冷預檢與三項等價alpha掃描回歸，共三十項必要Go檢查通過，無SKIP或OOM。50新原RGBA與11既有來源依SHA保存，原框、描述子、延遲、命中與音效標記保持；姿勢、衣物、光形及裁切近似明示。正常玩家、集中人工及平台仍待，不新增原版parity。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的remaining_figani_33_followup_20261023。

BattleFig41／42／43持杖人物完整來源已接入；兩包來源GPU、全部物理Game.Draw核心、F2／返回、編製守衛及兩包玩家／AI原子預檢通過。原框、節拍、單次命中及聲音參數、規則與保存保持；共用姿勢、人物／杖長比例與握手近似明示。母稿alpha254沿既有>=250契約，正常LANCZOS成品保持255，沒有量化或放寬門檻。正常操作與人工依全部HD後集中，未新增原版parity。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的staff41_42_43_followup_20261022。

BattleFig38／39騎兵與40遠射手完整來源已接入；候選及精簡包的全幀來源GPU、三組物理Game.Draw、F2／返回、編製及飛矢反例、兩包玩家／AI原子預檢通過。原框、離場／飛矢分段、命中標記、規則與保存保持；共用姿勢、馬／武器比例、握手與光弧近似明示。正常操作與人工依全部HD後集中，未新增原版parity。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的riders38_39_archer40_followup_20261022。

BattleFig35斧盾與36／37騎兵完整來源已接入；三組全部Game.Draw核心、來源GPU、F2／返回、編製反例及兩包玩家／AI原子預檢通過。原框、節拍、命中、規則與保存保持；共用姿勢、馬與長柄武器比例、窄光弧及分段槍影近似明示。正常操作與人工依全部HD後集中，未新增原版parity。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的shield35_riders36_37_followup_20261022。

BattleFig32／34劍士的指令24／29完整HD演出已接入，包含原生空拍、背景轉場與多目標續行。雙側來源矩陣、全部最終GPU／F2、兩包缺件及晚期回復、原MP／HP／RNG與一次續行通過。原77幀來源／物理證據保持，普通0雙marker仍拒收；本批不改美術清冊、規則或保存。指令24／29的受控演出接線已驗，正常入口缺口依58首節，正常操作及人工造型由使用者接手。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，主證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的split_strikes24_29_followup_20261022。

BattleFig28／29／31完整拳擊與短杖圖源已接入；三組全部Game.Draw核心、來源GPU、F2／返回、來源拒收及兩包缺件原子性通過。袍身／光弧比例、共用姿勢與碎光形狀近似明示，三個零header不補造；不新增正常玩家或原版parity聲明。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的monks28_31_mage29_followup_20261022。

BattleFig25／27完整圖源已接入；候選及runtime-only來源GPU、兩組物理Game.Draw／F2／返回、原生空拍、來源拒收及兩包缺件原子性通過。姿勢／尾光與光寬近似保留，77第三銀行另通過指令0測試場景全部八幀，不新增原版玩家技能可達性或普通玩家聲明。唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的ninja25_winged27_followup_20261022。

使用者2026-10-21定案先查明測試被終止的原因，再完成全部HD接入，最後集中人工確認回報。
普通2／3／7／8人物已沿同次producer接入，保持數值、亂數、聲音與保存格式；正常2／8已有收據，
3／7及剩餘人工範圍留待最後。BattleFig110三組人物也已正式登錄，母稿共用與來源勘誤如實記錄。
普通6人物與七種packed變色亦已接入，採既有四近鄰RGB色差近似，保留alpha；原indexed與owner規則保持。
完整繪圖／F2、結算與施術核心自動驗證通過，正常操作與人工確認待最後。
普通0～8的十八項FDOTHER效果入口與兩銀行原子預載也已接入；晚期缺件及F2故障注入通過。效果美術沿58的普通法術特效與火龍切片，包含32／33。
全套Go的原失敗已由核心MEMCG事件及受控重跑確認為測試容器OOM；標準配額下的主程式回歸通過。
唯一數量及未完成範圍依[58](58-fd2-exe-re-coverage.md)，規格與執行順序見[61](61-modern-theme-runtime-spec.md)。
來源集中於[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的ordinary_remaining_hd_followup_20261021、
winged110_battle_followup_20261021、ordinary6_hd_followup_20261021及hd_integration_order_20261021；自動通過不當作人工或原版parity。
效果入口結果見同份主收據ordinary_effect_banks_followup_20261021。
BattleFig3斧兵的十幀亦已正式接入，完整攻反擊／F2／返回及實圖核心通過；母稿共用、裁切與未知細線差異明示，
正常操作及造型人工確認集中最後。來源為同份主收據axeman003_battle_followup_20261021。

約拿BattleFig21與希爾法BattleFig24沿原17幀正式登錄，65／74零header不補造。完整Draw／三階段F2／返回DAC及runtime-only最終PNG bytes一致；正常章23近戰、返回與章節邊界保存冷讀通過。希爾法使用已核對的章前AP+0強化槽，避免在抽樣前把目標反擊清除；116號故事HD頭像及正常劇情已由captain116_battle_followup_20261021補齊；隊長主動攻擊正常GUI仍待。原矩形、marker、規則與保存格式保持；原版逐幀及整章E2不由此推定。
來源見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的cleric_party_battle_followup_20261021，唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。


洛娜BattleFig5的15／16待機、旋槍／前刺及弧光已沿原21項描述子正式登錄，17固定零header不補造。
完整Draw／F2及正常第九章兩次移動／END後原地攻防、返回與邊界冷讀通過。驗證控制器允許正式可達集合中的自己原格，遊戲規則不改。
二銀行分層以--layered明示，中間alpha沿既有來源契約，最終完整PNG仍必須255核心；母稿RGBA保持，鞋底少量裁切明示。
來源與限制見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的lorna5_battle_followup_20261020；唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。


僧侶BattleFig93的279／280待機／攻擊圖已沿原六幀正式登錄，281固定零header不補造。
完整Game.Draw、F2及返回色盤通過；第九章三次正常移動／END後射擊93、自然返回、F2與章節邊界冷讀通過。
普通PNG只證目標待機，完整揮杖限fixture。13／14回復既有caller走地圖transition及FDOTHER5／6，沒有FIGANI人物銀行；
本次普通玩家抽樣未涵蓋地圖回復特效。回復HD的受控驗證依58對應列，不新增施術owner；本段抽樣的正式Go來源與規則未改，章前強化政策及無章內注入明示。
來源見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的sage93_battle_followup_20261020，唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。


普通指令1的HD人物現沿同次indexed producer保留來源，包含前導、施術、目標／轉場與共同尾段。
雙側多目標來源重組、完整Game.Draw／五階段F2、MP一次／HP八段／一次續行、缺件原子性及20套件Go通過。
第11章正常進軍繞路後，悠妮指令1與指令0回歸、取消／原地施法／返回、F2及章節邊界新程序LOAD通過。
FDOTHER19／21仍為像素，章前建構／加血明示；不提升原版parity、自然難度或整章E2。
來源與實圖依[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的 command1_hd_followup_20261021，數量依[58](58-fd2-exe-re-coverage.md)。

魔法師BattleFig90的270／271／272三組人物圖已沿原描述子正式登錄。普通指令4／5追加同次呈現的來源，
沿既有owner、層序、DAC與Draw確認，不改MP／HP／RNG或正式保存規則。
完整物理／施術Game.Draw與F2、缺件原子性，以及正常章9三次前進END、指令5施法、希莉亞射擊、
返回、F2及章節邊界冷讀通過。正常施法及受擊核心由同份收據分別核對；背景／法術仍可為像素。
來源見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的caster90_battle_followup_20261020，
唯一數量與剩餘範圍依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。
章前HP強化、七母稿共用與原型拒收保持揭露，不宣稱自然難度、原版parity或整章E2。

普通指令0的人物HD已接入既有前導、施術、目標與尾段，沿原始marker、DAC與Draw確認，不改正式數值規則。
完整階段／F2、缺件原子性及首章普通原地施法、取消、返回與章節邊界冷讀通過；普通特效仍是像素。
F5／LOAD重建章節入口，不保存本次魔力消耗或敵方血量。90及普通4／5已由上列後續驗證補上，其他普通指令與HD1接線現況依58完成收據。
來源見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的ordinary_command0_followup_20261020，
驗證數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。

突擊騎兵FIGANI249／250共12幀已沿原矩形正式登錄，251零header不補造施術。
完整同次Draw、三階段F2與64／65 DAC通過；普通章9五次END、敵方攻擊、希莉亞射擊83、返回及章節邊界冷讀通過。
本體40張含37 END／3待機，金光組8張含3重擊／5待機，兩組30項錯配反例拒收。
首版低姿勢腳底與槍尖比例不合而拒收，第二版重繪後12幀高覆蓋裁切全0。
測試控制器明示進軍上限擴0..6，預設0；正式Go規則、排程與保存格式保持。
來源、章前強化政策與限制見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的knight83_battle_followup_20261020，
唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。

弓手FIGANI261／262共19幀已沿原框正式登錄。完整同次Draw、離場F2、64／65 DAC與一次續行通過。
第九章普通兩次END敵方射擊、希莉亞射擊87、正常掉落ACK、返回、F2及章節邊界新程序LOAD通過。
本體22張含17張END／5張受擊待機，灰綠組14張含9張飛矢／5張待機；15項錯配反例拒收。
來源有章前HP強化，章內無注入；七母稿共用、原空白262:9與兩個待機各1像素裁切明示。
成功掉落訊息另有rewardMessage owner，唯讀audit補兩欄位，GUI依owner正常ACK；不改規則、排程或保存。
來源與限制見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的archer87_battle_followup_20261020，
唯一數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。

鎧甲武士FIGANI234／235共8幀已沿原框正式登錄。第九章普通兩次END、敵方攻擊／反擊、自然返回、F2及保存冷讀通過。
完整Draw八張及三階段F2保持；END14張、反擊47張、劍光3張符合核心，十項錯配反例拒收。
四母稿共享姿勢與抬劍頂邊裁切明示，數值規則及保存格式不變。首輪END待機擷取落後被拒收，
擷取器新增明示每幀最多兩張取樣，預設仍一張；原有嚴格像素門檻保持，第二輪通過。
來源與限制見主收據heavyknight_battle_followup_20261020，目前數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)。

原生商店購買後立即裝備，現沿既有`EquipNativeCompactSlot`保留未使用原始格的旗標與殘留值。
修正前普通購弓F5及正式生命週期回歸均證實兩個0x80旗標被清零；修正後29項商店回歸、
同源正常購弓／立即裝備／F5／出發與射程通過。pending候選與原子拒收保持，格式及數值規則不變。
來源及前後保存見主收據`bekwei_battle_followup_20261020`，契約見[61](61-modern-theme-runtime-spec.md)。

瑪琳與凱麗沿既有FIGANI原框圖源契約接入HD，正式規則、繪製路徑與保存格式保持。
完整修改fixture與第九章章前HP校準來源的普通攻防、返回、F2及邊界冷讀分組驗證。
測試擷取補收既有departure工作；非零header必須有離場F2，不能只靠body樣本通過。
貝克威後續已正常購弓、出發及炮擊，返回／F2／保存冷讀與實際圖源通過，21幀正式登錄。
前批背景拒收源於帶短劍的建構槽；一般混合header能力仍沿[#265](https://github.com/wicanr2/fd2_re/issues/265)查證，
不推定原版可達性。契約見[61](61-modern-theme-runtime-spec.md)，
唯一正式現況仍依[58](58-fd2-exe-re-coverage.md)。

第二章村民FIGANI399／402的待機圖已沿原描述子正式登錄，攻擊及施術的零header來源保持為空。
編製器只在兩項固定零header證據均成立時接受單圖庫配方，既有雙圖庫契約保持。
正式Go呈現與保存格式沒有變更；修改測試場景的完整待機與普通END實際圖源分組驗證。
GUI容許同次明示兩位待機目標，也容許沒有接戰的換手；所有實際戰鬥仍須有HD呈現，
完整GUI及圖源收據仍要求實際END樣本。來源槽、停止線與拒收契約見[61](61-modern-theme-runtime-spec.md)，
唯一現況依[58](58-fd2-exe-re-coverage.md)。

哈諾戰鬥圖組與第二章兩張故事表情沿既有圖源契約正式登錄，沒有更動Go規則或保存格式。
本批從正常教會復活來源建立章前HP校準槽，再用普通按鍵驗攻防、自然返回、F2與章節邊界冷讀。
HP校準只供流程與美術抽樣，不當作自然能力、存活、傷害、AI選目標或新整章E2。
GUI可選單場模式仍需完整返回及保存，預設兩場不變；契約見[61](61-modern-theme-runtime-spec.md)，
目前覆蓋及私人同步依[58](58-fd2-exe-re-coverage.md)。

蓋亞大型戰鬥圖沿既有原矩形及已核准厚甲造型正式登錄，沒有擴框或變更Go規則／保存。
普通第三章的攻防、F2與章節邊界保存由完整按鍵及PNG追蹤獨立核對；原控制器指定END樣本不足仍保留失敗，
不把獨立範圍提升為完整GUI或原版E2。來源與拒收契約見[61](61-modern-theme-runtime-spec.md)，
目前覆蓋及私人同步仍以[58](58-fd2-exe-re-coverage.md)為準。

相鄰圓頂綠色與褐色雙塊物件亦沿既有原生稀疏集合接線，遊戲runtime與保存保持。
GUI明示範圍與GPU逐圖驗證、拒收條件見[61](61-modern-theme-runtime-spec.md)；唯一現況依[58](58-fd2-exe-re-coverage.md)，
完整提示與證據在[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`rounded_green_and_pair_followup_20261019`。

首章尖頂綠色與褐色成組物件沿既有原生稀疏HD契約接線，未改遊戲繪製架構、規則、時鐘或存檔。
重複中段的製圖校準只用新手繪RGB，原生遮罩保持；正式規格與限定驗收見[61](61-modern-theme-runtime-spec.md)。
唯一現況依[58](58-fd2-exe-re-coverage.md)，來源與實際GPU見
[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`green_and_brown_followup_20261019`。

AI期間的玩家地圖輸入鎖（CONFORMED-SCOPED，既有同步順序修復）：沿本檔已證實的`0x1A30B`換手序列，
玩家控制器在敵方AI、回合事件及回合加一之後才重新取得輸入。
首章屋後普通路徑觀測到`ai_busy=true`且已選中新增我方角色、建立move_preview；
`Update`在推進AI後仍落到玩家地圖鍵盤，`confirm`也沒有AI鎖。
修復只在`aiBusy`且沒有待處理對話時阻止地圖／指令環／選人輸入，並在`confirm`入口拒絕AI期間重入。
既有對話、F2／F9、繪製、AI推進、原生時鐘與規則保持。回歸驗AI拒收、離開AI後可選人，
再以同seed普通END／增援對話重跑。這是恢復既有同步契約，不新增原版RE或matching結論。
實際Return收據frame4703首次選中我方且ai_busy=true，前一放鍵frame4699仍有增援對話。
修復後普通四回合抵達屋後，AI期間move_preview為零；完整Go與後續保存冷讀通過。

房屋前景279正常遮擋與相鄰褐頂物件已補正式切片；唯一現況依[58](58-fd2-exe-re-coverage.md)，
來源與分段驗證限制見[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`house_occlusion_and_roof_followup_20261019`。

第一章房屋30張144圖已登錄稀疏原生HD集合並接正式Game.Draw；alpha保持原生遮罩，
不同RGB的前景槽使用獨立母稿。底圖有正常首章移鏡頭與F2的實際GPU證據，
其餘前景及上移限部件E1，完整地形仍未完成。原生時鐘、規則與保存bytes保持。
唯一現況依[58](58-fd2-exe-re-coverage.md)，來源及重跑入口見
[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`house_runtime_followup_20261019`與[61](61-modern-theme-runtime-spec.md)。

HD地形來源審查新增[#261](https://github.com/wicanr2/fd2_re/issues/261)：舊正規化圖集與目前原生圖層存在差異，
不得直接當作原生HD圖源。逐圖統計以[58](58-fd2-exe-re-coverage.md)為準，來源與原型見
[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`terrain_source_followup_20261019`。
草地直接替換與遮罩加細節原型均未採用；該次來源審查沒有正式renderer、GUI或保存變更。

2026-10-19 計時FFEC對話的開收框已保留HD世界；明示章前EXP99槽、普通攻擊／升級、F2及完整保存／冷讀通過。
原生幀／計時／規則保持，實際框角及144來源像素另驗；範圍限RUNTIME-E1及已列普通輸入，沒有新原版parity。
來源沿[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`timed_dialogue_followup_20261019`與[61](61-modern-theme-runtime-spec.md)。

2026-10-19 正式HD世界已接入144人物、原生312×192窗格與透明介面。
正常首章34張GPU、4張走行、F2／指令環／取消、兩次物理攻擊與戰場返回通過。
兩份穩定圖源核心及同view的960地形樣本零差異；跨相位樣本照實列不可比。
#260成功JSON LOAD清除舊經驗對話與移動計畫，拒收保持；保存／新程序LOAD完整bytes相同。
HD地形、完整索引演出、早中晚期與平台仍未完成，沒有新原版parity。
唯一現況見[58](58-fd2-exe-re-coverage.md)、[61](61-modern-theme-runtime-spec.md)及
[主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`world_runtime_followup_20261019`。

2026-10-18 首章JSON標題LOAD（CONFORMED／PLAYER-E2-LIMITED，[#252](https://github.com/wicanr2/fd2_re/issues/252)）：
標題JSON確認與F9共用實際還原結果，成功才離開選槽。首章handlerChapter零值及省略欄位保持，
既有JSON不改寫；共用讀取者在發布前拒收超出0..255的章號。原生槽投影與SAV交易不變，
首章JSON仍沿既有在地化四槽畫面。忠實／HD兩次標題冷讀及重新F5後第三次冷讀通過，完整保存bytes相同。來源、邊界與驗收見[主契約](../data/fd2-json-title-load-20261018.json)。

2026-10-18 F9暫態清除（CONFORMED／RUNTIME-E1，[#250](https://github.com/wicanr2/fd2_re/issues/250)）：
正常首章開啟敵方角色資訊後F9，戰役已載入酒店，Draw仍由`nativePlayerStatus`呈現舊面板。
成功`loadJSONGameFromSlot`在完成存檔驗證、發布新節點前，須清除未序列化的`nativePlayerStatus`。
拒收存檔不得清除目前面板。沿既有JSON邊界、存檔格式與原版規則；用成功／拒收回歸及普通F9後GPU驗證。
修正前回歸確實失敗，修正後有效／拒收及現代主題回歸通過；普通Home／F9的GPU由資訊面板切至酒店及城鎮。
[主收據](../data/fd2-quickload-20261018.json)明示建構JSON槽與`FD2_TITLE=0`，只列RUNTIME-E1。
原始正常輸入與三張相同SHA的殘留畫面保留；歷史正式影片與Release不覆寫。

2026-10-15 #207：清敵測試依原版30格死亡收尾陣列選擇安全視野，以正常鍵盤移鏡頭後才注入HP0。正式死亡規則與CPU不改。來源、強推論限制與READY契約見[event54主契約](../data/ida/fd2_turn_event54_20261015.json)的postbattle_clear_viewport_spec。

2026-10-15 使用者接續定案：允許測試作弊、參考攻略，以流程一致優先，不強求每frame相同。
後續章依[111最新修訂](../goal/111-goal-original-parity-campaign-20260915.md)採明示的flow收據；
行為、節點、交易與完整保存仍核對，畫面只作參考。舊strict收據與正式遊戲規則保持。

2026-10-15 排程定案：使用者要求重製完成與HD優先，匹配式反編譯[#198](https://github.com/wicanr2/fd2_re/issues/198)暫停。
正式Go／Ebiten實作仍依原版證據、READY規格與正常玩家路徑驗收，不要求先完成全檔C位元組匹配。
章節、事件與HUD缺口以[58目前狀態](58-fd2-exe-re-coverage.md)及[91排程](91-worklist.md)為準。
現代主題沿用[61](61-modern-theme-runtime-spec.md)已核准範圍。使用者確認1920×1200及480×480頭像後，啟動時高解析序章切片已通過正常97拍與GPU核對；[F2切片](../data/fd2-modern-hd-f2-20261018.json)亦通過動態入口、縮放／遮罩及兩種主題LOAD同份節點存檔。[非原生對話切片](../data/fd2-modern-hd-dialogue-20261018.json)已將480圖源接入既有168邏輯區域，首章下框兩個新程序START後F9冷讀與F2往返通過，上下框幾何為E1。本份JSON的標題LOAD拒收已依本檔#252契約修正並另取得正常冷讀收據；其餘玩家路徑、介面／戰場及跨平台效能仍待完成。最初啟動來源見[高解析收據](../data/fd2-modern-hd-20261018.json)。

HD字型沿[61](61-modern-theme-runtime-spec.md)採使用者確認的Noto Sans CJK黑體。一般介面文字在640×400排版後，以最終1920×1200字級直接柵格化；原生故事保留具型別頁面、逐字與捲動時鐘，商店沿既有商品、價格與目的座標提交文字。完整原生畫面與說明頁清除被遮蔽的文字，黑白DAC與淡出同時作用於最終層。忠實模式與舊80×80包維持既有繪製；旅館即時提示、四槽及服務回覆沿原字模目的地改提交HD文字。教會即時選單、名冊、轉職／復活及交付面板沿同一Draw範圍包裝字模與數字，重建下框時清除被覆蓋描述並保留金幣。共享素材在Draw結束還原，包裝不進Update。角色狀態與命令穩定頁從開啟時的具型別快照合成HD字模與數字；忠實模式與轉場生命週期保留原索引快取；HD文字依原區域位移與裁切。教會普通選人驗收另列，戰場消費端限E1。物品操作穩定頁另保存raw slot選取與裝備快照，依實際拷貝矩形遮蔽舊文字並保留外部文字，裝備失敗還原整組快照；商店普通操作已驗，戰場與死亡交換caller限相關回歸。整備穩定選人／確認／問句／四槽與標題原生四槽沿各自字模、數字與palette提交HD文字；共享素材在Draw結束還原。城鎮JSON正常標題LOAD與出發取消另驗完整保存保持；晚期整備原生槽另有來源明示GUI抽測，不提升自然難度或整章E2。整備問句轉場另以獨立來源快照，在登記的文字階段沿原選項動畫合成HD畫面；不在Update包裝字模。原索引快取、Draw承認、輸入鎖定與延續點保持。CPU狀態僅定位GUI候選，實際PNG須具備相同HD問句及移動中選項，避免空框或穩定頁誤算轉場。金幣扣款／入款沿同份具型別窗口計畫提交HD數字，交易時點保持；普通買布衣、拒絕立即裝備、出售同件與兩主題完整保存、F9及新程序標題LOAD已驗。出售確認同步清除被覆蓋歡迎詞並擷取原生問句，#255已修驗。角色／物品轉場已沿原區域移動與裁切HD文字，50張實際圖含11張移動區域、兩主題／來源完整保存相同與新程序標題LOAD通過，見panel_transition_followup。首章戰場角色狀態另已修正全幀覆蓋：普通LOAD、索爾／悠妮、F2、縮放／說明與返回通過14張GPU審查，六組面板外區域零差異；完整保存與來源相同，新程序標題LOAD通過，見battle_status_followup。其他戰場仍待驗。未列固定畫面、其他設施對話／清單轉場、成功演出中的數字及圖示字樣仍保留點陣。範圍與正常流程證據見[字型主收據](../data/fd2-modern-hd-fonts-20261018.json)，不提升原版像素對拍或整體HD狀態。

原版執行器採用dosgolem規格429的實際IRQ7處理器、DSP確認、PIC EOI及IRET返回鏈。
時鐘與私有堆疊仍沿既有平台近似；不恢復輪詢替代，不修改遊戲規則。
來源准入綁完整指紋組合；新舊平台嚴格比較的失敗保留，兩輪新版可重播範圍見[主收據](../data/fd2-remake-toolchain-recovery-20261015.json)。

匹配反編譯的固定輸入依[118](../goal/118-goal-fd2-matching-decompilation-20261008.md)。[比較驅動器](../../tools/fd2_matching_game_restore.py)從原版指令位元組及真正LE fixup重算載入結果，逐條核對IDA的`loaded_bytes`後才建立連結輸出；不只核對具名符號。三項無重定位的暫存器位元組偽造反例由[回歸](../../tools/test_fd2_matching_state_group.py)保存。正式匯出通過相同重算，既有C覆蓋保持，這項工具修正不提升正式Go／Ebiten、介面或PLAYER-E2。現況與完整來源見[58](58-fd2-exe-re-coverage.md)及[主收據](../data/ida/fd2_matching_full_20261008.json)。

> 2026-09-15 起，全戰役原版一致依 [111](../goal/111-goal-original-parity-campaign-20260915.md) 由代理程式以 dosgolem 逐章推進；v.1.0.19 完整包與當時修正／未通過項目仍以 [94](94-ch01-town-parity-20260908.md) 為準。

2026-09-08 最新長鏈勘誤：正常 START 實跑揭露普通物理 EXP 資料邊界與
JOIN 先於登場的來源要求兩個阻塞，依既有／補齊的原版證據修正於 v.1.0.14／15。
正式逐動作路徑不可由同步 `Scenario.Fire` 測試取代；失敗時不得發布半套永久名冊。
唯一目前狀態、驗證限制與後續門檻見 [94](94-ch01-town-parity-20260908.md)。
尚未完成首關勝利→城鎮的雙側連續對拍，不沿用後文歷史完成宣稱。

2026-09-08 延長對拍：v.1.0.13 已修鏡頭終點交接、跨頁保留前文、翻頁箭頭
與捲動矩形，實際 START 前38頁完成；dosgolem 原版收據延伸至65頁。
省略號字模碰撞與剩餘背景差異仍未關閉，全段一致未提升。
唯一目前結果與各頁未遮罩收據見 [93](93-dialogue-cause-20260908.md)。

2026-09-08 對話勘誤與修正：v.1.0.10 已接開框前說話者聚焦及逐字頭像輪替。
舊有「逐字固定 frame0」推論撤回；[查證與驗收](93-dialogue-cause-20260908.md)
優先於後文歷史敘述。王宮第二句整張零差異，仍不宣稱完成全段對拍。

> **2026-09-07 操作驗收修正：** 開場地形、人物姿勢、第一關初始視圖、
> 玩家移動資訊框／路徑、圖示動畫、取消游標、戰況背景與來源身分勝敗接線，
> 依 [`92` 的 READY 規格](92-opening-ch01-input-audit.md) 修正。
> 正常 START 的角色姓名可以為空；可編輯 `protect` 必須由來源實體身分辨識，
> 不得以目前顯示語言判定死亡。這不提升完整戰役或 dosgolem 對拍的證據等級。
> 同輪追加修正 #5 entries 133–136 應走 `sub_16886→0x4e63d` 四模式，
> 以及普通 START 的零金錢；原始呼叫、畫面與未關閉項目仍集中於 `92`。
> 後續 v.1.0.7 接入中立 Escape／F2、原生回合聚焦與待機 raw bit7 同步；
> v.1.0.8 接入有空欄位的普通物品寶箱問答。兩者均依 `92` 追加 READY 契約，
> 不提升滿欄交換、其他寶物、精確 DOS 時序或音訊。

> 本文件是重新開始 remake 前的設計闸門。目標不是把目前能啟動的 Ebiten demo 擴張成更多 placeholder，而是以可追溯的反組譯證據，重建原版的操作介面、戰間流程、資料與腳本引擎。未滿足證據與驗收條件的語意保持 fail-closed。
>
> **文件責任（2026-08-12）**：本檔保存系統契約、ABI、證據 gate 與精確設計，
> 不再從四千行歷史追加段落推算整體進度。最新「原版證據→可編輯資料→正式
> 執行期→玩家 E2」狀態與 canonical evidence，統一看
> [`58-fd2-exe-re-coverage.md`](58-fd2-exe-re-coverage.md)。本檔後段的日期條目是
> 設計沿革；與 `58` 衝突時先核對主證據，再更新兩者，不能重開整個子系統。

機甲隊長116追加現況：原十一幀與80／480靜態故事頭像沿61既有契約接入；完整Draw/F2與runtime-only通過。正常章23蓋亞攻擊的目標待機、116故事、自然戰後及保存新程序LOAD通過；隊長主動攻擊正常GUI仍待，不提升原版對拍或E2。#267依同R3原始後續釋放／第5回合／116缺圖終態撤回誤判，未修改Go演出所有權。來源與重跑命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`captain116_battle_followup_20261021`及`ui_black267_correction_20261021`；唯一覆蓋數量依[58](58-fd2-exe-re-coverage.md)。

萊汀6／索菲亞11追加現況：原四銀行共33幀及完整Draw／F2／不透明核心／runtime-only通過；第11章明示建構與章前HP+1000來源，正常攻擊、返回、F2及章節邊界保存冷讀通過。第12章護送失敗保留非PASS，章內無注入。不新增原版對拍、自然難度或整章E2；來源、工具與重跑命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`northern_party_battle_followup_20261021`，唯一覆蓋數量依58。

獸人102／獸人隊長103追加現況：原35幀完整Draw／F2與32張非空核心、三張空白來源另驗，兩包最終PNG bytes相同。正常第11章各五次END後近戰／反擊、返回／F2／邊界冷讀及已取樣圖源通過；普通完整演出相位未逐張提升，原框局部裁切與章前強化明示。來源與重跑命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的`orc_battle_followup_20261021`，唯一覆蓋數量依58，不新增原版逐幀或整章E2。

## 1. 目標與現況判定

### 1.0 第一輪重製的抽樣完成門檻（2026-08-27）

第一輪 remake 不再以全30關逐幀、逐音訊或 DOS 硬體逐週期一致作完成條件。
後續採分層代表性抽樣；戰役／戰間、戰鬥／AI、介面、存檔／持續隊伍及終局／平台
五層合計至少60個正常輸入樣本，若全部通過、每層達最低配額、沒有重大已知失敗，
即可用約5%未發現重大缺陷率的單側近似支持95%信心，標記第一輪 remake 完成。

95%是產品抽樣信心，不提升個別證據的E0／E1／E2等級，也不表示整支EXE已翻譯或
每幀逐像素一致。除錯直達、route patch及第三方存檔必須明列，不能取代核心正常
輸入樣本；公開發行所需的實體平台、簽章、公證與宣傳素材另設門檻。可重跑矩陣及
目前差距見[`REMAKE-STATUS.md`](../REMAKE-STATUS.md)。

### 1.1 目標

- 原版 30 關的 campaign、戰鬥、戰後城鎮／商店／教會／整備、存檔與結局可循環遊玩。
- 對話、事件、商店、部署、過場和 UI layout 都由外部資料／腳本驅動；新增戰役不需修改 Go runtime。
- UI 操作語意以原版為目標：游標、action overlay／command grid、射程／目標、對話框、狀態欄、商店、教會和戰後節點均須有可見且可測的操作入口；未取得 E0/E1/E2 證據的現有 UI 只算 approximation。
- native indexed renderer 與現代 RGBA/Ebiten 顯示層分離；未完成 native ABI 時不得用泛用淡出、PNG 或空白畫面冒充完成。

### 1.2 現況（2026-08-22 摘要；詳細狀態以 `58` 為準）

目前已有多條正式 `RUNTIME-E1` 垂直切片，但第一輪 95% 代表性抽樣尚未完成：
`remake/cmd/fd2/main.go` 仍承擔 scene state、輸入 dispatch、戰鬥 UI、對話、town、
shop、church、preparation 與 Draw；`internal/battle`、`internal/campaign`、
`internal/ending`、`internal/figani` 也各有正式消費端。個別 primitive 或長鏈仍不等於
全 30 關一般玩家 E2；目前完成判定以 `REMAKE-STATUS.md` 的可重跑抽樣為準。

已存在但尚未全程驗收：story/cutscene BeatRunner、dialog 分頁／捲動、campaign
node、persistent roster、shop buy/sell/equip、church revive/class-change、
preparation quota、敵方 AI 窄 consumer 與 indexed ending prefix。2026-08-21
實跑戰後 audit 為24節點中24 active／0 blocked；玩家第23戰已以16＋70槽位
拓撲、raw ch22 indexed／resource adapter 與 `preparation_ch24` 存讀檔提升為 E1；玩家第24戰已以70＋16槽位
拓撲、raw ch23 兩段 indexed adapter 與 `preparation_ch25` 存讀檔提升為 E1；玩家第25戰已以62→70→71槽位
拓撲接通 raw ch24 post、`town_ch26` 與存讀檔 E1；玩家第29戰 raw ch28 post、
group9、持續隊伍與 `preparation_ch30` 存讀檔也已達 E1。故本檔較早的
「20 active／4 blocked」、「玩家第25戰仍阻擋」及「玩家第29戰仍失敗即關閉」
均已失效。
其餘主要缺口是完整玩家指令／法術／物品交易、相同 raw 狀態敵方回合、戰場與
戰間 UI、精確終局 renderer／輸入，以及一般玩家 E2；詳見 `58`。

### 1.3 進度停滯審計（2026-07-27）

最近一批 commit 的共同特徵是 AI、town/preparation、item 等單一 native offset
的 E0 raw slice 與文件勘誤；它們多數沒有接到 `main.go` 的 scene FSM、可見 UI、
campaign JSON transition 或玩家可操作測試。因此 worklist 的 `[x]` 數量會增加，
但玩家可走的原版等價流程沒有同步增加。這不是 Capstone、IDA 或 Docker blocker，
而是「證據切片完成」被誤當成「機制垂直切片完成」的流程問題。

根因有四個：`remake/cmd/fd2/main.go` 仍同時承擔 scene state、輸入、規則、繪圖
與 town/shop/church/preparation；UI-01…UI-12 多數只有 unit test 或 normalized
approximation，缺少同一 input trace 的 state trace、畫面 artifact 與原版 E2 對照；
30 章 postbattle→town/shop/church/preparation/save graph 尚未逐章驗收；歷史文件
曾把「格式／函式已解」寫成「系統已完成」。

從本節起，新的 RE 條目只有在同一輪明確指定 caller、資料契約、runtime consumer、
deterministic regression 與（若屬 UI）截圖／E2 trace，才可解除 implementation
gate；只有 E0 raw slice 的項目保持 `[~]`，不得再用新增同類 adapter 充當進度。
下一個主里程碑改為 UI-01→UI-08 的垂直操作鏈（title→dialog→battle→postbattle
hub→preparation/town），完成前暫停無 caller/consumer 的孤立 RE 擴張。

AI spell scoring raw slice：Docker Capstone/Hex-Rays 已閉合 `0x15b77` attack IDs0..12 的 HP threshold/`+0x08` branch、recovery IDs13..16 的 max/3→8、max/2→3 tiers/`+0x34 bit0` branch、ID17/18/19 的 `+0x22/+0x23/+0x24` zero flag score 3、ID20/21 的 nonzero `+0x25/+0x26` score 6、ID22 的 `+0x27` gate→`0x1c269` bit scan→6，以及 ID26/27 的 zero `+0x25/+0x26` score 4；`ScoreNativeAISpellAttack`／`ScoreNativeAISpellRecovery`／`ScoreNativeAISpellFlag`／`ScoreNativeAISpellZeroFlag`／`ScoreNativeAISpell22` 只接受 raw records，ID10..12 另要求 caller-supplied `0x1f183` gate。這些函式不命名欄位、不接 AI runtime 或 target UI。

`0x1598a` dispatcher 的 raw selection boundary 也已閉合：`unit+0x27==0` 後，`0x1c269` 產生 command bytes；每筆 command 先以 record `+5 <= unit+0x44` 過濾，再由 `0x4e040`/`0x14818` 產生目標候選，呼 `0x15b77(command,candidateCount,candidateBytes)` 評分。最大 score 勝；同分比較 command record `+0`，仍同分則保留先出現者。`battle.SelectNativeAISpellCandidate` 只保存此 score/tie-break 與 raw `(x,y,command)`，不代替 MP、target resolver、`+0x27` gate、UI 或施法執行。
`battle.NativeAvailableAICommandIDs` 另保存 dispatcher 前置 gate：raw `+0x27` 非零時不產生任何 AI command IDs；為避免把第五 command byte 的未知 physical IDs36..39 當可執行命令，仍只回傳已驗證的 0..35 records。

### AI unit/action call-graph boundary（E0 raw；E1 窄 runtime）

Canonical Docker Capstone 目前可重現的上層順序是：`0x1A4EB`／`0x1A58F` 的 phase-specific
setup 後進入 `0x1D80B`／`0x1D8BA` unit scans；每筆 `0x50`-byte record 經 raw `+6`、
`+5`、`+0x26` gates 後進 `0x13A9F`。`0x13A9F` 讀 `record+0x34 & 0x0f`，再依 raw
command nibble 分派 `0x14EF0`、`0x1598A`、`0x15311`、`0x1548E`；`0x14EF0` 內有
依序執行的 `0x14237` 物理、`0x1598A` command-mask 與 `0x1567E`
item-command 三個 producer。其 `0x14ef0..0x15055` raw 尾端再以
`[0x53c4f]`／`[0x53c23]`／`[0x53c33]` 門檻、record `+0x34 & 0x40`、
actor `+0x48`、target `+0x4a` 與必要時 `0x4e516([0x53c2f])` 分派
`0x1548e`／`0x15311`／`0x15055`；完整低階契約見
[`fd2_ai_14ef0_dispatch_ida.txt`](../data/ida/fd2_ai_14ef0_dispatch_ida.txt)。只有 `0x1598A` 內的 `0x15AD8→0x15B77`
負責該 producer 的 raw score/tie-break；`0x1567E` 改呼 `0x15880`。
這取代舊文件把 `0x15140` 稱作 AI entry 的說法。重製端仍只保存
`SelectNativeAI14EF0Tail` 的無副作用 raw 路由，缺 provenance 即失敗關閉；
2026-08-10 另以一個明確的 E1 窄切片讓 `NextAIPlan` 僅在原始 mode 2、完整
`0x4e555` 移動表、FDFIELD 地形／組成來源、物品幾何與
`0x14237` 評分來源齊全時消費物理候選。這個消費端（consumer）不代表
`0x14EF0` 前置選擇、其他 mode、命令／法術／物品交易或 `0x1548E` 演出已閉合；
其餘情況維持既有重製端相容路徑或在 raw provenance 缺失時失敗即關閉。
SDD 只授權保存上述原始呼叫拓撲（raw call topology）與這個標明範圍的執行期窄切片（runtime slice）；
截至 2026-08-10，`NextAIPlan` 另已接上 raw mode 0／1／3／4／5／7／9／10 的
窄 fallback、`0x14EF0` 的 command／item route，以及 mode 5 的 mutable event
state tail 與 raw sample audio 窄切片；未知 command、mode 11 雙動作、`0x13FD4` presentation、
`0x1548E` indexed 演出與一般玩家 E2 仍失敗即關閉。`+6` 的 raw camp code 已由 constructor 與 `0x14818` consumer 固定為
敵0／友1／己2；但完整 target transaction、movement/effect/UI 與 runtime
AI execution 仍是 fail-closed，不得由 normalized `aiActUnit` 反推 native parity。

物理候選的資料邊界另由 `battle.BuildNativeAIPhysicalAttackCandidates` 保存；
`0x14237` actor 端的 `0x1B83D→0x1B722→0x4E56C` 物品列來源則由
[`fd2_ai_physical_item_source_ida.txt`](../data/ida/fd2_ai_physical_item_source_ida.txt)
與 `battle.ResolveNativeAIPhysicalItemSource` 保存。這條來源已閉合，但不等同
command-mask 的 `0x4E516` table。

物理候選的資料邊界：
它只連接已證實的 row-major movement destinations、caller-provided
`0x14818` geometry、raw `+5/+6` target filter 與 detached record snapshots。
地形百分比修正、`0x1DEBE`、target `+8` 等輸入必須由明示 resolver 提供；
缺失時失敗即關閉。這是 E0/E1 窄資料橋，不是完整 command record loader、
正式 native AI planner、原生戰鬥演出或 UI consumer；`NextAIPlan` 只有上述
mode 2 來源完整時採用它，其餘模式仍不可宣稱原版一致。

上層掃描現已有可重現的完整指令產物
[`phase setup`](../data/fd2_ai_phase_setup_disasm.txt)、
[`unit scans`](../data/fd2_ai_unit_scan_disasm.txt) 與
[`mode dispatch`](../data/fd2_ai_mode_dispatch_disasm.txt)。`0x1D80B`
只處理 raw `+6==1` 並傳第二參數1。`0x1D8BA` 對 raw `+6==0` 先做
預選掃描：`0x1598A(unit,0)→0x1567E(unit,0)` 後，只有 signed
`[0x53C23]>=6` 或 `[0x53C33]>=6` 才呼叫 `0x13A9F(unit,0)`；隨後
`0x1D988` 再對同一 raw gate 做無此前置分數門檻的第二遍
`0x13A9F(unit,0)`。每筆 mode 收尾固定為
`selector1→0x13512→0x134E4→redraw`，然後才依序執行可選的 90 筆
全域事件表、無條件的 30 筆章節戰場事件處理器表與 `[0x53ECC]`
pending 碼檢查。合法 IDA Pro 9.4 已以相鄰邊界及原始指標確認兩張表的
筆數；在 IDA 直接資料交叉參照中，`0x13A44` 是 `[0x51A8F]`
唯一非重設寫入端。
第二掃描返回後
`0x1A5B9` 才增加 `[0x53BEF]`。這些證據禁止把 `0x1D8BA` 簡化為單遍
敵方行動迴圈。兩張表的結構、索引與呼叫順序已閉合，不代表 90／30 個
handler 的玩家可見效果全部閉合；pending 碼在本層也只保留 raw 數值。
結合既有 raw camp writer／consumer，`0x1D80B` 是友軍 camp1 單遍，
`0x1D8BA/0x1D988` 是敵軍 camp0 的預選＋第二遍；真正未知的是敵軍為何
需要兩遍，以及兩個分數門檻的完整玩法語意。缺 raw provenance 時仍不可
用 normalized Go `Camp` 猜補。

`fdother.PlanNativePhaseUnitScans` 把這三個 loop 保存成分離且有序的
具型別診斷計畫：selector1 單遍、selector0 預選、selector0 第二遍。預選要求
呼叫端明示每個 native unit 的 signed `[0x53C23]/[0x53C33]` 結果，任一
至少6才標記該遍會呼叫 `0x13A9F`；第二遍仍包含所有通過
`+6/+5/+0x26` gates 的 selector0 初始記錄。它只供無副作用診斷，不能
拿來直接執行，因為第一遍成功動作會改寫 bit7，第二遍必須重新讀 record。

`fdother.ExecuteNativePhaseUnitScans` 另保存逐筆 E0 執行契約：三遍均重新
判斷 raw gate；不合格記錄仍執行章節表與 pending 檢查；全域表後會重新
取得章節索引，且即使全域 handler 已設 pending，也要先完成章節 handler
才檢查退出。全域／章節索引分別限制為 0..89／0..29，缺回呼或越界即
失敗關閉。它仍只接受呼叫端提供的 action／handler 效果，不代表正式
production AI 已切換至原版執行器。直接證據見
[`fd2_ai_phase_callback_tables_ida.txt`](../data/fd2_ai_phase_callback_tables_ida.txt)。

敵軍兩遍的直接目的亦已由 producer／consumer 串起：`0x1598A` 的法術
候選最佳分數寫 `[0x53C23]`，`0x1567E` 的 item-command 候選最佳分數寫
`[0x53C33]`；優先遍任一 signed score `>=6` 才進 action dispatcher。
成功收尾 `0x13512` 設 raw bit7，第二遍的 `+5 & 0x81` admission 隨即
排除該記錄。因此這是原始分數門檻通過的 command 先行，不是雙動；不替分數
賦予高階玩法名稱。typed input 欄位
保留地址後綴，避免把 producer 類別擴張成某個特定 spell/item 效果。

`0x14237..0x145CC` 現已閉合為物理候選評分迴圈，而不是未知的 generic candidate
helper。它以 `0x145CD→0x4E040→0x146D1→0x14B16` 建立 row-major 候選格，
再以 `0x14818` 建立各格目標陣列；actor 與 target
的 raw `word +0x48/+0x4A` 會依各自 `0x12E38` 地形 control byte及
`0x51A12/0x51A2A` 百分比表修正。單一候選先算
`actor word48-target word4A`，`<=2` 的基本 priority=0、`>2` 為8，兩者繼續；分數嚴格
`> target word40` 時分數×2且 priority=`0x12`。`0x1DEBE` 回傳1時再加
`actor word4A-target word48`；target raw `+8==0` 時以 signed toward-zero 規則×1.5。
選擇先比 priority，再比 score，完全同分保留先枚舉者，寫
`0x53C43/47/4B/4F`。`battle.ScoreNativePhysicalAttackCandidate` 保存 raw
單候選規則，`SelectNativePhysicalAttackCandidate` 保存 priority→score→穩定同分
選擇；`0x1DEBE`、raw `+8`、候選產生順序與完整執行仍未命名或接入 runtime。
合法 IDA 9.4 的 address-only report 交叉確認 `0x14237..0x145CC` 邊界、
三個 direct callers，以及 `0x1DEBE` 僅由該函式呼叫；新增的 IDA／Capstone
逐指令證據見 [`fd2_ai_physical_score_ida.txt`](../data/ida/fd2_ai_physical_score_ida.txt)。

`0x1548E..0x1567D` 則已更正為物理選擇結果執行邊界，不是路徑產生器：
它把 `0x53C43/47`、actor 與原始分組選擇值交給 `0x14B78`，以 `0x53C4B`
作 target，依 `0x53AF9` 選地圖呈現或 `0x28A6C(actor,target)` 戰鬥演出，
完成收尾後固定回傳1。其唯一 callers 是 `0x13E39/0x14F9B`，全函式沒有呼叫
舊筆記的 `0x4EE40/0x4F355`。實際尋路已定位為 `0x14B78→0x4E1A6`：
方向碼 `0/1/2/3=下/左/上/右`，使用原版成本列、`0x40/0x80` gate，
再以距離→XY 軸差→逐列先後選實際落點。無 action 時的一般 mode 0 備援是
`0x14121` mode-2 blocked-cell 搜索，失敗後才到 `0x13E9C` Manhattan
最近座標；舊 `0x15192` 假說撤回。上層 mode／selector 的完整遊戲命名仍未閉合。
合法 IDA 9.4 同樣確認 `0x1548E..0x1567D` 與兩個 direct callers。

`0x1567E` 的 command enumerator 也已由 canonical Docker Capstone 重讀：它以 unit index
算 `0x50`-byte record，先呼 `0x1B8A6` 取得 inventory 上界，再以
`record+0x0B+2*slot` 讀 item ID，經 `0x4E56C(item)` 取 row；row `+0x0D==0`
略過，`+0x10` 才是 command。
`command <= 0x0F` 走 `0x14818` geometry/target builder，`command > 0x0F` 轉
`command-0x10` 後走 `0x149F8` candidate builder。通過 candidate 後呼
`0x15880` score helper，最大值才寫 raw globals `0x53C33`（score）、`0x53C37/0x53C3B`
（candidate coordinates）、`0x53C3F`（inventory slot index）。執行端
`0x1507C→0x1B722(unit,slot)` 再解 item，`0x150C2` 才讀 row `+0x10`。這是 command enumeration／
selection boundary，不證明 item row 欄位名稱、法術效果、MP transaction 或完整 AI turn；
`battle.AIPlan.NativeScoredCommands` 仍只保存另一條 `0x1598A` 的 raw
provenance，不可拿來代替本函式的 item-command 列表。

`0x15880` score helper 的 raw ABI 也已閉合：它先以 `0x4E56C` 取得 item row，讀 row
`+0x0D` type 與 `+0x0E` word。type `5`／`0x0D` 逐候選讀 target `+0x40/+0x42`，以
current HP `<=maxHP/3` 產生8、否則 `<=maxHP/2` 產生3、其餘0；target record
`+0x34 bit7` 會將該分數乘3。type `0x14`／`0x15` 將 row word 交 `0x4E516`
取得 command word，type `0x18` 直接使用 row word；target HP `<=threshold` 累加
`0x12`，否則8，其他 type 回傳零。`ScoreNativeAIItemCommandTargets` 已保存這些
原始分支與邊界檢查。這些是 command selection 的數值分支，
不把 type 命名成治療、攻擊或 status，也不把 `+0x34 bit7` 命名成可見效果；item row
producer、target transaction、UI 與 runtime executor 仍由各自 evidence gate 控制。

`0x149F8` 則已確認為另一個 raw candidate scanner：它保存 caller 起點，依兩組座標比較
產生 ±X/±Y cardinal step，最多走 caller-supplied count；每一步先以 `[0x53AB1]/[0x53AB5]`
更新 cursor，檢查 map bounds `[0x53AC1]/[0x53AC5]`，再呼 `0x12C0D` 將格子解析為 unit index。
找到 record 後依 caller selector（raw `+6` 的 polarity gate）決定是否把 index 寫入 supplied
byte buffer；完成後恢復 cursor globals 並回傳 count。這證明它是座標／候選收集器，不是
damage、hit 或 spell-effect scorer；selector polarity、LOS／terrain semantics、buffer
ownership 與 command-30 caller contract 仍由各自 evidence gate 控制。

`0x1567E` 的 caller-specific 候選 ABI 現也已閉合。第一個 `0x14818` 從
actor 座標建立目的地 field：低 command 沿 row `+0x10` 作 mode，
高 command 改用 mode1／inner1，target code 固定0；`0x14B16` 依
row-major 匯出非 `0xFF` 座標。逐目的地時，低 command 再以 row `+0x12`
作 effect mode，target code 在 selector 非零時保留 row `+0x11`，
selector0 時轉成 `row+0x11==0 ? 1 : 0`。高 command 則呼
`0x149F8(destination, actor, command-0x10, selector=0)`，只收 raw `+6!=0`。
2026-10-16 第27章同狀態與直接指令反證了先前的高 command mode及camp0敘述，
勘誤與READY契約見[第27章主證據](../data/ida/fd2_ch27_flow_20261016.json)的`ai_high_item_target_contract`。
`ScoreNativeAI1567E` 依 slot→destination→target 的原版順序評分，
strict `score>best` 才保存 `[0x53C33/37/3B/3F]` 對應值；零分不創造勝者。
map0＋item79 舊fixture的score8／`(19,15)`已撤回。它收進raw0同陣營，
修正後無正分候選；這仍僅是靜態E0，不是原版玩家路徑E2。

## 2. 證據分級與反組譯規則

每個進入 runtime 的常數、座標、幀數、資源索引和 handler 語意都必須附證據：

### 2.0 原版版本基準

本 SDD 的位址只適用於 `FD2.EXE` 大小 `357074` 位元組、MD5
`b97caf2239a27a896069d03549d96e1e`、SHA-256
`222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f`。
`FD2.EXE` 與目前解析器所使用資產的完整大小、MD5、SHA-256 存於
[`fd2-reference-files.json`](../data/fd2-reference-files.json)，可用
`tools/hash_fd2_reference.py <原版 FLAME2 目錄>` 唯讀重算。`FD2.SAV` 與
`FD2.TMP` 會隨遊戲狀態改變，刻意不列入固定基準。任何不同雜湊的發行版都
必須以特徵與呼叫關係重新定位，不得直接沿用本文件位址。

| 等級 | 來源 | 可否解除 implementation gate |
|---|---|---|
| E0 | 原版 EXE/DAT bytes、Docker `fd2-cap-local` Capstone、Ghidra/IDA call graph | 可以，需保留 offset、呼叫者與反組譯片段 |
| E1 | deterministic parser、pixel/byte regression、資產 round-trip | 可以，需能重跑且輸出穩定 |
| E2 | DOSBox/Xvfb 實機操作、逐幀截圖／輸入差分 | 可以，需保存 command、frame、artifact |
| E3 | 攻略、影片、視覺推論或 UX 慣例 | 只能列為假設，不得解除 native/handler gate |

**E2 的建構槽例外（使用者 2026-09-15 定案）**：依
[`111`](../goal/111-goal-original-parity-campaign-20260915.md)取得的章收據——受版控
工具依攻略校準的存檔槽、原版 LOAD 合法性檢查通過、章內全程正常鍵盤輸入、
抽樣完戰鬥節拍後以 `force-enemy-clear` 進戰後節點——視同該章 `PLAYER-E2`。
收據記錄槽來源與 `state_injections` 是出處要求，不構成降級。這條例外只
適用於 `111` 的章收據，不回溯改寫更早的 E2 判定，也不放寬其他修改路徑。
2026-09-17 使用者補充定案（[`114`](../goal/114-goal-boosted-slot-and-ch09-parity-20260917.md)）：
建構槽以受版控工具明示的政策值提高我方基底 AP（`+0x37`）、DP（`+0x39`）、DX（`+0x3E`，HIT 與 EV
共用基底）再跑重算，仍屬這條例外；政策值記在 manifest 與收據，收據不得用來談傷害、存活或
敵方選目標。章內週期性改寫狀態不在例外內。

本輪重新核對的已知更正：`0x16559` 是 DATO mouth-frame／glyph blit caller，`0x4ea2a` 才是 native glyph renderer；`0x2c435 push 0x1e`、`0x2c437 call 0x1088d` 會在 loader 內選 FDTXT archive resource #31，不能把 raw selector `0x1e` 或實體欄位直接命名成 ch30；`0x2c548` 有 `i=0→slot1、i=1→slot0` swap；`0x29164` 第一參數是 party unit index，TAI#3 是 7-byte transparent aux，不是可見台座。這些結論不可再由名稱外推 renderer 語意。

2026-07-28 visual audit correction：codec／原資源 fixture 的完成度不得再
寫成整體 UI parity。當時曾依 12 個主要界面的部分樣本提出三組工程估計，
但它們沒有完整的章節、畫面狀態與一般玩家路徑分母，現已撤回，不得再當成
專案完成度。最大落差仍包括preparation、
loadslots、ending、town variant1、variant2 selection5／未修改玩家路徑與商店其餘
child panels；不得因ch02已驗
切片而外推成全章覆蓋。完整分項和證據分級以doc57為準；README 已撤回把 raw `title.png`／
`dialogue.png` 稱為 remake runtime 對照的標示。

2026-08-09 已在隔離環境讀取共用知識庫的
`~/.codex/knowledge-base/fd2/reverse-engineering-gui-restoration.md` 與
`sources/claude/retro/ida-pro-9.4.md`。其中的 composition graph、E0/E1/E2
分層、非破壞性斷言索引、IDA xref 優先與 Docker 工具分工，現在作為本專案的
方法論檢查表；它們不是 FD2 原版證據，地址、資源與行為仍必須回到本儲存庫的
IDA／Capstone／DOSBox 產物。使用者已確認 `/home/anr2/ida_pro/ida94b1/idapro.hexlic`
為其合法持有的授權檔；官方 Docker image 的文字版 `/opt/ida-9.4/idat -h` 已以該檔
唯讀掛載驗證可啟動。不得使用同目錄既存的 `kg_patch` 設定、檔案或 Compose 掛載。

repo 提供不含 license／遊戲資料的 `tools/docker/fd2-ida.Dockerfile` 與
`tools/ida_export_fd2_xrefs.py`，供使用者授權的私有 IDA workspace 匯出 xref 後重跑。2026-07-26 已以使用者
合法的本機 IDA Docker image、臨時 overlay 的容器內 Python 3.12、唯讀遊戲檔與 `/tmp` IDA database 實跑；
`docs/data/ida/fd2_xrefs.json` 已由 IDA 9.4/Hex-Rays 產出。過程修正 IDA 9.4 移除的
`ida_xref.get_xref_type` API；export 現只保存 address/caller/function metadata，絕不提交 binary、database 或 license。
這份 report 可作 call-graph E0 交叉驗證，但不自行證明遊戲語意；語意仍須由指令與資料流佐證。

2026-08-13 的可重生全函式清冊由 `tools/ida_export_fd2_function_inventory.py`
只在授權 IDA Docker 匯出原始函式邊界、IDA 分析名稱、旗標與直接 caller；
`tools/compact_fd2_function_inventory.py` 產生受版控的
[`fd2_function_inventory.json`](../data/ida/fd2_function_inventory.json)。固定雜湊輸入
辨識1,305函式；現行語意索引67筆中，61筆標為產品、6筆標為runtime；
語意索引覆蓋同一FLIRT分類而不重複計數。目前為產品61、runtime175、
未知1,069；最近補登的是已有直接證據與正式消費端的 `0x2189A`、`0x24BDE`、
`0x24D22`。語意只從
[`fd2_semantic_index.json`](../data/ida/fd2_semantic_index.json) 合併，雜湊不符、
註記未落在函式起點或缺推論等級／證據時直接拒絕。handler IR 同步拆成
`native_call`、`unresolved_native_call`、`unknown`；三者都保留原始定位，前兩者
另內嵌推論等級與證據，名稱本身不解除正式 runtime gate。

### Handler IR 已分類 native call 的升級契約

`unresolved_native_call` 只能表示 callee 雖有窄語意，但目前 caller-specific ABI、
必要輸入或正式消費端仍不足以安全編譯。當下列條件全部成立時，匯出器必須把它
升為 `native_call`，不能讓過時三態數字觸發重複 RE：

1. 固定雜湊原檔的函式邊界、直接 caller 與原始參數順序已保存；
2. callee 的輸入、寫入時點、可見排程及失敗回復已有 canonical evidence；
3. 至少一條正式 runtime adapter 會在缺少 caller binding／資產／來源時失敗即關閉；
4. IR 仍保留 `native_target`、`raw_args`、confidence、evidence 與 call-site address，
   不把 callee 分類誤寫成每個 caller 都達 `PLAYER-E2`。

`0x22253` 已具五參數 ABI、11＋6＋10 indexed schedule、座標 commit 邊界與正式
原子 presenter；`0x2BCE5` 已具兩個直接 caller、完整前綴／文字／蒙太奇／尾段
證據及來源約束的正式 ending adapter。因此兩者在 handler IR 應列已證實的
`native_call`。仍未知的是 caller 的一般玩家來源、call-time 動態狀態、精確輸入／
音訊與 E2；這些限制記在 scope，不再把 callee 降回 unresolved。

2026-08-27 再以 `fd2-ida-authorized-local`、IDA Pro 9.4、唯讀固定版執行檔及
一次性 tmpfs 從零重生完整清冊。IDAPython 9.4 以 ASCII codec 開啟輸入路徑，直接
使用主機中文目錄會在 `炎龍騎士團` 觸發 `UnicodeEncodeError`；正確流程是把同一
檔案唯讀綁定為容器內 `/input/FD2.EXE`，仍由匯出器核對 size／MD5／SHA-256。
第一次完整 JSON 為2,299,687 bytes，壓縮結果與當時受版控清冊逐欄位完全相同：
1,305函式、產品37、runtime170、unknown1,098、語意註記38。後續全專案位址足跡
稽核找到508個精確 unknown 起點與524個 range 命中，但命中本身不提升語意；只有
具 caller／consumer／writer 及分級證據的十筆回填索引。第二次從同一固定雜湊
原檔重生為產品46、runtime171、unknown1,088、語意註記48。這項設計刻意讓
「曾被提及」與「可分類」分離，避免文件密度或打包成功把未知函式誤升格。
第二輪依下述分級清冊人工複核第一優先候選，接受十二筆、拒絕只有高 caller／高
命中但無閉合語意者；再次由 IDA 重生為產品58、runtime171、unknown1,076、語意
註記60。足跡清冊本身保留全部待審函式及來源種類，不因索引回填而遺失研究線索。
其後對高 caller `0x36CD7` 做直接 IDA body／失敗臂複核，推翻「證據不足」：
`0x36CD7→0x36CEA→0x36D07` 是三段 Watcom stack overflow runtime，且不是舊稱的
逐頁 guard-page probe。三段回填後當時為產品58、runtime174、unknown1,073、
語意註記63；通用 pattern 與停止線見 `59-watcom-stack-runtime-patterns.md`。
其後 `0x3EEDA` 由 Miles IRQ 8 timer writer／consumer 閉合為背景中斷巢狀狀態
runtime；精確 API 名稱仍為強推論。其後把三筆已研究但漏登索引的 handler callee
回填，最新語意註記67、產品61、runtime175、unknown1,069。

### 未知函式既有足跡的分級回填規格

未知函式不再以命中次數排序後直接改名。可重跑的足跡清冊必須以現行
`fd2_function_inventory.json` 為唯一函式邊界，逐筆保留原始 IDA 名稱、起訖位址、
大小、旗標及直接 caller，並把受版控文字命中分成下列證據層：

1. `raw_only`：只命中攤平反組譯、raw JSON、chapter beats 或機械匯出；只證明位址
   曾出現，不提供語意。
2. `history_only`：只命中時間序列 handoff／歷史工作記錄；可供找回線索，不得作為
   現行結論。
3. `canonical_claim`：現況知識文件提出有分級的窄語意，但仍須回查其直接證據。
4. `direct_artifact`：命中 IDA／Capstone 或其他直接證據產物；檔案存在仍不代表
   writer 與 consumer 已閉合，只有人工審查內容通過後才可寫入 semantic index。

產生工具不得由檔名、命中密度、IDA 自訂名稱或散文動詞自動決定 product／runtime／
driver，也不得自動提升 confidence。每批人工回填必須記錄被接受與被拒絕的候選、
拒絕原因、固定雜湊及 IDA 版本；更新索引後再由授權 IDA Pro 9.4 從原檔重生清冊。
這個流程的目標是找回已完成研究，不是追求 unknown 數字歸零。

2026-07-29 起，repo 根目錄 `AGENTS.md` 是跨 session 的操作契約，
`CLAUDE.md` 只保存專案意圖並指向它。Docker container 必須是有界生命週期：
one-shot 一律 `docker run --rm`，Xvfb 等背景程序須由 trap 收回；每批 RE／測試／
抓圖後都要檢查並停止、刪除不用的 FD2 container。toolchain rebuild 後另盤點
FD2/dangling images，只保留每種仍使用工具鏈的一份可重現 image，不做會影響
其他專案的 global prune。Capstone 仍只准使用 `fd2-cap-local`，不得建立 host venv。

## 3. 目標架構

```text
Input adapters (keyboard/mouse/gamepad)
        ↓ normalized Commands
Scene FSM: title → story/cutscene → battle → postbattle → town/shop/church/preparation
        ↓                         ↘ save/load snapshot
Campaign/Script runner          Persistent party + flags + inventory
        ↓
Battle rules / target selection / AI / animation scheduler
        ↓
Indexed native surfaces + RGBA/Ebiten presentation adapter
        ↓
UI skin/assets (FDOTHER/FDTXT/DATO/FIGANI/TAI/FDFIELD) + audio
```

Runtime 不應再讓 `main.go` 同時決定資料模型、輸入、規則和像素座標。下一階段先定義 interfaces，再搬移；在搬移完成前不增加新的 hard-coded handler。

### 3.1 Rust／Bevy 改寫的 crate 對應（2026-11-14）

實作主線改為 `remake-rs/`，Go 版凍結為對照規格；計畫與階段依 [119](../goal/119-goal-rust-bevy-rewrite-20261113.md)。上圖的分層在 Rust 版對應如下，規則層以下不依賴 Bevy，可在無畫面容器中測試。

| 層 | Rust crate | Go 對應 | 狀態 |
|---|---|---|---|
| 原版格式解碼 | `fd2-formats` | `fdsave`、`fdicon`、`afm`、`fdtxt`、`fdother`、`dato`、`figani` | R1 已完成，與 Go 黃金資料一致 |
| 戰鬥規則、目標、AI | `fd2-rules` | `internal/battle` | R2 已完成，同種子 AI 戰鬥逐步重播與 Go 一致 |
| 戰役、內容與戰鬥演出 | `fd2-campaign` | `campaign`、`ending`、`editorcanonical`、`localization`、`musiccatalog`、`indexedmap`、`battlepresent` | R3 已完成，讀入全部劇本與語系與 Go 黃金資料一致 |
| 遊戲狀態機 | `fd2-game` | `cmd/fd2` 的場景流程 | R4 已完成，第一章受控流程的 40 個檢查點與 Go 黃金逐位元組相同 |
| 畫面、輸入、音訊 | `fd2-app`（Bevy） | Ebiten 呈現層 | R0 可行性已驗，R5 未開始 |

Rust 版目前只證明與凍結 Go 版一致，沒有新增原版對拍；E 級證據仍以 Go 版與 dosgolem 收據為準，R8 切換前不得宣稱 Rust 版可玩。

## 4. UI interaction contracts

每個 contract 都必須有 state、可見 render model、輸入 command、side effect、headless test 與一個實機／截圖 gate。

| ID | UI / 流程 | 必須還原的操作契約 | 目前狀態 |
|---|---|---|---|
| UI-01 | Title/main menu | 上下選擇、確認、取消、save/load、游標音效與 focus state；開場按鍵只可中斷原始第三參數標為 `skippable` 的當前 AFM 幕，並繼續下一幕，不得以 ESC 無條件略過整段 | partial；`TitleMenuState`／`TitleSlotState` 已與 Ebiten 輸入共用並有 deterministic trace；`0x20421` 的 `(index, delay, skippable)` 與既有 index 3／1 可中斷證據是逐幕輸入契約。開場流程與 boot/campaign 接線現況依58，不以逐幀一致作驗收門檻 |
| UI-02 | Battle field | 游標格、鏡頭、可移動格、高亮、單位 HUD、方向／面向 | partial；`native-map-ch01-original-video.png`（320×200）與正式 handler 截圖 `native-map-ch01-remake-handler.png`（640×400）不是同一狀態。新圖由 `story_ch00_handler` 的 73 拍快速時鐘保留 LOADCH、JOIN、SPAWN 與 battle handoff，並唯讀掛載原版 `FDOTHER/FDSHAP/FDICON`，再套用 IDA 已證實的 FDFIELD b1 selector；這修正舊 b0 映射造成的敵軍圖像錯誤，也排除舊直接 `battle_ch01` 除錯入口造成的單角色假象。舊圖的場上單位、游標與 HUD 差異不能作為目前渲染器缺陷證據；較早 E1 raw 相機／游標欄位也不等於畫面一致。2026-08-10 已以同一 `FD2.SAV`、相機、游標、回合與單位狀態建立 DOSBox／重製逐幀範圍比較，最近鄰縮放後內容區只剩 22 個畫布邊界差異像素，並以 [`battle-field-ch01-scoped-compare-20260810.png`](../figures/battle-field-ch01-scoped-compare-20260810.png) 固定三欄證據；記為 ch01 scoped E2 candidate，仍不得外推至其他章節、一般玩家 CONTINUE 或完整戰場介面。詳見 [`battle-visual-gap-ch01.json`](../data/ui-traces/battle-visual-gap-ch01.json)。 |
| UI-03 | Action menu | move/attack/magic/item/status/wait/end-turn 的可見項、enable gate、取消回上一層 | partial；`0x1741c` 的 raw cell index 是 `3*firstArgument + 2*secondArgument`。battle wrapper `0x18d8c` 的第一表固定 `[0,1,2,3]`，所以第二表為 0 時 cells 為 `[0,3,6,9]`、為 1 時為 `[2,5,8,11]`；舊的乘數倒置／`[0,2,4,6]` 斷言已勘誤，詳見 [CONTINUE overlay IDA evidence](../data/ida/fd2_continue_action_overlay_ida.txt)。2026-08-22 IDA 進一步證實共用 `0x117E7` 在 `0x12C0D==-1` 時呼叫 `0x16F55`，故空游標 `[21,15,18,12]` 四格不再限於 chapter0 CONTINUE；正式 battle 現要求完整 FDOTHER #2 後開啟面板，只有 direction3／END 會走四幀命令框關閉，再以 DATO #75、FDOTHER #5/#2、FDTXT `0x1A3/0x1A4/0x19C` 跑6＋4展開、YES／NO、4＋5收合、接受／取消回覆逐字形發布、完整句後再等待十二個60 Hz畫格並復原來源；只有YES才進敵方回合。缺任一資產在關閉命令框前拒絕，其餘三格仍失敗即關閉。runtime 以 caller-owned lifecycle 呈現 opening `0..3` 與獨立 closing `0..3`，並延後 command/item/spell/attack/wait side effect，直到第四個 close present 完成；因 native loop 無 delay call，只宣稱順序／present count，不宣稱毫秒時長。[8-frame Xvfb artifact](../figures/action-overlay-open-close-remake.png) 由目前 source 與玩家 FDOTHER.DAT read-only mount 產生。native command grid 亦已定為 320×200、每欄四列，label `(18+100*col,103+22*row)`、MP 右側、↑↓ wrap/←→±4 bounded；scenario raw command mask 已可 materialize。Docker/Xvfb 以 player FDOTHER.DAT 捕捉的 [悠妮 command-0 grid](../figures/native-command-grid-remake.png) 證實 mask→label→palette/font→renderer 路徑，非 original visual diff。`fdother.CaptureActionOverlaySnapshot`／`RestoreActionOverlaySnapshot` 與 `ActionOverlaySnapshotOrigin` 現已對齊原版 `0x175a9/0x17643` 的 72×72（`0x1440`）索引快照、每列 `0x1c8` stride、游標各減一格的 owner，並有失敗即關閉回歸；詳見 [IDA snapshot evidence](../data/ida/fd2_action_overlay_snapshot_ida.txt)。現行 Ebiten adapter 尚未消費此快照（每幀由整幅場景重畫避免殘影），因此 native snapshot backup/restore 的正式 consumer、其餘三格 owner、精確 tick／音訊與逐章 DOSBox visual diff 仍未關閉。 |
| UI-04 | Target/range/item selector | 武器 min/max reach、法術 range/AOE、item兩欄四列、不可用目標灰化、確認／取消 | partial；command/item targets與 observed item effects已閉合。`0x1b9de/0x184c0` 固定 compact prefix、input、layout與raw icon IDs；`0x18409` 的12-frame open11→0/close0→11及left/upper/bottom clipped rectangles已有Ebiten adapter。2026-08-22 已以同一未修改 `FD2.SAV` 從標題 CONTINUE 正常操作至悠妮 command 0 目標模式，原版四次擷取證實 `0x51A97` 20相位 LUT 是動態生命週期；重製也由一般 X11 輸入抵達同一座標與command ID的正式modal，並停止覆蓋非原版診斷短訊。原版為窄 `PLAYER-E2`、重製為deterministic `RUNTIME-E1`，兩側時鐘相位不同，不能宣稱逐像素一致。tracked item Enter transaction已接，但indexed effect presentation、完整weapon/AOE/LOS與其他commands的DOSBox visual diff仍fail-closed |
| UI-05 | Dialog | 上／下框、portrait anchor、文字避讓、控制碼、分頁／捲動、嘴型、輸入鎖 | partial；ch24兩個lookup已用原版indexed frame接通開框、逐字、完整頁等待期m0/m3嘴型與收框；`internal/dato.MouthState`保存`0x16D00` post-decrement。2026-09-14 dosgolem 三臂另證實第一關戰鬥事件與第二關回合起手對白都把 Escape 當成與 Enter 相同的單次推進，正式兩分支已共用 typed gate；無輸入臂維持等待，見[`battle-dialogue-esc-vs-enter.json`](../data/ui-traces/battle-dialogue-esc-vs-enter.json)。其他caller layout與同狀態E2仍未閉合 |
| UI-06 | Battle HUD | HP/MP/LV/name、面板 sprite、數字 cell、依游標避讓、palette/clip | partial；需以 FDOTHER/UI loader 和截圖差分驗收 |
| UI-07 | Postbattle | result → handler → reward/roster cleanup → town/shop/rest/preparation 或 ending；不可預設直連下一戰 | partial；campaign schema 與 bounded menu trace 可表達，`town_ch02→preparation_ch02→story_ch02_pre→battle_ch02` 已有可重播 trace。目前24個 postbattle節點全數已接 authored binding；玩家第29戰已達正式 RUNTIME-E1；各節點只代表重製端 E1 admission，不代表一般玩家 E2。玩家第17、18、20戰已依 raw ch16、ch17、ch19 的直接控制流程分別接入60／61→61／62、55與83→84 runtime frontier，並保留 `town_ch18`、`town_ch19`、`town_ch21` 及 save/load 邊界。未綁定節點原有的泛用 `sync_party→set_chapter` 會繞過 runtime guard，現已移除並以空 beats 失敗即關閉。逐關戰間畫面與一般玩家路徑仍不足；直接位址證據見 [`fd2_ch16_post_ida.txt`](../data/fd2_ch16_post_ida.txt)、[`fd2_ch17_post_ida.txt`](../data/fd2_ch17_post_ida.txt)、[`fd2_ch19_post_ida.txt`](../data/ida/fd2_ch19_post_ida.txt)、[`fd2_ch12_post_dispatch_ida.txt`](../data/fd2_ch12_post_dispatch_ida.txt)、[`fd2_ch05_post_dispatch_ida.txt`](../data/fd2_ch05_post_dispatch_ida.txt) 與 [`fd2_post26_28_dispatch_ida.txt`](../data/fd2_post26_28_dispatch_ida.txt) |
| UI-08 | Town/hub | 可見選單、離開、shop/church/preparation 入口、BGM/SFX、持久隊伍 | partial；`campaign.MenuState` 已與 `choice/town` runtime 共用。ch02 variant0 的 [`selection0–5`](../figures/town-hub-six-selections-original-vs-remake.png) 都已達原版 DOSBox／source-built remake raw RGB 整幀相同；variant1與variant2 selection0–4 另有修改 LOAD 路徑 E2，兩組五項都與指定 pulse 640×400 整幀 AE=0。Left/Right wrap、Shift+F1 reveal、Enter進variant5及Escape回selection5亦有原版 input trace；shop/church/preparation 與 hotel raw route/return trace已接，仍需variant2 selection5 的 BIOS 掃描碼／Enter、未修改玩家路徑與逐章route E2 |
| UI-09 | Shop | buy/sell、商品／角色／slot 游標、裝備詢問、金錢／庫存原子更新、secret gate | partial；四條production owner已接原版indexed compositor。ch02 variant1/3/5 service、purchase list／Yes-No／不足金／收件者，以及sell roster／items／Yes-No均有route-patched原版／production同狀態整幀相同。賣出短劍後的五個成功原子影格、`0x2D3FF`向上金幣滾動11／36元及返回原actor名冊cycle0／1又有九組整幀相同；正式擁有者分成success、credit、inventory publish三個邊界，不能直接跳新金額或提前移除背包。service2名冊／面板與service3來源提示／名冊、物品、目的提示／名冊已有route-patched partial E2；物品清單舊有AE=2已定位為店員背景兩點動畫相位，靜態清單在該狀態一致，其餘動畫相位尚未同步。這些party畫面使用screenshot-only typed/raw bootstrap，不代表完整campaign/native save E2。正常campaign JOIN→LOADCH、四種mutation→town→JSON save/load及ch26祕密商店已有E1。尚待recipient scroll、no-recipient/full、service2動畫相位與mutation／restore、service3 mutation／empty／full、其他章節、原版存檔與未修改一般玩家E2；不再把service3五個穩定子面板列為未做 |
| UI-10 | Church | revive、class change、費率、候選過濾、確認／取消、缺資料 fail-closed | partial；class path 已對齊 `0x31385→0x31793→0x311DC→0x19953`：Lv>=20、portrait<0x12 且 !=7，三列可見候選、上下 bounded，special>optional>default 自動解析唯一 target，再以左右 Yes/No 確認。`0x31019` 的 FDICON＋四段 FDTXT row、FDOTHER#14 entry16 panel 與 `0x1974c` 六幀 opening 已成 indexed compositor。候選確認／取消會先跑 `0x2d31b` 五幀 closing＋source restore；`0x19953` 已接 FFFC 動態角色名、FDOTHER#2 cells16/17、48/49與51/52 normal/pulse、四幀 opening／`0x197e5` 四幀 choice closing，之後再跑 dialogue closing 五幀＋source restore，最後才 mutation／返回。所有幀只由 Draw acknowledgement 推進。`0x3072f` stable scene 已由FDOTHER#5 raw grid/four-mode digits、FDOTHER#14 entry1、DATO#131與FDTXT585/586合成；`0x2d669`四幀開關、closing source restore及`0x2d85f`兩-tick selected pulse均接runtime並有原版資源artifact。FD2.SAV、raw service0 command overlay與未接callee仍fail-closed |
| UI-11 | Preparation | 城鎮出發確認／無城鎮記錄詢問、依名冊門檻略過或進入部署、可選15／19筆另加固定 record0（總上場16／20）、取消、最終確認、進戰場 | partial；`0x2cad7` 與 `0x2d093→0x318ad` 的分流已接資料模型與原版提示。城鎮路徑保留實際 town frame，使用 FDTXT `0x201` 於 `(95,119)`；無城鎮路徑依 `0x2cc04` 清成黑畫面，使用 FDTXT `0x19a` 於 `(100,119)`，肯定結果在完整關框後進入四槽，Enter保存後仍保留列表，Escape才返回選人；見[四槽保存收據](../data/ui-traces/preparation-record-save.json)。兩者都使用 DATO #75、FDOTHER #5 對話框、FDOTHER #2 Yes／No 與 6＋4＋兩 tick 脈動＋4＋5＋還原生命週期。`0x318ad/0x31e80` 的三區背景、計數、10 欄角色格、游標、彩色／灰色繪法、四向輸入與 `0x17fc0` 狀態已接；`0x320fc` 證實 selection byte i只重排 persistent record i+1，record0固定且不消耗quota。`0x1297d` 的有號 BIOS 低字差值與可見 `0,1,2,1` 待機週期亦已接。`0x31d3c` 最終確認沿用相同生命週期，文字為 FDTXT `0x292`，呈現原畫面後才處理結果。呼叫端也已閉合：城鎮出發 `0x2d16b` 收到 0 會退出，直接整備 `0x2ccd6` 收到 0 則重選。缺任一原始記錄或資源即退回。2026-08-26 外部 checksum-valid 晚期槽已由未修改原版普通 LOAD 走過 save-NO、19人選擇、最終確認與戰前劇情至第30戰，形成候選 E2；仍缺同狀態重製像素差分、跨畫面初始相位及第29戰勝利寫槽的完整來源鏈。`0x1f42d` 屬戰場進入演出，不再列為選人視窗動畫 |
| UI-12 | Save/load | scene-safe boundary、campaign cursor、flags、party/inventory/equipment、version/checksum、四槽 selector | partial；remake title LOAD 已還原四槽 bounded selector 與原版 indexed compositor。合法 IDA 9.4 固定 reader `0x2602c..0x26098`、writer `0x30012` 及其僅有的 `0x2ccb6/0x2fd93` 戰間呼叫者；兩端只處理 metadata `+0..+9`。production 以綁定參考 EXE 雜湊與 `0x526b9` 的 editable gate table 將 raw chapter 1..29 還原到既有 town／preparation node，先完整驗證 persistent record→typed party、節點型別及重複 identity，再一次套用 campaign cursor、gold、party 與四個 raw option bytes；錯誤不部分 mutation、不誤轉 JSON loader。ch21／ch27 inventory postbattle gate 已在存檔前完成，LOAD 不重播。空槽及修改存檔 chapter1 有效槽畫面均與 DOSBox 全幀 RGB 相同。2026-08-26 外部 checksum-valid raw chapter `0x1c` 槽已由未修改原版正常 LOAD 恢復並走到19人整備與第30戰，達候選 E2；仍缺第29戰勝利當下由原版 writer 建槽的完整來源、metadata `+10..+39` 其他可能 consumer、刪除／覆寫及同狀態重製差分。2026-08-22 未修改原版 CONTINUE 戰場按F5後畫面不變且FD2.SAV雜湊不變，動態支持戰場不能建立chapter slot |

### 4.1 教會轉職後的重製存檔邊界（RUNTIME-E1 契約）

原版 `0x31793` 目標表、`0x314A7..0x3157A` 寫入與職業顯示／裝備消費端已
固定轉職會改動的持續角色欄位；這裡不重新推定 `FD2.SAV` 位元組配置。重製自有
JSON 存檔只在離開教會、回到可編輯 town 節點後建立，並須保存正式
`applyChurchClassChange` 已發布的完整 typed roster，而不是由測試手動捏出轉職後角色。

現行整合回歸依序執行：town 選單進教會、`NativeClassChangeTarget` 解析唯一分支、
`applyChurchClassChange`、`leaveChurch`、安全 town 節點存檔、清除目前記憶狀態、再由
相同槽位讀回。讀回後至少核對 campaign cursor、membership／join order／deployment、
portrait、class、raw class、battle figure／map selector、MV、EXP、HP／MP、基礎與
裝備重算欄位、背包及裝備旗標；教會模式、候選陣列與戰場狀態不得跨節點殘留。

2026-08-22 實跑另發現讀檔前的 `churchMode`、候選分支與 indexed 工作原本會
殘留到 town；`loadGameFromSlot` 現在先原子清除這些未序列化暫態，再進入存檔節點。
這項契約只證明重製正式轉職交易可穿越自有 JSON 的 town 邊界，列
`RUNTIME-E1`。它不證明原版四槽 `FD2.SAV`、未修改 DOSBox 的轉職後存讀檔、精確
隨機成長序列或逐像素教會畫面；這些仍依 UI-10／UI-12 的既有 E2 門檻處理。

`0x50` persistent roster 的匯入邊界已開始由 raw snapshot 推進到具型別
view。合法 IDA Pro 9.4 重核 `0x112A5` constructor、`0x1145A` equipment
recompute 與 `0x17EEF→0x17FC0` status consumer，固定 `+5/+6/+7/+8`、
八個 item cells、五個 command bytes、race/class/level、六個 transient
bytes、base AP/DP、MV/EXP、DX、HP/MP 與 AP/DP/HIT/EV offsets。
`fdsave.PersistentRecord.View` 只投影這些已證實欄位並保存 signed word；
raw presentation key 與 identity 分開，尚未接名稱／class／sprite resolver
或 normalized `battle.Unit`。直接證據見
[`fd2_persistent_roster_ida.txt`](../data/fd2_persistent_roster_ida.txt)。

raw ch06 post（玩家第 7 戰）的分支已由 IDA Pro 9.4 主判讀與 Docker
Capstone 覆核：先 `sync_party`，只有 `[0x53ad5]+0x11 == 1` 才呼
`unit_inactive(43)`；inactive 走 dialog index5，active 才執行 `0x233c6`
layout、dialog index4、JOIN12。layout arrays 為
X=`[12,11,13,10,14,10,14,9,15]`、Y=`[4,4,4,5,5,6,6,7,7]`、
pose=`[0,0,0,3,1,3,1,3,1]`，另有 special slot43=`(12,7,pose2)`，
camera raw `(6,2)`。先前把 slot43 解讀成 96-slot 容量中的空白 record 是
錯誤斷言：map6 正確 runtime 順序是 party 9 人→group1 25 人（34 slots）→
event25 group2 10 人（slots34..43）。更早的 map6 event26 只在六個原始格子
的 selector0 路徑執行：觸發單位 raw `+6 != 0` 時，以 `0x3419C(9,27,0)`
保留 slots9..27 的 `+0x34` 高四位並清低四位，才寫 state16=1。`0x34924`
在 enemy turn10 先要求 state16==1，通過後依序 spawn2、pan `(16,10)`、
ACTING30、FDTXT index2，最後才寫 state17=1；ACTING30 本身直接引用
slots34..43。重製現於行動收尾分派走行時記下的 selector0 事件執行 event26
（任何方向踏入都算，見 §第七章章工作單元），event25 同時要求 turn10／state16==1；
未踏格反例不增援。戰後再以精確
34／44 frontier、state17==1 的 44-slot 細化與 raw byte5 bit0 接通
`postbattle_ch07_persist→town_ch08`，缺任一產生端即失敗關閉。直接證據見
[`fd2_ch06_post_event25_ida.txt`](../data/ida/fd2_ch06_post_event25_ida.txt)；
目前為 E1，尚缺未修改一般玩家路徑的 DOSBox E2。

> **歷史快照（2026-08-02；後續現況以本文件的 2026-08-09 稽核為準）**

2026-08-02 重新核對主迴圈後，撤回 2026-07-27 的錯誤同號索引斷言。
`0x25e23` 以目前 raw chapter 選 post-handler，handler 自己才增加章節；因此玩家第N戰必須執行
`ch(N-1)_post`。`postbattle_ch14_persist` 現改接 `ch13_post`，`postbattle_ch15_persist`
改接 `ch14_post`（native `0x239bd`，條件對話→sync→JOIN15→set_chapter15）。raw
`ch15_post` 實際屬於第16戰戰後；「`postbattle_ch16_persist` 仍 unbound」僅是
2026-08-02 的歷史狀態，已由 2026-08-09 的 E1 production 接線勘誤取代。
稽核工具不再把非空 binding 視為正確，而會比對這個已證實的零基索引關係；截至本輪，
`postbattle_ch04/05/08/09/10/11/12/13/18/19/24/25/29` 共13個既有同號 binding 會報
`active_index_mismatch`。逐章複核後，ch04/05/09/11/12/19/25 已安全移接至前一號 raw
binding；ch08/10/13/18/24/29 因未知呼叫、缺 mapping 或來源位址可疑而撤回錯接並失敗即關閉。
後續以 IDA 逐一補驗共享尾段並啟用 raw ch25、ch27 與 ch05 的正確 owner；**當時歷史稽核為**
13個 active、11個 blocked，沒有 mapping complete、index mismatch 或 inline bypass。

同輪重讀 `ch15_post` 已補足 layout evidence，但沒有解除 gate：native 先寫 slots `0..15`，再寫
special raw slot65=`(28,30,pose2)`、camera `(22,25)`，並由 acting resource49 操作 slot65；之後掃
slots66..73。IDA Pro 9.4 已確認 `sub_3453E` 以參數乘 `0x50` 後讀 runtime record `+5 & 1`，
所以 `0x42..0x49` 確為 slots66..73，不是角色或事件編號。inactive 計數、raw global
`[0x53bef] > 18` 與 record word `+0x42 >= 0x140` 已有受限條件原語；但一般玩家原版 runtime
shape 尚未擷取，故當時不接入 campaign runtime；此歷史 gate 已由 2026-08-09
四分支 E1 回歸解除，仍不代表一般玩家 E2。

條件模型現新增 `native_inactive_count_gt`：它只接受 address-independent 的明確 slot list 與
threshold，逐 slot 要求 native record byte5 provenance，再以 bit0 inactive count 做嚴格 `>` 比較；
缺 slot 或缺 raw byte5 不得退回 HP/OnField。這可表達 ch15 的第一個 predicate，但不替代同一
handler 的 raw global/record-word comparisons，因此當時 ch15 仍不可解除 implementation gate；
後續已由 production handler 與真實回歸補齊。

本輪再以 Docker Capstone 重讀 ch15 `0x23a0a..0x23b52`：`0x1a5b9` 明確對全域
`[0x53bef]` 做 `inc`，而 handler 在 `0x23a9a` 直接比較 `>0x12`；`0x23aad..0x23abb`
則從 `[0x53a45]` 取 runtime record 的 raw u16 `+0x42` 並比較 `>=0x140`。remake 現以
`State.NativeRoundCounter`（只在有 raw provenance 的載入狀態初始化／遞增）及
`Unit.NativeRecordWord42`／`HasNativeRecordWord42` 保存兩個來源；compiler/runtime 新增
`native_round_gt` 與 `native_record_word_gte`，缺 provenance 或 offset 不是 `0x42` 一律
fail-closed。這兩個 primitive 有獨立 compiler／BeatRunner regression；ch15 已有可編譯的
OR／else CFG，但 `[0x53a45]` 的一般玩家 runtime shape、JOIN-time persistent record 與 save
boundary 尚未全部閉合，因此當時 `postbattle_ch16_persist` 仍維持 unbound；此歷史語句已由
2026-08-09 的 production E1 勘誤取代，不宣稱已達 E2。

後續 producer trace 又閉合一層：constructor `0x10d7f..0x1100c` 在 `0x10fe9` 將生命值
輸入寫入新 runtime record 的 `+0x40` 與 `+0x42`，`0x10ff1`／`0x10ff9` 則將魔力輸入
寫入 `+0x44`／`+0x46`，最後才呼 `0x1b750` 重算衍生欄位。高階分支的生命值公式是
`u16(high[+2])*level`，魔力公式是 `high[+4]*level`；低階分支分別是
`u16(lower[+3])+lower_aux[+6]*(level-1)` 與
`u16(lower[+5])+lower_aux[+8]*(level-1)`。`tools/export_units.py` 因此在具備完整
原始表來源時導出 `native_record_word42` 與 `native_record_word46`；
`sync_native_selector_fields.py` 將兩者連同初始命令遮罩同步到 33 張地圖。載入器只在
欄位具備來源時，以 `word42` 初始化 `HP/MaxHP`、以 `word46` 初始化 `MP/MaxMP`；
舊式可編輯列缺欄位時仍沿用既有正規化數值，不從其反推原始欄位。表格不完整或 selector
未覆蓋時不輸出，相關原始消費端維持失敗即關閉。

sync boundary 也已補上來源傳遞：`syncPartyFromBattle` 的 snapshot 會保留
`NativeRecordWord42/HasNativeRecordWord42` 與
`NativeRecordWord46/HasNativeRecordWord46`；`applyPersistentStats` 在 LOADCH／戰場重建時
再把兩個 raw word 複製回 runtime，且不會由 `HP`／`MaxHP` 或 `MP`／`MaxMP` 反推。
`MapSelectorSlot` 則是每場戰鬥由 `0x11019` cache 重建的 runtime `unit+2`，不可跟著
persistent overlay 跨戰複製；只有其 raw `+7` key 可持續。此修補只關閉資料遺失邊界，
不代表目前所有 units JSON 都具備 constructor input，也不解除 ch15 handler 的 binding gate。

為保留 ch15 的實際 OR 控制流，條件模型另新增受限的 `native_any_of`：compiler 只允許
已閉合的 `native_round_gt` 與 `native_inactive_count_gt` 子條件；runtime 在任一 raw 子條件
已證實為真時才回 true，所有子條件都無法取得 provenance 時仍回 error。這是 compound gate
primitive，不是開放式腳本 expression language。ch15 candidate 已可編輯且可編譯；現行
campaign 不執行它的原因是 runtime／persistent／save 證據門檻，而非檔案擁有者問題。

另新增 [`ch15_post_cfg.json`](../../remake/assets/cutscenes/handlers/candidates/ch15_post_cfg.json) 作為
address-preserving candidate：它把 `0x23a9a` 的 `round>18 OR inactive_count>4` 與
`0x23aad` 的 `else +0x42>=0x140` 寫成 nested editable CFG，並保留 dialog/acting/JOIN/
set-chapter source addresses。2026-08-02 的 IDA 直接指令重核修正一個高風險錯置：
`0x23b1f` 會跳過 JOIN18，故 JOIN18 只在 `+0x42>=0x140` arm，不能放在共同尾端。
IDA 直接指令另閉合入口 producer：`sub_320FC` 只重排、不刪除 persistent records；
`sub_1088D` 依 FDFIELD header 建立固定 party slots，先完整複製 persistent records，不足才補
byte+5=1 的空 record，最後 `sub_10B4E(0)` 無條件 append 所有 group0 rows。raw ch15 對應
第16戰 map15：16個 party slots 加60筆 group0，故 candidate context 固定76。這是雜湊綁定
資料與直接指令的靜態閉合，尚非一般玩家 E2；JOIN-time persistent record、branch trace 與
campaign consumer 尚未閉合前，原始 `ch15_post.json` 與 `postbattle_ch16_persist` 都維持
fail-closed；這是歷史 gate，已由 2026-08-09 勘誤解除至 E1。
直接證據見 [`fd2_ch15_post_ida.txt`](../data/fd2_ch15_post_ida.txt)。

### UI restoration execution plan（2026-07-27）

UI 還原採「先操作契約、再 renderer fidelity」的垂直順序，不把單一 native offset
或一張漂亮截圖當成完成：

1. 先以同一條 deterministic trace 串起 `title → story → battle → postbattle → town/shop`；
   `TestUIShellVerticalTraceKeepsPostbattleTownAndShopBoundary` 已固定 battle win 必須經
   editable postbattle node，再進 town，shop 結束後回 town，不能直接進下一戰。
2. 對每個節點保存 state trace、可編輯 JSON 轉場、headless regression 與 screenshot artifact；
   原版沒有 E2 ground truth 的畫面維持 partial/blocked，不以 normalized UI 升級 native parity。
3. 再將 battle field、action overlay、command grid、target selector、dialog、HUD 依原版
   input/layout evidence 接入同一個 modal state stack；native target/effect 未閉合前 confirm
   必須 fail-closed。
4. 最後才做 indexed compositor、palette、FDOTHER/FDTXT/DATO 資源差分與逐章 campaign trace。

目前 SDD-3 已進入 `[~]`：title／campaign hub／shop 的 state chain 與既有截圖可重跑，
但 battle field/action/dialog 的同一路線畫面差分尚未完成。這是「可操作 shell 有進度、
原版 UI 尚未等價」的明確判定。

### UI acceptance gate

在 `UI-01…UI-12` 每項至少有一個 deterministic input script、預期 state trace 和 screenshot artifact；只通過 Go unit test 不算 UI 完成。截圖測試需記錄解析度、幀號、輸入序列，並比較 cursor/menu/dialog/panel 的 bounding boxes。無法取得原版 ground truth 的項目標為 blocked/assumption，不得用「看起來合理」關閉。

2026-08-23 使用者決定：全戰役長程通關改由人工遊玩後回報問題，不再作為代理程式
工作項目。現有章節、戰後、城鎮、存讀檔與持續隊伍的決定性回歸仍保留；人工回報
的問題再建立最小重現案例。這項決定只取消高成本的全程自動／代理試玩，不降低每個
新戰鬥指令、敵方人工智慧與介面切片的原版證據、正式執行期及聚焦驗證標準。

### UI-03 native command data contract（E0 partial）

原版 `0x1c269` 將 0x50-byte unit record 的 `+0x1a..+0x1e` bit array 展開為
`command_id = byte_index*8 + bit_index`（0..39）；`0x4e516(id)` 對應到
`0x619fd + id*7` 的 command record。construction path `0x10f7f/0x11399` 只 copy initial
4 bytes 至 `+0x1a..+0x1d`、清 `+0x1e`，而 `0x1d7fb` 可依 `id/8` 將 runtime bit OR 回 array。
`0x159fa` 另要求 `command_record[5] <= unit.current_mp`（unit `+0x44`）。

FDFIELD 26-byte roster 的 source bytes `b13..b16` 現由 `parse_field.py` 和
`export_units.py` 保留為 `initial_command_mask`；battle `Unit.NativeCommandMask` 以五個 bytes
materialize，並只提供原版 byte-major／low-bit-first 列舉與 bounded OR。這條管線刻意不覆蓋既有
`Spells` normalized list：後者是 legacy gameplay approximation，不能再被宣稱為原版 raw command source。

Scenario party override 也已採同一欄位：`PartyMember.initial_command_mask` 只接受空值（舊 editable
scenario）或精確四 bytes；`LoadScenario` 對其他長度 fail-closed，避免截斷後偽造另一個 command inventory。
`gen_campaign.py` 從 EXE `character_defaults.json` 依角色 index 帶入該 raw source，並已重產
`ch01..ch30.json`，且不覆寫既有手工驗證的 scenario 欄位。ch01 的悠妮為 `[1,0,0,0]`，其餘初始三人為全零，均直接來自
character-default table，絕非由 legacy `Spells` 反推。戰後 persistent snapshot 亦保留完整五-byte runtime
mask，因此 `0x1d7fb` 型 level-up OR 不會在 town/preparation 邊界遺失。

`0x4e516(id)` 的 backing bytes 對 `id=0..35` 與 EXE `spell.json` 7-byte rows 逐 byte 相同，故這個
已證實範圍的 record layout 可共用 `dmg:u16, hit:u8, dist:u8, range:u8, mp:u8, target:u8`；MP gate 是其
第 5 byte 的獨立直接證據。IDs 36..39 雖可由 pointer arithmetic 取到相鄰 7-byte data，FDTXT labels
卻是空字串／系統訊息，且所有 FDFIELD + character-default initial masks 實測最高只設到 ID 30。故不得把
36..39 加進 `SpellBook` 或宣稱第五 byte 的 dynamic path 已被實機素材證實。

runtime 對 native path 使用 `NativeCommandRecord`，不使用 normalized `Spell`：它將 bytes `+3/+4/+5/+6`
明確暴露為 `SelectionMode/EffectMode/MPCost/TargetCode`。loader 可讀現有的 physical export `spells.json`，但逐 row
重解 `raw` 的七個 bytes 並要求所有 JSON field 一致，且只接受連續 ID 0..35；任一 editable presentation 欄改壞、
缺列或未知 ID 都 fail-closed。Game bootstrap 只把這份 immutable book copy 到每個新 `battle.State.NativeCommandBook`；
它不取代 `SpellBook`，也尚未驅動 UI/effect。

選單 confirm 的 execution contract 必須再區分：`0x1cff0` 先完成 raw command ID 的 selector/target path，再由 ID 分派。`0..8`、`0x18`、`>=0x1c` 呼叫 `0x2a6bd(unit, id, target, scratch)`；`0x09..0x17` 與 `0x19..0x1b` 先走 `0x1d6c8(id)` 的四輪 palette flicker，之後才進 `funcs_1541f[id]` jump table。這證實 command 0 屬 generic pipeline，**不**證實它等同 normalized `Spells[0]`、也不允許在未解 callee 前為它填 damage/target contract。native-grid confirm 對無完整 effect trace 的 ID 必須維持 fail-closed。

`0x2a6bd` 的 command-0 entry 本身也不能被誤讀成 effect formula：它以 ID 作 presentation mode，command 0 不走 `>=0x20`／`0x18..0x1b` 的 special early branch，而採 generic compositor defaults，並經 `funcs_2ac25[0]=0x26152` 多輪繪製 320×200 battle buffers、FIGANI／FDOTHER cells、present/tick。這是已證實的 renderer boundary；HP、status、MP mutation 的責任仍需沿其後續 callee／caller 另行 dataflow 證明。

> 歷史快照（2026-07-26）：下段保留當時「尚未接 campaign」的研究邊界；它已被
> 2026-08-22 的正式 `battle_ch30→ending` E1 現況取代，不可再當成目前阻擋狀態。

2026-07-26 official IDA recheck further closes the `0x2c405 → 0x2c548` hand-off boundary. After the 500-pass phase-0 scroll, native code frees staging, allocates one `0x1f400` and two `0xfa00` buffers, loads `TAI.DAT` entry `3` and `FDOTHER.DAT` entry `0x38`, and blits the latter into the first indexed buffer before iterating party records from `[0x53bfb]-1`. This resource/buffer contract is now recorded in `assets/endings/native_2c548.json`/worklist; it does **not** authorize a PNG or generic-fade adapter. The later standalone `internal/ending.MontageCycle` now consumes the proven per-party scheduler and indexed renderer against original resources, but it remains separate from campaign／input handoff and does not claim general-player E2.

Runtime audit correction (2026-07-28): the prefix player already executes
frame12..108 and both 40/200-pass compositors, but its preview adapter retained
a single `queued` latch after the first `0x2c39b` block. That made the second
text call at `0x2bf1c` unreachable despite the recovered Player state machine.
The adapter now releases and resets the latch only after every page/line of the
current block is acknowledged, so both chapter26/final branches run in native
sequence. The preview also loads FDTXT resource31 and FDOTHER font resource4
and enables the existing `0x2c405` bridge. A player-archive integration test
now proves the complete recovered path stops at `0x2c548`, not the obsolete
first-text or `0x2c172` gates. This still does not authorize the montage or a
campaign terminal route.

The same IDA pass closes the previously omitted `0x29164` mirror branch. When `unit[+6]==0`, the native path at `0x2927e..0x29357` retains the 9-pass `stage=8..0` and `stage*6` DAC cadence, but addresses the primary FIGANI frame at `staging+0x140-stage*10`; `arg4==0` gates the extra TAI#3 and secondary-FIGANI draws. This is now an explicit `mirror_branch` record in the editable montage schema with a loader regression. It remains evidence-only: no PNG approximation or runtime renderer permission follows from the transcription.

`Montage.PlanMirrorFigureFade(unitSide,sideFlag)` exposes that schedule as a pure, testable plan (nine exact offsets and DAC deltas, with the `arg4==0` secondary/platform gate). The planner is deliberately not a pixel adapter and keeps the montage fail-closed.

> 歷史快照（2026-08-09）：下段的 standalone／terminal blocked 是當時狀態；正式
> campaign 已於後續接通來源約束的 E1 終局，現況與剩餘缺口以 `58` 為準。

2026-08-09 `0x2c548` standalone executor closure：新增
`internal/ending.LoadMontageCycleAssets` 與 `MontageCycle`，以原始
`FDOTHER#56` backdrop、`TAI#3`、`FDOTHER#5` grid、`FIGANI`、`DATO`、
`FDTXT_031/FDTXT_000` 和 FDOTHER#4 font 建立 provenance preflight；再依
IDA 證實的 slot swap、九段 mirror/non-mirror fade、20 次 secondary loop、
primary descriptor `+6` tick、portrait 220/440 loop、DATO mouth countdown、
五個 FDTXT destination 與最後 64 段 palette 收尾逐步產生 indexed VGA frame。
Docker 以玩家原始資源跑完兩個 unit side branch 的完整 cycle regression。
這是獨立可編輯 renderer，尚未接輸入事件映射或 campaign；`0x10620` 的
raw word 比較、`0x4e031` 的 `0x41a→0x41c` 複製，以及 `0x28a64` 的共用
清理尾端已另以固定位址證據收窄，但不提升為按鍵或戰役語意。campaign
terminal、一般玩家 E2 仍未閉合，因此不解除 `postbattle_ch29_persist` 的
失敗即關閉狀態。完整原始位址與工具雜湊見
[`fd2_ch29_montage_ida.txt`](../data/ida/fd2_ch29_montage_ida.txt)。

2026-08-09 raw input primitive correction：IDA／Capstone 已證實
`0x10620` 只比較 `word[0x41a]` 與 `word[0x41c]`，`0x4e031` 只做
`word[0x41c]=word[0x41a]`；`0x2c950`／`0x2c961` 是 ch29 montage 內的
呼叫點，但 `0x4e031` 也有其他 caller，不能命名成終局專用按鍵消費器。
`0x28a64` 是 `0x28784` 共用清理 epilogue，不是 campaign 返回 owner。
重製端新增 `fdsave.NativeBIOSKeyboardState`，只保存這兩個 raw word 的
比較／複製契約，測試不解碼按鍵、不接 generic skip。按鍵映射、外層事件、
`0x2c194..0x2c39a` handoff 與一般玩家 E2 仍失敗即關閉；證據見
[`fd2_ch29_input_cleanup_ida.txt`](../data/ida/fd2_ch29_input_cleanup_ida.txt)。

2026-08-09 ch29 post-montage tail raw schedule：IDA／Capstone 又閉合
`0x2c194..0x2c39a` 的資源與迴圈契約：FDOTHER #60 的前置 320×200 單影格、#58
的 20-entry frame table、#57 的 768-byte VGA 調色盤、`unit+6/+7/+0x56/+0x57` 寫入、
`0x28a6c(0,1)`、`0x11d40(0,255,0)`、`0x2935b`、20／78 tick、
`0x1f882`，以及最後 FDOTHER #59 的解碼與釋放。三組 20-byte 表以固定版
LE 線性位址 `0x525dc..0x52617`（object 2 檔案偏移 `0x523dc..0x52417`）輸出並帶雜湊；兩組 selector table 分別寫入
record0、record1 的 `+7`，並各自在 `<0x4c` 時即時計算該筆的 `+6=2`，
否則為 0（`0x50` stride，故 `[0x53a45]+0x56/+0x57` 是 record1，而非 record0
高位欄位），第三組寫入 `[0x540ff]`。`MontageTail.Plan` 只產生 raw
entry、不寫入 `battle.State`，也不命名欄位；近似模式另由 `MontageTailPlayer`
消費 20 組已驗證的 TAI／BG／FIGANI 資源、FIGANI descriptor `+6` 延遲與
FDOTHER #58 疊圖，最後保持 #59。這關閉「尾端完全未知」的過時斷言，但不是
精確 `0x28a6c` renderer，也不關閉輸入事件、campaign／town／
 shop／整備／save handoff 或 `postbattle_ch29_persist`；證據見
[`fd2_ch29_post_montage_tail_ida.txt`](../data/ida/fd2_ch29_post_montage_tail_ida.txt)。

2026-08-12 loader／renderer 邊界追加證據：`0x1088d(0x1e)` 由 FDFIELD
#90/#91/#92 建立 31 筆 deployment runtime records；前綴逐筆複製 persistent
`0x50` records、覆寫位置／selector cache／狀態欄並執行 `0x1b750`，其餘筆數
只標成 inactive。`MontageTailLoaderBaseline` 已把這個 **post-loader baseline**
做成唯讀值拷貝與真實素材回歸，但 `0x2c548` 介於 loader 與 `0x2c2a6` 之間，
可能觀察或改動相同 runtime image；所以它明確不是 renderer admission。
IDA／Capstone 也已證明 `[0x540ff]!=0` 的 `0x28a6c` 仍載入 TAI／FIGANI／BG、
經 `0x29164→0x2939d` 合成並輸出 VGA，只略過 `[0x540ff]==0` 才呼叫的
`0x29f72` 一般戰鬥結果解析器。尚缺 `0x2c2a6` 呼叫當下完整 records/globals、
精確 `0x28a6c` renderer、原版輸入／時序及 E2；近似播放器不能解除忠實模式的
20 段失敗即關閉邊界。

2026-08-09 ch29 terminal caller correction：IDA／Capstone 直接固定
`0x25e23` 以 `[0x53c03]` 消費 raw table `0x51de9`；目前已證實
index26→`0x250cc`、index29→`0x25757`。`0x25757` 在 `0x25970→0x2bce5`
後於 `0x25975` 自迴圈；`0x250cc` 則依 `0x24b14(0x64)` 分成 success exit
與 ending self-loop。這修正「`0x25757` 可直接接 preparation」或「table index
等同玩家戰次」的過度斷言，但不提升 `0x24b14` 名稱、frame 語意、一般玩家
chapter provenance 或 campaign owner。完整 caller 證據見
[`fd2_ch29_terminal_callers_ida.txt`](../data/ida/fd2_ch29_terminal_callers_ida.txt)。

Correction: `[0x53a81]` in this call chain is `FDOTHER.DAT#5` (the dialogue-frame bank), not DATO. Official IDA shows `0x2c773` calling `0x168b6(destination=C, stride=0x140, arg8=5, argC=7, arg10=5, arg14=5)` to build that dialogue frame/grid; the later DATO pointer `[0x53a85]` is pasted by `0x4e8af`. This is a resource/layout boundary only; it does not authorize a single-static-portrait or guessed mouth cadence adapter.

`internal/dato` now provides the corresponding resource boundary: four-frame DATO LLLLLL parsing, the native `0x4e916` high-run codec, opaque-zero semantics, and bounds-checked indexed blit. `MouthState` preserves the verified `0x16D00` cadence as a pure tested adapter and is used by the dialogue update loop; complete DATO runtime resource binding and ending UI integration remain explicit gates. For the separate `0x24618` transition, `fdother` now preserves the native full-buffer seed and 456→320 viewport copy contract, but runtime LUT selection and indexed presentation are still fail-closed.

`fdother.PlanNativeDialogueFrameGrid` now transcribes all 49 `sub_1685c` calls for the proven `0x168b6` invocation (12 fixed cells, two `3×2` loops, and a `5×5` raw grid); `Montage.PlanDialogueFrameGrid()` delegates to it. **2026-07-27 correction:** the former ending-only formula omitted `a3=5` from `v6=dst+stride*a4+a3` and mixed byte/stride terms in several placements. The exact first cells are now offsets 2245/2328 (not 2240/2323), portrait-overwritten grid origin is 3208, and the final grid cell is 23752 (not 22812). The common planner exposes only resource indices and byte offsets; cell semantics and DATO mouth timing remain intentionally unnamed.

2026-07-28 `0x2c548` portrait-loop closure: direct Docker Capstone recheck of
`0x2c430`, `0x2c43f`, and `0x2c7cf..0x2c9a9` fixes the DATO paste at byte
offset `0x0c88` and the local countdown at zero initially. A zero value is
replaced by `(random_byte&0x1f)+0x28` without immediate decrement; otherwise it
is decremented first. Results below two choose DATO pointer-table entry 3,
otherwise entry 0. Nonzero party loop indexes run 220 iterations; loop index
zero (the swapped slot 1) runs 440, so it alone reaches tick 220 and switches
the epilogue to FDTXT_031 #45. `ComposeMontagePortraitFrame` now restores the
FDOTHER#5 grid, pastes the selected original DATO frame, and renders all five
FDTXT fields with the proven CD/4C/transparent glyph ABI. It accepts only the
observed FFFE line break and fails closed on other controls. Original-archive
regression exercises both normal and mouth/special-epilogue frames without
mutating the restore buffer.

Timing correction: the calls to `0x17aa9(1)` in the 20-frame secondary loop
and portrait loop consume one native BIOS tick, not one millisecond. The
editable schema and planner therefore use `frame_delay_ticks`; primary FIGANI
descriptor byte `+6` is likewise a tick count. This correction is local to the
montage and does not rewrite separately evidenced millisecond waits elsewhere.

Codec correction: the `0x1685c→0x4e9bb` path copies each selected `FDOTHER#5` cell's width×height bytes directly (`rep movsb`). It is not the `0x4e916` high-run codec used by DATO portraits. `fdother.ParseLMI1RawEntry` now preserves this separate contract and has a real entry-1 byte regression.

`RenderDialogueFrameGrid` now executes that narrow primitive against the 49 verified placements, writing literal zero bytes and preserving native overwrite order. It is only the C-buffer frame layer; DATO portrait paste, text glyphs, input, and ending runtime remain gated.

`RenderDialogueFrameGridResource` now runs the same contract against the player-provided `FDOTHER.DAT#5` entries 1..17, with missing assets failing closed. This verifies the raw resource boundary without promoting the frame bank into a guessed semantic UI renderer.

`RenderDATOFrameAt` and `dato.Frame.BlitAtOffset` now cover the separate opaque `0x4e8af` portrait paste with explicit stride/offset inputs. The caller must supply the recovered staging destination (the ending call site uses `staging+[0x53c67]`); the helper deliberately does not turn that global into a universal UI anchor or infer mouth timing.

`battle.RenderNativeItemPanelBaseResources` now executes the complete proven
`0x17eef` base composition from player archives: corrected 49-cell opaque raw
grid, DATO frame zero at `(8,10)`, then FDOTHER #5 entries 20/21 at `(92,7)`
and `(5,94)`. It stages all writes and commits atomically. The two large
entries use the newly explicit opaque `LMI1Entry.BlitOpaqueAt`, because
`0x4e8af` stores every decoded byte, including palette index zero. The older
statement that `LMI1Entry.BlitAt` represented a “transparent 0x4e8af” was
wrong; transparent callers retain the separate `BlitAt` API. `0x17fc0`
dynamic overlays are deliberately the following atomic pass; only Ebiten
presentation remains outside this base primitive.

Item text-helper correction: official IDA of `0x15f84/0x16559` resolves the
apparent `[0x53a85]` lifetime contradiction. Ordinary words call
`0x4ea2a([0x53a75],glyph,destination,stride,foreground,shadow,background)`;
boot `[0x53a75]` is FDOTHER #4's packed 16×16 1bpp font. `0x16559` instead
indexes the currently loaded DATO `[0x53a85]` and repastes a mouth frame for
dialogue control/animation. Therefore the old “`[0x53a85]` CJK glyph
container” assertion is deleted. For item panel calls, the proven glyph style
is foreground 205, shadow 76, background 0; control-bearing strings must
still fail closed.

Complete item-panel indexed compositor: `RenderNativeItemPanelData` executes
the full `0x17fc0` schedule over the recovered base. Bars preserve
`0x18795→0x17d6f` arithmetic and raw entries 23..30; numbers preserve
`0x1875d/0x187d6` comparison colours, zero padding, six-pixel advance and
overflow entries; icons preserve entries 53/54 and conditional 55..57; the
three text calls use FDTXT #0 plus FDOTHER #4 style 205/76/0 and reject any
control word. `RenderNativeItemPanelResources` selects DATO from record `+7`
and commits base plus data atomically. Synthetic tests cover subpass pixels,
zero bars and failure atomicity; player-archive regression covers the complete
panel. The reproducible 320×200 output is
[`item-panel-native-indexed.png`](../figures/item-panel-native-indexed.png),
generated by `cmd/fd2-item-panel-oracle`; it proves the indexed
resource/layout compositor. The separate runtime bridge below now consumes
that compositor for Ebiten input and 12-frame presentation.

Item-row/runtime bridge: `RenderNativeItemPanelRows` executes `0x184c0` over
the completed panel with compact raw-slot display, category/stat mixed-codec
icons, FDTXT `itemID+181`, selected/unselected foreground 201/205 and exact
stat-number origins. `NativeItemPanelRecordForUnit` materializes the required
80-byte subset only when raw `+6/+8`, `+0x1f/+0x20`, DATO selector and all
eight inventory cells have provenance; normalized HP/MP/AP/DP/DX/HIT/EV/MV,
level and integral EXP are copied only into their independently established
native offsets. The Ebiten adapter uses that record and player archives,
drives opening frames 11→0 and closing 0→11 with the recovered clipped
regions, and maps compact ↑/↓ plus ±4 left/right through
`AdvanceNativeItemSelector`. Missing evidence/assets explicitly retain the
legacy shell. Enter confirmation still refuses type zero and otherwise stops
before the unresolved effect/target transaction. The tracked FDFIELD map
rosters carry `+6/+8/+0x1f/+0x20` through
`sync_native_selector_fields.py`. Direct `0x112a5` disassembly proves JOIN id
selects the lower 24-byte record and writes record bytes0/1 to `+0x1f/+0x20`;
`0x31571..0x3157a` later rewrites only class `+0x20` and selector `+7`.
Scenario generation now projects the 32 cross-checked JOIN rows, persistent
overlay preserves the raw fields/inventory flags, and class change updates raw
class without fabricating a new constructor record. A real ch01 campaign asset
plus player archives passes the Ebiten preparation regression.

The first complete Enter family is now executable for tracked item IDs
198/199/200 (types 8/9/10) and IDs94/95/96 (types 17/18/19). Their rows
independently fix both target stages to mode zero and target code one; the
runtime still validates the actor as the confirmed candidate through
`NativeItemEffectTargets`. The Unit-level
`ApplyNativeItemBaseStatDeltaToUnit` preserves `0x21082` 16-bit wrapping over
raw base AP/DP/DX and `0x1b8e7` compact source removal, then the caller runs
the existing equipment recomputation. `ApplyNativeItemCapacityToUnit` adds
MaxHP/MaxMP without filling current values and applies the low-byte MV wrap
while preserving adjacent EXP, then performs the same compact removal.
Direct caller trace shows successful
`0x20c6f` is followed by `0x13512`; the bridge therefore sets raw `+5 bit7`,
the normalized acted projection, closes the panel and exits the action.
Missing AP/DP equipment-base provenance fails atomically. RNG effects and
non-self target presentations remain outside this completed slice.

`RenderMirrorFigureFadePass` implements only the proven `0x292ad` indexed primitive: it requires a caller-preseeded 640-stride work surface, presents `work+0x140`, blits primary at `+0x140-stage*10`, conditionally blits secondary for `arg4==0`, and presents the same right viewport again. It validates the source-bound separated TAI#3 frame as a 10×3 fully transparent no-op; it does not reinterpret it as a visible platform.

Generic scheduler closure：`funcs_2ac25` 是 command-indexed function bank（ID0 entry `0x26152`）。`0x2a6bd` 先以 mode 0 呼該 entry 取得前段 step count；每一步先從 baseline 複製 320×200 至 640-stride work buffer，呼 mode 1，組合 actor FIGANI，再呼 mode 2，最後才複製至 VGA 並 `0x17aa9(1)` tick。每個 final target 另以 mode 3 取得 target-loop count，逐幀依序呼 mode 4、組合 target FIGANI、呼 mode 5後 present／tick；全目標完成後才是 mode 6 與逐幀 mode 7／8 尾段。`0x2b9a1` 並非未知 effect，它以 descriptor `frameIndex*4+8` 指向 frame的 byte+6 delay，遞增 `0x540fc`／`0x540fd` subframe counters並在上界 reset。這固定了 phase/order，仍不替每個 command entry 的視覺語意命名。

`0x2b9a1` 的零延遲邊界也由同一控制流固定：caller 先呈現目前幀，之後才把
subframe 加一並與 descriptor `+6` 比較。因此 raw delay `0` 不是毀損或空幀，
而是和 delay `1` 一樣只呈現一個 native tick 後換幀。通用顯示排程可拒絕負數
或缺表，但不得拒絕固定 `FIGANI.DAT` 中的零值；重製端以一次呈現保存這個 ABI，
不改寫原始 descriptor。

Generic presentation 的 BG selector 亦已閉合為 raw dataflow：`0x2a6bd` 呼 `0x2b5e1(finalCount, finalTargetArray)`，後者**倒序**掃 target slot，對該 unit cell 呼 `0x12e38`；若 raw `0x1f183` gate 不通、或累積 selector 為零，才以 decoded control byte+2 取代 selector，最後才餵 `0x111ba("BG.DAT", selector)`。`fdicon.NativeCommandBackgroundSelector` 保留該 strict pure rule。command ID 的 generic branch 不可被說成直接選 BG resource；selector 的高階地形／場景語意仍不命名。

Command 0 專屬 entry `0x26152` 另由 IDA 9.4 直接指令閉合：
mode 0／1／2 與 6／7／8 皆不產生 handler-owned 幀；mode 3 將七個
有效 counter 以 `0,-2,...,-12` 錯開並回傳 28，mode 4／5 再依
`0x523E1` 旗標、`0x523E8` 水平 offset 與 `0x52404` 垂直 row offset，
將 FDOTHER #18 或 #20 的 raw frames 0..15 異步疊到 640-stride work buffer。
每個元素 counter==3 時播放 FDOTHER #82 sub1。因此正式 runtime 契約是
「先完整解碼所需 frame bank／palette／raw target與view、28次draw acknowledgement，
再發布 MP／HP／acted 交易與清理」；任一前置缺失時維持失敗即關閉。
完整原始位址、bytes 與資源 owner 見
[`fd2_command0_presentation_ida.txt`](../data/ida/fd2_command0_presentation_ida.txt)。

正式 command 0 場景 owner 不能只消費上述28張target效果。`0x2A6BD` 的
caller contract 另要求：以 actor格與 `sub_2B5E1` final-target fold取得 BG／TAI
selector並依actor raw `+6`交換；在同一base畫actor與first-target兩個原生狀態欄；
以actor raw `+7`載`FIGANI base+0` idle及`base+2` effect（header word0時fallback
至`base+1`），再以每個target raw `+7`載idle。actor phase固定先跑
`sub_29164(...,mode0,...)`九張雙角色前導，再由`sub_2B659`於actor-effect raw
`+4==1`發布MP、更新狀態欄、套FDOTHER #3 entry11、播放sound bank sub0與六次
command DAC pulse；target phase才進`sub_26152`的七次sub1／七段HP。

因此 runtime admission 必須先完整預建前導、actor phase、全部target phase、
目標間轉場與尾端。章節初始selector、`0x1F183` gate、FDOTHER #3遮罩／DAC、
`sub_2BA22`或尾端任一尚缺時一律零交易，不得把command24 mode1前導、固定BG或
target-only效果冒充完整場景。完整位址與推論等級仍以同一主證據檔為準。

敵方mode 11的`0x15311`在command ID `<10`且raw `[0x53AF9]==0`時同樣直接進
`0x2A6BD`。因此ID0不得在AI分支繞過上述完整場景、直接發布state-only傷害；正式
敵方ID0 owner重用同一個已驗證的command0 presenter，但保留敵方continuation與
死亡獎勵邊界，不執行玩家target-field／selection cleanup。`Raw53AF9`非零時
ID 0..9 改走`funcs_1541F[ID]`，ID 0..8 的簡略演出見「2026-12-07 敵方指令的簡略演出」，ID 9 在敵方指令
分派入口拒收。ID1–8雖也可能進
generic wrapper，但各自`funcs_2AC25` entry尚未具型別化，不得因ID0已接而共用
ID0專屬#18／#20 schedule。

ID1–8的entry現已由IDA線性位址重新固定為`0x262EF/0x26528/0x26795/
0x269D3/0x26BFD/0x26E39/0x272B8/0x274B0`。`0x523B9`表內raw dword少
`0x10000`，不可直接當線性位址；早期把ID5–8讀成`0x16xxx`並解讀其他函式的
結論全部撤回。八個entry各有不同mode回傳、channel/counter、offset table與
sample marker，typed schedule必須逐entry保存，不能共用ID0七元素排程。
完整校正與mode契約見
[`fd2_command1_8_entries_ida.txt`](../data/ida/fd2_command1_8_entries_ida.txt)。

可編輯資料契約使用一筆一entry的`NativeCommandIndexedEntrySchedule`，固定保存
command ID、IDA線性entry、mode0／3／6回傳值、初始化／實際繪製channel數、
會繪製的mode、raw side零值水平位移、offset/state table、是否消耗`0x4E893`
及直接sample marker。載入器必須綁定固定EXE雜湊、`0x523B9`表與
`0x2A6BD` mode順序，並要求ID1–8完整且不重複；未知marker可省略，但不可填入
推測值。此表只解除`DATA-READY`，renderer仍須逐entry驗證實際effect bank與
descriptor後才可提升`RUNTIME-E1`。

command 0..8 的 HP 動畫分段不可共用固定七段。原版 `0x525AF..0x525B7`
依序給出 `7,8,6,13,6,6,5,5,16`；`0x2AEC9..0x2AF2E` 只在 entry 的
mode5 回傳 1 且 `stage<=denominator` 時發布
`old-(old-new)*stage/denominator`。因此 typed numeric plan 必須保存
command-specific denominator；只做狀態交易時可直接發布最後一段，但正式
presenter 必須依 marker 逐段發布。command6 是 5 段 HP、12 張 target frame、
11 個 raw marker，後 6 個 marker 不可重複寫 HP。

command6 的 orbit 合成也採 typed layer：raw side 非零時 mode1/7 只畫
channel0..1、mode2/8 只畫 channel2..4；raw side 零時只有 mode2/8 畫全部
五個 channel。全部固定 effect frame4。前導從 radius0 開始，每輪
mode1→actor effect→mode2 後加6；尾段從 radius42 開始，每輪
mode7→actor effect／target idle→mode8，並在 mode8 後減6。先前依 call 位址
排序成 mode8→mode7 的說法已撤回；正式 typed plan 以迴圈 back-edge 為準。

多目標間的 `sub_2BA22` 固定產生九幀：目前目標以 `35×{1,2,3,4}` 依
actor raw `+6` 決定的正／負水平方向推出，再讓下一目標以
`35×{4,3,2,1,0}` 收回。每幀仍是 mode4→actor effect末幀→target idle
frame0→mode5。command6 不使用 command3/7 的 scanline page flip。正式 owner
必須為每對相鄰 final target 預建這九幀；不得直接瞬切下一目標。

正式 command6 owner 使用 `BuildNativeCommand6EffectSequence` 作原子 admission：
輸入必須一次提供每個 final target 的六份狀態欄 base（stage0..5）、全部 target
idle、每對 target 的 transition base、actor effect、#32/#33 effect 與前／尾 base。
只有完整產出 7 張前導、每目標12張、每對目標9張、7張尾段及每目標恰五個
HP stage，Game 才可發布 MP；任何晚期 target、idle delay、frame bounds 或 base
缺失都在零交易時失敗即關閉。

正式 Game owner 已按這份 admission 契約接到玩家確認與敵方 mode 11 的 ID6
continuation。它在建立工作前一次驗證 common `0x29164/0x2B659` 前導與施術者
階段、全部 final targets、#32/#33、#87 sub0..3、面板與 raw provenance；逐張
Draw acknowledgement 後才依原始 marker 發布一次 MP、每目標五段 HP，全部完成
後才發布 `Acted`、RNG 與玩家／敵方 continuation。任何執行中矛盾都回復施術者
MP／`Acted` 及所有目標 HP。此切片為 indexed `RUNTIME-E1`；#87 的四個子樣本
owner 已固定，但 mode5 在單幀內的多次 raw sample 呼叫目前以每張呈現畫格一次
播放近似，尚未宣稱逐呼叫混音、精確取樣率或一般玩家 `PLAYER-E2`。

ID1另以`NativeCommand1PresentationSchedule`保存`0x262EF`的兩組八槽
mode4→target→mode5合成：X=`[-59,-39,0,39,55,39,0,-39]`、
Y=`[-10,-24,-30,-24,-10,4,10,4]`、X anchor=`0x50`，raw side零值再加
`0x94`。mode3回傳31，所以正式target budget是31張，不是九張；八個counter
各自在遞增後等於9時產生numeric marker，依序落在step
`8,10,12,14,16,18,20,22`，恰好對應八段HP。counter等於5的八個step
`4,6,8,10,12,14,16,18`另直接播放sample1；step23..30仍須呈現，不可在最後
numeric marker後提前收尾。
資源#19/#21都必須是30-frame FIGANI，缺幀或格式不符即拒絕。
2026-08-24再勘誤：先前受不完整IDA函式邊界影響而撤回counter5 sample marker；
完整直接指令`0x26514..0x26523`證實`0x25A96(sound,1,1)`確實在ID1本地。
音效高階名稱與正式Game owner仍未閉合，因此此合成器目前只列`DATA-READY`，
不假裝成正式敵方`RUNTIME-E1`。

正式 Game owner 現已按修正後契約接入玩家確認與敵方 mode 11：一次預建 common
`0x29164/0x2B659`、每個 final target 的31張與八段狀態底圖、每對目標九張
`sub_2BA22` 轉場及四張 common LUT tail。#82 sub0在施術者MP marker播放，
sub1只在上述八個本地sample marker播放；逐 Draw acknowledgement 後才發布一次
MP、每目標八段HP，全部tail完成後才發布`Acted`、RNG與continuation。任一預建
缺件維持零交易，執行中矛盾則回復施術者MP／`Acted`與所有目標HP。此切片達
indexed `RUNTIME-E1`；尚缺正常未修改玩家／敵方同狀態逐幀、逐音訊
`PLAYER-E2`與#82取樣率的人耳確認。

ID2使用獨立`NativeCommand2PresentationSchedule`：raw side非零選FDOTHER #26，
零值選#27，兩者都必須是18-frame FIGANI；音訊容器固定#83且只保存直接
sample索引1／2／3。mode3寫state16；mode4只在非零side於`base+1-stride`畫
frame15；mode5在零side先於`base-1-stride`畫frame15，再一律於
`base+1-stride`畫state frame，遞增到17時完成。2026-08-23勘誤：
`0x52460/0x52490/0x5249C`是ID3資料，ID2完全不讀；typed entry不得為了滿足
schema填入這三張表。`0x2673F`現已閉合為單一frame/repeat helper：在caller
提供的原位destination畫`effect[state]`，依descriptor delay推進，不另算座標。
mode0清狀態並給29張front；mode3給12張target，frame16/17交替並在
step`0,2,4,6,8,10`產生六個HP／sample2 marker；九張boundary沿用同一狀態，
sample2落在`0,2,4,6,8`但numeric return不被caller消費；mode6播sample3、設
frame10並給10張tail。front mode2與tail mode8另在pre-draw frame7播sample1。
typed schedule必須保存front留下的repeat供tail延續；JSON舊`10 channels`只屬
schema placeholder，不得解讀成十個繪製通道。正式Game owner一次預建完整
phase，玩家與敵方共用相同continuation；MP、六段HP、`Acted`與RNG只在Draw
確認後發布，缺資產或執行錯誤整批回復，達indexed `RUNTIME-E1`。

ID4只開放已證實的敵方mode 11 owner。`0x1598A／0x15B77`可把ID4評為正分，
`0x15311→0x2A6BD→funcs_2AC25[4]`再消費`0x269D3`；尚無一般玩家producer，
玩家入口不得猜接。typed schedule保存六槽counter `0,-2..-10`、position0..5、
next-position6、`(rng%2)*7` phase、14-frame #22／#23效果、#85 sub0／sub1、
十個offset `30,50,70,40,80,100,70,30,60,90`及raw side零值+143。
front／target／tail預算固定2／12／8，counter遞增至3產生raw marker；每target只消費
前六個marker發布六段HP，九張boundary延續同一state。正式敵方owner必須先預建
所有phase並在Draw後發布，失敗回復MP／HP／`Acted`／RNG。正式實作已使用
`PlanNativeAICommandDamage`重現raw `+6` target-code轉換與目的格目標陣列，
不再錯用玩家confirmed-cursor admission；達indexed `RUNTIME-E1`。同畫格六槽sample1
目前合併為一次播放，只列混音近似。主證據為
[`fd2_command4_enemy_presentation_ida.txt`](../data/ida/fd2_command4_enemy_presentation_ida.txt)。

同一修正適用`0x15311→0x2A6BD`的敵方ID0..8正式owner：所有敵方damage
presenter現在都先走`PlanNativeAICommandDamage`，依raw `+6`轉換target code並從
actor已選目的格重建effect array；玩家路徑才保留`0x1CFF0` confirmed-cursor
admission。這是既有AI candidate證據的消費端訂正，不改寫各entry compositor。

ID5 使用獨立 `NativeCommand5PresentationSchedule` 與可複製狀態：六個 counter
初值為 `0,-2,-4,-6,-8,-10`，position 為 `0..5`，next-position 為6；mode0
逐通道消耗 `0x4E893()%2*6` 建立相位。raw side非零／零分別選FDOTHER #24／#25，
零值側另將 `0x524D0` 的十個水平 offset 全部加143。只有mode2／5／8畫
`phase+counter`，每張畫完才遞增；counter到7且stop未設時依共用next-position
循環位置並重新取相位。mode3只回傳12而不重設，故每個target、九張boundary及
下一target必須延續同一狀態；mode6先設stop再給八張tail。第一個target的raw
marker落在step `0,2,4,6,7,8,9,10,11`，只允許前六個發布HP stage1..6。

正式 compositor 的固定順序為：front／tail 的無圖層mode1／7→actor→target→
mode2／8 effect；target 是無圖層mode4→target→mode5 effect；boundary 是
無圖層mode4→actor末幀→位移target→mode5 effect。channel0／3在pre-increment
counter0時經兩個不同播放handle消費同一FDOTHER #86 sub1，三個draw mode皆適用；
common actor marker另用#86 sub0。資源必須為
12張可直接索引的FIGANI；其descriptor delay0合法，不可拿通用display scheduler
的正delay要求拒絕。typed planner、全批次預建器與indexed compositor現已由
玩家確認及敵方mode 11的正式Game owner消費，達`RUNTIME-E1`。

第5號另保留一項明示近似：原版handler phase／reseed、外層marker shake及damage
共用process-wide RNG並跨target交錯；現有數值計畫會先解析整批target。正式owner
目前owner使用局部視覺RNG以避免改變既有戰鬥數值，但不得發布為原版RNG parity，日後只有
同狀態動態證據顯示玩家可見矛盾時才重開這項排序。

第5號正式owner一次預建common前導／actor、1張front、每target 12張、每boundary
9張、8張handler tail與共同4張LUT tail；#86 sub0服務common actor，sub1服務
channel0／3的兩個handler播放handle。MP、六段HP、`Acted`及數值計畫的RNG都只在對應Draw確認後發布，
執行中矛盾回復actor MP／`Acted`與全部target HP。缺#24／#25、#86、BG／TAI、
FIGANI、面板、raw provenance或任一晚期base時維持零交易。

ID7 使用獨立 `NativeCommand7PresentationSchedule` 與可複製state。mode0初始化
四組counter `0,-3,-6,-9`和position `0..3`，但只有前三組進render loop；
next-position=4、stop=0、toggle=0。每次mode2／5／8先切換toggle，非零時只畫
`counter 0..4`的effect frame且不推進；零值時才在畫後處理sample、counter與
reset，因此每個state固定呈現兩張。counter增至2產生numeric marker，增至7且
stop未設時先把next-position加1後mod10，再指派position與清counter；mode3只回傳
32而不重設，mode6設stop後回傳16。

raw side非零／零分別選FDOTHER #37／#38，兩者都是5-frame FIGANI；零值側將
十個offset `30,-10,70,20,100,130,40,80,110,60`全加130。handler在toggle=0、
pre-increment counter1時，channel0／1經兩個播放handle消費同一#88 sub1；common
actor另用#88 sub0。兩張front後第一target的raw marker位於step
`1,7,13,15,21,27,29`，只准前五個發布HP stage1..5。typed planner及compositor
現已由正式Game owner消費：一次預建common前導／actor、兩張front、每target
32張、每boundary九張、16張handler tail及共同四張LUT tail；玩家確認與敵方
mode 11共用同一工作。MP、五段HP、`Acted`與數值計畫RNG只在對應Draw確認後
發布，執行中stage矛盾會回復actor MP／`Acted`及全部target HP，達
indexed `RUNTIME-E1`。原版外層numeric-marker shake尚未形成同狀態動態證據，
不猜接額外畫面亂數，也不宣稱`PLAYER-E2`。

ID3 使用獨立 `NativeCommand3PresentationSchedule` 與可複製state。舊「12個
RNG-rotated slots」已被固定範圍直接指令推翻：mode0確定性初始化12個counter
`0,-2,...,-22`、position `0..11`、next-position12、stop0、toggle0，沒有呼叫
`0x4E893`。mode0／3／6回傳2／40／20；mode6只設stop，mode2／5／8共用
toggle雙張及12槽推進，state跨target與九張boundary持續。

三張表固定為：`0x52460` signed X
`[30,0,70,40,130,70,-30,30,110,80,-10,30]`、`0x52490` vertical row
`[0,10,0,20,5,20,0,10,0,18,0,10]`、`0x5249C` frame base
`[22,0,0,0,0,0,11,0,22,0,0,0]`。raw side零值將全部X加20。
counter 0..10畫`frameBase[position]+counter`；toggle=0才推進，pre-counter0且
frame base非零播放#84 sub2，post-counter3且frame base為零播放#84 sub1，後者
不影響numeric marker本身。每target 40張的13個HP marker固定在step
`3,7,11,15,19,23,25,27,29,31,33,35,37`；step39是第14個raw marker，不重複
寫HP。使用#39／#43的33幀直接索引效果。typed planner／compositor現已保存
2張front、每target 40張、每boundary 9張、20張tail與持續state。正式Game
owner一次預建common前導／actor、完整handler及共同四張LUT tail；玩家確認與
敵方mode 11共用同一工作。#84 sub0服務common actor，sub1／sub2依entry條件
服務handler；MP、前13段HP、`Acted`與數值RNG只在對應Draw後發布，中途矛盾
整批回復，達indexed `RUNTIME-E1`。同一畫格若有多個同handle raw sample call，
現以一次播放呈現，不宣稱精確疊音或`PLAYER-E2`。主證據見
[`fd2_command3_presentation_ida.txt`](../data/ida/fd2_command3_presentation_ida.txt)。

ID6以`NativeCommand6PresentationSchedule`保存`0x26E39`直接指令契約：
mode0／3／6回傳7／12／7，五個runtime channel，raw dword table
`[10,8,3,0,0]`與byte table`[10,8,3,0,0]`。raw side零值只反轉前三個
dword、清前三個byte，並把base byte由30改為90。資源必須依side選#32/#33
且為10-frame FIGANI；#87 nested samples1／2／3都必須存在。mode0直接sample2、
mode6直接sample3、mode5分支使用sample1。mode1／2／7／8的浮點座標結果、
mode4／5完整per-side圖層與外層數值發布未完成typed compositor前，只列
`DATA-READY`，禁止採用已被原始指令否定的六槽／十項座標解釋。
浮點座標另固定為五個`channel*72°`：`0x3C885→fcos`、`0x3C898→fsin`，
X=`fistp(cos*radius+baseByte)`，Y=`fistp(sin*radius*1.2+30)`；角度轉換常數
保留原始single-precision `0x3C8EFA2D`，轉整數依__CHP向零截斷；直接指令與原版指標見[主契約#162](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)。mode2／8只在
本輪五點繪製後分別將radius加／減6。此純函式可供未來compositor使用，但不
自行發布global state。

ID6 target compositor使用可複製的`NativeCommand6TargetState`，初始counter為
`[0,-1,-2,-3,-4]`、secondary全零。每張先產生mode4 main layers，再畫target，
再產生mode5 main與secondary layers；非零side在mode4畫main channels0/1，
mode5畫main channels2/3/4；零side只在mode5畫全部main channels。負counter使用frame4，state1令secondary=5；mode5後
counter modulo5，任一變2只產生raw numeric marker，secondary在
`point+(-60,-20)`畫5..9後歸零。動畫長度由mode3回傳12固定，不可把第二張
marker誤作完成；初始target十二張的marker分布為第一張false、後十一張true。
首次mode3交換X2/X4、Y2←Y4、Y4←42；同次effect的target與九張boundary保持
counter／secondary與這組座標，下個target不重新初始化。compositor只接受十幀已驗證effect與完整
schedule，任一frame／座標越界整張拒絕；音效與數值發布仍不在此primitive。

BG asset boundary：`BG.DAT` 是 LLLLLL archive；generic compositor 的前三個已知 layer #0/#1/#2 都是 `{u16 width,u16 height, 0x4e63d four-mode RLE}` single-frame payload，實測各為 320×100。`fdother.DecodeArchiveSingleFrame` 明確解這種無 frame-directory 的 archive entry，player-archive regression 對三個 layer 解入 320×100 indexed surface。它不替 `0x2b5e1` 的其他 raw selector 命名，也不自動把 current PNG background 當 native layer schedule。

### UI-03 action chooser availability contract（E0 partial）

`0x18d8c` 先清四個 dword，按固定順序傳給 `0x173e7/0x177fc`：`[+0]` attack、`[+4]`
native command、`[+8]` item、`[+12]` wait。`0x173e7` 選第一個值為 0 的方向，`0x177fc`
只允許落在值為 0 的方向；因此這些值是 disabled flag（非可用 count）。具體 E0 precondition 為：

- attack：`0x1b83d(actor,0)` 必須在 runtime inventory 的八個 2-byte slots 找到 flag `0x40`
  且 ID `<0x80` 的 entry；其 item record `+0xb/+0xc` 傳入 `0x14818` 後仍須產生 target，否則 `+0=1`。
  `battle.NativeEquippedInventorySlot` 已保存此 raw predicate；有 constructor flags 時 overlay 不再以
  normalized `Equipped` 取代它，缺 provenance 仍保留 legacy fallback。
- native command：`0x1c269(actor,0)` 必須枚舉至少一個 raw command bit，且 raw `unit+0x27==0`；任一失敗皆寫 `+4=1`。
  command 22 已證實會寫入此 duration byte；其遊戲名稱與所有 producer 尚未閉合，故 remake 只以
  `NativeTransient[5]` 保存並 gate raw command，**不得再說它等於 legacy `Sealed`**。
  選定 command 的 MP availability 另由 `0x159fa` 驗證 record `+5 <= unit+0x44`；`battle.NativeCommandAvailable`
  只在 raw bit、完整 0..35 command record 與 MP gate 同時成立時回 true，未知 36..39 bits 與 malformed book
  fail-closed，不把 selector gate 誤當 action-direction 或 target geometry。
- item：`0x1b8a6(actor)` 計數八 slot 中 flag `0x80` 未設的 entries；零個即 `+8=1`。
  `battle.NativeInventoryAvailableCount` 已保存此 raw count，overlay 在 constructor flags 存在時不再用
  `len(Inventory)` 取代它；沒有八格 provenance 的 legacy JSON 才保留明確標記的 approximation。
- wait：wrapper 未寫 `+12`，故在這條 chooser path 永遠可選。

既有 normalized `Spells`／`Sealed` 只保留給缺 raw command mask 的舊 editable scenario 相容 UI；它不得作為
FD2 native action gate 的證據，也不得覆蓋 raw mask 已存在時的 `unit+0x27` gate。remake 的 confirm path 已同樣
拒絕非零 disabled word，避免「灰色 cell 仍可 Enter 執行」。攻擊 geometry 與 item selector/effect 仍未閉合，native
overlay 維持 partial。

同樣地，`0x1b6b7` 不是 effect calculator：它掃 native runtime roster，只對符合 `+5/+0x31/+0x40` 後處理條件的 record 複製三 bytes（source `+0x31`）到 caller buffer；`0x1cff0` 再把此 buffer 交給 `0x1aa1d`。後者因此是 post-resolution 的訊息／掉落／互動處理層，不能拿來推回 command 0 的原始傷害或 status writer。三個 byte 現已閉合為 `{kind:u8,payload:u16le}`：kind 0/1 是物品／金錢、kind 2 dispatch 全域事件表、kind 3 走呈現分支。建構來源只含 FDFIELD `b22` 與 `b23..b24`；`b25` 不在 runtime `+0x31..+0x33`，舊 24-bit payload 解析已撤回。

玩家 table 的 IDs0..12 numeric damage writer 已閉合到 `0x1c75e(target, commandID)→0x1c81f(target, amount)`：前者取
`record.u16[+0] * resist_raw[unit+0x20] / 10` 為 base；constructor `0x10f7f/0x11399` 直接把 source
class byte 寫入 `unit+0x20`，故這是 target class-ID-indexed table，而非未明角色欄位。這些 handler 先呼
`0x4e893`，以 shared `uint16 state % 100 < record[+2]` 做命中門檻；命中才呼叫後者。`0x1c81f`
再呼一次 `0x4e893`，算 `damage = floor(base*0.9) + floor((state%100)*base/1000)`，
將 target `unit+0x40` 減去 damage，並 clamp 至 0，直接證實 `+0x40=current HP`、`+0x42=max HP`。
IDA `word_51f96` 的 loaded-data file offset 正是既有 `0x51d96` 職業魔抗表：每 class 的 4-byte row
低 byte 是 `resist_raw`（法師=7 即 30% magic resistance）。因此這個乘數的 raw ABI 與玩法名稱都已閉合，
並以 `NativeCommandDamage` 的獨立 resolver 實作及 regression 固定；它不共用 legacy normalized magic
resolver。`remake/assets/data/native_command_resistances.json` 是同一 raw table 的可編輯 runtime copy；target
geometry、動畫及 post-resolution 仍未閉合，故 UI 不得把已知數值公式誤擴張成完整 native effect。

玩家 dispatch 的可達性已重新核對：`0x1cff0` 對 IDs0..8 直接呼叫 `0x2a6bd`，沒有經 table 內的
`0x21227/0x213b7` wrappers；但 `0x2a6bd` 不是純 renderer：它先經 `sub_2b659` 的 MP event，final-target loop
直接以 array slot 和 command ID 呼叫 `0x1c75e(targetSlot, commandID)`。因此 IDs0..8 與 ID9 direct path、及
IDs10..12 compositor tail 都已閉合為同一 numeric/MP/raw-completion contract；dispatch 分流不表示 state effect
缺失，也不表示 renderer 等同。

`State.ExecuteNativeCommandDamage` 嚴格支援 IDs0..12，以 raw record、兩階段 target、class multiplier/hit/HP
clamp 和 success-only raw completion writer 做 bounded engine slice。`ExecuteBoundNativeCommand0`／raw-grid ID0 target slice
只接此 state core；缺 flags、record、candidate 或 resistance row 均在 mutation 前拒絕。專用 renderer、SFX、
post-resolution、其他 ID UI 與 screenshot oracle 仍未完成。

2026-08-25 補齊 IDs10..12 的正式演出規格。typed schedule 必須保存 command ID、
可選的前導 `Native2189A{actorSlot,initialRadius,radiusStep}`（ID10無；ID11為
`15,10`；ID12為`30,16`）、前導 #80 selector2、三組 signed sampling triplet
`X={128,0,-128}`／`Y={128,0,128}`／`increment={131,128,125}`、四 surface循環、
60個 Draw-ack frame、delay10、#80 selector13 markers
`{0,6,12,18,24,30,36,42}`，以及共用 #5 命中／未命中結果佇列。正式 owner
必須先驗證 actor／target raw provenance、地圖view／HUD、pointer-grid來源、
FDOTHER #3 LUT0..9、#5 result descriptors、#80 selector2／13與所有 work/VGA
buffers；再完整預建 ID11／12 前導、三個 `sub_1F558` 等價 surface、60張主段及
22張結果。原版在 `sub_21548` 主段開始即扣 MP；重製只可在相應第一張主段完成
Draw後發布，target HP在60張主段結束及steady redraw後一次發布，結果hold完成才
標記 acted。任何晚期錯誤都要回復 MP、HP、acted、RNG及indexed buffers。此規格
只要求原版可見順序與資料契約；delay10的DOS wall-clock不追逐硬體逐週期一致。

同日敵方consumer補充：`0x15311..0x1548E` 對IDs10／11／12以
`funcs_1541F[eax*4]`分別進`0x21527／0x2185F／0x21A9E`，所以mode 11及其他
正常敵方command caller不得落回同步`ExecuteNativeCommandDamage`。正式敵方owner
重用上述完整預建與逐Draw交易，但完成回呼只銜接AI continuation、死亡獎勵、
朝向與成功動作邊界；不得執行玩家target-field／selection cleanup。首幀前缺任一
raw surface／LUT／sample／HUD／target provenance時，敵方MP／HP／RNG／Acted皆不變。

IDs13..16 是另一條已閉合的治療核心，不能併入上面的 damage route。其 jump-table handlers
`0x21AD9/0x21B99/0x2211C/0x22153` 各以 ID `13/14/15/16` 和各自的演出參數跳到共同
`0x21B18`；它在 generic target-confirm 後，以同一 final target array 呼叫專用 indexed 演出
`0x1C4CC/0x1C2DA`、再經 `0x1CA89(actor,id)` 扣 record `+5` MP。它逐 target 呼叫
`0x1C8ED(target,id)→0x1C916(target,record.u16+0)`：`+0x40` 增加
`floor(amount*9/10)+floor(rand()%100*amount/1000)`，上限 clamp 為 `+0x42`，並以
`0x1E0DB(...,0x69,target)` 顯示結果。這直接證實 IDs13..16 是 per-final-target HP restore（ID13 raw row 為
`dmg=70, +3=4, +4=0, mp=3, target=1`），但尚未把這個獨立 resolver、專用 renderer、SFX 或 UI 接入 remake；
在有對應 regression 前仍 fail-closed。

ID24 必須和上段嚴格分開。`funcs_1541f[24]` 雖然在 AI／自動執行的 `0x15311` 分派表中別名到
`0x22153`，使該表項把 **ID16** 傳入共同治療尾端；但玩家的 `0x1cff0` 明確將 `0x18` 直入
`0x2a6bd`，後者又以精確 ID24 分支至 `0x276ec`，完全不經 `funcs_1541f`。所以 table alias 不能當成
玩家 ID24 的效果或 MP ABI。玩家 `0x276ec` 的 state dataflow 已知：它選固定倍率 `15`，算
`trunc(actor.+0x48 * 15 / 10)`，逐 final target 扣 target `+0x4a` 後送入
`0x1c81f(target, amount)`；該共用 writer 再以其既有 90–99.9% RNG 路徑扣 `+0x40`、clamp 至零。
`0x276ec` 先經 `0x2b659`；該 event 對 ID24 在 actor effect frame raw `+4==1`
時以 `0x1ca89(actor,0x18)` 扣 record24 `+5` MP。target loop 會先暫存 total
delta並恢復 HP，但 `0x27c6d..0x27c89` 只有 ID28 使用分母8；ID24分母是1，
所以第一個 target effect raw `+4==1` 就發布完整 final delta，並非等份多段扣血。
default 轉職 selector32 的 resource98 提供一次 actor marker與一次 target marker，
header byte4=6 又經 `0x2bc9a` 選 FDOTHER #53 的 samples3／2。完整證據見
[`fd2_command24_presentation_ida.txt`](../data/ida/fd2_command24_presentation_ida.txt)。
AI alias 的設計意圖、完整 `0x29c90` 逐像素合成、精確 PCM 取樣率與 E2仍未關閉，
故不可冒充 ID16 heal 或借接 generic numeric／palette executor。

IDs17..19 是第三條 transient-modifier family，亦不能交給 damage/heal executor。ID17
`0x226EA→0x22721`、ID18 `0x2282F→0x22866`、ID19 `0x22960→0x22997` 都在 final target loop 中先拒絕
已設 flag 的 unit：17/18 在 `+0x22/+0x23` 為零時設 `rand()%4+2`，並分別對 `+0x48/+0x4a`
加 `__CHP(value*0.15+1)` 的 toward-zero increment；19 對 `+0x24` 同樣設 duration，並對 `+0x4c/+0x4e` 各加 15。
這與 `0x1b750` 對 `+0x48/+0x4a/+0x4c/+0x4e` 的 derived AP/DP/HIT/EV synthesis 相容，因而撤回先前把
這些 offsets 稱為 screen coordinates 的斷言。duration 的 tick/clear、玩家可見 status 名稱、專用演出與
remake state/UI 仍未閉合，不能據此補出 gameplay names。

這一族的 MP transaction 有一個不可泛化的細節：jump-table ID17 的 `0x226EA` 與 ID18 的
`0x2282F` 都直接呼叫 `0x1CA89(actor,0x12)`，而 raw records 17、18 的七個 bytes 都是
`00 00 00 04 02 05 01`。因此目前只可證實兩者在這個版本有相同 MP debit；不得從 wrapper index
推導「所有 handler 都把自身 command ID 傳給 `0x1CA89`」。ID19 則明確傳 `0x13`。這不改變其
modifier writer／duration 證據，但阻止錯誤泛化 command transaction ABI。

正式重製交易據此採原子發布契約：ID17 使用 record17 的 selector／target 欄位，但 MP debit
明確取 record18；ID18／19 分別取 record18／19。所有 final targets 必須先能投影成私有
`0x50`-byte runtime record，並在私有 buffer 完成 `ApplyNativeCommandModifier`；只有整批成功後，
才一併發布 `+0x22..+0x24`、`+0x48..+0x4e`、actor MP 與 acted。缺 record、target、raw target
provenance、16-bit derived word 或 MP 時均在 mutation 前失敗。此契約只關閉 state transaction
與敵方 mode 11 消費端；因專用 indexed renderer、status label、SFX 與玩家格狀確認仍無證據，
玩家 UI 不得據此開放 IDs17..19。

2026-08-22 的窄 IDA 補證已解除上句的 renderer gate，取代「沒有 renderer 證據」的舊狀態：
玩家 `0x1CFF0` 在 IDs17..19 的 target confirm 後先呼叫 `0x1D6C8(commandID)`；該函式播放
`0x25A96([0x53B13],0,1)`；2026-08-25 重核 `sub_1D4CB` 證實該 handle 由常數
`0x50` 載入，故為 `FDOTHER #80` selector0，而不是曾被 ch24 局部 writer 載入的 #88；然後固定四輪將 DAC palette
entry0 寫為三張36-byte tables 的 command RGB、等待 `0x17AA9(1)`、寫黑、再等待
`0x17AA9(1)`。三個 ID 的 raw six-bit RGB 均為 `(0x32,0x32,0x32)`。完整 table 已成為
`native_command_palette_flash.json`，正式玩家 owner 必須在 sample、baseline framebuffer、
黑色entry0、完整DAC、typed table與全部raw transaction provenance都通過後，才發布八個
Draw-ack phases；第八 phase 完成後才執行上述原子交易與range cleanup。AI `0x15311`直接進
effect table，不套用玩家 `0x1D6C8`。但`funcs_1541F` raw indices17／18／19已分別固定為
`0x226EA／0x2282F／0x22960`，三者仍會進`0x22721／0x22866／0x22997`內建的單段
effect／mask／numeric tail。正式敵方owner因此只省略palette前段：五組mask完成後發布
MP、marker／derived word與RNG，22張數字段及500 ms尾停後才發布`Acted`並續接AI。
status名稱／icon、DOS精確tick及同狀態逐音訊E2仍未知。

同一玩家 `0x1CFF0→0x1D6C8` dispatch 也涵蓋 command 20–22；它們不可因 effect
family 不同就略過共同 sample／palette owner。正式入口在演出前必須完整驗證 command
record、final targets、MP、RNG、target HP bounds、raw interval與所有呈現資產；驗證失敗時
不得播放 sample、發布 palette、扣 MP 或改 target。八個 Draw-ack phases 完成後，20／21
才走既有 `+0x25/+0x26` clear／record10 restore，22 才走 `+0x27` application；完成後共用
range／selection cleanup。三個 status 名稱與 expiry feedback 尚未知，玩家訊息只能描述 raw
offset／交易結果，不得冒稱原版狀態名稱。AI `0x15311` 仍直接進 effect table，不套用此玩家演出。

同一 dispatch 的第二段 `0x19..0x1B` 對應 command 25–27，也必須走相同
sample／palette owner。ID25 的已證實 writer 是 raw `unit+5 bit7` clear；這個 bit
不可再投影成 Go `Unit.Acted`。正式 preflight 必須要求 target 的
`NativeRecordByte5` provenance，交易只清 `0x80` 且不改 target `Acted`。IDs26／27
分別沿既有 application route 寫 `+0x25/+0x26`；三者均在八個 Draw-ack phases 後
才扣 MP／發布 target mutation。command23仍有獨立 relocation renderer生命週期，不能只因共用
palette owner就視為整條玩家演出已接。

IDs20..21 共享另一條「flag-present 才生效」route：`0x22A85/0x22BC6→0x22AA8→0x22AF6` 各以
command ID 20/21 扣 MP，對每個 final target 讀 `+0x25/+0x26`。該 byte 為零時只走失敗 display；非零時呼叫
`0x1C916(target,10)` 的既有 HP-restore writer、清零該 byte，並顯示結果。這證實 raw gate、clear 與
HP writer，但尚未命名兩個 status，亦未接 engine/UI。ID22 是不同的 `0x22BE1→0x22CDA→0x22D1B` route：final
target 的 `+0x27` 必為零、class `+0x20` 不得為 `0x19/0x1a`、且 `rand()%100<0x32`，才以
`0x1C81F(target,10)` 固定扣 10 HP、顯示 damage，並寫 `rand()%4+2` 至 `+0x27`。它須獨立追蹤，不能併稱為 cure
或依 raw offsets 猜測 status name。

這六個 transient bytes 的 decrement 已由 official IDA 釘死，但 gate 仍是 raw ABI：已重跑的 caller `0x1A4D1`、`0x1A55E`、`0x1A797` 分別傳入 selector 1/0/2；`0x1A866` 只接受 `record+6 == selector` 且 `(record+5 & 1)==0` 的 record；不可把它改寫成 `Camp/OnField/Alive` normalized 條件。通過 gate 後依序對 `unit+0x22..+0x27` 的每個非零 byte decrement。任何一個 byte 變零時才顯示 expiry feedback 並呼叫 `0x1B750(unit)` 重算 derived fields；因此 ID17/18 的 AP/DP 增幅會在自己的 duration 歸零後由重算移除，其他 flag 不可因為共用 sweep 就被誤認為同一 status。這是 phase-based timer ABI，不是每次 action 或 frame 的 timer。`sub_17FC0` 另已證實 `+0x22..+0x24` 以數字 color base `0x77` 表示，`+0x25..+0x27` 才各畫 FDOTHER #5 entries `0x37..0x39`；高階 status labels 仍未命名。

同一場景流程中的 `0x1A7BD`/`0x1A7F1` 不是 transient selector 語意本身：前者在 `[0x53AF9] != 0` 時以 `0x111BA(0x1A4D,0,0x40)` 建立 resource handle 並寫 `[0x53B0F]`，後者釋放該 handle。`0x1A4EB` 與 `0x1A58F` 都採「setup → unit scan → release」順序；因此 selector→campaign phase 仍不可由這兩個 resource helper 推導。

Remake 已以 `Unit.NativeTransient[6]` 及 optional `NativeRecordByte5/6` 保留這段 raw ABI，並提供 bounded offset access（只接受 `0x22..0x27`）及 `State.TickNativeTransientsRaw(selector)`；FDFIELD b0→runtime `+6` 的 parser/exporter provenance 也已補上，缺少 raw gates 時仍 fail-closed。它刻意不呼叫 normalized `TickStatus` 或 legacy shared `BuffTurns`。selector 1→0／2 的正式 owner、`0x1B750` equipment recompute、FDTXT 481..486 到期提示，以及 `sub_17FC0` 的顏色／圖示 status panel consumer 均已接為 `RUNTIME-E1`；剩餘限制是高階名稱、精確 tick／音訊與一般玩家 E2。

Selector caller audit（Docker Capstone）已補上 raw 值但不替它們命名：`0x1a4d1` 以 `push 1` 呼叫
`0x1a866`，`0x1a55e` 以 `push 0` 呼叫，`0x1a797` 以 `push 2` 呼叫；三者各自位於不同
redraw/phase caller，不能直接映射成 Go `Camp` 或玩家／敵方回合。`0x1a30b` 內部另有
`record+6 == 2` 的 sweep，與上述 direct callers 分開。故 runtime 仍只提供 raw selector API，
不把 `completeTurn` 或 normalized camp 自動綁到任一 selector。

ID23 走 `0x1CFF0` 的 command-`0x17` special selector，不能套 generic two-stage target contract。其 handler
`0x2218A` 以 record23 扣 MP，並呼叫 `0x22253` 兩次：依 C stack ABI，第一次將 selected unit 的 runtime
`+0/+1` 寫為 `0xff/0xff`（以原座標作離場 indexed 演出），第二次直接寫為 selector cursor globals
`0x51CF9/0x51CFD`（並作入場演出）。因此已證實它是無 path traversal 的直接 grid-coordinate relocation；
落點 selection/legality、camera choreography、renderer 與 remake UI 尚未閉合，不能把它泛化成普通 move 或 generic
target effect。

重製端 command23 正式生命週期（2026-08-22）必須保持這條可見且原子的順序：目的地確認後，先在
私有 raw records 驗證完整 relocation transaction，再執行共用 `0x1D6C8` 的 #80 selector0 與八個
Draw-ack 色盤階段；其完成回呼啟動第一次 `0x22253(target,0xff,0xff,currentX,currentY)`，離場完成後
再啟動第二次 `0x22253(target,destX,destY,destX,destY)`。只有第二段完整結束後，才發布 record23 MP
debit、raw action bit、item 保留及 action cleanup。destination cursor、terrain／occupancy gate 仍由既有 mode-6
owner 負責。缺 command book、raw records、FDOTHER #80、DAC、完整 indexed map bundle 或任一 `0x22253`
前置條件時，必須在第一個 sample／frame 前失敗；演出期間不得接受其他玩家輸入。呈現器若在中途發生
不可預期錯誤，必須把 target coordinates 與 indexed work/VGA 回復到目的地確認前快照，不可留下
`0xff/0xff` 的半完成狀態。這項 E1 契約還原已證實的 palette→disappear→appear→transaction ordering；三次聚焦見
[傳送的三次聚焦與道具傳送的前奏](#2026-12-08-傳送的三次聚焦與道具傳送的前奏)，道具傳送沒有 palette 前奏。不宣稱逐幀／逐音訊 E2。

IDs25..27 也已由 jump-table 閉合。ID25 `0x22C04` 以 record25 扣 MP，僅對 final target 已有
`record+5` bit `0x80` 已設的項目清該 bit，直接保留 raw clear writer（不命名 acted/action-complete）。ID26
`0x22CBF` 與 ID27 `0x22E41` 分別將 command ID 和 flag offset `+0x25/+0x26` 傳給與 ID22 同一
`0x22CDA→0x22D1B` application helper，所以同樣受 zero flag、class、`rand()%100<50` gate，成功固定扣 10 HP
並寫 2..5 duration。這使 ID20→`+0x25` clear 與 ID26→`+0x25` apply、ID21→`+0x26` clear 與 ID27→`+0x26`
apply 成為 direct code-pairs；UI/status indicator 的獨立驗證現由
[`fd2_status_panel_transient_indicators_ida.txt`](../data/ida/fd2_status_panel_transient_indicators_ida.txt)
固定，不再借用 command writer 推導。

`State.ExecuteNativeCommand25` 現是另一個 non-UI, fail-closed engine slice：它只接受完整 raw book/flags 的
generic two-stage target contract，完成 record25 MP debit 後，對 final targets 的 raw `+5` bit `0x80` 作精確 clear-if-set，
最後才套用 actor raw bit writer。`Unit.Acted` 只是目前 engine projection，不是 native semantic。target invalid、缺 flags 或 MP 不足都在 mutation 前拒絕；它不使用 normalized CastArea，
也未開 native grid/UI、renderer 或 message feedback。

`State.ExecuteNativeCommandApplication` 現對 IDs22/26/27 提供另一條 strict non-UI core：以各自 record 建 generic
two-stage final targets、扣各自 MP；每個 target 只在 raw `+0x27/+0x25/+0x26` 為零、class 不為 `0x19/0x1a`、
`rand()%100<50` 時固定扣 10 HP，並寫 `rand()%4+2` 到同一 raw byte。已有 duration/class gate 的 target 不會
mutation，但 handler 已成功時仍遵循原版 MP debit/actor raw completion writer；unknown ID、缺 raw data 或 invalid target 在
mutation 前拒絕。此 route 不映射 legacy Poisoned/Paralyzed fields，UI/renderer 仍 fail-closed。

指令25–27正式演出規格（2026-08-25）由
[`fd2_command25_27_player_ai_presentation_ida.txt`](../data/ida/fd2_command25_27_player_ai_presentation_ida.txt)
約束：玩家25–27先完成既有`0x1D6C8`八段色盤，敵方26／27不套玩家色盤；之後每個owner
都依各自raw row完成FDOTHER #6 effect、五組mask及最後snapshot。交易只能在mask的Draw
acknowledgement後原子發布；26／27再播放成功數字或失敗glyph的22張數字段與500 ms尾停，
才發布`Acted`並續接玩家／AI。25只為raw `+5 bit7`未設且在鏡頭內的targets建立failure queue；
若queue為空，原版不呼叫`sub_1DF58`，故直接在mask後完成，不可硬播空白數字段。任何晚期失敗
必須回復MP、HP、raw bytes、RNG、`Acted`及indexed work/VGA。敵方25沒有已證實正常AI
producer，維持失敗即關閉；不可因dispatch table存在就猜測接線。

`State.ExecuteNativeCommandClearRestore` 對 IDs20/21 亦已接 strict non-UI core：各自 record 只供 target/MP；
final target 的 raw `+0x25/+0x26` 非零時，才以 **record10** 的 raw damage 呼 `ApplyNativeCommandRestore`，再清同一
raw byte。restore 精確算 `amount*9/10 + rand()%100*amount/1000`、HP cap，並分開報告 rolled value 與實際
HP delta，避免把原版 display number 誤當 mutation。empty flag 不 restore，但 successful handler 仍 debit MP/complete
actor；不映射 legacy named status/UI。

`State.ExecuteNativeCommandHeal` 現對 IDs13..16 接 strict non-UI core：每個 ID 只使用自己的 raw record
完成 generic two-stage targets、MP debit、並以同 record `u16 damage` 走 `0x1C916` restore/cap；成功後才執行
actor raw completion writer。它與 ID20/21「借 record10」的 clear/restore route 明確分開，並不因共用 restore primitive 而推論
`0x1C4CC/0x1C2DA` 專用演出、SFX、message 或 UI 已完成。

### UI-03 native command family implementation matrix（E0/E1 status）

下表是 raw command table ID，不是 legacy `Spell.ID` 的別名。`engine` 只表示 strict non-UI state core；
沒有 UI/renderer evidence 的列不得由 command grid 開放。這個 matrix 是每次擴充 effect 時的 fail-closed gate。

| IDs | 原版已驗 dataflow | engine 狀態 | UI / renderer 狀態 |
|---|---|---|---|
| 0–8 | `0x2A6BD→2B659/1C75E`，two-stage final targets、MP event、numeric hit/HP | `ExecuteNativeCommandDamage` 與 command-specific staged plans | IDs0–3、5–8已有正式玩家／敵方indexed owner；ID4缺已證實正常玩家producer，不猜接；各ID仍缺同狀態E2 |
| 9 | 玩家 `1CFF0→1D6C8→214AD→1C4CC/1DF58`；敵方 gate `15311→2A6BD→275D6` | 玩家 `PlanNativeCommandDamage`；敵方 `PlanNativeAICommandDamageSingleTarget` 明確消費 mode11 producer target | 玩家 #80 selector0／14／15、八段色盤、27張#6與22張#5結果；敵方 raw-side-zero #44/#90、11/20/60/20/8 與20段HP均已接 `RUNTIME-E1`；兩方 owner 不共用，E2仍待 |
| 10–12 | wrappers→ID11／12 #80 selector2與`2189A`→`21548`三張取樣表／四surface×60張／selector13→`1CA89→1C75E` | `ExecuteNativeCommandDamage`；typed schedule、逐像素fixed-point compositor與正式玩家／敵方owner已接 | `RUNTIME-E1`：ID11／12前導、主段、結果佇列、MP／HP／RNG／acted交易與rollback均已接；敵方`0x15311→funcs_1541F`亦走同一逐Draw owner，不再同步發布；numeric 共用不代表演出共用，缺任一raw surface／LUT／sample仍失敗即關閉；同狀態逐幀／逐音訊E2待補 |
| 13–16 | `0x21AD9…0x22153→21EB1→21B18→1C8ED/1C916` | `BuildNativeCommandHealPresentationSchedule`＋玩家 `ExecuteNativeCommandHeal`／AI `ExecuteNativeAICommandHeal` | 玩家與敵方 mode 11 的 16 張 FDOTHER #3 LUT 前段已接；AI 依 raw selector 重建 target array；後段索引畫面／數字佇列與格狀確認 E2 未接 |
| 17–19 | 玩家`0x1CFF0→1D6C8→226EA/2282F/22960`；敵方`0x15311→1541F table→226EA/2282F/22960`；modifier writers與`+0x22..+0x24` duration已釘死 | 玩家／敵方皆以私有raw records原子發布target duration、derived words、MP與acted；ID17明確由record18扣MP。玩家先走#80 selector0＋八個DAC phases；敵方省略該玩家前段但仍走各wrapper內建的單段effect／mask／numeric tail | `RUNTIME-E1`：玩家grid／palette、敵方單段tail、倒數、到期提示及status color已接；到期HD與四語依61，正常玩家及音訊抽樣仍待，精確tick／逐音訊不作HD閘門 |
| 20–21 | `0x1CFF0→1D6C8→22A85/22BC6→22AF6`，#80 selector0＋八個DAC phases，clear `+0x25/+0x26` 並借 record10 restore | `ExecuteNativeCommandClearRestore`；完整preflight後才允許玩家演出與交易 | 玩家grid＋八phase palette／sample已接E1；status名稱、expiry UI、精確tick／逐音訊E2未接 |
| 22 | `0x1CFF0→1D6C8→22BE1→22D1B`，#80 selector0＋八個DAC phases，class/RNG gate、base10 經第二 RNG 實際9 HP、第三 RNG write `+0x27` | `ExecuteNativeCommandApplication`；完整preflight後才允許玩家演出與交易 | 玩家grid＋八phase palette／sample已接E1；status名稱、expiry UI、精確tick／逐音訊E2未接 |
| 23 | `0x1CFF0→1D6C8→2218A→22253×2` special relocation selector | first target→mode-6 destination cursor、八段palette、離場／入場兩次完整indexed presenter及延後raw transaction已接 | 玩家正式`RUNTIME-E1`；三次聚焦見[傳送](#2026-12-08-傳送的三次聚焦與道具傳送的前奏)；缺同狀態逐幀／逐音訊E2 |
| 24 | 玩家 `2A6BD→276EC→2B659/1CA89→1C81F`：`actor +48 * 15/10 - target +4a`；selector32 resource98、FDOTHER #53 samples3／2、damage denominator1；AI table 另別名 `22153`，不可混用 | `ExecuteNativeCommand24`＋正式marker交易 | indexed actor／target base、前導、轉場與SFX已達E1；精確時序／音訊與E2待接 |
| 28, 29, 31 | 同玩家 `276EC` derived-strike route，倍率分別20、12、18；28的target writer分母8且略過`29C90`，29／31分母1並保留逐target轉場 | `ExecuteNativeCommandDerivedStrike`；28已修正為單一可達impact marker發布roll的1/8，29／31補有獨立倍率回歸；`BuildNativeCommandDerivedStrikeSchedule`保存command-specific header／marker／audio／base／prelude／transition契約 | 29原生／HD分段owner及SFX已接，見61；28／31無已證實正常來源，維持原取得範圍；不得借用command24 resource98，集中正常玩家驗收依58 |

指令 29 的玩家演出採獨立、原子化的多目標契約。只有 actor 的原始
`BattleFig=34`、FIGANI resource104、FDOTHER #50 sample1／4、完整 raw command
record 與所有 final targets 的 indexed background／idle 資產都可用時，正式 owner
才可啟動。actor phase 只播放一次，並在 actor marker 只扣一次 MP；之後每個 final
target 都各自播放 20 張 `0x29C90` 轉場、從 idle frame0 重設自己的游標，並在該
target marker 發布對應 HP。所有 target 完成後才設定 `Acted` 並發放死亡獎勵。
任一目標的資產、marker 或狀態發布失敗時，必須回復 actor 的 MP／`Acted` 及所有
已發布 target 的 HP／raw `+5`，不得保留部分提交。這項契約只接玩家指令 29；敵方
caller 的演出 owner、指令 28 的不同 prelude／無轉場路徑，以及指令 31 的 actor
selector 尚未證實，仍維持失敗即關閉。

2026-08-23 的正常取得路徑窄稽核進一步固定：runtime command-mask OR writer
`0x1D79C`只有`0x1E292`升級流程的單一direct caller；該流程依raw `+7`解析growth
row `+10`的`learn_idx`，再掃六組level／command pair。固定command-learn表與32筆
player constructor defaults都不含ID28／31。因此目前只能把兩者列為「沒有已證實
的一般玩家取得來源」的強推論，不宣稱死碼；它們不阻擋remake交付，也不准用
selector18排除猜測補演出。若未修改玩家動態路徑出現兩者、發現另一個mask writer，
或取得同一actor的raw `+7`與command bit，才重開正式owner。完整證據見
[`fd2_command28_31_reachability_ida.txt`](../data/ida/fd2_command28_31_reachability_ida.txt)。
| 30 | `1CFF0→14818→115B6` 先確認 record+3 candidate；再以 saved cursor→confirmed cursor 進 `149F8`，`count=record+3-16`、X-first cardinal line、只收 enemy，最後 `2A6BD→276EC` default倍率18 | `ExecuteNativeCommand30`與`startNativeCommand30PresentationAtCursor`，保留顯式兩cursor規則 | 正式玩家選取、原生／HD分段打擊、音效49、F2與保存冷讀已達受控`RUNTIME-E1`；集中正常玩家／人工／平台驗收依58與61 |
| 25 | `0x1CFF0→1D6C8→22C04`，#80 selector0＋八個DAC phases後清raw target `+5 bit7` | `ExecuteNativeCommand25`要求raw +5 provenance，只清`0x80`而不混用`Acted` | 玩家grid＋palette／sample已接E1；原版feedback／逐音訊E2未接 |
| 26–27 | `0x1CFF0→1D6C8→22CBF/22E41→22D1B`，分別 write `+0x25/+0x26` | `ExecuteNativeCommandApplication`；完整preflight後才交易 | 玩家grid＋palette／sample已接E1；status名稱、expiry UI與逐音訊E2未接 |
| 32 | `2A6BD→27FC9→2111A→1C75E` numeric per-final-target；選單 MP gate已知但此 chain 未見 debit | `NativeCompoundCommandPlan(32)` 僅保存 raw callee 順序 | 未接 |
| 33 | `27FC9` 先清每 target `+25..+27`，再 `211A4(...,800)`；`211A4`固定以command13走`1C4CC→1C2DA→1C916→1E0DB→21190` | `NativeCompoundCommandPlan(33)`保存私有清除／回復交易；正式owner重用已證實的第13號raw descriptors／mask／digits，但不重播`21EB1` | 受限class19玩家`RUNTIME-E1`；E2待補 |
| 34 | `27FC9` 依序呼 `22721/22866/22997`；各段都有effect／mask／processed或skipped queue／22幀數字與尾停 | 私有三階段plan在各段mask邊界發布該段raw writer，取消時整批回復 | 受限class19玩家正式indexed owner達`RUNTIME-E1`；精確逐幀／逐音訊E2待補 |
| 35 | `27FC9` 依序以 IDs26/22/27 呼 `22D1B`；每段都自帶effect／mask／damage或skipped queue／22幀數字與尾停 | 私有三階段plan在各段mask邊界發布該段HP／marker／RNG，取消時整批回復 | 受限class19玩家正式indexed owner達`RUNTIME-E1`；精確逐幀／逐音訊E2待補 |

實作和測試必須以本表逐 ID 更新。不得因 record bytes、label 或 generic dispatch 可見，就把未知 ID 送進
legacy `CastArea` 或宣稱整個 native command menu 已完成。

AI boundary correction：在 `0x1598a` 的 command-score path，`0x14818` 目前只可稱為 target-candidate
builder；候選建立後才進 `0x15B77` 的 family-specific score branches。任何文件或 adapter 都不得把
target builder 直接命名成傷害／命中評分，也不得把 `unit+0x22..+0x27`
的 raw bytes 直接命名成 AP/DP/HIT/status。

Runtime bridge 勘誤：`0x1C269` 將 `unit+0x1A..+0x1E` 的 set-bit
索引原樣交給 `0x1598A`；後者直接以同一索引呼叫 `0x4E516`、`0x15B77`，
選中後 `0x15311` 也直接消費 `[0x53C2F]`。這條路徑沒有
`command-0x10`；該轉換只存在於 `0x1567E` item-command 路徑。
`battle.AIPlan.NativeScoredCommands` 因此保存通過 raw `+0x27`、command
mask、36-record 與 MP gates 的已知原始索引 `0..35`，不再錯誤排除
`0..15`。它仍不填 `SpellID`、不選 target、不評分，也不執行 effect；
缺少完整 `NativeCommandBook` 時回傳 nil。直接指令見
[`fd2_ai_command_index_disasm.txt`](../data/fd2_ai_command_index_disasm.txt)。

`battle.NativeAIScoringRecords` 是下一層 fail-closed input boundary：
以既有原始物品面板 record 為底，補入 native map presentation
`+0/+1/+3/+4`、activity `+5` 與 AI mode bytes `+34..+36`；完整 roster
任一筆缺 provenance 就不回傳部分結果。map0 真實匯出 roster regression
已固定第一筆 `(1,3)`、enemy code 0、mode byte 0 與 HP 28。這仍是 E0
快照，未授權 normalized planner 使用，也不能取代原版動態候選／畫面 trace。

其後的 `battle.NativeAIScoredCommandCandidateGroups` 已保存
`0x1598A` 的 exact geometry contract：command `+3` 是 destination
budget，經原版 movement-cost row 與 caller-owned grid flags 產生
row-major cells；每格再以 command `+4` 建 target field，套 selector
導向的 raw target code 與 record `+5/+6` predicates，並保持 roster
index order。沒有 targets 的 cell 不進 score。map0 assets 已以
identity 103 actor、command #0、row 0 與 ally `(23,14)` anchor 通過。
這一層仍不做 `0x15B77` score／tie-break，也不接 production AI。

`battle.BuildNativeAIPhaseDiagnosticPlan` 現將這段已證實、無副作用的資料流
接到三遍掃描規則：每筆合格的 raw `+6==0` 記錄必須由呼叫者明確提供移動
成本列與可選的 `0x1F183` 閘門，並依 `0x1D8BA` 原序先執行
`ScoreNativeAI1598A(unit,0)`、再執行 `ScoreNativeAI1567E(unit,0)`；兩個
最大分數分別轉成 signed dword 後，才交給
`fdother.PlanNativePhaseUnitScans` 的 `>=6` 門檻。缺少、重複或不合格單位
的輸入均失敗即關閉。回傳值只包含診斷結果與三遍掃描計畫，不會呼叫
`0x13A9F`、兩張回呼表或處理 `[0x53ECC]` 的逐單位提早離開，因此不得接入
正式 `NextAIPlan` 或宣稱敵方回合已重現。

map0 交叉夾具使用真實名冊、目標旗標、地形、命令表、物品列及移動成本列，
但會排除其他 selector-zero 單位，並替 index23 注入 command0 與已追蹤
item79。它固定得到命令遮罩分數96、物品命令分數8及門檻通過，屬修改狀態的
E0 組合驗證，不是一般玩家 map0 動態狀態。

`sync_native_map_renderer_inputs.py` 現從每張 FDFIELD 構成格 `+2` 同步
`native_composition_event_bytes`，與封存 `+3`、FDSHAP
`native_terrain_control` 一起受到原始封存檔雜湊及 33 圖尺寸檢查。先前把
這個 `+2` 陣列命名成完整 target flags 是錯誤斷言：`0x4DBFC` 載入後先
執行 `+2 &= 0x1F`，`0x145CD→0x14625/0x146A7` 才依 caller selector 與
執行期 roster 加上 `0x40/0x80`。地圖 JSON 只保存不可變來源；
重製 `State` 不再保存跨命令的執行期目標旗標（live target flags）。map19 真實資產現提供1600格
event bytes（7格非零）；unit55 的 identity92、遮罩
`[4,0,0,8,0]`、MP288 可直接通過兩個單位評分器，結果皆為零且不創造勝者。
這是未修改分數輸入的 E0 負向錨點，仍不是完整 phase callback 或玩家路徑。

IDs32..35 的 `0x27fc9` 是一個獨立 multi-effect presentation wrapper，不能因為各 helper 已在其他 command
family 出現就直接重用既有 executor。direct static trace 已見：32 進 `0x2111a→0x1c75e`；33 對每個 final target
`memset(+0x25, 0, 3)` 後傳固定 `0x320` 給 `0x211a4→0x1c916`；34 連續呼
`0x22721/0x22866/0x22997`；35 連續呼 `0x22d1b(actor,26,...,+0x25)`、
`0x22d1b(actor,22,...,+0x27)`、`0x22d1b(actor,27,...,+0x26)`。先前「wrapper／helper 未見
`0x1ca89`」的負向斷言已撤回：`0x27fc9` 在 `0x28189` 進共同 presentation/effect routine `0x2b659`，而
`0x2b738..0x2b753` 會在其**載入 FIGANI container header 的 `byte+4 == 1`**時呼
`0x1ca89(actor, commandID)`。這個 resource 選擇已對 player class-19 path 關閉：command-learn row 19 提供
IDs32..35；原始可達來源是 portrait/visual group 4..7 的 optional class-change 與 group20 的初始 class19，
故 `group*3+1` 分別取 FIGANI #13/#16/#19/#22/#61。原 archive header byte4 依序為 `2/2/2/5/5`，全不等於 1；
而 `0x27fc9` 唯一 caller 是 `0x2a6bd`，`0x2b659` 是這條 presentation path 中唯一的 `0x1ca89` call site。
因此可證實這些**玩家可達 class-19 路徑不經已知 MP debit sink**，即使 record `+5` 的 selector gate 仍要求
76/52/28/36 MP。這不是「所有 runtime entity 免費」或 transaction rollback 的結論；AI／未盤點 runtime unit
visual group、其他 MP writer 與其餘 compound transaction 仍未閉合；下段只對已證實
class19玩家來源開放ID32／33／34／35，其他路徑保持 fail-closed。

2026-08-25 補齊 `0x27FC9` 正式演出規格。typed schedule必須保存FDOTHER
effect `commandID+33`（#65..68）、sound `commandID+59`（#91..94）、actor右移
8張×20、effect frame0反向滑入9張×30、6-tick前停、main frames `1..count-1`
每張delay2，以及raw RGB table：32=`63/63/63`、33=`51/57/63`、
34=`53/0/0`、35=`53/58/9`。ID33／34先把effect frame0合成進steady base；
ID32／35在main frame1使用sound selector2，ID34 frame2與ID33 frame6使用
selector1。ID32／35另有11張最後兩frame交替尾段、偶數frame selector1及
palette delta `40-4*m`。共用段結束後必須重建indexed map並完成delta0..40、
delay6漸入，才依序進各ID已證實的command-specific tail；不可用現有state
executor跳過`0x2111A/0x211A4`或三段modifier/application畫面。正式owner在第一張
前必須完整預建共用段、tail資產與私有交易；缺任何實際消費的sample（ID33的
selector2原檔為空且不應誤要求）、effect、palette、actor／target base或raw
provenance都失敗即關閉。完整證據見
[`fd2_command32_35_presentation_ida.txt`](../data/ida/fd2_command32_35_presentation_ida.txt)。

The wrapper's only direct caller is `0x2a7ce`, entered from `0x2a6bd` when
the opaque command selector is `>=0x20`; it passes four caller-owned values
without a proven normalized type. Inside `0x27fc9`, resource setup and the
`0x29164`/`0x2b659` presentation chain precede the ID-specific raw operations,
then indexed redraw/present loops and resource cleanup run for all four IDs.
`battle.NativeCompoundCommandPlan` exposes only this verified order and raw
marker/amount bytes as editable data. `Callee==0` denotes ID33's three direct
byte clears, not a guessed helper. The plan does not execute, debit MP, choose
targets, or infer effect/status names.

指令34先形成一條受限的玩家狀態交易：只接受具完整raw class／selector provenance、
`NativeRecordClass==19`且`BattleFig`為已證實可達group 4／5／6／7／20的actor；record34
只作MP selector gate，不扣MP，因這五條固定資源路徑已證實全部繞過唯一已知
`0x1CA89` sink。正式交易以record34的兩階段final targets建立私有`0x50` records，
依`0x22721→0x22866→0x22997`順序連續套用17／18／19三個raw modifier，三段全部
成功後保存三個可分段發布且可整批回復的私有快照、保留MP。正式owner只可在
各段五組mask完成後發布該段`+0x22/+0x48`、`+0x23/+0x4A`或
`+0x24/+0x4C/+0x4E`與對應RNG；第三段數字段及尾停完成後才設定actor `Acted`。
缺class／selector／target raw provenance、MP gate、RNG或任一stage時零修改。這一段
只定義ID34的三段狀態契約；ID33／35契約見下段。ID32的正式演出擁有者已由
後文規格與實作取代此處早期限制；ID33／34／35皆已接正式owner，AI／其他
visual group與一般玩家E2仍失敗即關閉。

2026-08-25 補齊指令34三段專用尾段規格。共用段及0..40地圖漸入後，正式owner
依17→18→19逐段消費FDOTHER #6：`0xB7`起8張／sample6／mask`0x92`；
`0x7E`起12張／sample7且raw frame index4重播／mask`0x48`；`0x93`起11張／sample8且
raw frame index3、6重播／mask`0xD8`。這些index從0開始，不可減一。每段接#80 sample1、五組snapshot→mask與最後
snapshot，再依writer結果輸出bias`0x69`數字queue；marker已非零者改輸出固定
glyph `74/75/76/76`與position `2/8/12/17`。每段mask後發布該段raw＋RNG，
22張數字段及500 ms尾停後才開始下一段；第三段結束才發布`Acted`。正式`Game`
owner已消費#67／#93共用段、三列raw schedule、processed／skipped queue與三次Draw
發布邊界。任一資產、
raw provenance、發布邊界或Draw失敗均整批回復。主證據見
[`fd2_command34_tail_presentation_ida.txt`](../data/ida/fd2_command34_tail_presentation_ida.txt)。

指令33採用相同的窄玩家來源閘門，但保留自己的 raw 交易：只接受
`NativeRecordClass==19`與已證實可達的BattleFig 4／5／6／7／20；record33的52 MP
只作可用性門檻，這五條FIGANI資源路徑不經已知`0x1CA89`扣款點。正式交易先用
record33建立final targets，在私有`0x50` records逐筆清`+0x25..+0x27`，再依
`0x285DC..0x285ED`以固定`0x320`呼叫已具型別的`ApplyNativeRawHPRestoreList`。
所有目標、raw class／level／BattleFig、HP範圍與RNG均通過後，才一次發布HP、三個
raw bytes、RNG與`Acted`；任一失敗保持actor／targets零修改。score／EXP、AI、
其他BattleFig與高階狀態名仍失敗即關閉。主證據見
[`fd2_command33_transaction_ida.txt`](../data/ida/fd2_command33_transaction_ida.txt)。

2026-08-25 補齊指令33專用尾段規格。`0x211A4`在函式內硬編碼command
`0x0D`，所以正式owner在`0x27FC9`共用段及0..40地圖漸入後，只接第13號的
raw尾段：FDOTHER #6 `0x39..0x3F`七張（#80 sample12）、#80 sample1、五組
snapshot→raw mask `0xC0`切換、固定`0x320`回復、FDOTHER #5 bias `0x69`
結果queue、22張數字段及500 ms尾停。不得重播第13號的`0x21EB1`前置，也不得
在這五條已證實class19來源猜扣MP。mask切換最後一張完成繪製後才原子發布
HP、raw `+0x25..+0x27`與RNG；尾停後才發布`Acted`。首幀前須驗證#66、#92
selector1、#5／#6、#80 selector1／12、actor／target indexed base、palette、
panel與私有交易；任一缺件零修改。主證據見
[`fd2_command33_tail_presentation_ida.txt`](../data/ida/fd2_command33_tail_presentation_ida.txt)。

正式`nativeCommand33PresentationJob`現已依此規格接入玩家grid→confirm：所有
共用與專用畫面在首幀前建妥，#92 selector1位於effect frame6，#80 selector12／1
分別位於七張效果與mask切換入口；發布邊界、尾停完成、讀檔／節點切換取消及晚期
錯誤均由私有plan保護。非靜音原始資產端到端與完整Docker／Xvfb回歸已通過，故
提升為`RUNTIME-E1`；score／EXP、敵方owner、精確逐幀／逐音訊與E2仍未閉合。

指令35沿用同一個已證實的窄玩家來源閘門：只接受`NativeRecordClass==19`與
BattleFig 4／5／6／7／20；record35的36 MP只作可用性門檻，這五條FIGANI資源
路徑不經已知`0x1CA89`扣款點。正式交易只建立一次final target陣列與私有`0x50`
records，依原始順序呼叫三次`0x22D1B`：command26寫`+0x25`、command22寫
`+0x27`、command27寫`+0x26`。三段共用並依序推進同一RNG state；全部完成後才
保存三個可分段發布且可整批回復的私有快照。正式owner只可在各段五組mask完成後
發布該段HP、marker與RNG；第三段數字段及尾停完成後才發布actor `Acted`。缺class／BattleFig、target
raw provenance、MP gate、target geometry或任一stage時，actor與所有targets保持
零修改。ID35玩家正式indexed owner已由下段規格接通；score／EXP、AI、其他
BattleFig及高階狀態名稱仍失敗即關閉。
主證據見
[`fd2_command35_transaction_ida.txt`](../data/ida/fd2_command35_transaction_ida.txt)。

2026-08-25 補齊指令35三段專用尾段規格。`0x22D1B`每次都先執行
`0x1C4CC→0x1C2DA`，再以實際傷害走bias`0x5E`數字queue，或以`0x1E1DC`
輸出固定skipped queue。正式owner在共用段及地圖漸入後依26→22→27消費
FDOTHER #6：起點`0x8A／0xAA／0x9E`、幀數`9／13／12`、首幀sample`3／3／2`、
mask`0xC0／0x23／0xC0`；command22另在零起算frame index7重播sample3。
每段再播放sample1、五組snapshot→mask、22張數字段與500 ms尾停。正式`Game`
owner已消費#68／#94共用段、三列raw schedule、damage／skipped queue與三次Draw
發布邊界。每段mask後才發布該段HP／marker／RNG，第三段尾停後才發布`Acted`；
失敗或取消整批回復。
主證據見
[`fd2_command35_tail_presentation_ida.txt`](../data/ida/fd2_command35_tail_presentation_ida.txt)。

指令32同樣只開放已證實的class19玩家來源與BattleFig 4／5／6／7／20；record32
的76 MP只作可用性門檻。正式交易使用caller final-target geometry，並固定取
command32 raw row與每個target class的`word_51F96` multiplier；依target順序共用
同一RNG，未命中只推進一次，命中再推進第二次並套用`0x1C75E→0x1C81F`傷害公式。
所有target row、raw provenance、HP與resistance均先驗證，全部可解析後建立私有
交易；每筆HP只在對應數字段邊界發布，全部完成後才發布最終RNG與actor `Acted`；
中途失敗反向回復已發布HP。不寫`+0x25..+0x27`，也不在這五條已證實來源扣MP。

2026-08-25補證已閉合ID32 command-specific tail：`0x1C4CC`由三張33-byte表
取index32，固定使用FDOTHER #6 descriptors `0x40..0x49`共10張、第一張播放
#80 sample9、每張delay1；`0x1CAC7→0x1CB94`先建立descriptor `0x4A`與`0x4B`
兩個target替代snapshot，再做四組`0x4A→0x4B`切換、各等待90 ms，最後steady
redraw。之後才逐target呼`0x1C75E`，非零結果以bias `0x5E`寫數字queue，零值
走固定miss queue，最後由`0x1DF58`呈現22張與500 ms尾停。typed schedule必須
驗證FDOTHER #5/#6與sample9。正式owner現已把這段接在`0x27FC9`共用段之後：先
完整預建所有畫面，切換畫面完成繪製後才逐目標發布HP與最終RNG，22張結果及
500 ms尾停完成後才發布`Acted`；取消或晚期失敗會回復HP、RNG及indexed buffers。
score／EXP、AI、精確同狀態畫面／音訊及一般玩家E2仍失敗即關閉。
主證據見[`fd2_command32_transaction_ida.txt`](../data/ida/fd2_command32_transaction_ida.txt)
與[`fd2_command32_tail_presentation_ida.txt`](../data/ida/fd2_command32_tail_presentation_ida.txt)。

command 0 的 selector boundary 也已縮小：`0x1cff0` 對一般 record（非 command `0x17`／`0x1e` special
branch）先以 actor cell、`record[+3]`、`record[+6]` 呼叫 `0x14818`，把可選中心的 unit indices 寫進 caller
stack array；`0x115b6(mode=record[+6], count, array)` 作 cursor/confirm。confirm 成功後，它以**確認游標格**、
`record[+4]` 和同一 target code 再呼叫 `0x14818`，此第二個 candidate array/count 才傳入
`0x2a6bd(unit, commandID, count, array)`。這證實 command 0 的 selector 是 **per final-effect candidate**，
而非 legacy UI 的單格 `CastArea` contract。final array 本身不能單獨證明 numeric resolver；該部分已由後續
獨立的 `0x2a6bd→0x2b659/0x1c75e` direct dataflow closure建立。`0x14818` 的方向／形狀
與 target-code semantics 已有 raw closure：`dist<0x10` 經 native map/reach mask 決定可見格；`dist>=0x10`
使用十字線，半徑=`dist-0x10`（同 x 或同 y）。掃候選時必須在 grid geometry 內，並以 raw byte+5 active gate 及 target code 對 runtime
`unit+6` 做精確 predicate：`0: ==0`、`1: !=0`、`2: ==1`、`3: ==2`。constructor `0x10c50` 證實 `unit+6`
直接來自 FDFIELD `b0` camp（敵=0、友=1、己=2），故四個 code 分別是 enemy/non-enemy/ally/own；
`dist<0x10` 的 mask 已閉合為 `0x4e040→0x4e0dc/0x4e16e` 四方向
flood-fill：入口設定起點 budget=`dist`，遞迴器展開四鄰格，`0x4e16e`
對 grid flag bit `0x40` 阻擋；bit `0x80` 在正常扣除地形成本後把該格剩餘 budget 強制成零，使其成為可達終點，
不是零成本路徑。雖然 callee 支援 terrain-cost row，command selector 固定呼叫 `0x4e555(0)`，而
EXE `word_61646` row 0 的 20 bytes 全為 `1`；因此這條 native command contract 不套地形加權，而是避障的
cardinal range（無阻擋時才等於 Manhattan）。

`0x115b6` cursor-confirm gate is a separate contract from the `0x14818`
candidate list. Docker Capstone proves `0x14742` has exactly one caller,
`0x1175f`. For Enter/Space, raw target code 5 rejects before inspecting the
cell; FDFIELD selected-cell byte+3 equal to `0xff` also rejects before code4,
while code4 on a non-`0xff` cell accepts. Codes0..3 on a non-`0xff` cell call
`0x14742(cursorX,cursorY,radius,0,targetCode)`, where radius is `[0x51a83]`
decremented only when above one. The helper scans active raw records and
counts matching camps at strict Manhattan distance `< radius`; confirmation
accepts only when that count is nonzero. Code6 uses the already separate
relocation branch. `NativeCursorConfirmationAllowed` preserves these branch
orders and requires a complete raw roster. This direct reread also corrects
the old code2 predicate from `camp != 1` to `camp == 1`; tests assert target
identity rather than only list length.

`battle.NativeCommandTargetCells`／`NativeCommandTargets` 已把**一次** verified `0x14818` 呼叫做成獨立資料層：
caller 必須提供精確原版 grid flags，缺失或長度不符即 fail-closed；不重用現有 `map.json.cost`，並明確選定 first
selection stage (`actor,+3`) 或 confirmed effect stage (`cursor,+4`)。它覆蓋 four-way flood-fill、bit40/bit80、
cross branch 與四個 camp predicates。`NativeCommandEffectTargets` 進一步要求 confirmed unit 確在 first candidate
list，才以其 cell 與 `+4` 取 effect list，固定 generic two-stage contract；command cursor 的
highlight/confirm 已共用 selected raw command record，不再硬編 command 0 的 geometry；effect
renderer／legacy cast replacement 仍未開放。

候選 unit 的 active gate 也已按 raw provenance 收斂：當 roster 每筆都有 FDFIELD-derived byte+5 時，
`NativeCommandTargets`、`NativeAttackCandidates`、`NativeCommandEffectTargets` 與 command-30 cardinal
resolver 只採用 `byte+5 bit0 == 0`；不再以 HP 或 `OnField` 另造 alive predicate。舊 hand-built JSON／測試資料缺少
完整 raw roster 時才保留 normalized projection，明確標為 E1 compatibility boundary，不能宣稱 native state 已完全
materialize。

`battle.NativeAttackCandidates` 另保存 `0x14237` 的 caller-specific geometry：它先以 item-row
傳入的 raw `(a4=mode,a5=innerRadius)` 執行同一 `0x14818` grid pass，僅在 `mode<0x10` 時排除
Manhattan distance `< innerRadius` 的 marker cell；`mode>=0x10` 保留 native cross branch，不套
inner-radius。這個 adapter 不把 `+0x0b/+0x0c` 命名成 range min/max，也不宣稱已完成 item-row producer、LOS、UI
或 attack effect。

Provenance correction：`0x1088D` 以 `chapter*3` 呼叫 `0x111BA`，後者釋放
舊 `[0x53A51]`、依 FDFIELD.DAT offset table 配置精確資源大小並讀入可變
緩衝區。`0x4DBFC` 隨即逐格執行 tile high byte `&=3`、cell `+2 &=0x1F`
及 `+3=0xFF`。`0x4E040` 建立搜尋狀態、`0x4E0DC` 遞迴鄰格，而
`0x4E16E` 才是把 `+3` 當 remaining budget 並讀 live `+2` 的
`0x40/0x80` 消費端；這兩個高位元不是封存資料，而由
`0x145CD→0x14625/0x146A7` 依 roster 暫時寫入。`0x40` 阻擋進入，
`0x80` 在扣成本後把目的格 budget 強制歸零。

因此 `battle.Load` 只把完整 `native_composition_event_bytes` 載入
`State.NativeCompositionEventBytes`。`NativeCompositionBaseFlags` 保存
`0x4DBFC` 的 `&0x1F`，`NativeCommandRuntimeFlags` 保存已驗證的 roster
高位元 writer。合法 IDA Pro 9.4 再確認 `0x1598A`、`0x1567E`、
`0x1CFF0` 與 `0x1BBDC` 都在每次 `0x4E040/0x14818` 候選生命週期後呼叫
`0x4DBFC`，且它們不呼叫 `0x145CD`；因此 `State` 不得保存跨命令的執行期
切片（live slice）。正式命令每次從不可變事件位元組（event bytes）重建
低五位（low5）基底，缺來源時失敗即
關閉；只有 `0x145CD` 的直接呼叫者才可在自己的短生命週期加入 `0x40/0x80`。
上述函式邊界與交叉參照已由合法 IDA Pro 9.4 優先確認，再由 Capstone
逐指令交叉驗證；loader、配置器、constructor、writer 與 consumer 指令保存於
[`fd2_field_composition_lifecycle_disasm.txt`](../data/fd2_field_composition_lifecycle_disasm.txt)。
命令／AI 呼叫端（caller）的重設順序另保存於
[`fd2_ai_composition_flag_lifetime_disasm.txt`](../data/fd2_ai_composition_flag_lifetime_disasm.txt)。

### Native command MP transaction（E0 verified, UI unbound）

`0x21227`（generic command 0 route）在 candidate array 建立後、逐 target effect 前呼叫 `0x1CA89(actor, commandID)`；後者以
`0x4e516(commandID)` 取 record，讀 `byte+5`，直接從 runtime `unit+0x44` 扣除。可達性 gate 已在 selector
先比較 `currentMP >= record+5`，因此扣除不應在失敗 confirm 發生。`battle.SpendNativeCommandMP` 保留這個交易
contract：只接受 raw 0..255 cost，MP 不足／無 unit 一律不變更。它刻意不吃 normalized `Spell`，也尚未接 UI，直到
native candidate confirm、command 0 effect sequence 與原版 renderer 都能一起驗證。

### command 0 正式數值結果邊界（2026-08-22）

command 0 的「數值結果」與「原版 indexed 演出」必須分開計數。正式玩家路徑
`Game.confirm()` 只有在 `0x115B6` 對應的游標 gate 接受、完整 36 筆 command book、
composition baseline 與 class resistance table 都存在時，才可呼叫
`ExecuteBoundNativeCommand0`。成功交易必須一次完成 record 0 的 MP 扣除、
`0x1C75E→0x1C81F` 命中／傷害與目標 HP、actor acted、死亡獎勵、target field reset、
range mode 1 與 modal／selection 清理；任一前置缺失不得部分修改。這可由 Game 層
回歸提升為 `RUNTIME-E1 numeric`，但 `0x2A6BD→0x26152` compositor、sample、數字、
post-resolution 訊息及同狀態原版逐幀比較仍未接，因此不得把數值 E1 寫成
command 0 效果演出或完整 `PLAYER-E2`。

升級的 dynamic producer 現已閉合，但僅限資料層：native `0x1e292` 在 EXP 達門檻後增加 runtime
level，從 `unit+7` 所選 growth row 的 `learn_idx` 經 `0x4e4a2` 查 `0x626b3 + idx*12`，逐一比對最多六組
`(required_level, command_id)`；命中就呼叫 `0x1d79c` OR command bit，並顯示 FDTXT_000 #587「學會了！」。
`docs/data/exe_tables/command_learn.json` 已保存 20 張 raw table（`FF/FF` sentinel 不轉成假資料）。
growth-row 的**raw selector**是 direct ABI：`0x4e4d1(unit+7)=0x620a1+unit[+7]*11`，第 11 byte 就是
`learn_idx`。constructor `0x10d7f..0x10efc` 已閉合 FDFIELD roster `b1→unit+7`；這是 battle
FIGANI/DATO selector 的來源，並不使它和 map `unit+2` alias。remake `State.GainExp` 因此只在已注入這個
editable table 時，於剛達到的 level OR exact
command bit；`remake/assets/data/command_learn.json` 是 runtime copy，
`class_change_growth.json`則保留selector→`learn_idx`。`Game`在每個新battle state同時bind兩張表；缺
`HasBattleFig`、selector row或command row時不學習，且不再以`Portrait`直接索引command table。
selector32經row4在Lv4授予command24；optional selector50的row10不同，不可沿用。legacy standalone
`GainExp`與`Spells`都不補造結果。
升級的數值成長走同一個 raw selector：`0x1E2F8 movzx eax,[esi+7]` → `0x1E2FD call 0x4E4D1`。
`State.NativeGrowthRows` 由同一份 `class_change_growth.json` 載入（每欄 [下限, 上限)），
`NativeGrowthRowFor` 以 `BattleFig`（`+7`）選列；沒有 `+7` 的單位才退回舊名字表。
升級上限 `0x1E2E0..0x1E2F2`（`+7` 為 0x1E／0x1F 的機兵比 99，其餘比 40，相等就整段
返回、不收經驗）與每升一級後的歸零（30 級，或機兵 99 級）由 `gainExp` 執行；升級只加
MaxHP／MaxMP，目前 HP／MP 不變（`0x1E529`、`0x1B750`）。見
[110](110-death-effects-and-level-cap-20260911.md) §1。

### command 24 selector32 FIGANI演出契約（RUNTIME-E1 partial）

固定雜湊原版的`0x276EC`以actor raw `unit+7`取`selector*3+2`效果資源。正常
class-change selector32對應FIGANI資源98；它有15幀，header `(byte1=1, byte2=9,
byte4=6)`。frame4的raw `(1,3,2,0)`屬actor階段，繪製後發布MP並播放由byte4=6
映射的FDOTHER #53 sub3；frame10的raw `(1,2,2,0)`屬target階段，繪製後一次發布
完整傷害並播放sub2。command24分母為1，不能再稱為等分multi-hit。最後一幀後才發布
`Acted`。正式owner必須先驗證原始FIGANI、target idle、palette、panel、兩個sample、
single-target plan與selector32；任一缺漏時交易不得開始。

目前adapter以原始actor/effect與target idle indexed幀、原始delay及shake表執行，並接入
`0x29C90`兩段各10次的BG 0/1/2 viewport轉場。pure compositor接受caller預建的source／target
base；正式owner現以raw terrain control選actor／target BG，以`0x2B659`的
actor frame0..8、扣MP後source snapshot與重設後target idle建立indexed base，並以
`0x2A289→0x18C6D`原生狀態欄取代RGBA panel。尚未接的是`sub_29164`進入actor
phase前的九段figure fade，因此本切片只列
`RUNTIME-E1 partial`，不得宣稱逐幀原版一致；未修改原版的「轉職→Lv4學會→施放」一般玩家
連續E2仍是獨立驗收門檻。主證據見
[`fd2_command24_presentation_ida.txt`](../data/ida/fd2_command24_presentation_ida.txt)。

#### `0x2A289→0x18C6D` indexed戰鬥狀態欄契約

合法IDA 9.4已閉合狀態欄的完整窄consumer。位置只由runtime record raw `+6`
決定：零值在`(0,154)`，非零在`(171,4)`；raw chapter24且unit index17是強制
下方的直接例外。框為FDOTHER#5 LMI1 entry22的opaque 149×42 cell；HP／MP
bar使用raw cells23..30，兩／三位數使用frame entries31..52與93，姓名使用
FDTXT resource0的`record+8+1`及FDOTHER#4 16×16字模。姓名呼叫原點固定為
panel `+(5,4)`；`0x4EA2A` 的左下陰影可寫到 `x-1`，因此重製端暫存面必須保留
左側一像素，不可把暫存面的邊界誤當成姓名原點。所有座標、數值寬度、
bar公式與繪製順序以
[`fd2_battle_status_panel_ida.txt`](../data/ida/fd2_battle_status_panel_ida.txt)
為準。`battle.RenderNativeBattlePanel`現要求raw `+6/+8` provenance並在私有
320×200 indexed buffer完整成功後一次發布；缺panel、bar、digit、FDTXT、字模或
raw selector時保持目的地與command24 MP／HP／Acted不變。正式command24轉場的
actor／target base已消費此compositor，不再於20張indexed frame上疊兩塊RGBA panel；
仍不得由Camp、Name、Portrait或BattleFig猜測。普通全螢幕攻擊另可重用同一
bar／digit核心，接受caller已擁有的HP、MaxHP、MP、MaxMP、Lv與panel原點；這只
授權素材、公式及座標的E1消費，不把normalized陣營原點冒充raw `+6`，姓名仍由
已證實的FDOTHER#4橋處理。缺完整FDOTHER#5 cells／frames或palette時維持舊E1
畫面，不以程式色塊宣稱原版indexed parity。

#### command24 `0x29C90`背景轉場契約

`0x29C90`已由合法IDA 9.4補閉合為兩段各10次的640-stride viewport compositor，
不是籠統「十列BG動畫」。第一段依resource `0,2,1`循環，把目前VGA從右半滑出；
第二段依`2,1,0`循環，把預建的target BG／status／idle從左半滑入。兩段viewport
起點皆為`32*9..32*0`。command24在`0x52363`初值為0，故單一target的BG resource
必定來自target格raw FDSHAP control byte2，不可用Camp或normalized terrain猜測。
函式內沒有BIOS tick wait；remake逐Draw呈現只屬平台pacing adapter。完整原始定位、
表bytes與限制見
[`fd2_command24_background_transition_ida.txt`](../data/ida/fd2_command24_background_transition_ida.txt)。

command24的source snapshot另由`0x276EC→0x29164→0x2B659`直接資料流固定：
actor BG與扣MP後的indexed actor panel為base；raw `unit+6!=0`且mode=1時保留
actor TAI於`(164,157)`，最後只疊resource98 frame8。`0x2B659`對command24不畫
第四參數idle，也不走DAC pulse。正式owner必須在damage plan建立後用私有actor
record的`MPAfter`預建此snapshot，避免轉場仍顯示扣款前MP。同批的`0x29164`
九段figure fade已由下列caller-specific契約接入；兩者仍分開測試，避免轉場
source snapshot掩蓋前導畫面缺失。
`sub_29C90`後的`sub_2B9A1(targetIdle,0,...)`另明確清零兩個idle globals且不
繪圖；target tail必須從idle frame0／repeat0重新開始，不能沿用actor phase內
雖有遞增但對command24不可見的局部idle相位。

`0x29164`的command24專屬typed契約不得復用終局的透明TAI#3 helper。caller固定
傳入`(actorIndex,1,actorIdle,firstTargetIdle,work640,actorBase320,actorTAI)`；因
第二參數為1，兩支都忽略firstTargetIdle。raw `unit+6==0`在work右半複製base，
將actorIdle frame0由`-80`逐十像素滑到0並present右viewport；raw非零則在左半
讓actorTAI與actorIdle由`+80`滑到0，stage0後把TAI固定寫回actorBase。九張畫面
各自以原始FDOTHER#0 DAC基線做`0x11D40`的`48,42,...,0` subtraction；函式內
沒有delay，所以正式owner只宣稱Draw順序，不宣稱毫秒。所有九張indexed pixels
與palette須在開始前一次預建；缺raw side、base、idle、非零分支TAI或DAC時零發布、
零交易。正式battle presenter現已在effect frame0之前逐Draw消費全部九張，並
保持九張期間MP、HP與acted不變；因此本窄切片達`RUNTIME-E1`。精確DOS tick／
音訊、未修改原版逐幀palette比對及「轉職→Lv4學會→施放」E2仍是獨立門檻。

remake 的可編輯資料模型必須至少表達這些 raw facts，而非固定四個 ring action：

```json
{
  "unit_command_mask": [0, 0, 0, 0, 0],
  "commands": [
    {
      "id": 0,
      "mp_cost": 0,
      "native_record": { "raw_hex": "00000000000000" },
      "label": null,
      "target_contract": null,
      "enabled_when": []
    }
  ]
}
```

`unit_command_mask` 必須是固定五 bytes；初始 source 可只填前四 bytes，但 runtime mutation 不得截斷
第 5 byte。可見 command 的最小 gate 是「該 bit set 且 `current_mp >= mp_cost`」。`label` 已有可編輯、
逐 slot 的原始證據：`docs/data/command_labels.json` 保留 FDTXT_000 的 physical index
`0x1b9+command_id` 與 decoded text。它只表示 native renderer 讀到的文字；空字串或系統訊息 slot
不能被提升為可選戰技。`target_contract`、其他 `enabled_when` 在未有 E0 producer／effect evidence 時維持
`null`／空集合，renderer 必須顯示未解析或禁用狀態，不得將 ID 猜成 attack/spell/item。驗收 test 應涵蓋 bit 0、7、8、31、32、39
的展開順序、MP 邊界（cost-1/cost）與 unknown ID fail-closed；只有在 ID→label/render/effect trace 完整後，
才可淘汰現有 four-way ring approximation。

原版 selector `0x1d51d` 對這份展開 list 使用**每欄四列、欄數可變**的 grid：↑／↓在線性 index 上
-1/+1 並 wrap，←／右只在合法時 -4/+4；Enter／Space 在重新檢查 MP gate 後確認，Esc cancel。`0x1ceed`
renderer 已釘 x=`0x12+0x64*floor(index/4)`、y=`0x67+0x16*(index%4)`，並以 `0x1b9+command_id` 作
`[0x53a7d]` label index；該常駐 table 是 FDTXT_000，且 `0x1b9..0x1e0` 的 40 physical strings
已由 raw resource 逐筆匯出。故 UI state 至少要有 `selected_index`、`rows_per_column=4`、
`visible_command_ids` 與 `cancel_parent`，並以 command count 而非固定四個 action 計算邊界。這是
selector／label ABI，並不證明每個 ID 可達、圖示或 effect；那些欄位仍保持 fail-closed，直到
producer／effect call graph 補齊。

2026-07-27 補上狀態層的窄接線：command grid confirm 只有在 `NativeCommandTargets` 通過後，
才允許已具備 raw executor 的 IDs `0,13–16,20–22,24–29,31` 進入 target cursor；ID30 的
special cardinal cursor、未知 ID、缺少 raw flags/record/resistance 均維持 fail-closed。這些 executor
只保存已證實的 MP/HP/raw-byte mutation，不能因此推導 command 名稱，也不代表 indexed effect
renderer、SFX、動畫或完整 target visual 已完成。

## 5. Campaign / postbattle 設計

每個 battle node 必須明確指定：

```json
{
  "on_win": "post_chNN",
  "on_lose": "lose_chNN",
  "persistent": ["roster_cleanup", "reward", "flags"],
  "next": "town_or_shop_or_preparation_or_ending"
}
```

`postbattle` 是一級可編輯 node，不是 `battle.on_win` 的隱含 callback。允許 `battle→town/rest`、`battle→shop`、`battle→church`、`battle→preparation`、`battle→ending`，也允許連戰區間明確沒有 town/shop。每個 transition 都需有 handler offset／資產／攻略旁證的 evidence list；只有攻略證據時仍標 E3。

Persistent party 的 transaction 順序固定為：結算結果 → reward/drop → transient status cleanup → MaxHP/MaxMP／equipment recompute → roster save → branch flags → 下一個 node。任何中途資料缺失都停在錯誤畫面，不自動跳到下一戰。

`syncPartyFromBattle`／`applyPersistentStats` 現在會在 raw provenance 存在時保存 `NativeRecordByte5/6`，並以
byte5 bit0 決定戰後 HP refill；缺 raw 才退回舊的 `OnField/Alive` projection。這個 fallback 仍是 E1，不能當成
原版 `0x11506` byte-for-byte compatibility；LOADCH 完整 raw record materialization 後才可移除。

### 5.0.1 Handler predicate boundary（E0 slice）

可編輯 handler 的 `if` 不是自由表達式。每種 predicate 都必須對應已反組譯的 native helper，並在 runtime 缺資料時 fail-closed。現有 `any_unit_inactive` 是 remake 對「指定 caller 讀取 runtime `record+5 & 1`」的投影名稱，不是宣稱全域生命欄位；`roster_has(char_id)` 對應 `0x33499` 對永久我方名冊 `[0x53bf7]` 的 `record[+8]` 掃描，`char_id` 僅限原版永久玩家 `0..31`，不得改以暫時出戰隊伍、portrait、NPC 或 story actor 推論。

目前 `cmd/fd2` 的 `any_unit_inactive` 在整個 runtime roster 都具 `HasNativeRecordByte5` 時已 strict 使用 raw predicate；只有舊／混合 authored JSON 缺 raw 時才使用 `OnField/Alive` 相容 projection，這是明確的 E1 gap，不是 native parity。constructor、已知 damage/death writer、revive writer、`deactivate_unit` 與 FDFIELD `+6` source 已同步 raw provenance；仍要補 zero-HP 初始 record 與所有 LOADCH 分支，並讓 strict binding 缺 raw 時 fail-closed。

Rust 沿用相同條件語意。選出的分支插入當前劇情節點的執行佇列，後續共用劇情保留一次。第 2 章戰後以指定平民格位的 +5 旗標決定對白，獎勵分支依名冊順序交給第一名物品欄可收的我方角色。

ch14 pre-handler (`0x334d9`) 是已閉合的動態文字例：`0x33499(12)` 的回傳經 `xor al,1; mul 3` 得到 FDTXT_015 base index。因此有 char_id 12 時依序播放 index `0/1/2`，否則 `3/4/5`；中間仍依原順序 pan `(24,17)`、呼叫 acting 48、最後 focus slot 0。資料以 `handlers/ch14_pre.json` 的兩個結構化 `if roster_has` 與 address-keyed binding 表達，保留六個原始 dialog call-site，避免在 runtime 猜 EBX/EAX。

`layout_units` 是另一個必須 address-keyed 的 handler primitive。Official IDA 9.4 定義 `0x233c6..0x2345b`，並確認它被 15 個不同 post-handler caller 共用；其 call-site supplies X/Y byte arrays、slot range、pose source、optional special-slot placement，以及 focus/camera inputs。每個可播放 binding 必須保存完整 materialized `(slot,x,y,pose)` 與 camera 值；不得把任一 caller 的 table 位址、長度或 special-slot rule 泛化給其他關。缺少任一欄位的 layout 保持 compile issue／runtime fail-closed。

玩家第 8 戰的 raw ch07 post 是這項契約的完整 E1 切片。IDA Pro 9.4 與
Docker Capstone 共同固定 `0x234BB..0x235BC`：入口 runtime 不是舊情境所列的
groups 0／1／8／9／10，而是十名 party 後只附加 group 0 的十九筆 records，
因此最小 frontier 為 29，slot 28 才能保持 raw `+8==5`。event27 在回合 2..7
逐組附加兩筆，故戰後只接受 `29,31,33,35,37,39,41`。處理器依位址綁定
slots 0..9 與 slot 28 的佈位、ACTING 33／34、FDTXT_008 index 3／4，最後
執行 `JOIN5→sync_party→chapter 8` 並進 `town_ch09`。`0x23599` 的
`0x11D40(0,255,64)` 會把全部六位元 DAC 分量夾為 0，呼叫者再
`memset(0xA0000,0,0xFA00)`；因此只有這個 exact call site 可降低為完整黑色
覆蓋，其他 `0x11D40` 使用仍失敗即關閉。原始位址、資料表與限制見
[`fd2_ch07_post_ida.txt`](../data/ida/fd2_ch07_post_ida.txt)。尚缺未修改 DOSBox
一般玩家同狀態比較，不能提升為 E2 或逐像素一致。

玩家第 10 戰的 raw ch09 post 是另一個完整 E1 垂直切片。IDA Pro 9.4 主判讀與
Docker Capstone 覆核固定 `sub_235F9`（`0x235F9..0x23790`）：先執行
`0x1F882` 的 delta 0→63 共64次六位元 DAC 淡出，再由 `0x13536` 對全部
runtime records 執行 raw `+5 &= 0x7F`。後續不經 helper 的
`0x2362D..0x236E2` 直接寫入已轉成 address-keyed `direct_record_patch`：只改
slots 0..10 的 `+0/+1/+3`、slots 50／51 的 `+0/+1/+0x26`、slot52 與 slot5
的 `+5`，以及 camera／cursor／visible cursor；未列欄位保持不變。原始 offset
不從單一清零寫入提升為 gameplay 名稱，執行期也會在任何值域、provenance 或
frontier 錯誤時於寫入前原子拒絕。

第10戰戰前固定 group0 四十二筆，回合5的 event32 再 append group1 八筆；永久
隊伍是否包含凱麗 id12 使戰後 runtime frontier 成為60或61。這兩個數量由可編輯
roster producer 與回歸交叉支持，仍標強推論，不冒充未修改 DOSBox E2。
`0x236EE` 重繪後，`0x1F525` 依 delta 64→0 共65次恢復原始 DAC，接著播放
FDTXT_010 index4、ACTING37、index5，執行 sync、JOIN11、JOIN6、chapter10，
最後保留正式 `town_ch11`，不直接跳下一戰。`syncPartyFromBattle` 現在會在 typed
identity 尚未物化時讀 raw `+8`，並把該 identity 保存到 persistent snapshot，
避免 JOIN 後的原始身分被 legacy `Fig` 覆寫。完整非破壞性位址證據見
[`fd2_ch09_post_ida.txt`](../data/ida/fd2_ch09_post_ida.txt)；尚缺一般玩家同狀態
DOSBox 逐幀比較，因此不能宣稱 E2 或原版時序一致。

`0x24618..0x24754` is a separate map-transition compositor, not an actor `acting` decoder. Its callers include post-handler functions `0x33af1`/`0x33c9d`; it renders a 13×8 terrain region to an offscreen buffer, performs exactly nine strip-composite passes with a caller-supplied progression, then performs palette updates from 0 through 62 in steps of 2 (4 ms each). Its first two arguments feed tile geometry (`arg1*24+12`, `arg2*24+16`); the third starts a radial radius and the fourth increments that radius per pass. `0x22046` supplies a fixed scale of 16 to its two `0x219ad` radial LUT passes and derives its final rectangular radius as `trunc(radius*1.6)`. Its remaining constants are a pass row range `[start_y,end_y)=[0,192)`, not a source coordinate or blit width; the editable fields retain those names. A playable binding must either supply a verified transition adapter or fail closed—never lower it to `act`, `pan`, or an arbitrary fade.
The `0x22046` inner order is executable as a raw primitive: `fdother.BuildNativeIndexedTransitionPass` preserves its scale-16, second-radial start row, and final-rectangle `a2` alias; `fdother.ApplyIndexedTransitionPass` validates both radial specs and the final centered rectangle before applying the first LUT remap, requiring the caller-owned `0x127a9` redraw callback, then applying the second remap and rectangle LUT. `indexedmap.BuildNativeTerrainCells` materializes the exporter’s raw FDFIELD tile/high-byte arrays, and `indexedmap.ComposeNativeTransitionFrame` supplies the verified terrain→unit/foreground→pass→312×192 viewport composition with atomic work/VGA commit when all raw banks and controls are supplied. `loadNativeMapAssets` requires FDOTHER#3 LUT entries 1..9 and the exact 768-byte FDOTHER#0 six-bit DAC before exposing the all-or-nothing native map bundle. `fdother.BuildNativeIndexedTransitionSchedule` preserves the outer nine-pass FDOTHER#3 LUT index order `9..1`, caller radius progression, 5ms pass delay, 500ms tail hold, and `0x11df2` palette deltas `0..62` step 2 at 4ms; `NativeIndexedTransitionLUT` resolves those raw indices only against the 256-byte bank entries. Docker Capstone recheck of `0x11df2` ([saved disassembly](../data/fd2_11df2_palette_disasm.txt)) proves that every RGB component is reread from immutable `[0x53a65]`, then receives delta and an upper clamp at 63 before DAC output. These steps are baseline-derived range writes, not cumulative additions to the current DAC.

`cmd/fd2` now owns the playable adapter for this contract. Beat start preflights the complete field, tile-aligned camera, raw actor provenance, selector cache, LUTs, buffers and DAC before publishing a job; rejection leaves the existing map buffers unchanged. Each of the nine indexed presents must receive a real `Draw` acknowledgement, the 500ms tail is 30 update ticks, and each of the 32 cumulative DAC mutations must likewise be drawn before continuation. This preserves every native visual state and prevents a fast update loop from collapsing to the last frame. Because Ebiten's 60Hz host presentation cannot display distinct 5ms/4ms native writes at their original wall-clock cadence, the adapter deliberately uses one host present as the minimum duration and does **not** claim DOS timing parity. Raw ch28 post now consumes this adapter through the formal campaign binding and reaches `preparation_ch30`; this is `RUNTIME-E1`, not DOS timing parity or `PLAYER-E2`. The separate `0x2BCE5` terminal owner remains an ending-path question, not a blocker for this postbattle node.

Native battle-local event state is a separate editable boundary. `[0x53ad5]` points to a 32-byte table, but an index must not be named from a single reader. Entry 12 is set only on the successful `0x356bc` path after item `0xd0` is consumed; that path also runs its presentation, spawns FDFIELD group 1, JOINs char 31, and displays FDTXT #4. ch25 post later reads entry 12 to select its FDTXT base (`+5` or `+8`). Earlier official IDA analysis found only generic indirect dispatcher xrefs and therefore withheld a map-local binding; direct FDFIELD evidence now supersedes that limitation: map25 field slot2 maps selector1 at `(1,46)` to event61/`0x356b7`. The editable rule preserves item D0, entry12, spawn1, JOIN31 and text indices 2/3/4. Its presentation is typed as `FDOTHER.DAT` resource 45, 59 frames, destination offset 48356 in a 320-byte stride surface, transparent mode -1 and two native delay ticks per frame. FDTXT_026 strings 2 and 3 are portrait-less visible messages rather than zero-utterance controls, so the resource has 63 displayed utterances and count-aligns exactly with `ch26.json`; event61 string2/3/4 map to scene0 line10、scene0 line11、scene1 lines0–9. Chapter 26 now uses runtime append construction with only group0 initially materialized, keeping group1/char31 pending until this event. The battle core now separates planning from commit: planning verifies selector1, exact editable rule, native eight-cell inventory projection, entry12 and the pending group1/char31 identity without mutation; commit is rejected until exactly 59 frames were reported, then revalidates D0 before native compact removal, sets entry12, appends group1 and returns char31 to the campaign owner. This core boundary was the prerequisite for the runtime owner described below; it must not be substituted with a treasure or generic party predicate.

2026-07-29 執行期接線進一步縮小此邊界。直接呼叫證實 selector1 位於 AI 分派器 `0x13E77`，以及玩家 `0x18AEF/0x18B0C/0x18B66` 三個 action handler 成功返回臂；它不是 selector0 的向左格提交點。重製端以 `finishSuccessfulUnitAction` 作為唯一成功閘門，待命、攻擊、一般法術、原始指令、三種已閉合物品交易及 AI 都在實際 mutation 成功後才進 event61。攻擊與攻擊型法術把閘門保存於全螢幕演出的 `after`，直到演出結束才執行；目標不合法、取消及 executor 錯誤均不會抵達閘門。缺 D0 只排入可編輯 FDTXT2；成功臂先排 FDTXT3，合成目前 320×200 索引地圖，以每次呈現兩個 BIOS tick 累積貼上 FDOTHER#45 全 59 幀，再提交 D0／entry12／group1、持久化 JOIN31，最後排入 FDTXT4 十句。

同日的控制流勘誤補上正式 map25 runtime 來源。`0x10010` 不是一般章節進場函式，而是從 FD2.SAV plaintext `0x30c3` current-runtime header 恢復目前戰鬥；新遊戲與四槽讀檔的 pre-handler 從 `0x25ebb` 返回 0 後，main `0x25dce` 直接呼叫 `0x117e7`。ch25 pre-handler 已明示 `PAN(9,39)→FOCUS_UNIT(0)`，而 ch26 party slot0 的部署格是 `(15,46)`，因此戰鬥初始 native view 為 camera `(9,39)`、absolute cursor `(15,46)`、visible cursor `(6,7)`。玩家沿已閉合的原版 cursor state machine 移至 event61 `(1,46)`，會確定得到 camera `(0,39)`、visible cursor `(1,7)`；HUD anchor 因 row>5 且 column<3 寫成 `0xf2`。gate A 是 `0x173BA` 可切換且由 slot metadata/current-runtime header 保存的 raw 設定；現行 remake 尚無該選項，正式可達預設為1。`battle_ch26` 現已資料化此 pre-handler 最終狀態，真實資產 Docker regression 不再注入測試 view/HUD。這關閉 production E1 路徑，但未提供同 roster/event/tick 的 DOSBox 像素比較，仍不是 E2。selector1 的其他玩家動作與 AI 接線狀態，以前一段較晚的成功閘門勘誤為準。

The same failure exposed a repository-wide renderer-input omission: only map0 had `native_tile_blit_modes` and `native_terrain_control`; map1–32 silently loaded neither. The synchronized source is now explicit and reproducible. `tools/sync_native_map_renderer_inputs.py` verifies the immutable FDFIELD.DAT and FDSHAP.DAT against `fd2-reference-files.json`, then derives composition entry byte+3 and the map's terrain/control resource without rewriting unrelated editable fields. All 33 maps pass exact dimension, cell-count, tile-bound and control alignment checks. This raises the tactical map data boundary to E0 for all maps, but does not supply dynamic camera/cursor/HUD globals or prove any post-ch01 visual comparison.

`battle.ApplyNativeFieldModeEvent` 已提供 event59/60 的原始 mode-range
執行器：先驗證 selector、trigger byte6 provenance、完整目標範圍與每筆
byte34 provenance，全部成立後才原子式保留高四位並寫低四位 0。
合法 IDA 9.4 固定 `0x13488→0x1300D→0x13A44`：path byte1 的七拍
格步驟提交 runtime `x-1` 後才呼叫 selector0；`0x12E38` 以
`x + mapWidth*y` 交叉確認座標順序。`0x13175` 在每一格提交後都呼叫 selector0
（第七章 r2 收據：向上踏入也觸發），事件 id 記進 `[0x51A8F]`，行動收尾 `0x1198A`
才分派；`stepBattleWalk` 只記不派（`noteNativeFieldEventStep`），
`finishSuccessfulUnitAction` 才執行 event59/60/26（§第七章章工作單元）。執行器仍拒絕
event61；後者只由上述 action handler 成功返回後的 selector1 共用閘門擁有。

Inventory gates are distinct from item-consuming event commands. Native `0x24b14(item)` scans only runtime slots `0..15` through `0x31860` and returns found/not-found; it neither filters camp/activity nor removes an item. In ch26 post, `0x24b14(0x64)` selects the sky-key success arm; that arm contains no `0x1b8e7` call and only later performs sync/chapter increment/persistent cleanup. The missing arm is a separate ending presentation path. Therefore an editable `inventory_gate` must preserve item `0x64`; it may not be lowered to a recipe, reward, or consume action.

`0x25052(start,delay_ms)` is an independently editable palette-ramp primitive: it emits inclusive descending `0x11df2(0,255,start..0)` baseline-derived updates, waiting after each update. The ch26 success arm calls `(5,80)`, `(4,80)`, `(3,80)`, then `(2,80)`, `(2,80)`, `(2,80)` interleaved with native waits. This is not a black fade and must preserve every delta including zero; compiler input is restricted to immediate `start∈[0,63]` and non-negative delay.

`0x1f882` 是獨立的原生 palette 淡出，不是 timing／vsync helper：它以
`ebx=0` 起始，對 delta 0..63（含兩端）各呼叫一次
`0x11d40(0,255,ebx)`，每次等待2ms。`0x1f525` 則由64遞減到0，共65次相同
baseline-minus-delta 寫入。handler compiler 分別保存為
`native_palette_fade_out{0→63,2ms}` 與 `native_palette_fade_in{64→0,2ms}`；
runtime 已用目前六位元 DAC baseline 與索引 framebuffer 執行，每一步都必須經
Draw acknowledgement 才前進。60Hz host 無法呈現 DOS 的2ms wall-clock cadence，
所以這只證明寫入序列與端點，不宣稱時序 E2。ch00 `0x3241f` 因 raw FDICON key
尚未閉合，仍是唯一明示的 RGBA E1 近似；其他 call site 不得沿用該 fallback。

raw ch19 post（玩家第20戰）已由 IDA Pro 9.4 與 Capstone 重新閉合。入口先以
四張 byte table 對 slots `0..15`、`52..60` 寫 `record+0/+1/+3`，並設定
camera／cursor `(26,31)`；resource59 使用 slots53–60，resource60在
`spawn(group1)` 後直接使用slot83。map19 group0為67筆，整備固定record0再選15筆，
故正常玩家區16筆、入口frontier83，group1一筆後為84。更重要的勘誤是
`0x23FFE/0x24005`：`round > 15` 會跳過整段group1、ACTING60–62、
FDTXT index14–16與JOIN28；只有`round <= 15`執行，JOIN25則在共同路徑。
正式binding已接`postbattle_ch20_persist→town_ch21`，決定性回歸覆蓋15／16邊界；
`ch20.json`亦撤回預載全部70筆FDFIELD records的舊拓撲，改由
`runtime_append_groups`只在開場追加group0，group1留給戰後條件分支；
證據仍為E1，未宣稱一般玩家DOSBox E2。詳見
[`fd2_ch19_post_ida.txt`](../data/ida/fd2_ch19_post_ida.txt)。

### 5.1 目前 editable graph audit（E1，不等同原版 E0）

`remake/assets/scenarios/campaign_full.json` 的 30 個 battle node 已逐一展開
`on_win`，並沿著 post/cutscene 節點走到第一個可操作戰間節點。這張表是目前 remake
的可編輯基線；只有標成「native 待核」的項目仍不可宣稱已還原原版 handler。

| battle | 勝利後第一個戰間節點 | 路線型態 | native 證據狀態 |
|---|---|---|---|
| 01 | `story_ch02` → `town_ch02` | 劇情→城鎮 | E0 hub gate；逐章文字／E2 待核 |
| 02–20 | `story/postbattle_chNN` → `town_ch(NN+1)` | 劇情／持久化→城鎮 | E0 hub gate；逐章 handler／E2 待核 |
| 21 | `story_ch21_post_sky_key_intro` → `inventory_recipe_ch21_sky_key` | 劇情→合成 gate（非直接下一戰） | gate E1；native 待核 |
| 22–24 | `postbattle_chNN_persist` → `preparation_ch(NN+1)` | 持久化→整備 | E0 preparation route；逐章 handler／E2 待核 |
| 25–26 | `postbattle_chNN_persist` → `town_ch(NN+1)` | 持久化→城鎮 | E0 hub gate；逐章 handler／E2 待核 |
| 27 | `inventory_gate_ch27_sky_key` → success/missing branch | 道具 gate→分支劇情 | gate E1；native 待核 |
| 28–29 | `postbattle_chNN_persist` → `preparation_ch(NN+1)` | 持久化→整備 | E0 preparation route；逐章 handler／E2 待核 |
| 30 | `ending` | 終局（不接下一戰） | ending renderer fail-closed |

因此不能以「battle node 有 `on_win`」推導下一節就是下一戰；town、shop、church、
preparation、inventory gate 與 ending 都必須留在 graph。下一個 SDD-2 子任務是以
原版 handler offset／DOSBox 操作逐列補 E0/E2 證據，並為每列加入 save/reload regression。

### 5.3 Native postbattle hub gate（E0，IDA 9.4）

`0x2D093` 是 `0x2CAD7` 的 selectable-hub 分支所到達的 raw selector
分派器，不是外層戰役迴圈的直接 callee。其 `[0x5412B]` option
`0→0x2FC85`、`1/3→0x2E341`、`4→0x3072F`；option 2 走確認及
`0x318AD` 整備路徑。酒店、武器／道具／神秘商店與教會等名稱具有
FDTXT 文字、資源及 mutation writer 旁證，但 address-level 主契約仍以
raw option→callee 為準。`0x2E341` 依 raw hub variant 選資源
12／29／63，`0x2FC85` 及各設施完成後可回到 hub；外層
`0x25DE5` 恢復前不會選下一戰 BGM。

原始 30-byte table 已固定 `byte_526B9[22..24]` 與 `[27..29]` 為 1，
`[0..21]` 與 `[25..26]` 為 0；`0x2CAD7` 中非零 entry 走
preparation-only 路徑，零 entry 才建立 selectable hub。chapter index
是原版下一戰索引，不是玩家畫面章號。每章文字、游標圖與 DOSBox 視覺
時序仍待 E2；不得把已證實的 hub／prepare 分支壓成直接下一戰。

`fdother.ResolveNativePostbattleRoute` now preserves this gate as editable
address-level data: nonzero `0x526b9[index]` entries return the raw
`0x318ad` preparation route before reading a hub option; zero entries map
options `0`, `1/3`, `2`, and `4` to `0x2fc85`, `0x2e341`, `0x318ad`, and
`0x3072f` respectively. It performs no scene call and does not label the
callees as hotel, shop, church, or leave; invalid index/option fails closed.

合法 IDA Pro 9.4 再固定 `0x2CAD7` 的 raw return 契約：直接整備
`0x318AD` 或 selectable hub 的子流程回傳 0 時，都在 `0x2CAD7` 內重複；
直接整備或 option 2 回傳非零時，`0x2CAD7` 回傳 raw 0；option
0／1／3／4 回傳非零時則回傳 raw 1。外層 `0x25DE5` 只在 raw 0 時繼續
章節索引 `0x51D71` 表。`fdother.ResolveNativePostbattleOutcome`
保存內部重複及 raw 0／1，不替 raw 1 命名某個設施、結局或離開原因。
直接證據見
[`fd2_postbattle_gate_outcome_ida.txt`](../data/fd2_postbattle_gate_outcome_ida.txt)。

The shop-family subscene is represented by
`fdother.ResolveNativeShopServiceRoute`: raw hub variants `3` and `5` select
FDOTHER resources `29` and `63`, while every other variant selects resource
`12`. The selector mapping is now independently closed beyond address level:
`0→0x2f0b0` purchase, `1→0x2f642` sell, `2→0x2f883` equip, and
`3→0x2f8ea` inventory transfer. These names come from the mutation writers,
not icon appearance: purchase inserts through `0x1bb8c`, optionally equips,
then `0x2d516` debits gold; sell computes `floor(3*price/4)`, credits through
`0x2d3ff`, removes through `0x1b8e7`, then recomputes; equip uses
`0x1c1c3→0x1c142→0x1b750` with no gold write; transfer uses the same proven
source/destination topology as the church caller. The resolver still returns
data only and never invokes a scene or bypasses the production UI gate.

The hidden-shop gate is not a persistent unlock flag. At
`0x2cd16→0x4e4b9(chapter)`, each town uses a 0x1f-byte record rooted at
`0x6238d`. The input loop compares the current normal selection with record
`+1` and the BIOS scan byte with record `+2`; only an exact pair writes
selection `5` at `0x2cef7`. The dispatch at `0x2d28c` then reaches
`0x2e341`, whose selection-5 branch uses resource63/variant5. Raw scans
`0x54..0x5d`, `0x5e..0x67`, and `0x68..0x71` are respectively
Shift/Ctrl/Alt-F1..F10. All 23 town records (player chapters2..22,26,27) are
editable as `native_secret_gate {selection,scan_code,to}` and runtime requires
the exact chord while the required normal option is selected. The chord does
not dispatch immediately: the hub redraws selection 5, and only a subsequent
Enter/Space reaches `0x2d093→0x2d28c`. Legacy
`SecretIf` and `found_secret_ch*` remain authored extension mechanisms only;
they do not establish native parity.

2026-08-20 的正式戰間回歸已把上述資料契約接到玩家第25戰：戰後
`62→70→71`、JOIN26／29、`town_ch26` 存讀檔之後，只有selection4＋Shift+F5
（BIOS scan `0x58`）能揭露selection5；ch02的Shift+F1（`0x54`）會拒絕。
後續確認進入`shop_ch26_secret` variant5，驗證商品195／207／40，並經四幀
離店動畫回到`town_ch26`、保留selection5及持續隊伍。這是重製端正常戰間
`RUNTIME-E1`，不是未修改原版同狀態`PLAYER-E2`。

The town scene owner is now closed at E1/production level. `0x2cd16` reads
record byte 0 and indexes the three-entry resource table at `0x526d7`,
selecting FDOTHER resources `11`, `61`, or `62`. `0x2cf71` redraws
FDOTHER#10 (62×26) at scene `(244,162)`, FDTXT indices
`0x1ef+selection` from `(252,168)`, and FDICON cycle pointers `0,1,2,1`
from the current selector-cache first slot at the
variant/selection coordinate tables rooted at `0x52635/0x52647`. The scene
then copies only 312×192 to VGA `(4,4)` through `0x11eb0`; it is not a
320×200 top-left present.

**城鎮游標 selector 規格（READY，2026-09-14）：** `0x1088D` 依 persistent
party 順序複製 80-byte records，第一筆 `+7` raw key 經 `0x11019` 物化為
`dword_53A61` 首個十二指標 cache slot；`0x2D010` 再從該首槽取 pose 0 的
三個 cycle，而不是固定取 FDICON archive group 0。重製正式路徑若首位
`party_join_order` 角色帶有已驗證 `map_selector_key`，必須以該 key 選 pose 0
與 cycle `0,1,2,1`；key 存在但超出完整分離 bank 時失敗即關閉。只有沒有
native provenance 的舊 synthetic／editor fixture 才保留 group-0 相容 fallback，
且不得用該 fallback 宣稱原版 parity。直接證據與舊結論勘誤見
[`fd2_fdicon_selector_constructor_ida.txt`](../data/ida/fd2_fdicon_selector_constructor_ida.txt)。

All 23 editable town nodes now carry the raw `native_town_variant` value
0/1/2. `ComposeNativeTownFrame` consumes the original indexed resources and
fails closed for any missing asset, invalid variant, selection outside 0..5,
or pulse outside 0..3. Production uses the original right-key decrement and
left-key increment wrap over selections 0..4; hidden selection 5 remains
renderable and leaves through the same wrap rules. The pulse counter advances
after a signed BIOS low-word delta of four ticks and maps counter 3 back to
sprite 1. [`town-hub-remake.png`](../figures/town-hub-remake.png) is a
source-built runtime capture of ch02 variant0/selection0. The matching original
frame is now preserved as
[`town-hub-original-dosbox.png`](../figures/town-hub-original-dosbox.png),
captured after the ch00 postbattle handler through the original campaign gate.

### 變體二視覺證據邊界（2026-08-09）

以固定雜湊的原版 `FD2.EXE` 與原始 `FD2.SAV` 為來源，在 Docker 中建立只存在於
`/tmp` 的研究副本：slot0 只填入目前持久隊伍資料（current persistent roster），並將原始 metadata
chapter 設為 `5`、roster count 設為 `4`。標題→LOAD→slot0 的實際 DOSBox 時間線
載入後顯示城鎮變體2；這是修改存檔路徑，不能當成未修改一般玩家戰後 E2。
同一畫面以 320×200 內容用整數 `-scale` 放大至 640×400，再與
`FD2_CAMP_NODE=town_ch06`、`FD2_SHOT_TOWN_STATE=selection,pulse` 的重製端畫面
逐幀比較。正常 selection0–4 對應 pulse `0,1,2,1,0`，整幀絕對誤差均為零；
完整雜湊、時間線與修改副本雜湊見
[`native_town_variant2_e2.json`](../data/native_town_variant2_e2.json)，並列圖僅供
審查見 [`town-variant2-five-selections-original-vs-remake.png`](../figures/town-variant2-five-selections-original-vs-remake.png)。
selection5 的該城鎮 BIOS 掃描碼／後續 Enter，以及未修改一般玩家路徑仍然是待辦；不得把
本節外推成 23 個城鎮已完成。

### 變體一視覺證據邊界（2026-08-09）

以同一固定雜湊原版 `FD2.EXE`／`FD2.SAV` 建立 Docker `/tmp` 研究副本；slot0 只填入目前
持久隊伍資料，將 slot0 raw chapter 設為 `0x0b`、roster count 設為 `4`、currency 設為 `0`。
這條 LOAD 路徑觀察到原版 variant1，並非未修改一般玩家戰後路徑。原版內容裁為 320×200，
以 ImageMagick `-scale` 整數放大至 640×400；重製端使用 `FD2_CAMP_NODE=town_ch12` 與
`FD2_SHOT_TOWN_STATE=selection,pulse`。五個正常選項分別以實測 pulse `1,2,1,0,1` 配對，
五組未遮罩整幀 `compare -metric AE` 均為 `0`；這些 pulse 只表示本次畫面配對相位，不推論
原版計時器映射。完整雜湊、存檔欄位、時間線與限制見
[`native_town_variant1_e2.json`](../data/native_town_variant1_e2.json)，並列圖見
[`town-variant1-five-selections-original-vs-remake.png`](../figures/town-variant1-five-selections-original-vs-remake.png)。
selection5 的該城鎮 BIOS 掃描碼／後續 Enter、未修改一般玩家路徑與其餘城鎮仍維持失敗即關閉。
The first [`side-by-side`](../figures/town-hub-original-vs-remake.png) exposed
that the FDICON sprite could match while the label glyph did not. Capstone
re-read of `0x4ea2a` corrected the shared glyph shadow from the remake's
same-row `x-1` write to native next-row `(x-1,x)` writes. After that correction,
selection0/pulse2 hashes to `8a6a4b03946d1958d3af95fd4bd775c3`
in both original and remake; its
[`difference image`](../figures/town-hub-pixel-diff.png) is entirely black.
The original Left input then produces selection1 without resetting global
counter `0x54133`; [`selection1/pulse2`](../figures/town-hub-selection1-original-vs-remake.png)
also matches completely at `60a4791d60b32fd6efc82864afd63525`.
That first trace closed two E2 visual states and one Left transition. A
subsequent variant0 trace closes the remaining visual states:
selection2/3/4 match
`10017309d3c833c8e323e8739d624f8b`,
`0e1db5b95951230b3c13d1f0309296d2`, and
`1577fc5749410221497f512b52a12dbe`; Shift+F1-revealed selection5 matches
`e695d6cf391c45ccf4d2cf70096eb9bf`. Right `0→4` and Left `4→0` reproduce
the same selection4/0 frames without resetting the pulse. The
[`six-selection sheet`](../figures/town-hub-six-selections-original-vs-remake.png)
places original DOSBox states on top and remake states below. Remaining E2 is
variants 1/2 and secret-shop return, not variant0 steady redraw. The hidden
confirm path itself is now replayed through the unchanged town/shop owners:
Shift+F1 reveals selection5, the next Enter reaches variant5/resource63 with
DATO portrait `0x84`.

The ch02 variant5 service menu now has two whole-frame E2 pairs at gold 0.
The original and source-built remake raw RGB MD5 are
`12fad3c03096aae48098c8f9074370c7` for service0 phase0 and
`e5654e8ed03d1e4fd30b2c76106bb7a1` for phase2; both comparisons have
absolute pixel error count zero. The
[`side-by-side`](../figures/secret-shop-ch02-original-vs-remake.png) shows
the selected phase pair. `FD2_SHOT_SHOP_STATE=service,pulse,gold` is a
strict screenshot-only hook: it accepts only a stable claimed native shop
menu, service/pulse `0..3`, and gold `0..99999999`; it cancels only the
presentation opening job immediately before capture and never runs a
transaction.

This E2 exposed a production-only assertion error that the lower-level
fixture could not catch. `ComposeNativeShopServiceSteadyFrame` already maps
native phase `0..3` to cell variant `phase/2`, but its runtime caller also
passed `nativeShopUIPulse/2`. The double division made phase2/3 permanently
render the normal cell. The caller now passes the full phase and a production
consumer regression requires phase0 and phase2 frames to differ. Confirmation
widgets still receive their proven 0/1 cell variant; this correction is not
generalized to unrelated compositors.

The next original input trace closes the complete variant5 menu boundary:
Right reaches `0→1→2→3→0`, Left reaches `0→3`, and each of those six
320×200 frames matches a deterministic remake service/pulse with absolute
pixel error zero. Escape finishes the native closing lifecycle and restores
the town with hidden selection5 still visible; that frame also matches the
remake town selection5/pulse1 with zero error. The
[`two-row sheet`](../figures/secret-shop-ch02-services-return-original-vs-remake.png)
shows services0..3 and the restored town, original above remake.

This return E2 disproved the production boundary behavior: `enterNode()` reset
every town selector to0 after `leaveShop()`. `leaveShop()` now preserves the
proven native dispatch variant before clearing shop state and, only when the
editable next node is a town, restores variant1/3/5 as selection1/3/5.
Variant5 is directly confirmed by this DOSBox trace; variant1/3 follow the
already closed `0x2d093→0x2e341` dispatch mapping. Custom/non-native shops
retain selection0.

The ordinary ch02 shops close the remaining three-variant menu gate. Town
selection1 enters variant1/resource12 and selection3 enters
variant3/resource29 through the original input path. Ten steady samples per
shop show the same phase0/2 alternation as variant5 (the first variant3 sample
was still a transition and is excluded). Every admitted frame has whole-frame
absolute pixel error zero against the corresponding production state. The
selected-phase raw RGB MD5 pairs are variant1
`69003be54f47c221916c1ed89cf1d26f`, variant3
`dd5d80bb761cc87980dff066773f6763`, and variant5
`e5654e8ed03d1e4fd30b2c76106bb7a1`. The
[`three-variant sheet`](../figures/shop-variants-1-3-5-original-vs-remake.png)
places original DOSBox above remake. This closes the ch02 stable service-menu
variant/background/portrait/text/layout gate; child panels cannot inherit E2
from the parent menu.

The first child-panel trace now closes the ch02 weapon purchase-list steady
state and navigation. A strict screenshot-only
`FD2_SHOT_SHOP_PURCHASE_STATE=selection,start,gold` adapter admits only a
production-claimed native purchase mode with a valid goods selection and a
normalized even two-column window start; mismatched mode, variant, resource,
selection or window fails closed. Original input reaches selections
`0→1→3→2` by Right, Down and Left. After excluding the entry transient and
portrait animation, all four original 320×200 stable frames have absolute
pixel error zero against production. Their raw RGB MD5 values are
`1589cee3c068936f0beb6058cfd63991`,
`7480dbb0284b033b4e9ad8c8c7a8b78e`,
`3c0a2c935260b8ca80432b25b3600111`, and
`48d6182e261ebce574b08c4778b8a072` for selections 0, 1, 3, and 2.
The [`purchase-list sheet`](../figures/shop-purchase-ch02-selections-original-vs-remake.png)
places original above remake. This evidence covers only list steady rendering
and cursor input.

The next normal-path trace closes the purchase confirmation steady state and
its horizontal input. From ch02 weapon good0 the original closes the list and
opens the literal `布衣 / 50元 / 要不要啊？` question with Yes selected;
Right reaches No and Left returns to Yes. The screenshot-only
`FD2_SHOT_SHOP_CONFIRM_STATE=good,choice,pulse,gold` adapter requires a
production-claimed native shop, shared class assets, matching variant,
admitted portrait/background and a real editable good. Choice must be0/1,
pulse0..3 and gold0..99999999; invalid state fails closed and normal input
never reads the hook.

High-frequency original sampling separates the normal and visibly selected
pulse. The selected Yes raw RGB MD5 is
`7a07b1c064ca2c431bc97c798dcfd51e`; selected No is
`56f6ffb003e87cbc63d7a915ac4b5dd0`; each matches the corresponding
production 320×200 frame with absolute pixel error zero. The normal frame
also matches at `b8cce25df13447e73e1750a8b2edaf0f`. The
[`confirmation sheet`](../figures/shop-purchase-confirm-ch02-original-vs-remake.png)
shows selected Yes/No with original above remake.

The next gold0 trace closes the insufficient-gold stable feedback. After Yes,
the original restores the saved question region, appends `錢不夠！`, and
shows the mode-one wait marker. The strict screenshot-only
`FD2_SHOT_SHOP_INSUFFICIENT_STATE=good,gold` adapter accepts only an admitted
editable good whose price is greater than the supplied legal gold, performs
no debit or recipient mutation, and requires the final native compositor.
Docker Capstone revalidation found that `0x197e5` presents four inward choice
frames and then `0x19913..0x1994c` restores the saved 310×86 question region;
`0x16c57(1)` initially blits FDOTHER#5 cell18 and alternates cells18/19.
Using the fourth inward frame produced 563 absolute RGB error. The current
ch02 screenshot state deterministically recomposes the same question pixels
and adds the caller-owned wait-marker anchor, producing whole-frame error
zero. It does not yet implement a generic saved-buffer restore owner.
Original and production raw RGB MD5 are both
`6babcedfe2017a7457924c4df65ba7dc`; the
[`insufficient-gold sheet`](../figures/shop-purchase-insufficient-ch02-original-vs-remake.png)
places original left and remake right. Recipient/no-recipient/full/success,
sell, equip, and transfer still require their own same-state DOSBox traces.

Standalone equip has a separate scene contract from the optional equip prompt
inside purchase. `0x2f883` calls `0x2e6b8` for the two-column party roster,
closes that child, saves/restores the shop global around `0x1bffe`, and redraws
the shop only after the child returns. `0x1bffe` owns the full-screen native
item/status panel: `0x17e0b` saves the current VGA frame and opens
`0x17eef+0x184c0` through frames 11→0; `0x1b9de(actor,0)` accepts every
occupied item without the battle-use effect-type gate; `0x1c1c3` rejects an
incompatible row by jumping directly back to the selector with no feedback
owner; `0x1c142→0x1b750` updates the same-ID-category equipped bit and derived
stats, then rebuilds the panel in place. Exit alone runs frames 0→11 and
restores the saved shop framebuffer.

Production now preserves that ownership instead of reusing the purchase
recipient or priced facility-item widget. `EquipNativeCompactSlot` proves the
compact `Inventory` projection equals the occupied native eight-cell order
before mutation, retains ignored raw holes/stale bytes, and fails atomically
on divergence. The original item-panel indexed compositor and twelve-frame
clip schedule are reused directly; empty inventories may display the panel
and exit without inventing a message. DOSBox same-save/tick E2 remains open.

Inventory transfer `0x2f8ea` is a shared service callee: shop `0x2e341`
dispatches service index 3 to it, while church `0x3072f` dispatches raw index
1 to the same body. Neither caller owns a different transaction. The body
shows FDTXT512 before every source roster, FDTXT511 plus the selected source
name when no signed-nonnegative item cell exists, renders the compact source
items through `0x2e0bd→0x2dc55(mode=1)`, then shows FDTXT510 before a second
full-party roster. A destination with eight occupied raw flags receives the
variant-selected FDTXT506 plus its name; success alone executes
`0x1b722→0x1b8e7(source)→0x1bb8c(destination,item)→0x1b750(source)`.
There is no gold writer or confirmation box.

The second roster does not remove the source actor. When the source has fewer
than eight items, selecting oneself performs the literal remove-then-append:
the item moves to the first raw hole as unequipped and the source is
recomputed. Production now preserves this otherwise surprising branch for
both shop and church callers. `ValidateNativeInventoryProjection` requires
the compact inventory/equipped arrays to match signed raw-cell order before
mutation; destination-full checks raw flags rather than item bytes or
`len(Inventory)`. The shop owner returns item/destination cancel, empty/full
feedback, and success to the FDTXT512 source loop, while source-roster cancel
returns to the four-service menu.

The shared product/source-item renderer at `0x2dc55` is likewise split by its
actual mode byte rather than caller name. Mode zero displays item row `+0x13`
full price and is used by purchase. Nonzero mode displays
`trunc(3*price/4)` and is used by sell/transfer lists. The strict
`RenderNativeFacilityItemRows` preserves this distinction while the legacy
transfer wrapper remains mode-one compatibility; this does not yet close the
parent panel opening/closing lifecycle.

The purchase confirmation lifecycle is separately closed at E1; the preceding
ch02 trace additionally closes its steady Yes/No pulse and horizontal input
at E2, but not every opening/closing frame. The four
six-variant FDTXT tables copied by `0x2f0c5..0x2f0f4` are:
question `{1,502,1,439,1,439}`, insufficient gold
`{1,504,1,438,1,438}`, no eligible recipient
`{1,505,1,437,1,437}`, and optional equip
`{1,507,1,507,1,507}`. The question expands `FFFC` with
`FDTXT[itemID+181]`, expands `FFFA` with the decimal price, and then calls the
native `0x19953` Yes/No owner. The insufficient-gold branch does **not**
rebuild the dialogue overlay. Instruction-order revalidation corrects the
earlier framebuffer assertion: `0x2f2a9` first calls `0x197e5`, presents
all four choice-closing frames, and `0x19913..0x1994c` restores the saved
310×86 question region before return. Only then does `0x2f2d3` append
feedback at literal VGA `0xac44c`, framebuffer coordinate `(12,157)`;
`0x16c57(1)` adds the mode-one wait marker. The strict compositor therefore
must receive pixels equivalent to the restored question, not the fourth
inward frame, a steady confirmation, or a fresh dialogue. The current ch02
screenshot path reaches that target by deterministic recomposition; this
E2 does not prove generic saved-buffer ownership. Deterministic indexed
fixtures cover both states, while the ch02 gold0 stable frame additionally
has exact DOSBox E2. Production now owns the
product-list close, four-frame confirmation open/steady/close, bounded
Yes/No input, cancel return, insufficient wait, five-frame dialogue close,
and product-list reopen. Both recipient selectors and recipient-full feedback
are now production-owned as described below; successful insert/equip
animation and debit timing remain fail-closed.

Recipient selection has two distinct native owners and must not be normalized
into one roster widget. After the gold check, item type `>=0x20` sets the
native party count and enters `0x2e6b8`, the proven two-column/six-visible
roster. Item type `<0x20` instead passes the compatibility-filtered byte list
to `0x2e8cf→0x2ebe0`, a three-visible equipment comparison panel. The remake
now has a strict consumable-recipient compositor and production owner that accept only
`itemType>=0x20`; attempting to draw equipment recipients through it fails
closed. Its stateful cursor preserves the proven two-column six-visible
window, bounded `±1/±2` movement, six-frame open, five-frame close, and
cancel-to-product-loop. Its deterministic fixture uses the shop's own entry 16 panel,
FDICON map sprites, FDTXT identity names, and the recovered selected text
color.

If the selected recipient has exactly eight occupied native cells,
`0x2f36d` expands `word_5265f[hubVariant] =
{1,506,1,506,506,506}` with `unit[+7]+1`, opens the dialogue, waits in mode
one, and closes back to the product loop without inserting or debiting.
The purchase-specific compositor now preserves that variant/name ABI and has
an original-resource fixture. Production checks the eight raw flag/item cells
after selection, opens this message for a full recipient, waits for input,
then closes and returns without insert or debit.

The `<0x20` comparison renderer is now also executable. `0x2efb7` starts from
raw base AP `+0x37`, DP `+0x39`, and shared DX `+0x3e`, adds candidate item
words `+1/+5/+3/+7`, then retains equipped contributions only from the
opposite `type<=0x14` category. `0x2ebe0` compares those four results with
derived AP/DP/HIT/EV `+0x48/+0x4a/+0x4c/+0x4e`; `0x2ef8f` selects raw digit
bank 31/42/119 for equal/increase/decrease. Three rows are visible at
`y=117+26r`, with FDICON, selected FDTXT name, and four
current→candidate fields. The shop-resource offset provenance maps the panel
and labels to entries 16 and 18..22; six `0x1974c` opening frames and five
`0x2d31b` closing frames reuse the proven band schedule. Original-resource
regression and a deterministic indexed fixture cover the stable target.
Production has a runtime implementation of the filtered three-row cursor and
six/five-frame jobs; recipient cursor input and opening/closing timing still
have no DOSBox E2 evidence and must not be treated as lifecycle parity. A
correctness gate was added during integration: the generic item
panel record omitted native base AP/DP `+0x37/+0x39`, so equipment preview now
uses `NativeShopEquipmentRecordForUnit`, which requires
`EquipmentBaseSet` and writes those fields explicitly. Missing base/raw
provenance fails closed rather than previewing zero. At this point the
recipient targets and cancel/full branches have E1 production
implementations; recipient input/scroll 已達 E1，尚缺其 DOSBox E2；
no-recipient/full、success/debit 與各自 E2 仍是下列獨立 gate。

The production input path no longer mutates the equipment-recipient cursor
inline. `advanceNativeShopEquipmentRecipient` is the shared pure transition:
Up/Down are bounded, horizontal input is a no-op, simultaneous Up then Down
preserves the native update order, and `NativeThreeRowWindow` remains the sole
stateful viewport owner. Direct regressions cover the observed
selection0→Down→selection1→Up→selection0 trace, bounds, six-entry window
movement, and helper-level invalid count/selection/start rejection. The
production caller routes that rejection back to the purchase list before
indexing a recipient. This is E1 input-contract coverage only;
scrolling and lifecycle timing still require DOSBox E2.

The first same-state equipment-recipient trace now closes the stable ch02
selection0 frame, but not cursor input or opening/closing timing. Direct
`FD2_CAMP_NODE=shop_ch02_weapon` previously had no persistent party at all.
The screenshot-only `FD2_SHOT_PARTY_BINDING` bridge therefore accepts only a
compiled LOADCH binding with both `PartyScenario` and its recorded `PartyOrder`,
reorders and materializes that typed scenario, initializes equipment bases,
and rejects any unit missing identity, selector, race/class, raw inventory,
byte6, or base-stat provenance. The recipient hook
`FD2_SHOT_SHOP_EQUIPMENT_RECIPIENT_STATE=good,selection,start,cycle,gold`
then admits only an affordable real equipment good, a normalized three-row
window, and FDICON cycle0..2. Neither adapter contains character names.

E2 exposed three errors hidden by the earlier indexed fixture: ch01 authored
party rows omitted the DX projection consumed as `+0x3e`; HIT/EV number/arrow/result columns are each
three pixels right of the AP/DP columns; and every comparison arrow starts at
`y+dy+1`, not the earlier guessed offset. The ch01 DX values 2/2/1/2 are
E2-constrained projections obtained by cross-checking visible HIT/EV against
known equipment rows, not independently dumped raw `+0x3e` values. After adding
those projections and correcting the anchors, original DOSBox and production at
good0, selection0, start0, idle cycle1, gold1000 share raw RGB MD5
`28258fb3ce5bc42eb1c701a7792d193b` with whole-frame error zero. The
[`equipment-recipient sheet`](../figures/shop-equipment-recipient-ch02-original-vs-remake.png)
places original left and remake right. This proves one stable party/state
projection produced by a screenshot-only bridge; it does not prove normal
campaign persistence, native FD2.SAV compatibility, recipient
navigation/scroll, no-recipient/full feedback, or transaction success.

Normal campaign persistence has a separate production boundary. Native JOIN
creates persistent records before LOADCH; the remake previously recorded only
membership/order, while its first native-identity `sync_party` required a
pre-existing typed roster match and could therefore skip every initial member.
LOADCH now seeds only missing records after an established JOIN
membership/order, preserves all existing progression records, and refuses to
manufacture persistence during direct/debug replay. A regression using the
real ch00 scenario/order proves `[0,9,4,30]` reaches the ch02 cloth-equipment
recipient filter as `[0,9,4]`, then remains matchable by the first
native-identity sync. This closes the typed runtime bootstrap defect; it is not
native FD2.SAV compatibility or a full campaign input/E2 trace.

The shared `0x2f4c6` success helper must likewise be split by the caller's
raw hub variant. Shop variant 1/resource 12 applies entries 23..27 at
`(169,45)`, waiting two BIOS ticks per frame, then restores portrait mode 0.
Variant 3/resource 29 waits one tick, applies entry 23 once at `(148,39)`,
waits eight ticks, then restores the portrait. Variant 5/resource 63 applies
entries 23..29 at `(131,28)`, two ticks each, with no `0x16559(0)` restore.
Church variant 4 remains the separate nine-frame/palette case. Strict plans
and real-resource regressions now cover all three shop branches and reject
resource/variant mismatches.

The caller order is also explicit: inventory insert occurs first; equipment
types may ask and apply optional equip/recalculation; only then does
`0x2f4c6` present success, after which `0x2d516(price)` debits gold and control
returns to the product loop. Thus neither confirmation nor insertion alone
authorizes an early debit. The recipient owner deliberately returns
fail-closed if any transaction asset or raw provenance is missing. With all
inputs present, production stages a deep-copied unit, applies `0x1bb8c`
insertion first, and leaves gold unchanged. Consumables proceed directly to
success. Equipment opens FDTXT507 plus `0x19953`; Yes applies
`0x1c142→0x1b750`, while No/Escape preserves the inserted unequipped item.
Instruction revalidation confirms `0x1c142` categorizes replacement by item
ID `<0x80` versus `>=0x80`, writes removed equipped flags to exact zero and
the new raw slot to exact `0x40`; the normalized adapter now synchronizes all
eight raw flags with its compact equipped view.

Only after the staged unit is valid does production publish it and start the
variant-specific success timeline on the caller's bare shop framebuffer:
the purchase/equip dialogue has already closed, so retaining its blue grid or
question text is a renderer defect. Variant 1 presents five frames for two
BIOS ticks each plus a zero-duration portrait restore; variant 3 preserves
one pre-tick, one effect frame for eight post-ticks, then portrait restore;
variant 5 presents seven frames for two ticks each and has no portrait
restore. Gold remains unchanged throughout insertion, optional equip, and
that success presentation.

The former instant `FinalizeGood` callback was not native. Direct
`0x2d516..0x2d620` disassembly shows that the callback first subtracts the
amount from the balance, formats old/new values as eight digits, then animates
every differing digit downward (0 wraps to 9). Each value step uses nine
overlapping opaque 6x9 windows from current FDOTHER entry 2's 6x99 strip at
literal VGA `0xA7A90 = (16,98)`, one row above the stable eight-digit baseline
`(16,99)`, followed by `0x375b2(10)`. Production now starts this
10ms-per-phase odometer only after success completes, commits the new balance
before its first visible phase, and reopens the product list only after the
roll. `1000→950` therefore has 45 source phases; `1234→1134` has nine.
Regression asserts the 10/9/14 BIOS-tick success schedules, debit phase
geometry/direction/wrap, mutation boundary and product-loop return. The
wall-clock renderer may sample over 10ms source phases at a 60Hz display, so
it preserves elapsed timing but does not promise every source phase is
physically presented. DOSBox internal framebuffer capture found 16 atomic
debit samples across early/middle/final phases that each match the
source-built frame at full-screen AE=0. Five other captures interrupted
`0x2d620`'s row-by-row memmove and are partial writes, not atomic presentation
oracles.

2026-07-29 重新追查呼叫者緩衝區，已關閉原本固定AE=2的兩像素差異。
`0x1956b`先配置三份64000-byte緩衝區，把當下VGA完整複製到`[0x53c5f]`，
再由`0x168b6`建立對話格並以`0x4e8e1`加入DATO基底；`0x2d31b`最後用
`0x373c4(...,0xfa00)`完整恢復`[0x53c5f]`。購買呼叫者則在
`0x2f426`建立裝備詢問後才於`0x2f455`呼叫`0x16559(0)`，並在
`0x2f4a1`關框恢復後立即由`0x2f4a6`播放購買成功動畫；直到
`0x2f543`才再次覆蓋DATO第0幀。FDOTHER商店背景在
`(175,90)/(176,90)`的索引色值是190/190，DATO#128第0幀則是96/191；
現行`ComposeNativeShopBareScene`先前提前覆蓋DATO第0幀，正是兩點差異來源。
移除提前覆蓋後，26張DOSBox成功動畫抓圖中25張各自對上來源影格整幀AE=0；
唯一第15張只在效果區`(184,47)/(184,49)`差兩點，下一張同一來源影格即
AE=0，符合熱鍵中斷`0x16886`寫入的非原子畫面。成功動畫與扣款合成切片
均可升E2；正常未修改玩家路徑及其他商店子面板仍維持原有門檻。

The sibling hotel/preparation family is represented by
`fdother.ResolveNativeHotelServiceRoute`: `0x2fc85` loads raw resource `13`,
then selector `0/1/2` maps to `0x2ffa5/0x30012/0x301f4`; selector `3` first
reads the raw preparation input through `0x19953` and then enters `0x197e5`.
This preserves the observed two-call branch without naming the services or
executing the scene.

### Native shop sell production owner (E1/runtime, 2026-07-28)

Instruction-level revalidation of `0x2f642..0x2f87c` fixes the complete sell
state machine. It first enters the shared `0x2e6b8` two-column party roster.
After a recipient is chosen, the caller compacts all raw cells whose flag does
not have bit `0x80`; an empty source displays FDTXT509 with
`unit[+7]+1`, waits in mode one, closes, and returns to the same roster.
Non-empty sources enter `0x2e0bd(mode=1)→0x2df6b`: six visible items use the
shared panel but display `floor(3*row[+0x13]/4)`.

The two six-variant tables copied from `0x5272a/0x52736` are sell question
`{508,508,508,659,508,508}` and empty-source
`{509,509,509,509,509,509}`. The question expands selected item and sale
price, then uses the same four-frame `0x19953/0x197e5` Yes/No lifecycle.
No/Escape closes the dialogue and returns to the party roster, not the item
list. Yes closes the dialogue, presents the same variant-specific `0x2f4c6`
success timeline, then performs `0x2d3ff` credit,
`0x1b8e7` removal, and `0x1b750` recomputation in that order.

Production now owns this full roster→item→confirmation→success→commit loop.
It derives both displayed and committed prices from the tracked native effect
row rather than a second editable map. The commit is preflighted on a deep
copy and published only after the success timeline: gold changes before the
unit snapshot is published, matching the native writer order. The native
removal shifts subsequent raw cells left and marks the tail flag `0x80`;
the high-level `Unit` adapter canonicalizes the semantically ignored stale
tail item byte to `0xff`, so this projection must not be described as a
byte-identical FD2.SAV record dump. Missing eight-cell provenance fails
closed. Roster selection remains at the previous actor after an empty/cancel/
successful branch, matching the lack of a selector reset before `0x2f70a`.

### ch02 賣出子面板 E2 驗收契約（2026-08-22）

本切片不重開已閉合的 `0x2f642..0x2f87c` 語意，而是驗證其正式消費端。
原版 oracle 必須從固定雜湊 `FD2.EXE` 的可丟棄副本啟動；副本只允許套用
已記錄的三處戰鬥略過 patch（`0x117f3→call 0x205be`、
`0x117f8→jmp 0x1187a`、`0x205d5→jmp 0x206c3`），商店 handler、資源、
角色資料與鍵盤輸入不得修改。證據等級標成 route-patched E2，不得宣稱為
未修改的一般玩家戰後路徑。

正常輸入序列必須由 ch02 town selection0 進入 weapon shop，於 service0
以 Right 到 service1，再以 Enter 進入賣出角色名冊。至少保存下列原子狀態：

1. `sell_roster` selection0 的穩定整幀，以及一次普通方向鍵後的 selection1；
2. 在 selection0 以 Enter 進入 `sell_items`，保存第一個物品的穩定整幀；
3. 每張原版圖都必須與正式重製 owner 的同一 selection、window origin、
   icon／portrait 相位做完整 320×200 RGB 比較，不可遮罩差異；
4. screenshot-only bootstrap 若用於固定重製狀態，必須要求完整 typed/raw
   party provenance，且不能提升 campaign persistence 或 native save 等級；
5. 若任一原版狀態、相位或正式重製 projection 無法同狀態重現，UI-09 維持
   partial，差異須先分類為輸入、生命週期、資源、相位或 renderer，不得用
   固定 sleep、硬編姓名或猜測 ABI 關閉。

驗收結果：route-patched 原版依上述正常商店輸入抵達 `sell_roster` 與
`sell_items`。高頻樣本證實名冊 FDICON 使用三個可見 cycle；受限 adapter 因此
將 cycle 列為明確狀態，而未猜測正常 runtime cadence。以 `(175,90)` 人物區像素
同步後，名冊 selection0/cycle1 與索爾物品 selection0 均和正式重製 compositor
取得完整 320×200 RGB `AE=0`，raw RGB MD5 分別為
`62307f5918f1de723055f951a7e6dc6a`、`f5ff2d3650575a93bcc0d795fae7c4ea`。
證據見 [`shop-sell-child-ch02-e2.json`](../data/ui-traces/shop-sell-child-ch02-e2.json)。
這只關閉兩個 stable child states；selection1、問句、取消／成功生命週期與未修改
campaign/native save 路徑仍另列 gate。

下一個賣出 E2 切片沿用同一固定雜湊與 route-patched 限制，但必須由
`sell_roster` selection0 送普通 Right 抵達 selection1，再由 Left 回selection0，
不得以 renderer hook 取代輸入證據。之後以 Enter 選索爾、Enter 選第一件物品，
保存 `sell_confirm` 的 Yes selected 與一次 Right 後 No selected；兩個選項必須
分別與正式 `ComposeNativeShopSellQuestionBase`＋choice compositor 做同 pulse、
同人物相位的整幀比較。受限 adapter 只能選既有 raw inventory 中的 active item，
顯示價與提交價都必須來自已追蹤 effect row 的 75% 計算；缺 raw slot／flag、
非法 unit／item／choice／pulse 或 compositor 失敗時須原子回復。這一批只驗證
問句與選項，不得在尚未擷取 success timeline 前宣稱賣出提交演出已達 E2。

驗收結果：原版由 selection0 普通 Right 抵達悠妮，再 Left 回索爾；selection1
cycle1 與 production raw RGB MD5 同為 `d63d213c835f59c1a60428ef6a14d7ad`。
短劍問句顯示 37 元，Yes selected 與 Right 後的 No selected 分別在同人物相位、
pulse2 對上 production，raw RGB MD5 為
`38bd7527570c0ddbf819f19eeea71685`、
`6168c00b515ffe33e14a658bd7932d42`，三組完整 320×200 `AE=0`。
證據見 [`shop-sell-selection-confirm-ch02-e2.json`](../data/ui-traces/shop-sell-selection-confirm-ch02-e2.json)。
這關閉名冊 selection0↔1 與賣出 Yes／No stable/input E2；success timeline、
commit 後返回名冊及未修改 campaign/native save 仍未由本切片證明。

### ch02 賣出成功與返回名冊 E2 契約（2026-08-22）

本切片仍只驗證已閉合的 `0x2f642..0x2f87c` 正式消費端，不重新解釋
handler。原版沿用上一節固定雜湊與三處戰鬥略過 patch，並由同一正常商店
輸入走到短劍 Yes selected；按下普通 Enter 後，必須密集擷取下列連續邊界：

1. 四幀 Yes／No 收合與五幀對話收合之後，第一個 `0x2f4c6` 成功演出畫面；
2. variant1 成功演出的每個可見原子影格及最後一幀，並記錄相鄰樣本是否只是
   同一影格的停留，不把取樣頻率誤認成原版 present 次數；
3. `0x2d3ff` 金幣增加前後的第一個可見畫面，確認成功演出完成前金幣不變；
4. `0x1b8e7→0x1b750` 提交後返回 `sell_roster` 的第一個穩定畫面，確認角色
   selection 沒有被重設，並以重新進入該角色物品清單或正式重製狀態測試證明
   已售 slot 不再存在；畫面本身看不到的背包 mutation 不可只靠截圖宣稱；
5. 所有原版畫面只與正式 `nativeShopSuccessTimeline`／callback／
   `returnToNativeShopSellRoster` 所產生的同狀態比較。受限截圖入口只能選取這條
   production timeline 的既有 step 或完成 callback 後的 roster，不得另造成功
   影格、提前發布 staged unit／gold，或繞過 raw inventory provenance。

證據等級仍是 route-patched E2。若取樣只能證明成功動畫的共用原子影格，卻無法
固定 credit／commit／return 的相位，則只提升已直接對拍的子狀態；重製端的
mutation 與 JSON save/load 回歸維持 `RUNTIME-E1`，不得合併宣稱一般玩家完整 E2。

動態擷取首先推翻了「success callback 可以直接跳到新金額」的重製端近似：原版
短劍交易從金幣0開始，成功演出後可見 `0→11→33→34→35→37` 的
向上滾動，再返回索爾名冊；重新 Enter 後短劍已消失，只剩皮甲與藥草。合法
IDA Pro 9.4 隨後固定 `0x2d3ff`：它在畫第一個 6×9 window 前先增加全域金幣，
每個不同 digit 以 phase1開始，九個10 ms phase後才把舊 digit加一並十進位
wrap；共用 `0x2d620` 只負責九列6像素 blit。這與 `0x2d516` 的先減值、
phase9→1向下排程不是同一方向。直接證據見
[`fd2_shop_gold_credit_ida.txt`](../data/ida/fd2_shop_gold_credit_ida.txt)。

因此正式賣出擁有者現在分成三個不可交換的發布邊界：成功 timeline 只持有 staged
unit／gold；第一個 callback 先發布新 gold，啟動具型別 credit timeline，但仍不
發布背包；credit 最後一幀呈現後，第二個 callback 才發布 `0x1b8e7→0x1b750`
結果並返回原 actor selection。缺 success／credit任一資源或 raw inventory
provenance 時整筆交易失敗即關閉，不允許直接跳過可見滾動。

### 商店裝備收件者正常輸入 E1 契約（2026-08-22）

既有 `0x2F0B0` 購買 caller、三列收件者 compositor、滿欄／無合適角色訊息與
交易 owner 已有直接證據及原始資源回歸；本切片不重開這些位址，而是補正式
輸入到既有 owner 的消費鏈。正式 `Game.Update` 必須把收件者狀態同一拍的
Enter、Escape、Left、Right、Up、Down 收斂成一份不可變輸入值，再交給正式
收件者 consumer；測試亦只能呼叫這個 production consumer，不得直接改
`nativeShopMode` 冒充收件者輸入。非收件者 mode 必須由它拒絕，不能搶走其他 owner。

對至少六名具完整 native identity／selector／class／八格背包 provenance，且皆
符合商品裝備類別的可編輯 typed party，必須驗證：

1. `menu(service0)→purchase→confirm Yes→recipient_equipment` 只在四幀服務收合、
   六幀清單收合、四幀選項收合與五幀對話收合均經 Draw 確認後依序前進；工作
   存在時新輸入不得穿透；
2. Down 由 selection0 走到3時，三列 window 的 start 必須由0變1；再 Down 到5
   時 start為3，Up則依 stateful window 回退。Left／Right在裝備收件者不改選擇；
3. 選到八格皆 occupied 的角色後按 Enter，必須先播收件者五幀收合，再進
   `recipient_full` 六幀訊息；Enter／Escape 都以五幀收合回 purchase，不得扣金、
   改背包或留下 pending transaction；
4. 若所有角色都不符合該裝備類別，Yes 後必須進 `no_recipient` 六幀訊息；
   Enter／Escape 收合回 purchase，金額與隊伍維持原子不變；
5. 非滿欄角色沿同一路徑進 `equip_confirm`；接受後才播放正式 success／debit，
   發布 typed／raw 背包、裝備能力與金額。取消則不發布；
6. recipient Escape→purchase、purchase Escape→menu、menu Escape→town 的每個
   closing job 都必須完成才轉態，並清除未序列化商店暫態。任何 raw projection、
   原始資產或清單索引不足時失敗即關閉。

這只可提升正式收件者 input consumer 為 `RUNTIME-E1`。測試沒有注入作業系統
鍵盤事件，也沒有從完整 campaign 抵達商店；目前亦沒有可重播的未修改原版四人
以上合格收件者存檔。synthetic typed party、route-patched EXE 或截圖入口均不能
證明 recipient scroll／full／no-recipient 的一般玩家 `PLAYER-E2`。

### ch02 獨立裝備子面板 E2 契約（2026-08-22）

本切片沿用已閉合的 `0x2F883→0x1BFFE→0x17E0B`，不重新解釋 service2。
原版只可使用固定雜湊 `FD2.EXE` 的可丟棄副本，套用已驗證的三處戰鬥略過
route patch；標題、城鎮、武器店、service選擇、角色選擇與item panel仍使用普通
鍵盤及未修改商店程式／資源／party。證據等級因此最多是 route-patched E2。

第一批同狀態至少保存：

1. `town ch02→weapon shop→Right×2→service2 Enter` 後的角色名冊
   selection0／window start0穩定畫面；
2. 名冊按Enter選索爾，原版11→0展開完成後的完整item/status panel，item
   selection0為短劍；畫面需保留原始LV、HP／MP、DX／MV、HIT／AP、EV／DP、
   三項背包、裝備旗標與效果值，不得只比較名冊區；
3. 若再驗收mutation，必須由普通Enter選擇相容item後，比較同面板原地重建及
   Escape 0→11關閉／restore／返回原actor名冊；第一批stable state不能外推這些
   尚未逐幀對拍的邊界。

重製截圖入口只可接受 `mode,unit,item,start,gold`：它必須先以受限
`FD2_SHOT_PARTY_BINDING`建立完整typed/raw party，再呼叫production
`setupNativeShopEquipRoster`及`openNativeShopEquipPanel`；panel只能選該角色真實
occupied raw slot，並固定為production展開完成的step11。禁止注入姓名、record、
item ID、能力、畫面或動畫影格。任何window、inventory projection、原始資產或
effect row不足時整個入口失敗且回復原狀態。

原版與重製必須以320×200 raw RGB整幀比較並保存雜湊、AE、輸入時間線與限制。
即使兩個stable frame達AE=0，也只關閉service2名冊／panel stable E2；mutation、
restore、完整campaign／原版存檔及service3 transfer仍分開驗收。

2026-08-22 實測結果為 `PLAYER-E2 route-patched partial`，不能升格為上述完整
stable E2。正常標題／城鎮／商店／service2／角色輸入已取得名冊與索爾面板；
姓名、職業、金額、能力、三項物品、裝備效果與幾何均一致，但320×200整幀仍分別
有 `AE=1389` 與 `AE=1433`。名冊差異集中在四名角色的動畫精靈；面板差異包含
呈現相位與面板邊緣。重跑相位樣本時可拋棄沙箱已無法抵達同一城鎮簽章，因此
本輪停止，不猜測 sprite／panel renderer。證據與限制見
[`shop-standalone-equip-ch02-e2.json`](../data/ui-traces/shop-standalone-equip-ch02-e2.json)
及[`對照圖`](../figures/shop-standalone-equip-ch02-original-vs-remake.png)。

#### service2 裝備交易原子發布契約（2026-08-22）

`applyNativeShopEquipSelection` 不可先寫 `partyRoster` 再嘗試重建 item/status
panel。正式順序必須是：複製來源 unit→驗證 raw／compact 投影→在私有 unit 執行
`EquipNativeCompactSlot`／`0x1B750` 重算→以候選 unit 完整重建 panel buffers 與
Ebiten image→最後一次發布候選 unit。panel 所需 FDOTHER／FDTXT／DATO、effect
rows、palette 或任何 renderer 前置不足時，unit、背包旗標、能力、selection 與既有
panel buffers 必須全部不變。

成功後 item panel 留在 step11 並原地顯示新裝備與能力；只有玩家 Escape 才開始
0→11收合，完成後再以既有六幀 owner 返回同一角色名冊。這是正式 runtime 與重製
JSON 存檔的 E1 契約，不自行提升為原版 mutation／restore E2。

重製端已依此改為候選發布：測試刻意在相容物品、raw projection 與重算皆成功後
移除最終 palette，使 panel 建構於最後一步失敗；正式 owner 回傳失敗，來源 unit、
compact/raw 背包、裝備旗標、能力、item selection 與既有 panel image／buffers 全部
保持不變。恢復 palette 後同一輸入才一次發布新裝備與 AP，既有 0→11 收合、同角色
名冊六幀重開與 town JSON round-trip 回歸仍通過，裁決為 `RUNTIME-E1`。

本輪嘗試補原版 mutation E2 時，固定雜湊 route-patched 副本由標題 CONTINUE 載入
目前 `FD2.SAV／TMP` 後只進入戰場角色名冊／狀態面板；Return 在兩者間循環，Escape
返回標題，無法抵達先前 ch02 城鎮簽章。依有界停止原則不再重播或猜改快照，因此
原版 mutation／restore E2 仍未關閉，既有兩張 stable partial E2 也不受影響。

#### service2 正式輸入 consumer 契約

`equip_roster` 與 `equip_panel` 必須由正式 Ebiten 鍵盤及決定性回歸共用單一 typed
consumer。名冊方向鍵沿 `AdvanceNativeTwoColumnSelection`／`NativeTwoColumnWindow`；
Enter 先完成五幀關框與 source restore，才預建 item panel。面板方向鍵必須轉成
原版 scan code 72／80／75／77 並由 `AdvanceNativeItemSelector` 消費；相容 item 的
Enter 只能經上述候選 unit→panel rebuild→一次發布交易。不相容 item 無提示且零修改，
空背包仍可開 panel 並由 Escape 正常收合。Escape 必須完成0→11收合、六幀同角色名冊
重開；名冊 Escape 再關框返回 service selection 2。這只關閉 production-input
`RUNTIME-E1`，不替代原版 mutation／restore E2。

### ch02 物品轉移子面板 E2 契約（2026-08-22）

本切片只消費已閉合的共用 owner `0x2F8EA`，不重解函式本體。原版只可
使用固定雜湊 `FD2.EXE` 的可拋棄 route-patched 副本；戰鬥略過之後，標題、
城鎮、武器店、service3、來源角色、物品與目的角色仍由普通鍵盤輸入，
不得以修存檔或座標注入取代。證據最高只能為 route-patched E2。

第一批同狀態至少保存：

1. service3 Enter 後 FDTXT512「誰的東西呢？」的完整展開穩定幀；
2. Enter 後來源名冊 selection0／window start0；
3. 選索爾後，`0x2DC55(mode=1)` 物品清單 selection0／start0，且商店金額不變；
4. 選短劍後 FDTXT510「要給誰呢？」穩定幀；
5. Enter 後目的名冊 selection0／start0，來源索爾仍在全 party 名冊內。

重製截圖入口只可接受
`mode,source,item,selection,start,gold`，其中 `mode` 只能為
`intro|source|items|dest_prompt|dest`。入口必須先以
`FD2_SHOT_PARTY_BINDING` 建立完整 typed/raw party，再依序呼叫 production
`setupNativeShopTransfer`、來源 roster、物品清單與目的 roster owner。`source`與
`selection` 都是 `partyJoinOrder` 中的索引；`item` 只能選取該來源依 raw signed
flag 投影後的實際 compact item。禁止注入姓名、record、item ID、背包、
畫面或名冊像素。非法 window、缺 raw provenance、缺資源或合成器拒絕時，
所有公開狀態必須原子不變。

原版與重製以 320×200 raw RGB 整幀比較，保存輸入時間線、雜湊、AE 與限制。
第一批穩定幀不能外推 transfer mutation、self-transfer、empty/full feedback、
cancel/restore、原版 `FD2.SAV`、church caller 或未修改完整 campaign E2。

實測結果保存於
[`shop-transfer-ch02-e2.json`](../data/ui-traces/shop-transfer-ch02-e2.json)及
[`對照圖`](../figures/shop-transfer-ch02-original-vs-remake.png)。五個狀態都由
正常標題／城鎮／商店鍵盤輸入抵達：物品清單只差2像素；兩個提示各差88像素，
差異為翻頁箭頭的動畫相位；來源與目的名冊分別為 `AE=1391`、`AE=321`，差異
集中在角色小圖動畫相位。可見文字、名冊、物品、效果、價格與幾何一致，但
沒有同步原版動畫 tick，故裁決為 `PLAYER-E2 route-patched partial`，不可寫成
整幀相同或未修改一般玩家 E2。

### ch02 物品轉移成功交易 E2 契約（2026-08-22）

本切片沿用上述已閉合的 `0x2F8EA`、`0x1B8E7→0x1BB8C→0x1B750` 與
兩欄 selector，不新增原版語意。原版仍只在固定雜湊的可拋棄 route-patched
副本略過手動戰鬥；進入 service3 後必須用普通鍵盤選索爾、短劍、目的角色悠妮，
並等待正式 closing／opening 完成。成功驗收至少保存：

1. 目的名冊由 selection0 按 Right 到 selection1，再按 Enter；
2. 交易後自動返回 FDTXT512 來源提示，金幣仍為0；
3. 再選索爾時，物品清單不再含短劍；
4. 再選悠妮時，原有兩件物品後追加未裝備短劍；
5. 重製端同一 transaction 經 `leaveShop→town→JSON save/load` 後，來源／目的
   compact inventory、`Equipped`、八格 raw slots／flags、能力、金幣與隊伍拓撲不變。

重製截圖入口必須接受
`mode,source,item,destination,post_source,selection,start,gold`；`mode` 只可為
`success_intro|success_items`。入口先由 `FD2_SHOT_PARTY_BINDING` 建立完整
typed/raw party，在私有候選上依序呼叫 production transfer setup、來源 item
投影、`applyNativeShopTransfer` 與返回 loop；`success_items` 再由交易後的正式來源
roster／item-list owner 選取 `post_source`。禁止直接改背包、flags、能力、姓名、
物品或像素；任一索引、raw projection、資源或 compositor 拒絕時，公開 `Game`
必須原子不變。

此證據只涵蓋一筆 ch02 索爾→悠妮的成功交易與重製 JSON 邊界；不可外推
self-transfer、empty/full、取消／restore、church caller、原版 `FD2.SAV`、其他章節
或未修改完整 campaign E2。動畫相位仍須以實際 AE 誠實記錄，不為追逐 tick 猜改
renderer。

實測證據保存於
[`shop-transfer-success-ch02-e2.json`](../data/ui-traces/shop-transfer-success-ch02-e2.json)
及[`對照圖`](../figures/shop-transfer-success-ch02-original-vs-remake.png)。原版由目的
名冊 selection0 按 Right 選悠妮並 Enter，返回來源提示後再選索爾，只剩皮甲與
藥草；從該物品清單按 Escape 回 loop，再選悠妮，清單為長棍、長袍、未裝備短劍。
目的名冊／返回提示／索爾結果／悠妮結果的整幀差異依序為
`AE=1391／82／2／286`，可見交易資料與幾何一致，剩餘像素是角色、翻頁箭頭或
物品選取脈動相位。正式重製測試另以同一跨角色 transaction 穿越
`leaveShop→town_ch02→JSON save/load`，證實雙方 compact/raw 背包、裝備、能力、
金幣與隊伍順序保存。裁決為 `PLAYER-E2 route-patched partial` 加重製 JSON
`RUNTIME-E1`；仍不可宣稱完整 campaign 或原版存檔 E2。

### ch02 物品轉移目的取消與自我轉移契約（2026-08-22）

ch02 四名實際 party record 都至少有兩件物品，因此本切片不得把任何角色直接
注入成空背包。先關閉兩條由現況普通輸入直接可達的分支：

1. **目的取消**：索爾→短劍→目的提示→目的名冊後按 Escape；必須先播放正式
   五幀 roster closing 與來源還原，再開六幀 FDTXT512，背包、裝備、能力與金幣
   全部不變。輸入端與測試必須共用同一個取消 owner，不可讓測試直接寫 mode。
2. **自我轉移**：同一路徑在目的名冊直接 Enter 索爾。正式
   `applyNativeShopTransfer(sourceID)` 必須以同一 unit clone 執行 raw
   remove→append，再 `RecomputeEquipment`；短劍成為未裝備尾項，索爾物品順序由
   短劍／皮甲／藥草變成皮甲／藥草／短劍，金幣不變，完成後返回來源 loop。

原版以固定雜湊 route-patched 副本的普通鍵盤分別重播，重製畫面則只可使用
production owner：取消後的提示沿用無 mutation 的正式 compositor；自我轉移後
清單沿用 `FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE`，且 destination 必須等於 source。
兩條都需保存輸入時間線、320×200 raw RGB、AE 與限制。

這仍不證明 empty/full、跨 caller、原版 `FD2.SAV`、其他章節或未修改完整 campaign。
empty 必須由可追溯的多筆正常交易或合法 raw 前置狀態取得；full 必須有八個非負
raw flags。不得為了截圖直接清空或填滿背包。

重製端實作結果為 `RUNTIME-E1`：目的名冊 Escape 現只由
`beginNativeShopTransferDestinationCancel` 擁有，成功預檢五幀收合後才發布工作，
收合完成才呼叫既有來源 loop 建立六幀 FDTXT512；預檢失敗不再直接跳過動畫。
原始資產整合回歸證實取消前後角色、背包、裝備、能力與金幣完全不變，且錯誤
mode 不能啟動此 owner。取消返回後再沿正式 source→items→destination owner 選
來源本人，既有 raw remove→append／重算仍產生未裝備尾項。這批未新增 DOSBox
畫面，因此 self／destination-cancel 仍只到重製端 E1；上列原版同狀態 E2 gate
與 empty／full gate 均保留。

正常輸入回歸不得再直接寫 `nativeShopMode` 或呼叫 transaction helper。service3 的
production adapter 必須先把 Ebiten 的 Enter／Escape／方向鍵轉成具型別
`nativeShopTransferInput`，再由同一 consumer 驅動提示、來源名冊、物品名冊、目的
名冊、empty／full、自我轉移與目的取消。測試只能呼叫這個具型別輸入 consumer，且
每個 opening／closing／restore 工作都要經 Draw acknowledgment 完成後才送下一個
輸入。這能證明正式狀態機可達與交易原子性；它仍是重製端 `RUNTIME-E1`，不能取代
上述未修改原版畫面 E2。

### 標題 LOAD 到原版章節槽的正式確認契約（2026-08-22）

標題四槽 selector 的 Enter／Space 必須只呼叫一個正式確認 owner。該 owner 先以
`nativeLoadSlotConfirmable` 驗證 envelope／checksum／空槽，再依來源分派原版
`FD2.SAV` 或重製 JSON；只有完整還原成功才離開 `loadslots`。空槽、竄改 envelope、
不支援章節、roster／identity 分歧或戰間節點進入失敗時，必須留在四槽畫面並顯示
錯誤，不得把標題 phase 誤設為遊戲中。

原版槽成功的重製端回歸至少要從 selector owner 消費 checksum-valid fixture，驗證
正確 `town/preparation` node、chapter、gold、typed/raw party、join order、HUD gate，
並清除舊 battle state／dialogue／selection。竄改 fixture 則要驗證 phase、campaign、
gold、party、battle state 與 handler chapter 全部原子不變。合成有效槽只證明
`RUNTIME-E1`；未修改原版由酒店／整備寫出的有效 `FD2.SAV` 與正常玩家 LOAD
仍是獨立 E2 gate。

重製端結果已達上述 `RUNTIME-E1`：`confirmTitleLoadSlot` 現是 Enter／Space 共用
owner；checksum-valid 合成槽由 `FD2_NATIVE_SAVE` 經正式 selector 分派到
`town_ch02`，一次發布悠妮 typed/raw record、join order、789 金幣、chapter1 與
HUD gate，並清除舊 battle state／selection。竄改 envelope 則留在 `loadslots`，
campaign、gold、party、battle state 與 handler chapter 均不變，且不再把 checksum
失敗誤報為一般空槽。這仍不是未修改原版有效槽 E2。

The `0x318ad` cap gate is now explicit in
`fdother.NativePreparationPartyLimit`: raw global `[0x53c03] <= 0x1a` yields
15, while values greater than `0x1a` yield 19. The adapter accepts a native
index rather than a human-facing chapter number, preventing a chapter-label
conversion from silently changing the original boundary.

The outer owner at `0x2d093` is essential to that interpretation. Town option
2 first presents FDTXT index `0x201` (“要進入戰場嗎？”); cancellation returns
from the facility.
After acceptance, native chapter indices below `0x1b` call `0x318ad` only when
`[0x53bfb] > 0x10`, while later indices call it only when
`[0x53bfb] > 0x14`. Because `0x318ad` renders `[0x53bfb]-1` selectable records,
these are exactly the 15/19 selectable-member boundaries. Smaller rosters skip
the deployment selector entirely. When selection is required, `0x318c7`
zeroes all 30 flags; the old remake policy that preselected the first 15/19
members was therefore wrong. A zero return from `0x318ad` cancels the facility;
only its accepted final confirmation departs. The editable campaign node now
stores an explicit cancellation target for town-backed preparation nodes.

IDA 在 `sub_320FC` 的直接指令進一步修正部署模型：目的索引從1開始，selection
byte `i` 讀取 persistent record `i+1`，目的 record0 從未被覆寫。因此 quota
不包含固定 record0：一般戰鬥上場 `1+15=16` 人，後期路徑則為 `1+19=20` 人。
舊重製錯把 record0 放入 `prepIDs`，消耗一個 quota，最多只能建立15／19筆戰場
玩家記錄。現在 `partyDeploy` 只保存可選 records，建立戰鬥時再由
`battlePartyMembers` 加入固定的 `partyJoinOrder[0]`。證據見
[`fd2_preparation_fixed_record_ida.txt`](../data/ida/fd2_preparation_fixed_record_ida.txt)。

The preparation-only branch at `0x2cad7` is different and must not share the
town prompt. A nonzero `0x526b9[index]` displays FDTXT index `0x19a`
(“要記錄戰況嗎？”); accepting invokes `0x30012(0)`, while declining skips the
save call. Both arms then enter `0x318ad`, and a zero return loops back into a
fresh selection pass. The editable nodes therefore use the battle-entry prompt
plus a town cancellation target only for town-backed routes; preparation-only
routes retain the save prompt and no town target.

The first full `0x31e80` trace narrows the neighboring UI contract: it reads
the caller-owned 30-byte selection table (`[selection+slot]`), counts selected
entries through `0x320ce`, and chooses the selected/unselected indexed blit
branch (`0x4deda` versus `0x4de56`) for each roster row. This body shows no
write to the selection table or persistent roster; it is a preview/presentation
consumer, not the Enter/toggle mutation primitive. The remake must therefore
keep `partyDeploy` mutation separate from this raw renderer boundary.

The preparation input wait loop is a separate raw boundary at `0x32004`,
called by `0x31a29`. It polls `0x10620`; when the DOS key word changes it
redraws through `0x31e80`, otherwise it reads the two-byte record at
`0x53a8d/0x53a8e` via `0x36d98`. The verified return-byte branches are
extended `0xe0/0x52` to `0x1c`, `[0x53a8d]==0x20` to `0x1c`, and—only
when neither earlier branch applies—`[0x53a8e]==0x53` to `1`, with the
helper's seeded default `0x10` otherwise.
The caller treats return `1` and `0x1c` as raw branch values before invoking
`0x320ce` and `0x320fc`; the remake captures only this byte contract in
`NormalizeNativePreparationKey` and does not assign key names, roster
mutation, or renderer semantics.

### Church service selector input/transition boundary (IDA E0, 2026-07-27)

Official IDA 9.4 decompilation closes the previously missing selector edge:
`0x3072f` calls `0x2d669(0)` to open the church menu, then `0x2d7bd()` to read the
selection. `0x2d7bd` accepts raw scancodes `75` (left) and `77` (right), updates
`[0x53c57]` with four-entry wrap (`0→3`, `3→0`), returns `1` on Enter/Space
(raw `28`/`57`), and returns `-1` on Escape (`1`). It does not use the up/down
bounded list contract used by character selection. After confirmation, the
caller dispatches raw selection `0→0x2ffa5`, `1→0x2f8ea`, `2→0x30dc3`, and
`3→0x31385`; these remain address-level service branches unless their own
callee semantics are independently proven.

`0x2d669` is the indexed church-menu transition: it snapshots a 64000-byte
buffer, clears a 104×20 region at x=201, y=169 with byte `0x4a`, then performs
four direction-dependent cell blits for each of four passes. Official IDA
recheck fixes their provenance as FDOTHER#14 LMI1 entries 3/5/7/9, all 24×20,
at base `(240,169)`. Both copied offset banks at `0x526da` and `0x526ea` are
the signed sequence `[-39,-13,13,39]`; the transition uses divisor `4-j` while
opening (`a1==0`) and `j+1` while closing. Each pass restores the cleared
snapshot, blits with transparent `0x4e9e4` at stride `0x140`, then copies the
frame to VGA. Contrary to the earlier direction assertion, only closing
(`a1!=0`) restores the cleared snapshot after its fourth presented pass;
opening leaves its fourth expanded frame visible.

`0x2d85f(0)` owns the steady mode-zero animation. It uses the paired
FDOTHER#14 cells `3/4,5/6,7/8,9/10`; all non-selected entries use the first
cell and the selected entry uses `pair + counter/2`. The two-bit counter starts
at 2, advances modulo four when BIOS low-word delta is at least two (or the
signed word wraps), and `0x2d9fe` redraws only the selected cell. The remake
now preserves the exact clear, four-pass transition, and steady selected-cell
composition as a fail-closed indexed primitive with original-resource
regression. It is not yet a complete church scene: `0x3072f`'s DATO face,
FDTXT585/586, entry1 decorations and chapter-dependent resource state must be
materialized together before this primitive may replace the authored runtime
fallback. No cell is assigned a service label from its position.

#### 教會主選單穩定畫面擷取契約（2026-08-27）

`FD2_SHOT_CHURCH_STATE=selection,pulse,gold` 只可在正式 campaign 的
`church` 節點、`setupChurch` 已建立 `menu` 模式，且完整原版 indexed 資產已由
`loadNativeClassUIAssets` 接受後生效。`selection`限0..3、`pulse`限0..3、`gold`
限0..99999999；入口只清除尚未呈現的 opening job，設定這三個原始可見狀態，並以
正式 `composeNativeChurchMenuFrame` 預檢完整320×200畫面。任一條件不足時須回復
原狀並拒絕截圖，不得落入現代RGBA後備選單。

此入口不建立 church、party或角色，不推進campaign、不執行服務與交易，也不注入
字串、資產或像素。它只讓正常 `Game.Draw` 在固定脈動相位重播既有 production owner，
用於和原始資源oracle做同狀態比較；因此最多提升重製端`RUNTIME-E1`畫面證據，不能
取代未修改原版DOSBox的一般玩家`PLAYER-E2`。

The two raw service branches share a second selector contract. `0x2e6b8` is a
roster/list selector used by `0x2ffa5` and `0x2f8ea`: left/right move by one,
up/down move by two, movement is bounded (no wrap), and the visible window
scrolls in two-entry increments once the cursor crosses its six-entry window.
Enter/Space return `1`, while Escape returns `-1`. `0x2df6b` is the same
bounded two-column selector for a caller-supplied list count and calls the
caller renderer after movement. These helpers are input/layout evidence only;
their caller-owned list entries do not establish service names.

`0x2f8ea` then builds a caller-local list by scanning the selected runtime
record's eight inventory cells and retaining cells whose signed flag byte is
non-negative. This includes both `0x40` equipped cells and `0x00` ordinary
cells; only bit-7-set (`0x80`) reserved cells are excluded. It enters a
second `0x2e0bd`/`0x2df6b` list and then a destination roster selector.
FDTXT510/511/512 are respectively「要給誰呢？」、「沒東西了！」、
「誰的東西呢？」; together with the writer below this closes the service as
item transfer. A previous document revision incorrectly attached `0x2f4c6`
feedback and `0x2d516` amount handling to this caller; the complete `0x2f8ea`
body calls neither function and performs no gold mutation, so that assertion
is deleted.

The writer is now closed at raw level: `0x1bb8c(destination,item)` scans the
destination's eight two-byte cells, finds the first cell whose flag byte is
negative, writes flag `0` and the supplied item byte, and returns `1`; a full
destination returns `-1` without mutation. In the `0x2f8ea` topology the
source cell is removed by `0x1b8e7` before this insertion, so the proven
operation is a source-to-destination inventory transfer with an unequipped
destination cell. The item ID and higher-level menu label remain raw; the
remake exposes `TransferNativeInventoryItem` as an atomic adapter but does
not silently wire it to an unnamed church menu branch.

The remake now exposes this proven transfer topology as an explicit church
mechanics slice: `transfer_source` → `transfer_item` → `transfer_dest`, with
bounded two-column cursor movement and atomic source/destination update. Its
source eligibility uses constructor-derived raw flags when `inventory_slots`
provenance is available; legacy JSON without that provenance retains a
conservative projection and is not native parity. Malformed or missing raw
provenance remains fail-closed for the native gate.

### Church revive service boundary (IDA E0, 2026-07-28)

`0x30dc3` rebuilds its candidate array through `0x309ff`; the predicate is
exactly `0x3453e(index) == 1`, i.e. roster record byte `+5` bit 0. HP,
`OnField`, and other normalized projections are not substitutes when raw
provenance is absent. `0x30a47` renders at most three rows selected by the
stateful `0x30c22` viewport. Each row contains the map sprite, FDTXT
`identity+1`, race `+140`, raw class `+150`, currency cell 15, and a five-digit
fee. The fee is `word_52669[record+0x20] * record+0x21`; no minimum level is
invented.

The dialogue branch is not the same lifecycle as class change. FDTXT590 uses
FFFC for the selected name, FFFA for the decimal fee, and FFFE for a 19-pixel
soft newline. After confirmation `0x197e5` closes only the YES/NO cells in four
frames. On insufficient gold, the caller writes FDTXT504 at VGA `(12,157)` in
the still-open question box, calls `0x16c57(1)` to wait with its marker, then
calls `0x2d31b` for the five-frame dialogue close. With no candidates it opens
FDTXT588, waits through `0x16c57(0)`, closes, and returns. The earlier
class-derived assertion that every revive confirmation performs an immediate
four-plus-five-frame close is deleted.

The remake implements the candidate list, dynamic confirmation, no-candidate,
and insufficient-gold indexed lifecycles with original-resource regression.
On success the hub selector is still 4, so `0x2f4c6` deterministically takes
case 4. It sequentially transparent-blits FDOTHER#14 entries 23 through 31 at
literal VGA `(147,32)`, waiting two BIOS ticks after each; it does not restore
the background between frames. It then applies baseline-derived DAC deltas
`0,2,...,62` and `62,60,...,0`, each with a 4ms delay. The intervening
`0x17aa9(10)` and trailing `0x17aa9(5)` wait against the helper's previous BIOS
latch, so their remaining duration is the latch interval minus the preceding
32×4ms DAC loop—not an additional ten/five-tick hold. Finally DATO mode 0 is
restored at `(118,4)`.

This pixel/palette sequence is now a monotonic indexed runtime timeline; its
zero-duration final portrait restore must be presented before control returns.
The two surrounding calls are `sub_25977(17,1)` and
`sub_25977(11,1)`. A subsequent instruction-level audit deletes the incorrect
PCM/SFX interpretation: `0x25977(track, loop_count)` loads the track-indexed
entry directly from FDMUS.DAT and passes its second argument to
`AIL_set_sequence_loop_count`. The revive branch therefore starts FDMUS track
17 once immediately before `0x2f4c6`, then starts track 11 once immediately
after the final portrait restore. `playBGMCount` now preserves both one-shot
transitions; it does not route them through the unrelated FDOTHER#31 UI SFX
bank.

The indexed runtime now follows the caller lifecycle rather than the earlier
authored stack. Source and destination use the shared six-entry roster. The
middle `0x2dc55(mode=1)` panel uses FDOTHER#14 entry16 and raw cell15; each
visible item uses columns at x=`10/158`, rows y=`119+26r`, FDTXT `181+itemID`,
category cells59/60/61, stat cells64..67 (or frame41), and a five-digit
`(3*word[itemRow+19])>>2` field with digit base119. Its viewport is stateful
and even, with six opening and five closing frames plus source restore.
Escaping either the item or destination selector returns to the source roster;
success returns directly to the source loop. A full destination does not return
silently: after the destination roster closes, `0x2f8ea` stores
`destination[+8]+1` as the dynamic name, selects FDTXT506 through
`word_5265f[hubSelector=4]`, opens the dialogue in six frames, expands its
leading FFFC with that name, waits through `0x16c57(1)`, closes in five frames,
then returns to the source roster. The runtime now preserves this lifecycle and
uses the exact eight raw inventory flags; missing flags or native identity fail
closed rather than projecting a normalized full state. The deterministic
original-resource oracle is
[`native-transfer-full-indexed.png`](../figures/native-transfer-full-indexed.png).

### 商店裝備／轉移返回城鎮的 JSON 存讀檔契約（2026-08-22）

本節不新增原版語意，而是把上方已閉合的正式交易擁有者（owner）接到重製自有 JSON
節點邊界。原版獨立裝備由 `0x2F883` 進入角色／物品面板，成功時以
`0x1C142→0x1B750` 更新八格裝備旗標與衍生能力；共用轉移 owner `0x2F8EA`
依 `0x1B8E7(source)→0x1BB8C(destination,item)→0x1B750(source)` 完成交易，
不寫金幣。主證據仍是本節前文與
[`fd2_runtime_equipment_recalc_1b750_ida.txt`](../data/fd2_runtime_equipment_recalc_1b750_ida.txt)，
不由存檔測試反向宣稱新的原版 ABI。

正式重製端契約如下：

1. 測試必須呼叫 `applyNativeShopEquipSelection` 與
   `applyNativeShopTransfer`，不得直接改寫 `partyRoster` 來冒充交易。
2. 成功交易必須經 `leaveShop` 返回 campaign authoring 指定的 town；只有 town
   節點才可寫入重製 JSON。存檔需保存緊密背包投影（compact inventory）、`Equipped`、八格
   `InventorySlots`／`NativeInventoryFlags`、裝備基礎值、重算後能力、名冊成員、
   加入順序、部署、金幣、章節與 campaign cursor。
3. 清空記憶中的持續隊伍後再讀檔，必須重建同一交易結果；裝備與轉移均不得因
   JSON round-trip 改變 raw 八格拓撲或衍生能力。
4. 商店選擇器（selector）、待提交 unit／gold、購買／賣出／裝備／轉移游標與列表、
   索引轉場（indexed transition）工作、暫存 item panel、舊 shop variant 等都不是節點邊界
   狀態。`loadGameFromSlot` 必須在 `enterNode` 前清除；即使讀檔前停在另一個
   商店子畫面，也不可污染還原後 town。
5. 本切片通過時只提升為重製 JSON 的 `RUNTIME-E1`。它不證明原版四槽
   `FD2.SAV` 位元組相容性（byte compatibility）、商店子面板（child panel）的 DOSBox E2，或所有章節
   商店均已完成一般玩家驗收。

### 商店購買／賣出返回城鎮的 JSON 存讀檔契約（2026-08-22）

本契約沿用上方已證實的交易順序。購買必須由 `stageNativeShopPurchase` 先以
`0x1BB8C` 拓撲發布 staged unit，跑完 variant-specific `0x2F4C6` 成功演出後，
才由 `0x2D516` 對應的金幣滾動擁有者提交扣款；賣出必須由
`beginNativeShopSellSuccess` 預檢深複本，跑完同一成功演出後，再依
`0x2D3FF→0x1B8E7→0x1B750` 順序發布金幣與名冊。確認框或成功演出開始都不是
可存檔的交易完成點。

兩條成功路徑各自必須在正式提交 callback 完成後，經 `leaveShop` 返回 town，
再寫入重製 JSON。冷讀檔後，購買需同時保存扣款後金額、插入物品、原始八格
位置與未裝備旗標；賣出需保存加款後金額、左移後緊密背包、尾格 `0x80` 空位
旗標、`0xFF` 正規化 item byte 與重算後能力。測試需使用正式 production owner，
不可用 `ReserveGood`／`SellNativeSlot` 的孤立規則測試代替。此結果仍只屬重製
JSON `RUNTIME-E1`，不提升原版 `FD2.SAV` 或一般玩家商店 E2。

The other raw branch, `0x2ffa5 → 0x17aed`, is a separate boundary. Direct
instruction decoding fixes `0x17aed` as a one-argument function; an apparent
second Hex-Rays argument was a decompiler artifact. Its body
allocates/copies three 64000-byte indexed buffers, calls `0x17e0b` to stage the
selected record, calls `0x16c57(0)` for the input wait, conditionally renders
the command/overlay path through `0x1ceed`, and executes repeated buffer
restore/redraw passes. The body contains no direct persistent roster,
inventory, gold, HP, or class writer. This rejects the previous "ability
service" wording. Data flow now supports the narrower name character
information/status presentation: `0x17e0b(actor)` builds the item/status panel,
then `0x1c269(actor,0)` gates an optional same-actor command/MP overlay rendered
by `0x1ceed(actor,-1,...)`. Instruction decoding confirms all three calls reuse
the single stack actor argument; the apparent Hex-Rays second parameter is an
artifact. The remake wires the caller-owned roster as FDOTHER#14 entry16 at
`(5,112)`, six visible
entries in two columns, FDICON at `(14+132c,117+26r)`, name at
`(40+132c,121+26r)`, selected/unselected palette `201/205`, shadow `76`,
bounded `±1/±2` input, six opening frames, five closing frames, then source
restore. Selecting an actor now runs the complete read-only presentation:
`0x17eef/0x17fc0+0x184c0(actor,-1)` opens in frames `11→0`; the first key wait
either closes immediately when the 40-bit command list is empty, or performs
seven bottom-panel close frames `0→6` followed by seven command-panel open
frames `6→0`. `0x1ceed(actor,-1)` renders FDTXT `441+commandID`, palette205,
FDOTHER#5 raw cell92 and the record `+5` MP cost with digit base42. The second
key wait closes frames `0→11`, restores the church source, and reopens the
roster. This service is presentation-only and performs no mutation; command
effects/targets remain the separate UI-03 execution workstream.

### 5.2 Native campaign loop ordering（E0，IDA 9.4）

IDA 對 `0x25DE5` 的直接控制流固定了可編輯戰役圖必須保存的外層順序。
`sub_25EBB` 完成標題／章節前置流程並回傳 0 後，main 才呼叫
`sub_117E7` 共享戰鬥控制器；
`[0x53ECC]==1` 時固定呼叫 `0x22E5C`，清除 pending 後退出內層戰役迴圈，再由保留的 EDI=0 返回外層標題（詳 §5.2.1）。
`0x22E5C` 的函式體只證實它載入 `FDOTHER.DAT` 資源 #79，做兩次呈現與
固定 tick；函式不讀章節索引。因此舊稱「第 1 章專屬世界地圖／中場」
缺少直接證據，已撤回。`[0x53ECC]==2` 時先停止 BGM，呼叫章節索引的
戰後處理器表 `funcs_25E23[dword_53C03]`，之後才呼叫 `sub_2CAD7()`。
若 `sub_2CAD7()` 回傳非零，迴圈走終止／返回路徑；只有回傳零時才呼叫
第二張章節索引表 `funcs_25E3A[dword_53C03]`，選擇
`byte_51E63[dword_53C03]` 作為後續 BGM，清除 pending 並恢復 driver。
表格各 entry 與 `0x2CAD7` 的玩家可見選單名稱仍是獨立證據工作，但此順序
已足以拒絕任何泛化的 `battle → next battle` 捷徑。重製轉場必須在下一戰
節點前保留明確的戰後處理器／選單 gate，即使高階節點名稱仍未閉合。


### 5.2.1 第十二章敗北返回標題契約

狀態：READY（2026-10-01，Issue #47）。DRAFT 審查已核對固定 EXE 身分、main
原始分支／暫存器、#79 呈現體、標題完整入口及 START consumer；尚未宣稱 CONFORMED。
主證據：[有限 IDA 匯出](../data/ida/fd2_pending_code1_return_title_20261001.json)。
FD2.EXE 357074 bytes，MD5 b97caf2239a27a896069d03549d96e1e，
SHA-256 222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f；
工具 IDA Pro 9.4、位址空間 IDA LE linear。資源 #79 身分及幾何沿用
[既有主證據](../data/ida/fd2_pending_code1_fdother79_ida.txt)；原始檔保持唯讀。

範圍：只將正式第十二章的已驗證敗北結果接到原版 pending=1 呈現與回標題。
其他章 pending producer 不因本契約自動取得敗北名稱或新的規則。
可編輯 battle 節點以 native_defeat_return_title 指定 handler=0x22e5c、resource=79、
return=full_title_sequence；與 on_lose 互斥。載入與 runtime 均拒絕未知組合。

已證實順序：停止 BGM → 等1 BIOS tick → 0x1F882 淡出（delta 0..63，各2ms）→
載入 #79 → 清 320×200 索引畫面 → 畫第0幀 → 0x1F525 淡入
（delta 64..0，各2ms）→ 等9 BIOS ticks → 在同一底圖疊第1幀 → 等36 BIOS ticks →
釋放 #79 → BGM18／完整標題序列。沒有 Enter、Escape 或任意鍵確認／略過；
提示期間阻擋一般戰鬥輸入，固定停留從畫面已呈現開始計算。色盤沿用進入時的戰場
baseline，不把 #79 猜成自帶色盤。原版 BIOS tick 採既有 nativeBIOSTickPeriod；
Ebiten 色盤每一步等待繪圖確認，在60Hz會延長亞幀2ms，屬來源約束近似，
不宣稱逐週期或同硬體 wall-clock。

垂直鏈：既有分離 #79 清冊／解析器 → 具型別呈現計畫 → 正式 Game 敗北 owner →
原生索引畫面／完整標題 → START、LOAD、CONTINUE。所有資產（含重新載入的完整
標題 ANI）成功預檢後才停止原戰鬥；缺件、無 DAC／底圖、未知設定均失敗即關閉，
不可退回自訂再戰或文字提示。返回標題清除戰鬥暫存演出，不寫 FD2.SAV。
START 必須重新建立戰役起點、清舊持續名冊／金幣／原生槽基底，執行既有章0
前置節點；不能只關閉標題。LOAD／CONTINUE 沿用原子讀檔入口，不重建新遊戲。

驗收（重製內部）：從正式 checkResult 啟動；逐畫面確認次序／停留／輸入阻擋，
兩幀合成保留未覆蓋像素；缺素材不發布部分狀態；回標題後 START 到章0，
LOAD／CONTINUE 不受舊敗北暫存狀態污染；存檔 bytes 不因敗北改寫。

原版驗收：受版控 ch12-defeat.jsonl、建構槽政策114、章內正常鍵盤到NPC敗北，
不鎖血、不清場；dosgolem 正式 oracle 重生 #79 第0幀、第1幀與回標題呼叫鏈，
重製使用同一槽／固定亂數條件，比較同狀態有限呈現。建構槽限制保留在收據；
不宣稱自然難度、傷害或全標題逐幀 E2。分離原版素材留私人包，本公開庫僅保存
規則、工具、來源／輸出雜湊及已授權的有限總覽證據。


### 5.2.2 玩家返回單位索引的經驗累計邊界

READY（2026-10-01，Issue #55）。DRAFT 審查已比對 0x118BC 的 -1 分支、
0x118DA 指標計算、0x118EE 的清零 bytes，與其後原生陣營／已行動／麻痺判定。
輸入身分／工具／位址基準同 §5.2.1；主證據同有限 IDA 匯出的
player-record-selection-exp-reset claim，另回查 #48 的完整經驗全域交叉參照。

已證實：玩家地圖 Enter 在沒有既有選取的狀態返回原生單位索引時，立即將
State.NativeExperienceAccumulator 清零，早於檢視或可行動判定。空地打開系統
指令環（0x12C0D 返回 -1）不抵達該清零；攻擊目標確認、AI 與正在移動的單位不屬
此入口。相容作者單位沒有原生 +6 來源時不宣稱同一 ABI。

垂直鏈：已解出的 [0x53EC8] writer → 原生記錄來源 → 正式 confirm owner →
檢視／選取／待機 → 下一個友軍／敵軍階段的既有經驗 consumer。不改正式存檔格式、
EXP／傷害／成長公式或戰役規則。測試需涵蓋原生己方已行動、敵軍、麻痺與空地；
同一建構槽、同一玩家動作及決策點受控 RNG 重跑 #47 敗北，不注入死亡、不重擲。
完成只限狀態轉移與敗北呈現，保留114限制，不宣稱自然難度／傷害／存活 E2。

### 5.2.3 原生人工智慧候選地形與低分比較

READY（2026-10-01，Issue #55／#56）。DRAFT 審查已核對固定 FD2.EXE 的
IDA Pro 9.4 原始分支、運算元與 bytes；主證據為
[物理候選窄匯出](../data/ida/fd2_ai_physical_target_terrain_20261001.json)。

actor 地形取候選目的地；target 地形取 target 原始記錄 +0/+1。兩者在
0x14237 評分器均以 sub_1F183 **非零**為套用閘門，保留原版與 0x29F72
傷害公式不同的條件，不猜測這項差異的戰術意圖。typed resolver 只修改
target 地形座標來源，不能搬動單位或改寫能力、HP、骰序與存檔格式。

0x1458F 的 <=2 分支將 priority 設為0後繼續，並非拒絕；>2 的基本 priority
才為8。其後 >target HP 仍乘2並升18，反擊與身份加權保持原算式。比較初值
固定0/0，故 priority0 的非正分不會選中，正分可以選中；同分保留先枚舉者。
測試必須涵蓋三種 priority、低分後的 HP／反擊加權、初值與穩定同分，
以及飛行 target 在不同候選地形時仍讀自己格子的例子。

正常章重播以既有固定槽、相同玩家動作及決策點受控 RNG 驗證正式 planner
消費結果。114 的建構槽限制仍適用；本切片只驗證 caller 狀態、候選落點與
敗北入口，不擴張為自然存活／難度或逐週期亂數一致聲明。

## 6. Reverse-engineering re-audit workstreams

### 6.0 Runtime/UI boundary（2026-07-26 audit）

現有 Ebiten runtime 已具地圖、游標、單位 HUD、四向 action shell、legacy spell list、dialog、town/shop/
church/preparation 與 save/load；這是 E1 playable shell，不是「UI 尚未存在」，也不是 original renderer。
`57-ui-evidence-matrix.md` 將它分成 UI-01…UI-12：其中 native command grid 的 layout/input/raw mask 有 E0
slice，但 item use、native target/effect、indexed transition、`unit_present`、four-slot native save UI 及大部分
DOSBox pixel differential 仍未閉合。所有文件提到 legacy `CastArea`、ring 或 `spell.json` 時，均只可稱
normalized/editable approximation，不能用來提升 native command 的完成度。

SDD 通過後按以下順序重審，不先補 renderer 猜測：

1. **Boot/menu/UI dispatch**：以 Ghidra/IDA 建立 call graph、keyboard scan、menu item table、resource loader；Docker Capstone 只作可重跑交叉驗證。
2. **Resource provenance**：把 FDOTHER/FDTXT/DATO/FIGANI/TAI/FDFIELD 的 loader、entry、palette、stride、clip 寫成 machine-readable bindings，並與 UI contract 對應。
   `0x22253` 會載入 FDOTHER immediate `0x51`（十進位 **81**）的 nested `LLLLLL` entry（outer 18710 bytes、directory first-word `0x12`；nested payload #1 為 9782 bytes），但完整 stack-slot trace 顯示此 local pointer 不傳入 `0x22470`／`0x22547`／`0x22656`，尾端只 free；它是 resource lifetime，**不是** pixel/frame source。`0x11eee` 是背景／tile redraw；boot 載入 FDOTHER #3 到 `0x53a6d`。FDOTHER #6 是 230-entry `LMI1` bank：`0x22470` 先以 entries `0x72..0x7c` 做 **11** 次 LMI present/tick（#0x72=12×21，#0x73..0x7b=20×22，+0x1f6=#0x7c=24×23）；`0x22547` 再倒序 #3 entries5→0 做 **6** 次 10ms remap present＋2 ticks；最後 `0x22656` 以 #3 entries0→9 做 **10** 次 remap present/tick，合計 27 次 present。其共用 compositor `0x22046` 有六個靜態 caller，並非只屬於 unit presentation：它兩次呼 `0x219ad`，後者以 `sqrt(radius²-dy²)*scale/10` 的 scanline span 作 in-place LUT remap；接著自身對第二個矩形範圍做同一 LUT remap。重新映射六個參數也更正舊斷言：unit-present 的 radius 固定11、scale固定16；`trunc((24*[0x53abd]+15)/5)*LUTIndex` 是 first-radial/final-rectangle **startY**，不是 radius。second radial從centerY開始，final rectangle水平半徑17。`NativeUnitPresentLUTPass/Frames`已保存完整6+10 geometry；`RunNativeUnitPresentLUTFrame`並固定每frame先restore完整`0x25680` snapshot，再執行first radial→mandatory object redraw→second radial→rectangle→present，禁止錯誤累積LUT。`indexedmap`現另有exact terrain-only snapshot、object-only redraw、312×192 viewport copy，以及atomic intro/LUT frame composers。snapshot ownership已閉合為同一allocation在`0x22547`由terrain-only轉成terrain+final-LMI，contract/release共用；不再列為未知 blocker。剩餘Ebiten blocker是從目前Game狀態一致提供原版`unit+3/+4` pose/motion、selector globals/BIOS-tick call timing與中間strip-copy bridge；缺任一仍不可用normalized PNG/Dir猜值。先前6-frame schema禁止接runtime。`internal/fdother.ArchiveEntry` 僅驗證 #81 nested raw boundary，不可把它寫成 layout、音訊或 frame table。
   **2026-08-21 現況勘誤**：上段「剩餘 Ebiten blocker」是 2026-07-26
   的歷史狀態。battle-state adapter 現已嚴格取得 `unit+3/+4`、selector、
   visible cursor 與 strip bridge，並先預算全部影格再發布。**2026-08-25
   後續勘誤**：`0x33F78` story/focus caller 已接窄 `RUNTIME-E1`；目前只保留
   一般玩家路徑 E2、精確時序／音訊與其他未具 binding 的 caller，不再把此 wrapper
   owner 本身列為未接。舊六影格 schema 仍禁止接 runtime。

3. **Battle interaction**：追 action menu enable gates、weapon reach、spell inventory/targeting、end-turn 判定、HUD anchor；每一項先找 caller/data flow，再改 Go。

   Renderer boundary addendum: `0x127e0` chooses a camera-relative 24×24 object sprite and writes the current indexed buffer through either `0x4deda` (raw indexed RLE) or `0x4de56` (RLE palette-remap path). `0x127a9` then calls `0x129ec`, which performs further map/object overlay work on that same buffer. `0x129ec` iterates visible runtime units after their sprites, calls `0x12ac6` for the unit cell and its upper neighbour, and during a nonzero `unit+4` movement offset redraws one pose-dependent neighbour. `0x12ac6` only draws field entries whose resolved tile flag has bit 7 set, to `buffer+0x8088+(y-cameraY)*24*456+(x-cameraX)*24`; bit `0x08` adds `2*flip`, and its FDSHAP descriptor lookup is deliberately the offset-table entry `index+1` (`base+0x0a`). Its raw/alternate tile branch depends on the field entry's byte `+3`. The alternate `0x4dd52` branch is now closed as the same 24×24 four-mode RLE decoder with an explicit caller-supplied 256-entry index table, not an unknown visual effect. Loader `0x10937..0x1096f` obtains the image descriptor base `0x53a5d` and flag table `0x53a69` as the selected FDSHAP even/odd resource pair via `0x111ba`. `0x12ac6` selects its FDOTHER #3 LUT through the same `0x51a97[0x53c1f]` terrain phase table as `0x11eee`; that selector is closed. This is evidence for a foreground-terrain occlusion layer, not merely a redraw marker. The full scheduler remains incomplete, so an Ebiten adapter cannot claim native presentation.

   Asset boundary correction: FDSHAP four-mode decoding retains a separate opacity mask, and `export_engine_assets.py` writes RGBA `tileset.png` for the raw `0x4deda` preview path (opaque index 0 remains opaque). This is **not** a universal native compositor: `0x11eee` selects raw iff composition entry byte `+3==0xff`; otherwise `0x4dcc6` maps opaque source indices through a supplied LUT and, critically, maps mode-3 spans from the existing destination pixel through that LUT. The exporter preserves serialized `native_tile_blit_modes` only as FDFIELD provenance. It is not live renderer state: `0x4dbfc` overwrites every runtime byte+3 with `0xff`, then `0x14818` writes remaining-budget bytes for the active target grid and `0x122dc` mode6 clears selected cells. The compositor must not substitute the archive zeroes, alpha, or normalized highlighting for that lifecycle.

   Native terrain-frame contract: for each visible FDFIELD composition cell, `0x11eee` masks the tile ID to 10 bits and reads the selected FDSHAP terrain-control byte. Frame selection is priority-ordered: bit `0x08` adds `2*flip(0x53a40)`; otherwise bit `0x10` adds truncating `0x3c0b/2`; otherwise bit `0x04` adds `flip(0x53a40)`; otherwise it uses the base tile. It then performs the raw/LUT branch above. These are raw flag semantics only—names such as water/fire animation are not inferred.

   `fdicon.NativeTerrainFrameIndex` is the strict pure form of that selector: it accepts only a 10-bit tile and flip 0/1, preserves the native priority and signed toward-zero division, and returns a descriptor index rather than a rendered image.

   `fdicon.Bank.BlitNativeTerrainCell` composes the verified single-cell path: it selects the FDSHAP descriptor index, then uses raw `0x4deda` only for FDFIELD entry byte `+3==0xff` or `BlitLUT` otherwise. Its regression covers both branches and the mode-3 destination remap. It deliberately has no camera loop, LUT-phase selection or `0x129ec` foreground pass.

   `fdicon.Bank.BlitNativeTerrainRegion` now supplies the corresponding pure `0x11eee` row-major visible-cell pass. It accepts raw composition cells, the raw four-byte-per-tile FDSHAP control table, map origin and explicit destination/LUT; it validates map/control bounds before calling the single-cell compositor. `0x11cac` establishes the normal caller ABI as destination `buffer+0x8088`, stride 456, width 13, height 8, camera X/Y, followed by range overlay, unit layer, then foreground overlay. The pure region adapter does not schedule those later passes.

   Native overlay/selection-selector contract: `[0x51a83]` must not be modelled as a `0..5` GUI range enum. Official IDA data xrefs are retained in `docs/data/ida/fd2_51a83_xrefs.txt`. `0x122dc` dispatches values 1..5 to an **ordered** table of `0x126f7(x,y,descriptor)` calls; `fdother.NativeRangeOverlayPlacements` preserves all 1/1/5/13/21 calls respectively, including the value-3 centre descriptor `14` and value-5 repeated coordinates with distinct descriptors. Setup `0x10483` writes zero immediately before `0x11cac(1)`, so zero is an exact transient opening no-op; after the opening presentation, `0x105eb` calls `0x11cac(0)` and `0x1060c` writes the persistent interactive selector one. Value6 is not a draw table: it clears FDFIELD selected-cell byte+3. However, values above6 are valid runtime state: `0x15140/0x153b1/0x1bd14/0x1d188` zero-extend command/item record bytes and add two, and the verified spell table has `range=5/7/9`, producing selectors7/9/11. `0x122dc` draws nothing for these values, while `0x115b6` still passes `selector-1` into `0x14742` target legality. Therefore rendering and target validation share the raw dword but have different domains. `MaterializeNativeMapRangeMode` preserves the observed full `0..0x101` writer range; editable campaign state is restricted to the proven persistent selector one. The old `0..5` bound, persistent-selector-zero claim and doc37's “battle-message index” assertion are withdrawn.

   Steady-frame scheduler boundary: `indexedmap.ComposeFrame` is the first executable owner of the recovered normal order `terrain → range → unit → foreground → HUD → 0x11eb0 copy`. It requires an explicit HUD callback; omitting it fails before mutation, so callers cannot accidentally present a frame that skipped the native HUD position. `ComposeNativeFrame` is the non-approximation form: it binds `NativeFrameInput`'s recovered HUD resources/raw input directly to that position. Both compose into a private 456-stride work clone and only commit work/VGA after all layers and HUD succeed. **2026-07-28 correction:** direct Capstone at `0x11d12..0x11d36` proves width `0x138=312`, height `0xc0=192`, destination `0xA0504`, destination stride `0x140=320`; the copied viewport therefore occupies VGA `(4,4)..(315,195)`, not a 320×192 block at `(0,0)`. The compositor and regression now preserve the four-pixel border.

   `fdicon.NativeForegroundRedrawEligible` plus `NativeForegroundRedrawCells` are the corresponding pure `0x129ec` schedule primitives. A slot must pass the caller-specific raw `record+5 bit0` predicate and the raw `0x1f183` gate: `unit+7==0x1c` passes; other `unit+7` values are excluded for class `0x13` or race `4/5` (these values are deliberately not given visual/gameplay names). This corrects an earlier mistaken use of the word “group”: map sprite group is `unit+2`, not this field. Eligible slots then preserve the exact ordered calls `(x,y)`, `(x,y-1)`, then only for nonzero `unit+4` one neighbour selected by pose: 0→`(x,y+1)`, 1→`(x-1,y)`, 2→`(x,y-2)`, all other values→`(x+1,y)`. The coordinate helper intentionally returns off-map coordinates too, because native `0x12ac6` performs its own visibility/bounds gate. Neither primitive invokes a GUI renderer.

   Unit-present snapshot ownership correction (2026-07-27): `0x22253`
   allocates only one `0x25680` work snapshot. It first contains terrain-only
   output and is restored before each of the 11 intro LMI frames. At entry to
   `0x22547`, native blits final intro entry `#0x7c` into that same allocation
   once. Every one of the six contract and ten release LUT frames then restores
   this shared terrain+final-LMI snapshot. The coordinate rewrite and
   intervening strip-copy bridge mutate other state/buffers, not the snapshot.
   `ComposeNativeUnitPresentLUTSnapshot` now preserves this atomic phase
   boundary; the earlier allowance for unrelated contract/release snapshots
   is withdrawn.

   Unit-present bridge correction (2026-07-27): the often quoted “27
   presents” counts only full-viewport `0x11eb0` calls. After contract,
   `0x22547` returns FDOTHER #3 entry0 pointer+1; `0x22253` restores the shared
   snapshot and uses that LUT for one bridge-only `0x22046` remap/object
   redraw without `0x11eb0`. It then calls memmove
   `0x373c4(dest,src,24)` once per row from 456-stride work buffer to
   320-stride VGA and delays 10ms after every row. If targetY equals cameraY
   it copies 18 rows from the target row; otherwise it copies 24 rows beginning
   six pixels above the target. Therefore the observable schedule is 27
   full-viewport presents plus 18/24 progressive direct-VGA row writes.
   `NativeUnitPresentStripLayoutFor` and
   `RunNativeUnitPresentStripBridge` preserve exact offsets, strides,
   progressive visibility and preflighted bounds.
   `ComposeNativeUnitPresentStripBridge` binds the complete snapshot restore →
   bridge-only LUT/object redraw → direct-row sequence and intentionally never
   performs a full viewport copy.

   Bridge-LUT boundary correction: FDOTHER #3's real directory offsets are
   `0x66,0x166,0x266...`, exactly 256 bytes apart. Because `0x22547` returns
   entry0 pointer+1 while `0x22046` consumes a full 256-entry table, the bridge
   LUT is exactly `entry0[1:256] + entry1[0]`; it is not aligned LUT0 or LUT1.
   `NativeUnitPresentBridgeLUT` preserves this cross-entry view and real-archive
   regression rejects either aligned approximation.

   Five-argument caller ABI: `0x22253(unit,newX,newY,visualX,visualY)` renders
   intro/contract at the independent visual pair, then writes `newX/newY` to
   runtime record `+0/+1`, and only then runs bridge/release. Command23 first
   calls `new=0xff/0xff, visual=current` to disappear, then
   `new=visual=destination` to appear. The ending caller performs only the
   first form for unit1; scripted helpers use `new=visual`. Therefore neither
   pair should be generically renamed source/destination.
   `PlanNativeUnitPresentCall` preserves this byte ABI.

   `fdicon.Bank.BlitNativeForegroundLayer` now supplies the matching steady indexed layer. It applies those raw unit gates and schedule in roster order, then reproduces `0x12ac6`'s camera interval, foreground-control bit7, bit8 flip adjustment, `index+1` descriptor selection, `buffer+0x8088` placement, and raw versus LUT-transparent branch. It preflights the full selected set before a write. Coordinates that would index outside the supplied editable map are intentionally skipped rather than reading unchecked native memory; that is an explicit fail-closed adapter boundary. Scripted `0x1366a` composition, range overlay, HUD and VGA present remain separate.

   `fdicon.Bank.BlitNativeUnitLayer` now closes the intervening steady `0x127a9→0x127e0` layer as a pure indexed pass. It accepts only raw unit subset fields (`+2` slot, `+3` pose, `+4` movement offset, `+5` bit7 palette branch, `+0x26` base-frame flag) plus the preceding inactive gate, exact camera extents, global idle/moving cycles and pixel shift. It preserves the native visible bounds `X∈[camX−1,camX+maxX]`, `Y∈[camY−1,camY+maxY+1]`, negative-offset skip, slot→key pointer resolution, and raw versus palette-band blit. All selected entries are preflighted before the destination changes, so malformed editable selector input cannot yield a partial indexed frame. It is deliberately not an Ebiten adapter and does not schedule foreground/HUD/present.

   Caller boundary correction: native foreground is not confined to the steady `0x127a9` redraw. Official IDA 9.4 shows `0x1366a` also calls `0x129ec` after its step-specific `0x11eee` base-terrain redraw and per-slot `0x127e0` sprite loop, before `0x11eb0` and the later present/redraw calls. This path mutates runtime `unit+3` from its scripted step data while composing frames. The 106-entry `0x1366a` input bank is already decoded as editable acting frames; this evidence adds its indexed layer order. A future adapter must therefore schedule foreground occlusion in both steady and scripted-step frame paths. The final native presentation stages remain unmodelled.

   `0x11eb0` is now closed as a plain row-by-row `memmove`, not an unknown effect: the standard `0x11cac` caller copies width 312 × height 192 from `buffer+0x8088` (source stride 456) to VGA `0xA0504` (destination stride 320). `fdicon.CopyNativeIndexedRegion` preserves that explicit indexed-buffer contract with bounds validation.

   Selected-unit HUD boundary: `0x11cac` calls `0x1acf3` after terrain, range and unit/foreground layers but before the viewport copy. `0x1acf3` returns without drawing unless both raw display bytes `0x51aab` and `0x51aac` are nonzero. Gate A is not a constant: `0x10010` restores it from native-save plaintext offset `0x30d2`; gate B has separate UI writers. It first calls `0x12e38` on cursor globals: that helper is a terrain-cell resolver, yielding FDFIELD tile word masked to 10 bits, event low five bits, and the selected four-byte FDSHAP control record; `fdicon.NativeTerrainCursorInfoForCell` preserves this raw contract. Its control byte+1 indexes the verified `0x51a12`/`0x51a2a` terrain AP/DP table: 0→(+5,0), 1/5→(0,0), 2/3→(-5,+10), 4→(-5,-5). `battle.Load` derives the same byte per validated map cell and combat consumes it directly. The now-closed panel geometry is FDOTHER #5 LMI1 #130 (69×34) at `buffer + stride*157 + x`; both terrain and optional unit icons use the row-5 destination `stride*5+6`; AP signed-number path is at `stride*8+0x2b`, and DP at `stride*19+0x2b`; `0x1aeb1` chooses raw directory entry #0x83 (6×7) for a nonnegative table value or #0x84 (6×5) for a negative one, makes the value absolute, then calls the native decimal digit path at `+8`. These are literal hexadecimal immediates in `0x1aeb1`, not decimal 83/84. The resource artwork's semantic label remains unassigned. `x` is the raw static anchor (data initial value 1). Direct Docker Capstone reading of `0x1ad2a..0x1ad5f` confirms it is persistent: only visible cursor row `[0x53abd]>5` plus column `[0x53ab9]<3` writes `0xf2`; the same row plus column `>9` writes `1`; all other pairs retain the prior global. These two globals are camera-relative cursor coordinates, not dialogue-box width/height; doc14's older assertion has been removed. `battle.NativeMapHUDRuntimeState` preserves the two raw gate bytes and anchor only when an explicit save/scenario source materializes them. The optional unit icon is FDICON group `unit+2 * 12 + rawState`, with raw state 3 aliasing 1, blitted at `stride*5+6`; its current/max HP words `+0x40/+0x42` feed `0x1875d` at `stride*21+9` in raw mode 3. `fdicon.NativeMapHUDUnitFrameIndex` preserves only that selector. The global and icon/HP semantic names remain raw.

   `indexedmap.BlitNativeMapHUDPanel` is the executable first subpass only: it requires both recovered raw gates, validates FDOTHER #5 entry #130's 69×34 geometry, and transparently blits it at `NativeMapHUDLayoutFor(anchorX,456).Frame`. **Codec correction:** #130/#0x83/#0x84 are directory entries sent to `0x4e63d`; `DecodeNativeMapHUDFrames` uses `ParseLMI1FrameEntry`/four-mode `Frame`, not ordinary `ParseLMI1` (`0x4e916`) cells. Terrain/unit icons and digits remain explicitly out of this primitive; callers can use it as the required HUD callback in `ComposeFrame` without pretending the partial panel is a complete native HUD.

   `indexedmap.BlitNativeMapHUDSignedNumber` closes the immediately following `0x1aeb1` selector boundary: it accepts an already-recovered number origin, uses #0x83 (6×7) for `value>=0` or #0x84 (6×5) for `value<0`, then invokes a mandatory decimal callback at `origin+8` with the absolute value. The primitive commits atomically only after that callback succeeds. It neither supplies a decimal font nor decides the table value, AP/DP source, or number meaning; those remain caller/data-flow work.

   That callback is now closed for this call-site by `BlitNativeMapHUDTwoDigitNumber`: `0x1aeb1` supplies `0x187d6` glyph base `0x1f` and fixed width 2; `0x187d6` patches `%0.5d` to `%0.2d`, then calls `0x16886→0x4e63d` for glyph directory entries `0x1f+digit` at offsets `origin+8` and `origin+14`. Real FDOTHER #5 confirms digit entries #0x1f..#0x28 are 6×8 except #0x20 (digit 1) at 5×8; advance is nevertheless six pixels. The adapter rejects values outside `0..99` rather than silently rendering native's truncated first two characters. Number source/meaning remains unassigned.

   Terrain-icon subpass closure: immediately after `0x12e38(cursor)` fills its eight-byte local, `0x1acf3` reads local word0 (the masked 10-bit terrain descriptor), uses it as the selected FDSHAP bank offset-table index, and raw-blits through `0x4deda` to the panel row-5 destination `stride*5+6`. `indexedmap.BlitNativeMapHUDTerrainIcon` preserves exactly that raw descriptor input and destination, validating only editable bounds; it does not reuse texture previews or name the terrain category.

   Unit-icon subpass closure: if `0x12c0d(cursor)` returns a runtime unit index, `0x1acf3` uses `unit+2` as the global selector-cache slot, reads the raw global state counter (3 aliases 1), resolves that cached twelve-frame FDICON block and raw-blits it to panel `stride*5+6`. `indexedmap.BlitNativeMapHUDUnitIcon` preserves the cache slot/state boundary and makes no inference that slot is a character or portrait identity.

   Terrain AP/DP subpass closure: `0x1acf3` indexes its two static signed tables with the resolver's raw control byte+1: 0→(+5,0), 1/5→(0,0), 2/3→(-5,+10), 4→(-5,-5). `indexedmap.NativeMapHUDTerrainAPDP` keeps that bounded raw mapping, and `BlitNativeMapHUDTerrainAPDP` calls the verified signed two-digit renderer at the exact AP/DP layout origins atomically. The control byte's higher meaning and HP ratio path remain separate.

   HP subpass closure: after the optional unit icon, `0x1ae8e` zero-extends unit words `+0x40/+0x42`, passes `(destination,stride,current,maximum,3)` to `0x1875d`, and destination is the recovered HP origin. That helper selects glyph base #0x1f only when the two words are equal, otherwise #0x2a; `0x187d6` then formats **current** to exactly three digits at six-pixel advances. For current >999 it does not truncate: it blits `base+10` directly. Real FDOTHER #5 verifies #0x29 and #0x34 are 18×8 overflow frames, while both bases' digit #1 is 5×8 and all other digits 6×8. `indexedmap.BlitNativeMapHUDHP` preserves this raw comparison/unsigned-word boundary atomically; it does not call the unequal branch “damage” nor infer a percentage calculation.

   Full proven HUD assembly is now `indexedmap.BlitNativeMapHUD`: panel → terrain → AP → DP → optional icon → optional HP, in the direct `0x1ad72..0x1aea9` order and as one transaction. It accepts `NativeMapHUDInput` raw resolver outputs; `OptionalUnit=nil` represents no `0x12c0d` result or a post-lookup skip. The latter is closed as `NativeMapHUDOptionalUnitEligible`: raw `unit+7==0x79` skips; otherwise raw `unit+0x1f==0x0a && unit+6==1` skips. The three bytes retain raw names rather than a guessed character model. Closed display gates remain a no-op before resource validation.

   Constructor provenance correction: Docker Capstone plus official IDA 9.4 of `0x10d7f..0x10efc` proves runtime `unit+6` receives FDFIELD roster byte0 and `unit+7/+8` receives roster byte1; the existing editable `map_selector_key` and `battle_fig` fields therefore preserve those two raw sources. A further table trace closes the high-class branch: `0x10da4` computes `FDFIELD b1-0x44`, calls `0x4e4ff`, and that helper returns the 10-byte record at `0x61af9 + index*0xa`; `unit+0x1f/+0x20` are record bytes 0/1, while bytes 2/4/5/6/7/8 feed the other native fields. This is an EXE static table, not a proven DATO resource. The lower branch calls `0x4e4e8 → 0x61da1` (24-byte records) and `0x4e4d1 → 0x620a1` (11-byte records); `unit+0x1f/+0x20` come from the selected `0x61da1` record bytes 0/1. `0x619fd` belongs to the distinct `0x4e516` helper and is not part of this constructor path. Until both branch selectors and these raw table records are exported, optional unit/HP admission remains nil; portrait/class must not be used as a substitute.

   Export bridge: when supplied the paired FDSHAP terrain resource, `export_engine_assets.py` writes `native_terrain_control` (the complete raw four-byte records) alongside serialized per-cell `native_tile_blit_modes`. The latter proves field shape/provenance but is immediately replaced by the `0x4dbfc` runtime `0xff` fill; normalized `cost` remains a separate gameplay approximation.

   Runtime bridge: `battle.Load` accepts those two fields only when map dimensions, cell count, control-record alignment and every 10-bit tile index validate exactly; otherwise all native renderer/mechanics fields stay nil. It retains the raw tables and derives `NativeTerrainMoveCodes` from each tile's FDSHAP control byte+1. This is the authoritative combat AP/DP input; normalized `cost` is used only as a legacy incomplete-export fallback. The fields are not silently substituted into the current PNG/Ebiten path.

   Archive bridge: `fdother.DecodeSpriteBankResource` is the explicit LLLLLL-resource→24×24 four-mode-bank route for FDSHAP's evidenced even image resources. It deliberately returns only a `fdicon.Bank`: map/resource pairing and adjacent control resource selection remain caller-owned, preventing an image bank from being silently paired with a guessed terrain table.

   Map resource pairing closure: `DecodeMapTerrainResources` accepts an explicit map index N and loads only FDSHAP image #`2N` plus control bytes #`2N+1`; it rejects an inconsistent bank/control capacity. This replaces any future tile-count heuristic. Player archive map 0 regression fixes the concrete pair to 288 frames and 1200 control bytes.

   Production gate: `cmd/fd2.Game.loadMap` now attempts this complete original bundle (HUD FDOTHER frames, FDOTHER #1 range bank, explicit FDSHAP pair, FDICON.B24, FDOTHER #3 LUTs and palette) and stores it only when every decoder succeeds. The current PNG presentation remains unchanged until the indexed-to-Ebiten bridge consumes the bundle; missing or malformed original files therefore cannot create a half-native frame.

   Regression/harness closure (2026-07-26): Docker image `fd2-go-test-local` already contains Xvfb; running `GOMAXPROCS=1 GOFLAGS=-p=1 xvfb-run -a -s "-screen 0 1280x1024x24" go test ./...` passes every remake package. `cmd/fd2.assetPath` now searches cwd ancestors after the existing user-data/AppImage/executable layers, because Go runs package tests with cwd `cmd/fd2`; this fixes test/runtime asset resolution without weakening the editable-user override or fail-closed resource rules. The ch14 continuation-line assertion now follows FDTXT_015 count-aligned indices 2/5 (scene lines 4..12 / 4..8), and conditional ch16 SPAWN remains branch-local after LOADCH with no merged-slot assumption.

   macOS bundle 資產契約（2026-08-27）：可散布的專案資料位於
   `FD2.app/Contents/Resources/assets`，執行檔則位於 `Contents/MacOS`。資產解析因此在
   XDG／AppImage 層之後、執行檔目錄／cwd 後備之前，插入既有 bundle 的
   `../Resources/<relative-path>`；只有指定檔案或目錄確實存在時才承認候選。
   `assetGlob` 採相同的整層順位。持續整合必須從空白 cwd 執行封裝內的 universal binary
   自我檢查；正式`campaign.Load`必須接受完整節點圖與轉場，`battle.LoadSpells`所得資料須
   恰含ID 0..35各一筆，且campaign每個非空`Node.Script`都必須可由同一資產解析層找到並
   解成JSON。任一條件不成立時立即失敗即關閉；只檢查首／末章或JSON語法不足以證明封包完整。

   Windows原生封包契約（2026-08-27）：Linux／MinGW的可重現交叉封包與Wine煙霧測試之外，
   `windows-latest`必須以Windows原生程序重建`fd2.exe`及相同三類公開資料，從空白cwd執行
   `FD2_PACKAGE_SELF_CHECK=1`，再產ZIP與artifact。自我檢查沿用上述具型別條件；它證明
   Windows載入器、執行檔相鄰`assets`解析與封包內容，不冒稱互動視窗、音訊或實體機驗收。

   Native unit table export boundary (2026-07-26): `tools/extract_native_unit_tables.py` reads the LE object through `le_xref` and emits only raw records: `high_class` `0x61af9` (68×10, helper `0x4e4ff`, selector `FDFIELD b1-0x44`), `lower_class` `0x61da1` (32×24, helper `0x4e4e8`, selector `FDFIELD b1` in the lower branch), and `lower_aux` `0x620a1` (68×11, helper `0x4e4d1`, same selector). Docker extraction against the real FD2.EXE validates all 68/32/68 records. The JSON deliberately keeps selector provenance and `bytes_hex` without assigning gameplay names; it is an editable RE fixture, not permission to substitute portrait/class or to enable HUD optional unit/HP.

   可編輯單位邊界：`tools/export_units.py` 接受可選的原始表 JSON，在建構器公式來源完整時可寫出 `native_constructor:{branch,index,record,aux_record}`、`native_record_word42` 與 `native_record_word46`。為避免每列複製完整表格，`tools/sync_native_selector_fields.py --native-tables` 只將已被消費的 race/class 原始位元組、初始命令遮罩、`word42` 與 `word46` 合併到 33 張地圖，保留其餘人工校正欄位。`battle.NativeConstructorTable` 仍是經驗證的可選稽核物件；記錄格式錯誤時失敗即關閉，不退回以 portrait/class 猜測。

   HUD raw-state closure: `sub_11cac` calls `sub_1297d` immediately before the native map compositor. Its `[0x53c0b]` state advances `3→0` only when signed `rawTimerTick([0x46c])-rawLastTimerTick([0x53c0f])` is negative or greater than four, then stores the new last tick; all other calls preserve it. `[0x46c]` is the low 16-bit BIOS timer tick, not a VGA scanline: `0x17aa9` performs a tick busy-wait with explicit 0x10000 wrap correction, and `0x16d00` uses the same word as a two-tick update gate. `indexedmap.AdvanceNativeMapHUDState` preserves the pure ABI. The actual runtime caller still owns timer/call timing, so the Ebiten optional unit icon remains fail-closed until those globals are materialized.

   Sprite-cycle correction (2026-07-27): the same `sub_1297d` always advances
   moving selector `[0x53c07]` on every call, independently of the gated idle
   selector above; both wrap 3→0. `AdvanceNativeMapSpriteCycles` now preserves
   the complete mutation and the HUD-only helper delegates to that single
   implementation. A successfully constructed `battle.State` now owns these
   three globals as `NativeMapCycleState`; legacy or partially materialized
   states fail closed. Runtime monotonic-clock BIOS tick/call timing is still
   not materialized.

   Terrain timing correction (2026-07-28): official IDA 9.4 and instruction
   level Capstone close `0x11eee`'s independent globals. With raw override
   `[0x51a93]==-1`, phase `[0x53c1f]` advances modulo 20 only when the
   sign-extended BIOS low word minus `[0x539f4]` is greater than two, or the
   current signed word is less than the latch; an override `0..19` writes the
   phase directly without updating the latch. This is not a per-compositor-call
   counter. `fdother.AdvanceNativeTerrainPhase` and battle-local
   `NativeTerrainPhaseState` preserve both paths. `0x11eee` separately toggles
   `[0x53a40]` once per new BIOS word, while `0x127e0` toggles independent
   `[0x53a04]` once when that unit-layer call first observes a new word.
   `NativeBinaryTickState` represents these two latches independently; neither
   is an alias of the terrain LUT phase or the idle/moving sprite cycles.

   Raw pose/motion lifecycle (2026-07-27): both player materialization
   `0x10a77..0x10aad` and FDFIELD spawn initialize runtime `+3/+4=0/0`.
   Direction entries `0x12eaa/0x1300d/0x13185/0x13315` write pose
   down/left/up/right, write motion `1..6` during each grid step, then mutate
   X/Y at the seventh boundary and clear motion to zero without restoring
   pose. `0x1366a` normal acting follows the same lifecycle; special frames
   only write pose. The remake now materializes an independent battle-local
   `NativeMapPresentationState` (`+0/+1/+3/+4`) together with each verified
   selector slot. Both ordinary grid walking and decoded acting advance raw
   motion `1..6` on the source cell and commit the destination on tick seven;
   placement and pose writers update the same state. `NativeUnitLayerEntry`
   admits a unit only when presentation, selector-slot, and record-byte
   provenance are all present. Persistent/scenario Dir is therefore not used
   as the constructor source, and normalized `Unit.X/Y/Dir/OffX/OffY` are not
   treated as aliases. This closes the state sequence, not wall-clock parity:
   the current Ebiten update cadence is not yet the original BIOS 18.2 Hz
   scheduler, and the indexed frame input/presentation bridge remains separate.

   Raw roster admission (2026-07-28): `NativeMapFrameRoster` now builds the
   unit and foreground arrays as one transaction from the battle state.
   Foreground admission additionally requires explicit `unit+7`, race and
   class provenance; the older `BattleFig=Fig` compatibility projection is
   tracked by `HasBattleFig=false` and cannot enter the indexed compositor.
   Any missing unit/foreground field rejects the entire snapshot, so one
   legacy record cannot create a mixed native/normalized frame.

   Strict runtime frame-input boundary (2026-07-28):
   `cmd/fd2.buildNativeMapFrameInput` now joins the all-or-nothing original
   banks, exact FDFIELD tile/blit-mode arrays, validated selector cache/raw
   roster, selected terrain LUT and the recovered cycles/flips into one
   `indexedmap.NativeFrameInput`. It requires the editable raw control table
   to equal the selected FDSHAP bytes and accepts only explicit tile-space
   camera, compositor-admissible selector `0..5`, cursor and complete HUD
   input. This narrower bound belongs only to the drawable frame adapter:
   battle runtime preserves the full `[0x51a83]` domain described above. It never
   derives those globals from the remake's 640×400 pixel camera, normalized
   reachability, selected unit or PNG state. This closes the composition-input
   admission transaction, not production presentation: the native 320×200
   camera lifecycle, HUD gate/anchor persistence and monotonic BIOS-clock
   caller still must be connected before replacing the visible map renderer.

   Campaign flow correction（2026-08-02 勘誤）：較早把 `ch29_post` 接到
   `postbattle_ch29_persist` 的說法已撤回。scenario `ch29` 載入 raw map28；依主迴圈的
   零起算 dispatch，第29戰應使用 raw `ch28_post`。這是2026-08-02當時的歷史 gate；
   後續 binding 已獲准並通過 `preparation_ch30` 存讀檔 `RUNTIME-E1`。
   raw `ch29_post` 的 LOADCH／persistent-roster 與 `0x2bce5` 證據仍保留，但其正確 owner
   必須和第30戰結局流程另行閉合，不能用已恢復函式本身推定 campaign 接點。

   Presentation bridge (strict gate): `drawNativeMapHUD` converts the verified 456-stride indexed buffer to a 320×200 paletted Ebiten image only when `NativeMapHUDRuntimeState`, selector cache/cycle and every selected-unit raw admission byte are present. It now draws panel/terrain/AP/DP plus the proven unit icon and `+0x40/+0x42` HP path together. The former hardcoded `DisplayGateA=true, DisplayGateB=true, AnchorX=1` partial path has been removed because native load can overwrite gate A. Missing provenance falls back before any native drawing. `NativeMapHUDPersistentState` now separates save-persistent gate A、process-persistent anchor 與 controller-owned gate B；custom save and native chapter restore preserve gate A, while battle entry materializes gate B only from the proven value 1. `battle_ch01`、`battle_ch26` and `battle_ch27` use editable `native_map_hud_inherited` together with their evidenced views. Exact fixed HUD bytes remain available only for explicit fixtures/snapshots; this inherited owner closes E1 state flow, not whole-campaign visual parity.

   HUD pointer-base correction (2026-07-28；歷史 E1 橋接，非目前正式 handler 畫面): direct Capstone at
   `0x11cfa..0x11d0a` proves the caller pushes stride `0x1c8` and
   `[0x53a49]+0x8088` into `0x1acf3`. Therefore every recovered HUD offset,
   including row157, is relative to the same viewport pointer used by terrain
   and the later `0x11eb0` copy. The earlier production adapter passed the
   allocation base, causing the HUD to land 72 rows／72 bytes away and disappear
   from the final bottom edge; its regression had encoded that wrong coordinate.
   `ComposeNativeFrame` now passes `work[0x8088:]`, keeps failure atomicity, and
   verifies the panel reaches VGA `(anchor+4,161)`. That paragraph's rebuilt
   [remake frame](../figures/native-map-ch01-remake.png) is the older
   `FD2_CAMP_NODE=battle_ch01` direct-entry artifact; it is retained only to
   preserve the pointer-base evidence and must not be read as the current
   story-handler composition. The original-video
   [HUD oracle](../figures/native-map-ch01-original-video.png) remains a separate
   320×200 reference. The reproducible extractor
   `tools/extract_fd2_video_frame.sh video/fd2-ch1.mp4 434.5 ...` first crops
   the recording's centered `(16,100,1408,880)` game viewport, then returns it
   to 320×200; direct whole-video scaling was a distorted oracle and is removed.
   The 434.5-second frame and that historical direct-entry frame shared camera
   `(1,13)`, absolute cursor `(8,15)`, visible cursor `(7,2)`, tree terrain and
   HUD `A -05 / D +10`.
   The screenshot hook formerly assigned only normalized `curX/curY`, leaving
   `NativeMapViewState` stale; it now drives `MoveNativeMapCursor` and persistent
   HUD-anchor updates. Roster/event presentation still differs, so these images
   prove only the pointer-base/camera/cursor/terrain/HUD bridge, not a full-frame
   pixel diff. The current formal handler image and its remaining battlefield
   differences are recorded in
   [`battle-visual-gap-ch01.json`](../data/ui-traces/battle-visual-gap-ch01.json).

   Pre-handler→battle roster correction (2026-07-28): the remaining ch01
   roster mismatch was not a compositor omission. `ch00_pre` performs
   `LOADCH(map0)` and constructs the party first, then acting resource 0 moves
   runtime slots 0..3 upward for six normal beats. The authored scenario stores
   deploy cells in UI party order `0,4,9,30` with Y `[20,22,21,23]`, but handler
   construction first applies JOIN order `0,9,4,30`; its runtime Y therefore
   changes from `[20,21,22,23]` to `[14,15,16,17]`. Later SPAWN/ACT operations
   append the initial FDFIELD groups in the same runtime array. The original 434.5-second
   frame shows those post-ACT positions. The remake's old `resetBattle`
   unconditionally discarded `storyActors` and replayed scenario
   `on_battle_start`, returning the party to deployment cells; the comment
   that every pre-cutscene array must be cleared was therefore false.
   Runtime handoff now occurs only when the last handler LOADCH roster path and
   party-scenario path exactly equal the following battle node. It rebuilds
   native selector slots over the already moved/appended records, preserves the
   remaining FDFIELD roster for turn events, and marks the already represented
   `on_battle_start` event consumed. Direct node starts, retries, unrelated
   cutscenes, mismatched sources and non-runtime-append scenarios still rebuild
   normally. Regression fixes both the adopted `[14,15,16,17]` state and the
   direct-start `[20,22,21,23]` state.

   End-to-end runtime proof (2026-07-28): a bounded regression now compiles the
   actual `ch00_pre` binding, executes every BeatRunner job and dialogue boundary,
   crosses the real campaign fade into `battle_ch01`, and then checks the adopted
   state. The exact frontier is 12 records: party slots 0..3 in JOIN order
   `[0,9,4,30]`, group 1 in slots 4..7 and group 2 in slots 8..11. Party
   coordinates are `0:(7,14)`, `9:(10,15)`, `4:(8,16)`, `30:(11,17)`;
   recovered deactivate writer slot 9 has raw byte `+5 == 1`, while scenario
   pending groups 3..7 remain attached. This is runtime evidence beyond the
   earlier compiler-only “0 unresolved issues” claim.

   Production steady-frame and drawable-target slice (2026-07-28): ch01 now materializes the explicitly sourced persistent selector one, uses the original party-first/initial-group append constructor order, and consumes regenerated FDFIELD/FDSHAP raw map fields. Runtime composition byte+3 is initialized to `0xff` exactly as `0x4dbfc`; using serialized zeroes was an incorrect assertion that forced the whole steady map through the LUT branch and visibly washed out the palette. `nativeBIOSClock` supplies a battle-local signed BIOS low word at the PIT rate; one Update corresponds to the one `0x1297d` call at `0x11cb7`, while terrain phase and the two independent BIOS-word latches consume the same sample. `drawNativeMapFrame` executes the proven interactive `0x11cac` pipeline and FDOTHER#1 descriptor 0 supplies the native steady cursor; the former white rectangle approximation is removed. Command target entry materializes the first-stage `0x14818` remaining-budget grid and writes `record+4+2`; selectors 2–5 remain in the same production indexed compositor and use their exact ordered FDOTHER#1 call tables. Cancel and successful effect exit perform the `0x4dbfc` reset and restore selector one. Selector 6 is a separate field mutation and 7+ have no `0x122dc` draw table, so they still fall back; target flash and indexed effects remain incomplete.

   Palette assertion correction: `FDOTHER#0` is a VGA DAC palette and index zero is not globally transparent. `ParseVGAPalette` now returns 256 opaque entries; only blitter-specific adapters such as `RawCell.Paletted` clone the palette and make zero transparent when their native zero-source rule requires destination preservation. This prevents a full indexed VGA frame's four-pixel border from leaking the legacy renderer beneath it.

   Codec boundary: LMI1 is a directory, not one universal codec. `0x1acf3` sends #130 and its table-value-dependent hexadecimal #0x83/#0x84 entries to `0x4e63d`, the four-mode transparent RLE path. `fdother.ParseLMI1FrameEntry` / `DecodeLMI1FrameResource` preserve that explicit route and regression-decode the three player-archive entries at their verified geometries (69×34, 6×7, 6×5). `fdicon.NativeMapHUDLayoutFor` preserves the six strict 456-stride destinations and rejects an anchor whose 69-pixel frame does not fit the native 320-pixel viewport. These adapters intentionally do not reinterpret adjacent LMI1 cells handled by `0x4e916` or claim an Ebiten renderer.

   FIGANI placement bridge: `0x2935b` uses each frame header's signed X/Y, so runtime `assets/figani/meta.json` is placement data, not a hand-tuned animation hint. `cmd/fd2` regression reads every metadata resource from player-provided `FIGANI.DAT` and checks every exported `(X,Y)` against `internal/figani.DecodeResource`; a missing archive skips only that player-asset assertion. PNG rendering remains a presentation adapter, but cannot silently drift from the native frame coordinates.

   FIGANI scheduler boundary: official IDA at `0x2b9a1` shows `arg4==0` only clears the subframe counter and performs no render. On the advancing path, native code selects the current frame first, calls `0x2935b`, then reads descriptor `+6` as the delay; only after the rendered subframe reaches that delay does it reset subframe and wrap the frame index. `internal/figani.NativeScheduler.Step` implements this state machine as a pure, caller-owned primitive. It does not infer `0x2935b` presentation semantics or authorize an ending renderer.

   **2026-08-09 battle presentation bridge (E1):** `remake/assets/figani/delays.json` now
   records the descriptor `+6` delays for the 22 exported FIGANI resources, with a
   regression against the fixed player-provided `FIGANI.DAT` hash. The battle full-screen
   PNG adapter consumes `internal/figani.DisplayScheduler`, which scales only the display
   clock by explicit `FD2_BATTLE_FPT` and rejects a missing or mismatched delay/PNG pair.
   This closes frame selection and hold duration only; it does not authorize inferred hit
   timing, damage/HP commit, sound, palette flash, TAI placement, or E2 visual parity.

   Battle-entry split-slide boundary: official IDA at `0x1f42d`/`0x1f1cc` fixes FDOTHER#5 LMI1 entry `0x52`, stride 456, five offsets `100,75,50,25,0`, and placements `(85-offset,82)` plus `(165+offset,81)`. `fdother.NativeBattleEntrySplitSlideSteps`, clipped cell blit, and `RunNativeBattleEntrySplitSlide` preserve one present/restore pair per pass. Direct caller `0x1a30b` operates on battle records and the 456-stride battle surface; this is not evidence of a preparation-selection-window animation. MAP/TURN labels and native VGA restore remain caller-owned and fail-closed. A deterministic remake shell capture is tracked as [`preparation-remake.png`](../figures/preparation-remake.png) (Xvfb, `FD2_CAMP_NODE=preparation_ch02`, frame 30, 640×400); it is not an original visual oracle.

   Preparation record gate boundary: the official `0x1a866` loop reads only raw unit offsets `+0x25`, `+0x05`, `+0x06`, `+0x40`, `+0x42`; it accepts when `+0x25!=0`, selector equals `+0x06`, and `+0x05 bit0==0`, then writes `+0x40 := max(0,+0x40-(+0x42/10))` and stores the divisor. `fdother.ParseNativePreparationRecord`, `NativePreparationEligible`, and `NativePreparationAdjustedWord40` preserve this ABI without naming the fields as active/alive, deployment, coordinates, or gameplay stats.

   Preparation dispatch boundary: `0x1a813` computes each candidate as `base+3*i` for exactly 16 slots, compares bytes `+3` and `+5` to caller/global gates, then reads byte `+4` as an index into a separate function table and invokes it with zero. `fdother.FindNativePreparationDispatch` preserves the overlapping 3-byte stride and returns raw matches only; it does not invoke callbacks or assign event names.

   Preparation timer boundary: official `0x1a941` scans 0x50-byte records selected by `+6==selector` and `+5 bit0==0`, then decrements six bytes at `+0x22..+0x27`; only a nonzero byte that becomes zero emits the downstream redraw path, whose source argument is `0x1e1+counterIndex`. `fdother.TickNativePreparationTimers` preserves this in-place transition and returns raw expiry metadata without naming statuses or effects.

   Preparation input boundary: official `0x19953` maps scan codes `0xe0/0x52/0x1c/0x39` to return `1`, `0x01/0x53` to return `-1`, and updates raw cursor `[0x53c57]` to `0` for `0x4b` or `1` for `0x4d`; all other keys continue waiting. `fdother.ApplyNativePreparationInput` preserves this result/state contract, without labeling the two terminal returns as YES/NO.

   D8 scope correction: the official `0x1a30b` body contains no `0x15f84` text call and therefore does not prove MAP/TURN/ENEMY/FRIEND/NPC labels. Its first loop gates raw record bytes `+6==2`, `+5&0x81==0`, `+0x25==0`, `+0x26==0`, then advances word `+0x40` by `word+0x42/5` with an upper clamp before indexed redraw. `fdother.NativeBattleEntryStep` preserves this numeric transition only; the later `0x1f1cc/#0x52` slide is a separate indexed choreography.

   Shared-caller correction: official xrefs show `0x1a30b` is called from `0x135c5`, `0x17154`, and `0x17272`, not only from the battle-entry path. The latter callers sit beside FDTXT_000 `0x19c/0x1a4` interaction messages and `0x1728c` selector-flag handling. Therefore the raw transition must remain a reusable record primitive; it cannot be labeled or wired as a D8-only preparation action.

   Raw action-bit helpers: official `0x13512(index)` sets `record[index*0x50+5] |= 0x80`, while `0x13536` clears that bit across the record count. `battle.SetNativeRecordBit7` and `ClearNativeRecordBit7All` now preserve these byte-level mutations with bounds checks; they do not force a higher-level turn interpretation.

   Inventory-cell correction: official `0x1b8a6(unit)` scans exactly eight two-byte cells at `record+0x0a+2*i`; it increments a count whenever the flag byte bit7 is **clear**. The helper itself does not verify compactness or return a prefix length. Its callers use that numeric count as the upper bound for raw slots `0..count-1`; a malformed hole can therefore expose a stale item byte in the scanned range. Bit7 set is the reserved empty state consumed by `0x1bb8c`, so the former `free-slot count` assertion and `battle.NativeInventoryFreeSlotCount` name were wrong and are removed. `battle.NativeInventoryOccupiedCount` preserves only the exact count and ignores item-byte values.

   Inventory reservation boundary: official `0x1bb8c(unit,item)` scans those same eight cells, takes the first flag-bit7 reserved cell, clears its flag, writes the supplied item byte, and returns native success/failure (`1/-1`). `battle.AssignNativeReservedItem` reproduces this atomic raw mutation; no item category or shop meaning is inferred.

   Item-panel source/data boundary: official IDA 9.4 closes `0x17eef` as
   `0x168b6(dst,320,5,7,5,5)` for the frame at `(5,7)`, DATO selected by unit
   record byte `+7` at `(8,10)`, and FDOTHER #5 LMI1 directory entries 20/21
   (header offsets `+86/+90`) at `(92,7)` and `(5,94)`. The following
   `0x17fc0` schedule has two bar calls, four compared-number calls, eight raw
   number calls, three FDTXT calls and one base plus three conditional icons
   at fixed 320-stride destinations. `battle.NativeItemPanelBaseLayoutFor`
   and `NativeItemPanelDataPlanFor` preserve those source IDs, coordinates,
   record offsets, colors and primitive widths as data. This closes the
   reconstruction contract, not the indexed-to-Ebiten renderer; raw record
   offsets without independent semantic evidence remain unnamed.

   Correction: the `0x1ac62` loop is not a preparation command stream. Its caller `0x1aa1d` uses FDTXT_000 indices `0x1b0..0x1b3`, which decode to post-resolution loot/interaction messages (enemy item, full inventory, money), so the higher-level preparation label is withdrawn. The proven part is only a `base+3*i` `{kind:byte,payload:u16le}` stream with observed kind `0/1/2/3` branches; `fdother.ParseNativePostResolutionCommands` preserves it and refuses truncation without assigning event names.

   `internal/fdicon.Sprite.BlitLUT` now reproduces the `0x4dcc6` pixel contract as a pure indexed primitive: RLE source writes become `lut[source]`; mode-3 spans become `lut[destination]`; mode-1 dither holes remain unchanged. Its fixture regression covers all three effects. It deliberately accepts an explicit LUT and destination buffer only—the map palette-entry selector, frame scheduler and foreground pass remain separate adapters.

   `fdother.ParseLUTBank`/`DecodeLUTResource` now close the FDOTHER #3 input boundary: its `LMI1` directory contains 23 independent 256-byte tables, not UI cells. The original-archive regression verifies that count and every table length. This loader plus `BlitLUT` is sufficient for a caller that has an evidenced selector; it does not infer one.

   The default `0x11eee` selector is now evidenced too: static table `0x51a97` maps runtime phase `0x53c1f` 0..19 to FDOTHER #3 entries `[0,1,2,3,4,5,6,7,8,9,10,9,8,7,6,5,4,3,2,1]`. `fdother.NativeTerrainLUTIndex` makes the bounded sequence explicit. The separate explicit-override branch remains raw/unlabelled; no visual name is inferred for the cycle.

   Correction: the sprite pointer table is no longer opaque. `0x11019` builds/caches a twelve-pointer FDICON block from its raw key and resource arguments; complete IDA Pro 9.4 constructor evidence shows `0x10c50` passes FDFIELD **b1** plus its caller resource and writes the returned cache slot to `unit+2`. FDFIELD b0 independently becomes runtime `+6`; the same b1 is copied to `unit+7/+8`. `0x127e0` then selects `unit+2 × 12 + pose×3 + cycle`. Thus `unit+2` is a cache result, not a direct character/portrait field. This is distinct from battle `0x287b5..0x2884c`, which selects `FIGANI.DAT` by `unit+7 × 3`, even though scripted FDFIELD supplies both runtime selectors from the same raw b1. `export_units.py` and the editable map assets now preserve b1 as `map_selector_key` and `battle_fig`; missing older JSON retains an explicit `fig` fallback. `fig` remains an unseparated compatibility approximation. Cycle is global idle/moving animation state, not unit `+4`; that byte offsets the camera-relative placement. The remaining adapter boundary is the raw-key cache order, remap selection and layer order—not an invented FIGANI mapping. Direct evidence: [`fd2_fdicon_selector_constructor_ida.txt`](../data/ida/fd2_fdicon_selector_constructor_ida.txt).

   `fdicon.NativeSelectorCache` is the fail-closed data primitive for this ABI: `0x11019` keeps one process-global first-seen raw-key table (`0x53b17`/`0x53bdf`) and rejects non-byte keys in the remake. Its second argument is consumed only to materialize a new twelve-pointer block; both player `0x10a25` and scripted `0x10b69` load `FDICON.B24`, and cache lookup itself does not compare a resource pointer. Scripted FDFIELD source is explicit (**b1**, while b0 independently becomes native `+6`); player source is persistent `+7`. It deliberately does not map a slot to a character, portrait, or archive index; the remaining boundary is full mixed player/scripted construction order and indexed layer integration.

   The pointer-copy detail is now represented too: `KeyForSlot` reverses `unit+2` to the raw B24 key, and `SpriteForNativeSlot` then applies `key×12 + pose×3 + cycle`. This matches `0x11019`'s copied twelve-pointer block followed by `0x127e0`; it remains a process-global key cache and does not infer character identity.

   Runtime stores native map selection separately as optional `MapSelectorSlot`: its presence means an explicit native `unit+2` cache slot (including slot zero); absence must not fall back from legacy story/save `Fig`. This keeps the indexed compositor fail-closed while legacy UI remains compatible.

   The editable boundary now also carries optional `map_selector_key` (`MapSelectorKey` plus presence flag), the raw byte supplied to `0x11019` before slot allocation. `battle.MaterializeNativeMapSelectorSlots` accepts only an explicitly ordered construction batch and a process-global `fdicon.NativeSelectorCache`; it validates every key before allocating first-seen slots, then writes `MapSelectorSlot`. Missing/invalid keys leave both unit slots and cache untouched. Loader and renderer do not call it implicitly: the caller must first preserve the player-persistent then scripted-spawn order.

   `State.AppendNativeMapSelectorBatch` now supplies the atomic state seam for that proven order. It owns one process-global cache and appends only a fully valid batch; party `[9,4]` followed by scripted `[0,2,0]` produces slots `[0,1,2,3,2]`, while a missing-key batch changes neither runtime unit order nor cache. All 33 versioned map assets now carry the explicitly sourced scripted fields through `tools/sync_native_selector_fields.py --check`. The battle scenario path is connected: `spawn_party` materializes the party first, and every later `AppendGroup` uses the same cache for scripted groups. A malformed or provenance-free batch may retain legacy unit append for compatibility, but records `NativeMapSelectorError` and disables native selector resolution for the whole battle; story actors and direct-start/retry paths remain outside this E1 claim.

   Player-party construction is a separate proven source path: `0x1088d` copies each persistent 0x50-byte roster record from `[0x53bf7]` into the battle roster at `0x10a77`, then passes the copied record's `+7` byte and the chapter FDICON resource to `0x11019`; only its returned slot is written to runtime `unit+2` at `0x10aa2`. Map-script construction instead reaches `0x10c50` and supplies FDFIELD **b1**. These are distinct input locations to the same cache ABI. The remake must preserve explicit source provenance/order before it materializes slots, and must not derive either path from legacy `Fig`.

   The initial player source has one further closed edge: `JOIN` constructor `0x112a5(join_id)` writes `join_id` to both persistent record `+7` and `+8`; `0x33499` establishes `+8` as its character-ID lookup. Consequently a freshly joined player's raw FDICON key is its character ID when `0x10a77` later consumes `+7`. This is deliberately scoped to that writer and does not authorize a general character-ID/portrait/NPC selector alias or a default JSON fallback. It is mutable: class-change flow `0x314a7..0x3157a` writes its `0x31793`-resolved target byte to live roster `+7` after locating `0x53a45+slot×0x50`. The native persistence ABI is closed separately: post-handler `0x11506` matches by `+8` and copies the full 0x50-byte record runtime→persistent, so any native flow that invokes it persists `+7`. The remake now exposes optional editable `PartyMember.native_identity` and runtime `Unit.NativeIdentity`; sync uses this key only when explicitly present and skips unknown keys. Missing legacy fields retain the normalized Fig projection, so the path remains partial rather than byte-identical. The engine must carry an explicit raw key rather than infer it from identity fields.

   The party projection now applies this narrow player contract: fresh `PartyMember.Fig` seeds `BattleFig` and explicit `MapSelectorKey` only because it represents the verified JOIN identity; `campaign.ApplyClassChange` leaves stable `Fig` intact, updates `BattleFig`/raw key to its proven resolved target byte, and invalidates an old cache slot. Persistent overlay copies those split fields. This is state preservation only, not authorization to render arbitrary legacy `Fig` as native FDICON.

   Runtime selector bridge: `Scenario.ExecuteAction(spawn_party)` now materializes the party as one global-key batch; `AppendGroup` does the same for each later FDFIELD group, preserving party-first then group append order. A rejected editable batch records `State.NativeMapSelectorError` and preserves the legacy unit append, but disables native key resolution for the whole battle—there is no partial selector mix. The battle-unit draw path alone resolves `unit+2 slot → raw key` through that state cache; story/cutscene actors explicitly retain their editable `Fig` path. This is an exact selector adapter over the current PNG/Ebiten draw, **not** a claim that the native indexed buffer, palette branch, layer order, or HUD are now reproduced.

   `internal/fdicon` now decodes the 24×24 FDICON B24 container and preserves four-mode RLE transparency/dither plus both exact native blits: `0x4deda` raw indices and `0x4de56` opaque-index transform `(index&7)+0x18`. It has an original-asset 1680-sprite regression, but it is only an indexed asset primitive; no native frame schedule or UI handler is thereby enabled.

   `Bank.SpriteFor(key,pose,cycle)` enforces the recovered raw-key `key×12 + pose×3 + cycle` lookup inside one FDICON resource (pose 0..3, cycle 0..2). The renderer-facing formula remains `slot×12 + pose×3 + cycle`; `0x11019` performs the key→slot block copy. `NativeFrameIndex` captures the proven global idle/moving counters; battle `Fig` and `Dir` still provide only part of the runtime ABI, and no GUI integration is inferred.

   The raw/palette-band choice is also closed: `0x127e0` tests runtime unit `+5 bit7`; clear uses raw `0x4deda`, set uses `0x4de56` band. `fdicon.BlitForNativeFlags` makes that dependency explicit; it is not a guessed camp or LUT selection.

   Native placement is also represented as a pure byte-offset primitive: `NativePlacementOffset` preserves `0x127e0`'s `0x75d8 + (y-cameraY)*24*456 + (x-cameraX)*24 + unit[+4]*directionOffset` equation (pose 0/1/2/3 = down/left/up/right), with the `unit+0x26`-gated native 0-or-1 pixel shift. It deliberately does not claim an Ebiten coordinate or layer order.
4. **Campaign/postbattle**：逐關標記 battle end handler、town/shop/church/preparation/rest、persistent record append/reset、敗北路線；不能以章號順序推導。
5. **Native presentation**：完成 indexed off-screen/double-buffer、palette、透明 RLE、FIGANI/TAI/DATO compositing 後才接 Ebiten；任何 opaque segment 保持 fail-closed。

## 7. Milestones / gates

| Milestone | Deliverable | Gate |
|---|---|---|
| SDD-0 | 本文件、requirements matrix、證據分級、缺口清單 | 文件 review；無未標註的推測 |
| UI-1 | title→story→battle field→action menu→dialog→town/shop 的 shell vertical slice | command trace + headless tests + screenshots |
| UI-2 | battle target/range/end-turn/HUD 正確 | weapon/spell/menu RE evidence + differential tests |
| FLOW-1 | 全部 battle→postbattle→town/shop/church/preparation branches 可編輯 | 每章 transition matrix、save/reload regression |
| NATIVE-1 | indexed renderer primitives（含 ending／FIGANI／TAI） | byte/pixel regression；無 generic fallback |
| CONTENT-1 | ch01–ch30 script、資產、事件與結局完整 | campaign replay、無 load error、可編輯 round-trip |

## 8. Definition of done

- 所有 UI contract 有明確 state machine 和輸入測試；玩家不需要 debug key 才能完成基本流程。
- 所有戰後段落可在 campaign JSON 中看見；town/shop/rest/preparation 不被隱含吞掉。
- 所有 native 值有 E0/E1/E2 證據；E3 只存在於標註為 blocked 的文件，不進 runtime。
- Docker-only Capstone 與 Go regression 可重跑；`/tmp/fd2cap` 不存在，host Python 不安裝 Capstone。
- headless、畫面、存檔、reload、資源缺失 fail-closed 測試全綠；`git diff --check` 通過。

## 9. 2026-07-25 歷史決策（已 superseded）

當時曾凍結新的 handler／renderer 語意，先完成 UI evidence matrix；該凍結已由
後續 town/shop vertical slices解除。現行規則是：只有同時具備typed production
consumer、input/state trace、regression與適當E2 oracle的語意才能接入；孤立offset
或未證實高階名稱仍不得進runtime。

### 2026-07-26 — native phase dispatch raw boundary

Official Docker Capstone recheck of `0x1d80b` closes only its first loop's admission boundary: records are addressed as `[0x53a45] + unit*0x50`, bounded by `[0x53beb]`; a candidate must satisfy raw `+6 == 1`, `(+5 & 0x81) == 0`, and `+0x26 == 0`. The native caller then passes `(unitIndex, record+6)` to `0x13a9f`, which may set `[0x51a8f]` before the event and chapter function tables are called and `[0x53ecc]` is checked. `fdother.FindNativePhaseDispatchCandidates` preserves this as an offset-level, fail-closed planner. It intentionally does not invoke callbacks or assign event names; no campaign node may treat it as a completed phase/event renderer.

2026-07-29 的合法 IDA Pro 9.4 複核補正了這段歷史邊界：兩張表的尾段不是
只跟在「候選」後方，而是每一筆 record 都會到達；第二遍也會重新讀取
第一遍可能改寫的 `record+5 bit7`。因此靜態候選 plan 只能作診斷，
`fdother.ExecuteNativePhaseUnitScans` 才保存逐筆重判、90／30 筆表界、
固定回呼順序與 pending 提前退出的 E0 契約。各 handler 效果仍由呼叫端
提供，尚未接入正式 AI runtime。

The default chapter result boundary is now corrected at direct-instruction level. The
`0x205b4` function, also entered directly at its shared `0x205be` inner entry, first
writes `[0x53ecc]=2`, scans `[0x53a45]` for any record with raw `+6==0` and
`(+5&1)==0` and writes 0 when found, then lets record zero's `+5 bit0` overwrite the
result with 1. `battle.NativeBattleResultCode205B4` preserves that exact order and returns
only the numeric code. It does not name camp0, bit0, code1, or code2 as a gameplay outcome.
The adjacent `0x205da` is a separate reset/loader entry: `0x205d5` jumps directly to
`0x2067e`, while `0x205da` has its own direct callers and is the routine that clears globals
and calls `0x1088d`. Historical notes that described `0x205be` as clearing the result and
loading a chapter are invalid. Official IDA 9.4 groups `0x205be` into function
`0x205b4` and independently reproduces the same loop and overwrite order. A production victory/defeat transition still requires the
chapter handler, outer `[0x53ecc]` consumer, editable campaign node, and player-path evidence.

The same audit rechecked `0x1b8e7` because it is shared by class-change, item, and post-resolution callers. Official IDA 9.4 decompiles a uniform `sub_1B8E7(int unit, int slot)`: `memmove(record+0x0a+2*slot, record+0x0c+2*slot, 2*(7-slot))`, followed by `record+0x18=0x80`. `battle.RemoveNativeInventorySlot` now reproduces this byte-level removal, including the native stale item byte in the final cell. The previous claim about an unresolved third stack argument was incorrect and has been removed; higher-level callers still decide why a slot is removed.

The shared upstream `0x13a9f` is bounded at its raw mode boundary: after `record+5 & 5 == 0`, it reads `mode=(record+0x34)&0x0f`, bytes `+0x35/+0x36`, and byte `+0x3d`. `fdother.PlanNativeUnitMode` records those values plus the caller's unit/second argument and performs no callee invocation. Mode branches remain evidence-only; no battle, town, shop, or event meaning is assigned from the mode number.

The item-action effect dispatcher `0x20c6f` is transcribed at call-topology
level. It reads item-row byte `+0x0d` and word `+0x0e`; observed raw branches
are: `5/13→0x211a4`, `6→0x22af6` subcommand `0x14`,
`7→0x22af6/0x15`, `8→0x21082/0x37`, `9→0x21082/0x39`,
`10→0x21082/0x3e`, `11→0x1c4cc→0x1c2da` loop, `12→0x22997`,
`14→0x22d1b/0x1b`, `15→0x22866`, `16→0x22721`,
`17→0x21082/0x42`, `18→0x21082/0x46`, `19→0x21082/0x3b`,
`20/24→0x1c4cc→0x1cd17` loop, `21→0x2111a`,
`22→0x22d1b/0x16`, `23→0x2218a`. `NativeItemEffectRouteForType`
preserves the whole raw map; typed closures now supersede its opaque boundary
for 5/13 (HP restore with consume/retain split), 6/7 (consumable record-marker
clear plus HP restore), 8/9/10 (permanent base
AP/DP/DX), 11 (consumable MP restore), 12 (retained HIT/EV +15),
14/22 (retained marker application with randomized HP damage), 15/16
(retained derived DP/AP modifier), 17/18/19 (consumable max HP/max MP/MV
increase with type19 preserving EXP), 20/21/24 (retained reuse of a
row-selected native command damage record with distinct presentation paths),
and 23 (retained direct relocation with command23 MP debit). All observed
effect branches 5–24 now have typed post-confirm contracts; this does not
mean the item selector UI or indexed presentations are integrated.

Official IDA 9.4 also closes the small presentation helper `0x1e0db(value, digitBias, target)`: after a camera-bounds check it formats `value` as four decimal digits and appends four raw queue entries with position codes `2,7,12,17`, target index, and digit bytes; `0x1e1dc` writes a parallel four-byte queue from a global raw source. This is a presentation-queue ABI, not proof of HP/MP/damage/heal semantics. The adjacent `0x1debe(actor,x,y)` gate only checks active state, Manhattan adjacency, and equipped row byte `+0x0b <= 1`; it must not be promoted to a universal weapon max-range rule.

2026-08-26 第30戰正常GUI動態反證補充：`0x14237` 的 actor item row與
`0x1DEBE`內部重新查找target item row是兩個不同生命週期。候選geometry仍使用actor
的detached 23-byte row；score resolver呼叫`nativeAIPhysicalHelper1DEBE`時必須傳入
State已綁定的完整item table。任何caller把actor row傳成table都屬型別契約錯誤；正式
修正須同時覆蓋mode2與mode11／`0x14EF0`共用物理候選，並以target裝備item `0x1f`
以上的測試避免單列fixture再次掩蓋越界。缺完整表仍維持失敗即關閉。

同一動態重播的下一個反證是mode11 `0x15311` winner被誤送入`0x14B78`路徑檢查。
IDA已證實`0x15311`不呼叫移動函式：`[0x53C27]/[0x53C2B]`只作command effect／target
geometry；`0x1548E`才把另一組`[0x53C43]/[0x53C47]`送入`0x14B78`。正式規格因此
分成stationary command plan與physical movement plan：前者Path只保留actor origin，
但`NativeActionDestination`仍保存winner座標供presentation／effect owner使用；後者
維持可達性與direction path失敗即關閉。`0x14EF0→0x15311`與mode11 direct caller
必須共用stationary契約，不能只修一個入口。

`0x1548E`物理演出的FIGANI預檢不得把倉庫內的預匯出PNG子集誤當成完整原版
archive。若精確的`BattleFig*3+1`攻擊資源或`BattleFig*3`守方待機資源尚未在記憶體，
正式runtime可從玩家唯讀提供的`FIGANI.DAT`按需解碼。此補載必須是原子交易：先把
兩個resource的所有影格、透明mask、內嵌座標、descriptor `+6` delay與display
scheduler全部驗證到暫存值，全部成功後才發布到`figani`／`figMeta`／`figaniDelays`；
任一失敗不得留下半組資產，也不得退回其他figure、固定幀數或猜測delay。一般AI
物理owner與mode11 `0x1548E`共用同一預檢，避免晚期角色只在其中一條路徑失敗。

The remake has a data-only `battle.AppendNativePresentationDigits` adapter with right-alignment, bias, camera no-op, and raw position-code regression coverage. It deliberately stops before renderer, palette, SFX, or gameplay naming.

Official IDA 9.4 decompilation of the shared type-6/7 callee
`0x22af6(a1..a5)` iterates target indices from byte list `a4` and reads the
marker from the target runtime `record+a5`. A prior adapter incorrectly
modeled this as a parallel caller-owned `flags[]`; that assertion and API are
removed. A nonzero marker calls `0x1c916(target,10)` (base10 yields actual
9 HP restore), clears the same record byte, and accumulates
`4*effective(+0x21)`. Type6/7 select `a5=+0x25/+0x26`, then both jump through
`0x1b8e7` to consume their source slots. `ApplyNativeItemMarkerClearRestore`
preserves record-local marker mutation, sequential RNG, list order and atomic
source preflight; tracked IDs196/197 supply these routes. Status names and
presentation remain unknown.

Official IDA 9.4 decompilation of common callee `0x21082(a1..a7)` closes the corresponding word-write path: it reads one unit index from `a6`, adds the low 16 bits of `a2` to the word at `record+a3` (native wrap semantics), then calls `0x1b8e7(a1,a4)` to compact/remove the caller's inventory slot. `battle.ApplyNativeWordDeltaAndRemove` preserves explicit target/removal units, raw word offset, signed delta representation, and atomic bounds validation; it does not name the word or run renderer/effect callbacks.

The growth-marker callers around `0x22721/0x22866/0x22997` use `0x4e893`: 16-bit `rol3(state+0x9014)`, then `idiv 4` and the **remainder** in `EDX`, followed by `+2`. `fdother.NativeRNGStep`/`NativeRNGMarker` preserve this state transition and marker source. Any earlier interpretation as quotient-based growth marker is invalid and must not be used.

The shared state used by `0x4e893` is word `0x627b8`. LE fixup enumeration
finds exactly two references, the helper's own load and store. The address is
inside object 3's initialized pages and its executable image bytes are
`0x0000`; no save/load or chapter routine references it. Therefore its
verified lifecycle is process start at zero, then continuous mutation for the
life of that process, with no `FD2.SAV` persistence. The remake keeps this
`uint16` state separate from Go's normalized `math/rand` stream.

The Ebiten item action now commits the closed HP/MP families after the same
two-stage row-derived target validation: types 5/13 call the native HP restore
transaction and type 11 calls MP restore, preserving target-list order,
per-target RNG consumption, type-specific source retention/removal, compact
inventory cells, raw `+5 bit7`, and end-of-action state. Every runtime unit
must materialize a complete proven 0x50-byte item record before mutation; a
missing record rejects the entire transaction. Indexed effect presentation
and the remaining item families are still fail-closed.

Official IDA 9.4 decompilation of `0x22721(a1,count,indexBytes)` closes the first raw growth writer: it skips records whose `+0x22` marker is nonzero; for each zero marker it advances the shared RNG, writes `+0x22=(rng%4)+2`, computes `trunc(word(+0x48)*0.15+1)` using the native toward-zero `_CHP` helper, adds that low-word increment to `+0x48`, and accumulates `2*effective(+0x21)`. `battle.ApplyNativeRawWordStep` reproduces this batch mutation and score while leaving presentation and the `0x1317d` tail outside the adapter. It does not call the function for already-marked records or consume RNG for them.

The adjacent `0x22866` branch is byte-for-byte the same arithmetic with marker `+0x23` and word `+0x4a`; `battle.ApplyNativeRawWordStepAtOffsets` shares the implementation and regression without assigning either field a gameplay name.

The neighboring `0x22997` branch is a separate fixed-pair mutation: marker
`+0x24` is gated; successful units advance the same RNG and add `0x0f` to
derived HIT/EV `+0x4c/+0x4e`, then contribute
`2*effective(+0x21)` raw score. The type-12 item caller passes its final target
list to this helper and then goes directly to cleanup without `0x1b8e7`, so
the source is retained. `NativeItemHITEVStepRoute` /
`ApplyNativeItemHITEVStep` capture marker-gated RNG, 16-bit wrap, typed
HIT/EV increment and retention; tracked ID210 supplies this type. Presentation
and marker display name remain outside scope.

The `0x22d1b` path is separate from the word/pair modifier family. Its loop
skips a nonzero marker or class `0x19/0x1a`; otherwise the first RNG remainder
must be `<50`. It then calls `0x1c81f(unit,10)`, which consumes a **second**
RNG and applies `10*9/10 + (rng%100)*10/1000 = 9` HP damage, before a
**third** RNG writes `(rng%4)+2` to the marker. The earlier “two RNG draws /
fixed 10 HP damage” statement was incorrect and is removed.

`ApplyNativeRawApplication` preserves this three-draw sequence. Typed item
callers 14/22 select marker `+0x26/+0x27`, retain their source slots, and are
exposed by `ApplyNativeItemMarkerApplication`; tracked rows are ID212/57.
The marker/status display name and presentation remain fail-closed.

Official IDA 9.4 decompilation of `0x22253` closes the command-23 state write: after its indexed renderer work, it writes the supplied final `a13/a14` bytes to `record[+0]/record[+1]`. Caller `0x2218a` passes `0xff/0xff` as the pre-render pair and cursor globals as the final pair. `battle.SetNativeUnitCoordinateBytes` preserves only this raw write; movement pathfinding, camera, indexed presentation, and cursor semantics remain separate.

The item-type23 caller is now closed separately. `0x1bbdc` admits it only
when actor raw identity `+0x08==24` and max MP word `+0x46>=20`; the older
“class/level gate” label was wrong. After mode-6 destination confirmation,
`0x2218a` uses only the first target byte, calls `0x1ca89(actor,23)` (native
16-bit current-MP subtraction using command23 record cost20), and adds
`10*(target level + 30 when class is 9..24)` to the raw accumulator. It then
uses `0x22253` for the `0xff/0xff` exit and cursor-coordinate entry writes.
The item dispatcher does not call `0x1b8e7`, so tracked item ID101 is
retained; its row word1 is ignored by this handler.
`NativeItemRelocationRoute` / `ApplyNativeItemRelocation` preserve this
post-confirm state transaction, first-target behavior and MP wrap. Literal
target code 6's destination predicate is now executable too. Apart from the selected
target, any record at the destination with raw `+5 bit0==0` blocks admission.
The 29×20 table returned by `0x4e555(selector)` is exported as editable
`native_movement_cost_rows.json`; selector normally uses target class `+0x20`,
is overridden to 1 for `+7==0x1c`, or to 19 for the recovered `0x1f183`
class/race gate. The destination is **refused** when the resolved terrain index
holds literal 20（不可通行）：`0x11702` 取 `costRow[地形碼]`，`0x11706 cmp eax,0x14`
相等就 `je 0x117A9` 回到輸入迴圈。表本身在 2026-09-11 修正過一次整份錯位
（linear `0x61646` 對到檔案 `0x55446`，不是 `0x55445`），詳見
[108](108-terrain-cost-and-move-confirm-20260911.md) §1、§3。
`NativeRelocationDestinationAllowed` preserves those gates and rejects
malformed tables/counts. Terrain-index production through `0x12e38` is already
the raw cursor/FDSHAP resolver boundary. Ebiten now keeps the selected first
target and opens a distinct destination cursor, admitting only cells accepted
by `NativeRelocationDestinationAllowed`. Both first-target cancel and
destination cancel return directly to the caller-owned item panel; the older
destination-to-first-target behavior was a remake invention and is removed.
2026-08-22 runtime correction: destination confirmation先在私有records驗證
command23 MP subtraction及raw coordinates，並要求精確逐格
`NativeTerrainMoveCodes` provenance；之後依序執行八段palette與兩次完整
27-present indexed renderer，第二次完成後才原子發布交易。任一前置缺件都在
第一個sample／frame前失敗。代表性正常玩家路徑仍須抽驗同狀態鏡頭、流程、結算與音訊；逐幀及逐音訊一致不作完成門檻。

The surrounding selector/grid lifecycle is caller-closed. Item target entry
writes the global selector as `row[+0x12]+2`, while its first target field is
built from `row[+0x10]`, the type-23 inner marker, and `row[+0x15]`.
Immediately after the first `0x115b6` returns, `0x4dbfc` resets all runtime
cell byte `+3` values and the global selector returns to `1`; the final target
list is then built from `row[+0x12]` and reset again. Type23 subsequently
passes literal target code `6` to `0x115b6` while the global selector remains
`1`: it does **not** materialize global selector 6. The indexed compositor
does preserve the separately verified global-selector-6 mutation primitive
(terrain draw, selected cell byte `+3=0`, then foreground), but its production
owner is a different, still-unintegrated battle presentation path.

2026-08-22 畫面所有權更正：物品第一階段目標欄位已由上述 row 欄位建立，且
正式 `0x11CAC` 索引組合器可消費可繪製的 global selector 1..5；這一層屬於
`RUNTIME-E1`，不等於物品效果演出或一般玩家 E2。舊的正規化地圖曾在原生
組合器失敗前另畫綠色目標、青色傳送目的地與橘色 command 0 半透明方塊；三者
都沒有原版畫面證據，且會在原生素材缺失時留下看似成功的替代介面，因此不再
作正式後備畫面。完整 raw 欄位、HUD、LUT 或 range sprite 任一缺失時，畫面與
交易都維持失敗即關閉；物品效果的索引演出、不可用目標外觀、取消鍵語意及
global selector 6 的真正 production owner 仍列為未知。

2026-08-22 一般玩家窄證據：以未修改 `FD2.SAV` 從標題 CONTINUE 進第一戰，
四名我方角色 HP 都等於 MaxHP；索爾在正常物品面板選到 item 192 草藥
（`HP 040`）後按 Return，0.3、1.3 與 4.3 秒都仍留在同一物品列，沒有進入
地圖 target modal。這只把「type 5 HP 回復物品在已證實候選中沒有任何
`HP < MaxHP` 角色時，保留 caller-owned item panel」提升為窄 `PLAYER-E2`。
重製入口應在發布 selector／清除面板前完成此 gate；type 13、MP／marker／能力、
傷害與 relocation 物品不可由本實驗外推。擷取、雜湊與裁切像素檢查見
[`native-item-herb-fullhp-original-e2.json`](../data/ui-traces/native-item-herb-fullhp-original-e2.json)。

Caller-scope correction (Docker Capstone, 2026-07-26): `0x22253` is shared by the chapter-ending/post handler at `0x250cc`, not command-23-only. That path calls it after `0x1c2da` with unit index `1`, pre-render bytes `0xff/0xff`, and the selected record's raw `+0/+1` bytes, then continues to `0x25089` cleanup and `0x2bce5` ending rendering. The remake therefore treats `SetNativeUnitCoordinateBytes` as a shared raw writer only; command-23 selector, ending layout, renderer, and campaign transition remain independent fail-closed contracts.

The `0x25348` branch audit further fixes the ending-only order: FDOTHER frames `0x0d`, `0x0e`, `0x0f` are presented around `0x1c2da`; the shared `0x22253` write for unit `1` follows with raw `+0/+1`, frame `0x10` follows, and then `0x25089→0x2bce5` enters the terminal self-loop. This is call-order evidence only. The `0x24b14` return and frame IDs remain unnamed, and this branch must not be used as a generic battle→town/shop transition.

The ch26 item gate is now closed as a raw read-only primitive. Docker Capstone shows `0x24b14(item)` scanning units `0..15`, while `0x31860(unit,item)` first calls `0x1b8a6` and then compares only raw slots `0..count-1` through `0x1b722` at `record+0x0b+2*slot`; it does not independently verify that those slots are occupied. `battle.FindNativeInventoryItemInUnit` and `FindNativeInventoryItem` preserve that count-sized scan, return the first raw `(unit,slot)` for an editable gate, and never remove or mutate a cell. `battle.NativeInventoryRecords` now materializes only the proven `InventorySlots` + `NativeInventoryFlags` cells for a complete 16-unit runtime roster; campaign `partyHasItemID` uses this raw gate when provenance is complete and retains normalized inventory only as an explicit fallback. The native `0x24b14` success/failure result is therefore not a recipe, reward, camp filter, or item-consumption proof; ch26's later success/missing presentation remains a separate handler branch.
Portrait text correction (official IDA, 2026-07-26): the epilogue selector at `0x2c8f7..0x2c8f9` is controlled by the outer `edi` portrait-loop counter, not a bitwise `|45` expression. It is `unit[+8]+0x0c` while `edi < 0xdc`, then fixed current-FDTXT index `0x2d`. `Montage.PlanPortraitText` preserves this exact branch and rejects short unit records; no text renderer is inferred from the mapping.

Persistent identity lookup is separately closed at `0x24bde`: Docker Capstone shows a caller-supplied count loop over the persistent `[0x53bf7]` array, stride `0x50`, comparing only the unsigned byte at record `+0x08`, with native boolean success/failure. `battle.FindNativePersistentIdentity` preserves the first raw index, explicit count/capacity validation, and read-only behavior. This is an identity-table primitive only; it does not rename `+8` as portrait, Fig, NPC, or a general character alias.

The adjacent `0x24d22(arg)` boundary remains evidence-only. IDA Pro 9.4 and
Capstone show `arg!=0` writing only its low byte to raw global `0x51a10` and
returning; `arg==0` instead allocates `latch*0x138` bytes, copies from
`0x53aff + (0xc0-latch)*0x138`, then copies rows in descending order
(`0xbf-latch` down through `0`) before a final `0x138`-byte copy and
`0x37416` free. The ch23 caller only takes the non-zero setter branch for
stages 2..14. Direct data xrefs for `0x51a10` remain local to the helper, but
the `dword_53C03==23` branch of `0x11eee`, reached by `0x11cac`, compares
`[0x46c]` with `[0x539f8]` at `0x120a7` and calls `0x24d22(0)` at `0x120af`
only after a BIOS-tick change, then stores the new tick at `0x120b9`. This
proves the exact tick gate and an indirect consumer and
supports the bounded annotation “312-byte staging row-rotation raw latch”;
it does not justify a generic frame, palette, or UI name. IDA also shows
`0x11cac(1)` and `0x11cac(0)` share an indexed chain through
`0x11eee`／`0x122dc`／`0x127a9`／`0x1acf3` and a 456-stride `0x11eb0` copy,
with only the zero argument calling `0x4dfcc`; its IDA `BYTE1(v2)=-32` and
Capstone `mov ah,0xe0` fix the palette write window at DAC indexes `0xe0..0xef`,
not the previously stated low-index window. The direct caller still does not read
`0x51a10`. The same ch23 audit fixes `0x17aa9(1)` as a DOS BIOS
tick wait and `0x11d40(0,255,ESI)` as twelve register-bound full-DAC updates per
outer stage, five stages total (`ESI=0..59`; no reset at the stage boundary). The
remake now has raw `RotateNativeCh23Rows` and
`ApplyNativeCh23PaletteCycle` primitives, plus two strictly validated
`native_ch23_loop` candidate beats that preserve every loop call site, the
30/12 repetition counts, register-shaped arguments, and stage values 2..14.
The runner now requires an explicit raw-latch callback for every non-zero
`0x24d22(stage)` setter and deliberately does **not** rotate rows by itself;
the `arg==0` copy belongs to the BIOS-tick-gated shared consumer. It therefore
fails closed while the raw state/latch adapter is absent, instead of turning a
handler schedule into an inferred renderer. The same
case-23 branch passes `0x53aff`, row stride `0x138`, and `0xc0` rows to
`0x11eb0`。重新核對 `0x10652..0x1088d` 後，raw 載入器的擁有者邊界已收窄：
當 `[0x53c03]==0x17` 時，`0x107dd` 精確配置 `0xea00` bytes 並寫入
`[0x53aff]`；`0x107ef..0x10804` 保留資源值 `0x1a4d`、raw 參數／索引
`0x2a` 與傳給 `0x111ba` 的既有 `[0x53b03]` handle；`0x10809..0x10820`
保留 `0x4e63d` 的原始堆疊形狀，接著 `0x10823..0x10831` 釋放並清零
`[0x53b03]`；`0x1083b` 呼叫 `0x24d22(0)`。這證明 raw ch23 staging
配置與清理邊界；IDA 的同函式資料表已將該載入值對到 `FDOTHER.DAT` archive
entry #42（輸入檔雜湊見 [`fd2-reference-files.json`](../data/fd2-reference-files.json)），
但不以推測名稱取代 #42 的 raw identity。`0x11EB0` 的共用尾端已證實將
312×192 複製到固定線性目的地 `0xA0504`。固定版二進位的
`byte_51A10` raw seed 是 `0x01`，但 `0x24c1e` 在每個內層 draw 之前已先
寫入 stage 2..14；因此舊規格把 handler 入口 latch 列為阻擋是錯誤斷言，
現已撤銷。`0x11cac` 內的共用 indexed 消費鏈是 `0x11eee→0x122dc→
0x127a9→0x1acf3→0x11eb0`，ch23 直接 call-site 是 `0x24c63` 與
`0x24cd3`。這是靜態 E1 consumer 證據；production adapter 與一般玩家 E2
仍是不同閘門。完整原始證據見
[`fd2_ch23_post_ida.txt`](../data/ida/fd2_ch23_post_ida.txt).

IDA data-xref 與函式資料流稽核在不替欄位命名的前提下收窄擁有者邊界：`0x53aff` 由
raw `0x10652..0x1088d` 載入器配置／清理，再交給 `0x11eee`／`0x24d22` 消費；
`0x51a10` 只在 `0x24d22` 內讀寫；`0x539f8` 只由 `0x11eee` tick gate 比較／
寫回。offset globals `0x53aed`、`0x53af1`、`0x53af5` 則由共用函式
`0x12eaa`、`0x1300d`、`0x13185`、`0x13315` 寫入，包含明示的 `0x18`／零值
哨兵與累加更新。2026-08-21 進一步證實這些值只在四個移動／呈現函式內暫時
寫入，每個函式在返回前都由 `0x12ff4` 或 `0x13153` 共同尾端清零；
`sub_24C1E` 既不在這些函式內，也不呼叫它們。因此只對 ch23 handler 的
quiescent loops，三個 offset 都以零進入 `sub_11EEE`。這項結論不授權建立
camera、viewport、framebuffer 或 `nativeMapWork` 高階別名，也不可外推到
角色移動中的其他 caller。

The narrow executable boundary is now represented by
`fdother.DecodeNativeCh23Stage`／`BlitNativeCh23Stage`: they require archive
entry #42, exact 312×192 geometry, a `0x138`-stride `0xea00` staging surface,
and transparent `0x4e63d` blitting, while leaving the indexed state/latch
adapter outside the production handler.

### raw ch23／玩家第 24 戰戰後 indexed adapter 規格（2026-08-21）

本節是 `postbattle_ch24_persist` 的實作閘門。它只使用上述已證實 raw contract，
不再重開入口 latch，也不把 DOS BIOS 時刻或三個 transient offset 猜成新資料欄位。

1. **具型別輸入**：只接受固定雜湊的 `FDOTHER.DAT` entry #42、單幀
   312×192、`0x138` stride／`0xea00` staging；目前戰鬥必須保有完整
   `nativeMapAssets`、`NativeMapViewState`、HUD、selector cache、
   `0x25680` work、320×200 VGA 與 768-byte DAC。任何一項缺少或形狀錯誤，
   在改動 campaign、party、clock、buffer 或 palette 前拒絕整拍。
2. **初始 staging 與 latch**：entry #42 先經已證實的透明 blit 建立私有
   staging。每個 outer stage 必須先執行 setter，再開始 inner draw；第一段
   stage 2..9 各 30 draw，第二段 stage 10..14 各 12 draw。固定 seed `0x01`
   不進正式狀態，也不得改變 stage-before-draw 順序。
3. **BIOS tick gate**：adapter 保留一個獨立的 signed low-word snapshot，
   每次 draw 使用既有 `nativeBIOSClock` 取樣。只有本次 raw tick 與 snapshot
   不同時，才以當前 latch 呼叫 `RotateNativeCh23Rows`，成功後將 snapshot
   更新成該 raw tick；相同時不旋轉。第一個 draw 的結果由同一 gate 決定，
   不硬編成一定旋轉或一定不旋轉。每個 draw 後的 `0x17aa9(1)` 仍以一個
   BIOS tick 的阻塞間隔推進；60 Hz 顯示只負責承載等待，不取代 raw tick 比較。
4. **indexed composition**：每次 draw 先把 staging 以 312-byte source stride
   複製到 work `+0x8088` 的 456-byte destination stride；三個 raw offset 對本
   handler 固定為零。接著沿既有 `ComposeNativeFrame` 執行 terrain→range→
   unit／foreground→HUD→312×192 viewport copy，保留透明 terrain 對 staging
   的實際消費，不用 RGBA 疊圖或靜態 PNG 近似。
5. **DAC 順序**：第一段 `0x11cac(1)` 不執行 ch23 的額外 palette cycle。
   第二段每個 draw 先用固定 baseline DAC 計算
   `max(component-rawESI,0)`，`rawESI` 從 0 連續到 59；再依 `0x11cac(0)`
   呼叫 palette cycle。該 cycle 另保留 `word_60000` snapshot：只有
   `uint16(rawTick-snapshot) >= 2` 時，才把 process-local 0..15 phase 加一、
   將 raw table `0x60003` 的 16 組 RGB 覆寫到 DAC `0xe0..0xef`，並更新
   snapshot；未達門檻時不覆寫。不得把五個 stage 的 ESI 各自重設、把每次
   draw 誤當一次 phase advance，或把高位 palette window 改成低位索引。
   handler 入口的 `word_60000`／`byte_60002` 精確值尚無一般玩家快照；E1
   沿用程序內相對 phase，並以 adapter 啟動時已 materialize 的 BIOS tick
   初始化 timer snapshot，明列為 E2 差距，不假稱首相位精確。
6. **非同步、原子與存檔邊界**：演出由單一 blocking job 逐次發布 draw，期間
   鎖住玩家輸入與 cutscene save；資產在第一個可見步驟前完整 preflight。
   後續任何 compose／palette／buffer 錯誤都回復 staging、work、VGA、DAC、
   native clock／tick snapshot、palette phase 與 beat cursor，且不得執行
   `sync_party` 或 chapter increment。
7. **戰役 handoff**：兩段 loop 完成後才允許 handler 的 `sync_party` 與
   `set_chapter(24)`，正式節點為
   `battle_ch24→postbattle_ch24_persist→preparation_ch25→story_ch25`。
   `preparation_ch25` 是存檔允許的 node boundary；不可誤接成
   `preparation_ch24`，也不可直接跳到下一場戰鬥。
8. **驗收**：E1 至少覆蓋 stage/setter-before-draw、240＋60 次 draw、每次
   一 tick wait、ESI 0..59、tick 相同／變化兩臂、row wrap、零 offset seed、
   DAC 操作順序、錯誤回復、cutscene save 拒絕、party sync 與
   `preparation_ch25` save/load。這些回歸通過後可建立 production binding；
   未修改原版同狀態影像／時序仍另標 PLAYER-E2，不反向阻擋已證實的 E1。

**2026-08-21 正式執行期結果（RUNTIME-E1）**：上述規格已由
`native_ch23_post.go`、`SeedNativeCh23Staging` 與 production binding 消費。
決定性測試覆蓋 setter-before-draw、240＋60 次 draw、相對 BIOS tick、兩拍
palette gate、ESI 0..59、失敗原子回復與 callback 邊界；正常戰役回歸另從
`battle_ch24` 的戰果確認進入 `postbattle_ch24_persist`，保留 map23 的70筆
FDFIELD＋16筆 LOADCH runtime，完成 `sync_party` 後進
`preparation_ch25` 並驗證存檔／讀檔。這解除的是正式 E1 gate；原版 handler
入口的程序相位、同狀態逐幀影像與實際時序仍屬 PLAYER-E2，不得寫成逐像素完成。

相鄰的 ch22 `0x2189a` 稽核遵循相同的非破壞性規則。IDA data-xref 顯示 caller
直接讀取共用 `0x53a49`／`0x53aa9`／`0x53aad`／`0x53a6d`，但沒有在此函式
寫入；同一批 globals 也被多個地圖、角色、轉場與 indexed caller 消費。
`0x53b03` 仍是 raw resource loader handle，`0x53b07`／`0x53b0b` 則由共用
呈現函式寫入，再由 indexed 路徑讀取。這只是擁有者邊界證據，不授權把任何
欄位別名成 camera、portrait、effect 或 framebuffer；`native_2189a_loop`
因此仍維持失敗即關閉。

The adjacent `0x24e80` handler contains one independent raw mutation loop: for runtime indices `0x10 <= i < caller_count`, records with byte `+0x07 == 0x1f` receive `+0=0x10` and `+1=0x06`. `battle.RewriteNativeMarker1F` preserves the explicit start/count, matching-marker-only writes, and bounds validation. The bytes remain unnamed and are not treated as roster identity or renderer state.

The mutation core after a selected `0x11506` pair is independently transcribed: copy runtime→persistent `0x50` bytes; clear persistent bytes `+0x22..+0x27`; mask persistent byte `+0x05` with `1`; if the result is not `1`, copy word `+0x42` to `+0x40`; always copy word `+0x46` to `+0x44`. `battle.ApplyNativePersistentRecordCopy` implements only this raw core with atomic bounds validation. The preceding `0x3453e` zero-identity/inactive gate and trailing `0x1145a` call remain outside the helper and outside remake sync semantics.

The preceding `0x3453e(index)` predicate is now closed independently: it returns exactly `record[index*0x50+0x05] & 1` and performs no write. `battle.NativeRecordByte5Bit0` preserves this mask/bounds contract without labeling the bit as acted, alive, or active; callers must still prove their own higher-level gate.

   The `0x1145a(persistentIndex)` tail is also data-flow closed: it starts signed base words at record `+0x37`, `+0x39`, and `+0x3e`; scans eight cells; only a cell flag with bit `0x40` set causes its item byte `+1` to index `0x4e56c`; effect words `+1`, `+5`, `+3`, and `+7` accumulate into raw destinations `+0x48`, `+0x4a`, `+0x4c`, and `+0x4e`. All 215 materialized rows now cross-check those little-endian words against normalized AP/HIT/DP/EV without a mismatch, fixing native accumulation order as AP/DP/HIT/EV. `battle.ApplyNativeEquipmentRecalc` preserves the raw operation with atomic bounds validation and 16-bit wrapping. Existing `campaign.RecomputeEquipment` remains a normalized projection; the cross-check closes these four equipment words, not the remaining effect fields or complete campaign byte identity.

The shared item-row helper `0x4e56c(item)` is now bounded at the proven arithmetic boundary: it returns a pointer at linear table base `0x602ad + item*0x17` (23-byte rows). Byte comparison fixes the corresponding EXE file view at `0x540ad`, one byte after the normalized/guide exporter view at `0x540ac`; each raw row consequently ends with the next normalized row's leading byte. `native_item_effect_rows.json` now materializes the 215 known selectors as a byte-exact prefix, and `LoadNativeItemEffectRowPrefix` enforces consecutive IDs and exact 23-byte rows. `battle.NativeItemEffectRowOffset` exposes only the table-relative offset for a byte-sized selector. The fixture is not proof that the native table ends at ID 214, and unnamed row fields remain disconnected from normalized `ItemStats`.

The type 8/9/0xa branch of `0x20c6f` is now closed beyond raw topology. The
`0x1145a` base/equipment data flow plus the 215-row raw-vs-normalized
cross-check identifies persistent offsets `+0x37/+0x39/+0x3e` as base
AP/DP/DX. Each branch passes row word `+0xe` to `0x21082`, permanently adds it
to the corresponding base stat, calls the proven synthesis path, and removes
the source slot. Known raw item IDs 198/199/200 carry amounts 9/9/7.
`battle.NativeItemWordDeltaRouteForType` exposes a typed AP/DP/DX contract;
presentation selectors and item labels remain outside this closure. The
shared callee's type17–19 routes are independently closed rather than
inheriting these base-stat labels.

Type17/18 pass row amount20 to max HP `+0x42` / max MP `+0x46`. Type19 passes
amount1 to word `+0x3b`; its caller saves byte `+0x3c` before `0x21082` and
restores it afterward. Existing class-change provenance identifies `+0x3b`
as MV and `+0x3c` as EXP, so the net operation is MV-byte +1 with EXP
unchanged. All three paths consume their source slots inside `0x21082`.
`NativeItemCapacityStepRoute` / `ApplyNativeItemCapacityStep` preserve these
typed mutations, type19's cross-byte save/restore, and atomic removal;
tracked IDs94/95/96 fix the amounts.

The `0x211a4(actor,count,targetBytes,amount)` ABI is now closed by official IDA 9.4 pseudocode: item-action caller
`0x20c6f(a1,a2,a3,a4)` passes `a3/a4` unchanged as count/list and supplies item-row word `+0x0e` as amount. The callee enters `0x1c4cc`/`0x1c2da`
with raw subcommand `0xd`, then iterates the byte list in order and calls
`0x1c916(target,amount)` before `0x1e0db`.
Canonical Capstone also finds a second direct caller, `0x285ed`, outside the
item dispatcher: under opaque selector `0x21` it prepares a byte list, passes
raw amount `0x320`, and reuses the same helper.  Therefore this is a shared
list-driven raw mutation/presentation primitive, not a type-5/13-only
function. That shared-callee fact does not erase the item caller's semantics:
`0x20c6f` type 5 and 13 both supply row word `+0x0e` to the proven current-HP
`+0x40` / max-HP `+0x42` restore path; after return, type 5 alone jumps through
`0x1b8e7` to consume its source slot, while type 13 goes directly to cleanup
and retains it. `battle.ApplyNativeItemHPRestore` preserves the sequential
RNG/mutation/score loop, full target/source preflight, and this consumption
branch. Item display names and presentation asset provenance remain
fail-closed.

Official IDA 9.4 pseudocode now closes the previously opaque presentation callers without naming their gameplay effect. `0x1c4cc(a1, subcommand, count, targetBytes)` copies three 33-byte global frame tables, snapshots the indexed 456-stride buffer, iterates `frame < frameCount[subcommand]`, selects a frame from `frameBank[subcommand]`, redraws each supplied target's visible 24×24 cell when it is inside the camera bounds, presents the 312×192 viewport, and emits only the observed subcommand/frame-specific SFX branches before a BIOS-tick wait. `0x1c2da(a1, subcommand, count, targetBytes)` starts the same presentation family with SFX index 1, redraws each target through the indexed pointer bank selected by `12*unitVisual + currentCycle` (with the native `cycle==3` remap), then performs five restore/present pairs before returning the saved buffer. `0x211a4` calls both with raw subcommand `13` before the per-target `0x1c916` mutation. This closes the caller ABI, frame ordering, camera bounds, and restore cadence only; the amount's gameplay meaning, upstream target-selection policy, SFX labels, and native renderer asset provenance remain opaque and fail-closed.

The same IDA pass closes the type `20/24` presentation loop at `0x1cd17(a1, subcommand, count, targetBytes)`: it copies a 30-byte frame-remap table, runs exactly ten frames, restores the saved indexed buffer before every frame, redraws each camera-visible target through `0x4dc34` using `7-(frame mod 8)` as the raw blend argument, presents the same 312×192 viewport, waits one BIOS tick, then restores the original frame. This is a distinct ten-frame path from `0x1c4cc`/`0x1c2da`; the presentation body itself performs no gameplay mutation. The later caller closure below proves the separate row-selected command-damage loop. The compatibility predicate used by the item selector is also exact at `0x1c1c3(actor,item)`: `0x4e53e(actor class)` supplies six raw item bytes and the predicate compares item-row byte `+0` against those six entries. The six-byte table and row byte remain opaque inputs; no class/equipment name is inferred.

The table provenance is now closed at `0x4e53e(class)`: it returns `0x6188a + class*7`, so the selector's six-byte comparison consumes bytes `row+0..row+5` and leaves `row+6` opaque. `battle.NativeClassCompatibilityRowOffset` and `NativeClassItemCompatible` preserve this address/length contract with bounds and short-row rejection. This is a raw selector adapter only; it does not expose a normalized class or item compatibility field.

The shared `0x1c916` HP mutation core is separately executable as
`battle.ApplyNativeRawHPRestore`: it advances the Docker-verified 16-bit RNG,
applies `amount*9/10 + (rng%100)*amount/1000`, clamps current HP `+0x40` to
max HP `+0x42`, and preserves the native raw score gate (`record+0x07 < 0x4b`,
class byte range `9..24` adds `0x1e`, score factor
`40*effective*delta/max`). The primitive alone does not imply an item; the
closed type5/13 caller contract above supplies that scope.

The sibling `0x1c9dd` MP mutation is captured by
`battle.ApplyNativeRawMPRestore`: the same RNG and amount arithmetic writes
current MP `+0x44` capped by max MP `+0x46`, while its score uses only
`record+0x21` (no HP routine's class-range bonus). The type-11 item caller is
now closed around that primitive: it skips a target with zero max MP without
advancing RNG, restores remaining targets in list order, then consumes the
source slot via `0x1b8e7`. `ApplyNativeItemMPRestore` preserves the whole
atomic transaction; tracked IDs206/207 supply amounts 80/200. Presentation
and display names remain outside this closure.

Types20/21/24 all pass the item-row word as the command ID to
`0x1c75e(target,commandID)` for every target and queue the numeric result
through `0x1e0db`. Types20/24 use the ten-frame `0x1cd17` presentation;
type21 reaches the distinct indexed `0x1cac7` helper through `0x2111a`.
Neither path mutates gameplay state before the shared damage loop. The
dispatcher performs neither `0x1ca89` command-MP debit nor `0x1b8e7`
inventory removal. Tracked type20 IDs11/56/60 select commands2/0/2, type21
IDs29/38/51/99 select 6/1/7/6, and type24 ID79 selects command3.
`NativeItemCommandDamageRoute` and `ApplyNativeItemCommandDamage` preserve
the presentation distinction, retained-source, no-MP-debit and sequential
target-damage contract without assigning item display names. A previous
adapter incorrectly substituted Go `math/rand` for both calls. Direct
Capstone at `0x1c7ed` and `0x1c869` proves both are `0x4e893`; the adapter,
player command 0 runtime, and item types20/21/24 now consume the same
process-lifetime `uint16` state (one step on miss, two on hit).

The Ebiten item target transaction now also executes types6/7, 12, 14–16 and
20/21/24. It synchronizes raw transient markers, HP, AP/DP/HIT/EV and compact
inventory back to Units; retained-source families remain retained. This is a
mutation/runtime closure only: each branch's indexed effect presentation is
still pending and must not be represented as restored.

The earlier attribution of a word subtract to `0x1cac7` was an address error:
that arithmetic belongs to `0x1ca89`, the independently verified command MP
debit helper. `battle.ApplyNativeRawWordSubtract` retains only that raw
arithmetic boundary; type21 does not call it.

The corrected common `0x22af6` primitive is captured by
`ApplyNativeRawFlagRestore(records,targets,markerOffset,rng)`: it preflights
record bounds, reads and clears marker bytes in those records, invokes the
proven HP restore only for nonzero markers, and adds the raw `effective*4`
accumulator. It no longer accepts or mutates a detached flag array.

Caller-level evidence around `0x24838` must remain separate from the raw lookup adapters. It first branches on `0x24b14(0x64)`; the success arm presents text `#8` and calls `0x112a5(0x16)`. It then branches on `0x24bde(0x12)`: hit presents text `#10`, acting `#0x48`, and `0x32975(0x11)`; miss branches on global count `0x53bef < 0x0f`, choosing text `#13` plus `0x112a5(0x13)` or text `#12` plus `0x32975(0x11)`. Shared sync/presentation follows. These are address/order facts only; no item, character, chapter, or NPC names are inferred from the immediates.

The downstream `0x32975(index)` mutation is independently closed: it computes the selected runtime record at `base + index*0x50` and writes byte `+0x05 = 1`, overwriting the entire byte. `battle.SetNativeRecordByte5One` preserves that overwrite and bounds behavior. It is intentionally separate from the `0x13512` bit7 setter and does not name byte5 as acted, turn, or action state.

### 2026-07-27 — constructor inventory flag materialization

Official IDA 9.4 pseudocode for `0x10c50` closes the constructor's eight raw
inventory flags. The first cell always receives `0x40`; if source byte 0 is
`0xff`, source byte 1 is placed in that first item cell and the second flag is
reserved `0x80`; otherwise the second flag is also `0x40`. Source bytes 2..7
copy to the remaining item cells, with flag `0x00` for a present item and
`0x80` for source `0xff`. `battle.NativeInventoryFlagsFromSource` preserves
only those byte writes, and `NativeInventoryCompactEligible` applies the
caller gate as a signed-byte test: `0x40` and `0x00` are eligible, `0x80` is
not. `Load`/`PartyUnits` retain these flags when the eight `inventory_slots`
source is present; legacy JSON remains a conservative projection. This fixes
the former incorrect “un-equipped only” description and does not assign an
item category or church service name.

### 2026-07-29 — 敵方行動模式的來源與可編輯資料契約

`0x10FB6..0x10FC8` 證實 FDFIELD 名冊列 `b17/b18/b19/b2` 依序建立
執行期記錄 `+0x34/+0x35/+0x36/+0x3D`。其中只有
`record+0x34 & 0x0F` 是 `0x13A9F` 的分派值；同一位元組的高四位及
個別 bit 另有使用者，不得把整個 byte 序列化成有名稱的單一列舉。

資料管線現在逐筆保存 `native_record_byte34/35/36`，`Unit` 以各自的
`HasNativeRecordByte*` 記錄來源完整性；`NativeAIModeRecordForUnit`
只有四個必要來源都存在時才建立原始記錄並交給
`fdother.PlanNativeUnitMode`。`SetNativeAIModeRange` 對應 `0x3419C`
的 inclusive range 與 `(old & 0xF0) | mode`，`SetNativeAIModeByte`
則保存章節處理器與 mode-5 完成路徑的整個 byte overwrite。

[`fdfield_native_ai_modes.json`](../data/fdfield_native_ai_modes.json)
固定同一份 FDFIELD.DAT 的 33 圖、1887 筆分布；低四位只出現
0、1、2、3、4、5、7、8、9、10。這項閉合只讓原始行為節點可編輯、
可驗證；`NextAIPlan` 尚未讀取它們，模式名稱與 0x13A9F 各分支的完整
遊戲語意仍採失敗即停止，不以 `set_ai:berserk` 或重製近似補猜。

模式 2／11 的控制流已有更窄的可執行契約：
`fdother.PlanNativeUnitMode2` 固定 `0x14EF0` 失敗後為
`0x14237→0x13C06→0x13FD4`，明確排除 `0x13E9C`；`PlanNativeUnitMode11`
保存 `[0x53C23]` 與 `[0x53C4F]` 兩個獨立 signed `>=6` gate，以及
第一段執行後仍會評估第二段的順序。`battle.ApplyNativeAIIdleRecovery`
另保存 `0x13FD4` 的 raw `+0x25/+0x26` 零值 gate 與
`min(currentHP+floor(maxHP/5),maxHP)`。玩家休息正式路徑也已刪除錯誤的
「至少回復 1」近似，改讀 `NativeTransient[3:5]`。

`fdother.PlanNativeUnitMode0`／`PlanNativeUnitMode1` 也只保存原始
`0x14EF0`／`0x14121`／`0x13E9C`／`0x13FD4` 的巢狀回傳順序；它們是
E0 控制流資料化，不是玩法名稱或正式 `NextAIPlan` 接線。缺少 raw 回傳
來源時必須失敗即關閉。

`fdother.PlanNativeUnitMode3/4/5/7/9/10` 同樣保存已證實的 lookup、
移動、事件狀態、座標比對與 raw writes；mode 5 的抵達後寫入只以
`EventRecordType` byte gate 表示。這些 helper 仍是 E0 控制流資料化，
不授權正式 AI planner、交易或呈現消費端。

模式 11 的唯一已知 runtime source 是全域事件 82 handler `0x35F92`：
battle-local state entry `+0x10` 等於 4 時，`0x36078` 透過
`0x3419C(20,20,11)` 只改單位索引 20 的低四位。它位於
`0x51B91 + 82*4`，且合法 IDA 顯示多個通用 dispatcher 交叉參照；
一般玩家觸發條件仍未閉合，33 張 FDFIELD 格子事件表也沒有 event 82，
不得命名成踩格、章節或人物事件。

事件 82 的資料來源稽核已再收窄：固定雜湊的 FDFIELD 全 33 圖中，
turn-events、格子事件、特殊寶物列與單位後處理列都沒有 payload 82；
四個 EXE 硬編碼 `0x1AA1D` 單列也只給 kind0 物品 D3、D5、0x65、0x0B。
因此目前沒有已知 serialized producer；但 runtime `+0x31..+0x33` 的所有
後續 writer 尚未閉合，SDD 仍將 event 82 標成未知可達性，而非 dead code。

寶物資料邊界則已完整版本化：`tools/sync_native_treasures.py` 從
FDFIELD composition/control 與 FDSHAP flags 重建全 33 圖
`treasure_slots`、`treasure_hidden` 和 16 槽 reward 定義。
type0/1 可執行物品／金錢；其他 type 保存為 `event` 與 `native_type`，
`ClaimTreasure` 在 handler 尚未資料化時拒絕取得且不標記 opened。

第一條特殊寶物 handler 已完成垂直切片。map25 slots0..4 共用 event58；
`0x354FE` 依 slot 查 `0x5274E` 五物品
`[0x1D,0x2B,0x33,0x3D,0x47]`，滿八格時不改狀態，成功則透過原始
inventory reservation primitive 加入對應物品，並共同關閉 slots0..4。
規則由 `extract_native_treasure_event_rules.py` 綁定 FD2.EXE 雜湊後輸出，
再嵌入 map25 editable asset；runtime 不含 handler 位址捷徑。

FDFIELD 控制段 `+0x33` 起的 32 bytes 已更正為 16 筆
`(event_id, selector)` 格子事件列。地圖構成 event-word low5 是 1-based
slot；只有 FDSHAP 地形控制 byte0 的 `0x20/0x40` 皆未設置時才採此解釋。
33 張可編輯 `map.json` 保存 `native_field_event_slots` 與
`native_field_events`；`battle.NativeFieldEventIDAt` 僅執行已證實的
slot、`0xFF` 與 selector gate，尚未猜測性 dispatch 未解 handler。

### 2026-07-29 — current-runtime snapshot 的原生名冊邊界

合法 IDA Pro 9.4 直接指令已閉合 `0x10010` 的五個 plaintext 區域：
`FD2.SAV+0x0000` 的 `0x08A3` bytes 是 FDFIELD 控制段的執行期映像，
`+0x08A3` 固定 `0x0A00` bytes 是 persistent roster，
`+0x12A3` 是由 header runtime count 限定的 runtime roster，
`+0x30A3` 是 32-byte battle-local event state，`+0x30C3` 是
18-byte header。
header `+0/+1/+9` 分別寫入
`[0x53BEF]/[0x53BEB]/[0x53BFB]`，因此是 turn counter、runtime count、
persistent count；舊工具把 `+0` 稱為 persistent count 的斷言已刪除。

`fdsave.InspectCurrentSnapshot` 現保存兩份原始 `0x50`-byte 名冊、
`0x0000..0x08A2` `NativeFieldControl`、`0x30A3..0x30C2` battle-local
event state 與
18-byte header，並對 runtime count `<=96`、persistent count `<=32`
採失敗即關閉。使用者目前
checksum-valid 的未修改快照實測得到 persistent identity
`[0,9,4,30]`，依固定角色表是索爾、悠妮、亞雷斯、蓋亞。此動態快照不是
固定版本 fixture，也不證明原生 LOAD／CONTINUE 已完成；identity/class
catalog 與正式 party materialization 已由下一段閉合。控制映像、runtime
selector／record、timing 與 future-group constructor 的個別 adapters 已由
下文閉合；整組 `battle.State` 到正式控制器的原子交接仍未閉合。
2026-08-02 以合法 IDA Pro 9.4 重查後撤回「`0x4E031` 是戰鬥驅動器」：
該函式只把 absolute `0x41A` 的 word 複製到 `0x41C`；把兩個 word 視為
BIOS head/tail、進而解釋為丟棄待處理輸入，最多是外部 ABI 的強推論，不能
當作函式本體或重製端的已證實語意。第三分支返回 0
後，main 才在 `0x25DCE` 呼叫並循環重入共享戰鬥控制器 `0x117E7`。
逐指令證據見
[`fd2_current_snapshot_ida.txt`](../data/fd2_current_snapshot_ida.txt) 與
[`fd2_continue_controller_117e7_ida.txt`](../data/fd2_continue_controller_117e7_ida.txt)。
下述具型別 adapters 現已分別閉合控制映像、runtime units、timing 與
future-group constructor；chapter0 的未改寫 live 排程也已有嚴格
pending-group 綁定及原版快照測試。尚未閉合的是 handler 改寫 turn byte 後的
通用 chapter pending-group binding，及把整組候選狀態一次發布到正式
`Game`／controller 的 handoff。
FDFIELD 控制映像的來源、固定容量與 consumers 見
[`fd2_current_field_control_ida.txt`](../data/fd2_current_field_control_ida.txt)。

後續 IDA／Capstone 勘誤證實 `[0x53AD5]` 是 main 以 `malloc(0x20)`
建立的 pointer，不是32 bytes相鄰 globals 的起點。current-save writer
`0x1A03D..0x1A04C` 與 CONTINUE reader `0x10319..0x10328` 對這個
heap table 做完全對稱的 `0x20`-byte copy；`0x190F1/0x19246` 等路徑
再以 event index 讀／寫 byte。既有 `battle.State.NativeEventState`
已保存 ch25 index12、ch06 index17、AI index16 等窄 raw predicates，
因此 `CurrentSnapshot.Raw30A3` 已更名為 `NativeEventState[32]`。
這不替其餘 index 命名，也不接通 CONTINUE。直接證據見
[`fd2_current_event_state_ida.txt`](../data/fd2_current_event_state_ida.txt)。

### 2026-07-30 — `0x10652` 章節輔助圖形勘誤

合法 IDA Pro 9.4 將 `0x10652..0x1088D` 固定為只有三個 caller 的函式：
CONTINUE `0x101D7`、完整章節 loader `0x108A6`、ch22 post `0x24A9A`。
它先釋放 `[0x53AFF]/[0x53B03]`，再只針對 raw chapter
`9/17/21–25/27–29` 載入或展開特定 FDOTHER 資源；其他章節只留下
已清空的緩衝區。FDFIELD、FDSHAP、FDTXT 與 roster 的完整載入仍由
`0x1088D` 負責。

因此 handler exporter 的舊 `load_ch_bg` 名稱已撤回，改為
`prepare_chapter_aux_graphics`。這個可編輯節點仍無正式執行期降階；
compiler 必須回報 issue，不能猜成背景切換、重繪或完整 LOADCH。
【截至2026-07-30的歷史狀態；`0x2189A`／`0x24B4D` buffer owner 已由
2026-08-21 後續證據部分取代。】當時 ch22 post 對應的 indexed buffer owner
尚未完成，故維持失敗即關閉。
直接證據見
[`fd2_chapter_aux_graphics_10652_ida.txt`](../data/fd2_chapter_aux_graphics_10652_ida.txt)。

同次 canonical handler 重生把 ch29 post 的 `0x25870→0x1088D` 從舊
`load_ch_text` 改回 `loadch`。compiler 已刪除舊名的相容降階；即使提供
完整 binding，`load_ch_text` 也必須回報 unresolved，避免把完整 FDFIELD、
FDSHAP、FDTXT、roster loader 再次縮窄成文字切換。

後續已新增綁定同一 FD2.EXE SHA-256 的
`native_character_catalog.json`，只保存 32 筆 persistent identity 名稱與
原版 class 0–28 文字。`MaterializeNativePersistentPartyRecord`
可把單筆 record 的身份、職業、能力值、inventory flags/items、command mask、
transient bytes 與已證實傳給 `0x11019` 的 raw `+7` map selector key
投影成 `battle.Unit`；不把該 key 猜成 portrait／Fig，也不填座標、
出場狀態、spells、attack range 或章節節點。合法 IDA Pro 9.4 已證實
`0x30B07..0x30B17` 與 `0x310B5..0x310C9` 都直接以 record `+0x20`
加 FDTXT 索引 150 顯示職業，沒有 0–26 上限；固定雜湊
`FDTXT_000.bin` 的索引 176／177／178 分別是「？？？」、兩個全形空格、
「？？？」。因此 class 27 必須保留原版空白文字，class 28 必須顯示
「？？？」；舊 `cls28`、`?`、「職業28」與「27／28 衝突」均是重製端
占位或錯誤斷言，已撤回。這只關閉 record materialization，不解除
LOAD／CONTINUE 的正式失敗即關閉閘門。可選的
`FD2_NATIVE_SAVE_FIXTURE` 整合測試已在 Docker 唯讀載入使用者
checksum-valid 原版快照，依實際順序成功產生索爾、悠妮、亞雷斯、蓋亞；
原版檔不進版控，缺 fixture 時測試明確略過。

### 2026-08-26 — raw chapter 28／29 輔助地形底面

IDA Pro 9.4 已閉合 `0x10652→0x11EEE→0x4EB90` 的 writer／consumer：
raw chapter 28／29 載入 `FDOTHER.DAT #55`（320×200 indexed surface），
`0x4EB90` 再以固定 16-byte 列偏移表建立 320-stride、312×192 的可見底面；
`0x11EEE` 先把它複製進 456-stride work buffer，才覆蓋 destination-preserving
terrain tiles。這取代「第30戰只差 terrain LUT／DAC」的舊縮限。

正式契約如下：

1. `nativeMapAssets` 只對 map index 28／29要求固定來源的 #55；payload 必須是
   little-endian `320,200` 加恰好 64000 indexed pixels，其他尺寸或壓縮猜測拒絕。
2. 具型別 auxiliary input 保存完整 320×200像素與 raw phase `0..15`；逐列來源
   X offset 固定為
   `[2,3,3,4,4,4,3,3,2,1,1,0,0,0,1,1][(phase+row)%16]`，每列只取312像素。
3. compositor 在私有 work clone 上先 seed `work+0x8088` 的312×192區域，再跑既有
   terrain→range→units→foreground→HUD→viewport。任一 preflight／後續 pass
   失敗時，原 work、VGA及 phase state都不得發布。
4. 一般玩家 production phase 取 battle-local BIOS elapsed tick modulo 16；這與
   原版從零開始、每個不同 BIOS tick 加一的 latch在正常連續戰鬥中等價。直接
   組合器測試仍必須傳入明確 phase，不從 terrain LUT phase 猜值。
5. map index 28／29 缺 #55 時 indexed admission失敗即關閉；其他章節不得因為沒有
   此 caller-specific 資產而被拒絕。PNG fallback只維持可玩性，不是忠實證據。

直接證據見
[`fd2_ch29_aux_terrain_surface_ida.txt`](../data/ida/fd2_ch29_aux_terrain_surface_ida.txt)。

### 2026-08-26 — steady `0x11CAC(0)` 的 `0x4DFCC` DAC cycle

第30戰#55底面接通後的剩餘差異主要是palette index `0xE0`：原版同狀態大量
顯示DAC `(14,21,38)`，重製仍使用FDOTHER #0 baseline `(13,20,37)`。IDA／Capstone
已證實原因是`0x11CAC`在argument 0時、terrain之前固定呼叫`0x4DFCC`；後者以
BIOS low word的unsigned delta>=2為gate，推進16-phase raw counter，並將93-byte
表的一個16色滑動視窗寫到DAC `0xE0..0xEF`。

正式設計沿用既有`ApplyNativeDACPaletteCycleE0EF`，但把owner補回一般steady map：

1. `Game`保存process-lifetime raw phase與16-bit tick snapshot；map load不因更換
   terrain資產而重置這兩項，符合原版globals生命週期。
2. `composeNativeMapFrameAt`取得與`0x1297D`相同的battle-local BIOS sample後，在
   私有DAC clone上執行unsigned delta gate；只有gate通過才`phase=(phase+1)&15`、
   覆寫`0xE0..0xEF`並更新tick snapshot。
3. indexed work／VGA、battle timing、DAC、phase與tick必須作為同一交易發布；
   HUD、資產或任何後續pass失敗時全部維持原值。
4. `0x11CAC(1)` caller不走此cycle；其他blocking palette job仍保有各自owner，
   不可在共用Draw路徑重複推進。

直接證據見
[`fd2_steady_palette_cycle_4dfcc_ida.txt`](../data/ida/fd2_steady_palette_cycle_4dfcc_ida.txt)。

同一外部末關候選的重製端枚舉先固定所有具證據的幾何／動畫狀態：
`aux 16 × idle 4 × moving 4 × terrain flip 2 × unit shift 2`共1024組；最佳幾何
仍為aux phase10及其他四項初值0。再只對該indexed frame枚舉16個原始DAC phase，
palette phase0得到`AE=0/64000`。這同時反證剩餘3242像素來自游標／角色動畫的舊判斷；
它們其實全由缺失的`0x4DFCC` palette owner造成。測試只輸出最佳組合及旁車，
不把枚舉值寫進production或手工修改場景。

### 2026-07-30 — CONTINUE runtime input preflight

合法 IDA Pro 9.4 與 Capstone 已閉合 `0x10010` 的 selector 重建：
runtime records 完整複製後，`0x1035C` 清 cache count，
`0x1036A..0x1039C` 依 current runtime record order 取 record `+7`
呼叫 `0x11019`，再覆寫 record `+2`。故 CONTINUE 的正確 first-seen
順序就是 current runtime list；存檔內舊 `+2` 不是可驗證真值，也不能
錯套新章 loader 的 persistent→FDFIELD group construction order。

`fdsave.BuildContinueRuntimeInput` 現接受 snapshot 與明確 resource
context（chapter、field dimensions、FDICON group count），原子驗證：

- chapter 與資源一致，runtime／persistent count 在固定容量內；
- FDFIELD control 的 unit count 不超過 `0x83+80*0x1A=0x8A3`；
- camera、cursor、visible cursor 符合 13×8 native viewport identity；
- 每筆 `+7` key 可由 FDICON group count 接受，並按原版順序重算 slot；
- active record 的 raw `+0/+1/+3/+4` 符合 field、pose 0..3、motion 0..6；
- field control、兩份 roster、event state 與 header 都深複製。

後續 IDA Pro 9.4 完整資料交叉參照與 Capstone 原始位元組覆核，又閉合
標題 CONTINUE 的 map presentation。`0x10483` 在開場重繪前明確寫
`[0x51A83]=0`，`0x1060C` 在 `0x10616→0x4E031` 前改寫為 `1`。
資料映像的 gate B `[0x51AAC]` 與 anchor `[0x51A0C]` 初值均為 `1`；
標題 caller `0x26124..0x26130` 沿路不改 gate B，anchor 則只由
`0x1AD2A..0x1AD5F` 依已恢復的 visible cursor 寫 `0xF2`／`1` 或保留。
因此 `ContinueMapPresentation` 現明確輸出開場／互動 range mode、
gate B 與有效 anchor，不再把這四值列為未知。此契約只適用標題
`0x26130` caller；不外推到戰場內 `0x1A251` caller。

runtime unit projection、map timing seed adapter 與完整 future-group constructor
transaction 現均已有嚴格 consumer。未改寫 live turn/event 可由
`MaterializeNativeContinuePendingGroups` 綁定，但原版存在多個 turn-byte
writer，尚未全部資料化成 slot／公式。因此 preflight 仍保留兩個尚待 caller
接管的 owners：通用 chapter pending-group binding，以及已知 `0x117E7`
對應的 remake `Game` controller handoff。因此
`ReadyForContinue()` 固定由 owner 清單決定，目前為 false；此 preflight
沒有 production owner，也不改 `battle.State`。直接證據見
[`fd2_continue_selector_rebuild_ida.txt`](../data/fd2_continue_selector_rebuild_ida.txt)
與
[`fd2_continue_map_presentation_ida.txt`](../data/fd2_continue_map_presentation_ida.txt)。

同輪 timing data-xref 又把 `map_timing` 拆成「已閉合種子」與「未接
執行期排程」。資料映像的 sprite cycles、terrain phase/latch、
terrain flip/latch、unit pixel-shift/latch 都是零，terrain override
`[0x51A93]` 是 `-1`；唯 sprite last tick `[0x53C0F]` 由 main
`0x25D83..0x25D8B` 在標題入口擷取 signed BIOS low word。故
`ContinueRuntimeContext` 必須明示 `TitleTimerTick`，
`ContinueMapTimingSeed` 才能無猜測保存首次 `0x11CAC` 前的完整種子。
`campaign.MaterializeNativeContinueMapTiming` 現已原子安裝這份 seed；
地圖合成器也把 `0x1297D` 與兩組 binary latch 的取樣移到每次實際
`0x11CAC` 等價合成交易，只有完整 frame 成功才同時發布 timing 與 pixels。
舊的每次 `Game.Update` 無條件推進已撤回。`0x10494` 與 `0x105ED` 中間的
固定演出／delay 排程仍由正式 CONTINUE handoff 負責，但不再是未知
`map_timing` 資料 owner。證據見
[`fd2_continue_map_timing_seed_ida.txt`](../data/fd2_continue_map_timing_seed_ida.txt)。

`NativeFieldControl` 也不再只以魔術偏移供後續程式直接索引。
`ContinueFieldControlView` 依已證實的 FDFIELD control layout 唯讀拆出
raw header、16 筆回合事件、16 筆格子事件、16 筆寶箱控制與
count-delimited 26-byte 單位列，完整 raw 映像仍同時保留並深複製。
IDA `0x10BCC` 的 `cmp index,[0x53BE3]; jge` 證實 raw `+2` 是排他的
有效筆數。使用者 current snapshot 的 chapter 0 控制前綴也與
FDFIELD resource 1 全同；雖該資源容納 31 列且 `+2=30`，第 31 列及
固定映像尾端都只保留 raw，不可因資源長度而當成 live unit。
後續完整 data-xref 與直接 writer 又證實這份 control 不是載入後的靜態
資源副本：`0x19357` 會改寫 chest value，`0x34AB4/0x34AC5` 及多個
chapter handler 會改寫 turn event bytes。因此 selected chapter 的
原始 resource 只能驗證身份與靜態來源，不能覆寫 current snapshot 的
live `NativeFieldControl`。同理，control rows 只供未來
`0x10B4E→0x10C50` group append；現有單位必須以 saved runtime
`0x50` records 及其原順序為準。
這不是 map composition：CONTINUE 另載 FDFIELD `3N` 資源，
`0x4DBFC` 才建立 live cell byte `+3`；舊 serialized map byte 不能
覆寫 current runtime。typed view 只關閉 control decoder，尚未完成
完整 runtime roster bridge。

`campaign.MaterializeNativeContinueFieldBoundary` 現已成為第一個嚴格
consumer。它不只檢查 `BuildContinueRuntimeInput` 的私有 marker，還會從
目前公開欄位重建 snapshot、重跑完整 preflight 並逐欄比對，拒絕建構後被
修改的 header、control、runtime record、selector 或 owner。外層另須先
選定相同 raw chapter、dimensions 與完整 field-event asset。所有檢查通過
後才一次安裝：

- exact live `NativeFieldControlRaw`、16 筆 turn/field/chest rows 與
  count-delimited 26-byte future-unit rows；
- `NativeEventState` 與 raw `NativeRoundCounter`；
- saved camera/cursor/visible cursor、HUD gates/anchor；
- 第一張 opening redraw 使用的 range mode `0`。

這個 adapter 不碰既有 `State.Units`，不重建 saved runtime `0x50`
records，不啟動 timing，也不把 range mode 提前推成 interactive `1`。
因此它已關閉原本籠統的 field boundary owner；saved runtime-record
materializer 與 `0x10C50→0x1B750` constructor transaction 也已在後續閉合。
未改寫排程的 rows／item table 綁定已由後述適配器完成；目前真正剩餘的是
把 handler 改寫的 live turn slots／group 公式資料化，使所有合法章節快照都
可重建 pending roster，以及一次發布 `Game`／controller handoff。
直接證據見
[`fd2_current_field_control_mutations_ida.txt`](../data/fd2_current_field_control_mutations_ida.txt)。

`campaign.MaterializeNativeContinueRuntimeUnits` 現已關閉前者的
lossless adapter。它要求上述 live field boundary 已安裝且逐筆 raw
record、key、slot 仍與驗證輸入全同；接著先在 detached roster 完整驗證
native camp `0/1/2`、class catalog、active presentation 與 first-seen
selector cache，任一錯誤均不改 `State`。成功時才依 saved runtime list
順序一次替換 `State.Units`，並保存：

- exact `+0/+1/+3/+4` presentation，存檔 `+2` 一律不信任；
- `+5/+6/+7/+8`、command mask、race/class、transient、
  `+34..+36`、`+42/+46` 及完整八格 inventory raw provenance；
- 所有已證實 signed stat words，及由 `+7` 在原順序重建的 selector slot。

2026-08-02 重讀 `0x117E7` 又補上高階投影邊界：玩家單位掃描以
`record+5 & 0x85` 作 admission，直接點選路徑另測 bit7；成功動作由
`0x13512` 設 bit7，回合相位由 `0x13536` 清除。因此
`Unit.Acted=(raw+5 bit7)` 可作這個控制器的行動准入投影；這不把整個
byte `+5` 命名為 acted，也不替 bit0、bit2 或完整換邊條件補語意。

這裡特別撤回把所有 runtime `+8` 都稱為角色 identity 的錯誤模型：
scripted constructor 會把 FDFIELD `b1` 同時寫入 runtime `+7/+8`；
只有 native camp 2 的 player record 依 persistent copy／lookup 契約將
`+8` 提升為 `NativeIdentity`。其餘單位只保存
`NativeRecordByte8`，名稱使用 class 顯示投影，不冒充角色身分。
`NativeItemPanelRecordForUnit` 也改優先消費這個 raw provenance；舊
player-only assets 的 `NativeIdentity` fallback 僅為相容邊界。
同一更正已套用到全部33份版本化 map unit assets：
`tools/sync_native_selector_fields.py` 現由 FDFIELD `b1` 輸出
`native_record_byte8`，並拒絕／移除舊 scripted `native_identity`；
scenario party 的 persistent identity 欄位不受影響。AI fixture 與
selector 測試也改以 raw +8 定位 scripted actor，不再靠錯誤語意名稱。

未改寫 live schedule 的窄切片已使用 checksum-valid 原版 `FD2.SAV` 在
Docker 唯讀整合測試：
chapter 0 的 12 筆 runtime records 全數依序 materialize，前四名 player
為索爾、悠妮、亞雷斯、蓋亞；敵方 record `+8=96` 保持 raw 且沒有
`HasNativeIdentity`。同一測試現再以 map0 的 24×24 資產綁定 groups 3..7
共15筆 future rows；groups 1/2 已在 runtime，10/11 未排程，均不混入。
舊測試註解把 map0 寫成31×24，已依版本化資產更正。這個 adapter 不啟動
map timing、不切 interactive range mode，也不發布 `Game` controller handoff；
正式 CONTINUE 仍因動態 pending-group binding 與原子 handoff 維持失敗即關閉。

### 2026-08-02 — CONTINUE 目前回合與 pending-group 綁定邊界

合法 IDA Pro 9.4 重新固定存檔與回合收束的直接順序。`0x117E7` 在未選中
單位時呼叫系統選單 `0x16F55`；raw selector 0 於 `0x16FED` 直接呼叫
會寫入 `FD2.SAV` 的 `0x19DF7`，隨即返回。這條存檔分支不呼叫
`0x1A30B`。玩家行動路徑則在章節 handler 後呼叫 `0x13565`；只有已無
合格 raw camp2 單位時才進 `0x1A30B`。後者依序以 selector 1、0 呼叫
`0x1A813`，在 `0x1A5B9` 增加 `[0x53BEF]`，後段再以 selector 2 呼叫
`0x1A813`。因此不能把三個 selector 合併成單一 `>=`：saved turn 的
selector1/0 尚待下一次 phase 收束；selector2 已在上一輪增加到該回合後的
尾端掃描。future roster 的門檻必須是 `turn > saved_turn`，或
`turn == saved_turn && selector in {0,1}`。目前沒有 turn1/selector2 的
可編輯 spawn；若將來出現，bootstrap 順序另證前失敗即關閉。
直接證據與推論分級見
[`fd2_continue_pending_schedule_ida.txt`](../data/fd2_continue_pending_schedule_ida.txt)。

`campaign.MaterializeNativeContinuePendingGroups` 現以失敗原子方式：

- 要求 raw chapter、scenario chapter/map、24×24 等實際資產尺寸、FDFIELD
  row count、live field/runtime adapters 及 native append ownership 全相符；
- 只接受可編輯 `on_turn_end`／once／turn／native event ID／逐呼叫
  source/via/raw gate 完整，且 live `(turn,event_id)` 恰好一列的排程；
- 只深複製上述尚未消費的 saved-turn selector0/1 與未來事件所引用的
  FDFIELD groups，另私有複製 item
  rows；已資料化格子事件的 spawn group 先要求 editable rule、地圖 slot、
  資產 selector 與存檔 live event 相符，再以其 once-state raw byte 判斷是否
  尚未消費。current Units、selector、live control、timing/view/HUD 均不變；
- live turn 已被 handler 改寫、group 重複排程、資產缺 constructor provenance
  或 source row 缺失時，在任何 `State` mutation 前拒絕。

全章機械式盤點確認46個 `spawn_group` action 均有排程來源，但只有
ch01/ch02/ch03/ch26 目前宣告 `runtime_append_groups`。event 27/54/57 以
`[0x53BEF]` 動態取 group，event47/49 另有 group formula；ch03/event9
還帶 runtime slot6 條件。另有 `0x34AB4/0x34AC5`、`0x358BA` 等多個
live turn-byte writer；先前列出的 `0x34AA7` 與 `0x358B5` 分別只是
round-counter load 與 `inc dl`，不是 store 指令。這些仍須增加固定 slot 與
公式資料，不能因 chapter0 測試通過就移除
`pending_group_binding` owner。現行適配器是可驗證的靜態排程垂直切片，
不是所有合法原版存檔的通用 CONTINUE 完成宣稱。

同輪開始縮小 `future_group_constructor`。完整 Docker Capstone
`0x10B4E..0x11018` 直接指令固定：

- caller 依 control `b21` 比對 group，按 control row 順序逐筆 append；
- position resource 是6-byte records，constructor 以相同 row index 讀
  X/Y word low bytes；`[0x53AFA]==0` 時會先以 `0x145CD(0/1)` 將所有
  `+5 bit0==0` runtime 單位所在格標 `0x40`，再掃全圖取 Manhattan
  最近的非占用格；同距離取 row-major 後者。非零才直接使用原座標；
- `b2→runtime +0x3D`，而 `b3/b20/b25` 在此函式沒有 reader；
- `b13..b16→+0x1A..+0x1D`、`b17..b19→+0x34..+0x36`、
  `b22..b24→+0x31..+0x33`；
- race/class 與 base words 來自 b1-selected EXE tables，不是 b2/b3。

這撤回 parser 歷史 `race=b2`／`cls=b3` 作為 native ABI 的錯誤暗示；
兩個欄位暫留只服務既有 normalized base-stat 近似。全部33張 map 現保存
exact six-byte `native_position_record`、`native_record_byte3d`、
三-byte `native_record_death_effect`、raw source `b3/b20/b25` 與
b1-selected constructor table record；loader 與 CONTINUE runtime
projection 亦保存對應 runtime raw 欄。
死亡效果另有降階後的 `death_effect`／`death_reward`：同步工具與 `export_units.py`
共用 `native_death_reward`，只把型態 0／1 寫成直接發放的獎勵。型態 2（全域事件
處理器）與型態 3（章節戰場台詞）由 `tools/extract_native_death_events.py` 逐指令
轉寫、`tools/sync_native_death_programs.py` 降成各章劇本的 `native_death_programs`，
執行期在行動收尾依記錄順序執行；規格見 [110](110-death-effects-and-level-cap-20260911.md)。

`NativeFutureGroupPlacement` 現以短生命週期 composition slice 精確執行
兩次 `0x145CD` writer、raw `[0x53AFA]` 分支、全圖 row-major Manhattan
搜尋及後者勝出的 tie rule。它不改寫不可變的
`NativeCompositionEventBytes`。舊 `nearestFree` 只是重製端半徑1..7
環狀呈現，已撤回其對映原版 constructor 的斷言。
`DecodeNativeFutureConstructorBase` 同時轉寫 high/lower table 兩分支的
race/class、base AP/DP/DX、mobility、HP/MP 16-bit writes；同步工具已把
1,885筆 selected records 寫入33張 map，並逐筆驗證 race/class/HP/MP。
`native_unit_tables.json` 現直接攜帶原版大小、MD5 與 SHA-256；同步工具
必須先與 `fd2-reference-files.json` 相符，且由原版重生的 JSON 已逐位元組
等同版本化檔案。
後續 official IDA Pro 9.4 對 `[0x53AFA]` 完整資料交叉參照，並由 Docker
Capstone 逐組重生直接指令：唯一 reader 是 `0x10CB7`；22 個 writer 恰為
11 組 `set 1 → push group → call 0x10B4E → reset 0`，沒有其他非零值或
未配對 writer。三組屬章節 handler（`0x32E50`、`0x331B2`、`0x33419`），
八組屬 global event call（event 3/6/7/15/25/35，以及 event 37 的兩次
call）。`0x32999` wrapper 本體與 caller 都沒有 writer，故其內部 call
明確讀零，而不是未知。

`HandlerBeat → Beat` 現以指標欄位 `raw_placement_gate` 保存逐 call-site
byte；原版 handler 缺欄位或超出 byte 範圍就產生 compile issue，不再以
group/camp 猜值。25 筆版本化 handler spawn 全數保存欄位，只有上述三筆為
1；`event_id_groups.json` 的34筆 call 也保存 source/via/gate，八筆為1。
`cmd/fd2` 遇到有此欄位的 handler beat 會呼叫
`AppendGroupWithNativePlacement`：先對完整 batch 預演 position row、兩次
occupancy writer 與逐列 append 後的新占用，再一次 materialize group，
失敗時 roster／units 不變。沒有 raw 欄位的擴充戰役 authored beat 才保留
明示的 normalized compatibility path。

global turn-event 現也完成可編輯資料與正式執行端的第一段接線：45 筆可解析
schedule 產生46個 `spawn_group` action（event 0 的 groups 3、7 因人工演出拆成
兩個 action），全部保存 `native_event_id`，並逐 call 保存 source、via 與
`raw_placement_gate`。排程可達的六筆 gate=1 精確為 ch01/event3、ch02/event6、
ch05/event15、ch07/event25、ch12/event35、ch13/event7；event37 的兩筆 gate=1
不在 `turn_events.json`，因此不能假造進任一關卡。產生器遇到同章同回合多個
spawn schedule 或既有 action 綁定不同 event id 時直接拒絕合併。

正式介面執行器改用有錯誤回傳的 `ExecuteActionChecked`。只有
`runtime_append_groups` 情境且具有完整 runtime roster 時，才逐 call 呼叫
`AppendGroupWithNativePlacement`；缺 roster 會失敗即關閉。尚未遷移的情境仍走
明示的正規化相容路徑（normalized compatibility path），不能算原版忠實度證據。
版本化 ch02 的 turn3/event6 已由真實 scenario action 驗證六名 group3 友軍
採 gate=1 的六筆原始位置列（position row）；錯誤路徑不呼叫回合完成回呼
（continuation），
因此不會在漏生增援後仍偷偷前進回合。
`spawn_group_with_intro` 現另保存 wrapper 返回後的確切 acting resource／
call-site；全域 event1/2 分別是 `0x342E7→ACTING(3)` 與
`0x3434F→ACTING(4)`。`0x32999` 本體不含 acting，而是用 FDOTHER #9 做固定
12 次索引合成／呈現。原版來源的 handler runner 現已用具型別排程承接12次
呈現：先以完整 FDFIELD 狀態在私有副本建構新增群組，再按舊／新槽位邊界合成
FDOTHER #9；第6、7、8次各自重建快照，第1次另觸發 FDOTHER #95，全部預檢
成功後才發布名冊。每次呈現都必須經過 `Draw` 確認，完成後才進入 caller 的
獨立 ACTING beat。缺素材、欄位、selector 或 framebuffer 幾何時，仍在名冊
變更前失敗即關閉。全域 event1/2 現由 `Game.advanceBattleEvent` 在低階 action
executor 之前辨識兩個已證實 caller；它以保留當下 selector cache 與動畫週期的
私有 battle state 預演 group4／5、12次呈現與 ACTING(3／4) slot frontier，成功
後才發布 units／roster／cache。scenario 以 `native_acting_resources` 明示可編輯
的 `map32.json` 轉錄來源。`ExecuteActionChecked` 本身仍刻意拒絕 intro call，因為
它沒有 `Draw`／音訊／非同步 continuation；所有其他來源、混合 call 或缺資源
情況仍失敗即關閉。
`0x10C50` 的 table-base projection、八格 inventory 初始化與 `0x1B750`
即時裝備／衍生能力重算，現已合成 `MaterializeNativeFutureConstructor`，並由
`AppendGroupWithNativePlacement` 在私有候選名冊完成全部建構、位置及 selector
預檢後才原子發布。`0x1B750` 另已由合法 IDA 與 Capstone 證實包含
`+0x22/+0x23/+0x24` modifier；它不等同於沒有這三條分支的 persistent
`0x1145A`。這解除 future-group constructor 的具型別 transaction 缺口；
CONTINUE 剩餘的是將所選章節的未登場 rows 與 item table 綁入同一候選
`State`，不能再把它記成「constructor 尚未反組譯」。完整 0x50-byte
逐位元組一致、其他 caller 與正式 CONTINUE handoff 仍維持失敗即關閉。

`gen_campaign.py` 的總戰役拓撲仍落後人工閉合的權威
`campaign_full.json`；本輪實測直接重生會把299節點降成293並遺失 handler／
介面／戰後路徑欄位。新增 `--scenarios-only` 供安全重生逐章情境，且以內容雜湊
回歸證明不改寫總表；未完成拓撲保真合併前，不可用預設模式覆蓋權威總表。
直接證據見
[`fd2_future_group_constructor_capstone.txt`](../data/fd2_future_group_constructor_capstone.txt)
與 [`fd2_future_group_raw_gate_ida.txt`](../data/fd2_future_group_raw_gate_ida.txt)。
`0x1B750` 的函式、呼叫者、binary64 1.15 與 x87 朝零捨入證據見
[`fd2_runtime_equipment_recalc_1b750_ida.txt`](../data/fd2_runtime_equipment_recalc_1b750_ida.txt)。

本輪依規則先嘗試官方 IDA 9.4 Docker；合法 license 與私有 home 均隔離
掛載，但 batch 回報 EULA 尚未接受且 IDAPython target 未啟用，沒有產生
新 IDA database 或 pseudocode。既有 repo IDA 證據仍保留；上述新欄位只
以完整直接指令與原始位元提升，不冒充新 IDA 結論。

### 2026-07-30 — 四槽 LOAD 的戰間還原擁有者

合法 IDA Pro 9.4 將 `0x30012..0x301F4` 固定為章節槽 writer，且只有
`0x2CCB6`（`0x2CAD7` 直接整備）與 `0x2FD93`（酒店流程）兩個直接
呼叫者。writer 與 `0x2602C..0x26098` reader 對稱處理固定
`0xA00` roster 及 metadata `+0..+9`；`+10..+39` 不由這兩條路徑或
`0x30437` renderer 生產／消費，但不外推成全程未使用。

因為存檔發生在戰間流程內，選槽 LOAD 也會重新進 `0x2CAD7`，合法
restore entry 是 raw `[0x53C03]` 對應的城鎮／整備，而不是上一戰
postbattle handler。raw chapter 是 zero-based，顯示與節點章數為
`raw+1`；`0x526B9` 只有 index `22..24`、`27..29` 非零，故這六筆
直接進 `preparation_ch23..25/28..30`，其餘可存 raw `1..21/25..26`
進 `town_ch02..22/26..27`。ch21 recipe 與 ch27 item gate 已在 writer
之前執行，LOAD 不重播。raw0 沒有 `town_ch01`，現行 importer 失敗即
關閉，不創造未證實的第一章存檔點。

`native_intermission_gate.json` 以參考 EXE SHA-256 與位址綁定這30筆
資料；`BuildNativeChapterSlotRestorePlan` 在任何 runtime mutation 前驗證
完整 table、chapter、node type、catalog、active roster 與 identity
唯一性。production title 成功後一次套用 fresh campaign flags、gold、
party order／roster、空 deployment、raw chapter 與 metadata `+6..+9`
保存值；後四者尚未全部接 gameplay consumer。合成 checksum-valid fixture
已驗證成功與錯誤無部分 mutation，完整 `campaign_full` raw1..29 逐筆
可達；使用者未修改原版四槽皆空，因此仍沒有一般玩家有效槽 E2。
直接指令與範圍限制見
[`fd2_native_chapter_slot_restore_ida.txt`](../data/fd2_native_chapter_slot_restore_ida.txt)。

### 2026-08-02 — event62／event63 動態回合列與敵軍 AI 前增援

**已證實**：固定雜湊的 map26 control resource `FDFIELD_079.bin` row0/row1
依序是 `ff 3f 00` 與 `ff 41 00`。它們是完整 control table 的原始列；舊
`parse_field.py` 因 `turn == 0xff` 直接略過，使 event63／65 的 producer
provenance 從可編輯資產消失。現在 `native_turn_event_controls.json` 保存全部
33張地圖各16列，`turn_events.json` 繼續只承載已啟用且已補 handler/group 的
策展排程；兩者不可互相覆寫，也不可把 `0xff` 當成第255回合。

**已證實**：event62 handler `0x35898..0x358C6` 在 state byte17 為零時，
由 `0x358BA` 把 `[0x53BEF]+1` 寫入 live row0 的 turn byte，再把 state17
設為1。`NativeTurnActivation` 因而明示 slot0、event63、raw camp0、delta1；
`ApplyNativeFieldTurnActivationEvent` 只有在地圖 selector、可編輯規則、完整
原始列、once-state 與可選的 CONTINUE raw image 全部一致時才原子提交。
缺列、重複目錄項與首次啟用的raw/typed不一致都失敗即關閉。
2026-10-16同狀態勘誤：event62的state17已非零時，原始35898直接返回；
重複觸發是零寫入no-op，不是錯誤。首次啟用規格保持，來源反例與READY修訂見
[第27章主契約](../data/ida/fd2_ch27_flow_20261016.json)的event62_repeat_contract。
正式 `Game.stepBattleWalk` 在每一格座標提交後由 selector0 辨識 event62 並記進
`[0x51A8F]`，行動收尾 `dispatchNativeFieldEventPending` 才呼叫這個 transaction（方向
不是條件；§第七章章工作單元），規則錯誤則寫入既有 `loadErr` 並停止動作。Xvfb 回歸
證實走行中不改 row/state，收尾才把 round8 的 row0 改成 turn9。這是重製端 E1 玩家操作
路徑，不是 DOSBox E2。

**已證實**：合法 IDA Pro 9.4 將戰鬥初始化函式固定為
`sub_205DA`（`0x205DA..0x2067D`），29個章節開場呼叫者共用 `0x2066E`
的 `mov dword [0x53BEF],1`；Docker Capstone 對相同範圍得到相同指令。
因此固定雜湊地圖的新戰鬥載入會從版本化目錄安裝原生回合初始值1，CONTINUE
仍以快照的即時回合值覆蓋；手工狀態或缺少完整目錄時保持0並失敗即關閉。
載入器另鎖定整份目錄的 SHA-256，並要求 map 0–32 各自唯一且資源名、控制列
數量完整；竄改單列、寫入端、摘要字串或地圖身分都在安裝狀態前拒絕。
這只閉合 event62 所需的回合來源，不單獨提升事件63畫面到 E2。直接證據見
[`fd2_battle_round_seed_ida.txt`](../data/fd2_battle_round_seed_ida.txt)。

**已證實的勘誤**：`0x35822` 的 handler export 保存來源 `PUSH` 順序
`(group,y,x)`，不是舊文件與 compiler 使用的 `(x,y,group)`。helper 內才以
`0x35834` 呼叫 `0x135DD(x,y)`，並以 `0x35842` 呼叫 `0x10B4E(group)`。
ch27 的 `[6,16,0]` 現正確成為 group6／座標(0,16)，ch28 的 `[8,19,9]`
成為 group8／座標(9,19)；非對稱整合回歸防止 group/x 再被對調。
`event_id_groups.json` 也不再把 event63 記成空動作；它以
`staging_helper_0x35822` 保存兩個 group、座標、outer call-site 與內層
spawn source，並故意不讓現有一般 `spawn_group` consumer 接受這個 via。
同一個固定雜湊 extractor 也補出 event64／66／68／70／72 的 staging calls；
這只提升其 group／座標／call-site 為可重生 E0 資料，不代表各事件的觸發條件、
畫面 phase 或一般玩家可達性已完成。

**已證實並接線**：`sub_1A813(0)` 在 `0x1A554` 掃 raw camp0，接著才於
`0x1A58F` 呼叫敵軍 AI，`[0x53BEF]` 又到 `0x1A5B9` 才增加。因此 event63
不再借用 AI 返回後的通用 `on_turn_end`。ch27 以獨立
`native_turn_events` 保存 event63／raw camp0／handler `0x358C7`，並把
group1、group2 從開局 `initial_groups` 移到待增援 roster。正式 runner 先在
私人 state 依序預演兩次 `0x10B4E` constructor；第二組或 renderer input
不完整時，不發布第一組，也不啟動敵軍 AI。

**已證實的調色盤勘誤**：`0x35857..0x35863` 是
`0x11DF2(0,255,255)`，不是舊文件所稱的 delta0/no-op。它把 immutable
baseline 的所有六位元 DAC 分量飽和為63；200ms 後
`0x11DF2(0,255,0)` 恢復 baseline，再由 `0x11CAC(0)` 重畫。正式 runner
依 camera pan → group append → 300ms → 全白呈現 → 200ms → baseline
restore → redraw 的順序執行兩次，完成後才啟動 AI。完整 native
view/HUD provenance 存在時使用 indexed DAC。後續 IDA Pro／Capstone 已把
ch26_pre 返回 battle_ch27 時的 camera `(9,49)`、absolute cursor `(14,54)`、
visible cursor `(5,5)` 與 selector 0 閉合，並以 view-only 設定接入正式節點。
HUD 的持續擁有者已在 E1 閉合：main 返回後的 gate B 由 controller 以1進場；
gate A 由 custom save 與 native chapter slot restore 保存；anchor 是程序內狀態，
只有 `0x1ACF3` 在已證實的左右邊界條件下改寫，其他情況保留舊值。因此三者不能
猜成章節常數，但 `battle_ch27.native_map_hud_inherited` 可以從 `Game` 持續狀態
原子物化。event63 production regression 使用明確帶有 persistent raw `+0x42`
來源的凱麗 fixture 走 indexed path；它不把 ch27 可編輯 `hp=90` 反推成原始欄位。
這仍不是未修改一般玩家路徑的同狀態像素 E2。直接證據見
[`fd2_ch27_pre_view_ida.txt`](../data/fd2_ch27_pre_view_ida.txt)、
[`fd2_hud_persistence_ida.txt`](../data/fd2_hud_persistence_ida.txt) 與
[`fd2_join_constructor_word42_ida.txt`](../data/fd2_join_constructor_word42_ida.txt)。

campaign schema 因此不再強迫 `native_map_view` 與 `native_map_hud` 成對：
已證實的 view 可獨立存在，HUD 不可脫離 view；節點入口只接受已有直接證據的
selector 0／1。執行期先在私人候選狀態驗證 view、selector 與可選 HUD，再
一次發布，避免 HUD 失敗留下半套 view。

**尚未完成**：event63 的未修改 DOSBox 同回合逐幀比較、CONTINUE 進入
event63 前後的一般玩家路徑、該時點凱麗 runtime `+0x42` 的實際值，以及
event64／66／68／70／72 的各自 phase／handler consumer。JOIN `0x112A5`
的精確 fresh-record 公式現已由雜湊綁定的
`native_join_constructor.json` 與 `NativeJoinConstructorTable` 接入正常
JOIN→LOADCH 及 `scenario join_party` 首次 persistent roster 建立路徑；凱麗
id12 的 `+0x42=151` 不再由測試手填，章節產生器的近似 HP／MP 也不會被反推
成 raw 欄位。既有已閉合的 `sub_1145A` raw transaction 現已接入同一
materializer：先按 `0x112A5` 建八格 `[flag,item]`、base AP／DP／DX，再以
版本化的 byte-exact 物品列前綴重算 signed `+0x48/+0x4A/+0x4C/+0x4E`，任何所需 item row
缺失均不發布部分角色。凱麗 fresh JOIN 的 base AP／DP／DX 為 `80/69/10`，
重算後 AP／DP／HIT／EV 為 `100/79/110/15`。這仍只保存已證實交易欄位，
不宣稱完整保存 0x50-byte record 的未觸及 bytes。直接位址與指令見
[`fd2_join_constructor_word42_ida.txt`](../data/fd2_join_constructor_word42_ida.txt)
與 [`fd2_persistent_roster_ida.txt`](../data/fd2_persistent_roster_ida.txt)。

### 第 29 戰前置視圖交接規格

`story_ch29→ch28_pre` 必須把原版同一組全域的最終狀態資料化，
不可因重製端切換 campaign node 而回到零值或上一戰鏡頭。雜湊綁定的
map28 部署格、acting 86 與 `0x12D7B→0x12CEA` 安全帶規則閉合：

- camera `(9,56)`；absolute cursor `(15,63)`；visible cursor `(6,7)`；
- `range_mode=0`，來自最後一次 `0x135DD` 的 selector writer；
- HUD gate B 由主 controller 返回點物化為 1；gate A 與 anchor 只從
  `NativeMapHUDPersistentState` 繼承。

`battle_ch29` 以 `native_map_view` 與 `native_map_hud_inherited` 承載此契約。
六個視圖值、selector 或持續 HUD provenance 任一不完整時，indexed
renderer 與第 29 戰戰後演出均失敗即關閉（fail-closed）。正式回歸必須從
`story_ch29` 的 handler 播放到 `battle_ch29`，再完成
`postbattle_ch29_persist→preparation_ch30` 與存讀檔邊界；直接手填 HUD
或跳節點不能取代這條 E1 玩家路徑。原始指令與來源見
[`fd2_ch27_ch28_pre_owner_ida.txt`](../data/ida/fd2_ch27_ch28_pre_owner_ida.txt)。

戰後 handler 仍在原版同一組六個全域上連續運作。
`0x25511:0x135DD(9,8)` 只重定 camera 與 absolute cursor，保留戰鬥結束
當下的 visible cursor；`0x2551D:0x12CEA(15,10)` 再以安全帶規則
更新六欄。因此 beat runner 的 pan/focus 必須對已物化的
`battle.State.NativeMapViewState` 原子同步；不能只改 `Game.camX/camY`，
也不能用 `absolute-camera` 重算並覆蓋被 pan 故意保留的 visible 值。
後續 `0x24B4D` 必須消費更新後的 camera；這項同步失敗時不得只用
入口視圖勉強合成。證據見
[`fd2_ch28_post_ida.txt`](../data/ida/fd2_ch28_post_ida.txt)。

## 2026-08-09 勘誤：raw ch15 post 已解除 production gate（E1）

前文「`postbattle_ch16_persist` 維持 unbound」是本輪之前的歷史狀態，現由
直接驗證取代，不刪除原段落以保留推翻原因。正式 handler
[`ch15_post.json`](../../remake/assets/cutscenes/handlers/ch15_post.json) 與 binding
[`ch15_post.json`](../../remake/assets/cutscenes/bindings/ch15_post.json) 已接入
`postbattle_ch16_persist`；原始位址仍保留在每個 beat，證據等級為「已證實」的
IDA 控制流轉錄，尚非未修改一般玩家 E2。

- `ch16.json` 現明確使用 `runtime_append_groups=true`、`initial_groups=[0]`，
  讓 LOADCH 的 16 個 persistent party records 先於 map15 group0 的 60 筆
  FDFIELD records，形成原版 `16+60=76` runtime slots；未使用 position resource
  的 86 作為 runtime count。
- Docker/Xvfb 真實回歸涵蓋四條互斥路徑：`round>18`、slots66..73 的
  raw `+5 bit0` inactive count `>4`、slot0 raw `+0x42<0x140`，以及
  `+0x42>=0x140` 的 dialog4→唯一 raw `+8=18`→JOIN18。前兩類與低 word42
  路徑不建立 JOIN18；成功路徑才建立 typed persistent roster record。
- 四路徑都在 handler 完成後進入 `town_ch17`，`handlerChapter=16` 且清除戰鬥
  暫態；JOIN18 路徑另在 town 邊界完成 save/load，確認隊伍順序與持久名冊恢復。
  失去 raw byte5、round、word42 或唯一 raw identity 時，既有執行器仍失敗即關閉。

本切片目前是 E1（原始位址、可編輯資料、重製端決定性垂直回歸）；尚缺未修改
一般玩家 DOSBox 的同狀態逐幀比較、完整第16戰輸入路徑及 `town_ch17` 的實機
E2。當時其餘 blocked postbattle 包含玩家第17、18、22、23、24、29戰；後續
第18戰已由下一節切片解除，現況以本文件最末稽核為準，不得因單一切片宣稱
整個戰役完成。

## 2026-08-09 勘誤：raw ch17 post 是玩家第18戰（E1）

前一節把「剩餘 blocked」列為玩家第17、18戰，是第17戰切片尚未完成時的
歷史狀態；本節以索引稽核與直接位址證據取代，不刪除前文以保留推翻原因。
`battle_ch18` 的 map17 才由 raw `ch17_post`（handler `0x23cd5`）消費；
`battle_ch17` 仍等待 raw `ch16_post` 的正式 binding。把 `ch17_post` 接到
`postbattle_ch17_persist` 會被稽核判定為 `active_index_mismatch`，已撤回。

- `sub_23CD5` 的 `0x23d39→sub_233C6` 直接參數閉合 slots 0..16 及 special
  slot17 `(25,8,pose1)`，相機為 `(432,96)`；IDA 原始位址、三組 0x11 位元組
  與 FD2.EXE 雜湊見 [`fd2_ch17_post_ida.txt`](../data/fd2_ch17_post_ida.txt)。
- acting directory 的資源56、57、58已由固定版本原版直接解碼，編輯稿位於
  [`ch17_post.json`](../../remake/assets/cutscenes/acting/ch17_post.json)，不
  保存指標或原始執行檔位元組。
- FDTXT_018 index10 明確跨越 `ch18.json` scene3 line9 與 scene4 lines0..10；
  binding 使用 `dialogue_overrides.segments`，禁止把跨場景字串壓成單一場景。
- 四個 caller 必須由原始控制碼產生逐句 `NativeDialogueLayout`：index7／8／9／10
  分別是5／2／2／12句，共21句。產生器將 `count-aligned.json` 的一個或多個
  有序 `targets` 轉成單段 `lines` 或多段 `segments`；跨場景只切開可編輯行號，
  不重設同一 caller 的原始句序。原始 glyph token、控制碼、operand、換行與
  分頁均需逐筆相等；缺 context、映射不唯一或各段行數總和不等於原始句數時
  失敗即關閉。完整資料契約見
  [`fd2_ch17_post_native_dialogue.md`](../data/fd2_ch17_post_native_dialogue.md)。
- map17 的 group0 37筆加 18個 persistent party records 形成55-slot runtime；
  JOIN21／7 的 current runtime array 沒有 raw +8 記錄，原版 sub_112A5 直接從
  角色資料表建構 persistent record。重製因此只接受已標示「強推論」的
  `native_join_base_units.json` 明示 map17 base，未知角色仍失敗即關閉，不能
  用 `Fig==char_id` 泛化。
- Docker/Xvfb E1 已驗證 `battle_ch18→postbattle_ch18→town_ch19`、演出、
  JOIN21／7、持久隊伍與 save/load。這不等於未修改一般玩家 DOSBox E2，也不
  解除玩家第17、22、23、24、29戰的 blocked 狀態。

（歷史快照；後續 `ch16_post` 接入已取代）本次索引修正當時的舊覆蓋統計
不再作為現況依據；
story/cutscene 稽核為 121 節點、9 個獨立 script、49 個 handler binding、
63 個 fallback。這些是覆蓋統計，不是完成百分比。

## raw ch25_post：第26戰後兩分支41句原生對話（2026-08-27）

本切片只接既有 IDA 已閉合的 `sub_24E80` 正式消費端，不重解戰後 handler。
原始資產、七個 caller tuple 與控制碼主證據見
[`fd2_ch25_post_native_dialogue_ida.txt`](../data/ida/fd2_ch25_post_native_dialogue_ida.txt)。

- binding 必須明列七個 `dialogue_contexts`，固定為 `FDTXT_026`／`ch26.json`；
  產生器依 raw控制碼建立共41份 `NativeDialogueLayout`，不得從編輯後文字推回
  speaker、上下框或分頁。
- `event_state[12]==0` 只能播放 `5→7→8→10→11` 共18句；非零只能播放
  `6→7→9→10→11` 共33句。互斥分支不得在編譯期合併或在單次 runtime 同播。
- 每條正式路徑都必須依序通過 ACTING 77、78、79、80，再執行 `sync_party`、
  將 raw chapter推進為26、抵達 `town_ch27`，並完成新 `Game` 冷讀存檔。
- 正常重製戰鬥 frontier 是16名部署角色加 group0的41筆，共57 slots；原函式只
  消費動態runtime count，沒有固定70。binding可另接受完整單位資料形狀70，但
  測試不得注入13筆未部署者來掩蓋正常玩家57-slot入口。
- 原生對話完整預建後才可發布第一幀；任一字形、資產、control、operand、頁面、
  句數、story映射或 viewport上下文缺失時整批失敗即關閉，不退回猜測版面。
- 驗收至少包含兩條 production-typed input 回歸，分別精確消費18與33句，並驗證
  四段演出順序、隊伍／chapter持續性、城鎮節點及冷讀結果。這可提升為
  `RUNTIME-E1`，但未修改DOSBox同狀態逐幀、音訊與作業系統鍵盤仍另列E2。

## raw ch27_post：第28戰後共享尾端五句原生對話（2026-08-27）

主證據見[`fd2_ch27_post_native_dialogue_ida.txt`](../data/ida/fd2_ch27_post_native_dialogue_ida.txt)。

- binding只允許`0x231E5#7→FDTXT_028／ch28.json scene1 lines11..15`；不可把共享
  尾端來源位址改寫成入口附近假位址，也不可播放index0..6的戰前對話。
- 五句必須由raw control重生為逐句原生生命週期；完整收框後才執行`sync_party`、
  chapter28與`preparation_ch29`。
- handler在對話前沒有鏡頭／游標 writer；背景沿用勝利當下戰場。若戰況尚未具有
  raw view，runtime只可將正式控制器的`camX/camY/curX/curY`在整格對齊、
  camera-visible identity及地圖邊界全部成立時物化為繼承視圖。不得把測試座標或
  某張截圖的固定鏡頭寫進binding；任一條件不成立即失敗即關閉。
- 五句各自的說話者螢幕座標沒有被本handler保存；依99%玩家可見門檻，本切片保留
  原版五階段收框與勝利背景還原，但不以當下玩家游標冒充說話者位置播放額外滑動。
  這項近似不提升為逐幀E2，也不再為它重開已閉合handler。
- 正式驗收由`story_ch28`前置流程進入`battle_ch28`，再做正常勝利確認；要求
  34-slot開局（隊長＋19名晚期整備選擇者＋map27 groups6／7共14筆），
  groups1..5依66／68／70休眠事件追加，前沿依序34／40／46／64；group255
  的16筆保留在source roster而不冒稱已上場。
  五句具型別輸入、
  persistent roster同步、整備節點與全新`Game`冷讀。缺原資產或版面時整批
  失敗即關閉，不退回現代RGBA對話框。
- `ch28.json`必須宣告`runtime_append_groups`，使戰鬥接收前置handler已按原始順序
  建構及分配selector的34筆runtime；若改走舊式scenario重建，會遺失map27單位的
  原生presentation並使戰後背景失去來源，驗收必須拒絕這種不對稱。

2026-10-16勘誤：先前64-slot入口混入尚未啟動的增援，已由原版正常LOAD的34筆直接反證。
新證據、READY規格與同源驗證見[第28章主契約](../data/ida/fd2_ch28_flow_20261016.json)，
舊E1收據保留，不提升為原版入口證據。戰後沿既有動態count接受四種已證實前沿。

## 2026-08-09 勘誤：raw ch16 post 接入玩家第17戰（E1，最新）

前兩節的「玩家第17戰仍 blocked」是本輪之前的歷史狀態，已由本節直接驗證
取代；raw `ch17_post` 仍只屬玩家第18戰，不能交叉套用。
`sub_23B5F`（`0x23b5f..0x23cd5`）的兩條 `roster_has(18)` 分支已保存原始
指令順序：有18走 FDTXT_017 index5、PAN、group3、ACTING52；無18先走
layout、index7、ACTING50、PAN、group3、ACTING51；共同尾端依序為 index6、
ACTING53、index8、JOIN16、chapter17。共享 call site 的 ACTING immediate
以來源位址索引保存，沒有把兩條演出誤合併成單一語意。

- IDA Pro 9.4 的函式範圍、`sub_233C6` 的 16 格 table、特殊 slot52、camera
  與 FDTXT／acting 位址，連同固定版 FD2.EXE 雜湊，見
  [`fd2_ch16_post_ida.txt`](../data/fd2_ch16_post_ida.txt)。資源50–53已轉成
  [`ch16_post.json`](../../remake/assets/cutscenes/acting/ch16_post.json)；每筆
  raw 位址仍保留在證據檔，語意分級為已證實，runtime frontier 則標為強推論。
- binding 限定 slot count `60` 或 `61`，compiler 靜態分支使用上界、runtime
  仍要求精確 count；有18路徑為 60→61，無18路徑為 61→62。測試明確建立
  ch16 pre 的 group1 與 battle event group2，再由 post handler materialize
  group3，避免把 position resource 的 86 筆記錄誤當 runtime slot 數。
- Docker/Xvfb 真實回歸已覆蓋兩條分支、ACTING／dialogue、JOIN16、
  `battle_ch17→postbattle_ch17→town_ch18` 及 town save/load；缺少 raw round、
  byte5 或唯一 identity 時仍失敗即關閉。這是 E1 垂直切片，未修改一般玩家
  DOSBox 同狀態 E2、完整第17戰輸入路徑與其餘 blocked 章節仍未完成。

這是 2026-08-09 當次稽核快照：24 個標準 postbattle 節點當時為
**19 active／5 blocked**；其後玩家第22戰曾使當時統計成為20 active／4 blocked，
其後2026-08-13又成為 **21 active／3 blocked**；以上皆為歷史數字，現況已是
2026-08-21後續接線的 **24 active／0 blocked**。現況以
[`58-fd2-exe-re-coverage.md`](58-fd2-exe-re-coverage.md) 為準。這些統計只表示
節點接線狀態，不是重製完成百分比。

## 2026-08-09 raw ch21 post 靜態證據（玩家第22戰；尚未接入）

授權 IDA Pro 9.4 已以固定雜湊的 `FD2.EXE` 重建一次性資料庫，閉合
`0x244b6` 的直接呼叫序列、`0x24512→sub_233C6` 的三組 16-byte raw layout
表、FDTXT_022 索引4/5/6、ACTING raw immediate 65/66、兩個 PAN、
`0x245ce→0x24618` 的九段 indexed transition（LUT 9→1、每段 5 ms、
固定目的地 `0xA0504`、500 ms 尾端與 0..62 調色盤序列）及
`0x1f882→sync→chapter22`。同一工具鏈再追出
`sub_1088D→sub_10B4E→sub_10C50` 的 map21 loader：固定資源 header 是
16 個持久名冊槽、70 筆控制列，map21 raw group0/1/2/3 的事件追加後候選
frontier 為 **66→72→73→79**（強推論）。完整位址、輸入雜湊、工具與
原始表見 [`fd2_ch21_post_ida.txt`](../data/ida/fd2_ch21_post_ida.txt)。

這提升了 runtime 拓撲證據，但不等於畫面或正式 handler 已閉合：IDA 已證實
`0x233c6` 的 16 格 layout、special slot72 與 raw camera 參數，Docker exporter
也已將 acting 65／66 轉錄為可編輯 frame 表；候選 binding 見
[`ch21_post_candidate.json`](../../remake/assets/cutscenes/bindings/ch21_post_candidate.json)
及 [`ch21_post.json`](../../remake/assets/cutscenes/acting/ch21_post.json)，屬 E1
資料消費證據，不是一般玩家畫面證據。由於候選 runtime frontier 是
**66→72→73→79**，而原版 `[0x53a45]` 的全域配置是 96 個 `0x50`-byte
槽、`[0x53beb]` 只是追加 count，不能把 66 寫成物理容量上限。候選仍未證明
slot72 在每一個宣告入口都已 materialize；編譯器因此以「最小已 materialize
frontier」作保守閘門，對此候選明確失敗即關閉並不產生 `runtime_context`，保留
原始 slot72 證據而不猜測短前沿的 record 內容或 renderer 消費。各 frontier
的 record 內容、原版 runtime trace 與 indexed 畫面狀態仍未閉合。`0x24618` 所消費的 raw 相對游標 globals
（`0x53ab9/0x53abd`）與第 21 戰呼叫點 `0x245ce` 的 Y+3 變換已由 IDA 固定；
重製端以呼叫位址核對這個來源專屬橋接（source-specific bridge），未證實來源或偏移會失敗即
關閉。此段是2026-08-09的歷史候選狀態；「仍未建立正式 binding」已由下方
2026-08-11正式E1切片及2026-08-27原生對話補證取代。現行路徑只接受73／79槽，
進入`preparation_ch23`而非`town_ch23`；renderer parity與一般玩家E2仍未宣稱。

## 2026-08-09 raw ch22 pre 靜態候選（玩家第23戰戰前；尚未接入）

合法 IDA Pro 9.4 與 Docker Capstone 以固定雜湊的 `FD2.EXE` 重讀
`0x336a0..0x338c0`。已證實 `0x336ab→0x205da` 載入 context、
`0x336b5→0x32975` 的 16 次 `EBX=0..15` loop、三個 PAN
`(14,32)/(14,29)/(14,13)`、`0x336e5→0x24618` 的 raw push
`[0x53abd]+5`／`[0x53ab9]+6`／`10`／`8`，以及 redraw、palette、
FDTXT_023 0..4、ACTING 68..70、group1 spawn 與 focus/reset 順序。完整
位址、工具、雜湊與證據等級見 [`fd2_ch22_pre_ida.txt`](../data/ida/fd2_ch22_pre_ida.txt)。

重製端已建立可編輯 handler 與研究 candidate binding：
[`ch22_pre.json`](../../remake/assets/cutscenes/handlers/ch22_pre.json) 與
[`ch22_pre_candidate.json`](../../remake/assets/cutscenes/bindings/ch22_pre_candidate.json)。
候選 compiler regression 保留 map22／70 slots／group1 24 rows、五個
FDTXT source、ACTING 68..70 與所有 raw call-site；`0x24618` runtime bridge
只接受來源 `0x336e5` 的 Y+5，並與第 21 戰 `0x245ce` 的 Y+3 明確分開。
這是 E1 的資料消費候選，不是正式 campaign binding；`story_ch23`、
`postbattle_ch23_persist→preparation_ch24`、indexed renderer、一般玩家 DOSBox E2
與戰後城鎮／商店／整備存檔流程仍保持失敗即關閉。

## 2026-08-21 raw ch22 post `0x2189a` 索引呈現轉接規格（玩家第23戰戰後；原語 E1）

合法 IDA Pro 9.4 與 Docker Capstone 以固定雜湊的 `FD2.EXE` 閉合
`0x24754` 戰後 handler 的三個 `0x2189a` 呼叫點（`0x24978`、`0x249c4`、
`0x24a10`）。IDA 偽代碼與指令層共同證實十次外層迴圈、`work+0x8088`、
stride 456、13×8 原始場景建立、312×192 呈現區域、320 呈現 stride，以及
`0x21914`／`0x21955`／`0x2195d`／`0x21986`／`0x219a3` 的巢狀呼叫順序。
原始 push 形狀與 caller 第九參數步進來源均保留於
[`fd2_ch22_post_ida.txt`](../data/ida/fd2_ch22_post_ida.txt)。

重製端已有 `native_2189a_loop` 可編輯原語，將三個呼叫點與所有 raw 引數
寫入 [`ch22_post.json`](../../remake/assets/cutscenes/handlers/ch22_post.json)，
並以 compiler regression 驗證幾何常數、巢狀位址及錯誤 payload 失敗即關閉。
2026-08-21 的 IDA 勘誤進一步證實外層三個實參依序是 runtime unit slot、初始
半徑與每輪半徑步進；因此執行期只接受 `(10,15,1)` 與 `(16,30,1)` 兩種已知
呼叫形狀，不把它泛化成肖像或任意特效。

正式轉接器必須符合下列契約，完成前不得接入 campaign：

1. runtime slot 必須存在且保有原版座標來源；以 `(unitX-cameraX)*24+12`、
   `(unitY-cameraY)*24+18` 建立畫面中心。缺 slot、相機、原始地圖或 indexed
   素材時，整個 beat 不得改變可見畫面或戰役狀態。
2. beat 開始時只建立一次 13×8、stride 456 的 terrain staging snapshot；十輪
   每輪先還原完整 snapshot，再依序取 FDOTHER resource3 的 LUT 0..9。每張 LUT
   必須恰為 256 bytes，任何一張缺失都在第一輪前失敗即關閉。
3. 第 `i` 輪半徑為 `initialRadius+i*radiusStep`；只在 312×192 viewport 內執行
   `0x219ad` 的向零截斷橫向半徑與 LUT remap，接著以既有 native unit/object
   規則重畫物件，最後將 312×192 區域發布到 320-stride indexed VGA surface。
   每輪發布一個可繪 frame；這是重製端 60 Hz 的 E1 排程，不宣稱 DOS 指令週期
   或逐像素時間完全一致。
4. 十輪成功後才執行等價 `0x11cac(0)` 的穩態 native frame；所有 staging 必須
   採先驗證後發布，錯誤時保留 beat 前的 work buffer、VGA surface 與 callback。
5. 相鄰 `0x24b4d(30)` 不是一般淡入。typed adapter 必須先以當下 raw
   FDFIELD／FDSHAP／camera 建立 `work+0x8088`、stride456 的13×9 terrain
   staging，再執行一次完整 `0x11cac(0)` 穩態畫面。之後第 `i` 輪只把
   `work+0x8088+456*(i&1)` 起始的312×192區塊複製到320-stride VGA，等待20 ms
   才進下一輪，共30輪；不得每輪重畫 terrain／unit，也不得用只有 timer 的
   `transitionRevealJob` 冒充。開始前產生完整候選 staging、穩態畫面與兩張交替
   viewport，任何失敗不得發布第一張；每輪必須經 Draw acknowledgement，完成後
   才執行 continuation。60 Hz 下每個20 ms等待採至少一個可見 frame 的 E1 排程，
   不宣稱 DOS 毫秒級時序完全一致。
6. `0x4dbfc` 以完整 `NativeMapEventGrid` 原地套用 `+1 &= 0x03`、
   `+2 &= 0x1f`、`+3 = 0xff`；必須先驗證 header 與長度，並以複本確保失敗時
   不留下半套修改。
7. `0x24a4b`／`0x24a65`／`0x24a7f` 的三次 `0x111ba` 已由直接 push、raw
   filename 與 loader ABI 閉合為 `FDFIELD.DAT#69`、`FDSHAP.DAT#46`、
   `FDSHAP.DAT#47`，並分別回寫 `[0x53a51]`、`[0x53a5d]`、`[0x53a69]`。
   typed binding 必須同時保存 archive 名稱、index、舊 handle owner 與回寫 owner，
   不能只留一個無檔名的 `resource_id`。三者須在候選 bundle 中一次解碼並驗證
   FDFIELD header／cell count、FDSHAP offset table／tile graphics／四位元組 control，
   成功後才原子取代目前 native terrain bundle；`0x4dbfc` 隨後只操作新 FDFIELD
   #69 的完整 raw grid。`0x11eee` 已由 IDA 證實直接消費這三個 owner。
8. `0x10652` 在本 handler 已將 chapter 設為23後，typed adapter 只接受 case23：
   配置59904-byte staging、解碼 `FDOTHER.DAT#42` 到312-stride buffer、釋放暫時
   resource，再執行 `0x24d22(0)` 對應的 indexed stage。不得沿用 `0x10652` 其他
   chapter branch，也不得只記錄「prepare」而不建立後續 ACT73 可消費的 buffer。
   `0x24d22` 的逐列 rotation 已有 raw ch23 post adapter 證據，可重用其 typed
   primitive。IDA 已補證 ACT73 的15-beat high-bit 路徑每 beat 呼叫
   `0x11cac(0)`，後者經 `0x11eee` case23 間接消費 `[0x53aff]`；正式 binding
   必須以同一份 decoded acting73 驗證這個 slot0／pose0／15-beat consumer，
   不得把 #42 另畫成不經 indexed compositor 的 RGBA 圖層。
9. campaign 驗收鏈為 `battle_ch23 → postbattle_ch23_persist → preparation_ch24
   → story_ch24`，並在 preparation node 驗證 JOIN19／22 分支成果、隊伍同步與
   save/load；三條 raw predicate 缺 provenance 時仍須停止。這只可提升為 E1，
   未修改原版的一般玩家同狀態畫面仍另列 E2。
10. `0x247b4→0x233c6` 的 layout 固定為 slots0..16 的17筆 table，加上 special
    slot17 `(21,21,2)`；camera 固定 `(14,14)`。X table 是
    `[20,20,18,19,20,21,22,18,22,18,19,21,22,19,20,21,19]`，Y table 是
    `[19,17,18,18,18,18,18,17,17,16,16,16,16,15,15,15,21]`，pose 表
    slots0..15 為0、slot16 為2（`0x522D5=02`，執行期由 `0x2341D` 寫入，見
    [`fd2_ch23_post_layout_pose_20261126.json`](../data/ida/fd2_ch23_post_layout_pose_20261126.json)）。binding 必須 materialize 全18筆，不得把舊「16×17」散文當成維度，
    也不得漏掉 special slot17 的最後覆寫。
11. runtime constructor 必須遵守 `0x1088d`：先以16個 persistent／部署 records
    建 slots0..15，再由 `0x10b4e` 依 group 追加 map22 FDFIELD records。
    map22 的70筆 raw groups 全 materialize 時 frontier 是86；舊 binding 的
    `slot_count=70` 只描述 map records，不能用於戰後 handler。重製端現有
    `initial_groups=0..9` 是「全部敵人已在場」的 authored 近似行為；本切片只把
    它搬到 party-first runtime append 路徑，保持目前玩家可見參戰集合不變，同時
    修正 slot identity。event52 在 rounds13／15／18／22 的精確追加時序另列
    `BLOCKED`，不得由本次86-slot E1 宣稱原版增援 parity。
12. 正式 binding 只接受 runtime slot count86、story viewport、上述 layout、
    acting71／72／73、三個帶 archive/index/owner 的 reload，以及所有已證實
    indexed／palette primitive。完整 handler 編譯不得有 issue；缺 original asset、
    raw predicate provenance、slot、camera、grid 或 staging 時仍在 campaign
    mutation 前停止。
13. register-bound `0x11df2(EBX,255,0)` 必須以來源位址展開：本 handler 的
    `0x24a24` 是 `EBX=0,2,...,62` 共32次，每次緊接 `0x24a2e` 的4 ms；相鄰
    ch28 `0x256eb` 是0..63，`0x25733` 與 ch29 `0x258cd` 才是62..0。
    compiler 展開 loop body 後必須消費緊鄰的單一 exported delay beat，不能把
    它再附加成第33／65／64次等待，也不能以一個「EBX一律下降」註解泛化。

`0x2189a` typed adapter 已依上述契約實作：compiler 將三個 raw immediate 固化到
typed payload，runtime 一次預驗證 LUT0..9、候選產生十個 effect frame 與一個
`0x11cac` 穩態 frame，逐幀發布後才執行 continuation；缺 LUT0 的回歸證實 buffer
維持不變。`0x4dbfc` 原子公開操作已與三資源候選 bundle 接線：三個 reload 完成
後只在候選 grid 執行 mask，FDOTHER #42 完整 preflight 成功才原子發布新
map／assets／state／staging；錯誤 archive、owner 或資源形狀不改 live state。在第7項 resource
`0x24b4d` typed adapter 也已建立13×9候選 staging、穩態 frame 與兩張 row-shifted
viewport，經30次 Draw acknowledgement／20 ms E1排程後才 continuation；缺第九列
時不修改既有 buffer。layout、runtime constructor 與正式 binding 現已依第10至13項
落地；正常玩家戰果確認回歸由16筆持續隊伍＋70筆 map records 建立86-slot
frontier，跑完正式 handler、同步隊伍後進 `preparation_ch24`，並在該節點通過
存檔／讀檔。因此本切片為 `RUNTIME-E1`；event52 的精確增援時序與未修改原版
同狀態畫面仍分別維持 `BLOCKED`／`PLAYER-E2` 待補。

同一輪又把 `0x247c6` 的 `cmp eax,-1`、`0x24840` 的 persistent lookup
分支，以及 `0x248b5` 的 `cmp [0x53bef],15; jl` 轉成可編輯巢狀 `if`：
`native_inventory_item_present(100)`、`native_persistent_identity_present(18)`
與 `native_round_lt(15)`。這些是原始 byte-level predicate，不是角色或物品
名稱；compiler 與 BeatRunner regression 只在完整 raw inventory／persistent
record provenance 存在時選臂，缺資料便停止。這改善了 handler 的控制流可編輯性，
正式 binding 現已以這三個 predicate 執行；缺 raw provenance 仍會失敗即關閉。
這不解除 event52 時序或一般玩家 E2 gate。

### `preparation_ch24` 正式輸入與冷讀邊界（2026-08-27）

本切片不重開上述 raw ch22 post／玩家第23戰 handler。正式驗收起點仍是
`confirmBattleResult()` 進入 `postbattle_ch23_persist`，跑完綁定 handler 後抵達
沒有 town cancel 的 `preparation_ch24`。整備輸入必須由鍵盤與決定性回歸共用一個
具型別 consumer，依序擁有三個既有狀態：

1. `prompt`：先完整呈現 FDTXT `0x19a` 記錄提示。肯定分支只在 indexed 關框與
   source restore 後呼叫正式 SAVE，再進入零初始化的選人階段；否定或 Escape
   不得離開節點，也必須進入同一選人階段。
2. `selection`：左右／上下只透過既有 `MoveNativePreparationRosterCursor`，Enter
   只透過 `togglePreparationSelection`。persistent record 0 固定出戰、不占15人名額；
   第15筆被選後才進 `0x31d3c` 最終確認。Escape 在無 town 的節點只重置選人，
   不得回到不存在的城鎮或直接跳 `story_ch24`。
3. `confirmation`：左右切換肯定／取消；取消與 Escape 在完整關框後重開零初始化
   選人。只有肯定可在完整 confirmation closing／source restore 後執行
   `confirmPreparationDeparture()`，進入 `story_ch24`。

存檔驗收必須使用同一批由 post handler 同步的 persistent roster。以新 `Game` 冷讀
`preparation_ch24` 後，節點、JOIN 順序、完整角色 raw record 與金錢須保持一致；
重新進入整備仍須依 `0x318c7` 清空部署旗標，不能把存檔當成已選名單。測試可逐幀
確認 indexed job 以縮短等待，但不得略過 continuation 或直接改寫 campaign node。
此鏈最多提升 `RUNTIME-E1`；測試建構戰場與重製 JSON 存檔都不能替代未修改原版
一般玩家 `PLAYER-E2`。

### `ch01_pre` 原生故事對話與第2戰冷啟動邊界（2026-08-27）

本切片沿用已閉合的 `sub_15F84` 故事對話生命週期與
[`ch01_pre.json`](../data/chapter_beats/ch01_pre.json) 所保存的原始處理器定位，不重開通用
renderer。固定版 `FD2.EXE` 的玩家第2戰前處理器入口為 `0x32D18`；四個直接對話
caller `0x32D66／0x32DBB／0x32E24／0x3320C` 依序消費 `FDTXT_002` index 0..3，
展開為1＋3＋6＋10，共20句。每句原生版面必須直接保存該 FDTXT 字串內的
`FFEC..FFEF` speaker control、後接 operand、`FFFE` 列界與 `FFFD` 頁界；不得從
現代可編輯文字、speaker 名稱或 `ch24_post` 的框位反推。

正式資料契約如下：

1. `ch01_pre` binding 的每一個展開 dialog beat 都必須帶完整
   `NativeDialogueLayout`，且 `source_dat/string_index/utterance` 與四個 caller
   的實際 lookup 一致；缺字形、未知 control、空頁、超出13字×3列或 authored text
   與 raw 分頁不一致時，binding 編譯失敗。
2. runtime 沿用原生五階段開框、逐字、完整頁等待時嘴型、換頁及五階段收框；框位
   只由 raw control 決定。既有 acting、PAN、SPAWN 與 `LOADCH` 的
   `[0,9,4,30,1]` persistent 順序不得因改用原生對話而改變。
3. 正常玩家路徑從 `town_ch02→preparation_ch02` 的記錄邊界建立存檔；全新 `Game`
   冷讀後，必須用正式整備與故事輸入抵達 `battle_ch02`。節點、JOIN順序、HP／MP、
   native identity、raw class、command mask及第2戰出生前沿在發布前整批驗證；任一
   必要資產或 provenance 缺失即零發布。

這條鏈只提升早期戰役的 caller-specific `RUNTIME-E1`。Docker 測試可逐幀確認既有
indexed frame owner，但不得直接清除 dialog、改寫 campaign node，亦不得把重製端
鍵盤 consumer 或單張截圖提升為未修改原版 `PLAYER-E2`。依玩家可見99%門檻，幾何、
內容與生命週期一致即可；DOS BIOS 掃描碼、逐週期 tick 與精確音訊不在本切片範圍。

### `ch00_pre` 序章97句原生故事對話（2026-08-27）

本切片沿用已閉合的`sub_15F84`原生對話生命週期、固定版`FD2.EXE`
`sub_3231B`序章handler及[`ch00_pre.json`](../data/chapter_beats/ch00_pre.json)直接
caller，不重開renderer或三段LOADCH。原始handler共有19個對話caller：

- map32／`FDTXT_033`：`0x32382／0x323CB／0x3244D／0x32488／0x324C3／0x324FE`，
  string0..5展開41句；
- map31／`FDTXT_032`：`0x32586／0x325C1／0x325FC／0x32643／0x3267E／0x326C3／
  0x326FE／0x32739／0x32774／0x327AF`，string0..9展開37句；
- map0／`FDTXT_001`：`0x3286E／0x328EC／0x32952`，string0..2展開19句。

合計97句的正式資料不可由可編輯台詞、人物名或舊`upper`欄位反推。每句必須直接
保存來源FDTXT、physical string index、utterance index、`FFEC..FFEF` control、
operand、`FFFE`邏輯列界、`FFFD`頁界與raw glyph投影。`0x16319..0x16365`已證實
第三列後的`FFFE`會呼叫`sub_16E24`並把行號減一，因此三列是**可視窗口高度**，不是
raw page可保存的邏輯列數；typed data不得截掉第四列以後的原文。為避免手工複製造成漂移，受版控
產生器只接受binding既有caller→來源映射與count-aligned line map；它必須逐項比對
handler raw text index，拒絕未知control、缺glyph、空頁、單列超出13字、句數不符或
同key既有內容不同，並以穩定JSON格式重生`dialogue_overrides`。

正式執行期沿用前一切片的延遲indexed場景載體與單一`nativeStoryInput` owner：每次
LOADCH使舊場景失效，第一個原生caller才依已證實terrain、first-seen unit selector、
raw view與隱藏HUD建立私有背景；SPAWN延續同一selector cache。每句完成opening、逐字、
多頁等待／嘴型與closing後才推進下一beat。頁內第四列起沿用既有10幀文字上捲近似，
每次發布後的穩定畫面只保留最後三列；精確DOS wall-clock不在99%門檻。任一場景資產、selector、版面或provenance
不足時保持節點與公開狀態不變並失敗即關閉，不得回退到現代RGBA框假裝成功。

map32 的前兩筆特殊劇情角色沒有落在目前已閉合的 constructor table 範圍，因而
缺少 `0x129EC` gate 所讀的 raw race/class。這不阻擋99%玩家可見門檻：只在劇情
背景合成的私有 roster clone 中以 `(0,0)` 令 gate 採保守「重畫前景」分支；不回寫
`storyActors`、戰鬥狀態或存檔，也不宣稱這兩個 raw bytes 已證實。其餘19筆仍必須
使用完整 constructor provenance；一般戰鬥 compositor 維持失敗即關閉。

驗收以正式`story_ch00_handler→battle_ch01`路徑為界：19個caller／97句全數具有
`NativeDialogueLayout`；至少橫跨map32、map31、map0並同時涵蓋上／下框與多頁；測試
只能透過正式具型別故事輸入及`Game.Update`生命週期前進，不可直接清除`dialog`、跳
beat或改節點。此鏈最高為`RUNTIME-E1`；沒有未修改DOSBox同狀態截圖／音訊與作業系統
鍵盤注入時，不提升為`PLAYER-E2`。依99%玩家可見門檻，不追DOS逐tick或BIOS掃描碼。

### `ch00_post` 第1戰後13句原生故事對話（2026-08-27）

canonical證據為
[`fd2_ch00_post_dialogue_binding.txt`](../data/ida/fd2_ch00_post_dialogue_binding.txt)。本切片
不得重開`sub_15F84`；只把handler `0x22EF6`的唯一caller `0x22F1F`、
`FDTXT_001` string9與既有`ch01.json` scene7 line0..12建立caller-specific typed資料。
生成器必須以`--expected-callers 1 --expected-utterances 13`鎖定本切片形狀，並拒絕
unknown control、缺glyph、非唯一count-aligned target、句數漂移或舊binding不一致。

正式順序固定為13句原生opening／逐字／`FFFD`換頁／三列窗口捲動／嘴型等待／closing
全部完成後，才執行`sync_party`與`set_chapter(1)`，再由campaign既有edge進
`town_ch02`。speaker必須沿共用owner處理`FFEE／FFEF` raw identity→raw `+7`；缺scene
unit provenance時保留節點與隊伍且失敗即關閉，不得回退到現代RGBA框。utterance3第二頁
及utterance9的第四個邏輯列必須由同一10幀／19px有界捲動近似消費，不可截字或改造頁界。
binding須明示`runtime_context.story_viewport=true`，並只接受已資料化事件可形成的
`12／14／18／23／27` frontiers，讓`enterNode`在清除人工節點狀態前把戰場
`NativeMapViewState`交給收框owner；其他cutscene仍不得繼承陳舊視圖。

驗收必須從正式第1戰勝利確認進`story_ch02`，只使用與鍵盤共用的
`nativeStoryInput`／`Game.Update`推進13句；測試不得直接清除`g.dialog`、呼叫
`beatAdvance`或跳過closing。完成後核對原始tuple順序、persistent JOIN順序／raw欄位、
`town_ch02`落點，以及後續`preparation_ch02`存檔／全新`Game`冷讀不退化。本切片最高為
`RUNTIME-E1`；未修改原版同狀態逐幀、精確音訊與作業系統鍵盤事件仍另列。

### raw `ch22_post` 第23戰後十個 caller／56句原生對話（2026-08-27）

canonical證據為
[`fd2_ch22_post_dialogue_binding.txt`](../data/ida/fd2_ch22_post_dialogue_binding.txt)。
本切片沿用已閉合的handler `0x24754`、`sub_15F84`與既有indexed transition，不重開
renderer。十個caller依序消費`FDTXT_023` index8..17，各自展開
`11,8,2,9,4,6,3,1,2,10`句，合計**56句**；舊盤點的89是整份FDTXT index0..17
總句數，不是本handler的驗收數，後續不得沿用。

第一個原始分支只會消費index8或9；第二個只會消費index10＋11、index12或index13；
index14..17則是共同尾段。故單一路徑不得被測試強迫同時播放互斥分支；資料層須證明
56句全部與raw controls／operands／pages相等，分支fixture與正式玩家路徑再共同證明
合法子集及順序。`sync_party`固定在index14之前，不能因對話資料化移到handler尾端，
也不能在前段對話尚未完整收框時提早發布持續隊伍。

原始資料反證舊的全域13字validator：`FFEC`已觀察上限13 glyph、`FFED`為15、
`FFEE`與`FFEF`為14。產生器、具型別驗證器與indexed compositor必須由每句raw
control選擇相同上限；超限時整句失敗即關閉，不得截字、自動換行或猜造頁界。這是
固定雜湊原始資料的可接受形狀，不宣稱原版可為任意新文本自動排版。

同日後段資料盤點補上不可省略的token契約：上限計算單位是raw FDTXT ordinary word，
不是Unicode rune。`FDTXT_029` index12的`ASR-07`由三個各自展開兩字元的原版glyph
組成，13個raw格會形成16個Unicode字元。`NativeDialogueLayout`因此須為非一字一
glyph的列另存與`pages`同形的`glyph_pages`；每個token對應一個raw word，串接後
必須等於可搜尋整列，renderer逐token查原版字形並前進16px。一字一glyph時`pages`
可無損反推而不重複保存；產生器遇到多rune glyph卻未建立`glyph_pages`即不得宣稱
raw equality。舊資料的逐rune路徑不可外推成多字元glyph支援。

binding沿用86-slot戰後場景與`story_viewport=true`，十個caller均須具備
caller-specific `NativeDialogueLayout`。產生器必須以
`--expected-callers 10 --expected-utterances 56`鎖定形狀，並拒絕unknown control、
缺glyph、非唯一count-aligned target或舊binding漂移。正式驗收從第23戰戰果確認進
raw ch22 post，只使用與鍵盤共用的具型別故事輸入及`Game.Update`完成實際可達分支，
再經既有提示存檔、全新`Game`冷讀、15人整備與取消重選抵達`story_ch24`；不得直接
清除dialog、跳beat或改寫節點。完成後最高為`RUNTIME-E1`，未修改原版同狀態逐幀、
精確音訊與作業系統鍵盤事件仍不提升為`PLAYER-E2`。

## 2026-08-09 raw ch24 post `0x24df2` 函式邊界與 owner 勘誤（E1）

固定版 `FD2.EXE` 的 IDA Pro 9.4 與 Docker Capstone 共同固定 handler table
index24 的 raw entry `0x14df2`（線性位址 `0x24df2`），以及相鄰 index25 的
`0x14e80`（線性位址 `0x24e80`）。完整輸入雜湊、檔案／線性位址與逐項指令見
[`fd2_ch24_post_ida.txt`](../data/ida/fd2_ch24_post_ida.txt)。table index 只代表
raw dispatch，不直接代表玩家戰次。

`sub_24DF2` 的已證實順序為：FDTXT_025 index6 → `0x135dd` raw PAN
`(4,16)` → `0x10b4e(2)` → ACTING resource75 → FDTXT_025 index7 →
`0x112a5(0x1a)` persistent append → `0x11506` → push raw `0x1d` 跳入共享
`0x237c8` 尾段。Capstone 顯示 `0x237c6` 是 direct-entry 的 `push 0x0e`，
`0x237c8` 本身是 `call 0x112a5`；因此 `0x24e7b` 的中途跳入會跳過固定
14，讓 `0x112a5` 消費呼叫者壓入的 `0x1d=29`。ch12 的 `push 3→jmp 0x237c8`
與 ch14 的同型呼叫是交叉證據。固定角色表與 authored map／party 交叉確認
26 為聖寇拉斯、29 為亞奇梅吉；現行可編輯 handler 已保存為 `join` 26 與
`join` 29，原始位址仍保留在 `source.addr`。這是角色操作的強推論，並不等於
戰後 handler 已能直接消費目前重製端的 battle State。
補充追查已證實 `0x10b4e(2)` 會以 FDFIELD row `+0x15` 比對 group，逐筆呼叫
`0x10c50` 建立 runtime record；map24 resource 073 的 70 筆列中 group2 恰有
1 筆，故候選 binding 的 `spawn_groups["2"] = 1` 是可重生的列數投影。這只
閉合增援 materializer 的靜態列數；26／29 的 JOIN 角色判讀仍只到強推論，
不解除一般玩家與戰間節點的 E2 gate。

現有 map24、FDTXT_025、ACTING resource75、26／29 的 map／party 對照支持
「`0x24df2` 是玩家第25戰 post handler」；先前同號接到
`postbattle_ch24_persist → town_ch25` 已撤回。

**2026-08-13 勘誤與執行期閉合（E1）：**舊說把完整70筆 map control 預載後再加
16名隊員，誤造86-slot battle State。原版追加式拓撲其實是開戰先建立16名隊員與
group0的46筆，形成62；第6回合 event56 在`0x3549f`呼叫`0x10b4e(1)`，再追加
group1的8筆成為戰後入口70；`0x24df2`隨後呼叫`0x10b4e(2)`，追加唯一 group2
成為71，ACTING resource75才操作新建立的slot70。group255沒有任何初始或事件
materializer，不進 runtime。`ch25.json` 已改採 `runtime_append_groups`，正式
`postbattle_ch25_persist` 綁定 `ch24_post.json`；Docker／Xvfb 回歸實際走過
`battle_ch25 → postbattle_ch25 → town_ch26`，驗證 JOIN26／29、`sync_party`、
章節25與 town node-boundary save/load。這解除 runtime E1 gate；尚缺未修改一般
玩家原版同狀態 E2，不宣稱逐像素或完整玩家路徑一致。

2026-08-25 的 caller-specific 對話規格只處理這個 handler 的兩個已證實 lookup。
`0x24E1B`／index6 必須將 scene2 lines0..6 物化為
`上、下、上、下、下、上、下`；`0x24E62`／index7 必須將 lines7..17 物化為
`上、下、上、下、上、下、上、下、上、上、上`。來源是原始 FDTXT words 的
`FFED/FFEF` 上框及 `FFEE` 下框，不得回退到 `speaker>=32` 猜測。typed beats
必須把 `Upper` 帶到普通 Enter／Space 對話生命週期，缺少 explicit mapping 時
此切片失敗即關閉。本切片不宣稱原生 indexed frame、完整 FFxx renderer、逐字
發布、嘴型時序或 E2；那些仍需各自的正式 consumer 與同狀態原版比較。

## 2026-08-09 raw ch29 terminal body `0x2bce5→0x2c405`（E1）

合法 IDA Pro 9.4 與 Docker Capstone 以固定版 `FD2.EXE` 重讀終局函式完整範圍；
位址、函式邊界、雜湊與逐段 raw 順序見
[`fd2_ch29_terminal_body_ida.txt`](../data/ida/fd2_ch29_terminal_body_ida.txt)。
`sub_2BCE5` 的兩個 caller 仍是 `0x2545d` 與 `0x25970`；後者在 `0x25975`
自迴圈，不能被寫成 campaign 返回。前綴已證實 resource `FDOTHER.DAT#0x36`、
frame0／frame9、`0x11df2` 的 `0x3f..0` ramp、三輪重複 ramp、frame
`0x0c..0x6c`、40 次與 200 次 indexed composite，以及於 `0x2c172` 呼叫
獨立 `sub_2C405` 的順序。

`sub_2C405` 另以 raw `0x1088d(0x1e)` 建立終局 staging，先跑 500 次
`0x11d40`／`0x11eb0` 迴圈，再於 `0x2c548` 配置 TAI／FDOTHER／FIGANI／DATO／
FDTXT 所需的 montage context，依 `[0x53bfb]-1` 逆序處理 runtime record。
這補足了「前綴已 lower」與「完整終局可接 campaign」之間的證據差距，但仍不
證實 `0x1e` 是玩家戰次或下一節點。

輸入方面，`0x10620` 只比較 absolute `word[0x41a]`／`word[0x41c]`，
`0x4e031` 只複製前者到後者；兩者都有其他 caller。`0x2c950`／`0x2c961`
因此只能保存 raw 字組變化閘門，不能猜成 Enter、Space、Esc 或 generic skip。
`MontageCycle`、`Player` 與 `MontageTail` 維持獨立可驗證執行器；indexed owner、
輸入事件、一般玩家 E2 及 battle→postbattle→town/shop/preparation/save
campaign handoff 仍失敗即關閉。

## 2026-08-09：戰間與指令格的窄回歸邊界

- 天空之鑰材料不足分支已由 `TestInventoryRecipeInsufficientReturnsToTownAndSaveLoad`
  實際驗證 `recipe→insufficient→town`，在 town22 等價節點保存後清除暫態並讀回
  持續隊伍；這只補可編輯戰間／存檔邊界，不解讀 raw `ch21_post`，也不提升一般玩家 E2。
- `TestNativeCommandGridMissingInputsRemainInert` 只驗證空 command ID 與越界選取值的
  純資料失敗即關閉契約；它不開放未知 command、效果或 renderer 語意。兩項回歸均在
  Docker 中執行，UI-03／UI-12 的其餘原版證據門檻維持不變。

## 2026-08-09 raw index28 `0x2548c`（玩家第29戰 post 候選；E1）

raw handler table index28 的 bytes `8c 54 01 00` 解析為線性位址 `0x2548c`，
與 index29 的 `0x25757` 是兩個不同函式。IDA／Capstone 證實 `sub_2548C`
由 `0x25e23` table consumer 呼叫，順序包含 FDTXT_029 string10／11／12／13／
14／15、`0x35bba(20)`、raw `0x10b4e(9)`、PAN raw `(9,8)`、
`0x12cea(10,15)`、`0x22253` 的五個 raw push、三段 `0x24b4d(20)` 過場、
三次 `0x35e5a`、兩段 `0x11df2` 調色盤迴圈，最後 `0x11506` 與
`inc [0x53c03]` 返回。逐項位址、雜湊與文字跨場景 mapping 見
[`fd2_ch28_post_ida.txt`](../data/ida/fd2_ch28_post_ida.txt)。

map28（現行 `battle_ch29`）、FDTXT_029 count-aligned index10..15、raw
index28 與最後的 chapter-global increment 共同支持「玩家第29戰 post handler
候選」；不再把 index29 的 terminal self-loop 當成第29戰。【2026-08-21 勘誤】
`0x25535` 專用 `0x22253` battle-state presenter、`0x24B4D` 與 `0x35E5A`
indexed DAC presenter 已達窄 E1；仍由第29戰 runtime topology、dialog／pan binding、
正式 save flow 與未修改一般玩家 E2 阻擋，因此不能把現有
`postbattle_ch29_persist` 接到 `preparation_ch30`。campaign、城鎮／商店／整備／
存檔仍採 fail-closed；這一節不宣稱正式 binding。

補充 raw 邊界：`0x35bba(20)` 的完整 body 已固定為從 runtime index20 起，
逐筆清除 0x50-byte record 的 `+0x40`，再呼叫有七個其他 caller 的共用
`0x1db65`。`0x1db65` 讀取 raw `+0/+1/+5/+0x40` 並進入共用 indexed
呈現／更新鏈；這只刪除「`0x35bba` 完全未知」的過時斷言，不命名 `+0x40`
成 HP／狀態，也不把 `0x1db65` 接成 ch29 renderer 或 campaign owner。
indexed frame、一般玩家 E2 與 battle→postbattle→town／shop／整備／save
仍失敗即關閉。完整 raw 位址與雜湊見
[`fd2_ch28_post_ida.txt`](../data/ida/fd2_ch28_post_ida.txt)。

## 2026-08-09：玩家近戰選單到結算的亂數邊界（E1 重製端）

玩家在戰場 action menu 確認近戰目標後，`Game` 現以注入的遊戲亂數呼叫
`battle.State.AttackWithRNG`，不再經由會消耗程序全域亂數且丟棄結算欄位的舊
`State.Attack` 介面。`AttackResult` 的未命中、暴擊、傷害與經驗資料會保留到
訊息／演出橋；缺少 `Game` 亂數來源時先停止，避免部分 mutation。這只證明
重製端「選單→型別結算→演出」的消費鏈與固定種子可重現性，不把青衫公式升格
為原版攻擊 ABI，也不宣稱命中表、劍技、完整經驗 UI 或一般玩家 E2 已閉合。
回歸涵蓋確定命中、缺少亂數的失敗即關閉，以及訊息保留未命中／暴擊／經驗。
正規化 `aiStep` 也共用這個亂數邊界，缺少來源時停止而不標記單位已行動；這只是
重製端 deterministic consistency，不能當成原版 native AI 回合執行證據。

## 2026-08-09：指令環疊加完整原生戰場畫面（E1 重製端）

Docker／Xvfb 實際抓圖發現：完整 `FDOTHER.DAT` 存在時，指令環與原始 command
grid 原先被錯誤排除在 `drawNativeMapFrame` admission 之外，短地圖會在畫面下方
留下黑帶。現在只有已 materialize 的完整 native frame 才允許 ring／command grid
疊加；缺資源仍走既有可玩回退，不以黑帶或猜測補畫原版資料。回歸鎖定 modal
admission，並保存目前 source 的
[完整戰場指令環畫面](../figures/action-overlay-native-remake-fullframe.png)。
這是重製端 renderer 接線修正，不是原版 DOSBox 逐像素差分。

## 2026-08-10：戰鬥狀態欄姓名字模消費端勘誤（E1）

全螢幕戰鬥狀態欄的框、血條與數字原本已使用原版素材，但姓名路徑仍使用
28 像素現代字型，造成 GitHub 戰鬥演出圖的字形與原版不一致。`35` 的 IDA／
Capstone 證據已確認 `0x18c6d→0x15f84→0x4ea2a` 消費 FDOTHER#4 的 16×16
1bpp glyph；重製端現以可版控的 `FDOTHER_004.bin` 與
`unicode_to_glyph.json` 逐字建立索引畫面，再以原版前景／陰影索引放大 2×。
缺少字模或 Unicode 對映時才退回既有 TTF，未知字元不會被猜測成其他 glyph。

2026-08-25執行期稽核發現上述索引載入曾因JSON頂層`_comment`字串被直接解成
`map[string]int`而整批失敗，初始化又退回TTF；因此2026-08-10截圖只能證明素材
存在，不能證明正式消費端真的啟用。現改為只明確略過`_comment`，其餘key仍必須
是合法整數glyph且在字模範圍內；「盜賊」實檔載入與同狀態抓圖是新的驗收閘門。

Docker／Xvfb 實際產生 [`battle-native-name-remake.png`](../figures/battle-native-name-remake.png)，
完整輸入雜湊與命令見 [`battle-name-glyph-ch01.json`](../data/ui-traces/battle-name-glyph-ch01.json)。
這只關閉「狀態欄姓名字形」的重製端 E1 消費端差異；攻擊幀時序、傷害／閃紅、
台座、完整 command／spell／item presentation 及未修改一般玩家同狀態 E2 仍維持
失敗即關閉，不能把這張圖宣稱為整個戰鬥介面完成。

## 2026-08-09：戰鬥回合至戰後城鎮的 runtime 垂直切片（E1 重製端）

`Game.endTurn` 現在以實際 `endTurn → aiStep → finishTurn → completeTurn →
checkResult` 完成敵方回合；勝負結果停留在 battle node，只有玩家結果畫面的
Enter 才經 `confirmBattleResult` 進入可編輯的 postbattle cutscene。回歸中的
postbattle beat 先執行 `sync_party`，再執行章節標記並經淡出 callback 進 town，
因此不會把戰後隊伍同步或城鎮邊界折疊成「直接下一戰」。

`TestEndTurnEnemyPhaseResultEntersPostbattleCutsceneThenTown` 在 Docker／Xvfb
通過，並檢查持續隊伍快照與結果清除。這是最小可重現的 E1 runtime 邊界；敵方
目標選擇、原版逐章 handler、一般玩家 DOSBox E2 及 town/shop/save 的完整玩家
路徑仍未宣稱完成。

### 2026-08-10：戰場命中色盤脈衝採失敗即關閉

固定版 `FD2.EXE` 的 IDA／Capstone 證據已閉合 `0x2939d` 的條件式 DAC 分支：
只有 frame record `+4 == 1`、傷害步進完成，且 `0x29f72` 的兩個原始輸出欄位
非零時，才執行索引 0 的兩段色盤寫入與 20/40 毫秒等待。證據與可重生命令見
[`fd2_battle_impact_pulse_ida.txt`](../data/ida/fd2_battle_impact_pulse_ida.txt)。

重製端的正規化 `AttackResult` 尚無這些欄位的位址來源，故移除原先無條件的
RGBA 全畫面紅罩；目前只保留原版 impact 參考圖支持的守方紅色剪影，攻方維持
原本 FIGANI 幀，不把它或其他欄位猜成原始 DAC 脈衝。這是避免 GitHub 戰場圖
產生整片泛紅或攻方對稱染紅的安全修正；原始輸出轉接器、完整攻擊時序及一般
玩家 E2 仍是未解除閘門。

同一命中 fixture 另確認狀態欄的可見邊界：原版在 impact 開始時立即顯示
post-hit HP，重製端已移除沒有 raw provenance 的 8 tick 中間值；守方剪影 E1
近似色值對齊原版擷取 RGB `(190,0,0)`。正規化原版／重製／差異遮罩保存於
[`battle-impact-compare-20260810.png`](../figures/battle-impact-compare-20260810.png)，
逐 RGB 差異仍有 3933 像素，故這是兩項可見差異的窄修正，不是完整戰鬥 UI E2。

守方 FIGANI 待機幀也已撤回固定 `(prog/6)` 選幀，改由 descriptor `+6` 與
`FD2_BATTLE_FPT` 的純排程橋消費；攻守任一延遲表缺失即失敗即關閉。這只收緊
renderer 輸入契約，不能把排程本身解讀成命中、傷害或 DAC 語意。

### 2026-08-25：`0x2939D` 命中位移規格（RE-CLOSED／DATA-READY）

IDA Pro 9.4 的直接 consumer 推翻舊「`0x5255F／0x52577` 是 idle fallback」說法：
兩張表是六相位水平／垂直位移，依序由相位5→0消費：

```text
(14,10), (18,8), (14,6), (9,4), (4,2), (0,0)
```

`0x29F72` 第一個未命名輸出為0時，同時啟用相位5與 palette override 33；每個
frame `+6` inner present後相位減一。第一個 unit raw `+6==0` 使用正方向，非零
使用負方向。玩家攻擊盜賊的第二次配對因此把守方 idle base 的第一幀從 header
座標 `(16,40)` 移到 `(2,30)`，其紅色像素邊界與原版命中錨點對上；這只閉合
剪影位移，不代表其餘畫面像素完全一致。主證據見
[`fd2_battle_impact_displacement_ida.txt`](../data/ida/fd2_battle_impact_displacement_ida.txt)。

重製端資料規格新增純位移排程：輸入為原始相位與正負方向，輸出為 `(dx,dy)`；
超出六相位即失敗即關閉。完整六相位目前只到 `DATA-READY`。由於原始
`0x29F72` 欄位尚未進入 `AttackResult`，正式執行期只把既有 E1 剪影錨點接到
已觀測的第一個相位5：玩家側攻擊採負方向、敵方側採正方向。不得把 Crit／Hit
或其他 normalized欄位宣稱為原始 trigger；完整相位生命週期、DAC與精確觸發仍
失敗即關閉。

## 2026-08-10：人工智慧與結局音訊的證據閉合更新

本輪把原始人工智慧與終局音訊拆成可驗證的邊界，沒有把尚未證實的演出語意
接入正式劇情：

- `0x14EF0` 的 runtime bridge 現在嚴格要求 `0x14237`、`0x1598A`、
  `0x1567E` 三個 producer 的原始結果，以及 actor／target `+0x34`、
  `+0x48/+0x4A` 與 command/item 來源；依 IDA 已證實的 raw tree 分派到
  `0x1548E`、`0x15311`、`0x15055`。這是 E1 窄執行切片，不是完整 AI 或 E2。
- mode 3／9 的 `0x12C60` raw `+0x35`→`+0x08` first-match、mode 5 的
  `0x15DF3` mutable event grid／field-control row／`+0x31..+0x33`／
  `0x53AD5`／`+0x34=7` state tail 已有可編輯資料與 transactional adapter。
  mode 5 的 `0x25B45` raw AIL sample（resource `[0x53EE8]`、index `12`、
  loop `1`）已接到同一 FDOTHER #31 導出的 `sfx_12.wav`，缺樣本時失敗即關閉；
  `0x17AA9` 不是 mode 5 的 direct caller。mode 11 的雙動作
  transaction，以及 `0x13FD4` 的 recovery presentation 仍 fail-closed。
- 指令、法術與物品決策只在 raw command／item effect route 完整時執行；
  unknown command、未閉合 relocation、零分勝者與 spell presentation 不得
  由 normalized 名稱或一般玩家 UI 推回。證據見
  [`fd2_ai_mode5_event_ida.txt`](../data/ida/fd2_ai_mode5_event_ida.txt)、
  [`fd2_ai_mode5_full_ida_20260810.txt`](../data/ida/fd2_ai_mode5_full_ida_20260810.txt) 與
  [`fd2_ai_mode11_13fd4_ida.txt`](../data/ida/fd2_ai_mode11_13fd4_ida.txt)。
- 終局播放器新增三個由 IDA 直接確認的事件：`sub_2C405` 前段
  `0x2C5CF→FDMUS_004`、`sub_2BCE5` 尾端 `0x2C1AC→play_bgm(-1)`，以及
  `0x2C1F5→FDMUS_018`。2026-08-12 起，唯一已獲 runtime 消費權的 cue 是
  `FDMUS_004`：它必須在精確 `0x2C548` 邊界，且只由
  `FD2_APPROXIMATE=1` 的嚴格 `native_ending_prefix` 最終節點消費；確認後
  回到可編輯結語。停曲與 `FDMUS_018` 仍僅保存為觀測事件。完整 `0x2BCE5`
  indexed montage、原始輸入交接、raw ch29 terminal owner 與一般玩家終局 E2
  仍未接通，因此不能宣稱原版結局演出或逐音符一致。

補充一個不改變執行期狀態的 mode 11 E0 邊界：
`SelectNativeAIMode11Transaction` 只驗證兩個 raw score 是否存在，並保留
`[0x53C23]`／`[0x53C4F]` 各自的 `>=6` 路由選擇；`0x14121` 以獨立的 mode 11
路由型別表示，避免與 `0x14EF0` 尾端混稱。它沒有 transaction owner、演出或
指令／法術／物品效果，因此不能解除 mode 11 的 E1／E2 閘門。

`PlanNativeAIIdleRecovery` 同樣只保存 `0x13FD4` 的 raw HP／gate 判定與
`max/5` 封頂結果，`ApplyNativeAIIdleRecovery` 才在同一 raw snapshot 上提交
寫入。這是可測的 state-only 邊界，不是 `0x12D7B` presentation、mode 2
handoff 或一般玩家回合證據。

### mode 11 直接控制流勘誤（E0）

合法 IDA Pro 9.4 與 Docker Capstone 已固定 `0x13A9F` 的 mode 11 分支從
`0x13E02` 直接呼叫 `0x1598A`，接著無條件呼叫 `0x14237`；它不是先經
`0x14EF0`。`[0x53C23] >= 6` 只控制 `0x15311`，`[0x53C4F] >= 6` 只控制
`0x1548E`，不足時才走 `0x14121`，且零回傳才進 `0x13FD4`。完整指令、函式
邊界、caller 與 raw writer 見
[`fd2_ai_mode11_full_ida_20260810.txt`](../data/ida/fd2_ai_mode11_full_ida_20260810.txt)。
重製端目前只保存無副作用的 E0 路由選擇，尚未接 transaction owner、演出或
一般玩家回合，因此維持失敗即關閉。

### `0x13FD4` presentation 邊界補證（E0）

完整指令重新固定 `0x13FD4..0x14120` 的三次 `0x17AA9(1)` 等候、兩次
`0x1DA16` raw 影格解碼，以及 `0x11EB0` 的 312×192、456→320 stride 緩衝區
拷貝；`0x19082` 另以未命名的原始 `a3==0` 作為 caller gate。證據見
[`fd2_ai_13fd4_full_ida_20260810.txt`](../data/ida/fd2_ai_13fd4_full_ida_20260810.txt)。
這只提升 raw presentation 邊界的 E0 證據；重製端仍只執行 state-only
`PlanNativeAIIdleRecovery`／`ApplyNativeAIIdleRecovery`，缺少同狀態原版逐幀
擷取時不得接入正式 renderer 或替參數命名為回血／音效效果。

## 2026-08-11：mode 11／`0x13FD4` 交易邊界與原版玩家回合錨點

本輪把兩個高影響 native 路徑整理成可測但不猜語意的交易邊界：

- `NativeAIMode11Stage`／`ExecuteNativeAIMode11Transaction` 僅執行已證實的
  stage 順序與 route 位址。第一段只有 raw `[0x53C23] >= 6` 才進
  `0x15311`；第二段永遠存在，由 raw `[0x53C4F] >= 6` 選 `0x1548E` 或
  `0x14121`。stage callback 缺失或失敗會停止後續階段。此 API 不提供
  command、physical、spell、item、movement 或 indexed effect 語意；正式 runtime
  owner 另由 `native_ai_mode11_runtime.go`／`native_ai_mode11_execute.go` 接線，
  因此不可把這個純 stage API 本身直接視為完整敵方 AI planner。
- `NativeAIIdleRecoveryPresentation`／
  `ApplyNativeAIIdleRecoveryWithPresentation` 保存 `0x13FD4` 已證實的
  sample、解碼、拷貝與 wait 參數；presentation callback 必須成功且不得改動
  raw record，才會以 `max/5` 封頂結果寫回 `+0x40`。缺 owner、callback 錯誤
  或 record 竄改會回復快照並失敗即關閉。該 API 保持原始 callback 契約；
  實際 indexed／音訊消費端由 `native_ai_idle_recovery.go` 另行提供，仍不替
  `[0x53EEC]` index 4 命名。
- Docker 的 `go test ./internal/battle -run 'NativeAIMode11|NativeAIIdleRecovery'`
  已通過；原版未修改複本另由 Docker DOSBox 走到第一戰第一個我方單位的
  玩家指令格，畫面與輸入時間線見
  [`native-player-turn-original.json`](../data/ui-traces/native-player-turn-original.json)。
  這是一般玩家回合 E2 原版錨點，不是重製端同狀態對照，也不解除敵方
  回合、逐幀／逐音訊 parity 或完整戰場 UI 的 E2 閘門。

### 2026-08-11 目前 owner 狀態勘誤

上一節的「尚未接線」是本輪開始前的邊界；目前已補上受 raw provenance
保護的 E1 消費端：

- mode 11 由 `native_ai_mode11_runtime.go` 建立兩段 stage，
  `native_ai_mode11_execute.go` 保持 `0x15311`→`0x1548E`／`0x14121` 的同單位
  continuation。`0x15311` 的已閉合 command／item family 重用既有 executor；
  `0x1548E` 使用 typed physical damage／FIGANI owner；缺 target、path、table
  或 raw provenance 時失敗即關閉。
- `0x13FD4` 由 `native_ai_idle_recovery.go` 消費 raw sample、indexed map
  compositor、FDICON selector 與修正後的 312×192 copy ABI，逐 frame 等待後才
  寫回 HP。音效只接受 `[0x53EEC]` index `4`／loop `1` 的現有 `sfx[4]`；
  `0x1DA16` mode、sample 高階名稱與色彩語意仍未知。
- 這些變更只把證據接到 E1 窄切片，不提升為原版一般玩家 E2、逐像素／逐音訊
  parity，也不替其他 `0x13FD4` caller 猜測玩法。驗收入口與剩餘 gate 以
  `docs/knowledge-base/91-worklist.md` 為準。

敵方物理攻擊的重製端提交契約另採原子失敗邊界：mode 2一般AI與mode 11
`0x1548E`都必須先確認攻方attack FIGANI、守方idle FIGANI及兩者descriptor delay
可建立完整排程，才可呼叫會消耗RNG並修改HP的`AttackWithRNG`。因此缺任一演出
資產時不得扣HP、發死亡獎勵、消耗RNG或標記行動完成；不能先做state transaction
再以文字結果代替原版全螢幕戰鬥演出。這是重製端失敗即關閉與原子發布契約，
不冒稱DOS內部存在資產錯誤分支。玩家專用`0x1D6C8`只屬玩家
command17–23／25–27；敵方`0x15311`直接進effect table，故敵方17–19不套用
palette前段。但先前進一步稱其可維持state-only的句子已失效：跳表會進三個wrapper，
而wrapper後的writer本身擁有effect／mask／numeric tail，正式runtime必須保留該段。

## 2026-08-11：玩家第22戰戰後→整備 E1 邊界

raw `ch21_post`（玩家第22戰戰後）已從候選提升為正式可編輯 binding：

- `remake/assets/scenarios/ch22.json` 明確使用 `runtime_append_groups`；正常
  整備選出的16名隊伍先建立，再依 map21 FDFIELD group0／1／2／3 的原始順序
  形成 66→72→73→79 的 runtime frontier。
- `remake/assets/cutscenes/bindings/ch21_post.json` 只接受 73 或79槽，因為
  raw `0x24512` 會直接寫 slot72；66／72槽在編譯或執行期停止，避免以未物化
  的記錄假裝演出可達。ACTING 65／66、三段 FDTXT_022、兩次 PAN、
  `0x24618` 九段 indexed transition、`0x1f882` 淡出、`sync_party` 與
  `set_chapter(22)` 均保留原始位址與可編輯 payload。
- `campaign_full.json` 的 `postbattle_ch22_persist` 現接至該 binding，完成後
  進入既有 `preparation_ch23`，不是直接跳到下一場戰鬥。Docker/Xvfb 回歸以
  group1+2（73）及 group1+2+3（79）兩個明確 frontier 實際消費 handler、
  持久隊伍與整備節點；原始資產採唯讀掛載。

這是 E1 的原始 handler→runtime→整備垂直切片，不是一般玩家 E2。未證實的
66／72-slot 結束狀態、玩家未修改 DOSBox 同狀態截圖、以及第23／24／25／29戰
仍維持失敗即關閉，不得由本切片推論完整戰役 parity。

## 2026-08-11：ch22 正式結果確認與整備存檔邊界（E1）

`TestChapter22BattleResultPreparationSaveLoadUsesProductionBoundaries` 將既有
ch22 runtime fixture 接到玩家可見的正式結果消費端：先以 73-slot（group1／2）
的已證實 frontier 建立 map21 狀態，再設定已完成的 battle result，呼叫
`Game.confirmBattleResult`；測試不直接呼叫 `Runner.Advance` 或 handler。既有
`postbattle_ch22_persist` binding 完成後進入 `preparation_ch23`，確認持久隊伍已
同步、battle array 已清除，並在該整備節點的隔離 XDG 目錄寫入自有 JSON 存檔。
重新透過 `loadGameFromSlot` 後，node、chapter、party roster、join order 與 deploy
狀態均保留，且不重新帶回 transient battle state。

這只關閉重製端 E1 的「戰鬥結果→戰後 handler→整備→存檔／讀檔」消費邊界；原版
未修改一般玩家 E2、同 raw 狀態的畫面／音訊差分、66／72-slot 入口，以及尚未綁定
的 ch23／25／29 戰後節點當時仍保持失敗即關閉；其中玩家第24戰已由
2026-08-21 raw ch23 adapter 勘誤為 E1。測試使用的資產唯讀掛載與
`--rm` Docker/Xvfb 命令列在遊戲測試報告中保存。

## 2026-08-11：玩家第23戰 ch22_pre 的 LOADCH 視圖來源已補證（E1）

本輪追加 IDA Pro 9.4／Docker 證據，閉合原先「`loadch` 後游標／視圖來源
尚未證實」的窄問題；歷史候選段落保留，不把舊的未知改寫成畫面完成：

- `0x205da` 在呼叫 `0x1088d` 後，明確將 `[0x53AA9]`／`[0x53AAD]`（鏡頭）、
  `[0x53AB1]`／`[0x53AB5]`（絕對游標）、`[0x53AB9]`／`[0x53ABD]`
  （可見游標）全部寫成零，接著呼叫 `0x11CAC(1)`。`0x135dd` 只讓鏡頭與
  絕對游標同步步進，沒有寫入可見游標；完整指令與雜湊見
  [`fd2_ch22_pre_view_reset_ida.txt`](../data/ida/fd2_ch22_pre_view_reset_ida.txt)。
- 因此第一次 PAN `(14,32)` 後，`0x336e5` 的 `[0x53AB9]+6`／
  `[0x53ABD]+5` 解析為可見相對 tile `(0,5)`；重製端以場景專用
  `NativeMapViewState` 載體保存六個原始全域，不把它冒充成 `battle.State`。
- 正式 `story_ch23` 已接 `assets/cutscenes/bindings/ch22_pre.json`；Docker＋Xvfb
  真實回歸涵蓋 70 筆 LOADCH roster、選定 16 人隊伍、16 次停用、三段 tile-step
  PAN、indexed transition 與進入 `battle_ch23`。`ch23.json` 沒有
  `runtime_append_groups` 的明確契約，故 handoff 會安全重建正式戰場，不宣稱
  handler 部分陣列與戰鬥共享；這是避免未證實語意接入的失敗即關閉邊界。
- 此項是靜態證據到重製 E1 窄切片，不是未修改一般玩家 DOSBox E2、逐像素／逐音訊
  parity，也不解除 `postbattle_ch23_persist` 的戰後城鎮／商店／整備／存檔 gate。

### 2026-08-11：CONTINUE current-runtime command grid E2 勘誤

重新檢查原版資料後，確認工作區內的 `FD2.SAV` 是可解碼的 current-runtime
快照，不是「完全沒有有效存檔」：固定雜湊的快照為 chapter0、12 筆 runtime
records、camera `(1,13)`、absolute cursor `(8,17)`、visible cursor `(7,4)`。
在 Docker DOSBox 以未修改輸入從開場按 Escape、標題 `CONTINUE`，再按 Enter
開啟游標單位的 command grid；兩個 320×200 client crop 與完整輸入時間線見
[`native-continue-current-runtime-e2.json`](../data/ui-traces/native-continue-current-runtime-e2.json)。

這項勘誤只把「沒有任何一般玩家 command grid oracle」修正為「章節0已有
E2 原版錨點」；沒有把章節0快照外推到 ch22／ch23，也沒有解除重製端
CONTINUE 的 pending-group／`Game` controller handoff 閘門。未修改原版與重製端
尚未同一 raw runtime 狀態逐像素配對，故 UI-03 仍為 partial。

### 2026-08-11：未修改原版敵方回合 E2 錨點

沿用同一份固定雜湊 `FD2.SAV`，在未修改原版 DOSBox 中實際執行
`CONTINUE → Return 開啟 command grid → Down 選 END → Return → Return(YES)`。
約 1 秒畫面顯示 `ENEMY PHASE`；約 10 秒仍在敵方回合，約 20 秒回到玩家操作狀態。
這是一般玩家輸入可達的原版 E2 邊界，輸入時間線、來源與 PNG 雜湊保存於
[`native-enemy-turn-original-e2.json`](../data/ui-traces/native-enemy-turn-original-e2.json)。

證據只閉合敵方回合的進入／持續／返回畫面，不把畫面變化命名成特定目標、移動
評分或命令效果；重製端尚未以同一 raw runtime 狀態完成逐幀配對，未知 AI 語意仍
失敗即關閉。`CAMPAIGN-POSTBATTLE-E2-FULL-PATH` 也仍需逐章保留戰後城鎮／商店／
整備／存檔節點的正常玩家路徑。

> 歷史快照（2026-08-20）：下段的 chapter0-only／泛用文字層限制已由
> 2026-08-22 共用 owner 與 indexed renderer 取代，只保留形成過程。

2026-08-20 已把同一輸入證據的狹義消費端接到正式重製路徑：只有 chapter0
current-runtime 空游標面板的 Down（內部 direction 3）可開啟 END 確認；四個原始
關閉畫面都完成後才顯示確認提示，Enter／Space 的 YES 才呼叫既有 `endTurn →
beginEnemyPhase → aiStep → finishTurn`，最後返回 `PLAYER PHASE`。Escape／Backspace
只取消且不改回合。其餘三個 `0x16f55` cell 的 owner 仍未知並失敗即關閉；目前確認
提示沿用重製端文字層，未接原版 indexed renderer，因此只提升為 `RUNTIME-E1`，
不宣稱重製端畫面 E2。

2026-08-21 靜態證據勘誤：上述 direction 3 不再只是 E2 輸入旁證。合法 IDA Pro
9.4 與 Docker Capstone 直接證實 `0x16F55` 在 `[0x53C57]==3` 時載入
`FDTXT_000[0x1A3]`，`0x19953` 成功且 choice 0 後載入 `[0x1A4]`，再呼叫
`delay(0xC8)` 與 `0x1A30B`。重製端因此改用兩段原文，並以60 Hz十二幀近似
200 ms 後才發布 `ENEMY PHASE`。同批也固定 command 13–16 的 indexed 演出 owner：
`0x21AD9/0x21B99/0x2211C/0x22153→0x21B18`；當時只為 command 13 加入玩家
cursor→MP／HP→action→range reset 的正式回歸，未猜接其畫格、調色盤或音效。
位址、雜湊、工具版本與限制見
[`fd2_end_turn_command13_owner_ida.txt`](../data/ida/fd2_end_turn_command13_owner_ida.txt)。

2026-08-22 共用 owner 勘誤：IDA Pro 9.4 直接指令固定 `sub_117E7` 由 main
`0x25DCE` 呼叫；玩家確認後先在 `0x118B3` 呼叫 `sub_12C0D`，回傳 `-1` 才在
`0x118C1` 進 `sub_16F55`，非負 index 則走單位分支。因此空游標四格系統面板
不是 chapter0 CONTINUE 專屬。正式 battle 的實作契約如下：

1. `sel==nil` 且目前格沒有 runtime unit 時，只有完整原始 FDOTHER #2 四格可供
   呈現才開啟面板；缺資產不建立不可見的互動熱區。
2. 面板沿用 `sub_16F55` 的 `[7,5,6,4]／[0,0,0,0]` raw tables、游標錨點與
   四幀 opening／closing；其餘三格仍不可由圖示猜 owner。
3. direction3／END 沿用已閉合的兩段 FDTXT、取消零修改與十二個60 Hz幀近似；
   只有延遲結束才發布敵方回合。
4. chapter0 CONTINUE 的一次性 opening-confirm（歷史擷取限制）只證明該存檔第一個 Return；
   面板本身改由共用 `nativeSystemCursorOverlay` 狀態承接。這是 `RUNTIME-E1`，
   本段當時尚未提升確認框畫面、DOS tick 或各章一般玩家路徑為 E2；問句畫面的
   後續同狀態比較與仍存限制，以緊接的 indexed renderer 小節為準。

主證據見
[`fd2_117e7_empty_cursor_system_overlay_ida.txt`](../data/ida/fd2_117e7_empty_cursor_system_overlay_ida.txt)。

#### END 確認框 indexed renderer（2026-08-22；RUNTIME-E1）

未修改原版 E2 與 IDA caller-specific 參數已把前述「確認提示沿用重製端文字層」
推翻。`0x16F55` 的 END 分支必須以一個全有或全無的播放器保存：目前320×200
indexed map source、FDOTHER #5 對話框格、DATO #75 frame0、FDTXT_000／字型、
FDOTHER #2 choices與目前 palette。正式執行期已依此契約接通；任何來源缺失時不得
顯示現代文字代用品，也不得關閉命令框或提交回合。

1. `0x1956B(0x4B)` 先從 source 發布六個對話框展開畫面；問句
   FDTXT `0x1A3` 使用 `(99,127)`、foreground `0xCD`、background `0x4C` 與
   19-pixel line step；緊接的`0x16559(0)`再寫一次DATO #75 frame0，使頭像擁有
   所有重疊像素。
2. `0x19953` 再發布四個選項展開畫面；stable choices沿用 cells 48/49與51/52、
   Left／Right選0／1且不環繞、BIOS低字delta>=2才前進pulse。每幀都由Draw
   acknowledgement推進。
3. Enter／Space在choice0接受；choice1或Escape／Backspace取消。兩條路徑都先
   跑`0x197E5`四個選項收合畫面。
4. 接受在`(99,146)`繪FDTXT `0x1A4`，取消同址繪`0x19C`。未修改原版一般玩家
   密集擷取證實`0x15F84`直接寫VGA期間的逐glyph中間內容可見；因此choice四幀
   收合後，每個普通glyph發布一個indexed frame，`FFFE`只換行。完整句發布後才
   等待十二個60 Hz remake frames近似原版`0xC8` ms，再依`0x196CB`發布五個
   dialogue收合畫面並復原source；不得先瞬間畫完整句再空等。
5. 只有接受分支在完整收合與source restore後進既有`endTurn`；取消分支保持
   turn、單位、roster與campaign零修改。DOS tick精確時序與音訊owner仍不外推。
6. question／accepted／canceled 為三份不可變且互不別名的320×200 frame；回覆
   預先合成不得污染問句或dialogue。一般X11正常玩家擷取已把三段文字疊印確認為
   真實重製缺陷，因此測試必須同時驗證像素內容與底層slice不共用。
7. DATO #75 的`0x9017`是`0x4E8E1`每列由右往左寫的最右端，不是左上角；
   80像素寬frame實際佔`0x9017-79..0x9017`並水平反轉。原版正常玩家擷取與
   `0x4E8E1`直接指令共同推翻舊左到右blit，故此修正必須落在共用DATO renderer。

位址、兩條分支原文、原版E2畫面雜湊與重開條件見
[`fd2_end_turn_confirmation_ui_ida.txt`](../data/ida/fd2_end_turn_confirmation_ui_ida.txt)。

同一份合法 `FD2.SAV` 的未修改原版一般玩家擷取與重製正式鍵盤路徑已完成
問句穩定畫面比較：肖像與問句子區域差異為0，整幀仍有1692個差異像素，集中於
YES脈動及戰場單位／游標動畫相位。因此原版一側列`PLAYER-E2`、重製一側仍列
決定性`RUNTIME-E1`，不宣稱全幀逐像素一致。畫面、雜湊、輸入時間線與限制見
[`native-end-turn-confirmation-original-vs-remake-e1.json`](../data/ui-traces/native-end-turn-confirmation-original-vs-remake-e1.json)。

接受與取消回覆另已以相同合法存檔、普通鍵盤事件及正式 campaign 路徑完成動態
配對：原版與重製都可見字數逐步增加，接受在完整句與等待後進敵方回合，取消則
回到玩家戰場。這閉合逐字形發布的內容順序與正常輸入可達性，但未鎖定相同動畫
相位、逐毫秒時序或音訊，故重製仍是 `RUNTIME-E1`。六狀態接觸表、雜湊與限制見
[`native-end-turn-response-progressive-original-vs-remake-e1.json`](../data/ui-traces/native-end-turn-response-progressive-original-vs-remake-e1.json)。

2026-08-21 後續閉合：`0x21EB1` 的 caller-specific 排程現已由 IDA／Capstone
固定為 FDOTHER #3 LUT 9→1九張擴張、200 ms、3→9七張收束、`0x11CAC(0)`
與200 ms尾停；中心來自鏡頭相對可見游標，半徑由四個 wrapper 的
`(1,2)/(2,4)/(8,4)/(6,6)` 決定。重製端以
`BuildNativeCommandHealPresentationSchedule` 配合既有嚴格 `0x22046`
compositor，在玩家 command 13–16 狀態變更前一次預先驗證全部 16 張。缺 baseline、
LUT、palette 或 raw view 時交易不發生；原版每張 5 ms 在 60 Hz 更新迴圈中採每張
至少一幀的順序近似。敵方 mode 11 不套玩家 confirmed-cursor gate，而是依既有
`0x15311` 證據在移動後重建 raw target array；後段數字佇列與 E2 仍失敗即關閉。
證據見
[`fd2_command13_21eb1_presentation_ida.txt`](../data/ida/fd2_command13_21eb1_presentation_ida.txt)。

#### command 13–16 後段演出規格（實作前契約）

本節是 [`fd2_command_numeric_tail_ida.txt`](../data/ida/fd2_command_numeric_tail_ida.txt)
的重製端消費規格；它不新增原版語意名稱。實作必須以一份具型別且不可變的
`NativeCommandHealTailSchedule`（實際 Go 名稱可等價調整）保存以下資料，禁止將
表格與時序常數分散寫入畫面控制器：

- command 13–16 共用 FDOTHER #6 起始 descriptor `0x39`、7 張連續畫格、第一張
  sample index `12`／loop `1`；每張先恢復完整 indexed baseline，再對所有可見的
  final target 合成同一張 descriptor。
- snapshot 切換段使用 sample index `1`／loop `1`、raw compositor 引數 `0xC0`，
  執行5組「原始 snapshot／重畫 target mask」切換，結尾保留原始 snapshot。
  重畫端依 `fdicon.Sprite.Mask`（不是 `Pixels!=0`）把24×24 source write spans填成
  `0xC0`，cycle3改用2，並寫在 target cell上方6列。`0xC0` 只以 raw 值傳遞；
  沒有原版畫面證據前不得命名其顏色或混合模式。
- 數值 writer 固定每個可見 target 四欄、水平 position code `2,7,12,17`、
  descriptor bias `0x69`，並沿用 `AppendNativePresentationDigits` 的右對齊契約。
- 數值 reader 固定22張 raw frame，垂直表為
  `15,15,15,15,7,3,1,0,0,1,3,7,15,15,11,9,8,8,9,11,15,15,15,15,15`；
  第 `q` 欄在第 `f` 張讀 `table[f+(q mod 4)]-3`，glyph 來自 FDOTHER #5。
  destination 保留原式
  `work+0x8088+24*(x-cameraX)+10944*(y-cameraY)+positionCode+
  456*(vertical-3)`，不得用重新估算的文字 baseline 取代。

正式順序固定為：既有 `0x21EB1` 16張前段 → FDOTHER #6七張 → 五組
snapshot→mask切換與結尾 snapshot → MP／HP transaction → 由每個 target 的實際 restore 回傳值
建立數值 queue → 完整 steady redraw → 22張數值演出 → 尾停 → action cleanup／
敵方 AI continuation。數字段 baseline 必須由 transaction後狀態重畫；不可沿用
`0x1C2DA` 的 mask work buffer或 transaction前的 HUD snapshot。
玩家與敵方 mode 11 共用這個視覺工作，但 target array 的 owner 保持分離：玩家只
使用已確認的 cursor target；敵方只使用 `0x15311` 既有 raw selector 重建結果，演出
期間不得重新規劃或改套玩家 gate。

資源與狀態發布採原子預檢：在任何 MP／HP mutation 前，必須一次確認完整 indexed
baseline、palette、FDOTHER #3前段 LUT、FDOTHER #6 descriptors `0x39..0x3F`、
FDOTHER #5 digits `0x69..0x72`、全部可見 target 座標及數值版面都可解碼。任一缺失
即失敗即關閉，不播放半套演出、不扣 MP、不改 HP，也不執行 action cleanup／AI
continuation。預檢後若畫面工作仍發生不可恢復錯誤，必須保存 `loadErr` 並停止後續
continuation；不得把已改變的狀態偽裝成成功完成。演出期間維持既有禁止存檔邊界。

時序只保存可觀察順序，不宣稱逐毫秒一致：原版7張前段的每張1 tick，以及數值段
每張2 ms，在60 Hz更新迴圈中都至少占一個可見 update；原版兩個200 ms停頓及數值
尾端500 ms統一以 `nativeDelayTicks` 換算。若未來 renderer 支援更高頻率，須另以
原版同狀態擷取驗證後才能提高時間忠實度。

實作驗收至少包含：typed schedule 的原始常數回歸；任一 #3／#5／#6 資源缺失時
玩家與敵方都零 mutation；玩家四個 command 與敵方 mode 11 的狀態邊界；AI 演出
期間不重新規劃；每 target 四欄、相位索引與右對齊；22張後回復 baseline並完成
500 ms尾停；存檔仍拒絕演出中狀態。這批只可提升為 `RUNTIME-E1`，未修改原版與
重製端同狀態逐幀／逐音訊比較完成前，`PLAYER-E2` 維持未完成。

### 2026-08-11：mode 2 `aiStep` 遊戲層消費端 E1

重製端新增兩個決定性回歸夾具：完整原始來源證據（raw provenance）的 mode 2 物理計畫
會由 `NextAIPlan` 進入 `aiStep`，實際消費移動路徑、FIGANI 攻擊演出擁有者（owner）
並完成回合；缺少移動成本資料列（movement-cost rows）時則在執行前停止，單位維持未行動。這只證明重製端的資料
契約與遊戲層 owner 已接通，不能替代未修改原版的同狀態 E2，也不為目標選擇、命令／
法術／道具效果或其他 AI mode 建立語意。一般玩家驗收仍要求固定 raw roster、鏡頭、
游標與 tick 的原版／重製逐幀比較，並保留戰後城鎮／商店／整備／存檔節點。

本輪也以該截圖快進器產生 [`native-battle-ch01-remake-e1.png`](../figures/native-battle-ch01-remake-e1.png)。
這張圖只作重製端 E1 執行期展示，完整環境、原版資產唯讀掛載與雜湊見
[`native-battle-ch01-remake-e1.json`](../data/ui-traces/native-battle-ch01-remake-e1.json)；
它不取代未修改原版一般玩家 E2 或同狀態逐幀比較。

## 2026-08-11：CONTINUE 戰場交接發布契約已補齊（E1）

本輪把已經過型別化驗證的 CONTINUE 載入結果接到重製端戰場控制器的
「發布邊界」，但沒有把標題流程尚未提供的值猜成完成：

- `MaterializeNativeContinueInteractiveBoundary` 只在欄位控制（field control）、
  執行期單位（runtime units）、待處理群組（pending groups）、地圖計時（map timing）、
  視圖（view）、HUD 與開場選擇器（selector）都成功後，將已證實的範圍模式
  （range mode）`0` 原子切換成返回控制器使用的 mode `1`。它不重播
  `Scenario.Setup`、不重建開場單位，也不修改未驗證的原始記錄（raw record）。
- `ValidateNativeContinueBattleHandoff` 檢查章節／地圖（chapter/map）、地圖尺寸、
  scenario 的 `runtime_append_groups`、保存的鏡頭／游標／可見游標
  （camera/cursor/visible cursor）、回合（round）、HUD 閘門（gates）、選擇器快取
  （selector cache）、隊伍名冊（roster）與待處理群組；任一欄缺失即失敗即關閉。
- `Game.publishNativeContinueBattle` 只接受上述通過的狀態，複製 campaign runner
  後一次發布 `Game.st`／`Game.sc`／current node，清除殘留對話、轉場、戰鬥事件與
  暫存地圖緩衝，再同步保存的鏡頭／游標。它刻意不呼叫 `resetBattle`，避免把
  CONTINUE 快照誤當成新戰鬥開場。

實際回歸 `TestNativeContinueBattlePublicationFromRealCurrentSnapshot` 讀取使用者
提供的 `FD2.SAV`（MD5 `409795ccebc2af340d5c74152c2d471c`，SHA-256
`6d14f2c22562cabca83725084f1a9d6539a1d4066da5c1debcdadb446812691f`），在 Docker
內解碼 chapter0、12 筆 current-runtime 執行期記錄，完成 map0/ch01 的型別化轉接器
（typed adapter）與 `Game` 發布；`TestMaterializeNativeContinueInteractiveBoundaryInstallsControllerMode`
及 `TestValidateNativeContinueBattleHandoffRejectsIncompleteAdapters` 也通過。
測試使用呼叫端明確提供的 `TitleTimerTick=0` 作為資料契約夾具，**不**宣稱標題
BIOS 時鐘、`0x10494/0x105ED` 重繪／延遲（redraw/delay）、逐像素或一般玩家 E2 已完成。

同日已補上正式標題呼叫端：`TitleMenuContinue` 只接受明確提供的
`FD2_NATIVE_SAVE` 與 `FD2_NATIVE_TITLE_TICK`，從可編輯戰役圖唯一解析
`scenario.chapter` 相符的 battle node，在私有 state 完成四個 adapter 後才發布；缺少
存檔、signed BIOS tick、資產或章節對映含糊時，標題保持不動並失敗即關閉。Docker／Xvfb
以 Escape×8、Down×2、Enter 走過標題續戰，產生重製端 E1 畫面
[`native-continue-current-runtime-remake-e1.png`](../figures/native-continue-current-runtime-remake-e1.png)，
條件與雜湊見
[`native-continue-current-runtime-remake-e1.json`](../data/ui-traces/native-continue-current-runtime-remake-e1.json)。

2026-08-26 收尾規格：原版 caller 需要的是當下 signed 16-bit timer seed，不是存檔
欄位。正式標題流程改由既有18.2065Hz單調時鐘近似器自啟動起持續取樣，在玩家確認
`CONTINUE`時提供目前low word；`FD2_NATIVE_TITLE_TICK`只保留為決定性測試覆寫。
這是硬體規格近似（hardware-spec approximation），不宣稱DOS BIOS逐週期相同；覆寫
格式錯誤仍失敗即關閉，正常未設定環境變數則不得再阻擋玩家載入。多章節動態待處理
群組寫入器／公式、未修改一般玩家同一 raw runtime 的重製／原版 E2、action 選取擁有者與
status/equipment panel、戰後城鎮／商店／整備／存檔全路徑，以及 mode 11、`0x13FD4`、
mode 5 的完整目標／指令／法術／道具人工智慧語意仍未解除。

## 2026-08-11：戰役 intermission 與 current-runtime 畫面配對更新

本輪完成一個可審查的戰役圖垂直切片：`battle_ch16` 勝利先進入有正式
`handler_binding` 的 `postbattle_ch16_persist`，再到 `town_ch17`；回歸實際走過武器店
返回、整備取消、再次整備確認，最後才進 `battle_ch17`。測試為
`TestCampaignFullChapter16BattlePreservesTownShopPreparationBoundary`，因此不能把
戰後節點折疊成直接下一戰；這仍不是 30 章一般玩家 E2。

同一份固定雜湊 `FD2.SAV` 的原版 CONTINUE E2 與重製端普通 X11 輸入畫面已形成配對基準，
但重製端仍使用明確的 `FD2_NATIVE_TITLE_TICK=0` 夾具，故重製端側維持 E1。原版 320×200
放大至 640×400 後，畫面 AE `164`、RMSE `50.2631`；證據與限制見
[`native-continue-current-runtime-remake-e2.json`](../data/ui-traces/native-continue-current-runtime-remake-e2.json)。

`drawRing` 另已補上 native 320×200→640×400 的呈現座標縮放，並以
`TestNativeActionOverlayAnchorUsesPresentationScale` 固定驗證；這只修正指令環位置，
不代表圖示可用性、指令／法術／道具效果或敵方人工智慧語意已完成。原版敵方回合 E2
錨點仍以 [`native-enemy-turn-original-e2.json`](../data/ui-traces/native-enemy-turn-original-e2.json)
為準，重製端同狀態敵方回合 E2 尚未解除。

## 2026-08-11：可玩近似模式與忠實證據模式分流

為配合重製目標「可玩且近似」，不再把逐像素／逐音訊 E2 當成唯一完成條件；但未知
原版語意仍不得悄悄成為正式規則。重製端新增明確的 `FD2_APPROXIMATE=1`：

- 尚未有正式 handler 的 `postbattle_*` 節點只同步已物化戰場隊伍，顯示戰後整理
  提示，玩家確認後沿編輯腳本的 `next` 進入既有城鎮或整備節點；不自行建立
  JOIN、獎勵、章節值或原版分支。
- 未設定旗標時維持忠實證據模式的失敗即關閉；`TestApproximatePostbattlePreservesAuthoredIntermissionBoundary`
  以 town／preparation 兩條邊界驗證同步與戰場狀態清除。
- 當時另以三個 `campaign_full.json` 近似模式測試覆蓋第 23、24、29 戰；隨後
  24 個標準 postbattle 節點全部改為正式 binding，這批「unbound」測試已由目前的
  `TestCampaignFullPostbattleBindingsUseVerifiedRawOwner` 及各章 production-boundary
  回歸取代。舊測試名稱只保留於 Git 歷史，不再列成目前可執行證據。
- 近似模式只代表可玩的戰役銜接，不提升 E1 為 E2，也不改寫既有原版證據與推論
  等級；剩餘節點與證據以 [`91-worklist.md`](91-worklist.md) 最新稽核為準。

## 2026-08-11：mode 5 `aiStep` 遊戲層消費端 E1

重製端新增 `TestAIStepConsumesVerifiedMode5EventPlan` 與
`TestAIStepStopsMode5WithoutMovementProvenance`，把已驗證 raw event grid、
field-control row 與 movement-cost rows 的 mode 5 計畫接到 `aiStep`：單位
實際走到事件格後，原始 event state 由 `0` 寫成 `1`、地圖事件位元組清除、raw
`+0x34` 寫成 `7`，並完成該回合。缺少任一必要來源時，執行期仍停止且不標記行動。

測試以 `FD2_MUTE=1` 隔離容器沒有可播放 AIL sample 的環境差異；這不是跳過 mode 5
狀態提交，也不替事件命名成物品／法術／特殊效果。此切片只提升重製端遊戲層 owner
為 E1，尚未證明原版一般玩家目標選擇、完整敵方回合或同 raw 狀態 E2。

## 2026-08-11：mode 7 `aiStep` 遊戲層消費端 E1

重製端新增 `TestAIStepConsumesVerifiedMode7DestinationPlan` 與
`TestAIStepStopsMode7WithoutMovementProvenance`。測試只採用反組譯明示的 raw
`+0x35/+0x36` 目的地：`NextAIPlan` 產生 movement-only 路徑，`aiStep` 抵達相同落點
後才寫入 raw `+0x05=1`，並保留 `[0x51A83]` map-range 的來源標記；缺少 movement
rows 時在任何行走、攻擊、byte 寫入或回合變更前停止。

這是 `0x32975` raw writer 的重製端 E1 消費證據，不替 mode 7 命名為特定玩法，也不
證明原版目標選擇、完整敵方回合或一般玩家 E2。

## 2026-08-11：mode 3／9 `aiStep` 遊戲層消費端 E1

重製端新增 `TestAIStepConsumesVerifiedMode3AndMode9RawTargetPlans` 與
`TestAIStepStopsMode3AndMode9WithoutMovementProvenance`。兩個測試只採用 raw
`+0x08` 首筆查找與 movement rows：`NextAIPlan` 產生 movement-only 路徑並抵達
raw 目標鄰格；mode 3 提交已證實的 map-range write，mode 9 保留不寫入的分支，兩者
都不把 raw target 轉成攻擊。缺少 movement provenance 時在位置、回合與 map-range
變更前失敗即關閉。

這是 `0x12C60` lookup 的重製端 E1 消費證據，不命名目標選擇或 mode 3／9 的高階
玩法，也不證明原版一般玩家 E2。

## 2026-08-11：mode 4／10 `aiStep` 遊戲層消費端 E1

重製端新增 `TestAIStepConsumesVerifiedMode4AndMode10DestinationPlans` 與
`TestAIStepStopsMode4AndMode10WithoutMovementProvenance`。兩個測試只採用 raw
`+0x35/+0x36` 目的地，完成 movement-only 行走後提交 map-range write；不寫入
raw `+0x05`，也不建立攻擊。缺少 movement provenance 時在位置、回合或 map-range
變更前失敗即關閉；mode 4／10 的高階玩法仍未知。

## 2026-08-11：mode 0／8 `aiStep` 遊戲層消費端 E1

重製端新增 `TestAIStepConsumesVerifiedMode0NearestFallback`、
`TestAIStepStopsMode0WithoutMovementProvenance` 與
`TestAIStepConsumesVerifiedMode8Completion`。mode 0 只依 raw nearest fallback 建立
movement-only 路徑並完成回合，不寫入 map-range；mode 8 的「共同 raw 行動完成」已於2026-10-02由#72直接指令與同槽結果推翻（現況見58），改為直接返回
分支。mode 0 缺少 movement provenance 時在位置、回合或 raw 狀態變更前停止。

這些是重製端 E1 消費邊界，不替 mode 0／8 命名高階玩法；mode 1 的 blocked-coordinate
遊戲層消費端另見下節，原版一般玩家 E2 也未宣稱完成。

## 2026-08-11：mode 1 blocked-coordinate 遊戲層消費端 E1

`TestAIStepConsumesVerifiedMode1BlockedCoordinate` 與
`TestAIStepStopsMode1WithoutMovementProvenance` 已在 Docker／Xvfb 通過。測試沿用
`0x14121` 的 raw blocked-cell 來源、完整 runtime record、selector、地形／組成與
movement-cost rows：`NextAIPlan` 只接受唯一 raw 落點，`aiStep` 實際完成
movement-only 行走並結束回合，不建立攻擊、不寫入 mode 0 的 nearest fallback 或
map-range 狀態。缺少 movement／raw provenance 時，在位置、回合與 raw 狀態變更前
失敗即關閉。

這只證明 `0x14EF0→0x14121` 失敗備援的重製端 E1 消費邊界；blocked-coordinate 的
原版完整 producer／高階 mode 1 語意、一般玩家同狀態 E2 與其他 command／spell／item
路徑仍未閉合。

## 2026-08-11：`0x14EF0` command route 遊戲層消費端 E1

當時的遊戲層回歸以完整
raw command book、command mask、selector、runtime record、地形／組成、movement-cost
與 class resistance provenance 建立三格戰場；`NextAIPlan` 由 `0x14EF0` 選出
`0x15311` command route，`aiStep` 先沿 raw destination 移動，再呼叫已驗證的
command 0 數值執行器，提交 MP 扣除、目標 HP 變更與回合完成。測試只驗證 raw route
與 numeric state owner，不替 command 0 命名法術或演出，也不把 synthetic fixture
當作原版一般玩家 E2。

目前原始碼已把這個較大的測試拆成
`TestNextAIPlanUses14EF0CommandWinnerAndRetainsRawTarget` 與
`TestAIStep14EF0CommandRejectsMissingPresentationWhileStationary` 等 planner／consumer
邊界；本段原測試名稱只屬歷史，不可當成目前可執行入口。

`0x15055` 未知 item／relocation、未知 command／spell 的完整效果與 indexed 演出仍
維持失敗即關閉；缺少 command book、target 或 resistance provenance 不得退回正規化
AI。已核對的 type-5 item row 窄交易另見下節。

## 2026-08-11：`0x14EF0` type-5 item route 遊戲層消費端 E1

當時的 type-5 正向 fixture 使用
資產表中 item 192 的原始 23-byte row（row `+0x0d=5`、`+0x0e=40`、選擇／目標欄位
保持原值），並提供完整 command book、selector、runtime record、地形／組成、
movement-cost 與 `NativeTileBlitModes` provenance。`NextAIPlan` 實際選出
`0x14EF0→0x15055`，`aiStep` 完成目的地移動後交給正式 item owner：
`beginNativeTargetItem` 建立 raw 目標，`applyNativeTargetItem` 依 `0x211A4` type-5
交易回復目標 HP、消耗來源欄位並提交回合。`TestAIStepStops14EF0ItemRouteWithoutItemRows`
確認缺少 item rows 時在 HP、背包、行動旗標與回合變更前失敗即關閉。

目前可執行回歸已拆成 `TestNextAIPlanUses14EF0ItemWinnerAndRetainsRawTarget`、
`TestAIStepStops14EF0ItemRouteWithoutIndexedPresentation` 與
`TestAIStepStops14EF0ItemRouteWithoutItemRows`；原正向測試名稱只保留於 Git 歷史。

這是 2026-08-11 當時只閉合 type-5／`0x211A4` 的窄 E1 紀錄。2026-08-25 的
IDA Pro 9.4 補證已確認 `0x15055` 重建並消費完整 target list；正式 AI owner 也已改為
保存 winner 全清單並原子消費正常正分 type 5／13／20／21／24 的既有數值交易。
它仍不替 item 192 命名玩法，也不宣稱 relocation、indexed item 演出或一般玩家 E2。

## 2026-08-11：可編輯敵方／友軍 NPC 法術後備（fallback）E1

當 `NextAIPlan` 的原始 AI 路徑（route）未建立計畫且未回傳錯誤時，重製端才會從可編輯
`SpellBook` 與單位 `Spells` 建立法術計畫。已支援的治療、解除、再行動、輔助、
攻擊與狀態類法術，依可重現的目標分數、施放距離與移動路徑排序；未知、傳送或未有
明確數值語意的法術不會被猜測性接入。計畫由正式
`NextAIPlan → aiStep → CastArea` 路徑消費，完成 MP、效果、死亡獎勵與回合提交。

`TestNextAIPlanSelectsEditableHealSpellBeforePhysicalFallback`、
`TestNextAIPlanApproachesEditableAttackSpellTarget`、
`TestNextAIPlanAllyTargetsEnemyWithEditableAttackSpell` 與
`TestNextAIPlanUsesEditableInventorySpellMapping`、
`TestNextAIPlanSpellPathUsesStableCellTieBreak`、
`TestAIStepConsumesEditableHealSpellThroughProductionLoop` 與
`TestAIStepConsumesEditableAttackSpellAndMovesIntoRange` 鎖定這個正規化
（normalized）切片；`TestAIStepStopsSpellWithoutRNGBeforeMutation` 則確認缺少
決定性亂數來源時，在 MP、位置、HP 與回合變更前停止。原始 AI 路徑一旦回報
`NativeError`，仍不得回退至本後備路徑。

這是讓資料驅動戰役可實際運作的重製端 E1 行為，不是 `0x1598A` 原始評分、命令格、
特效、音效或一般玩家 E2 的證據；原始 AI 法術路徑與同狀態原版比較仍依工作清單
保持未完成。

## 2026-08-11：敵方回合多單位 loop 消費端 E1

`TestAIStepConsumesTwoVerifiedMode7ActorsBeforeFinishingTurn` 建立兩名都具完整 raw
mode-7 `+0x35/+0x36` 目的地、地形／組成與 movement-cost provenance 的敵方單位。正式
`NextAIPlan`／`aiStep` 先消費第一名 actor，提交其 `+0x05=1` 後才建立第二名 actor
的行走；第二名完成後只由共同 `finishTurn` 增加一次回合。測試同時確認第二名不會在
第一名尚未提交時提前消費，且沒有 attack／normalized fallback 介入。

`TestAIStepStopsTwoMode7ActorsWithoutMovementProvenance` 刪除 movement-cost rows，
第一名在任何行走／raw 寫入前失敗即關閉，第二名、兩者位置、行動旗標與回合均保持
不變。這只關閉重製端「多單位敵方回合 loop」的 E1 編排，不把 mode 7 raw byte 命名
成原版玩法，也不替原版多單位目標選擇、權重或同狀態 E2 增加語意。

## 2026-08-12：終局 party montage 與 raw 輸入變化的近似接線（E1）

固定雜湊 `FD2.EXE` 的合法 IDA Pro 9.4 資料庫，再由 Docker Capstone 5.0.3
交叉確認下列原始位址；完整位元組、工具版本與推論等級見
[`fd2_ch29_montage_ida.txt`](../data/ida/fd2_ch29_montage_ida.txt) 與
[`fd2_ch29_input_cleanup_ida.txt`](../data/ida/fd2_ch29_input_cleanup_ida.txt)。

- `0x2918f` 是 `test unit[+6],unit[+6]`，因此 `0x29164` 分支是零／非零，
  不是 `0/1` 枚舉。`MontageCycle` 現接受所有 nonzero raw value；真實 persistent
  party constructor 的 `+6=2` 不再被誤拒。
- portrait loop 每輪在 `0x2c946` 呼叫 `0x17aa9(1)`；該 helper 已證實比較
  `word[0x46c]` 的 wrap-aware 差值。55ms 只是 BIOS 約18.2Hz的**強推論近似**，
  不能寫成 E2 的精確時鐘。
- `0x2c950→0x10620` 的 raw word 差異若為非零，會在 `0x2c959` 把 outer counter
  寫成1、於 `0x2c961` 複製 raw word，且仍先走完當前 portrait；下一 outer loop
  改為 `j=0`。因此近似 runtime 只在 portrait loop 把「新輸入」作為這個 raw-change
  載體，完成當前角色後跳到 final loop。它沒有把任一鍵命名為原版 Enter、Space 或
  Escape。
- **現況勘誤（2026-08-25）：**最終 `ending` 與第27戰 missing ending 已不再受
  `FD2_APPROXIMATE=1` 保護；兩者分別以 chapter29／26 的來源約束合約進入同一
  前綴。抵達 `0x2c548` 時，runtime只從 persistent JOIN chronology 經現有
  LOADCH 的 deployed-order 投影取 raw
  `+6/+7/+8/+0x20`，並以原始 `FDOTHER/TAI/FIGANI/DATO/FDTXT` 建立 montage。
  缺任何 raw provenance 或素材時，不建立半張畫面，保留明確的可編輯結語回退；
  direct preview 不跨越此 gate。
- 第 29 戰 `ch29_post` 的 `0x25970→0x2bce5` 仍是一個未編譯的原始 owner；
  截圖隊伍輔助程式會拒絕其不完整的 LOADCH，而不把它偷渡成 montage 的隊伍來源。
  因此上述持續隊伍（persistent roster）是近似終局節點既有的型別化資料載體，
  不是原版第 29 戰一般玩家交接（handoff）的宣稱。

回歸 `TestMontageCycleExecutesBothNativeSideBranchesAndFinalPaletteFade`、
`TestMontageCycleInputChangeFinishesCurrentPortraitThenJumpsToFinalLoop`、
`TestNativeEndingMontageRecordsUseOnlyPersistentRawProvenance` 與
`TestSourceBoundCampaignMontageStartsFromPersistentLoadCHOrder` 以玩家原始 archive
驗證 raw nonzero、輪播跳轉、資料拒絕與戰役 admission。這是重製端 E1 垂直切片，
不是未修改一般玩家終局路徑；`0x2c194` 尾段、精確 BIOS key code、FDMUS_018／停曲
owner、raw terminal owner、戰後／城鎮 handoff 與一般玩家 E2 仍失敗即關閉。

## 2026-08-12：終局 #59 定格與可選隊伍回顧（近似 E1 勘誤）

本節是對上述「`0x2c194` tail 完全沒有 consumer」舊現況的追加勘誤，不把未還原
的 20-entry 演出升格為完整終局。固定雜湊的 IDA／Capstone 直接指令與資源形狀現在
分開記錄：`0x2c1be` 的 FDOTHER #60 與 `0x2c357` 的 #59 都是 320×200 單影格；
`0x2c220` 的 #58 是傳給 `0x2935b` 的 20-entry frame table；`0x2c234` 的 #57 是
768-byte（256×3）VGA 調色盤，先寫入 `[0x53a65]` 再交給 `0x11d40`。先前把
`0x2935b` 的來源寫成 #57 是 resource index 錯置，已在
[`fd2_ch29_post_montage_tail_ida.txt`](../data/ida/fd2_ch29_post_montage_tail_ida.txt)
追加勘誤。

`MontageTailAssets` 在 `FD2_APPROXIMATE=1`、`0x2c548` 的已 admission party montage
成功完成後，先驗證 #57/#58/#60/#59 的形狀與透明 RLE 邊界；`MontageTailPlayer`
再以 20 組 TAI／BG／FIGANI、descriptor `+6` 延遲與 #58 疊圖產生近似尾段，最後
呈現 #59 並保持終局定格。這條成功路徑不會再落入 generic ending；任一來源缺失時
在播放前失敗即關閉並保留可編輯結語回退。原始程式與近似 runtime 都在 20-entry
loop 前啟動 `FDMUS_018`，但其完整停曲、呼叫間隔與畫面同步尚未閉合，故只稱曲目與
大致階段相符，**不宣稱精確時序相同**。

外部第 30 戰片尾錄影顯示黑底金色 `THE END` 長時間停留；把 #59 對應成該畫面的
結論是**強推論／外部視覺旁證**，不是原版未修改一般玩家 E2，也不是逐像素比較。
擷取方法、時間窗、影片 URL、限制與原始位址交叉關係都記於
[`ch30-ending-youtube-visual-side-evidence.json`](../data/ui-traces/ch30-ending-youtube-visual-side-evidence.json)；
外部影片或影格沒有加入儲存庫。

為符合「終局停住讓玩家回味」的產品規則，定格是預設。Enter／空白鍵才會啟動一個
**重製延伸**：重播已 admission 的每位隊員 `MontageCycle` 最終狀態，完整一輪後再開始；
Enter／空白鍵／Esc 立即恢復 #59 定格。這些控制鍵不映射回 `0x10620` 的 BIOS word，
也不主張原版 terminal self-loop 有相同行為。

仍未解除的 gate 是 `0x28a6c(0,1)` 的精確 20-entry renderer、#60 的完整可見 owner、
palette fade／wait 的精確時序、raw `0x25970→0x2bce5` 一般玩家 campaign owner，
以及完整終局 E2。所有未解項繼續失敗即關閉，不能因 #59 定格或重製回顧功能而接成
正式戰役完成宣稱。

Docker／Xvfb 回歸 `TestMontageTailAssetsPreservePaletteFramesAndTerminalImage` 與
`TestSourceBoundCampaignMontageStartsFromPersistentLoadCHOrder` 的
`optional_party_outcome_review_loops_and_restores_terminal` 子案例，已以玩家原始 archive
確認資源形狀、終局定格、回顧重新起始與返回定格。新增的
`TestMontageTailPlayerUsesAllTwentySourceTransactionsThenHoldsFinal` 另以玩家原始
archive 驗證 20 組近似資源交易、延遲與最終 #59；不過測試以已完成的 montage state
驗證循環邊界，不能代替未修改一般玩家從第 30 戰走到終局的 E2。

## 2026-08-12：第 29／30 戰持續隊伍到結局的近似資料邊界（E1）

戰役圖原先已有 `battle_ch29 → postbattle_ch29_persist → preparation_ch30`，但只驗證
近似戰後同步與整備入口，沒有驗證該整備節點可安全存檔／讀檔。現在新增完整節點邊界
回歸：玩家勝利結果確認先停在未綁定戰後提示，確認後才清除戰場、進入
`preparation_ch30`，並以隔離的 JSON 存檔往返持續隊伍、加入順序與章節值。這仍是
重製端 E1；raw `ch28_post` 未閉合的 renderer 與原版一般玩家 E2 沒有因此升級。

另修正一個玩家可見的重製資料遺失：`battle_ch30.on_win` 原本直接進 `ending`，
`confirmBattleResult` 只移動戰役游標，而結局角色輪播只讀 `partyRoster`，不讀即將被
清除的最後戰場 `g.st`。因此第 30 戰獲得的等級、經驗與最終數值會停留在結局之外。
戰役資料現在可在「戰鬥勝利直接進 ending」的窄合約上設定
`approximate_sync_party_on_win`；只有 `FD2_APPROXIMATE=1` 才在移動游標前執行既有
`syncPartyFromBattle`，同步失敗或零筆持續隊伍身分（persistent identity）符合時，
保留原節點與勝利結果並停止。載入器拒絕把此欄位放在
非戰鬥、非勝利邊或非 ending 目標；忠實模式完全不消費它。

這個欄位只表達重製近似模式的終局資料保存需求，不命名 `0x25757`、`0x2bce5` 或
任何尚未閉合的原版 terminal handler 語意。原版 owner、精確終局輸入與一般玩家 E2
仍維持失敗即關閉。

**2026-08-21 勘誤：**上述是 2026-08-12 的過渡合約。現行欄位已改為
`ending_party_snapshot_on_win`，並由正式 `battle_ch30→ending` 在移動游標前
原子同步最後隊伍，不再以 `FD2_APPROXIMATE=1` 作為啟用條件。缺戰場或
零筆持續身分符合時仍保持勝利結果與當前節點。此變更只閉合
重製戰役的終局資料邊界，不提升原版 owner、精確 renderer／輸入與 E2。

### 終局正式畫面的證據提示隔離

來源約束、近似等級與失敗原因屬開發診斷，不是原版終局畫面的一部分。正式模式
播放角色蒙太奇、20 段尾聲及永久定格時，不得在原始 320×200 畫布上疊加
「來源約束 E1」、「完成後停留」或按鍵說明。這些提示只允許在玩家主動開啟的
除錯 HUD 中顯示；素材不足而進入可編輯結語的失敗回退仍可顯示必要說明，因為它
不是冒充原版畫面的成功路徑。驗收需鎖定正式模式無提示、除錯模式有提示，避免
研究用標籤污染第 30 戰正常玩家終局。

終局輸入必須由單一 `Game` 消費端處理，正式 `Game.Update` 與回歸不得各自改寫
內部旗標：角色蒙太奇期間的任意新按鍵只保存原版已證實的 raw-change pending，
直到 portrait boundary 消費；永久定格的 Enter／Space 才啟動重製端隊伍回顧，
回顧中的 Enter／Space／Escape 則回復同一終端影格。輸入處理不得直接推進蒙太奇
或尾聲，也不得把特定 DOS scan code 語意猜進正式路徑。

## 2026-08-25：第29戰後至第30戰的連續 E1 合約

正式回歸不得在 `preparation_ch30` 停止，也不得直接指定 `story_ch30`。它必須由
第29戰勝利確認進 raw ch28 post，同步持續隊伍，在終局整備走19人選擇與存讀檔，
再消費 ch29 pre 的 LOADCH、21句對話與七次 `0x33F78` staging，最後由正式節點
物化 `battle_ch30`。可見等待可由隔離測試快速推進，但 handler 副作用、資產驗證、
選人、存檔與節點邊界不得略過。

此回歸暴露三個原先被直接節點測試遮蔽的錯誤：LOADCH 只歸零專用視圖而未歸零
一般游標；`nativeFocusEndpoint` 把 story 可見游標與舊一般絕對游標混成不一致的
六欄狀態；LOADCH 建立的新 scene actor 未初始化已證實的原生 `+0/+1/+3/+4`
呈現載體。現行實作把六個視圖欄位視為同一 typed state、在 LOADCH 同步歸零，並
只對尚未具備原生載體的新 actor 物化 constructor 初值。任一來源或資產失敗仍整段
失敗即關閉。這是 `RUNTIME-E1`，不提升未修改原版一般玩家 `PLAYER-E2`。

### 2026-08-25：冷讀檔持續隊伍至終局的收尾規格

本切片不新增原版語意，也不重開已閉合的終局函式。它把兩個既有正式契約接成
同一條可重跑交易：`preparation_ch30` 節點存檔必須先在私有候選中驗證隊伍拓撲，
再原子還原 `party_members`、JOIN 首次出現順序、部署選擇與 roster。JOIN 順序不得
重複，每個順序 ID 都必須存在於 membership；每個已部署 ID 還必須有 roster 紀錄，
已物化 roster 也不得游離於順序／membership。尚未在本戰部署的 reserve 可保留為
chronology-only，等後續具證據的 LOADCH／JOIN constructor 物化；不得為了驗證方便
猜造 raw 紀錄。失敗時目前節點、隊伍、金錢與介面狀態均不得改變。

冷讀檔後必須走19人整備確認、正式 `story_ch30` handler 與 `LOADCH` 物化
`battle_ch30`。最終戰勝利確認要在清除戰場前，把具原始身分的最後數值同步回
同一 persistent roster；終局蒙太奇及重製端回顧必須依完整 JOIN chronology 消費
這批紀錄，而不是只沿用第30戰的暫時部署選擇。出戰者取得最終戰更新，未出戰者
保留冷讀檔時的持續狀態，確保「每位隊員的最終狀態」不會因最後整備被刪掉。
同步為零、身分不一致或任一 ending 資產 admission 失敗時保持第30戰結果與節點，
不得帶舊 roster 靜默進入 ending。驗收至少比較存檔前、冷讀檔後、最終戰部署及
montage 四個邊界的 ID／順序／raw `+7/+8` 與一筆最終數值變更。

這條連續回歸仍以敵軍全滅 fixture 縮短完整戰鬥時間，因此只提升重製端
`RUNTIME-E1` 的連續性；但第 30 戰的回合結束不得再直接呼叫戰鬥 helper。驗收必須
先由共用空游標操作面板選取 END，完整消費四幀收合、十幀確認展開、YES 回覆、
十二個 60 Hz 近似等待畫格與五幀復原，之後才進敵方回合、發布勝利結果並由正式
戰果確認進入 ending。這能防止戰役／存檔測試繞過玩家實際使用的操作生命週期，
但沒有未修改 DOSBox 同存檔、同輸入與同畫面，仍不能標成 `PLAYER-E2`。

2026-08-26 的正常介面回歸發現，舊資料把 ch30 當成非 runtime-append 靜態
scenario，因而在 `story_ch30→battle_ch30` 丟棄 LOADCH 已建立的 party→group0
selector 順序；相容 setup 又讓原始 FDFIELD 單位留在 selector cache 之外，正式
indexed map 無法 admission。現行合約改為保留 handler actors，以 immutable
`NativePositionRecord(group,x,y,rawKey)` 從 roster 原子扣除已物化列，再依
`initial_groups 0..3` 補建仍留在 roster 的 groups。若來源列仍存在，只能依上述
不可變來源鍵精確扣除；`SPAWN` 已先消耗來源列的 actor 可以沒有剩餘列。無法精確
配對的剩餘列必須保留待後續群組建構，selector 建構失敗則停止；不得以 Fig、目前
移動後座標或 renderer fallback 對齊。

### 2026-08-25：第 30 戰外部原版存檔候選驗證規格

2003 年 Player Lin 保存站的 `fd2002.zip` 標註為「正常的存檔、在最後一關」。本輪
只把它當作來源可追溯的候選 oracle，不把站方文字升格為未修改通關事實。候選 ZIP
的 SHA-256 為 `1b713af443539913919f37617c92286c634a62020d0c7e534f051f6d5101fcd5`；
內含單一 `Fd2.sav`（22987 bytes），通過原版 rolling-XOR 與 checksum，current-runtime
header 為 chapter `0x1d`、turn `0x0c`、runtime count `0x21`、persistent count
`0x1f`，四個章節槽依序為 `0x1b／0x1a／0x1d／0x1c`。候選檔只留在隔離暫存區，
不加入儲存庫。

驗收必須同時滿足：固定雜湊且未修改的 `FD2.EXE`、原始遊戲目錄唯讀複製至一次性
tmpfs、標題普通輸入 `CONTINUE`、無記憶體／章節／路由注入，以及重製端對同一原生
存檔的完整私有 preflight。2026-08-25 已由正常 `CONTINUE` 抵達原版第30戰戰場；
由於存檔是第三方分享而非本專案從頭產生，目前只列「候選 E2」，不可取代未修改完整
玩家路徑。重製端另以 `FD2_LATE_NATIVE_SAVE` 選擇性整合測試消費同一檔案；環境未
提供時必須略過，不得把候選資料或其角色數值固化進測試 fixture。

第30戰的 authored FDFIELD 有 groups 0–3 共13名敵軍與57個非場上槽，scenario 的
`initial_groups` 恰為0–3，唯一事件是 `spawn_party`；沒有 `spawn_group`、回合增援或
格子增援。候選 current-runtime 的33筆也恰為20名我方加13名敵軍。因此 CONTINUE
pending adapter 對此狀態建立已驗證的空 roster／空 pending binding。2026-08-26
勘誤：`runtime_append_groups` 在正常 pre-handler 路徑還負責原版 party→FDFIELD
constructor 順序，不能因「沒有未來增援」而關閉；ch30 現由 LOADCH 的 party＋group0
起步，再以 raw origin 去重後補 groups1–3。CONTINUE 是否有 pending group 仍依實際
schedule／field rule 判定，不再由此旗標代替。
正式 handoff 驗證 binding 結果，不再以 append 旗標代替「是否存在待處理群組」的證明。
同一私有交易還必須以原生四槽 LOAD 已採用的
`MaterializeNativePersistentPartyRecord` 轉換 current snapshot 的 persistent prefix，
依槽位保存 JOIN chronology，並只將目前 runtime 中具相同原始 identity 的我方標為
部署。重複 identity、缺 catalog provenance，或場上我方不存在於 persistent prefix
時整筆拒絕；不得發布只有戰場而沒有持續隊伍的半套 CONTINUE。

2026-08-26 的動態驗收已把原版候選延伸成同一程序的完整回合循環：乾淨沙箱中的
固定版原版只接受普通鍵盤，依序完成 `CONTINUE→END→YES→ENEMY PHASE`、敵方實際
戰鬥演出，150秒後再接受 Return 並開啟索爾狀態面板。這證明該候選狀態會把控制權
交回玩家，也取代先前分開兩次重播而不能合併的限制。證據仍只列候選 E2：第三方
存檔無完整通關來源（provenance），且本次 DOSBox 停用音訊，不能支持精確音訊裁決。
三格畫面、完整輸入與雜湊見
[`native-battle-ch30-original-candidate.json`](../data/ui-traces/native-battle-ch30-original-candidate.json)。

## 2026-08-13：玩家第21戰天空之鑰固定演出（E0／E1）

本節是對較早「`0x24336` 尚未 lower」與 handler 匯出仍有一筆真正未知的勘誤；
舊時間序列紀錄保留其發現過程，不再作為現況判定。固定雜湊 `FD2.EXE` 由合法
IDA Pro 9.4 Docker 資料庫先確認函式邊界、唯一 caller 與直接呼叫圖，再由 Docker
Capstone 覆核原始指令。完整位址、工具、雜湊、資源形狀與推論等級見
[`fd2_ch20_sky_key_sequence_ida.txt`](../data/ida/fd2_ch20_sky_key_sequence_ida.txt)。

- `ch20_post` 在 `0x242C9` 無參數呼叫 `0x24336`；該函式先以
  `0x135DD(14,8)` 同步移動鏡頭與絕對游標、保持可見游標相對座標不變，保存
  320×200 VGA 基底，再載入 `FDOTHER.DAT #34`。
- 第0至68幀之後呼叫 `0x20421(0,15,0)` 播放 `ANI.DAT #0` 的全螢幕 AFM；
  `0x20421` 不是音訊 owner。接著以 `0x11DF2` 進行兩次全域調色盤變換，最後播放
  第69至100幀。前段每幀另呼叫 `0x4DFCC`，其已證實窄角色是依程序內相位循環
  更新 DAC `0xE0..0xEF`，不是泛用的整張調色盤 API。
- `native_ch20_sky_key_sequence` 只接受來源 `0x242C9`、目標 `0x24336`、零參數的
  具型別合約。正式執行期在改動畫面前預先驗證全部101幀、ANI 96幀與調色盤；
  缺資產、幀或來源不符時停止，不發布半套演出。
- 2026-08-29 素材消費端已改為分離的FDOTHER #34完整101格bank與ANI #0；固定原檔
  只留在匯入器及逐格oracle。`0x24336`正式owner不再查找或解碼`FDOTHER.DAT`。
- map20 控制資料另固定 `16` 名部署隊伍加初始群組0的75筆前沿；第2、4、6、8回合
  依序追加群組1至4後為79、83、87、91，群組255不物化。`ch21.json` 因而使用
  `runtime_append_groups`，不再錯把80筆控制列全部當成戰鬥初始狀態。
- 完整回歸由 `campaign_full.json` 的玩家第21戰正式勝利確認開始，走過十句戰後對話、
  六素材原版怪癖配方、鑄造演出、JOIN24／23、持續隊伍同步、`town_ch22` 與
  存檔／讀檔邊界。這關閉重製端 E1 垂直切片，不等於一般玩家 E2。

2026-08-27 依新增的 `0x2415B` caller 證據，正式節點已在第一段對話前以三張
25-byte表配置slots 0..24及special slot25，並發布camera `(336,240)`；成功臂又在
FDTXT #7／#8／#9之間依序消費 ACT63／64 的4／5幀typed資料。回歸要求layout的
normalized／raw pose一致、兩段ACT實際啟動，之後才允許`0x24336`、JOIN、城鎮與
存讀檔完成。layout、ACT與`0x24336`各自在自身發布邊界驗證slot、原生presentation
與資產；缺件時停止該階段，不把局部驗證誇大為整條配方交易的單一原子預檢。

尚未解除的只剩未修改原版同狀態逐幀／音訊配對，以及`0x4DFCC`進入本函式前的
程序內第一相位。重製端只保存已證實的相對相位與順序，不宣稱DOS計時逐拍或
逐像素一致；這些證據限制不得觸發重新反組譯`0x24336`本體。

## 2026-08-21：`0x22253` indexed presenter 與 ch28 post caller 合約（E0 規格）

本節先固定執行介面，再允許修改 runtime。它沿用已閉合的共用 callee，不重解
`0x22253`：五參數 ABI 是 `(unit,newX,newY,visualX,visualY)`；可觀察排程為
11 張 FDOTHER #6 LMI intro、6 張 FDOTHER #3 contract、18／24 列 direct-VGA
bridge、10 張 FDOTHER #3 release。座標只能在第六張 contract 完成之後、bridge
開始之前寫入 runtime record `+0/+1`。

### 具型別拍與來源限制

正式 `Beat` 使用新的 `native_unit_present` payload，完整保存五參數，不沿用已被
反證的六影格 `HandlerUnitPresent` schema。可編輯數值仍須綁定 caller：

- `0x33F78` wrapper 只接受已證實的 `(slot,x,y)` immediate，先聚焦 `(x,y)`，
  再 lower 為 `(slot,x,y,x,y)`；
- raw ch28 post 的 `0x25535` 只接受原始壓棧
  `10,15,10,15,[0x53BEB]-1`，lower 為「執行當下最後一個 materialized slot」
  與 `(newX,newY,visualX,visualY)=(15,10,15,10)`；
- 其他 direct caller 必須各自補來源專屬 lowering，不得把動態最後槽位或兩組
  座標泛化成任意腳本功能。

### 原子預先驗證與發布

runtime 在改動 live state 前，必須以 private copies 完成以下預先驗證：

1. 固定版 FDOTHER #6 entries `0x72..0x7C`、FDOTHER #3 LUT0..9 與 bridge LUT
   `LUT0[1:256]+LUT1[0]` 全部存在且形狀正確；
2. native work/VGA、地形、unit、foreground、selector cache、camera、visible cursor、
   raw `+0/+1/+3/+4` presentation provenance 與目標 slot 完整；
3. 先用 mutation 前 state 建 terrain-only snapshot、11 張 intro、共享
   terrain+final-LMI snapshot 及6張 contract；
4. 再 clone battle state，只在 clone 寫入 `newX/newY`，用 mutation 後 state 建
   bridge 逐列 VGA 快照與10張 release；
5. 任一 frame、row、bounds、asset 或 compositor 失敗時，不發布第一張影格，
   live unit、work、VGA、DAC、camera 與 beat index 必須完全不變。

全部預先驗證成功後才建立 presenter job。每張 full-present 與每一列 bridge 都是
獨立 draw-ack 邊界；更新迴圈不可在該影格尚未實際畫出前自行跳過。第六張
contract 已畫出後，job 原子寫入 live unit 的 native map coordinates，再發布第一列
bridge；完成 release 後才執行 continuation。若 job 啟動後遇到 renderer 錯誤，必須
回復啟動前的 unit、work 與 VGA。

DOS BIOS tick 只可映射為重製端有界呈現等待；這是 E1 時序近似，不得宣稱 DOS
時鐘逐拍一致。`0x35E5A` 的 0..63／hold／62..0 DAC pulse 是另一個 typed presenter，
不得用 RGBA fade、純 delay 或本 adapter 代替。

### 戰役接線 gate

完成 generic presenter 不自動解除 `postbattle_ch29_persist`。正式 binding 還必須
證實玩家第29戰 post 入口的 materialized slot topology、group9 append 後
`[0x53BEB]-1` 的 consumer、所有對話／pan／palette payload、持續隊伍同步、
`preparation_ch30` 存讀檔，以及一般玩家戰果確認路徑。缺任一項時保持失敗即關閉；
不得用目前的近似戰後 fallback 或 direct-entry 測試冒充忠實模式 E1／E2。

### 2026-08-21 實作狀態

`native_unit_present` 現只接受來源 `0x25535` 的動態最後槽位 ABI，預先產生
11＋6＋18/24＋10個 work/VGA 快照；第17張 full-present 畫出後才提交座標。
決定性回歸覆蓋51-frame分支、mutation boundary、缺 FDOTHER #6 零修改與執行期
rollback。`native_palette_pulse` 另以 immutable baseline 執行127次 DAC 寫入，
保留第64步400 ms hold與最後 baseline restore。兩者是窄 `RUNTIME-E1`，不解除本節
戰役 topology／binding／E2 gate。**2026-08-25 後續勘誤**：`0x33F78`
story/focus wrapper 已接窄 `RUNTIME-E1`；缺任何 story runtime、原生視圖、selector、
LUT、palette 或 presenter 資產時，該次演出仍在 focus 前失敗即關閉。這不提升一般
玩家 E2，也不把其他 caller 視為自動完成。

## 2026-08-21 玩家第29戰 map28 runtime 拓撲契約

正式證據見
[`fd2_map28_runtime_topology_ida.txt`](../data/ida/fd2_map28_runtime_topology_ida.txt)。
固定版 `FD2.EXE` 的 `0x1088D→0x10B4E(0)` 與 raw ch28 pre-handler
`0x33DBA→0x35822(group8,9,19)` 共同固定一般戰鬥入口：20 筆持續隊伍先建立，
再追加 group8 的 56 筆，故 handler 到 battle 的基準 frontier 是 76；它不是把
FDFIELD 的 76 筆來源列全部正規化成 runtime。scenario 必須採
`runtime_append_groups`，正式 handoff 要保留既有 20＋group8 陣列，且不重播
`on_battle_start`。

map28 的 event75 只在已證實的 identity-9 branch 啟動 live row：它令 event74
從 group4 開始，依序逐回追加 groups4、5、6、7；event76 的 progress 到 4 時才
追加三筆 group1，並把其 base 留給 event79。event79 只消費該三筆，不追加群組。
raw ch28 post 最後由 `0x25505` 追加一筆 group9，再以 `[runtime_count]-1` 呈現。
2026-10-17以原始group8 unit17 death=[2,72,0]與既有死亡派送器證實groups2／3
的正常producer為event72／35BF2，各追加3筆；舊無producer斷言撤回，已由原版r7正常死亡與完整Game驗證。event82沒有已證實的live-row producer，仍不得猜測物化。
來源及READY規格見[第29章主契約](../data/ida/fd2_ch29_flow_20261017.json)。

資料與 runtime 必須以原子方式保存上述 live-row mutation、context bytes 與群組
追加順序；任何缺 typed row、context record、來源群組或唯一 consumer 的情況均
失敗即關閉。完整 raw field view 只有在具 CONTINUE provenance 時才要求並雙寫，
不得因新戰鬥沒有該 raw view 就捏造來源。

### 2026-08-21 event75→74 實作狀態

- `DATA-READY`：`ch29.json` 已保存 event75 的 selector1、record `+6` gate、
  record `+8 == 9`、FDTXT_029 indices 0／1、event-state writes，以及 event74／76
  live-row activations；event74 另保存 state index16 的 dynamic group 4..7 與
  `0x35822(group,10,29)` 演出參數。
- `RUNTIME-E1`：成功動作共同提交點會啟動 event75；五句 index1 對話完成後才
  原子提交 state 與 live rows。event74 每次先私下 materialize 一個 group、建立
  鏡頭／白閃快照，發布後才將 state 加一及（group 4..6）重排下一回合；group7
  不再重排。缺 raw `+6/+8`、dormant row identity、來源 group 或 compositor 時
  維持零修改。
- 新戰鬥使用雜湊綁定的 typed turn rows；若 CONTINUE 邊界另提供完整 raw field
  view，則提交時必須先核對並同步該 view。兩者不可互相冒充 provenance。

### 2026-08-21 event76 實作狀態

- `DATA-READY`／`RUNTIME-E1`：event76 現由 raw-camp2 phase owner 在 round
  increment 後、玩家輸入前 dispatch。state17<4 的 repeat branch 原子設定slot1
  raw `+5` bit7、state increment與row1下一回合；state17==4則在index2對話後
  私下建構group1三筆、寫state21 base並啟動event79 row。
- final呈現沿用已閉合的 `0x35E5A` indexed presenter，順序固定為六次pulse、
  前兩次後各400ms，以及indices3、4、5、6對話；全部結束才回到player phase。
  測試將核心state preflight與indexed admission分開，不能用無原版資產的直接
  fixture冒充正式畫面已驗收。

### 2026-08-21 event79 實作狀態

event79 已達 `DATA-READY`／`RUNTIME-E1`：raw-camp0 owner使用同一個process-wide
`nativeRNGState`，只前進一次後選state21 base下兩個循環相鄰group1 slots，原子
設定raw `+5` bit7並把row2排到下一round。`0xFFFF` seed回歸鎖住第二目標不得先
發生16-bit overflow；缺第三筆provenance時RNG、row與units均保持不變。

本段撰寫時，正式 ch28 post binding、隊伍同步與 `preparation_ch30` 存讀檔尚未
完成，當時 `postbattle_ch29_persist` 仍是 `BLOCKED`；後續條目已取代這個歷史狀態。

### 2026-08-21 ch28 post raw 前置規格

合法 IDA Pro 9.4 補證已固定 `0x254C0→0x35BBA` 的 start slot20、
`0x254C8..0x254D8` 的 slot20 raw `+7/+8=0x7E`，以及 `0x35BBA` 清除
slots20..tail 的 raw word `+0x40` 後必定進入 `0x1DB65`。typed raw transaction
必須要求每筆 `+0/+1/+3/+5/+0x40` provenance並零修改失敗；一般戰役可使用
constructor 已物化的 typed view，`CONTINUE` 若帶完整 `0x50` projection則還要
逐欄一致。partial raw projection一律拒絕。可接受的 pre-post
frontier只允許已證實 producer形成的 `76/78/80/82/84/87`，不得退回固定slot93。
`0x1DB65` 的13＋6＋6呈現控制流已閉合；啟動載入與 consumer 證據亦已確認
`[0x53A81]` 是 `FDOTHER.DAT #5` LMI1 bank、疊圖 entries 為 `0x44..0x4F`，
而 `0x25A96([0x53EEC],3,1)` 從 `FDOTHER.DAT #31` UI SFX pool 播放 raw
sample index 3。typed presenter 必須保留這些 archive／index／argument 與每次
present 邊界；不得用未證實名稱取代。entries 的高階圖像身分、sample 3 的玩家
語意及同狀態像素／聽覺 E2 仍未閉合，因此本規格不授權 generic redraw，也不
自行解除正式戰後 binding。

## 2026-08-21 終局 20 段非零 renderer E1 契約

主證據為
[`fd2_ch29_tail_nonzero_renderer_ida.txt`](../data/ida/fd2_ch29_tail_nonzero_renderer_ida.txt)。
`0x2C2A6` 的20次呼叫已證實 `[0x540FF]` 全為非零，因此正式重製端不得再走
`0x28A6C` 的一般戰鬥結果、HP／狀態面板或 mutation 分支。每段的 typed input
固定為兩筆 loader record value copy、兩組直接 table `+6/+7` 覆寫、table2
`global_540ff`、TAI／BG與四組 FIGANI；全部20段須在發布第一幀前一次驗證。

每段呈現順序必須保留：

1. `0x29164` 的九段 `8..0` indexed 滑入與 `6*stage` palette；
2. record0 auxiliary＋record1 base 的第一個 `0x2939D`；
3. `[0x540FF]=1` 後 record1 auxiliary＋record0 base 的第二個 `0x2939D`；
4. caller-owned 20-tick等待、FDOTHER #58同 index overlay、78-tick等待與清畫面；
5. 20段後呈現 FDOTHER #59並永久停留，不進 town、save或下一章。

`0x2939D` 需依 FIGANI raw `+4/+5/+6/+7` 保留有效 frame、音效 marker、inner
present count與 z-order；animation header byte1 所屬的十段左右滑入亦不可省略。
目前 sound owner globals沒有已證實 writer，故 E1 renderer只保存 marker並不猜
sample。原版 1 tick 由重製端採既有約55 ms近似，不宣稱 DOS BIOS逐毫秒一致。

`0x1088D(0x1E)` baseline穿過 `0x2C405` 間接 helper後仍保持完整 records不變，
目前只有「函式內沒有直接 record store」的強推論，沒有動態 watchpoint。因此
正式 E1可以在使用者已允許近似的產品界線下消費該 baseline，但 UI／文件必須
標明來源約束 E1；不得提升為位元 exact、逐像素 parity或 `PLAYER-E2`。缺
persistent raw record、FDFIELD／FDICON／item table、任一20段資源或 baseline
一致性時，必須在第一幀前失敗即關閉且不得發布部分結局。

### 現行產品接線狀態

- `campaign_full.json` 的 `battle_ch30` 會先以 `ending_party_snapshot_on_win`
  同步最後戰場，再進入 `source_bound_e1_terminal_hold`。
- runtime 已會播放前綴、`0x2C548` 角色蒙太奇、現有的20段原資源
  視覺橋接，最後停在 FDOTHER #59。這是來源約束 E1，不再需要
  `FD2_APPROXIMATE=1`。
- 2026-08-22 direct operand 更正 FIGANI header：byte0為總幀數、byte1為前段
  旗標、byte2為前段幀數；不得把byte0／1當`u16 frame_count`。終局20段
  實際選到的80個 FIGANI 全部 byte1=0、byte2=byte0，故本批不進
  `0x29C90`／`0x29DED` 前段滑入；非本批的 byte1非零資源不可偷渡。
- 尾段 adapter 必須逐 raw `+6` inner present 執行，每次等待1 tick
  並推進配對 base scheduler；raw `+7 bit0` 決定 auxiliary／base 前後層。
  `+4!=0` 將位移相位重置為5，依 raw tables `0x5255F`／`0x52577`
  消費5→0；第二次配對在最後一個 `+4!=0` frame 完成後結束。
  effect 首次 inner present 對 base 使用 `0x4E63D(...,33)`：只將 RLE
  不透明像素覆寫為 palette index33，透明 span 仍保留背景。
  `+5` 只保存 raw marker，在 sound owner globals 未閉合前不播放猜測樣本。
- 兩次配對固定為 record0 auxiliary＋record1 base，然後 record1
  auxiliary＋record0 base；不得畫出被動畫者自己的 base。重製可以320×200
  indexed surface 呈現這個已證實配對，但仍不宣稱 DOS 逐像素／音訊 E2。

### 晚期冷讀檔到終局定格的連續驗收

此驗收只使用上述已閉合的資料與 runtime owner，不重開新的 EXE 語意。
起點必須是全新 `Game` 冷讀 `preparation_ch30`，並保留完整
`partyJoinOrder`、`partyRoster` 與 raw `+6/+7/+8/+0x20` provenance。其後必須
依序經過19人選取、`story_ch30`、`battle_ch30`、END／YES、勝利確認、
兩個終局對話門、`0x2C548` 角色蒙太奇與20段尾段，最後到 FDOTHER #59
永久定格。測試不得在終局入口重建另一份名冊，或以獨立終局 fixture
取代冷讀後的持續隊伍。

蒙太奇與尾段的測試推進必須有固定上限。為節省回歸時間，可使用已證實的
原版「輸入改變後在目前角色結束時跳至最後一輪」契約，但仍須證明蒙太奇
開始時的 `Units` 數量與冷讀 `partyJoinOrder` 相同、尾段真正抵達定格、
定格在時間推進後不變，以及選用隊伍結果回顧進入後能回到同一定格。
任一原始資產、raw provenance、蒙太奇或尾段深層預檢失敗時，整條驗收必須
失敗即關閉，不得把編輯後備結語當成原生終局完成。這關閉的是重製
`RUNTIME-E1` 從存檔到定格的狀態連續性；未修改原版的精確輸入／音訊 E2
仍另行分級，不得由此測試提升。

### 教會四項服務的正式輸入驗收

原版主證據仍為已閉合的 `0x2D7BD` 左右循環與 `0x3072F` 四分派：raw index 0
進 `0x2FFA5` 狀態／指令面板、1 進共用 `0x2F8EA` 物品轉移、2 進
`0x30DC3` 復活、3 進 `0x31385` 轉職。這個切片不重解四個 callee，只把既有
鍵盤分派抽成單一具型別 consumer，讓正式 Ebiten 鍵盤與決定性回歸共用。

consumer 只在 `churchMode == "menu"` 且沒有未完成的原生 UI job 時接受輸入。
左右移動必須沿既有四項循環並重設脈動；Escape 必須先播放四段關框再離開；
Enter 必須保存目前 selection，先播放四段關框與 source restore，最後才初始化
對應服務的 typed roster／文字索引／開框 owner。任何來源畫面或深層服務資產
失敗時沿既有失敗即關閉路徑返回教會選單，不可先發布交易。驗收至少由同一
consumer 逐項證明四個 raw index 抵達各自模式；這只提升正常重製輸入
`RUNTIME-E1`，不替代教會 caller 的未修改原版同狀態 E2。

raw index 0 的後續也必須共用具型別 consumer：兩欄名冊沿既有
`AdvanceNativeTwoColumnSelection`／`NativeTwoColumnWindow` 移動；確認後先完成五段
名冊關框與 source restore，才以所選 persistent ID 預建 `0x17AED` 狀態及指令面板。
狀態面板的第一次確認若有 command mask，必須走十四段 status→command transition；
第二次確認才走十二段關框、source restore並返回同一名冊。Escape／Backspace 依
目前面板採相同關閉規則。任一 panel provenance 缺失時不得發布半成品，必須返回
名冊並保留明示錯誤。

raw index 1 的共用 `0x2F8EA` 教會 caller 也必須由單一 typed consumer 擁有
`transfer_source`、`transfer_item`、`transfer_dest` 與 `transfer_full`。游標與兩欄
window 使用同一原版 helper；每次子畫面切換都先完成既有關框／source restore。
來源取消回主選單，物品或目的取消回來源名冊。目的 raw 8-byte flags 顯示八格皆占用
時只開 FDTXT506 滿欄提示且零交易；自我轉移仍執行原版 remove→append，異角色成功
才同時發布雙方 raw inventory 與重算結果。任何 flags、compact projection 或索引失配
均原子拒絕，不得因抽出輸入 consumer 而降低既有失敗即關閉邊界。

raw index 2 的 `0x30DC3` 復活 caller 必須由單一 typed consumer 擁有候選名冊、
Yes／No、`revive_empty` 與 `revive_insufficient`。候選只接受 raw byte5 bit0 與已綁定
class fee row；確認框前先計算費用但不扣款。Yes 必須等 choice 關框後才原子扣款／
復活，再依既有 `PlanNativeChurchReviveSuccess` 播放 track 21、indexed 成功 timeline、
track 14 並重建候選名冊；不足金與 No／Escape 均不得改金錢或角色。最後一名成功
復活後進 empty feedback，再返回教會主選單。音訊只驗證既有 cue／生命週期，不追
DAC／PIT 硬體時序。

raw index 3 的 `0x31385` 轉職 caller 必須由單一 typed consumer 擁有 class list 與
class_confirm。名冊只接受 `ClassChangeCandidates`，確認前以 editable table 的
`NativeClassChangeTarget` 固定唯一 target；缺 target 時留在名冊且零修改。Yes 必須
等 confirmation 關框／restore 後才呼叫 `applyChurchClassChange(0)`，成功才一次發布
portrait、class、selector、成長、裝備重算與 inventory 消耗，再重建候選名冊；No／
Escape 與缺 growth row 均保持 persistent roster 不變。既有 JSON 冷讀檔回歸仍負責
證明轉職結果跨 town 邊界保存，typed input 測試不可用直接設定 `class_confirm` 取代。

## 2026-08-22 空游標系統設定選單 E1 契約

主證據為
[`fd2_system_overlay_options_ida.txt`](../data/ida/fd2_system_overlay_options_ida.txt)。
固定雜湊 `FD2.EXE` 的 `0x16F55` outer selector 只有 index 2 呼叫
`0x1728C`；index 0 的巢狀存讀檔／離場與 index 1 的全軍行軍是不同交易，
不得由本段順便猜測接入。

`0x1728C` 的四個原始 byte 與畫面 cell 契約如下：

| selector | 原始欄位 | 值域 | cell（開／關） | 已證實消費端 |
|---|---|---|---|---|
| 0 | `0x51E61` | `0/1` | `54/57` | `0x25977` 音樂音量 gate |
| 1 | `0x51E62` | `0/1` | `60/63` | `0x25A96`、`0x25B45` PCM gate |
| 2 | `0x53AF9` | `0/1` | `66/69` | 敵方演出路線 gate：只影響敵方物理與敵方指令 ID 0..9，玩家不讀；見「2026-12-07 系統設定 0x53AF9 的讀取端」 |
| 3 | `0x51AAB` | `0/1` | `72/75` | `0x1ACF3` 原生狀態列 gate |

typed state 必須在發布第一幀前驗證四值皆為 `0/1`，並要求
`FDOTHER #2` 至少具有76個可解碼 cell。方向鍵只改 selector。原版 Enter 先在
`0x1734A` 收環四幀，切換欄位後 `jmp 0x172C4` 重建 cell，再由 `0x17324` 重開；
Escape 收環後經 `0x17285` 讓 `0x16F55` 回傳 0，`0x117E7` 的 `0x118CC` 迴圈重開
外層系統環。重製端依「2026-12-08 系統選單的 ESC 與設定切換」實作。開／關音樂
需保留所選曲目以便重新開啟，音效欄位直接控制 PCM 發布；狀態列欄位同步正式
HUD persistence。`0x53AF9!=0` 時，敵方物理走「2026-12-07 #335 敵方物理簡略演出」
的簡略鏈；敵方指令 ID 0..8 改走 `funcs_1541F` 的簡略演出（「2026-12-07 敵方指令的簡略演出」），
ID 9 的入口尚未閉合，在敵方指令分派入口失敗即關閉。玩家指令、敵方 ID>=10 與敵方道具不讀這個
byte，照常播完整演出，見「2026-12-07 系統設定 0x53AF9 的讀取端」。

原版 `FD2.SAV` metadata `+14..+17` 保存這四個 byte；重製 JSON 存檔也必須
全數持久化。舊 JSON 缺欄位時採原版初始值 `0,1,1,1`，但顯式越界值必須拒絕。
目前完成本選單只可標成 `RUNTIME-E1`；尚缺同狀態原版逐幀與聽覺驗證，不能
提升為 `PLAYER-E2`。

## 2026-08-22 空游標巢狀系統選單前置規格

主證據為
[`fd2_nested_system_menu_ida.txt`](../data/ida/fd2_nested_system_menu_ida.txt)。
外層 selector0 必須先驗證 nested cells `36、39/41、42/44、45`，完成外層四次
closing present後才開巢狀面板。第二表 index1 由 runtime raw `+5` bit組合的
直接 writer 決定，index2 由 `FD2.SAV` 是否不存在決定；cell變體本身不再被泛化
命名成啟用／停用語意。缺raw provenance時不可猜值。巢狀Escape經四次closing
後在 `0x19EE6` 重繪，`0x19EF3` 回傳 0，`0x117E7` 的 `0x118CC` 迴圈重開外層系統環，
不得觸發任何交易；重製端依「2026-12-08 系統選單的 ESC 與設定切換」實作。

selector0的`0x1B1E7`須一次預建320×200 indexed baseline、資訊畫面、12張展開與
12張收合；資訊畫面消費archive entries `0x85..0x88`、FDTXT、章節、round、
currency及三camp的typed count。等待輸入期間只推進已證實的animation clock與
DAC 224..239 pulse。任一資源或count provenance缺失時，巢狀面板不得先收掉。

selector1原版保存完整current-runtime，selector2以`0x10010`完整還原，selector3
回傳`-1`。現有JSON battle-node restart與原版current-runtime snapshot不是同一
交易，因此本段只授權nested selector與selector0資訊畫面，不授權把selector1／2
接到語意不同的save helper。selector3目的地後續已由本頁「巢狀離場規格」閉合；
本段當時的未知狀態不可再作為現況斷言。

實作現況：`NativeNestedSystemActionOverlayState`、
`ComposeNativeSystemInfoSurface`、`NativeSystemInfoCampCounts` 與
`NativeSystemInfoTransitionFrames` 已接到正式空游標鍵盤路徑。selector0會先完整
預建四個panel、六個十進位欄位、兩行FDTXT、12張展開與12張收合，再關閉巢狀
面板；等待任意鍵期間沿用已閉合的`0x4DFCC` DAC `0xE0..0xEF`循環。缺完整
runtime raw欄位、indexed VGA／DAC、panel、字型或文字時不發布第一幀。此切片列為
`RUNTIME-E1`；尚缺原版同狀態逐幀、BIOS tick相位與輸入flush的`PLAYER-E2`。

### selector1 「保存目前戰況」寫入契約

固定雜湊 `FD2.EXE` 的 `0x19F1A..0x1A198` 直接證實：玩家選 YES 後，
原版寫入 field control `0x8A3` bytes、persistent records `0xA00` bytes、
`runtime_count * 0x50` bytes、event state `0x20` bytes 及18-byte header，再重算
checksum、套用 XOR envelope 並覆寫 `FD2.SAV`。原始位址、caller、
FDTXT `0x19A/0x19B/0x19C` 與原始檔案交易見
[`fd2_nested_system_menu_ida.txt`](../data/ida/fd2_nested_system_menu_ida.txt)。

重製端必須把這項交易分成三層：

1. `fdsave` 純函式只將已完整驗證的 `CurrentSnapshot` 覆蓋到一份
   checksum-valid plaintext 副本。它要求 runtime、persistent count 與實際陣列
   一致，保留四個 chapter slots 與其他未命名 bytes，不從正規化角色
   反推不明 ABI。
2. `Game` 只可從一份已通過 native CONTINUE handoff、且至今仍保留
   完整 raw baseline 的戰場建立快照。地圖座標、面向、動作、生存／已行動
   bits、HP／MP、能力、物品與指令等已證實欄位，必須由目前
   typed state 回填原 raw 副本；任一欄位越界、陣列順序不一致或缺少
   provenance 時失敗即關閉。runtime 數量相對 baseline 改變時也必須拒絕寫入，
   直到增援／入隊記錄的 persistent raw 投影另行閉合；不可混寫新 runtime 與舊
   persistent 區。不允許把可空的 authored battle 假裝成原生快照。
3. 檔案擁有者先讀取與解碼現存 `FD2.SAV`，私有地建立新 plaintext、
   checksum 與 envelope，寫入同目錄暫存檔並同步完成後才原子取代。
   問句、YES／NO、成功／取消文字與面板收合的每一幀均由既有 indexed
   confirmation owner 呈現；只有確認分支會碰檔案，寫入失敗不得
   顯示成功文字或收掉可重試的戰場狀態。

本契約首先關閉 selector1；selector2 還需要將現有 title CONTINUE adapter
改造成可在現行 battle controller 內原子替換的 load transaction，不與 SAVE
同批猜測接入。兩者都不得落回重製 JSON 存檔。

### selector2「讀取目前戰況」發布契約

selector2 不另造第二套解碼器。它必須重用已閉合的 `Decode`、
`InspectCurrentSnapshot`、`BuildContinueRuntimeInput` 與五個 typed handoff，差別只在
caller：標題 CONTINUE 從標題時鐘取得呈現種子；戰場內 LOAD 從目前 battle clock
取得最近已物化的 signed low word。此值只維持既有動畫 delta 邊界；DOS BIOS、PIT
與硬體計時細節依公開規格視為平台介面，不再作為 remake 反組譯阻擋。

玩家確認前，應在私有 `Game`、map、scenario 與 `battle.State` 完成檔案解碼、章節
唯一映射、field／runtime／pending groups／view／HUD／options 與 controller handoff。
問句使用 FDTXT `0x19D`，接受回覆使用 `0x19E`，取消沿用共同 `0x19C`。只有 YES
且接受回覆已呈現後才以單次發布取代目前戰場；NO、檔案不存在、checksum 錯誤、
章節資產不唯一、時鐘來源不存在或任一 typed adapter 失敗，都不得清除目前戰況。
發布後的 `nativeCurrentSavePlain` 必須換成剛讀取的 plaintext，使下一次 SAVE 仍以
同一份完整 raw baseline 工作。

current SAVE 的 persistent 同步另採 identity-keyed 交易：既有 persistent records
先由 baseline 保留未知 bytes，再以 runtime／party 中具 `+8` 原始身分與完整欄位
provenance 的角色覆蓋已證實欄位；新 JOIN 只能使用已證實 constructor 產生的完整
raw record，並填入第一個未使用 persistent slot。身分重複、順序衝突、容量超過32、
找不到 constructor raw 或 runtime 增加不是已知 JOIN／增援時，整次 SAVE 失敗即關閉。

### `sub_1A866` 狀態倒數的正式回合邊界

三個直接 caller 已由固定雜湊的 IDA／Capstone 指令共同固定：`0x1A4D1→1` 位於
`0x1D80B` unit scan 前，`0x1A55E→0` 位於 `0x1D8BA` unit scan 前，
`0x1A797→2` 則在 phase 畫面收束後設定 raw range mode 1、進入玩家輸入前。
正式執行期依此順序遞減 raw `+0x22..+0x27`；歸零時再依 `0x1B750` 重新計算
derived AP／DP／HIT／EV。整批先在私有 runtime records 與 units 完成，缺少完整
原始投影或裝備重算資料時不發布任何變更。

現行重製 AI controller 將原版 selector 1／0 的兩段 unit scan 合併成單一非玩家
排程，無法在不重寫 scheduler 的情況下保持兩段 scan 交錯。其最小充分接法是在
合併排程前以單一交易依序執行 `1→0`，回到玩家輸入前再執行 `2`；這保存各 raw
record 的倒數邊界與原始 sweep 順序，但不是兩個 unit-scan 的逐指令等價實作。
selector 仍不得改名或映射成 normalized `Camp`。到期畫面依
[`fd2_transient_expiry_presentation_ida.txt`](../data/ida/fd2_transient_expiry_presentation_ida.txt)
消費目前 320×200 indexed map、raw `+7` 的 DATO 第一幀、FDOTHER #5 對話框、
FDTXT #481..486 與 `0x9F23` 文字位置；每筆以六幀展開、五幀收合並復原來源。
整批畫面先完整預建，缺背景、DATO、字型、文字或對話格時連倒數交易也不發布；
最後一幀完成繪製才續接敵方或玩家階段。這是來源約束的 `RUNTIME-E1`，尚未證明
原版精確停留 tick、音訊或一般玩家 E2。`+0x22..+0x27` 的完整遊戲名稱／圖示仍
未知，不能用 legacy `PoisonTurns`／`Sealed` 名稱冒充原版狀態列。

物品方面，`0x20C6F` 已恢復的 type 5..24 分派均已有正式交易消費端：HP／MP、
marker 清除與套用、HIT／EV、AP／DP、基礎能力／容量、command damage 與 relocation。
此處的剩餘缺口是 indexed effect presentation、原版取消／不可用目標畫面與同狀態
逐幀／逐音訊 E2，不再把「物品 effect 尚未接」列成數值交易缺口。未知 command、
複合技中ID32／33／34／35皆已具受限class19玩家的正式indexed owner與原子交易；
尚無正式owner的其他法術仍各自失敗即關閉。

## 2026-08-22 巢狀離場規格

主證據為
[`fd2_system_exit_and_group_march_ida.txt`](../data/ida/fd2_system_exit_and_group_march_ida.txt)。
巢狀selector3必須沿用DATO #75、FDTXT `0x19F/0x1A0/0x19C`、共同YES／NO
四幀展開／收合、逐字形回覆與200 ms等待；任何資產不完整時須在巢狀四格收合前
拒絕。取消只收合對話並回戰場，不改戰鬥或戰役狀態。

接受路徑只有在問句、選擇框、接受回覆、200 ms及對話框收合都完成呈現後，才可
發布程式結束結果。重製端以`ebiten.Termination`離開主迴圈，讓既有defer／audio／
window清理接手；不得改成回標題、回城鎮、跳章或未經確認直接關閉。原版
`sub_25977(-1,1)`的精確BGM淡出仍屬音訊E2，不阻擋先以現有安全停止流程達
`RUNTIME-E1`。

實作現況：正式巢狀 selector3 已使用上述索引問句與逐字回覆，並把結束要求延後到
十二個60 Hz近似等待畫格及五個對話框收合畫格全部呈現後；只有接受分支會先停止
BGM並發布`ebiten.Termination`，取消與缺資產均保持遊戲狀態。此成果列為
`RUNTIME-E1`，不宣稱原版BGM淡出曲線、BIOS tick或逐幀相位`PLAYER-E2`。

同一證據亦閉合外層selector1的raw loop；本段當時尚未識別間接表的原始基址，
故不授權把它簡化為「逐一呼叫現有敵方AI」。後續補證與正式子集以緊接的
「外層 selector1 全軍移動規格」為準。

## 2026-08-22 外層 selector1 全軍移動規格

主證據仍為
[`fd2_system_exit_and_group_march_ida.txt`](../data/ida/fd2_system_exit_and_group_march_ida.txt)。
後續直接指令補證確認間接表基址是既有`0x51B91`，而 selector1 完全不讀
`sub_14B78`回傳值。typed planner 必須保存：runtime record原順序、
`(raw+5)&0x85==0 && raw+6==2`准入、共同目的座標、selector 1、
`sub_14B78`已閉合的mode0／mode1尋路與逐單位占位變更。

正式執行前必須在私有狀態投影預演目前可見的合格單位。每一個向左格提交後以
`NativeFieldEventIDAt(cell,1)`模擬`0x13A44→0x51A8F`；若事件非空且90-entry
handler沒有正式執行端，整批在關閉確認框前失敗，不得發布部分移動。無事件時
可依序播放移動，逐筆清raw `+3`、設raw `+5 bit7`／typed acted。

event61／event75 已各有具型別 Plan／Commit 與正式對話／演出 owner，故後續切片
可在走到事件格時暫停該筆 walk，轉交既有 owner，完成後從同一路徑下一格繼續。
這兩個 owner 的完整資產與 raw provenance 也必須在接受確認前由私有投影驗證；
不能先移動再發現 handler 不可執行。event61 會追加 group1 records，而新補證的
`0x170C6 cmp ebx,dword_53BEB` 與 `0x1100B inc dword_53BEB` 證實原版每輪重讀
動態 count；因此每筆完成後必須依目前 State 長度續規劃，不能永久消費確認時的
固定 steps。新 record 是否合格仍只由 raw gate 決定。取消、無合格單位、raw
provenance、成本列、地形、占位、事件或確認資產不完整時均不改狀態。

此切片完成後只能列`RUNTIME-E1`：原版FDTXT `0x1A1/0x1A2/0x19C`、200 ms、
逐單位路徑與無事件交易可閉合；90個全域事件效果、精確音訊／tick與一般玩家
同狀態比較仍各自保留門檻。

實作現況：正式空游標外層 selector1 已在確認框收合前建立私有逐單位 plan；
接受後依 record 順序播放路徑，完成每筆才發布座標、raw `+5 bit7`與 typed acted，
全批結束後進入共同回合收束。FDTXT、第一筆 runtime `+7` DATO肖像、取消、
200 ms與五幀對話收合均由正式鍵盤 owner 消費。任一路徑遇到尚無正式 handler 的
selector1格子事件時，在第一幀前整批拒絕。此為`RUNTIME-E1`，不是90事件全支援。

實作現況：`NativeSystemGroupMarchPlan` 會在深複製 State 上逐格模擬 event61／75；
event61 的私有 Commit 會追加 group1，使 planner 的動態 `len(Units)` 上限納入新
record，但不污染 live inventory、roster、event-state 或 turn rows。正式 walk 在
兩個事件格提交座標後暫停，由既有事件 owner 完成對話、演出及 mutation；成功
回呼再繼續該路徑與後續動態 record。事件 UI 素材也在確認框關閉前預檢。事件
owner 回報錯誤、事件綁定在預演後改變，或出現第三種 selector1 event 時，停止
整批且不得進入共同回合收束。這是既有已證實 handler 的組合，不授權新增猜測
renderer 或事件語意；正式資料目前只有 event61／75 兩筆 selector1 rule。

## 2026-08-25：第 8 號 indexed 指令排程規格

主證據為
[`fd2_command8_presentation_ida.txt`](../data/ida/fd2_command8_presentation_ida.txt)。
typed schedule 只接受 32 幀的 FDOTHER #28（raw side 非零）或 #30（raw side 零），
並固定音訊資源 #90。mode 0 建立 16 個 `-2*channel` counter；每次 mode 2／5
只在 counter 0..7 繪製 `frameBase[channel]+counter`，於遞增前 0／4 分別標記
sub1／sub2，遞增後 4 發布 raw numeric marker。前導 3 次後，單一 target 的 34 次
mode 5 必須形成 16 個 HP stage，尾段 2 次繼續推進。此 entry 不回收 counter；
在 caller／target producer 補證前，多目標輸入必須拒絕，不能猜接共用九幀過場。
資源幀數、schedule 或任何 index 不符時整批失敗即關閉；不得以技能
名稱、任意位移或相鄰 `sub_275D6` 補洞。

固定 command record #8 raw `b8 01 64 08 00 18 00` 的 effect/range byte 為0；正式
owner 只接受 `PlanNativeCommandDamage` 的單一 final target，並一次預建
common prelude、actor pulse、3＋34＋2 handler frames、16＋1 個 HP panel base、
common tail 與 #90 sub0..2。玩家確認與敵方 mode 11 都走同一 owner；MP、16 段
HP、`Acted` 與 RNG 只在對應 Draw acknowledgement 後發布，任何晚期錯誤會回復
actor／target。此為來源約束的 `RUNTIME-E1`；未修改一般玩家逐幀、音訊疊加與
同狀態敵方回合仍不是 `PLAYER-E2`。

## 2026-08-25：第 9 號玩家／敵方雙路徑規格

主證據為
[`fd2_command9_player_ai_presentation_ida.txt`](../data/ida/fd2_command9_player_ai_presentation_ida.txt)。
玩家路徑固定為 `0x1D6C8→0x214AD→0x1C4CC→0x1DF58`：#6 descriptors
87..113、raw sound selectors 14／15、單一 target、#5 digits 94..103 或 miss
116／117／118／118、22張 result。敵方 route 則由 `0x15311` 提供 target array，
走 `0x2A6BD→0x275D6`；只在 raw side0 使用完整十筆 table 的 #44，固定 #90、
11張移出、20 front、60 target、20 tail、8張移入，27個 raw marker 中前20個發布HP。

兩條視覺 owner 不得合併。敵方 planner 必須直接消費 mode11 producer 已選定的
單一 target，不可重新套玩家 `0x1CFF0` target-code geometry。正式敵方 owner
一次預建所有119張 handler frame、common actor與tail；MP、20段HP、`Acted`與RNG
只在 Draw acknowledgement 後發布，任何錯誤整筆回復。raw side非零因原版只複製
九筆效果 table 而拒絕，不讀未初始化 stack padding。敵方達 `RUNTIME-E1`；玩家
仍停在 `DATA-READY`，等 raw selector14／15 的音訊 resolver 與 map owner 接線。
### 指令20–22玩家／敵方共用尾段契約（2026-08-25）

[`fd2_command20_22_player_ai_presentation_ida.txt`](../data/ida/fd2_command20_22_player_ai_presentation_ida.txt)
已由IDA Pro 9.4主證據與Capstone覆核閉合`funcs_1541F[20..22]`。正式執行期不得再把
20／21同步clear/restore或22同步application視為完整owner：玩家須先完成`0x1D6C8`
八個palette階段，玩家與敵方其後都須執行各自`0x1C4CC→0x1C2DA→writer/skip queue→
0x1DF58`尾段；敵方不播放玩家palette。raw rows依序是20=`CC/13/4/C0`、
21=`D9/13/4/C0`、22=`AA/13/3/23`，22另於zero-based frame7重播sample3；
20／21 digit bias `0x69`，22為`0x5E`。五組mask完成後才可原子發布MP、狀態、
HP與原生RNG，22張數字段與500 ms有界尾停完成後才可發布`Acted`。任何失敗或取消
均回復整筆交易；marker高階名稱仍未知，不得猜測。

### `0x15055` 正常 AI 道具目標清單交易

`0x15055` 不只消費 winner 的第一個 target。IDA Pro 9.4 直接指令確認，它在
winner destination `[0x53C37/0x53C3B]` 依 item row `+0x10` 再呼叫
`0x14818` 或 `0x149F8`，將 helper 回傳的完整 target count 與本地 target list
一併傳給 `0x20C6F`。主證據為
[`fd2_ai_15055_item_target_list_ida.txt`](../data/ida/fd2_ai_15055_item_target_list_ida.txt)。

重製端規格如下：`ScoreNativeAI1567E` 的 strict-greater winner 必須把完整且保持
raw roster 順序的 target indices 複製進 `AIPlan`；移動完成後，AI 專用交易直接
消費這份 detached list，不借用玩家的確認游標或重新選取介面。執行前須完整驗證
actor、inventory slot／item ID、item row、每個 target raw index，以及 command／
resistance provenance。只有正常評分可產生正分且已有數值 owner 的 type 5、13、
20、21、24 可進入此交易；任一驗證失敗時不發布 raw records、HP、inventory、
RNG 或 acted 狀態。這只建立 RUNTIME-E1；indexed item 演出與 PLAYER-E2 仍分開
保留。

### `0x15055→0x20C6F→0x211A4` type 5／13 indexed 演出規格

type 5／13 的 AI item caller 直接進 `0x211A4`，因此只消費它固定 command 13 的
FDOTHER #6 `0x39..0x3F`、#80 sample12、`0xC0` 五組 mask、sample1、bias
`0x69` 數字段與500 ms尾停；不得帶入指令33專屬的 `0x27FC9`／#66／#92前導。
完整來源鏈與失敗邊界見
[`fd2_ai_item_restore_presentation_owner.txt`](../data/ida/fd2_ai_item_restore_presentation_owner.txt)。

正式 owner 必須先在 detached raw records 完成完整 target list 的 HP／inventory／
RNG交易，並預建所有 indexed frames。最後一組mask經Draw確認後才可一次發布交易與
post-state map；22張數字段及尾停完成後才發布`Acted`與AI continuation。取消、缺
資產或晚期Draw失敗必須回復交易、RNG與indexed buffers。這是`RUNTIME-E1`規格，
不宣稱精確DOS tick／混音或一般玩家`PLAYER-E2`。
### 敵方 type 20／24 物品傷害演出規格（0x1CD17）

- 主證據：`docs/data/ida/fd2_ai_item_damage_1cd17_owner.txt`。只接受已證實會由敵方
  正分物品選到的 command 0／2／3；其他 command 失敗即關閉。
- typed data 固定保存 FDOTHER #6 `0x31` 起 8 幀、sample #80/#6、`0x1CD17`
  十幀 blend `7,6,5,4,3,2,1,0,7,6`、raw table 值 `0x20`、數值 bias `0x5E`、
  22 幀 vertical table 與 500 ms 尾停。此 owner 不含 mask、MP 扣除或物品消耗。
- runtime 必須在 detached transaction 上先完成全部素材、selector cache、camera、
  framebuffer、queue 與 post-state 合成。先播放 8 幀 effect，再以當下 idle cycle
  （3 remap 至 2）播放十幀 snapshot blend；十幀 Draw 邊界後才原子發布 HP、death bit
  與 RNG，接著從 post-state steady frame 播放命中數值或固定失敗文字。
- 任一素材、raw selector、record index、framebuffer 或原始狀態不一致皆零 mutation；
  中途取消若已發布，須還原完整 raw records 與 RNG。直接套用 helper 不算呈現完成。

### 敵方 type 21 物品傷害演出規格（0x1CAC7）

- 主證據：`docs/data/ida/fd2_ai_item_type21_1cac7_owner.txt`。只接受正常正分物品
  已證實選到的command1／6／7；其他command失敗即關閉。
- command1使用FDOTHER #6 `0x31`起8張與#80 sample6；command6／7使用`0x40`
  起10張與sample9。三者其後共用descriptor `0x4A／0x4B`四組90 ms切換、
  steady redraw、bias `0x5E`或固定miss queue、22張結果與500 ms尾停。
- runtime必須先在detached transaction預建effect、兩張target替代snapshot、四組
  toggle、post-state map及結果queue。最後一張toggle跨過Draw後才原子發布HP、
  death bit與RNG；尾停後才發布`Acted`與AI continuation。來源物品與MP均不變。
- 缺raw target list、selector cache、camera、FDOTHER #5／#6、sample、indexed
  framebuffer或原始狀態時零mutation；中途取消沿共同AI item owner回復完整records、
  RNG及indexed buffers。不得借用一般command21的`0x22BC6`尾段。

### 玩家 type 20／21／24 正常確認演出規格

- 主證據沿用 `fd2_ai_item_damage_1cd17_owner.txt` 與
  `fd2_ai_item_type21_1cac7_owner.txt` 的玩家 caller 補證。玩家與敵方共用
  `sub_20C6F` 的 raw target list、command damage 與 indexed 尾段；差異只在玩家
  確認游標與完成 callback，不另造第二套 renderer 或 transaction。
- 確認目標後先以 detached raw records、RNG、target list 與索引資產預建完整幀列。
  type 20／24 在最後一張 `0x1CD17` blend Draw 後，type 21 在最後一張
  `0x1CAC7` toggle Draw 後，才原子發布 HP、death bit 與 RNG。結果佇列和 500 ms
  尾停完成後，才設定 actor raw `+5` bit 7、`Acted` 並退出物品目標模式。
- 任一 command provenance、raw target index、camera、selector cache、FDOTHER、
  framebuffer 或音訊前置檢查失敗時，保留玩家物品目標模式、actor、targets、inventory、
  RNG 與 action 狀態；不得退回舊有的同步直接結算。中途取消沿共用 transaction
  回復完整 raw records、RNG 與 indexed buffers。

### 非玩家 command 正常產生端覆蓋與失敗邊界

- 主證據：`docs/data/ida/fd2_nonplayer_command_producer_coverage_20260825.txt`。
  固定 FDFIELD 初始 mask 排除 mode8 後，能進 command scorer 的 ID 只有
  0–7、9–18、20–22、26、27；全部已有 caller-specific indexed owner。
- ID8／19雖未出現在固定初始 mask，仍保留既有正式 owner API；這不宣稱另有非玩家
  producer，也不能由靜態缺席宣稱死碼。ID23／24／25／28／29／31沒有固定非玩家 producer；唯一ID30位於mode8，
  不進`0x14EF0／0x1598A`。若未來取得新writer或動態trace，必須先重開證據層。
- 正式AI executor只接受已有indexed owner的ID0–22與26／27。不得讓無正常producer
  的ID24／28／29／31借用玩家derived-strike helper同步改HP／RNG／Acted；未知ID在
  transaction之前失敗即關閉。

## 2026-08-25：ch24_post 原生故事對話穩定頁規格

主證據為
[`fd2_story_dialogue_layout_ida.txt`](../data/ida/fd2_story_dialogue_layout_ida.txt)。
本切片只處理 `0x24E1B` 的 FDTXT_025 index6 與 `0x24E62` 的 index7；不得把
這兩個 caller 的版面資料默認套到其他章節。

每個 `HandlerDialogLine` 可帶一份 `NativeDialogueLayout`：必填原始
`source_dat`、`string_index`、`utterance`、四種開框 `control`、raw `operand`
及 `pages`。`pages` 是可編輯的 Unicode 二維陣列；每頁1至3列，每列最多13個
原版可見 glyph，包含原版的 `『』` 與行首全形空白。這份資料是原始
`FFFE/FFFD` 的 typed 投影，不是由現代字型寬度即時推算；`Text` 繼續保存供
搜尋、無原版資產 fallback 及翻譯層使用，不能反過來覆蓋證據版面。

編譯器須逐句保留這份 layout 到 `campaign.Beat` 與 `battle.DialogLine`。正式
runtime 只有在所有條件都完整時才能選擇原生路徑：

1. 目前 frame 是320×200 indexed map，FDOTHER #5、#4 font、palette 與對應
   DATO portrait 均已載入。
2. `Upper` 與 control 分支一致：`FFEF/FFED` 必須為上框，`FFEE/FFEC` 必須為下框。
3. `source_dat/string_index/utterance` 與 caller binding 一致；頁／列數、glyph
   索引與13字上限全部有效。
4. 框格固定由 FDOTHER #5 放在 `(5,2)` 或 `(5,112)`；頭像目的 offset 為
   `0x728`／`0x9017`；文字起點 `(15,9)`／`(95,119)`，字距16、行距19，style
   `CD/4C/4A`。

原生資產存在但這份證據 layout 無效時，整個 handler dialog beat 失敗即關閉，
不得靜默回到現代自動換行。沒有 `NativeDialogueLayout` 的既有章節仍走原本可玩
renderer，直到各自 caller 完成 RE／typed binding。Enter 依 typed pages 推進；
本切片先重現穩定頁面，不冒稱逐字、嘴型、開／關框中間幀或 DOS E2。

### ch24_post 逐字形發布規格（2026-08-25）

沿用同一份 `fd2_story_dialogue_layout_ida.txt`，不重開 `0x15F84`。直接指令
`0x1645F..0x1647F` 已證實普通 glyph 每次寫入 VGA 後才前進16像素，`FFFE`
只切換下一列；因此 index6／7 每頁須從「框＋頭像、尚無文字」開始，依 typed
page 的列順序與每列字序預建一組 indexed frame，每張只比前一張多一個完整原版
glyph。頁面完成前 Enter 不得換頁或換句；進到下一頁或下一句時進度歸零。

正式 runtime 只消費完整預建成功的 frame 序列。任一字形、portrait、框格、頁面
或 indexed buffer 缺漏時，整句在發布前失敗即關閉。重製以每次更新發布一個 glyph
作為可重現時序，這只是 renderer 順序近似，不宣稱 DOS wall-clock。嘴型與開／關框
中間幀沒有由本切片取得新證據，仍不得接入此 caller-specific owner；穩定頁與逐字
序列提升為 `RUNTIME-E1`，一般玩家同狀態比較仍另列。

### ch24_post 五階段開框規格（2026-08-25）

沿用 `sub_165AC` 已證實的五次 `sub_168B6` 參數，依序從 caller-owned indexed
背景建立 `4×2、8×3、12×4、16×5、19×5` 格網，固定 `(x=5,y=2/112)` 與
FDOTHER #5。這五張 opening frame 不猜測中間 portrait；完整19×5發布後才交給
既有 portrait＋逐字 frame0。所有五張須在第一張公開前完整預建，缺 cell、背景、
layout 或 bounds 時整句失敗即關閉。

目前共用 `dlgPhase` 有七個重製更新週期；ch24 caller 只保證依序至少顯示上述五張，
多出的更新重複最後一張，不宣稱 DOS tick。嘴型不屬本規格。

### ch24_post 保存畫面收框規格（2026-08-25）

同一主證據的 `0x16B43..0x16C57` 已推翻「closing 未知」舊限制。正式 compositor
不得從 opening frame 就地倒序，而須依 `sub_165AC` 的五個 snapshot 含義建立
`16×5、12×4、8×3、4×2、原背景` 五個結果；這等價於原版逐一 restore 的可見
畫面，且第一張不得保留完整19×5框、portrait 或文字。五張必須在接受最後一次
Enter 前全部預建成功，缺背景／格網／bounds 時維持原句並失敗即關閉。

第五張原背景後是否還有移動尾段，由原版 `var_20` 決定，不能由 `Upper` 或靜態
speaker 猜測：

- `FFED` 固定2、`FFEC` 固定112；
- `FFEF／FFEE` 必須重播 `0x12C60(operand)` 的 runtime identity lookup；命中才
  分別為2／112，未命中為0；
- 非零時還須具備 `[0x53AB9]/[0x53ABD]` 對應的可見游標座標，以及 FDOTHER #5
  entry0，才能依 canonical evidence 的整數公式預建完整尾段；任一 provenance
  缺失不得只省略尾段後繼續。

查找的 raw `+8` 可來自 FDFIELD runtime record 的 `NativeRecordByte8`，或已由
JOIN／persistent constructor 明確證實為同一 `+8` 欄位的 `NativeIdentity`；後者
不是從 Fig、portrait 或角色名稱回填。raw `+5` 仍須具備獨立 provenance，不能從
HP／OnField 反推。

戰果 handler 進入 cutscene 時，原版這六個視圖全域不會因重製端切換 node 自動
消失。故重製端須在清除 battle.State 前保存其 `NativeMapViewState`，且只有 binding
明示 `runtime_context.story_viewport=true` 時才能安裝到場景載體；一般 story node
不得繼承。direct-entry 測試若未走正常 battle node，必須明示注入一份符合
cursor-camera identity 的 raw view，並標示不構成 E2。

收框由對話 caller 擁有：最後一頁逐字發布完成後，Enter 只啟動收框，不得先 pop
該句、載入下一拍或覆寫舊背景。每個重製更新依序發布一張 indexed frame，最後一張
發布完畢後才清除舊句並呼叫既有 `beatAdvance`；執行期間後續 Enter 無效。這項
更新分配只標為時序近似，不宣稱 DOS wall-clock。只有五張
snapshot 與可選尾段皆有 caller-specific typed input 時，才可把本切片標成
`RUNTIME-E1`；一般玩家同狀態比較仍為 `PLAYER-E2` 缺口。

### ch24_post 完整頁等待輸入嘴型規格（2026-08-25）

沿用 [`fd2_story_dialogue_layout_ida.txt`](../data/ida/fd2_story_dialogue_layout_ida.txt)
的 `sub_16C57`／`sub_16559` 證據，不重開 `0x15F84`。嘴型 owner 只存在於完整
page 已發布、等待輸入的穩定期：opening、逐字發布、page scroll 與 closing 一律
固定 frame0 並重設 cadence。第一次進入等待期時先取 `random%30+2` 作閉嘴倒數；
每個合格 tick 對倒數做 post-decrement，舊值為0才貼 frame3。frame3 只維持一個
合格 tick，下一個合格 tick 貼回 frame0、重抽倒數並回到閉嘴狀態。

重製仍以每兩個60 Hz更新作一個合格 tick；這是 BIOS frame word 閘門的時序近似，
不宣稱 DOS wall-clock 或全域亂數序列一致。換頁、換句及開始收框都必須清除嘴型
狀態，下一個完整頁重新初始化。

原生 indexed runtime 必須在公開句子前，從每頁完整 frame0 穩定頁另預建一張
frame3 頭像覆蓋結果。DATO 少於四幀、portrait overlay 越界、頁面或穩定幀缺漏時，
整句失敗即關閉；不得退回 RGBA 頭像、靜態 frame0 或逐字期間猜測性動畫。Draw 只
在目前頁已完整發布且 cadence 為開嘴時消費該頁 frame3，其餘狀態仍消費既有
progressive／opening／closing frame。這一切片驗收 `RUNTIME-E1`；原版同狀態逐幀
比較與亂數序列仍列 `PLAYER-E2` 缺口。

## 2026-08-25：第27戰缺少天空之鑰的原生終局入口規格

本切片不重解 `sub_2BCE5`。主證據
[`fd2_post26_28_dispatch_ida.txt`](../data/fd2_post26_28_dispatch_ida.txt) 已把
玩家第27戰戰後 owner 固定為 raw index26／`0x250CC`：item `0x64` 缺少臂在
`0x2545D` 呼叫 `0x2BCE5` 並進入自迴圈。另有
[`fd2_ch29_terminal_body_ida.txt`](../data/ida/fd2_ch29_terminal_body_ida.txt)
固定該直接 caller；既有 `native_2bce5.json` 也已將 chapter26 的
`FDTXT_027` index17..20 兩個文字閘門映射成可編輯 `ch27.json` scene3 lines1..4。

因此 `inventory_gate_ch27_sky_key` 的 missing 路徑仍先播放已資料化的17句離別，
其終點 `ending_ch27_no_sky_key` 必須使用同一來源約束
`native_ending_prefix`，chapter 固定26；不可再只顯示通用重製結語。這個入口與
最終戰 chapter29 共用同一 handler／timeline 驗證，但 chapter 值不得互換，否則
會選錯原版文字臂。

進入 ending 前不製造新的 battle snapshot；蒙太奇只可消費既有 persistent
roster 與 JOIN chronology。原始資產、四個 raw record provenance 或任一預建階段
不足時，整批在公開前失敗即關閉並顯示該節點的可編輯結語。成功驗收須同時證明
`battle_ch27→inventory gate→missing story→chapter26 native ending` 的資料拓撲、
chapter26 兩個原版文字閘門，以及缺來源時不部分發布。這是 `RUNTIME-E1`；
`0x2545D` 呼叫當下動態 globals、原版輸入與未修改玩家 E2 仍分級保留。

### `sub_2C39B` initial portrait／逐句說話者資料契約（2026-08-25）

主證據為
[`fd2_ending_dialogue_owner_ida.txt`](../data/ida/fd2_ending_dialogue_owner_ida.txt)。
timeline 的每個 `DialogueBlock` 必須同時保存 caller `initial_portrait_id` 與逐句
`native_utterances`；後者逐筆保存控制來源、raw `FFEC..FFEF`（若有）、operand
及 `FFFE/FFFD` pages。兩者不可再共用一個看似代表所有台詞的 `portrait_id`。

`control_source=fdtxt` 時 control 必須是四種已知speaker code，operand即該句
runtime speaker；`control_source=caller_2c39b` 只允許原字串完全沒有speaker code
時使用，control必須空白且operand須等於initial portrait。逐句數必須等於editable
`count`，page／row不可空白；任一不符即在timeline載入時失敗即關閉。

一般結局 runtime 消費此資料修正每句說話者，不再以區塊初始頭像覆蓋所有台詞。
原始 FDTXT oracle 測試須逐 word 重建所有 utterance 並與版控 timeline 相等，避免
可編輯文字日後漂移掉控制碼與分頁。下節的 19×5 索引畫面 owner 已在同批把這份
資料接到正式逐幀生命週期；只有精確 DOS tick 與一般玩家 E2 仍另列。

### `sub_2C39B` 19×5 indexed compositor 規格（2026-08-25）

沿用同雜湊共用callee證據，不重解`sub_1974C`／`sub_2D31B`。每個block開啟時先從
caller-owned 320×200 indexed source，建立FDOTHER #5的`(x=5,y=112,19×5)`格網並以
caller initial portrait貼在right-edge anchor `0x9017`。六張opening逐張從未修改source
取底，再把stable buffer的310像素寬切片由source y112搬到destination y
`177,164,151,138,125,112`；不是ch24的五張格網尺寸。
目前兩條結局臂的DATO ID均走一般anchor；若未來資料出現`0x80..0x84`，因其使用
`sub_1956B`特殊anchor switch，正式builder須拒絕而不能仍貼到`0x9017`。

每個utterance切換為其typed operand的DATO frame0，文字從VGA offset`0x9514`開始，
逐row增加`19*320`，逐glyph增加16；foreground／shadow／background固定
`0xCD/0x4C/0x4A`。每頁允許1..4列、每列1..13 glyph；每個普通glyph完成後保存一張
indexed frame，`FFFE/FFFD`只由typed pages決定列／頁，不另造可見glyph。DATO需至少
四幀，完整頁等待輸入時才可用frame3建立嘴型overlay；精確cadence仍另列為近似。

最後一句確認後，以最後stable dialogue base為來源執行`sub_2D31B`五張crop，目的y
`125,138,151,164,177`，再發布原始source restore。opening、所有speaker bases、所有
pages、mouth frame與closing必須在第一張公開前完整預建；任一資產、字形、portrait、
頁面或bounds失敗時零畫面發布。正式ending runtime現以預建狀態機逐Draw消費：
opening frame0須先實際呈現，完整頁前忽略確認，Enter／Space只在等待期換頁／換句，
最後source restore呈現後才resume text gate；缺任一原始資產時queue、VGA與timeline
均零修改。這條畫面owner達`RUNTIME-E1`，精確DOS tick與一般玩家E2仍另列。

## 2026-08-25：終局三筆音訊 cue 的具型別消費規格

主證據為 [`fd2_ending_audio_ida.txt`](../data/ida/fd2_ending_audio_ida.txt)。這個
切片不重開 `0x2BCE5`／`0x2C405` renderer，只把已證實的三個
`sub_25977` call site 接回既有正式終局 E1：

1. `0x2C5CF`：party cycle 前播放 raw track 4、driver arg 0。
2. `0x2C1AC`：party cycle 返回後、尾段資產呈現前發出 raw stop（track -1、
   driver arg 1）。
3. `0x2C1F5`：FDOTHER #60 已取得、20筆尾段開始前播放 raw track 18、driver arg 0。

`AudioCue` 必須另存穩定的 `runtime_stage`，只接受上述三個 stage，且來源位址不得
重複。正式 runtime 只能以 stage 查詢 cue，不得再硬寫曲目索引；stage、來源、曲目
或 driver arg 缺漏時，尾段必須在改變目前音訊前失敗即關閉。為保持資產預檢原子性，
重製端先完整建立尾段 player，再依 `tail_stop→tail_start` 順序發布兩筆 cue；這是
原始呼叫順序的 E1 消費，不宣稱還原兩個 call site 之間的 DOS wall-clock、DAC／PIT
或人耳逐毫秒 E2。

### 共用短音效播放器生命週期

原版多個 presentation caller 允許不同播放 handle 疊音；重製端因此不能在
`Play()` 後立即丟失短音效播放器，也不能用單一全域播放器讓後一聲截斷前一聲。
共用音訊層須保留每個已啟動的播放器，直到其 `IsPlaying()` 轉為 false；主更新迴圈
每幀關閉並移除已結束播放器。音效關閉、`FD2_MUTE`、截圖模式、空 PCM 或尚未建立
audio context 時不得建立 voice。這只修正現代引擎資源生命週期，不改動任何 raw
sample index、call order、loop count，也不宣稱 DOS 混音器或 wall-clock 精確一致。
遊戲主迴圈返回時必須關閉仍存活的短音效與背景音樂播放器，避免平台封包退出後
保留音訊裝置或 native buffer；這是現代資源清理，不對應新的原版 handler。
本機玩家自備音樂驗收另以實際 MT-32 OGG 固定終局順序：`FDMUS_004` 必須成功
解碼並建立播放器，stop 後 `bgm`／`bgmCur` 清空，再由 `FDMUS_018` 建立新播放器。
無聲 Docker 沒有實體 ALSA 輸出，只能證明解碼、播放器建立、切換與清理；人耳、
裝置延遲與三平台輸出仍須在真機驗收，不得由此測試提升為逐音訊 E2。

## 2026-08-25：最終戰前 `sub_33F78` staging wrapper 規格

主證據為
[`fd2_ch29_staging_wrapper_ida.txt`](../data/ida/fd2_ch29_staging_wrapper_ida.txt)。
handler exporter 的三個 raw immediate 依原始 push 順序保存為 `[y,x,slot]`；compiler
必須轉成單一 typed `NativeStagingPresent{Slot,X,Y}`，不得再保存推導錯誤或可能漂移的
`FocusX／FocusY`。wrapper 的固定生命週期是：

1. `sub_12CEA(x,y)` 逐格移動原始游標／視圖至 `(x,y)`；不是 `(slot,x)`。
2. `sub_22253(slot,x,y,x,y)` 消費既有 11＋6＋bridge＋10 indexed owner。
3. 該 owner 的 bridge 邊界才把 runtime slot 座標發布成 `(x,y)`；完整收尾後才前進
   下一個 handler beat。

正式 runtime 在開始 focus 前須以預測的 focus 終點、目前 story runtime array、原始
map selector key、地形／單位 bank、FDOTHER #6 entries `0x72..0x7C`、LUT、palette、
work／VGA snapshot 完整預建整個 `0x22253` job。任一資料不完整時不開始 focus、不改
story unit、framebuffer 或 beat cursor。預建成功後，focus 與 indexed job 依序發布；
slot 座標只在既有 mutation boundary 原子同步回 story array。這達 `RUNTIME-E1` 時仍
不代表精確 DOS tick 或一般玩家 E2。

## 2026-08-25：終局 `0x2939D` 外層 RNG 安全裁決

主證據為
[`fd2_ch29_tail_nonzero_renderer_ida.txt`](../data/ida/fd2_ch29_tail_nonzero_renderer_ida.txt)。
`0x2946A..0x29480` 的確以 `sub_4E893() % 100 < 3` 將外層預算由1提高為2；但
終局非零分支跳過 `var_4C` 初始化，raw `+4` consumer仍以該區域值計算
`var_44`、寫 record `+0x40`，並由 `var_44` 決定是否保留第二輪。第二次配對又會在
`[0x540FF] == 1` 的最後效果幀直接返回。因此「終局固定有3%機率重播一整段」不是
可編輯資產或穩定控制流契約。

正式重製端維持目前有界、決定性的兩次配對，不模擬未初始化堆疊（stack）、不額外寫入
party HP，也不新增視覺重播或隱藏 RNG owner。這是潔淨室安全裁決，不宣稱 DOS
逐執行個案一致。若日後為了原版考古取得呼叫入口堆疊（call-entry stack）／record 動態追蹤（trace），應
另記為非阻擋 oracle；除非能證明玩家可見且穩定的資料契約，否則不得改變正式
runtime。現有 `nativeRNGState` 不為這個終局實作殘留額外前進，避免把沒有後續
玩家狀態 consumer 的未定義行為固化成引擎規則。

## 2026-08-25：敵方 mode 2 無物理候選接入 `0x13FD4` 規格

主證據沿用
[`fd2_ai_mode_dispatch_ida.txt`](../data/ida/fd2_ai_mode_dispatch_ida.txt) 與
[`fd2_ai_13fd4_full_ida_20260810.txt`](../data/ida/fd2_ai_13fd4_full_ida_20260810.txt)，
不重解 `0x14237` 或 `0x13FD4`。已證實的 caller 鏈是 mode 2 的
`0x14EF0` 失敗後呼叫 `0x14237`；其回傳0時由 `0x13C0F` 呼叫 `0x13FD4`，
再進共用收尾。這不是正規化 AI 的「隨便待機」，也不可讓無候選錯誤卡住整個敵方回合。

具型別計畫須在同一份 detached raw records 上保存以下兩種合法結果：

1. `PlanNativeAIIdleRecovery` 接受時，保留完整 decision，交給既有正式 indexed／
   音訊 owner `beginNativeAIIdleRecovery`；第三個 Draw 確認後才發布 HP，隨後才由
   共用收尾標記該單位完成。
2. HP已滿或 raw `+0x25/+0x26` gate拒絕時，`0x13FD4` 是合法零修改返回；不播放
   恢復演出、不改 HP，但仍必須進共用收尾，不能退回正規化攻擊或留下未行動單位。

缺 raw record、mode、selector、移動／地形／組成、物品來源或候選計算本身出錯時，
仍維持失敗即關閉；只有已完整執行 `0x14237` 並得到「無候選」才可進本分支。
呈現前資產、FDICON selector、palette或 sample #4 缺失時維持零 HP／零 `Acted`
並停止，不能把無畫面的同步回復當成成功。聚焦回歸須同時固定接受、gate拒絕與
資產失敗三條路徑。

呈現 owner 必須先消費同一函式內、位於兩段 `0x1DA16` 之前的
`[0x51A83]=0 → 0x12D7B(actor)`。既有 `0x12D7B→0x12CEA` 證據已固定其為
游標／鏡頭安全帶同步；range mode 為0時逐格不等待。因此重製端先用相同安全帶
同步到 actor，再建立三張 indexed 畫格。鏡頭外 actor 不是錯誤，也不可用裁掉
整張 FDICON 或略過恢復取代這個 caller 順序。

## 2026-08-25：第30戰同存檔一般鍵盤畫面驗證

來源可追溯但非本專案從頭通關的最後一關候選存檔，已在重製端以普通 X11
`Escape×2→Down×2→Return` 走正式標題 `CONTINUE`。`FD2_NOCUT=1` 只關閉尚未
達 E2 的重製開場排程；`FD2_NATIVE_TITLE_TICK=0` 固定原版 BIOS 低字種子，因此
本側仍是 `RUNTIME-E1`。frame 600 旁車確認 `battle_ch30`、native round 12、camera
`(16,16)` 與 cursor `(21,20)`，和候選存檔 header 一致。

同狀態畫面同時反證「晚期戰場渲染已可視為完成」：map29 外圍地形出現大量錯誤
圖樣，畫面內可見單位配置也未與原版候選畫面一致。這不是透明背景可忽略差異，
不得放入 README 當代表成果或提升為像素配對。後續修正必須先分別核對
FDSHAP terrain destination-preserving spans 的 steady-frame 初始目的面，以及
33筆 current-runtime record 到 native unit layer 的可見性／座標；不得以 RGBA
補色、靜態背景或手排單位掩蓋。完整輸入、圖片雜湊與限制見
[`native-battle-ch30-original-candidate.json`](../data/ui-traces/native-battle-ch30-original-candidate.json)。

### 第30戰 indexed frame 分階段診斷規格

既有 IDA／Capstone 主證據已閉合 `0x11CAC` 的正式順序為
`0x11EEE terrain → 0x122DC range → 0x127A9 unit → 0x129EC foreground →
0x1ACF3 HUD → 0x11EB0 viewport`，本題不得重解這些 helper。候選存檔的33筆
runtime records 中，raw `+5 bit0` 判定19筆 active；依 `0x127E0` camera bounds，
其中18筆落在可繪範圍。這只證明 admission 數量，不證明每筆最後仍可見。

為區分「未 admission／selector 失敗」與「後續合法或錯誤覆蓋」，
`indexedmap` 可提供只供測試／證據產生器使用的 observer。observer 必須在同一個
私有候選 work buffer 上，依序收到 terrain、range、units、foreground、HUD 與
viewport-copy 後的不可回寫 snapshot；未設定 observer 時，正式 `ComposeFrame`
的函式簽章、交易與輸出完全不變。observer 本身失敗時不得發布 work／VGA 或改寫
cells，避免診斷工具破壞正式失敗原子性。

候選診斷至少保存每階段像素雜湊、unit-stage 新寫像素、foreground／HUD 後被取代
像素，以及每筆 raw index、active、camera admission、selector slot、座標與24×24
placement。只有同一 record 在 unit stage 有可辨識寫入、又在後續階段被非原版
結果取代，才可把缺陷歸到 foreground／HUD；若 unit stage 已無寫入，須回到
selector／mask／placement。不得以手排角色、停用 foreground、靜態背景或 RGBA
補色作正式修正。

2026-08-26 實測勘誤：前一張重製候選圖沒有提供 `FD2_ORIGINAL_FDOTHER`，因此
`loadNativeMapAssets` 拒絕 all-or-nothing 原生資產，畫面靜默走舊 PNG fallback；
其洋紅雜訊與大地圖構圖不是 indexed compositor 的輸出，不得再用來推論
`0x11CAC`、terrain 或 foreground 有錯。補齊既有玩家自備資產契約後，observer
依序取得六階段，unit stage 寫入8281像素，foreground／HUD 覆蓋該批unit像素均為0；
普通X11鍵盤 `CONTINUE` 的frame903旁車亦固定 `battle_ch30`、round12、camera
`(16,16)`、cursor `(21,20)`，並輸出正式indexed畫面。縮回320×200後與原版
`AE=16281/64000`；再把typed terrain phase固定為0..19逐一重組，20張仍全部得到
相同AE，直接反證「剩餘水／冰差異只屬動畫相位」。下一步必須核對
destination-preserving terrain spans開始前的work buffer內容或DAC baseline；
不得先把零值buffer、靜態底圖或任一phase猜接正式runtime。第三方存檔及固定
title tick仍使本結果維持`RUNTIME-E1`／候選E2，不升格為完整一般玩家E2或
逐像素一致。

**同日後續閉合：**合法IDA Pro 9.4已證實該初值不是DAC：`0x10652`對raw
chapter28／29載入`FDOTHER #55`，`0x11EEE`先呼叫`0x4EB90`，依16-byte raw表逐列
偏移並複製312×192底面，再進terrain tile loop。正式compositor已在私有work clone
先建立此底面；缺#55、尺寸錯誤或phase越界皆整幀拒絕。同一候選16相位比較中，
phase10把`AE=16281/64000`降至`AE=3242/64000`，約減少80.1%；剩餘主要是游標與
角色動畫時點的判斷已被後續`0x4DFCC`證據推翻；實際缺口是steady DAC cycle。
該中間階段是`RE-CLOSED`／`DATA-READY`／`RUNTIME-E1`，第三方存檔及不同
擷取時點仍不構成完整`PLAYER-E2`。

## 2026-08-26：第29戰第三方存檔正常 CONTINUE 候選規格

公開保存站的 `fd2004.zip` 提供固定雜湊 `FD2.SAV`；站方只描述為「不太有練」的
存檔，沒有宣稱完全未修改，因此證據上限是候選 `PLAYER-E2`。解碼後 current-runtime
標頭為 chapter `0x1c`、round 2、runtime 76、persistent 31、camera `(10,56)`、
cursor `(16,63)`、visible cursor `(6,7)`；四個 chapter slot 依序為
`0x1c／0x1d／0x1a／0x1b`。完整來源與雜湊見
[`native-battle-ch29-original-candidate.json`](../data/ui-traces/native-battle-ch29-original-candidate.json)。

原版驗收固定使用未修改固定版 `FD2.EXE`，由唯讀原始目錄複製至一次性沙箱；標題
以普通鍵盤 `Escape×8` 收斂動畫，再把兩次 Down 分開送出後確認 CONTINUE。戰場穩定
畫面後再送 Return，必須開啟原版指令環。同一程序的後續回合驗收必須再以普通輸入
完成 `END→YES→ENEMY PHASE`，等待敵方演出結束後，以 Return 開啟索爾狀態面板。
2026-08-26 的有界擷取已通過這條鏈，因此原版側達成一輪控制權交接的單次連續候選
`PLAYER-E2`。這仍不證明第29戰勝利、戰後、整備、存讀檔與第30戰已形成同一原版
連續程序，也不提供停用音訊容器中的音訊證據。

重製端不得把第三方存檔加入版控。可選聚焦回歸只從 `FD2_CH29_NATIVE_SAVE` 讀取外部
檔，先鎖定上述 header，再經正式 `loadNativeContinueFromCurrentSnapshot` 發布；驗收
必須得到 `battle_ch29`、76筆場上單位、31人持續隊伍、round 2與相同 camera／cursor。
標頭、章節映射、單位拓撲或原生 indexed 資產任一不符時失敗即關閉，不可回退到
序章、直接節點或手工物化戰場。GUI 抓圖另須由狀態旁車證實 `battle_ch29`；只看到
相似畫面不可接受。`TestNativeContinueTitleCallerPublishesChapter29Candidate` 已以外部
fixed-hash 存檔通過上述正式 handoff，達 `RUNTIME-E1`；測試預設無外部檔時略過，
不把第三方存檔變成倉庫相依項目。

下一層第29戰重製驗收不得直接呼叫 `loadNativeContinueFromCurrentSnapshot`。它必須從
正式標題 selection 0 送出兩次 Down、Confirm 與24次 Tick，讓單一具型別事件擁有者
發布 `battle_ch29`。進場後沿用共用空游標操作面板的 END／YES 完整索引生命週期，
並保留固定槽中的76筆 runtime、31筆持續名冊與原始敵軍，不得清空敵軍、直接設定
`aiBusy` 或呼叫 `endTurn`。

敵軍回合須以有界正式 Update／Draw 驅動所有行走與 indexed 演出；成功條件是至少
一名原始敵軍完成計畫、沒有 `loadErr`、回合數增加並回到 `PLAYER PHASE`，而且76筆
runtime 拓撲與31筆持續名冊在交接後保持一致。原版候選已完成同一玩家輸入序列，
因此這個測試只關閉重製端正常輸入 `RUNTIME-E1`；第三方 provenance 與停用音訊的
限制不變，不把兩側不同 raw 時點冒稱逐幀或音訊一致。

## 2026-08-26：晚期有效槽 LOAD 至第30戰一般輸入候選規格

本節保留當時DOSBox輔助候選紀錄；其中候選PLAYER-E2稱呼不代表現行dosgolem正式驗收。2026-10-17正常實際SAV已反證全域raw28覆寫，現況依第29章主契約及本檔後續勘誤。

Player Lin 保存站的 `fd2021.zip` 內含 checksum-valid `fd2last.sav`；頁面明載這是
最終關存檔、全隊等級全滿且沒有凱麗，因此只可作來源可追溯的外部候選，不能冒稱
本專案或未修改長程通關產物。解碼後 current-runtime 是 raw chapter `0x1d`，四槽為
`0x1c／0x1d／0x1a／0x1b`；slot 0 有29筆持續記錄與60金幣。ZIP、存檔、EXE、圖片
雜湊與完整限制見
[`native-load-ch29-slot-to-ch30-original-candidate.json`](../data/ui-traces/native-load-ch29-slot-to-ch30-original-candidate.json)。

原版驗收必須從乾淨沙箱的標題普通 `LOAD` 開始，不得直接呼叫 reader 或修改 slot。
選擇 slot 0 後，`0x2602C..0x26098` 還原 raw chapter `0x1c`，再依既有
`0x26098→0x2CAD7` 進 preparation-only 分支。畫面必須先顯示「要記錄戰況嗎？」；
選 NO 才略過 `0x30012` writer 並進 `0x318AD`。若選 YES，原版會回到四槽 writer，
該路徑不得誤記為 LOAD 失敗或成功進場。

29筆持續名冊使 `0x318AD` 要求選19人；每次 Return 選取後原版會自動把游標移至
下一筆，因此一般輸入是連按19次 Return，而不是每次額外送 Right。滿額後必須進
`0x31D3C` 的「確定要進入戰場嗎？」；接受後以普通 Return 消費最終戰前劇情，最後
抵達第30戰，再按 Return 可顯示玩家單位移動範圍。2026-08-26 同一 DOSBox 程序已
走完以上全鏈，將有效晚期槽、save-NO、19人整備、出戰確認與第30戰控制權提升為
候選 `PLAYER-E2`。

此候選只替重製端既有 `preparation_ch30→story_ch30→battle_ch30` E1 提供原版正常
輸入錨點；不新增或改寫 runtime 規則。仍未閉合的是第29戰勝利、raw ch28 post 與
原版 writer 建立此 slot 的同一程序來源，以及精確音訊和逐句／逐 staging 幀比較。

重製端的下一層驗收必須直接消費同一個外部 `fd2last.sav`，不得把29筆角色資料複製成
合成 fixture。可選測試環境 `FD2_LATE_CHAPTER_SLOT_SAVE` 只接受檔案 SHA-256
`f46d9c54d3037f84f05d72714569c282e63f39bf125251a9cf5cd9593ff3241f`，並從標題
`confirmTitleLoadSlot(0)` 正式擁有者進入；成功交易應保留29人加入順序、29筆 roster、
60金幣與 raw metadata `01／00／01／01`，且落在能依正常19人整備繼續最終戰的
`preparation_ch30`。若現行 `raw+1` 靜態節點映射把這個已由原版普通輸入證實的槽導向
`preparation_ch29`，應先以測試揭露差異，再把例外寫成受版本與來源約束的可編輯路由；
不得在標題 controller 內硬寫 fd2021 檔名或以直接節點注入繞過正式 LOAD。雜湊、槽位、
metadata、路由或 campaign 節點任一不符時，交易必須失敗且保留原選槽狀態。

下一個正常輸入門檻不得在測試中直接呼叫 `confirmTitleLoadSlot`。標題主選單與四槽
selector 應各有單一具型別事件擁有者；Ebiten 的 Up／Down／Enter／Space／Esc 只負責
轉成同一事件。固定雜湊回歸必須從主選單 selection 0 送出 Down、Confirm、24次 Tick，
由正式 action 進 `loadslots`，再以 slot Confirm 觸發 checksum、typed restore 與
`preparation_ch30` 發布。接著接受 standalone 記錄提示、依原版自動前進的名冊順序
連續確認19人、接受最終出戰確認，必須抵達正式 `story_ch30` handler。測試可以直接
驅動這些具型別事件／既有 production helper，但不得直接改 `titlePhase`、campaign
游標、`partyDeploy` 或呼叫 chapter restore plan；GUI 鍵盤映射與狀態擁有者分離後，
任何拒絕仍須保留當前標題／整備階段，不能發布半套隊伍。

真實槽可能包含 authored `ch30.json` 沒有列出的合法 persistent identity；本次固定槽
選出的20人（固定 record 0＋19筆選取）包含 identity 3，而現行 scenario 只列30名
候選且缺 identity 3／19。原版 LOADCH 的玩家來源是已還原 persistent records，不是
重製 scenario 預設名冊。因此 native chapter restore 存在時，`LOADCH` 必須依選定
JOIN order 從已驗證 `partyRoster` 物化20名玩家，再套用 map29 的20個 `own_deploy`
位置；每筆都必須有相符 native identity、raw presentation key 與完整 typed record，
任一缺漏即整批拒絕。一般新遊戲仍用 authored scenario constructor；不得為通過外部
存檔而在 `ch30.json` 猜造 identity 3／19 的初始能力。進入 battle 時的 scenario order
也必須投影當次 deployment，不可拿29人永久 JOIN chronology 去重排20人戰場名冊。

### 固定晚期槽的第30戰回合交接驗收

上述正式 LOAD、19人整備與戰前 handler 已達 `RUNTIME-E1` 後，下一個玩家可見門檻
是由同一個固定雜湊槽抵達的 `battle_ch30`，繼續消費共用空游標操作面板的 END、
四次收框、YES 回覆、逐字回覆與五次收框，再進敵方回合。測試不得呼叫 `endTurn`、
直接設定 `aiBusy`、殺死／停用敵軍，或把第30戰替換成合成場景；它必須保留固定隊長
加19名選取成員，以及 authored 敵方的原始模式、座標與 indexed presentation 來源。

敵方回合以有界正式更新生命週期驅動：行走、攻擊、法術、物品或其他 indexed 演出
存在時，必須先完成各自的 Draw／step 邊界，才能要求下一筆 `NextAIPlan`。驗收成功
條件是至少一名原始敵軍完成正式計畫、沒有 `loadErr`，最後 `aiBusy` 清除、回合數
增加、橫幅回到 `PLAYER PHASE`，且20名我方部署與29筆持續名冊沒有被 LOAD→回合
交接破壞。若任一原版資產或已證實 owner 缺少，測試應回報實際失敗並維持失敗即
關閉；不得為了讓回合結束而略過演出或改走正規化後備人工智慧。外部來源仍只把這條
重製正常路徑提升為 `RUNTIME-E1`；在原版與重製的同一 raw 戰況、輸入及音訊完成
配對前，不升為完整 `PLAYER-E2`。

### 固定晚期槽的整備畫面截圖契約

為建立與既有未修改原版 `preparation_ch30` 候選圖的同狀態比較，重製端可在明確
設定 `FD2_SHOT` 與 `FD2_SHOT_LATE_PREPARATION=1` 時，從 `FD2_NATIVE_SAVE`
讀取同一份外部晚期槽。這個入口只接受 SHA-256
`f46d9c54d3037f84f05d72714569c282e63f39bf125251a9cf5cd9593ff3241f`，並須先載入
正式 `campaign_full.json`，再呼叫既有 `confirmTitleLoadSlot(0)`；不得直接複製
29筆角色、指定 campaign cursor 或手工建立 preparation renderer 狀態。

正式 LOAD 成功後，入口只接受 standalone 記錄提示，使既有 preparation owner
進入19人選取；截圖邊界固定為 selection 0、尚未部署任何可選角色、29筆 persistent
roster、60金幣與 `preparation_ch30`。`0x31EA9..0x31EFB` 已直接證實此時主畫面
第一組數字是 quota、第二組是 `quota - selected_count`，所以同狀態應顯示
`19／19`，不能把第一組誤畫成 `00`。檔案雜湊、節點、名冊、quota、renderer 資產或
截圖模式任一不符時必須設定 `loadErr` 並停止，不產生可誤認為同狀態的圖片。這個
入口只縮短驗證導覽，不改一般玩家啟動流程；其圖片仍是重製 `RUNTIME-E1`，必須另以
320×200 正規化、相位與絕對像素差說明才能提升任何視覺結論。

角色待機圖有 `0／1／2／1` 四步合法顯示週期。原版候選圖是在普通輸入流程中擷取，
沒有保存當下 BIOS tick；截圖入口因此允許用 `FD2_SHOT_LATE_PREPARATION_PHASE=0..2`
選擇一個合法圖像相位。這個入口必須在擷取前凍結指定相位；舊實作只設初值，
仍讓正式時鐘推進，所以得到的9255／3763／9255不是三個固定相位的有效比較。
修正後只有固定雜湊截圖凍結；一般玩家時鐘仍依原週期推進。缺值預設0，
越界或非整數則失敗即關閉。

`0x31EA9..0x31EC6` 與 `0x31EDB..0x31EFB` 對 `sub_187D6` 的第四參數
不是色盤值，而是 FDOTHER #5 數字字形起始項目：第一組 quota 使用
`0x1F` 即 entries 31..40，第二組 `quota-selected_count` 使用 `0x2A`
即 entries 42..51。名冊圖像的 `0x1088D→0x11019→0x31FBB` 消費鏈另見
[`fd2_preparation_gray_roster_ida.txt`](../data/ida/fd2_preparation_gray_roster_ida.txt)。固定槽的28個
可選格在相位0逐格 `AE=0`；接通第二套數字字形後，同狀態320×200
整幀達 `AE=0/64000`。這只是固定第三方槽、初始選人狀態與相位0的
重製 `RUNTIME-E1` 像素錨點，不外推其他狀態或完整 `PLAYER-E2`。

### 標題主選單 99% 穩定畫面契約（2026-08-26）

未修改原版的 [`title-original-dosbox.png`](../figures/title-original-dosbox.png) 與從目前
原始碼重新建置、以 `FD2_SHOT_TITLE_MENU=1` 擷取的 640×400 畫面，在最近鄰縮回
320×200 後只有選單區域 `x=129..190、y=162..189` 不同；標題美術與背景沒有差異。
現行選單起始列 `y=162` 的整幀差異為 `AE=917/64000`。以既有六張透明選單素材、
START 選中相位及共同向下兩列的幾何投影重建同一狀態後，最佳候選為
`y=164／173／182`。正式 Ebiten renderer 接入後重新擷取，整幀達
`AE=0/64000`；先前離線透明合成候選的249像素差異不是正式執行結果。

正式 renderer 應把三列共同起點定為原生座標 `y=164`、間距9，水平仍依素材寬度
相對320像素畫面置中；不得個別微調字樣或修改已相同的背景。決定性測試須鎖定這三個
原生列座標；Docker 執行期擷取須證明整幀 `AE<=640/64000`（至少99%像素相同）。
達標後不再微調已相同的穩定主選單畫面。這個契約只
關閉靜態主選單畫面，不外推尚屬近似的 `logozoom` 或完整開場幕序。

### `sub_1F894` 開場交錯排程契約（2026-08-26）

canonical 主證據為
[`fd2_title_scroll_schedule_ida.txt`](../data/ida/fd2_title_scroll_schedule_ida.txt)。正式開場
在 ANI.DAT 可用時必須依下列單一狀態機執行；不得先播完整 AFM 串列再另播一次捲動：

| 順序 | 原版狀態 | 重製 typed step | 玩家可見邊界 |
|---:|---|---|---|
| 1 | 迴圈前 | AFM 3，90ms／幀，可中斷 | 完成或合法中斷後才進捲動 |
| 2 | `esi 535→450` | 2550ms 捲動 | 到450停住 |
| 3 | `esi=450` | FDOTHER #100 靜態幕 | 返回同一450視窗 |
| 4 | `450→330` | 3600ms 捲動 | 到330停住 |
| 5 | `esi=330` | AFM 4（90ms）→5（50ms） | 兩幕不可中斷 |
| 6 | `330→210` | 3600ms 捲動 | 到210停住 |
| 7 | `esi=210` | AFM 6（90ms）→7（50ms） | 兩幕不可中斷 |
| 8 | `210→110` | 3000ms 捲動 | 到110停住 |
| 9 | `esi=110` | AFM 8，90ms／幀 | 不可中斷 |
| 10 | `110→25` | 2550ms 捲動 | 到25停住 |
| 11 | `esi=25` | AFM 0，15ms／幀 | 不可中斷 |
| 12 | `25→10` | 450ms 捲動 | 到10停住 |
| 13 | `esi=10` | FDOTHER #75 靜態幕 | 返回同一10視窗 |
| 14 | `10→0` | 300ms 捲動＋1000ms定格 | 露出立繪頂端惡魔臉 |
| 15 | wipe／標題揭示 | AFM 1，15ms／幀，可中斷 | 完成後進主選單 |

60Hz runtime 中上述捲動區間皆能整數映射為153、216、216、180、153、27、18幀；
每幀以該區間的起訖 `esi` 線性投影，不累積浮點速度誤差。AFM 仍依既有真實 frame count
與 caller-specific delay 播放，素材缺失時沿現有失敗即關閉／明示 fallback，不合成不存在
的原版幕。靜態幕使用現有 #100／#75 解碼資產；其 palette fade 的 DOS 逐週期時序不列
交付 gate，但插播完成後必須回到相同 `esi`，不得重設捲動。

輸入有兩個不同 owner：AFM 只在第三參數非零的 index3／1 中斷當前幕；捲動主迴圈則於
每列30ms後呼叫 `sub_10620`，任意 pending key 會直接進標題 wipe，略過剩餘捲動與尚未
觸發的中間幕。正式 typed input 必須保留此區別；不得恢復舊版「任意 ESC 無條件略過
所有 phase」，也不得把捲動列後的直接分支刪成完全不可略過。

決定性測試至少固定完整 step 順序、所有捲動起訖、總捲動535列、每段幀數與 AFM
index／delay／skippable。Docker／Xvfb 另須實跑目前 source，確認屠龍閃光由舊約5秒
延後到接近原版14.7秒的同量級，完整開場能自然抵達已達 `AE=0` 的穩定主選單。
沒有相同時間戳逐幀配對前只標 `RUNTIME-E1`，不冒稱完整開場 `PLAYER-E2`。

實際 Docker／Xvfb 驗證於 runtime frame652 抵達 AFM #5 frame12、`scrollY=330` 的
屠龍白閃，約10.9秒；舊錄影同幕約5秒。frame1765（約29.4秒）自然抵達主選單，
並再次與原版穩定畫面達 `AE=0/64000`。旁車狀態分別見
[`title-interleaved-dragon-remake-e1.json`](../data/ui-traces/title-interleaved-dragon-remake-e1.json)
與 [`title-interleaved-menu-remake-e1.json`](../data/ui-traces/title-interleaved-menu-remake-e1.json)。
這達成上述 `RUNTIME-E1`。2026-08-27 實檔複核確認舊擷取的 `frame_000` 已是
AFM 3 龍紋過渡幀，不是發行商標誌；舊「32.3秒從發行商標誌起算」已撤回，
不得再拿該時間差推算 `sub_1F894` 前導幕。

### 標題前導發行商畫面

`sub_1F894` 在 AFM 3 前先載入 `FDOTHER #77`，再以 `#76` 調色盤把 `#74`
四模式 RLE 畫面繪至320×200 VGA；接著執行65×2ms淡入、31個 BIOS tick 停留與
64×2ms淡出。正式重製資料來源必須是玩家自備 `FDOTHER.DAT`，不可把原版 PNG
加入版控。`#74/#76` 缺失、幾何或 palette 不合法時，這個可選前導幕失敗即關閉並
直接進既有 AFM 3；不得以 `#77` 或自製圖猜補。

60Hz 投影固定為8幀淡入、103幀穩定停留、8幀淡出，共119幀；這對應約1.98秒，
而不是 DOS 逐週期重現。淡入與淡出只調整玩家可見亮度，完整畫面中段必須與
`#74 + #76` 的 indexed 解碼結果一致。按鍵不得略過本幕：直接指令只在後續
AFM 3 的第三參數及捲動列 owner 檢查輸入。

決定性測試須固定資源號、320×200幾何、原始 indexed 畫面雜湊、119幀三相排程，
以及前導結束後進 AFM 3。Docker／Xvfb 正常啟動則需擷取穩定標誌幀，並確認完整
流程仍可自然抵達既有 `AE=0/64000` 主選單。canonical 位址與資產雜湊見
[`fd2_title_scroll_schedule_ida.txt`](../data/ida/fd2_title_scroll_schedule_ida.txt)。

### 標題揭示前後調色盤轉場

舊規格把 `0x1FC66..0x1FD7A` 稱為兩段 wipe，現由 `sub_286BD` 直接指令勘誤為
DAC 線性插值；caller 的半開區間 `[0,255)`只更新index0..254並保留index255，
且不改 framebuffer 幾何。正式 ANI 可用路徑固定為：

1. 最後的 `scrollY=0` 畫面在328ms內由目前 palette 轉至六位元純紅 `(63,0,0)`。
2. 純紅保持100ms，隨後硬切至真實 ANI #1；ANI 自己負責「2」縮入與 logo 顯像。
3. ANI #1 完成後繪製 FDOTHER #7 最終標題底圖，從六位元近白 `(56,60,63)`
   在328ms內轉回 palette #8 原色，再進正式主選單。

60Hz typed runtime 以20幀紅色插值＋6幀紅色保持＋真實 ANI #1＋20幀近白至原色
呈現。每個20幀 step 都以 `phase=round(t*40/19)` 投影完整0..40端點；第一段反向
使用40..0。RGBA presenter可用等價的線性色彩矩陣近似原 DAC 公式，但必須確保
純紅、近白與原色三個端點準確；此項標為 hardware-spec approximation／
`RUNTIME-E1`，不得冒稱41個 DOS 相位逐色捨入一致。

ANI 缺失時仍可保留明示的舊 `scroll→logozoom` 可玩 fallback，但它不是忠實模式
證據，也不得在 ANI 可用時被正式路徑呼叫。按鍵於第一段 palette 轉場後已不再
重新檢查；ANI #1 自己的第三參數仍可中斷該幕，之後必須照常顯示第二段標題淡入。

決定性測試須固定 step 順序、20／6／20幀、兩段 phase 端點、不可略過的 palette
steps、ANI #1 可中斷但只離開當前幕，以及完成後進主選單。Docker／Xvfb 必須擷取
純紅、ANI #1與近白／穩定選單代表幀；原版代表幀只在相近狀態下比較順序與構圖，
沒有相同相位時不宣稱逐像素 E2。

## 玩家第 13 戰戰後 12 句原生對話（2026-08-27）

本切片只 lower 已閉合的 raw ch12 post，不重開 `sub_15F84` 或 table dispatch。
`0x238c8` 的 `FDTXT_013` index9 必須產生12筆 `NativeDialogueLayout`，依
`count-aligned.json` 分成 `ch13.json` scene3 lines0..5與scene4 lines0..5兩個
有序 `segments`。跨場景只切換可編輯行號，不重設原始 utterance 序號。

每筆 layout 保存 control、operand、頁／列與原始 glyph token；compiler 與 renderer
沿用 control-specific 13／15／14／14格上限。缺 caller context、唯一 mapping、原始
glyph、對話框／頭像／地圖底圖，或分段總行數不等於12時，在任何隊伍交易前失敗即
關閉。正式輸入完成 opening、逐字、嘴型、分頁與 closing 後，才允許既有 handler
依序執行 `sync_party→JOIN3→chapter13→town_ch14`；禁止直接清除對話或提前同步。

原始位址、雜湊、12筆 control／operand 與證據等級見
[`fd2_ch12_post_native_dialogue.md`](../data/fd2_ch12_post_native_dialogue.md)。
驗收包含固定 raw equality、跨場景順序、正式具型別輸入、持續隊伍／JOIN3與
`town_ch14`存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 20 戰戰後 29 句原生對話與 round 分支（2026-08-27）

本切片只消費已閉合的 `sub_23E74`、`native_round_gt(15)` 與共用故事對話原語，
不重開 handler 或 renderer。六個 caller 依 FDTXT_020 index11、12、14、15、16、13
產生10、3、4、3、7、2筆 `NativeDialogueLayout`，全量29句；每句保存 control、
operand、頁／列及原始 glyph token，並逐筆對固定 raw equality。

執行期必須維持兩條合法玩家路徑：round15播放全部29句、spawn group1並JOIN28，
runtime frontier由83到84；round16只播放共同的index11／12／13共15句，維持83 slots
且不JOIN28。兩路都先在index12後JOIN25再`sync_party`，最後播放index13、進
chapter20與`town_ch21`。具型別輸入必須完成opening、逐字、嘴型、分頁與closing；
缺資產、mapping、raw provenance或版面資料時，在交易前失敗即關閉。

原始位址、雜湊、句數、分支與同步位置見
[`fd2_ch19_post_native_dialogue.md`](../data/ida/fd2_ch19_post_native_dialogue.md)。
驗收包含六caller全量raw equality、round15／16正式輸入、83／84 frontier、JOIN25／28、
`town_ch21`與存讀檔。此項最高為`RUNTIME-E1`；未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 8 戰戰後 8 句原生對話與奇數 frontier（2026-08-27）

本切片沿用已閉合的 `sub_234BB` 與共用renderer，不重開反組譯。`0x23525`／index3
產生5筆、`0x23560`／index4產生3筆 `NativeDialogueLayout`；每筆保存control、
operand、頁／列及原始glyph token並通過固定raw equality。

正式執行期必須接受event27形成的29、31、33、35、37、39、41全部合法slot counts，
不更動其拓撲。具型別輸入完成八句opening、逐字、嘴型、分頁與closing後，才依原始
順序執行ACTING33／34、全黑、JOIN5、`sync_party`、chapter8與`town_ch09`。缺版面、
地圖底圖、映射、raw provenance或原始資產時，在任何隊伍交易前失敗即關閉。

原始位址、雜湊、控制碼與frontier契約見
[`fd2_ch07_post_native_dialogue.md`](../data/ida/fd2_ch07_post_native_dialogue.md)。
驗收包含全量raw equality、至少29與41兩個邊界的正式輸入、JOIN5、全黑復原、
`town_ch09`與存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態另列E2。

## 玩家第 7 戰戰後條件式 12 句原生對話（2026-08-27）

本切片沿用已閉合的`sub_232E8`、event25／state17／slot43窄契約與共用renderer，
不重開反組譯。`0x2337F`／index4產生8筆、`0x233B2`／index5產生4筆
`NativeDialogueLayout`；同一`0x233B2`出現在互斥分支時只算一個原始caller。

正式執行期只接受已證實的34／44 slots；state17==1且44 slots時再讀slot43 raw
byte5。active分支以具型別輸入播放8句後JOIN12，inactive分支播放4句且不入隊；
兩路均完成closing後才同步、進chapter7與`town_ch08`，並驗證存讀檔。缺原始資產、
唯一mapping、native frame、producer或frontier時，在隊伍交易前失敗即關閉。

原始位址、雜湊、控制碼與分支契約見
[`fd2_ch06_post_native_dialogue.md`](../data/ida/fd2_ch06_post_native_dialogue.md)。
驗收包含全量raw equality、active／inactive正式輸入、JOIN12正反例、`town_ch08`與
存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 16 戰戰後 23 句原生對話與四條分支（2026-08-27）

本切片沿用已閉合的`sub_23A0A`、76-slot persistent-first拓撲、round／inactive／
word42分支與共用renderer，不重開反組譯。`0x23ADC`／index2、`0x23B17`／index3、
`0x23B40`／index4分別產生3、5、15筆`NativeDialogueLayout`。

正式執行期必須保持四條原始路徑：round>18與inactive>4均播放index2→ACTING49→
index3，共8句且不JOIN；兩者皆否時，word42<`0x140`為零句且不JOIN，只有
word42>=`0x140`播放index4的15句並JOIN18。所有具型別輸入完成closing後才進
chapter16與`town_ch17`，四路均驗證存讀檔。缺原始資產、mapping、native frame、
branch provenance或76-slot frontier時，在交易前失敗即關閉。

原始位址、雜湊、控制碼與分支契約見
[`fd2_ch15_post_native_dialogue.md`](../data/ida/fd2_ch15_post_native_dialogue.md)。
驗收包含全量raw equality、四條正式輸入、JOIN18正反例、`town_ch17`與存讀檔。
此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 17 戰戰後 26 句原生對話與 roster 雙分支（2026-08-27）

本切片沿用已閉合的`sub_23B5F`、roster_has(18)、60／61-slot入口、group3與共用
renderer，不重開反組譯。`0x23BBE`／index5、`0x23C2B`／index7、`0x23C86`／
index6、`0x23CB7`／index8分別產生4、3、1、18筆`NativeDialogueLayout`。

正式執行期有角色18時保持60→61 frontier並播放index5／6／8共23句；無角色18時
保持61→62 frontier並播放index7／6／8共22句。兩路都依原始順序完成pan、group3、
各自ACTING、共同ACTING53，具型別輸入收框後才JOIN16、進chapter17與`town_ch18`，
並驗證存讀檔。缺原始資產、mapping、native frame、roster／group3 provenance或
合法frontier時，在交易前失敗即關閉。

原始位址、雜湊、控制碼與分支契約見
[`fd2_ch16_post_native_dialogue.md`](../data/ida/fd2_ch16_post_native_dialogue.md)。
驗收包含全量raw equality、兩條正式輸入、60→61／61→62、JOIN16、`town_ch18`與
存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 10 戰戰後 35 句原生對話與 DAC／sparse patch（2026-08-27）

本切片沿用已閉合的`sub_235F9`、60／61-slot入口、DAC淡出入、sparse patch與共用
renderer，不重開反組譯。`0x23727`／index4與`0x23762`／index5分別產生19、16筆
`NativeDialogueLayout`。

正式執行期必須依原始順序完成delta0..63淡出、清`+5 bit7`、明列欄位patch、
view／HUD、delta64..0淡入，再以具型別輸入播放index4→ACTING37→index5。兩個
合法E1 frontier 60／61均完成35句後才sync、JOIN11／6、進chapter10與`town_ch11`，
並驗證存讀檔。缺原始資產、mapping、native frame、DAC baseline、patch provenance
或合法frontier時，在交易前失敗即關閉。

原始位址、雜湊、控制碼與patch契約見
[`fd2_ch09_post_native_dialogue.md`](../data/ida/fd2_ch09_post_native_dialogue.md)。
驗收包含全量raw equality、60／61正式輸入、DAC restore、sparse patch、JOIN11／6、
`town_ch11`與存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 6 戰戰後 19 句原生對話與 JOIN13（2026-08-27）

本切片沿用已閉合的`sub_23296`、40-slot入口、group3與共用renderer，不重開
反組譯。唯一caller `0x231E5`／index6產生19筆`NativeDialogueLayout`。

正式執行期必須依原始順序先JOIN13、追加group3成41 slots、PAN、ACTING27，再以
具型別輸入播放19句。完整closing後才`sync_party`、chapter6、`town_ch07`，並驗證
存讀檔。缺原始資產、mapping、native frame、group3 provenance或40-slot frontier時，
在交易前失敗即關閉。

原始位址、雜湊、控制碼與共享尾段契約見
[`fd2_ch05_post_native_dialogue.md`](../data/ida/fd2_ch05_post_native_dialogue.md)。
驗收包含全量raw equality、正式輸入、40→41 frontier、JOIN13、`town_ch07`與存讀檔。
此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 22 戰戰後 11 句原生對話與整備邊界（2026-08-27）

本切片沿用已閉合的`sub_244B6`、73／79-slot入口、layout、ACTING65／66、PAN、
indexed transition與調色盤淡出，不重開反組譯。`0x24539`／index4、`0x2456A`／
index5、`0x245A7`／index6分別產生3、1、7筆`NativeDialogueLayout`。

正式執行期由節點入口保存battle view，再由`runtime_context`領回；兩個合法frontier
都以具型別輸入完成11句opening、逐字、嘴型與closing，之後才執行剩餘演出、
`sync_party`、chapter22與`preparation_ch23`，並驗證持續隊伍存讀檔。直接掛beats
而跳過視圖交接會正確失敗即關閉，不得以固定座標繞過。

原始位址、雜湊、控制碼與執行契約見
[`fd2_ch21_post_native_dialogue.md`](../data/ida/fd2_ch21_post_native_dialogue.md)。
驗收包含全量raw equality、73／79-slot正式輸入、indexed transition、同步、整備與
存讀檔。此項最高為`RUNTIME-E1`，未修改DOSBox同狀態與精確音訊另列E2。

## 玩家第 24 戰戰後 11 句原生對話與 staging（2026-08-27）

本切片沿用已閉合的`sub_24C1E`、86-slot topology、兩段`native_ch23_loop`、
BIOS tick gate與DAC更新，不重開反組譯。`0x24C4C`／index2產生3筆
`NativeDialogueLayout`，依唯一映射跨`ch24.json` scene0 line14與scene1 lines0..1；
`0x24CAD`／index3產生scene1 lines2..9的8筆版面。

正式戰果確認保存battle view，binding以`runtime_context`只接受86 slots並領回該視圖。
具型別輸入完成第一段3句後才執行stage2..9，完成第二段8句後才執行stage10..14、
`sync_party`、chapter24與`preparation_ch25`，並驗證存讀檔。舊fixture誤把已安裝的
86筆再次傳給append constructor而形成172筆，現改成單次正式建構並加上數量斷言。

原始位址、雜湊、控制碼與契約見
[`fd2_ch23_post_native_dialogue.md`](../data/ida/fd2_ch23_post_native_dialogue.md)。
驗收包含全量raw equality、正式輸入、兩段staging、同步、整備與存讀檔。此項最高為
`RUNTIME-E1`；未修改DOSBox同狀態、精確BIOS tick與音訊另列E2。

## 玩家第 21 戰戰後 30 句原生對話與天空之鑰長鏈（2026-08-27）

本切片沿用已閉合的`sub_240FA`、26-slot layout、ACT63／64與`0x24336`，不重開
通用renderer。固定版`FDTXT.DAT`第21項為4,660 bytes；六個
`(caller,string_index)`呼叫組依序提供#5十句、#7一句、#8三句、#9兩句、
#10十句與#6四句，共30筆`NativeDialogueLayout`。

可編輯campaign仍以分組`dialog`保存原始劇情結構，`native_dialogues`數量必須
嚴格等於`count`。進入cutscene時，`ExpandNativeDialogueGroups`才將每組投影成
一句一拍並依control決定上下框；陣列長度、layout或明示upper不一致即失敗即關閉。
戰後仍保有battle state時，收框座標由`State.NativeMapViewState`取得；只有非戰場
故事場景才使用story view，兩者均缺時拒絕播放。

正式成功臂以具型別輸入完成共同#5十句，再依#7→ACT63→#8→ACT64→#9→
`0x24336`→#10播放，共26句；之後才JOIN24／23、同步隊伍、進`town_ch22`並驗證
存讀檔。材料不足臂也由第21戰勝利邊界開始，以正式輸入完成共同#5十句與#6四句；
它不執行ACT63／64或`0x24336`、不授予`0x64`，但仍完成JOIN24／23、`town_ch22`
及存讀檔。原始位址、雜湊與控制碼見
[`fd2_ch20_sky_key_sequence_ida.txt`](../data/ida/fd2_ch20_sky_key_sequence_ida.txt)。
本項最高為`RUNTIME-E1`；未修改DOSBox同狀態與第一個動態調色盤相位另列E2。

## 整備普通輸入抽樣旁車契約（2026-08-28）

本項不新增或推論原版整備語意，只把正式`Game`已持有的具型別狀態以唯讀旁車
輸出，供正常X11鍵盤擷取區分「仍在前置確認、已進選人、已進最終確認」三個
既有階段。`FD2_SHOT_STATE`在目前campaign node型別為`preparation`時，輸出：

- `selecting`、`confirming`及原始`confirm_selection`；
- `selection`、`limit`、候選數與目前已部署數；
- `town_backed`，只表示該可編輯節點明示非空`cancel`邊界。

旁車不得接受輸入、改寫節點、建立名冊或自動確認；候選／部署數只從目前正式
陣列與map計數。不存在整備節點時省略整段。它只能證明重製端正常輸入的
`RUNTIME-E1`階段與收束，不可單獨提升原版E2或長程戰役來源。

## 戰鬥單位普通輸入抽樣旁車契約（2026-08-28）

本項不新增原版單位欄位語意，也不改變敵方人工智慧；只把正式`battle.State.Units`
已持有的規範化狀態依runtime陣列順序輸出到`FD2_SHOT_STATE.battle.units`。每筆固定
包含`index`、`camp`、`x`、`y`、`hp`、`max_hp`、`mp`、`max_mp`、`acted`與
`on_field`。`index`只表示本次runtime陣列位置，不冒稱角色身分、原始slot或
`FD2.SAV` ABI；需要身分證據時仍回查既有raw record／persistent provenance。
正式runtime array沿用既有非nil不變量；旁車不得為測試另造稀疏陣列語意。

旁車必須使用新配置的slice複製數值，不可回傳unit指標、接受輸入、推進AI、修改
acted／HP／座標，或依名稱過濾單位。沒有戰場狀態時省略整段；空戰場輸出空陣列。
正常玩家輸入樣本只有在比較前後相同`index`、camp及完整欄位後，才能宣稱某單位
移動、受傷或完成行動。這仍只建立重製端`RUNTIME-E1`可觀測性，不把截圖模式、
第三方存檔或內部一致性提升為原版E2。

## 故事場景同狀態旁車契約（2026-09-05）

本項依序章 `0x32330 LOADCH → 0x32339 PAN → 0x32343 ACT99 →
0x32351 STEP×15 → 0x32382 DIALOG` 的既有已證實鏈，補足 dosgolem 畫面比較所需的
唯讀狀態身分；不新增、修正或推論任何原版演出語意。當目前節點為 `story` 或
`cutscene` 且地圖已物化時，`FD2_SHOT_STATE.story` 固定輸出相機像素／格座標、
tile 尺寸、目前 beat 索引／原始 `source`、以及 runtime story actor 的
slot、fig、格座標、像素 offset、方向與 on-field。slot 僅是本次 runtime slice
索引，不冒稱永久角色身分或存檔 ABI。

若畫面正顯示對白，`FD2_SHOT_STATE.dialogue` 另輸出目前正式 consumer 已持有的
speaker、upper、是否具原生身分，以及 `NativeDialogue` 的 source DAT、string index 與 utterance；
沒有原生對白身分時只保留確實存在的欄位，不以文字內容反推來源。旁車不得推進
beat、移動相機或角色、產生按鍵、變更對白頁面，也不得讓相近狀態自動升格成
同狀態。原版與重製比較只有在節點、來源位址、對白身分、相機、角色格座標與動畫
相位均相符時才可標為 same-state；否則維持 near-state 或 layout-only。

同一證據鏈亦要求 `0x32351` 的最後一個 STEP 在呼叫 `0x32382` 前，將完成後的
相機格同步到原生故事 map view；`0x13185` 與 `0x15F84` 在原版共用相機全域，故
重製端不可讓 indexed 對話背景沿用 STEP 前的 LOADCH／PAN snapshot。同步只能在
完整格步完成、相機重新落在 tile 邊界後發布；中途小數像素不得偽造為格座標。
同步失敗時停止該拍並保留 `loadErr`，不得以正規化背景掩蓋失敗。

## 終局普通輸入抽樣旁車契約（2026-08-28）

本項不新增終局控制流，也不替未證實的 DOS 輸入或音訊時序命名；只把正式
`nativeEndingPreview` 已持有的來源約束狀態輸出到 `FD2_SHOT_STATE.native_ending`。
除既有前綴、文字與角色蒙太奇欄位外，尾段固定輸出 admission 是否嘗試、錯誤、
phase、目前 segment、來源交易總數與 ready；另輸出是否正在呈現永久 terminal、
是否進入重製限定的隊員回顧，以及回顧循環次數。

所有欄位皆為唯讀 scalar 複製；旁車不得啟動 montage／tail、消費 cue、模擬按鍵、
改寫 campaign cursor 或把 `presenting_terminal` 解釋成未修改 DOS 的玩家路徑 E2。
`tail_segment_count` 取自已通過 admission 的 `MontageTailPlayer.Entries`，不是以常數
補值；tail 尚未建立時相關欄位省略。正常 X11 輸入樣本必須另記錄標題 LOAD、按鍵
時間線與存檔 provenance，才能把這些欄位用作 `RUNTIME-E1` 終局／平台證據。

## 第四章章工作單元：敵方回合與經驗鏈（2026-09-15）

依 [111](../goal/111-goal-original-parity-campaign-20260915.md) 用 dosgolem 整章收據
（`docs/data/ui-traces/parity-ch04.json`，原版側 `ch04-sample.jsonl` 加
`FD2_ORACLE_EIP_TRACE=0x13A9F,0x1E54A`）逐一修掉的分歧。位址皆為固定雜湊
`FD2.EXE`（capstone 線性位址，`tools/disasm_le.py`），每條都有 r8／r9 收據可回查。

- **敵方 mode 0 目的地（`0x14EF0 → 0x14121 → 0x14B78`，已證實）。** `0x14121` 先以
  `0x4E1A6` mode 2、預算 28 找「有擋格」的最近目標格（`0x13E9C`），與目前格不同
  才進 `0x14B78`。`0x14B78` 四段：（1）MV 預算的 mode 0 直達路徑；（2）重設格網後
  以 `0x1C` 預算走 mode 1 長路徑（不看單位）；（3）`0x4E040` 以 MV 沿長路徑逐格
  走到最後一個可達格，該格成為新的 intended；（4）`0x146D1` 移除同組後由 `0x14B16`
  列出候選格，依「與 intended 的曼哈頓距離 → 兩軸不平衡 → 列優先」排序，最後再算
  一次正式路徑。重製端 `nativeAIMovementApproachPoint` 與 `nativeMovementBudgetField`
  ／`nativeMovementDestinationField` 對應四段；`AIPlan` 的 `NativeModeIntended`／
  `NativeModeCandidates`／`NativeModeBlocked*` 只是診斷欄位。
- **敵方回合掃描三遍（`0x1D80B`／`0x1D8BA`／`0x1D988`，已證實）。** 先掃 camp1
  （`+6==1`），再對 camp0 預選 `ScoreNativeAI1598A ≥ 6 || ScoreNativeAI1567E ≥ 6`
  （有號比較）的單位，最後第二遍掃其餘 camp0；閘門 `(+5&0x81)==0`、`+0x26==0`。
  重製端 `nextNativeScannedAIPlan` 保存三遍與 `ResetNativeAIScan`。
- **玩家全員行動完自動換手（`0x13565`，已證實）。** 每個玩家單位行動收尾
  （`0x11985`）後掃描：沒有任何 `+6==2`、`(+5&0x81)==0`、`+0x26==0` 的記錄就進
  `0x1A30B`，與系統選單 END 同一條路。重製端 `autoEndPlayerPhase`。
- **`0x1A30B` 的順序（已證實）。** 進入先做我方回復：`+6==2`、`(+5&0x81)==0`、
  `+0x25==0`、`+0x26==0`、HP≠MaxHP 的記錄 `HP += MaxHP/5`（上限 MaxHP；每個回復
  單位畫 `0x1DA16` 圖示、有人回復就 `0x25A96(…,4,1)`）；接著 `0x1A813(1)` 回合
  事件 → `0x1A866(1)` 暫時狀態 → 友軍 AI → 橫幅 → `0x13536` 清已行動 →
  `0x1A813(0)` → `0x1A866(0)` → 敵方 AI → 回合加一 → 玩家輸入前 `0x1A78B` 以
  selector 2 跑事件。已行動（`+5` bit7）的單位不回復，所以自動換手那一回合沒有
  人回血，按 END 那一回合全員回兩成。重製端 `ApplyNativeEndTurnRecovery`（數值）
  ＋ `endTurn`／`runEditableTurnEvents(selector)`；圖示與音效未接。
- **FDFIELD `turn_events` 第三個 byte 是 phase selector（1 友軍／0 敵方／2 特殊），
  不是生成陣營（已證實）。** 生成的記錄 `+5` 為 0（當回合立刻行動）。重製端
  `Event.NativeTurnPhaseSelector`；`spawn_group` 不再覆寫陣營、不設 `Acted`。
- **開場單位由 `0x10C50` 建構、`0x1B750` 重算（已證實）。** 第四章 lv5 劍士的
  AP 55／DP 13 來自建構列，`fields/*.json` 手寫的 20／12 不是原版；
  `BindNativeFutureItemRows` 對 `NativeConstructor` 待決單位一律重建。
  職業暴擊率 `0x5239B` 由 `nativeClassCritPct` 以 `+0x20−1` 直接索引。
- **反擊經驗與升級（已證實，取代 106 的舊斷言）。** `sub_29F72` 每一擊以
  「揮擊者 `+6==2`」決定是否覆寫 `[0x53EC8]`；敵方行動路徑 `0x1546A` 先清 0，
  `0x1566A` 對被打的單位呼叫 `0x1E292`。我方反擊擊倒敵人得到全額 base、當場
  升級。守方 HP 歸零就結束揮擊迴圈（`0x29B4C`）。重製端
  `NativePhysicalAttackResult.CounterExpGained／CounterLevelUps`、
  `nativeLastStrikeExperience`；99 上限只在玩家路徑 `0x11959`。
- **玩家指令經驗除以行動者等級（已證實，2026-12-07）。** 指令效果寫入端累加
  `[0x53EC8]` 之後，`0x18D8C` 在 `0x19029..0x19045` 以 idiv 除以行動者記錄 `+0x21`
  （職業 `+0x20` 大於 8 時加 30，沒有上限），再由 `0x11959` 壓 99、`0x1196D` 發放。
  物品（`0x21046`／`0x1906B`／`0x152FD`）與敵方指令（`0x1546A`）只清零、不發經驗。
  Rust 為 `native_command_caster_divisor` 與 `award_native_player_action_experience`，
  缺原始職業或等級時失敗即關閉；凍結 Go 版沒有除。證據見
  [`fd2_experience_controller_paths_20261207.json`](../data/ida/fd2_experience_controller_paths_20261207.json)。
- **敵方施法／道具得經驗（重製端擴充，Rust，預設關，2026-12-07 使用者決定，#315）。**
  原版丟棄敵方指令與道具的累加量，Rust 預設照做。能力設定「敵人強度」頁打開開關後，
  敵方指令 0～22、26、27 與敵方道具把同一筆寫入端累加量照上一條的玩家規則發給施術的
  敵人，升級時排入升級訊息；敵人強度不是 100% 時，升級成長也加進敵人基準數值。設定存在
  `BalanceOptions.enemy_action_experience`，關的時候不寫出，舊存檔讀進來是關。依原版
  寫入端算式，攻擊法術與傷害道具只在守方 `+7 >= 0x44` 時累加，敵人打我方通常是 0；
  經驗主要來自回復、狀態變更與指令 20～22、26、27 的寫入端。Rust 為
  `State::award_native_enemy_action_experience` 與 `fd2-game` 的
  `award_native_action_experience`／`award_native_enemy_item_experience`；發放入口以
  `ActionExperienceSource` 區分控制器，AI 替 `+6 == 2` 的單位行動時照原版不發。
- **升級成長擲原版 RNG（`0x1E529`，已證實）。** 每欄 `min + 0x4E893 % (max−min)`，
  範圍為零不擲；順序 AP、DP、DX、MaxHP、MaxMP。`AwardExpNative` 取代 Go RNG；
  五行訊息之間的等待依時序消耗 6–19 步亂數，對拍以 `0x1E54A` 收據逐次對齊
  （`State.NativeGrowthRollObserver`）。
- **行動結算後的死亡標記（`0x1DB65`，已證實）。** 玩家路徑與敵方路徑（`0x15643`）
  在每次行動結算後都呼叫 `0x1DB65`：掃全部記錄，`+0x40` 為 0 的把 `+5` 整個 byte
  寫成 1（`0x1DC61`／`0x1DD4C`）。指令傷害擊倒的單位若沒有這個 bit，AI 目標掃描
  仍會把屍體當目標（r9 收據第 5 回合 record 0x13 的選擇），END 回復也會把它救活。
  重製端 `MarkNativeDeadRecords` 在 `finishSuccessfulUnitAction` 入口執行（數值）。
- **對拍的 RNG 政策。** 指令 0／4 的演出擲骰（`0x2AF45` 抖動、`0x269D3` 六槽相位）與命中
  ／傷害的交錯已照原版接進重製端（見第六章章工作單元）；死亡／升級訊息等待依虛擬時間吃
  亂數，整回合逐次對上做不到。重播在每個 AI 行動入口 `0x13A9F`、玩家攻擊確認／END、每次
  成長擲骰前以 eip-trace 對齊，其餘區段只比結果。
- **城鎮 hub 選擇器（`0x2CAD7`，已證實）。** 子場景（出口 NO、教會、酒店、商店）
  返回時 `[0x5412B]` 保留，從外面進城才歸零；重製端 `nativeTownHubReturn`。

- **酒店存檔寫回原版槽（`0x30012`，已證實；#24 關閉）。** 原版把 32 筆持續紀錄整段
  抄進 `0x312B + slot×0xA28`，metadata `+0` 章節、`+1` 筆數、`+2..+5` 金幣。重製端
  `BuildNativeChapterSlot` 以標題 LOAD 讀進來的 plaintext 為 byte 基底，每筆只覆寫
  已證實欄位（`EncodeNativePersistentRecord`：座標、`+2` runtime 索引、`+3/+4` 歸零、
  `+5`、`+6..+8`、物品欄、指令位元、種族／職業／等級、暫時狀態、`+0x34..+0x36`、
  `+0x37/+0x39` 基礎攻防、`+0x3B..+0x4F`），`fdsave.Encode` 後原子取代
  `FD2_NATIVE_SAVE`。r9 原版酒店存檔與重製端 r38 整檔 sha256 相同；達到相同要一併
  對齊的三條原版規則：`0x1B8E7` 出售左移後第 8 格只寫旗標 0x80、item byte 留舊值
  （空格的 item byte 是殘值，佔用看旗標 bit7）；`0x1E529` 升級加在 `+0x37/+0x39`
  基礎值上（`BaseAP/BaseDP`）；反擊把攻方打倒時 `0x1562F 0x1B6B7→0x1AA1D` 的掉落給
  被打的單位（`awardDeathReward(u, tgt)`）。
- 交易 gate 的存檔項改比兩側酒店存檔後整份 FD2.SAV 的 sha256
  （`verify_chapter_parity.save_gate_entry`），重播端在輸出目錄放建構槽複本當可寫覆蓋層。
- **戰場覆蓋進 indexed composer（#28 關閉）。** 選取單位的狀態小窗（`0x18B84` 重繪加
  `0x18C6D`，可見游標 X `<7` 時在視窗 (156,5) 否則 (5,5)）、指令環（`0x1741C`／
  `0x179D5` 的四張 FDOTHER 圖示貼在走行結束畫面上，穩態偏移
  `[-0x23a0, 0x378, 0x3a8, 0x2ac0]`，環開著時不進 `0x122DC` 所以沒有游標白框）都由
  `FrameInput.SelectionOverlay` 在前景之後、HUD 之前疊進去（`nativeMapSelectionOverlay`）。
  攻擊選目標時的射程染色是 `0x18F6A` 的 `0x14818(x, y, out, row+0xc, row+0xb, 0)`
  寫進 composition byte+3（`NativePlayerAttackTargetField`；`+0xc` 是 flood 預算、
  `+0xb` 排除內圈），`0x115B6` 一回來（確認、取消、待命）`0x4DBFC` 就清掉。
  兩條連帶的原版規則：攻擊演出結束後 raw `+3` 回靜止值 0（r9 seq 132 起每個檢查點
  都是 0，面向目標只在演出期間）；`0x18A5F..0x18A72` 走過路（`0x4E1A6` 步數非
  0／0xff，經 `0x13488`）之後指令格一律不可選，只放過 raw `+7` 為 `0x12`／`0x13`／
  `0x22` 的單位，原地開環（`0x18B33`）沒有這一條（`nativeCommandAllowedAfterMove`）。
- **回合橫幅下的畫面（`0x1A3A2`，已證實）。** `0x1A30B` 在 `0x1F1CC` 之前用 `0x11EB0`
  把離屏地圖緩衝區（地形、單位、前景）搬到 VGA (4,4)，蓋掉左下 HUD，游標白框也不在
  裡面（r9 seq 636／913）；橫幅同步播完 AI 才動。重製端 `bannerT > 0` 期間走
  `ComposeNativeStepFrame`，`aiStep` 等橫幅結束；重播每個檢查點若橫幅進行中，對每個
  不同的（馬賽克步、字樣偏移）各出一張變體。
- **敵方回合的游標／鏡頭協定（#30 關閉；r10 收據 eip-trace `0x12CEA`，已證實）。** 敵方回合
  裡沒有獨立的鏡頭規則，全部是 `0x12D7B`／`0x12CEA` 把游標先 X 後 Y 逐格走過去，鍵盤
  處理器的安全帶帶著鏡頭；順序是：要走路的單位先聚焦自己（`0x13BA5`／`0x14203`）→
  `0x13488` 走行跟視圖（與玩家同一支）→ 攻擊前 `0x1548E` 再聚焦自己（`0x154AD`）與目標
  （`0x154DE`）→ 演出；指令路徑 `0x15311` 聚焦自己（`0x15360`）後在 range mode 下把游標
  移到選中的目標格（`0x153C2`）；有說話者的對話（`0x165AC`）聚焦說話者；敵方回合結束
  `0x1A7AB` 聚焦記錄 0。重製端 `aiFocusCursor`、`walkAnim.followView`；r52 起 seq 720 之後
  每個檢查點的 camera 逐點相同。`0x12CEA` 開頭的 `0x11CAC(0)` 讓聚焦結束時離屏地圖已是
  新鏡頭的畫面，重製端聚焦後補一次合成，見「2026-12-10 #342 敵方聚焦後的地圖重繪」。
- **END 回復標記與清除（`0x1A477`→`0x13512`、`0x13536`，已證實）。** 回復過的記錄 `+5`
  bit7 設起來（橫幅下畫成灰色，r10 seq 934），橫幅播完、敵方 AI 之前 `0x13536` 把全部
  記錄的 bit7 清掉；重製端 `ApplyNativeEndTurnRecovery`／`aiPhaseClearBit7Pending`。
  戰鬥若在敵方回合中結束，持續紀錄裡不會殘留這個 bit（否則酒店存檔 sha256 會差）。
- 行動收尾（`finishSuccessfulUnitAction`）把 raw `+3` 回靜止值 0：玩家攻擊（r9 seq 132）與
  敵方攻擊（seq 920→921）之後的檢查點都是 0。
- 重播的 `after_enemy_phase` 點只比行為不比畫面：它借用下一個動作的原版檢查點，
  那張圖是動作做完之後拍的（`verify_chapter_parity.frame_comparable`）。

重播端另有兩條與原版側驅動對齊的規則：`force_enemy_clear` 緊接在 END 之後時，
原版側是在敵方任何一個單位行動之前注入（r9 收據 seq 934→935 之間沒有 `0x13A9F`
入口），重製端也只推到敵方回合開始就清場；武器店 `shop_menu` 這一點比的是出售前
的金額（動作的 `gold_before`）。

- **酒店 `0x2FC85` 原生介面（#27 關閉）。** 酒店是商店框架的 hub 變體 0：`0x111BA` 載入
  FDOTHER 資源 13（LMI1 目錄、28 個條目，版面與資源 12 相同，沒有購買成功演出）、
  DATO `0x81` 店主頭像（表 `0x52659`：`[0x81,0x80,0,0x82,0x83,0x84]`）、提示文字 `0x249`、
  四個圖示（`0x2D669`／`0x2D7BD`）；服務 1 存檔（`0x30012`）進 `0x30550` 的四槽列表（與
  標題 LOAD 同一支繪製器，框是資源 13 條目 16），存完顯示文字 `0x294`「記錄儲存完畢！」；
  服務 0 是打聽消息（story 節點）、3 離開。重製端 `native_hotel_ui.go`（`nativeHotelMode`
  menu／slots／saved），戰役資料每章多一個 `hotel_chNN` 節點（`rumor` 欄位指向傳聞
  story），城鎮 0 號建築進酒店而不是直接進傳聞。2026-09-16當時的近似為傳聞播完回城鎮、服務2讀檔未接；已由2026-10-04的[#32主契約](../data/ida/fd2_hotel_load_20261004.json)取代。正式傳聞返回酒店；服務2查整備gate，成功讀檔後留在酒店顯示1DE，確認回24A及服務2，ESC才返回所載城鎮。
- **原版側 checkpoint 的撕裂與重播的 idle 相位。** oracle 的 checkpoint 若落在整幀
  memcpy（`0x373C4`）或 `0x11EB0` 視窗複製中間，PNG 會上半新、下半舊（r10 seq 892 的
  熊）；dosgolem `caa9ee8` 起 EIP 在這三段（含 `0x4E809` 馬賽克）裡時只延後 PNG、其餘
  狀態照舊拍，時間線不變（r13 逐點與 r10 相同）。重播端出 idle 變體時，`0x1297D` 在
  重繪開頭依 BIOS tick 可能先把相位 +1，設定的那一張就少掉；相位被推進就重設再畫
  一次（r55 前 seq 934 只差 idle 0 那一幀）。

第四章 r13／r58 的結果（原版側 r13 由 dosgolem `caa9ee8` 乾淨樹重生，逐點與 r10 相同）：
四個 gate 全過——行為、節點、交易（LOAD → 出口 → 五回合 → 增援 → 清場 → 戰後城鎮出售／
四棟建築／酒店存檔／祕密商店，單位、HP、回合、金額、鏡頭逐點相同，酒店存檔整檔 sha256
相同）與畫面（55 張逐像素相同，`after_enemy_phase` 不比畫面；seq 636／913 兩個 wait 與
seq 935 的 force_enemy_clear 原版 checkpoint 落在 `0x1A30B` 換手處理裡，依第五章定的
`oracle_mid_end_turn` 規則不比單位、回合與畫面，r57 之前這三點是在換手處理中途拍到
恰好相同才算過）。

2026-09-16當時尚未閉合：升級與 END 回復的圖示演出（#29；`0x1DA16` 在橫幅之前播完，checkpoint拍不到，這一章的樣本也沒有抽到升級幀）、酒店服務2讀檔與傳聞後回酒店。後兩項已由2026-10-04 #32有限閉合；#29的END演出已由本檔後方2026-10-04補充有限閉合；原第四章章收據範圍不變。

### 第四章最後一擊抽測與戰役工具列

第 4 回合末的事件 11 會追加第 2 群組四筆敵軍。劇本動作的 `camp: ally` 在原生生成路徑是回合事件的執行階段。陣營由 `map3_units.json` 的原始名冊決定，四筆原始陣營均為 0。未生成的群組不計入勝利。

Go 版以 `ch04-manifest.json` 登錄的章界存檔建立兩個受控狀態，分別在第 1 回合與第 4 回合事件後保留一名敵軍。最後一擊走正式玩家物理攻擊、死亡演出及戰果確認，兩案均到達 `town_ch05`。第 4 回合案例的最後一名敵軍來自第 2 群組。修改範圍包含回合、先前敵軍的 HP、最後敵人的 HP 與位置。這組結果涵蓋最後一擊與戰後入口。玩家回報的卡關原因是撤退獸人離場後仍被算在場上，見下節[第四章撤退離場與勝負判定](#第四章撤退離場與勝負判定)。

**READY，使用者確認的 Go 與 Rust 操作擴充。** 戰場工具列提供「關卡事件」。第一層顯示關卡目標、目前可讀的事件狀態，以及清場可能略過未觸發事件的提示。精確回合、座標及已定義的獎勵需再點開。資料取自當前戰鬥劇本與執行期狀態，動態條件由既有戰鬥規則處理。面板只讀取狀態，並攔截面板操作。

戰後城鎮工具列提供「祕密商店」直選。正式戰役圖中 23 個城鎮各有已驗證的店家連結；入口沿同一城鎮與店家交易節點，沿舊返回邊。只有整備或結局的節點沒有入口。這次 Go 解凍例外涵蓋兩項工具列操作。

重跑 Go 抽測時，將 `FD2_CH04_PROBE_SAVE` 指向 [ch04-manifest](../data/parity-slots/ch04-manifest.json) 登錄的唯讀建構槽，再於 Go 測試容器執行 `go test ./cmd/fd2 -run '^TestChapterFourLastPlayerAttackProbe$' -count=1 -v`。Rust Bevy 視窗已從首章存檔點開事件說明與細節，並從第 2 章城鎮直選祕密商店、瀏覽商品後返回。

Rust 祕密商店購買沿用上文 `0x1bb8c`、`0x1c142`、`0x2f4c6` 與 `0x2d516` 的插入、裝備、演出與扣款規則。先依隊伍加入順序編排收件者，裝備依職業的原生清單篩選。交易先在收件者複本驗證，購買演出結束後一起發布背包與金額，再播原生金幣滾動動畫。取消購買、金錢不足或背包已滿不扣款。選擇不立即裝備仍完成購買。

樣本使用[第 2 章酒店存檔](../data/parity-slots/ch02-manifest.json)。`chapter_two_secret_shop_purchase_and_save` 由 `FD2_SHOP_PROBE_SAVE` 指向該唯讀樣本，檢查消耗品、裝備的兩個選項、金錢不足、背包已滿及返回城鎮後寫入與重讀。

Rust 祕密商店的販賣沿用上文 `0x2f642..0x2f87c`。按隊伍加入順序選擇角色，再依原生八格物品欄中未設 `0x80` 的格位選物品。列表、確認和入帳使用原生道具表價格的四分之三，無條件捨去小數。販賣動畫結束後先入帳，金幣向上滾動結束後才移除所選格位並套用重算後的能力值。這段交易期間暫停寫入存檔，以免只保存入帳。成功、取消及空物品欄提示都回到原角色的選取位置。

Linux Bevy 的 `work/r6-secret-shop-purchase-20261123-r3` 從標題 LOAD 進羅德鎮、工具列直選祕密商店、購買藥草交給索爾及返回。只確認一筆扣款，金額由 1000 變為 990，原版存檔複本雜湊一致。重跑時在既有 `rust_r6_theme_window.sh` 的 `native-save` 命令加上 `FD2_R6_SHOP_PURCHASE=1`，沿用 [119 的第 2 章輸入與參考圖](../goal/119-goal-rust-bevy-rewrite-20261113.md#r6-標題讀檔槽與-hd-細框)。此樣本為 RUNTIME-E1。

`work/r6-secret-shop-sell-20261123` 沿同一條視窗路徑賣出索爾的一份藥草。只入帳一次，金額由 1000 變為 1007，返回羅德鎮後原版存檔複本雜湊一致。重跑時改用 `FD2_R6_SHOP_SELL=1`。同一酒店樣本的 Rust 回歸另驗證取消、空物品欄、售出已裝備的同款武器及存檔重讀。此切片為 RUNTIME-E1。

Rust 武器店、道具店與祕密商店共用四項服務。獨立裝備沿用 `0x2f883` 的名冊與物品面板，通過職業相容檢查後，在候選角色上重算能力並重建面板，兩者成功才發布。轉讓沿用 `0x2f8ea`，依來源角色、物品格及目標角色操作。目標欄位滿時不扣除來源物品。自己也可作為目標，物品移除後以未裝備狀態放回。兩項操作均不改金幣。

Rust 教會沿用 `0x2d7bd` 的四服務選單。角色狀態面板可切換到角色的指令清單。轉讓依原生八格旗標、復活依死亡旗標與職業費率、轉職依等級和分支表。復活扣款、恢復滿血並播放既有設施演出。轉職沿用分支的道具消耗與成長規則，更新持續隊伍。離開後沿章節的城鎮返回邊，沿用章界存檔契約。

教會抽測使用第 2、3 章酒店的原版存檔。將 `FD2_CHURCH_PROBE_SAVE` 指向唯讀存檔，再執行 `chapter_town_church_services_and_save`。測試以正式輸入走四項服務並重讀城鎮存檔。轉職情境把一名未轉職角色設為 20 級。這組樣本為 RUNTIME-E1，部分子面板離開時採直接切換。

### 第四章撤退離場與勝負判定

**READY，使用者 2026-11-26 確認的 Go 例外與 Rust 同步修正。** 玩家回報：第 4 章逃跑的獸人最後看不見，畫面上的敵人都打光了，戰役卻不會結束。

原版流程如下，位址都以 [`fd2-reference-files.json`](../data/fd2-reference-files.json) 登錄的 `FD2.EXE`（MD5 `b97caf22…`）為準：

| 步驟 | 原版位址與證據 | 等級 |
|---|---|---|
| 第 4 回合末事件 11 追加第 2 群組四筆，執行期記錄 24～27，identity 102，raw `+0x35/+0x36` 是各自的登場邊緣格 | `0x34565`；`remake/assets/maps/map3/map3_units.json` 名冊 17～20 | 已證實 |
| 四筆都帶死亡效果 2:12；任一筆倒下時，若事件狀態 16 為 0，就把 24～27 的低四位改成 7、播「好可怕！不玩了！」並把狀態 16 設成 1 | `0x345AB`、`0x345B9`、`0x345E0`；`remake/assets/scenarios/ch04.json` 的 `native_death_programs["2:12"]` | 已證實 |
| 模式 7 直接走向 `+0x35/+0x36`，同格後呼叫 `0x32975`，把 raw `+5` 整個 byte 寫成 1 | `0x13A9F` 模式分派、`0x13D60`；[11 的模式表](11-enemy-ai.md#單位行動模式的資料來源與分支2026-07-29) | 已證實 |
| 敵方三遍迴圈每個單位走完 `0x13A9F` 都呼叫章節處理器 `[0x51B19]`，`[0x53ECC]` 非零就停止迴圈 | `0x1D8A0`、`0x1D96C`、`0x1D9FC`；[`fd2_ai_unit_scan_disasm.txt`](../data/fd2_ai_unit_scan_disasm.txt) | 已證實 |
| 第 4 章走預設處理器 `0x205B4/0x205BE`：任一 raw `+6==0` 且 `+5 bit0` 清零的記錄存在就是碼 0，否則碼 2 | [25 §4](25-battle-event-system.md#4-事件原語handler-共用的條件--動作函式) | 已證實 |

所以撤退者走回登場邊緣後就離場，不再擋住勝利。最後一名撤退者抵達時，原版在同一個敵方階段就判勝負。撤退者要走幾回合，取決於擊殺第一隻獸人時其餘獸人離登場格多遠。

重製端原本只在抵達時寫 `NativeRecordByte5 = 1`。原生地圖呈現以 raw bit0 標成 `Inactive`（`remake/internal/battle/native_map_presentation.go`），所以撤退者消失；勝負判定 `State.Result` 經 `AliveCount` 看 `OnField`，撤退者仍算在場，戰役因此無法結束。

規格：

- 模式 7 抵達與死亡程式的 `mark_inactive` 共用同一個 `0x32975` owner：raw `+5` 寫成 1、同步原始執行期記錄、`OnField` 設為 false。HP 不變。Go 為 `battle.State.MarkNativeUnitInactive`，Rust 為 `State::mark_native_unit_inactive`。
- 模式 7 抵達的單位完成行動收尾後，立刻執行一次正式勝負判定，對應 `0x1D8A0` 等逐單位的章節處理器呼叫。判定沿用既有入口，章節自訂規則（`NativeResultRules`）、保護目標與預設全滅規則都照原樣生效，不為撤退另寫勝利條件。收尾若開了格子事件，等事件播完，由玩家回合開始時的判定補判。
- 失敗即關閉：抵達的單位不在執行期陣列裡時，記錄錯誤並停止敵方迴圈，不寫半套狀態。
- 範圍：所有寫入模式 7 的章節共用這條規則，不只第 4 章。其他敵方單位行動後的逐單位判定維持現狀，不在本次修正範圍。

會讓敵人撤退離場的來源（劇本與 FDFIELD 名冊盤點，2026-11-26）：

| 章 | 來源 | 撤退者 | 修正前 |
|---|---|---|---|
| 4 | 死亡效果 2:12（任一獸人倒下） | 記錄 24～27 | 預設規則看 `OnField`，會卡 |
| 5 | 死亡效果 2:19（首領倒下，「糟啦！首領被打倒了！快逃啊！」） | 記錄 7～36 | 會卡 |
| 5 | 第 8 回合事件 17 | 記錄 48～51 | 會卡 |
| 11、16、19 | 名冊模式 5：抵達事件格後 `+0x34` 寫成 7，再走向邊緣的 `+0x35/+0x36` | 25、2、3 名 | 沒在逃走前打倒就會卡 |
| 13 | 名冊模式 5，同上 | 10 名 | 自訂規則看 raw bit0，不卡；判勝延到下個玩家回合 |
| 15 | 名冊開局模式 7（地圖 14 名冊 58～61） | 4 名 | 同上 |

第 6 章 `mark_inactive` 與第 9 章 `record_bytes` 的 `+5=0` 重新登場原本就同步 `OnField`；劇本沒有其他直接寫入 `+0x34` 低四位 7 或 `+5 bit0` 的動作。

驗收：

- Go `TestAIStepMode7DepartureEndsBattleWhenNoEnemyRemains`：撤退者抵達後 `OnField=false`、raw `+5=1`、HP 不變，同一敵方階段得到 `win`。同一測試放回修正前的提交會失敗，失敗訊息是 `onField=true byte5=0x1`，與玩家回報一致。
- Go `TestMarkNativeUnitInactiveLetsDepartedEnemyStopBlockingResult` 與 Rust 同名移植測試核對原始記錄同步與 `Result`。
- Go 黃金資料工具 `fd2-golden-rules-int` 與 Rust `golden_rules_int` 的無頭驅動同步改寫，兩邊逐步比對。
- Go `TestChapterFiveBossDeathRetreatEndsBattleProbe`：`FD2_CH05_PROBE_SAVE` 指向 [ch05-manifest](../data/parity-slots/ch05-manifest.json) 登錄的建構槽，首領 HP 改成 1 並移到索爾旁，以正式玩家攻擊打倒，其餘不在撤退範圍的敵軍 HP 歸零，之後只按 END。29 名撤退者在第 2～6 回合陸續離場或被友軍擊倒，第 6 回合敵方階段最後一名處理完即判勝，回合不推進，接著進 `postbattle_ch05_persist`。同一測試在修正前的提交失敗於「已離場的撤退者仍算在場」。層級 RUNTIME-E1。
- 原版重現走修改路徑，不是 `PLAYER-E2`：dosgolem `f5be010a`、固定第四章建構槽，計畫為 `docs/data/parity-plans/ch04-orc-retreat-r1`～`r4.jsonl`。擊殺獸人 27 全程正常鍵；其後以 `hp_lock` 暫保索爾與撤退者、`force_enemy_clear` 清掉其餘 camp 0，解除鎖定後只按 END。r1 索爾陣亡、r2 未擊倒目標，兩份保留為失敗樣本。r3 第 6 回合擊倒 27 後，24～26 的 raw `+0x34` 變成 `07`，往各自登場邊緣移動，一個敵方階段沒有抵達，`+5 bit0` 仍為 0，戰鬥繼續。r4 只按 END：第 7 回合敵方階段 24、25 抵達即 `+5=0x81`，最後一名 26 抵達 (0,18) 後的下一個觀測點已是戰後對白，回合仍為 7，沒有玩家階段介入，接著進戰後城鎮。原版在最後一名撤退者離場的當下判勝，與本節規格一致。收據摘要見 [`ch04-orc-retreat-r4.json`](../data/ui-traces/ch04-orc-retreat-r4.json)。
- Rust 章重播對拍（RUNTIME-E1，修改路徑）：同一建構槽、同一 r4 計畫，原版以 dosgolem `f5be010a` 加 `0x13A9F,0x1E54A` 追蹤重跑（r5），Rust `test_chapter_parity_replay` 依原版收據重播 91 筆檢查點無分歧。重播照原版綁定鎖血，第 7 回合 END 後的敵方階段當場判勝、回合不變，經戰果確認抵達 `town_ch05`；`end_turns_until_town` 在重製端核對這一點。

## 第五章章工作單元：回合事件處理器與敵方回合順序（2026-09-16）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 4
--levels-per-chapter 6`（manifest `docs/data/parity-slots/ch05-manifest.json`，名冊 7 人，
ch04_post 的 join char 10 已套用）。正對照：與第四章對拍實跑寫出的酒店存檔
（`work/parity-slot-ch04/remake-r55/FD2.SAV`，與原版逐 byte 相同）比，89 處差異全部是
升級政策（每章 +6 級）、實際擊殺經驗、掉落物品、出售、三名倒下單位的 `+5` 與戰場
座標殘值。合法性檢查 `docs/data/parity-plans/ch05-slot-load.jsonl`：LOAD 進城鎮、五棟建築
探法與第四章相同。

這一章原版側新踩到、重製側因此改掉的東西：

- **回合事件處理器不只有 spawn（已證實；#33）。** 第五章 map 4 的四筆回合事件
  （`turn_events.json`）：第 3 回合 event 14 `0x345EA` ＝ `0x3419C(0x25..0x28, 0)`、
  `0x3419C(0xD..0x18, 0)`、對白 text 3；第 4 回合 event 15 `0x3462E` ＝ `[0x51A83]=0`、
  `[0x53AFA]=1` 下 `0x10B4E(2)` 登場友軍 group 2、`0x135DD(0xE,0)` 鏡頭、`0x1366A(0x17)`
  演出、`0x134E4` 姿勢歸零、`0x3419C(7..0xC, 0)`、`0x3419C(0x21..0x23, 0)`、對白 text 4；
  第 7 回合 event 16 `0x34696` ＝ `0x10B4E(3)` 敵軍 group 3、對白 text 5；第 8 回合
  event 17 `0x346C8` ＝ `0x3419C(0x30..0x33, 7)`、對白 text 6、`0x1366A(0x18)`、對白 text 7。
  第四章 event 11 `0x34565` 也是 `0x10B4E(2)` 加對白 text 2。這些與死亡效果型態 2 是
  同一張全域事件表 `0x51B91`，所以轉寫進 `tools/extract_native_death_events.py` 的
  `EVENTS`（逐條指令核對、覆蓋檢查），由新的 `tools/sync_native_turn_events.py
  --chapters 4,5` 降成劇本動作（`native_death_op ai_mode_range`／`range_zero`、
  `spawn_group`、`pan`、`native_acting`、`reset_pose`、`dialogue` 帶 `native_dialogue_ref`），
  每個動作帶 `native_event_id` 與該列 `camp`（phase selector）。當時其餘 57 筆回合事件仍是
  gen_campaign 的 spawn 版本，逐章推進時逐章轉寫（#33）。這是當時快照，現況以[58](58-fd2-exe-re-coverage.md)頁首與遠端Issue為準。
- **`0x1A30B` 的順序在重製端照做（已證實）。** 友軍 AI（`0x1D80B`，raw `+6==1`）在
  ENEMY PHASE 橫幅之前；橫幅 → `0x13536` 清 bit7 → `0x1A813(0)` selector 0 事件 →
  敵軍兩遍。重製端 `beginEnemyPhase` 先設 `aiAllyPhasePending`，`aiStep` 以
  `NextAllyAIPlan`（只掃 pass 0）跑完友軍才 `showBanner`，橫幅後 `aiPhaseSelector0Pending`
  跑 selector 0 的可編輯事件，事件（對白、鏡頭、演出）進行中 AI 不動。第四章沒有
  friendly NPC 也沒有 selector 0 事件，順序改了收據不變（r57 仍 57 張全過，且第 4 回合
  event 11 的四句對白現在會播）。
- **驅動端（`tools/dosgolem_oracle_drive.py`）**：`MAP_LIMIT_X` 從 31 放到 63（map4 寬 39，
  敵人在 x=37 時 `in_battle` 誤判不在戰場，`resume_battle` 一路送 enter 穿進指令環）；
  `sweep_round` 加 `stop_on_auto_end`（全員行動完自動換手就不再送 END，舊計畫不受影響）；
  `force_enemy_clear` 之後第一個按鍵就可能觸發勝利判定（游標 enter 沒開系統選單、直接
  進戰後對白），改用 `await_ui` 的推法把對白推到城鎮。計畫每回合之後先 `await_ui cursor`
  再看回合數：第五章敵方 30 隻，敵方回合比 `sweep_round` 內建的過場預算長。
- **勝負判定不等未登場的援軍（已證實）。** 原版 default handler `0x205b4／0x205be`
  只掃記錄表 `[0x53a45]`：任一 raw `+6==0` 且 `+5 bit0` 清的列存在就是 0，否則 2；還沒被
  `0x10B4E` 追加進表的群組不在判定裡。r5 在第 5 回合清場時第 7 回合的 group 3 還沒登場，
  原版當回合就進戰後對白。重製端 `State.Result` 拿掉 `PendingCount(Enemy)==0` 的條件，
  `PendingCount` 只供戰前資訊與測試觀測。
- **戰後 handler 的 slot frontier 要用實跑的記錄數（已證實）。** `ch04_post.json` 的
  `runtime_context` 原本寫 50（那是 FDFIELD map 4 的 roster 筆數，含永不登場的 group 255），
  實跑的記錄表是 42（7 人名冊＋戰前事件登場的角色 10）→ 48（第 4 回合友軍 group 2 六筆）→
  52（第 7 回合敵軍 group 3 四筆），改成 `slot_counts [42, 48, 52]`，layout 的 slot 41 在最小
  frontier 之內。
- **`0x11506` 戰後同步照抄 `+2／+3`（已證實）。** 存檔逐 byte 比對只差 9 處：七筆名冊的
  `+3` 是戰後 layout `0x233c6` 寫下的朝向（2,2,2,3,3,1,1），角色 10 的 `+2` 是 `0x11019`
  的 FDICON 快取槽 13（第 14 個鍵）而不是 runtime 索引 41。`syncPartyFromBattleRecords`
  不再把 pose 歸零、也不再用 runtime 索引蓋掉 `MapSelectorSlot`；第四章的存檔（+3 全 0、
  +2 = 0..6）是這條規則在沒有 layout 且快取槽剛好等於索引時的特例，r58 重跑仍相同。

第五章 r5／remake-r5 的結果：四個 gate 全過——行為（65 個動作、66 個比對點，seq 789／
1156 兩個 wait 落在換手處理裡標 `oracle_mid_end_turn`，其餘逐點相同：LOAD → 出口 →
第 1、2 回合 END → 第 3 回合 8 個單位移動待機（event 14 改 AI 模式）→ 第 4 回合友軍
group 2 登場、鏡頭、演出、四句對白、兩次攻擊（亂數字組同步）→ 第 5 回合
`force_enemy_clear` 27→0 → END → 戰後對白 → 城鎮 → 出售 2000→2037 → 五棟建築 →
酒店存檔 → 教會 ctrl-f5 祕密商店）、節點（68 個原版介面狀態序列相同）、交易（金額逐點、
酒店存檔整檔 sha256 `af82ccb4…` 相同）與畫面（58 張逐像素相同）。收據
`docs/data/ui-traces/parity-ch05.json`，台帳 `docs/data/parity-campaign-progress.json`
第五章 `passed`。未抽到：第 7、8 回合的 event 16／17（group 3 登場與 text 5–7 對白）、
法術與物品指令、商店買入（驅動端沒有這三種指令）；升級幀同第四章（#29）。

## 第六章章工作單元：selector 2 回合事件、記錄 8 守衛與戰後 spawn（2026-09-16）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 5
--levels-per-chapter 6 --seed 4`（manifest `docs/data/parity-slots/ch06-manifest.json`，名冊 8 人，
ch02_post join 2 與 ch04_post join 10 已套用）。正對照：與第五章對拍寫出的酒店存檔
（`work/parity-slot-ch05/remake-r5/FD2.SAV`，與原版逐 byte 相同）比 103 處差異，其中七人是
升級政策（每章 +6 級）、實際擊殺經驗與出售；瑪琳（char 10）是另一種形狀：原版的持續記錄
來自第五章戰場的 FDFIELD NPC 記錄（Lv6、物品 0x35／0x25）經 `0x11506` 抄回，r5 實跑中她還
陣亡了（`+5=1`、HP 0）；建構槽用 join 建構器的靜態表建她（Lv8、物品 0／1）且存活。這是槽
工具對「先以 NPC 登場、戰後才 join」的角色的已知偏差，記在收據 limitations，不影響原版與
重製同槽對拍。合法性檢查 `docs/data/parity-plans/ch06-slot-load.jsonl`：LOAD 進普里茲港、
五棟建築探法與第五章相同。

這一章原版側新踩到、重製側因此改掉的東西：

- **第六章的回合事件全是 selector 2（玩家輸入前），且兩個帶守衛（已證實；#33）。**
  map 5 的三筆回合事件：第 5 回合 event 20 `0x347B1` ＝ 對白 text 1；第 10 回合 event 21
  `0x347D9` ＝ `0x3453E(8)` 記錄 8 的 `+5 bit0` 清才播對白 text 2；第 15 回合 event 22
  `0x34819` ＝ 同一守衛，`0x10B4E(1)` 登場敵軍 group 1（13 筆）＋對白 text 3。記錄 8 是
  名冊 8 人之後的第一筆 FDFIELD 單位：敵方小隊長（portrait 77，`(9,8)`）。轉寫進
  `extract_native_death_events.py`（新守衛 `guard_active`，when 降成 `any_active [8, 8]`），
  `sync_native_turn_events.py --chapters 4,5,6` 降成 `turn_ch06_e20_t5`／`turn_ch06_e21_t10`／
  `reinforce_ch06_e22_t15`，每個動作帶 `native_when`；重製端 `finishNativeTransientPlayerPhase`
  在 PLAYER PHASE 橫幅後、玩家輸入前跑 selector 2 事件，`startBattleEvent` 對每個動作判
  `NativeWhen`。
- **group 3 不在開局（已證實）。** `ch05_post` handler 的 `0x10B4E(3)` 在戰後才登場 group 3
  （own portrait 13，之後 join char 13）；r1 的 battle_start checkpoint 記錄表是 33 筆
  （8＋21 敵＋4 友軍），gen_campaign 只扣回合事件的群組，沒扣戰後 handler 的。`ch06.json`
  `initial_groups` 改成 `[0]`，加 `runtime_append_groups`；`ch05_post.json` 的
  `runtime_context` 從 FDFIELD 筆數 40 改成實跑 frontier `slot_counts [33, 46]`（第 15 回合
  group 1 登場後 46），`spawn_groups {3: 1}` 不變。`battle_ch06` 補 `native_map_view`
  （r3 seq 77 battle_start：camera `(5,18)`、cursor `(14,22)`、visible `(9,4)`、range_mode 1）與 HUD
  `display_gate_b 1`。
- **dosgolem 指令缺口：`add al, imm8`（`50a3b47`）。** r1 在第 2 回合敵方回合停在
  `0x1E282 add al, 2`（升級成長列 `0x1E249` 迴圈的另一分支）。用 capstone 線性掃 code 段
  盤點 AL／eAX 對立即數的 ALU 家族：只缺 `04` ADD（5 處）、`2C` SUB（4 處）、`34` XOR
  （2 處），都沒有 prefix；ADC／SBB 沒出現，不接。
- **重播端核對祕密商店的 chord。** `secretShop` 把驅動端的 chord 名稱換成掃描碼
  （shift `0x54`、ctrl `0x5E`、alt `0x68` 起）與節點 `native_secret_gate.scan_code` 比對，
  原版側按錯鍵重製端不再用自己的資料開門。往王城的途中是酒店前 Alt+F6（`0x6D`）。
- **佈陣格跟著槽位，不跟著角色（已證實）。** LOADCH 之後 FDFIELD 佈陣格 i 對到 runtime 槽 i
  （隊伍依持續記錄順序），r3 seq 77 槽 1 悠妮站 `(7,23)`。`filterScenarioParty` 只壓縮隊伍，
  `reorderScenarioParty` 只重排隊伍，`DeployCells` 不動。
- **HUD 小窗只在 0x1AD2A 真的畫時前進（已證實）。** anchor 在 `0x1ACF3` 內，受 `[0x51AAB]`
  閘 A 與 `[0x51AAC]` 閘 B 守；游標處理器 `0x11B48`／`0x11B9B`／`0x11BFA`／`0x11C59` 只在鏡頭捲動
  或 `[0x51A83]!=0` 時重繪；移動確認 `0x18A14` 把 `[0x51A83]` 清 0 → `0x12CEA` 走回 → `0x18A2E`
  設回 1；`0x1A30B` 前後把閘 B 清 0（`0x135B4`／`0x135D4`、`0x1726B`／`0x17277`）。重製端
  `NativeMapCursorStepRedraws`、`AdvanceNativeMapHUDAnchor` 兩個閘、`endTurn` 清閘 B、
  `finishNativeTransientPlayerPhaseInput` 設回。hud-probe 證實 `0x1AD3C` 在這條路徑不觸發。
- **ACTING 槽超出已登場筆數但在 96 筆配置內是原版 no-op（已證實）。** `0x232c2` 的
  act 27 在記錄表只有 34 筆時對槽 34 動作，原版對未登場的記錄改 byte 沒有可見結果；重製端
  `nativeRuntimeRecordCapacity = 96`，超過才失敗即關閉，未登場只留 log。
- **待機也要先重播游標鍵。** r3 seq 1443 的待機把游標移了幾格才按下，`stayUnit` 先
  `replayCursorKeys` 再確認，否則鏡頭在待機後差一格。
- **`battle_start` 的 `native_map_view` 要抄 battle_start 那張 checkpoint。** 抄到戰中
  checkpoint 會讓第一張差 3.5 萬像素。
- **敵方法師的強化 `+0x22` 每回合遞減，歸零才會再施放（已證實；#36）。** 原版 `0x1A866(0)`
  在敵方 AI 前把 +0x22..+0x27 各減 1；指令 17 在 `0x15B77` 每個 `+0x22==0` 的目標加 3 分，
  `0x1D8BA` 預選遍要 `[0x53C23]>=6`（至少兩個未強化的友軍）才在第一遍施放。原版 r4：
  記錄 19／20 第 1 回合各對 7／9 個目標施放（`0x227C1` 每目標一次擲骰決定持續 2..5），之後
  第 3、5、6、7、9 回合再放，MP 35→1；第 5 回合記錄 15 的 +0x22 歸零、AP 93→80。重製端從
  城鎮正常進戰場時沒有 saved runtime raw 投影，`beginNativeTransientPhases` 整段被跳過，
  +0x22 永遠不減，第 4 回合起 19／20 沒再施放、第 11 回合 MP 還夠多放一發指令 0
  （r8：18 個 `ai_order` 分岔、(10,17) HP 98 對 40）。修法：`AdvanceNativeTransientPhaseTyped`
  走同一個 `sub_1A866` 三段順序只寫 typed 欄位，到期的單位用
  `NativeShopEquipmentRecordForUnit`＋`ApplyNativeRuntimeEquipmentRecalc` 從基礎攻防＋裝備重算
  `+0x48..+0x4E`；`nativeTransientSweepAvailable` 在名冊每筆都有 raw +5／+6 時就跑。
  重製端仍把 selector 1／0 合併在友軍 AI 之前掃（原版 selector 0 在橫幅後），敵方單位的
  +0x22 不受影響。
- **指令 0／4 的命中、傷害與演出亂數是同一條 `0x4E893` 序列（已證實；#36）。** r4 用
  `FD2_ORACLE_EIP_TRACE=0x13A9F,0x1E54A,0x4E893` 拿到每次擲骰的呼叫端：指令 4（seq 1451）
  是 `0x269D3` mode 0 六次 `0x26A5A` → `0x1C7F2` 命中 → `0x1C86E` 傷害 → 目標 12 張畫格裡
  mode 5 的六槽重置 `0x26BCD` 與 marker 抖動 `0x2AF45` 交錯，共 18 步；指令 0（seq 114）是
  `0x1C7F2`、`0x1C86E`、七次 `0x2AF45`（mode 5 在 counter 到 9 的七步各回傳 1）；未命中
  （seq 1013）走 `0x2ADFE→0x2AF61` 分支，mode 5 照叫但不看回傳，只有 `0x1C7F2` 一步。
  `0x2AF40` 的餘數是畫面抖動 `1 - rng%3`。前段 `0x2AC8E` 與尾段 `0x2B1B6` 不看回傳，
  沒有抖動。重製端 `figani.WalkNativeCommand5RNG`／`WalkNativeCommand0RNG` 先走一遍純亂數序列
  在正確的位置擲 `0x1C75E`（`PlanNativeCommandDamageWalk`／`PlanNativeAICommandDamageWalk`
  的 `NativeCommandDamageRNGWalk`），畫格合成用同一序列重放並核對，`plan.RNGAfter` 是整段
  演出結束時的全域亂數。同一份收據的傷害從 36 變 39（原版 39）。多目標時每個目標在自己的
  mode 3 之後才擲（`0x2B114`），過場畫格只有 handler 重置，還沒有多目標樣本。指令 1、2、3、
  5（同 handler 家族，已接）、6、7、8 的 marker 抖動與 handler 內部亂數還沒逐一用收據核過。

結果：原版側 `work/parity-slot-ch06/sample-r4`（dosgolem `50a3b47`，1713 個 checkpoint，與
sample-r3 的 232 個 AI 入口與酒店存檔逐 byte 相同），重製側 `remake-r11`，收據
`docs/data/ui-traces/parity-ch06.json`：行為、節點、交易（酒店存檔 sha256 相同）、畫面
（58 張）四個 gate 全過，`ai_order` 分岔 0。第四章 remake-r60、第五章 remake-r7 用同一份
程式重跑仍過。限制：瑪琳的建構槽偏差（上述）；event 22（第 15 回合）沒抽到；玩家沒放法術／
沒用物品／沒買；第 1–9 回合守位不攻擊。

## 第七章章工作單元：格子事件分派、掉落訊息與 step_into（2026-09-16）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 6
--levels-per-chapter 6`（manifest `docs/data/parity-slots/ch07-manifest.json`，名冊 9 人）。正對照：
與第六章 remake-r11 寫出的酒店存檔比，差異全在已知類別——升級政策（每章 +6 級，含指令位元）、
座標 +0..+2、索爾出售後的物品欄位移、金幣 2000 對 2037、瑪琳 Lv14／HP100 對 Lv8／陣亡、貝克威
Lv8 物品 00／81 對 Lv9 物品 2d／87／c1（後兩位都是 join 建構器靜態表對「先以 NPC 登場」角色的
已知偏差）、檢查碼。合法性檢查 `docs/data/parity-plans/ch07-slot-load.jsonl`（LOAD 進往王城的途中、
五棟建築）。

這一章原版側新踩到、重製側因此改掉的東西：

- **格子事件（selector 0）每一步都記、行動收尾才分派（已證實；推翻「只有向左踏入」）。**
  `0x13488→0x1300D` 每提交一格就在 `0x13175` 以新座標呼叫 `0x13A44(x, y, 0)`，事件 id 記進
  `[0x51A8F]`；玩家行動收尾 `0x1198A`（在章節處理器 `[0x51B19]` 與 `0x13565` 之後）、AI 三遍
  `0x1D855`／`0x1D94C`／`0x1D9DC`、自動行軍 `0x1712D` 才以行動單位為引數呼叫全域事件表
  `0x51B91` 的那一項並寫回 0xff；玩家選取單位開始行動（`0x188BF`）先清成 0xff。r2 收據：騎士
  直線向上走進 (12,15)，指令環開著時（seq 179）記錄 9..27 的 `+0x34` 沒變，待機收尾後（seq 181）
  低四位全清 0；r5 再證一次：蓋亞從 (13,17) 向上走進 (13,15) 後攻擊，攻擊收尾（seq 990）才清。
  重製端 `noteNativeFieldEventStep`（走行每一步只記）＋ `dispatchNativeFieldEventPending`
  （`finishSuccessfulUnitAction` 分派 mode-range 家族與 event62；有規則但閘門沒過就回，沒有
  owner 的 id 失敗即關閉）；`native_field_event_rules.json` 加 map6 event 26
  （`0x3499B`：觸發單位 `+6 != 0` → `0x3419C(9,27,0)` → state16=1）。
- **event 25 轉寫（已證實）。** `0x34924`：`state16==1` 守衛 → `0x10B4E(2,1)` 登場 group 2
  （slots 34..43，最後一筆是凱麗 identity 12、`+6=1`）→ pan (16,10) → ACTING 30 → text 2 →
  state17=1；`extract_native_death_events.py` 逐動作帶 `when={"state_eq":[16,1]}`，
  `sync_native_turn_events.py` 降成 `reinforce_ch07_e25_t10`。第 10 回合的回合事件列第三個 byte
  是 selector 0（敵方 AI 前），所以第 10 回合玩家階段踏格也來得及。
- **擊倒掉落是同步對話，不是文字條（已證實）。** `0x1AA1D` 物品型態 0：`0x1AC88` 把 item+0xB5
  寫進 `[0x53AD9]`（FFFC 名稱來源）→ `0x1956B(killer+7)` 開對話格 → `0x15F84(buf, 0x1B0,
  0xA9F23, 320, 205, 76, 74, 19, 1)` 寫「從敵人身上，得到 FFFC！」→ `0x1BB8C` 放進第一個空格
  （-1 才走 `0x1AA56` 滿欄流程）→ `0x16559(0)` DATO 第 0 幀 → `0x16C57(0)` 等任一鍵 → `0x1AB6A`
  `0x196CB` 五幀關框並復原；金錢型態 1 同路走 0x1B3（FFFA 金額）。原版側 attack_result 的
  checkpoint 就停在等鍵處（r3 seq 389、r4 seq 279／968，ui=dialogue），驅動端接著送 enter
  才回游標。重製端 `native_death_reward_message.go`：`grantNativeDeathReward` 只排訊息，
  `finishSuccessfulUnitAction` 先播（`ComposeNativeDeathRewardMessageFrame` 在
  `ComposeNativePreparationConfirmationDialogue` 上寫 0x1B0／0x1B3，開框
  `NativeClassListOpeningFrames`、等鍵、關框 `NativeClassListClosingFrames`）再回來收尾；訊息
  期間 `Update` 不進 AI 與玩家輸入；重播端在等鍵處拍 attack_result 再按鍵，AI 回合裡的反擊
  擊倒由 pump 代按。`g.msg` 的 `battle.reward.*` 文字條不再用。
- **指令 13～16 的回復量走原版亂數（已證實）。** r4 seq 603 追蹤：敵人 21 對敵人 12 放指令 13，
  整個行動只有一次 `0x4E893`，呼叫端 `0x1C965`（`0x1C916` 內）、eax=63=70*9/10；rng 45295%100=95
  → 63+6=69。重製端原本用 Go `rand`（+67，差 2 HP 一路帶到清場），改成
  `ExecuteNative(AI)CommandHealNative`／`ApplyNativeCommandRestoreNative`：每個目標走一步
  `fdother.NativeRNGStep`，玩家與 AI 同一條序列。
- **戰鬥開始第一次重繪就套 HUD anchor 規則（強推論）。** battle_ch07 的 `native_map_view` 可見游標
  (2,7)：row>5 且 column<3，原版 seq 60 小窗在右側；重製端只靠上一場繼承的 anchor 1 畫在左側
  （4617 px）。`materializeNativeMapRuntime` 末尾對初始可見游標跑一次
  `AdvanceNativeMapHUDAnchor`（閘門都開才動）。前六章的初始可見游標都不落在會翻邊的格，所以沒
  露出來；直接的 `0x1AD2A` 進入追蹤還沒拿（記在 limitations）。
- **dosgolem：`0A`／`32` r8, r/m8 的記憶體形式（f57c23d）。** `0x1D7FF or bl,[esp+edx]`（升級學指令
  時把 record+0x1a+idx 的位元設起來）帶 SIB；舊 0A 只手寫 mod=01 非 ESP 基底一種形狀。r5 第 8 回合
  升級停在這裡；0A／32 改走 `decodeAddress32`，和 02／22／2A／3A 同路。

原版側驅動端（`tools/dosgolem_oracle_drive.py`）新指令：`move_unit`（`to`／`to_any`／`toward`：
`toward` 用重製端 `remake/assets/maps/mapN/map.json` 成本格加當下敵我位置估可達集合——敵格不可進、
敵格四鄰進了預算歸零（0x80）、同組占位格可穿不可停——依「離目標最近」排候選，估錯仍由原版裁決）、
`step_into`（還沒行動的單位裡第一個估得到走進指定格之一的踏進去待機，誰都走不到就不動）、
`sweep_round` 的 `skip_indices`；移動力讀記錄 `+0x3b`（範本 mv 6，實際多數 4）。四輪計畫：
r2 騎士第 3 回合先衝踏格、第 6 回合陣亡；r3 守到第 7 回合，走廊被 10 個 mode 0 敵人塞滿，騎士到第
10 回合都走不到 y=24；r4 第 6 回合起接戰、騎士 toward，在 (13,22) 被三個敵人的鄰格圍住四回合；r5／r6
全隊北上、瑪琳與貝克威留守、第 4 回合起接戰、第 7 回合起 step_into——蓋亞第 5 回合接戰時就踏進
(13,15)。

這一章重製側重播（remake-r7）對 r6 收據逐點看過之後又改掉的東西：

- **mode 0 的 `0x14121` 只在真的走了才算數（已證實）。** `0x14121` 以 mode 2、預算 0x1C 從行動者
  出發做阻擋格搜尋（`0x145CD` 標對立單位 0x40／四鄰 0x80，最後一次被接受的阻擋格勝出），有結果就
  `0x14B78` 往那一格規劃；`0x14B78` 只在 `0x4E1A6` 回傳的路徑長度非 0 時才 `0x13488` 走行並回 1，
  `0x14121` 也只在那時回 1；回 0 時 `0x13A9F` 的 mode 0 分派（`0x13B0F`）接著呼叫 `0x13E9C`（最近
  的對立單位，嚴格較小、同距離取先出現的記錄）再規劃一次。r6 第 7 回合記錄 23 在 (13,11)：阻擋格
  是 (14,32) 的貝克威，長路徑第一步 (13,12) 是零預算格（鄰索爾與記錄 3），落點回到原格，原版改以
  索爾 (12,12) 為目標走到 (12,11)；重製端原本把「不動的計畫」直接回傳，記錄 24／27 跟著錯位，
  第 7 回合起所有點 `units_differ`。`nextNativeAIModeFallbackPlan` 改為落點在原格就走最近對立單位
  （mode 1 沒有這條後備，維持不動）。原版側之後跑 `FD2_ORACLE_EIP_TRACE=0x4E1A6,0x14B16` 可以
  直接對 `(start, budget, dest)` 序列，這一輪是用 r6 的前後 checkpoint 與 Python 重跑 DFS 定的。
- **掉落金錢在關框之後才加（已證實）。** `0x1AB95` 型態 1：`[0x53AE1]=金額` → `0x15F84(0x1B3)` →
  `0x16559(0)` → `0x16C57(0)` 等鍵 → `0x196CB` 關框 → `0x1ABF8` `add [0x53BF3], eax`。r6 seq 1304
  的 attack_result 停在等鍵處時金幣還是 2000，重製端在結算時就加成 5500，交易 gate 紅。
  `grantNativeDeathReward` 型態 1 只排訊息，`acknowledgeNativeDeathRewardMessage` 關框的 after 才加。
- **掉落訊息的底圖上攻擊者還沒變灰、姿勢已靜止（已證實）。** `0x18890` 的 handler 裡 `0x1AA1D` 在
  `0x13512` 設 bit7 之前；`0x134E4` 則在每個行動收尾（`0x13E77` 的 AI 合流、`0x1566A` 攻擊路徑、
  玩家 `0x18890`）對全部記錄逐筆 `+3 = 0`（r6 seq 633 攻擊者未灰、正面；seq 1836 升級對話底圖
  攻擊者已灰、正面；seq 1962→1963 凱麗 ACTING 30 留下的 pose 3 被敵方第一個行動收尾歸零）。重製端
  的結算一開始就設 bit7，訊息底圖以 `composeNativeMapFrameBeforeActed(actor)` 暫時拿掉；
  `finishSuccessfulUnitAction` 開頭 `resetAllNativeMapPoses`。「升級對話底圖仍面向目標」是 r4 seq
  968 看錯，checkpoint 的 raw +3 一直是 0。
- **升級對話底圖的 idle 相位（重播端）。** `0x1E292` 的對話框底圖是 `0x11CAC` 開框前那一次重繪，
  單位 idle 相位跟那一拍的 BIOS tick 走；重播端原本只出嘴型×箭頭變體，框上方敵人的 idle 幀對不上
  （seq 932／1022／1747，1600–1900 px）。`rebaseNativeLowerDialogueFrame` 把框外（x 5..314、
  y 112..197 之外）換成 idle／LUT 相位變體的整幀。
- **升級把 +0x42／+0x46 一起改（已證實）。** `0x1E529` 直接加在記錄的 word 上，HUD 小窗 `0x1AE8E`
  比 `+0x40` 與 `+0x42` 選數字底色（不等用 #0x2A 綠字），重製端 `MaxHP` 升了 `NativeRecordWord42`
  沒跟（蓋亞 314/328 畫成藍字，seq 1152／1286／1511／1690／1874）；AI 評分記錄的 `+0x42` 也是它。
- **JOIN 記錄沒寫到的 byte 是那一格 LOAD 時的殘值（已證實）。** `sub_112A5` 只寫 +5..+0x16、+0x18、
  +0x1a..+0x21、+0x31=0xff、+0x37.. 與裝備重算欄位；+0..+4、+0x17／+0x19（空物品格的 item byte）、
  +0x28..+0x30、+0x32..+0x36、+0x3d 留在持續名冊記憶體裡原本的值，而 `0x10010` 是整槽還原的，
  count 之後那一格就是槽裡的 bytes（新開局全 0）。凱麗（ch06_post JOIN12，場上是 `+6==1` 的友軍，
  `0x11506` 不抄）存檔裡這些 byte 全是 LOAD 進來的殘值；瑪琳（第五章）與貝克威（第六章）JOIN 之後
  以我方身分打過仗，`0x11506` 把場上記錄整筆抄回，殘值被 FDFIELD 登場的零初始記錄蓋掉。重製端
  `MaterializePersistentRecordOn(residual)` 疊在殘值上、`Unit.NativeJoinPersistentPending` 在戰後
  同步前擋掉 x／y／+0x34..+0x36／+0x3d／死亡效果 +0x32..+0x33 的覆寫；三章酒店存檔 sha256 全同。
  當時 `fd2-chapter-slot` 建槽工具整筆覆寫；2026-10-01 已接回殘值建構。較早
  「真實 ch01→ch02 存檔那一格是 0，結果相同」的解釋已由下方勘誤反證。由建構槽
  LOAD 的實跑，重製端下一章讀到 x=0xe8 這種殘值要能容忍，還沒驗。

- **selector 0 的暫時狀態掃描搬到橫幅之後（已證實的順序）。** `0x1A30B`：selector 1 回合事件 →
  `sub_1A866(1)` → 友軍 AI → 橫幅 → `0x13536` → selector 0 回合事件 → `sub_1A866(0)` → 敵軍兩遍；
  重製端原本把 1、0 併在友軍 AI 之前。拆開之後 seq 1763 整張單位畫格對不上（1294 px）：
  `beginNativeTransientPhases` 採用候選狀態時 `*g.st = *candidate` 把 Units 換成一批 clone 指標，
  握著舊指標的（`g.sel`、AI 計畫、`deathRewarded`、重播端 actor）全指到過期副本。
  `adoptNativeStateCandidate` 保留原指標、只抄值；到期事件的 Unit 對應回原指標。
- **重播端的 attack_result 之後逐則按鍵。** 掉落訊息（一鍵）與升級對話（每個 FFFD 一鍵）可以接在
  同一次行動上（0x18890 裡的 0x1AA1D 在 0x1196D 的 0x1E292 之前），`checkpointAttackResult` 改成
  迴圈：停在等鍵處拍檢查點 → 升級對話推完 → 掉落訊息按鍵 → 再推到有操作權。r6 原本停在
  seq 1847「玩家沒有操作權」就是第二則沒按。
- **玩家行動收尾的順序：`0x13565` 自動換手在 `0x1198A` 格子事件分派之前（已證實）。**
  `0x117E7` 的收尾是 `0x11951 0x11CAC` 重繪 → `0x1196D 0x1E292`（經驗／升級）→ `0x1197B` 章節函式表
  `[0x51B19]` → `0x11985 0x13565`（沒有 `(+5&0x81)==0、+6==2、+0x26==0` 的記錄就直接 `call 0x1A30B`
  跑完整個敵方階段才回來）→ `0x1198A cmp [0x51A8F],0xff`／`call [0x51B91+id*4]`。selector 1 的格子
  事件（event 61／75）也是同一個 `[0x51A8F]`：handler 收尾格 `0x18B0C`／`0x18B66` 呼叫
  `0x13A44(x, y, 1)`，一樣在 `0x1198A` 分派。而友軍與敵軍 AI 迴圈（`0x1D853`、`0x1D8F8`、`0x1D9B2`
  ……）對**每一筆**記錄迭代開頭都 `mov [0x51A8F], 0xff`，所以最後一個我方單位踏進事件格再行動，
  換手一跑那個事件就沒了。重製端 `finishSuccessfulUnitAction` 改成 bit7 → 升級對話 → `after`
  清選取 → `autoEndPlayerPhase`（回 true 就丟掉 pending）→ 才 `dispatchNativeFieldEventPending`
  與 event 61／75。原本的順序（先分派再自動換手）在 r6 沒露出來——踏格的單位從來不是那回合最後
  一個——是對照指令改的。連帶三個只在重製端成立的測試期望改掉：event 61／75 對話期間 `Acted`
  已是 true（`0x13512` 在前）；只有一個我方單位的物品測試行動完就自動換手，`sub_1A866(1)`
  會把剛擲出的 2..5 標記先減一，測試留一個沒行動的單位才驗得到物品本身的擲骰（HEAD 上那兩個測試
  是因為掃描改的是 clone 指標才綠的）。

結果：r6（原版側 `work/parity-slot-ch07/sample-r6`，dosgolem `f57c23d`，241 動作、2233 個
checkpoint、34 個亂數同步點）對 remake-r8：四個 gate 全過（`docs/data/ui-traces/parity-ch07.json`）。
`ai_order` 分岔 0；ch06_post 的 `runtime_context.slot_counts=[34, 44]` 由收據核過（battle_start 34
筆、event 25 之後 44 筆）；金幣 2000→5500→5537、酒店存檔整檔 sha256 相同（10 人）。228 張畫面
164 張 0 px，64 張有差全在預算內：63 張 move／stay 是指令環畫面殘差（52–255 px，#34）、
1 張祕密商店店主眨眼（69 px，#38）。同一份重製端重跑第四／五／六章（remake-r14／r10／r10）全過，
差異像素數逐點相同，只有第六章 seq 619 attack_armed 由 0 變 8 px：調色盤 index 224 的 DAC 循環色
差一步，重製端的循環相位每次重跑不一定落在同一步（第四章 remake-r59／r14 與 r60／r61 的 PLTE
226..238 也分成兩組），這是 #38 的形狀，不是行為差。

第七章加進五章回顧的分類表：

| 類別 | 點數 | 像素 | 處置 |
|---|---|---|---|
| 指令環畫面殘差 | 63（43 move＋20 stay） | 52–255 | #34 |
| 店主 DATO 眨眼（祕密商店） | 1（seq 2232 secret_shop） | 69 | #38 |
| 原版 checkpoint 落在 `0x1A30B` 換手處理裡 | 10 個 `after_enemy_phase`＋`ai_order` | — | 規則 `oracle_mid_end_turn` |

沒有出現的類別：YES pulse、DAC 循環色、橫幅馬賽克這一章都是 0。

抽樣截圖證據：`tools/parity_sample_sheet.py --receipt docs/data/ui-traces/parity-ch07.json
--oracle work/parity-slot-ch07/sample-r6 --remake work/parity-slot-ch07/remake-r8 --out
docs/figures/parity-ch07-samples.png --index docs/data/ui-traces/parity-ch07-samples.json
--include-seq 1926 1955 1973 2011 2209`（在 `fd2-assets-local` 容器內跑）。抽樣規則固定：每種
kind 第一點、全部 `diff_pixels>0`、指定的點；每列「原版 checkpoint｜重製最小差變體｜差異遮罩」，
標 seq、kind、diff_pixels、兩側 sha256 前 8 碼；index 記每列對到收據哪一點、在哪一張。一張放不下
1.5 MB 就依列數平均切成 `-p1`…（第七章 81 列切五張），切分無損；整張 256 色量化會失真（各章
表都超過 550 色），不做。工具先核對 run 目錄裡的 PNG sha256 與收據相同才畫，拿錯輪次會直接失敗。
第四／五／六章用同一支工具回補（`docs/figures/parity-ch04-samples-p{1,2}.png`、
`parity-ch05-samples.png`、`parity-ch06-samples.png`）。

### 城鎮進戰場的過場（#37，2026-09-16歷史探針）

原版側探針（`work/parity-slot-ch07/probe-fade`：`FD2_ORACLE_FRAME_EIP=0x11D40`，每次進 DAC 寫入
迴圈取一幀，`FD2_ORACLE_EIP_TRACE=0x1F882,0x11D40`）定出出口 YES 之後到 battle_start 之間的
兩段：

1. `0x2D190..0x2D275`（城鎮出發 `0x2D16B` 收到 YES 之後）：把整幀抄到工作緩衝，`ebx=1..10` 十步，
   每步依 `[0x5412B]` 城鎮變體的 `0x52635`／`0x52647` 表以 `k/10` 內插座標、`0x80-9k` 位移呼叫
   `0x2FB9F` 重畫（抽幀看是建築往中心放大，強推論），`0x373C4` 搬到 VGA，`0x11D40(0, 0xFF, 4k)`
   把 DAC 一路壓暗（step 456535776 起每步約 1.1M 指令）；迴圈後 `0x11D40(0, 0xFF, 0x40)` 全黑、
   `0x375C0(0xA0000, 0, 0xFA00)` 清 VGA。輔助基準 `docs/figures/parity-ch07-town-fade-probe.png`
   （非 gate，index `docs/data/ui-traces/parity-ch07-town-fade-probe.json`）。
2. `0x1F42D` 進戰場：LOADCH 之後（frame 71 的 unit_count 已是 9）`0x1F544` 的迴圈呼叫
   `0x11D40(0, 0xFF, level)` 64 次、level 0x40→0（每次約 19.2k 指令），從黑淡入戰場地圖；之後才是
   戰前 handler 的對白與 battle_start 游標。

`sub_1A866` 的三個呼叫點都不在這段裡：selector 1 與 0 在 `0x1A30B`（上面拆開的順序），selector 2
在 `0x117E7` 的 PLAYER PHASE 橫幅之後、輸入之前；一場戰鬥第一次跑的是第一回合玩家階段的
selector 2。第七章 gate 的兩端（departure_prompt 在 YES 之前、battle_start 在游標）都不含這段過場，
所以收據看不到它；重製端 `beginNativeTransientPhases` 不是這段動畫的擁有者，城鎮縮放暗化與戰場淡入
兩段都還沒接（另開 issue，見 58）。

2026-10-05 #39勘誤：上述「64步」、0x1F42D caller與「還沒接」已失效。
IDA9.4直接bytes及現行dosgolem trace證實，真正LOADCH為205DA→20669→1F525，
delta64..0共65次；2FB9F定點採樣也已閉合。正式town-backed YES現先呈現十步、
全黑，再LOADCH map與65步淡入，最後才對白與後續SPAWN。
[主證據與CONFORMED規格](../data/ida/fd2_town_departure_20261005.json)保存完整來源與勘誤。
沒有Draw不前進，兩個YES入口共用caller；短暫工作不改存檔格式。
唯一驗收數字見[58](58-fd2-exe-re-coverage.md)，不增加PLAYER-E2或claim硬體wall-clock。

Rust 版共用此出發流程。城鎮確認出戰後，名冊未超過配額時直接出發。超過配額時保留固定隊長，選滿人數後重排原生記錄，並按章節資料檢查必要角色與前置順序。城鎮出發的索引影格逐幀呈現後才載入戰前地圖。沒有城鎮來源的獨立整備沿既有流程提供記錄槽及重新選人。

### 建槽工具 JOIN 殘值勘誤（2026-10-01，#23）

規格狀態：**CONFORMED（僅建構器殘值契約；先 READY 再實作）**。沿用本節已閉合的 `sub_112A5` 寫入範圍及
`0x11506` 戰後整筆複製證據，不重新反組譯。章節槽 LOAD 的直接複製端是
`0x2604A..0x26056`，見 [`fd2_native_chapter_slot_restore_ida.txt`](../data/fd2_native_chapter_slot_restore_ida.txt)；
`0x10010` 是另一條續戰入口，不能混用其呼叫鏈。

建槽工具 `join` 必須把目前 count 所在的完整 0x50-byte 槽記錄交給
`MaterializePersistentRecordOn`，只改已證實的建構欄位。`+0x17/+0x19`
保留原值；來源為零、ff 或其他值都不得猜補。驗收需覆蓋不同殘值、原有成員與鄰槽不變、
空旗標固定 80、暫時欄位歸零，以及序列化後仍保留兩個 item byte。

正對照的反證：ch01-cleared 槽0 count5 的未使用第5筆 `+0x17/+0x19` 是
`3f/06`；ch02-cleared 槽0新增 identity8 是 `ff/ff`。`ch01_post` 的
`0x230D9→0x112A5` 後接 `0x230E1→0x11506`，所以最終存檔不能只代表
JOIN 當下。前一輪工具尚未投影戰後同步；此歷史差異由下節的新收據解決。
本切片只能驗證建構器殘值契約，不宣稱這兩個真實通關槽或完整戰役已一致。

驗證入口：Docker 映像檔 `fd2-go-test-local:20260909`，在 `remake` 執行
`go test ./cmd/fd2-chapter-slot ./internal/campaign ./internal/fdsave`，三套件通過。
用唯讀掛載的 ch01-cleared 槽執行 `go run ./cmd/fd2-chapter-slot -base /base/FD2.SAV
-target 2 -out-dir /src/work/parity-state/join-residual-20261001 -seed 2`，成長步數0，
新增 identity8 的兩個 item byte 保留 `3f/06`，符合 JOIN；與原版最終 `ff/ff` 仍差兩個 byte。
來源／輸出雜湊、驗收結果與限制見
[`fd2_join_residual_builder_20261001.json`](../data/fd2_join_residual_builder_20261001.json)。
既有章槽、manifest 與章收據不重建、不改寫；其中舊版已知差異文案是歷史產物，
不得再當作現行建構器規格。

### 建槽工具戰後新登場角色的物品尾格投影（2026-10-01，#23）

規格狀態：**CONFORMED**。原版證據見
[`fd2_join_copyback_20261001.json`](../data/ida/fd2_join_copyback_20261001.json)：
`FD2.EXE` 與 `FDFIELD.DAT` 綁定 reference-files 的固定雜湊，IDA Pro 9.4 線性位址
`0x10F35..0x10F69` 是六格來源 writer，`0x11555..0x11576` 是 raw +8 配對與整筆複製。
第二章 original-r1 從合法第一章槽 LOAD，以明示清場縮短實驗後正常推完戰後並存檔；
第22筆 group4 identity8 的尾格來源為 ff/ff，writer 目標與 sync source 皆為
dosgolem 執行期線性指標 0x16E94C。

工具沿用現有 handler 與 map units 格式，不新增資料格式。每章只追 handler 內 `spawn`
新登場列、當章新增 JOIN 的持續槽，以及後續 `sync_party` 的順序。從該 raw map 的
具型別 FDFIELD inventory/source +8 讀取末兩格，在同步時依 raw +8 配對，只投影
`+0x16..+0x19` 四個 byte；原版完整50h copy 的其餘欄位仍受既有建槽政策限制，
不得宣稱工具整筆還原了戰場。來源 raw +8 不吻合、沒有新登場、沒有 sync、或 sync 在 JOIN 之前，
均不覆蓋 JOIN 殘值。每章清除追蹤池，來源檔 SHA-256 加入既有 manifest evidence_sources。

來源旗標／item 必須經既有 battle 載入與八格投影驗證；缺來源、越界 group／byte、
或 spawn 之後的 grant_item，一律失敗即關閉，不能猜 ff。只處理後段新登場，
不推論戰鬥中已存在 NPC 的消耗／交易歷史。驗收包括 raw identity 配對、非ff來源、
JOIN與同步順序、相鄰欄位不變、跨章池清理、缺來源與異動拒絕、原生存檔往返；
真實第一章基底建到第2章後，與 fresh oracle 及既有第二章原版槽的兩個 item byte 必須一致。
此切片為建槽工具 RUNTIME-E1，無新 PLAYER-E2，不重建既有章槽／manifest／章收據。

## 第八章章工作單元：施法落點成本列、被圍住的回復與 FDFIELD 我方射程（2026-09-17）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 7
--levels-per-chapter 6 --seed 4 --event-states 7:17=1`（manifest `docs/data/parity-slots/ch08-manifest.json`，
sha `768a561e…`，名冊 10 人）。建槽工具原本把戰後 handler 讀戰場狀態表的分支一律當 false（註解寫
「只影響對白」），但 ch06_post 的 state17 決定凱麗 JOIN12，不帶這個值名冊只有 9 人；現在要用
`--event-states 章:索引=值` 明示，manifest 記成 assumption。`--seed` 沿用第六、七章的 4：不帶 seed
時預設等於 target，同一組參數重建第七章槽會得到另一個 sha。正對照：與第七章 remake-r8 酒店存檔
逐欄比 123 處，全在升級政策、座標、出售與買入後的物品欄、金幣、瑪琳／貝克威的建構偏差、凱麗 JOIN
記錄殘值（工具整筆覆寫）與檢查碼。合法性檢查 `docs/data/parity-plans/ch08-slot-load.jsonl`（LOAD 進
王城前的戰鬥城鎮、五棟建築）。

回合事件轉寫（#33 的第八章份，`extract_native_death_events.py` 指令覆蓋檢查通過）：

- **event 27 `0x349D9`（已證實）**：`0x135DD(8,2)` 鏡頭 → `delay(100)` → `0x10B4E([0x53BEF])` →
  `delay(100)`（尾端跳到共用的 `0x353D1`）。group 取自回合計數，不是固定值；`sync_native_turn_events.py`
  依回合事件列的回合代入（第 2～7 回合 → group 2～7）。原版 r1 收據：記錄數 29→31→…→41。
- **event 28 `0x34A0E`（已證實）**：slots 10..27 `+0x34 &= 0x80`，與死亡程式 29 的尾段是同一段指令；
  回合事件版本以 `inline` 形式單獨核對。

原版側只跑一輪就拿到收據（sample-r1，dosgolem `f57c23d`）：全隊北上接戰到第 9 回合，第 10 回合開頭
`force_enemy_clear`。這關以建構槽的隊伍正常打撐不久（第 3 回合起陸續陣亡，第 10 回合我方剩 4 人），
騎士 slot 10 沒被擊倒，所以死亡程式 29 與第 15 回合的 event 28 沒抽到。曾試過 `FD2_ORACLE_LOCK_ALLY_HP`
推到第 15 回合（sample-r2／r3），但週期性寫回 HP 會落在施法演出中途，原版在 `0x4E6BD` 的 RLE 解碼
失控寫爆近堆，收據作廢；使用者定案改回提早清場。驅動端新增 `shop_buy`（道具店買清單第一件給第一位
收件人，金幣 7037→7027），重播端同步。

重製側依 r1 收據改掉的東西：

- **AI 施法評分的落點用成本列 0（已證實）。** `0x1598A` 在 `0x159A5` `push 0; call 0x4E555` 取
  成本列 0（`0x55446`，20 個 1），`0x15A60` 以 `0x4E040(成本列0, x, y, 指令+3 距離, …)` 擴散施法落點。
  重製端原本傳行動者自己的移動成本列，第 3 回合記錄 18（12,21）與 19（16,21）對距離 5 的貝克威、
  記錄 6 放指令 0 時算成走不到，整個敵方階段分岔。`ScoreNativeAI1598A` 改用固定的
  `nativeAICommandCostRow`。
- **mode 0／1 的移動後備沒走成就回復兩成（已證實）。** `0x13B19 0x13E9C` 之後 `jmp 0x13C06`，mode 1
  `0x13B3F 0x14121` 之後 `jmp 0x13B1E`→`0x13C06`；`0x13C06` 在回傳 0 時 `call 0x13FD4`。`0x13E9C` 沒有
  對立單位或最近的就在原格時不聚焦直接回 0（`0x13F67..0x13F84`），找到了但 `0x14B78` 沒走成時先
  `0x12D7B` 聚焦、兩次 `[0x51A83]` 寫入再回 0。第 7 回合記錄 36 在 (15,21) 被圍住，原版 HP 7→43
  （180/5），重製端原本回傳原地計畫不回血。`nativeAIIdleRecoveryOnlyPlan`（沒有落點）與
  `NativeFallbackIdleRecovery`（聚焦但沒走成，在共用收尾前 `beginNativeAIIdleRecovery`）。
- **FDFIELD 直接登場的我方記錄要套武器射程（強推論，收據核過）。** 洛娜（group 0 最後一筆，raw
  `+6=2`、identity 5）裝槍 22（item.json range 1..2），地圖單位檔沒有射程欄位，重製端一律 1，原版
  seq 94 在距離 2 可以攻擊。戰場節點 `resetBattle` 之後 `applyFieldOwnAttackRanges` 對射程未設的
  `+6==2` 記錄套 `ApplyEquippedAttackRange`；射程只從 ID < 0x80 的已裝備物品取（`0x1B83D`），防具 135
  的 range [1,1] 不再覆寫槍的 2 格（LOAD 名冊與商店重算同一個函式）。
- **重播端：mark 先推到該回合的操作權；select 前重走方向鍵。** `await round>=N` 之後的 mark 原本
  在自動換手前就拍；select 原本把游標瞬移到單位，漏掉途中可見游標格推的 HUD anchor（seq 1919..1923
  左三上二，途中 (2,6) 把小窗翻到右邊）。重走只在重製端游標和原版上一個 checkpoint 一致時做，
  起點不同（第四章 seq 793 攻擊者反擊陣亡）就照舊定位。

結果：r1（原版側 `work/parity-slot-ch08/sample-r1`，dosgolem `f57c23d`，276 個行為點、33 個亂數同步點）
對 remake-reg2：四個 gate 全過（`docs/data/ui-traces/parity-ch08.json`），`ai_order` 分岔 0；
戰後 `ch07_post` 的 `runtime_context.slot_counts` 由收據核過 frontier 41（第 2～7 回合六次 event 27 都登場）；
金幣 2000→7000→7037（出售）→7027（買入）、酒店存檔整檔 sha256 相同（10 人，洛娜 JOIN5 之後）。263 張
畫面 186 張 0 px，77 張有差全在預算內：76 張 move／stay 是指令環畫面殘差（61–624 px，#34）、1 張
departure_prompt 的 YES pulse（60 px，#35）。r1d 曾有 1 張 select（seq 508）因幾個單位的 idle 相位
不一致差 619 px，reg2 重跑是 0 px，屬於重播端取樣時機，沒有再現。同一份重製端重跑第四／五／六／七章
（remake-reg2）全過，每個畫面點的差異像素數與既有收據逐點相同。

抽樣截圖證據：`tools/parity_sample_sheet.py --receipt docs/data/ui-traces/parity-ch08-unboosted-r1.json --oracle
work/parity-slot-ch08/sample-r1 --remake work/parity-slot-ch08/remake-reg2 --out docs/figures/parity-ch08-unboosted-r1-samples.png
--index docs/data/ui-traces/parity-ch08-unboosted-r1-samples.json --include-seq 635 2236 2865 2996`（`fd2-assets-local`
容器內），91 列切四張。這份未強化收據與清冊改名保留（`parity-ch08-unboosted-r1.json`、
`ch08-unboosted-manifest.json`），正式收據由下一節的強化槽 c3 取代。

限制：這一輪騎士 slot 10 沒倒（清場時 217/300 HP），死亡程式 29 與第 15 回合 event 28 由下一節的強化
收據補上原版證據。玩家法術與物品仍沒有驅動端指令。

第八章加進回顧分類表：

| 類別 | 點數 | 像素 | 處置 |
|---|---|---|---|
| 指令環畫面殘差 | 76（52 move＋24 stay） | 61–624（seq 2529 已到 624，預算 640） | #34 |
| 出口確認 YES pulse（cell 48／49） | 1（seq 38 departure_prompt） | 60 | #35 |
| 原版 checkpoint 落在 `0x1A30B` 換手處理裡 | 9 | — | 規則 `oracle_mid_end_turn` |

## 114 強化槽與第八章強化收據（2026-09-17）

政策（`docs/goal/114-goal-boosted-slot-and-ch09-parity-20260917.md`）：`fd2-chapter-slot` 的
`-boost-base-ap/-dp/-dx` 在所有章節與升級政策之後，對名冊每筆記錄把 `+0x37`／`+0x39`／`+0x3E`
加上政策值，再跑 `0x1145A`／`0x1B750` 重算（`ApplyNativeEquipmentRecalc`），manifest 記 `boost`
assumption。定案值 AP+200、DP+0、DX+60（校準紀錄見 114 §2 的表）。兩側 LOAD 同一份 bytes，收據只證明
節點、畫面、介面、交易與存檔閉環，不談傷害、命中、存活或敵方選目標。

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 7
--levels-per-chapter 6 --seed 4 --event-states 7:17=1 --boost-base-ap 200 --boost-base-dp 0
--boost-base-dx 60`（manifest `docs/data/parity-slots/ch08-manifest.json`，sha `8113b684…`）。計畫
`docs/data/parity-plans/ch08-boost-sample.jsonl`：第 1～6 回合接戰、第 7～15 回合停手、第 16 回合開頭
`force_enemy_clear`，城鎮段同 r1。

原版側 sample-c3（dosgolem `f57c23d`，dirty 0，eip-trace `0x13A9F,0x1E54A,0x4E893,0x34A0E,0x34A3C,0x12CEA`）：

- **死亡程式 29 `0x34A3C`（已證實，eip-trace）。** 第 6 回合 seq 1438 擊倒騎士 slot 10 進入 handler，
  對白後 seq 1453 在 `0x34A71` 呼叫 `0x34A0E`（返回位址 `0x34A76`），與轉寫的 `ai_byte_and_range` 同一段。
- **event 28 `0x34A0E`（已證實，eip-trace）。** 第 15 回合 seq 1917 由 `0x1A861` 回合事件分派進入。
- 與 c2 同一份控制序列，197 個動作逐筆相同。

重製側依 c2／c3 改掉的東西：

- **死亡程式對白疊在重繪過的畫面上（已證實，c2 seq 1452 同狀態畫面）。** 原版對白框下方屍體已移除、
  HUD 小窗換成游標所在格的地形。`runPendingDeathPrograms` 在開對白前重組 `nativeMapVGA`，並沿用
  `composeNativeMapFrameBeforeActed`：行動者的 `+5` bit7 在 handler 成功返回臂 `0x13512` 才設，
  底圖上攻擊者還不是灰的（整幀重組不暫時拿掉 bit7 時多出約 2600 px）。
- **原生對白帶原始字模編號（已證實，FDTXT 原始 word 與 `FDOTHER.DAT` 資源 4 點陣）。** `glyph_map.json`
  有 12 組一字多模，執行期由 token 查 `unicode_to_glyph.json` 只會得到正規字模；「．」的正規字模是 347
  （一點），FDTXT_001 起的對白用 584（兩點），共 1299 處，另有「查」1040、「、」1507 等。版面資料新增
  `glyph_ids`（與 token 同形），只在原始 word 不是正規字模的句子輸出；`generate_native_story_dialogue.py`
  的 `decode_layouts` 產生，`tools/backfill_native_dialogue_glyph_ids.py` 回填既有 381 句並以原始位元組
  重解核對 `pages`／`glyph_pages`（`--check` 可重跑）。非繁中 locale 走 TTF，不受影響。
- **AI 攻擊前的聚焦順序（已證實，Capstone `0x1548E..0x1567D` 與 c3 eip-trace）。** `0x154AD` 聚焦自己
  → `0x154C6 call 0x14B78` 移動 → `0x154DE` 聚焦目標 → `0x154ED` 演出；走路時自己的聚焦在原位，
  走完不再聚焦自己。c3 seq 1692：`(20,18)` 返回 `0x154B2` → `(16,22)` 返回 `0x154E3`，中間沒有 `(18,20)`。
  重製端原本走完又聚焦一次，停在不同的可見游標格，第 7 回合起鏡頭差一列。
- **重播端 END 前重走推游標的方向鍵。** 驅動端開系統選單前會把游標推到空格（c3 seq 1700 `down`，
  `(13,22)`→`(13,23)`，鏡頭下捲一列）。`endTurn` 取 `(prevSeq, before_seq)` 的方向鍵，先在視圖副本上
  走一遍，終點等於 `at` 才真的重走；上一個動作是 END 時原版 checkpoint 是按 END 那一刻、不是敵方回合收尾
  `0x1A7B0` 聚焦之後，不能拿來當起點。
- **重播端列舉畫面相位變體時凍結 BIOS 取樣。** `composeNativeMapFrame` 讀牆鐘換算 BIOS tick，兩次
  合成之間跨過 tick 會推進 idle 或地形脈動相位；原本的重試只檢查 idle。主機負載高時同一份程式兩輪壞在
  不同的 select 點（未強化 r1：reg3 seq 2611 idle 相位 1951 px、reg3b seq 2322 脈動相位 1607 px；強化
  c3d seq 397 459 px）。`frame()` 在列舉期間以 `Game.nativeMapFrozenNow` 固定取樣時間，重試改成 idle
  或地形相位任一被推進就重畫；正式執行路徑不設這個欄位。
- 診斷掛勾 `battle.NativeFocusTraceHook` 與重播環境變數 `FD2_FOCUS_TRACE_OUT` 逐筆記下 `0x12CEA` 目標，
  用來對照原版 eip-trace（`0x13FD4` 原地回復走 `focusUnitJob`，不經過掛勾）。

結果：c3 對 remake-c3e 四個 gate 全過（`docs/data/ui-traces/parity-ch08.json`）：179 個畫面點 127 點
0 px，其餘 41 move＋9 stay 指令環畫面殘差（#34，最大 629 px）、1 點出口 YES pulse（#35）、1 點攻擊結果
4 px；死亡程式 29 對白 seq 1452 0 px；金幣 2000→4800→4837→4827、
酒店存檔整檔 sha256 相同。同一份重製端重跑第四～七章（remake-reg5，原版側 ch04 r13、ch05 r5、ch06 r4、
ch07 r6）與未強化第八章 r1 全過，每個畫面點的差異像素數與各自的收據逐點相同。抽樣截圖 `tools/parity_sample_sheet.py --receipt
docs/data/ui-traces/parity-ch08.json --oracle work/parity-slot-ch08-boost-x60/sample-c3 --remake
work/parity-slot-ch08-boost-x60/remake-c3e --out docs/figures/parity-ch08-samples.png --index
docs/data/ui-traces/parity-ch08-samples.json --include-seq 1452 1799 1929 2187`，68 列切三張。

限制：洛娜（identity 5）是 FDFIELD 直接登場的記錄，不吃建槽強化，第 2 回合陣亡；凱麗（identity 12，
DX 10、EV 70）在停手期間第 9 回合陣亡，使用者 2026-09-17 同意接受。

## 第九章章工作單元：Boss 倒戈、休眠回合事件列與回合開頭聚焦的閘 B（2026-09-17）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 8
--levels-per-chapter 6 --seed 4 --event-states 7:17=1 --boost-base-ap 200 --boost-base-dp 0
--boost-base-dx 60`（manifest `docs/data/parity-slots/ch09-manifest.json`，sha `c2771d7c…`，名冊 11 人，
第八章戰後 handler 沒有讀戰場狀態的分支，不加新的 `--event-states`）。合法性檢查
`docs/data/parity-plans/ch09-slot-load.jsonl`（LOAD 進騎士的抉擇城鎮、五棟建築，探訪結果與第八章同形）。

轉寫（`extract_native_death_events.py` 指令覆蓋檢查通過）：

- **事件 30 `0x34A7A`（死亡程式 `2:30`，已證實，eip-trace seq 909 之後的 911）。** slots 12..33 `+0x34`
  寫 0 → 控制列 slot 0 回合＝目前回合＋1、slot 1＝＋2 → 記錄 11（Boss）`+5=0`、`+6=1`、`+7=6`、`+8=6`、
  `+0x31=0xFF`、`+0x34=0x80`、HP=1 → text 2 → 登場 group 1 → text 3 → 本次行動不給經驗 → state16=2。
  原版收據：Boss 以 1 HP 變成 camp 1、identity 6（之後在戰場上倒下，兩側同步）。
- **事件 31 `0x34B5D`（已證實，eip-trace seq 1419、1692，返回位址 `0x1A861` selector 0）。**
  `0x34B67 mov eax,[0x53AD5]; movzx eax, byte [eax+0x10]; push eax; call 0x10B4E` 登場「戰場狀態表
  索引 16 的值」那一群 → `0x34B79` 索引 16 加 1 → 鏡頭 (0,0)、(12,0)、(12,11)、(0,11) 各接
  `delay(200)`（尾端跳到共用的 `0x353D1`）。事件 30 把 state16 寫 2，所以第一次登場 group 2（6 筆）、
  第二次 group 3（2 筆）。
- **休眠回合事件列（已證實，FDFIELD_025 控制段）。** map 8 控制列 slot 0／1 是 `(255, 31, 0)`：回合 255
  不會命中，事件 30 的 `control_turn` 把回合改成 k+1／k+2 才啟用。`sync_native_turn_events.py` 對這種
  列產生只有 `actions` 的 `native_turn_events`（`group_from_state` 的 `spawn_group`、`state_inc`、`pan`、
  `delay`），執行期 `Scenario.NativeTurnActionEventsAt` 依控制列當下的回合與 selector 取出，
  `runEditableTurnEvents` 接在同一個 selector 的回合事件之後。

重製側依 r1 收據改掉的東西：

- **開場群組只有 group 0（已證實，原版 battle_start seq 57 敵方 23 筆）。** `ch09.json` 原本寫
  `initial_groups [0,2,3,4]`，group 1／2／3 由事件 30／31 登場、group 4 由戰後 handler 登場；改成 `[0]`
  並開 `runtime_append_groups`。
- **`battle_ch09` 的 `native_map_view` 取自原版 battle_start（camera (6,27)、游標 (9,33)、可見游標 (3,6)）。**
- **`ch08_post` 的 `runtime_context` 改成 `slot_counts [39, 45, 47]`（47 已證實，39／45 由群組筆數推出）。**
  原本寫 `slot_count 60`，原版戰末是 47 筆（11＋23＋group 1 的 5＋group 2 的 6＋group 3 的 2）。Boss 倒下
  必定觸發事件 30，所以沒有 34；39 是事件 31 還沒跑就清場、45 是只跑一次。
- **回合開頭聚焦時閘 B 仍是 0（已證實，Capstone `0x135AF..0x135DB`、`0x17266..0x1727E`、
  `0x1A79F..0x1A7B8`）。** `0x1A30B` 在 `0x1A79F` 寫 `[0x51A83]=1`、`0x1A7AB` 呼叫 `0x12D7B(0)` 聚焦記錄 0，
  兩個呼叫端都在 `0x1A30B` 返回之後才把 `[0x51AAC]` 寫回 1。重製端原本在聚焦之前就打開閘 B，逐格
  重繪時可見游標落在 (2,6) 把小窗翻到右側；第九章 r1 seq 814 起 26 點各約 4656 px。現在
  `finishNativeTransientPlayerPhaseInput` 先開始聚焦，走完才 `restoreNativeDisplayGateB`（寫回 1，
  接著照 `0x11CAC`→`0x1ACF3` 以當下可見游標評估一次 anchor）；重播端的操作權判定加上聚焦走完。

結果：r1（原版側 `work/parity-slot-ch09/sample-r1`，dosgolem `f57c23d`，298 個動作、40 個亂數同步點）
對 remake-r2 四個 gate 全過（`docs/data/ui-traces/parity-ch09.json`）：`ai_order` 分岔 0、金幣
2000→3000→3037（出售）→3027（買入）、酒店存檔整檔 sha256 相同；286 個畫面點 203 點 0 px，其餘 64 move＋
17 stay 指令環畫面殘差（#34，最大 627 px）、1 點出口 YES pulse（#35）、1 點事件 30 對白底圖（seq 924，
地圖上方單位 101 px）。事件 30 對白「唔．．公主殿下」的兩點字模由 `glyph_ids` 畫出。同一份重製端重跑
第四～八章（remake-reg5，強化第八章 remake-c3f、未強化第八章 r1）全過，每個畫面點與各自收據逐點相同。抽樣截圖 `tools/parity_sample_sheet.py --receipt
docs/data/ui-traces/parity-ch09.json --oracle work/parity-slot-ch09/sample-r1 --remake
work/parity-slot-ch09/remake-r2 --out docs/figures/parity-ch09-samples.png --index
docs/data/ui-traces/parity-ch09-samples.json --include-seq 909 924 1438 1702 2667`，100 列切四張。

限制：事件 31 的鏡頭巡視與戰後 ACTING 36 落在兩個 checkpoint 之間，畫面 gate 只比到之後的點；
玩家法術與物品仍沒有驅動端指令。

## #40 重繪入口：戰場 HUD anchor 跟著原版重繪評估（2026-09-17）

原版證據（[`fd2_redraw_callers_hud_gates_ida.txt`](../data/ida/fd2_redraw_callers_hud_gates_ida.txt)，
IDA Pro 9.4 匯出；Capstone 逐指令核對 `0x12CEA..0x12D7B`、`0x11B48..0x11B9B`、`0x1A760..0x1A7BD`、
`0x1CFF0` 尾段）：

- **HUD anchor 只在重繪裡評估（已證實）。** `0x11CAC` 在 `0x11D0A` 呼叫 `0x1ACF3`；`0x1ACF3` 查閘 A
  `[0x51AAB]`（`0x1AD0C`）與閘 B `[0x51AAC]`（`0x1AD1B`），兩個都非 0 才進 `0x1AD2A`。`0x1ACF3` 另外只有
  選單 `0x174DF`／`0x1793F`／`0x18C2C` 三個呼叫端。
- **`0x12CEA` 開頭先重繪一次（已證實）。** `0x12CFF push 0; 0x12D01 call 0x11CAC`，之後 X 步呼叫
  `0x11C59`／`0x11BFA`、Y 步呼叫 `0x11B48`／`0x11B9B`；四個處理器在捲鏡頭（或游標已在邊上）時必定
  `0x11CAC(0)`，只動可見游標時要 `[0x51A83]!=0` 才重繪。
- **閘 B 寫入端（已證實）。** `0x135B4`／`0x135D4`、`0x1726B`／`0x17277` 包住 `0x1A30B`；`0x170BA`／
  `0x17163` 在 `0x16F55` 系統選單內；`0x25DDE..0x25E5E`、`0x25F04..0x26112` 在主迴圈與存讀檔。閘 A 由
  `0x10010`（讀檔）、`0x1728C`（選項切換）、`0x25EBB`、`0x301F4` 寫。
- **回合開頭聚焦（已證實）。** `0x1A79F [0x51A83]=1` → `0x1A7AB 0x12D7B(0)`，都在閘 B 為 0 的期間。

重製端契約：

| 原版重繪點 | 重製端入口 | 狀態 |
|---|---|---|
| 游標鍵處理器 `0x11B48` 家族 | `nativeCursorStepHUD`（`NativeMapCursorStepRedraws`）→ `redrawNativeMapHUD` | 接上 |
| `0x12CEA` 開頭 `0x12D01` | `aiFocusCursor`、`focusNativeMapCursorOnUnit`、`stepNativePlayerFocus` 第一步、戰場視圖的 `stepFocusUnit`（`0x13FD4` 原地回復）第一步 → `redrawNativeMapHUD` | 接上 |
| `0x12CEA` 逐步 | 同上各路徑逐步走 `nativeCursorStepHUD` | 接上 |
| `0x1A30B` 返回後輸入迴圈的重繪 | `restoreNativeDisplayGateB` → `redrawNativeMapHUD` | 接上 |
| 戰場節點進場第一次重繪 | `materializeNativeMapRuntime` | 接上 |
| 走行步進 `0x12EAA` 家族 | 不評估（只 `0x1297D` 局部重繪） | 照原版 |
| 玩家指令確認 `0x1D3FF` | Rust `Game::confirm` 指令選目標分支：確認通過後、指令演出前 → `redraw_native_map_hud`；指令 23 第一段確認除外，改在目的地確認聚焦施法者之後 | 接上（Rust）。第 30 章指令 6 收據：雙閘門 1、可見游標 (5,4)；指令 23 見[傳送的三次聚焦](#2026-12-08-傳送的三次聚焦與道具傳送的前奏) |
| 敵方物理收尾 `0x1563B`／`0x1565C` | 不另接：只在 `0x1A30B` 裡執行，閘 B 為 0，anchor 不變；Rust 敵方回合閘 B 同為 0 | 照原版 |
| 升級對話關框 `0x1E50E`→`0x19742` | 不另接：`0x1E292` 期間閘門與可見游標不變，評估結果等於前一次 | 照原版；玩家路徑的前一次是 `0x11951` |
| 選目標取消 `0x1D3C9`／`0x1BE60`，兩處都經 `0x12CEA` 開頭的 `0x12D01` | Rust `focus_native_player_actor` → `ai_focus_cursor` 開頭的 `redraw_native_map_hud` | 接上（Rust），見[選目標結束時聚焦回施法者](#2026-12-08-選目標結束時聚焦回施法者) |
| 我方道具非傳送確認後 `0x1C4CC` 的 `0x1C517`（type 5／13、20／24、21），游標在目標上 | Rust `apply_native_target_item` 的 `redraw_native_map_hud` | 接上（Rust），同上節 |
| 指令 23／道具傳送的 `0x1D270`／`0x1BE20`、`0x2219D`、`0x2221B` 聚焦 | Rust `apply_native_relocation_destination` 的 `focus_native_player_actor`、`begin_native_relocation_target_focus`、`stage_native_relocation_appear` 的 `ai_focus_cursor` | 接上（Rust），見[傳送的三次聚焦與道具傳送的前奏](#2026-12-08-傳送的三次聚焦與道具傳送的前奏) |
| 物理攻擊選目標取消 `0x18FA4`（`0x12CEA` 走回選攻擊時存下的游標） | Rust `native_cursor_walk` 開頭的 `redraw_native_map_hud` 與逐步 `native_cursor_step_hud` | 接上（Rust），見[物理攻擊選目標取消的游標回位](#2026-12-08-物理攻擊選目標取消的游標回位) |
| 開環 `0x174DF`（`0x1741C` 第一張展開幀之前，五個開環端）；收環 `0x18F0E`、`0x16FCB`、`0x19EE6`（`0x176B4` 之後；設定面板 `0x1728C` 沒有） | Rust `begin_action_overlay_open` 開頭；`step_action_overlay_lifecycle` 收環結束、執行接續之前（設定面板開著時不呼叫）→ `redraw_native_map_hud` | 接上（Rust），見[指令環開收時的 HUD 評估](#2026-12-08-指令環開收時的-hud-評估)；道具子環在 Rust 沒有對應的環 |
| 玩家行動結束 `0x11951`（`0x18890`／`0x17AED` 返回後、`0x1196D` 升級對話之前） | Rust `finish_successful_unit_action` 設好 acted／bit7 之後、升級對話之前，非 AI 回合 → `redraw_native_map_hud` | 接上（Rust），見[玩家行動結束的重繪](#2026-12-08-玩家行動結束的重繪) |
| 選單位後的等鍵迴圈 `0x18C2C`（`0x18B84`，每個 tick） | Rust `prepare_native_player_movement` 備好移動範圍與單位資訊視窗之後 → `redraw_native_map_hud` | 接上（Rust），見[選單位後的等鍵迴圈](#2026-12-08-選單位後的等鍵迴圈) |
| 劇情說話者聚焦 `0x165AC`（`[0x51A83]=0` 走 `0x12CEA`，`0x165DE` 寫回 1）與劇情關框 `0x354FE`／`0x356B7`／`0x35C79` → `0x196CB` 的 `0x19742` | Rust `start_native_dialogue_frames` 在戰場視圖聚焦前設範圍模式 0、聚焦完寫回 1；`finish_native_story_dialogue_closing` 在戰場視圖 → `redraw_native_map_hud` | 接上（Rust），見[劇情說話者聚焦與關框](#2026-12-08-劇情說話者聚焦與關框) |
| 簡略攻擊前 `0x15510` | #335 `begin_native_ai_abbreviated_physical` 以 `compose_native_map_frame` 重組整幀，不另推進 HUD 錨點 | 照原版：與 `0x1563B`／`0x1565C` 同在 `0x1548E`，只在 `0x1A30B` 裡執行，閘 B 為 0，anchor 不變（`15627-closing-redraws`）。第 2 章收據第 0 段的整幀（含 HUD）逐像素一致 |
| `0x1DB65` 的 `0x1DEAE` | Rust `start_native_unit_death_present_mode` 最後 steady 候選 → `redraw_native_map_hud_state`；一般行動的死亡經 `finish_successful_unit_action` → `begin_native_action_death_presentation` → `start_native_map_death_visual` 走同一入口 | 接上；Rust 沒有斷言這次 anchor 的單元測試，30 章重播有執行這條路徑 |
| 戰場END／獎勵訊息關框 `0x19742` | 明示196CB的closing job在restore最後Draw後 → `redrawNativeMapHUD` | READY實作，Draw／gate回歸通過；升級關框與劇情關框見上列 |

2026-12-08 的逐點證據見 [`fd2_hud_redraw_owners_20261208.json`](../data/ida/fd2_hud_redraw_owners_20261208.json)：

- `0x1D3FF`：`0x1CFF0` 在 `0x115B6` 回傳不是 -1 時一律走 `0x1D3F3 [0x51A83]=0`、`0x1D3FF 0x11CAC(0)`，沒有依指令編號
  繞過的分支（已證實）。
- `0x15510`、`0x1563B`／`0x1565C`：`0x1548E` 的呼叫者閉包只經 `0x1D80B`／`0x1D8BA` 到 `0x1A30B`；三個 `0x1A30B` 呼叫點
  進入前都寫閘 B=0。展開全部遊戲分派表後，`0x1A30B` 的閉包（563 個後代）沒有閘門寫入端，剩下的間接呼叫只在 CRT 與
  音效驅動函式指標；第 24 章收據 0x1563B、0x1565C 各 4 次取樣都是閘 B=0。
- 升級關框：`0x1E292` 底下沒有閘門寫入端；可見游標只能經 `0x15F84` 讀到 `0xFFEC`..`0xFFEF` 時呼叫的 `0x165AC → 0x12CEA`
  改變，原版升級字串沒有這些碼（Rust 測試 `level_up_dialogue_strings_have_no_speaker_focus_codes`）。
- `0x11951` 在玩家每次行動後無條件重繪；移動確認後 `0x18A14` 先把 `[0x51A83]` 寫 0 再走回單位，行動結束時的可見游標可能
  還沒評估過。`0x18890` 的閉包展開分派表後沒有閘門寫入端；Rust 已接（見[玩家行動結束的重繪](#2026-12-08-玩家行動結束的重繪)），Go 凍結未接。

#41 的驗收方式（使用者 2026-12-08 定案）：上表各點以 IDA 指令、交叉參照與閉包證明時機與閘門，Rust 以單元測試及 30 章
重播驗證，依此關閉 #41。各點都沒有原版 eip-trace 或同狀態擷取的逐點取樣；已 passed 的章不為此重跑。日後的原版收據若
在這些時點出現 anchor 差異，以新 issue 處理。

`redrawNativeMapHUD` 只做 anchor 評估（閘門由 `AdvanceNativeMapHUDAnchor` 判），不重組畫面；每幀 Draw 的
整幀重組不是原版重繪，不經過它。`finishNativeTransientPlayerPhaseInput` 照 `0x1A79F` 在聚焦前寫
`[0x51A83]=1`。單元測試 `native_hud_redraw_test.go`：聚焦開頭評估、閘 B 為 0 不評估、原地回復聚焦經
同一入口、未重繪的步進不評估。依使用者 2026-09-17 定案不重跑第四～九章，驗收在第十章章收據。

第十章驗收結果（2026-09-17，`parity-ch10.json` remake-r6）：HUD 小窗左右在 268 個畫面點全部一致。途中
暴露一個重播端缺口：`replayDirectionKeys` 用上一個動作的檢查點核對游標，那一點若在 `0x1A30B` 換手中途
取樣（第十章 seq 3613），整段方向鍵會被跳過、直接瞬移到選取格，漏掉途中可見游標 (1..2,6) 的翻邊
（seq 3645 起約 4300 px）；改用第一個方向鍵前一格的檢查點。上表「未接」一列維持原狀，第十章沒有出現
需要它的差異。

## 第十章章工作單元：狀態扣血訊息、友軍休眠、停留聚焦與輔助底面（2026-09-17）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 9
--levels-per-chapter 6 --seed 4 --event-states 7:17=1 --boost-base-ap 200 --boost-base-dp 0
--boost-base-dx 60`（manifest `docs/data/parity-slots/ch10-manifest.json`，sha `9849c025…`，名冊 11 人）。
合法性檢查 `docs/data/parity-plans/ch10-slot-load.jsonl`。

轉寫與 RE（已證實，Docker Capstone 5.0.3；`FD2.EXE` sha256 `222b7d06…`，檔案偏移＝線性位址＋`0xE00`）：

- **事件 32 `0x34BE2`／33 `0x34C1E`／34 `0x34C6C`。** 32 與 33 共用 `0x34BEC..0x34C1D`：32 登場 group 1
  （gate 0）接 text 1；33 寫 records 12、13 的 `+0x34=0` 接 text 2；34 跳 `0x34901` 共用對白 text 3。
  `extract_native_death_events.py` 轉寫，`sync_native_turn_events.py` 產生 `reinforce_ch10_e32_t5`、
  `turn_ch10_e33_t20`。原版收據：seq 1822 事件 32 之後記錄 53 → 61。
- **勝敗 `0x20707`。** 先 `0x205BE`，`0x3453E(0x32)` 或 `0x3453E(0x33)` 非 0 → `[0x53ECC]=1`（敗）。
  `ch10.json` 以 `native_result_handler`／`native_result_code1_records [50,51]` 表示，
  `Scenario.NativeResultCode1` 查兩筆 `+5 bit0`。
- **開場寫友軍休眠 `0x3332B`（`0x33346..0x33362`）。** record 50／51 的 `+0x26=100`；每回合 selector 1
  掃描減 1，`0x1D80B` 因而跳過兩筆。`ch09_pre` 處理器以 `direct_record_patch`（來源 `0x33346`）寫
  LOADCH 之後的劇情演員陣列，戰場接手帶入。
- **`+0x25` 扣血回覆 `0x1A866`。** 每筆：`[0x51A83]=0` → `0x12D7B` 聚焦 → `[0x51A83]=1` → `0x1956B` →
  FDTXT `0x1E7`（FFFE 換行、FFFA＝`MaxHP/10`）→ `0x1E5C0(10)` → `0x196CB`；全部扣完才 `0x1DB65`、
  章節表、到期倒數，到期提示也先 `0x1A9AA` 聚焦。重製端 `beginNativeTransientPhases` 依序播扣血訊息
  （共用 `beginNativeTimedMessageDialogue`，10 tick＝33 幀）再逐筆聚焦播到期提示。
- **武器附加狀態 `0x2A12F`。** item `+9==2` 時 `rand%100 < +0xA` 寫守方 `+0x25 = rand%4+2`（命中判定前）。
- **寶箱金錢 `0x190AC`。** `+0x53==1`：金額非 0 字串 `0x1AA`／`0x1AE`（隱藏），為 0 用 `0x1AB`／`0x1AF`；
  關框 `0x196CB` 之後才加進 `[0x53BF3]`。
- **分派器停留聚焦 `0x13A9F`。** mode 3／4／7／9／10 與 mode 0 的 `0x13E9C` 在 `0x14B78` 之前無條件
  `0x12D7B` 聚焦自己，`0x14B78` 回 0 再 `0x13FD4`。record 12／13（mode 4）每回合已在目的地仍聚焦，
  鏡頭 X 由 10 到 11。
- **道具路由 `0x15055` 不移動。** 函式內沒有 `0x14B78`；`[0x53C37/0x53C3B]` 是 `0x1567E` 在原地指令目標場
  選出的效果格。seq 3614 record 54 在 (10,28) 對 (9,28) 的 record 2 用物品 194。重製端改用
  `nativeAIPlanForStationarySelection`。
- **JOIN 建構 `0x112A5`。** `0x1138B` 有物品的格旗標寫 0（不留殘值），`0x113C9` 清 `+0x22..+0x27`。
  第十章酒店存檔 id 11 的 `+0x0E` 因此由殘值 0xF8 變 0。
- **輔助底面 `0x10652`／`0x11EEE`。** raw chapter 9／24／25 載入 FDOTHER #15，與 28／29 的 #55 同一條
  `0x4EB90` 鋪底；圖塊透明處露出熔岩。`fdother.NativeChapterAuxSurfaceFor` 依章節選資源，分離素材
  `surfaces/FDOTHER_015`。dosgolem oracle 視圖加 `aux_phase`（`[0x539FC]`）；畫面上的相位實測是
  `aux_phase-1` 或 `-2`（強推論，十四點逐相位比對 #15），重播端兩者各出一組。
- **dosgolem 補 `66 FF /0`（16-bit 記憶體 INC），寶箱取得 `0x122CD` 需要。**

重播端（對拍工具，不是正式路徑）另補：寶物提問停在 `0x19953` 讀鍵時取 `wait` 檢查點並疊出提問框；
指令環穩態檢查點另出 `0x1741C` 最後一張展開幀位置（`0x179D5` 可能在第一次穩態重繪前讀鍵）。

結果：原版側 `work/parity-slot-ch10/sample-r4`（dosgolem `a9bcd62`，280 動作）對 remake-r6 四個 gate 全過
（`docs/data/ui-traces/parity-ch10.json`）：行為 281 點一致、金額 2000→12000→22000→22037→22027、
酒店存檔整檔 sha256 相同；268 個畫面點 174 點 0 px，其餘在 640 px 內（最大 428 px，指令環畫面殘差 #34）。
抽樣截圖 `docs/figures/parity-ch10-samples-p1..p5.png`（113 列，含 1525 熔岩底面、1561 寶物提問、
1853 事件 32 之後、2403、3645、4345 戰後城鎮）。

限制：r3 計畫 12 回合超過 2e10 指令預算，改抽樣到第 9 回合、第 10 回合清場；Boss（死亡程式 34）與
事件 33 不在抽樣內。輔助底面相位是由收據推回的強推論，不是逐 tick 模擬。第四～九章依定案未重跑；
停留聚焦、道具原地使用與 JOIN 旗標三項修正會影響這些章的重播，下次重跑時要以新收據確認。

## 第十一章章工作單元：mode 5 取寶箱與打開的箱子（2026-09-18）

槽：`tools/fd2_chapter_slot.py build --base work/parity-state/ch02-cleared/FD2.SAV --target 10
--levels-per-chapter 6 --seed 4 --event-states 7:17=1 --boost-base-ap 200 --boost-base-dp 0
--boost-base-dx 60`（manifest `docs/data/parity-slots/ch11-manifest.json`，sha `35ed64ac…`，名冊 13 人）。
合法性檢查 `docs/data/parity-plans/ch11-slot-load.jsonl`。幻之森林 map10（35×45）沒有回合事件控制列、
沒有死亡程式，勝敗走 default `0x205B4`。

轉寫與 RE（已證實，Docker Capstone 5.0.3；`FD2.EXE` sha256 `222b7d06…`，檔案偏移＝線性位址＋`0xE00`）：

- **mode 5 找事件格 `0x12E38`／`0x15DF3`。** 事件編號是可變地圖緩衝（`[0x53A51]`）每格 `+2` byte 的低
  5 bit，記錄 `+0x3D` 是這隻要去的編號；`0x12E38` 把 `[0x53A69]+4*tile` 的四個 byte 抄進 out`[4..7]`，
  `0x15E4B` 檢查的是**控制列第 0 個 byte** 的 `&0x60==0x20`（先前重製端讀成第 3 個 byte，第十一章的
  事件 0 因此找不到格子）。掃描是 row-major 的第一個命中。
- **走不到就只是結束 `0x13B05`。** mode 5 在 `0x14B78` 沒把單位送到事件格時，走的是 mode 0／1 的共用
  尾段（沒有移動就 `0x13FD4`），不是改派別的目的地。重製端先前會替換目的地，導致行為分岔。
- **事件尾段 `0x13CCE`／`0x13CD6`／`0x122xx`。** `[0x53AD5+event]=1` → `0x25B45` 音效（資源 31、
  index 12）→ `0x12263` 掃全圖 → 記錄 `+0x34=7`。寶箱列在 `[0x53A55]+0x53+3*slot`（type、value），
  type<2 時抄進記錄 `+0x31..+0x33`：type 0 進物品格、type 1 是金額。撿走的東西掛在這隻身上，
  被擊倒時才掉給玩家（第十一章 seq 4688：記錄 37 撿了 slot 7 的 10000 金，seq 4702 掉落訊息）。
  重製端的死亡掉落讀的是具型別的 `DeathEffect`／`DeathReward`，所以尾段兩份要一起寫。
  **這條路徑影響戰役分支，不只是金錢**：敵人撿走的東西要能被打掉拿回來，天空之鑰那組道具
  （`0x24B14(0x64)` 的 gate，見 ch20／ch26 兩列）才湊得齊（使用者 2026-09-18 指出；
  哪一格的箱子會被哪隻敵人撿走仍待逐章收據確認）。
- **`0x12263` 就地把事件格的 tile word +1 並清掉事件 byte。** 這不只是狀態：**原版的地圖繪製與事件
  更新讀寫同一份 `[0x53A51]` 緩衝**，所以撿走之後那一格的圖塊換成打開的箱子。重製端先前只有
  `battle.State` 更新，畫面回頭讀不會變的可編輯地圖 `field.Tiles`，箱子永遠關著；現在
  `buildNativeMapFrameInput` 改讀 `State.NativeMapDrawTiles()`（緩衝沒材料化才沿用可編輯地圖）。
  原版收據 seq 5525 起鏡頭捲到 (7,20)，箱子是開的。
- **寶箱控制列的來源。** 從 CONTINUE 進戰場時讀 raw `NativeFieldControlRaw`；從城鎮進戰場時，
  `battle.Load` 由地圖 `chests` 建同一批 bytes（`HasNativeChestControlState`）。兩個出處都沒有就
  失敗即關閉。

戰役資料：`ch11.json` 的 `initial_groups` 只留 group 0，戰前 group 1 由 `ch10_pre` 處理器在執行期追加
（`runtime_append_groups`）——map10 的單位表有 14 筆 `group 255` 佔位列，直接當初始編組會讓地圖幀
第 0 筆沒有來源。`campaign_full.json` 的 `battle_ch11` 補 `native_map_view`（鏡頭 15,9／游標 18,10／
可見 3,1／range_mode 1）與 `native_map_hud_inherited`（`display_gate_b 1`），照原版 battle_start 的視圖。

結果：原版側 `work/parity-slot-ch11/sample-r2`（dosgolem `a9bcd62`，240 動作、7074 個 checkpoint）
對 remake-r3 四個 gate 全過（`docs/data/ui-traces/parity-ch11.json`）：行為 241 點一致、
金額 2000→12000→12037→12027、酒店存檔整檔 sha256 相同；231 個畫面點 157 點 0 px，其餘在 640 px 內
（最大 489 px，單位動畫相位與指令環畫面殘差 #34）。接上可變地圖緩衝之後 0 px 的點由 121 增為 157、
差異總和由 18375 降為 11561。抽樣截圖 `docs/figures/parity-ch11-samples-p1..p5.png`（91 列，含
101 戰場開場、4687／4702 撿到寶箱的敵人被擊倒、5797 打開的箱子、6870 戰後城鎮、7073 祕密商店）。

限制：r1 計畫 7 回合吃掉 1.9e10／2.5e10 指令預算才停在第 7 回合，改抽樣到第 6 回合、第 7 回合清場
（預算 3e10）。玩家自己踏事件格、玩家法術／物品沒有驅動端指令，抽樣不涵蓋；HUD 的地形描述子
（重製端 `nativeMapHUDInput`）當時讀取初始 `field.Tiles` 的限制已由 2026-10-01
下列 IDA 證據判定；第十二章動態收據仍待驗收。

## 玩家開箱與 HUD 共用地圖緩衝（2026-10-01，#44／#43）

狀態：`READY`。主證據與固定輸入身分見 `58` §五及
[`fd2_player_chest_hud_20261001.json`](../data/ida/fd2_player_chest_hud_20261001.json)。
本節只授權已證實的普通物品／金錢、事件狀態及地圖消費端接線；滿欄交換的提示
與未知事件 handler 不因本次變更擴張。

1. `TreasureAt` 以 `NativeEventState[slot]` 判定可領取；`OpenedTreasure` 僅為相容投影，
   不得遮蔽原生狀態。slot 必須在 0..31，原生地圖已材料化時先驗證完整緩衝及控制列。
2. 物品 YES 成功把物品放入行動者的八格庫存後設事件狀態（`0x19239..0x1924B`）；
   關框後才跑共用 `0x12263` 更新（`0x19263..0x19268`）。金錢 YES 先保留接受狀態，
   關框後才入帳、設事件狀態並更新（`0x194DE..0x194F7`）。NO、來源變動或滿欄不得變更狀態。
3. 同步非提示入口一次完成交易及地圖更新。已證實的事件寶物 handler 依既有 OpenSlots
   設同一份事件表，不新增推測事件；玩家不得寫 mode 5 專用死亡獎勵。
4. 共用更新依 `0x12299..0x122D0`：控制列第 0 byte `&0x60==0x20` 且事件狀態非零時，
   tile word 加一、事件 byte 清零，保留其他 byte；更新前驗證所有格，避免半套交易。
5. HUD 依 `0x1AD9D→0x12E38` 讀同一份可變 tile，低十位索引描述子及控制列。
   未材料化的故事畫面才沿用初始地圖；已材料化但損壞時拒絕畫面，不偷偷退回初始值。
6. 戰場存檔仍序列化既有原生事件表與地圖影像，不新增存檔格式或平行寶箱清單。
   驗收：開箱前後圖塊／HUD、NO 與滿欄零交易、敵方 mode 5 不重複取物、同一事件只領一次、
   提示關框時序、既有存檔回歸；第十二章對拍包含玩家開箱及游標回到已開格。

## 第十二章回合事件 35（2026-10-01）

狀態：`READY`。原版定位與固定輸入身分見 `58` §五及
[`fd2_ch12_events_20261001.json`](../data/ida/fd2_ch12_events_20261001.json)。
依 FDFIELD 回合控制列在第 1 回合的既有 phase 分派，完整執行
pan(12,5) → placement gate 1 的 group 2 登場 → ACTING 42 → reset_pose。
資料由 `tools/extract_native_death_events.py` 逐指令核對後產生，再以
`tools/sync_native_turn_events.py --write --chapters 12` 降成劇本；保留來源位址。
已證實 `0x34CAE` 尾跳 `0x134E4` 視同該動作完成，不把 helper 展開成第二套事件。
驗收包含來源覆蓋檢查、正式回合事件測試及第十二章增援後畫面。
死亡事件 37 的 group 3／4 與 ACTING 43／44 沿用既有正式程式，不新增觸發條件。
同份 IDA 證據也閉合事件 36：在第 5 回合的友軍 phase，將記錄 14 的 `+0x34`
覆寫為 `0x83`（`0x34CBD..0x34CCB`），沿用既有具型別 `record_bytes` 動作與原生回合控制列。
不以我方名冊長度重新換算索引，不只改低 nibble；正式轉寫同屬 `READY`。

第十二章戰場接手同屬 `READY`：`ch11_pre` 已按原生 placement gate 1 建構 group 1，
`ch12.json` 啟用 `runtime_append_groups`，由 `AdoptHandlerBattleState` 保留同一份演員與
選擇器順序；`initial_groups [1]` 僅確認既有編組，不重播建構，也不把 group 255 佔位列
材料化。原版 dosgolem `a9bcd62` 的 `work/parity-slot-ch12/sample-r1/checkpoint-0060.json`
（`battle_start`）給出鏡頭 `(9,42)`、游標 `(15,44)`、可見位置 `(6,2)`、range mode 1。
`battle_ch12` 依此設定視圖，HUD gate B 沿用既有戰場控制器的 1，gate A／anchor 保留
前一節點的持續狀態。本段保留實作前 READY 規格；最後四 gate 結果與 CONFORMED 分級見本檔「第十二章收尾驗收」。

章收據完整性（`READY`）：四 gate 必須涵蓋受版控計畫中所有明示的 mark、清場、
商店買賣、酒店存檔與祕密商店動作。原版動作或重製檢查點缺任一項時節點 gate 失敗；計畫要求存檔
卻沒有原版存檔動作時，交易 gate 不得以 `not_sampled` 通過。這是 `111` 整章工作單元
原有驗收條件的工具落實，適用於正在執行、逾時與截短的收據；不調整像素或行為容許值。

本輪亂數測試條件：原版在 dosgolem 決定性的全新程序起點執行，開機檢查點的 RNG word
固定為 22661；重製側原生 RNG 初值為 0，另以 `FD2_SEED=4` 固定相容 Go 亂數，兩者均
在重播前設定。AI／攻擊確認／END／升級的比較點依既有受控 RNG word 收據同步，
不把相同數字當成不同亂數實作的等價證明，也不更改正式遊戲的時鐘種子。

第十二章敗北規則（`READY`）：依 `58` 的 `sub_2073D` 直接指令，先做既有 default
結果，再查 raw 記錄 14 的 `+5 bit0`；非零時覆寫結果碼 1。劇本使用
`native_result_handler="0x2073d"`、`native_result_code1_records=[14]`，保留原生
記錄順序，不以角色姓名或隊伍長度取代固定索引。NPC 倒下而我方仍存活的測試必須敗北，
bit7 的已行動狀態不得觸發；正常玩家驗收須在原版允許的輸入下保護該友軍。
此規格只閉合結果判準，不提升敗北提示與返回標題的完整介面流程。
`retreat_ch12` 的自訂撤退再戰分支已由原版 sample-r2 返回標題畫面反證；
後續有限 caller／輸入與正式路徑接線由 [#47](https://github.com/wicanr2/fd2_re/issues/47) 追蹤。

## 111 五章回顧：ch01–05 累積畫面差異分類（2026-09-16）

111 規定每五章回頭看一次累積的畫面差異。ch01–03 在台帳裡還是 `todo`（只有早／中／晚
戰間介面收據，沒有整章收據），所以這一輪的材料是 `parity-ch04.json`（r58，55 點）與
`parity-ch05.json`（remake-r5，58 點）裡 `diff_pixels > 0` 的 35 個畫面點與 5 個非 `ok`
的行為點。逐點裁圖看過（不是只看數字），分成四類：

| 類別 | 點數（ch04／ch05） | 像素 | 成因 | 處置 |
|---|---|---|---|---|
| 指令環畫面殘差，歷史開框中途假說已否定 | 14（7 move＋7 stay）／16（15 move＋1 stay） | 歷史66–628；目前30點皆0 | 漏掉圖示後127E0游標角色consumer，加上53C13閃爍候選缺項 | #34／#180補驗；正式GPU重貼圖示由#181修正。主證據見本檔最新勘誤。 |
| 出口／整備確認提示的 YES：原版畫 action cell 49（選中、pulse 1），重製畫 cell 48 | 2／2（departure_prompt、town_enter） | 60（四點相同） | 逐格對 78 個 cell：cell 49 差 0、cell 48 差 60；`nativeClassUIPulse/2` 在 checkpoint 當下是 0 | #35歷史單相位結果；2026-10-05四點已補驗，見最新節 |
| ENEMY PHASE 橫幅期間馬賽克取樣的兩個 8×8 塊 | 1／0（ch04 seq 934 enemy_phase_start） | 162 | 兩格取樣色不同，其餘 154 個相位變體都一樣 | 記錄；第六章再出現才開 issue |
| 原版 checkpoint 落在 `0x1A30B` 換手處理裡 | 3／2（wait、force_enemy_clear） | — | verifier 規則 `oracle_mid_end_turn`，不比單位、回合與畫面 | 無（規則已寫在 verifier） |

沒有出現的類別：地圖、單位 idle 相位、狀態小窗、對白、城鎮、商店、酒店、祕密商店在兩章
全部 0 像素差；交易 gate 的金額與存檔 sha256 兩章都相同。

第六章（`parity-ch06.json`，remake-r11，58 點、18 點有差）加進來：

| 類別 | 點數 | 像素 | 處置 |
|---|---|---|---|
| 指令環畫面殘差 | 15（12 move＋3 stay） | 70–618（seq 1257 已到 618） | #34 |
| YES pulse（cell 48／49） | 1（seq 39 departure_prompt）＋ seq 1603 的右半 | 60 | #35 |
| 店主 DATO 頭像嘴型／眼部幀（`sub_16C57` 嘴型倒數吃 `rand()%30`，對白期間 `0x16C9E` 呼叫 `0x4E893` 21 次） | 1（seq 1603 town_enter，左半） | 275 | #38 |
| 調色盤 index 225 循環色差一步（DAC (44,73,142) 對 (48,77,146)，`0x11d40` 相位） | 1（seq 1053 attack_armed） | 8 | #38 |
| 原版 checkpoint 落在 `0x1A30B` 換手處理裡 | 2（wait）＋ 18 個 `ai_order` | — | 規則 `oracle_mid_end_turn` |

ENEMY PHASE 橫幅馬賽克的兩格取樣色差第六章沒再出現。

## 第十二章共用物理經驗累計（2026-10-01，#48）

狀態：READY。原版直接 writer／consumer 與勘誤見 58 的本輪條目，
主證據為 fd2_shared_physical_exp_20261001.json。在原生戰場持續保留
[0x53EC8] 的戰鬥內累計；玩家物理入口先重設，由我方揮擊最後一擊覆寫。
敵方揮擊沒有 writer，反擊若為我方則覆寫；敵方物理 caller 對被打單位消費累計，
不以「有反擊」作必要條件。玩家 caller 的 99 上限保留；
零值、已倒下或滿級早退不清累計，正常收下經驗後才清零。
已閉合的 AI 效果／道具路徑在動作邊界投影 0x1546A／0x152FD 清零；
此暫態全域不新增到存檔格式，不推測未知效果累計。

驗收以固定種子與同一受控 RNG 比較：滿級反擊保留經驗，後續沒有反擊的敵方
物理行動將經驗交給被打的非滿級我方、正常消費後不重複發放；
第十二章洛娜經驗、升級、後續 HP 與完整四 gate 均需相符。

第十二章戰後接手（2026-10-01，READY）：ch11_post 的 runtime_context 接受明示集合 [45,60]；45 是本輪原版逐編組追加後的實際槽數，60 是既有編輯資料相容形狀。其他槽數仍失敗即關閉，不補 group 255 佔位列。驗收由完整章重播走 layout／ACTING45／JOIN17 進 town_ch13。

第十二章戰後配置／持續槽同步（2026-10-01，READY）：依 [戰後主證據](../data/ida/fd2_ch12_post_persistence_20261001.json)，binding 保存三張表的 slots0..13 與特殊槽14、camera=(4,0)。syncPartyFromBattleRecords 在私有持續快照清 NativeTransient 六欄、raw +5 &=1，active 回填 MaxHP，MP 回填 MaxMP；保留原先戰場物件與位置／pose，不把清理寫回戰鬥來源。驗收包含 active／inactive raw 狀態與來源不變的測試，以及原版完整章酒店存檔整檔 SHA-256 相同。

死亡事件行動灰化（2026-10-01，READY）：Game 玩家選取單位的物理結算與升級排隊保留行動者入口的 raw +5 bit7，死亡／掉落程式及延遲使用這份未行動完成的呈現；finishSuccessfulUnitAction 的既有 0x13512 owner 才發布 bit7。保留傷害導致的bit0與其他raw狀態。驗收以延遲後對白灰化時序、正式結算回歸與第十二章 seq3109 畫面；不移動經驗對話的灰化順序。

此灰化切片的尾端玩家辨識以既有選取指標，或非 AI 執行中的原生 +6==2 為準；正式攻擊在等待對話前會清選取指標，不得因此漏發布行動完成位元。第十二章整章行為比對須同時驗證後續換手與 HP，不能只用單張灰化圖通過。

## 第十二章收尾驗收（2026-10-01）

本輪玩家寶箱／可變地圖 HUD、事件35／36、原生結果2073D、共用物理經驗、戰後配置與持續槽同步等 READY 切片，經完整章驗證後為 CONFORMED／RUNTIME-E1；章路徑 PLAYER-E2 採111建構槽與最後清場例外。下列為2026-10-01修正#53之前的歷史驗收（統計已失效，目前見本檔#53節）：原版 sample-r5（dosgolem a9bcd62、固定 FD2.EXE SHA-256、tracked dirty0）與 remake-r8 完整重播通過：286 原版動作、289 重製檢查點、287 行為比較點、275 畫面點，176 點0px、最大215px；所有計畫節點齊全，酒店存檔整檔 SHA-256 6e8823cae90191bcf7813841a5e9a514f119a717be3a24762231c8a6de8af821 相同。

[正式收據](../data/ui-traces/parity-ch12.json)、[槽清冊](../data/parity-slots/ch12-manifest.json)、[抽樣索引](../data/ui-traces/parity-ch12-samples.json)與[逐章台帳](../data/parity-campaign-progress.json)可回查。第10回合玩家取物56，seq3853已開箱格與HUD為0px；死亡對白seq3109相位比較為0px。共用經驗的writer／consumer已證實，特定15經驗來源仍為強推論，不升格原版全域動態實測。

17個單像素區域（當時誤稱HUD；2026-10-01已依下節勘誤為地圖tile27）（13個純單像素畫面、4個與指令環差異共存）與取寶提問框外游標134px分別由[#52](https://github.com/wicanr2/fd2_re/issues/52)／[#53](https://github.com/wicanr2/fd2_re/issues/53)追蹤；當時敗北返回標題[#47](https://github.com/wicanr2/fd2_re/issues/47)與#41仍未閉合；#47已由下節有限敗北驗收取代，#53亦由後節取寶驗收取代。強化槽不證明傷害／存活／敵方選目標忠實度，第四～十一章依117未重跑。

## 2026-10-01 有限敗北規格驗收

§5.2.1／§5.2.2／§5.2.3由READY進入CONFORMED，限第十二章敗北caller／兩張提示／完整標題返回／存檔邊界與正式AI候選consumer。證據、種子／受控方法及同槽重跑結果見[58本輪現況](58-fd2-exe-re-coverage.md)與[正式收據](../data/ui-traces/ch12-defeat-return-title.json)。其餘章節自訂撤退節點不因此升級；完整標題逐幀與音訊人耳仍是另一驗證範圍。


## #53 取寶提示底圖邊界（2026-10-01，CONFORMED）

原版開框保存現成VGA，具體writer與caller 見[58蒐證](58-fd2-exe-re-coverage.md)。
raw selector=1本身不證明提問底圖應有游標。禁止改正式selector、遮蔽游標區域或調高預算。
待機完成前的取寶owner應從已關閉行動環的底圖建立問句，之後不重畫互動游標；
重製投影經測試副本審查：seq3820由134像素降至0，seq3853仍為0，酒店存檔雜湊不變。
投影是強推論，限定0x190AC普通物品／金錢owner；原版caller仍呼叫11CAC(0)，
不能據此宣稱全路徑都不進122DC，也不延伸到其他對話。正式實作仍須重跑同槽驗收。
驗收必須同時包含seq3820提問、seq3853取得後寶箱/HUD及酒店存檔；取消不交易，
缺素材不可發布半套介面。對拍相位變體只能換原生渲染的底圖，不從原版拷像素。

正式取寶底圖與重播相位變體均走同一個原生合成入口，保存raw selector=1。
[本輪正式收據](../data/ui-traces/parity-ch12.json)的seq3820及3853皆為0像素，酒店存檔整檔雜湊一致。
新增回歸確認提問底圖無互動游標、後續正常合成恢復游標，以及未知selector失敗時不發布畫面或時序。
只確認本題的底圖／交易邊界，不提升其他對話、全章逐像素或未抽樣玩家法術／物品操作。


## 2026-10-01 #52 地圖殘差定位勘誤

[主證據](../data/ida/fd2_terrain_mode3_review_20261001.json)以正式第十二章
收據逐張核對17個殘差點：13張全畫面1px、4張與指令環差異共存。
camera→world tile對照均為tile27局部(7,9)，畫面座標y85／109／133／157，
不在底部HUD；因此否定前輪「HUD地形縮圖」定位。歷史抽樣及舊Issue名稱保留作追溯。
IDA LE 0x1220C／0x12220分別呼叫raw 0x4DEDA／LUT 0x4DCC6；既有mode3
契約分別保留目的底色／讀目的色經LUT寫回。這些指令契約已證實，不重開既有RE。
每張殘差的實際runtime分支與目的底色writer仍未知；不可從archive byte+3猜測，
也不可固定色、遮罩或調高640px預算。#52維持開啟；正式runtime未改，本項未CONFORMED。


## 2026-10-01 #58 第十三章原生名冊交接契約（CONFORMED，僅起手）

主證據：[原始IDA位址／bytes、完整chunks與同槽59筆對照](../data/ida/fd2_ch13_handoff_20261001.json)。
沿用既有LOADCH與handler-adopt合約，raw章12的sub_3346B只LOADCH→text0→focus slot0。
0x1088D先持續隊伍、後10B4E(0)；正常LOAD seq48共15筆隊伍＋44筆group0，
其中12友軍、32敵方。未加入group1，不能沿用舊scenario的initial_groups=[0,1]。
正式可編輯ch13.json宣告runtime_append_groups=true、initial_groups=[0]；
採用handler actors，保留native presentation、selector及原始runtime順序。
剩餘group1／2與255來源列仍留待其各自已證實consumer，不預先啟用、不可丟棄。
資產或selector缺失維持失敗即關閉，不新增renderer fallback、不改原版或建槽bytes。
驗收：正常LOAD同槽起手59筆、15／12／32陣營投影、HP／座標／順序及HUD可合成，
重播seq48未遮罩320×200並核對640px上限；章內完整四gate另由#14驗收。

證據審查：逐項核對0x33475／0x3347A、共用chunk0x3344D與跳轉0x33466／0x33214，
以及0x10B3C／0x10B3E的group0實參；與原版59筆runtime及44筆FDFIELD逐列對照相符。
只啟用既有可編輯群組承接契約；當時規格READY，尚未CONFORMED；現況見下方有限驗收。

第十三章READY補充（r2起手仍HUD未物化）：只修scenario已恢復59筆原生名冊，
battle_ch13卻沒有視圖／HUD承接資料；因此仍不得標CONFORMED。
依同槽原版seq48設定camera=(0,13)、absolute cursor=(3,15)、visible=(3,2)、
range_mode=1。HUD沿用已閉合[持續擁有者](../data/fd2_hud_persistence_ida.txt)：
controller gate B=1，gate A／anchor繼承原生LOAD／程序狀態，不改成章節常數。
上述入口視圖由原版六欄位與focus slot0 caller直接核對，規格READY；
DRAFT發現的這個consumer缺口已先補規格，才接入正式節點。


## 2026-10-01 第十三章起手有限驗收與目前阻塞

[#58](https://github.com/wicanr2/fd2_re/issues/58)依READY規格修正可編輯scenario的
原生handler承接與group0，正式battle節點接入已證實入口view及持續HUD。
[同槽預檢](../data/ui-traces/parity-ch13-preflight.json)seq48名冊共59筆
（15我方／12友軍／32敵方）、原生順序／座標／HP及320×200未遮罩畫面對上原版，RGB差0px。
限於這個起手切片標CONFORMED／RUNTIME-E1；未提升整章PLAYER-E2。
[原始位址、完整chunks與有限驗收](../data/ida/fd2_ch13_handoff_20261001.json)保留出處。
完整Go回歸19套件通過；編輯器canonical由受版控exporter重生及驗證清冊雜湊。

目前原版r1第六回合回標題，沒有完成計畫。seq2110仍15名我方及3名友軍HP>0，
seq2111後戰場緩衝失效，不得把title時ally_alive=0當作全滅。前77動作凍結預檢
行為gate通過，但35個畫面點超過640px（最大11901px），節點／交易拒絕截短計畫。
[#60](https://github.com/wicanr2/fd2_re/issues/60)追畫面；
[#61](https://github.com/wicanr2/fd2_re/issues/61)追原版結果判定與正常敗北路徑。
戰役台帳第十三章目前BLOCKED，完成章仍9／30；不重跑已通過第四～十二章。
#59探針已驗證5個requested地址均在完整chunks匯出內，原始名稱／位址／bytes與分級保留。

## 2026-10-01 #60 有限規格驗收

下節契約已在實作前完成READY審查，現列CONFORMED（正式表與第十三章前綴）。
[58驗收紀錄](58-fd2-exe-re-coverage.md)及[同槽收據](../data/ui-traces/parity-ch13-preflight.json)
記錄75張畫面、51張0px、最大215px，行為與畫面gate通過，節點／交易仍拒絕未完計畫。
[IDA證據](../data/ida/fd2_palette_cycle_table_20261001.json)保留18-byte錯位與原始表，
Go全部19個有測試套件及驗收器10項測試通過；整章PLAYER-E2未提升，#61仍受阻。


## 2026-10-01 #60 色盤表與同狀態相位契約（CONFORMED，僅本節範圍）

原始FD2.EXE大小357074、MD5 b97caf2239a27a896069d03549d96e1e、SHA-256
222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f；
IDA Pro9.4的LE線性位址、caller／consumer／raw bytes與分級保存在
[主證據](../data/ida/fd2_palette_cycle_table_20261001.json)。
既有0x11CC3→0x4DFCC、BIOS unsigned兩tick gate與程序相位生命週期已證實，不改。

1. 正式31×RGB表須逐byte等於IDA 0x60003..0x60060；index16應保留0e1526。
   phase0..15各取從3×phase起的48 bytes，只寫DAC E0..EF；存檔與正式種子不變。
2. 原版PNG為索引格式時，對拍工具只比對其E0..EF色盤與這16個已證實窗口。
   完整相符才承接該captured phase；不得抄原版像素、任意色值或用差異分數挑相位。
   承接的是該張畫面的窗口，不把它當成兩側BIOS tick已逐次對齊的證據。
3. 承接只套在重播穩態畫面候選的私有palette，使用正式ApplyNativeDACPaletteCycleE0EF
   和VGAPaletteFromDAC；不改Game phase/tick、indexed framebuffer或E0..EF以外色值。
   非索引圖、不完整palette或不屬既有窗口時不承接，保留未對齊限制。
   橫幅等其他owner不套這個條件。每個承接點在重播checkpoint記錄相位來源。
4. 驗收：以原始表檔案fixture核對全部16個窗口及窗口外不變；反例色盤不得匹配。
   修表後從同槽LOAD重播同一原版前77動作，未遮罩RGB仍以640px上限判定，
   行為亦須通過；節點／交易保持拒絕未完計畫，整章#14仍待#61閉合。

證據審查已核對IDA實際JSON、輸入雜湊、0x4DFF8..0x4E021指令、原始93-byte表、
Go逐byte差異與兩側鏡頭座標。表格修正READY；相位承接只是測試條件，
不增加未修改正式遊戲的時序忠實度聲明。


## 2026-10-01 #62 證據清冊工具契約（CONFORMED，僅工具）

[58分層現況](58-fd2-exe-re-coverage.md) → [IDA主證據](../data/ida/fd2_ch13_result_conditions_20261001.json)。
工具契約沿用原版固定雜湊與非破壞匯出：全域事件行走只允許原有有界範圍，
已有完整主證據的event5／7改依IDA chunks限定，並核對直接call／jmp／PUSH bytes。
結果清冊只記本次call的字面push參數；call結束或動態push時不可沿用stack入口常數，
動態索引保留未知。此修正不替清冊補出玩法條件，也不改正式scenario／campaign。

全90事件重生只有event5新增group1（call34BEE、gate0）；全30章重生十章摘要有變，
已逐call對照IDA，raw12只列立即數59與未解析的動態bit0查詢。
來源工具六項回歸通過；重跑入口是在fd2-cap-local容器的專案根目錄執行
`python3 -m unittest discover -s tools -p test_extract_event_id_groups.py -v`
與 `python3 -m unittest discover -s tools -p test_event_handler_dump.py -v`。
清冊由 `tools/extract_event_id_groups.py` 與 `tools/event_handler_dump.py <FD2.EXE> json`
重生；原版檔與主證據雜湊均核對，不重新對拍已完成章。

## 2026-10-01 #61 第十三章正式結果／對白接線（DRAFT）

兩個條件、writer及共用敗北consumer已閉合，資料來源見上列主證據。
預計以可編輯條件保留先共用結果、後逐條覆寫的順序；命中code1時先完成文字10／2，
再進既有原生敗北返回標題，不走自訂retreat_ch13。第四回合event5應依完整既有
動作轉寫加入group1並顯示文字1。未來驗收需涵蓋兩分支獨立／同時命中、
raw bit0與HP分離、回合5／6邊界、正常LOAD章內輸入與原生標題返回。

本節尚未定義完整typed資料與非同步擁有者交接，維持DRAFT；不得先接正式流程。
完整第九回合與戰後路徑仍由#61／#14驗收，9／30章不變。


## 2026-10-01 #61 第四回合event5接線（READY，僅本切片）

DRAFT範圍：沿用已轉寫的event5與既有native回合事件介面，僅在第十三章
raw camp1／round4觸發一次，依序執行group1的原生append配置（gate0、
source34BEE）與FDTXT_013索引1的所有utterance；不加新的路徑或參數猜測。
若任一來源／group／對白參照缺漏，既有lowerer與runtime報錯即停止。
group1不能提前放在initial_groups；開局仍只有group0。既有event7保持原樣，
不以這個切片宣稱第九回合完整演出。存檔仍由現行party／battle持續邊界承接，
沒有新增格式；對白由既有battle-event非同步擁有者完成後才續行。

證據審查：IDA完整chunks確認34D6D→34BE7、push1／call34BEE與call34C15；
FDFIELD已版本化的控制列給round4／event5／raw camp1；現行動作轉寫經
原始指令覆蓋檢查，原版2034新增runtime59、HP294／座標23,24與group1 typed資料相符。
既有SpawnCall的source／gate／groups及對白腳本映射均可直接使用，無未定義欄位。
因此只提升這個接線切片為READY；結果規則／完整章仍維持上節DRAFT／BLOCKED。

驗收：tools/sync_native_turn_events.py限定--chapters13重生；
全戰役來源／call-site一致性測試、既有事件逐指令check與正式Go事件回歸通過。
一般玩家同狀態回合4／敗北／第九回合／戰後收據仍待#61，不得提升PLAYER-E2。

第4回合READY切片現達DATA-READY／RUNTIME-E1（append與動作順序）：
獨立原版checkpoint2034的runtime59比對及19套件回歸通過。
同狀態正常UI／敗北／event7／戰後仍未驗收，完整CONFORMED與PLAYER-E2未提升。
正式來源與結果由[58](58-fd2-exe-re-coverage.md)承載。


## 2026-10-01 #61 第十三章逐條結果與對白（READY）

本節取代先前結果接線DRAFT；原始條件／writer／consumer由
[主證據](../data/ida/fd2_ch13_result_conditions_20261001.json)及
[受版控敗北計畫](../data/parity-plans/ch13-defeat.jsonl)給出。
新原版同槽正常鍵盤計畫直接命中207EC／20815，未命中207A4，
其後22E5C→22EC5→22EE6→25DFB→1F894且EDI=0；SAV雜湊未變。

DRAFT資料介面：Scenario新增可編輯 `native_result_rules`，
每列保存 `id`、`source`（pending writer）、`records_all_inactive`、
可選 `round_greater_than`、`code`及 `actions`。目前只開放已證實的code1覆寫，
actions只能是帶NativeDialogueRef／TextIndex／Source的一般原生對白，
不以handler位址作正式分派鍵；舊native_result_code1_records不與新規則混用。
第十三章列1查15～26全部raw+5 bit0=1，source207A4，顯示文字10；
列2先查NativeRoundCounter>5再查記錄59的bit0=1，source207EC，顯示文字2。
對白由既有FDTXT→story映射工具生成，分別使用15F84呼叫點207CD／20815。

共用基礎結果沿205BE：初值2，任一當前runtime記錄的raw+6=0且+5 bit0=0
就改0，最後記錄0 bit0非0改1；不查待登場Roster、不用正規化Camp或HP代替raw。
沒有raw記錄／欄位時失敗即關閉，不由空白值猜補。
新規則缺索引、重複ID／索引、負回合門檻、未知code或對白provenance不完整時拒收。
round門檻未達前不查尚未建立的59；門檻已達但缺59時報錯。

非同步擁有者：先保存基礎結果，再依列順序在執行當下判條件；
命中就保存pending code，交給既有battle-event擁有者播完該列所有對白。
對白完整收框後才評估下一列，不能預先算第二列或第一次命中就return。
規則擁有者在此期間阻止重複checkResult與AI／玩家戰鬥輸入；
讀取、START、敗北返回標題等既有戰鬥重設邊界清除此暫態。
全部列走完才把code0／1／2交回無結果／lose／win介面；code1再呼叫既有
原生FDOTHER79敗北擁有者，完整返回標題。不寫SAV，不提供略過提示的輸入。

正式battle_ch13刪除on_lose與無其他消費端的retreat_ch13，
改用已閉合native_defeat_return_title契約（22E5C／79／full_title_sequence）。
把攻略「精靈族全滅」當成角色名的自動目標文字改成原始判定的可讀敘述，
不改勝利／戰後／JOIN或第九回合event7的既有待驗證路徑。

驗收：純raw base、兩條件各自／同時命中、HP與bit0分離、回合5／6、
未到回合不讀59、欄位缺漏拒收；正式擁有者測試證明對白1未結束時
不評估第二列、結束後再判、不重複、錯誤停止且清理可重新LOAD。
同槽正常LOAD敗北重播必須記錄命中列／raw旗標／回合／兩段79提示／
完整標題返回與SAV不變，以新原版writer追蹤及固定呼叫點畫面比對。
相同seed4在兩側執行前固定；既有重播決策點受控RNG必須如實記錄，
不挑重擲結果，不把局部收據提升為完整第九回合與戰後PLAYER-E2。

證據審查已核對直接指令、表入口、完整chunks、新原版順序與對白映射：
15～26與59均有原版runtime／typed FDFIELD消費鏈；新資料只描述raw運算及
既有對白／敗北API。所有欄位、先後與錯誤邊界均已定義，本切片列READY。
實作入口：remake/internal/battle/native_result.go、
remake/cmd/fd2/native_chapter_result.go；測試與收據仍由58統一分級。


## 2026-10-01 #61 第十三章有限敗北閉合

[58現況](58-fd2-exe-re-coverage.md)與[正式有限收據](../data/ui-traces/ch13-defeat-return-title.json)
取代此前「結果DRAFT／原因僅強推論」的現況：原版207EC→20815→22E5C
已重生，正式逐條raw結果與阻塞對白按READY契約實作；同槽第六回合只命中記錄59分支，
兩張提示各0px且indexed／PNG SHA相等，完整標題返回與SAV不變通過。
限於這條敗北路徑標CONFORMED／RUNTIME-E1；原版建構槽的normal_player_path_verified=false
及受控決策點RNG均明示，不提升整章PLAYER-E2，不宣稱自然難度、傷害、存活或硬體時鐘相同。
19個Go套件與文字審查綁定通過。第九回合完整event7、友軍保護與戰後／存檔仍未閉合，
#61保持開啟，9／30不變；已通過第四～十二章未重跑。


## 2026-10-01 #61 第九回合event7接線（DRAFT）

來源：[58](58-fd2-exe-re-coverage.md)→[IDA event7審查](../data/ida/fd2_ch13_result_conditions_20261001.json)。
沿用既有typed原語，不新增格式或位址分派：raw camp0／round9只觸發一次，
依序pan grid(27,5)、spawn_group2/gate1/source34D91、native_acting46、reset_pose，
再展開FDTXT_013索引8的所有utterance；原版收框後才恢復敵方AI。
群組2不放initial_groups；第四回合group1保持原有順序。完整append後72筆，
ACTING46的runtime61～71才可執行，缺source／資源／槽位或對白參照仍失敗即關閉。
存檔與JOIN／結果規則沿用已閉合邊界；不加HP鎖定或章內注入。

原始範圍：pan34D7C..34D88、spawn34D88..34DA0、acting34DA0..34DAA、
reset34DAA..34DAF、dialog34DAF..34DCD＋34C0F..34C1D；均為IDA LE線性位址。
先由轉寫器逐指令核對範圍／參數／可達覆蓋，再審查READY；此前不寫scenario。
驗收包括來源工具check、章13限定sync、once/camp/順序、ACTING槽位與原生append，
以及同槽正常章內操作的第九回合與完整戰後四gate。只通過內部測試不能宣稱完整章。

本節DRAFT現提升READY：已核對既有IDA直接call／push與尾跳，固定原版雜湊一致；
fd2-cap-local第二套檢查通過全部40個事件的參數模式及可達指令覆蓋，沒有放寬樣式。
原生控制列、群組2配置來源、ACTING46三幀及FDTXT文字8映射均可用既有資料結構表達。
只有章13的event7替換完整序列，callee／存檔格式與其餘章均不更動。
執行前維持缺資源／raw欄位拒絕；驗收及PLAYER-E2限制維持上列契約。


第九回合 READY 契約現達 DATA-READY／RUNTIME-E1：既有來源工具與章13限定同步完成，
逐幀測試證實 ACTING46 退出→reset_pose→文字8→收框→continuation 的順序。
沒有原版第九回合同狀態收據，尚未 CONFORMED；完整章驗收仍由 #61 管理。
#63 測試入口修正不更動正式 runtime／資料格式：使用固定 FDICON.B24、正式語系初始化，
以及已證實 round4／round9 的 group1／group2 追加狀態。戰後12段對話、JOIN3、town14與
存讀檔實際通過，僅建構 E1；舊 SKIP 形成原因與原版保護失敗均在58保留。


## 2026-10-01 #64 戰後測試入口與已證實前置契約

正式runtime／資料格式不更動。本批修正測試側素材名、正式語系、原生陣營入口及名冊形狀，
並沿用既有精確收框＋游標飛回幀數；不是對未證實玩法補猜測。
[58 現況](58-fd2-exe-re-coverage.md)與[測試收據](../data/fd2_post_fixture_verification_20261001.json)
保存首輪失敗形成原因、來源與實際非SKIP結果。戰後對白、分支、JOIN、城鎮、存讀檔原斷言保留；
建構狀態僅RUNTIME-E1，不提升原版PLAYER-E2或重開已通過章收據。


## 2026-10-02 #65 原版掃描末名自動換手勘誤

第十三章東側護援的有效失敗狀態保留；目前收據另外直接證實工具跳過玩家回合：
seq1253末名行動使round1→2，隨後seq1257～1266仍送END；seq2333的round3→4也有相同情況。
`tools/dosgolem_oracle_drive.py` 的 `do_sweep_round` 只在迴圈開頭檢查 `stop_on_auto_end`，
最後一次行動剛好耗盡 `max_units` 時漏檢；此缺陷登記於 [#65](https://github.com/wicanr2/fd2_re/issues/65)。
因此此前「只需調整兩側護援戰術」的解釋不充分，應先修正工具回合邊界。

修正只增加最後一次行動後的回合進位檢查，未啟用旗標的舊計畫仍沿原語意；
沒有修改正式遊戲規則、槽、章內狀態或第九回合門檻。舊程式在新增末名案例失敗，
修正後77項工具測試通過。受版控[單回合計畫](../data/parity-plans/ch13-auto-end-boundary.jsonl)
沿相同首回合操作，驗證範圍只到第二回合起手；終態與來源雜湊將記入
[工具收據](../data/fd2_oracle_sweep_auto_end_20261002.json)。完整章仍由58與#61管理。

單回合正式終態已通過：exit0，checkpoint1254停在第二回合cursor，沒有end_turn動作或章內注入。
前1254筆（seq0～1253）的指令位置、亂數字組、名冊、視圖及輸入鏈與舊收據全部相同，
因此差異確定落在末名自動換手後的工具收尾。詳細雜湊、來源與重生入口見上述工具收據。
本輪沒有重跑已通過章節；此工具驗證不提升第十三章PLAYER-E2。


## 2026-10-02 #66 第八回合麻痺選取工具缺陷

#65修正後的相同完整計畫 `east-guard-original-r2` 已終止，exit9；
checkpoint5360仍在第八回合角色狀態面板，原始record20 HP95／bit0=0、後到record59 HP119／bit0=0。
兩個敗北writer 0x207A4／0x207EC都沒有trace命中；這次停止是工具缺陷，不能寫成護援失敗。
record14的raw+0x26=3，原版依0x1191D..0x1192B進sub_17AED面板，
input_chain的0x17B0B等鍵caller被工具泛用對白判準誤判，接戰仍等target而退出。

[#66](https://github.com/wicanr2/fd2_re/issues/66)修正候選與顯式操作跳過麻痺單位、
將該caller優先分類status；舊工具三條行為回歸全部失敗，修正後81項工具測試通過。
[原指令與工具收據](../data/fd2_oracle_paralyzed_selection_20261002.json)保存固定原版雜湊、
既有IDA來源、有效原版畫面與raw投影、日誌雜湊及測試範圍。正式遊戲規則沒有改動。
修正後完整原版計畫尚未重跑；第九回合／戰後四gate未驗收，第十三章不提升PLAYER-E2。
本輪不再重啟整章；先保留有效終態，後續重生沿維護工具與相同計畫，原版／全Go仍串行。


## 2026-10-02 #61／#67 第十三章最新驗收

原版r3已完成第九回合event7與戰後酒店存檔；行為、交易與258張畫面通過，
最後秘密商店計畫誤用戰前鍵使節點失敗。三份計畫改為town_ch14的selection2／Shift+F3；
合法酒店存檔短程LOAD的城鎮／秘密商店各0px，列有限RUNTIME-E1。正式遊戲沒有改動。
完整章仍未通過；目前真相、收據與重生入口統一見[58最新段落](58-fd2-exe-re-coverage.md)。


## 2026-10-02 #61 第十三章完整四項驗收通過

修正後同槽完整r4原版／重製重播通過；[正式收據](../data/ui-traces/parity-ch13.json)
行為、節點、交易與259張畫面全部達標，最後秘密商店0px，酒店SAV雜湊相同。
依111／114例外列PLAYER-E2，保留建構槽、清敵與亂數設定限制；不拼接舊收據。
目前真相、範圍與重生入口統一見[58最新段落](58-fd2-exe-re-coverage.md)。

## 2026-10-02 #68 首頁對拍表格勘誤

第十三章正式收據入庫後，上一輪未執行既有產生工具，README與REMAKE-STATUS仍列第4～12章。
現已由 tools/render_parity_progress.py 依台帳與收據重生兩處區塊，並以 --check 驗證一致；
區塊外文字逐位元組保持不變。此修正不新增玩家驗證範圍，現況與限制沿用58的第十三章完整收據。

## 2026-10-02 #70 第十四章原生起手規格（READY）

證據入口：docs/data/ida/fd2_ch14_startup_20261002.json。
章14 Scenario採 runtime_append_groups=true、initial_groups=[0]；原生LOADCH的持續隊伍前綴由存檔決定，group0依FDFIELD順序追加。
部署格沿用map13的16筆own_deploy，不以舊15人靜態party截掉本槽末位。
battle_ch14視圖取固定槽起手camera(23,28)、cursor(32,33)、visible(9,5)、range_mode=1；HUD只綁 inherited B=1，A／anchor保留持續來源。
不改archive與bindings的容量欄位。驗收為同槽67筆實際名冊逐欄一致、起手完整RGB畫面達原640px門檻；有界計畫不算整章。

證據審查：51筆group0的座標、battle_fig、raw+6、raw+8與HP逐欄一致，16筆部署亦與原版一致；章別入口沒有額外group1呼叫。共用constructor／HUD不重開。READY只授權上述原生起手資料接線。

正式玩家入口讀 assets/editor-canonical：來源JSON修改後，必須由 tools/export_editor_canonical.py --output <受控候選目錄> --without-animations 重生並審查差異，再同步campaign、ch14與bundle-summary；不能只修改legacy來源就宣稱執行期已接線。

## 2026-10-02 #70 第十四章原生起手有限驗收

依READY規格，Scenario改為group0與runtime-append、補第16部署格；原生鏡頭與繼承HUD接入canonical正式戰役，legacy來源同步。
[原版IDA與逐欄名冊](../data/ida/fd2_ch14_startup_20261002.json)與[同槽收據](../data/ui-traces/ch14-native-startup.json)證明67筆前沿、三張完整RGB畫面各0px；完整Go回歸19套件通過。
本切片列CONFORMED／RUNTIME-E1；整章12張最低量不變，有界比較器仍回傳failed，不借三張起手畫面宣稱PLAYER-E2。
#69的受版控整章計畫另抽樣三回合後清敵，再驗戰後與交易存檔；正式收據尚未產生。

## 2026-10-02 #69 第十四章完整原版與重製失敗診斷

[58最新現況](58-fd2-exe-re-coverage.md)保存完整原版終態、重製失敗點與分層限制；
[完整首次診斷](../data/ui-traces/parity-ch14-r1.json)四項未通過，整章不列PLAYER-E2。
#71事件10規格仍DRAFT、#72較早AI順序差異與#73戰後前沿待修；本次未修改正式事件行為。


## 2026-10-02 #71 第十四章事件10有限規格（READY）

來源：[58](58-fd2-exe-re-coverage.md) → [固定雜湊IDA主證據](../data/ida/fd2_ch14_event10_20261002.json)。
沿用全域0x51B91事件程式與既有Action／NativeDeathOp／NativeWhen／原生對白，不新增資料格式；
歷史欄位native_death_programs的2:10指向同一個全域handler，不代表這次由死亡觸發。
由tools/extract_native_death_events.py逐指令核對事件10，再由sync_native_death_programs.py
把map13 selector0已綁定的事件10降成章14程式。只登錄已審查的field handler，不推廣未知事件。

走行每格保存最後的selector0事件，成功行動收尾經auto-end後才分派；沒有raw陣營閘門。
state16非0直接返回；首次依序執行16..71含端點的+0x34低四位mode0、
FDTXT_014文字1的所有原生對白，再寫state16=1。對白開收框期間阻塞AI／玩家續行，
結束後才繼續既有selector1收尾；LOAD／START沿用既有暫態重設，不改SAV格式。

原版helper不截斷；可編輯原語完整保留16..71。重製只投影物化單位的byte，未物化
槽位不建立假單位、也不延遲覆寫未來單位。此投影依據是constructor的0x10FB6..0x10FB9
在增加有效筆數前整byte覆寫+0x34，且原版戰後新增record67模式為8。證據限於這個欄位
和本章生命週期，不宣稱constructor整筆80bytes皆覆寫。正式序列缺事件來源、動作身分、
raw+0x34或對白資料時停止，不用0補缺件；已提交的模式不能因UI錯誤被宣稱為完成交易。

驗收：原始push／call／guard／state寫入全覆蓋，canonical來源與正式入口同步；
raw高四位保留、有效前沿不增、未物化槽後來依constructor來源生成；不同raw陣營均可觸發；
對白前mode0但state16仍0、完整收框後state16=1、再次踩格不重播。
同一完整sample-original-r2由TestChapterParityReplay重播越過seq860；
#72與#73及完整#69四項驗收獨立，不把內部回歸提升成整章PLAYER-E2。

證據審查：固定FD2.EXE／IDA9.4 LE來源與原名bytes保留，玩家caller、模式writer、
constructor覆寫、原版51筆轉移及新增record67互相一致；有限契約足夠實作，READY。


## 2026-10-02 #73 第十四章戰後入口前沿（READY）

來源：[58](58-fd2-exe-re-coverage.md) → [完整原版r2與診斷](../data/ui-traces/parity-ch14-r1.json)。
固定雜湊IDA sub_238DC的原始指令已保存於
[戰後主證據](../data/ida/fd2_ch12_post_persistence_20261001.json)，不重開已閉合helper。
本槽戰鬥前沿67且章內不新增群組；原版2391B呼叫group1追加一筆後為68，
新增record67由ACTING47消費。70是素材容量，不能當runtime_context入口的精確前沿。
因此ch13_post.json的入口SlotCount改67；spawn_groups保持1:1、既有layout／對白／
ACTING／sync／章遞增順序不變。不把pre LOADCH的素材容量70改成67。

驗收先由campaign編譯測試確認精確67與新增目標67，再從正常LOAD的完整章重播
確認67→68、戰後所有節點、town_ch15、買賣與酒店存讀檔；仍使用相同原版r2。
不是任意放寬slot_count列表，其他名冊形狀仍拒絕。無原版新狀態注入、不改SAV格式。
證據審查：完整原版收據的前沿、post各call及先前ACTING67消費端一致；
重製r2現在實際抵達同一入口並明確報67不符70，有限更正READY。


## 2026-10-02 #72 mode8直接返回（READY）

[固定雜湊IDA與原版trace](../data/ida/fd2_ch14_mode8_dispatch_20261002.json)證明
0x13D9A直接跳epilogue，跳過0x13512等成功尾段；「共同收尾」舊說法已失效。
AI計畫仍沿原本三遍與排序產生；native fallback mode8由aiStep直接返回，
不寫Acted／raw+5、不聚焦、不改姿態／HP、也不呼叫selector1。下一次掃描依原生游標
繼續；第二遍仍可派送同一單位，不以Acted掩蓋原版重複入口。
走行pending在AIcaller開始時仍照既有規則清除；mode8沒有走行，不產生格子事件。
不改seed、計畫、前沿、評分或比較器的分岔拒絕。

驗收：原始mode8分支、第二遍bit7條件與原版兩遍入口順序；
建構AI測試確認旁觀者仍記錄派送但成功收尾沒有副作用；
同槽完整第十四章重播的全部AI入口順序、存檔與四項gate仍嚴格比較。
僅有限mode8修正READY，不重開其他模式／評分內部，也不提升整章。


## 2026-10-02 #74 完整章清敵時序（READY）

來源為同一固定槽／計畫／原版run，入口仍見[第十四章診斷](../data/ui-traces/parity-ch14-r1.json)。
原版actions的END seq1022 round3與清敵seq1074 round4、checkpoint view.round一致；
計畫兩者之間明示await cursor round4，0x13A9F第三回合入口仍存在。
因此語意動作相鄰不等於清敵緊接END，舊重播stopBeforeAI推論直接被否定。

重播若下一動作清敵，以已記錄的兩側round判定：同回合保留既有提前清敵的橫幅停點；
下一回合先完整跑完AI，再清敵。缺失、倒退或跨多回合的資料拒絕，不由動作相鄰猜補。
正常第三回合AI仍走正式引擎與原有受控亂數；不改遊戲規則、HP政策、清敵筆數或驗收門檻。
驗收包括兩種合法停點及未知資料拒絕，完整第十四章clear round4、全部AI入口、
HP／酒店存檔及畫面四項；已有通過章原版不重跑。有限工具修正READY。

## 2026-10-02 #75 第十四章戰後排列（READY）

入口：[58](58-fd2-exe-re-coverage.md) → [固定雜湊 IDA 原表與 consumer](../data/ida/fd2_ch12_post_persistence_20261001.json)。
0x238F4／0x23904／0x23912 各複製16bytes的X／Y／pose表，0x23942傳入record0..15；
sub_233C6直接寫+0／+1／+3，arg14=0不另覆寫record0。既有binding的slot0零值、
其他多筆X減6與Y誤置沒有原始bytes支持；完整酒店SAV的同欄差異直接反證，有限重開。
依原表重生16筆layout，不改camera(288,240)、前沿67、group1新增67、ACT47與17句對白。
ACT47只改新增record67姿態；0x239AC同步完整record到持續名冊，酒店SAV保留排列。
驗收：原始三表與caller／writer完整保留，編譯binding逐筆對上，完整同槽酒店SAV全檔
SHA-256相同；重播不得借用原版SAV注入，不放寬四項gate。證據審查通過，READY。

## 2026-10-02 #69 第十四章完整四項驗收

[正式收據](../data/ui-traces/parity-ch14.json)的行為、節點、64張整幀畫面與全檔酒店存檔皆通過。
事件10、mode8、戰後前沿與排列依READY規格完成；原版168筆AI入口無順序分岔。
依111／114例外列PLAYER-E2／有限CONFORMED，建構槽與清敵限制不變。
唯一分層現況、完整重生入口與歷史勘誤統一見[58](58-fd2-exe-re-coverage.md)。

## 2026-10-02 #77 第十五章原生起手有限驗收

[原版IDA與逐欄名冊](../data/ida/fd2_ch15_startup_20261002.json)及[同槽收據](../data/ui-traces/ch15-native-startup.json)
證明16我方＋58筆group0＝74筆前沿，16格部署、原生視圖與繼承HUD接入canonical正式戰役。
正常LOAD、出戰確認、戰場起手三張完整RGB畫面差異均為0；完整Go回歸19套件通過，遊戲套件111.014秒。
有限切片列CONFORMED／RUNTIME-E1；整章仍保持12張最低量與戰後／存檔門檻，#76尚未完成。
第4／7／9回合event13／38／18尚缺完整動作，先登記#78再有界補證；不以spawn-only代表完整事件。

## 2026-10-02 #78 第十五章三個回合事件（READY）

[主證據](../data/ida/fd2_ch15_turn_events_20261002.json)保留固定EXE identity、IDA 9.4原始名稱／位址／bytes與三個跳表項；
1A813分派器、3419C低四位writer及LOADCH／10B4E constructor沿用已閉合證據。
event13於round4 raw camp1依序播text6、64..73的raw+0x35寫0、同範圍mode3、35..49 mode0；
event38於round7 raw camp0追加group1再播text10；event18於round9 raw camp0先播text8再16..34 mode0。
所有範圍含兩端，不能把+0x35誤稱狀態解除，不另增加陣營或HP閘門。

正式資料沿用既有Action／NativeDeathOp／record_bytes，將原版十筆迴圈展開成十個明確寫入；
僅補NativeRecordByte35的整byte投影及原始核對器，不新增格式或AI規則。
對白與模式順序、控制列camp、raw高四位與來源驗證維持失敗即關閉。
原始控制流與writer／consumer充分，有限規格READY；待第4／7／9回合與完整整章四項比較後才CONFORMED。

## 2026-10-02 #79 第十五章 record64 無對白敗北（READY）

[固定EXE與完整IDA主證據](../data/ida/fd2_ch15_result_conditions_20261002.json)保存sub_20822的40bytes與結果表項。
2082C先call205BE，20833以3453E(64)查raw+5 bit0，非零才由2083F寫53ECC=1；沒有對白或回合門檻。
結果consumer沿[共用敗北返回標題證據](../data/ida/fd2_pending_code1_return_title_20261001.json)，
不可走自創撤退重試。既有NativeResultRule只放行帶來源的code1列，actions允許空陣列；
非空對白仍須完整來源並按順序收框，空列直接續行，全部列完成後交既有FDOTHER79敗北owner。
缺raw旗標仍失敗即關閉，HP或其他友軍倒下不能代替record64 bit0。

原版sample-original-r1最後有效seq1143在round6，我方16人仍存活、record64 HP0／bit0=1；
後續已釋放陣列不可推算全隊死亡。本run未追2083F，退出原因只列強推論，未到event38／18及戰後，
清敵計畫未執行，整章#76未通過。先保留此失敗樣本，再以正常護援補成功章，不能提前清敵避開事件。

### 2026-10-02 第十五章有限修正驗證

#78／#79有限實作與#80離屏前置通過完整Go回歸19套件（遊戲113.367秒）；44事件原版bytes／覆蓋核對與6項轉寫負向測試通過。
#80[可重查收據](../data/fd2_ch15_transient_replay_20261002.json)列有限CONFORMED；正式raw狀態／到期規則未改。
#78仍待round7／9，第十五章同槽敗北仍受#81分岔阻擋，#76四gate保持failed，不能以綠色Go測試宣稱原版一致。
#79分級語意已回填自動匯出索引；1305原始函式邊界／名稱／caller未變，機械重生清冊只更動20822一列。
目前分類62 product／175 runtime／1068 unknown、68條函式註記；來源與命令見[結果主證據](../data/ida/fd2_ch15_result_conditions_20261002.json)。

## 2026-10-02 #81 原生共享經驗consumer與成長槽（READY／RUNTIME-E1）

[58現況入口](58-fd2-exe-re-coverage.md) → [固定EXE、IDA直接指令及有限規格](../data/ida/fd2_ch15_ai_growth_20261002.json)。原生0x1E292沒有陣營閘門，只有帶raw +5／+6／+7來源的AwardExpNative解除舊Camp限制；一般AwardExp保持原範圍。writer +6==2不等於consumer閘門，經驗提示承接實際接受的經驗；死亡與滿級早退沿既有契約。

0x4E4D1以byte selector取11-byte槽，正式原生成長載入256槽；前68列是作者表，其餘明示為相鄰讀取。0x1E554有號除法不能排序負跨距，等價範圍為raw_min至raw_min+abs(raw_max−raw_min)−1，相等時固定且不擲；缺槽及超出byte拒絕。角色轉職／學招仍使用既有作者表，未驗的相鄰學招語意不作完成宣稱。

受控record40成長、297筆AI入口、66個行為點與完整Go19套件通過，見[嚴格診斷](../data/ui-traces/parity-ch15-r2.json)。seq849色盤例外仍由#82追查，尚未達#81的嚴格畫面閘門；第十五章整章與敗北返回標題各自未完成，不提升PLAYER-E2。

## 2026-10-02 #82 寫入中間窗口與 #81 有限驗收

[58入口](58-fd2-exe-re-coverage.md) → [原始EIP／registers與有限CONFORMED規格](../data/ida/fd2_ch15_palette_writer_20261002.json)。對拍候選只接受4E01F完整triplet停點；ECX、AH、EDX、ESI與AL須一致，來源固定EXE且非延後快照，生成舊相位及已寫的新相位前綴，再核對全部16色。未知條件拒絕，不複製原版色值，不改正式Game DAC或硬體時間。報告分開完整相位與中間writer來源。

原版849證實phase5→6、完成四槽；同槽新重播0px。#81共享經驗consumer與#82工具切片均通過[嚴格診斷](../data/ui-traces/parity-ch15-r3.json)、完整Go19套件及驗證器12項回歸。有限CONFORMED不代表整章；#76／#78／#79仍未完成。

## 2026-10-02 #79 同槽敗北規格驗收（有限 CONFORMED）

[58現況](58-fd2-exe-re-coverage.md) → [主證據與可重跑命令](../data/ida/fd2_ch15_result_conditions_20261002.json)。
相同建構槽正常LOAD／原版動作與決策點RNG下，round6 record64 bit0觸發無對白code1，
交既有FDOTHER79提示、完整開場及標題選單；16我方仍存活，存檔雜湊不變。
這取代先前「受#81阻擋、返回標題未驗」的現況；sub_20822原始名稱／40bytes與直接writer不重開。

回放的END在敗北結果成立即停止；新增選用FD2_PARITY_DEFEAT_TAIL=1只讀原版run的
current.json驗固定EXE、dosgolem、EIP36D98及完整標題輸入鏈、正常鍵、空注入與序號，
再沿既有敗北驗證入口推進正式呈現。缺來源拒絕，不補造mark或注入結果。
BIOS tick與2ms DAC等待沿既有規格近似；不改正式規則、存檔格式或整章四項門檻。

結果／缺raw／提示不可略過等聚焦測試及完整Go19套件通過，r6收據已重生。
有限CONFORMED只含這條敗北分支；原版run無2083F直接trace，原因仍列強推論；
本章提示沒有同狀態兩幀原版擷取，跨章共用索引雜湊僅為旁證。
嚴格章報告仍節點／交易failed，#76／#78成功護援、第7／9回合與戰後存檔另驗。

## 2026-10-02 第十五章完整護援驗收（#76／#78）

前述140億預算前綴仍保存為歷史，完整20B預算重跑與相同槽重製已通過原READY全部四項條件。
事件13／18／38依原指令與正常回合觸發列有限CONFORMED；正式章收據依111／114例外列PLAYER-E2。
建構槽與第十回合清敵限制、自然難度與硬體時序未知均保留，正式Go規則本批未改。
唯一分層現況、重生入口與統計依[58](58-fd2-exe-re-coverage.md)與正式台帳，不另保存會漂移的章數。

## 2026-10-02 第十六章起手與整備背景（有限 CONFORMED）

[58現況入口](58-fd2-exe-re-coverage.md) → [同槽收據及重生命令](../data/ui-traces/ch16-native-startup.json)。
正式整備保留caller完整背景，選人板疊在該背景上；選人結束先還原caller，再交既有確認owner。
來源長度須為64000 bytes，缺來源拒絕；城鎮與獨立黑底沿原caller，不改配額、重排或存檔格式。
第十六章視圖與繼承HUD同步legacy來源及canonical正式戰役，group0與部署沿既有規格。

對拍承接15／19次正常Enter及專屬原版caller，控制序列缺步、未知鍵、錯EXE拒收。
五點完整RGB、兩背景分支、完整Go與舊免選人第十五章四項回歸通過，有限規格CONFORMED。
不宣稱selector轉場逐幀時序；整章第十六章仍須既有四項與最少12張門檻，由#83續驗。

## 2026-10-02 #87 持續槽呈現出處（READY）

[58入口](58-fd2-exe-re-coverage.md) → [原始writer／同槽差異及READY規格](../data/ida/fd2_ch16_unselected_persistence_20261002.json)。酒店存檔以raw baseline保留未物化的+0／+1／+3／+4／+7，只有既有HasNativeMapPresentation／HasBattleFig才覆寫對應欄位；pending JOIN、selector槽、inventory、stats與metadata沿原契約。不得以OnField推定呈現來源，也不跳過未出戰角色的商店與恢復。驗收需相同原版完整收據重播、全檔SAV與全部四項通過。

## 2026-10-02 第十六章完整規格驗收（#83／#87）

持續槽呈現出處限制已依READY實作，未物化欄位保留、物品／能力值仍寫回，有限CONFORMED。
[正式完整收據](../data/ui-traces/parity-ch16.json)、完整Go與舊第十五章回歸均通過。
正常三回合抽樣、round4清敵、戰後JOIN18、交易與SAV及秘密商店符合既有四項契約。
依111／114例外列PLAYER-E2；原版11506與格式未改，分層現況及限制見[58](58-fd2-exe-re-coverage.md)。

### 第十七章有限起手（#89，2026-10-02）

正式 `battle_ch17` 已加入有來源的視圖與繼承 HUD。正常讀檔、15次選人與戰前對話後，五點完整 RGB 皆為0像素差異。53筆起手單位狀態一致，分級為RUNTIME-E1。詳見[主規格](../data/ida/fd2_ch17_startup_20261002.json)、[有限收據](../data/ui-traces/ch17-native-startup.json)與[五點總覽](../figures/ch17-native-startup-samples.png)。完整回合、增援、戰後及全檔SAV仍由[#88](https://github.com/wicanr2/fd2_re/issues/88)驗收；不提升整章PLAYER-E2。

### 第十七章完整同槽章收據（#88／#92／#93，2026-10-02）

[正式收據](../data/ui-traces/parity-ch17.json)行為、節點、交易與98張全幅RGB通過，72張逐像素相同，最大295px；酒店SAV整檔相同。固定初始槽沿111／114政策，NPC52與記錄0／2正常移動護援，四回合後第5回合才清敵23筆。turn4 event40追加8名camp1友軍，frontier53→61；原版124筆AI順序與重製全部一致。依111例外列PLAYER-E2，收據保留建構槽、狀態注入與亂數比較範圍，不能外推自然戰鬥、傷害、存活或敵方選目標。

#92共用FIGANI右半畫布末列界線已修正；#93只擴充4E014完整triplet邊界的測試私有色表窗口。兩份主規格列有限CONFORMED；原始失敗收據仍可回查。最終Go19套件、第15章156張與第16章76張四項回歸通過，既有fixture／證據漂移#91仍開啟。

### 第十八章有限起手與山景（#95／#96，2026-10-02）

[有限收據](../data/ui-traces/ch18-native-startup.json)在正常LOAD、15次選人與戰前對話後，五點完整RGB皆0px，53筆起手單位一致。正式戰役已保存有來源的鏡頭／HUD，FDOTHER16/17嚴格分離圖面以462×226鋪底，再依原版鏡頭公式取312×192；透明地形保留山景。缺來源或越界原子拒收，不以oracle PNG作資產。

兩份規格列有限CONFORMED／RUNTIME-E1。最終Go19套件、三條山景測試及第十七章98張四項與全檔酒店SAV通過；私人素材清冊驗證通過。原版／重製PNG與總覽留本機，公開庫保存[抽樣索引](../data/ui-traces/ch18-native-startup-samples.json)。不外推逐步捲動動畫。第3／8回合、戰後、交易與SAV由#94續驗，整章不提升PLAYER-E2；唯一分層現況與統計依[58](58-fd2-exe-re-coverage.md)。

### 第十八章事件43與模式9有限驗收（#97／#98）

正式turn3 raw camp0以既有ai_mode_range只改record16的低四位；模式9查到raw目標時先跟隨，目標不存在沿既有後備。兩份規格列有限CONFORMED。正常四輪回放範圍、完整RGB、Go回歸及剩餘整章閘門見[58](58-fd2-exe-re-coverage.md)與[有限收據](../data/ui-traces/ch18-turns1-4.json)；#94／#97尚未完成戰後與SAV，不提升PLAYER-E2。

第十八章T8 event42已依READY補增援後完整text6對白，建構E1驗證阻塞與once；當時尚未有正常T8收據；現況由下方完整驗收取代。護援r2原版round7敗退；第5回合抗性與第6回合指令2亂數差異已依下節修正，整章仍拒收。完整章#94／#97與#99保持開啟，現況及重開入口依[58](58-fd2-exe-re-coverage.md)。

### 第十八章原生傷害 consumer 與目標亂數（#100／#101，2026-10-02）

[抗性索引規格](../data/ida/fd2_command_damage_raw_class_20261002.json)依 sub_1C75E 的 target record+0x20 選抗性；舊可編輯單位缺原生職業才沿用 ClassID，已提供的無效原生職業拒收。正式指令、AI、道具與指令32共用此來源。

[指令2規格](../data/ida/fd2_command2_target_rng_20261002.json)將每個命中目標的六個HP marker亂數交錯接至傷害計畫；未命中跳過，玩家與AI共用，既有Draw交易邊界不變。兩份規格達有限CONFORMED／RUNTIME-E1。[六輪有限收據](../data/ui-traces/ch18-turns1-6.json)保留固定原版r2、213筆AI順序、所有已完成行為及153張RGB通過。整章節點、酒店SAV及正常T8仍拒收，不提升PLAYER-E2。現況及重開條件依[58](58-fd2-exe-re-coverage.md)。

本批最終Go19套件與第十七章98張、四項及整檔酒店SAV回歸通過，命令與輸出雜湊保存在[六輪收據](../data/ui-traces/ch18-turns1-6.json)。

### 2026-10-03 工具現況契約（#91）

[有限工具收據](../data/ui-traces/tooling-closeout-20261003.json)完成舊fixture／快照漂移的63項檢查。台帳passed仍要求114的完整slot_policy；字串摘要由目前來源重生，既有人工判定不變。unknown足跡只是文字索引，不提升語意等級、不重開已閉合位址。唯一現況入口仍為[58](58-fd2-exe-re-coverage.md)，不增加遊戲完成度。

### 2026-10-03 原版素材邊界驗證（#102）

[主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)記錄原版同輸入STOSB停止。唯讀追蹤工具的新舊1926點前綴一致；BG0原始尺寸正常，執行期header異常。有限根因已確認為背景指標釋放後被FDMUS12重用，後續反擊消費舊指標；原生配置器重用順序未知，#102同r3仍停止。正常r4/r8章驗收見下節。

### 第十八章整章驗收（2026-10-03）

[完整章收據](../data/ui-traces/parity-ch18.json)取代先前缺正常T8、戰後與SAV的現況。正式event43／42按原始控制列觸發；T8先增援再完整對白，戰後使用有來源的75槽前沿並清暫態後重算持續裝備能力值。舊55建構形狀保留，來源不完整仍拒收。[前沿契約](../data/ida/fd2_ch18_postbattle_slots_20261003.json)與[同步契約](../data/ida/fd2_ch18_postbattle_equipment_20261003.json)為CONFORMED。

完整行為、節點、無遮罩RGB、交易及全檔酒店SAV通過；第17章與全部Go回歸亦通過。依111／114建構槽及抽樣後一次清敵例外列本章PLAYER-E2，不宣稱自然戰鬥、逐幀演出或全章逐像素一致。[總覽索引](../data/ui-traces/parity-ch18-samples.json)保留所有非零差異；原圖與SAV留本機。唯一統計與#102尚未解決的原版r3停止見[58](58-fd2-exe-re-coverage.md)。

### 2026-10-03 第十九章完整驗收（#106至#111）

[正式章收據](../data/ui-traces/parity-ch19.json)通過四項，取代先前READY與起手／整章未驗收的現況。正式資料使用16人部署與48筆group0；T4模式事件保留高四位，T6增援後等文字返回才永久JOIN27。額滿選人先依原版320FC穩定排列持續名冊，再查identity16；缺少凱拉斯時由原生訊息與關框返回城鎮。酒店SAV完整22987 bytes一致，包含21人名冊。

四份主規格列有限CONFORMED，入口與原始位址見[58](58-fd2-exe-re-coverage.md)。重播clear→END僅在下一END原版仍屬1A30B時延後勝負檢查；已進戰後保持既有即時結果。最後Go重播邊界回歸及第十八章四項均通過，完整Go19套件亦通過。T10模式事件只有靜態與局部E1，沒有原版T10抽樣。

### 2026-10-03 第二十章原生起手（#112／#113／#114）

[有限起手收據](../data/ui-traces/ch20-native-startup.json)驗證83筆前沿與五點完整RGB，全部0px。正式LOADCH初始group0按既有0x10C50逐列避讓；原始位置列保持18,30，第二筆record35在執行期為18,31。composition取binding明示Map，包含與roster分離的開場場景。共用writer／consumer契約見[主證據](../data/ida/fd2_ch20_initial_placement_20261003.json)。

第十九章r8四項與全檔SAV回歸通過；原生開場、正常封包與初始重疊整合測試通過。完整Go19套件通過，兩份起手規格列有限CONFORMED。第二十章章內／戰後仍在驗證，本段僅RUNTIME-E1；唯一整章統計仍依58與正式台帳。

### 2026-10-03 章比較器節點判準勘誤（#117）

舊比較器將重製 `kind/ui` 同時寫進原版序列，`nodes=true` 沒有獨立原版介面證據。已依[CONFORMED契約](../data/fd2-chapter-node-comparison-contract.json)改讀原版動作與 `input_chain`，未知來源拒收；跨時序點列 `not_comparable`，不計為介面一致。酒店、教會、商店只比較共用服務家族，不宣稱具體建築一致。

[工具回歸](../data/ui-traces/parity-node-source-regression-20261003.json)以相同原始收據重驗，第十九章四項與全檔SAV通過。第二十章r2的seq593原版仍為target、seq1094原版為shop而重製為town，節點拒收；31張RGB中三張超標。歷史原始報告不改寫，過去節點通過敘述依本段限制閱讀；第二十章未新增PLAYER-E2。

### 第二十章物理確認 consumer（#115）

[CONFORMED主證據](../data/ida/fd2_player_physical_target_confirmation_20261003.json)確認物理攻擊以targetCode0進既有0x115B6。正式確認補用同一原生閘門，來源不足或目標不合法時保留選擇、射程、HP、RNG與acted，自己的格子不再直接提交待機。正式待機仍由指令環第四項；Escape返回owner由Update與重播共用。

[有限收據](../data/ui-traces/ch20-physical-target-confirmation.json)驗同一原版r2的seq593／612完整RGB皆0px，64筆AI零分岔及全檔SAV相同。重播保留拒收時target畫面，再消費原版ESC／down／Enter，該down不重播成地圖移動。第十九章最新完整重播／四項及Go19套件通過，97筆字串處置保持。原r2商店錯選仍拒收，第二十章整章未完成。


### 2026-10-03 第二十章四項對拍（#112／#115／#116）

[正式章收據](../data/ui-traces/parity-ch20.json)使用同源第十九章酒店SAV、原版r3及重製r1；原版1095檢查點、35動作，64筆AI全消費且零順序分岔。獨立原版節點比較version2、行為、交易與畫面四項通過。31張完整RGB有25張0px，六張差異最大181px；[抽樣索引](../data/ui-traces/parity-ch20-samples.json)包含全部非零點，圖面留本機。酒店22987 bytes SAV SHA49f00f95…兩側整檔相同。

先前攻擊自身無效目標seq593與後續選人seq612，現均完整RGB0px。商店計畫r3由酒店selection0按right到4，再Ctrl-F10／Enter，seq1094完整RGB0px；正式gate規則未改。原r1謝多自然陣亡及r2錯選一般店的拒收仍保留，較早「整章未驗收」是當時狀態，由本節與正式章收據取代。

PLAYER-E2限111／114建構槽例外：本章不再次升級、強化、補血或改金幣，seq800一次清敵56筆，沒有lock_ally_hp。不得外推自然難度通關、傷害、存活或敵方選目標。未抽樣及not_comparable節點仍未知。完整Go r5共19套件、第十九章r9／比較r11四項與54張RGB、全檔SAV通過。唯一整章統計依58與正式台帳。

### 2026-10-03 第二十一章必出、排序與原生起手（#119／#120）

[有限收據](../data/ui-traces/ch21-native-startup.json)驗證正常LOAD、選入約拿與起手。必出檢查和排序分別由可編輯 required_party_identities、preparation_front_identities 表達；額滿穩定分組後先檢查，再按321C8移動完整持續record至1，固定record0與其餘順序保留。所有目標先驗證才發布排列；缺值或身份不唯一即拒收。第十九章只有必出檢查，不自動套用排序。原始caller／consumer與bytes見[CONFORMED主證據](../data/ida/fd2_ch21_required_character_20261003.json)。

[起手規格](../data/ida/fd2_ch21_startup_20261003.json)沿用既有runtime0聚焦consumer，來源寫入正式可編輯campaign_full，再由canonical exporter同步。HUD B=1只適配已知nonzero入口，原版raw B精確值未知。完整Go19套件在視圖資料更新前通過；更新後三個相關套件107測試及第二十章完整四項／SAV回歸通過。本段最高RUNTIME-E1，第二十一章整章仍由#118驗收。

### 2026-10-03 第二十一章戰後名冊與存檔訂正（#118／#121／#122）

[正式章收據](../data/ui-traces/parity-ch21.json)通過四項對拍及酒店全檔SAV。兩臂JOIN24、JOIN23補上24312、2431C來源，沿用既有constructor建立完整partyRoster，再由24324同步；僅記錄membership不足以支援後續販售與存檔。原始caller、consumer及驗收契約見[名冊主證據](../data/ida/fd2_ch21_post_join_materialization_20261003.json)。

[固定表訂正](../data/ida/fd2_ch21_post_layout_tables_20261003.json)以IDA loader與LE原檔同一75-byte否定舊X表抄錄，首值應為21。233C6直接寫入表值，可編輯layout同步修正，沒有新增座標加6規則。舊研究筆記保留並追加勘誤，Y、pose及slot25特例不變。

兩份規格限已驗範圍列CONFORMED。天空之鑰材料不足臂有原版章收據，成功臂只經本機相關測試。第二十章在最終資料上重播四項與全檔SAV通過；相關三套件通過。先前19套件回歸對應49bf984f程式，後續修改為資料與測試，驗證範圍依收據分列。較早「第二十一章未驗收」由本節取代，統計依58及正式台帳。

### 2026-10-03 第二十二章必出與原生起手（#124／#126）

[有限收據](../data/ui-traces/ch22-native-startup.json)驗證希爾法身份24的必出與完整record前置。31CA9→31CCA與31D1B→31D34各由required_party_identities、preparation_front_identities明示，沿用已閉合checker／321C8；不自動套用未審章數。3367E新caller LOADCH／PAN16,28／ACT67接shared runtime0 focus，正式view／HUD由campaign與canonical資料消費。

兩份主規格限起手列CONFORMED，合法與拒收各五點完整RGB0px。HUD B精確值未知，三筆HP0中途raw欄位未驗；相關三套件與第二十一章四項／全檔SAV通過。本段最高RUNTIME-E1，第二十二章仍需#123／#125章內與正常記錄提示保存。

### 2026-10-03 非城鎮整備四槽保存（#125／#127）

[主規格](../data/ida/fd2_preparation_record_save_20261003.json)與[有限收據](../data/ui-traces/preparation-record-save.json)限局部RUNTIME-E1列CONFORMED。2CC76問題YES→2CCBB／3009C四槽；Enter寫完整SAV後保留列表，ESC才到31A2E零勾選選人。重製已補上正式owner，NO不保存；素材／來源或寫入失敗即停止。

四個完整RGB皆0px，22987 bytes SAV兩側SHA-256相同。原版成功寫入22528+459 bytes，內容相同也屬合法覆寫。driver、replay及比較器新增preparation_save；缺planned save、錯owner、無成功寫入均拒收，沒有跨時序畫面豁免。相關三套件與第二十一章30畫面／全檔SAV回歸通過。建構raw22槽不代表第二十二章戰後可達；#123仍開啟，整章數以正式台帳為準。

本批最終回歸：19套件／2293個Go測試全部通過；97個Go審查候選文字與各處置數不變，只遷移原始碼定位。第一次清冊綁定失敗保留於有限收據，不能視為玩法缺陷。

### 2026-10-03 第二十二章章路徑與原始 record（#123／#128至132）

[正式章收據](../data/ui-traces/parity-ch22.json)取代上文第二十二章未驗收狀態。事件50依[CONFORMED契約](../data/ida/fd2_ch22_turn_event50_20261003.json)補齊group2、PAN16,42、8 ticks、JOIN20與文字2九句，經具型別原始事件、正式scenario與canonical進入正常回合。8 ticks換算439ms是hardware-spec approximation，不追逐硬體wall-clock。

[record契約](../data/ida/fd2_ch22_record_fields_20261003.json)修正兩個來源。244B6布局取原始16-byte表值，不能將hex16抄成decimal16。持續record先保留+31/+32/+33三byte；1088D的LOADCH constructor在複製80 bytes後只將+31寫FF，後兩byte不改，關閉舊death effect／reward。來源缺失即拒收，不在SAVwriter補差分。

[節點契約](../data/fd2-chapter-node-comparison-contract.json)限原版mark來源逐字相同時對照mark:前綴，UI仍由原版input_chain獨立取得。非城鎮記錄重播先經正常戰果確認與11句故事，走到preparation_ch23，再YES／Enter／ESC保存。整章四項、完整SAV與第21章／局部保存回歸通過，完整Go19套件2294測試通過。PLAYER-E2限111／114例外；T7、延後PNG及中途raw欄位限制見收據，唯一統計依58。

### 2026-10-03 第二十三章開場與非城鎮必出拒收

[有限收據](../data/ui-traces/ch23-native-startup.json)與[必出契約](../data/ida/fd2_ch23_required_character_20261003.json)、[起手契約](../data/ida/fd2_ch23_startup_20261003.json)限定本批CONFORMED／RUNTIME-E1。整備資料加入identity24必出與record1前置；preparation可無Cancel，驗證仍拒絕錯type、越界、重複及非required的front。正常拒收收框後依2CCE7重進同一選人節點，以320FC已發布的持續隊伍順序重建候選並清勾選。

- 正式battle_ch23消費typed camera、cursor與繼承HUD，不在重播注入視圖。HUD B精確raw值仍未知。
- 336ED的16筆迴圈只復位非零HP，寫byte+5=0與pose2。compiler及runtime限制來源、數量與方向，整批預檢後才發布。HP0不變；原33CEA來源不改pose。
- 開場只物化group0／1，42筆前沿與原版一致；group2..9的44筆原始rows保留，尚未接事件52，不虛構PendingGroups索引。原86筆post局部fixture明示建構與E1範圍。

[重播延伸](../data/fd2-chapter-node-comparison-contract.json)先驗31A2E及零勾選，再消費正常鍵序；拒收確認需獨立原版31E65→31A2E證據。拒收通用節點比較仍失敗，有限owner／RGB驗證不豁免整章gate。完整Go、第22章四項及完整SAV、四槽保存回歸通過；現況數字與限制統一見[58](58-fd2-exe-re-coverage.md)。#133整章、#138晚期事件仍未完成。

#135結案前補查城鎮返回來源：確認前31E65的chain含出發caller2D170，正常Enter後checkpoint72已回2CE08。新增來源驗證只接受確認後2CE08；無Cancel仍31A2E。新城鎮前綴、非城鎮拒收及合法起手重播通過，原錯source拒收保留於上述有限收據。

### 2026-10-03：第23章T2戰後有限診斷（#139／#140）

[有限收據](../data/ui-traces/ch23-post-frontier.json)沿用第22章正式SAV與seed4，正常T2後清敵一次，走戰後對白到整備保存。原版有效前沿42直接反證exact86；binding只接受42及既有明示86局部fixture，其他數量仍拒收。

[視圖契約](../data/ida/fd2_ch23_post_view_20261003.json)沿用233C6的23465..23493原始writer。247B4布局同時重設camera／absolute cursor，可見cursor清0，range gate清0；native focus／pan在post兩個載體同步發布。沒有放寬徑向幾何或夾中心。離屏測試補Draw回報後走完2189A與戰後，不改正式演出節拍。

14張完整RGB中12張0px，兩張move為179／70px，依111既定640px上限通過，精確動畫相位未知。24筆AI入口零分岔；保存22987 bytes兩側SHA-256均eab7665b117d44e355157fa5501a677dc192a2e5301669bc2cb2560d6616e279。第22章34張與全檔SAV回歸通過。特效中間幀未逐幀對拍，晚期event52／#138與#133整章仍開啟，不改正式章台帳。完整Go r6：19套件／2298個測試通過、27項略過。#139／#140限本批RUNTIME-E1列CONFORMED。

### 2026-10-03：第23章事件52與正常戰後保存（#133／#138／#141）

[主契約](../data/ida/fd2_ch23_event52_20261003.json)與[正式收據](../data/ui-traces/parity-ch23.json)已列CONFORMED。52於T13呼叫254／255空群組仍PAN與白閃，T15追加2／3、T18追加8／9；producer依已證低byte算式代入控制列，沿用既有staging格式。#141只修本caller：發布預檢roster時保留PAN後六全域，避免視圖回滾。

同源SAV與seed4，正常T18移動後到T19玩家游標清敵一次，62筆進正常戰後與整備四槽保存。現行ch22_post只接受42／62／86；62有原版24962 consumer與完整保存直接證據，T2有限42／86契約保留原適用範圍。正式台帳、測試與限制統一引用[58](58-fd2-exe-re-coverage.md)；PLAYER-E2限111／114建構槽例外，T22未抽樣，不宣稱傷害、存活、AI選目標或特效中間幀parity。原r2／r3敗北與#141失敗RGB保留。

### 2026-10-03 第24章正常起手與戰後舞台（#143／#144／#145）

[有限收據](../data/ui-traces/ch24-finite-parity.json)限定RUNTIME-E1，取代前段本切片待驗狀態。LOADCH承接既有runtime_append_groups，不再從完整資料重建戰場。正式開場使用原生FDTXT對白、說話者聚焦與PAN，最後聚焦保留六全域，兩種正常選人分支各自帶入battle_ch24；固定camera僅保留直接進場fixture用途。

FDOTHER #42的舞台owner沿LOADCH、正常重繪到戰後共用。正式重繪依BIOS tick決定單次旋轉，先驗候選再發布。測試承接最後已完成VGA copy的列偏移，獨立比較器再核對raw trace；工作緩衝旋轉不等於畫面已發布。其他caller的不同src指標copy只列相位未知；完整0x11D3B copy可更新來源指標，不猜配置writer或生命週期。

正常戰後binding接受實測28筆與歷史86筆局部fixture，其餘數量仍拒收。原生對白、舞台與整備保存已串接，完整SAV兩側相同。完整Go、第23章四項／SAV與比較器測試通過，具體命令與限制在有限收據。#142仍需T4／7／10，不列整章PLAYER-E2；唯一現況依[58](58-fd2-exe-re-coverage.md)。

2026-10-04：第24章晚期原版抽樣先受CPU指令缺口#146阻擋。修正與同槽重跑現況引用[58](58-fd2-exe-re-coverage.md)及[D8主證據](../data/ida/fd2_ch24_oracle_d8_20261004.json)；本工具切片不提升UI或整章驗收等級。

2026-10-04：FCOS有限驗收與後續PF分支阻擋#148引用[58](58-fd2-exe-re-coverage.md)及[三角函數主證據](../data/ida/fd2_ch24_oracle_fcos_20261004.json)。CPU指令切片不提升玩家介面或整章驗收。

2026-10-04：PF分支有限驗收及後續FILD16阻擋#149引用[58](58-fd2-exe-re-coverage.md)與[主證據](../data/ida/fd2_ch24_oracle_parity_branch_20261004.json)。指令支援不提升整章或UI驗收等級。

2026-10-04：FILD16有限驗收與T5正常路徑返回標題的限制引用[58](58-fd2-exe-re-coverage.md)與[主證據](../data/ida/fd2_ch24_oracle_fild16_20261004.json)。CPU切片已解除阻擋，完整章與UI驗收保持原等級。

2026-10-04：#150 修正Go重播及Python獨立比較器的固定來源指標假設。只有已證0x11D3B與完整viewport參數能重綁src；其他caller不同src仍未知。正常r6 seq2100兩側已發布列49一致，完整RGB仍差946px。第23章24張與第24章13／5張既有有限回歸皆通過。新晚期特效越界#151、T4狀態差異#152及seq206 RGB差異#153仍未完成；不提升整章驗收。主契約與命令見[舞台證據](../data/ida/fd2_ch24_stage_runtime_20261003.json)，唯一現況見[58](58-fd2-exe-re-coverage.md)。

2026-10-04：#151已依[原版工作配置契約](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)將shared indexed work修正為0x2A300 bytes／640-byte列距＝270列。原#33 frame9底端263合法，不裁切或改排程，預建交易與真正越界拒收保留。正常r6重播不再中止，消費56筆AI但順序仍分岔7筆；獨立65張完整報告仍failed。第23章24張與第24章13／5張有限回歸通過，完整Go19套件2306項通過、27項既有略過。#154的#32負列、#152的AI與#153的RGB仍未完成；限RUNTIME-E1，不提升整章或逐幀特效證據。唯一現況見[58](58-fd2-exe-re-coverage.md)。

2026-10-04：#152 指令7已依[亂數交錯主契約](../data/ida/fd2_command7_target_rng_20261004.json)達有限CONFORMED／RUNTIME-E1。正式玩家與AI owner逐目標resolve，命中的全部NumericMarker消耗共用亂數，超過五段HP上限仍計入；miss推進handler但不抖動。首次T3差異與T4入口狀態已修正，已完成節點序列一致。完整章未驗收，後續攻擊比較點的stage copy未完成另登錄[#155](https://github.com/wicanr2/fd2_re/issues/155)，#153／#154仍開啟；不提升傷害、存活、選目標或整章PLAYER-E2。唯一現況及完整驗證依[58](58-fd2-exe-re-coverage.md)。

2026-10-04：#155已依[stage主契約的補正](../data/ida/fd2_ch24_stage_runtime_20261003.json)關閉驗證工具的錯誤拒收。sub_24D22只旋轉0x53AFF記憶體，不撤回已完成的VGA發布；Go重播與獨立Python比較仍依最後完整copy承接相位，未知來源／參數、未發布與截斷拒收保留。正常攻擊seq1840恢復對拍，整份正常重播可完成且AI順序一致。整份影像報告仍failed，#153及#142不提升；數字、雜湊與範圍依[58](58-fd2-exe-re-coverage.md)。

2026-10-04：#153已依[stage主契約的延後圖片補正](../data/ida/fd2_ch24_stage_runtime_20261003.json)達有限CONFORMED。原版按排程記錄狀態，PNG延至VGA copy完成；Go與獨立Python現在依同一呼叫者完整發布推導圖片相位。正式繪圖流程與原版狀態不改，未知邊界／來源／參數仍拒收。正常選取全RGB及整份影像門檻通過，原版未知介面、晚期計畫與保存仍使整章failed。#142／#154保持未完成，驗證、命令、雜湊與範圍依[58](58-fd2-exe-re-coverage.md)。

2026-10-04：#156依[指令6主契約補正](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)達有限CONFORMED。正式共用owner保存首次mode3座標搬移、非零側mode4／5的0/1與2/3/4分層，以及target／九張轉場後的counter與secondary。固定#33雙目標序列及既有正常收據回歸通過；影像門檻通過不代表本次所有target影格已逐幀對拍。#154負列仍原子拒收，#157數值亂數交錯另待RE，整章#142及DP政策不變。驗證數字與限制由[58](58-fd2-exe-re-coverage.md)承載。


2026-10-04 #157 補正：指令6命中數字抖動與下個目標判定已依[主契約](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)接入正式玩家／AI路徑，達有限 CONFORMED。每個命中 marker 都消耗亂數，超過五段 HP 後仍繼續；落空及九張轉場只傳遞動畫 state。全序列預建後才准許 Draw 發布 MP／HP，完成時才提交 RNG。前述「#157另待RE」已由正常原版逐次 trace 與受控規則測試取代；章驗收與負列限制仍由[58](58-fd2-exe-re-coverage.md)承載。


2026-10-04 #158：原版分類器依[節點主契約](../data/fd2-chapter-node-comparison-contract.json)補足sub_16C57等待期的頭像巢狀返回配對。固定EXE指紋、mouth owner與portrait helper同時成立才辨識dialogue，保持既有外層owner優先與unknown拒收。正常r6 seq2254已獨立對上重製dialogue；前述「原版未知介面造成節點拒收」由此補正取代，整章計畫與保存仍未達。驗證數字與範圍見[58](58-fd2-exe-re-coverage.md)；#38像素相位、#154負列與#142章驗收不變。

2026-10-04 #159 READY：#154窄原版試驗在施法前因工具漏收await_ui:spell退出。等待清單補既有spell，main先驗整份計畫再送鍵；新分類、原版狀態與遊戲規則未改。失敗樣本與修正契約見[指令6主證據](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)的normal_probe；實測與範圍依[58](58-fd2-exe-re-coverage.md)。

2026-10-04 #159 CONFORMED：法術等待正常收據與整份計畫送鍵前檢查已通過；主契約保留115項Python回歸、1774/1774原版前綴與正常spell seq22。#154已取得真實負列與12個原版target viewport，正式compositor仍拒收。另[玩家範圍中心主證據](../data/ida/fd2_player_command6_cursor_center_20261004.json)證實#160的直接enemy中心限制過嚴，達RE-CLOSED／DRAFT；正式UI實作與#154獨立，驗證數字、未知consumer與章層級見[58](58-fd2-exe-re-coverage.md)。

2026-10-04 #160：經[玩家中心主證據](../data/ida/fd2_player_command6_cursor_center_20261004.json)的READY審查，正式指令6白名單與confirm已改用游標Cell；先驗selection field／cursor gate，再從中心建effect名單。共用field分支原已允許空名單，但白名單缺6，先前「指令6selection UI已可進target」由本次直接反例補正。既有AI、其他指令及演出交易沿用。驗證範圍見[58](58-fd2-exe-re-coverage.md)：#160有限RUNTIME-E1，正常非零側演出仍由#154原子拒收，章台帳不變。

2026-10-04 #161／#162 補正：完整target影格原型已揭露正式指令6固定LUT11、缺actor與packed命中色調／pose及HP持續base的缺口。#161具型別窄規格達READY，正式尚未修正。#162依__CHP控制字修正向零取整；同源原型12張索引與RGB全0差異，沒有遮罩。隔離前置列不等於原版heap，#154方案待共同決策，正式仍拒收，#160仍未完成。唯一驗證及狀態見[58](58-fd2-exe-re-coverage.md)。

2026-10-04 #161：已審查caller組圖接入正式LUT15、actor末幀、packed target色調／pose與持續base。Shade／Pose／Jitter只在施法開頭初始化，跨目標落空與轉場保留；display只消耗已證numeric marker，末端RNG須等於damage plan。HP marker先更新持續base，下一張才顯示新HP。全序列預建、失敗零交易及嚴格工作區guard維持。

同源固定槽探針的11張正式composer完整影格與dosgolem原版索引／RGB全0差異；第7張仍按#154負列拒收。12張全圖一致是隔離原型，未證明正式非零側全程施法或新增PLAYER-E2。#161／#160／#154保持開啟，章台帳與既有隊伍政策不變。唯一分層現況見[58](58-fd2-exe-re-coverage.md)。


### 2026-10-04 END 回復的正式兩輪發布

已證實的原版writer／consumer及READY審查見[主契約](../data/ida/fd2_end_turn_recovery_20261004.json)。正式END與自動END先計畫候選及完整預建兩張索引畫面，不先改HP。mode2的4DDD7以第三引數stride低byte填C8，保留opaque source0與透明孔；第四引數FD未消費。第一輪所有候選共用一次viewport／sample4，第二輪原子提交HP與bit7及Acted投影，mode0 raw sprite恢復後發布第二張，再正式11CAC與selector1事件。

等待期間由專用owner持有Draw／Update，阻擋輸入、AI、重入END與存檔。缺素材或計畫過期則零HP／flags寫入，HUD gate復原；有原版runtime/view出處時禁止退回舊數值路徑。initial BIOS tick採既有54.925493ms近似，兩個零tick各保留Draw邊界，不宣稱DOS wall-clock一致。原版初始畫面的HUD與游標已在work內，即使gateB寫0仍保留到下一次重畫。完整相位比較及限制見[介面矩陣](57-ui-evidence-matrix.md)與[58](58-fd2-exe-re-coverage.md)。

## 2026-10-04 #163 AI原地回復caller符合規格

[caller規格](../data/ida/fd2_ai_idle_recovery_20261004.json)經READY審查、實作及同源比較已CONFORMED／RUNTIME-E1。既有13FD4／1DA16／4DDD7 bytes決定三個邊界：初始畫面、C8寫入Mask、mode0原圖恢復。正式consumer依序發布，sample4在初次Draw之後，第三Draw之後才提交HP。保留raw gate／maxHP/5。舊「三張為decode、reset、重複reset」的consumer說明由本節更正，不重做數值與caller路由。

正常原版接受分支與同源raw E1的三張完整索引／RGB均0差異，HP只在最後182→184。證據、相位與時間限制見[介面矩陣](57-ui-evidence-matrix.md)及[58](58-fd2-exe-re-coverage.md)。不新增整章PLAYER-E2，不把其他mode2 caller一併宣稱已驗收。

## 2026-10-04 #164：獨立節點來源的唯一動作配對

[節點主契約 extension164](../data/fd2-chapter-node-comparison-contract.json)已 CONFORMED。同一 seq 的原版 actions 全部保留，依既有 kind／mark label 映射取唯一相符者；零匹配與多匹配拒收，不依 UI 或紀錄順序挑選。報告保留原始 kind／label、候選數與匹配數，節點比較版本為3。

原版停在已閉合 sub_16C57 的精確 EIP16D0A，且固定 EXE／原始返回1ACEE同時成立才分類對白。既有外層 owner 優先與 unknown 拒收保留，不改正式 runtime、亂數或畫面閾值。第七章目前 Game 同源完整重播通過，歷史原版來源與未比較點見[58](58-fd2-exe-re-coverage.md)及[回歸收據](../data/ui-traces/parity-ch07-node-regression-20261004.json)，不新增章 PLAYER-E2。


## 2026-10-04 #52：第十二章故事背景與起手交接有限驗收

正式第十二章已接回11句原生對白版面，並依已證實聚焦重繪及同一LOADCH交接工作緩衝。正常路徑起手及方向鍵第二次選取完整畫面一致，達有限RUNTIME-E1。後續移動殘差未閉合，#52仍開啟；整章及PLAYER-E2門檻不變。唯一現況、回歸與限制見[58的本節](58-fd2-exe-re-coverage.md#2026-10-04-52第十二章故事背景與起手交接有限驗收)，來源與雜湊見[主證據validation](../data/ida/fd2_terrain_mode3_review_20261001.json)。


### 2026-10-04 #52：向上移動地形契約 READY

[walk_terrain_writer](../data/ida/fd2_terrain_mode3_review_20261001.json)已閉合13185必要caller、127A9／127E0／129EC／12AC6 consumer的原始IDA9.4指令與bytes。相機非頂端時地形使用55C8、cameraY-1、13×9；viewport只在unitY-cameraY<2時逐拍減4×456；單位與前景不加這個位移。規格限battle_ch12/map11正常玩家向上walk，逐拍更新保留work，非法來源原子拒收；其他方向與caller不泛化。runtime_spec已READY，尚未實作／驗收，不宣稱父#52完成。


### 2026-10-04 #52：向上移動地形有限驗收

[walk_terrain_writer.runtime_spec及validation](../data/ida/fd2_terrain_mode3_review_20261001.json)已有限CONFORMED／RUNTIME-E1，取代上一節READY現況。正式第12章正常玩家向上walk每拍合成13×9偏移地形與既有單位／前景，按原始camera判準複製viewport。正常LOAD→城鎮→整備→故事→戰場→兩次移動，有／無Draw都保留原版tile41 literal118；mode3的一般重繪不改寫它。motion0/7、缺bank、負相機、aux／parallax六種非法輸入均原子拒收。

目前951cb55f原版短探針九張均在640px內，行為／節點／交易通過；100的完整圖0差異，94的完整圖仍210px、65仍88px，均如實保留。九張未達完整章12張門檻，存檔未抽樣，不宣稱全章或六拍全部畫面一致。

歷史a9bcd621的完整來源重播155／155 AI入口、零順序分岔；兩側22987-byte存檔SHA-256仍同為6e8823cae90191bcf7813841a5e9a514f119a717be3a24762231c8a6de8af821。原17點現15個地形像素相同，3137／3152仍各一像素未閉合；其他完整畫面殘差不遮罩。1528／2030原版未知wait仍嚴格拒收，沒有冒稱新oracle完整章通過。完整Go19套件最終回歸通過，字串98項處置不變，教訓guard通過。父#52、#154與章台帳20/30不變，下一步只追後段兩點的有界writer。


### 2026-10-04：#52 後段游標重繪修正，16／17 地形點一致

現況以 [mode3 主證據](../data/ida/fd2_terrain_mode3_review_20261001.json) 的 late_attack_work_writer.cursor_helper 為準，取代前段15／17的現況數字。原版12CEA逐格消費鍵盤重繪；cameraY21→20→19時，固定FDSHAP_022的tile37 literal118先被tile82 literal116覆寫，tile27再保留。原始位元組分別位於檔案偏移0x5BAA／0xC49D，透明header在0x446D。正常LOAD診斷有無Draw均得到相同結果；截圖輔助函式原略過camera20，修正後共用FocusNativeMapCursorSteps與nativeCursorStepHUD，不注入原版像素。

正式歷史來源重播155／155 AI入口、零順序分岔；原3137整張畫面零差異，原17點現16點地形相同，只有3152仍差一像素。275張完整比較的behavior與transaction通過，1528／2030的原版unknown wait仍依既有規則拒收。22987-byte存檔SHA-256仍同為6e8823cae90191bcf7813841a5e9a514f119a717be3a24762231c8a6de8af821。Go19套件回歸通過，98筆字串處置不變。

IDA LE 28AFD..28B08與29063..290C7證實物理攻擊釋放並重新配置0x25680-byte地圖work，再進11CAC(1)。這不證明malloc初值為0，故3152不以清緩衝猜補，後段原版有界trace另記於同一主證據。此切片只列有限CONFORMED，父#52、#154及20／30章台帳維持原狀。

本輪六回合原版trace已完成，106121筆未封頂，控制3132／3134／3149的PNG與現行951來源逐位元組相同。原版在同一0x18BEB4位址重用地圖work與戰鬥copy plane；28F4D→11EB0覆蓋目標0x19CF8B，之後仍有4E63D／2935B寫入。這排除整塊清零的修法，3152來源仍列DRAFT；詳見主證據buffer_reuse_trace。

### 2026-10-04 #167：透明底色的工具政策限制

[主證據 oracle_heap_policy_correction](../data/ida/fd2_terrain_mode3_review_20261001.json)更正前節「基址重用排除空白緩衝」：目前dosgolem配置器在reuse時clear整段，原版實體malloc初值仍未知。3152保持一像素差異，列ORACLE-POLICY-LIMIT；不把工具清零接入正式remake或稱17／17通過。16點已相同的有限驗證保留，#52仍開啟。

正式Docker入口的runner.json已記錄near_heap_policy與配置器／caller雙來源hash；未知來源標unknown，原版配置器parity標unverified。工具驗證通過，未修改引擎、dosgolem配置器、章門檻或#154政策。唯一數字、來源及目前狀態見[58](58-fd2-exe-re-coverage.md)。#166固定BG／TAI缺陷獨立處理。

### 2026-10-04 #166：正常物理場景素材快照

正常玩家、一般AI與mode11改由[READY子契約](../data/ida/fd2_physical_background_selection_20261004.json)預檢raw record、可變地圖control、攻方FIGANI header與分離BG／TAI，再發布演出快照。缺來源時不寫方向、HP或RNG；反擊沿用場景。BG原生座標(0,50)，TAI為(164,157)，index0及透明mask分開處理，不依素材寬高置中。快照不增存檔欄位，演出保存限制沿用原owner。

此項只達正常BG／TAI來源的RUNTIME-E1與有限選擇CONFORMED。獨立敵方場景、非零header滑入、完整GPU影格及work續接仍在#166；目前驗證與停止線只見[58](58-fd2-exe-re-coverage.md)。#167配置器未知不由BG清零補值。

### 2026-10-04 #166：零header物理前導與原生狀態欄

[有限CONFORMED子契約](../data/ida/fd2_physical_background_selection_20261004.json)新增明確memset base、actor panel→BG→target panel及mode0九次present。正式Game先原子預檢panel raw+6／+8、單位index、完整分離UI、兩側idle、TAI與六位DAC，再發布快照。前導須Draw確認才推進，counter不重播；兩側HP仍使用現有演出步進，更新原始panel record，沒有猜補新的傷害時序。

正常玩家與獨立敵方的完整前導末格，以及正式GPU九張畫面的驗證範圍見[58](58-fd2-exe-re-coverage.md)。非零header雙BGscroll、完整2939D與戰後work仍未CONFORMED；這段不增加章驗收，也不變更原版實體近堆未知政策。

### 2026-10-04 #166：非零旗標首次轉場

[首次轉場契約](../data/ida/fd2_physical_background_selection_20261004.json)已接入正式物理場景。actor panel→actor BG的前導base、header2個departure及雙方向helper保留原始raw+6分支；29DED是9+10格且target base包含TAI，29C90為10+10格且不加TAI。全部來源在結算前驗證，Draw確認才推進，完成後從header2接續尾段。快照不新增存檔格式。

有限CONFORMED只涵蓋首次raw+6零場景的完整prefix。相反方向非零影格、完整2939D、連擊、counter與work交接仍待驗收。前節「非零scroll未實作」的現況由本節取代；唯一測試數字與來源見[58](58-fd2-exe-re-coverage.md)。


### 2026-10-05 #166：正常物理演出的逐揮owner

[逐揮子契約](../data/ida/fd2_physical_background_selection_20261004.json)的READY審查先於正式接入。正式場景的HP、idle byte計數、index33、raw圖層順序與cue由結算一次的AttackStrikes／CounterStrikes產生，演出不讀寫戰鬥RNG。反擊沿用caller的雙BG與共享base，重設本次2939D的idle／phase。非零header按每揮重播departure，header1等於1且尚有揮次時返回actor背景；零header最後恢復TAI與雙方idle。

所有分離FIGANI、BG／TAI、panel與可能counter音效銀行在方向／HP／RNG前預檢。header4依原始六byte表選FDOTHER48..53，禁止archive fallback。cue-only descriptor不要求Draw；每個present須由Draw確認，GPU資源在游標前進及結束時釋放。counter需要caller未準備的非零BG layers時明確拒收，不猜造緩衝。無原生地圖場景的既有相容呈現維持原scope。

平台播放以60Hz消費20／40ms及BIOS等待，不宣稱DOS硬體wall-clock一致。原始PCM取樣率依既有硬體規格近似，來源與公式沿用[聲音契約](../data/ida/fd2_physical_background_selection_20261004.json)的validation.separated_sfx；不深入硬體driver或ISR。本次單次MISS有限CONFORMED，其他原版影格及work仍待驗；唯一統計與回歸結果見[58](58-fd2-exe-re-coverage.md)。本節取代前節完整尾段尚未接入的目前狀態，不增加存檔欄位或章PLAYER-E2。


### 2026-10-05 #166：原生counter的固定phase驗收

[主契約counter子規格](../data/ida/fd2_physical_background_selection_20261004.json)新增零header主攻命中／counter未命中的有限CONFORMED。重製端由原版攻擊前raw記錄及既有typed地形、物品、建構資料結算一次，再使用正式main／counter owner；沒有供值Damage、Missed或反擊資格。建構槽加成限制仍適用，只驗收演出，不驗收傷害、存活或敵方選目標。

原版逐幀取樣分成固定兩個phase邊界。前導在DAC更新後比較，逐揮與最後恢復在已審查的copy出口比較。兩份控制與checkpoint狀態須逐byte相同；不能以搜尋候選格或忽略RGB代替這個條件。正式Game的copy、色盤及時序未改，GPU驗證沿用同一owner。唯一數字與剩餘gate見[58](58-fd2-exe-re-coverage.md)，較早「counter原版影格全部未驗」的現況由本節取代；不新增存檔格式或章PLAYER-E2。


### 2026-10-05 #168：正常物理演出返回的 VGA 寫入

[主契約physical_map_return_spec](../data/ida/fd2_physical_background_selection_20261004.json)以既有IDA LE 290AC..290BD的明確memset定義正常原生owner收尾。最後Draw與delay完成後、after續行前清除VGA，之後由原有地圖／行動收尾consumer重繪。非原生相容owner沿用原流程。

重新malloc的map work初值仍未知，本修法不改寫它。VGA回歸與完整演出／GPU通過，正常重播與存檔結果只見[58](58-fd2-exe-re-coverage.md)；不外推完整map work或整章PLAYER-E2。

VGA寫入切片已有限CONFORMED，原始work與整章限制保持；相稱回歸的完整範圍見58及主契約。


### 2026-10-05 #166：非零攻方側別的有限演出驗收

[physical_tail_spec.opposite_side_acceptance_extension](../data/ida/fd2_physical_background_selection_20261004.json)已依正常BIOS鍵盤取得的首擊達有限CONFORMED／RUNTIME-E1。正式結算器從同源原始記錄及既有具型別資料結算一次，場景呈現控制未修改；只擴充固定來源測試與收據，未改正式規則、資料格式或存檔。

固定色盤時序與呼叫端分界先審查為READY。原版完整擷取保留後續地圖重畫，但其驗收範圍另屬工作緩衝交接，不隨演出通過。oracle的normal_player_path_verified維持false；建構槽加成數值只核對演出輸入，不升級PLAYER-E2。唯一統計、完整命令與限制見[58](58-fd2-exe-re-coverage.md)及上列主契約。此節取代先前所有相反原始側別非零影格尚缺的現況；連擊、命中反擊、DAC0／音訊與工作緩衝仍待驗收。


### 2026-10-05 #169：正常物理返回等待

正常body owner在所有逐揮job完成後保留最後影格，依17AA9(6)等待六個BIOS刻度，才清VGA與after續行。等待期不新增present、重播cue或消耗RNG；cue-only尾項保持順序。原版控制流及READY審查見主契約，時間沿用既有BIOS規格近似。

[主契約physical_return_wait_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)保存完整命令與限制；唯一驗證數字及目前狀態見[58](58-fd2-exe-re-coverage.md)。本節補足#168的caller等待，未驗收map work。#170現已有限CONFORMED，見後文；完整map work、章門檻與PLAYER-E2保持。


### 2026-10-05 #170：物理音效與正常返回順序

[physical_sound_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已有限CONFORMED／RUNTIME-E1。正式body以專屬PCM owner替換同通道聲音；已宣告原生map在結算前預檢，正常返回先執行普通11CAC合成，再stop、清atk與after。來源失效禁止續行；一般UI、title與nil bundle相容範圍保持。

這閉合既有map consumer的呼叫順序，未驗收重新malloc的work初值或完整返回影格。平台PCM生命周期不提升人耳、硬體波形或章PLAYER-E2。唯一驗證數字、失敗修正及目前狀態見[58](58-fd2-exe-re-coverage.md)；#166的完整map work、DAC／人耳及其餘演出仍待驗收。

### 2026-10-05 #166：零旗標命中反擊的驗收擴充

[主契約counter_hit_acceptance_extension／physical_counter_hit_validation](../data/ida/fd2_physical_background_selection_20261004.json)已有限CONFORMED／RUNTIME-E1。原版第十二章首次敵方主攻與友軍命中反擊，從80-byte資料、明示的同控制移動結果及既有具型別規則結算一次，再由完整原版畫面與正式GPU驗收。原始camp 1映射Ally；HP與RNG只固定演出輸入。READY先於新增測試，正式程式未修改。

本節取代前段「命中反擊全部尚缺」的現況。完整數字、來源、命令與唯一分層狀態見[58](58-fd2-exe-re-coverage.md)。非零連擊／返回轉場、DAC0／人耳音訊與完整地圖工作緩衝仍未驗收；章台帳、存檔主線、#167工具政策與PLAYER-E2保持。

### 2026-10-05 #171：逐格同時點單位收據

[physical_frame_unit_records_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定工具CONFORMED。既有oracle以預設停用的唯讀旗標，在接受PNG的同一指令時點保存單位原始列；無效來源明示false。正式控制、原版記憶體及擷取時序未修改。

這補齊#166返回地圖的同時點單位來源，未驗收重製端完整地圖。唯一驗證數字與限制見[58](58-fd2-exe-re-coverage.md)。舊近堆政策收據保留；新增來源只經唯讀差異審查，不提高原版配置器或PLAYER-E2等級。

### 2026-10-05 #172：物理返回的11CAC(1)色盤閘門

[physical_return_palette_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1。正常物理返回與候選預檢改用同一caller入口，只略過4DFCC的steady palette cycle，保留其他地圖層、時鐘及map→stop→after。普通重繪與取寶背景仍走原有更新。

這補正#170以普通composer接回原版11CAC(1)時漏掉的參數閘門。原版直接branch與stack writer已由既有IDA證據複核；正式反例先紅後綠。唯一數字與分層現況見[58](58-fd2-exe-re-coverage.md)。#173仍DRAFT，完整返回地圖不得用候選phase冒充同時點來源，章與配置器限制保持。

### 2026-10-05 #173：同時點工具與clock邊界

[physical_map_runtime_spec／tool_validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定工具CONFORMED。既有IDA欄位寬度先複核為RE-CLOSED／READY，再改唯一oracle；clean來源提交推送後，以原槽／seed／輸入與窗口重生，原控制、停點、trace欄位、完整PNG及metadata保持。唯一數字與來源見[58](58-fd2-exe-re-coverage.md)。

這補齊#166完整map消費端的raw globals／view／units／palette來源，未驗收重製map或PLAYER-E2。入口與copy出口BIOS已有不同，不能以凍結單一刻度替代各層clock來源，也不由output反推input。#171舊收據與#167工具政策保持。首次wrapper缺掛載與收尾計數含子案例的診斷已訂正，原日誌保留；本批沒有修改正式引擎。

### 2026-10-05 #166：完整返回地圖的限定驗收

[physical_map_return_acceptance_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1。正常LOAD／整備／出戰取得正式地圖資料，再匯入唯一11CAC入口的raw units／view／globals與獨立DAC。正式finishAttackPresentation走合成、停止與續行；原版PNG只在合成後供比較，不作輸入。此節取代前段「返回地圖所有正式consumer尚未驗收」的接手狀態，範圍限本次第十二章enemy23→Ally14命中反擊的普通返回。

完整畫面與色盤通過；單位保持。BIOS單次採樣仍屬hardware-spec approximation，原版後一shift latch與重製不同，不宣稱逐時鐘一致。正式Game保留work，本例通過不證明一般配置器初值或生命週期。其餘返回分支、非零連擊與DAC0／人耳音訊保持在[#166](https://github.com/wicanr2/fd2_re/issues/166)，不新增PLAYER-E2。

DRAFT診斷與READY先於正式assertion；正式程式未修改。唯一數字、目前狀態及完整命令見[58](58-fd2-exe-re-coverage.md)與主契約；#167及章台帳保持。

### 2026-10-05 #174／#175：HUD週期與弓手返回地圖

[主契約physical_map_hud_cycle_validation／physical_own_map_return_acceptance_validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1。原版1297D先推進idle，1ACF3再讀取；正式HUD曾在推進前取得舊快照，現改讀本次候選idle。兩個caller與拒收原子性均有反例與通過收據。

弓手的選幀指標與B24來源一致。剩餘差異來自驗收工具在raw匯入後呼叫新單位constructor，把姿勢重設；現於constructor後恢復原始呈現資料並逐筆核對。正式unit blitter保持。原先拒收收據保留，#175的「正式弓手選幀尚未閉合」診斷由原版指標與測試資料流反證取代。

我方弓手與既有敵方／友軍反擊的普通返回完整畫布通過。原版弓手首次copy的DAC全黑，驗收另檢查indexed資料與整份色盤，不能單靠RGB相等。時鐘仍為hardware-spec approximation，原版配置器與一般work生命週期未證明。正常章重播的行為與存檔保持，整章節點／畫面仍按既有門檻拒收；不新增PLAYER-E2。唯一數字與命令見[58](58-fd2-exe-re-coverage.md)，父項[#166](https://github.com/wicanr2/fd2_re/issues/166)保持開啟。

### 2026-10-05 #166：主攻命中、反擊MISS的普通地圖返回

[physical_counter_miss_map_return_acceptance_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1。原版固定槽、seed與正常鍵盤輸入保持；新收據只延長擷取窗口並補同時點raw。caller區分了演出最後一次copy與普通11CAC(1)返回，原版PNG只於正式合成後比較。

完整indexed、RGB與色盤通過；單位與palette phase／tick保持，after續行。本例DAC全黑，indexed閘門另行通過。前段「此分支返回尚未驗收」由本節取代；其餘歷史失敗與原始收據保留。正式引擎未改，只新增經READY授權的固定案例wrapper。

本例Game合成前work未配置，因此仍不能驗收一般保留工作緩衝的生命週期。時鐘沿既有hardware-spec approximation；特殊分支、音訊人耳確認、#167工具政策及20/30章台帳保持，不新增PLAYER-E2。唯一數字與命令見[58](58-fd2-exe-re-coverage.md)；[#166](https://github.com/wicanr2/fd2_re/issues/166)保持開啟。

### 2026-10-05 #176：正常物理owner完整DAC與工作緩衝返回

[physical_owner_return_dac_spec／validation](../data/ida/fd2_physical_background_selection_20261004.json)已限定CONFORMED／RUNTIME-E1。原版正常caller在最後body漸暗後重建map，停止音效，再將map漸亮才續行。正式Game重用既有palette ramp，分別使用最後body與重新合成的map索引畫布；最後Draw後才交接after。

固定ch08正常Game在進場後同步一次原版輸入，resolver只結算一次；已有work storage持續沿用，preflight未發布candidate。前置map、黑map中間時點、最終可操作map、完整DAC序列及GPU通過。舊孤立helper不能證明一般owner交接的限制，現由這條有限垂直鏈補足；原版heap重新配置的生命週期仍未宣稱已知。先前r1只驗黑map的收據保留為中間時點，不冒稱完整caller返回。

章重播的離屏helper現依正式Draw優先序，避免在map漸亮時繪製已dispose body。標準Go、既有完整物理場景／map返回、章AI順序及存檔保持。章節點／畫面仍按既有門檻拒收，時鐘保持hardware-spec approximation，不新增PLAYER-E2。唯一數字、命令與雜湊見[58](58-fd2-exe-re-coverage.md)。特殊旗標／非零連擊補驗與人耳音訊維持原限制；#167及#154未決方案不變。

本輪[#176](https://github.com/wicanr2/fd2_re/issues/176)完整DAC交接與[#166](https://github.com/wicanr2/fd2_re/issues/166)指定正常物理抽樣／work交接接受條件已滿足，遠端均已結案；提交結果另追加。這不代表整個戰役或所有戰鬥分支已驗收。


## 2026-10-05 #35 確認框共享相位補驗

[主證據](../data/ida/fd2_confirmation_pulse_20261005.json)與[有限驗收入口](../../remake/cmd/fd2/native_confirmation_pulse_oracle_test.go)
已限定CONFORMED／RUNTIME-E1。原版19953入口只重設53C57；53C13與53C17由確認框／17898共用，
接受／取消才把53C13歸零。選中圖格取計數器除二，沒有固定cell49的起始契約。
19B21先sign-extend BIOS低字，再以32位減53C17；差值0或1才等候，負差值也進一次。
19B51保存第二次讀值，不能與比較讀值混用。正式host-time adapter的短間距仍為硬體規格近似。

第4、5章指定四個確認框已由受版控工具補驗為0；原單相位60及完整章來源雜湊保存在主證據。
正常LOAD→提示→ESC與正式GPU通過；戰後兩點只比較排版，沒有重跑長章、隊伍、交易或存檔，
沒有增加PLAYER-E2。唯一數字與目前驗收結果引用[58](58-fd2-exe-re-coverage.md)。
第6章及其他章的舊YES差異保留為歷史觀測，不因四點補驗改寫其他章數字。


## 2026-10-05 #38 嘴型與循環色候選勘誤

[主契約](../data/ida/fd2_parity_mouth_cycle_20261005.json)與[有限候選](../../remake/cmd/fd2/chapter_parity_preparation_mouth_test.go)
已限定工具CONFORMED。seq1603的原始返回鏈證明是下一章整備確認框，舊酒店／16C57分類失效；
19953自身的初態、post-decrement與閉合重新取值沿既有IDA直接指令，不能套用16C57的倒數。

第六章指定嘴型及DAC三點已完整RGB補驗，兩次重製重播勝出PNG雜湊一致。
原版DAC循環caller為4DFCC；只使用16色完整匹配raw窗口的私有候選，不改正式時鐘或原版像素。
原始三點及章來源雜湊保留；其他章與第七章祕密商店的歷史觀測不由此次更新外推。
正式確認框缺少嘴型owner已另登記[#177](https://github.com/wicanr2/fd2_re/issues/177)。
唯一數字與完整結果引用[58](58-fd2-exe-re-coverage.md)，不新增PLAYER-E2。

## 2026-10-05 #177 確認等待的獨立嘴型狀態

正式19953等待改以ConfirmationMouthState保存局部Open與Countdown。
初態取2..31，closed舊值0經post-decrement轉為open/-1，下一合格tick閉回frame0並重新取10..39。
不共用16C57的MouthState.Tick；嘴型只由native_class_ui_lifecycle.go的同一合格BIOS更新推進。
共享YESNO state保存各caller的portraits，steady compositor只覆寫caller頭像；預建問句與開收框保持獨立。
每個Game的嘴型亂數與原生戰鬥RNG、SAV分離，Draw不取值；資產缺frame3於發布前拒收。
原版動態scope、host初始化與DOS取值時點的限制、完整驗證均見[主契約](../data/ida/fd2_confirmation_mouth_runtime_20261005.json)與[58](58-fd2-exe-re-coverage.md)。
不以這條短鏈宣稱教會、全caller、逐週期或整章PLAYER-E2。


## 指令環游標角色與正式呈現勘誤（2026-10-05，#34／#179／#180／#181）

原版179D5在17A9C、1741C在17544於四圖示後呼叫127E0，角色由12C0D取第一個同游標座標且byte5 bit0為0的raw記錄。現行indexed合成已接此consumer，正式Game.Draw也保留單次呈現與繪製生命週期。閉合順序、原始名稱、位元組、IDA9.4線性位址及固定EXE雜湊見[主契約](../data/ida/fd2_parity_ring_open_20261005.json)。

此前以殘差形狀推斷「開框中途」的說法已失效。第四、五章的原版返回鏈在17898等待／角色重繪，增加四步開框候選未改善任何點。真正差異是游標角色重繪與53C13閃爍。51A83的overlay_selector不能代替53C13。其他章沿用的歷史差異數仍保留，但不再據此宣稱同一成因或已補驗。

第五章舊end_turn缺before_seq，由原版同回合117F8→118C6／16FAE唯一正常Enter來源恢復，原始actions與SAV不改。完整章回歸、有限像素及正式GPU的統計只見[58](58-fd2-exe-re-coverage.md)；本輪沒有新增章PLAYER-E2。

## 2026-10-05 指令6限定隔離驗收（#154／#160／#161）

使用者已採用#154的限定隔離方案。正式組圖只對固定FDOTHER #32的完整具型別內容雜湊、Mode5／channel2／frame9／secondary及已證實座標保留一個前置寫入。獨立640-byte前置列不與背景、heap或存檔共用；其他負列與普通actor／target仍嚴格拒收。全序列預建及失敗零交易沿用。

#161的正式組圖與#160的正常游標確認已連成完整施法路徑，達限定CONFORMED／DATA-READY／RUNTIME-E1。正常鍵盤由標題CONTINUE進法術選單、我方中心、Escape取消，再確認施法至操作權返回；施法入口一次承接RNG3473。這取代前述「第7張仍拒收」、「12張只屬原型」及「#154待使用者決策」的現況說法，歷史證據與失敗成因保留。

固定第三方槽不增加章PLAYER-E2。目前dosgolem配置器政策仍標unknown，原版malloc與完整heap consumer未證實；雙目標轉場、演出其他階段及音訊不由12張target影格外推。唯一數字、完整命令、來源與產物雜湊見[指令6主契約](../data/ida/fd2_ch24_command6_work_bounds_20261004.json)的isolation_validation及[58目前狀態](58-fd2-exe-re-coverage.md)。


2026-10-05 #102局部診斷：[#183](https://github.com/wicanr2/fd2_re/issues/183)的CMC CPU缺口已修正並通過有限原版helper及正式啟動前綴。原生近堆首次配置仍停止，#184保留後續CPU缺口。局部人工free list、自然LE entry與章oracle分級保留；正式_nmalloc／_nfree政策、同r3到T8與既有章PLAYER-E2不由這項結果外推。現況及來源只引用[58](58-fd2-exe-re-coverage.md)與[#102主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)。


2026-10-05 #184／#185：原始配置器六項人工helper回傳，有限CPU契約CONFORMED；自然原生配置首次回傳仍未取得，#186保留SBB缺口。取代前述AND／PUSH GS未支援的現況，保留舊收據。人工free list不作章oracle，近堆正式政策、#102同r3至T8與章分級保持。唯一現況及完整命令見[58](58-fd2-exe-re-coverage.md)與[#102主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)。


2026-10-05 #186／#187返回鏈補驗：限定SBB19與XCHG87已通過平台回歸及原始入口，
取代前述「#186保留SBB缺口」的現況。#188的POP GS平台回歸通過，
自然返回仍因未知GS selector阻塞，段映射另登記#189；不任意登錄descriptor。
原版中間非零EAX不當作完整配置回傳。正式近堆政策、#102同r3到T8及章分級保持。
唯一現況、數字及重生命令見[58](58-fd2-exe-re-coverage.md)與
[#102主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)。


2026-10-05 #188／#189：已由同源受版控自然入口找到啟動GS合法還原漏項，
原始首次caller與合法非零指標／ABI已通過，兩案結案。這取代前述首次返回阻塞現況，
歷史收據保留。GS一般位址仍未知；目前只需已設定值的保存／還原，不建立假Descriptor。
原生配置／釋放整合及#102同r3到T8尚未完成，不外推全heap或章PLAYER-E2。
唯一數字與重生命令見[58](58-fd2-exe-re-coverage.md)與
[#102主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)的allocator_first_return。


2026-10-06 #190／#191：原始近堆在完整既有平台與固定唯讀資料下，
自然配置／釋放／已釋放指標再配置已通過有界診斷。#190限定TEST契約結案，
#191保留正式oracle原生profile整合。取代前述僅首次配置已驗的現況，保留舊收據；
rootless／缺IO的診斷結果不當正式對拍。正式近堆、#102同r3到T8及章PLAYER-E2未提升。
唯一數字、命令與來源見[58](58-fd2-exe-re-coverage.md)及
[#102主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)的allocator_natural_lifecycle。


2026-10-06 #191已結案：唯一正式oracle／wrapper可明示原生近堆模式，
BOOT與正常標題方向鍵有限CONFORMED，取代前述正式整合DRAFT。
預設adapter保持，周邊沿既有硬體近似；#102同r3到T8尚未重跑，章分級不升。
來源、模式、可重跑命令與唯一數字見[58](58-fd2-exe-re-coverage.md)及
[主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)的allocator_formal_native_profile。


2026-10-06 #102／#192／#193／#194：正式 native 同 r3 到 T8，原版 T8 END
另遇 word ADD 83 缺口；#192 的CPU與此前native前綴接續通過，同r3原版計畫已走完戰後及酒店存檔。
舊 adapter 前綴與 native 的 RNG／殘值不同，父 #102 保持。
正式 Game 新來源重播的首個行為分岔是 T6 敵方換手後，登記 #194；
後續 BG 預檢拒收 #193 屬分岔後狀態，尚非原版同狀態 caller。
既有 r4 章驗收保持，不新增 PLAYER-E2。唯一現況、來源、收據與下一 gate 見
[58](58-fd2-exe-re-coverage.md)及
[主證據](../data/ida/fd2_ch18_oracle_stosb_20261003.json)的 allocator_native_chapter。


### 第十八章 #194：AI 無尾端動作與回傳分離（2026-10-06）

狀態 CONFORMED-14ef0-return。原版局部caller及同native完整Game已驗證；既有handler選擇保持。
三個 signed score 全部小於6才回0。三者同分且至少6時沒有尾端動作，
但 0x15041 清 [0x51A83]、0x1504B 回1；mode0 caller因此不進 0x14121。
具型別結果分開保存 Tail 與 Accepted。接受但無動作時原地交共用成功收尾，
不聚焦、不尋路、不回血；未接受才進既有mode後備。來源閘門及存檔格式保持。
驗收與未完成限制見[主證據](../data/ida/fd2_ai_14ef0_return_20261006.json)。

### 2026-10-06 #33／#195／#196 第十七章event40完整資料流

event40由增援後接鏡頭(17,37)及text1三句，原始ranges與既有lower完整保留。正常Game已消費對白並保持同來源四gate及酒店整檔SAV，限定CONFORMED／RUNTIME-E1，章PLAYER-E2保持。原版死亡獎勵訊息的16D05＋1ACEE由固定EXE直接指令補分類，未知來源仍拒收。測試環境補真正os與明示adapter，正式政策未改。唯一現況、數字及限制見[58](58-fd2-exe-re-coverage.md)、[event40主契約](../data/ida/fd2_turn_event40_20261006.json)及[節點契約](../data/fd2-chapter-node-comparison-contract.json)的issue195；#33整體仍未完成。

### 2026-10-06 #102 原生oracle驗收定案

使用者採用同native前綴一致、T8接續及完整Game四閘門／存檔驗收，取代舊adapter前綴相同要求。舊RNG／殘值差異保留，不宣稱兩profile一致；既有章PLAYER-E2保持。唯一證據、數字及限制見[58](58-fd2-exe-re-coverage.md)與[主契約acceptance_decision](../data/ida/fd2_ch18_oracle_stosb_20261003.json)。

### 2026-10-06 #41 最小重繪 owner 與 #52 原生勘誤

死亡演出的最後steady frame只對私有candidate經既有redrawNativeMapHUD評估，
前段及rollback不提前發布。已證實196CB的戰場END／死亡獎勵closing在最後restore已Draw後、
原continuation前評估；共用城鎮job、開框與choice不推定重繪。
兩項READY先於實作，局部拒收及正常新章短前綴驗證已通過；
未覆蓋owner仍保留40節的未接狀態，#41不關閉。

IDA原始bytes確認1D3FF屬玩家command確認前重繪，15510屬簡略演出，
不能歸到普通物理完成。新短原版收據已補1D3FF雙gate／view，正式consumer尚待規格（2026-12-08起Rust已接，見§#40）。
#52的新native來源仍有地形像素差異，舊adapter清零只能解釋舊收據；
不由目前remake已有116推定原版118最後writer。
唯一數字、來源與限制見[58](58-fd2-exe-re-coverage.md)、[HUD契約](../data/ida/fd2_hud_redraw_20261006.json)及
[地形契約](../data/ida/fd2_terrain_mode3_review_20261001.json)。

### 2026-10-15 第25章流程接線與保存邊界

第25章四次24B4D揭幕沿LOADCH故事載體組幀，輸入組裝結束恢復`g.st=nil`，不發布可操作戰鬥。
戰場入口補原版六座標及繼承HUD來源。event56依完整86-byte證據轉寫鏡頭、援軍、ACTING74、
text5與姿態重設，READY先於正式／canonical接線。AI指令10～12的三個正式評分caller
傳入已有1F183目標閘門，以同狀態raw record索引判定；缺來源與越界仍拒收。

2026-10-15首次完整Game走到戰後酒店，行為／節點通過，保存差異使章驗收失敗，歷史收據保留。
2026-10-16使用者接受逐筆揭露，先達READY再接有界保存政策；真實Game重新重播通過，
交易明示accepted_disclosed_difference及bytes_equal=false，章依111例外登記PLAYER-E2。
政策只接受已確認的來源、實檔SHA及完整差異清單，其他差異與預設strict仍拒收，未知語意保持。受版控控制器只補正常自用既有神聖之水，
按八格左移及尾flag驗證，沒有鎖HP或新增物品。原始定位、READY規格、驗證與限制
只存[event56主契約](../data/ida/fd2_turn_event56_20261015.json)；現況見[58](58-fd2-exe-re-coverage.md)。
匹配式反編譯依[118目前範圍](../goal/118-goal-fd2-matching-decompilation-20261008.md)允許必要時局部啟動，全面保持暫停，本批無新匹配編譯。

### 2026-10-06 #197 原始byte觀察工具READY

唯一正式oracle已依012-fd2-parity-capture §10補選用的成功指令前後byte觀察。固定原版BOOT的啟用／停用完整狀態與PNG一致，平台及驅動器回歸通過。未知來源、越界、同值寫入及控制注入限制明示，不改CPU、近堆或遊戲規則；#52最後pixel writer仍未知，#197待正常收據。來源提交、唯一數字、命令與雜湊見[地形主契約](../data/ida/fd2_terrain_mode3_review_20261001.json)的memory_observation。


### 2026-10-16 第26章完整增援與必出／敗北接線

第26章event57由原始共享尾段完整轉成spawn／pan／delay，沿既有引擎消費。原版caller證據先達READY，再補悠妮與亞奇梅吉必出及依序前置、原生結果碼與返回標題，以及戰後實測記錄白名單。章前HP／MaxHP作弊政策只改建構槽，正式規則與SAV格式不變；章內不鎖HP。正常原版及完整Game通過流程三閘門與strict整檔保存，按111例外登記PLAYER-E2。低HP同源敗北亦返回完整標題，未宣稱自然難度或逐像素一致。 原始定位、READY規格與限定驗證見[第26章主契約](../data/ida/fd2_turn_event57_20261016.json)；章收據見[parity-ch26](../data/ui-traces/parity-ch26.json)，唯一分層現況與數字見[58](58-fd2-exe-re-coverage.md)。

### 2026-10-16 第27章故事與戰後契約

[第27章主契約](../data/ida/fd2_ch27_flow_20261016.json)保存固定EXE、IDA9.4原始定位、415筆獨立交叉核對及各READY修訂。
揭幕從六caller產生19句原生對白，LOADCH讀來源80筆而初始runtime63筆；不能在loader前虛設runtime context。
故事背包條件沿已物化raw roster首16筆，戰場與故事各自有明示來源，不從持續隊伍猜補。

250CC共用前綴與持天空之鑰成功臂分成來源約束handler／binding，保留透明inventory gate及缺鑰匙路由。
story viewport交接先同步當前raw view，避免過時battle carrier覆蓋鏡頭／游標。
25052既有lower的full-range delta0..63由indexed DAC presenter正式消費：不可變baseline加delta、飽和63，
Draw確認後續行，delta0回復baseline，VGA indices不變，等待仍由typed delay負責。
這些契約已由完整同源Game及嚴格SAV比較達限定CONFORMED；沒有逐frame／硬體wall-clock聲明。
白／黑VGA memset未轉寫與未抽樣分支列主契約限制，不把來源完整度等同畫面完成。

### 2026-10-16 第27章選擇性鎖血診斷

2026-12-15 #224 的 Rust 規格見[事件 64 主契約](../data/ida/fd2_ch27_flow_20261016.json) 的 `event64_view_handoff_20261215`。事件 64 的身分對白只聚焦在場記錄。每路增援發布名冊時保留平移後的視圖。下段記錄舊 Go 測具的結果。

既有正式死亡事件與增援consumer已由正常攻擊實際觸發，來源、READY／CONFORMED契約與每筆注入見[第27章主契約](../data/ida/fd2_ch27_flow_20261016.json)的resample_hp_lock_policy。鎖血只在唯一原版oracle選用控制及重製_test.go政策；正式Game、規則及SAV格式不變。章前強化、週期鎖血、HP1與保護清敵如實揭露，限定修改路徑E1。鏡頭回交仍有差異，另列#224；現況與唯一數字見[58](58-fd2-exe-re-coverage.md)，不提升章台帳。

### 2026-10-16 第28章休眠增援接線

第28章休眠組不再預先生成。區域65／69以原生guard原子啟動控制列，死亡67啟動第二波；66／68／70執行完整對白、PAN與增援，物化時保留已發布視圖及range。必出前置、入口HUD及動態戰後名冊前沿沿固定來源接線，經READY與同輸入完整流程限定CONFORMED。來源、精確數字與命令集中於[主契約](../data/ida/fd2_ch28_flow_20261016.json)及[58](58-fd2-exe-re-coverage.md)。章前作弊及清敵如實揭露，正式遊戲規則不鎖HP；#224保持獨立，畫面只作參考。

### 2026-10-17 raw28正常LOAD勘誤

第28章實際保存df509191由dosgolem正常LOAD後進第29章，推翻全域raw28→第30章覆寫。
正式路由依原表及raw+1；fd2021舊候選僅在完整SAV SHA-256 f46d9c54d3037f84f05d72714569c282e63f39bf125251a9cf5cd9593ff3241f吻合時保留E1相容，不將DOSBox候選提升為正式dosgolem收據。InspectChapterSlot綁定完整存檔出處，原生SAV格式不變。
正常入口ACT86後視圖為camera(9,55)、cursor(14,60)、visible(5,5)、selector1；取代舊部署格投影(9,56)/(15,63)/selector0。完整原版護送、三龍、戰後與strict保存已由本章正式收據驗收，來源見第29章主契約。

### 2026-10-17 持續名冊到石碑的raw8來源回交

正常LOAD的persistent materializer已保留原始+6／+8，applyPersistentStats必須把raw8及HasNativeRecordByte8帶到LOADCH actor，不以Fig、Portrait或NativeIdentity補猜。來源缺件仍由35C79對應的PlanNativeFieldEvent75拒收。
第29章原版r4正常到石碑與首波，Game修復後同輸入的行為比較通過；完整增援／戰後／保存未達原r4控制預算，不能計整章。確切writer、consumer與CONFORMED限定範圍見[第29章主契約](../data/ida/fd2_ch29_flow_20261017.json)的persistent_raw8_handoff與partial_game_r4_fixed2。

### 2026-10-17 第29章三龍結果、演出輸入與回合時序

固定EXE的結果表IDA線性0x51B89指向sub_20B72。它不走205BE全滅掃描，只有state18／19／20全非零才寫code2；record0／1死亡依序覆寫code1，後者先播FDTXT029 string9。三個狀態由三龍death73／77／78設定。可編輯資料明示initial code0，缺raw來源仍拒收。

原版r5已正常護送及物化全部93筆，但HP-only清敵後未勝、未保存，失敗保留。正常Game同源負例修正後963筆AI全消費、零順序差異；完整r7正常三龍與strict保存已通過，見本檔完整流程收尾。六次35E5A同步pulse阻擋正式Update／END及重播控制權；79延至13536清bit7之後，再交敵方AI。重播逐筆以原版35EE6入口作受控亂數輸入，seed與結果寫入replay-settings，不宣稱整段骰序一致。主證據、READY順序及局部RUNTIME-E1見[第29章主契約](../data/ida/fd2_ch29_flow_20261017.json)。

### 2026-10-17 第29章完整流程收尾

第29章依111／114章前建構槽政策通過PLAYER-E2。原版r7正常LOAD、必出前置、護送石碑、72增援、四波74、三龍與79輪替、正常三龍死亡及自動戰後、非城鎮保存返回選人均與正式Game同輸入核對。章內沒有鎖血、清敵或座標注入；25個剩餘敵人由原版戰後35BBA清場。1,065筆AI全消費、零順序差異；349個行為點、351個節點點與strict交易通過，整份22,987 bytes SAV含checksum零差異，SHA-256 33c3d74deec1be3ca87b3754a26f2d5ee03799918e237958017be7518b164a6f。

章前AP+5000及祖先HP／DP／DX政策保持揭露，不驗自然難度或傷害。79的五次consumer入口受控seed記於收據；frames advisory，沒有重製PNG或逐像素宣稱。先前r4／r5及首次完整Game失敗保留；舊pending限制已由這份完整流程取代。來源、CONFORMED範圍及重跑命令見[主契約](../data/ida/fd2_ch29_flow_20261017.json)及[正式收據](../data/ui-traces/parity-ch29.json)。唯一目前統計見58與章台帳，下一個工作單位為第30章，不在本批開新章。

### 2026-10-17 第30章休眠82來源勘誤

原版FDFIELD_088.bin offset3的ff5200已證實map29休眠row0是event82／raw camp0。死亡81的35F79增加state16，35F81..35F8E把該列排至round+1，1A813(0)再派送35F92。本檔較早「全33圖沒有serialized82」漏看turnFF休眠列，已撤回；map28無producer限制不由此擴張。固定雜湊、原始函式／chunk、316指令交叉核對與READY consumer規格見[第30章主契約](../data/ida/fd2_ch30_flow_20261017.json)。原版第一波與完整終局抽樣仍在執行，未計整章。


### 2026-10-17 第30章完整戰後與終局流程

第30章結果以20BF5讀record20／0／1原始bit0，依序寫2／1／1，勝利自動進完整25757戰後。25855增加raw chapter至30，1088D載map30與FDTXT031。LOADCH的source_slot_count1與slot_count31分開驗證；全部持續JOIN27筆及四個清零未用格均帶raw來源，2C548消費當前scene records。25970由專用ending_handoff直接接既有結局owner，不增加一般故事淡出或終戰同步。

以上具型別路由及失敗拒收達CONFORMED，範圍限[主契約](../data/ida/fd2_ch30_flow_20261017.json)與[正式流程收據](../data/ui-traces/parity-ch30.json)。以111／114例外分級，章內零注入，畫面僅參考，呈現時鐘為60Hz近似。新恢復六句三語候選維持machine_draft，人工校譯另由[#239](https://github.com/wicanr2/fd2_re/issues/239)追蹤，不影響原始繁中字模的終局流程判定。

### 2026-10-17 首章正常START入口

首章章重播新增明示FD2_PARITY_ENTRY=start，只適用chapter1。正式Update播放開場動畫至選單，再由既有TitleMenuConfirm走START與ch00_pre，沒有直接指定戰場節點。原版來源必須具1FE60標題、首鍵Enter及25F17→3231B序章caller；LOAD／CONTINUE拒收。比較器的首章必驗證明再核對19組文字來源、97句、118次按鍵推進與117F8首章游標。這只是驗證工具入口，不改遊戲規則。

來源、READY規格、失敗與重跑入口見[首章主契約](../data/ida/fd2_ch01_flow_20261017.json)。[#200](https://github.com/wicanr2/fd2_re/issues/200)保持開啟；全面matching暫停。

第1章完整流程追加現況（2026-10-17）：正常START、T3..T6四事件、哈諾死亡後哈瓦特電腦控制、T7後111清敵、戰後羅德鎮及五建築，原版full-r4與Game full-r8行為／節點通過；55筆AI零順序差。#242補原始phase metadata，#243移除GUI增援的額外Acted標記。根契約及逐筆清單見[首章主證據](../data/ida/fd2_ch01_flow_20261017.json)。

首章保存定案與正式驗收（2026-10-17）：使用者明確允許已展示差異，隨後要求matching技巧輔助。START既有C物件重連結與固定原版663 bytes相同；酒店完整C尚未匹配，沿既有IDA直接writer證據。有效紀錄65個差異在本章人物首次出現到保存均原值保留，未使用名冊2160個與衍生檢查碼3個全部逐筆列出。正式START初存已接酒店owner，Game full-r10實際寫SAV並以新Game正常LOAD冷讀5人已知能力／物品、章節1、gold1000及選項。嚴格比較仍failed；明示本份政策後行為／節點／交易passed，正式收據為[parity-ch01](../data/ui-traces/parity-ch01.json)。第1章依111列PLAYER-E2，正式台帳28章，第2、3章保留未完成；不宣稱全SAV bytes相同或未知producer已閉合。


### 2026-10-17 第2章正常接續、增援及保存前沿

原版與正式Game沿首章實際酒店SAV正常LOAD，完整經town_ch02、出戰提示、章前演出、T3事件6、戰後希莉亞JOIN及town_ch03酒店。event6的34422..344C2原始160 bytes證實PAN9,1、ACT13、九句FDTXT002#4及六村民raw+35／+36寫26／15；先READY再以既有原語降階。正式record_bytes補+36具型別寫入與raw投影，未知offset或錯誤寬度仍原子拒收。

battle_ch02原缺view及繼承HUD來源，第一次正常移動遭預檢拒收；依原版起手及既有LOAD writer補正式資料、生成器及canonical，保持非零顯示gate與最終raw B未直接擷取的限制。完整Game r4的53筆AI全消費、零順序分岔；行為與節點通過，正常保存及新Game正式LOAD冷讀保留六人已知玩家狀態。本份一名村民死亡，未驗全員存活的力量藥水分支；無新增強化或HP鎖，抽樣後依111清敵。

整檔SAV仍差希莉亞persistent index5的+0x28..+0x30九byte及兩個檢查碼。主證據、逐筆差異及來源查核見[第2章契約](../data/ida/fd2_ch02_flow_20261017.json)，目前章台帳統一依58。

第2章保存定案與正式驗收追加（2026-10-17）：有界唯讀觀察在runtime27建構前已讀到3ffe6d136c866dfe3f，10C50保留九byte；camp、identity及HP的三個直接writer均有正對照。11506整筆複製及30012保存沿已閉合IDA證據，重製BuildNativeChapterSlot的新入隊紀錄則使用零基底。局部副本只補九byte並重算checksum即重現原版整檔，未改寫正式SAV。matching重連結的九個完整112A5 C候選全部未匹配；更早記憶體內容producer及全部用途仍未知。

使用者確認「接受本份差異，繼續第3章」，正式--save-policy ch02-celia-residual-20261017綁定本章、來源SAV、計畫、執行器、兩側整檔SHA與全部11個差異，不提供一般遮罩。預設strict仍failed，限定政策下行為／節點／交易passed，bytes_equal=false。本章依111列PLAYER-E2流程收據，畫面僅參考；目前統計與接續入口依58。重跑來源工具、直接證據與正式收據均由[第2章主契約](../data/ida/fd2_ch02_flow_20261017.json)導覽。


第3章正式流程驗收追加（2026-10-17）：[正式收據](../data/ui-traces/parity-ch03.json)與[主契約](../data/ida/fd2_ch03_flow_20261017.json)記錄正常LOAD、章前、兩次END、T3事件9兩端援軍、鐵諾存活JOIN、下一城鎮、酒店保存及新Game正式LOAD冷讀。18筆AI全部消費，零順序分岔；依111在援軍交回操作後單次清敵20筆，無HP鎖或新強化。第3章view／HUD來源已接正式移動consumer及生成器。

原版230F2先SYNC再JOIN2，之後沒有第二次SYNC；重製維持NativeJoinPersistentPending，保存使用同一LOAD基底第6筆，與第2章JOIN8後SYNC的零基底條件不同。整份22987 bytes含checksum相同，SHA b942e356f2babb2d936fe7d2daa461f1270175835619f0e59ea4bf43b4ddcd40；沒有新增保存例外。畫面僅參考，鐵諾死亡後勝利分支、全寶物與自然難度未抽樣。30章統計只引用[58目前狀態表](58-fd2-exe-re-coverage.md)，HD與未抽樣規則另列。

普通法術特效追加：十六組已沿既有consumer正式接入，固定原遮罩／明暗與手繪材質重定向，保留原描述子及演出控制流。
完整來源GPU、七種owner代表Game.Draw／F2、MP／HP／RNG與一次續行，以及正式／runtime-only載入及缺件拒收通過。
本段取代較早同批效果仍像素的現況描述；歷史收據保持。4／5共用owner以5代表，未另外提升4的完整Game.Draw。
來源、公式、獨立核對與重跑命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的ordinary_material_effects_followup_20261021，
唯一數量與未完成範圍見[58](58-fd2-exe-re-coverage.md)。正常操作及人工畫質依全部HD串接後集中確認，火龍與其他缺項仍待。

普通指令2火龍追加：26／27完整手繪母稿圖源已正式接入。固定36來源、矩陣重生、錯件拒收、全來源GPU及原有304回歸通過。
同次完整Game.Draw、各相位F2、MP一次／HP六段／RNG／一次續行、全部施術來源核心與代表龍頭特效最終像素通過。
三原RGBA、27鏡射、9／15共用張口與16／17共用尾焰、刻意原框裁切明示，沒有原版RGB／alpha parity聲明。
本段取代本檔較早火龍仍像素的現況描述，歷史收據不改。正式及runtime-only缺件／F2原子性與私人同步通過；正常操作及人工美術仍集中全部HD後。
來源、工具及命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的dragon_effect_followup_20261021；數量與其餘缺項只見[58](58-fd2-exe-re-coverage.md)。

BattleFig15／17已沿61「隊伍BattleFig15與17圖源」正式接入；唯一收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的party15_17_battle_followup_20261021。全部34幀Game.Draw核心、F2／返回、來源拒收及正式／runtime-only原子預檢通過，限RUNTIME-E1。共用關鍵姿勢與少量原框裁切明示；人工與正常玩家依全部HD集中排程，HD1接線現況依58完成收據。

蓋亞待機／蓄力腕拳修正已沿61「蓋亞待機手腕修正」接入v2；十五幀Game.Draw核心、F2／返回、來源拒收與兩包原子預檢通過，限定RUNTIME-E1。新版普通操作依本檔較新的gaia_v2_normal_followup_20261025收據；#268僅保留全部HD後集中人工確認。初始接線收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的gaia_guard_arm_followup_20261021，其他HD缺口仍開啟。

BattleFig22武者已依61「BattleFig22武者圖源」正式接入；唯一收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的martial22_battle_followup_20261021。二十一幀實際Game.Draw核心、F2／返回、來源拒收及完整／runtime-only原子預檢通過，限RUNTIME-E1。共用姿勢、弧光旋轉、光束局部RGBA裁切及原框裁切逐筆揭露。正常操作與人工造型依全部HD後集中確認，HD1接線現況依58完成收據。

BattleFig20騎龍人物已依61「BattleFig20騎龍人物圖源」正式接入；唯一收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的dragonrider20_battle_followup_20261021。十八幀最終Game.Draw核心、F2／返回、來源拒收及兩包原子預檢通過，限RUNTIME-E1。六姿勢共用、局部飛出原框、遠翼／尾及寬斬光近似均揭露；正常與人工集中全部HD後，HD1接線現況依58完成收據。

BattleFig16／26龍人已依61「BattleFig16與26龍人圖源」接入；唯一證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的dragons16_26_battle_followup_20261021。32張來源、30張非空最終GPU核心及兩透明空拍、F2／返回、來源拒收與兩包缺件原子性通過，限RUNTIME-E1。六姿勢共用與比例裁切屬明示美術近似，正常玩家及人工仍待全部HD後集中確認。

遊戲外主題工具列與城鎮／商店已依61接入，限RUNTIME-E1。三種城鎮／三種商店、三位店員及既有隊伍裝備頭像以114個實際Game.Draw案例驗證，完整遊戲區域與無工具列版本逐位元組相同；實際滑鼠／F2／四語及兩包正式載入通過。原生選單框、游標與成功效果保持原圖樣；其他設施、正常玩家及人工依全部HD後集中確認。唯一來源與重跑命令見[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的facility_scene_followup_20261021，數量只依58。

BattleFig18／19依61「BattleFig18與19完整三銀行圖源」接線。唯一證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的armored18_19_battle_followup_20261021。60幀含透明空拍通過完整GPU對CPU Over，兩組物理Game.Draw／F2／返回及兩包缺件原子性通過，限RUNTIME-E1。普通0強套第三銀行因2／9個標記拒收，該caller與完整生命週期未知；集中正常玩家與人工造型待全部HD後確認。

BattleFig7／23已沿61「BattleFig7騎乘劍士與23弓手圖源」接入。唯一證據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的mounted7_archer23_followup_20261022。50幀完整來源GPU、41個本體最終核心、八飛矢與一原空拍同次Draw、F2／返回及兩包原子性通過，限RUNTIME-E1。原23／71零header保持；共用姿勢、弧光手工包絡與飛矢亮度近似明示，正常玩家與人工依全部HD後集中確認。

凱麗右腳v2已依61「凱麗右腳與README動畫修正」正式接入。完整20幀來源與Game.Draw、五組Go、21項拒收及第九章普通攻擊／自然返回／F2／保存冷讀通過；README GIF及靜態圖改用新普通GUI，完整工具列視窗精確取遊戲區。主收據為[HD主收據](../data/fd2-modern-hd-battlefield-20261019.json)的kylie_right_foot_followup_20261022及kylie_readme_animation_20261022；相近戰況不宣稱逐幀一致，#269集中人工及其他HD缺口保持。

分離背景物理的HD場景橋接已達CONFORMED-SCOPED／RUNTIME-E1，包含兩側預備、捲動、連射、主攻／反擊與淡出。原生producer、BG0..2遮罩歷史、聲音／規則／保存保持；只有場景來源消費端改動。唯一驗收與限制見[58](58-fd2-exe-re-coverage.md)及[61](61-modern-theme-runtime-spec.md)「分離背景物理捲動的HD場景來源」，不外推其餘美術、指令場景、HUD或正常／人工／平台。

指令24／29的actor及逐目標場景已接HD，保留原規則適用TAI、原生捲動歷史、標記與交易。分層為CONFORMED-SCOPED／RUNTIME-E1，唯一驗收與限制見[58](58-fd2-exe-re-coverage.md)及[61](61-modern-theme-runtime-spec.md)「指令24／29的HD場景來源」。清冊／美術／shader／規則／保存保持，BG0..2過渡後續依下段；其餘場景與HUD及正常／人工／平台仍待。

BG0..2過渡背景已接物理與24／29的既有caller，限定CONFORMED-SCOPED／RUNTIME-E1。原遮罩歷史、位移、裁切、節拍與結算保持；兩包完整繪圖、F2與原生回退已驗。手繪條帶及色彩近似明示，其餘場景／效果／HUD與正常／集中人工／平台仍待；唯一數量與驗收依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)「BG0～2捲動過渡背景HD」及主收據transition_backgrounds_followup_20261024。

全部固定可見BG／TAI圖源已補齊並接到已驗共背景／分離物理與24／29 caller，限定CONFORMED-SCOPED／RUNTIME-E1。特殊原框與透明孔洞、舊主題原圖回退及原規則保持；手繪適配與輪廓近似明示。資料補齊不外推其他caller、HUD或普通／集中人工／平台完成；唯一現況與數量依[58](58-fd2-exe-re-coverage.md)，契約依[61](61-modern-theme-runtime-spec.md)，來源依HD主收據remaining_scenery_followup_20261024。

## 2026-11-13 #303 戰場JSON快照

狀態：`RUNTIME-E1`。READY契約先立，實作與重製端回歸通過；Windows實機與一般玩家長路徑待驗。本節是重製端自有存檔擴充，不是原版ABI。

### 來源與定案

原版有戰鬥中存檔：戰鬥系統選單`sub_19DF7` selector1寫入`FD2.SAV`目前戰況，標題CONTINUE接續。章節槽寫入端`0x30012`只由整備與酒店呼叫（[57](57-ui-evidence-matrix.md) UI-12）。重製端已有兩端程式，`buildNativeCurrentSaveStored`與`prepareNativeContinueFromCurrentSnapshot`，但只在明示`FD2_NATIVE_SAVE`，且戰鬥由CONTINUE進入時可用。一般劇情進戰不會物化`NativeFieldControlRaw`，因為`HasNativeFieldControlState`只由`MaterializeNativeContinueFieldBoundary`設定。

使用者2026-11-12回報F5讀回章首、戰鬥中無法存檔，定案採重製自有JSON戰場快照。原版current snapshot路線保留給CONTINUE，不在本節擴張。

### 型別資料

`saveData.battle_snapshot`為選填物件，有`version`。舊存檔沒有這個欄位，照原本的節點邊界讀取。內容分三層。

| 層 | 內容 | 還原方式 |
|---|---|---|
| 資產重建 | 地圖、`battle.Load`單位資產、劇本、`resetBattle`既有的bind表（future item、movement cost、command learn／book／resistance、field rules、death programs） | 依快照節點的`units`／`scenario`重新載入；不呼叫`SetupChecked`，不重播`on_battle_start` |
| 快照 | `battle.State`可變欄位、劇本已觸發事件ID、Game層RNG、游標、鏡頭、回合階段、金幣、道具、持續隊伍、平衡與系統選項 | 覆寫到資產重建結果 |
| 暫態 | 動畫、對話、演出工作、AI游標、行動經驗累積等 | 受理條件要求為零值；還原時沿CONTINUE發布清單清空 |

`battle.State`每個欄位都要列入三層之一。測試以反射列舉欄位，有新欄位未分類即失敗，避免新狀態漏存後靜默偏差。`Scenario`的`fired`與`pendingJoins`未匯出，由battle套件提供讀寫方法；受理時`pendingJoins`必須為空。

### 時序與受理

只在我方可操作的地圖待機受理F5：未選單位、沒有開啟中的選單、行走、攻擊、AI、事件、對話、淡入、橫幅、END回復、戰果或暫態介面。其他時刻拒絕，顯示`save.battle_busy`，不寫檔。

戰鬥中F5只寫JSON，不呼叫`saveNativeChapterSlot`，原版章節槽在戰鬥中保持不變。戰鬥系統選單存檔在缺少原版baseline時，改寫同一份JSON快照到第一槽並顯示結果，不再只寫`loadErr`。

### 讀檔

F9與標題LOAD讀到快照時，在私有候選Game上完成資產重建、快照覆寫與驗證，全部成功才一次發布。快照版本、節點型別、資產路徑、地圖尺寸或單位拓撲不符就拒絕，現行狀態不變，並顯示原因。

### 驗收

1. 往返等價：戰場在第1回合開局、移動一名單位後、經過一次敵方回合後各取快照，還原後所有快照層欄位深度相等。
2. 續玩決定性：原局與還原局送相同輸入跑到下一個我方回合，`battle.State`快照層與RNG相同。
3. 受理：行走、對話、AI回合中的F5被拒且不寫檔。
4. 相容：既有節點存檔、酒店／整備存檔與原版槽同步行為不變。
5. 正式包：一般劇情進戰後F5、關閉程式、新程序F9回到同一回合。

限制：這是重製端RUNTIME-E1，不比對原版current snapshot bytes，也不提升任何章的PLAYER-E2。

### 實作與驗證（2026-11-13）

| 位置 | 內容 |
|---|---|
| `remake/internal/battle/snapshot.go` | `StateSnapshot`、61欄位分類表`stateSnapshotFieldClass`、劇本`FiredEvents`以索引加ID雙重核對 |
| `remake/internal/fdicon/fdicon.go` | 選擇器快取依首見順序的`Keys`序列化與重放 |
| `remake/cmd/fd2/battle_snapshot.go` | 受理條件、擷取、地圖雜湊與資產核對、私有複本覆寫後一次發布；另存地圖BIOS計時low word |
| `remake/cmd/fd2/save.go` | `battle_snapshot`欄位；戰鬥中拒絕時顯示`save.battle_busy`，有快照時不同步原版章節槽 |
| `remake/cmd/fd2/action_overlay_runtime.go` | 系統選單巢狀selector1缺原版基底時改存快照到第一槽 |

還原沿正常戰鬥節點進場建立所有綁定表，再以快照覆寫；不另寫一條不跑`resetBattle`的平行建構路徑。

| 驗收項 | 結果 |
|---|---|
| 分類完整 | `TestStateSnapshotClassifiesEveryField`：61欄位全部分類 |
| JSON往返 | `TestStateSnapshotRoundTripPreservesSavedFields`：saved類逐欄相等，`nativeConstructorPending`保留 |
| 往返等價與續玩 | `TestBattleSnapshotQuickSaveRestoresSameTurn`：第一關沿正常劇情快進，第1回合一名行動並經敵方回合，第2回合一名行動後F5；新Game讀檔，`battle.State`全欄、已觸發事件、RNG、游標、金幣、道具、隊伍相同；兩局再過一個敵方回合，戰況與RNG相同 |
| Game層殘值 | 同測試以反射比對Game純資料欄位，只允許已核對的選單索引、DAC／VGA重組、主機時間相位與frame不同 |
| 受理與拒絕 | `TestBattleSnapshotRejectsBusyBattle`、`TestBattleSnapshotRejectsMismatchedNode` |
| 系統選單 | `TestBattleSystemMenuSaveFallsBackToSnapshot`、更新後的`TestNestedDirectionOneCurrentRuntimeSaveFailsClosedWithoutBaseline` |
| 既有存讀檔 | QuickSave／QuickLoad／Save／Load與原版current save測試通過 |

續玩比對排除四個地圖動畫計時欄位：它們由`advanceNativeMapClock`依主機時間推進，兩局在不同實際時間執行必然不同，只影響待機動畫與地形相位；讀檔當下仍逐欄相等。

完整回歸（`tools/remake_go_test.sh`，原版分離素材，未掛HD主題包）剩25項失敗，與同輸入的乾淨`df2389ac`匯出相比皆為既有環境失敗，其中三項另以補掛`org_game`等目錄重跑確認在HEAD同樣失敗。

## 2026-11-27 #321 零旗標主攻對非零旗標反擊的背景層

狀態：Rust／Go `RUNTIME-E1`。原版機制已證實；重製端行為是使用者 2026-11-27 的定案，不是原版同狀態收據。

### 原版機制

依 [`fd2_physical_counterattack_ida.txt`](../data/ida/fd2_physical_counterattack_ida.txt) 第 110～190 行（`sub_28A6C`）與第 270～380 行（`sub_2939D`）：

| 項目 | 原版行為 |
|---|---|
| 背景三層 | 主攻 FIGANI byte1（`v20`）非零時，`dword_5410B/F/13` 依序載入 `BG.DAT` 0／1／2，場景結束時在同一分支 free |
| 主攻 byte1=0 | 不重載也不清空這三個全域，指標仍是最後一次寫入後已 free 的值；開機後從未寫過則是 0 |
| 反擊 byte1≠0 | 出擊捲動讀本場載入的 `dword_54107`；`sub_29C90` 經 `0x29CC2` 依 `i%3` 讀三層指標 |
| 連擊返回 | 第二擊前的返回捲動讀 `dword_54103`；主攻 byte1=0 時它也是上一個非零旗標場景留下的值 |

三層全域共有三組寫入端，都只載入 `BG.DAT` 0／1／2，free 後都不清空：

| 寫入端 | 所在函式 | 呼叫端 |
|---|---|---|
| `0x28D79..0x28DFD` | `sub_28A6C` 主攻 byte1≠0 分支 | 物理戰鬥 |
| `0x278D6..0x2793E` | `sub_276EC` | `0x2A7FB`（`sub_2A6BD`），指令 24 的專用演出 |
| `0x2A2FB..0x2A355` | `sub_2A2E8` | `0x31551`（`sub_31385`），教會轉職 |

三個全域位在 LE object 2 的未載入區（BSS），開機時為 0。所以反擊讀到的指標有兩種來源：

- **釋放後使用**：本次開機有寫入端執行過。區塊未被覆用時畫面與一般反擊相同；被覆用時 header 讀成任意資料。第 18 章是這種，BG0 區塊被 FDMUS 配置覆用。
- **空指標**：本次開機還沒有任何寫入端執行過。`sub_4E63D` 從線性位址 0 讀寬高；dosgolem 讀出 0／0，寬為 0 時列內計數繞成負值、高為 0 時列數繞成 `0xFFFF`，變成失控寫入。實機 DOS/4GW 的線性 0 是真實模式中斷向量表，同樣不是正常背景。第 22、25 章是這種，兩章都從存檔開機直接進戰場。

第 18、22、25 章的 dosgolem 原版都在 `0x4E6BD`／`0x4E6A7` STOSB 越界中止。實機畫面與是否當機都未驗證。寫入端、初值與逐章 trace 見 [`fd2_counter_stale_bg_layers_20261127.json`](../data/ida/fd2_counter_stale_bg_layers_20261127.json)。

### 重製端行為

使用者 2026-11-27 定案：可見結果和一般反擊相同即可，不重現覆用後的損壞或中止。原版只有「釋放後使用且區塊未被覆用」時畫面才與一般反擊相同；空指標與覆用兩種情況，重製端也畫一般反擊背景。

- Rust `prepare_native_physical_body_resources` 在主攻 byte1=0、反擊 byte1≠0 時照常載入 `BG.DAT` 0／1／2 三層，取代原本的拒收。
- 反擊的出擊與連擊返回都用本場背景，畫法同一般反擊。原版連擊返回讀到的是前一場戰鬥的背景，重製端不追這個跨場景殘值。
- Go 版 `prepareNativePhysicalBodyResources` 同步同一行為（使用者 2026-11-27 開的 Go 例外）。

### 驗收

2026-11-27 以同一份原版收據、同一個判定器（`tools/verify_chapter_parity.py`，畫面政策 advisory、不取圖）各跑 Rust 與 Go：

| 路徑 | 原版收據 | Rust | Go |
|---|---|---|---|
| 第 22 章整章（槽 `22399b54`，計畫 `ch22-sample-r2`） | `full-original-r2` | 四道閘門除畫面外通過，45 筆，存檔 `3c7298cd` 與原版逐位元組相同 | 同左 |
| 第 25 章整章（槽 `e67cf23b`，計畫 `ch25-flow-cheat-r4`） | `ch25-flow-20261015/original-r4` | 通過，41 筆，存檔 `52984034`，只差政策 `ch25-opaque-20261016` 已揭露的 9 byte | 同左 |
| 第 22 章 #321 樣本（槽 `ce8588c8`，計畫 `ch22-sample-r3`） | `sample-r3` | 行為閘門通過，31 筆，走過原拒收點 | 同左 |
| 第 25 章 #321 樣本（槽 `ecacf8df`，計畫 `ch25-flow-cheat-r7`） | `sample-r4` | 行為閘門通過，30 筆，走過原拒收點 | 同左 |

兩個 #321 樣本的節點與交易閘門不通過：原版在那次反擊中止，原版自己也缺後續回合與存檔節點，兩版缺的節點與原版相同。反擊畫面本身沒有原版可比。

Go 第 25 章樣本原先在敵方指令 6 打中鎖血索爾時，以 `native command damage target publish state changed` 中止。原因在重播測具：鎖血每次 `Update` 前後寫回 HP，破壞分段扣血的中間值核對。Rust 測具早已在指令傷害演出進行中暫停寫回，Go 測具 `parityUpdateGame` 補上同一段後通過；遊戲本體不變。

## 2026-12-07 #335 敵方物理簡略演出

狀態：原版鏈 `RE-CLOSED`；Rust 揮擊次數與簡略演出 `RUNTIME-E1`，第 2 章原版同狀態比對一段主攻加反擊 68 張 `delay` 畫面逐像素與 DAC 全等，收據見 [`ai-abbreviated-physical-ch02-20261207.json`](../data/ui-traces/ai-abbreviated-physical-ch02-20261207.json)。Go 凍結版不實作。

系統設定 `0x53AF9` 非零（戰鬥演出關閉）時，敵方物理 `0x1548E` 不進 `0x28A6C` 完整演出，改走本節的簡略鏈。主證據為 [`fd2_ai_abbreviated_physical_20261207.json`](../data/ida/fd2_ai_abbreviated_physical_20261207.json)，輸入固定為 `FD2.EXE` b97caf22 與 `FDOTHER.DAT` a81b1349，工具 IDA Pro 9.4，位址為 IDA 線性位址。

### 結算

| 項目 | 規則 |
|---|---|
| 揮擊次數 | `0x1E856` 先設 1；揮擊者武器 record `+9==3` 改 2；再擲 `rand()%100<3` 改 2。兩條件不疊加，上限 2。完整演出 `0x2939D` 在兩者同時成立時是 3 擊 |
| 擲骰順序 | 每擊仍走 `0x1ECC7`，與 `0x29F72` 相同；所以兩條路徑只有揮擊次數不同 |
| 反擊 | 主攻後守方仍存活且 `0x1F0DC(攻,守)==1` 時，`0x1E856(守,攻)` 反擊，次數規則相同 |
| 經驗與升級 | 與完整路徑相同 |
| 攻方無武器 | 原版不檢查 `0x1B83D` 的 -1，會以錯誤列查表；重製端在交易前拒絕 |

Rust 以 `NativePhysicalStrikeRule::Abbreviated` 呼叫 `attack_native_physical_with_experience_rule`，與完整路徑共用同一個結算交易。

### 畫面時序

| 順序 | 原版 | 畫面 |
|---|---|---|
| 1 | `0x1F04A(攻,守)`；`[0x51A83]=0`；`0x11CAC(0)`；`[0x51A83]=1` | 攻方轉向守方後整幀重繪，不畫範圍層 |
| 2 | 可反擊時 `0x1F04A(守,攻)` | 只改姿勢，不重繪 |
| 3 | `0x1EB05` 開框 | FDOTHER #6 cell `0x27+i`（i=0..9）依序存底並透明畫在守方框、攻方框，每格 `delay(25)`；前 9 格先還原守方再還原攻方，cell `0x30` 留在畫面 |
| 4 | `0x1E7F6` | 以攻擊前 HP 畫守方血條；可反擊時畫攻方血條 |
| 5 | `0x134E4` | 全部單位姿勢歸零，`delay(20)`，不重繪 |
| 6 | `0x1E856(攻,守,守方框)` | 每擊：閃色、命中特效、血條遞減 |
| 7 | 反擊時 `0x1F04A(攻,守)`、`0x1F04A(守,攻)`、`0x1E611`、`0x1E856(守,攻,攻方框)` | 視窗重繪後反擊 |
| 8 | `0x15627` | 與完整演出共用收尾 |

框位 `0x1EC2A`：先取 `x=(單位x−鏡頭x)×24+4`、`y=(單位y−鏡頭y)×24`。姿勢小於 2 時，`y−18>=0` 則 `y−=18`，否則 `y+=5`；`x+108>319` 則 `x−=86`，否則 `x+=28`。姿勢大於等於 2 時，`y+37>199` 則 `y+=5`，否則 `y+=22`；`x−86<0` 則 `x+=28`，否則 `x−=88`。守方框以步驟 2 之後的姿勢計算。

血條 `0x1E739(dst,pitch,len)` 逐欄以 `0x1685C` 原樣複製 FDOTHER #5 的 1×5 cell，不經 LMI1 解碼：len>0 時第 0 欄 `0x17`、第 1..len−1 欄 `0x18`、第 len 欄 `0x19`；len<70 時第 len+1..69 欄 `0x1D`、第 70 欄 `0x1E`。len<=0 時第 0..68 欄 `0x1D`、第 69 欄 `0x1E`。重製端讀分離素材 `ui/fdother_005_item_panel` 的 raw cell 23..30。`0x1E7F6` 在 HP>0 時畫長度 `HP×69/MaxHP+1` 的血條於框位 `(x+7,y+6)`，HP<=0 不畫。

每擊的順序：

1. 狀態特效發動（揮擊者武器 `+9==2` 且擲中）時，DAC 全部 256 色設成 `(1,0x20,0)`，`delay(20)`，還原基準，`delay(40)`，再設 `(1,0x20,0)`，`delay(20)`，還原。
2. 命中且暴擊時，DAC 改成基準加 63 夾在 63，時序同上。基準是 `[0x53A65]`，重製端用 FDOTHER #0 的 `palette_dac`。
3. 命中特效 `0x1E98C`：序列 `off_61955[揮擊者武器 record +0]`，索引 0..20 對到六組序列。第 k 格先播音效（序列值不是 `0xFF` 時；未命中一律播 4），命中時第 0 格先以 `0x1DA16` 模式 2 把目標單位畫成剪影，第 1 格以模式 0 重畫目標；再把 FDOTHER #6 cell 存底並透明畫在 `((目標x−鏡頭x)×24+4,(目標y−鏡頭y)×24)`，`delay(80)` 後還原。
4. 血條遞減：`start=擊前HP×70/MaxHP`，`target=擊後HP×69/MaxHP+1`。`cur` 從 start 往下，`cur>=target` 時畫長度 cur 的血條、`delay(8)`。
5. 目標 HP 為 0 時不再揮擊。

剪影色是 `0x40`：`0x4DDD7` 以 pitch 的低位元組當填色，簡略鏈傳 VGA pitch `0x140`；第 5 個參數 `0xFD` 沒有讀端。`0x1DA16` 寫在 `VGA+0x504` 起算、第 `−6` 列的位置，目標在鏡頭第一列時前兩列落在 VGA 之前，重製端丟棄 VGA 範圍外的寫入。`0x1DA16` 依 `+4` 選 idle 或 moving 週期、週期 3 映成 1，不看 `+0x26`。

反擊前的 `0x1E611`：在工作緩衝 `[0x53A49]+0x8088` 以 `0x11EEE` 畫 13×8 地形、`0x127A9` 畫單位與前景，等同走行重繪；守方框位 `(x−4,y−4)` 畫 cell `0x30`，在 `(x+3,y+2)` 畫長度 `0x37` 的血條，再畫守方實際血條；有攻方框時同樣畫 cell `0x30` 與攻方血條（不畫 `0x37` 底條）；最後把 312×192 搬到 VGA (4,4)。不進 `0x122DC` 範圍層與 `0x1ACF3` 狀態列。重製端用同一個地圖時鐘重組，不推進動畫週期。

音效庫是 FDOTHER #64，6 個子樣本，由 `0x1A7BD` 在設定開啟時載入。重製端讀分離素材 `sfx/FDOTHER_064`，經 `0x25A96` 同通道替換契約播放。

### 時間換算

原版 `delay(ms)` 以毫秒累計。重製端每個 60 Hz tick 呈現當下時間點的畫面：步驟起點換算成 `floor(累計毫秒×60/1000)`，同一個 tick 內有多個步驟時只呈現最後一個，音效依序全部發出，總長度取各 `delay` 的總和。這是重製端的時間取樣決定，不是原版收據。

### 失敗即關閉

下列任一條件不成立時，在改動戰場、亂數或姿勢之前回報錯誤並結束敵方回合的這一步，不改用完整演出代替：

- 原生地圖素材、HUD 狀態、選擇器快取與鏡頭都已建立。
- 攻方有裝備武器，武器 record `+0` 在 0..20；反擊時守方同樣檢查。
- 攻方與守方都在 13×8 視窗內。
- FDOTHER #5 raw cell 23..30、FDOTHER #6 cell `0x27..0x30` 與序列用到的 cell、FDOTHER #64 子樣本都可用。
- 開框、命中特效與血條的寫入都在 VGA 範圍內。

整段畫面在交易前以候選狀態預先算好；交易後再確認實際結算與預算結果的兩段揮擊與反擊有無相同。候選狀態不帶成長擲骰觀察者，預演不能有副作用；成長擲骰（`0x1E292`）在兩段交鋒之後，升級內容與之後的 RNG 不進畫面，不列入比對。

HD 美術模式下仍顯示 indexed 畫面，沒有 HD 重畫。

### 驗收

- 規則層單元測試涵蓋特效 3 加 3% 的次數差（完整 3、簡略 2）與攻方無武器的交易前拒收。
- 遊戲層單元測試涵蓋開框格序、血條欄位、剪影色、閃色時序、音效序列與反擊重繪。
- 原版 `0x53AF9=1` 同狀態收據至少比對一次主攻與一次反擊，由 dosgolem `oracle` 重生。

2026-12-07 收據：第 2 章建構槽以 `tools/fd2_slot_system_option.py` 把 slot 0 的 `0x53AF9` 設成 1，原版依 [`ch02-abbreviated-physical-r2.jsonl`](../data/parity-plans/ch02-abbreviated-physical-r2.jsonl) 正常輸入跑三回合，在 `j___delay`（`0x375B2`）入口取畫面；Rust 以 `FD2_PARITY_ABBR_DUMP=1 tools/rust_parity_chapter.sh` 重播並寫出預算畫面，`tools/fd2_abbr_physical_compare.py` 逐張比對。

| 項目 | 結果 |
|---|---|
| 簡略鏈 | 原版 12 次 `0x154F5`，其中 7 次經 `0x1E611` 反擊；Rust 12 段，章重播通過 |
| `delay` 畫面張數 | 12 段全部相等（oracle 只存與上一張不同的畫面，比對工具對 Rust 側套同一規則） |
| `MATCH` | 第 0 段：記錄 11 攻擊記錄 0、記錄 0 反擊，68 張逐像素與 DAC 全等 |
| `BASE_ONLY` | 第 7、8、11 段：演出層全等，差異只在鏈開始時的底圖 |
| `DIFF` | 其餘 8 段：演出層差異只在攻守雙方所在格與下一格（揮擊時重畫的單位圖），DAC 差異只在 `0xE0..0xEF` |

底圖差異有兩個來源。對拍重播不同步原版 BIOS tick，單位走路影格與色盤循環相位不同，揮擊時重畫的攻守雙方影格也跟著不同。另一個是敵方只移動不攻擊後的 `+5` bit7：原版記錄 12 移動後為 0x80、畫成灰色，收據當時 Rust 只替我方設 bit7。這個缺口已由下一節「2026-12-07 AI 行動收尾的 +5 bit7」修正。

## 2026-12-07 AI 行動收尾的 +5 bit7

狀態：原版 `RE-CLOSED`；Rust `RUNTIME-E1`，收據見 [`ai-acted-bit7-ch02-20261207.json`](../data/ui-traces/ai-acted-bit7-ch02-20261207.json)。主證據為 [`fd2_ai_join_acted_bit7_20261207.json`](../data/ida/fd2_ai_join_acted_bit7_20261207.json)。

`0x13A9F` 只有兩個返回臂不經合流：入口 `+5 & 5` 非零（`0x13ACE`），以及模式 8（`0x13D9A`）。其餘分支都落到 `0x13E5A`，依序 `0x13A44(x,y,1)`、`0x13E80` 呼叫 `0x13512` 設 `+5 |= 0x80`、`0x134E4`、`0x11CAC(0)`。所以 AI 單位只移動不攻擊，或用法術、道具、指令，行動後同樣變灰。

| 行動者 | bit7 的時機 | 依據 |
|---|---|---|
| 我方（`0x18890`） | `0x13512` 在 `0x1E292` 升級對話之前 | 58「死亡事件延遲與行動灰化」 |
| AI（`0x13A9F`） | handler 內的死亡程式、獎勵訊息與升級對話（`0x1548E` 的 `0x15627` 收尾）都在 `0x13E80` 之前 | 本節主證據 |

Rust `finish_successful_unit_action` 依此分兩處設：我方沿用原位置；`ai_busy` 且行動者不是我方時，在 `run_pending_native_level_up_dialogues` 結束之後才設。兩處都要求 `has_native_map_view_state` 與 `+5` 原始來源。模式 8 在 Rust 直接返回、不進收尾，與原版相同。

規則層物理結算 `attack_native_physical_with_experience_rule` 會先設 bit7；`resolve_physical_attack_with_rule` 對我方選取單位與 AI 行動者都把它還原成入口值，留給收尾設。所以敵方攻擊後我方反擊升級時，升級對話底圖上的攻擊者還沒變灰。第 2 章同一次原版執行可對照：記錄 14 在第 2 段鏈收尾前（step 765875884）`+5` 仍為 0，反擊升級的 4 次成長擲骰（step 768395773..774421819）之後才是 `0x80`（step 776645921）。

敵軍留下的 bit7 保留到下一個我方階段開始，Rust 在回合數遞增時清除。期間 AI 掃描仍以 `acted` 與 `+5 & 0x81` 排除這些記錄，所以重播的行動序列不變。

驗收：

- 遊戲層單元測試：敵方與友軍 AI 收尾都設 bit7；升級對話未結束時 AI 行動者還沒設；我方在升級對話之前就設。AI 物理結算（敵人存活、我方反擊升級）後攻擊者 bit7 仍是入口值；沒有選取、也不是 AI 回合的結算照規則層設定。
- 與 #335 同一次原版執行比對 12 段簡略鏈開始時的記錄。修正前 10 段有記錄差異，涉及記錄 12、18、19、20、22、24，原版為 `0x80`、Rust 為 0；修正後 12 段全無差異。第 7、8、11 段的 `delay` 畫面變成每張索引像素全等，DAC 差異只在 `0xE0..0xEF`。
- 30 章重播全數通過，每章結果與最後存檔 SHA-256 都與修正前相同。

入口 `+5 & 5` 的 bit2 在戰場上沒有寫入端（強推論）：直接寫單位記錄 `+5` 的指令只有常數 0、1、`and 1`、`or 80h`、`and 7Fh`，第 2～30 章原版檢查點的戰場記錄 `+5` 只有 0、1、`0x80`、`0x81`（`tools/fd2_checkpoint_byte5_census.py`）。bit0 已由掃描的 `+5 & 0x81` 擋掉，Rust 不另加 bit2 檢查。

未比對：升級對話畫面本身（原版收據只在 `j___delay` 入口取畫面，對話期間沒有畫面，上述是記錄狀態的對照）。

## 2026-12-07 系統設定 0x53AF9 的讀取端

狀態：原版 `RE-CLOSED`；Rust `RUNTIME-E1`（單元測試）。主證據為 [`fd2_system_option_53af9_readers_20261207.json`](../data/ida/fd2_system_option_53af9_readers_20261207.json)。

`0x53AF9` 是系統設定面板第 3 項，存檔 metadata 也保存它。全執行檔只有 11 處直接參照，IDA 9.4 資料 xref 與 LE fixup 兩種方法逐筆一致，相鄰變數都以純量定址存取。

| 位址 | 函式 | 作用 |
|---|---|---|
| `0x153E7` | `0x15311` 敵方指令 | ID<10 且值為 0 才進 `0x2A6BD`，否則經 `0x1D4CB`、`funcs_1541F[ID]`、`0x1D4F6` |
| `0x154F5` | `0x1548E` 敵方物理 | 非 0 走簡略鏈（#335） |
| `0x1A7C7`、`0x1A7FB` | `0x1A7BD`、`0x1A7F1` | 非 0 時載入、釋放 FDOTHER #64 handle（`0x53B0F`） |
| `0x172F0`、`0x173A5` | `0x1728C` 設定面板 | 選 cell、Enter 時 XOR 1 |
| `0x1042E`、`0x1A0BC`、`0x26088`、`0x30101`、`0x30337` | 初始化與存讀檔 | 不在戰鬥指令或物理路徑 |

玩家指令 `0x1CFF0` 不讀這個 byte，只看指令 ID：ID<9、24 或 >27 進 `0x2A6BD`，其餘經 `0x1D6C8` 與 `funcs_1541F[ID]`。玩家物理 `0x18890` 也不讀。敵方指令 ID>=10 不論設定都走 `funcs_1541F[ID]`，敵方道具經 `0x20C6F`，同樣不讀。

所以設定只改變兩條敵方路線：

- 敵方物理：簡略鏈，Rust 已接（#335）。
- 敵方指令 ID 0..9：`funcs_1541F[0..9]`（`0x21206..0x214AD`）。ID 0..8 走 `0x21227`／`0x213B7`，Rust 已接，見「2026-12-07 敵方指令的簡略演出」。ID 9 的 `0x214AD` 是玩家已閉合入口，但敵方沒有先呼叫 `0x1D6C8`，Rust 在 `execute_native_ai_action` 入口拒收，任何狀態都不改。

Rust 其餘的指令與道具 owner 不再看設定。Go 版凍結，仍在每個 owner 檢查設定，設定關閉時玩家指令無法施放。

驗收：

- 遊戲層單元測試：設定關閉時，敵方指令 ID 0..8 交給簡略演出，ID 9 在分派入口拒收；ID 10、13、17、20、26 與敵方道具不看設定；設定開啟時 ID 0..9 照常走完整演出。玩家指令 24 在設定關閉時照常開演出。
- fd2-game 完整檢查（fmt、clippy、全部單元測試）通過。
- 第 2～30 章對拍槽的 `0x53AF9` 都是 0。移除的條件在這些槽上恆為真，新的入口閘門也不觸發，重播路徑不變，所以沒有重跑。

未比對：設定關閉時玩家指令的原版畫面（#335 收據只有敵方物理）；敵方指令 ID 9 的簡略入口。

## 2026-12-07 敵方指令的簡略演出

狀態：原版 `RE-CLOSED`（`0x1CAC7` 子樹的亂數為強推論）；Rust `RUNTIME-E1`。第 5 章原版同狀態對拍兩次指令 0：狀態、亂數與張數全等，視窗內差異只在單位圖格與色盤循環區。主證據 [`fd2_ai_abbreviated_command_20261207.json`](../data/ida/fd2_ai_abbreviated_command_20261207.json)，收據 [`ai-abbreviated-command-ch05-20261207.json`](../data/ui-traces/ai-abbreviated-command-ch05-20261207.json)。Go 凍結版不實作。

戰鬥演出設定關閉（`0x53AF9` 非零）時，`0x15311` 把敵方指令 ID<10 交給 `funcs_1541F[ID]`。前段（聚焦施放者與目標格、選目標名單）與後段（`0x1B653`、`0x1DB65`、`0x1AA1D`）和完整演出相同，只換中間一段：

| ID | 入口 | 演出 | 效果張（`0x51F33`／`0x51F54`／`0x51F75`） | 第二段 |
|---|---|---|---|---|
| 0..3 | `0x21227` | `0x1C4CC → 0x1CD17` | `0x31` 起 8 張，sample 6 | 10 張混色，底值 `0x52006[ID]`＝`0x20` |
| 8 | `0x21227` | `0x1C4CC → 0x1CD17` | `0x4C` 起 11 張，sample 10，第 3、6 張再播 sample 10 | 10 張混色，底值 `0xC8` |
| 4..7 | `0x213B7` | `0x1C4CC → 0x1CAC7` | `0x40` 起 10 張，sample 9 | `0x4A`／`0x4B` 四組切換，各 90 ms |
| 9 | `0x214AD` | 未接 | | |

效果張與混色張每張等 1 個 BIOS tick。之後 `0x1CA89` 扣 MP，逐目標 `0x1C75E` 結算，命中交 `0x1E0DB`、未命中交 `0x1E1DC`，再由 `0x21190` 重畫並播 22 張數字（每張 2 ms，最後停 500 ms）。

數值：演出段不呼叫亂數，`0x1C75E` 與完整演出共用。Rust 以 `plan_native_ai_command_damage`（不交錯演出亂數）算目標名單、命中、傷害與 MP，結果與原版逐筆相同。

Rust 實作：

- `execute_native_ai_action` 在設定關閉且 ID<10 時交給 `execute_native_ai_abbreviated_command`。ID 9 回錯，任何狀態都不改。
- owner 先算交易，再聚焦施放者與目標格，然後重新合成地圖（`0x1C4CC` 開頭的 `0x11CAC(0)`），最後借用敵方道具已接的 `0x1CD17`／`0x1CAC7` 演出。交易的 `after` 含目標 HP 與施放者 MP，在最後一張混色或切換畫面之後一起發布，連同亂數。
- `fdother::build_native_ai_command_1cd17_tail_schedule`（ID 0..3、8）與 `build_native_ai_command_1cac7_tail_schedule`（ID 4..7）取上表的值；物品路線的排程不變。HD 混色接受底值 `0x20` 與 `0xC8`。
- 收尾沿用完整演出的回呼：死亡獎勵、施放者轉向目標、#315 經驗設定、`finish_successful_unit_action`。

驗收：

- 單元測試：fd2-formats 兩組排程的表值與拒收；fd2-game 以第一章 map0 夾具跑 ID 0、3、8、4、7，確認路線、張數、發布點、每張音效，發布前 HP、MP、亂數不變，結束後與規劃值相同且 AI 續行一次；ID 9 與 MP 不足時不留下演出或狀態。
- 第 5 章原版對拍（`docs/data/parity-plans/ch05-abbreviated-command-r1.jsonl`，建構槽把 `0x53AF9` 設成 1）：原版三次執行與 Rust 重播一致。第 2 回合記錄 31、32 各對記錄 39 施放指令 0，傷害 49、48，亂數 45432→58292→29369，MP 30→28；`control_seq` 103 的檢查點全部存活記錄的位置與 HP 相同。每次施放 18 張 tick 畫面與去重後 19 張數字畫面張數相同。

已知差異：對拍沒有同步原版 BIOS tick，單位待機影格與色盤循環相位不同，所以視窗內不是逐像素全等。窗格外四邊每張全等（視窗原點見下節）。

未比對：ID 1..3、8 與 4..7 的原版畫面（原版執行期只取到 ID 0）；逐張音效。

## 2026-12-07 演出畫面的地圖視窗原點

狀態：原版 `RE-CLOSED`；Rust 與 Go `RUNTIME-E1`。主證據 [`fd2_present_viewport_destination_20261207.json`](../data/ida/fd2_present_viewport_destination_20261207.json)，工單 #336。使用者 2026-12-07 指示 Rust 與 Go 一起修（Go 凍結例外，未要求發版）。

### 原版

- `0x11EB0(dst, dst_stride, src, src_stride, width, height)` 逐列 `memmove`，呼叫端最後推的值是目的地。
- 把 456 寬工作緩衝 `+0x8088` 的 312×192 視窗抄進 320 寬緩衝的呼叫，目的地都是 `+0x504`，即 (4,4)。直接推 `0A0504h` 的有 45 處，涵蓋穩定地圖 `0x11CAC`、捲動、單位登場 `0x22470`／`0x22547`／`0x22656`、指令與道具演出 `0x1C4CC`／`0x1CD17`／`0x1CAC7`、死亡 `0x1DB65`、數字 `0x1DF58`、指令 10..12 的 `0x21548`／`0x2189A`、列震動 `0x24B4D`；`0x1B27A` 寫 `ebx+0x504`。沒有呼叫點抄到 (0,0)。
- 單位登場逐列揭露 `0x22390` 的 VGA 位移同樣以 `0xA0504` 為基底：`0x223DC lea esi,[edi+9FD84h]` 是 `0xA0504-6*320`，頂列分支在 `0x22400` 加回 `0x780`。
- 窗格外四邊（上下各 4 列、左右各 4 欄）不在複製範圍內，留著 VGA 原有的內容。
- `0x21701` 方向相反，從 `[0x53A49]+0x504` 抄回工作緩衝，不是呈現。

### 重製端

Rust 與 Go 同一套改法：

- `copy_native_unit_present_viewport`／`CopyNativeUnitPresentViewport` 抄到 `vga[0x504..]`，目的緩衝必須是完整 320×200。
- `compose_native_transition_frame`（`0x24618` 的 `0x246F3`）也只寫 (4,4) 窗格，四邊保留呼叫端 VGA 原有的內容。
- `native_unit_present_strip_layout_for` 的 VGA 位移加 `0x504`。
- 指令 10..12 的反向複製本來就從 `0x504` 讀，不變。

HD 事件幀沿用穩定世界的幾何：

- 視窗是 `modern_hd_map_viewport()`，即 (24,24)..(1896,1176)。地形、人物、前景與 HUD 不再平移。
- 背景在窗格外四邊取該拍的原生 VGA，介面與範圍層只留窗格內（`modern_player9_event_frame`、`native_event_viewport_contains`）。
- 視窗相對的原生座標 (x,y) 在 HD 世界是 (24+6x, 24+6y)（`native_event_hd_point`／`nativeEventHDPoint`）。效果、數字、遮罩與 LMI 疊圖、單位登場的地面層與條帶都用它。
- 放射計數以 HD 世界座標查時先減 24（`heal_hd_count_at_world`／`healHDCountAtWorld`）。第 23 章舞台底圖本身以視窗為原點，照舊直接查。
- 涵蓋玩家指令 9、指令 10..12 與前奏、治療、複合道具、敵方道具、死亡 26 拍、單位登場與索引轉場。

失敗即關閉：目的緩衝不足 320×200 時，複製與合成在寫入前回錯，呼叫端緩衝不變。

### 驗收

- 單元測試把 (0,0) 斷言改成 (4,4)，並加上窗格外四邊不被寫入的斷言：Rust fd2-campaign 530 項、fd2-game 1195 項；Go `internal/indexedmap`、`cmd/fd2`（含帶私人 HD 包的舞台標記測試）。
- Go→Rust 黃金：present-map、present-bp、present-loc、fdother-native 由修正後的 Go 重生，Rust 逐位元組相同。
- HD 死亡 GPU 與正常 PNG 核對器依收據記下的視窗分辨幾何：(0,0) 是修正前的收據，(24,24) 或空矩形是現行幾何，兩種都逐項照各自的幾何核對。
- 第 5 章敵方指令 0 簡略演出以修正後的 Rust 重跑（`ch05-rust-r2`）：兩次施放各 37 張畫面，視窗內差異數與修正前逐張相同（只在單位圖格與色盤循環區），窗格外 4096 像素每張與原版全等。收據 [`ai-abbreviated-command-ch05-20261207.json`](../data/ui-traces/ai-abbreviated-command-ch05-20261207.json)。

## 2026-12-07 敵方道具演出前的地圖重畫

原版（`RE-CLOSED`，[證據](../data/ida/fd2_item_presentation_redraw_20261207.json)）：

- `0x1C4CC` 的第一個呼叫是 `0x1C517` 的 `0x11CAC(0)`，從目前戰場完整重畫穩定地圖，之後才畫演出。
- `0x20C6F` 的 type 5／13（經 `0x211A4`）、type 20／24（`0x20F80`）與 type 21（經 `0x2111A`）第一個演出呼叫都是 `0x1C4CC`；入口到這裡的直接呼叫沒有畫面輸出。敵方由 `0x15055` 進入，我方由 `0x1BE45` 進入。

重製端：

- Rust `execute_native_ai_item_restore` 在聚焦之後、建畫格之前呼叫 `compose_native_map_frame()`，與敵方指令簡略演出相同。前一段演出在同一個 update 收尾時留在 `native_map_vga`／`native_map_work` 的畫面（例如 #335 收尾的血條）不會進第一張演出。
- 我方道具：非傳送確認後游標留在目標上，評估 anchor 後再合成，見[選目標結束時聚焦回施法者](#2026-12-08-選目標結束時聚焦回施法者)。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試 `ai_item_presentation_recomposes_map_before_first_frame` 讓回復、`0x1CD17`、`0x1CAC7` 三條路線各跑兩次，一次在視窗內留殘影，兩次的底圖要相同；拿掉修正時這項測試失敗。
- 殘影只放在視窗內。`0x11CAC` 只把 work `+0x8088` 的 312×192 抄到 VGA (4,4)，視窗外的邊框與 work 邊緣不重畫，原版與重製端相同。
- 30 章 Rust 重播全數通過，每章檢查點數與存檔 sha256 不變。沒有原版畫面對拍，殘影情境（設定關閉、簡略鏈收尾後同一個 update 接敵方道具）在現有原版收據裡沒有出現。

## 2026-12-08 選目標結束時聚焦回施法者

原版（`RE-CLOSED`，[證據](../data/ida/fd2_player_target_focus_20261208.json)）：

- `0x12D7B(unit)` 讀單位記錄的 x、y，呼叫 `0x12CEA(x, y)`。`0x12CEA` 先在 `0x12D01` 呼叫 `0x11CAC(0)`，依聚焦前的可見游標評估 HUD anchor，再先走 X 軸、後走 Y 軸逐格移游標。`[0x51A83]` 是 0 或 6 時每格不等待；每格之後的 `0x4E031` 只清鍵盤緩衝，不送畫面。
- 指令選目標取消：選擇器回 -1 時，`0x1D3C9` 寫 `[0x51A83]=0`，`0x1D3DA` 呼叫 `0x12D7B(施法者)`，`0x1D3E2` 寫回 1，回到指令格。指令 23 的目的地取消也走這段。
- 道具選目標取消：`0x1BE60..0x1BE73` 是同樣三步，之後回到道具選單。type 23 的目的地取消也走這段。
- 道具確認：第一個選擇器返回後，`0x1BD6C` 寫 `[0x51A83]=1`。`0x1BDAD` 讀道具 type，`0x1BDB4` 在 type 不是 0x17 時跳到 `0x1BE32`，確認後直接 `0x1BE45` 進 `0x20C6F`，游標留在選定的目標上，不存游標也不聚焦。type 5／13、20／24、21 的第一個演出呼叫 `0x1C4CC` 在 `0x1C517` 呼叫 `0x11CAC(0)`，依目標上的可見游標評估 anchor；範圍欄位已重設，底圖沒有範圍標示。
- 只有 type 0x17（傳送）在目的地選擇器確認後，才走 `0x1BE01..0x1BE10` 存游標到 `[0x51CF9]`／`[0x51CFD]`，`0x1BE15..0x1BE28` 是同樣三步，再進 `0x20C6F`。

重製端（Rust）：

- `focus_native_player_actor(actor)` 依序做 range mode 0、`ai_focus_cursor(單位座標)`、range mode 1。`ai_focus_cursor` 是不等待的 `0x12CEA`：開頭 `redraw_native_map_hud`，逐格照 `native_cursor_step_hud`，最後同步 `cur_x`／`cur_y` 與鏡頭。
- `cancel_native_command_target_selection` 與 `cancel_native_item_target_modal` 重設範圍欄位後呼叫它；沒有選取單位時只把 range mode 寫回 1。
- `apply_native_target_item` 的非傳送路線不聚焦，游標留在目標上。type 5／13、20／24、21 在效果計算成功之後呼叫 `redraw_native_map_hud`（`0x1C517`）。傷害路線（20／24、21）再 `compose_native_map_frame()` 才建演出，底圖的游標在目標上、沒有範圍標示。Rust 我方 type 5／13 回復沒有演出，只做 anchor 評估。
- 其他 type（6／7、11、12、14～16、22）的第一個演出呼叫沒有查證，不另評估 anchor。
- 指令 23 與道具傳送（type 0x17）目的地確認後的三次聚焦另見[傳送的三次聚焦與道具傳送的前奏](#2026-12-08-傳送的三次聚焦與道具傳送的前奏)。
- 物理攻擊選目標取消另見[物理攻擊選目標取消的游標回位](#2026-12-08-物理攻擊選目標取消的游標回位)：`0x18FA4` 以 `0x12CEA` 走回 `0x18F2F` 存下的游標，不經 `0x12D7B`。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試涵蓋指令取消與道具取消：游標與鏡頭回到施法者或使用者，range mode 回到 1。道具傷害路線確認後游標留在目標上，第一張演出的底圖和「游標在目標上、評估 anchor 後合成」的結果相同。
- 30 章 Rust 重播 `work/rust-parity-all-focus` 全數通過，每章檢查點數與存檔 sha256 和修改前相同。重播在動作點以絕對座標擺游標，不構成這次聚焦的原版對拍；沒有原版畫面收據。

## 2026-12-08 物理攻擊選目標取消的游標回位

原版（指令 `RE-CLOSED`，等待條件強推論；[證據](../data/ida/fd2_player_target_focus_20261208.json) 的 `18fa4-attack-cancel-return`）：

- 指令環選攻擊後，`0x18F2F..0x18F3D` 把當下游標 `[0x53AB1]`／`[0x53AB5]` 存起來，再以 `0x115B6(0, …)` 選目標。
- 選擇器回 -1 時，`0x18F86` 重設範圍欄位，`0x18FA4` 呼叫 `0x12CEA(存下的游標)`，回傳 0。`0x12CEA` 開頭先 `0x11CAC(0)`，再先 X 後 Y 逐格移游標；`[0x51A83]` 不是 0 也不是 6 時，每一步之後（含最後一步）等一個 tick，每一步之後清鍵盤緩衝。
- 呼叫端 `0x18890` 在回傳 0 時再呼叫一次 `0x18D8C`，指令環在裡面重開，原點是走回後的可見游標。
- `0x18D8C` 不寫 `[0x51A83]`。玩家路徑的寫入端都成對寫回 1，平常每格都等（強推論）。

重製端（Rust）：

- `begin_player_attack_targeting` 在標記射程前存下目前的游標（`native_attack_saved_cursor`）。
- `return_player_attack_target_to_ring` 重設範圍欄位後，有存下的游標與原生視圖時，建立逐格聚焦工作 `native_cursor_walk`（接續是重開指令環），不立刻開環。
- 工作每次 update 推進：第一次先 `redraw_native_map_hud`（`0x12D01`）；每一步照 `move_native_map_cursor` 移一格（先 X 後 Y）、同步游標與鏡頭、`native_cursor_step_hud`。當下 range mode 不是 0 也不是 6 時，這一步之後等一個 BIOS tick（`NATIVE_BIOS_TICK_PERIOD`，以 `game_now` 計，與其他 `0x17AA9` 消費端相同的整 tick 近似）；否則同一次 update 接著走。走到存下的游標、最後一次等待也結束後，才照原本的規則重開指令環。
- 工作進行中，地圖輸入全部擋下（對應每一步的 `0x4E031` 清鍵盤緩衝）。
- 沒有存下的游標或沒有原生視圖時（舊版 JSON 戰場），維持立刻開環。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試：游標從目標格逐格走回選攻擊時的位置，range mode 1 時每一步之間要等滿一個 tick 才走下一格，走完並等完最後一個 tick 才開環；range mode 0 時同一次 update 走完。拿掉回位時測試失敗。
- 30 章 Rust 重播全數通過，重播的「攻擊被拒」路徑要等回位走完才進指令環。

## 2026-12-08 傳送的三次聚焦與道具傳送的前奏

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_player_target_focus_20261208.json) 的 `relocation-focus-sequence` 與 `1be20-item-confirm-focus`）：

- `0x22253` 以可見游標定演出幾何：`0x222EA` 是 `imul eax, [0x53AB9], 18h`（[`fd2_unit_present_stage_20261025.json`](../data/ida/fd2_unit_present_stage_20261025.json)）。每次呼叫前的聚焦決定消失與出現的效果落在哪一格。
- 指令 23，目的地確認後：
  1. `0x1D24B..0x1D25A` 把游標存為目的地 `[0x51CF9]`／`[0x51CFD]`。
  2. `0x1D25F` 寫 `[0x51A83]=0`，`0x1D270` 呼叫 `0x12D7B(施法者)`，`0x1D278` 寫回 1。
  3. `0x1D3F3` 寫 `[0x51A83]=0`，`0x1D3FF` 呼叫 `0x11CAC(0)`。第一段選目標確認後直接進目的地選擇器（`0x1D229..0x1D238`），不經這裡。
  4. `0x1D4CB` 載音效，`0x1D6C8` 跑八階段調色盤，畫面是聚焦施法者後的戰場。
  5. `0x2218A`，進來時 `[0x51A83]=0`：`0x2219D` 以 `0x12D7B(目標)` 聚焦目標，不等待；`0x1CA89` 扣 MP、累計經驗；`0x221FD` 呼叫 `0x22253` 讓目標消失；`0x22205` 寫 0，`0x2221B` 以 `0x12CEA(目的地)` 聚焦，不等待；`0x2223F` 呼叫 `0x22253` 讓目標出現；`0x22247` 寫回 1。
- 道具 type 0x17，目的地確認後：
  1. `0x1BE01` 存游標，`0x1BE15` 寫 0，`0x1BE20` 呼叫 `0x12D7B(使用者)`，`0x1BE28` 寫回 1。
  2. `0x20C6F` 開頭 `0x1D4CB`，`0x2103E` 進 `0x2218A`。`0x1D6C8` 唯一的直接呼叫端是 `0x1CFF0`（[`fd2_function_inventory.json`](../data/ida/fd2_function_inventory.json)，沒有資料參照），道具路徑沒有調色盤前奏。
  3. `0x2218A` 進來時 `[0x51A83]=1`：`0x2219D` 聚焦目標時每一步之後等一個 tick，其餘與指令 23 相同。

重製端（Rust）：

- 指令 23 第一段確認不呼叫 `redraw_native_map_hud`。目的地確認時依序 `focus_native_player_actor(施法者)`、range mode 0、`redraw_native_map_hud`、`compose_native_map_frame`，再開調色盤前奏。
- 道具 type 0x17 目的地確認時 `focus_native_player_actor(使用者)`、`compose_native_map_frame`，不開調色盤，直接進目標聚焦。
- 目標聚焦（`begin_native_relocation_target_focus`）：指令 23 在 range mode 0 下同一次 update 走完；道具在 range mode 1 下交給逐格聚焦工作 `native_cursor_walk`（與物理攻擊取消同一個），每一步等一個 BIOS tick。走完後 `compose_native_map_frame`，從目前戰場與畫面重新建消失段並發布。
- 消失段結束（目標座標已寫成 `0xFF`）：range mode 0，聚焦目的地，`compose_native_map_frame`，重新建出現段並發布。出現段結束沿用原本的記錄寫回與收尾，range mode 回到 1。
- 預檢：目的地確認時仍先在複本上建兩段工作，前置條件不成立就在第一個畫格前拒絕。正式演出用各階段重新建的工作；階段中途建工作失敗時，回復目標座標與確認前的畫面，寫 `load_err`。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試：指令 23 與道具傳送各一項。消失段建立時可見游標在目標上、出現段建立時在目的地上；道具路徑沒有調色盤前奏，目標聚焦每一步等滿一個 tick；指令 23 第一段確認不評估 anchor、目的地確認後游標先回到施法者。
- 30 章 Rust 重播全數通過。

## 2026-12-08 指令環開收時的 HUD 評估

原版（指令 `RE-CLOSED`，閘門不變為強推論；[證據](../data/ida/fd2_hud_redraw_owners_20261208.json) 的 `1741c-ring-open-hud`、`176b4-ring-close-redraw`）：

- 開環 `0x1741C` 的直接呼叫者是外層系統環 `0x16F97`、設定面板 `0x17324`、指令環 `0x18E67`、巢狀系統環 `0x19EB6`、道具子環 `0x1BC77`。它在第一張展開幀之前依序 `0x1297D`、`0x11EEE`、`0x127A9`、`0x174DF` 呼叫 `0x1ACF3`，雙閘門非 0 時評估 anchor。
- 環的等待迴圈 `0x17898` 每一圈都先重組視窗與單位，`0x1793F` 再呼叫 `0x1ACF3`，然後畫環、發布。環開著時 HUD 每圈依當下閘門重畫。
- 收環 `0x176B4` 之後：指令環 `0x18F0E`、外層系統環 `0x16FCB`、巢狀系統環 `0x19EE6`、道具子環 `0x1BCAB` 緊接 `0x11CAC(0)`，之後才比較 ESC 與分派選項；設定面板 `0x1728C` 收環後直接分派，沒有 `0x11CAC`。
- `0x1741C`、`0x177FC`、`0x176B4` 底下沒有可見游標與閘門的寫入端，兩個系統環在開環前只呼叫 CRT；`0x18890` 的後代也沒有閘門寫入端，`0x18D8C` 的間接分派都在 `0x18F0E` 之後。所以等待迴圈每圈與收環後的評估都和開環時同值，閘門等於玩家輸入迴圈當下的閘門。

重製端（Rust）：

- `begin_action_overlay_open` 開頭呼叫 `redraw_native_map_hud`。外層、巢狀、設定面板、移動後的指令環，以及從選目標、道具、法術清單返回的指令環都經過這裡。
- `step_action_overlay_lifecycle` 收環四幀結束、清掉 `ring` 之後、執行接續之前呼叫 `redraw_native_map_hud`；`native_system_options_open` 為真時不呼叫。
- Rust 每幀從狀態重組地圖與 HUD，對應等待迴圈每圈的重組；等待期間不另評估。
- Rust 的戰場沒有道具子環，選物品後直接開道具清單，`0x1BC77`、`0x1BCAB` 沒有對應點。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試：可見游標 (1,6)、雙閘門 1、anchor 1 時，開環後第一張展開幀之前 anchor 已是 `0xF2`，設定面板亦同。開環時游標 (5,5)、開好後改成 (1,6)，一般環收環四幀期間 anchor 不變，接續執行時已是 `0xF2`；設定面板停在 1。拿掉開環評估、收環重繪或設定面板的例外，測試各失敗一次。
- 30 章 Rust 重播全數通過。

同一批靜態證據另外顯示兩項與既有契約不同的行為，見下一節。

## 2026-12-08 系統選單的 ESC 與設定切換

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_hud_redraw_owners_20261208.json) 的 `176b4-ring-close-redraw`，勘誤見 [`fd2_system_overlay_options_ida.txt`](../data/ida/fd2_system_overlay_options_ida.txt) 末段）：

- `0x117E7` 在游標格沒有單位時於 `0x118C1` 呼叫外層系統環 `0x16F55`。回傳 0 時 `0x118CA`／`0x118CC` 跳回 `0x118C1` 再呼叫一次；回傳 1 時 `0x117E7` 回傳 0，回到地圖；其他值照原值回傳。
- `0x16F55` 每次進來都在 `0x16F83` 把選擇寫成 0，再 `0x16F97` 開環。
- 設定面板 `0x1728C`：ESC 在 `0x17355` 經共用收尾返回，`0x171BE jmp 0x17285` 讓 `0x16F55` 回傳 0，所以外層系統環以選擇 0 重開。Enter 在 `0x1734A` 收環之後才切換欄位，四個分支結束都 `jmp 0x172C4` 重建 cell，`0x17324` 以同一個選擇重開。
- 巢狀系統環 `0x19DF7`：ESC 在 `0x19EE6` 重繪後 `0x19EF3` 回傳 0，外層系統環同樣重開。資訊、存檔、讀檔回傳 1（回地圖），離場回傳 -1。
- 外層系統環本身的 ESC 回傳 1，回到地圖；全軍行軍與結束回合的取消也回傳 1。

重製端（Rust）：

- 設定面板 ESC：收環四幀，接續關掉設定面板，以選擇 0 重開外層系統環（`native_system_cursor_overlay` 保持，`begin_action_overlay_open(0)`）。外層系統環素材不完整時才回地圖。
- 巢狀系統環 ESC：收環四幀（含收環重繪），接續關掉巢狀面板，同樣重開外層系統環。
- 設定面板 Enter：先在複本上驗證切換可行，不可行時不收環、顯示原有訊息；可行時收環四幀，接續才切換欄位（音樂、音效、HUD 閘 A 的副作用同時發生），再以同一個選擇重開設定面板。重開時的開環評估讀到新的閘 A。
- 外層系統環 ESC、資訊、存檔、讀檔與各確認框的取消維持回地圖。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試以 `ring_input` 送鍵（`system_submenu_escape_reopens_outer_system_ring`、`system_options_toggle_closes_then_reopens_with_same_selector`）：設定面板 ESC 與巢狀 ESC 收環四幀後外層系統環在開環中、選擇 0、面板旗標已清；外層 ESC 回地圖。設定面板 Enter 選 HUD 閘 A（原值 0、可見游標 (1,6)）時，四幀期間閘 A 仍是 0、anchor 停在 1，收完才切換，以選擇 3 重開，開環評估讀到新的閘 A，anchor 變 `0xF2`。改回舊的 ESC 或原地切換時，對應測試各失敗一次。
- 30 章 Rust 重播全數通過。

## 2026-12-08 玩家行動結束的重繪

原版（指令 `RE-CLOSED`，閘門不變為強推論；[證據](../data/ida/fd2_hud_redraw_owners_20261208.json) 的 `11951-player-action-end`）：

- 玩家控制器 `0x117E7` 在 `0x18890`（`0x11943`）或 `0x17AED`（`0x11926`）返回後，`0x1194F`／`0x11951` 無條件 `0x11CAC(0)`，之後才 `0x1196D` 升級對話、`0x1197B` 章節函式、`0x11985` 自動換手。`0x18890` 回 0（取消）時 `0x1194D` 跳回重選，不經這裡。
- 閘門：`0x18890` 的直接呼叫閉包展開三張分派表（`0x51B91` 90 筆、`0x51D01` 36 筆、`0x523B9` 的 10 個函式）後有 521 個後代，`0x17AED` 有 179 個，都沒有閘 A、閘 B 的直接寫入端；剩下的間接呼叫是 CRT 與音效驅動的函式指標。所以這次評估的閘門與玩家輸入迴圈相同。
- 行動中以 `[0x51A83]=0` 聚焦、沒有逐步評估的情況（例如傳送 `0x2221B` 聚焦目的地），在這裡以行動結束時的可見游標補評。
- 挑目的地時取消（`0x115B6` 回 -1）也經這裡：`0x189AA` 以 `[0x51A83]=1` 走 `0x12CEA` 回原位，每一步都已評估，`0x189BE` 跳 `0x18B77` 回 1，`0x11951` 的評估不改 anchor。Rust 的取消不經 `finish_successful_unit_action`，不另接。

重製端（Rust）：

- `finish_successful_unit_action` 在設好 acted 與 `+5` bit7 之後、`run_pending_native_level_up_dialogues` 之前，`ai_busy` 為假時呼叫 `redraw_native_map_hud`。這個函式在死亡演出、獎勵訊息與升級對話之後會重入，重入時可見游標與閘門不變，評估結果相同。
- AI 行動者不經 `0x117E7`，不評估；AI 回合閘 B 本來就是 0。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試：可見游標 (1,6)、雙閘門 1，玩家收尾在升級對話接手之前 anchor 已是 `0xF2`；`ai_busy` 時停在 1。拿掉評估時測試失敗。
- 30 章 Rust 重播全數通過。

## 2026-12-08 選單位後的等鍵迴圈

原版（指令 `RE-CLOSED`，可見游標與閘門不變為強推論；[證據](../data/ida/fd2_hud_redraw_owners_20261208.json) 的 `18b84-unit-window-wait`）：

- `0x18890` 每次進入都在 `0x18973` 呼叫 `0x18B84`，包括 `0x117E7` 選定單位（`0x11943`）與 `0x18890` 回 0 時 `0x1194D` 的重呼（指令環 ESC 退回原位）。
- `0x18B84` 先查鍵，有鍵就返回；沒鍵且 BIOS tick 變了，就重組視窗、`0x18C6D` 畫單位資訊視窗、`0x18C2C` 呼叫 `0x1ACF3`、發布。入口的 esi 是記錄指標，不會等於 16 位元 tick，所以沒有待處理按鍵時第一圈就評估。
- 迴圈裡可見游標與閘門都不變：閉包沒有閘門寫入端；可見游標的寫入端只經 `0x18C6D` → `0x15F84` → `0x165AC` 可達，而 `0x15F84` 只在讀到 `0xFFEC..0xFFEF` 時呼叫 `0x165AC`，`0x18C6D` 畫的名字（FDTXT_000 第 1..256 號字串）沒有控制碼。每圈評估同值。

重製端（Rust）：

- `prepare_native_player_movement` 是 `0x18B84` 的對應入口（單位選定與指令環 ESC 退回都呼叫它），備好移動計畫與單位資訊視窗後呼叫 `redraw_native_map_hud`。
- 進迴圈時鍵盤緩衝已有按鍵、原版不評估的情況，重製端沒有這層緩衝，照常評估。
- 玩家輸入迴圈的 anchor 平常已在可見游標評估過，這次評估通常不改值；它補的是之前沒評估到的情況。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試 `player_unit_selection_evaluates_hud_in_unit_window_wait`：可見游標 (1,6)、雙閘門 1，`prepare_native_player_movement` 之後 anchor 是 `0xF2`。拿掉評估時測試失敗。
- 30 章 Rust 重播全數通過。

## 2026-12-08 劇情說話者聚焦與關框

原版（指令 `RE-CLOSED`，各呼叫情境的閘門為強推論；[證據](../data/ida/fd2_hud_redraw_owners_20261208.json) 的 `story-closing`）：

- 劇情原語 `0x354FE`／`0x356B7`／`0x35C79` 每一句依序 `0x15F84` 開框（文字帶 `0xFFEC..0xFFEF` 時經 `0x165AC` 聚焦說話者）、`0x16C57` 等鍵、`0x196CB` 收框。
- `0x165AC` 在 `0x165C4` 寫 `[0x51A83]=0`，`0x165D6` 呼叫 `0x12CEA`，`0x165DE` 無條件寫回 1。`0x12CEA` 開頭 `0x12D01` 重繪一次；之後只有捲鏡頭的步重繪，只動可見游標的步不評估 HUD anchor。開框動畫直接寫 VRAM，不經 `0x11CAC`。
- `0x196CB` 只有一個出口，最後 `0x19740 push 0`、`0x19742 call 0x11CAC`，所以每一句收框都依當下可見游標與閘門評估。
- 三個原語與 `0x196CB` 的閉包沒有閘 A、閘 B 的寫入端，`[0x51A83]` 的寫入只有上面兩處。閘門取呼叫情境的值：玩家回合（格子事件 `0x1199C`、玩家行動中的死亡程式 `0x19511`／`0x1AC1A`）閘 B 為 1；敵方回合與換手（`0x1D890`／`0x1D95C`／`0x1D9EC`、`0x1A85A`）閘 B 為 0，不評估。

重製端（Rust）：

- `start_native_dialogue_frames` 在戰場視圖（不是故事視圖）建立說話者聚焦前把範圍模式（`[0x51A83]`）設 0，聚焦完的接續先寫回 1，再備開框。聚焦工作開頭照舊評估一次，逐步評估依範圍模式，所以只動可見游標的步不評估。
- `finish_native_story_dialogue_closing` 在戰場視圖收框後、接續之前呼叫 `redraw_native_map_hud`。升級對話也走這裡，原版同樣是 `0x196CB`；`1e292-level-up-closing` 已證那次評估等於前一次。
- 故事視圖（第 12 章等）另有 HUD，不動戰場的 anchor 與範圍模式。
- Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- 單元測試 `battle_story_speaker_focus_defers_hud_to_dialogue_close`：13×8 地圖、鏡頭不動，可見游標 (5,6)、雙閘門 1、anchor 1，說話者在 (1,6)。聚焦時範圍模式是 0，走完可見游標 (1,6)、範圍模式寫回 1、anchor 仍是 1；收框後 anchor 是 `0xF2`。拿掉設 0 或拿掉收框評估時測試各失敗一次。
- 30 章 Rust 重播全數通過。
- 說話者聚焦途中的畫面（例如開框背景上的 HUD）沒有原版同狀態收據。

## 2026-12-08 指令 23 選目的地時的範圍模式

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_player_target_focus_20261208.json) 的 `1d188-command23-destination-selector`，#339）：

- `0x1CFF0` 在 `0x1D188` 寫 `[0x51A83]=record[+4]+2`，之後選目標（`0x1D1DA`）、算效果名單（`0x1D211`）、選目的地（`0x1D238`）連著跑，中間沒有改寫；目的地確認後 `0x1D25F` 才寫 0。`0x115B6`、`0x14818`、`0x4DBFC` 的閉包都沒有寫入端。
- 指令 23 的記錄是 `00 00 00 03 00 14 03`，所以目的地階段 `[0x51A83]=2`。範圍欄位在 `0x1D221` 被 `0x4DBFC` 清回 0xFF。
- 模式 6 的 Enter 判定不讀 `[0x51A83]`；逐步重繪只看它是否非 0。可見差別只有 `0x122DC` 在游標格畫的標記：1 畫描述子 0，2 畫描述子 1。
- 道具傳送（type 0x17）在 `0x1BD6C` 寫 1，目的地階段是 1，不在本節範圍。

重製端（Rust）：

- `begin_native_command23_destination` 清欄位後把範圍模式設成記錄的 `native_map_overlay_selector_from_record_byte(effect_mode)`，即 2，原本是固定 1。
- 道具傳送照舊是 1。Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- `test_native_command23_formal_confirm_cancel_and_full_presentation` 進目的地階段時斷言範圍模式是 2、欄位全是 0xFF。
- 30 章 Rust 重播全數通過。沒有原版同狀態畫面對拍。

## 2026-12-08 戰場道具子環

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_battle_item_subring_20261208.json)，#338）：

| 項目 | 原版 | 證據 id |
|---|---|---|
| 進場 | `0x1B8A6` 為 0 回 -1；`0x14818(游標, NULL, 1, 1, 3)` 數相鄰我方，0 個時第 1 格不可用 | `1bbdc-subring-entry` |
| 環表 | 方向表 `0x51F05`=[8,9,10,11]，可用表 `0x53F32`=[0,0,0,0]；`0x173E7` 選第一個可用方向 | `1bbdc-subring-entry` |
| ESC | `0x1BBDC` 回 -1，`0x18D8C` 回 0，指令環重開並由 `0x173E7` 選第一個可用方向 | `18d8c-item-return` |
| 分支回傳 | 四個分支取消或完成都回 0，子環重開；只有道具使用成功回 1 結束行動 | `18d8c-item-return` |
| 0 使用 | 既有道具面板（模式 1）；面板取消回子環 | `1bbdc-case0-use` |
| 1 交付 | 面板模式 0 選格子 → 相鄰我方選對象 → 游標走回 → 對象有空格就移過去，滿了就開對象面板選一格互換 | `1bbdc-case1-give` |
| 2 裝備 | `0x1BFFE`：面板模式 0，Enter 時職業相容才裝備並重算，不相容不動；ESC 收合 | `1bffe-case2-equip` |
| 3 丟棄 | 面板模式 0 選格子就移除，沒有確認 | `1bbdc-case3-drop` |
| 交付旗標 | `[0x53C53]` 在選單位時歸零，交付或交換成功設 1；設了之後指令環 ESC 改成就地結束行動 | `53c53-handoff-flag` |

重製端（Rust）：

- 指令環第 2 格收環後開道具子環。子環沿用指令環的開收動畫與方向閘門，只換 `ActionOverlayState`：方向表 [8,9,10,11]，可用表第 1 格依相鄰我方數量。可用表在開環時算一次，原版也是每次進場複製一次。
- 子環 ESC 與每次重開前的 `0x1B8A6` 為 0 時，回指令環並重選第一個可用方向（`begin_battle_action_overlay`）。
- 道具面板多一個用途欄：使用、交付、交換、裝備、丟棄。使用照舊；其他四種用模式 0 的選擇器，不擋 row+0x0D 為 0 的物品。面板 ESC 改回子環；面板在交付、丟棄確認時照 `0x1B932` 收合後才接下一步。
- 交付選對象：欄位由 `native_command_target_field_bytes(…, 1, 1, …)` 寫入，Enter 依 `native_cursor_confirmation_allowed(…, 3, …)`；範圍模式不改。確認或 ESC 都先清欄位，再以 `0x12CEA` 走回子環收環時存下的游標。原版選目標開頭會聚焦第一個候選並可用 Z 輪替，Rust 所有選目標都還沒有這段，交付沿用目前慣例，另列缺口。
- 交付交易：對象有空格時用 `transfer_native_inventory_item`；滿了就開對象面板，互換依原版四步的順序（對象移除、對象加入、行動者移除、行動者加入）。兩者成功都設交付旗標，只重算行動者。
- 裝備：相容判定與商店收件人相同，`can_equip(native_record_class, 物品列 byte0)`；相容才 `equip_native_compact_slot`，面板重畫。
- 交付旗標在選單位時歸零；指令環 ESC 時旗標已設就呼叫 `finish_successful_unit_action`，不撤回移動。
- 失敗即關閉：缺原版八格、面板素材、效果表或地形旗標時不改任何狀態，留下訊息；相鄰計數算不出來時第 1 格視為不可用。

驗收（`RUNTIME-E1`）：

- `native_item_panel_ui_test` 的 `item_subring_tables_follow_0x1bbdc`、`item_subring_with_empty_inventory_reopens_command_ring`、`item_subring_escape_reopens_command_ring_at_first_available`、`item_give_moves_item_to_adjacent_ally_and_sets_handoff`、`item_give_to_full_ally_opens_exchange_and_swaps`、`item_handoff_escape_ends_action_without_undoing_move`、`item_equip_requires_class_compatibility`、`item_drop_returns_to_command_ring_after_last_item`，以及 fd2-rules 的兩項互換測試。改壞環表、交付旗標、相容判定、ESC 分派、丟棄交易時，對應測試各自失敗。
- 30 章 Rust 重播不退步。沒有原版同狀態畫面對拍。
- 裝備後 `0x184C0` 以選取 -1 重畫，`0x1B9DE` 下一圈是否補畫選取列沒有查；Rust 重畫時保留選取列，與商店裝備相同。

## 2026-12-08 選目標開頭聚焦第一個候選

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_battle_item_subring_20261208.json) 的 `115b6-first-candidate-focus` 與 `115b6-caller-arguments`，#340）：

- `0x115B6(模式, 數量, buf)` 進場時，模式不是 6 且數量不是 0，就取 `buf[0]` 的單位；它的 +7 不是 0x79 時，經 `0x12D7B` → `0x12CEA` 讓游標走到它。每一步是否等 tick 照當下的 `[0x51A83]`。
- 等鍵迴圈裡，Z（0x2C）或數字鍵 5（0x4C）先把索引加 1，等於數量時回 0，再做同樣的 +7 檢查與聚焦。+7 是 0x79 時索引照樣前進，游標不動。
- `buf` 是同一次 `0x14818` 依記錄順序填的候選：+5 bit0 為 0、所在格的欄位位元組不是 0xFF、+6 符合代碼。
- 五個帶數量的呼叫端，傳給 `0x115B6` 的模式都等於傳給 `0x14818` 的代碼：

| 呼叫點 | 選擇器 | 模式 |
|---|---|---|
| `0x18F76` | 物理攻擊 | 0 |
| `0x1BD54` | 道具使用第一段 | 道具列 +0x15 |
| `0x1BEDB` | 交付選對象 | 3 |
| `0x1D1DA` | 指令 23 第一段 | 指令記錄 +6 |
| `0x1D2E3` | 其他指令（記錄 +3 不是 0） | 指令記錄 +6 |

- 不聚焦的呼叫端：記錄 +3 為 0 的指令（`0x1D3AC`，數量 0）、目的地選擇 `0x1BDF2` 與 `0x1D238`（模式 6）、選單位後的等鍵迴圈 `0x18981`（數量 0）。

重製端（Rust）：

- `battle::native_field_target_candidates` 照 `0x14940..0x149EB`，從剛寫好的欄位（`native_tile_blit_modes`）取候選。
- `native_target_candidate_focus(擁有者, 代碼)` 建清單，再以 `NativeCursorWalk` 聚焦第一個候選；`cycle_native_target_candidate` 處理 Z 與數字鍵 5。清單記下由哪個選擇器建立，換到別的選擇器或目的地階段時 Z 不輪替。
- 接在 `begin_player_attack_targeting`（欄位寫成才聚焦）、`begin_native_target_item`、`begin_native_item_give_targeting` 與 `begin_native_command_target_selection`（記錄 +3 不是 0）。
- 沒有 +7 原始值（`has_battle_fig` 為假）的單位不聚焦，失敗即關閉。
- 30 章重播測具在攻擊與道具使用的選擇器開頭先等聚焦走完，再把游標移到目標；道具使用要移回使用者自己。Go 凍結，不改。

驗收（`RUNTIME-E1`）：

- fd2-rules `native_field_target_candidates_follow_record_order_and_field`：記錄順序、+5 bit0、0xFF 格與代碼過濾。
- `native_item_panel_ui_test` 的 `give_target_focuses_first_candidate_and_z_cycles`：交付聚焦 `buf[0]`、Z 前進與回 0、+7 為 0x79 時不動、換選擇器後不輪替。`command_target_focus_follows_record_byte3`：指令 23 聚焦第一個候選，目的地階段不輪替，記錄 +3 為 0 時不聚焦。
- 改壞交付入口、+3 判斷、0x79 檢查、擁有者檢查或回 0 時，對應測試各自失敗。
- 指令 23 的兩項既有測試改成先等聚焦走完：要在施法者格確認時把游標移回施法者；檢查第一段確認不重評 HUD 時，先把聚焦途中評估過的 HUD 重設。
- 30 章 Rust 重播與基準相同。沒有原版同狀態畫面對拍。

## 2026-12-08 第二十一、二十二章回合事件 47／48／49

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_turn_events47_49_20261208.json)，#33）：

- 事件 47 `0x35112`（第 21 章 T2／4／6／8）：`0x10B4E(回合/2)` → `0x17AA9(1)` → 四次 `0x135DD`，依序 (0,0)、(0x1C,0)、(0x1C,0x20)、(0,0x20)，每次之後 `0x17AA9(8)`。`0x35195` 比對 `[0x53BEF]`，等於 2 才顯示文字庫第 3 句。
- 事件 48 `0x351C6`（第 21 章 T3，沒有登場群組）：`0x3419C(0x23,0x2A,3)`，再跳 `0x34F39` 做 `0x3419C(0x43,0x4A,3)`。兩段都只換 +0x34 的低 4 位元。
- 事件 49 `0x351E9`（第 22 章 T3／7）：`0x10B4E(回合/2)` → `0x135DD(0x20,0x23)` → `0x17AA9(8)` → `0x135DD(0,0x23)` → `0x17AA9(8)`。`0x35236` 比對 `[0x53BEF]`，等於 3 才經 `0x35A20` 共用尾段顯示文字庫第 1 句。
- 登場群組公式沿用已閉合的 [`fd2_reinforcement_eax_sources.json`](../data/ida/fd2_reinforcement_eax_sources.json)，沒有重解。

可編輯資料：

- `tools/extract_native_death_events.py` 新增兩種核對形式：`spawn_group` 的 `group_from="round_half"`（`sar`／`sub`／`sar` 有號向零截斷除以 2），與守衛 `guard_round_eq`（`cmp [0x53BEF],N; jne`）。受守衛管的動作帶 `when.round_eq`。
- 回合事件列只在 `[0x53BEF]` 等於列回合時分派，所以 `sync_native_turn_events.py` 的 `bind_round` 依列回合代入群組，並靜態保留或刪除帶 `round_eq` 的動作。執行期的條件只認 `state_eq`、`state_ne`、`round_lt` 與 `any_active`；降階後仍有其他條件時 `sync_native_death_programs.lower` 報錯，不讓它被當成成立。
- 降階結果：第 21 章 T2 是登場 1、等 1 tick、四次鏡頭各接 8 tick、文字 3；T4／6／8 是登場 2／3／4 與同樣的等待和鏡頭；T3 是兩筆 `ai_mode_range`。第 22 章 T3 是登場 1、兩次鏡頭各接 8 tick、文字 1 的三句；T7 是登場 3 與兩次鏡頭。tick 換成毫秒沿 58 的 BIOS tick 近似，不宣稱 `0x17AA9` 初始 latch 逐週期一致。
- Rust 與 Go 讀同一份劇本，執行期程式不改。Go 凍結，不重編、不發版。

驗收（`DATA-READY`）：

- 轉寫工具 `--check` 逐條比對 61 個事件的原始指令與覆蓋。把事件 47 的守衛回合改成 4、事件 49 第二次鏡頭的 x 改成 1，或拿掉事件 48 第二段時，工具各自報錯。
- `sync_native_turn_events.py --check` 全域一致；維持 spawn 版本的回合事件從 12 筆降到 5 筆，剩下的是第 1 章 0～3（由手寫劇本事件承接）與第 3 章 9（劇本已有完整動作）。

驗收（`RUNTIME-E1`）：

- fd2-rules `chapter21_22_turn_events_47_48_49_follow_native_handlers` 載入正式劇本，用遊戲端同一個 `trigger_actions_where` 逐回合取動作，核對上面的順序與參數，以及沒有事件的回合。期望的對白索引改錯，或資產根換回只有登場的舊劇本時，測試失敗。
- 30 章 Rust 重播與基準相同。第 22 章計畫走過第 3 回合敵方階段，事件 49 T3 實際執行。第 21 章在第 2 回合清場，事件 47／48 的分派點沒有走到；第 22 章 T7 也沒有。沒有原版同狀態畫面對拍。

## 2026-12-09 第一章事件 0～3 的轉寫核對與第三章事件 9

原版（指令 `RE-CLOSED`；[證據](../data/ida/fd2_turn_events_ch01_ch03_20261209.json)，#33）：

- 事件 9 `0x344C2`（第 3 章 T3，phase 2）：`0x3453E(6)` 非零（記錄 6 的 +5 bit0 已設）就返回。否則依序 `0x10B4E(2)`、`0x135DD(3,0)`、`delay(800)`、`0x135DD(3,0x11)`、`delay(200)`，最後顯示文字庫第 4 句。
- 事件 0～3（第 1 章 T3／4／5／6）沿用 [`fd2_ch01_turn_events_20260908.json`](../data/ida/fd2_ch01_turn_events_20260908.json) 的 IDA 指令。新出現的三個 helper：
  - `0x11CAC(1)`：重畫。
  - `0x4E031`：只清鍵盤緩衝。
  - `0x32999(group)`：帶登場演出的增援。

可編輯資料：

- 轉寫工具新增 `redraw`、`kbd_flush`、`spawn_intro` 三種核對形式，事件 0～3 與 9 都進 `EVENTS`，逐條比對指令並檢查覆蓋。
- 事件 9 由同步工具以同一 id `reinforce_ch03_e9_t3` 取代舊事件，有三處不同：
  - 條件：舊事件用事件層的 `unit_slot_active=6`（在場且活著），新版每個動作帶 `native_when.any_active=[6,6]`，讀記錄 +5 bit0，與 `0x3453E` 相同。
  - 對白：舊事件是純文字加說話者編號，新版改成文字庫第 4 句的七個原生對白參照，走原生對白框。
  - 鏡頭與延遲：新版帶原版來源位址。
- 第 1 章四個事件仍由 `tools/generate_ch01_turn_event_dialogue.py` 產生，保留手寫 id、父親群組的 own 陣營與 call 位址當對白來源的慣例。同步工具不重寫它們，改用 `verify_external_turn_event` 逐項核對：
  - 觸發條件與 native_event_id。
  - 比對形式的動作序列與參數。`0x4E031` 不產生動作；`0x32999` 與其後的清緩衝、重畫、`0x1366A(r)` 合成一個帶 `following_acting` 的登場。
  - 每個來源位址都落在對應轉寫動作的指令區間內。
  - 對白句數。
- 同步工具遇到無法降階或核對失敗時整批停下、不寫檔、結束碼非零。`lower()` 對 `spawn_intro` 沒有通用降階，直接報錯。
- 全域 `sync_native_turn_events.py --check` 的「尚未轉寫的回合事件」為 0 筆。

驗收：

- 轉寫 `--check` 66 個事件一致。
- 外部核對的三個負控制各自報錯：
  - 把手寫劇本的鏡頭改成 (12,16)。
  - 把對白來源移到 `0x34250`。
  - 刪掉一句對白。
- 拿掉事件 47 的群組來源時，同步工具以結束碼 1 失敗。
- fd2-rules `chapter3_turn_event9_follows_native_handler` 核對動作序列，以及記錄 6 +5 bit0 設與不設時的條件結果。資產根換回舊劇本時，這項測試失敗。
- 鐵諾增援的舊測試（Rust 與 Go 各一項）照遊戲端逐個動作判斷 `native_when`，以扣血路徑讓鐵諾死亡：死亡時不增援、不播對白；在場時增援 12 名並播七句，說話者 77、2、77、8、2、8、77。`fire()` 是同步相容路徑，不看 `native_when`，不能用來驗這類事件。
- 30 章重播結果與前一輪相同，第 3 章在第 3 回合由 12 名變 24 名並有 `mark:reinforcements_arrived`。

## 2026-12-10 #342 敵方聚焦後的地圖重繪

原版（指令 `RE-CLOSED`；[`fd2_redraw_callers_hud_gates_ida.txt`](../data/ida/fd2_redraw_callers_hud_gates_ida.txt) 第 36 行、[`fd2_hud_redraw_owners_20261208.json`](../data/ida/fd2_hud_redraw_owners_20261208.json)）：

- 敵方回合的聚焦 `0x12CEA` 在 `0x12D01` 無條件 `push 0; call 0x11CAC`，之後逐格移動游標，鏡頭捲動或 `[0x51A83]!=0` 時再重繪。`0x11CAC` 是一般地圖重繪（[104](104-regression-baseline-review-20260909.md)、[105](105-phase-banner-timing-20260910.md)）。
- 所以聚焦結束時，離屏地圖緩衝已是最後鏡頭的畫面。之後的指令、道具與攻擊演出都以這份緩衝當底圖。

重製端（Rust 與 Go）：

- 原本：`ai_focus_cursor`／`aiFocusCursor` 評估 HUD anchor、逐格移游標並更新視圖狀態，像素合成延到 Draw。敵方的指令、道具與攻擊演出在同一次 update 裡、聚焦之後立刻建立，拿到的 `native_map_work`／`native_map_vga` 與穩定快照（Rust `native_map_hd_steady`、Go `nativeMapFrameSource`）還是聚焦前鏡頭的合成。
  - HD 下，複合演出以凍結輸入（舊鏡頭）重建原生畫格，和以新鏡頭換算的演出比對不符，失敗即關閉。三種錯誤都出自這裡：`native map-mask reconstruction differs`、`typed input differs from frozen VGA snapshot`、`native command tail origin before work buffer`（目標依舊鏡頭換算，落在工作緩衝之前）。
  - 原版美術下，修正前後的重播檢查點與逐幀畫面相同（見驗收），舊底圖沒有反映在檢查點上。
- 現在：聚焦結束時（`sync_native_map_view` 之後），只要戰場地圖素材齊全且不是劇情地圖視圖，就以 `compose_native_map_frame`／`composeNativeMapFrame` 補一次合成，對應 `0x11CAC(0)`。合成失敗寫進 `load_err`／`loadErr`，前綴「敵方聚焦重繪：」。Rust 的玩家聚焦 `focus_native_player_actor` 也走 `ai_focus_cursor`，同樣補合成；`0x12CEA` 不分呼叫者，開頭都會重繪。

驗收（`RUNTIME-E1`）：

- 單元測試：Rust `test_ai_focus_recomposes_native_map_at_new_camera`、Go `TestAIFocusRecomposesNativeMapAtNewCamera`（[`native_ai_focus_redraw_test.go`](../../remake/cmd/fd2/native_ai_focus_redraw_test.go)）以第一章 map0 的真實素材把聚焦移到地圖右下角，驗穩定快照的鏡頭等於聚焦後的鏡頭，原生畫格等於以該快照重新合成的結果。拿掉修正時兩版都失敗：快照停在 (0,0)。
- Go `TestExecuteNativeAICommand13WaitsForIndexedPresentation` 原本先驗「沒有基準畫格時指令 13 拒絕」。地圖素材齊全時這個狀態已不會出現，拿掉該斷言與其後手動補的合成；之後成功的那次呼叫依賴聚焦重繪，拿掉修正時以 `native command heal presentation raw view/frame unavailable` 失敗。
- Rust 30 章重播（原版美術）逐章狀態、檢查點數與存檔 SHA-256 和修正前（`work/rust-parity-all-341`）相同。
- Rust 30 章以真實 HD 包重播：第 2～30 章中 28 章通過，檢查點數與存檔 SHA-256 和原版美術的重播相同；第 21 章停在中毒扣血對白缺說話者 92 的 HD 頭像，#343 補圖後重播通過，檢查點數與存檔 SHA-256 同樣和原版美術相同（見 [61](61-modern-theme-runtime-spec.md#戰場單位的hd頭像補齊343)）。第 1 章另以 `rust_parity_ch01.sh` 的 `FD2_PARITY_THEME_PACK` 重播，40 筆檢查點、FD2.SAV 與酒店存檔和 Go 黃金逐位元組相同。三種 #342 錯誤都不再出現。
- Go 12 章（4、6、8、10、13、14、15、16、18、19、21、30）以 `tools/chapter_parity.sh` 重播：
  - 原版美術：修正前後逐章 gate、逐幀重製端 SHA、節點與交易相同。
  - HD（`FD2_PARITY_THEME_PACK`）：不再出現三種 #342 錯誤；行為、節點、交易三個 gate 和原版美術相同，只有畫面 gate 因比原版像素而不過。例外是第 8、10、16 章在既有失敗處（#344）改報死亡獎勵訊息的 HD 錯誤，[#344 修正重播測具](#2026-12-11-344-重播測具在死亡演出期間交回控制)後不再出現；第 21 章停在說話者 92，#343 補圖後三個 gate 與原版美術相同。
- 全套：Rust `tools/rust_game_test.sh` fmt、clippy 乾淨，fd2-game 1224 項通過；Go `tools/remake_go_test.sh` 除上述指令 13 測試與字串盤點（新字串「敵方聚焦重繪：」歸 `internal_diagnostic`）外沒有失敗，兩項改完後單獨重跑通過。
- 這是重製端重播，不是一般玩家路徑，也沒有原版畫面對拍。

## 2026-12-11 #344 重播測具在死亡演出期間交回控制

`d36339a4`（2026-10-21「接通普通行動與狀態致死HD演出」）讓玩家行動擊倒的單位走 `0x1DB65` 死亡演出：`finishSuccessfulUnitAction` 開演出後先返回，演出完的續行才結算行動並判勝負。

重製端（Go）：

- 原本：Go 重播測具的 `playerHasControl` 沒有把這段演出算進去。演出一開始，測具就以為玩家拿回操作權：
  - 拍 `attack_result` 檢查點時，原版已到掉落對白，重製端還在演出中，記成游標（第 15 章節點第 44 筆）。
  - 送 END：`endTurn` 開了 END 回復。Update 先處理 END 回復就返回，輪不到死亡演出，兩者互等（第 30 章 `end_turn(seq 129)`）。
  - 選單位與移動：走行在演出期間推不動（第 8、10、16 章「移動動畫沒有結束」）。
- 產品端不受影響：演出期間 Update 在 `nativeCh28PostPresent` 分支就返回，玩家輸入、AI 與走行都到不了。
- 現在：`playerHasControl` 另外要求 `nativeCh28PostPresent == nil` 與 `!nativeActionDeathPresentationPending()`，與 Rust `parity_player_has_control` 相同。只改測具，產品碼不動。
- 鎖血解鎖：Go `updateHPLocks` 收到空綁定時，戰鬥已有結果或已離開戰場就不等游標，與 Rust `update_hp_locks` 相同（第 19 章 r6 清場後解鎖）。同樣只改測具。

Rust 在 `ba66a4a4`（2026-11-23，第 2 章）已補同樣兩個條件，另在正式 `end_turn` 入口拒絕死亡演出期間重入；Go 沒有跟著補，所以 #344 的 Go 重播一直停在這裡。Go 的 `endTurn` 入口維持原樣，理由見上一段的產品端說明。

二分結果與各章證據見 [`fd2-go-replay-bisect-344-20261211.json`](../data/fd2-go-replay-bisect-344-20261211.json)。

驗收（`RUNTIME-E1`，Go 12 章，輸入同二分）：

- 原版美術：12 章四個 gate 全過。第 8、16、19、30 章在 `d36339a4` 之前就不過，原因在輸入或判定工具，修正如下：
  - 第 8 章：總表配的是非加強槽，收據用加強槽。由同一個非加強槽加 `--boost-only --boost-base-ap 200 --boost-base-dx 60` 重建，雜湊與 `ch08-manifest.json` 的 `8113b684…` 相同；原版輸出以 dosgolem `d1414930` 照收據計畫 `ch08-boost-sample` 重生。
  - 第 16 章：#345 讓判定工具認得 `sub_16C57` 等 tick 區段（`0x16D00..0x16D18`）的對白等待。
  - 第 19 章：改用走完 r6 計畫的原版輸出 `sample-r3`，並補上前述鎖血解鎖條件。
  - 第 30 章：輸入不變，照收據的判定命令加 `--frame-policy advisory` 與終局原版存檔（`tools/chapter_parity.sh` 的 `FD2_PARITY_ENDING_ORACLE_SAVE`）。
- Rust：第 8、19 章以新輸入重播通過，結束存檔與原版覆蓋層存檔相同；第 30 章輸入沒變，之前已通過。`docs/data/rust-parity-chapters.json` 的第 8、19 章已改成這組輸入。
- HD（`FD2_PARITY_THEME_PACK`）：12 章的行為、節點、交易 gate 都和原版美術相同（第 8、19、30 章用上述新輸入，Rust 第 8、19 章 HD 也通過）。長章要放寬資源，第 13 章用 `FD2_PARITY_MEMORY=12g`，第 8 章用 `FD2_PARITY_GO_TIMEOUT=40m`。
- 這是重製端重播，不是一般玩家路徑，也沒有原版畫面對拍。

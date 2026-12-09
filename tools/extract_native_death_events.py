#!/usr/bin/env python3
"""把死亡效果型態 2 用到的全域事件處理器轉寫成可編輯的型別化動作。僅限 Docker。

死亡效果（FDFIELD b22..b24 → runtime +0x31..+0x33）由 0x1B6B7 收集、0x1AA1D
逐筆分派：型態 0 物品、型態 1 金錢、型態 3 顯示章節戰場文字庫第 N 句、型態 2 在
delay(200) 之後呼叫全域事件表 0x51B91 的第 id 項，參數是擊殺者的索引。

本工具的轉寫是人工逐一讀出來的（下方 EVENTS），但每個動作都宣告它對應的原始
指令範圍，工具會重新反組譯、以動作專屬的樣式核對參數；另外從處理器入口沿著跳躍
走到 ret，檢查每一條非序言／收尾的指令都屬於某個動作或條件。漏轉寫或抄錯都會
直接失敗，不會產生一份看起來完整的資料。

用法（容器內）：
  python3 tools/extract_native_death_events.py --exe /orig/FD2.EXE --check
  python3 tools/extract_native_death_events.py --exe /orig/FD2.EXE --write
"""

import argparse
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from capstone import CS_ARCH_X86, CS_MODE_32, Cs  # noqa: E402
from disasm_le import build_fixups, load_code  # noqa: E402
from le_xref import parse_le  # noqa: E402

OUTPUT = ROOT / "remake/assets/data/native_death_events.json"
REFERENCE = ROOT / "docs/data/fd2-reference-files.json"
EVENT_TABLE = 0x51B91
EVENT_COUNT = 90

# 全域位址（fixup 目標，LE linear）。
UNITS = 0x53A45        # runtime record 陣列指標，每筆 0x50 bytes
TEXT_BANK = 0x53A79    # 章節戰場文字庫（FDTXT 資源 = [0x53C03] + 1）
STATE = 0x53AD5        # battle-local 狀態表指標（重製端 NativeEventState）
CONTROL = 0x53A55      # 回合事件控制列指標（+3 起每 3 bytes 一列）
ROUND = 0x53BEF        # 回合計數
RANGE = 0x51A83        # 地圖範圍 overlay 選擇值
GATE = 0x53AFA         # 0x10B4E 的 raw placement gate
EXP = 0x53EC8          # 本次行動累積的經驗


def H(value):
    return f"0x{value:x}"


# ---- 轉寫 ----
# 每個動作的 ranges 是 [起, 迄) 的 LE linear 範圍；跨共用尾段時給多段。
# when 是條件：state_eq／state_ne（狀態表索引, 值）、round_lt（回合上限）、
# round_eq（回合等於；只出現在回合事件，sync_native_turn_events 代入列回合時靜態解掉）、
# any_active（單位索引區間，含兩端）。條件在執行到該動作時才判斷，與原版
# 在同一時間點讀取狀態的順序一致。
def op(kind, ranges, **args):
    return {"op": kind, "ranges": ranges, **args}


EVENTS = [
    # 第一章 T3／4／5／6 的四個回合事件。劇本由 tools/generate_ch01_turn_event_dialogue.py
    # 產生並保留手寫 id；sync_native_turn_events.py 以這裡的轉寫逐項核對，不重寫。
    # 原始指令：docs/data/ida/fd2_ch01_turn_events_20260908.json。
    {"id": 0, "handler": 0x341DB, "ops": [
        op("join_party", [(0x341E6, 0x341F0)], char_id=1),
        op("spawn_group", [(0x341F0, 0x341FA)], group=3, gate=0),
        op("pan", [(0x341FA, 0x34206)], x=5, y=8),
        op("redraw", [(0x34206, 0x34210)]),
        op("delay", [(0x34210, 0x3421A)], ms=100),
        op("acting", [(0x3421A, 0x34224)], resource=7),
        op("kbd_flush", [(0x34224, 0x34229)]),
        op("dialogue", [(0x34229, 0x34250)], text=11),
        op("range_zero", [(0x34250, 0x3425A)]),
        op("spawn_group", [(0x3425A, 0x34264)], group=7, gate=0),
        op("redraw", [(0x34264, 0x3426E)]),
        op("delay", [(0x3426E, 0x34278)], ms=100),
        op("acting", [(0x34278, 0x34282)], resource=8),
        op("kbd_flush", [(0x34282, 0x34287)]),
        op("dialogue", [(0x34287, 0x342AE)], text=3),
        op("reset_pose", [(0x342AE, 0x342B3)]),
    ]},
    {"id": 1, "handler": 0x342B5, "ops": [
        op("pan", [(0x342C0, 0x342CC)], x=0xB, y=0x10),
        op("spawn_intro", [(0x342CC, 0x342D6)], group=4),
        op("kbd_flush", [(0x342D6, 0x342DB)]),
        op("redraw", [(0x342DB, 0x342E5)]),
        op("acting", [(0x342E5, 0x342EF)], resource=3),
        op("reset_pose", [(0x342EF, 0x342F4)]),
        op("dialogue", [(0x342F4, 0x3431B)], text=4),
    ]},
    {"id": 2, "handler": 0x3431D, "ops": [
        op("pan", [(0x34328, 0x34334)], x=0, y=0x10),
        op("spawn_intro", [(0x34334, 0x3433E)], group=5),
        op("kbd_flush", [(0x3433E, 0x34343)]),
        op("redraw", [(0x34343, 0x3434D)]),
        op("acting", [(0x3434D, 0x34357)], resource=4),
        op("reset_pose", [(0x34357, 0x3435C)]),
        op("dialogue", [(0x3435C, 0x34375), (0x3430D, 0x3431B)], text=5),
    ]},
    {"id": 3, "handler": 0x34377, "ops": [
        op("pan", [(0x34382, 0x3438E)], x=0xB, y=0xB),
        op("spawn_group", [(0x3438E, 0x343A6)], group=6, gate=1),
        op("redraw", [(0x343A6, 0x343B0)]),
        op("acting", [(0x343B0, 0x343BA)], resource=6),
        op("reset_pose", [(0x343BA, 0x343BF)]),
        op("kbd_flush", [(0x343BF, 0x343C4)]),
        op("dialogue", [(0x343C4, 0x343DD), (0x3430D, 0x3431B)], text=6),
    ]},
    {"id": 4, "handler": 0x343E2, "ops": [
        op("record_bytes", [(0x343EC, 0x343FA)], unit=13, writes=[[6, 1, 1]]),
        op("dialogue", [(0x343FA, 0x34421)], text=7),
    ]},
    {"id": 5, "handler": 0x34D68, "ops": [
        op("spawn_group", [(0x34BEC, 0x34BF6)], group=1, gate=0),
        op("dialogue", [(0x34BF6, 0x34C1D)], text=1),
    ]},
    # 第十三章第9回合raw camp0；主證據與READY入口見58及
    # fd2_ch13_result_conditions_20261001.json的event7_transcription_review。
    {"id": 7, "handler": 0x34D72, "ops": [
        op("pan", [(0x34D7C, 0x34D88)], x=27, y=5),
        op("spawn_group", [(0x34D88, 0x34DA0)], group=2, gate=1),
        op("acting", [(0x34DA0, 0x34DAA)], resource=46),
        op("reset_pose", [(0x34DAA, 0x34DAF)]),
        op("dialogue", [(0x34DAF, 0x34DCD), (0x34C0F, 0x34C1D)], text=8),
    ]},
    # map13 selector0 的行動收尾事件；同一張全域事件表，沿用既有型別。
    # READY 與未物化槽位的 +0x34 覆寫證據見 fd2_ch14_event10_20261002.json。
    {"id": 10, "handler": 0x34E3B, "guards": [
        op("guard_state", [(0x34E45, 0x34E52)], index=0x10, equals=0),
    ], "ops": [
        op("ai_mode_range", [(0x34E52, 0x34E5F)], first=0x10, last=0x47, mode=0,
           when={"state_eq": [0x10, 0]}, mode_from_zero_guard=(0x34E45, 0x34E52, 0x34E8F)),
        op("dialogue", [(0x34E5F, 0x34E86)], text=1, when={"state_eq": [0x10, 0]}),
        op("state_set", [(0x34E86, 0x34E8F)], index=0x10, value=1,
           when={"state_eq": [0x10, 0]}),
    ]},
    {"id": 12, "handler": 0x34594, "guards": [
        op("guard_state", [(0x3459E, 0x345AB)], index=0x10, equals=0),
    ], "ops": [
        op("ai_mode_range", [(0x345AB, 0x345B9)], first=0x18, last=0x1B, mode=7,
           when={"state_eq": [0x10, 0]}),
        op("dialogue", [(0x345B9, 0x345E0)], text=3, when={"state_eq": [0x10, 0]}),
        op("state_set", [(0x345E0, 0x345E9)], index=0x10, value=1,
           when={"state_eq": [0x10, 0]}),
    ]},
    # 11 是第四章（map 3）第 4 回合的回合事件：登場 group 2 之後一段對白。
    {"id": 11, "handler": 0x34565, "ops": [
        op("spawn_group", [(0x3456F, 0x34579)], group=2, gate=0),
        op("dialogue", [(0x34579, 0x34594), (0x3452F, 0x3453D)], text=2),
    ]},
    # 第十五章三個回合事件；READY與原始跳表／指令見58及
    # fd2_ch15_turn_events_20261002.json。+0x35仍保留raw欄位名稱。
    {"id": 13, "handler": 0x34E90, "ops": [
        op("dialogue", [(0x34E9B, 0x34EC2)], text=6),
        *[op("record_bytes", [(0x34EC2, 0x34EE4)], unit=unit,
             writes=[[0x35, 0, 1]], record_loop=(0x40, 0x49, 0x34EC9, 0x34EDF))
          for unit in range(0x40, 0x4A)],
        op("ai_mode_range", [(0x34EE4, 0x34EF2)], first=0x40, last=0x49, mode=3),
        op("ai_mode_range", [(0x34EF2, 0x34F00)], first=0x23, last=0x31, mode=0),
    ]},
    {"id": 18, "handler": 0x34F02, "ops": [
        op("dialogue", [(0x34F0C, 0x34F33)], text=8),
        op("ai_mode_range", [(0x34F33, 0x34F41)], first=0x10, last=0x22, mode=0),
    ]},
    {"id": 38, "handler": 0x34F42, "ops": [
        op("spawn_group", [(0x34F4C, 0x34F56)], group=1, gate=0),
        op("dialogue", [(0x34F56, 0x34F74), (0x34C0F, 0x34C1D)], text=0xA),
    ]},
    # 14..17 是第五章（map 4）的回合事件（turn_events.json：第 3／4／7／8 回合），
    # 不是死亡效果；同一張全域事件表，同一套轉寫與核對。
    {"id": 14, "handler": 0x345EA, "ops": [
        op("ai_mode_range", [(0x345F4, 0x34602)], first=0x25, last=0x28, mode=0),
        op("ai_mode_range", [(0x34602, 0x34610)], first=0xD, last=0x18, mode=0),
        op("dialogue", [(0x34610, 0x3462E), (0x3452F, 0x3453D)], text=3),
    ]},
    {"id": 15, "handler": 0x3462E, "ops": [
        op("range_zero", [(0x34638, 0x34642)]),
        op("spawn_group", [(0x34642, 0x3465A)], group=2, gate=1),
        op("pan", [(0x3465A, 0x34666)], x=0xE, y=0),
        op("acting", [(0x34666, 0x34670)], resource=0x17),
        op("reset_pose", [(0x34670, 0x34675)]),
        op("ai_mode_range", [(0x34675, 0x34683)], first=7, last=0xC, mode=0),
        op("ai_mode_range", [(0x34683, 0x34691)], first=0x21, last=0x23, mode=0),
        op("dialogue", [(0x34691, 0x34696), (0x34516, 0x3453D)], text=4),
    ]},
    {"id": 16, "handler": 0x34696, "ops": [
        op("spawn_group", [(0x346A0, 0x346AA)], group=3, gate=0),
        op("dialogue", [(0x346AA, 0x346C8), (0x3452F, 0x3453D)], text=5),
    ]},
    {"id": 17, "handler": 0x346C8, "ops": [
        op("ai_mode_range", [(0x346D2, 0x346E0)], first=0x30, last=0x33, mode=7),
        op("dialogue", [(0x346E0, 0x34707)], text=6),
        op("acting", [(0x34707, 0x34711)], resource=0x18),
        op("dialogue", [(0x34711, 0x34716), (0x343FA, 0x34421)], text=7),
    ]},
    {"id": 19, "handler": 0x34716, "guards": [
        op("guard_any_active", [(0x34724, 0x34728), (0x3475D, 0x34786)], first=7, last=0x24),
    ], "ops": [
        op("ai_mode_range", [(0x34728, 0x34736)], first=7, last=0x24, mode=7),
        op("dialogue", [(0x34736, 0x3475D)], text=8),
        op("dialogue", [(0x34786, 0x347AC)], text=0xB, style_register=True,
           when={"any_active": [7, 0x24]}),
    ]},
    # 20–22 是第六章（map 5）第 5／10／15 回合的回合事件（selector 2，玩家輸入前）。
    # 21／22 先查記錄 8（0x3453e，+5 bit0）：那一筆不在場就整個處理器跳過。
    # 第三章 T3 鐵諾在場才觸發的援軍；原始指令與 READY 見
    # docs/data/ida/fd2_turn_events_ch01_ch03_20261209.json。
    {"id": 9, "handler": 0x344C2, "guards": [
        op("guard_active", [(0x344CC, 0x344DA)], unit=6),
    ], "ops": [
        op("spawn_group", [(0x344DA, 0x344E4)], group=2, gate=0, when={"any_active": [6, 6]}),
        op("pan", [(0x344E4, 0x344F0)], x=3, y=0, when={"any_active": [6, 6]}),
        op("delay", [(0x344F0, 0x344FD)], ms=800, when={"any_active": [6, 6]}),
        op("pan", [(0x344FD, 0x34509)], x=3, y=0x11, when={"any_active": [6, 6]}),
        op("delay", [(0x34509, 0x34516)], ms=200, when={"any_active": [6, 6]}),
        op("dialogue", [(0x34516, 0x3453D)], text=4, when={"any_active": [6, 6]}),
    ]},
    {"id": 20, "handler": 0x347B1, "ops": [
        op("dialogue", [(0x347BB, 0x347D9), (0x3452F, 0x3453D)], text=1),
    ]},
    {"id": 21, "handler": 0x347D9, "guards": [
        op("guard_active", [(0x347E3, 0x347F1)], unit=8),
    ], "ops": [
        op("dialogue", [(0x347F1, 0x34818)], text=2, when={"any_active": [8, 8]}),
    ]},
    {"id": 22, "handler": 0x34819, "guards": [
        op("guard_active", [(0x34823, 0x34835)], unit=8),
    ], "ops": [
        op("spawn_group", [(0x34835, 0x3483F)], group=1, gate=0, when={"any_active": [8, 8]}),
        op("dialogue", [(0x34906, 0x34924), (0x34C0F, 0x34C1D)], text=3,
           when={"any_active": [8, 8]}),
    ]},
    # 25 是第七章（map 6）第 10 回合的回合事件：state16（格子事件 26 由我方單位向左踏入
    # 六格之一時寫 1）成立才登場 group 2、鏡頭到 (16,10)、演出 30、對白 text 2，最後寫 state17。
    {"id": 25, "handler": 0x34924, "guards": [
        op("guard_state", [(0x3492E, 0x3493C)], index=0x10, equals=1),
    ], "ops": [
        op("spawn_group", [(0x3493C, 0x34954)], group=2, gate=1, when={"state_eq": [0x10, 1]}),
        op("pan", [(0x34954, 0x34960)], x=0x10, y=0xA, when={"state_eq": [0x10, 1]}),
        op("acting", [(0x34960, 0x3496A)], resource=0x1E, when={"state_eq": [0x10, 1]}),
        op("dialogue", [(0x3496A, 0x34991)], text=2, when={"state_eq": [0x10, 1]}),
        op("state_set", [(0x34991, 0x3499A)], index=0x11, value=1, when={"state_eq": [0x10, 1]}),
    ]},
    {"id": 23, "handler": 0x34844, "guards": [
        op("guard_round", [(0x34883, 0x34890)], below=0xF),
    ], "ops": [
        op("ai_mode_range", [(0x3484E, 0x3485C)], first=8, last=0x1C, mode=0),
        op("dialogue", [(0x3485C, 0x34883)], text=4),
        op("spawn_group", [(0x34890, 0x3489A)], group=2, gate=0, when={"round_lt": 0xF}),
        op("pan", [(0x3489A, 0x348A6)], x=5, y=0x11, when={"round_lt": 0xF}),
        op("acting", [(0x348A6, 0x348B0)], resource=0x19, when={"round_lt": 0xF}),
        op("dialogue", [(0x348B0, 0x348D7)], text=5, when={"round_lt": 0xF}),
        op("pan", [(0x348D7, 0x348E3)], x=5, y=0x11, when={"round_lt": 0xF}),
        op("acting", [(0x348E3, 0x348ED)], resource=0x1A, when={"round_lt": 0xF}),
        op("mark_inactive", [(0x348ED, 0x348F7)], unit=0x21, when={"round_lt": 0xF}),
        op("range_one", [(0x35C18, 0x35C22)], when={"round_lt": 0xF}),
    ]},
    {"id": 24, "handler": 0x348FC, "ops": [
        op("dialogue", [(0x34906, 0x3491F), (0x34C0F, 0x34C1D)], text=3),
    ]},
    # 27 是第八章（map 7）第 2～7 回合的回合事件：鏡頭到 (8,2)、delay(100)、以回合計數
    # [0x53BEF] 當 group 呼叫 0x10B4E、delay(100)（尾端跳到共用的 0x353D1）。
    {"id": 27, "handler": 0x349D9, "ops": [
        op("pan", [(0x349E3, 0x349EF)], x=8, y=2),
        op("delay", [(0x349EF, 0x349F9)], ms=0x64),
        op("spawn_group", [(0x349F9, 0x34A07)], group_from="round", gate=0),
        op("delay", [(0x34A07, 0x34A0E), (0x353D1, 0x353D9)], ms=0x64),
    ]},
    # 28 是第八章第 15 回合的回合事件，本體就是死亡程式 29 呼叫的那段迴圈。
    {"id": 28, "handler": 0x34A0E, "ops": [
        op("ai_byte_and_range", [(0x34A19, 0x34A3A)], first=0xA, last=0x1B, mask=0x80, inline=True),
    ]},
    # 31 是第九章（map 8）由事件 30 啟用的控制列事件（slot 0／1：Boss 倒下的回合＋1、＋2）：
    # 以戰場狀態 16 當 group 登場（事件 30 寫 2，所以兩次分別是 group 2、3）並把狀態 16 加一，
    # 鏡頭依序走 (0,0)→(12,0)→(12,11)→(0,11)，每步 delay(200)。state_inc 的讀表夾在 pan 的
    # 兩個 push 之前、inc 夾在 push 與 call 之間，兩個動作都跨兩段範圍。
    {"id": 31, "handler": 0x34B5D, "ops": [
        op("spawn_group", [(0x34B67, 0x34B79)], group_from="state", index=0x10, gate=0),
        op("state_inc", [(0x34B79, 0x34B7E), (0x34B82, 0x34B85)], index=0x10, value=1),
        op("pan", [(0x34B7E, 0x34B82), (0x34B85, 0x34B8D)], x=0, y=0),
        op("delay", [(0x34B8D, 0x34B9A)], ms=0xC8),
        op("pan", [(0x34B9A, 0x34BA6)], x=0xC, y=0),
        op("delay", [(0x34BA6, 0x34BB3)], ms=0xC8),
        op("pan", [(0x34BB3, 0x34BBF)], x=0xC, y=0xB),
        op("delay", [(0x34BBF, 0x34BCC)], ms=0xC8),
        op("pan", [(0x34BCC, 0x34BD8)], x=0, y=0xB),
        op("delay", [(0x34BD8, 0x34BDD), (0x353D1, 0x353D9)], ms=0xC8),
    ]},
    {"id": 29, "handler": 0x34A3C, "ops": [
        op("dialogue", [(0x34A46, 0x34A6D)], text=2),
        op("ai_byte_and_range", [(0x34A6D, 0x34A79), (0x34A19, 0x34A3A)],
           first=0xA, last=0x1B, mask=0x80),
    ]},
    {"id": 30, "handler": 0x34A7A, "ops": [
        op("ai_byte_set_range", [(0x34A85, 0x34AA7)], first=0xC, last=0x21, value=0),
        op("control_turn", [(0x34AA7, 0x34AB7)], slot=0, delta=1),
        op("control_turn", [(0x34AB7, 0x34AC8)], slot=1, delta=2),
        op("record_bytes", [(0x34AC8, 0x34AF0)], unit=11, writes=[
            [5, 0, 1], [6, 1, 1], [7, 6, 1], [8, 6, 1], [0x31, 0xFF, 1], [0x34, 0x80, 1],
            [0x40, 1, 2]]),
        op("dialogue", [(0x34AF0, 0x34B17)], text=2),
        op("spawn_group", [(0x34B17, 0x34B21)], group=1, gate=0),
        op("dialogue", [(0x34B21, 0x34B48)], text=3),
        op("exp_cancel", [(0x34B48, 0x34B52)]),
        op("state_set", [(0x34B52, 0x34B5B)], index=0x10, value=2),
    ]},
    # 32／33 是第十章（map 9）控制列第 5／20 回合的回合事件。32 的主體與事件 5 共用
    # `0x34BEC..0x34C1D`（登場 group 1、text 1）；33 是 text 2 後把記錄 12、13 的 +0x34 寫 0。
    {"id": 32, "handler": 0x34BE2, "ops": [
        op("spawn_group", [(0x34BEC, 0x34BF6)], group=1, gate=0),
        op("dialogue", [(0x34BF6, 0x34C1D)], text=1),
    ]},
    {"id": 33, "handler": 0x34C1E, "ops": [
        op("dialogue", [(0x34C28, 0x34C4F)], text=2),
        op("record_bytes", [(0x34C4F, 0x34C5D)], unit=12, writes=[[0x34, 0, 1]]),
        op("record_bytes", [(0x34C5D, 0x34C6B)], unit=13, writes=[[0x34, 0, 1]]),
    ]},
    {"id": 34, "handler": 0x34C6C, "ops": [
        op("dialogue", [(0x34906, 0x3491F), (0x34C0F, 0x34C1D)], text=3),
    ]},
    # 35 是第十二章回合事件；0x34CAE 尾跳已閉合的姿態重設 helper。
    {"id": 35, "handler": 0x34C76, "terminal_jumps": {0x34CAE: 0x134E4}, "ops": [
        op("pan", [(0x34C80, 0x34C8C)], x=12, y=5),
        op("spawn_group", [(0x34C8C, 0x34CA4)], group=2, gate=1),
        op("acting", [(0x34CA4, 0x34CAE)], resource=42),
        op("reset_pose", [(0x34CAE, 0x34CB3)], tail=True),
    ]},
    {"id": 36, "handler": 0x34CB3, "ops": [
        op("record_bytes", [(0x34CBD, 0x34CCB)], unit=14, writes=[[0x34, 0x83, 1]]),
    ]},
    {"id": 37, "handler": 0x34CCC, "ops": [
        op("dialogue", [(0x34CD6, 0x34CFD)], text=1),
        op("pan", [(0x34CFD, 0x34D09)], x=0xF, y=0x22),
        op("spawn_group", [(0x34D09, 0x34D21)], group=3, gate=1),
        op("acting", [(0x34D21, 0x34D2B)], resource=0x2B),
        op("reset_pose", [(0x34D2B, 0x34D30)]),
        op("pan", [(0x34D30, 0x34D3C)], x=0, y=0x1A),
        op("spawn_group", [(0x34D3C, 0x34D54)], group=4, gate=1),
        op("acting", [(0x34D54, 0x34D5E)], resource=0x2C),
        op("reset_pose", [(0x34D5E, 0x34D63)]),
        op("range_one", [(0x35C18, 0x35C22)]),
    ]},
    {"id": 39, "handler": 0x34F74, "ops": [
        op("reward", [(0x34F83, 0x34F8D), (0x34F8D, 0x34F9E)], rodata=0x52742),
        op("dialogue", [(0x34F9E, 0x34FC5)], text=0xB),
    ]},
    # 第十七章T4 event40；RE／READY見fd2_turn_event40_20261006.json。
    {"id": 40, "handler": 0x34FCB, "ops": [
        op("spawn_group", [(0x34FD5, 0x34FDF)], group=2, gate=0),
        op("pan", [(0x34FDF, 0x34FEB)], x=17, y=37),
        op("dialogue", [(0x34BF6, 0x34C1D)], text=1),
    ]},
    {"id": 41, "handler": 0x34FF0, "ops": [
        op("dialogue", [(0x35009, 0x35030)], text=3),
        op("reward", [(0x34FFF, 0x35009), (0x35030, 0x35041)], rodata=0x52745),
        op("dialogue", [(0x35041, 0x3505A), (0x34FB7, 0x34FC5)], text=4),
    ]},
    # 第十八章 turn8 raw camp0；完整handler與共享對白尾段的READY證據：
    # docs/data/ida/fd2_ch18_event42_20261002.json。
    {"id": 42, "handler": 0x3505F, "ops": [
        op("spawn_group", [(0x35069, 0x35073)], group=1, gate=0),
        op("dialogue", [(0x35073, 0x35091), (0x34C0F, 0x34C1D)], text=6),
    ]},
    # 第十八章 turn3 raw camp0；完整19bytes與共用模式尾段的READY證據：
    # docs/data/ida/fd2_ch18_event43_20261002.json。jmp跳過對白。
    {"id": 43, "handler": 0x35091, "ops": [
        op("ai_mode_range", [(0x3509B, 0x350A4), (0x34F37, 0x34F41)],
           first=0x10, last=0x10, mode=3),
    ]},
    # 第十九章raw camp2模式事件；完整IDA與READY見
    # fd2_ch19_modes_and_selection_pack_20261003.json，沿用3419C共享尾段。
    {"id": 44, "handler": 0x350A4, "ops": [
        op("ai_mode_range", [(0x350AE, 0x350B9), (0x34F39, 0x34F41)],
           first=0x1D, last=0x3B, mode=3),
    ]},
    {"id": 45, "handler": 0x350B9, "ops": [
        op("ai_mode_range", [(0x350C3, 0x350CC), (0x34F37, 0x34F41)],
           first=0x10, last=0x1F, mode=3),
    ]},
    # 第十九章T6；350CC的完整IDA契約與READY規格見
    # docs/data/ida/fd2_ch19_turn_event46_20261003.json。
    {"id": 46, "handler": 0x350CC, "ops": [
        op("spawn_group", [(0x350D6, 0x350E0)], group=1, gate=0),
        op("dialogue", [(0x350E0, 0x35107)], text=1),
        op("join_party", [(0x35107, 0x35111)], char_id=27),
    ]},
    # 第二十一章 T2／4／6／8 援軍與四角鏡頭，第 2 回合多一句對白；T3 改兩段 AI 模式。
    # 第二十二章 T3／7 援軍與兩次鏡頭，第 3 回合多一句對白。READY 與原始指令：
    # docs/data/ida/fd2_turn_events47_49_20261208.json。
    {"id": 47, "handler": 0x35112, "guards": [
        op("guard_round_eq", [(0x35195, 0x3519E)], equals=2),
    ], "ops": [
        op("spawn_group", [(0x3511C, 0x35133)], group_from="round_half", gate=0),
        op("tick_wait", [(0x35133, 0x3513D)], ticks=1),
        op("pan", [(0x3513D, 0x35149)], x=0, y=0),
        op("tick_wait", [(0x35149, 0x35153)], ticks=8),
        op("pan", [(0x35153, 0x3515F)], x=0x1C, y=0),
        op("tick_wait", [(0x3515F, 0x35169)], ticks=8),
        op("pan", [(0x35169, 0x35175)], x=0x1C, y=0x20),
        op("tick_wait", [(0x35175, 0x3517F)], ticks=8),
        op("pan", [(0x3517F, 0x3518B)], x=0, y=0x20),
        op("tick_wait", [(0x3518B, 0x35195)], ticks=8),
        op("dialogue", [(0x3519E, 0x351C5)], text=3, when={"round_eq": 2}),
    ]},
    {"id": 48, "handler": 0x351C6, "ops": [
        op("ai_mode_range", [(0x351D0, 0x351DE)], first=0x23, last=0x2A, mode=3),
        op("ai_mode_range", [(0x351DE, 0x351E9), (0x34F39, 0x34F41)], first=0x43, last=0x4A, mode=3),
    ]},
    {"id": 49, "handler": 0x351E9, "guards": [
        op("guard_round_eq", [(0x35236, 0x35243)], equals=3),
    ], "ops": [
        op("spawn_group", [(0x351F3, 0x3520A)], group_from="round_half", gate=0),
        op("pan", [(0x3520A, 0x35216)], x=0x20, y=0x23),
        op("tick_wait", [(0x35216, 0x35220)], ticks=8),
        op("pan", [(0x35220, 0x3522C)], x=0, y=0x23),
        op("tick_wait", [(0x3522C, 0x35236)], ticks=8),
        op("dialogue", [(0x35243, 0x35261), (0x35A20, 0x35A2E)], text=1, when={"round_eq": 3}),
    ]},
    # 第二十二章T5完整順序；READY及IDA原始位址見58與
    # docs/data/ida/fd2_ch22_turn_event50_20261003.json。
    {"id": 50, "handler": 0x35261, "ops": [
        op("spawn_group", [(0x3526B, 0x35275)], group=2, gate=0),
        op("pan", [(0x35275, 0x35281)], x=16, y=42),
        op("tick_wait", [(0x35281, 0x3528B)], ticks=8),
        op("join_party", [(0x3528B, 0x35295)], char_id=20),
        op("dialogue", [(0x347F1, 0x34818)], text=2),
    ]},
    {"id": 51, "handler": 0x3529A, "ops": [
        op("reward", [(0x352A9, 0x352C4)], rodata=0x52748),
        op("dialogue", [(0x352C4, 0x352DD), (0x34FB7, 0x34FC5)], text=3),
    ]},
    # 第23章raw camp0；完整IDA與空群組consumer見fd2_ch23_event52_20261003.json。
    {"id": 52, "handler": 0x352E2, "ops": [
        op("staging", [(0x352EC, 0x35305)], x=2, y=11, group_from="round",
           group_subtract=14, group_scale=2, group_mask=255, group_addend=0),
        op("staging", [(0x35305, 0x35320)], x=26, y=11, group_from="round",
           group_subtract=14, group_scale=2, group_mask=255, group_addend=1),
    ]},
    {"id": 53, "handler": 0x35321, "ops": [
        op("dialogue", [(0x3532B, 0x35352)], text=5),
        op("clear_hp_from", [(0x35352, 0x3535C)], first=0x12),
    ]},
    # 第24章event54的完整四角鏡頭；353CC..353DA共用尾段由sub_35822持有。
    # READY與IDA／原始bytes主證據：docs/data/ida/fd2_turn_event54_20261015.json。
    {"id": 54, "handler": 0x3535D, "ops": [
        op("spawn_group", [(0x35367, 0x35375)], group_from="round", gate=0),
        op("pan", [(0x35375, 0x35381)], x=0, y=4),
        op("delay", [(0x35381, 0x3538E)], ms=400),
        op("pan", [(0x3538E, 0x3539A)], x=0, y=22),
        op("delay", [(0x3539A, 0x353A7)], ms=400),
        op("pan", [(0x353A7, 0x353B3)], x=26, y=24),
        op("delay", [(0x353B3, 0x353C0)], ms=400),
        op("pan", [(0x353C0, 0x353CC)], x=26, y=2),
        op("delay", [(0x353CC, 0x353D9)], ms=400),
    ]},
    # 第25章T6援軍；READY與完整86-byte來源見fd2_turn_event56_20261015.json。
    # 0x1366A播放ACTING74，0x354D8尾跳已閉合的姿態重設helper。
    {"id": 56, "handler": 0x35487, "terminal_jumps": {0x354D8: 0x134E4}, "ops": [
        op("pan", [(0x35491, 0x3549D)], x=6, y=40),
        op("spawn_group", [(0x3549D, 0x354A7)], group=1, gate=0),
        op("acting", [(0x354A7, 0x354B1)], resource=74),
        op("dialogue", [(0x354B1, 0x354D8)], text=5),
        op("reset_pose", [(0x354D8, 0x354DD)], tail=True),
    ]},
    # 第26章九波援軍；READY與共享尾段見fd2_turn_event57_20261016.json。
    {"id": 57, "handler": 0x354DD, "ops": [
        op("spawn_group", [(0x354E7, 0x354F5)], group_from="round", gate=0),
        op("pan", [(0x354F5, 0x354FE), (0x353C4, 0x353CC)], x=9, y=0),
        op("delay", [(0x353CC, 0x353D9)], ms=400),
    ]},
    {"id": 64, "handler": 0x358EA, "guards": [
        op("guard_state", [(0x358F4, 0x35902)], index=0x10, equals=1),
        op("guard_state", [(0x3595D, 0x35962)], index=0x10, equals=2, reuse_register=True),
    ], "ops": [
        op("dialogue", [(0x35902, 0x35927)], text=1, text_register=True, style_register=True,
           when={"state_eq": [0x10, 1]}),
        op("staging", [(0x35927, 0x35935)], x=9, y=0x2C, group=3, when={"state_eq": [0x10, 1]}),
        op("staging", [(0x35935, 0x35943)], x=0, y=9, group=4, when={"state_eq": [0x10, 1]}),
        op("staging", [(0x35943, 0x35951)], x=0x11, y=9, group=5, when={"state_eq": [0x10, 1]}),
        op("range_one", [(0x35951, 0x3595B)], when={"state_eq": [0x10, 1]}),
        op("dialogue", [(0x35962, 0x35988)], text=2, text_register=True,
           when={"state_eq": [0x10, 2]}),
        op("clear_hp_from", [(0x35988, 0x35992)], first=0x10, when={"state_eq": [0x10, 2]}),
        op("state_inc", [(0x35992, 0x3599A)], index=0x10),
    ]},
    # 第28章休眠增援，READY與共享35A20尾端見fd2_ch28_flow_20261016.json。
    {"id": 66, "handler": 0x359C8, "ops": [
        op("dialogue", [(0x359D2, 0x359F9)], text=3),
        op("staging", [(0x359F9, 0x35A07)], x=17, y=18, group=1),
        op("dialogue", [(0x35A07, 0x35A2E)], text=6),
    ]},
    {"id": 67, "handler": 0x35A2F, "ops": [
        op("control_turn", [(0x35A39, 0x35A47)], slot=1, delta=0),
    ]},
    {"id": 68, "handler": 0x35A48, "ops": [
        op("dialogue", [(0x35A52, 0x35A79)], text=4),
        op("staging", [(0x35A79, 0x35A87)], x=14, y=7, group=2),
        op("dialogue", [(0x35A87, 0x35AAE)], text=6),
        op("state_set", [(0x35AAE, 0x35AB7)], index=18, value=1),
    ]},
    {"id": 70, "handler": 0x35B05, "ops": [
        op("ai_mode_range", [(0x35B0F, 0x35B1D)], first=41, last=45, mode=0),
        op("dialogue", [(0x35B1D, 0x35B44)], text=5),
        op("staging", [(0x35B44, 0x35B52)], x=8, y=7, group=3),
        op("staging", [(0x35B52, 0x35B60)], x=4, y=7, group=4),
        op("staging", [(0x35B60, 0x35B66), (0x359FF, 0x35A07)], x=0, y=7, group=5),
        op("dialogue", [(0x35A07, 0x35A2E)], text=6),
    ]},
    {"id": 71, "handler": 0x35B6B, "guards": [
        op("guard_state", [(0x35B75, 0x35B80)], index=0x13, not_equals=0),
    ], "ops": [
        op("dialogue", [(0x35B80, 0x35BA7)], text=2, when={"state_ne": [0x13, 0]}),
        op("clear_hp_from", [(0x35BA7, 0x35BB1)], first=0x14, when={"state_ne": [0x13, 0]}),
        op("state_inc", [(0x35BB1, 0x35BB9)], index=0x13),
    ]},
    {"id": 72, "handler": 0x35BF2, "ops": [
        op("staging", [(0x35BFC, 0x35C0A)], x=4, y=0x23, group=2),
        op("staging", [(0x35C0A, 0x35C18)], x=0xE, y=0x23, group=3),
        op("range_one", [(0x35C18, 0x35C22)]),
    ]},
    {"id": 73, "handler": 0x35C23, "ops": [
        op("state_set", [(0x35AAE, 0x35AB7)], index=0x12, value=1),
    ]},
    {"id": 77, "handler": 0x35EBE, "ops": [
        op("state_set", [(0x35EC8, 0x35ED1)], index=0x13, value=1),
    ]},
    {"id": 78, "handler": 0x35ED2, "ops": [
        op("state_set", [(0x35EDC, 0x35EE5)], index=0x14, value=1),
    ]},
    {"id": 81, "handler": 0x35F6F, "ops": [
        op("state_inc", [(0x35F79, 0x35F81)], index=0x10),
        op("control_turn", [(0x35F81, 0x35F91)], slot=0, delta=1),
    ]},
    {"id": 83, "handler": 0x36088, "ops": [
        op("dialogue", [(0x36092, 0x360B9)], text=8),
        op("clear_hp_from", [(0x360B9, 0x360BB), (0x35354, 0x3535C)], first=0x14),
    ]},
]

# 0x1AA1D 的兩個分派點：型態 2 先 delay(200) 再查表，型態 3 直接顯示文字庫第 N 句。
DISPATCH = {
    "event": {"ranges": [(0x1AC05, 0x1AC24)], "delay_ms": 200},
    "text": {"ranges": [(0x1AC26, 0x1AC51)]},
}


# ---- 反組譯 ----
class Image:
    def __init__(self, exe: Path):
        self.raw = exe.read_bytes()
        self.meta = parse_le(self.raw)
        self.code, self.base = load_code(self.raw, self.meta)
        self.fixups = build_fixups(self.raw, self.meta)
        self.cs = Cs(CS_ARCH_X86, CS_MODE_32)

    def insns(self, start, end):
        out = []
        off = start - self.base
        for insn in self.cs.disasm(self.code[off:off + (end - start)], start):
            if insn.address >= end:
                break
            target = next((self.fixups[a] for a in range(insn.address, insn.address + insn.size)
                           if a in self.fixups), None)
            out.append((insn.address, insn.mnemonic, insn.op_str, target, insn.size))
        if not out or out[-1][0] + out[-1][4] != end:
            raise SystemExit(f"範圍 {H(start)}..{H(end)} 沒有落在指令邊界上")
        return out

    def data(self, linear, length):
        obj = next(o for o in self.meta["objs"]
                   if o["base"] <= linear and linear + length <= o["base"] + o["vsize"])
        foff = self.meta["data_off"] + (obj["first"] - 1) * self.meta["page_size"] + (linear - obj["base"])
        return self.raw[foff:foff + length]

    def event_table(self):
        raw = self.data(EVENT_TABLE, EVENT_COUNT * 4)
        # 表項是 code object 內的偏移；code object 的 base 就是 0x10000。
        return [struct.unpack_from("<I", raw, i * 4)[0] + self.base for i in range(EVENT_COUNT)]


def text(insn):
    return f"{insn[1]} {insn[2]}".strip()


def mem(insn, linear):
    return insn[3] == linear


def imm(value):
    return H(value) if value >= 10 else str(value)


def expect_seq(insns, patterns, where, include_jumps=False):
    """逐條比對：pattern 是字串（完全相等）或 (字串, 全域位址) 或 callable。"""
    body = [i for i in insns if include_jumps or i[1] != "jmp"]
    if len(body) != len(patterns):
        raise SystemExit(f"{where}：指令數 {len(body)}，樣式 {len(patterns)}\n" +
                         "\n".join(text(i) for i in body))
    for insn, pattern in zip(body, patterns):
        if isinstance(pattern, tuple):
            want, linear = pattern
            ok = text(insn) == want and mem(insn, linear)
        elif callable(pattern):
            ok = pattern(insn)
        else:
            ok = text(insn) == pattern
        if not ok:
            raise SystemExit(f"{where}：{H(insn[0])} 是「{text(insn)}」，不符 {pattern!r}")


def dialogue_patterns(o):
    style = (lambda i: text(i) in ("push 1", "push eax")) if o.get("style_register") else "push 1"
    text_push = "push eax" if o.get("text_register") else f"push {imm(o['text'])}"
    return [style, "push 0x13", "push 0x4a", "push 0x4c", "push 0xcd", "push 0x140",
            "push 0xa0000", text_push, ("push dword ptr [0x3a79]", TEXT_BANK),
            "call 0x15f84", "add esp, 0x24"]


def check_op(image, event_id, o):
    where = f"事件 {event_id} {o['op']}"
    insns = [i for start, end in o["ranges"] for i in image.insns(start, end)]
    kind = o["op"]
    if kind == "dialogue":
        expect_seq(insns, dialogue_patterns(o), where)
    elif kind == "ai_mode_range":
        mode_push = f"push {imm(o['mode'])}"
        if "mode_from_zero_guard" in o:
            start, end, return_address = o["mode_from_zero_guard"]
            pair = o.get("when", {}).get("state_eq")
            if o["mode"] != 0 or not pair or pair[1] != 0 or end != o["ranges"][0][0]:
                raise SystemExit(f"{where}：暫存器mode缺少相鄰的零值guard")
            expect_seq(image.insns(start, end), [
                ("mov eax, dword ptr [0x3ad5]", STATE),
                f"movzx eax, byte ptr [eax + {imm(pair[0])}]",
                "test eax, eax", f"jne {H(return_address)}"], where + " mode來源")
            mode_push = "push eax"
        expect_seq(insns, [mode_push, f"push {imm(o['last'])}",
                           f"push {imm(o['first'])}", "call 0x3419c", "add esp, 0xc"], where)
    elif kind == "staging":
        if o.get("group_from") == "round":
            if (o["group_scale"], o["group_mask"], o["group_addend"]) not in ((2, 255, 0), (2, 255, 1)):
                raise SystemExit(f"{where}：未證實的round staging算式")
            body = [("mov al, byte ptr [0x3bef]", ROUND), f"sub al, {imm(o['group_subtract'])}", "add al, al"]
            if o["group_addend"]:
                body.append("inc al")
            expect_seq(insns, [*body, "movzx eax, al", "push eax", f"push {imm(o['y'])}",
                               f"push {imm(o['x'])}", "call 0x35822", "add esp, 0xc"], where)
        else:
            expect_seq(insns, [f"push {imm(o['group'])}", f"push {imm(o['y'])}",
                           f"push {imm(o['x'])}", "call 0x35822", "add esp, 0xc"], where)
    elif kind == "pan":
        expect_seq(insns, [f"push {imm(o['y'])}", f"push {imm(o['x'])}",
                           "call 0x135dd", "add esp, 8"], where)
    elif kind == "acting":
        expect_seq(insns, [f"push {imm(o['resource'])}", "call 0x1366a", "add esp, 4"], where)
    elif kind == "delay":
        expect_seq(insns, [f"push {imm(o['ms'])}", "call 0x375b2", "add esp, 4"], where)
    elif kind == "tick_wait":
        expect_seq(insns, [f"push {imm(o['ticks'])}", "call 0x17aa9", "add esp, 4"], where)
    elif kind == "spawn_group":
        if o.get("group_from") == "round":
            # group 取自回合計數；由回合事件列觸發時就是該列的回合。
            body = [("push dword ptr [0x3bef]", ROUND), "call 0x10b4e", "add esp, 4"]
        elif o.get("group_from") == "round_half":
            # 0x3511C／0x351F3：回合計數有號向零截斷除以 2。
            body = [("mov eax, dword ptr [0x3bef]", ROUND), "mov edx, eax", "sar edx, 0x1f",
                    "sub eax, edx", "sar eax, 1", "push eax", "call 0x10b4e", "add esp, 4"]
        elif o.get("group_from") == "state":
            # group 取自戰場狀態表；登場時才讀，所以劇本要在執行期讀同一格。
            body = [("mov eax, dword ptr [0x3ad5]", STATE), f"movzx eax, byte ptr [eax + {imm(o['index'])}]",
                    "push eax", "call 0x10b4e", "add esp, 4"]
        else:
            body = [f"push {imm(o['group'])}", "call 0x10b4e", "add esp, 4"]
        if o["gate"]:
            body = [("mov byte ptr [0x3afa], 1", GATE), *body, ("mov byte ptr [0x3afa], 0", GATE)]
        expect_seq(insns, body, where)
    elif kind == "join_party":
        expect_seq(insns, [f"push {imm(o['char_id'])}", "call 0x112a5", "add esp, 4"], where)
    elif kind == "reset_pose":
        expect_seq(insns, ["jmp 0x134e4" if o.get("tail") else "call 0x134e4"],
                   where, include_jumps=bool(o.get("tail")))
    elif kind == "redraw":
        # 0x11CAC(1)：重畫地圖（#41 已閉合的重繪入口）。
        expect_seq(insns, ["push 1", "call 0x11cac", "add esp, 4"], where)
    elif kind == "kbd_flush":
        # 0x4E031 只清鍵盤緩衝（58 的 #41 段）；重製端沒有對應狀態。
        expect_seq(insns, ["call 0x4e031"], where)
    elif kind == "spawn_intro":
        # 0x32999(group)：帶登場演出的增援；第一章事件 1／2 的劇本把它與其後的
        # 0x4E031、0x11CAC(1)、0x1366A(r) 合成一個 spawn_group_with_intro。
        expect_seq(insns, [f"push {imm(o['group'])}", "call 0x32999", "add esp, 4"], where)
    elif kind == "range_one":
        expect_seq(insns, [("mov dword ptr [0x1a83], 1", RANGE)], where)
    elif kind == "range_zero":
        expect_seq(insns, [("mov dword ptr [0x1a83], 0", RANGE)], where)
    elif kind == "mark_inactive":
        expect_seq(insns, [f"push {imm(o['unit'])}", "call 0x32975", "add esp, 4"], where)
    elif kind == "clear_hp_from":
        expect_seq(insns, [f"push {imm(o['first'])}", "call 0x35bba", "add esp, 4"], where)
    elif kind == "exp_cancel":
        expect_seq(insns, [("mov dword ptr [0x3ec8], 0", EXP)], where)
    elif kind in ("state_set", "state_inc"):
        store = (f"mov byte ptr [eax + {imm(o['index'])}], {imm(o['value'])}" if kind == "state_set"
                 else f"inc byte ptr [eax + {imm(o['index'])}]")
        expect_seq(insns, [("mov eax, dword ptr [0x3ad5]", STATE), store], where)
    elif kind == "control_turn":
        offset = 3 + 3 * o["slot"]
        load_round = ("mov dl, byte ptr [0x3bef]", ROUND)
        load_row = ("mov eax, dword ptr [0x3a55]", CONTROL)
        store = f"mov byte ptr [eax + {offset}], dl"
        if o["delta"] == 0:
            expect_seq(insns, [load_row, load_round, store], where)
        elif o["delta"] == 1:
            expect_seq(insns, [load_round, "inc dl", load_row, store], where)
        else:
            expect_seq(insns, [load_round, f"add dl, {o['delta']}", load_row, store], where)
    elif kind == "record_bytes":
        if "record_loop" in o:
            first, last, body_address, check_address = o["record_loop"]
            if not first <= o["unit"] <= last or o["writes"] != [[0x35, 0, 1]]:
                raise SystemExit(f"{where}：展開記錄寫入不符已審查的迴圈")
            expect_seq(insns, [
                f"mov edx, {imm(first)}", f"jmp {H(check_address)}",
                "mov eax, edx", "shl eax, 2", "lea ebx, [edx + eax]", "shl ebx, 4",
                ("mov eax, dword ptr [0x3a45]", UNITS),
                "mov byte ptr [ebx + eax + 0x35], 0", "inc edx",
                f"cmp edx, {imm(last)}", f"jle {H(body_address)}"],
                where, include_jumps=True)
            return [H(start) for start, _ in o["ranges"]]
        body = [("mov eax, dword ptr [0x3a45]", UNITS), f"add eax, {H(o['unit'] * 0x50)}"]
        for offset, value, width in o["writes"]:
            size = "byte" if width == 1 else "word"
            body.append(f"mov {size} ptr [eax + {imm(offset)}], {imm(value)}")
        expect_seq(insns, body, where)
    elif kind == "ai_byte_set_range":
        expect_seq(insns, [
            f"mov edx, {imm(o['first'])}", "mov eax, edx", "shl eax, 2",
            "lea ebx, [edx + eax]", "shl ebx, 4", ("mov eax, dword ptr [0x3a45]", UNITS),
            f"mov byte ptr [ebx + eax + 0x34], {imm(o['value'])}", "inc edx",
            f"cmp edx, {imm(o['last'] + 1)}", lambda i: i[1] == "jl"], where)
    elif kind == "ai_byte_and_range":
        count = o["last"] - o["first"] + 1
        prefix = [] if o.get("inline") else ["push dword ptr [esp + 4]", "call 0x34a0e", "add esp, 4"]
        expect_seq(insns, [
            *prefix,
            "xor edx, edx", f"lea ebx, [edx + {imm(o['first'])}]", "mov eax, ebx", "shl eax, 2",
            "add ebx, eax", "shl ebx, 4", ("mov eax, dword ptr [0x3a45]", UNITS),
            f"and byte ptr [ebx + eax + 0x34], {H(o['mask'])}", "inc edx",
            f"cmp edx, {imm(count)}", lambda i: i[1] == "jl"], where)
    elif kind == "reward":
        expect_seq(insns, [
            "mov edi, esp", (f"mov esi, {H(o['rodata'] - 0x50000)}", o["rodata"]),
            "movsw word ptr es:[edi], word ptr [esi]", "movsb byte ptr es:[edi], byte ptr [esi]",
            "mov eax, esp", "push eax", "push 1", "push dword ptr [esp + 0x18]",
            "call 0x1aa1d", "add esp, 0xc"], where)
        raw = image.data(o["rodata"], 3)
        o["kind"], o["value"] = raw[0], raw[1] | (raw[2] << 8)
    elif kind == "guard_state":
        if "equals" in o:
            compare = ("test eax, eax" if o["equals"] == 0 else f"cmp eax, {imm(o['equals'])}")
            if o.get("reuse_register"):
                # 0x3595D：eax 仍是同一個處理器前面讀出的狀態值，不重讀。
                expect_seq(insns, [compare, lambda i: i[1] == "jne"], where)
            else:
                expect_seq(insns, [("mov eax, dword ptr [0x3ad5]", STATE),
                                   f"movzx eax, byte ptr [eax + {imm(o['index'])}]",
                                   compare, lambda i: i[1] == "jne"], where)
        else:
            expect_seq(insns, [("mov eax, dword ptr [0x3ad5]", STATE),
                               f"cmp byte ptr [eax + {imm(o['index'])}], {imm(o['not_equals'])}",
                               lambda i: i[1] == "je"], where)
    elif kind == "guard_round":
        expect_seq(insns, [(f"cmp dword ptr [0x3bef], {imm(o['below'])}", ROUND),
                           lambda i: i[1] == "jge"], where)
    elif kind == "guard_round_eq":
        expect_seq(insns, [(f"cmp dword ptr [0x3bef], {imm(o['equals'])}", ROUND),
                           lambda i: i[1] == "jne"], where)
    elif kind == "guard_active":
        expect_seq(insns, [f"push {imm(o['unit'])}", "call 0x3453e", "add esp, 4",
                           "test eax, eax", lambda i: i[1] == "jne"], where)
    elif kind == "guard_any_active":
        expect_seq(insns, [
            "mov byte ptr [esp], 0", f"mov ebx, {imm(o['first'])}", "inc ebx",
            f"cmp ebx, {imm(o['last'] + 1)}", lambda i: i[1] == "jge", "push ebx",
            "call 0x3453e", "add esp, 4", "test eax, eax", lambda i: i[1] == "jne",
            "mov byte ptr [esp], 1", "movzx eax, byte ptr [esp]", "cmp eax, 1",
            lambda i: i[1] == "jne"], where)
    else:
        raise SystemExit(f"{where}：未知的動作種類")
    return [H(start) for start, _ in o["ranges"]]


# ---- 覆蓋：沿控制流走一遍，每條非序言／收尾指令都要有人認領 ----
# 序言是 `push N; call 0x36cd7`（Watcom stack probe，doc59）；N 只在處理器入口
# 那一條算序言，其他位置的 push imm 都是參數，必須被動作認領。
FILLER = re.compile(
    r"^(call 0x36cd7|push (ebx|esi|edi|ebp)|pop (ebx|esi|edi|ebp)|"
    r"sub esp, (0x[0-9a-f]+|[0-9]+)|add esp, (0x[0-9a-f]+|[0-9]+)|ret|jmp 0x[0-9a-f]+)$")
PROBE = re.compile(r"^push (0x[0-9a-f]+|[0-9]+)$")


def reachable(image, entry, terminal_jumps=None):
    seen, todo, out = set(), [entry], {}
    while todo:
        addr = todo.pop()
        while addr not in seen:
            seen.add(addr)
            insn = _one(image, addr)
            out[addr] = insn
            mnemonic = insn[1]
            if mnemonic == "ret":
                break
            if mnemonic == "jmp":
                if (terminal_jumps or {}).get(addr) == int(insn[2], 16):
                    break
                addr = int(insn[2], 16)
                continue
            if mnemonic.startswith("j"):
                todo.append(int(insn[2], 16))
            addr += insn[4]
    return out


def _one(image, addr):
    off = addr - image.base
    insn = next(image.cs.disasm(image.code[off:off + 16], addr))
    target = next((image.fixups[a] for a in range(insn.address, insn.address + insn.size)
                   if a in image.fixups), None)
    return (insn.address, insn.mnemonic, insn.op_str, target, insn.size)


def check_coverage(image, event):
    claimed = set()
    for o in event.get("guards", []) + event["ops"]:
        for start, end in o["ranges"]:
            claimed.update(i[0] for i in image.insns(start, end))
    missing = []
    for addr, insn in sorted(reachable(image, event["handler"], event.get("terminal_jumps")).items()):
        if addr in claimed or FILLER.match(text(insn)):
            continue
        if addr == event["handler"] and PROBE.match(text(insn)):
            continue
        missing.append(f"{H(addr)} {text(insn)}")
    if missing:
        raise SystemExit(f"事件 {event['id']} 有指令沒有被轉寫：\n" + "\n".join(missing))


def battle_usage():
    """哪些戰場（map 0..29）的單位帶這個死亡效果。map31／32 是劇情地圖，不打仗。"""
    usage = {}
    for path in sorted((ROOT / "remake/assets/maps").glob("map*/map*_units.json")):
        asset = json.loads(path.read_text(encoding="utf-8"))
        if asset["map"] > 29:
            continue
        for index, unit in enumerate(asset["units"]):
            effect = unit.get("death_effect")
            if effect and effect["type"] == 2:
                usage.setdefault(effect["value"], []).append({"map": asset["map"], "unit": index})
    return usage


def main():
    assert Path("/.dockerenv").exists(), "只允許在 Docker 內執行"
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", type=Path, required=True)
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = ap.parse_args()

    raw = args.exe.read_bytes()
    reference = json.loads(REFERENCE.read_text(encoding="utf-8"))
    exe = next(f for f in reference["files"] if f["file"] == "FD2.EXE")
    if (len(raw), hashlib.md5(raw).hexdigest(), hashlib.sha256(raw).hexdigest()) != \
            (exe["size"], exe["md5"], exe["sha256"]):
        raise SystemExit("FD2.EXE 與 fd2-reference-files.json 不符")
    image = Image(args.exe)
    table = image.event_table()

    for name, spec in DISPATCH.items():
        insns = [i for s, e in spec["ranges"] for i in image.insns(s, e)]
        if name == "event":
            expect_seq(insns, ["cmp eax, 2", lambda i: i[1] == "jne", "push 0xc8", "call 0x375b2",
                               "add esp, 4", "mov eax, ebx", "push edi",
                               ("call dword ptr [eax*4 + 0x1b91]", EVENT_TABLE), "add esp, 4"],
                       "型態 2 分派")
        else:
            expect_seq(insns, ["cmp eax, 3", lambda i: i[1] == "jne", "push 1", "push 0x13",
                               "push 0x4a", "push 0x4c", "push 0xcd", "push 0x140", "push 0xa0000",
                               "push ebx", ("push dword ptr [0x3a79]", 0x53A79), "call 0x15f84",
                               "add esp, 0x24"], "型態 3 分派")

    usage = battle_usage()
    events = []
    for event in EVENTS:
        if table[event["id"]] != event["handler"]:
            raise SystemExit(f"事件 {event['id']} 的表項是 {H(table[event['id']])}，轉寫寫的是 {H(event['handler'])}")
        for guard in event.get("guards", []):
            check_op(image, event["id"], guard)
        check_coverage(image, event)
        ops = []
        for o in event["ops"]:
            sources = check_op(image, event["id"], o)
            clean = {k: v for k, v in o.items() if k not in ("ranges", "style_register", "text_register", "inline", "tail", "mode_from_zero_guard", "record_loop")}
            if "rodata" in clean:
                clean["rodata"] = H(clean["rodata"])
            clean["source"] = sources[0]
            if len(sources) > 1:
                clean["tail_sources"] = sources[1:]
            ops.append(clean)
        events.append({"id": event["id"], "handler": H(event["handler"]),
                       "battle_units": usage.get(event["id"], []), "ops": ops})

    missing = sorted(set(usage) - {e["id"] for e in EVENTS})
    if missing:
        raise SystemExit(f"戰場上有型態 2 id 沒有轉寫：{missing}")

    document = {
        "schema_version": 1,
        "kind": "fd2_native_death_events",
        "source": {"file": "FD2.EXE", "size": exe["size"], "md5": exe["md5"], "sha256": exe["sha256"]},
        "generated_by": "tools/extract_native_death_events.py",
        "dispatch": {
            "collector": "0x1b6b7：+5 bit0 未設、+0x31 != 0xff、HP <= 0 的記錄依索引順序收集三個 byte",
            "dispatcher": "0x1aa1d(擊殺者索引, 筆數, 緩衝)",
            "event": {"table": H(EVENT_TABLE), "delay_ms": DISPATCH["event"]["delay_ms"],
                      "argument": "擊殺者索引", "source": H(DISPATCH["event"]["ranges"][0][0])},
            "text": {"bank": "FDTXT 資源 [0x53c03] + 1（0x101dc..0x101f6）",
                     "source": H(DISPATCH["text"]["ranges"][0][0])},
        },
        "events": events,
    }
    encoded = json.dumps(document, ensure_ascii=False, indent=2) + "\n"
    if args.write:
        OUTPUT.write_text(encoded, encoding="utf-8")
        print(f"已寫入 {OUTPUT.relative_to(ROOT)}：{len(events)} 個事件")
    else:
        if OUTPUT.read_text(encoding="utf-8") != encoded:
            raise SystemExit(f"{OUTPUT.relative_to(ROOT)} 與原版轉寫不一致；重跑 --write")
        print(f"{OUTPUT.relative_to(ROOT)} 與原版轉寫一致：{len(events)} 個事件")


if __name__ == "__main__":
    main()

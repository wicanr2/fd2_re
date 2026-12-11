"""容器內驅動 dosgolem 的 FD2 原版 oracle：依宣告式控制序列逐步推進。

每一步寫入 run-dir 的 control.json，再等 current.json 的 control_seq 追上，
不用固定 sleep 猜。控制序列是 JSONL，每行一個命令物件。

## 開環命令（送鍵）

``{"key": "enter", "steps": 3000000}``；key 為 up/down/left/right/enter/esc
或空字串（只前進不送鍵）。三個選用欄位：

* ``repeat``：本行重複 N 次。
* ``gate``：目前只有 ``kbd_empty``。BIOS 環形緩衝只有 15 格，固定速率送鍵在
  遊戲消化不及時會把它撐爆；設了這個閘門，該格若還有未取走的鍵就改送空鍵，
  等於「玩家看到畫面還沒吃掉上一次按鍵就不再按」。
* ``until``：目前只有 ``units_present``。單位陣列一有內容就結束整份計畫。

## 閉環命令（讀狀態再決定送什麼）

一整場戰鬥用方向鍵次數寫死是寫不出來的：游標起點每回合不同，走位還會被地形
與可達範圍改變。這兩個命令改成看 `current.json` 的實際狀態決定下一鍵。

* ``{"goto": [x, y]}``：把地圖游標移到該格。每送一鍵就重讀 `view.cursor_x`／
  `cursor_y` 確認有動；連續不動視為撞邊界或該方向走不了，直接放棄並回報，
  不會無聲地把後面的按鍵送到錯的地方。
* ``{"engage": [x, y]}``：選取該格的我方單位，推進到貼著敵人的格，貼上就攻擊。
* ``{"move_unit": {"from": [x, y], "to": [x, y]}}``：選取該格的我方單位，走到指定格
  後待機；目的格走不到就失敗，不換格。``to_any`` 給候選格清單依序試，
  ``stay_if_blocked`` 為真時全都走不到就原地待機而不是中止；``from_index`` 用記錄索引
  代替座標指定單位。``toward: [x, y]`` 配 ``map``／``mv``／``stop_distance``／``max_tries``
  時，候選格由地圖成本格與當下敵我位置估出的可達集合依「離目標最近」排序（分回合
  逼近某格用；估錯仍由原版裁決）。
* ``{"step_into": {"cells": [[x, y], ...], "map": N, "indices": [...]}}``：還沒行動的我方
  單位裡第一個估得到走進 cells 之一的就踏進去待機；誰都走不到就不動（回 True）。
* ``sweep_round`` 的 ``skip_indices`` 讓指定記錄索引的單位這一回合不被挑（留在後方）。
  候選格由「與某敵人相鄰且未被佔用」產生，離單位近的先試；移動有沒有生效看
  單位座標變了沒，不看送了幾個鍵。
* ``{"town_probe": {"moves": [...]}}``：在戰間城鎮沿方向序列切建築，每步 enter 看
  進到哪裡，進了選單就 esc 退回。城鎮是五格循環而不是走動畫面：left 遞增、
  right 遞減，up 與 down 不動。
* ``{"shop_buy": {"moves": ["left", "left"]}}``：切到道具店（選項 3）買清單第一件給第一位
  收件人，金幣前後值記進 ``shop_buy`` 動作；沒扣錢就記 ``bought=false``。
* ``{"town_save": true, "slot": 0}``：在 0 號酒店存到指定四槽，建立下一關的
  續跑點。判準是覆蓋層裡
  ``FD2.SAV`` 的內容雜湊變更，或 dosgolem 直接記到對該檔的成功 DOS 寫入；後者
  涵蓋「載入後立刻以相同狀態覆寫同一槽」而內容逐位元組不變的合法情況。
* ``{"preparation_save": true, "slot": 0}``：在非城鎮記錄問題以正常YES進四槽，
  保存後保留列表，再按ESC回選人。必須有完整SAV及成功DOS寫入收據。
* ``{"sweep_round": true}``：把這一回合所有未行動的我方單位依序接戰。加
  ``"stop_on_auto_end": true`` 時，全員行動完原版自動換手（回合數進位）就直接收工，
  不再送 END；沒加的舊計畫維持原行為（第四章收據靠它重生）。
* ``{"sweep_battle": true, "rounds": 30}``：一路打到敵方全滅。
* ``{"force_enemy_clear": true}``：要求 oracle 把當下 camp 0 單位的 HP 寫成 0。
  這是明示的修改路徑，只能用來驗證戰後節點／介面／存檔閉環；oracle 會把
  寫入方式與筆數留在每個後續 checkpoint 的 ``state_injections``。
* ``{"await": "round>=2"}``：反覆只前進不送鍵，直到條件成立。可用變數：
  ``round``（`view.round`）、``enemy_alive``／``ally_alive``（依 camp 數存活
  單位）、``cursor_x``／``cursor_y``、``steps``。比較運算子 ``>= <= == != > <``。
* ``{"await_ui": "town"}``：等待指定介面；遇到對白才送 enter，其餘只前進。
  這可在戰後精確停於城鎮，不會因預排過多 enter 又誤闖商店。

兩者都吃 ``steps``（每一格的指令數）與 ``max``（最多幾格，逾時即失敗）。
失敗一律非零離開；盲目繼續會產生「看起來跑完了但走錯路」的收據。
"""

import hashlib
import heapq
import json
import os
import re
import sys
import time

RUN = "/out"
PLAN = "/plan.jsonl"
MAPS = "/maps"
STEP_TIMEOUT = float(os.environ.get("FD2_ORACLE_STEP_TIMEOUT", "180"))


class DialogueProbeComplete(Exception):
    """三臂對白探針完成；由最外層把它當成成功停止，不再繼續戰鬥。"""

# 陣營編碼共三種，取自重製端 `native_continue_runtime_units.go` 對 raw `+6` 的
# 分派，與實際收據一致：0 敵方、1 友軍、2 我方。
#
# **camp 1 是友軍不是敵人**：AI 控制的盟友，第二關有六個。它們會自己打，敵方 HP
# 因此有時在我方沒出手的回合也會掉。「敵方全滅」只算 camp 0 是對的——把 camp 1
# 算進去會永遠打不完，漏掉 camp 0 的某些單位則會提早收工。
#
# 下面兩個常數的名字沿用既有序列檔裡的 `ally_alive`，指的是**我方**（camp 2），
# 不是 camp 1 的友軍。
ALLY_CAMP = 2
ENEMY_CAMP = 0
FRIENDLY_CAMP = 1

# 戰場的單位陣列基底。戰鬥中途的過場（第一關第 3 回合哈諾與哈瓦特加入）會把
# 指標換掉，那時 `units` 讀出來是垃圾——camp 會是 63／34／54 這種值，x／y 也
# 超出地圖。基底一變就不能再信任 units，否則會挑到不存在的單位並把按鍵送去
# 錯的地方。第一次進入戰場時記下來當閘門。
BATTLE_UNIT_BASE = None
# 戰場的回合數只會遞增。過場期間 `view` 也讀的是別的記憶體，`round` 會掉回 1；
# 這比看 units 內容可靠得多——垃圾資料的 camp 與座標可以剛好落在合法範圍，
# 回合倒退不會。
MAX_ROUND_SEEN = 0

CONDITION = re.compile(r"^\s*([a-z_]+)\s*(>=|<=|==|!=|>|<)\s*(-?\d+)\s*$")


def state():
    with open(os.path.join(RUN, "current.json"), encoding="utf-8") as handle:
        return json.load(handle)


def alive(current, camp):
    return len(side(current, camp))


def measure(current, name):
    view = current.get("view", {}) or {}
    if name == "runtime_units":
        units = current.get("units")
        if not isinstance(units, list):
            raise SystemExit("runtime_units：缺少原版單位記錄表")
        return len(units)
    if name == "round":
        return int(view.get("round", 0))
    if name == "cursor_x":
        return int(view.get("cursor_x", -1))
    if name == "cursor_y":
        return int(view.get("cursor_y", -1))
    if name == "enemy_alive":
        return alive(current, ENEMY_CAMP)
    if name == "ally_alive":
        return alive(current, ALLY_CAMP)
    if name == "steps":
        return int(current.get("steps", 0))
    raise SystemExit(f"未知的狀態變數：{name}")


def holds(current, expression):
    match = CONDITION.match(expression)
    if not match:
        raise SystemExit(f"看不懂的條件：{expression!r}")
    name, operator, want = match.group(1), match.group(2), int(match.group(3))
    got = measure(current, name)
    return {
        ">=": got >= want, "<=": got <= want, "==": got == want,
        "!=": got != want, ">": got > want, "<": got < want,
    }[operator], got


def reached(name, current):
    if name == "units_present":
        return bool(current.get("units"))
    raise SystemExit(f"未知的 until 條件：{name}")


def send(key, steps, **control):
    """送一格控制並等它被消化完，回傳消化後的狀態。"""
    current = state()
    seq = current["control_seq"] + 1
    body = json.dumps({"seq": seq, "key": key, "steps": int(steps), **control})
    tmp = os.path.join(RUN, "control.tmp")
    with open(tmp, "w", encoding="utf-8") as handle:
        handle.write(body)
    os.replace(tmp, os.path.join(RUN, "control.json"))
    deadline = time.monotonic() + STEP_TIMEOUT
    # 輪詢間隔由短往長退避。固定 0.1 秒會讓細粒度追蹤的每一步都至少多等
    # 一次輪詢，整段時間由等待而非執行決定。
    poll = 0.0002
    while time.monotonic() < deadline:
        try:
            current = state()
        except (json.JSONDecodeError, FileNotFoundError):
            time.sleep(poll)
            poll = min(poll * 2, 0.02)
            continue
        if current["control_seq"] >= seq:
            return seq, current
        time.sleep(poll)
        poll = min(poll * 2, 0.02)
    print(f"控制序列 {seq} 等待逾時", file=sys.stderr)
    raise SystemExit(5)


def report(seq, key, current, note=""):
    view = current.get("view", {}) or {}
    print(
        f"seq={seq} key={key!r} eip={current['eip']} "
        f"pending={current.get('kbd_pending')} reads={current.get('kbd_reads')} "
        f"steps={current['steps']} ui={ui_mode(current)} "
        f"cursor=({view.get('cursor_x')},{view.get('cursor_y')}) "
        f"round={view.get('round')} ally={alive(current, ALLY_CAMP)} "
        f"enemy={alive(current, ENEMY_CAMP)}{note}",
        flush=True,
    )


def log_action(kind, current=None, **fields):
    """把驅動端做的**語意決定**（選哪個單位、走到哪、打誰、待機、結束回合、進哪棟
    建築）追加到 ``actions.jsonl``。重製端重播讀這份，不是讀方向鍵次數：兩側游標
    走的路可以不同，決定必須相同。每筆帶當下的 control_seq、回合與亂數字組。"""
    current = current or state()
    view = current.get("view", {}) or {}
    record = {"kind": kind, "seq": current.get("control_seq"),
              "round": view.get("round"), "rng_word": view.get("rng_word"),
              "gold": view.get("gold"), **fields}
    if os.path.isdir(RUN):  # 單元測試把 state() 換掉、沒有輸出目錄；正式跑時 /out 一定在
        with open(os.path.join(RUN, "actions.jsonl"), "a", encoding="utf-8") as handle:
            handle.write(json.dumps(record, ensure_ascii=False) + "\n")
    return record


def town_seen(steps, count=6):
    """戰後城鎮畫面的輸入鏈每格會在 town／unknown 之間閃（第四章 r3／r4 實測），
    單次取樣不可靠；連續前進幾格，有一格是 town 就算在城鎮。"""
    for _ in range(count):
        if ui_mode(state()) == "town":
            return True
        send("", steps)
    return ui_mode(state()) == "town"


def do_mark(command):
    """語意標記：不送鍵，只把當下的 control_seq 記成 ``mark``，讓重製端在同一個
    節點（例如剛進城鎮、出口提示、戰場交出操作權）取畫面對照。"""
    label = str(command.get("mark"))
    current = state()
    log_action("mark", current, label=label, ui=ui_mode(current))
    print(f"mark={label} seq={current.get('control_seq')} ui={ui_mode(current)}", flush=True)
    return True


def do_force_enemy_clear(command):
    """請 oracle 在控制邊界把目前 camp 0 HP 清成 0，並核對快照。

    實際寫入只能由 oracle 完成，驅動器不直接碰原版記憶體；因此每份後續
    checkpoint 都能由 oracle 自己揭露注入紀錄。這個命令絕不代表正常戰鬥勝利。
    """
    before = state()
    preserve = command.get("preserve_hp_locks", False)
    active_locks = (before.get("hp_lock_control") or {}).get("active", [])
    protected = {lock["index"] for lock in active_locks if lock["camp"] == ENEMY_CAMP} if preserve else set()
    count = alive(before, ENEMY_CAMP)
    if count < 1:
        print("force_enemy_clear：目前沒有存活 camp 0 單位", flush=True)
        return True
    seq, current = send("", int(command.get("steps", 5_000_000)),
                        force_enemy_clear=True, **({"preserve_hp_locks": True} if preserve else {}))
    remaining = alive(current, ENEMY_CAMP)
    report(seq, "", current,
           f" force-enemy-clear={count}->{remaining}（修改路徑）")
    surviving = {u["index"] for u in current.get("units", [])
                 if u.get("camp") == ENEMY_CAMP and u.get("hp", 0) > 0}
    if surviving != protected:
        print(f"force_enemy_clear：仍有 {remaining} 個 camp 0 單位存活",
              file=sys.stderr)
        return False
    injections = current.get("state_injections", [])
    if not any("force-enemy-clear" in item for item in injections):
        print("force_enemy_clear：oracle checkpoint 未揭露注入紀錄",
              file=sys.stderr)
        return False
    extra = {"preserved_indices": sorted(protected)} if preserve else {}
    log_action("force_enemy_clear", current, cleared=count-len(protected), modified_path=True, **extra)
    if command.get("end_turn", True) and in_battle(current):
        if not resume_battle(int(command.get("cutscene_steps", 5_000_000)),
                             int(command.get("cutscene_max", 40))):
            # 清場在回合邊界生效時，原版會直接判勝利、播戰後對白進城鎮；那不是
            # 「回不到游標」，是這一場已經結束（第四章 r3 實測）。
            if town_seen(int(command.get("cutscene_steps", 5_000_000))):
                print("force_enemy_clear：清場後原版直接進入戰後城鎮", flush=True)
                return True
            print("force_enemy_clear：清場後無法回到戰場游標",
                  file=sys.stderr)
            return False
        if town_seen(int(command.get("cutscene_steps", 5_000_000))):
            print("force_enemy_clear：清場後原版直接進入戰後城鎮", flush=True)
            return True
        if in_battle(state()) and not end_turn(command):
            if town_seen(int(command.get("cutscene_steps", 5_000_000))):
                print("force_enemy_clear：清場後原版直接進入戰後城鎮", flush=True)
                return True
            # 清場後第一個按鍵就可能觸發勝利判定（第五章 r3：游標 enter 沒開系統選單，
            # 直接進戰後對白）。對白要 enter 才會走，交給 await_ui 的同一套推法。
            if ui_mode(state()) in ("dialogue", "unknown") and do_await_ui(
                    {"await_ui": "town", "steps": int(command.get("steps", 5_000_000)),
                     "max": int(command.get("town_max", 80))}):
                print("force_enemy_clear：清場後第一個按鍵即判勝利，對白推完進戰後城鎮", flush=True)
                return True
            print("force_enemy_clear：清場後無法結束回合",
                  file=sys.stderr)
            return False
    return True


def validate_hp_lock_targets(targets, current):
    """430明示測試綁定；只核對來源，不自行改原版記憶體。"""
    if not isinstance(targets, list) or len(targets) > 4:
        raise ValueError("hp_lock requires at most four explicit bindings")
    units = {u["index"]: u for u in current.get("units", [])}
    prior = {u["index"]: u for u in (current.get("hp_lock_control") or {}).get("active", [])}
    expected, seen = [], set()
    for target in targets:
        if (not isinstance(target, dict) or not {"index", "camp", "identity"} <= target.keys()
                or set(target) - {"index", "camp", "identity", "hp"}
                or any(type(v) is not int for v in target.values())
                or target["index"] in seen or target["camp"] not in (0, 2)
                or not 0 <= target["identity"] <= 255):
            raise ValueError("hp_lock malformed or duplicate binding")
        seen.add(target["index"])
        unit = units.get(target["index"], {})
        raw = bytes.fromhex(unit.get("raw_hex", ""))
        if (len(raw) != 80 or raw[6] != target["camp"] or raw[8] != target["identity"]
                or raw[5] & 1 or not 1 <= int.from_bytes(raw[0x40:0x42], "little") <= 32767):
            raise ValueError("hp_lock raw runtime record unavailable")
        previous = prior.get(target["index"], {})
        keep = previous.get("camp") == target["camp"] and previous.get("identity") == target["identity"]
        hp = target.get("hp", previous["hp"] if keep else int.from_bytes(raw[0x40:0x42], "little"))
        if not 1 <= hp <= 32767:
            raise ValueError("hp_lock HP outside positive signed word")
        expected.append({"index": target["index"], "camp": target["camp"], "identity": target["identity"], "hp": hp})
    return expected


def do_hp_lock(command):
    before = state()
    if not (before.get("hp_lock_control") or {}).get("enabled"):
        print("hp_lock：oracle未明示啟用430能力", file=sys.stderr)
        return False
    try:
        expected = validate_hp_lock_targets(command["hp_lock"], before)
    except (ValueError, KeyError, TypeError) as error:
        print(f"hp_lock：{error}", file=sys.stderr)
        return False
    seq, current = send("", int(command.get("steps", 1)), hp_lock=command["hp_lock"])
    if (current.get("hp_lock_control") or {}).get("active") != expected:
        print("hp_lock：oracle沒有發布完整綁定收據", file=sys.stderr)
        return False
    log_action("hp_lock", current, hp_lock=command["hp_lock"], captured=expected, modified_path=True)
    report(seq, "", current, f" hp-lock={expected}（修改路徑）")
    return True


def record_mv(unit, default=6):
    """記錄 +0x3b 是移動力（native_item_panel_record.go：record[0x3b] = MV）。"""
    raw = unit.get("raw_hex")
    if isinstance(raw, str) and len(raw) >= 0x3c * 2:
        try:
            return int(raw[0x3b * 2:0x3b * 2 + 2], 16)
        except ValueError:
            pass
    return default


def do_step_into(command):
    """讓「走得到指定格之一」的任一個還沒行動的我方單位踏進去，然後待機。

    ``{"step_into": {"cells": [[x, y], ...], "map": 6, "indices": [2, 3, ...]}}``：依
    indices 順序（省略就是全部我方單位，索引小的先）用地圖成本格與當下敵我位置估每個
    單位的可達集合，第一個估得到某格的就去試；試不成換下一格、下一個單位。誰都走不到
    就什麼都不做回 True——這不是錯誤，下一回合再試（第七章的格子事件掛在六格上，
    誰踏都算）。移動力讀記錄 +0x3b。
    """
    spec = command["step_into"]
    cells = [tuple(c) for c in spec["cells"]]
    steps = int(command.get("steps", 2_000_000))
    if not resume_battle(int(command.get("cutscene_steps", 5_000_000)),
                         int(command.get("cutscene_max", 30))):
        print("step_into：目前不在戰場（過場推不回來）", file=sys.stderr)
        return False
    if not ensure_cursor_mode(max(steps, int(command.get("cursor_steps", 5_000_000))),
                              int(command.get("cursor_wait", 80))):
        print(f"step_into：介面退不回地圖游標（目前 {ui_mode(state())}）", file=sys.stderr)
        return False
    current = state()
    grid = load_map_cost_grid(spec["map"]) if "map" in spec else None
    if grid is None:
        print("step_into：找不到地圖成本格", file=sys.stderr)
        return False
    units = [u for u in side(current, ALLY_CAMP) if not acted(u)]
    if "indices" in spec:
        order = [int(i) for i in spec["indices"]]
        units = sorted((u for u in units if u.get("index") in order), key=lambda u: order.index(u["index"]))
    else:
        units.sort(key=lambda u: u.get("index", 0))
    for unit in units:
        origin = (int(unit["x"]), int(unit["y"]))
        if origin in cells:
            # 已經站在其中一格（上一回合踏過）：不再換格，留給 sweep 正常接戰。
            continue
        reach = reachable_cells(grid, current, origin, record_mv(unit, int(spec.get("mv", 6))))
        goals = [c for c in cells if c in reach]
        if not goals:
            continue
        goals.sort(key=lambda c: (-reach[c], c))
        print(f"step_into：記錄 {unit['index']} 在 {origin} 估走得到 {goals}", flush=True)
        inner = {"move_unit": {"from_index": unit["index"], "to_any": [list(c) for c in goals],
                               "stay_if_blocked": False}, "steps": steps}
        if do_move_unit(inner):
            return True
        # 估錯（原版拒絕）：介面留在 target，退回游標讓下一個單位試。
        if not ensure_cursor_mode(max(steps, 5_000_000), 40):
            print("step_into：移動被拒絕後退不回地圖游標", file=sys.stderr)
            return False
        current = state()
    print(f"step_into：這一回合沒有單位走得到 {cells}，不動", flush=True)
    return True


AWAIT_UI_MODES = frozenset({
    "title", "cursor", "dialogue", "grid", "ring", "shop", "status", "spell",
    "system", "target", "town", "unknown", "preparation", "record_question",
    "record_slots",
    "ending", "ending_terminal",
})


def validate_await_ui(want):
    if want not in AWAIT_UI_MODES:
        raise SystemExit(f"await_ui 不支援介面：{want!r}")


def do_await_ui(command):
    """以可觀測輸入鏈等待介面，僅在對白狀態送 enter。"""
    want = command["await_ui"]
    validate_await_ui(want)
    steps = int(command.get("steps", 10_000_000))
    for _ in range(int(command.get("max", 100))):
        current = state()
        mode = ui_mode(current)
        if mode == want:
            print(f"await_ui={want} 成立", flush=True)
            return True
        # #248：空鍵不會離開標題；只以輸入owner及已證實的空鍵盤判斷，
        # 不讀敗北後可能已釋放／重用的戰鬥陣列。有排隊按鍵時仍讓原版處理。
        if (mode == "title" and type(current.get("kbd_pending")) is int
                and current["kbd_pending"] == 0):
            print(f"await_ui={want}：原版已停在標題且無待處理按鍵，中止等待",
                  file=sys.stderr)
            return False
        key = "enter" if mode == "dialogue" else ""
        seq, current = send(key, steps)
        report(seq, key, current, f" await-ui={want}")
    print(f"await_ui={want} 等待逾時", file=sys.stderr)
    return False


def do_dialogue_probe(command):
    """在同一個對白等待點送單一試驗鍵，保留前後控制邊界後停止。

    `before` 只送空鍵，讓逐字、嘴型與框動畫走過固定長度；三臂因此有完全相同的
    起點與步數。試驗鍵只允許 enter／esc／空字串，空字串就是 none 反對照。
    """
    key = command.get("key", "")
    if key not in {"", "enter", "esc"}:
        raise SystemExit(f"dialogue_probe 不支援按鍵：{key!r}")
    steps = int(command.get("steps", 20_000_000))
    before = int(command.get("before", 20))
    after = int(command.get("after", 3))
    if steps < 1 or before < 0 or after < 0:
        raise SystemExit("dialogue_probe 的 steps／before／after 無效")
    for _ in range(before):
        current = state()
        if ui_mode(current) != "dialogue":
            raise SystemExit("dialogue_probe 前置等待期間離開了對白")
        seq, current = send("", steps)
        report(seq, "", current, " dialogue-probe=before")
    current = state()
    if ui_mode(current) != "dialogue" or current.get("kbd_pending", 0) != 0:
        raise SystemExit("dialogue_probe 起點不是空鍵盤的對白等待")
    seq, current = send(key, steps)
    report(seq, key, current, f" dialogue-probe=trial-{key or 'none'}")
    for _ in range(after):
        seq, current = send("", steps)
        report(seq, "", current, " dialogue-probe=after")
    raise DialogueProbeComplete


def maybe_dialogue_probe(current, command):
    """命中指定呼叫鏈時啟動對白探針；未命中就讓既有驅動流程繼續。

    戰鬥單位收尾會同時遇到攻擊／升級對白與戰場事件對白，不能看到
    ``dialogue`` 就一律攔截。計畫可用 ``chain_contains`` 指定必須同時存在的
    原版線性位址；空清單維持一般「下一個對白」探針的行為。
    """
    probe = command.get("dialogue_probe")
    if not probe or ui_mode(current) != "dialogue":
        return False
    required = probe.get("chain_contains", [])
    if isinstance(required, str):
        required = [required]
    if not isinstance(required, list) or any(not isinstance(item, str) for item in required):
        raise SystemExit("dialogue_probe.chain_contains 必須是位址字串陣列")
    chain = current.get("input_chain", [])
    if not all(item in chain for item in required):
        return False
    do_dialogue_probe(probe)
    return True


def settle(steps, count):
    """只前進不送鍵，讓動畫或演出跑完。"""
    for _ in range(count):
        seq, current = send("", steps)
    return current


def do_goto(command):
    """把地圖游標移到指定格。

    先看 `input_chain` 判斷現在是哪一個介面在收鍵：只有地圖游標與目標選擇這兩種
    模式下，方向鍵才會移動游標。在指令環或系統選單裡送方向鍵是在選選項，游標當然
    不會動——那不是「卡住」，是模式不對。系統選單用 esc 退得掉；指令環要選一項才
    離得開，這裡不替它決定選哪一項，直接回報讓呼叫者處理。
    """
    target_x, target_y = command["goto"]
    steps = int(command.get("steps", 2_000_000))
    budget = int(command.get("max", 80))
    escapes_left = int(command.get("escape_retries", 2))
    for _ in range(budget):
        current = state()
        mode = ui_mode(current)
        if mode not in CURSOR_MODES:
            if mode == "ring":
                # 這裡不能 esc：指令環上的 esc 會取消行動。停在指令環代表上一個
                # 單位沒收乾淨，回報比默默把它的移動抹掉好。
                print(f"goto ({target_x},{target_y})：介面停在指令環，中止",
                      file=sys.stderr)
                return False
            if mode in ESCAPABLE - CURSOR_MODES and escapes_left > 0:
                escapes_left -= 1
                seq, current = send("esc", max(steps, 3_000_000))
                report(seq, "esc", current, f" goto=leave-{mode}")
                continue
            if mode == "unknown":
                # 演出或過場還在跑，等它收完再看一次。
                seq, current = send("", steps)
                report(seq, "", current, " goto=wait")
                continue
            print(f"goto ({target_x},{target_y})：目前介面是 {mode}，方向鍵不會移動"
                  f"游標", file=sys.stderr)
            return False
        view = current.get("view", {}) or {}
        x, y = int(view.get("cursor_x", -1)), int(view.get("cursor_y", -1))
        if (x, y) == (target_x, target_y):
            return True
        # 先走水平再走垂直；哪一軸先動不影響終點，固定順序讓收據可重現。
        if x != target_x:
            key = "right" if target_x > x else "left"
        else:
            key = "down" if target_y > y else "up"
        if current.get("kbd_pending", 0) > 0:
            key = ""
        seq, current = send(key, steps)
        report(seq, key, current, f" goto=({target_x},{target_y})")
    print(f"goto ({target_x},{target_y}) 用完 {budget} 格仍未到位", file=sys.stderr)
    return False


def do_await(command):
    """只前進不送鍵直到條件成立；遇到對白會送 enter 推它，否則永遠等不到。"""
    expression = command["await"]
    steps = int(command.get("steps", 10_000_000))
    budget = int(command.get("max", 120))
    key = command.get("key", "")
    guard = command.get("abort_if")
    for _ in range(budget):
        current = state()
        # 守衛只在戰場上才算數。離開戰場之後 `units` 是垃圾，`ally_alive` 會讀成 0
        # ——第一關實際打完進了戰後城鎮，卻被守衛判成「我方全滅」。
        if guard and in_battle(current) and holds(current, guard)[0]:
            print(f"await {expression} 中止：{guard} 成立", file=sys.stderr)
            return False
        if guard and not in_battle(current):
            print(f"await {expression}：已離開戰場，視為這一場結束", flush=True)
            return True
        ok, got = holds(current, expression)
        if ok:
            print(f"await {expression} 成立（實測 {got}）", flush=True)
            return True
        send_key = "" if (key and current.get("kbd_pending", 0) > 0) else key
        # 對白不會自己走完。等回合推進的時候中間常常插一段升級訊息或事件台詞，
        # 只送空鍵會等到預算用完——實測第一關第 3 回合就卡在這裡 300 格。
        maybe_dialogue_probe(current, command)
        if ui_mode(current) == "dialogue" and current.get("kbd_pending", 0) == 0:
            send_key = "enter"
        seq, current = send(send_key, steps)
        report(seq, send_key, current, f" await={expression}")
    print(f"await {expression} 在 {budget} 格內未成立", file=sys.stderr)
    return False


# 已知的陣營編碼。過場期間 `units` 是垃圾，camp 會出現 63／34／54 這種值。
KNOWN_CAMPS = {0, 1, 2, 3}
# 地圖上限：33 張地圖裡最寬 50、最高 64（remake/assets/maps/*/map.json）。第五章
# map4 就有 39 寬，敵人站在 x=37；上限寫小了 in_battle 會判成「不在戰場」，
# resume_battle 便一路送 enter 穿進指令環。垃圾資料的 x／y 仍會遠超過這個量級。
MAP_LIMIT_X, MAP_LIMIT_Y = 63, 63


def plausible_battle(current):
    """`units` 看起來像不像一組真的戰場單位。

    過場會把單位陣列指標換掉，而**狀態欄位本身不會告訴你它失效了**：它照樣是
    合法 JSON、照樣有 12 筆單位。只有內容看得出來——camp 跑出 63／34／54，
    x／y 超出地圖，hp 是 16191 這種數量級。
    """
    units = [u for u in current.get("units", []) if u.get("hp", 0) > 0]
    if not units:
        return False
    if any(u.get("camp") not in KNOWN_CAMPS for u in units):
        return False
    if any(u.get("x", 999) > MAP_LIMIT_X or u.get("y", 999) > MAP_LIMIT_Y for u in units):
        return False
    return any(u.get("camp") == ALLY_CAMP for u in units)


def in_battle(current):
    """在不在戰場。三個判準疊起來，任一不過就當作不在。

    1. 回合數不得倒退。過場期間 `view` 讀的是別的記憶體，`round` 會掉回 1——
       實測第 3 回合的過場就是這樣，而 units 的 camp 與座標剛好都落在合法範圍，
       只看內容會誤判成「還在戰場」，然後把游標往 (8,42) 這種地方送。
    2. 單位陣列基底與已知的相同就是同一場。
    3. 基底變了要看內容：過場後 spawn 新單位會重配置陣列，基底本來就會變。
    """
    global BATTLE_UNIT_BASE, MAX_ROUND_SEEN
    round_now = int((current.get("view") or {}).get("round", 0))
    if round_now < MAX_ROUND_SEEN:
        return False
    here = (BATTLE_UNIT_BASE is not None
            and current.get("unit_base") == BATTLE_UNIT_BASE)
    if not here and plausible_battle(current):
        BATTLE_UNIT_BASE = current.get("unit_base")
        here = True
    if here:
        MAX_ROUND_SEEN = max(MAX_ROUND_SEEN, round_now)
    return here


def resume_battle(steps, budget, confirm=3):
    """把戰鬥中途的過場推完，回到戰場；推不回來就回報 False。

    兩件事都是實測換來的：

    **狀態在過場期間會抖動。** 同一段過場裡連續取樣，`round` 會在 1 和 3 之間跳、
    `units` 會在合理與垃圾之間跳——oracle 讀的那幾個位址在過場期間被複用。單次
    取樣判不準，所以要連續 `confirm` 次都在戰場才採信，中間送空鍵讓遊戲往前走。

    **budget 要小，而且不要一直送 enter。** 過場播動畫時 `kbd_reads` 根本不動，
    送進去的鍵停在緩衝區沒人取；盲送 enter 只會在動畫結束的瞬間一次全部灌進去，
    穿過任何選單。2026-09-10 第一次實作給了 200 格，我方全滅之後那些 enter 一路
    推過戰敗畫面、標題選單、開場動畫，重新開了一局，log 最後看起來像「回到第一關
    第 1 回合、敵方 0 隻」——收據還在，人卻要盯著 checkpoint 才看得出來跑錯了。
    所以這裡以等待為主：每三格才送一次 enter，而且緩衝區還有鍵就不送。
    """
    stable = 0
    for index in range(budget):
        current = state()
        if in_battle(current):
            stable += 1
            if stable >= confirm:
                return True
            seq, current = send("", steps)
            report(seq, "", current, f" cutscene-confirm{stable}")
            continue
        stable = 0
        # 認得出是對白就直接推，不必靠「每三格送一次」的節流猜。
        if ui_mode(current) == "dialogue" and current.get("kbd_pending", 0) == 0:
            seq, current = send("enter", steps)
            report(seq, "enter", current, " cutscene-dialogue")
            continue
        key = "enter" if (index % 3 == 2 and current.get("kbd_pending", 0) == 0) else ""
        seq, current = send(key, steps)
        report(seq, key, current, " cutscene")
    return False


# 介面模式的特徵位址，取自 oracle 快照的 `input_chain`（等鍵盤時堆疊上的返回
# 位址）。這四種介面在 eip、view 與 units 上完全一樣——overlay selector 恆為 1
# ——只有這條鏈分得出來。方向鍵在四種狀態下的意義不同，分不出來就只能猜，猜錯
# 會把方向鍵送進選單，然後游標「莫名其妙不動」。
#
# `0x16FAE` 落在 FD2 已知的系統選單 handler `0x16F55` 那支函式裡，`0x18EEF` 落在
# action chooser `0x18D8C` 同一段；與專案既有的反組譯結論一致。
UI_MODES = (
    ("shop", "0x2D7D1"),      # 商店（店員對話與買賣圖示）：esc 退得掉
    ("town", "0x2CE08"),      # 戰間城鎮：五個建築排成一圈，left 遞增／right 遞減，
                              # up 與 down 無效，enter 進入目前那一棟
    ("grid", "0x1BC8E"),      # 指令 grid（六格圖示，`0x1BBDC` 那組 chooser）
    ("status", "0x1BA37"),    # 單位狀態面板（能力值與裝備）：esc 退得掉
    ("status", "0x17B0B"),    # sub_17AED 的等鍵返回點；麻痺單位選取（#66）
    ("spell", "0x1D0D4"),     # 指令環 ← 開的法術清單（第四章 r2 悠妮實測一筆；只用來 esc 退回）
    ("ring", "0x18EEF"),      # 指令環：↑攻擊／←法術／→物品／↓待機
    ("system", "0x16FAE"),    # 空地上按 enter 開的系統選單（含 END）
    ("target", "0x117AE"),    # 選取之後的移動格／攻擊目標選擇
    ("cursor", "0x117F8"),    # 地圖游標自由移動
    # 選取的那一格是過渡狀態：範圍已經畫好、但還沒收到第一個鍵，鏈長得不一樣。
    # 少了這一條，「等它進 target」會永遠等不到——那個迴圈要收到一個鍵才會轉成
    # 0x117AE，而等待送的是空鍵。順序放最後，才不會蓋掉 ring 的 0x18EEF。
    ("target", "0x18978"),
)
# 對白等待（升級訊息、事件台詞）不只一支 handler：實測看到 `0x1E44E`、`0x1E5A8`
# 與 `0x1E464`，共同前綴是 `0x16039`。用範圍比對而不是單一位址，否則同一種畫面
# 會有一部分掉進 unknown，而 unknown 的處置是「等」——對白等不出結果，要 enter。
# 下框對白（一般台詞、升級訊息）走 `0x16039`＋`0x1E4xx`；上框對白（說話者頭像在
# 右，例如第一關第 3 回合哈諾加入的「老爸！老爸！」）走 `0x164C4`＋事件自己的
# native_source（`0x3424D` 落在 join_party 的 `0x341E8` 附近）。兩者共用 `0x16CF8`
# 與 `0x16D05` 的框繪製。四個標記都實測與其他介面零衝突。
DIALOGUE_MARKERS = ("0x16039", "0x164C4", "0x16CF8", "0x16D05")
DIALOGUE_RANGE = (0x1E400, 0x1E5FF)
# #158：sub_16C57 等待期間呼 sub_16559 畫 m0／m3；只辨識已證實的
# 巢狀返回配對。單獨的共用portrait renderer不能證明目前UI。
DIALOGUE_PORTRAIT_WAIT_RETURNS = ("0x16D66", "0x16D92")
DIALOGUE_PORTRAIT_BLIT_RETURNS = ("0x16596", "0x165A7")
DIALOGUE_PORTRAIT_EXE_SHA256 = "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f"
# #164／#195／#345：已閉合 sub_16C57 等待迴圈的等 tick 區段 0x16D00..0x16D18。
# 0x16CFA 的 jnz loc_16DAB 沒跳才會進這段，所以 EIP 在這裡代表這一圈的輸入輪詢
# 已回報沒有按鍵。8 個指令邊界都有原版實例（ch07 seq1894 16D0A、ch17 seq677
# 16D05、ch16 seq1039 16D00 等）。輪詢段 16CF3／16CF8／16CFA 可能剛讀到鍵，
# 不列入。PC 與返回鏈分開核對，不把整個函式範圍或單獨 caller 當成對白。
DIALOGUE_ACTIVE_WAIT_PCS = ("0x16D00", "0x16D05", "0x16D0A", "0x16D0D",
                            "0x16D0E", "0x16D13", "0x16D15", "0x16D18")
DIALOGUE_ACTIVE_WAIT_CALLER = "0x1ACEE"


# 方向鍵會移動地圖游標的模式。其餘模式送方向鍵是在選選項，不會動游標。
CURSOR_MODES = {"cursor", "target"}
# esc 退得掉的介面。指令環也在裡面：回合改用系統選單的 END 結束之後，指令環不再
# 需要「選一項」——打不到人的單位就退出來，讓它這一回合停在原地。退出會取消這次
# 移動，單位回到原位；這一回合本來就不動它，沒有損失。
ESCAPABLE = {"system", "status", "grid", "target", "ring", "shop", "spell"}


# 待機在寶物格時 0x190AC 在原地跳「發現寶藏，要挖掘嗎？」YES／NO（0x19953），選 YES 後再等一次
# 取得訊息（0x16559）。輸入鏈落在這支函式裡就是寶藏提示；預設選項是 YES，送 enter。
TREASURE_RANGE = (0x190AC, 0x1956A)


def ui_mode(current):
    chain = current.get("input_chain") or []
    if (current.get("exe_sha256") == DIALOGUE_PORTRAIT_EXE_SHA256 and
            current.get("eip") == "0x25975"):
        return "ending_terminal"

    # 0x1FE60 為已閉合 sub_1F894 主選單讀鍵 caller；不能把返回標題
    # 誤當成戰場 cursor，亦不可在這裡自動按 START。
    if "0x1FE60" in chain:
        return "title"
    # #125：共享chooser只在非城鎮30012 caller鏈才屬整備保存。
    if "0x3009C" in chain and "0x2CCBB" in chain:
        return "record_slots"
    if "0x2CC76" in chain:
        return "record_question"
    for address in chain:
        try:
            value = int(address, 16)
        except (TypeError, ValueError):
            continue
        if TREASURE_RANGE[0] <= value <= TREASURE_RANGE[1]:
            return "treasure"
    # 已閉合整備 caller；共享的 0x19C2A／0x19CD2 單獨不足以判為整備。
    # #84：正常17人槽 seq38／43／70，固定EXE與來源見工具規格。
    if any(marker in chain for marker in ("0x2D11D", "0x31A2E", "0x31D8E")):
        return "preparation"
    for name, marker in UI_MODES:
        if marker in chain:
            return name
    if (current.get("exe_sha256") == DIALOGUE_PORTRAIT_EXE_SHA256 and
            current.get("eip") in DIALOGUE_ACTIVE_WAIT_PCS and
            DIALOGUE_ACTIVE_WAIT_CALLER in chain):
        return "dialogue"
    if (current.get("exe_sha256") == DIALOGUE_PORTRAIT_EXE_SHA256 and
            any(marker in chain for marker in DIALOGUE_PORTRAIT_WAIT_RETURNS) and
            any(marker in chain for marker in DIALOGUE_PORTRAIT_BLIT_RETURNS)):
        return "dialogue"
    if any(marker in chain for marker in DIALOGUE_MARKERS):
        return "dialogue"
    for address in chain:
        try:
            value = int(address, 16)
        except (TypeError, ValueError):
            continue
        if DIALOGUE_RANGE[0] <= value <= DIALOGUE_RANGE[1]:
            return "dialogue"
    if current.get("exe_sha256") == DIALOGUE_PORTRAIT_EXE_SHA256:
        addresses = [current.get("eip"), *chain]
        for address in addresses:
            try:
                value = int(address, 16)
            except (TypeError, ValueError):
                continue
            if 0x25757 <= value < 0x25977 or 0x2BCE5 <= value < 0x2C9EC:
                return "ending"
    return "unknown"


def unit_at(current, x, y):
    for u in current.get("units", []):
        if u.get("hp", 0) > 0 and u.get("x") == x and u.get("y") == y:
            return u
    return None


def acted(unit):
    """record `+5` 的 bit7 是「這個單位本回合已行動」（doc 31 §6 已證實）。"""
    raw = unit.get("raw_hex") or ""
    if len(raw) < 12:
        return False
    return bool(int(raw[10:12], 16) & 0x80)


def paralyzed(unit):
    """0x1191D..0x1192B：raw +0x26 非零時選取會開狀態面板，不進移動格。"""
    raw = unit.get("raw_hex") or ""
    offset = 0x26 * 2
    return len(raw) >= offset + 2 and int(raw[offset:offset + 2], 16) != 0


def side(current, camp):
    # 地圖candidate沿12C0D接納條件；不把raw bit0擴張為全域存活語意。
    return [u for u in current.get("units", []) if u.get("hp", 0) > 0
            and not (u.get("byte5", 0) & 1) and u.get("camp") == camp]


def distance(a, b):
    return abs(a[0] - b[0]) + abs(a[1] - b[1])


def occupied_cells(current):
    """有記錄站著的格。HP 0 但 +5 bit0 還沒設的記錄（force_enemy_clear 之後、死亡
    收尾之前的屍體）在原版仍佔格：游標 enter 上去開的是狀態面板不是系統選單。"""
    return {(u["x"], u["y"]) for u in current.get("units", [])
            if u.get("hp", 0) > 0 or (u.get("byte5", 1) & 1) == 0}


# 每個單位實際走得成功的距離。移動力連同地形成本在狀態層看不到，只能從「哪一格
# 走成了」學回來。學到之後下一次先試那個距離，省掉從移動力上限一路往下試的四五次
# 試探——每次試探要送十幾個鍵、跑三千萬指令，第二關第 1 回合光在這上面就花了兩億。
MOVE_SPAN = {}


def unit_key(unit):
    """一輪之內辨識同一個我方單位用的鍵。

    用 identity（record `+8`）不用座標：推進過的單位座標就變了，拿行動前的座標
    比對等於什麼都沒記，同一個單位會被一直重選到預算用完。identity 缺席時才退回
    座標——那時至少擋得住「原地沒動又被選中」。
    """
    identity = unit.get("identity")
    if identity is None:
        return ("cell", unit.get("x"), unit.get("y"))
    return ("identity", identity)


def engage_targets(current, origin, typical_move=6, hint=None, target_index=None):
    """候選落腳格，由「最值得試」排到「最不值得試」。

    兩段：先試貼著敵人的格（走到就能打），再試沿路徑逼近的格。移動成本受地形
    影響，狀態層看不到可達範圍集合，所以可達與否一律交給實際送 enter 之後看
    單位座標有沒有變來裁決——猜不到就試，試不成就換下一格。

    逼近格按「與 typical_move 的差」排序而不是由遠到近：第一關的移動力是 5～7，
    從六格外開始試，命中率最高；由最遠開始試會白花好幾次試探。
    """
    occupied = occupied_cells(current)
    enemies = side(current, ENEMY_CAMP)
    if target_index is not None:
        enemies = [unit for unit in enemies if unit.get("index") == target_index]
    if not enemies:
        return []
    cells, seen = [], set()

    # 貼敵格離單位比移動力還遠就不試：每次試探要送十幾個鍵、跑兩千多萬指令，
    # 拿去試一定走不到的格子是純浪費。
    adjacent = {}
    for enemy in enemies:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            cell = (enemy["x"] + dx, enemy["y"] + dy)
            if cell[0] < 0 or cell[1] < 0 or cell in occupied:
                continue
            reach = distance(cell, origin)
            if reach > typical_move:
                continue
            adjacent[cell] = min(adjacent.get(cell, 1 << 30), reach)
    for cell, _ in sorted(adjacent.items(), key=lambda kv: (kv[1], kv[0])):
        cells.append(cell)
        seen.add(cell)

    nearest = min(enemies, key=lambda e: distance((e["x"], e["y"]), origin))
    goal = (nearest["x"], nearest["y"])
    here = distance(origin, goal)

    # 逼近格不沿單一直線。直線被地形擋住時那幾格會十試十敗——第二關 (23,16) 的
    # 單位往西整列都走不了，一路試到 (13,16) 全被拒絕，整個回合白花三億指令。
    # 改成掃 origin 周圍移動力內的格，留下比原地更靠近敵人的。
    reachable = []
    for dx in range(-typical_move, typical_move + 1):
        for dy in range(-typical_move, typical_move + 1):
            cell = (origin[0] + dx, origin[1] + dy)
            if cell[0] < 0 or cell[1] < 0 or cell in occupied or cell in seen:
                continue
            span = distance(cell, origin)
            if span == 0 or span > typical_move:
                continue
            gain = distance(cell, goal)
            if gain >= here:
                continue
            reachable.append((span, gain, cell))

    # 排序要同時涵蓋「走多遠」與「走得到沒」。實際移動力連同地形成本從狀態層看
    # 不出來（第二關實測只走得了三格，而 typical_move 是 6），所以按距離分桶、
    # 每桶只取最靠近敵人的幾格：先試最遠的一桶，走不到就退一格再試。全押在同一
    # 個距離上，猜錯就整輪報銷。
    buckets = {}
    for span, gain, cell in reachable:
        buckets.setdefault(span, []).append((gain, cell))
    if hint:
        # 這個單位上次走成了幾格就從幾格開始試，再往兩邊擴。
        order = sorted(buckets, key=lambda span: (abs(span - hint), -span))
    else:
        order = sorted(buckets, reverse=True)
    approach = []
    for span in order:
        for _, cell in sorted(buckets[span])[:2]:
            approach.append(cell)
    return cells + approach


def wait_mode(wanted, steps, budget=12):
    """只前進不送鍵，等介面變成 wanted 之一。回傳實際模式。"""
    mode = ui_mode(state())
    for _ in range(budget):
        if mode in wanted:
            return mode
        seq, current = send("", steps)
        mode = ui_mode(current)
        report(seq, "", current, f" wait-mode{sorted(wanted)}")
    return mode


def stand_by(steps, note=""):
    """在指令環上結束這個單位的行動。

    四向的預設佈局是 ↑0 攻擊／←1 法術／→2 物品／↓3 待機（`0x18D8C` 的 switch）。
    但可選項會隨單位而變——實測第一關第 3 回合加入的哈瓦特按 ↓ 開的是指令 grid，
    不是待機。所以每個方向送完都檢查介面：開了 grid 或狀態面板就 esc 退回來換
    下一個方向，回到地圖游標才算行動真的結束。

    只移動不待機的單位 record `+5` bit7 不會設，掃描下一輪又會選到它，回合永遠
    推不掉——所以這一步不能省。
    """
    for key in ("down", "right", "left"):
        mode = wait_mode({"ring"}, steps)
        if mode != "ring":
            if mode in {"cursor", "dialogue"}:
                return state()      # 行動已經結束了
            print(f"stand_by：介面是 {mode} 不是指令環，不送待機鍵", file=sys.stderr)
            return state()
        seq, current = send(key, steps)
        report(seq, key, current, f" standby{note}")
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, f" standby{note}")
        current = settle(steps, 4)
        mode = ui_mode(current)
        if mode == "ring":
            # 這一項不是待機（或按了沒生效），換下一個方向。**不要 esc**——
            # 指令環上的 esc 是取消行動，會把單位送回移動前那一格。
            continue
        if mode in ESCAPABLE - CURSOR_MODES:
            # 開的是 grid 或狀態面板這類子面板：esc 只是退回指令環，行動還在。
            seq, current = send("esc", max(steps, 3_000_000))
            report(seq, "esc", current, f" standby{note}=wrong-option({mode})")
            continue
        return current
    return state()

def ensure_cursor_mode(steps, budget=60):
    """把介面退回「地圖游標自由移動」，或等到它回來。

    sweep 每挑一個單位就要從自由移動狀態開始。上一個單位收尾之後介面可能停在
    目標選擇或系統選單——那時方向鍵移不動地圖游標，goto 會一路送到用完預算。
    esc 退得掉這兩種；指令環要選一項才離得開，不在這裡替它決定。

    `unknown` 多半不是壞掉，是**敵方回合**：AI 在走位與演出，遊戲根本沒在等鍵盤，
    堆疊上自然沒有輸入路徑。那只能等，而且要等得夠久——預算給小了會在換手的
    當下判成「退不回地圖游標」。
    """
    for _ in range(budget):
        current = state()
        mode = ui_mode(current)
        if mode == "cursor":
            return True
        if mode == "ring":
            # 指令環上的 esc 是取消行動——單位會退回移動前那一格。要回到地圖游標
            # 就得把這個單位的行動好好結束掉，不能一路 esc 退回去。
            current = stand_by(steps, "=back-to-cursor")
            if ui_mode(current) == "ring":
                print("ensure_cursor_mode：指令環上找不到待機那一項",
                      file=sys.stderr)
                return False
            continue
        if mode in ESCAPABLE:
            seq, current = send("esc", max(steps, 3_000_000))
            report(seq, "esc", current, f" back-to-cursor(from {mode})")
            continue
        if mode == "dialogue":
            # 升級訊息與事件台詞。等它不會自己走，要送 enter；但緩衝區還有鍵就
            # 別再送，否則多的鍵會被下一個介面吃掉。
            key = "" if current.get("kbd_pending", 0) > 0 else "enter"
            seq, current = send(key, max(steps, 3_000_000))
            report(seq, key, current, " back-to-cursor(dialogue)")
            continue
        seq, current = send("", steps)
        report(seq, "", current, f" back-to-cursor(from {mode})")
    return ui_mode(state()) == "cursor"


def load_map_cost_grid(map_index):
    """讀重製端 `remake/assets/maps/map{N}/map.json` 的移動成本格（99 不可通行）。

    只拿來排候選格的順序，走不走得到仍由原版裁決（送 enter 看介面）。
    """
    # dosgolem_oracle.sh 把 remake/assets/maps 唯讀掛在 /maps；主機上直接跑就用 repo 路徑。
    for path in (os.path.join(MAPS, f"map{int(map_index)}", "map.json"),
                 os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "remake", "assets", "maps",
                              f"map{int(map_index)}", "map.json")):
        if os.path.isfile(path):
            break
    else:
        return None
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
    w, h, cost = int(data["w"]), int(data["h"]), data["cost"]
    if len(cost) != w * h:
        return None
    return w, h, cost


def reachable_cells(grid, current, origin, budget):
    """依 0x145CD／0x4E040 的規則估可走到的格：敵格不可進（0x40）、敵格的四鄰
    進了預算歸零（0x80，可停）、同組占位格可穿不可停、地形成本逐格扣。

    回 {格: 剩餘預算}。這是驅動器自己的模型，不是原版的可達集合；用它排序候選格，
    每一格仍要送 enter 由原版裁決。
    """
    w, h, cost = grid
    enemies = {(u["x"], u["y"]) for u in side(current, ENEMY_CAMP)}
    corpses = occupied_cells(current) - {(u["x"], u["y"]) for u in current.get("units", [])
                                         if u.get("hp", 0) > 0}
    blocked = enemies | corpses
    zoc = set()
    for ex, ey in enemies:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            zoc.add((ex + dx, ey + dy))
    allies = {(u["x"], u["y"]) for u in side(current, ALLY_CAMP)} - {origin}
    best = {origin: budget}
    frontier = [(origin, budget)]
    while frontier:
        (x, y), remain = frontier.pop()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if nx < 0 or ny < 0 or nx >= w or ny >= h or (nx, ny) in blocked:
                continue
            step = int(cost[ny * w + nx])
            if step >= 99 or step > remain:
                continue
            left = remain - step
            if (nx, ny) in zoc:
                left = 0
            if left <= best.get((nx, ny), -1):
                continue
            best[(nx, ny)] = left
            frontier.append(((nx, ny), left))
    return {cell: left for cell, left in best.items() if cell != origin and cell not in allies}


def route_costs_to_goal(grid, current, goal):
    """第29章READY候選排序：真實地形與障礙的剩餘成本，原版仍裁決每次移動。"""
    w, h, cost = grid
    if not (0 <= goal[0] < w and 0 <= goal[1] < h) or cost[goal[1] * w + goal[0]] >= 99:
        raise SystemExit("route_cost：目標不在可通行地圖內")
    # 未來可由正常戰鬥清出通道；全域潛勢只算地形，當回合的
    # reachable_cells仍排除占用及ZOC，原版Enter裁決每一步。
    best = {goal: 0}
    queue = [(0, goal)]
    while queue:
        distance_left, cell = heapq.heappop(queue)
        if distance_left != best[cell]:
            continue
        # 反向走到前一格時，正向要支付的是目前這格的進入成本。
        candidate_cost = distance_left + int(cost[cell[1] * w + cell[0]])
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            prior = (cell[0] + dx, cell[1] + dy)
            if not (0 <= prior[0] < w and 0 <= prior[1] < h):
                continue
            if cost[prior[1] * w + prior[0]] >= 99 or candidate_cost >= best.get(prior, float("inf")):
                continue
            best[prior] = candidate_cost
            heapq.heappush(queue, (candidate_cost, prior))
    return best


def toward_candidates(spec, current, origin):
    """`toward` 模式的候選格：移動力內、依「到目標的距離」排序，最多 max_tries 個。

    有地圖成本格就用 reachable_cells 過濾；沒有就退回曼哈頓距離環（和 engage 一樣猜）。
    `stop_distance` 讓單位停在離目標至少這麼遠的格（分兩回合踏格用）。
    """
    goal = tuple(spec["toward"])
    mv = int(spec.get("mv", 6))
    stop = int(spec.get("stop_distance", 0))
    tries = int(spec.get("max_tries", 6))
    grid = load_map_cost_grid(spec["map"]) if "map" in spec else None
    if spec.get("route_cost"):
        if grid is None:
            raise SystemExit("route_cost：缺少地圖成本來源")
        costs = route_costs_to_goal(grid, current, goal)
        cells = reachable_cells(grid, current, origin, mv)
        here = costs.get(origin, float("inf"))
        ranked = sorted((c for c in cells if costs.get(c, float("inf")) < here
                         and distance(c, goal) >= stop),
                        key=lambda c: (costs[c], -cells[c], c))
        return ranked[:tries]
    if grid is not None:
        cells = reachable_cells(grid, current, origin, mv)
        ranked = sorted(cells, key=lambda c: (distance(c, goal), -cells[c], c))
    else:
        occupied = occupied_cells(current)
        ranked = sorted(
            (c for c in ((origin[0] + dx, origin[1] + dy)
                         for dx in range(-mv, mv + 1) for dy in range(-mv, mv + 1))
             if c[0] >= 0 and c[1] >= 0 and c != origin and c not in occupied
             and distance(c, origin) <= mv),
            key=lambda c: (distance(c, goal), distance(c, origin), c))
    ranked = [c for c in ranked if distance(c, goal) >= stop]
    here = distance(origin, goal)
    ranked = [c for c in ranked if distance(c, goal) < here]
    return ranked[:tries]


def use_self_restore_item(unit_index, raw_slot, item_id, steps):
    """以正常物品介面自用回復品；READY見fd2_turn_event56_20261015.json。"""
    current = state()
    units = [u for u in current.get("units", []) if u.get("index") == unit_index]
    if len(units) != 1 or units[0].get("camp") != ALLY_CAMP:
        return False
    unit = units[0]
    raw = bytes.fromhex(unit.get("raw_hex", ""))
    if (len(raw) != 80 or type(raw_slot) is not int or not 0 <= raw_slot < 8
            or item_id != 195 or raw[0x0a + raw_slot * 2] & 0x80
            or raw[0x0b + raw_slot * 2] != item_id or ui_mode(current) != "ring"):
        print("use_item：raw槽、物品或指令環來源不符", file=sys.stderr)
        return False
    before_hp = unit["hp"]
    if not 0 < before_hp < int.from_bytes(raw[0x42:0x44], "little"):
        print("use_item：沒有需要回復的我方HP", file=sys.stderr)
        return False
    occupied = [s for s in range(8) if not raw[0x0a + 2*s] & 0x80]
    item_offset = 0x0a + 2 * raw_slot
    expected_inventory = raw[0x0a:item_offset] + raw[item_offset+2:0x1a] + b"\x80" + raw[0x19:0x1a]
    for key in ("right", "enter"):
        seq, current = send(key, max(steps, 5_000_000))
        report(seq, key, current, " use_item=open-grid")
    if wait_mode({"grid"}, steps) != "grid":
        return False
    for key in ("up", "enter"):
        seq, current = send(key, max(steps, 5_000_000))
        report(seq, key, current, " use_item=open-panel")
    for _ in range(40):
        chain = current.get("input_chain", [])
        if "0x1BA37" in chain and "0x1B961" in chain:
            break
        seq, current = send("", max(steps, 3_000_000))
    else:
        print("use_item：未到caller-owned物品面板", file=sys.stderr)
        return False
    for _ in range(occupied.index(raw_slot)):
        seq, current = send("down", max(steps, 3_000_000))
        report(seq, "down", current, " use_item=select-slot")
    seq, current = send("enter", max(steps, 5_000_000))
    report(seq, "enter", current, " use_item=confirm-slot")
    if wait_mode({"target"}, steps) != "target":
        return False
    if not do_goto({"goto": [unit["x"], unit["y"]], "steps": steps, "max": 80}):
        return False
    seq, current = send("enter", max(steps, 5_000_000))
    report(seq, "enter", current, " use_item=confirm-self")
    for _ in range(100):
        found = [u for u in current.get("units", []) if u.get("index") == unit_index]
        if len(found) == 1:
            after = found[0]
            after_raw = bytes.fromhex(after.get("raw_hex", ""))
            if (len(after_raw) == 80 and after["hp"] > before_hp
                    and after_raw[0x0a:0x1a] == expected_inventory and acted(after)
                    and ui_mode(current) == "cursor"):
                log_action("item_use", current, index=unit_index,
                           at=[after["x"], after["y"]], slot=raw_slot,
                           item_id=item_id, hp_before=before_hp, hp_after=after["hp"])
                return True
        seq, current = send("", max(steps, 3_000_000))
        report(seq, "", current, " use_item=finish")
    print("use_item：沒有完整回復、消耗與行動完成收據", file=sys.stderr)
    return False


def do_move_unit(command):
    """把一個我方單位走到指定格，然後待機。

    ``{"move_unit": {"from": [x, y], "to": [x, y]}}``。和 `engage` 走同一套介面
    模式門檻：選取後介面要是 target（選移動格）、確認後要進 ring（原版走完就開
    指令環）；目的格走不到（超出移動力、被佔、地形不通）時介面留在 target，這裡
    直接回報失敗、不換格——呼叫者要的是「這一格」，不是「附近某一格」（第七章
    格子事件只掛在六個特定格上）。到了之後只待機不攻擊，也不看射程。

    `to_any` 依序試多個格；`toward` 給一個目標格，由 toward_candidates 依地圖成本格
    與當下敵我位置挑「最靠近目標又走得到」的格來試（分回合逼近事件格用）。
    """
    spec = command["move_unit"]
    if "from_index" in spec:
        # 依記錄索引找單位（前一回合走到哪一格不一定，索引不變）。
        found = [u for u in (state().get("units") or [])
                 if u.get("index") == int(spec["from_index"]) and u.get("hp", 0) > 0]
        if not found:
            print(f"move_unit：記錄 {spec['from_index']} 沒有存活單位", file=sys.stderr)
            return False
        ux, uy = int(found[0]["x"]), int(found[0]["y"])
    else:
        ux, uy = spec["from"]
    targets = [tuple(spec["to"])] if "to" in spec else [tuple(cell) for cell in spec.get("to_any", [])]
    if "toward" in spec:
        targets = toward_candidates(spec, state(), (ux, uy))
        print(f"move_unit ({ux},{uy}) toward {tuple(spec['toward'])}：候選 {targets}", flush=True)
        if not targets and not spec.get("stay_if_blocked", False):
            print("move_unit：toward 找不到比原地更靠近目標的候選格", file=sys.stderr)
            return False
    if not targets and not spec.get("stay_if_blocked", False):
        print("move_unit：要有 to、to_any 或 toward", file=sys.stderr)
        return False
    stay_if_blocked = bool(spec.get("stay_if_blocked", False))
    steps = int(command.get("steps", 2_000_000))
    if not resume_battle(int(command.get("cutscene_steps", 5_000_000)),
                         int(command.get("cutscene_max", 30))):
        print("move_unit：目前不在戰場（過場推不回來）", file=sys.stderr)
        return False
    if not ensure_cursor_mode(max(steps, int(command.get("cursor_steps", 5_000_000))),
                              int(command.get("cursor_wait", 80))):
        print(f"move_unit ({ux},{uy})：介面退不回地圖游標（目前 {ui_mode(state())}）",
              file=sys.stderr)
        return False
    current = state()
    unit = unit_at(current, ux, uy)
    if unit is None or unit.get("camp") != ALLY_CAMP:
        print(f"move_unit ({ux},{uy}) 沒有我方存活單位", file=sys.stderr)
        return False
    if acted(unit):
        print(f"move_unit ({ux},{uy}) 本回合已行動，跳過", flush=True)
        return True
    if paralyzed(unit):
        print(f"move_unit ({ux},{uy}) raw +0x26 非零，跳過麻痺單位", flush=True)
        return True
    started_round = measure(current, "round")
    if not do_goto({"goto": [ux, uy], "steps": steps, "max": command.get("max", 80)}):
        return False
    seq, current = send("enter", steps)
    report(seq, "enter", current, " move_unit=select")
    log_action("select", current, at=[ux, uy], fig=unit.get("fig"),
               identity=unit.get("identity"), index=unit.get("index"), hp=unit.get("hp"))
    mode = wait_mode({"target", "ring", "system"}, steps)
    if mode != "target":
        if mode == "system":
            seq, current = send("esc", max(steps, 3_000_000))
            report(seq, "esc", current, " move_unit=select-missed")
        print(f"move_unit ({ux},{uy}) 選取之後介面是 {mode}，不是移動格選擇", file=sys.stderr)
        return False
    tx = ty = None
    for cell in targets:
        cx, cy = cell
        if not do_goto({"goto": [cx, cy], "steps": steps, "max": command.get("max", 80)}):
            return False
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, f" move_unit=move->({cx},{cy})")
        if wait_mode({"ring"}, steps) == "ring":
            tx, ty = cx, cy
            break
            print(f"move_unit ({ux},{uy})→({cx},{cy}) 移動被拒絕（介面 {ui_mode(state())}，沒進指令環）"
              + ("，換下一個候選格" if cell is not targets[-1] else ""), flush=True)
    if tx is None:
        if not stay_if_blocked:
            print(f"move_unit ({ux},{uy}) 候選格 {targets} 全被拒絕", file=sys.stderr)
            return False
        # 候選格都走不到：回自己那一格原地待機，讓回合推得動（和 engage 的 stay-put 一樣）。
        if not do_goto({"goto": [ux, uy], "steps": steps, "max": 40}):
            return False
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, " move_unit=stay-put")
        if wait_mode({"ring"}, steps) != "ring":
            print(f"move_unit ({ux},{uy}) 原地確認也沒進指令環（介面 {ui_mode(state())}）", file=sys.stderr)
            return False
        tx, ty = ux, uy
        print(f"move_unit ({ux},{uy}) 候選格 {targets} 全被拒絕，原地待機", flush=True)
        log_action("stay", state(), at=[ux, uy])
    else:
        moved = unit_at(state(), tx, ty)
        if moved is None or moved.get("index") != unit.get("index"):
            print(f"move_unit ({ux},{uy})→({tx},{ty}) 指令環開了但單位陣列裡 ({tx},{ty}) 不是這個單位",
                  file=sys.stderr)
            return False
        log_action("move", state(), frm=[ux, uy], to=[tx, ty])
    if "use_item_slot" in spec:
        return use_self_restore_item(unit["index"], spec["use_item_slot"],
                                     spec.get("use_item_id"), steps)
    current = stand_by(steps, f"=({tx},{ty})")
    if ui_mode(current) == "ring":
        print(f"move_unit ({tx},{ty}) 待機失敗，指令環上找不到待機那一項", file=sys.stderr)
        return False
    log_action("wait", current, at=[tx, ty])
    for _ in range(int(command.get("finish_wait", 90))):
        current = state()
        if measure(current, "round") > started_round:
            return True
        mode = ui_mode(current)
        if mode == "cursor":
            return True
        if mode == "treasure":
            key = "" if current.get("kbd_pending", 0) > 0 else "enter"
            seq, current = send(key, max(steps, 3_000_000))
            report(seq, key, current, " move_unit=finish-treasure")
            continue
        if mode == "dialogue":
            maybe_dialogue_probe(current, command)
            key = "" if current.get("kbd_pending", 0) > 0 else "enter"
            seq, current = send(key, max(steps, 3_000_000))
            report(seq, "enter", current, " move_unit=finish-dialogue")
            continue
        seq, current = send("", max(steps, 3_000_000))
        report(seq, "", current, " move_unit=finish-wait")
    print(f"move_unit ({tx},{ty}) 收尾之後介面停在 {ui_mode(state())}", file=sys.stderr)
    return False


def engage_candidate_cells(command, current, unit, origin, target_index=None):
    """明示選項才讀原版raw移動預算／地形模型；每格仍由正常Enter裁決。"""
    movement = int(command.get("typical_move", 6))
    if "native_move_budget" in command and type(command["native_move_budget"]) is not bool:
        raise SystemExit("native_move_budget只接受布林值")
    if command.get("native_move_budget"):
        try:
            raw = bytes.fromhex(unit.get("raw_hex", ""))
        except ValueError as error:
            raise SystemExit("native_move_budget缺完整原版raw來源") from error
        if len(raw) != 80 or raw[0x3b] == 0:
            raise SystemExit("native_move_budget缺完整原版raw或正移動預算")
        movement = raw[0x3b]
    cells = engage_targets(current, origin, movement, MOVE_SPAN.get(unit_key(unit)), target_index)
    if "candidate_map" in command:
        map_index = command["candidate_map"]
        if type(map_index) is not int or not 0 <= map_index <= 32:
            raise SystemExit("candidate_map超出原始map0..32")
        grid = load_map_cost_grid(map_index)
        if grid is None:
            raise SystemExit("candidate_map缺少既有地形成本來源")
        estimated = reachable_cells(grid, current, origin, movement)
        cells = [cell for _, cell in sorted(enumerate(cells), key=lambda row: (row[1] not in estimated, row[0]))]
    return cells[:int(command.get("tries", 14))]


def do_engage(command):
    """選取一個我方單位，推進到能打的位置，打得到就打，打不到就待機。

    每一步都用 `input_chain` 的介面模式驗證，不用「座標變了沒」推測：

    - 選取成功 → 介面從 cursor 變成 target（選移動格）。
    - 移動成功 → 介面變成 ring（原版移動完就開指令環）。移動被拒絕時介面會留在
      target，這比比對座標可靠——座標比對分不出「沒走成」與「走到別處」。
    - ring 上：攻擊是直接 enter（預設就是攻擊，確認後游標自動跳到可打的敵人），
      待機是 down 再 enter（↑0 攻擊／←1 法術／→2 物品／↓3 待機）。
    """
    spec = command["engage"]
    target_index = None
    if isinstance(spec, dict):
        if (set(spec) != {"from_index", "target_index"}
                or any(type(value) is not int for value in spec.values())):
            print("engage：索引控制需要from_index／target_index", file=sys.stderr)
            return False
        units = state().get("units", [])
        actors = [u for u in units if u.get("index") == spec["from_index"] and u.get("camp") == ALLY_CAMP and u.get("hp", 0) > 0]
        targets = [u for u in units if u.get("index") == spec["target_index"] and u.get("camp") == ENEMY_CAMP and u.get("hp", 0) > 0]
        if len(actors) != 1 or len(targets) != 1:
            print("engage：索引沒有唯一活躍來源／目標", file=sys.stderr)
            return False
        ux, uy = actors[0]["x"], actors[0]["y"]
        target_index = spec["target_index"]
    else:
        ux, uy = spec
    steps = int(command.get("steps", 2_000_000))
    # 分桶之後每個距離兩格，移動力 6 就是 12 格；預算少於這個數就試不到近的那幾桶，
    # 而走不動的單位偏偏只有近格走得到。
    tries = int(command.get("tries", 14))
    reach = int(command.get("reach", 2))
    if not resume_battle(int(command.get("cutscene_steps", 5_000_000)),
                         int(command.get("cutscene_max", 30))):
        print("engage：目前不在戰場（過場推不回來）", file=sys.stderr)
        return False
    if not ensure_cursor_mode(max(steps, int(command.get("cursor_steps", 5_000_000))),
                              int(command.get("cursor_wait", 80))):
        print(f"engage ({ux},{uy})：介面退不回地圖游標（目前 {ui_mode(state())}）",
              file=sys.stderr)
        return False
    current = state()
    unit = unit_at(current, ux, uy)
    if unit is None:
        print(f"engage ({ux},{uy}) 沒有存活單位", file=sys.stderr)
        return False
    if unit.get("camp") != ALLY_CAMP:
        print(f"engage ({ux},{uy}) 不是我方單位（camp={unit.get('camp')}）", file=sys.stderr)
        return False
    if acted(unit):
        print(f"engage ({ux},{uy}) 本回合已行動，跳過", flush=True)
        return True
    if paralyzed(unit):
        print(f"engage ({ux},{uy}) raw +0x26 非零，跳過麻痺單位", flush=True)
        return True
    started_round = measure(current, "round")
    if not do_goto({"goto": [ux, uy], "steps": steps, "max": command.get("max", 80)}):
        return False

    seq, current = send("enter", steps)
    report(seq, "enter", current, " engage=select")
    log_action("select", current, at=[ux, uy], fig=unit.get("fig"),
               identity=unit.get("identity"), index=unit.get("index"), hp=unit.get("hp"))
    mode = wait_mode({"target", "ring", "system"}, steps)
    if mode == "system":
        # 這一格沒有可選單位（走到之後被打死、或本來就選不了），enter 開了系統
        # 選單。退出去，把這個單位交給下一輪。
        seq, current = send("esc", max(steps, 3_000_000))
        report(seq, "esc", current, " engage=select-missed")
        print(f"engage ({ux},{uy}) 選取時開的是系統選單，這一格不是可選單位", flush=True)
        return False
    if mode != "target":
        print(f"engage ({ux},{uy}) 選取之後介面是 {mode}，不是移動格選擇",
              file=sys.stderr)
        return False

    moved_to = (ux, uy)
    standing = [e for e in side(current, ENEMY_CAMP)
                if distance((e["x"], e["y"]), (ux, uy)) <= reach
                and (target_index is None or e.get("index") == target_index)]
    candidates = [] if standing else engage_candidate_cells(
        command, current, unit, (ux, uy), target_index)
    if standing:
        # 已經站在射程內就原地確認，不必再走。
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, " engage=stay-in-reach")
        log_action("stay", current, at=[ux, uy])
    for cell in candidates:
        if not do_goto({"goto": list(cell), "steps": steps, "max": 80}):
            continue
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, f" engage=move->{cell}")
        if wait_mode({"ring"}, steps) == "ring":
            moved_to = cell
            MOVE_SPAN[unit_key(unit)] = distance(cell, (ux, uy))
            log_action("move", state(), frm=[ux, uy], to=list(cell))
            break
        print(f"  移動到 {cell} 被拒絕（介面沒進指令環），換下一個候選格", flush=True)
    mode = wait_mode({"ring"}, steps)
    if mode != "ring":
        # 候選格一個都走不到：四周被自己人或敵人佔滿、或地形不通。第二關第 7 回合
        # (13,12) 就是這樣。這不是錯誤，中止整場更不對——回到單位自己那一格原地
        # 確認，讓它把行動結束掉，回合才推得動。
        if do_goto({"goto": [ux, uy], "steps": steps, "max": 40}):
            seq, current = send("enter", max(steps, 5_000_000))
            report(seq, "enter", current, " engage=stay-put")
            mode = wait_mode({"ring"}, steps)
            if mode == "ring":
                print(f"engage ({ux},{uy}) 走不到任何落腳格，原地行動", flush=True)
                moved_to = (ux, uy)
                log_action("stay", state(), at=[ux, uy])
    if mode != "ring":
        print(f"engage ({ux},{uy}) 走完之後介面是 {mode}，指令環沒開", file=sys.stderr)
        return False

    in_reach = [e for e in side(current, ENEMY_CAMP)
                if distance((e["x"], e["y"]), moved_to) <= reach
                and (target_index is None or e.get("index") == target_index)]
    if in_reach:
        before_hp = sum(e.get("hp", 0) for e in side(state(), ENEMY_CAMP))
        before_count = len(side(state(), ENEMY_CAMP))
        # 指令環的目前選項不一定是攻擊（第四章 r2：悠妮的環直接 enter 開的是法術清單）。
        # 先送 up 把攻擊選明，enter 之後不是進 target 就 esc 退回指令環改待機。
        seq, current = send("up", steps)
        report(seq, "up", current, " engage=ring-pick-attack")
        seq, current = send("enter", max(steps, 5_000_000))
        report(seq, "enter", current, " engage=ring-attack")
        if wait_mode({"target"}, steps) != "target":
            mode = ui_mode(state())
            print(f"engage {moved_to} 指令環 enter 之後是 {mode} 不是攻擊目標，退回後改待機",
                  flush=True)
            if mode in ESCAPABLE - {"ring", "target"}:
                seq, current = send("esc", max(steps, 3_000_000))
                report(seq, "esc", current, f" engage=not-attack({mode})")
            current = stand_by(steps, f"={moved_to}")
            if ui_mode(current) == "ring":
                print(f"engage {moved_to} 待機失敗，指令環上找不到待機那一項", file=sys.stderr)
                return False
            log_action("wait", current, at=list(moved_to))
            in_reach = None
    if in_reach:
        # 攻擊確認前的那一格：游標停在原版自動挑的目標上，亂數字組也還沒被這一擊消耗。
        if target_index is not None:
            chosen = next((u for u in side(state(), ENEMY_CAMP) if u.get("index") == target_index), None)
            if chosen is None or not do_goto({"goto": [chosen["x"], chosen["y"]], "steps": steps, "max": 80}):
                return False
        armed = state()
        armed_view = armed.get("view", {}) or {}
        target_cell = [int(armed_view.get("cursor_x", -1)), int(armed_view.get("cursor_y", -1))]
        target_unit = unit_at(armed, *target_cell)
        seq, current = send("enter", max(steps, 10_000_000))
        report(seq, "enter", current, " engage=strike")
        log_action("attack", armed, frm=list(moved_to), target=target_cell,
                   target_hp_before=(target_unit or {}).get("hp"),
                   actor_hp_before=(unit_at(armed, *moved_to) or {}).get("hp"))
        current = settle(int(command.get("strike_steps", 10_000_000)),
                         int(command.get("strike_settle", 14)))
        if not in_battle(current):
            print(f"engage {moved_to} 攻擊後離開戰場（可能敵方全滅或觸發過場）",
                  flush=True)
            return True
        after = side(current, ENEMY_CAMP)
        print(f"engage：{moved_to} 敵方總 HP {before_hp}→"
              f"{sum(e.get('hp', 0) for e in after)}、存活 {before_count}→{len(after)}",
              flush=True)
        log_action("attack_result", current, frm=list(moved_to), target=target_cell,
                   target_hp_after=(unit_at(current, *target_cell) or {}).get("hp", 0),
                   actor_hp_after=(unit_at(current, *moved_to) or {}).get("hp", 0),
                   enemy_total_hp_before=before_hp,
                   enemy_total_hp_after=sum(e.get("hp", 0) for e in after),
                   enemy_alive_before=before_count, enemy_alive_after=len(after))
    elif in_reach is not None:
        # 打不到人就待機。**不能用 esc**：esc 在指令環上是「取消這次行動」，原版
        # 會把單位送回移動前那一格——實測走到 (17,15) 開了指令環，送 esc 之後單位
        # 回到 (20,14)，推進整個作廢。第一關看不出來，因為那裡每個單位走一步就
        # 接敵，幾乎不會走到這個分支。
        print(f"engage 走到 {moved_to} 但射程 {reach} 內沒有敵人，改待機",
              flush=True)
        current = stand_by(steps, f"={moved_to}")
        if ui_mode(current) == "ring":
            print(f"engage {moved_to} 待機失敗，指令環上找不到待機那一項",
                  file=sys.stderr)
            return False
        log_action("wait", current, at=list(moved_to))

    # 收尾只做清理：把介面退回地圖游標，讓下一個單位從已知狀態開始。
    #
    # 不再檢查 record `+5` bit7。它在好幾種情況下都不成立：本回合最後一個單位行動完
    # 會立刻換手、新回合把整批清零；攻擊接的升級對白結束前還沒寫上去；打不到人而
    # 退出指令環的單位根本沒行動過。改由 sweep 自己記「這一輪處理過誰」。
    # 收尾預算要夠一段演出加一輪敵方回合。第二關第 3 回合一次攻擊觸發了增援
    # （敵方 9→15），演出期間介面一直是 unknown；預算 30 格等不完就判成「收尾
    # 之後介面停在 unknown」而中止，其實只是還沒播完。
    for _ in range(int(command.get("finish_wait", 90))):
        current = state()
        if measure(current, "round") > started_round:
            print(f"engage {moved_to} 完成，回合已由 {started_round} 推進到 "
                  f"{measure(current, 'round')}", flush=True)
            return True
        mode = ui_mode(current)
        if mode == "cursor":
            return True
        if mode == "record_question" and command.get("finish_ui") == "record_question":
            return True
        if mode in {"ending", "ending_terminal"} and command.get("finish_ui") == "ending":
            return True
        if mode == "town":
            # 打完最後一個敵人之後勝利演出會一路播到戰後城鎮。那是這一場結束，
            # 不是收尾失敗——原本回報「收尾之後介面停在 town」而中止，序列後面
            # 的存檔就沒跑到，整場的進度也跟著沒了。
            print(f"engage {moved_to} 之後已經進到戰後城鎮，這一場結束", flush=True)
            return True
        if mode == "treasure":
            key = "" if current.get("kbd_pending", 0) > 0 else "enter"
            seq, current = send(key, max(steps, 3_000_000))
            report(seq, key, current, " engage=finish-treasure")
            continue
        if mode == "dialogue":
            maybe_dialogue_probe(current, command)
            key = "" if current.get("kbd_pending", 0) > 0 else "enter"
            seq, current = send(key, max(steps, 3_000_000))
            report(seq, key, current, " engage=finish-dialogue")
            continue
        if mode == "ring":
            # 停在指令環代表待機沒選中（單位開的是指令 grid，esc 只退得回這裡）。
            # 先再試一次待機；真的選不到就用 esc 取消這個單位的行動——它會退回移動
            # 前那一格，這一回合等於沒動，但整場還跑得下去。中止要留給「介面停在
            # 猜不出來的狀態」，不是「某個單位的指令環長得跟別人不一樣」。
            current = stand_by(steps, f"={moved_to}=finish")
            if ui_mode(current) != "ring":
                continue
            print(f"engage {moved_to} 待機選不中，取消這個單位的行動", flush=True)
            seq, current = send("esc", max(steps, 3_000_000))
            report(seq, "esc", current, " engage=give-up")
            log_action("cancel", current, at=list(moved_to))
            settle(steps, 3)
            continue
        if mode in ESCAPABLE:
            seq, current = send("esc", max(steps, 3_000_000))
            report(seq, "esc", current, f" engage=finish-{mode}")
            continue
        seq, current = send("", max(steps, 15_000_000))
        report(seq, "", current, " engage=finish-wait")
    print(f"engage {moved_to} 收尾之後介面停在 {ui_mode(state())}", file=sys.stderr)
    return False


def empty_cell(current, near):
    """找一個沒有單位、離 near 最近的格，用來開系統選單。"""
    taken = occupied_cells(current)
    best, best_span = None, 1 << 30
    for dx in range(-6, 7):
        for dy in range(-6, 7):
            cell = (near[0] + dx, near[1] + dy)
            if cell[0] < 0 or cell[1] < 0 or cell in taken:
                continue
            span = abs(dx) + abs(dy)
            if span and span < best_span:
                best, best_span = cell, span
    return best


def end_turn(command):
    """開系統選單選 END 結束我方回合。

    單位各自待機之後原版有時會自己換手，但「有時」不夠：打不到人而待機的單位、
    推進到一半的單位，換手條件不一定成立，等回合推進會空等到預算用完。END 是既有
    收據走過的路徑（`ch01-phase-banner.jsonl`：在空地開面板、下三次、確認、再確認
    YES），用它收尾不必去猜換手條件。
    """
    steps = int(command.get("steps", 2_000_000))
    if not ensure_cursor_mode(max(steps, 5_000_000), int(command.get("cursor_wait", 80))):
        print("end_turn：介面退不回地圖游標", file=sys.stderr)
        return False
    current = state()
    view = current.get("view", {}) or {}
    cell = empty_cell(current, (int(view.get("cursor_x", 0)), int(view.get("cursor_y", 0))))
    if cell is None:
        print("end_turn：附近找不到空地開系統選單", file=sys.stderr)
        return False
    if not do_goto({"goto": list(cell), "steps": steps, "max": 40}):
        return False
    seq, current = send("enter", max(steps, 5_000_000))
    report(seq, "enter", current, " end-turn=open")
    # 這一格的 checkpoint 是玩家階段最後一張（系統選單剛開、單位都沒動）；YES 之後的
    # checkpoint 在第五章這種有友軍 NPC 的關卡已經是友軍在走了，verifier 借用時要拿這張。
    open_seq = seq
    if wait_mode({"system"}, steps) != "system":
        print(f"end_turn：空地上 enter 開的不是系統選單（{ui_mode(state())}）",
              file=sys.stderr)
        return False
    for _ in range(3):
        seq, current = send("down", steps)
        report(seq, "down", current, " end-turn=pick-END")
    seq, current = send("enter", max(steps, 5_000_000))
    report(seq, "enter", current, " end-turn=confirm")
    settle(steps, 4)
    seq, current = send("enter", max(steps, 5_000_000))
    report(seq, "enter", current, " end-turn=yes")
    log_action("end_turn", current, at=list(cell), before_seq=open_seq)
    return True


def command_options(command, name):
    """合併閉環命令的巢狀選項，巢狀值優先、頂層值維持相容。

    文件中的 JSONL 契約是 ``{"town_probe": {"moves": [...]}}``；早期實作卻只
    讀頂層欄位，導致合法計畫靜默退回預設方向。集中正規化後，舊式頂層 steps 與
    新式巢狀選項都能使用，且不再把 dict 本身誤當布林旗標。
    """
    options = dict(command)
    nested = command.get(name)
    if isinstance(nested, dict):
        options.update(nested)
    return options




def do_town_probe(command):
    """在戰間城鎮沿著給定的方向序列切建築，每一步按 enter 看進到哪裡。

    城鎮不是走動畫面。五棟建築排成一圈，`left` 把編號加一、`right` 減一、超出
    0..4 就繞回去，`up` 與 `down` 完全無效——先前「四個方向各走十幾步都留在城鎮」
    正是因為半數按鍵根本沒有意義，另外半數在原地繞圈。編號順序由原版決定：
    0 酒店、1 武器店、2 出口（出戰整備，通往下一關）、3 道具店、4 教會（存檔）。

    城鎮沒有可讀座標——`view` 的 cursor 是戰場用的，在城鎮不動——所以位置只能靠
    畫面右下角那塊標籤判讀。每一步都回報當時的介面，進了商店那類選單就 esc 退回
    城鎮，不會把後面的按鍵送進選單裡。

    這是探索用的：一次執行問出周圍有什麼，免得為了找一個入口重跑七十幾億指令。
    """
    command = command_options(command, "town_probe")
    moves = command.get("moves") or ["down", "right", "up", "left"]
    steps = int(command.get("steps", 8_000_000))
    found = []
    for index, move in enumerate(moves):
        seq, current = send(move, steps)
        report(seq, move, current, f" town-probe[{index}]")
        seq, current = send("enter", max(steps, 10_000_000))
        report(seq, "enter", current, f" town-probe[{index}]")
        current = settle(steps, int(command.get("probe_settle", 5)))
        mode = ui_mode(current)
        log_action("town_enter", current, probe_index=index, move=move, ui=mode)
        if mode != "town":
            found.append((index, move, mode))
            print(f"town_probe[{index}] 往 {move} 之後 enter → {mode}", flush=True)
            for _ in range(int(command.get("escape_max", 6))):
                if ui_mode(state()) == "town":
                    break
                seq, current = send("esc", max(steps, 5_000_000))
                report(seq, "esc", current, f" town-probe[{index}]=leave")
                current = settle(steps, 3)
                settle(steps, 3)
    print(f"town_probe 完成：{found or '每一步都還在城鎮的建築選擇上'}", flush=True)
    return True






STATE_DIR = os.environ.get("FD2_ORACLE_STATE", "")


def saved_files():
    """可寫覆蓋層目前有哪些檔。存檔成不成功看這裡，不用猜畫面。"""
    if not STATE_DIR or not os.path.isdir(STATE_DIR):
        return set()
    return {name.upper() for name in os.listdir(STATE_DIR)}


def save_fingerprint():
    """覆蓋層裡每個檔的大小與內容雜湊。

    第二關以後覆蓋層本來就有一份 FD2.SAV（是上一關的續跑點載進來的），所以
    「多出一個檔」這個判準只在第一次成立。之後要看的是**內容變了沒**。
    """
    if not STATE_DIR or not os.path.isdir(STATE_DIR):
        return {}
    marks = {}
    for name in os.listdir(STATE_DIR):
        path = os.path.join(STATE_DIR, name)
        if not os.path.isfile(path):
            continue
        with open(path, "rb") as handle:
            marks[name.upper()] = (os.path.getsize(path),
                                   hashlib.sha256(handle.read()).hexdigest())
    return marks


def successful_save_writes(current, name="FD2.SAV"):
    """計數 oracle 已觀測到、且 DOS 回報成功的指定檔案寫入。

    只看 checkpoint 內由原版 DOS ``AH=40h`` 產生的事件；mtime 與畫面文字都不算。
    path 只比 DOS basename 且忽略大小寫，避免原版路徑前綴或 FAT 大小寫造成假差異。
    """
    want = name.replace("\\", "/").rsplit("/", 1)[-1].upper()
    count = 0
    for call in current.get("dos_file_calls", []):
        path = str(call.get("path", "")).replace("\\", "/").rsplit("/", 1)[-1]
        if (call.get("op") == "write" and path.upper() == want and
                call.get("handled") is True and not call.get("carry") and
                int(call.get("written_bytes", 0)) > 0):
            count += 1
    return count


def do_town_save(command):
    """在城鎮的酒店存檔，建立下一關的續跑點。

    打完一關進城鎮之後跑這個：`enter` 進目前那一棟（載入或戰後都停在 0 號酒店）、
    `right` 一次切到第二個圖示、`enter`、再 `enter` 確認，畫面回「記錄儲存完畢！」。
    判準是覆蓋層裡 `FD2.SAV` 的內容雜湊變了沒——第二關以後覆蓋層本來就有一份
    （上一關的續跑點載進來的），「多出一個檔」不再成立。

    存不成功就失敗收場。默默往下走會讓下一輪從舊存檔起跑，而 log 看起來完全正常。
    """
    steps = int(command.get("steps", 10_000_000))
    slot = int(command.get("slot", 0))
    if slot < 0 or slot > 3:
        raise SystemExit(f"town_save 槽號超出 0..3：{slot}")
    before = save_fingerprint()
    before_writes = successful_save_writes(state())
    print(f"town_save：存檔前 {sorted(before) or '（空）'}", flush=True)
    for note, key in (("open", "enter"), ("service", "right"),
                      ("pick", "enter")):
        seq, current = send(key, max(steps, 20_000_000))
        report(seq, key, current, f" town-save={note}")
        settle(steps, int(command.get("settle", 4)))
    for index in range(slot):
        seq, current = send("down", max(steps, 5_000_000))
        report(seq, "down", current, f" town-save=slot-{index + 1}")
        settle(steps, int(command.get("slot_settle", 2)))
    seq, current = send("enter", max(steps, 20_000_000))
    report(seq, "enter", current, f" town-save=confirm-slot-{slot}")
    settle(steps, int(command.get("settle", 4)))
    after = save_fingerprint()
    changed = [name for name, mark in after.items() if before.get(name) != mark]
    after_writes = successful_save_writes(state())
    if "FD2.SAV" not in changed and after_writes <= before_writes:
        print(f"town_save：FD2.SAV 沒有變，且沒有成功 DOS 寫入收據"
              f"（變的是 {changed or '（沒有）'}）", file=sys.stderr)
        return False
    if "FD2.SAV" in changed:
        proof = "內容雜湊已更新"
    else:
        proof = f"內容相同；成功 DOS 寫入 {after_writes - before_writes} 次"
    print(f"town_save：FD2.SAV 已寫入，大小 {after['FD2.SAV'][0]}（{proof}）",
          flush=True)
    log_action("town_save", state(), slot=int(command.get("slot", 0)),
               save_sha256=after["FD2.SAV"][1], proof=proof)
    # 退回城鎮，讓後面的建築切換從已知狀態開始。
    for _ in range(int(command.get("escape_max", 4))):
        if ui_mode(state()) == "town":
            break
        seq, current = send("esc", max(steps, 10_000_000))
        report(seq, "esc", current, " town-save=leave")
        settle(steps, 3)
    return True


def do_preparation_save(command):
    """#125：非城鎮記錄問題 YES→四槽→保存→ESC→選人，全程正常按鍵。"""
    slot = int(command.get("slot", 0))
    steps = int(command.get("steps", 10_000_000))
    if slot not in range(4):
        raise SystemExit(f"preparation_save 槽號超出0..3：{slot}")
    current = state()
    if (current.get("exe_sha256") !=
            "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f" or
            ui_mode(current) != "record_question" or current.get("kbd_pending", 0)):
        return False
    before_seq = current.get("control_seq")
    before_writes = successful_save_writes(current)
    send("enter", max(steps, 20_000_000))
    if wait_mode({"record_slots"}, steps, int(command.get("max", 30))) != "record_slots":
        return False
    for _ in range(slot):
        send("down", max(steps, 5_000_000))
        settle(steps, 2)
        if ui_mode(state()) != "record_slots":
            return False
    current = settle(steps, int(command.get("settle", 4)))
    if ui_mode(current) != "record_slots":
        return False
    slots_seq = current.get("control_seq")
    log_action("mark", current, label="record_slots", ui="record_slots")
    send("enter", max(steps, 20_000_000))
    current = settle(steps, int(command.get("settle", 4)))
    after = save_fingerprint()
    written = successful_save_writes(current) - before_writes
    if (ui_mode(current) != "record_slots" or written <= 0 or
            after.get("FD2.SAV", (0,))[0] != 22987):
        return False
    log_action("preparation_save", current, slot=slot, before_seq=before_seq,
               slots_seq=slots_seq, save_sha256=after["FD2.SAV"][1],
               successful_write_count=written, proof="成功DOS寫入；保存後仍在四槽列表")
    send("esc", max(steps, 20_000_000))
    if wait_mode({"preparation"}, steps, int(command.get("max", 30))) != "preparation":
        return False
    current = settle(steps, int(command.get("exit_settle", 8)))
    if "0x31A2E" not in (current.get("input_chain") or []):
        return False
    log_action("mark", current, label="record_party_selection", ui="preparation")
    return True


def do_shop_probe(command):
    """進到店家（酒店／教會／商店）之後逐項按下去，看哪一項會寫出存檔。

    FD2 的存檔在酒店。店內是一排功能圖示，方向鍵移動選擇、enter 確認，但選中的是
    哪一個從狀態層看不出來——所以逐項試，用「可寫覆蓋層多了什麼檔」當判準：那是
    檔案系統層的事實，比讀畫面可靠。
    """
    command = command_options(command, "shop_probe")
    steps = int(command.get("steps", 8_000_000))
    move = command.get("move", "right")
    before = saved_files()
    print(f"shop_probe：起始覆蓋層檔案 {sorted(before) or '（空）'}", flush=True)
    for index in range(int(command.get("slots", 4))):
        if index:
            seq, current = send(move, steps)
            report(seq, move, current, f" shop-probe[{index}]")
        seq, current = send("enter", max(steps, 10_000_000))
        report(seq, "enter", current, f" shop-probe[{index}]")
        current = settle(steps, int(command.get("probe_settle", 6)))
        # 選了一項之後常接一段確認對白（「要住宿嗎」「要存檔嗎」）。先前一律 esc
        # 取消，所以永遠看不到它到底會不會寫檔。confirm 打開就按到底。
        if command.get("confirm", True):
            for _ in range(int(command.get("confirm_max", 4))):
                if ui_mode(state()) != "dialogue":
                    break
                seq, current = send("enter", max(steps, 8_000_000))
                report(seq, "enter", current, f" shop-probe[{index}]=confirm")
                settle(steps, 3)
        now = saved_files()
        if now - before:
            print(f"shop_probe[{index}]：覆蓋層多了 {sorted(now - before)}", flush=True)
            before = now
        else:
            print(f"shop_probe[{index}]：介面 {ui_mode(current)}，覆蓋層沒有新檔",
                  flush=True)
        # 退回店家主畫面再試下一項。
        for _ in range(int(command.get("escape_max", 4))):
            mode = ui_mode(state())
            if mode in {"shop", "town"}:
                break
            seq, current = send("esc", max(steps, 5_000_000))
            report(seq, "esc", current, f" shop-probe[{index}]=leave")
    return True




def do_shop_sell(command):
    """在戰間城鎮走進武器店賣掉第一位隊員的第一件物品，記成語意動作 ``shop_sell``。

    鍵序與 town-shop-ch06/13/27-e2 三份收據相同：left 到武器店（選項 1）、enter、
    right 切到出售、enter、enter 選第一位、enter 選第一件、enter YES、esc、esc 回城鎮。
    金幣前後值從 ``view.gold`` 讀，不解析存檔。
    """
    command = command_options(command, "shop_sell")
    steps = int(command.get("steps", 10_000_000))
    settle_count = int(command.get("settle", 6))
    if not town_seen(steps):
        print("shop_sell：目前不在城鎮", file=sys.stderr)
        return False
    before = state()
    gold_before = (before.get("view") or {}).get("gold")
    for key, note in (("left", "to-weapon-shop"), ("enter", "enter-shop"), ("right", "pick-sell"),
                      ("enter", "confirm-sell"), ("enter", "first-member"), ("enter", "first-item"),
                      ("enter", "yes")):
        seq, current = send(key, max(steps, 10_000_000))
        report(seq, key, current, f" shop-sell={note}")
        current = settle(steps, settle_count)
    current = settle(steps, int(command.get("after_settle", 10)))
    gold_after = (current.get("view") or {}).get("gold")
    for _ in range(int(command.get("escape_max", 4))):
        if ui_mode(state()) == "town":
            break
        seq, current = send("esc", max(steps, 10_000_000))
        report(seq, "esc", current, " shop-sell=leave")
        current = settle(steps, 4)
    log_action("shop_sell", state(), building=1, gold_before=gold_before, gold_after=gold_after,
               sold=(gold_after is not None and gold_before is not None and gold_after != gold_before))
    print(f"shop_sell：金幣 {gold_before}→{gold_after}", flush=True)
    return town_seen(steps)


def do_shop_buy(command):
    """在戰間城鎮走進道具店買清單第一件，給第一位收件人，記成語意動作 ``shop_buy``。

    重製端 native_shop_ui.go 的購買流程：店家選單預設選項 0（購買）→ 清單 enter 選
    第一件 → 確認視窗預設 YES → 收件人列表 enter 選第一位 → 成功動畫與扣款後回到清單；
    道具（item type >= 0x20）不問要不要裝備。``moves`` 是從目前建築切到道具店（選項 3）
    的方向鍵，預設假設從 0 號酒店出發。金幣前後值從 ``view.gold`` 讀；金幣沒變就是沒買成，
    由計畫決定要不要繼續（回 True，收據照實記 ``bought=false``）。
    """
    command = command_options(command, "shop_buy")
    steps = int(command.get("steps", 10_000_000))
    settle_count = int(command.get("settle", 6))
    if not town_seen(steps):
        print("shop_buy：目前不在城鎮", file=sys.stderr)
        return False
    for move in command.get("moves", ["left", "left", "left"]):
        seq, current = send(move, steps)
        report(seq, move, current, " shop-buy=move")
    before = state()
    gold_before = (before.get("view") or {}).get("gold")
    for key, note in (("enter", "enter-shop"), ("enter", "pick-buy"), ("enter", "first-good"),
                      ("enter", "yes"), ("enter", "first-recipient")):
        seq, current = send(key, max(steps, 10_000_000))
        report(seq, key, current, f" shop-buy={note}")
        current = settle(steps, settle_count)
    current = settle(steps, int(command.get("after_settle", 10)))
    gold_after = (current.get("view") or {}).get("gold")
    for _ in range(int(command.get("escape_max", 6))):
        if ui_mode(state()) == "town":
            break
        seq, current = send("esc", max(steps, 10_000_000))
        report(seq, "esc", current, " shop-buy=leave")
        current = settle(steps, 4)
    log_action("shop_buy", state(), building=3, gold_before=gold_before, gold_after=gold_after,
               bought=(gold_after is not None and gold_before is not None and gold_after != gold_before))
    print(f"shop_buy：金幣 {gold_before}→{gold_after}", flush=True)
    return town_seen(steps)


def do_secret_shop(command):
    """在城鎮切到指定建築後送祕密商店的功能鍵 chord，enter 進店，記成 ``secret_shop``。"""
    command = command_options(command, "secret_shop")
    steps = int(command.get("steps", 10_000_000))
    if not town_seen(steps):
        print("secret_shop：目前不在城鎮", file=sys.stderr)
        return False
    for move in command.get("moves") or []:
        seq, current = send(move, steps)
        report(seq, move, current, " secret-shop=move")
    chord = command.get("key", "ctrl-f5")
    seq, current = send(chord, steps)
    report(seq, chord, current, " secret-shop=chord")
    seq, current = send("enter", max(steps, 20_000_000))
    report(seq, "enter", current, " secret-shop=enter")
    current = settle(steps, int(command.get("settle", 8)))
    mode = ui_mode(current)
    log_action("secret_shop", current, moves=command.get("moves") or [], key=chord, ui=mode)
    print(f"secret_shop：{chord} 之後介面 {mode}", flush=True)
    return True


def do_sweep_round(command):
    """這一回合：讓打得到人的我方單位各打一次，然後用系統選單結束回合。

    打不到的單位不動它——推進之後要待機才算行動結束，而待機要在六格 command grid
    上選對格子，那從狀態層看不出來。

    挑單位不靠 record `+5` bit7：它在換手、升級對白與「退出指令環沒行動」這幾種
    情況下都不成立，會讓同一個單位被反覆選中。驅動端自己記得這一輪處理過誰，
    而且記的是 identity 不是座標——推進過的單位座標就變了，拿座標比對等於沒記。
    """
    steps = int(command.get("steps", 2_000_000))
    reach = int(command.get("reach", 2))
    span = int(command.get("typical_move", 6))
    handled = set()
    start_round = int((state().get("view") or {}).get("round", 0))
    for _ in range(int(command.get("max_units", 12))):
        if ui_mode(state()) == "town":
            print("sweep_round：已經在戰後城鎮，這一場結束", flush=True)
            return True
        if not resume_battle(int(command.get("cutscene_steps", 5_000_000)),
                             int(command.get("cutscene_max", 30))):
            print("sweep_round：離開戰場且推不回來，中止", file=sys.stderr)
            return False
        current = state()
        # 全員行動完原版會自動換手（0x13565）：最後一個 engage 回來時回合數已經進位，
        # 這一輪就結束了，不能再送 END——那會把新回合的玩家階段整個跳掉。
        # 用 "stop_on_auto_end": true 開啟；第四章的計畫沒有這個旗標，收據維持可重生。
        if command.get("stop_on_auto_end") and \
                int((current.get("view") or {}).get("round", 0)) > start_round:
            print(f"sweep_round：全員行動完已自動換手（{start_round}→"
                  f"{(current.get('view') or {}).get('round')}），不再送 END", flush=True)
            return True
        enemies = [(e["x"], e["y"]) for e in side(current, ENEMY_CAMP)]
        if not enemies:
            print("sweep_round：敵方已全滅", flush=True)
            return True
        skip = {int(i) for i in command.get("skip_indices", [])}
        pending = [u for u in side(current, ALLY_CAMP)
                   if not acted(u) and not paralyzed(u)
                   and unit_key(u) not in handled and u.get("index") not in skip]
        # 只挑走得到敵人旁邊的：貼敵格離它不超過一般移動力加射程。
        reachable = [u for u in pending
                     if min(distance((u["x"], u["y"]), e) for e in enemies) <= span + reach]
        if not reachable and pending and command.get("advance", True):
            # 一個都走不到：改成朝敵人推進。原版的關卡常把兩軍擺在地圖兩端——
            # 第二關我方在東側 (20..24, 13..16)、敵方在西側，相距十幾格——只處理
            # 「走得到」的話每一回合都是原地結束回合，戰鬥永遠不會開始。
            # `engage_targets` 的第二段本來就會產生沿路逼近的落腳格，這裡只是
            # 別把單位先擋在門外。
            reachable = pending
        if not reachable:
            break
        reachable.sort(key=lambda u: (min(distance((u["x"], u["y"]), e) for e in enemies),
                                      u["x"], u["y"]))
        pick = reachable[0]
        handled.add(unit_key(pick))
        inner = dict(command)
        inner.pop("sweep_round", None)
        inner["engage"] = [pick["x"], pick["y"]]
        if not do_engage(inner):
            return False
    # 最後一次 engage 也可能觸發全員行動完自動換手；max_units 已耗盡時不會
    # 再走到迴圈開頭的檢查。此時 END 會跳過新回合（#65，原版 seq1253→1266）。
    if command.get("stop_on_auto_end") and \
            int((state().get("view") or {}).get("round", 0)) > start_round:
        print(f"sweep_round：末名行動已自動換手（{start_round}→"
              f"{(state().get('view') or {}).get('round')}），不再送 END", flush=True)
        return True
    print(f"sweep_round：這一回合處理了 {len(handled)} 個單位，結束回合",
          flush=True)
    return end_turn(command)


def do_sweep_battle(command):
    """一路打到敵方全滅：每回合掃完我方單位、送 END 收尾，再等回合數推進。

    `do_sweep_round` 收尾一定送 END。全員行動完原版有時會自己換手，但「有時」
    不夠——打不到人而待機的單位、以及推進到一半的單位，換手條件不一定成立，
    那時 `await` 會空等到預算用完。
    """
    global BATTLE_UNIT_BASE, MAX_ROUND_SEEN
    steps = int(command.get("steps", 2_000_000))
    rounds = int(command.get("rounds", 30))
    BATTLE_UNIT_BASE = state().get("unit_base")
    MAX_ROUND_SEEN = int((state().get("view") or {}).get("round", 0))
    print(f"sweep_battle：戰場單位陣列基底 {BATTLE_UNIT_BASE:#x}", flush=True)
    for index in range(rounds):
        current = state()
        if in_battle(current) and not side(current, ALLY_CAMP):
            # 我方全滅。原版接著跑戰敗流程，回合數再也不會推進——不先認出來的話
            # 後面的 await 會空等三百格，log 最後看起來只是「等換手等不到」。
            print(f"sweep_battle：第 {measure(current, 'round')} 回合我方全滅，戰敗",
                  file=sys.stderr)
            return False
        if not in_battle(current):
            print(f"sweep_battle：第 {index} 輪之前已離開戰場，收工", flush=True)
            return True
        if not side(current, ENEMY_CAMP):
            # 增援是在回合中途登場的，打完最後一個敵人的那一瞬間場上可能真的是空
            # 的，下一格就冒出六個。提早收工會把後面的城鎮動作送進戰場，而 log
            # 看起來像正常結束。多等幾格再確認一次。
            current = settle(int(command.get("turn_steps", 10_000_000)),
                             int(command.get("clear_settle", 8)))
            if not in_battle(current):
                print(f"sweep_battle：敵方清空後離開戰場（第 {index} 輪）",
                      flush=True)
                return True
            if side(current, ENEMY_CAMP):
                print("sweep_battle：敵方看似全滅，等了幾格之後又有單位在場"
                      "（增援），繼續打", flush=True)
                continue
            print(f"sweep_battle：敵方全滅（第 {index} 輪之前）", flush=True)
            return True
        before = measure(current, "round")
        inner = dict(command)
        inner.pop("sweep_battle", None)
        if not do_sweep_round(inner):
            return False
        print(f"sweep_battle：第 {before} 回合我方行動完畢，等換手", flush=True)
        await_command = {"await": f"round>={before + 1}",
                         "abort_if": "ally_alive<=0",
                         "steps": int(command.get("turn_steps", 10_000_000)),
                         "max": int(command.get("turn_max", 200))}
        if command.get("dialogue_probe"):
            await_command["dialogue_probe"] = command["dialogue_probe"]
        if not do_await(await_command):
            return False
    print(f"sweep_battle：{rounds} 回合內未打完", file=sys.stderr)
    return False

def escort_target(current, actor, goal):
    """護送助手先清行進方向，不被後方近敵拉回去。"""
    enemies = side(current, ENEMY_CAMP)
    if not enemies:
        return None
    origin = (actor["x"], actor["y"])
    direction = goal[1] - origin[1]
    forward = [u for u in enemies
               if direction * (u["y"] - origin[1]) > 0
               or (u["y"] == origin[1]
                   and distance((u["x"], u["y"]), goal) < distance(origin, goal))]
    return min(forward or enemies,
               key=lambda u: (distance(origin, (u["x"], u["y"])),
                              distance((u["x"], u["y"]), goal), u["index"]))


def do_escort_rounds(command):
    """有界正常護送；READY見fd2_ch29_flow_20261017.json。"""
    spec = command["escort_rounds"]
    actor = spec["from_index"]
    helpers = spec["helpers"]
    limit = spec["max_rounds"]
    target = spec["until_runtime_units"]
    if (type(actor) is not int or actor < 0 or type(limit) is not int
            or not 1 <= limit <= 40 or type(target) is not int or target <= 0
            or not isinstance(helpers, list) or not helpers
            or any(type(i) is not int or i < 0 or i == actor for i in helpers)
            or len(set(helpers)) != len(helpers)):
        raise SystemExit("escort_rounds：來源、助手、回合上限或物化門檻不合法")
    steps = int(command.get("steps", 2_000_000))
    for _ in range(limit):
        current = state()
        if measure(current, "runtime_units") >= target:
            return True
        actors = [u for u in side(current, ALLY_CAMP) if u.get("index") == actor]
        if not in_battle(current) or len(actors) != 1:
            return False
        before = measure(current, "round")
        move = {"from_index": actor, "toward": spec["toward"],
                "map": spec["map"], "mv": spec["mv"], "route_cost": True,
                "max_tries": 14, "stay_if_blocked": True}
        blocked_enemy = None
        actor_unit = actors[0]
        if spec.get("attack_adjacent_if_blocked") and not acted(actor_unit) and not paralyzed(actor_unit):
            origin = (actor_unit["x"], actor_unit["y"])
            if not toward_candidates(move, current, origin):
                adjacent = [u for u in side(current, ENEMY_CAMP)
                            if distance(origin, (u["x"], u["y"])) == 1]
                if adjacent:
                    blocked_enemy = min(adjacent, key=lambda u: (
                        distance((u["x"], u["y"]), tuple(spec["toward"])), u["index"]))
        if blocked_enemy is not None:
            if not do_engage({"engage": {"from_index": actor, "target_index": blocked_enemy["index"]},
                              "typical_move": spec["mv"], "reach": 1, "tries": 14,
                              "finish_wait": 160, "steps": steps}):
                return False
        elif not do_move_unit({"move_unit": move, "steps": steps, "finish_wait": 160}):
            return False
        for helper in helpers:
            current = state()
            found = [u for u in side(current, ALLY_CAMP) if u["index"] == helper]
            if len(found) != 1:
                return False
            unit = found[0]
            raw = bytes.fromhex(unit.get("raw_hex", ""))
            if len(raw) != 80 or raw[0x3b] == 0:
                print("escort_rounds：助手缺原生移動力來源", file=sys.stderr)
                return False
            enemy = escort_target(current, unit, tuple(spec["toward"]))
            if enemy is not None and not do_engage({
                    "engage": {"from_index": helper, "target_index": enemy["index"]},
                    "typical_move": raw[0x3b], "reach": 1, "tries": 14,
                    "finish_wait": 160, "steps": steps}):
                return False
        if not do_sweep_round({"max_units": 0, "finish_wait": 160, "steps": steps}):
            return False
        if not do_await({"await": f"round>={before + 1}", "abort_if": "ally_alive<=0",
                         "steps": 10_000_000, "max": 200}):
            return False
        if not do_await_ui({"await_ui": "cursor", "steps": 20_000_000, "max": 200}):
            return False
        do_mark({"mark": f"escort_round_{before + 1}", "steps": 1_000_000})
    complete = measure(state(), "runtime_units") >= target
    if not complete:
        print(f"escort_rounds：{limit}輪控制預算用完，尚未物化{target}筆", file=sys.stderr)
    return complete


def do_defeat_record(command):
    """第30章有界正常攻擊；每次重新讀取原生索引與移動力，不寫入狀態。"""
    spec = command["defeat_record"]
    index, identity = spec["index"], spec["identity"]
    helpers, limit = spec["helpers"], spec["max_rounds"]
    identities = {20: 126, 21: 125, 22: 124, 23: 123, 24: 122}
    if (type(index) is not int or identities.get(index) != identity
            or helpers != [0, 18] or type(limit) is not int or not 1 <= limit <= 8):
        raise SystemExit("defeat_record：缺少第30章已驗證目標／助手／有界輪數")
    steps = int(command.get("steps", 2_000_000))
    for _ in range(limit):
        for helper in helpers:
            current = state()
            if index == 20 and spec.get("finish_ui") == "ending" and ui_mode(current) in {"ending", "ending_terminal"}:
                return True
            rows = {u["index"]: u for u in current.get("units", [])}
            target = rows.get(index, {})
            if target.get("identity") != identity or target.get("camp") != ENEMY_CAMP:
                return False
            if target.get("hp", 0) <= 0:
                return True
            actor = rows.get(helper, {})
            raw = bytes.fromhex(actor.get("raw_hex", ""))
            if actor.get("camp") != ALLY_CAMP or actor.get("hp", 0) <= 0 or len(raw) != 80 or not raw[0x3b]:
                return False
            if not do_engage({"engage": {"from_index": helper, "target_index": index},
                              "typical_move": raw[0x3b], "reach": 1, "tries": 14,
                              "finish_wait": 240, "finish_ui": spec.get("finish_ui"), "steps": steps}):
                return False
        current = state()
        target = next((u for u in current.get("units", []) if u.get("index") == index), {})
        if target.get("identity") == identity and target.get("hp", 0) <= 0:
            return True
        before = measure(current, "round")
        if not do_sweep_round({"max_units": 0, "finish_wait": 160, "steps": steps}):
            return False
        if not do_await({"await": f"round>={before + 1}", "steps": 10_000_000, "max": 200}):
            return False
        if not do_await_ui({"await_ui": "cursor", "steps": 20_000_000, "max": 200}):
            return False
    return False


def do_finish_ending(command):
    """正常鍵盤完成原版終局，25975自迴圈必須連續三個觀測邊界相同。"""
    if ui_mode(state()) not in {"ending", "ending_terminal", "dialogue"}:
        return False
    stable = 0
    for _ in range(int(command.get("max", 1500))):
        current = state()
        if current.get("exe_sha256") != DIALOGUE_PORTRAIT_EXE_SHA256:
            return False
        mode = ui_mode(current)
        stable = stable + 1 if mode == "ending_terminal" else 0
        if stable == 3:
            log_action("ending_terminal", current, ui=mode, terminal_eip="0x25975", stable_boundaries=stable)
            return True
        pc = int(current.get("eip", "0"), 16)
        key = "enter" if mode == "dialogue" or 0x2C7ED <= pc < 0x2C967 else ""
        if current.get("kbd_pending", 0):
            key = ""
        seq, current = send(key, int(command.get("steps", 20_000_000)))
        report(seq, key, current, " ending-flow")
    return False


def do_defeat_targets(command):
    """第29章READY：正常攻擊三頭龍，保留死亡派送及戰後owner。"""
    spec = command["defeat_targets"]
    targets, helpers, limit = spec["targets"], spec["helpers"], spec["max_rounds"]
    if (targets != [{"index": 90, "identity": 104}, {"index": 91, "identity": 127}, {"index": 92, "identity": 105}]
            or helpers != [18, 0] or type(limit) is not int or not 1 <= limit <= 16):
        raise SystemExit("defeat_targets：缺少第29章READY目標／助手／有界輪數")
    steps = int(command.get("steps", 2_000_000))
    for _ in range(limit):
        for helper in helpers:
            current = state()
            if ui_mode(current) == "record_question":
                return True
            rows = {u["index"]: u for u in current.get("units", [])}
            for target in targets:
                row = rows.get(target["index"], {})
                if row.get("identity") != target["identity"] or row.get("camp") != ENEMY_CAMP:
                    return False
            live = [rows[t["index"]] for t in targets if rows[t["index"]].get("hp", 0) > 0]
            if not live:
                return do_await_ui({"await_ui": "record_question", "steps": 20_000_000, "max": 500})
            actor = rows.get(helper, {})
            raw = bytes.fromhex(actor.get("raw_hex", ""))
            if actor.get("camp") != ALLY_CAMP or actor.get("hp", 0) <= 0 or len(raw) != 80 or not raw[0x3b]:
                return False
            target = min(live, key=lambda t: (distance((actor["x"], actor["y"]), (t["x"], t["y"])), t["index"]))
            if not do_engage({"engage": {"from_index": helper, "target_index": target["index"]},
                              "typical_move": raw[0x3b], "reach": 1, "tries": 14,
                              "finish_wait": 240, "finish_ui": "record_question", "steps": steps}):
                return False
        current = state()
        if ui_mode(current) == "record_question":
            return True
        if all(next(u for u in current["units"] if u["index"] == t["index"])["hp"] <= 0 for t in targets):
            return do_await_ui({"await_ui": "record_question", "steps": 20_000_000, "max": 500})
        before = measure(current, "round")
        if not do_sweep_round({"max_units": 0, "finish_wait": 160, "steps": steps}):
            return False
        if not do_await({"await": f"round>={before + 1}", "steps": 10_000_000, "max": 200}):
            return False
        if not do_await_ui({"await_ui": "cursor", "steps": 20_000_000, "max": 200}):
            return False
        do_mark({"mark": f"dragon_round_{before + 1}"})
    print(f"defeat_targets：{limit}輪未正常擊倒三頭龍", file=sys.stderr)
    return False


# 第四章第2群組四筆獸人（FDFIELD map3 名冊 17..20 → 執行期 24..27，identity 102）。
# 任一筆死亡觸發死亡效果 2:12 → 事件 12（0x345AB 起）把 24..27 改成 mode 7 撤退。
CH04_RETREAT_ORCS = {24: 102, 25: 102, 26: 102, 27: 102}


def do_defeat_in_phase(command):
    """第四章撤退重現：依序派助手正常攻擊一筆指定敵人，不寫入狀態。

    每回合輪一次助手；目標倒下就推完死亡對白回到地圖游標並回 True。沒倒下就照
    正常玩家路徑結束回合（全員行動完原版已自動換手時不再送 END），等下一個玩家
    回合再試，最多 ``max_rounds`` 回合。用完仍未倒下回 False，不把沒發生的擊殺當成
    已觸發。只接受 ``CH04_RETREAT_ORCS`` 內已登錄的記錄，助手須是 camp 2 且帶 raw
    +0x3B 移動力。
    """
    spec = command["defeat_in_phase"]
    index, identity, helpers = spec.get("index"), spec.get("identity"), spec.get("helpers")
    limit = spec.get("max_rounds")
    if (set(spec) != {"index", "identity", "helpers", "max_rounds"} or type(index) is not int
            or CH04_RETREAT_ORCS.get(index) != identity or not isinstance(helpers, list)
            or not 1 <= len(helpers) <= 7 or len(set(helpers)) != len(helpers)
            or any(type(h) is not int or not 0 <= h <= 6 for h in helpers)
            or type(limit) is not int or not 1 <= limit <= 4):
        raise SystemExit("defeat_in_phase：缺少第四章已登錄目標／助手／有界輪數")
    steps = int(command.get("steps", 2_000_000))

    def target_row():
        return next((u for u in state().get("units", []) if u.get("index") == index), {})

    for _ in range(limit):
        start_round = measure(state(), "round")
        for helper in helpers:
            current = state()
            if measure(current, "round") != start_round:
                break
            rows = {u["index"]: u for u in current.get("units", [])}
            target = rows.get(index, {})
            if target.get("identity") != identity or target.get("camp") != ENEMY_CAMP:
                print("defeat_in_phase：目標記錄不符", file=sys.stderr)
                return False
            if target.get("hp", 0) <= 0:
                break
            actor = rows.get(helper, {})
            raw = bytes.fromhex(actor.get("raw_hex", ""))
            if actor.get("camp") != ALLY_CAMP or actor.get("hp", 0) <= 0 or len(raw) != 80:
                continue
            if acted(actor) or paralyzed(actor) or not raw[0x3b]:
                continue
            if not do_engage({"engage": {"from_index": helper, "target_index": index},
                              "typical_move": raw[0x3b], "reach": 1, "tries": 14,
                              "finish_wait": 240, "steps": steps}):
                return False
        target = target_row()
        if target.get("identity") != identity:
            print("defeat_in_phase：目標記錄不符", file=sys.stderr)
            return False
        if target.get("hp", 0) <= 0:
            log_action("defeat_in_phase", state(), index=index, identity=identity)
            return do_await_ui({"await_ui": "cursor", "steps": 20_000_000, "max": 200})
        if measure(state(), "round") == start_round:
            if not do_sweep_round({"max_units": 0, "finish_wait": 160, "steps": steps}):
                return False
        if not do_await({"await": f"round>={start_round + 1}", "steps": 10_000_000, "max": 200}):
            return False
        if not do_await_ui({"await_ui": "cursor", "steps": 20_000_000, "max": 200}):
            return False
        do_mark({"mark": f"defeat_in_phase_round_{start_round + 1}"})
    print(f"defeat_in_phase：{limit}回合後記錄 {index} 仍存活", file=sys.stderr)
    return False


def do_end_turns_until_town(command):
    """只按 END 推進回合，直到原版自己進戰後城鎮；不攻擊、不移動。

    第四章撤退者要走幾回合才回到登場邊緣；這段期間我方不能出手，否則打倒撤退者
    就不是「撤退離場後判勝負」。每回合 END 後只推對白，看到城鎮回 True；回合推進
    回到地圖游標就再 END 一次，最多 ``max_rounds`` 回合，用完回 False。
    """
    limit = command["end_turns_until_town"].get("max_rounds")
    if set(command["end_turns_until_town"]) != {"max_rounds"} or type(limit) is not int or not 1 <= limit <= 6:
        raise SystemExit("end_turns_until_town：需要 1～6 的有界回合數")
    steps = int(command.get("steps", 2_000_000))
    wait_steps = int(command.get("wait_steps", 10_000_000))
    wait_max = int(command.get("wait_max", 300))
    for _ in range(limit):
        if ui_mode(state()) == "town":
            print("end_turns_until_town：已在戰後城鎮", flush=True)
            return True
        start_round = measure(state(), "round")
        if not end_turn({"steps": steps}):
            return False
        for _ in range(wait_max):
            current = state()
            mode = ui_mode(current)
            if mode == "town":
                log_action("end_turns_until_town", current, from_round=start_round)
                print(f"end_turns_until_town：第 {start_round} 回合 END 後進入戰後城鎮", flush=True)
                return True
            if mode == "cursor" and in_battle(current) and measure(current, "round") > start_round:
                do_mark({"mark": f"end_turns_round_{measure(current, 'round')}"})
                break
            key = "enter" if mode == "dialogue" and current.get("kbd_pending", 0) == 0 else ""
            seq, current = send(key, wait_steps)
            report(seq, key, current, " end-turns-until-town")
        else:
            print("end_turns_until_town：等不到下一回合或城鎮", file=sys.stderr)
            return False
    print(f"end_turns_until_town：{limit} 回合後仍在戰場", file=sys.stderr)
    return False


def main():
    first = state()
    print(f"checkpoint-0000 eip={first['eip']} view={first['view']}", flush=True)
    if not os.path.exists(PLAN):
        return 0
    with open(PLAN, encoding="utf-8") as handle:
        lines = [l.strip() for l in handle if l.strip() and not l.startswith("#")]
    plan = []
    for line in lines:
        command = json.loads(line)
        if "await_ui" in command:
            validate_await_ui(command["await_ui"])
        plan.extend([command] * int(command.get("repeat", 1)))
    for command in plan:
        current = state()
        until = command.get("until")
        if until and reached(until, current):
            print(f"until={until} 已成立，提前結束", flush=True)
            return 0
        if "goto" in command:
            if not do_goto(command):
                return 6
            continue
        if "await" in command:
            if not do_await(command):
                return 7
            continue
        if "await_ui" in command:
            if not do_await_ui(command):
                return 15
            continue
        if "engage" in command:
            if not do_engage(command):
                return 8
            continue
        if "move_unit" in command:
            if not do_move_unit(command):
                return 8
            continue
        if "step_into" in command:
            if not do_step_into(command):
                return 8
            continue
        if "shop_probe" in command:
            if not do_shop_probe(command):
                return 12
            continue
        if "mark" in command:
            do_mark(command)
            continue
        if "secret_shop" in command:
            if not do_secret_shop(command):
                return 17
            continue
        if "shop_sell" in command:
            if not do_shop_sell(command):
                return 16
            continue
        if "shop_buy" in command:
            if not do_shop_buy(command):
                return 16
            continue
        if "town_probe" in command:
            if not do_town_probe(command):
                return 11
            continue
        if "town_save" in command:
            if not do_town_save(command):
                return 13
            continue
        if "preparation_save" in command:
            if not do_preparation_save(command):
                return 13
            continue
        if command.get("finish_ending"):
            if not do_finish_ending(command):
                return 22
            continue
        if "defeat_record" in command:
            if not do_defeat_record(command):
                return 21
            continue
        if "defeat_targets" in command:
            if not do_defeat_targets(command):
                return 20
            continue
        if "defeat_in_phase" in command:
            if not do_defeat_in_phase(command):
                return 23
            continue
        if "end_turns_until_town" in command:
            if not do_end_turns_until_town(command):
                return 24
            continue
        if "escort_rounds" in command:
            if not do_escort_rounds(command):
                return 19
            continue
        if "sweep_round" in command:
            if not do_sweep_round(command):
                return 9
            continue
        if "sweep_battle" in command:
            try:
                if not do_sweep_battle(command):
                    return 10
            except DialogueProbeComplete:
                return 0
            continue
        if "hp_lock" in command:
            if not do_hp_lock(command):
                return 18
            continue
        if "force_enemy_clear" in command:
            if not do_force_enemy_clear(command):
                return 14
            continue
        key = command.get("key", "")
        if command.get("gate") == "kbd_empty" and current.get("kbd_pending", 0) > 0:
            key = ""
        seq, current = send(key, int(command.get("steps", 3_000_000)))
        report(seq, key, current)
    return 0


if __name__ == "__main__":
    sys.exit(main())

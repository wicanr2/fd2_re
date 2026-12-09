#!/usr/bin/env python3
"""把已轉寫的回合事件處理器降成各章劇本的完整動作序列。僅限 Docker。

gen_campaign.py 只從 turn_events.json 產生「第 N 回合登場 group」的 spawn_group；
處理器裡的其餘動作（AI 模式範圍、鏡頭、演出、對白）它看不到。這裡拿
tools/extract_native_death_events.py 驗證過的全域事件轉寫
（remake/assets/data/native_death_events.json，回合事件與死亡效果同一張表 0x51B91），
把每章 turn_events 裡已轉寫的事件整筆降成劇本動作，取代原本只有 spawn 的版本；
沒有轉寫的事件維持 gen_campaign 的 spawn 版本，並列在報告裡。

對白參照、演出資源與 canonical 文件的更新方式與 sync_native_death_programs.py 相同。
每個動作都帶 native_event_id 與該列的 camp（0x1A813 phase selector：ally=1、enemy=0、
special=2），runtime 由此決定事件在回合裡的時機。

用法（容器內）：
  python3 tools/sync_native_turn_events.py --check --chapters 4,5
  python3 tools/sync_native_turn_events.py --write --chapters 4,5

--chapters 限定只改哪些章：每一章接上完整回合事件之後都要跑該章的 111 對拍才算數，
不要一次把 30 章全換掉；未有該章 111 收據的轉寫不接正式路徑。
"""

import argparse
import hashlib
import json
from pathlib import Path

from import_editor_legacy import import_legacy, write_canonical
from sync_native_death_programs import ACTING_LIBRARY, Chapter, lower, spawned_groups

ROOT = Path(__file__).resolve().parents[1]
EVENTS = ROOT / "remake/assets/data/native_death_events.json"
TURN_EVENTS = ROOT / "docs/data/turn_events.json"
EVENT_ID_GROUPS = ROOT / "docs/data/event_id_groups.json"
MAPPING = ROOT / "remake/assets/cutscenes/dialogue-index/count-aligned.json"
GLYPHS = ROOT / "docs/data/glyph_map.json"
SCENARIOS = ROOT / "remake/assets/scenarios"
CONTROLS = ROOT / "remake/assets/maps/native_turn_event_controls.json"
CANONICAL = ROOT / "remake/assets/editor-canonical"
# 第一章四列由 tools/generate_ch01_turn_event_dialogue.py 產生（保留手寫 id、父親群組 own 陣營
# 與 call 位址當對白來源的慣例）。這裡不重寫，改以轉寫逐項核對；不一致就報錯。
EXTERNAL_TURN_EVENTS = {(1, 0): "hano_hawat_join", (1, 1): "enemy_reinforce",
                        (1, 2): "pirate_boss", (1, 3): "coast_guard"}


def bind_round(event, row):
    """group 取自回合計數 [0x53BEF] 的 spawn_group：回合事件列在回合計數等於該列回合時分派，
    所以代入 row["turn"]；低byte算式在producer完成，runtime沿用固定group。
    同理，when.round_eq 在這裡依列回合靜態保留或刪除該動作（#33，event 47／49 的
    0x35195／0x35236 守衛）。其餘事件原樣回傳。"""
    if not any(o.get("group_from") in ("round", "round_half") or "round_eq" in o.get("when", {})
               for o in event["ops"]):
        return event
    ops = []
    for original in event["ops"]:
        when = original.get("when", {})
        if "round_eq" in when:
            if when["round_eq"] != row["turn"]:
                continue
            original = dict(original)
            rest = {k: v for k, v in when.items() if k != "round_eq"}
            if rest:
                original["when"] = rest
            else:
                original.pop("when")
        if original.get("group_from") not in ("round", "round_half"):
            ops.append(original)
            continue
        o = dict(original)
        group = row["turn"]
        if o["group_from"] == "round_half":
            # 0x3511C 的 sar／sub／sar：有號向零截斷除以 2。
            group = group // 2 if group >= 0 else -((-group) // 2)
        elif "group_subtract" in o:
            group = ((group - o.pop("group_subtract")) * o.pop("group_scale") +
                     o.pop("group_addend")) & o.pop("group_mask")
        o.pop("group_from")
        o["group"] = group
        ops.append(o)
    return {**event, "ops": ops}


def _projected_transcription(event):
    """轉寫動作的比對形式：(比對鍵, [來源區間起點])。0x4E031 只清鍵盤緩衝，劇本沒有對應動作；
    0x32999 與其後的 0x4E031、0x11CAC(1)、0x1366A(r) 合成一個帶 following_acting 的登場。"""
    ops, out, i = event["ops"], [], 0
    starts = [int(o["source"], 16) for o in ops]
    def bound(j):
        return (starts[j], starts[j + 1] if j + 1 < len(ops) else None)
    while i < len(ops):
        o, kind = ops[i], ops[i]["op"]
        if kind == "kbd_flush":
            i += 1
            continue
        if kind == "spawn_intro":
            if [x["op"] for x in ops[i + 1:i + 4]] != ["kbd_flush", "redraw", "acting"]:
                raise ValueError(f"事件 {event['id']} 的 0x32999 之後不是清緩衝、重畫、演出")
            out.append((("spawn_intro", o["group"], ops[i + 3]["resource"]), [bound(i), bound(i + 3)]))
            i += 4
            continue
        key = {"join_party": lambda: ("join_party", o["char_id"]),
               "spawn_group": lambda: ("spawn", o["group"], o["gate"]),
               "pan": lambda: ("pan", o["x"], o["y"]),
               "redraw": lambda: ("redraw",),
               "delay": lambda: ("delay", o["ms"]),
               "acting": lambda: ("acting", o["resource"]),
               "dialogue": lambda: ("dialogue", o["text"]),
               "range_zero": lambda: ("range_zero",),
               "reset_pose": lambda: ("reset_pose",)}.get(kind)
        if key is None or o.get("when") or "group_from" in o:
            raise ValueError(f"事件 {event['id']} 的 {kind} 沒有外部劇本的比對規則")
        out.append((key(), [bound(i)]))
        i += 1
    return out


def _projected_scenario(actions):
    """劇本動作的比對形式：(比對鍵, [來源位址])；連續同一文字索引的對白併成一筆。"""
    out = []
    for a in actions:
        kind, source = a["type"], a.get("native_source")
        if kind == "dialogue":
            if out and out[-1][0] == ("dialogue", a["native_text_index"]):
                out[-1][2] += 1
                continue
            out.append([("dialogue", a["native_text_index"]), [source], 1])
            continue
        if kind == "spawn_group":
            for call in a["native_spawns"]:
                if call["via"] == "spawn_group_with_intro":
                    acting = call["following_acting"]
                    out.append([("spawn_intro", call["group"], acting["resource"]),
                                [call["source"], acting["source"]], 1])
                else:
                    out.append([("spawn", call["group"], call["raw_placement_gate"]), [call["source"]], 1])
            continue
        key = {"join_party": lambda: ("join_party", a["char_id"]),
               "pan": lambda: ("pan", *a["grid"]),
               "redraw": lambda: ("redraw",),
               "delay": lambda: ("delay", a["ms"]),
               "native_acting": lambda: ("acting", a["native_acting"]["resource"]),
               "native_range_zero": lambda: ("range_zero",),
               "reset_pose": lambda: ("reset_pose",)}.get(kind)
        out.append([key() if key else ("unknown", kind), [source], 1])
    return out


def verify_external_turn_event(chapter: Chapter, event, row, scenario_event):
    """逐項核對外部產生的回合事件與轉寫一致：動作順序與參數相同、每個來源位址落在對應轉寫動作
    的指令區間內、對白句數等於文字庫該句的句數。回傳問題清單。"""
    where = f'{scenario_event["id"]}（event {row["event_id"]}）'
    if scenario_event.get("trigger") != "on_turn_end" or scenario_event.get("when") != {"turn": row["turn"]} \
            or not scenario_event.get("once"):
        return [f"{where} 觸發條件不是第 {row['turn']} 回合一次性的回合事件"]
    if any(a.get("native_event_id") != row["event_id"] for a in scenario_event["do"]):
        return [f"{where} 有動作的 native_event_id 不是 {row['event_id']}"]
    want, have = _projected_transcription(event), _projected_scenario(scenario_event["do"])
    if [k for k, _ in want] != [h[0] for h in have]:
        return [f"{where} 動作序列不同：轉寫 {[k for k, _ in want]}，劇本 {[h[0] for h in have]}"]
    problems = []
    for (key, bounds), (_, sources, count) in zip(want, have):
        for (low, high), source in zip(bounds, sources):
            value = int(source, 16) if source else -1
            if value < low or (high is not None and value >= high):
                problems.append(f"{where} {key} 的來源 {source} 不在 0x{low:x}..{'' if high is None else f'0x{high:x}'}")
        if key[0] == "dialogue":
            expected = len(chapter.dialogue(key[1], sources[0], row["event_id"]))
            if count != expected:
                problems.append(f"{where} 文字 {key[1]} 有 {count} 句，文字庫是 {expected} 句")
    return problems


def lowered_turn_event(chapter: Chapter, event, row, cid: str, group_sources):
    event = bind_round(event, row)
    actions = lower(chapter, event, row["event_id"])
    for action in actions:
        action["camp"] = row["camp"]
        if action["type"] == "spawn_group":
            # 與 gen_campaign 的形狀一致：groups 給正規化路徑，native_spawns 給原生路徑；
            # 呼叫來源沿用 event_id_groups.json 記的 `call 0x10b4e` 位址（轉寫的 source
            # 是該動作第一條指令，gate=1 時會是前面的 [0x53afa] 寫入）。
            for call in action["native_spawns"]:
                key = (row["event_id"], call["group"])
                if key not in group_sources:
                    # event_id_groups.json 對回合計數群組記的是 "$turn_counter[0x53bef]"；
                    # 除以 2 的 event 47／49 記成 "$round_counter_div2[0x53bef]"。
                    key = (row["event_id"], "$turn_counter[0x53bef]")
                    if key not in group_sources:
                        key = (row["event_id"], "$round_counter_div2[0x53bef]")
                call["source"] = group_sources[key]
            action["groups"] = [call["group"] for call in action["native_spawns"]]
            action.pop("act_immediately", None)
    prefix = "reinforce" if spawned_groups(event) else "turn"  # event 已代入回合
    return {
        "id": f'{prefix}_ch{cid}_e{row["event_id"]}_t{row["turn"]}',
        "trigger": "on_turn_end",
        "when": {"turn": row["turn"]},
        "once": True,
        "do": actions,
    }


def sync(write: bool, chapters=None):
    events = {e["id"]: e for e in json.loads(EVENTS.read_text(encoding="utf-8"))["events"]}
    # #235：休眠82的完整轉寫由已分級的第30章READY主契約提供。
    contract = json.loads((ROOT / "docs/data/ida/fd2_ch30_flow_20261017.json").read_text(encoding="utf-8"))
    spec = contract["event82_contract"]
    if spec["status"] not in ("READY", "CONFORMED") or contract["input"]["sha256"] != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f":
        raise SystemExit("event82缺少固定原版READY轉寫")
    extra = spec["transcription"]
    if extra["id"] in events:
        raise SystemExit("event82出現重複轉寫")
    events[extra["id"]] = extra
    # event6沿既有record_bytes降階；直接writer及mode4 consumer先經READY審查。
    ch02 = json.loads((ROOT / "docs/data/ida/fd2_ch02_flow_20261017.json").read_text(encoding="utf-8"))
    event6 = ch02["event6_contract"]
    if event6["status"] not in ("READY", "CONFORMED") or ch02["input"]["sha256"] != "222b7d067ad4450eb9c5f6e6bce1797d54bb050417ba39ced6067f8039f28c4f":
        raise SystemExit("event6缺少固定原版READY轉寫")
    if event6["transcription"]["id"] in events:
        raise SystemExit("event6出現重複轉寫")
    events[event6["transcription"]["id"]] = event6["transcription"]
    rows_by_chapter = {r["chapter"]: r["turn_events"] for r in json.loads(TURN_EVENTS.read_text(encoding="utf-8"))}
    group_sources = {(int(event_id), spawn["group"]): spawn["source"]
                     for event_id, entry in json.loads(EVENT_ID_GROUPS.read_text(encoding="utf-8")).items()
                     if event_id.isdigit() for spawn in entry.get("spawns", [])}
    controls_by_map = {m["map"]: m["controls"] for m in json.loads(CONTROLS.read_text(encoding="utf-8"))["maps"]}
    mapping = json.loads(MAPPING.read_text(encoding="utf-8"))
    glyphs = {int(k): v for k, v in json.loads(GLYPHS.read_text(encoding="utf-8")).items()
              if k != "_comment"}

    report, changed, problems, pending, verified = [], [], [], [], []
    for path in sorted(SCENARIOS.glob("ch[0-9][0-9].json")):
        chapter = Chapter(path, mapping, glyphs)
        if chapters and chapter.scenario["chapter"] not in chapters:
            continue
        cid = f"{chapter.scenario['chapter']:02d}"
        rows = rows_by_chapter.get(chapter.scenario["chapter"], [])
        scenario = chapter.scenario
        before = json.dumps(scenario, ensure_ascii=False, indent=2) + "\n"
        replaced = []
        for row in rows:
            event = events.get(row["event_id"])
            if event is None:
                pending.append(f'{path.name} event {row["event_id"]}@T{row["turn"]}')
                continue
            external = EXTERNAL_TURN_EVENTS.get((scenario["chapter"], row["event_id"]))
            if external:
                matches = [e for e in scenario["events"] if e.get("id") == external]
                if len(matches) != 1:
                    problems.append(f"{path.name} event {row['event_id']}：找不到唯一的 {external}")
                    continue
                found = verify_external_turn_event(chapter, event, row, matches[0])
                problems.extend(f"{path.name} {line}" for line in found)
                if not found:
                    verified.append(f"{path.name} {external}")
                continue
            try:
                new_event = lowered_turn_event(chapter, event, row, cid, group_sources)
            except (KeyError, ValueError) as error:
                problems.append(f'{path.name} event {row["event_id"]}：{error}')
                continue
            ids = {f'reinforce_ch{cid}_e{row["event_id"]}_t{row["turn"]}',
                   f'turn_ch{cid}_e{row["event_id"]}_t{row["turn"]}'}
            scenario["events"] = [e for e in scenario["events"] if e.get("id") not in ids]
            scenario["events"].append(new_event)
            removed = [g for g in spawned_groups(bind_round(event, row)) if g in scenario["initial_groups"]]
            if removed:
                scenario["initial_groups"] = [g for g in scenario["initial_groups"] if g not in removed]
                report.append(f"{path.name} 開局移除回合事件生成的群組 {removed}")
            if any(a["type"] == "native_acting" for a in new_event["do"]) and \
                    not scenario.get("native_acting_resources"):
                scenario["native_acting_resources"] = ACTING_LIBRARY
                report.append(f"{path.name} 回合事件要播演出，補上全域演出資源庫")
            replaced.append(new_event["id"])
        # 休眠的控制列（turn=0xff）由其他處理器的 control_turn 在執行期啟用（第九章事件 30 排
        # 事件 31）；它們不在 turn_events.json，改成 native_turn_events 的動作版本，執行期由
        # 0x1A813 依活的列分派。
        dormant = [row for row in controls_by_map.get(scenario["map"], []) if row["turn"] == 0xFF
                   and row["event_id"] != 0xFF and row["event_id"] in events]
        native = [e for e in scenario.get("native_turn_events", []) if not e.get("actions")]
        seen = set()
        for row in dormant:
            key = (row["event_id"], row["raw_camp"])
            if key in seen:
                continue
            seen.add(key)
            event = events[row["event_id"]]
            actions = lower(chapter, event, row["event_id"])
            removed = [g for g in spawned_groups(event) if g in scenario["initial_groups"]]
            if removed:
                scenario["initial_groups"] = [g for g in scenario["initial_groups"] if g not in removed]
                report.append(f"{path.name} 開局移除休眠事件生成的群組 {removed}")
            for action in actions:
                action["camp"] = ["enemy", "ally", "special"][row["raw_camp"]]
                action.pop("act_immediately", None)  # 0x10B4E 建構的 +5 是 0，原生路徑不用這個旗標
            if not scenario.get("runtime_append_groups"):
                raise SystemExit(f"{path.name} 有控制列事件 {row['event_id']}，但劇本沒有 runtime_append_groups")
            native_event = {"event_id": row["event_id"], "raw_camp": row["raw_camp"],
                            "handler": event["handler"], "staging": {}, "actions": actions}
            if "valid_state_range" in event:
                native_event["state_range"] = event["valid_state_range"]
            native.append(native_event)
            replaced.append(f'native_e{row["event_id"]}')
        if native:
            scenario["native_turn_events"] = native
        # 回合事件依回合排序，opening 之類的手寫事件維持在前。
        turn_ids = {e["id"] for e in scenario["events"] if e.get("trigger") == "on_turn_end"
                    and (e["id"].startswith("reinforce_ch") or e["id"].startswith("turn_ch"))}
        fixed = [e for e in scenario["events"] if e["id"] not in turn_ids]
        turn_events = sorted((e for e in scenario["events"] if e["id"] in turn_ids),
                             key=lambda e: (e["when"]["turn"], e["id"]))
        scenario["events"] = fixed + turn_events
        after = json.dumps(scenario, ensure_ascii=False, indent=2) + "\n"
        if replaced:
            report.append(f"{path.name} {len(replaced)} 個回合事件（{', '.join(replaced)}）")
        if after != before:
            changed.append((path, after))

    for line in report:
        print(line)
    print(f"尚未轉寫的回合事件（維持 gen_campaign 的 spawn 版本）：{len(pending)} 筆"
          + (f"（{', '.join(pending)}）" if pending else ""))
    if verified:
        print(f"外部產生的回合事件與轉寫一致：{len(verified)} 筆（{', '.join(verified)}）")
    if problems:
        # 降階或核對失敗就整批停下、不寫檔：先前只印「維持原樣」仍照寫其他檔，
        # --check 也照樣通過，事件 47／49 曾因此差點沒換成轉寫版本（fd2-lessons）。
        print("無法降階或核對失敗：")
        for line in problems:
            print("  " + line)
        raise SystemExit(f"{len(problems)} 筆回合事件無法降階或核對失敗")
    if not write:
        if changed:
            raise SystemExit(f"{len(changed)} 份劇本與回合事件轉寫不一致；重跑 --write")
        print("劇本與回合事件轉寫一致")
        return
    summary_path = CANONICAL / "bundle-summary.json"
    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    for path, text in changed:
        path.write_text(text, encoding="utf-8")
        relative = f"remake/assets/scenarios/{path.name}"
        canonical_doc, diagnostics = import_legacy(json.loads(text), relative, "scenario")
        canonical_path = CANONICAL / "scenarios" / path.name
        write_canonical(canonical_doc, canonical_path)
        entries = [d for d in summary["documents"] if d["output"] == f"scenarios/{path.name}"]
        if len(entries) != 1 or entries[0]["document_id"] != canonical_doc["document_id"]:
            raise SystemExit(f"{path.name} 在 bundle-summary 找不到唯一的 canonical 條目")
        entries[0]["sha256"] = hashlib.sha256(canonical_path.read_bytes()).hexdigest()
        entries[0]["diagnostics"] = len(diagnostics)
        for item in summary["diagnostics"]:
            if item.get("source") == relative:
                item["items"] = diagnostics
    summary_path.write_text(json.dumps(summary, ensure_ascii=False, sort_keys=True, indent=2) + "\n",
                            encoding="utf-8")
    print(f"已更新 {len(changed)} 份劇本與對應的 canonical 文件")


def main():
    assert Path("/.dockerenv").exists(), "只允許在 Docker 內執行"
    ap = argparse.ArgumentParser()
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    ap.add_argument("--chapters", default="",
                    help="只處理這些章（逗號分隔）；沒給就全部。每章接上後要跑該章的對拍再擴大。")
    args = ap.parse_args()
    chapters = {int(c) for c in args.chapters.split(",") if c.strip()}
    sync(args.write, chapters)


if __name__ == "__main__":
    main()

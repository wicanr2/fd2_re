#!/usr/bin/env python3
"""盤點正式戰役對白會用到的說話者頭像，對照現代主題目錄找出缺 HD 頭像的編號（#320、#343）。

只讀受版控的資料，不跑遊戲：

- 戰場章節 `remake/assets/scenarios/chNN.json`：依 Rust `Scenario::setup_checked` 的順序模擬
  執行期欄位（出擊的我方在前，`initial_groups` 隨後，回合事件的 `spawn_group` 依回合先後追加），
  再照 `Game::resolve_native_story_dialogue_speaker` 的規則解析說話者：
  - FFED／FFEC：運算元是執行期欄位，取該欄位單位的戰鬥圖（raw +7）。
  - FFEF／FFEE：運算元是身份（raw +8）。我方身份解成該成員目前的頭像（含轉職後）；
    其他身份在地圖單位裡 raw +7 都等於 raw +8，所以就是運算元本身。
- 過場綁定 `remake/assets/cutscenes/bindings/*.json` 的 `dialogue_overrides`：身份參照同上；
  欄位參照以 `source_dat` 的章號取該章的模擬戰場陣列，序章王城用 map32 演員表；
  其餘取作者轉寫的說話者，轉寫也沒有的列為未解析。
- 戰役節點 `remake/assets/scenarios/campaign_full.json` 的靜態 `speaker` 與原生參照。
- 升級對白用升級者本人的頭像，所以我方每個成員的基本與轉職頭像都算進來。
- 中毒扣血與狀態到期的對白以受影響單位自己的戰鬥圖當說話者（`0x1A866`→`0x1956B(unit+7)`，
  #343），敵我都一樣，所以每章地圖單位表（含增援群組）的每個 `battle_fig` 都算進來。
  地圖 30～32 只用在過場，沒有回合處理，不列入。

輸出寫到 `--out`，同時印摘要。
"""

from __future__ import annotations

import argparse
import collections
import glob
import hashlib
import json
import os
import re
import sys

CATALOG = "remake/assets/themes/modern/catalog.json"
CAMPAIGN = "remake/assets/scenarios/campaign_full.json"
CLASS_TABLE = "docs/data/exe_tables/class_change_targets.json"
NAMES = "docs/data/portrait_names.json"
ROSTER32 = "remake/assets/cutscenes/rosters/map32_runtime.json"
ORIGINAL_PORTRAITS = 136  # extracted/portraits 的 DATO_000..DATO_135


def load(root: str, rel: str):
    with open(os.path.join(root, rel), encoding="utf-8") as fh:
        return json.load(fh)


def sha256(root: str, rel: str) -> str:
    h = hashlib.sha256()
    with open(os.path.join(root, rel), "rb") as fh:
        h.update(fh.read())
    return h.hexdigest()


class Inventory:
    def __init__(self, root: str):
        self.root = root
        self.inputs: set[str] = set()
        self.uses: dict[int, list[dict]] = collections.defaultdict(list)
        self.unresolved: list[dict] = []
        self.notes: list[dict] = []
        self.rosters: dict[int, dict] = {}
        self.party_identities: dict[int, int] = {}  # identity -> 基本頭像
        self.script_cache: dict[str, dict] = {}

    def read(self, rel: str):
        self.inputs.add(rel)
        return load(self.root, rel)

    def script_line(self, script: str, scene, line):
        rel = script if script.startswith("remake/") else "remake/" + script
        if rel not in self.script_cache:
            try:
                self.script_cache[rel] = self.read(rel)
            except FileNotFoundError:
                self.script_cache[rel] = {}
        doc = self.script_cache[rel]
        try:
            return doc["scenes"][scene]["lines"][line]
        except (KeyError, IndexError, TypeError):
            return None

    def add(self, speaker: int, source: dict):
        self.uses[speaker].append(source)

    # --- 身份參照 -------------------------------------------------------
    def resolve_identity(self, operand: int, source: dict):
        if operand in self.party_identities:
            src = dict(source, resolution="我方身份，取成員目前頭像（基本或轉職）", party_identity=operand)
            self.add(self.party_identities[operand], src)
        else:
            self.add(operand, dict(source, resolution="非我方身份，raw +7 等於 raw +8，取運算元"))


def collect_party(inv: Inventory):
    for path in sorted(glob.glob(os.path.join(inv.root, "remake/assets/scenarios/ch*.json"))):
        sc = inv.read(os.path.relpath(path, inv.root))
        for member in sc.get("party") or []:
            ident = member.get("native_identity", member.get("fig"))
            portrait = member.get("portrait", ident)
            if ident is not None and portrait is not None:
                inv.party_identities.setdefault(int(ident), int(portrait))


def collect_joins(inv: Inventory):
    """過場處理器的 join 讓角色入隊；入隊者的頭像等於身份。"""
    for path in sorted(glob.glob(os.path.join(inv.root, "remake/assets/cutscenes/handlers/*.json"))):
        doc = inv.read(os.path.relpath(path, inv.root))
        stack = list(doc.get("beats") or [])
        while stack:
            beat = stack.pop()
            if isinstance(beat, dict):
                if beat.get("op") == "join" and beat.get("char_id") is not None:
                    inv.party_identities.setdefault(int(beat["char_id"]), int(beat["char_id"]))
                for key in ("then", "else", "beats"):
                    stack.extend(beat.get(key) or [])


def promoted_targets(inv: Inventory) -> dict[int, list[int]]:
    table = inv.read(CLASS_TABLE)
    out: dict[int, list[int]] = {}
    for row in table["current_portraits"]:
        targets = [row["default_target"]]
        if row.get("optional_target") is not None:
            targets.append(row["optional_target"])
        if row.get("special_target") is not None:
            targets.append(row["special_target"])
        out[row["portrait"]] = targets
    return out


def walk_refs(node, out: list):
    if isinstance(node, dict):
        if "control" in node and "operand" in node and "source_dat" in node:
            out.append(node)
        for value in node.values():
            walk_refs(value, out)
    elif isinstance(node, list):
        for value in node:
            walk_refs(value, out)


def scenario_chapter(inv: Inventory, ch: int):
    rel = f"remake/assets/scenarios/ch{ch:02d}.json"
    sc = inv.read(rel)
    mp = sc["map"]
    units = inv.read(f"remake/assets/maps/map{mp}/map{mp}_units.json")
    # 我方欄位數等於地圖的出擊格數：30 章重播在開戰時的第一個非我方欄位都等於 len(own_deploy)，
    # 劇本的 party 名單在第 14、15 章比實際隊伍少一人，不能拿來算。
    party_slots = len(units.get("own_deploy") or [])
    groups: dict[int, list[dict]] = collections.defaultdict(list)
    for u in units["units"]:
        groups[u["group"]].append(u)
        inv.add(int(u["battle_fig"]), {"file": f"remake/assets/maps/map{mp}/map{mp}_units.json",
                                       "group": u["group"],
                                       "resolution": "戰場單位自己的戰鬥圖（中毒扣血與狀態到期對白）"})

    slots: list[dict | None] = [None] * party_slots  # None 表示我方欄位

    def append_group(g: int):
        slots.extend(groups.get(g, []))

    def slot_ref(ref: dict, source: dict):
        op = ref["operand"]
        if op < party_slots:
            inv.add(-2, dict(source, resolution=f"我方第 {op} 欄，依出擊選擇而定"))
        elif op < len(slots):
            unit = slots[op]
            inv.add(int(unit["battle_fig"]), dict(source, resolution=f"欄位 {op}：地圖 {mp} 群組 {unit['group']} 的戰鬥圖"))
        else:
            line = inv.script_line(ref.get("script", ""), ref.get("scene_index"), ref.get("line"))
            inv.unresolved.append(dict(source, operand=op, simulated_slots=len(slots),
                                       authored_speaker=(line or {}).get("speaker")))

    def dialogue(action: dict, source: dict):
        ref = action.get("native_dialogue_ref")
        if ref:
            src = dict(source, control=ref["control"], operand=ref["operand"])
            if ref["control"] in ("FFED", "FFEC"):
                slot_ref(ref, src)
            else:
                inv.resolve_identity(ref["operand"], src)
        elif action.get("speaker") is not None and action["speaker"] >= 0:
            inv.add(int(action["speaker"]), dict(source, resolution="劇本靜態 speaker"))

    seen: set[int] = set()

    def run(actions, source: dict):
        for action in actions or []:
            if action.get("type") == "spawn_group":
                for call in action.get("native_spawns") or []:
                    if call.get("group", -1) >= 0:
                        append_group(call["group"])
                    else:
                        inv.notes.append(dict(source, note="增援群組取自執行期狀態，之後的欄位編號可能位移",
                                              group_from_state=call.get("group_from_state")))
            elif action.get("type") == "dialogue":
                seen.add(id(action.get("native_dialogue_ref")))
                dialogue(action, source)

    events = sc.get("events") or []
    start = [e for e in events if e.get("trigger") == "on_battle_start"]
    later = sorted((e for e in events if e.get("trigger") != "on_battle_start"),
                   key=lambda e: (e.get("when") or {}).get("turn", 999))
    pending_start: list[tuple[dict, dict]] = []
    for ev in start:
        for action in ev.get("do") or []:
            if action.get("type") == "spawn_group":
                for call in action.get("native_spawns") or []:
                    append_group(call["group"])
            elif action.get("type") == "dialogue":
                pending_start.append((action, {"file": rel, "event": ev.get("id")}))
    for g in sc.get("initial_groups") or []:
        append_group(g)
    after_start = list(slots)
    for action, source in pending_start:
        seen.add(id(action.get("native_dialogue_ref")))
        dialogue(action, source)
    snapshots: list[tuple[int, list]] = [(0, list(slots))]  # (回合, 該回合事件之後的欄位)
    for ev in later:
        run(ev.get("do"), {"file": rel, "event": ev.get("id")})
        snapshots.append(((ev.get("when") or {}).get("turn", 999), list(slots)))
    after_events = list(slots)

    def roster_before(round_lt):
        """`native_when.round_lt` 的程式只在該回合前觸發，只計入更早回合的增援。"""
        if round_lt is None:
            return list(after_events)
        chosen = snapshots[0][1]
        for turn, snap in snapshots:
            if turn < round_lt:
                chosen = snap
        return list(chosen)

    # 死亡程式與原生回合事件各自從回合事件之後的欄位出發，程式內的增援依序追加。
    for key, program in (sc.get("native_death_programs") or {}).items():
        gates = [a.get("native_when", {}).get("round_lt") for a in program if a.get("native_when")]
        slots[:] = roster_before(min(g for g in gates if g is not None) if any(g is not None for g in gates) else None)
        run(program, {"file": rel, "death_program": key})
    for ev in sc.get("native_turn_events") or []:
        slots[:] = list(after_events)
        run(ev.get("actions"), {"file": rel, "native_turn_event": ev.get("event_id")})
    slots[:] = list(after_events)
    rest: list = []
    walk_refs(sc, rest)
    for ref in rest:
        if id(ref) in seen:
            continue
        seen.add(id(ref))
        dialogue({"type": "dialogue", "native_dialogue_ref": ref}, {"file": rel, "other": "結果處理器或欄位事件"})
    inv.rosters[ch] = {"party_slots": party_slots, "after_start": after_start, "after_events": after_events, "map": mp}
    return slots, party_slots


def binding_slot(inv: Inventory, rel: str, ref: dict, source: dict) -> bool:
    """過場的欄位參照。原版玩家第 N 戰的前後處理器是 raw ch(N-1)，對白來自 FDTXT_0N，
    所以以 source_dat 的章號找該章戰場陣列：戰後用回合事件之後的陣列，戰前用開戰時的陣列。
    序章王城（FDTXT_033）用 map32 的過場演員表。"""
    m = re.match(r"FDTXT_(\d+)$", ref.get("source_dat", ""))
    chapter = int(m.group(1)) if m else -1
    op = ref["operand"]
    if chapter == 33:
        roster = inv.read(ROSTER32)["units"]
        if 0 <= op < len(roster):
            inv.add(int(roster[op]["battle_fig"]), dict(source, resolution=f"序章 map32 演員表第 {op} 位"))
            return True
        return False
    info = inv.rosters.get(chapter)
    if not info:
        return False
    if op < info["party_slots"]:
        inv.add(-2, dict(source, resolution=f"第 {chapter} 章我方第 {op} 欄"))
        return True
    for label in (("after_events", "after_start") if "_post" in rel else ("after_start", "after_events")):
        roster = info[label]
        if op < len(roster):
            unit = roster[op]
            inv.add(int(unit["battle_fig"]), dict(source, resolution=(
                f"第 {chapter} 章戰場欄位 {op}（{'回合事件後' if label == 'after_events' else '開戰時'}）："
                f"地圖 {info['map']} 群組 {unit['group']}")))
            return True
    return False


def bindings(inv: Inventory):
    for path in sorted(glob.glob(os.path.join(inv.root, "remake/assets/cutscenes/bindings/*.json"))):
        rel = os.path.relpath(path, inv.root)
        doc = inv.read(rel)
        for key, override in (doc.get("dialogue_overrides") or {}).items():
            for line in override.get("lines") or []:
                ref = line.get("native_dialogue")
                if not ref:
                    continue
                source = {"file": rel, "dialogue": key, "line": line.get("line"),
                          "control": ref["control"], "operand": ref["operand"]}
                if ref["control"] in ("FFEF", "FFEE"):
                    inv.resolve_identity(ref["operand"], source)
                    continue
                if binding_slot(inv, rel, ref, source):
                    continue
                script = override.get("script", "")
                if script and not script.startswith("assets/"):
                    script = "assets/story/" + script
                authored = inv.script_line(script, override.get("scene_index"), line.get("line"))
                speaker = (authored or {}).get("speaker")
                if speaker is not None and speaker >= 0:
                    inv.add(int(speaker), dict(source, resolution="過場欄位參照：取作者轉寫的說話者（推論）"))
                else:
                    inv.unresolved.append(dict(source, authored_speaker=speaker,
                                               text=((authored or {}).get("text") or "")[:40]))


def campaign(inv: Inventory):
    nodes = inv.read(CAMPAIGN)["nodes"]
    for name, node in nodes.items():
        for line in node.get("lines") or []:
            if line.get("speaker") is not None and line["speaker"] >= 0:
                inv.add(int(line["speaker"]), {"file": CAMPAIGN, "node": name, "resolution": "節點靜態 speaker"})
        refs: list = []
        walk_refs(node, refs)
        for ref in refs:
            source = {"file": CAMPAIGN, "node": name, "control": ref["control"], "operand": ref["operand"]}
            if ref["control"] in ("FFEF", "FFEE"):
                inv.resolve_identity(ref["operand"], source)
            else:
                inv.unresolved.append(source)
        if node.get("script") and node.get("scene"):
            doc = inv.read("remake/" + node["script"])
            for scene in doc.get("scenes") or []:
                if scene.get("name") == node["scene"] or scene.get("title") == node["scene"]:
                    for line in scene.get("lines") or []:
                        if line.get("speaker") is not None and line["speaker"] >= 0:
                            inv.add(int(line["speaker"]), {"file": "remake/" + node["script"], "node": name,
                                                           "resolution": "節點引用的劇本場景"})


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--out", help="寫出完整盤點 JSON")
    ap.add_argument("--check", action="store_true", help="有說話者缺 HD 頭像就以結束碼 1 結束")
    args = ap.parse_args()
    inv = Inventory(args.root)

    collect_party(inv)
    collect_joins(inv)
    promotions = promoted_targets(inv)
    for ch in range(1, 31):
        scenario_chapter(inv, ch)
    bindings(inv)
    campaign(inv)

    # 升級對白與所有我方參照：成員的基本頭像與可達的轉職頭像
    party_portraits = sorted(set(inv.party_identities.values()))
    promoted = sorted({t for p in party_portraits for t in promotions.get(p, [])})
    for p in party_portraits:
        inv.add(p, {"source": "升級對白與我方參照", "resolution": "成員基本頭像"})
    for p in promoted:
        inv.add(p, {"source": "升級對白與我方參照", "resolution": "轉職後頭像（教會轉職可達）"})
    inv.uses.pop(-2, None)  # 我方欄位已由上面兩行涵蓋

    catalog = inv.read(CATALOG)
    hd = sorted({a["speaker_id"] for a in catalog["assets"]
                 if a.get("role") == "story_portrait_hd_frame" and a.get("speaker_id") is not None})
    names = inv.read(NAMES)
    speakers = []
    for speaker in sorted(inv.uses):
        uses = inv.uses[speaker]
        kinds = collections.Counter(u.get("resolution", "") for u in uses)
        speakers.append({
            "speaker": speaker,
            "name": (names.get(str(speaker)) or {}).get("name"),
            "has_hd": speaker in hd,
            "has_original": 0 <= speaker < ORIGINAL_PORTRAITS,
            "promoted_target": speaker in promoted,
            "use_count": len(uses),
            "resolutions": dict(kinds),
            "examples": uses[:6],
        })
    missing = [s["speaker"] for s in speakers if not s["has_hd"]]
    out = {
        "schema_version": 2,
        "issues": ["https://github.com/wicanr2/fd2_re/issues/320",
                   "https://github.com/wicanr2/fd2_re/issues/343"],
        "generated_by": "tools/fd2_dialogue_speaker_inventory.py",
        "inputs": {rel: sha256(args.root, rel) for rel in sorted(inv.inputs)},
        "hd_speakers": hd,
        "party_portraits": party_portraits,
        "promoted_portraits": promoted,
        "missing_hd": missing,
        "missing_hd_non_promoted": [s for s in missing if s not in promoted],
        "speakers": speakers,
        "unresolved": inv.unresolved,
        "notes": inv.notes,
    }
    if args.out:
        with open(args.out, "w", encoding="utf-8") as fh:
            json.dump(out, fh, ensure_ascii=False, indent=1)
            fh.write("\n")
    print(f"說話者 {len(speakers)} 個，有 HD {len(speakers) - len(missing)} 個，缺 HD {len(missing)} 個")
    print("缺 HD（轉職頭像）：", [s for s in missing if s in promoted])
    print("缺 HD（其他）：", out["missing_hd_non_promoted"])
    print("未解析參照：", len(inv.unresolved))
    if args.check and (missing or inv.unresolved):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

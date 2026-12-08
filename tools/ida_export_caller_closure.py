"""計算目標函式的直接呼叫者閉包，檢查是否都經過指定的屏障函式，以及屏障底下有沒有寫入某個全域。

本腳本只供使用者授權的 IDA Pro Docker 流程使用（`tools/ida.sh`）：

    tools/ida.sh ida_export_caller_closure.py <輸出 JSON> barrier=1a30b watch=51aac 1548e [其他目標…]

`tools/ida.sh` 只轉交 `FD2_IDA_ADDRESSES`，所以選項用前綴寫在位址清單裡：

- `barrier=<函式>`：屏障函式。
- `watch=<全域>`：監看的資料位址，可重複。
- `stop=<函式>`：往下走時不展開的函式（例如不返回的 `exit`），可重複。
- `table=<owner>:<表址>:<筆數>`：owner 經 `call [表址+索引*4]` 間接呼叫的函式表，表項當成 owner 的
  callee 一起走，可重複。表址要用指令裡的實際位移，不用導覽名稱推。

輸出：

- `targets[].ancestors`：從目標沿 IDA 直接 code xref（`call`／`jmp`）往上走到的函式，走到屏障就停。

呼叫邊只算 `call`，以及跳到函式開頭的 `jmp`（尾呼叫）；跳進其他函式中段的 `jmp` 是編譯器共用的函式收尾，
不算呼叫邊。
- `targets[].escapes`：沒有直接呼叫者的祖先（不經屏障）。它們可能經函式指標或跳表進入，所以另列
  指向函式開頭的 data xref；這一欄非空時不能宣稱「只經屏障可達」。
- `barrier.callers`：屏障的每個直接呼叫點與前 6 條指令。
- `barrier.descendants`：屏障沿直接呼叫（加上 `table=` 指定的表項）往下可達的函式，`stop=` 的函式不展開。
- `barrier.uncovered_indirect_calls`：屏障與後代裡經暫存器或記憶體運算元的 `call`／`jmp`（IDA 已解成跳表的
  `jmp` 除外）、位移是否已由 `table=` 涵蓋，以及從屏障到所屬函式的一條最短呼叫鏈。未涵蓋的項目是這次閉包
  看不到的去向。
- `watch[].writers`：寫入監看位址的指令（IDA data xref，型別為寫）、所屬函式是否在屏障的後代裡，以及從屏障
  到該函式的一條最短直接呼叫鏈（廣度優先，只證明可達，不代表執行期會走）。

只含 IDA 直接 xref；經暫存器、指標或跳表的間接呼叫與間接寫入都不在內，輸出的 `limitation` 欄寫明。
語意判讀不在這裡做，寫進證據檔並標推論等級。
"""

import hashlib
import json
import os
from collections import deque

import ida_auto
import ida_bytes
import ida_funcs
import ida_lines
import ida_xref
import idaapi
import idautils
import idc


def func_start(ea):
    fn = ida_funcs.get_func(ea)
    return fn.start_ea if fn else None


def insn(ea):
    size = idc.get_item_size(ea)
    return {
        "address": hex(ea),
        "bytes": ida_bytes.get_bytes(ea, size).hex() if size > 0 else "",
        "text": ida_lines.tag_remove(idc.generate_disasm_line(ea, 0) or ""),
    }


def previous(ea, count):
    out = []
    current = ea
    for _ in range(count):
        current = idc.prev_head(current, 0)
        if current == idaapi.BADADDR:
            break
        out.append(insn(current))
    return list(reversed(out))


def code_refs_to(target):
    """直接 code xref（call／jmp），排除函式內部的一般流程。"""
    out = []
    for ref in idautils.XrefsTo(target, 0):
        if not ref.iscode:
            continue
        if ref.type not in (ida_xref.fl_CN, ida_xref.fl_CF, ida_xref.fl_JN, ida_xref.fl_JF):
            continue
        out.append(ref.frm)
    return sorted(set(out))


def data_refs_to(target):
    return sorted({ref.frm for ref in idautils.XrefsTo(target, 0) if not ref.iscode})


def callers_of(fn):
    out = {}
    for site in code_refs_to(fn):
        owner = func_start(site)
        if owner is None or owner == fn:
            continue
        out.setdefault(owner, []).append(site)
    return out


def callees_of(fn):
    out = set()
    f = ida_funcs.get_func(fn)
    if not f:
        return out
    for head in idautils.Heads(f.start_ea, f.end_ea):
        if not idc.is_code(idc.get_full_flags(head)):
            continue
        for ref in idautils.XrefsFrom(head, 0):
            if not ref.iscode:
                continue
            if ref.type not in (ida_xref.fl_CN, ida_xref.fl_CF, ida_xref.fl_JN, ida_xref.fl_JF):
                continue
            callee = func_start(ref.to)
            # jmp 只有跳到函式開頭才算尾呼叫；跳進別的函式中段是編譯器共用的收尾（例如
            # 0x1A7B8 jmp loc_10B46 落在 0x1088D 的 add esp／pop／retn），不是呼叫。
            if ref.type in (ida_xref.fl_JN, ida_xref.fl_JF) and callee != ref.to:
                continue
            if callee is not None and callee != fn:
                out.add(callee)
    return out


def uncovered_indirect_calls(functions, stops, tables):
    """列出這些函式裡經暫存器或記憶體運算元的 call／jmp，扣掉 `table=` 已涵蓋的表址。"""
    covered = {(owner, base) for owner, base, _ in tables}
    covered_bases = {base for _, base, _ in tables}
    out = []
    for fn in sorted(functions):
        if fn in stops:
            continue
        f = ida_funcs.get_func(fn)
        if not f:
            continue
        for head in idautils.Heads(f.start_ea, f.end_ea):
            if not idc.is_code(idc.get_full_flags(head)):
                continue
            mnem = idc.print_insn_mnem(head)
            if mnem not in ("call", "jmp"):
                continue
            op_type = idc.get_operand_type(head, 0)
            if op_type in (idc.o_near, idc.o_far):
                continue
            # 跳表（switch）由 IDA 解成一般流程，不算跨函式呼叫。
            if mnem == "jmp" and idaapi.get_switch_info(head) is not None:
                continue
            value = idc.get_operand_value(head, 0)
            out.append(
                {
                    "function": f"{fn:#x} {idc.get_func_name(fn) or ''}".strip(),
                    "function_start": fn,
                    "instruction": insn(head),
                    "displacement": hex(value) if value else None,
                    "covered_by_table": value in covered_bases,
                }
            )
    return out


def main():
    ida_auto.auto_wait()
    input_path = idc.get_input_file_path()
    with open(input_path, "rb") as source:
        raw = source.read()
    targets = []
    barrier = None
    watches = []
    stops = set()
    tables = []
    for token in os.environ.get("FD2_IDA_ADDRESSES", "").split():
        if token.startswith("barrier="):
            barrier = int(token.split("=", 1)[1], 16)
        elif token.startswith("watch="):
            watches.append(int(token.split("=", 1)[1], 16))
        elif token.startswith("stop="):
            stops.add(int(token.split("=", 1)[1], 16))
        elif token.startswith("table="):
            owner_text, base_text, count_text = token.split("=", 1)[1].split(":")
            tables.append((int(owner_text, 16), int(base_text, 16), int(count_text)))
        else:
            targets.append(int(token, 16))

    # 函式表：把表項當成 owner 的額外 callee（間接呼叫），表項值直接讀 dword。
    extra_callees = {}
    table_report = []
    for owner, base, count in tables:
        entries = []
        for index in range(count):
            value = ida_bytes.get_dword(base + index * 4)
            entry_fn = func_start(value)
            entries.append({"index": index, "value": hex(value), "function": hex(entry_fn) if entry_fn is not None else None})
            if entry_fn is not None:
                extra_callees.setdefault(owner, set()).add(entry_fn)
        table_report.append({"owner": hex(owner), "base": hex(base), "count": count, "entries": entries})

    report = {
        "tool": "tools/ida_export_caller_closure.py",
        "ida_version": idaapi.get_kernel_version(),
        "address_space": "IDA linear address (LE object base)",
        "input_file": os.path.basename(input_path),
        "input_size": len(raw),
        "input_md5": hashlib.md5(raw).hexdigest(),
        "input_sha256": hashlib.sha256(raw).hexdigest(),
        "limitation": "只含 IDA 直接 code／data xref；經暫存器、指標或跳表的間接呼叫與間接寫入不在內",
        "barrier": None,
        "watch": [],
        "stops": [],
        "tables": [],
        "targets": [],
    }

    descendants = set()
    parent = {}
    if barrier is not None:
        queue = deque([barrier])
        while queue:
            fn = queue.popleft()
            if fn in stops:
                continue
            for callee in sorted(callees_of(fn) | extra_callees.get(fn, set())):
                if callee not in descendants and callee != barrier:
                    descendants.add(callee)
                    parent[callee] = fn
                    queue.append(callee)
        report["barrier"] = {
            "function": hex(barrier),
            "callers": [
                {
                    "site": hex(site),
                    "function": hex(owner),
                    "instruction": insn(site),
                    "previous": previous(site, 6),
                }
                for owner, sites in sorted(callers_of(barrier).items())
                for site in sites
            ],
            "data_refs_to_start": [hex(x) for x in data_refs_to(barrier)],
            "descendants": [hex(x) for x in sorted(descendants)],
            "uncovered_indirect_calls": uncovered_indirect_calls({barrier} | descendants, stops, tables),
        }

    def chain_from_barrier(fn):
        if fn not in descendants:
            return None
        chain = [fn]
        while chain[-1] != barrier:
            chain.append(parent[chain[-1]])
        return [f"{x:#x} {idc.get_func_name(x) or ''}".strip() for x in reversed(chain)]

    if report["barrier"] is not None:
        for entry in report["barrier"]["uncovered_indirect_calls"]:
            fn = entry.pop("function_start")
            entry["shortest_call_chain_from_barrier"] = (
                [f"{barrier:#x} {idc.get_func_name(barrier) or ''}".strip()] if fn == barrier else chain_from_barrier(fn)
            )

    report["stops"] = [f"{x:#x} {idc.get_func_name(x) or ''}".strip() for x in sorted(stops)]
    report["tables"] = table_report

    for watch in watches:
        writers = []
        for ref in idautils.XrefsTo(watch, 0):
            if ref.iscode or ref.type != ida_xref.dr_W:
                continue
            owner = func_start(ref.frm)
            writers.append(
                {
                    "instruction": insn(ref.frm),
                    "function": hex(owner) if owner is not None else None,
                    "function_is_barrier": owner == barrier,
                    "function_in_barrier_descendants": owner in descendants,
                    "shortest_call_chain_from_barrier": chain_from_barrier(owner) if owner is not None else None,
                }
            )
        report["watch"].append({"address": hex(watch), "writers": sorted(writers, key=lambda w: w["instruction"]["address"])})

    for target in targets:
        start = func_start(target) or target
        seen = {start}
        edges = []
        escapes = []
        reached_barrier = False
        queue = deque([start])
        while queue:
            fn = queue.popleft()
            callers = callers_of(fn)
            if not callers and fn != barrier:
                escapes.append({"function": hex(fn), "data_refs_to_start": [hex(x) for x in data_refs_to(fn)]})
            for owner, sites in sorted(callers.items()):
                edges.append({"callee": hex(fn), "caller": hex(owner), "sites": [hex(s) for s in sites]})
                if owner == barrier:
                    reached_barrier = True
                    continue
                if owner not in seen:
                    seen.add(owner)
                    queue.append(owner)
        report["targets"].append(
            {
                "target": hex(start),
                "reached_barrier": reached_barrier,
                "ancestors": [hex(x) for x in sorted(seen - {start})],
                "ancestors_in_barrier_descendants": all(x in descendants for x in seen) if barrier is not None else None,
                "escapes": escapes,
                "edges": edges,
            }
        )

    with open(os.environ["FD2_IDA_OUTPUT"], "w", encoding="utf-8") as out:
        json.dump(report, out, ensure_ascii=False, indent=2)
        out.write("\n")


main()
idc.qexit(0)

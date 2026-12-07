"""列出指定函式的每個直接呼叫點，附呼叫前的指令（推參數就在這裡）。

本腳本只供使用者授權的 IDA Pro Docker 流程使用（`tools/ida.sh`）：

    tools/ida.sh ida_export_call_sites.py <輸出 JSON> 11EB0 [其他函式…]

每個目標輸出 IDA 直接 code xref（`call`／`jmp`）的呼叫點，含所屬函式邊界、呼叫指令
本身與前 10 條指令的位址、原始位元組與反組譯文字。
經暫存器或指標的間接呼叫不在 IDA 直接 xref 裡，不在輸出內；輸出的 `limitation`
欄寫明這點。語意分類（例如哪個推參數是目的地）不在這裡做，寫進證據檔並標推論等級。
"""

import hashlib
import json
import os

import ida_auto
import ida_bytes
import ida_funcs
import ida_lines
import ida_xref
import idaapi
import idc

CONTEXT = 10


def func_info(ea):
    fn = ida_funcs.get_func(ea)
    if not fn:
        return None
    return {"start": hex(fn.start_ea), "end": hex(fn.end_ea), "name": idc.get_func_name(fn.start_ea) or None}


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


def main():
    ida_auto.auto_wait()
    input_path = idc.get_input_file_path()
    with open(input_path, "rb") as source:
        raw = source.read()
    context = CONTEXT
    targets = [int(a, 16) for a in os.environ.get("FD2_IDA_ADDRESSES", "").split()]
    report = {
        "tool": "tools/ida_export_call_sites.py",
        "ida_version": idaapi.get_kernel_version(),
        "address_space": "IDA linear address (LE object base)",
        "input_file": os.path.basename(input_path),
        "input_size": len(raw),
        "input_md5": hashlib.md5(raw).hexdigest(),
        "input_sha256": hashlib.sha256(raw).hexdigest(),
        "context_instructions": context,
        "limitation": "只含 IDA 直接 code xref；經暫存器或指標的間接呼叫不在內",
        "targets": [],
    }
    for target in targets:
        sites = []
        current = ida_xref.get_first_cref_to(target)
        while current != idaapi.BADADDR:
            sites.append(current)
            current = ida_xref.get_next_cref_to(target, current)
        entries = []
        for ea in sorted(set(sites)):
            entry = insn(ea)
            entry["function"] = func_info(ea)
            entry["before"] = previous(ea, context)
            entries.append(entry)
        report["targets"].append({"address": hex(target), "call_sites": entries})
    with open(os.environ["FD2_IDA_OUTPUT"], "w", encoding="utf-8") as out:
        json.dump(report, out, ensure_ascii=False, indent=2)
        out.write("\n")
    idc.qexit(0)


if __name__ == "__main__":
    main()

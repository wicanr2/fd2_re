#!/usr/bin/env python3
"""盤點 fd2-game PORTING.json 裡仍標 `r8` 的 Go 函式（唯讀，不改任何檔）。

用法：rust_porting_r8_inventory.py [--list] <remake-rs 目錄>

`r8` 的來源是階段 0 的骨架：沒有產生 Rust 函式的 Go 函式一律標 `r8`，之後移植的函式不一定回頭改狀態。
這支工具把每一筆 `r8` 分成：

- `stale`：Rust 原始碼裡有 ``Go：`<檔>:<行>`，`func …<名稱>(`` 註解，且註解後第一個函式本體不是只有
  `todo!(`。這類已經移植，狀態該改 `ported`。
- `hd`：Go 檔名以 `modern` 開頭，或函式名含 `ModernHD`／`modernHD`（R6 範圍）。
- `shot`：函式名含 `Shot`（截圖模式，120 範圍表歸 `fd2-tools`）。
- `other`：其餘。它們在 Rust 沒有同名註解，可能真的沒移植，也可能被改名或併進別的函式（例如商店販賣在
  `native_shop_ui/native_shop_sell_ui.rs` 重新組織），要逐項看程式判定，不能只看這個數字。

輸出各類數量與 `other` 依 Go 檔的分布；`--list` 另列每一筆。
"""
import collections
import glob
import json
import os
import re
import sys

REF = re.compile(r"Go：`([A-Za-z0-9_]+\.go):\d+`[，,]\s*`func (?:\([^)]*\) )?([A-Za-z0-9_]+)\(")
FN = re.compile(r"\n\s*(?:pub(?:\([a-z]+\))? )?(?:const )?fn [^{;]*\{")


def body_after(text, pos):
    m = FN.search(text, pos)
    if not m:
        return None
    depth, start = 0, m.end() - 1
    for p in range(start, len(text)):
        if text[p] == '{':
            depth += 1
        elif text[p] == '}':
            depth -= 1
            if depth == 0:
                return text[start + 1:p]
    return None


def main(argv):
    listing = '--list' in argv
    args = [a for a in argv if a != '--list']
    if len(args) != 1:
        raise SystemExit(__doc__)
    root = args[0]
    porting = json.load(open(os.path.join(root, 'crates/fd2-game/PORTING.json'), encoding='utf-8'))
    refs = set()
    for path in glob.glob(os.path.join(root, 'crates/**/*.rs'), recursive=True):
        text = open(path, encoding='utf-8').read()
        for m in REF.finditer(text):
            body = body_after(text, m.end())
            if body is not None and body.strip().startswith('todo!('):
                continue
            refs.add((m.group(1), m.group(2)))
    rows = []

    def walk(o):
        if isinstance(o, dict):
            go, fns = o.get('go'), o.get('functions')
            if isinstance(go, str) and isinstance(fns, list):
                for f in fns:
                    if isinstance(f, dict) and f.get('status') == 'r8':
                        rows.append((os.path.basename(go), f['name']))
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)

    walk(porting)
    kinds = collections.OrderedDict((k, []) for k in ('stale', 'hd', 'shot', 'other'))
    for go, name in rows:
        if (go, name) in refs:
            kinds['stale'].append((go, name))
        elif go.startswith('modern') or 'ModernHD' in name or 'modernHD' in name:
            kinds['hd'].append((go, name))
        elif 'Shot' in name:
            kinds['shot'].append((go, name))
        else:
            kinds['other'].append((go, name))
    print(f'r8 合計 {len(rows)}')
    for k, v in kinds.items():
        print(f'  {k}\t{len(v)}')
    print('other 依 Go 檔：')
    for go, n in collections.Counter(go for go, _ in kinds['other']).most_common():
        print(f'  {n}\t{go}')
    if listing:
        for k, v in kinds.items():
            for go, name in v:
                print(f'{k}\t{go}\t{name}')


if __name__ == '__main__':
    main(sys.argv[1:])

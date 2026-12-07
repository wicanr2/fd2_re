#!/usr/bin/env python3
"""複製一份 FD2.SAV，改寫某個章節槽的系統設定位元組。

原版系統選單 `0x1728C` 切換的四個位元組由存檔流程寫進章節槽後設資料 +6..+9
（`0x51AAB`、`0x53AF9`、`0x51E61`、`0x51E62`），標題 LOAD 時照原樣還原。玩家在戰場
關掉戰鬥演出再存檔，得到的就是 +7 為 1 的槽。本工具只改這一個位元組並重算校驗和，
用來為兩側對拍建立同一份輸入；它仍是建構槽，收據要寫明槽來源與改了哪個位元組。

用法：
  fd2_slot_system_option.py <來源 FD2.SAV> <輸出 FD2.SAV> --slot 0 --raw-53af9 1

只接受 0／1，與 `NativeSystemOptions::validate` 相同；空槽（章號 0xFF）拒收。
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fd2save  # noqa: E402

# 章節槽後設資料（slot 起點 + ROSTER_SIZE）內的偏移。
META_RAW_53AF9 = 7


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--slot", type=int, required=True)
    parser.add_argument("--raw-53af9", type=int, required=True, choices=(0, 1))
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit(f"輸出已存在，不覆寫：{args.output}")
    stored = args.source.read_bytes()
    plain = bytearray(fd2save.decode(stored))
    start, _ = fd2save.slot_bounds(args.slot)
    meta = start + fd2save.ROSTER_SIZE
    if plain[meta] == 0xFF:
        raise SystemExit(f"槽 {args.slot} 是空槽")
    before = plain[meta + META_RAW_53AF9]
    if before not in (0, 1):
        raise SystemExit(f"槽 {args.slot} 的 0x53AF9 位元組是 {before:#x}，不是 0／1")
    plain[meta + META_RAW_53AF9] = args.raw_53af9
    out = fd2save.encode(bytes(plain))
    if fd2save.decode(out)[meta + META_RAW_53AF9] != args.raw_53af9:
        raise SystemExit("寫回後讀不到新值")
    args.output.write_bytes(out)
    print(f"source_sha256={hashlib.sha256(stored).hexdigest()}")
    print(f"output_sha256={hashlib.sha256(out).hexdigest()}")
    print(f"slot={args.slot} raw_53af9 {before}->{args.raw_53af9}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

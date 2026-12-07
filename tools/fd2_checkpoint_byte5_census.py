#!/usr/bin/env python3
"""統計原版 oracle 檢查點裡戰鬥中單位記錄 `+5` 的取值。

dosgolem oracle 的 `checkpoint-*.json` 每筆 `units` 都帶 `byte5`。非戰鬥畫面（城鎮、整備）
時記錄區會留下殘值，所以只取看起來是有效戰場記錄的那些：`camp` 為 0／1／2、等級 1..99、
座標不超過 60、HP 不超過 999，而且 `view.round` 非零。

用法：
  fd2_checkpoint_byte5_census.py <輸出 JSON> <oracle run 目錄>...
  fd2_checkpoint_byte5_census.py <輸出 JSON> --chapters docs/data/rust-parity-chapters.json [--root .]

輸出各值出現次數、帶指定位元的筆數與前幾筆樣本。
"""

from __future__ import annotations

import argparse
import glob
import json
from pathlib import Path


def valid_battle_unit(checkpoint: dict, unit: dict) -> bool:
    if "byte5" not in unit or not (checkpoint.get("view") or {}).get("round"):
        return False
    return (unit.get("camp") in (0, 1, 2) and 0 < unit.get("level", 0) <= 99
            and unit.get("x", 99) <= 60 and unit.get("y", 99) <= 60 and unit.get("hp", 0) <= 999)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("output", type=Path)
    parser.add_argument("runs", nargs="*", type=Path)
    parser.add_argument("--chapters", type=Path, help="rust-parity-chapters.json：取每章的 oracle 目錄")
    parser.add_argument("--root", type=Path, default=Path("."), help="--chapters 內相對路徑的根目錄")
    parser.add_argument("--mask", type=lambda v: int(v, 0), default=0x04, help="要找的位元（預設 0x04）")
    args = parser.parse_args()
    runs = list(args.runs)
    if args.chapters:
        runs += [args.root / c["oracle"] for c in json.loads(args.chapters.read_text())["chapters"]]
    values: dict[int, int] = {}
    samples, checkpoints, total = [], 0, 0
    for run in runs:
        files = sorted(glob.glob(str(run / "checkpoint-*.json")))
        if not files:
            raise SystemExit(f"{run} 沒有 checkpoint-*.json")
        for path in files:
            checkpoint = json.loads(Path(path).read_text())
            checkpoints += 1
            for unit in checkpoint.get("units") or []:
                if not valid_battle_unit(checkpoint, unit):
                    continue
                total += 1
                value = unit["byte5"]
                values[value] = values.get(value, 0) + 1
                if value & args.mask and len(samples) < 20:
                    samples.append({"checkpoint": path, "index": unit.get("index"), "byte5": hex(value)})
    report = {
        "schema": 1,
        "kind": "fd2_checkpoint_byte5_census",
        "runs": [str(r) for r in runs],
        "checkpoints": checkpoints,
        "unit_samples": total,
        "mask": hex(args.mask),
        "with_mask": sum(n for v, n in values.items() if v & args.mask),
        "values": {hex(v): n for v, n in sorted(values.items())},
        "samples_with_mask": samples,
    }
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n")
    print(f"runs={len(runs)} checkpoints={checkpoints} unit_samples={total} "
          f"with_mask={report['with_mask']} values={report['values']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

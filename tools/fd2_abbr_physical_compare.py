#!/usr/bin/env python3
"""#335 敵方物理簡略演出：原版逐 delay 畫面與 Rust 預算畫面逐張比對。

原版側：dosgolem oracle 以 `FD2_ORACLE_FRAMES=1 FD2_ORACLE_FRAME_EIP=0x375B2`
（`j___delay` 入口）、`FD2_ORACLE_FRAME_STRIDE=0`、`FD2_ORACLE_MAP_STATE=1` 擷取的
`frames/frames.jsonl` 與 PNG（調色盤索引圖）。每一張是某次 `delay(ms)` 開始時的
VGA 與 DAC，也就是那段停留期間玩家看到的畫面。

Rust 側：章重播以 `FD2_PARITY_ABBR_DUMP` 寫出的 `abbr-NN/`（`steps.json`、
`frames.bin`、`dacs.bin`）。`hold_ms` 大於 0 的步驟對應一次原版 `delay`；
`hold_ms` 為 0 的步驟（開頭的 `0x11CAC(0)` 畫面、反擊前的 `0x1E611`）不是 delay，
不參與配對。

用法：
  fd2_abbr_physical_compare.py <原版 run 目錄> <Rust abbr-NN 目錄> <輸出 JSON>
      --from-step N --to-step M

`--from-step`／`--to-step` 是原版追蹤裡這一次簡略鏈的 `0x154F5` 與 `0x15627` 進入
步數；取區間內的 delay 畫面。`0x15627` 第一個呼叫 `0x134E4` 只把姿勢歸零再
delay(20)，不重畫，那張通常與前一張相同而沒被存下；`0x15627` 之後 `--tail-steps`
步內若有 delay 畫面，才把它算成這一張。

oracle 的 `captureFrame` 在索引像素與上一張存下的畫面相同時不存檔（`sum == frameLast`），
所以兩次 delay 之間畫面沒變時原版只留一張。比對前照同一規則處理 Rust 側：與前一張
（第一張則與視窗前原版最後一張）索引像素相同的 delay 畫面併入前一張，停留時間相加。
被併掉的畫面只少了那一刻的 DAC，像素相同已由前一張比過。

合併後兩邊張數不同即失敗。像素以索引值比，DAC 以 6 位元值比；不遮蔽任何像素。

結果分三級：
- `MATCH`：每張索引像素與 DAC 全等。
- `BASE_ONLY`：演出層一致，差異只來自鏈開始時的地圖底圖。判定方式：把 Rust 每張與所在段
  的起始畫面（`hold_ms` 為 0 的步驟，即 `0x11CAC(0)` 與 `0x1E611` 重繪）相比，凡是 Rust
  畫過的像素（框、血條、閃色、特效、剪影）必須全等於原版；其餘差異像素必須在段內第一張
  就存在且之後只減不增；DAC 差異只能落在 `0xE0..0xEF`（`0xE0EF` 色盤循環區）。
  對拍重播沒有同步原版 BIOS tick，單位走路影格、色盤循環相位與其他狀態差異會留在底圖。
- `DIFF`：其他情形。

另外比對鏈開始時的單位記錄（`start_record_diffs`）：原版取視窗內第一張 delay 畫面的
`units`（第一格開框，還沒有任何揮擊），Rust 取 `steps.json` 的 `start_state.units`，逐筆比
`x`、`y` 與 `+5`（`byte5`）。Rust 在第一次呈現前已完成結算，攻守雙方的記錄是結算後的值，
所以不比這兩筆。這一項不影響上面的畫面分級。
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

from PIL import Image

DELAY_EIP = "0x375B2"
VGA_SIZE = 320 * 200
PALETTE_CYCLE = range(0xE0, 0xF0)


def oracle_frames(run: Path, from_step: int, to_step: int, tail_steps: int) -> tuple[bytes | None, list[dict]]:
    rows = [json.loads(l) for l in (run / "frames" / "frames.jsonl").read_text().splitlines() if l.strip()]
    rows.sort(key=lambda r: r["step"])
    before = [r for r in rows if r["step"] < from_step]
    previous = Image.open(run / "frames" / before[-1]["file"]).tobytes() if before else None
    rows = [r for r in rows if r.get("eip") == DELAY_EIP and r["step"] >= from_step]
    picked = [r for r in rows if r["step"] <= to_step + tail_steps]
    out = []
    for r in picked:
        img = Image.open(run / "frames" / r["file"])
        if img.mode != "P" or img.size != (320, 200):
            raise SystemExit(f"{r['file']} 不是 320x200 調色盤圖")
        pixels = img.tobytes()
        if hashlib.sha256(pixels).hexdigest() != r["indexed_sha256"]:
            raise SystemExit(f"{r['file']} 的索引像素與 frames.jsonl 雜湊不符")
        if not r.get("map_runtime_valid"):
            raise SystemExit(f"{r['file']} 沒有有效的 map_runtime（需要 FD2_ORACLE_MAP_STATE=1）")
        dac = bytes.fromhex(r["map_runtime"]["palette_dac6_hex"])
        out.append({"step": r["step"], "file": r["file"], "pixels": pixels, "dac": dac, "units": r.get("units"),
                    "png_sha256": hashlib.sha256((run / "frames" / r["file"]).read_bytes()).hexdigest()})
    return previous, out


def start_record_diffs(original: list[dict], meta: dict) -> list[dict] | None:
    """鏈開始時攻守雙方以外的記錄：原版第一張 delay 畫面與 Rust start_state 的 x、y、+5。"""
    if not original or not original[0].get("units"):
        return None
    skip = {meta["actor_after"]["index"], meta["target_after"]["index"]}
    orig = {u["index"]: u for u in original[0]["units"]}
    diffs = []
    for u in meta["start_state"]["units"]:
        if u["index"] in skip:
            continue
        o = orig.get(u["index"])
        if o is None:
            diffs.append({"index": u["index"], "field": "missing_in_original"})
            continue
        for key in ("x", "y", "byte5"):
            if o[key] != u[key]:
                diffs.append({"index": u["index"], "field": key, "original": o[key], "rust": u[key]})
    return diffs


def rust_frames(dump: Path, previous: bytes | None) -> tuple[dict, list[dict]]:
    meta = json.loads((dump / "steps.json").read_text())
    frames = (dump / "frames.bin").read_bytes()
    dacs = (dump / "dacs.bin").read_bytes()
    steps = meta["steps"]
    out = []
    segment, segment_base = -1, None
    for i, s in enumerate(steps):
        end = steps[i + 1]["start_ms"] if i + 1 < len(steps) else meta["total_ms"]
        hold = end - s["start_ms"]
        f, d = s["frame"], s["dac"]
        pixels = frames[f * VGA_SIZE:(f + 1) * VGA_SIZE]
        if hold <= 0:
            segment, segment_base = segment + 1, pixels
            continue
        last = out[-1]["pixels"] if out else previous
        if pixels == last:
            if out:
                out[-1]["hold_ms"] += hold
                out[-1]["merged_steps"].append(i)
                out[-1]["sounds"] = out[-1]["sounds"] + s["sounds"]
            continue
        out.append({"step": i, "hold_ms": hold, "sounds": list(s["sounds"]), "merged_steps": [],
                    "pixels": pixels, "dac": dacs[d * 768:(d + 1) * 768],
                    "segment": segment, "segment_base": segment_base})
    return meta, out


def classify(original: list[dict], remake: list[dict]) -> tuple[list[dict], bool]:
    """逐張把差異分成演出層與底圖，回傳每張的分類與是否全為底圖差異。"""
    rows, base_only = [], True
    allowed: dict[int, set[int]] = {}
    for o, r in zip(original, remake):
        base = r["segment_base"]
        drawn_diff, base_diff, drawn_cells = 0, set(), set()
        for i, (p, q) in enumerate(zip(o["pixels"], r["pixels"])):
            if p == q:
                continue
            if base is None or q != base[i]:
                drawn_diff += 1
                # 地圖視窗從 VGA (4,4) 起，每格 24 像素。
                drawn_cells.add(((i % 320 - 4) // 24, (i // 320 - 4) // 24))
            else:
                base_diff.add(i)
        seg = r["segment"]
        if seg not in allowed:
            allowed[seg] = base_diff
        new_base = len(base_diff - allowed[seg])
        dac_outside = sorted({i // 3 for i, (p, q) in enumerate(zip(o["dac"], r["dac"]))
                              if p != q and i // 3 not in PALETTE_CYCLE})
        rows.append({"segment": seg, "drawn_diff_pixels": drawn_diff,
                     "drawn_diff_screen_cells": [list(c) for c in sorted(drawn_cells)],
                     "base_diff_pixels": len(base_diff),
                     "base_diff_not_in_segment_start": new_base, "dac_diff_outside_cycle": dac_outside})
        base_only = base_only and drawn_diff == 0 and new_base == 0 and not dac_outside
    return rows, base_only


def diff_box(a: bytes, b: bytes) -> dict | None:
    xs, ys, count = [], [], 0
    for i, (p, q) in enumerate(zip(a, b)):
        if p != q:
            count += 1
            xs.append(i % 320)
            ys.append(i // 320)
    if not count:
        return None
    return {"pixels": count, "x0": min(xs), "y0": min(ys), "x1": max(xs), "y1": max(ys)}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("oracle_run", type=Path)
    parser.add_argument("rust_dump", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--from-step", type=int, required=True)
    parser.add_argument("--to-step", type=int, required=True)
    parser.add_argument("--tail-steps", type=int, default=2000,
                        help="0x15627 到 0x134E4 的 delay 入口之間容許的指令數（預設 2000）")
    args = parser.parse_args()
    previous, original = oracle_frames(args.oracle_run, args.from_step, args.to_step, args.tail_steps)
    meta, remake = rust_frames(args.rust_dump, previous)
    report = {
        "schema": 1,
        "kind": "fd2_abbreviated_physical_frame_compare",
        "oracle_run": str(args.oracle_run),
        "rust_dump": str(args.rust_dump),
        "window": {"from_step": args.from_step, "to_step": args.to_step, "tail_steps": args.tail_steps},
        "original_delays": len(original),
        "rust_delays": len(remake),
        "rust_meta": {k: v for k, v in meta.items() if k != "steps"},
        "start_record_diffs": start_record_diffs(original, meta),
        "frames": [],
    }
    ok = len(original) == len(remake)
    layers, base_only = classify(original, remake)
    for i, (o, r) in enumerate(zip(original, remake)):
        box = diff_box(o["pixels"], r["pixels"])
        dac_diff = sum(1 for p, q in zip(o["dac"], r["dac"]) if p != q)
        report["frames"].append({
            "index": i, "original_step": o["step"], "original_file": o["file"],
            "original_png_sha256": o["png_sha256"], "rust_step": r["step"], "hold_ms": r["hold_ms"],
            "rust_merged_steps": r["merged_steps"], "rust_sounds": r["sounds"],
            "indexed_diff": box, "dac_components_different": dac_diff, **layers[i],
        })
        ok = ok and box is None and dac_diff == 0
    same_count = len(original) == len(remake)
    report["status"] = "MATCH" if ok else ("BASE_ONLY" if same_count and base_only else "DIFF")
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n")
    print(f"{report['status']} original={len(original)} rust={len(remake)} "
          f"start_record_diffs={report['start_record_diffs']}")
    for f in report["frames"]:
        if f["drawn_diff_pixels"] or f["base_diff_not_in_segment_start"] or f["dac_diff_outside_cycle"]:
            print(f"  #{f['index']} hold={f['hold_ms']} diff={f['indexed_diff']} dac={f['dac_components_different']}")
    return 0 if report["status"] != "DIFF" else 1


if __name__ == "__main__":
    sys.exit(main())

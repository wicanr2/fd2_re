#!/usr/bin/env python3
"""敵方指令 0..8 簡略演出：原版逐張畫面與 Rust 預算畫面比對。

戰鬥演出設定關閉（`0x53AF9` 非零）時，`0x15311` 把敵方指令 ID<10 交給
`funcs_1541F[ID]`。ID 0..3、8 的 `0x21227` 先跑 `0x1C4CC`（效果張，每張等 1 個
BIOS tick，`0x17AA9`），再跑 `0x1CD17`（10 張混色，同樣每張等 1 tick），扣 MP、
逐目標結算後由 `0x1DF58` 畫 22 張數字（每張 `delay(2)`，最後 `delay(500)`）。
ID 4..7 的 `0x213B7` 把 `0x1CD17` 換成 `0x1CAC7`（切換畫面用 `delay(90)`），
本工具目前只比對 `0x1CD17` 這一組。

原版側要兩次 dosgolem oracle 執行，輸入與建構槽相同：
- tick 執行：`FD2_ORACLE_FRAME_EIP=0x17AA9`，取效果張與混色張。
- delay 執行：`FD2_ORACLE_FRAME_EIP=0x375B2`，取數字張。
兩者都要 `FD2_ORACLE_FRAME_STRIDE=0`，EIP 追蹤含 `0x1C4CC,0x1CA89,0x1DF58,0x1D4F6`。
第 N 次施放的視窗由追蹤裡第 N 次進入這些位址的步數決定：效果與混色取
`[0x1C4CC, 0x1CA89)` 的 tick 畫面，數字取 `[0x1DF58, 0x1D4F6)` 的 delay 畫面。

Rust 側：章重播以 `FD2_PARITY_ABBR_DUMP` 寫出的 `cmd-NN/`（`steps.json`、
`frames.bin`）。`publish_at` 之前是效果與混色張，之後是
數字張。

oracle 的 `captureFrame` 在索引像素與上一張存下的畫面相同時不存檔，比對前照同一
規則合併 Rust 側：與前一張（第一張則與視窗前原版最後一張）相同的畫面併入前一張。
Rust 畫面是 RGBA，原版是索引圖；兩邊都以 `v<<2|v>>4` 把 6 位元 DAC 轉 8 位元，
所以像素以 RGB 比，DAC 以 6 位元比，不遮蔽。

原版 `0x11EB0` 把 312×192 視窗抄到 `0xA0504`，即 VGA (4,4)（`0x1C63B`、`0x1CD89`、`0x1CEDC`、
`0x1CB35`、`0x1CB67` 的呼叫都先推 `0A0504h`；docs/data/ida/fd2_present_viewport_destination_20261207.json）。
Rust 的共用視窗複製自 #336 修正後也寫到 (4,4)。`--rust-viewport-origin`（預設 0x504）指定 Rust 視窗
原點並寫進輸出；只有原點同為 0x504 時才另比窗格外四邊（4096 像素），舊的 (0,0) dump 只比視窗。

視窗內差異像素依原版該張畫面的單位記錄分類：落在任一沒有死亡位元（`+5` bit0）的單位圖格
（`((x-camera_x)*24, (y-camera_y)*24-6)` 起 24×30）內，算單位圖素相位差；
其餘算圖格外差異。對拍重播沒有同步原版 BIOS tick，單位待機影格（`0x53C07`）與
色盤循環相位不同，這兩類差異只會落在單位圖格與 `0xE0..0xEF`。

結果分三級：
- `MATCH`：視窗內（原點相同時含窗格外四邊）每個像素與 DAC 全等。
- `SPRITE_PHASE_ONLY`：差異像素全在單位圖格內，DAC 差異只在 `0xE0..0xEF`。
- `DIFF`：其他情形（張數不同、圖格外或窗格外有差異，或 DAC 差異在循環區之外）。

用法：
  fd2_abbr_command_compare.py <tick run> <delay run> <Rust cmd-NN> <輸出 JSON> --cast N
      [--rust-viewport-origin 0x504]
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image

VGA = 320 * 200
PALETTE_CYCLE = range(0xE0, 0xF0)


def trace_step(run: Path, eip: str, nth: int) -> int:
    hits = [json.loads(line)["step"] for line in (run / "eip-trace.jsonl").open() if f'"{eip}"' in line]
    if nth >= len(hits):
        raise SystemExit(f"{run} 的 {eip} 只有 {len(hits)} 筆，沒有第 {nth} 次")
    return hits[nth]


def load_png(run: Path, row: dict) -> tuple[bytes, bytes, str]:
    path = run / "frames" / row["file"]
    data = path.read_bytes()
    image = Image.open(path)
    if image.mode != "P" or image.size != (320, 200):
        raise SystemExit(f"{path} 不是 320×200 索引圖")
    palette = bytes(image.getpalette()[: 256 * 3]).ljust(256 * 3, b"\0")
    index = image.tobytes()
    rgb = b"".join(palette[i * 3 : i * 3 + 3] for i in index)
    return rgb, palette, hashlib.sha256(data).hexdigest()


def oracle_window(run: Path, start: int, end: int) -> tuple[bytes | None, list[dict]]:
    rows = [json.loads(line) for line in (run / "frames" / "frames.jsonl").open()]
    before = [r for r in rows if r["step"] < start]
    inside = [r for r in rows if start <= r["step"] < end]
    prev = load_png(run, before[-1])[0] if before else None
    frames = []
    for row in inside:
        rgb, palette, sha = load_png(run, row)
        frames.append(
            {"step": row["step"], "file": row["file"], "rgb": rgb, "palette": palette, "sha256": sha, "row": row}
        )
    return prev, frames


def rust_rgb(frame: bytes) -> bytes:
    return b"".join(frame[i : i + 3] for i in range(0, len(frame), 4))


def dedupe(frames: list[bytes], prev: bytes | None, origin: int) -> list[tuple[int, bytes]]:
    """oracle 只在畫面變了才存檔；以視窗內容照同一規則合併 Rust 畫面。"""
    out: list[tuple[int, bytes]] = []
    last = viewport(prev, ORIGINAL_ORIGIN) if prev is not None else None
    for i, rgb in enumerate(frames):
        view = viewport(rgb, origin)
        if view == last:
            continue
        out.append((i, rgb))
        last = view
    return out


VIEW_W, VIEW_H = 312, 192
ORIGINAL_ORIGIN = 0x504


def viewport(rgb: bytes, origin: int) -> bytes:
    ox, oy = origin % 320, origin // 320
    return b"".join(rgb[((oy + y) * 320 + ox) * 3 : ((oy + y) * 320 + ox + VIEW_W) * 3] for y in range(VIEW_H))


def border(rgb: bytes, origin: int) -> list[bytes]:
    """視窗外的像素，依 VGA 掃描順序。"""
    ox, oy = origin % 320, origin // 320
    return [
        rgb[(y * 320 + x) * 3 : (y * 320 + x) * 3 + 3]
        for y in range(200)
        for x in range(320)
        if not (ox <= x < ox + VIEW_W and oy <= y < oy + VIEW_H)
    ]


def unit_cells(row: dict) -> set[int]:
    view = row["view"]
    cells: set[int] = set()
    for unit in row.get("units") or []:
        # HP 歸零但 +5 還沒寫死亡位元（收尾的 0x1DB65 才寫）的目標照常畫在數字張底下。
        if unit.get("byte5", 0) & 1:
            continue
        x0 = (unit["x"] - view["camera_x"]) * 24
        y0 = (unit["y"] - view["camera_y"]) * 24 - 6
        for y in range(max(0, y0), min(VIEW_H, y0 + 30)):
            for x in range(max(0, x0), min(VIEW_W, x0 + 24)):
                cells.add(y * VIEW_W + x)
    return cells


def compare_group(name, original, rust, dac6, rust_origin):
    rows = []
    status = "MATCH"
    if len(original) != len(rust):
        return "DIFF", [{"group": name, "error": f"張數不同：原版 {len(original)}，Rust {len(rust)}"}]
    order = ["MATCH", "SPRITE_PHASE_ONLY", "DIFF"]
    for o, (ri, r) in zip(original, rust):
        ov, rv = viewport(o["rgb"], ORIGINAL_ORIGIN), viewport(r, rust_origin)
        diff = [p for p in range(VIEW_W * VIEW_H) if ov[p * 3 : p * 3 + 3] != rv[p * 3 : p * 3 + 3]]
        cells = unit_cells(o["row"])
        outside = [p for p in diff if p not in cells]
        # 窗格外四邊只在兩邊原點相同時有意義；舊 dump 的 (0,0) 原點把窗格外放在另一處。
        border_diff = None
        if rust_origin == ORIGINAL_ORIGIN:
            border_diff = sum(a != b for a, b in zip(border(o["rgb"], ORIGINAL_ORIGIN), border(r, rust_origin)))
        o6 = bytes(v >> 2 for v in o["palette"])
        dac_diff = sorted({i // 3 for i in range(256 * 3) if o6[i] != dac6[i]})
        cycle_only = all(i in PALETTE_CYCLE for i in dac_diff)
        if border_diff:
            frame_status = "DIFF"
        elif not diff and not dac_diff:
            frame_status = "MATCH"
        elif not outside and cycle_only:
            frame_status = "SPRITE_PHASE_ONLY"
        else:
            frame_status = "DIFF"
        status = max(status, frame_status, key=order.index)
        rows.append(
            {
                "group": name,
                "original_step": o["step"],
                "original_png_sha256": o["sha256"],
                "rust_frame": ri,
                "status": frame_status,
                "viewport_diff_pixels": len(diff),
                "outside_unit_cells": len(outside),
                "border_diff_pixels": border_diff,
                "dac_diff": [f"{i:#04x}" for i in dac_diff],
            }
        )
    return status, rows


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("tick_run", type=Path)
    parser.add_argument("delay_run", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--cast", type=int, required=True)
    parser.add_argument("--rust-viewport-origin", type=lambda v: int(v, 0), default=ORIGINAL_ORIGIN)
    args = parser.parse_args()

    meta = json.loads((args.rust / "steps.json").read_text())
    if meta["route"]["presentation"] != 0x1CD17:
        raise SystemExit("目前只比對 0x1CD17 路線")
    publish = meta["publish_at"]
    raw = (args.rust / "frames.bin").read_bytes()
    size = VGA * 4
    if len(raw) % size or len(raw) // size != len(meta["frames"]):
        raise SystemExit("frames.bin 大小與 steps.json 不符")
    rust = [rust_rgb(raw[i : i + size]) for i in range(0, len(raw), size)]
    dac6 = bytes.fromhex(meta["dac"])

    effect_from = trace_step(args.tick_run, "0x1C4CC", args.cast)
    effect_to = trace_step(args.tick_run, "0x1CA89", args.cast)
    digit_from = trace_step(args.delay_run, "0x1DF58", args.cast)
    digit_to = trace_step(args.delay_run, "0x1D4F6", args.cast)
    prev_tick, tick_frames = oracle_window(args.tick_run, effect_from, effect_to)
    prev_delay, delay_frames = oracle_window(args.delay_run, digit_from, digit_to)

    origin = args.rust_viewport_origin
    head = dedupe(rust[:publish], prev_tick, origin)
    tail = dedupe(rust[publish:], prev_delay, origin)
    tail = [(i + publish, rgb) for i, rgb in tail]
    head_status, head_rows = compare_group("effect_blend", tick_frames, head, dac6, args.rust_viewport_origin)
    tail_status, tail_rows = compare_group("digits", delay_frames, tail, dac6, args.rust_viewport_origin)
    order = ["MATCH", "SPRITE_PHASE_ONLY", "DIFF"]
    status = max(head_status, tail_status, key=order.index)

    result = {
        "status": status,
        "cast": args.cast,
        "route": meta["route"],
        "targets": meta["targets"],
        "damage": meta["damage"],
        "rng_before": meta["rng_before"],
        "rng_after": meta["rng_after"],
        "windows": {
            "tick_0x1C4CC": effect_from,
            "tick_0x1CA89": effect_to,
            "delay_0x1DF58": digit_from,
            "delay_0x1D4F6": digit_to,
        },
        "rust_viewport_origin": args.rust_viewport_origin,
        "original_viewport_origin": ORIGINAL_ORIGIN,
        "rust_frames": len(rust),
        "rust_publish_at": publish,
        "effect_blend": {"status": head_status, "original": len(tick_frames), "rust_after_dedupe": len(head)},
        "digits": {"status": tail_status, "original": len(delay_frames), "rust_after_dedupe": len(tail)},
        "frames": head_rows + tail_rows,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(
        f"cast {args.cast}: {status}  效果與混色 {head_status}（原版 {len(tick_frames)}，Rust {len(head)}）"
        f"  數字 {tail_status}（原版 {len(delay_frames)}，Rust {len(tail)}）"
    )


if __name__ == "__main__":
    main()

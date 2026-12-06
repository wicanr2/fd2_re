#!/usr/bin/env python3
"""把 tools/rust_web_battle.sh 的收據目錄整理成受版控的玩家路徑紀錄（worklist #7 wasm-web-release）。

用法：
  python3 -I tools/rust_web_battle_trace.py <收據目錄> <輸出 JSON> --source-commit <提交> --image-digest <映像 digest>

收據目錄是 tools/rust_web_battle.sh 的第二個參數，裡面要有 BUILD.json（網頁產物各檔的大小與 SHA-256）與
web/report.json、web/console.json。截圖含原版美術，只記 SHA-256 與本機路徑，不複製進儲存庫。
report.json 的 status 不是 passed 就失敗，不輸出。
"""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ["tools/rust_web_battle.sh", "tools/rust_web/battle_check.mjs", "tools/rust_web/lib.mjs"]
PLAYWRIGHT_IMAGE = "mcr.microsoft.com/playwright:v1.56.1-noble"
CHROME = "/ms-playwright/chromium-1194/chrome-linux/chrome"


def sha256_file(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compact(text):
    """縮排輸出後，把只含數字或字串的陣列收成一行（輸入軌跡有兩千多列）。"""
    pattern = re.compile(r"\[\s*((?:-?[0-9.]+|\"[^\"\n]*\"|null|true|false)(?:,\s*(?:-?[0-9.]+|\"[^\"\n]*\"|null|true|false))*)\s*\]")
    return pattern.sub(lambda m: "[" + re.sub(r",\s+", ", ", m.group(1)) + "]", text)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("receipt")
    parser.add_argument("output")
    parser.add_argument("--source-commit", required=True)
    parser.add_argument("--image-digest", required=True)
    args = parser.parse_args()
    receipt = Path(args.receipt)
    report = json.loads((receipt / "web/report.json").read_text(encoding="utf-8"))
    console = json.loads((receipt / "web/console.json").read_text(encoding="utf-8"))
    build = json.loads((receipt / "BUILD.json").read_text(encoding="utf-8"))
    if report.get("status") != "passed" or not report.get("pass"):
        sys.exit(f"{receipt}/web/report.json 不是 passed，不輸出紀錄")
    if not re.fullmatch(r"[0-9a-f]{40}", args.source_commit):
        sys.exit("--source-commit 要是完整的 40 字元提交雜湊")

    shots = []
    for key, name in (("title", "title.png"), ("battle", "battle.png"), ("loaded", "battle-loaded.png")):
        entry = report[key]
        path = receipt / "web" / name
        if sha256_file(path) != entry["sha256"]:
            sys.exit(f"{path} 的 SHA-256 與 report.json 不同")
        shots.append({"name": name, "bytes": entry["bytes"], "sha256": entry["sha256"],
                      "local_path": str(path.relative_to(ROOT)) if path.resolve().is_relative_to(ROOT) else str(path),
                      "progress": entry.get("progress")})

    trace = {
        "schema": "fd2-wasm-browser-player-path/1",
        "status": report["status"],
        "worklist": {"id": "wasm-web-release", "issue": 7},
        "evidence": "RUNTIME-E1：Xvfb 上的完整 Chromium、SwiftShader 軟體繪製；全程一般鍵盤輸入，沒有除錯捷徑、改檔或狀態注入。不是實體瀏覽器或 GPU 上的玩家驗收。",
        "engine": "rust-bevy",
        "source_commit": args.source_commit,
        "command": f"tools/rust_web_battle.sh work/rust-web-battle {receipt.relative_to(ROOT) if receipt.resolve().is_relative_to(ROOT) else receipt}",
        "build": build,
        "tools": [{"path": t, "sha256": sha256_file(ROOT / t)} for t in TOOLS],
        "browser": {"image": PLAYWRIGHT_IMAGE, "image_digest": args.image_digest, "executable": CHROME,
                    "headed": report["headed"], "display": "xvfb-run -s '-screen 0 1280x800x24'",
                    "viewport": report["viewport"], "renderer": "SwiftShader（--use-angle=swiftshader）",
                    "network": "none"},
        "started_at": report["started_at"],
        "finished_at": report["finished_at"],
        "seconds": report["seconds"],
        "foreground": report["foreground"],
        "steps": report["steps"],
        "nodes": report["nodes"],
        "cursor_move": report["cursor_move"],
        "storage": {"initial": report["storage_initial"], "save": report["save"], "final": report["storage_final"]},
        "probe": report["probe"],
        "screenshots": shots,
        "loaded_vs_battle": report["loaded"]["compare_with_battle"],
        "console": {"messages": report["console_messages"], "errors_and_warnings": report["console_errors"],
                    "exceptions": report["exceptions"], "entries": console},
        "inputs_columns": ["t", "key", "hold_ms"],
        "inputs": [[i["t"], i["key"], i["hold_ms"]] for i in report["inputs"]],
    }
    text = compact(json.dumps(trace, ensure_ascii=False, indent=2)) + "\n"
    json.loads(text)
    Path(args.output).write_text(text, encoding="utf-8")
    print(f"已寫出 {args.output}（{len(text.encode())} 位元組，按鍵 {len(trace['inputs'])} 次）")


if __name__ == "__main__":
    main()

"""worklist #7（wasm-web-release）的網頁版前景玩家路徑收據檢查。

收據由 tools/rust_web_battle.sh 執行、tools/rust_web_battle_trace.py 整理。這裡核對收據本身前後一致：
前景、非 headless、只有一般按鍵、到第一關可操作、F5 存檔、重新載入後標題 LOAD 讀回同一份存檔。
"""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RECEIPT = ROOT / "docs/data/ui-traces/wasm-browser-player-path-e1.json"
HEX64 = re.compile(r"[0-9a-f]{64}")
SAVE_KEY = "fd2fs:.local/share/fd2_re/fd2_save.json"
ALLOWED_KEYS = {"Escape", "Enter", "Space", "ArrowRight", "ArrowLeft", "ArrowDown", "ArrowUp", "F5"}


class WasmBrowserPlayerPathReceipt(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads(RECEIPT.read_text(encoding="utf-8"))

    def test_passed_with_provenance(self):
        r = self.r
        self.assertEqual(r["schema"], "fd2-wasm-browser-player-path/1")
        self.assertEqual(r["status"], "passed")
        self.assertEqual(r["worklist"], {"id": "wasm-web-release", "issue": 7})
        self.assertEqual(r["engine"], "rust-bevy")
        self.assertRegex(r["source_commit"], r"^[0-9a-f]{40}$")
        self.assertTrue(r["evidence"].startswith("RUNTIME-E1"))
        for name in ("index.html", "fd2.js", "fd2_bg.wasm", "assets.pak"):
            entry = r["build"]["files"][name]
            self.assertRegex(entry["sha256"], HEX64)
            self.assertGreater(entry["bytes"], 0)
        for tool in r["tools"]:
            self.assertTrue((ROOT / tool["path"]).is_file(), tool["path"])
            self.assertRegex(tool["sha256"], HEX64)

    def test_headed_foreground_browser(self):
        r = self.r
        self.assertTrue(r["browser"]["headed"])
        self.assertEqual(r["browser"]["network"], "none")
        self.assertRegex(r["browser"]["image_digest"], r"^sha256:[0-9a-f]{64}$")
        fg = r["foreground"]
        self.assertEqual(fg["visibility"], "visible")
        self.assertFalse(fg["hidden"])
        self.assertTrue(fg["focus"])
        self.assertNotIn("HeadlessChrome", fg["ua"])
        reloaded = [s for s in r["steps"] if s.get("step") == "reloaded"]
        self.assertEqual(len(reloaded), 1)
        self.assertEqual(reloaded[0]["visibility"], "visible")

    def test_steps_in_order_without_failures(self):
        steps = self.r["steps"]
        self.assertFalse([s for s in steps if "fail" in s])
        names = [s["step"] for s in steps]
        expected = ["foreground", "game_started", "title_menu", "start_selected", "battle_operable", "cursor_moved",
                    "saved", "reloaded", "load_slots", "loaded", "probe_matches_save"]
        self.assertEqual(names, expected)
        times = [s["t"] for s in steps]
        self.assertEqual(times, sorted(times))

    def test_only_normal_keys(self):
        inputs = self.r["inputs"]
        self.assertEqual(self.r["inputs_columns"], ["t", "key", "hold_ms"])
        self.assertGreater(len(inputs), 0)
        self.assertEqual({key for _, key, _ in inputs} - ALLOWED_KEYS, set())
        self.assertEqual(sum(1 for _, key, _ in inputs if key == "F5"), 1)
        times = [t for t, _, _ in inputs]
        self.assertEqual(times, sorted(times))
        self.assertTrue(all(hold > 0 for _, _, hold in inputs))

    def test_node_trace_reaches_battle_twice(self):
        nodes = self.r["nodes"]
        phases = [(n["phase"], n["node"], n["battle"]) for n in nodes]
        operable = [i for i, p in enumerate(phases) if p == ("", "battle_ch01", "")]
        self.assertGreaterEqual(len(operable), 2)
        slots = [i for i, p in enumerate(phases) if p[0] == "loadslots"]
        self.assertEqual(len(slots), 1)
        self.assertLess(operable[0], slots[0])
        self.assertGreater(operable[-1], slots[0])
        self.assertEqual(phases[0][0], "menu")

    def test_save_and_load_same_state(self):
        r = self.r
        storage = r["storage"]
        self.assertIsNone(storage["initial"]["save"])
        save = storage["save"]
        self.assertEqual(save["key"], SAVE_KEY)
        self.assertEqual(save["node"], "battle_ch01")
        self.assertEqual(save["snapshot"]["node"], "battle_ch01")
        self.assertEqual(save["snapshot"]["version"], 1)
        moved_to = r["cursor_move"]["to"]
        self.assertNotEqual(r["cursor_move"]["from"], moved_to)
        self.assertEqual(save["snapshot"]["cursor"], moved_to)
        loaded = next(s for s in r["steps"] if s.get("step") == "loaded")["progress"]
        self.assertEqual(loaded["node"], "battle_ch01")
        self.assertEqual(loaded["battle"], "")
        self.assertEqual(loaded["cursor"], moved_to)
        self.assertEqual(storage["final"]["save_sha256"], save["sha256"])
        self.assertEqual(storage["final"]["keys"], [SAVE_KEY])
        probe = r["probe"]
        self.assertTrue(probe["ok"])
        self.assertEqual(probe["sha256"], save["sha256"])
        self.assertEqual(probe["len"], save["bytes"])

    def test_screenshots_and_console(self):
        r = self.r
        self.assertEqual([s["name"] for s in r["screenshots"]], ["title.png", "battle.png", "battle-loaded.png"])
        for shot in r["screenshots"]:
            self.assertRegex(shot["sha256"], HEX64)
            self.assertTrue(shot["local_path"].startswith("work/"))
        self.assertEqual(r["loaded_vs_battle"]["web_size"], r["browser"]["viewport"])
        console = r["console"]
        self.assertEqual(console["exceptions"], 0)
        self.assertEqual(console["messages"], len(console["entries"]))
        errors = [e for e in console["entries"] if "error" in e["kind"] or e["kind"] == "exception"]
        self.assertTrue(all(e.get("url", "").endswith("/favicon.ico") for e in errors), errors)
        warnings = [e for e in console["entries"] if "warning" in e["kind"]]
        self.assertTrue(all("AudioContext was not allowed to start" in e["text"] for e in warnings))


if __name__ == "__main__":
    unittest.main()

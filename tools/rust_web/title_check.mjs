// R7 網頁版驗證（由 tools/rust_web_title.sh 在 Playwright 映像內執行；Node 22，沒有第三方套件）。
//
// 以 DevTools 協定（CDP）操作映像內的 headless Chromium（headless_shell）；伺服器、CDP 與 PNG 比較在 lib.mjs。
//
// 流程：
//   1. 以內建 HTTP 伺服器（127.0.0.1）提供 --root 目錄。
//   2. 開 1280x800、裝置像素比 1 的頁面，載入 index.html，收集 console 訊息與未處理例外。
//   3. 開場動畫以按鍵略過（原版每個可略過的幕，任何鍵都中斷；Go `trySkipTitleCutStep`）直到
//      `fd2Progress.phase == "menu"`（標題選單），再等 --settle 秒，截圖，與 --ref 的桌面視窗截圖逐像素比較。
//      --no-skip 不按鍵，等開場自然播完。
//   4. --persist：在標題點工具列的「字級」鈕（遊戲存 fd2_settings.json），確認 localStorage 出現
//      `fd2fs:.local/share/fd2_re/fd2_settings.json` 且內容是字級改變後的設定，重新載入頁面、等遊戲啟動，
//      再經讀取探針（全域 fd2Probe／fd2ProbeResult，走虛擬檔案系統）讀同一個路徑，位元組須與 localStorage 的相同；
//      另探一個資產包內的檔案，位元組須與資產包索引指的那一段相同。
//
// 輸出（寫進 --out）：title.png、console.json、report.json、（--persist）persist.json。
// 結束碼：0 = 全部通過（--ref 有給時，像素差為 0 才算通過）；1 = 有項目失敗；2 = 參數或環境錯誤。

import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { parseArgs, openBrowser, comparePng, consoleErrorCount, sleep, log } from "./lib.mjs";

const args = parseArgs(process.argv.slice(2));
const root = args.get("--root");
const outDir = args.get("--out");
const refPath = args.get("--ref");
const timeoutSec = Number(args.get("--timeout") || 600);
const settleSec = Number(args.get("--settle") || 3);
const persist = args.get("--persist") === true;
const skipOpening = args.get("--no-skip") !== true;
const [WIDTH, HEIGHT] = String(args.get("--viewport") || "1280x800").split("x").map(Number);
if (!root || !outDir) {
  console.error("用法：node title_check.mjs --root <網頁目錄> --out <輸出目錄> [--ref <桌面截圖.png>] [--persist] [--no-skip] [--viewport 寬x高] [--timeout 秒] [--settle 秒]");
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

const browser = await openBrowser({ root, width: WIDTH, height: HEIGHT, chromePath: args.get("--chrome") });
const { send, evalJs, state, waitFor, skipToMenu, loadPage, consoleLog, shutdown } = browser;

// 點工具列的「字級」鈕（1280x800 視窗中約在 x 583..690、y 12..40；遊戲存設定檔 fd2_settings.json）。
// 工具列要先把滑鼠移到上緣才會滑出，而且遊戲每個顯示幀才取樣一次輸入，所以每個動作之間留時間。
async function clickFontButton() {
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 636, y: 6 });
  await sleep(4000);
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 636, y: 22 });
  await sleep(2500);
  await send("Input.dispatchMouseEvent", { type: "mousePressed", x: 636, y: 22, button: "left", clickCount: 1 });
  await sleep(2500);
  await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: 636, y: 22, button: "left", clickCount: 1 });
}

const report = { viewport: [WIDTH, HEIGHT], skip_opening: skipOpening, steps: [], pass: true };
const fail = (why) => { report.pass = false; report.steps.push({ fail: why }); log("失敗：" + why); };
const writeAll = () => {
  fs.writeFileSync(path.join(outDir, "console.json"), JSON.stringify(consoleLog, null, 2));
  fs.writeFileSync(path.join(outDir, "report.json"), JSON.stringify(report, null, 2));
};

try {
  const t0 = Date.now();
  await loadPage();
  log("載入頁面");
  const started = await waitFor("遊戲啟動", (s) => s.progress !== null, timeoutSec);
  report.steps.push({ step: "game_started", seconds: started.seconds, progress: started.progress });
  log("遊戲啟動", JSON.stringify(started.progress), `${started.seconds.toFixed(1)}s`);
  const menu = skipOpening
    ? await skipToMenu("標題選單", timeoutSec)
    : await waitFor("標題選單", (s) => s.progress && s.progress.phase === "menu", timeoutSec);
  report.steps.push({ step: "title_menu", seconds_from_start: (Date.now() - t0) / 1000, progress: menu.progress });
  log("標題選單", JSON.stringify(menu.progress));
  await sleep(settleSec * 1000);
  const before = await state();
  const png = await browser.screenshot();
  const after = await state();
  fs.writeFileSync(path.join(outDir, "title.png"), png);
  report.title = { phase_before: before.progress, phase_after: after.progress, png_bytes: png.length,
    png_sha256: crypto.createHash("sha256").update(png).digest("hex") };
  if (!(after.progress && after.progress.phase === "menu")) fail("截圖時標題階段不是 menu");
  if (refPath) {
    const cmp = comparePng(refPath, png);
    report.title.compare = { ref: refPath, ...cmp };
    log("像素比對", JSON.stringify(cmp));
    if (cmp.status !== "identical") fail(`標題截圖與桌面不同：${cmp.status}，不同像素 ${cmp.different_pixels}`);
  }
  {
    const a = await state();
    report.audio = { states: a.audio, detail: a.audio_detail, nodes: a.audio_nodes, peak: a.audio_peak };
    await sleep(2000);
    const b = await state();
    report.audio.current_time_advanced = b.audio_detail.map((c, i) => c.currentTime - (a.audio_detail[i]?.currentTime ?? 0));
    report.audio.nodes_after = b.audio_nodes;
    report.audio.peak_after = b.audio_peak;
    log("音訊", JSON.stringify(report.audio));
    if (!a.audio.length) fail("沒有建立任何 AudioContext（Bevy 音訊後端沒有啟動）");
    else if (!a.audio.every((state) => state === "running")) fail("AudioContext 不是 running：" + JSON.stringify(a.audio));
    else if (!report.audio.current_time_advanced.some((dt) => dt > 0)) fail("AudioContext 的時間沒有前進");
    else if (!(b.audio_peak > 0)) fail("送進瀏覽器的取樣全是靜音（標題的 BGM 沒有出聲）");
  }

  if (persist) {
    const key = "fd2fs:.local/share/fd2_re/fd2_settings.json";
    const stored = () => evalJs(`localStorage.getItem(${JSON.stringify(key)})`);
    const keysNow = () => evalJs(`JSON.stringify(Object.keys(localStorage).filter(k => k.startsWith("fd2fs:")))`).then(JSON.parse);
    const p = { key, keys_before: await keysNow(), stored_before: await stored() };
    await clickFontButton();
    const t1 = Date.now();
    let value = null;
    while (Date.now() - t1 < 15000) {
      value = await stored();
      if (value !== null && value !== p.stored_before) break;
      await sleep(250);
    }
    p.stored_after = value;
    p.keys_after = await keysNow();
    if (value === null || value === p.stored_before) {
      fail("點字級鈕後 localStorage 沒有出現新的設定檔");
    } else {
      const bytes = Buffer.from(value, "base64");
      p.settings_json = bytes.toString("utf8");
      p.settings_sha256 = crypto.createHash("sha256").update(bytes).digest("hex");
      try { p.settings = JSON.parse(p.settings_json); } catch (e) { fail("設定檔不是 JSON：" + e.message); }
      log("存檔已寫進 localStorage", p.settings_json.length, "位元組");
      // 重新載入頁面：整個 wasm 與資產包重來，只有 localStorage 留著。
      await loadPage();
      await waitFor("重新載入後遊戲啟動", (s) => s.progress !== null && s.progress.frame !== undefined, timeoutSec);
      await evalJs(`globalThis.fd2Probe = ".local/share/fd2_re/fd2_settings.json"; 0`);
      const t2 = Date.now();
      let probe = null;
      while (Date.now() - t2 < 30000) {
        probe = await evalJs(`JSON.stringify(globalThis.fd2ProbeResult ?? null)`).then(JSON.parse);
        if (probe) break;
        await sleep(250);
      }
      p.probe_settings = probe;
      if (!probe || !probe.ok) fail("重新載入後讀不到設定檔：" + JSON.stringify(probe));
      else if (probe.sha256 !== p.settings_sha256 || probe.len !== Buffer.from(value, "base64").length) {
        fail("重新載入後讀到的設定檔與寫入的不同");
      } else log("重新載入後讀回相同位元組", probe.sha256.slice(0, 16));
      // 資產包內的檔案：位元組要等於索引指的那一段（直接從 assets.pak 檔切出來比）。
      const pak = fs.readFileSync(path.join(root, "assets.pak"));
      const indexLen = pak.readUInt32LE(8);
      const index = JSON.parse(pak.subarray(12, 12 + indexLen).toString("utf8")).files;
      const sample = Object.keys(index).find((n) => n === "pack/manifest.json") || Object.keys(index)[0];
      const [off, len] = index[sample];
      const expect = crypto.createHash("sha256").update(pak.subarray(12 + indexLen + off, 12 + indexLen + off + len)).digest("hex");
      await evalJs(`globalThis.fd2Probe = ${JSON.stringify(sample)}; 0`);
      let probe2 = null;
      const t3 = Date.now();
      while (Date.now() - t3 < 30000) {
        probe2 = await evalJs(`JSON.stringify(globalThis.fd2ProbeResult ?? null)`).then(JSON.parse);
        if (probe2 && probe2.path === sample) break;
        await sleep(250);
      }
      p.probe_pak = { sample, expect_sha256: expect, expect_len: len, result: probe2 };
      if (!probe2 || !probe2.ok || probe2.sha256 !== expect || probe2.len !== len) fail("資產包內檔案讀回與索引不符：" + sample);
      else log("資產包內檔案讀回相同", sample);
    }
    report.persist = p;
    fs.writeFileSync(path.join(outDir, "persist.json"), JSON.stringify(p, null, 2));
  }
} catch (e) {
  fail(String(e && e.stack || e));
}

report.console_errors = consoleErrorCount(consoleLog);
report.console_messages = consoleLog.length;
writeAll();
log(report.pass ? "通過" : "失敗", `console 訊息 ${consoleLog.length} 則（錯誤與警告 ${report.console_errors}）`);
shutdown();
process.exit(report.pass ? 0 : 1);

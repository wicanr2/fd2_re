// R7 網頁版驗證（由 tools/rust_web_title.sh 在 Playwright 映像內執行；Node 22，沒有第三方套件）。
//
// 直接以 DevTools 協定（CDP）操作映像內的 headless Chromium（headless_shell），不依賴 playwright 的 npm 套件
// （映像只附瀏覽器，沒有 npm 套件，而驗證容器沒有網路）。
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
import http from "node:http";
import path from "node:path";
import zlib from "node:zlib";
import crypto from "node:crypto";
import { spawn } from "node:child_process";

const args = new Map();
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  if (!argv[i].startsWith("--")) continue;
  const next = argv[i + 1];
  if (next === undefined || next.startsWith("--")) args.set(argv[i], true);
  else { args.set(argv[i], next); i++; }
}
const root = args.get("--root");
const outDir = args.get("--out");
const refPath = args.get("--ref");
const timeoutSec = Number(args.get("--timeout") || 600);
const settleSec = Number(args.get("--settle") || 3);
const persist = args.get("--persist") === true;
const skipOpening = args.get("--no-skip") !== true;
const [WIDTH, HEIGHT] = String(args.get("--viewport") || "1280x800").split("x").map(Number);
const chromePath = args.get("--chrome") || "/ms-playwright/chromium_headless_shell-1194/chrome-linux/headless_shell";
if (!root || !outDir) {
  console.error("用法：node title_check.mjs --root <網頁目錄> --out <輸出目錄> [--ref <桌面截圖.png>] [--persist] [--no-skip] [--viewport 寬x高] [--timeout 秒] [--settle 秒]");
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (...a) => console.log(new Date().toISOString().slice(11, 19), ...a);

// ---- PNG 解碼（8 位元、非交錯的 RGB／RGBA；足夠讀 Chromium 與 Bevy 的截圖） ----
function decodePng(buf) {
  if (buf.readUInt32BE(0) !== 0x89504e47) throw new Error("不是 PNG");
  let pos = 8, w = 0, h = 0, depth = 0, ctype = 0, interlace = 0;
  const idat = [];
  while (pos < buf.length) {
    const len = buf.readUInt32BE(pos);
    const type = buf.toString("latin1", pos + 4, pos + 8);
    const data = buf.subarray(pos + 8, pos + 8 + len);
    pos += 12 + len;
    if (type === "IHDR") { w = data.readUInt32BE(0); h = data.readUInt32BE(4); depth = data[8]; ctype = data[9]; interlace = data[12]; }
    else if (type === "IDAT") idat.push(data);
    else if (type === "IEND") break;
  }
  if (depth !== 8 || interlace !== 0 || (ctype !== 6 && ctype !== 2)) {
    throw new Error(`PNG 格式不支援：depth=${depth} ctype=${ctype} interlace=${interlace}`);
  }
  const bpp = ctype === 6 ? 4 : 3;
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = w * bpp;
  const rgba = Buffer.alloc(w * h * 4, 255);
  let prev = Buffer.alloc(stride);
  let rp = 0;
  for (let y = 0; y < h; y++) {
    const filter = raw[rp++];
    const line = Buffer.from(raw.subarray(rp, rp + stride));
    rp += stride;
    for (let i = 0; i < stride; i++) {
      const a = i >= bpp ? line[i - bpp] : 0;
      const b = prev[i];
      const c = i >= bpp ? prev[i - bpp] : 0;
      let add = 0;
      if (filter === 1) add = a;
      else if (filter === 2) add = b;
      else if (filter === 3) add = (a + b) >> 1;
      else if (filter === 4) {
        const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
        add = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      } else if (filter !== 0) throw new Error("PNG 濾鏡 " + filter);
      line[i] = (line[i] + add) & 255;
    }
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      rgba[o] = line[x * bpp]; rgba[o + 1] = line[x * bpp + 1]; rgba[o + 2] = line[x * bpp + 2];
      if (bpp === 4) rgba[o + 3] = line[x * bpp + 3];
    }
    prev = line;
  }
  return { w, h, rgba };
}

function comparePng(aPath, bBuf) {
  const a = decodePng(fs.readFileSync(aPath));
  const b = decodePng(bBuf);
  const result = { ref_size: [a.w, a.h], web_size: [b.w, b.h] };
  if (a.w !== b.w || a.h !== b.h) return { ...result, status: "size", different_pixels: null };
  let diff = 0, maxd = 0, x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (let p = 0; p < a.w * a.h; p++) {
    const o = p * 4;
    let d = 0;
    for (let k = 0; k < 3; k++) d = Math.max(d, Math.abs(a.rgba[o + k] - b.rgba[o + k]));
    if (d) {
      diff++; maxd = Math.max(maxd, d);
      const x = p % a.w, y = (p / a.w) | 0;
      x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
    }
  }
  return { ...result, status: diff === 0 ? "identical" : "different", different_pixels: diff,
    total_pixels: a.w * a.h, max_channel_diff: maxd, bbox: diff ? [x0, y0, x1, y1] : null };
}

// ---- 靜態伺服器 ----
const MIME = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".wasm": "application/wasm",
  ".pak": "application/octet-stream", ".json": "application/json" };
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://x");
  const file = path.join(root, path.normalize(decodeURIComponent(url.pathname)).replace(/^(\.\.[/\\])+/, ""));
  if (!file.startsWith(path.resolve(root)) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
    res.writeHead(404); res.end("not found"); return;
  }
  const size = fs.statSync(file).size;
  res.writeHead(200, { "Content-Type": MIME[path.extname(file)] || "application/octet-stream", "Content-Length": size,
    "Cache-Control": "no-store" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const port = server.address().port;
log("伺服器 http://127.0.0.1:" + port);

// ---- 啟動 Chromium、接上 CDP ----
const debugPort = 9333;
const chrome = spawn(chromePath, [
  "--no-sandbox", "--disable-dev-shm-usage", "--user-data-dir=/tmp/fd2-chrome-profile",
  `--remote-debugging-port=${debugPort}`, "--remote-allow-origins=*",
  "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--enable-webgl",
  "--hide-scrollbars", "--mute-audio=false", `--window-size=${WIDTH},${HEIGHT}`, "about:blank",
], { stdio: ["ignore", "ignore", "pipe"] });
let chromeErr = "";
chrome.stderr.on("data", (d) => { chromeErr += d; });
const shutdown = () => { try { chrome.kill("SIGKILL"); } catch {} try { server.close(); } catch {} };
process.on("exit", shutdown);

async function pageSocketUrl() {
  for (let i = 0; i < 100; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${debugPort}/json/list`)).json();
      const page = list.find((t) => t.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch {}
    await sleep(200);
  }
  throw new Error("連不上 Chromium 的除錯埠\n" + chromeErr);
}
const ws = new WebSocket(await pageSocketUrl());
await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error("CDP WebSocket 失敗")); });
let nextId = 1;
const pending = new Map();
const listeners = [];
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && pending.has(msg.id)) {
    const { resolve, reject } = pending.get(msg.id);
    pending.delete(msg.id);
    msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result);
  } else if (msg.method) {
    for (const l of listeners) l(msg);
  }
};
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const id = nextId++;
  pending.set(id, { resolve, reject });
  ws.send(JSON.stringify({ id, method, params }));
});

const consoleLog = [];
listeners.push((msg) => {
  if (msg.method === "Runtime.consoleAPICalled") {
    const text = msg.params.args.map((a) => a.value ?? a.description ?? a.type).join(" ");
    consoleLog.push({ kind: "console." + msg.params.type, text });
  } else if (msg.method === "Runtime.exceptionThrown") {
    const d = msg.params.exceptionDetails;
    consoleLog.push({ kind: "exception", text: (d.exception && (d.exception.description || d.exception.value)) || d.text });
  } else if (msg.method === "Log.entryAdded") {
    consoleLog.push({ kind: "log." + msg.params.entry.level, text: msg.params.entry.text, url: msg.params.entry.url });
  }
});
await send("Runtime.enable");
await send("Log.enable");
await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", { width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false });

const evalJs = async (expression) => {
  const r = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (r.exceptionDetails) throw new Error("evaluate 失敗：" + JSON.stringify(r.exceptionDetails));
  return r.result.value;
};
const state = () => evalJs(`JSON.stringify({progress: globalThis.fd2Progress ?? null, error: globalThis.fd2Error ?? null,
  audio: (globalThis.fd2Audio?.contexts ?? []).map(c => c.state),
  audio_detail: (globalThis.fd2Audio?.contexts ?? []).map(c => ({state: c.state, sampleRate: c.sampleRate, currentTime: c.currentTime})),
  audio_nodes: globalThis.fd2Audio?.nodes ?? null, audio_peak: globalThis.fd2Audio?.peak ?? null})`).then(JSON.parse);

async function waitFor(label, predicate, seconds) {
  const t0 = Date.now();
  let last = null;
  while (Date.now() - t0 < seconds * 1000) {
    last = await state();
    if (last.error) throw new Error(`${label}：頁面回報錯誤：${last.error}`);
    if (predicate(last)) return { ...last, seconds: (Date.now() - t0) / 1000 };
    await sleep(500);
  }
  throw new Error(`${label}：${seconds} 秒內沒有達成（最後狀態 ${JSON.stringify(last)}）`);
}

// 按住鍵 holdMs 毫秒。遊戲每個顯示幀才取樣一次按鍵（軟體繪製的 SwiftShader 下每幀可能超過半秒），
// 按住的時間要大於一個顯示幀，遊戲才看得到「剛按下」。
async function pressKey(key, code, vk, holdMs = 250) {
  const base = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk };
  await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
  await sleep(holdMs);
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
}

// 開場動畫階段：滑鼠移到畫面左下角（不會叫出上緣的工具列，也碰不到標題選單項目），之後每隔一會兒按一次空白鍵，
// 直到 phase 變成 menu。選單出現後不再按任何鍵（Enter 或空白會選到 START）。
async function skipToMenu(label, seconds) {
  const t0 = Date.now();
  let last = null;
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 2, y: HEIGHT - 2 });
  while (Date.now() - t0 < seconds * 1000) {
    last = await state();
    if (last.error) throw new Error(`${label}：頁面回報錯誤：${last.error}`);
    if (last.progress && last.progress.phase === "menu") return { ...last, seconds: (Date.now() - t0) / 1000 };
    await pressKey(" ", "Space", 32, 1200);
    await sleep(400);
  }
  throw new Error(`${label}：${seconds} 秒內沒有達成（最後狀態 ${JSON.stringify(last)}）`);
}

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

async function loadPage() {
  await send("Page.navigate", { url: `http://127.0.0.1:${port}/index.html` });
}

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
  const shot = await send("Page.captureScreenshot", { format: "png", fromSurface: true });
  const png = Buffer.from(shot.data, "base64");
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

report.console_errors = consoleLog.filter((c) => /error|exception|warning/.test(c.kind) && !/favicon/.test(c.text || "")).length;
report.console_messages = consoleLog.length;
writeAll();
log(report.pass ? "通過" : "失敗", `console 訊息 ${consoleLog.length} 則（錯誤與警告 ${report.console_errors}）`);
shutdown();
process.exit(report.pass ? 0 : 1);

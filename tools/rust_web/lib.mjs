// R7 網頁版驗證的共用部分（title_check.mjs、battle_check.mjs；Node 22，沒有第三方套件）。
//
// 直接以 DevTools 協定（CDP）操作 Playwright 映像內的 Chromium，不依賴 playwright 的 npm 套件
// （映像只附瀏覽器，沒有 npm 套件，而驗證容器沒有網路）。
//
// - openBrowser：起內建 HTTP 伺服器（127.0.0.1）提供網頁目錄、啟動 Chromium、接上 CDP、收集 console 訊息。
//   headed 為 false 時用 headless shell；為 true 時用完整 Chromium，需要 DISPLAY（容器內由 xvfb-run 提供）。
// - 遊戲狀態讀網頁的全域 fd2Progress（{phase, node, frame, battle, cursor}）、fd2Error 與 fd2Audio。

import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import zlib from "node:zlib";
import { spawn } from "node:child_process";

export const HEADLESS_SHELL = "/ms-playwright/chromium_headless_shell-1194/chrome-linux/headless_shell";
export const CHROME = "/ms-playwright/chromium-1194/chrome-linux/chrome";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export const log = (...a) => console.log(new Date().toISOString().slice(11, 19), ...a);

export function parseArgs(argv) {
  const args = new Map();
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith("--")) continue;
    const next = argv[i + 1];
    if (next === undefined || next.startsWith("--")) args.set(argv[i], true);
    else { args.set(argv[i], next); i++; }
  }
  return args;
}

// ---- PNG 解碼（8 位元、非交錯的 RGB／RGBA；足夠讀 Chromium 與 Bevy 的截圖） ----
export function decodePng(buf) {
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

// 兩張 PNG（Buffer）逐像素比較 RGB。
export function comparePngBuffers(aBuf, bBuf) {
  const a = decodePng(aBuf);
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

export function comparePng(aPath, bBuf) {
  return comparePngBuffers(fs.readFileSync(aPath), bBuf);
}

// ---- 靜態伺服器 ----
const MIME = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".wasm": "application/wasm",
  ".pak": "application/octet-stream", ".json": "application/json" };

function startServer(root) {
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
  return new Promise((r) => server.listen(0, "127.0.0.1", () => r(server)));
}

// 啟動瀏覽器並回傳操作介面。
export async function openBrowser({ root, width, height, headed = false, chromePath, debugPort = 9333 }) {
  const server = await startServer(root);
  const port = server.address().port;
  log("伺服器 http://127.0.0.1:" + port);
  const exe = chromePath || (headed ? CHROME : HEADLESS_SHELL);
  const flags = [
    "--no-sandbox", "--disable-dev-shm-usage", "--user-data-dir=/tmp/fd2-chrome-profile",
    `--remote-debugging-port=${debugPort}`, "--remote-allow-origins=*",
    "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--enable-webgl",
    "--hide-scrollbars", "--mute-audio=false", `--window-size=${width},${height}`,
  ];
  if (headed) {
    // 完整 Chromium：視窗放在 Xvfb 畫面左上角；背景節流關掉與否不影響判定，前景由 Page.bringToFront 與
    // document.visibilityState 確認。
    flags.push("--window-position=0,0", "--no-first-run", "--no-default-browser-check", "--password-store=basic",
      "--disable-features=Translate,MediaRouter");
  }
  const chrome = spawn(exe, [...flags, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  let chromeErr = "";
  chrome.stderr.on("data", (d) => { chromeErr += d; });
  const shutdown = () => { try { chrome.kill("SIGKILL"); } catch {} try { server.close(); } catch {} };
  process.on("exit", shutdown);

  let wsUrl = null;
  for (let i = 0; i < 150 && !wsUrl; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${debugPort}/json/list`)).json();
      const page = list.find((t) => t.type === "page");
      if (page) wsUrl = page.webSocketDebuggerUrl;
    } catch {}
    if (!wsUrl) await sleep(200);
  }
  if (!wsUrl) throw new Error("連不上 Chromium 的除錯埠\n" + chromeErr);
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error("CDP WebSocket 失敗")); });
  let nextId = 1;
  const pending = new Map();
  const consoleLog = [];
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result);
    } else if (msg.method === "Runtime.consoleAPICalled") {
      const text = msg.params.args.map((a) => a.value ?? a.description ?? a.type).join(" ");
      consoleLog.push({ kind: "console." + msg.params.type, text });
    } else if (msg.method === "Runtime.exceptionThrown") {
      const d = msg.params.exceptionDetails;
      consoleLog.push({ kind: "exception", text: (d.exception && (d.exception.description || d.exception.value)) || d.text });
    } else if (msg.method === "Log.entryAdded") {
      consoleLog.push({ kind: "log." + msg.params.entry.level, text: msg.params.entry.text, url: msg.params.entry.url });
    }
  };
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    const id = nextId++;
    pending.set(id, { resolve, reject });
    ws.send(JSON.stringify({ id, method, params }));
  });
  await send("Runtime.enable");
  await send("Log.enable");
  await send("Page.enable");
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });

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

  // 每次按鍵都記下來（輸入軌跡）。
  const inputs = [];
  const t0 = Date.now();
  // 按住鍵 holdMs 毫秒。遊戲每個顯示幀才取樣一次按鍵（軟體繪製的 SwiftShader 下每幀可能超過半秒），
  // 按住的時間要大於一個顯示幀，遊戲才看得到「剛按下」。
  async function pressKey(key, code, vk, holdMs = 250) {
    const base = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk };
    inputs.push({ t: (Date.now() - t0) / 1000, key: code, hold_ms: holdMs });
    await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
    await sleep(holdMs);
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
  }

  // 開場動畫階段：滑鼠移到畫面左下角（不會叫出上緣的工具列，也碰不到標題選單項目），之後每隔一會兒按一次鍵
  // （預設空白鍵），直到 phase 變成 menu。選單出現後不再按任何鍵。空白鍵在標題選單是確認：選單剛好在按下前
  // 出現時會選到 START；要接著操作選單的呼叫端改傳 Escape（開場任何鍵都中斷，標題選單不理 Escape）。
  async function skipToMenu(label, seconds, skipKey = [" ", "Space", 32]) {
    const start = Date.now();
    let last = null;
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 2, y: height - 2 });
    while (Date.now() - start < seconds * 1000) {
      last = await state();
      if (last.error) throw new Error(`${label}：頁面回報錯誤：${last.error}`);
      if (last.progress && last.progress.phase === "menu") return { ...last, seconds: (Date.now() - start) / 1000 };
      await pressKey(...skipKey, 1200);
      await sleep(400);
    }
    throw new Error(`${label}：${seconds} 秒內沒有達成（最後狀態 ${JSON.stringify(last)}）`);
  }

  async function screenshot() {
    const shot = await send("Page.captureScreenshot", { format: "png", fromSurface: true });
    return Buffer.from(shot.data, "base64");
  }

  const loadPage = () => {
    if (!fs.existsSync(path.join(root, "hd.pak"))) throw Error("請提供含 hd.pak 的本機網頁測試包");
    return send("Page.navigate", { url: `http://127.0.0.1:${port}/index.html?local=1` });
  };

  return { port, send, evalJs, state, waitFor, pressKey, skipToMenu, screenshot, loadPage, consoleLog, inputs, shutdown };
}

// console 裡的錯誤、例外與警告數（favicon 的 404 不算）。
export function consoleErrorCount(consoleLog) {
  return consoleLog.filter((c) => /error|exception|warning/.test(c.kind) && !/favicon/.test(c.text || "")).length;
}

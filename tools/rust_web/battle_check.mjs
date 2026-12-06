// R7 網頁版第一關玩家路徑驗證（由 tools/rust_web_battle.sh 在 Playwright 映像內以 xvfb-run 執行；Node 22）。
//
// 用完整 Chromium（非 headless），在 Xvfb 畫面上開視窗，只送一般鍵盤輸入：
//   1. Page.bringToFront 後確認 document.visibilityState 是 visible，不是就失敗（不拿背景分頁的結果當通過）。
//   2. 載入頁面，按 Esc 略過開場到標題選單（空白鍵在選單是確認，會搶先選到 START），按 Enter 選 START。
//      軟體繪製下每個遊戲幀可能超過半秒，遊戲每幀才取樣一次按鍵狀態，所以選單與存讀檔的按鍵都按住 1.5 秒以上
//      （這些都只認「剛按下」，按久不會重複）。
//   3. 序章一律按 Enter。進入第一關（node battle_ch01）後，對白與戰場事件按 Enter，指令環或選到單位時按 Esc，
//      其餘狀態只等，直到 fd2Progress.battle 是空字串（戰場可操作，F5 會附戰場快照）。
//   4. 按方向鍵移動地圖游標，確認游標格改變（戰場接受輸入）。
//   5. 按 F5 快速存檔：localStorage 的 fd2fs:.local/share/fd2_re/fd2_save.json 出現新值，內容的節點是
//      battle_ch01、戰場快照的游標格等於存檔前的游標。按 F5 前後頁面不能重新載入（瀏覽器的 F5 是重新整理）。
//   6. 先換到 about:blank 讓舊頁面的 wasm 記憶體釋放，再重新載入頁面（只留 localStorage），略過開場，
//      標題選 LOAD（下、Enter）、選第 1 槽（Enter）。
//      讀回後節點是 battle_ch01、戰場可操作、游標格等於存檔時的游標；讀取探針經虛擬檔案系統讀到的存檔
//      位元組與 localStorage 相同。
//
// 輸出（寫進 --out）：report.json（status passed／failed、各步驟、輸入軌跡、節點軌跡、localStorage 前後值）、
// console.json，以及 title.png、battle.png、battle-loaded.png 三張截圖。
// 結束碼：0 = 通過；1 = 有項目失敗；2 = 參數或環境錯誤。

import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { parseArgs, openBrowser, comparePngBuffers, consoleErrorCount, sleep, log } from "./lib.mjs";

const args = parseArgs(process.argv.slice(2));
const root = args.get("--root");
const outDir = args.get("--out");
const timeoutSec = Number(args.get("--timeout") || 1800);
const [WIDTH, HEIGHT] = String(args.get("--viewport") || "640x400").split("x").map(Number);
const headed = args.get("--headless") !== true;
if (!root || !outDir) {
  console.error("用法：node battle_check.mjs --root <網頁目錄> --out <輸出目錄> [--viewport 寬x高] [--timeout 秒] [--headless]");
  process.exit(2);
}
if (headed && !process.env.DISPLAY) {
  console.error("非 headless 模式需要 DISPLAY（用 xvfb-run 執行）");
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

const SAVE_PATH = ".local/share/fd2_re/fd2_save.json";
const SAVE_KEY = "fd2fs:" + SAVE_PATH;
const BATTLE_NODE = "battle_ch01";
const KEYS = {
  Enter: ["Enter", "Enter", 13], Escape: ["Escape", "Escape", 27], Space: [" ", "Space", 32],
  ArrowRight: ["ArrowRight", "ArrowRight", 39], ArrowLeft: ["ArrowLeft", "ArrowLeft", 37],
  ArrowDown: ["ArrowDown", "ArrowDown", 40], ArrowUp: ["ArrowUp", "ArrowUp", 38], F5: ["F5", "F5", 116],
};

const browser = await openBrowser({ root, width: WIDTH, height: HEIGHT, headed });
const { send, evalJs, state, waitFor, skipToMenu, loadPage, consoleLog, inputs, shutdown } = browser;
const press = (name, holdMs = 300) => browser.pressKey(...KEYS[name], holdMs);
const MENU_HOLD = 1500;

const report = { schema: "fd2-rust-web-battle/1", status: "running", viewport: [WIDTH, HEIGHT], headed,
  started_at: new Date().toISOString(), steps: [], nodes: [], pass: true };
const fail = (why) => { report.pass = false; report.steps.push({ fail: why }); log("失敗：" + why); };
const step = (name, data = {}) => { report.steps.push({ step: name, t: elapsed(), ...data }); log(name, JSON.stringify(data)); };
const t0 = Date.now();
const elapsed = () => (Date.now() - t0) / 1000;
const sha256 = (buf) => crypto.createHash("sha256").update(buf).digest("hex");
const saveShot = (name, png) => {
  fs.writeFileSync(path.join(outDir, name), png);
  return { file: name, bytes: png.length, sha256: sha256(png) };
};
const storedSave = () => evalJs(`localStorage.getItem(${JSON.stringify(SAVE_KEY)})`);
const storageKeys = () => evalJs(`JSON.stringify(Object.keys(localStorage).filter(k => k.startsWith("fd2fs:")).sort())`).then(JSON.parse);
let lastNode = null;
const trackNode = (s) => {
  const p = s.progress;
  if (!p) return;
  const key = `${p.phase}|${p.node}|${p.battle}`;
  if (key !== lastNode) {
    lastNode = key;
    const entry = { t: elapsed(), phase: p.phase, node: p.node, battle: p.battle, frame: p.frame, cursor: p.cursor };
    report.nodes.push(entry);
    log("node", JSON.stringify(entry));
  }
};

// 從序章（或讀檔後）一路到第一關可操作。按鍵規則見檔頭第 3 點。
async function driveToOperableBattle(label, seconds) {
  const start = Date.now();
  let last = null;
  while (Date.now() - start < seconds * 1000) {
    last = await state();
    if (last.error) throw new Error(`${label}：頁面回報錯誤：${last.error}`);
    trackNode(last);
    const p = last.progress || {};
    if (p.node !== BATTLE_NODE) {
      await press("Enter");
      await sleep(300);
      continue;
    }
    if (p.battle === "") return { ...last, seconds: (Date.now() - start) / 1000 };
    if (p.battle === "dialogue" || p.battle === "battle event") {
      await press("Enter");
      await sleep(300);
    } else if (p.battle === "menu open" || p.battle === "unit action") {
      await press("Escape", 800);
      await sleep(500);
    } else {
      await sleep(500);
    }
  }
  throw new Error(`${label}：${seconds} 秒內沒有到達第一關可操作（最後狀態 ${JSON.stringify(last && last.progress)}）`);
}

async function waitOperable(label, seconds) {
  return waitFor(label, (s) => { trackNode(s); return s.progress && s.progress.node === BATTLE_NODE && s.progress.battle === ""; }, seconds);
}

const sameXY = (a, b) => Array.isArray(a) && Array.isArray(b) && a[0] === b[0] && a[1] === b[1];

try {
  // ---- 前景 ----
  await send("Page.bringToFront");
  await loadPage();
  await sleep(1000);
  await send("Page.bringToFront");
  const visibility = await evalJs(`JSON.stringify({visibility: document.visibilityState, hidden: document.hidden, focus: document.hasFocus(), ua: navigator.userAgent})`).then(JSON.parse);
  report.foreground = visibility;
  step("foreground", visibility);
  if (visibility.visibility !== "visible" || visibility.hidden) throw new Error("頁面不是前景（visibilityState 不是 visible）");
  if (headed && /HeadlessChrome/.test(visibility.ua)) throw new Error("要求非 headless，但 userAgent 是 HeadlessChrome");

  // ---- 標題 ----
  const started = await waitFor("遊戲啟動", (s) => s.progress !== null, timeoutSec);
  step("game_started", { seconds: started.seconds, progress: started.progress });
  const menu = await skipToMenu("標題選單", timeoutSec, KEYS.Escape);
  trackNode(menu);
  step("title_menu", { progress: menu.progress });
  report.title = saveShot("title.png", await browser.screenshot());
  report.storage_initial = { keys: await storageKeys(), save: await storedSave() };
  if (report.storage_initial.save !== null) throw new Error("一開始 localStorage 就有存檔（容器的瀏覽器設定檔應該是新的）");

  // ---- START 到第一關 ----
  await sleep(3000);
  await press("Enter", MENU_HOLD);
  await waitFor("START", (s) => { trackNode(s); return s.progress && s.progress.phase !== "menu"; }, 120);
  step("start_selected");
  const ready = await driveToOperableBattle("序章到第一關", timeoutSec);
  step("battle_operable", { seconds: ready.seconds, progress: ready.progress });

  // ---- 移動游標 ----
  const before = ready.progress.cursor;
  let moved = null;
  for (const key of ["ArrowRight", "ArrowLeft", "ArrowDown", "ArrowUp"]) {
    await press(key, 600);
    try {
      moved = await waitFor("游標移動", (s) => s.progress && !sameXY(s.progress.cursor, before), 20);
      report.cursor_move = { key, from: before, to: moved.progress.cursor };
      break;
    } catch { /* 地圖邊緣：換方向 */ }
  }
  if (!moved) throw new Error("方向鍵沒有移動地圖游標");
  step("cursor_moved", report.cursor_move);
  const settled = await waitOperable("游標移動後可操作", 60);
  const cursor = settled.progress.cursor;
  await sleep(1500);
  report.battle = { ...saveShot("battle.png", await browser.screenshot()), progress: (await state()).progress };

  // ---- F5 存檔 ----
  await evalJs(`globalThis.fd2PageMarker = "before-f5"; 0`);
  const saveBefore = await storedSave();
  await press("F5", 800);
  let saved = null;
  const tSave = Date.now();
  while (Date.now() - tSave < 60000) {
    saved = await storedSave();
    if (saved !== null && saved !== saveBefore) break;
    await sleep(250);
  }
  const marker = await evalJs(`globalThis.fd2PageMarker ?? null`);
  if (marker !== "before-f5") throw new Error("按 F5 後頁面重新載入了（瀏覽器的重新整理沒有被遊戲攔下）");
  if (saved === null || saved === saveBefore) throw new Error("按 F5 後 localStorage 沒有出現新的存檔");
  const saveBytes = Buffer.from(saved, "base64");
  const saveJson = JSON.parse(saveBytes.toString("utf8"));
  const snap = saveJson.battle_snapshot || null;
  report.save = { key: SAVE_KEY, bytes: saveBytes.length, sha256: sha256(saveBytes), node: saveJson.node,
    chapter: saveJson.chapter ?? null, snapshot: snap && { version: snap.version, node: snap.node,
      cursor: [snap.cursor_x, snap.cursor_y], map_sha256: snap.map_sha256 }, keys_after: await storageKeys() };
  step("saved", report.save);
  if (saveJson.node !== BATTLE_NODE) fail(`存檔節點是 ${saveJson.node}，不是 ${BATTLE_NODE}`);
  if (!snap) fail("存檔沒有戰場快照");
  else if (!sameXY([snap.cursor_x, snap.cursor_y], cursor)) fail(`快照游標 ${[snap.cursor_x, snap.cursor_y]} 與存檔前游標 ${cursor} 不同`);

  // ---- 重新載入、標題 LOAD ----
  await send("Page.navigate", { url: "about:blank" });
  await sleep(5000);
  await loadPage();
  await sleep(1000);
  await send("Page.bringToFront");
  const marker2 = await evalJs(`globalThis.fd2PageMarker ?? null`);
  if (marker2 !== null) fail("重新載入後頁面狀態還在（不是新的頁面）");
  const restarted = await waitFor("重新載入後遊戲啟動", (s) => s.progress !== null && s.progress.frame !== undefined, timeoutSec);
  step("reloaded", { seconds: restarted.seconds, visibility: await evalJs("document.visibilityState") });
  const menu2 = await skipToMenu("重新載入後標題選單", timeoutSec, KEYS.Escape);
  trackNode(menu2);
  if ((await storedSave()) !== saved) fail("重新載入後 localStorage 的存檔變了");
  await sleep(3000);
  await press("ArrowDown", MENU_HOLD);
  await sleep(1500);
  await press("Enter", MENU_HOLD);
  const slots = await waitFor("LOAD 選槽", (s) => { trackNode(s); return s.progress && s.progress.phase !== "menu"; }, 120);
  if (slots.progress.phase !== "loadslots") throw new Error(`按 LOAD 後進到 ${JSON.stringify(slots.progress)}，不是選槽畫面`);
  step("load_slots", { progress: slots.progress });
  await sleep(1500);
  await press("Enter", MENU_HOLD);
  const loaded = await waitOperable("讀回第一關", 300);
  report.loaded = { ...saveShot("battle-loaded.png", await browser.screenshot()), progress: loaded.progress };
  step("loaded", { progress: loaded.progress });
  if (!sameXY(loaded.progress.cursor, cursor)) fail(`讀回後游標 ${loaded.progress.cursor} 與存檔時 ${cursor} 不同`);
  report.loaded.compare_with_battle = comparePngBuffers(fs.readFileSync(path.join(outDir, "battle.png")),
    fs.readFileSync(path.join(outDir, "battle-loaded.png")));

  // ---- 經虛擬檔案系統讀回存檔 ----
  await evalJs(`globalThis.fd2Probe = ${JSON.stringify(SAVE_PATH)}; 0`);
  let probe = null;
  const tProbe = Date.now();
  while (Date.now() - tProbe < 30000) {
    probe = await evalJs(`JSON.stringify(globalThis.fd2ProbeResult ?? null)`).then(JSON.parse);
    if (probe && probe.path === SAVE_PATH) break;
    await sleep(250);
  }
  report.probe = probe;
  const savedAfter = await storedSave();
  report.storage_final = { keys: await storageKeys(), save_sha256: savedAfter && sha256(Buffer.from(savedAfter, "base64")) };
  if (!probe || !probe.ok) fail("讀取探針讀不到存檔：" + JSON.stringify(probe));
  else if (probe.sha256 !== report.save.sha256 || probe.len !== report.save.bytes) fail("讀取探針讀到的存檔與 F5 寫入的不同");
  else step("probe_matches_save", { sha256: probe.sha256 });
} catch (e) {
  fail(String(e && e.stack || e));
}

report.inputs = inputs;
report.console_errors = consoleErrorCount(consoleLog);
report.console_messages = consoleLog.length;
report.exceptions = consoleLog.filter((c) => c.kind === "exception").length;
if (report.exceptions) fail(`頁面有 ${report.exceptions} 個未處理例外`);
report.status = report.pass ? "passed" : "failed";
report.finished_at = new Date().toISOString();
report.seconds = elapsed();
fs.writeFileSync(path.join(outDir, "console.json"), JSON.stringify(consoleLog, null, 2));
fs.writeFileSync(path.join(outDir, "report.json"), JSON.stringify(report, null, 2));
log(report.pass ? "通過" : "失敗", `${report.seconds.toFixed(0)} 秒，按鍵 ${inputs.length} 次，console ${consoleLog.length} 則（錯誤與警告 ${report.console_errors}）`);
shutdown();
process.exit(report.pass ? 0 : 1);

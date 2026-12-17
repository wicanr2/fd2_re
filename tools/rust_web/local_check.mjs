// 在離線容器內檢查本機網頁測試包。使用正式啟動器時傳入 --launcher。
import assert from "node:assert/strict";
import fs from "node:fs";
import { createHash } from "node:crypto";
import { openBrowser, sleep, log } from "./lib.mjs";

const browser = await openBrowser({ root: "/tmp/web", width: 640, height: 400 });
const { send, evalJs, waitFor, skipToMenu, consoleLog } = browser;
const base = "http://127.0.0.1:" + (process.argv.includes("--launcher") ? 19895 : browser.port) + "/index.html";
const packsOnly = process.argv.includes("--packs-only");
try {
  if (packsOnly) {
    await send("Network.enable");
    await send("Network.setBlockedURLs", {urls:["*fd2.js"]});
  }
  await send("Page.navigate", { url: base });
  for (let i = 0; i < 80 && !await evalJs("document.getElementById('choose')?.hidden === false"); i++) await sleep(100);
  assert.equal(await evalJs("document.getElementById('choose').hidden"), false);
  assert.equal(await evalJs("typeof fd2Pak"), "undefined");
  const {root} = await send("DOM.getDocument");
  const {nodeId} = await send("DOM.querySelector", {nodeId:root.nodeId, selector:"#hd"});
  await send("DOM.setFileInputFiles", {nodeId, files:["/tmp/web/index.html"]});
  await sleep(500);
  assert.match(await evalJs("document.getElementById('notice').textContent"), /無法載入/);
  assert.equal(await evalJs("typeof fd2Progress"), "undefined");
  log("未選包及錯誤包均未啟動");
  if (process.argv.includes("--manual")) {
    await send("DOM.setFileInputFiles", {nodeId, files:["/tmp/web/hd.pak"]});
  } else {
    await send("Page.navigate", {url:base + "?local=1"});
  }
  await sleep(500);
  if (packsOnly) {
    for (let i = 0; i < 300 && !await evalJs("!!globalThis.fd2Pak"); i++) {
      if (await evalJs("!document.getElementById('choose').hidden")) throw Error("包載入失敗");
      await sleep(500);
    }
    assert.ok(await evalJs("globalThis.fd2Pak?.length > 2 ** 31"));
  } else {
    const ready = await waitFor("遊戲啟動", s => s.progress != null, 300);
    log("啟動", ready.progress, await evalJs("fd2Pak.length"));
  }
  const retained = await evalJs("fd2Pak.payloadBytes");
  assert.ok(retained > 0 && retained < await evalJs("fd2Pak.length"), "未共用重複素材");
  log("基礎包與 HD 內容常駐位元組", retained);
  const compared = await evalJs("fd2Pak.comparedBytes");
  const reads = await evalJs("fd2Pak.rangeReads");
  if (reads !== undefined || process.argv.includes("--require-ranges")) {
    assert.ok(Number.isInteger(reads) && reads >= 0);
    assert.ok(retained <= fs.statSync("/tmp/web/assets.pak").size + 64 * 1024 * 1024);
    log("本機 HD 區段讀取次數", reads);
  } else if (compared !== undefined || process.argv.includes("--require-stream-compare")) {
    assert.ok(compared > 0 && compared + retained <= await evalJs("fd2Pak.length"));
    log("直接分段比對的重複素材位元組", compared);
  }
  // 取超過 2 GiB 位置的正式檔案，經 wasm 的 VFS 讀回，比對原檔。
  const file = fs.openSync("/tmp/web/hd.pak", "r");
  const read = (pos, len) => {
    const bytes = Buffer.alloc(len);
    assert.equal(fs.readSync(file, bytes, 0, len, pos), len);
    return bytes;
  };
  const size = read(8, 4).readUInt32LE(0);
  const entries = JSON.parse(read(12, size).toString()).files;
  const [path, [offset, n]] = Object.entries(entries).find(([name, [at]]) => at > 2 ** 31 && name.endsWith(".png"));
  const sha = createHash("sha256").update(read(12 + size + offset, n)).digest("hex");
  fs.closeSync(file);
  if (packsOnly) {
    const actual = await evalJs(`(async () => {
      const len = new DataView(fd2Pak.subarray(0,12).buffer).getUint32(8,true);
      const files = JSON.parse(new TextDecoder().decode(fd2Pak.subarray(12,12+len))).files;
      const [pos, n] = files[${JSON.stringify(path)}];
      return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", fd2Pak.subarray(12+len+pos,12+len+pos+n))));
    })()`);
    assert.equal(Buffer.from(actual).toString("hex"), sha);
    log("僅檢查網頁資產，超過 2 GiB 的檔案雜湊相符");
    browser.shutdown();
    process.exit(0);
  }
  await evalJs(`globalThis.fd2Probe = ${JSON.stringify(path)}; 0`);
  for (let i = 0; i < 100 && !await evalJs("!!globalThis.fd2ProbeResult"); i++) await sleep(400);
  const probe = await evalJs("globalThis.fd2ProbeResult");
  assert.equal(probe?.sha256, sha);
  log("HD 檔案跨 2 GiB 讀回相符", probe);
  const menu = await skipToMenu("標題", 300, ["Escape", "Escape", 27]);
  log("已到標題", menu.progress);
  if (process.argv.includes("--switch")) {
    if (process.argv.includes("--touch")) {
      await send("Emulation.setTouchEmulationEnabled", {enabled:true});
      const tap = async y => {
        await send("Input.dispatchTouchEvent", {type:"touchStart", touchPoints:[{x:78, y, id:1}]});
        await send("Input.dispatchTouchEvent", {type:"touchEnd", touchPoints:[]});
      };
      await tap(1);
      await sleep(500);
      await tap(12);
    } else {
      const mouse = (type, x, y, button = "none") => send("Input.dispatchMouseEvent", {type, x, y, button, clickCount:1});
      await mouse("mouseMoved", 78, 1);
      await sleep(1500);
      await mouse("mouseMoved", 78, 12);
      await mouse("mousePressed", 78, 12, "left");
      await sleep(1300);
      await mouse("mouseReleased", 78, 12, "left");
    }
    const theme = () => evalJs(`JSON.parse(atob(localStorage.getItem("fd2fs:.local/share/fd2_re/fd2_settings.json") || "e30=")).theme_id`);
    for (let i = 0; i < 240 && await theme() !== "modern-handpainted-a"; i++) {
      if (i % 40 === 0) {
        const diag = await evalJs("({error:globalThis.fd2Error,frame:fd2Progress.frame,reads:fd2Pak.rangeReads,bytes:fd2Pak.payloadBytes})");
        if (diag.error) throw Error(diag.error);
        log("HD 切換中", diag);
      }
      await sleep(500);
    }
    assert.equal(await theme(), "modern-handpainted-a");
    log("工具列已切到 HD，設定已保存");
    if (reads !== undefined) {
      const bytes = await evalJs("fd2Pak.payloadBytes");
      assert.ok(bytes <= fs.statSync("/tmp/web/assets.pak").size + 64 * 1024 * 1024);
      log("HD 切換後素材位元組與區段讀取次數", bytes, await evalJs("fd2Pak.rangeReads"));
    }
  }
  assert.equal((await browser.state()).error, null);
} catch (err) {
  console.error(await evalJs("document.getElementById('notice')?.textContent + document.getElementById('status')?.textContent").catch(String));
  console.error(consoleLog.slice(-6));
  throw err;
} finally {
  browser.shutdown();
}

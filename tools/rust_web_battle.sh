#!/bin/bash
# R7 網頁版第一關玩家路徑驗證（docs/goal/119）：在 Playwright 映像內以 xvfb-run 開完整 Chromium（非 headless），
# 確認頁面在前景，從開場正常走到第一關可操作、F5 存檔、重新載入、標題 LOAD 讀回（tools/rust_web/battle_check.mjs）。
# 軟體繪製（SwiftShader）的速度和視窗像素數成正比，預設用遊戲邏輯解析度 640x400。
#
# 用法：tools/rust_web_battle.sh <網頁目錄（build_rust_wasm.sh 的輸出）> <收據目錄>
# 環境變數：FD2_WEB_VIEWPORT（預設 640x400）、FD2_WEB_TIMEOUT（各階段等待秒數，預設 1800）、
#   FD2_WEB_TIMEOUT_TOTAL（整個容器的秒數，預設 5400）、FD2_PLAYWRIGHT_IMAGE（預設 mcr.microsoft.com/playwright:v1.56.1-noble）。
# 邊界：容器一律 --rm、--network none、帶目前使用者 UID/GID；網頁目錄與檢查腳本唯讀掛載。
# --init：xvfb-run 靠 Xvfb 送來的 USR1 得知畫面就緒，它當容器的 PID 1 時收不到這個訊號，會一直等。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
web="$(cd "${1:?網頁目錄}" && pwd -P)"
out="$(mkdir -p "${2:?收據目錄}" && cd "$2" && pwd -P)"
image="${FD2_PLAYWRIGHT_IMAGE:-mcr.microsoft.com/playwright:v1.56.1-noble}"
for n in index.html fd2.js fd2_bg.wasm assets.pak BUILD.json; do
  test -s "$web/$n" || { echo "缺少 $web/$n（先跑 tools/build_rust_wasm.sh）" >&2; exit 2; }
done
test -f "$root/tools/rust_web/battle_check.mjs"
test -f "$root/tools/rust_web/lib.mjs"
cp "$web/BUILD.json" "$out/BUILD.json"
rm -rf "$out/web"
mkdir -p "$out/web"
echo "== 瀏覽器（完整 Chromium，Xvfb）"
timeout "${FD2_WEB_TIMEOUT_TOTAL:-5400}s" docker run --rm --init --network none --pids-limit 1024 --memory 6g --cpus 4 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" -e HOME=/tmp/h \
  --mount "type=bind,source=$web,target=/web,readonly" \
  --mount "type=bind,source=$root/tools/rust_web,target=/check,readonly" \
  --mount "type=bind,source=$out,target=/out" "$image" \
  xvfb-run -a -s "-screen 0 1280x800x24" node /check/battle_check.mjs --root /web --out /out/web \
    --viewport "${FD2_WEB_VIEWPORT:-640x400}" --timeout "${FD2_WEB_TIMEOUT:-1800}" 2>&1 | tee "$out/web.log"

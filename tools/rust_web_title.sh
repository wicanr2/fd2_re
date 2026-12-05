#!/bin/bash
# R7 網頁版標題畫面驗證（docs/goal/119）：
#   1. 桌面參考：以 tools/rust_r5_app_frames.sh 跑 Bevy 外殼（Xvfb），腳本 tools/rust_web/title-menu-1280x800.json，
#      取標題選單的視窗截圖（1280x800）。FD2_WEB_REF 指到既有的截圖 PNG 可略過這一步。
#   2. 網頁：在 Playwright 映像（Chromium headless shell）載入 tools/build_rust_wasm.sh 的產物，等標題選單出現，
#      截圖、與桌面參考逐像素比較，並收集瀏覽器 console 訊息（tools/rust_web/title_check.mjs）。
#   3. --persist：另做存檔讀檔驗證（在標題點工具列的「字級」鈕讓遊戲寫設定檔、確認寫進 localStorage、重新載入頁面後
#      經虛擬檔案系統讀回相同位元組，另核對一個資產包內的檔案）。
#   開場動畫以按空白鍵略過（原版任何鍵都中斷可略過的幕）；軟體繪製的 SwiftShader 在 1280x800 約每秒 1 到 2 個遊戲幀，
#   等開場自然播完要二十分鐘以上。
#
# 用法：tools/rust_web_title.sh <網頁目錄（build_rust_wasm.sh 的輸出）> <收據目錄> [--persist]
# 環境變數：FD2_RUST_BUILD／FD2_RUST_TARGET 同 tools/rust_r5_app_frames.sh（桌面外殼的建置目錄）、FD2_WEB_REF、
#   FD2_WEB_TIMEOUT（等標題選單的秒數，預設 600）、FD2_PLAYWRIGHT_IMAGE（預設 mcr.microsoft.com/playwright:v1.56.1-noble）。
# 邊界：容器一律 --rm、--network none、帶目前使用者 UID/GID；網頁目錄唯讀掛載。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
web="$(cd "${1:?網頁目錄}" && pwd -P)"
out="$(mkdir -p "${2:?收據目錄}" && cd "$2" && pwd -P)"
persist=()
[ "${3:-}" = "--persist" ] && persist=(--persist)
image="${FD2_PLAYWRIGHT_IMAGE:-mcr.microsoft.com/playwright:v1.56.1-noble}"
for n in index.html fd2.js fd2_bg.wasm assets.pak; do
  test -s "$web/$n" || { echo "缺少 $web/$n（先跑 tools/build_rust_wasm.sh）" >&2; exit 2; }
done
test -f "$root/tools/rust_web/title_check.mjs"

ref="${FD2_WEB_REF:-}"
if [ -z "$ref" ]; then
  echo "== 桌面參考（Bevy 外殼，Xvfb）"
  bash "$root/tools/rust_r5_app_frames.sh" "$out/desktop" "$root/tools/rust_web/title-menu-1280x800.json"
  ref="$out/desktop/title-menu-1280x800/app/shots/title-menu.png"
fi
test -s "$ref" || { echo "沒有桌面參考截圖 $ref" >&2; exit 2; }
cp "$ref" "$out/desktop-title.png"

echo "== 瀏覽器（Chromium headless shell）"
rm -rf "$out/web"
mkdir -p "$out/web"
timeout "${FD2_WEB_TIMEOUT_TOTAL:-3000}s" docker run --rm --network none --pids-limit 1024 --memory 6g --cpus 4 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" -e HOME=/tmp/h \
  --mount "type=bind,source=$web,target=/web,readonly" \
  --mount "type=bind,source=$root/tools/rust_web,target=/check,readonly" \
  --mount "type=bind,source=$out,target=/out" "$image" \
  node /check/title_check.mjs --root /web --out /out/web --ref /out/desktop-title.png \
    --timeout "${FD2_WEB_TIMEOUT:-600}" "${persist[@]}" 2>&1 | tee "$out/web.log"

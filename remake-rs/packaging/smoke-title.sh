#!/bin/bash
# smoke-title.sh — 在 Xvfb 下啟動本機完整版（assemble-local-full.sh 的輸出），照正常開場的按鍵略過路徑（反覆按 Esc）
# 走到標題選單，擷取視窗畫面。確認 AppImage 真的開窗、載入素材、播完開場。
# 軟體繪製（Mesa lavapipe）很慢，幀間隔可到數秒，所以以記錄檔的 "[cutscene] title menu ready" 判斷抵達，不用固定秒數。
# 這只證明封包能開窗並載入素材；不等於實體桌面輸入、音訊或 GPU 驗收。
# 用法：smoke-title.sh <LOCAL_FULL_DIR> <輸出目錄>      輸出目錄必須是尚未存在的新目錄
#       smoke-title.sh <完整版.AppImage> <輸出目錄>   交付用的單檔完整包（tools/build_fd2_full_local.py 的輸出）
# 輸出：title-first-frame.png（第一個非單色畫面）、title-menu.png（標題選單）、fd2.log、xvfb.log
# 環境變數：FD2_TTF_FONT 指定 CJK 字型（預設 /usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc，唯讀掛進容器）
#           FD2_SMOKE_TIMEOUT 整體逾時秒數，預設 1500
# 容器名稱都以 fd2-r7-smoke- 開頭；結束時只停自己建立的那一個。
set -euo pipefail
source "$(dirname "$0")/lib.sh"
full="$(readlink -f "${1:?需要本機完整版目錄或完整版 AppImage}")"
out="${2:?需要輸出目錄}"
if [[ -f "$full" && "$full" == *.AppImage ]]; then
  # 單檔完整包：AppRun 自己設 FD2_ASSET_PACK／FD2_MODERN_THEME_PACK，使用者資料放輸出目錄。
  test -x "$full" || { echo "$full 不可執行" >&2; exit 2; }
  launch="/full/$(basename "$full") --appimage-extract-and-run"
  full="$(dirname "$full")"
  data_env=(-e XDG_DATA_HOME=/out/xdg)
else
  test -x "$full/run-fd2-local-full.sh" || { echo "$full 不是本機完整版" >&2; exit 2; }
  launch="/full/run-fd2-local-full.sh --appimage-extract-and-run"
  data_env=()
fi
test ! -e "$out" || { echo "$out 已存在，不覆寫" >&2; exit 2; }
mkdir -p "$out/socket"
out="$(readlink -f "$out")"
ttf="${FD2_TTF_FONT:-/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc}"
fonts=()
if [[ -f "$ttf" ]]; then fonts=(--mount "type=bind,source=$ttf,target=/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc,readonly"); fi
name="fd2-r7-smoke-$$"
common=(--rm --network none --user "$(id -u):$(id -g)" --log-opt max-size=10m --log-opt max-file=3)
stop_app() { docker stop -t 3 "$name-app" >/dev/null 2>&1 || true; }
trap stop_app EXIT

docker run -d "${common[@]}" --init --name "$name-app" --memory 6g --cpus 4 --pids-limit 1024 \
  --mount "type=bind,source=$full,target=/full,readonly" \
  --mount "type=bind,source=$out,target=/out" \
  --mount "type=bind,source=$out/socket,target=/tmp/.X11-unix" "${fonts[@]}" \
  -e DISPLAY=:96 -e HOME=/tmp/fd2-home -e FD2_LOCAL_FULL_DATA=/out/xdg -e XDG_CACHE_HOME=/tmp/fd2-cache \
  -e FD2_CAMPAIGN=canonical -e FD2_REQUIRE_ORIGINAL=1 -e FD2_MUTE=1 -e FD2_SEED=4 -e FD2_CUTSCENE_LOG=1 \
  -e WGPU_BACKEND=vulkan -e LIBGL_ALWAYS_SOFTWARE=1 -e LP_NUM_THREADS=2 -e RUST_LOG=warn "${data_env[@]}" \
  "$image_appimage" bash -euc '
    mkdir -p "$HOME" "$XDG_CACHE_HOME"
    rm -f /tmp/.X11-unix/X96
    # -noreset：控制端的 xdotool 反覆連線找視窗，最後一個客戶端斷線時 Xvfb 預設會重設，fd2 若在重設中連線會失敗。
    Xvfb :96 -screen 0 1280x800x24 -nolisten tcp -ac -noreset >/out/xvfb.log 2>&1 &
    xvfb=$!
    trap "kill $xvfb 2>/dev/null || true" EXIT
    for _ in $(seq 1 100); do test ! -S /tmp/.X11-unix/X96 || break; sleep 0.1; done
    test -S /tmp/.X11-unix/X96
    mkdir -p /out/xdg
    timeout '"${FD2_SMOKE_TIMEOUT:-1500}"'s '"$launch"' >/out/fd2.log 2>&1
  ' >/dev/null

timeout "$(( ${FD2_SMOKE_TIMEOUT:-1500} + 60 ))s" docker run "${common[@]}" --name "$name-driver" --memory 512m --cpus 1 --pids-limit 128 \
  --mount "type=bind,source=$out,target=/out" \
  --mount "type=bind,source=$out/socket,target=/tmp/.X11-unix,readonly" \
  -e DISPLAY=:96 -w /out fd2-promo-local:latest bash -euc '
    for _ in $(seq 1 600); do
      wid="$(xdotool search --onlyvisible --name "fd2_re rust" 2>/dev/null | head -1)"
      test -z "$wid" || break
      sleep 0.2
    done
    test -n "$wid"
    capture() { import -window "$wid" -depth 8 -define png:exclude-chunks=date,time "$1"; }
    for _ in $(seq 1 200); do
      capture title-first-frame.png
      if test "$(identify -format "%k" title-first-frame.png)" -gt 1; then break; fi
      sleep 0.5
    done
    for _ in $(seq 1 1200); do
      if grep -Fq "[cutscene] title menu ready" fd2.log; then break; fi
      xdotool windowfocus --sync "$wid"
      xdotool keydown Escape
      sleep 0.45
      xdotool keyup Escape
      sleep 0.3
    done
    grep -Fq "[cutscene] title menu ready" fd2.log || { echo "未抵達標題選單" >&2; exit 1; }
    # 記錄檔先於選單畫出；等到相隔超過一個幀間隔的兩次擷取相同才算畫好。
    capture /tmp/settle.png
    for _ in $(seq 1 30); do
      sleep 2.5
      capture title-menu.png
      if compare -metric AE /tmp/settle.png title-menu.png null: 2>/dev/null; then echo "標題選單畫面穩定"; exit 0; fi
      cp title-menu.png /tmp/settle.png
    done
    echo "標題選單畫面一直在變" >&2
    exit 1
  '
stop_app
if find "$out" -user root -print -quit | grep -q .; then echo "發現 root 擁有的輸出" >&2; exit 1; fi
rm -f "$out/socket"/X96
rmdir "$out/socket"
ls -l "$out"

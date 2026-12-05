#!/bin/sh
# 本機完整版的啟動腳本（assemble-local-full.sh 複製進去）。把素材包與現代主題指給引擎，再啟動 fd2。
#
# 引擎的資產查找先中先贏：使用者資料層（$XDG_DATA_HOME/fd2_re/assets）、AppImage 的 $APPDIR/assets、
# macOS .app 的 Resources/assets、執行檔旁的 assets。AppImage 與 .app 內的唯讀 assets/ 只有公開資料，
# 沒有素材包產生的 map.json、tileset.png 等，會先被找到而擋住本目錄的 assets/。所以這兩種包以本目錄的 userdata/
# 當 XDG_DATA_HOME（可攜模式，存檔也放在這裡），並把合併後的 assets/ 接進使用者資料層。
# 要改資料目錄就設 FD2_LOCAL_FULL_DATA。Windows 與直接放 fd2 的情況，執行檔旁的 assets/ 就是合併後的，不需要這步。
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
export FD2_ASSET_PACK="$here/assets"
# 主題圖放在 assets/themes/modern；AppImage 的唯讀基底只有 catalog.json，所以用環境變數指到同一處。
if [ -f "$here/assets/themes/modern/catalog.json" ] && [ -n "$(find "$here/assets/themes/modern" -maxdepth 1 -name "*.png" -print -quit)" ]; then
  export FD2_MODERN_THEME_PACK="$here/assets/themes/modern"
fi
portable() {
  export XDG_DATA_HOME="${FD2_LOCAL_FULL_DATA:-$here/userdata}"
  mkdir -p "$XDG_DATA_HOME/fd2_re"
  ln -sfn "$here/assets" "$XDG_DATA_HOME/fd2_re/assets"
}
if [ -x "$here/fd2" ]; then exec "$here/fd2" "$@"; fi
if [ -x "$here/FD2.app/Contents/MacOS/fd2" ]; then portable; exec "$here/FD2.app/Contents/MacOS/fd2" "$@"; fi
appimage=$(find "$here" -maxdepth 1 -type f -name "*.AppImage" | head -n 1)
if [ -n "$appimage" ]; then portable; [ -x "$appimage" ] || chmod +x "$appimage"; exec "$appimage" "$@"; fi
echo "找不到 fd2、FD2.app 或 AppImage" >&2
exit 1

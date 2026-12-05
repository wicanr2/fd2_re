#!/bin/bash
# assemble-local-full.sh — 組裝只供本機／授權交付使用的 FD2 完整版（Rust 版）；主機只負責啟動 Docker。
# 對照 Go 版 remake/packaging/assemble-local-full.sh。引擎包（build-*.sh 的產物）不含原版素材與 HD 主題，
# 這支腳本把「引擎 + 原版分離素材包 + 目前工作樹的 remake/assets」併成可直接執行的目錄，可另加 HD 主題。
#
# 用法：assemble-local-full.sh <linux|windows|macos> ASSET_PACK_DIR OUTPUT_NAME [MODERN_THEME_PACK_DIR]
#   linux    引擎取 dist/<版本>/build/linux-x86_64/patch/ 的 AppImage
#   windows  引擎取 dist/<版本>/stage/windows-x86_64/FD2-<版本>-windows-x86_64/（fd2.exe、start-fd2.bat 與說明）
#   macos    引擎取 dist/<版本>/stage/macos-universal/FD2-<版本>-macos-universal/FD2.app
#   ASSET_PACK_DIR          原版分離素材包（要有 manifest.json 與 surfaces、palette、animations）
#   MODERN_THEME_PACK_DIR   選填。現代主題素材包（例如 fd2-assets-private/packs/fd2-modern-handpainted-a），唯讀掛載，
#                           依 remake/assets/themes/modern/catalog.json 的 runtime_candidate 清單用
#                           tools/sync_modern_theme_private.py --runtime-only 複製
# 環境變數：FD2_REMAKE_ASSETS 指定 remake/assets（含產生的 map.json 等；在工作樹副本中指向主工作區的），預設 <repo>/remake/assets
# 輸出：remake-rs/packaging/dist/local-full/<OUTPUT_NAME>/。這個目錄含授權素材，不得散布。
set -euo pipefail
source "$(dirname "$0")/lib.sh"

if [[ "$#" -lt 3 || "$#" -gt 4 ]]; then
  echo "用法：$0 <linux|windows|macos> ASSET_PACK_DIR OUTPUT_NAME [MODERN_THEME_PACK_DIR]" >&2
  exit 2
fi
platform="$1"
pack="$(readlink -f "$2")"
name="$3"
theme=""
if [[ "$#" == 4 ]]; then theme="$(readlink -f "$4")"; fi
runtime_assets="$(readlink -f "${FD2_REMAKE_ASSETS:-$root/remake/assets}")"
case "$name" in
  ""|*[!A-Za-z0-9._-]*) echo "OUTPUT_NAME 只能包含英數、點、底線與連字號" >&2; exit 2 ;;
esac
case "$platform" in
  linux) payload="$out_root/build/linux-x86_64/patch" ;;
  windows) payload="$out_root/stage/windows-x86_64/FD2-$version-windows-x86_64" ;;
  macos) payload="$out_root/stage/macos-universal/FD2-$version-macos-universal" ;;
  *) echo "平台只能是 linux、windows 或 macos" >&2; exit 2 ;;
esac
for dir in "$payload" "$pack" "$runtime_assets"; do
  test -d "$dir" || { echo "找不到 $dir" >&2; exit 2; }
done
test -f "$pack/manifest.json" || { echo "素材包沒有 manifest.json" >&2; exit 2; }
for required in surfaces palette animations; do
  test -d "$pack/$required" || { echo "素材包缺少執行期目錄 $required；拒絕使用僅供封存的素材包" >&2; exit 2; }
done
if [[ -n "$theme" ]]; then test -d "$theme" || { echo "找不到 $theme" >&2; exit 2; }; fi
mkdir -p "$dist/local-full"
head="$(git -C "$root" rev-parse HEAD)"

extra=()
if [[ -n "$theme" ]]; then extra+=(--mount "type=bind,source=$theme,target=/theme,readonly"); fi
docker run --rm --network none --memory 3g --cpus 3 --pids-limit 384 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  -e FD2_ENGINE_HEAD="$head" -e FD2_OUTPUT_NAME="$name" -e FD2_PLATFORM="$platform" -e FD2_VERSION="$version" -e HOME=/tmp/fd2-home \
  --mount "type=bind,source=$root,target=/repo,readonly" \
  --mount "type=bind,source=$payload,target=/payload,readonly" \
  --mount "type=bind,source=$pack,target=/pack,readonly" \
  --mount "type=bind,source=$runtime_assets,target=/runtime-assets,readonly" \
  --mount "type=bind,source=$dist/local-full,target=/out" \
  "${extra[@]}" -w /repo --entrypoint /bin/bash "$image_appimage" -euo pipefail /repo/remake-rs/packaging/inner-local-full.sh

if find "$dist/local-full/$name" -user root -print -quit | grep -q .; then echo "發現 root 擁有的輸出" >&2; exit 1; fi
echo "完成：$dist/local-full/$name"

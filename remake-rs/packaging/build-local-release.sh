#!/bin/bash
# build-local-release.sh — 在本機 Docker 建置三平台 Rust 版引擎包，彙整成
# dist/<版本>/{patch,smoke,SHA256SUMS.json}（與 Go 版 release.yml 的 dist-all/<版本>/ 同格式）。
#
# 與凍結的 Go 版 remake/packaging/build-local-release.sh 對照：
#   Linux   build-appimage.sh，AppImage 在 Xvfb 下以 FD2_PACKAGE_SELF_CHECK=1 自檢。
#   Windows build-windows.sh，mingw-w64 交叉建置，自檢在 Wine＋Xvfb 執行。
#   macOS   build-macos.sh，osxcross 每弧各編一次再 lipo；Linux 上無法執行 Mach-O，收據標 static-verified。
# 用法：build-local-release.sh [linux] [windows] [macos]   （不給參數就三個都做，依序一次只跑一個重量級建置）
# 工作樹有未提交變更時需設 FD2_ALLOW_DIRTY=1，收據記 source_dirty=true，彙整時加 --allow-dirty。
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd -P)"
source "$here/lib.sh"
platforms=("$@")
if [[ "${#platforms[@]}" == 0 ]]; then platforms=(linux windows macos); fi
for platform in "${platforms[@]}"; do
  case "$platform" in
    linux) bash "$here/build-appimage.sh" ;;
    windows) bash "$here/build-windows.sh" ;;
    macos) bash "$here/build-macos.sh" ;;
    *) echo "平台只能是 linux、windows、macos" >&2; exit 2 ;;
  esac
done

if [[ "${#platforms[@]}" == 3 ]]; then
  echo "== 彙整"
  if [[ -e "$out_root/patch" || -e "$out_root/smoke" || -e "$out_root/SHA256SUMS.json" ]]; then
    if [[ "${FD2_CLEAN:-}" == 1 ]]; then
      rm -rf -- "$out_root/patch" "$out_root/smoke" "$out_root/SHA256SUMS.json"
    else
      echo "已有 $out_root 的彙整輸出；要覆蓋請設 FD2_CLEAN=1" >&2
      exit 1
    fi
  fi
  collect_flags=""
  if [[ "${FD2_ALLOW_DIRTY:-}" == 1 ]]; then collect_flags="--allow-dirty"; fi
  fd2_run "$image_appimage" inner-collect.sh -e "FD2_COLLECT_FLAGS=$collect_flags"
  fd2_check_owner
  echo "完成：$out_root"
fi

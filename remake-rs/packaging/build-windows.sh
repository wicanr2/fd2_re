#!/bin/bash
# build-windows.sh — 正式 Windows x86_64 zip（Rust 版，mingw-w64 交叉編譯，Wine＋Xvfb 自檢）。
# 輸出：remake-rs/packaging/dist/<版本>/build/windows-x86_64/{patch,smoke}、組包目錄在 .../stage/windows-x86_64/。
# 對照 Go 版 remake/packaging/build-windows.sh 與 build-local-release.sh 的 Windows 段；映像見
# tools/docker/fd2-rust-mingw.Dockerfile。Wine 不是原生 Windows，收據標明「不等於實機驗收」。
set -euo pipefail
source "$(dirname "$0")/lib.sh"
fd2_prepare
fd2_clean_platform windows-x86_64
echo "== Windows x86_64（$version）"
fd2_run "$image_mingw" inner-windows.sh
fd2_check_owner
echo "完成：$out_root/build/windows-x86_64/patch"

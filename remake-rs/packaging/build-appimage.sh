#!/bin/bash
# build-appimage.sh — 正式 Linux x86_64 AppImage（Rust 版）。編譯、組裝、驗證都在一次性容器內執行。
# 輸出：remake-rs/packaging/dist/<版本>/build/linux-x86_64/{patch,smoke}、組包目錄在 .../stage/linux-x86_64/。
# 對照 Go 版 remake/packaging/build-appimage.sh；容器映像見 tools/docker/fd2-rust-appimage.Dockerfile。
set -euo pipefail
source "$(dirname "$0")/lib.sh"
fd2_prepare
fd2_clean_platform linux-x86_64
mkdir -p "$out_root"
echo "== Linux x86_64（$version）"
fd2_run "$image_appimage" inner-appimage.sh
fd2_check_owner
echo "完成：$out_root/build/linux-x86_64/patch"

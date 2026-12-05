#!/bin/bash
# build-macos.sh — macOS universal（x86_64 + arm64）FD2.app zip（Rust 版，osxcross SDK 15.5 交叉編譯，只做靜態檢查）。
# 輸出：remake-rs/packaging/dist/<版本>/build/macos-universal/{patch,smoke}、組包目錄在 .../stage/macos-universal/。
# 對照 Go 版 remake/packaging/build-local-release.sh 的 macOS 段；映像見 tools/docker/fd2-rust-osxcross.Dockerfile。
# Apple SDK 只在本機映像內使用，不隨交付物散布；未簽署、未公證。
set -euo pipefail
source "$(dirname "$0")/lib.sh"
fd2_prepare
fd2_clean_platform macos-universal
echo "== macOS universal（$version）"
fd2_run "$image_osxcross" inner-macos.sh
fd2_check_owner
echo "完成：$out_root/build/macos-universal/patch"

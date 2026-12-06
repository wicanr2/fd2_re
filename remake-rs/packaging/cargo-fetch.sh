#!/bin/bash
# cargo-fetch.sh — 把 Cargo.lock 鎖定的 crate 下載到建置根目錄的 cargo/（CARGO_HOME），讓之後的建置容器關閉網路。
# 這是 Rust 打包流程裡唯一需要網路的步驟；CI（.github/workflows/build-linux.yml、build-wasm.yml）與本機冷啟動都用它。
# 不指定 --target，四個目標（Linux、Windows、macOS、wasm32）要的 crate 一次抓齊。
# 環境變數同 lib.sh：FD2_RUST_BUILD。映像 fd2-rust:1.99.1-r3（tools/docker/fd2-rust.Dockerfile）。
set -euo pipefail
source "$(dirname "$0")/lib.sh"
mkdir -p "$build_root/cargo"
timeout 1800s docker run --rm --network bridge --memory 4g --cpus 2 --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  --mount "type=bind,source=$root/remake-rs,target=/src,readonly" \
  --mount "type=bind,source=$build_root/cargo,target=/build/cargo" \
  -e HOME=/tmp/fd2-home -e CARGO_HOME=/build/cargo -w /src fd2-rust:1.99.1-r3 \
  cargo fetch --locked
du -sh "$build_root/cargo"

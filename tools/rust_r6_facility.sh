#!/bin/bash
# HD 設施場景（#330 第一片）：正式 HD 圖包的清冊載入、雜湊、成對檢查。HD 圖包唯讀掛載。
# Go 版 `TestModernHDFacilitySceneCatalogPublication` 以同一份清冊、同一個圖包驗證 8 個場景與 4 組成功頭像；
# Rust 版在 `modern_hd_facility_scene_test.rs` 的 `real_facility_art_loads_and_matches_catalog`。
# 用法：bash tools/rust_r6_facility.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
hd="${FD2_MODERN_THEME_PACK:-$root/../fd2-assets-private/packs/fd2-modern-handpainted-a}"
build="${FD2_RUST_BUILD:-$root/work/rust-build}"
target="${FD2_RUST_TARGET:-target}"
for dir in "$hd" "$build/cargo" "$root/remake-rs"; do
  test -d "$dir" || { echo "找不到 $dir" >&2; exit 2; }
done
test -f "$root/remake/assets/themes/modern/catalog.json"
test -f "$root/LICENSE"
mkdir -p "$build/$target"
hd="$(cd "$hd" && pwd -P)"
timeout 900s docker run --rm --network none --memory 6g --cpus 4 --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  --mount "type=bind,source=$hd,target=/hd,readonly" \
  --mount "type=bind,source=$root/remake/assets/themes/modern,target=/catalog,readonly" \
  --mount "type=bind,source=$root/remake-rs,target=/src,readonly" \
  --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly" \
  --mount "type=bind,source=$build/cargo,target=/build/cargo" \
  --mount "type=bind,source=$build/$target,target=/build/target-x" \
  -e FD2_TEST_OPENING_CATALOG=/catalog/catalog.json -e FD2_TEST_OPENING_PACK=/hd \
  -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-x -e HOME=/tmp/h -w /src \
  fd2-rust:1.99.1-r3 bash -euo pipefail -c '
    cargo test --offline --locked -p fd2-game --lib -- --ignored --nocapture real_facility_art_loads_and_matches_catalog
  '

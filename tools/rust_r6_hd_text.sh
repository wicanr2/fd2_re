#!/bin/bash
# HD 文字層（#330 第四片）：需要襯線字型的測試。
# Go 的 `loadFontSized` 在 NotoSerifCJK-SemiBold／Black 都在時，把四個語系的區域字型整組換成襯線（連同 Black 的 `hdHeavy`）；
# 測試映像只掛無襯線（Go 黃金用的 NotoSansCJK-Regular），所以這個測試另外把主機的兩個襯線字型唯讀掛到 Go 的搜尋路徑，
# 先核對 SHA-256，缺檔或不符即失敗。
# 用法：bash tools/rust_r6_hd_text.sh
#   FD2_RUST_BUILD、FD2_RUST_TARGET 與 tools/rust_game_test.sh 相同
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
source "$root/tools/rust_ttf_font.sh"
build="${FD2_RUST_BUILD:-$root/work/rust-build}"
target="${FD2_RUST_TARGET:-target}"
declare -A serif_sha=(
  [SemiBold]=b313b12c4ca6bffd67fced7ace2050bc70c9d6768327157636f8cef7d5aa2c8d
  [Black]=f9ea56d72ca0f7fb6cbb550eb40b1002686f10fb9173bbca80210caa12e7b861
)
serif_mounts=()
for weight in SemiBold Black; do
  path="/usr/share/fonts/opentype/noto/NotoSerifCJK-$weight.ttc"
  test -f "$path" || { echo "缺少襯線字型 $path" >&2; exit 2; }
  test "$(sha256sum "$path" | cut -c1-64)" = "${serif_sha[$weight]}" \
    || { echo "$path 的 SHA-256 不是 ${serif_sha[$weight]}" >&2; exit 2; }
  serif_mounts+=(--mount "type=bind,source=$path,target=$path,readonly")
done
for dir in "$build/cargo" "$root/remake-rs"; do
  test -d "$dir" || { echo "找不到 $dir" >&2; exit 2; }
done
test -f "$root/LICENSE"
mkdir -p "$build/$target"
timeout 1500s docker run --rm --network none --memory 6g --cpus 4 --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  "${ttf_mounts[@]}" "${serif_mounts[@]}" \
  --mount "type=bind,source=$root/remake-rs,target=/src,readonly" \
  --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly" \
  --mount "type=bind,source=$build/cargo,target=/build/cargo" \
  --mount "type=bind,source=$build/$target,target=/build/target-x" \
  -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-x -e HOME=/tmp/h -w /src \
  fd2-rust:1.99.1-r3 bash -euo pipefail -c '
    cargo test --offline --locked -p fd2-game --lib -- --ignored --nocapture --test-threads=1 real_serif_
  '

#!/bin/bash
# R7 網頁版（docs/goal/119）：在 Docker 內把 fd2-app 建成 wasm32-unknown-unknown，並打包網頁需要的全部檔案。
#
# 產物（寫進輸出目錄，不進版控）：
#   index.html   載入頁：先選本機 hd.pak，再抓 assets.pak、設全域 fd2Pak、載入 wasm。完整測試包見 tools/build_local_web.sh。
#   fd2.js       wasm-bindgen（--target web）產生的載入膠水
#   fd2_bg.wasm  遊戲本體（Rust release，bin `fd2`）
#   assets.pak   資產包（tools/build_asset_pak.py 的 FD2PAK01 格式，--with-music）：
#                  assets/…  remake/assets（FD2_REMAKE_ASSETS）
#                  pack/…    分離素材包（FD2_ASSET_PACK）
#                  assets/fonts/cjk.ttc  TTF 字型（Go 黃金用的 NotoSansCJK-Regular.ttc，SHA-256 見 tools/rust_ttf_font.sh）
#   BUILD.json   建置收據（映像、各檔 SHA-256 與大小、wasm-bindgen 版本）
#
# 用法：tools/build_rust_wasm.sh [輸出目錄]（預設 work/rust-web；只保留最後一份產物，輸出目錄既有內容會被換掉）
# 環境變數：FD2_RUST_WEB_IMAGE（預設 fd2-rust-web:1.99.1-r1，由 tools/docker/fd2-rust-web.Dockerfile 建）、
#   FD2_RUST_BUILD／FD2_RUST_TARGET（建置目錄，預設 work/rust-build／target）、FD2_ASSET_PACK、FD2_REMAKE_ASSETS、
#   FD2_TTF_FONT、FD2_WEB_CPUS（預設 4）、FD2_WEB_KEEP_NAMES（設 1 保留 wasm 的 name 區段，瀏覽器的 panic 堆疊才看得到
#   函式名稱；預設拿掉，約占 wasm 的一半）。
#
# 邊界：容器一律 --rm、--network none、帶目前使用者 UID/GID；原始輸入唯讀掛載。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
source "$root/tools/rust_ttf_font.sh"
image="${FD2_RUST_WEB_IMAGE:-fd2-rust-web:1.99.1-r1}"
build="${FD2_RUST_BUILD:-$root/work/rust-build}"
target="${FD2_RUST_TARGET:-target}"
packsrc="${FD2_ASSET_PACK:-$root/remake/generated-assets/fd2-original-b97caf22}"
assets="${FD2_REMAKE_ASSETS:-$root/remake/assets}"
cpus="${FD2_WEB_CPUS:-4}"
if [[ "${FD2_WEB_KEEP_NAMES:-}" == 1 ]]; then name_section=kept; bindgen_names=""; else name_section=removed; bindgen_names=--remove-name-section; fi
out="${1:-$root/work/rust-web}"
for d in "$packsrc" "$assets" "$build/cargo" "$root/remake-rs" "$root/tools/rust_web"; do
  test -d "$d" || { echo "找不到 $d" >&2; exit 2; }
done
test -f "$root/LICENSE"
docker image inspect "$image" >/dev/null 2>&1 \
  || { echo "沒有映像 $image；先用 tools/docker/fd2-rust-web.Dockerfile 建（需要網路）" >&2; exit 2; }
mkdir -p "$build/$target"
[[ "$out" == "$root"/work/* && "$out" != *'/../'* ]] || { echo "輸出目錄必須在 work/ 底下：$out" >&2; exit 2; }

# 版本核對：命令列工具要等於 Cargo.lock 的 wasm-bindgen。
lock_ver="$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/[^0-9.]/,"",$0); print; exit}' "$root/remake-rs/Cargo.lock")"
echo "Cargo.lock 的 wasm-bindgen：$lock_ver"

common=(--rm --network none --pids-limit 1024 --log-opt max-size=10m --log-opt max-file=3
  --user "$(id -u):$(id -g)" -e HOME=/tmp/h -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/t)
rm -rf "$out"
mkdir -p "$out"
stage="$out/.stage"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/fonts"
cp "$ttf_font" "$stage/fonts/cjk.ttc"

echo "== 建置 fd2-app（wasm32 release）"
timeout 7200s docker run "${common[@]}" --memory 8g --cpus "$cpus" \
  --mount "type=bind,source=$root/remake-rs,target=/src" \
  --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly" \
  --mount "type=bind,source=$build/cargo,target=/build/cargo" \
  --mount "type=bind,source=$build/$target,target=/build/t" -w /src "$image" \
  cargo build --offline --locked --release --target wasm32-unknown-unknown -p fd2-app --bin fd2
wasm="$build/$target/wasm32-unknown-unknown/release/fd2.wasm"
test -s "$wasm" || { echo "沒有建出 $wasm" >&2; exit 3; }

echo "== wasm-bindgen（--target web）"
timeout 1800s docker run "${common[@]}" --memory 4g --cpus "$cpus" \
  --mount "type=bind,source=$build/$target/wasm32-unknown-unknown/release,target=/in,readonly" \
  --mount "type=bind,source=$out,target=/out" -w /out "$image" \
  bash -euo pipefail -c '
    got="$(wasm-bindgen --version | cut -d" " -f2)"
    test "$got" = "'"$lock_ver"'" || { echo "wasm-bindgen 命令列 $got 不等於 Cargo.lock 的 '"$lock_ver"'" >&2; exit 4; }
    wasm-bindgen --target web --no-typescript '"$bindgen_names"' --out-dir /out --out-name fd2 /in/fd2.wasm'

echo "== 資產包"
timeout 1800s docker run "${common[@]}" --memory 4g --cpus 1 \
  --mount "type=bind,source=$root/tools,target=/tools,readonly" \
  --mount "type=bind,source=$assets,target=/assets,readonly" \
  --mount "type=bind,source=$packsrc,target=/packsrc,readonly" \
  --mount "type=bind,source=$stage,target=/stage,readonly" \
  --mount "type=bind,source=$out,target=/out" -w /out "$image" \
  python3 -I /tools/build_asset_pak.py --with-music /out/assets.pak assets=/assets assets/fonts=/stage/fonts pack=/packsrc

cp "$root/tools/rust_web/index.html" "$out/index.html"

# 收據：產物存在且非空才算成功（容器結束碼不足以證明檔案寫出來）。
for name in index.html fd2.js fd2_bg.wasm assets.pak; do
  [ -s "$out/$name" ] || { echo "缺少產物：$out/$name" >&2; exit 3; }
done
{
  echo '{'
  echo "  \"image\": \"$image\","
  echo "  \"wasm_bindgen\": \"$lock_ver\","
  echo "  \"name_section\": \"$name_section\","
  echo "  \"ttf_sha256\": \"$ttf_font_sha\","
  echo '  "files": {'
  first=1
  for name in index.html fd2.js fd2_bg.wasm assets.pak; do
    [ "$first" = 1 ] || echo ','
    first=0
    printf '    "%s": {"bytes": %s, "sha256": "%s"}' "$name" "$(stat -c %s "$out/$name")" "$(sha256sum "$out/$name" | cut -c1-64)"
  done
  echo
  echo '  }'
  echo '}'
} > "$out/BUILD.json"
rm -rf "$stage"
echo "已產出 $out："
ls -l "$out" | tail -n +2 | awk '{printf "  %-16s %s\n", $9, $5}'

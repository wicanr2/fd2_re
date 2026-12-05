#!/bin/bash
# 截圖模式（FD2_SHOT_*）的 Rust 與 Go 同環境逐像素比對：同一組環境變數、同一份原版素材，分別跑 Rust `fd2` 與凍結的
# Go `cmd/fd2`，各自在 Xvfb 內存下 FD2_SHOT 畫面與 FD2_SHOT_STATE 旁車，再逐像素比對。不掛 HD 主題包，
# `FD2_THEME=faithful`、`FD2_INTERFACE_MODE=original`，兩邊都是原版介面。
# 用法：FD2_RUST_TARGET=target-x bash tools/rust_shot_compare.sh work/<新收據目錄> [案例名稱…]
# 沒有指定案例時跑全部（見下方 CASES）。輸出目錄必須在 work/ 底下且尚未存在。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
out="$root/${1:?需要工作區相對輸出路徑}"
shift || true
build="${FD2_RUST_BUILD:-$root/work/rust-build}/${FD2_RUST_TARGET:-target}"
cargo_home="${FD2_RUST_BUILD:-$root/work/rust-build}/cargo"
orig="${FD2_ASSET_PACK:-$root/remake/generated-assets/fd2-original-b97caf22}"
# 在工作樹副本執行時，產生過的 remake/assets（map.json 等）不在副本裡，可由環境變數指向主工作區的。
assets="${FD2_REMAKE_ASSETS:-$root/remake/assets}"
ttf="${FD2_TTF_FONT:-/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc}"
gocache_seed="${FD2_GOCACHE:-$root/work/gocache-r5i}"
for dir in "$orig" "$assets" "$cargo_home" "$gocache_seed" "$root/remake" "$root/remake-rs" "$root/work"; do
  test -d "$dir" || { echo "找不到 $dir" >&2; exit 2; }
done
test -f "$ttf" && test -f "$root/LICENSE"
mkdir -p "$build"
[[ "$out" == "$root"/work/* && "$out" != *'/../'* && ! -e "$out" ]] || { echo "輸出目錄必須在 work/ 底下且尚未存在：$out" >&2; exit 2; }
mkdir -p "$out/bin"
prefix="fd2-shotcmp-$$"

# 案例：名稱 → 該案例額外的環境變數（空白分隔）。兩邊共用。
BINDING=assets/cutscenes/bindings/ch00_pre.json
declare -A CASES
CASES[title_menu]="FD2_TITLE=1 FD2_SHOT_TITLE_MENU=1 FD2_SHOT_FRAME=2 FD2_NATIVE_SAVE="
CASES[title_loadslots]="FD2_TITLE=1 FD2_SHOT_TITLE_MENU=1 FD2_SHOT_LOAD_STATE=2 FD2_SHOT_FRAME=2 FD2_NATIVE_SAVE="
CASES[town]="FD2_TITLE=0 FD2_CAMP_NODE=town_ch02 FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_TOWN_STATE=1,2 FD2_SHOT_FRAME=3"
CASES[church]="FD2_TITLE=0 FD2_CAMP_NODE=church_ch02 FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_CHURCH_STATE=1,2,1000 FD2_SHOT_FRAME=3"
CASES[shop_menu]="FD2_TITLE=0 FD2_CAMP_NODE=shop_ch02_weapon FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_SHOP_STATE=2,1,500 FD2_SHOT_FRAME=3"
CASES[shop_purchase]="FD2_TITLE=0 FD2_CAMP_NODE=shop_ch02_weapon FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_SHOP_PURCHASE_STATE=1,0,500 FD2_SHOT_FRAME=3"
CASES[shop_equip_panel]="FD2_TITLE=0 FD2_CAMP_NODE=shop_ch02_weapon FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_SHOP_EQUIP_STATE=panel,0,0,0,1234 FD2_SHOT_FRAME=3"
CASES[shop_transfer_success]="FD2_TITLE=0 FD2_CAMP_NODE=shop_ch02_weapon FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_SHOP_TRANSFER_SUCCESS_STATE=success_intro,0,0,1,0,0,0,37 FD2_SHOT_FRAME=3"
CASES[shop_sell_roster]="FD2_TITLE=0 FD2_CAMP_NODE=shop_ch02_weapon FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_SHOP_SELL_STATE=roster,0,0,0,0,300 FD2_SHOT_FRAME=3"
# 失敗即關閉案例（名稱 reject_ 開頭）：兩邊都不得存圖，都要以非零碼結束。城鎮狀態越界、教會狀態放在城鎮節點。
CASES[reject_town_state]="FD2_TITLE=0 FD2_CAMP_NODE=town_ch02 FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_TOWN_STATE=9,9 FD2_SHOT_FRAME=3"
CASES[reject_church_on_town]="FD2_TITLE=0 FD2_CAMP_NODE=town_ch02 FD2_SHOT_PARTY_BINDING=$BINDING FD2_SHOT_CHURCH_STATE=1,2,1000 FD2_SHOT_FRAME=3"
CASES[battle_fast_forward]="FD2_TITLE=0 FD2_SHOT_FAST_FORWARD=1 FD2_SHOT_AI=1 FD2_SHOT_FRAME=90"
CASES[battle_ring]="FD2_TITLE=0 FD2_SHOT_FAST_FORWARD=1 FD2_SHOT_AI=1 FD2_SHOT_FRAME=90 ${FD2_SHOT_BATTLE_RING_ENV:-FD2_SHOT_CUR=8,17 FD2_SHOT_RING=1}"
if [ "$#" -gt 0 ]; then names=("$@"); else names=("${!CASES[@]}"); IFS=$'\n' names=($(sort <<<"${names[*]}")); unset IFS; fi
for name in "${names[@]}"; do [[ -n "${CASES[$name]:-}" ]] || { echo "沒有這個案例：$name" >&2; exit 2; }; done

common=(--rm --init --network none --pids-limit 512 --memory 6g --cpus 4 --user "$(id -u):$(id -g)"
  --log-opt max-size=10m --log-opt max-file=3)
stop_all() { for n in $(docker ps --format '{{.Names}}' | grep "^$prefix-" || true); do docker stop -t 3 "$n" >/dev/null 2>&1 || true; done; }
trap stop_all EXIT

{
  echo "head $(git -C "$root" rev-parse HEAD)"
  echo "dirty_remake_rs $(git -C "$root" status --porcelain -- remake-rs | wc -l)"
  echo "dirty_remake $(git -C "$root" status --porcelain -- remake | wc -l)"
  echo "cases ${names[*]}"
} >"$out/binary.txt"

echo "== 建置 Rust fd2（release，$(basename "$build")）"
timeout 3600s docker run "${common[@]}" --name "$prefix-build-rust" \
  -e HOME=/tmp/h -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-x \
  --mount "type=bind,source=$root/remake-rs,target=/src,readonly" \
  --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly" \
  --mount "type=bind,source=$cargo_home,target=/build/cargo" \
  --mount "type=bind,source=$build,target=/build/target-x" -w /src fd2-rust:1.99.1-r3 \
  cargo build --offline --locked --release -p fd2-app --bins
test -f "$build/release/fd2"
echo "rust_fd2_sha256 $(sha256sum "$build/release/fd2" | cut -d' ' -f1)" >>"$out/binary.txt"

echo "== 建置 Go cmd/fd2（凍結版，唯讀掛載 remake/）"
cp -a "$gocache_seed" "$out/gocache"
timeout 1800s docker run "${common[@]}" --name "$prefix-build-go" \
  -e HOME=/tmp -e GOCACHE=/out/gocache -e GOFLAGS=-buildvcs=false \
  --mount "type=bind,source=$root/remake,target=/src,readonly" \
  --mount "type=bind,source=$out,target=/out" -w /src fd2-go-test-local:latest \
  go build -o /out/bin/go-fd2 ./cmd/fd2
test -f "$out/bin/go-fd2"
echo "go_fd2_sha256 $(sha256sum "$out/bin/go-fd2" | cut -d' ' -f1)" >>"$out/binary.txt"
rm -rf "$out/gocache"

# 兩邊共用的環境。FD2_ASSET_PACK 在容器內是 /tmp/pack：原版分離素材包加 locales 符號連結。
# FD2_SHOT_DETERMINISTIC=1：截圖證據取固定 60 Hz 虛擬時鐘，否則地圖動畫（單位與樹的相位）隨牆鐘而不同。
common_env=(-e FD2_CAMPAIGN=canonical -e FD2_REQUIRE_ORIGINAL=1 -e FD2_MUTE=1 -e FD2_SEED=4
  -e FD2_THEME=faithful -e FD2_INTERFACE_MODE=original -e FD2_SHOT_DETERMINISTIC=1 -e LIBGL_ALWAYS_SOFTWARE=1 -e LP_NUM_THREADS=2)
common_mounts=(--mount "type=bind,source=$assets,target=/assets,readonly"
  --mount "type=bind,source=$orig,target=/original,readonly"
  --mount "type=bind,source=$ttf,target=/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc,readonly"
  --mount "type=bind,source=$out,target=/out")
prelude='
  export XDG_DATA_HOME="/out/$CASE/xdg-$IMPL" XDG_CACHE_HOME=/tmp/fd2-cache FD2_ASSET_PACK=/tmp/pack
  mkdir -p "$XDG_DATA_HOME" "$FD2_ASSET_PACK"
  for path in /original/*; do ln -s "$path" "$FD2_ASSET_PACK/"; done
  ln -s /assets/locales "$FD2_ASSET_PACK/locales"
'

for case in "${names[@]}"; do
  mkdir -p "$out/$case"
  envs=(); for kv in ${CASES[$case]}; do envs+=(-e "$kv"); done
  echo "== $case：${CASES[$case]}"
  # Rust：Xvfb 加 /bins/fd2。軟體繪製的幀很慢，上限 900 秒。
  timeout 1000s docker run "${common[@]}" --name "$prefix-rust-$case" \
    --mount "type=bind,source=$build/release,target=/bins,readonly" "${common_mounts[@]}" \
    "${common_env[@]}" "${envs[@]}" -e DISPLAY=:96 -e WGPU_BACKEND=vulkan -e RUST_LOG=warn \
    -e "CASE=$case" -e IMPL=rust -e "FD2_SHOT=/out/$case/rust.png" -e "FD2_SHOT_STATE=/out/$case/rust.json" \
    -w / fd2-rust:1.99.1-r3 bash -uc "$prelude"'
      rm -f /tmp/.X11-unix/X96
      Xvfb :96 -screen 0 1280x800x24 -nolisten tcp -ac -noreset >"/out/$CASE/rust-xvfb.log" 2>&1 &
      xvfb=$!
      trap "kill $xvfb 2>/dev/null || true" EXIT
      for _ in $(seq 1 100); do test ! -S /tmp/.X11-unix/X96 || break; sleep 0.1; done
      test -S /tmp/.X11-unix/X96
      code=0
      timeout 900s /bins/fd2 >"/out/$CASE/rust.log" 2>&1 || code=$?
      echo "$code" >"/out/$CASE/rust.exit"
    ' || echo "Rust 容器非零結束：$case" >&2
  # Go：with-xvfb 擁有 Xvfb。
  timeout 600s docker run "${common[@]}" --name "$prefix-go-$case" \
    --mount "type=bind,source=$out/bin,target=/bins,readonly" "${common_mounts[@]}" \
    "${common_env[@]}" "${envs[@]}" \
    -e "CASE=$case" -e IMPL=go -e "FD2_SHOT=/out/$case/go.png" -e "FD2_SHOT_STATE=/out/$case/go.json" \
    -w / fd2-go-test-local:latest with-xvfb bash -uc "$prelude"'
      code=0
      timeout 500s /bins/go-fd2 >"/out/$CASE/go.log" 2>&1 || code=$?
      echo "$code" >"/out/$CASE/go.exit"
    ' || echo "Go 容器非零結束：$case" >&2
done

echo "== 比對"
status=0
timeout 600s docker run "${common[@]}" --name "$prefix-compare" \
  --mount "type=bind,source=$root/tools,target=/tools,readonly" --mount "type=bind,source=$out,target=/out" \
  -w /out fd2-rust:1.99.1-r3 python3 -I /tools/rust_shot_compare.py /out "${names[@]}" | tee "$out/compare.log" || status=$?
for case in "${names[@]}"; do
  printf '%s rust_exit=%s go_exit=%s\n' "$case" "$(cat "$out/$case/rust.exit" 2>/dev/null || echo ?)" "$(cat "$out/$case/go.exit" 2>/dev/null || echo ?)"
done | tee "$out/exit-codes.txt"
exit "$status"

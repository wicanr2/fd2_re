#!/bin/bash
# 以 Rust 版離線錄影程式錄推廣片的一段遊戲畫面（2026-12-09，v.2.0.0 推廣片重錄）。
# 用法：bash tools/record_fd2_rust_promo.sh <場景> work/<新輸出目錄> [存檔 fd2_save.json]
# 錄影程式 fd2_record 先以 fd2-rust 映像建置（FD2_RECORDER 指定執行檔所在目錄，預設 work/rust-build/target-promo/release）。
# 驅動與 ffmpeg 在 fd2-promo-local 內執行；原版包、HD 包與 remake/assets 唯讀掛載，只寫輸出目錄。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
# 在工作樹副本執行時，產生過的 remake/assets 與素材包在主工作區；與 rust_r6_theme_window.sh 一樣可由環境變數指定。
main="${FD2_MAIN_ROOT:-$root}"
scene="${1:?需要場景名稱}"
out="$main/${2:?需要 work/ 下的新輸出路徑}"
save="${3:-}"
bins="${FD2_RECORDER:-$main/work/rust-build/target-promo/release}"
orig="${FD2_ASSET_PACK:-$main/remake/generated-assets/fd2-original-b97caf22}"
hd="${FD2_MODERN_THEME_PACK:-$main/../fd2-assets-private/packs/fd2-modern-handpainted-a}"
assets="${FD2_REMAKE_ASSETS:-$main/remake/assets}"
test -f "$bins/fd2_record" && test -d "$orig" && test -d "$hd" && test -d "$assets/locales"
[[ "$out" == "$main"/work/* && "$out" != *'/../'* && ! -e "$out" ]]
hd="$(cd "$hd" && pwd -P)"
mkdir -p "$(dirname "$out")"
save_mount=()
save_arg=()
if [[ -n "$save" ]]; then
  test -f "$save"
  save="$(cd "$(dirname "$save")" && pwd -P)/$(basename "$save")"
  save_mount=(--mount "type=bind,source=$(dirname "$save"),target=/save,readonly")
  save_arg=(--load-save "/save/$(basename "$save")")
fi
name="fd2-rust-promo-rec-$$"
parent="$(dirname "$out")"
relative="$(basename "$out")"
timeout "${FD2_PROMO_TIMEOUT:-14400}s" docker run --rm --init --name "$name" --network none \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  --memory 8g --cpus "${FD2_PROMO_CPUS:-4}" --pids-limit 512 \
  --mount "type=bind,source=$bins,target=/bins,readonly" \
  --mount "type=bind,source=$assets,target=/assets,readonly" \
  --mount "type=bind,source=$orig,target=/original,readonly" \
  --mount "type=bind,source=$hd,target=/hd,readonly" \
  --mount "type=bind,source=$root/tools,target=/tools,readonly" \
  --mount "type=bind,source=$parent,target=/work" \
  "${save_mount[@]}" \
  -e "SCENE=$scene" -e "OUT=/work/$relative" -w / fd2-promo-local:latest bash -euc '
    export HOME=/tmp/h
    mkdir -p "$HOME" /tmp/pack
    for path in /original/*; do ln -s "$path" /tmp/pack/; done
    ln -s /assets/locales /tmp/pack/locales
    exec python3 -I /tools/fd2_rust_promo_recorder.py "$SCENE" --recorder /bins/fd2_record --out "$OUT" \
      --xdg "$OUT-xdg" --asset-pack /tmp/pack --modern-pack /hd "$@"
  ' bash "${save_arg[@]}"

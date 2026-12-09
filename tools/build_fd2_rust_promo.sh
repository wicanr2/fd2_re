#!/bin/bash
# Rust 版推廣片產線（2026-12-09，v.2.0.0）：錄影（record_fd2_rust_promo.sh）之後的剪輯、混音與驗證。
#
# 用法：FD2_MAIN_ROOT=<主儲存庫> bash tools/build_fd2_rust_promo.sh <版號> <錄影上層目錄> <錄影後綴> <新剪輯目錄名>
#   例：bash tools/build_fd2_rust_promo.sh v.2.0.0-20261209 work/promo-rust-v2-20261209 -r3 edit-r1
#
# 步驟（每步一個 --rm、無網路的容器）：
#   1. fd2-promo-local：靜態擷取 PPM 轉 PNG（ImageMagick）。
#   2. fd2-assets-local：plan_fd2_rust_promo.py 以 v.1.1.10 剪輯表為分鏡產新剪輯表。
#   3. fd2-assets-local：build_fd2_hd1_promo.py --prepare-only 疊字幕（Pillow，Noto CJK TTC 索引 3）。
#   4. fd2-promo-local：build_fd2_hd1_promo.py --encode-only --video-only 剪純畫面。
#   5. fd2-promo-local：build_fd2_rust_promo_audio.py 混音，輸出到 dist-all/<版號>/promo。
#   6. fd2-promo-local：validate_fd2_hd1_promo.py 技術驗證。
# 主儲存庫唯讀掛在 /src，只有錄影上層目錄與 dist-all/<版號> 可寫。
set -euo pipefail

VER=${1:?版號}
REC=${2:?錄影上層目錄（相對主儲存庫）}
SUFFIX=${3:?錄影後綴}
RUN=${4:?新剪輯目錄名}
MAIN=$(cd "${FD2_MAIN_ROOT:?請設 FD2_MAIN_ROOT}" && pwd)
HERE=$(cd "$(dirname "$0")/.." && pwd)
FONTS=${FD2_PROMO_FONTS:-$MAIN/work/full-local-inputs-$VER}
TEMPLATE=/src/work/hd1-promo-gold-buttons-20261112-r99/promo-video-base-r1/EDIT-MANIFEST.json
VOICE_PLAN=/src/work/hd1-promo-refresh-20261111-r96/pace-review-r2/VOICE-PLAN.json
VOICE_DIR=/src/work/yuni-tw-tts-20261111-r94/mix-final-r2
VOICE_RECORD=/src/docs/data/fd2-workspace-cleanup-20261205.json
VOICE_PREFIX=work/hd1-promo-refresh-20261111-r96/pace-review-r2/voice-mix-reuse/
MUSIC=/src/remake/assets/music_fm/FDMUS_018.ogg

test -d "$MAIN/$REC" && test -f "$FONTS/cjk.ttc" && test -d "$HERE/tools"
test ! -e "$MAIN/$REC/$RUN" || { echo "剪輯目錄已存在：$REC/$RUN" >&2; exit 2; }
test ! -e "$MAIN/dist-all/$VER/promo" || { echo "已有 dist-all/$VER/promo，不覆寫" >&2; exit 2; }
mkdir -p "$MAIN/$REC/$RUN" "$MAIN/dist-all/$VER"

run() {
  local image=$1; shift
  timeout "${FD2_PROMO_STEP_TIMEOUT:-3600}" docker run --rm --init --network none \
    --log-opt max-size=10m --log-opt max-file=3 \
    --user "$(id -u):$(id -g)" --memory 6g --cpus "${FD2_PROMO_CPUS:-3}" --pids-limit 256 \
    -e HOME=/tmp/h \
    -v "$MAIN:/src:ro" -v "$MAIN/$REC:/src/$REC" -v "$HERE/tools:/tools:ro" \
    -v "$FONTS:/fonts:ro" -v "$MAIN/dist-all/$VER:/dist/$VER" \
    -w /src --entrypoint "$1" "$image" "${@:2}"
}

echo "== 1 靜態擷取轉 PNG"
run fd2-promo-local sh -c '
  for f in /src/'"$REC"'/*'"$SUFFIX"'/stills/*.ppm; do
    test -e "$f" || continue
    png=${f%.ppm}.png
    test -e "$png" || convert "$f" -define png:exclude-chunks=date,time "$png"
  done'

echo "== 2 剪輯表"
run fd2-assets-local:20261209 python3 -I /tools/plan_fd2_rust_promo.py --template "$TEMPLATE" \
  --recordings "/src/$REC" --suffix="$SUFFIX" --repo /src --version "$VER" --out "/src/$REC/$RUN/plan.json"

echo "== 3 字幕疊圖"
run fd2-assets-local:20261209 python3 -I /tools/build_fd2_hd1_promo.py --plan "/src/$REC/$RUN/plan.json" \
  --work "/src/$REC/$RUN/overlays" --out "/src/$REC/$RUN/video-base" --font /fonts/cjk.ttc --prepare-only

echo "== 4 純畫面剪輯"
run fd2-promo-local python3 -I /tools/build_fd2_hd1_promo.py --plan "/src/$REC/$RUN/plan.json" \
  --work "/src/$REC/$RUN/overlays" --out "/src/$REC/$RUN/video-base" --encode-only --video-only

echo "== 5 混音"
run fd2-promo-local python3 -I /tools/build_fd2_rust_promo_audio.py --base "/src/$REC/$RUN/video-base" \
  --plan "/src/$REC/$RUN/plan.json" --music "$MUSIC" --voice-plan "$VOICE_PLAN" --voice-dir "$VOICE_DIR" \
  --voice-record "$VOICE_RECORD" --voice-record-prefix "$VOICE_PREFIX" \
  --work "/src/$REC/$RUN/audio" --out "/dist/$VER/promo"

echo "== 6 技術驗證"
run fd2-promo-local python3 -I /tools/validate_fd2_hd1_promo.py "/dist/$VER/promo" \
  --caption-bounds "/src/$REC/$RUN/overlays/caption-bounds.json"
echo "== 完成：dist-all/$VER/promo"

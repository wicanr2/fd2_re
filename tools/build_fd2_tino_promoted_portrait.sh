#!/usr/bin/env bash
# 重跑轉職後鐵諾（說話者 34）HD 頭像候選母稿（#320）。
# 用法：tools/build_fd2_tino_promoted_portrait.sh <輸出目錄>
# 輸出 candidate-a-master.png、candidate-b-master.png、compare.png、receipt.json；
# 參考素材唯讀掛載，容器不連網。
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?需要輸出目錄}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
orig="$root/remake/generated-assets/fd2-original-b97caf22/portraits"
proto="$root/remake/generated-assets/modern-theme-prototypes"
for d in "$orig" "$proto"; do
  test -d "$d" || { echo "缺少目錄：$d" >&2; exit 1; }
done
test -f "$orig/DATO_034_m0.png" && test -f "$orig/DATO_002_m0.png"
test -f "$proto/party-002-portrait-style-a-v2-master.png"
exec timeout 900 docker run --rm --network none --memory 2g --cpus 2 --pids-limit 128 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  -v "$orig":/orig:ro -v "$proto":/proto:ro -v "$out":/out \
  -v "$root/tools/build_fd2_tino_promoted_portrait.py":/prog/build.py:ro \
  --entrypoint python3 fd2-assets-local:20261209 -I /prog/build.py

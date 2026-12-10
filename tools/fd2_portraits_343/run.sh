#!/usr/bin/env bash
# 重跑 #343 補齊的 31 張戰場單位 HD 對白頭像母稿，收成登錄用的 <輸出目錄>/sources/。
# 用法：tools/fd2_portraits_343/run.sh <輸出目錄> [批次...]
#   批次：a b c。省略時全跑，最後依 manifest.json 組裝並核對雜湊；指定批次時只產生那幾批，不組裝。
#   各批輸出在 <輸出目錄>/<批次>/。
#   FD2_PRIVATE_PACK：私人素材包 fd2-modern-handpainted-a 的路徑，
#   預設 <repo 上一層>/fd2-assets-private/packs/fd2-modern-handpainted-a。
# 各批腳本以 #320 的函式庫（tools/fd2_portraits_320/，掛在容器的 /tool）為基礎，本目錄掛在 /tool343。
# 組裝沿用 #320 的 assemble.py：本目錄改掛 /tool（讀本目錄的 manifest.json），#320 目錄掛 /tool320。
# 不能掛 /lib：映像的 /lib 是 usr/lib 的符號連結，掛上去 python3 起不來。
# 原版頭像與私人素材包唯讀掛載，容器不連網；全部輸出逐位元組可重現。
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
tool="$root/tools/fd2_portraits_343"
lib="$root/tools/fd2_portraits_320"
orig="$root/remake/generated-assets/fd2-original-b97caf22/portraits"
proto="${FD2_PRIVATE_PACK:-$(cd "$root/.." && pwd)/fd2-assets-private/packs/fd2-modern-handpainted-a}"
image=fd2-assets-local:20261209
out="${1:?需要輸出目錄}"
shift
assemble=0
batches=("$@")
if [ ${#batches[@]} -eq 0 ]; then
  batches=(a b c)
  assemble=1
fi
for d in "$orig" "$proto" "$tool" "$lib"; do
  test -d "$d" || { echo "缺少目錄：$d" >&2; exit 1; }
done
test -f "$orig/DATO_127_m0.png" || { echo "原版頭像不完整：$orig" >&2; exit 1; }
test -f "$proto/speaker-112-portrait-style-a-v1-master.png" || { echo "私人素材包不完整：$proto" >&2; exit 1; }
mkdir -p "$out"
out="$(cd "$out" && pwd)"

container() {
  timeout 3600 docker run --rm --network none --memory 2g --cpus 2 --pids-limit 128 \
    --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
    -v "$orig":/orig:ro -v "$proto":/proto:ro "$@"
}

for b in "${batches[@]}"; do
  case "$b" in
    a|b|c) ;;
    *) echo "未知批次：$b" >&2; exit 2 ;;
  esac
  mkdir -p "$out/$b"
  echo "批次 $b"
  container -v "$lib":/tool:ro -v "$tool":/tool343:ro -v "$out/$b":/out \
    --entrypoint python3 "$image" -I "/tool343/build_$b.py"
done

if [ "$assemble" = 1 ]; then
  container -v "$tool":/tool:ro -v "$lib":/tool320:ro -v "$out":/work \
    --entrypoint python3 "$image" -I /tool320/assemble.py
fi

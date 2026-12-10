#!/usr/bin/env bash
# 重跑 #320 補齊的 58 張 HD 對白頭像母稿，收成登錄用的 <輸出目錄>/sources/。
# 用法：tools/fd2_portraits_320/run.sh <輸出目錄> [批次...]
#   批次：pilot p1 p2 p3 n1 n2 n3 x76。省略時全跑，最後依 manifest.json 組裝並核對雜湊；
#   指定批次時只產生那幾批，不組裝。各批輸出在 <輸出目錄>/<批次>/。
#   FD2_PRIVATE_PACK：私人素材包 fd2-modern-handpainted-a 的路徑，
#   預設 <repo 上一層>/fd2-assets-private/packs/fd2-modern-handpainted-a。
# 本目錄掛在容器的 /tool。不能掛 /lib：映像的 /lib 是 usr/lib 的符號連結，掛上去 python3 起不來。
# 原版頭像與私人素材包唯讀掛載，容器不連網；全部輸出逐位元組可重現。
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
tool="$root/tools/fd2_portraits_320"
orig="$root/remake/generated-assets/fd2-original-b97caf22/portraits"
proto="${FD2_PRIVATE_PACK:-$(cd "$root/.." && pwd)/fd2-assets-private/packs/fd2-modern-handpainted-a}"
image=fd2-assets-local:20261209
out="${1:?需要輸出目錄}"
shift
assemble=0
batches=("$@")
if [ ${#batches[@]} -eq 0 ]; then
  batches=(pilot p1 p2 p3 n1 n2 n3 x76)
  assemble=1
fi
for d in "$orig" "$proto" "$tool"; do
  test -d "$d" || { echo "缺少目錄：$d" >&2; exit 1; }
done
test -f "$orig/DATO_076_m0.png" || { echo "原版頭像不完整：$orig" >&2; exit 1; }
test -f "$proto/party-000-portrait-style-a-v2-master.png" || { echo "私人素材包不完整：$proto" >&2; exit 1; }
mkdir -p "$out"
out="$(cd "$out" && pwd)"

container() {
  timeout 1800 docker run --rm --network none --memory 2g --cpus 2 --pids-limit 128 \
    --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
    -v "$orig":/orig:ro -v "$proto":/proto:ro -v "$tool":/tool:ro "$@"
}

for b in "${batches[@]}"; do
  case "$b" in
    pilot) script=/tool/pilot_build.py ;;
    p1|p2|p3|n1|n2|n3|x76) script="/tool/build_$b.py" ;;
    *) echo "未知批次：$b" >&2; exit 2 ;;
  esac
  mkdir -p "$out/$b"
  echo "批次 $b"
  container -v "$out/$b":/out --entrypoint python3 "$image" -I "$script"
done

if [ "$assemble" = 1 ]; then
  container -v "$out":/work --entrypoint python3 "$image" -I /tool/assemble.py
fi

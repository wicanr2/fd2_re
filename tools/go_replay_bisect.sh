#!/usr/bin/env bash
# Go 受控重播的二分判定（#344）。在指定工作樹目前檢出的提交上，跑 tools/chapter_parity.sh 單章
# （原版美術），以結束碼告訴 git bisect run 好壞。
#
# 用法（在工作樹內）：
#   git bisect start <壞> <好>
#   FD2_BISECT_WT=<工作樹> FD2_BISECT_CH=<章號> git bisect run bash <主工作區>/tools/go_replay_bisect.sh
# 也可以單獨執行，判定目前檢出的提交。
#
# 環境變數：
#   FD2_BISECT_WT     工作樹路徑（git worktree add --detach 建立；要先放好 remake/extracted 與被忽略的
#                     remake/assets 檔，作法見 docs/data/fd2-go-replay-bisect-344-20261211.json 的 method）
#   FD2_BISECT_CH     章號
#   FD2_BISECT_CPUS   重播容器的 --cpus（預設 4）
#   FD2_BISECT_PACK   指定原版分離素材包的私人庫提交；省略時依提交配對（見下）
#   FD2_PRIVATE_REPO  私人素材庫（預設 <主工作區上一層>/fd2-assets-private）
#
# 輸入：建構槽與原版輸出取自 docs/data/rust-parity-chapters.json，控制計畫取該原版輸出 runner.json 的
# control_plan，三者是同一次原版執行。舊提交的控制計畫與主工作區不同時，暫時換成主工作區那份
# （計畫只給 gate 判定用），跑完還原。
#
# 素材包配對：舊程式讀新版分離素材包會載入失敗（例：0b5916e3 改了教會介面中繼資料，舊版
# loadNativeClassUIAssets 回 metadata mismatch）。依公開庫提交配對私人庫當時的版本，以
# git archive 解到 <主工作區>/work/go-replay-bisect-packs/<版本>/，再硬連結進工作樹。
#
# 結束碼：0 好（行為與節點 gate 通過、重播沒有執行期錯誤）、1 壞、125 略過（建置失敗或沒有判定）。
# 每次判定追加一行到 <主工作區>/work/go-replay-bisect-chNN.tsv，輸出在 <工作樹>/work/go-replay-bisect/chNN/<提交>/。
set -u
main="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
wt=${FD2_BISECT_WT:?需要工作樹}
ch=${FD2_BISECT_CH:?需要章號}
private=${FD2_PRIVATE_REPO:-$(cd "$main/.." && pwd)/fd2-assets-private}
packs=$main/work/go-replay-bisect-packs
cd "$wt" || exit 128
sha=$(git rev-parse --short=8 HEAD)
if git merge-base --is-ancestor 90d6f3ed HEAD; then pv=4ed8eb72
elif git merge-base --is-ancestor 21c77ba9 HEAD; then pv=0b5916e3
else pv=e80b6d7f; fi
pv=${FD2_BISECT_PACK:-$pv}
if [ ! -d "$packs/$pv" ]; then
  test -d "$private/.git" || { echo "找不到私人素材庫：$private" >&2; exit 128; }
  tmp=$(mktemp -d -p "$main/work" go-replay-bisect-pack-XXXXXX)
  git -C "$private" archive "$pv" packs/fd2-original-b97caf22 | tar -x -C "$tmp" || exit 128
  mkdir -p "$packs" && mv "$tmp/packs/fd2-original-b97caf22" "$packs/$pv" && rm -rf "$tmp"
fi
mkdir -p remake/generated-assets
rm -rf remake/generated-assets/fd2-original-b97caf22
cp -al "$packs/$pv" remake/generated-assets/fd2-original-b97caf22 || exit 128
row=$(python3 -c '
import json,os,sys
main,ch=sys.argv[1],int(sys.argv[2])
t={c["chapter"]:c for c in json.load(open(os.path.join(main,"docs/data/rust-parity-chapters.json")))["chapters"]}
o=json.load(open(os.path.join(main,t[ch]["oracle"],"runner.json")))
print(os.path.dirname(t[ch]["slot"]), t[ch]["oracle"], o["control_plan"])
' "$main" "$ch") || exit 128
read -r slot oracle plan <<< "$row"
padded=$(printf %02d "$ch")
dir=work/go-replay-bisect/ch$padded/$sha
rm -rf "$dir"; mkdir -p "$dir"
log=$main/work/go-replay-bisect-ch$padded.tsv
planfix=
if ! cmp -s "$wt/$plan" "$main/$plan"; then
  mkdir -p "$(dirname "$wt/$plan")"; cp "$main/$plan" "$wt/$plan"; planfix=plan-from-main
fi
FD2_GO_TEST_CACHE=$main/work/gocache FD2_ASSETS_IMAGE=fd2-assets-local:20261209 FD2_PARITY_PLAN="$wt/$plan" \
  FD2_PARITY_CPUS=${FD2_BISECT_CPUS:-4} \
  timeout 3000 bash tools/chapter_parity.sh "$ch" "$main/$slot" "$main/$oracle" "$dir" "$dir/receipt.json" > "$dir.log" 2>&1
line=$(grep -E "^chapter $ch: status=" "$dir.log" | tail -1)
[ -n "$planfix" ] && { git checkout -q -- "$plan" 2>/dev/null || rm -f "$plan"; }
err=$(grep -hE "執行期錯誤" "$dir/replay.log" 2>/dev/null | head -1 | sed 's/.*執行期錯誤：//' | cut -c1-120)
if grep -q "\[build failed\]\|\[setup failed\]" "$dir/replay.log" 2>/dev/null; then
  printf '%s\t%s\tskip\tbuild\n' "$sha" "$pv" >> "$log"; exit 125
fi
if [ -z "$line" ]; then
  printf '%s\t%s\tskip\tno-verdict\t%s\n' "$sha" "$pv" "$(tail -1 "$dir.log" | cut -c1-120)" >> "$log"; exit 125
fi
verdict=bad
case "$line" in *"behavior=True nodes=True"*) [ -z "$err" ] && verdict=good ;; esac
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$sha" "$pv" "$verdict" "$line" "$err" "$planfix" >> "$log"
[ "$verdict" = good ] && exit 0 || exit 1

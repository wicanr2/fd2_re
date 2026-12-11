#!/usr/bin/env bash
# 章對拍的重製側重播＋四 gate 判定（111 章工作單元的第 4、5 步）。
#
# 用法：
#   tools/chapter_parity.sh <章號> <建槽目錄> <dosgolem 輸出目錄> <重製側輸出目錄> [收據路徑]
#
#   <建槽目錄>       含 tools/fd2_chapter_slot.py build 產生的 FD2.SAV 與 manifest.json
#   <dosgolem 輸出>  tools/dosgolem_oracle.sh 的輸出（actions.jsonl、checkpoint-*.{json,png}、runner.json）
#   收據路徑預設 docs/data/ui-traces/parity-chNN.json
#
# 環境變數：
#   FD2_PARITY_PLAN        控制計畫（預設 docs/data/parity-plans/chNN-sample.jsonl）
#   FD2_PARITY_SAVE_ISSUE  重製側尚未寫原版槽 bytes 時引用的 issue 編號（交易 gate 標 blocked）
#   FD2_GO_TEST_IMAGE      預設 fd2-go-test-local:latest
#   FD2_ASSETS_IMAGE       預設 fd2-assets-local:20260829-sfx（有 Pillow）
#   FD2_PARITY_TRACE_KEYS  非空時重播端把每個游標鍵之後的游標／鏡頭寫進 replay.log（找鏡頭分歧用）
#   FD2_PARITY_CPUS        重播與判定容器的 --cpus（預設 4；原版側 oracle 同時在跑時調小）
#   FD2_PARITY_FRAME_POLICY strict（預設）或 advisory（2026-10-15流程驗收）
#   FD2_PARITY_CAPTURE_FRAMES 0可省略測試圖片輸出；正常Game.Draw完成閘門仍執行。2026-12-10 實測：
#                          設 0 時第一次 END 回復就以 source frame/assets unavailable 失敗，章重播保留預設 1
#   FD2_PARITY_THEME_PACK  HD 素材包目錄；設定時唯讀掛進容器，以 HD 美術（modern-handpainted-a）重播，
#                          驗證 HD 下的演出不報錯（#342）。行為、節點與交易 gate 照原版判定；畫面 gate
#                          比的是原版像素，HD 下必然不過，不列入判斷。
#   FD2_PARITY_GO_TIMEOUT  重播 go test 的 -timeout（預設 10m，同 go test 預設）。
#   FD2_PARITY_MEMORY      重播容器的 --memory（預設 8g）。
#                          2026-12-11 實測（#344，HD、6 CPU）：第 13 章在 8g 下以 signal: killed 中止，12g 跑完、
#                          docker stats 取樣峰值到 12g 上限；第 8 章 3 CPU 時超過 10 分鐘逾時，6 CPU 跑 17 分鐘、峰值 9.3g。
#                          HD 長章用 FD2_PARITY_MEMORY=12g FD2_PARITY_GO_TIMEOUT=40m。
#   FD2_PARITY_ENDING_ORACLE_SAVE 第 30 章終局的原版實際 FD2.SAV；設定時以目錄唯讀掛進判定容器，傳
#                          --ending-oracle-save，驗證整章沒有保存且全檔未變（收據 parity-ch30.json 的作法，
#                          另配 FD2_PARITY_FRAME_POLICY=advisory）
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
chapter=${1:?章號}
slot_dir=$(cd -- "${2:?建槽目錄}" && pwd)
oracle_run=$(cd -- "${3:?dosgolem 輸出目錄}" && pwd)
out_dir=${4:?重製側輸出目錄}
mkdir -p "$out_dir"
out_dir=$(cd -- "$out_dir" && pwd)
padded=$(printf '%02d' "$chapter")
receipt=${5:-$repo_root/docs/data/ui-traces/parity-ch$padded.json}
plan=${FD2_PARITY_PLAN:-$repo_root/docs/data/parity-plans/ch$padded-sample.jsonl}
go_image=${FD2_GO_TEST_IMAGE:-fd2-go-test-local:latest}
assets_image=${FD2_ASSETS_IMAGE:-fd2-assets-local:20260829-sfx}
cache=${FD2_GO_TEST_CACHE:-$repo_root/work/gocache}
cpus=${FD2_PARITY_CPUS:-4}
go_timeout=${FD2_PARITY_GO_TIMEOUT:-10m}
replay_memory=${FD2_PARITY_MEMORY:-8g}
frame_policy=${FD2_PARITY_FRAME_POLICY:-strict}
capture_frames=${FD2_PARITY_CAPTURE_FRAMES:-1}
case "$frame_policy" in strict|advisory) ;; *) echo "未知畫面政策：$frame_policy" >&2; exit 2 ;; esac
case "$capture_frames" in 0|1) ;; *) echo "CAPTURE_FRAMES只允許0或1" >&2; exit 2 ;; esac
mkdir -p "$cache"

for f in "$slot_dir/FD2.SAV" "$slot_dir/manifest.json" "$oracle_run/actions.jsonl" "$oracle_run/runner.json" "$plan"; do
  test -f "$f" || { echo "缺少 $f" >&2; exit 2; }
done

# 完整分離素材根（remake_go_test.sh 的作法：符號連結根，目標寫成容器內路徑）。
pack=$(mktemp -d -t fd2-parity-pack-XXXXXX)
trap 'rm -rf "$pack"' EXIT
for e in "$repo_root"/remake/generated-assets/fd2-original-b97caf22/*; do
  ln -s "/src/remake/generated-assets/fd2-original-b97caf22/$(basename "$e")" "$pack/$(basename "$e")"
done
ln -s /src/remake/assets/locales "$pack/locales"

theme_args=()
if [ -n "${FD2_PARITY_THEME_PACK:-}" ]; then
  theme=$(cd -- "$FD2_PARITY_THEME_PACK" && pwd -P)
  test -f "$theme/$(python3 -c 'import json,sys; print(next(a["master_file"] for a in json.load(open(sys.argv[1]))["assets"] if a.get("role") == "story_portrait_hd_frame"))' "$repo_root/remake/assets/themes/modern/catalog.json")" \
    || { echo "HD 素材包缺少頭像母稿：$theme" >&2; exit 2; }
  theme_args=(-e FD2_THEME=modern-handpainted-a -e FD2_MODERN_THEME_PACK=/theme -v "$theme:/theme:ro")
  echo "HD 美術重播：$theme"
fi

echo "== 重製側重播（第 $chapter 章）"
docker run --rm --network none --memory "$replay_memory" --cpus "$cpus" --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 -u "$(id -u):$(id -g)" \
  -e HOME=/tmp/home -e GOCACHE=/gocache -e GOFLAGS=-mod=mod -e FD2_ASSET_PACK=/pack \
  -e FD2_PARITY_CHAPTER="$chapter" -e FD2_PARITY_SLOT=/slot/FD2.SAV \
  -e FD2_PARITY_ORACLE_RUN=/oracle -e FD2_PARITY_OUT=/parity-out \
  -e FD2_PARITY_CAPTURE_FRAMES="$capture_frames" \
  -e FD2_PARITY_TRACE_KEYS="${FD2_PARITY_TRACE_KEYS:-}" -e FD2_FOCUS_TRACE_OUT="${FD2_FOCUS_TRACE_OUT:-}" \
  "${theme_args[@]}" \
  -v "$repo_root:/src" -v "$pack:/pack:ro" -v "$cache:/gocache" \
  -v "$slot_dir:/slot:ro" -v "$oracle_run:/oracle:ro" -v "$out_dir:/parity-out" \
  -w /src/remake "$go_image" \
  with-xvfb go test ./cmd/fd2 -run '^TestChapterParityReplay$' -count=1 -timeout "$go_timeout" -v 2>&1 | tee "$out_dir/replay.log" | grep -v '^XGB\|cutscene\]\|AI walk' | tail -30 || replay_status=$?
# 重播失敗（重製端執行期錯誤、分岔後 Fatalf）也要判 gate：收據要寫出停在哪裡。
echo "重播結束（status=${replay_status:-0}）"

echo "== 四 gate 判定"
ending_args=()
ending_flag=()
if [ -n "${FD2_PARITY_ENDING_ORACLE_SAVE:-}" ]; then
  test -f "$FD2_PARITY_ENDING_ORACLE_SAVE" || { echo "找不到終局存檔：$FD2_PARITY_ENDING_ORACLE_SAVE" >&2; exit 2; }
  ending_dir=$(cd -- "$(dirname -- "$FD2_PARITY_ENDING_ORACLE_SAVE")" && pwd -P)
  ending_args=(-v "$ending_dir:/ending-save:ro")
  ending_flag=(--ending-oracle-save "/ending-save/$(basename -- "$FD2_PARITY_ENDING_ORACLE_SAVE")")
fi
docker run --rm --network none --memory 2g --cpus 1 --pids-limit 128 \
  --log-opt max-size=10m --log-opt max-file=3 -u "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$repo_root:/repo" -v "$slot_dir:/slot:ro" -v "$oracle_run:/oracle:ro" -v "$out_dir:/parity-out:ro" \
  "${ending_args[@]}" \
  -w /repo "$assets_image" tools/verify_chapter_parity.py \
  --chapter "$chapter" --oracle /oracle --remake /parity-out \
  --slot-manifest /slot/manifest.json --plan "${plan#$repo_root/}" \
  --out "${receipt#$repo_root/}" --save-blocked-issue "${FD2_PARITY_SAVE_ISSUE:-}" \
  --frame-policy "$frame_policy" "${ending_flag[@]}" || status=$?
echo "收據：$receipt"
exit "${status:-0}"

#!/bin/bash
# 容器內：把三個平台的 build/<平台>/{patch,smoke} 彙整成 dist/<版本>/{patch,smoke,SHA256SUMS.json}。
set -euo pipefail
# shellcheck source=inner-common.sh
source /repo/remake-rs/packaging/inner-common.sh
# shellcheck disable=SC2086
python3 "$pk/release.py" collect "$out/build" --output "$out/patch" --allow-static macos-universal ${FD2_COLLECT_FLAGS:-}
mkdir -p "$out/smoke"
mv "$out/patch/SHA256SUMS.json" "$out/SHA256SUMS.json"
mv "$out/patch/VALIDATION.json" "$out/smoke/VALIDATION.json"
find "$out/build" -path "*/smoke/*.log" -exec cp {} "$out/smoke/" \;
find "$out/build" -path "*/smoke/*.txt" -exec cp {} "$out/smoke/" \;
ls -l "$out/patch" "$out/smoke"

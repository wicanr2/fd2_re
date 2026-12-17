#!/bin/bash
# 用正式 Linux 啟動器、離線 Chromium 與本機完整包檢查標題選單和 HD 切換。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
web="$(cd "${1:?請指定本機網頁測試包目錄}" && pwd -P)"
test -x "$web/FD2-Web"
test -f "$root/tools/rust_web/local_check.mjs"
timeout 1050 docker run --rm --init --network none --cpus 3 --memory 9g --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 -u "$(id -u):$(id -g)" -e HOME=/tmp/h \
  --mount "type=bind,src=$web,dst=/tmp/web,readonly" \
  --mount "type=bind,src=$root/tools/rust_web,dst=/check,readonly" \
  mcr.microsoft.com/playwright:v1.56.1-noble bash -ec '
    cd /tmp/web
    if ./FD2-Web -no-browser -hd /tmp/missing.pak; then exit 1; fi
    ./FD2-Web -no-browser &
    pid=$!
    trap "kill $pid 2>/dev/null || true; wait $pid || true" EXIT
    node -e "const poll=async()=>{for(let i=0;i<120;i++){
        try {const r=await fetch(\"http://127.0.0.1:19895/\");if(r.ok)return;} catch{}
        await new Promise(resolve=>setTimeout(resolve,1000))
      }process.exit(1)};poll()"
    node /check/local_check.mjs --launcher --switch "$@"' bash "${@:2}"

#!/bin/bash
# check-glibc-floor.sh <AppImage>：在封包 README 寫的最低系統（Debian 12、Ubuntu 22.04）上跑 AppImage 封包自檢正例。
# inner-appimage.sh 的 readelf 核對只看符號版本；這裡在真的舊系統上載入一次，連同主機要提供的共享庫一起驗。
# 映像只加 fd2 直接連結、AppImage 又不內附的 libasound2、libwayland-client0（建置時開網路）；自檢容器關閉網路。
# 映像標籤 fd2-glibc-floor:<系統>-r1，底層映像的 digest 寫進輸出。
set -euo pipefail
appimage="$(readlink -f "${1:?用法：check-glibc-floor.sh <AppImage>}")"
test -f "$appimage" || { echo "找不到 $appimage" >&2; exit 2; }
dir="$(dirname "$appimage")"
name="$(basename "$appimage")"
version="$(tr -d '\r\n' < "$(dirname "$0")/../../VERSION")"
for base in debian:bookworm ubuntu:22.04; do
  tag="fd2-glibc-floor:${base/:/-}-r1"
  echo "== ${base}（${tag}）"
  docker image inspect "$base" >/dev/null 2>&1 || timeout 600s docker pull -q "$base" >/dev/null
  timeout 1200s docker build -q -t "$tag" - <<EOF >/dev/null
FROM $base
RUN apt-get update -qq \\
    && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends libasound2 libwayland-client0 \\
    && rm -rf /var/lib/apt/lists/*
EOF
  docker image inspect "$base" --format 'base digest {{index .RepoDigests 0}}'
  timeout 300s docker run --rm --network none --memory 2g --cpus 2 --pids-limit 256 \
    --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
    --mount "type=bind,source=$dir,target=/pkg,readonly" -e HOME=/tmp -e "NAME=$name" -e "VERSION=$version" "$tag" \
    bash -euo pipefail -c '
      ldd --version | sed -n 1p
      cd "$(mktemp -d)"
      FD2_PACKAGE_SELF_CHECK=1 XDG_DATA_HOME=/tmp/fd2-xdg /pkg/"$NAME" --appimage-extract-and-run | tee /tmp/self-check.log
      grep -q "FD2 $VERSION 封裝自我檢查通過" /tmp/self-check.log'
done
echo "兩個系統的封包自檢都通過"

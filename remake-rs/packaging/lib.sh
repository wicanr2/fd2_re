# shellcheck shell=bash
# 三平台打包腳本共用的路徑、Docker 參數與掛載（docs/goal/119 R7）。由 build-*.sh 以 source 載入。
# 對照凍結的 Go 版 remake/packaging/（build-local-release.sh 等）：流程相同，建置工具換成 cargo。
#
# 環境變數：
#   FD2_RUST_BUILD   建置根目錄，內含 cargo/（CARGO_HOME）。預設 <repo>/work/rust-build
#   FD2_RUST_TARGET  建置根目錄下的 cargo target 目錄名稱。預設 target
#   FD2_CLEAN=1      同一版本的該平台已有組包或輸出時，先刪掉再做（只刪 dist/<版本>/ 底下該平台的目錄）
#   FD2_ALLOW_DIRTY=1  允許 remake-rs／VERSION／remake/assets 有未提交變更；收據會記 source_dirty=true
#   FD2_BUILD_TIMEOUT  單一平台建置的外層逾時秒數。預設 14400（macOS 要編兩個架構，主機忙碌時冷建置單一架構要 55 分鐘）
#   FD2_RELEASE_BUILDER  收據的建置者。預設 local-docker；GitHub Actions 設 github-actions
set -euo pipefail
packaging_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
root="$(cd "$packaging_dir/../.." && pwd -P)"
version="$(tr -d '\r\n' < "$root/VERSION")"
# readlink -m：CI 的新工作區還沒有 work/，-f 在中間目錄不存在時會失敗（set -e 下無聲中止）。
build_root="$(readlink -m "${FD2_RUST_BUILD:-$root/work/rust-build}")"
target_name="${FD2_RUST_TARGET:-target}"
dist="$packaging_dir/dist"
out_root="$dist/$version"

image_appimage=fd2-rust-appimage:1.99.1-r2
image_mingw=fd2-rust-mingw:1.99.1-r1
image_osxcross=fd2-rust-osxcross:1.99.1-sdk15.5-r1

fd2_prepare() {
  for dir in "$build_root/cargo" "$root/remake-rs" "$root/remake/assets"; do
    test -d "$dir" || { echo "找不到 $dir" >&2; exit 1; }
  done
  local dirty=0
  git -C "$root" diff --quiet HEAD -- remake-rs VERSION LICENSE remake/assets tools/copy_tracked_remake_assets.py || dirty=1
  test -z "$(git -C "$root" ls-files --others --exclude-standard -- remake-rs VERSION LICENSE remake/assets)" || dirty=1
  if [[ "$dirty" == 1 ]]; then
    if [[ "${FD2_ALLOW_DIRTY:-}" != 1 ]]; then
      echo "remake-rs／VERSION／remake/assets 有未提交變更，收據的來源提交會不實。要照樣建置請設 FD2_ALLOW_DIRTY=1。" >&2
      exit 1
    fi
    echo "警告：工作樹有未提交變更，收據會記 source_dirty=true" >&2
  fi
  mkdir -p "$build_root/$target_name" "$dist" "$out_root"
}

# fd2_clean_platform <平台>：只處理 dist/<版本>/{stage,build}/<平台>。
fd2_clean_platform() {
  local platform="$1" path
  for path in "$out_root/stage/$platform" "$out_root/build/$platform"; do
    [[ "$path" == "$dist"/*/*/"$platform" ]] || { echo "拒絕清理 $path" >&2; exit 1; }
    if [[ -e "$path" ]]; then
      if [[ "${FD2_CLEAN:-}" == 1 ]]; then rm -rf -- "$path"; else echo "已有 $path；要覆蓋請設 FD2_CLEAN=1" >&2; exit 1; fi
    fi
  done
}

# 組出 docker run 的共用參數。工作樹的 .git 是指向主工作區 .git/worktrees/ 的檔案，容器內要在同一絕對路徑唯讀掛上
# 共用的 git 目錄，release.py 才讀得到提交與追蹤清單。
fd2_docker_args() {
  docker_args=(--rm --init --network none --memory 8g --cpus 4 --pids-limit 1024
    --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)"
    --mount "type=bind,source=$root,target=/repo,readonly"
    --mount "type=bind,source=$root/remake-rs,target=/src,readonly"
    --mount "type=bind,source=$root/LICENSE,target=/LICENSE,readonly"
    --mount "type=bind,source=$build_root/cargo,target=/build/cargo"
    --mount "type=bind,source=$build_root/$target_name,target=/build/target"
    --mount "type=bind,source=$dist,target=/repo/remake-rs/packaging/dist"
    -e HOME=/tmp/fd2-home -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target -e CARGO_NET_OFFLINE=true
    -e FD2_BUILD_VERSION="$version" -e FD2_RELEASE_BUILDER="${FD2_RELEASE_BUILDER:-local-docker}"
    -e GIT_OPTIONAL_LOCKS=0 -e GIT_CONFIG_GLOBAL=/dev/null -e GIT_CONFIG_SYSTEM=/dev/null)
  if [[ -f "$root/.git" ]]; then
    local common
    common="$(git -C "$root" rev-parse --path-format=absolute --git-common-dir)"
    docker_args+=(--mount "type=bind,source=$common,target=$common,readonly")
  fi
}

# fd2_run <映像> <容器內腳本檔名> [額外 docker 參數...]
fd2_run() {
  local image="$1" inner="$2"
  shift 2
  fd2_docker_args
  timeout "${FD2_BUILD_TIMEOUT:-14400}s" docker run "${docker_args[@]}" "$@" "$image" \
    bash -euo pipefail "/repo/remake-rs/packaging/$inner"
}

# 收尾：確認沒有 root 擁有的輸出。
fd2_check_owner() {
  if find "$dist" "$build_root/$target_name" -maxdepth 4 -user root -print -quit | grep -q .; then
    echo "發現 root 擁有的輸出" >&2
    exit 1
  fi
}

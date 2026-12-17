#!/bin/bash
# Android ARM64 的 NativeActivity 函式庫。只建引擎，沒有簽署或加入私人素材。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
build="$root/work/rust-build"
version="$(<"$root/VERSION")"
[[ "$version" =~ ^v\.[0-9]+\.[0-9]+\.[0-9]+-[0-9]{8}$ ]] || exit 2
test -d "$root/remake-rs" && test -d "$build/cargo" && test -f "$root/LICENSE" || exit 2
test ! -L "$build/target-android-fd2" || exit 2
timeout 10800 docker run --rm --network none --cpus 2 --memory 5g --pids-limit 512 \
  --log-opt max-size=10m --log-opt max-file=3 --user "$(id -u):$(id -g)" \
  --mount "type=bind,src=$root/remake-rs,dst=/src,readonly" \
  --mount "type=bind,src=$root/LICENSE,dst=/LICENSE,readonly" \
  --mount "type=bind,src=$build,dst=/build" -w /src -e HOME=/tmp/h \
  -e "FD2_BUILD_VERSION=$version" \
  -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-android-fd2 -e CARGO_BUILD_JOBS=2 \
  sf-rust-android:1.99.1-ndk27d-r2 bash -euo pipefail -c '
    owner="$(id -u):$(id -g)"
    test "$(stat -c %u:%g /build)" = "$owner"
    test "$(stat -c %u:%g "$CARGO_HOME")" = "$owner"
    mkdir -p "$CARGO_TARGET_DIR"
    test -z "$(find "$CARGO_TARGET_DIR" \( ! -uid "$(id -u)" -o ! -gid "$(id -g)" \) -print -quit)"
    export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
    export CC_aarch64_linux_android=aarch64-linux-android26-clang AR_aarch64_linux_android=llvm-ar
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
    cargo rustc --release --locked --offline --target aarch64-linux-android -p fd2-app --lib --crate-type cdylib \
      -- -C link-arg=-Wl,-z,max-page-size=16384
    lib="$CARGO_TARGET_DIR/aarch64-linux-android/release/libfd2_app.so"
    test "$(stat -c %u:%g "$lib")" = "$owner"
    llvm-readelf -h "$lib" | grep "Machine:.*AArch64"
    llvm-readelf -l "$lib" | grep " LOAD " > /tmp/segments
    if grep -v "0x4000$" /tmp/segments; then exit 1; fi
    for symbol in ANativeActivity_onCreate android_main; do
      llvm-nm --defined-only -D "$lib" | grep " T $symbol$"
    done
    sha256sum "$lib"
    find "$CARGO_TARGET_DIR" -user root -o -type d -name "*.md"
  '

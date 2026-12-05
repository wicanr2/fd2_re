#!/bin/bash
# 容器內（fd2-rust-osxcross）：兩個 Apple 目標各編一次、lipo 成 universal、組 FD2.app、靜態檢查、zip、收據。
# 由 build-macos.sh 呼叫。對照 Go 版 build-local-release.sh 的 macOS 段與 .github/workflows/build-macos.yml。
# Linux 上無法執行 Mach-O，收據標為 static-verified，不冒充原生自檢。
set -euo pipefail
# shellcheck source=inner-common.sh
source /repo/remake-rs/packaging/inner-common.sh
platform=macos-universal
package="$out/stage/$platform/FD2-$version-$platform"
app="$package/FD2.app"
patch="$out/build/$platform/patch"
smoke="$out/build/$platform/smoke"
bins="$out/build/$platform/bins"
mkdir -p "$patch" "$smoke" "$bins" "$app/Contents/MacOS"

eval "$(osxcross-conf)"
target="$OSXCROSS_TARGET"
# Rust 對 arm64 的最低版本是 11.0；x86_64 預設 10.12。兩者統一用 11.0，與 Go 版一致，不沿用建置機 SDK 版本當最低需求。
export MACOSX_DEPLOYMENT_TARGET=11.0

echo "== 組 bundle 內容"
python3 "$pk/release.py" stage "$app/Contents/Resources" --platform "$platform"

for arch in arm64 x86_64; do
  if [[ "$arch" == arm64 ]]; then triple=aarch64-apple-darwin; else triple=x86_64-apple-darwin; fi
  prefix="$arch-apple-$target"
  tripleenv="${triple//-/_}"
  upper="$(echo "$tripleenv" | tr '[:lower:]' '[:upper:]')"
  echo "== 交叉編譯 $triple（release，strip=symbols，連結器 $prefix-clang）"
  export "CARGO_TARGET_${upper}_LINKER=$prefix-clang"
  export "CC_${tripleenv}=$prefix-clang" "CXX_${tripleenv}=$prefix-clang++" "AR_${tripleenv}=$prefix-ar"
  cargo_build --target "$triple" -- -C strip=symbols 2>&1 | tee "$smoke/macos-$arch-cargo-build.log"
  install -m 0755 "/build/target/$triple/release/fd2" "$bins/fd2-$arch"
done

lipo="x86_64-apple-$target-lipo"
otool="x86_64-apple-$target-otool"
"$lipo" -create "$bins/fd2-arm64" "$bins/fd2-x86_64" -output "$app/Contents/MacOS/fd2"
chmod +x "$app/Contents/MacOS/fd2"
python3 - "$app" "$version" <<'PY'
import pathlib, plistlib, sys
from PIL import Image
app = pathlib.Path(sys.argv[1])
version = sys.argv[2]
short = version[2:].split("-")[0]
with (app / "Contents/Info.plist").open("wb") as out:
    plistlib.dump(dict(CFBundleExecutable="fd2", CFBundleIdentifier="tw.wicanr2.fd2re",
        CFBundleName="炎龍騎士團2 重製", CFBundlePackageType="APPL",
        CFBundleShortVersionString=short, CFBundleVersion=short, FD2ReleaseVersion=version,
        LSMinimumSystemVersion="11.0", NSHighResolutionCapable=True, CFBundleIconFile="fd2.icns"), out)
icon = Image.open("/repo/remake-rs/packaging/fd2.png").convert("RGBA")
icon.save(app / "Contents/Resources/fd2.icns", sizes=[(s, s) for s in (16, 32, 64, 128, 256, 512, 1024)])
PY
cp "$app/Contents/Resources/README.txt" "$package/README.txt"
python3 "$pk/release.py" verify "$app/Contents/Resources" --platform "$platform"

echo "== 靜態檢查"
log="$smoke/macos-static-check.log"
{
  echo "osxcross target $target; MACOSX_DEPLOYMENT_TARGET=$MACOSX_DEPLOYMENT_TARGET"
  "$lipo" -info "$app/Contents/MacOS/fd2"
  "$lipo" "$app/Contents/MacOS/fd2" -verify_arch arm64 x86_64
  for arch in arm64 x86_64; do
    thin="/tmp/fd2-$arch"
    "$lipo" -thin "$arch" "$app/Contents/MacOS/fd2" -output "$thin"
    echo "[$arch] 建置版本與最低系統版本"
    "$otool" -l "$thin" | grep -A4 LC_BUILD_VERSION | grep -E "platform|minos|sdk"
    "$otool" -l "$thin" | grep -A4 LC_BUILD_VERSION | grep -q "minos 11.0"
    if test "$arch" = arm64; then "$otool" -l "$thin" | grep -q LC_CODE_SIGNATURE; echo "arm64 LC_CODE_SIGNATURE present"; fi
    echo "[$arch] 動態連結庫"
    "$otool" -L "$thin" | tail -n +2 | awk '{print $1}'
    foreign=$("$otool" -L "$thin" | tail -n +2 | awk '{print $1}' | grep -vE "^(/usr/lib/|/System/Library/)" || true)
    test -z "$foreign" || { echo "外部動態庫：$foreign"; exit 1; }
    echo "$arch dylibs system-only"
    grep -c "封裝自我檢查通過" "$thin" >/dev/null
    echo "$arch self-check strings present"
  done
  echo "Info.plist："
  python3 -c 'import plistlib,sys; print(plistlib.dumps(plistlib.load(open(sys.argv[1],"rb"))).decode())' "$app/Contents/Info.plist"
  echo "bundle 結構："
  (cd "$package" && find FD2.app -maxdepth 3 -not -path "*/Resources/assets/*" -not -path "*/Resources/third-party/*" | sort)
  file "$app/Contents/MacOS/fd2"
  printf 'FD2 %s macOS 靜態檢查通過\n' "$version"
} >"$log" 2>&1 || { cat "$log"; exit 1; }
cat "$log"
rm -f "$bins/fd2-arm64" "$bins/fd2-x86_64"
rmdir "$bins"

echo "== zip 與收據"
archive="$patch/FD2-$version-$platform.zip"
python3 "$pk/release.py" zip "$package" --output "$archive"
python3 "$pk/release.py" attest "$app/Contents/Resources" --platform "$platform" --output "$archive" --log "$log" --static
ls -l "$patch"

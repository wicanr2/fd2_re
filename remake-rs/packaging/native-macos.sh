#!/bin/bash
# native-macos.sh — GitHub Actions macOS 原生 runner（.github/workflows/build-macos.yml）：兩個 Apple 目標各編一次、
# lipo 成 universal、組 FD2.app、靜態檢查、原生封包自檢正反例、zip、收據。
# 對照本機的 inner-macos.sh（osxcross，Linux 上只能靜態檢查）：組包與靜態檢查相同，這裡多跑原生自檢，收據狀態是 passed。
# Apple SDK 來自 runner 的 Xcode，不進儲存庫也不進映像。未簽署、未公證。
# 前置：rustup 已裝鎖版工具鏈與 aarch64／x86_64-apple-darwin 目標，crate 已 fetch；CARGO_TARGET_DIR 指在儲存庫外，
# 否則 remake-rs 底下多出未追蹤檔，收據的 source_dirty 會成立。
set -euo pipefail
pk="$(cd "$(dirname "$0")" && pwd -P)"
root="$(cd "$pk/../.." && pwd -P)"
version="$(tr -d '\r\n' < "$root/VERSION")"
export FD2_BUILD_VERSION="$version" FD2_RELEASE_BUILDER=github-actions MACOSX_DEPLOYMENT_TARGET=11.0
target_dir="${CARGO_TARGET_DIR:?要設 CARGO_TARGET_DIR，並指在儲存庫外}"
case "$target_dir" in "$root" | "$root"/*) echo "CARGO_TARGET_DIR 不能在儲存庫內：$target_dir" >&2; exit 1 ;; esac
platform=macos-universal
out="$pk/dist/$version"
package="$out/stage/$platform/FD2-$version-$platform"
app="$package/FD2.app"
patch="$out/build/$platform/patch"
smoke="$out/build/$platform/smoke"
test ! -e "$package"
mkdir -p "$patch" "$smoke" "$app/Contents/MacOS"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "== 組 bundle 內容"
python3 "$pk/release.py" stage "$app/Contents/Resources" --platform "$platform"

for arch in arm64 x86_64; do
  if [[ "$arch" == arm64 ]]; then triple=aarch64-apple-darwin; else triple=x86_64-apple-darwin; fi
  echo "== 編譯 ${triple}（release，strip=symbols）"
  (cd "$root/remake-rs" && cargo rustc --offline --locked --release -p fd2-app --bin fd2 --target "$triple" \
    -- -C strip=symbols) 2>&1 | tee "$smoke/macos-$arch-cargo-build.log"
  install -m 0755 "$target_dir/$triple/release/fd2" "$work/fd2-$arch"
done
lipo -create "$work/fd2-arm64" "$work/fd2-x86_64" -output "$app/Contents/MacOS/fd2"
chmod +x "$app/Contents/MacOS/fd2"
python3 - "$app" "$version" <<'PY'
import pathlib, plistlib, sys
app = pathlib.Path(sys.argv[1])
version = sys.argv[2]
short = version[2:].split("-")[0]
with (app / "Contents/Info.plist").open("wb") as out:
    plistlib.dump(dict(CFBundleExecutable="fd2", CFBundleIdentifier="tw.wicanr2.fd2re",
        CFBundleName="炎龍騎士團2 重製", CFBundlePackageType="APPL",
        CFBundleShortVersionString=short, CFBundleVersion=short, FD2ReleaseVersion=version,
        LSMinimumSystemVersion="11.0", NSHighResolutionCapable=True, CFBundleIconFile="fd2.icns"), out)
PY
iconset="$work/fd2.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$pk/fd2.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) "$pk/fd2.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/fd2.icns"
cp "$app/Contents/Resources/README.txt" "$package/README.txt"
python3 "$pk/release.py" verify "$app/Contents/Resources" --platform "$platform"

echo "== 靜態檢查（與 inner-macos.sh 同一組）"
static_log="$smoke/macos-static-check.log"
{
  echo "MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET}；$(xcrun --show-sdk-version 2>/dev/null | sed 's/^/SDK /')"
  lipo -info "$app/Contents/MacOS/fd2"
  lipo "$app/Contents/MacOS/fd2" -verify_arch arm64 x86_64
  for arch in arm64 x86_64; do
    thin="$work/thin-$arch"
    lipo -thin "$arch" "$app/Contents/MacOS/fd2" -output "$thin"
    echo "[$arch] 建置版本與最低系統版本"
    otool -l "$thin" | grep -A4 LC_BUILD_VERSION | grep -E "platform|minos|sdk"
    otool -l "$thin" | grep -A4 LC_BUILD_VERSION | grep -q "minos 11.0"
    if test "$arch" = arm64; then otool -l "$thin" | grep -q LC_CODE_SIGNATURE; echo "arm64 LC_CODE_SIGNATURE present"; fi
    echo "[$arch] 動態連結庫"
    otool -L "$thin" | tail -n +2 | awk '{print $1}'
    foreign=$(otool -L "$thin" | tail -n +2 | awk '{print $1}' | grep -vE "^(/usr/lib/|/System/Library/)" || true)
    test -z "$foreign" || { echo "外部動態庫：$foreign"; exit 1; }
    echo "$arch dylibs system-only"
  done
  file "$app/Contents/MacOS/fd2"
} >"$static_log" 2>&1 || { cat "$static_log"; exit 1; }
cat "$static_log"

# run_check <期望結束碼> <stdout 檔> <stderr 檔> <命令...>：在新的空目錄執行封包自檢，240 秒逾時（macOS 沒有 timeout）。
run_check() {
  local expect="$1" stdout="$2" stderr="$3"
  shift 3
  python3 - "$expect" "$stdout" "$stderr" "$@" <<'PY'
import os, pathlib, subprocess, sys, tempfile
expect, stdout, stderr, cmd = int(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4:]
with tempfile.TemporaryDirectory() as empty:
    env = dict(os.environ, FD2_PACKAGE_SELF_CHECK="1", XDG_DATA_HOME=empty + "/xdg")
    result = subprocess.run(cmd, cwd=empty, env=env, capture_output=True, text=True, timeout=240)
stdout.write_text(result.stdout, encoding="utf-8")
stderr.write_text(result.stderr, encoding="utf-8")
print(f"結束碼 {result.returncode}（期望 {expect}）：{' '.join(cmd)}")
print(result.stdout + result.stderr)
sys.exit(0 if result.returncode == expect else 1)
PY
}

echo "== 原生封包自檢（正例，arm64 切片）"
run_check 0 "$smoke/macos-self-check.log" "$smoke/macos-stderr.log" "$app/Contents/MacOS/fd2"
grep -q "FD2 $version 封裝自我檢查通過" "$smoke/macos-self-check.log"
if arch -x86_64 /usr/bin/true 2>/dev/null; then
  echo "== 原生封包自檢（正例，x86_64 切片經 Rosetta）"
  run_check 0 "$smoke/macos-x86_64-self-check.log" "$smoke/macos-x86_64-stderr.log" arch -x86_64 "$app/Contents/MacOS/fd2"
  grep -q "FD2 $version 封裝自我檢查通過" "$smoke/macos-x86_64-self-check.log"
else
  echo "runner 沒有 Rosetta：x86_64 切片只做上面的靜態檢查" | tee "$smoke/macos-x86_64-self-check.log"
fi

echo "== 原生封包自檢（反例：組包副本拿掉必要資產，要結束碼 1）"
for missing in assets/spells.json assets/editor-canonical assets/scenarios/campaign_full.json; do
  neg="$work/negative"
  rm -rf "$neg"
  mkdir -p "$neg"
  cp -R "$package" "$neg/pkg"
  rm -rf "$neg/pkg/FD2.app/Contents/Resources/$missing"
  run_check 1 "$neg/out.log" "$neg/err.log" "$neg/pkg/FD2.app/Contents/MacOS/fd2"
  grep -q "封裝自我檢查失敗" "$neg/err.log" || { echo "反例 macOS 缺 $missing 沒有印出『封裝自我檢查失敗』" >&2; exit 1; }
  echo "[反例 macOS 缺 $missing] 通過"
done 2>&1 | tee "$smoke/macos-negative-check.log"

echo "== zip 與收據"
archive="$patch/FD2-$version-$platform.zip"
python3 "$pk/release.py" zip "$package" --output "$archive"
python3 "$pk/release.py" attest "$app/Contents/Resources" --platform "$platform" --output "$archive" \
  --log "$smoke/macos-self-check.log"
ls -l "$patch"

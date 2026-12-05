#!/bin/bash
# 容器內（fd2-rust-mingw）：交叉編譯 fd2.exe（x86_64-pc-windows-gnu）、組包、Wine＋Xvfb 自檢正反例、zip、收據。
# 由 build-windows.sh 呼叫。對照 Go 版 build-local-release.sh 的 Windows 段。
set -euo pipefail
# shellcheck source=inner-common.sh
source /repo/remake-rs/packaging/inner-common.sh
platform=windows-x86_64
triple=x86_64-pc-windows-gnu
stage="$out/stage/$platform/FD2-$version-$platform"
patch="$out/build/$platform/patch"
smoke="$out/build/$platform/smoke"
mkdir -p "$patch" "$smoke"
test ! -e "$stage"

echo "== 交叉編譯（$triple，release，GUI 子系統，strip=symbols）"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
# 對應 Go 的 -H=windowsgui：只加在 fd2 這支執行檔的連結，不動原始碼。
cargo_build --target "$triple" -- -C strip=symbols -C link-arg=-Wl,--subsystem,windows 2>&1 | tee "$smoke/windows-cargo-build.log"
binary="/build/target/$triple/release/fd2.exe"
test -f "$binary"

echo "== 組包"
python3 "$pk/release.py" stage "$stage" --platform "$platform"
install -m 0755 "$binary" "$stage/fd2.exe"
python3 "$pk/release.py" verify "$stage" --platform "$platform"
{
  ls -l "$stage/fd2.exe"
  sha256sum "$stage/fd2.exe"
  file "$stage/fd2.exe"
  echo "匯入的 DLL："
  x86_64-w64-mingw32-objdump -p "$stage/fd2.exe" | grep "DLL Name" | sort -u
} | tee "$smoke/windows-binary.txt"
# mingw 執行期（libgcc_s、libwinpthread、libstdc++）若被動態連結，玩家的 Windows 沒有，必須在這裡擋下。
if grep -i "DLL Name: lib" "$smoke/windows-binary.txt"; then
  echo "fd2.exe 動態連結了 mingw 執行期 DLL，封包沒有附" >&2
  exit 1
fi

echo "== Wine＋Xvfb 封包自檢（正例）"
# WINEPREFIX 先建好，Wine 才不檢查 /tmp 擁有者；關掉 mono／gecko 安裝提示。
mkdir -p /tmp/fd2-empty /tmp/fd2-wine
# 映像只裝 wine64；WINEARCH=win64 讓 Wine 建純 64 位元前綴，不去找不存在的 32 位元 rundll32。
export WINEPREFIX=/tmp/fd2-wine WINEARCH=win64 WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
Xvfb :97 -screen 0 1280x800x24 -nolisten tcp >"$smoke/windows-xvfb.log" 2>&1 &
xvfb_pid=$!
trap 'wineserver -k 2>/dev/null || true; kill $xvfb_pid 2>/dev/null || true; wait $xvfb_pid 2>/dev/null || true' EXIT
for _ in $(seq 1 100); do test ! -S /tmp/.X11-unix/X97 || break; sleep 0.1; done
test -S /tmp/.X11-unix/X97
export DISPLAY=:97
cd /tmp/fd2-empty
FD2_PACKAGE_SELF_CHECK=1 XDG_DATA_HOME=/tmp/fd2-xdg \
  timeout 240s wine "$stage/fd2.exe" >"$smoke/windows-self-check.log" 2>"$smoke/windows-stderr.log" \
  || { cat "$smoke/windows-self-check.log" "$smoke/windows-stderr.log"; exit 1; }
wineserver -k 2>/dev/null || true
cat "$smoke/windows-self-check.log"

echo "== zip 與收據"
cd "$pk"
archive="$patch/FD2-$version-$platform.zip"
python3 "$pk/release.py" zip "$stage" --output "$archive"
python3 "$pk/release.py" attest "$stage" --platform "$platform" --output "$archive" --log "$smoke/windows-self-check.log"

echo "== 封包自檢（反例：組包副本拿掉必要資產，要結束碼 1）"
neg=/tmp/fd2-negative
cd /tmp/fd2-empty
for missing in assets/spells.json assets/editor-canonical assets/scenarios/campaign_full.json; do
  rm -rf "$neg"
  mkdir -p "$neg"
  cp -a "$stage" "$neg/pkg"
  rm -rf "$neg/pkg/$missing"
  negative_check "windows 缺 $missing" wine "$neg/pkg/fd2.exe"
  wineserver -k 2>/dev/null || true
done 2>&1 | tee "$smoke/windows-negative-check.log"
rm -rf "$neg"
ls -l "$patch"

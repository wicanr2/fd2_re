#!/bin/bash
# 容器內（fd2-rust-appimage）：編譯 fd2、組 AppDir、linuxdeploy、appimagetool、Xvfb 自檢正反例、收據。
# 由 build-appimage.sh 呼叫。對照 Go 版 remake/packaging/build-appimage.sh。
set -euo pipefail
# shellcheck source=inner-common.sh
source /repo/remake-rs/packaging/inner-common.sh
platform=linux-x86_64
stage="$out/stage/$platform/AppDir"
patch="$out/build/$platform/patch"
smoke="$out/build/$platform/smoke"
mkdir -p "$patch" "$smoke"
test ! -e "$stage"

echo "== 編譯（release，strip=symbols）"
cargo_build -- -C strip=symbols 2>&1 | tee "$smoke/linux-cargo-build.log"
binary=/build/target/release/fd2
test -x "$binary"
# 需要的 glibc 版本只看非弱（WEAK 以外）的版本需求：Rust std 以弱符號探測 pidfd_spawnp 等新函式
# （GLIBC_2.39，Flags: WEAK），舊 glibc 上照樣載入。組好 AppDir 後連同內附共享庫再查一次（見下方）。
glibc_required() {
  for elf in "$@"; do readelf -V "$elf"; done \
    | awk '/Name: GLIBC_/ && $0 !~ /Flags: WEAK/ {for (i = 1; i <= NF; i++) if ($i ~ /^GLIBC_/) print $i}' \
    | sort -uV | tail -1
}
# release.py 的 README 寫的最低 glibc（LINUX_GLIBC_MIN）；需要更新的版本時，要先改 README 才能出包。
readme_glibc="GLIBC_$(python3 "$pk/release.py" linux-glibc-min)"
glibc_max="$(glibc_required "$binary")"
{
  ls -l "$binary"
  sha256sum "$binary"
  file "$binary"
  echo "執行檔需要的 glibc（非弱版本需求）：$glibc_max"
  echo "直接連結的共享庫："
  objdump -p "$binary" | grep NEEDED
} | tee "$smoke/linux-binary.txt"

echo "== 組 AppDir"
python3 "$pk/release.py" stage "$stage" --platform "$platform"
mkdir -p "$stage/usr/bin" "$stage/usr/share/metainfo"
install -m 0755 "$binary" "$stage/usr/bin/fd2"
install -m 0755 "$pk/AppRun" "$stage/AppRun"
install -m 0644 "$pk/fd2.desktop" "$stage/fd2.desktop"
install -m 0644 "$pk/fd2.png" "$stage/fd2.png"
install -m 0644 "$pk/fd2.appdata.xml" "$stage/usr/share/metainfo/fd2.appdata.xml"
mkdir -p /tmp/fd2-appimage
cd /tmp/fd2-appimage
# NO_STRIP：執行檔已在連結時 strip，linuxdeploy 內附的 strip 也看不懂較新的 .relr.dyn 區段。
# LD_LIBRARY_PATH：libudev 改取映像內 Debian 12 的那一份（/opt/fd2-oldlibs，見 fd2-rust-appimage.Dockerfile），
# Debian 13 的需要 glibc 2.38。linuxdeploy 會改它的 RUNPATH；實際帶進去的是哪一份，由下方 system-licenses 以原檔雜湊加 build ID 核對。
test -f /opt/fd2-oldlibs/manifest.json
LD_LIBRARY_PATH=/opt/fd2-oldlibs NO_STRIP=1 ARCH=x86_64 /opt/appimage-tools/linuxdeploy.AppImage --appimage-extract-and-run \
  --appdir "$stage" --executable "$stage/usr/bin/fd2" \
  --desktop-file "$stage/fd2.desktop" --icon-file "$stage/fd2.png" 2>&1 | tee "$smoke/linux-linuxdeploy.log"
python3 "$pk/release.py" system-licenses "$stage" | tee "$smoke/linux-system-licenses.log"
mapfile -t bundled < <(find "$stage/usr/lib" -type f -name '*.so*' 2>/dev/null | sort)
glibc_all="$(glibc_required "$stage/usr/bin/fd2" "${bundled[@]}")"
{
  echo "內附共享庫：${bundled[*]#"$stage/"}"
  echo "執行檔加內附共享庫需要的 glibc（非弱版本需求）：$glibc_all；README：$readme_glibc"
} | tee -a "$smoke/linux-binary.txt"
[[ "$(printf '%s\n' "$readme_glibc" "$glibc_all" | sort -V | tail -1)" == "$readme_glibc" ]] \
  || { echo "封包需要 $glibc_all，超過 README 寫的 $readme_glibc" >&2; exit 1; }

echo "== appimagetool"
archive="$patch/FD2-$version-$platform.AppImage"
test ! -e "$archive"
ARCH=x86_64 /opt/appimage-tools/appimagetool.AppImage --appimage-extract-and-run \
  --runtime-file /opt/appimage-tools/runtime-x86_64 "$stage" "$archive" 2>&1 | tee "$smoke/linux-appimagetool.log"
python3 "$pk/release.py" verify "$stage" --platform "$platform"

echo "== Xvfb 封包自檢（正例）"
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$smoke/linux-xvfb.log" 2>&1 &
xvfb_pid=$!
trap 'kill $xvfb_pid 2>/dev/null || true; wait $xvfb_pid 2>/dev/null || true' EXIT
for _ in $(seq 1 100); do test ! -S /tmp/.X11-unix/X99 || break; sleep 0.1; done
test -S /tmp/.X11-unix/X99
mkdir -p /tmp/fd2-empty
cd /tmp/fd2-empty
DISPLAY=:99 FD2_PACKAGE_SELF_CHECK=1 XDG_DATA_HOME=/tmp/fd2-xdg \
  timeout 90s "$archive" --appimage-extract-and-run >"$smoke/linux-self-check.log" 2>&1
cat "$smoke/linux-self-check.log"
python3 "$pk/release.py" attest "$stage" --platform "$platform" --output "$archive" --log "$smoke/linux-self-check.log"
chmod 0755 "$archive"

echo "== 封包自檢（反例：組包副本拿掉必要資產，要結束碼 1）"
neg=/tmp/fd2-negative
for missing in assets/spells.json assets/editor-canonical assets/scenarios/campaign_full.json; do
  rm -rf "$neg"
  mkdir -p "$neg"
  cp -a "$stage" "$neg/AppDir"
  rm -rf "$neg/AppDir/$missing"
  APPDIR="$neg/AppDir" negative_check "linux 缺 $missing" "$neg/AppDir/usr/bin/fd2"
done 2>&1 | tee "$smoke/linux-negative-check.log"
rm -rf "$neg"
ls -l "$patch"

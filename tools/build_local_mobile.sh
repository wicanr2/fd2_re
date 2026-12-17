#!/bin/bash
# 私人測試包的素材與 Android 安裝檔分開。只使用本機除錯簽章，不建立發行版。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$root"
out="${1:?請指定尚未存在的 dist-all/<版本>/full-local/<測試包名稱>}"
version="$(<VERSION)"
[[ "$version" =~ ^v\.[0-9]+\.[0-9]+\.[0-9]+-[0-9]{8}$ ]] || exit 2
[[ "$out" == "dist-all/$version/full-local/${out##*/}" && ! -L "$out" ]] || exit 2
[[ "${out##*/}" =~ ^[a-zA-Z0-9_-][a-zA-Z0-9_.-]*$ ]] || exit 2
parent="${out%/*}"
name="${out##*/}"
target="$root/work/rust-build/target-android-fd2"
stage="${2:-all}"
[[ "$stage" = all || "$stage" = archive ]] || exit 2
test -d "$parent" && test ! -L "$out" && test ! -e "$out.zip" || exit 2
common=(--rm --network none --memory 4g --cpus 2 --pids-limit 256 --log-opt max-size=10m --log-opt max-file=3
  -e "FD2_BUILD_VERSION=$version"
  --user "$(id -u):$(id -g)" -e HOME=/tmp -e "OUT=/output/$name"
  --mount "type=bind,src=$root/$parent,dst=/output")
if [[ "$stage" = all ]]; then
hd="${FD2_MODERN_THEME_PACK:?請指定本機 HD 目錄}"
font=/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc
for d in "$hd" "$parent" remake/assets remake/generated-assets/fd2-original-b97caf22; do test -d "$d"; done
test -f "$font" && test ! -e "$out" && test ! -L "$out" && test ! -e "$out.zip" || exit 2
bash tools/build_rust_android_lib.sh
test -f "$target/aarch64-linux-android/release/libfd2_app.so"
timeout 300 docker run "${common[@]}" --mount "type=bind,src=$target,dst=/build" \
  sf-rust-android:1.99.1-ndk27d-r2 bash -euo pipefail -c '
    test "$(stat -c %u:%g /output)" = "$(id -u):$(id -g)"
    mkdir "$OUT"
    cd /tmp
    export PATH="$ANDROID_HOME/build-tools/36.1.0:$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
    mkdir -p lib/arm64-v8a
    so=lib/arm64-v8a/libfd2_app.so
    llvm-strip --strip-unneeded /build/aarch64-linux-android/release/libfd2_app.so -o "$so"
    llvm-nm -D --defined-only "$so" | grep " T ANativeActivity_onCreate$"
    cat > AndroidManifest.xml <<EOF
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="org.fd2re.local" android:versionCode="${FD2_BUILD_VERSION##*-}" android:versionName="$FD2_BUILD_VERSION">
  <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="35"/>
  <uses-feature android:glEsVersion="0x00030000" android:required="true"/>
  <application android:label="炎龍騎士團 2 測試" android:hasCode="false" android:allowBackup="false" android:extractNativeLibs="true">
    <activity android:name="android.app.NativeActivity" android:exported="true"
        android:configChanges="orientation|keyboardHidden|screenSize|screenLayout|uiMode"
        android:screenOrientation="sensorLandscape" android:theme="@android:style/Theme.Material.NoActionBar.Fullscreen">
      <meta-data android:name="android.app.lib_name" android:value="fd2_app"/>
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
EOF
    aapt2 link -I "$ANDROID_HOME/platforms/android-35/android.jar" --manifest AndroidManifest.xml -o base.apk
    zip -q -0 base.apk "$so"
    zipalign -f -P 16 4 base.apk aligned.apk
    key=/build/local-test.p12
    umask 077
    if test ! -e "$key"; then
      keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias fd2test \
        -keyalg RSA -keysize 3072 -validity 3650 -dname "CN=FD2 Local Test"
    fi
    apk="$OUT/FD2-local-arm64.apk"
    apksigner sign --ks "$key" --ks-pass pass:android --out "$apk" --v4-signing-enabled false aligned.apk
    apksigner verify --verbose "$apk"
    zipalign -c -P 16 4 "$apk"
    aapt dump badging "$apk" | grep -E "^(package:|native-code:|launchable-activity:)"
    sha256sum "$apk"'
timeout 1500 docker run "${common[@]}" --mount "type=bind,src=$root,dst=/repo,readonly" \
  --mount "type=bind,src=$hd,dst=/hd,readonly" --mount "type=bind,src=$font,dst=/font.ttc,readonly" \
  python:3.13-slim bash -euo pipefail -c '
    test "$(stat -c %u:%g "$OUT")" = "$(id -u):$(id -g)"
    pack=/repo/remake/generated-assets/fd2-original-b97caf22
    runtime=/repo/remake/assets
    python3 -B /repo/tools/validate_separated_asset_pack.py "$pack/manifest.json" --runtime-assets "$runtime" \
      --coverage-summary /repo/docs/data/fd2-source-resource-coverage-summary.json
    base="$OUT/FD2/assets"
    mkdir -p "$base"
    cp -a "$pack/." "$base/"
    cp -a "$runtime/." "$base/"
    mkdir -p "$base/fonts"
    echo "b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a  /font.ttc" | sha256sum -c -
    cp /font.ttc "$base/fonts/cjk.ttc"
    python3 -I /repo/tools/sync_modern_theme_private.py --runtime-only --catalog "$runtime/themes/modern/catalog.json" \
      --source /hd --destination "$base/themes/modern"
    cp /repo/LICENSE "$OUT/"
    cd "$OUT"
    test -z "$(find . -type l -print -quit)"
    find FD2 -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS
    sha256sum FD2-local-arm64.apk LICENSE >> SHA256SUMS
    sha256sum --check --quiet SHA256SUMS
    wc -l SHA256SUMS
    find . -user root -o -type d -name "*.md"'
fi
test -f "$out/SHA256SUMS"
timeout 900 docker run "${common[@]}" python:3.13-slim python3 -I -c '
import hashlib, os, pathlib, zipfile
root = pathlib.Path(os.environ["OUT"])
for p in (root, root.parent):
    if (p.stat().st_uid, p.stat().st_gid) != (os.getuid(), os.getgid()):
        raise ValueError(p)
archive = root.with_name(root.name + ".zip")
files = [line.split("  ", 1) for line in (root / "SHA256SUMS").read_text().splitlines()]
with zipfile.ZipFile(archive, "x", allowZip64=True) as z:
    for _, name in files:
        if (root / name).resolve() != root / name or not (root / name).resolve().is_relative_to(root):
            raise ValueError(name)
        z.write(root / name, root.name + "/" + name)
    z.write(root / "SHA256SUMS", root.name + "/SHA256SUMS")
with zipfile.ZipFile(archive) as z:
    for expected, name in files:
        with z.open(root.name + "/" + name) as data:
            if hashlib.file_digest(data, "sha256").hexdigest() != expected:
                raise ValueError(name)
with archive.open("rb") as data:
    digest = hashlib.file_digest(data, "sha256").hexdigest()
with archive.with_suffix(".zip.sha256").open("x") as f:
    print(digest, archive.name, sep="  ", file=f)
print(archive, archive.stat().st_size, digest)'

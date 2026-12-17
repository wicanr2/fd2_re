#!/bin/bash
# 私人網頁測試包。使用現有的 FD2 Rust 快取與使用者指定的私人 HD 包。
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
hd="${FD2_MODERN_THEME_PACK:?請指定本機 HD 目錄}"
font="${FD2_TTF_FONT:-/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc}"
target="${FD2_RUST_TARGET:-target-r7-web}"
build="$root/work/rust-build"
for d in "$hd" "$parent" "$build/cargo" "$build/$target" "$root/remake-rs" "$root/remake/generated-assets/fd2-original-b97caf22"; do test -d "$d"; done
test -f "$font"
common=(--rm --network none --cpus 3 --memory 6g --pids-limit 512 --log-opt max-size=10m --log-opt max-file=3
  -e "FD2_BUILD_VERSION=$version"
  --user "$(id -u):$(id -g)" --mount "type=bind,src=$root,dst=/repo,readonly"
  --mount "type=bind,src=$root/$parent,dst=/output" -e HOME=/tmp -e "OUT=/output/$name")
stage="${2:-all}"
case "$stage" in prepare|launcher|wasm|finish|archive|all) ;; *) exit 2 ;; esac
if [[ "$stage" != prepare && "$stage" != all ]]; then
  test -d "$out"
  timeout 30 docker run "${common[@]}" python:3.13-slim bash -ec '
    test "$(stat -c %u:%g "$OUT")" = "$(id -u):$(id -g)"
    test -z "$(find "$OUT" \( -type l -o ! -uid "$(id -u)" -o ! -gid "$(id -g)" \) -print -quit)"'
fi
if [[ "$stage" == prepare || "$stage" == all ]]; then
  test ! -e "$out"
  timeout 1200 docker run "${common[@]}" --mount "type=bind,src=$hd,dst=/hd,readonly" \
    --mount "type=bind,src=$font,dst=/font.ttc,readonly" python:3.13-slim bash -ec '
      test "$(stat -c %u:%g /output)" = "$(id -u):$(id -g)"
      mkdir "$OUT"
      tmp=$(mktemp -d)
      mkdir "$tmp/fonts"
      echo "b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a  /font.ttc" | sha256sum -c -
      cp /font.ttc "$tmp/fonts/cjk.ttc"
      python3 -I /repo/tools/build_asset_pak.py --with-music "$OUT/assets.pak" assets=/repo/remake/assets \
        assets/fonts="$tmp/fonts" pack=/repo/remake/generated-assets/fd2-original-b97caf22
      python3 -I /repo/tools/sync_modern_theme_private.py --runtime-only --catalog /repo/remake/assets/themes/modern/catalog.json \
        --source /hd --destination "$tmp/modern"
      python3 -I /repo/tools/build_asset_pak.py --with-music "$OUT/hd.pak" assets/themes/modern="$tmp/modern"'
fi
test -f "$out/hd.pak" && test -f "$out/assets.pak" || exit 2
if [[ "$stage" == launcher || "$stage" == all ]]; then
  timeout 900 docker run "${common[@]}" -e CGO_ENABLED=0 -e GOARCH=amd64 golang:1.24-bookworm bash -ec '
    cd /repo/tools/rust_web
    test -z "$(gofmt -l launcher.go)"
    GOOS=linux go build -trimpath -buildvcs=false -o "$OUT/FD2-Web" launcher.go
    GOOS=windows go build -trimpath -buildvcs=false -o "$OUT/FD2-Web.exe" launcher.go'
fi
if [[ "$stage" == wasm || "$stage" == all ]]; then
  timeout 5400 docker run "${common[@]}" --mount "type=bind,src=$build/cargo,dst=/build/cargo" \
    --mount "type=bind,src=$root/remake-rs,dst=/src,readonly" --mount "type=bind,src=$root/LICENSE,dst=/LICENSE,readonly" \
    --mount "type=bind,src=$build/$target,dst=/build/target-x" -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target-x \
    -e CARGO_BUILD_JOBS=3 -w /src fd2-rust-web:1.99.1-r1 bash -ec '
      cargo build --offline --locked --release --target wasm32-unknown-unknown -p fd2-app --bin fd2
      test "$(wasm-bindgen --version)" = "wasm-bindgen 0.2.130"
      wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$OUT" --out-name fd2 /build/target-x/wasm32-unknown-unknown/release/fd2.wasm'
fi
if [[ "$stage" == finish || "$stage" == all ]]; then
  timeout 300 docker run "${common[@]}" python:3.13-slim bash -ec '
    cd "$OUT"
    cp /repo/tools/rust_web/index.html /repo/LICENSE .
    python3 -I - <<PY
import hashlib, json, pathlib
def record(name):
    p = pathlib.Path(name)
    assert p.is_file() and p.stat().st_size
    with p.open("rb") as f:
        return dict(size=p.stat().st_size, sha256=hashlib.file_digest(f, "sha256").hexdigest())
data = {n:record(n) for n in ("hd.pak","assets.pak","index.html","fd2.js","fd2_bg.wasm")}
pathlib.Path("files.json").write_text(json.dumps({n:v["sha256"] for n,v in data.items()}, indent=2))
pathlib.Path("BUILD.json").write_text(json.dumps(dict(version="$FD2_BUILD_VERSION", local_only=True, wasm_bindgen="0.2.130", files=data), indent=2))
for n in ("LICENSE","files.json","BUILD.json","FD2-Web","FD2-Web.exe"):
    data[n]=record(n)
pathlib.Path("SHA256SUMS.json").write_text(json.dumps(dict(local_only=True, files=data), indent=2))
PY
    find . -user root -o -type d -name "*.md"'
fi
if [[ "$stage" == archive || "$stage" == all ]]; then
  timeout 900 docker run "${common[@]}" python:3.13-slim python3 -I -c '
import hashlib, json, os, pathlib, zipfile
root=pathlib.Path(os.environ["OUT"])
files=json.loads((root/"SHA256SUMS.json").read_text())["files"]
archive = root.with_name(root.name + ".zip")
with zipfile.ZipFile(archive, "x", allowZip64=True) as z:
    for name in [*files, "SHA256SUMS.json"]:
        z.write(root/name, root.name+"/"+name)
with zipfile.ZipFile(archive) as z:
    for name, expected in files.items():
        with z.open(root.name+"/"+name) as f:
            assert hashlib.file_digest(f,"sha256").hexdigest()==expected["sha256"],name
with archive.open("rb") as f:
    sha=hashlib.file_digest(f,"sha256").hexdigest()
with archive.with_suffix(".zip.sha256").open("x") as f:
    print(sha, archive.name, sep="  ", file=f)
print(archive,archive.stat().st_size,sha)'
fi

#!/bin/bash
# 容器內：驗素材包、把引擎 + 素材包 + remake/assets（+ 現代主題）併成本機完整版。由 assemble-local-full.sh 呼叫。
set -euo pipefail
PYTHONPATH=/repo/tools python3 /repo/tools/validate_separated_asset_pack.py \
  /pack/manifest.json --runtime-assets /runtime-assets \
  --coverage-summary /repo/docs/data/fd2-source-resource-coverage-summary.json

target="/out/$FD2_OUTPUT_NAME"
test ! -e "$target"
mkdir -p "$target/assets"
case "$FD2_PLATFORM" in
  linux) cp /payload/*.AppImage "$target/" ;;
  windows) cp -a /payload/. "$target/" ;;
  macos) cp -a /payload/FD2.app "$target/" ;;
esac
cp -a /pack/. "$target/assets/"
# 分離包可能保存舊引擎資料；目前工作樹的正式劇本必須最後覆寫。
cp -a /runtime-assets/. "$target/assets/"
if test -d /theme; then
  mkdir -p "$target/assets/themes/modern"
  python3 /repo/tools/sync_modern_theme_private.py --runtime-only \
    --catalog /runtime-assets/themes/modern/catalog.json --source /theme \
    --destination "$target/assets/themes/modern"
fi

test -f "$target/assets/cutscenes/bindings/ch00_pre.json"
test -f "$target/assets/music_catalog.json"
test -d "$target/assets/surfaces"
test -d "$target/assets/palette"
test -d "$target/assets/animations"

install -m 0755 /repo/remake-rs/packaging/run-fd2-local-full.sh "$target/run-fd2-local-full.sh"
if test "$FD2_PLATFORM" = windows; then
  install -m 0644 /repo/remake-rs/packaging/run-fd2-local-full.bat "$target/run-fd2-local-full.bat"
fi

python3 - "$target" <<'PY'
from __future__ import annotations
import hashlib, json, os, pathlib, sys

root = pathlib.Path(sys.argv[1])
manifest = root / "assets" / "manifest.json"
manifest_sha = hashlib.sha256(manifest.read_bytes()).hexdigest()
theme = root / "assets" / "themes" / "modern"
included = any(theme.glob("*.png"))
metadata = {
    "schema_version": 1,
    "kind": "fd2_local_full_bundle",
    "engine": "rust-bevy",
    "engine_version": os.environ["FD2_VERSION"],
    "platform": os.environ["FD2_PLATFORM"],
    "engine_head": os.environ["FD2_ENGINE_HEAD"],
    "asset_pack": "fd2-original-b97caf22",
    "asset_manifest_sha256": manifest_sha,
    "modern_theme_included": included,
    "public_distribution": False,
}
(root / "FD2-LOCAL-FULL.json").write_text(
    json.dumps(metadata, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
)
rows = []
for path in sorted(p for p in root.rglob("*") if p.is_file() and p.name != "SHA256SUMS"):
    rows.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.relative_to(root).as_posix()}")
(root / "SHA256SUMS").write_text("\n".join(rows) + "\n", encoding="utf-8")
print(f"本機完整版已組裝：{root}（{len(rows)} 個檔案，現代主題 {included}）")
PY

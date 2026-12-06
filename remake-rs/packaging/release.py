#!/usr/bin/env python3
"""Rust 版三平台引擎包：共用清單、權利邊界、封包自檢收據與雜湊。

對應凍結的 Go 版 `remake/packaging/release.py`（docs/goal/119 R7）。指令與收據格式相同，
差異只在 Rust 才有的部分：
  - 第三方授權文字由 `cargo metadata` 的相依圖收集，不是 `go list`。
  - 多一個 `system-licenses` 指令：AppImage 內 linuxdeploy 帶進去的系統函式庫，逐一收 Debian 授權文字。
  - 收據多記 `engine`（rust-bevy）、`rustc` 與 `source_dirty`。工作樹有未提交變更時 `collect` 預設拒收。
所有指令都在 Docker 容器內執行（容器要有 git、cargo、python3；system-licenses 另要 dpkg）。
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import stat
import struct
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = ("linux-x86_64", "windows-x86_64", "macos-universal")
# 各平台實際編進執行檔的 Rust 目標。macOS universal 由兩個目標 lipo 而成。
RUST_TRIPLES = {
    "linux-x86_64": ("x86_64-unknown-linux-gnu",),
    "windows-x86_64": ("x86_64-pc-windows-gnu",),
    "macos-universal": ("aarch64-apple-darwin", "x86_64-apple-darwin"),
}
ENGINE = "rust-bevy"
# Linux 封包需要的最低 glibc。inner-appimage.sh 以執行檔與內附共享庫的非弱版本需求核對，README 不能低於實際需求。
# 執行檔本身是 2.35（hypotf；pidfd_spawnp 等 2.39 是 Rust std 的弱符號）。內附的 libudev 取自 Debian 12（2.34，不連結
# libcap），見 tools/docker/fd2-rust-appimage.Dockerfile；Debian 13 的 libudev、libcap 是 2.38。使用者 2026-12-06 決定
# 支援 Debian 12 與 Ubuntu 22.04。
LINUX_GLIBC_MIN = "2.35"
# 不取自建置系統、改由映像內 Debian 12 提供的共享庫（manifest.json 記套件、版本、雜湊與授權檔名）。
OLD_LIBS = Path("/opt/fd2-oldlibs")
# 與 Go 版同一組：授權文字檔名樣式，再加 Rust crate 常見的 COPYRIGHT／UNLICENSE。
LICENSE_NAME = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicen[cs]e)([._-]|$)", re.I)
# 這些路徑下的同名檔是測試資料或範例，不是該 crate 的授權文字。
LICENSE_SKIP_DIRS = {"tests", "test", "testdata", "examples", "benches", "target", ".git"}


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def version():
    value = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    if not re.fullmatch(r"v\.[0-9]+\.[0-9]+\.[0-9]+-[0-9]{8}", value):
        raise ValueError("VERSION 必須是 v.主版.次版.修訂版-YYYYMMDD")
    datetime.datetime.strptime(value[-8:], "%Y%m%d")
    ref = os.environ.get("GITHUB_REF", "")
    if ref.startswith("refs/tags/") and ref != "refs/tags/" + value:
        raise ValueError("tag 與 VERSION 不同")
    return value


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], text=True).strip()


def commit():
    return git("rev-parse", "HEAD")


# 這些路徑的內容決定封包；有未提交變更時，收據的 source_commit 不能代表實際內容。
DIRTY_PATHS = ("remake-rs", "VERSION", "LICENSE", "remake/assets", "tools/copy_tracked_remake_assets.py")


def source_dirty():
    changed = subprocess.run(["git", "-C", str(ROOT), "diff", "--quiet", "HEAD", "--", *DIRTY_PATHS]).returncode != 0
    untracked = git("ls-files", "--others", "--exclude-standard", "--", *DIRTY_PATHS)
    return bool(changed or untracked)


def rustc_version():
    return subprocess.check_output(["rustc", "--version"], text=True).strip()


def write_json(path, data):
    Path(path).write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def cargo_runtime_crates(triples):
    """回傳指定目標實際連進 fd2 的非工作區 crate（cargo metadata，只走一般相依邊，略過 build／dev 與 proc-macro）。"""
    found = {}
    for triple in triples:
        meta = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--offline",
             "--manifest-path", str(ROOT / "remake-rs/Cargo.toml"), "--filter-platform", triple],
            text=True))
        packages = {p["id"]: p for p in meta["packages"]}
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        root = next(i for i, p in packages.items() if p["name"] == "fd2-app")
        seen, todo = set(), [root]
        while todo:
            current = todo.pop()
            if current in seen:
                continue
            seen.add(current)
            for dep in nodes[current]["deps"]:
                if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                    todo.append(dep["pkg"])
        for pid in seen:
            package = packages[pid]
            if package["source"] is None:
                continue  # 工作區自己的 crate，授權是隨包的 LICENSE
            if all(t["kind"] == ["proc-macro"] for t in package["targets"]):
                continue  # 編譯期展開用，不進執行檔
            found[(package["name"], package["version"])] = package
    return [found[key] for key in sorted(found)]


def find_license_files(package_dir):
    files = []
    for source in sorted(package_dir.rglob("*")):
        relative = source.relative_to(package_dir)
        if not source.is_file() or not LICENSE_NAME.match(source.name):
            continue
        if set(relative.parts[:-1]) & LICENSE_SKIP_DIRS:
            continue
        files.append(source)
    return files


def module_licenses(destination, platform):
    """保留 Rust 工具鏈與實際連結的 crate 的原始授權文字。

    Go 版每個模組各放一份；Rust 的 Bevy 約六百個 crate 大量共用同一份 MIT／Apache 文字，
    改成依內容雜湊去重，放在 third-party/licenses/，modules.json 記每個 crate 對應哪幾份。
    """
    texts = {}
    crates = []
    missing = []
    for package in cargo_runtime_crates(RUST_TRIPLES[platform]):
        package_dir = Path(package["manifest_path"]).parent
        entries = []
        for source in find_license_files(package_dir):
            digest = sha(source)
            texts.setdefault(digest, source.read_bytes())
            entries.append({"file": source.relative_to(package_dir).as_posix(), "sha256": digest})
        if not entries:
            missing.append(f"{package['name']} {package['version']}")
        crates.append({"crate": package["name"], "version": package["version"],
                       "license": package.get("license") or package.get("license_file"),
                       "license_files": entries})
    licenses = destination / "licenses"
    licenses.mkdir(parents=True, exist_ok=True)
    for digest, data in texts.items():
        (licenses / f"{digest[:16]}.txt").write_bytes(data)
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    rust_doc = sysroot / "share/doc/rust"
    (destination / "Rust").mkdir(parents=True, exist_ok=True)
    for name in ("COPYRIGHT-library.html",):
        shutil.copyfile(rust_doc / name, destination / "Rust" / name)
    for source in sorted((rust_doc / "licenses").iterdir()):
        shutil.copyfile(source, destination / "Rust" / source.name)
    write_json(destination / "modules.json", {
        "schema_version": 1, "tool": "cargo metadata --locked --filter-platform",
        "rustc": rustc_version(), "triples": list(RUST_TRIPLES[platform]),
        "license_text_layout": "crates[].license_files[].sha256 前 16 碼對應 licenses/<碼>.txt",
        "crates_without_license_file": missing, "crates": crates})
    return len(crates), len(texts), missing


def stage(destination, platform):
    if destination.exists() and any(destination.iterdir()):
        raise ValueError("組包目錄必須是全新空目錄")
    destination.mkdir(parents=True, exist_ok=True)
    subprocess.run([sys.executable, str(ROOT / "tools/copy_tracked_remake_assets.py"),
                    "--repo", str(ROOT), "--destination", str(destination / "assets")],
                   check=True)
    shutil.copyfile(ROOT / "LICENSE", destination / "LICENSE")
    notices = destination / "third-party"
    notices.mkdir()
    count, distinct, missing = module_licenses(notices, platform)
    print(f"第三方授權：{count} 個 crate，{distinct} 份不同的授權文字，{len(missing)} 個 crate 沒附授權文字檔")
    if platform == "linux-x86_64":
        license_path = ROOT / "remake-rs/packaging/appimage-runtime-LICENSE"
        if sha(license_path) != "aa154fc9070614bbe7921f89db11efd1dba7a1f3a41685958110e2230f9c0ca1":
            raise ValueError("AppImage runtime 授權來源雜湊不符")
        shutil.copyfile(license_path, notices / "appimage-runtime-LICENSE")
        write_json(notices / "appimage-runtime-source.json", {
            "source": "https://github.com/AppImage/type2-runtime/tree/20251108",
            "runtime_sha256": "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d",
            "license_sha256": sha(license_path)})
    readme = f"""炎龍騎士團 2 重製 {version()}（Rust／Bevy 改寫版）
Wang Chun-Yu / wicanr2
https://github.com/wicanr2/fd2_re

這是《炎龍騎士團2》重製 Rust 改寫版的三平台引擎包。改寫尚在 R7 平台打包階段，
R8 切換前不是正式發行版，也不宣稱可玩；可玩的版本是 Go 版發行包。
改寫計畫與進度見儲存庫 docs/goal/119-goal-rust-bevy-rewrite-20261113.md。

本包不含原版遊戲、美術、音樂、字型或私人現代素材。
首次遊玩前，請從自己合法持有的來源建立完整分離素材包。
現有 extract_all.py 與 fd2-asset-import 各自只涵蓋部分輸出，
不能把單一工具的輸出當作完整可玩素材包。
完整素材與來源契約：
https://github.com/wicanr2/fd2_re/blob/{commit()}/docs/knowledge-base/60-editor-separated-assets-spec.md

將完整分離素材放到使用者資料目錄的 assets 子目錄，
或以 FD2_ASSET_PACK 指定完整包目錄。保留本包的正式劇本與 canonical 資料。
預設資料、存檔及設定位置：
Linux / macOS：~/.local/share/fd2_re/
Windows：%USERPROFILE%\\.local\\share\\fd2_re\\
設定 XDG_DATA_HOME 時，改用該目錄下的 fd2_re/。
不要覆蓋或刪除自己原有的存檔，升級前請先備份此目錄。

Windows：解壓後執行 fd2.exe 或 start-fd2.bat。
macOS：解壓後開啟 FD2.app，同時支援 Intel 與 Apple Silicon。
Linux：chmod +x FD2-*.AppImage 後執行。沒有 FUSE 時可使用 --appimage-extract-and-run。
Linux 需要 glibc {LINUX_GLIBC_MIN} 以上（例如 Ubuntu 22.04、Debian 12 或更新版本），
以及 X11 或 Wayland、Vulkan 或 OpenGL 驅動與 ALSA 執行環境。
glibc 2.39 以前的系統啟動時，載入器會印一行 weak version `GLIBC_2.39' not found 的警告，
那是 Rust 標準函式庫以弱符號引用的新函式，缺少時不影響執行。

封包通過程序資料自檢；這不等於實體桌面輸入、音訊或長時間遊玩驗收。
Windows / macOS 未簽署；macOS 尚未公證，系統可能要求使用者另行允許執行。
缺少素材時會阻擋啟動，不能直接以原版 DAT 取代分離素材。

程式及原創內容依隨包 LICENSE 的 RRSAL-1.0 提供。
第三方元件的授權文字在 third-party/。
macOS 的 LICENSE 與 third-party/ 位於 FD2.app/Contents/Resources/。
"""
    if platform == "windows-x86_64":
        (destination / "README.txt").write_bytes(b"\xef\xbb\xbf" + readme.replace(
            "\n", "\r\n").encode("utf-8"))
        (destination / "start-fd2.bat").write_bytes(
            b'@echo off\r\ncd /d "%~dp0"\r\nstart "" "%~dp0fd2.exe" %*\r\n')
    else:
        (destination / "README.txt").write_text(readme, encoding="utf-8")
    assets = {p.relative_to(destination / "assets").as_posix():
              {"size": p.stat().st_size, "sha256": sha(p)}
              for p in sorted((destination / "assets").rglob("*")) if p.is_file()}
    write_json(destination / "FD2-RELEASE.json", {
        "schema_version": 1, "version": version(), "source_commit": commit(),
        "source_dirty": source_dirty(), "engine": ENGINE, "rustc": rustc_version(),
        "platform": platform, "distribution": "engine-only",
        "original_assets_included": False, "modern_private_assets_included": False,
        "gameplay_scope": "Rust 改寫版 R7 平台打包；R8 切換前尚未宣稱可玩",
        "assets": assets})


def verify(destination, platform):
    doc = json.loads((destination / "FD2-RELEASE.json").read_text(encoding="utf-8"))
    if (doc["version"], doc["source_commit"], doc["platform"], doc["distribution"], doc["engine"]) != (
            version(), commit(), platform, "engine-only", ENGINE):
        raise ValueError("封包版本／提交／平台／權利範圍／引擎不符")
    expected = doc["assets"]
    found = {p.relative_to(destination / "assets").as_posix(): p
             for p in (destination / "assets").rglob("*") if p.is_file()}
    if set(found) != set(expected):
        raise ValueError("封包素材與公開清單不符")
    tracked = subprocess.check_output(
        ["git", "-C", str(ROOT), "ls-files", "-z", "--", "remake/assets"])
    allow = {x.decode()[len("remake/assets/"):] for x in tracked.split(b"\0") if x}
    if set(found) != allow:
        raise ValueError("封包混入未追蹤素材或遺漏公開資料")
    for relative, path in found.items():
        if sha(path) != expected[relative]["sha256"]:
            raise ValueError(f"素材雜湊不符：{relative}")
        if path.suffix.lower() in {".dat", ".exe", ".sav", ".ogg", ".wav", ".mid", ".b24"}:
            raise ValueError(f"拒絕原版或轉檔素材：{relative}")
    if (destination / "LICENSE").read_bytes() != (ROOT / "LICENSE").read_bytes():
        raise ValueError("LICENSE 不符")
    modules = destination / "third-party/modules.json"
    if not modules.is_file():
        raise ValueError("缺少第三方授權清冊")
    listed = json.loads(modules.read_text(encoding="utf-8"))
    for crate in listed["crates"]:
        for entry in crate["license_files"]:
            text = destination / "third-party/licenses" / (entry["sha256"][:16] + ".txt")
            if not text.is_file() or sha(text) != entry["sha256"]:
                raise ValueError(f"第三方授權文字缺漏或雜湊不符：{crate['crate']} {entry['file']}")
    if platform == "windows-x86_64":
        raw = (destination / "README.txt").read_bytes()
        if not raw.startswith(b"\xef\xbb\xbf") or b"\n" in raw.replace(b"\r\n", b""):
            raise ValueError("Windows README 必須為 UTF-8 BOM／CRLF")
        data = (destination / "fd2.exe").read_bytes()
        pe = struct.unpack_from("<I", data, 0x3c)[0]
        if data[pe:pe + 4] != b"PE\0\0" or struct.unpack_from("<H", data, pe + 4)[0] != 0x8664:
            raise ValueError("不是 Windows x86_64 PE")
        if struct.unpack_from("<H", data, pe + 24 + 68)[0] != 2:
            raise ValueError("Windows 正式程式必須是 GUI 子系統")
    elif platform == "linux-x86_64":
        data = (destination / "usr/bin/fd2").read_bytes()
        if data[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", data, 18)[0] != 62:
            raise ValueError("不是 Linux x86_64 ELF")
    else:
        app = destination.parent
        data = (app / "MacOS/fd2").read_bytes()
        if data[:4] != b"\xca\xfe\xba\xbe":
            raise ValueError("不是 macOS universal Mach-O")
        count = struct.unpack_from(">I", data, 4)[0]
        cpus = {struct.unpack_from(">I", data, 8 + index * 20)[0] for index in range(count)}
        if cpus != {0x1000007, 0x100000c}:
            raise ValueError("macOS 必須同時包含 x86_64／arm64")
        info = plistlib.loads((app / "Info.plist").read_bytes())
        if info.get("FD2ReleaseVersion") != version():
            raise ValueError("macOS bundle 完整版號不符")
    return doc


def make_zip(source, archive):
    archive.parent.mkdir(parents=True, exist_ok=True)
    if archive.exists():
        raise ValueError("不覆寫既有封包")
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as output:
        timestamp = datetime.datetime.strptime(version()[-8:], "%Y%m%d").timetuple()[:6]
        for path in sorted(source.rglob("*")):
            if path.is_file():
                item = zipfile.ZipInfo(path.relative_to(source.parent).as_posix(), timestamp)
                item.create_system = 3
                item.external_attr = (stat.S_IFREG | stat.S_IMODE(path.stat().st_mode)) << 16
                item.compress_type = zipfile.ZIP_DEFLATED
                output.writestr(item, path.read_bytes(), compresslevel=9)
    with zipfile.ZipFile(archive) as zipped:
        if zipped.testzip() is not None:
            raise ValueError("ZIP CRC 錯誤")
        for item in zipped.infolist():
            if not item.filename.isascii() and not item.flag_bits & 0x800:
                raise ValueError("非ASCII ZIP名稱缺少UTF-8旗標")


def elf_build_id(path):
    """ELF 的 GNU build ID（readelf -n）。patchelf 改 RUNPATH 不會動它，用來認出被 linuxdeploy 改過的同一個共享庫。"""
    match = re.search(r"Build ID: ([0-9a-f]+)", subprocess.check_output(["readelf", "-n", str(path)], text=True))
    if match is None:
        raise ValueError(f"{path} 沒有 GNU build ID")
    return match.group(1)


def system_licenses(appdir):
    """AppDir 內由 linuxdeploy 帶進去的系統函式庫，逐一收 Debian 套件的授權文字（需 dpkg，容器內執行）。

    `OLD_LIBS/manifest.json` 列的共享庫（取自 Debian 12）不問建置系統的 dpkg，授權文字用同一個目錄裡那個套件版本的
    copyright。身分分兩段核對：映像內原檔的 SHA-256 必須等於 manifest；linuxdeploy 會把 AppDir 那一份的 RUNPATH 改成
    $ORIGIN，檔案雜湊因此不同，所以 AppDir 那一份比 GNU build ID（patchelf 不改）。任一段不符就失敗，不退回 dpkg。
    """
    libs = sorted(p for p in (appdir / "usr/lib").rglob("*") if p.is_file() and ".so" in p.name)
    old = json.loads((OLD_LIBS / "manifest.json").read_text(encoding="utf-8")) if OLD_LIBS.is_dir() else {}
    owners = {}
    pinned = {}
    for lib in libs:
        name = lib.name
        if name in old:
            entry = old[name]
            pristine = OLD_LIBS / name
            if sha(pristine) != entry["sha256"]:
                raise ValueError(f"{pristine} 的 SHA-256 是 {sha(pristine)}，manifest 記 {entry['sha256']}")
            build_id = elf_build_id(pristine)
            if elf_build_id(lib) != build_id:
                raise ValueError(f"{name} 應取自 {entry['distribution']}（build ID {build_id}），AppDir 內的是 {elf_build_id(lib)}")
            pinned.setdefault(entry["package"], {
                "version": entry["version"], "distribution": entry["distribution"], "copyright": entry["copyright"],
                "libraries": [], "source_sha256": {}, "build_id": {}})
            pinned[entry["package"]]["libraries"].append(name)
            pinned[entry["package"]]["source_sha256"][name] = entry["sha256"]
            pinned[entry["package"]]["build_id"][name] = build_id
            continue
        owner = None
        for candidate in (f"/usr/lib/x86_64-linux-gnu/{name}", f"/lib/x86_64-linux-gnu/{name}", f"*/{name}"):
            result = subprocess.run(["dpkg", "-S", candidate], capture_output=True, text=True)
            if result.returncode == 0 and result.stdout.strip():
                owner = sorted({line.split(":")[0] for line in result.stdout.splitlines() if ":" in line})[0]
                break
        if owner is None:
            raise ValueError(f"找不到 {name} 所屬的 Debian 套件，無法附授權文字")
        owners.setdefault(owner, []).append(name)
    target = appdir / "third-party/system"
    target.mkdir(parents=True, exist_ok=True)
    overlap = set(owners) & set(pinned)
    if overlap:
        raise ValueError(f"同一個套件同時取自建置系統與 {OLD_LIBS}：{', '.join(sorted(overlap))}")
    for package in sorted(owners):
        copyright_file = Path("/usr/share/doc") / package / "copyright"
        if not copyright_file.is_file():
            raise ValueError(f"{package} 缺少 /usr/share/doc/{package}/copyright")
        shutil.copyfile(copyright_file, target / f"{package}-copyright")
    for package, entry in sorted(pinned.items()):
        shutil.copyfile(OLD_LIBS / entry["copyright"], target / f"{package}-copyright")
    write_json(target / "system-libraries.json", {
        "note": "linuxdeploy 帶進 AppImage 的系統函式庫與所屬 Debian 套件；授權文字是各套件的 copyright 檔。"
                "pinned 是不取自建置系統、改用較舊發行版的套件",
        "packages": {package: sorted(names) for package, names in sorted(owners.items())},
        "pinned": {package: {**entry, "libraries": sorted(entry["libraries"])} for package, entry in sorted(pinned.items())}})
    labels = sorted(owners) + ["{}（{} {}）".format(p, e["distribution"], e["version"]) for p, e in sorted(pinned.items())]
    print(f"系統函式庫 {len(libs)} 個，所屬 Debian 套件 {len(labels)} 個：{', '.join(labels)}")


# 本機交叉建置的 macOS 無法在 Linux 執行，只能做 Mach-O／bundle 靜態檢查；
# 收據以不同狀態標示，不冒充原生自檢。
STATIC_PASS = "FD2 {} macOS 靜態檢查通過"


def builder():
    value = os.environ.get("FD2_RELEASE_BUILDER", "github-actions")
    if value not in ("github-actions", "local-docker"):
        raise ValueError("FD2_RELEASE_BUILDER 只接受 github-actions 或 local-docker")
    return value


def attest(destination, platform, archive, log, static=False):
    doc = verify(destination, platform)
    text = log.read_text(encoding="utf-8")
    if static:
        if platform != "macos-universal" or builder() != "local-docker":
            raise ValueError("只有本機交叉建置的 macOS 可用靜態收據")
        if STATIC_PASS.format(version()) not in text:
            raise ValueError("缺少本版本 macOS 靜態檢查成功紀錄")
        status, check = "static-verified", ("osxcross cross-build; static Mach-O/bundle checks; "
                                            "native self-check not run")
    else:
        if f"FD2 {version()} 封裝自我檢查通過" not in text:
            raise ValueError("缺少本版本原生封包自檢成功紀錄")
        status, check = "passed", "native-package-self-check; not physical desktop acceptance"
        if builder() == "local-docker" and platform == "windows-x86_64":
            check = "wine-package-self-check; not native Windows or physical desktop acceptance"
    report = {"version": version(), "source_commit": commit(), "source_dirty": source_dirty(),
              "engine": ENGINE, "rustc": rustc_version(), "platform": platform,
              "status": status, "distribution": "engine-only", "builder": builder(),
              "check": check,
              "log_sha256": sha(log), "package": archive.name,
              "size": archive.stat().st_size, "sha256": sha(archive),
              "public_asset_count": len(doc["assets"])}
    write_json(archive.parent / f"{platform}-smoke.json", report)
    archive.with_suffix(archive.suffix + ".sha256").write_text(
        f"{sha(archive)}  {archive.name}\n", encoding="ascii")


def collect(downloads, output, allow_static=(), allow_dirty=False):
    output.mkdir(parents=True, exist_ok=True)
    reports = []
    for platform in PLATFORMS:
        matches = list(downloads.rglob(f"{platform}-smoke.json"))
        if len(matches) != 1:
            raise ValueError(f"{platform} 收據缺少或重複")
        report = json.loads(matches[0].read_text(encoding="utf-8"))
        statuses = {"passed"} | ({"static-verified"} if platform in allow_static else set())
        if (report["version"], report["source_commit"], report["distribution"],
                report["platform"], report["engine"]) != (version(), commit(), "engine-only", platform, ENGINE) or \
                report["status"] not in statuses:
            raise ValueError(f"{platform} 收據來源或狀態不符")
        if report["source_dirty"] and not allow_dirty:
            raise ValueError(f"{platform} 收據的原始碼有未提交變更；提交後重建，或明確加 --allow-dirty")
        suffix = ".AppImage" if platform.startswith("linux") else ".zip"
        expected = f"FD2-{version()}-{platform}{suffix}"
        if report["package"] != expected:
            raise ValueError("封包名稱不符")
        package = matches[0].parent / expected
        if sha(package) != report["sha256"] or package.stat().st_size != report["size"]:
            raise ValueError("封包雜湊或大小不符")
        shutil.copyfile(package, output / expected)
        shutil.copymode(package, output / expected)
        reports.append(report)
    write_json(output / "SHA256SUMS.json", {
        "version": version(), "source_commit": commit(),
        "files": [{"file": r["package"], "size": r["size"], "sha256": r["sha256"]} for r in reports]})
    limitations = ["Rust 改寫版 R7 平台打包，R8 切換前尚未宣稱可玩",
                   "實體桌面輸入／音訊未驗；Windows／macOS未簽署，macOS未公證",
                   "引擎包需玩家自備完整合法分離素材；現有單一匯入工具不產生全包"]
    if any(r["source_dirty"] for r in reports):
        limitations.append("原始碼有未提交變更：source_commit 只指出基底提交，不能代表包內容")
    if any(r.get("builder") == "local-docker" for r in reports):
        limitations.append("本機Docker建置：Windows自檢在Wine執行，macOS以osxcross交叉建置且只做靜態檢查")
    write_json(output / "VALIDATION.json", {
        "version": version(), "source_commit": commit(), "engine": ENGINE,
        "platforms": reports, "limitations": limitations})


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    if sys.argv[1:] == ["linux-glibc-min"]:
        print(LINUX_GLIBC_MIN)
        return
    parser.add_argument("command", choices=("stage", "verify", "zip", "attest", "collect", "system-licenses"))
    parser.add_argument("source", type=Path)
    parser.add_argument("--platform", choices=PLATFORMS)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--log", type=Path)
    parser.add_argument("--static", action="store_true", help="attest：本機交叉建置的 macOS 靜態收據")
    parser.add_argument("--allow-static", action="append", default=[], choices=PLATFORMS,
                        help="collect：接受該平台的靜態收據")
    parser.add_argument("--allow-dirty", action="store_true", help="collect：接受原始碼有未提交變更的收據")
    args = parser.parse_args()
    version()
    if args.command == "stage":
        stage(args.source, args.platform)
    elif args.command == "verify":
        verify(args.source, args.platform)
    elif args.command == "zip":
        make_zip(args.source, args.output)
    elif args.command == "attest":
        attest(args.source, args.platform, args.output, args.log, args.static)
    elif args.command == "system-licenses":
        system_licenses(args.source)
    else:
        collect(args.source, args.output, tuple(args.allow_static), args.allow_dirty)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""以同來源三平台引擎與本機合法素材組裝完整版，可附已登錄HD1。"""
from __future__ import annotations

import argparse
import calendar
from datetime import datetime
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from validate_separated_asset_pack import validate


def sha(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as stream:
        for block in iter(lambda: stream.read(1048576), b''):
            h.update(block)
    return h.hexdigest()


def dump(path, value):
    Path(path).write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')


def owned(path):
    path = Path(path)
    assert path.stat().st_uid == os.getuid(), f'輸出擁有權不符：{path}'


def extract_zip(path, destination):
    with zipfile.ZipFile(path) as archive:
        assert archive.testzip() is None
        for entry in archive.infolist():
            relative = Path(entry.filename)
            assert not relative.is_absolute() and '..' not in relative.parts
            target = destination / relative
            if entry.is_dir():
                target.mkdir(parents=True, exist_ok=True)
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(archive.read(entry))
                target.chmod((entry.external_attr >> 16) & 0o777 or 0o644)
    return next(destination.iterdir())


def copy_runtime(source, target):
    for path in sorted(source.rglob('*')):
        if path.is_file() and not path.name.endswith(('.bak', '.tmp')):
            # HD原稿與成品由catalog白名單另行同步；不收runtime目錄裡的候選圖。
            if path.relative_to(source).parts[:2] == ('themes', 'modern') and path.suffix.lower() == '.png':
                continue
            dest = target / path.relative_to(source)
            # The immutable release supplies the authoritative public scripts.
            if dest.exists():
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)


def install_modern_runtime(repo, source, target):
    catalog = repo / 'remake/assets/themes/modern/catalog.json'
    if not source.is_dir() or not (source / 'catalog.json').is_file():
        raise ValueError('HD1私人素材來源不存在')
    if (source / 'catalog.json').read_bytes() != catalog.read_bytes():
        raise ValueError('HD1私人清冊與正式來源不同')
    destination = target / 'modern'
    subprocess.run([sys.executable, str(repo / 'tools/sync_modern_theme_private.py'),
                    '--catalog', str(catalog), '--source', str(source),
                    '--destination', str(destination)], check=True)
    if (destination / 'catalog.json').read_bytes() != catalog.read_bytes():
        raise ValueError('HD1封包清冊不同')
    return {'catalog_sha256': sha(catalog),
            'source_manifest_sha256': sha(source / 'private-manifest.json'),
            'pack_manifest_sha256': sha(destination / 'private-manifest.json')}


def install_cjk_font(target, source, license_path, serif_source, heavy_source):
    if not all(p.is_file() for p in (source, license_path, serif_source, heavy_source)):
        raise ValueError('HD1需要可攜Noto中文字型與授權全文')
    fonts = target / 'assets/fonts'
    fonts.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, fonts / 'cjk.ttc')
    hd_fonts = []
    for origin, name in [(serif_source, 'hd-serif.ttc'), (heavy_source, 'hd-serif-heavy.ttc')]:
        shutil.copyfile(origin, fonts / name)
        hd_fonts.append({'file': 'assets/fonts/' + name, 'sha256': sha(origin)})
    notices = target / 'third-party/noto-cjk'
    notices.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(license_path, notices / 'copyright')
    return {'file': 'assets/fonts/cjk.ttc', 'sha256': sha(source), 'hd_fonts': hd_fonts,
            'license': 'third-party/noto-cjk/copyright', 'license_sha256': sha(license_path)}


def write_zip(root, output, version, resume=False):
    assert not output.exists() or resume, f'禁止覆寫：{output}'
    if not output.exists():
        with zipfile.ZipFile(output, 'w', zipfile.ZIP_DEFLATED, compresslevel=6) as z:
            for path in sorted(root.rglob('*')):
                if not path.is_file():
                    continue
                date = datetime.strptime(version.rsplit('-', 1)[1], '%Y%m%d')
                entry = zipfile.ZipInfo((Path(root.name) / path.relative_to(root)).as_posix(), (date.year, date.month, date.day, 0, 0, 0))
                entry.create_system = 3
                entry.external_attr = (stat.S_IFREG | (path.stat().st_mode & 0o777)) << 16
                entry.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(entry, path.read_bytes())
    with zipfile.ZipFile(output) as z:
        assert z.testzip() is None
        expected = {(Path(root.name) / p.relative_to(root)).as_posix() for p in root.rglob('*') if p.is_file()}
        assert len(z.namelist()) == len(expected) and set(z.namelist()) == expected, 'ZIP檔案清單不符'
        for path in root.rglob('*'):
            if path.is_file():
                name = (Path(root.name) / path.relative_to(root)).as_posix()
                assert hashlib.sha256(z.read(name)).hexdigest() == sha(path), name


def finalize_local(release, version):
    """核對五個本機測試包，不附推廣片。"""
    out = release / 'full-local'
    manifest = json.loads((release / 'SHA256SUMS.json').read_text())
    desktop = json.loads((out / 'VALIDATION.json').read_text())
    assert manifest['version'] == desktop['version'] == version and desktop['hd']
    assert manifest['source_commit'] == desktop['engine_source_commit']
    checks = {'content': 'smoke/full-local-content.json', 'linux': 'smoke/linux-full-local-selfcheck.json'}
    checks['windows'] = 'smoke/windows-full-local-selfcheck.json'
    for key, path in checks.items():
        check = json.loads((release / path).read_text())
        assert check['version'] == version
        assert check['status'] == ('STATIC-CONTENT-PASSED' if key == 'content' else 'PASS')
        if key != 'content':
            assert check['package'] in desktop['packages'] and key in check['package']['path']
    for row in manifest['files']:
        path = release / 'patch' / row['file']
        assert path.stat().st_size == row['size'] and sha(path) == row['sha256']
        row['path'] = path.relative_to(release).as_posix()
    packages = desktop['packages']
    assert len(manifest['files']) == len(packages) == 3
    for target in ('web', 'android-arm64'):
        path = out / f'FD2-{version}-{target}-full-local.zip'
        digest, name = path.with_suffix('.zip.sha256').read_text().split()
        assert name == path.name
        packages.append(dict(path=path.relative_to(release).as_posix(), bytes=path.stat().st_size, sha256=digest))
    for row in packages:
        path = release / row['path']
        assert path.stat().st_size == row['bytes'] and sha(path) == row['sha256'], path
    manifest.update(full_local=packages, source_dirty=desktop['source_dirty'],
                    local_only=['full-local/'], validation=checks)
    dump(out / 'SHA256SUMS.json', dict(version=version, public_distribution=False, files=packages))
    dump(release / 'SHA256SUMS.json', manifest)
    print(json.dumps(packages))


def finalize(release, version, promo_release=None):
    """Freeze validated local deliverables without changing native CI inputs.

    promo_release 指向沿用推廣片的較早交付目錄；本版沒有重錄影片時使用。
    """
    manifest = json.loads((release / 'SHA256SUMS.json').read_text())
    full = json.loads((release / 'full-local/VALIDATION.json').read_text())
    content = json.loads((release / 'smoke/full-local-content.json').read_text())
    linux = json.loads((release / 'smoke/linux-full-local-selfcheck.json').read_text())
    promo_root = (promo_release or release) / 'promo'
    assert promo_release is None or not (release / 'promo').exists(), '本版已有promo，不可另指沿用來源'
    promo = json.loads((promo_root / 'VALIDATION.json').read_text())
    visual = json.loads((promo_root / 'VISUAL-REVIEW.json').read_text())
    promo_version = promo_release.name if promo_release else version
    assert manifest['version'] == full['version'] == version and promo['version'] == promo_version
    assert manifest['source_commit'] == full['engine_source_commit']
    assert content['status'] == 'STATIC-CONTENT-PASSED' and linux['status'] == 'PASS'
    assert promo['status'] == 'PASS-TECHNICAL' and visual['status'] == 'PASS-SAMPLED'
    assert visual['movie_sha256'] == promo['movie']['sha256']
    assert len(manifest['files']) == 3 and len(full['packages']) == 3
    for row in manifest['files']:
        path = release / 'patch' / row['file']
        assert path.stat().st_size == row['size'] and sha(path) == row['sha256']
        row['path'] = path.relative_to(release).as_posix()
    for row in full['packages']:
        path = release / row['path']
        assert path.stat().st_size == row['bytes'] and sha(path) == row['sha256']
    movie = promo['movie']
    path = promo_root / movie['file']
    assert path.stat().st_size == movie['bytes'] and sha(path) == movie['sha256']
    promo_prefix = '' if promo_release is None else f'../{promo_version}/'
    manifest.update(
        full_local=full['packages'],
        promo=dict(movie, path=promo_prefix + path.relative_to(promo_root.parent).as_posix(),
                   version=promo_version),
        local_only=['full-local/'] + (['promo/'] if promo_release is None else []),
        validation={'content': 'smoke/full-local-content.json',
                    'linux': 'smoke/linux-full-local-selfcheck.json',
                    'promo': promo_prefix + 'promo/VALIDATION.json',
                    'visual': promo_prefix + 'promo/VISUAL-REVIEW.json'},
    )
    dump(release / 'SHA256SUMS.json', manifest)
    print(json.dumps({'version': version, 'native_inputs': 3, 'full_packages': 3,
                      'promo_sha256': movie['sha256'], 'status': 'PASS-SCOPED'}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['stage', 'package', 'finalize', 'finalize-local'])
    parser.add_argument('--resume', action='store_true', help='只接續尚無VALIDATION的封包工作；既有ZIP逐檔核對，不覆寫')
    parser.add_argument('--version', default=(Path(__file__).resolve().parents[1] / 'VERSION').read_text().strip())
    parser.add_argument('--original-pack', type=Path)
    parser.add_argument('--modern-pack', type=Path)
    parser.add_argument('--cjk-font', type=Path, default=Path('/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc'))
    parser.add_argument('--hd-serif-font', type=Path, default=Path('/usr/share/fonts/opentype/noto/NotoSerifCJK-SemiBold.ttc'))
    parser.add_argument('--hd-heavy-font', type=Path, default=Path('/usr/share/fonts/opentype/noto/NotoSerifCJK-Black.ttc'))
    parser.add_argument('--cjk-license', type=Path, default=Path('/usr/share/doc/fonts-noto-cjk/copyright'))
    parser.add_argument('--promo-version', help='finalize：沿用較早交付版本的推廣片（本版未重錄時）')
    parser.add_argument('--engine', choices=['go', 'rust'], default='go',
                        help='stage：引擎包來源。rust 為 Rust／Bevy 改寫版（v.2 起），說明文字與限制依該版現況')
    args = parser.parse_args()
    assert Path('/.dockerenv').exists(), '只在 Docker 內執行'
    repo = Path(__file__).resolve().parents[1]
    version = args.version
    assert re.fullmatch(r'v\.[0-9]+\.[0-9]+\.[0-9]+-[0-9]{8}', version), version
    datetime.strptime(version.rsplit('-', 1)[1], '%Y%m%d')
    assert version == (repo / 'VERSION').read_text().strip()
    release = repo / 'dist-all' / version
    work = repo / 'work' / ('full-local-' + version)
    owned(repo / 'work'); owned(release)
    if args.action == 'finalize-local':
        finalize_local(release, version)
        return
    if args.action == 'finalize':
        promo_release = None
        if args.promo_version:
            assert re.fullmatch(r'v\.[0-9]+\.[0-9]+\.[0-9]+-[0-9]{8}', args.promo_version), args.promo_version
            assert args.promo_version != version
            promo_release = repo / 'dist-all' / args.promo_version
        finalize(release, version, promo_release)
        return
    if args.action == 'stage':
        assert not work.exists(), '已有 staging，先核對，不自動覆寫'
        pack = args.original_pack or repo / 'remake/generated-assets/fd2-original-b97caf22'
        modern = args.modern_pack
        runtime = repo / 'remake/assets'
        errors = validate(pack / 'manifest.json', repo / 'org_game/炎龍騎士團/FLAME2', runtime, repo / 'docs/data/fd2-source-resource-coverage-summary.json')
        assert not errors, errors[:20]
        work.mkdir()
        source = json.loads((release / 'SHA256SUMS.json').read_text())
        for entry in source['files']:
            original = release / 'patch' / entry['file']
            assert original.stat().st_size == entry['size'] and sha(original) == entry['sha256'], original
        # Public release hashes are immutable inputs, also checked independently before this tool.
        dump(work / 'public-manifest.json', source)
        inputs = []
        for path in sorted((release / 'patch').iterdir()):
            inputs.append({'name': path.name, 'bytes': path.stat().st_size, 'sha256': sha(path)})
        linux = work / 'linux/AppDir'
        linux.parent.mkdir()
        appimage = next((release / 'patch').glob('*linux*.AppImage'))
        subprocess.run([str(appimage), '--appimage-extract'], cwd=linux.parent, check=True, stdout=subprocess.DEVNULL)
        (linux.parent / 'squashfs-root').rename(linux)
        win = extract_zip(next((release / 'patch').glob('*windows*.zip')), work / 'windows')
        mac = extract_zip(next((release / 'patch').glob('*macos*.zip')), work / 'macos')
        mac_full = mac.with_name(f'FD2-{version}-macos-universal-full-local')
        mac.rename(mac_full)
        mac = mac_full
        engine = work / 'windows' / (f'FD2-{version}-windows-x86_64-full-local')
        win.rename(engine)
        # Keep engine assets and separated original assets in their own namespaces.
        mac_resources = mac / 'FD2.app/Contents/Resources'
        for target in [linux, engine, mac_resources]:
            public_hashes = {p.relative_to(target / 'assets'): sha(p) for p in (target / 'assets').rglob('*') if p.is_file()}
            copy_runtime(runtime, target / 'assets')
            for relative, expected in public_hashes.items():
                assert sha(target / 'assets' / relative) == expected, f'公開素材覆蓋漂移：{relative}'
            shutil.copytree(pack, target / 'pack')
        modern_info, font_info = None, None
        if modern is not None:
            for target in [linux, engine, mac_resources]:
                info = install_modern_runtime(repo, modern, target)
                font = install_cjk_font(target, args.cjk_font, args.cjk_license, args.hd_serif_font, args.hd_heavy_font)
                if modern_info is not None and (info != modern_info or font != font_info):
                    raise ValueError('三平台HD1清冊或字型不同')
                modern_info, font_info = info, font
        linux_binary = linux / 'usr/bin/fd2'
        win_binary = engine / 'fd2.exe'
        mac_binary = mac / 'FD2.app/Contents/MacOS/fd2'
        binaries = {'linux': sha(linux_binary), 'windows': sha(win_binary), 'macos': sha(mac_binary)}
        app_run = (linux / 'AppRun').read_text()
        app_run = app_run.replace('exec "${APPDIR}/usr/bin/fd2"', 'export FD2_ASSET_PACK="${APPDIR}/pack"\nexec "${APPDIR}/usr/bin/fd2"')
        if modern is not None:
            app_run = app_run.replace('exec "${APPDIR}/usr/bin/fd2"', 'export FD2_MODERN_THEME_PACK="${APPDIR}/modern"\nexec "${APPDIR}/usr/bin/fd2"')
        (linux / 'AppRun').write_text(app_run); (linux / 'AppRun').chmod(0o755)
        bat = '@echo off\r\nset "FD2_ASSET_PACK=%~dp0pack"\r\n"%~dp0fd2.exe" %*\r\n'
        if modern is not None:
            bat = bat.replace('"%~dp0fd2.exe" %*', 'set "FD2_MODERN_THEME_PACK=%~dp0modern"\r\n"%~dp0fd2.exe" %*')
        (engine / '開始遊戲.bat').write_bytes(bat.encode('utf-8'))
        mac_binary.rename(mac_binary.with_name('fd2-engine'))
        mac_binary.write_text('#!/bin/sh\nset -eu\nhere=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)\nexport FD2_ASSET_PACK="$here/../Resources/pack"\nexec "$here/fd2-engine" "$@"\n')
        if modern is not None:
            mac_binary.write_text(mac_binary.read_text().replace('exec "$here/fd2-engine"', 'export FD2_MODERN_THEME_PACK="$here/../Resources/modern"\nexec "$here/fd2-engine"'))
        mac_binary.chmod(0o755)
        metadata = {'schema_version': 1, 'kind': 'fd2-local-full-non-hd', 'version': version, 'engine_source_commit': source['source_commit'], 'public_distribution': False, 'theme': 'faithful-original-pixel-art', 'hd': False, 'asset_pack_manifest_sha256': sha(pack / 'manifest.json'), 'public_inputs': inputs, 'engine_binary_sha256': binaries, 'save_location': '$XDG_DATA_HOME/fd2_re or ~/.local/share/fd2_re', 'limits': ['Windows／macOS完整包尚未實機驗收，同來源引擎已通過原生CI自檢。', 'Windows／macOS未簽署，macOS未公證。', '30章為受控流程抽樣，並非所有分支或自然難度驗收。']}
        text = f'炎龍騎士團 2 重製 {version} 本機完整版\n\n本包已含完整合法來源的分離素材，採原版像素風格，尚未 HD。\n只供原版合法持有者本機使用，不得公開上傳或再散布。\n\nWindows：解壓整個資料夾後執行「開始遊戲.bat」。\nmacOS：解壓後開啟 FD2.app。尚未簽署或公證。\nLinux：執行完整包 AppImage；無 FUSE 時加 --appimage-extract-and-run。\n存檔與設定：$XDG_DATA_HOME/fd2_re；未設定時為家目錄的 .local/share/fd2_re。\n\n方向鍵移動，Enter／Space 確認，Esc 返回。F5 快存，F9 快讀。\n戰鬥中我方待機時，F5會保存整個戰場，F9回到同一回合；戰鬥選單的存檔也一樣。\n每次執行會在存檔資料夾寫入fd2-run.log（前一次為fd2-run.prev.log），當機或存讀檔失敗時請附上。\n使用全新設定時是原版忠實主題；沿用舊設定請確認沒有選擇現代主題。\n引擎授權見 LICENSE；原版素材不適用引擎授權。\n'
        if modern is not None:
            metadata.update(kind='fd2-local-full-hd1', theme='faithful-original-and-hd1', hd=True,
                            modern=modern_info, portable_cjk_font=font_info)
            text = text.replace('採原版像素風格，尚未 HD。', '包含原版像素與HD1素材、介面及完整工具列。')
            text = text.replace('使用全新設定時是原版忠實主題；沿用舊設定請確認沒有選擇現代主題。',
                                'F2切換原版／HD美術，F11獨立切換介面。滑鼠移至頂端可開啟工具列。\n兩套音源、四語與中文字型已隨包附上，不需開發機系統字型。\n能力設定每次須三次確認，可逐人調整能力、升級成長與有命中骰的特技，並調整敵軍五項強度。\n自訂規則隨進度保存；移動原生FD2.SAV時請一併保留相鄰的.fd2-options.json附檔。\n全新設定維持原版預設；既有美術與介面偏好繼續保存。')
            text += '\nHD貼圖預設均衡，可在完整／均衡／輕量之間切換。\n點工具列速度格，分別設定遊戲速度與戰鬥動畫速度。戰鬥可跟隨或獨立指定1～4倍，音樂與音效維持原速。\n遊戲結束後再開啟，畫質與速度偏好會保留。\nWindows實機60fps與各平台人工試玩依實際驗收紀錄，不以設定倍率代替幀率。\n'
        if args.engine == 'rust':
            report = json.loads((release / 'smoke/VALIDATION.json').read_text())
            assert report['version'] == version and report['source_commit'] == source['source_commit']
            metadata['source_dirty'] = any(row['source_dirty'] for row in report['platforms'])
            stage = 'release' if version == 'v.2.0.2-20261217' else 'prerelease-human-acceptance'
            metadata.update(engine='rust-bevy', release_stage=stage, limits=[
                'GPU、音訊、HD 畫面與 Windows 實機仍待人工驗收，R8 尚未切換。',
                # 本機建置的來源提交不一定跑過原生 CI；只寫本機實際做過的檢查。
                'Windows 與 macOS 完整包尚未實機驗收。各平台引擎的建置環境與自檢範圍見 smoke/VALIDATION.json。',
                'Windows／macOS未簽署，macOS未公證。',
                '既有 30 章受控流程重播未涵蓋所有分支與自然難度，本版仍待完整回歸。',
                'HD 地圖與大型戰鬥可切換三段畫質。實機幀率仍待驗收。'])
            text = text.replace(f'炎龍騎士團 2 重製 {version} 本機完整版\n',
                                f'炎龍騎士團 2 重製 {version} 本機完整版（Rust／Bevy 改寫版）\n\n'
                                '實機 GPU、音訊、HD 畫面及 Windows 穩定性仍待驗收。\n')
            if stage == 'release':
                text = text.replace('執行「開始遊戲.bat」', '執行 fd2.exe 或「開始遊戲.bat」')
            text = text.replace('每次執行會在存檔資料夾寫入fd2-run.log', 'Windows 預設在存檔資料夾寫入 fd2-run.log')
            # Rust 版把美術、介面等設定移到工具列（使用者 2026-11-22 定案），F2／F11 不再是快捷鍵。
            text = text.replace('F2切換原版／HD美術，F11獨立切換介面。滑鼠移至頂端可開啟工具列。',
                                '滑鼠移至畫面頂端開啟工具列，切換原版／HD美術與介面；本版的F2／F11不再是快捷鍵。')
        for target in [linux, engine, mac_resources]:
            dump(target / 'FD2-LOCAL-FULL.json', metadata)
            (target / '完整包說明.txt').write_bytes(('\ufeff' + text.replace('\n', '\r\n')).encode('utf-8'))
            (target / 'README.txt').write_bytes(('\ufeff' + text.replace('\n', '\r\n')).encode('utf-8'))
        asset_rows = []
        for kind in ['assets', 'pack'] + (['modern'] if modern is not None else []):
            for path in sorted((linux / kind).rglob('*')):
                if path.is_file():
                    asset_rows.append({'path': path.relative_to(linux).as_posix(), 'bytes': path.stat().st_size, 'sha256': sha(path)})
        asset_document = {'schema_version': 1, 'common': asset_rows, 'platform_overrides': {}}
        for platform, target in [('windows', engine), ('macos', mac_resources)]:
            overrides = []
            for row in asset_rows:
                file = target / row['path']
                actual = sha(file)
                if actual == row['sha256']:
                    continue
                base = (linux / row['path']).read_bytes()
                raw = file.read_bytes()
                assert base.replace(b'\r\n', b'\n') == raw.replace(b'\r\n', b'\n'), file
                raw.decode('utf-8')
                overrides.append({'path': row['path'], 'bytes': len(raw), 'sha256': actual, 'reason': 'native_release_crlf_only'})
            asset_document['platform_overrides'][platform] = overrides
        dump(work / 'asset-files.json', asset_document)
        metadata['asset_file_count'] = len(asset_rows)
        metadata['asset_files_manifest_sha256'] = sha(work / 'asset-files.json')
        metadata['public_platform_crlf_overrides'] = {key: len(value) for key, value in asset_document['platform_overrides'].items()}
        metadata['staging'] = {'linux': str(linux.relative_to(repo)), 'windows': str(engine.relative_to(repo)), 'macos': str(mac.relative_to(repo))}
        for target in [linux, engine, mac_resources]:
            dump(target / 'FD2-LOCAL-FULL.json', metadata)
        dump(work / 'staging.json', metadata)
        print(json.dumps({'staged': metadata['staging'], 'asset_files': len(asset_rows), 'asset_bytes': sum(r['bytes'] for r in asset_rows)}))
        return
    metadata = json.loads((work / 'staging.json').read_text())
    asset_document = json.loads((work / 'asset-files.json').read_text())
    rows = asset_document['common']
    for platform, relative in metadata['staging'].items():
        root = repo / relative
        if platform == 'macos':
            root = root / 'FD2.app/Contents/Resources'
        if metadata.get('hd'):
            font = metadata['portable_cjk_font']
            assert sha(root / 'assets/fonts/cjk.ttc') == font['sha256']
            for hd_font in font.get('hd_fonts', []):
                assert sha(root / hd_font['file']) == hd_font['sha256']
            assert sha(root / 'third-party/noto-cjk/copyright') == font['license_sha256']
        overrides = {row['path']: row for row in asset_document['platform_overrides'].get(platform, [])}
        for common in rows:
            row = overrides.get(common['path'], common)
            path = root / row['path']
            assert path.stat().st_size == row['bytes'] and sha(path) == row['sha256'], path
    out = release / 'full-local'
    if out.exists():
        assert args.resume and not (out / 'VALIDATION.json').exists(), '正式完整版已存在，禁止覆寫'
        allowed = {f'FD2-{version}-{platform}-{arch}-full-local.zip' for platform,arch in [('windows','x86_64'),('macos','universal')]}
        companions = {f'FD2-{version}-{target}-full-local' for target in ('web', 'android-arm64')}
        allowed.update(name + suffix for name in companions for suffix in ('.zip', '.zip.sha256'))
        for p in out.iterdir():
            assert not p.is_symlink() and (
                (p.is_file() and p.name in allowed) or (p.is_dir() and p.name in companions)
            ), f'不接受未知或已完成的接續輸出 {p}'
        owned(out)
    else:
        out.mkdir()
    packages = []
    for platform, arch in [('windows', 'x86_64'), ('macos', 'universal')]:
        root = repo / metadata['staging'][platform]
        output = out / f'FD2-{version}-{platform}-{arch}-full-local.zip'
        print(f'驗證及封裝 {platform}', flush=True)
        write_zip(root, output, version, resume=args.resume)
        packages.append({'path': output.relative_to(release).as_posix(), 'bytes': output.stat().st_size, 'sha256': sha(output)})
        print(f'{platform} ZIP逐檔驗證通過', flush=True)
    output = out / f'FD2-{version}-linux-x86_64-full-local.AppImage'
    epoch = calendar.timegm(datetime.strptime(version.rsplit('-', 1)[1], '%Y%m%d').timetuple())
    environment = dict(os.environ, ARCH='x86_64', APPIMAGE_EXTRACT_AND_RUN='1', SOURCE_DATE_EPOCH=str(epoch))
    subprocess.run(['/opt/appimage-tools/appimagetool.AppImage', '--runtime-file', '/opt/appimage-tools/runtime-x86_64', '--mksquashfs-opt', '-processors', '--mksquashfs-opt', '2', str(repo / metadata['staging']['linux']), str(output)], env=environment, check=True)
    output.chmod(0o755)
    packages.append({'path': output.relative_to(release).as_posix(), 'bytes': output.stat().st_size, 'sha256': sha(output)})
    metadata['packages'] = packages
    dump(out / 'VALIDATION.json', metadata)
    shutil.copyfile(work / 'asset-files.json', out / 'ASSET-SHA256.json')
    dump(out / 'SHA256SUMS.json', {'version': version, 'public_distribution': False, 'files': packages})
    print(json.dumps(packages))


if __name__ == '__main__':
    main()

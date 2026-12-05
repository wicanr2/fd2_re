#!/usr/bin/env python3
"""截圖模式（FD2_SHOT_*）的 Go／Rust 比對（只用標準函式庫；由 rust_shot_compare.sh 在容器內執行）。

用法：rust_shot_compare.py <輸出目錄> <案例名稱>...

每個案例目錄 `<輸出目錄>/<案例>/` 內有 go.png、rust.png（可能只有一邊），以及 go.json、rust.json（FD2_SHOT_STATE 的旁車）。
- 圖片：先由 ImageMagick 轉成 8 位元 RGBA 原始位元組（go.rgba、rust.rgba），再逐像素比。印出尺寸、不同像素數、最大通道差、
  不同像素的外框，並列出以 16 像素格聚合的前幾個區塊，供判斷差異是否落在 TTF 字墨內（KNOWN_DIFFERENCES `ttf-raster-coverage`）。
  不遮蔽任何像素。
- 旁車：兩邊 JSON 逐欄比對，列出不同的路徑。

案例名稱以 `reject_` 開頭的是失敗即關閉案例：兩邊都不得留下圖片，也都要以非零碼結束（讀 go.exit、rust.exit）。

旁車的 `/frame` 欄是 Go 的 Update 次數。Ebiten 在 Draw 之前可能多跑幾次 Update（軟體繪製或主機忙碌時），所以 Go 端同一個
案例每次跑可能是 3 或 5。Rust 外殼每次 Update 後緊接一次 Draw，沒有這個不確定性。只有 `/frame` 不同、而且 Go 的值不小於
Rust 的值時，旁車判為 `frame-only`：印出差異，不算失敗。其他欄位的差異一律算失敗。

結束碼：每個案例的圖片逐像素相同、旁車逐欄相同（或 frame-only）為 0，否則 1。
"""
import json
import os
import subprocess
import sys


def to_rgba(png, raw):
    subprocess.run(['convert', png, '-depth', '8', f'RGBA:{raw}'], check=True)


def size_of(png):
    out = subprocess.run(['identify', '-format', '%w %h', png], check=True, capture_output=True, text=True).stdout.split()
    return int(out[0]), int(out[1])


def compare_images(case_dir):
    go, rs = os.path.join(case_dir, 'go.png'), os.path.join(case_dir, 'rust.png')
    if not (os.path.isfile(go) and os.path.isfile(rs)):
        return {'status': 'missing', 'go': os.path.isfile(go), 'rust': os.path.isfile(rs)}
    sg, sr = size_of(go), size_of(rs)
    if sg != sr:
        return {'status': 'size', 'go_size': sg, 'rust_size': sr}
    to_rgba(go, os.path.join(case_dir, 'go.rgba'))
    to_rgba(rs, os.path.join(case_dir, 'rust.rgba'))
    a = open(os.path.join(case_dir, 'go.rgba'), 'rb').read()
    b = open(os.path.join(case_dir, 'rust.rgba'), 'rb').read()
    w, h = sg
    if len(a) != w * h * 4 or len(b) != w * h * 4:
        return {'status': 'raw-length', 'go': len(a), 'rust': len(b)}
    diff = 0
    maxd = 0
    x0 = y0 = 10 ** 9
    x1 = y1 = -1
    tiles = {}
    if a != b:
        for i in range(0, len(a), 4):
            if a[i:i + 4] != b[i:i + 4]:
                diff += 1
                p = i // 4
                x, y = p % w, p // w
                x0, y0, x1, y1 = min(x0, x), min(y0, y), max(x1, x), max(y1, y)
                for k in range(4):
                    d = abs(a[i + k] - b[i + k])
                    if d > maxd:
                        maxd = d
                key = (x // 16, y // 16)
                tiles[key] = tiles.get(key, 0) + 1
    top = sorted(tiles.items(), key=lambda kv: -kv[1])[:8]
    return {
        'status': 'same' if diff == 0 else 'differ',
        'size': [w, h],
        'different_pixels': diff,
        'total_pixels': w * h,
        'max_channel_diff': maxd,
        'bbox': None if diff == 0 else [x0, y0, x1, y1],
        'top_tiles_16px': [[k[0] * 16, k[1] * 16, n] for k, n in top],
    }


def walk(a, b, path, out):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a:
                out.append(f'{path}/{k}: 只有 Rust')
            elif k not in b:
                out.append(f'{path}/{k}: 只有 Go')
            else:
                walk(a[k], b[k], f'{path}/{k}', out)
    elif isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            out.append(f'{path}: 長度 Go {len(a)}、Rust {len(b)}')
        for i, (x, y) in enumerate(zip(a, b)):
            walk(x, y, f'{path}[{i}]', out)
    elif a != b:
        out.append(f'{path}: Go {a!r}、Rust {b!r}')


def compare_trace(case_dir):
    go, rs = os.path.join(case_dir, 'go.json'), os.path.join(case_dir, 'rust.json')
    if not (os.path.isfile(go) and os.path.isfile(rs)):
        return {'status': 'missing', 'go': os.path.isfile(go), 'rust': os.path.isfile(rs)}
    raw_go, raw_rs = open(go, 'rb').read(), open(rs, 'rb').read()
    diffs = []
    jg, jr = json.loads(raw_go), json.loads(raw_rs)
    walk(jg, jr, '', diffs)
    status = 'same' if not diffs else 'differ'
    if len(diffs) == 1 and diffs[0].startswith('/frame:') and jg.get('frame', 0) >= jr.get('frame', 0):
        status = 'frame-only'
    return {'status': status, 'bytes_equal': raw_go == raw_rs, 'differences': diffs[:40]}


def read_exit(case_dir, side):
    try:
        return int(open(os.path.join(case_dir, f'{side}.exit')).read().strip())
    except (OSError, ValueError):
        return None


def compare_reject(case_dir):
    """失敗即關閉案例：兩邊都沒有圖片、都以非零碼結束。"""
    go, rs = os.path.join(case_dir, 'go.png'), os.path.join(case_dir, 'rust.png')
    codes = {'go': read_exit(case_dir, 'go'), 'rust': read_exit(case_dir, 'rust')}
    clean = not os.path.exists(go) and not os.path.exists(rs) and all(c not in (None, 0) for c in codes.values())
    return {'status': 'rejected-both' if clean else 'not-rejected', 'go_png': os.path.exists(go),
            'rust_png': os.path.exists(rs), 'exit': codes}


def main():
    out = sys.argv[1]
    ok = True
    summary = {}
    for case in sys.argv[2:]:
        case_dir = os.path.join(out, case)
        if case.startswith('reject_'):
            result = compare_reject(case_dir)
            summary[case] = {'reject': result}
            ok &= result['status'] == 'rejected-both'
            print(f"[{case}] 失敗即關閉：{result['status']}，圖片 Go {result['go_png']}、Rust {result['rust_png']}，結束碼 {result['exit']}")
            continue
        image = compare_images(case_dir)
        trace = compare_trace(case_dir)
        summary[case] = {'image': image, 'trace': trace}
        ok &= image['status'] == 'same' and trace['status'] in ('same', 'missing', 'frame-only')
        print(f"[{case}] 圖片：{image['status']}", end='')
        if image['status'] in ('same', 'differ'):
            print(f"，{image['different_pixels']}／{image['total_pixels']} 個像素不同，最大通道差 {image['max_channel_diff']}"
                  f"，外框 {image['bbox']}")
            for x, y, n in image['top_tiles_16px']:
                print(f'    16px 區塊 ({x},{y})：{n} 個像素')
        else:
            print(f'：{image}')
        print(f"[{case}] 旁車：{trace['status']}", end='')
        if trace['status'] in ('differ', 'frame-only'):
            print(f"（位元組{'相同' if trace['bytes_equal'] else '不同'}）")
            for line in trace['differences']:
                print(f'    {line}')
        else:
            print('' if trace['status'] == 'same' else f'：{trace}')
    json.dump(summary, open(os.path.join(out, 'summary.json'), 'w'), ensure_ascii=False, indent=1)
    print('全部相同' if ok else '有差異')
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())

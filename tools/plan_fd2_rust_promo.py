#!/usr/bin/env python3
"""以既有推廣片剪輯表為分鏡，換成 Rust 版重錄的畫面，產生 `build_fd2_hd1_promo.py` 用的新剪輯表（2026-12-09）。

分鏡、每幕秒數、字幕與旁白時間軸沿用模板（v.1.1.10 的 EDIT-MANIFEST），只換取材：
- 遊戲畫面幕（`kind == 'game'`）：來源改成 `fd2_record` 的 `video.mkv`（60 fps、1920×1200 全視窗，不裁切），
  起點由該錄影 `marks.jsonl` 的標記（擷取幀序號 ÷ 60）加上剪輯表的位移決定，原速播放；附上同一份錄影的音效軌。
- 能力設定幕（`kind == 'capture'`）：來源改成 Rust 版的靜態擷取 PNG。
- 片頭兩張圖卡的背景：改成 Rust 版的開始選單擷取。
- 與引擎無關的幕（人物卡、片尾圖卡、HD2 概念圖）原樣沿用，來源檔逐一核對雜湊。

路徑是容器內路徑（儲存庫掛在 `/src`）。
"""
import argparse
import hashlib
import json
from pathlib import Path

FPS = 60

# 幕 id → (錄影目錄, 標記, 位移秒數)。位移由逐幕抽格檢視決定，改動時重產剪輯表即可。
CUTS = {
    'opening': ('opening', 'opening-menu-reached', -27.0),
    'start-menu': ('opening', 'opening-menu-reached', 0.0),
    'royal-switch': ('opening', 'royal-hd-hd', -0.5),
    'first-deployment': ('opening', 'first-battle-deployed', 0.0),
    'map-switch': ('opening', 'map-switch-start', 0.0),
    'gaia-original': ('gaia-original', 'scene-start', -0.3),
    'gaia-hd': ('gaia-hd', 'scene-start', -0.3),
    'ares': ('ares', 'scene-start', -0.3),
    # 悠妮的魔法演出只有 66 幀，窗口從選魔法起算，結束在經驗值對白關閉、「原始指令 0：傷害」訊息出現之前。
    'yuni': ('yuni', 'scene-start', -1.15),
    'middy': ('middy', 'scene-start', -0.3),
    # 鐵諾的錄影在演出結束後因 #320 截斷，窗口以截斷點往前取，留 3 幀餘裕。
    'tino': ('tino', 'scene-terminated', -3.55),
    # 經驗值對白關閉後出現「原始指令 28：傷害」訊息；窗口在它之前結束。
    'rodman': ('rodman', 'scene-start', -0.85),
    # 天空之鑰序列的寶石與鑰匙動作很小，凍結偵測（-50dB、3 秒）把多數區間判成靜止。
    # 這個窗口涵蓋寶石繞圈、消失、鑰匙特寫與落下，窗口內每段靜止都短於 3 秒。
    'sky-key': ('sky-key', 'sky-key-sequence-start', 6.7),
}

CAPTURES = {
    'balance-warning-zero': 'balance-warning-0',
    'balance-warning-one': 'balance-warning-1',
    'balance-warning-two': 'balance-warning-2',
    'balance-abilities-hd': 'balance-abilities',
    'balance-growth-hd': 'balance-growth',
    'balance-yuni-hit-100': 'balance-yuni-hit-100',
    'balance-enemy-120': 'balance-enemy-120',
}

CARD_BACKGROUND = ('opening', 'start-menu')

STORYBOARD_KEYS = ('id', 'kind', 'duration', 'caption', 'title', 'subtitle', 'detail', 'lines', 'background', 'source',
                   'intentional_static', 'intentional_static_reason', 'group')


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as stream:
        for block in iter(lambda: stream.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--template', type=Path, required=True)
    parser.add_argument('--recordings', type=Path, required=True, help='各錄影目錄的上層（容器內路徑）')
    parser.add_argument('--suffix', default='-r11', help='錄影目錄名稱的後綴')
    parser.add_argument('--repo', type=Path, default=Path('/src'))
    parser.add_argument('--version', required=True)
    parser.add_argument('--cuts', type=Path, help='覆寫 CUTS 的 JSON（{幕 id: [錄影, 標記, 位移]}）')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    assert not args.out.exists()
    template = json.loads(args.template.read_text())
    cuts = dict(CUTS)
    if args.cuts:
        cuts.update({k: tuple(v) for k, v in json.loads(args.cuts.read_text()).items()})

    def recording(name):
        return args.recordings / (name + args.suffix)

    def marks(name):
        rows = [json.loads(line) for line in (recording(name) / 'marks.jsonl').read_text().splitlines()]
        receipt = json.loads((recording(name) / 'receipt.json').read_text())
        assert receipt['status'] in ('PASS', 'PASS-TRUNCATED'), (name, receipt.get('error'))
        return rows, receipt

    inputs = {}

    def admit(path):
        path = Path(path)
        if not path.is_absolute():
            path = args.repo / path
        assert path.is_file(), path
        inputs[str(path)] = digest(path)
        return str(path)

    scenes = []
    for scene in template['scenes']:
        # 只留分鏡本身（秒數、字幕、圖卡文字、靜止許可）；Go 錄影的出處欄位一律不帶進來。
        scene = {k: v for k, v in scene.items() if k in STORYBOARD_KEYS}
        sid = scene['id']
        if scene['kind'] == 'game':
            name, label, offset = cuts[sid]
            rows, receipt = marks(name)
            hits = [r for r in rows if r['label'] == label]
            assert len(hits) == 1, (sid, label, len(hits))
            video = recording(name) / 'video.mkv'
            captured_total = receipt['captured']
            start = hits[0]['captured'] / FPS + offset
            limit = captured_total
            if receipt['status'] == 'PASS-TRUNCATED':
                ends = [r for r in rows if r['label'] == 'scene-terminated']
                assert len(ends) == 1, (sid, '截斷收據缺少 scene-terminated 標記')
                limit = ends[0]['captured'] - 3
                scene['truncated_recording'] = dict(receipt['truncated'], usable_frames=limit)
            assert start >= 0 and start + scene['duration'] <= limit / FPS + 1e-9, (sid, start, limit)
            scene.update(source=admit(video), source_sha256=inputs[str(video)], start=round(start, 6),
                         source_duration=scene['duration'], minimum_playback_rate=1,
                         sfx_stem=admit(recording(name) / 'audio/sfx.s16le'),
                         capture_receipt=admit(recording(name) / 'receipt.json'),
                         cut=dict(recording=name, mark=label, offset_seconds=offset),
                         engine='rust-bevy', direct_entry=receipt.get('direct_entry', False))
            scene['sfx_stem_sha256'] = inputs[scene['sfx_stem']]
        elif scene['kind'] == 'capture':
            png = recording('balance') / 'stills' / (CAPTURES[sid] + '.png')
            marks('balance')
            scene.update(source=admit(png), engine='rust-bevy',
                         capture_receipt=admit(recording('balance') / 'receipt.json'))
        elif scene['kind'] == 'card':
            name, still = CARD_BACKGROUND
            marks(name)
            scene['background'] = admit(recording(name) / 'stills' / (still + '.png'))
        elif scene['kind'] == 'still':
            scene['source'] = admit(scene['source'])
        elif scene['kind'] == 'concept':
            scene['background'] = admit(scene['background'])
        scenes.append(scene)
    duration = template['duration_seconds']
    assert abs(sum(s['duration'] for s in scenes) - duration) < 1e-9
    plan = dict(schema_version=template.get('schema_version', 1), version=args.version, title=template['title'],
                theme=template.get('theme'), duration_seconds=duration, scenes=scenes,
                engine='rust-bevy', storyboard_template=dict(file=str(args.template), sha256=digest(args.template)),
                planner_sha256=digest(__file__),
                inputs=[dict(path=p, sha256=s) for p, s in sorted(inputs.items())])
    args.out.write_text(json.dumps(plan, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(dict(out=str(args.out), scenes=len(scenes), inputs=len(inputs))))


if __name__ == '__main__':
    main()

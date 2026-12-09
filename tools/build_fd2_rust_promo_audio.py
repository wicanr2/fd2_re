#!/usr/bin/env python3
"""Rust 版推廣片混音（2026-12-09，v.2.0.0）：原速配樂、錄影當下的遊戲音效、已核准的悠妮旁白，接上純畫面成片。

只在 Docker 內執行。輸入是 `build_fd2_hd1_promo.py --video-only` 的輸出目錄（純畫面、無音軌）與同一份剪輯表。

- 配樂：與 `remix_fd2_promo_music.py` 相同，原速循環解碼，只調音量與頭尾淡入淡出，不用 atempo／asetrate。
- 音效：每個有 `sfx_stem` 的遊戲畫面幕，取同一份 `fd2_record` 錄影的 `audio/sfx.s16le`（44.1 kHz 雙聲道，只含音效槽，
  與擷取幀對齊），從該幕取材起點截同樣長度，原速放到成片時間軸的對應位置。剪輯表要求這些幕原速播放。
- 旁白：36 段 Edge TTS zh-TW-HsiaoYuNeural（+8%）已正規化 WAV，逐檔核對雜湊後照旁白計畫的取樣位置放入，
  不重新生成、正規化或調速。雜湊出處是指定的紀錄檔（例如 2026-12-05 清理紀錄保存的 v.1.1.8 混音用副本）。
- 壓低與響度：與 `mix_fd2_promo_narration.py` 相同（sidechaincompress 0.04／4／15／220，loudnorm I=-16 TP=-1.5 LRA=9）。

輸出目錄的 `EDIT-MANIFEST.json`、`NARRATION-MANIFEST.json` 格式與 `validate_fd2_hd1_promo.py` 相容。
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

STEM_RATE = 44100
STEM_BYTES_PER_SECOND = STEM_RATE * 2 * 2
DUCKING = dict(threshold=0.04, ratio=4, attack_ms=15, release_ms=220)


def sha(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as stream:
        for block in iter(lambda: stream.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def run(command):
    subprocess.run(command, check=True, timeout=900)


def seconds(path):
    value = subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries', 'format=duration',
                                     '-of', 'json', str(path)], text=True, timeout=30)
    return float(json.loads(value)['format']['duration'])


def packet_hash(path):
    return subprocess.run(['ffmpeg', '-nostdin', '-hide_banner', '-loglevel', 'error', '-i', str(path),
                           '-map', '0:v:0', '-c', 'copy', '-f', 'hash', '-hash', 'sha256', '-'],
                          check=True, capture_output=True, text=True, timeout=120).stdout.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--base', type=Path, required=True, help='純畫面成片目錄')
    parser.add_argument('--plan', type=Path, required=True)
    parser.add_argument('--music', type=Path, required=True)
    parser.add_argument('--music-gain', type=float, default=0.45)
    parser.add_argument('--sfx-gain', type=float, default=0.8)
    parser.add_argument('--voice-plan', type=Path, required=True)
    parser.add_argument('--voice-dir', type=Path, required=True, help='voice-NN.wav 所在目錄')
    parser.add_argument('--voice-record', type=Path, required=True, help='保存旁白 WAV 雜湊的紀錄檔')
    parser.add_argument('--voice-record-prefix', required=True, help='紀錄檔內旁白 WAV 的路徑前綴')
    parser.add_argument('--work', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    assert Path('/.dockerenv').is_file() and os.getuid() != 0
    assert not args.work.exists() and not args.out.exists()
    base = json.loads((args.base / 'EDIT-MANIFEST.json').read_text())
    assert base['status'] == 'VIDEO-ONLY-AWAITING-SEPARATE-AUDIO'
    movie = args.base / base['movie']['file']
    assert sha(movie) == base['movie']['sha256']
    plan = json.loads(args.plan.read_text())
    plan = plan.get('render_plan', plan)
    assert plan['scenes'] == base['scenes'] and plan['version'] == base['version']
    assert args.out.name == 'promo' and args.out.parent.name == base['version']
    duration = plan['duration_seconds']
    assert abs(seconds(movie) - duration) < .05

    voice_plan = json.loads(args.voice_plan.read_text())
    assert voice_plan['kind'] == 'original-yuni-character-performance' and voice_plan['original_actor_imitation'] is False
    assert voice_plan['duration_seconds'] == duration and len(voice_plan['segments']) == 36
    record = json.loads(args.voice_record.read_text())
    recorded = {row['path'][len(args.voice_record_prefix):]: row['sha256'] for row in record['removed']
                if row['path'].startswith(args.voice_record_prefix)}
    scene_spans, at = {}, 0.0
    for scene in plan['scenes']:
        scene_spans[scene['id']] = (at, at + scene['duration'])
        at += scene['duration']

    args.work.mkdir(parents=True)
    common = ['ffmpeg', '-nostdin', '-hide_banner', '-loglevel', 'warning', '-threads', '2',
              '-filter_threads', '1', '-filter_complex_threads', '1']

    # 配樂
    music = args.work / 'music-normal-speed.wav'
    music_filter = (f'aresample=48000,asetpts=N/SR/TB,atrim=duration={duration},volume={args.music_gain},'
                    f'afade=t=in:d=0.4,afade=t=out:st={duration - 2}:d=2')
    run(common + ['-stream_loop', '-1', '-i', str(args.music), '-af', music_filter, '-t', str(duration),
                  '-c:a', 'pcm_f32le', '-ar', '48000', '-ac', '2', str(music)])

    # 遊戲音效
    command, filters, labels, sfx_used = common[:], [], [], []
    at = 0.0
    for scene in plan['scenes']:
        if scene['kind'] == 'game' and scene.get('sfx_stem'):
            stem = Path(scene['sfx_stem'])
            assert sha(stem) == scene['sfx_stem_sha256'], stem
            assert scene.get('source_duration', scene['duration']) == scene['duration'], '音效只放原速場景'
            length = stem.stat().st_size / STEM_BYTES_PER_SECOND
            assert scene['start'] + scene['duration'] <= length + 1e-6, (scene['id'], scene['start'], length)
            index = len(labels)
            command += ['-f', 's16le', '-ar', str(STEM_RATE), '-ac', '2', '-i', str(stem)]
            filters.append(f'[{index}:a]atrim=start={scene["start"]:.6f}:duration={scene["duration"]:.6f},'
                           f'asetpts=N/SR/TB,aresample=48000,volume={args.sfx_gain},'
                           f'afade=t=in:d=0.05,afade=t=out:st={max(0, scene["duration"] - 0.08):.6f}:d=0.08,'
                           f'adelay={round(at * 48000)}S:all=1[fx{index}]')
            labels.append(f'[fx{index}]')
            sfx_used.append(dict(scene=scene['id'], stem=str(stem), stem_sha256=scene['sfx_stem_sha256'],
                                 source_start=scene['start'], duration=scene['duration'], at_seconds=round(at, 6)))
        at += scene['duration']
    assert labels, '沒有任何音效場景'
    filters.append(''.join(labels) + f'amix=inputs={len(labels)}:normalize=0,apad,'
                   f'atrim=duration={duration},asetpts=N/SR/TB[fx]')
    effects_filter = ';'.join(filters)
    assert 'atempo' not in music_filter + effects_filter and 'asetrate' not in music_filter + effects_filter
    effects = args.work / 'native-effects.wav'
    run(command + ['-filter_complex', effects_filter, '-map', '[fx]', '-t', str(duration),
                   '-c:a', 'pcm_f32le', '-ar', '48000', '-ac', '2', str(effects)])
    bed = args.work / 'music-and-effects.wav'
    run(common + ['-i', str(music), '-i', str(effects), '-filter_complex',
                  '[0:a][1:a]amix=inputs=2:normalize=0,alimiter=limit=0.95:level=false[a]',
                  '-map', '[a]', '-t', str(duration), '-c:a', 'pcm_f32le', '-ar', '48000', '-ac', '2', str(bed)])

    # 旁白
    command, filters, labels, records = common[:], [], [], []
    previous_end = 0.0
    for index, wanted in enumerate(voice_plan['segments']):
        name = f'voice-{index:02}.wav'
        source = args.voice_dir / name
        assert sha(source) == recorded[name], name
        assert wanted['speaker'] == 'zh-TW-HsiaoYuNeural'
        assert wanted['generation_rate'] == '+8%' and wanted['generation_pitch'] == '+0Hz'
        final_seconds = seconds(source)
        start = wanted['start_seconds']
        span = scene_spans[wanted['scene_id']]
        assert span[0] - 1e-6 <= start < span[1], (wanted['id'], start, span)
        assert start >= previous_end - .001 and final_seconds <= wanted['window_seconds'] + 1e-6
        assert start + final_seconds <= duration
        previous_end = start + final_seconds
        target = args.work / name
        shutil.copyfile(source, target)
        command += ['-i', str(target)]
        filters.append(f'[{index}:a]adelay={round(start * 48000)}S:all=1[v{index}]')
        labels.append(f'[v{index}]')
        records.append(dict(wanted, input_file=str(source), input_sha256=recorded[name],
                            normalized_file=name, normalized_sha256=sha(target), playback_rate=1,
                            final_seconds=final_seconds))
    filters.append(''.join(labels) + f'amix=inputs={len(labels)}:normalize=0,apad,atrim=duration={duration}[voice]')
    narration = args.work / 'narration.wav'
    run(command + ['-filter_complex', ';'.join(filters), '-map', '[voice]', '-c:a', 'pcm_s16le',
                   '-ar', '48000', '-ac', '2', str(narration)])

    # 成片
    args.out.mkdir(parents=True)
    output = args.out / base['movie']['file']
    mix = ('[1:a]asplit=2[side][voice];'
           f'[2:a][side]sidechaincompress=threshold={DUCKING["threshold"]}:ratio={DUCKING["ratio"]}:'
           f'attack={DUCKING["attack_ms"]}:release={DUCKING["release_ms"]}[bed];'
           '[bed][voice]amix=inputs=2:normalize=0,loudnorm=I=-16:TP=-1.5:LRA=9[a]')
    run(common + ['-i', str(movie), '-i', str(narration), '-i', str(bed), '-filter_complex', mix,
                  '-map', '0:v:0', '-map', '[a]', '-c:v', 'copy', '-c:a', 'aac', '-b:a', '192k',
                  '-ar', '48000', '-ac', '2', '-t', str(duration),
                  '-metadata', 'title=炎龍騎士團2：讓經典再現｜Rust 版｜悠妮原創角色旁白',
                  '-movflags', '+faststart', str(output)])
    assert packet_hash(movie) == packet_hash(output), '視訊封包不得變動'
    audio = dict(status='MIXED', plan_sha256=sha(args.plan), producer_sha256=sha(__file__),
                 music=dict(file=str(args.music), sha256=sha(args.music), gain=args.music_gain, playback_rate=1),
                 music_filter=music_filter, sfx_gain=args.sfx_gain, sfx_playback_rate=1, sfx_segments=sfx_used,
                 effects_filter=effects_filter,
                 stems=[dict(file=p.name, sha256=sha(p)) for p in (music, effects, bed, narration)],
                 human_listening_confirmed=False)
    (args.out / 'AUDIO.json').write_text(json.dumps(audio, ensure_ascii=False, indent=2) + '\n')
    report = dict(status='MIXED-AWAITING-VALIDATION', kind=voice_plan['kind'], speaker='zh-TW-HsiaoYuNeural',
                  original_actor_imitation=False, voice_plan=str(args.voice_plan), voice_plan_sha256=sha(args.voice_plan),
                  voice_hash_record=dict(file=str(args.voice_record), sha256=sha(args.voice_record),
                                         prefix=args.voice_record_prefix),
                  segments=records, narration_wav_sha256=sha(narration), mixer_sha256=sha(__file__),
                  human_listening_confirmed=False, ducking=DUCKING, movie_sha256=sha(output))
    (args.out / 'NARRATION-MANIFEST.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')
    shutil.copyfile(args.voice_plan, args.out / 'NARRATION-TEXT.json')
    shutil.copyfile(args.plan, args.out / 'RENDER-PLAN.json')
    base['base_movie'] = dict(base['movie'], path=str(movie))
    base['movie'] = dict(file=output.name, bytes=output.stat().st_size, sha256=sha(output))
    base['status'] = 'BUILT-AWAITING-VALIDATION'
    base['narration'] = dict(file='NARRATION-MANIFEST.json', sha256=sha(args.out / 'NARRATION-MANIFEST.json'))
    base['audio'] = dict(file='AUDIO.json', sha256=sha(args.out / 'AUDIO.json'))
    (args.out / 'EDIT-MANIFEST.json').write_text(json.dumps(base, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(dict(movie=str(output), sha256=base['movie']['sha256'], sfx_segments=len(sfx_used))))


if __name__ == '__main__':
    main()

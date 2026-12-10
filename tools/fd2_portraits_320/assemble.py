"""依 manifest.json 把 #320 補齊的 58 張 HD 對白頭像母稿收成登錄用的來源目錄。

在容器內執行，由 run.sh 呼叫。掛載：
  /orig   原版頭像 DATO_NNN_m0.png（唯讀）
  /proto  私人素材包 fd2-modern-handpainted-a（唯讀；沿用既有 HD 母稿的編號從這裡取）
  /tool   本目錄（唯讀）
  /work   run.sh 的輸出目錄；各批成品在 /work/<批次>/，結果寫到 /work/sources/
清單每一筆有三種來源：
  batch + file      本次程式產生的母稿
  proto             既有 HD 母稿（原版頭像與某個已有 HD 的說話者逐像素相同）
  same_dato_as      與另一個說話者的原版頭像逐像素相同，沿用那一號的成品
same_dato_as 會在這裡重新比對兩張原版頭像的調色盤與像素，不相同就失敗。
輸出 /work/sources/speaker-NNN.png（位元組照抄，不重新編碼）與 /work/assembled.json；
任何一筆與清單記錄的 sha256 不同，結束碼為 1。
"""
import hashlib
import json
import os
import sys

from PIL import Image

TOOL = '/tool'
WORK = '/work'
ORIG = '/orig/DATO_%03d_m0.png'
SIZE = 1254


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def same_dato(a, b):
    ia, ib = Image.open(ORIG % a), Image.open(ORIG % b)
    return (ia.mode == ib.mode == 'P' and ia.size == ib.size == (80, 80)
            and ia.getpalette() == ib.getpalette() and list(ia.getdata()) == list(ib.getdata()))


def main():
    manifest = json.load(open(os.path.join(TOOL, 'manifest.json'), encoding='utf-8'))
    entries = manifest['speakers']
    by = {e['speaker']: e for e in entries}
    assert len(by) == len(entries) == manifest['expected_count'], (len(by), len(entries))

    def resolve(e):
        if 'batch' in e:
            return os.path.join(WORK, e['batch'], e['file']), '%s/%s' % (e['batch'], e['file'])
        if 'proto' in e:
            return os.path.join('/proto', e['proto']), 'proto/' + e['proto']
        target = by[e['same_dato_as']]
        assert 'same_dato_as' not in target, e
        return resolve(target)

    dest = os.path.join(WORK, 'sources')
    os.makedirs(dest, exist_ok=True)
    assert not os.listdir(dest), '來源目錄必須是空的：' + dest
    report, mismatch = [], []
    for e in sorted(entries, key=lambda x: x['speaker']):
        n = e['speaker']
        if 'same_dato_as' in e:
            assert same_dato(n, e['same_dato_as']), '原版頭像不相同：%d 與 %d' % (n, e['same_dato_as'])
        path, label = resolve(e)
        data = open(path, 'rb').read()
        im = Image.open(path)
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (n, im.mode, im.size)
        digest = sha256(data)
        if e.get('sha256') != digest:
            mismatch.append((n, e.get('sha256'), digest))
        with open(os.path.join(dest, 'speaker-%03d.png' % n), 'wb') as f:
            f.write(data)
        report.append(dict(speaker=n, source=label, sha256=digest, expected=e.get('sha256'),
                           match=e.get('sha256') == digest))
    out = dict(schema_version=1, manifest_sha256=sha256(open(os.path.join(TOOL, 'manifest.json'), 'rb').read()),
               count=len(report), mismatches=len(mismatch), speakers=report)
    with open(os.path.join(WORK, 'assembled.json'), 'w', encoding='utf-8') as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write('\n')
    for n, want, got in mismatch:
        print('雜湊不符：說話者 %d 清單 %s 實際 %s' % (n, want, got), file=sys.stderr)
    print('組裝 %d 張，不符 %d 張' % (len(report), len(mismatch)))
    sys.exit(1 if mismatch else 0)


if __name__ == '__main__':
    main()

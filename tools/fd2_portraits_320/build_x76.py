"""說話者 76（DATO_076）原版重建，#320。

DATO_076 與 DATO_068 形狀相同，只把盔甲色階由橄欖灰（105..111）換成藍灰（96..100、190、191），
墨線 244、245 換成 101、102。沿用試作 68 的重建參數，只把色號對應過去，兩張的類別切法一致。
輸入：/orig/DATO_068_m0.png、/orig/DATO_076_m0.png、/proto（brush_texture 的筆觸來源）。
輸出：/out/speaker-076-master.png、/out/compare-076.png。
"""
import os
import sys

for _p in ('/tool', '/pblib'):
    if os.path.isfile(os.path.join(_p, 'pilot_build.py')):
        sys.path.insert(0, _p)
        break
import pilot_build as pb
from PIL import Image

# DATO_068 色號 -> DATO_076 色號（逐像素統計的主要對應；其餘約 30 格是原畫手修）。
MAP_68_TO_76 = {105: 190, 106: 191, 107: 96, 108: 97, 109: 98, 110: 99, 111: 100, 244: 101, 245: 102}


def cfg_076():
    base = pb.RECON_CFG[68]
    cfg = dict(base)
    cfg['ink'] = set(base['ink']) | {MAP_68_TO_76[k] for k in (244, 245)}
    cfg['classes'] = {MAP_68_TO_76[k]: 'graygreen' for k in range(105, 112)}
    return cfg


def main():
    a = Image.open(pb.ORIG % 68)
    b = Image.open(pb.ORIG % 76)
    ua = {v for v in a.getdata()}
    ub = {v for v in b.getdata()}
    # 76 用到的盔甲色號在 68 裡沒出現，對應不會誤抓 68 原有的同號像素。
    assert not (ua & set(MAP_68_TO_76.values())), sorted(ua & set(MAP_68_TO_76.values()))
    assert set(MAP_68_TO_76.values()) <= ub
    tex = pb.brush_texture()
    r76 = pb.reconstruct(b, cfg_076())
    m76 = pb.finish_recon(r76, tex, pb.TEX_CFG[68])
    assert m76.mode == 'RGB' and m76.size == (pb.SIZE, pb.SIZE)
    m76.save(os.path.join(pb.OUT_DIR, 'speaker-076-master.png'), optimize=True)
    r68 = pb.reconstruct(a, pb.RECON_CFG[68])
    m68 = pb.finish_recon(r68, tex, pb.TEX_CFG[68])
    t = 400
    sheet = Image.new('RGB', (t * 4, t), (20, 20, 24))
    for i, im in enumerate((a.convert('RGB').resize((t, t), Image.NEAREST), m68.resize((t, t), Image.LANCZOS),
                            b.convert('RGB').resize((t, t), Image.NEAREST), m76.resize((t, t), Image.LANCZOS))):
        sheet.paste(im, (i * t, 0))
    sheet.save(os.path.join(pb.OUT_DIR, 'compare-076.png'), optimize=True)
    for name in ('speaker-076-master.png',):
        print(name, pb.sha256_file(os.path.join(pb.OUT_DIR, name)))


if __name__ == '__main__':
    main()

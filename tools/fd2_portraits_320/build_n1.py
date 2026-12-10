#!/usr/bin/env python3
"""HD 對白頭像 N1 批（#320）：說話者 73、97、112、69、77、83、85 的母稿候選。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                   原版 80x80 頭像（調色盤圖）
  /proto/*-portrait-style-a-v1-master.png 既有 HD 母稿（1254x1254）
  /tool/pilot_build.py                    試作批函式庫（不可掛在 /lib：會蓋掉容器的動態連結器）
輸出（/out）：speaker-NNN-master.png、compare.png、receipt.json

全部是 Pillow 加純 Python，無亂數，同輸入重跑位元組相同。
用法：build_n1.py            全部重建並寫比較圖與收據
      build_n1.py 69 83      只建指定說話者，另存 /out/work/preview-NNN.png
"""
import json
import math
import os
import sys

for _p in ('/tool', '/pblib'):
    if os.path.isfile(os.path.join(_p, 'pilot_build.py')):
        sys.path.insert(0, _p)
        break
import pilot_build as pb
from PIL import Image, ImageChops, ImageDraw, ImageFilter

SIZE = pb.SIZE
BIG = pb.BIG
HD_BG = pb.HD_BG
OUT_DIR = '/out'
TARGETS = (73, 97, 112, 69, 77, 83, 85)
RECON_IDS = (69, 77, 83, 85)

# ====================== 原版重建（69、77、83、85） ======================

FREE_INDEX = 250      # 83：頭盔用到與底色相同的索引 74，先搬到空索引再分類


def split_bg_index(im, bg_index=74, free=FREE_INDEX):
    """把不屬於底色（未與左緣底色連通）的 bg_index 像素改成 free，調色盤顏色照抄。"""
    assert im.mode == 'P'
    px = im.load()
    g = [[px[x, y] for x in range(80)] for y in range(80)]
    assert all(v != free for row in g for v in row)
    seen = [[False] * 80 for _ in range(80)]
    stack = [(0, y) for y in range(80)]
    while stack:
        x, y = stack.pop()
        if seen[y][x] or g[y][x] != bg_index:
            continue
        seen[y][x] = True
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            xx, yy = x + dx, y + dy
            if 0 <= xx < 80 and 0 <= yy < 80 and not seen[yy][xx]:
                stack.append((xx, yy))
    out = im.copy()
    pal = out.getpalette()
    pal[free * 3:free * 3 + 3] = pal[bg_index * 3:bg_index * 3 + 3]
    out.putpalette(pal)
    q = out.load()
    moved = 0
    for y in range(80):
        for x in range(80):
            if g[y][x] == bg_index and not seen[y][x]:
                q[x, y] = free
                moved += 1
    return out, moved


SLIT_EDGE_83 = dict(box=(8, 10, 56, 32), indexes=(90, 91, 92, 93, 94, 95, 103), to=79)


def prep_083(im):
    """83：先分開頭盔與底色共用的索引 74；眼縫邊緣零星的藍綠像素（原圖的過渡色，放大後會變成
    一顆顆色點）併入頭盔最深的藍 79。"""
    out, moved = split_bg_index(im)
    q = out.load()
    x0, y0, x1, y1 = SLIT_EDGE_83['box']
    merged = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            if q[x, y] in SLIT_EDGE_83['indexes']:
                q[x, y] = SLIT_EDGE_83['to']
                merged += 1
    return out, dict(bg_index_split=dict(index=74, moved_to=FREE_INDEX, pixels=moved),
                     slit_edge_merge=dict(pixels=merged, **SLIT_EDGE_83))


RECON_CFG = {
    69: dict(bg_color=HD_BG, ink={254, 244, 245}, detail=[(56, 31, 67, 41)]),
    77: dict(bg_color=HD_BG, ink={254, 244, 245}),
    83: dict(bg_color=HD_BG, ink={254},
             classes={k: 'blue' for k in (72, 73, 74, 75, 76, 77, 78, 79, 178, 180, 182, 183, FREE_INDEX)},
             detail=[(56, 31, 67, 41), (22, 17, 38, 23)]),
    85: dict(bg_color=HD_BG, ink={254, 244, 245}, detail=[(56, 31, 67, 41), (7, 15, 36, 25)]),
}
TEX_CFG = {
    69: dict(graygreen=0.75),
    77: dict(graygreen=0.75, teal=0.5),
    83: dict(blue=0.6, graygreen=0.5),
    85: dict(teal=0.6, red=0.35),
}
PRE = {83: prep_083}


def build_recon(n, tex):
    im = Image.open(pb.ORIG % n)
    note = {}
    if n in PRE:
        im, note = PRE[n](im)
    r = pb.reconstruct(im, RECON_CFG[n])
    out = pb.finish_recon(r, tex, TEX_CFG[n])
    return out.convert('RGB'), dict(method='原版重建', source='DATO_%03d_m0.png' % n, recon=r['info'],
                                    texture=TEX_CFG[n], **note)


# ====================== HD 基底共用工具 ======================

HD_KYLAS = 'kylas-portrait-style-a-v1-master.png'
HD_BANDIT = 'bandit-portrait-style-a-v1-master.png'
HD_CAPTAIN = pb.HD_CAPTAIN
SS = 2          # 多邊形遮罩的超取樣倍率


def poly_mask(polys, blur=0.0, size=SIZE):
    """多邊形聯集的抗鋸齒遮罩（L）。polys：座標串列的串列。"""
    m = Image.new('L', (size * SS, size * SS), 0)
    d = ImageDraw.Draw(m)
    for pts in polys:
        d.polygon([(x * SS, y * SS) for x, y in pts], fill=255)
    m = m.resize((size, size), Image.LANCZOS)
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur > 0 else m


def line_mask(pts, width, blur=0.0, size=SIZE):
    m = Image.new('L', (size * SS, size * SS), 0)
    d = ImageDraw.Draw(m)
    d.line([(x * SS, y * SS) for x, y in pts], fill=255, width=int(round(width * SS)), joint='curve')
    r = width * SS / 2.0
    for x, y in (pts[0], pts[-1]):
        d.ellipse((x * SS - r, y * SS - r, x * SS + r, y * SS + r), fill=255)
    m = m.resize((size, size), Image.LANCZOS)
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur > 0 else m


def ellipse_mask(box, blur=0.0, size=SIZE):
    m = Image.new('L', (size * SS, size * SS), 0)
    ImageDraw.Draw(m).ellipse(tuple(v * SS for v in box), fill=255)
    m = m.resize((size, size), Image.LANCZOS)
    return m.filter(ImageFilter.GaussianBlur(blur)) if blur > 0 else m


def scale_mask(m, k):
    return m.point(lambda v: min(255, int(v * k)))


def solid(color, size=SIZE):
    return Image.new('RGB', (size, size), tuple(color))


def ramp_lut(stops):
    """stops：[(亮度, (r,g,b)), ...]，回傳三條 256 項查表。"""
    luts = [[0] * 256 for _ in range(3)]
    for v in range(256):
        if v <= stops[0][0]:
            c = stops[0][1]
        elif v >= stops[-1][0]:
            c = stops[-1][1]
        else:
            for (a, ca), (b, cb) in zip(stops, stops[1:]):
                if a <= v <= b:
                    t = (v - a) / float(b - a)
                    c = tuple(ca[i] + (cb[i] - ca[i]) * t for i in range(3))
                    break
        for i in range(3):
            luts[i][v] = int(round(c[i]))
    return luts


def lum_recolor(img, stops):
    """依亮度換成指定色階（保留明暗筆觸，換掉色相）。"""
    L = img.convert('L')
    luts = ramp_lut(stops)
    return Image.merge('RGB', [L.point(luts[i]) for i in range(3)])


def key_mask(img, fn, lo, hi):
    """fn(r,g,b 影像運算元) 的值由 lo 到 hi（整數）線性拉成 0..255。"""
    r, g, b = img.split()
    lo, hi = int(lo), int(hi)
    return pb.lam(lambda v: (fn(v['r'], v['g'], v['b']) - lo) * 255 / (hi - lo), r=r, g=g, b=b).convert('L')


# ====================== 說話者 112：頭盔騎士（captain116 HD 基底修改） ======================
# DATO_112 與 DATO_116 的頭盔外形逐像素相同；差異只有：眼縫換成圓形藍釘與三角刻記、
# 右側彩色羽飾換成深藍羽飾、左下肩甲換成底色。HD 母稿構圖與 DATO_116 一致，所以不變形，只改差異。

C112 = dict(
    clone_dy=135.0,                 # 眼縫與原三角刻記：以下方 135 像素的面甲覆蓋
    clone_left_dx=11.0,             # 左緣輪廓在覆蓋帶內往左補 11 像素（DATO_112 的輪廓在 y<30 較靠左）
    slit_poly=[(92, 357), (300, 357), (300, 348), (648, 348), (648, 342), (785, 342), (785, 482),
               (648, 482), (648, 458), (92, 458)],
    slit_blur=3.5,
    tri_src=[(660, 398), (771, 344), (787, 346), (789, 478), (774, 478)],   # 原母稿的三角刻記
    tri_shift=(-345.0, 47.0),       # DATO_116 (43..50,23..30) → DATO_112 (21..29,26..33)
    tri_gain=0.93,
    stud_center=(227.0, 458.0), stud_r_out=50.0, stud_r_in=37.0,
    bg=(38, 70, 143),
    # 頭盔左下輪廓外緣（由上到下再往右）；此線以外、肩甲所在處換成底色。
    hull=[(193, 850), (197, 900), (200, 950), (205, 1000), (213, 1050), (220, 1100), (228, 1140),
          (242, 1163), (264, 1177), (300, 1182), (400, 1188), (462, 1191)],
    feather_x=462.0,                # 頭盔底下：此 x 以左是底色，以右是羽飾（DATO_112 的 x=29）
    outline_w=13.0,
    plume_region=[(455, 1254), (455, 1180), (660, 1166), (700, 1140), (700, 1000), (800, 700), (940, 470),
                  (1254, 470), (1254, 1254)],
    plume_ramp=[(0, (0, 4, 16)), (28, (0, 16, 42)), (60, (4, 34, 66)), (95, (20, 56, 88)),
                (140, (52, 88, 116)), (200, (96, 132, 156)), (255, (150, 180, 196))],
)


def stud_layer(center, r_out, r_in):
    """DATO_112 的圓形藍釘：黑框、深藍底、左上受光。回傳 (RGB, L)。"""
    cx, cy = center
    img = solid((6, 8, 20))
    alpha = ellipse_mask((cx - r_out, cy - r_out, cx + r_out, cy + r_out))
    inner = ellipse_mask((cx - r_in, cy - r_in, cx + r_in, cy + r_in))
    face = solid((20, 44, 112))
    face = Image.composite(solid((8, 22, 72)), face,
                           scale_mask(ellipse_mask((cx - r_in * 0.2, cy - r_in * 0.1, cx + r_in * 1.5, cy + r_in * 1.5), 10), 0.85))
    face = Image.composite(solid((62, 96, 170)), face,
                           scale_mask(ellipse_mask((cx - r_in * 0.75, cy - r_in * 0.8, cx + r_in * 0.25, cy + r_in * 0.15), 7), 0.9))
    face = Image.composite(solid((150, 180, 230)), face,
                           ellipse_mask((cx - r_in * 0.5, cy - r_in * 0.55, cx - r_in * 0.18, cy - r_in * 0.28), 2.5))
    img = Image.composite(face, img, inner)
    return img, alpha


def build_112(tex):
    c = C112
    hd = Image.open(pb.PROTO + HD_CAPTAIN).convert('RGB')
    assert hd.size == (SIZE, SIZE)
    # 1. 眼縫與原三角刻記：以下方的面甲覆蓋。
    def inv(tx, ty):
        w = 1.0 - pb.smoothstep(170.0, 260.0, tx)
        return tx + c['clone_left_dx'] * w, ty + c['clone_dy']
    clone = pb.mesh_transform(hd, inv, step=8)
    out = Image.composite(clone, hd, poly_mask([c['slit_poly']], c['slit_blur']))
    # 2. 三角刻記搬到 DATO_112 的位置。
    dx, dy = c['tri_shift']
    moved = pb.mesh_transform(hd, lambda tx, ty: (tx - dx, ty - dy), step=16)
    moved = moved.point(lambda v: int(v * c['tri_gain']))
    out = Image.composite(moved, out, poly_mask([[(x + dx, y + dy) for x, y in c['tri_src']]], 1.5))
    # 3. 圓形藍釘。
    stud, sa = stud_layer(c['stud_center'], c['stud_r_out'], c['stud_r_in'])
    shadow = ellipse_mask((c['stud_center'][0] - 52, c['stud_center'][1] - 46, c['stud_center'][0] + 62,
                           c['stud_center'][1] + 64), 7)
    out = Image.composite(solid((40, 42, 34)), out, scale_mask(shadow, 0.45))
    out = Image.composite(stud, out, sa)
    # 4. 羽飾換成深藍。
    key = key_mask(out, lambda r, g, b: ((r + g + abs(r - g)) / 2 - b) * 100 / ((r + g + abs(r - g)) / 2 + 8), 30, 52)
    key = key.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.5))
    region = poly_mask([c['plume_region']], 2.0)
    out = Image.composite(lum_recolor(out, c['plume_ramp']), out, ImageChops.multiply(key, region))
    # 5. 左下肩甲換成底色，頭盔輪廓重描。
    hull = c['hull']
    fx = c['feather_x']
    outside = [(0, 850)] + hull + [(fx, 1254), (0, 1254)]
    out = Image.composite(solid(c['bg']), out, poly_mask([outside], 1.0))
    w = c['outline_w']
    inset = [(x + w * 0.45, y - (w * 0.45 if i >= 7 else 0.0)) for i, (x, y) in enumerate(hull)]
    stroke = line_mask(inset + [(fx + 40, inset[-1][1] + 1.0)], w, 0.8)
    stroke = ImageChops.lighter(stroke, line_mask([(fx + w * 0.4, hull[-1][1] - 2), (fx + w * 0.4, 1260)], w, 0.8))
    out = Image.composite(solid((7, 9, 14)), out, stroke)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=20, threshold=2))
    info = dict(method='HD 基底修改（不變形）', base=HD_CAPTAIN,
                params={k: v for k, v in c.items()})
    return out.convert('RGB'), info


# ====================== 說話者 97：盜賊頭目（bandit HD 基底變形） ======================
# DATO_097 與 DATO_096 的臉與護目鏡外形相同；差異：頭巾由藍改成近黑的橄欖褐、鏡片由黃綠改藍、
# 頭髮由紅改深藍、右頰多一道疤、左下角多一把白刃。

B097 = dict(
    scale_x=1.40, src_x=441.0, dst_x=411.0,
    y_dst=[0.0, 365.0, 815.0, 1195.0, 1254.0],     # 目標 y：畫面頂、鏡片中線、嘴、下巴底、畫面底
    y_src=[190.0, 455.0, 800.0, 1050.0, 1090.0],
    visor=[(88, 338), (1018, 76), (1046, 98), (1128, 150), (1138, 362), (1040, 332), (160, 544), (100, 502),
           (86, 420)],
    cloth_ramp=[(0, (4, 3, 2)), (25, (24, 20, 12)), (60, (50, 46, 36)), (100, (84, 79, 63)),
                (160, (128, 123, 103)), (255, (200, 196, 180))],
    lenses=[(240.0, 410.0, 44.0), (562.0, 318.0, 46.0)],
    lens_ramp=[(0, (2, 8, 36)), (40, (12, 30, 92)), (80, (30, 58, 132)), (120, (56, 88, 160)),
               (170, (104, 136, 204)), (255, (224, 236, 255))],
    hair_regions=[[(0, 0), (330, 0), (300, 120), (230, 200), (160, 300), (0, 330)],
                  [(1000, 380), (1185, 380), (1196, 420), (1162, 470), (1150, 560), (1122, 648), (1060, 640),
                   (1000, 560)]],
    hair_ramp=[(0, (0, 5, 18)), (25, (0, 20, 48)), (50, (8, 38, 70)), (85, (24, 62, 98)),
               (130, (58, 98, 136)), (255, (150, 180, 208))],
    scar=[(872, 464), (906, 460), (916, 560), (930, 660), (948, 792), (940, 792), (914, 668), (896, 566)],
    scar_core=(92, 18, 10), scar_dark=(40, 4, 2), scar_edge=(156, 70, 42),
    blade=[(-10, 1173), (426, 956), (424, 1000), (432, 1060), (438, 1110), (447, 1150), (456, 1260),
           (-10, 1260)],
    blade_edge=[(-10, 1173), (426, 956)],
    blade_base=(232, 248, 248), blade_mid=(150, 170, 170), blade_dark=(44, 58, 58),
)


def build_097(tex):
    c = B097
    hd = Image.open(pb.PROTO + HD_BANDIT).convert('RGB')
    assert hd.size == (SIZE, SIZE)
    fy = pb.pchip(c['y_dst'], c['y_src'])
    out = pb.mesh_transform(hd, lambda tx, ty: (c['src_x'] + (tx - c['dst_x']) / c['scale_x'], fy(ty)), step=4)
    # 1. 頭巾：綠 → 近黑的橄欖褐（護目鏡金屬不動）。
    r, g, b = out.split()
    key = pb.lam(lambda v: (pb_min(v['g'] - v['r'], v['g'] - v['b']) + 5) * 255 / 7, r=r, g=g, b=b).convert('L')
    key = key.filter(ImageFilter.GaussianBlur(1.2))
    not_visor = ImageChops.invert(poly_mask([c['visor']], 1.5))
    out = Image.composite(lum_recolor(out, c['cloth_ramp']), out, ImageChops.multiply(key, not_visor))
    # 2. 鏡片：黃綠 → 藍。
    lens = None
    for cx, cy, rr in c['lenses']:
        m = ellipse_mask((cx - rr, cy - rr, cx + rr, cy + rr), 2.0)
        lens = m if lens is None else ImageChops.lighter(lens, m)
    out = Image.composite(lum_recolor(out, c['lens_ramp']), out, lens)
    # 3. 頭髮：紅 → 深藍。
    r, g, b = out.split()
    hk = pb.lam(lambda v: pb_min((v['r'] - v['g'] - 22) * 255 / 16, (96 - v['g']) * 255 / 16), r=r, g=g, b=b).convert('L')
    hk = hk.filter(ImageFilter.MaxFilter(3)).filter(ImageFilter.GaussianBlur(1.2))
    out = Image.composite(lum_recolor(out, c['hair_ramp']), out,
                          ImageChops.multiply(hk, poly_mask(c['hair_regions'], 3.0)))
    # 4. 右頰的疤。
    scar = poly_mask([pb.chaikin(c['scar'], 2)], 1.2)
    halo = scar.filter(ImageFilter.GaussianBlur(6))
    out = Image.composite(solid(c['scar_edge']), out, scale_mask(halo, 0.55))
    out = Image.composite(solid(c['scar_core']), out, scale_mask(scar, 0.92))
    left = line_mask(pb.chaikin(c['scar'], 2)[-10:] + [pb.chaikin(c['scar'], 2)[0]], 5.0, 1.0)
    out = Image.composite(solid(c['scar_dark']), out, scale_mask(ImageChops.multiply(left, scar.filter(ImageFilter.MaxFilter(5))), 0.85))
    # 5. 左下角的白刃。
    bm = poly_mask([c['blade']], 0.8)
    blade = solid(c['blade_base'])
    blade = Image.composite(solid(c['blade_mid']), blade, scale_mask(ellipse_mask((150, 1040, 720, 1500), 60), 0.95))
    blade = Image.composite(solid(c['blade_dark']), blade, scale_mask(ellipse_mask((330, 1170, 600, 1380), 34), 0.9))
    hl = line_mask([(-10, 1203), (380, 1012)], 10, 5)
    blade = Image.composite(solid((255, 255, 255)), blade, hl)
    strength = bm.point(lambda v: int(v * 0.35))
    blade = pb.apply_texture(blade, tex.resize((SIZE, SIZE), Image.BICUBIC), strength)
    out = Image.composite(blade, out, bm)
    edge = ImageChops.multiply(line_mask(c['blade_edge'], 11, 0.8), poly_mask([c['blade'][:2] + [(426, 900), (-10, 1100)]
                                                                               + c['blade']], 0))
    out = Image.composite(solid((6, 8, 12)), out, line_mask([(-10, 1173 - 3), (426 - 2, 956 - 3)], 11, 0.8))
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2))
    return out.convert('RGB'), dict(method='HD 基底變形', base=HD_BANDIT, params=dict(c))


def pb_min(a, b):
    """ImageMath 運算元的逐像素最小值。"""
    return (a + b - abs(a - b)) / 2


# ====================== 說話者 73：龍（kylas HD 基底變形） ======================
# DATO_073 與 DATO_016 只差下方的頸甲：016 是藍邊大片頸甲，073 是左右兩小片素面灰甲。
# kylas 母稿沒有畫頸甲，構圖也比原版遠；這裡放大到原版構圖後，依 DATO_073 的位置補上兩片灰甲。

K073 = dict(
    scale=1.935, rot_deg=3.65, src_eye=(512.0, 618.0), dst_eye=(901.0, 376.0),
    # 以下座標皆為目標像素（DATO 像素 x 15.675）。
    plate_l=[(470, 1270), (470, 1090), (515, 1036), (558, 1040), (668, 1270)],          # DATO (30..42, 66..80)
    plate_r=[(1030, 1270), (1078, 1192), (1132, 1130), (1270, 1060), (1270, 1270)],     # DATO (66..80, 68..80)
    # 下顎底下那一整片黑（DATO 自 (45,56) 往左下到 (36,66)）：母稿的喉部比原版靠右，往左補出來。
    throat=[(650, 866), (604, 945), (566, 985), (556, 1040), (668, 1270), (960, 1270), (960, 940), (830, 866)],
    throat_edge=[(650, 872), (604, 945), (566, 985), (556, 1040)],
    throat_clone=(930.0, 0.75, -20.0), throat_gain=0.34,
    metal_src_l=(300, 600), metal_src_r=(520, 560),      # captain116 母稿的面甲平面（貼片左上角）
    outline=(8, 8, 10), outline_w=11.0,
)


def paint_plate(out, cap, pts, src, c):
    """一片素面灰甲：金屬筆觸取自 captain116 面甲，邊緣壓暗、內緣亮線、黑框。"""
    x0 = int(min(p[0] for p in pts))
    y0 = int(min(p[1] for p in pts))
    patch = pb.mesh_transform(cap, lambda tx, ty: (tx - x0 + src[0], ty - y0 + src[1]), step=32)
    pm = poly_mask([pts], 0.8)
    big = poly_mask([pts], 0.0)
    # 甲片投在頸部的陰影。
    out = Image.composite(solid((4, 4, 6)), out,
                          ImageChops.multiply(scale_mask(big.filter(ImageFilter.GaussianBlur(16)), 0.6), c['_not_bg']))
    # 左側與上緣背光（DATO_073 的兩片灰甲都是左暗右亮）。
    ramp = Image.new('L', (SIZE, SIZE), 0)
    d = ImageDraw.Draw(ramp)
    x1 = min(int(max(p[0] for p in pts)), SIZE)
    for x in range(x0, x1):
        t = (x - x0) / float(x1 - x0)
        d.line([(x, 0), (x, SIZE)], fill=int(235 * (1.0 - pb.smoothstep(0.0, 0.75, t))))
    top = Image.new('L', (SIZE, SIZE), 0)
    d = ImageDraw.Draw(top)
    for y in range(y0, min(y0 + 110, SIZE)):
        d.line([(0, y), (SIZE, y)], fill=int(150 * (1.0 - (y - y0) / 110.0)))
    shade = ImageChops.lighter(ramp, top).filter(ImageFilter.GaussianBlur(8))
    patch = Image.composite(solid((46, 44, 34)), patch, shade)
    # 內緣亮線（甲片厚度）。
    inner = big.filter(ImageFilter.GaussianBlur(5)).point(lambda v: 255 if v > 228 else 0)
    inner2 = big.filter(ImageFilter.GaussianBlur(8)).point(lambda v: 255 if v > 236 else 0)
    rim = ImageChops.subtract(inner, inner2).filter(ImageFilter.GaussianBlur(1.0))
    patch = Image.composite(solid((200, 212, 190)), patch, scale_mask(rim, 0.7))
    out = Image.composite(patch, out, pm)
    stroke = line_mask(pts + [pts[0]], c['outline_w'], 0.8)
    return Image.composite(solid(c['outline']), out, stroke)


def build_073(tex):
    c = K073
    hd = Image.open(pb.PROTO + HD_KYLAS).convert('RGB')
    cap = Image.open(pb.PROTO + HD_CAPTAIN).convert('RGB')
    assert hd.size == (SIZE, SIZE)
    s = c['scale']
    phi = math.radians(c['rot_deg'])
    cs, sn = math.cos(-phi), math.sin(-phi)
    ex, ey = c['src_eye']
    tx0, ty0 = c['dst_eye']

    def inv(tx, ty):
        dx, dy = (tx - tx0) / s, (ty - ty0) / s
        return ex + dx * cs - dy * sn, ey + dx * sn + dy * cs
    out = pb.mesh_transform(hd, inv, step=4)
    # 喉部暗面：取右側頸部鱗片壓暗後往左補，左緣描黑線。
    ox, kx, oy = c['throat_clone']
    neck = pb.mesh_transform(out, lambda tx, ty: (ox + (tx - 556.0) * kx, ty + oy), step=32)
    neck = neck.point(lambda v: int(v * c['throat_gain']))
    r, g, b = out.split()
    bgk = pb.lam(lambda v: (v['b'] - v['r'] - 50) * 255 / 30, r=r, g=g, b=b).convert('L')    # 底色（藍）
    bgk = bgk.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.0))
    out = Image.composite(neck, out, ImageChops.multiply(poly_mask([c['throat']], 1.0), bgk))
    r, g, b = out.split()
    c['_not_bg'] = ImageChops.invert(pb.lam(lambda v: (v['b'] - v['r'] - 50) * 255 / 30, r=r, g=g, b=b).convert('L'))
    out = Image.composite(solid(c['outline']), out, line_mask(c['throat_edge'], 8.0, 0.8))
    out = paint_plate(out, cap, c['plate_r'], c['metal_src_r'], c)
    out = paint_plate(out, cap, c['plate_l'], c['metal_src_l'], c)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=45, threshold=2))
    params = {k: v for k, v in c.items() if not k.startswith('_')}
    return out.convert('RGB'), dict(method='HD 基底變形', base=HD_KYLAS, metal_texture=HD_CAPTAIN, params=params)


BUILDERS = {n: (lambda tex, n=n: build_recon(n, tex)) for n in RECON_IDS}
BUILDERS[112] = build_112
BUILDERS[97] = build_097
BUILDERS[73] = build_073


HD_BASE = {73: HD_KYLAS, 97: HD_BANDIT, 112: HD_CAPTAIN}
SUMMARY = {
    73: 'kylas 母稿（說話者 16）以眼睛為中心放大 1.935 倍、轉 3.65 度到 DATO_073 的構圖；下顎底下的喉部暗面往左補；'
        '依 DATO_073 的位置補上左右兩片素面灰甲（金屬筆觸取自 captain116 母稿）。',
    97: 'bandit 母稿（說話者 96）橫向放大 1.40 倍、縱向分段放大到 DATO_097 的構圖；頭巾改近黑的橄欖褐、'
        '鏡片改藍、頭髮改深藍；右頰加疤；左下角加白刃。',
    112: 'captain116 母稿不變形：眼縫與原三角刻記以下方面甲覆蓋，三角刻記搬到 DATO_112 的位置，加圓形藍釘；'
         '羽飾依亮度換成深藍色階；左下肩甲換成底色並重描頭盔輪廓。',
    69: '原版重建。墨線為索引 254、244、245；鉚釘環設細節框；頭盔加筆觸紋理。',
    77: '原版重建。墨線為索引 254、244、245；頭盔與披風加筆觸紋理。',
    83: '原版重建。頭盔與底色共用索引 74，先以連通區分開；頭盔的藍（72..79、178..183）併成一個類別；'
        '眼縫邊緣的零星過渡色併入最深的藍；紅眼與鉚釘環設細節框。',
    85: '原版重建。墨線為索引 254、244、245；紅眼與鉚釘環設細節框；頭盔與紅色羽飾加筆觸紋理。',
}


def make_compare(rows):
    cell, pad, label = 400, 8, 18
    cols = 4
    w = cols * cell + (cols + 1) * pad
    h = len(rows) * (cell + label + pad) + pad
    sheet = Image.new('RGB', (w, h), (24, 24, 28))
    d = ImageDraw.Draw(sheet)
    for r, items in enumerate(rows):
        y = pad + r * (cell + label + pad)
        for i, item in enumerate(items):
            if item is None:
                continue
            name, im, mode = item
            x = pad + i * (cell + pad)
            d.text((x, y + 3), name, fill=(230, 230, 230))
            if mode == 'nearest':
                tile = im.convert('RGB').resize((cell, cell), Image.NEAREST)
            elif mode == 'small':
                tile = im.resize((80, 80), Image.LANCZOS).resize((cell, cell), Image.NEAREST)
            else:
                tile = im.resize((cell, cell), Image.LANCZOS)
            sheet.paste(tile, (x, y + label))
    return sheet


def main():
    args = sys.argv[1:]
    todo = [n for n in TARGETS if not args or str(n) in args]
    tex = pb.brush_texture()
    results, infos = {}, {}
    for n in todo:
        im, info = BUILDERS[n](tex)
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (n, im.mode, im.size)
        results[n], infos[n] = im, info
        if args:
            os.makedirs(os.path.join(OUT_DIR, 'work'), exist_ok=True)
            im.resize((627, 627), Image.LANCZOS).save(os.path.join(OUT_DIR, 'work', 'preview-%03d.png' % n))
            im.save(os.path.join(OUT_DIR, 'work', 'full-%03d.png' % n))
            print('preview', n)
    if args:
        return

    names = {}
    for n in TARGETS:
        names[n] = 'speaker-%03d-master.png' % n
        results[n].save(os.path.join(OUT_DIR, names[n]), optimize=True)
    rows = []
    for n in TARGETS:
        base = HD_BASE.get(n)
        rows.append([
            ('speaker %03d  DATO_%03d x5 nearest' % (n, n), Image.open(pb.ORIG % n), 'nearest'),
            ('HD base %s' % base.replace('-portrait-style-a-v1-master.png', ''),
             Image.open(pb.PROTO + base).convert('RGB'), 'hd') if base else None,
            ('master (%s)' % ('from HD base' if base else 'rebuilt from DATO'), results[n], 'hd'),
            ('master at 80x80, x5 nearest', results[n], 'small'),
        ])
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    lib_path = os.path.abspath(pb.__file__)
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        batch='N1',
        subject='說話者 73、97、112、69、77、83、85 的 HD 對白頭像母稿候選（#320 N1 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_n1.py', library='pilot_build.py', library_mount=os.path.dirname(lib_path),
                  library_mount_note='函式庫不可掛在容器的 /lib：映像的 /lib 是 usr/lib 的符號連結，掛上去會蓋掉動態連結器，'
                                     'python3 無法啟動；改掛 /tool。',
                  image='fd2-assets-local:20261209', python=sys.version.split()[0], pillow=Image.__version__,
                  deterministic=True, network='none'),
        methods={
            'HD 基底變形': '既有 HD 母稿以反向網格（Image.MESH、雙三次）重新構圖到目標 DATO，再依目標 DATO 補差異；'
                       '差異以多邊形遮罩、依亮度換色階與程式繪製完成。',
            'HD 基底修改（不變形）': '母稿構圖已與目標 DATO 一致，只改差異。',
            '原版重建': '試作批 pilot_build.reconstruct()／finish_recon()：80x80 調色盤圖分成填色類別與墨線，輪廓追蹤後'
                    '平滑成多邊形，類別內以色距核加模糊做漸層，墨線變細後疊上，加筆觸紋理，底色換成 HD 藍。',
        },
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in TARGETS]
        + [entry(pb.PROTO + f, host_proto + f) for f in (HD_KYLAS, HD_BANDIT, HD_CAPTAIN)]
        + [entry(lib_path, 'tools/fd2_portraits_320/pilot_build.py')],
        outputs=[entry(os.path.join(OUT_DIR, names[n]), names[n]) for n in TARGETS]
        + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_n1.py')],
        summary={'%03d' % n: SUMMARY[n] for n in TARGETS},
        details={names[n]: infos[n] for n in TARGETS},
        status='候選母稿，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT_DIR, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True,
                  default=lambda o: sorted(o) if isinstance(o, (set, frozenset)) else str(o))
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

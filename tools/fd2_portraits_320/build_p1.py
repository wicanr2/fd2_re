#!/usr/bin/env python3
"""HD 對白頭像 P1 批（#320）：說話者 33、51、35、36、54、37 的母稿。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                         原版 80x80 頭像（調色盤圖）
  /proto/party-00N-portrait-style-a-v2-master.png  轉職前本人的 HD 母稿（1254x1254）
  /tool/pilot_build.py                          試作批函式庫（reconstruct、mesh_transform 等）
輸出（/out）：
  speaker-033/051/035/036/054/037-master.png、compare.png、receipt.json

做法沿用試作批：轉職前 HD 母稿以反向網格重新構圖，再依轉職後 DATO 補裝備。
肩甲、槍桿以多邊形、漸層、描邊、浮雕光與筆觸紋理程式重畫；握拳的手取 DATO 的原版重建貼片。
全部是 Pillow 加純 Python，無亂數，同輸入重跑位元組相同。

用法：build.py [all|33|51|35|36|54|37 ...] [--debug]
"""
import json
import math
import os
import sys

sys.path.insert(0, '/tool' if os.path.isfile('/tool/pilot_build.py') else '/pylib')
import pilot_build as pb  # noqa: E402
from PIL import Image, ImageChops, ImageDraw, ImageFilter  # noqa: E402

SIZE = pb.SIZE
U = SIZE / 80.0                 # 1 個 DATO 像素 = 15.675 個母稿像素
OUT_DIR = '/out'
DEBUG = '--debug' in sys.argv
HD = {1: 'party-001-portrait-style-a-v2-master.png', 3: 'party-003-portrait-style-a-v2-master.png',
      4: 'party-004-portrait-style-a-v2-master.png', 5: 'party-005-portrait-style-a-v2-master.png'}
TARGETS = (33, 51, 35, 36, 54, 37)
BASE_OF = {33: 1, 51: 1, 35: 3, 36: 4, 54: 4, 37: 5}


def solid(color, size=(SIZE, SIZE)):
    return Image.new('RGB', size, color)


def scale_l(mask, k):
    return mask.point(lambda v: min(255, int(v * k)))


def shift(im, dx, dy):
    """平移影像；移出畫面的部分丟掉，空出來的邊保留原值（不像 ImageChops.offset 會繞回另一側）。"""
    w, h = im.size
    out = im.copy()
    out.paste(im.crop((max(0, -dx), max(0, -dy), w - max(0, dx), h - max(0, dy))), (max(0, dx), max(0, dy)))
    return out


def debug_save(name, im):
    if DEBUG:
        os.makedirs(os.path.join(OUT_DIR, 'work'), exist_ok=True)
        im.save(os.path.join(OUT_DIR, 'work', name))


# ====================== 區域畫布：以 DATO 像素座標畫多邊形、漸層、描邊 ======================

class Painter:
    """box：母稿像素的整數範圍；座標輸入一律是 DATO 像素（可帶小數），off 是圖樣平移量。"""

    def __init__(self, box, off=(0.0, 0.0), ss=3, outline=(10, 10, 14)):
        self.box = box
        self.off = off
        self.ss = ss
        self.k = U * ss
        self.size = ((box[2] - box[0]) * ss, (box[3] - box[1]) * ss)
        self.img = Image.new('RGB', self.size, outline)
        self.alpha = Image.new('L', self.size, 0)
        self.outline = outline

    def pt(self, p):
        return ((p[0] + self.off[0]) * U - self.box[0]) * self.ss, ((p[1] + self.off[1]) * U - self.box[1]) * self.ss

    def pts(self, pts, rounds=0, closed=True):
        if rounds and closed:
            pts = pb.chaikin(pts, rounds)
        return [self.pt(p) for p in pts]

    def poly(self, pts, rounds=2, value=255, blur=0.0):
        m = Image.new('L', self.size, 0)
        ImageDraw.Draw(m).polygon(self.pts(pts, rounds), fill=value)
        return m.filter(ImageFilter.GaussianBlur(blur * self.k)) if blur else m

    def line(self, pts, width, value=255, blur=0.0):
        m = Image.new('L', self.size, 0)
        q = self.pts(pts, closed=False)
        w = max(1, int(round(width * self.k)))
        d = ImageDraw.Draw(m)
        d.line(q, fill=value, width=w, joint='curve')
        r = w / 2.0
        for x, y in (q[0], q[-1]):
            d.ellipse((x - r, y - r, x + r, y + r), fill=value)
        return m.filter(ImageFilter.GaussianBlur(blur * self.k)) if blur else m

    def ellipse(self, c, rx, ry, value=255, blur=0.0):
        m = Image.new('L', self.size, 0)
        x, y = self.pt(c)
        ImageDraw.Draw(m).ellipse((x - rx * self.k, y - ry * self.k, x + rx * self.k, y + ry * self.k), fill=value)
        return m.filter(ImageFilter.GaussianBlur(blur * self.k)) if blur else m

    def emboss(self, mask, sigma, dist, gain):
        """左上受光的浮雕亮度（128 為中性）。"""
        b = mask.filter(ImageFilter.GaussianBlur(sigma * self.k))
        d = int(round(dist * self.k))
        return ImageChops.subtract(b, shift(b, d, d), 1.0 / gain, 128)

    def put(self, mask, base, lights=(), emboss=None, outline_w=0.22, outline=None):
        """填色。先以放大的遮罩鋪描邊色，再蓋上填色。"""
        if outline_w:
            grow = 2 * int(round(outline_w * self.k)) + 1
            om = mask.filter(ImageFilter.MaxFilter(grow)) if grow <= 15 else self._grow(mask, grow)
            self.img = Image.composite(Image.new('RGB', self.size, outline or self.outline), self.img, om)
            self.alpha = ImageChops.lighter(self.alpha, om)
        layer = Image.new('RGB', self.size, base)
        for color, m in lights:
            layer = Image.composite(Image.new('RGB', self.size, color), layer, m)
        if emboss is not None:
            layer = pb.apply_texture(layer, emboss[0], Image.new('L', self.size, emboss[1]))
        self.img = Image.composite(layer, self.img, mask)
        self.alpha = ImageChops.lighter(self.alpha, mask)

    def _grow(self, mask, grow):
        while grow > 1:
            step = min(grow, 15)
            mask = mask.filter(ImageFilter.MaxFilter(step))
            grow -= step - 1
        return mask

    def texture(self, tex, mask, strength):
        """筆觸紋理：tex 是 1280x1280 的高通亮度，取本畫布對應範圍。"""
        t = tex.resize((SIZE, SIZE), Image.BICUBIC).crop(self.box).resize(self.size, Image.BICUBIC)
        self.img = pb.apply_texture(self.img, t, scale_l(mask, strength))

    def result(self, soften=0.6):
        """回傳 (母稿大小 RGB 圖層, L 不透明度)。"""
        w, h = self.box[2] - self.box[0], self.box[3] - self.box[1]
        img = self.img.resize((w, h), Image.LANCZOS)
        alpha = self.alpha.resize((w, h), Image.LANCZOS)
        full = Image.new('RGB', (SIZE, SIZE), self.outline)
        full.paste(img, self.box[:2])
        fa = Image.new('L', (SIZE, SIZE), 0)
        fa.paste(alpha, self.box[:2])
        return full, fa


# ====================== 肩甲（DATO_033 座標；其他頭像以 off 平移） ======================

GOLD = dict(
    name='gold',
    rim=(214, 136, 10), rim_hi=(250, 190, 60), rim_spec=(255, 232, 150), rim_lo=(150, 78, 4), rim_deep=(104, 48, 6),
    fil=(222, 140, 8), fil_hi=(252, 196, 70), fil_lo=(150, 80, 6),
    gem=(60, 92, 170), gem_hi=(120, 150, 222), gem_lo=(20, 40, 110), gem_spec=(214, 228, 255),
)
BLUE = dict(
    name='blue',
    rim=(66, 96, 170), rim_hi=(112, 144, 214), rim_spec=(186, 206, 246), rim_lo=(38, 62, 132), rim_deep=(20, 36, 92),
    fil=(70, 100, 176), fil_hi=(122, 152, 220), fil_lo=(36, 58, 128),
    gem=(160, 184, 184), gem_hi=(214, 232, 232), gem_lo=(70, 90, 92), gem_spec=(250, 255, 255),
)
PLATE = dict(base=(98, 104, 88), hi=(146, 158, 138), lo=(58, 58, 46), deep=(34, 32, 26), sheen=(132, 152, 132))

RIM_POLY = [(59.9, 51.6), (60.5, 49.9), (62.2, 49.0), (66.0, 48.9), (70.2, 49.5), (73.4, 50.6), (74.8, 51.5),
            (73.6, 52.5), (70.0, 53.2), (66.8, 53.4), (65.2, 54.2), (64.7, 56.5), (64.7, 63.0), (64.5, 70.0),
            (64.0, 75.5), (63.2, 79.2), (61.9, 79.4), (61.4, 76.0), (60.7, 70.0), (60.0, 63.0), (59.7, 56.0)]
PLATE_POLY = [(64.4, 54.4), (68.0, 53.0), (71.5, 52.2), (75.0, 51.6), (82.5, 51.4), (82.5, 91.5), (55.4, 91.5),
              (56.6, 87.0), (59.2, 83.0), (61.6, 80.0), (63.2, 78.0), (64.2, 74.0)]
GEM_C = (72.6, 59.7)
RING_ARC = [(74.6, 54.9), (76.4, 55.3), (77.9, 56.8), (78.7, 59.3), (78.6, 61.8), (77.6, 64.2), (75.8, 65.6),
            (73.4, 65.9), (71.8, 65.6)]
LOOP_C, LOOP_R = (74.4, 70.5), (3.2, 4.9)
STRIPE_A = [(65.6, 77.4), (65.7, 80.6), (64.9, 83.2), (63.0, 85.8), (60.9, 88.4), (59.0, 91.5)]
STRIPE_B = [(68.6, 83.4), (68.5, 86.5), (67.6, 91.5)]


def smooth_open(pts, rounds=3):
    """開放折線的 Chaikin 細分，保留兩端點。"""
    for _ in range(rounds):
        out = [pts[0]]
        for i in range(len(pts) - 1):
            x0, y0 = pts[i]
            x1, y1 = pts[i + 1]
            out.append((0.75 * x0 + 0.25 * x1, 0.75 * y0 + 0.25 * y1))
            out.append((0.25 * x0 + 0.75 * x1, 0.25 * y0 + 0.75 * y1))
        out.append(pts[-1])
        pts = out
    return pts


def ellipse_pts(c, r, n=48):
    return [(c[0] + r[0] * math.cos(2 * math.pi * i / n), c[1] + r[1] * math.sin(2 * math.pi * i / n)) for i in range(n)]


def paint_shoulder(tex, pal, off=(0.0, 0.0)):
    """回傳 (RGB 圖層, L 不透明度)。pal：GOLD 或 BLUE；off：相對 DATO_033 的平移（DATO 像素）。"""
    x0 = int(math.floor((54.0 + off[0]) * U))
    y0 = max(0, int(math.floor((46.0 + off[1]) * U)))
    P = Painter((x0, y0, SIZE, SIZE), off)
    A = PLATE
    # ---- 甲片 ----
    pm = P.poly(PLATE_POLY, 2)
    P.put(pm, A['base'], [
        (A['hi'], P.ellipse((69.5, 60.0), 5.0, 9.0, 120, 3.0)),
        (A['lo'], P.poly([(76, 50), (83, 50), (83, 92), (72, 92)], 0, 150, 2.5)),
        (A['lo'], P.line([(64.8, 56), (65.0, 80)], 1.6, 190, 0.7)),
        (A['lo'], P.line([(66, 53.9), (72, 52.6), (82, 52.2)], 1.6, 190, 0.6)),
        (A['lo'], P.line([(66.6, 62.5), (66.4, 80.0), (65.8, 91)], 0.7, 210, 0.3)),
        (A['lo'], P.line([(69.2, 66.5), (69.0, 77.5)], 0.6, 190, 0.3)),
        (A['lo'], P.line([(70.8, 76.5), (70.6, 91)], 0.6, 150, 0.3)),
        (A['hi'], P.line([(67.3, 62.5), (67.1, 80.0)], 0.35, 120, 0.2)),
        (A['sheen'], P.ellipse((78.2, 83.6), 1.3, 3.6, 215, 0.8)),
        (A['deep'], P.ellipse(GEM_C, 5.6, 5.6, 150, 0.9)),
        (A['deep'], P.ellipse(LOOP_C, 4.4, 6.0, 90, 0.9)),
    ], emboss=(P.emboss(pm, 0.5, 0.35, 1.3), 150))
    P.texture(tex, pm, 0.9)
    # ---- 鑲線：寶石外圈、下方環、斜向與直向飾條 ----
    def filigree(path, width, closed=False):
        if closed:
            path = path + [path[0], path[1]]
        else:
            path = smooth_open(path)
        m = P.line(path, width)
        P.put(m, pal['fil'], [
            (pal['fil_lo'], ImageChops.multiply(m, P.emboss(m, 0.25, -0.22, 2.2).point(lambda v: max(0, min(255, (v - 128) * 2))))),
            (pal['fil_hi'], ImageChops.multiply(m, P.emboss(m, 0.25, 0.22, 2.2).point(lambda v: max(0, min(255, (v - 128) * 2))))),
        ], outline_w=0.3)

    filigree(STRIPE_A, 1.1)
    filigree(STRIPE_B, 0.9)
    filigree(ellipse_pts(LOOP_C, LOOP_R), 1.05, closed=True)
    filigree(RING_ARC, 1.0)
    # ---- 寶石 ----
    gm = P.ellipse(GEM_C, 3.75, 3.75)
    P.put(gm, pal['gem'], [
        (pal['gem_lo'], ImageChops.multiply(gm, ImageChops.invert(P.ellipse((GEM_C[0] - 0.5, GEM_C[1] - 0.5), 3.4, 3.4, 255, 1.0)))),
        (pal['gem_lo'], P.ellipse((GEM_C[0] - 1.6, GEM_C[1] + 1.8), 2.0, 1.6, 150, 0.8)),
        (pal['gem_hi'], P.ellipse((GEM_C[0] + 0.5, GEM_C[1] - 0.6), 2.3, 2.1, 235, 0.8)),
        (pal['gem_hi'], P.line([(GEM_C[0] - 0.4, GEM_C[1] + 2.9), (GEM_C[0] + 1.8, GEM_C[1] + 2.3), (GEM_C[0] + 2.9, GEM_C[1] + 0.6)], 0.45, 150, 0.25)),
        (pal['gem_spec'], P.ellipse((GEM_C[0] + 0.9, GEM_C[1] - 1.2), 0.85, 0.7, 255, 0.28)),
    ], outline_w=0.55)
    # ---- 肩甲邊條 ----
    rm = P.poly(RIM_POLY, 3)
    hi_edge = P.emboss(rm, 0.45, 0.4, 1.6)
    P.put(rm, pal['rim'], [
        (pal['rim_lo'], P.line([(64.3, 55.5), (64.2, 66), (63.6, 76), (62.8, 79.5)], 1.1, 220, 0.45)),
        (pal['rim_lo'], P.line([(66.4, 53.1), (70, 52.9), (74.4, 51.7)], 0.9, 220, 0.4)),
        (pal['rim_deep'], P.line([(71.5, 51.6), (74.6, 51.6)], 1.3, 170, 0.6)),
        (pal['rim_lo'], P.poly([(59, 72), (65, 72), (65, 80), (59, 80)], 0, 150, 1.5)),
        (pal['rim_hi'], P.line([(61.3, 52.5), (61.6, 62), (62.0, 72)], 1.0, 170, 0.5)),
        (pal['rim_hi'], P.line([(62.0, 50.3), (66.5, 50.1), (70.0, 50.6)], 0.9, 215, 0.4)),
        (pal['rim_spec'], P.ellipse((66.3, 50.2), 1.5, 0.55, 255, 0.3)),
        (pal['rim_spec'], P.line([(61.2, 54.0), (61.4, 59.5)], 0.3, 170, 0.2)),
    ], emboss=(hi_edge, 190), outline_w=0.3)
    P.texture(tex, rm, 0.45)
    return P.result()


# ====================== 握拳的手：DATO_033 左下角的原版重建貼片 ======================

HAND_BOX = (0, 53, 29, 80)       # DATO 像素範圍（含頭不含尾）


def hand_patch(dato033, tex):
    """回傳 (RGB 圖層, L 不透明度)，皆為母稿大小。33、51、36、54 共用同一隻手（四張的手部像素相同）。"""
    m = dato033.copy()
    q = m.load()
    for y in range(80):
        for x in range(80):
            if not (HAND_BOX[0] <= x < HAND_BOX[2] and HAND_BOX[1] <= y < HAND_BOX[3]):
                q[x, y] = 74
    r = pb.reconstruct(m, dict(bg_color=pb.HD_BG, ink={254}, ink_t=0.9, recolor={254: (10, 10, 18)}, ao=0.3))
    img = r['image']
    ink = r['ink']['ink']
    body = ImageChops.invert(ImageChops.lighter(r['bg'], ink))        # 手套與手指（不含墨線、底色）
    # 浮雕光：墨線當溝，手套與手指鼓起。
    b = body.filter(ImageFilter.GaussianBlur(9))
    emb = ImageChops.subtract(b, shift(b, 9, 9), 1.0 / 1.4, 128)
    img = pb.apply_texture(img, emb, scale_l(body, 0.62))
    strength = ImageChops.add(scale_l(r['masks']['teal'], 0.7), scale_l(r['masks']['skin'], 0.25))
    strength = ImageChops.multiply(strength, ImageChops.invert(ink))
    img = pb.apply_texture(img, tex, strength)
    alpha = ImageChops.invert(r['bg'])
    img = img.resize((SIZE, SIZE), Image.LANCZOS)
    alpha = alpha.resize((SIZE, SIZE), Image.LANCZOS)
    return img, alpha, r['info']


# ====================== 共用：臉部重新構圖 ======================

def axis_map(knots):
    """knots：[(目標座標, 來源座標)]，回傳目標 → 來源的單調內插函式。"""
    return pb.pchip([k[0] for k in knots], [k[1] for k in knots])


def composite(base, layer, alpha):
    return Image.composite(layer, base, alpha)


def finish(im):
    return im.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2)).convert('RGB')


# ====================== 共用：後腦暗部、布塊、來源修補 ======================

def paint_cloth(P, poly, color, folds=(), lights=(), outline=(6, 8, 24)):
    """深色布塊（頭帶尾、帽子垂布）：填色加幾道皺褶暗線與亮線。"""
    r, g, b = color
    m = P.poly(poly, 3)
    P.put(m, color,
          [((r // 3, g // 3, int(b * 0.45)), P.line(pts, w, 215, w * 0.45)) for pts, w in folds]
          + [((min(255, r + 22), min(255, g + 28), min(255, b + 40)), P.line(pts, w, 170, w * 0.6)) for pts, w in lights],
          outline_w=0.0, outline=outline)
    return m


def soft_result(P, sigma=0.35):
    """同 Painter.result，但不透明度邊緣羽化 sigma 個 DATO 像素。"""
    img, alpha = P.result()
    grown = img.filter(ImageFilter.MaxFilter(9))          # 邊緣外側補上布色，羽化後不透出描邊底色
    img = Image.composite(img, grown, alpha.point(lambda v: 255 if v > 200 else 0))
    return img, alpha.filter(ImageFilter.GaussianBlur(sigma * U))


def taper_poly(q, w0, w1):
    """折線 q 兩側各展開半寬，寬度由 w0 漸細到 w1，回傳多邊形頂點。"""
    n = len(q)
    left, right = [], []
    for i, (x, y) in enumerate(q):
        x0, y0 = q[max(0, i - 1)]
        x1, y1 = q[min(n - 1, i + 1)]
        tx, ty = x1 - x0, y1 - y0
        ln = math.hypot(tx, ty) or 1.0
        w = (w0 + (w1 - w0) * (i / (n - 1.0)) ** 0.8) / 2.0
        left.append((x - ty / ln * w, y + tx / ln * w))
        right.append((x + ty / ln * w, y - tx / ln * w))
    return left + right[::-1]


def full_mask(P, mask):
    w, h = P.box[2] - P.box[0], P.box[3] - P.box[1]
    out = Image.new('L', (SIZE, SIZE), 0)
    out.paste(mask.resize((w, h), Image.LANCZOS), P.box[:2])
    return out


def clone_patch(src, center, radii, shift, feather):
    """把 center 周圍的橢圓範圍換成 shift 位移處的像素（羽化邊緣）。"""
    m = Image.new('L', src.size, 0)
    ImageDraw.Draw(m).ellipse((center[0] - radii[0], center[1] - radii[1], center[0] + radii[0], center[1] + radii[1]), fill=255)
    m = m.filter(ImageFilter.GaussianBlur(feather))
    return Image.composite(ImageChops.offset(src, -shift[0], -shift[1]), src, m)


# ====================== 說話者 33、51（基底：說話者 1） ======================

S33 = dict(
    # 目標 → 來源。橫向：眼 510→682，鼻尖 332→404，右緣壓在耳前（來源 846）不露出耳朵。
    xk=[(-100.0, 5.5), (404.0, 332.0), (682.0, 510.0), (1000.0, 715.0), (1254.0, 846.0), (1400.0, 900.0)],
    # 縱向：眉眼 472→440，嘴 722→772，下巴 920→1089（下顎比上半臉多放大，往 DATO 的長下顎靠）。
    yk=[(-60.0, 96.0), (440.0, 472.0), (772.0, 722.0), (1089.0, 920.0), (1341.0, 1100.0)],
    # 目標座標：轉職前立領上緣上方的線。線以下改取線上方的底色與頸部（DATO_033 沒有這件立領）。
    collar=[(480.0, 1250.0), (600.0, 1184.0), (654.0, 1158.0), (740.0, 1112.0), (829.0, 1076.0), (850.0, 1150.0),
            (880.0, 1400.0)],
    band=14.0,
)
# 頸甲（DATO_033 的 (45..57, 74..80)：暗灰綠甲片，左緣金邊）
GORGET = [(45.3, 74.9), (46.6, 73.9), (50.0, 73.5), (54.0, 73.6), (57.3, 74.2), (57.9, 77.0), (58.2, 81.0), (45.9, 81.0)]
GORGET_EDGE = [(45.9, 74.6), (46.3, 77.0), (46.6, 81.0)]
# 後腦的暗部與頭帶尾（DATO_033 的 (62..80, 22..48)）
BACK_SHADOW = [(60.5, 20.0), (63.0, 27.0), (61.5, 33.0), (63.5, 38.0), (67.0, 43.0), (70.0, 47.5), (72.0, 50.5),
               (81.0, 51.0), (81.0, 18.0)]
BAND_TAIL = [(76.6, 32.6), (78.6, 31.8), (81.0, 32.0), (81.0, 48.4), (78.0, 48.0), (76.2, 45.6), (75.4, 41.0), (75.6, 36.0)]


def collar_drop(collar, band):
    """回傳 f(tx, ty)->ty：衣領線以下的列壓回線上方的窄帶（同試作批 32 的做法）。"""
    y0 = pb.pchip([k[0] for k in collar], [k[1] for k in collar])
    x_lo = collar[0][0]

    def f(tx, ty):
        if tx >= x_lo:
            top = y0(tx) - band
            if ty > top:
                return top + band * (1.0 - math.exp(-(ty - top) / band))
        return ty
    return f, y0


def paint_gorget(tex, pal):
    P = Painter((int(44 * U), int(72 * U), int(60 * U), SIZE))
    gm = P.poly(GORGET, 2)
    P.put(gm, (70, 72, 58), [
        ((104, 110, 92), P.ellipse((50.0, 77.5), 3.0, 2.6, 150, 1.2)),
        ((26, 24, 18), P.line([(47.5, 73.8), (57.5, 74.0)], 1.6, 210, 0.7)),
        ((26, 24, 18), P.poly([(54, 73), (59, 73), (59, 81), (56, 81)], 0, 170, 1.0)),
    ], emboss=(P.emboss(gm, 0.4, 0.3, 1.2), 120), outline_w=0.25)
    P.texture(tex, gm, 0.8)
    em = P.line(smooth_open(GORGET_EDGE), 1.0)
    P.put(em, pal['rim'], [
        (pal['rim_lo'], P.line([(46.5, 74.6), (46.9, 77.0), (47.2, 81.0)], 0.4, 200, 0.2)),
        (pal['rim_hi'], P.line([(45.6, 75.5), (46.0, 81.0)], 0.3, 200, 0.15)),
    ], outline_w=0.25)
    return P.result()


def build_033(hd, tex, hand, pal, off=(0.0, 0.0)):
    fx, fy = axis_map(S33['xk']), axis_map(S33['yk'])
    drop, y0 = collar_drop(S33['collar'], S33['band'])
    base = pb.mesh_transform(hd, lambda tx, ty: (fx(tx), fy(drop(tx, ty))), step=4)
    # 往下延伸的底色與頸部：橫向勻開，去掉直條紋。
    sm = base.resize((SIZE // 8, SIZE), Image.BOX).resize((SIZE, SIZE), Image.BICUBIC)
    deep = Image.new('L', (SIZE, SIZE), 0)
    d = ImageDraw.Draw(deep)
    for x in range(int(S33['collar'][0][0]), 940):
        top = y0(float(x))
        for i in range(8):
            d.line([(x, top + i * 5), (x, top + i * 5 + 5)], fill=int(255 * pb.smoothstep(0, 7, i)))
        d.line([(x, top + 40), (x, SIZE)], fill=255)
    base = Image.composite(sm, base, deep)
    debug_save('s033_base.png', pb.gridded(base))
    out = base
    P = Painter((int(56 * U), int(14 * U), SIZE, int(54 * U)))
    out = composite(out, solid((16, 6, 5)), full_mask(P, P.poly(BACK_SHADOW, 2, 235, 1.3)))
    paint_cloth(P, BAND_TAIL, (14, 28, 84),
                folds=[([(76.0, 38.0), (76.4, 46.0), (79.0, 48.4)], 1.4), ([(79.4, 34.0), (79.0, 47.0)], 0.7)],
                lights=[([(77.6, 34.0), (77.3, 44.5)], 0.8)])
    tail, ta = soft_result(P)
    out = composite(out, tail, ta)
    gorget, ga = paint_gorget(tex, pal)
    out = composite(out, gorget, ga)
    armor, aa = paint_shoulder(tex, pal, off)
    out = composite(out, armor, aa)
    out = composite(out, hand[0], hand[1])
    return finish(out), dict(warp=S33, armor=pal['name'], armor_offset=list(off))


# ====================== 說話者 35（基底：說話者 3 哈瓦特） ======================

S35 = dict(
    scale=1.36, src_eye=(520.0, 405.0), dst_eye=(564.0, 266.0),
    # 來源座標：左下銀領、藍衣金邊、轉職前銀肩甲的上緣。線以下不取樣，改把線上方 stretch 高的鬍鬚拉長補到畫面底。
    line=[(100.0, 925.0), (160.0, 935.0), (230.0, 1000.0), (300.0, 1050.0), (330.0, 1140.0), (440.0, 1140.0),
          (470.0, 1128.0), (540.0, 1085.0), (600.0, 1058.0), (648.0, 1030.0), (652.0, 990.0), (800.0, 900.0),
          (1000.0, 810.0), (1030.0, 795.0)],
    stretch=400.0, margin=8.0,
    # DATO_035 的頭髮蓋住耳朵：耳朵換成右側的頭髮。
    ear=dict(center=(937, 455), radii=(74, 130), shift=(122, 40), feather=14),
)


def build_035(hd, tex):
    c = S35
    e = c['ear']
    src = clone_patch(hd, e['center'], e['radii'], e['shift'], e['feather'])
    s = c['scale']
    (ex, ey), (dx, dy) = c['src_eye'], c['dst_eye']
    line = pb.pchip([k[0] for k in c['line']], [k[1] for k in c['line']])
    bottom = ey + (SIZE - dy) / s
    H, margin = c['stretch'], c['margin']

    def inv(tx, ty):
        sx = ex + (tx - dx) / s
        sy = ey + (ty - dy) / s
        lim = line(sx) - margin
        if lim < bottom:
            y0 = lim - H
            if sy > y0:
                sy = y0 + (sy - y0) * H / (bottom - y0)
        return sx, sy

    base = pb.mesh_transform(src, inv, step=4)
    debug_save('s035_base.png', pb.gridded(base))
    armor, aa = paint_shoulder(tex, GOLD, (0.0, -9.0))
    out = composite(base, armor, aa)
    return finish(out), dict(warp=c, armor='gold', armor_offset=[0.0, -9.0])


# ====================== 說話者 36、54（基底：說話者 4 亞雷斯） ======================

S36 = dict(
    xs=1.47, src_eye=(595.0, 435.0), dst_eye=(674.0, 431.0),
    # 縱向（目標 → 來源）：眉眼 435→431，嘴 700→768，下巴 860→1032。
    yk=[(-121.0, 0.0), (431.0, 435.0), (768.0, 700.0), (1032.0, 860.0), (1312.0, 1060.0)],
    # 來源座標：遠側（畫面左）的眼、眉、額。DATO_036 是側臉，看不到遠側的眼睛；這一塊換成左邊位移過來的底色。
    cut=[(352, 309), (350, 340), (354, 380), (366, 412), (388, 445), (399, 468), (394, 500), (386, 540), (376, 580),
         (369, 603), (330, 622), (236, 622), (236, 346), (296, 337), (320, 327), (340, 315)],
    cut_shift=170,
    profile=[(352, 311), (350, 340), (354, 380), (366, 412), (388, 445), (399, 468), (394, 500), (386, 540),
             (376, 580), (369, 603)],
    # 槍桿與金屬箍：取母稿自己的槍桿，旋轉放到 DATO_036 的位置（手的上方、下巴前）。
    shaft=dict(src_pt=(330.0, 925.0), dst_pt=(24.5 * U, 53.5 * U), scale=1.14, theta=-22.9,
               poly=[(-10, 1004), (140, 937), (279, 874), (284, 858), (302, 846), (352, 831), (356, 834), (372, 858),
                     (394, 908), (413, 958), (350, 982), (323, 996), (160, 1067), (-10, 1143)]),
)
# DATO_036 右側的暗部（帽子後垂與後腦，x 56..80、y 8..50）與帽布的亮面
BACK36 = [(55.0, 7.0), (56.0, 19.0), (60.0, 24.0), (64.0, 29.0), (67.0, 34.0), (68.0, 40.0), (66.0, 45.0),
          (62.5, 49.0), (61.0, 52.0), (81.0, 53.0), (81.0, 5.0)]
BACK54_EXTRA = [(63.0, 44.0), (81.0, 44.0), (81.0, 62.0), (66.5, 62.0), (66.5, 81.0), (60.6, 81.0), (60.4, 68.0),
                (60.8, 58.0), (61.8, 50.0)]
DRAPE36 = [(74.6, 25.0), (77.6, 22.6), (81.0, 21.6), (81.0, 47.6), (77.0, 46.8), (73.6, 43.4), (72.0, 37.6), (73.6, 33.0),
           (72.6, 29.0)]
# DATO_036 左上的深藍垂穗（x 0..12、y 9..28）
STRANDS36 = [
    ([(11.2, 8.6), (8.2, 10.2), (5.0, 13.4), (3.0, 17.6), (2.2, 22.4), (2.9, 26.8)], 1.5),
    ([(12.0, 11.2), (9.4, 13.8), (7.4, 17.4), (6.6, 21.6), (7.6, 25.4), (9.2, 28.0)], 1.3),
    ([(6.2, 9.8), (3.0, 11.8), (0.8, 14.6), (-0.6, 18.0)], 1.1),
    ([(4.4, 15.4), (2.4, 19.0), (1.0, 23.2), (0.4, 27.0)], 0.8),
]


def prep_ares(hd):
    """母稿修補（來源座標）：頭帶綠 → 灰橄欖；遠側的眼眉換成底色並補上側臉輪廓線。"""
    c = S36
    r, g, b = hd.split()
    green = ImageChops.subtract(g, ImageChops.lighter(r, b)).point(lambda v: min(255, v * 14))
    box = Image.new('L', hd.size, 0)
    ImageDraw.Draw(box).rectangle((200, 60, 950, 400), fill=255)
    green = ImageChops.multiply(green, box.filter(ImageFilter.GaussianBlur(6)))
    olive = Image.merge('RGB', [g.point(lambda v: int(v * 0.95)), g.point(lambda v: int(v * 0.96)), g.point(lambda v: int(v * 0.78))])
    src = Image.composite(olive, hd, green)
    k = 3
    big = (hd.size[0] * k, hd.size[1] * k)
    cut = Image.new('L', big, 0)
    ImageDraw.Draw(cut).polygon([(x * k, y * k) for x, y in pb.chaikin([(float(x), float(y)) for x, y in c['cut']], 2)], fill=255)
    cut = cut.resize(hd.size, Image.LANCZOS)
    src = Image.composite(ImageChops.offset(src, c['cut_shift'], 0), src, cut)
    edge = Image.new('L', big, 0)
    pts = [(x * k, y * k) for x, y in smooth_open([(float(x) + 1.2, float(y)) for x, y in c['profile']], 3)]
    ImageDraw.Draw(edge).line(pts, fill=255, width=4 * k, joint='curve')
    edge = edge.resize(hd.size, Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.8))
    src = Image.composite(Image.new('RGB', hd.size, (70, 30, 18)), src, edge.point(lambda v: int(v * 0.85)))
    return src


def shaft_layer(hd):
    c = S36['shaft']
    k = 2
    m = Image.new('L', (SIZE * k, SIZE * k), 0)
    ImageDraw.Draw(m).polygon([(x * k, y * k) for x, y in c['poly']], fill=255)
    m = m.resize((SIZE, SIZE), Image.LANCZOS)
    th = math.radians(c['theta'])
    ct, st = math.cos(th), math.sin(th)
    (px, py), (qx, qy), s = c['src_pt'], c['dst_pt'], c['scale']

    def inv(tx, ty):
        ux, uy = (tx - qx) / s, (ty - qy) / s
        return px + ux * ct + uy * st, py - ux * st + uy * ct
    return pb.mesh_transform(hd, inv, step=8), pb.mesh_transform(m, inv, step=8)


def build_036(hd, tex, hand, pal, off=(0.0, 0.0), extra_shadow=None):
    c = S36
    src = prep_ares(hd)
    debug_save('s036_src.png', src)
    (ex, ey), (dx, dy), xs = c['src_eye'], c['dst_eye'], c['xs']
    fy = axis_map(c['yk'])
    base = pb.mesh_transform(src, lambda tx, ty: (ex + (tx - dx) / xs, fy(ty)), step=4)
    debug_save('s036_base.png', pb.gridded(base))
    out = base
    # 槍桿：畫在臉的後面（底圖是皮膚的地方不畫）。
    r, g, b = base.split()
    skin = ImageChops.subtract(r, b).point(lambda v: 255 if v > 45 else 0)
    lim = Image.new('L', (SIZE, SIZE), 0)
    ImageDraw.Draw(lim).rectangle((int(23.5 * U), 0, SIZE, int(70 * U)), fill=255)
    skin = ImageChops.multiply(skin, lim).filter(ImageFilter.GaussianBlur(1.5))
    shaft, sm = shaft_layer(hd)
    out = composite(out, shaft, ImageChops.multiply(sm, ImageChops.invert(skin)))
    # 右側暗部與帽布
    P = Painter((int(52 * U), 0, SIZE, SIZE))
    shadow = P.poly(BACK36, 2, 246, 1.3)
    if extra_shadow:
        shadow = ImageChops.lighter(shadow, P.poly(extra_shadow, 2, 246, 1.9))
    out = composite(out, solid((6, 8, 20)), full_mask(P, shadow))
    paint_cloth(P, DRAPE36, (12, 24, 78),
                folds=[([(73.0, 30.0), (73.4, 42.0), (76.4, 46.4)], 1.4), ([(79.2, 26.0), (78.8, 45.0)], 0.7)],
                lights=[([(75.6, 26.0), (75.2, 40.0)], 0.9)])
    layer, la = soft_result(P)
    out = composite(out, layer, la)
    # 左上垂穗
    P = Painter((0, int(6 * U), int(15 * U), int(31 * U)), outline=(4, 8, 30))
    for pts, w in STRANDS36:
        q = smooth_open(pts, 3)
        m = P.poly(taper_poly(q, w * 0.95, 0.3), 0)
        P.put(m, (6, 10, 46), [((26, 42, 108), P.line([(x - w * 0.16, y) for x, y in q[:len(q) * 2 // 3]], w * 0.2, 170, 0.1))],
              outline_w=0.0)
    layer, la = P.result()
    out = composite(out, layer, la)
    armor, aa = paint_shoulder(tex, pal, off)
    out = composite(out, armor, aa)
    out = composite(out, hand[0], hand[1])
    return finish(out), dict(warp={k: v for k, v in c.items()}, armor=pal['name'], armor_offset=list(off))


# ====================== 說話者 37（基底：說話者 5） ======================

S37 = dict(
    scale=1.43, src_mid=(606.5, 475.0), dst_mid=(616.0, 533.0),
    # 右側髮束往臉內側平移的量（來源 y → 來源像素）；髮流原本向右下斜，往下平移量加大，把髮束拉直並蓋住臉緣。
    shift_r=[(150.0, 0.0), (300.0, 20.0), (475.0, 60.0), (700.0, 95.0), (979.0, 100.0)],
    # 左側髮束：右側髮束左右鏡射，另加橫向與縱向位移，避免兩側逐絲相同。
    shift_l_extra=12.0, shift_l_dy=45.0,
    # 瀏海：左右兩半各取右側髮束上段（來源座標起點），左半鏡射。
    fringe=dict(x0=815.0, y0_r=262.0, y0_l=300.0, top=120.0, dark_root=0.40, dark_tip=0.70, sheen=0.22),
)
# DATO 像素座標
HAIR_R = [(58.0, 3.0), (56.0, 17.0), (58.4, 24.0), (58.6, 30.0), (58.5, 48.0), (57.6, 52.0), (56.0, 58.0), (53.8, 66.0),
          (52.6, 73.0), (52.0, 82.0)]          # 右側髮束內緣（由上到下），其右全是頭髮
HAIR_L = [(22.0, 3.0), (24.0, 17.0), (21.2, 24.0), (20.6, 30.0), (20.6, 48.0), (20.2, 52.0), (21.0, 58.0),
          (22.4, 66.0), (22.0, 72.0)]          # 左側髮束內緣（由上到下）
HAIR_L_END = (22.0, 4.6, 72.0, 75.4)       # 左側髮尾：x 由 22 到 4.6，y 由 72 到 75.4，再接外緣
HAIR_L_OUT = [(2.8, 68.5), (0.8, 62.0), (-2.0, 58.0)]
BG_PATCH = [(-2.0, 57.0), (19.8, 66.0), (20.2, 82.0), (-2.0, 82.0)]     # 髮尾以下、裸肩以上的底色（上半被髮束蓋住）
SHOULDER = [(-2.0, 77.9), (5.0, 77.0), (12.0, 75.6), (18.0, 73.8), (22.6, 72.4), (25.2, 71.8), (28.4, 76.0), (29.0, 82.0),
            (-2.0, 82.0)]
NECK_SH_L = [(19.0, 50.0), (21.8, 55.0), (23.2, 63.0), (24.2, 70.0), (24.8, 82.0), (19.0, 82.0)]
NECK_SH_R = [(46.4, 71.0), (50.0, 66.0), (54.0, 61.0), (58.0, 58.0), (60.0, 82.0), (45.6, 82.0)]


def wavy(x):
    """瀏海、髮尾與髮束內緣的起伏（DATO 像素），固定的正弦和。"""
    return 0.26 * math.sin(x * 0.9) + 0.13 * math.sin(x * 2.3 + 1.0) + 0.06 * math.sin(x * 5.1 + 2.0)


def wavy_edge(pts, amp=1.0, step=0.5):
    """折線每 step 個 DATO 像素取一點，橫向加上 wavy 起伏（給接近縱向的髮束內緣用）。"""
    out = []
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = max(1, int(abs(y1 - y0) / step))
        for i in range(n):
            t = i / n
            y = y0 + (y1 - y0) * t
            out.append((x0 + (x1 - x0) * t + amp * wavy(y * 1.7), y))
    out.append(pts[-1])
    return out


def poly_mask(pts, k=2, rounds=0, blur=0.0):
    """DATO 像素座標的多邊形 → 母稿大小的 L 遮罩。"""
    if rounds:
        pts = pb.chaikin(pts, rounds)
    m = Image.new('L', (SIZE * k, SIZE * k), 0)
    ImageDraw.Draw(m).polygon([(x * U * k, y * U * k) for x, y in pts], fill=255)
    m = m.resize((SIZE, SIZE), Image.LANCZOS)
    return m.filter(ImageFilter.GaussianBlur(blur * U)) if blur else m


def v_ramp(y0, y1):
    """縱向漸層遮罩：y0（DATO 像素）以上為 0，y1 以下為 255。"""
    col = Image.new('L', (1, SIZE), 0)
    for y in range(SIZE):
        col.putpixel((0, y), int(round(255 * pb.smoothstep(y0 * U, y1 * U, y))))
    return col.resize((SIZE, SIZE))


def avg_color(im, box):
    px = list(im.crop(box).getdata())
    n = len(px)
    return tuple(int(round(sum(p[i] for p in px) / n)) for i in range(3))


def build_037(hd, tex):
    c = S37
    s = c['scale']
    (mx, my), (dx, dy) = c['src_mid'], c['dst_mid']
    f = c['fringe']

    def base_inv(tx, ty):
        return mx + (tx - dx) / s, my + (ty - dy) / s

    base = pb.mesh_transform(hd, base_inv, step=4)
    debug_save('s037_base.png', pb.gridded(base))
    shift_r = pb.pchip([k[0] for k in c['shift_r']], [k[1] for k in c['shift_r']])

    def r_inv(tx, ty):
        sy = my + (ty - dy) / s
        return mx + (tx - dx) / s + shift_r(sy), sy

    def l_inv(tx, ty):
        sy = my + (ty - dy) / s + c['shift_l_dy']
        return mx + (dx - tx) / s + shift_r(sy) + c['shift_l_extra'], sy

    def fringe_inv(tx, ty):
        if tx >= dx:
            return f['x0'] + (tx - dx) / s, f['y0_r'] + (ty - f['top']) / s
        return f['x0'] + (dx - tx) / s, f['y0_l'] + (ty - f['top']) / s

    layer_r = pb.mesh_transform(hd, r_inv, step=4)
    layer_l = pb.mesh_transform(hd, l_inv, step=4)
    layer_f = pb.mesh_transform(hd, fringe_inv, step=4)
    skin = avg_color(hd, (400, 930, 440, 970))
    skin_dark = (int(skin[0] * 0.62), int(skin[1] * 0.46), int(skin[2] * 0.38))
    bg = avg_color(hd, (10, 400, 120, 520))

    out = base
    # 頸側陰影（蓋掉轉職前的立領金邊）
    for poly in (NECK_SH_L, NECK_SH_R):
        out = composite(out, solid(skin_dark), poly_mask(poly, rounds=2, blur=0.6))
    # 瀏海：上緣漸入頭頂，下緣參差；額頭上先壓一道投影。
    n = 96
    xs = [17.0 + (61.0 - 17.0) * i / n for i in range(n + 1)]
    fr_poly = [(17.0, 5.0), (61.0, 5.0)] + [(x, 17.1 + wavy(x * 2.2)) for x in reversed(xs)]
    fm = ImageChops.multiply(poly_mask(fr_poly, k=3), v_ramp(6.8, 10.6))
    cast = shift(poly_mask(fr_poly, blur=0.9), 0, int(1.3 * U))
    cast = ImageChops.multiply(cast, v_ramp(13.5, 16.5))
    out = composite(out, solid(skin_dark), scale_l(cast, 0.6))
    # 瀏海壓暗：髮根處最暗，往髮梢回亮（DATO_037 的瀏海比兩側髮束暗）。
    dark = composite(layer_f.point(lambda v: int(v * f['dark_tip'])), layer_f.point(lambda v: int(v * f['dark_root'])),
                     v_ramp(9.0, 17.0))
    sheen = ImageChops.multiply(v_ramp(10.6, 13.2), ImageChops.invert(v_ramp(13.4, 16.2)))
    dark = composite(dark, layer_f.point(lambda v: min(255, int(v * 1.05))), scale_l(sheen, f['sheen']))
    out = composite(out, dark, fm)
    # 左下角：底色與裸肩
    out = composite(out, solid(bg), poly_mask(BG_PATCH, rounds=2))
    P = Painter((0, int(70 * U), int(31 * U), SIZE), outline=(96, 40, 24))
    sm = P.poly(SHOULDER, 2)
    hi = tuple(min(255, int(v * 1.06)) for v in skin)
    P.put(sm, skin, [
        (skin_dark, P.poly([(19, 71), (26, 71), (26, 82), (21, 82)], 0, 170, 1.2)),
        (hi, P.ellipse((8.0, 80.5), 6.0, 2.2, 150, 1.2)),
        (skin_dark, P.line([(-2.0, 78.3), (5.0, 77.4), (12.0, 76.0), (18.0, 74.2), (22.6, 72.8)], 0.5, 150, 0.35)),
    ], outline_w=0.16)
    sl, sa = P.result()
    soft_r = poly_mask([(-2, 70), (22.6, 70), (24.0, 82), (-2, 82)], blur=1.0)
    out = composite(out, sl, ImageChops.multiply(sa, soft_r))
    # 兩側髮束：先在臉上壓投影，再蓋髮束。
    rm = poly_mask(wavy_edge(smooth_open(HAIR_R, 2), 0.45) + [(82.0, 82.0), (82.0, 3.0)], k=3)
    xe = [HAIR_L_END[0] + (HAIR_L_END[1] - HAIR_L_END[0]) * i / 40 for i in range(41)]
    end = [(x, HAIR_L_END[2] + (HAIR_L_END[3] - HAIR_L_END[2]) * pb.smoothstep(0.0, 0.6, (HAIR_L_END[0] - x) / (HAIR_L_END[0] - HAIR_L_END[1]))
            + 0.8 * wavy(x * 1.3)) for x in xe]
    lm = poly_mask([(-2.0, 3.0)] + wavy_edge(smooth_open(HAIR_L, 2), 0.45) + end + HAIR_L_OUT, k=3)
    top = v_ramp(3.2, 10.8)
    rm_t = ImageChops.multiply(rm, top)
    lm_t = ImageChops.multiply(lm, top)
    # 左上角留給底圖（鏡射來的底色與左上角的底色深淺不同）
    lm_t = ImageChops.multiply(lm_t, ImageChops.invert(poly_mask([(-2.0, -2.0), (9.0, -2.0), (-2.0, 22.0)], blur=1.2)))
    for m, off in ((rm_t, -int(1.3 * U)), (lm_t, int(1.3 * U))):
        sh = shift(m.filter(ImageFilter.GaussianBlur(0.9 * U)), off, 0)
        out = composite(out, solid(skin_dark), scale_l(sh, 0.72))
    # 左側髮尾壓暗
    tail_dark = ImageChops.multiply(v_ramp(64.0, 74.5), poly_mask([(-2, 60), (24, 60), (24, 78), (-2, 78)], blur=1.0))
    layer_l = composite(layer_l, layer_l.point(lambda v: int(v * 0.5)), scale_l(tail_dark, 0.8))
    out = composite(out, layer_r, rm_t)
    out = composite(out, layer_l, lm_t)
    debug_save('s037_masks.png', Image.merge('RGB', [rm_t, lm_t, fm]))
    return finish(out), dict(warp={k: v for k, v in c.items()}, skin_sample=list(skin), bg_sample=list(bg))


# ====================== 比較圖與收據 ======================

def make_compare(rows):
    cell, pad, label = 400, 8, 18
    cols = 4
    w = cols * cell + (cols + 1) * pad
    h = len(rows) * (cell + label + pad) + pad
    sheet = Image.new('RGB', (w, h), (24, 24, 28))
    d = ImageDraw.Draw(sheet)
    for r, items in enumerate(rows):
        y = pad + r * (cell + label + pad)
        for i, (name, im, mode) in enumerate(items):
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


SUMMARY = {
    33: '基底 party-001（說話者 1）。反向網格重新構圖：橫向以眼、鼻尖定位並把右緣壓在耳前，縱向下顎多放大。'
        '轉職前立領以衣領線上方的底色與頸部往下延伸取代；右下肩甲（金邊、灰綠甲片、藍寶石、金色鑲線）與頸甲程式重畫；'
        '後腦壓暗並補頭帶尾；左下握拳的手取 DATO_033 的原版重建貼片加浮雕光與筆觸紋理。',
    51: '與 33 同一張構圖與同一隻手，只把肩甲、頸甲邊條的金色換成藍色、寶石換成白青色（DATO_051 與 DATO_033 的差異只在這裡）。',
    35: '基底 party-003（說話者 3 哈瓦特）。等比 1.36 倍放大到 DATO_035 的特寫構圖；耳朵以右側頭髮覆蓋；'
        '轉職前的銀肩甲、藍衣金邊與左下銀領不取樣，改把上方的鬍鬚往下拉長補滿；肩甲同 33，往上平移 9 個 DATO 像素並畫出下段甲片與飾條。',
    36: '基底 party-004（說話者 4 亞雷斯）。母稿先修補：頭帶綠色改灰橄欖、遠側的眼眉額換成底色並補側臉輪廓線（DATO_036 是側臉）。'
        '反向網格重新構圖後，把母稿自己的槍桿與金屬箍旋轉放到手的上方、下巴後面；右側帽子後垂壓暗並補帽布；左上補深藍垂穗；'
        '肩甲同 33；手同 33。',
    54: '與 36 同一張構圖，肩甲換成藍邊白青寶石並往右下平移 (5, 5) 個 DATO 像素，肩甲左側到頸部之間補暗部（DATO_054 與 DATO_036 的差異只在這裡）。',
    37: '基底 party-005（說話者 5）。臉等比 1.43 倍放大。髮型照 DATO_037 重構：瀏海取母稿右側髮束上段（左半鏡射）蓋住額頭並壓暗；'
        '右側髮束往臉內側平移並拉直；左側髮束為右側髮束的鏡射（另加位移）；髮束在臉上壓投影；'
        '左下角補底色與裸肩，頸側以陰影蓋掉轉職前的立領金邊。',
}


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')] or ['all']
    todo = [n for n in TARGETS if 'all' in args or str(n) in args]
    tex = pb.brush_texture()
    dato = {n: Image.open(pb.ORIG % n) for n in TARGETS}
    hd = {k: Image.open(pb.PROTO + v).convert('RGB') for k, v in HD.items()}
    for im in hd.values():
        assert im.size == (SIZE, SIZE)
    hand = hand_patch(dato[33], tex)
    results, infos = {}, {}

    def keep(n, im, info):
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (n, im.mode, im.size)
        name = 'speaker-%03d-master.png' % n
        im.save(os.path.join(OUT_DIR, name), optimize=True)
        results[n] = im
        infos[name] = dict(method='HD 基底變形', base=HD[BASE_OF[n]], source='DATO_%03d_m0.png' % n,
                           summary=SUMMARY[n], **info)

    if 33 in todo:
        keep(33, *build_033(hd[1], tex, hand, GOLD))
    if 51 in todo:
        keep(51, *build_033(hd[1], tex, hand, BLUE))
    if 35 in todo:
        keep(35, *build_035(hd[3], tex))
    if 36 in todo:
        keep(36, *build_036(hd[4], tex, hand, GOLD))
    if 54 in todo:
        keep(54, *build_036(hd[4], tex, hand, BLUE, (5.0, 5.0), BACK54_EXTRA))
    if 37 in todo:
        keep(37, *build_037(hd[5], tex))
    if DEBUG:
        for n in results:
            row = Image.new('RGB', (SIZE * 2 + 8, SIZE), (0, 0, 0))
            row.paste(dato[n].convert('RGB').resize((SIZE, SIZE), Image.NEAREST), (0, 0))
            row.paste(results[n], (SIZE + 8, 0))
            debug_save('dbg_%03d.png' % n, pb.gridded(row.resize((1608, 800), Image.LANCZOS), 1000))
    if 'all' not in args:
        for n in sorted(results):
            name = 'speaker-%03d-master.png' % n
            print(name, pb.sha256_file(os.path.join(OUT_DIR, name)))
        return

    rows = []
    for n in TARGETS:
        b = BASE_OF[n]
        rows.append([
            ('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato[n], 'nearest'),
            ('HD base party-%03d (speaker %d)' % (b, b), hd[b], 'hd'),
            ('P1 master (HD base warp)', results[n], 'hd'),
            ('P1 master at 80x80, x5 nearest', results[n], 'small'),
        ])
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    receipt = dict(
        schema='fd2-hd-portrait-p1-receipt-v1',
        date='2026-12-10',
        subject='說話者 33、51、35、36、54、37 的 HD 對白頭像母稿候選（#320 P1 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_p1.py', library='pilot_build.py', image='fd2-assets-local:20261209',
                  python=sys.version.split()[0], pillow=Image.__version__, deterministic=True, network='none',
                  library_mount='/tool（映像的 /lib 是系統函式庫目錄，不能被掛載蓋掉）'),
        methods={
            'HD 基底變形': '轉職前本人的 HD 母稿以反向網格（Image.MESH、雙三次）重新構圖到轉職後 DATO 的取景，'
                       '臉保留母稿的筆觸；轉職後才有的裝備以多邊形、漸層、描邊、浮雕光與筆觸紋理程式重畫，'
                       '筆觸紋理取自 captain116 母稿面甲平面的高通亮度。',
            '原版重建貼片': '握拳的手沒有 HD 來源，取 DATO_033 左下角（x 0..28、y 53..79）以 pilot_build.reconstruct 重建，'
                        '加浮雕光與筆觸紋理後貼上；33、51、36、54 共用。',
        },
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in TARGETS]
        + [entry(pb.PROTO + HD[k], host_proto + HD[k]) for k in sorted(HD)]
        + [entry(pb.PROTO + pb.HD_CAPTAIN, host_proto + pb.HD_CAPTAIN)],
        outputs=[entry(os.path.join(OUT_DIR, 'speaker-%03d-master.png' % n), 'speaker-%03d-master.png' % n) for n in TARGETS]
        + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_p1.py'),
                       entry(os.path.abspath(pb.__file__), 'lib/pilot_build.py')],
        details=infos,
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

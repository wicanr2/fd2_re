#!/usr/bin/env python3
"""HD 對白頭像 N3 批（#320）：說話者 117、119、120、122、123、124、125、126 的母稿候選。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                               原版 80x80 頭像（調色盤圖）
  /proto/captain116-portrait-style-a-v1-master.png    筆觸紋理來源（pilot_build.brush_texture）
  /tool/pilot_build.py（run.sh 掛載）                 試作批函式庫
輸出（/out）：
  speaker-NNN-master.png（1254x1254、RGB）、compare.png、receipt.json

做法：全部是「原版重建」。pilot_build.reconstruct() 逐張調類別與墨線，
再用本檔的 Paint（多邊形、變寬筆畫、橢圓，3 倍超取樣）依原版像素位置補畫眼睛、眉、嘴與髮絲，
最後 pilot_build.finish_recon() 加筆觸紋理、縮到 1254。無亂數，同輸入重跑位元組相同。

用法：build.py                  全部重建，寫 8 張母稿、compare.png 與 receipt.json
      build.py 117 p120:24,34,68,56   檢視模式（不寫母稿）：見 preview()
"""
import json
import math
import os
import sys

for _d in ('/tool', '/pylib'):
    if os.path.isfile(os.path.join(_d, 'pilot_build.py')):
        sys.path.insert(0, _d)
        LIB_DIR = _d
        break
import pilot_build as pb
from PIL import Image, ImageChops, ImageDraw, ImageFilter

SPEAKERS = (117, 119, 120, 122, 123, 124, 125, 126)
BIG = pb.BIG
U = BIG / 80.0          # 原版 1 像素在重建畫布上的寬度
SS = 3
HD_BG = pb.HD_BG


# ====================== 補畫工具 ======================

def catmull(pts, closed=False, per=10):
    """Catmull-Rom 取樣，曲線通過每個控制點。回傳 (點, 參數 t)；t 以控制點序號計。"""
    n = len(pts)
    if n < 3:
        out, ts = [], []
        for i in range(n - 1):
            for k in range(per):
                f = k / float(per)
                out.append((pts[i][0] + (pts[i + 1][0] - pts[i][0]) * f, pts[i][1] + (pts[i + 1][1] - pts[i][1]) * f))
                ts.append(i + f)
        out.append(pts[-1])
        ts.append(float(n - 1))
        return out, ts
    out, ts = [], []
    segs = n if closed else n - 1
    for i in range(segs):
        if closed:
            p0, p1, p2, p3 = pts[(i - 1) % n], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]
        else:
            p0 = pts[i - 1] if i > 0 else (2 * pts[0][0] - pts[1][0], 2 * pts[0][1] - pts[1][1])
            p1, p2 = pts[i], pts[i + 1]
            p3 = pts[i + 2] if i + 2 < n else (2 * pts[-1][0] - pts[-2][0], 2 * pts[-1][1] - pts[-2][1])
        for k in range(per):
            f = k / float(per)
            f2, f3 = f * f, f * f * f
            q = []
            for c in range(2):
                q.append(0.5 * ((2 * p1[c]) + (-p0[c] + p2[c]) * f + (2 * p0[c] - 5 * p1[c] + 4 * p2[c] - p3[c]) * f2
                                + (-p0[c] + 3 * p1[c] - 3 * p2[c] + p3[c]) * f3))
            out.append((q[0], q[1]))
            ts.append(i + f)
    if not closed:
        out.append(pts[-1])
        ts.append(float(n - 1))
    return out, ts


def ellipse_pts(cx, cy, rx, ry, rot=0.0, n=40):
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    out = []
    for i in range(n):
        a = 2 * math.pi * i / n
        x, y = rx * math.cos(a), ry * math.sin(a)
        out.append((cx + x * c - y * s, cy + x * s + y * c))
    return out


class Paint:
    """在重建畫布上補畫。座標、寬度與模糊量都以原版像素為單位（像素 (x,y) 的中心是 x+0.5, y+0.5）。"""

    def __init__(self, img):
        self.img = img
        self.cover = Image.new('L', img.size, 0)
        self.count = 0

    def _mask(self, shapes, box):
        x0, y0, x1, y1 = box
        m = Image.new('L', ((x1 - x0) * SS, (y1 - y0) * SS), 0)
        d = ImageDraw.Draw(m)
        for kind, data in shapes:
            if kind == 'poly':
                d.polygon([((x * U - x0) * SS, (y * U - y0) * SS) for x, y in data], fill=255)
            else:
                cx, cy, r = data
                d.ellipse(((cx - r) * U * SS - x0 * SS, (cy - r) * U * SS - y0 * SS,
                           (cx + r) * U * SS - x0 * SS, (cy + r) * U * SS - y0 * SS), fill=255)
        return m.reduce(SS)

    @staticmethod
    def _bounds(shapes):
        xs, ys = [], []
        for kind, data in shapes:
            if kind == 'poly':
                xs += [p[0] for p in data]
                ys += [p[1] for p in data]
            else:
                cx, cy, r = data
                xs += [cx - r, cx + r]
                ys += [cy - r, cy + r]
        return min(xs), min(ys), max(xs), max(ys)

    def _put(self, shapes, color, a, blur, clip):
        bx0, by0, bx1, by1 = self._bounds(shapes)
        pad = blur * 3 + 0.5
        x0 = max(0, int(math.floor((bx0 - pad) * U)))
        y0 = max(0, int(math.floor((by0 - pad) * U)))
        x1 = min(BIG, int(math.ceil((bx1 + pad) * U)))
        y1 = min(BIG, int(math.ceil((by1 + pad) * U)))
        if x1 <= x0 or y1 <= y0:
            return
        box = (x0, y0, x1, y1)
        m = self._mask(shapes, box)
        if blur > 0:
            m = m.filter(ImageFilter.GaussianBlur(blur * U))
        if clip is not None:
            cm = self._mask(clip, box)
            m = ImageChops.multiply(m, cm.filter(ImageFilter.GaussianBlur(0.06 * U)))
        if a < 1.0:
            m = m.point(lambda v: int(v * a + 0.5))
        reg = self.img.crop(box)
        reg = Image.composite(Image.new('RGB', reg.size, tuple(color)), reg, m)
        self.img.paste(reg, box)
        self.cover.paste(ImageChops.lighter(self.cover.crop(box), m), box)
        self.count += 1

    @staticmethod
    def shape_poly(pts, smooth=True):
        return [('poly', catmull(pts, closed=True)[0] if smooth else list(pts))]

    @staticmethod
    def shape_ell(cx, cy, rx, ry, rot=0.0):
        return [('poly', ellipse_pts(cx, cy, rx, ry, rot))]

    @staticmethod
    def shape_stroke(pts, w):
        """變寬筆畫：w 是單一寬度或每個控制點的寬度。"""
        n = len(pts)
        ws = [float(w)] * n if isinstance(w, (int, float)) else [float(v) for v in w]
        assert len(ws) == n
        sp, ts = catmull(pts)
        shapes = []
        prev = None
        for i, (p, t) in enumerate(zip(sp, ts)):
            k = min(int(t), n - 2)
            f = t - k
            hw = (ws[k] + (ws[k + 1] - ws[k]) * f) / 2.0
            a = sp[i - 1] if i > 0 else sp[i]
            b = sp[i + 1] if i + 1 < len(sp) else sp[i]
            dx, dy = b[0] - a[0], b[1] - a[1]
            ln = math.hypot(dx, dy) or 1.0
            nx, ny = -dy / ln, dx / ln
            cur = (p, (nx * hw, ny * hw), hw)
            if hw > 0.01:
                shapes.append(('disc', (p[0], p[1], hw)))
            if prev is not None:
                (q, (ox, oy), _) = prev
                shapes.append(('poly', [(q[0] + ox, q[1] + oy), (p[0] + cur[1][0], p[1] + cur[1][1]),
                                        (p[0] - cur[1][0], p[1] - cur[1][1]), (q[0] - ox, q[1] - oy)]))
            prev = cur
        return shapes

    def stroke(self, pts, w, color, a=1.0, blur=0.0, clip=None):
        self._put(self.shape_stroke(pts, w), color, a, blur, clip)

    def poly(self, pts, color, a=1.0, blur=0.0, clip=None, smooth=True):
        self._put(self.shape_poly(pts, smooth), color, a, blur, clip)

    def ell(self, cx, cy, rx, ry, color, a=1.0, blur=0.0, rot=0.0, clip=None):
        self._put(self.shape_ell(cx, cy, rx, ry, rot), color, a, blur, clip)


def erase(im, rect, targets, fill):
    """pixel_fix 用：框內屬於 targets 的索引改成 fill（把原版的眼睛像素換成眼窩底色，再補畫）。"""
    px = im.load()
    x0, y0, x1, y1 = rect
    out = {}
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if px[x, y] in targets:
                out[(x, y)] = fill
    return out


# ====================== 各說話者的設定 ======================

def strand_lines(P, r, classes, rings, ink='ink'):
    """髮絲：沿墨線（髮束輪廓）外側固定距離畫平行細線。rings：[(距離, 線寬, 顏色, 不透明度)]，畫布像素。
    只畫在 classes 指定的填色類別裡。"""
    region = None
    for name in classes:
        if name in r['masks']:
            region = r['masks'][name] if region is None else ImageChops.lighter(region, r['masks'][name])
    if region is None or ink not in r['ink']:
        return
    base = r['ink'][ink].point(lambda v: 255 if v > 96 else 0)
    for dist, width, color, a in rings:
        inner = base.filter(ImageFilter.MaxFilter(2 * dist + 1))
        outer = inner.filter(ImageFilter.MaxFilter(2 * width + 1))
        ring = ImageChops.subtract(outer, inner).filter(ImageFilter.GaussianBlur(1.3))
        m = ImageChops.multiply(ring, region).point(lambda v: int(v * a))
        P.img = Image.composite(Image.new('RGB', P.img.size, tuple(color)), P.img, m)


def cfg_117(im):
    cls = {88: 'tealL', 89: 'tealL', 93: 'tealD', 94: 'tealD', 95: 'tealD'}
    fix = erase(im, (42, 32, 56, 33), {62, 63, 60, 58}, 56)
    fix.update(erase(im, (42, 34, 56, 35), {62, 63, 60, 58, 56, 40, 41, 42, 185}, 47))
    fix[(34, 57)] = 34
    fix[(36, 57)] = 34
    cfg = dict(bg_color=HD_BG, ink={254}, ink2={60, 61, 62, 63, 38, 39}, classes=cls, pixel_fix=fix,
               detail=[(0, 0, 22, 80), (62, 36, 80, 80), (0, 0, 80, 5)], sigma_d=4.5, detail_t=0.84)
    return cfg, dict(teal=0.35, tealL=0.35, tealD=0.3, cyan=0.35, graygreen=0.35)


def eye(P, sclera, iris, lid, lid_w, lower, glints, white=(249, 204, 174), ring=(46, 2, 0), mid=(120, 44, 18),
        pupil=(24, 0, 0), lid_color=(40, 2, 0), lower_color=(120, 40, 16), shade=(124, 50, 34), shade_a=0.7):
    """依原版像素位置補畫一隻眼睛。sclera：眼白輪廓；iris：(cx, cy, rx, ry)；lid：上眼線控制點。"""
    clip = P.shape_poly(sclera)
    P.poly(sclera, white)
    # 上眼瞼投在眼白上的陰影：把眼白輪廓往下移一點、反向當遮罩不易做，改畫一條沿上眼線的寬柔筆。
    P.stroke(lid, [w * 1.9 for w in lid_w], shade, shade_a, 0.28, clip)
    cx, cy, rx, ry = iris
    P.ell(cx, cy, rx, ry, ring, clip=clip)
    P.ell(cx, cy + 0.06 * ry, rx * 0.74, ry * 0.74, mid, 1.0, 0.10, clip=clip)
    P.ell(cx, cy - 0.12 * ry, rx * 0.72, ry * 0.5, ring, 0.55, 0.16, clip=clip)
    P.ell(cx, cy, rx * 0.40, ry * 0.40, pupil, 1.0, 0.05, clip=clip)
    P.stroke(lid, lid_w, lid_color)
    if lower:
        P.stroke(lower, [0.18] + [0.3] * (len(lower) - 2) + [0.18], lower_color, 0.75, 0.05)
    for gx, gy, gr, gc in glints:
        P.ell(gx, gy, gr, gr, gc)


def paint_117(P, r):
    strand_lines(P, r, ('teal', 'tealL', 'tealD'), [(6, 2, (124, 154, 174), 0.35)])
    strand_lines(P, r, ('cyan',), [(6, 2, (128, 150, 142), 0.3)])
    # 眼罩繫繩（原版是一格寬的斜線，重建成串珠，改畫成連續的繩子）。
    cord = [(53.9, 5.1), (41.6, 16.4), (29.3, 27.7)]
    P.stroke(cord, 2.0, (0, 0, 0))
    P.stroke(cord, 0.62, (150, 66, 28))
    P.stroke([(x - 0.12, y - 0.12) for x, y in cord], 0.2, (206, 124, 70), 0.9)
    # 眉
    brow = (50, 4, 0)
    P.stroke([(36.5, 28.2), (36.6, 29.6), (37.6, 30.6)], [0.3, 0.45, 0.7], brow)
    P.stroke([(37.6, 30.6), (41.0, 30.9), (44.2, 29.7), (47.4, 28.7), (49.7, 28.4)], [0.7, 1.45, 1.2, 0.95, 0.8], brow)
    P.stroke([(51.2, 27.7), (53.5, 27.1), (57.6, 26.4)], [0.75, 0.55, 0.2], brow)
    # 眼
    eye(P, sclera=[(44.3, 35.5), (46.0, 34.2), (48.6, 33.6), (52.0, 33.6), (54.9, 34.3), (56.4, 35.5),
                   (53.6, 36.35), (49.6, 36.55), (46.4, 36.3)],
        iris=(49.3, 35.0, 2.2, 1.95),
        lid=[(43.1, 35.4), (44.8, 34.0), (47.5, 33.1), (51.0, 32.9), (54.3, 33.3), (56.5, 34.2), (57.9, 35.0)],
        lid_w=[0.3, 1.0, 1.55, 1.7, 1.5, 1.0, 0.3],
        lower=[(45.2, 36.1), (48.6, 36.75), (52.6, 36.65), (55.9, 35.9)],
        glints=[(51.3, 35.2, 0.46, (255, 250, 242)), (48.0, 34.5, 0.24, (255, 232, 214))])
    P.stroke([(56.3, 34.1), (57.7, 33.5), (58.8, 32.6)], [0.6, 0.35, 0.1], (40, 2, 0))
    P.stroke([(45.0, 31.9), (48.5, 31.3), (52.5, 31.3), (55.8, 31.9)], [0.2, 0.35, 0.35, 0.2], (110, 36, 14), 0.6, 0.08)
    # 嘴
    P.stroke([(29.3, 55.3), (31.6, 55.7), (35.0, 55.6), (38.6, 55.4), (41.2, 54.6)], [0.25, 0.55, 0.6, 0.5, 0.2], (40, 0, 0))
    # 下唇的亮點（原版是 (34,57)、(36,57) 兩個淺色像素），畫成一道唇彩反光。
    P.ell(35.5, 57.45, 1.7, 0.42, (238, 140, 130), 0.55, 0.15)
    P.ell(34.6, 57.35, 0.5, 0.25, (250, 200, 190), 0.9, 0.05)
    P.ell(36.6, 57.35, 0.45, 0.23, (250, 200, 190), 0.9, 0.05)


def cfg_119(im):
    cls = {k: 'hair' for k in (59, 60, 61, 62, 63)}
    cls.update({k: 'cloth' for k in (75, 76, 77, 78, 79, 92, 93, 94, 95)})
    fix = erase(im, (40, 27, 48, 27), {41, 42, 216}, 44)
    fix[(46, 25)] = 63
    cfg = dict(bg_color=HD_BG, ink={254, 244, 245}, classes=cls, pixel_fix=fix)
    return cfg, dict(graygreen=0.4, hair=0.3, cloth=0.35)


def paint_119(P, r):
    strand_lines(P, r, ('hair',), [(6, 2, (132, 30, 12), 0.45), (15, 2, (20, 0, 0), 0.4), (24, 1, (110, 20, 8), 0.25)])
    eye(P, sclera=[(40.5, 27.25), (42.4, 26.55), (45.5, 26.25), (48.4, 26.55), (49.8, 27.35), (47.6, 28.05),
                   (44.5, 28.2), (42.0, 27.9)],
        iris=(45.5, 26.85, 1.5, 1.45),
        lid=[(39.7, 27.5), (41.5, 26.4), (44.5, 25.75), (47.6, 25.85), (49.8, 26.6), (50.9, 27.5)],
        lid_w=[0.25, 0.9, 1.25, 1.25, 0.9, 0.25],
        lower=[(41.6, 28.0), (44.5, 28.4), (47.7, 28.25), (49.6, 27.6)],
        glints=[(46.4, 26.45, 0.36, (255, 246, 236))],
        white=(252, 212, 186), ring=(36, 0, 0), mid=(104, 34, 12), shade=(110, 40, 24), shade_a=0.7)
    # 嘴
    P.stroke([(27.5, 43.4), (31.0, 43.6), (34.5, 43.5), (36.3, 43.9), (38.0, 44.7)], [0.2, 0.35, 0.55, 0.5, 0.2],
             (146, 58, 28), 0.9, 0.04)


def cfg_120(im):
    fix = erase(im, (31, 41, 46, 43), {62, 63, 194}, 57)
    fix.update(erase(im, (31, 41, 46, 43), {40, 186}, 47))
    fix.update(erase(im, (54, 43, 64, 46), {62, 63, 194}, 57))
    fix.update(erase(im, (54, 43, 64, 46), {40}, 47))
    fix.update(erase(im, (42, 42, 43, 44), {60}, 46))
    fix[(65, 41)] = 56
    cls = {k: 'hair' for k in (56, 57, 58, 59, 60)}
    cfg = dict(bg_color=HD_BG, ink={254, 79}, ink2={62, 63}, classes=cls, pixel_fix=fix)
    return cfg, dict(teal=0.35, hair=0.3)


def paint_120(P, r):
    strand_lines(P, r, ('teal',), [(6, 2, (64, 104, 134), 0.35)])
    brow = (64, 6, 2)
    P.stroke([(34.6, 34.3), (37.4, 35.4), (39.6, 36.6), (41.8, 37.7), (44.0, 38.8), (46.6, 39.8)],
             [0.3, 0.8, 1.0, 1.25, 1.3, 0.8], brow)
    P.stroke([(57.3, 42.0), (60.5, 40.8), (63.6, 40.0), (67.2, 39.4)], [0.7, 1.15, 1.05, 0.5], brow)
    gold = (255, 240, 164)
    eye(P, sclera=[(31.5, 42.5), (33.0, 41.4), (36.0, 41.05), (39.6, 41.4), (42.4, 42.3), (43.7, 43.7),
                   (41.5, 44.2), (38.0, 44.1), (34.5, 43.9), (32.4, 43.3)],
        iris=(35.3, 42.35, 2.35, 2.2),
        lid=[(30.6, 42.7), (32.2, 41.2), (35.5, 40.45), (39.6, 40.65), (42.9, 41.6), (44.8, 43.1)],
        lid_w=[0.3, 1.05, 1.5, 1.4, 0.95, 0.3],
        lower=[(32.6, 43.7), (36.0, 44.45), (40.0, 44.5), (43.5, 43.9)],
        glints=[(35.5, 41.55, 0.5, gold), (41.5, 43.5, 0.3, (236, 248, 248))], ring=(44, 0, 0), mid=(108, 30, 12))
    P.stroke([(31.0, 42.2), (30.0, 41.5), (29.3, 40.6)], [0.5, 0.3, 0.1], (40, 2, 0))
    eye(P, sclera=[(54.3, 45.4), (55.6, 44.0), (58.5, 43.45), (61.6, 43.8), (63.7, 44.9), (64.3, 46.3),
                   (62.5, 47.1), (59.5, 47.2), (56.5, 46.9), (55.0, 46.3)],
        iris=(57.7, 45.1, 2.35, 2.2),
        lid=[(53.6, 45.7), (55.0, 43.9), (58.3, 42.85), (61.7, 43.15), (63.9, 44.4), (65.0, 45.9)],
        lid_w=[0.3, 1.05, 1.5, 1.4, 0.95, 0.3],
        lower=[(55.2, 46.6), (58.5, 47.5), (62.0, 47.4), (64.4, 46.6)],
        glints=[(57.5, 44.55, 0.5, gold), (61.6, 46.3, 0.28, (255, 240, 226))], ring=(44, 0, 0), mid=(108, 30, 12))
    # 鼻
    P.stroke([(43.6, 52.4), (43.5, 54.0), (45.0, 55.6), (47.5, 56.6), (50.5, 57.5), (52.6, 56.6)],
             [0.25, 0.4, 0.5, 0.5, 0.45, 0.25], (160, 68, 32), 0.8, 0.05)
    P.stroke([(53.5, 46.0), (53.5, 50.5), (53.4, 55.6)], [0.3, 0.55, 0.3], (170, 74, 34), 0.6, 0.08)


def cfg_122(im):
    cls = {k: 'stone' for k in (52, 53, 54, 55, 112, 113, 114, 115, 116, 117, 118)}
    cfg = dict(bg_color=HD_BG, ink={254, 244, 245}, ink2={119}, classes=cls, d0=8.0, d1=30.0, sigma_w=7.0)
    return cfg, dict(stone=0.5)


def cfg_123(im):
    cls = {k: 'hair' for k in (174, 176, 177, 178, 179, 180, 181, 182, 183)}
    cfg = dict(bg_color=HD_BG, ink={254, 79, 78, 77, 99, 100, 101, 110, 111}, ink2={72, 73, 74, 75, 76}, ink2_t=0.6, classes=cls,
               d0=40.0, d1=150.0)
    return cfg, dict(hair=0.3, graygreen=0.35, cyan=0.35)


def cfg_124(im):
    cls = {185: 'fur1', 186: 'fur1', 187: 'fur2', 188: 'fur2', 189: 'fur2', 190: 'fur3', 191: 'fur3', 96: 'fur3',
           97: 'fur3'}
    cls.update({k: 'fur4' for k in (31, 98, 99, 100, 101, 102)})
    cfg = dict(bg_color=HD_BG, ink={254, 244}, classes=cls)
    return cfg, dict(fur1=0.25, fur2=0.3, fur3=0.3, fur4=0.3)


def cfg_125(im):
    cls = {37: 'redD', 38: 'redD', 39: 'redD', 151: 'red', 197: 'gold', 198: 'gold', 199: 'gold'}
    cls.update({k: 'flame' for k in (147, 148, 149, 150)})
    lights = {41, 42, 43, 44, 45, 46, 57}
    fix = erase(im, (23, 34, 32, 35), lights, 62)
    fix.update(erase(im, (44, 34, 52, 35), lights, 62))
    cfg = dict(bg_color=HD_BG, ink={254}, ink2={59, 60, 61, 62, 63}, classes=cls, pixel_fix=fix)
    return cfg, dict(red=0.3, redD=0.3, gold=0.35)


def paint_125(P, r):
    strand_lines(P, r, ('red', 'redD'), [(6, 2, (236, 72, 40), 0.35)])
    def mx(pts):
        return [(76.0 - x, y) for x, y in pts]
    sclera = [(23.7, 34.3), (25.5, 33.85), (27.5, 34.05), (29.6, 34.7), (31.5, 35.65), (29.5, 36.05), (27.5, 35.85),
              (25.4, 35.25)]
    lid = [(23.2, 34.4), (25.5, 33.7), (27.8, 33.9), (30.0, 34.6), (31.9, 35.7)]
    for flip in (False, True):
        f = mx if flip else (lambda pts: pts)
        cx = 76.0 - 27.7 if flip else 27.7
        gx = 76.0 - 27.35 if flip else 27.35
        eye(P, sclera=f(sclera), iris=(cx, 34.95, 1.05, 1.0), lid=f(lid), lid_w=[0.2, 0.5, 0.6, 0.5, 0.2], lower=None,
            glints=[(gx, 34.6, 0.2, (255, 246, 236))], white=(244, 192, 156), ring=(40, 0, 0), mid=(128, 48, 20),
            shade=(120, 44, 24), shade_a=0.5)
        # 鼻翼
        P.stroke(f([(32.4, 50.5), (33.4, 49.7), (35.0, 49.55)]), [0.25, 0.55, 0.3], (158, 76, 44), 0.85, 0.05)
    P.stroke([(34.8, 53.05), (36.6, 52.75), (38.0, 52.9), (39.4, 52.75), (41.2, 53.05)], [0.2, 0.5, 0.55, 0.5, 0.2],
             (146, 60, 32), 0.9, 0.04)


def cfg_126(im):
    cfg = dict(bg_color=HD_BG, ink={254}, ink2={75, 76, 77, 78, 79}, ink2_t=0.6)
    return cfg, dict(teal=0.4, blue=0.4, ltblue=0.3)


def paint_122(P, r):
    strand_lines(P, r, ('stone',), [(5, 2, (198, 160, 114), 0.3)])


def paint_123(P, r):
    # 眼睛的兩處亮點：原版是 (44,31) 與 (49,34) 的白色像素，重建後偏灰，補成清楚的白點。
    P.ell(44.5, 31.55, 0.66, 0.58, (235, 251, 251), 1.0, 0.04)
    P.ell(49.5, 34.5, 0.52, 0.52, (235, 251, 251), 1.0, 0.04)


def paint_126(P, r):
    strand_lines(P, r, ('teal', 'blue'), [(6, 2, (86, 126, 170), 0.28)])
    P.stroke([(37.2, 47.5), (39.5, 47.55), (41.5, 47.6), (43.2, 47.5), (44.8, 47.3)], [0.2, 0.4, 0.6, 0.4, 0.2],
             (156, 66, 34), 0.9, 0.04)


def paint_none(P, r):
    pass


CFG = {117: cfg_117, 119: cfg_119, 120: cfg_120, 122: cfg_122, 123: cfg_123, 124: cfg_124, 125: cfg_125,
       126: cfg_126}
PAINT = {117: paint_117, 119: paint_119, 120: paint_120, 122: paint_122, 123: paint_123, 125: paint_125, 126: paint_126}
NOTES = {
    117: '墨線只留純黑，臉部深褐線與唇線當第二墨線；頭髮分三個色階類別，髮區用窄模糊保留波紋，沿墨線加細亮線。'
         '補畫：眉、眼（上眼線、眼白、虹膜、瞳孔、亮點）、嘴線、下唇反光、眼罩繫繩。'
         '已知差異：原版眼部是 4 列高的深色塊，HD 版眼白面積較大；繫繩由一格寬斜線改成連續繩；'
         '下唇兩個亮點改成一道反光；頭帶前的髮絲與繫繩交叉處有串珠狀殘留。',
    119: '頭髮色階 59–63 另成一類，衣領深藍併成一類。補畫：眼（原版是眉下陰影裡的窄縫）、嘴線、頭髮沿墨線的亮暗細線。'
         '已知差異：眼型比原版稍開；遠側眼窩維持重建色塊；頭髮沒有逐束重畫；項鍊成串珠狀。',
    120: '頭髮色階 56–60 另成一類，臉上同色階的陰影（眼窩、頸部）邊緣隨之變銳利。補畫：雙眉、雙眼、鼻翼與鼻樑線。'
         '已知差異：眼白面積比原版略大；髮上高光與右頰邊緣有串珠狀殘留；耳環、藍唇沿用重建。',
    122: '石面 52–55、112–118 併成一類，類別內窄色距漸層；最暗的 119 當第二墨線；沿墨線加細亮線。未補畫五官。'
         '已知差異：原版的硬稜面變柔；墨線旁有小點殘留。',
    123: '淺藍 174–183 當頭髮；深藍 72–76 當第二墨線，橫過臉的斜向髮絲成連續線；輪廓旁的深灰綠反鋸齒像素併入墨線；'
         '白臉與灰階用寬色距漸層。補畫：眼睛的兩個白點。'
         '已知差異：眼型沿用重建的黑色塊，沒有補虹膜（原版像素無法判讀）；左側底色換成 HD 藍，其餘藍色波紋當頭髮保留；'
         '下顎輪廓旁仍有少量點狀殘留。',
    124: '毛分成 4 個色階類別以保留鋸齒毛束。未補畫。'
         '已知差異：毛束邊緣與臉部黑線旁有串珠狀、點狀殘留；整體比原版柔。',
    125: '墨線只留純黑；臉部紋樣 59–63 當第二墨線；頭髮分亮紅與暗紅兩類，沿墨線加細亮線。'
         '補畫：雙眼（左右鏡射同一組形狀，原版像素也左右鏡射）、鼻翼、嘴線。'
         '已知差異：原版眼縫只有 4 個淺色像素，HD 版補了虹膜與瞳孔；右側頭髮的網點（原版抖色）成串珠狀；上方兩角的枝狀物成色塊。',
    126: '墨線只留純黑；藍色細線 75–79 當第二墨線；裝甲沿墨線加細亮線。補畫：嘴線。'
         '已知差異：面罩左側的細碎紋路成串珠狀；紅色目鏡、角飾沿用重建。',
}


# ====================== 建置、比較圖與收據 ======================

CACHE = os.path.join(pb.OUT_DIR, 'work', 'cache')


def save_cache(n, r):
    os.makedirs(CACHE, exist_ok=True)
    r['image'].save(os.path.join(CACHE, '%03d_image.png' % n))
    for key in ('masks', 'ink'):
        for name, m in r[key].items():
            m.save(os.path.join(CACHE, '%03d_%s_%s.png' % (n, key, name)))


def load_cache(n):
    r = dict(image=Image.open(os.path.join(CACHE, '%03d_image.png' % n)).convert('RGB'), masks={}, ink={}, info={})
    for f in sorted(os.listdir(CACHE)):
        parts = f[:-4].split('_', 2)
        if parts[0] == '%03d' % n and parts[1] in ('masks', 'ink'):
            r[parts[1]][parts[2]] = Image.open(os.path.join(CACHE, f)).convert('L')
    return r


def build_one(n, tex, cached=False, finish=True):
    im = Image.open(pb.ORIG % n)
    cfg, tex_cfg = CFG[n](im)
    if cached:
        r = load_cache(n)
    else:
        r = pb.reconstruct(im, cfg)
        if tex is None or not finish:
            save_cache(n, r)
    P = Paint(r['image'].copy())
    PAINT.get(n, paint_none)(P, r)
    r['image'] = P.img
    r['ink'] = dict(r['ink'])
    r['ink']['zz_paint'] = P.cover
    if not finish:
        return im, P.img, {}
    out = pb.finish_recon(r, tex, tex_cfg)
    assert out.mode == 'RGB' and out.size == (pb.SIZE, pb.SIZE)
    info = dict(method='原版重建加補畫', source='DATO_%03d_m0.png' % n, recon=r['info'],
                texture=tex_cfg, paint_ops=P.count, notes=NOTES.get(n, ''))
    return im, out, info


def preview(args):
    """檢視用：N 重建並存快取；pN 用快取只重跑補畫；N:x0,y0,x1,y1 另存局部放大。不加紋理。"""
    os.makedirs(os.path.join(pb.OUT_DIR, 'work'), exist_ok=True)
    for a in args:
        spec, _, crop = a.partition(':')
        cached = spec.startswith('p')
        n = int(spec.lstrip('p'))
        dato, out, _ = build_one(n, None, cached=cached, finish=False)
        if crop:
            x0, y0, x1, y1 = [int(v) for v in crop.split(',')]
            k = min(40, 800 // max(x1 - x0, y1 - y0))
            w, h = (x1 - x0) * k, (y1 - y0) * k
            sheet = Image.new('RGB', (2 * w, h))
            sheet.paste(dato.convert('RGB').crop((x0, y0, x1, y1)).resize((w, h), Image.NEAREST), (0, 0))
            sheet.paste(out.crop((int(x0 * U), int(y0 * U), int(x1 * U), int(y1 * U))).resize((w, h), Image.LANCZOS), (w, 0))
            sheet.save(os.path.join(pb.OUT_DIR, 'work', 'crop_%03d.png' % n))
        sheet = Image.new('RGB', (1600, 800))
        sheet.paste(dato.convert('RGB').resize((800, 800), Image.NEAREST), (0, 0))
        sheet.paste(out.resize((800, 800), Image.LANCZOS), (800, 0))
        sheet.save(os.path.join(pb.OUT_DIR, 'work', 'prev_%03d.png' % n))
        print(a, 'preview', flush=True)


def make_compare(rows):
    cell, pad, label = 400, 8, 18
    w = 3 * cell + 4 * pad
    h = len(rows) * (cell + label + pad) + pad
    sheet = Image.new('RGB', (w, h), (24, 24, 28))
    d = ImageDraw.Draw(sheet)
    for r, (n, dato, out) in enumerate(rows):
        y = pad + r * (cell + label + pad)
        tiles = [('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato.convert('RGB').resize((cell, cell), Image.NEAREST)),
                 ('N3 master (rebuilt from DATO)', out.resize((cell, cell), Image.LANCZOS)),
                 ('master at 80x80, x5 nearest', out.resize((80, 80), Image.LANCZOS).resize((cell, cell), Image.NEAREST))]
        for i, (name, tile) in enumerate(tiles):
            x = pad + i * (cell + pad)
            d.text((x, y + 3), name, fill=(230, 230, 230))
            sheet.paste(tile, (x, y + label))
    return sheet


def main():
    args = sys.argv[1:]
    if args:
        preview(args)
        return
    tex = pb.brush_texture()
    rows, infos = [], {}
    for n in SPEAKERS:
        dato, out, info = build_one(n, tex)
        name = 'speaker-%03d-master.png' % n
        out.save(os.path.join(pb.OUT_DIR, name), optimize=True)
        rows.append((n, dato, out))
        infos[name] = info

    cmp_path = os.path.join(pb.OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    receipt = dict(
        schema='fd2-hd-portrait-pilot-receipt-v1',
        date='2026-12-10',
        subject='說話者 117、119、120、122、123、124、125、126 的 HD 對白頭像母稿候選（#320 N3 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_n3.py', library='pilot_build.py', image='fd2-assets-local:20261209',
                  python=sys.version.split()[0], pillow=Image.__version__, deterministic=True, network='none',
                  library_mount=LIB_DIR,
                  mount_note='函式庫掛在 /tool：映像的 /lib 是 /usr/lib 的符號連結，掛到 /lib 會蓋掉動態載入器，python3 無法啟動。'),
        methods={
            '原版重建加補畫': 'pilot_build.reconstruct()：80x80 調色盤圖分成填色類別與墨線類別，輪廓追蹤、平滑後填色，'
                        '類別內以色距核加高斯模糊做漸層，墨線變細後疊上。逐張調類別、墨線索引與細節參數。'
                        '眼睛、眉、嘴與髮絲依原版像素位置以多邊形、變寬筆畫與橢圓補畫（3 倍超取樣），顏色取自原版調色盤。'
                        'pilot_build.finish_recon()：分類別加筆觸紋理（取自 captain116 母稿面甲平面的高通亮度），縮到 1254，輕度銳化。'
                        '底色換成既有 HD 母稿的藍 (10,46,130)。',
        },
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in SPEAKERS]
        + [entry(pb.PROTO + pb.HD_CAPTAIN, host_proto + pb.HD_CAPTAIN)],
        outputs=[entry(os.path.join(pb.OUT_DIR, name), name) for name in sorted(infos)] + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_n3.py'),
                       entry(os.path.join(LIB_DIR, 'pilot_build.py'), 'lib/pilot_build.py')],
        details=infos,
        status='母稿候選，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(pb.OUT_DIR, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True,
                  default=lambda o: sorted(o) if isinstance(o, (set, frozenset)) else str(o))
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

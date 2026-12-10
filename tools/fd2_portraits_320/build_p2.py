#!/usr/bin/env python3
"""HD 對白頭像 P2 批（#320）：說話者 38、56、40、42、43 的母稿候選。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                      原版 80x80 頭像
  /proto/*-portrait-style-a-*-master.png     轉職前本人的 HD 母稿（1254x1254）
  /tool/pilot_build.py                       試作批函式庫（唯讀）
輸出（/out）：
  speaker-038-master.png、speaker-056-master.png、speaker-040-master.png、
  speaker-042-master.png、speaker-043-master.png、compare.png、receipt.json

做法全部是「HD 基底變形」：轉職前本人的 HD 母稿先在來源座標去掉轉職後沒有的配件
（衣領、頭帶、頸圈），再以反向網格放大定位成 DATO 的構圖，最後在目標座標用程式重畫
轉職後才有的裝備與髮絲。Pillow 加純 Python，無亂數，同輸入重跑位元組相同。

函式庫掛載點用 /tool（run.sh）：映像的 /lib 是指向 usr/lib 的符號連結，把目錄掛到 /lib 會蓋掉
動態連結器，python3 起不來。
"""
import json
import math
import os
import sys

LIB = '/tool' if os.path.isfile('/tool/pilot_build.py') else '/pylib'
sys.path.insert(0, LIB)

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont  # noqa: E402
import pilot_build as pb  # noqa: E402

SIZE = pb.SIZE
U = SIZE / 80.0            # 一個 DATO 像素等於多少母稿像素
OUT_DIR = '/out'
HD = {
    38: 'party-006-portrait-style-a-v2-master.png',
    56: 'party-006-portrait-style-a-v2-master.png',
    40: 'celia-portrait-style-a-v1-master.png',
    42: 'marin-portrait-style-a-v1-master.png',
    43: 'sophia-portrait-style-a-v1-master.png',
}
ORDER = (38, 56, 40, 42, 43)
OUTLINE = (10, 12, 30)


# ====================== 共用工具 ======================

def lam(fn, **kw):
    return pb.lam(fn, **kw)


def px(pts, dx=0.0, dy=0.0):
    """DATO 像素座標轉母稿座標。"""
    return [((x + dx) * U, (y + dy) * U) for x, y in pts]


def chaikin_open(pts, rounds=2):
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


def curve(pts, dy=0.0):
    f = pb.pchip([p[0] for p in pts], [p[1] for p in pts])
    return lambda x: f(x) + dy


def solid(color, size=SIZE):
    return Image.new('RGB', (size, size), color)


def avg_color(img, box):
    return img.crop(box).resize((1, 1), Image.BOX).getpixel((0, 0))


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def scale_l(mask, k):
    return mask.point(lambda v: min(255, int(v * k)))


def below_mask(fn, soft=1.2, size=SIZE):
    """y >= fn(x) 的區域（L）。"""
    m = Image.new('L', (size, size), 0)
    d = ImageDraw.Draw(m)
    for x in range(size):
        y = fn(float(x))
        if y < size:
            d.line([(x, max(0.0, y)), (x, size)], fill=255)
    return m.filter(ImageFilter.GaussianBlur(soft)) if soft else m


def poly_mask(pts, soft=0.0, size=SIZE):
    m = Image.new('L', (size, size), 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return m.filter(ImageFilter.GaussianBlur(soft)) if soft else m


def key_mask(img, fn):
    r, g, b = img.split()
    return lam(fn, r=r, g=g, b=b).convert('L')


def hsmooth(img, factor=8):
    """只做橫向平均：去掉往下延伸時留下的直條紋。"""
    w, h = img.size
    return img.resize((w // factor, h), Image.BOX).resize((w, h), Image.BICUBIC)


def pull_down(line, band):
    """line(x) 以下不再取樣：往下的畫面由線上方 band 高度的內容漸近延伸。"""
    def f(x, y):
        top = line(x) - band
        if y > top:
            y = top + band * (1.0 - math.exp(-(y - top) / band))
        return x, y
    return f


def pull_up(line, band):
    def f(x, y):
        bot = line(x) + band
        if y < bot:
            y = bot - band * (1.0 - math.exp(-(bot - y) / band))
        return x, y
    return f


def make_warp(cfg):
    """來源錨點對到目標錨點，橫直分開縮放，可加傾斜與鼻部位移（往四分之三側面靠）。"""
    ax, ay = cfg['src']
    dx, dy = cfg['dst']
    sx, sy = cfg['sx'], cfg['sy']
    th = math.radians(cfg.get('tilt_deg', 0.0))
    ct, st = math.cos(th), math.sin(th)
    yaw = cfg.get('yaw', 0.0)
    nose = cfg.get('nose')

    def inv(tx, ty):
        rx, ry = tx - dx, ty - dy
        qx = dx + rx * ct - ry * st
        qy = dy + rx * st + ry * ct
        if yaw:
            g = math.exp(-0.5 * (((qx - nose[0]) / nose[2]) ** 2 + ((qy - nose[1]) / nose[3]) ** 2))
            qx += yaw * g
        return ax + (qx - dx) / sx, ay + (qy - dy) / sy

    def fwd(p):
        tx, ty = dx + (p[0] - ax) * sx, dy + (p[1] - ay) * sy
        for _ in range(60):
            qx, qy = inv(tx, ty)
            tx += (p[0] - qx) * sx * 0.7
            ty += (p[1] - qy) * sy * 0.7
        return tx, ty
    return inv, fwd


def finish(img, percent=40):
    return img.filter(ImageFilter.UnsharpMask(radius=2.0, percent=percent, threshold=2)).convert('RGB')


class Painter:
    """目標座標的程式繪製圖層：多邊形、漸層光影、描邊、筆觸紋理。2 倍超取樣。"""

    def __init__(self, k=2, outline=OUTLINE):
        self.k = k
        self.n = SIZE * k
        self.outline = outline
        self.img = Image.new('RGB', (self.n, self.n), outline)
        self.alpha = Image.new('L', (self.n, self.n), 0)
        self.texw = Image.new('L', (self.n, self.n), 0)

    def sc(self, pts):
        return [(x * self.k, y * self.k) for x, y in pts]

    def poly(self, pts, rounds=2):
        m = Image.new('L', (self.n, self.n), 0)
        ImageDraw.Draw(m).polygon(self.sc(pb.chaikin(pts, rounds) if rounds else pts), fill=255)
        return m

    def soft(self, fn, sigma):
        m = Image.new('L', (self.n, self.n), 0)
        fn(ImageDraw.Draw(m))
        return m.filter(ImageFilter.GaussianBlur(sigma * self.k))

    def sline(self, pts, width, fill=255, sigma=3.0, rounds=2):
        q = self.sc(chaikin_open(pts, rounds))
        return self.soft(lambda d: d.line(q, fill=fill, width=max(1, int(round(width * self.k))), joint='curve'), sigma)

    def sell(self, cx, cy, rx, ry, fill=255, sigma=3.0):
        k = self.k
        return self.soft(lambda d: d.ellipse(((cx - rx) * k, (cy - ry) * k, (cx + rx) * k, (cy + ry) * k), fill=fill), sigma)

    def spoly(self, pts, fill=255, sigma=10.0):
        q = self.sc(pts)
        return self.soft(lambda d: d.polygon(q, fill=fill), sigma)

    def bevel(self, mask, lit, width=5.0, amount=0.9):
        """輪廓內側一圈亮邊，只留受光那一側（lit 為受光區遮罩）。"""
        inner = mask.filter(ImageFilter.GaussianBlur(width * self.k))
        edge = ImageChops.multiply(ImageChops.invert(inner), mask)
        return scale_l(ImageChops.multiply(edge, lit), amount)

    def put(self, mask, base, lights=(), tex=0.0):
        layer = Image.new('RGB', (self.n, self.n), base)
        for color, m in lights:
            layer = Image.composite(Image.new('RGB', (self.n, self.n), color), layer, m)
        self.img = Image.composite(layer, self.img, mask)
        self.alpha = ImageChops.lighter(self.alpha, mask)
        self.texw = Image.composite(Image.new('L', (self.n, self.n), int(round(255 * tex))), self.texw, mask)

    def stroke(self, pts, width=4.0, rounds=2, closed=True, color=None):
        if closed:
            q = self.sc(pb.chaikin(pts, rounds) if rounds else pts)
            q = q + [q[0]]
        else:
            q = self.sc(chaikin_open(pts, rounds))
        w = max(1, int(round(width * self.k)))
        ImageDraw.Draw(self.img).line(q, fill=color or self.outline, width=w, joint='curve')
        ImageDraw.Draw(self.alpha).line(q, fill=255, width=w, joint='curve')
        ImageDraw.Draw(self.texw).line(q, fill=0, width=w, joint='curve')

    def disc(self, cx, cy, r, color):
        k = self.k
        box = ((cx - r) * k, (cy - r) * k, (cx + r) * k, (cy + r) * k)
        ImageDraw.Draw(self.img).ellipse(box, fill=color)
        ImageDraw.Draw(self.alpha).ellipse(box, fill=255)
        ImageDraw.Draw(self.texw).ellipse(box, fill=0)

    def ribbon(self, pts, width, base, light, ow=3.0, rounds=2):
        """有描邊的細帶（鑲邊線）：外黑、內色、中央一道亮線。"""
        self.stroke(pts, width + 2 * ow, rounds, closed=False)
        self.stroke(pts, width, rounds, closed=False, color=base)
        if light is not None:
            self.stroke(pts, max(1.0, width * 0.35), rounds, closed=False, color=light)

    def strand(self, pts, w0, w1, color, rounds=3):
        """由粗到細的髮絲（圓點連續蓋印）。"""
        q = chaikin_open(pts, rounds)
        k = self.k
        di = ImageDraw.Draw(self.img)
        da = ImageDraw.Draw(self.alpha)
        dense = []
        for i in range(len(q) - 1):
            x0, y0 = q[i]
            x1, y1 = q[i + 1]
            steps = max(1, int(math.hypot(x1 - x0, y1 - y0) * k / 1.0))
            for s in range(steps):
                t = s / float(steps)
                dense.append((x0 + (x1 - x0) * t, y0 + (y1 - y0) * t))
        dense.append(q[-1])
        n = len(dense)
        for i, (x, y) in enumerate(dense):
            t = i / float(max(1, n - 1))
            r = (w0 + (w1 - w0) * t) * k / 2.0
            box = (x * k - r, y * k - r, x * k + r, y * k + r)
            di.ellipse(box, fill=color)
            da.ellipse(box, fill=255)

    def result(self, tex=None, soften=0.0):
        img = self.img
        if tex is not None:
            img = pb.apply_texture(img, tex.resize((self.n, self.n), Image.BICUBIC), self.texw)
        alpha = self.alpha
        if soften:
            alpha = alpha.filter(ImageFilter.GaussianBlur(soften * self.k))
        return img.resize((SIZE, SIZE), Image.LANCZOS), alpha.resize((SIZE, SIZE), Image.LANCZOS)


# ====================== 說話者 38、56：DATO_038／DATO_056（基底 party-006） ======================

BRAND = dict(src=(505.0, 455.0), dst=(575.0, 420.0), sx=1.48, sy=1.48)
# 目標座標：衣領金邊上方的線。線以下不取樣衣領，由線上方的頸部與頭髮往下延伸。
BRAND_COLLAR = [(0.0, 1108.0), (480.0, 1108.0), (540.0, 1125.0), (600.0, 1172.0), (642.0, 1205.0),
                (790.0, 1125.0), (938.0, 1065.0), (1086.0, 1028.0), (1254.0, 994.0)]
BRAND_BAND = 35.0
SPIKE_SHIFT = (-2.5, 2.0)   # DATO 像素：HD 臉的下巴比原版前伸，尖刺往左下讓開
GEAR = dict(
    spike_base=(198, 214, 210), spike_light=(240, 247, 244), spike_mid=(140, 160, 150), spike_dark=(74, 90, 84),
    teal_base=(36, 72, 102), teal_light=(64, 108, 138), teal_dark=(10, 24, 48),
    rim_base=(52, 82, 162), rim_light=(98, 130, 208), rim_cap=(134, 164, 228), rim_dark=(26, 46, 116),
    dome_base=(150, 182, 182), dome_light=(236, 246, 246), dome_dark=(66, 96, 102),
    neck_shadow=(96, 40, 22),
)
# 以下多邊形都是 DATO 像素座標。
SPIKE_A = [(-1.5, 43.6), (4, 47.5), (8, 51), (12, 55.5), (16, 60), (19, 63.2), (20.6, 66.5), (21, 70), (20.5, 74.6),
           (11.5, 75.4), (9.5, 71), (7.2, 65.5), (5, 60), (2.8, 54.5), (0.8, 50), (-1.5, 47.5)]
SPIKE_B = [(11.3, 38.2), (13.2, 39.6), (16, 42.4), (19, 45.4), (22, 48.5), (24.6, 51.6), (25.2, 54.8), (24.6, 56.8),
           (20.2, 57.6), (19, 54), (17, 50.3), (15, 46.3), (13, 42)]
COLLAR = [(17.0, 57.0), (25.5, 57.5), (28.5, 61.5), (31, 67), (38, 70), (39, 82), (6, 82), (7, 75)]
ARMOR_PLATE = [(58.6, 47.6), (62, 45.8), (66, 45.2), (72, 45.8), (82, 46.5), (82, 82), (59.6, 82), (60.2, 71),
               (59.2, 63), (58.6, 56)]
ARMOR_RIM = [(54.6, 82), (55.6, 74), (55.9, 68), (54.5, 62), (53.5, 56), (53.7, 50.5), (55, 46.6), (58, 43.8),
             (62, 42.8), (66.5, 42.8), (72, 43.6), (82, 45), (82, 49.4), (72, 48.2), (66, 47.4), (62, 47.6),
             (59.8, 49.2), (59.3, 56), (59.9, 63), (60.7, 71), (60.3, 82)]
SHOULDER_56 = [(53, 84), (53, 71), (55.5, 67), (59.5, 64), (64.5, 62.6), (69.5, 63.2), (73.6, 66),
               (76.4, 70.6), (78.4, 76), (80, 84)]


def brand_base(src):
    """放大定位，衣領以上方的頸部往下延伸取代。"""
    inv0, fwd = make_warp(BRAND)
    line = curve(BRAND_COLLAR)

    def inv(tx, ty):
        top = line(tx) - BRAND_BAND
        if ty > top:
            ty = top + BRAND_BAND * (1.0 - math.exp(-(ty - top) / BRAND_BAND))
        return inv0(tx, ty)
    base = pb.mesh_transform(src, inv, step=4)
    deep = below_mask(curve(BRAND_COLLAR, -BRAND_BAND + 10.0), soft=14.0)
    deep = ImageChops.multiply(deep, poly_mask([(600, 0), (SIZE, 0), (SIZE, SIZE), (600, SIZE)], soft=10.0))
    base = Image.composite(hsmooth(base), base, deep)
    return base, fwd


def paint_collar(tex):
    """左下的藍綠護肩布面（在臉與頸後面）。"""
    G = GEAR
    p = Painter()
    c = px(COLLAR)
    m = p.poly(c, 2)
    p.put(m, G['teal_base'], [
        (G['teal_light'], p.sell(27 * U, 76 * U, 5 * U, 5 * U, 190, 26)),
        (G['teal_dark'], p.sell(34 * U, 70.5 * U, 6 * U, 3.2 * U, 235, 20)),
        (G['teal_dark'], p.spoly(px([(6, 77), (21, 78), (21, 82), (6, 82)]), 220, 14)),
        (G['teal_dark'], p.sline(px([(26, 58), (29, 63), (31.5, 68)]), 26, 150, 10)),
    ], tex=0.55)
    p.stroke(c, 4.0, 2)
    # 藍色鑲邊：沿大尖刺右側往下，底部轉向左；另一道在布面中央。
    p.ribbon(px([(21.2, 57.6), (22.6, 62), (23.0, 68), (23.3, 74.5), (22.2, 77.6), (16, 78.4), (9.5, 78.2)]),
             13.0, G['rim_base'], G['rim_light'])
    p.ribbon(px([(30.6, 71.5), (31.8, 74.5), (30.8, 77.5), (31.6, 82)]), 9.0, G['rim_base'], G['rim_light'])
    return p.result(tex)


def paint_spikes(tex):
    """左下兩根象牙色尖刺（最前景）。"""
    G = GEAR
    p = Painter()
    dx, dy = SPIKE_SHIFT
    for poly, shade, hi, base_cut in (
            (SPIKE_B, [(12.4, 40.2), (15.6, 47.4), (18.4, 53), (20, 57)], [(13.6, 40.6), (18.5, 45.6), (23, 50.6)],
             [(19.6, 57.4), (24.8, 56.6)]),
            (SPIKE_A, [(-1, 48.5), (3.4, 57), (7.6, 67), (10.6, 74.6)], [(1, 46.4), (9, 53.4), (16.6, 61.6)],
             [(11.2, 75.2), (20.6, 74.4)])):
        q = px(poly, dx, dy)
        m = p.poly(q, 1)
        p.put(m, G['spike_base'], [
            (G['spike_mid'], p.sline(px(shade, dx + 1.6, dy - 0.4), 3.4 * U, 200, 14)),
            (G['spike_dark'], p.sline(px(shade, dx + 0.5, dy), 1.5 * U, 215, 6)),
            (G['spike_light'], p.sline(px(hi, dx + 0.5, dy + 1.5), 1.6 * U, 210, 9)),
            (G['spike_dark'], p.sline(px(base_cut, dx, dy), 1.6 * U, 190, 8)),
        ], tex=0.45)
        p.stroke(q, 4.0, 1)
    return p.result(tex)


def paint_armor38(tex):
    """右側的藍色肩甲：護頸邊、甲片、圓釘、鑲邊線（DATO_038 才有）。"""
    G = GEAR
    p = Painter()
    lit = p.spoly(px([(52, 40), (82, 40), (52, 82)]), 255, 60)
    plate = px(ARMOR_PLATE)
    pm = p.poly(plate, 2)
    p.put(pm, G['teal_base'], [
        (G['teal_light'], p.sell(66 * U, 66 * U, 5.5 * U, 7 * U, 150, 40)),
        (G['teal_dark'], p.spoly(px([(72, 46), (82, 46), (82, 82), (76, 82)]), 215, 40)),
        (G['teal_dark'], p.sline(px([(60.5, 50), (60.6, 60), (61.6, 70), (61.2, 82)]), 26, 170, 10)),
        (G['teal_dark'], p.sline(px([(60, 49.6), (66, 48.6), (74, 49.6), (82, 50.6)]), 26, 190, 10)),
        (G['teal_light'], p.bevel(pm, lit, 5.0, 0.5)),
    ], tex=0.6)
    p.stroke(plate, 4.0, 2)
    # 鑲邊線
    for pts in ([(64.8, 59.8), (64.6, 63.4), (65.6, 67.2), (68.2, 70.6), (72.4, 72.2), (82, 72.8)],
                [(72.8, 48.6), (74.4, 53.8), (73.4, 59.4), (70, 62.6)],
                [(82, 63.2), (75.4, 63.8), (73.4, 65.8), (74.6, 68.2), (82, 68.6)],
                [(63.6, 82), (63, 76), (64.4, 72)]):
        p.ribbon(px(pts), 8.0, G['rim_base'], G['rim_light'])
    # 圓釘
    cx, cy = 67.0 * U, 54.0 * U
    p.disc(cx, cy, 5.5 * U, p.outline)
    p.disc(cx, cy, 5.1 * U, G['rim_base'])
    ring = Image.new('L', (p.n, p.n), 0)
    ImageDraw.Draw(ring).ellipse(((cx - 5.1 * U) * 2, (cy - 5.1 * U) * 2, (cx + 5.1 * U) * 2, (cy + 5.1 * U) * 2), fill=255)
    p.put(ring, G['rim_base'], [(G['rim_light'], p.sell(cx - 2.2 * U, cy - 2.6 * U, 3.4 * U, 3.0 * U, 220, 12)),
                               (G['rim_dark'], p.sell(cx + 2.6 * U, cy + 3.0 * U, 3.2 * U, 3.0 * U, 220, 12))], tex=0.3)
    p.disc(cx, cy, 4.3 * U, p.outline)
    dome = Image.new('L', (p.n, p.n), 0)
    ImageDraw.Draw(dome).ellipse(((cx - 3.9 * U) * 2, (cy - 3.9 * U) * 2, (cx + 3.9 * U) * 2, (cy + 3.9 * U) * 2), fill=255)
    p.put(dome, G['dome_base'], [
        (G['dome_dark'], p.sell(cx + 1.6 * U, cy + 2.2 * U, 3.2 * U, 2.6 * U, 220, 14)),
        (G['dome_light'], p.sell(cx - 0.6 * U, cy - 0.9 * U, 2.2 * U, 1.9 * U, 235, 12)),
        ((250, 253, 253), p.sell(cx + 0.5 * U, cy - 0.5 * U, 0.75 * U, 0.7 * U, 255, 4)),
    ], tex=0.35)
    # 護頸邊
    rim = px(ARMOR_RIM)
    rm = p.poly(rim, 2)
    p.put(rm, G['rim_base'], [
        (G['rim_dark'], p.sline(px([(59.4, 50), (58.6, 57), (59.2, 64), (60, 72), (59.6, 82)]), 28, 215, 9)),
        (G['rim_dark'], p.spoly(px([(70, 42), (82, 44), (82, 50), (70, 49)]), 225, 22)),
        (G['rim_dark'], p.spoly(px([(54, 74), (61, 74), (61, 82), (54, 82)]), 150, 30)),
        (G['rim_light'], p.sline(px([(55.4, 51), (55.3, 57), (56.6, 63.5), (57.6, 70), (57.4, 82)]), 22, 205, 9)),
        (G['rim_light'], p.sline(px([(57.4, 46.4), (61, 45), (66, 44.8), (70, 45.4)]), 16, 190, 8)),
        (G['rim_cap'], p.sell(57.0 * U, 47.2 * U, 2.0 * U, 1.5 * U, 225, 8)),
        (G['rim_cap'], p.bevel(rm, lit, 5.0, 0.7)),
    ], tex=0.55)
    p.stroke(rim, 4.0, 2)
    img, alpha = p.result(tex)
    k = p.k
    shadow = p.sline(px([(54.2, 46), (52.6, 56), (53.6, 64), (54.6, 72), (53.8, 82)]), 46, 170, 20)
    return img, alpha, shadow.resize((SIZE, SIZE), Image.LANCZOS)


def paint_shoulder56(base, tex):
    """DATO_056 右下是裸露的頸肩：在往下延伸的頸部右側補一塊背光的肩膀，邊緣往頭髮裡淡出。"""
    near = avg_color(base, (int(51 * U), int(73 * U), int(54 * U), int(77 * U)))
    mid = mix(near, (150, 74, 40), 0.55)
    dark = mix(near, (62, 24, 12), 0.85)
    p = Painter()
    m = p.poly(px(SHOULDER_56), 2)
    # 整張鋪色、只用多邊形當不透明度：邊緣淡出時不會帶進描邊色。
    p.put(Image.new('L', (p.n, p.n), 255), near, [
        (mid, p.spoly(px([(60, 58), (84, 58), (84, 84), (63, 84)]), 235, 42)),
        (dark, p.spoly(px([(69, 58), (84, 58), (84, 84), (74, 84)]), 225, 40)),
        (dark, p.sline(px([(55.5, 66), (59.5, 63), (64.5, 61.6), (69.5, 62.2), (73.6, 65), (76.4, 69.6)]),
                       2.4 * U, 150, 22)),
    ], tex=0.2)
    p.alpha = m
    img, alpha = p.result(tex, soften=11.0)
    return img, alpha


def build_brand(src, tex, with_armor):
    base, fwd = brand_base(src)
    bg = key_mask(base, lambda v: (v['b'] - v['r'] - 50) * 8)
    bg = ImageChops.darker(bg, key_mask(base, lambda v: (v['b'] - v['g'] - 30) * 8))
    info = dict(warp=dict(BRAND), collar_line=BRAND_COLLAR, collar_band=BRAND_BAND, spike_shift_dato_px=SPIKE_SHIFT)
    out = base
    if not with_armor:
        simg, salpha = paint_shoulder56(base, tex)
        out = Image.composite(simg, out, salpha)
    # 護肩布面：只蓋在底色上（臉與頸在前）。
    cimg, calpha = paint_collar(tex)
    behind = bg.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.5))
    out = Image.composite(cimg, out, ImageChops.multiply(calpha, behind))
    if with_armor:
        aimg, aalpha, shadow = paint_armor38(tex)
        out = Image.composite(solid(GEAR['neck_shadow']), out,
                              scale_l(ImageChops.multiply(shadow, ImageChops.invert(bg)), 0.55))
        out = Image.composite(aimg, out, aalpha)
    simg, salpha = paint_spikes(tex)
    out = Image.composite(simg, out, salpha)
    return finish(out), info


# ====================== 說話者 40：DATO_040（基底 celia） ======================

CELIA = dict(src=(620.0, 620.0), dst=(729.0, 658.0), sx=1.60, sy=1.48, yaw=26.0, nose=(724.0, 880.0, 170.0, 210.0))
# 來源座標：頭帶上緣、下緣（含中央寶石）。
CELIA_TOP = [(430, 360), (472, 391), (547, 413), (602, 421), (647, 421), (713, 407), (794, 385), (830, 372)]
CELIA_BOT = [(430, 458), (469, 466), (519, 482), (570, 497), (586, 512), (600, 540), (618, 553), (636, 540),
             (650, 512), (666, 496), (713, 482), (786, 460), (830, 450)]
CELIA_SIDE = [(468, 330), (800, 330), (797, 380), (792, 420), (789, 462), (783, 520), (776, 600), (478, 600),
              (470, 510), (462, 468), (466, 420), (470, 385)]
CELIA_HAIRLINE = 437.0      # 來源座標：新的髮際線（DATO_040 第 24～25 列）
CELIA_TIPS = (474.0, 790.0)  # 來源座標：補髮梢的橫向範圍
CELIA_STRANDS = [   # DATO 像素座標、起迄寬度（母稿像素）
    ([(48.3, 23.6), (49.2, 28), (49.6, 33), (49.4, 37), (48.6, 40.6), (47.2, 43.6), (45.2, 45.8)], 15.0, 6.0),
    ([(51.0, 23.8), (52.0, 26), (53.4, 28.6), (54.6, 31.8)], 12.0, 5.0),
    ([(71.2, 46.6), (69.4, 50.2), (67.2, 54), (64.8, 57.8)], 13.0, 5.0),
]
STRAND_DARK = (58, 38, 16)
STRAND_LIGHT = (126, 92, 50)


def celia_hairline(x):
    return CELIA_HAIRLINE + 4.0 * math.sin(x / 13.0) + 2.5 * math.sin(x / 5.3 + 1.3) + 4.0 * math.sin(x / 31.0 + 0.4)


def build_040(src):
    top = curve(CELIA_TOP, -30.0)           # 以上是瀏海
    bot = curve(CELIA_BOT, 7.0)             # 以下是額頭皮膚
    hair = pb.mesh_transform(src, pull_down(top, 70.0), step=4)
    skin = pb.mesh_transform(src, pull_up(bot, 28.0), step=4)
    m_h = below_mask(celia_hairline, soft=2.0)
    side = poly_mask(CELIA_SIDE, soft=3.0)
    fill = Image.composite(skin, hair, m_h)
    # 額頭往上延伸的部分橫向勻開。
    zone = ImageChops.multiply(below_mask(lambda x: celia_hairline(x) + 10.0, soft=4.0),
                               ImageChops.invert(below_mask(curve(CELIA_BOT, 16.0), soft=6.0)))
    fill = Image.composite(hsmooth(fill, 10), fill, zone)
    # 瀏海在額頭上的陰影。
    cast = ImageChops.multiply(ImageChops.invert(m_h).filter(ImageFilter.GaussianBlur(14)), m_h)
    fill = Image.composite(solid((112, 56, 30)), fill, scale_l(cast, 0.75))
    # 髮梢：沿髮際線一撮一撮往下收尖，顏色取自正上方的瀏海。
    tips = Painter()
    for phase, step, base_len, var_len, w0 in ((0.7, 9.0, 20.0, 16.0, 6.5), (2.9, 5.5, 8.0, 12.0, 4.5)):
        i, x = 0, CELIA_TIPS[0]
        while x < CELIA_TIPS[1]:
            y0 = celia_hairline(x)
            ln = base_len + var_len * (0.5 + 0.5 * math.sin(i * 2.4 + phase))
            tilt = 6.0 * math.sin(i * 1.7 + phase)
            c = mix(hair.getpixel((int(x), int(y0 - 12.0))), (40, 24, 8), 0.08)
            tips.strand([(x, y0 - 18.0), (x + tilt * 0.3, y0 + ln * 0.4), (x + tilt, y0 + ln)], w0, 1.0, c, rounds=1)
            x += step + 0.45 * step * math.sin(i * 0.9 + phase)
            i += 1
    timg, talpha = tips.result(soften=0.5)
    fill = Image.composite(timg, fill, talpha)
    edited = Image.composite(fill, src, side)
    inv, fwd = make_warp(CELIA)
    base = pb.mesh_transform(edited, inv, step=4)
    # 橫過臉的髮絲。
    p = Painter(k=2)
    q = Painter(k=2)
    for pts, w0, w1 in CELIA_STRANDS:
        p.strand(px(pts), w0, w1, STRAND_DARK)
        q.strand(px(pts, -0.12, 0.0), w0 * 0.34, w1 * 0.3, STRAND_LIGHT)
    simg, salpha = p.result(soften=0.6)
    limg, lalpha = q.result(soften=0.8)
    shadow = salpha.filter(ImageFilter.GaussianBlur(5)).transform(
        (SIZE, SIZE), Image.AFFINE, (1, 0, -7, 0, 1, -5), Image.BILINEAR)
    out = Image.composite(solid((120, 60, 34)), base, scale_l(shadow, 0.45))
    out = Image.composite(solid(STRAND_DARK), out, salpha)
    out = Image.composite(solid(STRAND_LIGHT), out, scale_l(lalpha, 0.7))
    info = dict(warp=dict(CELIA), headband_top=CELIA_TOP, headband_bottom=CELIA_BOT, hairline_src_y=CELIA_HAIRLINE,
                strands_dato_px=[s[0] for s in CELIA_STRANDS])
    return finish(out), info


# ====================== 說話者 42：DATO_042（基底 marin） ======================

MARIN = dict(src=(632.0, 565.0), dst=(682.0, 525.0), sx=1.55, sy=1.42, yaw=24.0, nose=(678.0, 745.0, 170.0, 200.0))
# 來源座標：下顎線（臉的下緣）。
MARIN_JAW = [(420, 780), (478, 823), (507, 856), (548, 888), (595, 909), (648, 915), (713, 900), (760, 870),
             (795, 835), (807, 812), (860, 780)]
MARIN_GEM = [(540, 950), (720, 950), (740, 1100), (520, 1100)]
MARIN_LIT = [(528, 1034), (600, 1014), (690, 1014), (756, 1034), (790, 1110), (500, 1110)]
MARIN_CAST = (92, 34, 22)


def build_042(src):
    jaw = curve(MARIN_JAW)
    neck = pb.mesh_transform(src, pull_down(curve(MARIN_JAW, 16.0), 10.0), step=4)
    pink = key_mask(src, lambda v: (v['b'] - v['g'] - 20) * 8)
    pink = ImageChops.multiply(pink, ImageChops.invert(poly_mask(MARIN_GEM, soft=2.0)))
    blue = ImageChops.darker(key_mask(src, lambda v: (v['b'] - v['r'] - 50) * 8),
                             key_mask(src, lambda v: (v['b'] - v['g'] - 30) * 8))
    region = below_mask(curve(MARIN_JAW, 6.0), soft=1.5)
    deep = below_mask(curve(MARIN_JAW, 34.0), soft=8.0)
    neck = Image.composite(hsmooth(neck, 12), neck, deep)
    # 下巴投在頸部的陰影（DATO_042 第 64～72 列），下段回到受光的膚色。
    cast = ImageChops.multiply(below_mask(curve(MARIN_JAW, 8.0), soft=3.0),
                               ImageChops.invert(below_mask(curve(MARIN_JAW, 92.0), soft=30.0)))
    neck = Image.composite(solid(MARIN_CAST), neck, scale_l(cast, 0.6))
    lit = avg_color(src, (600, 858, 664, 892))
    neck = Image.composite(solid(lit), neck, scale_l(poly_mask(MARIN_LIT, soft=24.0), 0.8))
    m = ImageChops.multiply(region, ImageChops.invert(ImageChops.lighter(pink, blue)))
    edited = Image.composite(neck, src, m)
    inv, fwd = make_warp(MARIN)
    base = pb.mesh_transform(edited, inv, step=4)
    info = dict(warp=dict(MARIN), jaw_line=MARIN_JAW, lit_skin=list(lit))
    return finish(base), info


# ====================== 說話者 43：DATO_043（基底 sophia） ======================

SOPHIA = dict(src=(662.0, 572.0), dst=(549.0, 603.0), sx=1.45, sy=1.36)
# 來源座標：頸圈上緣、下緣。
SOPHIA_CT = [(450, 895), (494, 923), (537, 951), (606, 973), (675, 977), (744, 958), (792, 923), (840, 895)]
SOPHIA_CB = [(450, 955), (495, 982), (537, 1006), (627, 1027), (702, 1023), (778, 996), (799, 972), (840, 950)]
SOPHIA_SIDE = [(478, 860), (812, 860), (812, 1070), (478, 1070)]
SOPHIA_END = [(787, 900), (806, 900), (806, 975), (800, 975)]          # 頸圈右端：頸部輪廓外側
SOPHIA_END_SKIN = [(776, 905), (786, 903), (798, 968), (786, 972)]     # 頸部輪廓內側
SOPHIA_EDGE = [(786, 902), (798, 969)]
SOPHIA_EDGE_COLOR = (112, 50, 30)
SOPHIA_SHOULDER = [(49.5, 84), (50.5, 72.5), (54, 67), (58.5, 63), (64, 60.2), (71, 58.6), (84, 58), (84, 84)]


def olive_key(img):
    a = key_mask(img, lambda v: (v['g'] - v['b'] - 18) * 10)
    b = key_mask(img, lambda v: (22 - (v['r'] - v['g'])) * 10)
    return ImageChops.darker(a, b)


def build_043(src, tex):
    up = pb.mesh_transform(src, pull_down(curve(SOPHIA_CT, -9.0), 14.0), step=4)
    dn = pb.mesh_transform(src, pull_up(curve(SOPHIA_CB, 9.0), 14.0), step=4)
    ct, cb = curve(SOPHIA_CT), curve(SOPHIA_CB)
    w = below_mask(lambda x: 0.5 * (ct(x) + cb(x)), soft=14.0)
    fill = Image.composite(dn, up, w)
    hair = scale_l(olive_key(src), 2.5)
    m = ImageChops.multiply(poly_mask(SOPHIA_SIDE, soft=3.0), ImageChops.invert(hair))
    edited = Image.composite(fill, src, m)
    # 頸圈右端突出頸部輪廓的一小段：還原成底色，補回頸側輪廓線。
    skc = avg_color(edited, (768, 930, 778, 945))
    bgc = avg_color(src, (800, 870, 825, 895))
    edited = Image.composite(solid(skc), edited, poly_mask(SOPHIA_END_SKIN, soft=2.5))
    edited = Image.composite(solid(bgc), edited, poly_mask(SOPHIA_END, soft=1.0))
    ImageDraw.Draw(edited).line(SOPHIA_EDGE, fill=SOPHIA_EDGE_COLOR, width=3)
    inv, fwd = make_warp(SOPHIA)
    base = pb.mesh_transform(edited, inv, step=4)
    # 右下裸露的肩膀（在頭髮後面、底色與 HD 肩甲前面）。
    lit = avg_color(src, (600, 1100, 700, 1150))
    mid = mix(lit, (176, 92, 54), 0.5)
    dark = mix(lit, (104, 44, 24), 0.75)
    p = Painter()
    pm = p.poly(px(SOPHIA_SHOULDER), 2)
    top_edge = [(50.5, 72.5), (54, 67), (58.5, 63), (64, 60.2), (71, 58.6), (84, 58)]
    p.put(pm, lit, [
        (mid, p.spoly(px([(48, 66), (56, 65), (57, 84), (48, 84)]), 215, 26)),
        (mid, p.sline(px(top_edge, 0.0, 0.8), 1.6 * U, 170, 12)),
        (dark, p.sline(px(top_edge, 0.0, 0.2), 0.6 * U, 150, 5)),
        (mid, p.sline(px([(55.5, 73.5), (61, 70.4), (67, 68.4), (73, 67.4)]), 1.2 * U, 160, 12)),
        (mix(lit, (255, 232, 206), 0.4), p.sell(69 * U, 63.2 * U, 6.5 * U, 1.8 * U, 170, 18)),
    ], tex=0.14)
    p.stroke(px(top_edge), 2.6, 2, closed=False, color=mix(dark, (40, 14, 8), 0.6))
    simg, salpha = p.result(tex, soften=0.8)
    front = scale_l(olive_key(base), 2.5).filter(ImageFilter.GaussianBlur(0.8))
    out = Image.composite(simg, base, ImageChops.multiply(salpha, ImageChops.invert(front)))
    info = dict(warp=dict(SOPHIA), choker_top=SOPHIA_CT, choker_bottom=SOPHIA_CB, lit_skin=list(lit),
                shoulder_dato_px=SOPHIA_SHOULDER)
    return finish(out), info


# ====================== 比較圖、除錯圖與收據 ======================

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


def debug_sheet(n, dato, result):
    k = 10
    font = ImageFont.load_default(size=16)
    sheet = Image.new('RGB', (80 * k * 2 + 10, 80 * k), (0, 0, 0))
    for i, im in enumerate((dato.convert('RGB').resize((80 * k, 80 * k), Image.NEAREST),
                            result.resize((80 * k, 80 * k), Image.LANCZOS))):
        d = ImageDraw.Draw(im)
        for v in range(0, 80, 10):
            d.line([(v * k, 0), (v * k, 80 * k)], fill=(255, 255, 0))
            d.line([(0, v * k), (80 * k, v * k)], fill=(255, 255, 0))
            d.text((v * k + 2, 2), str(v), fill=(255, 255, 255), font=font)
            d.text((2, v * k + 2), str(v), fill=(255, 255, 255), font=font)
        sheet.paste(im, (i * (80 * k + 10), 0))
    os.makedirs(os.path.join(OUT_DIR, 'work'), exist_ok=True)
    sheet.save(os.path.join(OUT_DIR, 'work', 'dbg_%03d.png' % n))
    result.save(os.path.join(OUT_DIR, 'work', 'full_%03d.png' % n))


METHOD = {
    38: 'HD 基底變形：party-006 母稿放大 1.48 倍定位到 DATO_038 的眼睛位置；HD 立領以上方頸部往下延伸取代；'
        '依 DATO_038 以程式重畫左下兩根象牙色尖刺、藍綠護肩布面與藍色鑲邊、右側藍色肩甲（護頸邊、甲片、圓釘、鑲邊線）。',
    56: '38 的變體：同一變形與左下裝備，不畫右側肩甲；DATO_056 該處是裸露的頸肩，改補一塊背光的肩膀。',
    40: 'HD 基底變形：celia 母稿在來源座標去掉頭帶與寶石（上半由瀏海往下延伸、下半由額頭皮膚往上延伸，'
        '鋸齒髮際線加投影），再橫 1.60、直 1.48 倍放大並做鼻部位移；依 DATO_040 以程式畫三道橫過臉的髮絲。',
    42: 'HD 基底變形：marin 母稿在來源座標去掉金色頸圈（下顎線以下由頸部陰影往下延伸，下段回到受光膚色，'
        '粉紅頭髮以色鍵保留在前），再橫 1.55、直 1.42 倍放大並做鼻部位移。',
    43: 'HD 基底變形：sophia 母稿在來源座標去掉頸圈（上緣皮膚往下、下緣皮膚往上延伸後交疊，頭髮以色鍵保留在前），'
        '再橫 1.45、直 1.36 倍放大；依 DATO_043 以程式補右下裸露的肩膀，蓋掉 HD 肩甲。',
}


def main():
    args = sys.argv[1:]
    debug = 'debug' in args
    picks = [int(a) for a in args if a.isdigit()]
    todo = [n for n in ORDER if not picks or n in picks]
    tex = pb.brush_texture()
    src = {}
    for n in todo:
        if HD[n] not in src:
            im = Image.open(pb.PROTO + HD[n]).convert('RGB')
            assert im.size == (SIZE, SIZE), (HD[n], im.size)
            src[HD[n]] = im
    dato = {n: Image.open(pb.ORIG % n) for n in todo}
    results, infos = {}, {}
    for n in todo:
        s = src[HD[n]]
        if n == 38:
            im, info = build_brand(s, tex, True)
        elif n == 56:
            im, info = build_brand(s, tex, False)
        elif n == 40:
            im, info = build_040(s)
        elif n == 42:
            im, info = build_042(s)
        else:
            im, info = build_043(s, tex)
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (n, im.mode, im.size)
        name = 'speaker-%03d-master.png' % n
        results[n] = im
        infos[name] = dict(method=METHOD[n], base=HD[n], original='DATO_%03d_m0.png' % n, **info)
        if debug:
            debug_sheet(n, dato[n], im)
        else:
            im.save(os.path.join(OUT_DIR, name), optimize=True)
    if debug or picks:
        return

    rows = [[('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato[n], 'nearest'),
             ('HD base %s' % HD[n].replace('-portrait-style-a', '').replace('-master.png', ''), src[HD[n]], 'hd'),
             ('P2 master (HD base warp)', results[n], 'hd'),
             ('P2 master at 80x80, x5 nearest', results[n], 'small')] for n in ORDER]
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    names = ['speaker-%03d-master.png' % n for n in ORDER]
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        subject='說話者 38、56、40、42、43 的 HD 對白頭像母稿候選（#320 P2 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_p2.py', library='pilot_build.py', image='fd2-assets-local:20261209',
                  python=sys.version.split()[0], pillow=Image.__version__, deterministic=True, network='none',
                  library_mount=LIB),
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in ORDER]
        + [entry(pb.PROTO + f, host_proto + f) for f in sorted(set(HD.values()) | {pb.HD_CAPTAIN})],
        outputs=[entry(os.path.join(OUT_DIR, name), name) for name in names] + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_p2.py'),
                       entry(os.path.join(LIB, 'pilot_build.py'), 'lib/pilot_build.py')],
        speaker_56_decision='DATO_056 與 DATO_038 差在右側 873 個像素（13.6%）：038 是藍色肩甲，056 是裸露的頸肩。'
                            '不是小細節，另做變體，不沿用 38 的成品。',
        details=infos,
        status='候選母稿，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT_DIR, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True)
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

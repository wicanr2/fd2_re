#!/usr/bin/env python3
"""HD 對白頭像 P3 批（#320）：說話者 44、45、46、39、53、57 的母稿候選。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                      原版 80x80 頭像（調色盤圖）
  /proto/*-portrait-style-a-*-master.png     既有 HD 母稿（1254x1254）
  pilot_build.py                             試作批函式庫（run.sh 掛在 /tool；/lib 會蓋掉映像的動態載入器）
輸出（/out）：
  speaker-044/045/046/039/053/057-master.png、compare.png、receipt.json
  work/trial-045-warp.png                    45 的 HD 基底變形試作（未採用，留作判斷依據）

做法沿用試作批：
  甲、HD 基底變形（44、46）：轉職前本人的 HD 母稿以反向網格重新構圖，再依轉職後 DATO 補差異。
  乙、原版重建（45、39、53）：pilot_build.reconstruct()，筆觸紋理改取本人或同類 HD 母稿。
  丙、57：DATO_057 整張只有底色，輸出整張 HD 底色。
全部是 Pillow 加純 Python，無亂數，同輸入重跑位元組相同。

用法：build.py            全部輸出加 compare.png、receipt.json
      build.py 44 46      只做指定說話者（開發用，另存格線圖到 /out/work）
"""
import json
import math
import os
import sys

for _p in ('/tool', '/pylib'):
    if os.path.isfile(os.path.join(_p, 'pilot_build.py')):
        sys.path.insert(0, _p)
        LIB_DIR = _p
        break
import pilot_build as pb
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageOps

SIZE = pb.SIZE
BIG = pb.BIG
HD_BG = pb.HD_BG
OUT_DIR = pb.OUT_DIR
WORK_DIR = os.path.join(OUT_DIR, 'work')
PROTO = pb.PROTO
ORIG = pb.ORIG
PX = SIZE / 80.0                      # 原版一格對應的母稿像素

HD_KELLY = 'kelly-portrait-style-a-v1-master.png'
HD_BECKWAY = 'beckway-portrait-style-a-v1-master.png'
HD_SHAN = 'shan-portrait-style-a-v1-master.png'
HD_HAVAT = 'party-003-portrait-style-a-v2-master.png'
HD_CAPTAIN = pb.HD_CAPTAIN


# ====================== 共用工具 ======================

def chaikin_open(pts, rounds=2):
    """開放折線的切角細分，端點不動。"""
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


class Canvas:
    """程式繪製圖層：2 倍超取樣，座標一律用母稿像素。"""

    def __init__(self, k=2):
        self.k = k
        self.n = SIZE * k
        self.img = Image.new('RGB', (self.n, self.n), (0, 0, 0))
        self.alpha = Image.new('L', (self.n, self.n), 0)

    def sc(self, pts):
        return [(x * self.k, y * self.k) for x, y in pts]

    def mask(self, pts, rounds=2):
        m = Image.new('L', (self.n, self.n), 0)
        ImageDraw.Draw(m).polygon(self.sc(pb.chaikin(pts, rounds) if rounds else pts), fill=255)
        return m

    def soft_line(self, pts, width, sigma, fill=255, rounds=2):
        m = Image.new('L', (self.n, self.n), 0)
        q = self.sc(chaikin_open(pts, rounds) if rounds else pts)
        ImageDraw.Draw(m).line(q, fill=fill, width=int(round(width * self.k)), joint='curve')
        return m.filter(ImageFilter.GaussianBlur(sigma * self.k))

    def soft_poly(self, pts, sigma, fill=255):
        m = Image.new('L', (self.n, self.n), 0)
        ImageDraw.Draw(m).polygon(self.sc(pts), fill=fill)
        return m.filter(ImageFilter.GaussianBlur(sigma * self.k))

    def soft_ellipse(self, box, sigma, fill=255):
        m = Image.new('L', (self.n, self.n), 0)
        ImageDraw.Draw(m).ellipse(tuple(v * self.k for v in box), fill=fill)
        return m.filter(ImageFilter.GaussianBlur(sigma * self.k))

    def fill(self, mask, base, lights=()):
        layer = Image.new('RGB', (self.n, self.n), base)
        for color, m in lights:
            layer = Image.composite(Image.new('RGB', (self.n, self.n), color), layer, m)
        self.img = Image.composite(layer, self.img, mask)
        self.alpha = ImageChops.lighter(self.alpha, mask)

    def stroke(self, pts, color, width, closed=False, rounds=2):
        if closed:
            q = self.sc(pb.chaikin(pts, rounds) if rounds else pts)
            q = q + [q[0]]
        else:
            q = self.sc(chaikin_open(pts, rounds) if rounds else pts)
        w = int(round(width * self.k))
        ImageDraw.Draw(self.img).line(q, fill=color, width=w, joint='curve')
        ImageDraw.Draw(self.alpha).line(q, fill=255, width=w, joint='curve')

    def texture(self, tex, strength_mask):
        t = tex.resize((self.n, self.n), Image.BICUBIC)
        self.img = pb.apply_texture(self.img, t, strength_mask)

    def result(self):
        return (self.img.resize((SIZE, SIZE), Image.LANCZOS), self.alpha.resize((SIZE, SIZE), Image.LANCZOS))


def scaled(mask, k):
    return mask.point(lambda v: int(v * k))


def tile_texture(gray, sigma=8.0, size=BIG, ov=48):
    """高通後的筆觸亮度（128 為中性），平移鋪滿，接縫交疊淡接。做法同 pilot_build.brush_texture。"""
    hp = ImageChops.subtract(gray, gray.filter(ImageFilter.GaussianBlur(sigma)), 1.0, 128)
    w, h = hp.size
    ramp_x = Image.new('L', (w, h), 255)
    d = ImageDraw.Draw(ramp_x)
    for i in range(ov):
        d.line([(i, 0), (i, h)], fill=int(255 * pb.smoothstep(0, ov, i)))
    ramp_y = Image.new('L', (w, h), 255)
    d = ImageDraw.Draw(ramp_y)
    for i in range(ov):
        d.line([(0, i), (w, i)], fill=int(255 * pb.smoothstep(0, ov, i)))
    edge = ImageChops.multiply(ramp_x, ramp_y)
    out = Image.new('L', (size, size), 128)
    for y in range(-ov, size, h - ov):
        for x in range(-ov, size, w - ov):
            out.paste(hp, (x, y), edge)
    return out


def shift_patch(im, box, dx, dy=0, feather=6):
    """把 box 內的內容換成旁邊位移 (dx,dy) 處的內容（羽化邊緣）；用來蓋掉來源母稿上轉職後沒有的小飾品。"""
    x0, y0, x1, y1 = box
    patch = im.crop((x0 + dx, y0 + dy, x1 + dx, y1 + dy))
    m = Image.new('L', (x1 - x0, y1 - y0), 0)
    ImageDraw.Draw(m).rectangle((feather, feather, x1 - x0 - feather, y1 - y0 - feather), fill=255)
    m = m.filter(ImageFilter.GaussianBlur(feather / 2.0))
    im.paste(patch, (x0, y0), m)


def finish_recon(r, layers, sharpen=40):
    """原版重建的收尾。layers：[(紋理, {類別: 強度})]，可分類別用不同紋理；墨線與底色不加。"""
    img = r['image']
    for tex, cfg in layers:
        strength = Image.new('L', img.size, 0)
        for name in sorted(cfg):
            if name in r['masks']:
                strength = ImageChops.add(strength, scaled(r['masks'][name], cfg[name]))
        for name in sorted(r['ink']):
            strength = ImageChops.multiply(strength, ImageChops.invert(r['ink'][name]))
        img = pb.apply_texture(img, tex, strength)
    img = img.resize((SIZE, SIZE), Image.LANCZOS)
    return img.filter(ImageFilter.UnsharpMask(radius=2.0, percent=sharpen, threshold=2))


def remap_region(im, pred, offset):
    """把 pred(x, y, 索引) 為真的像素換到空的調色盤索引（顏色不變），讓 reconstruct 能依位置另分類別。
    回傳 (新圖, {新索引: 舊索引})。"""
    im = im.copy()
    pal = im.getpalette()
    px = im.load()
    used = set(im.getdata())
    moved = {}
    for y in range(80):
        for x in range(80):
            v = px[x, y]
            if pred(x, y, v):
                nv = v + offset
                assert 0 <= nv < 254 and nv not in used, (v, nv)
                moved[nv] = v
                pal[nv * 3:nv * 3 + 3] = pal[v * 3:v * 3 + 3]
                px[x, y] = nv
    im.putpalette(pal)
    return im, moved


# ====================== 說話者 44：凱莉轉職後（HD 基底變形） ======================
# DATO_044 的構圖與轉職前（DATO_012、既有 HD 母稿）左右相反：露出的眼睛與耳朵在畫面右側。
# 所以先水平翻轉 HD 母稿，再放大、傾斜定位；耳墜（DATO_044 沒有）先在來源上蓋掉；
# 下緣的灰綠高領依 DATO_044 的配置程式重畫。

K44 = dict(scale=1.68, src_eye=(663.0, 622.0), dst_eye=(729.0, 596.0), rot_deg=-8.0,
           eye_open=0.35, eye_center=(663.0, 628.0), smile=8.0)
K44_MOUTH = [(613.0, 845.0), (456.0, 840.0)]            # 翻轉後來源座標：嘴角
# 未翻轉來源座標：(框, dx, dy)。耳針用旁邊的耳垂膚色蓋，墜子用旁邊的頭髮與底色蓋。
K44_EARRINGS = [((366, 746, 406, 990), -34, 0), ((368, 722, 402, 754), 26, -2), ((866, 786, 908, 996), 26, 0)]


def inv44_factory():
    th = math.radians(K44['rot_deg'])
    ct, st = math.cos(th), math.sin(th)
    s = K44['scale']
    ex, ey = K44['eye_center']

    def inv(tx, ty):
        rx, ry = tx - K44['dst_eye'][0], ty - K44['dst_eye'][1]
        sx = K44['src_eye'][0] + (rx * ct - ry * st) / s
        sy = K44['src_eye'][1] + (rx * st + ry * ct) / s
        # 眼睛略睜開（DATO_044 是睜眼直視，轉職前是垂眼）。
        g = math.exp(-0.5 * (((sx - ex) / 70.0) ** 2 + ((sy - ey) / 30.0) ** 2))
        sy = ey + (sy - ey) / (1.0 + K44['eye_open'] * g)
        for cx, cy in K44_MOUTH:
            g2 = math.exp(-0.5 * (((sx - cx) / 30.0) ** 2 + ((sy - cy) / 26.0) ** 2))
            sy += K44['smile'] * g2
        return sx, sy
    return inv


COLLAR44 = dict(
    left=[(-150, 1090), (-40, 1076), (40, 1066), (96, 1072), (112, 1090), (150, 1068), (204, 1072), (224, 1092),
          (264, 1078), (312, 1090), (342, 1126), (362, 1170), (356, 1300), (350, 1420), (-150, 1420)],
    main=[(322, 1128), (356, 1168), (420, 1200), (486, 1214), (560, 1207), (640, 1182), (720, 1144),
          (800, 1104), (880, 1064), (960, 1026), (1040, 996), (1110, 978), (1180, 974), (1300, 990),
          (1420, 1000), (1420, 1420), (300, 1420), (306, 1300), (314, 1196)],
    outline=(22, 22, 16), outline_w=3.5,
    main_base=(104, 118, 98), main_light=(166, 184, 166), main_dark=(52, 54, 44),
    left_base=(54, 78, 80), left_light=(92, 114, 114), left_dark=(20, 34, 36),
    neck_shadow=(92, 38, 22),
)


def paint_collar44(tex):
    A = COLLAR44
    c = Canvas()
    # 左側（陰影面，藍灰）：三個褶瓣。
    lm = c.mask(A['left'], 2)
    c.fill(lm, A['left_base'], [
        (A['left_dark'], c.soft_poly([(-12, 1180), (360, 1200), (360, 1270), (-12, 1270)], 30, 210)),
        (A['left_light'], c.soft_ellipse((10, 1070, 96, 1130), 14, 190)),
        (A['left_light'], c.soft_ellipse((132, 1072, 212, 1136), 14, 190)),
        (A['left_light'], c.soft_ellipse((244, 1084, 322, 1150), 14, 170)),
        (A['left_dark'], c.soft_line([(112, 1090), (104, 1140), (112, 1200), (100, 1270)], 16, 6, 230)),
        (A['left_dark'], c.soft_line([(224, 1092), (220, 1150), (232, 1210), (226, 1270)], 16, 6, 230)),
    ])
    c.stroke(A['left'], A['outline'], A['outline_w'], closed=True)
    c.stroke([(112, 1090), (105, 1136), (111, 1184)], A['outline'], 3)
    c.stroke([(224, 1092), (220, 1146), (230, 1196)], A['outline'], 3)
    # 右側主體（受光面，灰綠）。
    mm = c.mask(A['main'], 2)
    rim = [(330, 1140), (358, 1176), (420, 1208), (486, 1222), (560, 1215), (640, 1190), (720, 1152), (800, 1112),
           (880, 1072), (960, 1034), (1040, 1004), (1110, 986), (1180, 982), (1254, 994)]

    def down(pts, dy):
        return [(x, y + dy) for x, y in pts]
    c.fill(mm, A['main_base'], [
        (A['main_dark'], c.soft_poly([(300, 1200), (620, 1236), (720, 1420), (300, 1420)], 30, 200)),
        (A['main_light'], c.soft_ellipse((800, 1120, 1200, 1250), 44, 150)),
        # 捲邊：上緣一道亮帶，下方一道暗溝。
        (A['main_light'], c.soft_line(down(rim[5:], 14), 22, 8, 235)),
        (A['main_dark'], c.soft_line(down(rim[5:], 42), 12, 7, 190)),
        # 下巴投在高領上的陰影。
        (A['main_dark'], c.soft_line(down(rim[:8], 4), 34, 13, 225)),
        (A['main_dark'], c.soft_line([(455, 1215), (462, 1240), (476, 1270)], 12, 5, 220)),
        (A['main_dark'], c.soft_line([(1120, 1070), (1180, 1100), (1254, 1112)], 10, 5, 170)),
        (A['main_dark'], c.soft_line([(940, 1150), (1020, 1200), (1090, 1270)], 12, 6, 170)),
        (A['main_dark'], c.soft_line([(1170, 1160), (1220, 1200), (1254, 1240)], 10, 5, 150)),
        (A['main_dark'], c.soft_line([(690, 1210), (760, 1240), (800, 1270)], 12, 6, 150)),
    ])
    c.stroke(A['main'], A['outline'], A['outline_w'], closed=True)
    c.stroke([(456, 1218), (462, 1240), (472, 1262)], A['outline'], 2.5)
    c.stroke([(1126, 1072), (1182, 1100), (1246, 1111)], A['outline'], 2.2)
    c.texture(tex, ImageChops.lighter(scaled(mm, 0.5), scaled(lm, 0.4)))
    return c.result()


def build_044(kelly, tex):
    src = kelly.copy()
    for box, dx, dy in K44_EARRINGS:
        shift_patch(src, box, dx, dy)
    src = ImageOps.mirror(src)
    base = pb.mesh_transform(src, inv44_factory(), step=4)
    # 高領投在頸部的陰影（只在下巴右側露出的頸部一帶）。
    sh = Image.new('L', (SIZE, SIZE), 0)
    ImageDraw.Draw(sh).line([(620, 1166), (720, 1126), (800, 1086), (880, 1046), (960, 1010)], fill=150, width=34,
                            joint='curve')
    sh = sh.filter(ImageFilter.GaussianBlur(14))
    base = Image.composite(Image.new('RGB', (SIZE, SIZE), COLLAR44['neck_shadow']), base, sh)
    collar, alpha = paint_collar44(tex)
    out = Image.composite(collar, base, alpha)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2))
    return out.convert('RGB'), dict(mirror=True, warp=dict(K44), earrings_removed=K44_EARRINGS, collar=COLLAR44)


# ====================== 說話者 46：珊轉職後（HD 基底變形） ======================
# DATO_046 比轉職前更近、更接近正面，沒有額飾，前額多兩綹垂下的波浪髮束，頸部無立領。
# 來源先把額飾以上下膚色內插蓋掉，再放大、傾斜、鼻口往畫面右推；左緣與下緣超出髮際、碰到立領處
# 改取邊界內側的頭髮與頸部延伸；兩綹髮束程式重畫。

K46 = dict(scale=1.52, src_mid=(496.0, 526.0), dst_mid=(509.0, 572.0), rot_deg=6.0, yaw=22.0,
           yaw_center=(450.0, 720.0), yaw_sigma=(110.0, 170.0), hair_band=50.0, neck_band=30.0)
# 來源座標：額飾（含投影）的上緣與下緣。
TIARA_TOP = [(318, 355), (350, 354), (400, 358), (425, 350), (445, 348), (462, 330), (473, 314), (482, 330),
             (498, 352), (520, 352), (545, 362), (600, 362), (650, 362), (700, 368), (746, 377)]
TIARA_BOT = [(318, 385), (350, 384), (400, 392), (430, 402), (447, 416), (462, 422), (472, 434), (482, 420),
             (495, 414), (505, 402), (545, 394), (600, 388), (650, 388), (700, 394), (746, 403)]
TIARA_STRIP = 18                         # 上下各取多少列真實膚色（鏡射後拉伸）來補
TIARA_LOCK_PATCH = ((742, 370, 792, 420), 5, -50)     # 細髮束附近剩下的一小段：沿髮束方向往上取
SHAN_HAIR_LEFT = [(0, 340), (100, 305), (150, 258), (200, 224), (300, 182), (400, 162), (500, 156), (600, 160),
                  (700, 176), (800, 192), (900, 196), (1000, 186), (1254, 150)]         # (來源 y, 髮際左緣 x)
SHAN_COLLAR = [(380, 1010), (440, 985), (500, 952), (545, 975), (590, 1035), (700, 996), (800, 972), (1000, 972)]
LOCKS46 = dict(
    a=dict(pts=[(372, 120), (346, 180), (316, 234), (292, 286), (294, 332), (322, 366), (358, 394), (384, 430),
                (398, 470), (401, 506)], w0=14.0, w1=2.0),
    b=dict(pts=[(648, 96), (644, 168), (640, 236), (631, 298), (602, 346), (567, 384), (543, 425), (528, 470),
                (529, 514), (550, 550), (570, 590), (573, 626), (559, 646)], w0=17.0, w1=2.0),
    outline=(6, 10, 46), base=(14, 26, 88), mid=(30, 52, 142), light=(78, 108, 206), root_fade=90.0,
    shadow=(96, 44, 30), shadow_offset=(7, 9),
)


def remove_tiara(src):
    """額飾（含投影）用它正上方與正下方的真實膚色補：各取一小條鏡射後拉伸，再上下漸層混合。"""
    top = pb.pchip([q[0] for q in TIARA_TOP], [q[1] for q in TIARA_TOP])
    bot = pb.pchip([q[0] for q in TIARA_BOT], [q[1] for q in TIARA_BOT])
    layer = src.copy()
    grad = Image.linear_gradient('L')
    n = TIARA_STRIP
    for x in range(TIARA_TOP[0][0], TIARA_TOP[-1][0]):
        yt = int(round(top(float(x)))) - 6
        yb = int(round(bot(float(x)))) + 6
        h = yb - yt
        ct = ImageOps.flip(src.crop((x, yt - n, x + 1, yt))).resize((1, h), Image.BICUBIC)
        cb = ImageOps.flip(src.crop((x, yb, x + 1, yb + n))).resize((1, h), Image.BICUBIC)
        layer.paste(Image.composite(cb, ct, grad.resize((1, h))), (x, yt))
    layer = layer.filter(ImageFilter.GaussianBlur(1.2))
    m = Image.new('L', src.size, 0)
    poly = [(x, y - 5) for x, y in TIARA_TOP] + [(x, y + 5) for x, y in reversed(TIARA_BOT)]
    ImageDraw.Draw(m).polygon(poly, fill=255)
    m = m.filter(ImageFilter.GaussianBlur(1.5))
    out = Image.composite(layer, src, m)
    box, dx, dy = TIARA_LOCK_PATCH
    shift_patch(out, box, dx, dy, feather=5)
    return out


def inv46_factory():
    th = math.radians(K46['rot_deg'])
    ct, st = math.cos(th), math.sin(th)
    s = K46['scale']
    hair_l = pb.pchip([q[0] for q in SHAN_HAIR_LEFT], [q[1] for q in SHAN_HAIR_LEFT])
    collar = pb.pchip([q[0] for q in SHAN_COLLAR], [q[1] for q in SHAN_COLLAR])
    hb, nb = K46['hair_band'], K46['neck_band']
    yc, ys = K46['yaw_center'], K46['yaw_sigma']

    def inv(tx, ty):
        rx, ry = tx - K46['dst_mid'][0], ty - K46['dst_mid'][1]
        sx = K46['src_mid'][0] + (rx * ct - ry * st) / s
        sy = K46['src_mid'][1] + (rx * st + ry * ct) / s
        g = math.exp(-0.5 * (((sx - yc[0]) / ys[0]) ** 2 + ((sy - yc[1]) / ys[1]) ** 2))
        sx -= K46['yaw'] * g
        # 左緣：不取到髮際外的底色，改由髮際內側延伸。
        lim = hair_l(pb.clampf(sy, 0.0, 1254.0)) + 40.0
        if sx < lim + hb:
            sx = lim + hb * math.exp((sx - lim - hb) / hb)
        # 下緣：不取到立領，改由頸部延伸。
        top = collar(pb.clampf(sx, 380.0, 1000.0)) - 8.0 - nb
        if sy > top:
            sy = top + nb * (1.0 - math.exp(-(sy - top) / nb))
        return sx, sy
    return inv


def lock_outline(pts, w0, w1):
    line = chaikin_open(pts, 3)
    n = len(line)
    left, right, mid = [], [], []
    for i, (x, y) in enumerate(line):
        a = line[max(0, i - 1)]
        b = line[min(n - 1, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        d = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / d, dx / d
        t = i / float(n - 1)
        w = w0 + (w1 - w0) * (t ** 0.75)
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
        mid.append((x, y, nx, ny, w))
    return left, right, mid


def paint_locks46():
    L = LOCKS46
    c = Canvas()
    for key in ('a', 'b'):
        left, right, mid = lock_outline(L[key]['pts'], L[key]['w0'], L[key]['w1'])

        def off(f, lo=0.0, hi=1.0):
            n = len(mid)
            return [(x + nx * w * f, y + ny * w * f) for x, y, nx, ny, w in mid[int(lo * n):max(int(hi * n), 2)]]
        m = c.mask(left + right[::-1], 0)
        c.fill(m, L['base'], [
            (L['mid'], c.soft_line(off(0.15), L[key]['w0'] * 0.7, 3, 200, rounds=0)),
            (L['outline'], c.soft_line(off(-0.7), L[key]['w0'] * 0.4, 2.5, 190, rounds=0)),
            (L['light'], c.soft_line(off(0.35, 0.22, 0.7), 2.6, 1.0, 215, rounds=0)),
            (L['outline'], c.soft_line(off(-0.05, 0.05, 0.9), 1.6, 0.7, 160, rounds=0)),
            (L['light'], c.soft_line(off(0.68, 0.3, 0.85), 1.4, 0.6, 130, rounds=0)),
            (L['outline'], c.soft_line(off(0.52, 0.0, 0.95), 1.4, 0.6, 130, rounds=0)),
        ])
        c.stroke(left, L['outline'], 2.0, rounds=0)
        c.stroke(right, L['outline'], 2.0, rounds=0)
    img, alpha = c.result()
    # 髮根淡入既有頭髮。
    fade = Image.new('L', (SIZE, SIZE), 255)
    d = ImageDraw.Draw(fade)
    for key in ('a', 'b'):
        x0, y0 = L[key]['pts'][0]
        for i in range(int(L['root_fade'])):
            v = int(255 * pb.smoothstep(0, L['root_fade'], i))
            d.line([(x0 - 90, y0 + i), (x0 + 90, y0 + i)], fill=v)
        d.rectangle((x0 - 90, 0, x0 + 90, y0), fill=0)
    return img, ImageChops.multiply(alpha, fade)


def build_046(shan):
    src = remove_tiara(shan)
    base = pb.mesh_transform(src, inv46_factory(), step=4)
    locks, alpha = paint_locks46()
    ox, oy = LOCKS46['shadow_offset']
    sh = ImageChops.offset(alpha, ox, oy).filter(ImageFilter.GaussianBlur(7)).point(lambda v: int(v * 0.42))
    base = Image.composite(Image.new('RGB', (SIZE, SIZE), LOCKS46['shadow']), base, sh)
    out = Image.composite(locks, base, alpha)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2))
    return out.convert('RGB'), dict(warp=dict(K46), tiara_removed=dict(top=TIARA_TOP, bottom=TIARA_BOT),
                                    hair_left_edge=SHAN_HAIR_LEFT, collar_line=SHAN_COLLAR, locks=LOCKS46)


# ====================== 說話者 45：貝克威轉職後 ======================
# 先試 HD 基底變形（留作判斷依據，不採用），成品用原版重建。

K45_TRIAL = dict(scale=1.15, src_eye=(768.0, 572.0), dst_eye=(603.0, 423.0), rot_deg=-4.0,
                 tx=[150.0, 322.0, 337.0, 603.0, 760.0, 1254.0], sx=[330.0, 420.0, 632.0, 768.0, 850.0, 1280.0])


def build_045_trial(beckway):
    """正面的 HD 母稿硬轉成 DATO_045 的近側面：近側放大、遠側半張臉壓成一條。"""
    th = math.radians(K45_TRIAL['rot_deg'])
    ct, st = math.cos(th), math.sin(th)
    fx = pb.pchip(K45_TRIAL['tx'], K45_TRIAL['sx'])
    s = K45_TRIAL['scale']

    def inv(tx, ty):
        rx, ry = tx - K45_TRIAL['dst_eye'][0], ty - K45_TRIAL['dst_eye'][1]
        qx = K45_TRIAL['dst_eye'][0] + rx * ct - ry * st
        qy = rx * st + ry * ct
        return fx(qx), K45_TRIAL['src_eye'][1] + qy / s
    return pb.mesh_transform(beckway, inv, step=4).convert('RGB')


def isolated_shade_fix(im, shade, ink_like, max_size=2):
    """墨線旁零星的暗色抗鋸齒格（連通塊不超過 max_size 格）併入相鄰的填色，避免重建後變成一顆顆圓點。"""
    px = im.load()
    g = [[px[x, y] for x in range(80)] for y in range(80)]
    seen = [[False] * 80 for _ in range(80)]
    fix = {}
    for y in range(80):
        for x in range(80):
            if seen[y][x] or g[y][x] not in shade:
                continue
            comp, stack = [], [(x, y)]
            seen[y][x] = True
            while stack:
                cx, cy = stack.pop()
                comp.append((cx, cy))
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    xx, yy = cx + dx, cy + dy
                    if 0 <= xx < 80 and 0 <= yy < 80 and not seen[yy][xx] and g[yy][xx] in shade:
                        seen[yy][xx] = True
                        stack.append((xx, yy))
            if len(comp) > max_size:
                continue
            count = {}
            for cx, cy in comp:
                for dy in (-1, 0, 1):
                    for dx in (-1, 0, 1):
                        xx, yy = cx + dx, cy + dy
                        if 0 <= xx < 80 and 0 <= yy < 80:
                            v = g[yy][xx]
                            if v not in shade and v not in ink_like:
                                count[v] = count.get(v, 0) + 1
            if count:
                pick = sorted(count.items(), key=lambda kv: (-kv[1], kv[0]))[0][0]
                for q in comp:
                    fix[q] = pick
    return fix


HAIR45 = set(range(80, 88)) | {198, 199}
CFG45 = dict(bg_color=HD_BG, detail=[(30, 22, 46, 31)], sigma_d=5.0, detail_t=0.6,
             classes=dict([(k, 'hair') for k in sorted(HAIR45)] + [(k, 'leather') for k in range(113, 119)]))
TEX45 = dict(hair=dict(hair=1.0), brush=dict(graygreen=0.6, cyan=0.5, leather=0.5, blue=0.4))
HAIR45_BOX = (870, 640, 1040, 1120)       # beckway 母稿右側垂髮（髮流方向與 DATO_045 右側相同）


def build_045(dato, beckway, tex):
    shade = set(range(56, 64))
    ink_like = {36, 77, 78, 79, 93, 94, 95, 102, 103, 119, 244, 245, 254}
    cfg = dict(CFG45)
    cfg['pixel_fix'] = isolated_shade_fix(dato, shade, ink_like)
    r = pb.reconstruct(dato, cfg)
    hair_tex = tile_texture(beckway.convert('L').crop(HAIR45_BOX), 6.0)
    hair_tex = hair_tex.point(lambda v: max(0, min(255, int(128 + (v - 128) * 1.6))))
    im = finish_recon(r, [(hair_tex, TEX45['hair']), (tex, TEX45['brush'])])
    return im, dict(recon=r['info'], pixel_fix_count=len(cfg['pixel_fix']), hair_texture_box=HAIR45_BOX,
                    texture=TEX45)


# ====================== 說話者 39：白鬍子老人（原版重建） ======================

CFG39 = dict(bg_color=HD_BG, ink2={110, 111, 116, 117, 118, 119},
             classes=dict([(k, 'beard') for k in (51, 52, 53, 54, 55)] + [(114, 'cloth'), (115, 'cloth')]),
             sigma_d=5.0, detail_t=0.5, detail=[(17, 21, 33, 28), (47, 21, 63, 27)])
TEX39 = dict(hair=dict(beard=1.0, graygreen=0.8), brush=dict(cloth=0.6))
BEARD_BOX = (290, 770, 650, 990)         # party-003（哈瓦特）母稿的鬍子（不含護甲）


def beard_texture(havat, gain):
    t = tile_texture(havat.convert('L').crop(BEARD_BOX), 6.0)
    return t.point(lambda v: max(0, min(255, int(128 + (v - 128) * gain))))


def build_039(dato, havat, tex):
    cfg = dict(CFG39)
    px = dato.load()
    seen = pb.border_bg([[px[x, y] for x in range(80)] for y in range(80)], 74)
    # 不與邊界相連的底色格（鬍鬚與肩之間的空隙）也當底色。
    cfg['pixel_fix'] = {(x, y): pb.BG for y in range(80) for x in range(80) if px[x, y] == 74 and not seen[y][x]}
    r = pb.reconstruct(dato, cfg)
    im = finish_recon(r, [(beard_texture(havat, 1.3), TEX39['hair']), (tex, TEX39['brush'])])
    return im, dict(recon=r['info'], enclosed_bg_cells=len(cfg['pixel_fix']), beard_texture_box=BEARD_BOX,
                    texture=TEX39)


# ====================== 說話者 53：哈瓦特戴全罩頭盔（原版重建） ======================

CFG53 = dict(bg_color=HD_BG, detail=[(8, 9, 44, 19)], sigma_d=5.0, detail_t=0.6)
TEX53 = dict(hair=dict(beard=1.0), brush=dict(graygreen=0.75, gold=0.4, teal=0.4, blue=0.3))
BEARD53_OFFSET = 100                      # 鬍子格搬到空的調色盤索引 156..161


def beard53(x, y, v):
    return 56 <= v <= 61 and x <= 24 and y >= 27


def build_053(dato, havat, tex):
    im, moved = remap_region(dato, beard53, BEARD53_OFFSET)
    cfg = dict(CFG53)
    cfg['classes'] = {k: 'beard' for k in sorted(moved)}
    r = pb.reconstruct(im, cfg)
    out = finish_recon(r, [(beard_texture(havat, 1.6), TEX53['hair']), (tex, TEX53['brush'])])
    return out, dict(recon=r['info'], beard_cells_remapped={str(k): v for k, v in sorted(moved.items())},
                     beard_texture_box=BEARD_BOX, texture=TEX53)


# ====================== 比較圖、收據、主程式 ======================

def save_dev(name, im):
    if not os.path.isdir(WORK_DIR):
        os.mkdir(WORK_DIR)
    pb.gridded(im).save(os.path.join(WORK_DIR, 'dev_' + name))


def main():
    what = sys.argv[1:] or ['all']
    order = (44, 45, 46, 39, 53, 57)
    todo = [n for n in order if 'all' in what or str(n) in what]
    dev = 'all' not in what
    tex = pb.brush_texture()
    results, infos = {}, {}

    def keep(name, im, info):
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (name, im.mode, im.size)
        im.save(os.path.join(OUT_DIR, name), optimize=True)
        results[name] = im
        infos[name] = info
        if dev:
            save_dev(name, im)

    if 44 in todo:
        kelly = Image.open(PROTO + HD_KELLY).convert('RGB')
        im, info = build_044(kelly, tex)
        keep('speaker-044-master.png', im, dict(method='HD 基底變形', base=HD_KELLY, **info))
    dato = {n: Image.open(ORIG % n) for n in order}
    if 46 in todo:
        shan = Image.open(PROTO + HD_SHAN).convert('RGB')
        im, info = build_046(shan)
        keep('speaker-046-master.png', im, dict(method='HD 基底變形', base=HD_SHAN, **info))
    beckway = Image.open(PROTO + HD_BECKWAY).convert('RGB')
    havat = Image.open(PROTO + HD_HAVAT).convert('RGB')
    trial45 = None
    if 45 in todo:
        trial45 = build_045_trial(beckway)
        if not os.path.isdir(WORK_DIR):
            os.mkdir(WORK_DIR)
        trial45.save(os.path.join(WORK_DIR, 'trial-045-warp.png'), optimize=True)
        im, info = build_045(dato[45], beckway, tex)
        keep('speaker-045-master.png', im, dict(method='原版重建', source='DATO_045_m0.png', **info))
    if 39 in todo:
        im, info = build_039(dato[39], havat, tex)
        keep('speaker-039-master.png', im, dict(method='原版重建', source='DATO_039_m0.png', **info))
    if 53 in todo:
        im, info = build_053(dato[53], havat, tex)
        keep('speaker-053-master.png', im, dict(method='原版重建', source='DATO_053_m0.png', **info))
    blank57 = sorted(set(dato[57].getdata()))
    if 57 in todo:
        # DATO_057 整張只有一種顏色（原版這一格是空白頭像）。
        assert dato[57].size == (80, 80) and blank57 == [74], blank57
        keep('speaker-057-master.png', Image.new('RGB', (SIZE, SIZE), HD_BG),
             dict(method='整張 HD 底色', source='DATO_057_m0.png', original_is_blank=True,
                  original_palette_indices=blank57, original_rgb=list(dato[57].getpalette()[74 * 3:74 * 3 + 3]),
                  fill_rgb=list(HD_BG)))
    if dev:
        for name in sorted(results):
            print(name, pb.sha256_file(os.path.join(OUT_DIR, name)))
        return

    protos = {HD_KELLY: Image.open(PROTO + HD_KELLY).convert('RGB'), HD_BECKWAY: beckway,
              HD_SHAN: Image.open(PROTO + HD_SHAN).convert('RGB')}
    plan = [(44, HD_KELLY, 'HD base kelly (speaker 12)', 'master (HD base warp, mirrored)', None),
            (45, HD_BECKWAY, 'HD base beckway (speaker 13), NOT used', 'master (rebuilt from DATO)',
             ('HD base warp trial (rejected)', trial45, 'hd')),
            (46, HD_SHAN, 'HD base shan (speaker 14)', 'master (HD base warp)', None),
            (39, None, None, 'master (rebuilt from DATO)', None),
            (53, None, None, 'master (rebuilt from DATO)', None),
            (57, None, None, 'master (flat HD background; DATO_057 is blank)', None)]
    rows = []
    for n, base, base_label, label, extra in plan:
        im = results['speaker-%03d-master.png' % n]
        rows.append([('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato[n], 'nearest'),
                     (base_label, protos[base], 'hd') if base else None,
                     (label, im, 'hd'),
                     ('master at 80x80, x5 nearest', im, 'small'),
                     extra])
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    pb.make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    trial_path = os.path.join(WORK_DIR, 'trial-045-warp.png')
    receipt = dict(
        schema='fd2-hd-portrait-pilot-receipt-v1',
        date='2026-12-10',
        subject='說話者 44、45、46、39、53、57 的 HD 對白頭像母稿候選（#320 P3 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_p3.py', library='pilot_build.py', library_mount=LIB_DIR,
                  image='fd2-assets-local:20261209', python=sys.version.split()[0], pillow=Image.__version__,
                  deterministic=True, network='none'),
        methods={
            'HD 基底變形': '轉職前本人的 HD 母稿以反向網格（Image.MESH、雙三次）重新構圖，再依轉職後 DATO 補差異。'
                       '44：DATO_044 與轉職前左右相反，先水平翻轉，再放大、傾斜、眼睛略睜、嘴角上提；來源的耳墜以旁邊的'
                       '頭髮與膚色蓋掉；下緣灰綠高領以多邊形、漸層、描邊與筆觸紋理程式重畫。'
                       '46：來源的額飾以上下真實膚色鏡射拉伸後漸層混合補掉；放大、傾斜、鼻口往畫面右推；左緣與下緣'
                       '不取底色與立領，改由髮際內側與頸部延伸；前額兩綹波浪髮束程式重畫並加投影。',
            '原版重建': 'pilot_build.reconstruct()：80x80 調色盤圖分成填色類別與墨線，輪廓追蹤後平滑成多邊形，類別內以色距核'
                    '加模糊做漸層，墨線變細後疊上；底色換成 HD 母稿的藍。本批另加：45 的金髮用 beckway 母稿垂髮的'
                    '高通亮度當髮絲紋理，墨線旁零星暗色格先併入相鄰填色；39 的鬍鬚與眉毛、53 露出的鬍子用 party-003'
                    '（哈瓦特）母稿鬍子的高通亮度當紋理，53 的鬍子格依位置另分類別；金屬面沿用 captain116 的筆觸紋理。',
            '整張 HD 底色': 'DATO_057 的 6400 個像素都是調色盤索引 74（原版這一格是空白頭像），輸出整張 (10,46,130)。',
        },
        decision_045=dict(
            chosen='原版重建',
            tried='HD 基底變形（work/trial-045-warp.png）',
            reason='beckway 母稿是正面臉，DATO_045 是只露一隻眼的近側面、鼻樑構成臉的輪廓線；網格變形只能把遠側半張臉'
                   '壓成一條，做不出鼻子的側面輪廓、嘴角上揚與下巴線，頭帶（金屬片頭帶對素面藍頭帶）、皮甲與垂飾也都不同。',
        ),
        inputs=[entry(ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in order]
        + [entry(PROTO + f, host_proto + f) for f in (HD_KELLY, HD_BECKWAY, HD_SHAN, HD_HAVAT, HD_CAPTAIN)],
        outputs=[entry(os.path.join(OUT_DIR, name), name) for name in sorted(results)]
        + [entry(cmp_path, 'compare.png'), entry(trial_path, 'work/trial-045-warp.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_p3.py'),
                       entry(os.path.join(LIB_DIR, 'pilot_build.py'), 'lib/pilot_build.py')],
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

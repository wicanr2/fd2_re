#!/usr/bin/env python3
"""轉職後鐵諾（說話者 34）HD 頭像候選母稿：由既有 HD 鐵諾母稿程式改製。

輸入（唯讀）：
  /proto/party-002-portrait-style-a-v2-master.png   既有 HD 鐵諾（轉職前）母稿，1254x1254
  /orig/DATO_002_m0.png, /orig/DATO_034_m0.png       原版 80x80 頭像，只用於比較圖
輸出（/out）：
  candidate-a-master.png, candidate-b-master.png, compare.png, receipt.json

做法（全部是 Pillow 加純 Python，無亂數，可重跑）：
  1. 在來源座標加深眉毛與虹膜（依 DATO_034 的濃眉、深色眼）。
  2. 以反向對映網格重新構圖：整體放大並把鼻尖、眼睛移到 DATO_034 的位置，
     下唇到下巴的帶狀區另外拉長（DATO_034 的長方下巴），眉頭壓低、眼睛壓窄。
  3. 左下角依 DATO_034 補回深藍底色與斜向垂下的兜帽邊：兜帽邊取自來源左側
     兜帽緣的同一塊布，拉直後沿設計路徑貼回並提亮。
  4. 輕度銳化，輸出不透明 RGB PNG。

在容器內執行：tools/build_fd2_tino_promoted_portrait.sh <輸出目錄>。使用者 2026-12-09 選定候選 B，
以 tools/register_modern_intro_portraits.py --target 34:tino-promoted --hd 登錄。
"""
import hashlib
import json
import math
import os
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFilter

SRC_PATH = '/proto/party-002-portrait-style-a-v2-master.png'
D002_PATH = '/orig/DATO_002_m0.png'
D034_PATH = '/orig/DATO_034_m0.png'
OUT_DIR = '/out'
SIZE = 1254

# 來源母稿上量到的五官位置（來源像素座標）。
SRC_NOSE_TIP_X = 340.0
SRC_EYE_Y = 458.0
SRC_LIP_BOTTOM_Y = 715.0
SRC_CHIN_Y = 830.0

CANDIDATES = {
    # A：下巴比例貼近既有 HD 鐵諾（原版長下巴照 HD 既有的收斂幅度處理）。
    'a': dict(scale=1.65, jaw=1.12, nose_tx=204.0, eye_ty=262.0,
              brow_drop=12.0, eye_squash=0.14, chin_square=8.0,
              strand=[(430, -150), (520, 0), (600, 70), (700, 132), (813, 194),
                      (900, 262), (1000, 312), (1100, 326), (1254, 300)]),
    # B：下巴更長更方、眉壓得更低，比例往 DATO_034 靠。
    'b': dict(scale=1.56, jaw=1.36, nose_tx=204.0, eye_ty=264.0,
              brow_drop=16.0, eye_squash=0.20, chin_square=14.0,
              strand=[(430, -150), (520, 0), (600, 70), (700, 132), (800, 190),
                      (900, 258), (1000, 312), (1100, 330), (1254, 300)]),
}


# ---------- 數值工具 ----------

def pchip(xs, ys):
    """單調三次內插（Fritsch-Carlson），回傳可呼叫物件；範圍外線性外推。"""
    n = len(xs)
    h = [xs[i + 1] - xs[i] for i in range(n - 1)]
    d = [(ys[i + 1] - ys[i]) / h[i] for i in range(n - 1)]
    m = [0.0] * n
    m[0], m[-1] = d[0], d[-1]
    for i in range(1, n - 1):
        if d[i - 1] * d[i] <= 0:
            m[i] = 0.0
        else:
            w1 = 2 * h[i] + h[i - 1]
            w2 = h[i] + 2 * h[i - 1]
            m[i] = (w1 + w2) / (w1 / d[i - 1] + w2 / d[i])

    def f(x):
        if x <= xs[0]:
            return ys[0] + m[0] * (x - xs[0])
        if x >= xs[-1]:
            return ys[-1] + m[-1] * (x - xs[-1])
        lo, hi = 0, n - 1
        while hi - lo > 1:
            mid = (lo + hi) // 2
            if xs[mid] <= x:
                lo = mid
            else:
                hi = mid
        t = (x - xs[lo]) / h[lo]
        t2, t3 = t * t, t * t * t
        return ((2 * t3 - 3 * t2 + 1) * ys[lo] + (t3 - 2 * t2 + t) * h[lo] * m[lo]
                + (-2 * t3 + 3 * t2) * ys[lo + 1] + (t3 - t2) * h[lo] * m[lo + 1])
    return f


def smoothstep(a, b, x):
    if x <= a:
        return 0.0
    if x >= b:
        return 1.0
    t = (x - a) / (b - a)
    return t * t * (3 - 2 * t)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, 'rb') as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


# ---------- 步驟 1：來源座標的五官加深 ----------

def tone_source(src):
    """眉毛加深略加粗、虹膜加深。只動既有深色筆觸所在的區域。"""
    lum = src.convert('L')
    # 眉毛所在區（不含上眼瞼）。
    region = Image.new('L', src.size, 0)
    ImageDraw.Draw(region).polygon(
        [(380, 402), (440, 386), (520, 376), (655, 380), (658, 426), (560, 431),
         (470, 437), (430, 444), (384, 454)], fill=255)
    region = region.filter(ImageFilter.GaussianBlur(5))
    dark = lum.point(lambda v: max(0, min(255, int((112 - v) * 255 / 46))))
    dark = dark.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.6))
    mask = ImageChops.multiply(dark, region).point(lambda v: int(v * 0.74))
    out = Image.composite(Image.new('RGB', src.size, (20, 15, 22)), src, mask)

    # 虹膜：DATO_034 的眼睛是深色，保留高光。
    iris = Image.new('L', src.size, 0)
    ImageDraw.Draw(iris).ellipse((525, 443, 554, 469), fill=255)
    iris = iris.filter(ImageFilter.GaussianBlur(2.5))
    keep_highlight = lum.point(lambda v: 0 if v > 150 else 255)
    imask = ImageChops.multiply(iris, keep_highlight).point(lambda v: int(v * 0.5))
    out = Image.composite(Image.new('RGB', src.size, (34, 20, 14)), out, imask)
    return out


# ---------- 步驟 2：重新構圖的反向對映 ----------

class Warp:
    def __init__(self, cfg):
        self.cfg = cfg
        s, jaw = cfg['scale'], cfg['jaw']
        self.s = s
        eye_t = cfg['eye_ty']
        band = (150.0 * jaw - (SRC_LIP_BOTTOM_Y - 680.0)) / (SRC_CHIN_Y - SRC_LIP_BOTTOM_Y)
        self.band = band

        def lin(sy):
            return eye_t + (sy - SRC_EYE_Y) * s
        t_lip = lin(SRC_LIP_BOTTOM_Y)
        t_chin = t_lip + (SRC_CHIN_Y - SRC_LIP_BOTTOM_Y) * s * band
        knots = []
        for sy in (100.0, 250.0, 400.0, 458.0, 590.0, 680.0, SRC_LIP_BOTTOM_Y):
            knots.append((lin(sy), sy))
        mid = (SRC_LIP_BOTTOM_Y + SRC_CHIN_Y) / 2
        knots.append((t_lip + (mid - SRC_LIP_BOTTOM_Y) * s * band, mid))
        knots.append((t_chin, SRC_CHIN_Y))
        for sy in (870.0, 950.0, 1100.0, 1250.0):
            knots.append((t_chin + (sy - SRC_CHIN_Y) * s, sy))
        self.inv_y = pchip([k[0] for k in knots], [k[1] for k in knots])
        self.t_chin = t_chin

        # 局部位移（目標座標）：特徵在 (cx,cy) 附近移動 (dx,dy)。
        bd = cfg['brow_drop']
        cs = cfg['chin_square']
        self.bumps = [
            (self.fwd(402, 428), (0.0, bd), 58.0, 46.0),          # 眉頭壓低
            (self.fwd(500, 404), (0.0, bd * 0.6), 70.0, 44.0),    # 眉中段略低
            (self.fwd(343, 592), (-5.0, 2.0), 44.0, 44.0),        # 鼻尖略尖
            (self.fwd(545, 822), (0.0, cs), 78.0, 52.0),          # 下巴底拉平變方
        ]
        self.eye_c = self.fwd(548, 458)
        self.eye_k = cfg['eye_squash']

    def fwd_y(self, sy):
        lo, hi = -900.0, 2400.0
        for _ in range(48):
            mid = (lo + hi) / 2
            if self.inv_y(mid) < sy:
                lo = mid
            else:
                hi = mid
        return (lo + hi) / 2

    def fwd(self, sx, sy):
        return (self.cfg['nose_tx'] + (sx - SRC_NOSE_TIP_X) * self.s, self.fwd_y(sy))

    def inv(self, tx, ty):
        dx = dy = 0.0
        for (cx, cy), (bx, by), sgx, sgy in self.bumps:
            g = math.exp(-0.5 * (((tx - cx) / sgx) ** 2 + ((ty - cy) / sgy) ** 2))
            dx += bx * g
            dy += by * g
        ex, ey = self.eye_c
        g = math.exp(-0.5 * (((tx - ex) / 105.0) ** 2 + ((ty - ey) / 48.0) ** 2))
        dy += -self.eye_k * (ty - ey) * g
        qx, qy = tx - dx, ty - dy
        return (SRC_NOSE_TIP_X + (qx - self.cfg['nose_tx']) / self.s, self.inv_y(qy))


def clampf(v, lo, hi):
    return lo if v < lo else hi if v > hi else v


def mesh_transform(src, fn, box, step, size=(SIZE, SIZE)):
    """fn(tx,ty)->(sx,sy)。以四邊形網格做反向取樣。"""
    x0, y0, x1, y1 = box
    xs = list(range(x0, x1, step)) + [x1]
    ys = list(range(y0, y1, step)) + [y1]
    w, h = src.size
    grid = {}
    for y in ys:
        for x in xs:
            sx, sy = fn(float(x), float(y))
            grid[(x, y)] = (clampf(sx, 0.5, w - 1.5), clampf(sy, 0.5, h - 1.5))
    mesh = []
    for j in range(len(ys) - 1):
        for i in range(len(xs) - 1):
            a, b = xs[i], xs[i + 1]
            c, d = ys[j], ys[j + 1]
            nw, sw, se, ne = grid[(a, c)], grid[(a, d)], grid[(b, d)], grid[(b, c)]
            mesh.append(((a, c, b, d), (nw[0], nw[1], sw[0], sw[1], se[0], se[1], ne[0], ne[1])))
    return src.transform(size, Image.MESH, mesh, Image.BICUBIC)


# ---------- 步驟 3：左下角的底色與兜帽邊 ----------

def detect_outer_edge(src):
    """每個來源列，左側底色到兜帽緣的交界 x（做移動平均去抖）。"""
    px = src.load()
    raw = {}
    for y in range(480, 1010):
        x = 0
        while x < 600:
            r, g, b = px[x, y]
            if not (r < 25 and b > 70 and g < 60):
                break
            x += 1
        raw[y] = x
    out = {}
    for y in range(490, 1000):
        vals = [raw[yy] for yy in range(y - 9, y + 10)]
        out[y] = sum(vals) / len(vals)
    return out


def brighten_cloth(src):
    """兜帽緣在來源是陰影面；DATO_034 垂下的那段是受光的灰綠。只提亮布面，不動底色。"""
    r, g, b = src.split()
    bg = ImageChops.multiply(
        ImageChops.multiply(r.point(lambda v: 255 if v < 25 else 0),
                            b.point(lambda v: 255 if v > 70 else 0)),
        g.point(lambda v: 255 if v < 60 else 0))
    bg = bg.filter(ImageFilter.MaxFilter(3))

    def curve(v):
        f = 255.0 * (v / 255.0) ** 0.5
        if f > 132.0:
            f = 132.0 + (f - 132.0) * 0.3   # 外緣原有的亮線不再放大
        return int(f + 0.5)
    bright = src.point(curve)
    # 往右側受光兜帽的灰綠靠一點。
    lum = bright.convert('L')
    graygreen = Image.merge('RGB', (lum.point(lambda v: min(255, int(v * 0.95))),
                                    lum.point(lambda v: min(255, int(v * 1.04))),
                                    lum.point(lambda v: min(255, int(v * 0.93)))))
    bright = Image.blend(bright, graygreen, 0.45)
    return Image.composite(src, bright, bg)


# 兜帽邊各寬度一律以目標像素計，自外緣（靠底色那一側）起算。
STRIP_KX = 1.3          # 橫向倍率（來源像素 -> 目標像素）
BRIGHT_SOLID = 72.0     # 受光面全亮寬度
BRIGHT_END = 124.0      # 受光面退回陰影的終點
ALPHA_SOLID = 104.0     # 貼片完全不透明的寬度
ALPHA_END = 152.0       # 淡出到既有暗部的終點
STRIP_TY0, STRIP_TY1 = 430.0, 1254.0
STRIP_SY0, STRIP_SY1 = 520.0, 985.0


def ramp_mask(e_out, solid, end, row_gain=None, lead=0.0):
    """每列一條由左到右的遮罩：外緣右側 solid 內為 255，到 end 淡出為 0。
    lead>0 時，外緣左側（底色）不納入。"""
    rows = []
    for ty in range(SIZE):
        if ty < STRIP_TY0:
            rows.append(bytes(SIZE))
            continue
        eo = e_out(float(ty))
        gain = 1.0 if row_gain is None else row_gain(ty)
        a, b = eo + solid, eo + end
        row = bytearray(SIZE)
        start = 0 if lead <= 0 else int(clampf(eo - lead, 0, SIZE))
        ia, ib = int(clampf(a, 0, SIZE)), int(clampf(b, 0, SIZE))
        top = int(255 * gain)
        if ia > start:
            row[start:ia] = bytes([top]) * (ia - start)
        for x in range(max(ia, start), ib):
            row[x] = int(top * (1.0 - smoothstep(a, b, x)))
        rows.append(bytes(row))
    mask = Image.new('L', (SIZE, SIZE), 0)
    mask.frombytes(b''.join(rows))
    return mask


def strand_layer(src, cfg):
    edge = detect_outer_edge(src)
    cloth = brighten_cloth(src)
    e_out = pchip([float(k[0]) for k in cfg['strand']], [float(k[1]) for k in cfg['strand']])

    def strip_sy(ty):
        return STRIP_SY0 + (ty - STRIP_TY0) * (STRIP_SY1 - STRIP_SY0) / (STRIP_TY1 - STRIP_TY0)

    def edge_at(sy):
        y = clampf(sy, 490.0, 998.0)
        y0 = int(y)
        y1 = min(999, y0 + 1)
        t = y - y0
        return edge[y0] * (1 - t) + edge[y1] * t

    def fn(tx, ty):
        sy = strip_sy(ty)
        oe = edge_at(sy)
        eo = e_out(ty)
        u = tx - eo
        if u >= 0:
            sx = oe + u / STRIP_KX
        else:
            k = 1.0 / STRIP_KX
            if eo > 1.0:
                k = min(k, (oe - 6.0) / eo)
            sx = oe + u * k
        return sx, sy

    box = (0, int(STRIP_TY0), 660, SIZE)
    plain = mesh_transform(src, fn, box, 6)
    bright = mesh_transform(cloth, fn, box, 6)
    # DATO_034 的兜帽邊上段在陰影裡、下段受光。
    gain = ramp_mask(e_out, BRIGHT_SOLID, BRIGHT_END, lead=4.0,
                     row_gain=lambda ty: 0.30 + 0.70 * smoothstep(540.0, 800.0, ty))
    layer = Image.composite(bright, plain, gain)
    alpha = ramp_mask(e_out, ALPHA_SOLID, ALPHA_END)
    return layer, alpha, e_out


# ---------- 組合 ----------

def build(src, key):
    cfg = CANDIDATES[key]
    warp = Warp(cfg)
    toned = tone_source(src)
    base = mesh_transform(toned, warp.inv, (0, 0, SIZE, SIZE), 6)
    layer, mask, _ = strand_layer(src, cfg)
    # 臉與頸在前、兜帽邊在後：貼片不得蓋到膚色（含陰影膚色與輪廓線）。
    r, g, b = base.split()
    skin = ImageChops.multiply(ImageChops.subtract(r, b).point(lambda v: 255 if v > 38 else 0),
                               r.point(lambda v: 255 if v > 70 else 0))
    skin = skin.filter(ImageFilter.MaxFilter(11)).filter(ImageFilter.GaussianBlur(2.5))
    mask = ImageChops.multiply(mask, ImageChops.invert(skin))
    out = Image.composite(layer, base, mask)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=45, threshold=2))
    info = dict(config={k: v for k, v in cfg.items()},
                jaw_band_scale=round(warp.band, 4),
                landmarks_target_px={
                    'eye': [round(v, 1) for v in warp.fwd(548, 458)],
                    'nose_tip': [round(v, 1) for v in warp.fwd(340, 590)],
                    'mouth_line_y': round(warp.fwd_y(680), 1),
                    'chin_bottom_y': round(warp.fwd_y(830), 1),
                })
    return out.convert('RGB'), info


def make_compare(d002, d034, hd, cands):
    cell = 480
    tiles = [('DATO_002 x6 nearest', d002.resize((cell, cell), Image.NEAREST)),
             ('DATO_034 x6 nearest', d034.resize((cell, cell), Image.NEAREST)),
             ('HD party-002 480', hd.resize((cell, cell), Image.LANCZOS))]
    for name, im in cands:
        tiles.append((name + ' 480', im.resize((cell, cell), Image.LANCZOS)))
    row2 = [('DATO_034 80 x6', d034.resize((cell, cell), Image.NEAREST))]
    for name, im in cands:
        small = im.resize((80, 80), Image.LANCZOS)
        row2.append((name + ' 80 x6', small.resize((cell, cell), Image.NEAREST)))
    pad, label = 8, 18
    cols = max(len(tiles), len(row2))
    w = cols * cell + (cols + 1) * pad
    h = 2 * (cell + label) + 3 * pad
    sheet = Image.new('RGB', (w, h), (24, 24, 28))
    d = ImageDraw.Draw(sheet)
    for r, items in enumerate((tiles, row2)):
        y = pad + r * (cell + label + pad)
        for i, (name, im) in enumerate(items):
            x = pad + i * (cell + pad)
            d.text((x, y + 3), name, fill=(230, 230, 230))
            sheet.paste(im, (x, y + label))
    return sheet


def main():
    src = Image.open(SRC_PATH).convert('RGB')
    assert src.size == (SIZE, SIZE), src.size
    d002 = Image.open(D002_PATH).convert('RGB')
    d034 = Image.open(D034_PATH).convert('RGB')
    keys = sys.argv[1:] or ['a', 'b']
    cands, infos, outputs = [], {}, []
    for key in keys:
        im, info = build(src, key)
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE)
        path = os.path.join(OUT_DIR, 'candidate-%s-master.png' % key)
        im.save(path, optimize=True)
        cands.append(('candidate-' + key, im))
        infos['candidate-%s-master.png' % key] = info
        outputs.append(path)
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    make_compare(d002, d034, src, cands).save(cmp_path, optimize=True)
    outputs.append(cmp_path)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path),
                    sha256=sha256_file(container_path))
    host_proto = 'remake/generated-assets/modern-theme-prototypes'
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits'
    receipt = dict(
        schema='fd2-hd-portrait-candidate-receipt-v1',
        date='2026-12-09',
        subject='說話者 34（轉職後鐵諾，原版 DATO_034）故事對白 HD 頭像候選母稿',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        method='程式改製：以既有 HD 鐵諾母稿 party-002-portrait-style-a-v2-master.png 為唯一圖源，'
               '重新構圖並局部改五官；不是影像生成模型輸出，也不是新繪製',
        generative_model=None,
        tool=dict(program='tools/build_fd2_tino_promoted_portrait.py',
                  runner='tools/build_fd2_tino_promoted_portrait.sh',
                  image='fd2-assets-local:20261209', python=sys.version.split()[0],
                  pillow=Image.__version__ if hasattr(Image, '__version__') else None,
                  deterministic=True),
        edits=[
            '眉毛加深、略加粗（來源既有筆觸所在區域合成深色）',
            '虹膜加深，保留高光',
            '整體放大並重新定位：鼻尖與眼睛移到 DATO_034 的位置',
            '下唇到下巴的帶狀區縱向拉長（長方下巴），下巴底局部拉平',
            '眉頭壓低、眼睛縱向壓窄、鼻尖略向左',
            '左下角補回深藍底色與斜向垂下的兜帽邊（取自來源左側兜帽緣，拉直、提亮後貼回）',
            '輕度銳化（UnsharpMask 2.0／45／2）',
        ],
        inputs=[entry(SRC_PATH, host_proto + '/party-002-portrait-style-a-v2-master.png'),
                entry(D002_PATH, host_orig + '/DATO_002_m0.png'),
                entry(D034_PATH, host_orig + '/DATO_034_m0.png')],
        outputs=[entry(p, os.path.basename(p)) for p in outputs],
        program_files=[entry(os.path.abspath(__file__), 'tools/build_fd2_tino_promoted_portrait.py')],
        candidates=infos,
        status='候選，未登錄 catalog，未同步私人素材庫',
    )
    with open(os.path.join(OUT_DIR, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2)
        fh.write('\n')
    for p in outputs:
        print(os.path.basename(p), os.path.getsize(p), sha256_file(p))


if __name__ == '__main__':
    main()

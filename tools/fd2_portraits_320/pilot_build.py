#!/usr/bin/env python3
"""HD 對白頭像試作批（#320）：說話者 32、41、135、68 的母稿候選。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                      原版 80x80 頭像（調色盤圖）
  /proto/*-portrait-style-a-*-master.png     既有 HD 母稿（1254x1254）
輸出（/out）：
  speaker-032-master.png、speaker-041-master.png、speaker-135-master.png、speaker-068-master.png
  speaker-032-master-alt.png、speaker-041-master-alt.png、compare.png、receipt.json

兩種做法，全部是 Pillow 加純 Python，無亂數，同輸入重跑位元組相同：
  甲、HD 基底變形（32、41）：既有 HD 母稿以反向網格重新構圖，再依原版補差異。
  乙、原版重建（135、68，以及 32、41 的替代候選）：80x80 調色盤圖分成填色類別與墨線，
      輪廓追蹤後沿輪廓平滑成多邊形，類別內以色距核加模糊做漸層，墨線變細後疊上。
"""
import hashlib
import json
import os
import sys
import math
from PIL import Image, ImageChops, ImageFilter, ImageMath

WORK = 320
BIG = 1280
SIZE = 1254
BG = 255

RAMPS = [(32, 39, 'red'), (40, 47, 'skin'), (56, 63, 'skin'), (64, 71, 'r64'), (72, 79, 'blue'),
         (80, 87, 'gold'), (88, 95, 'teal'), (96, 103, 'cyan'), (104, 111, 'graygreen'),
         (184, 191, 'pale'), (192, 199, 'r192'), (200, 207, 'ltblue'), (216, 223, 'pink'),
         (244, 245, 'dark'), (254, 254, 'black')]


def lum(c):
    return 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]


def cdist(a, b):
    la, lb = (a[0] + a[1] + a[2]) / 3.0, (b[0] + b[1] + b[2]) / 3.0
    c1 = (a[0] - a[2]) - (b[0] - b[2])
    c2 = (a[1] - (a[0] + a[2]) / 2.0) - (b[1] - (b[0] + b[2]) / 2.0)
    return math.sqrt((la - lb) ** 2 + c1 * c1 + c2 * c2)


def kernel(d, d0, d1):
    if d <= d0:
        return 1.0
    if d >= d1:
        return 0.0
    return 0.5 * (1 + math.cos(math.pi * (d - d0) / (d1 - d0)))


def scale2x(g):
    h, w = len(g), len(g[0])
    out = [[0] * (2 * w) for _ in range(2 * h)]
    for y in range(h):
        up = g[y - 1] if y > 0 else g[y]
        dn = g[y + 1] if y < h - 1 else g[y]
        row = g[y]
        o0, o1 = out[2 * y], out[2 * y + 1]
        for x in range(w):
            e = row[x]
            b, hh = up[x], dn[x]
            d = row[x - 1] if x > 0 else e
            f = row[x + 1] if x < w - 1 else e
            if b != hh and d != f:
                o0[2 * x] = d if d == b else e
                o0[2 * x + 1] = f if b == f else e
                o1[2 * x] = d if d == hh else e
                o1[2 * x + 1] = f if hh == f else e
            else:
                o0[2 * x] = o0[2 * x + 1] = o1[2 * x] = o1[2 * x + 1] = e
    return out


def border_bg(g, bg_index):
    h, w = len(g), len(g[0])
    seen = [[False] * w for _ in range(h)]
    stack = [(x, y) for x in range(w) for y in (0, h - 1)] + [(x, y) for y in range(h) for x in (0, w - 1)]
    while stack:
        x, y = stack.pop()
        if seen[y][x] or g[y][x] != bg_index:
            continue
        seen[y][x] = True
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            xx, yy = x + dx, y + dy
            if 0 <= xx < w and 0 <= yy < h and not seen[yy][xx]:
                stack.append((xx, yy))
    return seen


def lam(fn, **kw):
    return ImageMath.lambda_eval(fn, **kw)


def grid_image(g, size=BIG):
    h, w = len(g), len(g[0])
    im = Image.new('L', (w, h))
    im.putdata([v for row in g for v in row])
    return im.resize((size, size), Image.NEAREST)


def lut_mask(members):
    return [255 if i in members else 0 for i in range(256)]


def class_field(big_idx, members, colors, p):
    """類別內的平滑顏色場（RGB）。"""
    members = sorted(members)
    sig_m, sig_w = p['sigma_m'], p['sigma_w']
    eps = 5
    # 遠處外推用：類別整體的寬模糊。
    lut_a = lut_mask(set(members))
    wide_a = big_idx.point(lut_a).filter(ImageFilter.GaussianBlur(p['sigma_x']))
    mean = [sum(colors[k][b] for k in members) / len(members) for b in range(3)]
    wide = []
    for b in range(3):
        lp = [colors[i][b] if i in colors and i in members else 0 for i in range(256)]
        pb = big_idx.point(lp).filter(ImageFilter.GaussianBlur(p['sigma_x']))
        mb = int(round(mean[b]))
        wide.append(lam(lambda v: (v['p'] * 255 + 2 * mb) / (v['a'] + 2), p=pb, a=wide_a))
    if len(members) == 1:
        return Image.merge('RGB', [w.convert('L') for w in wide])
    num = [Image.new('I', big_idx.size, 0) for _ in range(3)]
    den = Image.new('I', big_idx.size, 0)
    for k in members:
        ck = big_idx.point(lut_mask({k})).filter(ImageFilter.GaussianBlur(sig_m))
        la = [0] * 256
        lps = [[0] * 256 for _ in range(3)]
        for i in members:
            s = kernel(cdist(colors[k], colors[i]), p['d0'], p['d1'])
            if s > 0:
                la[i] = int(round(255 * s))
                for b in range(3):
                    lps[b][i] = int(round(colors[i][b] * s))
        a = big_idx.point(la).filter(ImageFilter.GaussianBlur(sig_w))
        den = lam(lambda v: v['d'] + v['w'], d=den, w=ck)
        for b in range(3):
            pb = big_idx.point(lps[b]).filter(ImageFilter.GaussianBlur(sig_w))
            col = colors[k][b]
            num[b] = lam(lambda v: v['n'] + v['w'] * ((v['p'] * 255 + eps * col) / (v['a'] + eps)),
                         n=num[b], w=ck, p=pb, a=a)
    bands = []
    for b in range(3):
        bands.append(lam(lambda v: (v['n'] + 3 * v['x']) / (v['d'] + 3), n=num[b], d=den, x=wide[b]).convert('L'))
    return Image.merge('RGB', bands)


# ---------- 輪廓：追蹤、沿輪廓平滑、多邊形填色 ----------

def trace_loops(cg, target, conn8):
    """cg：類別格（列的串列）。回傳封閉輪廓串列，每條是邊中點座標（格座標）。區域在行進方向右手邊。"""
    h, w = len(cg), len(cg[0])
    nxt = {}
    for y in range(h):
        row = cg[y]
        for x in range(w):
            if row[x] not in target:
                continue
            if y == 0 or cg[y - 1][x] not in target:
                nxt.setdefault((x, y), []).append((x + 1, y))
            if x == w - 1 or row[x + 1] not in target:
                nxt.setdefault((x + 1, y), []).append((x + 1, y + 1))
            if y == h - 1 or cg[y + 1][x] not in target:
                nxt.setdefault((x + 1, y + 1), []).append((x, y + 1))
            if x == 0 or row[x - 1] not in target:
                nxt.setdefault((x, y + 1), []).append((x, y))
    def succ(a, b):
        cand = nxt[b]
        if len(cand) == 1:
            return cand[0]
        d = (b[0] - a[0], b[1] - a[1])
        want = (d[1], -d[0]) if conn8 else (-d[1], d[0])
        for q in cand:
            if (q[0] - b[0], q[1] - b[1]) == want:
                return q
        raise AssertionError('輪廓追蹤：找不到後繼邊')

    loops = []
    used = set()
    for a0 in sorted(nxt):
        for b0 in nxt[a0]:
            if (a0, b0) in used:
                continue
            a, b = a0, b0
            pts = []
            while (a, b) not in used:
                used.add((a, b))
                pts.append(((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0))
                a, b = b, succ(a, b)
            loops.append(pts)
    return loops


def poly_area(pts):
    s = 0.0
    n = len(pts)
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        s += x0 * y1 - x1 * y0
    return s / 2.0


def gauss_cyclic(pts, sigma):
    n = len(pts)
    r = max(1, int(math.ceil(3 * sigma)))
    ws = [math.exp(-0.5 * (i / sigma) ** 2) for i in range(-r, r + 1)]
    tot = sum(ws)
    out = []
    for i in range(n):
        sx = sy = 0.0
        for j, wgt in enumerate(ws):
            q = pts[(i + j - r) % n]
            sx += q[0] * wgt
            sy += q[1] * wgt
        out.append((sx / tot, sy / tot))
    return out


def smooth_loop(pts, sigma, comp=0.8):
    n = len(pts)
    sg = min(sigma, n / 10.0)
    if sg < 0.3:
        sg = 0.3
    a0 = poly_area(pts)
    s1 = gauss_cyclic(pts, sg)
    s2 = gauss_cyclic(s1, sg)
    out = [(p1[0] + comp * (p1[0] - p2[0]), p1[1] + comp * (p1[1] - p2[1])) for p1, p2 in zip(s1, s2)]
    a1 = poly_area(out)
    if n < 80 and abs(a1) > 1e-6 and a0 * a1 > 0:
        k = min(1.6, math.sqrt(abs(a0 / a1)))
        cx = sum(q[0] for q in out) / n
        cy = sum(q[1] for q in out) / n
        out = [(cx + (q[0] - cx) * k, cy + (q[1] - cy) * k) for q in out]
    return out


def chaikin(pts, rounds=2):
    for _ in range(rounds):
        n = len(pts)
        out = []
        for i in range(n):
            x0, y0 = pts[i]
            x1, y1 = pts[(i + 1) % n]
            out.append((0.75 * x0 + 0.25 * x1, 0.75 * y0 + 0.25 * y1))
            out.append((0.25 * x0 + 0.75 * x1, 0.25 * y0 + 0.75 * y1))
        pts = out
    return pts


def region_mask(cg, target, conn8, sigma, big=BIG):
    """類別區域的平滑遮罩（L，big x big，抗鋸齒）。"""
    from PIL import ImageDraw
    h = len(cg)
    ss = 2 * big
    k = ss / float(h)
    mask = Image.new('1', (ss, ss), 0)
    for loop in trace_loops(cg, target, conn8):
        if len(loop) < 3:
            continue
        pts = chaikin(smooth_loop(loop, sigma))
        xy = [(x * k, y * k) for x, y in pts]
        x0 = max(0, int(min(q[0] for q in xy)) - 2)
        y0 = max(0, int(min(q[1] for q in xy)) - 2)
        x1 = min(ss, int(max(q[0] for q in xy)) + 3)
        y1 = min(ss, int(max(q[1] for q in xy)) + 3)
        if x1 <= x0 or y1 <= y0:
            continue
        tmp = Image.new('1', (x1 - x0, y1 - y0), 0)
        ImageDraw.Draw(tmp).polygon([(q[0] - x0, q[1] - y0) for q in xy], fill=1)
        mask.paste(ImageChops.logical_xor(mask.crop((x0, y0, x1, y1)), tmp), (x0, y0))
    return mask.convert('L').reduce(2)


def fill_ink(cg, ink_ids):
    """墨線格讓給相鄰的填色類別（兩側同時往內長，交界落在線的中央）。"""
    h, w = len(cg), len(cg[0])
    g = [row[:] for row in cg]
    frontier = [(x, y) for y in range(h) for x in range(w) if g[y][x] in ink_ids]
    while frontier:
        assign = {}
        rest = []
        for x, y in frontier:
            pick = None
            for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                xx, yy = x + dx, y + dy
                if 0 <= xx < w and 0 <= yy < h and g[yy][xx] not in ink_ids:
                    pick = g[yy][xx]
                    break
            if pick is None:
                rest.append((x, y))
            else:
                assign[(x, y)] = pick
        if not assign:
            break
        for (x, y), v in assign.items():
            g[y][x] = v
        frontier = rest
    return g


def nearest2(g):
    out = []
    for row in g:
        r2 = []
        for v in row:
            r2 += [v, v]
        out.append(r2)
        out.append(r2[:])
    return out


DEFAULTS = dict(sigma_f=10.0, sigma_m=5.0, sigma_w=10.0, sigma_x=40.0, d0=25.0, d1=80.0,
                aa_delta=30.0, sigma_i=4.0, ink_t=0.84, ink_soft=0.10, ink_lum=36.0, sigma_s=3.0, sigma_si=3.0, sigma_d=4.0, detail_t=0.70, ao=0.22, ao_sigma=14.0, ao_color=(40, 16, 20),
                bg_index=74, bg_color=(6, 30, 134))


def reconstruct(im, cfg=None):
    """im：P 模式 80x80。回傳 dict(image=RGB 1280, bg=底色權重 L, layers=...)。"""
    p = dict(DEFAULTS)
    p.update(cfg or {})
    assert im.mode == 'P' and im.size == (80, 80)
    pal = im.getpalette()
    px = im.load()
    g = [[px[x, y] for x in range(80)] for y in range(80)]
    colors = {}
    for row in g:
        for v in row:
            if v not in colors:
                colors[v] = tuple(pal[v * 3:v * 3 + 3])
    assert BG not in colors
    has_bg = False
    if p['bg_index'] in colors:
        seen = border_bg(g, p['bg_index'])
        for y in range(80):
            for x in range(80):
                if seen[y][x]:
                    g[y][x] = BG
                    has_bg = True
    if has_bg:
        colors[BG] = tuple(p['bg_color'])
    for (x, y), v in p.get('pixel_fix', {}).items():
        g[y][x] = v
        if v not in colors:
            colors[v] = tuple(pal[v * 3:v * 3 + 3])
    for src, dst in p.get('recolor', {}).items():
        colors[src] = tuple(dst)
    used = sorted({v for row in g for v in row})

    # 類別。
    cls = {}
    ink = p.get('ink')
    ink2 = set(p.get('ink2', ()))
    for k in used:
        if k == BG:
            cls[k] = 'bg'
            continue
        name = None
        for lo, hi, nm in RAMPS:
            if lo <= k <= hi:
                name = nm
        if name is None:
            name = 'c%d' % k
        cls[k] = name
    cls.update(p.get('classes', {}))
    for k in used:
        if k in ink2:
            cls[k] = 'ink2'
        elif (ink is not None and k in ink) or (ink is None and k != BG and lum(colors[k]) < p['ink_lum']
                                                 and k not in p.get('not_ink', ())):
            cls[k] = 'ink'
    names = sorted(set(cls.values()))
    cid = {n: i for i, n in enumerate(names)}
    cg = [[cid[cls[v]] for v in row] for row in g]

    col_big = grid_image(scale2x(scale2x(g)))
    cls_big = grid_image(scale2x(scale2x(cg)))

    fills = [n for n in names if n not in ('ink', 'ink2')]
    cov = {}
    gmax = None
    for n in fills:
        m = cls_big.point(lut_mask({cid[n]})).filter(ImageFilter.GaussianBlur(p['sigma_f']))
        cov[n] = m
        gmax = m if gmax is None else ImageChops.lighter(gmax, m)
    num = [Image.new('I', (BIG, BIG), 0) for _ in range(3)]
    den = Image.new('I', (BIG, BIG), 0)
    bg_w = None
    for n in fills:
        w = ImageChops.subtract(cov[n], gmax, p['aa_delta'] / 255.0, 255)
        if n == 'bg':
            bg_w = w
        if w.getbbox() is None:
            continue
        members = {k for k in used if cls[k] == n}
        field = class_field(col_big, members, colors, p)
        den = lam(lambda v: v['d'] + v['w'], d=den, w=w)
        for b, band in enumerate(field.split()):
            num[b] = lam(lambda v: v['n'] + v['w'] * v['f'], n=num[b], w=w, f=band)
    out = Image.merge('RGB', [lam(lambda v: (v['n'] + v['d'] / 2) / v['d'], n=num[b], d=den).convert('L')
                              for b in range(3)])
    if bg_w is not None:
        bg_w = lam(lambda v: (v['w'] * 255 + v['d'] / 2) / v['d'], w=bg_w, d=den).convert('L')
    # 細節框（眼睛等）：類別內用窄模糊、墨線不變細。
    detail = None
    if p.get('detail'):
        from PIL import ImageDraw
        detail = Image.new('L', (BIG, BIG), 0)
        dd = ImageDraw.Draw(detail)
        for x0, y0, x1, y1 in p['detail']:
            dd.rectangle((x0 * 16, y0 * 16, x1 * 16, y1 * 16), fill=255)
        detail = detail.filter(ImageFilter.GaussianBlur(12))
    pn = dict(p)
    pn['sigma_w'] = p['sigma_d']
    pn['sigma_m'] = min(p['sigma_m'], p['sigma_d'])

    def get_field(n):
        members = {k for k in used if cls[k] == n}
        f = class_field(col_big, members, colors, p)
        if detail is not None and len(members) > 1:
            f = Image.composite(class_field(col_big, members, colors, pn), f, detail)
        return f

    cg2 = nearest2(cg)
    ink_ids = {cid[n] for n in ('ink', 'ink2') if n in cid}
    cgf = fill_ink(cg2, ink_ids)
    count = {n: sum(row.count(cid[n]) for row in cgf) for n in fills}
    order = sorted(fills, key=lambda n: (n != 'bg', -count[n], n))
    if bg_w is None:
        bg_w = Image.new('L', (BIG, BIG), 0)
    masks = {}
    for n in order:
        if count[n] == 0:
            continue
        m = region_mask(cgf, {cid[n]}, False, p['sigma_s'])
        masks[n] = m
        out = Image.composite(get_field(n), out, m)
        bg_w = ImageChops.multiply(bg_w, ImageChops.invert(m))
        if n == 'bg':
            bg_w = ImageChops.lighter(bg_w, m)
    alphas = {}
    for n, key_t in (('ink2', 'ink2_t'), ('ink', 'ink_t')):
        if n not in cid:
            continue
        m = region_mask(cg2, {cid[n]}, True, p['sigma_si'])
        gi = m.filter(ImageFilter.GaussianBlur(p['sigma_i']))
        t = int(round(p.get(key_t, p['ink_t']) * 255))
        tmap = Image.new('L', (BIG, BIG), t)
        if detail is not None:
            tmap = Image.composite(Image.new('L', (BIG, BIG), int(round(p['detail_t'] * 255))), tmap, detail)
        gain = int(round(1.0 / p['ink_soft']))
        # 以鄰域最大值正規化：斜線（較細）與直線（較粗）用同一比例變細，不會整條消失。
        lmax = gi.filter(ImageFilter.MaxFilter(13))
        alpha = lam(lambda v: (v['g'] * 255 / (v['m'] + 1) - v['t']) * gain + 128, g=gi, m=lmax, t=tmap).convert('L')
        alpha = ImageChops.multiply(alpha, gi.point(lambda v: 255 if v > 40 else 0))
        if p['ao'] > 0:
            # 墨線旁的填色略壓暗，做出體積感；底色不壓。
            sh = alpha.filter(ImageFilter.GaussianBlur(p['ao_sigma']))
            sh = ImageChops.multiply(sh, ImageChops.invert(bg_w)).point(lambda v: int(v * p['ao']))
            out = Image.composite(Image.new('RGB', (BIG, BIG), p['ao_color']), out, sh)
        out = Image.composite(get_field(n), out, alpha)
        alphas[n] = alpha
        bg_w = ImageChops.multiply(bg_w, ImageChops.invert(alpha))
    info = dict(colors=len(used), classes={n: sorted(k for k in used if cls[k] == n) for n in names},
                params={k: v for k, v in p.items() if isinstance(v, (int, float))})
    return dict(image=out, bg=bg_w, ink=alphas, masks=masks, info=info)



# ====================== 共用工具 ======================

from PIL import ImageDraw

OUT_DIR = '/out'
ORIG = '/orig/DATO_%03d_m0.png'
PROTO = '/proto/'
HD_SOL = 'party-000-portrait-style-a-v2-master.png'
HD_YUNI = 'yuni-portrait-style-a-v1-master.png'
HD_CAPTAIN = 'captain116-portrait-style-a-v1-master.png'
HD_BG = (10, 46, 130)       # 既有 HD 母稿（國王 48、山賊 96）的底色


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, 'rb') as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def pchip(xs, ys):
    """單調三次內插（Fritsch-Carlson）；範圍外線性外推。"""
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


def clampf(v, lo, hi):
    return lo if v < lo else hi if v > hi else v


def mesh_transform(src, fn, step=6, size=(SIZE, SIZE)):
    """fn(tx,ty)->(sx,sy)。以四邊形網格做反向取樣。"""
    xs = list(range(0, size[0], step)) + [size[0]]
    ys = list(range(0, size[1], step)) + [size[1]]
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


def gridded(im, step=100):
    im = im.copy()
    d = ImageDraw.Draw(im)
    for v in range(0, im.size[0], step):
        d.line([(v, 0), (v, im.size[1])], fill=(255, 255, 0), width=1)
        d.line([(0, v), (im.size[0], v)], fill=(255, 255, 0), width=1)
        d.text((v + 3, 3), str(v), fill=(255, 255, 255))
        d.text((3, v + 3), str(v), fill=(255, 255, 255))
    return im


# ====================== 筆觸紋理（取自既有 HD 母稿的平坦金屬面） ======================

TEX_BOX = (210, 585, 530, 1085)     # captain116 面甲左側平面


def brush_texture(size=BIG):
    """高通後的筆觸亮度（128 為中性）。平移鋪滿，接縫以 48 像素交疊淡接，不做鏡像。"""
    cap = Image.open(PROTO + HD_CAPTAIN).convert('L').crop(TEX_BOX)
    hp = ImageChops.subtract(cap, cap.filter(ImageFilter.GaussianBlur(8)), 1.0, 128)
    w, h = hp.size
    ov = 48
    ramp_x = Image.new('L', (w, h), 255)
    d = ImageDraw.Draw(ramp_x)
    for i in range(ov):
        d.line([(i, 0), (i, h)], fill=int(255 * smoothstep(0, ov, i)))
    ramp_y = Image.new('L', (w, h), 255)
    d = ImageDraw.Draw(ramp_y)
    for i in range(ov):
        d.line([(0, i), (w, i)], fill=int(255 * smoothstep(0, ov, i)))
    edge = ImageChops.multiply(ramp_x, ramp_y)
    out = Image.new('L', (size, size), 128)
    for y in range(-ov, size, h - ov):
        for x in range(-ov, size, w - ov):
            out.paste(hp, (x, y), edge)
    return out


def apply_texture(img, tex, strength):
    bands = [lam(lambda v: v['b'] + (v['t'] - 128) * v['s'] / 255, b=b, t=tex, s=strength).convert('L')
             for b in img.split()]
    return Image.merge('RGB', bands)


def finish_recon(r, tex, tex_cfg):
    """原版重建的收尾：分類別加筆觸紋理（墨線與底色不加），縮到 1254，輕度銳化。"""
    img = r['image']
    strength = Image.new('L', img.size, 0)
    for name in sorted(tex_cfg):
        if name in r['masks']:
            k = tex_cfg[name]
            strength = ImageChops.add(strength, r['masks'][name].point(lambda v: int(v * k)))
    for name in sorted(r['ink']):
        strength = ImageChops.multiply(strength, ImageChops.invert(r['ink'][name]))
    img = apply_texture(img, tex, strength)
    img = img.resize((SIZE, SIZE), Image.LANCZOS)
    return img.filter(ImageFilter.UnsharpMask(radius=2.0, percent=40, threshold=2))


RECON_CFG = {
    135: dict(bg_color=HD_BG, ink2={110, 111}, sigma_d=5.0, detail_t=0.55,
              detail=[(17, 21, 31, 29), (48, 21, 62, 28)]),
    68: dict(bg_color=HD_BG, ink={254, 244, 245, 39}),
    32: dict(bg_color=HD_BG, detail=[(20, 17, 46, 27), (54, 49, 80, 80)]),
    41: dict(bg_color=HD_BG, ink=set(),
             classes={k: 'hair' for k in (33, 34, 35, 36, 37, 38, 59, 60, 61, 62, 63)},
             detail=[(8, 28, 22, 36), (33, 28, 49, 36), (20, 48, 38, 56)]),
}
TEX_CFG = {
    135: dict(graygreen=0.35, pale=0.4, cyan=0.4, gold=0.45, teal=0.35, red=0.35),
    68: dict(graygreen=0.75),
    32: dict(graygreen=0.7, blue=0.45, pale=0.4, cyan=0.4, ltblue=0.4, red=0.3),
    41: dict(hair=0.3, blue=0.3),
}


# ====================== 說話者 32：索爾轉職後（HD 基底變形） ======================

SOL = dict(scale=1.33, src_eye=(500.0, 465.0), dst_eye=(486.0, 368.0), band=35.0)
# 目標座標：衣領頂端上方的那一條線。線以下不再取樣衣領，改由線上方的頸部與底色往下延伸
#（DATO_032 是裸頸，沒有轉職前的立領）。
SOL_COLLAR = [(372.0, 1070.0), (470.0, 1028.0), (550.0, 992.0), (570.0, 955.0), (700.0, 955.0),
              (790.0, 948.0), (860.0, 925.0), (1000.0, 880.0), (1180.0, 845.0), (1254.0, 835.0)]
SOL_ARMOR_BOX = (840, 760, 800)     # 護甲貼片：x 起點、y 淡入起點、y 淡入終點（目標像素）


def sol_inv_factory():
    s = SOL['scale']
    y0 = pchip([k[0] for k in SOL_COLLAR], [k[1] for k in SOL_COLLAR])
    band = SOL['band']

    def inv(tx, ty):
        if tx >= SOL_COLLAR[0][0]:
            top = y0(tx) - band
            if ty > top:
                ty = top + band * (1.0 - math.exp(-(ty - top) / band))
        return (SOL['src_eye'][0] + (tx - SOL['dst_eye'][0]) / s,
                SOL['src_eye'][1] + (ty - SOL['dst_eye'][1]) / s)
    return inv


# 護甲（依 DATO_032 右下角的配置重畫）：座標為目標像素。
ARMOR = dict(
    rim=[(886, 814), (884, 900), (880, 1000), (888, 1100), (900, 1280), (950, 1280), (940, 1100),
         (952, 1000), (975, 900), (988, 840), (984, 806), (958, 791), (914, 793)],
    plate=[(968, 872), (1040, 842), (1150, 830), (1280, 834), (1280, 1280), (938, 1280), (946, 1100),
           (954, 1000)],
    trim_top=[(976, 912), (1045, 884), (1150, 872), (1280, 876), (1280, 908), (1150, 904), (1052, 916),
              (984, 944)],
    trim_side=[(1150, 904), (1183, 904), (1188, 1280), (1154, 1280)],
    spec=(1036, 962, 1104, 1040),
    outline=(10, 12, 30), outline_w=4,
    plate_base=(104, 110, 92), plate_light=(156, 166, 144), plate_dark=(56, 58, 46),
    rim_base=(52, 82, 162), rim_light=(98, 130, 208), rim_cap=(134, 164, 228), rim_dark=(26, 46, 116),
    trim_base=(56, 88, 170), trim_light=(108, 138, 212), trim_dark=(30, 50, 122),
    spec_color=(206, 222, 222),
    neck_shadow=(96, 40, 22),
    hair_over_fade=28.0,
)


def paint_armor(tex):
    """回傳 (RGB 護甲圖層, L 不透明度, L 頸部投影)，皆為 1254x1254。2 倍超取樣。"""
    k = 2
    n = SIZE * k
    A = ARMOR

    def sc(pts):
        return [(x * k, y * k) for x, y in pts]

    def smooth(pts, rounds=3):
        return sc(chaikin(pts, rounds))

    def mask_of(pts):
        m = Image.new('L', (n, n), 0)
        ImageDraw.Draw(m).polygon(pts, fill=255)
        return m

    def soft(shape_fn, sigma):
        m = Image.new('L', (n, n), 0)
        shape_fn(ImageDraw.Draw(m))
        return m.filter(ImageFilter.GaussianBlur(sigma * k))

    state = dict(img=Image.new('RGB', (n, n), A['outline']))
    ow = A['outline_w'] * k

    def put(mask, base, lights):
        layer = Image.new('RGB', (n, n), base)
        for color, m in lights:
            layer = Image.composite(Image.new('RGB', (n, n), color), layer, m)
        state['img'] = Image.composite(layer, state['img'], mask)

    def stroke(pts):
        ImageDraw.Draw(state['img']).line(pts + [pts[0]], fill=A['outline'], width=ow, joint='curve')

    def bevel(mask, amount=90):
        """輪廓內側一圈亮邊（左上受光）。"""
        inner = mask.filter(ImageFilter.GaussianBlur(5 * k))
        edge = ImageChops.multiply(ImageChops.invert(inner), mask)
        lit = soft(lambda d: d.polygon(sc([(860, 760), (1280, 760), (860, 1280)]), fill=255), 60)
        return ImageChops.multiply(edge, lit).point(lambda v: min(255, int(v * amount / 100.0)))

    # 甲片
    plate = smooth(A['plate'], 2)
    pm = mask_of(plate)
    put(pm, A['plate_base'], [
        (A['plate_light'], soft(lambda d: d.ellipse((940 * k, 920 * k, 1150 * k, 1120 * k), fill=140), 50)),
        (A['plate_dark'], soft(lambda d: d.polygon(sc([(1200, 1100), (1280, 1040), (1280, 1280), (1080, 1280)]),
                                                   fill=200), 45)),
        (A['plate_dark'], soft(lambda d: d.line(sc([(990, 950), (1052, 924), (1150, 912), (1280, 916)]),
                                                fill=150, width=22 * k), 9)),
        (A['plate_dark'], soft(lambda d: d.line(sc([(1196, 910), (1200, 1280)]), fill=140, width=22 * k), 9)),
        (A['plate_dark'], soft(lambda d: d.line(sc([(985, 880), (1280, 838)]), fill=120, width=30 * k), 12)),
        (A['plate_light'], bevel(pm)),
        (A['spec_color'], soft(lambda d: d.ellipse(tuple(v * k for v in A['spec']), fill=235), 9)),
        ((240, 246, 246), soft(lambda d: d.ellipse((1052 * k, 976 * k, 1084 * k, 1010 * k), fill=255), 5)),
    ])
    stroke(plate)
    # 藍色鑲條
    for key, hl_pts, sh_pts in (
            ('trim_top', [(990, 916), (1048, 892), (1150, 880), (1280, 884)], [(990, 938), (1052, 912), (1150, 900), (1280, 904)]),
            ('trim_side', [(1158, 906), (1162, 1280)], [(1180, 906), (1184, 1280)])):
        q = smooth(A[key], 1)
        put(mask_of(q), A['trim_base'], [
            (A['trim_dark'], soft(lambda d: d.line(sc(sh_pts), fill=200, width=9 * k), 4)),
            (A['trim_light'], soft(lambda d: d.line(sc(hl_pts), fill=220, width=6 * k), 3)),
        ])
        stroke(q)
    # 藍色護頸邊
    rim = smooth(A['rim'], 3)
    rm = mask_of(rim)
    put(rm, A['rim_base'], [
        (A['rim_dark'], soft(lambda d: d.line(sc([(985, 830), (952, 1000), (940, 1100), (948, 1280)]),
                                              fill=210, width=30 * k), 9)),
        (A['rim_dark'], soft(lambda d: d.polygon(sc([(880, 1150), (960, 1150), (960, 1280), (880, 1280)]),
                                                 fill=150), 40)),
        (A['rim_light'], soft(lambda d: d.line(sc([(912, 830), (908, 1000), (914, 1100), (924, 1280)]),
                                               fill=200, width=20 * k), 9)),
        (A['rim_cap'], soft(lambda d: d.ellipse((902 * k, 800 * k, 972 * k, 836 * k), fill=230), 8)),
        (A['rim_cap'], bevel(rm, 70)),
    ])
    stroke(rim)
    alpha = ImageChops.lighter(pm, rm).filter(ImageFilter.MaxFilter(2 * (ow // 2) + 1))
    # 筆觸紋理：甲片與護頸邊
    t = tex.resize((n, n), Image.BICUBIC)
    strength = ImageChops.lighter(pm.point(lambda v: int(v * 0.9)), rm.point(lambda v: int(v * 0.6)))
    img = apply_texture(state['img'], t, strength)
    # 護甲投在頸部的陰影（護甲左側）
    shadow = soft(lambda d: d.line(sc([(884, 800), (878, 1000), (890, 1280)]), fill=170, width=46 * k), 20)
    return (img.resize((SIZE, SIZE), Image.LANCZOS), alpha.resize((SIZE, SIZE), Image.LANCZOS),
            shadow.resize((SIZE, SIZE), Image.LANCZOS))


def build_032(sol, tex):
    inv = sol_inv_factory()
    base = mesh_transform(sol, inv, step=4)
    y0 = pchip([k[0] for k in SOL_COLLAR], [k[1] for k in SOL_COLLAR])
    # 往下延伸的頸部：橫向勻開，去掉直條紋（喉部輪廓線左側不動）。
    sm = base.resize((SIZE // 8, SIZE), Image.BOX).resize((SIZE, SIZE), Image.BICUBIC)
    deep = Image.new('L', (SIZE, SIZE), 0)
    d = ImageDraw.Draw(deep)
    for x in range(600, SIZE):
        top = y0(float(x))
        for i in range(12):
            ya = top + i * 6
            d.line([(x, ya), (x, ya + 6)], fill=int(255 * smoothstep(0, 11, i)))
        d.line([(x, top + 72), (x, SIZE)], fill=255)
    edge = Image.new('L', (SIZE, SIZE), 0)
    ImageDraw.Draw(edge).rectangle((620, 0, SIZE, SIZE), fill=255)
    deep = ImageChops.multiply(deep, edge.filter(ImageFilter.GaussianBlur(10)))
    base = Image.composite(sm, base, deep)
    armor, alpha, shadow = paint_armor(tex)
    base = Image.composite(Image.new('RGB', (SIZE, SIZE), ARMOR['neck_shadow']), base, shadow.point(lambda v: int(v * 0.55)))
    # 既有 HD 頭髮垂在護甲上緣之前：只取延伸線以上的真實髮絲。
    r, g, b = base.split()
    hair = ImageChops.lighter(ImageChops.subtract(b, r).point(lambda v: 255 if v > 14 else 0),
                              ImageChops.lighter(r, ImageChops.lighter(g, b)).point(lambda v: 255 if v < 45 else 0))
    lim = Image.new('L', (SIZE, SIZE), 0)
    d = ImageDraw.Draw(lim)
    for x in range(860, SIZE):
        d.line([(x, 0), (x, y0(float(x)) - SOL['band'] + 6)], fill=255)
    lim = lim.filter(ImageFilter.GaussianBlur(ARMOR['hair_over_fade'] / 3.0))
    hair = ImageChops.multiply(hair.filter(ImageFilter.GaussianBlur(1.2)), lim)
    alpha = ImageChops.multiply(alpha, ImageChops.invert(hair))
    out = Image.composite(armor, base, alpha)
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2))
    return out.convert('RGB'), dict(warp=dict(SOL), collar_line=SOL_COLLAR, armor=ARMOR)


# ====================== 說話者 41：悠妮轉職後（HD 基底變形） ======================

YUNI = dict(scale=1.45, src_mid=(629.0, 617.0), dst_mid=(445.0, 501.0), tilt_deg=3.0,
            yaw=18.0, far_scale=1.30, near_scale=1.55, smile=9.0)
YUNI_MOUTH_CORNERS = [(548.0, 850.0), (698.0, 853.0)]    # 來源座標
YUNI_LOBE = (952.0, 702.0)                               # 來源座標：畫面右側耳垂


def yuni_inv_factory():
    s = YUNI['scale']
    mx, my = YUNI['src_mid']
    dx, dy = YUNI['dst_mid']
    th = math.radians(YUNI['tilt_deg'])
    ct, st = math.cos(th), math.sin(th)
    fs, ns = YUNI['far_scale'], YUNI['near_scale']
    x_face_l = dx - (mx - 420.0) * fs           # 臉左緣
    x_hair_l = x_face_l - (420.0 - 215.0) * 0.75
    x_face_r = dx + (900.0 - mx) * ns
    # 遠側（畫面左）壓縮、近側放大：正面臉往 3/4 側面靠。
    inv_x = pchip([x_hair_l - 60.0, x_hair_l, x_face_l, dx, x_face_r, x_face_r + 489.0],
                  [100.0, 215.0, 420.0, mx, 900.0, 900.0 + 489.0 / s])
    nose_q = (dx - 8.0, dy + (765.0 - my) * s)

    def inv(tx, ty):
        rx, ry = tx - dx, ty - dy
        qx = dx + rx * ct - ry * st
        qy = dy + rx * st + ry * ct
        g = math.exp(-0.5 * (((qx - nose_q[0]) / 150.0) ** 2 + ((qy - nose_q[1]) / 190.0) ** 2))
        sx = inv_x(qx + YUNI['yaw'] * g)
        sy = my + (qy - dy) / s
        for cx, cy in YUNI_MOUTH_CORNERS:
            g2 = math.exp(-0.5 * (((sx - cx) / 30.0) ** 2 + ((sy - cy) / 26.0) ** 2))
            sy += YUNI['smile'] * g2
        return sx, sy
    return inv


def forward(inv, sp, s, guess):
    tx, ty = guess
    for _ in range(80):
        sx, sy = inv(tx, ty)
        tx += (sp[0] - sx) * s * 0.7
        ty += (sp[1] - sy) * s * 0.7
    return tx, ty


def draw_earring(img, top, length, tilt_deg):
    """DATO_041 的藍色長條耳墜：程式繪製，3 倍超取樣。"""
    k = 3
    layer = Image.new('RGBA', (SIZE * k, SIZE * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    th = math.radians(tilt_deg)
    ux, uy = math.sin(th), math.cos(th)
    px, py = uy, -ux

    def seg(off, width, color, a=0.0, b=1.0):
        x0 = (top[0] + ux * length * a + px * off) * k
        y0 = (top[1] + uy * length * a + py * off) * k
        x1 = (top[0] + ux * length * b + px * off) * k
        y1 = (top[1] + uy * length * b + py * off) * k
        d.line([(x0, y0), (x1, y1)], fill=color, width=int(round(width * k)))
        r = width * k / 2.0
        for cx, cy in ((x0, y0), (x1, y1)):
            d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=color)
    seg(0.0, 24.0, (14, 18, 62, 255))
    seg(0.0, 17.0, (44, 76, 170, 255), 0.01, 0.99)
    seg(3.6, 6.0, (28, 50, 136, 255), 0.03, 0.97)
    seg(-3.4, 4.6, (118, 150, 232, 255), 0.05, 0.80)
    seg(-3.4, 2.2, (196, 214, 250, 255), 0.08, 0.30)
    r = 9.0 * k
    cx, cy = top[0] * k, (top[1] - 6.0) * k
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(14, 18, 62, 255))
    r = 5.5 * k
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(150, 176, 240, 255))
    layer = layer.resize((SIZE, SIZE), Image.LANCZOS)
    out = img.convert('RGBA')
    out.alpha_composite(layer)
    return out.convert('RGB')


def build_041(yuni):
    inv = yuni_inv_factory()
    base = mesh_transform(yuni, inv, step=4)
    lobe = forward(inv, YUNI_LOBE, YUNI['scale'], (920.0, 640.0))
    out = draw_earring(base, (lobe[0], lobe[1] + 4.0), 178.0, -YUNI['tilt_deg'])
    out = out.filter(ImageFilter.UnsharpMask(radius=2.0, percent=30, threshold=2))
    return out, dict(warp=dict(YUNI), earlobe_target_px=[round(v, 1) for v in lobe])


# ====================== 比較圖與收據 ======================

def make_compare(rows):
    cell, pad, label = 400, 8, 18
    cols = 5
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
    what = sys.argv[1:] or ['all']
    todo = [n for n in (32, 41, 135, 68) if 'all' in what or str(n) in what]
    tex = brush_texture()
    sol = Image.open(PROTO + HD_SOL).convert('RGB')
    yuni = Image.open(PROTO + HD_YUNI).convert('RGB')
    assert sol.size == (SIZE, SIZE) and yuni.size == (SIZE, SIZE)
    dato = {n: Image.open(ORIG % n) for n in (32, 41, 135, 68)}
    recon = {n: reconstruct(dato[n], RECON_CFG[n]) for n in todo}
    results, infos = {}, {}

    def keep(name, im, info):
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (name, im.mode, im.size)
        path = os.path.join(OUT_DIR, name)
        im.save(path, optimize=True)
        results[name] = im
        infos[name] = info

    if 32 in todo:
        im, info = build_032(sol, tex)
        keep('speaker-032-master.png', im, dict(method='HD 基底變形', base=HD_SOL, **info))
        keep('speaker-032-master-alt.png', finish_recon(recon[32], tex, TEX_CFG[32]),
             dict(method='原版重建', source='DATO_032_m0.png', recon=recon[32]['info']))
    if 41 in todo:
        im, info = build_041(yuni)
        keep('speaker-041-master.png', im, dict(method='HD 基底變形', base=HD_YUNI, **info))
        keep('speaker-041-master-alt.png', finish_recon(recon[41], tex, TEX_CFG[41]),
             dict(method='原版重建', source='DATO_041_m0.png', recon=recon[41]['info']))
    for n in (135, 68):
        if n in todo:
            keep('speaker-%03d-master.png' % n, finish_recon(recon[n], tex, TEX_CFG[n]),
                 dict(method='原版重建', source='DATO_%03d_m0.png' % n, recon=recon[n]['info']))
    if 'all' not in what:
        for name in sorted(results):
            print(name, sha256_file(os.path.join(OUT_DIR, name)))
        return

    rows = []
    for n, base_name, base_im in ((32, 'HD base party-000 (speaker 0)', sol), (41, 'HD base yuni (speaker 9)', yuni),
                                  (135, None, None), (68, None, None)):
        main_im = results['speaker-%03d-master.png' % n]
        alt = results.get('speaker-%03d-master-alt.png' % n)
        rows.append([
            ('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato[n], 'nearest'),
            (base_name, base_im, 'hd') if base_im is not None else None,
            ('pilot master (%s)' % ('HD base warp' if base_im is not None else 'rebuilt from DATO'), main_im, 'hd'),
            ('alt (rebuilt from DATO)', alt, 'hd') if alt is not None else None,
            ('pilot at 80x80, x5 nearest', main_im, 'small'),
        ])
    cmp_path = os.path.join(OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    receipt = dict(
        schema='fd2-hd-portrait-pilot-receipt-v1',
        date='2026-12-10',
        subject='說話者 32、41、135、68 的 HD 對白頭像試作母稿（#320 試作批）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build.py', image='fd2-assets-local:20261209', python=sys.version.split()[0],
                  pillow=Image.__version__, deterministic=True, network='none'),
        methods={
            'HD 基底變形': '既有 HD 母稿以反向網格（Image.MESH、雙三次）重新構圖。32：放大定位後，衣領以上方頸部與底色'
                       '往下延伸取代，右下護甲依 DATO_032 的配置以多邊形、漸層與描邊程式重畫。41：放大、頭部傾斜、遠側壓縮與鼻部位移，'
                       '嘴角上提，程式繪製耳墜。',
            '原版重建': '80x80 調色盤圖依調色盤色階分成填色類別與墨線類別；各類別在 160x160 格上追蹤輪廓、'
                    '沿輪廓做高斯平滑後細分成多邊形填色；類別內顏色以色距核加高斯模糊做漸層；墨線以鄰域最大值'
                    '正規化後變細疊上，墨線旁填色略壓暗；筆觸紋理取自 captain116 母稿面甲平面的高通亮度；'
                    '底色換成既有 HD 母稿的藍。',
        },
        inputs=[entry(ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in (32, 41, 135, 68)]
        + [entry(PROTO + f, host_proto + f) for f in (HD_SOL, HD_YUNI, HD_CAPTAIN)],
        outputs=[entry(os.path.join(OUT_DIR, name), name) for name in sorted(results)]
        + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build.py')],
        details=infos,
        status='試作候選，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT_DIR, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True, default=lambda o: sorted(o) if isinstance(o, (set, frozenset)) else str(o))
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

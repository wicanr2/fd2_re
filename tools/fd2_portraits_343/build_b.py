#!/usr/bin/env python3
"""HD 對白頭像 B 批（#343）：說話者 79、80、90、91、92、93、94、98、99、100、101 的母稿候選。

本批是兜帽、蒙面與暗色臉：多數頭像的臉是一整片純黑，只露出發光的眼睛。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                               原版 80x80 頭像（調色盤圖）
  /proto/captain116-portrait-style-a-v1-master.png    筆觸紋理來源（pilot_build.brush_texture）
  /tool/pilot_build.py                                #320 試作批函式庫（reconstruct、finish_recon）
  /tool/build_n3.py                                   #320 N3 批的補畫工具 Paint（多邊形、變寬筆畫，3 倍超取樣）
輸出（/out）：
  speaker-NNN-master.png（1254x1254、RGB）、compare.png、receipt.json

做法：11 張全部是「原版重建（dato_rebuild）」。
  同圖判定：每張都與 /orig 的全部 DATO 逐格比調色盤索引與調色盤，沒有任何一張與別號完全相同，
  所以沒有可沿用的既有 HD 母稿。93 與 94 外形相同但索引不同（換色階），各自重建，共用幾何參數。
  重建：pilot_build.reconstruct() 逐張調類別與墨線。純黑（索引 254）一律當墨線類別，
  大片陰影維持 (0,0,0)，不加筆觸紋理。
  眼睛：原版的發光眼縫只有一到三列像素，直接放大會成一顆顆色點。先把眼睛像素改回底下的黑（或面罩網底），
  重建後依原版像素的位置、斜率與面積補畫成一道透鏡形的光：外圈柔光，再照原版各階亮度沿眼縫的範圍由暗到亮疊上，
  顏色取自原版調色盤。光只落在黑與網底上，不溢到底色或衣物。
  面罩網（92、93、94）：原版以抖色表現網紗。網底改成單一色塊，最後在網底與眼睛上疊與原版同相位的斜向交叉網線。
  93、94 的眼睛畫在網底上；92 的眼睛在眼帶中央的黑縫裡。
  80 的金色細紋是一格寬的斜線，當第二墨線（八連通）重建，斜向階梯的轉角做橋接，不會斷成串珠。
  輪廓外側的抗鋸齒格（底色到黑之間的暗藍）併入底色；與底色同索引的頭髮、皮膚小塊（99、101）留在原類別。
  底色換成既有 HD 母稿的藍。

全部是 Pillow 加純 Python，無亂數，同輸入重跑位元組相同。

用法：build_b.py              全部重建，寫 11 張母稿、compare.png 與 receipt.json
      build_b.py 90 p93       檢視模式（不寫母稿）：N 重建並存快取，pN 用快取只重跑補畫；
                              輸出 /out/work/prev_NNN.png（左原版、右新圖）與 full_NNN.png
"""
import glob
import json
import math
import os
import sys

sys.path.insert(0, '/tool')
import pilot_build as pb
import build_n3 as n3
from PIL import Image, ImageChops, ImageDraw

SPEAKERS = (79, 80, 90, 91, 92, 93, 94, 98, 99, 100, 101)
BIG = pb.BIG
U = BIG / 80.0          # 原版 1 像素在重建畫布上的寬度
HD_BG = pb.HD_BG
BG = pb.BG
VISOR = 251             # 空索引：面罩網底
KEEP74 = 250            # 空索引：與底色同索引（74）、但屬於頭髮或皮膚的格
BLACK = 254
AO_BLUE = (6, 12, 30)   # 藍色系頭像的墨線旁陰影色（函式庫預設偏紅褐）


# ====================== 小工具 ======================

def grid(im):
    px = im.load()
    return [[px[x, y] for x in range(80)] for y in range(80)]


def rng(a, b):
    return list(range(a, b + 1))


def cls(**groups):
    out = {}
    for name, ids in groups.items():
        for k in ids:
            assert k not in out, (name, k)
            out[k] = name
    return out


def pick(g, box, ids):
    """框內（x0,y0 含、x1,y1 不含）索引屬於 ids 的格。"""
    x0, y0, x1, y1 = box
    out = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if g[y][x] in ids]
    assert out, ('框內沒有指定索引', box, sorted(ids))
    return out


def closing(cells, box):
    """3x3 閉運算：把抖色網點之間的單格黑縫補起來，外緣不變。"""
    x0, y0, x1, y1 = box
    s = set(cells)
    nb = [(dx, dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)]
    d = {(x + dx, y + dy) for x, y in s for dx, dy in nb}
    e = {q for q in d if all((q[0] + dx, q[1] + dy) in d for dx, dy in nb)}
    return sorted(q for q in (e | s) if x0 <= q[0] < x1 and y0 <= q[1] < y1)


def edge_aa(g, ids, bg_index=74):
    """輪廓外側的抗鋸齒格：自底色出發、沿 ids 相連的格。回傳座標集合。"""
    seen = pb.border_bg(g, bg_index)
    stack = [(x, y) for y in range(80) for x in range(80) if seen[y][x]]
    got = set()
    while stack:
        x, y = stack.pop()
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            q = (x + dx, y + dy)
            if 0 <= q[0] < 80 and 0 <= q[1] < 80 and q not in got and g[q[1]][q[0]] in ids:
                got.add(q)
                stack.append(q)
    return got


def components(g, ids):
    """索引屬於 ids 的格，分成四連通的塊。"""
    seen = set()
    out = []
    for y in range(80):
        for x in range(80):
            if g[y][x] in ids and (x, y) not in seen:
                comp, stack = [], [(x, y)]
                seen.add((x, y))
                while stack:
                    a, b = stack.pop()
                    comp.append((a, b))
                    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                        q = (a + dx, b + dy)
                        if 0 <= q[0] < 80 and 0 <= q[1] < 80 and q not in seen and g[q[1]][q[0]] in ids:
                            seen.add(q)
                            stack.append(q)
                out.append(comp)
    return out


def specks(g, ids, max_size):
    """ids 的小塊（不超過 max_size 格）：放大後會變成孤立的圓點。回傳座標串列。"""
    return sorted(q for comp in components(g, ids) if len(comp) <= max_size for q in comp)


def small_bg(g, bg_index=74, min_size=20):
    """碰到畫面邊界、但不到 min_size 格的底色索引小塊：是與底色同色的頭髮或皮膚，不是底色。回傳座標串列。"""
    return sorted(q for comp in components(g, {bg_index})
                  if len(comp) < min_size and any(a in (0, 79) or b in (0, 79) for a, b in comp) for q in comp)


def lighten(c, k):
    return tuple(int(round(v + (255 - v) * k)) for v in c)


# ====================== 斜向細線的轉角橋接 ======================
# 做法同 #320 build_n2.nearest2_bridged：一格寬的斜向細線（80 的金紋）兩側若各有一條黑線，兩條黑線在每個階梯的
# 轉角也以對角相接；墨線採八連通，黑線就會橫切細線，細線斷成一段段。這裡在 reconstruct 的 2 倍格上，
# 把轉角的兩個半格改判給細線，黑線仍沿各自一側連續。

BRIDGE = dict(mask=None, count=0)
_nearest2 = pb.nearest2


def nearest2_bridged(g):
    g2 = _nearest2(g)
    m = BRIDGE['mask']
    if m is None:
        return g2
    h, w = len(g2), len(g2[0])
    changes = []
    for y in range(1, h - 1, 2):
        for x in range(1, w - 1, 2):
            a, b, c, d = g2[y][x], g2[y][x + 1], g2[y + 1][x], g2[y + 1][x + 1]
            ma, mb = m[y // 2][x // 2], m[y // 2][(x + 1) // 2]
            mc, md = m[(y + 1) // 2][x // 2], m[(y + 1) // 2][(x + 1) // 2]
            if a == d and ma and md and not mb and not mc and b != a and c != a:
                changes += [(x + 1, y, a), (x, y + 1, a)]
            elif b == c and mb and mc and not ma and not md and a != b and d != b:
                changes += [(x, y, b), (x + 1, y + 1, b)]
    for x, y, v in changes:
        g2[y][x] = v
    BRIDGE['count'] = len(changes) // 2
    return g2


pb.nearest2 = nearest2_bridged


# ====================== 發光的眼睛 ======================

LENS_U = (0.0, 0.2, 0.5, 0.8, 1.0)
LENS_W = (0.10, 0.74, 1.0, 0.74, 0.10)


def eye_geometry(cells, g, pal, fill=1.0, thick=None):
    """由原版眼睛像素求一道眼縫：最小平方直線、長度、厚度，以及每一階亮度沿眼縫的範圍。座標以原版像素計。

    levels：由暗到亮，每階是 (顏色, 起點, 終點)；起訖是「亮度不低於這一階的像素」在眼縫上的範圍（0..1）。
    原版的眼縫中央亮、兩端暗，照這個範圍一層層疊上去就是同樣的漸層。
    """
    n = len(cells)
    xs = [x + 0.5 for x, _ in cells]
    ys = [y + 0.5 for _, y in cells]
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    slope = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    x0, x1 = min(xs) - 0.5, max(xs) + 0.5
    p0 = (x0, my + slope * (x0 - mx))
    p1 = (x1, my + slope * (x1 - mx))
    length = math.hypot(p1[0] - p0[0], p1[1] - p0[1])
    cols = {g[y][x]: tuple(pal[g[y][x] * 3:g[y][x] * 3 + 3]) for x, y in cells}
    order = sorted(cols, key=lambda k: (pb.lum(cols[k]), k))
    levels = []
    last = max(1, len(order) - 1)
    for i, k in enumerate(order):
        keep = set(order[i:])
        ex = [x for x, y in cells if g[y][x] in keep]
        ua, ub = (min(ex) - x0) / (x1 - x0), (max(ex) + 1 - x0) / (x1 - x0)
        # 被兜帽遮住一半的眼睛，最亮的那一階可能只剩一格；給每一階一個最短長度，免得亮芯變成圓點。
        need = 1.0 - 0.6 * i / last
        if ub - ua < need:
            uc = min(1.0 - need / 2.0, max(need / 2.0, (ua + ub) / 2.0))
            ua, ub = uc - need / 2.0, uc + need / 2.0
        levels.append((cols[k], ua, ub))
    return dict(p0=p0, p1=p1, length=length, thick=thick or 1.25 * n * fill / length, pixels=n,
                levels=levels, level_indexes=order)


def paint_eye(P, e, style):
    """透鏡形的光：外圈柔光，再由暗到亮一層層疊上，最後是最亮的一小段。"""
    (ax, ay), (bx, by) = e['p0'], e['p1']
    t = e['thick']
    levels = e['levels']

    def lens(ua, ub, wf, color, a, blur):
        pts = [(ax + (bx - ax) * (ua + (ub - ua) * u), ay + (by - ay) * (ua + (ub - ua) * u)) for u in LENS_U]
        P.stroke(pts, [t * wf * w for w in LENS_W], color, a, blur)

    mid = levels[len(levels) // 2][0]
    lens(-0.03, 1.03, style.get('halo_w', 2.3), mid, style.get('halo_a', 0.36), style.get('halo_blur', 0.65))
    last = len(levels) - 1
    narrow = style.get('narrow', 0.34)
    for i, (color, ua, ub) in enumerate(levels):
        lens(ua, ub, 1.0 - narrow * i / max(1, last), color, 1.0, 0.11)
    color, ua, ub = levels[-1]
    uc, half = (ua + ub) / 2.0, (ub - ua) * style.get('hot_len', 0.3)
    lens(uc - half, uc + half, style.get('hot_w', 0.26), lighten(color, style.get('hot', 0.4)),
         style.get('hot_a', 0.85), 0.09)


# ====================== 面罩網 ======================

def mesh_overlay(img, mask, m):
    """斜向交叉網線：X+Y = period*c + sum_phase 與 X-Y = period*c + diff_phase（原版像素座標），2 倍超取樣。"""
    box = mask.getbbox()
    if box is None:
        return img
    x0, y0, x1, y1 = box
    k = 2
    w, h = x1 - x0, y1 - y0
    pat = Image.new('L', (w * k, h * k), 0)
    d = ImageDraw.Draw(pat)
    per = m['period'] * U
    lw = max(1, int(round(m['width'] * U * k)))
    c0 = int(math.floor((x0 + y0) / per)) - 2
    c1 = int(math.ceil((x1 + y1) / per)) + 2
    for c in range(c0, c1 + 1):
        s = c * per + m['sum_phase'] * U        # X + Y = s
        d.line([((s - y0 - x0) * k, 0), ((s - y1 - x0) * k, h * k)], fill=255, width=lw)
    c0 = int(math.floor((x0 - y1) / per)) - 2
    c1 = int(math.ceil((x1 - y0) / per)) + 2
    for c in range(c0, c1 + 1):
        s = c * per + m['diff_phase'] * U       # X - Y = s
        d.line([((s + y0 - x0) * k, 0), ((s + y1 - x0) * k, h * k)], fill=255, width=lw)
    pat = pat.reduce(k)
    a = m['alpha']
    pat = ImageChops.multiply(pat, mask.crop(box)).point(lambda v: int(v * a + 0.5))
    reg = img.crop(box)
    reg = Image.composite(Image.new('RGB', reg.size, tuple(m['color'])), reg, pat)
    out = img.copy()
    out.paste(reg, box)
    return out


# ====================== 各說話者的設定 ======================
# 每個 spec 回傳 (reconstruct 設定, 筆觸紋理設定, 補畫資料)。
# 補畫資料：eyes = [(框, 索引集合, eye_geometry 參數)]；mesh = 面罩網參數；style = paint_eye 參數。

def erase_eyes(g, eyes, under):
    fix = {}
    for box, ids, _ in eyes:
        for q in pick(g, box, ids):
            fix[q] = under
    return fix


def spec_079(im, g):
    """蒙面綠髮：白頭帶與其陰影併成一類，髮色併成一類，髮間的暗褐當填色。沒有露出眼睛，不補畫。"""
    band = rng(240, 243) + rng(104, 111)
    fix = {q: BLACK for q in specks(g, set(band), 2) + specks(g, set(rng(140, 143)), 1)}
    n_specks = len(fix)
    fix[(50, 6)] = 140      # 一格寬的斜向髮絲在這裡只以對角相接，補一格接成連續的一束
    cfg = dict(bg_color=HD_BG, ink={BLACK}, pixel_fix=fix,
               classes=cls(band=band, hair=rng(140, 143), shade=[244, 245], leather=rng(115, 119)))
    return cfg, dict(teal=0.5, band=0.3, hair=0.3, shade=0.2, leather=0.3), dict(speck_pixels=n_specks)


def spec_080(im, g):
    """藍盔金紋：金色細紋當第二墨線，斜向階梯的轉角做橋接；輪廓外的抗鋸齒格（75..77 全部都是）併入底色；
    紅色（含同色的 63）併成一類。"""
    fix = {q: BG for q in edge_aa(g, {75, 76, 77})}
    assert len(fix) == sum(row.count(k) for row in g for k in (75, 76, 77))
    # 金紋不變細、黑線只略變細：「黑、金、黑」三條並排的地方，線變細會露出底下的填色。
    gold = set(rng(80, 87) + [198, 199])
    cfg = dict(bg_color=HD_BG, ink={BLACK}, ink2=gold, ink_t=0.62, ink2_t=0.5,
               classes=cls(red=rng(32, 39) + [63]), pixel_fix=fix, ao_color=AO_BLUE,
               detail=[(18, 31, 30, 39), (50, 38, 66, 52)], detail_t=0.6)
    return cfg, dict(teal=0.5, red=0.35, cyan=0.4), dict(edge_aa_pixels=len(fix), bridge=gold)


EYES_090 = [((14, 25, 36, 30), {64, 67, 137, 140, 142}, {}), ((38, 26, 58, 31), {64, 67, 137, 140, 142}, {})]


def spec_090(im, g):
    """紅兜帽：兜帽與鼻頰的亮面同屬一條紅褐色階，併成一類；黃綠眼補畫。"""
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=cls(hood=rng(56, 63) + [39]),
               pixel_fix=erase_eyes(g, EYES_090, BLACK))
    return cfg, dict(hood=0.5), dict(eyes=EYES_090)


EYES_091 = [((14, 25, 34, 30), {32, 35, 37, 38, 39}, {}), ((38, 27, 52, 31), {32, 35, 37, 38, 39}, {})]


def spec_091(im, g):
    """藍兜帽：紅眼補畫；鼻頰外緣的 39 併入膚色類別。"""
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=cls(skin=rng(56, 62) + [39]), ao_color=AO_BLUE,
               pixel_fix=erase_eyes(g, EYES_091, BLACK))
    return cfg, dict(teal=0.5), dict(eyes=EYES_091)


EYES_092 = [((20, 32, 37, 35), {64, 67, 137, 140, 142}, dict(fill=2.0)),
            ((43, 33, 60, 36), {64, 67, 137, 140, 142}, dict(fill=2.0))]
VISOR_BOX_092 = (10, 27, 64, 40)


def spec_092(im, g):
    """藍兜帽紅面具：眼帶的網紗（245 與黑的棋盤抖色）改成單一網底；黃綠眼畫在眼帶中央的黑縫上，再疊網線。"""
    fix = erase_eyes(g, EYES_092, BLACK)
    visor = closing(pick(g, VISOR_BOX_092, {245}), VISOR_BOX_092)
    for q in visor:
        if q not in fix:
            fix[q] = VISOR
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes={**cls(mask=rng(59, 63) + [38, 39]), VISOR: 'visor'},
               recolor={VISOR: (26, 22, 13)}, pixel_fix=fix, ao=0.16,
               detail=[(8, 58, 72, 80)], sigma_d=5.0, detail_t=0.84)      # 面具下緣的三角紋：框內用窄模糊
    mesh = dict(period=2.0, sum_phase=1.0, diff_phase=0.0, width=0.36, color=(0, 0, 0), alpha=0.9)
    return cfg, dict(teal=0.5, mask=0.5), dict(eyes=EYES_092, mesh=mesh, visor_pixels=len(visor),
                                               style=dict(halo_w=1.7, halo_a=0.3, halo_blur=0.45))


# 93、94：外形相同、色階不同。眼睛與面罩的幾何共用，顏色各自取自原版。
EYE_BOXES_093 = [((11, 36, 25, 43), dict(fill=1.3, thick=3.0)), ((27, 37, 47, 43), dict(fill=1.3, thick=3.2))]
VISOR_BOX_093 = (11, 33, 50, 49)
MESH_093 = dict(period=2.0, sum_phase=0.0, diff_phase=1.0, width=0.3, alpha=0.9)


def spec_visor_helm(g, eye_ids, base, base_color, classes, tex, ao_color=None):
    eyes = [(box, eye_ids, kw) for box, kw in EYE_BOXES_093]
    visor = closing(pick(g, VISOR_BOX_093, {base} | eye_ids), VISOR_BOX_093)
    fix = {q: VISOR for q in visor}
    classes = dict(classes)
    classes[VISOR] = 'visor'
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=classes, recolor={VISOR: base_color}, pixel_fix=fix)
    if ao_color:
        cfg['ao_color'] = ao_color
    mesh = dict(MESH_093, color=(0, 0, 0))
    return cfg, tex, dict(eyes=eyes, mesh=mesh, visor_pixels=len(visor),
                          style=dict(halo_w=1.8, halo_a=0.5, halo_blur=0.9, hot=0.25, hot_a=0.7, hot_w=0.2))


def spec_093(im, g):
    """灰白頭巾、金框紅面罩：網底取 63 的暗紅；紅眼畫在網底上，再疊網線。"""
    return spec_visor_helm(g, {33, 34, 35, 37, 38, 39}, 63, (50, 0, 0),
                           cls(red=rng(58, 63), graygreen=[244]),
                           dict(graygreen=0.5, red=0.4, gold=0.3))


def spec_094(im, g):
    """93 的藍色版：藍頭巾、青灰框、藍面罩與藍眼。面罩裡與底色同索引的 74 是眼睛的亮色，不是底色。"""
    return spec_visor_helm(g, {73, 74, 75, 77, 78, 79}, 95, (0, 21, 50),
                           cls(graygreen=[244, 245]),
                           dict(teal=0.5, graygreen=0.4, cyan=0.3), AO_BLUE)


EYES_098 = [((18, 23, 36, 25), {32, 34, 36, 38, 39}, {}), ((38, 23, 58, 25), {32, 34, 36, 38, 39}, {})]


def spec_098(im, g):
    """暗色頭巾：頭巾的三個暗色併成一類；輪廓外的抗鋸齒格併入底色，最暗的 79 併入黑；紅眼補畫。"""
    fix = {q: BG for q in edge_aa(g, {75, 76})}
    n_aa = len(fix)
    for y in range(80):
        for x in range(80):
            if g[y][x] == 79:
                fix[(x, y)] = BLACK
    fix.update(erase_eyes(g, EYES_098, BLACK))
    # 頭巾的紋樣只有一兩格寬：設細節框，框內類別的漸層用窄模糊，紋樣才看得出來。
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=cls(band=[111, 244, 245], skin=rng(56, 63) + [39]),
               ao_color=AO_BLUE, pixel_fix=fix, detail=[(8, 2, 80, 22)], sigma_d=4.0, detail_t=0.84)
    return cfg, dict(teal=0.5, band=0.45), dict(eyes=EYES_098, edge_aa_pixels=n_aa)


EYES_099 = [((19, 35, 36, 37), {98, 101, 103, 185, 188, 191}, {})]


def spec_099(im, g):
    """藍髮頭帶：頭帶的褐色併成一類；髮色的零星過渡色併入藍；畫面下緣與底色同索引的髮絲留在頭髮；白眼補畫。"""
    fix = erase_eyes(g, EYES_099, BLACK)
    keep = small_bg(g)
    fix.update({q: KEEP74 for q in keep})
    fix.update({q: BLACK for q in specks(g, set(rng(72, 79)), 1)})      # 黑裡孤立的單格藍點
    fix[(15, 21)] = 119     # 頭帶尾端的一格只以對角相接，補一格接上
    cfg = dict(bg_color=HD_BG, ink={BLACK},
               classes=cls(band=rng(115, 119), blue=[224, 225, KEEP74], graygreen=[244, 245]),
               recolor={KEEP74: tuple(im.getpalette()[74 * 3:74 * 3 + 3])}, ao_color=AO_BLUE, pixel_fix=fix)
    return cfg, dict(blue=0.3, band=0.4, graygreen=0.4), dict(eyes=EYES_099, kept_index74_pixels=len(keep),
                                                              style=dict(hot=0.6, halo_a=0.25))


EYE_BOXES_100 = [((23, 17, 34, 19), {}), ((38, 16, 58, 19), {})]


def spec_100(im, g):
    """黑臉紅眼、右側露出膚色：紅眼補畫。"""
    eyes = [(box, {32, 35, 37, 39}, kw) for box, kw in EYE_BOXES_100]
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=cls(skin=rng(45, 47) + rng(56, 63) + [39]),
               pixel_fix=erase_eyes(g, eyes, BLACK))
    return cfg, dict(teal=0.5), dict(eyes=eyes)


def spec_101(im, g):
    """100 的藍膚黃眼版（外形略有出入，不是單純換色）：皮膚用到與底色相同的索引 74，
    畫面右緣的兩格留在皮膚；黃眼補畫。"""
    eyes = [(box, {64, 67, 70, 141}, kw) for box, kw in EYE_BOXES_100]
    fix = erase_eyes(g, eyes, BLACK)
    keep = small_bg(g)
    fix.update({q: KEEP74 for q in keep})
    cfg = dict(bg_color=HD_BG, ink={BLACK}, classes=cls(blue=[KEEP74]),
               recolor={KEEP74: tuple(im.getpalette()[74 * 3:74 * 3 + 3])}, ao_color=AO_BLUE, pixel_fix=fix)
    return cfg, dict(teal=0.5, blue=0.25), dict(eyes=eyes, kept_index74_pixels=len(keep))


SPEC = {79: spec_079, 80: spec_080, 90: spec_090, 91: spec_091, 92: spec_092, 93: spec_093, 94: spec_094,
        98: spec_098, 99: spec_099, 100: spec_100, 101: spec_101}

SUMMARY = {
    79: '原版重建。白頭帶與陰影、綠髮各併成一類；沒有露出眼睛，未補畫。',
    80: '原版重建。金色細紋當第二墨線，斜向階梯的轉角橋接；輪廓外的抗鋸齒格併入底色。未補畫。',
    90: '原版重建加補畫。紅兜帽一類；兩道黃綠眼縫補畫。',
    91: '原版重建加補畫。兩道紅眼縫補畫。',
    92: '原版重建加補畫。眼帶網紗改成單一網底加交叉網線；兩道黃綠眼縫補畫在眼帶中央的黑縫裡。',
    93: '原版重建加補畫。面罩網紗改成單一網底加交叉網線；兩道紅眼畫在網底上。',
    94: '原版重建加補畫。與 93 同外形、不同色階，各自重建；面罩與眼睛的幾何參數共用。',
    98: '原版重建加補畫。暗色頭巾一類，紋樣設細節框；輪廓外的抗鋸齒格併入底色；兩道紅眼縫補畫。',
    99: '原版重建加補畫。頭帶一類；畫面下緣與底色同索引的髮絲留在頭髮；一道白眼縫補畫。',
    100: '原版重建加補畫。兩道紅眼縫補畫。',
    101: '原版重建加補畫。與 100 外形相近、索引不同且鼻部外形有出入，各自重建；兩道黃眼縫補畫。',
}


# ====================== 建置 ======================

def build_one(n, tex, cached=False, finish=True):
    im = Image.open(pb.ORIG % n)
    assert im.mode == 'P' and im.size == (80, 80)
    g = grid(im)
    pal = im.getpalette()
    cfg, tex_cfg, extra = SPEC[n](im, g)
    bridged = None
    if cached:
        r = n3.load_cache(n)
    else:
        if extra.get('bridge'):
            fix = cfg.get('pixel_fix', {})
            BRIDGE['mask'] = [[fix.get((x, y), g[y][x]) in extra['bridge'] for x in range(80)] for y in range(80)]
        r = pb.reconstruct(im, cfg)
        if extra.get('bridge'):
            bridged = BRIDGE['count']
        BRIDGE['mask'] = None
        BRIDGE['count'] = 0
        if not finish:
            n3.save_cache(n, r)
    P = n3.Paint(r['image'].copy())
    style = extra.get('style', {})
    eyes = []
    for box, ids, kw in extra.get('eyes', ()):
        e = eye_geometry(pick(g, box, ids), g, pal, **kw)
        paint_eye(P, e, style)
        eyes.append(dict(box=list(box), **e))
    # 眼睛的光只落在黑與面罩網底上，不溢到底色或衣物。
    clip = r['ink']['ink']
    if 'visor' in r['masks']:
        clip = ImageChops.lighter(clip, r['masks']['visor'])
    img = Image.composite(P.img, r['image'], clip)
    cover = ImageChops.multiply(P.cover, clip)
    if extra.get('mesh'):
        # 網線蓋在網底與眼睛上（原版的眼睛也是隔著網紗的抖色）。
        mask = ImageChops.lighter(r['masks']['visor'], cover)
        img = mesh_overlay(img, mask, extra['mesh'])
    r['image'] = img
    r['ink'] = dict(r['ink'])
    r['ink']['zz_paint'] = cover
    if not finish:
        return im, img, {}
    out = pb.finish_recon(r, tex, tex_cfg)
    assert out.mode == 'RGB' and out.size == (pb.SIZE, pb.SIZE)
    info = dict(method='原版重建加補畫' if eyes else '原版重建', source='DATO_%03d_m0.png' % n, recon=r['info'],
                texture=tex_cfg, eyes=eyes, summary=SUMMARY[n],
                **{k: v for k, v in extra.items() if k not in ('eyes', 'bridge')})
    if bridged is not None:
        info['bridged_corners'] = bridged
    return im, out, info


def preview(args):
    os.makedirs(os.path.join(pb.OUT_DIR, 'work'), exist_ok=True)
    for a in args:
        cached = a.startswith('p')
        n = int(a.lstrip('p'))
        dato, out, _ = build_one(n, None, cached=cached, finish=False)
        sheet = Image.new('RGB', (1600, 800))
        sheet.paste(dato.convert('RGB').resize((800, 800), Image.NEAREST), (0, 0))
        sheet.paste(out.resize((800, 800), Image.LANCZOS), (800, 0))
        sheet.save(os.path.join(pb.OUT_DIR, 'work', 'prev_%03d.png' % n))
        out.save(os.path.join(pb.OUT_DIR, 'work', 'full_%03d.png' % n))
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
                 ('B master (rebuilt from DATO)', out.resize((cell, cell), Image.LANCZOS)),
                 ('master at 80x80, x5 nearest', out.resize((80, 80), Image.LANCZOS).resize((cell, cell), Image.NEAREST))]
        for i, (name, tile) in enumerate(tiles):
            x = pad + i * (cell + pad)
            d.text((x, y + 3), name, fill=(230, 230, 230))
            sheet.paste(tile, (x, y + label))
    return sheet


def identity_check():
    """本批每張與 /orig 全部 DATO 逐格比調色盤索引，再比用到的調色盤項。回傳 {編號: 完全相同的別號}。"""
    every = {}
    for f in sorted(glob.glob('/orig/DATO_*_m0.png')):
        im = Image.open(f)
        if im.mode == 'P' and im.size == (80, 80):
            every[int(os.path.basename(f)[5:8])] = (im.tobytes(), im.getpalette()[:768])
    same = {}
    for n in SPEAKERS:
        idx, pal = every[n]
        used = sorted(set(idx))
        same[n] = [m for m in sorted(every) if m != n and every[m][0] == idx
                   and all(every[m][1][k * 3:k * 3 + 3] == pal[k * 3:k * 3 + 3] for k in used)]
    pair = {}
    for a, b in ((93, 94), (100, 101)):
        pair['%d-%d' % (a, b)] = dict(
            differing_index_pixels=sum(1 for p, q in zip(every[a][0], every[b][0]) if p != q),
            palette_identical=every[a][1] == every[b][1])
    return len(every), same, pair


def main():
    args = sys.argv[1:]
    if args:
        preview(args)
        return
    total, same, pair = identity_check()
    assert all(not v for v in same.values()), same
    tex = pb.brush_texture()
    rows, infos = [], {}
    for n in SPEAKERS:
        dato, out, info = build_one(n, tex)
        name = 'speaker-%03d-master.png' % n
        out.save(os.path.join(pb.OUT_DIR, name), optimize=True)
        rows.append((n, dato, out))
        infos[name] = info
        print(n, 'done', flush=True)

    cmp_path = os.path.join(pb.OUT_DIR, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    def entry(container_path, host_path):
        return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))
    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    speakers = []
    for n in SPEAKERS:
        name = 'speaker-%03d-master.png' % n
        speakers.append(dict(speaker=n, batch='b', file=name, method='dato_rebuild', hd_base=None, same_dato_as=None,
                             sha256=pb.sha256_file(os.path.join(pb.OUT_DIR, name))))
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        batch='b',
        subject='說話者 79、80、90、91、92、93、94、98、99、100、101 的 HD 對白頭像母稿候選（#343 B 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/343',
        generative_model=None,
        tool=dict(program='build_b.py', library='pilot_build.py', paint_library='build_n3.py', library_mount='/tool',
                  image='fd2-assets-local:20261209', python=sys.version.split()[0], pillow=Image.__version__,
                  deterministic=True, network='none'),
        methods={
            'dato_rebuild': 'pilot_build.reconstruct()：80x80 調色盤圖分成填色類別與墨線類別，輪廓追蹤、平滑後填色，'
                            '類別內以色距核加高斯模糊做漸層，墨線變細後疊上；純黑一律是墨線類別，大片陰影維持純黑。'
                            '發光的眼縫先改回底下的黑或網底，再依原版像素的最小平方直線、長度與面積補畫成透鏡形的光'
                            '（build_n3.Paint，3 倍超取樣），顏色取自原版調色盤。面罩網紗改成單一網底，疊上與原版同相位的交叉網線。'
                            'pilot_build.finish_recon()：分類別加筆觸紋理（墨線、底色與補畫處不加），縮到 1254，輕度銳化。'
                            '底色換成既有 HD 母稿的藍 (10,46,130)。',
        },
        identity_check=dict(
            rule='逐格比調色盤索引，並比用到的調色盤項；完全相同才算同一張',
            compared_dato_count=total,
            identical_to={'%03d' % n: same[n] for n in SPEAKERS},
            pairs=pair,
            conclusion='11 張都沒有與別號完全相同的原版頭像，無 existing_hd；93／94 與 100／101 外形相近但索引不同，各自重建。',
        ),
        speakers=speakers,
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in SPEAKERS]
        + [entry(pb.PROTO + pb.HD_CAPTAIN, host_proto + pb.HD_CAPTAIN)],
        outputs=[entry(os.path.join(pb.OUT_DIR, name), name) for name in sorted(infos)] + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'tools/fd2_portraits_343/build_b.py'),
                       entry('/tool/pilot_build.py', 'tools/fd2_portraits_320/pilot_build.py'),
                       entry('/tool/build_n3.py', 'tools/fd2_portraits_320/build_n3.py')],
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

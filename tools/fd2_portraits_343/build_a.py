#!/usr/bin/env python3
"""HD 對白頭像 A 批（#343）：說話者 82、84、86、88、89、106、111、113、114、115 的母稿候選。

本批是頭盔與全罩式盔甲。十張原版頭像逐格比調色盤索引與調色盤（main 的 identity_check），
彼此都不是同一張，與其餘 126 張原版 DATO（含 #320 已完成的說話者）也沒有任何一張相同，
所以十張各自製作，沒有 existing_hd。同形換色的組別共用同一套做法，只換類別對應的色階：

  82、84      dato_rebuild。與 #320 的 69、83 同形（灰、紅）。84 額頭的暗紅徽記另立第二墨線。
  86、106     dato_rebuild。兩張同形（灰綠、藍）。106 的頭盔與底色共用索引 74，以 86 的底色位置分開。
  88、89、114 dato_rebuild。三張同形（藍灰、灰綠紅眼、灰綠黃綠眼）；114 右下是另一種編繩。
  111         dato_rebuild。與 #320 的 77 同形，眼縫是紅光、披風是藍色。
  113、115    hd_warp（HD 基底修改，不變形）。兩張與 #320 的 112 只差幾處：
              113 把藍釘換成突出的機械眼、三角刻記右移、右側沒有直溝；
              115 把藍釘與三角刻記換成帶白色反光的眼縫，左右與左下多了灰甲。
              基底用 #320 的 112 母稿，差異處以面甲覆蓋或貼上 DATO 重建的局部。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                               原版 80x80 頭像（調色盤圖）
  /proto/captain116-portrait-style-a-v1-master.png    筆觸紋理來源；113 的三角刻記也取自這張
  /proto/speaker-112-portrait-style-a-v1-master.png   113、115 的 HD 基底
  /tool/pilot_build.py、/tool/build_n1.py             #320 的函式庫（reconstruct、finish_recon、遮罩工具）
輸出（/out）：
  speaker-NNN-master.png（1254x1254、RGB）、compare.png、receipt.json

用法：
  build_a.py              全部重建，寫母稿、compare.png、receipt.json
  build_a.py 82 113       只重建指定說話者，另寫 /out/work/prev-NNN.png 供檢視，不寫母稿與收據

Pillow 加純 Python，無亂數，同輸入重跑位元組相同。
函式庫掛在 /tool：掛到 /lib 會蓋掉映像的動態載入器，python3 起不來。
"""
import glob
import json
import os
import re
import sys

sys.path.insert(0, '/tool')
from PIL import Image, ImageChops, ImageDraw, ImageFilter  # noqa: E402
import pilot_build as pb  # noqa: E402
import build_n1 as n1  # noqa: E402  只用它的遮罩工具與 C112 的座標

SIZE = pb.SIZE
HD_BG = pb.HD_BG
OUT = pb.OUT_DIR
BG_INDEX = 74
GRID = 160.0          # reconstruct 追蹤輪廓用的 2 倍格邊長
TARGETS = (82, 84, 86, 88, 89, 106, 111, 113, 114, 115)
ISSUE = 'https://github.com/wicanr2/fd2_re/issues/343'
HD_112 = 'speaker-112-portrait-style-a-v1-master.png'
HD_CAPTAIN = pb.HD_CAPTAIN
BG_112 = (38, 70, 143)    # 112 母稿（captain116 系列）的底色，與其他重建批的 HD_BG 不同


def rng(a, b):
    return list(range(a, b + 1))


def cls(**groups):
    out = {}
    for name, ids in groups.items():
        for k in ids:
            out[k] = name
    return out


def grid_of(im):
    px = im.load()
    return [[px[x, y] for x in range(80)] for y in range(80)]


# ====================== 函式庫的兩處替換（做法同 #320 的 build_n2.py） ======================

BRIDGE = dict(mask=None, count=0)
_nearest2 = pb.nearest2


def nearest2_bridged(g):
    """reconstruct 的 2 倍格。BRIDGE['mask'] 標出的一格寬細條若只以對角相接，在轉角補成四連通。

    兩條平行墨線之間的一格寬亮邊（86、106 的甲片邊緣）走斜向時，每一階只以對角相接；
    函式庫的填色採四連通，亮邊會斷成一串珠子。這裡在 2 倍格上把轉角的兩個半格判給細條，
    兩側的墨線仍沿各自一側連續。
    """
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
_smooth_loop = pb.smooth_loop


def smooth_loop_pinned(pts, sigma, comp=0.8):
    """輪廓平滑後，把原本貼在畫面邊界上的點釘回邊界；不釘的話，區域在畫面邊界的轉角會往內縮。"""
    out = _smooth_loop(pts, sigma, comp)
    return [(a[0] if a[0] in (0.0, GRID) else b[0], a[1] if a[1] in (0.0, GRID) else b[1])
            for a, b in zip(pts, out)]


pb.smooth_loop = smooth_loop_pinned


def class_name(k, cfg):
    """與 pilot_build.reconstruct 相同的索引歸類（本批的 ink 一律明列）。"""
    if k in cfg.get('ink2', ()):
        return 'ink2'
    if k in cfg['ink']:
        return 'ink'
    if k in cfg.get('classes', {}):
        return cfg['classes'][k]
    name = None
    for lo, hi, nm in pb.RAMPS:
        if lo <= k <= hi:
            name = nm
    return name or 'c%d' % k


def thin_mask(im, cfg):
    """一格寬的填色細條：左右兩鄰或上下兩鄰都不是同類別的填色格。墨線與底色不算。"""
    g = grid_of(im)
    seen = pb.border_bg(g, BG_INDEX)

    def cn(x, y):
        if not (0 <= x < 80 and 0 <= y < 80):
            return None
        return 'bg' if seen[y][x] else class_name(g[y][x], cfg)
    m = [[False] * 80 for _ in range(80)]
    for y in range(80):
        for x in range(80):
            c = cn(x, y)
            if c in ('bg', 'ink', 'ink2'):
                continue
            m[y][x] = (cn(x - 1, y) != c and cn(x + 1, y) != c) or (cn(x, y - 1) != c and cn(x, y + 1) != c)
    return m


# ====================== 原版前處理 ======================

FREE_A, FREE_B = 250, 251     # 十張原版都沒用到的索引（prep 內逐張 assert）


def assert_free(im, *free):
    used = {v for row in grid_of(im) for v in row}
    assert not used & set(free), sorted(used & set(free))


def alias_box(im, box, indexes, free):
    """框內屬於 indexes 的像素搬到空索引 free（調色盤顏色照抄最小的那個索引），回傳搬動的格數。
    用在「同一個索引在別處是填色、在這裡是線條或孔」的情況。"""
    x0, y0, x1, y1 = box
    q = im.load()
    pal = im.getpalette()
    first = sorted(indexes)[0]
    pal[free * 3:free * 3 + 3] = pal[first * 3:first * 3 + 3]
    im.putpalette(pal)
    moved = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            if q[x, y] in indexes:
                q[x, y] = free
                moved += 1
    return moved


EMBLEM_84 = dict(box=(31, 8, 59, 45), indexes=(38,), free=FREE_A)


def prep_084(im):
    """84：額頭徽記的暗紅線（索引 38）與頭盔暗部同索引，框內的搬到空索引當第二墨線。"""
    out = im.copy()
    assert_free(out, FREE_A)
    moved = alias_box(out, EMBLEM_84['box'], set(EMBLEM_84['indexes']), EMBLEM_84['free'])
    return out, dict(emblem_alias=dict(pixels=moved, **EMBLEM_84))


# 86／106 兩頰的通氣孔：每個孔是一格暗色，搬到空索引當第二墨線，放大後是清楚的圓孔。
VENT_BOXES = ((24, 50, 31, 61), (48, 53, 55, 64))
VENT_INDEX = {86: ((245,), (111,)), 106: ((79,), (79,))}


def alias_vents(out, n):
    moved = []
    for box, ids in zip(VENT_BOXES, VENT_INDEX[n]):
        moved.append(alias_box(out, box, set(ids), FREE_A))
    return dict(boxes=VENT_BOXES, indexes=VENT_INDEX[n], free=FREE_A, pixels=moved)


def prep_086(im):
    out = im.copy()
    assert_free(out, FREE_A)
    return out, dict(vent_alias=alias_vents(out, 86))


def prep_106(im):
    """106：頭盔的藍與底色共用索引 74。106 與 86 同形，86 的底色（索引 74）位置就是 106 的底色；
    其餘的 74 是頭盔，搬到空索引。通氣孔同 86。"""
    twin = grid_of(Image.open(pb.ORIG % 86))
    out = im.copy()
    assert_free(out, FREE_A, FREE_B)
    g = grid_of(out)
    q = out.load()
    pal = out.getpalette()
    pal[FREE_B * 3:FREE_B * 3 + 3] = pal[BG_INDEX * 3:BG_INDEX * 3 + 3]
    out.putpalette(pal)
    moved = bg = 0
    for y in range(80):
        for x in range(80):
            if g[y][x] != BG_INDEX:
                assert twin[y][x] != BG_INDEX, (x, y)
                continue
            if twin[y][x] == BG_INDEX:
                bg += 1
            else:
                q[x, y] = FREE_B
                moved += 1
    note = dict(bg_index_split=dict(index=BG_INDEX, twin='DATO_086_m0.png', moved_to=FREE_B,
                                    helmet_pixels=moved, background_pixels=bg))
    note['vent_alias'] = alias_vents(out, 106)
    return out, note


PRE = {84: prep_084, 86: prep_086, 106: prep_106}

# ====================== 重建參數 ======================
# 鍵直接傳給 pilot_build.reconstruct。座標單位是原版像素（80x80）。

RIVET = (56, 31, 67, 41)       # 82／84 面甲右側的鉚釘環
EYE_88 = (26, 19, 38, 31)      # 88／89／114 的眼球

RECON_CFG = {
    82: dict(bg_color=HD_BG, ink={254},
             classes=cls(helm=rng(96, 103) + rng(189, 191) + [31]),
             detail=[RIVET, (22, 17, 38, 23)]),
    84: dict(bg_color=HD_BG, ink={254}, ink2={FREE_A}, ink2_t=0.5,
             classes=cls(helm=rng(32, 39) + rng(148, 151), glint=[185, 188, 191, 98, 101, 103]),
             detail=[RIVET]),
    86: dict(bg_color=HD_BG, ink={254}, ink2={FREE_A}, ink2_t=0.5,
             classes=cls(helm=rng(104, 111) + rng(240, 245), strap=rng(115, 119)),
             detail=[(44, 38, 64, 45)]),
    # 106 的反光是三排錯開的亮線，每排兩端的過渡色 97、98、101、103 併入墨線（在黑縫裡淡出），
    # 否則亮線中間會夾著一顆顆暗點。
    106: dict(bg_color=HD_BG, ink={254, 244, 245, 97, 98, 101, 103}, ink2={FREE_A}, ink2_t=0.5,
              classes=cls(helm=rng(72, 79) + rng(204, 207) + [FREE_B], strap=rng(59, 63),
                          glint=[185, 188, 191]),
              detail=[(40, 39, 64, 45)]),
    88: dict(bg_color=HD_BG, ink={254, 244, 245},
             classes=cls(tube=rng(24, 31), plume=rng(59, 63), eye=rng(35, 38) + [151]),
             detail=[EYE_88]),
    89: dict(bg_color=HD_BG, ink={254, 244, 245},
             classes=cls(eye=rng(35, 38) + [151]),
             detail=[EYE_88]),
    114: dict(bg_color=HD_BG, ink={254, 244, 245},
              classes=cls(eye=[64] + rng(68, 71)),
              detail=[EYE_88]),
    111: dict(bg_color=HD_BG, ink={254},
              classes=cls(red=[34, 36, 38, 39, 151], graygreen=[243, 244, 245]),
              detail=[(28, 6, 60, 14)]),
    # 113、115 的重建只當局部貼片的來源，底色用 112 母稿的藍。
    113: dict(bg_color=BG_112, ink={254, 244, 245},
              classes=cls(eye=[64] + rng(68, 71)),
              detail=[(8, 28, 16, 36)]),
    115: dict(bg_color=BG_112, ink={254, 244, 245},
              classes=cls(graygreen=[242, 243], glint=[185, 188, 191, 97, 98, 99, 101, 103]),
              detail=[(8, 25, 32, 31)]),
}
TEX_CFG = {
    82: dict(helm=0.75, teal=0.4),
    84: dict(helm=0.6, teal=0.4),
    86: dict(helm=0.75, strap=0.4, teal=0.4),
    106: dict(helm=0.6, strap=0.4, teal=0.4),
    88: dict(teal=0.6, tube=0.4, plume=0.3),
    89: dict(graygreen=0.75, skin=0.3, teal=0.4),
    114: dict(graygreen=0.75, cyan=0.4, teal=0.4),
    111: dict(graygreen=0.75, teal=0.5),
    113: dict(graygreen=0.75, teal=0.5, blue=0.4),
    115: dict(graygreen=0.75, teal=0.5, blue=0.4),
}
NO_BRIDGE = ()        # 不做細條橋接的說話者
SUMMARY = {
    82: '原版重建，與 #320 的 69 同形換色。墨線只取 254；頭盔 96..103 與 189..191 併成一類，'
        '左緣的暗溝走漸層不走墨線；鉚釘環與眼縫的藍色反光設細節框。',
    84: '原版重建，與 82 同形。頭盔的紅 32..39 與橘 148..151 併成一類；額頭徽記的暗紅線（框內的索引 38）'
        '搬到空索引當第二墨線，不變細；眼縫的白色反光 185、188、191、98、101、103 併成一類做漸層。',
    86: '原版重建。墨線只取 254；頭盔 104..111、亮部 240..243 與暗部 244、245 併成一類，暗部走漸層不走墨線；'
        '皮帶 115..119 一類；兩頰通氣孔（左 245、右 111）搬到空索引當第二墨線；紅眼設細節框。',
    106: '原版重建，與 86 同形。頭盔與底色共用索引 74，以 86 的底色位置分開；頭盔 72..79 與亮部 204..207 併成一類；'
         '通氣孔（索引 79）搬到空索引當第二墨線；眼縫反光只留 185、188、191，兩端的過渡色併入墨線。',
    88: '原版重建。墨線取 254、244、245；頭盔是藍灰 88..95，管子 24..31、頭頂羽飾 59..63、紅眼 35..38 與 151 各一類；'
        '眼球設細節框。',
    89: '原版重建，與 88 同形。頭盔是灰綠 104..111，管子是膚色階，藍色束帶 88..95；紅眼設細節框。',
    114: '原版重建，與 89 同形，右下是青灰色編繩 99..103。黃綠眼 64、68..71 一類並設細節框。',
    111: '原版重建，與 #320 的 77 同形。墨線只取 254；頭盔 104..111 與暗部 243..245 併成一類，'
         '左側與頸部的陰影走漸層；眼縫紅光 34..39 與 151 併成一類並設細節框；披風是 90..95。',
    113: '112 母稿（#320）不變形：藍釘的陰影與三角刻記以下方面甲覆蓋，右側直溝以左方面甲覆蓋；'
         '三角刻記取自 captain116 母稿、搬到 DATO_113 的位置；機械眼（鏡頭、外殼、錐形噴口、下方陰影）'
         '貼上 DATO_113 重建的局部，沿輪廓重描黑線。',
    115: '112 母稿（#320）不變形：藍釘與三角刻記以下方面甲覆蓋；眼縫（黑縫與白色反光）貼上 DATO_115 重建的局部並重描黑線；'
         '左側、右上與左下的灰甲都落在母稿的底色上，底色處換成 DATO_115 重建的非底色部分。',
}
KNOWN_DIFF = {
    82: ['頭盔左緣的暗溝與面甲的明暗交界都是柔邊漸層，沒有原版一階一階的色階',
         '筆觸紋理是鋪上去的，沒有順著甲片的方向', '右上角的藍色飾物只有幾格資訊，成品是模糊的色塊'],
    84: ['徽記的細筆畫被簡化，幾處斷成短劃，與原版的像素筆畫不完全相同',
         '橘色亮面外圍有一圈較亮的紅色過渡，讀起來像發光', '眼縫的白色反光是放大後的漸層色塊'],
    86: ['左側與下方的雙線甲片邊緣變成連續的細帶，交會處的形狀與原版不完全相同',
         '頭盔暗部是柔邊漸層', '通氣孔是一顆顆圓點，旁邊的陰影格變成淡淡的暗暈', '紅眼只有約 10x3 格的資訊'],
    106: ['同 86 的甲片邊緣與通氣孔', '頭盔中間調與底色在原版是同一個索引；底色換成 HD 藍後，頭盔上緣與底色的對比仍低',
          '眼縫反光簡化成一個亮斑，兩端在黑縫裡淡出'],
    88: ['各甲片的明暗交界是柔邊', '頭頂羽飾只有暗紅色塊，沒有毛流', '右上角的小甲片與紅色碎塊較零碎',
         '管子的明暗是平滑漸層'],
    89: ['同 88', '藍色束帶偏軟'],
    114: ['同 89', '右下編繩的紋路簡化成幾條軟邊色帶'],
    111: ['頭盔左側與頸部的陰影是柔邊漸層', '額頭三角刻記偏軟', '眼縫紅光是平滑的亮條', '披風只有大色塊'],
    113: ['機械眼是 DATO 重建的平滑色塊，筆觸比周圍手繪的面甲少', '機械眼外圈的黑線比母稿其他輪廓略粗',
          '右側直溝以鄰近面甲覆蓋，那一段筆觸與左方重複', '面甲右緣原版的細微漸層沒有另外重畫'],
    115: ['灰甲是 DATO 重建後疊上母稿筆觸，立體感比手繪的頭盔弱', '眼縫是平滑的黑縫與白色漸層，兩段錯開處成 S 形',
          '眼縫上下原版有一格寬的淡陰影，沒有重畫', '左側灰甲與頭盔交界的黑線是重描的，粗細均一'],
}


def rebuild(n, tex):
    """原版重建。回傳 (1254 RGB, reconstruct 的結果, 前處理紀錄)。"""
    im = Image.open(pb.ORIG % n)
    note = {}
    if n in PRE:
        im, note = PRE[n](im)
    cfg = RECON_CFG[n]
    BRIDGE['mask'] = None if n in NO_BRIDGE else thin_mask(im, cfg)
    BRIDGE['count'] = 0
    r = pb.reconstruct(im, cfg)
    note['bridged_corners'] = BRIDGE['count']
    BRIDGE['mask'] = None
    out = pb.finish_recon(r, tex, TEX_CFG[n])
    return out.convert('RGB'), r, note


def build_rebuild(n, tex):
    out, r, note = rebuild(n, tex)
    return out, dict(method='dato_rebuild', source='DATO_%03d_m0.png' % n, recon=r['info'],
                     texture=TEX_CFG[n], pixel_rules=note)


# ====================== 113、115：112 母稿修改 ======================
# 座標：DATO 像素 x 15.675 = 母稿像素。112 母稿的構圖與 DATO_112 一致，所以不變形，只改差異。

def erode(m, px):
    return m.filter(ImageFilter.MinFilter(2 * px + 1))


def dilate(m, px):
    return m.filter(ImageFilter.MaxFilter(2 * px + 1))


def cells_mask(rows, sigma=3.0):
    """rows：{y: [(x0, x1), ...]}（DATO 格，含兩端）。回傳沿輪廓平滑後的遮罩（L，1254）。"""
    g = [[0] * 80 for _ in range(80)]
    for y, runs in rows.items():
        for x0, x1 in runs:
            for x in range(x0, x1 + 1):
                g[y][x] = 1
    return pb.region_mask(_nearest2(g), {1}, True, sigma).resize((SIZE, SIZE), Image.LANCZOS)


def outlined_patch(out, patch, sil, edge_in=2, line=9, color=(7, 9, 14)):
    """把 patch 貼進輪廓 sil，沿輪廓內側重描一圈黑線；接縫落在黑線底下。"""
    outer = erode(sil, edge_in).filter(ImageFilter.GaussianBlur(0.7))
    inner = erode(sil, edge_in + line).filter(ImageFilter.GaussianBlur(0.7))
    out = Image.composite(patch, out, outer)
    return Image.composite(n1.solid(color), out, ImageChops.subtract(outer, inner))


def cover_clone(base, out, poly, blur, shift, left_dx=0.0, left_x=(170.0, 260.0)):
    """以 base 另一處的面甲蓋掉 poly。shift 是取樣位移；left_dx 讓靠左緣的取樣再往右偏，
    補償頭盔左緣輪廓往下漸往右收（112 母稿的做法，build_n1.C112 的 clone_left_dx）。"""
    def inv(tx, ty):
        w = 1.0 - pb.smoothstep(left_x[0], left_x[1], tx)
        return tx + shift[0] + left_dx * w, ty + shift[1]
    clone = pb.mesh_transform(base, inv, step=8)
    return Image.composite(clone, out, n1.poly_mask([poly], blur))


def band_key(img, color, tol):
    """各色版都落在 color ± tol 內的像素（L，0 或 255）。"""
    m = None
    for band, c, t in zip(img.split(), color, tol):
        k = band.point(lambda v, c=c, t=t: 255 if abs(v - c) <= t else 0)
        m = k if m is None else ImageChops.multiply(m, k)
    return m


PLAIN_112 = (580, 150, 760, 1150)     # 112 母稿面甲亮面上沒有刻記的一塊


def broad_texture(base, sigma=28.0, ov=48):
    """112 母稿面甲的大筆觸（高通亮度，128 為中性）：取 PLAIN_112，平移鋪滿，接縫交疊淡接。
    pilot_build.brush_texture 只留細筆觸（半徑 8）；貼片要與手繪面甲並排，另補這一層。"""
    lum = base.convert('L')
    hp = ImageChops.subtract(lum, lum.filter(ImageFilter.GaussianBlur(sigma)), 1.0, 128).crop(PLAIN_112)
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
    out = Image.new('L', (SIZE, SIZE), 128)
    for y in range(-ov, SIZE, h - ov):
        for x in range(-ov, SIZE, w - ov):
            out.paste(hp, (x, y), edge)
    return out


def harmonize(patch, gain, broad, k):
    """DATO 重建的貼片往母稿面甲靠：各色版乘 gain（偏暖），再疊上母稿的大筆觸（強度 k）。"""
    warm = Image.merge('RGB', [b.point(lambda v, g=g: min(255, int(v * g + 0.5)))
                               for b, g in zip(patch.split(), gain)])
    return pb.apply_texture(warm, broad, Image.new('L', warm.size, int(round(255 * k))))


H113 = dict(
    # 藍釘陰影外緣與 112 的三角刻記：以下方 160 像素的面甲覆蓋（藍釘本體由機械眼貼片蓋住）。
    cover=[(186, 384), (468, 384), (468, 546), (186, 546)], cover_blur=5.0, cover_shift=(0.0, 160.0),
    # 右側直溝：以左方 175 像素的面甲覆蓋。右界留在面甲右緣黑線內側。
    groove=[(745, 130), (770, 170), (775, 250), (795, 265), (800, 400), (808, 560), (828, 575), (832, 650),
            (838, 655), (858, 648), (912, 606), (908, 500), (903, 400), (893, 300), (885, 220), (872, 170),
            (850, 148), (800, 136)],
    groove_blur=4.0, groove_shift=(-175.0, 0.0),
    # 三角刻記：取自 captain116 母稿（n1.C112['tri_src']），DATO_116 (43..50,23..30) → DATO_113 (27..33,30..36)。
    tri_shift=(-266.6, 109.7), tri_gain=0.93,
    # 機械眼（鏡頭、外殼、錐形噴口與下方陰影）的輪廓格，含外圈墨線。
    eye_rows={25: [(11, 15)], 26: [(8, 17)], 27: [(8, 18)], 28: [(7, 19)], 29: [(7, 21)], 30: [(6, 24)],
              31: [(6, 25)], 32: [(6, 25)], 33: [(6, 25)], 34: [(6, 24)], 35: [(7, 22)], 36: [(7, 21)],
              37: [(8, 18)], 38: [(9, 17)], 39: [(11, 15)]},
    # 貼片的灰綠比母稿面甲偏冷，略往暖色調並疊上母稿的大筆觸；重描的黑線寬 8 像素。
    eye_gain=(1.03, 1.0, 0.9), eye_broad=0.6, eye_line=8,
)


def build_113(tex):
    c = H113
    base = Image.open(pb.PROTO + HD_112).convert('RGB')
    cap = Image.open(pb.PROTO + HD_CAPTAIN).convert('RGB')
    assert base.size == (SIZE, SIZE) and cap.size == (SIZE, SIZE)
    patch, r, note = rebuild(113, tex)
    out = cover_clone(base, base, c['cover'], c['cover_blur'], c['cover_shift'])
    out = cover_clone(base, out, c['groove'], c['groove_blur'], c['groove_shift'])
    dx, dy = c['tri_shift']
    moved = pb.mesh_transform(cap, lambda tx, ty: (tx - dx, ty - dy), step=16)
    moved = moved.point(lambda v: int(v * c['tri_gain']))
    tri = [(x + dx, y + dy) for x, y in n1.C112['tri_src']]
    out = Image.composite(moved, out, n1.poly_mask([tri], 1.5))
    patch = harmonize(patch, c['eye_gain'], broad_texture(base), c['eye_broad'])
    out = outlined_patch(out, patch, cells_mask(c['eye_rows']), line=c['eye_line'])
    info = dict(method='hd_warp', hd_base=HD_112, triangle_source=HD_CAPTAIN, patch_source='DATO_113_m0.png',
                params=dict(c), recon=r['info'], texture=TEX_CFG[113], pixel_rules=note)
    return out.convert('RGB'), info


H115 = dict(
    # 藍釘與三角刻記：以下方 160 像素的面甲覆蓋；靠左緣的取樣往右偏 18 像素。
    cover=[(168, 385), (468, 385), (468, 546), (168, 546)], cover_blur=5.0, cover_shift=(0.0, 160.0),
    cover_left_dx=18.0,
    # 眼縫（黑縫與白色反光）的輪廓格。
    slit_rows={26: [(19, 29)], 27: [(8, 30)], 28: [(8, 29)], 29: [(11, 18)]}, slit_line=7,
    # 灰甲都落在 112 母稿的底色上：框內屬於母稿底色的地方，換成 DATO_115 重建的非底色部分。
    # 框可以伸進頭盔（頭盔不是底色，不會被換掉），但要完整蓋住頭盔輪廓外側的底色。
    bg_tol=(6, 6, 14), bg_center=(37, 69, 138), bg_open=3, bg_close=4, bg_grow=2, rim_line=6,
    plate_regions=[
        [(0, 95), (165, 95), (165, 330), (210, 345), (210, 850), (235, 1000), (262, 1140), (295, 1172),
         (470, 1180), (470, 1254), (0, 1254)],
        [(1090, 20), (1254, 20), (1254, 640), (1090, 640)],
    ],
    # 灰甲貼片略往暖色調，並疊上母稿面甲的大筆觸。
    plate_gain=(1.03, 1.0, 0.92), plate_broad=1.0,
)


def build_115(tex):
    c = H115
    base = Image.open(pb.PROTO + HD_112).convert('RGB')
    assert base.size == (SIZE, SIZE)
    patch, r, note = rebuild(115, tex)
    out = cover_clone(base, base, c['cover'], c['cover_blur'], c['cover_shift'], c['cover_left_dx'])
    out = outlined_patch(out, patch, cells_mask(c['slit_rows']), line=c['slit_line'])
    plate = harmonize(patch, c['plate_gain'], broad_texture(base), c['plate_broad'])
    # 母稿底色的遮罩：先去掉零星的同色點，再補掉底色裡的小洞，最後往外長 bg_grow 像素吃掉輪廓邊的過渡色。
    hard = dilate(erode(band_key(base, c['bg_center'], c['bg_tol']), c['bg_open']), c['bg_open'] + c['bg_close'])
    hard = dilate(erode(hard, c['bg_close']), c['bg_grow'])
    key = hard.filter(ImageFilter.GaussianBlur(0.8))
    region = n1.poly_mask(c['plate_regions'], 1.0)
    not_bg = ImageChops.invert(r['bg'].resize((SIZE, SIZE), Image.LANCZOS))
    alpha = ImageChops.multiply(ImageChops.multiply(key, region), not_bg)
    out = Image.composite(plate, out, alpha)
    # 灰甲貼著頭盔的地方：母稿的頭盔輪廓有幾段很細，沿底色邊界往頭盔內側重描一圈黑線。
    ring = ImageChops.subtract(dilate(hard, c['rim_line']), hard).filter(ImageFilter.GaussianBlur(0.8))
    near = dilate(alpha.point(lambda v: 255 if v > 128 else 0), c['rim_line'] + 4)
    ring = ImageChops.multiply(ImageChops.multiply(ring, region), near)
    out = Image.composite(n1.solid((7, 9, 14)), out, ring)
    info = dict(method='hd_warp', hd_base=HD_112, patch_source='DATO_115_m0.png',
                params=dict(c), recon=r['info'], texture=TEX_CFG[115], pixel_rules=note)
    return out.convert('RGB'), info


BUILDERS = {n: (lambda tex, n=n: build_rebuild(n, tex)) for n in TARGETS}
BUILDERS[113] = build_113
BUILDERS[115] = build_115
HD_BASE = {113: HD_112, 115: HD_112}


def identity_check():
    """十張原版與 /orig 裡每一張 DATO 逐格比調色盤索引，並比用到的調色盤色；兩者都相同才算同一張。"""
    def load(path):
        im = Image.open(path)
        assert im.mode == 'P' and im.size == (80, 80), path
        data = im.tobytes()
        pal = im.getpalette()
        return data, {k: tuple(pal[k * 3:k * 3 + 3]) for k in sorted(set(data))}
    every = {}
    for path in sorted(glob.glob('/orig/DATO_*_m0.png')):
        every[int(re.search(r'DATO_(\d+)_m0', path).group(1))] = load(path)
    with open('/tool/manifest.json', encoding='utf-8') as fh:
        done_320 = sorted(e['speaker'] for e in json.load(fh)['speakers'])
    out = {}
    for n in TARGETS:
        data, pal = every[n]
        same, near = [], []
        for k, (d2, p2) in every.items():
            if k == n:
                continue
            diff = sum(1 for a, b in zip(data, d2) if a != b)
            if diff == 0 and pal == p2:
                same.append(k)
            near.append((diff, k))
        near.sort()
        out['%03d' % n] = dict(identical_dato=same,
                               closest=[dict(dato=k, differing_cells=d) for d, k in near[:3]])
        assert not same, (n, same)
    return dict(rule='80x80 逐格調色盤索引相同，且用到的索引其調色盤色相同，才算同一張；不用 RGB 距離或比例門檻',
                compared_dato=sorted(every), speakers_done_in_320=done_320, targets=out,
                result='十張彼此不同，也不與任何其他 DATO 相同；沒有 existing_hd 或 same_as_new')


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


def entry(container_path, host_path):
    return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))


def jsonable(o):
    if isinstance(o, (set, frozenset)):
        return sorted(o)
    return str(o)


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
            os.makedirs(os.path.join(OUT, 'work'), exist_ok=True)
            sheet = Image.new('RGB', (1608, 800), (24, 24, 28))
            sheet.paste(Image.open(pb.ORIG % n).convert('RGB').resize((800, 800), Image.NEAREST), (0, 0))
            sheet.paste(im.resize((800, 800), Image.LANCZOS), (808, 0))
            sheet.save(os.path.join(OUT, 'work', 'prev-%03d.png' % n))
            im.save(os.path.join(OUT, 'work', 'full-%03d.png' % n))
            print('prev', n, info.get('pixel_rules'), flush=True)
    if args:
        return

    same = identity_check()
    names = {n: 'speaker-%03d-master.png' % n for n in TARGETS}
    for n in TARGETS:
        results[n].save(os.path.join(OUT, names[n]), optimize=True)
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
    cmp_path = os.path.join(OUT, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    speakers = []
    for n in TARGETS:
        e = dict(speaker=n, method=infos[n]['method'], file=names[n],
                 sha256=pb.sha256_file(os.path.join(OUT, names[n])), summary=SUMMARY[n],
                 known_differences=KNOWN_DIFF[n])
        if n in HD_BASE:
            e['hd_base'] = HD_BASE[n]
        speakers.append(e)
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        batch='A',
        subject='說話者 82、84、86、88、89、106、111、113、114、115 的 HD 對白頭像母稿候選（#343 A 批，頭盔與全罩式盔甲）',
        issue=ISSUE,
        generative_model=None,
        tool=dict(program='build_a.py', library='pilot_build.py、build_n1.py（#320）', library_mount='/tool',
                  library_mount_note='函式庫不可掛在容器的 /lib：映像的 /lib 是 usr/lib 的符號連結，掛上去 python3 起不來。',
                  image='fd2-assets-local:20261209', python=sys.version.split()[0], pillow=Image.__version__,
                  deterministic=True, network='none'),
        methods={
            'dato_rebuild': 'pilot_build.reconstruct 與 finish_recon 的原版重建：80x80 調色盤圖分成填色類別與墨線，'
                            '輪廓追蹤後沿輪廓平滑成多邊形，類別內以色距核加模糊做漸層，墨線變細後疊上，'
                            '加 captain116 母稿面甲平面的筆觸紋理，底色換成 HD 母稿的藍 (10,46,130)。',
            'hd_warp': '既有 HD 母稿（hd_base）當基底。113、115 與 112 的構圖相同，所以不變形，只改差異：'
                       '多出來的刻記以鄰近的面甲覆蓋，新的部件貼上 DATO 重建的局部，接縫落在重描的黑線或母稿底色上。',
        },
        batch_changes=[
            'pilot_build.nearest2 換成 nearest2_bridged：一格寬的填色細條只以對角相接時，在 2 倍格上補成四連通（十張都用，'
            '各張補的轉角數見 details 的 pixel_rules.bridged_corners）',
            'pilot_build.smooth_loop 換成 smooth_loop_pinned：貼在畫面邊界上的輪廓點平滑後釘回邊界（十張都用）',
            '其餘調整都在原版副本上以空索引 250、251 分流後，經 reconstruct 既有的 classes、ink、ink2、detail 參數進入',
        ],
        identity_check=same,
        speakers=speakers,
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in TARGETS]
        + [entry(pb.PROTO + f, host_proto + f) for f in (HD_CAPTAIN, HD_112)]
        + [entry('/tool/manifest.json', 'tools/fd2_portraits_320/manifest.json')],
        outputs=[entry(os.path.join(OUT, names[n]), names[n]) for n in TARGETS] + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'tools/fd2_portraits_343/build_a.py'),
                       entry(os.path.abspath(pb.__file__), 'tools/fd2_portraits_320/pilot_build.py'),
                       entry(os.path.abspath(n1.__file__), 'tools/fd2_portraits_320/build_n1.py')],
        details={names[n]: infos[n] for n in TARGETS},
        status='候選母稿，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True, default=jsonable)
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

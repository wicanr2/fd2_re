#!/usr/bin/env python3
"""HD 對白頭像 C 批（#343）：說話者 70、71、87、95、107、109、104、121、105、127。

各號做法：
  70   dato_rebuild  戴護目鏡的男性臉
  71   dato_rebuild  豹頭獸人（與 #320 說話者 102 同形、換色階；沿用 102 的分類規則）
  87   dato_rebuild  纏頭巾的男性臉
  95   dato_rebuild  蒙面、閉眼帶疤的男性臉
  107  dato_rebuild  戴帽的蜥蜴人
  109  dato_rebuild  藍色惡魔（DATO_108 的換色版；索引分割借 DATO_108，顏色全取 DATO_109）
  104  dato_rebuild  深藍底上一對發光眼睛（逐亮度階描輪廓、柔化成光暈，不走墨線流程）
  121  same_as_new   DATO_121 與 DATO_104 的索引格與調色盤逐格相同，沿用 104 的母稿
  105  existing_hd   DATO_105 與 DATO_057 逐格相同（整張只有底色索引 74），沿用 #320 說話者 57 的母稿
  127  existing_hd   同 105

同圖判定只看調色盤索引格與調色盤本身是否完全相同，不用 RGB 距離或比例門檻。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                               原版 80x80 頭像（調色盤圖）
  /proto/captain116-portrait-style-a-v1-master.png    筆觸紋理來源（pilot_build.brush_texture）
  /proto/speaker-057-portrait-style-a-v1-master.png   #320 說話者 57 的母稿（105、127 沿用，只核對不重畫）
  /tool/pilot_build.py、/tool/manifest.json           #320 函式庫與清單（不可掛在 /lib）
輸出（/out）：
  speaker-070/071/087/095/107/109/104-master.png（1254x1254、RGB）、compare.png、receipt.json
  121、105、127 不另存檔，收據記沿用的檔名與雜湊。

用法：
  build_c.py              全部重建，寫母稿、compare.png、receipt.json
  build_c.py 70 109       只建指定說話者，寫 /out/work/prev-NNN.png 與 full-NNN.png 供檢視，不寫收據

Pillow 加純 Python，無亂數，同輸入重跑位元組相同。
"""
import json
import os
import sys

sys.path.insert(0, '/tool')
from PIL import Image, ImageChops, ImageDraw, ImageFilter  # noqa: E402
import pilot_build as pb  # noqa: E402

TARGETS = (70, 71, 87, 95, 107, 109, 104, 121, 105, 127)
RECON_IDS = (70, 71, 87, 95, 107, 109)
OUT = pb.OUT_DIR
SIZE = pb.SIZE
BIG = pb.BIG
BG = pb.BG
HD_BG = pb.HD_BG
BG_INDEX = 74
FREE74 = 250     # 不屬於底色的索引 74（寶石、衣服）搬到這個空索引
PUPIL = 253      # 原版沒用到的索引，借給直立瞳孔
ALIAS_POOL = list(range(224, 240))   # 六張重建用的原版都沒用到的索引
GRID = 160.0     # reconstruct 追蹤輪廓用的 2 倍格邊長
MANIFEST_320 = '/tool/manifest.json'
PROTO_057 = 'speaker-057-portrait-style-a-v1-master.png'
STRUCT_109 = 108   # 109 借用索引分割的原版頭像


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


# ====================== 輪廓平滑：畫面邊界上的點釘回邊界（同 #320 N2 批） ======================

_smooth_loop = pb.smooth_loop


def smooth_loop_pinned(pts, sigma, comp=0.8):
    """不釘的話，區域在畫面邊界的轉角會往內縮，露出底下的打底色。"""
    out = _smooth_loop(pts, sigma, comp)
    return [(a[0] if a[0] in (0.0, GRID) else b[0], a[1] if a[1] in (0.0, GRID) else b[1])
            for a, b in zip(pts, out)]


pb.smooth_loop = smooth_loop_pinned


# ====================== 斜向細線橋接（同 #320 N2 批） ======================

BRIDGE = dict(mask=None, count=0)
_nearest2 = pb.nearest2


def nearest2_bridged(g):
    """reconstruct 的 2 倍格。BRIDGE['mask'] 有值時，把只以對角相接的細線接成四連通。

    一格寬的斜向細線兩側各有一條墨線；函式庫的墨線採八連通、填色採四連通，墨線會橫切細線，
    細線斷成一顆顆珠子。這裡在 2 倍格上把轉角的兩個半格改判給細線（mask 標出的原版格）。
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


# ====================== 原版重建的設定 ======================

# 71：獠牙上的 186..190 與眼睛反光同索引，框內的改歸獠牙（位置與 DATO_102 相同）。
FANG_ALIAS = [((17, 57, 25, 69), set(rng(186, 190)), 'fang'), ((39, 58, 48, 70), set(rng(186, 190)), 'fang')]

# 函式庫參數（bg_color、ink、ink2、classes、detail、sigma_*、d0、d1、ao）直接傳給 pilot_build.reconstruct；
# OWN_KEYS 由 prepare／pixel_rules 轉成 pixel_fix、recolor、classes。
RECON_CFG = {
    70: dict(bg_color=HD_BG, ink={254}, sigma_w=7.0,
             classes=cls(graygreen=rng(240, 243), tan=rng(115, 119)),
             alias=[((28, 47, 43, 49), {45, 46, 47, 56, 57}, 'ink2')],
             small_to_ink=(2, [])),
    71: dict(bg_color=HD_BG, ink={254},
             classes=cls(fang=rng(24, 29), eye=[103] + rng(104, 111), glint=rng(186, 190)),
             detail=[(14, 24, 28, 34), (44, 24, 62, 34)],
             alias=FANG_ALIAS, fill_holes=254, slit_pupil=True),
    87: dict(bg_color=HD_BG, ink={254}, sigma_w=7.0,
             classes=cls(skin=[39], blue=[206, FREE74], tan=rng(116, 119)),
             bg_seed='border', enclosed_bg=[(5, 32, 19, 49)],
             alias=[((30, 40, 66, 68), {39, 60, 61, 62, 63}, 'ink2')], alias_clear=2,
             bridge=[((0, 29, 10, 52), set(rng(58, 63)))],
             small_to_ink=(2, [(44, 34, 56, 40), (0, 29, 10, 52)])),
    95: dict(bg_color=HD_BG, ink={254}, sigma_w=7.0,
             remap_box=[((36, 40, 58, 45), {60: 254, 58: 56})],
             small_to_ink=(2, [])),
    107: dict(bg_color=HD_BG, ink={254}, sigma_w=5.5, sigma_m=4.0, d0=14.0, d1=48.0,
              classes=cls(graygreen=[244, 245] + rng(26, 31), red=[148], blue=[FREE74]),
              detail=[(44, 35, 56, 42)],
              bg_seed='left', slit_pupil=True, small_to_ink=(2, [(44, 35, 56, 42)])),
    109: dict(bg_color=HD_BG, ink={254}, ink2={244}, sigma_w=7.0, d0=20.0, d1=64.0,
              classes=cls(red=rng(32, 39) + [62]),
              detail=[(14, 36, 46, 42)],
              aa_to=[(245, 244, 244, True), (244, 245, 245, False), (244, 254, 111, False)]),
}
TEX_CFG = {
    70: dict(skin=0.25, teal=0.3, graygreen=0.35),
    71: dict(teal=0.35),
    87: dict(skin=0.25, cyan=0.4, teal=0.3),
    95: dict(skin=0.25, teal=0.35),
    107: dict(graygreen=0.35),
    109: dict(graygreen=0.3, cyan=0.35, dark=0.2),
}
OWN_KEYS = ('bg_seed', 'remap_box', 'enclosed_bg', 'edge_aa', 'slit_pupil', 'aa_to', 'alias', 'alias_clear',
            'fill_holes', 'small_to_ink', 'bridge')
SUMMARY = {
    70: '墨線只取 254。護目鏡 104..111 與高光 240..243 併成一類，鏡帶下緣的 244、245 作深色填色，'
        '頭髮 92..95、膚色 43..47 與 56..63、右緣皮帶 115..119。嘴線（第 47、48 列的 45..47、56、57）'
        '改歸第二墨線，畫成一條細線。斜向墨線夾住、不超過 2 格的殘片併入墨線。類別內模糊收窄到 7。',
    71: 'DATO_071 與 #320 說話者 102 的 DATO_102 同形：眼、獠牙、反光的索引與位置相同，毛皮由 58..63 換成 90..95，'
        '另有 8 格 102 是墨線、71 是毛皮。分類規則照 102：墨線只取 254，毛皮 90..95 全作填色，'
        '眼 103..111、反光 186..190，獠牙 24..29 加獠牙框內的反光索引，直立瞳孔三格改成黑色填色類別。',
    87: '墨線只取 254。頭巾 97..103、深藍布 92..95、膚色與紅褐衣領 43..47、56..63、39，辮繩 116..119。'
        '寶石用到與底色相同的索引 74，以四邊連通區分開後搬到空索引、歸寶石的藍；'
        '左側被圍住的 74（頭巾與箭羽之間）是露出的底色，換成新底色。'
        '臉內離黑色墨線超過 2 格的 39、60..63（鼻翼線、嘴線）改歸第二墨線。'
        '左緣箭羽的斜向細線在 2 倍格上橋接轉角。類別內模糊收窄到 7。',
    95: '墨線只取 254。面罩與頭巾 88..95 全作填色（預設亮度門檻會把 93..95 當墨線），膚色 43..47 與 56..63，'
        '疤 34..38，髮飾 108..111。臉下緣階梯尾端的抗鋸齒格（60 併入墨線、58 併入 56）平滑成一條斜邊。'
        '四周全是墨線、不超過 2 格的殘片併入墨線。類別內模糊收窄到 7。',
    107: '墨線只取 254。帽子與皮膚同屬 104..111，帽子暗部 244、245 與鼻樑的灰 26..31 也併入同一類，'
         '交界由色距核與模糊柔化。右下與底邊的藍布用到索引 74，底色只取與左緣連通的 74，其餘搬到空索引歸藍布。'
         '眼 32..39 與 148；直立瞳孔三格改成黑色填色類別。類別內模糊收窄（sigma_w 5.5、d0 14、d1 48）以保留鱗紋。',
    109: 'DATO_109 是 #320 說話者 108 的 DATO_108 換色版，但 109 把 108 的 244、245、111 併成索引 79，'
         '臉的中間色又與底色共用索引 74。合成圖每格的索引取自 108、顏色取自 109，逐格核對 RGB 與 DATO_109 相同；'
         '之後照 108 的規則：墨線 254，獨立成線的 244 作第二墨線，244、245 依鄰格分流，'
         '類別內模糊收窄（sigma_w 7、d0 20、d1 64）。',
    104: '不走墨線流程。14 階色階逐階取「亮度不低於這一階」的區域，描輪廓並平滑成多邊形，由外到內疊上並柔化成漸層，'
         '最外加一圈淡光暈。色階的底色端換成 HD 底色，白色端不變。',
}
KNOWN_DIFF = {
    70: ['頭髮的髮束被墨線切成的小格變成圓角色塊', '下唇與下巴的明暗交界是柔邊，比原版的像素階更糊',
         '四周全是墨線的殘片 11 格併入墨線（多在護目鏡右側的髮束之間），該處黑線略粗',
         '鼻子下方的陰影是柔邊的暗色'],
    71: ['毛皮的單格雜點被模糊成淡淡的明暗起伏，沒有毛流', '眼睛只有約 6x4 格的資訊，瞳孔與反光是放大後的幾何形',
         '深藍毛皮在藍底上對比偏低（原版相同）'],
    87: ['左緣箭羽原版是紅黑交錯的斜紋，成品是幾條圓頭的斜向色條', '眼睛在頭巾陰影裡只有一個暗紅點（原版相同）',
         '臉頰與下巴的皺紋是柔邊的明暗，只有鼻翼線與嘴線是實線', '寶石高光只有一格，放大後是一小塊淡色'],
    95: ['閉眼處原版用深褐像素畫出的眉骨與睫毛被平滑成陰影，細節比原版少', '面罩的布褶是圓角色塊，沒有織紋',
         '左下大片純黑與原版相同，沒有補畫'],
    107: ['鱗片原版是明暗交錯的格狀像素，成品是柔和的明暗起伏', '帽子的三角紋邊緣偏軟',
          '鼻樑的灰色高光併入皮膚後只剩淡淡的色差', '下排小牙是圓角小塊'],
    109: ['同 #320 說話者 108：臉頰的細皺紋網被簡化成較少、較軟的皺摺',
          '臉的中間色與原版底色同色，換成 HD 底色後臉比底色亮，原版兩者同色的地方多了一道色差',
          '左上輪廓沒有墨線的地方，臉與底色的交界是柔邊'],
    104: ['眼睛外端的尖角比原版圓', '原版 1 格寬的色階帶變成連續漸層，另加一圈原版沒有的淡光暈'],
}
NOTES = {}


# ====================== 前處理 ======================

def flood_bg(g, seeds):
    """索引 74 由 seeds 出發的四連通區。"""
    seen = [[False] * 80 for _ in range(80)]
    stack = list(seeds)
    while stack:
        x, y = stack.pop()
        if seen[y][x] or g[y][x] != BG_INDEX:
            continue
        seen[y][x] = True
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            xx, yy = x + dx, y + dy
            if 0 <= xx < 80 and 0 <= yy < 80 and not seen[yy][xx]:
                stack.append((xx, yy))
    return seen


def split_bg_index(im, seed, keep_boxes):
    """不屬於底色的索引 74 搬到 FREE74（調色盤顏色照抄）。

    seed：'border' 以四邊為起點，'left' 只以左緣為起點（底邊、右緣另有用到 74 的衣服時）。
    keep_boxes：框內被圍住的 74 仍是底色（之後由 pixel_fix 換成新底色），不搬。
    """
    g = grid_of(im)
    assert all(v != FREE74 for row in g for v in row)
    if seed == 'left':
        seeds = [(0, y) for y in range(80)]
    else:
        seeds = [(x, y) for x in range(80) for y in (0, 79)] + [(x, y) for y in range(80) for x in (0, 79)]
    seen = flood_bg(g, seeds)
    out = im.copy()
    pal = out.getpalette()
    pal[FREE74 * 3:FREE74 * 3 + 3] = pal[BG_INDEX * 3:BG_INDEX * 3 + 3]
    out.putpalette(pal)
    q = out.load()
    moved = 0
    for y in range(80):
        for x in range(80):
            if g[y][x] == BG_INDEX and not seen[y][x] and not any(
                    x0 <= x < x1 and y0 <= y < y1 for x0, y0, x1, y1 in keep_boxes):
                q[x, y] = FREE74
                moved += 1
    return out, dict(seed=seed, background_pixels=sum(r.count(True) for r in seen), moved_to=FREE74,
                     moved_pixels=moved)


def borrow_structure(im, ref):
    """以 ref 的索引分割、im 的顏色合成一張調色盤圖（109 用）。

    DATO_109 是 DATO_108 的換色版，但 109 把 108 的 244、245、111 併成同一個索引 79，
    臉的中間色又與底色共用索引 74，單看 109 分不出細皺紋、暗色塊與底色。
    合成圖每格的索引取自 108，顏色取自 109；同一個 108 索引對到兩種 109 顏色時，少數的一方借空索引。
    回傳前逐格核對：合成圖的 RGB 與 DATO_109 完全相同。
    """
    ga, gb = grid_of(im), grid_of(ref)
    pa = im.getpalette()
    pairs = {}
    for y in range(80):
        for x in range(80):
            key = (gb[y][x], ga[y][x])
            pairs[key] = pairs.get(key, 0) + 1
    used = {m for m, _ in pairs}
    pool = [k for k in ALIAS_POOL if k not in used]
    index_of = {}
    alias_class = {}
    alias_note = []
    for m in sorted(used):
        ks = sorted((k for mm, k in pairs if mm == m), key=lambda k: (-pairs[(m, k)], k))
        index_of[(m, ks[0])] = m
        for k in ks[1:]:
            a = pool.pop(0)
            index_of[(m, k)] = a
            name = None
            for lo, hi, nm in pb.RAMPS:
                if lo <= m <= hi:
                    name = nm
            assert name is not None, m
            alias_class[a] = name
            alias_note.append(dict(ref_index=m, color_index=k, alias=a, pixels=pairs[(m, k)], class_name=name))
    # 底色：兩張都是 74 的格子才是底色，且必須就是 ref 與四邊連通的 74。
    seen = pb.border_bg(gb, BG_INDEX)
    for y in range(80):
        for x in range(80):
            if gb[y][x] == BG_INDEX:
                assert seen[y][x] and ga[y][x] == BG_INDEX, (x, y)
    out = Image.new('P', (80, 80))
    pal = [0] * 768
    for (m, k), idx in index_of.items():
        pal[idx * 3:idx * 3 + 3] = pa[k * 3:k * 3 + 3]
    out.putpalette(pal)
    out.putdata([index_of[(gb[y][x], ga[y][x])] for y in range(80) for x in range(80)])
    assert list(out.convert('RGB').getdata()) == list(im.convert('RGB').getdata())
    note = dict(structure_from='DATO_%03d_m0.png' % STRUCT_109, rgb_identical_to_source=True,
                index_pairs=[dict(ref_index=m, color_index=k, pixels=c) for (m, k), c in sorted(pairs.items())],
                aliases=alias_note)
    return out, alias_class, note


def prepare(n):
    """回傳 (供 reconstruct 的調色盤圖, cfg, 紀錄)。"""
    cfg = dict(RECON_CFG[n])
    own = {k: cfg.pop(k) for k in OWN_KEYS if k in cfg}
    cfg['classes'] = dict(cfg.get('classes', {}))
    im = Image.open(pb.ORIG % n)
    assert im.mode == 'P' and im.size == (80, 80)
    note = {}
    if n == 109:
        im, alias_class, note['borrowed_structure'] = borrow_structure(im, Image.open(pb.ORIG % STRUCT_109))
        cfg['classes'].update(alias_class)
    if own.get('bg_seed'):
        im, note['bg_index_split'] = split_bg_index(im, own['bg_seed'], own.get('enclosed_bg', []))
    pixel_rules(im, cfg, own, note)
    return im, cfg, note


def pixel_rules(dato, cfg, own, note):
    """逐格規則（做法同 #320 N2 批的 cfg_for），結果寫進 cfg 的 pixel_fix、recolor、classes。"""
    g = grid_of(dato)
    seen = pb.border_bg(g, BG_INDEX)
    fix = {}
    if own.get('remap_box'):
        # 斜向輪廓每個階梯尾端的抗鋸齒格（黑到膚色的過渡）照覆蓋率二分：偏黑的併入墨線，偏亮的併入膚色。
        # 不併的話，放大後沿輪廓排成一串暗點。
        count = 0
        for (x0, y0, x1, y1), table in own['remap_box']:
            for y in range(y0, y1):
                for x in range(x0, x1):
                    if g[y][x] in table:
                        fix[(x, y)] = table[g[y][x]]
                        count += 1
        note['remap_box_pixels'] = count
    if own.get('enclosed_bg'):
        # 被墨線圍住、框內的索引 74 是露出的底色，換成新底色。
        got = [(x, y) for x0, y0, x1, y1 in own['enclosed_bg'] for y in range(y0, y1) for x in range(x0, x1)
               if g[y][x] == BG_INDEX and not seen[y][x]]
        for q in got:
            fix[q] = BG
        note['enclosed_bg_pixels'] = len(got)
    if own.get('edge_aa'):
        # 輪廓外側的抗鋸齒格併入底色，否則沿輪廓排成一串色點。
        aa = own['edge_aa']
        stack = [(x, y) for y in range(80) for x in range(80) if seen[y][x]]
        got = set()
        while stack:
            x, y = stack.pop()
            for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                q = (x + dx, y + dy)
                if 0 <= q[0] < 80 and 0 <= q[1] < 80 and q not in got and g[q[1]][q[0]] in aa:
                    got.add(q)
                    stack.append(q)
        for q in got:
            fix[q] = BG
        note['edge_aa_pixels'] = len(got)
    if own.get('slit_pupil'):
        # 直立瞳孔：上下是 254、中間是 103。三格改成獨立的黑色填色類別；
        # 走墨線的話會變細，兩側的虹膜長進來，瞳孔就看不見了。
        got = [(x, y) for y in range(1, 79) for x in range(80)
               if g[y][x] == 103 and g[y - 1][x] == 254 and g[y + 1][x] == 254]
        for x, y in got:
            for dy in (-1, 0, 1):
                fix[(x, y + dy)] = PUPIL
        cfg['recolor'] = dict(cfg.get('recolor', {}))
        cfg['recolor'][PUPIL] = (0, 0, 0)
        cfg['classes'][PUPIL] = 'pupil'
        note['slit_pupil_centers'] = sorted(got)
    if own.get('alias'):
        # 同一個索引在不同部位屬於不同類別時，借用空索引分開歸類。
        used = {v for row in g for v in row}
        pool = [k for k in ALIAS_POOL if k not in used]
        pal = dato.getpalette()
        amap = {}
        cfg['recolor'] = dict(cfg.get('recolor', {}))
        n_alias = 0
        # alias_clear：離黑色墨線不到這個格數（棋盤距離）的格子不改歸。貼著輪廓的暗色是輪廓的陰影，
        # 改成線條會在輪廓內側多出一條平行線。
        clear = own.get('alias_clear', 0)

        def near_ink(x, y):
            return any(0 <= x + dx < 80 and 0 <= y + dy < 80 and g[y + dy][x + dx] == 254
                       for dy in range(-clear, clear + 1) for dx in range(-clear, clear + 1))
        for (x0, y0, x1, y1), ids, name in own['alias']:
            for y in range(y0, y1):
                for x in range(x0, x1):
                    v = g[y][x]
                    if v in ids and not (clear and name.startswith('ink') and near_ink(x, y)):
                        if (v, name) not in amap:
                            amap[(v, name)] = pool.pop(0)
                            cfg['recolor'][amap[(v, name)]] = tuple(pal[v * 3:v * 3 + 3])
                            cfg['classes'][amap[(v, name)]] = name
                        fix[(x, y)] = amap[(v, name)]
                        n_alias += 1
        note['alias_pixels'] = n_alias
    if own.get('fill_holes') is not None:
        # 四鄰全是墨線的單格填色會變成一顆圓點，併入墨線。
        ink = cfg['ink']
        got = [(x, y) for y in range(1, 79) for x in range(1, 79) if g[y][x] not in ink and all(
            g[y + dy][x + dx] in ink for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)))]
        for q in got:
            fix[q] = own['fill_holes']
        note['fill_holes_pixels'] = len(got)
    if own.get('small_to_ink'):
        # 四周全是墨線、不超過 N 格的填色小塊（斜向墨線夾住的殘片）併入墨線，否則變成一串圓珠。
        # keep 框內不處理（眼睛的反光點等）。
        limit, keep = own['small_to_ink']
        ink = cfg['ink']
        w = [[fix.get((x, y), g[y][x]) for x in range(80)] for y in range(80)]
        done = set()
        got = []
        for y0 in range(80):
            for x0 in range(80):
                if (x0, y0) in done or w[y0][x0] in ink or w[y0][x0] in (BG, BG_INDEX):
                    continue
                comp, stack, closed = [], [(x0, y0)], True
                done.add((x0, y0))
                while stack:
                    x, y = stack.pop()
                    comp.append((x, y))
                    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                        q = (x + dx, y + dy)
                        if not (0 <= q[0] < 80 and 0 <= q[1] < 80):
                            closed = False
                        elif w[q[1]][q[0]] in (BG, BG_INDEX):
                            closed = False
                        elif w[q[1]][q[0]] not in ink and q not in done:
                            done.add(q)
                            stack.append(q)
                if closed and len(comp) <= limit and not any(
                        a <= x < c and b <= y < d for x, y in comp for a, b, c, d in keep):
                    got += comp
        for q in got:
            fix[q] = 254
        note['small_to_ink_pixels'] = sorted(got)
    if own.get('aa_to'):
        # 244／245 依鄰格分流（規則依序套用）：孤立在 244 裡的 245 併回 244；貼 245 色塊的 244 併入 245；
        # 貼黑色墨線的 244 改成同色調的填色 111。剩下獨立成線的 244 才當第二墨線（細皺紋）。
        w = [[fix.get((x, y), g[y][x]) for x in range(80)] for y in range(80)]

        def nb(x, y):
            return [w[y + dy][x + dx] for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))
                    if 0 <= x + dx < 80 and 0 <= y + dy < 80]
        counts = []
        for src, near, dst, lonely in own['aa_to']:
            got = [(x, y) for y in range(80) for x in range(80) if w[y][x] == src and near in nb(x, y)
                   and not (lonely and src in nb(x, y))]
            for x, y in got:
                w[y][x] = dst
                fix[(x, y)] = dst
            counts.append([src, near, dst, len(got)])
        note['aa_to'] = counts
    if fix:
        cfg['pixel_fix'] = fix
    BRIDGE['mask'] = None
    BRIDGE['count'] = 0
    if own.get('bridge'):
        BRIDGE['mask'] = [[any(a <= x < c and b <= y < d and fix.get((x, y), g[y][x]) in ids
                               for (a, b, c, d), ids in own['bridge']) for x in range(80)] for y in range(80)]


def build_recon(n, tex):
    im, cfg, note = prepare(n)
    r = pb.reconstruct(im, cfg)
    if BRIDGE['mask'] is not None:
        note['bridged_corners'] = BRIDGE['count']
        BRIDGE['mask'] = None
    NOTES[n] = note
    out = pb.finish_recon(r, tex, TEX_CFG[n])
    return out.convert('RGB'), dict(recon=r['info'], texture=TEX_CFG[n], pixel_rules=note)


# ====================== 說話者 104：發光的眼睛 ======================

GLOW = dict(
    sigma_s=3.0,            # 輪廓平滑（沿輪廓的點數，2 倍格）
    blur_outer=9.0,         # 最外一階的柔化（1280 像素座標）
    blur_inner=5.0,         # 最亮一階的柔化
    halo_sigma=34.0,        # 外圍光暈的寬度
    halo_gain=0.30,         # 外圍光暈的強度（乘在最外一階的顏色上）
)


def build_104():
    """DATO_104 只有底色與一條由底色到白的 14 階色階。

    每一階取「亮度不低於這一階」的格子，描輪廓、沿輪廓平滑成多邊形，由外到內逐階疊上並柔化，
    階與階之間連成漸層；最外再加一圈淡光暈。色階的底色端換成 HD 底色，白色端不變，中間線性重對應。
    """
    im = Image.open(pb.ORIG % 104)
    assert im.mode == 'P' and im.size == (80, 80)
    pal = im.getpalette()
    g = grid_of(im)
    color = lambda k: tuple(pal[k * 3:k * 3 + 3])
    levels = sorted({v for row in g for v in row} - {BG_INDEX}, key=lambda k: pb.lum(color(k)))
    lums = [pb.lum(color(k)) for k in levels]
    assert all(a < b for a, b in zip([pb.lum(color(BG_INDEX))] + lums, lums)), lums
    seen = pb.border_bg(g, BG_INDEX)
    assert all(seen[y][x] for y in range(80) for x in range(80) if g[y][x] == BG_INDEX)
    rank = {k: i + 1 for i, k in enumerate(levels)}
    rank[BG_INDEX] = 0
    rg = pb.nearest2([[rank[v] for v in row] for row in g])
    bgc, white = color(BG_INDEX), color(levels[-1])

    def remap(c):
        return tuple(int(round(HD_BG[b] + (c[b] - bgc[b]) * (white[b] - HD_BG[b]) / float(white[b] - bgc[b])))
                     for b in range(3))

    n = len(levels)
    out = Image.new('RGB', (BIG, BIG), HD_BG)
    masks = []
    for i in range(n):
        m = pb.region_mask(rg, set(range(i + 1, n + 1)), True, GLOW['sigma_s'])
        masks.append(m)
    halo = masks[0].filter(ImageFilter.GaussianBlur(GLOW['halo_sigma'])).point(lambda v: int(v * GLOW['halo_gain']))
    out = Image.composite(Image.new('RGB', (BIG, BIG), remap(color(levels[0]))), out, halo)
    stops = []
    for i, k in enumerate(levels):
        t = i / float(n - 1)
        sig = GLOW['blur_outer'] + (GLOW['blur_inner'] - GLOW['blur_outer']) * t
        c = remap(color(k))
        stops.append(dict(index=k, original_rgb=list(color(k)), hd_rgb=list(c), blur=round(sig, 2)))
        out = Image.composite(Image.new('RGB', (BIG, BIG), c), out, masks[i].filter(ImageFilter.GaussianBlur(sig)))
    out = out.resize((SIZE, SIZE), Image.LANCZOS)
    return out.convert('RGB'), dict(levels=stops, params=dict(GLOW), original_bg_rgb=list(bgc), hd_bg_rgb=list(HD_BG))


# ====================== 同圖判定 ======================

def same_dato(a, b):
    """兩張原版頭像的索引格與調色盤都完全相同才算同一張。"""
    ia, ib = Image.open(pb.ORIG % a), Image.open(pb.ORIG % b)
    return (ia.mode == ib.mode == 'P' and ia.size == ib.size and list(ia.getdata()) == list(ib.getdata())
            and ia.getpalette() == ib.getpalette())


def manifest_320():
    with open(MANIFEST_320, encoding='utf-8') as fh:
        return {s['speaker']: s for s in json.load(fh)['speakers']}


def check_blank(n, m320):
    """105、127：原版只有底色索引 74，且與 DATO_057 逐格相同；沿用 #320 說話者 57 的母稿。"""
    im = Image.open(pb.ORIG % n)
    idx = sorted(set(im.getdata()))
    assert im.mode == 'P' and im.size == (80, 80) and idx == [BG_INDEX], (n, idx)
    assert same_dato(n, 57), n
    e = m320[57]
    assert e['method'] == 'blank', e
    path = pb.PROTO + PROTO_057
    sha = pb.sha256_file(path)
    assert sha == e['sha256'], (sha, e['sha256'])
    hd = Image.open(path).convert('RGB')
    assert hd.size == (SIZE, SIZE) and hd.getcolors() == [(SIZE * SIZE, HD_BG)]
    return hd, dict(original_is_blank=True, original_palette_indices=idx,
                    original_rgb=list(im.getpalette()[BG_INDEX * 3:BG_INDEX * 3 + 3]),
                    same_dato_as=57, proto=PROTO_057, proto_sha256=sha, hd_rgb=list(HD_BG),
                    speaker_057_method_in_320='blank')


def identical_scan(m320):
    """本批 10 張逐一與 #320 已完成各號的原版 DATO 比對，回傳 {本批編號: [相同的 #320 編號]}。"""
    done = sorted(m320)
    return {n: [d for d in done if os.path.isfile(pb.ORIG % d) and same_dato(n, d)] for n in TARGETS}


# ====================== 比較圖與收據 ======================

def make_compare(rows):
    cell, pad, label = 400, 8, 18
    cols = 3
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


def preview(n, im):
    dato = Image.open(pb.ORIG % n)
    sheet = Image.new('RGB', (1288, 644), (24, 24, 28))
    sheet.paste(dato.convert('RGB').resize((640, 640), Image.NEAREST), (2, 2))
    sheet.paste(im.resize((640, 640), Image.LANCZOS), (646, 2))
    os.makedirs(os.path.join(OUT, 'work'), exist_ok=True)
    sheet.save(os.path.join(OUT, 'work', 'prev-%03d.png' % n))
    im.save(os.path.join(OUT, 'work', 'full-%03d.png' % n))


def entry(container_path, host_path):
    return dict(path=host_path, bytes=os.path.getsize(container_path), sha256=pb.sha256_file(container_path))


def jsonable(o):
    if isinstance(o, (set, frozenset)):
        return sorted(o)
    return str(o)


def main():
    args = sys.argv[1:]
    todo = [n for n in TARGETS if not args or str(n) in args]
    built = [n for n in todo if n in RECON_IDS or n == 104]
    tex = pb.brush_texture() if any(n in RECON_IDS for n in todo) else None
    results, infos = {}, {}
    for n in built:
        im, info = build_104() if n == 104 else build_recon(n, tex)
        assert im.mode == 'RGB' and im.size == (SIZE, SIZE), (n, im.mode, im.size)
        results[n], infos[n] = im, info
        print(n, NOTES.get(n, {}) if n != 109 else {k: v for k, v in NOTES[n].items() if k != 'borrowed_structure'},
              flush=True)
        if args:
            preview(n, im)
    if args:
        return

    m320 = manifest_320()
    scan = identical_scan(m320)
    assert same_dato(121, 104)
    assert {n: v for n, v in scan.items() if v} == {105: [57], 127: [57]}, scan
    blank = {n: check_blank(n, m320) for n in (105, 127)}

    names = {n: 'speaker-%03d-master.png' % n for n in built}
    for n in built:
        results[n].save(os.path.join(OUT, names[n]), optimize=True)
    sha = {n: pb.sha256_file(os.path.join(OUT, names[n])) for n in built}

    speakers = []
    for n in TARGETS:
        if n in built:
            e = dict(speaker=n, method='dato_rebuild', file=names[n], sha256=sha[n])
            if n == 109:
                e['structure_from_dato'] = STRUCT_109
        elif n == 121:
            e = dict(speaker=n, method='same_as_new', same_dato_as=104, file=names[104], sha256=sha[104])
        else:
            e = dict(speaker=n, method='existing_hd', same_dato_as=57, proto=PROTO_057,
                     sha256=blank[n][1]['proto_sha256'])
        speakers.append(e)

    shown = dict(results)
    shown[121] = results[104]
    shown[105] = blank[105][0]
    shown[127] = blank[127][0]
    label = {121: 'same as speaker 104 (identical DATO)', 105: 'existing HD speaker 057 (identical DATO, blank)',
             127: 'existing HD speaker 057 (identical DATO, blank)'}
    rows = [[('speaker %03d  DATO_%03d x5 nearest' % (n, n), Image.open(pb.ORIG % n), 'nearest'),
             (label.get(n, 'master (rebuilt from DATO)'), shown[n], 'hd'),
             ('master at 80x80, x5 nearest', shown[n], 'small')] for n in TARGETS]
    cmp_path = os.path.join(OUT, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    details = {}
    for n in TARGETS:
        key = 'speaker-%03d' % n
        if n in built:
            details[key] = dict(speaker=n, method='dato_rebuild', source='DATO_%03d_m0.png' % n,
                                summary=SUMMARY.get(n, ''), known_differences=KNOWN_DIFF.get(n, []), **infos[n])
        elif n == 121:
            details[key] = dict(speaker=n, method='same_as_new', same_dato_as=104,
                                summary='DATO_121 與 DATO_104 的索引格與調色盤逐格相同，沿用 speaker-104-master.png。')
        else:
            details[key] = dict(speaker=n, method='existing_hd',
                                summary='DATO_%03d 的 6400 格都是索引 74，索引格與調色盤和 DATO_057 逐格相同；'
                                        '沿用 #320 說話者 57 的母稿（整張 HD 底色）。' % n, **blank[n][1])
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        batch='343-C',
        subject='說話者 70、71、87、95、107、109、104、121、105、127 的 HD 對白頭像母稿（#343 C 批）',
        issue='https://github.com/wicanr2/fd2_re/issues/343',
        generative_model=None,
        tool=dict(program='build_c.py', library='pilot_build.py', image='fd2-assets-local:20261209',
                  python=sys.version.split()[0], pillow=Image.__version__, deterministic=True, network='none',
                  library_mount='/tool（掛到 /lib 會蓋掉映像的動態載入器）'),
        methods=dict(
            dato_rebuild='pilot_build.reconstruct 與 finish_recon：80x80 調色盤圖分成填色類別與墨線，輪廓追蹤後沿輪廓'
                         '平滑成多邊形，類別內以色距核加模糊做漸層，墨線變細後疊上，加 captain116 母稿面甲平面的'
                         '筆觸紋理，底色換成 HD 母稿的藍 (10,46,130)。104 不走墨線流程，見 details。',
            same_as_new='原版頭像與 same_dato_as 的索引格、調色盤逐格相同，沿用該號本批產生的母稿。',
            existing_hd='原版頭像與 same_dato_as 的索引格、調色盤逐格相同，沿用該號已登錄的 HD 母稿（proto）。',
        ),
        identity_rule='兩張原版頭像的調色盤索引格與調色盤本身都完全相同才算同一張；不用 RGB 距離或比例門檻。',
        identical_to_320_speakers={'%03d' % n: v for n, v in sorted(scan.items())},
        identical_within_batch=[[104, 121], [105, 127]],
        batch_changes=[
            'pilot_build.smooth_loop 換成 smooth_loop_pinned：貼在畫面邊界上的輪廓點平滑後釘回邊界（同 #320 N2 批）',
            '其餘調整都經 reconstruct 既有的 pixel_fix、recolor、classes、ink、ink2 參數進入，逐張規則見 details',
        ],
        speakers=speakers,
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in TARGETS + (STRUCT_109, 57)]
        + [entry(pb.PROTO + f, host_proto + f) for f in (pb.HD_CAPTAIN, PROTO_057)]
        + [entry(MANIFEST_320, 'tools/fd2_portraits_320/manifest.json')],
        outputs=[entry(os.path.join(OUT, names[n]), names[n]) for n in built] + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'tools/fd2_portraits_343/build_c.py'),
                       entry(os.path.abspath(pb.__file__), 'tools/fd2_portraits_320/pilot_build.py')],
        details=details,
        status='候選母稿，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True, default=jsonable)
        fh.write('\n')
    for e in speakers:
        print(e['speaker'], e['method'], e.get('file') or e.get('proto'), e['sha256'])
    print('compare.png', pb.sha256_file(cmp_path))


if __name__ == '__main__':
    main()

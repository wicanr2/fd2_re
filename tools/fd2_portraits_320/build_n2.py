#!/usr/bin/env python3
"""HD 對白頭像 N2 批（#320）：說話者 72、78、81、102、103、108、110 的母稿，全部原版重建。

輸入（唯讀）：
  /orig/DATO_NNN_m0.png                               原版 80x80 頭像（調色盤圖）
  /proto/captain116-portrait-style-a-v1-master.png    筆觸紋理來源（pilot_build.brush_texture）
  /tool/pilot_build.py                                試作批函式庫（reconstruct、finish_recon）
輸出（/out）：
  speaker-NNN-master.png（1254x1254、RGB）、compare.png、receipt.json

用法：
  build_n2.py                 全部重建，寫母稿、compare.png、receipt.json
  build_n2.py 72 103          只重建指定說話者，另寫 /out/work/prev-NNN.png 供檢視，不寫收據

Pillow 加純 Python，無亂數，同輸入重跑位元組相同。
函式庫掛在 /tool（run.sh）：掛到 /lib 會蓋掉映像的動態載入器，python3 起不來。
"""
import json
import os
import sys

for _p in ('/tool', '/fdlib'):
    if os.path.isfile(_p + '/pilot_build.py'):
        sys.path.insert(0, _p)
        break
from PIL import Image, ImageDraw  # noqa: E402
import pilot_build as pb  # noqa: E402

TARGETS = (72, 78, 81, 102, 103, 108, 110)
OUT = pb.OUT_DIR
BG = pb.BG
HD_BG = pb.HD_BG
PUPIL = 253      # 原版沒用到的索引，借給貓眼瞳孔
ALIAS_POOL = list(range(224, 244))   # 七張原版都沒用到的索引，借給「同色不同類別」的區域
GRID = 160.0     # reconstruct 追蹤輪廓用的 2 倍格邊長


def rng(a, b):
    return list(range(a, b + 1))


def cls(**groups):
    out = {}
    for name, ids in groups.items():
        for k in ids:
            out[k] = name
    return out


# 獠牙上的 186..190 與眼睛反光同索引，框內的改歸獠牙。
FANG_ALIAS = [((17, 57, 25, 69), set(rng(186, 190)), 'fang'), ((39, 58, 48, 70), set(rng(186, 190)), 'fang')]

# 函式庫參數（bg_color、ink、ink2、classes、detail、sigma_*、d0、d1、ao）直接傳給 pilot_build.reconstruct；
# 其餘鍵（OWN_KEYS）由 cfg_for 轉成 pixel_fix／recolor／classes，或交給下方兩個替換函式。
RECON_CFG = {
    72: dict(bg_color=HD_BG, ink={254},
             classes=cls(tan=rng(48, 55) + rng(112, 119)),
             detail=[(20, 38, 46, 58), (60, 12, 80, 42)],
             enclosed_bg=True,
             aa_run=dict(box=(20, 30, 58, 37), dark=set(rng(59, 62)), dark_to=254,
                         light=set(rng(56, 58)), light_to=47)),
    78: dict(bg_color=HD_BG, ink={254},
             classes=cls(horn=rng(112, 119), red=rng(32, 39) + [63]),
             detail=[(14, 30, 30, 40)],
             edge_aa={75, 76, 77}, bridge=set(rng(97, 103))),
    81: dict(bg_color=HD_BG, ink={254},
             classes=cls(horn=rng(112, 119) + [245], red=rng(32, 39) + [63]),
             detail=[(14, 30, 30, 40)],
             edge_aa={75, 76, 77}, bridge=set(rng(72, 79) + rng(97, 103)),
             bridge_skip=[((52, 40, 64, 51), set(rng(72, 79)))]),
    102: dict(bg_color=HD_BG, ink={254},
              classes=cls(fang=rng(24, 29), eye=[103] + rng(104, 111), glint=rng(186, 190)),
              detail=[(14, 24, 28, 34), (44, 24, 62, 34)],
              alias=FANG_ALIAS, fill_holes=254,
              slit_pupil=True),
    103: dict(bg_color=HD_BG, ink={39, 63, 254}, ao=0.12,
              classes=cls(fang=rng(24, 29), eye=[103] + rng(104, 111), glint=rng(186, 190),
                          fur=rng(41, 47) + rng(56, 61) + rng(82, 87)),
              detail=[(12, 24, 28, 34), (42, 24, 60, 34)],
              alias=FANG_ALIAS, fill_holes=39,
              slit_pupil=True),
    108: dict(bg_color=HD_BG, ink={254}, ink2={244}, sigma_w=7.0, d0=20.0, d1=64.0,
              classes=cls(red=rng(32, 39) + [62]),
              detail=[(14, 36, 46, 42)],
              aa_to=[(245, 244, 244, True), (244, 245, 245, False), (244, 254, 111, False)]),
    110: dict(bg_color=HD_BG, ink=set(), sigma_w=6.0, sigma_m=4.0, d0=8.0, d1=32.0,
              classes=cls(body=[254, 102, 103], scale=rng(97, 101), bar=rng(106, 111)),
              detail=[(16, 18, 60, 24)],
              edge_aa={75, 76}),
}
TEX_CFG = {
    72: dict(tan=0.45, skin=0.25, blue=0.3),
    78: dict(teal=0.35, cyan=0.3, horn=0.4),
    81: dict(teal=0.35, cyan=0.3, horn=0.4, blue=0.3),
    102: dict(skin=0.35),
    103: dict(fur=0.3),
    108: dict(graygreen=0.3, cyan=0.35, dark=0.2),
    110: dict(scale=0.2),
}
OWN_KEYS = ('enclosed_bg', 'edge_aa', 'bridge', 'bridge_skip', 'slit_pupil', 'aa_to', 'aa_run', 'alias',
            'fill_holes')
SUMMARY = {
    72: '墨線只取 254（眼罩與輪廓）。48..55 與 112..119 併成頭巾與長髮一類，膚色 42..47 與 56..62，頭髮 76..79。'
        '被墨線圍住的 74 視為露出的底色。眼罩下緣階梯尾端的抗鋸齒格（59..62、56..58）歸併成黑或膚色，'
        '邊緣平滑成一條斜邊。鼻口與耳朵設細節框。',
    78: '墨線只取 254；身體 91..95（預設亮度門檻會把 93..95 當墨線）、血管紋 97..103、角 112..119、'
        '眼 32..39 與 63。輪廓外側的抗鋸齒 75..77 併入底色。斜向血管紋在 2 倍格上橋接轉角，'
        '讓一格寬的細線連成連續的管狀。',
    81: '同 78，血管紋另含藍 72..79（含被墨線圍住的 74）。右側圓環的藍色不橋接，保住圓環的墨線。'
        '角的暗部 245 併入角，與 114..119 連成漸層。',
    102: '墨線只取 254；毛皮 58..63 全作填色（預設亮度門檻會把 60..63 當墨線）。眼 103..111、反光 186..190；'
         '獠牙 24..29 加上獠牙框內的 188、190。直立瞳孔三格改成獨立的黑色填色類別。'
         '四鄰全是墨線的單格填色併入墨線。',
    103: '墨線取 39、63、254（斑點與線稿同為 39）。金 82..87 與膚 41..47、56..61 併成毛皮一類，'
         '交界由色距核與模糊柔化，不走多邊形硬邊。墨線旁壓暗降到 0.12（斑點多，否則整片變髒）。'
         '眼、反光、獠牙、瞳孔同 102。斑點間四鄰全是墨線的單格縫併入斑點。',
    108: '墨線取 254；獨立成線的 244 作第二墨線（細皺紋），245 色塊作填色。244、245 依鄰格分流：'
         '貼 245 的併入 245、貼 254 的改成 111。臉 104..111、角 96..103、眼 32..39 與 62。'
         '類別內模糊收窄（sigma_w 7、d0 20、d1 64）以保留皺摺。',
    110: '不設墨線。身體取 254、102、103 一類，鱗片 97..101 另成一類走多邊形輪廓，'
         '每片鱗是一個平滑的圓角塊，類別內色距核收窄（d0 8、d1 32）保留中央較亮。'
         '兩側橫條 106..111、眼 72..79。輪廓的抗鋸齒 75、76 併入底色。全黑部分不加筆觸。',
}
KNOWN_DIFF = {
    72: ['左側兩條被墨線圍住的底色縫換成新底色後比頭髮亮，讀起來像藍色條塊',
         '頭頂髮絲被墨線切成的小格變成圓角小塊', '嘴與耳內線條偏軟', '眼罩下緣原有的陰影過渡改成乾淨硬邊'],
    78: ['血管紋原版是明暗交錯的像素鏈，成品是連續平滑的管', '身體明暗交界是柔邊，沒有筆觸方向',
         '輪廓外側一格抗鋸齒併入底色，輪廓約小半格'],
    81: ['同 78', '角根附近多條血管紋交會處有幾顆殘留的小圓點', '右側圓環附近的藍色未橋接'],
    102: ['毛皮的單格雜點被模糊成淡淡的明暗起伏，沒有毛流', '右眼左上角一格抗鋸齒併入墨線',
          '眼睛只有約 6x4 格的資訊，瞳孔與反光是放大後的幾何形'],
    103: ['斑點由鋸齒像素團變成圓滑色塊，相鄰斑點的併合方式與原版不完全相同', '8 格斑點間的單格縫被填掉',
          '金色與膚色的交界是柔邊', '頸部右下的色塊較碎'],
    108: ['鼻翼與臉頰的細皺紋網被簡化成較少、較軟的皺摺', '貼黑線的 244 改成 111，眼窩外圈略亮',
          '筆觸紋理在灰綠皮膚上較明顯'],
    110: ['鱗片由網格狀像素變成一片片圓角塊，相連的格子會併成不規則形', '鱗片群外圍是一圈柔光',
          '畫面大半是純黑，與原版相同，沒有補畫原版沒有的五官'],
}
NOTES = {}
BRIDGE = dict(mask=None, count=0)
_nearest2 = pb.nearest2


def nearest2_bridged(g):
    """reconstruct 的 2 倍格。BRIDGE['mask'] 有值時，把只以對角相接的細線接成四連通。

    一格寬的斜向細線（78、81 的血管紋）兩側各有一條墨線，兩條墨線在每個階梯的轉角也以對角相接；
    函式庫的墨線採八連通、填色採四連通，結果是墨線橫切細線，細線斷成一顆顆珠子。
    這裡在 2 倍格上把轉角的兩個半格改判給細線（mask 標出的原版格），墨線仍沿各自一側連續。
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
    """輪廓平滑後，把原本貼在畫面邊界上的點釘回邊界。

    不釘的話，區域在畫面邊界的轉角會往內縮，露出底下的打底色（各類別平均，偏灰）。
    """
    out = _smooth_loop(pts, sigma, comp)
    return [(a[0] if a[0] in (0.0, GRID) else b[0], a[1] if a[1] in (0.0, GRID) else b[1])
            for a, b in zip(pts, out)]


pb.smooth_loop = smooth_loop_pinned


def cfg_for(n, dato):
    cfg = dict(RECON_CFG[n])
    own = {k: cfg.pop(k) for k in OWN_KEYS if k in cfg}
    px = dato.load()
    g = [[px[x, y] for x in range(80)] for y in range(80)]
    seen = pb.border_bg(g, 74)
    fix = {}
    note = {}
    if own.get('enclosed_bg'):
        # 72：髮束與長髮之間、被墨線圍住的索引 74 是露出的底色（頭髮只用 76..79），一併換成新底色。
        for y in range(80):
            for x in range(80):
                if g[y][x] == 74 and not seen[y][x]:
                    fix[(x, y)] = BG
        note['enclosed_bg_pixels'] = len(fix)
    if own.get('edge_aa'):
        # 輪廓外側的抗鋸齒格（底色到墨線之間的暗藍）併入底色，否則會沿輪廓排成一串藍點。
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
        # 貓眼的直立瞳孔：上下是 254、中間是 103。三格改成獨立的填色類別（黑），
        # 不走墨線：墨線會變細，兩側的反光會長進瞳孔的位置，瞳孔就看不見了。
        got = [(x, y) for y in range(1, 79) for x in range(80)
               if g[y][x] == 103 and g[y - 1][x] == 254 and g[y + 1][x] == 254]
        for x, y in got:
            for dy in (-1, 0, 1):
                fix[(x, y + dy)] = PUPIL
        cfg['recolor'] = dict(cfg.get('recolor', {}))
        cfg['recolor'][PUPIL] = (0, 0, 0)
        cfg['classes'] = dict(cfg['classes'])
        cfg['classes'][PUPIL] = 'pupil'
        note['slit_pupil_centers'] = sorted(got)
    if own.get('alias'):
        # 同一個索引在不同部位屬於不同類別時（獠牙的反光與眼睛的反光），借用空索引分開歸類。
        used = {v for row in g for v in row}
        pool = [k for k in ALIAS_POOL if k not in used]
        pal = dato.getpalette()
        amap = {}
        cfg['classes'] = dict(cfg['classes'])
        cfg['recolor'] = dict(cfg.get('recolor', {}))
        n_alias = 0
        for (x0, y0, x1, y1), ids, name in own['alias']:
            for y in range(y0, y1):
                for x in range(x0, x1):
                    v = g[y][x]
                    if v in ids:
                        if (v, name) not in amap:
                            amap[(v, name)] = pool.pop(0)
                            cfg['recolor'][amap[(v, name)]] = tuple(pal[v * 3:v * 3 + 3])
                            cfg['classes'][amap[(v, name)]] = name
                        fix[(x, y)] = amap[(v, name)]
                        n_alias += 1
        note['alias_pixels'] = n_alias
    if own.get('fill_holes') is not None:
        # 四鄰全是墨線的單格填色（墨線轉角的抗鋸齒、斑點間的單格縫）會變成一顆圓點，併入墨線。
        ink = cfg['ink']
        got = [(x, y) for y in range(1, 79) for x in range(1, 79) if g[y][x] not in ink and all(
            g[y + dy][x + dx] in ink for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)))]
        for q in got:
            fix[q] = own['fill_holes']
        note['fill_holes_pixels'] = len(got)
    if own.get('aa_run'):
        # 72：眼罩下緣每個階梯尾端的 61、59、58 是手工抗鋸齒（黑到膚色的過渡），不是陰影色塊。
        # 照覆蓋率二分：偏黑的併入墨線，緊鄰的偏亮格併入膚色；輪廓平滑後成為一條乾淨的斜邊。
        a = own['aa_run']
        x0, y0, x1, y1 = a['box']
        dark = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if g[y][x] in a['dark']]
        ds = set(dark)
        light = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if g[y][x] in a['light'] and any(
            (x + dx, y + dy) in ds for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)))]
        for q in dark:
            fix[q] = a['dark_to']
        for q in light:
            fix[q] = a['light_to']
        note['aa_run_pixels'] = dict(dark=len(dark), light=len(light))
    if own.get('aa_to'):
        # 108 的 244／245 有三種身分，依鄰格分開（規則依序套用，後面的規則看得到前面的結果）：
        #   孤立在 244 裡的 245 併回 244；緊貼 245 色塊的 244 是色塊的抗鋸齒，併入 245；
        #   緊貼黑色墨線的 244 是墨線的抗鋸齒，改成同色調的填色 111（否則兩種墨線各自變細後，
        #   中間會露出一圈底下的亮色）。剩下獨立成線的 244 才當第二墨線（細皺紋）。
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
        skip = own.get('bridge_skip', [])
        BRIDGE['mask'] = [[(fix.get((x, y), g[y][x]) in own['bridge']) and not seen[y][x]
                           and not any(x0 <= x < x1 and y0 <= y < y1 and g[y][x] in ids
                                       for (x0, y0, x1, y1), ids in skip)
                           for x in range(80)] for y in range(80)]
    NOTES[n] = note
    return cfg


def build(n, dato, tex):
    r = pb.reconstruct(dato, cfg_for(n, dato))
    if BRIDGE['mask'] is not None:
        NOTES[n]['bridged_corners'] = BRIDGE['count']
    print(n, NOTES[n], flush=True)
    im = pb.finish_recon(r, tex, TEX_CFG[n])
    return im, r


def preview(n, dato, im):
    sheet = Image.new('RGB', (1288, 644), (24, 24, 28))
    sheet.paste(dato.convert('RGB').resize((640, 640), Image.NEAREST), (2, 2))
    sheet.paste(im.resize((640, 640), Image.LANCZOS), (646, 2))
    os.makedirs(os.path.join(OUT, 'work'), exist_ok=True)
    sheet.save(os.path.join(OUT, 'work', 'prev-%03d.png' % n))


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
    dato = {n: Image.open(pb.ORIG % n) for n in todo}
    results, infos = {}, {}
    for n in todo:
        im, r = build(n, dato[n], tex)
        assert im.mode == 'RGB' and im.size == (pb.SIZE, pb.SIZE), (n, im.mode, im.size)
        name = 'speaker-%03d-master.png' % n
        im.save(os.path.join(OUT, name), optimize=True)
        results[n] = im
        infos[name] = dict(speaker=n, method='原版重建', source='DATO_%03d_m0.png' % n, summary=SUMMARY[n],
                           known_differences=KNOWN_DIFF[n], recon=r['info'], texture=TEX_CFG[n],
                           pixel_rules=NOTES.get(n, {}))
        if args:
            preview(n, dato[n], im)
            print(name, pb.sha256_file(os.path.join(OUT, name)))
    if args:
        return
    rows = [[('speaker %03d  DATO_%03d x5 nearest' % (n, n), dato[n], 'nearest'),
             ('master (rebuilt from DATO)', results[n], 'hd'),
             ('master at 80x80, x5 nearest', results[n], 'small')] for n in todo]
    cmp_path = os.path.join(OUT, 'compare.png')
    make_compare(rows).save(cmp_path, optimize=True)

    host_orig = 'remake/generated-assets/fd2-original-b97caf22/portraits/'
    host_proto = '../fd2-assets-private/packs/fd2-modern-handpainted-a/'
    receipt = dict(
        schema='fd2-hd-portrait-batch-receipt-v1',
        date='2026-12-10',
        batch='N2',
        subject='說話者 72、78、81、102、103、108、110 的 HD 對白頭像母稿（#320，NPC／敵將，全部原版重建）',
        issue='https://github.com/wicanr2/fd2_re/issues/320',
        generative_model=None,
        tool=dict(program='build_n2.py', library='pilot_build.py', image='fd2-assets-local:20261209',
                  python=sys.version.split()[0], pillow=Image.__version__, deterministic=True, network='none',
                  library_mount='/tool（掛到 /lib 會蓋掉映像的動態載入器）'),
        method='pilot_build.reconstruct 與 finish_recon 的原版重建：80x80 調色盤圖分成填色類別與墨線，'
               '輪廓追蹤後沿輪廓平滑成多邊形，類別內以色距核加模糊做漸層，墨線變細後疊上，'
               '加 captain116 母稿面甲平面的筆觸紋理，底色換成 HD 母稿的藍 (10,46,130)。',
        batch_changes=[
            'pilot_build.nearest2 換成 nearest2_bridged：指定索引的斜向細線在 2 倍格上橋接轉角（只用於 78、81）',
            'pilot_build.smooth_loop 換成 smooth_loop_pinned：貼在畫面邊界上的輪廓點平滑後釘回邊界（七張都用）',
            '其餘調整都經 reconstruct 既有的 pixel_fix、recolor、classes、ink、ink2 參數進入，逐張規則見 details',
        ],
        inputs=[entry(pb.ORIG % n, host_orig + 'DATO_%03d_m0.png' % n) for n in todo]
        + [entry(pb.PROTO + pb.HD_CAPTAIN, host_proto + pb.HD_CAPTAIN)],
        outputs=[entry(os.path.join(OUT, 'speaker-%03d-master.png' % n), 'speaker-%03d-master.png' % n) for n in todo]
        + [entry(cmp_path, 'compare.png')],
        program_files=[entry(os.path.abspath(__file__), 'build_n2.py'),
                       entry(os.path.abspath(pb.__file__), 'pilot_build.py')],
        details=infos,
        status='候選母稿，未登錄 catalog，未同步私人素材庫，未進版控',
    )
    with open(os.path.join(OUT, 'receipt.json'), 'w', encoding='utf-8') as fh:
        json.dump(receipt, fh, ensure_ascii=False, indent=2, sort_keys=True, default=jsonable)
        fh.write('\n')
    for e in receipt['outputs']:
        print(e['path'], e['bytes'], e['sha256'])


if __name__ == '__main__':
    main()

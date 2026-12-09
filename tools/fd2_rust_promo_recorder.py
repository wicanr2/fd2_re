#!/usr/bin/env python3
"""以 Rust 版離線錄影程式 `fd2_record` 錄推廣片的遊戲畫面（2026-12-09，v.2.0.0 推廣片重錄）。

只在 Docker 內執行（`fd2-promo-local`，有 ffmpeg）。錄影程式逐顯示幀推進遊戲，這裡依輸入稽核紀錄
（`FD2_INPUT_AUDIT_LOG`，每個 Update 一列）判斷狀態再送鍵，不依牆鐘；同一份輸入會得到同一段畫面。

輸出目錄：
- `video.mkv`：60 fps、1920×1200，每個顯示幀一格（擷取時）。
- `audio/bgm.s16le`、`audio/sfx.s16le`：與擷取幀對齊的 44.1 kHz 雙聲道音軌；`audio/audio-events.jsonl`。
- `marks.jsonl`：場景標記（擷取幀序號，除以 60 就是影片秒數）。
- `operations.jsonl`：每次送鍵（顯示幀、擷取幀序號、鍵）。
- `stills/*.ppm`：靜態擷取。
- `input-audit.jsonl`：遊戲的輸入稽核紀錄。
- `receipt.json`：錄影程式與驅動的雜湊、環境、狀態注入與結果。
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

WIDTH, HEIGHT, FPS = 1920, 1200, 60


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as stream:
        for block in iter(lambda: stream.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


class GameError(RuntimeError):
    """遊戲本身回報的錯誤（審計記錄的 `error` 欄）。"""


class Session:
    """一次遊戲執行：錄影程式、ffmpeg 與狀態追蹤。"""

    def __init__(self, recorder, out, env, crf=12):
        self.out = out
        self.mark_labels, self.truncated = [], None
        out.mkdir(parents=True, exist_ok=False)
        (out / 'stills').mkdir()
        self.audit_path = out / 'input-audit.jsonl'
        fifo = out / 'frames.fifo'
        os.mkfifo(fifo)
        self.ffmpeg = subprocess.Popen(
            ['ffmpeg', '-loglevel', 'error', '-nostdin', '-f', 'rawvideo', '-pix_fmt', 'rgb24',
             '-s', f'{WIDTH}x{HEIGHT}', '-r', str(FPS), '-i', str(fifo),
             '-c:v', 'libx264', '-preset', 'veryfast', '-crf', str(crf), '-pix_fmt', 'yuv420p',
             str(out / 'video.mkv')])
        full_env = dict(os.environ)
        full_env.update(env)
        full_env['FD2_INPUT_AUDIT_LOG'] = str(self.audit_path)
        full_env['FD2_INPUT_AUDIT_INTERVAL'] = '1'
        self.log = (out / 'recorder.log').open('w')
        self.proc = subprocess.Popen([str(recorder), str(fifo), str(out / 'audio')], env=full_env,
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log, text=True)
        self.audit = None
        self.state = {}
        self.reply = {}
        self.capturing = True
        self.marks = (out / 'marks.jsonl').open('w')
        self.frames = (out / 'frames.jsonl').open('w')
        self.ops = (out / 'operations.jsonl').open('w')

    def _send(self, command):
        self.proc.stdin.write(json.dumps(command) + '\n')
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        if not line:
            raise RuntimeError('錄影程式已結束，請查 recorder.log')
        reply = json.loads(line)
        if 'error' in reply:
            raise RuntimeError('錄影程式：' + reply['error'])
        return reply

    def _read_audit(self):
        if self.audit is None:
            if not self.audit_path.exists():
                return
            self.audit = self.audit_path.open()
        for line in self.audit:
            if line.endswith('\n'):
                self.state = json.loads(line)
            else:
                # 寫到一半的列：退回讀取位置，下次再讀。
                self.audit.seek(self.audit.tell() - len(line.encode()))
                break

    def frame(self, keys=(), capture=None, updates=None, cursor=None, mouse_left=False):
        command = {'keys': list(keys), 'capture': self.capturing if capture is None else capture}
        if cursor is not None:
            command['cursor'] = list(cursor)
            command['mouse_left'] = mouse_left
        if updates is not None:
            command['updates'] = updates
        self.reply = self._send(command)
        self.frames.write(json.dumps(self.reply) + '\n')
        if self.reply.get('terminated'):
            raise RuntimeError('遊戲結束')
        self._read_audit()
        if self.state.get('error'):
            raise GameError('遊戲錯誤：' + str(self.state['error']))
        return self.state

    def idle(self, frames):
        for _ in range(frames):
            self.frame()

    def press(self, key, hold=3, after=1):
        self.ops.write(json.dumps({'frame': self.reply.get('frame'), 'captured': self.reply.get('captured'),
                                   'key': key, 'hold': hold}) + '\n')
        for _ in range(hold):
            self.frame([key])
        for _ in range(after):
            self.frame()

    def click(self, x, y, hover=40, hold=3, after=20):
        """把滑鼠移到 640×400 邏輯座標 (x, y)，停 `hover` 幀後按左鍵 `hold` 幀再放開，最後把滑鼠移出視窗。"""
        self.ops.write(json.dumps({'frame': self.reply.get('frame'), 'captured': self.reply.get('captured'),
                                   'click': [x, y], 'hold': hold}) + '\n')
        for _ in range(hover):
            self.frame(cursor=(x, y))
        for _ in range(hold):
            self.frame(cursor=(x, y), mouse_left=True)
        for _ in range(after):
            self.frame(cursor=(x, y))

    def wait(self, predicate, limit, label):
        for _ in range(limit):
            if predicate(self.state):
                return self.state
            self.frame()
        if predicate(self.state):
            return self.state
        summary = {k: v for k, v in self.state.items() if not k.startswith('hd_world') and k != 'units'}
        raise TimeoutError(f'{label}：{limit} 幀內沒有達成，最後狀態 {json.dumps(summary, ensure_ascii=False)[:1500]}')

    def mark(self, label, **extra):
        row = {'label': label, 'captured': self.reply.get('captured', 0), 'frame': self.reply.get('frame'),
               'game_frame': self.reply.get('game_frame'), 'node': self.state.get('node'),
               'title_phase': self.state.get('title_phase'), 'hd_theme': self.state.get('hd_theme'),
               'interface_mode': self.state.get('interface_mode'), **extra}
        self.mark_labels.append(label)
        self.marks.write(json.dumps(row, ensure_ascii=False) + '\n')
        self.marks.flush()
        print('mark', json.dumps(row, ensure_ascii=False), flush=True)
        return row

    def still(self, name):
        path = self.out / 'stills' / f'{name}.ppm'
        self._send({'still': str(path)})
        self.mark('still:' + name)
        return path

    def close(self):
        try:
            self._send({'quit': True})
        except (RuntimeError, BrokenPipeError, json.JSONDecodeError):
            pass
        for stream in (self.marks, self.ops, self.frames):
            stream.close()
        try:
            self.proc.stdin.close()
        except BrokenPipeError:
            pass
        code = self.proc.wait(timeout=120)
        ffmpeg = self.ffmpeg.wait(timeout=600)
        self.log.close()
        return code, ffmpeg



# Rust 版的美術與介面切換只在工具列（使用者 2026-11-22 定案，F2／F11 不再是快捷鍵）。
# 鈕的中心 x 取自 `player_toolbar.rs` 的 `BUTTONS`；工具列收起時只有上緣 4 點，先停在 y=2 讓它展開再點 y=12。
TOOLBAR_X = {'original': 29, 'hd': 79, 'interface': 153}


def toolbar_click(session, button, after=20):
    x = TOOLBAR_X[button]
    session.ops.write(json.dumps({'frame': session.reply.get('frame'), 'toolbar': button}) + '\n')
    for _ in range(20):
        session.frame(cursor=(x, 2))
    session.click(x, 12, hover=12, after=after)


def dialogue_text_settled(session, frames=20):
    """對白文字停止前進 `frames` 幀（逐字顯示完畢）。"""
    previous, stable = None, 0
    for _ in range(4000):
        s = session.state
        key = (s.get('dialogue_speaker'), s.get('dialogue_progress'), s.get('dialogue_phase'))
        stable = stable + 1 if key == previous else 0
        previous = key
        if stable >= frames:
            return
        session.frame()
    raise TimeoutError('對白沒有停下')


def advance_dialogues_until(session, predicate, limit, label, read_frames=40):
    """一般玩家速度推進對白：每句顯示完再停 `read_frames` 幀後按 Enter，直到 `predicate` 成立。"""
    for _ in range(limit):
        s = session.state
        if s.get('error'):
            raise RuntimeError(s['error'])
        if predicate(s):
            return s
        if s.get('dialogues') and s.get('dialogue_phase') == 0:
            dialogue_text_settled(session)
            if predicate(session.state):
                return session.state
            session.idle(read_frames)
            session.press('Enter')
        else:
            session.frame()
    raise TimeoutError(label)


def scene_opening(session, args):
    """標題開場（HD）、開始選單、皇城對白四組切換、第一關站位、F5 存檔、地圖原版／HD 切換。"""
    s = session.wait(lambda s: bool(s.get('title_phase')), 3600, '等標題')
    session.mark('opening-first-observation')
    session.wait(lambda s: s.get('title_phase') == 'menu', 60 * 300, '開場播到選單')
    session.mark('opening-menu-reached')
    session.wait(lambda s: s.get('hd_text_runs', 0) == 6, 600, 'HD 選單文字')
    session.idle(120)
    session.still('start-menu')
    session.mark('start-menu')
    session.idle(180)
    assert session.state.get('title_selection') == 0, session.state.get('title_selection')
    session.press('Enter')
    session.mark('start-pressed')
    session.idle(120)
    # 序章對白推進不入片，只錄皇城切換。
    session.capturing = False
    session.wait(lambda s: not s.get('title_phase'), 600, '離開標題')
    advance_dialogues_until(session, lambda s: s.get('dialogue_speaker') == 48 and s.get('dialogue_phase') == 0,
                            60 * 600, '序章到父王對話')
    dialogue_text_settled(session, 60)
    session.capturing = True
    session.idle(30)
    initial = {k: session.state.get(k) for k in ('node', 'dialogue_speaker', 'dialogue_progress', 'dialogue_phase')}
    for label, keys, art, ui in (
        ('royal-hd-hd', (), True, 'hd'),
        ('royal-original-hd', ('original',), False, 'hd'),
        ('royal-original-original', ('interface',), False, 'original'),
        ('royal-hd-original', ('hd',), True, 'original'),
        ('royal-hd-hd-restored', ('interface',), True, 'hd'),
    ):
        for name in keys:
            toolbar_click(session, name)
        session.wait(lambda s: s.get('hd_theme') is art and s.get('interface_mode') == ui, 600, label)
        session.wait(lambda s: bool(s.get('hd_gold_dialogue_rects')) == (ui == 'hd'), 600, label + ' 對話框')
        session.mark(label)
        # 原分鏡 20 秒放五種組合：每段停 3 秒（含擷取），加上工具列展開與點擊約 0.9 秒。
        session.idle(120)
        now = {k: session.state.get(k) for k in initial}
        assert now == initial, (now, initial)
        session.still(label)
        session.idle(60)
    session.mark('royal-dialogue-advance')
    session.capturing = False
    advance_dialogues_until(session, lambda s: s.get('node') == 'battle_ch01', 60 * 900, '序章到第一關')
    # 第一關從進場開始錄，部署幕要拍得到我方就位。
    session.capturing = True
    session.mark('battle-ch01-entered')
    advance_dialogues_until(session, lambda s: s.get('node') == 'battle_ch01' and not s.get('dialogues'),
                            60 * 900, '第一關開場對白')
    session.wait(lambda s: s.get('node') == 'battle_ch01' and not s.get('dialogues') and not any(
        s.get(k) for k in ('walking', 'transient_ui', 'banner', 'ai_busy', 'native_full_dac_black',
                           'native_map_dac_black')), 60 * 180, '第一關站位')
    if session.state.get('move_preview'):
        # 序章最後一次 Enter 可能落到戰場、開了移動預覽；這時 F5 不存檔，先照一般操作取消。
        press_quiet(session, 'Escape')
        session.wait(lambda s: not s.get('move_preview'), 120, '取消移動預覽')
        session.idle(30)
    session.capturing = True
    allies = [u for u in session.state['units'] if u['camp'] == 0 and u['on_field']]
    assert {u['native_identity'] for u in allies} == {0, 4, 9, 30}, allies
    deployed = session.mark('first-battle-deployed')
    session.idle(60)
    session.still('first-battle-deployed')
    # 部署幕（原分鏡 10 秒）：照一般操作看起始角色的移動範圍，再按 Z 依序選取在場伙伴一輪、
    # 各看一次移動範圍，回到起始角色。待機的地圖沒有動態；只換游標框與頭像的變化太小，
    # 放大加框與壓縮後低於凍結檢查門檻，移動範圍覆蓋大片地圖才夠明顯。
    start = [[u['x'], u['y']] for u in own_units(session.state) if [u['x'], u['y']] == session.state['cursor']]
    assert len(start) == 1, ('部署後游標要停在我方角色上', session.state['cursor'])
    session.wait(lambda s: not busy(s), 600, '部署後畫面靜止')

    def show_range():
        press_quiet(session, 'Enter')
        session.wait(lambda s: s.get('move_preview'), 120, '顯示移動範圍')
        session.idle(45)
        press_quiet(session, 'Escape')
        session.wait(lambda s: not s.get('move_preview'), 120, '收起移動範圍')

    session.idle(10)
    show_range()
    session.mark('first-battle-range', index=-1, cursor=list(session.state['cursor']))
    # Z 從名單第一位開始選；選到游標下的同一人時畫面不變，立即再按，不算一次換人。
    moves = 0
    for _ in range(3 * len(allies)):
        session.idle(40)
        before = list(session.state['cursor'])
        press_quiet(session, 'Z')
        session.wait(lambda s: not s.get('player_focus'), 600, '選人')
        if session.state['cursor'] == before:
            continue
        session.mark('first-battle-cycle', index=moves, cursor=list(session.state['cursor']))
        moves += 1
        if moves == len(allies):
            break
        session.idle(40)
        show_range()
    assert moves == len(allies) and session.state['cursor'] == start[0], ('部署幕換人', moves, session.state['cursor'])
    while session.reply.get('captured', 0) < deployed['captured'] + 630:
        session.frame()
    # 地圖：原版／HD 美術與介面切換，四次點擊後回到 HD 美術與 HD 介面。
    session.mark('map-switch-start')
    for name in ('interface', 'original', 'hd', 'interface'):
        toolbar_click(session, name, after=110)
    session.mark('map-switch-end')
    assert session.state.get('hd_theme') is True and session.state.get('interface_mode') == 'hd'
    # 存檔排在兩幕之後，F5 的存檔提示不進任何剪輯窗口。
    session.idle(60)
    session.press('F5')
    save = Path(args.xdg) / 'fd2_re' / 'fd2_save.json'
    session.wait(lambda s: save.is_file(), 600, 'F5 存檔')
    session.idle(60)
    session.mark('first-battle-saved', save_sha256=digest(save))


def own_units(state):
    return [u for u in state['units'] if u['camp'] == 0 and u['on_field'] and u['hp'] > 0]


def press_quiet(session, key, settle=6):
    """選單與游標操作：短按後停幾幀讓畫面跟上。"""
    session.press(key, hold=2, after=settle)


def move_cursor(session, destination):
    for axis, (minus, plus) in ((0, ('ArrowLeft', 'ArrowRight')), (1, ('ArrowUp', 'ArrowDown'))):
        for _ in range(64):
            current = session.state['cursor']
            if current[axis] == destination[axis]:
                break
            press_quiet(session, plus if destination[axis] > current[axis] else minus)
    assert session.state['cursor'] == list(destination), (session.state['cursor'], destination)


def focus_own(session, identity):
    """以 Z 依序選我方在場單位，直到游標停在指定原生角色上。"""
    if session.state.get('move_preview'):
        # 移動範圍開著時 Z 不換人；先取消。
        press_quiet(session, 'Escape')
        session.wait(lambda s: not s.get('move_preview'), 120, '取消移動範圍')
    for _ in range(40):
        matches = [u for u in own_units(session.state) if u['native_identity'] == identity]
        assert len(matches) == 1, ('指定原生角色必須唯一且在場', identity)
        unit = matches[0]
        if session.state['cursor'] == [unit['x'], unit['y']]:
            return unit
        press_quiet(session, 'Z')
        session.wait(lambda s: not s.get('player_focus'), 600, '選人')
    raise AssertionError('Z 循環沒有選到指定角色')


def busy(state):
    return any(state.get(k) for k in ('ai_busy', 'battle_event', 'dialogues', 'banner_t', 'battle_scene',
                                       'command_scene', 'class_ui_job', 'system_end_turn_confirm', 'walking'))


def end_turn(session, node):
    state = session.state
    occupied = {(u['x'], u['y']) for u in state['units'] if u['on_field'] and u['hp'] > 0}
    grid = json.loads(Path(f'/assets/maps/map{int(node[-2:]) - 1}/map.json').read_text())
    cursor = state['cursor']
    empty = min(([x, y] for y in range(grid['h']) for x in range(grid['w']) if (x, y) not in occupied),
                key=lambda p: (abs(p[0] - cursor[0]) + abs(p[1] - cursor[1]), p))
    move_cursor(session, empty)
    press_quiet(session, 'Enter')
    session.wait(lambda s: s.get('ring') and s.get('ring_phase') == 'open', 600, '系統環')
    press_quiet(session, 'ArrowDown')
    press_quiet(session, 'Enter')
    session.wait(lambda s: s.get('system_end_turn_confirm') and not s.get('class_ui_job'), 600, '結束回合確認')
    press_quiet(session, 'Enter')
    before = (state['native_round'], state['turn'])
    for _ in range(60 * 600):
        s = session.state
        if s.get('title_phase'):
            raise RuntimeError('敵方回合後回到標題')
        if s['native_round'] > before[0] and s['turn'] > before[1] and not busy(s):
            return
        if s.get('dialogues') and s.get('dialogue_phase') == 0:
            dialogue_text_settled(session)
            session.idle(30)
            # 對白可能已自己收掉；這時再按 Enter 會落在下一回合自動聚焦的角色上，開出移動範圍。
            if session.state.get('dialogues'):
                session.press('Enter')
        else:
            session.frame()
    raise TimeoutError('敵方回合沒有結束')


def clear_load_notice(session, identity):
    """讀檔後底部的「已讀檔」提示要等玩家下一個取消動作才清掉：選取指定角色再按 Escape 取消。"""
    focus_own(session, identity)
    session.idle(10)
    press_quiet(session, 'Enter')
    session.wait(lambda s: s.get('move_preview') is True, 600, '移動範圍')
    session.idle(10)
    press_quiet(session, 'Escape')
    session.wait(lambda s: not s.get('move_preview') and not s.get('selected'), 600, '取消選取')
    session.idle(10)
    session.mark('load-notice-cleared', identity=identity)


def attack(session, identity, node, command=None, approach_rounds=0, advance_route=(), original_art=False,
           spells=None, confirm_idle=30):
    """照一般玩家操作讓指定角色接敵並攻擊（或施放指令），只在攻擊前後擷取。回傳攻擊場景的標記。"""
    session.capturing = False
    clear_load_notice(session, identity)
    for approach in range(approach_rounds + 1):
        attacker = focus_own(session, identity)
        session.idle(10)
        press_quiet(session, 'Enter')
        state = session.wait(lambda s: s.get('move_preview') is True, 600, '移動範圍')
        occupied = {(u['x'], u['y']) for u in state['units'] if u['on_field'] and u['hp'] > 0}
        enemies = [u for u in state['units'] if u['camp'] == 2 and u['on_field'] and u['hp'] > 0]
        minimum, maximum = attacker.get('attack_min') or 1, attacker.get('attack_max') or 1
        if command is not None:
            assert command in (attacker.get('command_ids') or []), ('角色沒有這個指令', command, attacker)
            record = next(r for r in spells if r['id'] == command)
            assert attacker['mp'] >= record['mp'], 'MP 不足'
            maximum = 4 if command == 30 else record['range'] if command == 29 else record['dist']
            minimum = 1
            origin = state['cursor']
            # 移動後不能施法（0x18A5F），只在原地施放。
            choices = [(0, origin, t) for t in enemies
                       if minimum <= abs(origin[0] - t['x']) + abs(origin[1] - t['y']) <= maximum
                       and (command != 30 or origin[0] == t['x'] or origin[1] == t['y'])]
        else:
            choices = [(abs(c[0] - state['cursor'][0]) + abs(c[1] - state['cursor'][1]), c, t)
                       for t in enemies for c in state.get('move_reachable', [])
                       if (tuple(c) not in occupied or c == state['cursor'])
                       and minimum <= abs(c[0] - t['x']) + abs(c[1] - t['y']) <= maximum]
        if choices and approach >= len(advance_route):
            break
        assert approach < approach_rounds, '接敵回合數用完仍沒有射程內的目標'
        cells = [c for c in state.get('move_reachable', []) if tuple(c) not in occupied or c == state['cursor']]
        if approach < len(advance_route):
            cell = list(advance_route[approach])
            assert cell in cells, ('指定進軍格不在可達範圍', cell)
        else:
            cell = min(cells, key=lambda c: (min(abs(c[0] - e['x']) + abs(c[1] - e['y']) for e in enemies), c[1], c[0]))
        move_cursor(session, cell)
        press_quiet(session, 'Enter')
        session.wait(lambda s: s.get('ring') and not s.get('walking') and s.get('ring_phase') == 'open', 1200, '移動後指令環')
        press_quiet(session, 'ArrowDown')
        press_quiet(session, 'Enter')
        session.wait(lambda s: not s.get('ring') and not s.get('class_ui_job') and not s.get('move_preview'), 600, '待機')
        end_turn(session, node)
    _, cell, target = min(choices, key=lambda v: (v[0], v[1][1], v[1][0]))
    session.capturing = True
    session.mark('attack-approach', target=target['native_identity'], cell=cell)
    move_cursor(session, cell)
    press_quiet(session, 'Enter')
    session.wait(lambda s: s.get('ring') and not s.get('walking') and s.get('ring_phase') == 'open', 1200, '攻擊指令環')
    session.idle(30)
    if command is not None:
        press_quiet(session, 'ArrowLeft')
        press_quiet(session, 'Enter')
        session.wait(lambda s: s.get('command_grid') and s.get('command_selection') == 0, 600, '指令表')
        index = attacker['command_ids'].index(command)
        for _ in range(index):
            press_quiet(session, 'ArrowDown')
        session.wait(lambda s: s.get('command_selection') == index, 120, '指令選擇')
        session.idle(20)
        press_quiet(session, 'Enter')
        session.wait(lambda s: s.get('command_targeting') and s.get('command_target_id') == command, 600, '指令目標')
        destination = cell if command == 29 else [target['x'], target['y']]
        move_cursor(session, destination)
        assert destination in session.state.get('command_target_cells', []), '目標格不在正式範圍'
        scene_key = 'command_scene'
    else:
        press_quiet(session, 'Enter')
        session.wait(lambda s: not s.get('ring'), 600, '攻擊目標選擇')
        move_cursor(session, [target['x'], target['y']])
        scene_key = 'battle_scene'
    if original_art:
        toolbar_click(session, 'original')
        session.wait(lambda s: s.get('hd_theme') is False, 600, '切原版美術')
        if session.state.get('interface_mode') == 'hd':
            toolbar_click(session, 'interface')
            session.wait(lambda s: s.get('interface_mode') == 'original', 600, '切原版介面')
    session.idle(confirm_idle)
    session.mark('attack-confirm')
    session.press('Enter')
    session.wait(lambda s: s.get(scene_key) is True, 1200, '進入攻擊場景')
    start = session.mark('scene-start', scene=scene_key)
    session.wait(lambda s: not s.get(scene_key), 60 * 120, '攻擊場景結束')
    end = session.mark('scene-end', scene=scene_key)
    # 收尾 4 秒：演出很短的幕（悠妮的魔法只有 66 幀）要靠收尾補足分鏡長度，起點才能避開讀檔提示。
    session.idle(240)
    session.mark('after-scene')
    return start, end


def load_from_title(session, node):
    """略過開場（Escape），在標題選單選 LOAD 讀 XDG 存檔，直到進入指定節點。"""
    session.capturing = False
    for _ in range(60 * 300):
        if session.state.get('title_phase') == 'menu':
            break
        session.press('Escape', hold=2, after=20)
    session.wait(lambda s: s.get('title_phase') == 'menu' and s.get('hd_text_runs', 0) == 6, 1200, '標題選單')
    session.idle(30)
    press_quiet(session, 'ArrowDown', 20)
    session.wait(lambda s: s.get('title_selection') == 1, 120, '選 LOAD')
    for _ in range(12):
        press_quiet(session, 'Enter', 40)
        if session.state.get('node') == node and not session.state.get('title_phase'):
            break
    session.wait(lambda s: s.get('node') == node and not s.get('title_phase') and not busy(s), 60 * 60, '讀檔進場')
    session.idle(60)
    session.mark('loaded', node=node)


def battle_scene_factory(identity, node, known_issue=None, **options):
    """`known_issue=(工單, 錯誤訊息片段)`：攻擊演出開始後若遊戲回報這個已登錄的錯誤，記成截斷（`scene-terminated`），
    收據照實寫明；剪輯只能取截斷點之前的畫面。演出開始前出現仍算失敗。"""
    def scene(session, args):
        load_from_title(session, node)
        spells = json.loads(Path('/assets/spells.json').read_text())
        try:
            attack(session, identity, node, spells=spells, **options)
        except GameError as exc:
            if not (known_issue and known_issue[1] in str(exc) and 'scene-start' in session.mark_labels):
                raise
            session.truncated = dict(issue=known_issue[0], error=str(exc))
            session.mark('scene-terminated', issue=known_issue[0], error=str(exc))
    return scene


def scene_smoke(session, args):
    """量測速度：開場前 600 幀全擷取，中途存一張靜態圖。"""
    import time
    started = time.monotonic()
    session.idle(300)
    session.still('smoke-300')
    session.idle(300)
    session.mark('smoke-end', seconds=time.monotonic() - started)


def balance_state(session):
    return session.state.get('balance_editor') or {}


def scene_balance(session, args):
    """第一關讀檔後以工具列「能力」鈕開啟能力設定：三頁提醒與四個分頁的靜態擷取（不套用）。"""
    load_from_title(session, 'battle_ch01')
    session.capturing = False
    clear_load_notice(session, 0)
    session.idle(30)
    for _ in range(30):
        session.frame(cursor=(597, 2))
    session.click(597, 12)
    session.wait(lambda s: (s.get('balance_editor') or {}).get('open'), 120, '能力設定開啟')
    for n in range(3):
        session.idle(30)
        session.still(f'balance-warning-{n}')
        session.click(440, 266)
        session.wait(lambda s, n=n: (s.get('balance_editor') or {}).get('ack') == n + 1, 120, f'提醒第 {n + 1} 頁')
    session.idle(30)
    session.still('balance-abilities')
    session.click(124 + 130, 88)
    session.wait(lambda s: balance_state(session).get('tab') == 1, 120, '升級成長頁')
    session.idle(30)
    session.still('balance-growth')
    session.click(124 + 260, 88)
    session.wait(lambda s: balance_state(session).get('tab') == 2, 120, '特技命中頁')
    for _ in range(40):
        if balance_state(session).get('identity') == 9:
            break
        session.click(416, 120, hover=10)
    assert balance_state(session).get('identity') == 9, balance_state(session)
    for _ in range(200):
        value = balance_state(session)['values'][0]
        if value == 100:
            break
        session.click(550 if value < 100 else 410, 191, hover=6, after=6)
    session.idle(30)
    session.still('balance-yuni-hit-100')
    session.click(124 + 390, 88)
    session.wait(lambda s: balance_state(session).get('tab') == 3, 120, '敵人強度頁')
    for _ in range(200):
        value = balance_state(session)['values'][0]
        if value == 120:
            break
        session.click(550 if value < 120 else 410, 191, hover=6, after=6)
    session.idle(30)
    session.still('balance-enemy-120')
    session.mark('balance-values', state=balance_state(session))
    session.press('Escape')
    session.wait(lambda s: not (s.get('balance_editor') or {}).get('open'), 120, '關閉能力設定')


def scene_sky_key(session, args):
    """第 21 章戰後「天空之鑰完成」演出（原版 0x242c9）。

    存檔由 `promo_chapter21_sky_key_source` 測試建出（建構進度：六件材料、敵軍只剩一名且 HP 1，收據在存檔旁）。
    這裡照一般操作：標題 LOAD、讓收據指定的角色接敵攻擊，再以一般速度推進勝利、戰後對白與材料配對，
    直到天空之鑰節點結束。"""
    receipt = json.loads((args.load_save.parent / 'receipt.json').read_text())
    battle, crafted = 'battle_ch21', 'story_ch21_post_sky_key_crafted'
    load_from_title(session, battle)
    attack(session, receipt['attacker_native_identity'], battle, approach_rounds=1)
    alive = [u for u in session.state['units'] if u['camp'] == 2 and u['on_field'] and u['hp'] > 0]
    assert not alive, ('最後一名敵人沒有倒下', alive)
    session.mark('battle-ch21-last-enemy-down')
    quiet = 0
    for _ in range(60 * 300):
        s = session.state
        if s.get('error'):
            raise GameError('遊戲錯誤：' + s['error'])
        if s.get('node') != battle:
            break
        if s.get('dialogues') and s.get('dialogue_phase') == 0:
            dialogue_text_settled(session)
            session.idle(40)
            session.press('Enter')
            quiet = 0
        elif busy(s) or s.get('ring'):
            if s.get('ring') and not busy(s):
                press_quiet(session, 'Escape')
            session.frame()
            quiet = 0
        else:
            quiet += 1
            session.frame()
            if quiet >= 90:
                # 勝負已定時 Enter 確認結果（main.rs 的 battle 輸入：result 非空才轉場）。
                session.press('Enter')
                quiet = 0
    else:
        raise TimeoutError('第 21 戰勝利沒有轉場')
    session.mark('battle-ch21-left', next_node=session.state.get('node'))
    advance_dialogues_until(session, lambda s: s.get('node') == crafted, 60 * 600, '戰後對白到天空之鑰')
    session.mark('sky-key-node-entered')
    # 節點內是「對白、走位、對白、走位、對白、天空之鑰演出、對白…」；最長的一段沒有對白的區間就是演出本身，
    # 記成 sky-key-sequence-start（剪輯的起點）。
    gaps, gap_start = [], None
    for _ in range(60 * 300):
        s = session.state
        if s.get('error'):
            raise GameError('遊戲錯誤：' + s['error'])
        if s.get('node') != crafted:
            break
        if s.get('dialogues'):
            if gap_start is not None:
                gaps.append((gap_start, session.reply.get('captured', 0)))
                gap_start = None
            if s.get('dialogue_phase') == 0:
                dialogue_text_settled(session)
                if session.state.get('node') != crafted:
                    break
                session.idle(40)
                session.press('Enter')
            else:
                session.frame()
        else:
            if gap_start is None:
                gap_start = session.reply.get('captured', 0)
            session.frame()
    else:
        raise TimeoutError('天空之鑰演出結束')
    if gap_start is not None:
        gaps.append((gap_start, session.reply.get('captured', 0)))
    session.mark('sky-key-node-left', next_node=session.state.get('node'), quiet_windows=gaps)
    start, end = max(gaps, key=lambda g: g[1] - g[0])
    session.mark('sky-key-sequence-start', captured=start, sequence_end_captured=end)
    session.idle(60)


# 個別場景額外的環境變數（直接進場等），收據照實記錄。目前沒有場景需要。
SCENE_ENV = {}

SCENES = {
    'smoke': scene_smoke,
    'opening': scene_opening,
    'balance': scene_balance,
    'sky-key': scene_sky_key,
    'gaia-hd': battle_scene_factory(30, 'battle_ch01', approach_rounds=2),
    'gaia-original': battle_scene_factory(30, 'battle_ch01', approach_rounds=2, original_art=True),
    'ares': battle_scene_factory(4, 'battle_ch01', approach_rounds=2),
    'yuni': battle_scene_factory(9, 'battle_ch01', command=0, approach_rounds=2),
    'middy': battle_scene_factory(18, 'battle_ch23', command=30, approach_rounds=2, advance_route=((19, 31), (19, 29))),
    # 轉職後的鐵諾（說話者 34）沒有 HD 頭像，演出結束後的升級對白會停住（#320）。
    'tino': battle_scene_factory(2, 'battle_ch23', command=29, approach_rounds=4, confirm_idle=60,
                                 known_issue=('#320', 'modern portrait for speaker 34 is unavailable')),
    'rodman': battle_scene_factory(19, 'battle_ch23', command=28, approach_rounds=4),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('scene', choices=sorted(SCENES))
    parser.add_argument('--recorder', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--xdg', type=Path, required=True, help='XDG_DATA_HOME（設定與存檔）')
    parser.add_argument('--asset-pack', required=True)
    parser.add_argument('--modern-pack', required=True)
    parser.add_argument('--seed', default='1')
    parser.add_argument('--load-save', type=Path, help='開始前放進 XDG_DATA_HOME/fd2_re/fd2_save.json 的存檔')
    args = parser.parse_args()
    assert Path('/.dockerenv').is_file(), '只在 Docker 內執行'
    args.xdg.mkdir(parents=True, exist_ok=True)
    if args.load_save:
        target = args.xdg / 'fd2_re' / 'fd2_save.json'
        assert not target.exists()
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(args.load_save.read_bytes())
    env = {
        'FD2_CAMPAIGN': 'canonical', 'FD2_REQUIRE_ORIGINAL': '1', 'FD2_LOCALE': 'zh-Hant',
        'FD2_THEME': 'modern-handpainted-a', 'FD2_ASSET_PACK': args.asset_pack,
        'FD2_MODERN_THEME_PACK': args.modern_pack, 'FD2_SEED': args.seed,
        'XDG_DATA_HOME': str(args.xdg), 'XDG_CACHE_HOME': '/tmp/fd2-cache', 'RUST_LOG': 'warn',
    }
    for name in ('FD2_TITLE', 'FD2_CAMP_NODE', 'FD2_CAMP_PREP_BATTLE', 'FD2_SHOT', 'FD2_NATIVE_SAVE', 'FD2_MUTE',
                 'FD2_APP_SCRIPT'):
        os.environ.pop(name, None)
    env.update(SCENE_ENV.get(args.scene, {}))
    session = Session(args.recorder, args.out, env)
    receipt = dict(schema='fd2-rust-promo-recording/1', scene=args.scene,
                   recorder=str(args.recorder), recorder_sha256=digest(args.recorder),
                   driver=str(Path(__file__)), driver_sha256=digest(Path(__file__)),
                   env=env, load_save=str(args.load_save) if args.load_save else None,
                   load_save_sha256=digest(args.load_save) if args.load_save else None,
                   state_injection=False, direct_entry=bool(SCENE_ENV.get(args.scene)),
                   # 存檔旁若有建構收據（例如天空之鑰的第 21 戰受控存檔），原樣附上，表明存檔是建構進度。
                   load_save_source=(json.loads((args.load_save.parent / 'receipt.json').read_text())
                                     if args.load_save and (args.load_save.parent / 'receipt.json').is_file() else None),
                   input_policy='有焦點的視窗；滑鼠預設在視窗外 (-1,-1)，只在點擊工具列與能力設定時移入',
                   wall_clock_independent=True, fps=FPS, size=[WIDTH, HEIGHT])
    error = None
    try:
        SCENES[args.scene](session, args)
    except Exception as exc:  # 收據要記下失敗原因
        error = f'{type(exc).__name__}: {exc}'
        print(error, file=sys.stderr)
    finally:
        code, ffmpeg = session.close()
        ok = error is None and code == 0 and ffmpeg == 0
        status = 'FAILED' if not ok else ('PASS-TRUNCATED' if session.truncated else 'PASS')
        receipt.update(status=status, error=error, truncated=session.truncated,
                       recorder_exit=code, ffmpeg_exit=ffmpeg, frames=session.reply.get('frame'),
                       captured=session.reply.get('captured'))
        (args.out / 'receipt.json').write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + '\n')
        (args.out / 'frames.fifo').unlink(missing_ok=True)
    print(json.dumps({k: receipt[k] for k in ('status', 'error', 'frames', 'captured')}, ensure_ascii=False))
    sys.exit(0 if receipt['status'] in ('PASS', 'PASS-TRUNCATED') else 1)


if __name__ == '__main__':
    main()

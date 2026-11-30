#!/usr/bin/env python3
"""Builds the AniCraft documents of the promotional video and renders them.

Every document is written as an AniCraft command script (JSON array of {cmd, params}),
run headless with `anicraft-cli run` and saved as an editable .anicraft file in
store/promo/video/anicraft/. The animations are then exported as transparent PNG
sequences (and the stills as PNG files) into .cache/ani/ for FilmCraft.

Usage: python3 anicraft_scenes.py [scene ...]   (default: every scene)
"""
import json
import math
import random
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DOCS = HERE / 'anicraft'
CACHE = HERE / '.cache' / 'ani'
SCRIPTS = HERE / '.cache' / 'ani-scripts'
ICON = ROOT / 'src-tauri' / 'icons' / 'icon.png'  # 512 x 512, rounded corners, alpha

TEAL = '#207366'
TEAL2 = '#2e9986'
MINT = '#a8e6cf'
MINT_LIGHT = '#dff7ee'
WHITE = '#ffffff'
INK = '#0f1f1c'


class Doc:
    """Collects the commands of one AniCraft document."""

    def __init__(self, name, width, height, frames, fps=30):
        self.name, self.width, self.height, self.frames, self.fps = name, width, height, frames, fps
        self.cmds = []

    def cmd(self, cmd, **params):
        self.cmds.append({'cmd': cmd, 'params': params})

    def layer(self, name, shapes, keys=None, eases=None):
        """A new layer holding `shapes` (draw commands). With `keys`, its artwork becomes a
        motion tween over the whole document: keys = {property: [(frame, value), ...]},
        eases = {property or '*': [(frame inside the segment, easing), ...]}."""
        self.cmd('layer.new', name=name)
        for c, p in shapes:
            self.cmd(c, **p)
        if self.frames > 1:
            self.cmd('timeline.insert_frame', frame=self.frames - 1)
        if keys:
            self.cmd('timeline.create_motion_tween', frame=0)
            for prop, ks in keys.items():
                for f, v in ks:
                    self.cmd('motion.set_key', property=prop, value=v, frame=f)
            for prop, es in (eases or {}).items():
                for f, e in es:
                    p = {'easing': e, 'frame': f}
                    if prop != '*':
                        p['property'] = prop
                    self.cmd('motion.set_ease', **p)

    def build(self):
        DOCS.mkdir(parents=True, exist_ok=True)
        SCRIPTS.mkdir(parents=True, exist_ok=True)
        doc = DOCS / f'{self.name}.anicraft'
        script = SCRIPTS / f'{self.name}.json'
        script.write_text(json.dumps(self.cmds, indent=1, ensure_ascii=False))
        blank = SCRIPTS / f'{self.name}.blank.anicraft'
        blank.unlink(missing_ok=True)
        run(['anicraft-cli', 'new', '--out', str(blank), '--width', str(self.width),
             '--height', str(self.height), '--fps', str(self.fps)])
        doc.unlink(missing_ok=True)  # `--save` asks before replacing a file
        run(['anicraft-cli', 'run', str(blank), str(script), '--save', str(doc)])
        blank.unlink()
        return doc


def run(args):
    r = subprocess.run(args, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f'failed: {" ".join(args)}\n{r.stdout[-3000:]}\n{r.stderr[-3000:]}')
    return r.stdout


def rect(x, y, w, h, fill=None, radius=None, stroke=None, stroke_width=None):
    p = {'x': x, 'y': y, 'w': w, 'h': h, 'fill': fill, 'stroke': stroke, 'object': True}
    if radius is not None:
        p['radius'] = radius
    if stroke_width is not None:
        p['stroke_width'] = stroke_width
    return ('draw.rect', p)


def oval(cx, cy, rx, ry=None, fill=None, stroke=None, stroke_width=None):
    ry = rx if ry is None else ry
    p = {'x': cx - rx, 'y': cy - ry, 'w': 2 * rx, 'h': 2 * ry, 'fill': fill, 'stroke': stroke, 'object': True}
    if stroke_width is not None:
        p['stroke_width'] = stroke_width
    return ('draw.ellipse', p)


def path(d, fill=None, stroke=None, stroke_width=None):
    p = {'d': d, 'fill': fill, 'stroke': stroke, 'object': True}
    if stroke_width is not None:
        p['stroke_width'] = stroke_width
    return ('draw.path', p)


# ---------------------------------------------------------------- pills
def capsule(cx, cy, a, b):
    """Two-tone capsule, horizontal, centred on (cx, cy)."""
    w, h = 176, 66
    return [rect(cx - w / 2, cy - h / 2, w, h, fill=a, radius=h / 2),
            rect(cx, cy - h / 2, w / 2, h, fill=b, radius=h / 2),
            rect(cx, cy - h / 2, h / 2, h, fill=b)]


def tablet(cx, cy, a, line):
    return [oval(cx, cy, 52, fill=a), rect(cx - 34, cy - 5, 68, 10, fill=line, radius=5)]


def cross_tile(cx, cy, a, c):
    return [rect(cx - 56, cy - 56, 112, 112, fill=a, radius=28),
            rect(cx - 13, cy - 38, 26, 76, fill=c, radius=6),
            rect(cx - 38, cy - 13, 76, 26, fill=c, radius=6)]


def hook():
    """Scattered pills that snap into a tidy grid (3 s)."""
    d = Doc('hook', 1080, 1080, 90)
    rnd = random.Random(7)
    # A shelf that appears behind the tidy grid.
    d.layer('shelf', [rect(250, 290, 580, 500, fill='#ffffff22', radius=48, stroke='#ffffffaa', stroke_width=6)],
            keys={'alpha': [(0, 0), (52, 0), (64, 100)], 'scale_x': [(0, 80), (52, 80), (64, 100)],
                  'scale_y': [(0, 80), (52, 80), (64, 100)]},
            eases={'*': [(58, 'BackOut')]})
    kinds = ['capsule', 'tablet', 'cross', 'tablet', 'capsule', 'tablet', 'cross', 'capsule', 'tablet']
    colours = [(WHITE, MINT), (WHITE, TEAL), (WHITE, TEAL), (MINT, TEAL), (MINT_LIGHT, TEAL2),
               (WHITE, TEAL2), (MINT, TEAL), (WHITE, '#7fd3b9'), (MINT_LIGHT, TEAL)]
    for i, kind in enumerate(kinds):
        col, row = i % 3, i // 3
        gx, gy = 540 + (col - 1) * 180, 540 + (row - 1) * 150
        a, b = colours[i]
        shapes = {'capsule': capsule, 'tablet': tablet, 'cross': cross_tile}[kind](gx, gy, a, b)
        # Scattered start: anywhere on the stage, tilted.
        ang = rnd.uniform(0, 2 * math.pi)
        rad = rnd.uniform(260, 430)
        sx, sy = 540 + rad * math.cos(ang), 540 + rad * math.sin(ang)
        rot = rnd.choice([-1, 1]) * rnd.uniform(25, 150)
        pop = i * 1.5
        snap = 30 + i * 2
        keys = {
            'scale_x': [(0, 0), (int(pop) + 10, 100)],
            'scale_y': [(0, 0), (int(pop) + 10, 100)],
            'x': [(0, sx), (snap, sx + rnd.uniform(-25, 25)), (snap + 16, gx)],
            'y': [(0, sy), (snap, sy + rnd.uniform(-25, 25)), (snap + 16, gy)],
            'rotation': [(0, rot), (snap, rot + rnd.uniform(-30, 30)), (snap + 16, 0)],
        }
        eases = {'scale_x': [(1, 'BackOut')], 'scale_y': [(1, 'BackOut')],
                 'x': [(snap + 2, 'BackOut')], 'y': [(snap + 2, 'BackOut')], 'rotation': [(snap + 2, 'CubicOut')]}
        d.layer(f'pill {i + 1}', shapes, keys, eases)
    return d


def logo():
    """The app icon pops in with a ring burst and a few sparks (3 s)."""
    d = Doc('logo', 1080, 1080, 90)
    for i, (start, width) in enumerate([(4, 14), (10, 8)]):
        d.layer(f'ring {i + 1}', [oval(540, 540, 200, stroke=WHITE, stroke_width=width)],
                keys={'scale_x': [(0, 60), (start, 60), (start + 26, 190)],
                      'scale_y': [(0, 60), (start, 60), (start + 26, 190)],
                      'alpha': [(0, 0), (start, 0), (start + 2, 90), (start + 26, 0)]},
                eases={'*': [(start + 3, 'QuartOut')]})
    for i in range(8):
        ang = i * math.pi / 4 + math.pi / 8
        r0, r1 = 150, 360
        col = MINT if i % 2 else WHITE
        d.layer(f'spark {i + 1}', [oval(540, 540, 14 if i % 2 else 10, fill=col)],
                keys={'x': [(6, 540 + r0 * math.cos(ang)), (30, 540 + r1 * math.cos(ang))],
                      'y': [(6, 540 + r0 * math.sin(ang)), (30, 540 + r1 * math.sin(ang))],
                      'alpha': [(0, 0), (6, 0), (8, 100), (30, 0)]},
                eases={'x': [(10, 'QuartOut')], 'y': [(10, 'QuartOut')]})
    d.cmd('layer.new', name='icon')
    d.cmd('file.import', path=str(ICON), cx=540, cy=540, layer='active')
    d.cmd('modify.convert_to_symbol', name='icon')
    d.cmd('modify.transformation_point', x=540, y=540)  # scale and turn about the icon's centre
    d.cmd('timeline.insert_frame', frame=d.frames - 1)
    d.cmd('timeline.create_motion_tween', frame=0)
    for prop, ks in {'scale_x': [(0, 0), (16, 82), (89, 86)], 'scale_y': [(0, 0), (16, 82), (89, 86)],
                     'rotation': [(0, -14), (16, 0)]}.items():
        for f, v in ks:
            d.cmd('motion.set_key', property=prop, value=v, frame=f)
    d.cmd('motion.set_ease', easing='BackOut', frame=4)
    d.cmd('motion.set_ease', easing='SineInOut', frame=40, property='scale_x')
    d.cmd('motion.set_ease', easing='SineInOut', frame=40, property='scale_y')
    return d


def privacy():
    """Shield and padlock: the shackle clicks shut (3.5 s)."""
    d = Doc('privacy', 1080, 1080, 105)
    shield = ('M540 200 L800 290 L800 520 C800 700 680 820 540 880 '
              'C400 820 280 700 280 520 L280 290 Z')
    pulse = [(0, 0), (34, 0), (36, 70), (62, 0)]
    d.layer('pulse', [path(shield, stroke=MINT, stroke_width=10)],
            keys={'alpha': pulse, 'scale_x': [(0, 100), (34, 100), (62, 130)],
                  'scale_y': [(0, 100), (34, 100), (62, 130)]},
            eases={'*': [(40, 'QuartOut')]})
    d.layer('shield', [path(shield, fill='#ffffff26', stroke=WHITE, stroke_width=14)],
            keys={'scale_x': [(0, 0), (16, 100)], 'scale_y': [(0, 0), (16, 100)], 'rotation': [(0, -10), (16, 0)]},
            eases={'*': [(4, 'BackOut')]})
    d.layer('shackle', [path('M470 590 L470 500 C470 420 610 420 610 500 L610 590',
                             stroke=WHITE, stroke_width=30)],
            keys={'y': [(0, 494), (24, 494), (32, 534), (36, 528), (104, 528)],
                  'alpha': [(0, 0), (12, 0), (18, 100)]},
            eases={'y': [(26, 'QuadIn'), (33, 'QuadOut')]})
    d.layer('body', [rect(430, 560, 220, 170, fill=WHITE, radius=30),
                     oval(540, 630, 22, fill=TEAL), rect(531, 640, 18, 50, fill=TEAL, radius=9)],
            keys={'scale_x': [(0, 0), (8, 0), (20, 100)], 'scale_y': [(0, 0), (8, 0), (20, 100)],
                  'y': [(0, 645), (34, 645), (37, 652), (42, 645)]},
            eases={'scale_x': [(10, 'BackOut')], 'scale_y': [(10, 'BackOut')]})
    # Four small check dots that orbit once the lock is shut.
    for i in range(4):
        a0 = i * math.pi / 2
        pts = []
        for k, f in enumerate(range(36, 105, 6)):
            a = a0 + (f - 36) * 0.03
            pts.append((f, a))
        d.layer(f'dot {i + 1}', [oval(540, 540, 12, fill=MINT)],
                keys={'x': [(f, 540 + 330 * math.cos(a)) for f, a in pts],
                      'y': [(f, 540 + 330 * math.sin(a)) for f, a in pts],
                      'alpha': [(0, 0), (36, 0), (44, 100)]})
    return d


def endcard():
    """End card: the icon settles while soft rings pulse behind it (5 s)."""
    d = Doc('endcard', 1080, 1080, 150)
    for i, start in enumerate([10, 50, 90]):
        d.layer(f'ring {i + 1}', [oval(540, 540, 210, stroke=WHITE, stroke_width=6)],
                keys={'scale_x': [(0, 90), (start, 90), (start + 50, 170)],
                      'scale_y': [(0, 90), (start, 90), (start + 50, 170)],
                      'alpha': [(0, 0), (start, 0), (start + 3, 55), (start + 50, 0)]},
                eases={'*': [(start + 4, 'QuadOut')]})
    d.cmd('layer.new', name='icon')
    d.cmd('file.import', path=str(ICON), cx=540, cy=540, layer='active')
    d.cmd('modify.convert_to_symbol', name='icon')
    d.cmd('modify.transformation_point', x=540, y=540)  # scale and turn about the icon's centre
    d.cmd('timeline.insert_frame', frame=d.frames - 1)
    d.cmd('timeline.create_motion_tween', frame=0)
    for prop, ks in {'scale_x': [(0, 40), (18, 80), (149, 82)], 'scale_y': [(0, 40), (18, 80), (149, 82)],
                     'alpha': [(0, 0), (10, 100)], 'y': [(0, 600), (18, 540)]}.items():
        for f, v in ks:
            d.cmd('motion.set_key', property=prop, value=v, frame=f)
    d.cmd('motion.set_ease', easing='BackOut', frame=4)
    return d


def background(name, w, h):
    """Brand gradient with soft circles (one still per format)."""
    d = Doc(name, w, h, 1)
    diag = math.hypot(w, h)
    d.cmd('doc.set_stage', background=TEAL)
    d.cmd('paint.set_fill', type='linear', selection=False,
          stops=[{'offset': 0, 'color': '#1c6a5e'}, {'offset': 0.55, 'color': TEAL}, {'offset': 1, 'color': TEAL2}])
    d.cmd('draw.rect', x=w / 2 - diag / 2, y=h / 2 - diag / 2, w=diag, h=diag, stroke=None, object=True)
    d.cmd('modify.convert_to_symbol', name='gradient')
    d.cmd('element.set_transform', rotation=-55)
    d.cmd('layer.new', name='circles')
    for cx, cy, r, col in [(0.12, 0.10, 0.32, '#ffffff10'), (0.95, 0.22, 0.22, '#a8e6cf18'),
                           (0.85, 0.92, 0.38, '#ffffff0c'), (0.05, 0.80, 0.18, '#a8e6cf14'),
                           (0.55, 0.50, 0.12, '#ffffff08')]:
        rr = r * min(w, h)
        d.cmd('draw.ellipse', x=cx * w - rr, y=cy * h - rr, w=2 * rr, h=2 * rr, fill=col, stroke=None, object=True)
    return d


def phone():
    """Phone bezel around the 824 x 1830 footage (screen radius 84 px), and its shadow."""
    sw, sh, t, r = 824, 1830, 34, 84
    w, h = sw + 2 * t, sh + 2 * t
    d = Doc('phone', w, h, 1)
    d.cmd('draw.rect', x=0, y=0, w=w, h=h, radius=r + t, fill=INK, stroke='#3d5752', stroke_width=4, object=True)
    d.cmd('draw.rect', x=t, y=t, w=sw, h=sh, radius=r, fill='#000000', stroke=None, object=True)
    d.cmd('edit.select_all')
    d.cmd('modify.punch')
    s = Doc('phone-shadow', w + 160, h + 160, 1)
    s.cmd('draw.rect', x=80, y=100, w=w, h=h, radius=r + t, fill='#00000066', stroke=None, object=True)
    s.cmd('modify.convert_to_symbol', name='shadow', kind='movie_clip')
    s.cmd('element.set_filters', filters=[{'type': 'blur', 'blur_x': 60, 'blur_y': 60, 'quality': 3}])
    return [d, s]


SCENES = {
    'hook': lambda: [hook()], 'logo': lambda: [logo()], 'privacy': lambda: [privacy()],
    'endcard': lambda: [endcard()], 'phone': phone,
    'bg': lambda: [background('bg-9x16', 1080, 1920), background('bg-16x9', 1920, 1080)],
}


def main():
    wanted = sys.argv[1:] or list(SCENES)
    CACHE.mkdir(parents=True, exist_ok=True)
    for name in wanted:
        for d in SCENES[name]():
            doc = d.build()
            if d.frames > 1:
                out = CACHE / d.name
                shutil.rmtree(out, ignore_errors=True)
                run(['anicraft-cli', 'export', str(doc), '--format', 'png-sequence', '--out', str(out), '--to', str(d.frames),
                     '--options', json.dumps({'background': False}), '--overwrite', 'yes'])
            else:
                bg = d.name.startswith('bg-')
                run(['anicraft-cli', 'export', str(doc), '--format', 'png', '--out', str(CACHE / f'{d.name}.png'),
                     '--options', json.dumps({'background': bg}), '--overwrite', 'yes'])
            print(f'  {d.name}: {d.frames} frame(s) -> {doc.relative_to(HERE)}')


if __name__ == '__main__':
    main()

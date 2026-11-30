#!/usr/bin/env python3
"""Edits the promotional video in FilmCraft (headless) and exports it.

Usage: python3 edit.py 9x16|16x9 [--no-export]

Builds filmcraft/pocketpharma-<format>.fcproj from the footage (.cache/footage), the AniCraft
renders (.cache/ani) and the audio (.cache/audio):
  - "Téléphone" sequence: the app footage cut back to back with cross dissolves, inside the
    phone bezel and its shadow (drawn in AniCraft);
  - "PocketPharma <format>" sequence: background, AniCraft animations, the phone sequence
    nested with keyframed slide-in / push-ins / slide-out, titles made with the FilmCraft text
    engine (keyframed fade and rise), music bed and UI sound effects;
  - export: H.264 High, 30 fps, AAC 48 kHz, loudness normalised to -16 LUFS.
Every command sent is logged to filmcraft/pocketpharma-<format>.jsonl (a `filmcraft-cli run`
script that replays the edit).
"""
import json
import sys
from pathlib import Path

from fcclient import FilmCraft

HERE = Path(__file__).resolve().parent
CACHE = HERE / '.cache'
FC_DIR = HERE / 'filmcraft'
OUT = HERE
FPS = 30
TPS = 254016000000          # FilmCraft ticks per second

NBSP = ' '
NNBSP = ' '            # narrow no-break space before ? ! : in French

# ------------------------------------------------------------------ timeline (seconds)
HOOK, LOGO = (0.0, 3.0), (3.0, 3.0)
FEATURES = [  # name, start (s), duration (s), source in (frames of the recorded clip)
    ('add', 6.0, 4.0, 12),
    ('cabinet', 10.0, 3.5, 14),
    ('treatment', 13.5, 3.5, 4),
    ('today', 17.0, 3.0, 8),
    ('symptoms', 20.0, 4.0, 4),
    ('share', 24.0, 3.5, 4),
    ('household', 27.5, 3.0, 6),
]
PHONE_START, PHONE_END = 6.0, 30.5
PRIVACY, END = (30.5, 3.5), (34.0, 5.0)
TOTAL = 39.0
DISSOLVE = 8                 # frames

q = lambda s: s.replace(' ?', NNBSP + '?').replace(' :', NNBSP + ':').replace(' !', NNBSP + '!') \
    .replace('100 %', '100' + NNBSP + '%').replace('« ', '«' + NNBSP).replace(' »', NNBSP + '»')

TITLES = {
    'add': ('Ajoutez vos médicaments\nen un instant', 'Scan du code-barres\nou catalogue officiel'),
    'cabinet': ('Péremptions et stocks\nsous contrôle', 'Les alertes vous préviennent à temps'),
    'treatment': ('« 2× par jour pour Emma »\nc\'est noté', 'Un traitement programmé\nen quelques gestes'),
    'today': ('Les prises du jour,\navec rappels', 'Cochez d\'un geste : le stock suit'),
    'symptoms': ('Des repères,\npas un diagnostic', 'Aide à l\'automédication\nEn cas d\'urgence : 112'),
    'share': ('Partagez avec\nvotre soignant', 'Code anonymisé ou QR,\nsans compte'),
    'household': ('Toute la famille,\ntous vos appareils', 'Partage avec le foyer,\ntransfert chiffré'),
}
HOOK_TEXT = 'Votre armoire à pharmacie…\nc\'est le bazar ?'
TAGLINE = 'Vos médicaments, rangés et sous contrôle'
PRIVACY_TEXT = ('100 % local · chiffré\nsans compte · sans pub', 'Vos données restent\nsur votre appareil')
PLATFORMS = 'Disponible sur Android, iOS, Windows,\nmacOS, Linux et le Web'
URL = 'barracudapps.github.io/PocketPharma'
LEGAL = 'PocketPharma n\'est pas un dispositif médical.'

WHITE, MINT, MINT_LIGHT = '#ffffff', '#a8e6cf', '#dff7ee'

# ------------------------------------------------------------------ layouts
# Positions are in sequence pixels. Text positions are the alignment point of the first baseline.
LAYOUT = {
    '9x16': dict(
        size=(1080, 1920), bg='bg-9x16.png',
        hook=dict(anim=((540, 1150), 100), text=((540, 330), 84, 'center', 'Votre armoire\nà pharmacie…\nc\'est le bazar ?')),
        logo=dict(anim=((540, 830), 100), title=((540, 1240), 124), tagline=((540, 1330), 50, 'Vos médicaments,\nrangés et sous contrôle')),
        phone=dict(pos=(540, 1200), scale=64.0, push=66.5, enter=(540, 2700), exit=(540, 2700)),
        head=((540, 330), 72, 'center'), sub=((540, 502), 44),
        privacy=dict(anim=((540, 1130), 100), head=((540, 330), 72), sub=((540, 500), 42)),
        end=dict(anim=((540, 700), 100), title=((540, 1090), 118), platforms=((540, 1185), 42),
                 url=((540, 1330), 44), legal=((540, 1440), 30)),
    ),
    '16x9': dict(
        size=(1920, 1080), bg='bg-16x9.png',
        hook=dict(anim=((960, 650), 78), text=((960, 170), 80, 'center', HOOK_TEXT)),
        logo=dict(anim=((960, 390), 74), title=((960, 720), 116), tagline=((960, 810), 48, TAGLINE)),
        phone=dict(pos=(1390, 548), scale=47.0, push=49.0, enter=(2600, 548), exit=(2600, 548)),
        head=((150, 440), 76, 'left'), sub=((150, 640), 44),
        privacy=dict(anim=((1440, 540), 90), head=((150, 470), 80), sub=((150, 670), 46)),
        end=dict(anim=((960, 330), 62), title=((960, 690), 104), platforms=((960, 770), 40),
                 url=((960, 900), 40), legal=((960, 1000), 28)),
    ),
}


def t(seconds):
    return int(round(seconds * TPS))


class Edit:
    def __init__(self, fmt):
        self.fmt, self.L = fmt, LAYOUT[fmt]
        FC_DIR.mkdir(exist_ok=True)
        self.fc = FilmCraft(FC_DIR / f'pocketpharma-{fmt}.jsonl', base=HERE)

    # -------------------------------------------------------------- helpers
    def place(self, item, track, start, duration, source_in=0.0, video=True, audio=True):
        r = self.fc('timeline.place', item=item, track=track, seconds=start, duration={'seconds': duration},
                    sourceIn={'seconds': source_in}, video=video, audio=audio)
        return r['clips'][0]

    def motion(self, clip, param, keys):
        """Keyframes one Motion parameter: keys = [(seconds on the timeline, value), ...]."""
        for s, v in keys:
            self.fc('effects.setParam', clip=clip, effect='motion', param=param, value=v, time=t(s), keyframe=True)

    def text(self, track, start, dur, text, pos, size, align='center', color=WHITE, style='Bold',
             rise=36, fade_in=0.35, fade_out=0.3, delay=0.0):
        """A title made with the FilmCraft text engine: fades in while rising, fades out."""
        s0 = start + delay
        r = self.fc('graphics.newText', text=q(text), position=list(pos), size=size, font='Inter',
                    fontStyle=style, seconds=dur - delay, track=track, time=t(s0))
        clip = r['clip']
        self.fc('graphics.set', clip=clip, layer=0, props={'align': align, 'fill_color': color, 'shadow': True})
        x, y = pos
        keys = [(s0, {'position': [x, y + rise], 'opacity': 0}),
                (s0 + fade_in, {'opacity': 100}),
                (s0 + fade_in + 0.15, {'position': [x, y]}),
                (start + dur - fade_out, {'opacity': 100}),
                (start + dur - 0.02, {'opacity': 0})]
        for s, props in keys:
            self.fc('graphics.set', clip=clip, layer=0, props=props, time=t(s), keyframe=True)
        return clip

    def ease_all(self, clip, effect='motion'):
        """Smooth (ease in / ease out) every keyframe of the clip's Motion effect."""
        seq = self.fc('sequence.inspect')
        for tr in seq['video']:
            for it in tr['items']:
                if it['clip'] != clip:
                    continue
                for eff in it['effects']:
                    if eff['effect'] != effect:
                        continue
                    for param, v in eff['params'].items():
                        if v.get('keyframes'):
                            self.fc('effects.setInterpolation', clip=clip, effect=effect, param=param,
                                    interpolation='continuousBezier', all=True)

    # -------------------------------------------------------------- build
    def build(self):
        fc, L = self.fc, self.L
        W, H = L['size']
        fc('file.newProject', name=f'PocketPharma {self.fmt}')
        prev_timebase = fc('prefs.get', key='media.indeterminateTimebase')
        fc('prefs.set', key='media.indeterminateTimebase', value='30')   # image sequences at 30 fps
        try:
            items = self.import_media()
        finally:
            fc('prefs.set', key='media.indeterminateTimebase',
               value=prev_timebase if isinstance(prev_timebase, str) else '29.97df')

        phone_seq = self.phone_sequence(items)

        main = fc('file.newSequence', name=f'PocketPharma {self.fmt}', width=W, height=H, fps=FPS,
                  sampleRate=48000, video=8, audio=3)['sequence']
        self.main = main
        # V1 background with a slow push-in over the whole film.
        bg = self.place(items['bg'], 'V1', 0, TOTAL)
        self.motion(bg, 'scale', [(0, 100), (TOTAL, 110)])

        # V2 AniCraft animations.
        lay = L['hook']['anim']
        hook = self.place(items['hook'], 'V2', HOOK[0], HOOK[1])
        fc('effects.setParam', clip=hook, effect='motion', param='position', value=list(lay[0]))
        fc('effects.setParam', clip=hook, effect='motion', param='scale', value=lay[1])
        fc('sequence.applyVideoTransition', clip=hook, effect='cross_dissolve', frames=6, edge='out', align='end')
        lay = L['logo']['anim']
        logo = self.place(items['logo'], 'V2', LOGO[0], LOGO[1])
        fc('effects.setParam', clip=logo, effect='motion', param='position', value=list(lay[0]))
        fc('effects.setParam', clip=logo, effect='motion', param='scale', value=lay[1])
        fc('sequence.applyVideoTransition', clip=logo, effect='cross_dissolve', frames=10, edge='out', align='end')

        lay = L['privacy']['anim']
        priv = self.place(items['privacy'], 'V2', PRIVACY[0], PRIVACY[1])
        fc('effects.setParam', clip=priv, effect='motion', param='position', value=list(lay[0]))
        fc('effects.setParam', clip=priv, effect='motion', param='scale', value=lay[1])
        lay = L['end']['anim']
        end = self.place(items['endcard'], 'V2', END[0], END[1])
        fc('effects.setParam', clip=end, effect='motion', param='position', value=list(lay[0]))
        fc('effects.setParam', clip=end, effect='motion', param='scale', value=lay[1])
        fc('sequence.applyVideoTransition', clip=end, effect='cross_dissolve', frames=DISSOLVE, edge='in', align='center')

        # V3 the phone sequence, nested: slides in, breathes (push-ins) on every feature, slides out.
        P = L['phone']
        ph = self.place(phone_seq, 'V3', PHONE_START, PHONE_END - PHONE_START, audio=False)
        pos_keys = [(PHONE_START, list(P['enter'])), (PHONE_START + 0.55, list(P['pos'])),
                    (PHONE_END - 0.5, list(P['pos'])), (PHONE_END, list(P['exit']))]
        self.motion(ph, 'position', pos_keys)
        scale_keys = [(PHONE_START, P['scale'])]
        for i, (name, start, dur, _) in enumerate(FEATURES):
            target = P['push'] if i % 2 == 0 else P['scale']
            scale_keys.append((start + dur, target))
        self.motion(ph, 'scale', scale_keys)
        self.ease_all(ph)

        # V4-V7 titles.
        self.titles()
        # Audio.
        self.audio(items)
        fc('sequence.settings', name=f'PocketPharma {self.fmt}')
        return main

    def import_media(self):
        fc = self.fc
        items = {}
        for name, *_ in FEATURES:
            items[name] = fc('file.importImageSequence', path=str(CACHE / 'footage' / name / 'frame_00001.png'))['items'][0]
            fc('clip.rename', item=items[name], name=f'App · {name}')
        for name in ('hook', 'logo', 'privacy', 'endcard'):
            items[name] = fc('file.importImageSequence', path=str(CACHE / 'ani' / name / 'frame_00001.png'))['items'][0]
            fc('clip.rename', item=items[name], name=f'AniCraft · {name}')
        stills = ['phone.png', 'phone-shadow.png', self.L['bg']]
        r = fc('file.import', paths=[str(CACHE / 'ani' / s) for s in stills])
        items['phone'], items['shadow'], items['bg'] = r['items']
        sounds = ['music', 'sfx-tap', 'sfx-whoosh', 'sfx-pop', 'sfx-lock', 'sfx-chime']
        r = fc('file.import', paths=[str(CACHE / 'audio' / f'{s}.wav') for s in sounds])
        for s, it in zip(sounds, r['items']):
            items[s] = it
        return items

    def phone_sequence(self, items):
        """Footage cut back to back inside the phone bezel (1052 x 2058, the shadow's size)."""
        fc = self.fc
        seq = fc('file.newSequence', name='Téléphone', width=1052, height=2058, fps=FPS, video=3, audio=1)['sequence']
        dur = PHONE_END - PHONE_START
        self.place(items['shadow'], 'V1', 0, dur)
        clips = []
        for name, start, d, src in FEATURES:
            clips.append(self.place(items[name], 'V2', start - PHONE_START, d, source_in=src / FPS))
        # Phone sits 20 px above the shadow's centre.
        for c in clips:
            fc('effects.setParam', clip=c, effect='motion', param='position', value=[526, 1029])
        bez = self.place(items['phone'], 'V3', 0, dur)
        fc('effects.setParam', clip=bez, effect='motion', param='position', value=[526, 1029])
        for c in clips[1:]:
            fc('sequence.applyVideoTransition', clip=c, effect='cross_dissolve', frames=DISSOLVE, edge='in', align='center')
        return seq

    def titles(self):
        L, fc = self.L, self.fc
        fc('sequence.open', item=self.main)
        h = L['hook']['text']
        self.text(3, HOOK[0], HOOK[1] - 0.1, h[3], h[0], h[1], align=h[2], delay=0.15)
        lg = L['logo']
        self.text(3, LOGO[0], LOGO[1], 'PocketPharma', lg['title'][0], lg['title'][1], delay=0.45)
        self.text(4, LOGO[0], LOGO[1], lg['tagline'][2], lg['tagline'][0], lg['tagline'][1],
                  color=MINT_LIGHT, style='SemiBold', delay=0.7)
        (hp, hs, ha), (sp, ss) = L['head'], L['sub']
        for name, start, dur, _ in FEATURES:
            head, sub = TITLES[name]
            self.text(3, start, dur, head, hp, hs, align=ha, delay=0.1)
            self.text(4, start, dur, sub, sp, ss, align=ha, color=MINT_LIGHT, style='SemiBold', delay=0.3)
        pv = L['privacy']
        align = 'center' if self.fmt == '9x16' else 'left'
        self.text(3, PRIVACY[0], PRIVACY[1], PRIVACY_TEXT[0], pv['head'][0], pv['head'][1], align=align, delay=0.2)
        self.text(4, PRIVACY[0], PRIVACY[1], PRIVACY_TEXT[1], pv['sub'][0], pv['sub'][1], align=align,
                  color=MINT_LIGHT, style='SemiBold', delay=0.5)
        e = L['end']
        self.text(3, END[0], END[1], 'PocketPharma', e['title'][0], e['title'][1], delay=0.4, fade_out=0.6)
        self.text(4, END[0], END[1], PLATFORMS, e['platforms'][0], e['platforms'][1], color=MINT_LIGHT,
                  style='SemiBold', delay=0.7, fade_out=0.6)
        self.text(5, END[0], END[1], URL, e['url'][0], e['url'][1], color=WHITE, style='SemiBold', delay=1.0, fade_out=0.6)
        self.text(6, END[0], END[1], LEGAL, e['legal'][0], e['legal'][1], color=MINT_LIGHT, style='Regular',
                  delay=1.2, fade_out=0.6, rise=0)

    def audio(self, items):
        fc = self.fc
        m = self.place(items['music'], 'A1', 0, TOTAL, video=False)
        sfx = []   # (seconds, sound, gain dB)
        taps = json.loads((CACHE / 'footage' / 'taps.json').read_text())
        for name, start, dur, src in FEATURES:
            for f in taps.get(name, []):
                s = start + (f - src) / FPS
                if start + 0.1 < s < start + dur - 0.15:
                    sfx.append((s, 'sfx-tap', -9))
        sfx += [(2.75, 'sfx-whoosh', -6), (3.25, 'sfx-pop', -5), (PHONE_START - 0.05, 'sfx-whoosh', -8),
                (PHONE_END - 0.45, 'sfx-whoosh', -8), (PRIVACY[0] + 32 / FPS, 'sfx-lock', -4),
                (END[0] + 0.25, 'sfx-chime', -6)]
        sfx.sort()
        track_free = {'A2': -1.0, 'A3': -1.0}
        for s, snd, gain in sfx:
            length = {'sfx-tap': 0.12, 'sfx-whoosh': 0.6, 'sfx-pop': 0.8, 'sfx-lock': 0.3, 'sfx-chime': 2.0}[snd]
            track = 'A2' if track_free['A2'] <= s else 'A3'
            track_free[track] = s + length
            c = self.place(items[snd], track, s, length, video=False)
            fc('clip.audioGain', clips=[c], mode='set', db=gain)
        return m

    def save_and_export(self, export=True):
        fc = self.fc
        fc('sequence.open', item=self.main)
        proj = FC_DIR / f'pocketpharma-{self.fmt}.fcproj'
        fc('file.saveAs', path=str(proj))
        if export:
            out = OUT / f'pocketpharma-pub-{self.fmt}.mp4'
            r = fc('file.exportMedia', path=str(out), format='h264', h264Profile='high', bitrateMode='vbr2Pass',
                   bitrateKbps=3200 if self.fmt == '9x16' else 3400, fps=FPS, audioCodec='aac', loudnessLufs=-16.0,
                   sequence=self.main, range='entire', wait=True)
            print(json.dumps(r)[:600])
        self.fc.close()
        return proj


def main():
    fmt = sys.argv[1]
    e = Edit(fmt)
    e.build()
    print('  project:', e.save_and_export(export='--no-export' not in sys.argv))


if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""Original music bed and UI sound effects of the promotional video, synthesised from scratch
(pure Python, no samples): free of any third-party rights.

Music: 100 BPM, D major, D - A - Bm - G (I - V - vi - IV): warm pad, plucked arpeggio, bass,
soft kick, clap and hi-hats. Intro of one bar, full groove, then a breakdown on the end card and
a final ringing chord that fades out.

Usage: python3 music.py <seconds> <out_dir>
Writes music.wav and sfx-tap.wav, sfx-whoosh.wav, sfx-pop.wav, sfx-lock.wav, sfx-chime.wav
(48 kHz, 16-bit, stereo). The loudness of the final mix (-16 LUFS) is set by the FilmCraft export.
"""
import math
import random
import struct
import sys
import wave
from pathlib import Path

SR = 48000
BPM = 100
BEAT = 60 / BPM
BAR = 4 * BEAT
TAU = 2 * math.pi


def midi(n):
    return 440.0 * 2 ** ((n - 69) / 12)


# Chords as MIDI notes (D major key): D, A, Bm, G.
CHORDS = [
    (50, [62, 66, 69, 73]),  # Dmaj7 (D F# A C#)
    (45, [61, 64, 69, 73]),  # A(add9-ish voicing: C# E A C#)
    (47, [62, 66, 69, 71]),  # Bm7 (D F# A B)
    (43, [62, 67, 71, 74]),  # Gmaj (D G B D)
]


class Track:
    def __init__(self, seconds):
        self.n = int(seconds * SR)
        self.l = [0.0] * self.n
        self.r = [0.0] * self.n

    def add(self, start, samples, gain=1.0, pan=0.0):
        i0 = int(start * SR)
        gl = gain * math.cos((pan + 1) * math.pi / 4)
        gr = gain * math.sin((pan + 1) * math.pi / 4)
        l, r, n = self.l, self.r, self.n
        for k, v in enumerate(samples):
            i = i0 + k
            if i >= n:
                break
            if i >= 0:
                l[i] += v * gl
                r[i] += v * gr


def env_adsr(n, a, d, s, rel, sr=SR):
    a, d, rel = int(a * sr), int(d * sr), int(rel * sr)
    out = []
    for i in range(n):
        if i < a:
            e = i / max(a, 1)
        elif i < a + d:
            e = 1 - (1 - s) * (i - a) / max(d, 1)
        else:
            e = s
        if i > n - rel:
            e *= max(0.0, (n - i) / max(rel, 1))
        out.append(e)
    return out


def pad_note(freq, dur):
    n = int(dur * SR)
    env = env_adsr(n, 0.35, 0.4, 0.8, 0.5)
    out = []
    det = [1.0, 1.004, 0.996]
    for i in range(n):
        t = i / SR
        v = 0.0
        for dd in det:
            ph = TAU * freq * dd * t
            # Soft "filtered saw": a few decreasing harmonics.
            v += math.sin(ph) + 0.35 * math.sin(2 * ph) + 0.15 * math.sin(3 * ph) + 0.06 * math.sin(4 * ph)
        out.append(v / 3 * env[i] * (0.85 + 0.15 * math.sin(TAU * 0.25 * t)))
    return out


def pluck(freq, dur=0.5):
    n = int(dur * SR)
    out = []
    for i in range(n):
        t = i / SR
        e = math.exp(-t * 7.5) * min(1.0, i / 60)
        ph = TAU * freq * t
        out.append(e * (math.sin(ph) + 0.4 * math.sin(2 * ph) * math.exp(-t * 14) + 0.12 * math.sin(3 * ph) * math.exp(-t * 20)))
    return out


def bass(freq, dur):
    n = int(dur * SR)
    env = env_adsr(n, 0.01, 0.15, 0.7, 0.08)
    return [env[i] * (math.sin(TAU * freq * i / SR) + 0.25 * math.sin(TAU * 2 * freq * i / SR)) for i in range(n)]


def kick():
    n = int(0.35 * SR)
    out, ph = [], 0.0
    for i in range(n):
        t = i / SR
        f = 45 + 110 * math.exp(-t * 32)
        ph += TAU * f / SR
        out.append(math.sin(ph) * math.exp(-t * 9) * min(1.0, i / 30))
    return out


def noise_hit(dur, decay, rnd, hp=True):
    n = int(dur * SR)
    out, prev = [], 0.0
    for i in range(n):
        x = rnd.uniform(-1, 1)
        y = x - prev if hp else x
        prev = x
        out.append(y * math.exp(-i / SR * decay))
    return out


def clap(rnd):
    n = int(0.25 * SR)
    out, prev = [], 0.0
    for i in range(n):
        t = i / SR
        burst = sum(math.exp(-max(0.0, t - o) * 60) if t >= o else 0 for o in (0, 0.01, 0.02))
        x = rnd.uniform(-1, 1)
        y = 0.6 * (x - prev)
        prev = x
        out.append(y * (0.5 * burst + math.exp(-t * 18)))
    return out


def music(seconds):
    rnd = random.Random(42)
    tr = Track(seconds)
    bars = int(math.ceil(seconds / BAR))
    end_card = seconds - 5.2          # breakdown under the end card
    k, hat_s, cl = kick(), noise_hit(0.06, 70, rnd), clap(rnd)
    for b in range(bars):
        t0 = b * BAR
        root, notes = CHORDS[b % 4]
        last = t0 + BAR >= seconds - 0.01
        breakdown = t0 >= end_card - 0.01
        # Pad: whole bar (last bar rings on and fades out).
        dur = BAR + 0.6 if not last else max(0.5, seconds - t0)
        for j, nt in enumerate(notes):
            tr.add(t0, pad_note(midi(nt - 12), dur), gain=0.055, pan=(-0.5, 0.5, -0.2, 0.2)[j])
        # Plucked arpeggio, 8th notes.
        pattern = [0, 2, 1, 3, 2, 1, 3, 2]
        for s in range(8):
            if last and s > 0:
                break
            nt = notes[pattern[s]] + (12 if s in (3, 7) else 0)
            tr.add(t0 + s * BEAT / 2, pluck(midi(nt), 0.6), gain=0.11, pan=0.35 if s % 2 else -0.35)
        if b == 0:
            continue                    # intro: pad and arpeggio only
        # Bass: root on beats 1 and 3, octave on the "and" of 2.
        if not breakdown:
            tr.add(t0, bass(midi(root - 12), BEAT * 1.4), gain=0.32)
            tr.add(t0 + 1.5 * BEAT, bass(midi(root), BEAT * 0.45), gain=0.18)
            tr.add(t0 + 2 * BEAT, bass(midi(root - 12), BEAT * 1.6), gain=0.32)
            for beat in range(4):
                if beat in (0, 2):
                    tr.add(t0 + beat * BEAT, k, gain=0.55)
                if beat in (1, 3):
                    tr.add(t0 + beat * BEAT, cl, gain=0.16, pan=0.1)
            for s in range(8):
                tr.add(t0 + s * BEAT / 2 + (0.012 if s % 2 else 0), hat_s, gain=0.10 if s % 2 else 0.06, pan=0.4)
        elif not last:
            tr.add(t0, bass(midi(root - 12), BAR), gain=0.22)
    # Fade in 0.3 s, fade out 2.5 s.
    n = tr.n
    for i in range(n):
        g = min(1.0, i / (0.3 * SR), (n - i) / (2.5 * SR))
        tr.l[i] *= g
        tr.r[i] *= g
    return tr


def sfx(name):
    rnd = random.Random(name)
    if name == 'tap':          # soft UI click
        tr = Track(0.12)
        tr.add(0, [math.sin(TAU * 1800 * i / SR) * math.exp(-i / SR * 90) for i in range(int(0.1 * SR))], 0.5)
        tr.add(0, noise_hit(0.03, 220, rnd), 0.25)
    elif name == 'whoosh':     # filtered noise sweep
        tr = Track(0.6)
        out, lp = [], 0.0
        n = int(0.55 * SR)
        for i in range(n):
            t = i / n
            a = 0.02 + 0.25 * math.sin(math.pi * t)  # opening low-pass
            lp += a * (rnd.uniform(-1, 1) - lp)
            out.append(lp * math.sin(math.pi * t) ** 2 * 2.2)
        tr.add(0, out, 0.8, pan=-0.2)
        tr.add(0.02, out, 0.6, pan=0.3)
    elif name == 'pop':        # logo pop: pitched blip + sparkle
        tr = Track(0.8)
        ph, out = 0.0, []
        for i in range(int(0.25 * SR)):
            t = i / SR
            ph += TAU * (300 + 700 * (1 - math.exp(-t * 30))) / SR
            out.append(math.sin(ph) * math.exp(-t * 14))
        tr.add(0, out, 0.6)
        for j, nt in enumerate([86, 90, 93, 98]):
            tr.add(0.05 + j * 0.06, pluck(midi(nt), 0.5), 0.12, pan=(-0.4, 0.4, -0.2, 0.2)[j])
    elif name == 'lock':       # padlock click
        tr = Track(0.3)
        for o, f, g in [(0, 2600, 0.5), (0.035, 1700, 0.6)]:
            tr.add(o, [math.sin(TAU * f * i / SR) * math.exp(-i / SR * 120) for i in range(int(0.08 * SR))], g)
            tr.add(o, noise_hit(0.02, 300, rnd), 0.3)
    elif name == 'chime':      # end card chime (D major arpeggio)
        tr = Track(2.0)
        for j, nt in enumerate([74, 78, 81, 86]):
            tr.add(j * 0.08, pluck(midi(nt), 1.6), 0.2, pan=(-0.3, 0.3, -0.1, 0.1)[j])
    return tr


def write(path, tr, peak=0.89):
    m = max(1e-9, max(max(abs(v) for v in tr.l), max(abs(v) for v in tr.r)))
    g = peak / m
    with wave.open(str(path), 'wb') as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        frames = bytearray()
        for a, b in zip(tr.l, tr.r):
            frames += struct.pack('<hh', int(a * g * 32767), int(b * g * 32767))
        w.writeframes(bytes(frames))


def main():
    seconds, out = float(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    write(out / 'music.wav', music(seconds), peak=0.7)
    for name in ('tap', 'whoosh', 'pop', 'lock', 'chime'):
        write(out / f'sfx-{name}.wav', sfx(name), peak=0.6)
    print(f'  music.wav ({seconds:.2f} s) and 5 sound effects -> {out}')


if __name__ == '__main__':
    main()

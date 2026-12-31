# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A track for a film, synthesised here like every other sound (sound.py):
120 beats a minute, so one bar is two seconds and 120 frames, and a cut on
a whole bar is a cut on the beat. Fm, Db, Ab and Eb, a bar each, through
five parts: an intro, a groove with drums, a break that builds, a drop with
the lead, and an outro. Half a second of silence stands before the drop,
and a hit falls on each of its first three bars. Nothing glides in pitch:
the build is drums and an opening filter, with no riser."""

import numpy as np

RATE = 48_000
BEAT, BAR = 0.5, 2.0
TAIL_S = 4.0
CHORDS = ((53, 60, 65, 68, 72), (49, 56, 65, 68, 73), (56, 63, 68, 72, 75), (51, 58, 67, 70, 75))
ROOTS = (41, 37, 44, 39)
ARP = (0, 2, 4, 3, 1, 4, 2, 3, 0, 3, 4, 2, 1, 3, 4, 2)
# The lead: the beat, the note, its length in beats, over four bars.
HOOK = ((0, 72, 1.5), (1.5, 75, 0.5), (2, 77, 1), (3, 75, 1), (4, 80, 1.5), (5.5, 79, 0.5), (6, 77, 2),
        (8, 75, 1.5), (9.5, 72, 0.5), (10, 75, 1), (11, 77, 1), (12, 79, 1.5), (13.5, 80, 0.5), (14, 82, 2))
BANK = (250, 500, 1000, 2200, 5000, 11000)


def clock(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def hertz(note):
    return 440 * 2 ** ((note - 69) / 12)


def filtered(x, cutoff, high=False, order=2):
    """`x` through Butterworth sections (12 dB an octave each two orders),
    worked out on its spectrum, with room behind it for the ring."""
    n = 1
    while n < len(x) + 4096:
        n *= 2
    z = np.exp(-2j * np.pi * np.arange(n // 2 + 1) / n)
    h = np.ones(n // 2 + 1, dtype=complex)
    k = np.tan(np.pi * cutoff / RATE)
    for i in range(order // 2):
        q = 2 * np.cos(np.pi * (2 * i + 1) / (2 * order))
        a0, a1, a2 = 1 + q * k + k * k, 2 * (k * k - 1), 1 - q * k + k * k
        top = (1 - z) ** 2 if high else k * k * (1 + z) ** 2
        h *= top / (a0 + a1 * z + a2 * z * z)
    if x.ndim == 2:
        h = h[:, None]
    return np.fft.irfft(np.fft.rfft(x, n, axis=0) * h, n, axis=0)[:len(x)]


def saw(cycles):
    return 2 * (cycles % 1) - 1


def placed(x, pan=0.0):
    a = (pan + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], 1) * 1.414


def add(track, at, x, gain=1.0):
    i = int(at * RATE)
    x = x[:max(len(track) - i, 0)]
    track[i:i + len(x)] += x * gain


def supersaw(rng, notes, seconds, spread=0.12, voices=7):
    t = clock(seconds)
    out = np.zeros((len(t), 2))
    for note in notes:
        for v in range(voices):
            d = 2 * v / (voices - 1) - 1
            out += placed(saw(hertz(note + d * spread) * t + rng.random()), d * (0.8 if v % 2 else -0.8))
    edge = np.minimum(1, np.minimum(t / 0.02, (seconds - t) / 0.08))
    return out * edge[:, None] / (len(notes) * voices) ** 0.5


def pluck(note, bright):
    t = clock(0.32)
    f = hertz(note)
    x = 0.6 * saw(f * t) + 0.4 * saw(f * 1.004 * t + 0.3) + 0.3 * np.sign(np.sin(4 * np.pi * f * t))
    x = 0.5 * filtered(x, 900 + 3500 * bright) + filtered(x, 300 + 900 * bright)
    return x * np.exp(-t * (16 - 7 * bright)) * np.minimum(t / 0.002, 1)


def echoed(x, delay, back, times):
    out = x.copy()
    for k in range(1, times + 1):
        n = int(delay * k * RATE)
        late = np.zeros_like(x)
        late[n:] = x[:-n] * back ** k
        out += late[:, ::-1] if k % 2 else late
    return out


def kick(rng):
    t = clock(0.38)
    body = np.tanh(2.2 * np.sin(2 * np.pi * np.cumsum(46 + 150 * np.exp(-t * 42)) / RATE))
    return body * np.exp(-t * 8.5) + 0.35 * np.exp(-t * 600) * rng.standard_normal(len(t))


def clap(rng):
    t = clock(0.35)
    hands = sum(np.exp(-np.maximum(t - d, 0) * 170) * (t >= d) for d in (0, 0.011, 0.023))
    noise = filtered(filtered(rng.standard_normal(len(t)), 900, high=True), 7500)
    return 0.5 * noise * (np.exp(-t * 17) + hands)


def hat(rng, open_):
    t = clock(0.22 if open_ else 0.05)
    return filtered(rng.standard_normal(len(t)), 7500, high=True, order=4) * np.exp(-t * (16 if open_ else 75))


def hit(rng):
    t = clock(3.2)
    low = np.sin(2 * np.pi * 41.2 * t) * np.exp(-t * 2.4) * np.minimum(t / 0.004, 1)
    noise = rng.standard_normal((len(t), 2))
    return (1.1 * placed(low) + 0.45 * filtered(noise, 5200) * np.exp(-t * 3.2)[:, None]
            + 0.16 * filtered(noise, 6000, high=True) * np.exp(-t * 1.9)[:, None])


def keys(note, seconds):
    """An electric piano note: a sine bent by another at its own pitch, and
    a short tine three octaves up."""
    t = clock(seconds + 0.5)
    f = hertz(note)
    bend = 1.6 * np.exp(-t * 5) * np.sin(2 * np.pi * f * t)
    x = np.sin(2 * np.pi * f * t + bend) + 0.10 * np.exp(-t * 14) * np.sin(16 * np.pi * f * t)
    gone = np.clip((seconds + 0.5 - t) / 0.5, 0, 1)
    return x * np.exp(-t * 1.3) * np.minimum(t / 0.003, 1) * gone


def song(intro, groove, brk, drop, outro):
    """The track, each part so many bars, and a tail for the last ring."""
    rng = np.random.default_rng(2027)
    bars = intro + groove + brk + drop + outro
    a, b, c, d = (BAR * n for n in np.cumsum((intro, groove, brk, drop)))
    end = bars * BAR
    t = clock(end + TAIL_S)
    n = len(t)
    quiet = slice(int((c - 0.5) * RATE), int(c * RATE))

    def line(*points):
        return np.interp(t, *zip(*points))

    pad = np.zeros((n, 2))
    for bar in range(bars):
        add(pad, bar * BAR, supersaw(rng, CHORDS[bar % 4], BAR + 0.08))
    opening = line((0, 0), (a, 1.6), (b - 0.1, 2.6), (b, 0.8), (c - 0.6, 4.6), (c - 0.5, 0), (c, 4.7), (d, 4.4),
                   (end + 3, 0.4))
    # The pad through a filter that opens and closes: two of a bank, mixed.
    pad = sum(filtered(pad, f) * np.clip(1 - abs(opening - k), 0, 1)[:, None] for k, f in enumerate(BANK))
    pad *= line((0, 0), (2.5, 0.55), (a, 0.6), (b, 0.55), (c - 0.6, 0.7), (c - 0.5, 0), (c - 0.001, 0), (c, 1),
                (d, 0.9), (end + 2.5, 0))[:, None]

    arp = np.zeros((n, 2))
    plucks = {}
    for step in range(16, (bars - outro + 1) * 16):
        at, k = step * BEAT / 4, step % 16
        if c - 0.5 <= at < c:
            continue
        bright = round(float(np.interp(at, (2, a, b, c - 0.5, c, d), (0.05, 0.45, 0.25, 1, 0.8, 0.6))), 2)
        note = CHORDS[step // 16 % 4][ARP[k]] + (24 if at >= c and k % 8 in (2, 6) else 12)
        if (note, bright) not in plucks:
            plucks[note, bright] = pluck(note, bright)
        add(arp, at, placed(plucks[note, bright], np.sin(k * 2.1) * 0.5),
            (1 if k % 4 == 0 else 0.72) * (0.35 if at < a else 0.5))
    arp = echoed(arp, BEAT * 0.75, 0.42, 5)

    drums = np.zeros((n, 2))
    k_, c_, shut, open_ = kick(rng), clap(rng), hat(rng, False), hat(rng, True)
    soft = filtered(k_, 300)
    kicks = []
    for q in range(bars * 4):
        at = q * BEAT
        full, beat, build = c <= at < d, a <= at < b, b <= at < c - 1
        if full or beat:
            add(drums, at, placed(k_), 0.95 if full else 0.75)
        if build and q % 8 == 0:
            add(drums, at, placed(soft), 0.6)
        if full or beat or (build and q % 8 == 0):
            kicks.append(at)
        if full or (beat and at >= a + 4):
            if q % 2:
                add(drums, at, placed(c_), 0.55 if full else 0.35)
            for k in range(4):
                add(drums, at + k * BEAT / 4, placed(open_ if k == 2 else shut, 0.25 * (-1) ** k),
                    (0.30 if k == 2 else 0.16) * (1 if full else 0.7))
    at = c - 4
    while at < c - 0.5:
        left = c - 0.5 - at
        add(drums, at, placed(c_), 0.10 + 0.30 * (1 - left / 3.5))
        at += 0.25 if left > 2 else 0.125 if left > 0.9 else 0.0625
    # The rest gives way under each kick.
    duck = np.ones(n)
    for at in kicks:
        i = int(at * RATE)
        m = min(int(0.30 * RATE), n - i)
        duck[i:i + m] = np.minimum(duck[i:i + m], 0.22 + 0.78 * np.linspace(0, 1, m) ** 1.4)

    bass = np.zeros(n)
    for bar in range(intro, bars):
        at, f = bar * BAR, hertz(ROOTS[bar % 4])
        if b <= at < c - 1:
            u = clock(BAR)
            add(bass, at, np.sin(2 * np.pi * f * u) * np.clip(np.minimum(u, BAR - u) / 0.05, 0, 1), 0.45)
            continue
        u = clock(0.235)
        x = 0.35 * filtered(saw(2 * f * u) + saw(2.012 * f * u + 0.4), 700 if at < c else 1500)
        x = (x + 0.8 * np.sin(2 * np.pi * f * u)) * np.clip(np.minimum(u / 0.004, (0.235 - u) / 0.02), 0, 1)
        for k in range(8):
            if at + k * 0.25 < d:
                add(bass, at + k * 0.25, x, 0.62)

    lead = np.zeros((n, 2))
    for turn in range((drop + 3) // 4 + 1):
        for beat, note, length in HOOK:
            at = c + turn * 4 * BAR + beat * BEAT
            if at <= d:
                x = keys(note, length * BEAT) + 0.45 * keys(note + 12, length * BEAT)
                add(lead, at, placed(x, -0.15), 0.62)
    lead = echoed(filtered(lead, 7000), BEAT * 0.75, 0.35, 4)

    hits = np.zeros((n, 2))
    boom = hit(rng)
    for at, gain in ((0.05, 0.45), (a, 0.55), (b, 0.45), (c, 1.0), (c + BAR, 0.88), (c + 2 * BAR, 0.76), (d, 0.8)):
        add(hits, at, boom, gain)

    # One room for all of it.
    u = clock(2.6)
    room = rng.standard_normal((len(u), 2)) * np.exp(-u * 2.6)[:, None]
    room = filtered(filtered(room, 6500), 220, high=True)
    room /= np.sqrt((room ** 2).sum(0))
    send = 0.35 * pad + 0.7 * arp + 0.55 * lead + 0.35 * hits + 0.05 * drums
    size = n + len(u)
    wet = np.fft.irfft(np.fft.rfft(send, size, axis=0) * np.fft.rfft(room, size, axis=0), size, axis=0)[:n]

    duck = duck[:, None]
    mix = ((0.42 * pad + 0.62 * lead) * duck + 0.5 * arp * (0.45 + 0.55 * duck) + 0.42 * placed(bass) * duck
           + 0.62 * drums + 0.55 * hits + 0.42 * wet * (0.4 + 0.6 * duck))
    mix = filtered(mix, 28, high=True)
    mix[quiet] *= np.linspace(1, 0, quiet.stop - quiet.start)[:, None] ** 1.5
    mix *= line((0, 1), (end, 1), (end + TAIL_S - 0.1, 0))[:, None]
    return np.tanh(1.05 * mix / np.percentile(np.abs(mix), 99.97))

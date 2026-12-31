# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The film sound, synthesised here from numbers alone: no sample, no
loop, no third-party recording, so every file is original and is released
as CC0-1.0, recorded per asset in the licence table (LICENCES). The same
call writes the same bytes (48 kHz, 24-bit stereo WAV, integer rounding).

- the website boot sound, event by event, from its parameter file
  (sound/web-sound.json, a copy of the website tokens/sound.json): pure
  tones with its attack and exponential decay. chime is boot.chime (root
  and fifth, staggered), check is verify.pass, refusal is verify.refuse
  (root and minor second), tick is ui.tick (the fifth, quiet and short).
- bed: a low pad under a film, three detuned partials of the root and
  its fifth breathing on a slow envelope, faded in and out.
- pulse: the bed with a soft beat at the film tempo, for the cuts.
- song: a whole track with a drop (song.py), for a film cut on the bar."""

import json
import wave
from pathlib import Path

import numpy as np

RATE = 48_000
# The website boot sound parameters, copied from the website tokens: one
# source for the site and the films.
WEB = json.loads((Path(__file__).resolve().parents[1] / "sound/web-sound.json").read_text(encoding="utf-8"))
LOUDNESS_LUFS = WEB["format"]["loudness_lufs"]
TRUE_PEAK_DB = WEB["format"]["true_peak_db"]
LICENCE = "CC0-1.0"
LICENCES = {
    "chime": "original, synthesised by nonos_media.sound.chime",
    "check": "original, synthesised by nonos_media.sound.check",
    "refusal": "original, synthesised by nonos_media.sound.refusal",
    "bed": "original, synthesised by nonos_media.sound.bed",
    "tick": "original, synthesised by nonos_media.sound.tick",
    "pulse": "original, synthesised by nonos_media.sound.pulse",
    "song": "original, synthesised by nonos_media.song.song",
}


def t(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def env(n, attack, release):
    """A linear attack and an exponential release, n samples long."""
    a = max(1, round(attack * RATE))
    e = np.exp(-np.arange(n) / max(1, release * RATE))
    e[:a] *= np.linspace(0, 1, a)
    return e


def event(name, web=WEB):
    """One website sound event: its tones, struck with the shared attack
    and decay (or the event own decay), each `stagger_ms` after the last,
    at its gain."""
    ev = web["events"][name]
    attack = web["envelope"]["attack_ms"] / 1000
    decay = ev.get("decay_ms", web["envelope"]["decay_ms"]) / 1000
    stagger = round(ev.get("stagger_ms", 0) / 1000 * RATE)
    n = round(decay * 5 * RATE) + stagger * (len(ev["tones"]) - 1)
    out = np.zeros(n)
    for i, tone in enumerate(ev["tones"]):
        x = t(decay * 5)
        wave_ = np.sin(2 * np.pi * web["tones"][tone] * x) * env(len(x), attack, decay)
        out[i * stagger:i * stagger + len(x)] += wave_ / len(ev["tones"])
    return stereo(out * 10 ** (ev.get("gain_db", 0) / 20), spread=0.0)


def chime():
    return event("boot.chime")


def check():
    return event("verify.pass")


def refusal():
    return event("verify.refuse")


def tick():
    return event("ui.tick")


def bed(seconds, root=55.0, fade=3.0):
    x = t(seconds)
    sig = np.zeros_like(x)
    for f, g in ((root, 0.5), (root * 1.5, 0.3), (root * 2, 0.2)):
        for d in (-0.6, 0.0, 0.6):
            sig += g / 3 * np.sin(2 * np.pi * (f + d) * x)
    sig *= 0.7 + 0.3 * np.sin(2 * np.pi * x / 9.0)
    ramp = np.clip(np.minimum(x / fade, (seconds - x) / fade), 0, 1)
    return stereo(0.35 * sig * ramp, spread=0.3)


def pulse(seconds, bpm=96, root=55.0):
    x = t(seconds)
    beat = 60 / bpm
    phase = (x % beat) / beat
    thump = np.sin(2 * np.pi * root * x) * np.exp(-phase * 14)
    return stereo(bed(seconds, root)[:, 0] + 0.25 * thump, spread=0.2)


def stereo(mono, spread=0.2):
    """A mono signal widened by a short delay on the right channel."""
    lag = round(spread * 0.012 * RATE)
    right = np.concatenate([np.zeros(lag), mono[:len(mono) - lag]]) if lag else mono
    return np.stack([mono, right], axis=1)


def write(path, sig, peak_db=-1.0):
    """24-bit stereo WAV, normalised to `peak_db` dBFS."""
    peak = np.max(np.abs(sig)) or 1.0
    sig = sig / peak * 10 ** (peak_db / 20)
    ints = np.round(sig * (2 ** 23 - 1)).astype(np.int32)
    raw = ints.astype("<i4").view(np.uint8).reshape(-1, 4)[:, :3].tobytes()
    with wave.open(str(path), "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(3)
        w.setframerate(RATE)
        w.writeframes(raw)
    return Path(path)

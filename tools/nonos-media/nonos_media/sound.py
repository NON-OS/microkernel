# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The film sound, synthesised here from numbers alone: no sample, no
loop, no third-party recording, so every file is original and is released
as CC0-1.0, recorded per asset in the licence table (LICENCES). The same
call writes the same bytes (48 kHz, 24-bit stereo WAV, integer rounding).

- chime: one passed check of the boot sound, a pure tone pair (the root
  and its fifth) with a short attack and an exponential decay; refusal:
  the same pair a minor second apart. Both follow WEB_CHIME, the shared
  parameters of the website boot sound; once the website parameter file
  (sound.json) exists, WEB_CHIME is read from it.
- bed: a low pad under a film, three detuned partials of the root and
  its fifth breathing on a slow envelope, faded in and out.
- tick: a short filtered click for a cut on a key press.
- pulse: the bed with a soft beat at the film tempo, for the cuts."""

import wave
from pathlib import Path

import numpy as np

RATE = 48_000
# The boot sound as proposed for the website: A3 and its fifth, 8 ms
# attack, 600 ms decay, the refusal a minor second; 48 kHz, -23 LUFS
# integrated, -1 dBTP. Replaced by the website sound.json once it exists.
WEB_CHIME = {"root_hz": 220.0, "fifth": 1.5, "minor_second": 2 ** (1 / 12), "attack_ms": 8, "decay_ms": 600}
LOUDNESS_LUFS = -23.0
TRUE_PEAK_DB = -1.0
LICENCE = "CC0-1.0"
LICENCES = {
    "chime": "original, synthesised by nonos_media.sound.chime",
    "refusal": "original, synthesised by nonos_media.sound.refusal",
    "bed": "original, synthesised by nonos_media.sound.bed",
    "tick": "original, synthesised by nonos_media.sound.tick",
    "pulse": "original, synthesised by nonos_media.sound.pulse",
}


def t(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def env(n, attack, release):
    """A linear attack and an exponential release, n samples long."""
    a = max(1, round(attack * RATE))
    e = np.exp(-np.arange(n) / max(1, release * RATE))
    e[:a] *= np.linspace(0, 1, a)
    return e


def pair(ratio, spec=WEB_CHIME):
    """The root and a second tone `ratio` above it, struck together."""
    tail = spec["decay_ms"] / 1000
    x = t(tail * 5)
    e = env(len(x), spec["attack_ms"] / 1000, tail)
    root = np.sin(2 * np.pi * spec["root_hz"] * x)
    upper = np.sin(2 * np.pi * spec["root_hz"] * ratio * x)
    return stereo(0.5 * (root + upper) * e, spread=0.0)


def chime(spec=WEB_CHIME):
    return pair(spec["fifth"], spec)


def refusal(spec=WEB_CHIME):
    return pair(spec["minor_second"], spec)


def bed(seconds, root=55.0, fade=3.0):
    x = t(seconds)
    sig = np.zeros_like(x)
    for f, g in ((root, 0.5), (root * 1.5, 0.3), (root * 2, 0.2)):
        for d in (-0.6, 0.0, 0.6):
            sig += g / 3 * np.sin(2 * np.pi * (f + d) * x)
    sig *= 0.7 + 0.3 * np.sin(2 * np.pi * x / 9.0)
    ramp = np.clip(np.minimum(x / fade, (seconds - x) / fade), 0, 1)
    return stereo(0.35 * sig * ramp, spread=0.3)


def tick(seconds=0.06):
    x = t(seconds)
    rng = np.random.default_rng(1)
    noise = rng.standard_normal(len(x))
    click = np.convolve(noise, np.ones(8) / 8, "same") * np.exp(-x * 90)
    return stereo(0.5 * click, spread=0.0)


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

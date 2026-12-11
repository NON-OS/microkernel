# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The beat grid of a music track, measured from the file, so cuts land on
the beat: the tempo, the time of every beat, which beats are downbeats,
and the loudness of each bar (where a drop lands).

The track is decoded to mono at RATE by ffmpeg. The onset strength is the
positive spectral flux of short frames. The tempo is the lag, within the
range asked, at which the onset strength best matches itself (its
autocorrelation), refined to a fraction of a frame by fitting a parabola
through the peak. The beat phase is the offset at which a comb of that
period gathers the most onset strength. The downbeat is the beat of four
on which the low band (under LOW_HZ, the kick) is strongest, summed over
the track."""

import json
import subprocess

import numpy as np

RATE = 22050
HOP = 256
FRAME = 2048
LOW_HZ = 150


def decode(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32)


def spectra(x):
    n = 1 + (len(x) - FRAME) // HOP
    idx = np.arange(FRAME)[None, :] + HOP * np.arange(n)[:, None]
    return np.abs(np.fft.rfft(x[idx] * np.hanning(FRAME), axis=1))


def onset(spec):
    flux = np.maximum(np.diff(np.log1p(spec), axis=0), 0).sum(axis=1)
    flux = np.concatenate([[0], flux])
    return (flux - flux.mean()) / (flux.std() + 1e-9)


def tempo(env, lo=120, hi=160):
    """BPM between lo and hi: the autocorrelation peak, refined."""
    fps = RATE / HOP
    ac = np.correlate(env, env, "full")[len(env) - 1:]
    lags = np.arange(len(ac))
    lmin, lmax = int(fps * 60 / hi), int(fps * 60 / lo) + 1
    k = lmin + int(np.argmax(ac[lmin:lmax]))
    a, b, c = ac[k - 1], ac[k], ac[k + 1]
    shift = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0
    return 60 * fps / (lags[k] + shift)


def grid(path, lo=120, hi=160):
    """{"bpm", "beats" (seconds), "downbeat_index" (0..3), "bar_rms"}."""
    x = decode(path)
    spec = spectra(x)
    env = onset(spec)
    bpm = tempo(env, lo, hi)
    fps = RATE / HOP
    period = 60 / bpm * fps
    phases = np.linspace(0, period, 64, endpoint=False)
    score = [env[np.round(np.arange(p, len(env) - 1, period)).astype(int)].sum() for p in phases]
    first = phases[int(np.argmax(score))]
    beats_f = np.arange(first, len(env) - 1, period)
    low = spec[:, : int(LOW_HZ / (RATE / FRAME)) + 1].sum(axis=1)
    kick = [low[np.round(beats_f[i::4]).astype(int)].sum() for i in range(4)]
    down = int(np.argmax(kick))
    beats = (beats_f * HOP / RATE).round(4).tolist()
    bars = []
    for b in range(down, len(beats) - 4, 4):
        s, e = int(beats[b] * RATE), int(beats[b + 4] * RATE)
        bars.append(round(float(20 * np.log10(np.sqrt(np.mean(x[s:e] ** 2)) + 1e-9)), 2))
    return {"bpm": round(float(bpm), 3), "beats": beats, "downbeat_index": down, "bar_rms_db": bars}


def save(path, out):
    g = grid(path)
    with open(out, "w") as f:
        json.dump(g, f)
    return g

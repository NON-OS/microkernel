# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The edit decision list: one TOML file per film, the whole cut as data.

    [film]      id, title, licence, raster "1920x1080", fps 60, grade
                ("neutral" or "film", lut.py), style ("plate" or "card"),
                hold (why the film may not be cut yet; a build refuses it),
                deliver and burn ("codec:raster" lists: the web files, and
                those made again in every locale with captions burned in)
    [masters]   name = { take = "DIR", sha256 = "..." }: a capture folder
                (capture.py) and its master sha256, checked before a build
    [[shot]]    master, in, out: a stretch of a master. A point is a frame
                number or a step mark, "@STEP[#N][+F|-F]": the frame the
                Nth step starting with STEP began on (marks.tsv), moved F
                frames. crop = [x, y, w, h] reframes it (a 9:16 cut);
                fade = frames of cross-fade into the next shot (0 cuts);
                caption = an i18n key shown over it (captions.py)
                timer = { label, start, stop }: a speed clock burned in,
                from the start mark to a stop mark, to "settle" (the
                screen holds still) or to "first-frame" (what opened is
                first drawn); measure.py. With a timer, in and out may
                be "timer+F": F frames from where the clock stops;
                speed = N: a time-lapse of every Nth frame, allowed only
                with a timer, whose clock keeps the true time and says xN
                beside = { label }: the companion screen of the take
                (companion.py) beside the guest, on the same clock, each
                pane under its label
    [[shot]]    card = { kind, label, headline, ... }, frames: a title
    [[shot]]    still = "PATH", sha256, frames: a picture from the tree
                (a screen golden) held, PATH from the repository root
    [[audio]]   file, sha256, at (frame), gain_db: a sound under the cut

build() checks every master and sound against its sha256, draws the cards
(cards.py) and runs one ffmpeg graph to an FFV1 and FLAC edit master in
Matroska, with fixed threads and the bitexact flags, so the same EDL and
the same masters give the same bytes. The timeline (the first
frame of each shot and its length in the cut) comes back with it, for the captions and the
manifest. There are no speed changes: a wait is cut out, never sped up,
so every moving frame runs at the time the machine took. `loop = N` in
[film] makes a cut that plays in a loop: its first N frames are faded in
over its last N, so the end runs on into the start (the website hero)."""

import json
import re
import subprocess
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

from . import cards, clean, lut, measure, meta, presets, sound
from .capture import ROOT, read_marks, sha256
from .plate import GRID

FONT_MONO = ROOT / "userland/assets/fonts/JetBrainsMono-Regular.ttf"
MARK = re.compile(r"^@(?P<step>.+?)(?:#(?P<nth>\d+))?(?P<off>[+-]\d+)?$")


class EdlError(ValueError):
    pass


@dataclass
class Piece:
    kind: str  # "take", "card" or "still"
    src: Path
    start: int
    frames: int
    shot: dict = field(default_factory=dict)
    held: int = 0  # card frames drawn; the rest is the last one held
    timer: tuple = None  # (label, start, stop, text file) of a speed clock
    beside: tuple = None  # (companion master, frame offset, label files, input index)
    speed: int = 1  # a time-lapse shows every Nth frame of the master


def load_edl(path):
    with open(path, "rb") as f:
        edl = tomllib.load(f)
    film = edl.get("film", {})
    for k in ("id", "title", "licence", "raster", "fps"):
        if k not in film:
            raise EdlError(f"edl: [film] has no {k}")
    edl["_dir"] = Path(path).resolve().parent
    return edl


def point(p, marks):
    """A shot point as a frame of its master."""
    if isinstance(p, int):
        return p
    m = MARK.match(str(p))
    if not m:
        raise EdlError(f"edl: {p!r} is neither a frame nor a step mark")
    hits = [f for f, s in marks if s.startswith(m["step"])]
    nth = int(m["nth"] or 1)
    if len(hits) < nth:
        raise EdlError(f"edl: no step {nth} starting {m['step']!r} in the take")
    return hits[nth - 1] + int(m["off"] or 0)


def companion_of(take, a, beside, cache, i, check=True):
    """The companion screen of a take, for a shot that starts on master
    frame `a`: its master, the frame offset between the two grabs, and
    the two pane labels written to files for drawtext."""
    info = json.loads((take / "take.json").read_text())
    path = take / "companion.mkv"
    if check and sha256(path) != info.get("companion_sha256"):
        raise EdlError(f"edl: the companion of {take.name} is missing or not the one filmed")
    offset = int(info["companion_offset"])
    if a - offset < 0:
        raise EdlError(f"edl: the shot starts before the companion screen was filmed ({take.name})")
    cache.mkdir(parents=True, exist_ok=True)
    left, right = cache / f"pane-{i + 1}-a.txt", cache / f"pane-{i + 1}-b.txt"
    left.write_text(beside.get("left", "NØNOS").upper(), encoding="utf-8")
    right.write_text(beside["label"].upper(), encoding="utf-8")
    return (path, offset, (left, right), None)


def panes(p, i, size, fps, look, even):
    """The guest and its companion side by side on the grid, each under
    its label in the telemetry face: one uncut frame."""
    w, h = size
    k = min(w, h) / 1080
    m, gap = GRID["margin_px"] * k, 24 * k
    pw = int((w - 2 * m - gap) / 2) // 2 * 2
    ph = int(pw * 9 / 16) // 2 * 2
    y, x1, x2 = int((h - ph) / 2), int(m), int(m + pw + gap)
    path, offset, (left, right), c = p.beside
    font = (f"fontfile='{FONT_MONO}':fontsize={round(GRID['telemetry_px'] * k)}:"
            f"fontcolor=white@{GRID['telemetry_alpha']}:y={int(y - 28 * k)}")
    span = f"start_frame={{}}:end_frame={{}},setpts=PTS-STARTPTS,scale={pw}:{ph}:flags=lanczos"
    return (f"[{i}:v]trim={span.format(p.start, p.start + p.frames)}[pa{i}];"
            f"[{c}:v]trim={span.format(p.start - offset, p.start - offset + p.frames)}[pb{i}];"
            f"color=c=black:s={w}x{h}:r={fps}:d={p.frames / fps}[bg{i}];"
            f"[bg{i}][pa{i}]overlay={x1}:{y}:shortest=1[pc{i}];[pc{i}][pb{i}]overlay={x2}:{y}:shortest=1,"
            f"drawtext={font}:textfile='{left}':x={x1},drawtext={font}:textfile='{right}':x={x2}"
            f"{look},trim=end_frame={p.frames},{even}[v{i}]")


def at_timer(p, timed):
    """A point "timer+F" or "timer-F": F frames from where the clock of
    the shot stops, so a shot never ends before its clock does."""
    if timed is None:
        raise EdlError(f"edl: {p!r} names a timer the shot does not have")
    m = re.match(r"^timer([+-]\d+)?$", p)
    if not m:
        raise EdlError(f"edl: {p!r} is not a timer point")
    return timed[1] + int(m.group(1) or 0)


def size_of(raster):
    w, h = raster.split("x")
    return int(w), int(h)


def measured(spec, base, masters):
    """A card with its figure read from a take: `measure = { master,
    pattern }` takes the last match of the pattern (its first group) in
    that take serial log, and the source line names the take image and
    command (take.json). A stat card with a typed figure is refused: every
    number on screen comes from a run."""
    spec = dict(spec)
    m = spec.pop("measure", None)
    if spec.get("kind") == "stat" and m is None:
        raise EdlError("edl: a stat card reads its figure from a take (measure), never from the EDL")
    if m is None:
        return spec
    if m["master"] not in masters:
        raise EdlError(f"edl: a card measures unknown master {m['master']}")
    take = base / masters[m["master"]]["take"]
    found = re.findall(m["pattern"], (take / "serial.log").read_text(errors="replace"))
    if not found:
        raise EdlError(f"edl: no {m['pattern']!r} in the {m['master']} take")
    info = json.loads((take / "take.json").read_text())
    last = found[-1]
    spec["figure"] = last if isinstance(last, str) else last[0]
    spec["source"] = (f"main {info.get('commit', '?')[:10]} / image {info['image_sha256'][:8]} / "
                      f"{info.get('measure_command', m['master'])}")
    return spec


def resolve(edl, base=None, cache=None, check=True):
    """Each shot as a Piece, masters checked and cards drawn. A film with
    `hold` in [film] says why it may not be cut yet (a gate still open, a
    screen not yet drawn by the system) and is refused."""
    base = Path(base or edl["_dir"])
    film = edl["film"]
    if check and film.get("hold"):
        raise EdlError(f"edl: {film['id']} is held: {film['hold']}")
    size, fps = size_of(film["raster"]), film["fps"]
    takes = {}
    for name, m in edl.get("masters", {}).items():
        take = base / m["take"]
        if check and sha256(take / "master.mkv") != m["sha256"]:
            raise EdlError(f"edl: master {name} is not the one the edit names (sha256)")
        takes[name] = (take / "master.mkv", read_marks(take / "marks.tsv"))
    pieces = []
    for i, s in enumerate(edl.get("shot", [])):
        if "card" in s:
            spec = measured(s["card"], base, edl.get("masters", {}))
            d, n = cards.frames(spec, size, fps, cache or base / ".cards", film.get("style", "plate"))
            pieces.append(Piece("card", d, 0, int(s["frames"]), s, n))
            continue
        if "still" in s:
            src = ROOT / s["still"]
            if check and (not src.is_file() or sha256(src) != s.get("sha256")):
                raise EdlError(f"edl: still {s['still']} is missing or not the one the edit names (sha256)")
            pieces.append(Piece("still", src, 0, int(s["frames"]), s, 1))
            continue
        if s.get("master") not in takes:
            raise EdlError(f"edl: shot {i + 1} names no known master")
        src, marks = takes[s["master"]]
        timed = None
        if "timer" in s:
            t = s["timer"]
            stop = t.get("stop", "settle")
            timed = measure.timing(src.parent, point(t["start"], marks),
                                   stop if stop in measure.RULES else point(stop, marks), fps)
        a, b = (at_timer(s[k], timed) if str(s[k]).startswith("timer") else point(s[k], marks)
                for k in ("in", "out"))
        if b <= a:
            raise EdlError(f"edl: shot {i + 1} ends before it starts ({a} to {b})")
        speed = int(s.get("speed", 1))
        if speed > 1 and "timer" not in s:
            raise EdlError(f"edl: shot {i + 1} is a time-lapse with no clock; a time-lapse shows the true time")
        piece = Piece("take", src, a, -(-(b - a) // speed), s)
        piece.speed = speed
        if "beside" in s:
            piece.beside = companion_of(src.parent, a, s["beside"], Path(cache or base / ".cards"), i, check)
        if timed:
            start, stop = timed
            text = Path(cache or base / ".cards") / f"timer-{i + 1}-{start}-{stop}.txt"
            text.parent.mkdir(parents=True, exist_ok=True)
            text.write_text(measure.stopwatch(t["label"], a, start, stop, fps, speed), encoding="utf-8")
            piece.timer = (t["label"], start, stop, text)
        pieces.append(piece)
    return pieces


def timeline(pieces):
    """(first frame in the cut, frames) of each piece: a cross-fade
    overlaps a piece with the one before it."""
    out, at = [], 0
    for i, p in enumerate(pieces):
        fade = pieces[i - 1].shot.get("fade", 0) if i else 0
        at -= fade
        out.append((at, p.frames))
        at += p.frames
    return out


def seek(p, fps):
    """The input arguments that open a take at its shot. Every frame of a
    master is a key frame; half a frame early lands on the shot's first
    frame whatever way the container rounded its time."""
    return ["-ss", f"{(p.start - 0.5) / fps:.6f}"] if seeks(p) else []


def seeks(p):
    return p.kind == "take" and p.start > 0 and not p.beside


def chain(p, i, size, fps, grade):
    w, h = size
    first = 0 if seeks(p) else p.start
    # One rate and one time base on every chain, so xfade and concat take
    # a card (image frames) beside a take (Matroska) alike.
    even = f"fps={fps},settb=1/{fps},format=gbrp"
    fit = (f"scale={w}:{h}:force_original_aspect_ratio=decrease:flags=lanczos,"
           f"pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black")
    if p.kind in ("card", "still"):
        hold = max(0, p.frames - p.held)
        crop = p.shot.get("crop") if p.kind == "still" else None
        if crop:
            fit = f"crop={crop[2]}:{crop[3]}:{crop[0]}:{crop[1]}," + fit
        return (f"[{i}:v]{fit},tpad=stop_mode=clone:stop={hold},trim=end_frame={p.frames},"
                f"setpts=PTS-STARTPTS,{even}[v{i}]")
    crop = p.shot.get("crop")
    cut = f"crop={crop[2]}:{crop[3]}:{crop[0]}:{crop[1]}," if crop else ""
    look = f",lut3d=file='{grade}'" if grade else ""
    if p.beside:
        return panes(p, i, size, fps, look, even)
    if p.timer:
        # The speed clock, bottom left on the grid, in the label face.
        k = min(w, h) / 1080
        look += (f",drawtext=fontfile='{FONT_MONO}':textfile='{p.timer[3]}':expansion=normal:"
                 f"fontsize={round(40 * k)}:fontcolor=white:box=1:boxcolor=black@0.78:"
                 f"boxborderw={round(16 * k)}:x={round(96 * k)}:y=h-{round(150 * k)}")
    if p.speed > 1:
        # Every Nth real frame, none blended: the time-lapse shows only
        # frames the machine drew.
        lapse = (f"select='not(mod(n\\,{p.speed}))',setpts=N/{fps}/TB,")
        return (f"[{i}:v]trim=start_frame={first}:end_frame={first + p.frames * p.speed},setpts=PTS-STARTPTS,"
                f"{lapse}{cut}{fit}{look},{even},trim=end_frame={p.frames}[v{i}]")
    return (f"[{i}:v]trim=start_frame={first}:end_frame={first + p.frames},setpts=PTS-STARTPTS,"
            f"{cut}{fit}{look},{even}[v{i}]")


def graph(pieces, size, fps, grade, sounds, loop=0):
    parts = [chain(p, i, size, fps, grade) for i, p in enumerate(pieces)]
    acc, at = "v0", pieces[0].frames
    for i in range(1, len(pieces)):
        fade = pieces[i - 1].shot.get("fade", 0)
        nxt = f"x{i}"
        if fade:
            off = (at - fade) / fps
            parts.append(f"[{acc}][v{i}]xfade=transition=fade:duration={fade / fps}:offset={off}[{nxt}]")
            at += pieces[i].frames - fade
        else:
            parts.append(f"[{acc}][v{i}]concat=n=2:v=1:a=0[{nxt}]")
            at += pieces[i].frames
        acc = nxt
    if loop:
        # The first `loop` frames are cut from the head and cross-faded in
        # over the tail: the last frame runs on into the new first one.
        if sounds or at < 3 * loop:
            raise EdlError("edl: a loop takes no sound and a cut three times the loop or longer")
        parts.append(f"[{acc}]split[la][lb];[la]trim=start_frame={loop},setpts=PTS-STARTPTS[lt];"
                     f"[lb]trim=end_frame={loop},setpts=PTS-STARTPTS[lh];"
                     f"[lt][lh]xfade=transition=fade:duration={loop / fps}:offset={(at - 2 * loop) / fps}[lp]")
        acc, at = "lp", at - loop
    parts.append(f"[{acc}]trim=end_frame={at},format=bgr0[vout]")
    n = len(pieces)
    if sounds:
        mixes = []
        for j, (a, frame, gain) in enumerate(sounds):
            ms = round(frame * 1000 / fps)
            parts.append(f"[{n + j}:a]aresample=48000,volume={gain}dB,adelay={ms}|{ms},"
                         f"aformat=sample_fmts=fltp:channel_layouts=stereo[a{j}]")
            mixes.append(f"[a{j}]")
        # The mix at the loudness of the website boot sound (sound.py).
        parts.append(f"{''.join(mixes)}amix=inputs={len(mixes)}:normalize=0:duration=longest,"
                     f"atrim=end={at / fps},loudnorm=I={sound.LOUDNESS_LUFS}:TP={sound.TRUE_PEAK_DB},"
                     f"aresample=48000[aout]")
    return ";".join(parts), at


def command(edl, pieces, out, base=None):
    """The one ffmpeg command line of the cut."""
    film = edl["film"]
    size, fps = size_of(film["raster"]), film["fps"]
    base = Path(base or edl["_dir"])
    inputs = []
    for p in pieces:
        if p.kind == "card":
            inputs += ["-framerate", str(fps), "-i", str(p.src / "%06d.png")]
        elif p.kind == "still":
            inputs += ["-framerate", str(fps), "-i", str(p.src)]
        else:
            inputs += [*seek(p, fps), "-i", str(p.src)]
    sounds = []
    for a in edl.get("audio", []):
        f = base / a["file"]
        if sha256(f) != a["sha256"]:
            raise EdlError(f"edl: sound {a['file']} is not the one the edit names (sha256)")
        inputs += ["-i", str(f)]
        sounds.append((f, int(a.get("at", 0)), float(a.get("gain_db", 0))))
    for p in pieces:
        if p.beside:
            p.beside = (*p.beside[:3], inputs.count("-i"))
            inputs += ["-i", str(p.beside[0])]
    grade = lut.path(film.get("grade", "neutral"), base / ".cards")
    fg, frames = graph(pieces, size, fps, grade, sounds, int(film.get("loop", 0)))
    maps = ["-map", "[vout]"] + (["-map", "[aout]", *presets.master_audio()] if sounds else [])
    cmd = ["ffmpeg", "-hide_banner", "-nostdin", "-y", "-filter_threads", "1",
           "-filter_complex_threads", "1", *inputs, "-filter_complex", fg, *maps,
           "-r", str(fps), *presets.master(), *presets.STRIP,
           *meta.tags(film["title"], film["licence"], "mkv"), str(out)]
    return cmd, frames


def build(path, out, base=None, cache=None):
    """Cut the film the EDL at `path` names to `out`; its timeline."""
    edl = load_edl(path)
    pieces = resolve(edl, base, cache)
    cmd, frames = command(edl, pieces, out, base)
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        raise EdlError(f"edl: ffmpeg could not cut {edl['film']['id']}: {r.stderr.strip()[-800:]}")
    clean.clean(out)
    return {"frames": frames, "timeline": timeline(pieces), "pieces": pieces}

#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Writes every film EDL in this folder from the shot lists below, so the
hero, its cuts and the chapters share their shots. A master is named by
its take folder, takes/<scene>-<raster>; once that take exists its master
sha256 goes into the EDL, and until then the EDL says `pending`, which a
build refuses.

    python3 tools/nonos-media/films/make.py [--takes DIR]   write the EDLs
    python3 tools/nonos-media/films/make.py --check          they are current

Times are frames at 60 per second. A point "@STEP+F" is F frames after
the step of the take that starts with STEP began (edl.py)."""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LICENCE = "CC-BY-4.0"
TITLE = "NØNOS 0.9.4"
DESK = "@shot:desktop"
# The loader once every check has passed (the official mark filled, the lines
# of the checks), held as a still of its screen golden; (path from the repository root, sha256), or
# None while the golden is not in the tree.
LEDGER = {
    "1080p60": ("userland/boot_screen_proofs/tests/goldens/ledger_6_verified_1920x1080.png",
                "92b168c1ff4d0ecff3682ae0a7454f5e7515e3c921962bc81c322da7b17eeaeb"),
    "2160p60": ("userland/boot_screen_proofs/tests/goldens/ledger_6_verified_3840x2160.png",
                "07bdbfdd3c56a14c498321f2169473b130dde11841b4e701098bc02ca0f9ee71"),
}
# Why a shielded payment cannot be filmed yet (PRIVATE): the shield service
# is not on the depth-26 pool, the Local dev chain has no pool or recipient
# from the kit, and five presses of a payment need the pointer.
SHIELD_HOLD = ("the shield service on the depth-26 pool, a dev kit pool and recipient on Local dev chain, "
               "and keyboard keys for the five pointer-only presses of a payment")
# A chapter card line, where the screen needs one.
SHOWCASE_HOLD = ("rg and git on a source disk given to the take, a SimpleX relay the take can reach and a real "
                 "second machine, and the wallet on a named copy of mainnet")
# The showcase, rough cut: the take of scenes/showcase-cut.steps from power on
# to power off, each wait the scene marks WAIT cut out between two windows,
# and setup left out; what stays runs in real time.
SHOWCASE_CUT = [
    (0, "@idle:2:240"),
    ("@typed:quiet harbour lantern#2-30", "@then:[LINUX] installed+60"),
    ("@read:31-60", "@idle:3:300+60"),
    ("@read:32-60", "@idle:3:301+60"),
    ("@read:9-60", "@then:engine: coder-1.5b+60"),
    ("@read:45-60", "@then:before any code+60"),
    ("@read:22-60", "@then:passed, 0 failed+60"),
    ("@read:21-60", "@until:[ZS] every other cpu+120"),
]
SHOWCASE_CUT_HOLD = ("the take of the development image with the agent, Tide and the models drive, and a SimpleX "
                     "relay the take can reach with a real second machine")
# The New Year greeting, cut on the bars of its song: 120 frames a bar. The
# menu is a boot of its own (scenes/new-year-menu.steps, MENU the frame it
# stands from), the rest one take of scenes/new-year.steps. The system passes
# quickly; the writing of the program has the most time, close on the text.
# The last shot starts two bars before the drop, and its first rocket bursts
# on it: BURST frames into the last wait of the scene.
BURST = 81
MENU = 1216
NEW_YEAR_BARS = "5,16,8,7,2"
TOP, FOOT, NAME = [0, 60, 1280, 720], [0, 360, 1280, 720], [0, 540, 960, 540]
NEW_YEAR = [
    ("new-year-menu", MENU, MENU + 240, "", 0),
    ("new-year", "@logged:[SETUP] keyboard held-303", "@logged:[SETUP] keyboard held-183", "", 0),
    ("new-year", "@read:8", "@read:8+60", "", 0),
    ("new-year", "@read:20", "@read:20+60", "", 0),
    ("new-year", "@read:12#3", "@read:12#3+60", "", 0),
    ("new-year", "@read:10#2", "@read:10#2+60", "", 0),
    ("new-year", "@read:15", "@read:15+120", "", 0),
    ("new-year", "@read:24#2", "@read:24#2+120", "", 0),
    ("new-year", "@read:30", "@read:30+120", "", 0),
    ("new-year", "@wait:8", "@wait:8+120", "", 0),
    ("new-year", "@wait:9+60", "@wait:9+180", "", 0),
    ("new-year", "@typed:/home/nonos/newyear.py+110", "@typed:/home/nonos/newyear.py+350", "", 0, NAME),
    ("new-year", "@wrote:import math", "@wrote:import math+480", "", 0, TOP),
    ("new-year", "@wrote:for n, word", "@wrote:for n, word+480", "", 0, FOOT),
    ("new-year", "@wrote:def fly", "@wrote:def fly+240", "", 0, FOOT),
    ("new-year", "@wrote:for up, text", "@wrote:for up, text+480", "", 0, FOOT),
    ("new-year", "@wrote:time.sleep(12)", "@wrote:time.sleep(12)+120", "", 0, FOOT),
    ("new-year", f"@wait:40{BURST - 240:+d}", f"@wait:40{BURST + 1080:+d}", "", 0),
]
LINES = {"shield": "Local dev chain. No public network.", "nox": "Local dev chain. No public network.",
         "apple": "The real serial boot of the aarch64 kernel, emulated under QEMU."}

# Each shot: (scene, in, out, caption key or "", fade frames into the next).
HERO = [
    ("card", {"kind": "mark", "headline": "NØNOS", "label": "0.9.4"}, 150, "", 20),
    ("still", LEDGER, 240, "media.hero.boot", 12),
    ("boot", "@shot:desktop-first-300", "@shot:desktop-first+60", "", 12),
    ("desktop", "@key:ctrl+alt+t-60", "@key:ctrl+alt+t+240", "media.hero.desktop", 0),
    ("card", {"kind": "card", "label": "City / Agora", "headline": "The machine at work"}, 120, "", 12),
    ("city", "@until:[CITY-FT]", "@until:[CITY-FT]+360", "media.hero.city", 8),
    ("city", "@key:a", "@key:a+300", "", 12),
    ("card", {"kind": "card", "label": "Tide", "headline": "A model on the metal"}, 120, "", 12),
    ("tide", "@type:qwen qwen3", "@type:qwen qwen3+300", "media.hero.tide", 8),
    ("tide", "@shot:answer-240", "@shot:answer", "", 12),
    ("python", "@type:linux python3 /usr", "@type:linux python3 /usr+360", "media.hero.python", 8),
    ("python", "@type:linux python3 -m pip", "@type:linux python3 -m pip+240", "", 12),
    ("docs", "@type:docs", "@type:docs+300", "media.hero.docs", 12),
    ("nsh", "@type:nsh", "@type:nsh+300", "media.hero.nsh", 12),
    ("proofs", "@type:receipt", "@type:receipt+360", "media.hero.proof", 20),
    ("card", {"kind": "mark", "headline": "NØNOS", "label": "Boot it and check"}, 240, "media.hero.end", 0),
]
# The cuts take shots of the hero by index, with their own lengths.
CUT_30 = [(0, 90), (1, 300), (5, 240), (8, 300), (10, 240), (14, 300), (15, 180)]
CUT_15 = [(1, 240), (5, 180), (8, 180), (14, 180), (15, 120)]

# Each chapter: number, label, headline, and its take windows, each one
# hung from a single step so its length is fixed here, not by the take.
CHAPTERS = {
    "kernel": ("01", "Kernel and proofs", "Proven from the first instruction",
               [("kernel", "@key:ctrl+alt+esc", "@key:ctrl+alt+esc+600"), ("kernel", "@type:audit", "@type:audit+900")]),
    "city": ("02", "City and Agora", "The machine at work, in the open",
             [("city", "@until:[CITY-FT]", "@until:[CITY-FT]+900"), ("city", "@key:a", "@key:a+600"),
              ("city", "@key:k", "@key:k+600")]),
    "tide": ("03", "Tide", "A model on the metal",
             [("tide", "@type:qwen tiers", "@type:qwen tiers+360"), ("tide", "@type:qwen qwen3", "@type:qwen qwen3+600"),
              ("tide", "@shot:answer-600", "@shot:answer+60")]),
    "privacy": ("04", "Privacy", "Amnesic by default",
                [("privacy-route", "@type:nym", "@type:nym+480"), ("privacy-route", "@type:browser", "@type:browser+600"),
                 ("privacy-route", "@type:wallet", "@type:wallet+480"), ("privacy-airgap", "@shot:menu-60", "@shot:menu+150"),
                 ("privacy-airgap", "@type:nym", "@type:nym+360"), ("privacy-airgap", "@type:audit", "@type:audit+600"),
                 ("privacy-amnesic-1", "@type:linux", "@type:linux+420"),
                 ("privacy-amnesic-2", "@type:linux", "@type:linux+420"), ("proofs", "@type:receipt", "@type:receipt+600")]),
    "shield": ("05", "Shielded pool", "Private, and proven sound",
               [("transfer", "@shot:wallet-120", "@shot:wallet+480"), ("transfer", "@shot:proof-600", "@shot:proof+180")]),
    "nox": ("06", "NOX", "Signed apps, and a chain of its own",
            [("nox-install", "@type:market list", "@type:market list+480"),
             ("nox-install", "@shot:installed-300", "@shot:installed+60"), ("nox-install", "@type:linux", "@type:linux+600"),
             ("wallet-devchain", "@shot:wallet-devchain-120", "@shot:wallet-devchain+600")]),
    "nsh": ("07", "nsh and confidential compute", "Check the host, then trust the shell",
            [("nsh", "@type:nsh", "@type:nsh+1500")]),
    "linux": ("08", "Linux personality", "Linux programs, in a box",
              [("linux-apps", "@shot:telegram-300", "@shot:telegram+60"),
               ("linux-apps", "@shot:keepassxc-240", "@shot:keepassxc+60"),
               ("linux-apps", "@type:linux --box offline", "@type:linux --box offline+600"),
               ("linux-apps", "@type:linux --box allow", "@type:linux --box allow+480"),
               ("python", "@type:linux python3 /usr", "@type:linux python3 /usr+900")]),
    "apple": ("09", "Apple silicon", "The same system on an M-series Mac",
              [("apple", 0, 1200), ("apple", "@shot:serial-boot-600", "@shot:serial-boot")]),
}
VERTICAL = [1312, 0, 1215, 2160]
SQUARE = [840, 0, 2160, 2160]

# Speed: each clock starts on a step mark and stops where the screen
# settles, or for City on its first frame (nonos_media/measure.py). A long
# wait is cut out between two windows; the clock, counted from the master
# frame, jumps to the true elapsed time across the cut.
SETTLE, FIRST = "settle", "first-frame"
SPEED = [
    ("speed", "timer-240", "timer+60", {"label": "Power-on to desktop", "start": 0, "stop": "@wait:4#1"}),
    ("speed", "@key:ctrl+alt+t#1-30", "timer+60", {"label": "Terminal", "start": "@key:ctrl+alt+t#1", "stop": SETTLE}),
    ("speed", "@key:ret#1-30", "timer+60", {"label": "Browser", "start": "@key:ret#1", "stop": SETTLE}),
    ("speed", "@key:ret#2-30", "timer+60", {"label": "Docs", "start": "@key:ret#2", "stop": SETTLE}),
    ("speed", "@key:ret#3-30", "timer+120", {"label": "City, first frame", "start": "@key:ret#3", "stop": FIRST}),
    ("speed", "@key:ret#4-30", "@key:ret#4+240", {"label": "Telegram, Linux", "start": "@key:ret#4", "stop": SETTLE}),
    ("speed", "timer-180", "timer+90", {"label": "Telegram, Linux", "start": "@key:ret#4", "stop": SETTLE}),
]
# Films beside the chapters: (id, label, headline, line, windows, hold).
DEV = [
    ("dev-python", "Python", "Written and run on the machine", "CPython 3.12 in the Linux personality.",
     [("python-code", "@type:linux nano", "@shot:code+60"), ("python-code", "@type:linux python3 /home", "@type:linux python3 /home+480")],
     None),
    ("dev-pip", "Python", "pip, offline, from the package drive", "",
     [("python-pip", "@type:linux python3 -m pip install", "@type:linux python3 -m pip install+300"),
      ("python-pip", "@shot:pip-installed-240", "@shot:pip-installed+60"),
      ("python-pip", "@type:linux python3 -m pip show", "@type:linux python3 -m pip show+480")],
     "gate O-R5 open: pip installs offline from the package drive"),
    ("dev-go", "Go", "Built and run on the machine", "",
     [("go-build", "@type:linux sh", "@type:linux sh+240"), ("go-build", "@type:linux go build", "@type:linux go build+240"),
      ("go-build", "@shot:built-180", "@shot:built+60"), ("go-build", "@type:linux /home", "@shot:ran+60")],
     "gate O-R11 open: go build builds a real program"),
]
# Documentation clips, one a user task: (task, title, scene, windows with
# their caption keys, hold). No music; captions on every window.
LEDGER_HOLD = "the loader does not draw the boot ledger yet; the old boot screen is never filmed"
DOCS = [
    ("install", "Install to disk", "install-disk",
     [("@shot:menu-60", "@shot:menu+120", "menu"), ("@shot:setup-60", "@shot:setup+180", "setup"),
      ("@shot:review-120", "@shot:review+120", "review"), ("@shot:installed-300", "@shot:installed+60", "done")], LEDGER_HOLD),
    ("first-run", "First-run setup", "first-run",
     [("@shot:01-keyboard-60", "@shot:01-keyboard+180", "keyboard"), ("@shot:04-mode-amnesic-60", "@shot:04-mode-amnesic+180", "mode"),
      ("@shot:11-software-60", "@shot:11-software+180", "software"), ("@shot:13-review-60", "@shot:13-review+180", "review"),
      ("@shot:20-desktop-60", "@shot:20-desktop+180", "desktop")], None),
    ("verify", "Verify a release", "verify-release",
     [(0, 600, "ledger"), ("@type:receipt", "@type:receipt+600", "receipt")], LEDGER_HOLD),
    ("nsh", "Connect over nsh", "nsh",
     [("@type:nsh", "@shot:nsh-attest+120", "attest"), ("@type:uname", "@shot:nsh-shell+120", "shell")], None),
    ("terminal", "Use the Terminal", "terminal",
     [("@type:help", "@shot:help+300", "help"), ("@type:ls", "@shot:pipes+240", "pipes")], None),
    ("nox-install", "Install from NOX", "nox-install",
     [("@type:market list", "@shot:catalogue+120", "list"), ("@type:market install", "@shot:installed+60", "install"),
      ("@type:linux", "@shot:ran+60", "run")], None),
    ("python", "Run Python", "python-code",
     [("@type:linux nano", "@shot:code+60", "write"), ("@type:linux python3 /home", "@shot:run+60", "run")], None),
    ("linux-app", "Run a Linux app", "linux-apps",
     [("@type:linux telegram-desktop", "@type:linux telegram-desktop+300", "open"),
      ("@shot:telegram-180", "@shot:telegram+60", "window"),
      ("@type:linux --box offline", "@shot:refused-net+60", "refused")], None),
    ("transfer", "Make a private transfer", "transfer",
     [("@shot:wallet-60", "@shot:wallet+480", "wallet"), ("@shot:proof-480", "@shot:proof+120", "proof")], SHIELD_HOLD),
    ("airgap", "Switch to Air-Gapped", "privacy-airgap",
     [("@shot:menu-60", "@shot:menu+150", "menu"), ("@type:nym", "@shot:no-route+60", "nym"),
      ("@type:audit", "@shot:audit-airgap+120", "audit")], LEDGER_HOLD),
    ("proof", "Read a proof", "proofs",
     [("@type:receipt", "@shot:receipt+180", "receipt"), ("@type:audit", "@shot:audit+180", "audit")], None),
]


def pinned(path):
    """The sha256 of a sound once `media sound` has written it."""
    p = Path(path)
    return hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else "pending"


def masters(scenes, raster, takes):
    out = {}
    for s in sorted(scenes):
        folder = f"takes/{s}-{raster}"
        info = Path(takes) / f"{s}-{raster}" / "take.json"
        sha = json.loads(info.read_text()).get("master_sha256") if info.exists() else None
        out[s] = {"take": "../" + folder, "sha256": sha or "pending"}
    return out


def q(v):
    return json.dumps(v, ensure_ascii=False)


def card_toml(c):
    return "{ " + ", ".join(f"{k} = {q(v)}" for k, v in c.items()) + " }"


def toml(film, ms, shots, audio=None):
    lines = ["# Written by tools/nonos-media/films/make.py; do not edit.", "[film]"]
    lines += [f"{k} = {q(v)}" for k, v in film.items()]
    lines += ["", "[masters]"] + [f"{k} = {{ take = {q(v['take'])}, sha256 = {q(v['sha256'])} }}" for k, v in ms.items()]
    for s in shots:
        lines += ["", "[[shot]]"]
        if s[0] == "card":
            lines += [f"card = {card_toml(s[1])}", f"frames = {s[2]}"]
        elif s[0] == "still":
            path, sha = s[1] or ("pending", "pending")
            lines += [f"still = {q(path)}", f"sha256 = {q(sha)}", f"frames = {s[2]}"]
            if len(s) > 5 and s[5]:
                lines.append(f"crop = {q(s[5])}")
        else:
            lines += [f"master = {q(s[0])}", f"in = {q(s[1])}", f"out = {q(s[2])}"]
            if len(s) > 5 and s[5]:
                lines.append(f"crop = {q(s[5])}")
            if len(s) > 6 and s[6]:
                lines.append(f"timer = {card_toml(s[6])}")
            if len(s) > 7 and s[7]:
                lines.append(f"beside = {card_toml(s[7])}")
        if s[3]:
            lines.append(f"caption = {q(s[3])}")
        if s[4]:
            lines.append(f"fade = {s[4]}")
    for a in audio or []:
        lines += ["", "[[audio]]"] + [f"{k} = {q(v)}" for k, v in a.items()]
    return "\n".join(lines) + "\n"


def later(point, frames):
    """A point `frames` later: a frame number, or a step mark with its
    offset moved."""
    if isinstance(point, int):
        return point + frames
    m = re.match(r"^(@.+?)([+-]\d+)?$", point)
    off = int(m.group(2) or 0) + frames
    return f"{m.group(1)}{off:+d}"


def still_for(shot, raster):
    """A hero shot with its still resolved to the golden of `raster`."""
    if shot[0] == "still" and isinstance(shot[1], dict):
        return ("still", shot[1][raster], *shot[2:])
    return shot


def length_of(shot):
    """Frames of a card, or of a take window hung from one step."""
    if shot[0] in ("card", "still"):
        return shot[2]
    if isinstance(shot[1], int):
        return shot[2] - shot[1]
    off = lambda p: int(re.match(r"^@.+?([+-]\d+)?$", p).group(1) or 0)
    return off(shot[2]) - off(shot[1])


def trimmed(shot, frames):
    """A hero shot cut to `frames`: a card held that long, a take from its
    in point that many frames on."""
    if shot[0] in ("card", "still"):
        return (shot[0], shot[1], frames, shot[3], min(shot[4], frames // 4))
    return (shot[0], shot[1], later(shot[1], frames), shot[3], min(shot[4], 8))


def films(takes):
    out = {}
    scenes = {s[0] for s in HERO if s[0] not in ("card", "still")}
    bed = {"file": "../sound/bed.wav", "sha256": pinned(HERE.parent / "sound/bed.wav"), "at": 0, "gain_db": -6, "licence": "CC0-1.0",
           "origin": "media sound bed --seconds 90"}
    for raster, size in (("1080p60", "1920x1080"), ("2160p60", "3840x2160")):
        name = "hero" if raster == "1080p60" else "hero-4k"
        film = {"id": name, "title": TITLE, "licence": LICENCE, "raster": size, "fps": 60, "grade": "film",
                "style": "plate", "deliver": [f"h264:{size}", f"av1:{size}"], "poster_frame": 900}
        out[name] = toml(film, masters(scenes, raster, takes), [still_for(x, raster) for x in HERO], [bed])
    for length, cut in (("30", CUT_30), ("15", CUT_15)):
        for aspect, size, raster, crop in (("16x9", "1920x1080", "1080p60", None), ("9x16", "1080x1920", "2160p60", VERTICAL),
                                           ("1x1", "1080x1080", "2160p60", SQUARE)):
            shots = []
            for i, n in cut:
                s = trimmed(still_for(HERO[i], raster), n)
                shots.append(s if s[0] == "card" else (*s, crop))
            # The end card takes up the rest, so the cut runs exactly its length.
            run = sum(length_of(x) for x in shots) - sum(x[4] for x in shots[:-1])
            end = shots[-1]
            shots[-1] = (end[0], end[1], end[2] + int(length) * 60 - run, end[3], end[4])
            used = {s[0] for s in shots if s[0] not in ("card", "still")}
            film = {"id": f"hero-{length}-{aspect}", "title": TITLE, "licence": LICENCE, "raster": size, "fps": 60,
                    "grade": "film", "style": "plate", "deliver": [f"h264:{size}", f"av1:{size}"], "poster_frame": 60}
            out[film["id"]] = toml(film, masters(used, raster, takes), shots,
                                   [dict(bed, origin=f"media sound pulse --seconds {length}", file="../sound/pulse.wav",
                                         sha256=pinned(HERE.parent / "sound/pulse.wav"))])
    for key, (num, label, head, parts) in CHAPTERS.items():
        card = {"kind": "card", "label": f"Chapter {num} / {label}", "headline": head}
        if key in LINES:
            card["line"] = LINES[key]
        shots = [("card", card, 180, "", 12)]
        shots += [(sc, a, b, "", 12) for sc, a, b in parts]
        shots.append(("card", {"kind": "mark", "headline": "NØNOS", "label": "0.9.4"}, 150, "", 0))
        film = {"id": f"chapter-{num}-{key}", "title": f"{TITLE}: {label}", "licence": LICENCE, "raster": "1920x1080",
                "fps": 60, "grade": "film", "style": "plate", "deliver": ["h264:1920x1080", "av1:1920x1080",
                                                                          "h264:1280x720"], "poster_frame": 240}
        if key == "shield":
            film["hold"] = SHIELD_HOLD
        out[film["id"]] = toml(film, masters({p[0] for p in parts}, "1080p60", takes), shots,
                               [bed])
    end = ("card", {"kind": "mark", "headline": "NØNOS", "label": "0.9.4"}, 120, "", 0)

    def plain(fid, title, shots, scenes, audio, hold=None, deliver=("h264:1920x1080", "av1:1920x1080"), burn=None):
        film = {"id": fid, "title": f"{TITLE}: {title}", "licence": LICENCE, "raster": "1920x1080", "fps": 60,
                "grade": "film", "style": "plate", "deliver": list(deliver), "poster_frame": 120}
        if not audio:
            film["audio"] = False
        if hold:
            film["hold"] = hold
        if burn:
            film["burn"] = burn
        out[fid] = toml(film, masters(scenes, "1080p60", takes), shots, [bed] if audio else [])

    speed = [("card", {"kind": "card", "label": "Speed", "headline": "Timed from the capture",
                       "line": "QEMU with KVM; every clock counted in frames at 60 per second."}, 150, "", 12)]
    speed += [(sc, a, b, "", 8, None, t) for sc, a, b, t in SPEED] + [end]
    plain("speed", "Speed", speed, {"speed"}, True)
    for fid, label, head, line, windows, hold in DEV:
        card = {"kind": "card", "label": label, "headline": head}
        if line:
            card["line"] = line
        shots = [("card", card, 150, "", 12)] + [(sc, a, b, "", 12) for sc, a, b in windows] + [end]
        plain(fid, label, shots, {w[0] for w in windows}, True, hold)
    # Proven software: one take in real time, no cut, from prove to the end.
    proven = [("card", {"kind": "card", "label": "Proven software", "headline": "Check it yourself"}, 150, "", 0),
              ("prove", "@type:prove", "@shot:end", "", 0, None, None, {"label": "verifier, any browser"}), end]
    plain("proven", "Proven software", proven, {"prove"}, True,
          "prove, About with its QR code and the browser verifier land first")
    for task, name, scene, windows, hold in DOCS:
        shots = [("card", {"kind": "card", "label": "How to", "headline": name}, 120, "", 10)]
        shots += [(scene, a, b, f"media.doc.{task}.{key}", 10) for a, b, key in windows] + [end]
        plain(f"doc-{task}", name, shots, {scene}, False, hold, ("h264:1920x1080", "av1:1920x1080", "h264:1280x720"),
              burn=["h264:1920x1080"])
    # The showcase: one take from the start of QEMU to the power off, in real
    # time, uncut and never sped up, no caption and no fade over it.
    for raster, size in (("1080p60", "1920x1080"), ("2160p60", "3840x2160")):
        name = f"showcase-{size.split('x')[1]}"
        film = {"id": name, "title": f"{TITLE}: One take", "licence": LICENCE, "raster": size, "fps": 60,
                "grade": "neutral", "style": "plate", "audio": False, "deliver": [f"h264:{size}", f"av1:{size}"],
                "poster_frame": 0, "hold": SHOWCASE_HOLD}
        out[name] = toml(film, masters({"showcase"}, raster, takes),
                         [("showcase", 0, "@until:[ZS] every other cpu+120", "", 0)])
    film = {"id": "showcase-cut-1080", "title": f"{TITLE}: Rough cut", "licence": LICENCE, "raster": "1920x1080",
            "fps": 60, "grade": "neutral", "style": "plate", "audio": False,
            "deliver": ["h264:1920x1080", "av1:1920x1080"], "poster_frame": 0, "hold": SHOWCASE_CUT_HOLD}
    out[film["id"]] = toml(film, masters({"showcase-cut"}, "1080p60", takes),
                           [("showcase-cut", a, b, "", 0) for a, b in SHOWCASE_CUT])
    film = {"id": "new-year-1080", "title": "Happy New Year from NØNOS", "licence": LICENCE, "raster": "1920x1080",
            "fps": 60, "grade": "neutral", "style": "plate", "deliver": ["h264:1920x1080"], "poster_frame": 4380}
    tune = {"file": "../sound/new-year.wav", "sha256": pinned(HERE.parent / "sound/new-year.wav"), "at": 0,
            "gain_db": 0, "licence": "CC0-1.0", "origin": f"media sound song --bars {NEW_YEAR_BARS}"}
    out[film["id"]] = toml(film, masters({"new-year-menu", "new-year"}, "1080p60", takes),
                           NEW_YEAR, [tune])
    for loop in (0, 60):
        for raster, size in (("1080p60", "1920x1080"), ("2160p60", "3840x2160")):
            name = f"boot-{'loop' if loop else 'once'}-{size.split('x')[1]}"
            film = {"id": name, "title": TITLE, "licence": LICENCE, "raster": size, "fps": 60, "grade": "neutral",
                    "style": "plate", "audio": False, "deliver": [f"h264:{size}", f"av1:{size}"], "poster_frame": 0}
            if loop:
                film["loop"] = loop
            film["hold"] = LEDGER_HOLD
            out[name] = toml(film, masters({"boot"}, raster, takes), [("boot", 0, "@shot:desktop-first+120", "", 0)])
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--takes", default=str(HERE.parent / "takes"))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    stale = []
    for name, text in films(a.takes).items():
        p = HERE / f"{name}.toml"
        if a.check:
            if not p.exists() or p.read_text(encoding="utf-8") != text:
                stale.append(p.name)
        else:
            p.write_text(text, encoding="utf-8")
    if stale:
        sys.exit(f"films: not current, run films/make.py: {', '.join(stale)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

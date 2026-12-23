# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a terminal can do, asked of the terminal: whether it shows pictures,
how large a cell is, whether it takes 24-bit colours and whether its background
is light. One that has not answered in a tenth of a second is taken as the
environment says, and shows no pictures."""

import os
import re
import select
import time
from dataclasses import dataclass

from .keys import decode

WAIT = 0.1
# One dot as a kitty picture, asked and not shown; the size of a cell; a colour
# set and read back; the background; and last what every terminal answers.
ASK = ("\x1b_Gi=7999,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\" "\x1b[16t" "\x1b[48;2;1;2;3m\x1bP$qm\x1b\\\x1b[0m" "\x1b]11;?\x1b\\" "\x1b[c")


@dataclass
class Able:
    way: str = "plain"
    colours: int = 256
    light: bool = False
    cell: tuple = (0, 0)
    typed: bytes = b""          # what the person typed in the meantime


def said(env, plain=False):
    """What the environment alone says."""
    term = env.get("TERM", "")
    if env.get("NO_COLOR") or term.startswith("vt"):
        colours = 0
    elif env.get("COLORTERM", "").lower() in ("truecolor", "24bit") or term.endswith("-direct"):
        colours = 24
    else:
        colours = 256 if "256" in term else 16
    asked = env.get("NONOS_MENU_THEME", "")
    light = asked == "light" if asked in ("light", "dark") else env.get("COLORFGBG", "").rsplit(";", 1)[-1] in ("7", "15")
    colours = min(colours, 16) if plain else colours
    return Able("plain" if colours >= 24 else "bare", colours, light)


def heard(answers, able, env):
    """`able` with what the terminal answered."""
    text = b"\n".join(answers).decode("latin-1")
    cell = re.search(r"\x1b\[6;(\d+);(\d+)t", text)
    if cell:
        able.cell = (int(cell.group(2)), int(cell.group(1)))
    if able.colours == 0 or able.way == "bare" and able.colours != 16:
        return able
    if re.search(r"\x1bP1\$r[0-9;:]*48[:;]2[:;]+1[:;]2[:;]3", text):
        able.colours, able.way = 24, "plain"
    back = re.search(r"\x1b\]11;rgb:([0-9a-fA-F]+)/([0-9a-fA-F]+)/([0-9a-fA-F]+)", text)
    if back and env.get("NONOS_MENU_THEME", "") not in ("light", "dark"):
        parts = [int(p, 16) / (16 ** len(p) - 1) for p in back.groups()]
        able.light = 0.299 * parts[0] + 0.587 * parts[1] + 0.114 * parts[2] > 0.5
    if "\x1b_Gi=7999;OK" in text and able.colours == 24 and all(able.cell):
        able.way = "pictures"
    return able


def ask(read, write, env=None, plain=False, now=time.monotonic):
    """The Able of the terminal behind the two descriptors, raw by now."""
    env = os.environ if env is None else env
    able = said(env, plain)
    if plain or able.colours == 0 or env.get("TERM", "") == "linux":
        return able
    os.write(write, ASK.encode())
    answers, data, end = [], b"", now() + WAIT
    while not any(re.match(rb"\x1b\[\?[0-9;]*c\Z", a) for a in answers):
        ready, _, _ = select.select([read], [], [], max(0, end - now()))
        got = os.read(read, 4096) if ready else b""
        if not got:
            break
        data += got
        keys, data = decode(data, answers=answers)
        able.typed += "".join(k for k in keys if isinstance(k, str) and len(k) == 1).encode()
    able.typed += data
    return heard(answers, able, env)

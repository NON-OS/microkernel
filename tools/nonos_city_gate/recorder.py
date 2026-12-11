# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The recorder gate: on the live city, rewind, fork, then replay the fork
from disk, and read the verdict of the City on whether the replay is the
live city at the record the saved file ends on."""

import re
import time

from .run import City

TAG = "[CITY-REC] "
FORK = re.compile(r"fork ([0-9a-f]{32}) cut from ([0-9a-f]{32}) at record (\d+), parent (.+)$")
REPLAY = re.compile(r"replay (\S+): (\d+) logs, (\d+) records, the live log's first (\d+): same city (yes|no)$")


def said(text):
    """The [CITY-REC] lines' words, in order."""
    return [l.split(TAG, 1)[1].strip() for l in text.splitlines() if TAG in l]


def last(text, start):
    """The last [CITY-REC] line starting with `start`, or None."""
    lines = [l for l in said(text) if l.startswith(start)]
    return lines[-1] if lines else None


def fork(line):
    m = FORK.match(line)
    if not m:
        raise ValueError(f"not a fork line: {line}")
    if m.group(4) != "kept":
        raise ValueError(f"the fork's parent was not kept: {m.group(4)}")
    return {"fork": m.group(1), "parent": m.group(2), "at_record": int(m.group(3))}


def replay(line):
    m = REPLAY.match(line)
    if not m:
        raise ValueError(f"not a replay of the live log: {line}")
    return {"name": m.group(1), "logs": int(m.group(2)), "records": int(m.group(3)),
            "saved_records": int(m.group(4)), "same_city": m.group(5) == "yes"}


def run_recorder(args):
    with City(args) as city:
        serial, qmp = city.serial, city.qmp
        wait = lambda start, what: serial.wait(lambda t: last(t, start), 1, 60, what)
        qmp.key("esc", 5)
        time.sleep(args.live)
        for _ in range(3):
            qmp.key("left", 1)
        wait("live playhead", "the live playhead's move")
        qmp.key("f", 2)
        wait("fork ", "the fork")
        cut = fork(last(serial.text(), "fork "))
        time.sleep(10)
        qmp.key("r", 2)
        wait("recordings", "the recordings list")
        names = last(serial.text(), "recordings").split()[1:]
        name = cut["fork"] + ".nevl"
        if name not in names:
            raise ValueError(f"the fork {name} is not among the recordings {names}")
        for _ in range(names.index(name)):
            qmp.key("down", 0.5)
        qmp.key("ret", 3)
        wait(f"replay {name}:", "the replay")
        out = {"size": args.size, "seek": last(serial.text(), "live playhead"), **cut,
               "replay": replay(last(serial.text(), f"replay {name}:"))}
        if not out["replay"]["same_city"]:
            city.keep(out, TAG.strip())
            raise ValueError(f"the replay of {name} is not the live city: {out['replay']}")
        return city.keep(out, TAG.strip())

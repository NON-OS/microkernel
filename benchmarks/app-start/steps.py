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
"""The steps an explore run sends a guest: keys and clicks at given
seconds, and the screen that starts the count. Boot time differs between
KVM and emulation and from run to run, so a fixed time from boot can land
a click on the wrong page; counted from the first screen that shows a
pixel of a known colour, the same steps work on either."""

from screen import click, qmp

def parse_key(text):
    """`SECONDS:key+key` as (seconds, [qcodes]); ValueError on anything else."""
    at, _, keys = text.partition(":")
    names = [k for k in keys.split("+") if k]
    if not names or not all(k.replace("_", "").isalnum() for k in names):
        raise ValueError(f"a key is SECONDS:name+name, not {text!r}")
    return float(at), names


def parse_click(text):
    """`SECONDS:X,Y`, a left click at that pixel of the screen, as
    (seconds, (x, y)); ValueError on anything else."""
    at, _, where = text.partition(":")
    x, _, y = where.partition(",")
    if not (x.isdigit() and y.isdigit()):
        raise ValueError(f"a click is SECONDS:X,Y, not {text!r}")
    return float(at), (int(x), int(y))


def parse_start(text):
    """`X,Y=RRGGBB` as ((x, y), (r, g, b)); ValueError on anything else."""
    where, _, colour = text.partition("=")
    x, _, y = where.partition(",")
    if not (x.isdigit() and y.isdigit() and len(colour) == 6):
        raise ValueError(f"a start is X,Y=RRGGBB, not {text!r}")
    return (int(x), int(y)), tuple(bytes.fromhex(colour))


def matches(ppm, start):
    """Whether pixel (x, y) of the screendump `ppm` has the colour of `start`."""
    (x, y), rgb = start
    parts = ppm.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    if not (x < w and y < h):
        return False
    at = 3 * (y * w + x)
    return tuple(parts[3][at:at + 3]) == rgb


def send(sock, act, dims):
    """A click, given as (x, y) on a screen of `dims`, or a key chord."""
    if isinstance(act, tuple):
        click(sock, *act, *dims)
    else:
        qmp(sock, "send-key", keys=[{"type": "qcode", "data": k} for k in act])

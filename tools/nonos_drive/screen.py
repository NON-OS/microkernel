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

"""The size a drive is filmed at: nonos-drive --record-size WxH, 1920x1080
unless given. Xvfb's screen, the area ffmpeg films and the window fill.py
holds over it all take this one size, so a 3840x2160 guest (nonos-qemu
--size 3840x2160) is filmed pixel for pixel, not scaled down to fit. The
caption is laid out for 1080 lines and scaled with the height, so it sits in
the same place, at the same share of the screen, at any size."""

import re

DEFAULT = "1920x1080"
SMALLEST = (640, 480)
LARGEST = (7680, 4320)


def parse(text):
    """`text` as (width, height): two numbers joined by x, each even (the
    H.264 4:2:0 frame takes no odd side), from 640x480 to 7680x4320.
    Anything else is refused, before an X display is started."""
    found = re.fullmatch(r"([1-9][0-9]{2,3})x([1-9][0-9]{2,3})", text)
    if found is None:
        raise ValueError(f"nonos-drive: a record size is WIDTHxHEIGHT, as 3840x2160, not {text!r}")
    width, height = int(found[1]), int(found[2])
    if width % 2 or height % 2:
        raise ValueError(f"nonos-drive: a record size has even sides, not {text}")
    if not (SMALLEST[0] <= width <= LARGEST[0] and SMALLEST[1] <= height <= LARGEST[1]):
        raise ValueError(f"nonos-drive: a record size is from 640x480 to 7680x4320, not {text}")
    return width, height


def style(size):
    """The caption at `size`: white on a translucent dark box, centred, its
    middle 153 lines of 1080 above the bottom edge, under a window centred in
    the work area, as the Terminal is, and above the dock, whose tiles sit
    near line 1020 of 1080. One line of about 85 characters fits across a
    16:9 screen."""
    height = parse(size)[1]

    def scaled(lines):
        return round(lines * height / 1080)
    return (f"fontsize={scaled(40)}:fontcolor=white:box=1:boxcolor=black@0.62:"
            f"boxborderw={scaled(22)}:x=(w-text_w)/2:y=h-{scaled(153)}-text_h/2")

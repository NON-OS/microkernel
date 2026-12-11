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
"""The rules of the showcase for a shot. Every shot must show a picture. An app
shot (any screen but the desktop and a text size step) must also differ
from the shot of the desktop over more than one percent of it, differ as much
from the shot of every other screen, and, for an app, be taken while the app
is up: its first frame line said ([APP] <title>: first frame at, from
app_skeleton) and no [EXIT] for its service after that line. A verdict
names each rule it passed, and the first it failed."""

import re

from .shots import differ, judge

# An app shot differing from another over less than this shows the same.
SAME = 0.01


def first_frames(log, title):
    """How many times app `title` said it showed its first frame."""
    return log.count(f"[APP] {title}: first frame at ")


def exited(log, service, after=0):
    """Whether the kernel said `service` ended in `log` past offset `after`."""
    name = re.compile(r"(?<![\w.])" + re.escape(service) + r"(?![\w.])")
    return any("[EXIT]" in l and name.search(l) for l in log[after:].splitlines())


def up(log, title, service):
    """Whether app `title` is up in `log`: its first frame said, and no
    [EXIT] for `service` since (an app already open is brought to the
    front, not opened again)."""
    last = log.rfind(f"[APP] {title}: first frame at ")
    return last >= 0 and not exited(log, service, last)


def is_app(screen):
    """Whether `screen` is an app shot, held to the desktop and the others."""
    return screen != "desktop" and not screen.startswith("text-size")


def own(path, log, app):
    """The rules a shot is held to alone: (passed, failure or None). `app`
    is (title, service) or None."""
    passed = []
    try:
        judge(path)
    except RuntimeError as e:
        return passed, str(e)
    passed.append("shows a picture")
    if app:
        title, service = app
        if not up(log, title, service):
            return passed, f"{service} exited before the shot ([EXIT])"
        passed.append(f"{title}'s first frame said, {service} up with no [EXIT]")
    return passed, None


def against(shots, read):
    """Hold every app shot to the desktop and to each other: `shots` the
    the records of the showcase, `read` the bytes of a file by name. Each verdict gains the
    rules it passed, or its first failure."""
    seen = {s["screen"]: read(s["file"]) for s in shots if s["file"] and not s["verdict"].startswith("FAILED")}
    base = seen.get("desktop")
    for s in shots:
        if s["screen"] not in seen or not is_app(s["screen"]):
            continue
        mine, rules, fail = seen[s["screen"]], [], None
        if base is not None:
            share = differ(base, mine)
            if share < SAME:
                fail = f"equal to the desktop but for {share:.1%}: no app shown"
            else:
                rules.append(f"differs from the desktop over {share:.1%}")
        others = [(differ(seen[o], mine), o) for o in seen if o != s["screen"] and is_app(o)]
        if fail is None and others:
            least, name = min(others)
            if least < SAME:
                fail = f"the same picture as {name} but for {least:.1%}"
            else:
                rules.append(f"differs from every other screen, least {least:.1%} ({name})")
        s["verdict"] = said(s["verdict"].removeprefix("passed: ").split("; ") + rules, fail)


def said(passed, fail):
    """A verdict: the first failed rule, then the rules passed."""
    rules = "; ".join(passed) or "none"
    return f"FAILED: {fail}; passed: {rules}" if fail else f"passed: {rules}"

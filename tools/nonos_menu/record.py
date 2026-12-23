# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What was built and opened in a window from this checkout, by choice: a small file under
target/ that the menu writes when a build or a start it ran ended well. A
choice it does not name was never built, as far as anybody knows."""

import datetime
import hashlib
import json
import os
import tempfile

import nonos_own_image as own
from nonos_config import boots
from nonos_config.file import render

FILE = "target/menu-record.json"
KEPT = 200                      # choices remembered, the latest


def digest(path):
    try:
        with open(path, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()
    except OSError:
        return ""


def key(choice, cat):
    """The sum of what a build reads of a choice: not its name, nor the machine of a start."""
    plain = choice.but(name="", **{f.name: f.absent for f in boots.FIELDS})
    return hashlib.sha256(render(plain, cat).encode()).hexdigest()


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            got = json.load(f)
        return got if isinstance(got, dict) else {}
    except (OSError, ValueError):
        return {}


def proof(root):
    """What the last make image proved of the image it packed."""
    return read(os.path.join(root, own.PROOF))


def built(root):
    """The key of the choice the menu built last."""
    last = read(os.path.join(root, FILE)).get("last", "")
    return last if isinstance(last, str) and proof(root) else ""


def note(root, choice_key, what, day=None):
    """Remember that a choice was `built` or `opened` in a window today. The file is
    replaced whole; one that cannot be written is left as it is."""
    path = os.path.join(root, FILE)
    all_ = read(path)
    some = all_.get("choices") if isinstance(all_.get("choices"), dict) else {}
    mine = dict(some.pop(choice_key, {}) or {})
    mine[what] = (day or datetime.date.today()).isoformat()
    some[choice_key] = mine
    some = dict(list(some.items())[-KEPT:])
    out = {"choices": some, "last": choice_key if what == "built" else all_.get("last", "")}
    tmp = None
    try:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        fd, tmp = tempfile.mkstemp(prefix=".menu-record.", dir=os.path.dirname(path))
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump(out, f, indent=1)
        os.replace(tmp, path)
        return True
    except OSError:
        if tmp and os.path.exists(tmp):
            os.unlink(tmp)
        return False


def says(root, choice_key):
    """How far a choice was tested: "Built on 3 December 2026", or "Opened in
    a window on ...". That window closed without an error, which is all the
    menu sees: whether the system came up is for the person to say."""
    mine = read(os.path.join(root, FILE)).get("choices", {})
    mine = mine.get(choice_key, {}) if isinstance(mine, dict) else {}
    for what, words in (("opened", "Opened in a window"), ("built", "Built")):
        try:
            day = datetime.date.fromisoformat(mine[what])
        except (KeyError, TypeError, ValueError):
            continue
        return f"{words} on {day.day} {day.strftime('%B %Y')}"
    return ""

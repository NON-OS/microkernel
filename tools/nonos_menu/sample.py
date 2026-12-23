# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the tests of the menu start from: an App on the catalogue of this
tree, with a made-up machine that has every tool, and the pages it can reach."""

import tempfile
from pathlib import Path

import nonos_need as need
from nonos_config import catalogue
from nonos_config.goals import GOALS
from nonos_config.verdict import refused
from nonos_own_image import guards

from .app import App
from .canvas import Canvas
from .facts import index
from .machine import Machine
from .screens import screen

ROOT = Path(__file__).resolve().parents[2]
CAT = catalogue.read(str(ROOT))
SITES = guards.sites(str(ROOT))
SIZES = ((80, 24), (99, 40), (100, 30), (117, 34), (118, 30), (120, 34), (160, 48), (240, 70))
LONG = "The longest sentence a check of this computer has, with a name such as qemu-system-x86_64 and a path like /usr/share/OVMF/OVMF_CODE_4M.fd"


def ready(**more):
    """A machine with every tool, or with `more` in place of that."""
    kw = dict(lines=[("ok", "every tool is here")], targets={t: dict(state="yes", lacks=[], first=[], notes=[]) for t in need.TARGETS},
              flake=True, read=True, devices=[])
    return Machine(**{**kw, **more})


def bare():
    """A machine that can do nothing, and says so at length."""
    return ready(lines=[("no", LONG)] * 9, targets={t: dict(state="no", lacks=[LONG], first=[], notes=[LONG]) for t in need.TARGETS})


def app(goal="", machine=None, path=None, refuse=None, root=ROOT):
    """An App on a file that is not there; past the first question where `goal` is a name."""
    m = machine or ready()
    a = App(CAT, str(root), "0.9.9", path or tempfile.gettempdir() + "/no-such-config", machine=lambda: m,
            names=lambda: ["desktop-with-a-very-long-name-01"],
            refused=refuse or (lambda choice, cat: refused(str(ROOT), choice, cat, SITES)))
    if goal:
        a.title, a.choice = goal, a.goal(next(g for g in GOALS if g.name == goal))
        a.stage = "page"
    return a


def reachable(a):
    """Every page a person can come to from the rail, as the path to it."""
    out, todo, seen = [], [(name,) for name, _ in index.RAIL], set()
    while todo:
        path = todo.pop(0)
        if path[-1] in seen:
            continue
        seen.add(path[-1])
        out.append(path)
        for r in index.page(a, path[-1]).rows:
            kind = r.act[0] if r.act else ""
            before = {"open": "", "pick": "pick:", "turn": "part:"}
            if kind in before:
                todo.append(path + (before[kind] + r.act[1],))
    return out


def go(a, path):
    for name in path:
        a.open(name)


def drawn(a, w, h, ascii_only=False):
    a.size = (w, h)
    cv = Canvas(w, h, ascii=ascii_only)
    screen(cv, a)
    return cv


def text(a, w=120, h=34):
    return "\n".join(drawn(a, w, h).flat().lines())

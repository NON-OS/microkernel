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
"""What the dry run holds the run to, against the tree and with no machine:
every step is one nonos-drive takes, every line a step waits for is one the
sources of the image can print, every program typed is one the Terminal
runs and every name killed one a capsule has, the image is the one make full
seals, the machine takes each flag given, and no port is opened outside the
range."""

import re
import sys
from functools import lru_cache
from pathlib import Path

from . import stages as st

ROOT = st.ROOT
WAITS = ("then", "until", "after", "logged", "none", "upto", "ends")
SOURCES = (".rs", ".c", ".h", ".S")
# Sources that state what a line should be rather than print it.
NOT_PRINTING = ("_proofs", "/tests/", "/test/", "/target/")
LITERAL = re.compile(r'b?"((?:[^"\\\n]|\\.)*)"')
HOLE = re.compile(r"\{[^{}]*\}|%[-0-9.]*[sduxlz]+")
TAG = re.compile(r"^\[([A-Z][A-Z0-9-]*)\] ?(.*)$", re.S)
WORD = re.compile(r"[A-Za-z0-9_]+")


@lru_cache(maxsize=None)
def corpus(root=ROOT):
    """(the text of every source of the image, the words in it, its string
    literals that hold a placeholder, split at each). The text is one byte a
    character (narrow), a quarter of what one wide character would make it."""
    texts, words, holes = [], set(), set()
    for top in ("src", "userland"):
        for p in sorted(Path(root, top).rglob("*")):
            rel = "/" + str(p.relative_to(root))
            if p.suffix not in SOURCES or any(n in rel for n in NOT_PRINTING) or not p.is_file():
                continue
            text = p.read_bytes().decode("latin-1")
            texts.append(text)
            words.update(w.group() for w in WORD.finditer(text))
            for m in LITERAL.finditer(text):
                lit = m.group(1).replace("\\n", "").replace('\\"', '"').replace("\\\\", "\\")
                if HOLE.search(lit):
                    holes.add(tuple(HOLE.split(lit)))
    return "\n".join(texts), frozenset(words), tuple(sorted(holes))


def narrow(text):
    """`text` as the corpus holds it: each byte of its UTF-8 a character."""
    return text.encode().decode("latin-1")


def fits(text, pieces):
    """(the length of the fixed text of `pieces`, [what fills each place])
    when a line made of them, with anything at all in each place, begins
    with `text`; None when it cannot."""
    head, rest = pieces[0], pieces[1:]
    if len(text) <= len(head):
        return (len(text), []) if head.startswith(text) else None
    if not text.startswith(head) or not rest:
        return None
    tail = text[len(head):]
    for k in range(len(tail) + 1):
        got = fits(tail[k:], rest)
        if got is not None:
            return len(head) + got[0], [tail[:k], *got[1]]
    return None


@lru_cache(maxsize=None)
def printed(text, root=ROOT):
    """How the sources print `text`, or None: whole; by a format whose fixed
    text is at least half the line and whose places hold words of the
    sources, or numbers; or by a tag the sources name and words
    each of which they hold, as a line put together from parts is."""
    body, words, holes = corpus(root)
    text = narrow(text)
    if text in body:
        return "whole"
    for p in holes:
        if p[0] and (text.startswith(p[0]) or p[0].startswith(text[:len(p[0])])):
            got = fits(text, p)
            if got is not None and 2 * got[0] >= len(text) \
                    and all(w in words for hole in got[1] for w in WORD.findall(hole) if not w.isdigit()):
                return "format"
    m = TAG.match(text)
    if m and re.search(r'b?"\[?' + re.escape(m.group(1)) + r'\]?[" ]', body):
        if all(w in words for w in WORD.findall(m.group(2))):
            return "tag and words"
    return None


def wait_text(step):
    """The line a waiting step waits for, or None for a step that does not
    wait; the texts of an upto or ends, each."""
    kind, _, arg = step.partition(":")
    if kind not in WAITS:
        return None
    text, sep, secs = arg.rpartition(":")
    if not (sep and secs.replace(".", "", 1).isdigit()):
        text = arg
    return text.split("|") if kind in ("upto", "ends") else [text]


def problems(root=ROOT, cores=8, port_range=(4400, 4409), all_items=None):
    """Every way the run does not hold to the tree, as lines; none when it does."""
    sys.path.insert(0, str(root / "tools"))
    sys.path.insert(0, str(root / "userland/capsule_install/e2e"))
    from nonos_drive.test_steps_files import problem
    out = []
    every = all_items if all_items is not None else st.items()
    for name in st.NAMES:
        if name in st.SHELL:
            continue
        boot = st.boot_of(name, cores, every)
        for block in boot.blocks:
            where = block.label or "+".join(block.files)
            for s in block.steps:
                if (why := problem(s)):
                    out.append(f"{name}: {where}: {s!r}: {why}")
                for text in wait_text(s) or ():
                    if text in block.own:
                        continue
                    if text.startswith("name="):
                        if not spawned(text[5:], root):
                            out.append(f"{name}: {where}: no service of the registry is named {text[5:]}")
                    elif printed(text, root) is None:
                        out.append(f"{name}: {where}: no source of the image prints {text!r}")
                if s.startswith("type:kill ") and not killable(s[len("type:kill "):], root):
                    out.append(f"{name}: {where}: {s!r}: kill finds no service by that name")
        out += [f"{name}: {why}" for why in machine_problems(boot.machine, root, port_range)]
    for i in every:
        if not i.absent and i.program and not program(i.program, root):
            out.append(f"{i.stage}: {i.name}: the Terminal runs no program and opens no app named {i.program}")
        if not i.absent and not i.steps:
            out.append(f"{i.stage}: {i.name}: neither steps nor why it is absent")
    sys.path.insert(0, str(root / "tools"))
    from nonos_need.facts import FULL_IMAGE
    if FULL_IMAGE != st.FULL_IMAGE:
        out.append(f"the image is {st.FULL_IMAGE}, and make full seals {FULL_IMAGE}")
    return out


def machine_problems(machine, root, port_range):
    """The flags of `machine` nonos-qemu does not take, the lanes it has not,
    and the ports opened outside `port_range`."""
    options = (root / "tools/nonos_qemu/options.py").read_text()
    from nonos_qemu.lanes import NAMES as lanes
    out = []
    args = list(machine)
    for k, a in enumerate(args):
        if a.startswith("--") and f'"{a}"' not in options:
            out.append(f"nonos-qemu takes no {a}")
        if a == "--lane" and k + 1 < len(args) and args[k + 1] not in lanes:
            out.append(f"nonos-qemu has no lane {args[k + 1]}")
    lo, hi = port_range
    out += [f"port {p} is opened, outside {lo}-{hi}" for p in st.opened(machine) if not lo <= p <= hi]
    return out


REGISTRY = "src/services/registry/system_names.txt"
# The prefixes `kill` puts before a name it looks up in the service registry
# (capsule_terminal nox/kill_target.rs, PREFIXES).
KILL_PREFIXES = ("", "app.", "tool.", "net.")


@lru_cache(maxsize=None)
def registry(root=ROOT):
    """Every name the service registry holds: the name a capsule is spawned
    under, which `[SPAWN] name=` says (until:name=)."""
    lines = (l.strip() for l in Path(root, REGISTRY).read_text().splitlines())
    return frozenset(l for l in lines if l and not l.startswith("#"))


def spawned(name, root=ROOT):
    return name in registry(root)


def killable(name, root=ROOT):
    """Whether `kill NAME` finds a service: the name as typed, or after one
    of the prefixes kill tries."""
    return any(p + name in registry(root) for p in KILL_PREFIXES)


def fold(word):
    return re.sub(r"[ _-]", "", word).lower()


def program(name, root=ROOT):
    """Whether the Terminal runs `name` as a tool, or opens an app by it: the
    first column of its tool table, or the label of a launcher app
    (nox/open_name.rs, which takes `about` for Proofs)."""
    tools = (root / "userland/capsule_terminal/src/command/builtin/tool.rs").read_text()
    if re.search(r'\(b"' + re.escape(name) + r'", b"', tools):
        return True
    table = (root / "userland/capsule_desktop_shell/src/state/apps/table.rs").read_text()
    labels = {fold(m) for m in re.findall(r'\(LauncherIcon::\w+, b"([^"]+)"', table)}
    return fold("proofs" if fold(name) == "about" else name) in labels

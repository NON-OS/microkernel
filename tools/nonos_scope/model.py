# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the screens show, read from the tree when asked: every program the
catalogue knows with the rights its Capsule.mk asks for, the bits of each
right (abi/caps.toml), the choice (.nonos-config, or a goal) and the built
file of a program, if there is one."""

import os
from dataclasses import dataclass
from pathlib import Path

from nonos_config import capsules, catalogue, file, store
from nonos_config.goals import GOALS, choice_of

ROOT = Path(__file__).resolve().parents[2]
TARGET = "x86_64-nonos-user"


def mask(text):
    """The number a Capsule.mk writes, 0 for none."""
    try:
        return int(str(text or "0").replace("_", ""), 0)
    except ValueError:
        return 0


@dataclass(frozen=True)
class Program:
    slug: str
    name: str               # the binary, as the build names it
    handle: str
    dir: str
    required: int
    optional: int
    needs: tuple
    peers: tuple
    source: str

    def holds(self, bit):
        """x required, o optional, or '' for a right it does not hold."""
        return "x" if self.required & bit else "o" if self.optional & bit else ""


class Tree:
    """The facts of one checkout, read once per screen opened."""

    def __init__(self, root=ROOT, env=None):
        self.root = Path(root)
        self.env = os.environ if env is None else env
        self.cat = catalogue.read(str(self.root))
        self.bits = dict(sorted(self.cat.caps.items(), key=lambda kv: kv[1]))
        self.programs = sorted((Program(m.slug, m.program or m.slug, m.handle, m.dir, mask(m.caps), mask(m.optional_caps),
                                        tuple("|".join(n) for n in m.needs), tuple(m.peers), m.source)
                                for m in self.cat.metas.values()), key=lambda p: p.name)

    @property
    def version(self):
        return capsules.version(str(self.root)) or "?"

    @property
    def arch(self):
        return self.env.get("NONOS_USER_TARGET", TARGET).split("-")[0]

    def held(self):
        """[(name, bit)] of the rights at least one program holds, by bit."""
        any_ = 0
        for p in self.programs:
            any_ |= p.required | p.optional
        return [(n, b) for n, b in self.bits.items() if any_ & b]

    def none(self):
        """[(name, bit)] of the rights no program holds."""
        some = {n for n, _ in self.held()}
        return [(n, b) for n, b in self.bits.items() if n not in some]

    def count(self, bit):
        return sum(1 for p in self.programs if (p.required | p.optional) & bit)

    def names(self, value):
        return [n for n, b in self.bits.items() if value & b]

    def built(self, program):
        """The path of a program's built file, or None."""
        target = self.env.get("NONOS_USER_TARGET", TARGET)
        bases = [self.root / program.dir / "target", self.root / "target" / "capsules"]
        if self.env.get("CARGO_TARGET_DIR"):
            bases.append(Path(self.env["CARGO_TARGET_DIR"]))
        for base in bases:
            path = base / target / "release" / program.name
            if path.is_file():
                return path
        return None

    def manifest(self, program):
        """The Capsule.mk of a program, or None."""
        path = self.root / program.dir / "Capsule.mk"
        return path if path.is_file() else None

    def build_command(self, program):
        """What builds a program: make image builds every program of the choice."""
        return "make image"

    # the choice

    def goal(self, name):
        g = next((g for g in GOALS if g.name == name), None)
        return choice_of(g, self.cat) if g else None

    def choice(self):
        """(name, Choice, path or None) of the saved choice, else the first goal."""
        path = store.saved(str(self.root))
        if os.path.exists(path):
            try:
                c, bad, stale = file.load(path, self.cat)
                if not bad and not stale:
                    return c.name or store.shown(str(self.root), path), c, path
            except file.ConfigError:
                pass
        return GOALS[0].name, self.goal(GOALS[0].name), None

    def save(self, choice, path=None):
        path = path or store.saved(str(self.root))
        file.write(path, file.render(choice, self.cat))
        return store.shown(str(self.root), path)

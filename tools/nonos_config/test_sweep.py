# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every choice yields an image or a refusal: the verdict of the menu against
a second, simpler reading of the guards of the kernel, for each profile and
goal, each component alone and each one missing, a set of choices in which any
two components meet in all four ways, and drawn ones from a fixed seed.

Both readings are of the source and neither is rustc. That they agree says
the menu reads the guards as they are written; that the compiler refuses the
same choices is for a build to say."""

import os
import random
import re
import unittest
from pathlib import Path
from unittest import mock

from nonos_config import catalogue
from nonos_config import file as F
from nonos_config.choice import Choice, features, of_seed
from nonos_config.goals import GOALS, choice_of
from nonos_config.jobs import broken, mended
from nonos_config.options import NAMES
from nonos_config.verdict import refused
from nonos_own_image import HOST_ONLY, guards

ROOT = Path(__file__).resolve().parents[2]
CAT = catalogue.read(str(ROOT))
SITES = guards.sites(str(ROOT))
GUARD = re.compile(r"#\[cfg\(((?:[^\[\]])*?)\)\]\s*compile_error!\(\s*\"((?:[^\"\\]|\\.)*)\"", re.S)
ATOMS = {'target_arch = "x86_64"': "True", 'target_arch = "aarch64"': "False", 'target_os = "none"': "True", 'target_pointer_width = "64"': "True"}


def table():
    """{feature: what it turns on}, read line by line from Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8").split("\n[features]\n", 1)[1].split("\n[", 1)[0]
    text = re.sub(r"#.*", "", text)
    return {name: re.findall(r'"([^"]+)"', body) for name, body in re.findall(r"^([\w-]+)\s*=\s*\[(.*?)\]", text, re.S | re.M)}


def guard(cfg):
    """A cfg as a Python expression over the set `on`."""
    cfg = re.sub(r"\s+", " ", re.sub(r"//.*", "", cfg))
    for atom, value in ATOMS.items():
        cfg = cfg.replace(atom, value)
    cfg = re.sub(r'feature = "([^"]+)"', r"('\1' in on)", cfg)
    for word in ("all", "any"):
        cfg = re.sub(rf"\b{word}\(", f"{word}_(", cfg)
    cfg = re.sub(r"\bnot\(", "not_(", cfg)
    return compile(cfg.strip(), "cfg", "eval")


def under(path):
    """The cfg on each `mod` that leads to a file, from its own up to src/lib.rs."""
    out, src = [], ROOT / "src"
    while path.parent != src or path.name != "lib.rs":
        name, home = (path.parent.name, path.parent.parent) if path.name == "mod.rs" else (path.stem, path.parent)
        path = src / "lib.rs" if home == src else home / "mod.rs" if (home / "mod.rs").exists() else home.with_suffix(".rs")
        out += re.findall(rf"#\[cfg\(([^\[\]]*)\)\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+{name}\s*;", path.read_text(encoding="utf-8"))
    return out


NOBODY = "nobody can use this image: it has no program with a window and no remote login"
TABLE = table()
GUARDS = [(guard("all(" + ", ".join([cfg.strip().rstrip(","), *under(path)]) + ")"), re.sub(r"\\\n\s*", "", message))
          for path in sorted((ROOT / "src").rglob("*.rs")) if "compile_error!" in (text := path.read_text(encoding="utf-8"))
          for cfg, message in GUARD.findall(text)]
WORDS = {"all_": lambda *a: all(a), "any_": lambda *a: any(a), "not_": lambda a: not a, "__builtins__": {}}


def kernel_refuses(choice):
    on, todo = set(), list(features(choice, CAT)) + ["nonos-smp"]
    while todo:
        f = todo.pop()
        if f not in on:
            on.add(f)
            todo += TABLE.get(f, ())
    return sorted(message for code, message in GUARDS if eval(code, {**WORDS, "on": on}))


class Sweep(unittest.TestCase):
    def setUp(self):
        env = mock.patch.dict(os.environ)
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("NONOS_SMP", None)

    def same(self, choice, what):
        said = refused(str(ROOT), choice, CAT, SITES)
        want = kernel_refuses(choice)
        self.assertEqual(bool(said), bool(want), f"{what}: the menu says {said}, the kernel {want}")
        for message in want:
            self.assertTrue(any(message[:60] in line for line in said), f"{what}: {message[:60]} is not said")
        return bool(want)

    def holds(self, choice, what):
        """The verdict, the file read back, and what the menu does to make it work."""
        self.same(choice, what)
        cfg = F.values(F.render(choice, CAT))
        self.assertEqual(F.choice_of(cfg, CAT)[0], choice, what)
        better = mended(choice, CAT)
        # Only a person can say which app or login they want, so that is asked and not filled in.
        reach = any(CAT.metas[s].reach for s in better.on)
        self.assertEqual([b.text for b in broken(better, CAT) if b.whole], [] if reach else [NOBODY], f"{what}, mended")
        self.assertEqual(mended(better, CAT), better, what)
        self.assertLessEqual(choice.on, better.on, what)
        self.same(better, f"{what}, mended")

    def test_the_two_readers_see_the_same_guards(self):
        self.assertGreater(len(GUARDS), 10)
        self.assertEqual(len(GUARDS), len(SITES))

    def test_every_profile_and_goal(self):
        for name, _ in CAT.seeds():
            self.holds(of_seed(CAT, name), name)
        for g in GOALS:
            self.holds(choice_of(g, CAT), g.name)

    def test_each_component_alone_and_each_missing(self):
        least, most = of_seed(CAT, "minimal"), of_seed(CAT, "full")
        for slug in sorted(CAT.metas):
            self.holds(least.but(on=least.on | {slug}), f"minimal with {slug}")
            if slug not in CAT.mandatory:
                self.holds(most.but(on=most.on - {slug}), f"full without {slug}")

    def test_any_two_components_meet_in_all_four_ways(self):
        free = sorted(set(CAT.metas) - set(CAT.mandatory))
        bits = range(len(free).bit_length())
        rows = [set(), set(free)] + [{s for i, s in enumerate(free) if (i >> b & 1) == v} for b in bits for v in (0, 1)]
        for i, a in enumerate(free):
            for b in free[i + 1:]:
                self.assertEqual(len({(a in r, b in r) for r in rows}), 4, (a, b))
        for i, row in enumerate(rows):
            self.holds(Choice(frozenset(row) | frozenset(CAT.mandatory)), f"row {i}")

    def test_drawn_choices_and_the_features_a_guard_names(self):
        draw = random.Random(20261223)
        named = sorted({name for code, _ in GUARDS for name in code.co_consts if isinstance(name, str)} - set(HOST_ONLY))
        free, stopped = sorted(CAT.metas), 0
        for i in range(150):
            on = frozenset(draw.sample(free, draw.randrange(len(free)))) | frozenset(CAT.mandatory)
            c = Choice(on, options=frozenset(draw.sample(NAMES, draw.randrange(len(NAMES) + 1))))
            self.holds(c, f"draw {i}")
            stopped += self.same(c.but(extra=tuple(draw.sample(named, 2))), f"draw {i} with two features by hand")
        self.assertGreater(stopped, 20, "the kernel refuses some, so the sweep sees both sides")

    def test_the_menu_refuses_by_name_what_no_image_builds_with(self):
        for feature, why in HOST_ONLY.items():
            said = refused(str(ROOT), of_seed(CAT, "minimal").but(extra=(feature,)), CAT, SITES)
            self.assertTrue(any(f"{feature} {why}" in line for line in said), (feature, said))


if __name__ == "__main__":
    unittest.main()

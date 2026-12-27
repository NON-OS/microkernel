# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The components of the tree and what they need of each other: the capsules
of userland/*/Capsule.mk that a kernel feature turns on, in four groups, the
ones every system carries, and the sets a choice may start from."""

import re
from pathlib import Path

from nonos_own_image import cargo

from . import capabilities, capsules, options

GROUPS = (("system", "System"), ("driver", "Drivers"), ("network", "Network"), ("app", "Applications"), ("ai", "AI"),
          ("runtime", "Programs and languages"), ("test", "Tests and probes"))
# The component every desktop has, and nothing but a desktop.
DESKTOP = "desktop-shell"
BASE_FEATURES = ("microkernel-core", "nonos-production")
# The tool registry of the Terminal, which each of its programs turns on, and
# every one of them at once, as the profiles name them (Cargo.toml).
REGISTRY, ALL_PROGRAMS = "nonos-tool-registry", "nonos-tool-capsules"
MANDATORY = ("ramfs", "keyring", "entropy", "crypto", "vfs", "policy", "attest")
# Proves on the serial line that a kernel for development starts programs; its
# line needs capsule-serial-debug, so elsewhere it would lie unused. The sets of
# Cargo.toml bring it with nearly every driver, and no seed does.
PROOF = "proof-io"
SEEDS = (("full", "every component but the tests"), ("minimal", "the required components alone"),
         ("everything", "every app and service a person can use, on standard: what make full builds"))
# What a driver may give, as CAPSULE_PROVIDES names it, in words.
CLASSES = {"display": "a screen driver", "keyboard": "a keyboard driver", "pointer": "a mouse or touchpad driver",
           "disk": "a disk driver", "nic": "a network card driver", "wifi": "a Wi-Fi driver",
           "usb-host": "a USB port driver", "sound": "a sound driver",
           "remote-login": "remote login"}


class Catalogue:
    def __init__(self, metas, table, profiles=(), mandatory=MANDATORY, markers=(), caps=None):
        """`metas` {slug: Meta}, `table` the features of Cargo.toml,
        `profiles` [(name, about, loader, kernel features, features it
        drops)] and `markers` of the flake."""
        there = {s: m for s, m in sorted(metas.items()) if m.feature}
        self.metas = {s: m for s, m in there.items() if m.feature in table}
        # A capsule only the store of an image carries: no kernel feature turns it on.
        self.store_only = frozenset(there) - frozenset(self.metas)
        # The languages an image has only from a drive beside it.
        self.beside_image = {s: m for s, m in sorted(metas.items()) if m.kind == "runtime" and not m.feature}
        self.table = table
        self.root = "."                        # the tree it was read from, where make builds
        self.caps = caps or {}                 # {capability: its bit}
        self.profiles = list(profiles)
        self.mandatory = frozenset(mandatory) & frozenset(self.metas)
        self.by_feature = {m.feature: s for s, m in self.metas.items()}
        self.givers = {}                       # {service or class: the components that give it}
        for s, m in self.metas.items():
            for name in dict.fromkeys((*m.serves, *m.provides)):
                self.givers.setdefault(name, []).append(s)
        # A marker made of components alone goes with each of them.
        self.markers = {}
        for marker in markers:
            of = table.get(marker, [])
            if of and all(f in self.by_feature for f in of):
                for f in of:
                    self.markers.setdefault(self.by_feature[f], []).append(marker)
        self.needs = {s: self._needs(s) for s in self.metas}

    def _needs(self, slug):
        """The components the kernel feature of `slug` turns on itself."""
        mine = [self.metas[slug].feature] + self.markers.get(slug, [])
        out = [self.by_feature[f] for name in mine for f in self.table.get(name, []) if f in self.by_feature]
        return tuple(s for s in dict.fromkeys(out) if s != slug)

    def group(self, name):
        return [s for s, m in self.metas.items() if m.group == name]

    def programs(self):
        """The tools of the registry of the Terminal a person can choose,
        Python among them: no test."""
        return [s for s, m in self.metas.items() if m.registry and m.kind != "test"]

    def idle(self, slug, on):
        """The component of `on` that does the work of `slug`, so that it never starts."""
        return next((b for b in self.metas[slug].idle_beside if b in on), None)

    def gives(self, need, on):
        """Whether a component of `on` gives one of the names of `need`."""
        return any(s in on and not self.idle(s, on) for name in need for s in self.givers.get(name, ()))

    def meets(self, need):
        """Every component that gives one of the names of `need`, but those
        that never start beside another of them."""
        some = list(dict.fromkeys(s for name in need for s in self.givers.get(name, ())))
        return [s for s in some if not self.idle(s, some)]

    def call(self, need):
        """A need in words: the components that meet it, or what they are."""
        words = []
        for name in need:
            words.append(CLASSES.get(name) or " or ".join(self.meets((name,)) or [name]))
        return " or ".join(words)

    def first(self, need):
        """What to turn on for `need`: of a class, the drivers the image for
        virtual machines carries, else the first."""
        for name in need:
            some = self.meets((name,))
            if name in CLASSES and "qemu" in (p[0] for p in self.profiles):
                return [s for s in some if s in self.seed("qemu")] or some[:1]
            if some:
                return some[:1]
        return []

    def wanted(self, slug, on):
        """What turning `slug` on also turns on, in order."""
        out, todo = [], [slug]
        while todo:
            s = todo.pop(0)
            for need in [(self.metas[n].handle,) for n in self.needs.get(s, ())] + list(self.metas[s].needs):
                have = set(on) | set(out) | {slug}
                if not self.gives(need, have):
                    more = [n for n in self.first(need) if n not in have]
                    out += more
                    todo += more
        return out

    def needed_by(self, slug, on):
        """The components of `on` that would lose what they need without `slug`."""
        lost = dict(self.unmet(set(on) - {slug}))
        had = dict(self.unmet(on))
        return [s for s in sorted(lost) if lost[s] != had.get(s)]

    def lacks(self, slug, on):
        """The needs of a component of `on` that nothing in `on` meets."""
        if self.idle(slug, on):
            return []
        return [need for need in [(self.metas[n].handle,) for n in self.needs[slug]] + list(self.metas[slug].needs)
                if not self.gives(need, on)]

    def unmet(self, on):
        """[(slug, what it needs that is off, in words)] of the components of `on`."""
        out = [(s, [self.call(n) for n in self.lacks(s, on)]) for s in sorted(set(on) & set(self.metas))]
        return [(s, lacks) for s, lacks in out if lacks]

    def brought(self, on):
        """{component that is off: one of `on` whose kernel feature carries it all the same}"""
        return {n: s for s in sorted(set(on) & set(self.metas)) for n in self.needs[s] if n not in on}

    def of_features(self, names):
        """The components a build of the kernel features `names` carries, and
        those their own features turn on."""
        return frozenset(self.by_feature[n] for n in self.closure(names) if n in self.by_feature)

    def seeds(self):
        """[(name, about)] of every set a choice may start from by name."""
        named = {name for name, *_ in self.profiles}
        return [(n, a) for n, a in SEEDS if n != "everything" or self._everything_base() in named] \
            + [(name, about) for name, about, *_ in self.profiles]

    def seed(self, name):
        """The components of a seed: full, minimal, everything, a profile of the flake, or
        a microkernel-* feature of Cargo.toml. KeyError when it is none."""
        if name == "full":
            every = frozenset(s for s, m in self.metas.items() if m.kind != "test")
            return frozenset(s for s in every if not self.idle(s, every) and not self._lab(s))
        if name == "minimal":
            return self.mandatory
        if name == "everything":
            if self._everything_base() not in {n for n, *_ in self.profiles}:
                raise KeyError(name)
            from . import full
            return full.components(self)
        kernel, drop = next(((k, d) for n, _, _, k, d in self.profiles if n == name), (None, ()))
        if kernel is None and re.match(r"microkernel-[a-z0-9-]+\Z", name) and name in self.table:
            kernel = [name]
        if kernel is None:
            raise KeyError(name)
        return self.of_features(kernel) - {self.by_feature.get(f) for f in drop} - {PROOF} | self.mandatory

    def desktop_named(self, name):
        """The component a microkernel-* feature is named after where the
        feature carries a whole desktop with it, else ""."""
        slug = name.removeprefix("microkernel-")
        if slug == name or slug not in self.metas or name not in self.table or DESKTOP == slug:
            return ""
        return slug if DESKTOP in self.of_features([name]) else ""

    def seed_with(self, name):
        """What else a seed brings: (its options, its loader). A profile gives
        its own; full has every option that weakens nothing."""
        if name == "full":
            return frozenset(o.feature for o in options.OPTIONS if not o.weaker) - {"nonos-agentproof"}, "standard-qemu"
        if name == "everything":
            from . import full
            name = full.BASE
        profile = next((p for p in self.profiles if p[0] == name), None)
        if profile is None:
            return options.DEFAULT, "standard-qemu"
        _, _, loader, kernel, drop = profile
        got = self.closure(kernel) & set(options.NAMES) - set(drop)
        return frozenset(got), loader if loader in options.LOADERS else "standard-qemu"

    def closure(self, names):
        """The features of Cargo.toml `names` turn on, themselves too."""
        seen, todo = set(), list(names)
        while todo:
            n = todo.pop()
            if n not in seen:
                seen.add(n)
                todo += self.table.get(n, [])
        return seen

    @staticmethod
    def _everything_base():
        """The profile the everything seed starts from (full.py)."""
        from . import full
        return full.BASE

    def _lab(self, slug):
        """Whether its kernel feature turns on one that is no component and no
        marker: only a lab image takes those."""
        return any(f not in self.by_feature and f != REGISTRY for f in self.table.get(self.metas[slug].feature, []))

    def beside(self, name):
        """The kernel features of a profile that a choice started from it does
        not carry: no component, no option and no marker of a component."""
        kernel = next((k for n, _, _, k, _ in self.profiles if n == name), ())
        mine = {m for some in self.markers.values() for m in some} | set(options.NAMES)
        return [f for f in kernel if f not in self.by_feature and f not in mine and not f.startswith("microkernel-")
                and f not in (REGISTRY, ALL_PROGRAMS)]


def read(root):
    """The catalogue of the tree at `root`."""
    text = (Path(root) / "Cargo.toml").read_text(encoding="utf-8")
    cat = Catalogue(capsules.read_capsules(root), cargo.features(text), capsules.nix_profiles(root),
                    markers=capsules.nix_markers(root), caps=capabilities.bits(root))
    cat.root = str(root)
    return cat

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The components of the tree and what they need of each other: the capsules
of userland/*/Capsule.mk that a kernel feature turns on, in four groups, the
ones every system carries, and the sets a choice may start from."""

import re
from pathlib import Path

from nonos_own_image import cargo

from . import capsules

GROUPS = (("system", "System capsules"), ("driver", "Drivers"), ("network", "Network stack"), ("app", "Applications"))
# Every kernel of make image: the core, the production posture, the serial log.
BASE_FEATURES = ("microkernel-core", "nonos-production", "capsule-serial-debug")
# A system without these has no trust root, storage or policy to attest against.
MANDATORY = ("proof-io", "ramfs", "keyring", "entropy", "crypto", "vfs", "policy", "attest")
# Bring-up and test capsules: no part of an image, so no component.
HIDDEN = ("std-proof", "input-probe", "input-proof", "hello")
# Components the kernel refuses in the production build make image makes: the
# raw sockets of a lab image, and the remote shell of the server profile
# (src/profile_guards.rs, src/lib.rs). full leaves them out; a choice that
# turns one on is refused before its build, in the words of the kernel.
NOT_IN_FULL = ("lab-probe", "net-raw", "nsh-front", "nsh-attest")
SEEDS = (("full", "every component a production image can carry"), ("minimal", "the required components alone"))


class Catalogue:
    def __init__(self, metas, table, profiles=(), mandatory=MANDATORY):
        """`metas` {slug: Meta}, `table` the features of Cargo.toml and
        `profiles` [(name, about, loader, kernel features, features
        it drops)] of the flake."""
        there = {s: m for s, m in sorted(metas.items()) if m.feature and s not in HIDDEN}
        self.metas = {s: m for s, m in there.items() if m.feature in table}
        # A capsule only the store of an image carries: no kernel feature turns it on.
        self.store_only = frozenset(there) - frozenset(self.metas)
        self.table = table
        self.profiles = list(profiles)
        self.mandatory = frozenset(mandatory) & frozenset(self.metas)
        self.by_feature = {m.feature: s for s, m in self.metas.items()}
        self.needs = {s: self._needs(m.feature) for s, m in self.metas.items()}

    def _needs(self, feature):
        return tuple(self.by_feature[f] for f in self.table.get(feature, []) if f in self.by_feature and f != feature)

    def group(self, name):
        return [s for s, m in self.metas.items() if m.group == name]

    def one_of(self, slug):
        """The components of which `slug` needs one on, by its bus."""
        return tuple(s for s in capsules.needs_one_of(slug) if s in self.metas)

    def wanted(self, slug, on):
        """What turning `slug` on also turns on, in order."""
        out, todo = [], [slug]
        while todo:
            s = todo.pop(0)
            more = [n for n in self.needs.get(s, ()) if n not in on]
            one = self.one_of(s)
            if one and not any(o in on or o in out for o in one):
                more.append(one[0])
            for n in more:
                if n != slug and n not in out:
                    out.append(n)
                    todo.append(n)
        return out

    def needed_by(self, slug, on):
        """The components of `on` that would lose what they need without `slug`."""
        rest = set(on) - {slug}
        out = []
        for s in sorted(rest):
            one = self.one_of(s)
            if slug in self.needs.get(s, ()) or (slug in one and not any(o in rest for o in one)):
                out.append(s)
        return out

    def unmet(self, on):
        """[(slug, what it needs that is off)] of the components of `on`."""
        out = []
        for s in sorted(set(on) & set(self.metas)):
            lacks = [n for n in self.needs[s] if n not in on]
            one = self.one_of(s)
            if one and not any(o in on for o in one):
                lacks.append(" or ".join(one))
            if lacks:
                out.append((s, lacks))
        return out

    def of_features(self, names):
        """The components a build of the kernel features `names` carries, and
        those their own features turn on."""
        seen, todo = set(), list(names)
        while todo:
            n = todo.pop()
            if n not in seen:
                seen.add(n)
                todo += self.table.get(n, []) if n.startswith(("microkernel-", "nonos-capsule-")) else []
        return frozenset(self.by_feature[n] for n in seen if n in self.by_feature)

    def seeds(self):
        """[(name, about)] of every set a choice may start from by name."""
        return list(SEEDS) + [(name, about) for name, about, *_ in self.profiles]

    def seed(self, name):
        """The components of a seed: full, minimal, a profile of the flake, or
        a microkernel-* feature of Cargo.toml. KeyError when it is none."""
        if name == "full":
            return frozenset(self.metas) - set(NOT_IN_FULL)
        if name == "minimal":
            return self.mandatory
        kernel, drop = next(((k, d) for n, _, _, k, d in self.profiles if n == name), (None, ()))
        if kernel is None and re.match(r"microkernel-[a-z0-9-]+\Z", name) and name in self.table:
            kernel = [name]
        if kernel is None:
            raise KeyError(name)
        return self.of_features(kernel) - {self.by_feature.get(f) for f in drop} | self.mandatory

    def beside(self, name):
        """The kernel features of a profile that are no component, so that a
        choice started from it does not carry them."""
        kernel = next((k for n, _, _, k, _ in self.profiles if n == name), ())
        return [f for f in kernel if f not in self.by_feature and not f.startswith("microkernel-")]


def read(root):
    """The catalogue of the tree at `root`."""
    text = (Path(root) / "Cargo.toml").read_text(encoding="utf-8")
    return Catalogue(capsules.read_capsules(root), cargo.features(text), capsules.nix_profiles(root))

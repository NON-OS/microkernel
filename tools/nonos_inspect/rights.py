# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the kernel asks of each call (abi/syscalls.toml), the bits of each
capability (abi/caps.toml), and what a Capsule.mk grants, set side by side
with the calls a binary makes: rights used and granted, granted and needed
by no call, needed and not granted. A right no syscall gate names (IPC
policy, names) is not visible here, and with one unknown site no right is
called unused."""

import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

ANY_TOKEN = "valid_token"


@dataclass(frozen=True)
class Abi:
    names: dict             # tag number: tag name
    gates: dict             # tag name: (all of [right], any of [right], [argument name])
    bits: dict              # RIGHT_NAME: bit

    def right(self, word):
        """The bit of a right as syscalls.toml writes it (InputConsumer), or None."""
        return self.bits.get(snake(word))

    @property
    def gated(self):
        """The rights some call needs, as bits."""
        out = 0
        for every, some, _ in self.gates.values():
            for word in every + some:
                out |= self.right(word) or 0
        return out


def snake(word):
    """InputConsumer gives INPUT_CONSUMER; IPC stays IPC."""
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", word).upper()


def abi(root):
    """The Abi of a tree."""
    calls = tomllib.loads((Path(root) / "abi/syscalls.toml").read_text(encoding="utf-8"))
    caps = tomllib.loads((Path(root) / "abi/caps.toml").read_text(encoding="utf-8"))
    names = {value: name for name, value in calls.get("numbers", {}).items()}
    gates = {}
    for name, d in calls.get("desc", {}).items():
        names.setdefault(d.get("nr"), name)
        gates[name] = (list(d.get("caps", [])), list(d.get("caps_any", [])), [a.get("name", "?") for a in d.get("args", [])])
    return Abi(names, gates, dict(caps.get("bits", {})))


@dataclass(frozen=True)
class Manifest:
    required: int
    optional: int
    path: str = ""


def manifest(path):
    """The rights a Capsule.mk grants: CAPSULE_REQUIRED_CAPS and CAPSULE_OPTIONAL_CAPS."""
    text = Path(path).read_text(encoding="utf-8")
    field_ = lambda name: re.search(rf"^{name}\s*:?=\s*(\S+)", text, re.M)
    value = lambda m: int(m.group(1).replace("_", ""), 0) if m else 0
    return Manifest(value(field_("CAPSULE_REQUIRED_CAPS")), value(field_("CAPSULE_OPTIONAL_CAPS")), str(path))


@dataclass
class Verdict:
    used: list = field(default_factory=list)        # [(tag name, [right])] of the calls made
    granted_used: list = field(default_factory=list)
    refused: list = field(default_factory=list)     # [(tag name, right, whether optional)]
    unneeded: list = field(default_factory=list)    # rights granted that no call needs; None while a site is unknown
    unseen: list = field(default_factory=list)      # rights granted that no syscall gate names
    unknown_tags: list = field(default_factory=list)    # numbers no table names
    complete: bool = True

    @property
    def fails(self):
        """A call needs a right that is neither granted nor optional."""
        return any(not optional for _, _, optional in self.refused)


def names_of(abi_, mask):
    return [n for n, b in sorted(abi_.bits.items(), key=lambda kv: kv[1]) if mask & b]


def verdict(abi_, man, calls):
    """The Verdict of a manifest against the Calls of its binary."""
    out = Verdict(complete=not calls.unknown)
    needed = 0
    seen = []
    for site in calls.sites:
        if site.tag is None:
            continue
        name = abi_.names.get(site.tag)
        if name is None:
            if site.tag not in out.unknown_tags:
                out.unknown_tags.append(site.tag)
            continue
        if name in seen:
            continue
        seen.append(name)
        every, some, _ = abi_.gates.get(name, ([], [], []))
        words = [w for w in every if w != ANY_TOKEN]
        out.used.append((name, [snake(w) for w in words] + ([" or ".join(snake(w) for w in some)] if some else [])))
        for word in words:
            bit = abi_.right(word)
            if bit is None:
                continue
            needed |= bit
            if man.required & bit:
                out.granted_used.append(snake(word)) if snake(word) not in out.granted_used else None
            else:
                out.refused.append((name, snake(word), bool(man.optional & bit)))
        if some:
            bits = [abi_.right(w) or 0 for w in some]
            hit = [b for b in bits if man.required & b]
            needed |= hit[0] if hit else 0
            if hit:
                word = snake(some[bits.index(hit[0])])
                out.granted_used.append(word) if word not in out.granted_used else None
            else:
                out.refused.append((name, " or ".join(snake(w) for w in some), any(man.optional & b for b in bits)))
    gated = abi_.gated
    granted = man.required
    out.unseen = names_of(abi_, granted & ~gated)
    out.unneeded = names_of(abi_, granted & gated & ~needed) if out.complete else None
    return out

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A choice as the shortest command that makes it: the closest seed, what is
added to it and removed, and every value that is not the default."""

from . import boots
from .choice import Choice, of_seed

FIELDS = (("name", "--name"), ("rollback", "--rollback"), *((f.name, f.flag) for f in boots.FIELDS))


def words(choice, cat):
    """The arguments of tools/nonos-config that write exactly `choice`."""
    seeds = {name: cat.seed(name) for name, _ in cat.seeds()}
    best = min(seeds, key=lambda name: (len(seeds[name] ^ choice.on) + len(cat.seed_with(name)[0] ^ choice.options), list(seeds).index(name)))
    out, start = ["--seed", best], of_seed(cat, best)
    for flag, slugs in (("--add", choice.on - seeds[best]), ("--remove", seeds[best] - choice.on)):
        if slugs:
            out += [flag, ",".join(sorted(slugs))]
    default = Choice(frozenset())
    for field, flag in FIELDS:
        if getattr(choice, field) != getattr(default, field):
            out += [flag, getattr(choice, field)]
    if choice.options != start.options:
        out += ["--options", ",".join(sorted(choice.options)) or "none"]
    if choice.loader != start.loader:
        out += ["--loader", choice.loader]
    return out + (["--dev-optin", ",".join(sorted(choice.dev))] if choice.dev else [])

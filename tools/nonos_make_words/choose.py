# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What make image builds, and why: FOR= names a goal of make menu, a
profile or a choice saved under a name; without it the choice make menu
saved, and without that the desktop. A goal or a profile is written to a
file of its own under target/choices, never over the saved choice."""

import os

from . import GOALS

CHOICES = "target/choices"
SAVED = ".nonos-config"
EVERYTHING = "full"     # the plan word: make full builds every app and service


class Refused(Exception):
    pass


def saved_as(root, word):
    """The file of the choice saved under the name `word`, or ""."""
    from nonos_config import store
    from nonos_config.file import ConfigError
    try:
        path = store.path_of(root, word)
    except ConfigError:
        return ""
    return os.path.relpath(path, root) if os.path.isfile(os.path.join(root, path)) else ""


def plan(root, word, saved=SAVED):
    """(what to build: a choice file, or EVERYTHING; the sentence that says
    which was taken and why)."""
    from nonos_config import catalogue, file, goals, store
    from nonos_config.choice import of_seed
    if word == "everything":
        return EVERYTHING, "make image: every app and service a person can use, as FOR=everything asks (make full)"
    cat = catalogue.read(root)
    if not word:
        if os.path.isfile(os.path.join(root, saved)):
            return saved, f"make image: the choice make menu saved, {saved}, since FOR= names no other"
        word, why = "desktop", f"since FOR= names none and {saved} is not there; make menu saves one"
    else:
        why = f"as FOR={word} asks"
    if word in GOALS:
        goal = next(g for g in goals.GOALS if g.name == GOALS[word])
        choice = goals.choice_of(goal, cat)
        what = f"the {GOALS[word]} goal of make menu"
    elif word in {n for n, _ in cat.seeds()}:
        choice = of_seed(cat, word)
        what = f"the profile {word}"
    elif saved_as(root, word):
        return saved_as(root, word), f"make image: the choice saved as {word}, {why}"
    else:
        names = sorted(GOALS) + [n for n, _ in cat.seeds()] + store.names(root)
        raise Refused(f"make image: FOR={word} is no goal, profile or saved choice; make image FOR=desktop builds "
                      f"the desktop, and make profiles lists the rest ({', '.join(sorted(set(names)))})")
    path = os.path.join(CHOICES, f"{word}.config")
    os.makedirs(os.path.join(root, CHOICES), exist_ok=True)
    file.write(os.path.join(root, path), file.render(choice, cat))
    return path, f"make image: {what}, {why}"

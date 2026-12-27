# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The few words of make a person needs, each one job, and how the older
names reach them: the short help, the line an older name says, the nearest
word to a typo, the choice behind make image FOR=, and the images there are
here for make run and make status (images.py)."""

import difflib

# What plain make help shows, and nothing more: (the command, its one job).
WORDS = (
    ("make", "opens the menu in a terminal; with none, prints this list and builds nothing"),
    ("make image", "THE image: FOR=desktop|laptop|server|airgap|small|everything, a profile or a saved choice; "
                   "without FOR the saved choice, and without one the desktop"),
    ("make run", "starts the newest image, whichever command built it (FOR=image|full|dev|release, HEADLESS=1, "
                 "INSTALL=1 beside an empty disk, INSTALLED=1 the disk it wrote)"),
    ("make usb", "writes that same image to a stick, asking twice (DISK=...)"),
    ("make test", "what a change needs before it is sent: every proof crate and static check"),
    ("make status", "what is built here, from which commit, for what, how big, signed by which keys, whether it "
                    "is up to date, and the next step"),
    ("make doctor", "what this machine can do, and the exact command to install what is missing"),
    ("make release", "the signed release, with the release keys"),
    ("make help", "this list; make help all shows every target, in groups"),
)

# An older name that is now a word, and the word: both run the same rule.
OLD = {
    "seal": "make release",
    "check": "make test",
    "full": "make image FOR=everything",
    "boot": "make run FOR=release",
    "boot-install": "make run FOR=release INSTALL=1",
    "boot-installed": "make run FOR=release INSTALLED=1",
    "boot-image": "make run FOR=image",
    "boot-full": "make run FOR=full",
    "dev-boot": "make run FOR=dev",
}

# The goals of make image FOR=, by the goal of make menu each names
# (tools/nonos_config/goals.py).
GOALS = {"desktop": "Desktop", "laptop": "Private laptop", "server": "Server", "airgap": "Air-gapped",
         "small": "Small system", "everything": "Everything"}


def short():
    width = max(len(c) for c, _ in WORDS)
    return "\n".join(f"  {c.ljust(width)}  {t}" for c, t in WORDS) + "\n"


def said_by_old(name):
    """The line an older name says before it runs: its word now."""
    return f"make {name}: now {OLD[name]}, the same recipe"


def distance(a, b):
    """The edits from `a` to `b`: a letter added, dropped, changed, or two
    side by side swapped, each one edit (Damerau-Levenshtein)."""
    d = {(i, -1): i + 1 for i in range(-1, len(a))} | {(-1, j): j + 1 for j in range(-1, len(b))}
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            d[i, j] = min(d[i - 1, j] + 1, d[i, j - 1] + 1, d[i - 1, j - 1] + (x != y))
            if i and j and x == b[j - 1] and a[i - 1] == y:
                d[i, j] = min(d[i, j], d[i - 2, j - 2] + 1)
    return d[len(a) - 1, len(b) - 1]


def nearest(word, known):
    """The known target closest to `word`, or None when none is close: the
    fewest edits, then the likeness of the two."""
    scored = sorted((distance(word, k), -difflib.SequenceMatcher(None, word, k).ratio(), k) for k in known)
    if not scored or scored[0][0] > max(2, len(word) // 3):
        return None
    return scored[0][2]


def typo(word, known):
    """The refusal of a goal make has no rule for: one sentence, one command."""
    near = nearest(word, known)
    if near:
        return f"make {word}: no such command; did you mean make {near}?"
    return f"make {word}: no such command; make help lists them"

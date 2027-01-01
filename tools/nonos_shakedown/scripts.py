# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The scripts of the shakedown: what each shows, and what it needs."""

from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent / "steps"
PRELUDE = HERE / "prelude.steps"
# The order they run in: the short ones first.
ORDER = ("terminal", "editor-python", "linux-python", "linux-rust", "power-off")
NEEDS = "# Needs: "


@dataclass(frozen=True)
class Script:
    name: str
    path: Path
    shows: str
    needs: tuple


def read(name):
    """A script, its opening comment as one line of text."""
    path = HERE / f"{name}.steps"
    said, needs = [], []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("#"):
            break
        if line.startswith(NEEDS):
            needs += line[len(NEEDS):].split()
        else:
            said.append(line[1:].strip())
    return Script(name, path, " ".join(said), tuple(needs))


def names():
    return list(ORDER)


def every():
    return [read(n) for n in ORDER]

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Whether make image can build a choice: what is wrong with the file itself,
then every compile_error! of the kernel its features would set off, in the
words of the kernel (tools/nonos_own_image)."""

import os

import nonos_own_image as own

from .choice import features


def refused(root, choice, cat, sites=None):
    """The lines that refuse a build of `choice`; none when it can be built.
    `sites` are the guards of the tree when they are read already."""
    smp = os.environ.get("NONOS_SMP", "1") != "0"
    lines = own.check(root, {"NONOS_CUSTOM_FEATURES": ",".join(features(choice, cat))}, smp, sites)
    return [line[len("refused: "):] if line.startswith("refused: ") else line for line in lines]

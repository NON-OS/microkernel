# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build your own NONOS, component by component: the choice .nonos-config
holds, which make image builds. make menu and tools/nonos-config both work
through this package, so what one can do the other can.

    capsules.py    each capsule as the tree states it
    catalogue.py   the components, what they need, the sets to start from
    choice.py      one choice, and what is wrong with it
    file.py        its file, read strictly and written the same each time
    diff.py        two choices compared
    verdict.py     what the kernel would refuse
    store.py       named choices
    flags.py       the shortest command that makes a choice
    cli.py         the command; show.py what it prints; prompts.py its questions"""

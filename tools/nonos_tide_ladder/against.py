# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""llama.cpp on every member of the ladder, beside the boots' serial logs
under --out: llama-bench for each member alone and, when given,
llama-batched-bench at the agent count of the gate; compare.md holds both,
under the run commit, machine and command."""

import os
import sys

from . import batched, compare, energy, llama, prov
from .table import ROOT


def against_llama(a, ladder, pinned, set_files):
    """llama-bench on every member of the ladder, then compare.md: the
    serial logs under --out set beside it."""
    found = [r for c in ladder for r in llama.run(c, pinned, set_files, a.models,
                                                  a.llama_bench, a.smp, a.reps, a.out)]
    serials, watts = {}, {}
    for c in ladder:
        path = os.path.join(a.out, c[0], "serial.log")
        serials[c[0]] = open(path, errors="replace").read() if os.path.exists(path) else ""
        watts.update(energy.kept(path + ".watts.json"))
    text = compare.table(serials, found, watts)
    if a.llama_batched:
        many = [r for c in ladder for r in batched.run(c, pinned, set_files, a.models,
                                                        a.llama_batched, a.smp, a.out,
                                                        serials[c[0]])]
        text += "\n" + batched.table(serials, many)
    with open(os.path.join(a.out, "compare.md"), "w") as f:
        f.write(prov.here(ROOT, sys.argv[1:]) + text)
    print(text, end="")

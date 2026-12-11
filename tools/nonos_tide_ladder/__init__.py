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
"""The Tide ladder: every machine class of abi/engine.toml [tiers_v1]
booted at its memory, its set laid on a fresh data disk, and the gate
class pass collected.

    python3 tools/nonos-tide-ladder.py --image IMG --models DIR [--class 8g]... \\
        [--out DIR] [--smp N] [--timeout S] [--twice]

Run on a host with /dev/kvm (the launcher uses KVM where it opens). The pinned members of a class are fetched by the launcher
--model; the others (the DeepSeek distills) must already be in DIR under
their model-set names, and are checked against userland/tide_engine/
MODELS.md before anything boots. Each class serial log and the gate
lines go under --out, and summary.md tabulates them. With --twice each
class boots again, a second machine of the class, and the summary says
how many of its records were identical on both (Bd).
"""

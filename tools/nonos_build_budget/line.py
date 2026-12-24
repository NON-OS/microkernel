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
"""The line a build prints at its end, so every build shows the laptop
the three figures of budget (budget.json): its wall time, the peak resident
memory of its process tree, the builders of nix included (tree.py), and how far
the disk holding the checkout and the nix store grew.

    [BUDGET] wall=412.3s peak=5.81GiB disk=12.40GB

Steps prints the same disk figure for each step of a build as the step
ends, and its wall time, so a build shows where its disk goes:

    [STEP] seal 2/6 capsules wall=640.2s disk=+8.31GB"""

import os
import threading
import time

from . import tree

GIB = 1 << 30


def around(main, paths=(".", "/nix/store"), every=0.5):
    """main() result, with the budget line printed once it returns or
    fails; the figures are sampled every `every` seconds meanwhile."""
    begun, base, done = time.monotonic(), tree.used(paths), threading.Event()
    seen = {"peak": 0, "grew": 0}

    def sample():
        while True:
            seen["peak"] = max(seen["peak"], tree.tree_rss(os.getpid()))
            seen["grew"] = max(seen["grew"], tree.used(paths) - base)
            if done.wait(every):
                return

    worker = threading.Thread(target=sample, daemon=True)
    worker.start()
    try:
        return main()
    finally:
        done.set()
        worker.join()
        print(f"[BUDGET] wall={time.monotonic() - begun:.1f}s peak={seen['peak'] / GIB:.2f}GiB "
              f"disk={seen['grew'] / 1e9:.2f}GB", flush=True)


class Steps:
    """Call with the name of each step as it starts, then close() at the end;
    each step ends with a [STEP] line: its wall time and how far the disk
    holding `paths` grew in it, or shrank when the store was collected."""

    def __init__(self, paths=(".", "/nix/store"), clock=time.monotonic, used=None, out=print):
        self.paths, self.clock, self.out = paths, clock, out
        self.used = used or (lambda: tree.used(self.paths))
        self.name = None

    def __call__(self, name):
        self.close()
        self.name, self.began, self.base = name, self.clock(), self.used()

    def close(self):
        if self.name is not None:
            grew = (self.used() - self.base) / 1e9
            self.out(f"[STEP] {self.name} wall={self.clock() - self.began:.1f}s disk={grew:+.2f}GB", flush=True)
        self.name = None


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
"""The steps of a boot that runs several go-std batches: the setup of
userland/nonos_go/test/go-std.steps, through its console shot, then for
each batch its rounds of resume and a wait for its SUMMARY, which ends
"(batch K)". The first batch is the kernel tool go-std; a further batch K
is the store capsule go-std-K, started with install (tools/nonos_seal/
go_std.py). The batches share one endpoint pair, so the Ctrl-C before
each round also ends the program of the batch before; a batch that the
installer refuses prints no record, and the comparison shows it as not
run, not as failed."""

import sys

from . import batches, spec

SETUP_END = "shot:console"
ROUND = ["type:libctest1", "key:ret", "wait:40", "key:ctrl+c", "wait:5", "type:{cmd}", "key:ret", "wait:300",
         "shot:batch{k}-{n:02d}"]


def setup(text):
    """The lines of a go-std.steps file through its console shot."""
    lines = text.splitlines()
    if SETUP_END not in lines:
        raise ValueError(f"the steps file has no {SETUP_END} line")
    return lines[:lines.index(SETUP_END) + 1]


def steps(text, ks, rounds=5):
    """The steps file for batches ks, the first the kernel tool."""
    out = setup(text)
    for i, k in enumerate(ks):
        cmd = "go-std resume" if i == 0 else f"install go-std-{k} resume"
        for n in range(1, rounds + 1):
            out += [line.format(cmd=cmd, k=k, n=n) for line in ROUND]
        out += [f"# Batch {k} that never printed its verdict fails here.", f"until:(batch {k}):900"]
    return "\n".join(out) + "\n"


def run(a):
    """nonos_go_std steps STEPS BATCHES SETTING: the steps file on stdout."""
    with open(a.batches, encoding="utf-8") as f:
        count = len(batches.read(f.read()))
    try:
        value = [int(k) for k in a.setting.split(",")] if "," in a.setting else a.setting
        ks = spec.parse(value, count)
        with open(a.steps, encoding="utf-8") as f:
            print(steps(f.read(), ks), end="")
    except ValueError as e:
        print(f"nonos_go_std: {e}", file=sys.stderr)
        return 2
    return 0

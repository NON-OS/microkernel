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
"""The flake checks of CI split into shards by the time each took to build.

Round robin over the sorted names put every long build on one runner: the
upstream suites a release check reads came to more than four hours there,
while six of the eight shards finished inside twenty-five minutes. Here each
check carries a weight, the minutes of build its derivations took in CI, a
derivation several checks share split among them, and the checks go to the
shards longest first, each to the shard with the least so far. A check no
weight file names counts as DEFAULT minutes; every check lands in exactly one
shard, whatever the weights say.

    python3 -m nonos_ci_shards plan --weights FILE --shards N --shard I NAMES.json
    python3 -m nonos_ci_shards weights --drvs DRVS.json LOG... > FILE
    python3 -m nonos_ci_shards check FILE...

`plan` prints the names of shard I, one a line; `weights` measures from the
logs of `nix build -L` jobs (GitHub logs, timestamped) and the drv paths of
the checks (`nix eval --json .#checks.SYSTEM --apply` drvPath), reading each
closure with nix-store; `check` holds a weight file to its form."""

import json
import re
import subprocess
from datetime import datetime

DEFAULT = 1.0
FLOOR = 0.5
TS = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.\d+)?Z (.*)$")
PREFIX = re.compile(r"^([A-Za-z0-9+._-]+)> ")
DRV = re.compile(r"^/nix/store/[a-z0-9]{32}-(.+)\.drv$")


class ShardError(ValueError):
    pass


def spans(text, cut=()):
    """{derivation name: minutes from its first to its last line} of one log
    of `nix build -L`, whose lines a build prefixes with `NAME> `. A build
    named in `cut` was still running when its job hit its limit: it counts to
    the last line of the whole log, a floor on what it takes."""
    first, last = {}, {}
    end = None
    for raw in text.splitlines():
        m = TS.match(raw)
        if not m:
            continue
        t = datetime.fromisoformat(m.group(1))
        end = t
        p = PREFIX.match(m.group(2))
        if not p:
            continue
        name = p.group(1)
        first.setdefault(name, t)
        last[name] = t
    for name in cut:
        last[name] = end
    return {n: (last[n] - first[n]).total_seconds() / 60 for n in first}


def merge(maps):
    """The longest span each derivation took in any of the logs."""
    out = {}
    for m in maps:
        for n, v in m.items():
            out[n] = max(v, out.get(n, 0.0))
    return out


def weights(closures, took):
    """{check: minutes}: FLOOR, and each derivation of its closure that took
    time, split evenly among the checks whose closures hold it."""
    users = {}
    for deps in closures.values():
        for d in set(deps):
            users[d] = users.get(d, 0) + 1
    out = {}
    for check, deps in closures.items():
        w = FLOOR + sum(took[d] / users[d] for d in set(deps) if d in took)
        out[check] = round(w, 1)
    return out


def closures(drvs):
    """{check: [names of the derivations its build needs]} through nix-store."""
    out = {}
    for check, drv in drvs.items():
        paths = subprocess.run(["nix-store", "-qR", drv], capture_output=True, text=True, check=True).stdout.split()
        out[check] = sorted({DRV.match(p).group(1) for p in paths if DRV.match(p)})
    return out


def plan(names, weight, shards, default=DEFAULT):
    """[[names] for each shard]: longest first, each to the shard with the
    least weight so far, the lower index on a tie; names in a shard sorted."""
    if shards < 1:
        raise ShardError("at least one shard")
    if len(set(names)) != len(names):
        raise ShardError("a check named twice")
    load = [0.0] * shards
    out = [[] for _ in range(shards)]
    for name in sorted(names, key=lambda n: (-weight.get(n, default), n)):
        i = min(range(shards), key=lambda k: (load[k], k))
        out[i].append(name)
        load[i] += weight.get(name, default)
    return [sorted(s) for s in out]


def cover(names, parts):
    """What keeps the shards from holding every check exactly once: a check
    in no shard, a check in two, a name that is no check."""
    out = []
    seen = {}
    for i, part in enumerate(parts):
        for n in part:
            if n in seen:
                out.append("%s: in shards %d and %d" % (n, seen[n], i))
            seen[n] = i
    for n in names:
        if n not in seen:
            out.append("%s: in no shard" % n)
    wanted = set(names)
    for n in seen:
        if n not in wanted:
            out.append("%s: not a check" % n)
    return out


def loads(parts, weight, default=DEFAULT):
    return [round(sum(weight.get(n, default) for n in p), 1) for p in parts]


def problems(data):
    """What keeps a weight file from being one: a JSON object of check names
    to non-negative minutes, its keys sorted."""
    if not isinstance(data, dict):
        return ["not an object of check names to minutes"]
    out = []
    keys = list(data)
    if keys != sorted(keys):
        out.append("names not sorted")
    for k, v in data.items():
        if not isinstance(v, (int, float)) or isinstance(v, bool) or v < 0:
            out.append("%s: not a number of minutes" % k)
    return out


def load(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    bad = problems(data)
    if bad:
        raise ShardError("%s: %s" % (path, "; ".join(bad)))
    return data

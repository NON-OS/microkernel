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
"""The command line of nonos_ci_shards; see its module docstring."""

import argparse
import json
import sys

from . import ShardError, closures, cover, load, loads, merge, plan, problems, spans, weights


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_ci_shards")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("plan", help="the checks of one shard")
    p.add_argument("--weights", required=True)
    p.add_argument("--shards", type=int, required=True)
    p.add_argument("--shard", type=int, required=True)
    p.add_argument("--loads", action="store_true", help="print the weight of every shard to stderr")
    p.add_argument("names", help="a JSON list of check names")
    v = sub.add_parser("cover", help="every shard's checks, and that each check is in exactly one")
    v.add_argument("--weights", required=True)
    v.add_argument("--shards", type=int, required=True)
    v.add_argument("names", help="a JSON list of check names")
    w = sub.add_parser("weights", help="measure weights from CI logs")
    w.add_argument("--drvs", required=True, help="JSON object of check name to drv path")
    w.add_argument("--cut", action="append", default=[],
                   help="a build its job's limit cut off, counted to the end of the log (repeatable)")
    w.add_argument("logs", nargs="+")
    c = sub.add_parser("check", help="hold weight files to their form")
    c.add_argument("files", nargs="+")
    a = ap.parse_args(argv)
    try:
        if a.cmd == "plan":
            with open(a.names, encoding="utf-8") as f:
                names = json.load(f)
            weight = load(a.weights)
            if not 0 <= a.shard < a.shards:
                raise ShardError("shard %d of %d" % (a.shard, a.shards))
            parts = plan(names, weight, a.shards)
            if a.loads:
                print("shard minutes: %s" % loads(parts, weight), file=sys.stderr)
            for n in parts[a.shard]:
                print(n)
            return 0
        if a.cmd == "cover":
            with open(a.names, encoding="utf-8") as f:
                names = json.load(f)
            weight = load(a.weights)
            parts = plan(names, weight, a.shards)
            for i, part in enumerate(parts):
                print("shard %d: %d checks, %s minutes" % (i, len(part), loads([part], weight)[0]))
                for n in part:
                    print("  %s" % n)
            bad = cover(names, parts)
            for line in bad:
                print("nonos_ci_shards: %s" % line, file=sys.stderr)
            if not bad:
                print("every one of the %d checks is in exactly one of %d shards" % (len(names), a.shards))
            return 1 if bad else 0
        if a.cmd == "weights":
            with open(a.drvs, encoding="utf-8") as f:
                drvs = json.load(f)
            took = merge(spans(open(p, encoding="utf-8", errors="replace").read(), a.cut) for p in a.logs)
            out = weights(closures(drvs), took)
            print(json.dumps(dict(sorted(out.items())), indent=1))
            return 0
        bad = 0
        for path in a.files:
            with open(path, encoding="utf-8") as f:
                for line in problems(json.load(f)):
                    print("%s: %s" % (path, line), file=sys.stderr)
                    bad += 1
        return 1 if bad else 0
    except ShardError as e:
        print("nonos_ci_shards: %s" % e, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())

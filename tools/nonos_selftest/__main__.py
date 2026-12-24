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


"""tools/nonos-selftest [options]: boot the three self-test images, then judge
every attack each printed.

  tools/nonos-selftest                 build the selftest image, boot all three
  tools/nonos-selftest --only capsule  one boot (capsule, attest, linux)
  tools/nonos-selftest --only stage    the stage lane of ADR 0004, never by default
  tools/nonos-selftest --iommu         the capsule boot behind a vIOMMU
  tools/nonos-selftest --dry-run       print the commands, run nothing
  tools/nonos-selftest --replay DIR    each boot writes DIR/<boot>.log, no build or boot

The logs and the report are under --out (target/selftest): capsule.log,
attest.log, linux.log, stage.log when asked, report.txt and report.json.
Exit 0 when every boot ran and every attack was refused; 1 when one escaped,
never ran, or a boot did not finish; 2 when a build failed or a tool could
not start; 3 when nothing failed but a build reached its bound, so a lane
is not run."""

import argparse
import os
import sys

from . import boots, build, check, guard, replay, run


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos-selftest", description=__doc__.split("\n\n")[0],
                                 epilog=__doc__.split("\n\n", 1)[1],
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", action="append", choices=boots.CHOICES, help="one boot; repeat for more")
    ap.add_argument("--out", default="target/selftest", help="where the logs and the report go")
    ap.add_argument("--iommu", action="store_true", help="the capsule boot behind a vIOMMU (--lane iommu=intel)")
    ap.add_argument("--no-build", action="store_true", help="use the copy, its keys and its image as they are")
    ap.add_argument("--timeout", type=int, default=3600, help="seconds each boot may take")
    ap.add_argument("--build-timeout", type=int, default=7200, help="seconds each image build or build part may take: selftest, linux, stage, attest")
    ap.add_argument("--dry-run", action="store_true", help="print the commands and run nothing")
    ap.add_argument("--replay", metavar="DIR", help="replay DIR/<boot>.log as each serial log (replay.py)")
    a = ap.parse_args(argv)
    if a.timeout <= 0 or a.build_timeout <= 0:
        ap.error("timeouts are seconds, more than 0")
    if not os.path.isfile(check.CHECK):
        ap.error("run from the repository root")
    root = os.getcwd()
    plan = boots.plan(a.only, root, a.out, a.iommu)
    if a.replay:
        # Nothing makes, signs or boots: the guard has nothing to hold.
        plan, a.no_build = [replay.boot(b, a.replay) for b in plan], True
    elif why := guard.refusal(plan, root, not a.no_build):
        print(f"selftest: refused: {why}", file=sys.stderr)
        return 2
    results = []
    if not a.no_build:
        results.append(("build", run.prepare(build.prepare([b.name for b in plan]), a.build_timeout, a.dry_run)))
        if results[0][1] not in run.RAN:
            return run.verdict(results, 0, [b.name for b in plan])
    build_bound = None if a.no_build else a.build_timeout
    results += [(b.name, run.boot(b, a.timeout, a.dry_run, build_bound)) for b in plan]
    booted = run.booted(plan, results)
    rc = check.judge(booted, os.path.abspath(a.out), a.dry_run) if booted else 0
    return run.verdict(results, rc, [b.name for b in plan])


if __name__ == "__main__":
    sys.exit(main())

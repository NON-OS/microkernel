#!/usr/bin/env python3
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
"""The release procedure, from a green main to a published image
(release_procedure/__init__.py says what it does and never does).

  release_procedure.py --list
  release_procedure.py --hands                                             the owner checklist
  release_procedure.py --image target/dev/tree/.../nonos.img --dev-image   a dry run
  release_procedure.py --image <sealed nonos.img> --live [--from STEP]     a release

Exit 0 when no check failed, 1 when one did, 2 on wrong arguments, and 3
when a live run stops for the owner, the bench or a blocked row. Every
command's output and summary.txt are kept in the run directory."""

import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from release_procedure import options, plan, report  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.walk import walk  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main(argv):
    opts = options.parse(argv, ROOT)
    if opts.list or opts.hands:
        print(report.hands(plan.STEPS) if opts.hands else report.listing(plan.STEPS))
        return 0
    commit = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    out = os.path.abspath(opts.out or os.path.join(ROOT, "target", "release-procedure", commit[:12]))
    os.makedirs(out, exist_ok=True)
    print(f"release procedure: {'live' if opts.live else 'dry run'} at {commit[:12]}, since {opts.base}, into {out}")
    code, done = walk(plan.STEPS, Ctx(ROOT, out, opts, commit), report.say)
    print(f"release procedure: {report.summary(out, commit, opts.live, code, done)}; exit {code}")
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

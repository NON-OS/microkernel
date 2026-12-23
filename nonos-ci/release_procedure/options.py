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
"""The command line, and the combinations it refuses.

A live run may not skip a check and may not run on a development image:
either would let a release pass a step it never took. Arguments it cannot
use are exit 2 with the reason, as argparse does."""

import argparse
import subprocess

from .plan import ids


def parser():
    ap = argparse.ArgumentParser(prog="release_procedure.py", description="The release procedure; a dry run unless --live.")
    ap.add_argument("--image", help="the image of this commit: a development nonos.img, or the sealed release nonos.img")
    ap.add_argument("--dev-image", action="store_true", help="the image is a development image (a dry run only)")
    ap.add_argument("--base", help="the tag of the last release; default the newest v* tag behind HEAD")
    ap.add_argument("--out", help="the run directory; default target/release-procedure/<commit>")
    ap.add_argument("--skip", action="append", default=[], choices=ids(), metavar="STEP", help="a step not run, reported as skipped (a dry run only)")
    ap.add_argument("--from", dest="start", default=ids()[0], choices=ids(), metavar="STEP", help="the step to start at")
    ap.add_argument("--artifacts", help="the artifact tree the image was built from, nix build .#PROFILE (SC-3)")
    ap.add_argument("--rebuilt", help="the nonos-build.json a second machine wrote for this commit (SC-4)")
    ap.add_argument("--rebuilder", help="the machine that wrote it, named in the verdict (SC-4)")
    ap.add_argument("--assets", help="the directory of the published release assets (REL-5)")
    ap.add_argument("--gate-summary", help="the summary.txt of tools/kvm-host/gate.sh at this commit (REL-8)")
    ap.add_argument("--live", action="store_true", help="stop at every owner step, bench job, blocked row and failure")
    ap.add_argument("--list", action="store_true", help="the steps, their rows and kinds, and nothing run")
    ap.add_argument("--hands", action="store_true", help="the checklist of owner and bench steps, and nothing run")
    return ap


def last_tag(root):
    done = subprocess.run(["git", "describe", "--tags", "--abbrev=0", "--match", "v[0-9]*", "HEAD"],
                          cwd=root, capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else None


def parse(argv, root):
    ap = parser()
    opts = ap.parse_args(argv)
    if opts.list or opts.hands:
        return opts
    if opts.live and (opts.dev_image or opts.skip):
        ap.error("a live run takes the sealed release image and skips nothing")
    if not opts.image and "image" not in opts.skip:
        ap.error("--image is needed: the image built from this commit")
    opts.base = opts.base or last_tag(root)
    if not opts.base:
        ap.error("no v* tag behind HEAD: pass --base, and fetch the tags if the clone has none")
    opts.skip = set(opts.skip)
    return opts

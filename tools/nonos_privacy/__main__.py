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
"""tools/nonos-privacy: one subcommand per privacy row (PV1 to PV7). Each
prints its findings, a PASS or FAIL line, and with --out writes the evidence
the release table quotes: the commit, the image sha256 and the logs."""

import argparse
import sys

from . import amnesic, at_rest, capture, claims, identifying, refusals


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos-privacy", description=__doc__.split("\n", 1)[0])
    sub = ap.add_subparsers(dest="row", required=True)
    for module in (capture, identifying, at_rest, refusals, amnesic, claims):
        module.add(sub)
    a = ap.parse_args(argv)
    return a.func(a)


if __name__ == "__main__":
    sys.exit(main())

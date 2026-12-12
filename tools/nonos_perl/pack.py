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
"""The files perl-test carries, as one pack the runner writes out under its
work directory (the format and reader of ruby-test: nonos_ruby.pack and
userland/nonos_ruby/suite/unpack.h), or laid out in a directory for a run
on the build machine (suite/check.sh).

    python3 -m nonos_perl.pack OUT --build BUILD --suite SUITE [--lay]"""

import argparse
import sys

from nonos_ruby import carry as ruby_carry
from nonos_ruby.pack import lay, pack

from .carry import Refused, carried


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_perl.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--build", required=True, help="the Perl build tree, OUT/build of build.sh")
    ap.add_argument("--suite", required=True, help="userland/nonos_perl/suite")
    ap.add_argument("--lay", action="store_true", help="lay the files out in OUT, no pack")
    a = ap.parse_args(argv)
    try:
        files = carried(a.build, a.suite)
        if a.lay:
            lay(files, a.out)
        else:
            data = pack(files)
            with open(a.out, "wb") as f:
                f.write(data)
    except (Refused, ruby_carry.Refused, OSError) as e:
        print(f"nonos_perl.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_perl.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

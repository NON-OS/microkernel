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
"""nonos_libcxx_tests LIBCXX OUT: the run list (OUT/tests.txt: name, id,
threads, flags, tab-separated) and the skip list (OUT/skips.txt: name and
why) from LIBCXX, libc++'s source tree (libcxx/)."""

import argparse
import sys
from collections import Counter
from pathlib import Path

from . import select
from .lit_expr import Error


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_libcxx_tests", description=__doc__.split("\n\n")[0])
    ap.add_argument("libcxx")
    ap.add_argument("out")
    a = ap.parse_args(argv)
    try:
        run, skip = select.choose(a.libcxx)
    except Error as e:
        ap.error(str(e))
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "tests.txt").write_text("".join(f"{n}\t{i}\t{t}\t{m}\t{' '.join(f)}\n" for n, i, t, m, f in run))
    (out / "skips.txt").write_text("".join(f"{n}\t{w}\n" for n, w in skip))
    why = Counter(w.split(":")[0].split(" ")[0] for _, w in skip)
    print(f"nonos_libcxx_tests: {len(run)} to run, {len(skip)} left out "
          f"({', '.join(f'{k} {v}' for k, v in why.most_common())})")
    return 0


if __name__ == "__main__":
    sys.exit(main())

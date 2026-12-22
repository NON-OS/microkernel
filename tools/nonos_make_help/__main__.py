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
"""tools/nonos-make-help [--write | --check]: the help of make; --write puts the
target list in docs/build/make-targets.md, --check exits 1 when it is stale.
Any wrong annotation exits 1."""

import os
import sys

from . import DOC, entries, markdown, page_with_block, text


def main(argv=None, root=None):
    argv = sys.argv[1:] if argv is None else argv
    root = root or os.getcwd()
    _, bad = entries(root)
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    if argv in (["--write"], ["--check"]):
        path = os.path.join(root, DOC)
        with open(path, encoding="utf-8") as f:
            page = f.read()
        want = page_with_block(page, markdown(root))
        if want is None:
            print(f"{DOC} has no generated block to fill", file=sys.stderr)
            return 1
        if argv == ["--write"]:
            with open(path, "w", encoding="utf-8") as f:
                f.write(want)
        elif want != page:
            print(f"{DOC} is stale: tools/nonos-make-help --write", file=sys.stderr)
            return 1
    elif argv:
        print(__doc__, file=sys.stderr)
        return 2
    else:
        sys.stdout.write(text(root))
    return 0


if __name__ == "__main__":
    sys.exit(main())

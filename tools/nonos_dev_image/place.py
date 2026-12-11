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

"""Where the copy lives: a link in the checkout to a place outside it."""

import os
import shutil
import sys
from pathlib import Path

from . import paths

# The public operator key of the checkout, which the seal compares the
# throwaway key of the copy with at <copy>/../../../ (nonos_seal/dev_market.py).
OPERATOR_PUB = ".keys/marketplace_operator_ed25519.pub"


def place_tree():
    """Make TREE the link to tree_home(), moving a copy made before it there.
    Every path under TREE still names the copy, and a process started in it
    runs, as cargo sees it, outside the checkout. The public operator key of
    the checkout is linked where the seal looks for it from the copy."""
    tree, home = paths.TREE, paths.tree_home()
    if tree.is_symlink():
        if Path(os.readlink(tree)) != home:
            tree.unlink()
    elif tree.is_dir():
        if home.exists():
            sys.exit(f"nonos-dev-image: both {tree} and {home} hold a copy; remove one")
        home.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(tree), str(home))
    home.mkdir(parents=True, exist_ok=True)
    if not tree.is_symlink():
        tree.parent.mkdir(parents=True, exist_ok=True)
        os.symlink(home, tree)
    pub = home.parents[2] / OPERATOR_PUB
    if (paths.ROOT / OPERATOR_PUB).is_file() and not pub.is_symlink():
        pub.parent.mkdir(parents=True, exist_ok=True)
        pub.unlink(missing_ok=True)
        os.symlink(paths.ROOT / OPERATOR_PUB, pub)

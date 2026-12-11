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

"""The content of the source recipes, brought into the copy before its seal."""

import sys
import tomllib

from . import paths


def linux_sources():
    """The content of the source recipes in the linux_sources of the copy, each
    held to its pin, from the cache, the content branch of this checkout or
    upstream (tools/nonos_linux_sources): the copy has no remote of its own, so
    this runs here, and the seal of the copy finds it present. A recipe nothing
    here gives is said and left out of the catalogue of the copy, as a
    development build may; a release seal never leaves one out."""
    with open(paths.TREE / "nonos.toml", "rb") as f:
        where = tomllib.load(f).get("linux_sources", "")
    if not where:
        return
    from nonos_linux_sources.ensure import ensure

    try:
        for package, came in ensure((paths.TREE / where).resolve(), repo=paths.ROOT, absent_ok=True):
            print(f"nonos-dev-image: {package} from {came}")
    except ValueError as why:
        sys.exit(f"nonos-dev-image: the source recipes' content: {why}")

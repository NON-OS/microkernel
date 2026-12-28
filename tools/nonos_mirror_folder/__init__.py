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

"""The folder the NONOS package mirror serves, made in one run and held to
the tree's pins, ready to copy to mirror.nonos.software:

    tools/nonos-mirror-folder --out DIR [--sources DIR] [--cache DIR] [--source-cache DIR]
    tools/nonos-mirror-folder --out DIR --check

DIR/linux/ then holds every file a listing of the NONOS mirror names: each
source recipe's content as <B>.tar, as the sources lock pins it, and each
app image as <measurement>.image and <measurement>.chunks, as its entry
under nonos-data/market/images pins it. With --source-cache, DIR/sources/
also holds each pinned source file of the capsule builds by its sha256, as
tools/nonos_source_fetch asks the mirror for it. DIR/pages/ is laid from them,
exactly what is pushed: one directory for each repository whose Pages site
serves the mirror, each chunk of an image a file named by its BLAKE3, no file
over 100 MB and no site over 1 GB (pages.py, docs/market/mirror-pages.md).
--check makes nothing and names every file that is missing or not its pin,
with the command that makes it. Nothing is published: pushing DIR/pages is
the owner's."""

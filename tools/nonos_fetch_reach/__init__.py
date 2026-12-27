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

"""Whether everything a device or a build fetches is still where the tree
says it is, asked of the network without downloading it:

    tools/nonos-fetch-reach [--json FILE] [--only KIND]

collect.py names each URL with where the tree pins it and, where the tree
knows it, the size it must have; probe.py asks each with HEAD, or for its
first byte where HEAD is refused, four at a time. A URL that is gone, or
whose size is not the pinned one, is named, and the run exits 1.

It is run by hand and by the weekly workflow (fetch-reach.yml), never by a
pull request: a mirror that is down for a day must not stop a change."""

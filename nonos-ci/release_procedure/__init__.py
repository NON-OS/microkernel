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
"""The release procedure, step by step, from a green main to a published
image (docs/roadmap/release-process.md).

The procedure runs every check it can run itself and stops at every step
that belongs to the owner: the version, the cut, the seal and its signature,
the publish. It never signs, seals, tags, writes VERSION or publishes; an
owner step only prints what the owner does. Booted runs go to the evidence
bench and are printed as jobs, since this host is not the bench.

A dry run walks the whole procedure on a development image and passes when
no check is broken; a row that is not yet ready reads as blocked, never as
passed. A live run stops at the first owner step and at anything blocked."""

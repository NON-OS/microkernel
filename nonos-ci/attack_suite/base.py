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
"""The base system came up: the endpoint of no service was refused at spawn. A
capsule whose endpoint collided, or whose registration failed, is a service
the desktop needs and never got; the attacks can all be refused while it is
missing, as NKA-2026-142 crypto_pool was (the image went black after the
splash). No boot of the suite collides an endpoint on purpose."""

import re

FAILED = (
    re.compile(r"capsule_endpoint_collision:(\S+)"),
    re.compile(r"(\S+): service endpoint registration failed"),
)


def base_failures(log):
    """Each line that says the endpoint of a service was refused, as said."""
    return [line.strip()[:160] for line in log.splitlines() if any(p.search(line) for p in FAILED)]

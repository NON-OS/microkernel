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
"""The TLS server name a link to a Tor relay may carry: the shape the anon
client draws for every link (userland/capsule_net_anon/src/link/sni_random.rs),
"www." then 8 to 20 letters of the base32 alphabet then ".net", the shape tor
clients send. A name of that shape is accepted only on a link to a relay the
consensus named (report.py), so it cannot carry anything to a peer the image
did not choose; any other name still has to be on the allow-list."""

import re

SHAPE = re.compile(r"www\.[a-z2-7]{8,20}\.net")


def relay_link_name(name):
    return SHAPE.fullmatch(name) is not None

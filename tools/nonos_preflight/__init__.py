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
"""nonos-preflight: every image configuration checked on the host, in under
a minute and with no nix build, before a KVM host spends hours booting it.
For each profile, the image and its development twin (tools/nix/profiles.json,
from config.nix through profiles.nix): the store fits what vfs loads; each
shipped the sealed manifest of the capsule is one the kernel build accepts in that
mode; the grant of each capsule lies inside its ceiling, and the image ceiling
holds every grant; the capsules each boot lane expects are in its image;
and inputs.json is current. One line per failure; non-zero when any."""

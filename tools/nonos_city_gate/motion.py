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
"""--motion off: Z held in the City once it is open, so its decoration (smoke,
steam, a climbing figure) stands still in every frame the gate counts or
shoots, whatever the Motion setting of the desktop says. The City says
[CITY-MOTION] on or off once a frame painted that way is painted
(capsule_city look_lines.rs), and the gate waits for it."""

OFF = "[CITY-MOTION] off"


def still(city):
    """Press Z until the City says its decoration stands still."""
    if OFF in city.serial.text():
        return
    city.qmp.key("z", 1)
    city.serial.wait(lambda t: OFF in t, 2, 60, "the City's [CITY-MOTION] off line")

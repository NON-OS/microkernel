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

"""The battery lanes: a laptop's battery and AC adapter, as the SSDT that
battery.py writes, added with -acpitable. One battery a machine, so one of
these a boot. 5% is low without powering the guest off (battery.py)."""

from .battery import ssdt

# name: (percent, charging, adapter on)
BATTERIES = {
    "battery=low": (5, False, False),
    "battery=charging": (40, True, True),
    "battery=full": (100, False, True),
}


def table(name):
    """The SSDT for one battery lane."""
    percent, charging, ac = BATTERIES[name]
    return ssdt(percent, charging, ac)

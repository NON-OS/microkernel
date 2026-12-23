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
"""The Apple bench: the real stage and kernel run on Apple cores under macOS.

QEMU enters the raw boot object at EL2 the way iBoot does (machine.py), on
the cores of the Mac through Hypervisor.framework, and the panel is read back
as text (panel.py). Apple system registers are undefined to a guest there, so
both images are patched first (sysreg.py), and the stage before it is
enrolled (build.py): what is measured is what runs. The guest has no Apple
device, so a run here is not a run on a bare Mac.
"""

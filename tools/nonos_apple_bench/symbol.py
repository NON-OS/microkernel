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
"""The function a sampled program counter is in. The kernel maps its image
high, the low 40 bits of an address being the physical one, so the address
in the ELF is that less where the stage placed the kernel, which the panel
says ("kernel placed at")."""

import subprocess

from . import elf

PHYSICAL = (1 << 40) - 1


def address(pc, load, base):
    physical = pc & PHYSICAL
    if physical < load:
        raise ValueError(f"{pc:#x} lies below the kernel placed at {load:#x}")
    return physical - load + base


def find(path, pc, load):
    at = address(pc, load, elf.link_base(path.read_bytes()))
    out = subprocess.run(["llvm-symbolizer", f"--obj={path}", "-f", "-C", f"{at:#x}"],
                         check=True, capture_output=True, text=True).stdout
    return at, out.splitlines()[0]

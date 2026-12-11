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

"""The aarch64 and riscv64 rows. They boot the kernel of the architecture on
QEMU virt through the boot checks of the tree, which judge the serial log:
scripts/check_aarch64_boot.py core cell, once on GICv2 and once on GICv3,
and scripts/check_riscv64_boot.py. Neither image carries the attack suite,
so a row selftest is that check, and its record names it.

The core cell boots the kernel with the -kernel of QEMU, with no loader, and the
kernel stops at its check of the loader by design; the cell holds it to
reaching that stop with the GIC up and no trap. The riscv64 kernel stops at
"the VM layer is not ported": that check passing means the port goes as far
as it claims, which is not NONOS running, so the row fails with
HWM-NOT-PORTED (failures.md HW-T1-004)."""

from .row import Row

ARCH_ROWS = [
    Row("aarch64-virt-gicv2", "arch", arch="aarch64", machine="virt,gic-version=2", cpu="max",
        firmware="direct", mem_gb=1, image="aarch64-core", expect=("[GIC] v2, distributor",)),
    Row("aarch64-virt-gicv3", "arch", arch="aarch64", machine="virt,gic-version=3", cpu="max",
        firmware="direct", mem_gb=1, image="aarch64-core", expect=("[GIC] v3, distributor",)),
    Row("riscv64-virt", "arch", arch="riscv64", machine="virt", cpu="rv64",
        firmware="opensbi", mem_gb=1, image="riscv64-core"),
]

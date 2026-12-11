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
"""Build the device tree and QEMU arguments for the Apple interrupt cell."""

from pathlib import Path
import fdt_tree
import subprocess
import tempfile
from .machine_checks import AIC_BASE, AIC_COMPATIBLE, AIC_CORE_SIZE, AIC_EVENT
from .qemu_args import QEMU_FLAGS, kernel_args


def aic_args(qemu, elf):
    """Build a virt tree with the GIC node changed to AIC3."""
    tmp = Path(tempfile.mkdtemp())
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{QEMU_FLAGS[1]},dumpdtb={stock}", *QEMU_FLAGS[2:]],
                   check=True, capture_output=True)
    root, rsv = fdt_tree.parse(stock.read_bytes())
    gics = [n for n in root.walk() if "arm,gic-v3" in fdt_tree.compatible(n)]
    if len(gics) != 1 or gics[0].get("phandle") is None:
        raise ValueError("virt's tree does not have exactly one GICv3 node with a phandle")
    gic = gics[0]
    gic.name = f"interrupt-controller@{AIC_BASE:x}"
    gic.props = [("phandle", gic.get("phandle")),
                 ("compatible", fdt_tree.strings(*AIC_COMPATIBLE)),
                 ("#interrupt-cells", fdt_tree.cells(3)),
                 ("interrupt-controller", b""),
                 ("reg", fdt_tree.cells(0, AIC_BASE, 0, AIC_CORE_SIZE, 0, AIC_EVENT, 0, 4)),
                 ("reg-names", fdt_tree.strings("core", "event"))]
    gic.children = []
    # The virt generic ECAM host routes its INTx to the GIC this replaced. An
    # Apple PCIe controller is apple,pcie, a host the kernel does not parse,
    # so its tree has no such routes for the kernel to refuse.
    pcie = [n for n in root.children if "pci-host-ecam-generic" in fdt_tree.compatible(n)]
    if len(pcie) != 1:
        raise ValueError("virt's tree does not have exactly one generic ECAM host at its root")
    root.children.remove(pcie[0])
    (tmp / "aic.dtb").write_bytes(fdt_tree.build(root, rsv))
    return kernel_args(elf, "apple-aic") + ["-dtb", str(tmp / "aic.dtb")]

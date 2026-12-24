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
"""The aarch64 machine (--arch aarch64): QEMU virt with a GICv3, an SMMUv3
and edk2 (AAVMF) booting an ESP directory, as the esp cells of
scripts/check_aarch64_boot.py boot it, with the devices of a desktop:
a virtio boot disk, GPU at the screen size, keyboard, tablet and RNG,
each behind the SMMU (iommu.THROUGH), since the kernel confines every
bus master to a domain and refuses one it cannot confine. With --lane
gpu=gop-only it has no GPU: edk2 leaves a linear framebuffer in RAM
(ramfb), as the firmware of a Mac does. The serial console, the QMP socket and the display modes are those of the x86_64
machine, so tools/nonos-drive steps it the same way."""

import os
import platform
import shutil

from . import machine
from .iommu import THROUGH
from .watch import launch

CODE_PATHS = ("/usr/share/AAVMF/AAVMF_CODE.fd", "/usr/share/qemu-efi-aarch64/QEMU_EFI.fd")
VARS_PATHS = ("/usr/share/AAVMF/AAVMF_VARS.fd",)
GOP_ONLY = "gpu=gop-only"


def accel():
    """The guest at native speed where the host is arm64 with a hypervisor
    (KVM on Linux, the hypervisor framework on Apple silicon), the
    emulator otherwise, slow and enough."""
    host = platform.machine().lower()
    if host in ("arm64", "aarch64"):
        if platform.system() == "Darwin":
            return ["-accel", "hvf", "-cpu", "host"]
        if os.access("/dev/kvm", os.R_OK | os.W_OK):
            return ["-accel", "kvm", "-cpu", "host"]
    return ["-accel", "tcg,thread=multi,tb-size=1024", "-cpu", "max"]


def found(env, paths):
    """The firmware file the flake shell names in `env`, else the first of
    `paths` that exists; None when neither does."""
    named = os.environ.get(env)
    if named and os.path.isfile(named):
        return named
    return next((p for p in paths if os.path.isfile(p)), None)


def firmware(target):
    """edk2 for aarch64 and a fresh copy of its variable store under
    `target` each boot: a kept one remembers a boot order from another set
    of devices and tries those first."""
    code, store = found("AAVMF", CODE_PATHS), found("AAVMF_VARS", VARS_PATHS)
    if not code or not store:
        raise FileNotFoundError("no edk2 for aarch64: run in the flake shell, or install AAVMF")
    vars_copy = os.path.join(target, "aavmf-vars.fd")
    shutil.copyfile(store, vars_copy)
    return ["-drive", f"if=pflash,format=raw,unit=0,readonly=on,file={code}",
            "-drive", f"if=pflash,format=raw,unit=1,file={vars_copy}"]


def devices(qmp, size, gop_only=False):
    """A desktop on virt: virtio-gpu at `size`, or ramfb at the size edk2
    sets, keyboard, tablet, RNG, each reaching memory through the SMMU, and
    no network card."""
    w, h = size
    t = THROUGH
    return ["-device", "ramfb" if gop_only else f"virtio-gpu-pci,xres={w},yres={h}{t}",
            "-device", f"virtio-keyboard-pci{t}", "-device", f"virtio-tablet-pci{t}",
            "-device", f"virtio-rng-pci{t}", "-nic", "none", "-qmp", f"unix:{qmp},server,nowait"]


def store_disk(store):
    """The disk image `store` as a second virtio disk behind the SMMU: the
    disk the kernel finds the NONOS store on, at LBA 256 (tools/nonos-store-pack).
    None attaches nothing."""
    if store is None:
        return []
    if not os.path.isfile(store):
        raise FileNotFoundError(f"--store-disk names no file: {store}")
    return ["-drive", f"if=none,id=store,format=raw,file={os.path.abspath(store)}",
            "-device", f"virtio-blk-pci,drive=store{THROUGH}"]


def command(esp, target, mem, smp, size, serial, to_file, display, store=None, gop_only=False):
    """The whole qemu-system-aarch64 command for the ESP directory `esp`,
    with the store disk `store` when one is named. acpi=off makes edk2
    publish the device tree the loader boots from; iommu=smmuv3 gives the
    kernel an SMMU to confine devices with."""
    if not os.path.isdir(esp):
        raise NotADirectoryError(f"--image for --arch aarch64 is an ESP directory, such as "
                                 f"target/esp-aarch64 from make nonos-mk-arm-esp: {esp}")
    return ["qemu-system-aarch64", "-machine", "virt,gic-version=3,acpi=off,iommu=smmuv3", *accel(),
            "-m", mem, "-smp", str(smp), *firmware(target),
            "-drive", f"if=none,id=esp,format=raw,file=fat:rw:{os.path.abspath(esp)}",
            "-device", f"virtio-blk-pci,drive=esp{THROUGH}", *store_disk(store),
            *devices(os.path.join(target, "qmp.sock"), size, gop_only),
            *machine.serial(serial, to_file), *display, "-no-reboot"]


def run(a, target, size):
    """Boot the ESP that --image names and follow it as the x86_64 machine
    is followed: to the timeout and the --expect patterns when the serial
    goes to a file, else until QEMU leaves. No TPM is attached on aarch64."""
    if a.tpm:
        print("note: the aarch64 machine has no TPM; --tpm is ignored", flush=True)
    if set(a.lane) - {GOP_ONLY}:
        return f"nonos-qemu: the aarch64 machine has one lane, {GOP_ONLY}"
    to_file = a.headless or a.shown or a.vnc is not None
    display = machine.display(a.headless, a.shown, a.vnc)
    smp = machine.cpus(a.smp)
    try:
        cmd = command(a.image or "target/esp-aarch64", target, a.mem, smp, size, a.serial, to_file, display,
                      a.store_disk, GOP_ONLY in a.lane)
    except (FileNotFoundError, NotADirectoryError) as e:
        return f"nonos-qemu: {e}"
    print(" ".join(cmd), flush=True)
    return launch(cmd, a.serial, a.timeout if to_file else 0, a.expect)

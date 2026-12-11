# Virtual machines

NONOS runs as a guest under QEMU, VirtualBox, VMware, Hyper-V and UTM. This
page says what every guest needs and what NONOS drives in each one. A page
per hypervisor gives the steps.

| Hypervisor | Host | Page | Status in 0.9.4 |
|---|---|---|---|
| QEMU with KVM | Linux | [Try it in a virtual machine first](README.md#try-it-in-a-virtual-machine-first) | the boot tool and the emulated matrix run it; the guide run is pending |
| VirtualBox 7 | Windows, macOS on Intel, Linux | [vm-virtualbox.md](vm-virtualbox.md) | not tested in this release |
| VMware Workstation 17 and Fusion 13 | Windows, Linux, macOS on Intel | [vm-vmware.md](vm-vmware.md) | not tested in this release |
| Hyper-V | Windows | [vm-hyper-v.md](vm-hyper-v.md) | boots to the menu; setup cannot be answered (no keyboard driver) |
| UTM 4 | macOS | [vm-utm.md](vm-utm.md) | not tested in this release |

A row moves to tested only with a run on record: the commit, the image
SHA-256, the steps followed, and the log of the boot.

## What every guest needs

- **UEFI firmware.** The image boots only through its EFI system partition;
  there is no BIOS path ([Requirements](requirements.md#processor-and-firmware)).
- **Secure Boot off,** unless the NONOS db certificate is enrolled in the
  firmware of the guest. With Secure Boot on, the firmware of these
  hypervisors trusts the Microsoft keys, and the loader is not signed by
  them.
- **A random source.** RDRAND passed through from the host CPU, a virtual
  TPM, or a virtio-rng device. With none, the boot menu lists
  `HARDWARE RNG` as missing.
- **An x86_64 processor with NX.** Under UTM on Apple silicon that means an
  emulated x86_64 guest, which is slow.
- **Memory.** The emulated matrix boots the selftest image in 2 GiB
  ([emulated-matrix.md](../hardware/emulated-matrix.md)); the Qwen step in
  setup and Linux programs need more, and 8 GiB is what the QEMU boots use.
- **A keyboard NONOS drives.** The boot menu, setup and the installer are
  driven from the keyboard: an i8042 PS/2 keyboard or a USB keyboard.

## The image as a virtual disk

`nonos.img` is a raw GPT disk ([Get an image](get-an-image.md)). QEMU and
UTM take it as it is; the others take a converted copy. `qemu-img` writes
each format:

| Hypervisor | Format | Command |
|---|---|---|
| VirtualBox | VDI | `qemu-img convert -f raw -O vdi nonos.img nonos.vdi` |
| VMware | VMDK | `qemu-img convert -f raw -O vmdk nonos.img nonos.vmdk` |
| Hyper-V | VHDX | `qemu-img convert -f raw -O vhdx -o subformat=dynamic nonos.img nonos.vhdx` |

The converted disk boots the way the stick does: amnesic, with nothing
written to any other disk unless you install.

To try the installer, add a second, empty disk of 2177 MiB or more on an
NVMe or SATA controller. The installer replaces everything on the disk you
name ([Install to disk](install-to-disk.md)).

## What NONOS drives in a guest

| Part | QEMU | VirtualBox | VMware | Hyper-V |
|---|---|---|---|---|
| Disk | virtio-blk, NVMe, SATA | SATA, NVMe | SATA, NVMe, PVSCSI, LSI | storvsc (host-proved, not booted) |
| Network | virtio-net, e1000, e1000e | e1000 (PRO/1000 MT) | vmxnet3, e1000, e1000e | netvsc (not booted) |
| Keyboard | PS/2, USB | PS/2 | PS/2 | none |
| Display | the firmware framebuffer, virtio-gpu | the firmware framebuffer | the firmware framebuffer | the firmware framebuffer |

The disk drivers find a controller by its PCI class, not by a list of
vendor ids: any SATA (AHCI) or NVMe controller a hypervisor emulates is
offered to the same driver QEMU boots with (`classify_pci`,
[`src/hardware/broker/class.rs:59-60`](../../src/hardware/broker/class.rs#L59-L60 "BLOCK")).
Status per part is in the [hardware matrix](../hardware/MATRIX.md).

## See also

- [Requirements](requirements.md)
- [Troubleshooting](troubleshooting.md)
- [Emulated hardware matrix](../hardware/emulated-matrix.md)

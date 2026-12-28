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

"""The lanes with no disk, one line each. A plain lane adds its QEMU
arguments; {audio} is the audio backend, and each sound lane names an
audiodev of its own, since a make target may define none. A swap lane puts
its model in place of one of the devices of machine.py: the virtio NIC, tpm-crb
or the virtio GPU (vmware-svga, gpu=bga, gpu=gop-only)."""

PLAIN = {
    "usb-audio": "-audiodev {audio},id=lane-usb-snd "
                 "-device usb-audio,id=lane-usb-audio,audiodev=lane-usb-snd,bus=xhci.0",
    "AC97": "-audiodev {audio},id=lane-ac97-snd -device AC97,audiodev=lane-ac97-snd",
    # A reader with no card in it: driver.ccid0 finds the slot empty.
    "usb-ccid": "-device usb-ccid,bus=xhci.0",
    "usb-tablet": "-device usb-tablet,bus=xhci.0,id=lane-usb-tablet",
    "usb-kbd": "-device usb-kbd,bus=xhci.0,id=lane-usb-kbd",
    "virtio-tablet": "-device virtio-tablet-pci",
    # A virtio keyboard, which QEMU hands its keys to once driver.virtio_input
    # takes it, so a key QMP sends reaches that driver rather than PS/2.
    "virtio-kbd": "-device virtio-keyboard-pci,id=lane-virtio-kbd",
    "virtio-balloon": "-device virtio-balloon-pci",
    "vmbus": "-device vmbus-bridge -device hv-balloon",
    # Not a device: the machine stops at power-off instead of exiting, so a
    # test can read its memory after the wipe. The launcher -no-reboot
    # makes a restart a power-off, so a restart stops there too.
    "hold-at-off": "-action shutdown=pause",
    # Not a device: an SSDT with one thermal zone past its passive trip point
    # and below its hot and critical ones (capsule_acpi/test/thermal-passive.aml,
    # from thermal_passive_ssdt.py), so the ACPI service has a zone to read and
    # nothing shuts down. The path is from the repository, where QEMU starts.
    # And a lid whose _LID says open (lid-open.aml, from firmware_unread_ssdt.py),
    # so the service finds a lid and reads it, on the same boot.
    "acpi-thermal-passive": "-acpitable file=userland/capsule_acpi/test/thermal-passive.aml "
    "-acpitable file=userland/capsule_acpi/test/lid-open.aml",
    # Not a device: two SSDTs whose code never ends (capsule_acpi/test/
    # loop-load.aml and loop-ini.aml, from acpi_loop_ssdt.py): one loops while
    # it loads, the other's two devices loop in _INI, busy and asleep. And a
    # lid whose _LID and a battery whose _BST answer a string (unread.aml, from
    # firmware_unread_ssdt.py), so the service says in plain words what it
    # cannot read of each, on the same boot; and in that table a routing
    # table (_PRT) with one entry to keep and one to refuse.
    "acpi-loop": "-acpitable file=userland/capsule_acpi/test/loop-load.aml "
    "-acpitable file=userland/capsule_acpi/test/loop-ini.aml "
    "-acpitable file=userland/capsule_acpi/test/unread.aml",
}

# The screen sizes a gpu=virtio- lane offers: the splash smallest (no logo),
# a small laptop panel, a common one, Full HD, and one that takes the 1.5x scale.
SCREENS = ((640, 480), (1280, 800), (1366, 768), (1920, 1080), (2560, 1440))

NICS = ("e1000", "e1000e", "igb", "rtl8139", "pcnet", "vmxnet3", "tulip")

# lane: (the device it takes the place of, its model)
SWAPS = {
    **{f"nic={n}": ("nic", n) for n in NICS},
    "tpm-tis": ("tpm", "tpm-tis"),
    "vmware-svga": ("gpu", "vmware-svga"),
    "bochs-display": ("gpu", "bochs-display"),
    # QEMU usb-net offers RNDIS and CDC-ECM configurations, on the xHCI the
    # machine always has; as net0 its frames are those of the capture.
    "nic=usb-net": ("nic", "usb-net,bus=xhci.0"),
    # QEMU -vga std: the Bochs display (1234:1111) driver.bga is for.
    "gpu=bga": ("gpu", "VGA"),
    # The virtio GPU on a 1024x768 panel, the smallest display mode windows
    # are fitted to (demo_screen_proofs app_windows.rs).
    "gpu=1024x768": ("gpu", "virtio-vga,vectors=0,edid=on,xres=1024,yres=768"),
    # No PCI display at all: The GOP of OVMF over ramfb, the boot framebuffer alone.
    "gpu=gop-only": ("gpu", "ramfb"),
    # No display device at all, not even ramfb: the firmware has no Graphics
    # Output Protocol, the loader hands over no framebuffer, and the machine
    # is a server with no screen; what it says goes to the serial port.
    "gpu=none": ("gpu", "none"),
    # The same virtio GPU with another preferred mode in its EDID, so a UI
    # change can be booted and screendumped at more than one screen size.
    **{f"gpu=virtio-{w}x{h}": ("gpu", f"virtio-vga,vectors=0,edid=on,xres={w},yres={h}") for w, h in SCREENS},
    # Not a device in place of another: iommu.py rewrites the machine for it.
    "iommu=intel": ("iommu", "intel"),
    "iommu=amd": ("iommu", "amd"),
    # No IOMMU even where a drive attached would bring VT-d in
    # (pkg_drive.iommu): the posture of a machine without one.
    "iommu=none": ("iommu", "none"),
    # The data disk, with its plan and the models it lays down, on an NVMe
    # controller in place of virtio-blk: driver.nvme0 serves it, the disk
    # The direct reads of Tide lend to (docs/kernel/tide-direct-read.md).
    "data=nvme": ("data", "nvme,serial=NONOS-DATA"),
    # The same disk on the SATA controller q35 has of its own: driver.ahci0.
    # The system partition is on port 0 of it.
    "data=ahci": ("data", "ide-hd,bus=ide.2,serial=NONOS-DATA"),
    # The install target on virtio-blk in place of NVMe, for --installed: the
    # the storage of installed system then measures virtio-blk (nonos-records).
    "target=virtio-blk": ("target", "virtio-blk-pci,serial=NONOS-TARGET"),
    # Neither: siblings.py pairs the HDA and the NIC as one device on bus 0.
    "hda-beside-nic": ("audio", "beside-nic"),
    # No HDA controller at all: the audio service plays through the USB
    # audio driver, which the xHCI of every machine brings, and finds no
    # output device only on an image built without that driver
    # (capsule_audio sink/client.rs, server/announce.rs).
    "hda=none": ("sound", "none"),
    # Neither: nic_port.py moves the NIC behind a root port of its own, with
    # the id lane-nic, so a row can pull it out (nonos-drive unplug:lane-nic).
    "nic-pull": ("nicport", "pull"),
    # Neither: with --usb-data, the data disk on the xHCI gets the id
    # lane-usb-data, so a row can pull the disk the store is written to out
    # of the running machine (nonos-drive unplug:lane-usb-data).
    "usb-data-pull": ("usbdata", "pull"),
    # Neither: with --usb, the stick the machine boots from, on the xHCI,
    # gets the id lane-usb-stick, so a row can pull the disk a stick boot
    # keeps its store on out of the running machine (nonos-drive
    # unplug:lane-usb-stick).
    "usb-stick-pull": ("usbstick", "pull"),
}

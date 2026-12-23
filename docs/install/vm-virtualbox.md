# Virtual machines: VirtualBox

Part of [Virtual machines](virtual-machines.md). Written for VirtualBox 7.
Not tested in this release.

## Make the disk

```
qemu-img convert -f raw -O vdi nonos.img nonos.vdi
```

## Make the machine

1. **New**, with **Type** `Other` and **Version** `Other/Unknown (64-bit)`.
   Give it 4096 MB or more, and at least one processor.
2. Do not create a disk in the wizard; choose **Do Not Add a Virtual Hard
   Disk**.
3. **Settings, System, Motherboard:** tick **Enable EFI (special OSes
   only)**. Leave **Enable Secure Boot** unticked. For a TPM, set **TPM** to
   `v2.0`.
4. **Settings, System, Processor:** tick **Enable PAE/NX**.
5. **Settings, Storage:** on the SATA controller, add `nonos.vdi`. To try
   the installer, add a second, empty VDI of 2177 MiB or more on the same
   controller ([`userland/nonos_disk/src/layout/sizes.rs:39`](../../userland/nonos_disk/src/layout/sizes.rs#L39 "MIN_DISK_SECTORS")).
6. **Settings, Network:** leave **Adapter 1** on `Intel PRO/1000 MT
   Desktop (82540EM)`, which `capsule_driver_e1000` drives (device 0x100E,
   [pci.rs](../../userland/capsule_driver_e1000/src/constants/pci.rs#L23 "0x100E")).

## Boot it

Start the machine. The NONOS boot menu appears; pick Standard. Setup and the
installer take the keyboard VirtualBox gives every guest, an i8042 PS/2
keyboard ([ports.rs](../../userland/capsule_driver_ps2_input/src/constants/ports.rs#L19 "CTL_WRITE_CONFIG")).

If the menu lists `HARDWARE RNG` as missing, the host processor did not
pass RDRAND through ([`nonos-bootloader/src/bootmenu/ready.rs:58`](../../nonos-bootloader/src/bootmenu/ready.rs#L58 "hardware_rng_available")); turn on the TPM in step 3.

## See also

- [Virtual machines](virtual-machines.md)
- [First boot](first-boot.md)

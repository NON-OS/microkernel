# Virtual machines: VMware

Part of [Virtual machines](virtual-machines.md). Written for VMware
Workstation 17 and Fusion 13 on an Intel host. Not tested in this release.

## Make the disk

```
qemu-img convert -f raw -O vmdk nonos.img nonos.vmdk
```

## Make the machine

1. **Create a New Virtual Machine**, **Custom**, **I will install the
   operating system later**, guest **Other**, version **Other 64-bit**.
2. **Firmware type** `UEFI`. Under **Options, Advanced**, leave **Enable
   secure boot** unticked.
3. Give it 4096 MB or more.
4. **Network:** `vmxnet3` or `e1000e`; NONOS drives both
   ([capsule_driver_vmxnet3](../../userland/capsule_driver_vmxnet3/src/constants/pci.rs#L18 "VMXNET3_DEVICE_ID"), [capsule_driver_e1000e](../../userland/capsule_driver_e1000e/src/constants/ids.rs#L22 "I82574")).
5. **Disk:** **Use an existing virtual disk**, `nonos.vmdk`, on a SATA or
   NVMe controller. To try the installer, add a second, empty disk of 2177
   MiB or more on the same kind of controller ([`userland/nonos_disk/src/layout/sizes.rs:39`](../../userland/nonos_disk/src/layout/sizes.rs#L39 "MIN_DISK_SECTORS")).

## Boot it

Power on. The NONOS boot menu appears; pick Standard. Setup and the
installer take the i8042 PS/2 keyboard VMware gives every guest ([ports.rs](../../userland/capsule_driver_ps2_input/src/constants/ports.rs#L19 "CTL_WRITE_CONFIG")).

A virtual TPM needs the machine to be encrypted in VMware. Without one, the
guest needs RDRAND from the host processor; if the menu lists
`HARDWARE RNG` as missing, it did not get it.

## See also

- [Virtual machines](virtual-machines.md)
- [First boot](first-boot.md)

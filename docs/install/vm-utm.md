# Virtual machines: UTM

Part of [Virtual machines](virtual-machines.md). Written for UTM 4 on macOS.
Not tested in this release.

NONOS 0.9.4 ships an x86_64 image only. On a Mac with Apple silicon, UTM
runs it by emulating an x86_64 processor, which is slow: expect minutes
where KVM takes seconds. On a Mac with an Intel processor, UTM virtualizes
it.

## Make the machine

1. **Create a New Virtual Machine**, **Emulate** on Apple silicon or
   **Virtualize** on Intel, then **Other**.
2. Skip the ISO; boot from the disk instead.
3. **Architecture** `x86_64`, **System** the default `q35`. Give it 4096 MB
   or more.
4. Finish the wizard, then open the settings of the machine:
   - **QEMU:** leave **UEFI Boot** ticked.
   - **Drives:** **Import** `nonos.img` as it is, on the `VirtIO` interface.
     To try the installer, add a second, empty drive of 2177 MiB or more on
     the `NVMe` interface.
   - **Devices:** add a virtio RNG device if one is offered, so the boot has
     a random source.

## Boot it

Start the machine. The NONOS boot menu appears in the UTM window; pick
Standard. UTM gives the guest a PS/2 and a USB keyboard, and NONOS drives
both.

## See also

- [Virtual machines](virtual-machines.md)
- [First boot](first-boot.md)

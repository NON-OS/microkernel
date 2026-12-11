# Virtual machines: Hyper-V

Part of [Virtual machines](virtual-machines.md). Written for Hyper-V on
Windows 10 and 11.

**NONOS 0.9.4 cannot be set up under Hyper-V.** A Generation 2 machine, the
only kind with UEFI, has no PS/2 or USB keyboard: its keyboard is a
synthetic VMBus device. NONOS hands VMBus channels to drivers only for
network, SCSI and IDE (`given`,
[`userland/capsule_driver_vmbus/src/guid.rs:102-104`](../../userland/capsule_driver_vmbus/src/guid.rs#L102-L104 "given")),
so the keyboard channel stays closed. The boot menu works, since the
firmware reads the keyboard there; once the kernel starts, setup waits for
keys that never arrive.

What follows boots the image to the menu, which shows the disk and the
firmware path work.

## Make the disk

```
qemu-img convert -f raw -O vhdx -o subformat=dynamic nonos.img nonos.vhdx
```

## Make the machine

1. **New, Virtual Machine**, **Generation 2**. Give it 4096 MB or more, and
   turn off dynamic memory.
2. **Connect Virtual Hard Disk:** **Use an existing virtual hard disk**,
   `nonos.vhdx`.
3. **Settings, Security:** untick **Enable Secure Boot**. Tick **Enable
   Trusted Platform Module** for a TPM.

## Boot it

Connect and start. The NONOS boot menu appears and takes the keyboard.
Picking an entry starts the kernel, which reads the disk through storvsc
and joins the network through netvsc; neither has been booted on Hyper-V in
this release.

## See also

- [Virtual machines](virtual-machines.md)
- [Hardware matrix](../hardware/MATRIX.md)

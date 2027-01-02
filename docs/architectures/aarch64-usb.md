# aarch64: the desktop from a USB stick under QEMU

How to build a USB stick of the aarch64 desktop, boot it under QEMU with its
keyboard and tablet on USB, and what that showed.

## Build and boot

```
make nonos-mk-arm-usb-img
tools/nonos-qemu --arch aarch64 --lane usb --image target/nonos-aarch64.img
```

`nonos-mk-arm-usb-img` lays out the stick as the x86_64 one is, the store at
LBA 256 and the ESP of the arm desktop from 128 MiB
([`mk/25-arm-usb-image.mk:11`](../../mk/25-arm-usb-image.mk#L11 "nonos-mk-arm-usb-img")).
`--lane usb` puts an xHCI controller on the machine behind its SMMU, the
keyboard and the tablet on it in place of the virtio pair, and an image file
as a stick ([`arm_usb.py:26`](../../tools/nonos_qemu/arm_usb.py#L26 "STICK")).
An ESP directory still boots from a virtio disk.

Each device has an id, so `tools/nonos-drive` can pull it and plug it back in.
The stick goes back with this step:

```
plug:usb-storage,bus=xhci.0,port=1,drive=stick,removable=on,id=lane-usb-stick
```

## What ran

Under QEMU 11.1.1 on emulated cores, 2027-01-02, with the SMMU in service and
no device outside a domain. None of it has run on Apple hardware.

- edk2 and the loader started the desktop from the stick, and the loader read the store from it.
- `driver.xhci0`, `driver.usb_hid0` and `driver.usb_msc0` started, and the desktop took keys and the pointer over USB alone.
- On a stick that held the records setup keeps, a file written in the Terminal was on the stick after the boot, and a second boot read it back.
- The stick was pulled before a write, and in the middle of one. The write failed, the log said the drive was removed, and the store stayed whole. Plugged back in, it took writes again.
- The keyboard was pulled with a key held and the tablet with a button held. Both worked again after they were plugged back in.

## What is missing

- After the stick is pulled, the next write takes about 15 seconds to fail: a bulk transfer and two control transfers each wait out 5 seconds ([`wait.rs:29`](../../userland/capsule_driver_xhci/src/controller/transfer/bulk/wait.rs#L29 "BULK_TIMEOUT_MS")). The controller driver serves one request at a time, so keys and the pointer stand still until then. QEMU reports nothing for a transfer to a device that left.
- `driver.usb_msc0` serves one stick. With two plugged in, it bound the one without the store.
- No program from the store was started in these boots.

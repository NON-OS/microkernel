# Write a USB stick

How to put `nonos.img` on a USB stick, check that it arrived whole, and boot from it.

## Before you start

- A stick of 2 GB or more. The image is about 995 MiB ([Requirements](requirements.md#usb-stick)).
- Everything on the stick is destroyed.
- The image, built and sealed: `target/release/<profile>/nonos.img` ([Get an image](get-an-image.md)). Write `nonos.img`, not `nonos.iso`.
- Without the signing keys, `make dev-image PROFILE=standard` gives a [development image](../overview/glossary-claim-epoch.md#development-image) at `target/dev/tree/target/release/standard-dev/nonos.img` ([The seal](../build/seal.md#without-the-release-keys)). `make usb` writes it when it is the newest image here, or with `FOR=full`. By hand, put its path in place of `target/release/standard/nonos.img` below. A plain `make dev-image` builds the `qemu` profile, which leaves out the Wi-Fi, Intel and Realtek Ethernet and I2C touchpad drivers.

Find the stick device name first, and check its size, so that you do not write over a disk you need. On Linux:

```
lsblk
```

On macOS:

```
diskutil list
```

Not tested in this release.

## With make, on Linux or macOS

The `usb` target writes the image `make run` starts, the newest one here whichever command built it, and asks for the disk twice:

```
make usb
make usb DISK=/dev/sdX
```

Not tested in this release.

- `make usb` alone prints which image it is, how old, from which commit and signed with which keys, then `Image:` and its path. With no image here it stops with `make usb: no image is here yet; make image builds the desktop`. `FOR=image`, `full`, `dev` or `release` picks the newest of that kind, and `USB_IMG=` names a file of your own. An image of your own is packed into `target/nonos.img` first, as the menu does (`usb_file`, [`tools/nonos_make_words/__main__.py:88`](../../tools/nonos_make_words/__main__.py#L88 "usb_file")).
- With `DISK=` it prints `About to OVERWRITE`, asks you to type the disk path again, and writes nothing if the two differ: it says `Mismatch; not writing.`
- A `DISK=` that names no disk of this machine stops it with `is no disk of this machine (WSL2 and containers see no USB disk)`.
- On Linux it runs `dd` with `bs=4M status=progress conv=fsync`.
- On macOS it unmounts the disk with `diskutil unmountDisk`, writes the raw device (`/dev/rdisk4` for `/dev/disk4`) with `bs=4m`, runs `sync`, and ejects the disk.

When more than one profile is sealed, name the one you mean: `make usb PROFILE=standard DISK=/dev/sdX` writes the release image of `standard`. An image sealed with `install = false` is under `standard-live`, so `PROFILE=standard-live` names it.

## By hand on Linux

Replace `sdX` with the stick name from `lsblk`: the whole disk, not a partition such as `sdX1`. Unmount any of its partitions the desktop mounted first.

```
sudo umount /dev/sdX?*
sudo dd if=target/release/standard/nonos.img of=/dev/sdX bs=4M status=progress conv=fsync
```

Not tested in this release.

## By hand on macOS

Replace `disk4` with the stick name from `diskutil list`.

```
diskutil unmountDisk /dev/disk4
sudo dd if=target/release/standard/nonos.img of=/dev/rdisk4 bs=4m && sync
```

Not tested in this release.

## Windows

This release has no way to write the stick from Windows. `make usb` in WSL2 stops, because WSL2 sees no USB disk. Copy `nonos.img` out of WSL2 and write it from a Linux or macOS machine.

## Check the write

Compare the stick with the image, byte for byte, over the length of the image. The stick is larger than the image, so `cmp` reads only as many bytes as the image holds. On Linux:

```
sudo cmp -n "$(stat -c %s target/release/standard/nonos.img)" target/release/standard/nonos.img /dev/sdX && echo same
```

Not tested in this release.

On macOS:

```
sudo cmp -n "$(stat -f %z target/release/standard/nonos.img)" target/release/standard/nonos.img /dev/rdisk4 && echo same
diskutil eject /dev/disk4
```

Not tested in this release.

`make usb` ejects the stick when it is done. To check its write, plug the stick in again, run `diskutil unmountDisk` on the disk number `diskutil list` shows now, and compare with that number.

`same` means the write arrived whole. Any other answer means it did not: write the stick again, or use another stick or another port. Check before the first boot. The kernel keeps the disk the loader was read from, and a boot from the stick never keeps an internal disk, so a boot whose setup remembered a Wi-Fi network keeps it in the package [store](../overview/glossary-linux-personality.md#store) of the stick itself, and a used stick may no longer match the image.

## Boot from the stick

1. Plug the stick in and turn the machine on.
2. Open the firmware boot menu and choose the stick. The key for that menu depends on the machine.
3. The NONOS boot menu appears and counts down 10 seconds on its default entry. Pick an entry, or let the countdown start the default ([Boot modes](boot-modes.md)).

If the firmware will not start the stick with [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) on, turn Secure Boot off and try again: the loader carries no Secure Boot signature but that of the NONOS db key, which your firmware trusts only if that certificate was enrolled ([Requirements](requirements.md#secure-boot-and-the-tpm)). Not tested in this release. If no NONOS screen appears at all, see [Troubleshooting](troubleshooting.md#the-firmware-does-not-start-the-stick).

## Where this comes from

- Before you start
  - The kernel of the `qemu` profile and the drivers the full set adds: `qemu` in [`tools/nix/config.nix:142-149`](../../tools/nix/config.nix#L142-L149 "qemu"), and the feature lists in `Cargo.toml:612-642`.
- With make, on Linux or macOS
  - The `usb` target, its prompts and both `dd` lines: `USB_IMG` in [`mk/top/boot.mk:35-50`](../../mk/top/boot.mk#L35-L50 "USB_IMG").
- Check the write
  - A boot from the stick keeps the stick, never an internal disk: `asks` in [`src/hardware/block_device/boot_rule.rs:26-28`](../../src/hardware/block_device/boot_rule.rs#L26-L28 "asks"), and `selected` in [`src/hardware/block_device/select.rs:33-45`](../../src/hardware/block_device/select.rs#L33-L45 "selected").
  - Install keeps no answers on the disk this boot came from: `MODES` in [`userland/capsule_setup_wizard/src/render/screens/mode.rs:18-40`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L18-L40 "MODES").

## See also

- [Get an image](get-an-image.md)
- [Boot modes](boot-modes.md)
- [First boot](first-boot.md)
- [Troubleshooting](troubleshooting.md)

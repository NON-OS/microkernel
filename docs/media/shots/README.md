# Screenshots, Section A: boot and desktop

Fourteen frames of one development image booted under QEMU on 2026-12-14:
the loader screens, the boot menu with each of its eight entries selected,
the boot-chain attestation card and the desktop. Every frame is a capture of
the virtual display, uncropped and unedited, with no metadata chunk.

> [!IMPORTANT]
> This is a development image, not a release. Its loader is `dev-qemu` and its
> capsules are admitted on their path alone (`nonos-dev-attest`), so the
> attestation card reads `capsules: path only (development)` and
> `UNVERIFIED`. The version it prints is the `VERSION` file at that commit,
> `0.9.3.5`.

## The image

| Item | Value |
|---|---|
| Commit | `396bb3a06b2e11a00992689ff26829f01145ea8b`, on `main`, 2026-12-14 19:06 UTC, tree `7a602e57fce8606d8757dd68e3083ed4fe7af5c3` |
| Built with | `nix develop --command python3 tools/nonos-dev-image --profile city`, throwaway development keys |
| Image | `nonos.img`, sha256 `b7d972e0305669b84103f95d780004a68ff944d0f6e1804133c99a111f8a5512` |
| Booted with | `tools/nonos-drive --image nonos.img`, lanes `iommu=amd` and `usb-tablet`, `--size 1920x1080`, `--smp 8`, `--mem 8G` |
| Machine | QEMU 11.1.1, `q35,kernel-irqchip=split`, KVM, `-cpu host,+rdrand,+rdseed` |
| Devices | `amd-iommu` with `intremap=on,dma-remap=on`, every virtio device behind it; virtio-vga, virtio-blk, virtio-net, virtio-rng, xHCI with a USB tablet, Intel HDA, swtpm on `tpm-crb` |
| Firmware | the `edk2-x86_64-code.fd` shipped with that QEMU, fresh variables, no Secure Boot keys enrolled |

The file names carry the frame size and the first 12 hex digits of the image
hash: `<shot>_<width>x<height>-b7d972e03056`. The loader draws at the firmware
mode, 1280x800, whatever the display size; the kernel and desktop frames are
1920x1080.

## The frames

| File | What it shows | sha256, first 16 |
|---|---|---|
| [a01-01](a01-01-boot-quiet-start_1280x800-b7d972e03056.png) | the quiet start: the Ø, one bar of checks, `ANY KEY FOR BOOT OPTIONS` | `ba043e3805f7b934` |
| [a01-02](a01-02-boot-menu-standard_1280x800-b7d972e03056.png) | the menu on Standard, `READY ON THIS MACHINE` | `1fac841183bd3fdb` |
| [a01-03](a01-03-boot-menu-hardened-refused_1280x800-b7d972e03056.png) | Hardened, `REFUSED HERE: NO SECURE BOOT, PK, DB` | `a1435c39ba06e906` |
| [a01-04](a01-04-boot-menu-safe-mode_1280x800-b7d972e03056.png) | Safe Mode | `cef5f8e0d06dcd0d` |
| [a01-05](a01-05-boot-menu-air-gapped_1280x800-b7d972e03056.png) | Air-Gapped | `1af73b95990dab67` |
| [a01-06](a01-06-boot-menu-recovery_1280x800-b7d972e03056.png) | Recovery | `9f0003159acc9a90` |
| [a01-07](a01-07-boot-menu-install_1280x800-b7d972e03056.png) | `Install NØNOS` | `42fb6fabec08a0e5` |
| [a01-08](a01-08-boot-menu-no-dma-protection_1280x800-b7d972e03056.png) | No DMA protection, reading `ON` | `173990fad8c431ca` |
| [a01-09](a01-09-boot-menu-shut-down_1280x800-b7d972e03056.png) | Shut down | `dc5e71078ab523a5` |
| [a01-10](a01-10-loader-checks_1280x800-b7d972e03056.png) | the loader checks under way, `MEASURE` | `2e8f925c53fad726` |
| [a01-11](a01-11-kernel-attestation_1920x1080-b7d972e03056.png) | the boot-chain attestation card | `8473b148247e9cef` |
| [a02](a02-desktop-canyon-real-soft_1920x1080-b7d972e03056.jpg) | the desktop, Canyon wallpaper | `000465e1d8ecc908` |
| [a03](a03-workstation-neofetch_1920x1080-b7d972e03056.png) | Files, Editor, Terminal with `neofetch`, Processes | `f938facd278f0c71` |
| [a04](a04-desktop-menu-open_1920x1080-b7d972e03056.jpg) | the Desktop menu open | `459e5f0a64fbd39a` |

Every PNG is byte for byte the frame the runner took. The two desktop frames
are re-encoded from PNG to JPEG at quality 90 to keep the tree small, so their
hashes differ from the runner record.
The front page image, [`hero.jpg`](../hero.jpg) (`6bbc2620ba652398`), is a02 with a03 laid over it
on a dark background with a teal glow; both frames are scaled and given rounded
corners, a thin outline and a shadow, with nothing drawn over what they show.

## What a reader should know

- **No DMA protection reads `ON` on every menu frame.** A `dev-qemu` loader
  gives that consent itself, since no person sits at the menu of a virtual
  machine (`EMULATION_CONSENT`,
  [`nonos-bootloader/src/boot_entry/vars.rs:73-78`](../../../nonos-bootloader/src/boot_entry/vars.rs#L73-L78 "EMULATION_CONSENT")).
  Every other loader takes it from the menu alone
  ([`nonos-bootloader/src/boot_entry/vars.rs:75-77`](../../../nonos-bootloader/src/boot_entry/vars.rs#L75-L77 "nonos-release"))
  and shows `off` until then
  ([`nonos-bootloader/src/bootmenu/list.rs:55-60`](../../../nonos-bootloader/src/bootmenu/list.rs#L55-L60 "dma_consent")).
- **Hardened is refused** because the firmware has no Secure Boot keys.
- **The desktop folders** `workspace`, `documents`, `readme.txt` and `recon`
  are seeded by the development image; `recon` is the scope of the recon
  probe lab (`tools/nix/config.nix`, `recon-lab`).
- **Time and date** on the frames are the clock of the virtual machine.

## Check it yourself

Build the same commit and image, then compare the hash:

```
git checkout 396bb3a06b2e11a00992689ff26829f01145ea8b
nix develop --command python3 tools/nonos-dev-image --profile city
sha256sum <the image path it prints>
```

A development build makes throwaway keys once in its copy of the tree and
keeps them there (`keys`,
[`tools/nonos_dev_image/trust.py:25-35`](../../../tools/nonos_dev_image/trust.py#L25-L35 "keys")),
so a build in another copy signs with other keys and gives another image hash;
the frames show the same screens. To check a file here:

```
sha256sum docs/media/shots/*
```

## See also

- [Section B: the base apps](apps.md)
- [Boot modes](../../install/boot-modes.md): the menu these frames show.
- [Media of the documentation](../README.md)

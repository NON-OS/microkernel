# Building NONOS: reproducibility, seal and boot

This page covers what a build reproduces and what it does not, sealing an
image, booting it, and how a build becomes the installed system.

## What is reproducible, and what is not

**Reproducible**, byte for byte, from the same commit and `nonos.toml` on any
machine: the kernel ELF, every capsule ELF, the Linux userland, the bootloader
EFI binary. `result/nonos-build.json` names every one of them by sha256. Rust
paths are rewritten to fixed names (`/cargo`, `/rust`, `/nonos`), clocks
are those of the commit, and nothing reads the host. `ci-reproducible` builds on
three machines with no shared cache and fails if any hash differs.

**Not reproducible, by design:** the sealed image. Enrolling a binary under a
STARK root draws fresh randomness for every proof, and the signatures need
keys no build ever sees. Two seals of one commit differ in their trailers,
signatures and roots, never in the artifacts inside them: the seal ends by
rebuilding the kernel and loader from the tree and failing unless they are the
ones it sealed.

The kernel and loader embed what the tree holds: the capsule trust set under
`nonos-data/trust`, the kernel root, and the public keys of the kernel. The seal
writes those files and a maintainer commits them, so the next `nix build` gives exactly
the sealed artifacts. Until the public keys of the kernel are committed under
`nonos-data/trust/keys/`, `nix build` leaves the loader out and writes
`bootloader/README` saying why (`tools/nix/artifacts.nix`).

A trust set that is there can still be stale: a `Capsule.mk` that narrows or
widens a grant changes `capsules.json` at once, and the sealed manifest only
at the next seal. The kernel build refuses to start while any capsule it ships
has a sealed manifest granting other caps (`scripts/check_sealed_caps.py`), so
no image ships an old grant under new code; the seal rewrites the manifest.

## Seal

```
nix run.#seal -- [--profile P] [--release]
```

Runs on the machine that holds the release keys, outside
the sandbox, in the order the trust chain needs:

1. the market index and the model catalogue, signed by the market operator
 key, which two capsules embed (`nonos-data/market`, `nonos-data/models`);
2. each capsule certificate and signed manifest, then one STARK enrollment
 of the set, carried `dev_only` ones only ([ADR 0007](../../../adr/0007-dev-set-scoped.md));
3. the kernel, built against that set, enrolled under its own root;
4. the loader, built against the kernel root and the public keys of the kernel,
 enrolled under its own root;
5. the kernel signed (Ed25519 and ML-DSA-65) with its trailer embedded,
 `boot_root.approval` and `kernel.approval` from the device policy key,
 Secure Boot from the db key, then the ESP, the store, the USB image and the
 ISO in `target/release/<profile>/`;
6. every check the boot will make (the trust ledger, every signature, every
 declared capability, every STARK proof by the gates' own verifier), and the
 rebuild above.

It stages only public files, never prints or copies a key, and refuses to
stage anything git would track as a private one. `--release` also refuses a
dirty tree, the dev profile, and a production loader without Secure Boot.
Then commit the staged files under `nonos-data/`.

## Boot

```
nix run.#qemu # the sealed image, in a window
nix run.#qemu -- --tpm # with a software TPM (measured boot)
nix run.#qemu -- --install-target # beside a blank NVMe disk to install to
nix run.#qemu -- --installed # the disk the installer wrote, alone
nix run.#qemu -- --fresh --model auto # a new data disk with the Qwen tier setup picks
nix run.#qemu -- --stick # the sealed stick alone, as hardware boots it
```

A boot runs from the ESP, as its own FAT drive, and a virtio data disk with
the store and the disk plan, as mk/10-qemu.mk laid them out. The data disk,
and the encrypted volume on it, is kept from one boot to the next; a new seal
or `--fresh` starts it again (`tools/nonos_qemu/disk.py`).

`--headless --timeout N --expect PATTERN` is the boot smoke CI runs.

## From the build to the installed system

The image is `target/release/<profile>/nonos.img`: the package store at
LBA 256 and the EFI system partition from 128 MiB, the layout an installed disk
uses (`userland/nonos_disk_map`). The ESP holds:

```
EFI/BOOT/BOOTX64.EFI the enrolled, Secure Boot signed loader
EFI/nonos/kernel.bin the signed kernel with its STARK trailer
EFI/nonos/bootloader.trailer the loader STARK trailer
EFI/nonos/boot_root.approval the record the kernel holds the loader to
EFI/nonos/kernel.approval under which the TPM releases the device secret
EFI/nonos/boot.cfg
startup.nsh
```

The installer copies these from memory, not from the stick: the loader hands
the verified bytes to the kernel, and the installer reads them back with
`MkInstallSource`. So the disk gets the exact files that booted and were
checked. It writes the same `boot.cfg` and `startup.nsh` the seal writes, and
carries the signed programs and setup answers from the running store. What
was sealed is what is installed, with no second path.

`target/release/<profile>/nonos-release.json` records it all: the build
manifest, every sealed file by sha256, and what to commit.

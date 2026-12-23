# Make targets: seal and boot

The targets that seal and boot an image, their variables, writing a USB stick, and every option of a QEMU boot; part of [Make targets](make-targets.md).

## Seal and boot

| target | what it does |
|---|---|
| `seal` | `nix run .#seal`, with `--profile` when `PROFILE` is set and `SEAL_ARGS` appended; the [seal](../overview/glossary-rollback-index.md#seal) needs signing keys (`SEAL_ARGS`, `Makefile:91-92`) |
| `boot` | `nix run .#qemu` with `--tpm`: the sealed image under QEMU with a software TPM (`BOOT_DISK`, `Makefile:96-97`); `SMP` (1 to 256), `IOMMU` (`intel` or `amd`, an emulated VT-d or AMD-Vi with interrupt remapping) and `GPU` (`gop` or `bga`) choose the machine, and `dev-boot` and `qemu` take the same ([`Makefile:51-69`](../../Makefile#L51-L69 "BOOT_HW")) |
| `boot-install` | `boot` with a blank NVMe disk beside the image, to try the installer (`QEMU_ARGS`, [`mk/top/boot.mk:8-9`](../../mk/top/boot.mk#L8-L9 "boot-install")) |
| `boot-installed` | `boot` of the NVMe disk the installer wrote, alone (`QEMU_ARGS`, [`mk/top/boot.mk:13-14`](../../mk/top/boot.mk#L13-L14 "boot-installed")) |
| `dev-image` | runs `tools/nonos-dev-image` in the development shell: the [development image](../overview/glossary-claim-epoch.md#development-image) of `PROFILE`, sealed with throwaway keys; unset, the qemu twin with the City and the Tide engine added, and with `BARE=1` the qemu twin alone; the development IOMMU opt-ins `.nonos-config` names (`make menu`) go in with `--with-feature`, and only there (`DEV_DESKTOP`, [`mk/top/dev.mk:9-19`](../../mk/top/dev.mk#L9-L19 "dev-image")) |
| `dev-boot` | boots the image `dev-image` wrote, with `--tpm` (`DEV_ATTR`, [`mk/top/dev.mk:22-23`](../../mk/top/dev.mk#L22-L23 "dev-boot")) |
| `full` | the full system: `tools/nonos-dev-image --profile standard`, the development twin of `standard` with every driver, sealed with throwaway keys at `target/dev/tree/target/release/standard-dev/nonos.img`; the opt-ins of `.nonos-config` stay out (`FULL_IMAGE`, [`mk/top/dev.mk:29-32`](../../mk/top/dev.mk#L29-L32 "FULL_IMAGE")) |
| `boot-full` | boots that image with `--tpm` and the machine `SMP`, `IOMMU` and `GPU` ask for, and says to run `make full` first when it is not there ([`mk/top/dev.mk:34-36`](../../mk/top/dev.mk#L34-L36 "boot-full")) |
| `test-image` | the shared test image: the twin of `standard` with Tide, the image viewer, every runtime runner a row of `tools/nonos_test_image/rows.toml` names and the packages drive of `--rust-drive`, stamped by sha256 in `target/dev/test-image.json`; it is written where `make full` writes ([`mk/top/dev.mk:41-46`](../../mk/top/dev.mk#L41-L46 "test-image")) |
| `test-rows` | walks every row of that registry on the stamped test image in the fewest boots, one result per row in `results.jsonl` under `ROWS_OUT`, `target/rows` unless set; it says to run `make test-image` first when there is no stamp ([`mk/top/dev.mk:42-50`](../../mk/top/dev.mk#L42-L50 "ROWS_OUT")) |
| `twice` | two builds of one source: seals the development image of `PROFILE`, has Nix build every derivation of it this machine built a second time from the same inputs, seals the image again and compares the two byte for byte, naming each output, file or region that differs; it exits 1 when anything differs ([`mk/top/dev.mk:52-58`](../../mk/top/dev.mk#L52-L58 "twice")) |
| `qemu`, `qemu-tpm`, `qemu-install`, `qemu-installed` | the names these had before `boot`: `qemu` boots without a TPM, the other three add `--tpm` (`QEMU_ARGS`, [`mk/top/boot.mk:15-25`](../../mk/top/boot.mk#L15-L25 "qemu")) |
| `usb` | writes the sealed image to `DISK` (`USB_IMG`, [`mk/top/boot.mk:29-42`](../../mk/top/boot.mk#L29-L42 "usb")) |

[seal.md](seal.md) says what the seal does and what to use instead when you do not hold the release keys.

### Variables

| variable | effect |
|---|---|
| `PROFILE` | the profile to build, seal or boot; empty means the one `nonos.toml` names (`ATTR`, `Makefile:45-46`) |
| `FRESH=1` | passes `--fresh`: a new data disk, and a new software TPM (`BOOT_DISK`, `Makefile:49`) |
| `MODEL=` | passes `--model` once per word: a Qwen tier name, or `auto` (`BOOT_DISK`, `Makefile:49`) |
| `BARE=1` | with `dev-image` and no `PROFILE`, builds the qemu twin without the City and the Tide engine (`DEV_DESKTOP`, [`mk/top/dev.mk:12`](../../mk/top/dev.mk#L12 "DEV_DESKTOP")) |
| `QEMU_ARGS` | more options for the QEMU runner, listed below |
| `SEAL_ARGS` | more options for the seal, such as `--release` |
| `DISK` | the device `usb` writes |
| `NIX` | the `nix` command to run (`NIX`, `Makefile:47`) |

```
PROFILE=airgapped make build seal boot
make dev-boot FRESH=1 MODEL=auto
```

Not tested in this release.

### Writing a USB stick

```
make usb
make usb DISK=/dev/sdX
```

Not tested in this release.

Without `DISK`, `make usb` prints the path of the sealed image, or says there is none, and stops. With it, the target says the disk will be overwritten and asks you to type the disk path a second time; on a mismatch it writes nothing. On Linux it writes with `sudo dd` and `conv=fsync`; on macOS it unmounts the disk, writes to the raw `rdisk` device and ejects it (`USB_IMG`, [`mk/top/boot.mk:29-42`](../../mk/top/boot.mk#L29-L42 "usb")). Every byte on that disk is lost. [Write a USB stick](../install/usb-stick.md) walks through it.

## Options of a QEMU boot

`make boot`, `make dev-boot` and `nix run .#qemu` run the QEMU runner in `tools/nonos_qemu`. Pass options after `--`, or through `QEMU_ARGS` (`args`, [`tools/nonos_qemu/__main__.py:64-78`](../../tools/nonos_qemu/__main__.py#L64-L78 "args")):

| option | what it does |
|---|---|
| `--profile P` | boots the image sealed for `P`; without it, the only image under `target/release` |
| `--image PATH` | boots this disk image instead of a sealed one |
| `--tpm` | attaches a software TPM 2.0 |
| `--fresh` | starts the data disk again from the image, and the TPM with it |
| `--stick` | boots the sealed stick alone, with no [data volume](../overview/glossary-claim-epoch.md#data-volume) |
| `--usb` | with `--stick`, plugs the stick into the USB controller as mass storage |
| `--model TIER` | lays a Qwen tier on a new data disk; `auto` picks the tier setup would pick for `--mem` |
| `--smp N` | CPUs; the default is 8, or every core of the host when it has fewer |
| `--mem SIZE` | memory, `8G` by default |
| `--net nat` or `--net off` | user mode networking, or none; `nat` is the default |
| `--install-target` | attaches a blank 8 GiB NVMe disk with the serial `NONOS-TARGET` |
| `--installed` | boots that NVMe disk alone |
| `--headless` | no window; the [serial console](../overview/glossary-rollback-index.md#serial-console) goes to `--serial`, by default `target/qemu/serial.log` |
| `--timeout N` | stops a headless boot after `N` seconds |
| `--expect PATTERN` | a pattern the serial console must show; repeat it for more |

The machine is a q35 with UEFI firmware, a virtio VGA at 1920 by 1080, a USB controller, a virtio RNG, a virtio network card when `--net nat`, the TPM on a CRB interface when `--tpm`, and Intel HD Audio (`devices`, [`tools/nonos_qemu/machine.py:193-205`](../../tools/nonos_qemu/machine.py#L193-L205 "devices")). The blank install disk is `INSTALL_TARGET_GB` gibibytes ([`tools/nonos_qemu/machine.py:23`](../../tools/nonos_qemu/machine.py#L23 "INSTALL_TARGET_GB")).

A boot runs from the [ESP](../overview/glossary-dma-pool.md#esp), copied out of the image into a folder QEMU serves as a FAT drive, and from a virtio data disk that carries the [package store](../overview/glossary-linux-personality.md#package-store). The data disk, and the encrypted volume on it, is kept from one boot to the next; an image with another path or another modification time, or `--fresh`, starts it again (`needs_copy`, [`tools/nonos_qemu/disk.py:53-62`](../../tools/nonos_qemu/disk.py#L53-L62 "needs_copy")). The software TPM state is kept as well, and a new TPM cannot open a volume an earlier TPM made, so the runner warns when that happens (`made`, [`tools/nonos_qemu/disk.py:53-59`](../../tools/nonos_qemu/disk.py#L53-L59 "needs_copy")).

`--model auto` takes the largest Qwen3 tier whose file, plus a fifth, plus 512 MiB for the runtime, fits in the memory less 1 GiB (`fits`, [`tools/nonos_qemu/disk.py:128-142`](../../tools/nonos_qemu/disk.py#L128-L142 "fits")). The runner fetches the pinned files of the tier once into `target/models/files`, checks them against their pins, and lays them only on a new data disk (`lay_models`, [`tools/nonos_qemu/disk.py:154-163`](../../tools/nonos_qemu/disk.py#L154-L163 "lay_models")). Fetching needs the network.

With `--headless --timeout N`, a boot passes when every `--expect` pattern appears on the serial console before the deadline. With no pattern, a boot still running at the deadline passes and one that stopped fails (`watch`, [`tools/nonos_qemu/watch.py:50`](../../tools/nonos_qemu/watch.py#L50 "watch")).

# Driver capsules and images

Every driver capsule in the tree, the Cargo feature that builds each one, and whether the `microkernel-full-gui` feature set, which the Standard, Server, Hardened and Air-Gapped images build, carries it. A capsule whose feature an image leaves out is not in that image at all, so no boot of it can start that driver ([`tools/nix/config.nix:6-8`](../../tools/nix/config.nix#L6-L8 "features")). Part of [Drivers](README.md); how a carried driver is started is in [Starting a driver](starting-a-driver.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    dir[capsule_driver directory]:::ring3 -->|Capsule.mk included| feat[driver feature]:::ring0
    dir -->|CAPSULE_NOT_IN_IMAGE| out[in no image]:::refused
    feat -->|listed in| full[microkernel-full-gui]:::ring0
    feat -->|not listed| own[own microkernel-driver profile]:::ring0
    full -->|standard, server| std[Standard image]:::trusted
    full -->|drops radioFeatures| hard[Hardened image]:::trusted
    full -->|drops networkFeatures too| air[Air-Gapped image]:::trusted
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The count

Counted in the tree on 2026-12-24 with the commands under [Check it yourself](#check-it-yourself):

| Count | Value | Where |
|---|---|---|
| `userland/capsule_driver_*` directories | 68 | the four class pages below list all 68 |
| `nonos-capsule-driver-*` Cargo features | 66 | from [`Cargo.toml:304`](../../Cargo.toml#L304 "nonos-capsule-driver-virtio-rng") to [`Cargo.toml:374`](../../Cargo.toml#L374 "nonos-capsule-driver-nvme") |
| driver `Capsule.mk` files the build includes | 65 | from [`mk/20-build.mk:786`](../../mk/20-build.mk#L786 "capsule_driver_virtio_rng") to [`mk/20-build.mk:852`](../../mk/20-build.mk#L852 "capsule_driver_ehci") |
| drivers `microkernel-full-gui` carries | 52 | [`Cargo.toml:1295`](../../Cargo.toml#L1295 "microkernel-full-gui") and the sets it builds on |

`capsule_driver_bootfb`, `capsule_driver_gpio` and `capsule_driver_rtsx` set `CAPSULE_NOT_IN_IMAGE`, and the build includes none of their `Capsule.mk` files ([`userland/capsule_driver_gpio/Capsule.mk:30`](../../userland/capsule_driver_gpio/Capsule.mk#L30 "CAPSULE_NOT_IN_IMAGE")). Of them only gpio has a feature, which no profile names. Every other directory has a feature and an included `Capsule.mk`.

## Driver capsules by device class

| Page | Rows | Not in `microkernel-full-gui` |
|---|---|---|
| [Network](driver-capsules-network.md) | 23: wired, USB Ethernet, Wi-Fi, Bluetooth | netvsc, ax88179, rtl8153 |
| [Storage](driver-capsules-storage.md) | 13: disk controllers, card readers, USB storage | rtsx, storvsc |
| [Display, input and audio](driver-capsules-display-input-audio.md) | 16 | intel_display, bootfb, spi_hid, usb_mic, apple_hid |
| [USB, buses and platform](driver-capsules-usb-and-platform.md) | 16: USB hosts and classes, I2C, SPI, SMBus, GPIO, entropy, hypervisor glue | ccid, fido, cdc_acm, uvc, spi, gpio |

Each row gives the capsule, its device class, the feature that builds it, whether `microkernel-full-gui` carries it, and its README.

## Which image carries which drivers

`microkernel-full-gui` builds on `microkernel-desktop-gui`, which takes `microkernel-desktop-base`, which takes `microkernel-desktop-offline` ([`Cargo.toml:1268-1269`](../../Cargo.toml#L1268-L1269 "microkernel-desktop-gui"), [`Cargo.toml:1247-1248`](../../Cargo.toml#L1247-L1248 "microkernel-desktop-base"), [`Cargo.toml:1192-1193`](../../Cargo.toml#L1192-L1193 "microkernel-desktop-offline")). The offline set carries eleven drivers: virtio-rng, virtio-blk, NVMe, AHCI, SDHCI, virtio-gpu, PS/2, xHCI, USB HID, USB mass storage and HD Audio ([`Cargo.toml:304-314`](../../Cargo.toml#L304-L314 "nonos-capsule-driver-virtio-rng"), [`Cargo.toml:361`](../../Cargo.toml#L361 "nonos-capsule-driver-hda")). The base set adds virtio-net ([`Cargo.toml:307`](../../Cargo.toml#L307 "nonos-capsule-driver-virtio-net")). `microkernel-full-gui` names 42 driver features, two of them, HD Audio and USB mass storage, already in the offline set, so it adds 40 ([`Cargo.toml:1278-1319`](../../Cargo.toml#L1278-L1319 "nonos-capsule-driver-igb")).

The `profiles` table picks the feature set per image ([`tools/nix/config.nix:109`](../../tools/nix/config.nix#L109 "profiles")):

| Image | Kernel features | Drivers taken out |
|---|---|---|
| Standard, Server | `microkernel-full-gui` | none ([`config.nix:114-116`](../../tools/nix/config.nix#L114-L116 "microkernel-full-gui")) |
| Hardened | `microkernel-full-gui` | `radioFeatures`: Bluetooth ([`config.nix:130-132`](../../tools/nix/config.nix#L130-L132 "radioFeatures")) |
| Air-Gapped | `microkernel-full-gui` | `radioFeatures` and the 22 drivers in `networkFeatures` ([`config.nix:138-140`](../../tools/nix/config.nix#L138-L140 "networkFeatures"), [`config.nix:50-61`](../../tools/nix/config.nix#L50-L61 "networkFeatures")) |
| QEMU | `microkernel-desktop-gui` | carries only the 12 drivers of the offline and base sets ([`config.nix:146`](../../tools/nix/config.nix#L146 "microkernel-desktop-gui")) |

A driver left out of `microkernel-full-gui` can still be built through its own `microkernel-driver-<name>` profile where one is defined, for example [`Cargo.toml:888`](../../Cargo.toml#L888 "microkernel-driver-ax88179"). [Profiles](../build/profiles.md) covers every image.

## Limits

- Carried is not working. A row marked "yes" says only that the feature is in `microkernel-full-gui`. Which chips each driver has run on, and how far, is in the [support matrix](../hardware/MATRIX.md); 0.9.4 is a pre-release ([gates](../release/0.9.4-gates.md)).
- An image is refused while any capsule it embeds has no trust set (certificate, manifest and trailer) in the tree ([`tools/nix/image.nix:179-183`](../../tools/nix/image.nix#L179-L183 "unsealed")). On 2026-12-14 every driver with a feature has one under `nonos-data/trust/capsules`; bootfb, gpio and rtsx do not.
- Several per-driver READMEs carry a status line older than `Cargo.toml`. The [network](driver-capsules-network.md#limits) and [display](driver-capsules-display-input-audio.md#limits) pages list the ones that disagree; the feature lists win.

## Check it yourself

```
ls -d userland/capsule_driver_* | wc -l
grep -c '^nonos-capsule-driver-[a-z0-9-]* *=' Cargo.toml
grep -c 'capsule_driver_.*Capsule.mk' mk/20-build.mk
grep -l CAPSULE_NOT_IN_IMAGE userland/capsule_driver_*/Capsule.mk
sed -n '/^microkernel-full-gui = \[/,/^\]/p' Cargo.toml | grep -c capsule-driver
ls nonos-data/trust/capsules | grep -c '^driver_.*manifest.bin'
python3 tools/matrix_check/matrix_check.py --profile standard
```

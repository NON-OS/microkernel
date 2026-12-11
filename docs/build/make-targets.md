# Make targets

Look up any `make` target here: what each top-level target runs, the options a QEMU boot takes, and the older `nonos-mk-*` targets in `mk/`.

## How the Makefile works

The top-level [Makefile](../../Makefile) is the short way to type the commands of the flake: each build, check, seal and boot target runs `nix`, and Nix is the one tool you install for them (`Makefile:3-4`). With no target, `make` runs `build` (`.DEFAULT_GOAL`, `Makefile:43`). Try the read-only ones first:

```
make help
make -n build
```

`make help` prints the summary at the top of the Makefile (`help`, `Makefile:84-85`). `make -n TARGET` prints the commands a target would run without running them; `make -n build` prints `nix build .#default`, `nix run .#receipt` and the closing `echo`.

## Build and check

| target | what it does |
|---|---|
| `build`, the default | `nix build .#default`, or `.#<profile>` when `PROFILE` is set, then `nix run .#receipt`, which prints the build receipt and compares it with the receipt committed for that profile (`build`, `Makefile:57-61`) |
| `check` | `nix run .#check-report`: builds every flake check for this host and prints what each proved (`check`, `Makefile:65-66`) |
| `profiles` | prints each [build profile](../overview/glossary-boot-root-record.md#build-profile), what it is for, its privacy posture and its [loader policy](../overview/glossary-linux-personality.md#loader-policy) (`profiles`, `Makefile:75-76`) |
| `shell` | `nix develop`, the pinned toolchain for work by hand (`shell`, `Makefile:78-79`) |
| `doctor` | checks that Nix is installed and can read the flake, with flakes turned on for that check alone, and whether QEMU has hardware virtualization (`doctor`, [`mk/top/boot.mk:44-56`](../../mk/top/boot.mk#L44-L56 "doctor")) |
| `clean` | removes `result`, every `result-*` link and the whole `target` directory (`clean`, `Makefile:81-82`) |
| `help` | prints the summary at the top of the Makefile (`help`, `Makefile:84-85`) |

`make clean` also removes what lives under `target`: sealed images, the development checkout and its throwaway keys, the QEMU data disk, the software [TPM](../overview/glossary-stark-proof.md#tpm) state and the Qwen files fetched into `target/models/files`.

The receipt step writes too. It replaces the committed receipt for that profile in your checkout, except when the build failed to reproduce, and it exits with an error when the same commit and inputs gave other bytes (`main`, `tools/nonos-receipt:243-263`), or when the kernel holds a [capsule](../overview/glossary-boot-root-record.md#capsule) its profile takes out or lacks an installer capsule the profile asks for (`enforcement`, `tools/nonos-receipt:103-126`). [reproducible-builds.md](reproducible-builds.md) explains the verdicts.

## Seal and boot

| target | what it does |
|---|---|
| `seal` | `nix run .#seal`, with `--profile` when `PROFILE` is set and `SEAL_ARGS` appended; the [seal](../overview/glossary-rollback-index.md#seal) needs signing keys (`SEAL_ARGS`, `Makefile:68-69`) |
| `boot` | `nix run .#qemu` with `--tpm`: the sealed image under QEMU with a software TPM (`BOOT_DISK`, `Makefile:72-73`) |
| `boot-install` | `boot` with a blank NVMe disk beside the image, to try the installer (`QEMU_ARGS`, [`mk/top/boot.mk:8-9`](../../mk/top/boot.mk#L8-L9 "boot-install")) |
| `boot-installed` | `boot` of the NVMe disk the installer wrote, alone (`QEMU_ARGS`, [`mk/top/boot.mk:11-12`](../../mk/top/boot.mk#L11-L12 "boot-installed")) |
| `dev-image` | runs `tools/nonos-dev-image` in the development shell: the [development image](../overview/glossary-claim-epoch.md#development-image) of `PROFILE`, sealed with throwaway keys; unset, the qemu twin with the City and the Tide engine added, and with `BARE=1` the qemu twin alone (`DEV_DESKTOP`, [`mk/top/dev.mk:9-14`](../../mk/top/dev.mk#L9-L14 "dev-image")) |
| `dev-boot` | boots the image `dev-image` wrote, with `--tpm` (`DEV_ATTR`, [`mk/top/dev.mk:16-17`](../../mk/top/dev.mk#L16-L17 "dev-boot")) |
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

## The targets in `mk/`

The files in [mk/top/](../../mk/top) hold the development, boot, disk and doctor targets above, read by the Makefile in or out of the flake shell (`Makefile:87`). The other files in [mk/](../../mk) hold the older make build: it calls `cargo` directly instead of the flake. The Makefile includes them only inside the shell of the flake; outside it, any `make nonos-mk-<name>` or `make ci-<name>` re-runs itself inside `nix develop` (`NONOS_IN_FLAKE`, `Makefile:94-99`).

These targets sign with a local development key. The first target that needs one generates an Ed25519 seed (`SIGNING_KEY`, `mk/10-qemu.mk:163-167`) and an ML-DSA-65 key (`KERNEL_MLDSA65_KEY`, [`mk/10-qemu.mk:173-176`](../../mk/10-qemu.mk#L173-L176 "KEYS_DIR")) in the key directory of the loader (`KEYS_DIR`, [`mk/00-config.mk:18`](../../mk/00-config.mk#L18 "KEYS_DIR")). An image built this way carries those local keys and is never a release. `nonos-mk-distclean` deletes the Ed25519 and ML-DSA-65 key files at those paths, whoever made them (`SIGNING_KEY`, [`mk/00-config.mk:85-88`](../../mk/00-config.mk#L85-L88 "SIGNING_KEY")).

| target | what it does |
|---|---|
| `nonos-mk-run` | builds the kernel and the ESP, then boots under QEMU with a software TPM and NAT networking; quit with Ctrl+A then X (`nonos_kernel_and_esp`, [`mk/40-run.mk:16-29`](../../mk/40-run.mk#L16-L29 "nonos_kernel_and_esp")) |
| `nonos-mk-run-net` | the same with port forwards to the guest SSH and HTTP ports (`QEMU_NET_MODE`, [`mk/40-run.mk:227-228`](../../mk/40-run.mk#L227-L228 "QEMU_NET_MODE")) |
| `nonos-mk-run-serial-log` | a headless boot that writes the serial console to `QEMU_SERIAL_LOG` (`QEMU_SERIAL_LOG`, [`mk/40-run.mk:317-327`](../../mk/40-run.mk#L317-L327 "QEMU_SERIAL_LOG")) |
| `nonos-mk-run-smp-serial-log` | the same with `QEMU_SMP` CPUs and a kernel built with `nonos-smp` (`QEMU_SMP`, [`mk/40-run.mk:359-369`](../../mk/40-run.mk#L359-L369 "QEMU_SMP")) |
| `nonos-mk-debug` | waits for GDB on port 1234 before the first instruction (`nonos_kernel_and_esp`, [`mk/40-run.mk:212-219`](../../mk/40-run.mk#L212-L219 "nonos_kernel_and_esp")) |
| `nonos-mk-run-iommu-serial-log` | boots under TCG with an emulated Intel [IOMMU](../overview/glossary-hardware-broker.md#iommu), so the DMA remapping code runs (`QEMU_IOMMU_OPTS`, [`mk/40-run.mk:609-621`](../../mk/40-run.mk#L609-L621 "QEMU_IOMMU_OPTS")) |
| `nonos-mk-boot-matrix` | boots every cell of the machine matrix `BOOT_MATRIX_REPEAT` times, 5 by default, each within `BOOT_MATRIX_TIMEOUT` seconds, 300 by default (`BOOT_MATRIX_REPEAT`, [`mk/40-run.mk:620-642`](../../mk/40-run.mk#L620-L642 "BOOT_MATRIX_REPEAT")) |
| `nonos-mk-desktop-gui-prod` then `nonos-mk-esp` | the contributor path to a desktop: a kernel with the capsules of the desktop built in, then its ESP. `nonos-mk-esp` alone packs whatever kernel is on disk, by default `microkernel-core`, which starts no capsules; it names the kernel it packs and warns when it is that one (`KERNEL_PROFILE_RECORD`, `mk/20-build.mk`) |
| `nonos-mk-iso` | a UEFI ISO from the ESP, with every timestamp pinned (`NONOS_ISO`, [`mk/30-image.mk:20-38`](../../mk/30-image.mk#L20-L38 "NONOS_ISO")) |
| `nonos-mk-usb-img`, `nonos-mk-usb-run` | a GPT disk image (`USB_IMG`, `mk/20-build.mk:1351-1354`), and a boot of it as a real disk rather than a FAT folder (`USB_IMG`, [`mk/30-image.mk:49-55`](../../mk/30-image.mk#L49-L55 "USB_IMG")) |
| `nonos-mk-static`, `nonos-mk-verify-fast` | the [capability](../overview/glossary-boot-root-record.md#capability) parity check `check_cap_parity`, the assumption register and the tree checks of `run-static-checks.sh`, with no kernel build (`mk/40-run.mk:345-356`); at this commit `run-static-checks.sh` fails on one file, as the `static-tree` check does ([CI](ci.md#state-of-the-checks-at-this-commit)) |
| `nonos-mk-verify`, `nonos-mk-test` | the static checks, the trust checks and a scan of `MICROKERNEL_BIN` for symbols the microkernel must not carry ([`mk/40-run.mk:477-513`](../../mk/40-run.mk#L477-L513 "MICROKERNEL_BIN")); `nonos-mk-test` adds three QEMU boot tests whose scripts under `tests/boot` this tree does not carry, so it cannot pass at this commit ([Host tools](host-tools-market.md#boot-tests-with-no-scripts)) |
| `nonos-mk-arm`, `nonos-mk-arm-run` | the aarch64 kernel, and a boot of it under `qemu-system-aarch64` (`ARM_QEMU_FLAGS`, [`mk/20-build.mk:1314-1317`](../../mk/20-build.mk#L1314-L1317 "ARM_QEMU_FLAGS")) |
| `ci-fast`, `ci-security`, `ci-release`, `ci-soak` | `ci-fast` runs the tests of `nonos-verify` with the pinned `TOOLCHAIN` and the claims check, `ci-security` adds two audit scripts, `ci-release` adds a byte for byte double build of the loader, and `ci-soak` runs the QEMU evidence scripts ([`mk/50-ci.mk:17-25`](../../mk/50-ci.mk#L17-L25 "TOOLCHAIN")) |
| `nonos-mk-clean`, `nonos-mk-clean-all` | removes the kernel build, or every build and the ESP (`TARGET_DIR`, [`mk/50-ci.mk:84-93`](../../mk/50-ci.mk#L84-L93 "TARGET_DIR")) |
| `nonos-mk-distclean` | removes everything `nonos-mk-clean-all` does, and the local signing keys (`SIGNING_KEY`, [`mk/50-ci.mk:96-104`](../../mk/50-ci.mk#L96-L104 "SIGNING_KEY")) |
| `nonos-mk-capsule-catalogue`, `nonos-mk-store-catalogue` | print the JSON the flake reads about the capsules and the store (`nonos_catalogue_print`, [`mk/60-nix.mk:55-82`](../../mk/60-nix.mk#L55-L82 "nonos_catalogue_print")) |

The QEMU of these targets has its own settings: 2 GiB of memory (`QEMU_MEM`, [`mk/10-qemu.mk:16`](../../mk/10-qemu.mk#L16 "QEMU_MEM")), KVM when `/dev/kvm` is readable and writable, the macOS hypervisor on macOS, TCG otherwise (`QEMU_ACCEL_AUTO`, [`mk/10-qemu.mk:24-36`](../../mk/10-qemu.mk#L24-L36 "QEMU_ACCEL_AUTO")), a 1920 by 1080 display (`QEMU_XRES`, [`mk/10-qemu.mk:81-82`](../../mk/10-qemu.mk#L81-L82 "QEMU_XRES")), and NAT networking captured to `target/qemu-net.pcap` (`QEMU_NET_CAPTURE`, [`mk/10-qemu.mk:44-48`](../../mk/10-qemu.mk#L44-L48 "QEMU_NET_CAPTURE")). `QEMU_NET_MODE=hostfwd` forwards host port 2222 to the guest port 22 and 8080 to its port 80 (`QEMU_HOST_SSH_PORT`, [`mk/10-qemu.mk:37-39`](../../mk/10-qemu.mk#L37-L39 "QEMU_HOST_SSH_PORT"), [`mk/10-qemu.mk:142-144`](../../mk/10-qemu.mk#L142-L144 "QEMU_HOST_SSH_PORT")).

Make runs as many jobs as the smaller of the core count and the memory in GiB divided by 4, and holds each cargo to 2 jobs, since a cargo started from a make recipe does not share make jobs and the same width for both would run that width squared; `NONOS_JOBS=1` runs one at a time (`NONOS_JOBS`, [`mk/00-config.mk:41-47`](../../mk/00-config.mk#L41-L47 "NONOS_JOBS")).

```
make nonos-mk-static
make nonos-mk-run-serial-log
```

Not tested in this release.

## See also

- [The Nix flake](nix-flake.md)
- [Profiles](profiles.md)
- [The seal](seal.md)
- [Host tools](host-tools.md)
- [First boot](../install/first-boot.md)
- [Install to disk](../install/install-to-disk.md)

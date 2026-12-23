# Make targets: the targets in mk/

The older `nonos-mk-*` targets that live in `mk/`; part of [Make targets](make-targets.md).

## The targets in `mk/`

The files in [mk/top/](../../mk/top) hold the development, boot, disk and doctor targets of [Make targets](make-targets.md) and [Seal and boot](make-targets-boot.md), read by the Makefile in or out of the flake shell ([`Makefile:155`](../../Makefile#L155 "include")). The other files in [mk/](../../mk) hold the older make build: it calls `cargo` directly instead of the flake. The Makefile includes them only inside the shell of the flake; outside it, any `make nonos-mk-<name>` or `make ci-<name>` re-runs itself inside `nix develop` (`NONOS_IN_FLAKE`, [`Makefile:164-169`](../../Makefile#L164-L169 "NONOS_IN_FLAKE")).

These targets sign with a local development key. The first target that needs one generates an Ed25519 seed (`SIGNING_KEY`, [`mk/10-qemu.mk:176-180`](../../mk/10-qemu.mk#L176-L180 "SIGNING_KEY")) and an ML-DSA-65 key (`KERNEL_MLDSA65_KEY`, [`mk/10-qemu.mk:178-181`](../../mk/10-qemu.mk#L178-L181 "KEYS_DIR")) in the key directory of the loader (`KEYS_DIR`, [`mk/00-config.mk:17`](../../mk/00-config.mk#L17 "KEYS_DIR")). An image built this way carries those local keys and is never a release. `nonos-mk-distclean` deletes the Ed25519 and ML-DSA-65 key files at those paths, whoever made them (`SIGNING_KEY`, [`mk/00-config.mk:103-106`](../../mk/00-config.mk#L103-L106 "SIGNING_KEY")).

| target | what it does |
|---|---|
| `nonos-mk-run` | builds the kernel and the ESP, then boots under QEMU with a software TPM and NAT networking; quit with Ctrl+A then X (`nonos_kernel_and_esp`, [`mk/40-boot-disk.mk:16-29`](../../mk/40-boot-disk.mk#L16-L29 "nonos_kernel_and_esp")) |
| `nonos-mk-run-net` | the same with port forwards to the guest SSH and HTTP ports (`QEMU_NET_MODE`, [`mk/40-boot-qemu.mk:26-27`](../../mk/40-boot-qemu.mk#L26-L27 "QEMU_NET_MODE")) |
| `nonos-mk-run-serial-log` | a headless boot that writes the serial console to `QEMU_SERIAL_LOG` (`QEMU_SERIAL_LOG`, [`mk/40-boot-qemu.mk:116-126`](../../mk/40-boot-qemu.mk#L116-L126 "QEMU_SERIAL_LOG")) |
| `nonos-mk-run-smp-serial-log` | the same with `QEMU_SMP` CPUs and a kernel built with `nonos-smp` (`QEMU_SMP`, [`mk/40-boot-qemu.mk:158-168`](../../mk/40-boot-qemu.mk#L158-L168 "QEMU_SMP")) |
| `nonos-mk-debug` | waits for GDB on port 1234 before the first instruction (`nonos_kernel_and_esp`, [`mk/40-boot-qemu.mk:11-18`](../../mk/40-boot-qemu.mk#L11-L18 "nonos_kernel_and_esp")) |
| `nonos-mk-run-iommu-serial-log` | boots under TCG with an emulated Intel [IOMMU](../overview/glossary-hardware-broker.md#iommu), so the DMA remapping code runs (`QEMU_IOMMU_OPTS`, [`mk/40-boot-verify.mk:162-174`](../../mk/40-boot-verify.mk#L162-L174 "QEMU_IOMMU_OPTS")) |
| `nonos-mk-boot-matrix` | boots every cell of the machine matrix `BOOT_MATRIX_REPEAT` times, 5 by default, each within `BOOT_MATRIX_TIMEOUT` seconds, 300 by default (`BOOT_MATRIX_REPEAT`, [`mk/40-boot-verify.mk:173-195`](../../mk/40-boot-verify.mk#L173-L195 "BOOT_MATRIX_REPEAT")) |
| `nonos-mk-desktop-gui-prod` then `nonos-mk-esp` | the contributor path to a desktop: a kernel with the desktop capsules built in, then its ESP. `nonos-mk-esp` alone packs whatever kernel is on disk, by default `microkernel-core`, which starts no capsules; it names the kernel it packs and warns when it is that one (`KERNEL_PROFILE_RECORD`, `mk/20-build.mk`) |
| `nonos-mk-iso` | a UEFI ISO from the ESP, with every timestamp pinned (`NONOS_ISO`, [`mk/30-image.mk:20-38`](../../mk/30-image.mk#L20-L38 "NONOS_ISO")) |
| `nonos-mk-usb-img`, `nonos-mk-usb-run` | a GPT disk image (`USB_IMG`, [`mk/21-usb-image.mk:14-21`](../../mk/21-usb-image.mk#L14-L21 "USB_IMG")), and a boot of it as a real disk rather than a FAT folder (`USB_IMG`, [`mk/30-image.mk:49-55`](../../mk/30-image.mk#L49-L55 "USB_IMG")) |
| `nonos-mk-static`, `nonos-mk-verify-fast` | the [capability](../overview/glossary-boot-root-record.md#capability) parity check `check_cap_parity`, the assumption register and the tree checks of `run-static-checks.sh`, with no kernel build ([`mk/40-boot-verify.mk:14-25`](../../mk/40-boot-verify.mk#L14-L25 "nonos-mk-static")); on 6 October 2026 `run-static-checks.sh` failed on one file, as the `static-tree` check did ([CI](ci-state.md#state-of-the-checks-on-6-october-2026)) |
| `nonos-mk-verify`, `nonos-mk-test` | the static checks, the trust checks and a scan of `MICROKERNEL_BIN` for symbols the microkernel must not carry ([`mk/40-boot-verify.mk:30-66`](../../mk/40-boot-verify.mk#L30-L66 "MICROKERNEL_BIN")); `nonos-mk-test` adds three QEMU boot tests whose scripts under `tests/boot` this tree does not carry, so it cannot pass on 2026-12-20 ([Host tools](host-tools-market-checks.md#boot-tests-with-no-scripts)) |
| `nonos-mk-arm`, `nonos-mk-arm-run` | the aarch64 kernel, and a boot of it under `qemu-system-aarch64` (`ARM_QEMU_FLAGS`, [`mk/20-build.mk:1370-1373`](../../mk/20-build.mk#L1370-L1373 "ARM_QEMU_FLAGS")) |
| `ci-fast`, `ci-security`, `ci-release`, `ci-soak` | `ci-fast` runs the tests of `nonos-verify` with the pinned `TOOLCHAIN` and the claims check, `ci-security` adds two audit scripts, `ci-release` adds a byte for byte double build of the loader, and `ci-soak` runs the QEMU evidence scripts ([`mk/50-ci.mk:17-25`](../../mk/50-ci.mk#L17-L25 "TOOLCHAIN")) |
| `nonos-mk-clean`, `nonos-mk-clean-all` | removes the kernel build, or every build and the ESP (`TARGET_DIR`, [`mk/50-ci.mk:84-93`](../../mk/50-ci.mk#L84-L93 "TARGET_DIR")) |
| `nonos-mk-distclean` | removes everything `nonos-mk-clean-all` does, and the local signing keys (`SIGNING_KEY`, [`mk/50-ci.mk:96-104`](../../mk/50-ci.mk#L96-L104 "SIGNING_KEY")) |
| `nonos-mk-capsule-catalogue`, `nonos-mk-store-catalogue` | print the JSON the flake reads about the capsules and the store (`nonos_catalogue_print`, [`mk/60-nix.mk:55-82`](../../mk/60-nix.mk#L55-L82 "nonos_catalogue_print")) |

The QEMU of these targets has its own settings: 2 GiB of memory (`QEMU_MEM`, [`mk/10-qemu.mk:16`](../../mk/10-qemu.mk#L16 "QEMU_MEM")), KVM when `/dev/kvm` is readable and writable, the macOS hypervisor on macOS, TCG otherwise (`QEMU_ACCEL_AUTO`, [`mk/10-qemu.mk:24-36`](../../mk/10-qemu.mk#L24-L36 "QEMU_ACCEL_AUTO")), a 1920 by 1080 display (`QEMU_XRES`, [`mk/10-qemu.mk:81-82`](../../mk/10-qemu.mk#L81-L82 "QEMU_XRES")), and NAT networking captured to `target/qemu-net.pcap` (`QEMU_NET_CAPTURE`, [`mk/10-qemu.mk:44-48`](../../mk/10-qemu.mk#L44-L48 "QEMU_NET_CAPTURE")). `QEMU_NET_MODE=hostfwd` forwards host port 2222 to the guest port 22 and 8080 to its port 80 (`QEMU_HOST_SSH_PORT`, [`mk/10-qemu.mk:37-39`](../../mk/10-qemu.mk#L37-L39 "QEMU_HOST_SSH_PORT"), [`mk/10-qemu.mk:147-149`](../../mk/10-qemu.mk#L147-L149 "QEMU_HOST_SSH_PORT")).

Make runs as many jobs as the smaller of the core count and the memory in GiB divided by 4, and holds each cargo to 2 jobs, since a cargo started from a make recipe does not share make jobs and the same width for both would run that width squared; `NONOS_JOBS=1` runs one at a time (`NONOS_JOBS`, [`mk/00-config.mk:59-65`](../../mk/00-config.mk#L59-L65 "NONOS_JOBS")).

```
make nonos-mk-static
make nonos-mk-run-serial-log
```

Not tested in this release.

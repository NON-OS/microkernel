# Apple silicon

NØNOS on Apple silicon Macs, with the MacBook Air M5 as the reference machine. The port leaves macOS as it was: the first stage, `nonos-apple-stage1`, is installed for one volume group of its own, so the macOS volume group and its Full Security policy are never named ([`nonos-apple-stage1/README.md:14`](../../nonos-apple-stage1/README.md#L14 "bputil"), [macos-intact.md](macos-intact.md)). iBoot enters that stage, which measures itself, carries the evidence that the measurement is enrolled, and enters a kernel only after both signatures, the self-attestation proof and the rollback floor hold ([`stage/admit.rs:42`](../../nonos-apple-stage1/src/stage/admit.rs#L42 "signed")). No run from the M5 itself is filed in the tree yet ([`hardware-and-drivers.md:81`](../release/0.9.4-what-is-new/hardware-and-drivers.md#status-and-limits "filed")): everything below is held under QEMU or by host tests. The program of work, row by row, is [the roadmap](../roadmap/apple.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    iboot[iBoot]:::trusted -->|EL2, MMU off, 0x800 in| stage[nonos-apple-stage1]:::ring0
    stage -->|SHA-256, slots as zero| measure[self-measurement]:::trusted
    measure -->|enrolled under| evid[trailer and boot-root record]:::trusted
    stage -->|copy of the carried kernel| check[signatures, proof, floor]:::ring0
    check -->|0x51 to 0x5D| stop[stage stops]:::refused
    check -->|admitted| tree[kernel device tree]:::ring0
    tree -->|x0 tree, x1 handoff, 0x58| kernel[aarch64 kernel]:::ring0
    evid -->|handoff modules| gate[check of the stage]:::ring0
    kernel -->|before userspace| gate
    gate -->|evidence does not hold| nouser[no userspace]:::refused
    kernel -->|interrupts| aic[AIC3]:::ring0
    kernel -->|device DMA| dart[DART t8110]:::ring0
    kernel -->|ASC mailbox| rtkit[RTKit]:::ring0
    rtkit -->|endpoint 0x20| smc[SMC]:::ring0
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The boot path

- **iBoot to the stage.** iBoot loads `boot.bin` from the NONOS volume and enters it at EL2 with the MMU off, 0x800 in; the EL2 vector table fills the first 2 KiB and doubles as the reset path of every other core ([`nonos-apple-stage1/README.md:8`](../../nonos-apple-stage1/README.md#L8 "vector")). The stage reads the boot arguments and the Apple device tree (ADT), starts and parks every core, and turns an EL2 identity map on ([`stage/run.rs:37`](../../nonos-apple-stage1/src/stage/run.rs#L37 "run")).
- **Self-measurement.** Once caching is on, the stage hashes its own image from its first byte to `__load_end`, every relocated slot read as zero ([`stage/measure.rs:74`](../../nonos-apple-stage1/src/stage/measure.rs#L74 "measure")), with the function the kernel side shares ([`apple_stage.rs:43`](../../nonos-boot-measure/src/apple_stage.rs#L43 "apple_stage1")). `nonos-mk-apple-stage-evidence` enrols the stage under that measurement and takes the boot-root record for its root from a signed release record or the device policy key ([`mk/20-build.mk:1959`](../../mk/20-build.mk#L1959 "nonos-mk-apple-stage-evidence")).
- **Kernel check.** The stage copies the carried kernel into its arena and checks only the copy: the image, both signers, both signatures, the floor, the proof ([`stage/admit.rs:65`](../../nonos-apple-stage1/src/stage/admit.rs#L65 "admit")). Each refusal has its own status, from `NoKernel` 0x50 to `NoWindowRoom` 0x5D, 0x58 being no refusal but the kernel entered ([`stage/stop.rs:35`](../../nonos-apple-stage1/src/stage/stop.rs#L35 "NoKernel")). Rollback without a TPM is [rollback.md](rollback.md).
- **Kernel device tree and handoff.** The stage writes the flattened tree the kernel reads, with the AIC, cores, DARTs, MTP, SMC and watchdog in it ([`kernel_tree_smc.rs:57`](../../nonos-apple-stage1/src/kernel_tree_smc.rs#L57 "write")), and hands the trailer, the record and its measurement over as handoff modules ([`stage/hand_over.rs:69`](../../nonos-apple-stage1/src/stage/hand_over.rs#L69 "blocks")). The kernel holds the measurement to the signed root before it starts userspace ([`loader_check/run.rs:52`](../../src/security/boot/loader_check/run.rs#L52 "self_reported_measurement")).
- **Drivers.** The kernel drives the AIC3 ([`aic.rs:38`](../../src/arch/aarch64/apple/aic.rs#L38 "Aic")), the DART t8110 ([`unit.rs:31`](../../src/arch/aarch64/iommu/dart/unit.rs#L31 "Dart")), the ASC mailbox ([`asc_mailbox.rs:77`](../../src/arch/aarch64/apple/asc_mailbox.rs#L77 "Mailbox")) with the RTKit boot handshake ([`rtkit_boot.rs:36`](../../src/arch/aarch64/apple/rtkit_boot.rs#L36 "Phase")), and the SMC ([`smc.rs:36`](../../src/arch/aarch64/apple/smc.rs#L36 "Smc")).

## What runs under QEMU today

QEMU has no Apple machine, so each check plays iBoot: an ADT and boot arguments in RAM from 1 TiB, the raw stage entered at EL2 0x800 in ([`check_apple_stage1.py:83`](../../scripts/check_apple_stage1.py#L83 "RAM")).

| Command | What it holds | CI |
|---|---|---|
| `make nonos-mk-apple-stage1` | builds `target/apple-stage1/boot.bin` from keys a person names; it never makes a key ([`mk/20-build.mk:1889`](../../mk/20-build.mk#L1889 "nonos-mk-apple-stage1")) | through the next row |
| `make nonos-mk-apple-stage1-check` | three load addresses, E2H clear and set, a stop at 0x50 with no kernel, a test kernel admitted and entered (0x58), ten mutants each refused ([`mk/20-build.mk:1997`](../../mk/20-build.mk#L1997 "nonos-mk-apple-stage1-check")) | `apple-stage1` job ([`ci-boot-aarch64.yml:233`](../../.github/workflows/ci-boot-aarch64.yml#L233 "nonos-mk-apple-stage1-check")) |
| `make nonos-mk-apple-kernel-check` | the real kernel carried by the stage: the tree taken, the AIC3 found, TTBR1, the AIC3 up with 896 interrupts, its console on the panel ([`check_apple_kernel.py:48`](../../scripts/check_apple_kernel.py#L48 "SAYS")) | none |
| `make nonos-mk-apple-bench BENCH_ACCEL=tcg` | the kernel past its first Apple IPI, on emulated cores with the Apple registers patched out: its check of the stage, init past its spawns, the core still in the kernel ([bench.md](bench.md)) | its suites only |
| `make nonos-mk-apple-boot-object` | appends a checked kernel and the stage evidence to the stage, from public material only ([`mk/20-build.mk:1925`](../../mk/20-build.mk#L1925 "nonos-mk-apple-boot-object")) | none |
| `apple-aic`, `high-ram`, `tera-ram` cells | the kernel finds an AIC3 by its generic name, and runs with RAM from 4 GiB and from 1 TiB ([aarch64](../architectures/aarch64-ci.md#what-ci-checks)) | `ci-boot-aarch64.yml` |

Under `nonos-mk-apple-kernel-check` the kernel stops at its first Apple IPI register, which QEMU lacks ([`check_apple_kernel.py:24`](../../scripts/check_apple_kernel.py#L24 "IPI")), so its check of the stage is not reached there and the record carried is a fixed line of text, not a signed record ([`mk/20-build.mk:2114`](../../mk/20-build.mk#L2114 "never reaches under QEMU")).

## Device runs

The M5 rows of 0.9.4, with the status words of [m5.md](../release/0.9.4/m5.md) ([`m5.md:9`](../release/0.9.4/m5.md#094-rows-nønos-native-on-the-apple-m5 "A-1")):

| Rows | Status |
|---|---|
| A-4 the coprocessors through RTKit and the ASC mailbox; A-5 DMA only through the DARTs; A-14 the Mac installer, its partition build reviewed (done) and run | built |
| A-1 stage 1 on the panel, photographed; A-2 the kernel on every core; A-3 the City on the panel; A-6 the internal SSD; A-7 the keyboard and trackpad; A-8 power, sleep and wake | open |
| A-9 USB-C; A-9a USB-C DMA confined by DARTs with several windows; A-10 Wi-Fi; A-11 SME2 kernels for the engine; A-12 the City at 60 frames per second; A-13 Tide against MLX and llama.cpp | open |
| A-15 the release image signed by the release signer; A-16 macOS left intact, shown by bputil | open |

[m5-runs.md](m5-runs.md) lists the runs only the M5 can make, in order, with the output that passes and what is filed: 1 and 3 the `bputil -d` policy before and after (A-16), 2 the stage on the panel (A1), 4 the SMC probe (A-PWR), 5 and 6 decode and `tide-sme-check` (A-11), 7 proving ([`m5-runs.md:19`](m5-runs.md#2-the-first-stage-on-the-panel-a1 "panel")). None of the seven has a filed result. What the tree holds from the M5 was read under macOS: the ADT, IOService, sysctl and firmware-name dumps in `docs/hardware/apple-m5-j813-*` ([`m5-map.md:7`](m5-map.md#macbook-air-m5-device-map "ioreg")).

## Pages

| Page | What it covers |
|---|---|
| [install.md](install.md) | The route from macOS to the first stage on the panel and back: which build, what to have ready, the steps, going back |
| [install-a1-dev.md](install-a1-dev.md) | The development build for the A1 run, with keys made for that run, step by step, and removing it |
| [install-partition.md](install-partition.md) | The partition build: boot, store, plan and data areas as GPT partitions beside macOS, and removing them |
| [installer/README.md](installer/README.md) | `nonos-install-mac`, the installer run from macOS: the index of its four pages |
| [installer/overview.md](installer/overview.md) | What the installer is and where it sits |
| [installer/design.md](installer/design.md) | How each installer command decides what to act on, tested on recorded M5 `diskutil` output |
| [installer/interfaces.md](installer/interfaces.md) | What the installer takes, runs, writes and reads |
| [installer/operations.md](installer/operations.md) | Building and testing the installer, and which behaviours the M5 has confirmed and which not yet |
| [release-signing.md](release-signing.md) | Building and signing a release `boot.bin` and installer, and which keys each step reads |
| [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md) | Row A1: what the stage must show on the panel before it stops at 0x50, and how the run is filed |
| [m5-runs.md](m5-runs.md) | The seven runs only the M5 can make, in order, and what each files |
| [bench.md](bench.md) | The bench: the stage and the kernel on Apple cores under macOS, which is not a run on the bare M5 |
| [macos-intact.md](macos-intact.md) | Row A-16: the `bputil -d` fields that must read the same before and after the install |
| [rollback.md](rollback.md) | Rollback protection without a TPM: the compiled floor of the stage and the recorded floor of the boot area |
| [support.md](support.md) | Each part of the M5, what the tree holds for it, and what it still needs |
| [m5-map.md](m5-map.md) | The ADT of the M5, 288 nodes, mapped node by node to the roadmap rows |
| [coprocessors.md](coprocessors.md) | The ASC mailbox, RTKit messages and the boot handshake |
| [dart.md](dart.md) | The DART t8110: geometry, page tables, the unit, and how an unmapped page comes back |
| [sart.md](sart.md) | The SART of the internal SSD: what is known, what one read could show, and why its DMA stays off |
| [power-domains.md](power-domains.md) | The power domains behind a device: read from the Apple tree and printed, none switched |
| [pcie.md](pcie.md) | The PCIe host in front of the wireless chip: the facts known, readable and missing |
| [n1.md](n1.md) | The N1 Wi-Fi and Bluetooth chip: what is known, what macOS can say, and what is missing |
| [firmware.md](firmware.md) | Firmware read from the macOS of the user at install, its manifest, and the check at boot |
| [input.md](input.md) | The keyboard and trackpad: MTP and the DockChannel that carries HID |
| [usb-ports.md](usb-ports.md) | The USB-C ports: windows, the order macOS starts them in, and the port controllers |
| [usb-sources.md](usb-sources.md) | What public sources say of the same ports on M1 to M4, chip by chip, and where the M5 differs |
| [sme.md](sme.md) | SME for tasks: per-task state, lazy opening, switches, TPIDR2_EL0, signals, exec and power-down |
| [m5-decode.md](m5-decode.md) | Tide prompt and decode rates on the M5 under macOS, SME class included, beside llama.cpp CPU and Metal builds |

## Limits

- No NØNOS boot of the M5 is filed. Every row above but A-4, A-5 and A-14 is open, and those three are built, not gated ([`m5.md:12`](../release/0.9.4/m5.md#094-rows-nønos-native-on-the-apple-m5 "A-4")).
- QEMU models no caches, so the cleaning around the MMU and before the kernel entry is not proven by these checks ([`nonos-apple-stage1/docs/checks.md:52`](../../nonos-apple-stage1/docs/checks.md#L52 "QEMU models no caches")).
- No floor rises with each boot: the stage refuses a kernel below its compiled floor only ([`nonos-apple-stage1/docs/checks.md:8`](../../nonos-apple-stage1/docs/checks.md#L8 "APPLE_ROLLBACK_FLOOR")).
- Storage (ANS), USB-C, Wi-Fi, Bluetooth and the display coprocessor have no driver ([support.md](support.md)).

## Check it yourself

```
cargo test --manifest-path userland/apple_proofs/Cargo.toml
cargo test --manifest-path userland/apple_stage1_proofs/Cargo.toml
make nonos-mk-apple-stage1-check
make nonos-mk-apple-kernel-check
```

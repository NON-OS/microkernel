# Hardware broker, drivers and the Apple M5

The hardware broker in the kernel hands each driver capsule its MMIO, interrupts and DMA, and refuses what a driver must not reach. 0.9.4 tightens DMA (16 KiB grant units, fenced lends, a no-IOMMU posture limited to one disk and one display), keeps platform and TPM registers from every capsule, adds read-only data drives, and brings a first stage and kernel drivers for the MacBook Air M5. None of the Apple code has run on an Apple machine yet. The kernel side is in [kernel-and-boot.md](kernel-and-boot.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    iboot["iBoot"]:::trusted
    stage["Apple first stage"]:::ring0
    kernel["kernel"]:::ring0
    aic["AIC3"]:::ring0
    dart["DART t8110"]:::ring0
    rtkit["ASC mailbox, RTKit"]:::ring0
    mtp["MTP over DockChannel"]:::ring0
    hidcap["HID capsule"]:::ring3
    broker["hardware broker"]:::ring0
    drv["driver capsule"]:::ring3
    refused["DMA, MMIO refused"]:::refused
    iboot -->|"raw image, boot arguments"| stage
    stage -->|"checked kernel, device tree"| kernel
    aic -->|"lines, FIQs, fast IPIs"| kernel
    rtkit -->|"coprocessor messages"| mtp
    dart -->|"16 KiB mappings"| rtkit
    mtp -->|"HID bytes, bounded relay"| hidcap
    drv -->|"MMIO, IRQ, DMA request"| broker
    broker -->|"grant in whole units"| drv
    broker -->|"TPM window, unconfined master"| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Hardware broker

- **No-IOMMU posture.** With no remapping unit, a boot stops on a refusal card unless the person chose the red "No DMA protection" menu entry, and a Hardened, Air-Gapped or AgentProof boot never takes the posture; even then only the first mass-storage and the first display controller may run unconfined, and every other bus master is refused (NKA-2026-030). [`src/memory/iommu/no_iommu_rule.rs:54`](../../../src/memory/iommu/no_iommu_rule.rs#L54 "enters"), [`src/hardware/broker/confine/unconfined_rule.rs:48`](../../../src/hardware/broker/confine/unconfined_rule.rs#L48 "admits")
- **DMA grant units.** A grant is placed in whole leaves of the remapping unit, 16 KiB on an Apple DART: its length is rounded up and its frames and IOVA start on a leaf boundary, so no leaf holds frames of two grants. [`src/hardware/broker/dma/unit_rule.rs:31`](../../../src/hardware/broker/dma/unit_rule.rs#L31 "grant_unit")
- **Block lends.** A surface lent to a block driver for a direct read is capped at 1,024 pages and parked until the next answer of that driver fences it. [`src/hardware/broker/dma/import/lend_rule.rs:34`](../../../src/hardware/broker/dma/import/lend_rule.rs#L34 "LEND_PAGES_MAX"), [`src/hardware/broker/dma/import/fence.rs:54`](../../../src/hardware/broker/dma/import/fence.rs#L54 "answered")
- **Forbidden windows.** No capsule maps the TPM window or a CRB control area, nor a BAR that names the interrupt window, HPET or ECAM. [`src/hardware/broker/mmio/forbidden_tpm.rs:27`](../../../src/hardware/broker/mmio/forbidden_tpm.rs#L27 "push"), [`src/hardware/broker/mmio/forbidden_platform_rule.rs:42`](../../../src/hardware/broker/mmio/forbidden_platform_rule.rs#L42 "TPM_WINDOW")
- **Lab card pins.** A lab build holds a second network card to net.raw at a pinned location. [`src/hardware/broker/scope_pin.rs:32`](../../../src/hardware/broker/scope_pin.rs#L32 "pinned")

### Storage and boot census

- **Data drives.** The kernel keeps one read-only drive per role (packages, models) once its signed header verifies, looked for first by serial `NONOS-PACKAGES` or `NONOS-MODELS`; it has no write path. [`src/hardware/block_device/data_drive/mod.rs:75`](../../../src/hardware/block_device/data_drive/mod.rs#L75 "read_drive"), [`src/hardware/block_device/data_drive/serial_rule.rs:29`](../../../src/hardware/block_device/data_drive/serial_rule.rs#L29 "PACKAGES_SERIAL")
- **virtio-blk per function.** One driver instance per virtio-blk PCI function, up to 4, each with its own name and ports. [`src/hardware/virtio_blk_capsule/instances.rs:41`](../../../src/hardware/virtio_blk_capsule/instances.rs#L41 "MAX")
- **Boot census tally.** Each driver row counts as up, absent, missing or held; green means none missing. [`src/hardware/boot_census/rule_tally.rs:23`](../../../src/hardware/boot_census/rule_tally.rs#L23 "Tally")
- **Hardware report.** `hwreport` writes the report of the machine to the home folder; with `--send` it leaves only after the console code. No image profile carries it on 2026-12-20 ([the tool](../../hardware/hwreport-tool.md#built-so-far)). [`userland/capsule_hwreport/src/main.rs:68`](../../../userland/capsule_hwreport/src/main.rs#L68 "run")

### New drivers

No `userland/capsule_driver_*` directory was added since 0.9.3.5; the 67 existing driver capsules were reworked (raw calls moved to slices, unsafe reasons stated). The new drivers are in the kernel for Apple silicon, or are new capsules and libraries:

| Driver | Device class | What it drives |
|---|---|---|
| Apple AIC ([`aic.rs:39`](../../../src/arch/aarch64/apple/aic.rs#L39 "Aic")) | interrupt controller | AIC3 lines, the FIQ sources of each core, fast IPIs |
| DART t8110 ([`unit.rs:37`](../../../src/arch/aarch64/iommu/dart/unit.rs#L37 "Dart")) | IOMMU | reset, attach, flush, faults, 16 KiB tables behind the IOMMU contract |
| ASC mailbox and RTKit ([`rtkit_boot.rs:36`](../../../src/arch/aarch64/apple/rtkit_boot.rs#L36 "Phase")) | coprocessor | the boot handshake and the memory a coprocessor asks for, through its DART |
| SMC ([`smc.rs:32`](../../../src/arch/aarch64/apple/smc.rs#L32 "Smc")) | system controller | keys over RTKit endpoint 0x20, power off and restart |
| Watchdog ([`wdt.rs:42`](../../../src/arch/aarch64/apple/wdt.rs#L42 "Wdt")) | watchdog | arm, feed, disarm, restart |
| DockChannel and MTP ([`driver.rs:57`](../../../src/arch/aarch64/apple/mtp/driver.rs#L57 "start")) | keyboard and trackpad | HID over MTP in its own DART domain; bytes relayed to the HID capsule |
| net.raw ([`main.rs:45`](../../../userland/capsule_net_raw/src/main.rs#L45 "_start")) | lab network | raw IPv4 inject and capture on the lab card, lab build only |
| hid_decode ([`lib.rs:28`](../../../userland/hid_decode/src/lib.rs#L28 "boot_report")) | HID library | descriptors, reports and key changes, for any transport |
| nonos_amdgpu ([`lib.rs:23`](../../../userland/nonos_amdgpu/src/lib.rs#L23 "firmware")) | GPU library | AMD RDNA2 and RDNA3 decisions that need no card (G1); touches no register |

### Apple M5

- **First stage.** iBoot enters `nonos-apple-stage1` at EL2; it reads the ADT, starts and parks every core, checks the carried kernel (two signatures, self-attestation, rollback floor) and writes the kernel device tree and handoff. [`nonos-apple-stage1/src/main.rs:121`](../../../nonos-apple-stage1/src/main.rs#L121 "CORES"), [`nonos-apple-stage1/src/kernel_check.rs:44`](../../../nonos-apple-stage1/src/kernel_check.rs#L44 "Anchors")
- **Boot object and installer.** `nonos-apple-boot-object` appends a checked kernel to the stage; `nonos-install-mac` partitions beside macOS and stages it ([docs/apple/install.md](../../apple/install.md)). [`tools/nonos-apple-boot-object/src/main.rs:84`](../../../tools/nonos-apple-boot-object/src/main.rs#L84 "main"), [`tools/nonos-install-mac/src/main.rs:89`](../../../tools/nonos-install-mac/src/main.rs#L89 "main")
- **Firmware.** Firmware read from the macOS install is checked against its manifest before it reaches a device. [`src/arch/aarch64/apple/firmware_manifest.rs:39`](../../../src/arch/aarch64/apple/firmware_manifest.rs#L39 "Manifest")
- **Documents.** [docs/apple/support.md](../../apple/support.md) lists each part and what it still needs; [m5-map.md](../../apple/m5-map.md) records the device tree; `docs/hardware/apple-m5-j813-*` hold the ADT, IOService and sysctl dumps.

## Changed

- The 67 driver capsules call the kernel through slices and references, and every unsafe block states its invariant.
- virtio-gpu publishes a scanout only after its first flush succeeds.

## Status and limits

**No run from the MacBook Air M5 itself is filed in the tree yet.** The stage and kernel are held under QEMU at three load addresses, and the drivers by host tests and fuzzing in `apple_proofs` and `apple_stage1_proofs`. Storage (ANS), USB-C, Wi-Fi, Bluetooth and the display coprocessor have no driver.

| Row | Status |
|---|---|
| A0-A8 the MacBook Air M5, native (gates) | open |
| A-1 stage 1 on the panel, A-2 kernel on every core, A-3 the City on the panel | open |
| A-4 coprocessors through RTKit and the ASC mailbox | built |
| A-5 DMA only through the DARTs | built |
| A-6 ANS, A-7 keyboard and trackpad, A-8 power, sleep and wake | open |
| A-9, A-9a USB-C and confined USB-C DMA; A-10 Wi-Fi; A-11 SME2 kernels; A-12 60 fps | open |
| A-14 the Mac installer | built |
| A-13, A-15, A-16 | open |
| A-SART ANS DMA only through its SART | open |
| O-D1 to O-D15 drivers at rated speed, through the IOMMU | open |
| O-K9 fuzz targets for every receive path | open |
| H1 to H3 the HP laptop; G1-G9 GPUs; CMP-DRV | open |

Real hardware for this release rests on one report from a 0.9.3 image ([MATRIX.md](../../hardware/MATRIX.md)); no report on a 0.9.4 image is recorded.

## Check it yourself

```
cargo test --manifest-path userland/apple_proofs/Cargo.toml
cargo test --manifest-path userland/apple_stage1_proofs/Cargo.toml
cargo test --manifest-path userland/net_raw_proofs/Cargo.toml
cargo test --manifest-path userland/usb_proofs/Cargo.toml
cargo test --manifest-path userland/input_proofs/Cargo.toml
cargo test --manifest-path userland/kernel_proofs/Cargo.toml
make nonos-mk-apple-stage1-check
make nonos-mk-apple-kernel-check
```

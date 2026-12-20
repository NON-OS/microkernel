# Hardware

What hardware NONOS runs on, how the tree decides how far each device is supported, and what evidence each claim rests on. The release target is x86_64 with UEFI firmware ([0.9.3 supported hardware](../release/0.9.3-supported-hardware.md)); a kernel for another architecture builds only with `nonos-arch-preview` ([`src/lib.rs:30`](../../src/lib.rs#L30 "compile_error")). No claim on these pages is rounded up: a part is said to work on a real machine only where a hardware report says so, and every 0.9.4 hardware row is still open or built, not passed.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    dev[machine devices] -->|PCI and ACPI records| inv[inventory: family and support state]:::ring0
    inv -->|family absent| skip[not spawned]:::refused
    inv -->|family present| spawn[spawn plan]:::ring0
    spawn -->|signed capsule| drv[driver capsule]:::ring3
    drv -->|up, absent, missing, held| census[boot census]:::ring0
    census -->|read on a real machine| t3[tier 3: hwreport receipt]:::trusted
    t1[tier 1: emulated matrix]:::ring3 -->|QEMU records| matrix[support matrix]
    t2[tier 2: firmware replay]:::ring3 -->|ACPI decode results| matrix
    t3 -->|TPM-quoted receipt, not yet sent| matrix
    check[matrix_check]:::ring3 -->|holds rows to the Standard image| matrix
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How support is decided

- The kernel sorts every device the broker records into a `HardwareFamily` and rates each family from `Unsupported` through `EnumerateOnly`, `ControllerStatus` and `DataPath` to `ProductionCandidate` ([`src/hardware/inventory/state.rs:22`](../../src/hardware/inventory/state.rs#L22 "SupportState"), [`src/hardware/inventory/support.rs:24`](../../src/hardware/inventory/support.rs#L24 "support_state")). AMD and NVIDIA displays are `EnumerateOnly` ([`src/hardware/inventory/support.rs:46`](../../src/hardware/inventory/support.rs#L46 "DisplayNativeAmd")). [Drivers](../drivers/README.md#the-hardware-inventory) has the details.
- The spawn plan starts a gated driver only when the boot scan found its family ([`src/userspace/init/spawn_plan/device_present.rs:50`](../../src/userspace/init/spawn_plan/device_present.rs#L50 "present")), and the boot census counts each driver row as up, absent, missing or held ([`src/hardware/boot_census/rule_tally.rs:23`](../../src/hardware/boot_census/rule_tally.rs#L23 "Tally")).
- The [support matrix](MATRIX.md) gives each chip one of four states, Works, Partial, Refused or Not supported, for the Standard image. `matrix_check` fails a row that names a driver the Standard image does not carry, or says it is absent when the image carries it ([`tools/matrix_check/matrix_check.py:24`](../../tools/matrix_check/matrix_check.py#L24 "profile")).
- The [coverage map](coverage.md) is written from `coverage-parts.tsv`, with the id counts and image membership read from the tree, never typed in ([`tools/hardware/coverage.py:35`](../../tools/hardware/coverage.py#L35 "image_features")).

## How support is proved

The evidence comes in three tiers, defined in the [hardware roadmap](../roadmap/hardware.md#hardware-evidence); speeds count only from tier 3.

| Tier | What it is | Tool | Result recorded in the tree |
|---|---|---|---|
| 1 | each row boots the selftest image under QEMU with one thing changed, judged by named failure codes ([`tools/hwmatrix/judge.py:28`](../../tools/hwmatrix/judge.py#L28 "FIRMWARE_REFUSED")) | `python3 -m hwmatrix` ([`tools/hwmatrix/__main__.py:40`](../../tools/hwmatrix/__main__.py#L40 "RESULTS")) | 2 fail, 2 needs-kvm, 21 pass, 1 runner-limit ([emulated matrix](emulated-matrix.md)) |
| 2 | the ACPI tables of real machines replayed into the decoders on a host | `python3 -m acpi_corpus` ([`tools/acpi_corpus/__main__.py:20`](../../tools/acpi_corpus/__main__.py#L20 "acpi_corpus")) | 662 machines, 11,923 tables, 1 refused ([corpus](corpus-results.md#result)) |
| 3 | `hwreport` on a real machine: inventory, selftest and benchmarks in a receipt the TPM quotes over ([`userland/hwreport_seal/src/challenge.rs:23`](../../userland/hwreport_seal/src/challenge.rs#L23 "challenge")) | `hwreport` ([`userland/capsule_hwreport/src/main.rs:68`](../../userland/capsule_hwreport/src/main.rs#L68 "run")) | `--send` not yet run on a machine ([hwreport](hwreport-tool.md#built-so-far)) |

Every failure these tiers find gets a row in [failures](failures.md), closed only by a fix and the run that shows it.

## Supported hardware status

As the release pages give it; 0.9.4 is not yet released. The drivers behind each row, one page per device class, are in [Drivers](../drivers/README.md).

| What | Status | Source |
|---|---|---|
| x86_64, UEFI | Supported: the release target | [architectures](../architectures/README.md) |
| aarch64 | Preview: QEMU `virt` only, no release image, no real hardware tested | [architectures](../architectures/README.md) |
| riscv64 | Not supported: boots under QEMU to the loader check | [architectures](../architectures/README.md) |
| Real hardware | two reports, both on Intel Gemini Lake laptops: 6 October 2026 (image commit not recorded) and an RTL8821CE report on a 0.9.3 image; KVM reports of 28 October; no report on a 0.9.4 image | [matrix](MATRIX.md), [0.9.3](../release/0.9.3-supported-hardware.md#real-hardware) |
| Wi-Fi | RTL8821CE works on that laptop; RTL8822CE, RTL8852BE, MT7921 family and listed Intel cards modelled only; other Intel cards refused | [0.9.3](../release/0.9.3-supported-hardware.md#wi-fi) |
| Wired Ethernet | DHCP lease under QEMU only; no wired card has a hardware report | [0.9.3](../release/0.9.3-supported-hardware.md#wired-ethernet) |
| IOMMU | VT-d and AMD-Vi in every profile; AMD-Vi not run on an AMD machine | [0.9.3](../release/0.9.3-supported-hardware.md#iommu) |
| O-D1 to O-D15, drivers at rated speed through the IOMMU | open | [os.md](../release/0.9.4/os.md#drivers) |
| H1 to H3, the HP laptop bare metal, installed, Wi-Fi to suspend | open | [gates](../release/0.9.4-gates-proofs.md#hardware-hardwaremd-applemd-gpumd) |
| G1 to G9 GPUs; CMP-DRV; X2 lab boots recorded | open | [gates](../release/0.9.4-gates-proofs.md#hardware-hardwaremd-applemd-gpumd) |
| A-4 RTKit, A-5 DMA through the DARTs, A-14 Mac installer | built | [m5.md](../release/0.9.4/m5.md) |
| A-1 to A-3, A-6 to A-13, A-15, A-16, A-SART, the MacBook Air M5 | open; no run on the M5 is filed | [m5.md](../release/0.9.4/m5.md), [Apple silicon](../apple/README.md) |

## Pages

| Start here | |
|---|---|
| [MATRIX.md](MATRIX.md) | the support matrix: each chip, its state, and what the state rests on |
| [mainstream.md](mainstream.md) | what a 2018 to 2026 laptop or desktop carries, part by part, and what NONOS drives |
| [coverage.md](coverage.md) | every part shipped 2017 to 2026, what can be driven and each gap |
| [booted.md](booted.md) | the engineering view: each class against mainstream chips, with its blocker (2026-10-24) |
| [report.md](report.md) | how to report a machine and read its ids |

| Matrix parts | |
|---|---|
| [matrix-platform-display.md](matrix-platform-display.md) | platform and display rows |
| [matrix-storage-usb-input.md](matrix-storage-usb-input.md) | storage, USB and input rows |
| [matrix-audio-wifi.md](matrix-audio-wifi.md) | audio and Wi-Fi rows |
| [matrix-ethernet.md](matrix-ethernet.md) | wired Ethernet rows |
| [matrix-sources.md](matrix-sources.md) | where each id in the matrix comes from |
| [matrix-kept-current.md](matrix-kept-current.md) | how the matrix is kept current |
| [platform-rulings.md](platform-rulings.md) | ACPI, platform, Thunderbolt and fuzzing rows |
| [platform-ids.md](platform-ids.md) | Intel and AMD platform controller ids, with the source of each |

| Coverage by area, written by `coverage.py` | |
|---|---|
| [coverage-platform.md](coverage-platform.md), [coverage-gpu.md](coverage-gpu.md) | platform and IOMMU; graphics |
| [coverage-storage.md](coverage-storage.md), [coverage-usb.md](coverage-usb.md) | storage; USB |
| [coverage-input.md](coverage-input.md), [coverage-audio.md](coverage-audio.md) | input, EC and battery; audio |
| [coverage-wifi.md](coverage-wifi.md), [coverage-net.md](coverage-net.md) | Wi-Fi; wired Ethernet |

| GPUs | |
|---|---|
| [gpu.md](gpu.md) | what happens on any GPU today, and what a native driver needs |
| [gpu-intel.md](gpu-intel.md), [gpu-amd.md](gpu-amd.md), [gpu-nvidia.md](gpu-nvidia.md) | each vendor, family by family |

| Evidence | |
|---|---|
| [emulated-matrix.md](emulated-matrix.md) | tier 1: QEMU rows and their records |
| [corpus.md](corpus.md) | tier 2: the firmware replay corpus and its result |
| [hwreport.md](hwreport.md) | tier 3: what `nonos hwreport` reads and signs, and what is open |
| [failures.md](failures.md) | every failure the tiers found, with its status |
| [evidence/](evidence/) | screenshots of booted runs of 2026-10-25 and 2026-10-26, one folder per run |
| `apple-m5-j813-*` | ADT, IOService, sysctl and firmware-name dumps of the M5, read by [m5-map](../apple/m5-map.md) |

| Testing a real machine | |
|---|---|
| [real-hardware-kit.md](real-hardware-kit.md) | which machines to boot, in order, and what to bring back |
| [real-hardware-checklist.md](real-hardware-checklist.md) | one checklist per machine and boot |
| [procedure-gop.md](procedure-gop.md) | the firmware framebuffer on a real machine |
| [bring-up/README.md](bring-up/README.md) | bring-up plans, and the steps common to every plan |
| [intel-laptop](bring-up/intel-laptop.md), [amd-laptop](bring-up/amd-laptop.md), [desktop-board](bring-up/desktop-board.md), [nuc-15-pro](bring-up/nuc-15-pro.md), [hp-laptop](bring-up/hp-laptop.md) | one plan per reference machine |

## Limits

- Two reports, both from Intel Gemini Lake laptops, stand behind every real-hardware claim ([matrix](MATRIX.md)); no AMD machine or desktop board has one, and nothing on the [GPU pages](gpu.md) has been booted on real hardware.
- `tools/hwmatrix` reads its records from `docs/hardware/evidence/hwmatrix` ([`tools/hwmatrix/__main__.py:40`](../../tools/hwmatrix/__main__.py#L40 "RESULTS")); that folder is not in the tree, so the emulated-matrix counts cannot be re-rendered from a checkout.
- On 2026-12-14 `coverage.py --check` stops at line 2 of `coverage-parts.tsv`, which has 9 fields where 10 are wanted, so the coverage pages cannot be checked against the tree until that file is fixed.
- The Air-Gapped image drops every network driver ([`tools/nix/config.nix:50`](../../tools/nix/config.nix#L50 "networkFeatures")); the matrix describes the Standard image.

## Check it yourself

```
python3 tools/matrix_check/matrix_check.py
python3 tools/hardware/coverage.py --check
cd tools && python3 -m hwmatrix --list
```

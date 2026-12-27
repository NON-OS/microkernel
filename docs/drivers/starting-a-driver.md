# Starting a driver

How the kernel starts each driver capsule at boot, which gates can keep a driver from starting, and which capsules may send to a driver once it serves. The kernel starts drivers in stages, in one order fixed at compile time ([`src/userspace/init/spawn_plan/orchestrator.rs:34`](../../src/userspace/init/spawn_plan/orchestrator.rs#L34 "spawn_drivers")), starts only signed capsules through `spawn_verified` ([`src/hardware/virtio_rng_capsule/spawn.rs:66`](../../src/hardware/virtio_rng_capsule/spawn.rs#L66 "spawn_verified")), and holds most driver endpoints closed to every capsule but the services that drive them ([`src/services/registry/held.rs:53`](../../src/services/registry/held.rs#L53 "callers_of")). Part of [Drivers](README.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    orch[spawn_drivers]:::ring0 -->|controller absent| skip[not spawned]:::refused
    orch -->|present or ungated| gate[profile gate]:::ring0
    gate -->|card or audio driver in a narrow mode| refuse[PROFILE not started]:::refused
    gate -->|allowed| spawn[spawn_verified]:::ring0
    mirror[kernel mirror: ELF, certificate, manifest]:::trusted -->|embedded| spawn
    spawn -->|starts| cap[driver capsule]:::ring3
    cap -->|discovery found nothing| absent[exit 2]:::refused
    cap -->|10 s budget spent| gave[exit 6]:::refused
    cap -->|serves| ep[driver endpoint]:::ring0
    client[net.core, audio.server, compositor]:::ring3 -->|IPC, if callers_of names it| ep
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How a driver starts

`spawn_drivers` runs the driver stages in `ORDER` ([`src/userspace/init/spawn_plan/orchestrator.rs:34-42`](../../src/userspace/init/spawn_plan/orchestrator.rs#L34-L42 "ORDER")). `GRAPH` declares the 17 stages and what each needs up first, and `ORDER` is computed from it at compile time ([`src/userspace/init/spawn_plan/order.rs:60-78`](../../src/userspace/init/spawn_plan/order.rs#L60-L78 "GRAPH")): the USB hosts before the buses, the buses before input, the USB class drivers after their hosts and USB networking after them, and the Hyper-V devices after the VMBus. When ACPI publishes late or the device table grows, `spawn_late` walks the stages after the ACPI stage again ([`orchestrator.rs:56-69`](../../src/userspace/init/spawn_plan/orchestrator.rs#L56-L69 "spawn_late")).

Many spawns are gated on hardware. `present` refuses a driver whose device family the boot scan did not find and logs `no controller present` ([`src/userspace/init/spawn_plan/device_present.rs:50-55`](../../src/userspace/init/spawn_plan/device_present.rs#L50-L55 "present")). The drivers whose spawn asks it are the disk controllers, virtio-net, the Intel and Realtek PCI Ethernet cards and the Wi-Fi cards, as its `cfg` lists them ([`device_present.rs:27-46`](../../src/userspace/init/spawn_plan/device_present.rs#L27-L46 "nonos-capsule-driver-ahci")). Other spawns ask the inventory directly, the EHCI, OHCI and UHCI hosts and the BGA, SMBus and Intel display drivers among them ([`drivers_usb_hosts.rs:46`](../../src/userspace/init/spawn_plan/drivers_usb_hosts.rs#L46 "UsbEhci"), [`drivers_smbus.rs:27`](../../src/userspace/init/spawn_plan/drivers_smbus.rs#L27 "SerialSmbus")). The rest start on every boot and leave on their own when the device is missing. Every spawn passes through `capsule`, which skips a program the person turned off in first-boot setup ([`src/userspace/init/spawn_plan/boot.rs:28-40`](../../src/userspace/init/spawn_plan/boot.rs#L28-L40 "capsule")), but `capsule_off` names only apps, so no driver is skipped that way ([`src/userspace/init/app_choice/names.rs:24-36`](../../src/userspace/init/app_choice/names.rs#L24-L36 "capsule_off")).

The [boot mode](../install/boot-modes.md), which the kernel reads as the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile), can refuse a driver at spawn. Only Standard and Hardened allow a network ([`src/boot/handoff/api/profile.rs:45-47`](../../src/boot/handoff/api/profile.rs#L45-L47 "network")); on an Air-Gapped, Safe Mode or Recovery boot, `refused` turns away every card driver `NICS` names and every `net.` service ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:35-41`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L35-L41 "refused")). Safe Mode also refuses the HD Audio, AC97, USB Audio and USB microphone drivers and `audio.server` through `NOT_SAFE` ([`profile_refuse.rs:24-31`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24-L31 "NOT_SAFE")). `check` logs each refusal as `[PROFILE] <mode>: not started: <name>` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L40 "check")).

The kernel side of a driver is a small [kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror), mostly under `src/hardware/<name>_capsule`. It embeds the capsule ELF, `DRIVER_VIRTIO_RNG_ELF` in the virtio-rng mirror, with its certificate, [manifest](../overview/glossary-linux-personality.md#manifest) and [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) when the Cargo feature is on, and empty slices when it is off ([`src/hardware/virtio_rng_capsule/embed.rs:24-53`](../../src/hardware/virtio_rng_capsule/embed.rs#L24-L53 "DRIVER_VIRTIO_RNG_ELF")). Its spawn function fills a `CapsuleSpecVerified` and calls `spawn_verified` ([`src/hardware/virtio_rng_capsule/spawn.rs:63-66`](../../src/hardware/virtio_rng_capsule/spawn.rs#L63-L66 "spawn_verified")).

On 2026-12-14, 41 of the 67 driver capsules call `start_driver` in `nonos_libc`. It returns `EXIT_ABSENT` (2) at once when discovery found nothing, and otherwise brings the device up within a bounded schedule; a failure there is `EXIT_GAVE_UP` (6) ([`userland/libc/src/bringup/start.rs:27-33`](../../userland/libc/src/bringup/start.rs#L27-L33 "start_driver"), [`userland/libc/src/bringup/policy.rs:31-34`](../../userland/libc/src/bringup/policy.rs#L31-L34 "EXIT_GAVE_UP")). `bring_up` keeps trying until `BRINGUP_BUDGET_MS` (10 000 ms) have passed since the first attempt ended, so one that waited the budget out on a slow device is still tried again, sleeping between tries from `BRINGUP_FIRST_DELAY_MS` (100 ms), doubling up to `BRINGUP_MAX_DELAY_MS` (3200 ms) ([`userland/libc/src/bringup/attempts.rs:28-48`](../../userland/libc/src/bringup/attempts.rs#L28-L48 "attempts"), [`deadline.rs:26`](../../userland/libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS"), [`schedule.rs:23-25`](../../userland/libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS")).

## Who may talk to a driver

A driver serves its device raw, so the kernel makes most driver endpoints [held endpoints](../overview/glossary-hardware-broker.md#held-endpoint), open only to the services that drive them. `callers_of` decides in three steps ([`src/services/registry/held.rs:53-58`](../../src/services/registry/held.rs#L53-L58 "callers_of")):

| Step | Endpoints | Who may send |
|---|---|---|
| `DISPLAYS` | every display driver | `DISPLAY_CALLERS`, the compositor alone ([`src/services/registry/held_table.rs:79`](../../src/services/registry/held_table.rs#L79 "DISPLAY_CALLERS")) |
| `card_callers` | every network card in `NICS` | `net.core` and `net.l2` for a wired card; `net.core`, Settings and the setup wizard for Wi-Fi ([`held_cards.rs:23`](../../src/services/registry/held_cards.rs#L23 "card_callers")) |
| `HELD` | input, USB, bus, audio, Bluetooth and other drivers | the list beside each name ([`src/services/registry/held_table.rs:32`](../../src/services/registry/held_table.rs#L32 "HELD")) |

The class pages of [Driver capsules and images](driver-capsules.md) give the callers of each driver. Some drivers are in none of the three and gate their medium themselves. The host test `every_driver_the_kernel_spawns_is_classified` fails when a spawned `driver.` endpoint is neither held nor on one of its three lists: `GATED_IN_DRIVER` names five disk drivers, `driver.nvme0`, `driver.ahci0`, `driver.virtio_blk0`, `driver.sdhci0` and `driver.ufs0`; `GATED_IN_USB` the camera and microphone; `GATED_IN_VM` six disk controllers of virtual machines ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:27-33`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27-L33 "GATED_IN_DRIVER")). The NVMe driver, for example, checks each sender with `mk_cap_check` for `StoreWrite` ([`userland/capsule_driver_nvme/src/server/medium.rs:30-31`](../../userland/capsule_driver_nvme/src/server/medium.rs#L30-L31 "mk_cap_check")).

## Limits

- A driver whose spawn is not gated on hardware starts on every boot and leaves by itself when its device is missing.
- First-boot setup cannot turn a driver off: `capsule_off` names only apps ([`src/userspace/init/app_choice/names.rs:24`](../../src/userspace/init/app_choice/names.rs#L24 "capsule_off")).
- The confinement of the self-gating drivers rests on the check in each driver, which the host test only names ([`classified.rs:59-66`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L59-L66 "GATED_IN_DRIVER")).
- Which drivers an image carries at all is decided at build time, not here: see [Driver capsules and images](driver-capsules.md).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml every_driver_the_kernel_spawns_is_classified
grep -n 'GRAPH' -A 18 src/userspace/init/spawn_plan/order.rs
grep -rn 'present(' src/userspace/init/spawn_plan/
grep -rl 'start_driver' userland/capsule_driver_*/src | cut -d/ -f2 | sort -u | wc -l
```

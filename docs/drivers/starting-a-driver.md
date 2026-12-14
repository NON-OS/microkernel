# Starting a driver

How the kernel starts each driver capsule at boot, which gates can keep a driver from starting, and which capsules may send to a driver once it serves. The kernel starts drivers in one fixed order ([`src/userspace/init/spawn_plan/orchestrator.rs:34`](../../src/userspace/init/spawn_plan/orchestrator.rs#L34 "spawn_drivers")), starts only signed capsules through `spawn_verified` ([`src/hardware/virtio_rng_capsule/spawn.rs:63`](../../src/hardware/virtio_rng_capsule/spawn.rs#L63 "spawn_verified")), and holds most driver endpoints closed to every capsule but the services that drive them ([`src/services/registry/held_table.rs:30`](../../src/services/registry/held_table.rs#L30 "HELD")). Part of [Drivers](README.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    orch[spawn_drivers]:::ring0 -->|family absent| skip[not spawned]:::refused
    orch -->|family present or ungated| gate[profile gate]:::ring0
    gate -->|network or audio driver in a narrow mode| refuse[PROFILE not started]:::refused
    gate -->|allowed| spawn[spawn_verified]:::ring0
    mirror[kernel mirror: ELF, certificate, manifest]:::trusted -->|embedded| spawn
    spawn -->|starts| cap[driver capsule]:::ring3
    cap -->|discovery found nothing| absent[exit 2]:::refused
    cap -->|7 failed tries| gave[exit 6]:::refused
    cap -->|serves| ep[driver endpoint]:::ring0
    client[net.core, audio.server, compositor]:::ring3 -->|IPC, if listed in HELD| ep
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How a driver starts

`spawn_drivers` runs the driver spawns in this order: the virtio drivers, the bus drivers (Wi-Fi, the I2C controller, I2C-HID), PS/2 input, the wired NICs, USB, storage and HD Audio, then the audio server ([`src/userspace/init/spawn_plan/orchestrator.rs:34-42`](../../src/userspace/init/spawn_plan/orchestrator.rs#L34-L42 "spawn_drivers")).

Some spawns are gated on hardware. `present` in the spawn plan refuses a driver whose device family the boot scan did not find and logs `no controller present, not spawned` ([`src/userspace/init/spawn_plan/device_present.rs:29-35`](../../src/userspace/init/spawn_plan/device_present.rs#L29-L35 "capsule")). The gated drivers are virtio-blk, virtio-net, iwlwifi, RTL8821CE, NVMe, AHCI, SDHCI and USB mass storage; the SDHCI capsule starts for an Intel eMMC host, which the AHCI capsule no longer serves, and `spawn_usb_msc` needs only an xHCI controller (`src/userspace/init/spawn_plan/drivers_storage.rs`, [`src/userspace/init/spawn_plan/drivers_sdhci.rs:23-35`](../../src/userspace/init/spawn_plan/drivers_sdhci.rs#L23-L35 "present"), [`src/userspace/init/spawn_plan/drivers_usb.rs:59-72`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L59-L72 "spawn_usb_msc")). The others always start and leave on their own when the device is missing. Every spawn passes through `capsule`, which skips a program the person turned off in first-boot setup ([`src/userspace/init/spawn_plan/boot.rs:28-40`](../../src/userspace/init/spawn_plan/boot.rs#L28-L40 "capsule")), but `capsule_off` names only apps, so no driver is skipped that way ([`src/userspace/init/app_choice/names.rs:24-36`](../../src/userspace/init/app_choice/names.rs#L24-L36 "capsule_off")).

The [boot mode](../install/boot-modes.md), which the kernel reads as the [boot profile](../overview/glossary-amnesic-boot.md#boot-profile), can refuse a driver at spawn. On an Air-Gapped, Safe Mode or Recovery boot, `refused` turns away the six drivers in `NETWORK_DRIVERS`: e1000, RTL8139, RTL8169, virtio-net, iwlwifi and RTL8821CE. Safe Mode also refuses `driver.hda0` and `audio.server` through `NOT_SAFE` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:24-43`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24-L43 "NOT_SAFE")). The `network` and `minimal` entries of the boot profile say which modes those are ([`src/boot/handoff/api/profile.rs:50-58`](../../src/boot/handoff/api/profile.rs#L50-L58 "minimal")). `check` logs each refusal as `[PROFILE] <mode>: not started: <name>` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-44`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L44 "check")).

The kernel side of a driver is a small [kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) under `src/hardware/<name>_capsule`, or under `src/userspace/capsule_driver_<name>` for I2C-HID, USB HID and USB mass storage. It embeds the capsule ELF, `DRIVER_VIRTIO_RNG_ELF` in the virtio-rng mirror, with its certificate, [manifest](../overview/glossary-linux-personality.md#manifest) and [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) when the Cargo feature is on, and empty slices when it is off ([`src/hardware/virtio_rng_capsule/embed.rs:24-53`](../../src/hardware/virtio_rng_capsule/embed.rs#L24-L53 "DRIVER_VIRTIO_RNG_ELF")). Its spawn function fills a `CapsuleSpecVerified` and calls `spawn_verified` ([`src/hardware/virtio_rng_capsule/spawn.rs:63-66`](../../src/hardware/virtio_rng_capsule/spawn.rs#L63-L66 "spawn_verified")).

Thirteen of the 27 driver capsules that predate `capsule_driver_sdhci` start through `start_driver` in `nonos_libc`, which returns `EXIT_ABSENT` (2) at once when discovery found nothing, and the capsule exits with that code. Otherwise `bring_up` tries the device up to `BRINGUP_ATTEMPTS` (7) times, sleeping from `BRINGUP_FIRST_DELAY_MS` (100 ms) and doubling up to `BRINGUP_MAX_DELAY_MS` (3200 ms), and the capsule exits with `EXIT_GAVE_UP` (6) after the last failure ([`userland/libc/src/bringup/policy.rs:34-44`](../../userland/libc/src/bringup/policy.rs#L34-L44 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/policy.rs:34-60`](../../userland/libc/src/bringup/policy.rs#L34-L60 "EXIT_GAVE_UP")).

## Who may talk to a driver

A driver serves its device raw, so the kernel makes most driver endpoints [held endpoints](../overview/glossary-hardware-broker.md#held-endpoint), open only to the services that drive them. `HELD` lists them ([`src/services/registry/held_table.rs:30-46`](../../src/services/registry/held_table.rs#L30-L46 "HELD")):

| Endpoint | Who may send |
|---|---|
| `driver.virtio_net0`, `driver.e1000_0`, `driver.rtl8169_0`, `driver.rtl8139_0` | `net.core`, `net.l2` |
| `driver.iwlwifi0`, `driver.rtl8821ce0` | `net.core`, `app.settings` and its two later windows, `app.setup_wizard` |
| `driver.ps2_kbd0`, `driver.usb_hid0`, `driver.i2c_hid0`, `driver.usb_msc0`, `driver.virtio_rng` | no capsule; only the kernel itself sends |
| `driver.xhci0` | `driver.usb_hid0`, `driver.usb_msc0` |
| `driver.i2c_pci0` | `driver.i2c_hid0` |
| `driver.virtio_gpu0` | `compositor` |
| `driver.hda0` | `audio.server` |

The three PCI storage drivers are not in the table. They check each sender themselves with `mk_cap_check` for `StoreWrite` ([`userland/capsule_driver_nvme/src/server/medium.rs:30-31`](../../userland/capsule_driver_nvme/src/server/medium.rs#L30-L31 "mk_cap_check"), [`userland/capsule_driver_virtio_blk/src/server/acl.rs:29-35`](../../userland/capsule_driver_virtio_blk/src/server/acl.rs#L29-L35 "mk_cap_check")). The host test `every_driver_the_kernel_spawns_is_classified` fails when a spawned `driver.` endpoint is neither in `HELD` nor one of the three its `GATED_IN_DRIVER` list names ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:27-58`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27-L58 "GATED_IN_DRIVER")).


## Limits

- A driver whose spawn is not gated on hardware starts on every boot and leaves by itself when its device is missing; only the eight gated drivers named above are kept from starting by the boot scan ([`src/userspace/init/spawn_plan/device_present.rs:50`](../../src/userspace/init/spawn_plan/device_present.rs#L50 "present")).
- First-boot setup cannot turn a driver off: `capsule_off` names only apps ([`src/userspace/init/app_choice/names.rs:24`](../../src/userspace/init/app_choice/names.rs#L24 "capsule_off")).
- The endpoint table above gives the effect, not the layout of the code. `HELD` itself now lists no network or display driver: the network cards are held to their stacks through `card_callers` ([`src/services/registry/held_cards.rs:23`](../../src/services/registry/held_cards.rs#L23 "card_callers")), and every display driver to the compositor through `DISPLAY_CALLERS` ([`src/services/registry/held_table.rs:70`](../../src/services/registry/held_table.rs#L70 "DISPLAY_CALLERS")).
- The disk drivers are not in `HELD`. They refuse a sender without `StoreWrite` themselves, so that confinement rests on the check in each driver, which the host test only names. Its `GATED_IN_DRIVER` list now names five, `driver.nvme0`, `driver.ahci0`, `driver.virtio_blk0`, `driver.sdhci0` and `driver.ufs0`, not the three the section above counts ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:27`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L27 "GATED_IN_DRIVER")).
- Which drivers an image carries at all is decided at build time, not here: see [Driver capsules and images](driver-capsules.md).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml every_driver_the_kernel_spawns_is_classified
grep -n "spawn_" src/userspace/init/spawn_plan/orchestrator.rs
grep -rn "not spawned" src/userspace/init/spawn_plan/
```

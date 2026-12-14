# The broker gate

Part of [hardware, bus and drivers](hardware.md). The broker in `src/hardware/broker/` is the only path from a capsule to a device. A claim names one device for one thread group, confines it to the IOMMU domain of the capsule before it is powered, and only then admits grants against it; every grant carries the claim epoch, and a release or an exit stops the device from mastering the bus before any grant is torn down ([`src/hardware/broker/give_back.rs:16-20`](../../src/hardware/broker/give_back.rs#L16-L20 "Retired")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    capsule["driver capsule"]:::ring3
    sys["sys_device_claim<br/>holder_of(pid)"]:::ring0
    admits["is_firmware, hold::admits<br/>scope row"]:::ring0
    enter["enter: entry Making<br/>fresh epoch"]:::ring0
    confine["port_only::confine<br/>IOMMU domain"]:::ring0
    ready["power, reset, restore<br/>admit: Ready"]:::ring0
    grants["MMIO, DMA, IRQ, PIO<br/>each checks epoch"]:::ring0
    refuse["ClaimError to errno"]:::refused
    capsule -->|MkDeviceClaim| sys
    sys -->|device in table| admits
    admits -->|admitted| enter
    enter -->|entry made| confine
    confine -->|confined| ready
    ready -->|epoch returned| grants
    admits -->|Firmware, Held, OutOfScope| refuse
    confine -->|refusal, entry withdrawn| refuse
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The claim

`sys_device_claim` maps the caller to its thread group with `holder_of`, so a claim belongs to the process, never to the one thread that asked, and refuses a device not in the table with `ENODEV` ([`src/syscall/microkernel/device.rs:30-38`](../../src/syscall/microkernel/device.rs#L30-L38 "sys_device_claim"), [`src/hardware/broker/holder/mod.rs:28`](../../src/hardware/broker/holder/mod.rs#L28 "holder_of")). The `Driver` bit is checked at the contract layer before the handler runs ([`src/syscall/microkernel/device.rs:16-19`](../../src/syscall/microkernel/device.rs#L16-L19 "Driver")).

`claim` then runs in a fixed order, and the order is the invariant: the device is confined before it is powered, so it never runs unconfined, and nothing is granted against it until the last step admits it ([`src/hardware/broker/claim/claim.rs:26-77`](../../src/hardware/broker/claim/claim.rs#L26-L77 "claim")).

[`src/hardware/broker/claim/claim.rs:33-42`](../../src/hardware/broker/claim/claim.rs#L33-L42 "port_only")
```rust
    let epoch = super::enter::enter(pid, device_id, fresh.as_ref())?;
    // Confined before it is powered, so it never runs unconfined (port_only.rs).
    let untranslated = hold::untranslated(device_id);
    let port_only = match super::port_only::confine(pid, device_id, untranslated) {
        Ok(port_only) => port_only,
        Err(refusal) => {
            super::pending::withdraw(pid, device_id, epoch);
            return Err(refusal.into());
        }
    };
```

The steps: refuse the firmware flash controller; `hold::admits` refuses a disabled record, a non-standard header, a device held for another service, and one outside the scope row of the driver ([`src/hardware/broker/claim/hold.rs:32-49`](../../src/hardware/broker/claim/hold.rs#L32-L49 "admits")); `enter` makes the entry with a fresh epoch; confinement; Bus Master off; power to D0; reset; BARs restored, or `Refused`; no-snoop cleared; Bus Master off again; then `pending::admit`. Every refusal after `enter` withdraws the entry.

`attach` gives a PCI device the domain of the capsule. A device that no IOMMU unit in service translates is refused, unless no unit is in service at all and the no-IOMMU posture holds ([`src/hardware/broker/confine/attach.rs:48-59`](../../src/hardware/broker/confine/attach.rs#L48-L59 "translates")).

## State and locks

| Item | Where | What it holds |
|---|---|---|
| `struct Claim` | [`src/hardware/broker/claim/types.rs:18`](../../src/hardware/broker/claim/types.rs#L18 "Claim") | pid, device, epoch, stage, `inflight` grant paths, `leavers` releases. |
| `enum Stage` | [`src/hardware/broker/claim/types.rs:39`](../../src/hardware/broker/claim/types.rs#L39 "Stage") | `Making`, `Ready`, `Leaving`, `Orphaned`, `Exiting`; only `Ready` is granted against. |
| `CLAIMS` / `claims()` | [`src/hardware/broker/claim/state.rs:27-33`](../../src/hardware/broker/claim/state.rs#L27-L33 "CLAIMS") | The claim table, taken with `lock_responsive` so a waiter still answers TLB shootdowns. |
| `next_epoch` | [`src/hardware/broker/claim/state.rs:36`](../../src/hardware/broker/claim/state.rs#L36 "next_epoch") | A global counter; a grant naming an older epoch is refused `StaleEpoch`. |

Lock order on claim entry: the claims lock, then the wipe record under it; the kept-frames list lock is a leaf ([`src/hardware/broker/claim/enter.rs:33-39`](../../src/hardware/broker/claim/enter.rs#L33-L39 "kept_bytes")).

## Grants

Each grant kind is its own call, and each checks that the caller holds the claim at the epoch it names; the IRQ bind shows the pattern ([`src/hardware/broker/irq/bind/bind.rs:38-45`](../../src/hardware/broker/irq/bind/bind.rs#L38-L45 "StaleEpoch")).

| Grant | Entry | Ordered steps |
|---|---|---|
| MMIO | [`map_for_caller`](../../src/hardware/broker/mmio/map.rs#L44 "map_for_caller") | Claim and BAR; pages kept off MSI-X tables, refused over RAM, the kernel image or IOMMU registers; user VA, NX, uncached or WC; recorded while the claim stands ([`src/hardware/broker/mmio/map.rs:16-31`](../../src/hardware/broker/mmio/map.rs#L16-L31 "forbidden")). |
| DMA | [`map_for_caller`](../../src/hardware/broker/dma/map/transaction.rs#L27 "map_for_caller") | Validate, allocate and zero frames, install user pages, map the IOVA, record; each failure undoes the steps before it ([`src/hardware/broker/dma/map/transaction.rs:24-26`](../../src/hardware/broker/dma/map/transaction.rs#L24-L26 "rollback")). |
| IRQ | [`bind`](../../src/hardware/broker/irq/bind/bind.rs#L38 "bind") | INTx, MSI or MSI-X by flag; the capsule never sees or writes the MSI-X table ([`src/hardware/broker/irq/bind/bind.rs:18-28`](../../src/hardware/broker/irq/bind/bind.rs#L18-L28 "MSI-X")). |
| PIO | [`grant_for_caller`](../../src/hardware/broker/pio/access/grant_for_caller.rs#L23 "grant_for_caller") | Forwards to `pio::map`; x86 port I/O only. |
| PCI config | [`read`](../../src/hardware/broker/pci/read.rs#L27 "read") | The brokered config read; writes go through `pci::write`. |

## Release and exit

`give_back` (`MkDeviceRelease`) retires the claim so nothing more is granted, waits out grant paths already inside it, stops Bus Master, tears down MMIO, IRQ, DMA and PIO grants, and releases the claim last ([`src/hardware/broker/give_back.rs:28-36`](../../src/hardware/broker/give_back.rs#L28-L36 "give_back"), [`src/hardware/broker/claim/leave.rs:31`](../../src/hardware/broker/claim/leave.rs#L31 "retire")). The exit path does the same without waiting, since it can run from a fault: `exit_begin` moves every claim to `Exiting` and stops its device, the four drains run, and `exit_end` settles the claims and detaches the domain ([`src/process/exit/devices.rs:45-50`](../../src/process/exit/devices.rs#L45-L50 "claims_exit_begin")). The devices go only when the last thread of the group ends ([`src/process/exit/devices.rs:27-33`](../../src/process/exit/devices.rs#L27-L33 "last_of_group")).

## Failure paths

| `ClaimError` | errno on claim | Where it comes from |
|---|---|---|
| `AlreadyClaimed`, `Held`, `Busy`, `GroupHeld` | `EBUSY` | another holder, or another capsule holds the IOMMU group |
| `UnknownDevice`, `Disabled` | `ENODEV` | no record, or the record is marked unusable |
| `Unconfined`, `Refused`, `Firmware`, `OutOfScope` | `EPERM` | confinement or policy refusal |
| `Resetting` | `EAGAIN` | the wipe of the last claim is under way |

The mapping is [`claim_errno`](../../src/syscall/microkernel/device_errno.rs#L26 "claim_errno"); the variants are at [`src/hardware/broker/claim/types.rs:56`](../../src/hardware/broker/claim/types.rs#L56 "ClaimError").

## Limits

- A bridge is never claimed: it is refused to every claimant until a port claim that never writes its Command, power or window registers exists ([`src/hardware/broker/claim/hold.rs:24-31`](../../src/hardware/broker/claim/hold.rs#L24-L31 "bridge")).
- O-D15 (DMA only through the IOMMU, an outside DMA refused and recorded) and O-K11 (parked lend frames returned after the fence) are open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml claim_stage
cargo test --manifest-path userland/kernel_proofs/Cargo.toml confine_posture
cargo test --manifest-path userland/kernel_proofs/Cargo.toml hardware::broker
```

See also [Hardware broker](../kernel/hardware-broker.md) and [Broker API](../drivers/broker-api.md) for the behaviour and the driver side.

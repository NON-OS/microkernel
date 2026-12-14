# 7. Hardware broker and drivers

Drivers are capsules in ring 3. A driver reaches a device only through the
hardware broker in ring 0, which hands it the parts of a device it claimed:
register windows, DMA buffers, I/O ports and interrupts, each a grant the
kernel can take back. A device that can master the bus is put in an IOMMU
domain of its driver before the broker powers it, or the claim is refused.
A device with no requester id, or claimed port only, goes ahead with no DMA
grant. Only two things let a claim go ahead unconfined: the no-IOMMU posture
the person chose from the boot menu, and a development opt-in that no
production or release build carries.

## 7.1 The calls and the bits they need

| Calls | Bit |
|---|---|
| `MkDeviceList` | `DeviceEnum` |
| `MkDeviceClaim`, `MkDeviceRelease`, `MkPciConfigRead`, `MkPciConfigWrite` | `Driver` |
| `MkMmioMap`, `MkMmioUnmap` | `Mmio` |
| `MkDmaMap`, `MkDmaUnmap` | `Dma` |
| `MkDmaImportSurface`, `MkDmaUnimportSurface` | `Dma` and `SurfaceMap` |
| `MkIrqBind`, `MkIrqWait`, `MkIrqAck` and the rest | `Irq` |
| `MkPioGrant`, `MkPioRead`, `MkPioWrite`, `MkPioRelease`, `MkHvBackdoor` | `Pio` |

Dispatch checks each bit before the handler runs ([`src/syscall/contract/cap_table/mk_device.rs:24`](../src/syscall/contract/cap_table/mk_device.rs#L24 "MkDeviceList")).

## 7.2 A claim

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    c["driver capsule<br/>MkDeviceClaim(device)"]:::ring3
    f["firmware device?<br/>hold rule for this driver?"]:::ring0
    v["confine verdict<br/>requester id, unit in service, domain"]:::ring0
    d["own IOMMU domain<br/>maps nothing until MkDmaMap"]:::ring0
    n["no DMA ever granted<br/>no requester id, or port only"]:::ring0
    p["bus master off, power on,<br/>reset, BARs restored, snoop on"]:::ring0
    e["entry made<br/>not claimed, not resetting"]:::ring0
    u["unconfined<br/>posture slot or dev opt-in"]:::ring0
    ok["claim epoch<br/>then MMIO, DMA, IRQ grants"]:::ring3
    x["refused"]:::refused
    c --> f
    f -->|"firmware or not held for it"| x
    f -->|"admitted"| e
    e -->|"held or resetting"| x
    e --> v
    v -->|"covered and domain made"| d
    v -->|"nothing to master"| n
    v -->|"a unit could not confine it"| x
    v -->|"no unit in service, posture or opt-in"| u
    u --> p
    d --> p
    n --> p
    p -->|"a BAR would not restore"| x
    p -->|"admit refused"| x
    p --> ok
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

`claim` refuses a firmware device, applies the hold rule, confines the
device before it is powered, turns bus mastering off, powers, resets and
restores it, and only then admits the claim
([`src/hardware/broker/claim/claim.rs:26`](../src/hardware/broker/claim/claim.rs#L26 "claim")).
The confine verdict gives a covered device the domain of its capsule, makes
no DMA grant for a device with no requester id or a capsule holding neither
`Dma` nor `Mmio`, and refuses a device a unit in service does not translate
or could not give a domain, one whose isolation group another capsule holds,
one whose interrupts are not remapped (x86), and, under the posture, one
behind an external-facing port
([`src/hardware/broker/confine/decide.rs:48`](../src/hardware/broker/confine/decide.rs#L48 "verdict")).

## 7.3 Grants and their bounds

Device registers and DMA buffers live in two windows the broker owns in
every capsule, and only the broker unmaps them; `MkMunmap` cannot touch them
([`src/hardware/broker/windows.rs:31`](../src/hardware/broker/windows.rs#L31 "USER_MMIO_BASE")).
One process holds at most 64 MMIO grants, 1024 DMA grants and 128 MiB of
DMA buffers at once ([`src/hardware/broker/quota.rs:23`](../src/hardware/broker/quota.rs#L23 "MAX_MMIO_GRANTS")).
A release, or the exit of the driver, retires the claim first, stops bus
mastering so nothing in flight lands in a freed frame, tears down the MMIO,
IRQ, DMA and port grants, and drops the claim last
([`src/hardware/broker/give_back.rs:28`](../src/hardware/broker/give_back.rs#L28 "give_back")).

## 7.4 Limits

- With no IOMMU unit in service, a device reaches all of memory whatever the
  kernel does. Such a boot stops on a refusal card unless the build carries
  the posture (standard and server release images do; hardened and
  air-gapped images do not) and the person picks "No DMA protection" in the
  boot menu. The loader hands that choice, kept in a boot-service-only
  variable, to the kernel as `DMA_CONSENT`; a running system cannot grant it. Then one storage controller and one display controller,
  neither behind an external-facing port, may run unconfined, and every
  other bus-master claim is refused. A Hardened or Air-Gapped boot and an
  AgentProof build never take this posture ([`no_iommu.rs:43`](../src/memory/iommu/no_iommu.rs#L43 "AGENTPROOF")).
- A development opt-in (`nonos-dev-unconfined-dma`) lets claims run
  unconfined. A production or release build refuses to compile with it ([`dev_unconfined.rs:25`](../src/memory/iommu/dev_unconfined.rs#L25 "compile_error")).
- A device no capsule has claimed stays in the boot identity or passthrough
  domain and reaches all of memory; the posture line counts these as
  identity devices. A claimed device keeps the regions firmware reserved for
  it (RMRR) mapped one to one in its capsule domain.
- On x86 a claim is refused when interrupts are not remapped, except under
  the posture or `nonos-dev-unremapped-interrupts`; other architectures skip
  this check. aarch64 confines through SMMUv3 only; riscv64 has no IOMMU
  backend, so its bus-master claims are refused or run under the posture.
- An ACPI or platform device with no `iommus` description is claimed with
  no DMA grant, but nothing confines a DMA engine of its own that its
  registers drive. An IOMMU does not confine port I/O: a `Pio` grant hands over the whole I/O
  BAR; the broker refuses only the PIC, PIT, CMOS and PCI config ports ([`window.rs:27`](../src/hardware/broker/pio/window.rs#L27 "RESERVED")).
- More: [hardware broker](kernel/hardware-broker.md), [IOMMU](kernel/iommu.md), [writing a driver](drivers/writing-a-driver.md).

## 7.5 Check it yourself

```
git ls-files 'userland/capsule_driver_*/Capsule.mk' | wc -l   # 67 driver capsules
grep -n "MAX_.*GRANTS\|MAX_DMA_BYTES" src/hardware/broker/quota.rs
```

At boot the serial log prints `[IOMMU] <vendor> present, enforcing=<0|1>,
unconfined grants=<n>, identity devices=<n>`, where `<vendor>` is `none`
with no unit, followed by `, dev-unconfined-dma=1`,
`, dev-unremapped-interrupts=1` or `, posture=dma-allowlist` when one holds.
Only `enforcing=1`, both counts at 0 and no such tail means no device reaches
memory outside its grants and the regions firmware reserved for it.

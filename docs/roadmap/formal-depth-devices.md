# Formal verification: boot chain, devices and memory (M5, M6)

The milestones that reach past the kernel: the boot chain and attestation, then devices, DMA and user memory.

## M5. Beyond the kernel: boot chain and attestation

Theorems:

- `loader_measures`: the measurement the loader extends equals the digest of the bytes it jumps to.
- `stark_trailer_sound`: the STARK verifier accepts only if the statement of the trailer holds. This assumes FRI soundness as a named hypothesis with its error bound, not as an axiom.
- `admission_refines`: the userland verifier capsule and `process_create`/`process_start` together refine `formal/` `admission`, now with the verdict object.

Size: 2 to 3 person-years.

## M6. Devices, DMA and user memory

The statements below are stated against the broker (`src/hardware/broker`), because that is what runs: claims are `(device, pid, epoch)` records, and drivers hold capability bits. The standard image carries 37 DMA-capable drivers, all CPL 3 capsules. No ring-0 code programs DMA except through the broker.

**P1, DMA confinement.**

```
dma_confined : Reachable s → enforcing s → acsIsolated s f →
  dmaReach s f ⊆ ⋃ { frames g | g ∈ dmaGrants s (domainOf s f) }
```

- It quantifies over every PCI function with Bus Master set, claimed or not. Boot leaves Bus Master on for display functions (`bus/pci/assign/boot_command.rs`).
- `enforcing s` (an IOMMU unit is translating) is a hypothesis. The standard image builds `nonos-dma-unconfined-posture`, and under it `MkDmaMap` returns host-physical addresses, so the theorem is false there by design.
- `acsIsolated` covers peer-to-peer reach behind a port without ACS (`nonos-shared-group-posture`). The alternative is to put peer BARs into `dmaReach`.

**P1b, the posture is attested.**

```
unconfined_is_attested : ¬ enforcing s ∨ sharedGroup s → signedPosture s ≠ confined
```

This does not hold: the shared-group posture is in no signed field (ledger H-03). It needs a code change before it can be proved.

**P1c, device revoke.**

```
device_revoke_complete : Step s (exit p) s' → claimedBy s f p → enforcing s →
  dmaReach s' f = ∅ ∧ irqTargets s' f = ∅
```

The order exists in code. `process/exit/devices.rs:43-48` turns Bus Master off, then drains grants, then detaches. An unmap clears the IOMMU entry and invalidates the IOTLB before the frame is scrubbed and freed. A failed unmap quarantines the frame.

**P1d, MMIO grants.**

```
mmio_grant_confined : Reachable s → g ∈ mmioGrants s →
  ∃ f bar, liveClaim s g.owner f ∧ pages g ⊆ bar f bar ∧ Disjoint (pages g) forbidden
```

`forbidden` is:

- RAM;
- the kernel image;
- every IOMMU register window;
- the MSI window `0xFEE00000-0xFEF00000`;
- the TPM window `0xFED40000-0xFED45000`;
- every IOAPIC page;
- the HPET page;
- the LAPIC page;
- every MCFG ECAM span.

The last five are ledger H-01. Without this theorem, a driver can remap other devices' BARs through ECAM and break P1 from the side.

**P2, user memory in system calls.**

- **(a) One way in.** Every ring-0 access to a user address goes through `usercopy`. This is checked syntactically over the image sources, with a named allowlist for the foreign peer writes (`process/foreign/peer_chunk.rs`, `peer_fill.rs`, `guest_name.rs`). Those write guest frames after `translate_in_asid`, by design.
- **(b) Single fetch.** Each user struct is read once (`read_user_value`). The re-walk in `surface_registry/pin/register_check.rs` is modelled as a check, not as a second read.
- **(c) Frames.**

  ```
  copy_never_after_free : a copy reads or writes no frame after that frame free begins
  ```

  The argument is ordering, across `copy.rs` (interrupts masked), `direct.rs` (a per-piece re-walk), and `unmap_page.rs` (every CPU acknowledges the shootdown before the free). This is an SMP property and shares the memory model of M4.

**P3, the driver grant bound.**

```
driver_grant_bound : Reachable s → g ∈ grants s →
  liveClaim s g.owner (dev g) (epoch s) ∧ pciId (dev g) ∈ manifest g.owner
```

It covers MMIO, PIO, IRQ and DMA grants. PIO grants exclude `0xCF8-0xCFF`. Configuration writes are limited to the command bits of the claimed function and the listed quirk bits (`command_rule.rs:51-63`).

**P4, availability (new).**

```
no_unprivileged_oom : a capsule with only CoreExec, IPC and Memory cannot exhaust the kernel heap
```

This is suspected false (ledger H-06): `MkCapsuleLoad` holds five 16 MiB copies at once, and the IPC payload allocation cannot fail. The quota-charged kernel objects of the target make it provable.

**Basis.**

- The extracted VT-d table encodings (`extraction/iommu`).
- The broker claim and grant code, extracted once it is written in the loop-explicit style.
- A hardware contract as named hypotheses: the IOMMU walks exactly the table, and invalidation completes before the call returns.

**Size:** 3 to 4 person-years. Verified kernels assume DMA is off.

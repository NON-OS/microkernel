# nonos_vmbus

`nonos_vmbus` is the VMBus channel layer the Hyper-V synthetic drivers share: a driver holds the channel record the kernel VMBus core gives (`MkHvChannel`), maps the channel pages as one DMA grant, and through this crate lays out its two rings, hands the host the pages, opens the channel, sends and takes packets, and closes it ([`lib.rs:17`](src/lib.rs#L17 "VMBus")). Its users are `capsule_driver_storvsc` and `capsule_driver_netvsc`, with `storvsc_proofs` and `netvsc_proofs` using its host model (their `Cargo.toml`). Every index the host writes is checked inside the ring data before use, and a step that fails undoes the ones before it, so the host keeps no page of a channel that did not open ([`channel.rs:23`](src/channel.rs#L23 "bounded")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Driver["storvsc or netvsc"] -->|gpadl pages| Host["Hyper-V host"]
    Driver -->|open names inbound ring| Host
    Driver -->|packets on out ring| Ring["shared pages"]
    Host -->|packets on inb ring| Ring
    Ring -->|index out of bounds| Broken["channel broken"]
    Driver -->|failed open| Teardown["GPADL torn down"]
    class Driver ring3
    class Host ring0
    class Ring ring0
    class Broken refused
    class Teardown refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- The shared pages hold the guest ring first (`out`, read by the host), then the host ring (`inb`); one GPADL hands them all over, and the open names where the host ring starts ([`channel.rs:18`](src/channel.rs#L18 "pages")). Each step waits at most [`ANSWER_MS`](src/channel.rs#L33 "ANSWER_MS") 5000 ms.
- A ring is a header page (write index, read index, interrupt mask, pending send size, feature bits) and data pages that wrap; one byte always stays free, so equal indices mean empty ([`ring.rs:26`](src/ring.rs#L26 "indices")).
- A packet is a 16-byte header, descriptor, data padded to 8 bytes and a trailer ([`packet.rs:17`](src/packet.rs#L17 "packet")).
- The host writes the pages while the driver reads, so every access is a copy through [`Shared`](src/mem.rs#L24 "Shared"), never a reference, and each host index is read once ([`mem.rs:17`](src/mem.rs#L17 "pages")).
- Layouts follow QEMU `vmbus-proto.h` and `vmbus.c` and Linux `hyperv.h` (`Cargo.toml`); channel messages carry at most 240 bytes ([`msg.rs:19`](src/msg.rs#L19 "SynIC")).

## What it holds

| File | Holds |
|---|---|
| [`src/channel.rs`](src/channel.rs#L46 "Host") | the `Host` trait, [`gpadl`](src/channel.rs#L131 "gpadl"), [`open`](src/channel.rs#L174 "open"), [`teardown`](src/channel.rs#L162 "teardown"), `Channel` |
| [`src/ring.rs`](src/ring.rs#L17 "rings") | ring layout and index checks |
| [`src/packet.rs`](src/packet.rs#L17 "packet") | packet header |
| [`src/msg.rs`](src/msg.rs#L17 "messages") | channel messages and answers |
| [`src/mem.rs`](src/mem.rs#L45 "Pages") | mapped pages and an in-memory buffer |
| [`src/model.rs`](src/model.rs#L163 "Model") | host side written from QEMU `vmbus.c` alone (feature `model`), so both sides check each other ([`model.rs:17`](src/model.rs#L17 "QEMU")) |
| `src/tests/` | ring tests (21), open and close tests (19), memory tests (6) |

## Run it

```
cargo test --manifest-path userland/nonos_vmbus/Cargo.toml
```

Run here on 2026-12-14: 46 tests passed, 0 failed.

## Limits

- Checked against a model written from QEMU, not against a Hyper-V host in this crate.
- The install guide tested on Hyper-V is row DOC-3, open ([public](../../docs/release/0.9.4/public.md)).

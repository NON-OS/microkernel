# capabilities

`src/capabilities/` holds the two forms of authority in the kernel. The first is the capability word: 52 named bits, `CoreExec` at bit 0 to `Enrol` at bit 51, that a process holds and a syscall demands, carried in a MAC-signed token. The second is the object capability core: a flat table of slots per process, a derivation forest across tables, and endpoint and notification IPC over those slots, written as one pure `step` that refines `Formal.Cap` ([`src/capabilities/mod.rs:17`](../../src/capabilities/mod.rs#L17 "Capabilities"), [`src/capabilities/core/mod.rs:17`](../../src/capabilities/core/mod.rs#L17 "step")).

The core guarantees that a derived capability never has more rights than its source, never leaves the class mask of its table, and that a revoke clears every capability derived from a slot in every table.

## How the two forms connect

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    manifest["verified manifest"] -->|install caps| word["capability word u64"]
    word -->|process::caps::mint| token["CapabilityToken"]
    token -->|verify_token| syscall["syscall boundary"]
    word -->|set_class_mask| held["HELD core lock"]
    held -->|step| tables["per-process tables"]
    objcall["MkObj and MkEp calls"] -->|calls::settle| held
    tables -->|rights grow or class denied| refused["CapError"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class manifest trusted
    class word,token,syscall,held,tables ring0
    class objcall ring3
    class refused refused
```

## The capability word

One macro lists every bit; the `Capability` enum, `bit`, `from_bit`, `ALL` and `COUNT` are generated from it, so the count cannot drift from the list ([`src/capabilities/types/table.rs:45`](../../src/capabilities/types/table.rs#L45 "COUNT")). The list runs from `CoreExec = 1 << 0` ([`src/capabilities/types/defs.rs:20`](../../src/capabilities/types/defs.rs#L20 "CoreExec")) to `Enrol = 1 << 51` ([`src/capabilities/types/defs.rs:101`](../../src/capabilities/types/defs.rs#L101 "Enrol")). `IO` and `Hardware` are documented as enforcing nothing ([`src/capabilities/types/defs.rs:21`](../../src/capabilities/types/defs.rs#L21 "IO")).

`process::caps::mint` is the one minter of a `CapabilityToken`; it returns `None` without a signing key ([`src/process/caps/mint.rs:38`](../../src/process/caps/mint.rs#L38 "mint")). `verify_token` refuses a token with no expiry word or when no key is set, and compares the 64-byte tag in constant time ([`src/capabilities/token/verify.rs:30`](../../src/capabilities/token/verify.rs#L30 "verify_token")). The revocation set by owner and nonce has no writer, so every token reads as not revoked ([`src/capabilities/token/revocation.rs:25`](../../src/capabilities/token/revocation.rs#L25 "REVOKED")).

## The object capability core

A slot holds a `Cap`: object, kind, class, 16 rights bits, badge, parent slot and the step count at which it was filled; a parent is always older than its child, which keeps the links a forest ([`src/capabilities/core/types.rs:54`](../../src/capabilities/core/types.rs#L54 "Cap")). A `Table` has a fixed length of at most `SLOTS` (4,096), handle 0 is never valid, and its class `mask` admits capabilities by class ([`src/capabilities/core/types.rs:27`](../../src/capabilities/core/types.rs#L27 "SLOTS"), [`src/capabilities/core/types.rs:72`](../../src/capabilities/core/types.rs#L72 "Table")). The five calls are `Copy`, `Mint`, `Move`, `Delete` and `Revoke` ([`src/capabilities/core/types.rs:95`](../../src/capabilities/core/types.rs#L95 "Call")), dispatched by `step` ([`src/capabilities/core/step.rs:29`](../../src/capabilities/core/step.rs#L29 "step")).

The derivation invariants are enforced in `derive`, each refusal before any write ([`src/capabilities/core/derive.rs:49-54`](../../src/capabilities/core/derive.rs#L49-L54 "ClassDenied")):

```rust
    if !admits(tables, caller, k.class) {
        return Err(CapError::ClassDenied);
    }
    if rights & !k.rights != 0 {
        return Err(CapError::RightsGrow);
    }
```

A badge may be set only on an endpoint or notification capability that has none (`NotMintable`, `AlreadyBadged`), and a step clock that would overflow refuses with `ClockExhausted` ([`src/capabilities/core/derive.rs:55`](../../src/capabilities/core/derive.rs#L55 "badge")). `Revoke` walks the subtree of the slot in post-order through the derivation index; if the index does not match the parent fields it is rebuilt once, and a second mismatch is refused as `IndexBroken`, never a panic ([`src/capabilities/core/revoke.rs:36`](../../src/capabilities/core/revoke.rs#L36 "revoke"), [`src/capabilities/core/types.rs:111`](../../src/capabilities/core/types.rs#L111 "CapError")).

Endpoint IPC (`send`, `receive`, `reply`, `signal`, `wait`) is pure as well: each endpoint queues its waiters first in, first out, and a message is `MSG_WORDS` (8) words ([`src/capabilities/core/ipc/mod.rs:17`](../../src/capabilities/core/ipc/mod.rs#L17 "receive"), [`src/capabilities/core/ipc/types.rs:43`](../../src/capabilities/core/ipc/types.rs#L43 "MSG_WORDS")).

## Locks and lifetime

- `HELD` is one spin lock around every table, every thread IPC state, every notification word and the step clock. Nothing else is locked under it, so it is a leaf and orders after every other lock ([`src/capabilities/held.rs:39`](../../src/capabilities/held.rs#L39 "HELD")). `set_class_mask` is taken under the `MUTATE` lock of `process::caps` ([`src/capabilities/held.rs:63`](../../src/capabilities/held.rs#L63 "set_class_mask"), [`src/process/caps/locked.rs:43`](../../src/process/caps/locked.rs#L43 "MUTATE")). A host test fails when a new call site into `held` is added without review ([`userland/kernel_proofs/src/held_lock_order_tests.rs:26`](../../userland/kernel_proofs/src/held_lock_order_tests.rs#L26 "ENTRIES")).
- The undelivered shelf has its own leaf lock, never taken with `HELD`: the slot object is read first, then the shelf is taken ([`src/capabilities/undelivered/mod.rs:33`](../../src/capabilities/undelivered/mod.rs#L33 "SHELF")).
- A table opens with `OPEN_SLOTS` (64 slots, so 63 capabilities) when the process table creates the process, and closes when the last pid of the process ends ([`src/capabilities/held.rs:37`](../../src/capabilities/held.rs#L37 "OPEN_SLOTS"), [`src/process/core/table/create.rs:123`](../../src/process/core/table/create.rs#L123 "open_process"), [`src/process/exit/finalize.rs:101`](../../src/process/exit/finalize.rs#L101 "leave_process")).
- A blocked call wakes threads only after the lock is dropped, and rechecks at least every `RECHECK_MS` (1,000 ms); it ends `Cancelled`, `TimedOut` or `Ended` ([`src/capabilities/calls.rs:36`](../../src/capabilities/calls.rs#L36 "RECHECK_MS"), [`src/capabilities/calls.rs:40`](../../src/capabilities/calls.rs#L40 "Fail")).

## Interfaces

| Item | Where |
|---|---|
| `caps_to_bits`, `has_capability` | [`bits.rs:43`](../../src/capabilities/bits.rs#L43 "caps_to_bits"), [`bits.rs:61`](../../src/capabilities/bits.rs#L61 "has_capability") |
| `open_process`, `join_thread`, `leave_process` | [`held.rs:52`](../../src/capabilities/held.rs#L52 "open_process"), [`held.rs:72`](../../src/capabilities/held.rs#L72 "join_thread"), [`held.rs:83`](../../src/capabilities/held.rs#L83 "leave_process") |
| object and endpoint syscalls (`sys_obj_new`, `sys_ep_call`, `sys_ntf_signal` and the rest) | [`syscall/microkernel/dispatch/capability.rs:35`](../../src/syscall/microkernel/dispatch/capability.rs#L35 "sys_obj_new") |
| word syscalls `MkCapGrant`, `MkCapRevoke`, `MkCapCheck` | [`syscall/numbers/defs.rs:109`](../../src/syscall/numbers/defs.rs#L109 "MkCapGrant") |

## Limits

- Token revocation by nonce has no writer; a token is bound to the revocation epoch of its process instead ([`src/process/caps/mint.rs:33`](../../src/process/caps/mint.rs#L33 "epoch")).
- Of the twelve object kinds numbered after `Formal.Cap.Kind`, `Mint` takes only endpoint and notification ([`src/capabilities/core/types.rs:33`](../../src/capabilities/core/types.rs#L33 "KIND_ENDPOINT")).
- The [capability ABI](../abi/capabilities.md) page describes the 40 bits of 0.9.3; the tree has 52.

## Check it yourself

```sh
grep -c ' = 1 << ' src/capabilities/types/defs.rs
cargo test --manifest-path userland/kernel_proofs/Cargo.toml cap_core
cargo test --manifest-path userland/kernel_proofs/Cargo.toml held_lock_order
```

See also: [Capabilities](../kernel/capabilities.md), [syscall](syscall.md), [process](process.md), [security](security.md).

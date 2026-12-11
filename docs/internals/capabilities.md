# capabilities

`src/capabilities/` defines the kernel capability universe (44 bits) and the signed per-process token that carries the capability word of a capsule. A capsule holds a capability word; a token proves a right; the syscall boundary resolves one against the other.

The 44 bits are the whole vocabulary of authority in the system. Every right a capsule can hold, and every right a syscall can demand, is one of them.

## Bits, words and tokens

```mermaid
flowchart TB
    table["capability_table! macro<br/>types/defs.rs:19 (44 bits)"] --> cap["enum Capability<br/>types/table.rs:22"]
    cap --> bits["caps_to_bits / has_capability<br/>bits.rs:64"]
    bits --> word["a capsule capability word (u64)"]
    create["process::caps::mint<br/>sign_token"] --> tok["CapabilityToken (MAC-signed)"]
    tok --> verify["verify_token<br/>token/verify.rs:27"]
    verify --> mac["crypto MAC / signing"]
```

The 44 bits are declared by one macro, which generates the `Capability` enum. Folding a set of capabilities gives the `u64` word a capsule carries. A `CapabilityToken` is MAC-signed by `process::caps::mint` and verified against that signature. The revocation set by nonce has no writer, so every token reads as not revoked; revocation acts through the revocation epoch. There is no delegation, multisig, quota or audit-log mechanism: modules for each existed with no caller and were deleted. The syscall layer `Capability::resolve` is the consumer of all of this.

## The subtree

```
src/capabilities/
  types/           defs.rs (the 37-bit capability_table! macro), table.rs (enum Capability), guard, display
  bits.rs          caps_to_bits / bits_to_caps / has_capability and the word operations
  token/           verify, sign, validate, revocation, nonce, signing_key, material
  serial_debug.rs
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `capability_table!` | [`src/capabilities/types/defs.rs:20`](../../src/capabilities/types/defs.rs#L20 "CoreExec") | Declares the 37 capabilities, bit `1<<0` (`CoreExec`) to `1<<36` (`InputConsumer`). |
| `enum Capability` | [`src/capabilities/types/table.rs:22`](../../src/capabilities/types/table.rs#L22 "Capability") | The generated enum (`all()` at `:35`, `count()` at `:41`). |
| `caps_to_bits` | [`src/capabilities/bits.rs:43`](../../src/capabilities/bits.rs#L43 "caps_to_bits") | Fold a capability slice into a `u64` mask. |
| `has_capability` | [`src/capabilities/bits.rs:61`](../../src/capabilities/bits.rs#L61 "has_capability") | Test a bit in a capability word. |
| `sign_token` | `src/capabilities/token/sign.rs` | MAC-sign a token; `process::caps::mint` is the one minter. |
| `verify_token` | [`src/capabilities/token/verify.rs:27`](../../src/capabilities/token/verify.rs#L27 "verify_token") | MAC-verify a token. |

## Wiring

- **Called by:** the [syscall](syscall.md) boundary (`contract::capability::resolve` uses `CapabilityToken` and the resolver), the [hardware](hardware.md) capsule spawners (the grant masks), and [process](process.md) (token storage on the PCB).
- **Calls into:** [crypto](crypto.md) for the MAC and signatures that make a token unforgeable, and [process](process.md) for owner pids. The module is otherwise largely self-contained.

## See also

- [Capabilities](../kernel/capabilities.md) and the [capability ABI](../abi/capabilities.md): the behavior and the published bits.
- [syscall](syscall.md): where a capability is resolved on every call.
- [security](security.md): the manifest verification that decides the initial word of a capsule.
- [crypto](crypto.md): the MAC and signing a token rests on.

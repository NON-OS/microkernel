# Capsule isolation: The capability check on every NONOS system call

Part of [Capsule isolation](capsule-isolation.md).

## The capability check on every NONOS system call

A capsule authority is a [capability
word](../overview/glossary-boot-root-record.md#capability-word): a 64-bit mask in which 52 bits
are defined, one per entry of the `capability_table!` list that defines
`Capability` ([`src/capabilities/types/defs.rs:18-102`](../../src/capabilities/types/defs.rs#L18-L102 "capability_table")). A compile-time check over
`Capability::all` refuses a build in which two capabilities share a bit or one
takes more than one ([`src/capabilities/types/guard.rs:22-33`](../../src/capabilities/types/guard.rs#L22-L33 "_")). The published
list is [abi/caps.toml](../../abi/caps.toml), and [ABI
capabilities](../abi/capabilities.md) explains each bit.

The kernel keeps the word inside a [capability
token](../overview/glossary-boot-root-record.md#capability-token), and the token is what the
check reads. `new_token` binds the bits to the pid, the address space ID, this
boot session nonce and the revocation epoch of the process, then signs the result
([`src/process/caps/locked.rs:45-57`](../../src/process/caps/locked.rs#L45-L57 "binding"), [`src/process/caps/mint.rs:38-55`](../../src/process/caps/mint.rs#L38-L55 "mint")). The signature, `mac64`, is one keyed BLAKE3
hash over a 128-byte encoding of those fields, read to 64 bytes
(`src/capabilities/token/material.rs:45-54`). Its key is 32 bytes drawn at boot
by `init_token_signing_key`
([`src/kernel_core/init/platform/token_signing_key.rs:22-34`](../../src/kernel_core/init/platform/token_signing_key.rs#L22-L34 "init_token_signing_key")). The key lives only
in RAM and changes every boot. The function halts the machine when the draw
reports a failure, but the draw never does: on a machine where no hardware
random source answers the kernel, the key comes from the cycle counter, as
[Randomness and
cryptography](randomness-and-cryptography.md#when-a-source-is-missing) explains.

Every system call enters through one function. On x86_64, `syscall_handler`
turns a known number into a `SyscallNumber` and calls `dispatch`
([`src/arch/x86_64/syscall/manager/entry.rs:47-68`](../../src/arch/x86_64/syscall/manager/entry.rs#L47-L68 "SyscallNumber")). The aarch64 and riscv64
entries call the same `dispatch` ([`src/syscall/contract/mod.rs:30-36`](../../src/syscall/contract/mod.rs#L30-L36 "dispatch")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A["capsule"] --> B["syscall_handler"]
    B -->|"unknown number"| F["redirect"]
    B --> C["dispatch"]
    C --> D["Capability::resolve"]
    D -->|"refused"| E["EPERM"]
    D --> H["handler"]
    H --> I["caller_satisfies_endpoint"]
```

`dispatch` asks `Capability::resolve` for a witness and returns `EPERM` without
running the handler when it gets none
([`src/syscall/contract/dispatch.rs:35-44`](../../src/syscall/contract/dispatch.rs#L35-L44 "dispatch")). The witness wraps a private token,
and `Capability::resolve` is its only constructor
([`src/syscall/contract/capability.rs:41-50`](../../src/syscall/contract/capability.rs#L41-L50 "resolve")). `resolve` runs five checks in
order ([`src/syscall/contract/resolver/resolve.rs:34-46`](../../src/syscall/contract/resolver/resolve.rs#L34-L46 "resolve")):

1. `check_token`: the MAC verifies in constant time, the token has not expired,
   and its pid and nonce are not on the revocation list.
2. `check_session_binding`: the token was minted in this boot.
3. `check_asid_binding`: the token belongs to the address space that is running.
4. `check_revocation_epoch`: the token is not older than the last revocation of the
   process.
5. `check_syscall_allowed`: the cap table admits this call for these bits.

The cap table, `is_allowed`, answers false for any number no table names
([`src/syscall/contract/cap_table/mod.rs:38-44`](../../src/syscall/contract/cap_table/mod.rs#L38-L44 "is_allowed")). Most calls need a specific bit.
A few need only a token that `caps.is_valid` accepts, such as `MkExit`,
`MkYield` and the clock reads ([`src/syscall/contract/cap_table/mk.rs:28-43`](../../src/syscall/contract/cap_table/mk.rs#L28-L43 "MkYield")).
`is_valid` is false for a token with no bits at all
([`src/capabilities/token/types/query.rs:36-39`](../../src/capabilities/token/types/query.rs#L36-L39 "is_valid")).

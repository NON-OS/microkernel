# Syscalls: Numbers

Part of [Syscalls](syscalls.md).

## Numbers

A syscall number is a [syscall tag](../overview/glossary-stark-proof.md#syscall-tag): four
ASCII letters packed little-endian into a `u64` by `tag4`, first letter in the
lowest byte ([`src/syscall/abi/tag.rs:21-25`](../../src/syscall/abi/tag.rs#L21-L25 "tag4")). `MISD` is the bytes `M`, `I`, `S`,
`D`, so its number is `0x4453494D`. Any number not in `REGISTRY` is answered
with `ENOSYS`, -38, except from a [foreign
process](../overview/glossary-dma-pool.md#foreign-process) on x86_64, whose supervisor
answers it; see [The NONOS ABI](abi-calling-convention.md#calling-convention).

`REGISTRY` holds one table per family, the microkernel table in four parts, 229
calls in all ([`src/syscall/abi/registry/mod.rs:33-41`](../../src/syscall/abi/registry/mod.rs#L33-L41 "REGISTRY")):

| Family | Registry file | Calls |
|---|---|---|
| `mk` | `src/syscall/abi/registry/mk.rs`, `mk2.rs` to `mk4.rs` | 213 |
| `crypto` | `src/syscall/abi/registry/crypto.rs` | 12 |
| `admin` | `src/syscall/abi/registry/admin.rs` | 3 |
| `graphics` | `src/syscall/abi/registry/graphics.rs` | 1 |

The first letter of a tag names the family: `M` microkernel, `K` the object,
endpoint and notification calls of the microkernel table, `C` crypto, `A`
admin, `G` graphics. Every call, with its number, gate and arguments, is listed
in the [generated reference](../reference/README.md).

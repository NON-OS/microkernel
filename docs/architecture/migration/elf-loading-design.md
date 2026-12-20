# ELF loading: target design and interfaces

The loader outside ring 0, and the marker and calls it relies on.

## Target design

- **Capsules relocate themselves.** One shared start crate, `nonos_start`, provides `_start` for every capsule. Before it touches any data that needs relocation, it reads its own `_DYNAMIC`, applies its `R_X86_64_RELATIVE` (and, if the linker emits them, `DT_RELR`) entries against its runtime base, asks the kernel to drop write on its own RELRO span, and calls the capsule entry. A bad `r_offset` now faults the capsule.
- **The loader maps; it does not relocate.** Mapping runs in userland, in the address space of the init for boot and store-loaded capsules: parse the header and program headers, create a MemoryObject per writable segment and copy the file bytes in, map read-only segments straight from the sealed image object, zero the bss, set permissions. It never writes a pointer value.
- **The kernel measures what is mapped.** At `process_start` the kernel computes `D_load` over the image span and compares it with the verdict ([09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md)). Because pages hold unrelocated file bytes, `D_load` does not depend on the random base.
- **No ELF code in ring 0.** `src/elf` is deleted. The kernel starts init from a flat image the build produced and checked ([09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md)).

The alternative of a loader running inside the new address space before it holds any capability was considered. It needs the new process to hold, for a while, the authority to map into itself, which is exactly the authority a capsule must not have, and it puts the bytes of the loader into the measurement of every capsule. Self-relocation needs no authority beyond writing the writable pages of the capsule, which it has anyway.

## Interface specification

### The self-relocation marker

A capsule built with `nonos_start` carries an ELF note so the kernel, and later the loader, can tell it relocates itself:

```
Note section .note.nonos.start, type PT_NOTE
  namesz = 6, name = "NONOS\0" (padded to 8)
  descsz = 8
  type   = 0x4e534c46            /* "FLSN": self-relocating start */
  desc   = u32le version (1), u32le flags (bit 0: handles DT_RELR)
```

### Interim system call: drop write on the pages of one

Needed in step 4, before the object model exists. The memory family today has only `MMAP` and `MUMP` ([`abi/syscalls.toml:392`](../../../abi/syscalls.toml#L392 "desc.MMAP"), [`abi/syscalls.toml:398`](../../../abi/syscalls.toml#L398 "desc.MUMP")).

```toml
[desc.MPRS]          # MkProtectSelf
nr   = 0x5352504D
caps = ["Memory"]
args = [
  { name = "va",    type = "u64", dir = "in" },
  { name = "len",   type = "u64", dir = "in" },
  { name = "perms", type = "u32", dir = "in" },  # bit 0 read, bit 1 write, bit 2 exec
]
ret  = { type = "i64" }
```

Semantics: on pages of the address space of the caller only; permissions may only shrink (a call that would add write or execute returns `EPERM`); the range must be page-aligned and wholly mapped. In the target this is `as_protect` on the caller address-space capability ([08-target-syscall-surface.md](../08-target-syscall-surface.md)).

### Target calls used by the loader

`as_create`, `mem_create`, `mem_seal`, `as_map`, `as_protect`, `as_copy`, `process_create`, `process_start`, as specified in [08-target-syscall-surface.md](../08-target-syscall-surface.md). The loader library interface:

```rust
pub struct LoadPlan {
    pub base: u64,               // chosen by the caller, page-aligned
    pub entry_offset: u64,       // e_entry, checked inside an executable PT_LOAD
    pub span_pages: u32,         // image span from base
    pub segments: Vec<Segment>,  // at most 16
}
pub struct Segment { pub offset: u64, pub file_len: u64, pub mem_len: u64, pub vaddr: u64, pub perms: u8 }

/// Parse and check; never panics on any input (every arithmetic step checked).
pub fn plan(image: &[u8]) -> Result<LoadPlan, LoadError>;
/// Map the plan into an unstarted address space the caller holds.
pub fn map(plan: &LoadPlan, image: CapHandle, aspace: CapHandle, quota: CapHandle) -> Result<(), LoadError>;
/// The load digest of 09-target-spawn-and-boot-trust.md, computed from the file alone.
pub fn load_digest(image: &[u8]) -> Result<[u8; 32], LoadError>;
```

`load_digest` is the same function the build uses to publish `D_load` beside `D_file`, and the verifier uses to fill the verdict.

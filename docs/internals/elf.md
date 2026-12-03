# elf

`src/elf/` is the kernel's ELF loader. It has one entry point, `load_elf_entry_into`, called from the capsule-spawn path: it parses and validates the header, maps every `PT_LOAD` segment into the target address space, applies the image's relative relocations, write-protects the `PT_GNU_RELRO` span and returns the entry point. It loads static, position-independent capsule images and nothing else: there is no dynamic linker, no symbol resolution, no TLS setup and no interpreter. It imports no crypto and no security code; [security](security.md) wraps it from outside (it measures and attests the same ELF bytes, and the manifest check gates whether a load happens at all).

## From bytes to an entry point

```mermaid
flowchart TB
    spawn["kernel_core capsule spawn<br/>load_elf_into_pid.rs"] --> entry["load_elf_entry_into(elf, asid)<br/>loader/global.rs:43"]
    entry --> hdr["parse_elf_header + validate_elf<br/>program_header_bounds"]
    hdr --> ep0["entry_point: the entry lies in an executable PT_LOAD<br/>core/entry.rs:31"]
    ep0 --> map["map_image: refuse shared pages, load_segment for each PT_LOAD<br/>core/map_image.rs, core/load_segment/run.rs:26"]
    map --> reloc["apply_relative_relocations<br/>core/relocate.rs:49"]
    reloc --> relro["enforce_relro<br/>core/relro.rs:42"]
    relro --> ep["entry point"]
    security["security: blake3 measure + manifest/attest"] -.gates.-> entry
```

Each relative relocation writes eight bytes at `base + r_offset`, and only after `covers` (`core/writable.rs:42`) has checked that the write lies wholly inside one writable `PT_LOAD` segment. Other relocation kinds are skipped. `userland/mechanism_proofs` mounts `writable.rs` and checks `covers` with Kani harnesses and differential tests.

## The subtree

```
src/elf/
  loader/        global.rs (the one entry point and the loader lock)
    core/        loader/ (load_entry_into, base address, state), parse_header/,
                 entry.rs, map_image.rs, load_segment/, relocate.rs,
                 writable.rs, writable_ranges.rs, relro.rs
  types/         header, program, section, symbol, dynamic, reloc, constants
  errors/        ElfError
  aslr/          the load-base randomiser
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `load_elf_entry_into` | `src/elf/loader/global.rs:43` | Load an image into a target address space and return its entry point. |
| `init_elf_loader` / `get_elf_loader` | `src/elf/loader/global.rs:31` / `:39` | Initialize and fetch the global loader. |
| `struct ElfLoader` | `src/elf/loader/core/loader/state.rs:21` | The loader state: its ASLR manager. |
| `apply_relative_relocations` | `src/elf/loader/core/relocate.rs:49` | Apply `R_*_RELATIVE` entries, each gated by `covers`. |
| `covers` | `src/elf/loader/core/writable.rs:42` | Whether a write lies wholly inside one writable segment. |

## Wiring

- **Calls into [memory](memory.md):** mapping program segments into an address space is the loader's main outbound dependency.
- **Self-contained otherwise:** no `crate::crypto` or `crate::security` imports (grep-clean): a pure parser/loader.
- **Called by:** [kernel_core](kernel-core.md): `init/entry/init_runtime.rs` and the capsule-spawn path (`capsule_spawn/runner/install/load_elf_into_pid.rs`).
- **Wrapped by [security](security.md):** `capsule_attest::measure` BLAKE3-hashes the same ELF bytes, and the manifest/attest verification decides whether the loader runs at all.

## See also

- [Processes and capsule spawn](../kernel/processes-and-spawn.md): the spawn path that drives the loader.
- [kernel_core](kernel-core.md): where `load_elf_entry_into` is called from.
- [security](security.md): the measurement and manifest gate around the load.
- [memory](memory.md): the address space the image is mapped into.

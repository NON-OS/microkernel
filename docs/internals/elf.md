# elf

`src/elf/` is the ELF loader of the kernel: it parses and validates an ELF image, maps its PT_LOAD segments into a target address space, applies its RELATIVE relocations and seals its RELRO pages, and returns the entry point. It does no trust checking. [security](security.md) wraps it from outside: it measures and attests the same ELF bytes, and the manifest check decides whether a load happens at all.

The job of the loader ends where execution begins. It returns an entry point in a target address space, and the spawn path takes it from there; it keeps nothing of the image afterwards.

## From bytes to an entry point

```mermaid
flowchart TB
    spawn["capsule spawn<br/>install/load_elf_into_pid.rs"] --> load["load_elf_entry_into(elf, asid)<br/>loader/global.rs:47"]
    load --> hdr["parse_elf_header, validate_elf,<br/>program_header_bounds"]
    hdr --> entry["entry_point: e_entry inside an executable PT_LOAD<br/>core/entry.rs:35"]
    entry --> map["map_image: PT_LOADs on pages of their own<br/>core/map_image.rs:43"]
    map --> reloc["apply_relative_relocations<br/>core/relocate.rs:54"]
    reloc --> store["store_word_in_asid, one page at a time<br/>memory/asid_store/word.rs:28"]
    reloc --> relro["enforce_relro<br/>core/relro.rs:45"]
    security["security: blake3 measure + manifest/attest"] -.gates.-> load
```

The entry point is checked before anything is mapped. Relocation runs while the RELRO pages are still writable, and RELRO is enforced after it.

## The subtree

```
src/elf/
  loader/   global.rs (the load entry point), core/ (the passes over one image),
            image/segment.rs (LoadedSegment)
  types/    header, program, section, symbol, dynamic, reloc, constants
  errors/   ElfError
  aslr/     the PIE base, drawn from the CPU random source or the kernel RNG
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `load_elf_entry_into` | [`src/elf/loader/global.rs:47`](../../src/elf/loader/global.rs#L47 "load_elf_entry_into") | Load an executable into a target address space and return its entry point. |
| `init_elf_loader` / `get_elf_loader` | [`src/elf/loader/global.rs:35`](../../src/elf/loader/global.rs#L35 "init_elf_loader") / `:39` | Initialize and fetch the global loader. |
| `struct ElfLoader` | [`src/elf/loader/core/loader/state.rs:24`](../../src/elf/loader/core/loader/state.rs#L24 "ElfLoader") | The loader state: its ASLR source. |
| `program_header_bounds` | [`src/elf/loader/core/parse_header/bounds.rs:21`](../../src/elf/loader/core/parse_header/bounds.rs#L21 "program_header_bounds") | The program-header table lies inside the image (proven, `Nonos.ElfPhdr`). |
| `entry_point` | [`src/elf/loader/core/entry.rs:35`](../../src/elf/loader/core/entry.rs#L35 "entry_point") | `e_entry` lies inside an executable PT_LOAD; the base is added checked. |
| `map_image` | [`src/elf/loader/core/map_image.rs:43`](../../src/elf/loader/core/map_image.rs#L43 "map_image") | Refuses PT_LOADs that share a page, then maps each one. |
| `apply_relative_relocations` | [`src/elf/loader/core/relocate.rs:54`](../../src/elf/loader/core/relocate.rs#L54 "apply_relative_relocations") | RELATIVE only: each place eight aligned bytes inside a writable segment. |
| `table_offset` | `src/elf/loader/core/rela_table.rs` | Where the `DT_RELA` table lies in the file, refused unless the whole table is inside it. |
| `covers` | [`src/elf/loader/core/writable.rs:42`](../../src/elf/loader/core/writable.rs#L42 "covers") | Whether a write lies wholly inside one writable segment (proven, `Nonos.Bounds`). |
| `enforce_relro` | [`src/elf/loader/core/relro.rs:45`](../../src/elf/loader/core/relro.rs#L45 "enforce_relro") | Drops write on the RELRO pages, each inside one writable PT_LOAD. |
| `store_word_in_asid` | [`src/memory/asid_store/word.rs:28`](../../src/memory/asid_store/word.rs#L28 "store_word_in_asid") | Writes a relocated word into an address space that is not running. |

## Wiring

- **Calls into [memory](memory.md):** mapping segments and storing relocated words into the target address space, through the paging manager and `memory::asid_store`.
- **Calls into crypto for ASLR only:** `aslr/manager/entropy.rs:26` falls back to the kernel RNG when the CPU has no random source. Nothing else in `src/elf` imports crypto or security code.
- **Called by:** [kernel_core](kernel-core.md): `init/entry/init_runtime.rs` and the capsule-spawn path (`capsule_spawn/runner/install/load_elf_into_pid.rs`).
- **Wrapped by [security](security.md):** `capsule_attest::measure` BLAKE3-hashes the same ELF bytes, and the manifest/attest verification decides whether the loader runs at all.
- **Tested on the host by** `userland/elf_loader_proofs` (relocation, entry, RELRO, segment mapping and the store over a model of consecutive frames) and `userland/mechanism_proofs` (Kani over `covers` and the store page split).

## See also

- [Processes and capsule spawn](../kernel/processes-and-spawn.md): the spawn path that drives the loader.
- [kernel_core](kernel-core.md): where `load_elf_entry_into` is called from.
- [security](security.md): the measurement and manifest gate around the load.
- [memory](memory.md): the address space the image is mapped into.

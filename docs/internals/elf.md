# elf

`src/elf/` is the kernel ELF loader: it parses and validates an ELF64 image, maps its PT_LOAD segments into a target address space, applies its RELATIVE relocations, seals its RELRO pages and returns the entry point. It guarantees that the entry point lies inside an executable PT_LOAD before anything is mapped, that no two PT_LOADs share a page, and that every relocated word lies wholly inside one writable segment. It does no trust checking: [kernel_core](kernel-core.md) runs the certificate, manifest and measurement checks of [security](security.md) on the same bytes before it calls the loader.

The job ends at an entry point; the loader keeps nothing of the image afterwards.

## From bytes to an entry point

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    spawn["capsule spawn, preflight passed"] -->|elf bytes, asid| load["load_elf_entry_into"]
    load -->|ELF_LOADER lock| hdr["parse, validate, phdr bounds"]
    hdr -->|base from ASLR| entry["entry_point check"]
    entry -->|inside executable PT_LOAD| map["map_image"]
    map -->|segments mapped| reloc["apply_relative_relocations"]
    reloc -->|words stored| relro["enforce_relro"]
    relro -->|entry| spawn
    hdr -->|malformed| err["ElfError, SpawnError::ElfLoad"]
    entry -->|outside| err
    map -->|shared page| err
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class spawn trusted
    class load,hdr,entry,map,reloc,relro ring0
    class err refused
```

## The passes and their order

The whole load is one method; its order is the invariant ([`src/elf/loader/core/loader/load_entry_into.rs:32-47`](../../src/elf/loader/core/loader/load_entry_into.rs#L32-L47 "base_addr")). The entry point is checked before mapping, so a refused image costs nothing; relocation runs while the RELRO pages are still writable, because the store asks for a writable leaf; RELRO is enforced last.

```rust
        let base_addr = base_addr::load_base(&header, &mut self.aslr_manager)?;
        // Checked before anything is mapped, so a refused image costs nothing.
        let entry = super::super::entry::entry_point(elf_data, &header, ph_count, base_addr)?;
        super::super::map_image::map_image(elf_data, &header, ph_count, base_addr, target_asid)?;
        super::super::relocate::apply_relative_relocations(
            elf_data,
            &header,
            ph_count,
            base_addr,
            target_asid,
        )?;
```

`map_image` refuses PT_LOADs that share a page before mapping any: the mapper replaces a present leaf without freeing its frame, so a shared page used to orphan a frame on every spawn ([`src/elf/loader/core/map_image.rs:43`](../../src/elf/loader/core/map_image.rs#L43 "map_image")). Relocation is RELATIVE only, each place eight aligned bytes inside a writable segment ([`src/elf/loader/core/relocate.rs:54`](../../src/elf/loader/core/relocate.rs#L54 "apply_relative_relocations"), [`src/elf/loader/core/writable.rs:42`](../../src/elf/loader/core/writable.rs#L42 "covers")). The word is written into an address space that is not running, one page at a time ([`src/memory/asid_store/word.rs:28`](../../src/memory/asid_store/word.rs#L28 "store_word_in_asid")).

## Lock and failure

`ELF_LOADER` is a spin mutex held for a whole load, which can take milliseconds; it is taken with `lock_responsive`, so a CPU waiting its turn with interrupts masked still answers TLB shootdowns ([`src/elf/loader/global.rs:33`](../../src/elf/loader/global.rs#L33 "ELF_LOADER")). A load before `init_elf_loader` fails with `NotInitialized` ([`src/elf/loader/global.rs:47`](../../src/elf/loader/global.rs#L47 "load_elf_entry_into")). Any `ElfError` ([`src/elf/errors/types/state.rs:20`](../../src/elf/errors/types/state.rs#L20 "ElfError")) is logged and becomes `SpawnError::ElfLoad` at the spawn site ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs:34`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L34 "load_elf_entry_into")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `load_elf_entry_into` | [`loader/global.rs:47`](../../src/elf/loader/global.rs#L47 "load_elf_entry_into") | Load into an ASID; return the entry. |
| `init_elf_loader` | [`loader/global.rs:35`](../../src/elf/loader/global.rs#L35 "init_elf_loader") | Create the global loader, from `init_runtime` ([`init_runtime.rs:45`](../../src/kernel_core/init/entry/init_runtime.rs#L45 "init_elf_loader")). |
| `ElfLoader` | [`src/elf/loader/core/loader/state.rs:23`](../../src/elf/loader/core/loader/state.rs#L23 "ElfLoader") | Loader state: its ASLR manager. |
| `program_header_bounds` | [`loader/core/parse_header/bounds.rs:21`](../../src/elf/loader/core/parse_header/bounds.rs#L21 "program_header_bounds") | The program-header table lies inside the image. |
| `entry_point` | [`loader/core/entry.rs:34`](../../src/elf/loader/core/entry.rs#L34 "entry_point") | `e_entry` inside an executable PT_LOAD; base added checked. |
| `table_offset` | `loader/core/rela_table.rs` | The `DT_RELA` table lies wholly inside the file. |
| `enforce_relro` | [`loader/core/relro.rs:45`](../../src/elf/loader/core/relro.rs#L45 "enforce_relro") | Drop write on RELRO pages, each inside one writable PT_LOAD. |

Paths in the table are under `src/elf/` unless named. `types/` holds the header, program, section, symbol, dynamic and relocation layouts; `errors/` holds `ElfError`; `aslr/` draws the PIE base from the CPU random instruction, else the kernel RNG, and gives `None` when neither answers ([`src/elf/aslr/manager/entropy.rs:26`](../../src/elf/aslr/manager/entropy.rs#L26 "random_u64")).

## Limits

- RELATIVE relocations only; an entry of any other type is skipped, not applied and not refused ([`src/elf/loader/core/relocate.rs:101`](../../src/elf/loader/core/relocate.rs#L101 "R_NATIVE_RELATIVE")). The loader maps no interpreter and resolves no symbols.
- The loader trusts its caller to have checked the image; it never reads a signature.

## Check it yourself

```sh
cargo test --manifest-path userland/elf_loader_proofs/Cargo.toml
cargo test --manifest-path userland/mechanism_proofs/Cargo.toml
```

See also: [Processes and capsule spawn](../kernel/processes-and-spawn.md), [kernel_core](kernel-core.md), [memory](memory.md).

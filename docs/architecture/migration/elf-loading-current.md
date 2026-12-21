# ELF loading: current state and the boundary failure

How capsule ELF images are loaded today, and where that path breaks the ring-0 boundary.

## Current state

### The live path

One function loads every capsule: `load_elf_entry_into` ([`src/elf/loader/global.rs:47-51`](../../../src/elf/loader/global.rs#L47-L51 "load_elf_entry_into")), called by `load_elf_into_pid` in the install step of the spawn gate for every capsule ([[`src/elf/loader/global.rs:35`](../../../src/elf/loader/global.rs#L35 "init_elf_loader")](../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L38 "load_elf_entry_into")) and otherwise only by the relocation self-test of the attack suite ([`src/userspace/capsule_attack/reloc.rs:54`](../../../src/userspace/capsule_attack/reloc.rs#L54 "load_elf_entry_into")). Under the global `ELF_LOADER` spin lock it:

1. Parses and validates the ELF header and program-header bounds (`src/elf/loader/core/loader/load_entry_into.rs:29-32`).
2. Picks a random base, or refuses when no entropy answers ([`src/elf/loader/core/loader/base_addr.rs:23-28`](../../../src/elf/loader/core/loader/base_addr.rs#L23-L28 "load_base")). Only an `ET_DYN` gets this far: an `ET_EXEC` is refused, as it would run away from the addresses it was linked at.
3. For each `PT_LOAD`, allocates a fresh frame per page, maps it into the target ASID and copies the file bytes in through the direct map ([`src/elf/types/constants/elf_type.rs:21-28`](../../../src/elf/types/constants/elf_type.rs#L21-L28 "ET_EXEC"), [`src/elf/loader/core/load_segment/populate_page.rs:34-54`](../../../src/elf/loader/core/load_segment/populate_page.rs#L34-L54 "populate_page")).
4. Applies `R_X86_64_RELATIVE` relocations from `DT_RELA`: for each entry it checks the eight bytes lie in a writable `PT_LOAD` range, translates one virtual address, and stores `base + r_addend` at `DIRECTMAP_BASE + pa` ([`src/elf/loader/core/relocate.rs:75-125`](../../../src/elf/loader/core/relocate.rs#L75-L125 "DT_RELA")).
5. Drops write on every page of `PT_GNU_RELRO` ([`src/elf/loader/core/relro.rs:33-59`](../../../src/elf/loader/core/relro.rs#L33-L59 "PT_GNU_RELRO")).
6. Returns `base + e_entry` ([`src/elf/loader/core/entry.rs:34`](../../../src/elf/loader/core/entry.rs#L34 "entry_point")).

The capsules are static PIEs: the user target passes `-pie` and `relocation-model = "pic"` (`userland/x86_64-nonos-user.json`), and no capsule start code relocates itself, so step 4 is what makes their GOTs non-null; [`src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs:33-37`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L33-L37 "load_elf_entry_into") says so.

The input is trusted by signature but not by construction: every capsule ELF has passed the certificate, manifest and attestation checks before it is loaded ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:37-86`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L37-L86 "decode_id_cert")). NKA-2026-020 and NKA-2026-021 both need an enrolled publisher capsule, A4 in the terms of the audit. They matter because they turn "a publisher can ship a bad capsule" into "a publisher can write kernel memory or halt the machine".

### What else is in `src/elf`, and who uses it

| Part | phys | Callers outside `src/elf` |
|---|---:|---|
| The live path above, with `types`, `errors`, `aslr` | about 3,160 | [`src/elf/loader/global.rs:35`](../../../src/elf/loader/global.rs#L35 "init_elf_loader"); `init_elf_loader` at [`src/kernel_core/init/entry/init_runtime.rs:45`](../../../src/kernel_core/init/entry/init_runtime.rs#L45 "init_elf_loader") |
| `load_executable_into`, `load_parts`, `runtime_load`, `build_image`, `section_queries`, `parse_dynamic`, `parse_sections`, `image/` | about 990 | None: reached only from `load_elf_executable` and `load_elf_executable_into` ([`src/elf/loader/global.rs:35-51`](../../../src/elf/loader/global.rs#L35-L51 "init_elf_loader")), which nothing outside `src/elf` calls |
| `libmgr`, `got`, `symbol`, `hash`, `dynlink`, `reloc`, `embedded`, `cache`, `init`, `fini`, `interpreter`, `tls`, `auxv`, `stack`, `process`, `minimal` | 7,304 | None |

The 61 strings `"... load_elf_executable error:"` in the per-capsule `spawn.rs` files are log tags (`debug_tag`), not calls.

The dead dynamic-linking code is unsafe in a way the live code is not: it dereferences user virtual addresses from ring 0 with no translation, for example the stack builder (src/elf/stack/setup/push.rs:31-36 (deleted)) and the GOT writer (src/elf/got/table/access.rs:39-47 (deleted)), and `write_irelative` calls a function pointer read from the image, in ring 0 (src/elf/reloc/apply/write.rs:80-86 (deleted)). None of it runs today. All of it is deleted in step 1.

### The embedded boot capsules and the spawn plan

Each boot capsule ELF is an `include_bytes!` of its userland build output, and its certificate, manifest and trailer come through `baked_trust!` (for example [`src/userspace/capsule_linux/embed.rs:22`](../../../src/userspace/capsule_linux/embed.rs#L22 "LINUX_ELF"), [`src/security/nonos_trust_anchor/baked_trust.rs:23-27`](../../../src/security/nonos_trust_anchor/baked_trust.rs#L23-L27 "baked_trust")); there are 147 `include_bytes!` and 422 `baked_trust!` sites in `src/`. The spawn plan of init, in ring 0, calls each capsule spawn function through `spawn_plan::boot::capsule` ([`src/userspace/init/spawn_plan/boot.rs:28`](../../../src/userspace/init/spawn_plan/boot.rs#L28 "capsule")) and `capsule_boot::run` ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29 "spawn_verified")); that function builds the spec and calls `spawn_verified`, as the nvme driver does ([`src/hardware/nvme_capsule/spawn.rs:65-68`](../../../src/hardware/nvme_capsule/spawn.rs#L65-L68 "spawn_verified")).

### Linux guests

The personality already loads guests from userland: it parses the ELF, maps segments with `mk_peer_map` and writes them with `mk_peer_copy`, and leaves dynamic relocation to the `ld.so` of the guest itself (`userland/capsule_linux/src/linux/image/load.rs`, `userland/capsule_linux/src/linux/image/segment.rs`). The kernel peer copy translates per page and splits at 4 KiB (`src/process/foreign/peer_copy.rs`, `src/process/foreign/peer_chunk.rs`). That is the model this migration follows.

## The boundary failure

Ring 0 acts on numbers a capsule image chooses: where to write (`r_offset`), what to write (`base + r_addend`), where to start (`e_entry`), how far to walk (the size of `PT_GNU_RELRO`). Each check that bounds them is a check the kernel can get wrong, and when it does the result is a kernel write (NKA-2026-020, through a store at [`src/elf/types/constants/phdr_type.rs:30`](../../../src/elf/types/constants/phdr_type.rs#L30 "PT_GNU_RELRO") that can cross into the physically next frame) or a kernel halt (NKA-2026-021, through the overflow at src/elf/loader/core/loader/base_addr.rs:36 (the add now checked in `entry_point`, [`src/elf/loader/core/entry.rs:34`](../../../src/elf/loader/core/entry.rs#L34 "entry_point")) with `panic = "abort"`, and the unbounded walk at [`src/elf/loader/core/relro.rs:38-48`](../../../src/elf/loader/core/relro.rs#L38-L48 "PT_GNU_RELRO") under the global lock of [`src/elf/types/constants/phdr_type.rs:30`](../../../src/elf/types/constants/phdr_type.rs#L30 "PT_GNU_RELRO")).

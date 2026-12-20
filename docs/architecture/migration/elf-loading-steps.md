# ELF loading: migration steps and risks

The order of the move, which in-place fixes still matter, and what can go wrong.

## Migration steps

Each step ships and is tested on its own; each preserves the invariant named with it.

1. **Delete the dead ELF code.** With an evidence report and with the proof bindings that point at the deleted code (the `Bounds` model binding to `src/elf/reloc`, [`verification/lean/REFINEMENT.md:41`](../../../verification/lean/REFINEMENT.md#L41 "Bounds"), and `ElfReloc`) rebound to the live relocator and re-extracted with Charon and Aeneas, none retired, as [15-decisions.md](../15-decisions.md) records; the same change widens the proof corpus root to the extraction and the other proof directories, and one root-change note for the next seal records both ([13-migration-plan.md](../13-migration-plan.md)). The figure in [04-classification.md](../04-classification.md) of 7,304 lines with no caller outside `src/elf`, plus the roughly 990 dead lines inside `src/elf/loader` (`load_elf_executable`, `load_elf_executable_into` and what only they reach), is the check on that report. Build every Cargo profile and every `nonos-mk-*` recipe.
   *Invariant*: the one load path, `load_elf_entry_into`, is byte-for-byte unchanged. *Test*: the build; a boot of the default image shows the same `[LAUNCH]` lines (`nonos-launch-trace`).
2. **Land the in-place fixes.** The page-safe store primitive for the relocation store, the alignment and page-crossing refusal, checked entry arithmetic with the entry inside an executable `PT_LOAD`, RELRO bounded to the image.
   *Invariant*: every image that loaded before loads after, unless it has an unaligned or page-crossing `RELATIVE` entry, an entry outside its executable segments or a RELRO span outside the image. *Test*: the harnesses of the audit for NKA-2026-020 and NKA-2026-021 as host tests over the real files.
3. **Ship `nonos_start` and move every capsule onto it.** The 140 crates that define `_start` themselves, the `nonos_main!` and `sdk_main!` macros and `toolchain/nonos-rt` all call into one relocation prologue. The kernel still relocates; RELA relocation sets each word to `base + r_addend` regardless of its prior contents, so applying it twice gives the same result.
   *Invariant*: every capsule memory after its prologue equals what it was after the kernel relocation alone. *Test*: a debug build that hashes each capsule writable segments after the prologue and compares with a hash taken right after the kernel relocation; equal for all capsules in the image.
4. **Stop relocating in the kernel.** For an image with the `FLSN` note the kernel skips relocation and RELRO; the start code calls `MkProtectSelf` on its RELRO span. A PIE with a non-empty `DT_RELA` and no note is refused.
   *Invariant*: no ring-0 store address or value comes from the relocation entries of an image. *Test*: the NKA-2026-020 test, run against the kernel, now writes nothing; the capsule with the straddling entry faults in ring 3 instead.
5. **Record `D_load`.** The build computes `D_load` for every capsule and publishes it beside the trailer. The kernel computes `D_load` over the mapped image span before the first instruction and records it with `D_file` in the attestation registry; a mismatch with the published value is logged, not yet refused.
   *Invariant*: admission is unchanged. *Test*: every boot capsule recorded `D_load` equals those of the build.
6. **Shrink the kernel loader to mapping only.** With relocation gone, what remains in ring 0 is header and program-header parsing and page population, about 800 lines.
   *Invariant*: as step 4. *Test*: as step 1.
7. **Move mapping to userland.** When the object model address-space, MemoryObject and verdict calls exist ([13-migration-plan.md](../13-migration-plan.md), phase 3), init and the installer load through the `nonos_load` library; the kernel refuses a start whose `D_load` differs from those of the verdict. `src/elf` is deleted.
   *Invariant*: the set of images that run, and the measurement recorded for each, are the same as after step 5. *Test*: boot every profile; compare the attestation registry before and after.
8. **Replace the embeds with the boot package.** One section of the kernel image holds the four artefacts of every boot capsule and the spawn plan of init; the 147 `include_bytes!` and 422 `baked_trust!` sites and the per-capsule `embed.rs` files are deleted.
   *Invariant*: the kernel image signed bytes still cover every boot capsule. *Test*: the bootloader signature check ([`nonos-bootloader/src/kernel_verify/verify.rs:32`](../../../nonos-bootloader/src/kernel_verify/verify.rs#L32 "verify_kernel_crypto")) over the new image; the boot set spawns.

## Do the in-place fixes stay necessary?

| In-place fix | After step 4 | After step 7 |
|---|---|---|
| Page-safe store primitive (`src/memory/asid_store/`) | Still used by `usercopy`, IPC delivery and the peer copies of `src/process/foreign` | Still used; it is the one primitive for every kernel write into another address space |
| Relocation alignment and page-crossing refusal | Dead for capsules with the note | Deleted with `src/elf` |
| Checked entry and entry inside an executable segment | Still needed while the kernel parses | Moves into `nonos_load::plan` as a correctness check |
| RELRO bounded to the image | Dead for capsules with the note | Deleted |

## Risks

- **Relocating before relocation is done.** The prologue must use no relocated data and no function pointers until it finishes. Write it in assembly or in a `#[naked]` function with position-independent references only, and test it on every capsule with the step-3 hash comparison.
- **Linker drift.** A newer `rust-lld` may emit `DT_RELR` (pack-relative-relocs). The kernel handles only RELA today; the prologue should handle both, and the build should fail if an image has relocation types other than RELATIVE.
- **Measurement order.** The kernel must measure after the loader last mapping and before the first instruction, on an address space no one else can still map into. `process_start` is that point only if the loader address-space capability is revoked before measuring; the kernel does that revocation itself.
- **Boot-time cost.** Self-relocation moves work from ring 0 to ring 3 without changing its amount; measuring `D_load` adds a BLAKE3 pass the size of the image, which the preflight of the today already makes once over the file.
- **The development loop.** A capsule built without `nonos_start` stops loading at step 4. The note makes the refusal explicit in the spawn log.

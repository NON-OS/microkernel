# nonos-proof-verify test fixture

Real enrollments made by `nonos-stark-enroll` 0.2.0, with real STARK proofs
from the STARK project at the revision the enroll tool `Cargo.lock` pins. Nothing
here is a release: the roots are development roots, and the verifier says so.

| Files | What |
|---|---|
| `kernel.image`, `kernel_root.bin`(`.transcript`), `kernel.trailer` | one kernel slot: `nonos-stark-enroll kernel kernel.image kernel_root.bin kernel.trailer` |
| `a.elf`, `b.elf`, `caps_root.bin`(`.transcript`), `a.trailer`, `b.trailer` | two capsule slots, capabilities 0x18 and 0x59, enrolled natively: v5 trailers, each leaf bound to its slot, no proof: `nonos-stark-enroll capsules caps_root.bin 0x18:a.elf:a.trailer 0x59:b.elf:b.trailer` |
| `dev_root.bin`(`.transcript`), `a.dev`, `b.dev` | the same two capsules under another pad seed, a development root, also v5 |
| `caps_root_v4.bin`, `a_v4.trailer`, `b_v4.trailer` | the same two capsules as v4 trailers, path and STARK, under the slot-free leaves capsule trees had before v5; `mutants.rs` holds the v4 checks, which kernel and loader trees still take, to them |
| `dev_root_v1.bin`, `a_v1.dev`, `b_v1.dev` | the v1 paths alone of that earlier development tree, for the development-path checks |

The v5 files were cut from the v4 and v1 ones without the enroll key: the
transcripts record every slot and the pad seed, and the direction bits of each
old path name its slot. Each new trailer folds under its new root at that slot
and each old one under its old root.

The images are short text files: a gate measures bytes, not ELF structure,
and the contexts are built from their BLAKE3 alone. The bootloader case uses
`nonos-boot-measure/src/tests/fixture` (a PE, its root and a v4 trailer).

Regenerating draws a new pad seed, so every root and trailer changes; the
tests read the files and hold no root of their own. A proof takes about a
minute and a half on eight cores.

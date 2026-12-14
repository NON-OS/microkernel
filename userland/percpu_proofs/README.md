# percpu_proofs

`percpu_proofs` holds the aarch64 per-CPU block to three properties, with the kernel source mounted by `#[path]` (`src/smp/percpu`) and the assembly read with `include_str!`: the offsets the exception vectors read the pointer authentication words at are the block own, a block is found again from its address exactly, and no key register is touched before the block says keys are switched ([`lib.rs:2`](src/lib.rs#L2 "percpu")). It is used by no other crate.

## What it proves

| Test | Property | Cite |
|---|---|---|
| `the_header_names_the_blocks_pac_words` | `asm/percpu.h` gives the vectors the user key, kernel key and on word at the block `pac` offsets | [`layout_tests.rs:16`](src/layout_tests.rs#L16 "the_header_names_the_blocks_pac_words") |
| `the_pac_words_leave_the_fields_x86_reads_by_offset_alone` | the PAC words do not move fields x86 reads by offset | [`layout_tests.rs:27`](src/layout_tests.rs#L27 "the_pac_words_leave_the_fields_x86_reads_by_offset_alone") |
| `each_block_and_only_each_block` | `by_base` finds a block from its exact address, not from a byte into one, before the first or past the last | [`base_tests.rs:9`](src/base_tests.rs#L9 "each_block_and_only_each_block") |
| `every_key_register_access_follows_the_on_word` | in `vectors.S`, `enter_user.S` and `resume_user.S`, no key register access precedes the on-word check | [`asm_tests.rs:24`](src/asm_tests.rs#L24 "every_key_register_access_follows_the_on_word") |
| `keys_are_published_before_the_on_word_and_tpidr_is_left_alone` | keys are written before the on word, and TPIDR_EL1 is not used as the signal | [`asm_tests.rs:48`](src/asm_tests.rs#L48 "keys_are_published_before_the_on_word_and_tpidr_is_left_alone") |
| `the_default_block_is_the_one_new_makes` | the test-only `Default` equals the const `new` | [`default.rs:13`](src/percpu/default.rs#L13 "test") |

A stand-in array of [`BLOCKS`](src/percpu/operations.rs#L7 "BLOCKS") 4 blocks takes the place of the kernel static array.

## Run it

```
cargo test --manifest-path userland/percpu_proofs/Cargo.toml
```

Run here on 2026-12-14: 6 tests passed, 0 failed.

## Limits

- The assembly checks read source text; they do not execute aarch64 code.
- Nothing here runs on a CPU with pointer authentication.

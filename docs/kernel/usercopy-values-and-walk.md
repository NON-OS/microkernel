# User copies: typed values, strings and the page walk

The parts of `src/usercopy` beyond the byte copy: the `Plain` rule for typed values, the string reader, the fallible buffer and the four-level page walk behind every copy; part of [The kernel](README.md), next to [Copying to and from user memory](memory-and-paging.md#copying-to-and-from-user-memory).

## The module

`src/usercopy` keeps twelve modules private and re-exports their public items: bytes, copies, errors, strings, validation, typed values, the `Plain` trait, and `take_buffer` inside the crate ([`src/usercopy/mod.rs:21-41`](../../src/usercopy/mod.rs#L21-L41 "take_buffer")). The range check, `copy_from_user`, `copy_to_user` and the directmap copies are on [Memory and paging](memory-and-paging.md#copying-to-and-from-user-memory). This page covers the rest.

## The Plain rule

A value read from user memory becomes a `T` by its bytes, and a value written out is copied byte for byte. So `T` must take any bit pattern and have no padding, since a padding byte would hand uninitialised kernel stack bytes to the process ([`src/usercopy/value_rules.rs:17-21`](../../src/usercopy/value_rules.rs#L17-L21 "padding")). `Plain` is an `unsafe` marker trait over `Copy` that states this ([`src/usercopy/value_rules.rs:23-31`](../../src/usercopy/value_rules.rs#L23-L31 "Plain")).

| Implementor | Why it qualifies | Where |
|---|---|---|
| the twelve integer types, `u8` to `isize` | no padding, every bit pattern a value | [`src/usercopy/value_rules.rs:33-40`](../../src/usercopy/value_rules.rs#L33-L40 "plain_ints") |
| `[T; N]` for a `Plain` `T` | elements back to back with no padding | [`src/usercopy/value_rules.rs:42-44`](../../src/usercopy/value_rules.rs#L42-L44 "Plain for [T; N]") |
| a struct through `plain!` | every field `Plain`, and a compile-time assertion that its size is the sum of the field sizes | [`src/usercopy/value_rules.rs:46-61`](../../src/usercopy/value_rules.rs#L46-L61 "size_of") |
| a struct through `plain_struct!` | defines the struct and passes its own field types to `plain!`, so the checked list cannot drift from the definition | [`src/usercopy/value_rules.rs:63-82`](../../src/usercopy/value_rules.rs#L63-L82 "plain_struct") |

`bool`, references and enums have no impl, so they cannot cross. The broker device record and the frame of a foreign process are among the structs declared through `plain_struct!` ([`src/hardware/broker/device/record.rs:26`](../../src/hardware/broker/device/record.rs#L26 "plain_struct"), [`src/process/foreign/frame.rs:34`](../../src/process/foreign/frame.rs#L34 "plain_struct")).

## Typed values

`read_user_value` refuses an address not aligned to `align_of::<T>()` with `MisalignedAddress` ([`src/usercopy/value.rs:25-28`](../../src/usercopy/value.rs#L25-L28 "MisalignedAddress")). It zeroes a `MaybeUninit<T>` as bytes, fills it with `copy_from_user`, and only then assumes it initialised; a fault returns early through `?` ([`src/usercopy/value.rs:29-46`](../../src/usercopy/value.rs#L29-L46 "assume_init")). `write_user_value` makes the same alignment check and copies the `size_of::<T>()` bytes of the value out with `copy_to_user` ([`src/usercopy/value.rs:49-59`](../../src/usercopy/value.rs#L49-L59 "write_user_value")). An alignment of 1 byte is never misaligned ([`src/usercopy/value.rs:61-64`](../../src/usercopy/value.rs#L61-L64 "misaligned")).

Callers include the signal call of a foreign process, which reads a word array ([`src/process/foreign/signal_call.rs:51`](../../src/process/foreign/signal_call.rs#L51 "read_user_value")), and the peer pin, which reads a surface descriptor ([`src/process/foreign/peer_pin.rs:58`](../../src/process/foreign/peer_pin.rs#L58 "read_user_value")).

## Strings

`read_user_string` reads at most `MAX_STRING_LEN`, 4096 bytes ([`src/usercopy/string.rs:24`](../../src/usercopy/string.rs#L24 "MAX_STRING_LEN")). The length it scans is the smallest of the caller maximum, that ceiling and the room left below `USER_SPACE_END` ([`src/usercopy/string.rs:30-32`](../../src/usercopy/string.rs#L30-L32 "safe_len")). A zero length returns an empty string after the range check. Otherwise it scans with interrupts masked, keeps the bytes before the terminator, and fails with `InvalidUtf8` if they are not UTF-8 ([`src/usercopy/string.rs:33-39`](../../src/usercopy/string.rs#L33-L39 "InvalidUtf8")).

`scan_until_nul` walks one page at a time: it translates the address for reading, reads at most the bytes left in that page with volatile loads through the directmap, and returns the count at the first zero byte ([`src/usercopy/string_scan.rs:24-50`](../../src/usercopy/string_scan.rs#L24-L50 "scan_until_nul")). No terminator within the scanned length is `NotTerminated` ([`src/usercopy/string_scan.rs:51`](../../src/usercopy/string_scan.rs#L51 "NotTerminated")).

## The buffer of a copy

`take_buffer` returns an empty vector with room for the length asked, by `try_reserve_exact`, or `SizeTooLarge` when the heap cannot give it. The kernel allocation failure handler halts the machine, so a length a caller chose must not reach an allocation that cannot fail ([`src/usercopy/buffer.rs:24-32`](../../src/usercopy/buffer.rs#L24-L32 "try_reserve_exact")). `read_user_bytes`, capped at 16 MiB, takes its buffer this way ([`src/usercopy/bytes.rs:25`](../../src/usercopy/bytes.rs#L25 "MAX_USER_COPY_SIZE"), [`src/usercopy/bytes.rs:42`](../../src/usercopy/bytes.rs#L42 "take_buffer")).

## The page walk

The rest of the tree reaches the walk only through `translate_read` and `translate_write` ([`src/usercopy/walk/mod.rs:28-29`](../../src/usercopy/walk/mod.rs#L28-L29 "translate_read")). The walk runs on the table the CPU is using: the active root, masked to its address bits ([`src/usercopy/walk/root.rs:28-34`](../../src/usercopy/walk/root.rs#L28-L34 "active_page_table_root")). A root of 0 or not 4 KiB aligned is `PageTableCorrupt` ([`src/usercopy/walk/levels.rs:30-36`](../../src/usercopy/walk/levels.rs#L30-L36 "PageTableCorrupt")).

`walk` indexes four levels with the address bits from 39, 30, 21 and 12 up, 9 bits each ([`src/usercopy/walk/levels.rs:38-55`](../../src/usercopy/walk/levels.rs#L38-L55 "walk"), [`src/usercopy/walk/step.rs:24`](../../src/usercopy/walk/step.rs#L24 "IDX")). A block entry at level 3 is a 1 GiB leaf and at level 2 a 2 MiB leaf; otherwise the level 1 entry is a 4 KiB leaf ([`src/usercopy/walk/step.rs:25-30`](../../src/usercopy/walk/step.rs#L25-L30 "PAGE_1G_SIZE")).

| Step | Refusal | Where |
|---|---|---|
| A table page must lie in the directmap: its 4096 bytes end at or below `DIRECTMAP_SIZE` | `PageTableCorrupt` | [`src/usercopy/walk/bounds.rs:25-31`](../../src/usercopy/walk/bounds.rs#L25-L31 "TABLE_BYTES") |
| The entry must be present; it is read volatile at an index masked to 0 to 511 | `PageNotMapped` | [`src/usercopy/walk/step.rs:33-39`](../../src/usercopy/walk/step.rs#L33-L39 "PageNotMapped"), [`src/usercopy/walk/step.rs:59-66`](../../src/usercopy/walk/step.rs#L59-L66 "read_volatile") |
| A table entry must grant user access to the levels below | `PageNotUser` | [`src/usercopy/walk/step.rs:42-47`](../../src/usercopy/walk/step.rs#L42-L47 "table_grants_user") |
| A leaf frame must fit the directmap | `PageTableCorrupt` | [`src/usercopy/walk/bounds.rs:50-56`](../../src/usercopy/walk/bounds.rs#L50-L56 "fits") |
| A leaf frame must be RAM of the boot map, not a device or firmware window | `NotMemory` | [`src/usercopy/walk/bounds.rs:42-48`](../../src/usercopy/walk/bounds.rs#L42-L48 "covers_ram") |

Every leaf, block or 4 KiB, is built inside a call to `leaf_in_directmap` ([`src/usercopy/walk/step.rs:50-57`](../../src/usercopy/walk/step.rs#L50-L57 "leaf_in_directmap"), [`src/usercopy/walk/levels.rs:49-54`](../../src/usercopy/walk/levels.rs#L49-L54 "leaf_in_directmap")). A `UserLeaf` carries the raw entry, the frame base, the offset of the address in the leaf and the leaf size, and `bytes_remaining_in_page` is size minus offset ([`src/usercopy/walk/leaf.rs:22-34`](../../src/usercopy/walk/leaf.rs#L22-L34 "bytes_remaining_in_page")). `translate_read` then needs the user bit on the leaf, and `translate_write` also the writable bit ([`src/usercopy/walk/access.rs:29-46`](../../src/usercopy/walk/access.rs#L29-L46 "PageNotWritable")).

## Errors

Every address and page error maps to -14, `NoProcessContext` to -3, `SizeTooLarge` to -12, `InvalidUtf8` to -22 and `NotTerminated` to -36 ([`src/usercopy/error.rs:58-77`](../../src/usercopy/error.rs#L58-L77 "NotTerminated")).

## Tests

`kernel_proofs` mounts `error.rs`, `policy.rs`, `value_rules.rs` and, for tests, `buffer.rs` ([`userland/kernel_proofs/src/usercopy/mod.rs:18-33`](../../userland/kernel_proofs/src/usercopy/mod.rs#L18-L33 "value_rules.rs")). Its buffer tests check that a length the heap can give comes back empty with room for all of it, that one no heap can give is refused, and that `read_user_bytes` takes its buffer fallibly ([`userland/kernel_proofs/src/user_buffer_tests.rs:39-65`](../../userland/kernel_proofs/src/user_buffer_tests.rs#L39-L65 "read_user_bytes_takes_its_buffer_fallibly")). A source test reads `bounds.rs`, `step.rs` and `levels.rs` and checks that every leaf they build goes through `leaf_in_directmap` and is refused when RAM does not cover it ([`userland/kernel_proofs/src/usable_runs/tests.rs:76-91`](../../userland/kernel_proofs/src/usable_runs/tests.rs#L76-L91 "the_usercopy_walk_refuses_a_leaf_that_is_not_ram")).

`value_rules.rs` is also mounted by `acpi_replay_proofs`, `seal_proofs` and the `city_sense` layout test, so the kernel records they include compile against the same `plain!` ([`userland/acpi_replay_proofs/src/lib.rs:17`](../../userland/acpi_replay_proofs/src/lib.rs#L17 "value_rules.rs"), [`userland/seal_proofs/src/lib.rs:32`](../../userland/seal_proofs/src/lib.rs#L32 "value_rules.rs"), [`userland/city_sense/tests/layout.rs:30`](../../userland/city_sense/tests/layout.rs#L30 "value_rules.rs")).

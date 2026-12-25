# Capsule blobs

This page covers how the kernel reads capsule pieces that are linked into it rather than compiled in, and the bounds check every such piece passes before a slice of it exists; part of [The kernel](README.md).

## What it is for

A capsule built into the image has four pieces the kernel holds: its ELF, its ID certificate, its signed manifest and its STARK trailer. The enrolled set root is one more piece. By default each is compiled in with `include_bytes!` ([`src/kernel_core/capsule_piece.rs:17-22`](../../src/kernel_core/capsule_piece.rs#L17-L22 "include_bytes")). With the `nonos-capsule-blobs` Cargo feature each is linked in from its own object instead, so a capsule change relinks the kernel and does not recompile it. The feature is off by default ([`Cargo.toml:52-58`](../../Cargo.toml#L52-L58 "nonos-capsule-blobs")), and the module exists only with it ([`src/kernel_core/mod.rs:21-22`](../../src/kernel_core/mod.rs#L21-L22 "capsule_blobs")).

## Where the pieces sit

The link places each piece in its own input section `.nonos.capsule.<stem>.<piece>`, between the symbols `__nonos_capsule_<stem>_<piece>_start` and `_end`, and the run of them between `__nonos_capsules_start` and `__nonos_capsules_end` ([`src/kernel_core/capsule_blobs/mod.rs:17-23`](../../src/kernel_core/capsule_blobs/mod.rs#L17-L23 "__nonos_capsules_start")). The linker script puts that run at the end of `.rodata`, sorted by name, with `PROVIDE` for the two bounds, so a kernel that references no piece links as before ([`linker.ld:44-50`](../../linker.ld#L44-L50 "__nonos_capsules_start")).

`tools/nonos-capsule-blobs make` writes the objects: for each shipped capsule and the set root, one object per piece holding the bytes of its file in the section and between the symbols above. It refuses an empty piece and a set root of any length but 32 bytes ([`tools/nonos-capsule-blobs:17-36`](../../tools/nonos-capsule-blobs#L17-L36 "make")).

## API

| Item | What it is |
|---|---|
| `capsule_link!(stem, piece)` | a `&'static Blob` over the two link symbols of one piece ([`src/kernel_core/capsule_blobs/link.rs:21-36`](../../src/kernel_core/capsule_blobs/link.rs#L21-L36 "capsule_link")) |
| `Blob` | the start and end address of one piece and the name a refusal prints ([`src/kernel_core/capsule_blobs/blob.rs:30-34`](../../src/kernel_core/capsule_blobs/blob.rs#L30-L34 "Blob")) |
| `Blob::bytes` | the bytes of the piece, once `span` accepts its bounds ([`src/kernel_core/capsule_blobs/blob.rs:48-63`](../../src/kernel_core/capsule_blobs/blob.rs#L48-L63 "bytes")) |
| `span(start, end, lo, hi)` | the length of a piece, or a `BlobFault` ([`src/kernel_core/capsule_blobs/span.rs:38-49`](../../src/kernel_core/capsule_blobs/span.rs#L38-L49 "span")) |

`capsule_link!` declares the two symbols as strong undefined extern statics named with `concat!`, so a kernel linked without a piece fails to link and names it ([`src/kernel_core/capsule_blobs/link.rs:24-29`](../../src/kernel_core/capsule_blobs/link.rs#L24-L29 "link_name")). The name of the `Blob` is `"<stem> <piece>"` ([`src/kernel_core/capsule_blobs/link.rs:30-34`](../../src/kernel_core/capsule_blobs/link.rs#L30-L34 "Blob")). `Blob` derefs to `[u8]` through `bytes`, so code that used the compiled-in `&[u8]` reads a linked piece the same way ([`src/kernel_core/capsule_blobs/blob.rs:66-72`](../../src/kernel_core/capsule_blobs/blob.rs#L66-L72 "Deref")). `Blob` is `Sync`: it holds two addresses into a read-only section and a name, and nothing is written through them ([`src/kernel_core/capsule_blobs/blob.rs:36-38`](../../src/kernel_core/capsule_blobs/blob.rs#L36-L38 "Sync")).

## Who calls it

`capsule_piece.rs` makes `Piece` a `&'static [u8]` without the feature and a `&'static Blob` with it ([`src/kernel_core/capsule_piece.rs:24-29`](../../src/kernel_core/capsule_piece.rs#L24-L29 "Piece")). Its macros pick the form:

- `capsule_elf!` is `include_bytes!` of the built ELF, or `capsule_link!(stem, "elf")` ([`src/kernel_core/capsule_piece.rs:43-47`](../../src/kernel_core/capsule_piece.rs#L43-L47 "capsule_elf")).
- `capsule_trust!` is the sealed trust file, or `capsule_link!(stem, piece)` for `nonos_id_cert`, `manifest` and `zk_trailer` ([`src/kernel_core/capsule_piece.rs:61-65`](../../src/kernel_core/capsule_piece.rs#L61-L65 "capsule_trust")).
- The tool capsule table links its ELF the same way ([`src/userspace/tool_capsules/embed_macro.rs:19-20`](../../src/userspace/tool_capsules/embed_macro.rs#L19-L20 "capsule_link")).
- The enrolled set root is read from its piece, and a piece of any length but 32 bytes is no root, so every capsule is refused ([`src/security/capsule_attest/policy_root.rs:33-40`](../../src/security/capsule_attest/policy_root.rs#L33-L40 "zk_capsule_policy_root")).

## The bounds check

`span` takes the four addresses and reads no memory, so it is the whole check ([`src/kernel_core/capsule_blobs/span.rs:17-22`](../../src/kernel_core/capsule_blobs/span.rs#L17-L22 "span")). It refuses, in this order:

| Fault | When |
|---|---|
| `Reversed` | the end of the piece lies before its start |
| `Outside` | the section bounds are reversed, or any byte of the piece lies outside `lo..hi` |
| `Empty` | start equals end: a capsule piece is never empty |

Otherwise it answers `end - start` ([`src/kernel_core/capsule_blobs/span.rs:25-49`](../../src/kernel_core/capsule_blobs/span.rs#L25-L49 "BlobFault")). It is a `const fn`.

## Order of operations in a read

1. Code reads a piece through `Deref` or `bytes`.
2. `bytes` takes the addresses of `__nonos_capsules_start` and `__nonos_capsules_end` ([`src/kernel_core/capsule_blobs/blob.rs:24-27`](../../src/kernel_core/capsule_blobs/blob.rs#L24-L27 "__nonos_capsules_start")) and calls `span` with the two symbols of the piece ([`src/kernel_core/capsule_blobs/blob.rs:49-51`](../../src/kernel_core/capsule_blobs/blob.rs#L49-L51 "span")).
3. On `Ok(len)` it builds the slice with `from_raw_parts`. The run lies in the read-only `PT_LOAD` of the kernel, mapped for its lifetime and never written ([`src/kernel_core/capsule_blobs/blob.rs:52-58`](../../src/kernel_core/capsule_blobs/blob.rs#L52-L58 "from_raw_parts")).
4. On a fault it panics with `capsule piece <name> is not in .nonos.capsules` and the fault ([`src/kernel_core/capsule_blobs/blob.rs:59-61`](../../src/kernel_core/capsule_blobs/blob.rs#L59-L61 "panic")).

## Failure behaviour

A missing piece is a link error, never a run-time one. A piece whose symbols fail `span` means the linked image itself is corrupt, so it is a boot stop through the panic path, not a refusal a caller handles ([`src/kernel_core/capsule_blobs/blob.rs:45-47`](../../src/kernel_core/capsule_blobs/blob.rs#L45-L47 "boot stop")).

## Build checks

`tools/nonos-capsule-blobs check` reads every listed piece back out of the linked kernel by its symbols and fails, naming it, unless its bytes equal the file, it lies inside the capsules run in a read-only `PT_LOAD`, and no two pieces overlap ([`tools/nonos-capsule-blobs:32-37`](../../tools/nonos-capsule-blobs#L32-L37 "check")). The Nix `kernelLink` derivation replays the recorded kernel link with one object per piece and runs that check; with `drop` it leaves one piece out and succeeds only if the link fails naming it ([`tools/nix/image.nix:253-258`](../../tools/nix/image.nix#L253-L258 "kernelLink")). The targets are `kernel-blobs`, `default-blobs` and `kernel-blobs-drop-test` ([`tools/nix/default.nix:94-101`](../../tools/nix/default.nix#L94-L101 "kernel-blobs")).

## Tests

`userland/kernel_proofs/src/capsule_blobs` mounts `span.rs` by `#[path]` ([`userland/kernel_proofs/src/capsule_blobs/mod.rs:21-22`](../../userland/kernel_proofs/src/capsule_blobs/mod.rs#L21-L22 "span")). Its `tests.rs` holds a piece inside the section to its length, refuses a reversed piece, an empty piece, any byte outside the section and a section with reversed bounds, and runs the check in const context ([`userland/kernel_proofs/src/capsule_blobs/tests.rs:27`](../../userland/kernel_proofs/src/capsule_blobs/tests.rs#L27 "a_blob_inside_the_section_is_its_length"), [`userland/kernel_proofs/src/capsule_blobs/tests.rs:62`](../../userland/kernel_proofs/src/capsule_blobs/tests.rs#L62 "the_check_runs_in_const_context")). `tools/nonos_capsule_blobs_tests` holds the tool, run by the Nix checks ([`tools/nix/checks.nix:388`](../../tools/nix/checks.nix#L388 "nonos_capsule_blobs_tests")).

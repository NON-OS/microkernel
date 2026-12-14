# app_image_proofs

Host proofs for installing an app image on the device. The image files of [`capsule_linux`](../capsule_linux) (`src/linux/install/image/`) are mounted by `#[path]`, held to the vector the pack tool writes (`tools/nonos_linux_pack/image_vector.py`), and decompressed with the xz decoder of the device ([`Cargo.toml:5`](Cargo.toml#L5 "capsule_linux"), [`src/install/image/mod.rs:19`](src/install/image/mod.rs#L19 "assemble")). They show that an image installs member by member, that a changed byte anywhere is refused, and that the fetch never takes the fast route unless asked. Linux programs on NONOS are described in [Linux programs](../../docs/using/linux-programs.md). 35 tests pass, 2 are ignored by default.

## What it holds

| Path | Holds |
|---|---|
| [`src/install/`](src/install/mod.rs) | the installer files an image install reads, by path |
| [`src/install/image/`](src/install/image/mod.rs) | the pure files of `install/image/`: assemble, route pick, scheduler and the rest |
| [`src/tests/`](src/tests/mod.rs) | the tests below |

## What it proves

| File | Property |
|---|---|
| [`vector_tests.rs`](src/tests/vector_tests.rs) | the pack tool vector installs member by member; a changed byte anywhere is refused; a member whose stream is not its tar is refused; each chunk is read once ([`vector_tests.rs:73`](src/tests/vector_tests.rs#L73 "a_changed_byte_anywhere_is_refused")) |
| [`sched_tests.rs`](src/tests/sched_tests.rs) | at most four streams; only missing chunks are asked for; the chunk of a broken stream goes to another; no chunk is in flight twice ([`sched_tests.rs:90`](src/tests/sched_tests.rs#L90 "no_chunk_is_ever_in_flight_twice")) |
| [`route_tests.rs`](src/tests/route_tests.rs) | the default route is the mixnet; only a build that carries the fast route, with the word of the person, takes it ([`route_tests.rs:25`](src/tests/route_tests.rs#L25 "the_default_is_the_mixnet")) |
| [`span_tests.rs`](src/tests/span_tests.rs) | a chunk reply is taken only when it is exactly the range asked; a 200 only for the whole object ([`span_tests.rs:47`](src/tests/span_tests.rs#L47 "a_200_is_taken_only_for_the_whole_object")) |
| [`placed_tests.rs`](src/tests/placed_tests.rs) | the record of what was placed reads back for its own pin only and is refused whole when malformed ([`placed_tests.rs:39`](src/tests/placed_tests.rs#L39 "a_malformed_record_is_refused_whole")) |
| [`prune_tests.rs`](src/tests/prune_tests.rs) | the cache drops least recently used first, never an installed app image or the one just used ([`prune_tests.rs:37`](src/tests/prune_tests.rs#L37 "an_installed_apps_image_and_the_one_just_used_are_never_dropped")) |
| [`room_tests.rs`](src/tests/room_tests.rs) | the largest member the pack tool cuts, 128 MiB, fits the heap of the install role; one at the bound of the format is refused up front ([`room_tests.rs:44`](src/tests/room_tests.rs#L44 "a_member_at_the_formats_bound_does_not_fit_and_is_refused_up_front")) |
| [`bound_tests.rs`](src/tests/bound_tests.rs) | the member carrying a program is the one whose last copy of a file is an ELF of exactly those bytes ([`bound_tests.rs:36`](src/tests/bound_tests.rs#L36 "only_the_last_copy_of_a_name_and_only_an_elf_counts")) |
| [`named_tests.rs`](src/tests/named_tests.rs) | which listings install from an image, and mirror paths as the pin in hex ([`named_tests.rs:34`](src/tests/named_tests.rs#L34 "the_paths_are_the_pin_in_hex")) |

Two tests are `#[ignore]`: a re-install check and a real image named by `NONOS_APP_IMAGE` ([`real_image.rs:22`](src/tests/real_image.rs#L22 "NONOS_APP_IMAGE"), [`placed_tests.rs:82`](src/tests/placed_tests.rs#L82 "ignore")).

## Run it

```sh
cargo test --manifest-path userland/app_image_proofs/Cargo.toml
NONOS_APP_IMAGE=/path/to/pin.image cargo test --release --manifest-path userland/app_image_proofs/Cargo.toml -- --ignored --nocapture
nix build .#checks.x86_64-linux.proofs-app_image_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 35 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- No network: chunk replies are built in the tests, and the mixnet itself is not exercised.
- The real-image test runs only when an image is supplied; the committed vector stands in for it.

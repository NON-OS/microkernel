# capsule_tide_proofs

Host tests for the parts of `capsule_tide`, the `engine.tide` inference capsule, that make no system call [`userland/capsule_tide_proofs/Cargo.toml:17-18`](Cargo.toml#L17-L18 "The proofs of capsule_tide"): its names, stats line and heap sizes, the blocks its direct reads cover and check, which requests it serves a fitted model, and the heap and keeping of each class [`userland/capsule_tide_proofs/src/lib.rs:16-19`](src/lib.rs#L16-L19 "//! the names of capsule_tide"). The capsule files are mounted by `#[path]`; the worker crew, the catalogue and the kernels come from the `tide_engine` crate the capsule links, as a dependency [`userland/capsule_tide_proofs/Cargo.toml:34`](Cargo.toml#L34 "tide_engine = ").

## What it compiles

| Source | How | Holds |
|---|---|---|
| `capsule_tide/src/text.rs`, `sizing.rs`, `shares.rs`, `hwcap_words.rs`, `host/keep.rs` | `#[path]` [`userland/capsule_tide_proofs/src/lib.rs:33`](src/lib.rs#L33 "hwcap_words.rs"), [`userland/capsule_tide_proofs/src/lib.rs:37`](src/lib.rs#L37 "host/keep.rs"), [`userland/capsule_tide_proofs/src/lib.rs:41-43`](src/lib.rs#L41-L43 "src/shares.rs"), [`userland/capsule_tide_proofs/src/lib.rs:47`](src/lib.rs#L47 "src/text.rs") | volume names, the `[TIDE]` lines, heap sizes, hwcap words, keeping |
| `capsule_tide/src/direct/blocks.rs`, `checked.rs`, `ready.rs`, `source.rs` | `#[path]` [`userland/capsule_tide_proofs/src/lib.rs:25-27`](src/lib.rs#L25-L27 "direct/blocks.rs"), [`userland/capsule_tide_proofs/src/lib.rs:39`](src/lib.rs#L39 "direct/ready.rs"), [`userland/capsule_tide_proofs/src/lib.rs:45`](src/lib.rs#L45 "direct/source.rs") | the direct reader and its checks |
| `capsule_tide/src/drive/model.rs` | `#[path]` [`userland/capsule_tide_proofs/src/lib.rs:29`](src/lib.rs#L29 "drive/model.rs") | the signed models drive |
| `capsule_tide/src/fitted/rule.rs` | `#[path]` [`userland/capsule_tide_proofs/src/lib.rs:31`](src/lib.rs#L31 "fitted/rule.rs") | the fitted-model rule |
| `tide_engine::pool` | dependency [`userland/capsule_tide_proofs/src/crew_tests.rs:24`](src/crew_tests.rs#L24 "use tide_engine::pool") | the crew, its park and the width search |
| `nonos_pkg_drive` with `testing` | dependency [`userland/capsule_tide_proofs/Cargo.toml:37`](Cargo.toml#L37 "nonos_pkg_drive = ") | a throwaway anchor and an in-memory device for packed test images |
| `capsule_tide/Capsule.mk` | `include_str!` [`userland/capsule_tide_proofs/src/offline_tests.rs:20`](src/offline_tests.rs#L20 "const MANIFEST") | the signed manifest |

## What the tests hold

| Module | Properties |
|---|---|
| `tests.rs` | every model file and sleeping cache has a volume name; the stats line reads back; a refused class heap steps down in eighths to half, in whole MiB; heaps follow free memory; the workers line [`userland/capsule_tide_proofs/src/tests.rs:31-83`](src/tests.rs#L31-L83 "fn every_model_file_and_sleeping_cache_has_a_volume_name") |
| `tier_tests.rs` | every class heap fits its free memory; a model the class names is kept as it says; a streamed model whose two largest units overflow its window is refused [`userland/capsule_tide_proofs/src/tier_tests.rs:29-67`](src/tier_tests.rs#L29-L67 "fn every_class_heap_fits_its_free_memory") |
| `fitted_tests.rs` | a fitted model is served only when named, allowed and fitting; every other request gets the full model; the fitted file is named by its digest [`userland/capsule_tide_proofs/src/fitted_tests.rs:36-62`](src/fitted_tests.rs#L36-L62 "fn a_fitted_model_named_allowed_and_fitting_is_served") |
| `direct_tests.rs` | the blocks of a read hold every byte asked and nothing past the file; the blocks of a file tile it in whole 512-byte sectors but the last [`userland/capsule_tide_proofs/src/direct_tests.rs:23`](src/direct_tests.rs#L23 "const SECTOR"), [`userland/capsule_tide_proofs/src/direct_tests.rs:30-45`](src/direct_tests.rs#L30-L45 "fn a_file_s_blocks_tile_it") |
| `direct_checked_tests.rs` | a file that is its catalogue entry reads back byte for byte; one that is not is refused at open; a byte changed after open fails its block and no other; a refused fill passes the kernel errno on [`userland/capsule_tide_proofs/src/direct_checked_tests.rs:70-112`](src/direct_checked_tests.rs#L70-L112 "fn a_file_reads_back_byte_for_byte_at_any_offset") |
| `direct_checked_tick_tests.rs` | the open check ticks every run up to the whole file [`userland/capsule_tide_proofs/src/direct_checked_tick_tests.rs:27`](src/direct_checked_tick_tests.rs#L27 "fn the_check_ticks_every_run_up_to_the_whole_file") |
| `direct_ready_tests.rs` | EAGAIN is asked again while the wait allows; a wait that says no, or another errno, is a refusal [`userland/capsule_tide_proofs/src/direct_ready_tests.rs:66-76`](src/direct_ready_tests.rs#L66-L76 "fn a_disk_not_ready_yet_is_asked_again") |
| `drive_tests.rs` | parts found by the digests the catalogue pins read back byte for byte; a part missing or at another length is not used; a changed chunk fails as a digest mismatch; an unsigned header is refused; no device read asks for more than 32 KiB [`userland/capsule_tide_proofs/src/drive_tests.rs:58-114`](src/drive_tests.rs#L58-L114 "fn every_part_reads_back_byte_for_byte") |
| `drive_refused_tests.rs` | without `DriveModels` the drive is not found and nothing is read; the drive is asked for only with it held [`userland/capsule_tide_proofs/src/drive_refused_tests.rs:40-50`](src/drive_refused_tests.rs#L40-L50 "fn without_drive_models") |
| `offline_tests.rs` | the manifest holds no Network right and names no network service among its IPC peers [`userland/capsule_tide_proofs/src/offline_tests.rs:35-41`](src/offline_tests.rs#L35-L41 "fn engine_tide_holds_no_network_right") |
| `hwcap_words_tests.rs` | hwcap words are read only from a whole start header; ArmDot and ArmSme come from exactly their bits [`userland/capsule_tide_proofs/src/hwcap_words_tests.rs:28-58`](src/hwcap_words_tests.rs#L28-L58 "fn a_whole_header_gives_its_words") |
| `crew_tests.rs` | on host threads with 64 KiB stacks, every chunk runs once and gives what one thread gives; a job inside a job runs in place; the sixteen-row tile kernels fit a worker stack [`userland/capsule_tide_proofs/src/crew_tests.rs:28`](src/crew_tests.rs#L28 "const STACK"), [`userland/capsule_tide_proofs/src/crew_tests.rs:52-84`](src/crew_tests.rs#L52-L84 "fn every_chunk_once_round_after_round") |
| `crew_late_tests.rs` | a round ends without workers that have not woken, and a late worker runs nothing from a closed round [`userland/capsule_tide_proofs/src/crew_late_tests.rs:51-65`](src/crew_late_tests.rs#L51-L65 "fn a_round_ends_without_workers") |
| `crew_wake_tests.rs` | a wake is asked only while a worker sleeps [`userland/capsule_tide_proofs/src/crew_wake_tests.rs:60-102`](src/crew_wake_tests.rs#L60-L102 "fn rounds_with_no_worker_asleep_ask_no_wake") |
| `crew_tally_tests.rs` | the counts and the text of the `[TIDE-POOL]` line [`userland/capsule_tide_proofs/src/crew_tally_tests.rs:59-100`](src/crew_tally_tests.rs#L59-L100 "fn rounds_run_by_the_poster_alone") |
| `tune_tests.rs`, `crew_tune_tests.rs`, `crew_tune_rest_tests.rs` | the width search tries every halving, holds the fastest and the widest of equals; costly workers rest until a new search; a host with no clock keeps every worker [`userland/capsule_tide_proofs/src/tune_tests.rs:38-67`](src/tune_tests.rs#L38-L67 "fn a_search_tries_every_halving_of_the_threads"), [`userland/capsule_tide_proofs/src/crew_tune_tests.rs:71-97`](src/crew_tune_tests.rs#L71-L97 "fn costly_workers_are_left_out"), [`userland/capsule_tide_proofs/src/crew_tune_rest_tests.rs:27-56`](src/crew_tune_rest_tests.rs#L27-L56 "fn a_round_takes_no_worker_beyond_its_width") |

The crew tests park workers three ways: by spinning ([`userland/capsule_tide_proofs/src/crew_tests.rs:30`](src/crew_tests.rs#L30 "struct Spin")), on a futex-like park with a tick clock ([`userland/capsule_tide_proofs/src/crew_bed.rs:16`](src/crew_bed.rs#L16 "//! A crew on a park that sleeps as a futex does")), and behind a gate that holds sleepers to model late workers ([`userland/capsule_tide_proofs/src/crew_gate.rs:16`](src/crew_gate.rs#L16 "//! A park for crew tests")).

What the capsule runs beyond these, opening split models, the owning runners and the service, belongs to the engine and is proven in `tide_engine_proofs`.

## Run it

```sh
cd userland/capsule_tide_proofs && cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_tide_proofs -L
```

`nix flake check` runs it as `proofs-capsule_tide_proofs`: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). The lane runs `cargo test --release` with overflow checks on [`tools/nix/checks.nix:149`](../../tools/nix/checks.nix#L149 "cargo test --frozen --release --config"), then clippy with `-D warnings` over all targets [`tools/nix/checks.nix:110`](../../tools/nix/checks.nix#L110 "cargo clippy --frozen --release --all-targets").

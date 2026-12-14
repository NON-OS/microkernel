# blk_client_proofs

Host proofs for `nonos_blk_client`, the client every disk user speaks to the block drivers through. Its files are mounted by `#[path]`, and its per-driver table is held to the protocol constants of the AHCI, NVMe and virtio-blk drivers, read from their own sources, so a driver that renumbers an op or changes its magic or header fails here rather than receiving a write where a capacity query was meant ([`src/lib.rs:17`](src/lib.rs#L17 "nonos_blk_client"), [`src/drivers/mod.rs:17`](src/drivers/mod.rs#L17 "protocol")). `scripts/check_blk_wire.py` holds the same table to every named driver without a build ([`src/lib.rs:21`](src/lib.rs#L21 "check_blk_wire")). Storage drivers are described in [storage](../../docs/drivers/storage). 28 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the client files by path: chunks, driver table, error, geometry, identity, medium, span, status text, transfer, units, word |
| [`src/wire/`](src/wire/mod.rs) | the client wire as it ships, minus the kernel call |
| [`src/drivers/`](src/drivers/mod.rs) | ops, header and endpoint of `capsule_driver_ahci`, `capsule_driver_nvme`, `capsule_driver_virtio_blk` |
| [`src/tests/disk.rs`](src/tests/disk.rs) | an in-memory disk of 4096-byte blocks that checks every request as the NVMe driver does |

## What it proves

| File | Property |
|---|---|
| [`table_tests.rs`](src/tests/table_tests.rs) | each row of the client table is the one the driver itself defines; no two drivers share a service name or magic ([`table_tests.rs:63`](src/tests/table_tests.rs#L63 "no_two_drivers_share_a_service_name_or_a_magic_off_the_block_wire")) |
| [`decode_tests.rs`](src/tests/decode_tests.rs), [`hostile_tests.rs`](src/tests/hostile_tests.rs) | a good reply hands back its payload whole; any reply decodes or is refused and never reaches past what was received ([`hostile_tests.rs:32`](src/tests/hostile_tests.rs#L32 "any_reply_decodes_or_is_refused_and_never_reaches_past_what_was_received")) |
| [`span_tests.rs`](src/tests/span_tests.rs) | 512-byte sectors become whole 4096-byte blocks; the last sector of a 4Kn disk is written alone; a refused edge read writes nothing ([`span_tests.rs:51`](src/tests/span_tests.rs#L51 "a_refused_edge_read_writes_nothing")) |
| [`units_tests.rs`](src/tests/units_tests.rs), [`units_walk_tests.rs`](src/tests/units_walk_tests.rs) | every disk behind an IDE or SCSI host is offered; gaps are left out; a silent driver is asked once ([`units_walk_tests.rs:41`](src/tests/units_walk_tests.rs#L41 "a_driver_that_does_not_answer_is_asked_once")) |
| [`word_one_tests.rs`](src/tests/word_one_tests.rs) | a confirm word chooses a disk only when exactly one answers to it (NKA-2026-134) ([`word_one_tests.rs:54`](src/tests/word_one_tests.rs#L54 "two_serials_that_end_alike_choose_neither")) |
| [`instance_names_tests.rs`](src/tests/instance_names_tests.rs), [`wire_names_tests.rs`](src/tests/wire_names_tests.rs) | each virtio-blk instance name and each IDE and SCSI name is one a capsule declares ([`wire_names_tests.rs:43`](src/tests/wire_names_tests.rs#L43 "each_ide_and_scsi_name_is_a_capsules_handle_and_each_handle_is_asked")) |
| [`status_tests.rs`](src/tests/status_tests.rs) | a request virtio-blk gave up on answers `E_TIMEDOUT`, and every status is named in words ([`status_tests.rs:27`](src/tests/status_tests.rs#L27 "a_request_virtio_blk_gave_up_on_answers_the_errno_the_other_drivers_send")) |
| [`vmd_ids_tests.rs`](src/tests/vmd_ids_tests.rs) | every Intel VMD id the kernel knows is in the disk list ([`vmd_ids_tests.rs:12`](src/tests/vmd_ids_tests.rs#L12 "every_vmd_the_kernel_knows_is_named_in_the_disk_list")) |

## Run it

```sh
cargo test --manifest-path userland/blk_client_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-blk_client_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 28 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The IPC call itself is a kernel primitive and is not mounted ([`src/wire/mod.rs:17`](src/wire/mod.rs#L17 "kernel")).
- `scripts/check_blk_wire.py` holds only the first name of each IDE and SCSI driver; the full set is held only when this crate builds ([`wire_names_tests.rs:19`](src/tests/wire_names_tests.rs#L19 "first")).
- No real disk is touched; the disk is in memory.

# pvscsi_proofs

Host proofs for the VMware PVSCSI storage driver. The driver files of [`capsule_driver_pvscsi`](../capsule_driver_pvscsi/README.md) and the shared `nonos_scsi_serve` files are the shipping source, mounted by `#[path]` ([`lib.rs:23`](src/lib.rs#L23 "adapter")); only the libc under them is [the shim](libc_shim/README.md), and the adapter is a model. No other crate depends on it; the flake runs it as `proofs-pvscsi_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`lib.rs`](src/lib.rs#L39 "say") | mounts the driver (`adapter`, `constants`, `discover`, `hba`, `moved`, `regs`, `wait`) and the serve crate (`say`, `server`, `units`, `wire`) |
| [`model.rs`](src/model.rs#L80 "adapter") | a PVSCSI adapter after the QEMU device: commands with data words, `SETUP_RINGS`, and each doorbell walking the request ring and answering on the completion ring from `nonos_scsi` simulated units ([`model.rs:23`](src/model.rs#L23 "sim")) |
| [`tests/util.rs`](src/tests/util.rs#L52 "up") | an adapter with the driver up on it, and hand-built requests |
| [`tests/bring_up.rs`](src/tests/bring_up.rs#L32 "reset_interrupts_masked_then_one_page_rings"), [`tests/io.rs`](src/tests/io.rs#L28 "a_read_carries_its_buffer_sense_and_lun_and_rings_the_rw_doorbell"), [`tests/moved.rs`](src/tests/moved.rs#L27 "a_normal_completion_moved_everything_whatever_its_length_says") | the tests |

## What it proves

| Property | Test |
|---|---|
| Reset leaves interrupts masked, then the rings are one page; refused or odd-sized rings are refusals | [`bring_up.rs:32`](src/tests/bring_up.rs#L32 "reset_interrupts_masked_then_one_page_rings"), [`:48`](src/tests/bring_up.rs#L48 "rings_refused_or_sized_otherwise_are_refusals") |
| The scan asks all 64 targets and numbers units by target then LUN | [`bring_up.rs:59`](src/tests/bring_up.rs#L59 "the_scan_asks_all_64_targets_and_numbers_by_target_then_lun") |
| Discovery takes the first 32 KiB memory BAR, and the window reads nothing past its end | [`bring_up.rs:88`](src/tests/bring_up.rs#L88 "discovery_takes_the_first_memory_bar_of_32_kib"), [`:100`](src/tests/bring_up.rs#L100 "the_window_reads_nothing_past_its_end") |
| A read carries buffer, sense and LUN and rings the read/write doorbell; other commands ring the other | [`io.rs:28`](src/tests/io.rs#L28 "a_read_carries_its_buffer_sense_and_lun_and_rings_the_rw_doorbell"), [`:46`](src/tests/io.rs#L46 "a_write_goes_to_the_device_and_others_ring_the_non_rw_doorbell") |
| A grant that starts as garbage still carries clean descriptors; each request has its own context and the rings wrap | [`io.rs:59`](src/tests/io.rs#L59 "a_grant_that_starts_as_garbage_still_carries_clean_descriptors"), [`:78`](src/tests/io.rs#L78 "every_request_has_its_own_context_and_the_rings_wrap") |
| Host statuses, sense data and short transfers come back to the caller | [`io.rs:103`](src/tests/io.rs#L103 "host_statuses"), [`:122`](src/tests/io.rs#L122 "sense_and_a_short_transfer_come_back") |
| A request never completed resets the adapter and the next works once; an adapter that does not take its rings back is given up | [`io.rs:135`](src/tests/io.rs#L135 "a_request_never_completed_resets_the_adapter_and_the_next_works_once"), [`:149`](src/tests/io.rs#L149 "an_adapter_that_does_not_take_its_rings_back_is_given_up_on") |
| A completion reports zero data length, so a normal one moved everything and a short one is told by `BTSTAT_DATARUN` | [`moved.rs:27`](src/tests/moved.rs#L27 "a_normal_completion_moved_everything_whatever_its_length_says"), [`:36`](src/tests/moved.rs#L36 "a_short_transfer_leaves_what_its_length_does_not_cover"), [`:47`](src/tests/moved.rs#L47 "the_faults_are_told_apart") |

## Run it

```sh
cargo test --manifest-path userland/pvscsi_proofs/Cargo.toml
```

Run on 2026-12-14: 17 passed, 0 failed.

## Limits

- The adapter is a model written after the QEMU device, not VMware hardware; interrupt delivery and real DMA are outside it.
- See [storage drivers](../../docs/drivers/storage/README.md) for where the driver stands.

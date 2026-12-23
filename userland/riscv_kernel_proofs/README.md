# riscv_kernel_proofs

Host proofs for the riscv64 kernel pieces: the saved kernel `Context` run on riscv64, the frame allocator span, the delivery of a device interrupt to a capsule, and the FENCE choices, entry path and boot stops read from source ([`Cargo.toml:4`](Cargo.toml#L4 "riscv64")). The kernel `context/kernel.rs` assembles only for riscv64, so its two run tests exist only under `qemu-riscv64` ([`lib.rs:22`](src/lib.rs#L22 "context_tests")); the rest run on any host. Its users are the flake check `proofs-riscv_kernel_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")) and the riscv64 job of [`ci-every-arch-proofs.yml`](../../.github/workflows/ci-every-arch-proofs.yml#L62 "riscv_kernel_proofs").

## What it holds

| File | Role |
|---|---|
| [`lib.rs`](src/lib.rs#L16 "memory_span") | mounts `arch/riscv64/context/kernel.rs` (riscv64 only) and `boot/memory_span.rs` |
| [`source.rs`](src/source.rs#L4 "code") | kernel source with comments removed, and an in-order marker check |
| [`context_tests.rs`](src/context_tests.rs#L25 "a_restore_returns_from_the_save_a_second_time") | save and restore, run |
| [`span_tests.rs`](src/span_tests.rs#L11 "virt_ram_starts_past_the_image") | the allocator span, run on the host |
| [`hardware/mod.rs`](src/hardware/mod.rs#L6 "broker"), [`handlers.rs`](src/handlers.rs#L4 "external.rs") | the riscv64 interrupt broker of the kernel and the trap path that feeds it |
| [`plic.rs`](src/plic.rs#L3 "completed") | a model PLIC of two harts that sends a source once until it is completed |
| [`irq_tests.rs`](src/irq_tests.rs#L17 "a_source_is_masked_before_its_interrupt_is_counted") | deliveries and their acknowledges, run on the host |
| [`boot_tests.rs`](src/boot_tests.rs#L8 "every_reserved_range_is_kept_from_the_tree"), [`fence_tests.rs`](src/fence_tests.rs#L11 "block_barriers_order_what_they_say"), [`layout_tests.rs`](src/layout_tests.rs#L22 "save_and_restore_cover_the_fields_at_their_offsets"), [`stop_tests.rs`](src/stop_tests.rs#L10 "pmp_is_left_to_the_firmware") | source-text checks |

## What it proves

| Property | Test |
|---|---|
| A restore returns from the save a second time, with every callee-saved register stored in field order | [`context_tests.rs:25`](src/context_tests.rs#L25 "a_restore_returns_from_the_save_a_second_time"), [`:33`](src/context_tests.rs#L33 "every_callee_saved_register_is_stored_in_field_order") |
| Save and restore cover the fields at their offsets; the entry takes the shared path, which hands riscv64 its boot memory | [`layout_tests.rs:22`](src/layout_tests.rs#L22 "save_and_restore_cover_the_fields_at_their_offsets"), [`:34`](src/layout_tests.rs#L34 "the_entry_takes_the_shared_path"), [`:48`](src/layout_tests.rs#L48 "the_shared_kernel_hands_riscv64_its_boot_memory") |
| The span is RAM aligned inward and never holds a frame of the image | [`span_tests.rs:27`](src/span_tests.rs#L27 "inward_refuses_what_is_too_small_or_wraps"), [`:35`](src/span_tests.rs#L35 "no_layout_puts_an_image_frame_in_the_span") |
| A device interrupt is masked before the count its driver polls moves, and the acknowledge opens it | [`irq_tests.rs:17`](src/irq_tests.rs#L17 "a_source_is_masked_before_its_interrupt_is_counted") |
| A source comes once more after each acknowledge | [`irq_tests.rs:34`](src/irq_tests.rs#L34 "a_source_is_sent_again_after_each_acknowledge") |
| A source let go of on one hart while another has claimed it is closed there, and its next holder is served | [`release_tests.rs:19`](src/release_tests.rs#L19 "a_source_let_go_of_while_it_is_claimed_is_closed_and_said_once"), [`:33`](src/release_tests.rs#L33 "the_next_holder_is_sent_the_interrupt_the_last_one_left") |
| Every reserved range of the tree is kept from the allocator; an unreadable tree stops the boot; the image is mapped by section | [`boot_tests.rs:8`](src/boot_tests.rs#L8 "every_reserved_range_is_kept_from_the_tree"), [`:32`](src/boot_tests.rs#L32 "a_tree_that_cannot_be_read_stops_the_boot"), [`:47`](src/boot_tests.rs#L47 "the_image_is_mapped_by_section") |
| Each MMIO barrier names the FENCE sets its contract needs; every arch has a backend | [`fence_tests.rs:11`](src/fence_tests.rs#L11 "block_barriers_order_what_they_say"), [`:27`](src/fence_tests.rs#L27 "an_acquire_read_fences_after_and_a_release_write_before"), [`:34`](src/fence_tests.rs#L34 "every_arch_has_a_backend") |
| PMP is left to the firmware; the console waits a bounded time; the VM layer adopts the boot root undecoded; a device that does not start stops the boot by name | [`stop_tests.rs:10`](src/stop_tests.rs#L10 "pmp_is_left_to_the_firmware"), [`:17`](src/stop_tests.rs#L17 "the_console_waits_a_bounded_time"), [`:24`](src/stop_tests.rs#L24 "the_vm_layer_adopts_the_boot_root_undecoded"), [`:37`](src/stop_tests.rs#L37 "a_device_that_does_not_start_stops_the_boot_by_name") |

## Run it

```sh
cargo test --manifest-path userland/riscv_kernel_proofs/Cargo.toml
```

Run on 2026-12-23 on an x86_64 host: 21 passed, 0 failed. The two `context_tests` need `--target riscv64gc-unknown-linux-gnu` under `qemu-riscv64` and were not run here.

## Limits

- Most tests read source text; they do not boot riscv64.
- PMP setup is not done by the kernel at all. See [riscv64](../../docs/architectures/riscv64.md).

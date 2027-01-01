# The internal SSD: the ANS controller

This page is for someone changing how NØNOS drives the SSD of an Apple
machine: the ANS coprocessor, the NVMe controller in front of it, and the SART
that bounds its DMA. The code is held by a model of the machine and has not
run on an M5. Nothing in the kernel calls it, so no boot touches the
controller, and the names the M5 gives its SART and its ANS are both refused.

## What can be asked of the SSD

The SSD holds macOS, and its namespaces 2 and 3 belong to the Secure Enclave.
The driver can say four commands, each a value of [`Opcode`](../../src/arch/aarch64/apple/ans_entry.rs#L35 "Opcode"):

| Command | Namespace | When |
|---|---|---|
| Identify, CNS 0 | 1 | once, at the start |
| Create I/O Completion Queue | none | once, at the start |
| Create I/O Submission Queue | none | once, at the start |
| Read, one or two blocks of 4096 bytes | 1 | once live |

There is no value for a write, a flush, a trim, a format, a feature or a
firmware command, nor for a namespace but the first ([`Nsid`](../../src/arch/aarch64/apple/ans_entry.rs#L65 "Nsid")). A
read is made only by [`Namespace::read`](../../src/arch/aarch64/apple/ans_read.rs#L31 "read"), when each of its blocks is inside the
namespace, and the ring asks again as it sends ([`submit`](../../src/arch/aarch64/apple/ans_send.rs#L45 "admits")).

## The parts

| File | What it does |
|---|---|
| [`sart.rs`](../../src/arch/aarch64/apple/sart.rs#L27 "Sart"), `sart_layout.rs`, `sart_slot.rs`, `sart_error.rs` | Ranges allowed and taken back in the SART; an entry of the firmware is never written, and each write is read back |
| [`sart_memory.rs`](../../src/arch/aarch64/apple/sart_memory.rs#L38 "SartMemory") | The memory RTKit asks for, through the SART |
| [`ans_command.rs`](../../src/arch/aarch64/apple/ans_command.rs#L53 "Admin"), `ans_entry.rs`, `ans_buffer.rs`, `ans_namespace.rs`, `ans_read.rs` | The commands there are, their bytes, and the Identify page |
| [`ans_queue.rs`](../../src/arch/aarch64/apple/ans_queue.rs#L37 "Queues"), `ans_queue_types.rs`, `ans_send.rs`, `ans_cursor.rs`, `ans_tags.rs` | The admin and the I/O ring, one TCB for each tag |
| [`ans_start.rs`](../../src/arch/aarch64/apple/ans_start.rs#L40 "Ans"), `ans_start_types.rs`, `ans_step.rs`, `ans_up.rs`, `ans_up_admin.rs`, `ans_live.rs`, `ans_undo.rs` | The start, the life and the stop, as steps with a time each |
| [`ans_sectors.rs:34`](../../src/arch/aarch64/apple/ans_sectors.rs#L34 "Sectors"), `ans_sectors_types.rs` | The SSD in 512-byte sectors, the unit of the block layer: up to eight reads out at once, each waited for |
| [`ans_again.rs:38`](../../src/arch/aarch64/apple/ans_again.rs#L38 "again") | A new start after a stop that left nothing behind, as a wake needs |
| [`ans_regs.rs`](../../src/arch/aarch64/apple/ans_regs.rs#L119 "AnsPort") | The registers, the chips driven, and the trait a window would implement; no window does |

A read in sectors fails alone on a bad block; a fault of the rings or a read
past 5 s takes the controller down. The memory reads fill is zeroed before
each, so a drive that says done and wrote nothing gives zeros ([`send`](../../src/arch/aarch64/apple/ans_sectors.rs#L204 "ZEROS")).

## Memory a device could still reach

- A buffer belongs to its command until the NVMMU has dropped the TCB of its
  tag; the TCB is then cleared in memory, and only then does the buffer come
  back ([`take`](../../src/arch/aarch64/apple/ans_queue.rs#L95 "TCB_INVAL")).
- A completion for a tag that is not out, of the other ring or out of range, a
  TCB that stays, or a command past its deadline stops both rings for good
  ([`Fault`](../../src/arch/aarch64/apple/ans_queue_types.rs#L65 "Fault")). There is no abort: the controller is taken down whole.
- The rings and the buffers of reads still out come back, once the
  controller was enabled, only if it was seen to go off and its firmware then went to sleep
  ([`release`](../../src/arch/aarch64/apple/ans_undo.rs#L127 "asleep")). After a crash they are kept for good.
- A range leaves the SART before its memory is freed, and a range that would
  not leave keeps its memory ([`stop`](../../src/arch/aarch64/apple/sart_memory.rs#L57 "stop")).
- A stop that kept nothing allows a new start. Reads cut off by the stop are
  over then: the reset clears them, as `apple_nvme_reset_work` of Linux relies
  on ([`again`](../../src/arch/aarch64/apple/ans_again.rs#L38 "fn again")).

## Where the facts come from

Offsets, layouts and order are those of Linux and m1n1 for older chips: the
`apple.c` of the NVMe host and the `sart.c` of the Apple SoC drivers in
AsahiLinux/linux at 8488d50bbc52, and `nvme.c`, `sart.c` and `rtkit.c` in
AsahiLinux/m1n1 at 1c6e5d8914. Neither names the t8142 of the M5.

| Fact | Known for | On the M5 |
|---|---|---|
| SART versions 0, 2 and 3 | t8015, t8103, t6000 | `sart,coastguard`: refused before a register is read ([what is known of it](sart.md); [`select`](../../src/arch/aarch64/apple/sart_layout.rs#L62 "coastguard")) |
| Linear queue, NVMMU and TCB offsets | t8103 to t8132 | not known: its ANS is refused ([`select`](../../src/arch/aarch64/apple/ans_regs.rs#L106 "Unknown")) |
| I/O ring registers at 0x1200 to 0x1210 | t8132 | not known |
| The register that says a TCB was not dropped | 0x28120 in Linux, 0x29120 in m1n1 | not known, and the two sources differ |
| The window of the controller | entry 9 of `reg` in m1n1 for t8132, entry 3 before | not known |

A first read on an M5 needs a source for each row, the windows and reset
behind `AnsPort`, the nodes in the kernel tree, and a caller.

## What is shown

| Property | Shown by |
|---|---|
| Each entry and TCB, by plain numbers | [`ans_entry_tests.rs`](../../userland/apple_proofs/src/ans_entry_tests.rs#L49 "a_read_names") |
| The bounds of every read, and every Identify page | [`ans_read_tests.rs`](../../userland/apple_proofs/src/ans_read_tests.rs#L69 "a_read_goes_out"); fuzz target [`ans_read`](../../userland/apple_proofs/fuzz/fuzz_targets/ans_read.rs#L23 "fuzz_target") |
| Completions that lie, repeat, come late or never | [`ans_queue_tests.rs`](../../userland/apple_proofs/src/ans_queue_tests.rs#L57 "a_completion_the_controller"), [`ans_ring_tests.rs`](../../userland/apple_proofs/src/ans_ring_tests.rs#L14 "a_thousand"); fuzz target [`ans_queue`](../../userland/apple_proofs/fuzz/fuzz_targets/ans_queue.rs#L83 "fuzz_target") |
| The register order of Linux, less one Set Features | [`ans_start_tests.rs`](../../userland/apple_proofs/src/ans_start_tests.rs#L48 "each_chip") |
| A fault at each step, a crash with a read out, a clock that stands still | [`ans_stop_tests.rs`](../../userland/apple_proofs/src/ans_stop_tests.rs#L24 "a_fault_at"); fuzz target [`ans_start`](../../userland/apple_proofs/fuzz/fuzz_targets/ans_start.rs#L39 "fuzz_target") |
| Each block read stays on an SSD of any size and holds the sectors asked for, for every request | Kani: [`ans_sectors_kani.rs`](../../userland/apple_proofs/src/ans_sectors_kani.rs#L9 "a_cut_is_on_the_ssd") |
| Any run of sectors, out of order too; a run not wholly on the disk sends nothing | [`ans_sectors_tests.rs:48`](../../userland/apple_proofs/src/ans_sectors_tests.rs#L48 "any_run_of_sectors_is_the_run_on_the_disk") |
| A bad block, a drive that lies, falls silent or crashes under a read | [`ans_sectors_fault_tests.rs:47`](../../userland/apple_proofs/src/ans_sectors_fault_tests.rs#L47 "a_silent_drive_is_taken_down_in_time"); fuzz target [`ans_sectors`](../../userland/apple_proofs/fuzz/fuzz_targets/ans_sectors.rs#L43 "fuzz_target") |
| The partition reader of the kernel finds NONOS through it, and never on an SSD lost at a read | [`by_table_ans.rs:100`](../../userland/partition_table_proofs/src/tests/by_table_ans.rs#L100 "a_disk_is_the_same_through_the_controller") |
| Stopped and started again, the same disk is read and no more memory held; never after an end that kept memory | [`ans_again_tests.rs:21`](../../userland/apple_proofs/src/ans_again_tests.rs#L21 "a_disk_stopped_and_started_reads_as_before") |
| The SART layouts, and registers that do not take a write | [`sart_tests.rs`](../../userland/apple_proofs/src/sart_tests.rs#L15 "each_layout"); fuzz target [`sart`](../../userland/apple_proofs/fuzz/fuzz_targets/sart.rs#L32 "fuzz_target") |

The model is written from the same sources as the driver. A fact both have
wrong is not found by it.

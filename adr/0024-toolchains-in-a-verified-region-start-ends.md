# ADR 0024, start ends: a killed caller, the hashes claim, the end of a run

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built. The steps
named here are those of the
[route](0024-toolchains-in-a-verified-region-start-route.md).

## What a killed caller leaves

Steps 1 to 10 do not yield. From step 14 the records sit in the entry, and
the hashes, the chunk and the bounce sit in the scratch, frames of the run.
A thread killed at a yield parks; orphan drops its records and the drain
frees its run, as for any staged load.

One residue stays. A disk read is a block call that yields
([`src/hardware/block_device/read.rs:48`](../src/hardware/block_device/read.rs#L48 "read_kept")), and
each block transport allocates before it does. A read with no heap would
move those buffers into ones the caller owns, in every backend; that is a
later record. The residue is bounded instead, per backend, from the code:

| Backend | Held across the yields of one read | Most |
|---|---|---|
| every one | the name of the target ([`src/services/lifecycle/transport/round_trip.rs:44`](../src/services/lifecycle/transport/round_trip.rs#L44 "format!")) and the encoded frame of a read request | under 128 bytes |
| ahci | a body of 12 bytes ([`read_blocks.rs:38`](../src/hardware/ahci_capsule/client/read_blocks.rs#L38 "with_capacity(12)")) | the frame |
| virtio | a body of 12 bytes ([`read_blocks.rs:43`](../src/hardware/virtio_blk_capsule/client/read_blocks.rs#L43 "RW_HEADER_LEN")) | the frame |
| nvme | a body of 12 bytes ([`native.rs:40`](../src/hardware/nvme_capsule/client/native.rs#L40 "with_capacity(12)")) and one block of an end of the range ([`read_blocks.rs:57`](../src/hardware/nvme_capsule/client/read_blocks.rs#L57 "vec!")) | 4 KiB and the frame |
| wire | the frame ([`transport.rs:36`](../src/hardware/block_device/wire/transport.rs#L36 "encode_request")) and one block of an end ([`read.rs:59`](../src/hardware/block_device/wire/read.rs#L59 "vec!")) | 4 KiB and the frame |
| usb | a header that reserves room for the data too ([`io.rs:48`](../src/hardware/usb_msc_capsule/io.rs#L48 "12 + bytes")), 12 bytes and 32 KiB for a step of `fetch` | 32 KiB today |

S6 sizes the USB read header at 12 bytes, as the other backends size
theirs; a write keeps its room for the data. Then `READ_HELD_MAX` is 8 KiB
for every row, with the rounding of the allocator, and a host proof of S6
holds each of the five rows to it. Beside that, the reply a killed caller
never took stays in the reply inbox of its backend until the next call on
that inbox drains it ([`src/services/lifecycle/transport/round_trip.rs:43`](../src/services/lifecycle/transport/round_trip.rs#L43 "try_dequeue_existing")):
at most one a reply inbox, up to the 32 KiB of a step and its header,
never one a kill. The waiter mark of the inbox is replaced by the next wait
on it ([`waiter.rs:34`](../src/ipc/nonos_inbox/waiter.rs#L34 "insert")).

How many kills leave a residue: one at most a stage, as a stage reads one
chunk at a time. A root start dies with its Terminal, which the person
ends. A chain whose stage is orphaned is spent for the whole chain, in one
cell all its runs share, and stages no more
([chain](0024-toolchains-in-a-verified-region-start-chain.md#the-route-entry)):
however many threads a run kills, one orphan a chain. S10 asserts this:
after 100 kills at the hash read and 100 at stage yields, heap free bytes
are within 200 times `READ_HELD_MAX`, and one stale reply an inbox, of the
start, and the `[STAGE] idle` line returns to its free count.

## The hashes claim

Step 13 claims the chunk hashes of an unread bundle for the calling thread.
`Book::claim` refuses every other caller, and the same one, while it reads
([`book.rs:62`](../src/fs/toolchains/book.rs#L62 "Reading(p)")), and the
read of today gives the claim back on a failed fetch alone
([`serve.rs:65`](../src/fs/toolchains/serve.rs#L65 "release")). So the
route keeps the claim in its call state from step 13, and `finish`, step
20, gives it back on every return that did not settle the hashes. A thread
killed in between gives it back at its death
([`forget.rs:41`](../src/process/exit/forget.rs#L41 "forget_claims")).

## The run ends with its starter

`spawn_staged_start` carries the stdio routes and a `Start` with its tool
or chain part, where `spawn_staged` fixes both
([`image_start.rs:57`](../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L57 "Start { tool: None")).
The run takes no child place: its parent is `AttestedParent(pid, None)`.

1. The process block of the run gains `ends_with`, the process id, the
   tgid, of its starter, so a start made by any thread of the Terminal
   names the Terminal. It is written into the new block before the block
   is shared, under no lock.
2. `add_under` adds the block only while the process `ends_with` names is
   live, read in the write hold of the table
   ([`access.rs:38`](../src/process/core/table/access.rs#L38 "add_under")).
3. Teardown writes the zombie state
   ([`teardown.rs:66`](../src/process/exit/teardown.rs#L66 "Zombie")), then
   lists what it ends ([`teardown.rs:101`](../src/process/exit/teardown.rs#L101 "tool_children::list")).
   `list` keeps its rule that the dying block is a leader, drops its early
   return for a block that is no tool
   ([`tool_children.rs:35`](../src/process/exit/tool_children.rs#L35 "!tool")),
   and adds `PROCESS_TABLE.ended_with(pid)`, which selects under the table
   lock the blocks whose `ends_with` is the pid, by that field, never by
   the parent link of `get_children_of`
   ([`access.rs:94`](../src/process/core/table/access.rs#L94 "get_children_of")).
   A tool still gets its children by parent link, as today. `end`, which
   skips a child whose parent link is not the dying pid
   ([`tool_children.rs:51`](../src/process/exit/tool_children.rs#L51 "parent_pid() != tool")),
   also ends a child whose `ends_with` is that pid.
4. Install holds the state lock of the block across its enqueue: it reads
   that the block is neither claimed by a teardown nor a zombie or
   terminated, and puts it on the run queue, in that one hold; else
   `SpawnError::Killed`, ESRCH. Teardown writes the zombie state under the
   same lock and takes the pid off the run queue after it, so a teardown
   either comes first and the run is never queued, or comes after and takes
   it off. The block is marked Ready inside the same hold, by no helper
   that locks the state again. This replaces the check of today, which asks
   only that the pid is in the table
   ([`tool_finish.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L45 "Killed")).
5. Install writes the `RUNS` record of the stdin rule
   ([`src/userspace/tool_capsules/run.rs:82`](../src/userspace/tool_capsules/run.rs#L82 "runs::record"))
   after `add_under` returns and before the queue, with no table lock held,
   so a kill in `finish` cannot lose it.

So either `add_under` sees the zombie and the start is EPERM, or the run is
in the table before `ended_with` is read and ends with its starter. The
orders of locks are that of `add_under` today, the table and then the state
of the starter, and that the enqueue adds, the state of the block and then
`PID_RUN_QUEUE`
([`run_queue.rs:39`](../src/process/scheduler/dispatch/run_queue.rs#L39 "PID_RUN_QUEUE"));
`RUNS` is never taken inside either. None is left to pid 1.

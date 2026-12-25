# NVMe: namespaces, queues, memory and timeouts

This page covers the namespaces and formats the driver accepts, its queues
and transfer sizes, the host memory buffer, and its timeouts.

## Namespaces and formats

One namespace is served per controller: the first active NSID the list names. It gets an I/O queue only when all of these hold ([`userland/capsule_driver_nvme/src/nvm/geometry/check.rs:31-70`](../../../userland/capsule_driver_nvme/src/nvm/geometry/check.rs#L31-L70 "check"), `NamespaceGeometry::check`):

- the controller reports a namespace and its size is not 0;
- FLBAS selects a format the namespace has;
- that format carries no metadata;
- its block size is 512 or 4096 bytes;
- the controller MDTS lets one command move at least one block.

Otherwise the controller is given back and the driver leaves with `EXIT_EMPTY`, so the boot disk walk passes over it ([`userland/capsule_driver_nvme/src/main.rs:71-75`](../../../userland/capsule_driver_nvme/src/main.rs#L71-L75 "EXIT_EMPTY"), `EXIT_EMPTY`). A namespace lost while it is served takes the I/O queue with it, and read and write requests then answer `E_NODEV` ([`userland/capsule_driver_nvme/src/server/handlers/read.rs:27-30`](../../../userland/capsule_driver_nvme/src/server/handlers/read.rs#L27-L30 "E_NODEV"), `E_NODEV`). The kernel addresses 512-byte sectors and maps them onto a 4096-byte namespace itself; see [Storage drivers](README-disks.md#sector-sizes).

## Queues and transfer sizes

- The admin queue has 64 entries ([`userland/capsule_driver_nvme/src/admin/queue/constants.rs:19`](../../../userland/capsule_driver_nvme/src/admin/queue/constants.rs#L19 "ADMIN_ENTRIES"), `ADMIN_ENTRIES`).
- There is one I/O submission and completion queue pair, queue id 1, with 8 entries each ([`userland/capsule_driver_nvme/src/nvm/constants.rs:19-20`](../../../userland/capsule_driver_nvme/src/nvm/constants.rs#L19-L20 "IO_QID"), `IO_QID`, `IO_ENTRIES`). Before creating it the driver asks for exactly one pair with SET FEATURES Number of Queues, and carries on when the controller refuses ([`userland/capsule_driver_nvme/src/setup/hmb/queues.rs:29-43`](../../../userland/capsule_driver_nvme/src/setup/hmb/queues.rs#L29-L43 "number_of_queues"), `number_of_queues`). A controller whose CAP.MQES allows fewer than 8 entries is refused as `QueueTooShallow` before the pair is mapped or created (`userland/capsule_driver_nvme/src/nvm/setup.rs`, `bring_up`).
- One command moves at most 64 sectors of 512 bytes, the 32 KiB data buffer ([`userland/capsule_driver_nvme/src/nvm/constants.rs:23-25`](../../../userland/capsule_driver_nvme/src/nvm/constants.rs#L23-L25 "MAX_SECTORS"), `MAX_SECTORS`, `DATA_BYTES`). A smaller MDTS lowers that, and MDTS 0 means the whole buffer ([`userland/capsule_driver_nvme/src/nvm/geometry/transfer.rs:19-35`](../../../userland/capsule_driver_nvme/src/nvm/geometry/transfer.rs#L19-L35 "DATA_BYTES"), `max_transfer_bytes`).
- A transfer of more than two 4 KiB pages uses a PRP list ([`userland/capsule_driver_nvme/src/nvm/prp.rs:27-42`](../../../userland/capsule_driver_nvme/src/nvm/prp.rs#L27-L42 "build_prp"), `build_prp`).
- Every queue, PRP list, data buffer and host memory buffer piece is one broker DMA grant, taken only when it is as long as asked and starts on a page on both sides; any other grant is given straight back as `DmaGrantShort`, which fails the attempt for a queue or buffer and ends the host memory buffer at the pieces already mapped (`userland/capsule_driver_nvme/src/dma/region.rs`, `DmaRegion::map`).
- The client of the kernel cuts larger requests into commands of that size ([`src/hardware/nvme_capsule/client/write_blocks.rs:52-57`](../../../src/hardware/nvme_capsule/client/write_blocks.rs#L52-L57 "chunks"), `chunks`).

## Host memory buffer

A DRAM-less SSD keeps its mapping tables in host memory when the host offers some. The driver offers what Identify Controller asks for ([`userland/capsule_driver_nvme/src/admin/hmb/ask.rs:22-31`](../../../userland/capsule_driver_nvme/src/admin/hmb/ask.rs#L22-L31 "HmbAsk"), `HmbAsk`):

- the preferred size up to 64 MiB, raised to the minimum of the controller when that is larger, and never more than 128 MiB ([`userland/capsule_driver_nvme/src/admin/hmb/plan.rs:25-28`](../../../userland/capsule_driver_nvme/src/admin/hmb/plan.rs#L25-L28 "BUDGET_PAGES"), `BUDGET_PAGES`, `CEILING_PAGES`);
- in pieces of at most 4 MiB, each one broker DMA map, and at most 256 pieces, as many as one 4 KiB page of descriptors names ([`userland/capsule_driver_nvme/src/admin/hmb/plan.rs:29-32`](../../../userland/capsule_driver_nvme/src/admin/hmb/plan.rs#L29-L32 "MAX_CHUNK_PAGES"), `MAX_CHUNK_PAGES`, `MAX_DESCRIPTORS`);
- nothing when the controller asks for none, needs more than 128 MiB, or wants pieces larger than 4 MiB ([`userland/capsule_driver_nvme/src/admin/hmb/plan.rs:29-35`](../../../userland/capsule_driver_nvme/src/admin/hmb/plan.rs#L29-L35 "MAX_CHUNK_PAGES"), `plan`).

SET FEATURES Host Memory Buffer gets 30 s, because a controller may copy its tables into the buffer before it answers ([`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:26-30`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L26-L30 "ENABLE_TIMEOUT_MS"), `ENABLE_TIMEOUT_MS`). A controller that refuses the buffer is served without one. A controller that never answers fails the attempt, and it is disabled before the memory is unmapped, because only a disable takes the buffer back ([`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:26-44`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L26-L44 "ENABLE_TIMEOUT_MS"), `after_disable`). The same holds when the SMART health log gets no answer right after the buffer was given ([`userland/capsule_driver_nvme/src/setup/sequence/served.rs:53-64`](../../../userland/capsule_driver_nvme/src/setup/sequence/served.rs#L53-L64 "hmb_given"), `hmb_given`). Once an attempt that asked for the queue count and the buffer has failed, no later attempt asks for either ([`userland/capsule_driver_nvme/src/setup/hmb/extras.rs:24-39`](../../../userland/capsule_driver_nvme/src/setup/hmb/extras.rs#L24-L39 "EXTRAS_FAILED"), `EXTRAS_FAILED`).

## Timeouts

| Wait | Limit | Where |
|---|---|---|
| Ready after CC.EN, and disabled after a reset | CAP.TO times 500 ms, at least 5 s, at most 127.5 s | `ready_timeout_ms` in [`userland/capsule_driver_nvme/src/admin/ready_step.rs:32-51`](../../../userland/capsule_driver_nvme/src/admin/ready_step.rs#L32-L51 "ready_timeout_ms") |
| An admin command | 5 s | `COMPLETION_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/queue/constants.rs:25`](../../../userland/capsule_driver_nvme/src/admin/queue/constants.rs#L25 "COMPLETION_TIMEOUT_MS") |
| SET FEATURES Number of Queues | 5 s | `QUEUES_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:28-29`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L28-L29 "QUEUES_TIMEOUT_MS") |
| SET FEATURES Host Memory Buffer | 30 s | `ENABLE_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:26-30`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L26-L30 "ENABLE_TIMEOUT_MS") |
| A read, write or flush | 30 s | `COMPLETION_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/nvm/constants.rs:29-32`](../../../userland/capsule_driver_nvme/src/nvm/constants.rs#L29-L32 "COMPLETION_TIMEOUT_MS") |

A completion wait reads the clock once every 1024 polls, so the loop makes no system call per poll ([`userland/capsule_driver_nvme/src/admin/completion_wait.rs:27-29`](../../../userland/capsule_driver_nvme/src/admin/completion_wait.rs#L27-L29 "DEADLINE_CHECK_SPINS"), `DEADLINE_CHECK_SPINS`). A command that completes within those polls never sleeps; past them the wait of an admin command idles a millisecond before each look at the clock, and an I/O wait parks on its MSI-X vector or yields (`userland/capsule_driver_nvme/src/admin/queue/wait_ms.rs`, `userland/capsule_driver_nvme/src/nvm/park.rs`). The CSTS waits, for ready, for disabled, before the reset clears CC.EN and for shutdown, idle a millisecond after every read that says wait, so a controller that takes all of CAP.TO costs wakeups, not a core (`userland/capsule_driver_nvme/src/clock/mod.rs`, `idle`). A CSTS that reads all ones, a device gone from the bus, ends a wait at once, and CSTS.CFS ends the enable wait ([`userland/capsule_driver_nvme/src/admin/ready_step.rs:62-75`](../../../userland/capsule_driver_nvme/src/admin/ready_step.rs#L62-L75 "ready_step"), `ready_step`). A completion entry is taken only when its phase tag, queue id and command id all match the command, and any other entry is consumed while the wait goes on ([`userland/capsule_driver_nvme/src/admin/completion_wait.rs:24-68`](../../../userland/capsule_driver_nvme/src/admin/completion_wait.rs#L24-L68 "DEADLINE_CHECK_SPINS"), `wait_for_completion`). A read or write whose wait ran out is waited out before the data buffer is used again, so a late completion cannot land under the next request ([`userland/capsule_driver_nvme/src/nvm/wait.rs:64-76`](../../../userland/capsule_driver_nvme/src/nvm/wait.rs#L64-L76 "settle"), `settle`).

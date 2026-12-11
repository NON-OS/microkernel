# NVMe

What the NVMe capsule `driver.nvme0` does with an NVMe SSD, where its limits are, and how it was verified.

## What it drives

`driver.nvme0` takes any PCI function of class 01h, subclass 08h, prog-if 02h whose BAR0 is a memory BAR of at least 16 KiB ([`userland/capsule_driver_nvme/src/discover/pci_match.rs:27-38`](../../../userland/capsule_driver_nvme/src/discover/pci_match.rs#L27-L38 "is_nvme"), `is_nvme`, `has_register_bar`). There is no vendor list: every NVMe controller matches by its class.

The [capsule](../../overview/glossary-boot-root-record.md#capsule) considers up to four controllers ([`userland/capsule_driver_nvme/src/discover/found.rs:21-22`](../../../userland/capsule_driver_nvme/src/discover/found.rs#L21-L22 "MAX_CONTROLLERS"), `MAX_CONTROLLERS`). An Intel Optane memory cache module, 8086:2522, is tried after every other controller, because it caches another disk and holds no file system of its own ([`userland/capsule_driver_nvme/src/discover/rank.rs:29-34`](../../../userland/capsule_driver_nvme/src/discover/rank.rs#L29-L34 "CACHE_ONLY"), `CACHE_ONLY`).

One capsule serves one controller: the first disk whose namespace gets an I/O queue. A disk that failed to come up is retried before a cache module or an empty namespace is served instead, since it may be the internal SSD, slow after an unclean shutdown ([`userland/capsule_driver_nvme/src/discover/choice.rs:56-73`](../../../userland/capsule_driver_nvme/src/discover/choice.rs#L56-L73 "choose"), `choose`). A controller that is not chosen is disabled and released.

## Bring-up

```mermaid
flowchart TD
    Claim[claim and map BAR0] --> Reset[reset, CC.EN to 0]
    Reset --> Enable[admin queue, then CC.EN to 1]
    Enable --> Identify[Identify Controller]
    Identify --> Extras[Number of Queues and host memory buffer]
    Extras --> Namespace[Identify Namespace]
    Namespace --> Health[SMART health log]
    Health --> Queue[one I/O queue pair]
    Queue --> Serve[serve block requests]
```

The capsule claims the function through the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker), turns on Memory Space, Bus Master and Interrupt Disable, maps BAR0 and asks for one MSI-X vector (`userland/capsule_driver_nvme/src/setup/sequence/bring_up.rs:33-42`, `bring_up`). It refuses a controller whose CAP or VS register reads 0 ([`userland/capsule_driver_nvme/src/controller/info/is_nvme_register_block.rs:21-24`](../../../userland/capsule_driver_nvme/src/controller/info/is_nvme_register_block.rs#L21-L24 "is_nvme_register_block"), `is_nvme_register_block`). It also refuses one whose doorbell stride would put a doorbell past the part of BAR0 the broker mapped ([`userland/capsule_driver_nvme/src/controller/info/doorbells_fit.rs:29-36`](../../../userland/capsule_driver_nvme/src/controller/info/doorbells_fit.rs#L29-L36 "doorbells_fit"), `doorbells_fit`).

It then resets the controller (CC.EN to 0), programs the admin queue, and enables it with the CC that `cc_value` computes from CAP alone ([`userland/capsule_driver_nvme/src/admin/cc_value.rs:33-47`](../../../userland/capsule_driver_nvme/src/admin/cc_value.rs#L33-L47 "cc_value")): the NVM command set, round robin arbitration, 64-byte submission and 16-byte completion entries, and CC.MPS at MPSMIN. A controller whose CAP.CSS lacks the NVM command set is refused as `NoNvmCommandSet`. One whose smallest memory page is larger than the 4 KiB the driver builds its queues and PRPs in is refused as `UnsupportedPageSize` (`DRIVER_PAGE_SHIFT`, `userland/capsule_driver_nvme/src/constants/page.rs`). After the enable it sends Identify Controller, then SET FEATURES Number of Queues and the host memory buffer, then Identify Namespace, reads the SMART health log and creates one I/O queue pair ([`userland/capsule_driver_nvme/src/setup/sequence/after_enable.rs:29-55`](../../../userland/capsule_driver_nvme/src/setup/sequence/after_enable.rs#L29-L55 "after_enable"), `after_enable`). Only then does it serve block requests. A drive that refuses the SMART health log leaves a zeroed snapshot and is served all the same ([`userland/capsule_driver_nvme/src/setup/sequence/served.rs:54-65`](../../../userland/capsule_driver_nvme/src/setup/sequence/served.rs#L54-L65 "unread"), `SmartHealth::unread`).

Every completion is polled; the I/O waits park on the interrupt between rounds of polling, and yield instead when none is bound. MSI-X is asked for but not needed: a refused bind leaves a zero grant ([`userland/capsule_driver_nvme/src/setup/irq.rs:21-33`](../../../userland/capsule_driver_nvme/src/setup/irq.rs#L21-L33 "bind"), `bind`), and `enable` then sets INTMS so the pin and MSI interrupts of the controller stay masked ([`userland/capsule_driver_nvme/src/setup/device.rs:58-66`](../../../userland/capsule_driver_nvme/src/setup/device.rs#L58-L66 "enable"), `enable`).

## NVMe versions

A controller whose VS register reads 0 is refused at bring-up. Past that, the version matters in one place: the active namespace list, Identify CNS 02h, is asked only of a controller that reports NVMe 1.1 or later, since NVMe 1.0 has no such list, and otherwise NSID 1 is used ([`userland/capsule_driver_nvme/src/admin/active_ns.rs:54-58`](../../../userland/capsule_driver_nvme/src/admin/active_ns.rs#L54-L58 "lists_active_namespaces"), `lists_active_namespaces`, `FALLBACK_NSID`). A controller that refuses the list is served through NSID 1 as well ([`userland/capsule_driver_nvme/src/setup/namespace.rs:54-58`](../../../userland/capsule_driver_nvme/src/setup/namespace.rs#L54-L58 "FALLBACK_NSID"), `list_refused`).

## Namespaces and formats

One namespace is served per controller: the first active NSID the list names. It gets an I/O queue only when all of these hold ([`userland/capsule_driver_nvme/src/nvm/geometry/check.rs:31-70`](../../../userland/capsule_driver_nvme/src/nvm/geometry/check.rs#L31-L70 "check"), `NamespaceGeometry::check`):

- the controller reports a namespace and its size is not 0;
- FLBAS selects a format the namespace has;
- that format carries no metadata;
- its block size is 512 or 4096 bytes;
- the MDTS of the controller lets one command move at least one block.

Otherwise the controller is still served for identify and health, and read and write requests answer `E_NODEV` ([`userland/capsule_driver_nvme/src/server/handlers/read.rs:27-30`](../../../userland/capsule_driver_nvme/src/server/handlers/read.rs#L27-L30 "E_NODEV"), `E_NODEV`). The kernel addresses 512-byte sectors and maps them onto a 4096-byte namespace itself; see [Storage drivers](README.md#sector-sizes).

## Queues and transfer sizes

- The admin queue has 64 entries ([`userland/capsule_driver_nvme/src/admin/queue/constants.rs:17`](../../../userland/capsule_driver_nvme/src/admin/queue/constants.rs#L17 "ADMIN_ENTRIES"), `ADMIN_ENTRIES`).
- There is one I/O submission and completion queue pair, queue id 1, with 8 entries each ([`userland/capsule_driver_nvme/src/nvm/constants.rs:17-18`](../../../userland/capsule_driver_nvme/src/nvm/constants.rs#L17-L18 "IO_QID"), `IO_QID`, `IO_ENTRIES`). Before creating it the driver asks for exactly one pair with SET FEATURES Number of Queues, and carries on when the controller refuses ([`userland/capsule_driver_nvme/src/setup/hmb/queues.rs:29-43`](../../../userland/capsule_driver_nvme/src/setup/hmb/queues.rs#L29-L43 "number_of_queues"), `number_of_queues`). A controller whose CAP.MQES allows fewer than 8 entries is refused as `QueueTooShallow` before the pair is mapped or created (`userland/capsule_driver_nvme/src/nvm/setup.rs`, `bring_up`).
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
| An admin command | 5 s | `COMPLETION_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/queue/constants.rs:23`](../../../userland/capsule_driver_nvme/src/admin/queue/constants.rs#L23 "COMPLETION_TIMEOUT_MS") |
| SET FEATURES Number of Queues | 5 s | `QUEUES_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:28-29`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L28-L29 "QUEUES_TIMEOUT_MS") |
| SET FEATURES Host Memory Buffer | 30 s | `ENABLE_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/admin/hmb/budget.rs:26-30`](../../../userland/capsule_driver_nvme/src/admin/hmb/budget.rs#L26-L30 "ENABLE_TIMEOUT_MS") |
| A read, write or flush | 30 s | `COMPLETION_TIMEOUT_MS` in [`userland/capsule_driver_nvme/src/nvm/constants.rs:29-32`](../../../userland/capsule_driver_nvme/src/nvm/constants.rs#L29-L32 "COMPLETION_TIMEOUT_MS") |

A completion wait reads the clock once every 1024 polls, so the loop makes no system call per poll ([`userland/capsule_driver_nvme/src/admin/completion_wait.rs:24-26`](../../../userland/capsule_driver_nvme/src/admin/completion_wait.rs#L24-L26 "DEADLINE_CHECK_SPINS"), `DEADLINE_CHECK_SPINS`). A command that completes within those polls never sleeps; past them the wait of an admin command idles a millisecond before each look at the clock, and an I/O wait parks on its MSI-X vector or yields (`userland/capsule_driver_nvme/src/admin/queue/wait_ms.rs`, `userland/capsule_driver_nvme/src/nvm/park.rs`). The CSTS waits, for ready, for disabled, before the reset clears CC.EN and for shutdown, idle a millisecond after every read that says wait, so a controller that takes all of CAP.TO costs wakeups, not a core (`userland/capsule_driver_nvme/src/clock/mod.rs`, `idle`). A CSTS that reads all ones, a device gone from the bus, ends a wait at once, and CSTS.CFS ends the enable wait ([`userland/capsule_driver_nvme/src/admin/ready_step.rs:62-75`](../../../userland/capsule_driver_nvme/src/admin/ready_step.rs#L62-L75 "ready_step"), `ready_step`). A completion entry is taken only when its phase tag, queue id and command id all match the command, and any other entry is consumed while the wait goes on ([`userland/capsule_driver_nvme/src/admin/completion_wait.rs:24-68`](../../../userland/capsule_driver_nvme/src/admin/completion_wait.rs#L24-L68 "DEADLINE_CHECK_SPINS"), `wait_noting_foreign`). A read or write whose wait ran out is waited out before the data buffer is used again, so a late completion cannot land under the next request ([`userland/capsule_driver_nvme/src/nvm/wait.rs:46-58`](../../../userland/capsule_driver_nvme/src/nvm/wait.rs#L46-L58 "settle"), `settle`).

## Operations and access

The capsule serves `driver.nvme0` on service [endpoint](../../overview/glossary-dma-pool.md#endpoint) 4220 ([`userland/capsule_driver_nvme/Capsule.mk:13`](../../../userland/capsule_driver_nvme/Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT"), `CAPSULE_SERVICE_ENDPOINT`). Its operations are listed in [`userland/capsule_driver_nvme/src/protocol/ops.rs:17-25`](../../../userland/capsule_driver_nvme/src/protocol/ops.rs#L17-L25 "OP_HEALTHCHECK") (`OP_HEALTHCHECK`), with reply sizes in [`userland/capsule_driver_nvme/src/protocol/limits.rs:18-26`](../../../userland/capsule_driver_nvme/src/protocol/limits.rs#L18-L26 "CONTROLLER_INFO_PAYLOAD_LEN") (`CONTROLLER_INFO_PAYLOAD_LEN`).

| Operation | Answers |
|---|---|
| `OP_HEALTHCHECK` | liveness, to any sender |
| `OP_CONTROLLER_INFO` | a 52-byte register and setup record |
| `OP_IDENTIFY_CONTROLLER` | 88 bytes of Identify Controller fields |
| `OP_IDENTIFY_NAMESPACE` | 36 bytes for the served namespace |
| `OP_SMART_HEALTH` | 177 bytes of SMART health fields |
| `OP_CAPACITY` | the namespace size in LBAs |
| `OP_READ_BLOCKS`, `OP_WRITE_BLOCKS`, `OP_FLUSH` | block I/O |
| `OP_POWER_OFF` | the normal shutdown, before power goes |
| `OP_READ_AT` | a read whose data the drive writes to an IOVA the kernel lent the driver for the call; a status alone ([Tide direct reads](../../kernel/tide-direct-read.md)) |

Every operation but the health check answers only the client of the kernel and a sender holding `StoreWrite`; see [Storage drivers](README.md#who-may-read-and-write-a-disk). `OP_POWER_OFF` and `OP_READ_AT` answer the kernel alone: a sender that named its own IOVA could aim the drive at the queues of the driver.

The capsule holds the [capabilities](../../overview/glossary-boot-root-record.md#capability) IPC, Memory, Driver, DeviceEnum, Mmio, Irq and Dma, the word 0xF8018 ([`userland/capsule_driver_nvme/Capsule.mk:16-17`](../../../userland/capsule_driver_nvme/Capsule.mk#L16-L17 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). A kernel compiled with `capsule-serial-debug` also grants Debug, 0x100, and only then do the lines of the capsule reach the [serial console](../../overview/glossary-rollback-index.md#serial-console): each controller it saw, each admin command that failed with its status, and why a namespace got no I/O queue ([`userland/capsule_driver_nvme/Capsule.mk:21-24`](../../../userland/capsule_driver_nvme/Capsule.mk#L21-L24 "CAPSULE_OPTIONAL_CAPS"), `CAPSULE_OPTIONAL_CAPS`). The standard, qemu and dev profiles compile that feature in; the hardened and air-gapped profiles do not ([`tools/nix/config.nix:76-78`](../../../tools/nix/config.nix#L76-L78 "debugFeatures"), `debugFeatures`).

## When it gives up

On a machine whose inventory shows no NVMe controller the kernel does not start the capsule, and its boot log says `no controller present, not spawned` for `DRIVER-NVME` ([`src/userspace/init/spawn_plan/drivers_storage.rs:65-70`](../../../src/userspace/init/spawn_plan/drivers_storage.rs#L65-L70 "spawn_nvme"), `spawn_nvme`). A capsule that starts and finds no usable controller exits with code 2 before claiming anything; with Debug it first says `driver.nvme: no controller present, not started` ([`userland/libc/src/bringup/say.rs:22-25`](../../../userland/libc/src/bringup/say.rs#L22-L25 "say_absent"), `say_absent`). One attempt brings up the controllers found in rank order until one gives a disk with an I/O queue, and a failed attempt is retried on the shared schedule of 7 tries described in [Storage drivers](README.md#when-drivers-start-and-when-they-give-up) (`userland/capsule_driver_nvme/src/setup/sequence/run.rs:25-67`, `run`).

## How it was verified

`userland/nvme_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate). It runs the driver parsers, completion waits, readiness steps, namespace geometry, host memory buffer plan and controller choice on the host against scripted and hostile controllers: 81 tests pass on this commit. The register and DMA accesses themselves are not part of the proofs.

Under QEMU, the install target is a blank 8 GiB NVMe disk, `-device nvme,drive=tgt,serial=NONOS-TARGET` ([`tools/nonos_qemu/machine.py:87-103`](../../../tools/nonos_qemu/machine.py#L87-L103 "disks"), `disks`; [`tools/nonos_qemu/machine.py:23`](../../../tools/nonos_qemu/machine.py#L23 "INSTALL_TARGET_GB"), `INSTALL_TARGET_GB`). From a checkout with a sealed image, the first command boots the image beside that disk and the second boots the disk the installer wrote, alone. Both run `nix run .#qemu` with a software TPM, passing `--install-target` or `--installed` in `QEMU_ARGS` ([`mk/top/boot.mk:6-12`](../../../mk/top/boot.mk#L6-L12 "boot-install")). The `make nonos-mk-run-install` target attaches the same disk (`mk/40-run.mk:463-464`, `INSTALL_TARGET_IMG`).

```
make boot-install
make boot-installed
```

To see what the emulated controller did with each command, set `NONOS_QEMU_EXTRA` to extra QEMU words; it is off when unset or empty (`tools/nonos_qemu/extra.py`, `words`). QEMU then writes each traced event, with its time, to its own log:

```
NONOS_QEMU_EXTRA="-msg timestamp=on -trace pci_nvme_rw -trace pci_nvme_rw_complete_cb" make boot-install
```

Not tested in this release.

On real hardware, the installer writing to an internal NVMe disk and booting from it: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## See also

- [Storage drivers](README.md)
- [AHCI and Intel RST](ahci-and-rst.md), for NVMe drives that Intel RST hides
- [Intel VMD](vmd.md)
- [Broker API](../broker-api.md)
- [Install to disk](../../install/install-to-disk.md)
- [Hardware support matrix](../../hardware/MATRIX.md)

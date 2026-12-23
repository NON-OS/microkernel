# NVMe

What the NVMe capsule `driver.nvme0` does with an NVMe SSD, where its limits are, and how it was verified.

## What it drives

`driver.nvme0` takes any PCI function of class 01h, subclass 08h, prog-if 02h whose BAR0 is a memory BAR of at least 16 KiB ([`userland/capsule_driver_nvme/src/discover/pci_match.rs:27-38`](../../../userland/capsule_driver_nvme/src/discover/pci_match.rs#L27-L38 "is_nvme"), `is_nvme`, `has_register_bar`). There is no vendor list: every NVMe controller matches by its class.

The [capsule](../../overview/glossary-boot-root-record.md#capsule) considers up to four controllers ([`userland/capsule_driver_nvme/src/discover/found.rs:21-22`](../../../userland/capsule_driver_nvme/src/discover/found.rs#L21-L22 "MAX_CONTROLLERS"), `MAX_CONTROLLERS`). An Intel Optane memory cache module, 8086:2522, is tried after every other controller, because it caches another disk and holds no file system of its own ([`userland/capsule_driver_nvme/src/discover/rank.rs:29-34`](../../../userland/capsule_driver_nvme/src/discover/rank.rs#L29-L34 "CACHE_ONLY"), `CACHE_ONLY`).

One capsule serves one controller: the first disk whose namespace gets an I/O queue. A disk that failed to come up is retried before a cache module or an empty namespace is served instead, since it may be the internal SSD, slow after an unclean shutdown ([`userland/capsule_driver_nvme/src/discover/choice.rs:56-73`](../../../userland/capsule_driver_nvme/src/discover/choice.rs#L56-L73 "choose"), `choose`). A controller that is not chosen is disabled and released.

## Bring-up

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

## Parts

- [Namespaces and formats, queues, the host memory buffer and timeouts](nvme-queues.md)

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

The capsule holds the [capabilities](../../overview/glossary-boot-root-record.md#capability) IPC, Memory, Driver, DeviceEnum, Mmio, Irq and Dma, the word 0xF8018 ([`userland/capsule_driver_nvme/Capsule.mk:16-17`](../../../userland/capsule_driver_nvme/Capsule.mk#L16-L17 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). A kernel compiled with `capsule-serial-debug` also grants Debug, 0x100, and only then do the lines of the capsule reach the [serial console](../../overview/glossary-rollback-index.md#serial-console): each controller it saw, each admin command that failed with its status, and why a namespace got no I/O queue ([`userland/capsule_driver_nvme/Capsule.mk:21-26`](../../../userland/capsule_driver_nvme/Capsule.mk#L21-L26 "CAPSULE_OPTIONAL_CAPS"), `CAPSULE_OPTIONAL_CAPS`). The standard, qemu and dev profiles compile that feature in; the hardened and air-gapped profiles do not ([`tools/nix/config.nix:76-78`](../../../tools/nix/config.nix#L76-L78 "debugFeatures"), `debugFeatures`).

## When it gives up

On a machine whose inventory shows no NVMe controller the kernel does not start the capsule, and its boot log says `no controller present, not spawned` for `DRIVER-NVME` ([`src/userspace/init/spawn_plan/drivers_storage.rs:65-70`](../../../src/userspace/init/spawn_plan/drivers_storage.rs#L65-L70 "spawn_nvme"), `spawn_nvme`). A capsule that starts and finds no usable controller exits with code 2 before claiming anything; with Debug it first says `driver.nvme: no controller present, not started` ([`userland/libc/src/bringup/say.rs:22-25`](../../../userland/libc/src/bringup/say.rs#L22-L25 "say_absent"), `say_absent`). One attempt brings up the controllers found in rank order until one gives a disk with an I/O queue, and a failed attempt is retried on the shared schedule of 7 tries described in [Storage drivers](README.md#when-drivers-start-and-when-they-give-up) (`userland/capsule_driver_nvme/src/setup/sequence/run.rs:25-67`, `run`).

## How it was verified

`userland/nvme_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate). It runs the driver parsers, completion waits, readiness steps, namespace geometry, host memory buffer plan and controller choice on the host against scripted and hostile controllers: 205 tests passed on 2026-12-21. The register and DMA accesses themselves are not part of the proofs.

Under QEMU, the install target is a blank 8 GiB NVMe disk, `-device nvme,drive=tgt,serial=NONOS-TARGET` ([`tools/nonos_qemu/machine.py:87-103`](../../../tools/nonos_qemu/machine.py#L87-L103 "disks"), `disks`; [`tools/nonos_qemu/machine.py:23`](../../../tools/nonos_qemu/machine.py#L23 "INSTALL_TARGET_GB"), `INSTALL_TARGET_GB`). From a checkout with a sealed image, the first command boots the image beside that disk and the second boots the disk the installer wrote, alone. Both run `nix run .#qemu` with a software TPM, passing `--install-target` or `--installed` in `QEMU_ARGS` ([`mk/top/boot.mk:6-12`](../../../mk/top/boot.mk#L6-L12 "boot-install")). The `make nonos-mk-run-install` target attaches the same disk ([`mk/40-boot-verify.mk:106-122`](../../../mk/40-boot-verify.mk#L106-L122 "INSTALL_TARGET_IMG"), `INSTALL_TARGET_IMG`).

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

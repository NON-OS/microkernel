# capsule_driver_ufs

Status: wired and signed. The kernel mirror (`src/hardware/ufs_capsule`) embeds and spawns it under `nonos-capsule-driver-ufs` (the `microkernel-driver-ufs` build, [`Cargo.toml:806`](../../Cargo.toml#L806 "microkernel-driver-ufs")) when the inventory sees a UFS host, and the kernel block wire client and the installer (`nonos_blk_client`, `Driver::Ufs`) reach it ([`userland/nonos_blk_client/src/driver/names.rs:34`](../nonos_blk_client/src/driver/names.rs#L34 "driver.ufs0")). Its trust set is in `nonos-data/trust/capsules`, and the Standard image carries it: `microkernel-full-gui` names the feature ([`Cargo.toml:1292`](../../Cargo.toml#L1292 "nonos-capsule-driver-ufs")).

## Role

`capsule_driver_ufs` is the UFS host controller (UFSHCI) driver capsule, written from JESD223 and JESD220. It owns the PCI function, BAR0, the UTP transfer and task management lists, one command descriptor and a 64 KiB data region, and serves each UFS logical unit as a unit on the block wire. QEMU `ufs` device (with `ufs-lu` units) is in its host list.

```text
kernel block wire client / installer
    |
    | block wire (NBW1), units 0..7 = the LUs REPORT LUNS names
    v
driver.ufs0 -- broker MMIO + DMA --> UFSHCI --> UFS device (SCSI LUs)
    |
    `-- polled: no interrupt is bound
```

## What it takes and refuses

The kernel starts it for any PCI function of class 01h, subclass 09h ([`src/hardware/inventory/classify_storage.rs:33`](../../src/hardware/inventory/classify_storage.rs#L33 "SUBCLASS_UFS"), [`src/userspace/init/spawn_plan/drivers_ufs.rs:19-27`](../../src/userspace/init/spawn_plan/drivers_ufs.rs#L19-L27 "StorageUfs")). The capsule binds no host by class alone: only the 12 listed ids, QEMU 1b36:0013, Samsung 144d:c00c and ten Intel hosts from Cannon Lake to Panther Lake ([`src/platform/hosts.rs:25-38`](src/platform/hosts.rs#L25-L38 "HOSTS")). An unlisted UFS host is named in the log and left alone ([`src/platform/discover.rs:49-52`](src/platform/discover.rs#L49-L52 "unlisted")). BAR0 must be memory and at least 4 KiB, and is mapped rounded down to whole pages; at most 512 broker records are read ([`src/platform/discover.rs:28`](src/platform/discover.rs#L28 "MAX_RECORDS"), [`src/platform/discover.rs:53-57`](src/platform/discover.rs#L53-L57 "bar0_len")). A logical unit is served only if it comes ready and its blocks are 512 or 4096 bytes ([`src/ufs/scsi/capacity.rs:46-48`](src/ufs/scsi/capacity.rs#L46-L48 "BlockSize")).

| Item | Value |
|---|---|
| Service | `driver.ufs0` on port 4238, reply port 4239 ([`src/hardware/ufs_capsule/spawn.rs:36-38`](../../src/hardware/ufs_capsule/spawn.rs#L36-L38 "SERVICE_PORT")) |
| Capabilities | IPC, Memory, Driver, DeviceEnum, Mmio, Dma, Debug only in a serial-debug build ([`src/hardware/ufs_capsule/spawn.rs:56-64`](../../src/hardware/ufs_capsule/spawn.rs#L56-L64 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0xB8018 ([`Capsule.mk:19`](Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS")) |
| Kernel endpoint | 8 units, replies to `endpoint.4294967325` ([`src/hardware/ufs_capsule/endpoint.rs:24-36`](../../src/hardware/ufs_capsule/endpoint.rs#L24-L36 "units")) |

## What it owns

The claim, BAR0 and four DMA regions, each given back when dropped, regions before the claim ([`src/platform/grants.rs:25-65`](src/platform/grants.rs#L25-L65 "DmaRegion"), [`src/platform/held.rs:21-26`](src/platform/held.rs#L21-L26 "regions")): the UTRL, UTMRL and command descriptor of 4 KiB each, and a 64 KiB data region, which is the most one wire request moves ([`src/platform/open.rs:36-38`](src/platform/open.rs#L36-L38 "DATA_BYTES"), [`src/platform/open.rs:64-67`](src/platform/open.rs#L64-L67 "DMA map (data)")). Every request uses slot 0, one at a time, with one PRDT entry ([`src/ufs/slot/layout.rs:26-33`](src/ufs/slot/layout.rs#L26-L33 "SLOT")). The task management list is set running but never used ([`src/ufs/host/queues.rs:17-19`](src/ufs/host/queues.rs#L17-L19 "never used")).

## Bring-up steps

`start_driver` exits 2 with no listed host, before claiming anything, and otherwise retries a failing bring-up for 10 000 ms on the shared schedule, then exits 6 ([`src/main.rs:35-46`](src/main.rs#L35-L46 "start_driver"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS"), [`userland/libc/src/bringup/policy.rs:31-34`](../libc/src/bringup/policy.rs#L31-L34 "EXIT_GAVE_UP")). One attempt:

1. Claim; memory decode and bus mastering on, INTx off; map BAR0 and the four regions ([`src/platform/open.rs:40-68`](src/platform/open.rs#L40-L68 "take")).
2. Host enable: HCE to 0 within 10 ms, then 1 and seen back within 100 ms ([`src/ufs/host/hce.rs:33-51`](src/ufs/host/hce.rs#L33-L51 "restart"), [`src/ufs/facts/bounds.rs:24-27`](src/ufs/facts/bounds.rs#L24-L27 "HCE_ON_MS")).
3. DMA: every region below 4 GiB unless the host addresses 64 bits ([`src/ufs/bring_up/run.rs:45-53`](src/ufs/bring_up/run.rs#L45-L53 "Dma32")).
4. Link startup by UIC, with `PA_Local_TX_LCC_Enable` cleared first on Intel; up to 3 more startups, each after a host restart; a device must be on the link ([`src/ufs/host/link.rs:29-52`](src/ufs/host/link.rs#L29-L52 "LINK_RETRIES")). Each UIC command is waited 500 ms ([`src/ufs/facts/bounds.rs:33`](src/ufs/facts/bounds.rs#L33 "UIC_MS")). The link stays in PWM-G1 on one lane ([`src/ufs/bring_up/run.rs:17-18`](src/ufs/bring_up/run.rs#L17-L18 "PWM-G1")).
5. Transfer lists given and run once the host reports them ready ([`src/ufs/host/queues.rs:27-39`](src/ufs/host/queues.rs#L27-L39 "HCS_LISTS_READY")).
6. NOP OUT, 50 ms each, up to 5; then `fDeviceInit` set and read every 1 ms until clear, within 1500 ms; queries 1500 ms each, up to 3 ([`src/ufs/facts/bounds.rs:39-47`](src/ufs/facts/bounds.rs#L39-L47 "DEVICE_INIT_MS"), [`src/ufs/device/ready.rs:29-44`](src/ufs/device/ready.rs#L29-L44 "initialised")).
7. REPORT LUNS on the well-known LU: single-level LUNs only, ascending, at most 8 ([`src/ufs/scsi/luns.rs:28-59`](src/ufs/scsi/luns.rs#L28-L59 "MAX_UNITS")). Each unit: TEST UNIT READY every 10 ms while NOT READY or UNIT ATTENTION, up to 5000 ms, then capacity, INQUIRY and serial ([`src/ufs/scsi/ready.rs:29-40`](src/ufs/scsi/ready.rs#L29-L40 "UNIT_READY_MS"), [`src/ufs/disk/unit.rs:37-43`](src/ufs/disk/unit.rs#L37-L43 "open")). No unit served is a failed bring-up ([`src/ufs/bring_up/units.rs:43-45`](src/ufs/bring_up/units.rs#L43-L45 "NoDevice")).

## Block wire

The shared `nonos_blk_wire` framing: magic 0x4E42_5731 ("NBW1"), a 20-byte header naming op and unit; a reply starts with a status ([`userland/nonos_blk_wire/src/header.rs:18-20`](../nonos_blk_wire/src/header.rs#L18-L20 "MAGIC")). Replies go to the kernel reply inbox ([`src/server/reply.rs:25-29`](src/server/reply.rs#L25-L29 "KERNEL_REPLY_ENDPOINT")). Every op but HEALTHCHECK needs the kernel client (sender pid 0) or a sender the kernel says holds StoreWrite, asked on every request ([`userland/nonos_blk_wire/src/medium_rule.rs:27-29`](../nonos_blk_wire/src/medium_rule.rs#L27-L29 "allows"), [`src/server/medium.rs:24-30`](src/server/medium.rs#L24-L30 "CAP_STORE_WRITE")).

| Op | Code | Body | Reply |
|---|---|---|---|
| HEALTHCHECK | 1 | empty | status |
| GEOMETRY | 2 | empty | blocks, block size, largest transfer (the 64 KiB region in blocks), media present ([`src/server/handlers/geometry.rs:25-29`](src/server/handlers/geometry.rs#L25-L29 "max_transfer")) |
| READ, WRITE | 3, 4 | 12-byte head of LBA u64 and count u32, then a write data | the data, or status; a write body must be exactly head plus blocks ([`src/server/handlers/rw.rs:39-49`](src/server/handlers/rw.rs#L39-L49 "E_MSGSIZE")) |
| FLUSH | 5 | empty | status, after SYNCHRONIZE CACHE ([`src/ufs/disk/rw.rs:65-67`](src/ufs/disk/rw.rs#L65-L67 "sync_cache")) |
| IDENTIFY | 6 | empty | INQUIRY vendor and product as model, the last 20 bytes of the VPD serial, medium UFS ([`src/server/handlers/identify.rs:17-37`](src/server/handlers/identify.rs#L17-L37 "MEDIUM_UFS")) |

Op codes: [`userland/nonos_blk_wire/src/ops.rs:17-26`](../nonos_blk_wire/src/ops.rs#L17-L26 "OP_IDENTIFY"). Statuses: -6 for a unit not served or a range past its end, -13 for a sender the medium rule refuses, -22 for a bad body or unknown op, -90 for a count over the region or a mismatched write body ([`src/server/dispatch.rs:28-47`](src/server/dispatch.rs#L28-L47 "E_NXIO"), [`src/server/runner.rs:42-54`](src/server/runner.rs#L42-L54 "E_ACCES"), [`userland/capsule_driver_sdhci/src/server/handlers/rw_parse.rs:23-35`](../capsule_driver_sdhci/src/server/handlers/rw_parse.rs#L23-L35 "E_NXIO")). A device failure maps to -110 for a timeout, -30 for DATA PROTECT, -22 for ILLEGAL REQUEST and -5 for the rest ([`src/ufs/error.rs:54-62`](src/ufs/error.rs#L54-L62 "wire_status")).

## Requests, failure and recovery

Each SCSI command is waited 30 s ([`src/ufs/facts/bounds.rs:52`](src/ufs/facts/bounds.rs#L52 "SCSI_MS")). A request the host never ends is taken back through UTRLCLR within 1000 ms; a host that will not let it go keeps slot 0 for good, so no later request writes memory the old one may still use, and a WRITE checks this before it touches the data region ([`src/ufs/slot/run.rs:16-20`](src/ufs/slot/run.rs#L16-L20 "wedged"), [`src/ufs/facts/bounds.rs:50`](src/ufs/facts/bounds.rs#L50 "CLEAR_MS"), [`src/ufs/disk/rw.rs:53-61`](src/ufs/disk/rw.rs#L53-L61 "slot_held")). Log lines are cut to 160 bytes ([`src/platform/serial_log.rs:28-35`](src/platform/serial_log.rs#L28-L35 "SerialLog")). Exit codes: 1 for no heap ([`src/main.rs:40-42`](src/main.rs#L40-L42 "heap_init")), 2 for no listed host, 6 for every attempt failed; the server loop never returns.

## How it is tested

[`ufs_proofs`](../ufs_proofs/README.md) mounts the engine and host table and runs them against a register-level model of a UFSHCI host and a UFS device with its logical units. It holds host enable and its failures, link startup retries, NOP OUT and device initialisation, the UTP and UPIU words field by field, REPORT LUNS parsing and unit readiness, READ, WRITE and SYNCHRONIZE CACHE with their failures and the data region bound, OCS and sense handling, a device whose UPIU headers lie, a slot the host never frees, and the host stopped before its regions go back. A fuzz target drives any bytes as host and device. A QEMU boot of a 0.9.2 image on 2026-10-26, with the `ufs` and `ufs-lu` devices, reached the installer, which listed the UFS disk at 4.3 GB with 4096-byte blocks ([screenshot](../../docs/hardware/evidence/2026-10-26/reruns/ufs/06-disks.png)); no physical UFS host has run it.

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No high-speed gear: the link stays in PWM-G1, one lane, as link startup leaves it, which is slow on hardware. No interrupts, MCQ, task management, inline crypto, write booster, RPMB, power management or descriptor writes. No ACPI-only UFS host. The installer lists unit 0 alone, as it asks every block wire driver; the client of the kernel reaches all eight.

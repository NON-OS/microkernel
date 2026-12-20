# capsule_driver_ufs: contracts, lifecycle and failures

What the capsule asks of the microkernel, the interface it serves, its
authority, what it keeps, how it runs and how it fails.

## Microkernel contract

- `MkDeviceList` finds the first UFS function (class 01h/09h) whose ID is
  in `platform/hosts.rs`; any other is named in the log and left.
- `MkDeviceClaim` claims it; `MkPciConfigWrite` turns on Memory Space and
  Bus Master Enable and sets INTx Disable.
- `MkMmioMap` maps BAR0; `MkDmaMap` takes the four regions.
- `MkIpcRecv` serves `service:4238:driver.ufs0`; replies go to
  `endpoint.4294967325`.

## Interface contract

The block wire as `driver.sdhci0` serves it (`nonos_blk_wire`): HEALTHCHECK,
GEOMETRY (blocks, 512 or 4096-byte block size, 64 KiB per request, media
present), READ, WRITE, FLUSH (SYNCHRONIZE CACHE) and IDENTIFY (INQUIRY
vendor and product, VPD serial, medium 3 UFS). A unit the device does not
have answers -6.

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, Driver, DeviceEnum, Mmio,
Dma, as `driver.sdhci0` holds. No Irq, Crypto, Network, filesystem or admin
authority. Raw sectors reach only the client of the kernel and senders the
kernel says hold StoreWrite (`nonos_blk_wire::medium_rule`).

## Privacy and persistence

Sectors pass through the data region and IPC only while a request is
served. Nothing is stored by the capsule.

## Runtime lifecycle

Discover, claim, map, take the regions, then bring the host up stage by
stage (`ufs/bring_up/stage.rs`): HCE reset and enable, DME_LINKSTARTUP
(three retries, LCC cleared first on Intel hosts), the lists run, NOP OUT, fDeviceInit set and seen
cleared, REPORT LUNS, and for each unit TEST UNIT READY, READ CAPACITY and
INQUIRY. Then serve the units until the process ends.

## Failure model

No listed host: one line and `EXIT_ABSENT`. A failing step logs which and
why, resets the host, gives back every grant, and the attempt is retried on
the shared bounded schedule; running out is `EXIT_GAVE_UP`. A unit that is
not ready within five seconds, or whose blocks are not 512 or 4096 bytes,
is named and not served. A request the device never finishes is cleared
through UTRLCLR and answered -110.

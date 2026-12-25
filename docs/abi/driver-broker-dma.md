# Driver Broker ABI: DMA grants and surface imports

Part of the [Driver Broker ABI](driver_broker_abi.md).

## DMA grants

```text
MkDmaMap(device_id: u64, claim_epoch: u64, length: u64, flags: u32,
         out: *mut DmaMapOut) -> 0                                      MDMM 0x4D4D444D
MkDmaUnmap(grant_id: u64) -> 0                                          MDMU 0x554D444D

DmaMapOut { u64 user_va; u64 device_addr; u64 length; u64 grant_id; }   // 32 bytes
```

`mk_dma_map`, `mk_dma_unmap` ([`userland/libc/src/broker/dma.rs:51`](../../userland/libc/src/broker/dma.rs#L51 "mk_dma_map"), [`userland/libc/src/broker/dma.rs:65`](../../userland/libc/src/broker/dma.rs#L65 "mk_dma_unmap"); numbers [`src/syscall/microkernel/numbers/hardware.rs:53-54`](../../src/syscall/microkernel/numbers/hardware.rs#L53-L54 "SYS_DMA_MAP"); `DmaMapOut` [`src/syscall/microkernel/dma/map.rs:33-41`](../../src/syscall/microkernel/dma/map.rs#L33-L41 "DmaMapOut")). Both need the `Dma` capability ([`src/syscall/contract/cap_table/mk_device.rs:32`](../../src/syscall/contract/cap_table/mk_device.rs#L32 "can_dma")). The broker
does not pin a caller buffer: it allocates `length` bytes of physically
contiguous frames, zeroes them ([`src/hardware/broker/dma/map/alloc.rs:38-57`](../../src/hardware/broker/dma/map/alloc.rs#L38-L57 "zero_run")), maps them into the caller and returns where the
driver sees them (`user_va`) and where the device does (`device_addr`): an IOVA
in the domain of the capsule when the device is confined, the physical address when
it is not (`src/hardware/broker/dma/map/`, `confine/map.rs`).

- `length` is a non-zero multiple of 4096 ([`src/hardware/broker/dma/map/validate.rs:56`](../../src/hardware/broker/dma/map/validate.rs#L56 "PAGE_MASK")) and at most the ceiling of the
  device class ([`src/hardware/broker/dma/limits.rs:31-47`](../../src/hardware/broker/dma/limits.rs#L31-L47 "dma_page_limit_for_class")), `EINVAL` past it: RNG, INPUT and SERIAL 1 page;
  AUDIO 16; NETWORK 64; USB_HOST and USB_HOST_XHCI 256; BLOCK 1024; DISPLAY
  8192; any other class 16. The boot framebuffer takes no DMA grant at all ([`src/hardware/broker/dma/map/validate.rs:74-76`](../../src/hardware/broker/dma/map/validate.rs#L74-L76 "is_boot_framebuffer")).
- `flags` ([`src/hardware/broker/dma/flags.rs:19-38`](../../src/hardware/broker/dma/flags.rs#L19-L38 "DMA_MAP_HIGH")): `DMA_MAP_HIGH` (1) takes frames
  from the display pool or high memory ([`src/hardware/broker/dma/map/take.rs:23-26`](../../src/hardware/broker/dma/map/take.rs#L23-L26 "HIGH")); `DMA_MAP_DMA32` (2) keeps the frames
  below 4 GiB (`ENOMEM` when there are none) and the device address too
  (`ERANGE` when it would not fit; [`src/syscall/microkernel/dma/errno.rs:33-36`](../../src/syscall/microkernel/dma/errno.rs#L33-L36 "Above4G")); `DMA_MAP_COHERENT` (4) maps uncached;
  `DMA_MAP_WC` (8) maps write-combining; `DMA_MAP_TO_DEVICE` (0x10) lets a
  confined device only read the grant and `DMA_MAP_FROM_DEVICE` (0x20) only
  write it, as far as the unit allows ([`src/hardware/broker/dma/direction.rs:30-37`](../../src/hardware/broker/dma/direction.rs#L30-L37 "device_reads")). `DMA_MAP_HIGH` with
  `DMA_MAP_DMA32`, `DMA_MAP_COHERENT` with `DMA_MAP_WC`, or the two directions
  together, is `ENOTSUP`, as is any unknown bit ([`src/hardware/broker/dma/map/validate.rs:42-55`](../../src/hardware/broker/dma/map/validate.rs#L42-L55 "UnsupportedFlags")).

`MkDmaUnmap` takes the grant from the device first, then scrubs the frames and
frees them; frames the domain of the device will not give up are kept out of use
([`src/hardware/broker/dma/teardown.rs:33-35`](../../src/hardware/broker/dma/teardown.rs#L33-L35 "quarantined"); [`src/syscall/microkernel/dma/unmap.rs:23`](../../src/syscall/microkernel/dma/unmap.rs#L23 "sys_dma_unmap")).

## Surface imports (direct scanout)

```text
MkDmaImportSurface(device_id: u64, claim_epoch: u64, handle: u64,
                   out: *mut DmaImportOut) -> 0                         MDIS 0x5349444D
MkDmaUnimportSurface(import_id: u64) -> 0                               MDUS 0x5355444D

DmaImportOut { u64 device_addr; u64 length; u64 import_id; }            // 24 bytes
```

`mk_dma_import_surface`, `mk_dma_unimport_surface`
([`userland/libc/src/broker/dma.rs:78`](../../userland/libc/src/broker/dma.rs#L78 "mk_dma_import_surface"), [`userland/libc/src/broker/dma.rs:93`](../../userland/libc/src/broker/dma.rs#L93 "mk_dma_unimport_surface"); numbers [`src/syscall/microkernel/numbers/hardware.rs:57-58`](../../src/syscall/microkernel/numbers/hardware.rs#L57-L58 "SYS_DMA_IMPORT_SURFACE"); `DmaImportOut` [`src/syscall/microkernel/dma/import.rs:34-41`](../../src/syscall/microkernel/dma/import.rs#L34-L41 "DmaImportOut"); [`src/hardware/broker/dma/import/import.rs:30`](../../src/hardware/broker/dma/import/import.rs#L30 "import_surface")).
A display driver lends its device a surface another capsule drew, so the
plane scans it out with no copy. Both calls need `Dma` and
`GraphicsSurfaceMap` ([`src/syscall/contract/cap_table/mk_device.rs:35-37`](../../src/syscall/contract/cap_table/mk_device.rs#L35-L37 "can_surface_map")).

- The caller holds the claim on the device at `claim_epoch` (`EPERM`, `ESTALE`)
  and an IOMMU is in service and confines the device (`ENODEV`): there is no
  physical-address fallback, whatever the boot posture ([`src/syscall/microkernel/dma/import.rs:76`](../../src/syscall/microkernel/dma/import.rs#L76 "Unconfined")).
- The caller holds `handle` attached (`EPERM`): the owner of the surface named it
  a receiver, and the attach is what keeps the frames allocated ([`src/syscall/microkernel/dma/import.rs:73`](../../src/syscall/microkernel/dma/import.rs#L73 "NotAttached")).
- The frames of the surface are mapped read only into the domain of the device at one
  IOVA run, page 0 first, and written out of the CPU caches before the call
  returns ([`src/hardware/broker/dma/import/import.rs:72-75`](../../src/hardware/broker/dma/import/import.rs#L72-L75 "flush_range")). Eight imports a holder at most (`ENOSPC`; [`src/hardware/broker/dma/import/rule.rs:22`](../../src/hardware/broker/dma/import/rule.rs#L22 "MAX_IMPORTS")).
- `MkDmaUnimportSurface` takes the run out of the domain and waits for the
  IOTLB invalidation before it returns ([`src/hardware/broker/dma/import/unimport.rs:18`](../../src/hardware/broker/dma/import/unimport.rs#L18 "IOTLB")). A release of the attach by the holder,
  a device release or revoke, and the exit of the holder do the same first ([`src/hardware/broker/dma/release.rs:23-24`](../../src/hardware/broker/dma/release.rs#L23-L24 "surface imports")).
- An unmap the unit does not confirm leaves the frames quarantined: the
  allocator never hands them out again ([`src/hardware/broker/dma/import/drop.rs:65-72`](../../src/hardware/broker/dma/import/drop.rs#L65-L72 "quarantine"), [`src/memory/phys/quarantine.rs:44`](../../src/memory/phys/quarantine.rs#L44 "hold")).

# Driver Broker ABI: DMA grants and surface imports

Part of the [Driver Broker ABI](driver_broker_abi.md).

## DMA grants

```text
MkDmaMap(device_id: u64, claim_epoch: u64, length: u64, flags: u32,
         out: *mut DmaMapOut) -> 0                                      MDMM 0x4D4D444D
MkDmaUnmap(grant_id: u64) -> 0                                          MDMU 0x554D444D

DmaMapOut { u64 user_va; u64 device_addr; u64 length; u64 grant_id; }   // 32 bytes
```

`mk_dma_map`, `mk_dma_unmap` (`src/syscall/microkernel/dma/`). The broker
does not pin a caller buffer: it allocates `length` bytes of physically
contiguous frames, zeroes them, maps them into the caller and returns where the
driver sees them (`user_va`) and where the device does (`device_addr`): an IOVA
in the domain of the capsule when the device is confined, the physical address when
it is not (`src/hardware/broker/dma/map/`, `confine/map.rs`).

- `length` is a non-zero multiple of 4096 and at most the ceiling of the
  device class (`src/hardware/broker/dma/limits.rs`): RNG, INPUT and SERIAL 1 page;
  AUDIO 16; NETWORK 64; USB_HOST and USB_HOST_XHCI 256; BLOCK 1024; DISPLAY
  8192; any other class 16.
- `flags` (`src/hardware/broker/dma/flags.rs`): `DMA_MAP_HIGH` (1) takes frames
  from the display pool or high memory; `DMA_MAP_DMA32` (2) keeps the frames
  below 4 GiB (`ENOMEM` when there are none) and the device address too
  (`ERANGE` when it would not fit); `DMA_MAP_COHERENT` (4) maps uncached;
  `DMA_MAP_WC` (8) maps write-combining; `DMA_MAP_TO_DEVICE` (0x10) lets a
  confined device only read the grant and `DMA_MAP_FROM_DEVICE` (0x20) only
  write it (read and write on a VT-d unit without CAP.ZLR). `DMA_MAP_HIGH` with
  `DMA_MAP_DMA32`, `DMA_MAP_COHERENT` with `DMA_MAP_WC`, or the two directions
  together, is `ENOTSUP`, as is any unknown bit.

`MkDmaUnmap` takes the grant from the device first, then scrubs the frames and
frees them; frames the domain of the device will not give up are kept out of use
(`src/hardware/broker/dma/teardown.rs`).

## Surface imports (direct scanout)

```text
MkDmaImportSurface(device_id: u64, claim_epoch: u64, handle: u64,
                   out: *mut DmaImportOut) -> 0                         MDIS 0x5349444D
MkDmaUnimportSurface(import_id: u64) -> 0                               MDUS 0x5355444D

DmaImportOut { u64 device_addr; u64 length; u64 import_id; }            // 24 bytes
```

`mk_dma_import_surface`, `mk_dma_unimport_surface`
(`src/syscall/microkernel/dma/import.rs`, `src/hardware/broker/dma/import/`).
A display driver lends its device a surface another capsule drew, so the
plane scans it out with no copy. Both calls need `Dma` and
`GraphicsSurfaceMap`.

- The caller holds the claim on the device at `claim_epoch` (`EPERM`, `ESTALE`)
  and an IOMMU is in service and confines the device (`ENODEV`): there is no
  physical-address fallback, whatever the boot posture.
- The caller holds `handle` attached (`EPERM`): the owner of the surface named it
  a receiver, and the attach is what keeps the frames allocated.
- The frames of the surface are mapped read only into the domain of the device at one
  IOVA run, page 0 first, and written out of the CPU caches before the call
  returns. Eight imports a holder at most (`ENOSPC`).
- `MkDmaUnimportSurface` takes the run out of the domain and waits for the
  IOTLB invalidation before it returns. A release of the attach by the holder,
  a device release or revoke, and the exit of the holder do the same first.
- An unmap the unit does not confirm leaves the frames quarantined: the
  allocator never hands them out again (`src/memory/phys/quarantine.rs`).

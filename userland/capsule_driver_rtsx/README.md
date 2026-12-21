# capsule_driver_rtsx

Status: not in the image (`CAPSULE_NOT_IN_IMAGE := 1`). The capsule
builds and its proofs pass, but it has no trust certificate, is not in
mk/20-build.mk, and the kernel neither embeds nor spawns it. Nothing in it
runs on any machine today.

## Role

`driver.rtsx0` drives a Realtek PCIe SD card reader (RTS5227 10ec:5227,
RTS522A 10ec:522a) and serves the SD card in its slot as a block device:
read, write, flush, capacity and identity. It is compared with Linux
`drivers/misc/cardreader/rtsx_pcr.c`, `rts5227.c` and
`drivers/mmc/host/rtsx_pci_sdmmc.c`; the SD protocol follows the SD
Physical Layer Simplified Specification.

```text
  kernel hardware broker                    capsule driver.rtsx0
  MkDeviceList  ---- device records ---->   setup::find (10ec, class FFh)
  MkDeviceClaim ---- claim epoch ------->   setup::run (Claim, released last)
  MkMmioMap     ---- register BAR ------>   hw::Regs (HCBAR..BIER, HAIMR)
  MkPciConfigWrite - MEM, INTx off ----->   no MASTER yet (no IRQ: polled)
  MkDmaMap x2   ---- DMA32, uncached --->   resv: commands + SG table
                                            data: 64 KiB card data
  MkPciConfigWrite - MEM|MASTER|INTx off    once engine::stopped is seen
  init::init_hw -> serve::run: slot::look -> card::bring_up (CID kept)
  MkIpcRecv/Reply <- requests ->  admits -> card::read_blocks / write_blocks
```

## Parts

- [The microkernel and interface contracts, wire, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, state, rules and release](docs/runtime.md)

## Explicit non-goals today

High speed and UHS-I, 1.8 V, SDUC past 2 TiB, MMC, SDIO, MemoryStick, the
other rtsx chips, card-detect by interrupt, power management.

## Verification

`userland/rtsx_proofs`: the pure modules against Linux and the SD
specification, and the setup, engine, card and block-service flows over a
modelled RTS5227 and SD card (libc_shim: virtual clock, broker, DMA, IPC):
teardown order and a late completion, waits, removal, the medium rules,
the wire, deadlines, and hostile sweeps of every parser. Not verified on
hardware; QEMU has no model of the chip.

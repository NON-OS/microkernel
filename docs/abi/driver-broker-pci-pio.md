# Driver Broker ABI: PCI configuration and port I/O

Part of the [Driver Broker ABI](driver_broker_abi.md).

## PCI configuration

```text
MkPciConfigRead(device_id: u64, claim_epoch: u64, offset: u32,
                width: u32) -> value                                    MPCR 0x5243504D
MkPciConfigWrite(device_id: u64, claim_epoch: u64, offset: u32,
                 value: u16) -> 0                                       MPCW 0x5743504D
```

`mk_pci_config_read`, `mk_pci_config_write`. A read is 1, 2 or 4 bytes, aligned
to its width, inside the first 256 bytes, and returns the value
(`src/hardware/broker/pci/read.rs`). A write is one 16-bit register and may
change only the Memory Space (bit 1), Bus Master (bit 2) and Interrupt
Disable (bit 10) bits of the Command register, the Function Mask and Enable
bits of the MSI-X Message Control register, and the vendor bits `pci/quirk_bits/` names for audio
and network functions (`src/hardware/broker/pci/allowlist.rs`). Anything else
is `EINVAL`. A value too wide to be a 16-bit register is refused by the
dispatch arm with `EINVAL` rather than written with its top half dropped.

A Command value holding only those three bits is ORed onto the register, so
the plain call turns them on but never off. Bits 16 to 31 of `offset` carry a
change mask instead (`mk_pci_config_update`): each named bit takes its setting
in the value, every other bit stays, and a value bit outside the mask is `EINVAL`
(`src/hardware/broker/pci/change.rs`). Bits 12 to 15 of `offset` are `EINVAL`.
The masked register is then judged by the same rules.

## Port I/O grants

```text
MkPioGrant(device_id: u64, claim_epoch: u64, bar_index: u8, flags: u32,
           out: *mut PioGrantOut) -> 0                                  MPGT 0x5447504D
MkPioRead(grant_id: u64, port_offset: u16, width: u8,
          out: *mut u32) -> 0                                           MPRD 0x4452504D
MkPioWrite(grant_id: u64, port_offset: u16, width: u8, value: u32) -> 0 MPWR 0x5257504D
MkPioRelease(grant_id: u64) -> 0                                        MPRL 0x4C52504D

PioGrantOut { u16 port_base; u16 port_count; u32 _pad; u64 grant_id; }  // 16 bytes
```

`mk_pio_grant`, `mk_pio_read`, `mk_pio_write`, `mk_pio_release`
(`src/syscall/microkernel/pio/`). Port I/O exists only on x86_64; on other
architectures every one of these returns `ENOSYS`. A grant covers one port I/O
BAR of the claimed device, whole; `flags` must be 0, and a BAR that is not a
port I/O BAR is `ENOTSUP`. Reads and writes name an offset inside the grant and
a width of 1, 2 or 4 bytes, and the kernel runs the `in` or `out` instruction
itself. Each access checks again that the caller still holds the claim at the
epoch of the grant (`src/hardware/broker/pio/`).

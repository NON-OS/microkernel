# Driver Broker ABI: PCI configuration and port I/O

Part of the [Driver Broker ABI](driver_broker_abi.md).

## PCI configuration

```text
MkPciConfigRead(device_id: u64, claim_epoch: u64, offset: u32,
                width: u32) -> value                                    MPCR 0x5243504D
MkPciConfigWrite(device_id: u64, claim_epoch: u64, offset: u32,
                 value: u16) -> 0                                       MPCW 0x5743504D
```

`mk_pci_config_read`, `mk_pci_config_write` ([`userland/libc/src/broker/pci.rs:40`](../../userland/libc/src/broker/pci.rs#L40 "mk_pci_config_read"), [`userland/libc/src/broker/pci.rs:52`](../../userland/libc/src/broker/pci.rs#L52 "mk_pci_config_write"); numbers [`src/syscall/microkernel/numbers/hardware.rs:70-71`](../../src/syscall/microkernel/numbers/hardware.rs#L70-L71 "SYS_PCI_CONFIG_READ")). A read is 1, 2 or 4 bytes, aligned
to its width, inside the first 256 bytes, and returns the value
([`src/hardware/broker/pci/read.rs:40-51`](../../src/hardware/broker/pci/read.rs#L40-L51 "validate")). A write is one 16-bit register and may
change only the Memory Space (bit 1), Bus Master (bit 2) and Interrupt
Disable (bit 10) bits of the Command register ([`src/hardware/broker/pci/command_bits.rs:20-25`](../../src/hardware/broker/pci/command_bits.rs#L20-L25 "MEMORY_SPACE")), the Function Mask and Enable
bits of the MSI-X Message Control register ([`src/hardware/broker/pci/allowlist.rs:36`](../../src/hardware/broker/pci/allowlist.rs#L36 "MSIX_CONTROL_WRITABLE")), and the vendor bits `quirk_bits` names for HD Audio,
network, SMBus and USB host functions ([`src/hardware/broker/pci/quirk_bits/mod.rs:23-56`](../../src/hardware/broker/pci/quirk_bits/mod.rs#L23-L56 "Intel HD Audio"); [`src/hardware/broker/pci/allowlist.rs:38-63`](../../src/hardware/broker/pci/allowlist.rs#L38-L63 "validate")). Bus Master
stays off for a caller without the `Dma` capability and Memory Space for one without `Mmio`, `EPERM` ([`src/hardware/broker/pci/command.rs:35-39`](../../src/hardware/broker/pci/command.rs#L35-L39 "Bus Master")). Anything else
is `EINVAL` ([`src/syscall/microkernel/pci/errno.rs:31-39`](../../src/syscall/microkernel/pci/errno.rs#L31-L39 "write_errno")). A value too wide to be a 16-bit register is refused by the
dispatch arm with `EINVAL` rather than written with its top half dropped ([`src/syscall/microkernel/dispatch/debug.rs:34-39`](../../src/syscall/microkernel/dispatch/debug.rs#L34-L39 "SYS_PCI_CONFIG_WRITE")).

A Command value holding only those three bits is ORed onto the register, so
the plain call turns them on but never off ([`src/hardware/broker/pci/command_bits.rs:27-34`](../../src/hardware/broker/pci/command_bits.rs#L27-L34 "plain")). Bits 16 to 31 of `offset` carry a
change mask instead (`mk_pci_config_update`, [`userland/libc/src/broker/pci_update.rs:31`](../../userland/libc/src/broker/pci_update.rs#L31 "mk_pci_config_update")): each named bit takes its setting
in the value, every other bit stays, and a value bit outside the mask is `EINVAL`
([`src/hardware/broker/pci/change.rs:49-54`](../../src/hardware/broker/pci/change.rs#L49-L54 "merge")). Bits 12 to 15 of `offset` are `EINVAL` ([`src/hardware/broker/pci/change.rs:35-40`](../../src/hardware/broker/pci/change.rs#L35-L40 "split")).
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
([`userland/libc/src/broker/pio.rs:26`](../../userland/libc/src/broker/pio.rs#L26 "mk_pio_grant"), [`userland/libc/src/broker/pio.rs:43`](../../userland/libc/src/broker/pio.rs#L43 "mk_pio_read"), [`userland/libc/src/broker/pio.rs:56`](../../userland/libc/src/broker/pio.rs#L56 "mk_pio_write"), [`userland/libc/src/broker/pio.rs:63`](../../userland/libc/src/broker/pio.rs#L63 "mk_pio_release"); numbers [`src/syscall/microkernel/numbers/hardware.rs:57-60`](../../src/syscall/microkernel/numbers/hardware.rs#L57-L60 "SYS_PIO_GRANT"); `PioGrantOut` [`src/syscall/microkernel/pio/grant.rs:29-39`](../../src/syscall/microkernel/pio/grant.rs#L29-L39 "PioGrantOut")). Port I/O exists only on x86_64; on other
architectures every one of these returns `ENOSYS` ([`src/syscall/microkernel/pio/unsupported.rs:22-36`](../../src/syscall/microkernel/pio/unsupported.rs#L22-L36 "ERRNO_NOSYS")). A grant covers one port I/O
BAR of the claimed device, whole; `flags` must be 0 (`ENOTSUP` otherwise, [`src/hardware/broker/pio/map.rs:30-33`](../../src/hardware/broker/pio/map.rs#L30-L33 "FLAGS_KNOWN")), and a BAR that is not a
port I/O BAR is `ENOTSUP` ([`src/hardware/broker/pio/bar_window.rs:28-31`](../../src/hardware/broker/pio/bar_window.rs#L28-L31 "NotPioBar"), [`src/syscall/microkernel/pio/errno.rs:32`](../../src/syscall/microkernel/pio/errno.rs#L32 "NotPioBar")). Reads and writes name an offset inside the grant and
a width of 1, 2 or 4 bytes ([`src/syscall/microkernel/pio/width.rs:23-30`](../../src/syscall/microkernel/pio/width.rs#L23-L30 "from_arg")), and the kernel runs the `in` or `out` instruction
itself. Each access checks again that the caller still holds the claim at the
epoch of the grant ([`src/hardware/broker/pio/access/resolve.rs:33-37`](../../src/hardware/broker/pio/access/resolve.rs#L33-L37 "StaleEpoch"), [`src/hardware/broker/pio/access/read.rs:38`](../../src/hardware/broker/pio/access/read.rs#L38 "while_live")).

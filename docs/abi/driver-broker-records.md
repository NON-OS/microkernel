# Driver Broker ABI: Device records and claims

Part of the [Driver Broker ABI](driver_broker_abi.md).

## Device records

```text
MkDeviceList(class: u32, buf: *mut DeviceRecord, count: u64) -> i64     MDLS 0x534C444D
```

`mk_device_list`. Returns the number of records written. `count == 0` returns
the number of matching devices and writes nothing; otherwise at most `count`
records are copied to `buf`, and a null `buf` is `EFAULT`. `class == 0` lists
every device; any other value lists the devices of that class, and a class no
device has gives an empty list (`src/syscall/microkernel/device.rs`,
`src/hardware/broker/table/list.rs`).

`DeviceRecord` is 176 bytes and `Bar` 24 bytes, both `repr(C)`
(`src/hardware/broker/device/record.rs`, `device/bar.rs`):

```text
DeviceRecord                       Bar
  0  u64 device_id                   0  u64 base
  8  u8  bus_kind                    8  u64 size
  9  u8  pci_class                  16  u32 aux
 10  u8  pci_subclass               20  u8  kind
 11  u8  pci_progif                 21  u8  flags
 12  u32 class                      22  u8  _pad[2]
 16  u16 vendor                     = 24 bytes
 18  u16 device
 20  u32 flags
 24  u8  bar_count
 25  u8  irq_line
 26  u8  irq_pin
 27  u8  _pad1
 28  u32 irq_source
 32  Bar bars[6]
 = 176 bytes
```

- `bus_kind`: 1 PCI, 2 ACPI, 3 virtual, 5 firmware: the boot framebuffer (`device/bus.rs`).
- `bar_count` is the span of BAR slots in use, not a compacted count; the
  hardware BAR index is kept and an empty slot is zeroed.
- `Bar.kind`: 0 none, 1 MMIO, 2 port I/O. `Bar.flags`: 1 prefetchable,
  2 64-bit. `Bar.aux` is zero except on an ACPI LPSS I2C controller, where it
  carries the DesignWare source clock in Hz.
- `flags`: `DEVICE_FLAG_CLAIMED` (1) and `DEVICE_FLAG_DISABLED` (2) are
  defined (`device/flags.rs`); no path sets either, so a listed record never
  reports a claim. `DEVICE_FLAG_DMA_NONCOHERENT` (4) says the DMA of the device
  does not snoop the CPU caches (no `dma-coherent` in the tree, for it or
  its PCI host bridge). Its `MkDmaMap` COHERENT and WC grants come from the
  uncached pool, which the kernel too maps Non-cacheable, and fail with
  `-ENOMEM` when that pool is empty or absent. Its cacheable grants need
  `mk_dma_sync_for_device` before the device reads and
  `mk_dma_sync_for_cpu` after it writes.
- A PCI record carries `irq_line` and `irq_pin` from configuration space and
  `irq_source = irq_line`. An ACPI-bus I2C-HID record gives several fields its
  own meaning (`src/hardware/broker/acpi_i2c/hid_record.rs`).

Class IDs (`src/hardware/broker/class.rs`):

| ID | Class | ID | Class |
|---|---|---|---|
| `0x0001` | RNG | `0x0050` | AUDIO |
| `0x0010` | BLOCK | `0x0060` | SERIAL |
| `0x0020` | NETWORK | `0x0070` | USB_HOST |
| `0x0030` | DISPLAY | `0x0071` | USB_HOST_XHCI (prog-if 0x30) |
| `0x0040` | INPUT | `0x0080` | GPIO_CTRL (ACPI GPIO community) |
| `0x0041` | I2C_HID (ACPI-declared touchpad) | `0xFFFF` | OTHER |

## Claim lifecycle

```text
MkDeviceClaim(device_id: u64) -> epoch                                  MDCL 0x4C43444D
MkDeviceRelease(device_id: u64) -> 0                                    MDRL 0x4C52444D
```

`mk_device_claim`, `mk_device_release`. A claim makes the caller the only holder
of the device and returns the claim epoch, a positive counter drawn fresh for
every claim (`src/hardware/broker/claim/`). Every grant call on the device
names that epoch, so a grant cannot be replayed against a device that was
released and claimed again. Claiming also:

- puts the device in the IOMMU domain of the caller when a remapping unit in
  service covers it (`src/hardware/broker/confine/attach.rs`). A device no unit
  covers stays on physical addresses and the broker logs it; a unit that will
  not take the device refuses the claim with `EPERM`;
- brings the device to power state D0 (`src/hardware/broker/power.rs`);
- makes sure none of its requests are no-snoop
  (`src/hardware/broker/claim/no_snoop.rs`).

`MkDeviceRelease` first turns bus mastering off, then drops the MMIO,
IRQ, DMA and port I/O grants the holder has on the device, then removes the claim and leaves
the IOMMU domain (`src/syscall/microkernel/device.rs`). Process exit does the
same for every claim the capsule held: its MMIO grants and claims go first,
with bus mastering turned off, then its IRQ, DMA and port I/O grants
(`src/process/exit/finalize.rs`).

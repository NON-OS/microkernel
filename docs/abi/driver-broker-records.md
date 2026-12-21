# Driver Broker ABI: Device records and claims

Part of the [Driver Broker ABI](driver_broker_abi.md).

## Device records

```text
MkDeviceList(class: u32, buf: *mut DeviceRecord, count: u64) -> i64     MDLS 0x534C444D
```

`mk_device_list` ([`userland/libc/src/broker/device.rs:24`](../../userland/libc/src/broker/device.rs#L24 "mk_device_list"); number [`src/syscall/microkernel/numbers/hardware.rs:39`](../../src/syscall/microkernel/numbers/hardware.rs#L39 "SYS_DEVICE_LIST")). Returns the number of records written. `count == 0` returns
the number of matching devices and writes nothing; otherwise at most `count`
records are copied to `buf`, and a null `buf` is `EFAULT`
([`src/syscall/microkernel/device_list.rs:37-43`](../../src/syscall/microkernel/device_list.rs#L37-L43 "count")). `class == 0` lists
every device; any other value lists the devices of that class, and a class no
device has gives an empty list ([`src/hardware/broker/table/list.rs:35-40`](../../src/hardware/broker/table/list.rs#L35-L40 "list_by_class")).
The window bases of every record the caller does not hold read zero
(`list_shown`, [`src/hardware/broker/table/list.rs:46`](../../src/hardware/broker/table/list.rs#L46 "list_shown")).

`DeviceRecord` is 176 bytes and `Bar` 24 bytes, both `repr(C)`
([`src/hardware/broker/device/record.rs:71`](../../src/hardware/broker/device/record.rs#L71 "DeviceRecord"), [`src/hardware/broker/device/bar.rs:56`](../../src/hardware/broker/device/bar.rs#L56 "Bar")):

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
 27  u8  numa_node
 28  u32 irq_source
 32  Bar bars[6]
 = 176 bytes
```

The fields are those of [`src/hardware/broker/device/record.rs:29-46`](../../src/hardware/broker/device/record.rs#L29-L46 "DeviceRecord") and [`src/hardware/broker/device/bar.rs:35-47`](../../src/hardware/broker/device/bar.rs#L35-L47 "Bar").

- `bus_kind`: 1 PCI, 2 ACPI, 3 virtual, 4 device tree, 5 firmware: the boot framebuffer ([`src/hardware/broker/device/bus.rs:20-25`](../../src/hardware/broker/device/bus.rs#L20-L25 "BUS_KIND_PCI")).
- `bar_count` is the span of BAR slots in use, not a compacted count; the
  hardware BAR index is kept and an empty slot is zeroed ([`src/hardware/broker/table/pci_record.rs:26-33`](../../src/hardware/broker/table/pci_record.rs#L26-L33 "bar_span")).
- `numa_node` is the proximity domain, 0xFF when unknown or past 254 ([`src/hardware/broker/device/record.rs:42`](../../src/hardware/broker/device/record.rs#L42 "Proximity")).
- `Bar.kind`: 0 none, 1 MMIO, 2 port I/O ([`src/hardware/broker/device/bar.rs:20-22`](../../src/hardware/broker/device/bar.rs#L20-L22 "BAR_KIND_NONE")). `Bar.flags`: 1 prefetchable,
  2 64-bit, 4 a fixed window the function decodes outside its BARs ([`src/hardware/broker/device/flags.rs:21-27`](../../src/hardware/broker/device/flags.rs#L21-L27 "BAR_FLAG_PREFETCH")). `Bar.aux` carries
  the input clock of an I2C controller in Hz, the connection speed of an ACPI I2C-HID device,
  or the bus rate of a device-tree controller, and is zero otherwise ([`src/hardware/broker/device/bar.rs:38-43`](../../src/hardware/broker/device/bar.rs#L38-L43 "aux")).
- `flags` ([`src/hardware/broker/device/flags.rs:28-45`](../../src/hardware/broker/device/flags.rs#L28-L45 "DEVICE_FLAG_CLAIMED")): `DEVICE_FLAG_CLAIMED` (1) is defined, but no path sets it, so a listed
  record never reports a claim. `DEVICE_FLAG_DISABLED` (2) marks a record no claim takes ([`src/hardware/broker/claim/hold.rs:34`](../../src/hardware/broker/claim/hold.rs#L34 "DEVICE_FLAG_DISABLED")).
  `DEVICE_FLAG_EXTERNAL` (4) marks a device behind a port firmware calls external-facing,
  `DEVICE_FLAG_DEPS_UNMET` (8) one whose firmware dependency is missing, and
  `DEVICE_FLAG_IRQ_EDGE` (0x10) and `DEVICE_FLAG_IRQ_ACTIVE_LOW` (0x20) the trigger
  and polarity of an ACPI platform interrupt. `DEVICE_FLAG_DMA_NONCOHERENT` (0x40) says the DMA of the device
  does not snoop the CPU caches ([`src/hardware/broker/table/pci_record.rs:43`](../../src/hardware/broker/table/pci_record.rs#L43 "DEVICE_FLAG_DMA_NONCOHERENT")). Its `MkDmaMap` COHERENT and WC grants come from the
  uncached pool where the architecture needs it, and fail with
  `-ENOMEM` when that pool has no frames (`needs_uncached_frames`, [`src/hardware/broker/dma/map/uncached.rs:26`](../../src/hardware/broker/dma/map/uncached.rs#L26 "needs_uncached_frames"); [`src/hardware/broker/dma/map/alloc.rs:38-43`](../../src/hardware/broker/dma/map/alloc.rs#L38-L43 "uncached_alloc")). Its cacheable grants need
  `mk_dma_sync_for_device` before the device reads and
  `mk_dma_sync_for_cpu` after it writes ([`userland/libc/src/broker/dma_sync.rs:33`](../../userland/libc/src/broker/dma_sync.rs#L33 "mk_dma_sync_for_device"), [`userland/libc/src/broker/dma_sync.rs:45`](../../userland/libc/src/broker/dma_sync.rs#L45 "mk_dma_sync_for_cpu")).
- A PCI record carries `irq_line` and `irq_pin` from configuration space ([`src/hardware/broker/table/pci_record.rs:45-46`](../../src/hardware/broker/table/pci_record.rs#L45-L46 "irq_line")), and
  `irq_source` is the line on x86_64 and riscv64 and the device-tree route on aarch64 ([`src/arch/pci_intx_source.rs:28-39`](../../src/arch/pci_intx_source.rs#L28-L39 "pci_intx_source")). An ACPI-bus I2C-HID record gives several fields its
  own meaning ([`src/hardware/broker/acpi_i2c/hid_record.rs:17`](../../src/hardware/broker/acpi_i2c/hid_record.rs#L17 "hid_record")).

Class IDs ([`src/hardware/broker/class.rs:23-42`](../../src/hardware/broker/class.rs#L23-L42 "RNG"), [`src/hardware/broker/class/ids_acpi.rs:22`](../../src/hardware/broker/class/ids_acpi.rs#L22 "I2C_HID")):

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

`mk_device_claim`, `mk_device_release` ([`userland/libc/src/broker/device.rs:36`](../../userland/libc/src/broker/device.rs#L36 "mk_device_claim"), [`userland/libc/src/broker/device.rs:62`](../../userland/libc/src/broker/device.rs#L62 "mk_device_release"); numbers [`src/syscall/microkernel/numbers/hardware.rs:40-41`](../../src/syscall/microkernel/numbers/hardware.rs#L40-L41 "SYS_DEVICE_CLAIM")). A claim makes the caller the only holder
of the device and returns the claim epoch, a positive counter drawn fresh for
every claim ([`src/hardware/broker/claim/state.rs:34-38`](../../src/hardware/broker/claim/state.rs#L34-L38 "EPOCH"), [`src/hardware/broker/claim/enter.rs:62`](../../src/hardware/broker/claim/enter.rs#L62 "next_epoch")). Every grant call on the device
names that epoch, so a grant cannot be replayed against a device that was
released and claimed again. Claiming also ([`src/hardware/broker/claim/claim.rs:26-62`](../../src/hardware/broker/claim/claim.rs#L26-L62 "claim")):

- puts the device in the IOMMU domain of the caller when a remapping unit in
  service covers it ([`src/hardware/broker/confine/attach.rs:30`](../../src/hardware/broker/confine/attach.rs#L30 "attach")); a unit that will
  not take the device refuses the claim with `EPERM`;
- brings the device to power state D0 ([`src/hardware/broker/power.rs:29`](../../src/hardware/broker/power.rs#L29 "power_on_device"));
- makes sure none of its requests are no-snoop
  ([`src/hardware/broker/claim/no_snoop.rs:33`](../../src/hardware/broker/claim/no_snoop.rs#L33 "snoop_every_request")).

`MkDeviceRelease` first retires the claim, so nothing more is granted, turns bus mastering off, then drops the MMIO,
IRQ, DMA and port I/O grants the holder has on the device, then removes the claim
([`src/hardware/broker/give_back.rs:28-36`](../../src/hardware/broker/give_back.rs#L28-L36 "give_back")). When the last thread of a capsule ends, the
same happens for every claim it held: the claims are retired and each device stopped
first, then its MMIO, IRQ, DMA and port I/O grants go, and the claims last
([`src/process/exit/devices.rs:45-50`](../../src/process/exit/devices.rs#L45-L50 "claims_exit_begin")).

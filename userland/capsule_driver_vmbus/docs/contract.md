# capsule_driver_vmbus: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `MkDeviceList` finds the VMBus root: a `VIRT` record, vendor 0x1414,
  device 0x5642. The kernel registers it once the Hyper-V SynIC is up
  (`src/hardware/broker/vmbus.rs`).
- `MkDeviceClaim` on it; `MkDmaMap` of one coherent 12 KiB grant for the
  the pages of the contact. The record has no PCI address, so the grant device
  address is the guest-physical one the host is told.
- `MkHvPost`, `MkHvRecv` on the root. The kernel posts only the bus
  messages (the contact, the request for offers, a released relid, the
  unload), aimed at VP 0 and SINT 2, naming only pages in the caller
  grants on the root (`src/arch/x86_64/hypervisor/hv/vmbus_out.rs`). A
  channel open, close and GPADLs are its driver alone, and its answers
  never reach the core.
- `MkHvChannel` for each network, SCSI or IDE offer: a record, vendor
  0x1414, device "NE", "SC" or "ID", held for `driver.netvsc0` or
  `driver.storvsc0`. The kernel learns each channel from the host offer
  itself, and refuses any other interface.
- No `MkIrqBind` yet: the vector of the SynIC, 0xC1, has no gate until
  integration. The core polls; the kernel takes a message off the SynIC on
  VP 0, where its end-of-message counts.
- `service:4302:driver.vmbus0` is held to the kernel alone; nothing calls
  the core yet.

## Interface contract

No IPC is served yet. The console lists the bus:
- `driver.vmbus0: VMBus 5.3 on connection 4, 9 channels offered, 3 given to drivers`;
- then one line per channel, for example
  `driver.vmbus0: channel 2: scsi, given to its driver`, or
  `..., sub-channel 1` for a sub-channel;
- a channel the kernel would not give names why (`already given`,
  `not known to the kernel`, `refused`).

Channels are named by interface alone: network, scsi, ide, video,
keyboard, mouse, heartbeat, shutdown, time sync, key-value exchange,
backup (VSS), dynamic memory, file copy, pci, or unknown. Instance GUIDs
are never printed, because they identify the virtual machine.

## Authority

`IPC`, `Memory`, `DeviceEnum`, `Driver`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0x98018`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Mmio`, `Pio`, `Irq`, `Network` or
`FileSystem`.

```text
allowed:   the VMBus root; the contact, offer requests, relid releases, unload;
           giving a storage or network channel its record
forbidden: opening a channel, GPADLs, any host service, the answers of any channel;
           messages the check of the kernel refuses
```

## Privacy and persistence

The host learns that the guest speaks VMBus, the version it agreed, and
where the three pages of the guest are. Nothing else is sent by the core. Only
storage and network drivers open channels, each its own. Heartbeat,
shutdown, time sync, key-value exchange, VSS and dynamic memory stay closed:
the kernel never gives them a record. Ballooning stays off.

Every host message is held to its length before a field is read. At most
64 channels are kept and 16 messages handled a look. Nothing is stored.

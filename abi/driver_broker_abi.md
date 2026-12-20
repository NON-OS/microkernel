# Driver broker ABI

The compact reference for the broker syscalls a driver capsule calls: the
calls and their registers, the device record, the class IDs and the errors.
Every call here is routed to a handler by
`src/syscall/microkernel/dispatch/route.rs`; none returns `-ENOSYS` except the
port I/O calls on an architecture without port I/O. The full description
(what each call checks, the grant rules, the DMA flags, the PCI write
allowlist, debugging) is
[docs/abi/driver_broker_abi.md](../docs/abi/driver_broker_abi.md). The tags
and capability gates are published in [syscalls.toml](syscalls.toml).

## Parts

- [Calls](driver_broker_abi_calls.md)
- [The device record, errors and class IDs](driver_broker_abi_record.md)

## 5. Layout changes

The kernel and the libc define these records separately. The compile-time size
assertions on both sides fail the build when one of them changes size alone.

# Syscalls the kernel dispatches that no userland code references

Counted by `scripts/check_syscall_reach.py`. The number may only go down.

A syscall on this list is implemented, sits in the dispatch table, and is
called by nothing in the tree. That is the shape of the bug that keeps
recurring: MkCapsuleVerify, MkAttestDoc and MkFutexWait were all here until
something needed them and found them unwired.

Current set, and why each is still here:

- `SYS_SET_TLS` (MSTB): the thread support of the std PAL is the intended
  consumer. Check the PAL before treating as dark. (`SYS_THREAD_SPAWN`,
  MTSP, left the list when libc `thread` module wrapped it for no_std
  workers.)
- `SYS_STDOUT_WRITE` (MSOW): std uses `MkProcOutput`. Dark.
- `SYS_DEV_ROOT_REQUEST` (MDRQ): device root handoff. Dark.
- `SYS_USB_PORT_FACTS` (MUPF): the port facts of a USB host (connectable,
  user-visible, internal or external), as capsule_acpi declares them with
  `MkAcpiUsbPorts`. Published under letter F-36 on the
  DeviceEnum gate. F-36 names no reader, and no USB driver or libc
  wrapper asks yet.
- `SYS_NUMA_NODE_OF` (MNNO): the proximity domain of a physical range.
  Added under F-40, published in `abi/syscalls.toml` under
  F-41, on the DeviceEnum gate. F-40: the allocator does not
  consume it; nothing in userland asks yet.
- `SYS_NUMA_DISTANCE` (MNDS): The distance of SLIT between two domains. Same
  commits, letters and gate as MNNO; nothing asks yet.
- `SYS_DEVICE_NODE` (MDNN): the full u32 domain of a device, kept and
  published at a project decision. The device
  record `numa_node` byte, which that decision added to the kernel record and
  the libc mirror, carries the same domain up to 254; nothing asks for
  the full value yet.
- `SYS_NUMA_HMAT` (MNHM): HMAT latency or bandwidth between an
  initiator and a target domain. Published under F-46 on the
  DeviceEnum gate, as MNDS. F-46 keeps the attached initiator for the
  allocator, unused yet; nothing in userland asks yet.
- `SYS_TOOLCHAIN_LIST` (MTCL) and `SYS_TOOLCHAIN_READ` (MTCR): the
  toolchain bundles of the tools partition and their checked bytes
  (adr/0024). Their reader is the vfs mount of `/toolchains`, the next
  unit of that ADR; nothing in userland asks yet.

To lower the baseline, wire a syscall and reduce the number in
`syscall-unreachable-count.txt` in the same commit. To add one, say why
here.

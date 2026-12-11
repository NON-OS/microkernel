# Capsule isolation: The Linux personality sandbox

Part of [Capsule isolation](capsule-isolation.md).

## The Linux personality sandbox

The [Linux personality](../overview/glossary-linux-personality.md#linux-personality),
`capsule_linux`, runs unmodified x86_64 Linux programs as guests and answers
their system calls. [Linux personality](../userland/linux-personality.md) lists
which calls are served and which are refused.

A guest holds nothing. `empty_guest` creates the process, installs an empty
capability set with `install_spawn`, and logs `[FOREIGN] guest pid=<pid>
caps=<mask>` with the mask read back ([`src/process/foreign/spawn_guest.rs:42-59`](../../src/process/foreign/spawn_guest.rs#L42-L59 "install_spawn")).
With no bits, every NONOS call a guest could make fails the cap table, except
`MkTtyQuery`, which only describes the streams of the caller itself
(`src/syscall/contract/cap_table/mk_surface.rs:45-51`).

A NONOS system call number is four ASCII bytes packed by `tag4`
([`src/syscall/abi/tag.rs:23-25`](../../src/syscall/abi/tag.rs#L23-L25 "fn")), so a Linux number never matches one.
`syscall_handler` finds no `SyscallNumber` for it and passes it to `redirect`
([`src/arch/x86_64/syscall/manager/entry.rs:57-71`](../../src/arch/x86_64/syscall/manager/entry.rs#L57-L71 "redirect")). `redirect` parks the guest
thread and wakes its supervisor, the capsule that created it, which answers; a
process with no supervisor gets `ENOSYS` ([`src/process/foreign/trap.rs:31-60`](../../src/process/foreign/trap.rs#L31-L60 "ENOSYS")).

The supervisor needs `ForeignExec` for every call that touches a guest
(`can_foreign_exec` in [`src/syscall/contract/cap_table/mk_device.rs:90-104`](../../src/syscall/contract/cap_table/mk_device.rs#L90-L104 "can_foreign_exec")).
Among the `Capsule.mk` files in this tree, only `capsule_linux` requests it, in
`CAPSULE_REQUIRED_CAPS` ([`userland/capsule_linux/Capsule.mk:48`](../../userland/capsule_linux/Capsule.mk#L48 "CAPSULE_REQUIRED_CAPS")). A supervisor
reaches only its own guests: the map, copy, protect and unmap peer calls start
with `supervised_asid`, which refuses a pid the caller does not supervise
([`src/process/foreign/peer_guard.rs:57-65`](../../src/process/foreign/peer_guard.rs#L57-L65 "supervised_asid")), and `sys_peer_tls` makes the same
check ([`src/process/foreign/peer_tls.rs:24-34`](../../src/process/foreign/peer_tls.rs#L24-L34 "sys_peer_tls")). A peer call touches only the
the user of the guest half and moves at most `MAX_SPAN`, 1 MiB, at a time
([`src/process/foreign/peer_guard.rs:28-39`](../../src/process/foreign/peer_guard.rs#L28-L39 "MAX_SPAN")). One supervisor holds at most
`MAX_GUESTS`, 1024 guests and guest threads; past that a spawn is `EAGAIN`
([`src/process/foreign/room.rs:33-38`](../../src/process/foreign/room.rs#L33-L38 "MAX_GUESTS")).

Inside `capsule_linux`:

- Only the `INSTALL` role asks for `Network`, because a package mirror is
  reached through `net.sockets`, which serves only holders of `Network`
  ([`src/userspace/capsule_linux/roles.rs:42-51`](../../src/userspace/capsule_linux/roles.rs#L42-L51 "Network")). The `RUN` and `TERMINAL` roles
  ask for nothing extra ([`src/userspace/capsule_linux/roles.rs:65-72`](../../src/userspace/capsule_linux/roles.rs#L65-L72 "TERMINAL")).
- `under_root` places every guest path under the root of the family or its private
  directories, and `writable` keeps the shared tree read-only to guests; only an
  install writes it (`userland/capsule_linux/src/linux/file/root.rs:34-65`).
- `not_loopback` refuses a bind or listen outside 127.0.0.0/8 with `EACCES`
  ([`userland/capsule_linux/src/linux/net/policy.rs:32-40`](../../userland/capsule_linux/src/linux/net/policy.rs#L32-L40 "EACCES")), and `refuse_out`
  answers a datagram to anywhere outside the family with `ENETUNREACH`
  ([`userland/capsule_linux/src/linux/net/policy.rs:45-55`](../../userland/capsule_linux/src/linux/net/policy.rs#L45-L55 "ENETUNREACH")).
- The personality holds `Debug` on every build, hardened and air-gapped
  included, because `LINUX_CAPS` names it
  ([`src/userspace/capsule_linux/spawn.rs:39-43`](../../src/userspace/capsule_linux/spawn.rs#L39-L43 "LINUX_CAPS")). `sys_mk_debug` writes its
  lines to the serial console, except during the run of a Terminal (its `linux`
  command, with or without Network, or a Qwen tier), which `is_private_run`
  recognises and whose lines go only to the Terminal
  (`src/syscall/microkernel/debug.rs:61-65`).

## Host tests

Some of these rules are compiled into host test crates by path, so the tests run
the code of the kernel itself. The broker `unconfined_allowed` is mounted as `posture`
in `kernel_proofs` ([`userland/kernel_proofs/src/confine_posture/mod.rs:23-24`](../../userland/kernel_proofs/src/confine_posture/mod.rs#L23-L24 "posture")),
and `held.rs`, with `HELD` and `inbox_admits`, as `held`
(`userland/kernel_proofs/src/ipc_held_tests/mod.rs:23-24`). At this commit
`kernel_proofs` runs 388 tests and all pass.

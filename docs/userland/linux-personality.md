# The Linux personality

NONOS runs unmodified x86_64 Linux programs through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), a [capsule](../overview/glossary-boot-root-record.md#capsule) that answers each Linux system call the kernel hands it, while the program itself holds no capability at all.

How a person runs these programs from the Terminal is on [Linux programs](../using/linux-programs.md). This page is the view of the developer.

## How a Linux program runs

The kernel serves no Linux system call itself. The personality, `capsule_linux`, is the only capsule that holds ForeignExec, the right to create a process the kernel has not verified, build its address space and answer its calls ([`userland/capsule_linux/Capsule.mk:4-9`](../../userland/capsule_linux/Capsule.mk#L4-L9 "ForeignExec"), `ForeignExec`). No other entry in `tools/nix/capsules.json` declares that bit.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
  participant G as guest
  participant K as kernel
  participant L as capsule_linux
  L->>K: mk_foreign_spawn
  G->>K: Linux syscall
  K->>L: ForeignFrame
  L->>K: mk_foreign_reply
  K-->>G: return value
```

1. The personality calls `mk_foreign_spawn`, which makes an empty process with a kernel stack and a [capability word](../overview/glossary-boot-root-record.md#capability-word) of 0 ([`src/process/caps/calls.rs:100-125`](../../src/process/caps/calls.rs#L100-L125 "install_spawn"), `install_spawn`). This [guest](../overview/glossary-dma-pool.md#guest) is supervised by the capsule that made it. One supervisor holds at most 1024 guests and threads; past that the call is `EAGAIN` ([`src/process/foreign/room.rs:33-38`](../../src/process/foreign/room.rs#L33-L38 "MAX_GUESTS"), `MAX_GUESTS`).
2. The personality loads the ELF into the guest and starts it. Before that, a program read from the [file store](../overview/glossary-dma-pool.md#file-store) must prove itself; see [What it runs](linux-personality-guest.md#what-it-runs).
3. When the guest executes `syscall`, the kernel does not recognise the number, parks the guest and wakes its supervisor ([`src/process/foreign/trap.rs:26-57`](../../src/process/foreign/trap.rs#L26-L57 "syscall"), `redirect`).
4. The personality waits for such a trap with `mk_foreign_wait`, at most 250 ms at a time and less when a sleeper, a closing stream or a frame is due sooner, answers it, and between traps settles sleepers, futexes and waits and reaps what has exited ([`userland/capsule_linux/src/linux/serve/loop_impl.rs:20-42`](../../userland/capsule_linux/src/linux/serve/loop_impl.rs#L20-L42 "mk_foreign_wait"), `WAIT_MS`).
5. The answer goes back with `mk_foreign_reply` and the guest resumes with that value in `rax`. A call that has to block, such as a read on an empty pipe or `futex` wait, is parked inside the personality and answered later.

Guest memory is read and written through the kernel, by pid, with `mk_peer_read` and `mk_peer_write` ([`userland/capsule_linux/src/linux/guest/mem_copy.rs:22`](../../userland/capsule_linux/src/linux/guest/mem_copy.rs#L22 "mk_peer_write"), `mk_peer_read`). Each of these calls is gated on ForeignExec; `MkForeignSpawn`, for example, is `MFSP` ([`abi/syscalls.toml:631-634`](../../abi/syscalls.toml#L631-L634 "args"), `MFSP`).

## Parts

- [Which calls are served, and which are refused](linux-personality-calls.md)
- [What a guest runs and sees: files, network, processes, terminals](linux-personality-guest.md)

## Tests

`capsule_linux_proofs` mounts the pure modules of the personality on the host, among them the task limit, the run-request parser, the route choice and the Wayland wire format ([`userland/capsule_linux_proofs/src/linux/call/mod.rs:55`](../../userland/capsule_linux_proofs/src/linux/call/mod.rs#L55 "tasks"), `tasks`). Its 369 tests passed in the flake checks on this commit.

## See also

- [Linux programs](../using/linux-programs.md)
- [Local AI](../using/local-ai.md)
- [Capsule isolation](../security/capsule-isolation.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [IPC services](ipc-services.md)

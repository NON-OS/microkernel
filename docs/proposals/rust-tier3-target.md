# Proposal: NØNOS as a tier 3 Rust target

Status: proposal. Nothing here has been sent upstream. Sending it is the
decision of the project, and three questions below are for the project to answer
first.

## What is asked

Two targets under the Rust target tier policy, at tier 3:
`x86_64-unknown-nonos` and `aarch64-unknown-nonos`. Tier 3 means the
targets live in the Rust tree, build with `-Zbuild-std`, and carry no
promise that they build or pass tests. Nothing upstream ships for them.

## What exists today

Every NØNOS program that uses `std` is built against the targets
described here. They are custom target specs out of tree:

| Piece | Where |
|---|---|
| Target specs | `userland/x86_64-nonos-user.json`, `userland/aarch64-nonos-user.json` |
| The std platform layer (PAL) | `toolchain/nonos-std/sys/` |
| The script that applies it to a pinned `rust-src` | `toolchain/nonos-std/apply.sh` |
| The start object (`_start`, argv, the heap) | `toolchain/nonos-rt` |
| The system calls it uses | `abi/syscalls.toml`, held stable by `scripts/check_abi_stable.py` |
| The services it talks to (files, sockets, names) | `abi/services.toml` |
| What is real and what is not, call by call | `toolchain/nonos-std/README.md` |

The PAL makes no C library calls. Every request goes through a raw system
call or an IPC call to a service, so the target needs no libc in the tree.

The specs differ only where the architectures do. The x86_64 one uses the
red zone and 64-bit atomics. The aarch64 one disables the red zone and uses
128-bit atomics. Both are static-pie, linked by `rust-lld` with
`-nostdlib`, with inline stack probes and frame pointers kept.

## What std does on NØNOS

These areas are real: threads and their names, thread locals and their
destructors, the futex-backed locks, time, randomness, environment and
arguments, files (including times, locks, permissions, `create_new` and
`try_clone`), TCP and UDP (timeouts, nonblocking mode, peek, shutdown and
`try_clone`), DNS, `process::Command` with piped stdio, guard-paged stacks,
and unwinding and backtraces for programs built with `panic_unwind`.

These areas answer `Unsupported`, and the README names each one:

- pipes;
- symbolic and hard links, which the file store does not have;
- IPv6 and multicast, as the network stack is IPv4 only;
- the local address of a connection, which the socket service does not report.

## What changes in the tree

The out-of-tree layer becomes ordinary std code under `library/std/src/sys/`.
The 32 edits of the script to the files of std itself fall into three groups:

1. **One arm per platform switch.** These are the `cfg_select!` arms in
   `sys/{alloc,args,env,fd,fs,io,net,pal,process,random,stdio,thread,thread_local}`.
   Each names `target_os = "nonos"`, as Hermit and Xous already have theirs.
2. **Edits that work around `target_os = "none"`.** The local spec keeps
   `os: "none"` and tells NØNOS apart by vendor. For example, the "no
   unwinder" arm of unwind names `target_os = "none"`, so the script carves NØNOS out
   of it. With `target_os = "nonos"` these edits go away.
3. **`os::fd`.** The descriptor plumbing, its seam for an fd-based reactor,
   and the Unix path rule that a root alone makes a path absolute.

Unwinding uses the pure-Rust `unwinding` crate, which is already in
`library/Cargo.lock` for Xous. The backtrace walk (`backtrace/nonos.rs`)
goes into the vendored backtrace crate. That crate takes PRs separately,
which the upstream PR must account for.

The start object is a real dependency. Upstream would carry it as the
`crt` objects of the target, or as an entry point in the PAL that the kernel
calls, as the Hermit `runtime_entry` is. Which of the two is a question for the reviewers of the target.

## The tier 3 requirements, one by one

- **Designated developers.** At least one person must be named, who will be
  pinged on breakage. *Open: the project names them.*
- **Naming.** `<arch>-unknown-nonos`, with `target_os = "nonos"`. The
  vendor `unknown` follows the existing targets.
- **No legal or licensing barriers.** The target needs no proprietary
  component. The PAL would be contributed under the licences of std, MIT and
  Apache-2.0, while NØNOS itself is AGPL-3.0. *Open: the copyright holders
  must agree to that relicensing of the PAL files.*
- **No new burden on other targets.** Every change is a new `cfg` arm, or a
  narrowing of an arm that named `target_os = "none"`. No code path of
  any other target changes.
- **std, or not.** std is supported as described above. `core` and `alloc`
  build with no change.
- **Building.** `-Zbuild-std=std,panic_abort` or
  `-Zbuild-std=std,panic_unwind`, plus the start object. No host tools
  beyond `rust-lld`.
- **Testing.** Tier 3 asks for none. A tier 2 request later would need a CI
  runner able to boot NØNOS under QEMU and run the tests of std itself there. The
  A1 gate of the release is the suite of std run on a booted image, and its pass
  count is the evidence a tier 2 request would cite. *Open: that count has
  not been taken yet.*

## Before it is sent

1. The three open items above are answered.
2. Each gap in the `Unsupported` list is closed, or stated in the
   platform-support page of the target.
3. The local specs move to `os: "nonos"` first, so the tree tests what
   upstream would carry, and the group 2 edits are removed.
4. The pass count of the suite from a booted image goes into the platform page.

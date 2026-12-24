# Rust

This page is for a developer who writes a Rust program with `std` for NONOS. Such a program is an ordinary `use std::...` crate: the NONOS platform layer in `toolchain/nonos-std` gives `std` its backends, and the start object of `toolchain/nonos-rt` starts it. The `no_std` route of most capsules, `nonos_libc` and `nonos_runtime`, is on [libc and the Rust runtimes](../libc.md). Status: passed. The std test suite booted 502 of 504 tests with 0 failed, against 511 of 512 on Linux, and [row O-R1](../../release/0.9.4/os-apps.md#runtimes-and-compilers) records it as passed.

## Build

```
toolchain/nonos-pack.sh <crate-dir>
```

`nonos-pack.sh` applies the platform layer to the pinned `rust-src` (`toolchain/nonos-std/apply.sh`), builds the start object, then the crate with `-Zbuild-std=std,panic_abort` for `userland/x86_64-nonos-user.json` ([`toolchain/nonos-pack.sh:10-19`](../../../toolchain/nonos-pack.sh#L10-L19 "build-std")). The program is the one executable it finds in `target/x86_64-nonos-user/release` of the crate ([`toolchain/nonos-pack.sh:43-47`](../../../toolchain/nonos-pack.sh#L43-L47 "x86_64-nonos-user")). The script builds for x86_64; a capsule built by the make template takes the machine of `NONOS_USER_TARGET`.

## Hello world

```rust
fn main() {
    println!("hello from NONOS");
}
```

In a crate directory `hello` whose `Cargo.toml` names the package and no dependency, the command is `toolchain/nonos-pack.sh hello`. `println!` writes stdout through MkStdoutWrite; the serial console sees it too only when the capsule holds Debug.

## How a call reaches NONOS

The layer does not go through the C library. One function, `trap`, holds the kernel entry for each machine ([`toolchain/nonos-std/sys/pal/nonos/trap.rs:34-47`](../../../toolchain/nonos-std/sys/pal/nonos/trap.rs#L34-L47 "svc #0")). Files go to `vfs_pool`, sockets to `net.sockets` and names to `net.dns` by IPC; threads are MkThreadSpawn and locks the kernel futex. [`toolchain/nonos-std/README.md`](../../../toolchain/nonos-std/README.md) has one row per part of `std` and what backs it.

## Not served

| What | Answer | Code |
|---|---|---|
| `fs::hard_link` | `ErrorKind::Unsupported`: the store keeps no hard links; `symlink` and `read_link` are served by `vfs_pool` | [`toolchain/nonos-std/sys/fs/nonos/ops/links.rs:59-60`](../../../toolchain/nonos-std/sys/fs/nonos/ops/links.rs#L59-L60 "unsupported") |
| an IPv6 address | an error: the network stack is IPv4 | [`toolchain/nonos-std/sys/net/connection/nonos/transport/addr.rs:29`](../../../toolchain/nonos-std/sys/net/connection/nonos/transport/addr.rs#L29 "ipv6 unsupported") |
| `process::Command` without ProcessSpawn | the raw OS error EPERM, of kind `PermissionDenied`, asked before the spawn, since a call outside the manifest ends the capsule | [`toolchain/nonos-std/sys/process/nonos/calls.rs:73-76`](../../../toolchain/nonos-std/sys/process/nonos/calls.rs#L73-L76 "holds_spawn") |
| unwinding by default | a capsule is `panic=abort` unless its `CAPSULE_BUILD_STD` names `panic_unwind` | [`nonos-mk/capsule.mk:82-83`](../../../nonos-mk/capsule.mk#L82-L83 "CAPSULE_BUILD_STD") |
| signals | none reach a native process | [the system call layer](system-calls.md) |

`process::Command` with ProcessSpawn starts a signed program through MkProcSpawn, with piped stdin, stdout and stderr, `wait` and `kill`.

## Into an image

A `std` crate with a directory of its own becomes a capsule through the template, with `CAPSULE_BUILD_STD := std,panic_abort` in its `Capsule.mk` ([`userland/capsule_std_proof/Capsule.mk:7`](../../../userland/capsule_std_proof/Capsule.mk#L7 "CAPSULE_BUILD_STD")); the template builds core and alloc alone when the variable is not set ([`nonos-mk/capsule.mk:83`](../../../nonos-mk/capsule.mk#L83 "core")). The development tool `std-tests` builds the std test suite with `std,panic_unwind,test` ([`userland/capsule_std_tests/Capsule.mk:8`](../../../userland/capsule_std_tests/Capsule.mk#L8 "panic_unwind")). The rest of the path is [Putting a program into an image](capsules.md). An unmodified crates.io program is built by a rule of its own in `mk/20-build.mk` and copied in, as `ripgrep` is.

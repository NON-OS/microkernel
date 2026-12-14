![NØNOS · Privacy. Proofs. Software.](assets/banner.png)

NØNOS is an operating system for x86_64 computers, built on a capability
microkernel in Rust. The kernel runs in ring 0. Drivers, services and
programs run in ring 3 as capsules. A capsule spawned from a signed manifest
holds at most what that manifest declares; a local build or a copy of a
running program holds what its admission granted.

![The NØNOS desktop after first-boot setup](docs/media/desktop.jpg)

## What it guarantees, and where

| Property | Where the code holds it |
|---|---|
| A system call is refused with EPERM when the caller does not hold its capability; a native capsule that calls outside its signed manifest is ended with SIGSYS | [`src/syscall/contract/dispatch.rs:35`](src/syscall/contract/dispatch.rs#L35 "dispatch"); [`src/syscall/contract/deny/verdict.rs:44`](src/syscall/contract/deny/verdict.rs#L44 "verdict") |
| A capsule spawned from a manifest starts with at most its required capabilities plus the optional ones its grant names; the sign mask, the workbench rule and the boot profile can remove bits, and a request over the image ceiling refuses the spawn | [`src/security/capsule_manifest/verify/caps_bits.rs:45`](src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps"); [`src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs:58`](src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L58 "words"); [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:71`](src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L71 "image_ceiling::gate") |
| A later grant stays inside the envelope the manifest declares | [`src/syscall/microkernel/capability/grant_rule.rs:48`](src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope") |
| The loader resets the machine rather than start a kernel whose measurement is not enrolled under the boot root; a release build checks its STARK proof, a development build (`dev-attest`) the path alone | [`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset"); [`nonos-bootloader/src/kernel_verify/trailer.rs:31`](nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest") |
| A capsule spawned from a manifest runs only when its trailer verifies for its own measurement, its required capabilities and the policy epoch; a copy of an admitted program runs under that admission, with no trailer of its own | [`src/security/capsule_attest/verify.rs:44`](src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest"); [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs:18`](src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L18 "no certificate, manifest or trailer") |
| A Linux program that opens an internet socket or calls `execve` without the grant gets EACCES and a logged line from the Linux personality, a ring 3 capsule | [`userland/capsule_linux/src/linux/net/socket.rs:38`](userland/capsule_linux/src/linux/net/socket.rs#L38 "refuse"); [`userland/capsule_linux/src/linux/call/spawn/exec.rs:41`](userland/capsule_linux/src/linux/call/spawn/exec.rs#L41 "refuse") |

The capability set has 52 bits, defined once in
[`abi/caps.toml`](abi/caps.toml). What the design does not cover is listed
in [the threat model](docs/overview/threat-model.md) and
[protections and limits](docs/security/protections-and-limits.md).

![Ring 0 holds the kernel; drivers, services and programs run in ring 3 and reach it through one checked system call](docs/media/diagram-layers.svg)

*The kernel in ring 0 and everything else in ring 3. Source:
[the architecture](docs/overview/architecture.md).*

## Results for 0.9.4

Copied from [the runtime rows](docs/release/0.9.4/os-apps.md), the single
source for these numbers. A row is passed only when its gate ran on a booted
image from main, with the commit, the image sha256 and the log
([the gate rules](docs/release/0.9.4-gates.md)).

| Row | Suite | NØNOS | Linux, same machine | Status |
|---|---|---|---|---|
| O-R1 | Rust std test suite | 498 of 504 booted | 511 of 512 | built |
| O-R2 | C, libc-test 63e36e9, under KVM | 305 pass of 343 | 316 pass of 343 (musl 1.2.6) | open |
| O-R3 | C++, libc++ std/containers | a runner of 1521 tests built, not yet run on a booted image | | open |
| O-R4 | Go, `go test std` | batches 1 to 3 of 22, the third cut short: 4,795 tests pass, 13 fail, 216 skip | 258 pass, 2 fail, 121 skip | open |
| O-R5 to O-R16 | Python, JavaScript, WASM, Zig, Java, Ruby, toolchains that build on NØNOS, Linux call coverage, aarch64, `nonos dev`, the SDK | | | open |

On libc-test, 301 tests pass on both systems, 4 pass only on NØNOS and 15
pass only on Linux (`tools/nonos_libc_compare`). Every other 0.9.4 row, by
part, is in [the release table](docs/release/0.9.4/README.md).

## Read on

| You want to | Start at |
|---|---|
| boot NØNOS from a stick, install it and use it | [A user](docs/README-user.md) |
| write a program that runs as a capsule | [A capsule developer](docs/README-capsule-developer.md) |
| make a device work | [A driver developer](docs/README-driver-developer.md) |
| change the kernel | [A kernel developer](docs/README-kernel-developer.md) |
| check what NØNOS claims and where the claims stop | [A security reviewer](docs/README-security-reviewer.md) |
| put a Linux program in the Marketplace | [A packager](docs/README-packager.md) |

Every page is listed in [the documentation index](docs/README.md).

## Build it

Nix with flakes is the only requirement, on Linux or on a Mac with Apple
silicon; on Windows, inside WSL2 or the devcontainer in `.devcontainer/`.

```
make                 # the kernel, every capsule, the Linux userland, the loader
make check           # every proof crate and every static check
make dev-image       # a development image with throwaway keys
make dev-boot        # boot it under QEMU
```

`make` builds offline in the Nix sandbox from inputs pinned by hash and
ends with a receipt of every artifact by sha256; it prints `REPRODUCED`
when a receipt `receipts/<profile>.json` is committed and the bytes match it. No build holds
a key. `make seal` enrolls, signs and packs an image and needs the release
keys. The targets are listed in the `Makefile` header and in
[make targets](docs/build/make-targets.md); the whole flow, from a fresh
machine to an installed disk, is in [Build NØNOS](docs/build/README.md).

## Report and contribute

A vulnerability goes through [SECURITY.md](SECURITY.md). A change starts at
[CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

AGPL-3.0-or-later. Redistributable device firmware is not part of the source
and carries its own terms.

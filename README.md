![NØNOS · Privacy. Proofs. Software.](assets/banner.png)

NØNOS is an operating system for x86_64 computers, built on a capability
microkernel in Rust. The kernel runs in ring 0. Drivers, services and
programs run in ring 3 as signed capsules, and each capsule holds only the
capabilities its verified manifest declares.

![The NØNOS desktop after first-boot setup](docs/media/desktop.jpg)

## What it guarantees, and where

| Property | Where the code holds it |
|---|---|
| A call that needs a capability the process token lacks returns EPERM | `require_capability`, [`src/syscall/dispatch/util.rs:30`](src/syscall/dispatch/util.rs#L30 "require_capability") |
| A capsule starts with no more than its required capabilities plus the optional ones its grant names, and a later grant stays inside what its manifest declares; the sign mask, the workbench rule and the boot profile can remove more | `install_caps`, [`src/security/capsule_manifest/verify/caps_bits.rs:45`](src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps"); [`src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs:58`](src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L58 "words"); [`src/syscall/microkernel/capability/grant_rule.rs:48`](src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope") |
| The loader resets the machine rather than start a kernel whose measurement is not enrolled under the boot root; a release build checks its STARK proof, a development build (`dev-attest`) checks the path alone | `attest_kernel`, [`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset"); [`nonos-bootloader/src/kernel_verify/trailer.rs:31`](nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest") |
| A capsule is spawned only when its trailer verifies for its own measurement, granted capabilities and epoch: a path to the shipped policy root, or a path or local-build tag under a root enrolled on this machine | `verify_capsule_digest`, [`src/security/capsule_attest/verify.rs:44`](src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest") |
| A Linux program asking for a socket or `execve` outside its box gets EACCES and a logged line | `refuse`, [`userland/capsule_linux/src/linux/app/gate.rs:53`](userland/capsule_linux/src/linux/app/gate.rs#L53 "refuse") |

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

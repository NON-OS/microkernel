![NØNOS · Privacy. Proofs. Software.](assets/banner.png)

**NØNOS is an operating system in which every program runs inside a box it
cannot open, and every claim about that box points at the line of code that
keeps it.**

A capability microkernel in Rust runs alone in ring 0. Drivers, services and
applications run in ring 3 as *capsules*: signed programs that hold the
rights their manifest declares and nothing more. Linux programs run too, in
the same kind of box.

[Documentation](docs/README.md) · [Install](docs/README-user.md) ·
[Security model](docs/README-security-reviewer.md) ·
[0.9.4 status](docs/release/0.9.4/README.md) · [Report a flaw](SECURITY.md)

![The NØNOS desktop after first-boot setup](docs/media/desktop.jpg)

## How a program reaches the machine

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    fw["UEFI firmware"]:::trusted --> ld["NØNOS loader<br/>measures the kernel"]:::trusted
    ld -->|"enrolled measurement"| k["microkernel<br/>ring 0"]:::ring0
    ld -.->|"unknown kernel"| rst["machine reset"]:::refused
    m["signed manifest<br/>+ proof trailer"]:::trusted --> k
    k -->|"spawn: rights from the manifest"| c["capsule<br/>ring 3"]:::ring3
    c -->|"system call"| chk{"holds the<br/>capability?"}:::ring0
    chk -->|"yes"| svc["kernel service"]:::ring0
    chk -.->|"no"| eperm["EPERM, or SIGSYS<br/>outside the manifest"]:::refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## What it guarantees

Each line is enforced in code, linked on the right. Where the guarantees
stop is written down too: [threat model](docs/overview/threat-model.md),
[protections and limits](docs/security/protections-and-limits.md).

| Guarantee | Code |
|---|---|
| A system call without its capability is refused with EPERM; a native capsule that calls outside its manifest is ended with SIGSYS | [dispatch](src/syscall/contract/dispatch.rs#L35 "dispatch") · [verdict](src/syscall/contract/deny/verdict.rs#L44 "verdict") |
| A capsule starts with at most the rights its manifest requires, plus the optional ones its grant names; a request over the image ceiling refuses the spawn | [install_caps](src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps") · [ceiling](src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L71 "image_ceiling::gate") |
| A later grant never leaves the envelope the manifest declares | [within_envelope](src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope") |
| The loader resets the machine before it starts a kernel whose measurement is not enrolled; a release build also checks the kernel STARK proof | [kernel gate](nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset") · [trailer](nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest") |
| A capsule spawned from a manifest runs only when its proof trailer verifies for its own measurement, its rights and the policy epoch | [verify](src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest") |
| A Linux program that opens an internet socket or calls `execve` without the grant gets EACCES, and the refusal is logged | [socket](userland/capsule_linux/src/linux/net/socket.rs#L38 "refuse") · [exec](userland/capsule_linux/src/linux/call/spawn/exec.rs#L41 "refuse") |

The 52 capability bits are defined once, in [`abi/caps.toml`](abi/caps.toml).

<table>
<tr>
<td width="50%"><img src="docs/media/keepassxc-in-its-box.jpg" alt="KeePassXC running in its capsule box, with the rights it holds listed"><br><sub>A Linux program in its box, with the rights it holds.</sub></td>
<td width="50%"><img src="docs/media/refusals.jpg" alt="Refused calls and the errno each program receives"><br><sub>Refused calls, and the errno each program sees.</sub></td>
</tr>
</table>

## Release 0.9.4

0.9.4 ships when every row of [the release gates](docs/release/0.9.4-gates.md)
has passed on one booted image, with the commit, the image hash and the log.
The runtime numbers below are copied from
[their single source](docs/release/0.9.4/os-apps.md).

| Suite | NØNOS, booted | Linux, same machine | Status |
|---|---|---|---|
| Rust std test suite | 498 of 504 | 511 of 512 | built |
| C, libc-test 63e36e9 (KVM) | 305 pass of 343 | 316 of 343 (musl 1.2.6) | open |
| C++, libc++ containers | a runner of 1521 tests built, not yet booted | | open |
| Go, `go test std` | batches 1 to 3 of 22: 4,795 pass, 13 fail | 258 pass, 2 fail | open |

Python, JavaScript, WASM, Zig, Java, Ruby, self-hosting toolchains, aarch64
and the SDK are open. Every row, by part, is in
[the release table](docs/release/0.9.4/README.md).

## Build and boot

Nix with flakes is the only requirement: Linux, a Mac with Apple silicon, or
WSL2 and the devcontainer in `.devcontainer/` on Windows.

```
make              # kernel, every capsule, the Linux userland and the loader
make check        # every proof crate and every static check
make dev-image    # a development image with throwaway keys
make dev-boot     # boot it under QEMU
```

The build is offline, from inputs pinned by hash, and ends with a receipt of
every artifact by sha256; it prints `REPRODUCED` when the bytes match a
committed receipt. No build holds a key: `make seal` signs a release and
needs the release keys. From a fresh machine to an installed disk:
[Build NØNOS](docs/build/README.md).

## Find your way

| You want to | Start at |
|---|---|
| boot NØNOS from a stick, install it and use it | [User guide](docs/README-user.md) |
| write a program that runs as a capsule | [Capsule developer](docs/README-capsule-developer.md) |
| make a device work | [Driver developer](docs/README-driver-developer.md) |
| change the kernel | [Kernel developer](docs/README-kernel-developer.md) |
| check what NØNOS claims, and where the claims stop | [Security reviewer](docs/README-security-reviewer.md) |
| put a Linux program in the Marketplace | [Packager](docs/README-packager.md) |

## Contribute, report, licence

Changes start at [CONTRIBUTING.md](CONTRIBUTING.md); vulnerabilities go
through [SECURITY.md](SECURITY.md). NØNOS is AGPL-3.0-or-later.
Redistributable device firmware is not part of the source and carries its
own terms.

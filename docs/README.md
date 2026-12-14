# NØNOS documentation

NØNOS is an operating system for x86_64 computers, built on a capability
microkernel in Rust. Drivers, services and programs run in ring 3 as signed
capsules that hold only the capabilities their verified manifests declare.
A page states what the code on `main` does and cites the file and line; when
a page and the code disagree, the code is what runs.

## By reader

| Reader | Path |
|---|---|
| A user: boot from a stick, set up, install, use the desktop | [README-user.md](README-user.md) |
| A capsule developer: write, sign and ship a program | [README-capsule-developer.md](README-capsule-developer.md) |
| A driver developer: claim a device through the broker | [README-driver-developer.md](README-driver-developer.md) |
| A kernel developer: boot, memory, capabilities, IPC, spawn | [README-kernel-developer.md](README-kernel-developer.md) |
| A security reviewer: the claims, what holds each one, where they stop | [README-security-reviewer.md](README-security-reviewer.md) |
| A packager: a Linux program in the Marketplace | [README-packager.md](README-packager.md) |

## Every page, by part

| Part | Index |
|---|---|
| What NØNOS is, and installing it | [README-what-nonos-is.md](README-what-nonos-is.md) |
| Using NØNOS | [README-using-nonos.md](README-using-nonos.md) |
| The kernel | [README-kernel.md](README-kernel.md) |
| Drivers | [README-drivers.md](README-drivers.md) |
| Userland | [README-userland.md](README-userland.md) |
| Architectures | [README-architectures.md](README-architectures.md) |

## The 0.9.4 release

The release rows, each with its gate and its status, are in
[release/0.9.4/README.md](release/0.9.4/README.md). The rules a row must meet
before it counts as passed are in [release/0.9.4-gates.md](release/0.9.4-gates.md).

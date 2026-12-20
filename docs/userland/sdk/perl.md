# Perl

This page is for a developer who writes Perl for NONOS. Perl 5.42.3 is built as native NONOS programs on the NONOS C library, `perl` with the XS extensions of `ext.list` linked in, and `miniperl`; the Perl source is compiled as released, with no patch (`userland/nonos_perl`). Status: built. Booted on 2026-12-15: total 202, pass 177, fail 0, skip 25, the same as Linux ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_perl/build.sh target/nonos_perl
```

`build.sh` fetches the pinned release, refuses it unless its sha256 is the pinned one, and builds the same release for the build machine first ([`userland/nonos_perl/build.sh:4`](../../../userland/nonos_perl/build.sh#L4 "out-dir")). Configure runs only there, since its probes run the programs they build; the NONOS `config.sh` is written from that one with the lines of `config.nonos`, and the build of NONOS runs no program of its own. Every object is held to the native check. For aarch64: `NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_perl/build.sh target/nonos_perl-aarch64 aarch64`.

## Hello world

```perl
print "hello from NONOS\n";
```

A script needs no build step; on NONOS no capsule runs a script of your own yet: see [Into an image](#into-an-image).

## How a call reaches NONOS

Perl is a C program, so every call goes through the C library and `__nonos_syscall` ([the system call layer](system-calls.md)).

## Not served

| What | Why | Code |
|---|---|---|
| XS modules loaded from a file (`DynaLoader`), ithreads | perl is configured without dynamic loading and without threads | [`userland/nonos_perl/host.sh:34`](../../../userland/nonos_perl/host.sh#L34 "-Uusedl -Uuseithreads") |
| `fork`, and with it `system`, backquotes, `open` of a pipe, `exec` | Perl on Unix starts every program through a fork, which the C library answers ENOSYS | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| `IPC::SysV`, `PerlIO::mmap`, `Sys::Syslog`, `threads` | not linked: SysV IPC has no case in the C library, `PerlIO::mmap` was left out while it mapped no file, there is no syslog socket, and no ithreads | [`userland/nonos_perl/ext.list:9-13`](../../../userland/nonos_perl/ext.list#L9-L13 "IPC/SysV") |
| `DB_File`, `GDBM_File`, `NDBM_File` | the libraries they need are not built | [`userland/nonos_perl/ext.list:5`](../../../userland/nonos_perl/ext.list#L5 "DB_File") |

`Socket` is linked, over the IPv4 sockets of the C library.

## Into an image

The capsule built on this runtime is the development tool `perl-test` ([`userland/capsule_perl_test/Capsule.mk:15-16`](../../../userland/capsule_perl_test/Capsule.mk#L15-L16 "perl-test")): perl linked with a runner, with a part of the Perl test suite, the library it loads and the runner carried inside the program and written out under `/tmp/perl-test` at start. A Perl program of its own reaches an image the same way, or as a capsule whose program is the `perl` built here and whose script is in the store; [Putting a program into an image](capsules.md) has the steps.

## Checks

`userland/nonos_perl/test/run.sh` holds the build to the native check and holds the refusals to `test/refused.expected`; `userland/nonos_perl/test/perl-test.steps` drives `perl-test` on a development image.

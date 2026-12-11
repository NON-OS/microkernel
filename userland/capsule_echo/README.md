# capsule_echo

`echo`: its arguments, separated by one space and ended by a newline, on standard output,
as the echo of POSIX writes them. `-n` first leaves the newline out; nothing else is an option,
and no backslash is read as an escape.

## Role

A development test. libc-test `functional/spawn` starts it by name with `posix_spawnp`,
its standard output on a pipe, and reads `hello` and a newline back (release row O-R2).
The C library looks a bare name up under `/capsules` (`userland/nonos_musl/overlay/src/nonos/spawn.c`),
so the store of a development image carries it there, with the other development tests
(`NONOS_STORE_DEV_ENTRIES` in `mk/40-run.mk`).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x19`: CoreExec, Memory and IPC. It writes only to the stream its
parent spawn set, and reads no file and no service; IPC is what registering its service
endpoint at spawn asks of the capsule that serves it (`src/services/registry/policy.rs`, `owner_caps`).

Endpoints: service `service:5234:tool.echo`, reply `reply:5235:endpoint.tool.echo.reply`.

## Build and test

- `cargo test` in this directory: what it writes for each kind of argument list.
- On NONOS: libc-test `functional/spawn`, from `libc-test` in the Terminal.

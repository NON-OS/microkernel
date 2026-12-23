# capsule_echo

`echo` writes its arguments to standard output, separated by one space and ended by a newline,
as the echo of POSIX writes them. `-n` as the first argument leaves the newline out; nothing else
is an option, and no backslash is read as an escape
([`userland/capsule_echo/src/main.rs:5-11`](src/main.rs#L5-L11 "echo [-n] [WORD]...")).

## Role

A development test, not a shipping program. libc-test `functional/spawn` starts it by name with
`posix_spawnp`, its standard output on a pipe, and reads `hello` and a newline back (release
row O-R2)
([`userland/capsule_echo/Capsule.mk:5-7`](Capsule.mk#L5-L7 "posix_spawnp"),
[`userland/capsule_echo/src/tests.rs:5`](src/tests.rs#L5 "as libc-test reads it"),
[`docs/release/0.9.4/os-apps.md:55`](../../docs/release/0.9.4/os-apps.md#L55 "spawn runs against /capsules/echo")).
The C library looks a bare name up under `/capsules`
([`userland/nonos_musl/overlay/src/nonos/spawn.c:274`](../nonos_musl/overlay/src/nonos/spawn.c#L274 "/capsules/%s")),
which is where the store of a development image carries it (see the build table).

## What it does

1. Collects the arguments after the program name
   ([`userland/capsule_echo/src/main.rs:29`](src/main.rs#L29 "skip(1)")).
2. `render` drops a leading `-n` and clears the newline flag; any other first word, or none,
   keeps it ([`userland/capsule_echo/src/main.rs:17-20`](src/main.rs#L17-L20 "Some(first)")).
3. Joins the words with one space and appends `\n` when the flag holds
   ([`userland/capsule_echo/src/main.rs:21-25`](src/main.rs#L21-L25 "join")).
4. Writes the bytes to a locked standard output and flushes; a failed write or flush exits
   with status 1, otherwise the status is 0
   ([`userland/capsule_echo/src/main.rs:30-33`](src/main.rs#L30-L33 "exit(1)")).

It makes no IPC request of its own and opens no file: its one output is the write behind
standard output, the stream its parent set at spawn.

| Arguments | Bytes written | Source |
|---|---|---|
| `hello` | `hello\n`, 6 bytes | [`userland/capsule_echo/src/tests.rs:14-15`](src/tests.rs#L14-L15 "hello_is_six_bytes") |
| `a`, `b c`, empty | `a b c \n` | [`userland/capsule_echo/src/tests.rs:19-20`](src/tests.rs#L19-L20 "words_are_joined_by_one_space") |
| none | `\n` | [`userland/capsule_echo/src/tests.rs:24-25`](src/tests.rs#L24-L25 "no_words_is_a_newline") |
| `-n x` or `-n` | `x`, or nothing | [`userland/capsule_echo/src/tests.rs:29-31`](src/tests.rs#L29-L31 "a_leading_n_leaves_the_newline_out") |
| `x -n` or `a\nb` | `x -n\n`, or `a\nb\n` with no escape read | [`userland/capsule_echo/src/tests.rs:35-37`](src/tests.rs#L35-L37 "n_elsewhere_and_escapes_are_words") |

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x19`, CoreExec, Memory and IPC. It writes only to the stream its
parent set; IPC is what registering its service endpoint at spawn asks
([`userland/capsule_echo/Capsule.mk:19-21`](Capsule.mk#L19-L21 "CAPSULE_REQUIRED_CAPS")).
Endpoints: service `service:5234:tool.echo`, reply `reply:5235:endpoint.tool.echo.reply`
([`userland/capsule_echo/Capsule.mk:17-18`](Capsule.mk#L17-L18 "CAPSULE_SERVICE_ENDPOINT")).
Its one declared IPC peer is `vfs_pool`
([`userland/capsule_echo/Capsule.mk:25`](Capsule.mk#L25 "CAPSULE_IPC_PEERS")).

## Build and image

| Item | Value | Source |
|---|---|---|
| Binary | `echo`, built with `std,panic_abort` | [`userland/capsule_echo/Cargo.toml:12-14`](Cargo.toml#L12-L14 "echo"), [`userland/capsule_echo/Capsule.mk:9`](Capsule.mk#L9 "CAPSULE_BUILD_STD") |
| Release profile | `opt-level = "z"`, LTO, one codegen unit, stripped, abort on panic | [`userland/capsule_echo/Cargo.toml:18-24`](Cargo.toml#L18-L24 "profile.release") |
| Dependencies | none | [`userland/capsule_echo/Cargo.toml:16`](Cargo.toml#L16 "dependencies") |
| Make include | the top-level build reads its `Capsule.mk` | [`mk/20-build.mk:714`](../../mk/20-build.mk#L714 "capsule_echo") |
| Development only | `CAPSULE_DEV_ONLY := 1`: only a development seal enrolls it | [`userland/capsule_echo/Capsule.mk:22-24`](Capsule.mk#L22-L24 "CAPSULE_DEV_ONLY") |
| Signing | a dev-only capsule goes on `NONOS_DEV_CAPSULES`, which no make lane signs or enrolls | [`nonos-mk/capsule.mk:204-211`](../../nonos-mk/capsule.mk#L204-L211 "NONOS_DEV_CAPSULES") |
| Store | `/capsules/echo.elf` with its certificate, manifest and trailer, in `NONOS_STORE_DEV_ENTRIES` | [`mk/40-boot-disk.mk:108`](../../mk/40-boot-disk.mk#L108 "NONOS_STORE_DEV_ENTRIES"), [`mk/40-boot-disk.mk:117-120`](../../mk/40-boot-disk.mk#L117-L120 "/capsules/echo") |
| Host test lane | `test-lane = true` | [`userland/capsule_echo/Cargo.toml:9-10`](Cargo.toml#L9-L10 "test-lane") |

## How a run is judged

On the host, `cargo test` in this directory checks the bytes in the table above. On NONOS the
judge is libc-test `functional/spawn`, run from `libc-test` in the Terminal. The booted run of
2026-12-16 still lists `spawn` among the tests that pass on Linux alone
([`docs/release/0.9.4/runtimes-booted.md:64`](../../docs/release/0.9.4/runtimes-booted.md#L64 "spawn")),
so no log in the tree shows a passing spawn through this program.

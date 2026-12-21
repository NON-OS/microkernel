# capsule_sh

`/bin/sh`: the shell a C program `popen` and `system` start, running the Terminal command
language (`userland/nonos_shell`, the headless session nsh.front also runs).

## Role

A development test. libc-test `functional/popen` runs `sh -c "echo hello"` and reads `hello`
back, then writes `hello` to `sh -c 'read a ; test "x$a" = xhello && kill -USR1 PID'`. The
`read` and `test` run, but `kill` is not one of the language commands and NONOS delivers no
signal from one process to another, so that half fails: a stated divergence of release row
O-R2. The booted libc-test run recorded for that row lists `functional popen` among the tests
that pass only on Linux
([`docs/release/0.9.4/os-apps.md:55`](../../docs/release/0.9.4/os-apps.md#L55 "O-R2")).

## Endpoint and capabilities

| Item | Value |
|---|---|
| Handle | `tool.sh` ([`userland/capsule_sh/Capsule.mk:13`](Capsule.mk#L13 "CAPSULE_HANDLE")) |
| Service endpoint | `service:5236:tool.sh` ([`userland/capsule_sh/Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:5237:endpoint.tool.sh.reply` ([`userland/capsule_sh/Capsule.mk:19`](Capsule.mk#L19 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x59`: CoreExec, IPC, Memory and FileSystem, for the files a builtin reads (`diff`) over `vfs_pool` ([`userland/capsule_sh/Capsule.mk:22`](Capsule.mk#L22 "CAPSULE_REQUIRED_CAPS")) |
| IPC peers | `attest`, `vfs_pool` ([`userland/capsule_sh/Capsule.mk:27`](Capsule.mk#L27 "CAPSULE_IPC_PEERS")) |
| Runtime | Rust `std` with `panic_abort` ([`userland/capsule_sh/Capsule.mk:10`](Capsule.mk#L10 "CAPSULE_BUILD_STD")) |

The endpoint is registered by the build like every capsule, but the binary serves no IPC
protocol: it is a program with arguments, standard input and standard output.

## Invocation

| Command line | Behaviour |
|---|---|
| `sh -c COMMAND` | runs COMMAND a line at a time in one session ([`userland/capsule_sh/src/main.rs:22-23`](src/main.rs#L22-L23 "script")) |
| `sh` | runs standard input the same way, a line at a time, until end of input ([`userland/capsule_sh/src/main.rs:32-40`](src/main.rs#L32-L40 "from_input")) |
| `-c` with no command, or any other first argument | prints a usage line and exits with status 2 ([`userland/capsule_sh/src/main.rs:42-45`](src/main.rs#L42-L45 "usage")) |

A line that is all whitespace is skipped. The status the process ends with is the code `exit`
names, or else the status of the last command
([`userland/capsule_sh/src/run.rs:13-37`](src/run.rs#L13-L37 "script")). A word that is not a
command and not `NAME=VALUE` prints `command not found` and sets status 127
([`userland/nonos_shell/src/session/table/own.rs:46-58`](../nonos_shell/src/session/table/own.rs#L46-L58 "assign")); a line that does not parse sets
status 2 ([`userland/nonos_shell/src/session/mod.rs:97-105`](../nonos_shell/src/session/mod.rs#L97-L105 "run_line")).

## Language and limits

It runs the builtins of the language, `;`, `&&`, `||`, `if`, `for`, `while` and `read`, and
starts no other program. The builtins live in `userland/nonos_shell/src/builtin/`. Each line
runs with a budget of 100 000 steps; a variable holds at most 1024 bytes and a session at most
256 variables ([`userland/nonos_shell/src/session/mod.rs:49-57`](../nonos_shell/src/session/mod.rs#L49-L57 "MAX_STEPS")).

## Host

The shell reaches the machine through the `Host` trait, which `src/host.rs` implements on
`std` ([`userland/capsule_sh/src/host.rs:15-50`](src/host.rs#L15-L50 "Std")):

| Host call | Answer in this capsule |
|---|---|
| random bytes | none, the call returns false |
| wall clock | `SystemTime` since the Unix epoch, in milliseconds |
| uptime, memory, process list | none |
| read a file | `std::fs`, at most `max` bytes; a longer file is refused |
| read a line | standard input up to a newline, which is dropped; end of input ends the script |

Output is written one line at a time to standard output
([`userland/capsule_sh/src/host.rs:55-60`](src/host.rs#L55-L60 "writeln")).

## Images

It is a development capsule: only a development seal enrolls it, and its files reach the store
of only a development image ([`userland/capsule_sh/Capsule.mk:25`](Capsule.mk#L25 "CAPSULE_DEV_ONLY")).

## Build and test

- `cargo test` in this directory runs `src/tests.rs`: the status and output of the lines popen
  hands it, `exit` and the 127 status, `read`, and several lines in one session
  ([`userland/capsule_sh/src/tests.rs:54-75`](src/tests.rs#L54-L75 "popen_reads_hello")). There is no separate proof crate.
- On NONOS: libc-test `functional/popen`, from `libc-test` in the Terminal.

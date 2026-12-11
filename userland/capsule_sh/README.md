# capsule_sh

`/bin/sh`: the shell a C program `popen` and `system` start, running the Terminal command
language (`userland/nonos_shell`, the headless session nsh.front also runs).

## Role

A development test. libc-test `functional/popen` runs `sh -c "echo hello"` and reads `hello`
back, then writes `hello` to `sh -c 'read a ; test "x$a" = xhello && kill -USR1 PID'`. The
first half passes. The second `read` and `test` run, but `kill` is not one of the language
commands and NONOS delivers no signal from one process to another, so that half fails: a stated
divergence (release row O-R2).

`sh -c COMMAND` runs COMMAND a line at a time in one session; `sh` alone runs its standard input
the same way. The status it ends with is `exit`, or else the last command (127 for a name
that is not a command). It runs the builtins of the language, `;`, `&&`, `||`, `if`, `for`, `while`
and `read`, and starts no other program.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`: CoreExec, IPC, Memory and FileSystem, for the files a builtin
reads (`diff`) over `vfs_pool`. Endpoints: service `service:5236:tool.sh`, reply
`reply:5237:endpoint.tool.sh.reply`.

## Build and test

- `cargo test` in this directory: the status and output of the lines popen hands it, and `read`.
- On NONOS: libc-test `functional/popen`, from `libc-test` in the Terminal.

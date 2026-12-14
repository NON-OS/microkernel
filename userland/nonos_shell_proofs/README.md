# nonos_shell_proofs

`nonos_shell_proofs` is the host test crate of [nonos_shell](../nonos_shell/README.md): the shared builtins, the headless session, and the line editor that the GUI Terminal and an `nsh` session both run, checked through a recording `ShellOut`, a scripted `Host` and a terminal model ([`lib.rs:17`](src/lib.rs#L17 "kit")). It proves what each command prints and the status it returns, and what a person sees on the terminal. It is used by no other crate.

## What it proves

| File | Tests | Property |
|---|---|---|
| [`session.rs`](src/tests/session.rs#L17 "headless") | 18 | a typed line runs as the Terminal language reads it: status-gated statements, control flow read before anything runs, pipes through the shared filters |
| [`edit_line.rs`](src/tests/edit_line.rs#L17 "Editing") | 28 | what each key does to the line, history, cuts and undo |
| [`edit_screen.rs`](src/tests/edit_screen.rs#L17 "prompt") | 29 | prompt, colours, cursor, wrapping, resize, output above the line; no byte a terminal would act on |
| [`edit_decode.rs`](src/tests/edit_decode.rs#L17 "decoder") | 14 | every key decodes the same however the bytes are cut; nothing grows past its bound |
| [`edit_complete.rs`](src/tests/edit_complete.rs#L17 "completion") | 10 | Tab completion and its menu |
| [`edit_width.rs`](src/tests/edit_width.rs#L17 "widths") | 3 | character widths match the Unicode Character Database |
| [`term.rs`](src/tests/term.rs#L17 "terminal") | 11 | the shell behind a terminal: what it records, sends and ends with |
| [`pages.rs`](src/tests/pages.rs#L17 "help") | 9 | one help page per command name; every example on them runs |
| [`role_gate.rs`](src/tests/role_gate.rs#L17 "nsh") | 6 | `service` needs IPC and `ping`, `nslookup` need Network in the login role, whatever the host holds |
| [`added.rs`](src/tests/added.rs#L17 "builtins"), [`moved.rs`](src/tests/moved.rs#L17 "builtins") | 8, 6 | builtins added for nsh, and builtins moved out of the Terminal print and return as before |
| [`aliases.rs`](src/tests/aliases.rs#L16 "aliases") | 7 | an alias replaces the first word once, within variable bounds; `type` order |
| [`net.rs`](src/tests/net.rs#L17 "nslookup"), [`service.rs`](src/tests/service.rs#L17 "service"), [`ps.rs`](src/tests/ps.rs#L17 "ps") | 7, 7, 6 | host-backed commands and their refusals |
| [`prove.rs`](src/tests/prove.rs#L16 "prove"), [`verify.rs`](src/tests/verify.rs#L16 "verify") | 6, 2 | a statement is shown proven only when its proof was checked here; exit codes 0, 1, 2 |
| `attest.rs`, `release.rs`, `history.rs`, `read.rs`, `who.rs` | 3 each | `version`, `commands`, `history`, `clear`, `read`, `whoami` |

`fuzz/fuzz_targets/` holds five targets: the decoder, editor keys, typed lines, pastes, and keys into the shell behind a terminal as `nsh.front` runs it ([`term_keys.rs:20`](fuzz/fuzz_targets/term_keys.rs#L20 "front")).

## Run it

```
cargo test --manifest-path userland/nonos_shell_proofs/Cargo.toml
cargo run --manifest-path userland/nonos_shell_proofs/Cargo.toml --bin shell_on_host
```

Run here on 2026-12-14: 192 tests passed, 0 failed. `shell_on_host` runs the editor and headless session in a host terminal with the scripted host, which refuses all but clocks and randomness ([`shell_on_host.rs:17`](src/bin/shell_on_host.rs#L17 "shell")); it was not run here.

## Limits

- The host is scripted; nothing here talks to a booted kernel, the registry or the network.
- The fuzz targets were not run here.
- `attest.rs` and `release.rs` carry the same module doc line.

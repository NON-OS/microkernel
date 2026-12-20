# nonos_shell: output, the headless contract and capabilities

This page covers `out::ShellOut`, the headless consumption contract nsh
adopts, and the capability surface of the crate.

## The output coupling: `out::ShellOut`

The one environment coupling the language exposes is **where output lines go**:

```rust
pub trait ShellOut {
    fn writeln(&mut self, line: &[u8]); // one line; the sink adds its own terminator
}
```

- The GUI terminal implements it over its scrollback `Output`
  (`capsule_terminal/src/command/output/shell_out.rs`): `writeln` pushes a line
  into the scrollback ring, exactly as `Output::writeln` always did.
- A headless `nsh` session implements it over its session byte stream.
- `out::Sink` is a no-op sink (status without text, and for tests).

This mirrors the capsule existing `Output::writeln(&[u8])` one-to-one, so a
builtin migrated from `&mut Output` to `&mut dyn ShellOut` prints the same bytes
in the same order. The shared builtins take `&mut dyn ShellOut`; the terminal
passes its `Output`, an nsh session passes `out::Crlf`, which ends each line
with `\r\n` for the terminal at the other end.

A line can also be written in parts, each with a tone (`out::Tone`: heading,
name, good, bad, quiet): `ShellOut::styled`. A sink that shows no colour
(a pipe, the scrollback, a proof) gets the parts joined, the same line
`writeln` would have had. The shell behind a terminal (`term`) makes each
part safe (`term::visible`) and then colours it for the terminal at hand, so
the colour is the only escape command output can carry. `help`, `ps`,
`attest`, `whoami` and "command not found" use it.

## Headless consumption contract (what nsh adopts)

A headless caller keeps one `session::Session` per connection and hands it
each typed line with an output sink and a `Host`:

```rust
let mut out = nonos_shell::out::Crlf::default();
match session.run_line(line, &mut out, &mut host) {
    Flow::Next => send(&out.0),
    Flow::Exit(code) => end(code),
}
```

A host that has a terminal rather than lines runs `term::TermShell`, which
puts the line editor in front of the session and hands back, in order, the
commands to record, the bytes to send and the exit (nsh.front does this).

`run_line` splits the line into statements (`;`, `&&`, `||`), reads them into
control flow (`if`/`then`/`else`/`fi`, `for NAME in WORDS; do ...; done`,
`while ...; do ...; done`, nested to 16 deep), and runs each simple command
when it is reached: aliases, then `$NAME`/`$?`, then words, then one builtin,
or a builtin whose lines pass the filters after each `|`. A `while` stops
after 10 000 rounds and a line after 100 000 commands. Redirects and
background jobs are refused, since a session holds no filesystem and no job
table. the shell of nsh.front (`capsule_nsh_front/src/shell.rs`) is this loop.

The GUI terminal still runs its own spine (`command::dispatch`), which calls
the shared builtins through the same names.

## Capability surface

A shared builtin reaches the machine only through `Host`, and every `Host`
answer may be None or false. A builtin whose host refuses prints why and
fails; it never assumes a grant. The terminal `Host`
(`capsule_terminal/src/command/host.rs`) answers from the capabilities of the terminal. nsh.front (`capsule_nsh_front/src/shell_host.rs`) answers
randomness, the clocks, memory and the process table, and refuses files,
since it holds no filesystem capability. The kernel hands a process without
AttestRead or ProcessControl each process pid, parent, state and name with
its counters cleared, which is all `ps` prints.

The builtins still in the terminal reach the kernel through `nonos_libc`
under the terminal manifest (`capsule_terminal/Capsule.mk`): FileSystem
(`ls cat cp mv rm mkdir ... cd`), Network (`ping`, `nslookup`,
`nox http/pull/push`, `nym`), AppInstall (`market`), SpawnWindow (`nox install`,
`tool`) and AttestRead (`attest`, `receipt`).

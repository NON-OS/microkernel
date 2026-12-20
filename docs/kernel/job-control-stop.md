# Job control: stopping and continuing a child

A shell stops the program in the foreground on Ctrl-Z, continues it in the
foreground on `fg` and in the background on `bg`. The kernel gives it one
call for that, `MkJob`, which stops or continues one of the
child processes of the caller itself, every thread of it. The arguments of the call, answers and
authority are on [the call](job-control-stop-call.md); this page says how a
stop works and what holds it.

Children running under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality)
are not stopped this way: their supervisor delivers SIGTSTP and SIGCONT
inside the personality, and `MkJob` refuses a foreign guest thread.

The shell line editor reports Ctrl-Z as `Event::Suspend`
(`userland/nonos_shell/src/edit/editor.rs`); the terminal does not yet act
on it (`userland/nonos_shell/src/term.rs`).

## Parts

- [A stop flag beside the state, and stopping a group](job-control-stop-groups.md)
- [Continuing a group, when the parent ends, teardown, and proofs](job-control-stop-continue.md)
- [The call: arguments, answers and authority](job-control-stop-call.md)

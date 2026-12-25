# Job control: stopping and continuing a child

A shell stops the program in the foreground on Ctrl-Z, continues it in the
foreground on `fg` and in the background on `bg`. The kernel gives it one
call for that, `MkJob`, which stops or continues one of the
child processes of the caller itself, every thread of it ([`src/syscall/microkernel/job.rs:25-53`](../../src/syscall/microkernel/job.rs#L25-L53 "sys_job")). The arguments of the call, answers and
authority are on [the call](job-control-stop-call.md); this page says how a
stop works and what holds it.

Children running under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality)
are not stopped this way: their supervisor delivers SIGTSTP and SIGCONT inside the personality
([`userland/capsule_linux/src/linux/pty/disc.rs:38`](../../userland/capsule_linux/src/linux/pty/disc.rs#L38 "SIGTSTP"), [`userland/capsule_linux/src/linux/pty/note.rs:24`](../../userland/capsule_linux/src/linux/pty/note.rs#L24 "SIGCONT")), and `MkJob` refuses a foreign guest thread
([`src/syscall/microkernel/job_decide.rs:97-98`](../../src/syscall/microkernel/job_decide.rs#L97-L98 "foreign")).

The shell line editor reports Ctrl-Z as `Event::Suspend`
([`userland/nonos_shell/src/edit/editor.rs:341`](../../userland/nonos_shell/src/edit/editor.rs#L341 "Suspend")); the terminal does not yet act
on it ([`userland/nonos_shell/src/term.rs:162`](../../userland/nonos_shell/src/term.rs#L162 "Suspend")). The Terminal app does: Ctrl+Z stops the program in front with `MkJob`, and `fg` and `bg` continue it ([`userland/capsule_terminal/src/jobs/pause.rs:69`](../../userland/capsule_terminal/src/jobs/pause.rs#L69 "suspend")).

## Parts

- [A stop flag beside the state, and stopping a group](job-control-stop-groups.md)
- [Continuing a group, when the parent ends, teardown, and proofs](job-control-stop-continue.md)
- [The call: arguments, answers and authority](job-control-stop-call.md)

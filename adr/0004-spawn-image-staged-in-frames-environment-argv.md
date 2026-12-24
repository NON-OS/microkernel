# ADR 0004, environment: the argument words

Part of [the environment page](0004-spawn-image-staged-in-frames-environment.md)
of ADR 0004: what every route makes of the argument words of a start.

Every route reads the argument words as UTF-8 and refuses a word that is
not with EINVAL ([`argv_text.rs:30`](../src/process/core/argv_text.rs#L30 "text_words")):
`MkToolRun` ([`tool_argv.rs:42`](../src/userspace/tool_capsules/tool_argv.rs#L42 "text_words")),
the capsule load ([`args.rs:32`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/args.rs#L32 "text_words")),
`MkProcSpawn` ([`child.rs:90`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L90 "text_words"))
and the `linux` terminal ([`linux_terminal.rs:22`](../src/userspace/tool_capsules/linux_terminal.rs#L22 "text_words")).
A file name of raw bytes is refused, never rewritten: a replaced byte takes
three, so words measured against `ARGV_BYTES_MAX` could pass it once
installed.

An argv too long or of too many words where the call reads its words is
E2BIG: `MkToolRun` holds the header and the words, as they will be
installed, to both bounds
([`run.rs:124`](../src/userspace/tool_capsules/run.rs#L124 "fits_with")),
and the loads count the words before they keep any
([`argv_text.rs:22`](../src/process/core/argv_text.rs#L22 "split_words")).
One found only at the install, where `set_argv` refuses it, fails the
spawn with `SpawnError::Argv`, EINVAL
([`admit.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs#L39 "SpawnError::Argv")):
no process runs with an argv other than the one it was given.

# ADR 0004, environment: the Terminal, no secrets by default

Part of [the environment page](0004-spawn-image-staged-in-frames-environment.md)
of ADR 0004: what the Terminal hands each start, and what it keeps.

The Terminal exports HOME alone
([`new.rs:37`](../userland/capsule_terminal/src/term/state/new.rs#L37 "exported")).
`NAME=VALUE` alone on a line sets a variable that stays in the Terminal;
`export` marks one ([`start_env.rs:75`](../userland/nonos_shell/src/start_env.rs#L75 "export"));
`NAME=VALUE cmd` gives that one start a variable and stores nothing
([`assignments.rs:34`](../userland/capsule_terminal/src/event/assignments.rs#L34 "held")).
Those words are found on the line as typed, before any expansion
([`start_lead.rs:31`](../userland/nonos_shell/src/start_lead.rs#L31 "split")),
and each value is one word, quoted as in POSIX: single-quoted text stands
as it is, the rest expands, and a word that starts with a quote is no
assignment ([`start_lead.rs:55`](../userland/nonos_shell/src/start_lead.rs#L55 "value"));
a value that leaves a quote open, or assignments right before a redirect
or a pipe, refuse the line with status 1. An alias name ends at any blank,
a tab too, in session scripts as in the Terminal.
So a value is never split into words of the command and an expansion
never makes an assignment. Before a built-in that starts nothing they
have no effect. `set`
holds a variable to the same name rule
([`start_env.rs:44`](../userland/nonos_shell/src/start_env.rs#L44 "is_var_name"),
[`set.rs:54`](../userland/capsule_terminal/src/command/builtin/nox/set.rs#L54 "is_var_name"))
and bounds as `export`.
Each tool, each `nonos dev run`, and each load through the installer
(`exec`, `install`, a store tool) the Terminal starts is given the
exported variables and those words
([`start_env.rs:100`](../userland/nonos_shell/src/start_env.rs#L100 "environment"),
[`tool_spawn.rs:51`](../userland/capsule_terminal/src/command/builtin/tool_spawn.rs#L51 "environment"),
[`run_args.rs:43`](../userland/capsule_terminal/src/command/builtin/nox/install/run_args.rs#L43 "environment"));
for `tool.linux`, `tool.qwen` and `tool.model-fetch`, which read no header,
it builds none
([`tool_spawn.rs:47`](../userland/capsule_terminal/src/command/builtin/tool_spawn.rs#L47 "HEADERLESS")).
A tool start with an environment counts its header, the two hwcap words
and its own words against the word bound of the kernel first and says
`ENV_REFUSED` past it
([`start_words.rs:27`](../userland/nonos_shell/src/start_words.rs#L27 "words_fit"),
[`tool_spawn.rs:50`](../userland/capsule_terminal/src/command/builtin/tool_spawn.rs#L50 "words_fit")).
The installer relays the args of a load unchanged, so the header there is
the one of the Terminal.
`env` lists what a start is given; `set` lists every variable. The
userland bounds mirror the kernel, kept equal by
`scripts/check_argv_bound.py`.

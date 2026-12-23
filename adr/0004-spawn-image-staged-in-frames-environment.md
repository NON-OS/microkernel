# ADR 0004, environment: what a start hands a program

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md): the environment
a started program reads as its envp, the one rule every route holds it to,
and its tests.

## The rule

The kernel builds no initial stack. A program reads its environment from
the start header at the front of its argument blob, the words
`\x01nonos-start/1`, `cwd=` and `env=NAME=VALUE` words, then a lone `\x01`,
as nonos-std
([`nonos.rs:72`](../toolchain/nonos-std/sys/args/nonos.rs#L72 "init_start"), [`nonos.rs:83`](../toolchain/nonos-std/sys/args/nonos.rs#L83 "env="))
and crt1 ([`crt1.c:87`](../userland/nonos_musl/overlay/crt/crt1.c#L87 "env=")) read it.
Neither reader needs a `cwd=` word: with none, each asks for its file root
as before. A program that reads its words raw, through `args_into` as
hwreport, model_fetch, the linux capsule and the SDK `env::args` do, is
handed them with a closed header skipped and one with no end word as it
is, as nonos-std reads it
([`bytes.rs:75`](../userland/libc/src/slice/bytes.rs#L75 "args_into"), [`start_header.rs:21`](../userland/libc/src/slice/start_header.rs#L21 "header_end")).
The header is the only carrier. The kernel keeps no environment
of its own: the `envp` field of a process, written empty and read nowhere,
is gone ([`pcb.rs:49`](../src/process/core/pcb.rs#L49 "argv")).

One rule, [`start_env.rs`](../src/process/core/start_env.rs), parsed into a
`StartEnv`, not checked and passed on:

| What | Bound | Refusal |
|---|---|---|
| a name | `[A-Za-z_][A-Za-z0-9_]*`, 1 to [`ENV_NAME_MAX`](../src/process/core/start_env.rs#L13 "ENV_NAME_MAX") 64 bytes ([`start_env.rs:86`](../src/process/core/start_env.rs#L86 "is_name")) | EINVAL |
| a value | UTF-8, at most [`ENV_VALUE_MAX`](../src/process/core/start_env.rs#L15 "ENV_VALUE_MAX") 1024 bytes, the most one shell variable holds; no NUL, as every route splits its words on NUL | EINVAL, E2BIG past the length |
| a word | `NAME=VALUE`, a name given once | EINVAL |
| the count | at most [`ENV_VARS_MAX`](../src/process/core/start_env.rs#L17 "ENV_VARS_MAX") 64 | E2BIG |
| the bytes | at most [`ENV_BYTES_MAX`](../src/process/core/start_env.rs#L19 "ENV_BYTES_MAX") 2048 as `NAME=VALUE\0` words, summed with checked adds ([`start_env.rs:62`](../src/process/core/start_env.rs#L62 "entries")) | E2BIG |
| a header | closed by its end word, each word in it UTF-8 as sent ([`start_header.rs:49`](../src/process/core/start_header.rs#L49 "Malformed"), [`start_header.rs:51`](../src/process/core/start_header.rs#L51 "from_utf8")) | EINVAL |

Every fit keeps room for the `hwcap=` and `hwcap2=` words that `set_argv`
puts after the magic word on aarch64 ([`start_words.rs:34`](../src/arch/aarch64/cpu/start_words.rs#L34 "put")),
47 bytes, on every arch, so the fit is one rule
([`start_header.rs:22`](../src/process/core/start_header.rs#L22 "HWCAP_WORDS")); the start blob of
the Terminal keeps the same room ([`start.rs:31`](../userland/nonos_dev/src/start.rs#L31 "HWCAP_WORDS")).
2048 leaves a header full to every bound, with those words, 1024 bytes of
arguments inside ARGV_BYTES_MAX 4096, held at compile time
([`start_header.rs:25`](../src/process/core/start_header.rs#L25 "assert")).
The whole blob is checked where the words are joined. The errno of each is
[`start_env.rs:34`](../src/process/core/start_env.rs#L34 "errno").

## The routes

- **A baked tool** (`MkToolRun`). Args 5 and 6 are an environment blob of
  `NAME=VALUE\0` words, 0/0 for none
  ([`process.rs:163`](../src/syscall/microkernel/dispatch/process.rs#L163 "sys_tool_run")).
  The kernel copies it once and parses what it copied
  ([`tool_run.rs:102`](../src/syscall/microkernel/tool_run.rs#L102 "start_env"), [`tool_run.rs:113`](../src/syscall/microkernel/tool_run.rs#L113 "read_user_bytes")),
  refuses a header that would not fit beside the arguments
  ([`tool_run.rs:92`](../src/syscall/microkernel/tool_run.rs#L92 "fits_beside")),
  and makes the header itself in front of the words of the caller
  ([`run.rs:121`](../src/userspace/tool_capsules/run.rs#L121 "start_words"), [`start_header.rs:76`](../src/process/core/start_header.rs#L76 "start_words")).
  A caller blob whose first word is in the form of a header is still
  refused ([`tool_argv.rs:39`](../src/userspace/tool_capsules/tool_argv.rs#L39 "START_MARK")):
  only the kernel writes the header of a tool. `tool.linux`, `tool.qwen` and
  `tool.model-fetch` read no header and are given none.
- **`nonos dev run`** (`MkProcSpawn`). The Terminal writes the header
  ([`start.rs:40`](../userland/nonos_dev/src/start.rs#L40 "start_blob"),
  [`start.rs:55`](../userland/capsule_terminal/src/command/builtin/dev/start.rs#L55 "blob"))
  and the kernel reads its `env=` words through the same rule wherever
  args become an argv
  ([`child.rs:86`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L86 "of_header"),
  [`start_header.rs:45`](../src/process/core/start_header.rs#L45 "of_header")),
  which refuses fail closed
  ([`src/syscall/microkernel/proc_spawn/errno.rs:52`](../src/syscall/microkernel/proc_spawn/errno.rs#L52 "refused.errno")).
  The rule reads the bytes the caller sent, before any word is turned
  into text, so the words pass as given once it holds. An argv with no
  header passes as it is; one whose first word is the magic word and that
  has no end word is refused, as crt1 would read every later word as a
  header word and nonos-std would read them as arguments. The capsule load
  reads it the same way ([`args.rs:30`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/args.rs#L30 "of_header")).
- **The installer route** (store tools, `exec`, `install`, through
  `MkCapsuleLoad`). The Terminal puts the header, made by the dev run code
  with no `cwd=` word, in the args of the load, and none with no environment
  ([`run_args.rs:43`](../userland/capsule_terminal/src/command/builtin/nox/install/run_args.rs#L43 "environment"), [`start.rs:44`](../userland/nonos_dev/src/start.rs#L44 "is_empty")).
  The installer relays the args of its sender unchanged, the sender as the parent
  ([`load_by_name.rs:66`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L66 "args"), [`load_by_name.rs:82`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L82 "sender.pid")),
  and the capsule load holds the header to the rule. The route trusts the
  installer to relay them unchanged: one that rewrote the args could give a
  child words its starter never gave, though never past the rule.

## Inheritance and crossing

A program that starts a child hands it its own environment, as on Linux:
nonos-std captures it
([`start_blob.rs:38`](../toolchain/nonos-std/sys/process/nonos/start_blob.rs#L38 "capture"))
and musl writes `__environ`
([`spawn.c:258`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L258 "env="), [`spawn.c:323`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L323 "__environ")),
both into the header the kernel then holds to the rule. That rule holds a
child of a std or musl program too: before, any environment that fit
4096 bytes passed; now more than 64 variables, more than 2048 bytes, or a
name outside `[A-Za-z_][A-Za-z0-9_]*` refuses the start with E2BIG or
EINVAL, fail closed, rather than handing on what the two readers would
take apart. A program that
starts a tool passes its environment to `mk_tool_run_env`
([`tool_run.rs:22`](../userland/libc/src/tool_run.rs#L22 "mk_tool_run_env")).
No environment crosses into a capsule that did not get it from its
starter: the kernel adds none, keeps none, and reads only the words of the
start that made the child.

## No secrets by default

The Terminal exports HOME alone and gives a start a variable only when
asked: [the Terminal page](0004-spawn-image-staged-in-frames-environment-terminal.md). The argument words: [the argv page](0004-spawn-image-staged-in-frames-environment-argv.md).

## Tests

| Test | What it holds |
|---|---|
| [`start_env.rs`](../userland/spawn_bound_proofs/src/tests/start_env.rs) | names, values, count and bytes, duplicates, each errno, the exact header words |
| [`start_header.rs`](../userland/spawn_bound_proofs/src/tests/start_header.rs) | an open header refused, a header word not UTF-8 refused, the fit with the hwcap words, a header read back |
| [`start_env_glue.rs`](../userland/spawn_bound_proofs/src/tests/start_env_glue.rs) | one copy parsed before the start, the bytes as sent parsed before any rewrite, one errno source, no second list of strings in a process |
| `refusal_arms_tests.rs` of `std_pal_proofs`, since removed: std now returns the raw errno ([`errno_tests.rs`](../userland/std_pal_proofs/src/sys/process/errno_tests.rs)) | the line std gave for each errno of the rule named the environment |
| [`start_env.rs`](../userland/nonos_shell_proofs/src/tests/start_env.rs) | HOME alone, `export`, a value past the bound, an assignment for one start, the bounds |
| [`start_lead.rs`](../userland/nonos_shell_proofs/src/tests/start_lead.rs) | assignments found before expansion, a value quoted or not as one word, a quote that starts no assignment, an alias after a tab, one bound for a session and `set` |
| [`start_lead_edges.rs`](../userland/nonos_shell_proofs/src/tests/start_lead_edges.rs) | an open quote and a lead before a redirect or pipe refused, an empty value, a quoted `;`, the tab rule of a session alias |
| [`start_env_tests.rs`](../userland/terminal_line_proofs/src/shell/start_env_tests.rs), [`install_env_tests.rs`](../userland/terminal_line_proofs/src/shell/install_env_tests.rs), [`load_by_name_tests.rs`](../userland/installer_proofs/tests/handlers_host/load_by_name_tests.rs) | the Terminal wiring: routes, `set`, the default, the assignments taken and cleared, the tools given none and their names read from the kernel; an exported variable and an assignment in the args of a load, an unexported one not, the args of before with none, and the header passed on by the installer as sent |
| [`start.rs`](../userland/nonos_dev/tests/start.rs) | the `env=` words of the dev run blob, the header with no `cwd=` and none with nothing, and its bound with the hwcap room |
| [`tests_args.rs`](../userland/kernel_proofs/src/libc_slice/tests_args.rs), [`args_header_tests.rs`](../userland/hwreport_proofs/src/args_header_tests.rs) | `args_into` skips a closed header and keeps one with no end word as words; hwreport asks the same with a header as without |

# Command-line tools: Each tool, with an example

The second part of [Command-line tools](command-line-tools.md).

Every example below writes its own small file in `/home/nonos` with the built-in `echo` first, so it works on a fresh boot.

### grex

`grex` writes one regular expression, anchored with `^` and `$`, that matches every example string it is given.

```sh
echo 2026-10-05 > /home/nonos/dates.txt
echo 2026-10-06 >> /home/nonos/dates.txt
echo 2026-11-01 >> /home/nonos/dates.txt
grex -f /home/nonos/dates.txt
```

Not tested in this release.

`-d` turns digits into `\d`, `-r` folds repeated parts into quantifiers, and `-i` ignores case. A few examples fit on the line itself, as in `grex cat car cart`.

### dotenv-linter

`dotenv-linter check` reads `.env` files and prints one line for each problem: the file, the line number, the name of the check and a message, then a count of the problems found. The upstream checks include `DuplicatedKey` and `LowercaseKey`.

```sh
echo DB_HOST=localhost > /home/nonos/workspace/.env
echo db_port=5432 >> /home/nonos/workspace/.env
echo DB_HOST=example.org >> /home/nonos/workspace/.env
dotenv-linter check /home/nonos/workspace/.env
```

Not tested in this release.

`fix` rewrites the files and makes a backup first unless you add `--no-backup`. `fix --dry-run` prints the fixed text and saves nothing. `diff` compares the keys of the files you name, and `--plain` turns colours off. The upstream check for newer versions is not built in, since the tools are built without their default features.

### pastel

`pastel` shows, converts and mixes colours. A colour can be a name such as `lightslategray`, a hex code such as `#778899`, or `'rgb(119, 136, 153)'`; quote a colour that holds spaces.

```sh
pastel color lightslategray
pastel format hsl lightslategray
pastel format hex lightslategray > /home/nonos/colour.txt
```

Not tested in this release.

`pastel color` describes a colour, `pastel format` converts it, and `pastel mix red blue` blends two. `pastel list` shows the named colours. Always name the colour on the line: with no colour, and the keyboard as its input, `pastel` stops and says that a colour argument needs to be provided.

### jsonxf

`jsonxf` pretty-prints JSON with a two-space indent, or minimises it with `-m`.

```sh
echo '{"name":"nonos","tools":["grex","tokei"]}' > /home/nonos/tools.json
jsonxf -i /home/nonos/tools.json
jsonxf -m -i /home/nonos/tools.json -o /home/nonos/tools.min.json
```

Not tested in this release.

The second line prints the object over several indented lines. The third writes it back on one line to `/home/nonos/tools.min.json`. `-t` sets another indent, and `-s` takes the JSON from the line instead of a file, as in `jsonxf -s '{"a":1}'`. With neither `-i` nor `-s`, `jsonxf` reads the keyboard.

### tokei

`tokei` counts the lines of code, comments and blank lines in a folder, per language.

```sh
tokei /home/nonos/workspace
tokei -o json /home/nonos/workspace > /home/nonos/lines.json
jsonxf -i /home/nonos/lines.json
```

Not tested in this release.

Always give a path: with none, `tokei` does not count the directory of the Terminal. `--files` lists each file, `-s code` sorts by a column (`files`, `lines`, `blanks`, `code` or `comments`), `-t Rust` keeps one language, and `-l` lists the languages `tokei` knows. `-o` writes JSON only. The YAML and CBOR outputs are not built in.

### huniq

`huniq` prints each line of its input once, the first time it sees it. It reads only the keyboard: it takes no file name, `<` is refused, and it cannot follow a `|`. In this release it works on lines you type.

```sh
huniq
```

Not tested in this release.

Type a line and press `Enter`. A line it has not seen before is printed back, and a repeat is not. Press `Ctrl+C` when you are done. `-c`, `-s` and `-S` count and sort, and print only when the input ends, which keyboard input to a tool never does in this release.

For a file, use the built-ins: `sort -u /home/nonos/names.txt` prints each line once, sorted, and `uniq -c /home/nonos/names.txt` counts runs of the same line.

### csview

`csview` draws a CSV file as a table with aligned columns. The first row is the header.

```sh
echo tool,version > /home/nonos/tools.csv
echo grex,1.4.6 >> /home/nonos/tools.csv
echo csview,1.3.4 >> /home/nonos/tools.csv
csview /home/nonos/tools.csv
csview -s markdown /home/nonos/tools.csv > /home/nonos/tools.md
```

Not tested in this release.

`-H` says there is no header row, `-t` reads tab-separated files, `-d ';'` sets another separator, and `-n` numbers the rows. `-s` picks the border: `none`, `ascii`, `ascii2`, `sharp` (the default), `rounded`, `reinforced`, `markdown` or `grid`. The last line above writes a Markdown table, which Files opens in Editor. There is no pager in this build, so a long table scrolls in the Terminal.

## How far this is tested

- The tool table of the Terminal, its refusals of `<` and `|` for tools, and the command line the shell keeps for each tool (`tool_command`) are covered by the `terminal_line_proofs` and `desktop_proofs` [proof crates](../overview/glossary-peer-list.md#proof-crate), which pass on this commit.
- The kernel can run each tool once at boot with `--version`, or `-h` for `jsonxf`, under the `nonos-tool-selftest` feature. No build in this tree turns that feature on.
- No test runs the examples on this page. They follow the code and the options of each tool, and are not tested in this release.

## Where this comes from

- The seven tools: upstream source in `userland/upstream-src`, and each version in the `Cargo.toml` of the tool, for example `userland/upstream-src/jsonxf/Cargo.toml`. One line per tool, with its service and reply ports, in [`userland/apps.list`](../../userland/apps.list). The `nonos-tool-capsules` feature: `Cargo.toml`, with the profiles in `tools/nix/config.nix`.
- From the Terminal: the tool table, `TOOLS` at [`userland/capsule_terminal/src/command/builtin/tool.rs:31-41`](../../userland/capsule_terminal/src/command/builtin/tool.rs#L31-L41 "TOOLS"). The `tools` row of `help`: `userland/capsule_terminal/src/command/builtin/help_tools.rs`. Help for a tool name: `userland/capsule_terminal/src/command/builtin/help_unknown.rs`. Completion: `command_candidates` at [`userland/capsule_terminal/src/event/complete.rs:58-60`](../../userland/capsule_terminal/src/event/complete.rs#L58-L60 "command_candidates").
- From the Launchpad, which only a build with the `desktop-dock` feature has and no image turns on ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")): tiles, `TOOL_APPS` in `userland/capsule_desktop_shell/src/state/tool_apps.rs`. Command line per tile: `tool_command` at [`userland/capsule_desktop_shell/src/state/open_arg/command.rs:43-59`](../../userland/capsule_desktop_shell/src/state/open_arg/command.rs#L43-L59 "tool_command"). Which tile runs at once: `RUNS_BARE` at [`userland/capsule_desktop_shell/src/state/open_arg/command.rs:35-43`](../../userland/capsule_desktop_shell/src/state/open_arg/command.rs#L35-L43 "RUNS_BARE"). Busy tabs: `BUSY` at [`userland/capsule_terminal/src/term/terminal/take_handed_busy.rs:22`](../../userland/capsule_terminal/src/term/terminal/take_handed_busy.rs#L22 "BUSY"). The 10 second wait: `COMMAND_TTL_MS` at [`userland/capsule_desktop_shell/src/state/open_arg/pending.rs:28`](../../userland/capsule_desktop_shell/src/state/open_arg/pending.rs#L28 "COMMAND_TTL_MS").
- When a tool does not start: the reasons, `refused` at [`userland/capsule_terminal/src/command/builtin/tool_refused.rs:26-32`](../../userland/capsule_terminal/src/command/builtin/tool_refused.rs#L26-L32 "refused"). Asking again only for `linux`: `may_be_ending` at [`userland/capsule_terminal/src/command/builtin/tool_busy.rs:36-38`](../../userland/capsule_terminal/src/command/builtin/tool_busy.rs#L36-L38 "may_be_ending").
- How a tool runs: started as a child of the Terminal, `spawn_with_args` in `src/userspace/tool_capsules/spec.rs`. The four capabilities: `SANDBOX_CAPS` at [`src/userspace/tool_capsules/spec.rs:86-89`](../../src/userspace/tool_capsules/spec.rs#L86-L89 "SANDBOX_CAPS"). Network services need `Network`: `required_caps` at [`src/services/registry/policy.rs:88-92`](../../src/services/registry/policy.rs#L88-L92 "required_caps").
- Give a tool a file: working directory, `getcwd` at [`toolchain/nonos-std/sys/pal/nonos/os.rs:16-18`](../../toolchain/nonos-std/sys/pal/nonos/os.rs#L16-L18 "getcwd"). Names without a leading slash: `path_bytes` at [`toolchain/nonos-std/sys/fs/nonos/transport/path.rs:32-51`](../../toolchain/nonos-std/sys/fs/nonos/transport/path.rs#L32-L51 "path_bytes"). Creator only: `persistable` in `userland/capsule_vfs/src/store/fdtable/persist.rs`. Read-only `/capsules`: `userland/capsule_vfs/src/server/handlers/path/is_read_only.rs`.
- The keyboard: line editing in `userland/capsule_terminal/src/event/fg_cooked.rs`. No end of input: `end_input` at [`userland/capsule_terminal/src/event/fg_cooked.rs:39-49`](../../userland/capsule_terminal/src/event/fg_cooked.rs#L39-L49 "end_input").
- Redirects: emptied first, `userland/capsule_terminal/src/jobs/tool_redirect.rs`. The 1 MiB cap: `REDIRECT_MAX` at [`userland/capsule_terminal/src/command/dispatch/write_redirect.rs:29`](../../userland/capsule_terminal/src/command/dispatch/write_redirect.rs#L29 "REDIRECT_MAX"). Error stream as output: `Stderr` at [`toolchain/nonos-std/sys/stdio/nonos.rs:56`](../../toolchain/nonos-std/sys/stdio/nonos.rs#L56 "Stderr"). Numbered streams refused: `plan` at [`userland/capsule_terminal/src/command/builtin/dev/build.rs:41-54`](../../userland/capsule_terminal/src/command/builtin/dev/build.rs#L41-L54 "plan"). Not a terminal: `streams` at `userland/capsule_terminal/src/jobs/tty.rs:47-56`. Input redirect refused for tools: `admit` at [`userland/capsule_terminal/src/jobs/tty.rs:34-54`](../../userland/capsule_terminal/src/jobs/tty.rs#L34-L54 "streams").
- Pipes: the ten filters, `FILTERS` at [`userland/capsule_terminal/src/jobs/tty.rs:34-35`](../../userland/capsule_terminal/src/jobs/tty.rs#L34-L35 "streams").
- Stopping a tool: `interrupt` in `userland/capsule_terminal/src/event/interrupt.rs`. A parent ends its child: `sys_kill` in `src/syscall/microkernel/kill.rs`. Exit status 130: `step` at [`userland/capsule_terminal/src/jobs/work_step.rs:28-43`](../../userland/capsule_terminal/src/jobs/work_step.rs#L28-L43 "step").
- At most 64 words per command: `MAX_ARGS` at [`userland/nonos_shell/src/parse/types.rs:19`](../../userland/nonos_shell/src/parse/types.rs#L19 "MAX_ARGS"). Empty arguments dropped: `spawn_with_args` at [`src/userspace/tool_capsules/spec.rs:98-121`](../../src/userspace/tool_capsules/spec.rs#L98-L121 "spawn_with_args").
- Each tool, with an example: the dotenv-linter report in `userland/upstream-src/dotenv-linter/src/output/check.rs`. Default features off: `NONOS_TOOL_FEATURES_DEFAULT` at `mk/20-build.mk:347`. The colour message of `pastel`: `userland/upstream-src/pastel/src/cli/commands/io.rs`. No YAML or CBOR in `tokei`: `tokei_CARGO_FEATURES` at `mk/20-build.mk:349`.
- How far this is tested: the boot self-test, `run` at [`src/userspace/init/tool_selftest.rs:40-53`](../../src/userspace/init/tool_selftest.rs#L40-L53 "run"). No build turns it on: `scripts/baselines/dark-features.txt`.

## See also

- [Terminal](terminal.md)
- [The desktop](desktop.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [The capsule model](../userland/README.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Capsule isolation](../security/capsule-isolation.md)

# Command-line tools

Run the seven command-line programs that ship with the NONOS desktop: what each one does, how to start it, how to give it a file, and where each one stops.

## The seven tools

Each tool is a program from crates.io, built for NONOS from source kept in the NONOS source tree and shipped as its own signed [capsule](../overview/glossary-boot-root-record.md#capsule). One line per tool in the list of apps registers it.

| Tool | Version | What it does | How it takes a file |
|---|---|---|---|
| `grex` | 1.4.6 | Writes a regular expression that matches the example strings you give it. | `-f <file>`, one example per line |
| `dotenv-linter` | 4.0.0 | Checks `.env` files for mistakes such as a duplicated key. | `check <file>` |
| `pastel` | 0.12.0 | Shows, converts and mixes colours. | It takes colours, not files |
| `jsonxf` | 1.1.1 | Pretty-prints or minimises JSON. | `-i <file>` to read, `-o <file>` to write |
| `tokei` | 14.0.0 | Counts lines of code, comments and blank lines per language. | A file or a folder |
| `huniq` | 2.7.0 | Prints each line once and drops the repeats. | None: it reads only the keyboard |
| `csview` | 1.3.4 | Draws a CSV file as an aligned table. | The file name |

The tools are baked into the kernel image by the `nonos-tool-capsules` feature. `microkernel-desktop-gui` and `microkernel-setup-wizard` both turn it on, and every [build profile](../overview/glossary-boot-root-record.md#build-profile) except `core` builds on one of them. In a build without the feature the Terminal answers `grex: not installed in this build`.

## Start a tool

### From the Terminal

Type the name of the tool and its arguments, as in any shell. The Terminal looks the name up in its table of tools and asks the kernel to start the capsule `tool.<name>`.

- `help` shows a `tools` row that names every installed tool.
- `help jsonxf` prints `an installed tool; run it with --help for its own options`.
- `type jsonxf` prints `jsonxf is an installed tool, spawned as capsule tool.jsonxf`.
- `--help` after the name of any tool prints all of its options.
- `Tab` completes the name of a tool as it completes a command.

The same table holds `linux`, which runs a Linux program through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality). It is described on [Linux programs](linux-programs.md).

### From the Launchpad

Each tool has a tile in the Launchpad, labelled with its name. See [The desktop](desktop.md) for the Launchpad itself.

1. Open the Launchpad from the dock.
2. Type a few letters of the name of the tool, such as `jso`.
3. Click the tile, or press `Enter` to open the first match.

A tile opens the Terminal and hands it the command line of the tool:

- `pastel` runs at once. With nothing after its name it prints its help.
- Every other tile types the name of the tool on the prompt, followed by a space, and runs nothing. Add the arguments and press `Enter`.

The other six are typed, not run, because none of them does anything useful with no arguments. `jsonxf` and `huniq`, run bare, would read the keyboard until `Ctrl+C`.

When the Terminal is already open, the command goes into the current tab if nothing has run there yet and its prompt is empty, and into a new tab otherwise. With all nine tabs open, it goes into the current tab only when the prompt of that tab is empty and nothing runs in it. Otherwise the Terminal prints the command followed by `: every tab is busy, close one and click the tile again`. The command of a tile waits at most 10 seconds for a Terminal window to take it, then is dropped.

### When a tool does not start

The Terminal prints the name of the tool and one reason:

| Message | What it means |
|---|---|
| `not installed in this build` | The kernel has no tool by that name. |
| `one is already running` | Another copy of the same tool is running. |
| `the kernel refused to start it` | Any other refusal, such as a capsule the spawn gate did not accept. |

Each tool owns two fixed [endpoints](../overview/glossary-dma-pool.md#endpoint), a service port and a reply port, so one copy of a tool runs at a time. A second `jsonxf`, in another tab or in the background, is refused with `jsonxf: one is already running`. The kernel frees the endpoints of a tool a little after it ends, and the Terminal asks again only for `linux`, so a tool started straight after its last run ended can get the same answer for a moment. Run it again.

## How a tool runs

```mermaid
flowchart LR
    tile["Launchpad tile"] --> term["Terminal"]
    typed["typed command"] --> term
    term --> gate["spawn gate"]
    gate --> tool["tool capsule"]
    tool --> store["file store"]
    tool --> term
    term --> tab["Terminal tab"]
    term --> redirect["redirect file"]
```

A typed command, or a Launchpad tile, reaches the Terminal. The Terminal asks the kernel to run `tool.<name>`, with the words you typed as the arguments of the tool. The kernel [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) checks the tool capsule [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate), its [manifest](../overview/glossary-linux-personality.md#manifest) and its [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) under the trust anchor baked into the kernel, then starts it as a child of the Terminal. The tool opens files through the [file store](../overview/glossary-dma-pool.md#file-store). What it prints comes back to the Terminal, which shows it in the Terminal tab or, after `>`, writes it to the redirect file.

Every tool runs with the same four [capabilities](../overview/glossary-boot-root-record.md#capability), `0x59` in all:

| Bit | Capability | What it is for |
|---|---|---|
| `0x01` | `CoreExec` | Running at all. |
| `0x08` | `IPC` | Reaching the file store. |
| `0x10` | `Memory` | The heap of the program. |
| `0x40` | `FileSystem` | Opening files. The file store serves only a holder of this bit. |

No tool holds `Network` (`0x04`). The kernel refuses a send to any of the eleven network services, `net.tcp`, `net.dns` and `net.sockets` among them, from a process without it, so a tool cannot talk to the network stack. It holds no device or graphics bit either.

Each run is a new process that ends when the program does. The tool keeps nothing between runs; only the files it wrote remain.

## Give a tool a file

Name every file by its full path, starting with `/`. `cd` moves only the Terminal. A tool reports `/` as its working directory, and a name without a leading `/` is not looked up in the directory of the Terminal.

- Files live in the file store, in memory, and are gone at power off unless kept. [Files](files.md) says what survives and when `keep` works.
- Only the process that created a file may keep it. A file the Terminal wrote for you with `>` belongs to the Terminal, so `keep` can take it. A file the tool wrote itself, as with `jsonxf -o`, belongs to the tool, and `keep` refuses it. Copy it with `cp` to a new name first: the copy belongs to the Terminal.
- Writes under `/capsules` are refused.
- A path may be at most 255 bytes long, or the tool gets `bad path`.

## Input, output and pipes

### The keyboard

A tool that reads its input reads the keyboard. The Terminal edits the line and sends it on `Enter`. `Backspace` deletes a character, `Ctrl+U` clears the line and `Ctrl+W` deletes a word.

The keyboard input of a tool has no end in this release. `Ctrl+D` on an empty line prints `^D (end of input is not delivered to this program)`. A program that waits for the end of its input waits until you press `Ctrl+C`, so give it a file instead.

### Redirects

`>` and `>>` work. The Terminal holds what the tool prints, puts it in the file when the tool ends, and then prints `wrote to <path>`. The path after `>` belongs to the Terminal, so a short name lands in the current directory of the Terminal.

- `>` empties the file before the tool starts.
- `> /dev/null` runs the tool and keeps nothing.
- A redirect keeps at most 1 MiB. Past that the Terminal prints `<path>: the output past 1 MiB was not kept`. A `>>` that would grow the file past 1 MiB writes nothing.
- Error messages go into the file too. The error stream of a NONOS program is its output stream, so a failed run shows only `wrote to` on screen. Run `echo $?` afterwards: `0` means the tool succeeded.
- `2>` and `2>&1` are refused with `redirect: a numbered stream (2>, 2>&1) is not taken; only <, > and >> are`.
- A tool whose output goes to a file is told its output is not a terminal, so a tool that checks before it colours its text writes plain text there.

`<` is refused for these seven tools, before the tool starts:

```text
jsonxf: < is not taken: this program has no end of input to be given after a file
```

The Terminal could only hand the file over as keyboard input, and the input of a tool has no end to follow it. `< /dev/null` is refused the same way. Use the file option of the tool itself from the table at the top of this page.

### Pipes

A tool cannot stand on either side of a `|`.

- After a `|`, only ten built-ins read the piped lines: `grep`, `sort`, `uniq`, `cut`, `nl`, `wc`, `head`, `tail`, `tac` and `rev`. In `cat /home/nonos/tools.json | jsonxf`, `cat` runs and the line stops at `jsonxf` with `pipe: jsonxf does not read from a pipe; these do: grep sort uniq cut nl wc head tail tac rev`.
- Before a `|`, a tool is refused: `tokei /home/nonos | head` prints `tokei: the output of a tool does not feed a pipe; use > file, then the filter on the file`.

Do it in two steps instead:

```sh
tokei /home/nonos/workspace > /home/nonos/lines.txt
grep Rust /home/nonos/lines.txt
```

Not tested in this release.

### Stopping a tool

`Ctrl+C` sends SIGINT (2) to the tool in front and ends its job. The kernel ends a child its parent signals this way. The Terminal prints `^C` and `interrupted`, and `$?` becomes 130. With a redirect, nothing is written: the Terminal prints `<path>: not written: the program was interrupted`, and the file stays as it was before the command, empty after `>` and unchanged after `>>`.

### 64 words per command

The Terminal reads at most 64 words per command, counting the name of the tool, its options, `>` and the file name ([`userland/nonos_shell/src/parse/types.rs:19`](../../userland/nonos_shell/src/parse/types.rs#L19 "MAX_ARGS")). A line with more runs nothing and prints `too many words on one line, 64 at most, so nothing ran` ([`userland/capsule_terminal/src/event/run_line.rs:41-45`](../../userland/capsule_terminal/src/event/run_line.rs#L41-L45 "TOO_MANY")). Put a long list in a file instead. Quote a word that holds a space, or a `<`, `>`, `|` or `;`, with `'` or `"`. An empty word such as `''` never reaches the tool: the kernel drops empty arguments.

Continued in [Command-line tools: Each tool, with an example](command-line-tools-examples.md).

## See also

- [Terminal](terminal.md)
- [The desktop](desktop.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [The capsule model](../userland/README.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Capsule isolation](../security/capsule-isolation.md)

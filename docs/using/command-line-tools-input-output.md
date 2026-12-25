# Command-line tools: input, output and pipes

How the command-line tools read the keyboard, take redirects and pipes, stop, and how many words a command may have.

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

`Ctrl+C` sends SIGINT (2) to the tool in front and ends its job. The kernel ends a child its parent signals this way. The Terminal prints `^C` and then says which program it stopped, by the name it was run under, as `Stopped ping.`, and `$?` becomes 130. With a redirect, nothing is written: the Terminal prints `<path>: not written: the program was stopped`, and the file stays as it was before the command, empty after `>` and unchanged after `>>`.

### 64 words per command

The Terminal reads at most 64 words per command, counting the name of the tool, its options, `>` and the file name ([`userland/nonos_shell/src/parse/types.rs:19`](../../userland/nonos_shell/src/parse/types.rs#L19 "MAX_ARGS")). A line with more runs nothing and prints `too many words on one line, 64 at most, so nothing ran` ([`userland/capsule_terminal/src/event/run_line.rs:61-65`](../../userland/capsule_terminal/src/event/run_line.rs#L61-L65 "TOO_MANY")). Put a long list in a file instead. Quote a word that holds a space, or a `<`, `>`, `|` or `;`, with `'` or `"`. An empty word such as `''` never reaches the tool: the kernel drops empty arguments.

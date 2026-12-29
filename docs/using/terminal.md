# Terminal

How to use the NONOS shell: the street it opens on, tabs, line editing, pipes and redirects, background jobs, every built-in command, git over HTTPS, and what `Ctrl+C` does.

## Parts

- [The street](terminal-street.md)
- [Built-in commands](terminal-built-in-commands.md)
- [neofetch, Linux programs and Git](terminal-git-and-linux.md)
- [Where this comes from](terminal-sources.md)

## What it is

Terminal (`app.terminal`) is one [capsule](../overview/glossary-boot-root-record.md#capsule). The parser, the built-in commands and job control all run inside it; there is no separate shell process. It also starts programs that are not built in, and runs them as foreground or background jobs with the keyboard as their input.

A typed name runs through one of four routes, and `type <name>` says which:

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    line["typed line"] --> qwen["qwen question"]
    line --> tool["installed tool"]
    line --> store["store tool"]
    line --> builtin["built-in command"]
```

- A line that starts with `qwen` is a question for the local model. It is sent to the model as typed, and history keeps only `qwen` and the tier, never the question. See [Local model](local-ai.md).
- An installed tool is a separate signed program, started as `tool.<name>`: `grex`, `dotenv-linter`, `pastel`, `jsonxf`, `tokei`, `huniq`, `csview`, `rg`, `sd`, and `linux`. [Command-line tools](command-line-tools.md) covers the first nine, and [Linux programs](linux-programs.md) the last.
- A store tool is one of `tokio-smoke` and `std_proof`, loaded from the package store when the store holds it.
- Everything else is a built-in command, listed in [Built-in commands](terminal-built-in-commands.md).

## The prompt

The prompt reads `nonos@nonos ~/workspace/project main 1 job %`: who and where you are, then the git branch when the working directory or one up to four levels above it holds a `.git` (the first seven characters of the commit when no branch is checked out), then how many jobs run in the background, when any do. Each part shows only when it says something; on a narrow window the job count goes first, then the branch, and the path keeps its room. The `%` is green after a command that worked and red after one that failed. The branch is read again after every line you run.

## Tabs and windows

- The window opens at 1240 by 720 pixels, centred below the menu bar on a 1920 by 1080 screen: about 130 columns and 30 rows. On a smaller screen it opens as large as fits, centred. The prompt sits on the line under the last output and moves down with it until the window is full.
- `Ctrl+Alt+T` brings the Terminal forward from anywhere on the desktop, or opens it, and so does a click on the brand at the left of the menu bar ([`userland/capsule_desktop_shell/src/server/terminal_reach.rs:40-44`](../../userland/capsule_desktop_shell/src/server/terminal_reach.rs#L40-L44 "brand_press")). The label of an app typed at the prompt opens that app; see [Opening apps](desktop.md#opening-apps).
- `F12` drops the window down under the menu bar, the full width of the screen and 45% of its height, drawn whole before it shows; `F12` again, or `Esc` on an empty line with nothing else open, puts it back where it was. `F12` works even while a program runs; `Esc` puts the window back only when no program runs.
- A new tab opens on a splash: the NONOS banner, the system facts with a `start` row naming `help`, `Tab`, `Ctrl+R` and `Ctrl+K`, and, when the window is wide enough, the same slashed zero drawn at the resolution of the screen itself.
- A window holds up to twenty tabs ([`tabs.rs:27`](../../userland/capsule_terminal/src/term/terminal/tabs.rs#L27 "MAX_TABS")). `Ctrl+Shift+T` opens one, `Ctrl+Shift+W` closes one, `Ctrl+PgUp` and `Ctrl+PgDn` switch, and `Ctrl+1` to `Ctrl+9` jump to one of the first nine.
- `Ctrl+Shift+D` splits the window: a new tab opens beside the one you were in, each pane with its own size, so a program in it sees its own rows and columns. The pane with the keys has a line of the accent along its top; `Ctrl+Shift+Left` and `Ctrl+Shift+Right`, or a click, give the keys to the other. `Ctrl+Shift+D` again shows one tab; closing the tab of a pane leaves the other in front.
- Closing a tab, or the window, sends SIGTERM to every program that tab started. Closing the last tab closes the window.
- `Ctrl+B` shows or hides the side rail. `Ctrl+K` opens a palette that filters, as you type, twelve common commands, the last twelve lines run in this tab, the open tabs, and a few actions: a new tab, keeping the working directory as a project, the side rail, the theme picker, and split side by side. `Enter` picks, `Esc` closes it.
- `Ctrl+=` and `Ctrl+-` change the font size, from scale 1 to 6.
- `theme` switches the colours: `system`, `dark`, `dim`, `light` or `abyss`. `system`, the default, follows the colours of Settings and lets the desktop show through the window; with high contrast on it is solid ([`system.rs`](../../userland/capsule_terminal/src/term/theme/system.rs#L62-L72 "ground")). `theme` alone opens a picker beside the prompt, each theme with swatches of its colours: `Up` and `Down` put each one on the window as you reach it, `Enter` keeps it, and `Esc` goes back to the one you had. On every theme all text, the dimmed hints and times included, is at least 4.5 to 1 against what it is drawn on, the WCAG AA level. Under `system`, text and program colours hold it with a black or a white window behind the glass too; there the dimmed hints and times hold 3 to 1 over white.

## Editing a line

`help keys` prints a short form of this list. The bar under the prompt names the keys that matter for what you are doing: at the prompt, `Tab`, `Ctrl+R`, `Ctrl+K` and the find and tab keys; in a history search, how to run, step and leave; in the find bar, how to move and close; and while a program runs, `Ctrl+C` to stop it and the copy and paste keys. `Ctrl+K` opens the palette and `Ctrl+Shift+K` cuts to the end of the line.

| Keys | What they do |
|---|---|
| `Ctrl+A`, `Ctrl+E` | Start or end of the line. With the cursor at the end, `Ctrl+E` takes the line history suggests. |
| `Ctrl+F`, `Alt+B`, `Alt+F`, `Ctrl+Left`, `Ctrl+Right` | One character forward, or one word back or forward. |
| `Ctrl+W`, `Alt+D`, `Ctrl+Shift+K`, `Ctrl+U` | Cut a word back, a word forward, to the end of the line, or the whole line. |
| `Ctrl+Y` | Put back what the last cut took. |
| `Ctrl+D`, `Ctrl+H` | Delete the character under the cursor, or the one before it. |
| `Tab` | Complete a command or a path. When several fit and none can be filled in further, they are listed in columns beside the prompt, a path by its last part, up to eight rows with a count of the rest; the next key clears the list, and nothing is written into the scrollback. |
| `Up`, `Down`, `Ctrl+P`, `Ctrl+N` | Walk the history. |
| `Ctrl+R` | Search the history. Press it again for the next match. The prompt says `history` and what you typed, or `no match` when nothing holds it; then `Enter` runs nothing. `Esc` or `Ctrl+C` leaves the search and puts back the line you had. |
| `Ctrl+L` | Empty the scrollback. |
| `Shift+PageUp`, `Shift+PageDown` | Read back through the scrollback a page at a time, and forward again; also while a program runs ([`userland/capsule_terminal/src/event/fg_keys.rs:45`](../../userland/capsule_terminal/src/event/fg_keys.rs#L45 "PageUp")). At the prompt `PageUp` and `PageDown` alone do the same, and typing comes back to the end. A tab keeps its last 3000 lines, and no more than 1.5 MB of them with the targets of the links in them, so twenty tabs fit in the Terminal's memory however wide their lines or many their links. A character takes 20 bytes, so a tab keeps all 3000 only of lines up to 23 characters long: of lines of 40 characters it keeps about 1800, and of lines as wide as the screen about 800 ([`dimensions.rs:28`](../../userland/capsule_terminal/src/term/dimensions.rs#L28 "SCROLLBACK_BYTES")); read back to the top of one that dropped older lines, the bar under the prompt says so ([`hint_sets.rs:54`](../../userland/capsule_terminal/src/paint/hint_sets.rs#L54 "DROPPED")). It keeps them in its memory only: nothing of them is written to the disk, and they are gone when the tab closes ([`dimensions.rs:22`](../../userland/capsule_terminal/src/term/dimensions.rs#L22 "3000")). |
| `Ctrl+V`, `Ctrl+Shift+V`, `Shift+Insert` | Paste. |
| `Ctrl+Shift+C` | Copy the selection, or the line when nothing is selected. While a program runs, with nothing selected, it is `Ctrl+C`. |
| `Ctrl+Shift+F` | Find in the scrollback. `Enter` goes to older matches, `Shift+Enter` to newer, and `Alt+C` turns matching case on or off ([`find_bar.rs:53`](../../userland/capsule_terminal/src/event/find_bar.rs#L53 "case")). |
| `Esc` | Clear the line, or leave a history search with the line put back ([`search_step.rs:52`](../../userland/capsule_terminal/src/term/search_step.rs#L52 "escape")). |

With the mouse: drag to select, double-click a word, triple-click a line, `Alt`+drag a block. `Ctrl+D` never closes the terminal; `exit` does.

A paste of one line at the prompt puts it on the prompt, where it waits for `Enter`. A paste of more lines lists them and asks once: `Enter` runs them one after another, each when the one before it gives the prompt back, and any other key runs none ([`paste_lines.rs:90`](../../userland/capsule_terminal/src/event/paste_lines.rs#L90 "KEY_ENTER")). `Ctrl+C` stops the command running and the lines after it. A paste leaves out control characters and the marks that set the direction text is drawn in, so what runs is what you saw, and says how many it left out ([`paste_clean.rs:27`](../../userland/capsule_terminal/src/event/paste_clean.rs#L27 "is_bidi")). While a program runs in the foreground, `Ctrl+V` is the key of the program itself, and `Ctrl+Shift+V` pastes to the program instead. A paste is always the whole of what the clipboard holds, up to the 64 KiB one copy can hold ([`paste_clipboard.rs:32`](../../userland/capsule_terminal/src/event/paste_clipboard.rs#L32 "PASTE_MAX")); it is never cut, so it never ends in part of a command. If the program's input has no room for it, the Terminal says `paste: the program's input is full; nothing was pasted.` One line goes straight in, and more than one first asks `Paste 12 lines into this program?`, pasted on `Enter` ([`paste_lines.rs:53`](../../userland/capsule_terminal/src/event/paste_lines.rs#L53 "into this program")). The clipboard itself, what it holds and for how long, is on [Copy and paste](desktop-copy-and-paste.md).

History expansion works as in other shells: `!!` is the last command, `!n` the nth, `!text` the last one starting with text. The expanded line is shown before it runs. A reference that matches nothing runs nothing and prints `no matching history entry`.

## Pipes, redirects and chains

`help shell` prints the syntax.

| Syntax | Meaning |
|---|---|
| `a \| b` | Feed the output of `a` to `b`. |
| `a > f`, `a >> f`, `a < f` | Write to, append to, or read from a file. `/dev/null` is nothing. |
| `a && b`, `a \|\| b`, `a ; b` | Run `b` on success, on failure, or always. |
| `a &` | Run `a` in the background. |
| `$name`, `$?` | A shell variable set with `set`, or the last exit status. |

A line holds up to 64 words; a longer one runs nothing and says so, rather than running with its last words dropped.

After a `|`, only ten built-ins read the piped lines: `grep`, `sort`, `uniq`, `cut`, `nl`, `wc`, `head`, `tail`, `tac` and `rev`. Any other command after a `|` stops the pipeline and says so. Redirects also work for Linux programs and the installed tools.

## Background jobs

`a &` starts a job and gives the prompt back. `Ctrl+Z` pauses the job in front and gives the prompt back too, with a line that says how to go on: `[1] Paused: seq 1 1000000. Type fg 1 to bring it back, or bg 1 to let it run behind.` `jobs` lists each job as running behind, running in front, or paused; `fg` brings one to the front and `bg` lets a paused one run on behind the prompt. Both take the job number, or `%1` as other shells write it, and with none take the job paused last. A job that ends behind the prompt is said once, `[1] Done seq 1 300` or the status it ended with ([`job_said.rs:55`](../../userland/capsule_terminal/src/jobs/job_said.rs#L55 "ended")).

A program the Terminal started is paused by the kernel, every thread of it ([`pause.rs:69`](../../userland/capsule_terminal/src/jobs/pause.rs#L69 "suspend"), [job control](../kernel/job-control-stop.md)), and `ping` and `seq` are simply not stepped while paused. A Linux program gets `Ctrl+Z` on its tty, which pauses it inside the personality, and a program reading keys raw, such as a full-screen editor, gets the key itself. A job that holds a connection, an install, a wait at the kernel strip, or a pipeline of several programs cannot wait paused; `Ctrl+Z` says why and leaves it running. Closing a tab ends the programs it started, paused ones too ([`hang_up.rs:32`](../../userland/capsule_terminal/src/jobs/hang_up.rs#L32 "hang_up")).

The built-ins that wait on the network or on an install run as jobs even in the foreground, so the window keeps drawing and `Ctrl+C` is read: `ping`, `install`, `curl` with its other names, `git clone`, and `pkg install` or `pkg remove`. So does `seq` at the prompt, a few thousand lines a tick ([`seq_job.rs:29`](../../userland/capsule_terminal/src/command/builtin/seq_job.rs#L29 "SLICE_ROWS")). A program that prints fast is shown at most 64 KiB or 8 ms of its output a tick, the rest waiting for the next, so the window keeps answering and `Ctrl+C` stops it at the next tick ([`external_io.rs:34`](../../userland/capsule_terminal/src/jobs/external_io.rs#L34 "TICK_MS")); the scrollback keeps as many of its last lines as its bound holds, at most 3000.

## What Ctrl+C does

| While | `Ctrl+C` |
|---|---|
| typing a line | Drops the line and prints `^C`. |
| searching the history | Leaves the search and puts the line back as it was. `Esc` does the same. |
| a Linux program runs in the foreground | Sends the byte 0x03 to the terminal of the program, which turns it into SIGINT for the foreground group. The shell stays. |
| an installed tool runs in the foreground | Sends SIGINT (2) to it and ends the job. |
| a built-in job runs | Cancels the job. A `git clone` closes its connection and writes nothing. |

`Ctrl+Shift+C` copies a selection and never interrupts. With nothing selected while a program runs, it interrupts as `Ctrl+C` does ([`clip.rs:30`](../../userland/capsule_terminal/src/event/clip.rs#L30 "copy_selection")): select first to copy its output.

`Ctrl+D` on an empty input line ends the input of the program in front, after what it has not read yet. When its input is already over, the terminal prints `^D (this program's input is already over)`.

## See also

- [The desktop](desktop.md)
- [Command-line tools](command-line-tools.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [Local model](local-ai.md)
- [Privacy networks](privacy-network.md)
- [Linux personality](../userland/linux-personality.md)

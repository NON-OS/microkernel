# Everyday apps: Processes

How to read the process list, end a process, and read the status strip of Processes.

## Processes

Processes shows every process the kernel runs, with its CPU share, memory, capabilities and state, and it can end one. Open it from Help then Processes on the menu bar ([`userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs:59`](../../userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs#L59 "HELP_ITEMS")), or with `Ctrl+Alt+Esc` from any window, even one that takes every key. It reads the process table again once a second.

It has six screens: Overview, Processes, CPU, Memory, Authority and Security. Overview and Processes show the table beside an inspector for the selected process. The other four are views of the same reading.

### Processes keys

Press `?` to see this list in the window. Letters work in either case.

| Key | Action |
|---|---|
| `1` to `6`, `Tab` | Go to a screen by its number, go to the next screen |
| `s` | Go to Security, and back to the table |
| `Enter` | On Security, go to the process the selected finding names ([`event_scroll.rs:41`](../../userland/capsule_process_manager/src/pm/event_scroll.rs#L41 "jump_to_alert")) |
| `/` | Search by name. `Esc` empties the search. |
| `Up`, `Down`, `Page Up`, `Page Down`, `Home`, `End` | Move the selection |
| `c`, `m`, `n`, `p`, `i`, `y` | Sort by CPU share, resident memory, name, pid, messages per second, syscalls per second |
| `a`, `e`, `t`, `g` | Show every process, only those with sensitive authority, only the protected core processes, only those the monitor flagged |
| `r` | Read the table again now |
| `k` | End the selected process, pressed twice |
| `Esc` | Close the window |

### Ending a process

1. Click a row, or move to it with the arrows, to select a process.
2. Press End Process in the inspector, or `k`. This first press leaves that pid armed, and the status strip says `press End Process or k again to confirm`. Moving the selection, sorting or changing screen disarms it.
3. Press End Process or `k` again. The second press sends it.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    sel["select a process"] --> p1["End Process or k"]
    p1 --> prot{"protected"}
    prot -->|"yes"| refuse["refused, nothing sent"]
    prot -->|"no"| arm["armed for that pid"]
    arm -->|"selection, sort or screen moves"| sel
    arm --> p2["End Process or k again"]
    p2 --> kill["SIGTERM to the kernel"]
    kill --> ok["ended"]
    kill --> deny["denied by the kernel"]
```

The window asks the kernel to end the process with SIGTERM. The kernel accepts SIGINT, SIGTERM and SIGKILL and tears the process down at once for each, with no handler run, so there is no gentler way and no separate force quit. Without ProcessControl or Admin, the kernel lets a process end only its own children and the Linux guests it supervises. The status strip then shows the kernel answer:

- `ended`: the process is gone, or had already gone.
- `denied by the kernel: no authority over that process`.
- `the kernel refused the request as invalid`, or `the kernel refused to end it`.

Processes refuses, before it asks the kernel, to end the processes the desktop and the kernel services stand on: `init`, `login`, `keyring`, `entropy_pool`, `crypto_pool`, `policy`, `input_router`, `vfs_pool`, `net.core`, `compositor`, `wm` and `desktop_shell`. It refuses to end its own window too. For these the inspector shows `Protected: cannot be ended here` where the button would be, and `k` says `protected: a core system process or this window cannot be ended here`. No app is on the list, and neither are other Processes windows.

### What the status strip says

The left of the status strip shows the worst finding of the monitor, or `NO FINDINGS`. The monitor looks for three things only:

- `CRIT`: a watched service it saw running is gone. The watched services are the protected processes above less `login`, which exits on its own.
- `WARN`: one process held 95% or more of the CPU for 3 readings in a row.
- `INFO`: a process other than `init` holds Admin.

`NO FINDINGS` means none of those three was seen. It does not say the system is secure.

A table with no rows says why: `reading process table`, `process table unavailable: the kernel refused the read`, `No process matches the current filter or search`, or `The kernel listed no processes`. Processes reads at most 256 processes at a time, and it keeps the last 60 readings of CPU share and memory, for the whole system and for each live process. It holds no FileSystem capability, so it writes no file.

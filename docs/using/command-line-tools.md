# Command-line tools

Run the nine command-line programs that ship with the NONOS desktop: what each one does, how to start it, how to give it a file, and where each one stops.

## Parts

- [Input, output and pipes](command-line-tools-input-output.md)
- [Each tool, with an example](command-line-tools-examples.md)
- [What is tested, and where this comes from](command-line-tools-sources.md)

## The nine tools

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
| `rg` | 14.1.1 | ripgrep: prints the lines of files that match a pattern. | The pattern, then a file or a folder |
| `sd` | 1.0.0 | Finds and replaces text in files, in place. | The text to find, its replacement, then the files |

Each tool is baked into the kernel image by a feature of its own, `nonos-capsule-<name>`, which builds its entry of the tool registry and no other ([`src/userspace/tool_capsules/apps.rs:22`](../../src/userspace/tool_capsules/apps.rs#L22 "nonos-capsule-grex")). `nonos-tool-capsules` turns on every one of them; `microkernel-desktop-gui` turns that on, and every [build profile](../overview/glossary-boot-root-record.md#build-profile) except `core` builds on that. In an image of your own each tool is on or off on the Programs page of `make menu`, or with `tools/nonos-config --remove tokei` and `--add tokei`. In a build without a tool the Terminal answers `grex: not installed in this build`.

## Start a tool

### From the Terminal

Type the name of the tool and its arguments, as in any shell. The Terminal looks the name up in its table of tools and asks the kernel to start the capsule `tool.<name>`; `rg` keeps the name its users type and starts `tool.ripgrep`.

- `help` names every installed tool under its `tools` heading.
- `help jsonxf` prints `an installed tool; run it with --help for its own options`.
- `type jsonxf` prints `jsonxf is an installed tool, spawned as capsule tool.jsonxf`.
- `--help` after the name of any tool prints all of its options.
- `Tab` completes the name of a tool as it completes a command.

The same table holds `linux`, which runs a Linux program through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality). It is described on [Linux programs](linux-programs.md).

### No Launchpad tiles

The Launchpad, with a tile for each tool that hands its command line to the Terminal, is built only with the Cargo feature `desktop-dock`, which no image turns on ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). A tool is typed at the prompt as above.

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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    typed["typed command"] --> term
    term --> gate["spawn gate"]
    gate --> tool["tool capsule"]
    tool --> store["file store"]
    tool --> term
    term --> tab["Terminal tab"]
    term --> redirect["redirect file"]
```

A typed command reaches the Terminal. The Terminal asks the kernel to run `tool.<name>`, with the words you typed as the arguments of the tool. The kernel [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) checks the tool capsule [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate), its [manifest](../overview/glossary-linux-personality.md#manifest) and its [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) under the trust anchor baked into the kernel, then starts it as a child of the Terminal. The tool opens files through the [file store](../overview/glossary-dma-pool.md#file-store). What it prints comes back to the Terminal, which shows it in the Terminal tab or, after `>`, writes it to the redirect file.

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

## See also

- [Terminal](terminal.md)
- [The desktop](desktop.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [The capsule model](../userland/README.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Capsule isolation](../security/capsule-isolation.md)

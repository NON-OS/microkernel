# capsule_terminal

## Role

`capsule_terminal` is the NONOS shell: a desktop app capsule with up to nine
tabs, a scrollback with a VT emulator (`nonos_vt`), a line editor and a
command language whose commands are built into the capsule. It also starts
external programs, the bundled crates.io tools, `qwen` and the Linux
personality among them, and runs them as foreground or background jobs with
the keyboard as their stdin. Parsing, the builtins and job control all run
inside this one capsule; there is no separate shell process. The handbook
page is [docs/using/terminal.md](../../docs/using/terminal.md).

```text
desktop shell -- launch app.terminal --> terminal (nonos_app_skeleton)
terminal -- MkSurface* --> compositor
terminal -- MkIpc --> vfs_pool, installer, clipboard, net.*
terminal -- MkToolRun --> tool.NAME, tool.linux, tool.qwen, tool.model-fetch
terminal -- MkProcInput / MkProcOutput / MkTtySet --> its child jobs
```

## Parts

- [The world, and the microkernel contract](docs/world.md)
- [Commands, Launchpad tool tiles and the network route](docs/commands.md)
- [Privacy and persistence, the failure model and tests](docs/privacy.md)

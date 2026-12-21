# Build an app: the manifest

The fields of the app manifest and what each one decides.

## The manifest

```
name: hello
language: rust
needs: run, talk to system services, keep its own files
```

`needs` is what the app holds from its first instruction, and must include
`run` ([manifest.rs:27](../../userland/nonos_dev/src/manifest.rs#L27 "needs")). `may ask for` is what you may grant it later, one phrase at a time;
leave the line out when there is nothing. Each phrase stands for a fixed set
of capabilities ([words.rs:36](../../userland/nonos_dev/src/words.rs#L36 "WORDS")):

| Phrase | What it allows |
|---|---|
| `run` | execute and use memory |
| `talk to system services` | send to the system services; a program built here reaches the file service alone ([peers.rs:36](../../src/services/registry/peers.rs#L36 "LOCAL_PEERS")) |
| `keep its own files` | read and write files in its own folder |
| `open files you choose` | open a file you pick for it |
| `use the network` | open connections |
| `show a window` | draw a window |
| `read the keyboard and mouse` | read input |
| `draw random numbers` | read the system entropy |
| `start programs` | start other programs |
| `write to the debug console` | write to the serial console |

A build tagged by this machine alone binds at most `run`,
`talk to system services` and `keep its own files`, counting both lines ([local.rs:31](../../userland/nonos_dev/src/local.rs#L31 "LOCAL_CEILING")). A
manifest naming any other phrase is refused at build time, with the phrases
named; those need a developer root ([local.rs:22](../../userland/nonos_dev/src/local.rs#L22 "developer root")). A program prints and keeps its files
through services, so a program that does either needs `talk to system
services` too: without it, the kernel ends it at its first print or file.

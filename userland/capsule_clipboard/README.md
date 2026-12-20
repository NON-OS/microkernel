# capsule_clipboard

## Role

`capsule_clipboard` is the userland clipboard service. It runs as a CPL=3
capsule holding a bounded FIFO of recently-copied entries, addressable by
content type. Any other capsule that needs cut/copy/paste talks to it
over IPC; the kernel never carries clipboard bytes itself. Idle entries
self-clear after a configurable timeout so a left-open window does not
leak its last selection forever. The page is
[System apps and services](../../docs/using/apps.md).

```text
copying capsule (terminal, text_editor, ...)
    |
    | OP_COPY  (content_type + bytes)
    v
capsule_clipboard (this capsule)
    ^   |
    |   |  OP_PASTE
    |   v
pasting capsule (terminal, text_editor, ...)
```

## Parts

- [Contracts, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures and operating rules](docs/lifecycle.md)
- [Release target, evidence, checklists and verification](docs/release.md)

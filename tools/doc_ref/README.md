# doc_ref

`doc_ref` writes the generated reference under `docs/reference/`: every
system call, every capability bit, every capsule the image can carry and
every Terminal built-in command, each read from the source the kernel and
the image are built from. Nothing on those pages is written by hand.

| Page | Source |
|---|---|
| `syscalls-*.md` | `abi/syscalls.toml` for the number, gate, arguments and return; `src/syscall/abi/registry/*.rs` for the name |
| `capabilities.md` | `abi/caps.toml` |
| `capsules-*.md` | `tools/nix/capsules.json`, with the cap masks named from `abi/caps.toml` |
| `shell.md` | the `help_usage` tables of `userland/capsule_terminal`, in the order `help` lists them |

```
python3 tools/doc_ref/doc_ref.py            # write every page
python3 tools/doc_ref/doc_ref.py --check    # fail when a page is stale
```

## What it refuses

- A tag in `abi/syscalls.toml` with no registry entry, or a registry entry
  with no `[desc.TAG]` block.
- A call or a capsule that no page takes, so a new family or a new first
  letter needs a page range in `pages.py` before it can be published.
- A page over 240 lines: split its range in `pages.py`.

## In check-docs

`nonos-ci/check-docs.sh` runs `--check` on every unit, before it looks at
the changed pages, so a change to a source without the regenerated page
fails even when the unit touches no Markdown. `--check` also fails when
`docs/nav.json` does not list exactly the reference pages under
`generated`, and when `docs/reference/` holds a page it did not write.

## In the image

`docs/ship-manifest.toml` ships the `reference` section, and `docs/nav.json`
places it under the `develop` task beside the ABI pages, so the Docs app
carries the same tables (`tools/docs_pack`).

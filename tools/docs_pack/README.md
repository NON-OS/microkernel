# docs_pack

`docs_pack` builds the pack the Docs app reads: every page under `docs/` in
a section that `docs/ship-manifest.toml` ships, parsed into block trees with
links resolved, page titles, sections in manifest order, and a full-text
index with prefix search. The format and the search live in
`userland/docs_core/src/pack/`; this crate walks the checkout and reads the
manifest.

```
cd tools/docs_pack
cargo run --release -- --repo ../.. --out /tmp/docs.pack
cargo run --release -- --repo ../.. --problems --query "verify release"
```

| Flag | Effect |
|---|---|
| `--repo DIR` | The checkout to read (default `.`). |
| `--out FILE` | Write the pack. |
| `--strict` | Exit non-zero on any unresolved link. |
| `--problems` | List each unresolved link with its page and reason. |
| `--query WORDS` | Search the built pack and print the ten best pages and the time. |

## The manifest

One `[[section]]` per directory under `docs/`, with `dir`, `title`, `ship`,
`reason`, and optionally `skip` (subdirectories left out) with
`skip_reason`. A page under a directory with no section fails the build, so
a new directory is a decision (`section_of` in `src/lib.rs`). Any other key
is an error (`manifest_reader` in `tests/repo.rs`).

## Navigation

`docs/nav.json` holds the task navigation the website and the Docs app
share: the eight tasks `install`, `use`, `nsh`, `proven`, `build`,
`verify`, `develop` and `audit`, in that order, each with an `id`, a
`title`, `ship` and `pages`; then `generated` and `reference_only`. A page
entry is a path under `docs/`; an entry ending in `/` takes every page
under that directory that no page entry and no longer directory entry
takes, README first in each directory. The pack refuses a file that leaves
a page in no task and not in `reference_only`, gives an entry twice, names
a path with no page, sets `ship` other than whether the manifest ships one
of the task pages, lists a `generated` page outside every task, or holds a
task page whose first line is not an H1, since the H1 is its title
(`src/nav/`). `--nav` prints each task with its pages in order.

## Links

A link target in a shipped page becomes `doc:<page>#<anchor>` for a shipped
page, `web:<page>#<anchor>` for a page the image leaves out, `src:<path>`
for a repository file, or stays a URL (`userland/docs_core/src/pack/links.rs`).
A heading anchor and an `<a id>` anchor both count. A target with no file,
or an anchor the page lacks, is a problem; the pack keeps it as
`broken:<target>`.

## Tests

```
cd tools/docs_pack && cargo test
```

`tests/repo.rs` builds the pack of this checkout and checks that every
shipped link resolves, every page decodes, and seven queries each answer in
under 5 ms.

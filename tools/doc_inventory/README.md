# `doc_inventory`: what each page needs before 0.9.4

`doc_inventory.py` lists every tracked Markdown page with the findings a
documentation rewrite works from. It reads; it changes nothing, and its
report is kept out of the tree.

```
python3 tools/doc_inventory/doc_inventory.py --summary
python3 tools/doc_inventory/doc_inventory.py --out /path/outside/the/tree.tsv
python3 tools/doc_inventory/doc_inventory.py docs/abi docs/kernel
```

A PREFIX narrows the pages. Without `--out` the rows print to stdout; the
summary line always prints last.

## Columns

| Column | What it holds | From |
|---|---|---|
| `page` | the repository path | `git ls-files '*.md'`, less the `doc_style` skips |
| `last` | the date of the last commit that touched the page | one `git log --name-only` pass |
| `lines` | newline count | the page |
| `over` | 1 when `lines` is over 125 | the 125 line limit of a file |
| `dead` | each citation `tools/doc_cite` fails, as `path` or `path:line` | `cites.page_cites`, `check.problem` |
| `numbers` | each 0.9.4 runtime number that differs from `docs/release/0.9.4/os-apps.md` | `FACTS` |
| `mermaid` | mermaid blocks on the page | the page |
| `bare` | mermaid blocks whose first line lacks `%%{init:` | the page |
| `style` | hit count of `tools/doc_style` | `doc_style.check` |

After the rows, one `no-readme` row per directory under `docs/` that holds
pages and no `README.md`.

## The numbers

`FACTS` pairs a pattern in `os-apps.md` with a pattern on a page, each
capturing the same numbers: the Rust std booted count, the libc-test
summary (as `total N pass M` and as `M of N`), the C++ runner test count and
the Go batch range. The expected values are read from `os-apps.md` at run
time, so the check follows that file when it changes. A page that states
one of these numbers in another form is not matched; the column is a lower
bound.

## Tests

```
python3 -m unittest discover -s tools/doc_inventory -p 'test_*.py'
```

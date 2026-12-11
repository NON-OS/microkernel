# `doc_audit`: where documentation and module size fall short

`doc_audit.py` counts, per top-level area, the tracked files that miss the
standard of [writing documentation](../../docs/contributing/writing-documentation.md):

| Count | What it finds |
|---|---|
| `no-readme` | a directory with a `Cargo.toml` and no `README.md` beside it, outside a generated family |
| `long` | a `.rs` file over 200 lines |
| `no-header` | a `.rs` file with no `//!` or `/*!` module comment before its first item |
| `banned` | a `README.md` or `docs/` page whose prose holds what the guide keeps out |

```
python3 tools/doc_audit/doc_audit.py [--area NAME] [--list] [--summary]
```

It reports and never fails. `nonos-ci/local-checks.sh` prints its
`--summary` line.

## Generated families

A generator that writes many crates (the extraction `module/` and `tree/`
roots, for example) documents them once, at the root of the family, not once per
crate. A crate passes `no-readme` when a directory above it holds both:

- a tracked `README.md`, which states the source of the family, the command that
  regenerates it, which Lean module proves what, and that the files are
  generated and not edited by hand;
- a tracked `.generated` marker, one line, naming the generator: a tracked
  `.py` or `.sh` script under `tools/`.

A marker that names a missing, untracked or non-script file, or one outside
`tools/`, or that sits without a README, makes no family, so a hand-written
directory cannot use it to skip the check. A crate in a family still fails
`no-header` for every `.rs` file without a module comment: the generator
writes that header too.

`test_doc_audit.py` holds each of these cases:

```
python3 -m unittest discover -s tools/doc_audit -p 'test_*.py'
```

# release_notes

`notes.py` writes the release notes of a commit range, grouped by area, and
checks that every commit in the range has an area.

```
python3 tools/release_notes/notes.py BASE [HEAD]           # Markdown on stdout
python3 tools/release_notes/notes.py BASE [HEAD] --check   # exit 1 on "other"
python3 tools/release_notes/notes.py --selftest
```

## Areas

`taxonomy.toml` holds eight areas in order: proofs, privacy, apple, engine,
desktop, kernel, platform, release. A subject reads `area: what the change
does`. The area is the text before the first `: `, the first item of a
comma list, and `X proofs` reads as `X_proofs`. A pattern matches the whole
area, its first path segment, and for an area of several words its first
and last word, with `*` as a wildcard. The first area in file order with a
match wins.

A subject with no area, or an area that no pattern takes, lands in
"other", and `--check` prints each one and fails. A commit is then
classified on purpose: a pattern in `taxonomy.toml` for a new area name, or
a line in `overrides.toml` that gives one commit, by its ten-digit hash,
its area. A merge commit is left out.

## Tests

`--selftest` classifies seventeen subjects with known areas, among them a
comma list, an `X proofs` area, a two-word area and a sentence with no area.

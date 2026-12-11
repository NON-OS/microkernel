# doc_cite

`doc_cite` checks that each code citation in a page under `docs/` still
points at its code, and moves a citation that drifted to where its name is
now.

| Form | Example | Checked |
|---|---|---|
| symbol link | [`src/syscall/abi/tag.rs:23`](../../src/syscall/abi/tag.rs#L23 "tag4") | the file exists, the lines exist, and the lines hold the name in the title |
| line cite | `src/x.rs:42` or `src/x.rs:42-50` | the file and the lines exist |
| file reference | [text](../../src/x.rs) or `src/x.rs` | the file exists |

A link whose text is one identifier in backticks and has no title names
that identifier. A path in backticks counts only when its first part is a
top-level directory of the repository (`cites.py`).

```
python3 tools/doc_cite/doc_cite.py                  # every page
python3 tools/doc_cite/doc_cite.py docs/abi/*.md    # some pages
python3 tools/doc_cite/doc_cite.py --changed BASE   # what check-docs runs
python3 tools/doc_cite/doc_cite.py --report         # counts per directory
python3 tools/doc_cite/doc_cite.py --fix docs/abi/*.md
python3 tools/doc_cite/doc_cite.py --selftest
```

## In check-docs

`nonos-ci/check-docs.sh` runs `--changed` with its base: a citation on a
line the unit adds must hold, and a line cite added without a name fails.
A citation on a line the unit leaves alone prints as a note.

## Repair

`--fix` repairs from history (`fix.py`). `git blame` names the commit that
wrote the citation line; the cited lines as they were at that commit give
the name: the first identifier the sentence puts in backticks that those
lines held, else the name the first cited line defined. The file is
followed through renames, the name is found again, the nearest definition
first, and the citation becomes a symbol link with the same visible
`path:line` text. A citation whose file is gone with no rename, or whose
name is not found or found at two equally near lines, is printed as left
for a person.

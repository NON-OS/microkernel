# doc_cite

`doc_cite` checks that each code citation in a page under `docs/` still
points at its code, and moves a citation that drifted to where its name is
now.

| Form | Example | Checked |
|---|---|---|
| symbol link | [`src/syscall/abi/tag.rs:23`](../../src/syscall/abi/tag.rs#L23 "tag4") | the file exists, the lines exist, and the lines hold the name in the title |
| line cite | `src/syscall/abi/tag.rs:23` or `src/syscall/abi/tag.rs:20-25` | the file and the lines exist |
| file reference | text or `src/syscall/abi/tag.rs` | the file exists |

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

`nonos-ci/check-docs.sh` runs `--changed` with its base: a citation the
unit writes must hold, and a new line cite without a name fails. A
citation whose text a changed page already held at the base, on any of
those pages, is old: when it does not hold it prints as a note, so a unit
that rewrites or moves a line is not failed for a citation it did not
write.

## Repair

`--fix` repairs from history (`fix.py`). `git blame` names the commit that
wrote the citation line; the cited lines as they were at that commit give
the name: the first identifier the sentence puts in backticks that those
lines held, else the name the first cited line defined. The file is
followed through renames, the name is found again, the nearest definition
first, and the citation becomes a symbol link with the same visible
`path:line` text. When the file is gone, the name is looked for as a
definition in the same crate, preferring the directory the old file
became. When the lines no longer hold any name the sentence gives, a name
of five or more characters the sentence gives that the file, or one file
of the crate, defines is taken instead. A citation whose file is gone with no rename, or whose
name is not found or found at two equally near lines, is printed as left
for a person.

## Apostrophe s on the lines a sweep touches

`check-apostrophe-s.py` reads every line a unit adds, so a citation sweep
also rewrites the possessives and contractions on the lines it touches.
`apos.py BASE PAGE...` rewrites the forms that have one safe rewrite on
the lines changed since `BASE`: a contraction (`it is`), an owner named as
a kind of system part in front of its noun (`the kernel heap`), and a
proper name (`the Linux chip table`). It leaves `own` and an owner at the
end of a phrase alone, and prints every form left for a person.

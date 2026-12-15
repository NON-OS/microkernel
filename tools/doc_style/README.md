# `doc_style`: writing patterns kept out of the pages

`doc_style.py` reads Markdown pages and reports each line that holds a
pattern the [writing guide](../../docs/contributing/writing-documentation.md)
keeps out. It reads prose only: fenced code blocks, code spans and link
targets are skipped.

```
python3 tools/doc_style/doc_style.py [PATH ...] [--summary] [--fail-on PREFIX ...]
```

A PATH is a page or a directory, whose tracked `.md` files are read; a PATH
that does not exist exits 2. With no PATH it reads every tracked `.md` file,
except vendored upstream text (`third_party/`, `userland/upstream-src/`,
`userland/vendor/`) and the two pages that quote
the rules (the writing guide and this README). A hit prints as
`path:line: rule: text`; `--summary` prints one line of counts per rule.

## Rules

| Rule | What it finds | Source |
|---|---|---|
| `puffery` | praise words in place of a measured property | `words.json` |
| `stock` | stock vocabulary in place of a plain word | `words.json` |
| `hedge` | filler before a fact | `words.json` |
| `contrast` | the false contrast form | `words.json` |
| `summary` | a closing line that restates the page | `words.json` |
| `vague` | attribution to nobody | `words.json` |
| `preface` | a sentence about the text in place of the fact | `words.json` |
| `trace` | a line on how a file was produced, or an open marker | `words.json` |
| `em-dash` | U+2014 | `doc_style.py` |
| `curly-quote` | U+2018, U+2019, U+201C, U+201D | `doc_style.py` |
| `apostrophe-s` | a possessive or contraction ending in s | `doc_style.py` |
| `first-person` | first person plural; a number before the plural object form (microseconds) passes | `doc_style.py` |
| `emoji` | U+1F300 to U+1FAFF, U+2600 to U+27BF | `doc_style.py` |
| `title-case` | a heading whose words after the first are all capitalised | `doc_style.py` |

Phrases in `words.json` are regular expressions, matched without regard to
case at word edges. `allow` lists phrases in which a hit word is a technical
term (a landscape orientation); a hit inside one of them on the same
line is not reported. Words that are plain technical terms here (a test
harness, a bond unlock) are listed only in their stock phrases.
`heading_small_words` are the words a sentence case heading keeps in lower
case. Every listed phrase is written with one letter in
a character class (`r[o]bust`), so that the file passes the public text scrub
it serves.

## Exit status

It exits 0, also with hits. With `--fail-on PREFIX ...` it exits 1 when a
page under one of the prefixes has a hit. `nonos-ci/local-checks.sh` prints
the `--summary` line as a note; an area joins `--fail-on` there once its
pages are rewritten and clean.

## Tests

```
python3 -m unittest discover -s tools/doc_style -p 'test_*.py'
```

Each rule fires on a line that breaks it and stays quiet on one that does
not. The test file builds the banned text from parts.

## Limits

`title-case` reads a heading of proper names after a colon ("Audio: Intel
HD Audio") as title case. `stock` reports a word in its literal sense
outside the `allow` phrases. Both are reports, read by
a person before a page is changed.

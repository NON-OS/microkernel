#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The apostrophe s forms on the lines a unit adds.

  check-apostrophe-s.py check BASE

prints, as `path: line`, each line added since BASE that holds a possessive
or a contraction written with an apostrophe and s, and exits 1 when there is
one. A file of a vendored tree that its UPSTREAM.md names as upstream text is
left as upstream wrote it (apostrophe_source.upstream); its record is read
like any page. A file git reads as text but which is not UTF-8, such as a
fuzz seed, is read with its bad bytes replaced and gives no finding of its
own. tools/doc_cite/apos.py rewrites the forms that have a safe rewrite.
"""

import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import apostrophe_source as source  # noqa: E402
from apostrophe_source import added_lines  # noqa: E402,F401

# A letter, an apostrophe (straight or curly) and an s that ends the word.
FORM = re.compile("[A-Za-z][\x27\u2019]s\\b")


def findings(skip, lines, root=".", vendored=None):
    """Yield `path: line` for each of `lines` (path, line[, in a Python
    string]) that holds the form, but the paths of `skip` and upstream text."""
    for item in lines:
        path, line = item[0], item[1]
        if path in skip or source.upstream(path, root, vendored):
            continue
        if FORM.search(line):
            yield f"{path}: {line.strip()}"


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 2 or argv[0] != "check":
        print("usage: check-apostrophe-s.py check BASE", file=sys.stderr)
        return 2
    found = list(findings([], added_lines(argv[1])))
    for f in found:
        print(f)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How many release rows 0.9.4 has and how many have passed, from the one
place each is kept, and the sentences of README and the release notes that
say them, checked against it or written from it.

The rows are those of the tables headed Row on the part pages that
docs/release/0.9.4/README.md lists, and each page must hold as many as that
list says. The rows passed are those the gates page names on its line
Passed today, each reading passed on its own row."""

import re

GATES = "docs/release/0.9.4-gates.md"
PARTS = "docs/release/0.9.4/README.md"
README = "README.md"
NOTES = ".github/RELEASE_NOTES.md"
PASSED_LINE = re.compile(r"^Passed today: (\d+) rows? \(([^)]*)\)\.$", re.M)
ROWS_LINE = re.compile(r"^\[`0\.9\.4/`\]\(0\.9\.4/README\.md\), (\d+) rows\.$", re.M)
# The bullet of the notes that names each row passed, in words: its count is
# checked and written, the names in it checked.
BULLET = r"- Passed: \d+ rows?, .*?(?=\n- |\n\n)"
PART = re.compile(r"^\| \[([\w.-]+\.md)\]\(\1\) \| [^|]+ \| (\d+) \|$", re.M)


class CountError(ValueError):
    pass


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def rows_of(text):
    """The rows of the tables headed Row in the text of a page: [cells]."""
    out, inside = [], False
    for line in text.splitlines():
        if not line.startswith("|"):
            inside = False
            continue
        c = cells(line)
        if c[0] == "Row":
            inside = True
        elif inside and not set(c[0]) <= set("-: "):
            out.append(c)
    return out


def count(read):
    """(rows, [ids passed]) from the pages, `read(path)` giving the text of
    one; CountError names the first place they do not agree."""
    parts = read(PARTS)
    listed = PART.findall(parts)
    if not listed:
        raise CountError(f"{PARTS}: no list of pages and their rows")
    total = 0
    for page, said in listed:
        n = len(rows_of(read(f"docs/release/0.9.4/{page}")))
        if n != int(said):
            raise CountError(f"{PARTS}: {page} has {n} rows, the list says {said}")
        total += n
    gates = read(GATES)
    m = ROWS_LINE.search(gates)
    if not m or int(m.group(1)) != total:
        raise CountError(f"{GATES}: the rows of the parts are {total}, the page says "
                         f"{m.group(1) if m else 'none'}")
    m = PASSED_LINE.search(gates)
    if not m:
        raise CountError(f"{GATES}: no line Passed today: N rows (IDS).")
    ids = [i.strip() for i in m.group(2).split(",") if i.strip()]
    if int(m.group(1)) != len(ids):
        raise CountError(f"{GATES}: Passed today says {m.group(1)} and names {len(ids)}")
    status = {c[0]: c for c in rows_of(gates)}
    for i in ids:
        if i not in status or not any(c.startswith("passed") for c in status[i][1:]):
            raise CountError(f"{GATES}: {i} is named passed and its row does not read passed")
    return total, ids


def said(total, ids):
    """{path: [(pattern, what it must read)]}: the sentences that state the count."""
    n = len(ids)
    return {
        README: [(r"all \d+ \[release gates\]", f"all {total} [release gates]"),
                 (r"on one booted image; \d+ ha(?:ve|s) passed", f"on one booted image; {n} {'has' if n == 1 else 'have'} passed")],
        NOTES: [(r"today \d+ of\n\d+ rows have passed", f"today {n} of\n{total} rows have passed"),
                (BULLET, None),
                (r"The other \d+ rows have not passed", f"The other {total - n} rows have not passed"),
                (r"- \d+ of \d+ release rows have not passed", f"- {total - n} of {total} release rows have not passed")],
    }


def bullet_count(n):
    return f"- Passed: {n} row{'s' if n != 1 else ''}, "


def check(read, total, ids):
    """[(path, what it says, what it must say)] where a page parts from the count."""
    wrong = []
    for path, wants in said(total, ids).items():
        text = read(path)
        for pattern, want in wants:
            found = re.findall(pattern, text, re.S)
            if want is None:
                head = bullet_count(len(ids))
                if not found:
                    wrong.append((path, "nothing", head + "and each row by name"))
                elif not found[0].startswith(head):
                    wrong.append((path, found[0].split(",")[0], head.rstrip(", ")))
                else:
                    wrong += [(path, f"no {i}", f"{i} named") for i in ids
                              if not re.search(rf"\b{re.escape(i)}\b", found[0])]
                continue
            if found != [want]:
                wrong.append((path, found[0] if found else "nothing", want))
    return wrong


def write(read, total, ids):
    """{path: new text} with each count set; the names of the rows passed are
    words a person writes, and check() says when one is missing."""
    out = {}
    for path, wants in said(total, ids).items():
        text = read(path)
        for pattern, want in wants:
            if want is None:
                text = re.sub(r"- Passed: \d+ rows?, ", lambda _m: bullet_count(len(ids)), text, count=1)
            else:
                text = re.sub(pattern, lambda _m, w=want: w, text, count=1)
        out[path] = text
    return out

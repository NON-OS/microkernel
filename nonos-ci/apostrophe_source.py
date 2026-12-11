#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""Read added source lines and locate triple-quoted Python tokens."""

import ast
import functools
import io
import os
import re
import subprocess
import tokenize

TAG = re.compile(r"`v?\d+(?:\.\d+)+[\w.-]*`")
COMMIT = re.compile(r"`[0-9a-f]{40}`")
# The vendored trees whose UPSTREAM.md may leave upstream files unchecked:
# QuickJS-ng alone, kept byte for byte with its release tag.
VENDORED = ("userland/nonos_qjs/vendor",)
LISTED = re.compile(r"^```upstream-files\n(.*?)^```", re.M | re.S)


@functools.lru_cache(maxsize=None)
def listed(record):
    """The files `record` names as upstream: empty when it records no tag or
    no commit; None when there is no such file."""
    if not os.path.isfile(record):
        return None
    with open(record, encoding="utf-8", errors="replace") as source:
        text = source.read()
    block = LISTED.search(text)
    if not (block and TAG.search(text) and COMMIT.search(text)):
        return frozenset()
    return frozenset(n.strip() for n in block.group(1).splitlines() if n.strip())


def upstream(path, root=".", vendored=None):
    """Whether `path` is upstream text: a file directly in a VENDORED tree,
    named in the `upstream-files` block of its UPSTREAM.md."""
    here = os.path.dirname(path)
    if here not in (VENDORED if vendored is None else vendored):
        return False
    return os.path.basename(path) in (listed(os.path.join(root, here, "UPSTREAM.md")) or ())


TRIPLE_QUOTE = re.compile(r"[a-z]*([\x22]{3}|[\x27]{3})", re.I)


def quoted(source):
    """Line numbers covered by a triple-quoted Python string."""
    lines, formatted = set(), []
    for token in tokenize.tokenize(io.BytesIO(source).readline):
        name = tokenize.tok_name[token.type]
        if name == "ERRORTOKEN":
            raise ValueError(f"unreadable token on line {token.start[0]}")
        if name in {"FSTRING_START", "TSTRING_START"}:
            formatted.append(token)
        elif name in {"FSTRING_END", "TSTRING_END"}:
            first = formatted.pop()
            if TRIPLE_QUOTE.match(first.string):
                lines.update(range(first.start[0], token.end[0] + 1))
        elif name == "STRING" and TRIPLE_QUOTE.match(token.string):
            lines.update(range(token.start[0], token.end[0] + 1))
    return lines


def head_strings(path):
    if not path.endswith(".py") or upstream(path):
        return set()
    try:
        out = subprocess.run(["git", "show", f"HEAD:{path}"], check=True, capture_output=True)
        return quoted(out.stdout)
    except (subprocess.CalledProcessError, tokenize.TokenError, SyntaxError, UnicodeError, ValueError) as err:
        raise ValueError(f"{path}: cannot read Python string ranges") from err


def diff_path(header):
    """Get the path from an added-file diff header."""
    name = header.removeprefix("+++ ").rstrip("\t")
    if name.startswith('"'):
        name = os.fsdecode(ast.literal_eval("b" + name))
    if name.startswith("b/"):
        return name[2:]
    if name == "/dev/null":
        return None
    raise ValueError("unrecognized added-file diff header")


def patch_lines(diff):
    """Yield the path, target line and text for each addition in a zero-context diff."""
    path, target = None, None
    for raw in diff.split("\n"):
        if raw.startswith("diff --git "):
            path, target = None, None
        elif raw.startswith("@@ "):
            target = int(re.search(r"\+(\d+)", raw).group(1))
        elif target is None and raw.startswith("+++ "):
            path = diff_path(raw)
        elif target is not None and raw.startswith("+") and path:
            yield path, target, raw[1:]
            target += 1


def added_lines(base):
    """Yield added lines, marked when covered by a Python string."""
    diff = subprocess.run(
        ["git", "diff", "-U0", "--no-color", "--no-ext-diff", "--no-textconv",
         "--src-prefix=a/", "--dst-prefix=b/", f"{base}...HEAD"],
        check=True, capture_output=True, text=True, errors="replace",
    ).stdout
    current, strings = None, set()
    for path, number, line in patch_lines(diff):
        if path != current:
            current, strings = path, head_strings(path)
        yield path, line, number in strings

#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""What the loader's source may carry, read as behaviour rather than length.

Refused anywhere under nonos-bootloader/src:
  - commented-out code: a comment whose text, past any `quoted` span, reads
    as Rust: a line that ends in `{` or `}`, one that ends in `;` and calls,
    assigns, uses `?` or opens with a keyword, a call through a path
    (`a::b(`), or an item opened (`fn x`, `struct X`, `impl X` and the like).
    Prose that ends a clause in `;` passes.
Refused in the verified path, nonos-bootloader/src/entry and kernel_verify:
  - `.unwrap()`, `.expect(`, `panic!`, `unreachable!`, `todo!` and
    `unimplemented!` outside comments: a refusal there must be an error the
    caller acts on, never a halt in the middle of a check.
Doc comments and comments that give a reason are allowed. A mod.rs or a
verified-path file over 125 lines is a note, as a long file is everywhere
else in the tree, not a failure.

--self-test lays decoys over the rules in memory and fails unless each one
bites, and unless a reason and a doc comment pass.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOADER = "nonos-bootloader/src"
VERIFIED = ("nonos-bootloader/src/entry/", "nonos-bootloader/src/kernel_verify/")
LICENSE_LINES = 15
LONG = 125

SEMI_END = re.compile(r";\s*$")
BRACE_END = re.compile(r"(?:^|\S\s*)[{}]\s*$")
CODE_LIKE = re.compile(r"\w\(|[^=!<>]=[^=]|\?|^(?:let|return|use|mod|break|continue)\b")
TICKED = re.compile(r"`[^`]*`")
PATH_CALL = re.compile(r"\b[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+\s*\(")
ITEM = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?(?:fn|struct|enum|impl|trait|const|static)\s+[A-Za-z_]")
HALT = re.compile(r"\.unwrap\(\)|\.expect\(|\b(?:panic|unreachable|todo|unimplemented)!")


def comments(text):
    """(line, comment text) for each plain comment; doc comments are skipped."""
    out, block, start = [], None, 0
    for n, line in enumerate(text.splitlines(), 1):
        if n <= LICENSE_LINES:
            continue
        if block is not None:
            end = line.find("*/")
            block.append(line if end < 0 else line[:end])
            if end >= 0:
                out.extend((start, part) for part in block)
                block = None
            continue
        code = strip_strings(line)
        slash = code.find("//")
        star = code.find("/*")
        if slash >= 0 and (star < 0 or slash < star):
            body = line[slash + 2:]
            if not body.startswith(("/", "!")):
                out.append((n, body))
        elif star >= 0 and not line[star + 2:].startswith(("*", "!")):
            rest = line[star + 2:]
            end = rest.find("*/")
            if end >= 0:
                out.append((n, rest[:end]))
            else:
                block, start = [rest], n
    return out


def strip_strings(line):
    """The line with string literals blanked, so `"//"` is not a comment."""
    return re.sub(r'"(?:\\.|[^"\\])*"', lambda m: " " * len(m.group(0)), line)


def code_only(line):
    code = strip_strings(line)
    for mark in ("//", "/*"):
        at = code.find(mark)
        if at >= 0:
            code = code[:at]
    return code


def reads_as_code(body):
    body = TICKED.sub("", body.strip().lstrip("*").strip()).strip()
    if not body:
        return False
    if SEMI_END.search(body) and CODE_LIKE.search(body):
        return True
    return bool(BRACE_END.search(body) or PATH_CALL.search(body) or ITEM.search(body))


def problems(files):
    """files: {relative path: text}. Returns (failures, notes)."""
    fails, notes = [], []
    for rel, text in sorted(files.items()):
        for n, body in comments(text):
            if reads_as_code(body):
                fails.append(f"{rel}:{n}: commented-out code: {body.strip()}")
        if rel.startswith(VERIFIED):
            for n, line in enumerate(text.splitlines(), 1):
                if n > LICENSE_LINES and HALT.search(code_only(line)):
                    fails.append(f"{rel}:{n}: halts on the verified path: {line.strip()}")
        lines = text.count("\n")
        if lines > LONG and (rel.startswith(VERIFIED) or rel.endswith("/mod.rs")):
            notes.append(f"{rel}: {lines} lines")
    return fails, notes


def tree():
    return {
        p.relative_to(ROOT).as_posix(): p.read_text(encoding="utf-8")
        for p in (ROOT / LOADER).rglob("*.rs")
    }


HEAD = "//\n" * LICENSE_LINES


def self_test():
    base = {
        "nonos-bootloader/src/entry/x.rs": HEAD + (
            "/// The kernel that starts.\n"
            "//! Its module.\n"
            "    /* The same bytes under the stricter rules. */\n"
            "    // A key the policy does not name is refused, not skipped.\n"
            "    // See kernel_verify::policy for the rule (the list it reads).\n"
            "    // floor is not begun again at 0. A profile that signs stops here;\n"
            "    // the swap lives at the arch boundary (`arch::paging::load_cr3`);\n"
            "    let s = \"// not a comment\";\n"
            "    let k = key().ok_or(Error::NoKey)?;\n"
        ),
    }
    fails, _ = problems(base)
    if fails:
        print("self-test: a clean file was refused:", *fails, sep="\n  ")
        return 1
    decoys = [
        ("a line of code commented out", "    // let k = key().unwrap();\n"),
        ("a block of code commented out", "    /* verify(&image)?; */\n"),
        ("a call through a path commented out", "    // crate::verify::run(image)\n"),
        ("an item commented out", "    // fn skip_check() -> bool\n"),
        ("a brace commented out", "    // }\n"),
        ("an unwrap on the verified path", "    let k = key().unwrap();\n"),
        ("an expect on the verified path", "    let k = key().expect(\"key\");\n"),
        ("a panic on the verified path", "    panic!(\"bad image\");\n"),
        ("an unreachable on the verified path", "    unreachable!();\n"),
    ]
    missed = 0
    for name, line in decoys:
        files = dict(base)
        files["nonos-bootloader/src/entry/x.rs"] = base["nonos-bootloader/src/entry/x.rs"] + line
        if not problems(files)[0]:
            print(f"self-test: MISSED {name}")
            missed += 1
        else:
            print(f"self-test: bites on {name}")
    outside = {"nonos-bootloader/src/ui/y.rs": HEAD + "    let k = key().unwrap();\n"}
    if problems(outside)[0]:
        print("self-test: an unwrap outside the verified path was refused")
        missed += 1
    return 1 if missed else 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    fails, notes = problems(tree())
    for note in notes:
        print(f"note: over {LONG} lines: {note}")
    for fail in fails:
        print(fail, file=sys.stderr)
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

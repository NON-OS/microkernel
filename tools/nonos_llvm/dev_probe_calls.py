# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The one --dev call of tools/nonos-native-check (adr/0006, the probe
page), read over the text of the tree as dev_probe_rules.tree finds it: on
the cc-test line of userland/nonos_llvm/build.sh, to the check that file
names, and no call of the check in program mode with a word after
NONOS_MUSL that the shell makes at run time."""

import re
import shlex

from nonos_llvm.dev_probe_rules import BUILD, OWN, code_lines

# The one call: the check named once in BUILD, then run on cc-test.
CHECK_SET = 'CHECK="$ROOT/tools/nonos-native-check"'
CC_TEST = re.compile(r'bash "\$CHECK" program x86_64 "\$B/bin/cc-test" "\$MUSL" --dev(?:\s|$)')
# --dev of other tools, each as its exact line: any other --dev word in
# code is a call of the check, however it is spelled.
OTHER = {
    ("tools/nonos-dev-floor-approve",
     'cmd = ["python3", str(ROOT / "tools/nonos-policy-approve"), "floor", "--dev",'),
    ("tools/nonos_policy/cli.py", 'p.add_argument("--dev", action="store_true",'),
    ("tools/nonos_policy/floor.py", "(--dev, which only `make dev-floor-approve` passes), and the loader logs it."),
}
# A dash may come before it, as in ${D:---dev}; quotes are dropped first,
# so "--de"v and -""-dev are counted too.
WORD = re.compile(r"(?<!\w)--dev(?![\w-])")
# A call of the check in program mode: the word after NONOS_MUSL is --dev
# or ends the command, never one that makes a word at run time ("$DEV").
PROGRAM = re.compile(r'(?:nonos-native-check|\$\{?CHECK\}?)"?\s+program\s')
PLAIN = re.compile(r"--dev$|\d?>|[|&;]")


def dev_calls(files):
    """(path, line), once per --dev word, of every call of the check: each
    --dev in code but those of OTHER. The check, its parts, the design pages
    and the rule with its tests make no call."""
    return [(path, line) for path, text in sorted(files.items())
            if path != "tools/nonos-native-check" and path not in OWN
            and not path.startswith(("tools/nonos_native_check/", "adr/"))
            for line in code_lines(path, text) if (path, line) not in OTHER
            for _ in WORD.findall(re.sub("[\"']", "", line))]


def fourth_problems(files):
    """A call of the check in program mode whose word after NONOS_MUSL is
    not a plain one, or that the shell words of its line cannot be read
    from: "$DEV" and the like make --dev where no rule sees it."""
    out = []
    for path, text in sorted(files.items()):
        for line in code_lines(path, text) if path not in OWN else ():
            found = PROGRAM.search(line)
            try:
                words = shlex.split(line[found.end():].rstrip("\\")) if found else []
            except ValueError:
                words = ["(unreadable)"] * 4
            if len(words) > 3 and words[2] != "--traps" and not PLAIN.match(words[3]):
                out.append(f"{path}: the check is called with a word made at run time: {line}")
    return out


def call_problems(files):
    calls, build = dev_calls(files), files.get(BUILD, "")
    # Every line of BUILD that names CHECK but to read it sets it.
    sets = [line for line in code_lines(BUILD, build) if re.search(r"(?<![$\w{])CHECK\b", line)]
    if len(calls) == 1 and calls[0][0] == BUILD and CC_TEST.match(calls[0][1]) and sets == [CHECK_SET]:
        return fourth_problems(files)
    return [f"--dev must be passed once, on the cc-test line of {BUILD}, to {CHECK_SET}; found: {calls}"]

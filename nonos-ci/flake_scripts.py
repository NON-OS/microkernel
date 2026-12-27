#!/usr/bin/env python3
"""Run the scripts a static check of the flake runs, before a unit lands.

    python3 nonos-ci/flake_scripts.py static-abi static-hygiene

The list is read from tools/nix/checks.nix, so there is one. The flake stops
at the first script that fails; here every one runs, side by side, and each
that fails is said with the end of its output.
"""

import os
import re
import shlex
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
CHECKS = "tools/nix/checks.nix"
# A scripts list may hold strings and comments; a call of Nix in it could not
# be run here, so a list that holds one is refused. A line before the list
# puts the tools of the sandbox on PATH; here they are the ones of the machine.
LIST = r'^    %s = static "[^"]+" \((?:"export PATH=[^\n]*" \+ )?scripts \[\n(.*?)^    \]\);'
COMMENT = re.compile(r"^\s*#.*$", re.M)
STRING = re.compile(r'"([^"]*)"')


def listed(text, name):
    m = re.search(LIST % re.escape(name), text, re.M | re.S)
    if not m:
        raise SystemExit(f"flake_scripts: {CHECKS} has no list of scripts named {name}")
    body = COMMENT.sub("", m.group(1))
    if STRING.sub("", body).strip() or "${" in body:
        raise SystemExit(f"flake_scripts: {name} holds more than script lines")
    return STRING.findall(body)


def run(line):
    ran = subprocess.run([sys.executable, *shlex.split(line)], cwd=ROOT, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
    return line, ran.returncode, ran.stdout


def main(names):
    with open(os.path.join(ROOT, CHECKS)) as f:
        text = f.read()
    lines = [line for name in names for line in listed(text, name)]
    if not lines:
        raise SystemExit("flake_scripts: name a static check")
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        ran = list(pool.map(run, lines))
    # A script a signal ended, as the kernel ends one when memory runs out,
    # gave no verdict: it runs once more, alone, and that run counts.
    red = [r for r in (run(r[0]) if r[1] < 0 else r for r in ran) if r[1] != 0]
    for line, code, said in red:
        print(f"::error::python3 {line} exits {code}")
        print("\n".join(said.splitlines()[-12:]))
    print(f"flake_scripts: {len(lines)} scripts of {', '.join(names)}, {len(red)} failed")
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

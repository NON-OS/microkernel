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
"""java-test: the static Java launcher linked again, with the main of
userland/nonos_java/suite/runner.c in place of its own.

    python3 -m nonos_java.relink LAUNCHER_DIR RUNNER_O OUT [--objcopy TOOL]

OpenJDK keeps the command that linked the static launcher in
LAUNCHER_DIR/*_run_ld.cmdline (make/common/MakeBase.gmk, ExecuteWithLog).
That command is run again with three changes: its main.o is a copy whose
`main` is renamed nonos_java_launcher_main (llvm-objcopy --redefine-sym),
RUNNER_O follows it, and the output is OUT. Everything else, the libraries
whole, the flags and the linker, is as the launcher was linked, so OUT is
the launcher with one object more. The command is kept in OUT.cmdline."""

import argparse
import glob
import os
import shlex
import subprocess
import sys

RENAMED = "nonos_java_launcher_main"


class Refused(Exception):
    pass


def words(text):
    """The working directory (None for the current one) and the words of a
    link command, as ExecuteWithLog wrote it, with a `cd DIR ;` before it
    when the objects were named relative to DIR. Unquoted ;, & and | are
    words of their own, whether spaced or not, so no chained command gets
    past as a word of the link."""
    lex = shlex.shlex(text, posix=True, punctuation_chars=";&|")
    lex.whitespace_split, lex.commenters = True, ""
    w = list(lex)
    cwd = None
    if len(w) > 3 and w[0] == "cd" and w[2] == ";":
        cwd, w = w[1], w[3:]
    if any(word and set(word) <= set(";&|") for word in w):
        raise Refused("the link command is more than one command")
    return cwd, w


def expand(w, cwd):
    """Each @FILE word replaced by the words of FILE."""
    out = []
    for word in w:
        if word.startswith("@"):
            path = os.path.join(cwd or "", word[1:])
            with open(path, encoding="utf-8") as f:
                out += shlex.split(f.read())
        else:
            out.append(word)
    return out


def rewrite(w, renamed, runner, output):
    """The link command `w` with its one main.o replaced by `renamed` and
    `runner`, and its one output by `output`; and the main.o it named."""
    mains = [i for i, word in enumerate(w) if os.path.basename(word) == "main.o"]
    outs = [i for i, word in enumerate(w) if word == "-o"]
    if len(mains) != 1:
        raise Refused(f"the link command names main.o {len(mains)} times, not once")
    if len(outs) != 1 or outs[0] + 1 >= len(w):
        raise Refused("the link command does not name its output once with -o")
    main = w[mains[0]]
    new = list(w)
    new[outs[0] + 1] = output
    new[mains[0]:mains[0] + 1] = [renamed, runner]
    return new, main


def relink(launcher_dir, runner, output, objcopy="llvm-objcopy"):
    found = glob.glob(os.path.join(launcher_dir, "*_run_ld.cmdline"))
    if len(found) != 1:
        raise Refused(f"{len(found)} link commands in {launcher_dir}, not one")
    with open(found[0], encoding="utf-8") as f:
        cwd, w = words(f.read())
    output, runner = os.path.abspath(output), os.path.abspath(runner)
    renamed = output + ".main.o"
    new, main = rewrite(expand(w, cwd), renamed, runner, output)
    subprocess.run([objcopy, f"--redefine-sym=main={RENAMED}", os.path.join(cwd or "", main), renamed],
                   check=True)
    with open(output + ".cmdline", "w", encoding="utf-8") as f:
        f.write(shlex.join(new) + "\n")
    subprocess.run(new, cwd=cwd, check=True)
    return output


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java.relink", description=__doc__.split("\n\n")[0])
    ap.add_argument("launcher_dir")
    ap.add_argument("runner")
    ap.add_argument("out")
    ap.add_argument("--objcopy", default=os.environ.get("NONOS_OBJCOPY", "llvm-objcopy"))
    a = ap.parse_args(argv)
    try:
        print(relink(a.launcher_dir, a.runner, a.out, a.objcopy))
    except (Refused, OSError, subprocess.CalledProcessError) as e:
        print(f"nonos_java.relink: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

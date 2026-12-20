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
"""Running one command of a step, its whole output kept in a log of the run.

Each command gets its own log under the out directory, named for the step,
so the evidence of a run is the directory and not the terminal. A command
that cannot start is a failed check with the reason, not an exception."""

import os
import subprocess


class Ctx:
    """What every step reads: the checkout, the run directory, the options."""

    def __init__(self, root, out, opts, commit=""):
        self.root = root
        self.out = out
        self.opts = opts
        self.commit = commit

    def log(self, name):
        return os.path.join(self.out, f"{name}.log")


def run(ctx, name, argv, timeout=None, cwd=None):
    """(exit code, output) of argv run in the checkout; the output also goes
    to <out>/<name>.log. Exit 127 when it cannot start, 124 on timeout."""
    try:
        done = subprocess.run(argv, cwd=cwd or ctx.root, capture_output=True, text=True,
                              errors="replace", timeout=timeout)
        code, text = done.returncode, done.stdout + done.stderr
    except FileNotFoundError as e:
        code, text = 127, f"cannot run {argv[0]}: {e.strerror}\n"
    except subprocess.TimeoutExpired:
        code, text = 124, f"{argv[0]} passed its bound of {timeout} s\n"
    with open(ctx.log(name), "w") as f:
        f.write(f"$ {' '.join(argv)}\n{text}exit {code}\n")
    return code, text


def tail(text, n=3):
    return [l for l in text.splitlines() if l.strip()][-n:]

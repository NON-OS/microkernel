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
"""Compare libc, libc++, Lua, Ruby, Perl, PHP, OCaml, Java, Kotlin, Erlang, Elixir, cc, rustc, Go std or CPython test verdicts
against completed Linux results."""

import argparse
from collections import Counter
import json
import sys
from pathlib import Path

from . import compare, parse

# The suites whose Linux log ends in a runner summary the counts are held to.
REFERENCE = {"libc-test": "Linux libc-test", "libcxx-test": "Linux libc++",
             "zig-std": "Linux Zig std", "lua": "Linux Lua", "ruby": "Linux Ruby",
             "perl": "Linux Perl", "php": "Linux PHP", "ocaml": "Linux OCaml",
             "java": "Linux Java", "kotlin": "Linux Kotlin",
             "erlang": "Linux Erlang/OTP", "elixir": "Linux Elixir", "r": "Linux R", "cc": "Linux cc",
             "swift": "Linux Embedded Swift",
             "rustc": "Linux rustc", "go": "Linux Go std",
             "haskell": "Linux Haskell"}


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_libc_compare", description=__doc__.split("\n\n")[0])
    ap.add_argument("linux_log", type=Path)
    ap.add_argument("nonos_log", type=Path)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--suite", default="libc-test",
                    help="the name of the suite in the report: libc-test, libcxx-test, zig-std, lua, ruby, "
                         "perl, php, ocaml, java, kotlin, erlang, elixir, haskell, r, swift, cc, rustc, go "
                         "or regrtest")
    a = ap.parse_args(argv)
    linux, summary = parse.report(a.linux_log.read_text(encoding="utf-8", errors="replace"))
    nonos, _ = parse.verdicts(a.nonos_log.read_text(encoding="utf-8", errors="replace"))
    for path, verdicts in ((a.linux_log, linux), (a.nonos_log, nonos)):
        if not any(result != "unfinished" for result in verdicts.values()):
            print(f"nonos_libc_compare: {path} holds no test verdict", file=sys.stderr)
            return 1
    unfinished = sorted(name for name, result in linux.items() if result == "unfinished")
    if unfinished:
        print(f"nonos_libc_compare: Linux tests without a verdict: {', '.join(unfinished)}", file=sys.stderr)
        return 1
    if a.suite in REFERENCE:
        reference = REFERENCE[a.suite]
        if summary is None:
            print(f"nonos_libc_compare: {reference} reference has no final summary", file=sys.stderr)
            return 1
        if summary.total != len(linux):
            print(f"nonos_libc_compare: {reference} summary declares {summary.total} tests "
                  f"but the log names {len(linux)}", file=sys.stderr)
            return 1
        counts = Counter(linux.values())
        mismatches = [f"{kind} {counts[kind]} != {reported}" for kind, reported in summary.counts.items()
                      if counts[kind] != reported]
        if mismatches:
            print(f"nonos_libc_compare: {reference} verdict counts differ from summary: "
                  + ", ".join(mismatches), file=sys.stderr)
            return 1
    r = compare.compare(linux, nonos)
    print(json.dumps(r, indent=1) if a.json else "\n".join(compare.lines(r, a.suite)))
    return 0


if __name__ == "__main__":
    sys.exit(main())

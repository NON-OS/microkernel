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
"""The setup of an all.T entry of the GHC testsuite: whether a test of it
runs as one case of haskell-test, the program of the threaded runtime
built by the cross compiler for x86_64 with 64-bit words, and if not, why.
A setup is a name, a call or a list of them; every part must be one that
only speaks of another platform, another way or the speed of the run."""

import re

# Parts that leave the run of the test on x86_64 as it is: other
# platforms (the JavaScript back end, i386, Darwin on i386, Windows), the
# fast mode of the testsuite, extra ways, the threaded ways this program is
# of, and GHCi. The ways of two capabilities (concurrent_ways, +RTS -N2)
# are not among them: an unregisterised runtime has one.
SAME = [re.compile(p) for p in (
    r"normal", r"js_skip", r"js_broken\(\d+\)", r"js_fragile\(\d+\)",
    r"omit_ghci", r"only_threaded_ways",
    r"only_ways\(\['threaded1'(, 'threaded2')?(, 'nonmoving_thr')?\]\)",
    r"when\(fast\(\), skip\)", r"when\(platform\('i386-apple-darwin'\), .*\)",
    r"when\(opsys\('mingw32'\), fragile\(\d+\)\)", r"when\(arch\('i386'\), .*\)",
    r"unless\(wordsize\(64\), skip\)", r"when\(wordsize\(32\), skip\)", r"unless\(js_arch\(\),\s*extra_ways\(\[.*\]\)\)",
    r"extra_ways\(\[.*\]\)", r"when\(js_arch\(\), run_timeout_multiplier\(\d+\)\)",
)]
# The first that matches a part names why the test is left out.
WHY = [(re.compile(p), w) for p, w in (
    (r"exit_code\((\d+)\)", "ends with exit code {0}; a case passes at 0 alone"),
    (r"only_ways\(concurrent_ways\)", "runs with two capabilities alone; the runtime here has one (calls.md)"),
    (r"extra_run_opts\(", "runs with arguments or runtime options of its own"),
    (r"extra_files\(", "reads files of its test directory"),
    (r"req_c|req_cmm", "carries C or Cmm sources of its own"),
    (r"ignore_stdout", "its output is not compared"),
    (r"expect_broken|fragile", "the testsuite marks it broken or fragile"),
    (r"only_ways\(\['normal'\]\)|omit_ways\(", "the testsuite keeps it out of the threaded way"),
    (r"unless\(wordsize\(32\), skip\)", "for 32-bit words alone"),
    (r"skip$", "the testsuite skips it"),
)]


def parts(setup):
    """The top-level parts of a setup: a list split at its commas."""
    s = setup.strip()
    if not (s.startswith("[") and s.endswith("]")):
        return [s]
    out, depth, cur = [], 0, ""
    for ch in s[1:-1]:
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
            continue
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        cur += ch
    return [p for p in out + [cur.strip()] if p]


def why_not(setup):
    """None when the test runs as a case, else the reason it does not."""
    for part in parts(setup):
        if any(p.fullmatch(part) for p in SAME):
            continue
        for pattern, why in WHY:
            m = pattern.search(part)
            if m:
                return why.format(*m.groups())
        return f"its setup {part} is not one the runner reads"
    return None

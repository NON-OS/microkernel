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
"""One runner log as the last verdict of each test: the runner of libc-test and
libcxx-test (PASS name, FAIL name, ...) or CPython regrtest runner
(RESULT name WORD). A line may carry the
the bracketed prefixes of serial console; the verdict words are the runner. A test
that a resume reports again keeps the later verdict; one that started and
reported nothing is "unfinished"."""

import re
from typing import NamedTuple

# Serial can mix kernel diagnostics with the output of the suite.
# Accept the transport and suite labels used by the conformance runners.
# [java-test], the label of the capsule that runs java-test and kotlin-test,
# is a prediction until a booted run shows it.
PREFIX = (r"^(?:\[serial\]\s*)?(?:\[(?:libc-test|libcxx-test|zig-std|lua-test|ruby-test|perl-test|php-test|ocaml-test"
          r"|java-test|erlang-test|elixir-test|haskell-test|r-test|swift-embedded-test|cc-test|rustc-test|go-std|cpython|regrtest)\]\s*)?")
# XFAIL is a case libc-test knows to fail on NONOS, failing for the reason
# its list states (userland/nonos_musl/test/build-libc-test.sh): kind "known".
VERDICT = re.compile(PREFIX + r"(PASS|FAIL|XFAIL|CRASH|TIMEOUT|SKIP) ([^\s:]+)(.*)$")
# The regrtest runner of CPython (userland/nonos_cpython/nonos_regrtest.py): one
# RESULT line a module. NO_TESTS is a skip; ENV_CHANGED, INTERRUPTED and
# ERROR are failures of their own name; HUNG is a timeout.
RESULT = re.compile(PREFIX + r"RESULT (\S+) (PASS|FAIL|SKIP|ENV_CHANGED|NO_TESTS|INTERRUPTED|ERROR|HUNG|CRASH)\b")
RESULT_KIND = {"NO_TESTS": "skip", "HUNG": "timeout"}
STARTED = re.compile(PREFIX + r"RUN \d+ (\S+)\s*$")
# go-std ends its SUMMARY with the batch it ran: "(batch K)".
# libc-test counts its known failures apart: "fail F known K crash ...".
SUMMARY = re.compile(PREFIX + r"SUMMARY total (\d+) pass (\d+) fail (\d+) (?:known (\d+) )?"
                     r"crash (\d+) timeout (\d+) skip (\d+)(?: \(batch \d+\))?\s*$")
SUMMARY_LINE = re.compile(PREFIX + r"SUMMARY\b")
SUMMARY_REPLAY = re.compile(PREFIX + r"SUMMARY already complete in this boot(?: \(batch \d+\))?\s*$")
SUMMARY_KINDS = ("pass", "fail", "known", "crash", "timeout", "skip")
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")


class Summary(NamedTuple):
    total: int
    counts: dict[str, int]


def report(text):
    """Read each verdict and the latest complete runner summary."""
    out, summary = {}, None
    for raw in text.splitlines():
        line = ANSI.sub("", raw).rstrip("\r")
        m = RESULT.search(line)
        if m:
            summary = None
            out[m.group(1)] = RESULT_KIND.get(m.group(2), m.group(2).lower())
            continue
        m = VERDICT.search(line)
        if m:
            summary = None
            word, name, rest = m.groups()
            kind = "known" if word == "XFAIL" else word.lower()
            if kind == "fail" and "timed out" in rest:
                kind = "timeout"
            out[name] = kind
            continue
        m = STARTED.search(line)
        if m:
            summary = None
            out[m.group(1)] = "unfinished"
            continue
        if SUMMARY_LINE.match(line) and not SUMMARY_REPLAY.match(line):
            summary = None
            if m := SUMMARY.match(line):
                declared, *counts = (None if g is None else int(g) for g in m.groups())
                kinds = {k: c for k, c in zip(SUMMARY_KINDS, counts) if c is not None}
                if sum(kinds.values()) == declared:
                    summary = Summary(declared, kinds)
    return out, summary


def verdicts(text):
    """Read each verdict and the final summary total, when present."""
    out, summary = report(text)
    return out, summary.total if summary else None

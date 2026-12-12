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
"""Which tests of the PHP source tree php-test runs: every .phpt under
DIRS that one request of the runner can run as run-tests.php would, with
no network, no other process and no extension the NONOS build leaves out.
A test is left out for the first rule of RULES it meets, or for a section
the runner does not run; `chosen` gives both lists, in the order of the
tree, and the reason of each test left out."""

import os
import re

from . import phpt

DIRS = (
    "Zend/tests",
    "ext/standard/tests/array",
    "ext/standard/tests/assert",
    "ext/standard/tests/class_object",
    "ext/standard/tests/math",
    "ext/standard/tests/serialize",
    "ext/standard/tests/strings",
    "ext/standard/tests/url",
    "ext/standard/tests/versioning",
)

# The sections the runner runs (suite/case.h) or reads past.
SECTIONS = {"TEST", "DESCRIPTION", "CREDITS", "FILE", "EXPECT", "EXPECTF", "EXPECTREGEX",
            "INI", "SKIPIF", "CLEAN", "EXTENSIONS", "CONFLICTS", "WHITESPACE_SENSITIVE"}

# The extensions of the build (userland/nonos_php/configure.args).
BUILT = {"core", "ctype", "date", "filter", "hash", "json", "mbstring", "pcre", "random",
         "reflection", "spl", "standard", "tokenizer", "zlib"}

# (reason, pattern over FILE, SKIPIF and CLEAN), in order.
RULES = (
    ("starts another process", r"proc_open|shell_exec|\bexec\s*\(|\bsystem\s*\(|passthru|popen\s*\("
     r"|pcntl_|posix_|`|PHP_BINARY|TEST_PHP_"),
    ("uses the network", r"fsockopen|stream_socket_|socket_|gethostby|dns_|getmxrr|\bmail\s*\("
     r"|https?://|ftp://|udp://|tcp://"),
    ("needs a timer or waits", r"set_time_limit|max_execution_time|\bsleep\s*\(|time_nanosleep"
     r"|SKIP_SLOW_TESTS|SKIP_PERF_SENSITIVE"),
    ("reads a file outside its directory", r"\.\./"),
    ("calls every function, chroot and proc_nice among them", r"arginfo_zpp_mismatch\.inc"),
)
INI_RULES = (
    ("an INI value the runner does not fill in", r"\{"),
    ("errors on the standard error", r"display_errors\s*=\s*stderr"),
)


def reason(path):
    """Why the test at `path` is left out, or None when it runs."""
    with open(path, "rb") as f:
        data = f.read()
    try:
        secs = phpt.sections(data)
        phpt.expectation(secs)
    except phpt.Malformed as e:
        return f"not run by run-tests as a plain test: {e}"
    other = sorted(set(secs) - SECTIONS)
    if other:
        return f"section {other[0]}"
    if "FILE" not in secs:
        return "no FILE section"
    exts = secs.get("EXTENSIONS", b"").decode("utf-8", "replace").lower().split()
    missing = sorted(set(exts) - BUILT)
    if missing:
        return f"needs the extension {missing[0]}"
    if any(b"Termsig=" in secs.get(k, b"") for k in ("EXPECT", "EXPECTF", "EXPECTREGEX")):
        return "ends its process with a signal"
    code = b"".join(secs.get(k, b"") for k in ("FILE", "SKIPIF", "CLEAN")).decode("utf-8", "replace")
    for why, pattern in RULES:
        if re.search(pattern, code):
            return why
    ini = secs.get("INI", b"").decode("utf-8", "replace")
    for why, pattern in INI_RULES:
        if re.search(pattern, ini):
            return why
    return None


def chosen(tree):
    """(run, left): the names, without .phpt, of the tests to run, and
    (name, reason) of those left out, each sorted by name."""
    run, left = [], []
    for top in DIRS:
        for d, subs, files in os.walk(os.path.join(tree, top)):
            subs.sort()
            for f in sorted(files):
                if not f.endswith(".phpt"):
                    continue
                name = os.path.relpath(os.path.join(d, f), tree)[:-len(".phpt")]
                why = reason(os.path.join(d, f))
                if why:
                    left.append((name, why))
                else:
                    run.append(name)
    return sorted(run), sorted(left)

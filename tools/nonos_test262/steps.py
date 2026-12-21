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
"""The steps tools/nonos-drive types on a development image to run test262
there: the first boot and the Terminal as libc-test walks them
(userland/nonos_musl/test/libc-test.steps, nonos_libc_compare.rounds), then
the runner over the suite on the packages drive at /pkg, waited on until its
Result line reaches the serial console. With qjs, the runner over the suite
of QuickJS-ng it carries instead, which needs no drive."""

from nonos_libc_compare import rounds
from nonos_libc_compare.suites import SUITES

PASSPHRASE = "libctest1"
COMMAND = "test262 -c /pkg/test262.conf -d /pkg/test262/test"
# test262 is some fifty thousand files; four hours bounds a run that hangs.
WAIT_S = 14400
QJS_COMMAND = "test262 qjs"
# The Linux run takes seconds; the rest is room for a slower machine.
QJS_WAIT_S = 900


def steps(qjs=False):
    """Every line of the steps file, setup first."""
    command, wait = (QJS_COMMAND, QJS_WAIT_S) if qjs else (COMMAND, WAIT_S)
    suite = SUITES["libc-test"]
    setup, _ = rounds.split(rounds.lines_of(suite), suite.resume)
    run = [f"type:{PASSPHRASE}", "key:ret", "wait:40", f"type:{command}", "key:ret",
           f"until:Result::{wait}", "shot:result"]
    return setup + run

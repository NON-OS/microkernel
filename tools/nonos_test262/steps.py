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
Result line reaches the serial console."""

from nonos_libc_compare import rounds
from nonos_libc_compare.suites import SUITES

PASSPHRASE = "libctest1"
COMMAND = "test262 -c /pkg/test262.conf -d /pkg/test262/test"
# test262 is some fifty thousand files; four hours bounds a run that hangs.
WAIT_S = 14400


def steps():
    """Every line of the steps file, setup first."""
    suite = SUITES["libc-test"]
    setup, _ = rounds.split(rounds.lines_of(suite), suite.resume)
    run = [f"type:{PASSPHRASE}", "key:ret", "wait:40", f"type:{COMMAND}", "key:ret",
           f"until:Result::{WAIT_S}", "shot:result"]
    return setup + run

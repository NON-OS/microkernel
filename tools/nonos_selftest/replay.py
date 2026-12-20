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

"""--replay DIR: each boot of the plan writes DIR/<name>.log into its serial
log a line at a time instead of booting. The bounds, the stop reasons, the
time line and the checker of the attack suite then run over a recorded boot
as over a live one, so a change to any of them is tried on the host. Nothing
is built or booted and no key is read: the command of each boot is this
module, run by the interpreter of the self-test.

A boot that waits for patterns is a QEMU that runs on until it is
stopped, so its replay stays alive after its last line and the patterns,
the stop reasons or the bound end it; one that ends by itself, as the
attest probe powers off, ends with its last line.

  python3 -m nonos_selftest.replay SRC DST [hold]"""

import os
import sys
import time

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def boot(b, src_dir):
    """The boot `b`, replaying DIR/<name>.log; a missing one is an error of
    the replayer, so the report says that boot never ran."""
    src = os.path.join(os.path.abspath(src_dir), f"{b.name}.log")
    cmd = [sys.executable, "-m", "nonos_selftest.replay", src, b.log, *(["hold"] if b.until else [])]
    # The settle lets a live boot write what follows its patterns; a
    # recording holds every line from the start.
    return b._replace(cmd=cmd, cwd=TOOLS, env={}, build=None, settle=0)


def main(argv):
    src, dst, hold = argv[0], argv[1], argv[2:] == ["hold"]
    with open(src, errors="replace") as f, open(dst, "w") as out:
        out.write(f.read())
    while hold:
        time.sleep(60)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

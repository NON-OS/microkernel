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
"""The files elixir-test carries, as one pack the runner
(userland/nonos_ruby/suite/unpack.h) writes out under its work directory:
every regular file of a stage directory (userland/nonos_elixir/suite/
stage.sh lays it out), in the order of their names.

    python3 -m nonos_elixir.pack OUT --stage STAGE

The pack and the stage are those of erlang-test (tools/nonos_erlang/
pack.py); the stage must hold the boot file, the file list, the runner,
the applications Elixir starts and the helper of the test files."""

import argparse
import sys

from nonos_erlang.pack import staged
from nonos_ruby.carry import Refused
from nonos_ruby.pack import pack

NEEDED = ("bin/start_clean.boot", "files.txt", "inetrc", "suite/elixir_test.beam",
          "suite/erlang_test_sink.beam", "lib/kernel/ebin/kernel.app", "lib/stdlib/ebin/stdlib.app",
          "lib/compiler/ebin/compiler.app", "lib/elixir/ebin/elixir.app", "lib/ex_unit/ebin/ex_unit.app",
          "lib/logger/ebin/logger.app", "lib/elixir/test/elixir/test_helper.exs")


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_elixir.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--stage", required=True, help="the directory suite/stage.sh laid out")
    a = ap.parse_args(argv)
    try:
        files = staged(a.stage, NEEDED)
        data = pack(files)
        with open(a.out, "wb") as f:
            f.write(data)
    except (Refused, OSError) as e:
        print(f"nonos_elixir.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_elixir.pack: {len(files)} files, {len(data)} bytes, to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Cargo's runner while a proof crate builds: each test binary under the
target directory is written down, with the arguments, directory and
environment cargo gave it, to run beside other crates once the build lock
is free. Anything else, such as a doctest rustdoc made in a directory of
its own, runs now, as it would have.

    record.py BINARY [ARGS...]      (NONOS_PROOFS_RECORD names the list)"""

import json
import os
import sys

LIST = "NONOS_PROOFS_RECORD"


def main(argv):
    exe = os.path.realpath(argv[1])
    out = os.environ.get(LIST)
    target = os.environ.get("CARGO_TARGET_DIR")
    if out and target and exe.startswith(os.path.realpath(target) + os.sep):
        env = {k: v for k, v in os.environ.items() if k != LIST}
        with open(out, "a") as f:
            f.write(json.dumps({"argv": argv[1:], "cwd": os.getcwd(), "env": env}) + "\n")
        return 0
    os.execv(argv[1], argv[1:])


if __name__ == "__main__":
    sys.exit(main(sys.argv))

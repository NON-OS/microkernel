# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What this machine can do, by make target.

    tools/nonos-doctor [--json] [TARGET...]

With no TARGET the exit status answers for build. It is 0 when every target
asked for can start, 1 when this machine lacks something for one, 3 when
only another make target has to run first, and 64 on a wrong word. make sets
NIX, NONOS_CONFIG_FILE, KVM_DEV and the two floors of free disk,
NONOS_MIN_FREE_GB and NONOS_GATE_MIN_FREE_GB, as for tools/nonos-need."""

import json
import os
import sys

from nonos_need import GATE_FREE_GB, TARGETS

from . import report, status, text


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return 0
    asked = [a for a in argv if a != "--json"]
    if set(asked) - set(TARGETS):
        print(f"usage: nonos-doctor [--json] [{'|'.join(TARGETS)}]...", file=sys.stderr)
        return 64
    env = os.environ.get
    number = lambda name, default: int(env(name)) if env(name, "").isdigit() else default
    rep = report(os.getcwd(), env("NIX") or "nix", env("NONOS_CONFIG_FILE") or ".nonos-config",
                 env("KVM_DEV") or "/dev/kvm", number("NONOS_MIN_FREE_GB", None),
                 number("NONOS_GATE_MIN_FREE_GB", GATE_FREE_GB))
    code = status(rep, asked or ["build"])
    if "--json" in argv:
        print(json.dumps(rep, indent=1, sort_keys=True))
    else:
        print("\n".join(text(rep, asked)))
        if code == 0 and not asked:
            print("\nThis machine can build NONOS: make")
    return code


if __name__ == "__main__":
    sys.exit(main())

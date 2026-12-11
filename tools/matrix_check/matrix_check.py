# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Hold every driver row of the hardware matrix to the Standard image.

  python3 tools/matrix_check/matrix_check.py [--profile standard]

A row whose state says the driver is not in the image (Not supported, not
in the image, not in Standard) fails when the image carries it, and any
other row fails when the image does not.
"""
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import image  # noqa: E402
import rows  # noqa: E402

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip() or "."


def main(argv):
    profile = argv[1] if argv[:1] == ["--profile"] and len(argv) > 1 else "standard"
    carried = image.carried(ROOT, profile)
    bad = 0
    for page, line, name, says_in, state in rows.claims(ROOT):
        is_in = carried.get(name, False)
        if says_in != is_in:
            where = "carries" if is_in else "does not carry"
            print(f"{page}:{line}: the {profile} image {where} {name}; the row says: {state[:80]}")
            bad += 1
    print(f"matrix_check: FAIL, {bad} rows" if bad else f"matrix_check: every driver row matches the {profile} image")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

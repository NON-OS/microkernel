# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rows of the hardware matrix that name a driver capsule, and the
image state each row claims for it."""
import glob
import os
import re

PAGES = ("docs/hardware/matrix-*.md", "docs/hardware/gpu*.md")
DRIVER = re.compile(r"capsule_driver_\w+")
ABSENT = re.compile(r"^Not supported|not in (?:the image|Standard)\b")


def claims(root):
    """Yield (page, line, driver, claims it is in the image, state text)."""
    for pattern in PAGES:
        for path in sorted(glob.glob(os.path.join(root, pattern))):
            page = os.path.relpath(path, root)
            with open(path, encoding="utf-8") as f:
                for n, line in enumerate(f, 1):
                    cells = [c.strip() for c in line.strip().strip("|").split("|")]
                    if not line.startswith("|") or len(cells) < 4 or set(cells[0]) <= {"-", ":"}:
                        continue
                    names = sorted(set(DRIVER.findall(cells[2])))
                    for name in names:
                        yield page, n, name, not ABSENT.search(cells[3]), cells[3]

# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The blank disk --install-target attaches. The file is kept between boots
so --installed can boot what the installer wrote; a size asked for later
that differs from the file would silently test the old disk, so it stops."""

import os


def attach(target, gb):
    """Make the sparse target of gb GiB, or check that the kept one is
    that size. Returns the reason to stop, or None."""
    want = gb << 30
    if not os.path.exists(target):
        with open(target, "wb") as f:
            f.truncate(want)
        return None
    have = os.path.getsize(target)
    if have != want:
        return f"install target {target} is {have} bytes, not {gb} GiB: remove it first"
    return None

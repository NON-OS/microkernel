# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""python3 -m nonos_seal.usb_size ESP [LEAST]: the MiB a stick needs for the
files under ESP, never less than LEAST. The seal and the make lane both size
their stick by it, so a kernel with every component fits as a small one does."""

import sys

from .media import usb_size_mb

if __name__ == "__main__":
    print(max([usb_size_mb(sys.argv[1]), *map(int, sys.argv[2:])]))

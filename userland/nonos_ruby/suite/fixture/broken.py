# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A broken copy of a ruby-test pack for check.sh: `truncated` cuts the
last file short, `magic` changes the magic, `escape` adds a file named
../escaped before the end.

    python3 broken.py truncated|magic|escape IN OUT"""

import struct
import sys

how, src, out = sys.argv[1:4]
blob = open(src, "rb").read()
if how == "truncated":
    blob = blob[:-9]
elif how == "magic":
    blob = b"NRTPACK0" + blob[8:]
elif how == "escape":
    name = b"../escaped"
    blob = blob[:-4] + struct.pack("<I", len(name)) + name + struct.pack("<I", 1) + b"x" + blob[-4:]
else:
    sys.exit(f"broken.py: no way {how}")
open(out, "wb").write(blob)

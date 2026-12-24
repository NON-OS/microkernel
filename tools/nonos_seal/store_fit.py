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
"""The bounds of the store, judged early in the seal."""

import os
import sys

from . import media


def store_fits(store, capsules_out, linux_out, catalogue, enabled, out, extra=()):
    """The bounds of the store (tools/nonos_preflight checks.store, nonos-store-pack
    own), judged once the capsules and the Linux programs are built and before
    the enrollment and the kernel: a store over its bound stops the seal here
    with its largest entry named, not at the pack. A file the seal writes later
    (a capsule certificate, manifest or trailer) counts as nothing yet."""
    from nonos_preflight import checks as preflight

    words = media.store_entries(store, capsules_out, linux_out, catalogue, enabled, out) + list(extra)
    pairs = [w.split("=", 1) for w in words if w != "--entry"]
    rows = [{"path": p, "file": f} for p, f in pairs]
    size = lambda f: os.path.getsize(f) if os.path.isfile(f) else 0
    failures = preflight.store("the store", ["all"], {"all": rows}, size)
    if failures:
        sys.exit("  " + "\n  ".join(failures))
    print("  " + preflight.room(preflight.loaded(rows, size)[0]), flush=True)

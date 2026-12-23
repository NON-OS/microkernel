# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One module a page. Each has draw(canvas, app) for rows 3 to height - 4,
key(app, key), which says whether the key was one of its own, and hints(app),
the keys worth naming on the last line."""

from . import components, machine, profile, review, run, security, start

MODULES = (start, profile, components, machine, security, review, run)

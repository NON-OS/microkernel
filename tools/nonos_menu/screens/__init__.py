# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The whole screen, by what is in front."""

from . import listing, stages
from .frame import too_small


def screen(cv, app):
    if too_small(cv):
        return
    if app.help:
        stages.help_(cv, app)
    else:
        {"start": stages.first, "problem": stages.trouble, "building": stages.building, "log": stages.log}.get(app.stage, listing.draw)(cv, app)

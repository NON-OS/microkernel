# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What makes an image a person's own. An image carries no first value for the
keyboard, the time zone or the look: the first setup asks for them, so the
page says so and offers no switch the build would not read."""

from . import Page, Row
from .parts import part

ASKED = (("keyboard", "Keyboard and time zone"), ("you", "Name and lock screen"), ("look", "Wallpaper, text and colours"))


def rows(app):
    name = app.choice.name
    out = [Row("name", "Name of this system", name or app.title, "Shown here and in the saved file", "plain", ("type", "name"))]
    asks = "setup-wizard" in app.choice.on
    if "setup-wizard" in app.cat.metas:
        out.append(part(app, "setup-wizard"))
    for key, what in ASKED:
        out.append(Row(key, what, "At first start" if asks else "In Settings",
                       "The first setup asks for it" if asks else "The person changes it after the start", "off", (),
                       "An image cannot carry a first value for this yet."))
    if "wallpaper_catalog" in app.cat.metas:
        out.append(part(app, "wallpaper_catalog"))
    return Page("Personal", out)

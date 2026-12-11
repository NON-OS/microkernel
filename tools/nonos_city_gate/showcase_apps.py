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
"""What the showcase can shoot, by name (--apps), and the text size it can
set first (--text-size). Each app opens as a user opens it: a name typed
in a Terminal brought up with Ctrl+`, or the chord of the desktop (Super+L
locks the screen, Super+Space brings up the Launchpad). The text size is
set in Settings by the keys a user presses, Tab to Appearance, down to
Text size and Right to the size, and is taken only when Settings says on
the serial line that it stored it."""

# name: (screen, steps), a step as showcase.step takes it.
APPS = {
    "processes": ("processes", [("open", "processes")]),
    "files": ("files", [("open", "files")]),
    "audio": ("audio", [("open", "music")]),
    "video": ("video", [("open", "video")]),
    "calculator": ("calculator", [("open", "calculator")]),
    "editor": ("editor", [("open", "editor")]),
    "store": ("store", [("open", "marketplace")]),
    "about": ("about", [("open", "about")]),
    "browser": ("browser", [("open", "browser")]),
    "terminal": ("terminal", [("key", "ctrl+grave_accent")]),
    "wallet": ("wallet", [("open", "wallet")]),
    "settings": ("settings", [("open", "settings")]),
    "launchpad": ("launchpad", [("key", "meta_l+spc")]),
    "city": ("city", [("open", "city"), ("city",)]),
    "lock": ("lock", [("key", "meta_l+l")]),
}

# The text sizes --text-size sets: (name, Settings' step); "default" sets none.
SIZES = {"default": None, "largest": 7}
# The place of Text size in Settings: Appearance is the sixth section, Text size
# its fourth row.
TO_APPEARANCE, TO_TEXT_SIZE = 5, 3


def screens(names):
    """The screens for `names` in the order given, the lock last since no
    other app shows over it; the desktop first, always."""
    unknown = [n for n in names if n not in APPS]
    if unknown:
        raise ValueError(f"--apps knows {', '.join(APPS)}; not {', '.join(unknown)}")
    order = [n for n in names if n != "lock"] + [n for n in names if n == "lock"]
    return [("desktop", [])] + [APPS[n] for n in order]


def stored(log, step):
    """Whether Settings said it stored text size `step`."""
    return f"[SETTINGS] text size step {step} of " in log


def text_size_steps(step):
    """The keys that set text size `step` in a Settings just opened, the
    size it opens at the default next to step 1."""
    keys = [("open", "settings")] + [("key", "tab")] * TO_APPEARANCE + [("key", "home")]
    keys += [("key", "down")] * TO_TEXT_SIZE + [("key", "right")] * (step - 1)
    return keys + [("stored", step), ("key", "esc")]

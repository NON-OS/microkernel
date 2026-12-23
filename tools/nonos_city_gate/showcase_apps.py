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
in the Terminal the desktop brings forward with Ctrl+Alt+T, or the chord of the desktop (Super+L
locks the screen, Super+Space brings up the Launchpad). The text size is
set in Settings by the keys a user presses, Tab to Appearance, down to
Text size and Right to the size, and is taken only when Settings says on
the serial line that it stored it."""

from .run import TERMINAL_CHORD

# name: (screen, steps), a step as showcase.step takes it.
APPS = {
    "processes": ("processes", [("open", "processes")]),
    "files": ("files", [("open", "files")]),
    "audio": ("audio", [("open", "music")]),
    "video": ("video", [("open", "video")]),
    "calculator": ("calculator", [("open", "calculator")]),
    "editor": ("editor", [("open", "editor")]),
    "store": ("store", [("open", "marketplace")]),
    "about": ("about", [("open", "proofs")]),
    "browser": ("browser", [("open", "browser")]),
    "terminal": ("terminal", [("key", TERMINAL_CHORD)]),
    "wallet": ("wallet", [("open", "wallet")]),
    "settings": ("settings", [("open", "settings")]),
    "launchpad": ("launchpad", [("key", "meta_l+spc")]),
    "city": ("city", [("open", "city"), ("city",)]),
    "lock": ("lock", [("key", "meta_l+l")]),
}

# screen: (window title, service), as app_skeleton says the app first
# frame and the kernel its [EXIT] (capsule_desktop_shell state/apps/table.rs).
# The serial log is read as Latin-1, so a title is matched as its UTF-8
# bytes read that way.
TITLES = {
    "about": ("NØNOS Proofs", "app.about"), "store": ("NØNOS Marketplace", "app.store"),
    "city": ("City", "app.city"), "files": ("File Manager", "app.file_manager"),
    "processes": ("NØNOS Processes", "app.process_manager"),
    "settings": ("NØNOS Settings", "app.settings"), "terminal": ("Terminal", "app.terminal"),
    "editor": ("Text Editor", "app.text_editor"), "wallet": ("NONOS Wallet", "app.nonos_wallet"),
    "browser": ("NONOS Browser", "app.browser"), "calculator": ("Calculator", "app.calculator"),
    "audio": ("Resonare", "app.audio_player"), "video": ("Video", "app.video_player"),
}
WINDOWS = {k: (t.encode().decode("latin1"), svc) for k, (t, svc) in TITLES.items()}
# Seconds an app has to say its first frame once opened.
SHOWN_WAIT = 120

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


def waited(screen, steps):
    """`steps`, then for an app a wait for its first frame line."""
    return steps + [("shown",) + WINDOWS[screen]] if screen in WINDOWS else steps


def stored(log, step):
    """Whether Settings said it stored text size `step`."""
    return f"[SETTINGS] text size step {step} of " in log


def text_size_steps(step):
    """The keys that set text size `step` in a Settings just opened, the
    size it opens at the default next to step 1."""
    keys = [("open", "settings")] + [("key", "tab")] * TO_APPEARANCE + [("key", "home")]
    keys += [("key", "down")] * TO_TEXT_SIZE + [("key", "right")] * (step - 1)
    return keys + [("stored", step), ("key", "esc")]

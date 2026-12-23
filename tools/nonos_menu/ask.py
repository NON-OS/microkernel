# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the menu asks on the line of the keys: a line of text, or one of a few
answers. Enter takes it, Escape leaves everything as it was."""


class Prompt:
    def __init__(self, label, then, text="", hint=""):
        self.label, self.then, self.text, self.hint = label, then, text, hint

    def key(self, app, key):
        if key == "enter":
            app.asking = None
            app.say("")
            self.then(app, self.text.strip())
        elif key in ("esc", "ctrl-c"):
            app.asking = None
            app.say("")
        elif key in ("backspace", "delete"):
            self.text = self.text[:-1]
        elif key == "ctrl-u":
            self.text = ""
        elif isinstance(key, str) and len(key) == 1:
            self.text += key

    def draw(self, cv, x, y, end):
        x = cv.put(x, y, self.label, "dim") + 1
        room = end - x - 1
        text = self.text if len(self.text) <= room else "…" + self.text[1 - room:]
        at = cv.put(x, y, text, "paper", True)
        cv.put(at, y, "█", "on")
        if self.hint and at + 3 + len(self.hint) <= end:
            cv.right(end, y, self.hint, "mute")


class Question:
    """`answers` are (key, label, what to do)."""

    def __init__(self, text, answers):
        self.text, self.answers = text, answers

    def key(self, app, key):
        for name, _, then in self.answers:
            if isinstance(key, str) and key.lower() == name.lower():
                app.asking = None
                app.say("")
                then(app)
                return
        if key in ("esc", "ctrl-c"):
            app.asking = None
            app.say("")

    def draw(self, cv, x, y, end):
        x = cv.put(x, y, self.text, "paper", True) + 3
        for key, label in [(k.capitalize(), w) for k, w, _ in self.answers] + [("Esc", "Stay")]:
            if x + len(key) + 1 + len(label) > end:
                break
            x = cv.put(x, y, key, "on", True)
            x = cv.put(x + 1, y, label, "dim") + 3

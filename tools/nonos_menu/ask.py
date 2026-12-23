# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the menu asks on its message line: a line of text, or one key out of a
few. Enter and the named keys answer, Escape leaves it as it was."""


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
        elif len(key) == 1:
            self.text += key

    def parts(self):
        return [(self.label + " ", "title"), (self.text, "accent"), (" ", "text+"), ("  " + self.hint, "dim")]

    def hints(self):
        return [("enter", "take it"), ("esc", "leave it"), ("ctrl-u", "empty the line")]


class Question:
    """`answers` are (key, label, what to do)."""

    def __init__(self, text, answers):
        self.text, self.answers = text, answers

    def key(self, app, key):
        for name, _, then in self.answers:
            if key == name:
                app.asking = None
                app.say("")
                then(app)
                return
        if key in ("esc", "ctrl-c"):
            app.asking = None
            app.say("")

    def parts(self):
        return [(self.text, "title")]

    def hints(self):
        return [(key, label) for key, label, _ in self.answers] + [("esc", "stay here")]

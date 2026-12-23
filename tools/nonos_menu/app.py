# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The state of the menu: the choice, the saved one, the page in front and
what waits for an answer. The pages draw it and change it; nothing here knows
a terminal, so a test drives it key by key."""

import os

from nonos_config import file, store
from nonos_config.choice import notes, of_seed
from nonos_config.diff import changes
from nonos_config.jobs import broken, mended

from .machine import Machine

PAGES = ("Start", "Profile", "Components", "Machine", "Security", "Review", "Run")


class App:
    def __init__(self, cat, root, version="", path=None, refused=None, machine=None, names=None):
        """`refused` maps (choice, catalogue) to the refusals of the kernel, or
        None while they are read; `machine` gives the Machine of the moment."""
        self.cat, self.root, self.version = cat, root, version
        self.path = path or store.saved(root)
        self._refused, self._machine = refused or (lambda *_: []), machine or Machine
        self._names = names or (lambda: store.names(root))
        self.page, self.at, self.top = 0, {}, {}        # the page; per list its row and its first row
        self.history, self.future, self.message, self.bad = [], [], "", False
        self.asking = None              # a Prompt or a Question while one is open
        self.help = self.quit = False
        self.action = None              # (words of a command, its target) for the loop to run
        self.results = {}               # {target: exit status} of this session
        self.query, self.only, self.opened = "", "all", frozenset()
        self.verdict = {}
        self.problems, self.saved = [], None
        self.choice = of_seed(cat, "full")
        self.reload()

    @property
    def machine(self):
        return self._machine()

    @property
    def names(self):
        return self._names()

    @property
    def file(self):
        return store.shown(self.root, self.path)

    def reload(self):
        """The saved choice as the file has it; what is wrong with the file is
        kept for the pages to say, and the menu still opens."""
        self.saved, self.problems = None, []
        if not os.path.exists(self.path):
            return
        try:
            choice, bad, stale = file.load(self.path, self.cat)
        except file.ConfigError as e:
            self.problems = list(e.lines)
            return
        self.problems = bad + stale
        self.choice = choice
        if not self.problems:
            self.saved = choice

    # what differs

    def changes(self):
        """What saving would change; with no saved choice, nothing to compare."""
        return changes(self.saved, self.choice) if self.saved else []

    @property
    def unsaved(self):
        return self.saved != self.choice

    def refusals(self):
        """The refusals of the kernel, or None while its rules are read."""
        if self.choice not in self.verdict:
            got = self._refused(self.choice, self.cat)
            if got is None:
                return None
            self.verdict = {self.choice: got}
        return self.verdict[self.choice]

    def notes(self):
        said = {b.text for b in self.broken()}
        return [n for n in notes(self.choice, self.cat) if n not in said]

    def broken(self):
        """What of the choice does not work, or works less."""
        return broken(self.choice, self.cat)

    # what changes it

    def say(self, text, bad=False):
        self.message, self.bad = text, bad

    def change(self, choice, said=""):
        """Take a new choice; the one before it can be had back."""
        if choice != self.choice:
            self.history.append(self.choice)
            self.future = []
            self.choice = choice
        self.say(said)

    def undo(self):
        if self.history:
            self.future.append(self.choice)
            self.choice = self.history.pop()
            self.say("undone; U brings it back")
        else:
            self.say("nothing to undo")

    def redo(self):
        if self.future:
            self.history.append(self.choice)
            self.choice = self.future.pop()
            self.say("done as before")
        else:
            self.say("nothing to bring back")

    def mend(self):
        """Turn on all that puts right what does not work."""
        good = mended(self.choice, self.cat)
        n = len(changes(self.choice, good))
        self.change(good, f"{n} change{'s' * (n != 1)} made; u brings the choice before it back" if n else "nothing to put right")

    def turn(self, slug):
        """Turn a component on with what it needs, or off."""
        c, cat = self.choice, self.cat
        if slug in cat.mandatory:
            self.say(f"{slug} is required: a system without it has no trust root, storage or policy")
        elif slug in c.on:
            others = cat.needed_by(slug, c.on)
            self.change(c.but(on=c.on - {slug}),
                        f"{slug} is off. Off with it, u brings it back: {', '.join(others)} needs it" if others else "")
        else:
            also = cat.wanted(slug, c.on)
            self.change(c.but(on=c.on | {slug, *also}), f"{slug} is on, and what it needs: {', '.join(also)}" if also else "")

    def save(self, path=None):
        """Write the choice; whether that worked."""
        try:
            wrote = file.write(path or self.path, file.render(self.choice, self.cat))
        except file.ConfigError as e:
            self.say(str(e), bad=True)
            return False
        shown = store.shown(self.root, path or self.path)
        self.say(f"saved to {shown}" if wrote else f"{shown} holds this choice already")
        if not path:
            self.saved, self.problems = self.choice, []
        return True

    def look(self):
        """Read the machine again; the loop sets how."""

    def open(self, page):
        self.page = PAGES.index(page) if isinstance(page, str) else page % len(PAGES)
        self.say("")

    # lists

    def move(self, name, key, count, room=10):
        """Move the row of list `name` by a key; whether the key was one of these."""
        steps = {"up": -1, "k": -1, "down": 1, "j": 1, "pgup": -room, "pgdn": room, "home": -count, "end": count}
        if key not in steps or not count:
            return False
        self.at[name] = max(0, min(count - 1, self.row(name, count) + steps[key]))
        self.say("")
        return True

    def row(self, name, count):
        return max(0, min(self.at.get(name, 0), count - 1))

    def window(self, name, row, count, room):
        """The first row to draw so that `row` is on the screen, two from its edge."""
        edge = 2 if room > 6 else 0
        top = max(min(self.top.get(name, 0), row - edge), row + edge - room + 1)
        self.top[name] = top = max(0, min(top, count - room))
        return top

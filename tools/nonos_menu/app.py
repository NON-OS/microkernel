# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The state of the menu: the choice, the saved one, the page in front and
what waits for an answer. facts/ says what each page holds and screens/ draws
it; nothing here knows a terminal, so a test drives it key by key."""

import os

from nonos_config import file, store
from nonos_config.choice import of_seed
from nonos_config.diff import changes
from nonos_config.goals import GOALS, choice_of

from . import record
from .facts import Page, index, parts, start
from .machine import Machine


class App:
    def __init__(self, cat, root, version="", path=None, refused=None, machine=None, names=None):
        """`refused` maps (choice, catalogue) to the refusals of the kernel, or
        None while they are read; `machine` gives the Machine of the moment."""
        self.cat, self.root, self.version = cat, root, version
        self.path = path or store.saved(root)
        self._refused, self._machine = refused or (lambda *_: []), machine or Machine
        self._names = names or (lambda: store.names(root))
        self.stage = "start"            # start, page, problem, building or log
        self.rail, self.under = 0, []   # the page of the rail, and those opened from it
        self.at, self.top = {}, {}      # per page its row and its first row
        self.history, self.future, self.message, self.bad = [], [], "", False
        self.asking = None              # a Prompt or a Question while one is open
        self.help = self.quit = False
        self.query = None               # what is looked for, while the search is open
        self.search = (None, [])
        self.shown = None               # a Page made on the spot, such as a comparison
        self.trouble = "build"          # what the problem page is about: build or start
        self.action = None              # [words] of the commands for the loop to run, and their target
        self.build = None               # the Steps of a running or ended build
        self.builder, self.log = None, ""
        self.of = None                  # the choice the build that runs was started with
        self.size, self.reading = (120, 34), 0      # of the terminal; how far a page of text scrolls
        self.results, self.verdict, self.goals = {}, {}, {}
        self.problems, self.saved = [], None
        self.title = "Desktop"
        self.choice = self.goal(GOALS[0]) or of_seed(cat, "full")
        self.reload()
        if self.saved or self.problems:
            self.at["start"] = len(start.answers(self)) - 2

    @property
    def machine(self):
        return self._machine()

    @property
    def names(self):
        return self._names()

    @property
    def file(self):
        return store.shown(self.root, self.path)

    def goal(self, goal):
        if goal.name not in self.goals:
            self.goals[goal.name] = choice_of(goal, self.cat)
        return self.goals[goal.name]

    def reload(self):
        """The saved choice as the file has it; what is wrong with the file is
        kept for the pages to say, and the menu still opens."""
        self.saved, self.problems = None, []
        self.seen = self.there()
        if not os.path.exists(self.path):
            return
        try:
            choice, bad, stale = file.load(self.path, self.cat)
        except file.ConfigError as e:
            self.problems = list(e.lines)
            return
        self.problems, self.choice = bad + stale, choice
        self.title = choice.name or "Yours"
        if not self.problems:
            self.saved = choice

    def there(self):
        """The text of the saved file now, or None."""
        try:
            return file.read_text(self.path)
        except (OSError, ValueError, file.ConfigError):
            return None

    # what differs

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

    def same_image(self):
        """Whether the image of this checkout was built from this choice."""
        mine = record.key(self.choice, self.cat)
        if self.machine.built and self.saved and self.machine.built == record.digest(self.path):
            return record.key(self.saved, self.cat) == mine
        return record.built(self.root) == mine

    def proof(self):
        return record.proof(self.root)

    def tested(self):
        return record.says(self.root, record.key(self.choice, self.cat))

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
            self.say("Undone. R does it again.")
        else:
            self.say("Nothing to undo.")

    def redo(self):
        if self.future:
            self.history.append(self.choice)
            self.choice = self.future.pop()
            self.say("Done again.")
        else:
            self.say("Nothing to do again.")

    def turn(self, slug):
        """Turn a component on with what it needs, or off."""
        c, cat = self.choice, self.cat
        name = parts.label(self, slug)
        if slug in cat.mandatory:
            self.say(f"{name} is part of every system.")
        elif slug in c.on:
            others = cat.needed_by(slug, c.on)
            self.change(c.but(on=c.on - {slug}), f"{parts.names(self, others, 2)} need{'s' * (len(others) == 1)} it. U brings it back." if others else "")
        else:
            also = cat.wanted(slug, c.on)
            self.change(c.but(on=c.on | {slug, *also}), f"On with it: {parts.names(self, also, 2)}." if also else "")

    def save(self, path=None):
        """Write the choice; whether that worked. What another menu or an
        editor wrote since this one read the file is replaced only when asked twice."""
        now = None if path else self.there()
        if now is not None and now not in (self.seen, file.render(self.choice, self.cat)):
            self.seen = now
            self.say(f"Something else changed {self.file}. Save once more to replace it.", bad=True)
            return False
        try:
            wrote = file.write(path or self.path, file.render(self.choice, self.cat))
        except file.ConfigError as e:
            self.say(str(e), bad=True)
            return False
        shown = store.shown(self.root, path or self.path)
        self.say(f"Saved in {shown}." if wrote else f"{shown} has this already.")
        if not path:
            self.saved, self.problems, self.seen = self.choice, [], self.there()
        return True

    def look(self):
        """Read the machine again; the loop sets how."""

    # pages

    @property
    def name(self):
        """The name of the page in front."""
        return self.under[-1] if self.under else index.RAIL[self.rail][0]

    @property
    def listing(self):
        """The name the marked row of the page in front is kept under."""
        return "find" if self.query is not None else self.name

    def found(self):
        """[(path, Row)] of the search."""
        if self.search[0] != (self.query, self.choice):
            self.search = (self.query, self.choice), index.find(self, self.query)
        return self.search[1]

    def marked(self):
        """The marked row of the page in front, or None."""
        rows = self.page().rows if self.stage == "page" else []
        return rows[self.row(self.listing, len(rows))] if rows else None

    def stop_build(self):
        if self.builder:
            self.builder.stop()

    def page(self):
        if self.query is not None:
            found = self.found()
            some = [r for _, r in found]
            return Page("Find", some, f"{len(some)} found" if self.query.strip() else "",
                              empty="Nothing is called that." if self.query.strip() else "Type a name, such as Tor or a disk.")
        return self.shown if self.shown and self.name == "shown" else index.page(self, self.name)

    def open(self, name):
        """Open a page from the one in front, or one of the rail."""
        rail = [n for n, _ in index.RAIL]
        self.stage, self.query = "page", None
        if name in rail:
            self.rail, self.under = rail.index(name), []
        else:
            self.under = self.under + [name]
        self.say("")

    def show(self, page):
        self.shown = page
        self.at["shown"] = self.top["shown"] = 0
        self.under = [n for n in self.under if n != "shown"]
        self.open("shown")

    def back(self):
        """One page back; from a page of the rail, to the first question."""
        if self.under:
            self.under = self.under[:-1]
        else:
            self.stage = "start"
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
        """The first row to draw so that `row` is on the screen, one from its edge."""
        edge = 1 if room > 3 else 0
        top = max(min(self.top.get(name, 0), row - edge), row + edge - room + 1)
        self.top[name] = top = max(0, min(top, count - room))
        return top

    def differs(self, other):
        return changes(other, self.choice)

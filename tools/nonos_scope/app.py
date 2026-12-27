# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The state of the instrument and what each key does to it. Nothing here
knows a terminal: a test presses keys and reads the state, or draws it."""

from nonos_config.goals import GOALS

MOVES = {"up": -1, "k": -1, "down": 1, "j": 1}


class Scope:
    def __init__(self, tree):
        self.tree = tree
        self.screen = "caps"
        self.row = self.top = 0             # the program under the cursor, the first one shown
        self.col = self.left = 0            # the chosen right, the first right shown
        self.sort = False                   # rows by the chosen column
        self.prompt = None                  # what is typed after ':' or '/', with its first character
        self.found = ""                     # the last thing looked for
        self.message, self.bad = "", False
        self.diff = None                    # the goal the choice is set beside
        self.quit = False
        self.opened = None                  # a screen asked for that this one does not draw
        self.size = (150, 46)
        self.name, self.choice, self.path = tree.choice()
        self.saved = self.choice
        self.written = False                # whether :w wrote the choice
        self.listing = None                 # the listing open, or last open
        self.listings = {}                  # slug: Listing, read once each
        self.graph = None                   # the graph open, or last open

    # what is shown

    @property
    def columns(self):
        return self.tree.held()

    def rows(self):
        """The programs in the order shown."""
        progs = list(self.tree.programs)
        if self.sort and self.columns:
            bit = self.columns[self.col][1]
            order = {"x": 0, "o": 1, "": 2}
            progs.sort(key=lambda p: (order[p.holds(bit)], p.name))
        return progs

    def current(self):
        rows = self.rows()
        return rows[min(self.row, len(rows) - 1)] if rows else None

    def mark(self, p):
        """In the choice: '●'; set beside a goal: '+' only here, '-' only there."""
        here = p.slug in self.choice.on
        if self.diff:
            there = p.slug in (self.tree.goal(self.diff).on)
            return "+" if here and not there else "-" if there and not here else "●" if here else " "
        return "●" if here else " "

    @property
    def unsaved(self):
        return self.choice != self.saved

    def say(self, text, bad=False):
        self.message, self.bad = text, bad

    # keys

    def press(self, key):
        if self.prompt is not None:
            self.typing(key)
            return
        self.say("")
        if self.screen == "graph":
            if key == ":":
                self.prompt = key
            else:
                self.graph.press(key, self)
            return
        if self.screen == "listing":
            if key == ":":
                self.prompt = key
            elif key == "g" and self.listing.code is not None:
                self.prompt = "g "
            elif key == " " and self.listing.code is not None:
                self.open_graph()
            else:
                self.listing.press(key, self)
            return
        rows, cols = self.rows(), self.columns
        if key == "enter" and rows:
            self.open(self.current())
        elif key in MOVES:
            self.row = max(0, min(len(rows) - 1, self.row + MOVES[key]))
        elif key in ("left", "h", "right", "l"):
            self.col = max(0, min(len(cols) - 1, self.col + (1 if key in ("right", "l") else -1)))
        elif key in ("pgdn", "pgup"):
            self.row = max(0, min(len(rows) - 1, self.row + (20 if key == "pgdn" else -20)))
        elif key in ("home", "g"):
            self.row = 0
        elif key in ("end", "G"):
            self.row = len(rows) - 1
        elif key in ("/", ":"):
            self.prompt = key
        elif key == "n" and self.found:
            self.find(self.found, self.row + 1)
        elif key == " ":
            self.toggle()
        elif key == "c":
            slug = self.current().slug if rows else None
            self.sort = not self.sort
            self.row = next((i for i, p in enumerate(self.rows()) if p.slug == slug), 0)
        elif key == "d":
            names = [None] + [g.name for g in GOALS if self.tree.goal(g.name)]
            self.diff = names[(names.index(self.diff) + 1) % len(names)]
        elif key == "esc":
            self.diff, self.sort = None, False

    def typing(self, key):
        kind, text = self.prompt[0], self.prompt[1:]
        if key == "esc":
            self.prompt = None
        elif key == "backspace":
            self.prompt = self.prompt[:-1] if text else None
        elif key == "enter":
            self.prompt = None
            if kind == "/":
                self.found = text
                self.find(text, 0)
            elif kind == "g":
                self.listing.jump(text, self)
            else:
                self.command(text.strip())
        elif len(key) == 1:
            self.prompt += key

    def open(self, program):
        """The listing of a program, read the first time it is opened."""
        from .listing import Listing
        if program.slug not in self.listings:
            self.listings[program.slug] = Listing(self.tree, program)
        self.listing = self.listings[program.slug]
        self.screen = "listing"

    def open_graph(self):
        """The graph of the function under the listing's cursor."""
        from .graph import Graph
        f = self.listing.func()
        if f is None:
            return
        self.graph = Graph(self.listing, f)
        self.screen = "graph"

    def find(self, text, start):
        """Move to the first program from `start` whose name, handle or slug holds `text`."""
        rows = self.rows()
        want = text.lower()
        for k in range(len(rows)):
            i = (start + k) % len(rows)
            p = rows[i]
            if want in p.name.lower() or want in p.handle.lower() or want in p.slug.lower():
                self.row = i
                return
        self.say(f"no {text}", True)

    def toggle(self):
        """Space: the program into the choice with what it needs, or out of it."""
        p = self.current()
        cat, on = self.tree.cat, self.choice.on
        if p is None:
            return
        if p.slug in cat.mandatory:
            self.say(f"{p.name} always", True)
        elif p.slug in on:
            self.choice = self.choice.but(on=on - {p.slug})
            others = cat.needed_by(p.slug, on)
            self.say(f"-{p.name}" + (f"  needed by {' '.join(sorted(others))}" if others else ""), bool(others))
        else:
            also = cat.wanted(p.slug, on)
            self.choice = self.choice.but(on=on | {p.slug, *also})
            self.say(f"+{p.name}" + (f"  +{' +'.join(sorted(also))}" if also else ""))

    def command(self, text):
        word, _, rest = text.partition(" ")
        if word in ("q", "q!"):
            if self.unsaved and word == "q":
                self.say("unsaved  :w  :q!", True)
            else:
                self.quit = True
        elif word in ("w", "wq"):
            shown = self.tree.save(self.choice, self.path)
            self.saved, self.written = self.choice, True
            self.say(f"written {shown}")
            self.quit = word == "wq"
        elif word == "goal":
            c = self.tree.goal(rest)
            if c is None:
                self.say(f"no goal {rest}", True)
            else:
                self.name, self.choice = rest, c
        elif word in ("menu", "make"):
            from .pages import TARGETS
            if word == "make" and rest not in TARGETS:
                self.say(f"make {' '.join(TARGETS)}", True)
            elif self.unsaved:
                self.say("unsaved  :w  :q!", True)
            else:
                self.opened = ("menu", rest if word == "make" else "")
        elif word:
            self.say(f"no :{word}", True)

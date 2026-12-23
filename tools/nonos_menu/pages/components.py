# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every component of the tree in one list, by group and bus: on or off, what
it is, what it needs and what needs it, with search as you type."""

import re

from nonos_config.capsules import BUSES, OTHER_BUS, bus_of
from nonos_config.catalogue import GROUPS

from ..ask import Prompt
from ..draw import MARGIN, heading, pairs, paragraph, scroll_mark

FILTERS = ("all", "on", "off", "changed")
SAID = {"all": "", "on": "those on", "off": "those off", "changed": "those changed"}


def sections(cat):
    """[(title, [slug])]: the groups, the drivers by the bus they sit on."""
    out = []
    for group, title in GROUPS:
        if group != "driver":
            out.append((title, cat.group(group)))
            continue
        by = {}
        for slug in cat.group(group):
            by.setdefault(bus_of(slug), []).append(slug)
        order = [name for name, *_ in BUSES] + [OTHER_BUS]
        out += [("Drivers: " + bus, by[bus]) for bus in sorted(by, key=lambda b: order.index(b) if b in order else 99)]
    return [(title, slugs) for title, slugs in out if slugs]


def base(app):
    """The components the marks of change compare with: the saved ones."""
    return app.saved.on if app.saved else app.choice.on


def found(app):
    """The sections with only what the search and the filter let through."""
    words = app.query.lower().split()
    on, was = app.choice.on, base(app)

    def takes(slug):
        m = app.cat.metas[slug]
        if app.only == "on" and slug not in on or app.only == "off" and slug in on:
            return False
        if app.only == "changed" and (slug in on) == (slug in was):
            return False
        text = f"{slug} {m.handle} {m.feature} {m.about}".lower() if words else ""
        return all(w in text for w in words)
    out = [(title, [s for s in slugs if takes(s)]) for title, slugs in sections(app.cat)]
    return [(title, slugs) for title, slugs in out if slugs]


def rows(app):
    """[(title, None) or (title, slug)]: headings and components as listed."""
    out = []
    for title, slugs in found(app):
        out.append((title, None))
        out += [(title, s) for s in slugs]
    return out


def cursor(app, items):
    """The row the keys act on: never a heading."""
    at = app.row("components", len(items))
    if items and items[at][1] is None:
        at += 1
    app.at["components"] = at
    return at


def mark(app, slug):
    if slug in app.cat.mandatory:
        return "◆", "dim"
    return ("●", "accent") if slug in app.choice.on else ("○", "dim")


def draw(cv, app):
    items, wide = rows(app), cv.w >= 110
    said = f"{len(app.choice.on)} of {len(app.cat.metas)} on"
    y = heading(cv, 3, MARGIN, "Components", said)
    x = MARGIN + 13 + len(said) + 3
    if app.query or app.only != "all":
        shown = " ".join(w for w in (f"“{app.query}”" if app.query else "", SAID[app.only]) if w)
        n = sum(len(s) for _, s in found(app))
        cv.line(3, x, [("showing ", "dim"), (shown, "accent"), (f"  {n} found, esc shows all", "dim")], cv.w - x - MARGIN)
    elif wide:
        legend = "● on   ○ off   ◆ required, always on   + − changed"
        cv.put(3, cv.w - MARGIN - len(legend), legend, "dim")
    index_w = 34 if cv.w >= 140 else 30 if wide else 0
    detail_w = (cv.w - 2 * MARGIN - index_w) * 2 // 5 if wide else cv.w - 2 * MARGIN
    list_x = MARGIN + index_w
    list_w = cv.w - 2 * MARGIN - index_w - detail_w - 3 if wide else cv.w - 2 * MARGIN
    room = cv.h - 3 - y if wide else cv.h - 10 - y
    if not items:
        paragraph(cv, y, list_x, "Nothing matches. Escape shows every component again.", cv.w - list_x - MARGIN, "text")
        return
    at = cursor(app, items)
    listing(cv, app, items, at, list_x, y, list_w, room)
    if wide:
        index(cv, app, items[at][0], y, index_w - 3, cv.h - 4 - y)
        detail(cv, app, items[at][1], list_x + list_w + 3, y, detail_w, cv.h - 4, True)
    else:
        detail(cv, app, items[at][1], MARGIN, cv.h - 9, detail_w, cv.h - 2, False)


def brief(meta):
    """What a component is without its own name in front, for one row."""
    text = re.sub(r"^\S+ is (the userland |the |an? )?|^\S+[._]\S+ (?=[a-z]+s )", "", meta.about, count=1)
    return text if re.match(r"\S*[._]\S", text) else text[:1].upper() + text[1:]


def listing(cv, app, items, at, x, y, width, room):
    top = app.window("components", at, len(items), room)
    if top == 1:
        top = app.top["components"] = 0        # the first heading is worth its row
    names = min(max(len(s) for s in app.cat.metas) + 2, 26)
    was = base(app)
    for i, (title, slug) in enumerate(items[top:top + room]):
        row = y + i
        if slug is None:
            cv.put(row, x, title, "accent", width)
            continue
        on = slug in app.choice.on
        if on != (slug in was):
            cv.put(row, x, "+" if on else "−", "key")
        glyph, role = mark(app, slug)
        cv.put(row, x + 2, glyph, role)
        end = cv.put(row, x + 4, slug, "text" if on else "dim", width - 4)
        if width > names + 24:
            cv.put(row, max(x + 4 + names, end + 1), brief(app.cat.metas[slug]), "dim", width - names - 5)
        if top + i == at:
            cv.select(row, x, width)
    scroll_mark(cv, y - 1, x + width, top, room, len(items))


def index(cv, app, here, y, width, room):
    """The groups with how many of each are on, the one in front marked."""
    for i, (title, slugs) in enumerate(sections(app.cat)[:room]):
        on = sum(1 for s in slugs if s in app.choice.on)
        count = f"{on}/{len(slugs)}"
        name = title.replace("Drivers: ", " ")
        cv.put(y + i, MARGIN, ("› " if title == here else "  ") + name, "accent" if title == here else "dim", width - len(count) - 1)
        cv.put(y + i, MARGIN + width - len(count), count, "accent" if title == here else "dim")


def with_state(app, slugs):
    return ", ".join(s + ("" if s in app.choice.on else " (off)") for s in slugs)


def detail(cv, app, slug, x, y, width, end, wide):
    cat, on = app.cat, app.choice.on
    m = cat.metas[slug]
    stop = cv.put(y, x, slug, "title")
    word = "required, always on" if slug in cat.mandatory else "on" if slug in on else "off"
    cv.put(y, stop + 3, word, "accent" if slug in on else "dim")
    y = paragraph(cv, y + 1, x, m.about or "Its README does not say what it does.", width, "text", 6 if wide else 2) + wide
    also, needers = cat.wanted(slug, on), cat.needed_by(slug, on)
    facts = []
    if cat.needs[slug]:
        facts.append(("Needs", with_state(app, cat.needs[slug]), "text"))
    if cat.one_of(slug):
        facts.append(("Needs one of", with_state(app, cat.one_of(slug)), "text"))
    if slug not in on and also:
        facts.append(("Turns on too", ", ".join(also), "accent"))
    if needers:
        facts.append(("Needed by", ", ".join(needers), "text"))
    if m.dev_only:
        facts.append(("For", "development images alone; a release never carries it", "danger"))
    facts.append(("Service", m.handle or "none", "text"))
    if wide:
        if m.caps:
            facts.append(("Capabilities", m.caps, "text"))
        facts += [("Feature", m.feature, "text"), ("From", m.source, "text")]
        carried = [name for name, *_ in cat.profiles if slug in cat.seed(name)]
        facts.append(("In profiles", ", ".join(carried) or "none", "text"))
    for fact in facts:
        if y < end:
            y = pairs(cv, y, x, [fact], width) if wide else one_line(cv, y, x, fact, width)


def one_line(cv, y, x, fact, width):
    cv.put(y, x, fact[0], "dim", 13)
    cv.put(y, x + 14, fact[1], fact[2], width - 14)
    return y + 1


def key(app, name):
    items = rows(app)
    if items:
        at = cursor(app, items)
        if name in ("up", "k") and items[at - 1][1] is None:
            if at == 1:
                return True
            app.at["components"] = at - 1          # over the heading
        if app.move("components", name, len(items), 15):
            cursor(app, items)
            return True
        if name in (" ", "enter"):
            app.turn(items[at][1])
            return True
        if name in ("[", "]"):
            heads = [i for i, (_, s) in enumerate(items) if s is None]
            here = max(i for i in heads if i < at)
            pick = heads.index(here) + (1 if name == "]" else -1)
            app.at["components"] = heads[max(0, min(pick, len(heads) - 1))] + 1
            return True
    if name == "/":
        app.asking = Search(app)
        return True
    if name == "f":
        app.only = FILTERS[(FILTERS.index(app.only) + 1) % len(FILTERS)]
        app.at["components"] = 0
        return True
    if name == "esc" and (app.query or app.only != "all"):
        app.query, app.only = "", "all"
        return True
    return False


class Search(Prompt):
    """Search as it is typed: the list follows each letter."""

    def __init__(self, app):
        super().__init__("Search:", lambda *_: None, app.query)

    def key(self, app, name):
        if name in ("up", "down", "pgup", "pgdn"):
            app.asking = None
            key(app, name)
            return
        super().key(app, name)
        app.query = self.text if name not in ("esc", "ctrl-c") else ""
        app.at["components"] = 0

    def hints(self):
        return [("enter", "go to what is found"), ("esc", "show all"), ("ctrl-u", "empty the line")]


def hints(app):
    wide = [("[ ]", "group")]
    return [("↑↓", "move"), ("space", "on or off"), ("/", "search"), ("f", "filter"), *wide, ("s", "save"), ("u", "undo"),
            ("?", "keys"), ("q", "quit")]

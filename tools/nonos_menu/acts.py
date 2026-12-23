# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What each row does when Space or Enter is pressed on it, and the values a
person types."""

import os
import shutil

from nonos_config import boots, file, store
from nonos_config.choice import MAX_ROLLBACK, NAME, faults
from nonos_config.goals import GOALS
from nonos_own_keys import FOLDER

from . import devices
from .ask import Prompt, Question
from .facts import Page, start, tryit
from .facts.index import RAIL
from .runs import run


def leave(app):
    app.quit = True


def quit_or_ask(app):
    """Leave; when the choice differs from its file, ask what becomes of it. A
    choice nobody touched is not worth a question."""
    if app.unsaved and app.history:
        def save_and_leave(a):
            a.quit = a.save()
        app.asking = Question("Save your choice?", [("s", "Save and leave", save_and_leave), ("n", "Leave without", leave)])
    else:
        app.quit = True


def space(app, r):
    """Turn a row on or off, or take the next of its values."""
    kind, what = r.act[0] if r.act else "", r.act[1] if len(r.act) > 1 else None
    if kind == "turn":
        app.turn(what)
    elif kind == "some":
        on = set(what) & app.choice.on
        for slug in what:
            if (slug in app.choice.on) == bool(on):
                app.turn(slug)
    elif kind in ("option", "dev"):
        name = "options" if kind == "option" else "dev"
        app.change(app.choice.but(**{name: getattr(app.choice, name) ^ {what}}))
    elif kind == "pick" and what in tryit.FIELDS and what not in ("packages", "models"):
        some = tryit.values(what)
        now = getattr(app.choice, what)
        app.change(app.choice.but(**{what: some[(some.index(now) + 1) % len(some)] if now in some else some[0]}))
    else:
        enter(app, r)


def enter(app, r):
    kind, what = r.act[0] if r.act else "", r.act[1] if len(r.act) > 1 else None
    if kind == "turn":
        app.open("part:" + what)
    elif kind in ("some", "option", "dev"):
        space(app, r)
    elif kind == "open":
        app.open(what)
    elif kind == "pick":
        app.open("pick:" + what)
    elif kind == "set":
        app.change(app.choice.but(**{what: r.act[2]}))
        app.under = app.under[:-1]
    elif kind == "type":
        typed(app, what)
    elif kind == "words":
        app.show(Page(what, text=[(line, "soft") for line in r.act[2:]]))
    elif kind == "problem":
        app.trouble, app.stage = what, "problem"
        app.at["problem"] = 0
        app.say("")
    elif kind == "load":
        load(app, what)
    elif kind == "against":
        against(app, what)
    elif kind == "run":
        run(app, what)
    elif kind == "do":
        ACTS[what](app)
    else:
        app.help = True


# typed values

ASKS = {"name": "Name of this system:", "rollback": "The oldest version that may start:", **tryit.FREE}


def typed(app, field):
    def then(a, text):
        text = text.upper() if field == "mem" else os.path.expanduser(text) if field in ("packages", "models") else text
        choice = a.choice.but(**{field: text or ("1" if field == "rollback" else "")})
        if faults(choice, a.cat):
            a.say(says(field), bad=True)
            return
        a.change(choice)
        if field == "name" and text:
            a.title = text
        if a.name == "pick:" + field:
            a.under = a.under[:-1]
    app.asking = Prompt(ASKS[field], then, getattr(app.choice, field))


def says(field):
    if field == "name":
        return "A name has 1 to 32 letters, digits, spaces, dots, - or _."
    if field == "rollback":
        return f"That has to be a number from 1 to {MAX_ROLLBACK}."
    return f"That has to be {boots.BY_NAME[field].says}."


# files

def save_as(app):
    def then(a, text):
        name = text.lower().replace(" ", "-")
        if not store.NAME.match(name):
            a.say("A name has letters, digits, spaces, - and _.", bad=True)
            return
        if NAME.match(text):
            a.change(a.choice.but(name=text))
            a.title = text
        a.save(store.path_of(a.root, name))
    app.asking = Prompt("Save it as:", then, app.choice.name)


def load(app, name):
    read(app, store.path_of(app.root, name), name.replace("-", " ").capitalize())


def import_(app):
    app.asking = Prompt("File to open:", lambda a, text: text and read(a, os.path.expanduser(text), "Yours"))


def read(app, path, title):
    try:
        choice, bad, stale = file.load(path, app.cat)
    except file.ConfigError as e:
        app.say(e.lines[0], bad=True)
        return
    app.title = choice.name or title
    app.open(RAIL[0][0])
    app.change(choice)
    wrong = bad + stale
    app.say(wrong[0] if wrong else f"Opened {store.shown(app.root, path)}.", bool(wrong))


def against(app, name):
    goal = next((g for g in GOALS if g.name == name), None)
    if goal or name == "last":
        other = app.goal(goal) if goal else app.saved
    else:
        try:
            other = file.load(store.path_of(app.root, name), app.cat)[0]
        except file.ConfigError as e:
            app.say(e.lines[0], bad=True)
            return
    app.show(start.difference(app, "the saved one" if name == "last" else name, app.differs(other)))


def computer(app):
    before = app.choice
    app.change(devices.only(app.choice, app.cat, app.machine.devices or ()))
    n = len(before.on - app.choice.on)
    app.say(f"{n} drivers are off now. U brings them back." if n else "No other driver was on.")


def backup(app):
    """Copy the folder of the signing keys. The menu shows nothing of it."""
    def then(a, text):
        if not text:
            return
        to, was = os.path.join(os.path.expanduser(text), "nonos-keys"), os.umask(0o077)
        try:
            shutil.copytree(os.path.join(a.root, FOLDER), to, ignore=shutil.ignore_patterns(".lock", ".new-*"))
            os.chmod(to, 0o700)
            a.say(f"Copied to {to}. Keep it where only you can read it.")
        except (OSError, shutil.Error) as e:
            a.say(f"Not copied: {getattr(e, 'strerror', None) or 'some files could not be read'}.", bad=True)
        finally:
            os.umask(was)
    app.asking = Prompt("Folder for the copy:", then)


def make_key(app):
    app.action = ([["make", "nonos-mk-own-keys"]], "")


ACTS = {"save": lambda a: a.save(), "save-as": save_as, "import": import_, "computer": computer, "backup": backup, "make-key": make_key}

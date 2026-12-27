# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every page by its name, and the rail that leads to the first of them."""

from . import Page, ai, build, parts, personal, protect, start, tryit

RAIL = (("apps", "Apps"), ("programs", "Programs"), ("system", "System"), ("hardware", "Hardware"), ("network", "Network"), ("ai", "AI"),
        ("personal", "Personal"), ("security", "Security"), ("try", "Try it"), ("build", "Build"))
GAP = 8             # the rail leaves a line before this one

PAGES = {
    "apps": parts.apps, "programs": parts.programs, "system": parts.system, "hardware": parts.hardware, "network": parts.network, "ai": ai.rows,
    "personal": personal.rows, "security": protect.rows, "try": tryit.rows, "build": build.rows,
    "languages": parts.programs, "tests": parts.tests, "computer": parts.computer, "alone": parts.single, "models": ai.models,
    "development": protect.development, "rights": protect.rights, "key": protect.key, "starts": tryit.starts_page,
    "result": build.result, "less": build.works_less, "command": build.command, "saved": start.saved, "compare": start.compare,
    "checks": lambda app: build.listed(app, "Tests", build.TESTS), "others": lambda app: build.listed(app, "Other images", build.OTHERS),
    "tools": lambda app: build.listed(app, "Tools", build.TOOLS),
}


def page(app, name):
    """The Page called `name`; drivers:KIND, part:SLUG and pick:FIELD take a word."""
    if name in PAGES:
        return PAGES[name](app)
    kind, _, word = name.partition(":")
    if kind == "drivers":
        return parts.drivers(app, word)
    if kind == "part":
        return parts.details(app, word)
    if kind == "pick":
        return protect.loaders(app) if word == "loader" else tryit.picks(app, word)
    return Page(name)


def everything(app):
    """[(path of page names, Row)] of all a person can choose or start."""
    out, seen, todo = [], set(), [((name,), name) for name, _ in RAIL]
    while todo:
        path, name = todo.pop(0)
        if name in seen:
            continue
        seen.add(name)
        for r in page(app, name).rows:
            if r.act[:1] == ("open",):
                todo.append((path + (r.act[1],), r.act[1]))
            out.append((path, r))
    return out


def find(app, text):
    """[(path, Row)] of the rows a search finds: the name first, then the id, then the sentence."""
    words = text.lower().replace("_", "-").split()
    if not words:
        return []
    out = []
    for path, r in everything(app):
        ident = r.key.lower().replace("_", "-")
        fields = (r.name.lower(), ident, r.about.lower() + " " + r.more.lower())
        ranks = [next((i for i, f in enumerate(fields) if w in f), None) for w in words]
        if None not in ranks and not (r.act == () and r.slug == ""):
            begins = 0 if r.name.lower().startswith(words[0]) else 1
            out.append((max(ranks), begins, len(out), path, r))
    seen, found = set(), []
    for *_, path, r in sorted(out, key=lambda t: t[:3]):
        if (r.key, r.name) not in seen:
            seen.add((r.key, r.name))
            found.append((path, r))
    return found

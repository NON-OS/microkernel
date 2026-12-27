# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What tools/nonos-config prints, as text and as JSON. Every JSON object has
"schema": 1; a key is never renamed or dropped within one schema."""

import json

from . import boots, capsules
from .capabilities import held
from .catalogue import GROUPS
from .choice import features, notes
from .diff import NAMES, shown

SCHEMA = 1


def dumps(**fields):
    return json.dumps(dict(fields, schema=SCHEMA), indent=1, sort_keys=True, ensure_ascii=False)


def component(cat, slug):
    m = cat.metas[slug]
    strong, rest = held(m.caps, cat.caps)
    return {
        "slug": slug, "feature": m.feature, "service": m.handle, "group": m.group, "about": m.about, "source": m.source,
        "bus": m.section if m.group == "driver" else None, "capabilities": m.caps or None,
        "required": slug in cat.mandatory, "development_only": m.dev_only,
        "needs": list(cat.needs[slug]) + [cat.first(n)[0] for n in m.needs if len(cat.meets(n)) == 1],
        "needs_one_of": next((cat.meets(n) for n in m.needs if len(cat.meets(n)) > 1), []),
        "needs_words": [cat.call(n) for n in m.needs], "works_with_less_without": [cat.call(n) for n in m.wants],
        "may": {"strong": strong, "other": rest},
        "program": m.registry, "built_bytes": capsules.built_size(cat.root, m) if m.registry else None,
    }


def list_json(cat):
    return dumps(components=[component(cat, s) for s in cat.metas],
                 seeds=[{"name": n, "about": about} for n, about in cat.seeds()])


def list_text(cat):
    out = []
    for group, title in GROUPS:
        out.append(f"{title}:")
        for s in cat.group(group):
            m = cat.metas[s]
            if m.registry:
                # A program: what it does and how large make built it, in place of a service.
                size = capsules.size_words(capsules.built_size(cat.root, m))
                out.append(f"  {s:<20} {m.feature:<30} {size:<14} {m.about}")
            else:
                out.append(f"  {s:<20} {m.feature:<30} {m.handle}")
        out.append("")
    return "\n".join(out)


def config(choice, cat):
    """A choice as a JSON value."""
    return {
        "components": sorted(choice.on), "features": features(choice, cat), "extra_features": list(choice.extra),
        "rollback_index": int(choice.rollback),
        "boot": {f.key: (int(v) if f.most else v) if (v := getattr(choice, f.name)) else None for f in boots.FIELDS},
        "options": sorted(choice.options), "loader": choice.loader,
        "name": choice.name or None,
        "development_optins": sorted(choice.dev),
    }


def show_json(choice, cat, source):
    return dumps(source=source, config=config(choice, cat), notes=notes(choice, cat))


def show_text(choice, cat, source):
    out = [f"{source}: {len(choice.on)} of {len(cat.metas)} components"]
    for group, title in GROUPS:
        mine = [s for s in cat.group(group) if s in choice.on]
        out.append(f"\n{title} ({len(mine)} of {len(cat.group(group))}):")
        line = " "
        for s in mine:
            if len(line) + len(s) > 78:
                out.append(line)
                line = " "
            line += " " + s
        out += [line] if line.strip() else ["  none"]
    out.append("")
    out += [f"{name:<26} {shown(field, getattr(choice, field))}" for field, name in NAMES.items()]
    out.append(f"{'options':<26} {' '.join(sorted(choice.options)) or 'none'}")
    out.append(f"{'development opt-ins':<26} {' '.join(sorted(choice.dev)) or 'none'}")
    return "\n".join(out + [f"note: {n}" for n in notes(choice, cat)])


def check_json(source, refused, said):
    return dumps(source=source, ok=not refused, refused=refused, notes=said)


def check_text(source, refused, said):
    out = [f"{source}: refused: {line}" for line in refused] + [f"{source}: note: {line}" for line in said]
    return "\n".join(out + ([] if refused else [f"{source}: make image can build it"]))


def diff_json(was, now, found):
    return dumps(**{"from": was, "to": now, "same": not found, "changes": [
        {"change": c.change, "kind": c.kind, "name": c.name, "was": c.was or None, "now": c.now or None} for c in found]})


def diff_text(was, now, found):
    if not found:
        return f"{was} and {now} are the same"
    return "\n".join([f"from {was} to {now}:"] + [f"  {c.text()}" for c in found])

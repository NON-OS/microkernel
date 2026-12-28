# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The end of make image and make full: a short table of the image just made,
where it is, how big, its sha256, the commit, who signed it, what is in it by
kind and what stayed out with the reason, and the next command; the same facts,
whole, in files beside the image, the same name with .facts.txt and .facts.json."""

import hashlib
import json
import os
import textwrap

from . import images

# The kinds a person reads, by the groups of the catalogue.
KINDS = (("apps", ("app", "ai")), ("services", ("system", "network")), ("drivers", ("driver",)),
         ("programs and languages", ("runtime",)))


def digest(root, path):
    """The sha256 of a file, or of a folder: of each file's path and sha256, in
    the order of the paths, so the same files give the same figure."""
    full = os.path.join(root, path)
    if os.path.isfile(full):
        h = hashlib.sha256()
        with open(full, "rb") as f:
            for block in iter(lambda: f.read(1 << 20), b""):
                h.update(block)
        return h.hexdigest(), "of the file"
    lines = []
    for d, _, fs in os.walk(full):
        for name in fs:
            p = os.path.join(d, name)
            lines.append(f"{os.path.relpath(p, full)}\0{digest(root, os.path.relpath(p, root))[0]}\n")
    return hashlib.sha256("".join(sorted(lines)).encode()).hexdigest(), "of every file in it, by path"


def chosen(cat_root, kind, config):
    """(the catalogue, the components the image has)."""
    from nonos_config import catalogue, file, full
    cat = catalogue.read(cat_root)
    if kind == "full":
        return cat, set(full.components(cat))
    return cat, set(file.load(os.path.join(cat_root, config), cat)[0].on)


def left_out(cat_root, cat, on, kind):
    """[(names, why)] of what stayed out, names of the same reason together, and
    the count of the components that are simply not chosen."""
    from nonos_config import full
    why = {}
    plain = 0
    for slug, meta in sorted(cat.metas.items()):
        if slug in on or meta.group == "test":
            continue
        if slug in full.LEFT_OUT:
            why.setdefault(full.LEFT_OUT[slug], []).append(slug)
        elif kind == "full":
            why.setdefault("not in the full set", []).append(slug)
        else:
            plain += 1
    for directory, reason in sorted(full.OUTSIDE.items()):
        why.setdefault(reason, []).append(directory.removeprefix("capsule_"))
    return [(names, reason) for reason, names in why.items()], plain


def facts(root, kind, config="", cat_root=None):
    """The facts of the newest image of `kind` here, as a dict."""
    cat_root = cat_root or root
    img = next(i for i in images.found(root) if i.kind == kind)
    sha, of = digest(root, img.path)
    cat, on = chosen(cat_root, kind, config or img.config)
    out, plain = left_out(cat_root, cat, on, kind)
    inside = {name: sorted(s for s in on if s in cat.metas and cat.metas[s].group in groups)
              for name, groups in KINDS}
    return {"image": img.name, "path": img.path, "bytes": img.size, "size": images.size_words(img.size),
            "sha256": sha, "sha256_of": of, "commit": img.commit, "local_changes": img.dirty,
            "signed": images.SIGNER[kind], "not": images.NOT_RELEASE[kind], "for": img.made_for, "in": inside,
            "out": [{"names": n, "why": w} for n, w in out], "not_chosen": plain, "next": "make run"}


def beside(path):
    return path.rstrip("/") + ".facts"


def text(f, width=78, whole=False):
    """The table; `whole` names every component in it, as the file does."""
    head = [("image", f"{f['path']}, {f['size']}"), ("sha256", f"{f['sha256']} ({f['sha256_of']})"),
            ("commit", f["commit"] + (", with local changes" if f["local_changes"] else "") if f["commit"] else "not known"),
            ("signed", f"with {f['signed']}")]
    if f.get("not"):
        head.append(("not", f["not"]))
    if f["for"]:
        head.append(("for", f["for"]))
    head.append(("in", ", ".join(f"{len(v)} {k}" for k, v in f["in"].items())))
    rows = [f"{f['image'][0].upper()}{f['image'][1:]}:"]
    pad = " " * 12

    def put(key, value):
        lines = textwrap.wrap(value, width, initial_indent=f"  {key:<9} ", subsequent_indent=pad,
                              break_on_hyphens=False, break_long_words=False) or [f"  {key}"]
        # A word too long for any line, a path in a long folder, stays after
        # the words before it: on a line of its own it would still not fit.
        for i in range(len(lines) - 1, 0, -1):
            word = lines[i][len(pad):]
            if len(pad) + len(word) > width:
                lines[i - 1] += " " + word
                del lines[i]
        rows.extend(lines)

    for key, value in head:
        put(key, value)
    if whole:
        for kind, names in f["in"].items():
            put("", f"{kind}: {' '.join(names) or 'none'}")
    outs = [f"{', '.join(o['names'])}: {o['why']}" for o in f["out"]]
    if f["not_chosen"]:
        outs.append(f"{f['not_chosen']} more, not chosen: make menu adds them")
    for i, o in enumerate(outs):
        if whole:
            put("out" if i == 0 else "", o)
        else:
            # A line each here; the reason whole is in the file of the facts.
            first = f"  {'out' if i == 0 else '':<9} {o}"
            rows.append(first if len(first) <= width else first[:width - 1] + "…")
    if f.get("facts") and not whole:
        put("facts", f"{f['facts']}, every reason whole")
    rows.append(f"Next: {f['next']}")
    return "\n".join(rows) + "\n"


def write(root, f):
    """The facts beside the image, as text, whole, and as JSON; their path is
    kept in `f` for the table."""
    f["facts"] = beside(f["path"]) + ".txt"
    base = os.path.join(root, beside(f["path"]))
    with open(base + ".txt", "w", encoding="utf-8") as out:
        out.write(text(f, whole=True))
    with open(base + ".json", "w", encoding="utf-8") as out:
        json.dump(f, out, indent=1)
        out.write("\n")
    return beside(f["path"]) + ".txt"

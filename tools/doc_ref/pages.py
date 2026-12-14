# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The reference pages, rendered from the sources as Markdown text."""
import sources

LIMIT = 240
NOTE = ("`python3 tools/doc_ref/doc_ref.py` writes this page from {src}. "
        "Edit the source and run it again; `--check` fails when the page and the source differ.")
FAMILIES = [
    ("syscalls-mk-a-f.md", "System calls: microkernel, MA to MF", lambda t: t[0] == "M" and "A" <= t[1] <= "F"),
    ("syscalls-mk-g-p.md", "System calls: microkernel, MG to MP", lambda t: t[0] == "M" and "G" <= t[1] <= "P"),
    ("syscalls-mk-q-z.md", "System calls: microkernel, MQ to MZ", lambda t: t[0] == "M" and t[1] >= "Q"),
    ("syscalls-objects.md", "System calls: objects, endpoints and notifications", lambda t: t[0] == "K"),
    ("syscalls-crypto-admin-graphics.md", "System calls: crypto, admin and graphics", lambda t: t[0] in "CAG"),
]
CAPSULE_PAGES = [
    ("capsules-a-d.md", "Capsules: a to d", "a", "d"),
    ("capsules-e-m.md", "Capsules: e to m", "e", "m"),
    ("capsules-n-r.md", "Capsules: n to r", "n", "r"),
    ("capsules-s-z.md", "Capsules: s to z", "s", "z"),
]


def cell(text):
    return str(text).replace("|", "\\|").replace("\n", " ")


def head(title, intro, src):
    return [f"# {title}", "", "Part of the [generated reference](README.md).", "", intro, "",
            NOTE.format(src=src), ""]


def syscall_page(title, calls):
    out = head(title, f"{len(calls)} calls, in tag order. The number is the four ASCII letters of the "
               "tag packed little-endian. The gate is the capability check the kernel applies before "
               "the call runs; `valid_token` admits any valid token.",
               "`abi/syscalls.toml` and `src/syscall/abi/registry/`")
    out += ["| Tag | Number | Name | Gate | Arguments | Returns |", "|---|---|---|---|---|---|"]
    for c in calls:
        kind, caps = c["gate"]
        gate = ", ".join(f"`{x}`" for x in caps)
        gate = gate if len(caps) == 1 else f"{kind} {gate}"
        args = ", ".join(f"`{a['name']}: {a['type']}` {a.get('dir', 'in')}" for a in c["args"]) or "none"
        out.append(f"| `{c['tag']}` | `0x{c['nr']:08X}` | `{c['name']}` | {gate} | {cell(args)} | `{c['ret']}` |")
    return out


def caps_page(bits):
    out = head("Capability bits", f"{len(bits)} bits of the capability word, lowest first. A capsule "
               "manifest and a system call gate name these bits.", "`abi/caps.toml`")
    out += ["| Bit | Mask | Name |", "|---|---|---|"]
    for name, mask in bits:
        out.append(f"| {mask.bit_length() - 1} | `0x{mask:016X}` | `{name}` |")
    return out


def capsule_page(title, rows, bits):
    out = head(title, f"{len(rows)} capsules, by slug. Required caps are granted at spawn; optional caps "
               "may be granted on request, up to the ceiling. A dev-only capsule never ships in a "
               "release image.", "`tools/nix/capsules.json` and `abi/caps.toml`")
    out += ["| Capsule | Source | Required caps | Optional caps | Service endpoint | Dev only |",
            "|---|---|---|---|---|---|"]
    for c in rows:
        req = ", ".join(sources.cap_names(int(c["required_caps"], 16), bits)) or "none"
        opt = ", ".join(sources.cap_names(int(c["optional_caps"], 16), bits)) or "none"
        dev = "yes" if c["dev_only"] else "no"
        svc = f"`{c['service_endpoint']}`" if c["service_endpoint"] else "none"
        out.append(f"| `{c['slug']}` | `{c['dir']}` | {cell(req)} | {cell(opt)} | "
                   f"{svc} | {dev} |")
    return out


def shell_page(groups):
    total = sum(len(rows) for _, _, rows in groups)
    out = head("Terminal built-in commands", f"{total} commands in {len(groups)} groups, in the order "
               "`help` lists them. `help <command>` prints the usage line.",
               "the `help_usage` tables of the Terminal")
    for group, rel, rows in groups:
        out += [f"## {group.capitalize()}", "", f"From `{rel}`.", "", "| Command | Usage | What it does |",
                "|---|---|---|"]
        out += [f"| `{n}` | `{cell(u)}` | {cell(w)} |" for n, u, w in rows]
        out.append("")
    return out[:-1]


def index_page(listing):
    out = ["# Generated reference", "",
           "Tables generated from the sources the kernel and the image are built from. A page here "
           "changes only when its source changes, and `python3 tools/doc_ref/doc_ref.py --check` "
           "fails when one differs from its source. What each call does, and why, is in "
           "[the ABI pages](../abi/README.md).", "", "| Page | What it lists |", "|---|---|"]
    out += [f"| [{name}]({name}) | {what} |" for name, what in listing]
    return out


def render(root):
    """Every page: {file name: text}."""
    calls, bits = sources.syscalls(root), sources.cap_bits(root)
    pages, listing = {}, []
    for name, title, pick in FAMILIES:
        chosen = [c for c in calls if pick(c["tag"])]
        pages[name], listing = syscall_page(title, chosen), listing + [(name, title)]
    taken = sum(1 for c in calls for _, _, pick in FAMILIES if pick(c["tag"]))
    if taken != len(calls):
        raise SystemExit(f"doc_ref: {len(calls)} calls but the family pages take {taken}")
    pages["capabilities.md"], listing = caps_page(bits), listing + [("capabilities.md", "Capability bits")]
    caps = sources.capsules(root)
    for name, title, lo, hi in CAPSULE_PAGES:
        rows = [c for c in caps if lo <= c["slug"][0] <= hi]
        pages[name], listing = capsule_page(title, rows, bits), listing + [(name, title)]
    placed = sum(1 for c in caps for _, _, lo, hi in CAPSULE_PAGES if lo <= c["slug"][0] <= hi)
    if placed != len(caps):
        raise SystemExit(f"doc_ref: {len(caps)} capsules but the capsule pages take {placed}")
    pages["shell.md"] = shell_page(sources.shell_groups(root))
    listing.append(("shell.md", "Terminal built-in commands"))
    pages["README.md"] = index_page(listing)
    for name, lines in pages.items():
        if len(lines) > LIMIT and name != "README.md":
            raise SystemExit(f"doc_ref: {name} would be {len(lines)} lines; split its range")
    return {name: "\n".join(lines) + "\n" for name, lines in pages.items()}

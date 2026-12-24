#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The literals of a capsule's crates that reach a lookup or a call.

Each fn, const, static and impl block is an item, named by its own name, an
impl by its type; a method is reached through the impl of its type, never by
its own name, and a word after a dot names nothing. The capsule's own items
are live, and so is every item a live one names, so a crate it reaches by
path dependency adds only what its code uses: the C library's
`power_restart` names `power`, and only a capsule that calls it asks power.

An item asks when its text holds the tag of a syscall that takes a name
(TAGS) or std's Command, or names an item that asks. A literal counts when
the item around it asks, or is reached from one that does through what hands
a name on: a const or static it reads, or a function that may give a name
back (it returns more than plain numbers, takes a closure, or names a
static). One outside every item counts with its file. A process-table name
handed to a reader that asks nothing and answers a bool (the stage reaper's
wait for the other stage tests) is no peer."""
import os
import re

# The syscalls that take a service, tool or program name, by the tag each
# crate writes its number with (tag4(b"MSVL")): lookup, tool run, instance,
# foreign and process spawn; and std's Command, which spawns by name.
TAGS = re.compile(rb'b"(MSVL|MTRN|MSPI|MFSP|MSPN)"')
STD_ASKS = {"Command"}
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
# A word that names an item: not a method called after a dot, which is
# reached through the impl of its type.
NAMING = re.compile(r"(?<![.\w])[A-Za-z_][A-Za-z0-9_]*")
HEAD = re.compile(r"\b(fn|const|static|impl)\b")
# A function that returns only these hands no name back to its caller.
PLAIN = {"bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32",
         "i64", "i128", "isize", "f32", "f64", "Option", "Result"}
CLOSURE = re.compile(r"\bFn(Mut|Once)?\s*\(")
NOT_NAMES = {"fn", "unsafe", "extern", "mut", "_"}
OPEN, CLOSE = "([{", ")]}"


RAW = r'(?<![A-Za-z0-9_])b?r(#*)"[\s\S]*?"\1'
STRING = r'"(?:\\[\s\S]|[^"\\])*"'
CHAR = r"'(?:\\[^']{1,9}|[^\\'\n])'"
TOKEN = re.compile("|".join([RAW, r"//[^\n]*", r"/\*[\s\S]*?\*/", STRING, CHAR]))


def mask(text):
    """`text` with the inside of every comment, string and char literal
    blanked, so braces and words in them are neither code nor names."""
    def blank(m):
        t = m.group(0)
        if t[0] == "/":
            return re.sub(r"[^\n]", " ", t)
        quote = "'" if t[0] == "'" else '"'
        head, tail = t.index(quote) + 1, t.rindex(quote)
        return t[:head] + re.sub(r"[^\n]", " ", t[head:tail]) + t[tail:]
    return TOKEN.sub(blank, text)


def items(masked):
    """Each item of the masked text: (kind, name, start, end)."""
    out = []
    for m in HEAD.finditer(masked):
        kind, at = m.group(1), m.end()
        if kind == "impl":
            head = re.match(r"[^{;]*", masked[at:]).group(0)
            names = IDENT.findall(re.sub(r"<[^<>]*>", "", head.split(" for ")[-1]))
            name = next((w for w in names if w not in {"dyn", "where", "mut"}), None)
        else:
            w = IDENT.match(masked[at:].lstrip())
            name = w.group(0) if w else None
            if name in NOT_NAMES:
                continue
        end = _end(masked, at, braces=kind in ("fn", "impl"))
        if name:
            out.append((kind, name, m.start(), end))
    return out


def _end(masked, at, braces):
    """Where the item whose head ends at `at` ends: its closing brace, or the
    `;` at its own depth."""
    depth, opened = 0, False
    for k in range(at, len(masked)):
        c = masked[k]
        if c in OPEN:
            depth += 1
            opened |= c == "{"
        elif c in CLOSE:
            depth -= 1
            if depth < 0 or (braces and opened and depth == 0 and c == "}"):
                return k + 1
        elif c == ";" and depth == 0:
            return k + 1
    return len(masked)


class Crates:
    """Every item of a set of crates, and the literals in each."""

    parsed = {}

    def __init__(self, literal, comment, mount):
        self.literal, self.comment, self.mount = literal, comment, mount
        self.files = {}

    def add(self, path, own):
        """The items of the file at `path` and of each file it mounts by
        `#[path = "..."]`, as ipc_peers.file_literals reads them."""
        path = os.path.normpath(path)
        if path in self.files or not os.path.isfile(path):
            return
        if path not in Crates.parsed:
            Crates.parsed[path] = self.parse(path)
        self.files[path] = own
        for m in Crates.parsed[path][2]:
            self.add(os.path.join(os.path.dirname(path), m), own)

    def parse(self, path):
        """(items, the literals outside every item, the files it mounts)."""
        with open(path, "rb") as fh:
            raw = fh.read()
        kept = self.comment.sub(lambda m: re.sub(rb"[^\n]", b" ", m.group(0)), raw)
        text = raw.decode("latin-1")
        masked = mask(text)
        here = [{"kind": kind, "name": name, "span": (a, b), "lits": set(),
                 "words": frozenset(NAMING.findall(masked[a:b])),
                 "tag": bool(TAGS.search(raw, a, b))}
                for kind, name, a, b in items(masked)]
        for i in here:
            owner = [j for j in here
                     if j["kind"] == "impl" and j["span"][0] < i["span"][0] < j["span"][1]]
            i["method"] = owner[0]["name"] if i["kind"] == "fn" and owner else None
            head = masked[i["span"][0]:i["span"][1]].split("{", 1)[0]
            back = head.rsplit(")", 1)[-1].split("->", 1)
            # A closure it takes may be handed a name: settle_proto's admits
            # passes each caller name to the lookup its caller gives.
            plain = len(back) == 1 or set(IDENT.findall(back[1].split(" where ")[0])) <= PLAIN
            i["gives"] = i["kind"] == "fn" and (bool(CLOSURE.search(head)) or not plain)
        loose = set()
        for m in self.literal.finditer(kept):
            around = [i for i in here if i["span"][0] <= m.start() < i["span"][1]]
            into = min(around, key=lambda i: i["span"][1] - i["span"][0])["lits"] if around \
                else loose
            into.add(m.group(1).decode())
        return here, loose, [m.decode() for m in self.mount.findall(raw)]

    def counted(self):
        """The literals that reach a lookup or a call."""
        by_name, methods_of = {}, {}
        for path in self.files:
            for i in Crates.parsed[path][0]:
                if i["method"]:
                    methods_of.setdefault(i["method"], []).append(i)
                else:
                    by_name.setdefault(i["name"], []).append(i)
        live = self.live(by_name, methods_of)
        asks = self.asks(live)
        statics = {n for n, its in by_name.items() if any(i["kind"] == "static" for i in its)}
        hands = {k for k, i in live.items()
                 if i["gives"] or (i["kind"] == "fn" and i["words"] & statics)}
        methods = {}
        for k in hands:
            if live[k]["method"]:
                methods.setdefault(live[k]["method"], []).append(k)
        out, read, reached = set(), list(asks), set(asks)
        while read:
            i = live[read.pop()]
            out |= i["lits"]
            for w in i["words"]:
                more = [id(j) for j in by_name.get(w, []) if id(j) in live
                        and (j["kind"] in ("const", "static") or id(j) in hands)]
                for k in more + methods.get(w, []):
                    if k not in reached:
                        reached.add(k)
                        read.append(k)
        for path, own in self.files.items():
            items_here, loose, _ = Crates.parsed[path]
            if own or any(id(i) in live for i in items_here):
                out |= loose
        return out

    def live(self, by_name, methods_of):
        """The capsule's own items and every item a live one names, by id."""
        live = {id(i): i for path, own in self.files.items() if own
                for i in Crates.parsed[path][0]}
        todo, named = [w for i in live.values() for w in i["words"]], set()
        while todo:
            w = todo.pop()
            if w in named:
                continue
            named.add(w)
            for i in by_name.get(w, []) + methods_of.get(w, []):
                if id(i) not in live:
                    live[id(i)] = i
                    todo.extend(i["words"])
        return live

    @staticmethod
    def asks(live):
        """The live items that ask, by id: a method passes it on through its
        impl, which holds its text, never by its own name."""
        users = {}
        for k, i in live.items():
            for w in i["words"]:
                users.setdefault(w, []).append(k)
        asks = {k for k, i in live.items() if i["tag"] or i["words"] & STD_ASKS}
        todo = [k for k in asks if not live[k]["method"]]
        while todo:
            for k in users.get(live[todo.pop()]["name"], []):
                if k not in asks:
                    asks.add(k)
                    if not live[k]["method"]:
                        todo.append(k)
        return asks


def rs_files(root):
    """The .rs files under `root`, tests left out, as ipc_peers.literals walks."""
    for d, _, files in os.walk(root):
        for f in files:
            if f.endswith(".rs") and "test" not in f:
                yield os.path.join(d, f)

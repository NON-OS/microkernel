#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""Each derivation of tools/nix whose src is a list of paths (src.paths)
sees only those paths. This follows what its recipe runs and asks that
every file of the tree the run reaches is inside the list, with no Nix
build:

  - the paths of the tree the recipe names, and `python3 -m X` under tools/;
  - in a shell script: the scripts it runs or sources, and the files it
    names under its own directory ($HERE and the like) or the root ($ROOT),
    `python3 -m X` and a function that wraps it;
  - in Python: the modules it imports that tools/ or its own directory
    holds, followed in turn;
  - in C: the headers it includes by a relative name;
  - in Rust: include!, include_str!, include_bytes! and #[path], and, from
    a Cargo.toml, the build script and the path dependencies.

    python3 nonos-ci/src_closure.py [--root DIR]

The programs of tools/nix/userland.nix (src.userlandScripts) and the
derivations of a fixed list of src.nix (src.busybox) are held the same way.

A file the run reaches outside the list is named with the derivation and
the file that reached it, and the check fails; so does a listed path the
tree does not hold.
"""

import argparse
import ast
import glob
import os
import re
import subprocess
import sys

PY_SHEBANG = re.compile(r"^#!.*\bpython")
SH_SHEBANG = re.compile(r"^#!.*\b(ba)?sh\b")
PATH_TOKEN = re.compile(r"(?<![\w$./{-])((?:\.cargo|[A-Za-z_][\w+-]*)(?:/[\w.*+-]+)+/?)")
SH_VAR_PATH = re.compile(r"\$\{?([A-Za-z_]\w*)\}?\"?((?:/[\w.*$+{}-]+)+)")
SH_DIR_DEF = re.compile(
    r"""^\s*(?:readonly\s+|local\s+)?([A-Za-z_]\w*)=["']?\$\(cd\s+(.+?)\s*(?:&&|;)\s*pwd(?:\s+-P)?\)""",
    re.M)
SH_PY_MODULE = re.compile(r"\bpython3?\s+(?:-[A-Za-z]+\s+)*-m\s+\"?([A-Za-z_][\w.]*)")
SH_PY_WRAPPER = re.compile(r"^\s*([A-Za-z_]\w*)\s*\(\)\s*\{[^}\n]*python3?\s+(?:-\w+\s+)*-m\s+\"\$@\"", re.M)
C_INCLUDE = re.compile(r'^\s*#\s*include\s+"([^"]+)"', re.M)
RS_INCLUDE = re.compile(r'\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)')
RS_PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
TOML_PATH = re.compile(r'\bpath\s*=\s*"([^"]+)"')
TOML_BUILD = re.compile(r'^\s*build\s*=\s*"([^"]+)"', re.M)
# A path part a shell variable fills: the run takes one of its matches.
# A * of the shell itself takes them all.
ONE = "\u00a7"

# Files a derivation's run names on a branch the flake never takes, each
# with the reason. (derivation name prefix, file): why. What only such a file
# reaches is not reached either.
EXCUSED = {
    ("nonos-upstream-", "userland/aarch64-nonos-user.json"):
        "userland/nonos_musl/build.sh reads it only to build the C library for aarch64, "
        "and no derivation of a path list builds it for aarch64",
    ("nonos-upstream-erlang-test", "tools/nonos_builtins/build.sh"):
        "userland/nonos_erlang/host_rt.sh builds the builtins only when NONOS_RT is unset, "
        "and tools/nix/beam-test.nix sets it",
    ("nonos-upstream-elixir-test", "tools/nonos_builtins/build.sh"):
        "userland/nonos_erlang/host_rt.sh builds the builtins only when NONOS_RT is unset, "
        "and tools/nix/beam-test.nix sets it",
    ("nonos-upstream-cc-test", "userland/nonos_llvm/toolchain.sh"):
        "userland/nonos_llvm/build.sh makes a toolchain only when NONOS_LLVM_TOOLCHAIN is unset, "
        "and ccTest hands it the one ccToolchain built",
    ("nonos-upstream-cc-test", "userland/nonos_llvm/host.sh"):
        "userland/nonos_llvm/build.sh builds the table generators only for NONOS_LLVM_PROOF, "
        "and ccTest takes those of ccToolchain",
    ("nonos-upstream-cc-test", "userland/nonos_libcxx/build.sh"):
        "userland/nonos_llvm/build.sh names it only in the message for a missing libc++, "
        "and ccTest hands it the one ccToolchain built",
    ("nonos-upstream-cc-test", "userland/nonos_musl/build.sh"):
        "userland/nonos_llvm/build.sh names it only in the message for a missing C library, "
        "and ccTest hands it the one ccToolchain built",
    ("nonos-upstream-cc-toolchain", "userland/nonos_llvm/cc"):
        "userland/nonos_llvm/cross.sh names it only when a pack is given, "
        "and toolchain.sh gives none",
    ("nonos-upstream-cc-toolchain", "userland/nonos_musl/rt/Cargo.toml"):
        "userland/nonos_musl/build.sh builds it only for aarch64, and ccToolchain builds x86_64",
}


def lex(text):
    """Index of every character of Nix source in plain code (True) or
    inside a string (False), and the spans of each '' string's body."""
    code = [True] * len(text)
    bodies = []
    stack = ["code"]
    depth = [0]
    i, n = 0, len(text)
    start = None
    while i < n:
        mode = stack[-1]
        c = text[i]
        if mode == "code":
            if c == "#":
                j = text.find("\n", i)
                j = n if j < 0 else j
                for k in range(i, j):
                    code[k] = False
                i = j
                continue
            if text.startswith("/*", i):
                j = text.find("*/", i + 2)
                j = n if j < 0 else j + 2
                for k in range(i, j):
                    code[k] = False
                i = j
                continue
            if c == '"':
                stack.append("dq")
                code[i] = False
                i += 1
                continue
            if text.startswith("''", i):
                stack.append("ind")
                code[i] = code[i + 1] = False
                start = i + 2
                bodies.append([start, None])
                i += 2
                continue
            if c == "{":
                depth[-1] += 1
            elif c == "}":
                if depth[-1] == 0 and len(stack) > 1:
                    stack.pop()
                    depth.pop()
                    code[i] = False
                    i += 1
                    continue
                depth[-1] -= 1
            i += 1
            continue
        code[i] = False
        if mode == "dq":
            if c == "\\":
                if i + 1 < n:
                    code[i + 1] = False
                i += 2
                continue
            if c == '"':
                stack.pop()
                i += 1
                continue
            if text.startswith("${", i):
                code[i + 1] = False
                stack.append("code")
                depth.append(0)
                i += 2
                continue
            i += 1
            continue
        # an indented string: '' closes it unless ''' ''$ or ''\ escape
        if text.startswith("'''", i) or text.startswith("''$", i) or text.startswith("''\\", i):
            code[i + 1] = code[i + 2] = False
            i += 3
            continue
        if text.startswith("''", i):
            code[i + 1] = False
            open_body = next(b for b in reversed(bodies) if b[1] is None)
            open_body[1] = i
            stack.pop()
            i += 2
            continue
        if text.startswith("${", i):
            code[i + 1] = False
            stack.append("code")
            depth.append(0)
            i += 2
            continue
        i += 1
    return code, [(a, b) for a, b in bodies if b is not None]


def enclosing_block(text, code, pos):
    """The span of the innermost { } of plain code around pos."""
    depth = 0
    i = pos
    while i > 0:
        i -= 1
        if not code[i]:
            continue
        if text[i] == "}":
            depth += 1
        elif text[i] == "{":
            if depth == 0:
                break
            depth -= 1
    else:
        return 0, len(text)
    j, depth = i + 1, 0
    while j < len(text):
        if code[j]:
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                if depth == 0:
                    return i, j + 1
                depth -= 1
        j += 1
    return i, len(text)


def balanced(text, code, pos, open_c, close_c):
    """The span from the bracket at pos to its match, in plain code."""
    depth = 0
    for j in range(pos, len(text)):
        if not code[j]:
            continue
        if text[j] == open_c:
            depth += 1
        elif text[j] == close_c:
            depth -= 1
            if depth == 0:
                return pos, j + 1
    return pos, len(text)


def string_bindings(text, code):
    """name -> value of each `name = "..."` binding, for a list entry
    written as a name (targetJson)."""
    out = {}
    for m in re.finditer(r'\b([A-Za-z_][\w-]*)\s*=\s*"((?:[^"\\$]|\$\{[^}"]*\})*)"\s*;', text):
        if code[m.start()]:
            out.setdefault(m.group(1), re.sub(r"\$\{[^}]*\}", "*", m.group(2)))
    return out


def list_bindings(text, code):
    """name -> span of each `name = [ ... ];` binding."""
    out = {}
    for m in re.finditer(r"\b([A-Za-z_][\w-]*)\s*=\s*\[", text):
        if code[m.start()]:
            out.setdefault(m.group(1), balanced(text, code, m.end() - 1, "[", "]"))
    return out


def ind_bindings(text, code, bodies):
    """name -> body of each `name = '' ... '';` binding."""
    starts = {a: b for a, b in bodies}
    out = {}
    for m in re.finditer(r"\b([A-Za-z_][\w-]*)\s*=\s*''", text):
        if code[m.start()] and m.end() in starts:
            out.setdefault(m.group(1), text[m.end():starts[m.end()]])
    return out


def list_entries(text, code, span, strings, lists, seen=None):
    """The paths a list expression names, and the names it holds that
    resolve to nothing."""
    seen = set() if seen is None else seen
    a, b = span
    paths, unknown = [], []
    i = a
    while i < b:
        if code[i] or text[i] != '"':
            i += 1
            continue
        j = i + 1
        while j < b and not (text[j] == '"' and text[j - 1] != "\\"):
            j += 1
        paths.append(text[i + 1:j])
        i = j + 1
    for m in re.finditer(r"\b([A-Za-z_][\w-]*)\b", text[a:b]):
        k = a + m.start()
        if not code[k]:
            continue
        name = m.group(1)
        if name in ("src", "paths", "if", "then", "else", "lib", "map", "true", "false") and name not in lists:
            continue
        if name in strings:
            paths.append(strings[name])
        elif name in lists and name not in seen:
            seen.add(name)
            more, unk = list_entries(text, code, lists[name], strings, lists, seen)
            paths += more
            unknown += unk
        elif name not in ("paths",):
            unknown.append(name)
    return paths, unknown


class Unit:
    def __init__(self, nix, line, name, paths, recipe, unknown):
        self.nix, self.line, self.name = nix, line, name
        self.paths, self.recipe, self.unknown = paths, recipe, unknown


def units(tree, nix):
    """Each use of src.paths or src.recipe in one .nix file, with its list and recipe."""
    text = tree.read(nix)
    code, bodies = lex(text)
    strings = string_bindings(text, code)
    lists = list_bindings(text, code)
    inds = ind_bindings(text, code, bodies)
    out = []
    for m in re.finditer(r"\bsrc\.(?:paths|recipe)\s*", text):
        if not code[m.start()]:
            continue
        line = text.count("\n", 0, m.start()) + 1
        k = m.end()
        if text[k] == "[":
            span = balanced(text, code, k, "[", "]")
        elif text[k] == "(":
            span = balanced(text, code, k, "(", ")")
        else:
            word = re.match(r"[A-Za-z_][\w-]*", text[k:])
            span = (k, k + len(word.group(0))) if word else (k, k)
        paths, unknown = list_entries(text, code, span, strings, lists)
        before = text[max(0, m.start() - 2):m.start()]
        if before == "${":
            # inline: ${src.paths [ "x" ]}/x, the one file named after it
            after = re.match(r"\}(/[\w./+-]+)", text[span[1]:])
            block = enclosing_block(text, code, m.start())
            name = derivation_name(text, block) + " (inline)"
            recipe = after.group(1).lstrip("/") if after else ""
            out.append(Unit(nix, line, name, paths, recipe, unknown))
            continue
        bound = re.search(r"\b([A-Za-z_][\w-]*)\s*=\s*(?:if [^;]*?then\s*)?$", text[:m.start()])
        if bound and bound.group(1) != "src":
            # a let binding: the recipe is the next '' string that uses it
            use = re.compile(r"\$\{" + re.escape(bound.group(1)) + r"\}")
            body = next(((a, b) for a, b in bodies if a > m.start() and use.search(text[a:b])), None)
            block = body or (m.start(), m.start())
            name = derivation_name(text, (max(0, block[0] - 400), block[0]))
            recipe = text[block[0]:block[1]]
        else:
            block = enclosing_block(text, code, m.start())
            name = derivation_name(text, block)
            recipe = recipe_of(text, code, bodies, inds, block)
        out.append(Unit(nix, line, name, paths, recipe, unknown))
    return out


def src_sets(tree):
    """The fixed path lists tools/nix/src.nix names (busybox = set "busybox"
    (fs.unions [ (at "a") ... ])), and the paths of userlandScripts with
    ${name} left in."""
    text = tree.read(os.path.join("tools", "nix", "src.nix"))
    fixed, scripts = {}, []
    for m in re.finditer(r"^  ([A-Za-z_][\w-]*)\s*=\s*set\s+\"[^\"]*\"\s*\(fs\.unions\s*\[(.*?)\]\);", text, re.M | re.S):
        fixed[m.group(1)] = re.findall(r'\(at "([^"]+)"\)', m.group(2))
    m = re.search(r"^  userlandScripts\s*=.*?\]\s*\+\+", text, re.M | re.S)
    if m:
        scripts = re.findall(r'\(at "([^"]+)"\)', m.group(0))
    return fixed, scripts


def userland_units(tree, nix):
    """One unit for each program of the recipes of tools/nix/userland.nix,
    whose src is src.userlandScripts name r.files."""
    text = tree.read(nix)
    if "src.userlandScripts" not in text:
        return []
    _, template = src_sets(tree)
    code, bodies = lex(text)
    start = re.search(r"^  recipes = \{", text, re.M)
    if not start:
        return []
    block = balanced(text, code, start.end() - 1, "{", "}")
    crate = re.search(r'^  crate = name: pin: lock: \{.*?files = \[(.*?)\];', text, re.M | re.S)
    crate_files = re.findall(r'"([^"]+)"', crate.group(1)) if crate else []
    use = text.find("src.userlandScripts")
    recipe_block = enclosing_block(text, code, use)
    recipe = recipe_of(text, code, bodies, ind_bindings(text, code, bodies), recipe_block)
    line = text.count("\n", 0, use) + 1
    out = []
    for m in re.finditer(r"^    ([A-Za-z_][\w-]*)(\.[a-z]+)?\s*=\s*", text[block[0]:block[1]], re.M):
        name = m.group(1)
        k = block[0] + m.end()
        files = []
        if m.group(2):
            pass
        elif text.startswith("crate", k):
            lock = re.match(r'crate\s+"[^"]*"\s+"[^"]*"\s+\./locks/([\w.+-]+)', text[k:])
            files = [f.replace("${baseNameOf lock}", lock.group(1) if lock else "") for f in crate_files]
        elif text[k] == "{":
            body = text[k:balanced(text, code, k, "{", "}")[1]]
            f = re.search(r"\bfiles\s*=\s*\[(.*?)\];", body, re.S)
            files = re.findall(r'"([^"]+)"', f.group(1)) if f else []
        paths = [t.replace("${name}", name) for t in template] + files
        program = recipe.replace("${name}", name) + "\n" + "\n".join(t.replace("${name}", name) for t in template)
        out.append(Unit(nix, line, f"nonos-linux-{name}", paths, program, []))
    return out


def fixed_set_units(tree, nix, fixed):
    """A unit for each derivation whose src is one of the fixed lists of
    src.nix (src = src.busybox)."""
    text = tree.read(nix)
    code, bodies = lex(text)
    inds = ind_bindings(text, code, bodies)
    out = []
    for m in re.finditer(r"\bsrc\s*=\s*src\.([A-Za-z_][\w-]*)\s*;", text):
        if not code[m.start()] or m.group(1) not in fixed:
            continue
        block = enclosing_block(text, code, m.start())
        name = derivation_name(text, block)
        recipe = recipe_of(text, code, bodies, inds, block) + "\n" + "\n".join(fixed[m.group(1)])
        out.append(Unit(nix, text.count("\n", 0, m.start()) + 1, name, fixed[m.group(1)], recipe, []))
    return out


def derivation_name(text, block):
    a, b = block
    m = re.search(r'\bname\s*=\s*"([^"]+)"', text[a:b])
    if m:
        return m.group(1)
    m = list(re.finditer(r'runCommand\s+"([^"]+)"', text[max(0, a - 300):b]))
    return m[-1].group(1) if m else f"block at byte {a}"


def recipe_of(text, code, bodies, inds, block):
    """Every '' string of the block, the plain strings of its phases, and
    the '' strings it names by binding (buildPhase = start + '' ... '')."""
    a, b = block
    parts = [text[x:y] for x, y in bodies if a <= x < b]
    for m in re.finditer(r'\b(?:build|install|check|configure|unpack|patch)Phase\s*=\s*"((?:[^"\\]|\\.)*)"', text[a:b]):
        parts.append(m.group(1))
    for m in re.finditer(r"\b([A-Za-z_][\w-]*)\b(?!\s*=[^=])", text[a:b]):
        if code[a + m.start()] and m.group(1) in inds:
            parts.append(inds[m.group(1)])
    if re.search(r"runCommand", text[max(0, a - 200):a]):
        after = re.match(r"\s*''", text[b:])
        if after:
            body = next(((x, y) for x, y in bodies if x == b + after.end()), None)
            if body:
                parts.append(text[body[0]:body[1]])
    return "\n".join(parts)


class Tree:
    """The tracked files of the tree; overrides gives some of them another
    text, as a test puts a fault back."""

    def __init__(self, root, overrides=None):
        self.root = root
        self.overrides = overrides or {}
        try:
            out = subprocess.run(["git", "-C", root, "ls-files", "-z"], check=True,
                                 capture_output=True).stdout.decode()
            self.files = {f for f in out.split("\0") if f}
        except (OSError, subprocess.CalledProcessError):
            self.files = set()
            for d, _, fs in os.walk(root):
                if "/.git" in d or d.endswith(".git"):
                    continue
                for f in fs:
                    self.files.add(os.path.relpath(os.path.join(d, f), root))
        self.dirs = set()
        for f in self.files:
            p = os.path.dirname(f)
            while p and p not in self.dirs:
                self.dirs.add(p)
                p = os.path.dirname(p)
        self.tops = {f.split("/", 1)[0] for f in self.files}

    def has(self, p):
        return p in self.files or p in self.dirs

    def match(self, pattern):
        """The tracked files and directories a path with * or ONE names."""
        pattern = pattern.rstrip("/")
        if "*" not in pattern and ONE not in pattern:
            return [pattern] if self.has(pattern) else []
        rx = re.compile("^" + re.escape(pattern).replace(r"\*", "[^/]*").replace(re.escape(ONE), "[^/]*") + "$")
        return sorted(p for p in self.files | self.dirs if rx.match(p))

    def read(self, p):
        if p in self.overrides:
            return self.overrides[p]
        try:
            with open(os.path.join(self.root, p), errors="replace") as f:
                return f.read()
        except (IsADirectoryError, FileNotFoundError):
            return ""


def norm(p):
    p = os.path.normpath(p)
    return "" if p == "." else p


def kind(tree, p):
    if p not in tree.files:
        return None
    base = os.path.basename(p)
    if base == "Cargo.toml":
        return "toml"
    ext = os.path.splitext(p)[1]
    if ext == ".py":
        return "py"
    if ext in (".sh", ".bash"):
        return "sh"
    if ext in (".c", ".h", ".cc", ".cpp", ".hpp"):
        return "c"
    if ext == ".rs":
        return "rs"
    if ext == "":
        head = tree.read(p)[:200]
        if PY_SHEBANG.match(head):
            return "py"
        if SH_SHEBANG.match(head):
            return "sh"
    return None


def strip_shell_comments(text):
    """The text of a script less its comments and the files it writes by
    redirection, which it does not read."""
    out = []
    for line in text.splitlines():
        line = re.sub(r"(^|\s)#(?![{#!]).*$", "", line)
        line = re.sub(r"\d?>>?\s*\"?[^\s\"&|;)]+", "", line)
        # the last word of cp and install, and every word of mkdir, is a write
        line = re.sub(r"^(\s*(?:cp|install)\s.*?)\s+\S+\s*$", r"\1", line)
        line = re.sub(r"^\s*mkdir\s.*$", "", line)
        out.append(line)
    return "\n".join(out)


def tree_paths(tree, text):
    """The tracked paths of the tree a text names relative to the root."""
    out = []
    for m in PATH_TOKEN.finditer(text):
        tok = m.group(1).rstrip("./")
        if tok.split("/", 1)[0] not in tree.tops:
            continue
        out += tree.match(tok)
    return out


def module_files(tree, dotted, bases):
    """The files that import of `dotted` reads from the first base that
    holds its top package, or [] if none does (the standard library)."""
    parts = dotted.split(".")
    for base in bases:
        top = norm(os.path.join(base, parts[0]))
        if not (top + ".py" in tree.files or top in tree.dirs):
            continue
        files = []
        for i in range(1, len(parts) + 1):
            stem = norm(os.path.join(base, *parts[:i]))
            if stem + "/__init__.py" in tree.files:
                files.append(stem + "/__init__.py")
            elif stem + ".py" in tree.files:
                files.append(stem + ".py")
                break
            elif stem in tree.dirs and stem + "/__main__.py" in tree.files and i == len(parts):
                files.append(stem)
            elif i == len(parts) and stem in tree.dirs:
                files.append(stem)
            else:
                files.append(stem + ".py")
                break
        return files
    return []


def python_main(tree, dotted):
    """The files `python3 -m dotted` run from tools/ reads first."""
    files = module_files(tree, dotted, ["tools"])
    stem = norm(os.path.join("tools", *dotted.split(".")))
    if stem + "/__main__.py" in tree.files:
        files.append(stem + "/__main__.py")
    return files


def follow_py(tree, p):
    text = tree.read(p)
    try:
        mod = ast.parse(text)
    except SyntaxError:
        return []
    here = os.path.dirname(p)
    package = here if os.path.exists(os.path.join(tree.root, here, "__init__.py")) else None
    bases = [here, "tools"]
    out = []
    for node in ast.walk(mod):
        if isinstance(node, ast.Import):
            for a in node.names:
                out += module_files(tree, a.name, bases)
        elif isinstance(node, ast.ImportFrom):
            if node.level:
                base = here
                for _ in range(node.level - 1):
                    base = os.path.dirname(base)
                if not package and node.level == 1:
                    base = here
                names = [node.module] if node.module else [a.name for a in node.names]
                for n in names:
                    out += module_files(tree, n, [base])
                if node.module:
                    for a in node.names:
                        sub = norm(os.path.join(base, *node.module.split("."), a.name))
                        if sub + ".py" in tree.files:
                            out.append(sub + ".py")
            elif node.module:
                found = module_files(tree, node.module, bases)
                out += found
                if found:
                    top = found[-1]
                    pkg = top[:-len("/__init__.py")] if top.endswith("/__init__.py") else None
                    for a in node.names:
                        if pkg and pkg + "/" + a.name + ".py" in tree.files:
                            out.append(pkg + "/" + a.name + ".py")
    return out


def shell_dirs(text, p):
    """Variables a script sets to a directory of the tree, from `cd ... &&
    pwd` of its own directory or of another such variable."""
    here = os.path.dirname(p)
    # A script sourced by another (a recipe of tools/linux-userland) uses
    # the root its caller set; in this tree ROOT and root name the root.
    known = {"ROOT": "", "root": ""}
    for name, expr in SH_DIR_DEF.findall(text):
        expr = expr.strip()
        if expr.startswith('"') and expr.endswith('"'):
            expr = expr[1:-1]
        m = re.match(r'\$\(dirname\s+"?\$(?:0|\{BASH_SOURCE\[0\]\}|BASH_SOURCE)"?\s*\)(.*)$', expr)
        if m:
            known[name] = norm(os.path.join(here, m.group(1).strip('"').lstrip("/")))
            continue
        m = re.match(r'\$\{?([A-Za-z_]\w*)\}?"?(.*)$', expr)
        if m and m.group(1) in known:
            known[name] = norm(os.path.join(known[m.group(1)], m.group(2).strip('"').lstrip("/")))
    return known


def follow_sh(tree, p):
    text = strip_shell_comments(tree.read(p))
    dirs = shell_dirs(text, p)
    out = []
    for var, rest in SH_VAR_PATH.findall(text):
        if var not in dirs:
            continue
        rest = re.sub(r"\$\{?[A-Za-z_]\w*\}?", ONE, rest).replace("{", "").replace("}", "")
        rest = re.sub(ONE + "+", ONE, rest)
        target = norm(os.path.join(dirs[var], rest.lstrip("/")))
        # "$HERE/$p" names no file of its own: a loop picks it
        if ONE in target.split("/"):
            continue
        if target.startswith("..") or not tree.match(target):
            continue
        out += [target] if ONE in target else tree.match(target)
    wrappers = SH_PY_WRAPPER.findall(text)
    for m in SH_PY_MODULE.finditer(text):
        out += python_main(tree, m.group(1))
    for w in wrappers:
        for m in re.finditer(r"(?:^|[\s;&|(])" + re.escape(w) + r"\s+\"?([A-Za-z_][\w.]*)", text, re.M):
            out += python_main(tree, m.group(1))
    out += [q for q in tree_paths(tree, text) if q in tree.files]
    return out


def follow_c(tree, p):
    here = os.path.dirname(p)
    out = []
    for inc in C_INCLUDE.findall(tree.read(p)):
        t = norm(os.path.join(here, inc))
        if not t.startswith("..") and t in tree.files:
            out.append(t)
    return out


def follow_rs(tree, p):
    here = os.path.dirname(p)
    text = tree.read(p)
    out = []
    for rel in RS_INCLUDE.findall(text) + RS_PATH_ATTR.findall(text):
        t = norm(os.path.join(here, rel))
        if not t.startswith("..") and tree.has(t):
            out.append(t)
    return out


def follow_toml(tree, p):
    here = os.path.dirname(p)
    text = tree.read(p)
    out = []
    for rel in TOML_PATH.findall(text):
        t = norm(os.path.join(here, rel))
        if tree.has(t + "/Cargo.toml"):
            out.append(t + "/Cargo.toml")
        elif tree.has(t):
            out.append(t)
    for rel in TOML_BUILD.findall(text):
        t = norm(os.path.join(here, rel))
        if t in tree.files:
            out.append(t)
    if os.path.join(here, "build.rs") in tree.files:
        out.append(norm(os.path.join(here, "build.rs")))
    return out


FOLLOW = {"py": follow_py, "sh": follow_sh, "c": follow_c, "rs": follow_rs, "toml": follow_toml}


def inside(p, listed, tree=None):
    """Whether the src of listed holds p; a directory is held when the
    list holds it or a path inside it, as a cd into it finds."""
    if tree is not None and p in tree.dirs and any(l.rstrip("/").startswith(p + "/") for l in listed):
        return True
    for l in listed:
        l = l.rstrip("/")
        if "*" in l:
            rx = re.compile("^" + re.escape(l).replace(r"\*", "[^/]*") + "(/|$)")
            if rx.match(p):
                return True
        elif p == l or p.startswith(l + "/"):
            return True
    return False


def held(tree, p, listed):
    """Whether the src holds what p names: all its matches, or for a path
    a variable fills, one of them."""
    if ONE in p:
        return any(inside(q, listed, tree) for q in tree.match(p))
    return inside(p, listed, tree)


def closure(tree, unit):
    """(path, what reached it) for each path of the tree the unit's run
    reaches; a path a variable fills is followed through the matches its
    src holds."""
    start = tree_paths(tree, strip_shell_comments(unit.recipe))
    for m in SH_PY_MODULE.finditer(unit.recipe):
        start += python_main(tree, m.group(1))
    reached = {}
    todo = [(p, f"the recipe of {unit.name}") for p in start]
    while todo:
        p, why = todo.pop()
        if p in reached or p.endswith(".md"):
            continue
        reached[p] = why
        if excused(unit, p):
            continue
        if ONE in p:
            todo += [(q, why) for q in tree.match(p) if inside(q, unit.paths, tree) and q not in reached]
            continue
        k = kind(tree, p)
        if k:
            for q in FOLLOW[k](tree, p):
                if q not in reached:
                    todo.append((q, p))
    return reached


def recipe_writes(recipe):
    """The paths of the tree a recipe writes before its scripts run (the
    last word of cp and install, a redirection): present for the run
    whether the list holds them or not."""
    out = set()
    for line in recipe.splitlines():
        m = re.match(r"^\s*(?:cp|install)\s.*\s(\S+)\s*$", line)
        if m:
            out.add(m.group(1).strip('"').rstrip("/"))
        out |= {w.strip('"') for w in re.findall(r"\d?>>?\s*(\"?[^\s\"&|;)]+)", line)}
    return out


def excused(unit, p):
    return next((why for (prefix, f), why in EXCUSED.items() if unit.name.startswith(prefix) and p == f), None)


def check(root, overrides=None):
    tree = Tree(root, overrides)
    nix_dir = os.path.join(root, "tools", "nix")
    fixed, _ = src_sets(tree)
    problems = []
    count = 0
    for name in sorted(os.listdir(nix_dir)):
        if not name.endswith(".nix"):
            continue
        nix = os.path.join("tools", "nix", name)
        for unit in units(tree, nix) + userland_units(tree, nix) + fixed_set_units(tree, nix, fixed):
            count += 1
            where = f"{unit.nix}:{unit.line} {unit.name}"
            for u in unit.unknown:
                problems.append(f"{where}: its list holds {u}, which this check cannot resolve")
            for l in unit.paths:
                if not tree.match(l):
                    problems.append(f"{where}: lists {l}, which the tree does not hold")
            written = recipe_writes(unit.recipe)
            for p, why in sorted(closure(tree, unit).items()):
                if p in written:
                    continue
                if not held(tree, p, unit.paths) and not excused(unit, p):
                    shown = p.replace(ONE, "*")
                    problems.append(f"{where}: {shown} is not in its src ({why} reaches it)")
    return count, problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", default=os.path.abspath(os.path.join(os.path.dirname(__file__), "..")))
    a = ap.parse_args(argv)
    count, problems = check(a.root)
    for p in problems:
        print(f"src_closure: {p}", file=sys.stderr)
    if problems:
        print(f"src_closure: {len(problems)} file(s) outside the src of their derivation", file=sys.stderr)
        return 1
    print(f"src_closure: the {count} derivations of a path list each see what their recipe reaches")
    return 0


if __name__ == "__main__":
    sys.exit(main())

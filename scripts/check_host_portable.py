#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What make runs before it enters the flake runs on every host of the docs.

On macOS that is GNU make 3.81, bash 3.2, the BSD sed, grep, stat and date and
Python 3.9; elsewhere /bin/sh may be dash. Inside the flake every tool is the
pinned one, so this reads only the host side, found from the tree itself:

  make     Makefile and each file it includes outside the flake shell
  shell    the recipes and $(shell) of those, less what `nix develop --command`
           runs, and each script of tools/ they or a host tool name
  python   each tool make starts by $(HOST_PY), and each module of tools/ it
           imports, followed to the end

A line that must stay says why: a comment `host-ok: REASON` on it."""

import argparse
import ast
import re
import sys
import tempfile
from pathlib import Path

# (name, what matches, what to do instead). SHELL rules hold for sh and bash alike.
MAKE = (
    ("make-define", r"^define\s+\S+\s*[:?+]?=", "define NAME alone: make 3.81 reads the = as part of the name"),
    ("make-shell-assign", r"^[\w.-]+\s*!=", "VAR := $(shell ...)"),
    ("make-posix-assign", r"^[\w.-]+\s*:{2,3}=", "VAR := ..."),
    ("make-special", r"^\s*\.(ONESHELL|RECIPEPREFIX|SHELLFLAGS|EXTRA_PREREQS|WAIT|NOTINTERMEDIATE)\b", "nothing of 3.82 or later"),
    ("make-word", r"^(undefine|load|private\s+undefine)\b", "nothing of 3.82 or later"),
    ("make-function", r"\$\((file|guile|let|intcmp)\s", "nothing of 3.82 or later"),
    ("make-flag", r"\$\(MAKE\)[^;|&]*\s(-O|--output-sync|--eval|--trace|--shuffle)\b", "nothing of 3.82 or later"),
    ("make-host-in-flake", r"develop\s+--command\s+\$\(MAKE\)", "make by name: $(MAKE) is the path of the host one"),
)
SHELL = (
    ("sed-in-place", r"\bsed\s+(-[a-zA-Z]+\s+)*-(i|[a-zA-Z]*i)(\s|$)", "write to a new file and mv it: BSD sed -i wants a suffix"),
    ("sed-extended", r"\bsed\s+(-[a-zA-Z]+\s+)*-r\b", "sed -E"),
    ("grep-perl", r"\bgrep\s+(-[a-zA-Z]+\s+)*-[a-zA-Z]*P", "grep -E, or awk"),
    ("stat", r"(^|[\s;|&(`])stat\s+(-c|--format|--printf|-f)", "wc -c, or Python os.stat"),
    ("readlink", r"\breadlink\s+(-[a-zA-Z]*[fem]|--canon)", "cd DIR && pwd -P"),
    ("realpath", r"(^|[\s;|&(`])realpath\s", "cd DIR && pwd -P"),
    ("date", r"\bdate\s+(-u\s+)?(-d|--date|-I|--iso|-r)|\bdate\s[^;|&)]*%N", "date -u +FORMAT alone, or Python"),
    ("xargs", r"\bxargs\s+[^;|&]*(-r\b|--no-run-if-empty|-d\b|-a\b)", "a while read loop"),
    ("find", r"\bfind\s[^;|&]*\s-(printf|regextype|readable|writable|executable|quit)\b", "-exec, or Python"),
    ("sort", r"\bsort\s+[^;|&]*-[a-zA-Z]*(V|h)\b", "Python"),
    ("head-less", r"\b(head|tail)\s+-[nc]\s*-\d", "awk, or Python"),
    ("mktemp", r"\bmktemp\s+[^;|&)]*(--|-p\b|-t\b)", 'mktemp -d "${TMPDIR:-/tmp}/NAME.XXXXXX"'),
    ("gnu-long", r"\b(cp|mv|rm|mkdir|ln|du|df|ls|wc|cut|tr|install|chmod)\s+[^;|&]*\s--[a-z]", "the short flag of POSIX"),
    ("cp-link", r"\bcp\s+[^;|&]*(-[a-zA-Z]*[aTlu]|--reflink)", "cp -R -p, or Python shutil"),
    ("base64", r"\bbase64\s+[^;|&]*(-w|--wrap)", "base64 | tr -d '\\n'"),
    ("not-there", r"(^|[\s;|&(`])(nproc|tac|timeout|md5sum|sha256sum|sha1sum|setsid|flock|numfmt|shuf|lsblk|getent|free|ip|gsed)(\s|$|\))",
     "a tool macOS has, or Python"),
    ("proc", r"/proc/|/sys/", "a guard on uname, or Python"),
    ("bash-four", r"\b(mapfile|readarray|coproc)\b|\b(declare|local|typeset)\s+-[a-zA-Z]*[Agln]|\$\{\w+(\[[^]]*\])?(,,?|\^\^?|@[A-Za-z])\}"
     r"|&>>|\|&|\bEPOCH(SECONDS|REALTIME)\b|\bwait\s+-n|\$\{[^}]*:\s*-\d+\}|;;?&|\bshopt\s+-s\s+(globstar|lastpipe|inherit_errexit)",
     "bash 3.2 has none of it"),
)
# What bash 3.2 runs and a /bin/sh that is dash does not.
SH = (
    ("sh-test", r"(^|[\s;|&(])\[\[\s", "[ ... ] or case"),
    ("sh-equal", r"\[\s[^]]*\s==\s", "= inside [ ]"),
    ("sh-function", r"^\s*function\s+\w+", "NAME() {"),
    ("sh-array", r"^\s*\w+=\(|\$\{\w+\[", "separate words, or set --"),
    ("sh-here", r"<<<|<\(|>\(|\$'|&>", "a pipe, printf, or > FILE 2>&1"),
    ("sh-word", r"(^|[\s;|&(])(source|declare|local|pushd|popd|shopt|let|select)\s|\bread\s+-[a-zA-Z]*[pasntd]\b|\bset\s+-o\s+pipefail|\becho\s+-[ne]\b",
     "POSIX sh"),
    ("sh-expansion", r"\$\{\w+(//?|:\d)", "sed, cut or expr"),
)
PY_VERSION = (3, 9)
# Modules and names Python 3.9 has not.
PY_MODULES = {"tomllib"}
PY_NAMES = {"itertools.pairwise", "itertools.batched", "datetime.UTC", "enum.StrEnum", "contextlib.chdir",
            "hashlib.file_digest", "types.NoneType", "typing.Self", "typing.TypeAlias", "typing.ParamSpec",
            "typing.override", "sys.stdlib_module_names", "sys.orig_argv", "inspect.get_annotations", "os.process_cpu_count",
            "asyncio.TaskGroup", "asyncio.timeout", "math.cbrt", "math.exp2", "operator.call", "statistics.correlation"}
PY_KEYWORDS = {("zip", "strict"), ("map", "strict"), ("dataclass", "slots"), ("dataclass", "kw_only"), ("bisect", "key"),
               ("bisect_left", "key"), ("bisect_right", "key"), ("rglob", "case_sensitive"), ("glob", "case_sensitive"),
               ("rmtree", "onexc"), ("TemporaryDirectory", "delete"), ("ArgumentParser", "suggest_on_error"),
               ("ArgumentParser", "color"), ("add_argument", "deprecated")}
PY_METHODS = {"bit_count", "add_note", "is_junction"}
FLAKE_SIDE = re.compile(r"develop\s+--command\b.*?(?=(&&|;|\|)|$)")
OK = re.compile(r"host-ok:\s*\S")


def scan(rel, lines, *tables):
    for n, line in lines:
        if OK.search(line):
            continue
        for table in tables:
            for name, pattern, instead in table:
                if re.search(pattern, line):
                    yield f"{rel}:{n}: {name}: {line.strip()[:90]} (use {instead})"


def host_make_files(root):
    """Makefile and what it includes before it is inside the flake shell."""
    out, inside = ["Makefile"], False
    for line in (root / "Makefile").read_text(encoding="utf-8").splitlines():
        if re.match(r"ifeq\s*\(\$\(NONOS_IN_FLAKE\),\)", line):
            inside = None           # the host half of the condition
        elif inside is None and line.startswith("else"):
            inside = True
        elif line.startswith("endif"):
            inside = False
        elif line.startswith(("include ", "-include ")) and not inside:
            out += [w for w in line.split()[1:] if "$" not in w and (root / w).is_file()]
    return out


def make_lines(text):
    """(make lines, shell lines), each (number, line): a recipe and a $(shell)
    are shell, without comments of make and what runs inside the flake."""
    make, shell, joined = [], [], False
    for n, line in enumerate(text.splitlines(), 1):
        if line.startswith("#"):
            continue
        host = FLAKE_SIDE.sub("", line)
        if line.startswith("\t") or "$(shell" in line or (joined and shell and shell[-1][0] == n - 1):
            shell.append((n, host))
        make.append((n, line))
        joined = line.endswith("\\")
    return make, shell


def shell_lines(text):
    return [(n, line) for n, line in enumerate(text.splitlines(), 1) if not re.match(r"\s*#", line)]


def host_tools(root, make_text):
    return sorted(t for t in set(re.findall(r"\$\(HOST_PY\)\s+(tools/[\w./-]+)|\bsh\s+(tools/[\w./-]+)", make_text)) for t in t if t)


def is_python(path):
    return path.suffix == ".py" or b"python3" in path.read_bytes().split(b"\n", 1)[0]


def imported(root, path, tree):
    """The files of tools/ the module at `path` imports."""
    tools, here = root / "tools", path.parent
    names = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            names |= {(tools, a.name) for a in node.names}
        elif isinstance(node, ast.ImportFrom):
            base = here if node.level else tools
            for _ in range(max(node.level - 1, 0)):
                base = base.parent
            names |= {(base, ".".join(filter(None, (node.module, a.name)))) for a in node.names}
            names |= {(base, node.module or "__init__")}
    for base, name in names:
        at = base
        for part in name.split("."):
            at = at / part
            for f in (at.with_suffix(".py"), at / "__init__.py"):
                if f.is_file():
                    yield f
    if path.name != "__init__.py" and (here / "__init__.py").is_file():
        yield here / "__init__.py"


def guarded(tree):
    """The line numbers inside a try that catches OSError or more."""
    out = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Try) and any("Error" in ast.dump(h.type) if h.type else True for h in node.handlers):
            out |= set(range(node.lineno, node.handlers[0].lineno))
    return out


def python_faults(rel, text):
    try:
        tree = ast.parse(text, feature_version=PY_VERSION)
    except SyntaxError as e:
        yield e.lineno or 0, "python-syntax", f"Python 3.9 does not read it: {e.msg}"
        return
    caught, lazy = guarded(tree), "from __future__ import annotations" in text
    unions = [n for f in ast.walk(tree) for n in (
        [f.returns] if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef)) else
        [f.annotation] if isinstance(f, (ast.arg, ast.AnnAssign)) else []) if n is not None]
    for node in ast.walk(tree):
        line = getattr(node, "lineno", 0)
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            module = node.module if isinstance(node, ast.ImportFrom) and not node.level else None
            for a in node.names:
                name = f"{module}.{a.name}" if module else a.name
                if ({name, module} & PY_MODULES or name in PY_NAMES) and line not in caught:
                    yield line, "python-import", f"{name} came after Python 3.9"
        elif isinstance(node, ast.Attribute):
            name = f"{node.value.id}.{node.attr}" if isinstance(node.value, ast.Name) else ""
            if name in PY_NAMES or node.attr in PY_METHODS:
                yield line, "python-name", f"{name or node.attr} came after Python 3.9"
        elif isinstance(node, ast.Call):
            f = node.func
            called = f.attr if isinstance(f, ast.Attribute) else getattr(f, "id", "")
            for kw in node.keywords:
                if (called, kw.arg) in PY_KEYWORDS:
                    yield line, "python-keyword", f"{called}({kw.arg}=) came after Python 3.9"
        elif isinstance(node, ast.Constant) and isinstance(node.value, str) and "\n" not in node.value:
            if node.value.startswith(("/proc/", "/sys/")) and line not in caught:
                yield line, "python-proc", "only Linux has it: catch OSError, or ask os.sysconf"
    for a in [] if lazy else unions:
        if any(isinstance(n, ast.BinOp) and isinstance(n.op, ast.BitOr) for n in ast.walk(a)):
            yield a.lineno, "python-union", "X | Y in an annotation runs from Python 3.10: Optional, or none"


def check(root):
    """(faults, files read) of the host side of the tree at `root`."""
    faults, texts = [], []
    for rel in host_make_files(root):
        text = (root / rel).read_text(encoding="utf-8")
        texts.append(text)
        make, shell = make_lines(text)
        faults += scan(rel, make, MAKE)
        faults += scan(rel, shell, SHELL, SH)
    seen, todo = set(), [root / t for t in host_tools(root, "\n".join(texts))]
    while todo:
        path = todo.pop()
        if path in seen or not path.is_file():
            continue
        seen.add(path)
        rel, text = path.relative_to(root).as_posix(), path.read_text(encoding="utf-8")
        if not is_python(path):
            first = text.splitlines()[0] if text else ""
            faults += scan(rel, shell_lines(text), SHELL, () if "bash" in first else SH)
            continue
        lines = text.splitlines()
        for n, name, why in python_faults(rel, text):
            if not (n and OK.search(lines[n - 1])):
                faults.append(f"{rel}:{n}: {name}: {why}")
        try:
            tree = ast.parse(text)
        except SyntaxError:
            continue
        todo += imported(root, path, tree)
        todo += [root / "tools" / s for s in re.findall(r"[\"'/](nonos-[a-z-]+)[\"']", text)]
    return sorted(faults), sorted(p.relative_to(root).as_posix() for p in seen)


BAD = {
    "make-define": "define X =", "make-shell-assign": "X != date", "make-posix-assign": "X ::= y", "make-special": ".ONESHELL:",
    "make-word": "undefine X", "make-function": "X := $(file < y)", "make-flag": "\t$(MAKE) -O all",
    "make-host-in-flake": "\t$(NIX) develop --command $(MAKE) x",
    "sed-in-place": "\tsed -i s/a/b/ f", "sed-extended": "\tsed -r s/a/b/ f", "grep-perl": "\tgrep -oP a f", "stat": "\tstat -c %s f",
    "readlink": "\treadlink -f f", "realpath": "\trealpath f", "date": "\tdate -d @0 +%s", "xargs": "\tls | xargs -r rm",
    "find": "\tfind . -printf x", "sort": "\tls | sort -V", "head-less": "\thead -n -1 f", "mktemp": "\tmktemp -d --suffix=x",
    "gnu-long": "\tcp -R --preserve=mode a b", "cp-link": "\tcp -a a b", "base64": "\tbase64 -w0 f", "not-there": "\tnproc",
    "proc": "\tcat /proc/meminfo", "bash-four": "\tmapfile -t x < f", "sh-test": "\t[[ -f x ]]", "sh-equal": "\t[ a == b ]",
    "sh-function": "\tfunction f { :; }", "sh-array": "\tx=(a b)", "sh-here": "\tcat <<< x", "sh-word": "\tsource f",
    "sh-expansion": "\techo $${x}${y//a/b}",
}
BAD_PY = {
    "python-syntax": "match x:\n    case 1:\n        pass\n", "python-import": "import tomllib\n", "python-name": "import enum\nenum.StrEnum\n",
    "python-keyword": "zip(a, b, strict=True)\n", "python-proc": "open('/proc/meminfo')\n", "python-union": "def f(x: int | None): pass\n",
}
GOOD = ("X := $(shell uname -s)\ndefine Y\na\nendef\nall:\n\t@$(NIX) develop --command sed -i s/a/b/ f && sed -E s/a/b/ f\n"
        "\t@sh tools/run && $(HOST_PY) tools/good\n\tstat -c %s f # host-ok: a reason\n\tif [ \"$$a\" = b ]; then :; fi\n")
GOOD_PY = ("#!/usr/bin/env python3\ntry:\n    import tomllib\nexcept ImportError:\n    tomllib = None\n"
           "try:\n    open('/proc/meminfo')\nexcept OSError:\n    pass\nx = 1 | 2\n")


def fixture(make="", tool=GOOD_PY, module="", script="#!/bin/sh\nexec python3 \"$@\"\n"):
    root = Path(tempfile.mkdtemp())
    for rel, text in (("Makefile", GOOD + make + "ifeq ($(NONOS_IN_FLAKE),)\nx:\nelse\ninclude in.mk\nendif\n"),
                      ("in.mk", "all:\n\tsed -i s/a/b/ f\n"), ("tools/run", script),
                      ("tools/good", tool + "from pkg import mod\n"), ("tools/pkg/__init__.py", ""), ("tools/pkg/mod.py", module)):
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")
    return root


def self_test():
    """Each rule finds its own bad line in the Makefile, or in a tool and in a
    module it imports; a good tree has none, and what the flake runs is left out."""
    bad = [f"a good tree: {f}" for f in check(fixture())[0]]
    names = {n for t in (MAKE, SHELL, SH) for n, _, _ in t}
    bad += [f"no bad line for {n}" for n in names ^ set(BAD)]
    for name, line in BAD.items():
        if not any(f" {name}: " in f for f in check(fixture(make="y:\n" + line + "\n"))[0]):
            bad.append(f"{name} misses {line!r}")
    for name, text in BAD_PY.items():
        for where in ({"tool": "#!/usr/bin/env python3\n" + text}, {"module": text}):
            if not any(f" {name}: " in f for f in check(fixture(**where))[0]):
                bad.append(f"{name} misses {text!r} in a {list(where)[0]}")
    if not check(fixture(script="#!/bin/sh\n[[ a ]]\n"))[0] or check(fixture(script="#!/bin/bash\n[[ a ]]\n"))[0]:
        bad.append("a script is not judged by the shell its first line names")
    for line in bad:
        print(f"host-portable: self-test: {line}")
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true", help="prove that each rule finds its own bad line")
    ap.add_argument("--list", action="store_true", help="the files of the host side, one a line")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    faults, files = check(a.root)
    if a.list:
        print("\n".join(host_make_files(a.root) + files))
        return 0
    for f in faults:
        print(f"host-portable: {f}")
    if not files:
        print("host-portable: no host tool found: the reading of the Makefiles is broken")
    return 1 if faults or not files else 0


if __name__ == "__main__":
    sys.exit(main())

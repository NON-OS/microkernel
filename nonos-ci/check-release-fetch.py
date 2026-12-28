# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""Every curl in .github/workflows that fetches a GitHub release asset
retries a bounded number of times on any error: GitHub answers such a
download with a 403 now and then, and plain --retry leaves a 403 alone.
A fetch whose URL sits in a shell variable is matched by that variable's
assignment in the same run block. --selftest runs the rule on cases."""
import os, re, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
RELEASE = re.compile(r"https://github\.com/[^\s\"']+/releases/download/")
ASSIGN = re.compile(r"^\s*(\w+)=[\"']?(https://\S+)")
RETRIES = re.compile(r"--retry\s+([0-9]+)\b")


def problems(name, text):
    lines = text.splitlines()
    urls = {}
    out = []
    for n, line in enumerate(lines, 1):
        a = ASSIGN.match(line)
        if a:
            urls[a.group(1)] = a.group(2)
        if not re.search(r"(^|[\s;(|&])curl\s", line):
            continue
        cmd = line
        k = n
        while cmd.rstrip().endswith("\\") and k < len(lines):
            cmd = cmd.rstrip()[:-1] + " " + lines[k]
            k += 1
        named = [urls.get(v, "") for v in re.findall(r"\$\{?(\w+)\}?", cmd)]
        if not (RELEASE.search(cmd) or any(RELEASE.search(u) for u in named)):
            continue
        r = RETRIES.search(cmd)
        if not r or int(r.group(1)) < 1:
            out.append(f"{name}:{n}: a release download without --retry N")
        elif "--retry-all-errors" not in cmd:
            out.append(f"{name}:{n}: a release download that does not retry a 403 (--retry-all-errors)")
    return out


def tree(root):
    d = os.path.join(root, ".github/workflows")
    out = []
    for f in sorted(os.listdir(d)):
        if f.endswith((".yml", ".yaml")):
            out += problems(".github/workflows/" + f, open(os.path.join(d, f)).read())
    return out


CASES = [
    ("url=https://github.com/a/b/releases/download/v1/x.tgz\ncurl -fsSL -o x \"$url\"\n", 1),
    ("curl --retry 5 -fsSL https://github.com/a/b/releases/download/v1/x\n", 1),
    ("curl --retry 0 --retry-all-errors https://github.com/a/b/releases/download/v1/x\n", 1),
    ("curl -fsSL -o x \\\n  https://github.com/a/b/releases/download/v1/x\n", 1),
    ("curl --retry 5 --retry-all-errors -fsSL \\\n  https://github.com/a/b/releases/download/v1/x\n", 0),
    ("url=https://github.com/a/b/releases/download/v1/x\ncurl --retry 5 --retry-all-errors -o x \"${url}\"\n", 0),
    ("curl -fsS http://localhost:1/\ncurl -fsSL https://example.org/x\n", 0),
]


def selftest():
    bad = 0
    for i, (text, want) in enumerate(CASES):
        got = len(problems(f"case{i}", text))
        if got != want:
            print(f"case {i}: {got} problem(s), wanted {want}", file=sys.stderr)
            bad += 1
    for text, want in ((CASES[0][0], 1), (CASES[-1][0], 0)):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, ".github/workflows"))
            open(os.path.join(d, ".github/workflows/w.yml"), "w").write(text)
            if verdict(d, quiet=True) != want:
                print(f"a tree with {1 - want} problem(s) gave the wrong verdict", file=sys.stderr)
                bad += 1
    return bad


def verdict(root, quiet=False):
    out = tree(root)
    for p in out if not quiet else ():
        print(p, file=sys.stderr)
    return 1 if out else 0


def main(argv):
    if selftest():
        return 1
    if "--selftest" in argv:
        return 0
    return verdict(os.path.dirname(HERE))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

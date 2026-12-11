# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Generate docs/reference/ from its sources, or check that it matches.

  python3 tools/doc_ref/doc_ref.py            write every page
  python3 tools/doc_ref/doc_ref.py --check    fail when a page differs, is
                                              missing, or is not generated
"""
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pages  # noqa: E402

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip() or "."
OUT = "docs/reference"


def main(argv):
    want = pages.render(ROOT)
    out = os.path.join(ROOT, OUT)
    have = {n for n in os.listdir(out) if n.endswith(".md")} if os.path.isdir(out) else set()
    if argv[:1] == ["--check"]:
        bad = [f"{OUT}/{n}: not generated; remove it" for n in sorted(have - set(want))]
        for name, text in sorted(want.items()):
            path = os.path.join(out, name)
            if not os.path.exists(path):
                bad.append(f"{OUT}/{name}: missing")
            elif open(path, encoding="utf-8").read() != text:
                bad.append(f"{OUT}/{name}: differs from its source")
        with open(os.path.join(ROOT, "docs/nav.json"), encoding="utf-8") as f:
            listed = {g for g in json.load(f)["generated"] if g.startswith("reference/")}
        if listed != {f"reference/{n}" for n in want}:
            bad.append("docs/nav.json: generated does not list exactly the reference pages")
        for line in bad:
            print(line)
        print(f"doc_ref: FAIL, {len(bad)} pages; run python3 tools/doc_ref/doc_ref.py" if bad
              else f"doc_ref: {len(want)} pages match their sources")
        return 1 if bad else 0
    if argv:
        print(__doc__.strip())
        return 2
    os.makedirs(out, exist_ok=True)
    for name in sorted(have - set(want)):
        os.remove(os.path.join(out, name))
    for name, text in want.items():
        with open(os.path.join(out, name), "w", encoding="utf-8") as f:
            f.write(text)
    print(f"doc_ref: wrote {len(want)} pages to {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

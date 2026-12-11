import argparse
import re
import sys

HEAD = re.compile(r"^(#{1,6}) (.*)$")


def slugify(title):
    s = "".join(ch for ch in title.lower() if ch.isalnum() or ch in " -_")
    return s.replace(" ", "-")


def main(argv=None):
    p = argparse.ArgumentParser(prog="mdtoc")
    p.add_argument("file")
    p.add_argument("--max-depth", type=int, default=6, choices=range(1, 7))
    a = p.parse_args(argv)
    try:
        with open(a.file, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except OSError as e:
        print(f"mdtoc: {a.file}: {e.strerror}", file=sys.stderr)
        return 1
    seen = {}
    fenced = False
    for line in lines:
        if line.startswith("```"):
            fenced = not fenced
            continue
        if fenced:
            continue
        m = HEAD.match(line)
        if not m:
            continue
        level = len(m.group(1))
        title = m.group(2).strip()
        base = slugify(title)
        n = seen.get(base, 0)
        seen[base] = n + 1
        slug = base if n == 0 else f"{base}-{n}"
        if level <= a.max_depth:
            print("  " * (level - 1) + f"- [{title}](#{slug})")
    return 0


if __name__ == "__main__":
    sys.exit(main())

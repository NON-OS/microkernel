import argparse
import re
import sys


def main(argv=None):
    p = argparse.ArgumentParser(prog="minigrep")
    p.add_argument("-i", action="store_true")
    p.add_argument("-n", action="store_true")
    p.add_argument("pattern")
    p.add_argument("file")
    a = p.parse_args(argv)
    try:
        rx = re.compile(a.pattern, re.IGNORECASE if a.i else 0)
    except re.error as e:
        print(f"minigrep: bad pattern: {e}", file=sys.stderr)
        return 2
    try:
        with open(a.file, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except OSError as e:
        print(f"minigrep: {a.file}: {e.strerror}", file=sys.stderr)
        return 2
    found = False
    for i, line in enumerate(lines, 1):
        if rx.search(line):
            found = True
            print(f"{i}:{line}" if a.n else line)
    return 0 if found else 1


if __name__ == "__main__":
    sys.exit(main())

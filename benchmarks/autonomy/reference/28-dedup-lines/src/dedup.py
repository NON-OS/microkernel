import argparse
import sys


def main(argv=None):
    p = argparse.ArgumentParser(prog="dedup")
    p.add_argument("file")
    p.add_argument("-i", action="store_true")
    p.add_argument("-c", action="store_true")
    p.add_argument("-o")
    a = p.parse_args(argv)
    try:
        with open(a.file, encoding="utf-8", newline="") as fh:
            lines = fh.read().splitlines()
    except OSError as e:
        print(f"dedup: {a.file}: {e.strerror}", file=sys.stderr)
        return 1
    order = []
    counts = {}
    first = {}
    for line in lines:
        key = line.casefold() if a.i else line
        if key not in counts:
            order.append(key)
            first[key] = line
            counts[key] = 0
        counts[key] += 1
    out = "".join(
        (f"{counts[k]}\t" if a.c else "") + first[k] + "\n" for k in order)
    if a.o:
        with open(a.o, "w", encoding="utf-8", newline="") as fh:
            fh.write(out)
    else:
        sys.stdout.write(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())

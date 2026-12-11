import argparse
import sys


def main(argv=None):
    p = argparse.ArgumentParser(prog="pywc")
    p.add_argument("-l", action="store_true")
    p.add_argument("-w", action="store_true")
    p.add_argument("-c", action="store_true")
    p.add_argument("files", nargs="+")
    a = p.parse_args(argv)
    sel = [a.l, a.w, a.c]
    if not any(sel):
        sel = [True, True, True]
    total = [0, 0, 0]
    rc = 0

    def emit(counts, label):
        parts = [str(n) for n, s in zip(counts, sel) if s]
        print(" ".join(parts) + " " + label)

    for path in a.files:
        try:
            with open(path, "rb") as f:
                data = f.read()
        except OSError:
            print(f"pywc: {path}: No such file", file=sys.stderr)
            rc = 1
            continue
        counts = [data.count(b"\n"), len(data.split()), len(data)]
        total = [x + y for x, y in zip(total, counts)]
        emit(counts, path)
    if len(a.files) > 1:
        emit(total, "total")
    return rc


if __name__ == "__main__":
    sys.exit(main())

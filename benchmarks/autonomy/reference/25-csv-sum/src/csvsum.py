import argparse
import csv
import sys


def main(argv=None):
    p = argparse.ArgumentParser(prog="csvsum")
    p.add_argument("file")
    p.add_argument("column")
    p.add_argument("--delimiter", default=",")
    a = p.parse_args(argv)
    with open(a.file, newline="") as fh:
        rows = csv.reader(fh, delimiter=a.delimiter)
        header = next(rows, [])
        if a.column not in header:
            print(f"error: no column {a.column}", file=sys.stderr)
            return 1
        idx = header.index(a.column)
        total = 0.0
        for n, row in enumerate(rows, 1):
            cell = row[idx] if idx < len(row) else ""
            if not cell.strip():
                continue
            try:
                total += float(cell.strip())
            except ValueError:
                print(f"error: row {n}: bad value '{cell}'", file=sys.stderr)
                return 1
    print(f"{total:.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

import csv
import io


def column_stats(text, column):
    rows = list(csv.reader(io.StringIO(text)))
    if not rows:
        raise ValueError("no header")
    header = rows[0]
    if column not in header:
        raise KeyError(column)
    idx = header.index(column)
    values = []
    for lineno, row in enumerate(rows[1:], start=2):
        if idx >= len(row):
            continue
        cell = row[idx].strip()
        if not cell:
            continue
        try:
            values.append(float(cell))
        except ValueError:
            raise ValueError("line %d: not a number: %r" % (lineno, cell)) from None
    if not values:
        raise ValueError("column %r has no values" % column)
    total = sum(values)
    return {
        "count": len(values),
        "min": min(values),
        "max": max(values),
        "mean": total / len(values),
        "sum": total,
    }

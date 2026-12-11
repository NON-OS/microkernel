import sys

LENGTH = {"m": 1.0, "km": 1000.0, "cm": 0.01, "mm": 0.001,
          "mi": 1609.344, "ft": 0.3048, "in": 0.0254}
MASS = {"kg": 1.0, "g": 0.001, "lb": 0.45359237, "oz": 0.028349523125}
TEMP = {"C", "F", "K"}


def kind(u):
    if u in LENGTH:
        return "length"
    if u in MASS:
        return "mass"
    if u in TEMP:
        return "temp"
    return None


def to_c(v, u):
    return v if u == "C" else (v - 273.15 if u == "K" else (v - 32) * 5 / 9)


def from_c(c, u):
    return c if u == "C" else (c + 273.15 if u == "K" else c * 9 / 5 + 32)


def convert(v, a, b):
    k = kind(a)
    if k == "length":
        return v * LENGTH[a] / LENGTH[b]
    if k == "mass":
        return v * MASS[a] / MASS[b]
    return from_c(to_c(v, a), b)


def fmt(x):
    s = f"{x:.4f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def fail(msg):
    print(f"error: {msg}", file=sys.stderr)
    return 2


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 3:
        return fail("usage: unitconv VALUE FROM TO")
    val, a, b = argv
    try:
        v = float(val)
    except ValueError:
        return fail(f"not a number: {val}")
    for u in (a, b):
        if kind(u) is None:
            return fail(f"unknown unit: {u}")
    if kind(a) != kind(b):
        return fail(f"cannot convert {a} to {b}")
    print(f"{fmt(convert(v, a, b))} {b}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

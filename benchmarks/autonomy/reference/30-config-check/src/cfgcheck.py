import sys


def check_type(t, v):
    try:
        if t == "int":
            int(v)
        elif t == "float":
            float(v)
        elif t == "bool":
            return v in ("true", "false")
        return True
    except ValueError:
        return False


def read(path):
    with open(path) as fh:
        return fh.read().splitlines()


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 2:
        print("error: usage: cfgcheck CONFIG SCHEMA", file=sys.stderr)
        return 2
    try:
        cfg_lines = read(argv[0])
        schema_lines = read(argv[1])
    except OSError as e:
        print(f"error: {e.filename}: {e.strerror}", file=sys.stderr)
        return 2
    schema = {}
    for line in schema_lines:
        parts = line.split()
        if not parts:
            continue
        schema[parts[0]] = (parts[1], len(parts) > 2 and parts[2] == "required")
    errors = []
    seen = set()
    for n, line in enumerate(cfg_lines, 1):
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        if "=" not in s:
            errors.append(f"line {n}: malformed")
            continue
        k, v = s.split("=", 1)
        k, v = k.strip(), v.strip()
        if not k:
            errors.append(f"line {n}: malformed")
        elif k not in schema:
            errors.append(f"line {n}: unknown key {k}")
        elif k in seen:
            errors.append(f"line {n}: duplicate key {k}")
        else:
            seen.add(k)
            if not check_type(schema[k][0], v):
                errors.append(f"line {n}: {k}: expected {schema[k][0]}")
    for k, (_, req) in schema.items():
        if req and k not in seen:
            errors.append(f"missing required key {k}")
    if errors:
        print("\n".join(errors))
        return 1
    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())

_MISSING = object()


def _split(path):
    if not isinstance(path, str) or path == "":
        raise ValueError("empty path")
    parts = path.split(".")
    if any(p == "" for p in parts):
        raise ValueError("empty path segment")
    return parts


def get_path(data, path, default=None):
    parts = _split(path)
    cur = data
    for p in parts:
        if isinstance(cur, dict):
            if p not in cur:
                return default
            cur = cur[p]
        elif isinstance(cur, list):
            if not (p.isascii() and p.isdigit()):
                return default
            i = int(p)
            if i >= len(cur):
                return default
            cur = cur[i]
        else:
            return default
    return cur


def set_path(data, path, value):
    parts = _split(path)
    cur = data
    for p in parts[:-1]:
        if not isinstance(cur, dict):
            raise TypeError("intermediate value is not a dict")
        if p not in cur:
            cur[p] = {}
        cur = cur[p]
    if not isinstance(cur, dict):
        raise TypeError("container is not a dict")
    cur[parts[-1]] = value

_ABSENT = object()


def query(events, type=None, since=None, until=None, where=None):
    out = []
    for e in events:
        if type is not None and e.get("type") != type:
            continue
        if since is not None and e["ts"] < since:
            continue
        if until is not None and e["ts"] >= until:
            continue
        if where and any(e.get(k, _ABSENT) != v for k, v in where.items()):
            continue
        out.append(e)
    return out


def count_by(events, field):
    counts = {}
    for e in events:
        if field in e:
            counts[e[field]] = counts.get(e[field], 0) + 1
    return counts

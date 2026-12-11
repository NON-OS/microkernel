class PatternError(ValueError):
    pass


def _strip_anchors(pattern):
    start = pattern.startswith("^")
    if start:
        pattern = pattern[1:]
    end = pattern.endswith("$")
    if end:
        pattern = pattern[:-1]
    return pattern, start, end


def compile(pattern):
    body, _, _ = _strip_anchors(pattern)
    out = []
    for c in body:
        if c == "*":
            if not out or out[-1][2]:
                raise PatternError("misplaced *")
            kind, ch, _ = out[-1]
            out[-1] = (kind, ch, True)
        elif c == ".":
            out.append(("any", None, False))
        else:
            out.append(("lit", c, False))
    return out

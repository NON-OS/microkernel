class CronError(ValueError):
    pass


def _int(s, lo, hi):
    if not s.isdigit():
        raise CronError("bad number %r" % s)
    v = int(s)
    if not lo <= v <= hi:
        raise CronError("%d out of range %d-%d" % (v, lo, hi))
    return v


def parse_field(text, lo, hi):
    out = set()
    for part in text.split(","):
        step = 1
        if "/" in part:
            part, step_s = part.split("/", 1)
            if not step_s.isdigit() or int(step_s) < 1:
                raise CronError("bad step %r" % step_s)
            step = int(step_s)
        if part == "*":
            a, b = lo, hi
        elif "-" in part:
            a_s, b_s = part.split("-", 1)
            a, b = _int(a_s, lo, hi), _int(b_s, lo, hi)
            if a > b:
                raise CronError("reversed range")
        else:
            a = b = _int(part, lo, hi)
            if step != 1:
                b = hi
        out.update(range(a, b + 1, step))
    return sorted(out)

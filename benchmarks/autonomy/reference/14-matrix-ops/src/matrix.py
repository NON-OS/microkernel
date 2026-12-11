class ShapeError(ValueError):
    pass


def _check(m):
    if not isinstance(m, list) or not m:
        raise ShapeError("matrix must be a non-empty list of rows")
    width = None
    for row in m:
        if not isinstance(row, list) or not row:
            raise ShapeError("rows must be non-empty lists")
        if width is None:
            width = len(row)
        elif len(row) != width:
            raise ShapeError("ragged matrix")
    return len(m), width


def shape(m):
    return _check(m)


def transpose(m):
    r, c = _check(m)
    return [[m[i][j] for i in range(r)] for j in range(c)]


def add(a, b):
    sa, sb = _check(a), _check(b)
    if sa != sb:
        raise ShapeError("shape mismatch: %r vs %r" % (sa, sb))
    return [[x + y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]


def multiply(a, b):
    (ra, ca), (rb, cb) = _check(a), _check(b)
    if ca != rb:
        raise ShapeError("cannot multiply %dx%d by %dx%d" % (ra, ca, rb, cb))
    return [[sum(a[i][k] * b[k][j] for k in range(ca)) for j in range(cb)] for i in range(ra)]

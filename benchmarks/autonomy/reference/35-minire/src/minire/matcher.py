from .compiler import compile, _strip_anchors


def _ok(tok, c):
    return tok[0] == "any" or tok[1] == c


def _match_here(toks, text, pos, anchored_end):
    """Return the end of the longest match of toks at text[pos:], or -1."""
    if not toks:
        if anchored_end and pos != len(text):
            return -1
        return pos
    tok = toks[0]
    if tok[2]:
        n = pos
        while n < len(text) and _ok(tok, text[n]):
            n += 1
        while n >= pos:
            r = _match_here(toks[1:], text, n, anchored_end)
            if r >= 0:
                return r
            n -= 1
        return -1
    if pos < len(text) and _ok(tok, text[pos]):
        return _match_here(toks[1:], text, pos + 1, anchored_end)
    return -1


def find(pattern, text):
    toks = compile(pattern)
    _, start_anchor, end_anchor = _strip_anchors(pattern)
    starts = [0] if start_anchor else range(len(text) + 1)
    for s in starts:
        e = _match_here(toks, text, s, end_anchor)
        if e >= 0:
            return (s, e)
    return None


def search(pattern, text):
    return find(pattern, text) is not None

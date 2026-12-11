def encode(s):
    out = []
    i = 0
    while i < len(s):
        j = i
        while j < len(s) and s[j] == s[i]:
            j += 1
        out.append("%d%s" % (j - i, s[i]))
        i = j
    return "".join(out)


def decode(s):
    out = []
    count = ""
    for c in s:
        if c.isdigit():
            count += c
        else:
            if not count:
                raise ValueError("character without count: %r" % c)
            out.append(c * int(count))
            count = ""
    if count:
        raise ValueError("count without character")
    return "".join(out)

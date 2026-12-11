class CalcError(ValueError):
    pass


def tokenize(text):
    tokens = []
    i = 0
    while i < len(text):
        c = text[i]
        if c.isspace():
            i += 1
        elif c in "+-*/()":
            tokens.append(c)
            i += 1
        elif c.isdigit() or c == ".":
            j = i
            dots = 0
            while j < len(text) and (text[j].isdigit() or text[j] == "."):
                dots += text[j] == "."
                j += 1
            num = text[i:j]
            if dots > 1 or num == ".":
                raise CalcError("bad number %r" % num)
            tokens.append(num)
            i = j
        else:
            raise CalcError("unexpected character %r" % c)
    return tokens

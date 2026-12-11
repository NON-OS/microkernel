class TokenizeError(ValueError):
    def __init__(self, message, position):
        super().__init__(message)
        self.position = position


_SINGLE = {"+": "OP", "-": "OP", "*": "OP", "/": "OP", "(": "LPAREN", ")": "RPAREN"}


def tokenize(text):
    tokens = []
    i, n = 0, len(text)
    while i < n:
        ch = text[i]
        if ch in " \t\n\r":
            i += 1
        elif ch in _SINGLE:
            tokens.append((_SINGLE[ch], ch))
            i += 1
        elif ch.isdigit() and ch.isascii():
            j = i
            while j < n and text[j].isascii() and text[j].isdigit():
                j += 1
            if j + 1 < n and text[j] == "." and text[j + 1].isascii() and text[j + 1].isdigit():
                j += 1
                while j < n and text[j].isascii() and text[j].isdigit():
                    j += 1
                tokens.append(("NUM", float(text[i:j])))
            else:
                tokens.append(("NUM", int(text[i:j])))
            i = j
        else:
            raise TokenizeError("unexpected character %r at %d" % (ch, i), i)
    return tokens

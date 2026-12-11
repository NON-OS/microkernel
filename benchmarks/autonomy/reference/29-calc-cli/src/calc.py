import re
import sys

TOKEN = re.compile(r"\s*(?:(\d+(?:\.\d+)?)|(.))")


class Invalid(Exception):
    pass


def tokenize(s):
    toks = []
    pos = 0
    s = s.rstrip()
    while pos < len(s):
        m = TOKEN.match(s, pos)
        num, op = m.group(1), m.group(2)
        if num is not None:
            toks.append(("num", float(num)))
        elif op in "+-*/()":
            toks.append(("op", op))
        else:
            raise Invalid()
        pos = m.end()
    return toks


class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.i = 0

    def peek(self):
        return self.toks[self.i] if self.i < len(self.toks) else (None, None)

    def take(self):
        t = self.peek()
        if t[0] is None:
            raise Invalid()
        self.i += 1
        return t

    def expr(self):
        v = self.term()
        while self.peek() in (("op", "+"), ("op", "-")):
            op = self.take()[1]
            r = self.term()
            v = v + r if op == "+" else v - r
        return v

    def term(self):
        v = self.unary()
        while self.peek() in (("op", "*"), ("op", "/")):
            op = self.take()[1]
            r = self.unary()
            if op == "*":
                v = v * r
            else:
                if r == 0:
                    raise ZeroDivisionError()
                v = v / r
        return v

    def unary(self):
        if self.peek() in (("op", "-"), ("op", "+")):
            op = self.take()[1]
            v = self.unary()
            return -v if op == "-" else v
        return self.atom()

    def atom(self):
        kind, val = self.take()
        if kind == "num":
            return val
        if val == "(":
            v = self.expr()
            if self.take() != ("op", ")"):
                raise Invalid()
            return v
        raise Invalid()


def evaluate(s):
    p = Parser(tokenize(s))
    v = p.expr()
    if p.i != len(p.toks):
        raise Invalid()
    return v


def fmt(x):
    x = round(x, 10)
    if x == int(x):
        return str(int(x))
    return repr(x)


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    try:
        if len(argv) != 1:
            raise Invalid()
        print(fmt(evaluate(argv[0])))
    except ZeroDivisionError:
        print("error: division by zero", file=sys.stderr)
        return 2
    except Invalid:
        print("error: invalid expression", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

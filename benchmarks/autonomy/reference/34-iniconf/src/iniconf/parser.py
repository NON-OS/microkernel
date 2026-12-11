from .config import Config


class ParseError(ValueError):
    def __init__(self, msg, lineno):
        super().__init__("line %d: %s" % (lineno, msg))
        self.lineno = lineno


def parse(text):
    cfg = Config()
    section = None
    for n, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line[0] in ";#":
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1].strip()
            cfg._add_section(section)
        elif "=" in line:
            if section is None:
                raise ParseError("key outside section", n)
            key, value = line.split("=", 1)
            cfg._set(section, key.strip().lower(), value.strip())
        else:
            raise ParseError("cannot parse %r" % line, n)
    return cfg

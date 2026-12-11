import json
import os


class CorruptLog(ValueError):
    def __init__(self, msg, lineno):
        super().__init__("line %d: %s" % (lineno, msg))
        self.lineno = lineno


class EventLog:
    def __init__(self, path):
        self.path = path

    def append(self, event):
        if (not isinstance(event, dict)
                or not isinstance(event.get("ts"), int) or isinstance(event.get("ts"), bool)
                or not isinstance(event.get("type"), str)):
            raise ValueError("event needs int ts and str type")
        line = json.dumps(event, sort_keys=True) + "\n"
        with open(self.path, "a") as f:
            f.write(line)

    def read(self):
        if not os.path.exists(self.path):
            return []
        out = []
        with open(self.path) as f:
            for n, line in enumerate(f, 1):
                if not line.strip():
                    continue
                try:
                    obj = json.loads(line)
                except ValueError:
                    raise CorruptLog("invalid JSON", n) from None
                if not isinstance(obj, dict):
                    raise CorruptLog("not an object", n)
                out.append(obj)
        return out

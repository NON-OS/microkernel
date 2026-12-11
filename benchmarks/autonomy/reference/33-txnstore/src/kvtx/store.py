from .errors import NoTransaction

_MISSING = object()


class Store:
    def __init__(self):
        self._data = {}
        self._undo = []  # one dict per open transaction: key -> original value

    def _remember(self, key):
        if self._undo and key not in self._undo[-1]:
            self._undo[-1][key] = self._data.get(key, _MISSING)

    def set(self, key, value):
        self._remember(key)
        self._data[key] = value

    def get(self, key):
        return self._data.get(key)

    def delete(self, key):
        self._remember(key)
        self._data.pop(key, None)

    def count(self, value):
        return sum(1 for v in self._data.values() if v == value)

    def begin(self):
        self._undo.append({})

    def depth(self):
        return len(self._undo)

    def rollback(self):
        if not self._undo:
            raise NoTransaction("no transaction")
        for key, old in self._undo.pop().items():
            if old is _MISSING:
                self._data.pop(key, None)
            else:
                self._data[key] = old

    def commit(self):
        if not self._undo:
            raise NoTransaction("no transaction")
        top = self._undo.pop()
        if self._undo:
            parent = self._undo[-1]
            for key, old in top.items():
                parent.setdefault(key, old)

_NONE = object()
_TRUE = {"true", "yes", "on", "1"}
_FALSE = {"false", "no", "off", "0"}


class Config:
    def __init__(self):
        self._sections = {}

    def _add_section(self, name):
        self._sections.setdefault(name, {})

    def _set(self, section, key, value):
        self._sections[section][key] = value

    def sections(self):
        return list(self._sections)

    def get(self, section, key, default=_NONE):
        try:
            return self._sections[section][key.lower()]
        except KeyError:
            if default is _NONE:
                raise KeyError((section, key))
            return default

    def _typed(self, section, key, default, conv):
        raw = self.get(section, key, default=_NONE if default is _NONE else _MISS)
        if raw is _MISS:
            return default
        return conv(raw)

    def get_int(self, section, key, default=_NONE):
        return self._typed(section, key, default, int)

    def get_bool(self, section, key, default=_NONE):
        def conv(s):
            low = s.lower()
            if low in _TRUE:
                return True
            if low in _FALSE:
                return False
            raise ValueError("not a boolean: %r" % s)
        return self._typed(section, key, default, conv)

    def get_list(self, section, key, default=_NONE):
        return self._typed(section, key, default,
                           lambda s: [p.strip() for p in s.split(",") if p.strip()])


_MISS = object()

class Room:
    def __init__(self, name, items, exits, end):
        self.name = name
        self.items = list(items)
        self.exits = exits  # dir -> (target, needs or None)
        self.end = end


class World:
    def __init__(self, rooms):
        self.rooms = rooms

    @classmethod
    def from_dict(cls, d):
        rooms = {}
        for name, spec in d.items():
            exits = {}
            for direction, target in spec.get("exits", {}).items():
                if isinstance(target, dict):
                    to, needs = target["to"], target.get("needs")
                else:
                    to, needs = target, None
                if to not in d:
                    raise ValueError("exit %s from %s to unknown room %s" % (direction, name, to))
                exits[direction.lower()] = (to, needs)
            rooms[name] = Room(name, spec.get("items", []), exits, bool(spec.get("end", False)))
        return cls(rooms)

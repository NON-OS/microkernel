def _join(xs):
    return ", ".join(sorted(xs)) if xs else "none"


class Game:
    def __init__(self, world, start):
        self.world = world
        self.room = start
        self._inv = []
        self.over = False

    @property
    def inventory(self):
        return sorted(self._inv)

    def _here(self):
        return self.world.rooms[self.room]

    def handle(self, command):
        if self.over:
            return "Game over."
        words = command.lower().split()
        if not words:
            return "Unknown command."
        verb, args = words[0], words[1:]
        here = self._here()
        if verb == "look" and not args:
            return "%s: exits %s; items %s" % (self.room, _join(here.exits), _join(here.items))
        if verb == "inventory" and not args:
            return "You carry: " + ", ".join(self.inventory) if self._inv else "You carry nothing."
        if len(args) != 1:
            return "Unknown command."
        arg = args[0]
        if verb == "go":
            if arg not in here.exits:
                return "You can't go that way."
            to, needs = here.exits[arg]
            if needs and needs not in self._inv:
                return "The way is locked."
            self.room = to
            if self._here().end:
                self.over = True
            return "You enter %s." % to
        if verb == "take":
            if arg not in here.items:
                return "No %s here." % arg
            here.items.remove(arg)
            self._inv.append(arg)
            return "Taken %s." % arg
        if verb == "drop":
            if arg not in self._inv:
                return "You don't have %s." % arg
            self._inv.remove(arg)
            here.items.append(arg)
            return "Dropped %s." % arg
        return "Unknown command."

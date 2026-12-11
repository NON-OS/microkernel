assert(_soft and _port and _nomsg and debug == nil and T == nil)
-- Loaded through string.dump with its debug information: the line is known.
assert(require("debug").getinfo(1, "l").currentline == 3)
return 7

-- Loaded through string.dump without debug information: no line is known.
local line = require("debug").getinfo(1, "l").currentline
assert(line == -1, "the file kept its lines: " .. line)

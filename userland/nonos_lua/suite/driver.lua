-- NONOS Operating System
-- Copyright (C) 2026 NONOS Contributors
-- SPDX-License-Identifier: AGPL-3.0-or-later
--
-- One file of the Lua test suite, run as all.lua runs it for user tests
-- (_U): the long and the non-portable tests off, no internal tests, the
-- global debug cleared, the C locale, tracegc started, and the file loaded
-- plain or through string.dump, stripped or not, as all.lua does for it.
-- The lua-test runner (runner.c) calls this in a new Lua state for each
-- file, with the name, the way to load it and the value it must return.
local name, how, want = ...

_soft = true
_port = true
_nomsg = true
debug = nil
T = nil

assert(os.setlocale("C"))
print(string.format("random seeds: %d, %d", math.randomseed()))
require("tracegc").start()

local f = assert(loadfile(name))
if how ~= "plain" then
  f = assert(load(string.dump(f, how == "strip")))
end
local got = f()

if want == "deep" then
  -- calls.lua returns its global function `deep`.
  assert(got == deep and deep, name .. " did not return deep")
elseif want ~= "-" then
  assert(got == math.tointeger(want),
         name .. " returned " .. tostring(got) .. ", not " .. want)
end
-- No file of the suite may define the global debug (all.lua holds this
-- at its end).
assert(debug == nil, name .. " defined the global debug")

%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The NONOS shell exports no variable unless told to, so erlang-test
%% starts without HOME, which a Linux login always sets. Cases that build
%% a path from os:getenv("HOME") (filename_SUITE t_basedir_xdg) would then
%% hold the atom false against what filename:basedir finds through the
%% -home of the emulator. runner.c passes that -home, so it stands in.
-module(erlang_test_home).
-export([fill/0]).

fill() ->
    case {os:getenv("HOME"), init:get_argument(home)} of
        {false, {ok, [[Home] | _]}} -> os:putenv("HOME", Home);
        _ -> true
    end.

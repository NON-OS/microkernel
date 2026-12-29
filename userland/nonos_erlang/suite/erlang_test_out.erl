%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% Where what the cases print goes: output.log in the work directory, on
%% the machine, never the console. The console carries the records alone
%% (erlang_test_records), which keep to the share of the serial console the
%% kernel gives each program; the crash and supervisor reports OTP writes
%% through logger came in bursts of tens of kilobytes, spent that share,
%% and the record after them was not echoed. The default handler of logger
%% writes to the file, and the group leader of each case (erlang_test_sink)
%% appends to it.
-module(erlang_test_out).
-export([start/0, path/0]).

-define(KEY, erlang_test_output).

%% Send the default handler of logger to output.log of the working
%% directory, kept for the sinks of the cases.
start() ->
    {ok, Work} = file:get_cwd(),
    Path = filename:join(Work, "output.log"),
    persistent_term:put(?KEY, Path),
    _ = logger:remove_handler(default),
    ok = logger:add_handler(default, logger_std_h, #{config => #{file => Path}}),
    Path.

%% The file, or none before start.
path() ->
    persistent_term:get(?KEY, none).

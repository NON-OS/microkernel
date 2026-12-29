%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The records of the erlang-test runner, one line each, written to the
%% device `user`, the standard output of the emulator, whatever group
%% leader a case set: what a case prints goes to a sink of its own
%% (erlang_test_sink), so the records are the whole output of a run. Every
%% record starts on a line of its own, as the records of the other runners
%% do (userland/nonos_lua/suite/records.h). They keep to the pace of the
%% serial console (erlang_test_pace), so none is dropped there; every record
%% is written by the process of the runner, which holds the pace.
-module(erlang_test_records).
-export([record/2, verdict/3, line/1]).

record(Format, Args) ->
    Text = unicode:characters_to_binary(["\n", io_lib:format(Format, Args), "\n"]),
    Pace = case get(erlang_test_pace) of undefined -> erlang_test_pace:new(); P -> P end,
    {Wait, Next} = erlang_test_pace:take(byte_size(Text), erlang:monotonic_time(millisecond), Pace),
    erlang_test_pace:wait(Wait),
    put(erlang_test_pace, Next),
    io:put_chars(user, Text).

verdict(pass, Name, _Why) -> record("PASS ~ts", [Name]);
verdict(skip, Name, Why) -> record("SKIP ~ts: ~ts", [Name, line(Why)]);
verdict(fail, Name, Why) -> record("FAIL ~ts (~ts)", [Name, line(Why)]);
verdict(timeout, Name, Why) -> record("TIMEOUT ~ts (~ts)", [Name, line(Why)]).

%% A reason on one line, at most 160 characters, with the work directory
%% named WORK, so a reason reads the same wherever the run is.
line(Why) ->
    Flat = case io_lib:deep_char_list(Why) of
               true -> Why;
               false -> io_lib:format("~0tp", [Why])
           end,
    One = [case C of $\n -> $\s; $\r -> $\s; _ -> C end || C <- lists:flatten(Flat)],
    string:slice(unwork(One), 0, 160).

unwork(Text) ->
    case file:get_cwd() of
        {ok, Work} -> lists:flatten(string:replace(Text, Work, "WORK", all));
        {error, _} -> Text
    end.

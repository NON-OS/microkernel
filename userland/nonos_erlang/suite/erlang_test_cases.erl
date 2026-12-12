%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The case list, cases.txt (tools/nonos_erlang/select.py writes it): a
%% line `run NAME` for a case to run, `skip NAME: WHY` for one left out,
%% with its reason, `#` for a comment. NAME is SUITE/CASE, or
%% SUITE/GROUP/.../CASE for a case inside groups, with no space or colon. Read as a tuple of
%% {NAME, run | WHY}, one element a line in the order of the file.
-module(erlang_test_cases).
-export([read/1, name/1]).

read(File) ->
    case file:read_file(File) of
        {ok, Text} -> lines(string:split(unicode:characters_to_list(Text), "\n", all), []);
        {error, Why} -> {error, file:format_error(Why)}
    end.

lines([], []) -> {error, "no case"};
lines([], Acc) -> {ok, list_to_tuple(lists:reverse(Acc))};
lines(["" | Rest], Acc) -> lines(Rest, Acc);
lines([[$# | _] | Rest], Acc) -> lines(Rest, Acc);
lines(["run " ++ Name | Rest], Acc) ->
    case name(Name) of
        {ok, _} -> lines(Rest, [{Name, run} | Acc]);
        error -> {error, "not a case: " ++ Name}
    end;
lines(["skip " ++ Line | Rest], Acc) ->
    case string:split(Line, ": ") of
        [Name, Why] when Why =/= "" ->
            case name(Name) of
                {ok, _} -> lines(Rest, [{Name, Why} | Acc]);
                error -> {error, "not a case: " ++ Name}
            end;
        _ -> {error, "a skip with no reason: " ++ Line}
    end;
lines([Line | _], _Acc) ->
    {error, "not a line of the list: " ++ Line}.

%% {ok, {Suite, [Group], Case}} of a NAME, error for any other text.
name(Name) ->
    case string:split(Name, "/", all) of
        [Suite | [_ | _] = Rest] ->
            case lists:member("", [Suite | Rest]) orelse lists:any(fun bad/1, Name) of
                true -> error;
                false ->
                    {Groups, [Case]} = lists:split(length(Rest) - 1, Rest),
                    {ok, {list_to_atom(Suite), [list_to_atom(G) || G <- Groups], list_to_atom(Case)}}
            end;
        _ -> error
    end.

bad(C) -> C =:= $\s orelse C =:= $: orelse C =:= $\t.

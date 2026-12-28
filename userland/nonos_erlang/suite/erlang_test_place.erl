%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The place of the run, kept in ROOT/erlang-test.at so a later
%% `erlang-test resume` goes on from it: the index of a case, its state (r
%% running, n next, d done) and the counts so far, as the place of
%% ruby-test keeps it (userland/nonos_ruby/suite/place.rb). Every mark has
%% the same width, so one write at the start of the file replaces the last.
%% A run that reached its summary leaves ROOT/erlang-test.done, which
%% keeps that SUMMARY line for a resume after it to say again.
-module(erlang_test_place).
-export([new/1, is_done/1, clear_done/1, open/1, mark/3, resume/2, count/2, counted/2,
         write_done/3, kept_summary/1]).

-define(KINDS, [pass, fail, crash, timeout, skip]).

new(Root) ->
    #{at => filename:join(Root, "erlang-test.at"), done => filename:join(Root, "erlang-test.done"),
      counts => maps:from_list([{K, 0} || K <- ?KINDS]), file => none}.

is_done(#{done := Done}) ->
    filelib:is_regular(Done).

%% A new run: the done mark of an earlier one no longer holds.
clear_done(#{done := Done}) ->
    _ = file:delete(Done),
    ok.

open(#{at := At} = Place) ->
    case file:open(At, [read, write, raw, binary]) of
        {ok, F} -> {ok, Place#{file := F}};
        Error -> Error
    end.

mark(#{file := F, counts := Counts}, Index, State) ->
    Line = io_lib:format("~6b ~s ~6b ~6b ~6b ~6b ~6b~n",
                         [Index, State | [maps:get(K, Counts) || K <- ?KINDS]]),
    case file:pwrite(F, 0, Line) of
        ok -> file:datasync(F);
        {error, Why} ->
            erlang_test_records:record("MARK ~b ~s not written: ~p", [Index, State, Why])
    end.

count(#{counts := Counts} = Place, Kind) ->
    Place#{counts := maps:update_with(Kind, fun(N) -> N + 1 end, Counts)}.

counted(#{counts := Counts}, Kind) ->
    maps:get(Kind, Counts).

%% Where the last run left off: {the case to start from, the place}. A
%% case found running there ended the emulator or was stopped, and is
%% charged as a crash. No readable mark starts from the first case.
resume(#{at := At} = Place, Cases) ->
    Total = tuple_size(Cases),
    case file:read_file(At) of
        {ok, Text} -> from(string:lexemes(binary_to_list(Text), " \n"), Place, Cases, Total);
        {error, _} -> {0, Place}
    end.

from([At, State | Counts], Place, Cases, Total) when length(Counts) =:= 5 ->
    case [whole(X) || X <- [At | Counts]] of
        [I | Ns] when is_integer(I), I =< Total ->
            case lists:all(fun is_integer/1, Ns) of
                true -> from(I, State, Place#{counts := maps:from_list(lists:zip(?KINDS, Ns))},
                             Cases, Total);
                false -> {0, Place}
            end;
        _ -> {0, Place}
    end;
from(_, Place, _Cases, _Total) ->
    {0, Place}.

from(I, "d", Place, _Cases, Total) when I =< Total -> {Total, Place};
from(I, _, Place, _Cases, Total) when I >= Total -> {Total, Place};
from(I, "n", Place, _Cases, _Total) -> {I, Place};
from(I, "r", Place, Cases, _Total) ->
    {Name, _} = element(I + 1, Cases),
    erlang_test_records:record("CRASH ~ts (it ended the emulator or was stopped)", [Name]),
    {I + 1, count(Place, crash)};
from(_, _, Place, _Cases, _Total) ->
    {0, Place}.

whole(Text) ->
    case string:to_integer(Text) of
        {N, ""} when N >= 0 -> N;
        _ -> bad
    end.

write_done(#{done := Done} = Place, Total, Summary) ->
    mark(Place, Total, d),
    case file:write_file(Done, [Summary, "\n"]) of
        ok -> ok;
        {error, Why} -> erlang_test_records:record("DONE mark not written: ~p", [Why])
    end.

%% The SUMMARY line the done mark keeps, or, for a mark that keeps none,
%% that the run is complete.
kept_summary(#{done := Done}) ->
    Kept = case file:read_file(Done) of
               {ok, Bin} -> hd(string:split(binary_to_list(Bin), "\n") ++ [""]);
               {error, _} -> ""
           end,
    case lists:prefix("SUMMARY total ", Kept) of
        true -> Kept;
        false -> "SUMMARY already complete in this boot"
    end.

%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% erlang-test: chosen test cases of the OTP test suites of the pinned
%% release, run one case at a time in this emulator (cases.txt).
%% `erlang-test` starts from the first case, `erlang-test N` from case N
%% (the counts are then of the cases from N on, the total still of the
%% whole list), `erlang-test resume` from the place the last run left.
%% Records: RUN N NAME, then PASS NAME, FAIL NAME (WHY), TIMEOUT NAME (WHY)
%% for a case past its limit, or SKIP NAME: WHY; SKIP for each case the
%% list leaves out, with its reason; CRASH NAME on a resume, for a case
%% that ended the emulator or was stopped; BATCH where a batch stops; and
%% a final SUMMARY. runner.c starts this module in ERLANG_TEST_ROOT/
%% erlang-test (default /tmp/erlang-test), where the carried files are.
-module(erlang_test).
-export([main/0, main/1]).

%% A batch stops at a case boundary once it has run this long.
-define(BATCH_SECONDS, 240).

%% -run erlang_test main gives no list when no argument follows.
main() -> main([]).

main(Args) ->
    erlang:halt(status(Args), [{flush, true}]).

status(Args) ->
    erlang_test_home:fill(),
    _ = erlang_test_out:start(),
    Root = root(),
    case erlang_test_cases:read("cases.txt") of
        {ok, Cases} ->
            Place = erlang_test_place:new(Root),
            case start(Args, Cases, Place) of
                {stop, Status} -> Status;
                {From, Place1} -> run(Cases, From, Place1, batch_seconds())
            end;
        {error, Why} ->
            erlang_test_records:record("erlang-test: the carried case list is not readable: ~ts", [Why]),
            2
    end.

root() ->
    case os:getenv("ERLANG_TEST_ROOT") of
        false -> "/tmp";
        "" -> "/tmp";
        Dir -> Dir
    end.

batch_seconds() ->
    whole(os:getenv("ERLANG_TEST_BATCH", ""), ?BATCH_SECONDS).

whole(Text, Otherwise) ->
    case string:to_integer(Text) of
        {N, ""} when N >= 0 -> N;
        _ -> Otherwise
    end.

%% The first case and the place, or {stop, Status} when the run ends here.
start(["resume"], Cases, Place) ->
    case erlang_test_place:is_done(Place) of
        true ->
            %% The summary the mark keeps, said again: the run that said it
            %% may have ended past its share of the serial console.
            erlang_test_records:record("~ts", [erlang_test_place:kept_summary(Place)]),
            {stop, 0};
        false ->
            erlang_test_place:resume(Place, Cases)
    end;
start(Args, Cases, Place) ->
    N = case Args of [] -> 0; [A] -> whole(A, -1); _ -> -1 end,
    %% N one past the last case runs none and gives the summary: a new
    %% boot starts there once the last case was begun and not ended.
    case N >= 0 andalso N =< tuple_size(Cases) of
        true ->
            erlang_test_place:clear_done(Place),
            {N, Place};
        false ->
            erlang_test_records:record("erlang-test: usage: erlang-test [resume | N], N from 0 to ~b",
                                       [tuple_size(Cases)]),
            {stop, 2}
    end.

run(Cases, From, Place, BatchSeconds) ->
    case erlang_test_place:open(Place) of
        {ok, Open} ->
            loop(Cases, From, From, Open, now_s(), BatchSeconds);
        {error, Why} ->
            erlang_test_records:record("erlang-test: the place of the run cannot be kept: ~p", [Why]),
            2
    end.

loop(Cases, I, _From, Place, _Batch, _Limit) when I >= tuple_size(Cases) ->
    summary(Cases, Place);
loop(Cases, I, From, Place, Batch, Limit) ->
    {Name, Skip} = element(I + 1, Cases),
    case I > From andalso now_s() - Batch >= Limit of
        true ->
            erlang_test_place:mark(Place, I, n),
            erlang_test_records:record("BATCH stops before ~b ~ts: run erlang-test resume", [I, Name]),
            0;
        false when Skip =/= run ->
            erlang_test_records:record("SKIP ~ts: ~ts", [Name, Skip]),
            loop(Cases, I + 1, From, erlang_test_place:count(Place, skip), Batch, Limit);
        false ->
            erlang_test_records:record("RUN ~b ~ts", [I, Name]),
            erlang_test_place:mark(Place, I, r),
            {Kind, Why} = erlang_test_case:run(Name, I),
            erlang_test_records:verdict(Kind, Name, Why),
            loop(Cases, I + 1, From, erlang_test_place:count(Place, Kind), Batch, Limit)
    end.

summary(Cases, Place) ->
    [P, F, C, T, S] = [erlang_test_place:counted(Place, K) || K <- [pass, fail, crash, timeout, skip]],
    Line = lists:flatten(io_lib:format("SUMMARY total ~b pass ~b fail ~b crash ~b timeout ~b skip ~b",
                                       [tuple_size(Cases), P, F, C, T, S])),
    erlang_test_records:record("~ts", [Line]),
    erlang_test_place:write_done(Place, tuple_size(Cases), Line),
    case F + C + T of 0 -> 0; _ -> 1 end.

now_s() ->
    erlang:monotonic_time(second).

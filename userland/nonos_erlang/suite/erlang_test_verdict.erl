%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The verdict of each function of a case, as test_server gives it: a
%% case passes unless it returns {fail, Why}, raises, or is skipped by
%% returning {skip, Why} or {skipped, Why} or raising exit or throw with
%% one; ct:fail/1 raises exit with {test_case_failed, Why}. An init
%% function gives a new config, or skips or fails what it opens; the end
%% functions always run, and only end_per_testcase giving {fail, Why}
%% changes a verdict. A case whose info function, or the suite/0 of its
%% suite, requires a common_test configuration is skipped: there is none.
-module(erlang_test_verdict).
-export([init/4, ending/5, body/3, requires/2]).

init(Suite, Init, Args, Config) ->
    case erlang:function_exported(Suite, Init, length(Args) + 1) of
        false -> {ok, Config};
        true ->
            try apply(Suite, Init, Args ++ [Config]) of
                C when is_list(C) -> {ok, C};
                Other -> stop(Init, returned(Other))
            catch
                Class:Reason:Stack -> stop(Init, raised(Class, Reason, Stack))
            end
    end.

stop(_Init, {skip, Why}) -> {skip, Why};
stop(Init, {_, Why}) -> {fail, io_lib:format("~s: ~ts", [Init, erlang_test_records:line(Why)])}.

ending(Suite, End, Args, Config, Verdict) ->
    case erlang:function_exported(Suite, End, length(Args) + 1) of
        false -> Verdict;
        true ->
            Result = try apply(Suite, End, Args ++ [Config]) catch _:_ -> ok end,
            case {End, Result, Verdict} of
                {end_per_testcase, {fail, Why}, {pass, _}} -> {fail, {end_per_testcase, Why}};
                _ -> Verdict
            end
    end.

body(Suite, Case, Config) ->
    try Suite:Case(Config) of
        Other -> returned(Other)
    catch
        Class:Reason:Stack -> raised(Class, Reason, Stack)
    end.

returned({skip, Why}) -> {skip, Why};
returned({skipped, Why}) -> {skip, Why};
returned({fail, Why}) -> {fail, Why};
returned(_) -> {pass, ""}.

raised(Class, {skip, Why}, _) when Class =/= error -> {skip, Why};
raised(Class, {skipped, Why}, _) when Class =/= error -> {skip, Why};
raised(exit, {test_case_failed, Why}, _) -> {fail, Why};
raised(Class, Reason, Stack) ->
    {fail, io_lib:format("~s:~0tp at ~0tp", [Class, Reason, top(Stack)])}.

top([{M, F, A, Where} | _]) ->
    Arity = if is_list(A) -> length(A); true -> A end,
    {M, F, Arity, proplists:get_value(line, Where)};
top(_) -> none.

requires(Suite, Case) ->
    Info = info(Suite, Case, 0) ++ info(Suite, suite, 0),
    case [R || {require, R} <- Info] ++ [R || {require, _, R} <- Info] of
        [] -> none;
        [R | _] -> io_lib:format("needs the common_test configuration ~0tp", [R])
    end.

info(Suite, F, 0) ->
    case erlang:function_exported(Suite, F, 0) of
        true -> try Suite:F() of L when is_list(L) -> L; _ -> [] catch _:_ -> [] end;
        false -> []
    end.

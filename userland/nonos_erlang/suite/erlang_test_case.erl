%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% One case, run as test_server of common_test runs it: init_per_suite,
%% init_per_group of each group on the way, init_per_testcase, the case,
%% then the end functions in the reverse order, all in one process of its
%% own whose group leader is a sink (erlang_test_sink). The config holds
%% data_dir (test/SUITE_data/ beside the suite), priv_dir (a fresh
%% priv/INDEX/ of the work directory) and, inside a group, its properties.
%% The working directory a case changes is put back after it.
%% Verdicts as test_server gives them (erlang_test_verdict); a case still
%% running after LIMIT seconds is stopped and is a TIMEOUT.
-module(erlang_test_case).
-export([run/2]).

-ifndef(LIMIT).
-define(LIMIT, 180).
-endif.

run(Name, Index) ->
    {ok, {Suite, Groups, Case}} = erlang_test_cases:name(Name),
    {ok, Work} = file:get_cwd(),
    Priv = filename:join([Work, "priv", integer_to_list(Index)]),
    _ = file:del_dir_r(Priv),
    case filelib:ensure_path(Priv) of
        ok ->
            Data = filename:join([Work, "test", atom_to_list(Suite) ++ "_data"]) ++ "/",
            Config = [{data_dir, Data}, {priv_dir, Priv ++ "/"}, {watchdog, none}],
            Result = guarded(fun() -> steps(Suite, Groups, Case, Config) end),
            _ = file:set_cwd(Work),
            Result;
        {error, Why} ->
            {fail, io_lib:format("the private directory ~ts cannot be made: ~p", [Priv, Why])}
    end.

guarded(Steps) ->
    Sink = erlang_test_sink:start(),
    {Pid, Ref} = spawn_monitor(fun() ->
                                       group_leader(Sink, self()),
                                       exit({erlang_test_done, Steps()})
                               end),
    Result = receive
                 {'DOWN', Ref, process, Pid, {erlang_test_done, R}} -> R;
                 {'DOWN', Ref, process, Pid, Other} -> {fail, {died, Other}}
             after ?LIMIT * 1000 ->
                     Where = where(Pid),
                     exit(Pid, kill),
                     receive {'DOWN', Ref, process, Pid, _} -> ok end,
                     {timeout, io_lib:format("still running after ~b s~ts", [?LIMIT, Where])}
             end,
    erlang_test_sink:stop(Sink),
    Result.

%% Where a case that ran past its time was, taken before it is stopped: its
%% status and the top of its stack, so a hang names the call it waits in.
where(Pid) ->
    case erlang:process_info(Pid, [status, current_stacktrace]) of
        [{status, Status}, {current_stacktrace, Stack}] ->
            Frames = [frame(F) || F <- lists:sublist(Stack, 3)],
            io_lib:format(", ~p in ~ts", [Status, lists:join(" < ", Frames)]);
        undefined ->
            ""
    end.

frame({M, F, A, _}) when is_integer(A) -> io_lib:format("~p:~p/~b", [M, F, A]);
frame({M, F, Args, _}) when is_list(Args) -> io_lib:format("~p:~p/~b", [M, F, length(Args)]);
frame(_) -> "?".

steps(Suite, Groups, Case, Config) ->
    case code:ensure_loaded(Suite) of
        {module, Suite} ->
            case erlang_test_verdict:requires(Suite, Case) of
                none -> suite(Suite, Groups, Case, Config);
                Why -> {skip, Why}
            end;
        {error, Why} -> {fail, io_lib:format("the suite does not load: ~p", [Why])}
    end.

suite(Suite, Groups, Case, Config) ->
    around(Suite, init_per_suite, end_per_suite, [], Config,
           fun(C) -> groups(Suite, Groups, Case, C) end).

groups(Suite, [], Case, Config) ->
    around(Suite, init_per_testcase, end_per_testcase, [Case], Config,
           fun(C) -> erlang_test_verdict:body(Suite, Case, C) end);
groups(Suite, [Group | Rest], Case, Config) ->
    Props = [{name, Group} | properties(Suite, Group)],
    C0 = lists:keystore(tc_group_properties, 1, Config, {tc_group_properties, Props}),
    around(Suite, init_per_group, end_per_group, [Group], C0,
           fun(C) -> groups(Suite, Rest, Case, C) end).

%% Init, then Inside on the config it gave and End on it, whatever Inside
%% gave; an init that skips or fails is the verdict, and Inside is not run.
around(Suite, Init, End, Args, Config, Inside) ->
    case erlang_test_verdict:init(Suite, Init, Args, Config) of
        {ok, C} ->
            Verdict = Inside(C),
            erlang_test_verdict:ending(Suite, End, Args, C, Verdict);
        Stop -> Stop
    end.

properties(Suite, Group) ->
    Defined = case erlang:function_exported(Suite, groups, 0) of
                  true -> Suite:groups();
                  false -> []
              end,
    case lists:keyfind(Group, 1, Defined) of
        {Group, Props, _} when is_list(Props) -> Props;
        _ -> []
    end.

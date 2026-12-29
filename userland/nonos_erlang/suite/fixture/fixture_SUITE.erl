%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The fixture of check.sh: one case for each way a case of erlang-test
%% ends, in the order of cases.txt here.
-module(fixture_SUITE).
-export([all/0, groups/0, init_per_suite/1, end_per_suite/1, init_per_group/2, end_per_group/2,
         init_per_testcase/2, end_per_testcase/2]).
-export([passes/1, fails/1, skips/1, in_group/1, data/1, moves/1, after_move/1, prints/1,
         ends/1, after_end/1, exits/1, home/1]).

all() -> [passes, fails, skips, {group, g}, data, moves, after_move, prints, exits, ends, after_end, home].

groups() -> [{g, [], [in_group]}].

init_per_suite(Config) -> [{suite_key, 1} | Config].
end_per_suite(_Config) -> ok.
init_per_group(g, Config) -> [{group_key, g} | Config].
end_per_group(g, _Config) -> ok.
init_per_testcase(_Case, Config) -> Config.
end_per_testcase(_Case, _Config) -> ok.

%% The config of init_per_suite reaches the case.
passes(Config) ->
    1 = proplists:get_value(suite_key, Config),
    ok.

fails(_Config) ->
    one = lists:nth(2, [one, two]).

skips(_Config) ->
    {skip, "the case asks to be skipped"}.

%% Inside a group: the config of init_per_group and the name of the group.
in_group(Config) ->
    g = proplists:get_value(group_key, Config),
    g = proplists:get_value(name, proplists:get_value(tc_group_properties, Config)),
    ok.

%% The data directory beside the suite and a private directory to write.
data(Config) ->
    {ok, <<"x\n">>} = file:read_file(filename:join(proplists:get_value(data_dir, Config), "x.txt")),
    ok = file:write_file(filename:join(proplists:get_value(priv_dir, Config), "y"), <<"y">>).

%% A case that leaves the working directory; the next one finds it back.
moves(Config) ->
    ok = file:set_cwd(proplists:get_value(priv_dir, Config)).

after_move(_Config) ->
    {ok, _} = file:read_file("cases.txt"),
    ok.

%% What a case prints, and what logger reports of it, goes to output.log.
prints(_Config) ->
    io:format("printed by the case~n"), ct:pal("printed by ct:pal"),
    {P, R} = spawn_monitor(fun() -> erlang:error(reported_by_logger) end),
    receive {'DOWN', R, process, P, _} -> timer:sleep(200) end.

exits(_Config) ->
    exit(gone).

%% Ends the emulator: the run stops here and a resume records a CRASH.
ends(_Config) ->
    erlang:halt(3).

after_end(_Config) ->
    ok.

%% check.sh starts the emulator without HOME, as the NONOS shell does.
home(_Config) ->
    {ok, [[Home] | _]} = init:get_argument(home),
    Home = os:getenv("HOME").

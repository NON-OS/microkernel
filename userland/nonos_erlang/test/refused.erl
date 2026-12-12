%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The starts of a program and the loads of a shared object an Erlang
%% program can ask for, each tried once and its answer printed on a line of
%% its own; then a process and a message, to show the emulator goes on.
%% run.sh runs it on the Erlang of ../host.sh with fork and vfork answered
%% ENOSYS, as the NONOS C library answers them, and holds the lines to
%% refused.expected.
-module(refused).
-export([main/0]).

main() ->
    Dir = filename:dirname(code:which(?MODULE)),
    try_one("open_port spawn", fun() -> open_port({spawn, "true"}, []) end),
    try_one("open_port spawn_executable", fun() -> open_port({spawn_executable, "/bin/true"}, []) end),
    try_one("os:cmd", fun() -> os:cmd("true") end),
    try_one("erl_ddll:load_driver", fun() -> erl_ddll:load_driver(Dir, "refused_drv") end),
    try_one("erlang:load_nif", fun() -> erlang:load_nif(filename:join(Dir, "refused_nif"), 0) end),
    Self = self(),
    Pid = spawn(fun() -> Self ! {self(), lists:sum(lists:seq(1, 100))} end),
    receive {Pid, Sum} -> io:format("a process after them: ~b~n", [Sum]) end,
    erlang:halt(0, [{flush, true}]).

try_one(What, Fun) ->
    Answer = try Fun() of
                 Port when is_port(Port) -> started;
                 {error, {load_failed, Text}} -> {error, load_failed, after_path(Text)};
                 Other -> Other
             catch
                 Class:Reason:Stack -> {Class, Reason, cause(Stack)}
             end,
    io:format("~s: ~0tp~n", [What, Answer]).

%% The words of the C library after the path, which differs run to run.
after_path(Text) -> lists:last(string:split(Text, ": ", trailing)).

%% The cause an error_info of the raising function names, if any.
cause([{_, _, _, Info} | _]) ->
    maps:get(cause, proplists:get_value(error_info, Info, #{}), none);
cause(_) -> none.

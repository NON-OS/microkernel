%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The functions of the ct module of common_test that the carried cases
%% call, as erlang-test gives them: tools/nonos_erlang/given.py lists them,
%% and a case that calls any other function of ct is left out. Logs and
%% comments go to the group leader of the case, a sink; a timetrap is the
%% fixed limit of the runner (erlang_test_case), so ct:timetrap/1 sets
%% nothing; ct:fail/1,2 raise what test_server reads as a failure.
-module(ct).
-export([comment/1, fail/1, fail/2, get_timetrap_info/0, log/1, log/2, log/3, pal/1, pal/2,
         pal/3, print/1, print/2, sleep/1, timetrap/1]).

comment(_Comment) -> ok.

fail(Reason) -> exit({test_case_failed, Reason}).

fail(Format, Args) ->
    exit({test_case_failed, lists:flatten(io_lib:format(Format, Args))}).

%% The limit of the runner, which no scale factor changes.
get_timetrap_info() -> {180000, {false, 1}}.

log(Format) -> out(Format, []).
log(Format, Args) -> out(Format, Args).
log(X, Y, Z) -> three(X, Y, Z).

pal(Format) -> out(Format, []).
pal(Format, Args) -> out(Format, Args).
pal(X, Y, Z) -> three(X, Y, Z).

print(Format) -> out(Format, []).
print(Format, Args) -> out(Format, Args).

%% (Category or Importance, Format, Args), or (Format, Args, Options).
three(Format, Args, Opts) when is_list(Format), is_list(Opts) -> out(Format, Args);
three(_, Format, Args) -> out(Format, Args).

out(Format, Args) ->
    io:format(group_leader(), Format, Args).

sleep({hours, N}) -> sleep(N * 3600000);
sleep({minutes, N}) -> sleep(N * 60000);
sleep({seconds, N}) -> sleep(N * 1000);
sleep(Ms) -> timer:sleep(round(Ms)).

timetrap(_Time) -> ok.

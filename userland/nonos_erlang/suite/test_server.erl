%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The functions of the test_server module of common_test that the carried
%% cases call, as erlang-test gives them: tools/nonos_erlang/given.py lists
%% them, and a case that calls any other function of test_server (a peer
%% node among them) is left out. A timetrap is the fixed limit of the
%% runner (erlang_test_case), so none is set or cancelled here, and the
%% scale factor is 1. The emulator is the opt build: not debug, valgrind,
%% address sanitizer or cover.
-module(test_server).
-export([comment/1, do_times/2, do_times/4, is_asan/0, is_cover/0, is_debug/0, is_valgrind/0,
         lookup_config/2, m_out_of_n/3, messages_get/0, minutes/1, seconds/1, sleep/1,
         temp_name/1, timecall/3, timetrap/1, timetrap_cancel/0, timetrap_cancel/1,
         timetrap_scale_factor/0]).

comment(_Comment) -> ok.

do_times(0, _Fun) -> ok;
do_times(N, Fun) when N > 0 -> Fun(), do_times(N - 1, Fun).

do_times(0, _M, _F, _A) -> ok;
do_times(N, M, F, A) when N > 0 -> apply(M, F, A), do_times(N - 1, M, F, A).

is_asan() -> false.
is_cover() -> false.
is_debug() -> erlang:system_info(debug_compiled).
is_valgrind() -> false.

lookup_config(Key, Config) ->
    case lists:keyfind(Key, 1, Config) of
        {Key, Value} -> Value;
        false ->
            io:format("Could not find element ~tp in Config.~n", [Key]),
            undefined
    end.

%% Fun run up to N times until it returned M times without an exit, as
%% test_server of the release does.
m_out_of_n(0, _N, _Fun) -> ok;
m_out_of_n(M, 0, _Fun) -> exit({m_out_of_n_failed, {M, left_to_do}});
m_out_of_n(M, N, Fun) ->
    case catch Fun() of
        {'EXIT', _} -> m_out_of_n(M, N - 1, Fun);
        _ -> m_out_of_n(M - 1, N - 1, Fun)
    end.

%% Every message waiting for the caller, taken from its queue.
messages_get() ->
    receive Msg -> [Msg | messages_get()] after 0 -> [] end.

minutes(N) -> trunc(N * 60000).
seconds(N) -> trunc(N * 1000).

sleep(infinity) -> receive after infinity -> ok end;
sleep(Ms) -> receive after trunc(Ms) -> ok end.

%% A name beginning with Stem that no file of its directory has.
temp_name(Stem) ->
    Name = Stem ++ integer_to_list(erlang:unique_integer([positive])),
    {ok, Files} = file:list_dir(filename:dirname(Stem)),
    case lists:member(filename:basename(Name), Files) of
        true -> temp_name(Stem);
        false -> Name
    end.

%% {seconds taken, value} of M:F(A...).
timecall(M, F, A) ->
    {Micro, Value} = timer:tc(M, F, A),
    {Micro / 1000000, Value}.

timetrap(_Time) -> make_ref().
timetrap_cancel() -> ok.
timetrap_cancel(_Dog) -> ok.
timetrap_scale_factor() -> 1.

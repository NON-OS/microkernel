%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The group leader of a case: an I/O server, as the I/O protocol of OTP
%% describes it, that takes all output and drops it, and answers every
%% read with eof, as a standard input that is an empty file. What a case
%% prints is then never mixed into the records (erlang_test_records).
-module(erlang_test_sink).
-export([start/0, stop/1]).

start() ->
    spawn(fun loop/0).

stop(Sink) ->
    exit(Sink, kill),
    ok.

loop() ->
    receive
        {io_request, From, ReplyAs, Request} ->
            From ! {io_reply, ReplyAs, reply(Request)},
            loop();
        _ ->
            loop()
    end.

reply({put_chars, _Chars}) -> ok;
reply({put_chars, _Encoding, _Chars}) -> ok;
reply({put_chars, _Encoding, _M, _F, _A}) -> ok;
reply({put_chars, _M, _F, _A}) -> ok;
reply({requests, Requests}) -> lists:foldl(fun(R, _) -> reply(R) end, ok, Requests);
reply({setopts, _}) -> ok;
reply(getopts) -> [{binary, false}, {encoding, unicode}];
reply({get_geometry, _}) -> {error, enotsup};
reply({get_chars, _, _}) -> eof;
reply({get_chars, _, _, _}) -> eof;
reply({get_line, _}) -> eof;
reply({get_line, _, _}) -> eof;
reply({get_until, _, _, _, _}) -> eof;
reply({get_until, _, _, _, _, _}) -> eof;
reply({get_password, _}) -> eof;
reply(_) -> {error, request}.

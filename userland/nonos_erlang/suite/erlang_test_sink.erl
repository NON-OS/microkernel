%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The group leader of a case: an I/O server, as the I/O protocol of OTP
%% describes it, that appends all output to output.log of the work
%% directory (erlang_test_out), and answers every read with eof, as a
%% standard input that is an empty file. What a case prints is then never
%% mixed into the records (erlang_test_records), and never reaches the
%% console.
-module(erlang_test_sink).
-export([start/0, stop/1]).

start() ->
    %% The key erlang_test_out sets; none where the runner keeps no file,
    %% as for the sink the elixir runner takes alone, and output is dropped.
    spawn(fun() -> loop(open(persistent_term:get(erlang_test_output, none))) end).

open(none) -> none;
open(Path) ->
    case file:open(Path, [append, raw, binary]) of
        {ok, File} -> File;
        {error, _} -> none
    end.

stop(Sink) ->
    exit(Sink, kill),
    ok.

loop(File) ->
    receive
        {io_request, From, ReplyAs, Request} ->
            From ! {io_reply, ReplyAs, reply(Request, File)},
            loop(File);
        _ ->
            loop(File)
    end.

reply({put_chars, Chars}, File) -> keep(Chars, File);
reply({put_chars, _Encoding, Chars}, File) -> keep(Chars, File);
reply({put_chars, _Encoding, M, F, A}, File) -> put_applied(M, F, A, File);
reply({put_chars, M, F, A}, File) -> put_applied(M, F, A, File);
reply({requests, Requests}, File) -> lists:foldl(fun(R, _) -> reply(R, File) end, ok, Requests);
reply(Request, _File) -> reply(Request).

%% Text a case wrote, kept when it reads as text; the case is answered ok
%% either way, as by a file it can always write.
keep(_Chars, none) -> ok;
keep(Chars, File) ->
    case unicode:characters_to_binary(Chars) of
        Bin when is_binary(Bin) -> _ = file:write(File, Bin), ok;
        _ -> ok
    end.

put_applied(M, F, A, File) ->
    try apply(M, F, A) of
        Chars -> keep(Chars, File)
    catch
        _:_ -> ok
    end.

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

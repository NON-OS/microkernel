#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# erlang_test_pace on this host, with a clock it is handed: the records of
# a long run, written as fast as they come, put no more than the share of
# the serial console (16 KiB a window of 10 s,
# src/syscall/microkernel/serial_share/quota.rs) into any window of the
# kernel, whatever the offset of its clock, also where the clock of the
# emulator reads below zero; a slow run is never held; and a record reads
# as it did, each on a line of its own.
#   bash userland/nonos_erlang/test/pace_check.sh [ERL_BIN_DIR]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="${1:-}"; BIN="${BIN:+$BIN/}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
"${BIN}erlc" -o "$WORK" "$HERE/../suite/erlang_test_pace.erl" "$HERE/../suite/erlang_test_records.erl"
"${BIN}erl" -noshell -pa "$WORK" -eval '
Fail = fun(Why) -> io:format(standard_error, "pace check: ~s~n", [Why]), halt(1) end,
Run = fun(Start) ->
    {_, _, Sent} = lists:foldl(fun(I, {Clock, Pace, Acc}) ->
            N = 40 + (I * 37) rem 101,
            {Wait, Next} = erlang_test_pace:take(N, Clock, Pace),
            (Wait >= 0 andalso Wait =< 10000) orelse Fail(io_lib:format("a wait of ~b ms", [Wait])),
            T = Clock + Wait,
            {T + 1, Next, [{T, N} | Acc]}
        end, {Start, erlang_test_pace:new(), []}, lists:seq(1, 5000)),
    Sent
end,
Worst = fun(Sent, Off) ->
    D = lists:foldl(fun({T, N}, M) -> W = floor((T + Off) / 10000), maps:update_with(W, fun(V) -> V + N end, N, M) end, #{}, Sent),
    lists:max(maps:values(D))
end,
lists:foreach(fun(Start) ->
    Sent = Run(Start),
    lists:foreach(fun(Off) ->
        B = Worst(Sent, Off),
        B =< 16384 orelse Fail(io_lib:format("~b bytes in a window of the kernel at offset ~b from ~b", [B, Off, Start]))
    end, lists:seq(0, 9999, 125))
end, [1234567, -987654]),
{Held, _} = lists:foldl(fun(I, {H, P}) -> {W, P2} = erlang_test_pace:take(100, I * 1000, P), {H orelse W > 0, P2} end,
                        {false, erlang_test_pace:new()}, lists:seq(1, 100)),
Held andalso Fail("a slow run was held"),
{0, P1} = erlang_test_pace:take(100, 5, erlang_test_pace:new()),
{Big, _} = erlang_test_pace:take(6145, 5, P1),
Big =:= 9995 orelse Fail(io_lib:format("a large record waited ~b ms, not to the next window", [Big])),
io:format("pace check: records within the share at every offset~n"),
halt(0).'
# A record reads as the records always did, written as chardata to `user`,
# in the encoding of that device.
new="$("${BIN}erl" -noshell -pa "$WORK" -eval 'erlang_test_records:record("PASS ~ts", ["a/\x{e9}"]), erlang_test_records:verdict(skip, "b", "why"), halt(0).' | od -An -tx1)"
old="$("${BIN}erl" -noshell -eval 'io:put_chars(user, ["\n", io_lib:format("PASS ~ts", ["a/\x{e9}"]), "\n"]), io:put_chars(user, ["\n", "SKIP b: why", "\n"]), halt(0).' | od -An -tx1)"
[ -n "$new" ] && [ "$new" = "$old" ] || { echo "pace check: the records read otherwise: $new, not $old" >&2; exit 1; }
# The record waits out its pace before it writes, and keeps the pace after.
rec="$HERE/../suite/erlang_test_records.erl"
w=$(grep -n 'erlang_test_pace:wait(Wait),' "$rec" | cut -d: -f1)
p=$(grep -n 'put(erlang_test_pace, Next),' "$rec" | cut -d: -f1)
o=$(grep -n 'io:put_chars(user, Text)' "$rec" | cut -d: -f1)
[ -n "$w" ] && [ -n "$p" ] && [ -n "$o" ] && [ "$w" -lt "$o" ] && [ "$p" -lt "$o" ] || { echo "pace check: a record is written before its wait" >&2; exit 1; }

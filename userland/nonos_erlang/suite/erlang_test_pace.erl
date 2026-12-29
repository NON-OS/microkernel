%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The pace of the records on the serial console. The kernel echoes so many
%% bytes of a program in each window of its own clock and drops the rest
%% (src/syscall/microkernel/serial_share/quota.rs: SHARE bytes a WINDOW_MS),
%% and a record that does not reach the console is a case the row reads as
%% not run. The records spend at most ?BUDGET bytes in each window of this
%% clock, less than half the share, so any window of the kernel, which
%% meets at most two of these, holds under the share whatever the offset
%% of the two clocks, with room left for what else the emulator says. A
%% record that would go past the budget waits for the next window.
-module(erlang_test_pace).
-export([new/0, take/3, wait/1]).

-define(WINDOW_MS, 10000).
-define(BUDGET, 6144).

%% No window yet, nothing spent.
new() -> {none, 0}.

%% `Bytes` more at `Now` (milliseconds): how long to wait first, and the
%% pace after them.
take(Bytes, Now, {Window, Spent}) ->
    W = window(Now),
    S = case W of Window -> Spent; _ -> 0 end,
    case S > 0 andalso S + Bytes > ?BUDGET of
        true -> {(W + 1) * ?WINDOW_MS - Now, {W + 1, Bytes}};
        false -> {0, {W, S + Bytes}}
    end.

%% Wait `Ms` milliseconds, none for a wait of nothing.
wait(Ms) when Ms > 0 -> timer:sleep(Ms);
wait(_) -> ok.

%% The window of `Now`, by floor: the clock of the emulator may read below
%% zero.
window(Now) when Now >= 0 -> Now div ?WINDOW_MS;
window(Now) -> -((-Now + ?WINDOW_MS - 1) div ?WINDOW_MS).

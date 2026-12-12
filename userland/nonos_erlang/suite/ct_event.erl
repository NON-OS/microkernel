%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The one function of the ct_event module of common_test the carried
%% cases call: notify/1, with which a suite reports a benchmark to the
%% event handlers of common_test. erlang-test has none, and drops it.
-module(ct_event).
-export([notify/1]).

notify(_Event) -> ok.

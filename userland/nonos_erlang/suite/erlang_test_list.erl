%% NONOS Operating System
%% Copyright (C) 2026 NONOS Contributors
%% SPDX-License-Identifier: AGPL-3.0-or-later
%%
%% The listing tools/nonos_erlang/select.py makes the case list of, run on
%% the build machine by the Erlang of host.sh, never carried:
%%   erl -noshell -pa DIR -run erlang_test_list main OUT DIR SUITE...
%% For each SUITE, compiled with debug_info into DIR, each case its all/0
%% and groups/0 name, as a line `case NAME CALL...`: NAME as
%% erlang_test_cases reads it (SUITE/CASE, or
%% SUITE/GROUP/.../CASE), each CALL a function M:F/A of a module not
%% in DIR that the case, its init and end functions, or a function of DIR
%% they reach, call by name (xref, in functions mode). A call made through
%% apply or a variable module is not seen. A suite whose all/0 or
%% groups/0 raises is a line `broken SUITE WHY`.
-module(erlang_test_list).
-export([main/1]).

-define(AROUND, [{init_per_suite, 1}, {end_per_suite, 1}, {init_per_group, 2}, {end_per_group, 2},
                 {init_per_testcase, 2}, {end_per_testcase, 2}, {suite, 0}]).

main([Out, Dir | Suites]) ->
    {ok, X} = xref:start([{xref_mode, functions}]),
    ok = xref:set_default(X, [{verbose, false}, {warnings, false}]),
    {ok, _} = xref:add_directory(X, Dir, [{builtins, true}]),
    {ok, Edges} = xref:q(X, "E"),
    Graph = lists:foldl(fun({From, To}, G) -> maps:update_with(From, fun(L) -> [To | L] end, [To], G) end,
                        #{}, Edges),
    Local = sets:from_list([list_to_atom(filename:basename(F, ".beam"))
                            || F <- filelib:wildcard(filename:join(Dir, "*.beam"))]),
    Lines = lists:append([suite(list_to_atom(S), Graph, Local) || S <- Suites]),
    ok = file:write_file(Out, Lines),
    halt(0).

suite(S, Graph, Local) ->
    try dedup(flatten(S:all(), [], groups(S)), sets:new(), []) of
        Cases ->
            [[<<"case ">>, name(S, Path, C), [[$\s, call(M)] || M <- calls(S, C, Graph, Local)], $\n]
             || {Path, C} <- Cases]
    catch
        Class:Reason -> [io_lib:format("broken ~s ~0tp~n", [S, {Class, Reason}])]
    end.

groups(S) ->
    case erlang:function_exported(S, groups, 0) of
        true -> S:groups();
        false -> []
    end.

flatten([], _Path, _Groups) -> [];
flatten([{group, G} | T], Path, Groups) -> group(G, Path, Groups) ++ flatten(T, Path, Groups);
flatten([{group, G, _} | T], Path, Groups) -> group(G, Path, Groups) ++ flatten(T, Path, Groups);
flatten([{group, G, _, _} | T], Path, Groups) -> group(G, Path, Groups) ++ flatten(T, Path, Groups);
flatten([{testcase, C, _} | T], Path, Groups) -> [{Path, C} | flatten(T, Path, Groups)];
flatten([{testcase, C, _, _} | T], Path, Groups) -> [{Path, C} | flatten(T, Path, Groups)];
flatten([{G, _Props, Members} | T], Path, Groups) when is_atom(G), is_list(Members) ->
    flatten(Members, Path ++ [G], Groups) ++ flatten(T, Path, Groups);
flatten([C | T], Path, Groups) when is_atom(C) -> [{Path, C} | flatten(T, Path, Groups)].

group(G, Path, Groups) ->
    case lists:keyfind(G, 1, Groups) of
        {G, _Props, Members} -> flatten(Members, Path ++ [G], Groups);
        {G, Members} -> flatten(Members, Path ++ [G], Groups)
    end.

dedup([], _Seen, Acc) -> lists:reverse(Acc);
dedup([X | T], Seen, Acc) ->
    case sets:is_element(X, Seen) of
        true -> dedup(T, Seen, Acc);
        false -> dedup(T, sets:add_element(X, Seen), [X | Acc])
    end.

name(S, Path, C) ->
    [atom_to_list(S), [[$/, atom_to_list(G)] || G <- Path], $/, atom_to_list(C)].

call({M, F, A}) -> io_lib:format("~s:~s/~b", [M, F, A]).

%% The calls out of DIR that the case and the functions around it reach.
calls(S, C, Graph, Local) ->
    Roots = [{S, C, 1}, {S, C, 0} | [{S, F, A} || {F, A} <- ?AROUND]],
    reach(Roots, Graph, Local, sets:new(), sets:new()).

reach([], _Graph, _Local, _Seen, Out) -> lists:sort(sets:to_list(Out));
reach([{M, Fn, _} = F | T], Graph, Local, Seen, Out) ->
    case sets:is_element(F, Seen) of
        true -> reach(T, Graph, Local, Seen, Out);
        false ->
            Seen1 = sets:add_element(F, Seen),
            case sets:is_element(M, Local) of
                true -> reach(maps:get(F, Graph, []) ++ T, Graph, Local, Seen1, Out);
                false when M =:= '$M_EXPR'; Fn =:= '$F_EXPR' -> reach(T, Graph, Local, Seen1, Out);
                false -> reach(T, Graph, Local, Seen1, sets:add_element(F, Out))
            end
    end.

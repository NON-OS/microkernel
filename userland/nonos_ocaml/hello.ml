(* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The first program of the cross ocamlopt (build.sh): the standard
 * library, a second domain over the pthread of the NONOS C library, and an
 * effect handler on a fiber of the runtime. *)

type _ Effect.t += Ask : int Effect.t

let asked () =
  Effect.Deep.match_with (fun () -> Effect.perform Ask + 1) ()
    { retc = Fun.id; exnc = raise;
      effc = (fun (type a) (e : a Effect.t) ->
        match e with
        | Ask -> Some (fun (k : (a, _) Effect.Deep.continuation) ->
            Effect.Deep.continue k 41)
        | _ -> None) }

let () =
  let d = Domain.spawn (fun () -> List.fold_left ( + ) 0 (List.init 100 Fun.id)) in
  Printf.printf "hello from OCaml %s: sum %d, effect %d\n" Sys.ocaml_version
    (Domain.join d) (asked ())

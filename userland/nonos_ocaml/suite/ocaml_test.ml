(* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What the cases of ocaml-test share (tools/nonos_ocaml/wrap.py): the exit
 * and at_exit a case is given in the place of those of Stdlib, which would
 * end the program, and the run of case I for the C runner (runner.c). A
 * case ends as the program of that test alone ends: its at_exit functions
 * run, the last registered first, then the standard formatters and
 * channels are flushed; an exception that leaves it is written as the
 * runtime writes it and gives 2. What a program starts with and a case can
 * change for the cases after it is put back: the settings of the
 * collector and a memory profile it left running, the state of Random,
 * the geometry of the standard formatters and the recording of
 * backtraces. The heap is compacted after each case, so the pools a case
 * grew go back and the next case starts on a heap of what is still live,
 * as a program of its own would: every case shares one runtime, and before
 * this the heap kept the highest of all the cases before it. *)

exception Exit_code of int

let handlers : (unit -> unit) list ref = ref []
let at_exit f = handlers := f :: !handlers
let exit n = raise (Exit_code n)

let rec finish () =
  match !handlers with
  | [] -> ()
  | f :: rest -> handlers := rest; f (); finish ()

let ended = function
  | Exit_code n -> n
  | e ->
    Printf.eprintf "Fatal error: exception %s\n" (Printexc.to_string e);
    2

let gc = Gc.get ()
let random = Random.get_state ()
let geometry = Format.(pp_get_geometry std_formatter ())

let put_back () =
  handlers := [];
  Format.(pp_print_flush std_formatter (); pp_print_flush err_formatter ());
  (try Stdlib.flush_all () with Sys_error _ -> ());
  (try Gc.Memprof.stop () with Failure _ -> ());
  Gc.set gc;
  Random.set_state random;
  Printexc.record_backtrace false;
  Format.(pp_set_geometry std_formatter ~max_indent:geometry.max_indent
            ~margin:geometry.margin);
  Gc.compact ()

(* The exit code of case I of CASES. *)
let run cases i =
  let code =
    match cases.(i) () with
    | () -> (match finish () with () -> 0 | exception e -> ended e)
    | exception Exit_code n -> (match finish () with () -> n | exception e -> ended e)
    | exception e -> (try finish () with _ -> ()); ended e
  in
  put_back ();
  code

let register cases =
  Callback.register "ocaml_test_count" (Array.length cases);
  Callback.register "ocaml_test_run" (run cases)

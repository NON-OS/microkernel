(* The testing library of the fixture: what the cases of check.sh use. *)
let fails = ref 0
let test b = if not b then incr fails
let () = at_exit (fun () -> print_endline (if !fails = 0 then "All tests succeeded." else "failed"))

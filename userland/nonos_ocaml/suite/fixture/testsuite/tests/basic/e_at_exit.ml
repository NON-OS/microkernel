(* TEST
 include testing;
*)
open Testing;;
let () = at_exit (fun () -> print_endline "registered after Testing, run before it")
let () = at_exit (fun () -> Format.printf "formatter flushed@.")
let () = test true; Format.printf "left in the formatter@\n"

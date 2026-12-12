(* TEST *)
let () =
  prerr_string "to stderr\n";
  flush stderr;
  print_string (try read_line () with End_of_file -> "stdin is empty\n")

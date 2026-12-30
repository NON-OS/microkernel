(* TEST *)
(* The case before grew the heap by about 64 MiB it no longer holds: after
   the compaction between cases the major heap is far below that. *)
let () =
  let bytes = (Gc.quick_stat ()).Gc.heap_words * (Sys.word_size / 8) in
  print_endline (if bytes < 32 lsl 20 then "small" else "kept " ^ string_of_int bytes)

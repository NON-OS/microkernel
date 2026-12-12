(* TEST *)
let () =
  let seeded = Random.State.make [| 5 |] in
  Printf.printf "%d %b %b %d %b\n" (Gc.get ()).Gc.space_overhead (Gc.Memprof.is_sampling ())
    (Printexc.backtrace_status ()) (Format.get_margin ()) (Random.bits () <> Random.State.bits seeded)

(* TEST *)
let () =
  Gc.set { (Gc.get ()) with Gc.space_overhead = 7 };
  ignore (Gc.Memprof.start ~sampling_rate:0.5 Gc.Memprof.null_tracker);
  Random.init 5;
  Printexc.record_backtrace true;
  Format.set_margin 20;
  Format.printf "@[left in an open box"

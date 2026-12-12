(* TEST *)
exception Mine of int
let () = raise (Mine 4)

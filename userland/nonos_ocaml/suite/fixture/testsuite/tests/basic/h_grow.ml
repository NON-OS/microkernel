(* TEST *)
(* About 64 MiB live in the major heap until the case ends. *)
let kept = Array.init 64 (fun _ -> Bytes.make (1 lsl 20) 'g')
let () = print_endline (if Array.length kept = 64 then "grown" else "short")

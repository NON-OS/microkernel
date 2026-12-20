(* TEST *)
let () =
  let never = Semaphore.Binary.make false in
  ignore (Domain.spawn (fun () -> Semaphore.Binary.acquire never))

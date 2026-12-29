# nonos_pick_wire

One file the person picks in Files for the program that asked. The program
asks Files to open a file for it, up to a size, or to save one under a
suggested name; Files shows which program asks, by the name the kernel holds
for the sender, and the person picks or refuses there. The bytes then go in
chunks over IPC to or from that one process alone, which learns the file's
plain name and size, never its folder. Both sides import this crate, so the
numbers cannot drift: the header, the six ops, the statuses and the bounds
are in `src/lib.rs`, and `src/desk.rs` holds the rules Files keeps a pick to.

A pick belongs to the window in front that asked, by its thread group; one
is open at a time. A read or a write starts where the last one ended. A save
is written under a part name beside its place and takes that place only with
its last byte, so a file cut short is removed; a file already there is
written over only when the person said so in Files. A pick ends with its
last byte, on `END`, on a refusal, when the asker is gone, or after
`IDLE_MS` without its call.

`cargo test` holds the codec, the plain-name rule and the desk against a
store on the host. `tools/nonos-host-mutants
verification/host_mutants/pick-wire.json` removes each rule in turn, and the
tests must then fail.

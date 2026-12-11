# The Mesh: the machines of a person as one

Built on the thought ([thought.md](thought.md)) and Tide ([tide.md](tide.md)).

A person may own several computers, for example a laptop with 24 GB, one
with 8 GB and a desktop. Each alone runs the models its RAM allows. Paired,
NØNOS treats them as one machine: a model split across them by layers,
thoughts that move to whichever has room, and backups that land on each
other.

## Why it works

Splitting a model by layers sends only the hidden state between machines,
about 16 KB per token per hop for a 70B model. Gigabit Ethernet or Wi-Fi
carries that thousands of times per second. Weights never cross the link;
each machine holds and streams its own share.

## Design

1. Pairing. On each machine the person enters the console code of the other;
   that entry is the consent. Keys go into both keyrings. Only paired
   machines communicate, over an authenticated encrypted link, on the local
   network only.
2. The pool. Each machine hardware planner reports RAM, bandwidth, cores
   and drive speed. The split is chosen so each machine share of the
   layers takes the same time.
3. Pipelined waves. Machine 1 computes its layers for a wave and sends the
   hidden states on; while machine 2 computes, machine 1 starts the next
   wave.
4. Moving thoughts. `thought_move` sends the KV pages and control
   block of a thought to another paired machine, which continues with the same next
   token.
5. Determinism. The split and its order are part of the receipt; a re-run
   on the same split gives the same bytes.

## Release gates

| Row | Gate |
|---|---|
| MS1 | an unpaired machine on the same network is refused, and the refusal recorded |
| MS2 | a 70B model split across an 8 GB and a 16 GB machine runs faster than either alone; aggregate tokens per second published |
| MS3 | a thought moved mid-task produces the identical tokens it would have produced unmoved |
| MS4 | a capture on the host shows the link carries nothing off the local network |
| MS5 | Vault backups to a paired machine, restored byte for byte |

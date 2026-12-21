# Network grant: the userland decision and the personality

How a userland service decides a family network grant, and what the personality does with it; part of [A guest family network, granted without Network](network-grant.md).

## Userland: the decision

The authority is the two anonymity fronts themselves, each deciding with
the same shared crate, `userland/linux_net_grant` (pure, `no_std`, host
tested). A separate grant service was considered and set aside: there is no
capability object to hand over IPC (capabilities are ambient bits), so a
grant service would still have to be asked by each front on each stream,
and it would be one more capsule to sign and enroll, holding the same check.

A **grant** is a row in the table of a front: the pid of the supervisor, the
generation of the family it was made for, and what it was granted on.
Nothing is handed to the personality; the front admits or refuses each
request by its row, and asks the kernel the generation of the family on every
request: a family sealed and the next begun under the same pid, or a pid
reused, is never served on the row of an earlier family. A grant is asked for
once a front, at the first stream of the family through it, and decided with the
generation read before and after its facts (`decide.rs`).

- **By policy** (`GRANT_POLICY`, body: the policy bytes). Granted when
  - the bytes decode as a Linux app policy (`nonos_linux_policy`, exact
    length, its own format checks);
  - its mask has NET_ANON;
  - the kernel says the measurements of the family hold, under a local trailer
    (kind LOCAL), the vouched hash of the policy, BLAKE3 of `NONOS.linux.policy.v1` then the policy bytes (its
    `policy_hash`, `nonos_linux_policy::vouch`): the personality had the
    kernel verify the local trailer of the policy over exactly those bytes inside
    the family (`app/bind.rs`, after the guest exists), and the kernel records
    only what it accepted. This is the trailer check, done by the kernel once
    and read back here, so the fronts need no `MkLocalVerify` (which stays
    those of ForeignExec);
  - and the kernel says they hold the policy `program_blake3` under
    either kind: the program it names was proved in this family.
  - Each is the BLAKE3 of the bytes verified: `MkLocalVerify` hashes the image
    (`src/syscall/microkernel/local_image/digest.rs`, `in_chunks`) and records
    what the verify gives back (`local_verify.rs:52`), which for a local
    trailer is the first 32 bytes of its context, the digest itself
    (`src/security/local_build/sign.rs:106-107`, `trailer.rs:37`), and for a vendor
    or developer path the digest (`capsule_attest/path.rs:51,76`). Held by
    `kernel_proofs` `measured_plain_tests` and `crypto_proofs`
    `the_context_begins_with_the_digest_unchanged`.
  - A policy grant reaches any destination over the anonymity network, as
    the policy does.
- **By box** (`GRANT_BOX`, no body). Granted when the argv of the supervisor,
  read from the kernel, is a Terminal run whose `--box` names `net:`
  destinations (`userland/linux_net_grant/src/names_destinations.rs`, the rule the kernel
  once held, moved out of ring 0 into a crate). The person typed that box; the
  Terminal could not have spawned a run with that argv otherwise. The grant
  carries the destinations of the box, parsed by the parser of the personality
  (`boxed/dests.rs`, mounted) into the canonical list
  `nonos_linux_policy::dests` matches, and the front opens a stream only to
  one of them: net.anon checks each `OP_OPEN_STREAM`, net.socks5 each CONNECT
  before its tunnel is opened. So a compromised personality on a box grant
  reaches the box destinations and nothing else. The argv is read only to
  find the box and is never logged or kept by a front.
- **What a front says.** Each decision leaves one serial line,
  `[SOCKS5] grant <code>` or `[ANON] grant <code>`: 0 for granted, else the
  the number of the refusal (`refusal.rs`). Nothing the decision read is logged.
- **Admission.** A sender holding Network is served as before. Any other
  sender is served only with a row whose generation is that of its live family,
  and on net.anon only the four ops the streams of a guest take (open, send,
  receive, close). A row dies with its family; the fronts' reaping drops
  rows whose family has ended.

## The personality

- It never holds Network. Every role but install runs without it. The
  install role keeps Network for the package mirror, as before, and is the
  one remaining Network holder in capsule_linux; a later step can give it
  the same grant shape.
- `MkLinuxRunNet`, the ticket, `app.linux.run.net`, `app.linux.term.net`,
  `tool.linux.net`, `LINUX_ASK_NET`, the Terminal ask-again and
  `run_net::early` all go. The start proves the program and binds its
  policy after the family exists (`start_guest/prove.rs`), so both
  measurements are in the family before its first stream.
- At the first stream of a family through a front, the personality asks that
  front for a grant: by policy when the policy of the bound program has
  NET_ANON, by box when the box names destinations of the run. A refused grant
  makes the connect `ENETUNREACH`, said as today.
- Destination lists stay the personality to enforce, as they are today:
  the fronts grant the anonymity network, never a destination.

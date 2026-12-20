# nsh/1 host attestation

The client checks the host before it sends any credential. The checks run
over the `HOST_PROOF` frame ([nsh-v1-wire.md](nsh-v1-wire.md)): the host
keys, the enrolment certificate, the `NONOSATT` version 6 document
([nonosatt-v6.md](nonosatt-v6.md)) and the registry entries.

- The first failed check ends the session with `ABORT(POLICY)`. The host is
  told nothing more.
- The user is shown `POLICY (<name>)`, where `<name>` names the check that
  failed ([nsh-v1-refusals.md](nsh-v1-refusals.md)).
- No credential has been sent when a check fails.

Implemented in: `userland/nsh_attest/src/lib.rs`, `userland/nsh_client/src/client/proof.rs`.

## Parts

- [The host signature, the challenge, the order of checks and step 1](nsh-v1-attest-checks.md)
- [Steps 3 and 4: the quote and the enrolment certificate](nsh-v1-attest-quote.md)
- [Steps 5 to 7: the boot chain, DMA and the registry](nsh-v1-attest-registry.md)

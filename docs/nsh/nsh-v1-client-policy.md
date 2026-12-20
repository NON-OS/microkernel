# nsh-client-policy/1: the client policy file

A client trusts a fleet through one signed file. It names the enrolment
authorities, the accepted releases, the withdrawn enrolments, and every
host by name with its addresses. The fleet operator signs it with a fleet
policy key; each client pins that key by its key id once, out of band. A
client that holds the file needs no other trust file and no DNS: it dials
the addresses the file names. It stores no host key, because a host is
known by its enrolment and its attestation, never by a key seen before.

Implemented in: `userland/nsh_attest/src/policy/file/`. Proofs:
`userland/nsh_attest_proofs/src/tests/policy_file.rs`,
`policy_file_shape.rs`; fuzz target `attest_client_policy`.

## Parts

- [The layout and how a file is opened](nsh-v1-client-policy-format.md)
- [nsh with a signed policy, and what the file does not protect](nsh-v1-client-policy-signed.md)

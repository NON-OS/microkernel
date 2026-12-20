# Network grant: the alternative and open questions

The design not taken, where the kernel decides, and the questions still open; part of [A guest family network, granted without Network](network-grant.md).

## The alternative: the kernel decides

In design (a) the kernel would parse the Linux policy to read NET_ANON and
keep the grant itself. Design (b) is [the design](network-grant.md#the-design) this proposal takes.

| | (a) kernel decides | (b) fronts decide |
|---|---|---|
| Ring 0 added | policy decoding, a grant table, a new grant call, the box rule kept in ring 0 | one fact call (three answers), one registry exception; the box rule leaves ring 0 |
| Trusted for | the kernel for Linux formats | the kernel for the measured set and argv it already keeps; the fronts for the grant check, beside the streams they already carry |
| A policy format bug | a ring-0 parser fault | refuses or admits the anonymity streams of one family; never a direct socket |
| Nym/Tor only | registry rule plus kernel grant | the same registry rule; the fronts carry only anonymity streams |
| Failure if a front is compromised | no change | it could admit any personality to its own network; it holds Network already, so it could relay for one anyway |

(b) adds less to ring 0, takes a Linux format out of it, and leaves the
fronts trusted only for what they already carry.

## Open questions

- A blob attested as a program that parses as a policy: closed, with no
  ring-0 code. The kernel measures the plain BLAKE3 of whatever it verifies,
  so the policy is told apart by what was signed. A policy is vouched for
  and verified as `NONOS.linux.policy.v1` then its bytes, and the front
  looks only for that hash. The machine mints nothing plain that begins with
  `NONOS.linux.` (`install/record/vouch.rs` `mint`; only `sign_beside_in`
  signs under a domain), and the personality proves no program, local or
  those of publisher, that begins with it (`attest_local.rs`,
  `attest_publisher.rs`). So no downloaded file, index or program the
  machine vouched for, and no image a publisher attested and an honest
  personality proved, is measured under the hash of the policy. Held by
  `linux_net_grant` `a_program_shaped_attested_blob_that_parses_as_a_policy_is_refused`,
  `capsule_linux_proofs` `policy_domain_tests` and four mutants in
  `verification/host_mutants/grant-net.json`.
  - A compromised personality calling `MkCapsuleVerify` itself on a payload
    a NONOS-certified publisher signed that is exactly the domain followed by
    a policy: closed in the kernel. Each measurement keeps the call that
    verified it (`seal/kind.rs`, `measured(m, kind)` at `local_verify.rs` and
    `capsule_verify/gate.rs`), and the fronts ask for the policy under LOCAL
    alone. Held by `linux_net_grant`
    `a_publisher_verified_blob_that_is_the_domain_and_a_policy_is_refused_as_a_policy`,
    `seal_proofs` `kind_tests`, `kernel_proofs`
    `each_measurement_is_kept_under_the_call_that_verified_it` and five
    mutants in `grant-net.json`.
  - A policy vouched for before the policy domain existed was signed over
    its plain bytes, so it no longer verifies: its program runs refused
    until the package is installed again, which signs it under the domain.
- A pid reused after its process ended, before the front reaps its row:
  closed. The generation of the row is checked on every request, and a new
  the family of the process has a new generation.

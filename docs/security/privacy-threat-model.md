# Privacy: The threat model

Part of [Privacy](privacy.md).

The privacy promise of What NONOS is, against whom, and which test holds each part.
A claim without a test that runs is marked so, and nothing here says more than
its test shows.

## Who the system defends against

| Who | What they hold |
|---|---|
| A1, the finder | The machine or its disk, powered off: every sector |
| A2, the cold reader | The machine RAM right after a shutdown or restart |
| A3, the local network | Every frame this machine sends: an ISP, a café, a Wi-Fi owner |
| A4, a network relay | One Nym gateway, a Tor guard or exit, or an RPC node |
| A5, a hostile capsule | Code running with the capabilities its manifest asked for |
| A6, the verifier | The signed health report this machine hands out |
| A7, the far end | Each site, mirror and peer you choose to reach |

## The claims

| Claim | Against | What holds it |
|---|---|---|
| C1. Until you choose to keep things, the kernel lets no write record anything on the disk store, whichever capsule calls the store write: only an erase, every changed byte a zero, passes; only the policy capsule the kernel spawned can turn keeping on, and nothing turns it off within a boot | A1, A5 | `zerostate_proofs` ([test](../../userland/zerostate_proofs/src/arm_tests.rs#L53 "random_asks_are_granted_only_to_the_live_policy_turning_it_on")), with the mutant "keeping turned on by another capsule" caught; [`src/security/zerostate/keep.rs:40`](../../src/security/zerostate/keep.rs#L40 "arm"), [`src/security/zerostate/keep.rs:66`](../../src/security/zerostate/keep.rs#L66 "store_write_allowed") |
| C2. An installed disk data volume opens only under the TPM key for this machine in this boot state | A1 | the key is derived by the TPM under PCRs 0, 4, 7 and 9 ([`BOUND_PCRS`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")); no booted test in this unit |
| C3. After Power Off, what you typed this boot is not in RAM | A2 | booted at: 8 copies before, 0 after (`privacy-evidence/2026-10-25/zs`) |
| C4. Nothing that lasts across boots reaches the wire: hardware address, DHCP, Nym and Tor identities are new each boot | A3, A4 | `nonos_mac` ([`from_random`](../../userland/nonos_mac/src/local.rs#L40 "from_random")), held by `e1000_proofs`, `e1000e_proofs` and `igb_proofs`; the options of DHCP are not yet held by a test |
| C5. Every connection made without your asking is listed, with why and how to stop it | A3 | `tools/nonos-egress-audit` ([`findings`](../../tools/nonos_egress_audit/check.py#L22 "findings")), in the [`nonos-ci/run-static-checks.sh:6167`](../../nonos-ci/run-static-checks.sh#L6167 "nonos") |
| C6. A capsule without Network is refused every network service by the kernel | A5 | the send gate in [`caller_satisfies_endpoint`](../../src/syscall/microkernel/ipc/send_caps.rs#L40 "caller_satisfies_endpoint"); a booted refusal test is still to come |
| C7. The health report states the privacy posture and carries no serial, address or other lasting identifier | A6 | still to come |
| C8. A loopback socket, to 127.0.0.0/8, never leaves the machine and grants nothing beyond Network: net.sockets carries it itself and never asks net.core, net.tcp, net.udp or any interface, whatever network is chosen; each socket, listener and process is bounded | A3, A5 | `sockets_proofs` loopback tests: delivery with no call to any service and nothing pushed to any process, the route never asked, the bounds; [`capsule_net_sockets/src/loopback/`](../../userland/capsule_net_sockets/src/loopback/rules.rs#L23 "DGRAM_QUEUE") |

## What is not claimed

- A power cut, or holding the power button, skips the RAM wipe. A panic wipes
  the kernel heap but not process memory (`src/security/zerostate/panic_wipe.rs`).
  Cold-boot reading after any of these is not fully defended against.
- A verifier who holds this TPM endorsement certificate can link reports the
  attestation key signs, since that key is the same every boot.
- Someone watching both this machine and the far end at once can match the
  traffic by its timing, through Nym as through Tor.
- Under the Direct network, names are looked up in the clear at the DNS server
  the DHCP lease named.
- The local network sees that this machine runs Nym and Tor, under every
  network choice (see [What leaves without your asking](privacy-unprompted.md)).
- A loopback peer is any capsule holding Network, as a listener is. 127.0.0.1
  says nothing about who is calling, so no service on NONOS may trust a
  connection for coming from it.
- A capsule holding StoreWrite can still reach a disk raw sectors through its
  driver. Every Linux role holds StoreWrite today; narrowing that to the install
  role is open in the Linux personality.

## See also

- [Privacy guarantees](privacy-guarantees.md): each promise at the level its
  proof reaches, with the booted evidence
- [What NONOS protects against](protections-and-limits.md)
- [Device secrets and keys](device-secrets-and-keys.md)

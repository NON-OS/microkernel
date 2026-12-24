# Privacy and the anonymity network

Code: the Tor client (ntor handshake, onion circuits, onion services), the
Nym mixnet client (`capsule_net_nym`, `capsule_net_anon`, `anon_link`),
the capability system, the boot chain, `capsule_attest`, `nonos-verify`.

No claim of privacy is made in words. Each row below is a packet capture,
a disk diff or a proof, published with commit, machine and command.

## The network path

NØNOS has its own Tor and Nym clients, built in as capsules. They are the
only way an application reaches the internet; no capsule holds a direct
route out. Each application has a choice of Tor or Nym. Onion services
carry machine-to-machine visits and publishing; Nym carries Agora traffic,
backups and pushes. Name resolution happens inside the tunnel.

The clients are measured against Arti and C Tor, and against the Nym
client itself: circuit and route build time, throughput and latency on the same
machine.

## Release gates

| Row | Property | Gate |
|---|---|---|
| PV1 | nothing leaves until a person asks, and a chosen mode asks only for what it needs | a booted image idles 24 hours in each mode, captured on the host: no packet with setup unanswered or on Air-Gapped; on Nym, DHCP and Nym alone; on Tor, DHCP and Tor alone |
| PV2 | every network path goes through Tor or Nym | a capture shows no direct connection from any application and no DNS outside the tunnel |
| PV3 | nothing identifying leaves | no host name, MAC address, time zone, locale or machine identifier in any published file, commit, receipt or request |
| PV4 | everything at rest is encrypted, keys held by the kernel | a powered-off disk reads as noise |
| PV5 | each application sees only its grants: files, network, devices, clipboard, screen, microphone, camera | every refusal logged and shown on the desktop |
| PV6 | amnesic mode | a disk diff after shutdown shows nothing written |
| PV7 | the claims published with their measurements | the privacy page, each number with its command |

## Continuous work

- A boot check in every selftest lane: a boot that does not reach the
  desktop, or shows a uniform frame, fails.
- Security review of every change to the trust path: boot chain,
  capabilities, system calls, cryptography, keyring and admission.
- Fuzzing around the clock: system calls, IPC, and every parser (Apple
  device tree, FDT, NVMe, USB, network); crashes triaged daily.
- A threat model for each new mechanism: the thought, memory recall, the
  Mesh, the Agora, the Apple boot chain.

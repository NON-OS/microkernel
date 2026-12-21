# Privacy: What leaves without your asking

Part of [Privacy](privacy.md).

These go out on a desktop boot with the network on, before you open anything.
Each address is fixed in the image and is dialled without a name lookup.

## The address request

| Address | Who | Why | How to turn it off |
|---|---|---|---|
| `255.255.255.255` | `net_core` (and the older `net_dhcp`); on Hyper-V, `driver_netvsc` first | DHCP asks the local network for an address | `Air-Gapped` boot |

The request comes from a random, locally administered hardware address drawn
this boot, on wired cards as on Wi-Fi ([`from_random`](../../userland/nonos_mac/src/local.rs#L40 "from_random")). It carries no host name.
Its client id is that same per-boot address (the DHCP client of smoltcp in
`net_core`; the older `net_dhcp` sends none,
[`dhcp/constants.rs`](../../userland/capsule_net_dhcp/src/dhcp/constants.rs#L41-L45 "OPT_PAD")).

On Hyper-V, the network driver (`driver_netvsc`) sends up to three DHCP
DISCOVERs itself, two seconds apart
([`PROBE_TRIES`](../../userland/capsule_driver_netvsc/src/constants/timing.rs#L27-L28 "PROBE_EVERY_MS")), before the link is reported up, to learn
whether the host carries the drawn address: Hyper-V drops frames from any
address but the one it assigned unless the MAC of the VM spoofing is on. Each comes
from the drawn address, to the broadcast address, with option 53 alone and no
client id or host name ([`discover`](../../userland/capsule_driver_netvsc/src/probe.rs#L45-L52 "discover")). If nothing
answers, the driver uses the address the host assigned the VM, which the host
knows already but the local network then sees, and says so on the console.
Turn MAC spoofing on for the adapter of the VM to keep the drawn address
(`capsule_driver_netvsc/README.md`).

## The Nym mixnet client

| Address | Who | Why | How to turn it off |
|---|---|---|---|
| `92.39.63.14`, `validator.nymtech.net` | `net_nym` | The directory of gateways and mix nodes, over TLS on port 443 | `Air-Gapped` boot |
| `188.172.228.15` `nym-exit-at02.hermes-stakepool.de`, `172.232.103.199` `node.darthfruits.ai` | `net_nym` | Gateways dialled until the directory arrives, over TLS on port 9001, each chain checked for its name | `Air-Gapped` boot |
| `213.226.71.95` `adelita.noisk8.xyz`, `152.53.92.255` `nym-exit-at01.hermes-stakepool.de` | `net_nym` | The same, the last two of four | `Air-Gapped` boot |
| `95.141.37.15`, `45.249.91.121`, `194.182.189.84` | `net_nym` | Layer-one mix nodes, for routes made before the directory | `Air-Gapped` boot |
| `54.38.81.30`, `207.148.68.94`, `162.55.174.117` | `net_nym` | Layer-two mix nodes, the same | `Air-Gapped` boot |
| `15.235.208.197`, `23.128.116.127`, `152.53.236.228` | `net_nym` | Layer-three mix nodes, the same | `Air-Gapped` boot |

The name of the directory itself and address are pinned in
[`directory_sync/live.rs`](../../userland/capsule_net_nym/src/directory_sync/live.rs#L27 "API_HOST")
([address](../../userland/capsule_net_nym/src/directory_sync/live.rs#L33 "API_ADDRESSES")); the
gateways are in [`userland/capsule_net_nym/src/state/bootstrap.rs:41`](../../userland/capsule_net_nym/src/state/bootstrap.rs#L41 "BOOTSTRAP_GATEWAYS"),
the mix nodes in [`state/bootstrap_mix/table.rs`](../../userland/capsule_net_nym/src/state/bootstrap_mix/table.rs#L33 "BOOTSTRAP_MIXNODES"). This machine never connects to a mix
node: its packets are wrapped for them and handed to the gateway, which sends
them on. After the directory arrives, the client dials the gateways it names,
which this list cannot know ahead. The client identity is made new each boot
and kept nowhere.

## The Tor client

| Address | Who | Why | How to turn it off |
|---|---|---|---|
| `128.31.0.39` (moria1, DirPort 9231), `217.196.147.77` (tor26, 80), `45.66.35.11` (dizum, 80) | `net_anon` | the directory authorities of Tor: the consensus over HTTP, on the DirPort of each one | `Air-Gapped` boot |
| `131.188.40.189` (gabelmoo, 80), `193.23.244.244` (dannenberg, 80), `91.223.231.13` (maatuska, 443) | `net_anon` | The same | `Air-Gapped` boot |
| `199.58.81.140` (longclaw, 80), `216.218.219.41` (faravahar, 80), `204.13.164.118` (sekhmet, 80) | `net_anon` | The same | `Air-Gapped` boot |

The list is [`directory/authority/list.rs`](../../userland/capsule_net_anon/src/directory/authority/list.rs#L40 "AUTHORITIES");
a consensus counts only with five of the nine signatures
([`REQUIRED_SIGNATURES`](../../userland/capsule_net_anon/src/directory/authority/types.rs#L30 "REQUIRED_SIGNATURES"),
[`quorum`](../../userland/capsule_net_anon/src/directory/verify/consensus.rs#L65-L70 "counted")). The Tor own client asks fallback relays first; this one
asks the authorities themselves. The client then builds circuits through
relays the consensus names. It keeps one guard for the boot and writes nothing, so no guard
survives a reboot.

## What is not yet in your hands

Both anonymity clients start on every boot that runs the network, under every
network choice, Direct included. No setting stops one without stopping the
network. Starting each only when the chosen network needs it is proposed, and
waits on the maintainers' decision.

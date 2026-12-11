# How the Nym transport is built

A security reviewer account of `net.nym` (`userland/capsule_net_nym`), the NONOS client for the Nym mixnet: its Sphinx packets, the gateway it registers with, its replies, its directory, its keys, its cover traffic and how `net.socks5` reaches it. What it shares with `net.anon`, and what is tested, is on the index page, [How the Nym and Tor transports are built](anonymity-transports.md).

## Sphinx

The packet format is fixed at compile time: `HEADER_SIZE` is 348 bytes (a 32-byte ephemeral key, a 16-byte MAC and 300 bytes of routing information) and `REGULAR_PACKET_SIZE` is 2413, leaving a 2065-byte payload (`userland/capsule_net_nym/src/sphinx/constants/sizes.rs:65-71`). A header can describe at most `MAX_PATH_LENGTH`, five hops (`userland/capsule_net_nym/src/sphinx/constants/fields.rs:21`). Packets carry `PACKET_VERSION`, version `SEEDS_VERSION` 259, in which each hop stretches a 16-byte seed into its payload key; the code names this as the version of sphinx-packet 0.6 (`userland/capsule_net_nym/src/sphinx/constants/version.rs:29-41`).

For each hop, `derive_hop_keys` runs X25519 between the packet ephemeral scalar and the key of the node, blinded by every earlier the blinding factor of the hop (`userland/capsule_net_nym/src/sphinx/header/derive_keys.rs:29-51`). `expand_shared_secret` stretches the result with HKDF-SHA256 into a stream key, a MAC key, a payload key region whose first 16 bytes are the seed this version uses, a blinding factor and a replay tag (`userland/capsule_net_nym/src/sphinx/keys/expand.rs:26-35`).

- Routing information is encrypted by `encrypt_routing_info` with AES-128 in counter mode from a zero counter (`userland/capsule_net_nym/src/sphinx/routing/encrypt.rs:24-39`).
- The header MAC from `compute_mac` is HMAC-SHA256 cut to its first 16 bytes, as the format specifies (`userland/capsule_net_nym/src/sphinx/mac/compute.rs:21-32`).
- The payload is one LIONESS block: `PAYLOAD_KEY_SIZE` is 192 bytes, two ChaCha20 keys and two BLAKE2b MAC keys (`userland/capsule_net_nym/src/sphinx/constants/fields.rs:38-40`), which `derive_payload_key` stretches from the seed of each hop with HKDF-SHA256 (`userland/capsule_net_nym/src/sphinx/keys/derive_payload_key.rs:24-30`).
- Mix nodes are addressed by IPv4 address and port only, in the form `routing_address` writes (`userland/capsule_net_nym/src/mixnet/address.rs:28-34`).

`route` draws one node from each of the three mix layers and one exit gateway, and leaves the entry gateway out of the header: the client hands the packet to it over the WebSocket it already holds (`userland/capsule_net_nym/src/topology/select.rs:23-38`). `route_to` then swaps the drawn exit for the gateway the address names of the recipient, because only that gateway can deliver to it (`userland/capsule_net_nym/src/mixnet/route_to.rs:23-52`). `seal_one` draws a fresh route seed and Sphinx secret for every packet, not once per message (`userland/capsule_net_nym/src/mixnet/seal.rs:27-51`). `draw` gives every candidate in a layer the same chance; nothing weights a node by stake or performance (`userland/capsule_net_nym/src/topology/draw.rs:41-48`). The delay of each hop is exponential with a mean of `MEAN_DELAY_NS`, 15 ms (`userland/capsule_net_nym/src/mixnet/delays.rs:22-24`), cut off at `DELAY_CAP_MEANS`, 20 means (`userland/capsule_net_nym/src/mixnet/exp_delay.rs:19-22`).

Inside the Sphinx payload, each fragment is sealed for the recipient alone. `packet_shared_key` makes a fresh X25519 key pair per packet against the encryption key of the recipient and derives a 16-byte key with HKDF over BLAKE3 (`userland/capsule_net_nym/src/payload/shared.rs:25-47`), and `build_payload` encrypts the fragment under it with AES-128 in counter mode (`userland/capsule_net_nym/src/payload/build.rs:34-51`).

## Gateway registration over WebSocket

`establish` waits for the TCP connection, upgrades it to a WebSocket, registers, then claims bandwidth (`userland/capsule_net_nym/src/gateway_client/establish.rs:27-47`). The upgrade request from `build` is plain HTTP; the WebSocket to the gateway is not TLS (`userland/capsule_net_nym/src/gateway_client/ws/request.rs:22-29`). The five gateways compiled into the image, `BOOTSTRAP_GATEWAYS`, are dialled on port 9000, each with its Ed25519 identity (`userland/capsule_net_nym/src/state/bootstrap.rs:29-50`).

`run_handshake` runs the registration (`userland/capsule_net_nym/src/gateway_client/handshake/run.rs:26-51`):

1. The client sends its Ed25519 identity, an ephemeral X25519 key and a 16-byte salt it chose.
2. The gateway answers with its own ephemeral key and a sealed signature. `derive_shared_key` runs X25519 and HKDF over BLAKE3 with the salt of the client, so the gateway cannot steer the key (`userland/capsule_net_nym/src/gateway_client/handshake/derive.rs:22-37`). `verify_material` opens the signature with AES-256-GCM-SIV and checks it with Ed25519 over both ephemeral keys, against the identity the directory or the compiled list names (`userland/capsule_net_nym/src/gateway_client/handshake/verify_material.rs:22-49`).
3. The client sends its own signature, sealed the same way, and the gateway answers `1` to accept.

The client speaks gateway `PROTOCOL_VERSION` 3 (`userland/capsule_net_nym/src/gateway_client/register.rs:21-22`). After registration, every Sphinx packet goes to the gateway in a binary frame that `make_encrypted_blob` seals with AES-256-GCM-SIV under the shared key and a random 12-byte nonce; the kind and flag bytes stay outside the sealed region (`userland/capsule_net_nym/src/gateway_client/binary/blob.rs:23-39`). Control frames, such as the bandwidth claim below, travel as plain WebSocket text. An incoming frame whose nonce is already in the window is refused by `fresh` (`userland/capsule_net_nym/src/server/handlers/replay_gate.rs:27-36`), and `ReplayWindow` holds the last `DEPTH`, 64, nonces (`userland/capsule_net_nym/src/state/replay.rs:19-25`).

Gateways meter traffic. `claim_free_bandwidth` sends the control frame `claimFreeTestnetBandwidth` and does not wait for the answer (`userland/capsule_net_nym/src/gateway_client/bandwidth.rs:20-33`). Whether a gateway grants it is not tested in this release. A bought credential would come through `OP_SET_CREDENTIAL`, an admin operation, and `admin` accepts only the pid registered as `net.admin`, which no capsule registers, so every admin operation is refused (`userland/capsule_net_nym/src/server/authz.rs:34-40`).

Gateways from the fetched directory are preferred to the compiled ones by `pick` (`userland/capsule_net_nym/src/gateway_client/pick.rs:28-36`). `start_offset` starts the walk at a random place, drawn once per boot (`userland/capsule_net_nym/src/gateway_client/candidate.rs:43-61`), and a failed attempt waits twice as many idle turns as the last, up to `MAX_BACKOFF`, 64 (`userland/capsule_net_nym/src/server/connect_tick.rs:29-31`).

## Replies through SURBs

The exit never learns where the client is. `build_surb` builds a header for a route that ends at this client, with a fresh 16-byte key, and hands it out with a request; the far end puts its reply behind it (`userland/capsule_net_nym/src/surb/build.rs:24-59`). A reply names its key by a 32-byte BLAKE3 digest, and `open_reply` takes that key out of the store as it decrypts with AES-128 in counter mode, so a reply block opens once (`userland/capsule_net_nym/src/reply/open.rs:35-54`). Up to `KEYS_MAX`, 4096, unanswered keys are kept (`userland/capsule_net_nym/src/surb/store.rs:26-36`). A request carries `PER_REQUEST`, 24, blocks while the far end is believed to hold fewer than `HIGH_WATER`, 300 (`userland/capsule_net_nym/src/surb/budget.rs:29-38`).

## The directory and the topology gate

At start the capsule installs the nine mix nodes compiled into it, `PER_LAYER` three for each layer (`userland/capsule_net_nym/src/state/bootstrap_mix/table.rs:27-30`), marked as coming from the image (`userland/capsule_net_nym/src/topology/builtin.rs:32-60`). That list has no gateways, so no route is built until the live directory arrives. The capsule fetches it:

- `wait_for_lease` waits up to `DEADLINE_MS`, 30 seconds, for a DHCP lease (`userland/capsule_net_nym/src/directory_sync/lease.rs:29-44`).
- The fetch goes to port 443 at `API_ADDRESSES`, the address compiled in for `API_HOST`, `validator.nymtech.net`, so no DNS query is sent (`userland/capsule_net_nym/src/directory_sync/live.rs:22-30`). `fetch_at` speaks TLS 1.3 through `exchange` (`userland/capsule_net_nym/src/directory_sync/fetch_at.rs:44-57`), which hands the request to `exchange_within` (`userland/nonos_tls/src/session/exchange.rs:32-40`). `exchange_within` seals the request only after the certificate chain, the CertificateVerify and the Finished check out for that host name (`userland/nonos_tls/src/session/within.rs:35-67`).
- `verify_chain` walks at most `MAX_CHAIN`, ten, certificates to the roots built into `nonos_tls` (`userland/nonos_tls/src/chain_walk.rs:20-31`); [TLS and certificate trust](tls-and-certificates.md) covers the roots and the clock.
- Three lists are fetched, `MIXNODES_PATH`, `GATEWAYS_PATH` and `EXITS_PATH` (`userland/capsule_net_nym/src/directory_sync/live.rs:31-37`), each cut to its budget with a log line if it is longer: `MIX_BUDGET` 128, `ENTRY_BUDGET` and `EXIT_BUDGET` 192 (`userland/capsule_net_nym/src/directory_sync/budget_roles.rs:32-41`).
- Exit network requesters are read from `DESCRIBED_PATH` over the same TLS, and kept only when they sit on an exit gateway in the fetched list (`userland/capsule_net_nym/src/directory_sync/requesters.rs:38-58`).

`install_fetched` keeps a fetched list for `VALID_MS`, one hour (`userland/capsule_net_nym/src/topology/fetched.rs:24-47`), and `fetch_due` fetches again within `REFRESH_BEFORE_MS`, ten minutes, of expiry (`userland/capsule_net_nym/src/topology/refresh.rs:29-45`). No operator signs the fetched list. `admissible` admits a list from the image or a fetched one, and a signed one only from a trusted issuer (`userland/capsule_net_nym/src/topology/admissible.rs:41-47`); installing an issuer is an admin operation, so no signed list is used in this release. The reasoning of the code is that the layer of each hop is sealed to the packet key the list gives for it, so a machine at a listed address without that key cannot open the layer. A list that names the nodes of an attacker with their own keys is not caught that way: TLS to the validator is the only check on what the list says.

The topology gate is `check`: no session opens unless the topology status is `Ready` (`userland/capsule_net_nym/src/state/table/topology_gate.rs:20-26`). `current` reports the other states, `Missing`, `Clock`, `Expired` and `UntrustedAuthority` (`userland/capsule_net_nym/src/topology/status.rs:21-40`). `replace` refuses a list whose epoch is not newer than the one held (`userland/capsule_net_nym/src/topology/store.rs:32-45`).

The directory fetch is not anonymous. It leaves before any mixnet exists, and the local network and the validator see that this machine uses Nym.

## Keys live for one boot

- `client_identity` draws the Ed25519 identity the gateway sees on first use and never writes it, so a gateway cannot link two boots by it (`userland/capsule_net_nym/src/state/identity.rs:19-47`). Installing a fixed identity takes `OP_SET_IDENTITY`, an admin operation.
- `ack_key`, the key the acknowledgements of the client are recognised by, is drawn once per boot (`userland/capsule_net_nym/src/state/ack_key.rs:29-43`).
- The shared key stays of the gateway in `SHARED_KEY` until the next registration replaces it. `clear_gateway_shared_key` exists, but nothing calls it, so the key of a lost gateway stays in memory (`userland/capsule_net_nym/src/state/shared_key.rs:19-34`).
- The route seed and the Sphinx secret are new for every packet in `seal_one` (`userland/capsule_net_nym/src/mixnet/seal.rs:34-44`), and so is the recipient key pair.

## Cover traffic on the sender clocks

`handle` for `OP_COVER_TICK` checks the body, answers, and sends nothing (`userland/capsule_net_nym/src/server/handlers/cover.rs:26-30`). Cover leaves on the clocks of the sender. The serve loop calls `tick` on every turn, idle or busy, and `tick` sends nothing while there is no gateway link (`userland/capsule_net_nym/src/server/outbound/send.rs:52-117`). At each tick of the sending clock the oldest queued real packet leaves, or a drop cover when none waits; at each tick of the loop clock a loop cover leaves, routed back to this client (`take`, `userland/capsule_net_nym/src/mixnet/cover_clock.rs:85-104`; `cover`, `userland/capsule_net_nym/src/server/outbound/cover.rs:36-72`). The shipped `LOW_RATE` gives mean gaps of 200 ms on the sending clock and 2 s on the loop clock, about five and a half packets a second (`userland/capsule_net_nym/src/mixnet/cover_clock.rs:33`). `OP_SET_COVER`, an admin operation, can switch to `NYM_RATE`, the rates of Nym (`userland/capsule_net_nym/src/server/handlers/set_cover.rs:22-36`). `OP_SET_TIMING` still stores `COVER_BURST` and `DELAY_JITTER_MS` (`userland/capsule_net_nym/src/state/timing.rs:19-20`), and only the timing status report reads them. The `OPT_COVER_TICK` socket option of `net.sockets` still sends `OP_COVER_TICK` (`userland/capsule_net_sockets/src/server/handlers/setsockopt.rs:25-26`), and no program in this tree sets that option.

## How net.socks5 reaches it

`run` in `net.socks5` resolves `net.nym` and never `net.tcp`, so the SOCKS front has no direct route to fall back to (`userland/capsule_socks5/src/setup.rs:27-38`). It uses seven operations of `net.nym`, from `OP_OPEN_SESSION` to `OP_GET_EXIT`, and `OP_COVER_TICK` is not among them (`userland/capsule_socks5/src/ipc/ops.rs:17-33`). `OP_GET_EXIT` hands back an exit identity, encryption key and gateway from the directory (`userland/capsule_net_nym/src/server/handlers/get_exit.rs:22-49`). The connect request it sends through the mixnet is Nym `Socks5Request`, protocol version 3, with the host name unresolved and no return address (`userland/capsule_socks5/src/tunnel/mod.rs:17-34`).

## See also

- [How the Nym and Tor transports are built](anonymity-transports.md): the index, the shared parts and what is tested
- [How the Nym transport is built](anonymity-transports-nym.md)
- [How the Tor transport is built](anonymity-transports-tor.md)
- [Privacy networks](../using/privacy-network.md): the user view of the three choices

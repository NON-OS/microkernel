# Privacy: Names in the code that dial nothing

Part of [Privacy](privacy.md).

The audit finds every address-shaped value in a networked capsule source.
These are such values that never become a connection, each with what it is.

| Literal | Where | What it is |
|---|---|---|
| `0.0.0.0` | Browser | The unspecified address, which the address parser refuses |
| `127.0.0.1` | Linux personality | Loopback, answered inside the machine |
| `example.org` | Browser | The hint shown in the empty search-engine field of its settings page |
| `4.0.1.0` | Records probe ([code](../../userland/capsule_records/src/sock.rs#L80 "OP_SOCKET")) | The SOCKET request body `[4, 0, 1, 0]`: family 4 and kind stream, two little-endian 16-bit fields |
| `12.8.4.0` | Terminal ([code](../../userland/capsule_terminal/src/paint/rail_addr.rs#L42 "12, 8, 4, 0")) | The bit shifts that print an IPv6 group as four hex digits |
| `0.1.2.7` | TPM attestation | The PCRs `[0, 1, 2, 7]` the enrolment certificate fixes |
| `20.22.90.91` | Settlement views ([`TWO_HOSTS`](../../userland/settle_proto/src/two_hosts.rs#L14 "TWO_HOSTS")) | The read views `[20, 22, 90, 91]` a second RPC host is asked as well |
| `www.ibm.com` | Browser ([code](../../userland/capsule_browser/src/browser/dom/builder/doc/quirks.rs#L41 "www.ibm.com")) | A document type name the page parser matches for quirks mode |
| `www.w3.org` | Browser ([code](../../userland/capsule_browser/src/browser/layout/boxmodel/svg_serialize/open_tag.rs#L33 "www.w3.org")) | The SVG namespace written into a serialised tag |
| `10.0.0.1` | Recon probe | A unit test address outside the scope, which the scope check refuses |
| `127.0.0.9` | Recon probe ([test](../../userland/capsule_recon_probe/src/scope.rs#L342 "127.0.0.9")) | A unit test loopback address outside the scope |
| `10.9.9.9` | Recon probe ([test](../../userland/capsule_recon_probe/src/sonda.rs#L466 "10.9.9.9")) | the redirect target of a unit test, parsed from a canned reply and never fetched |
| `127.000.0.1` | Recon probe ([test](../../userland/capsule_recon_probe/src/bersaglio.rs#L164 "127.000.0.1")) | A malformed target a unit test expects refused |
| `[::1]:80` | Recon probe ([test](../../userland/capsule_recon_probe/src/bersaglio.rs#L161 "[::1]:80")) | An IPv6 target a unit test expects refused |
| `evil` | Recon probe | The host in a malformed target a unit test expects refused |
| `asp.net` | Recon probe ([code](../../userland/capsule_recon_probe/src/sonda.rs#L296 "asp.net_sessionid")) | Part of the cookie name `asp.net_sessionid`, which names the server framework in a report |
| `example.test` | JavaScript engine fuzzing | The page address a fuzz target hands the engine; not built into NONOS |
| `mforujillfk4w5h2zqgxdzendn3qb2zes4r2h57ownojshhmtcdzgdyd.onion` | Shield | the pool landers of the host build; not compiled into NONOS |
| `lfpw5uoslfiqmwsc7o2d2qts3grmfnixrhae3hkgkv6x4dlxpvafp4yd.onion` | Shield | The same |
| `7ywwruseitmycfjwh2upbecetm6edej7pkxpp4xtzmtioes4ubs63kad.onion` | Shield | The same |
| `g7uyxmffgim7sneprrkdp4ecshupvd3kuaadho6f7e2gcd3gazimriyd.onion` | Shield | The same |
| `ewjq3ue43pclh6qyx3triup7org64nykbjgy7tmderlzzx27kstfdiqd.onion` | Shield | The same |

The `.onion` rows are behind `cfg(not(target_vendor = "nonos"))` in
`userland/shield_core/src/net/pools.rs`; no network NONOS runs reaches a Tor
onion.

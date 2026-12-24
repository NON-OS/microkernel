# Checking the security claims yourself: A boot sends nothing unexpected

Part of [Checking the security claims yourself](checking-the-claims.md).

## A boot sends nothing unexpected

What a boot sent is read off the wire, in two captures of the guest card.
A QEMU boot with a network card, `QEMU_NET_MODE` set to `nat` or `hostfwd`,
adds two `filter-dump`s of that card netdev ([`mk/10-qemu.mk:161-180`](../../mk/10-qemu.mk#L161-L180 "hostfwd"), and
`capture` in `tools/nonos_qemu/machine.py` for `tools/nonos-qemu --capture`):

- `queue=rx`, the receive queue of the netdev, to `QEMU_NET_CAPTURE`: every frame the guest sent, and nothing else. This is the egress, and it is what is judged.
- `queue=tx`, to the same name ending `-in.pcap`: what the network sent the guest. It is read only for the relays the consensus names of an authority. The guest cannot write into it, so it cannot vouch for a host.

The mode defaults to `nat` and the capture to `target/qemu-net.pcap`; `QEMU_NET_MODE=off` attaches no card, and an empty `QEMU_NET_CAPTURE` boots without a capture.

`tools/nonos-pcap-egress` judges every egress frame (`tools/nonos_egress/`, the rules in `judge.py`). No source address is exempt: the guest picks its own, so a frame from the host address of QEMU is judged like any other. The only frames not judged as the guest are those of the firmware. Those are ARP, DHCP, and IPv6 neighbour discovery and multicast listener messages, from the assigned address of the NIC (`--nic-mac`, QEMU `52:54:00:12:34:56` by default), sent before NONOS sends a frame of its own. Any other frame from that address fails as `mac`. The run fails on any of these, each named in the output as `[egress] FAIL <kind>: <what>`:

| kind | what |
|---|---|
| `dns` | UDP or TCP to port 53 or 853 |
| `ntp` | UDP to port 123 |
| `discovery` | mDNS (5353), LLMNR (5355), SSDP (1900), NetBIOS (137, 138) |
| `ipv6` | any IPv6 frame that is not the firmware |
| `ethertype` | any frame neither IPv4 nor ARP: 802.1Q-tagged, LLDP, anything else |
| `ip-proto` | IPv4 that is not TCP or UDP, ICMP included |
| `mac` | a source that is not a locally administered unicast address, or the assigned address of the NIC on a frame the firmware may not send |
| `arp` | an ARP sender address that is not the source of the frame |
| `dhcp-id` | DHCP option 12, 60, 77, 81 or 97 (a hostname, vendor class, user class, FQDN or machine UUID), or a chaddr or client identifier (option 61) that is not type 1 and the source of the frame, on any DHCP message, broadcast or not |
| `dhcp-opt` | any other DHCP option but 50, 53, 54, 55 and 57, or sname or file not empty (so option 52 cannot move options there) |
| `dhcp-dst` | DHCP to an address neither 255.255.255.255 nor a server that an OFFER or ACK in the ingress named, by its source or option 54 |
| `sni` | a TLS server name not on the allow-list |
| `http` | a plaintext HTTP Host not on the allow-list, to any address, or a request with no Host to an address and port the image does not pin |
| `peer` | a TCP or UDP address and port neither pinned nor a relay |

The allow-list is a committed file, `tools/nonos_egress/allowlist.json` (format `nonos-egress-allow/1`). It lists the names, and each pinned address with its port:

- The directory API of Nym: `live.rs` and `fetch_at.rs` `HTTPS_PORT`, in `capsule_net_nym/src/directory_sync`;
- the Nym gateways it enters through, each with its port: `capsule_net_nym/src/state/bootstrap.rs` (it reaches no mix node itself);
- The Tor directory authorities, each with its `dir_port`: `capsule_net_anon/src/directory/authority/list.rs`. These are marked as authorities.

`--check-allowlist` scrapes those sources (`scrape.py`) and exits 2 when they say something else, so a changed pin waits for a reviewer to commit the new list. The DHCP of the firmware, from the address of the NIC before the OS sends, is held to the three DHCP rules too; it is spared the other rules of only the guest. Relays come from the ingress: each TCP stream an authority sent from its pinned address and port is joined, its HTTP body inflated when it is zlib, and the address of each `r` line with its ORPort (and DirPort, when it has one) taken.

A capture that is damaged anywhere is unreadable (exit 2): a record cut short, longer than its original length or the snap length, or bytes left over after the last record. It is never judged on the part that parsed. A capture in which the guest sent nothing is `EMPTY` (exit 3). `--expect-silence` takes silence as the claim, for an image with no network. One with no DHCP, or no pinned peer reached, is `INCOMPLETE` (exit 4): the boot did not get far enough to show anything. Each peer is printed with a frame count and why it was allowed (`pinned` or `relay`), or `unchosen` when it fails. The DHCP parameter request list and every TLS server name and HTTP host are printed as well. `--json FILE` writes the whole report.

```sh
python3 tools/nonos-pcap-egress --self-test
python3 tools/nonos_egress/mutants.py
python3 tools/nonos-pcap-egress EGRESS --ingress INGRESS --json report.json
```

`--self-test` builds a clean boot, one capture per rule, and the evasions an image under test could try:

- DNS from the QEMU host address;
- anything but ARP, DHCP or neighbour discovery from the NIC address before the OS, and the DHCP of the firmware with a vendor class, an option it may not send, or an off-network destination;
- DHCP to an address the guest picked, with data in option 224, or a renewal to a server the egress alone names, or one a NAK named;
- a consensus sent in the egress, or from the address of an authority on another port;
- 802.1Q, LLDP, ICMP with a payload, and GRE.

It also covers the identity rules, a capture cut inside a record (2000 cuts, each unreadable), 2000 corrupted copies (each a verdict or unreadable, never an exception), the empty and incomplete minimums, and the allow-list against the sources. In each of off, Nym and Tor, a lookup over UDP or TCP 53, DoT or mDNS, and a time query, each fails as its own kind.

The self-test also reads the tree for whatever could send (`reach.py`). Every capsule whose signed peer list names the stack, net.raw or a network card must be one the file says why for. Every network-card driver must be a card the kernel holds to its stack (`src/services/registry/nics.rs`). Every Wi-Fi driver must ask `link_admits` before it takes a frame. The profile with no network (`airgapped`) must carry no network capsule, no network-card driver and no Bluetooth, so offline nothing can send. Each rule is planted once in a copy of the tree and must be named.

It reads the log lines too (`lines.py`). In the network, DNS, Wi-Fi and browser capsules, no `[TAG]` line formats a host, a URL, an SSID, an address, a MAC or a cookie. An address is made into text only where it goes to a protocol, such as a SOCKS request. A function that writes a line and handles one of those values is listed with how the value stays out of the line. A lease is said as held, with or without a gateway, never by its addresses, and the browser's load lines reach the log with the site put as `a site`. Each rule is planted as a leak in a copy and must be named.

`mutants.py` undoes each rule in turn and requires the self-test to fail on every one: 53 mutants, all caught. The flake `static-abi` check runs both (`tools/nix/checks.nix`).

`scripts/no_telemetry_qemu_capture.sh` is the boot form (`make
nonos-mk-no-telemetry-capture`, `mk/50-ci.mk`). With
`NONOS_NO_TELEMETRY_IMAGE=<nonos.img>` it boots that image headless through
`tools/nonos-qemu --capture` for `NONOS_NO_TELEMETRY_TIMEOUT` seconds (180 by
default), or until `NONOS_NO_TELEMETRY_EXPECT` is on the serial console. It
checks the allow-list against the sources first. A boot that stopped before
its time (`tools/nonos-qemu` exits 0 only for one still running at the
timeout, or one that printed the line expected) is `STOPPED`, exit 5,
whatever the capture says. Without an image it boots `make
nonos-mk-run-serial-net`, and `NONOS_NO_TELEMETRY_BOOT_CMD` replaces both. It
prints `PASS`, `FAIL` (exit 1), `GAP` (exit 2), `EMPTY` (3), `INCOMPLETE` (4)
or `STOPPED` (5), and writes `report.json` to `target/no-telemetry`.

`make nonos-mk-qemu-net-audit` checks the QEMU command lines instead, read from
five `make -n` runs of the serial boot targets (`default_cmd`,
[`scripts/audit_qemu_network_mode.sh:24-37`](../../scripts/audit_qemu_network_mode.sh#L24-L37 "default_cmd")). Its first check expects the default
serial boot to attach no network card, but `QEMU_NET_MODE` defaults to `nat`
([`mk/10-qemu.mk:39`](../../mk/10-qemu.mk#L39 "QEMU_NET_MODE")), so by the code that check fails. Run on 2026-12-20, the audit
stops before it: the first `make -n` finds no rule for the publisher key of
the `recon_probe` capsule under `nonos-data/trust/keys`, and the target exits 2.

Only make runs the boot forms: the target `ci-soak` runs the capture and
`ci-security` the audit (`mk/50-ci.mk`). No GitHub workflow calls either target.
The results of a booted run are in [Privacy guarantees](privacy-guarantees.md).

### The release rows PV1 and PV2

`tools/nonos_privacy` runs both release rows of
[the privacy roadmap](../roadmap/privacy.md) as one command each, from the
root of a checkout, on a machine with KVM:

```
python3 -m tools.nonos_privacy pv2 --image <nonos.img> --out <dir> [--hours 1]
python3 -m tools.nonos_privacy pv1 --image <nonos.img> --out <dir> [--hours 24] [--mode setup|off|nym|tor]
```

Each boots the image fresh and headless on a `nat` card for `--hours`,
captured as above, then judges the capture with `tools/nonos-pcap-egress`.
PV2 holds every frame to the rules in the table: no DNS, and no TCP or UDP
peer that is neither pinned nor a relay the consensus of an authority named
(`peer`). PV1 runs once for each mode and holds the capture to what that mode
needs (`--mode` of the judge), so anything else fails it:

| `--mode` | The boot | What may leave |
|---|---|---|
| `setup` (the default) | fresh, first-boot setup left unanswered | nothing |
| `off` | Air-Gapped, chosen in the boot menu | nothing |
| `nym` | setup walked with the Nym route, then the desktop left alone | DHCP and the peers Nym pins, under their names |
| `tor` | the same with the Tor route | DHCP, the Tor directory authorities and the relays their consensus names |

`setup` boots with no key pressed. The other three are walked by
`tools/nonos-drive` with the steps in `tools/nonos_privacy/steps`, the idle
wait added after them, and `<dir>/walk.steps` keeps the walk that ran.
`--dry-run` prints the boot and judge commands and runs nothing.

The boot opens no TCP port on the host: the console goes to
`<dir>/serial.log` and the QEMU monitor to the socket `target/qemu/qmp.sock`
of the checkout it runs from, so two runs need two checkouts, not two port
ranges. `<dir>` receives `egress.pcap`, `egress-in.pcap`, `serial.log`,
`judge.json`, and `pv1.json` or `pv2.json` with the verdict, the commit, the
image SHA-256, the mode and the exit code of the judge. The command exits 0 on `PASS`, 1 on
`FAIL` and 2 when there is no image or the boot left no capture.
`python3 tools/nonos-pcap-egress --self-test` checks the judge itself on
captures it builds.

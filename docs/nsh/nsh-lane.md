# The nsh lane: vault and a client on a sealed bridge

The nsh lane puts an nsh/1 host, **vault**, and the real `nsh` client on a
private bridge with no route out, so a test or a film shows the client
reaching vault and refusing a tampered one without any packet leaving the
machine. Names resolve inside the lane alone; there is no DNS on it at all.

Implemented in: `tools/nonos-nsh-lane`, `tools/nonos_nsh_lane/`.
Unit tests: `tools/nonos_nsh_lane/test_lane.py`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  subgraph runner["runner (CAP_NET_ADMIN)"]
    subgraph ns["network namespace nsh-client<br/>(plan.py up)"]
      nsh["nsh, nsh-probe<br/>userland/nsh_client"]
      hosts["/etc/netns/nsh-client/hosts<br/>vault.lane = 10.77.0.2<br/>(plan.py hosts)"]
      dhcp["dnsmasq: DHCP for vault only,<br/>no router, no DNS<br/>(plan.py dhcp)"]
    end
    br["bridge nshlane0<br/>no host address"]
    tap["tap nshvault0"]
    subgraph qemu["QEMU, --net off<br/>tools/nonos-drive, tools/nonos_qemu"]
      vault["vault: the server development twin<br/>nsh.front on TCP 2222, nsh.attest, swtpm"]
    end
  end
  nsh -- "veth nshcli0, 10.77.0.3" --> br
  br --> tap --> vault
  dhcp -. "lease 10.77.0.2" .-> vault
  check["seal check: no default route,<br/>no foreign address, outside unreachable<br/>(check.py judge)"] -.-> ns
```

## The lane

| Part | What | Source |
|---|---|---|
| Bridge `nshlane0` | Holds the vault tap and the client namespace link, and no address on the host. | `plan.py` `up` |
| Namespace `nsh-client` | Its one link, `nshcli0`, at `10.77.0.3/24`; loopback; no default route. | `plan.py` `up` |
| Names | `/etc/netns/nsh-client/hosts`, which `ip netns exec` mounts over `/etc/hosts` in the namespace alone: `vault.lane` is `10.77.0.2`. | `plan.py` `hosts` |
| DHCP | dnsmasq in the namespace, for the vault MAC alone, `10.77.0.2`, with no router (option 3) and no name server (option 6), DNS off (`--port=0`). | `plan.py` `dhcp` |
| vault | `tools/nonos-drive` with `--net off`, so QEMU has no user network, and one virtio NIC on the tap through `NONOS_QEMU_EXTRA`. | `plan.py` `vault`, `vault_extra` |

`tools/nonos-nsh-lane plan` prints every command without running one.

## The checks

`tools/nonos-nsh-lane seal` runs, inside the namespace, `ip -4 route`,
`ip -6 route`, `ip -br addr`, `ip -br addr` of the bridge on the host, and a
connect to `1.1.1.1:443`, and fails on any of:

- a default route, or any route through a gateway, in either family;
- an address in the namespace other than its lane address, loopback or
  link-local;
- an address on the bridge on the host;
- the outside address answering.

`tools/nonos-nsh-lane client honest|tampered NSH FLAG...` runs `nsh` in the
namespace and judges what it says. With loose files it dials
`vault.lane:2222`, a name only the hosts file of the namespace knows. With
`--policy FILE --anchor HEX --state DIR` among the flags it passes no
`--connect`: nsh dials the address the signed client policy names, and no
name is resolved at all ([nsh-v1-client-policy.md](nsh-v1-client-policy.md)).
`plan.py` `client_policy` gives the `nsh-enrol client-policy` command that
names vault at `10.77.0.2` port 2222; `tools/nonos-nsh-lane plan` prints it
with placeholders for the key, fleet, authority and releases.

| vault | nsh must |
|---|---|
| honest development twin | exit 255 with `[Host(Attest(PathOnly))]`: every check up to PCR 14 passed, and PCR 14 is refused by design for a development image; or `[Aborted(Unenrolled)]` before enrolment. |
| tampered (a changed loader or kernel) | exit 255 refused at a check before PCR 14: `Loader`, `ReleasePcrs`, `Log`, `Replay`, `BootApplication`, `Quote`, `Challenge`, `Parse`, `Version` or `HostSig`. |

Implemented in: `tools/nonos_nsh_lane/check.py`.

## What has been run

On a Linux host with network namespaces, without KVM:

- `up`, then `seal`: `nonos-nsh-lane: sealed`. With a default route added
  in the namespace by hand, `seal` said
  `seal broken: routes4: a route out: default via 10.77.0.1 dev nshcli0`
  and `NOT sealed`; with it removed, `sealed` again.
- `vault.lane` resolved to `10.77.0.2` inside the namespace and did not
  resolve on the host.
- A stand-in vault, a second namespace on the bridge with the vault MAC,
  took its address from the lane DHCP: `lease of 10.77.0.2 obtained from
  10.77.0.3`, with no router and no name server, and its one route was the
  lane subnet. Its connect to `1.1.1.1:443` failed.
- In the stand-in vault, `nshd` from `userland/nsh_server_proofs` (the
  fixture kernel, throwaway keys) served nsh/1 version 3. In the client
  namespace, `nsh-fixture-client vault.lane:2222` said
  `host attested OK; logged in`, ran `echo nsh-over-the-lane-$((6*7))`,
  printed `nsh-over-the-lane-42`, and ended with `clean_exit=true`; nshd
  kept the session record and its checkpoints.
- With a relay in the stand-in vault that changed one byte of what the
  host sent, the same client was refused before any login, once with
  `REFUSED (attestation/policy): Open` and once with
  `handshake never reached login`, and the command did not run.

Not run: vault as a booted NØNOS image under QEMU on the lane, enrolled,
and refused at PCR 14, and a tampered image refused earlier. That needs a
machine with KVM and room to build the image.

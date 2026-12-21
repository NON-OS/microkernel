# Anonymity network clients

The method and the host side of the CMP-NET row of the 0.9.4 release
table: C Tor and Arti, each started fresh on the machine that runs NONOS,
timed to bootstrap and through a set of fetches over the live Tor network,
so the NONOS client can be read against both.

## How it works

`fetch_pins.sh` fetches each client from its upstream release and refuses
any file whose sha256 differs from its pin: C Tor 0.4.9.18 as the expert
bundle of Tor Browser 16.0.4
([`benchmarks/anon-network/fetch_pins.sh:30`](fetch_pins.sh#L30 "tor_sha")),
and Arti 2.9.0 as its release crate
([`benchmarks/anon-network/fetch_pins.sh:32`](fetch_pins.sh#L32 "arti_sha")),
which `run.py` builds with the lockfile the crate carries. Both pins were
taken on 2026-12-21, from the newest release of each on that day. Nothing
fetched is committed.

One run of a client
([`benchmarks/anon-network/run.py:61`](run.py#L61 "one")):

- It starts with a state directory of its own, so no consensus or guard
  carries over, and the seconds until it says it can carry traffic are its
  bootstrap: `Bootstrapped 100%` for C Tor, `Sufficiently bootstrapped`
  for Arti
  ([`benchmarks/anon-network/clients.py:28`](clients.py#L28 "READY"),
  [`benchmarks/anon-network/clients.py:44`](clients.py#L44 "start")).
- Then a number of fetches, 10 by default, each through SOCKS5 with a
  username of its own, which both clients put on a circuit of its own
  ([`benchmarks/anon-network/socks.py:40`](socks.py#L40 "connect")).
- Each fetch is timed from before the SOCKS connect to the first byte of
  the answer, so it holds building the circuit, then to the last byte for
  the rate
  ([`benchmarks/anon-network/fetch.py:33`](fetch.py#L33 "fetch")). The file
  is the C Tor bundle itself, so its size is fixed and its body is checked
  against the pin: a wrong or short answer is a failure, never a fast one.

The clients take turns, a run of each per repetition, 5 by default, so an
hour when the network is slow falls on both. The table gives, per client,
the bootstrap median and range, the time to first byte p50 and p90, the
rate median and range, and the failures counted
([`benchmarks/anon-network/summary.py:39`](summary.py#L39 "table")).
`summary.md` heads it with the commit, the date, the URL and the version
each client printed.

The tests run the fetch through a fake SOCKS5 proxy on the loopback that
serves the answer itself, and the bootstrap watch against a stand-in
process
([`benchmarks/anon-network/test_anon.py:42`](test_anon.py#L42 "proxy")).

## Limits

- The live network varies by hour and by the relays a client picks, which
  is why the range is part of each figure and the clients take turns.
- The machine needs direct outbound TCP to Tor relays. A network that cuts
  the relay handshake leaves every bootstrap failed, and the table says so.
- The NONOS client is booted under QEMU and timed by its own marks; that
  side, and the Nym client against Nym, are later units.

## Check it yourself

```sh
python3 -m unittest benchmarks/anon-network/test_anon.py
bash benchmarks/anon-network/fetch_pins.sh <pins>
python3 benchmarks/anon-network/run.py --pins <pins> --reps 5 --fetches 10
cat target/anon-network/summary.md
```

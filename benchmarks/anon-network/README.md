# Anonymity network clients

The method and the host side of the CMP-NET row of the 0.9.4 release
table: C Tor, Arti and the Nym SOCKS5 client, each started fresh on the
machine that runs NONOS, timed to bootstrap and through a set of fetches
over the live Tor and Nym networks, so the NONOS clients can be read
against each.

## How it works

`fetch_pins.sh` fetches each client from its upstream release and refuses
any file whose sha256 differs from its pin: C Tor 0.4.9.18 as the expert
bundle of Tor Browser 16.0.4
([`benchmarks/anon-network/fetch_pins.sh:32`](fetch_pins.sh#L32 "tor_sha")),
and Arti 2.9.0 as its release crate
([`benchmarks/anon-network/fetch_pins.sh:34`](fetch_pins.sh#L34 "arti_sha")),
which `run.py` builds with the lockfile the crate carries and Arti's own
`static-sqlite` feature, so the machine needs no SQLite library; a build
that fails stops the run with the library the linker lacked
([`benchmarks/anon-network/arti.py:41`](arti.py#L41 "build")), and the Nym
SOCKS5 client 1.1.91 as the binary of release `nym-binaries-v2026.24-kyoto`
([`benchmarks/anon-network/fetch_pins.sh:37`](fetch_pins.sh#L37 "nym_sha")).
Nym publishes no sum beside it, so that pin is the sha256 of the binary
fetched. All three pins were taken on 2026-12-21, from the newest release
of each on that day. Nothing fetched is committed.

One run of a client
([`benchmarks/anon-network/run.py:57`](run.py#L57 "one")):

- It starts with a state directory of its own, so no consensus or guard
  carries over, and the seconds until it says it can carry traffic are its
  bootstrap: `Bootstrapped 100%` for C Tor, `Sufficiently bootstrapped`
  for Arti, `Client startup finished!` for Nym
  ([`benchmarks/anon-network/clients.py:28`](clients.py#L28 "READY"),
  [`benchmarks/anon-network/clients.py:53`](clients.py#L53 "start")).
- Nym needs the exit, its network requester, named up front. A fixed
  address would go stale when its node leaves, so the run reads the
  directory of the Nym API, keeps the nodes that declare an exit network
  requester, and picks one per repetition by a seeded random choice,
  `--seed` 0 by default
  ([`benchmarks/anon-network/nym.py:55`](nym.py#L55 "pick")). The seed,
  the count of exits listed and each address picked go in the log and the
  summary, so a run can be repeated. The `init` that sets the client up
  picks and registers with its gateway, so its seconds count into the
  bootstrap
  ([`benchmarks/anon-network/nym.py:60`](nym.py#L60 "init")).
- Then a number of fetches, 10 by default, each through SOCKS5. For C Tor
  and Arti each has a username of its own, which both put on a circuit of
  its own. Nym sends each packet on a path of its own and has no circuit,
  so its fetches ask for no authentication
  ([`benchmarks/anon-network/socks.py:42`](socks.py#L42 "connect")).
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
([`benchmarks/anon-network/summary.py:41`](summary.py#L41 "table")).
`summary.md` heads it with the commit, the date, the URL and the version
each client printed, and is written again after each client run with how
far the run got, so a run stopped by a time cap still leaves its table
([`benchmarks/anon-network/summary.py:62`](summary.py#L62 "write")). A failed fetch says how many
bytes came against the length of the pinned file, so a body cut short is
told from one with other bytes.

On 2026-12-22 at 599e418eb, on the AMD Ryzen 9 7900 machine of the
kernel figures, `run.py --clients tor,arti --reps 5 --fetches 10` ran in
35 minutes: every fetch brought the whole 33873831-byte file with its
pinned sha256, and none failed. The Nym row is from an earlier run at
8208fe30d that met a 2 hour cap in its fifth repetition, so it holds 4 of
5 repetitions and is partial until a run of Nym alone.

| Client | Bootstrap s, median (range) | Time to first byte ms, p50 / p90 | MiB/s, median (range) | Fetches | Failed |
|---|---|---|---|---|---|
| C Tor 0.4.9.18 | 5.2 (3.2-5.2) | 722 / 1003 | 3.8 (1.2-8.7) | 50 | 0 |
| Arti 2.9.0 | 3.5 (1.5-4.9) | 804 / 2059 | 1.8 (0.3-4.4) | 50 | 0 |
| Nym 1.1.91, partial | 1.7 (1.2-3.8) | 2738 / 3459 | 0.5 (0.4-0.7) | 40 | 0 |

In the earlier run four Arti fetches failed in one repetition, three with
a body whose sha256 differed from the pin and one read that timed out,
before failures logged their byte counts; none recurred here.

The tests run the fetch through a fake SOCKS5 proxy on the loopback that
serves the answer itself, the bootstrap watch and the Nym set-up against
stand-in programs, and the exit pick against a fixed node list
([`benchmarks/anon-network/test_anon.py:43`](test_anon.py#L43 "proxy")).

## Limits

- Nym fetches the 32.3 MiB file at about 0.5 MiB/s, near 11 minutes a
  repetition, so a run under a 2 hour cap takes `--clients nym` alone
  and `--clients tor,arti` in another.
- The live network varies by hour and by the relays a client picks, which
  is why the range is part of each figure and the clients take turns.
- The machine needs direct outbound TCP to Tor relays. A network that cuts
  the relay handshake leaves every bootstrap failed, and the table says so.
- A Nym run depends on the exit picked and the gateway its `init` picks;
  the address of each exit is in the log, and a run with another seed
  samples others.
- The machine needs outbound TCP to Nym gateways on their websocket ports,
  and HTTPS to the Nym API for the directory.
- The NONOS clients are booted under QEMU and timed by their own marks;
  that side is a later unit.

## Check it yourself

```sh
python3 -m unittest benchmarks/anon-network/test_anon.py \
  benchmarks/anon-network/test_clients.py benchmarks/anon-network/test_nym.py
bash benchmarks/anon-network/fetch_pins.sh <pins>
python3 benchmarks/anon-network/run.py --pins <pins> --reps 5 --fetches 10 --seed 0
cat target/anon-network/summary.md
```

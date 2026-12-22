# CMP-NET results

The figures of the CMP-NET row, on the host side. The method is in
[README.md](README.md).

## 2026-12-22

On 2026-12-22, on the AMD Ryzen 9 7900 machine of the kernel figures, 5
repetitions of 10 fetches were run of each client: C Tor and Arti together
at 599e418eb in 35 minutes, then Nym alone at 29ea4ee6c in 111 minutes,
its 5 exits picked with seed 0 from the 637 the directory listed.

| Client | Bootstrap s, median (range) | Time to first byte ms, p50 / p90 | MiB/s, median (range) | Fetches | Failed |
|---|---|---|---|---|---|
| C Tor 0.4.9.18 | 5.2 (3.2-5.2) | 722 / 1003 | 3.8 (1.2-8.7) | 50 | 0 |
| Arti 2.9.0 | 3.5 (1.5-4.9) | 804 / 2059 | 1.8 (0.3-4.4) | 50 | 0 |
| Nym 1.1.91 | 1.4 (1.1-1.9) | 3943 / 6616 | 0.5 (0.4-0.8) | 30 | 20 |

Every Tor and Arti fetch brought the whole 33873831-byte file with its
pinned sha256. Nym failed by exit, not by chance: two of its five exits
stalled every transfer partway, each fetch sending nothing for the 120 s
read timeout after 16.7 to 19.6 MB, while their client logged thousands
of messages it could not put in sequence; the other three carried every
fetch whole.

| Nym repetition | Exit | Fetches whole | MiB/s |
|---|---|---|---|
| 0 | BLuBDSCg... | 0 of 10 | stalled |
| 1 | 8SpqY3Af... | 10 of 10 | 0.65-0.76 |
| 2 | 7vJJCubw... | 0 of 10 | stalled |
| 3 | AcfpyxAQ... | 10 of 10 | 0.41-0.47 |
| 4 | J2oXYjn8... | 10 of 10 | 0.45-0.50 |

An earlier run, at 8208fe30d, also lost four Arti fetches in one
repetition before failures logged their byte counts; none recurred.

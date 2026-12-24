# No network card

What a person sees on a machine with no network card NØNOS can start. The
stack waits a minute for a wired or Wi-Fi driver, then says so on the
serial log, reports the lease state as no card, and never asks DHCP; the
Terminal and Settings then say there is no network card NØNOS can start on
this computer, never that an address is on its way.

## How it works

`run.py` runs `tools/nonos-drive` with QEMU's `--net off`, so the machine
has no network device at all, walks `no-card.steps` (setup, then `ping`,
`ifconfig` and the Settings Network page, each with a screenshot) and
judges the serial log
([`benchmarks/no-card/run.py`](run.py "verdict")):

- `NO-CARD: PASS` when every step happened, the log says
  `[NET-CORE] no network card started`, holds no `[NET-CORE] lease `, and no
  crash line;
- `NO-CARD: FAIL <why>` otherwise.

The screenshots are judged by eye: `ping.png` and `ifconfig.png` show "no
network card NØNOS can start on this computer", and `settings-network.png`
shows "No network card NØNOS can start on this computer".

    python3 benchmarks/no-card/run.py --image IMG --out target/no-card
    python3 -m unittest benchmarks/no-card/test_run.py

# Late link

What happens when the cable goes in only after the machine has booted. The
link of the machine's card is down from power-on; net.core waits for it,
binds the card the moment its link answers up, and DHCP leases on that
bind. Until then the Settings Network page says it is waiting for a cable or
a Wi-Fi network.

## How it works

`run.py` runs `tools/nonos-drive` with an IOMMU (virtio_net is not brought
up without one) and walks `late-link.steps`: `link:net0:down` before the
guest starts, setup, a screenshot of the Network page, then `link:net0:up`
and a wait for the lease and the mixnet gateway. It judges the serial log
([`benchmarks/late-link/run.py`](run.py "verdict")):

- `LATE-LINK: PASS` when every step happened, `[NET-CORE] bind: interface
  up on` and `[NET-CORE] lease` come after the desktop started, `[NET-NYM]
  gateway bound` comes after the lease, and nothing crashed;
- `LATE-LINK: FAIL <why>` otherwise.

The screenshots are judged by eye: `waiting.png` shows "Waiting for a cable
or a Wi-Fi network", and `connected.png` shows "Connected".

    python3 benchmarks/late-link/run.py --image IMG --out target/late-link
    python3 -m unittest benchmarks/late-link/test_run.py

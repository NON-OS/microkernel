# Boot lanes for 0.9.3

Steps for `tools/nonos-drive`, one file per lane, on a development image
(`tools/nonos-dev-image --profile standard`). Each names what it shows and
what a pass looks like. Run with the Intel IOMMU lane, as every lane here is:

    tools/nonos-drive --image <img> --out <dir> --qemu-arg=--lane --qemu-arg=iommu=intel \
      --qemu-arg=--fresh --steps tools/nonos_boot_lanes/<lane>.steps

| Lane | Extra QEMU lanes | What it shows | A pass |
|---|---|---|---|
| `coherence.steps` | none | A file mapped MAP_SHARED, as LMDB does: a write() seen through a read map, a write through a writable map seen by read(), an exec map of the file refused, both writes kept for the next program that opens it | the offline box's report, the `[BOX]` line the Terminal writes to the serial log, ends `exit=0 source=capsule_linux`: the program's exit status is a bit for each check that failed, and `coherence.png` shows `P first 0` and `P mask 0`; the typed line stays under the input limit of the Terminal |
| `monero.steps` | needs the network: the dev relay, or a machine whose QEMU user net reaches the internet | the ring database of Monero (LMDB, mapped shared): a ring set in one run of the wallet and printed in the next | no "Failed to initialize ring database"; `print_ring` shows the ring in both runs; `/root/.shared-ringdb` holds `data.mdb` and `lock.mdb` |
| `monero-sync.steps` | after the host network-enabled setup steps; needs real internet | The Monero wallet reaching a node through the SOCKS endpoint (127.0.0.1:9050) on the network setup chose (Nym or Tor) | `status` shows the height of the daemon; `refresh` scans blocks; no 'Failed to connect to daemon'. On Tor, ports 18081/18089 need anon-exit-ports (exits chosen by port) |
| `group.steps` | `--lane hda-beside-nic --lane nic=e1000e` | Two vendor drivers' devices in one isolation group, as the HP Wi-Fi sits beside its NVMe disk | on a standard image, which shares no group, serial shows `[VT-D] refused:` for the second claim and the e1000e comes up; on an image whose profile shares a group (`dev`, `qemu`), `[VT-D] shared: ... each in its own domain`, and both the HDA and the e1000e drivers come up |

Every lane also counts `[LOCK]`, unanswered calls and traps in `serial.log`;
all three should be 0.

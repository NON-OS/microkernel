## Join a Wi-Fi network

Open Settings and pick `Wi-Fi` in the sidebar. The page has four cards: `Wi-Fi` (the switch), `Connection`, `Networks` and `Saved networks`.

1. Check that the `Wi-Fi` switch is on. `W` flips it.
2. Press Enter to scan. The `Last join` row reads `Scanning...` until the driver answers. Networks are listed strongest first.
3. Move to a network with the arrow keys and press `C`, or click it.
4. A secured network opens a passphrase line. Type the passphrase, press Tab to show or hide what you typed, Enter to join, or Esc to cancel. Esc wipes what was typed.
5. The row reads `Joining <name>...`, then `Joined` or one of the errors listed below.
6. `D` leaves the network.

The page keeps its own keys:

| Key | What it does |
|---|---|
| `W` | Wi-Fi on or off. Off leaves the network and stops every scan and join. |
| Enter or Space | Scan. |
| `C` or a click | Join the highlighted network. |
| `D` | Leave the network. |
| `R` | Turn `Remember networks I join` on or off. |
| `F` | Forget the highlighted saved network. |
| Up and Down | Move through the scanned and saved networks. |
| Tab, `[` and `]` | Tab and `]` go to the next section, `[` to the previous one. |
| Esc | Close Settings, or cancel the passphrase. |

Each network sees its own hardware (MAC) address, made up for this machine and new on every boot. The address depends on the network name and its security (open, WPA2 or WPA3), so two networks cannot tell they met the same machine. A network sees the same address on every join within one boot. After a restart it sees a new device. So a router that reserves a lease or filters by MAC address cannot recognise this machine from one boot to the next. This release changed how the address is made, but that adds nothing to the change each restart already brings.

There is no Terminal command to scan or join Wi-Fi in this release. The network commands of the Terminal are `ping`, `ifconfig`, `nslookup`, `curl` and `nym`.

First-boot setup has its own Network step. It starts on `No network (default, private)`, so setup joins no Wi-Fi network unless you pick one. A plugged-in cable is used without asking, and setup says so when it sees a wired card. Setup says it for the e1000, RTL8139 and RTL8169 drivers too, which get no address in this release (see [Ethernet](wired.md#ethernet)).

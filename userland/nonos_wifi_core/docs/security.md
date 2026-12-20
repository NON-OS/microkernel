# nonos_wifi_core: keys, known attack classes and a hostile AP

This page covers where the keys live on soft-MAC and full-MAC chips, the known attack classes on 802.11 and how the crate meets each, and how SAE holds against a hostile access point.

## Keys and the chip

A soft-MAC chip is given no key: `Radio` has no way to take one, and the
station seals every data frame itself. A restarted chip therefore cannot
send the data of a link in the clear.

A driver that keys a `LinkStation` with `Ccmp::Hardware` hands the chip
plaintext for it to encrypt. The station refuses every such frame until
the driver says, with `chip_keys(true)`, that the chip holds the keys. It
refuses them again from `chip_keys(false)` until they are back:
- a firmware restart;
- a key install that failed or was never answered;
- a key cache cleared.

Only the EAPOL a handshake sends before any key is in place goes in the
clear.

Every orderly end wipes the keys of the station: the pairwise key, the group
keys, the IGTK, the BIGTK, and the supplicant that holds them.
`holds_keys` says whether any remain. A PMKSA comes only of a handshake
that finished.

## Known attack classes

- **Key reinstallation.**
  - A message 3 sent again is answered with message 4 and installs
    nothing.
  - A group key already in its slot keeps its replay counter, even when
    the AP hands it back after rotating away from it.
  - A repeated group key is never handed to the driver to install again.
  - No GTK, IGTK or BIGTK of all zeros is installed.
- **Fragments.** None is joined. Every frame with More Fragments set or
  a fragment number other than zero is refused, sealed or in the clear,
  so there is no fragment cache.
- **A-MSDU.** None is taken. The station negotiates no SPP A-MSDU, so the
  A-MSDU Present bit is not under the MIC, and every QoS frame with it
  set is refused.
- **EAPOL.** EAPOL goes to the supplicant, never to the stack. EAPOL to a
  group address is refused.
- **Channel switch.** No Channel Switch Announcement is acted on, in a
  beacon or an action frame, protected or not. When the AP really
  switches, the link ends on missed beacons and the station joins again
  by scanning.

## SAE against a hostile AP

- **The AP commit is checked before anything is computed from it:**
  - its group must be 19;
  - its scalar must lie in 1 < s < r;
  - its element must be on the curve, which the identity never is.
- **A reflected commit** (this station) is dropped.
- **Only group 19 is run.** An AP that asks for another group, weaker or
  not, ends the exchange.
- **Hash-to-element is used whenever the RSNXE of the AP offers it.**
- **Hunting and pecking**, for an AP that does not offer hash-to-element,
  runs exactly 40 rounds, whatever the password, and selects in constant
  time. A password with no element in them (a chance near 2^-40 for one
  pair of addresses) is refused rather than hunted for longer.
- **Anti-clogging requests** are answered at most three times.
- **The AP commit sent again** after this station confirmed draws its
  confirm again, the send-confirm counter one higher, at most three
  confirms in all. Any other commit then is ignored.
- **No PMK** is out before the confirm verifies of the AP.

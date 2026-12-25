# Real-hardware checklist: Intel Wi-Fi and the BE200 and BE201

The Intel Wi-Fi checks for a first boot, then the Wi-Fi 7 cards.

## Intel Wi-Fi on a first boot: ASUS NUC 15 Pro, ThinkPad T14 (Intel)

Which list below applies is read from the card, not the model name: the
first `[iwlwifi] pci 0x0000xxxx` line ([`identify.rs:62`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/identify.rs#L62 "Line")), or `lspci -nn -d 8086:` under Linux.
7740, a840, 4d40 (BE201) and 272b (BE200): the BE200 and BE201 list.
51f0, 51f1, 54f0, 7a70, 7af0, 7f70 (AX211, or an AX201 module on an Alder
or Raptor Lake platform, `so-a0-gf-a0-86` or `so-a0-hr-b0-84`): the BE200
list with that image. 7e40, 2729: the Meteor Lake list. 02f0, 06f0, 34f0,
3df0, 4df0, 43f0, a0f0 (AX201 CNVi): the 22000-family list. The image each
id takes is in [`carried.rs:29`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L29 "images"). Then, on every
one of them:

- [ ] Cold and warm: boot once from power-off (ten seconds unplugged) and
      once by rebooting straight from Windows or Linux with Wi-Fi in use.
      Both reach `radio up; passive scanning` ([`start.rs:38`](../../userland/capsule_driver_iwlwifi/src/server/radio/start.rs#L38 "Line")). If only the warm boot
      fails, note its step and detail: step 3 detail 1 (`the NIC never
      reported ready`: the previous system or the management engine still
      holds it), or step 7 detail 0x30 (`never raised ALIVE`) ([`outcome/text.rs:30-49`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/outcome/text.rs#L30-L49 "the NIC never reported ready")). Linux
      answers the second by removing and rescanning the PCI function, which
      this driver cannot; a cold power-off is the workaround.
- [ ] Probe: no step 4 refusal with detail 0x30000 (an RF id of type 0). A
      blank OTP is now named from the CRF id as Linux names it ([`probe.rs:7`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select/probe.rs#L7 "map_crf_id")); 0x30000
      means a CRF type Linux does not map either. Compare with Linux
      `Detected crf-id 0x..., cnv-id 0x..., wfpm id 0x...` line.
- [ ] Integrated AX211, AX201 on SO, Meteor Lake: `firmware alive` comes ([`report.rs:29`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/report.rs#L29 "text")).
      A step 7 detail 0x30 on these parts points at the image loader, which
      the driver now waits for back to back for up to 100 ms without
      sleeping, as Linux does ([`clock.rs:17`](../../userland/capsule_driver_iwlwifi/src/server/radio/clock.rs#L17 "SPIN_CAP")); keep the `secure boot status` line ([`alive.rs:52`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/alive.rs#L52 "text")).
- [ ] Regulatory: `up: N channels, tx ant A, regulatory 0x....` ([`finish.rs:53`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/finish.rs#L53 "text")): 0x5a5a
      ("ZZ", the world domain) when the firmware knows no country yet, else
      the two letters of the country (0x5553 "US"). In ZZ the 5 GHz channels are
      passive: join a 5 GHz network as well as a 2.4 GHz one. A 2.4 GHz join
      that works with a 5 GHz one that does not points here.
- [ ] Transmit power: no SAR, geographic SAR, PPAG, TAS or LARI table is
      sent (this driver reads no BIOS table, [`up.rs:24`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/up.rs#L24 "SAR"); Linux sends none of them on a
      machine without the tables, and the firmware then transmits at its
      NVM and PNVM limits). Note the signal of the joined network beside
      what Linux shows at the same spot.
- [ ] Panel: on any failure, a photo of the Settings Wi-Fi row, which reads
      `Intel Wi-Fi: stopped at N: <what> (0x<detail>)` ([`userland/capsule_settings/src/settings/ui/live_link.rs:39`](../../userland/capsule_settings/src/settings/ui/live_link.rs#L39 "Intel")); the step and detail
      table is [status.md](../drivers/wifi/iwlwifi/status.md). Step 8 detail
      0x01ggcc0w names the command (group gg, command cc) and how it ended
      (w: 1 timed out, 2 the error of the firmware, 3 too large, 4 busy).

## Intel BE200 and BE201

The iwlwifi driver BZ-family path (BE200 8086:272b; BE201 8086:a840, 7740,
4d40, [`family.rs:42`](../../userland/capsule_driver_iwlwifi/src/firmware/family.rs#L42 "Bz")) is host-proven only: it has never booted on either card. A first boot
is its test. The `[iwlwifi]` lines print on a development image (`Debug`
granted to the capsule); on another image read the same facts from the
status of the Settings Wi-Fi panel (stage, step, detail).

- [ ] What to boot: a `standard-dev` image at or after the BZ-family commit,
      on a machine with a BE200 card or a Lunar Lake or Arrow Lake laptop
      with a BE201. Wi-Fi on in the firmware settings; the RF-kill switch on.
- [ ] Before: if the machine runs Linux, save `lspci -nn -d 8086:` and
      `dmesg | grep -i iwlwifi` (the `Detected crf-id ..., cnv-id ...` and
      `loaded firmware version` lines).
- [ ] Identity: `[iwlwifi] pci 0x0000272b` (or `a840`, `7740`, `4d40`), then
      `[iwlwifi] firmware iwlwifi-gl-c0-fm-c0-92.ucode` (BE200) or
      `iwlwifi-bz-b0-fm-c0-92.ucode` (BE201) ([`first.rs:49`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/first.rs#L49 "Line"), [`blob.rs:37-38`](../../userland/capsule_driver_iwlwifi/src/firmware/blob.rs#L37-L38 "GlFm")). A `radio not up: ... (step 4,
      detail 0x...)` line instead names the refusal: 0x5000s a MAC step,
      0x7000s a radio step, 0x2xxxx a MAC type, 0x3xxxx a radio type.
- [ ] ALIVE: `[iwlwifi] firmware alive: status 0x0000cafe umac M.N sku 0x...`.
      If instead `radio not up: the firmware never raised ALIVE (step 7,
      detail 0x00000030)`, keep the `secure boot status: cpu1 ... cpu2 ...`
      line before it. Step 3 (`the MAC clock never came up`, [`outcome/text.rs:34`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/outcome/text.rs#L34 "the MAC clock never came up")) means the V2
      wake bits were not answered.
- [ ] PNVM: `platform NVM section 0x... given` or `no platform NVM section
      for this SKU: firmware defaults` ([`report.rs:39-41`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/report.rs#L39-L41 "Line")).
- [ ] NVM: `[iwlwifi] up: N channels, tx ant A, regulatory 0x....`, then
      `[iwlwifi] radio up; passive scanning`. Neither `joining off: the
      firmware runs another layout of command ...` nor `no randomness for a
      station address` should follow ([`report.rs:52-62`](../../userland/capsule_driver_iwlwifi/src/server/radio/bring/report.rs#L52-L62 "Line")).
- [ ] Scan: `[iwlwifi] first scan complete: N networks from M beacons` ([`sweep_end.rs:35`](../../userland/capsule_driver_iwlwifi/src/server/radio/sweep_end.rs#L35 "text"))
      within about ten seconds, and the Settings panel lists the networks in
      range.
- [ ] Join (WPA2, then WPA3 if an access point offers it): `[iwlwifi] join:
      port open; sent 4 recv N eapol 2 state 4 refused 0` (WPA3: `sent 5`, [`join/say.rs:26`](../../userland/capsule_driver_iwlwifi/src/server/radio/join/say.rs#L26 "text"));
      the panel reads Joined.
- [ ] DHCP: `[NET-CORE] bind: interface up on driver.iwlwifi0` ([`setup/log.rs:62`](../../userland/capsule_net_core/src/setup/log.rs#L62 "tag")), then a
      lease (`[NET-CORE] lease-status state=...`, [`userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs:31`](../../userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs#L31 "NET-CORE")); a page loads in the
      browser.
- [ ] Send back: the boot log (`log > boot-log.txt`), `log driver- exit >
      drivers.txt`, the Linux lines above if any, which card and laptop
      model, and the first `[iwlwifi]` line that differs from this list.
      The logs never carry a MAC address, SSID or BSSID from this driver.

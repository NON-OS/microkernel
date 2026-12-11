# linux.profanity through the development mirror, 25 October 2026

- **Run:** `make dev-image` (qemu-dev, with the development mirror) sealed with throwaway keys. `python3 tools/nonos-mirror-relay --cache target/mirror-cache` on the QEMU host (10.0.2.2:8080 to the guest), with 18 locked apps. QEMU (TCG), `tools/nonos-drive --qemu-arg=--fresh --qemu-arg=--lane --qemu-arg=iommu=intel`, a fresh disk, an amnesic session. Profanity installed from the Marketplace and run in the Terminal.
- **Install:**

      [LINUX-INSTALL] market says ready=1 index=1 url=1 publisher=1 validated=1 arch=1 attest=1, release: pinned
      [LINUX-INSTALL] started, in its release box linux.profanity
      [LINUX] mirror 10.0.2.2 is on the local network: reached directly
      [LINUX] mirror 10.0.2.2: /alpine/v3.20/community/x86_64/profanity-0.14.0-r1.apk, 414700 bytes
      [LINUX] provenance Verified: index signature and checksums match
      [LINUX] installed

  The installer fetched the two signed Alpine indexes and every package of the closure from the relay; "provenance Verified" appears once per package (31), and every "reached directly" names 10.0.2.2, which only a development-mirror build reaches directly. The listed package is 414,700 bytes, the size the lock pins.
- **Runs:** `linux profanity --version` prints "Profanity, version 0.14.0 … OMEMO support: Enabled, OTR support: Enabled (libotr 4.1.1)" and exits 0. `linux profanity -f /etc/nonos-box/p.log` shows the interface with its first-run text, status "offline" (`ui.png`), and `/quit` ends it with status 0. Both runs logged "[LINUX] its policy grants NET_ANON; this run has no network": a Terminal run is not restarted with the network role, so Profanity started there never reaches the network, as `docs/using/privacy-apps.md` says.
- **Not shown:** a refused write outside FILES_HOME (no refusal reached the serial log), a launch with the network, and the measured system-call set, which no proof job asked for yet. The home is removed at every exit, so an account and its OMEMO keys last one run.
- **Screenshots:** `ui.png`.

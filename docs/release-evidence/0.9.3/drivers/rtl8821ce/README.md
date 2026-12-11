# RTL8821CE: Wi-Fi on an HP laptop (real hardware)

- **Run:** a sealed 0.9.3 image on an HP laptop (Gemini Lake, Realtek RTL8821CE 10ec:c821, beside a Samsung NVMe disk), on a build with the isolation-group fix that lets two vendor drivers share an isolation group on a standard boot, so the Wi-Fi card can be claimed beside `driver.nvme0`.
- **Result:** `capsule_driver_rtl8821ce` brings the card up, scans and joins a network with the 0.9.3 kernel, as reported for that machine on 28 October 2026.
- **Limits:** the record is the written report; no serial log or screenshot exists for this run. The next run on that machine should keep `log rtl8821ce net-core > wifi.txt`, whose lines hold no address or SSID.

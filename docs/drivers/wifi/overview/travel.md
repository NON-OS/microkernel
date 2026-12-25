# How a scan and a join travel

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  Settings["app.settings"] --> Client["nonos_wifi_client"]
  Wizard["app.setup_wizard"] --> Client
  NetCore["net.core"] --> Client
  Client --> Rtl["driver.rtl8821ce0"]
  Client --> Iwl["driver.iwlwifi0"]
  NetCore -- frames --> Rtl
  NetCore -- frames --> Iwl
  Rtl --> Core["nonos_wifi_core"]
  Iwl --> Core
  Rtl --> Broker["hardware broker"]
  Iwl --> Broker
```

The Settings Wi-Fi panel (`app.settings`), the first-boot setup wizard (`app.setup_wizard`) and `net.core` all reach a driver through one library, `nonos_wifi_client`. Its `find` asks for `driver.rtl8821ce0` first and `driver.iwlwifi0` second, so a machine with both cards keeps the RTL8821CE ([`userland/nonos_wifi_client/src/driver/services.rs:34-40`](../../../../userland/nonos_wifi_client/src/driver/services.rs#L34-L40 "SERVICES"), `SERVICES`).

The kernel holds both driver endpoints: only `net.core`, the three Settings windows and the setup wizard may send to them ([`src/services/registry/held_cards.rs:51-55`](../../../../src/services/registry/held_cards.rs#L51-L55 "WIFI_STACK"), `WIFI_STACK`). Read more under [held endpoint](../../../overview/glossary-hardware-broker.md#held-endpoint).

The kernel starts a Wi-Fi driver only when the boot PCI scan found its chip: `spawn_iwlwifi` for any Intel network controller of subclass 0x80, and `spawn_rtl8821ce` for 10ec:b821 or 10ec:c821 ([`src/userspace/init/spawn_plan/drivers_wifi.rs:58-72`](../../../../src/userspace/init/spawn_plan/drivers_wifi.rs#L58-L72 "spawn_rtl8821ce")). The family comes from `classify_network` ([`src/hardware/inventory/classify_network.rs:31-40`](../../../../src/hardware/inventory/classify_network.rs#L31-L40 "classify_network")).

The 802.11 frames, the WPA3 SAE exchange, the WPA2 four-way and group key handshakes, CCMP and the receive checks run in the shared crate `nonos_wifi_core`; each driver implements its `LinkPort` and `KeyStore` traits over its own rings ([`userland/nonos_wifi_core/src/lib.rs:20-28`](../../../../userland/nonos_wifi_core/src/lib.rs#L20-L28 "KeyStore")). IP, DHCP and DNS stay in `net.core`, which binds an up Wi-Fi link before any wired one (`userland/capsule_net_core/src/setup/candidates.rs:19-24`, `WIFI_NICS`).

## The control protocol

Every request starts with a 10-byte header: the tag `0x57494649`, an operation and a request id ([`userland/nonos_wifi_client/src/driver/reply.rs:10-18`](../../../../userland/nonos_wifi_client/src/driver/reply.rs#L10-L18 "WIFI_MAGIC"), `WIFI_MAGIC`).

| Operation | Number | How long the client waits |
|---|---|---|
| connect | 1 | 30 s, `CONNECT_TIMEOUT_MS` ([`userland/nonos_wifi_client/src/driver/connect.rs:23`](../../../../userland/nonos_wifi_client/src/driver/connect.rs#L23 "NO_REPLY")) |
| disconnect | 2 | 2 s, `DISCONNECT_TIMEOUT_MS` ([`userland/nonos_wifi_client/src/driver/link.rs:20`](../../../../userland/nonos_wifi_client/src/driver/link.rs#L20 "DISCONNECT_TIMEOUT_MS")) |
| scan | 3 | 15 s, `SCAN_TIMEOUT_MS` ([`userland/nonos_wifi_client/src/driver/scan.rs:18`](../../../../userland/nonos_wifi_client/src/driver/scan.rs#L18 "SCAN_TIMEOUT_MS")) |
| status | 4 | 500 ms, `STATUS_TIMEOUT_MS` ([`userland/nonos_wifi_client/src/driver/stage.rs:15`](../../../../userland/nonos_wifi_client/src/driver/stage.rs#L15 "STATUS_TIMEOUT_MS")) |
| link | 5 | 500 ms, `LINK_TIMEOUT_MS` ([`userland/nonos_wifi_client/src/driver/link.rs:19`](../../../../userland/nonos_wifi_client/src/driver/link.rs#L19 "LINK_TIMEOUT_MS")) |

A join body is `[ssid_len][ssid][pass_len][pass][flags]`. Flag bit 0 says the network was saved as WPA3, so the driver joins it with SAE or not at all; bit 1 says it is hidden ([`userland/nonos_wifi_client/src/join_wire/join_body.rs:31-32`](../../../../userland/nonos_wifi_client/src/join_wire/join_body.rs#L31-L32 "FLAG_WPA3_ONLY"), `FLAG_WPA3_ONLY`, `FLAG_HIDDEN`). The request buffer that carried the passphrase is wiped before the call returns ([`userland/nonos_wifi_client/src/join_wire/join_body.rs:32`](../../../../userland/nonos_wifi_client/src/join_wire/join_body.rs#L32 "FLAG_HIDDEN"), `wipe`).

Both drivers answer a scan at once from the list their background scan keeps. That list holds at most 16 networks, drops a network not heard for 3 sweeps, and when full lets a newly heard network replace the weakest listed if it is stronger, so with more networks in range the strongest are shown ([`userland/nonos_wifi_core/src/scan_list/max_results.rs:35-47`](../../../../userland/nonos_wifi_core/src/scan_list/max_results.rs#L35-L47 "MAX_RESULTS"), `MAX_RESULTS`, `MAX_AGE`).

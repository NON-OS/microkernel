# Code map: userland

`userland/` holds everything that runs in ring 3, the host proof crates that test it, and the libraries both share ([userland](../../userland/README.md)). Its 665 directories fall into 13 families by prefix and role; this page counts each family and lists the small ones, and the four large ones have their own pages. Back to the [code map](README.md).

Sizes are tracked files and newline counts from `git ls-files`, every file included, binary files too, taken on 2026-12-20. `userland/` as a whole is 50,397 files and 3,833,783 lines.

## The families

| Family | Dirs | Files | Lines | What it is | Members |
|---|--:|--:|--:|---|---|
| `capsule_*` apps and services | 123 | 11,950 | 729,153 | The capsules that are not drivers: desktop apps, system services and tools. Each is declared once in its `Capsule.mk` and built and signed by the image build [`userland/capsule_hello/Capsule.mk:18`](../../userland/capsule_hello/Capsule.mk#L18 "include"). | [list](capsules.md#apps-and-services) |
| `capsule_driver_*` drivers | 67 | 5,617 | 279,078 | Driver capsules: each claims its device through the kernel broker and runs in ring 3 ([drivers](../drivers/README.md)); every one carries a `Capsule.mk` with its capability word [`userland/capsule_driver_ac97/Capsule.mk:18`](../../userland/capsule_driver_ac97/Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS"). | [list](capsules.md#drivers) |
| `nonos_*` libraries | 137 | 8,464 | 507,559 | Crates more than one capsule links, and the native runtime stack that no capsule uses yet [`userland/README.md:19`](../../userland/README.md#L19 "nonos_socket"), [`userland/README.md:17`](../../userland/README.md#L17 "nonos_runtime"). | [list](libraries.md) |
| `*_proofs` proof crates | 268 | 15,451 | 1,486,094 | Host crates that mount real kernel or capsule source by `#[path]` and test it with `cargo test` [`userland/README.md:60`](../../userland/README.md#L60 "_proofs"). | [list](proofs.md) |
| `nsh_*` nsh/1 | 10 | 361 | 24,120 | The nsh/1 remote shell: wire, crypto, client, server, roles and host checks ([nsh](../nsh/README.md)) [`userland/nsh_wire/README.md:3`](../../userland/nsh_wire/README.md#L3 "nsh"). | [list](#nsh1) |
| `tide_*` Tide | 7 | 1,486 | 35,085 | Tide, the local inference engine behind `engine.tide`, with its ABI, text side, mesh and host builds ([Tide](../userland/tide/README.md)) [`userland/tide_engine/README.md:3`](../../userland/tide_engine/README.md#L3 "Tide"). | [list](#tide) |
| `city_*` the City | 5 | 502 | 35,557 | The City the agents build, drawn from the NEVL event log, and the Agora where cities meet over Nym ([City](../userland/city/README.md)) [`userland/city_scene/README.md:3`](../../userland/city_scene/README.md#L3 "City"). | [list](#the-city) |
| `shield_*` NOX Shield | 4 | 841 | 31,875 | The NOX Shield wallet core the `nonos.shield` capsule runs, its shielded pool and its wire [`userland/shield_core/README.md:3`](../../userland/shield_core/README.md#L3 "shield"). | [list](#nox-shield) |
| `agent_*`, `agentproof_*` agents | 5 | 333 | 26,111 | The agents, the task graph they are held to, and the AgentProof box policy and receipt ([agents](../userland/agents/README.md)) [`userland/agent_graph/README.md:3`](../../userland/agent_graph/README.md#L3 "agents"). | [list](#agents) |
| `*_proto` wire formats | 8 | 1,439 | 21,853 | Wire formats between a capsule and its clients, written once for both sides [`userland/audio_proto/README.md:3`](../../userland/audio_proto/README.md#L3 "nonos_audio_proto"). | [list](#wire-formats) |
| Runtime and app framework | 7 | 1,257 | 79,552 | The userland libc almost every capsule links, the SDK, the app framework and toolkit, and host packaging ([libc](../userland/libc.md)) [`userland/libc/README.md:3`](../../userland/libc/README.md#L3 "libc"). | [list](#runtime-and-app-framework) |
| Linux personality and vendored sources | 5 | 1,829 | 532,022 | The Linux programs the Linux personality runs, the guests that test it, and vendored third-party sources ([Linux personality](../userland/linux-personality.md)) [`userland/README.md:20`](../../userland/README.md#L20 "linux_userland"). | [list](#linux-personality-and-vendored-sources) |
| Standalone libraries | 19 | 861 | 45,519 | Single-purpose crates without a family prefix: codecs, records, route and policy readers [`userland/inflate/README.md:3`](../../userland/inflate/README.md#L3 "nonos_inflate"). | [list](#standalone-libraries) |
| Total | 665 | 50,391 | 3,833,578 | Six files sit at the top of `userland/` itself: the README, three target specs, `apps.list` and `rb1.txt`. | |

## nsh/1

| Member | Member | Member | Member |
|---|---|---|---|
| [nsh_attest](../../userland/nsh_attest/README.md) | [nsh_client](../../userland/nsh_client/README.md) | [nsh_crypto](../../userland/nsh_crypto/README.md) | [nsh_cvm](../../userland/nsh_cvm/README.md) |
| [nsh_ek](../../userland/nsh_ek/README.md) | [nsh_front_wire](../../userland/nsh_front_wire/README.md) | [nsh_record_store](../../userland/nsh_record_store/README.md) | [nsh_roles](../../userland/nsh_roles/README.md) |
| [nsh_server](../../userland/nsh_server/README.md) | [nsh_wire](../../userland/nsh_wire/README.md) |  |  |

## Tide

| Member | Member | Member | Member |
|---|---|---|---|
| [tide_abi](../../userland/tide_abi/README.md) | [tide_bench](../../userland/tide_bench/README.md) | [tide_engine](../../userland/tide_engine/README.md) | [tide_mesh](../../userland/tide_mesh/README.md) |
| [tide_serve](../../userland/tide_serve/README.md) | [tide_text](../../userland/tide_text/README.md) | [tide_wasm](../../userland/tide_wasm/README.md) |  |

## The City

| Member | Member | Member | Member |
|---|---|---|---|
| [city_agora](../../userland/city_agora/README.md) | [city_feed](../../userland/city_feed/README.md) | [city_neon](../../userland/city_neon/README.md) | [city_scene](../../userland/city_scene/README.md) |
| [city_sense](../../userland/city_sense/README.md) |  |  |  |

## NOX Shield

| Member | Member | Member | Member |
|---|---|---|---|
| [shield_core](../../userland/shield_core/README.md) | [shield_pool_chain](../../userland/shield_pool_chain/README.md) | [shield_pool_wallet](../../userland/shield_pool_wallet/README.md) | [shield_wire](../../userland/shield_wire/README.md) |

## Agents

| Member | Member | Member | Member |
|---|---|---|---|
| [agent_forge](../../userland/agent_forge/README.md) | [agent_graph](../../userland/agent_graph/README.md) | [agent_tokens](../../userland/agent_tokens/README.md) | [agentproof_policy](../../userland/agentproof_policy/README.md) |
| [agentproof_receipt](../../userland/agentproof_receipt/README.md) |  |  |  |

## Wire formats

| Member | Member | Member | Member |
|---|---|---|---|
| [audio_proto](../../userland/audio_proto/README.md) | [bt_proto](../../userland/bt_proto/README.md) | [launch_proto](../../userland/launch_proto/README.md) | [market_proto](../../userland/market_proto/README.md) |
| [marketplace_abi](../../userland/marketplace_abi/README.md) | [payment_proto](../../userland/payment_proto/README.md) | [policy_proto](../../userland/policy_proto/README.md) | [settle_proto](../../userland/settle_proto/README.md) |

## Runtime and app framework

| Member | Member | Member | Member |
|---|---|---|---|
| [app_skeleton](../../userland/app_skeleton/README.md) | [i2c_proofs_libc_shim](../../userland/i2c_proofs_libc_shim/README.md) | [libc](../../userland/libc/README.md) | [platform](../../userland/platform/README.md) |
| [sdk](../../userland/sdk/README.md) | [tool_install](../../userland/tool_install/README.md) | [toolkit](../../userland/toolkit/README.md) |  |

## Linux personality and vendored sources

| Member | Member | Member | Member |
|---|---|---|---|
| [linux_guests](../../userland/linux_guests/README.md) | [linux_net_grant](../../userland/linux_net_grant/README.md) | [linux_userland](../../userland/linux_userland/README.md) | [upstream-src](../../userland/upstream-src/README.md) |
| `vendor` (no README) |  |  |  |

## Standalone libraries

| Member | Member | Member | Member |
|---|---|---|---|
| `assets` (no README) | [attest_receipt](../../userland/attest_receipt/README.md) | [base64](../../userland/base64/README.md) | [compositor](../../userland/compositor/README.md) |
| [docs_core](../../userland/docs_core/README.md) | [hid_decode](../../userland/hid_decode/README.md) | [htp_time](../../userland/htp_time/README.md) | [hwreport_seal](../../userland/hwreport_seal/README.md) |
| [inflate](../../userland/inflate/README.md) | [isolation_stark](../../userland/isolation_stark/README.md) | [openpgp](../../userland/openpgp/README.md) | [policy_client](../../userland/policy_client/README.md) |
| [roughtime](../../userland/roughtime/README.md) | [route_choice](../../userland/route_choice/README.md) | [route_proof](../../userland/route_proof/README.md) | [sent_ledger](../../userland/sent_ledger/README.md) |
| [world_record](../../userland/world_record/README.md) | [xz](../../userland/xz/README.md) | [zstd](../../userland/zstd/README.md) |  |

## Limits

- The family is assigned by directory name only. A crate whose name and role differ (for example `i2c_proofs_libc_shim`, a host stand-in for the libc used by the I2C proof crates [`userland/i2c_proofs_libc_shim/README.md:3`](../../userland/i2c_proofs_libc_shim/README.md#L3 "nonos_libc")) sits with the role, not the prefix.
- `userland/README.md` counts 191 `Capsule.mk` files and 268 proof crates ([`userland/README.md:14-16`](../../userland/README.md#L14-L16 "Capsule.mk")), as the tree holds on 2026-12-20.

## Check it yourself

```sh
git ls-files userland | awk -F/ 'NF>2{print $2}' | sort -u | wc -l
git ls-files userland | awk -F/ 'NF>2{print $2}' | sort -u | grep -c '_proofs$'
```

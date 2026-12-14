# Capsules: n to r

Part of the [generated reference](README.md).

36 capsules, by slug. Required caps are granted at spawn; optional caps may be granted on request, up to the ceiling. A dev-only capsule never ships in a release image.

`python3 tools/doc_ref/doc_ref.py` writes this page from `tools/nix/capsules.json` and `abi/caps.toml`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Capsule | Source | Required caps | Optional caps | Service endpoint | Dev only |
|---|---|---|---|---|---|
| `net-anon` | `userland/capsule_net_anon` | NETWORK, IPC, MEMORY, CRYPTO | DEBUG | `service:4484:net.anon` | no |
| `net-core` | `userland/capsule_net_core` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, REGISTER_SERVICE | DEBUG | `service:4480:net.core` | no |
| `net-dhcp` | `userland/capsule_net_dhcp` | NETWORK, IPC, MEMORY | DEBUG | `service:4440:net.dhcp.client` | no |
| `net-dns` | `userland/capsule_net_dns` | NETWORK, IPC, MEMORY | none | `service:4450:net.dns` | no |
| `net-ip` | `userland/capsule_net_ip` | NETWORK, IPC, MEMORY | none | `service:4402:net.ip` | no |
| `net-l2` | `userland/capsule_net_l2` | NETWORK, IPC, MEMORY | none | `service:4400:net.l2` | no |
| `net-ntp` | `userland/capsule_net_ntp` | NETWORK, IPC, MEMORY, TIME_SET | DEBUG | `service:4482:net.ntp.client` | no |
| `net-nym` | `userland/capsule_net_nym` | NETWORK, IPC, MEMORY, CRYPTO | DEBUG | `service:4470:net.nym` | no |
| `net-raw` | `userland/capsule_net_raw` | CORE_EXEC, IPC, MEMORY, RAW_NET_INJECT, RAW_NET_CAPTURE | DEBUG | `service:4452:net.raw` | yes |
| `net-sockets` | `userland/capsule_net_sockets` | NETWORK, IPC, MEMORY | DEBUG | `service:4460:net.sockets` | no |
| `net-tcp` | `userland/capsule_net_tcp` | NETWORK, IPC, MEMORY | none | `service:4430:net.tcp` | no |
| `net-udp` | `userland/capsule_net_udp` | NETWORK, IPC, MEMORY | none | `service:4420:net.udp` | no |
| `nonos-install` | `userland/capsule_nonos_install` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM | none | `service:4956:app.nonos_install` | no |
| `nox-probe` | `userland/capsule_nox_probe` | CORE_EXEC, IPC, MEMORY | DEBUG | `service:5208:nox_probe` | yes |
| `nox-settle` | `userland/capsule_nox_settle` | NETWORK, IPC, MEMORY, CRYPTO | none | `service:5200:nox_settle` | no |
| `nsh-attest` | `userland/capsule_nsh_attest` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, ATTEST_READ, ENROL | DEBUG | `service:4486:nsh.attest` | no |
| `nsh-front` | `userland/capsule_nsh_front` | CORE_EXEC, NETWORK, IPC, MEMORY | DEBUG | `service:4488:nsh.front` | no |
| `ocaml-test` | `userland/capsule_ocaml_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5254:tool.ocaml-test` | yes |
| `pastel` | `userland/capsule_pastel` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4904:tool.pastel` | no |
| `payment` | `userland/capsule_payment` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, KEYRING | none | `service:4114:payment` | no |
| `perl-test` | `userland/capsule_perl_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5250:tool.perl-test` | yes |
| `php-test` | `userland/capsule_php_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5252:tool.php-test` | yes |
| `policy` | `userland/capsule_policy` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, POLICY_PUSH | DEBUG | `service:4108:policy` | no |
| `power` | `userland/capsule_power` | IPC, MEMORY, POWER_CONTROL | none | `service:4448:power` | no |
| `process-manager` | `userland/capsule_process_manager` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, PROCESS_CONTROL | DEBUG | `service:4736:app.process_manager` | no |
| `proof-io` | `userland/capsule_proof_io` | IPC, MEMORY | DEBUG | `service:4500:proof_io` | no |
| `prove` | `userland/capsule_prove` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, STREAM_IMPORT, DEVICE_SECRET | DEBUG, ATTEST_READ | `service:4950:app.prove` | no |
| `prove-fetch` | `userland/capsule_prove_fetch` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO | DEBUG | `service:5202:nonos.prove.fetch` | no |
| `qrgen` | `userland/capsule_qrgen` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | none | `service:4924:com.example.qrgen` | no |
| `r-test` | `userland/capsule_r_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5274:tool.r-test` | yes |
| `ramfs` | `userland/capsule_ramfs` | IPC, MEMORY, CRYPTO | none | `service:4096:ramfs` | no |
| `recon-probe` | `userland/capsule_recon_probe` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5210:tool.recon-probe` | no |
| `records` | `userland/capsule_records` | NETWORK, IPC, MEMORY, FILE_SYSTEM, STREAM_IMPORT | DEBUG | `service:5238:records.probe` | yes |
| `ripgrep` | `userland/capsule_ripgrep` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4820:tool.ripgrep` | no |
| `ruby-test` | `userland/capsule_ruby_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5248:tool.ruby-test` | yes |
| `rustc-test` | `userland/capsule_rustc_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5264:tool.rustc-test` | yes |

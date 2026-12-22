# Capsules: s to z

Part of the [generated reference](README.md).

33 capsules, by slug. Required caps are granted at spawn; optional caps may be granted on request, up to the ceiling. A dev-only capsule never ships in a release image.

`python3 tools/doc_ref/doc_ref.py` writes this page from `tools/nix/capsules.json` and `abi/caps.toml`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Capsule | Source | Required caps | Optional caps | Service endpoint | Dev only |
|---|---|---|---|---|---|
| `sd` | `userland/capsule_sd` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4822:tool.sd` | no |
| `settings` | `userland/capsule_settings` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, DEVICE_ENUM | DEBUG | `service:4728:app.settings` | no |
| `setup-wizard` | `userland/capsule_setup_wizard` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, ENROL_DEV_ROOT, KEYRING | DEBUG | `service:4794:app.setup_wizard` | no |
| `sh` | `userland/capsule_sh` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:5236:tool.sh` | yes |
| `shield` | `userland/capsule_shield` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM | DEBUG | `service:5012:nonos.shield` | no |
| `shield-vectors` | `userland/capsule_shield_vectors` | CORE_EXEC, IPC, MEMORY | DEBUG | `service:4988:shield_vectors` | yes |
| `simplex-ui` | `userland/capsule_simplex_ui` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:5014:app.simplex` | no |
| `socks5` | `userland/capsule_socks5` | NETWORK, IPC, MEMORY | DEBUG | `service:4908:net.socks5` | no |
| `spawn-proof` | `userland/capsule_spawn_proof` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | NETWORK, CRYPTO, DEBUG, ENROL_DEV_ROOT, LOCAL_SIGN, PROCESS_SPAWN | `service:4506:spawn_proof` | yes |
| `stage-pad` | `userland/capsule_stage_pad` | CORE_EXEC, IPC, MEMORY | none | `service:5280:test.stage_pad` | yes |
| `stage-page` | `userland/capsule_stage_page` | CORE_EXEC, IPC, MEMORY | none | `service:5286:test.stage_page` | yes |
| `stage-reaper` | `userland/capsule_stage_reaper` | CORE_EXEC, IPC, MEMORY, DEBUG, PROCESS_CONTROL | none | `service:5292:test.stage_reaper` | yes |
| `std-proof` | `userland/capsule_std_proof` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:4502:std_proof` | no |
| `std-tests` | `userland/capsule_std_tests` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, PROCESS_SPAWN | DEBUG | `service:4532:std_tests` | yes |
| `swift-embedded-test` | `userland/capsule_swift_embedded_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5276:tool.swift-embedded-test` | yes |
| `terminal` | `userland/capsule_terminal` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, SPAWN_WINDOW, APP_INSTALL, ATTEST_READ | DEBUG | `service:4722:app.terminal` | no |
| `test262` | `userland/capsule_test262` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5220:tool.test262` | yes |
| `text-editor` | `userland/capsule_text_editor` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4726:app.text_editor` | no |
| `tide` | `userland/capsule_tide` | IPC, MEMORY, FILE_SYSTEM, GRAPHICS_SURFACE_CREATE, STORE_WRITE, STREAM_IMPORT | DEBUG | `service:4620:engine.tide` | yes |
| `tokei` | `userland/capsule_tokei` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4910:tool.tokei` | no |
| `tokio-smoke` | `userland/capsule_tokio_smoke` | CORE_EXEC, NETWORK, IPC, MEMORY | DEBUG | `service:4504:tokio_smoke` | no |
| `toolkit` | `userland/toolkit` | CORE_EXEC, IPC, MEMORY | none | `service:4610:toolkit` | no |
| `user-files` | `userland/capsule_user_files` | IPC, MEMORY, USER_FILES | none | `service:4424:user_files` | no |
| `vfs` | `userland/capsule_vfs` | IPC, MEMORY, STORE_WRITE | DEBUG | `service:4104:vfs_pool` | no |
| `video-player` | `userland/capsule_video_player` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, GRAPHICS_SURFACE_MAP | DEBUG | `service:4926:app.video_player` | no |
| `wallet-nonos` | `userland/capsule_wallet_nonos` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, KEYRING | DEBUG | `service:4734:app.nonos_wallet` | no |
| `wallpaper` | `userland/capsule_wallpaper` | IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4340:wallpaper` | no |
| `wallpaper_catalog` | `userland/capsule_wallpaper_catalog` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4110:wallpaper_catalog` | no |
| `wasm` | `userland/capsule_wasm` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5218:tool.wasm` | yes |
| `wasm-spec` | `userland/capsule_wasm_spec` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, PROCESS_SPAWN | DEBUG | `service:5232:wasm_spec` | yes |
| `wm` | `userland/capsule_wm` | IPC, MEMORY | none | `service:4330:wm` | no |
| `zig-std` | `userland/capsule_zig_std` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5226:tool.zig-std` | yes |
| `zig-test` | `userland/capsule_zig_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5224:tool.zig-test` | yes |

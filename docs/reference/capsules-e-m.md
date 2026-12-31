# Capsules: e to m

Part of the [generated reference](README.md).

56 capsules, by slug. Required caps are granted at spawn; optional caps may be granted on request, up to the ceiling. A dev-only capsule never ships in a release image.

`python3 tools/doc_ref/doc_ref.py` writes this page from `tools/nix/capsules.json` and `abi/caps.toml`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Capsule | Source | Required caps | Optional caps | Service endpoint | Dev only |
|---|---|---|---|---|---|
| `echo` | `userland/capsule_echo` | CORE_EXEC, IPC, MEMORY | none | `service:5234:tool.echo` | yes |
| `egui_proof` | `userland/capsule_egui_proof` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | none | `service:4918:app.egui_proof` | no |
| `elixir-test` | `userland/capsule_elixir_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5268:tool.elixir-test` | yes |
| `entropy` | `userland/capsule_entropy` | IPC, MEMORY | none | `service:4100:entropy_pool` | no |
| `erlang-test` | `userland/capsule_erlang_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5256:tool.erlang-test` | yes |
| `file-manager` | `userland/capsule_file_manager` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4724:app.file_manager` | no |
| `game_2048` | `userland/capsule_game_2048` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | none | `service:4920:com.example.game_2048` | no |
| `go-proof` | `userland/capsule_go_proof` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM, PROCESS_SPAWN | DEBUG | `service:4552:go_proof` | yes |
| `go-std` | `userland/capsule_go_std` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5266:tool.go-std` | yes |
| `go-test` | `userland/capsule_go_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5270:tool.go-test` | yes |
| `go-tests` | `userland/capsule_go_tests` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM, PROCESS_SPAWN | DEBUG | `service:4544:go_tests` | yes |
| `grex` | `userland/capsule_grex` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4900:tool.grex` | no |
| `gui_demo` | `userland/capsule_gui_demo` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | none | `service:4916:com.example.gui_demo` | no |
| `haskell-test` | `userland/capsule_haskell_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5272:tool.haskell-test` | yes |
| `hello` | `userland/capsule_hello` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4810:app.hello` | no |
| `huniq` | `userland/capsule_huniq` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4912:tool.huniq` | no |
| `image-codec` | `userland/capsule_image_codec` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, GRAPHICS_SURFACE_MAP | none | `service:4412:image_codec` | no |
| `image-viewer` | `userland/capsule_image_viewer` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, GRAPHICS_SURFACE_MAP | DEBUG | `service:4746:app.image_viewer` | no |
| `input-probe` | `userland/capsule_input_probe` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE | none | `service:4792:app.input_probe` | no |
| `input-proof` | `userland/capsule_input_proof` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4790:app.input_proof` | no |
| `input-router` | `userland/capsule_input_router` | IPC, MEMORY, INPUT_CONSUMER | none | `service:4320:input_router` | no |
| `install` | `userland/capsule_install` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, DEVICE_ENUM, STORE_WRITE, ATTEST_READ | DEBUG | `service:4932:app.install` | no |
| `install-cli` | `userland/tool_install` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, DEVICE_ENUM, STORE_WRITE | DEBUG | `service:4934:tool.install` | no |
| `installer` | `userland/capsule_installer` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, SPAWN_BROKER | none | `service:4112:installer` | no |
| `java-test` | `userland/capsule_java_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5258:tool.java-test` | yes |
| `jsonxf` | `userland/capsule_jsonxf` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4906:tool.jsonxf` | no |
| `keyring` | `userland/capsule_keyring` | IPC, MEMORY, CRYPTO, KEYRING | none | `service:4098:keyring` | no |
| `lab-probe` | `userland/capsule_lab_probe` | CORE_EXEC, IPC, MEMORY, RAW_NET_INJECT, RAW_NET_CAPTURE | DEBUG | `service:4454:lab.probe` | yes |
| `libc-test` | `userland/capsule_libc_test` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM | DEBUG, PROCESS_SPAWN | `service:5214:tool.libc-test` | no |
| `libcxx-test` | `userland/capsule_libcxx_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5222:tool.libcxx-test` | yes |
| `linux` | `userland/capsule_linux` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, DEBUG, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, STORE_WRITE, FOREIGN_EXEC | NETWORK, KEYRING, LOCAL_SIGN, STREAM_IMPORT | `service:4936:app.linux` | no |
| `linux-userland-fd` | `userland/linux_userland` | none | none | `service:5176:linux.userland.fd` | no |
| `linux-userland-gojq` | `userland/linux_userland` | none | none | `service:5178:linux.userland.gojq` | no |
| `linux-userland-john` | `userland/linux_userland` | none | none | `service:5162:linux.userland.john` | no |
| `linux-userland-jq` | `userland/linux_userland` | none | none | `service:5168:linux.userland.jq` | no |
| `linux-userland-lua` | `userland/linux_userland` | none | none | `service:5152:linux.userland.lua` | no |
| `linux-userland-make` | `userland/linux_userland` | none | none | `service:5184:linux.userland.make` | no |
| `linux-userland-mruby` | `userland/linux_userland` | none | none | `service:5172:linux.userland.mruby` | no |
| `linux-userland-nano` | `userland/linux_userland` | none | none | `service:5182:linux.userland.nano` | no |
| `linux-userland-openssl` | `userland/linux_userland` | none | none | `service:5186:linux.userland.openssl` | no |
| `linux-userland-perl` | `userland/linux_userland` | none | none | `service:5180:linux.userland.perl` | no |
| `linux-userland-python3` | `userland/linux_userland` | none | none | `service:5150:linux.userland.python3` | no |
| `linux-userland-qjs` | `userland/linux_userland` | none | none | `service:5166:linux.userland.qjs` | no |
| `linux-userland-qwenchat` | `userland/linux_userland` | none | none | `service:5156:linux.userland.qwenchat` | no |
| `linux-userland-qwenchatv1` | `userland/linux_userland` | none | none | `service:5160:linux.userland.qwenchatv1` | no |
| `linux-userland-qwenchatv2` | `userland/linux_userland` | none | none | `service:5158:linux.userland.qwenchatv2` | no |
| `linux-userland-rg` | `userland/linux_userland` | none | none | `service:5174:linux.userland.rg` | no |
| `linux-userland-sqlite3` | `userland/linux_userland` | none | none | `service:5164:linux.userland.sqlite3` | no |
| `linux-userland-tclsh` | `userland/linux_userland` | none | none | `service:5170:linux.userland.tclsh` | no |
| `linux-userland-zstd` | `userland/linux_userland` | none | none | `service:5154:linux.userland.zstd` | no |
| `linux_box` | `userland/capsule_linux_box` | CORE_EXEC, IPC, MEMORY, CRYPTO, FILE_SYSTEM, FOREIGN_EXEC | DEBUG | `service:5016:app.linux.box` | yes |
| `login` | `userland/capsule_login` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, KEYRING | none | `service:4416:login` | no |
| `lua-test` | `userland/capsule_lua_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5244:tool.lua-test` | yes |
| `market` | `userland/capsule_market` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4106:market.index` | no |
| `mdview` | `userland/capsule_mdview` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | none | `service:4922:com.example.mdview` | no |
| `model-fetch` | `userland/capsule_model_fetch` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, STREAM_IMPORT | none | `service:4960:tool.model-fetch` | no |

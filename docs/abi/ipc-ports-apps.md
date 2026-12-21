# IPC: service ports 4610 to 5277

Part of [IPC](ipc.md).

Ports 4610 to 5277 of the [well-known service ports](ipc-ports.md#well-known-service-ports).

| Port | Service | Reply port | Capsule |
|---|---|---|---|
| [4610](../../userland/toolkit/Capsule.mk#L8 "service:4610") | `toolkit` | [4611](../../userland/toolkit/Capsule.mk#L9 "reply:4611") | `toolkit` |
| [4620](../../userland/capsule_tide/Capsule.mk#L8 "service:4620") | `engine.tide` | [4621](../../userland/capsule_tide/Capsule.mk#L9 "reply:4621") | `capsule_tide` |
| [4710](../../userland/capsule_about/Capsule.mk#L8 "service:4710") | `app.about` | [4711](../../userland/capsule_about/Capsule.mk#L9 "reply:4711") | `capsule_about` |
| [4720](../../userland/capsule_calculator/Capsule.mk#L8 "service:4720") | `app.calculator` | [4721](../../userland/capsule_calculator/Capsule.mk#L9 "reply:4721") | `capsule_calculator` |
| [4722](../../userland/capsule_terminal/Capsule.mk#L8 "service:4722") | `app.terminal` | [4723](../../userland/capsule_terminal/Capsule.mk#L9 "reply:4723") | `capsule_terminal` |
| [4724](../../userland/capsule_file_manager/Capsule.mk#L8 "service:4724") | `app.file_manager` | [4725](../../userland/capsule_file_manager/Capsule.mk#L9 "reply:4725") | `capsule_file_manager` |
| [4726](../../userland/capsule_text_editor/Capsule.mk#L8 "service:4726") | `app.text_editor` | [4727](../../userland/capsule_text_editor/Capsule.mk#L9 "reply:4727") | `capsule_text_editor` |
| [4728](../../userland/capsule_settings/Capsule.mk#L8 "service:4728") | `app.settings` | [4729](../../userland/capsule_settings/Capsule.mk#L9 "reply:4729") | `capsule_settings` |
| [4730](../../userland/capsule_clock/Capsule.mk#L8 "service:4730") | `app.clock` | [4731](../../userland/capsule_clock/Capsule.mk#L9 "reply:4731") | `capsule_clock` |
| [4734](../../userland/capsule_wallet_nonos/Capsule.mk#L8 "service:4734") | `app.nonos_wallet` | [4735](../../userland/capsule_wallet_nonos/Capsule.mk#L9 "reply:4735") | `capsule_wallet_nonos` |
| [4736](../../userland/capsule_process_manager/Capsule.mk#L8 "service:4736") | `app.process_manager` | [4737](../../userland/capsule_process_manager/Capsule.mk#L9 "reply:4737") | `capsule_process_manager` |
| [4746](../../userland/capsule_image_viewer/Capsule.mk#L8 "service:4746") | `app.image_viewer` | [4747](../../userland/capsule_image_viewer/Capsule.mk#L9 "reply:4747") | `capsule_image_viewer` |
| [4760](../../userland/capsule_browser/Capsule.mk#L8 "service:4760") | `app.browser` | [4761](../../userland/capsule_browser/Capsule.mk#L9 "reply:4761") | `capsule_browser` |
| [4790](../../userland/capsule_input_proof/Capsule.mk#L16 "service:4790") | `app.input_proof` | [4791](../../userland/capsule_input_proof/Capsule.mk#L17 "reply:4791") | `capsule_input_proof` |
| [4792](../../userland/capsule_input_probe/Capsule.mk#L17 "service:4792") | `app.input_probe` | [4793](../../userland/capsule_input_probe/Capsule.mk#L18 "reply:4793") | `capsule_input_probe` |
| [4794](../../userland/capsule_setup_wizard/Capsule.mk#L18 "service:4794") | `app.setup_wizard` | [4795](../../userland/capsule_setup_wizard/Capsule.mk#L19 "reply:4795") | `capsule_setup_wizard` |
| [4796](../../userland/capsule_boot_splash/Capsule.mk#L18 "service:4796") | `app.boot_splash` | [4797](../../userland/capsule_boot_splash/Capsule.mk#L19 "reply:4797") | `capsule_boot_splash` |
| [4810](../../userland/capsule_hello/Capsule.mk#L8 "service:4810") | `app.hello` | [4811](../../userland/capsule_hello/Capsule.mk#L9 "reply:4811") | `capsule_hello` |
| [4820](../../userland/capsule_ripgrep/Capsule.mk#L22 "service:4820") | `tool.ripgrep` | [4821](../../userland/capsule_ripgrep/Capsule.mk#L23 "reply:4821") | `capsule_ripgrep` |
| [4822](../../userland/capsule_sd/Capsule.mk#L22 "service:4822") | `tool.sd` | [4823](../../userland/capsule_sd/Capsule.mk#L23 "reply:4823") | `capsule_sd` |
| [4870](../../userland/capsule_audio_player/Capsule.mk#L8 "service:4870") | `app.audio_player` | [4871](../../userland/capsule_audio_player/Capsule.mk#L9 "reply:4871") | `capsule_audio_player` |
| [4872](../../userland/capsule_audio/Capsule.mk#L13 "service:4872") | `audio.server` | [4873](../../userland/capsule_audio/Capsule.mk#L14 "reply:4873") | `capsule_audio` |
| [4900](../../userland/capsule_grex/Capsule.mk#L14 "service:4900") | `tool.grex` | [4901](../../userland/capsule_grex/Capsule.mk#L15 "reply:4901") | `capsule_grex` |
| [4902](../../userland/capsule_dotenv-linter/Capsule.mk#L14 "service:4902") | `tool.dotenv` | [4903](../../userland/capsule_dotenv-linter/Capsule.mk#L15 "reply:4903") | `capsule_dotenv-linter` |
| [4904](../../userland/capsule_pastel/Capsule.mk#L14 "service:4904") | `tool.pastel` | [4905](../../userland/capsule_pastel/Capsule.mk#L15 "reply:4905") | `capsule_pastel` |
| [4906](../../userland/capsule_jsonxf/Capsule.mk#L14 "service:4906") | `tool.jsonxf` | [4907](../../userland/capsule_jsonxf/Capsule.mk#L15 "reply:4907") | `capsule_jsonxf` |
| [4908](../../userland/capsule_socks5/Capsule.mk#L12 "service:4908") | `net.socks5` | [4909](../../userland/capsule_socks5/Capsule.mk#L13 "reply:4909") | `capsule_socks5` |
| [4910](../../userland/capsule_tokei/Capsule.mk#L14 "service:4910") | `tool.tokei` | [4911](../../userland/capsule_tokei/Capsule.mk#L15 "reply:4911") | `capsule_tokei` |
| [4912](../../userland/capsule_huniq/Capsule.mk#L14 "service:4912") | `tool.huniq` | [4913](../../userland/capsule_huniq/Capsule.mk#L15 "reply:4913") | `capsule_huniq` |
| [4914](../../userland/capsule_csview/Capsule.mk#L14 "service:4914") | `tool.csview` | [4915](../../userland/capsule_csview/Capsule.mk#L15 "reply:4915") | `capsule_csview` |
| [4916](../../userland/capsule_gui_demo/Capsule.mk#L7 "service:4916") | `com.example.gui_demo` | [4917](../../userland/capsule_gui_demo/Capsule.mk#L8 "reply:4917") | `capsule_gui_demo` |
| [4918](../../userland/capsule_egui_proof/Capsule.mk#L8 "service:4918") | `app.egui_proof` | [4919](../../userland/capsule_egui_proof/Capsule.mk#L9 "reply:4919") | `capsule_egui_proof` |
| [4920](../../userland/capsule_game_2048/Capsule.mk#L7 "service:4920") | `com.example.game_2048` | [4921](../../userland/capsule_game_2048/Capsule.mk#L8 "reply:4921") | `capsule_game_2048` |
| [4922](../../userland/capsule_mdview/Capsule.mk#L8 "service:4922") | `com.example.mdview` | [4923](../../userland/capsule_mdview/Capsule.mk#L9 "reply:4923") | `capsule_mdview` |
| [4924](../../userland/capsule_qrgen/Capsule.mk#L8 "service:4924") | `com.example.qrgen` | [4925](../../userland/capsule_qrgen/Capsule.mk#L9 "reply:4925") | `capsule_qrgen` |
| [4926](../../userland/capsule_video_player/Capsule.mk#L8 "service:4926") | `app.video_player` | [4927](../../userland/capsule_video_player/Capsule.mk#L9 "reply:4927") | `capsule_video_player` |
| [4932](../../userland/capsule_install/Capsule.mk#L19 "service:4932") | `app.install` | [4933](../../userland/capsule_install/Capsule.mk#L20 "reply:4933") | `capsule_install` |
| [4934](../../userland/tool_install/Capsule.mk#L16 "service:4934") | `tool.install` | [4935](../../userland/tool_install/Capsule.mk#L17 "reply:4935") | `tool_install` |
| [4936](../../userland/capsule_linux/Capsule.mk#L35 "service:4936") | `app.linux` | [4937](../../userland/capsule_linux/Capsule.mk#L36 "reply:4937") | `capsule_linux` |
| [4940](../../userland/capsule_app_store/Capsule.mk#L21 "service:4940") | `app.store` | [4941](../../userland/capsule_app_store/Capsule.mk#L22 "reply:4941") | `capsule_app_store` |
| [4950](../../userland/capsule_prove/Capsule.mk#L31 "service:4950") | `app.prove` | [4951](../../userland/capsule_prove/Capsule.mk#L32 "reply:4951") | `capsule_prove` |
| [4954](../../userland/capsule_attack/Capsule.mk#L25 "service:4954") | `test.attack` | [4955](../../userland/capsule_attack/Capsule.mk#L26 "reply:4955") | `capsule_attack` |
| [4956](../../userland/capsule_nonos_install/Capsule.mk#L12 "service:4956") | `app.nonos_install` | [4957](../../userland/capsule_nonos_install/Capsule.mk#L13 "reply:4957") | `capsule_nonos_install` |
| [4960](../../userland/capsule_model_fetch/Capsule.mk#L24 "service:4960") | `tool.model` | [4961](../../userland/capsule_model_fetch/Capsule.mk#L25 "reply:4961") | `capsule_model_fetch` |
| [4988](../../userland/capsule_shield_vectors/Capsule.mk#L23 "service:4988") | `shield_vectors` | [4989](../../userland/capsule_shield_vectors/Capsule.mk#L24 "reply:4989") | `capsule_shield_vectors` |
| [5012](../../userland/capsule_shield/Capsule.mk#L27 "service:5012") | `nonos.shield` | [5013](../../userland/capsule_shield/Capsule.mk#L28 "reply:5013") | `capsule_shield` |
| [5014](../../userland/capsule_simplex_ui/Capsule.mk#L17 "service:5014") | `app.simplex` | [5015](../../userland/capsule_simplex_ui/Capsule.mk#L18 "reply:5015") | `capsule_simplex_ui` |
| [5190](../../userland/capsule_smp_stress/Capsule.mk#L13 "service:5190") | `smp_stress` | [5191](../../userland/capsule_smp_stress/Capsule.mk#L14 "reply:5191") | `capsule_smp_stress` |
| [5200](../../userland/capsule_nox_settle/Capsule.mk#L18 "service:5200") | `nox_settle` | [5201](../../userland/capsule_nox_settle/Capsule.mk#L19 "reply:5201") | `capsule_nox_settle` |
| [5202](../../userland/capsule_prove_fetch/Capsule.mk#L23 "service:5202") | `nonos.prove.fetch` | [5203](../../userland/capsule_prove_fetch/Capsule.mk#L24 "reply:5203") | `capsule_prove_fetch` |
| [5208](../../userland/capsule_nox_probe/Capsule.mk#L13 "service:5208") | `nox_probe` | [5209](../../userland/capsule_nox_probe/Capsule.mk#L14 "reply:5209") | `capsule_nox_probe` |
| [5210](../../userland/capsule_recon_probe/Capsule.mk#L31 "service:5210") | `tool.recon` | [5211](../../userland/capsule_recon_probe/Capsule.mk#L32 "reply:5211") | `capsule_recon_probe` |
| [5212](../../userland/capsule_cpython/Capsule.mk#L16 "service:5212") | `tool.cpython` | [5213](../../userland/capsule_cpython/Capsule.mk#L17 "reply:5213") | `capsule_cpython` |
| [5214](../../userland/capsule_libc_test/Capsule.mk#L19 "service:5214") | `tool.libc` | [5215](../../userland/capsule_libc_test/Capsule.mk#L20 "reply:5215") | `capsule_libc_test` |
| [5216](../../userland/capsule_js/Capsule.mk#L19 "service:5216") | `tool.js` | [5217](../../userland/capsule_js/Capsule.mk#L20 "reply:5217") | `capsule_js` |
| [5218](../../userland/capsule_wasm/Capsule.mk#L18 "service:5218") | `tool.wasm` | [5219](../../userland/capsule_wasm/Capsule.mk#L19 "reply:5219") | `capsule_wasm` |
| [5220](../../userland/capsule_test262/Capsule.mk#L17 "service:5220") | `tool.test262` | [5221](../../userland/capsule_test262/Capsule.mk#L18 "reply:5221") | `capsule_test262` |
| [5222](../../userland/capsule_libcxx_test/Capsule.mk#L21 "service:5222") | `tool.libcxx` | [5223](../../userland/capsule_libcxx_test/Capsule.mk#L22 "reply:5223") | `capsule_libcxx_test` |
| [5224](../../userland/capsule_zig_test/Capsule.mk#L19 "service:5224") | `tool.zig` | [5225](../../userland/capsule_zig_test/Capsule.mk#L20 "reply:5225") | `capsule_zig_test` |
| [5226](../../userland/capsule_zig_std/Capsule.mk#L20 "service:5226") | `tool.zig` | [5227](../../userland/capsule_zig_std/Capsule.mk#L21 "reply:5227") | `capsule_zig_std` |
| [5230](../../userland/capsule_city/Capsule.mk#L7 "service:5230") | `app.city` | [5231](../../userland/capsule_city/Capsule.mk#L8 "reply:5231") | `capsule_city` |
| [5232](../../userland/capsule_wasm_spec/Capsule.mk#L19 "service:5232") | `wasm_spec` | [5233](../../userland/capsule_wasm_spec/Capsule.mk#L20 "reply:5233") | `capsule_wasm_spec` |
| [5234](../../userland/capsule_echo/Capsule.mk#L17 "service:5234") | `tool.echo` | [5235](../../userland/capsule_echo/Capsule.mk#L18 "reply:5235") | `capsule_echo` |
| [5236](../../userland/capsule_sh/Capsule.mk#L18 "service:5236") | `tool.sh` | [5237](../../userland/capsule_sh/Capsule.mk#L19 "reply:5237") | `capsule_sh` |
| [5238](../../userland/capsule_records/Capsule.mk#L17 "service:5238") | `records.probe` | [5239](../../userland/capsule_records/Capsule.mk#L18 "reply:5239") | `capsule_records` |
| [5244](../../userland/capsule_lua_test/Capsule.mk#L22 "service:5244") | `tool.lua` | [5245](../../userland/capsule_lua_test/Capsule.mk#L23 "reply:5245") | `capsule_lua_test` |
| [5248](../../userland/capsule_ruby_test/Capsule.mk#L23 "service:5248") | `tool.ruby` | [5249](../../userland/capsule_ruby_test/Capsule.mk#L24 "reply:5249") | `capsule_ruby_test` |
| [5250](../../userland/capsule_perl_test/Capsule.mk#L22 "service:5250") | `tool.perl` | [5251](../../userland/capsule_perl_test/Capsule.mk#L23 "reply:5251") | `capsule_perl_test` |
| [5252](../../userland/capsule_php_test/Capsule.mk#L22 "service:5252") | `tool.php` | [5253](../../userland/capsule_php_test/Capsule.mk#L23 "reply:5253") | `capsule_php_test` |
| [5254](../../userland/capsule_ocaml_test/Capsule.mk#L23 "service:5254") | `tool.ocaml` | [5255](../../userland/capsule_ocaml_test/Capsule.mk#L24 "reply:5255") | `capsule_ocaml_test` |
| [5256](../../userland/capsule_erlang_test/Capsule.mk#L23 "service:5256") | `tool.erlang` | [5257](../../userland/capsule_erlang_test/Capsule.mk#L24 "reply:5257") | `capsule_erlang_test` |
| [5258](../../userland/capsule_java_test/Capsule.mk#L24 "service:5258") | `tool.java` | [5259](../../userland/capsule_java_test/Capsule.mk#L25 "reply:5259") | `capsule_java_test` |
| [5262](../../userland/capsule_cc_test/Capsule.mk#L23 "service:5262") | `tool.cc` | [5263](../../userland/capsule_cc_test/Capsule.mk#L24 "reply:5263") | `capsule_cc_test` |
| [5264](../../userland/capsule_rustc_test/Capsule.mk#L23 "service:5264") | `tool.rustc` | [5265](../../userland/capsule_rustc_test/Capsule.mk#L24 "reply:5265") | `capsule_rustc_test` |
| [5266](../../userland/capsule_go_std/Capsule.mk#L23 "service:5266") | `tool.go` | [5267](../../userland/capsule_go_std/Capsule.mk#L24 "reply:5267") | `capsule_go_std` |
| [5268](../../userland/capsule_elixir_test/Capsule.mk#L25 "service:5268") | `tool.elixir` | [5269](../../userland/capsule_elixir_test/Capsule.mk#L26 "reply:5269") | `capsule_elixir_test` |
| [5270](../../userland/capsule_go_test/Capsule.mk#L22 "service:5270") | `tool.go` | [5271](../../userland/capsule_go_test/Capsule.mk#L23 "reply:5271") | `capsule_go_test` |
| [5272](../../userland/capsule_haskell_test/Capsule.mk#L23 "service:5272") | `tool.haskell` | [5273](../../userland/capsule_haskell_test/Capsule.mk#L24 "reply:5273") | `capsule_haskell_test` |
| [5274](../../userland/capsule_r_test/Capsule.mk#L23 "service:5274") | `tool.r` | [5275](../../userland/capsule_r_test/Capsule.mk#L24 "reply:5275") | `capsule_r_test` |
| [5276](../../userland/capsule_swift_embedded_test/Capsule.mk#L25 "service:5276") | `tool.swift` | [5277](../../userland/capsule_swift_embedded_test/Capsule.mk#L26 "reply:5277") | `capsule_swift_embedded_test` |

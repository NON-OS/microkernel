# Standard image inventory: the kernel, the loader and the other capsules

This page lists the loader, the kernel and every capsule of the standard profile that is not a hardware driver, with the columns the index page defines.

## The loader and the kernel

| component | dir | LOC | unsafe | no SAFETY | path-dep LOC | caps ceiling | unproven caps |
|---|---|---:|---:|---:|---:|---|---|
| bootloader | `nonos-bootloader` | 25344 | 194 | 113 |  |  |  |
| kernel | `src` | 212062 | 2062 | 803 |  |  |  |

## Capsules that are not drivers

| component | dir | LOC | unsafe | no SAFETY | path-dep LOC | caps ceiling | unproven caps |
|---|---|---:|---:|---:|---:|---|---|
| about | `userland/capsule_about` | 4233 | 3 | 1 | 20637 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate AttestRead |  |
| acpi | `userland/capsule_acpi` | 7703 | 6 | 0 | 15854 | IPC Memory Debug DeviceEnum Driver Irq AcpiOwner PowerControl |  |
| app_store | `userland/capsule_app_store` | 3640 | 1 | 0 | 27848 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate AppInstall |  |
| attest | `userland/capsule_attest` | 526 | 3 | 1 | 4130 | CoreExec IPC Memory AttestRead | CoreExec |
| audio | `userland/capsule_audio` | 1189 | 1 | 0 | 3916 | IPC Memory Debug |  |
| audio_player | `userland/capsule_audio_player` | 6883 | 5 | 5 | 25982 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| boot-splash | `userland/capsule_boot_splash` | 714 | 5 | 2 | 13011 | IPC Memory Debug GraphicsSurfaceCreate |  |
| browser | `userland/capsule_browser` | 47352 | 59 | 51 | 27855 | CoreExec Network IPC Memory Crypto Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| calculator | `userland/capsule_calculator` | 2954 | 1 | 0 | 18253 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| clipboard | `userland/capsule_clipboard` | 402 | 1 | 0 | 3717 | IPC Memory |  |
| compositor | `userland/compositor` | 7577 | 22 | 3 | 6200 | IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate GraphicsSurfaceMap GraphicsPresent |  |
| crypto | `userland/capsule_crypto` | 847 | 2 | 2 | 3717 | IPC Memory |  |
| desktop-shell | `userland/capsule_desktop_shell` | 13006 | 14 | 4 | 20232 | CoreExec Network IPC Memory FileSystem Debug GraphicsSurfaceCreate SpawnWindow Keyring |  |
| entropy | `userland/capsule_entropy` | 312 | 4 | 1 | 3717 | IPC Memory |  |
| file-manager | `userland/capsule_file_manager` | 5815 | 1 | 0 | 19593 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| image-codec | `userland/capsule_image_codec` | 379 | 3 | 2 | 13011 | IPC Memory GraphicsSurfaceCreate GraphicsSurfaceMap |  |
| input-router | `userland/capsule_input_router` | 2514 | 1 | 0 | 3717 | IPC Memory InputConsumer |  |
| install | `userland/capsule_install` | 3045 | 3 | 2 | 24515 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate DeviceEnum StoreWrite AttestRead |  |
| install-cli | `userland/tool_install` | 328 | 0 | 0 | 9763 | CoreExec IPC Memory FileSystem Debug DeviceEnum StoreWrite |  |
| installer | `userland/capsule_installer` | 694 | 1 | 0 | 21809 | CoreExec IPC Memory FileSystem SpawnBroker |  |
| keyring | `userland/capsule_keyring` | 3416 | 23 | 20 | 7556 | IPC Memory Crypto Keyring |  |
| linux | `userland/capsule_linux` | 43677 | 44 | 0 | 34517 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate StoreWrite ForeignExec LocalSign StreamImport | StreamImport |
| login | `userland/capsule_login` | 836 | 6 | 4 | 3717 | IPC Memory GraphicsSurfaceCreate Keyring |  |
| market | `userland/capsule_market` | 1404 | 1 | 0 | 26095 | CoreExec IPC Memory FileSystem |  |
| model-fetch | `userland/capsule_model_fetch` | 2653 | 2 | 2 | 13239 | CoreExec Network IPC Memory Crypto StreamImport |  |
| net-anon | `userland/capsule_net_anon` | 11345 | 10 | 0 | 12433 | Network IPC Memory Crypto Debug |  |
| net-core | `userland/capsule_net_core` | 3885 | 2 | 1 | 21407 | CoreExec Network IPC Memory Crypto FileSystem Debug RegisterService |  |
| net-nym | `userland/capsule_net_nym` | 9087 | 10 | 8 | 9943 | Network IPC Memory Crypto Debug |  |
| net-sockets | `userland/capsule_net_sockets` | 1947 | 1 | 0 | 5057 | Network IPC Memory Debug |  |
| nox-settle | `userland/capsule_nox_settle` | 1238 | 1 | 0 | 20178 | Network IPC Memory Crypto |  |
| nsh-attest | `userland/capsule_nsh_attest` | 714 | 1 | 0 | 25511 | CoreExec IPC Memory Crypto FileSystem Debug AttestRead |  |
| nsh-front | `userland/capsule_nsh_front` | 1202 | 1 | 0 | 16475 | CoreExec Network IPC Memory Debug | CoreExec |
| policy | `userland/capsule_policy` | 1256 | 1 | 0 | 19412 | CoreExec IPC Memory FileSystem Debug PolicyPush |  |
| power | `userland/capsule_power` | 307 | 1 | 0 | 3717 | IPC Memory PowerControl |  |
| process-manager | `userland/capsule_process_manager` | 4105 | 3 | 0 | 18253 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate ProcessControl |  |
| proof-io | `userland/capsule_proof_io` | 44 | 1 | 0 | 3717 | IPC Memory Debug |  |
| prove | `userland/capsule_prove` | 2007 | 15 | 0 | 28381 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate AttestRead StreamImport DeviceSecret |  |
| prove-fetch | `userland/capsule_prove_fetch` | 488 | 1 | 0 | 13426 | CoreExec Network IPC Memory Crypto Debug | CoreExec |
| ramfs | `userland/capsule_ramfs` | 673 | 1 | 0 | 3717 | IPC Memory Crypto |  |
| settings | `userland/capsule_settings` | 6708 | 3 | 0 | 21841 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate DeviceEnum |  |
| setup-wizard | `userland/capsule_setup_wizard` | 3736 | 5 | 2 | 22652 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate EnrolDevRoot Keyring |  |
| shield | `userland/capsule_shield` | 1335 | 0 | 0 | 29779 | CoreExec Network IPC Memory Crypto FileSystem Debug |  |
| simplex-ui | `userland/capsule_simplex_ui` | 2337 | 1 | 0 | 18366 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| snake | `userland/capsule_snake` | 2867 | 1 | 0 | 19593 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| socks5 | `userland/capsule_socks5` | 2200 | 1 | 0 | 3717 | Network IPC Memory Debug |  |
| terminal | `userland/capsule_terminal` | 21089 | 19 | 12 | 40001 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate SpawnWindow AppInstall AttestRead | SpawnWindow |
| text-editor | `userland/capsule_text_editor` | 7785 | 1 | 0 | 18253 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| toolkit | `userland/toolkit` | 9294 | 2 | 2 | 3717 | CoreExec IPC Memory | CoreExec |
| user-files | `userland/capsule_user_files` | 91 | 1 | 1 | 5937 | IPC Memory UserFiles |  |
| vfs | `userland/capsule_vfs` | 3640 | 4 | 0 | 3774 | IPC Memory Debug StoreWrite |  |
| video-player | `userland/capsule_video_player` | 3273 | 2 | 2 | 18586 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate GraphicsSurfaceMap |  |
| wallet-nonos | `userland/capsule_wallet_nonos` | 20447 | 0 | 0 | 35529 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate Keyring |  |
| wallpaper | `userland/capsule_wallpaper` | 1800 | 8 | 1 | 14170 | IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| wallpaper_catalog | `userland/capsule_wallpaper_catalog` | 300 | 1 | 0 | 18750 | CoreExec IPC Memory FileSystem |  |
| wm | `userland/capsule_wm` | 2837 | 1 | 0 | 3717 | IPC Memory |  |

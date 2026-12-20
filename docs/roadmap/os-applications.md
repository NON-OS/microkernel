# The operating system: applications

The desktop applications, the Linux applications, and the NØNOS applications with the Agora.

## Desktop applications

| Application | Code | Done when |
|---|---|---|
| Desktop, window manager | `desktop_shell`, `wm`, `compositor`, `toolkit` | [city.md](city.md); 60 fps; every application inside the design system |
| Terminal (`nsh`) | nine tabs, VT emulator, line editor | vttest, Unicode, true colour, 10,000 lines per second scrolled, ssh with attestation (`nsh_attest`), measured against the fastest terminals |
| Browser | own engine: HTML, CSS, layout, paint, TLS 1.3 | the most visited sites render usably; WPT subsets measured against Firefox and Chromium; JavaScript (QuickJS) boxed; every fetch over Tor or Nym; no fingerprinting fields; parsers fuzzed |
| Files | `file_manager` over `vfs` and `user_files` | copy, move, search, preview, trash, external drives, grants shown |
| Settings, login, setup | `settings`, `login`, `setup_wizard` | every setting reachable; first boot to a working desktop in under two minutes |
| Text editor | `text_editor` | syntax highlighting, large files, language servers from the native toolchains |
| Wallet | `wallet_nonos` (ETH, NOX, USDC, staking); key only in the keyring | signs only what the person has read |
| Chat | `simplex_ui` (SimpleX) | messages over Nym, no account |
| Media | `image_viewer`, `video_player`, `audio_player`, `image_codec` | common formats; decoders fuzzed |
| Tools | calculator, clock, mdview, csview, qrgen, process manager | the process manager shares the view of the City of running work |
| Proof panel | `attest`, `prove` | row P1 |

Each is compared with what macOS, Windows and GNOME ship for the same job,
and the comparison is published.

## Linux applications

Exists: `capsule_linux`, the Linux personality. Unmodified x86_64 Linux
binaries run in processes that hold no NØNOS capability. 230 of 373 system
calls are served. Alpine, Debian and pacman packages install.

Missing: every call the stock toolchains and common applications make;
the selftest linux lane; arm64 Linux binaries for the M5; graphical Linux
applications (Wayland) in a window of the desktop; file grants asked in
words.

Done when: the 200 most installed packages run their own test suites,
the linux lane passes, and the refused escape of a Linux program shows on the
desktop.

## NØNOS applications and the Agora

Exists: `nonos dev new`, `grant` and `confirm` (row A4.1-3); the store
window with NØNOS, Linux and Community tabs and 11 install gates per
listing; `market`, `market_proto`, `marketplace_abi` and the payment
capsules.

How publishing works: a developer writes an application,
`nonos dev build` compiles it on the machine and signs it with the
root key of the developer, the local prover makes its proof, and
`nonos dev publish` lists it in the Agora with its capabilities in words,
its receipt chain and its price. Another machine installs it only through
the 11 gates, and it runs with only what the person grants.

Missing: native compilers ([runtimes.md](runtimes.md)); build on the
machine; developer root, local prover, install, open and publish to a
second machine; community review and reports; paid install; the SDK and
its documentation.

Done when: an application built on one machine is published, installed
on a second through all 11 gates, paid for on a local mainnet fork, and
its receipt checked.

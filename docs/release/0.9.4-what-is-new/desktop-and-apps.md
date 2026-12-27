# Desktop and applications

The desktop is the shell (`capsule_desktop_shell`), the window manager, the compositor and the applications under `userland/capsule_*`, all drawn with the shared toolkit. 0.9.4 adds a focus rule that moves focus only on a press or a grant, prompts the shell owns for developer keys and reviews, text scaled to 200% in every app, a browser that lays pages out at the display scale and leaves only over Tor or Nym on a release build, and new file, settings, keyring and wallet operations. The City, also new, is in [the-city.md](the-city.md); compositor damage tracking, scanout, the lock passphrase and the user-files broker shipped in 0.9.3.5.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    K["kernel input post"]:::ring0
    IR["input router"]:::ring3
    CO["compositor"]:::ring3
    WM["window manager focus rule"]:::ring3
    SH["desktop shell"]:::ring3
    AP["apps on app_skeleton and toolkit"]:::ring3
    ST["app store"]:::ring3
    KR["keyring"]:::trusted
    VF["vfs"]:::ring3
    NX["focus without press or grant"]:::refused
    K -- "stamped event" --> IR
    IR -- "pointer moves, chords" --> CO
    IR -- "Ctrl+Alt+T, Alt+Tab" --> SH
    SH -- "press, passed grant" --> WM
    WM -- "no grant" --> NX
    ST -- "trust key or review ask" --> SH
    SH -- "consented publish, kept roots" --> KR
    AP -- "text size, motion setting" --> SH
    AP -- "locks, settimes, /pkg reads" --> VF
    CO -- "frame trace in ns" --> AP
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Desktop shell and window manager

- Super+Space opens or closes the Launchpad, and arrow keys move the selection through its results, in a build with the `desktop-dock` feature only. No image turns it on ([`capsule_desktop_shell/Capsule.mk:33-40`](../../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")), so there the chord does nothing ([`capsule_desktop_shell/src/server/input/chords.rs:43-49`](../../../userland/capsule_desktop_shell/src/server/input/chords.rs#L43-L49 "is_launchpad_chord")). [`capsule_input_router/src/route/chord.rs:97`](../../../userland/capsule_input_router/src/route/chord.rs#L97 "is_launchpad_chord"), [`capsule_desktop_shell/src/state/launchpad_pick.rs:37`](../../../userland/capsule_desktop_shell/src/state/launchpad_pick.rs#L37 "step")
- Focus moves without a press only to the holder, the shell or a grant the holder passed for a window it asked to open; a grant is held for one open and one passer. [`userland/capsule_wm/src/focus/focus_grant.rs:85`](../../../userland/capsule_wm/src/focus/focus_grant.rs#L85 "take")
- The shell owns two new prompts: trusting a developer key for an app built on this machine, and posting a review the store drafted, which is sent only by a click in the shell. [`capsule_desktop_shell/src/state/trust_ask.rs:45`](../../../userland/capsule_desktop_shell/src/state/trust_ask.rs#L45 "check"), [`capsule_desktop_shell/src/state/review_ask.rs:30`](../../../userland/capsule_desktop_shell/src/state/review_ask.rs#L30 "check")
- Release roots removed in Settings are sealed by the keyring and kept on disk across boots. [`capsule_desktop_shell/src/server/roots/keep.rs:33`](../../../userland/capsule_desktop_shell/src/server/roots/keep.rs#L33 "keep")

### Compositor and toolkit

- Only the input router may move the pointer; a cursor update from any other sender is refused. [`compositor/src/state/router_rule.rs:26`](../../../userland/compositor/src/state/router_rule.rs#L26 "admits")
- The frame trace prints, per frame that shows input, the time from the kernel post and from the router to the flip, in nanoseconds; `tools/nonos-city-gate` reads it as the software share of input to photon. [`compositor/src/frame_pacer/trace/line.rs:68`](../../../userland/compositor/src/frame_pacer/trace/line.rs#L68 "input_ns")
- The privacy band shows a light while a lab build holds a raw socket open through `net.raw`. [`compositor/src/state/indicator.rs:22`](../../../userland/compositor/src/state/indicator.rs#L22 "net.raw")
- Text size has eight steps up to 200%, and every app on `app_skeleton` follows the Text size and Animations settings live. [`toolkit/src/font/ttf/text_scale.rs:39`](../../../userland/toolkit/src/font/ttf/text_scale.rs#L39 "STEPS"), [`app_skeleton/src/runner/text_follow.rs:26`](../../../userland/app_skeleton/src/runner/text_follow.rs#L26 "follow"), [`app_skeleton/src/runner/motion_follow.rs:26`](../../../userland/app_skeleton/src/runner/motion_follow.rs#L26 "follow")
- The design system gains signal colours for data states, a categorical palette and the City themes. [`toolkit/src/design/signal.rs:28`](../../../userland/toolkit/src/design/signal.rs#L28 "Signal"), [`toolkit/src/theme/category.rs:26`](../../../userland/toolkit/src/theme/category.rs#L26 "CATEGORIES")
- The rule that a surface share grant only widens a right already held is proved in Lean over the extracted code. [`SurfaceShareGrantRefinement.lean:52`](../../../verification/extraction/lean/NonosExtraction/SurfaceShareGrantRefinement.lean#L52 "grant_spec")
- `nonos-boot-scene` draws the Ø as black glass over a cipher field with integer light rays; it is a library with host tests. [`nonos-boot-scene/src/qrays.rs:30`](../../../nonos-boot-scene/src/qrays.rs#L30 "add")

### Browser

- Pages are laid out in CSS px and drawn at the display scale; a scale change lays the page out again, and scripts see the window size and devicePixelRatio. [`capsule_browser/src/browser/event/relayout/pass.rs:27`](../../../userland/capsule_browser/src/browser/event/relayout/pass.rs#L27 "css_viewport")
- A release build has no Direct route: a Direct choice falls back to Nym, so every fetch leaves over Tor or Nym. A route failure is explained in the page. [`capsule_browser/src/browser/net/mixnet/choice.rs:73`](../../../userland/capsule_browser/src/browser/net/mixnet/choice.rs#L73 "direct-route"), [`capsule_browser/src/browser/fetch/words.rs:38`](../../../userland/capsule_browser/src/browser/fetch/words.rs#L38 "words")
- A cookie whose Domain is a public suffix is refused, and new fuzz targets cover the document, address, response, cookie and regular expression parsers. [`capsule_browser/src/browser/cookie/suffix.rs:28`](../../../userland/capsule_browser/src/browser/cookie/suffix.rs#L28 "is_public_suffix"), [`capsule_browser_proofs/fuzz/fuzz_targets/html.rs:40`](../../../userland/capsule_browser_proofs/fuzz/fuzz_targets/html.rs#L40 "fuzz_target")
- The script engine is QuickJS-ng vendored at v0.18.0 with its upstream record and patch. [`nonos_qjs/vendor/UPSTREAM.md:9`](../../../userland/nonos_qjs/vendor/UPSTREAM.md#L9 "v0.18.0")

### Proofs

- The About window is now named Proofs and opens on one sentence that says whether this machine runs a proven kernel and only release programs, with what is not shown and why. [`capsule_about/src/about/data/proofs/judge/verdict.rs:104-143`](../../../userland/capsule_about/src/about/data/proofs/judge/verdict.rs#L104-L143 "verdict")
- Each step of the boot, the TPM document, the network route and the device memory has a page: what was checked, against which root, the whole value, what it does not cover and how to check it elsewhere. [`capsule_about/src/about/view/pages.rs:37-55`](../../../userland/capsule_about/src/about/view/pages.rs#L37-L55 "step_page")
- The window checks the TPM document itself, by the steps of the nsh client. [`capsule_about/src/about/data/proofs/check/document.rs:40-73`](../../../userland/capsule_about/src/about/data/proofs/check/document.rs#L40-L73 "check")
- A step is drawn as a pass only when a check in this boot covers it. The rollback check of the loader is shown with the index of the kernel and the floor the TPM kept, and is no pass on a machine without one. [`capsule_about/src/about/data/proofs/judge/chain.rs:124-159`](../../../userland/capsule_about/src/about/data/proofs/judge/chain.rs#L128-L163 "rollback")
- `proofs` in the Terminal opens it, and `open about` still does. [`capsule_terminal/src/command/builtin/nox/open_name.rs:32-36`](../../../userland/capsule_terminal/src/command/builtin/nox/open_name.rs#L32-L36 "named")

### Terminal, store and keyring

- `nonos dev publish` in the terminal lists an app built here in the Agora: the keyring holds a developer key per app and seals the listing only after approval on the kernel strip. [`userland/capsule_terminal/src/command/builtin/dev/devkey.rs:27`](../../../userland/capsule_terminal/src/command/builtin/dev/devkey.rs#L27 "publish_request"), [`capsule_keyring/src/devkey/publish.rs:25`](../../../userland/capsule_keyring/src/devkey/publish.rs#L25 "publish")
- The store says each of its 11 install gates as a sentence, passed or failed ([`userland/market_proto/src/readiness.rs:24`](../../../userland/market_proto/src/readiness.rs#L24 "GATES")). [`userland/capsule_app_store/src/store/gate_words.rs:64`](../../../userland/capsule_app_store/src/store/gate_words.rs#L64 "said")
- The keyring keeps git credentials sealed under its own machine root across boots, and checks agent payment allowances (chain, fee ceiling, expiry) before it signs. [`capsule_keyring/src/gitcred/seal.rs:42`](../../../userland/capsule_keyring/src/gitcred/seal.rs#L42 "ENTRY_RECORD"), [`capsule_keyring/src/protocol/allowance_callers.rs:32`](../../../userland/capsule_keyring/src/protocol/allowance_callers.rs#L32 "allowance_callers")

### Files and vfs

- Advisory locks held by an open handle (`OP_LOCK`), and access and birth times with `OP_SETTIMES`. [`capsule_vfs/src/protocol/types.rs:53`](../../../userland/capsule_vfs/src/protocol/types.rs#L53 "OP_LOCK"), [`capsule_vfs/src/protocol/types.rs:49`](../../../userland/capsule_vfs/src/protocol/types.rs#L49 "OP_SETTIMES")
- The package drive is mounted read-only at `/pkg`, and statvfs reports the byte budget of the store and what is free of it. [`capsule_vfs/src/store/fdtable/query.rs:111`](../../../userland/capsule_vfs/src/store/fdtable/query.rs#L111 "pkg"), [`capsule_vfs/src/store/fdtable/usage.rs:72`](../../../userland/capsule_vfs/src/store/fdtable/usage.rs#L72 "space")

### Settings and wallet

- Settings: the Network page chooses the network of each app, Privacy lists every destination sent to since boot, search finds every row the cursor stops on, and Appearance offers UI animations. [`capsule_settings/src/settings/event/app_route.rs:33`](../../../userland/capsule_settings/src/settings/event/app_route.rs#L33 "routes"), [`capsule_settings/src/settings/schema/blocks/privacy.rs:27`](../../../userland/capsule_settings/src/settings/schema/blocks/privacy.rs#L27 "Sent"), [`capsule_settings/src/settings/ui/results.rs:60`](../../../userland/capsule_settings/src/settings/ui/results.rs#L60 "count"), [`capsule_settings/src/settings/schema/blocks/appearance.rs:30`](../../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L30 "AnimationsEnabled")
- Wallet: deposit, private send, withdraw and insert on the depth 26 shielded pool, keyboard navigation of every control, and a pool answer trusted only when two hosts agree. [`userland/capsule_wallet_nonos/src/wallet/screen/shield/send_fields.rs:37`](../../../userland/capsule_wallet_nonos/src/wallet/screen/shield/send_fields.rs#L37 "fields"), [`capsule_wallet_nonos/src/wallet/event/focus_key.rs:32`](../../../userland/capsule_wallet_nonos/src/wallet/event/focus_key.rs#L32 "first"), [`capsule_shield/src/ops/pool_agree.rs:31`](../../../userland/capsule_shield/src/ops/pool_agree.rs#L31 "agreed")

## Changed

- A boot with a lock passphrase set starts locked, so the passphrase is the login. [`capsule_desktop_shell/src/server/lock/start.rs:30-41`](../../../userland/capsule_desktop_shell/src/server/lock/start.rs#L30-L41 "start")
- The browser, settings, file manager, terminal, wallet, store and process manager keep logical metrics and are drawn with toolkit widgets at the display scale, fitting their rows to text up to 200%. [`userland/capsule_settings/src/settings/ui/metrics.rs:26`](../../../userland/capsule_settings/src/settings/ui/metrics.rs#L26 "scale")
- `mkdir` in the vfs requires the parent directory unless `MKDIR_PARENTS` is set, as mkdir(2) does; the vfs also keeps inode numbers and enforces write bits. [`capsule_vfs/src/server/handlers/mkdir.rs:52`](../../../userland/capsule_vfs/src/server/handlers/mkdir.rs#L52 "parents")

## Status and limits

Every desktop application row is open: O-A1 to O-A20 in os-apps.md (60 frames per second, input to photon under 16 ms, vttest, the top 100 sites, WPT and test262 counts, files, settings, login and lock, setup wizard, editor, wallet O-A14, SimpleX chat, media, calculator and viewers, process manager, proof panel, Agora window), with O-APP, CMP-BRW, CMP-TRM and CMP-APP in the gates.

| Row | Status |
|---|---|
| DS-1 one design system for every window, the City and the terminal | built |
| DS-3 text sharp at 1080p, 1440p, 4K and the M5 panel | open |
| DS-4, DS-6, DS-8 redesign, first boot, no app chrome | open |
| O-T4, O-T7, O-T8 keyboard-only, 200% text, reduced motion | open |
| O-N3 each application chooses Tor or Nym in its grant | open |
| O-N12, PV9 every outgoing request listed in one page | open |
| O-S6 trash and restore from the file manager | open |
| SEC-7 a release root removed in Settings stays removed | open |
| REL-9 capsules whose grant changed resealed (browser) | open |

The boot scene is not drawn by the loader yet. The input latency trace is the software share only; the camera measurement of O-A2 has not run.

## Check it yourself

```
cargo test --manifest-path userland/desktop_proofs/Cargo.toml
cargo test --manifest-path userland/compositor_proofs/Cargo.toml
cargo test --manifest-path userland/wm_proofs/Cargo.toml
cargo test --manifest-path userland/input_proofs/Cargo.toml
cargo test --manifest-path userland/theme_proofs/Cargo.toml
cargo test --manifest-path userland/capsule_browser_proofs/Cargo.toml
cargo test --manifest-path userland/capsule_settings_proofs/Cargo.toml
cargo test --manifest-path userland/capsule_shield/Cargo.toml
tools/nonos-city-gate --showcase --size 1920x1080 --out gate/showcase
```

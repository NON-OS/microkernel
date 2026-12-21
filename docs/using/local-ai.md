# Local AI with Qwen

Chat with a Qwen language model that runs on your own machine, offline, from the Terminal or in its own window.

## Parts

- [The tiers, and installing and keeping models](local-ai-models.md)

## Start a chat

```
qwen
qwen qwen3-4b explain what a capability is
qwen window small
```

Not tested in this release.

- `qwen` alone runs the default tier. A tier word first picks another; the rest of the line is your first question, and it is not kept in the history of the Terminal.
- The answer streams onto the screen as it is written. Enter sends a line. In the chat, `/reset` starts over, and `/exit` or `/bye` ends it. `Ctrl+D` on an empty line ends the chat; `Ctrl+C` stops it at once.
- `qwen window [tier]` opens the chat in its own desktop window, and the Terminal prompt comes back at once.
- To ask a question that starts with `window`, `get` or `tiers`, name a tier first.

These rules are the help of the Terminal itself for `qwen`; `help qwen` prints them.

A `Qwen` tile opens the same window on the default tier, with a toast when the tier is a default rather than your choice, but only on the dock and the Launchpad, which no image builds ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")).

The default tier, when you name none, is chosen in this order:

1. the tier chosen at setup, or in Settings under `General`, in the `Qwen model` row;
2. else `qwen3-0.6b`, the tier release sticks carry, when it fits this machine;
3. else the largest tier that fits this machine memory;
4. else the smallest tier, which then says it does not fit.

When the tier is a default rather than your choice, the Terminal says so in a line as the chat starts.

## How it runs, and why it is offline

`qwen` asks the kernel to run the tier through the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) as a child of the Terminal. The program is `qwenchat`, built from llama.cpp at a pinned commit for three instruction sets: x86-64-v3, x86-64-v2 and plain x86-64, which the QEMU software CPU needs. The personality chooses among them.

A chat makes no network connection:

- A Terminal chat runs in one of two slots, `app.linux.term.1` and `app.linux.term.2`, which ask for no capability beyond those of the personality, and the set of the personality itself has no Network [capability](../overview/glossary-boot-root-record.md#capability). Two Terminal chats can run at once; a third is refused with EBUSY.
- A window chat runs in the role `app.linux.run`, which also asks for nothing more. One window runs at a time; a second is refused with EBUSY. The window stays open when the Terminal that asked for it closes.
- Once a program family opens a model, the personality also refuses it every internet socket, and refuses to open a model while an internet socket is open.
- From the moment a model is opened, the console output of the family goes only to the Terminal or window that started it, never to the serial log.

Only the download of a model needs a network, once per tier.

The local Qwen model, running offline: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Show it an image

`vl-2b` is Qwen3-VL 2B: it reads a picture as well as text. In the Terminal, end the question with `< FILE`:

```
qwen vl-2b What colour is this picture? Answer in one word. < red.png
```

- FILE is one PNG or JPEG, named by its ending (`.png`, `.jpg`, `.jpeg`), at most 1 MiB with the question, and 4096 pixels on a side at most. Anything else is refused before a model loads, with a sentence saying why.
- One image a question, and only in the Terminal: opened in a window or from the Store, `vl-2b` is a text chat in its window (not booted in this release).
- The image is read from your files, handed to the model on its stdin, and kept nowhere: it goes when the chat ends. The model, like every tier, has no network.
- Only `vl-2b` reads images. A `<` in the question of any other tier is part of the question.

Booted under QEMU without KVM ([evidence](evidence/vision-vl2b/README.md)): a not-an-image refused, a missing file refused, and `red` for a red 64x64 PNG. That boot loaded the model in 81 minutes and took 237 seconds to the first word, on the QEMU software CPU: no speed is claimed for real hardware. Not tested on real hardware.

## When it does not start

`qwen` prints the kernel reason and its errno name, among them:

- `Linux and Qwen are off for this boot, at setup or by Safe Mode or Recovery (EACCES)`
- `not enough memory to load the model (ENOMEM)`
- `every place for a Qwen chat is taken; end or close a running one first (EBUSY)`
- `this system was built without the Linux personality that runs Qwen (ENOENT)`

Why a download stopped, in the words of the Marketplace, is listed on the [Marketplace](marketplace.md) page.

## Where this comes from

The code behind each section, at the commit in the footer.

- Start a chat
  - The `qwen` rules: `HELP` in [`userland/capsule_terminal/src/command/builtin/qwen/help.rs:20-53`](../../userland/capsule_terminal/src/command/builtin/qwen/help.rs#L20-L53 "HELP").
  - The window of a `Qwen` tile: `open` in [`userland/capsule_desktop_shell/src/apps_off/qwen/run.rs:36-65`](../../userland/capsule_desktop_shell/src/apps_off/qwen/run.rs#L36-L65 "open").
  - The default tier order: `resolve` in [`userland/capsule_model_fetch/src/default_tier.rs:68-70`](../../userland/capsule_model_fetch/src/default_tier.rs#L68-L70 "resolve"), the rule itself `resolve_in` in [`userland/capsule_model_fetch/src/default_tier/rule.rs:23-46`](../../userland/capsule_model_fetch/src/default_tier/rule.rs#L23-L46 "resolve_in").
- How it runs, and why it is offline
  - The three `qwenchat` builds: `userland/linux_userland/Userland.mk`.
  - The two Terminal slots and their capabilities: `TERMINAL` in [`src/userspace/capsule_linux/terminal/roles.rs:25-42`](../../src/userspace/capsule_linux/terminal/roles.rs#L25-L42 "TERMINAL").
  - The window role `app.linux.run`: `src/userspace/capsule_linux/roles.rs`.
  - No internet socket once a model is open: `refuse_inet` in [`userland/capsule_linux/src/linux/net/offline.rs:40-42`](../../userland/capsule_linux/src/linux/net/offline.rs#L40-L42 "refuse_inet").
  - Console output kept off the serial log: `held` in [`userland/capsule_linux/src/linux/file/models/held.rs:34-36`](../../userland/capsule_linux/src/linux/file/models/held.rs#L34-L36 "held").
- The tiers
  - Name, length and SHA-256 pins: `Pinned` in [`userland/capsule_linux/src/linux/file/models/pinned.rs:39-44`](../../userland/capsule_linux/src/linux/file/models/pinned.rs#L39-L44 "Pinned"), with the pins in `userland/capsule_linux/src/linux/file/models/pinned_qwen25.rs`, `userland/capsule_linux/src/linux/file/models/pinned_qwen25_big.rs`, `userland/capsule_linux/src/linux/file/models/pinned_qwen3.rs`, `userland/capsule_linux/src/linux/file/models/pinned_qwen35.rs` and `userland/capsule_linux/src/linux/file/models/pinned_coder.rs`.
  - The "To run" rule: `memory` in [`userland/capsule_model_fetch/src/need.rs:37-42`](../../userland/capsule_model_fetch/src/need.rs#L37-L42 "memory"), with the shape of each tier in `userland/capsule_model_fetch/src/need/shapes.rs`.
  - The live-boot fit: `fits` in [`userland/capsule_model_fetch/src/need.rs:75-80`](../../userland/capsule_model_fetch/src/need.rs#L75-L80 "fits").
- Install a model
  - The signed model catalogue and the mirror: `NONOS_MODEL_MIRROR` in `mk/22-models.mk`.
  - Exit status 3: `NO_CATALOGUE` in [`userland/capsule_model_fetch/src/exit.rs:35`](../../userland/capsule_model_fetch/src/exit.rs#L35 "NO_CATALOGUE"), with its message in `userland/capsule_model_fetch/src/catalogue/embed.rs`.
  - `qwen get --direct`: `DIRECT` in [`userland/capsule_terminal/src/command/builtin/qwen/fetch_words.rs:36-43`](../../userland/capsule_terminal/src/command/builtin/qwen/fetch_words.rs#L36-L43 "DIRECT").
- Where models are kept
  - Sealed sectors: `seal` in [`src/fs/cryptoblock/seal.rs:26-50`](../../src/fs/cryptoblock/seal.rs#L26-L50 "seal").
  - The pin check before a file is linked: `src/fs/blockfs_volume/import_feed/finish.rs`.
  - A `.partial` mark every 64 MiB: `MARK_EVERY` in [`src/fs/blockfs_volume/import_feed/live.rs:35`](../../src/fs/blockfs_volume/import_feed/live.rs#L35 "MARK_EVERY").
  - The growth of the live-boot volume: `reserve` in [`src/fs/cryptoblock/ram.rs:58-62`](../../src/fs/cryptoblock/ram.rs#L58-L62 "reserve").
- What reads a model file
  - The unused GGUF header reader: `userland/nonos_gguf`.
- When it does not start
  - The reasons: `REASONS` in [`userland/capsule_terminal/src/command/builtin/qwen/refused.rs:25-35`](../../userland/capsule_terminal/src/command/builtin/qwen/refused.rs#L25-L35 "REASONS").

## See also

- [Local model evidence](evidence/README.md): every booted local model run, with its screenshots
- [Marketplace](marketplace.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [Settings](settings.md)
- [Install to disk](../install/install-to-disk.md)

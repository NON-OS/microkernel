# Local AI with Qwen

Chat with a Qwen language model that runs on your own machine, offline, from the Terminal or in its own window.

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

## The tiers

There are 20 tiers. Every file is a GGUF file published on Hugging Face, pinned by name, length and SHA-256 inside the signed personality. The Qwen team publishes most of them. It publishes Qwen3.5 and Qwen3.6 in safetensors only, so those two tiers are the GGUF files ggml-org, the llama.cpp project, converts and publishes: `ggml-org/Qwen3.5-0.8B-GGUF` and `ggml-org/Qwen3.6-27B-GGUF`, each Apache-2.0 on its own model card.

Sizes are in GiB (2^30 bytes). "Files" is the pinned lengths summed. "To run" is what the rule of the model fetcher says a chat needs: the files, a key and value cache for 2048 positions, a 512-token batch and a 64 MiB margin, and for a vision tier 512 MiB more for encoding the image (the peak measured on a vl-2b boot, rounded up). "Installed" is the smallest total memory that fits on an installed NONOS: the run plus 1 GiB kept for the system. These figures come from that rule; they were not measured on a machine, but for the vision margin.

| Tier | Model and quantisation | Files | To run | Installed |
|---|---|---:|---:|---:|
| `small` | Qwen2.5 0.5B Instruct, Q4_K_M | 0.46 | 0.57 | 1.57 |
| `medium` | Qwen2.5 1.5B Instruct, Q4_K_M | 1.04 | 1.20 | 2.20 |
| `large` | Qwen2.5 3B Instruct, Q4_K_M | 1.96 | 2.16 | 3.16 |
| `xlarge` | Qwen2.5 7B Instruct, Q4_K_M, 2 files | 4.36 | 4.64 | 5.64 |
| `xxl` | Qwen2.5 14B Instruct, Q4_K_M, 3 files | 8.37 | 8.96 | 9.96 |
| `max` | Qwen2.5 32B Instruct, Q4_K_M, 5 files | 18.49 | 19.21 | 20.21 |
| `qwen3-0.6b` | Qwen3 0.6B, Q8_0 | 0.60 | 0.91 | 1.91 |
| `qwen3-1.7b` | Qwen3 1.7B, Q8_0 | 1.71 | 2.05 | 3.05 |
| `qwen3-4b` | Qwen3 4B, Q4_K_M | 2.33 | 2.75 | 3.75 |
| `qwen3-8b` | Qwen3 8B, Q4_K_M | 4.68 | 5.15 | 6.15 |
| `qwen3-14b` | Qwen3 14B, Q4_K_M | 8.38 | 8.91 | 9.91 |
| `qwen3-30b-a3b` | Qwen3 30B-A3B, mixture of experts, 3B active, Q4_K_M | 17.28 | 17.59 | 18.59 |
| `qwen3-32b` | Qwen3 32B, Q4_K_M | 18.40 | 19.12 | 20.12 |
| `qwen3.5-0.8b` | Qwen3.5 0.8B, Q8_0 | 0.78 | 0.97 | 1.97 |
| `qwen3.6-27b` | Qwen3.6 27B, Q4_K_M | 17.78 | 18.50 | 19.50 |
| `vl-2b` | Qwen3-VL 2B Instruct, Q4_K_M, with its vision projector at Q8_0, 2 files | 1.45 | 2.29 | 3.29 |
| `coder-1.5b` | Qwen2.5-Coder 1.5B Instruct, Q4_K_M | 1.04 | 1.20 | 2.20 |
| `coder-7b` | Qwen2.5-Coder 7B Instruct, Q4_K_M, 2 files | 4.36 | 4.64 | 5.64 |
| `coder-14b` | Qwen2.5-Coder 14B Instruct, Q4_K_M, 2 files | 8.37 | 8.96 | 9.96 |
| `coder-32b` | Qwen2.5-Coder 32B Instruct, Q4_K_M, 3 files | 18.49 | 19.21 | 20.21 |

Qwen3.5 and Qwen3.6 are hybrid models: one layer in four keeps a key and value cache, and the other three keep a small fixed state instead. The rule counts a cache for every layer, as `qwenchat` does before it loads, so for these two tiers "To run" is more than the cache they hold.

On a live boot the model files are held in memory too, so a tier fits only when its files and its run together stay within what the kernel leaves free: total memory less the larger of 1 GiB and a quarter of memory. `qwen tiers` prints, for this machine, the download of each tier, the memory it needs, and whether it is here.

As an example of a pin, `qwen3-0.6b` is the single file `Qwen3-0.6B-Q8_0.gguf`, 639,446,688 bytes, SHA-256 `9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031`.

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

## Install a model

You can install a tier three ways:

- From the Marketplace: the `Models` tab lists every tier. Select one and press Enter. Its card says what it downloads and the memory it needs. See [Marketplace](marketplace.md).
- From the Terminal: `qwen get TIER` downloads one or more tiers, and `qwen tiers` lists them.
- From a release stick: on a live boot from a stick that carries it, `qwen3-0.6b` is imported from the stick with no network when you open it there.

```
qwen tiers
qwen get qwen3-0.6b
qwen get --direct qwen3-8b
```

Not tested in this release.

What a download needs:

- A system built with the signed model catalogue. It is built from the same pins and signed with the marketplace operator key. Without it, `qwen get` ends with exit status 3 and says the system `was built without a signed model catalogue (no marketplace operator key), so it has nothing to fetch from; put a tier on its disk with tools/nonos-qwen-tier.py instead`.
- A [data volume](../overview/glossary-claim-epoch.md#data-volume): NONOS installed on a disk, or a live boot, whose volume is held in memory. A machine with no disk that carries NONOS at all has nowhere to keep a model.
- A network. Downloads go over Tor whatever the default network is, and wait up to three minutes for Tor to build its first circuit. `qwen get --direct` takes one download directly instead, faster, and the mirror then sees this machine address. See [Privacy networks](privacy-network.md).
- A boot that runs a network. Air-Gapped, Safe Mode and Recovery boots run none.

The files come from the NONOS model repository when the build named one, else from the Hugging Face repository of each file: that of the Qwen team, or that of ggml-org for Qwen3.5 and Qwen3.6.

`market uninstall linux.qwen-TIER` takes the model of a tier off the machine again.

## Where models are kept

A model is kept on the data volume. The kernel seals every sector of it with ChaCha20-Poly1305 under a random nonce.

- The fetcher streams each file to the kernel, which hashes what it seals. The file is linked only when its SHA-256 is the pinned digest, and the kernel reads it back and hashes it again before writing its `<name>.sha256` record.
- A download that stops keeps what came: a mark `<name>.partial` is saved every 64 MiB, and the next `qwen get` goes on from there.
- On an installed NONOS the volume is on the disk. On a live boot it is held in memory and gone at power off, and it grows only while more than the larger of 1 GiB and a quarter of memory is free.
- The fetcher can write to the volume but holds no FileSystem capability, so it cannot read what the volume holds.

## What reads a model file

`qwenchat` reads a model with the GGUF loader of llama.cpp itself, inside the Linux personality. Only a file whose SHA-256 is the pin reaches it. The strict GGUF header reader in the source tree is used by no capsule in this release.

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

- [Marketplace](marketplace.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [Settings](settings.md)
- [Install to disk](../install/install-to-disk.md)

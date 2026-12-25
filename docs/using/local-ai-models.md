# Local AI with Qwen: tiers and models

The model tiers, how to install a model, where models are kept and what reads a model file.

## The tiers

There are 20 tiers ([`shapes.rs:51-71`](../../userland/capsule_model_fetch/src/need/shapes.rs#L51-L71 "SHAPES")). Every file is a GGUF file published on Hugging Face, pinned by name, length and SHA-256 inside the signed personality. The Qwen team publishes most of them. It publishes Qwen3.5 and Qwen3.6 in safetensors only, so those two tiers are the GGUF files ggml-org, the llama.cpp project, converts and publishes: `ggml-org/Qwen3.5-0.8B-GGUF` and `ggml-org/Qwen3.6-27B-GGUF`, each Apache-2.0 on its own model card ([`pinned_qwen35.rs:22-23`](../../userland/capsule_linux/src/linux/file/models/pinned_qwen35.rs#L22-L23 "ggml")).

Sizes are in GiB (2^30 bytes). "Files" is the pinned lengths summed. "To run" is what the rule of the model fetcher says a chat needs: the files, a key and value cache for 2048 positions, a 512-token batch and a 64 MiB margin, and for a vision tier 512 MiB more for encoding the image ([`shapes.rs:42`](../../userland/capsule_model_fetch/src/need/shapes.rs#L42 "VISION_MARGIN")) (the peak measured on a vl-2b boot, rounded up). "Installed" is the smallest total memory that fits on an installed NONOS: the run plus 1 GiB kept for the system ([`need.rs:67`](../../userland/capsule_model_fetch/src/need.rs#L67 "SYSTEM")). These figures come from that rule; they were not measured on a machine, but for the vision margin ([`shapes.rs:32-34`](../../userland/capsule_model_fetch/src/need/shapes.rs#L32-L34 "POSITIONS")).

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

Qwen3.5 and Qwen3.6 are hybrid models: one layer in four keeps a key and value cache, and the other three keep a small fixed state instead. The rule counts a cache for every layer, as `qwenchat` does before it loads, so for these two tiers "To run" is more than the cache they hold ([`need.rs:39`](../../userland/capsule_model_fetch/src/need.rs#L39 "kv")).

On a live boot the model files are held in memory too, so a tier fits only when its files and its run together stay within what the kernel leaves free: total memory less the larger of 1 GiB and a quarter of memory ([`need.rs:75`](../../userland/capsule_model_fetch/src/need.rs#L75 "fits")). `qwen tiers` prints, for this machine, the download of each tier, the memory it needs, and whether it is here ([`fetch_words.rs:30`](../../userland/capsule_terminal/src/command/builtin/qwen/fetch_words.rs#L30 "LIST")).

As an example of a pin, `qwen3-0.6b` is the single file `Qwen3-0.6B-Q8_0.gguf`, 639,446,688 bytes, SHA-256 `9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031` ([`pinned_qwen3.rs:32-34`](../../userland/capsule_linux/src/linux/file/models/pinned_qwen3.rs#L32-L34 "name")).

## Install a model

You can install a tier three ways:

- From the Marketplace: the `Models` tab lists every tier ([`tab.rs:41`](../../userland/capsule_app_store/src/store/tab.rs#L41 "Models")). Select one and press Enter. Its card says what it downloads and the memory it needs. See [Marketplace](marketplace.md).
- From the Terminal: `qwen get TIER` downloads one or more tiers, and `qwen tiers` lists them ([`fetch_words.rs:29`](../../userland/capsule_terminal/src/command/builtin/qwen/fetch_words.rs#L29 "GET")).
- From a release stick: on a live boot from a stick that carries it, `qwen3-0.6b` is imported from the stick with no network when you open it there ([`mod.rs:17-18`](../../userland/capsule_linux/src/linux/file/models/first_use/mod.rs#L17-L18 "model")).

```
qwen tiers
qwen get qwen3-0.6b
qwen get --direct qwen3-8b
```

Not tested in this release.

What a download needs:

- A system built with the signed model catalogue. It is built from the same pins and signed with the marketplace operator key. Without it, `qwen get` ends with exit status 3 ([`exit.rs:35`](../../userland/capsule_model_fetch/src/exit.rs#L35 "NO_CATALOGUE")) and says the system `was built without a signed model catalogue (no marketplace operator key), so it has nothing to fetch from; put a tier on its disk with tools/nonos-qwen-tier.py instead` ([`embed.rs:29`](../../userland/capsule_model_fetch/src/catalogue/embed.rs#L29 "catalogue")).
- A [data volume](../overview/glossary-claim-epoch.md#data-volume): NONOS installed on a disk, or a live boot, whose volume is held in memory. A machine with no disk that carries NONOS at all has nowhere to keep a model ([`model_dep.rs:22`](../../userland/capsule_linux/src/linux/install/model_dep.rs#L22 "volume")).
- A network. Downloads go over Tor whatever the default network is, and wait up to three minutes for Tor to build its first circuit ([`tor_wait.rs:38`](../../userland/capsule_model_fetch/src/get/tor_wait.rs#L38 "HOLD_MS")). `qwen get --direct` takes one download directly instead, faster, and the mirror then sees this machine address. See [Privacy networks](privacy-network.md).
- A boot that runs a network. Air-Gapped, Safe Mode and Recovery boots run none ([`why_route.rs:23`](../../userland/capsule_linux/src/linux/install/why_route.rs#L23 "Air")).

The files come from the NONOS model repository when the build named one, else from the Hugging Face repository of each file: that of the Qwen team, or that of ggml-org for Qwen3.5 and Qwen3.6 ([`download.py:28`](../../tools/nonos_qwen_tier/download.py#L28 "HF")).

`market uninstall linux.qwen-TIER` takes the model of a tier off the machine again ([`source.rs:35`](../../userland/capsule_app_store/src/store/source.rs#L35 "qwen")).

## Where models are kept

A model is kept on the data volume. The kernel seals every sector of it with ChaCha20-Poly1305 under a random nonce ([`seal.rs:41`](../../src/fs/cryptoblock/seal.rs#L41 "nonce")).

- The fetcher streams each file to the kernel, which hashes what it seals. The file is linked only when its SHA-256 is the pinned digest, and the kernel reads it back and hashes it again before writing its `<name>.sha256` record ([`mod.rs:17-20`](../../src/fs/blockfs_volume/import_feed/mod.rs#L17-L20 "import")).
- A download that stops keeps what came: a mark `<name>.partial` is saved every 64 MiB ([`mark.rs:27`](../../src/fs/blockfs_volume/import_feed/mark.rs#L27 "SUFFIX")), and the next `qwen get` goes on from there ([`live.rs:35`](../../src/fs/blockfs_volume/import_feed/live.rs#L35 "MARK_EVERY")).
- On an installed NONOS the volume is on the disk. On a live boot it is held in memory and gone at power off, and it grows only while more than the larger of 1 GiB and a quarter of memory is free ([`ram_room.rs:21`](../../src/fs/cryptoblock/ram_room.rs#L21 "larger")).
- The fetcher can write to the volume but holds no FileSystem capability, so it cannot read what the volume holds ([`Capsule.mk:14`](../../userland/capsule_model_fetch/Capsule.mk#L14 "FileSystem")).

## What reads a model file

`qwenchat` reads a model with the GGUF loader of llama.cpp itself, inside the Linux personality ([`tools/nix/userland.nix:120-121`](../../tools/nix/userland.nix#L120-L121 "qwenchat")). Only a file whose SHA-256 is the pin reaches it. The strict GGUF header reader in the source tree is used by no capsule in this release.
